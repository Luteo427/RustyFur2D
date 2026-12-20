# Записи 510001–511000

[По модулям](README.md) · [Предыдущий том](symbols-0510.md) · [Следующий том](symbols-0512.md)

<a id="sym-510001"></a>

## FImageOverlappedAccumulator::AccumulatePixelData::__anon1c5791d60602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderOverlappedImage.cpp, строка 620 · function

```
FImageOverlappedAccumulator::AccumulatePixelData::__anon1c5791d60602(int32 Y)
```

Лямбда AST · строки 620–632

```
619 Захват лямбды — [&]
621 Цикл — for (int32 X = 0; X < (int64)RawSize.X; X++)
623   Объявляет — float UnpackedColors[4];
624   Объявляет — uint16_t* HalfColor = (uint16_t*)&RawDataPtr[(Y * (int64)RawSize.X + X) * RawNumChan];
625   Вызывает FPlatformMath::VectorLoadHalf(&UnpackedColors[0], HalfColor)
627   Цикл — for (int32 ChanIter = 0; ChanIter < 4; ChanIter++)
629     Записывает в UnpackedDataStorage[ChanIter][Y * (int64)RawSize.X + X] значение UnpackedColors[ChanIter]
```

<a id="sym-510002"></a>

## FImageOverlappedAccumulator::AccumulatePixelData::__anon1c5791d60702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderOverlappedImage.cpp, строка 759 · function

```
FImageOverlappedAccumulator::AccumulatePixelData::__anon1c5791d60702(int32 InChannelIndex)
```

Лямбда AST · строки 759–771

```
758 Захват лямбды — [&]
760 Если (InChannelIndex < NumChannels)
762   Вызывает ChannelPlanes[InChannelIndex].AccumulateSinglePlane(UnpackedDataStorage[InChannelIndex], RawSize, InTileOffset, InSubpixelOffset.X, InSubpixelOffset.Y, SubRectOffset, SubRectSize, WeightDataX, WeightDataY)
765 Иначе
767   Вызывает WeightPlane.AccumulateSinglePlane(WeightChannelStorage, RawSize, InTileOffset, InSubpixelOffset.X, InSubpixelOffset.Y, SubRectOffset, SubRectSize, WeightDataX, WeightDataY)
```

<a id="sym-510003"></a>

## FImageOverlappedAccumulator::FetchFullImageValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderOverlappedImage.cpp, строка 784 · function

```
void FImageOverlappedAccumulator::FetchFullImageValue(float Rgba[4],int32 FullX,int32 FullY) const
```

AST · строки 784–811

```
787 Записывает в Rgba[0] значение 0.0f
788 Записывает в Rgba[1] значение 0.0f
789 Записывает в Rgba[2] значение 0.0f
790 Записывает в Rgba[3] значение 1.0f
792 Объявляет — float RawWeight = WeightPlane.ChannelData[FullY * (int64)PlaneSize.X + FullX];
794 Объявляет — float Scale = 1.0f / FMath::Max<float>(RawWeight, 0.0001f);
796 Цикл — for (int64 Chan = 0; Chan < NumChannels; Chan++)
798   Объявляет — float Val = ChannelPlanes[Chan].ChannelData[FullY * (int64)PlaneSize.X + FullX];
800   Записывает в Rgba[Chan] значение Val * Scale
803 Если (AccumulationGamma != 1.0f)
805   Объявляет — float InvGamma = 1.0f / AccumulationGamma;
806   Записывает в Rgba[0] значение FMath::Pow(Rgba[0], InvGamma)
807   Записывает в Rgba[1] значение FMath::Pow(Rgba[1], InvGamma)
808   Записывает в Rgba[2] значение FMath::Pow(Rgba[2], InvGamma)
809   Записывает в Rgba[3] значение FMath::Pow(Rgba[3], InvGamma)
```

<a id="sym-510004"></a>

## FImageOverlappedAccumulator::FetchFinalPixelDataByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderOverlappedImage.cpp, строка 813 · function

```
void FImageOverlappedAccumulator::FetchFinalPixelDataByte(TArray64<FColor> & OutPixelData) const
```

AST · строки 813–834

```
815 Вызывает SCOPE_CYCLE_COUNTER(STAT_FetchFinalPixelData8bit)
816 Объявляет — int32 FullSizeX = PlaneSize.X;
817 Объявляет — int32 FullSizeY = PlaneSize.Y;
818 Вызывает OutPixelData.SetNumUninitialized(FullSizeX * FullSizeY)
820 Цикл — for (int32 FullY = 0L; FullY < FullSizeY; FullY++)
822   Цикл — for (int32 FullX = 0L; FullX < FullSizeX; FullX++)
824     Объявляет — float Rgba[4] = { 0.0f, 0.0f, 0.0f, 1.0f };
826     Вызывает FetchFullImageValue(Rgba, FullX, FullY)
827     Объявляет — FColor Color = FColor(Rgba[0]*255.0f,Rgba[1]*255.0f,Rgba[2]*255.0f,Rgba[3]*255.0f);
830     Объявляет — int64 DstIndex = int64(FullY) * int64(FullSizeX) + int64(FullX);
831     Записывает в OutPixelData[DstIndex] значение Color
```

<a id="sym-510005"></a>

## FImageOverlappedAccumulator::FetchFinalPixelDataHalfFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderOverlappedImage.cpp, строка 836 · function

```
void FImageOverlappedAccumulator::FetchFinalPixelDataHalfFloat(TArray64<FFloat16Color> & OutPixelData) const
```

AST · строки 836–857

```
838 Вызывает SCOPE_CYCLE_COUNTER(STAT_FetchFinalPixelData16bit)
839 Объявляет — int64 FullSizeX = PlaneSize.X;
840 Объявляет — int64 FullSizeY = PlaneSize.Y;
841 Вызывает OutPixelData.SetNumUninitialized(FullSizeX * FullSizeY)
843 Вызывает ParallelFor(FullSizeY, [&](int32 InIndexY) { for (int32 FullX = 0L; FullX < FullSizeX; FullX++) { float Rgba[4] = { 0.0f, 0.0f, 0.0f, 1.0f }; FetchFullImageValue(Rgba, FullX, InIndexY); FLinearColor Color = FLinearColor(Rgba[0],Rgba[1],Rgba[2],Rgba[3]); // be careful with this index, make sure to use 64bit math, not 32bit int64 DstIndex = int64(InIndexY) * int64(FullSizeX) + int64(FullX); OutPixelData[DstIndex] = FFloat16Color(Color); } })
```

<a id="sym-510006"></a>

## FImageOverlappedAccumulator::FetchFinalPixelDataHalfFloat::__anon1c5791d60802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderOverlappedImage.cpp, строка 844 · function

```
FImageOverlappedAccumulator::FetchFinalPixelDataHalfFloat::__anon1c5791d60802(int32 InIndexY)
```

Лямбда AST · строки 844–856

```
843 Захват лямбды — [&]
845 Цикл — for (int32 FullX = 0L; FullX < FullSizeX; FullX++)
847   Объявляет — float Rgba[4] = { 0.0f, 0.0f, 0.0f, 1.0f };
849   Вызывает FetchFullImageValue(Rgba, FullX, InIndexY)
850   Объявляет — FLinearColor Color = FLinearColor(Rgba[0],Rgba[1],Rgba[2],Rgba[3]);
853   Объявляет — int64 DstIndex = int64(InIndexY) * int64(FullSizeX) + int64(FullX);
854   Записывает в OutPixelData[DstIndex] значение FFloat16Color(Color)
```

<a id="sym-510007"></a>

## FImageOverlappedAccumulator::FetchFinalPixelDataLinearColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderOverlappedImage.cpp, строка 859 · function

```
void FImageOverlappedAccumulator::FetchFinalPixelDataLinearColor(TArray64<FLinearColor> & OutPixelData) const
```

AST · строки 859–880

```
861 Вызывает SCOPE_CYCLE_COUNTER(STAT_FetchFinalPixelData32bit)
862 Объявляет — int32 FullSizeX = PlaneSize.X;
863 Объявляет — int32 FullSizeY = PlaneSize.Y;
864 Вызывает OutPixelData.SetNumUninitialized(FullSizeX * FullSizeY)
866 Цикл — for (int32 FullY = 0L; FullY < FullSizeY; FullY++)
868   Цикл — for (int32 FullX = 0L; FullX < FullSizeX; FullX++)
870     Объявляет — float Rgba[4] = { 0.0f, 0.0f, 0.0f, 1.0f };
872     Вызывает FetchFullImageValue(Rgba, FullX, FullY)
873     Объявляет — FLinearColor Color = FLinearColor(Rgba[0],Rgba[1],Rgba[2],Rgba[3]);
876     Объявляет — int64 DstIndex = int64(FullY) * int64(FullSizeX) + int64(FullX);
877     Записывает в OutPixelData[DstIndex] значение Color
```

<a id="sym-510008"></a>

## FMovieRenderPipelineCoreModule::InitializeCommandLineMovieRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCommandLine.cpp, строка 27 · function

```
void FMovieRenderPipelineCoreModule::InitializeCommandLineMovieRender()
```

AST · строки 27–72

```
29 Ветка препроцессора — #if WITH_EDITOR
40 Объявляет — UMoviePipelineExecutorBase* ExecutorBase = nullptr;
41 Объявляет — UMoviePipelineQueue* Queue = nullptr;
43 Объявляет — uint8 ReturnCode = ParseMovieRenderData(SequenceAssetValue, SettingsAssetValue, MoviePipelineLocalExecutorClassType, MoviePipelineClassType, /*Out*/ Queue, /*Out*/ ExecutorBase);
45 Если (!ensureMsgf(ExecutorBase, TEXT("There was a failure parsing the command line and a movie render cannot be started. Check the log for more details.")))
48   Вызывает FPlatformMisc::RequestExitWithStatus(/*Force*/ false, /*ReturnCode*/ ReturnCode)
49   Завершает вызов без значения
51 Иначе
53   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Successfully detected and loaded required movie arguments. Rendering will begin once the map is loaded.")
54   Если (Queue)
56     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "NumJobs: %d ExecutorClass: %ls", Queue->GetJobs().Num(), *ExecutorBase->GetClass()->GetName())
58   Иначе
60     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "ExecutorClass: %ls", *ExecutorBase->GetClass()->GetName())
67 Вызывает ExecutorBase->AddToRoot()
68 Вызывает ExecutorBase->OnExecutorFinished().AddRaw(this, &FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderCompleted)
69 Вызывает ExecutorBase->OnExecutorErrored().AddRaw(this, &FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderErrored)
71 Вызывает ExecutorBase->Execute(Queue)
```

<a id="sym-510009"></a>

## FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderCompleted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCommandLine.cpp, строка 74 · function

```
void FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderCompleted(UMoviePipelineExecutorBase * InExecutor,bool bSuccess)
```

AST · строки 74–83

```
76 Если (InExecutor)
78   Вызывает InExecutor->RemoveFromRoot()
82 Вызывает FPlatformMisc::RequestExitWithStatus(/*Force*/ false, /*ReturnCode*/ 0)
```

<a id="sym-510010"></a>

## FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderErrored

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCommandLine.cpp, строка 85 · function

```
void FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderErrored(UMoviePipelineExecutorBase * InExecutor,UMoviePipeline * InPipelineWithError,bool bIsFatal,FText ErrorText)
```

AST · строки 85–88

```
87 Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Error caught in Executor. Error: %ls", *ErrorText.ToString())
```

<a id="sym-510011"></a>

## GetLocalExecutorClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCommandLine.cpp, строка 91 · function

```
UClass * GetLocalExecutorClass(const FString & MoviePipelineLocalExecutorClassType,const FString ExecutorClassFormatString)
```

AST · строки 91–116

```
93 Если (MoviePipelineLocalExecutorClassType.Len() > 0)
95   Объявляет — UClass* LoadedExecutorClass = LoadClass<UMoviePipelineExecutorBase>(GetTransientPackage(), *MoviePipelineLocalExecutorClassType);
96   Если (LoadedExecutorClass)
98     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Loaded explicitly specified Movie Pipeline Executor %ls.", *MoviePipelineLocalExecutorClassType)
99     Возвращает LoadedExecutorClass
101   Иначе
104     Вызывает UE_LOGF(LogMovieRenderPipeline, Fatal, "Failed to load specified Local Executor class. Executor Class: %ls", *MoviePipelineLocalExecutorClassType)
105     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "%ls", *ExecutorClassFormatString)
106     Возвращает nullptr
109 Иначе
113   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Using default Movie Pipeline Executor %ls. See '-MoviePipelineLocalExecutorClass' if you need to override this.", *MoviePipelineLocalExecutorClassType)
114   Возвращает UMoviePipelineInProcessExecutor::StaticClass()
```

<a id="sym-510012"></a>

## GetMoviePipelineClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCommandLine.cpp, строка 118 · function

```
UClass * GetMoviePipelineClass(const FString & MoviePipelineClassType,const FString ExecutorClassFormatString)
```

AST · строки 118–141

```
120 Если (MoviePipelineClassType.Len() > 0)
122   Объявляет — UClass* LoadedMoviePipelineClass = LoadClass<UMoviePipeline>(GetTransientPackage(), *MoviePipelineClassType);
123   Если (LoadedMoviePipelineClass)
125     Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Loaded explicitly specified Movie Pipeline %ls.", *MoviePipelineClassType)
126     Возвращает LoadedMoviePipelineClass
128   Иначе
131     Вызывает UE_LOGF(LogMovieRenderPipeline, Fatal, "Failed to load specified Movie Pipeline class. Pipeline Class: %ls", *MoviePipelineClassType)
132     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "%ls", *ExecutorClassFormatString)
133     Возвращает nullptr
136 Иначе
138   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Using default Movie Pipeline %ls. See '-MoviePipelineClass' if you need to override this.", *MoviePipelineClassType)
139   Возвращает UMoviePipeline::StaticClass()
```

<a id="sym-510013"></a>

## FMovieRenderPipelineCoreModule::IsTryingToRenderMovieFromCommandLine

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCommandLine.cpp, строка 144 · function

```
bool FMovieRenderPipelineCoreModule::IsTryingToRenderMovieFromCommandLine(FString & OutSequenceAssetPath,FString & OutConfigAssetPath,FString & OutExecutorType,FString & OutPipelineType) const
```

AST · строки 144–193

```
148 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-LevelSequence="), OutSequenceAssetPath)
153 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MoviePipelineConfig="), OutConfigAssetPath)
159 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MoviePipelineLocalExecutorClass="), OutExecutorType)
164 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MoviePipelineClass="), OutPipelineType)
168 Объявляет — bool bValidRenderCommands = OutSequenceAssetPath.Len() > 0 || OutConfigAssetPath.Len() > 0 || OutExecutorType.Len() > 0 || OutPipelineType.Len() > 0;
171 Если (bValidRenderCommands)
173   Объявляет — FString MovieSceneCaptureType;
174   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MovieSceneCaptureType="), MovieSceneCaptureType)
176   Если (!MovieSceneCaptureType.IsEmpty())
178     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Detected a legacy MovieSceneCaptureType %ls along with valid render commands for Movie Render Queue. Skipping Movie Render Queue", *MovieSceneCaptureType)
179     Возвращает false
182   Объявляет — FString MovieSceneCaptureManifest;
183   Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MovieSceneCaptureManifest="), MovieSceneCaptureManifest)
185   Если (!MovieSceneCaptureManifest.IsEmpty())
187     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Detected a legacy MovieSceneCaptureManifest %ls along with valid render commands for Movie Render Queue. Skipping Movie Render Queue", *MovieSceneCaptureManifest)
188     Возвращает false
192 Возвращает bValidRenderCommands
```

<a id="sym-510014"></a>

## FMovieRenderPipelineCoreModule::ParseMovieRenderData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCommandLine.cpp, строка 217 · function

```
uint8 FMovieRenderPipelineCoreModule::ParseMovieRenderData(const FString & InSequenceAssetPath,const FString & InConfigAssetPath,const FString & InExecutorType,const FString & InPipelineType,UMoviePipelineQueue * & OutQueue,UMoviePipelineExecutorBase * & OutExecutor) const
```

AST · строки 217–338

```
221 Объявляет — const FString SequenceAssetFormatString = TEXT("Level Sequence/Queue Asset should be specified in the format '-LevelSequence=\"/Game/MySequences/MySequence.MySequence\"");
222 Объявляет — const FString ConfigAssetFormatString = TEXT("Pipeline Config Asset should be specified in the format '-MoviePipelineConfig=\"/Game/MyRenderSettings/MyHighQualitySetting.MyHighQualitySetting\"'");
223 Объявляет — const FString PipelineClassFormatString = TEXT("Movie Pipeline Class should be specified in the format '-MoviePipelineClass=\"/Script/ModuleName.ClassNameNoUPrefix\"'");
224 Объявляет — const FString ExecutorClassFormatString = TEXT("Pipeline Executor Class should be specified in the format '-MoviePipelineLocalExecutorClass=\"/Script/ModuleName.ClassNameNoUPrefix\"'");
226 Записывает в OutQueue значение nullptr
227 Записывает в OutExecutor значение nullptr
230 Объявляет — UClass* ExecutorClass = GetLocalExecutorClass(MoviePipelineLocalExecutorClassType, ExecutorClassFormatString);
231 Объявляет — UClass* PipelineClass = GetMoviePipelineClass(MoviePipelineClassType, PipelineClassFormatString);
233 Если (!ensureMsgf(PipelineClass && ExecutorClass, TEXT("Attempted to render a movie pipeline but could not load executor or pipeline class, nor fall back to defaults.")))
235   Возвращает MoviePipelineErrorCodes::Critical
239 Объявляет — ULevelSequence* TargetSequence = nullptr;
240 Если (InSequenceAssetPath.Len() > 0)
244   Объявляет — FSoftObjectPath AssetPath = FSoftObjectPath(InSequenceAssetPath);
245   Записывает в TargetSequence значение Cast<ULevelSequence>(AssetPath.TryLoad())
247   Если (!TargetSequence)
249     Вызывает UE_LOGF(LogMovieRenderPipeline, Fatal, "Failed to find Movie Pipeline sequence asset to render. Please note that the /Content/ part of the on-disk structure is omitted. Looked for: %ls", *InSequenceAssetPath)
250     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "%ls", *SequenceAssetFormatString)
251     Возвращает MoviePipelineErrorCodes::NoAsset
256 Если (InConfigAssetPath.Len() > 0)
258   Если (InConfigAssetPath.EndsWith(FPackageName::GetTextAssetPackageExtension()))
260     Записывает в OutQueue значение UMoviePipelineBlueprintLibrary::LoadManifestFileFromString(InConfigAssetPath)
262     Если (!OutQueue)
264       Вызывает UE_LOGF(LogMovieRenderPipeline, Fatal, "Could not parse text asset package.")
265       Возвращает MoviePipelineErrorCodes::NoConfig
268   Иначе
271     Объявляет — FSoftObjectPath AssetPath = FSoftObjectPath(InConfigAssetPath);
272     Если (UMoviePipelineQueue* AssetAsQueue = Cast<UMoviePipelineQueue>(AssetPath.TryLoad()))
274       Записывает в OutQueue значение AssetAsQueue
276     Иначе
276       Если (UMoviePipelinePrimaryConfig* AssetAsConfig = Cast<UMoviePipelinePrimaryConfig>(AssetPath.TryLoad()))
278         Записывает в OutQueue значение NewObject<UMoviePipelineQueue>()
279         Объявляет — UMoviePipelineExecutorJob* NewJob = OutQueue->AllocateNewJob(UMoviePipelineExecutorJob::StaticClass());
280         Записывает в NewJob->Sequence значение FSoftObjectPath(InSequenceAssetPath)
281         Вызывает NewJob->SetConfiguration(AssetAsConfig)
282         Объявляет — UWorld* CurrentWorld = MoviePipeline::FindCurrentWorld();
283         Если (CurrentWorld)
285           Записывает в NewJob->Map значение FSoftObjectPath(CurrentWorld)
290   Если (!OutQueue)
292     Вызывает UE_LOGF(LogMovieRenderPipeline, Fatal, "Failed to find Pipeline Configuration asset to render. Please note that the /Content/ part of the on-disk structure should be omitted. Looked for: %ls", *InConfigAssetPath)
293     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "%ls", *ConfigAssetFormatString)
294     Возвращает MoviePipelineErrorCodes::NoConfig
301 Если (ExecutorClass == UMoviePipelinePythonHostExecutor::StaticClass())
303   Объявляет — const UMoviePipelinePythonHostExecutor* CDO = GetDefault<UMoviePipelinePythonHostExecutor>();
304   Записывает в ExecutorClass значение CDO->ExecutorClass
307   Если (!ExecutorClass)
309     Объявляет — FString PythonClassName;
310     Вызывает FParse::Value(FCommandLine::Get(), TEXT("-ExecutorPythonClass="), PythonClassName)
312     Если (PythonClassName.Len() > 0)
314       Записывает в ExecutorClass значение LoadClass<UMoviePipelineExecutorBase>(GetTransientPackage(), *PythonClassName)
315       Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Loaded executor from Python class: %ls", *PythonClassName)
319   Если (!ExecutorClass)
321     Вызывает UE_LOGF(LogMovieRenderPipeline, Fatal, "No class set in Python Host Executor. This does nothing without setting a class via \"unreal.get_default_object(unreal.MoviePipelinePythonHostExecutor).executor_class = self.get_class()\", or passing \"-ExecutorPythonClass=/Engine/PythonTypes.MoviePipelineExampleRuntimeExecutor\" on the command line!")
322     Возвращает MoviePipelineErrorCodes::Critical
327 Записывает в OutExecutor значение NewObject<UMoviePipelineExecutorBase>(GetTransientPackage(), ExecutorClass)
328 Вызывает OutExecutor->SetMoviePipelineClass(PipelineClass)
331 Если (OutQueue)
334   Вызывает OutQueue->Rename(nullptr, OutExecutor)
337 Возвращает MoviePipelineErrorCodes::Success
```

<a id="sym-510015"></a>

## FMovieRenderPipelineCoreModule::StartupModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 34 · function

```
void FMovieRenderPipelineCoreModule::StartupModule()
```

AST · строки 34–76

```
36 Ветка препроцессора — #if WITH_EDITOR
37   Если (IsRunningCookCommandlet() && CVarAddCodeReferencedAssetsToCook.GetValueOnGameThread())
39     Вызывает UE::Cook::FDelegates::ModifyCook.AddLambda( [](UE::Cook::ICookInfo& CookInfo, TArray<UE::Cook::FPackageCookRule>& InOutPackageCookRules) { // Ensure these assets (which are referenced only by code) get packaged const FString* Assets[] = { &UMoviePipeline::DefaultDebugWidgetAsset, &UMovieGraphPipeline::DefaultPreviewWidgetAsset, &UMovieGraphBurnInNode::DefaultBurnInWidgetAsset }; for (const FString* Asset : Assets) { InOutPackageCookRules.Add( UE::Cook::FPackageCookRule{ .PackageName = FName(FSoftObjectPath(*Asset).GetLongPackageName()), .InstigatorName = FName("FMovieRenderPipelineCoreModule"), .CookRule = UE::Cook::EPackageCookRule::AddToCook } ); } } )
66 Если (IsTryingToRenderMovieFromCommandLine(SequenceAssetValue, SettingsAssetValue, MoviePipelineLocalExecutorClassType, MoviePipelineClassType))
69   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Detected that the user intends to render a movie. Waiting until engine loop init is complete to ensure ")
72   Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FMovieRenderPipelineCoreModule::OnMapLoadFinished)
75 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FMovieRenderPipelineCoreModule::BindToNamingTokenEvents)
```

<a id="sym-510016"></a>

## FMovieRenderPipelineCoreModule::StartupModule::__anon45c9dae60102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 41 · function

```
FMovieRenderPipelineCoreModule::StartupModule::__anon45c9dae60102(UE::Cook::ICookInfo& CookInfo, TArray<UE::Cook::FPackageCookRule>& InOutPackageCookRules)
```

Лямбда AST · строки 41–60

```
40 Захват лямбды — []
43 Объявляет — const FString* Assets[] = { &UMoviePipeline::DefaultDebugWidgetAsset, &UMovieGraphPipeline::DefaultPreviewWidgetAsset, &UMovieGraphBurnInNode::DefaultBurnInWidgetAsset };
50 Перебор — for (const FString* Asset : Assets)
52   Вызывает InOutPackageCookRules.Add( UE::Cook::FPackageCookRule{ .PackageName = FName(FSoftObjectPath(*Asset).GetLongPackageName()), .InstigatorName = FName("FMovieRenderPipelineCoreModule"), .CookRule = UE::Cook::EPackageCookRule::AddToCook } )
```

<a id="sym-510017"></a>

## FMovieRenderPipelineCoreModule::OnMapLoadFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 78 · function

```
void FMovieRenderPipelineCoreModule::OnMapLoadFinished(UWorld * InWorld)
```

AST · строки 78–90

```
80 Если (!InWorld)
82   Завершает вызов без значения
85 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
89 Вызывает InWorld->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateRaw(this, &FMovieRenderPipelineCoreModule::QueueInitialize, InWorld))
```

<a id="sym-510018"></a>

## FMovieRenderPipelineCoreModule::QueueInitialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 92 · function

```
void FMovieRenderPipelineCoreModule::QueueInitialize(UWorld * InWorld)
```

AST · строки 92–95

```
94 Вызывает InWorld->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateRaw(this, &FMovieRenderPipelineCoreModule::InitializeCommandLineMovieRender))
```

<a id="sym-510019"></a>

## FMovieRenderPipelineCoreModule::ShutdownModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 97 · function

```
void FMovieRenderPipelineCoreModule::ShutdownModule()
```

AST · строки 97–106

```
99 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
101 Если (const TStrongObjectPtr<UNamingTokens> NamingTokensPin = NamingTokens.Pin())
103   Вызывает NamingTokensPin->UnregisterExternalTokens(NamingTokensGuid)
104   Вызывает NamingTokensPin->GetOnPreEvaluateEvent().RemoveAll(this)
```

<a id="sym-510020"></a>

## FMovieRenderPipelineCoreModule::SetTickInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 108 · function

```
void FMovieRenderPipelineCoreModule::SetTickInfo(const FMoviePipelineLightweightTickInfo & InTickInfo)
```

AST · строки 108–112

```
110 Объявляет — FMovieRenderPipelineCoreModule& MRQModule = FModuleManager::Get().GetModuleChecked<FMovieRenderPipelineCoreModule>("MovieRenderPipelineCore");
111 Записывает в MRQModule.TickInfo значение InTickInfo
```

<a id="sym-510021"></a>

## FMovieRenderPipelineCoreModule::BindToNamingTokenEvents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 114 · function

```
void FMovieRenderPipelineCoreModule::BindToNamingTokenEvents()
```

AST · строки 114–126

```
116 Если (GEngine && !NamingTokens.IsValid())
118   Записывает в NamingTokens значение GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->GetNamingTokens(UMovieRenderPipelineNamingTokens::TokenNamespace)
119   Если (ensure(NamingTokens.IsValid()))
121     Объявляет — const TStrongObjectPtr<UNamingTokens> NamingTokensPin = NamingTokens.Pin();
122     Вызывает NamingTokensPin->RegisterExternalTokens(NamingTokensGuid)
123     Вызывает NamingTokensPin->GetOnPreEvaluateEvent().AddRaw(this, &FMovieRenderPipelineCoreModule::OnMovieRenderPipelineNamingTokensPreEvaluate)
```

<a id="sym-510022"></a>

## FMovieRenderPipelineCoreModule::OnMovieRenderPipelineNamingTokensPreEvaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 128 · function

```
void FMovieRenderPipelineCoreModule::OnMovieRenderPipelineNamingTokensPreEvaluate(const FNamingTokensEvaluationData & InEvaluationData)
```

AST · строки 128–158

```
130 Если (NamingTokens.IsValid())
132   Объявляет — TArray<FNamingTokenData>& ExternalTokens = NamingTokens->GetExternalTokensChecked(NamingTokensGuid);
135   Если (ExternalTokens.IsEmpty())
138     Объявляет — FMovieGraphResolveArgs FormatArgs;
139     Вызывает UMovieGraphBlueprintLibrary::ResolveFormatArguments(FString(), FMovieGraphFilenameResolveParams(), FormatArgs)
142     Объявляет — TArray<FString> FormatTokens;
143     Вызывает FormatArgs.FilenameArguments.GetKeys(FormatTokens)
144     Вызывает FormatTokens.Sort()
148     Перебор — for (const FString& FormatToken : FormatTokens)
150       Вызывает ExternalTokens.Add({ FormatToken, FText::FromString(FormatToken), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([]() { return FText::GetEmpty(); }) })
```

<a id="sym-510023"></a>

## FMovieRenderPipelineCoreModule::OnMovieRenderPipelineNamingTokensPreEvaluate::__anon45c9dae60202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 153 · function

```
FMovieRenderPipelineCoreModule::OnMovieRenderPipelineNamingTokensPreEvaluate::__anon45c9dae60202()
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — []
153 Возвращает FText::GetEmpty()
```

<a id="sym-510024"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 160 · prototype

```
IMPLEMENT_MODULE(FMovieRenderPipelineCoreModule,MovieRenderPipelineCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-510025"></a>

## DEFINE_LOG_CATEGORY

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 161 · prototype

```
DEFINE_LOG_CATEGORY(LogMovieRenderPipeline)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-510026"></a>

## DEFINE_LOG_CATEGORY

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderPipelineCoreModule.cpp, строка 162 · prototype

```
DEFINE_LOG_CATEGORY(LogMovieRenderPipelineIO)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-510027"></a>

## FImageTilePlane::Init

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 12 · function

```
void FImageTilePlane::Init(int32 InSizeX,int32 InSizeY)
```

AST · строки 12–21

```
14 Записывает в SizeX значение InSizeX
15 Записывает в SizeY значение InSizeY
17 Записывает в AccumulationWeight значение 0.0f
20 Вызывает ChannelData.SetNumUninitialized(SizeX * SizeY)
```

<a id="sym-510028"></a>

## FImageTilePlane::ZeroPlane

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 23 · function

```
void FImageTilePlane::ZeroPlane()
```

AST · строки 23–31

```
25 Записывает в AccumulationWeight значение 0.0f
26 Объявляет — int32 Num = SizeX * SizeY;
27 Цикл — for (int32 Index = 0; Index < Num; Index++)
29   Записывает в ChannelData[Index] значение 0.0f
```

<a id="sym-510029"></a>

## FImageTilePlane::Reset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 33 · function

```
void FImageTilePlane::Reset()
```

AST · строки 33–39

```
35 Записывает в SizeX значение 0
36 Записывает в SizeY значение 0
37 Записывает в AccumulationWeight значение 0.0f
38 Вызывает ChannelData.Empty()
```

<a id="sym-510030"></a>

## FImageTilePlane::AccumulateSinglePlane

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 41 · function

```
void FImageTilePlane::AccumulateSinglePlane(const TArray64<float> & InRawData,int32 InRawSizeX,int32 InRawSizeY,float InSampleWeight,int InSampleOffsetX,int InSampleOffsetY)
```

AST · строки 41–159

```
43 Вызывает check(InRawData.Num() == SizeX * SizeY)
44 Вызывает check(InRawSizeX == SizeX)
45 Вызывает check(InRawSizeY == SizeY)
46 Вызывает check(InRawData.Num() == ChannelData.Num())
48 Объявляет — int32 CurrSizeX = SizeX;
49 Объявляет — int32 CurrSizeY = SizeY;
51 Объявляет — bool bRunUnoptimizedReference = false;
52 Если (bRunUnoptimizedReference)
56   Цикл — for (int32 DstY = 0; DstY < CurrSizeY; DstY++)
58     Объявляет — int32 SrcY = FMath::Clamp<int32>(DstY + InSampleOffsetY, 0, CurrSizeY - 1);
60     Объявляет — const float* SrcRow = &InRawData[SrcY * InRawSizeX];
61     Объявляет — float* DstRow = &ChannelData[DstY * CurrSizeX];
63     Цикл — for (int32 DstX = 0; DstX < CurrSizeX; DstX++)
65       Объявляет — int32 SrcX = FMath::Clamp<int32>(DstX + InSampleOffsetX, 0, CurrSizeX - 1);
67       Объявляет — float SrcVal = SrcRow[SrcX];
68       Обновляет DstRow[DstX] операцией += с SrcVal * InSampleWeight
72 Иначе
80   Объявляет — int32 SamplesL = 0;
81   Объявляет — int32 SamplesM = CurrSizeX;
82   Объявляет — int32 SamplesR = 0;
85   Если (InSampleOffsetX <= -1)
87     Записывает в SamplesL значение (-InSampleOffsetX)
88     Обновляет SamplesM операцией -= с SamplesL
92   Если (InSampleOffsetX >= 1)
94     Записывает в SamplesR значение InSampleOffsetX
95     Обновляет SamplesM операцией -= с SamplesR
99   Если (SamplesM % 4 != 0)
101     Объявляет — int32 ExtraSamples = SamplesM % 4;
102     Обновляет SamplesR операцией += с ExtraSamples
103     Обновляет SamplesM операцией -= с ExtraSamples
108   Вызывает check(SamplesL >= 0)
109   Вызывает check(SamplesM >= 0)
110   Вызывает check(SamplesR >= 0)
111   Вызывает check(SamplesM % 4 == 0)
113   Цикл — for (int32 DstY = 0; DstY < CurrSizeY; DstY++)
115     Объявляет — int32 SrcY = FMath::Clamp<int32>(DstY + InSampleOffsetY, 0, CurrSizeY - 1);
117     Объявляет — const float* SrcRow = &InRawData[SrcY * InRawSizeX];
118     Объявляет — float* DstRow = &ChannelData[DstY * CurrSizeX];
121     Цикл — for (int32 DstX = 0; DstX < SamplesL; DstX++)
123       Объявляет — int32 SrcX = FMath::Max<int32>(0, CurrSizeX - 1);
125       Объявляет — float SrcVal = SrcRow[SrcX];
126       Обновляет DstRow[DstX] операцией += с SrcVal * InSampleWeight
129     Объявляет — int32 MidVecSamples = SamplesM / 4;
131     Объявляет — VectorRegister4Float VecScale = MakeVectorRegister(InSampleWeight, InSampleWeight, InSampleWeight, InSampleWeight);
133     Объявляет — const char* SrcVecRow = reinterpret_cast<const char*>(&SrcRow[SamplesL + InSampleOffsetX]);
134     Объявляет — char* DstVecRow = reinterpret_cast<char*>(&DstRow[SamplesL]);
136     Цикл — for (int32 VecIter = 0; VecIter < MidVecSamples; VecIter++)
138       Объявляет — VectorRegister4Float SrcVec = VectorLoad((float*)(SrcVecRow + 16 * VecIter));
139       Объявляет — VectorRegister4Float DstVec = VectorLoad((float*)(DstVecRow + 16 * VecIter));
141       Записывает в DstVec значение VectorMultiplyAdd(SrcVec, VecScale, DstVec)
143       Вызывает VectorStore(DstVec, (float*)(DstVecRow + 16 * VecIter))
147     Цикл — for (int32 DstX = SamplesL + SamplesM; DstX < SamplesL + SamplesM + SamplesR; DstX++)
149       Объявляет — int32 SrcX = FMath::Min<int32>(DstX + InSampleOffsetX, CurrSizeX - 1);
151       Объявляет — float SrcVal = SrcRow[SrcX];
152       Обновляет DstRow[DstX] операцией += с SrcVal * InSampleWeight
158 Обновляет AccumulationWeight операцией += с InSampleWeight
```

<a id="sym-510031"></a>

## FImageTileAccumulator::InitMemory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 161 · function

```
void FImageTileAccumulator::InitMemory(int InTileSizeX,int InTileSizeY,int InNumTilesX,int InNumTilesY,int InNumChannels)
```

AST · строки 161–182

```
163 Записывает в TileSizeX значение InTileSizeX
164 Записывает в TileSizeY значение InTileSizeY
165 Записывает в NumTilesX значение InNumTilesX
166 Записывает в NumTilesY значение InNumTilesY
167 Записывает в NumChannels значение InNumChannels
169 Вызывает ImagePlanes.SetNum(NumTilesX * NumTilesY * NumChannels)
171 Цикл — for (int32 TileY = 0; TileY < NumTilesY; TileY++)
173   Цикл — for (int32 TileX = 0; TileX < NumTilesX; TileX++)
175     Цикл — for (int Channel = 0; Channel < NumChannels; Channel++)
177       Объявляет — int32 PlaneIndex = GetPlaneIndex(TileX, TileY, Channel);
178       Вызывает ImagePlanes[PlaneIndex].Init(TileSizeX, TileSizeY)
```

<a id="sym-510032"></a>

## FImageTileAccumulator::ZeroPlanes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 184 · function

```
void FImageTileAccumulator::ZeroPlanes()
```

AST · строки 184–199

```
186 Вызывает check(ImagePlanes.Num() == NumTilesX * NumTilesY * NumChannels)
188 Цикл — for (int32 TileY = 0; TileY < NumTilesY; TileY++)
190   Цикл — for (int32 TileX = 0; TileX < NumTilesX; TileX++)
192     Цикл — for (int Channel = 0; Channel < NumChannels; Channel++)
194       Объявляет — int32 PlaneIndex = GetPlaneIndex(TileX, TileY, Channel);
195       Вызывает ImagePlanes[PlaneIndex].ZeroPlane()
```

<a id="sym-510033"></a>

## FImageTileAccumulator::Reset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 201 · function

```
void FImageTileAccumulator::Reset()
```

AST · строки 201–212

```
203 Записывает в TileSizeX значение 0
204 Записывает в TileSizeY значение 0
205 Записывает в NumTilesX значение 0
206 Записывает в NumTilesY значение 0
207 Записывает в NumChannels значение 0
208 Записывает в KernelRadius значение 1.0
211 Вызывает ImagePlanes.Empty()
```

<a id="sym-510034"></a>

## FImageTileAccumulator::GetPlaneIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 214 · function

```
int32 FImageTileAccumulator::GetPlaneIndex(int32 InTileX,int32 InTileY,int32 InChannel) const
```

AST · строки 214–217

```
216 Возвращает InTileY * (NumTilesX * NumChannels) + InTileX * (NumChannels) + InChannel
```

<a id="sym-510035"></a>

## FImageTileAccumulator::AtPlaneData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 219 · function

```
FImageTilePlane & FImageTileAccumulator::AtPlaneData(int32 InTileX,int32 InTileY,int32 InChannel)
```

Границы Ctags · строки 219–224

```
221 Объявляет — int32 PlaneIndex = GetPlaneIndex(InTileX, InTileY, InChannel);
222 Вызывает ImagePlanes.RangeCheck(PlaneIndex)
223 Возвращает ImagePlanes[PlaneIndex]
```

<a id="sym-510036"></a>

## FImageTileAccumulator::AtPlaneData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 226 · function

```
const FImageTilePlane & FImageTileAccumulator::AtPlaneData(int32 InTileX,int32 InTileY,int32 InChannel) const
```

Границы Ctags · строки 226–231

```
228 Объявляет — int32 PlaneIndex = GetPlaneIndex(InTileX, InTileY, InChannel);
229 Вызывает ImagePlanes.RangeCheck(PlaneIndex)
230 Возвращает ImagePlanes[PlaneIndex]
```

<a id="sym-510037"></a>

## FImageTileAccumulator::AccumulateTile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 233 · function

```
void FImageTileAccumulator::AccumulateTile(const TArray64<float> & InRawData,int32 InRawSizeX,int32 InRawSizeY,int InRawChannel,FVector2D InSubpixelOffset)
```

AST · строки 233–265

```
237 Объявляет — int32 Radius = 1;
239 Объявляет — FVector2D ActualOffset = InSubpixelOffset * FVector2D(float(NumTilesX), float(NumTilesY));
241 Цикл — for (int32 CurrOffsetY = -Radius; CurrOffsetY <= Radius; CurrOffsetY++)
243   Цикл — for (int32 CurrOffsetX = -Radius; CurrOffsetX <= Radius; CurrOffsetX++)
245     Цикл — for (int32 SampleIterY = 0; SampleIterY < NumTilesY; SampleIterY++)
247       Цикл — for (int32 SampleIterX = 0; SampleIterX < NumTilesX; SampleIterX++)
249         Объявляет — FVector2D TileSample;
250         Записывает в TileSample.X значение (float(SampleIterX) + .5f) + float(NumTilesX * CurrOffsetX)
251         Записывает в TileSample.Y значение (float(SampleIterY) + .5f) + float(NumTilesY * CurrOffsetY)
253         Объявляет — float Dist = FVector2D::Distance(ActualOffset, TileSample);
254         Объявляет — float Weight = CalcSampleWeight(Dist);
256         Если (Weight > 0.0f)
258           Объявляет — int32 PlaneIndex = GetPlaneIndex(SampleIterX, SampleIterY, InRawChannel);
259           Вызывает ImagePlanes[PlaneIndex].AccumulateSinglePlane(InRawData, InRawSizeX, InRawSizeY, Weight, -CurrOffsetX, -CurrOffsetY)
```

<a id="sym-510038"></a>

## FImageTileAccumulator::CalcSampleWeight

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 267 · function

```
float FImageTileAccumulator::CalcSampleWeight(float InDistance) const
```

AST · строки 267–272

```
270 Объявляет — float Weight = FMath::Clamp(1.0f - InDistance / KernelRadius, 0.0f, 1.0f);
271 Возвращает Weight
```

<a id="sym-510039"></a>

## FImageTileAccumulator::AccumulatePixelData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 274 · function

```
void FImageTileAccumulator::AccumulatePixelData(const FImagePixelData & InPixelData,int32 InTileX,int32 InTileY,FVector2D InSubpixelOffset)
```

AST · строки 274–440

```
276 Объявляет — EImagePixelType Fmt = InPixelData.GetType();
278 Объявляет — int32 RawNumChan = InPixelData.GetNumChannels();
279 Объявляет — int32 RawBitDepth = InPixelData.GetBitDepth();
280 Объявляет — FIntPoint RawSize = InPixelData.GetSize();
282 Объявляет — int64 SizeInBytes = 0;
283 Объявляет — const void* SrcRawDataPtr = nullptr;
285 Объявляет — bool IsFetchOk = InPixelData.GetRawData(SrcRawDataPtr, SizeInBytes);
286 Вызывает check(IsFetchOk)
288 Если (IsFetchOk)
291   Объявляет — TArray64<float> RawData[4];
293   Вызывает check(NumChannels >= 1)
294   Вызывает check(NumChannels <= 4)
296   Цикл — for (int32 ChanIter = 0; ChanIter < 4; ChanIter++)
298     Вызывает RawData[ChanIter].SetNumUninitialized(RawSize.X * RawSize.Y)
301   Объявляет — const double AccumulateBeginTime = FPlatformTime::Seconds();
304   Если (Fmt == EImagePixelType::Color && RawNumChan == 4 && RawBitDepth == 8)
306     Объявляет — const uint8* RawDataPtr = static_cast<const uint8*>(SrcRawDataPtr);
308     Объявляет — static bool bIsReferenceUnpack = false;
309     Если (bIsReferenceUnpack)
312       Цикл — for (int32 Y = 0; Y < RawSize.Y; Y++)
314         Цикл — for (int32 X = 0; X < RawSize.X; X++)
316           Объявляет — int32 ChanReorder[4] = { 2, 1, 0, 3 };
317           Цикл — for (int32 ChanIter = 0; ChanIter < 4; ChanIter++)
319             Объявляет — int32 RawValue = RawDataPtr[(Y*RawSize.X + X)*RawNumChan + ChanIter];
320             Объявляет — float Value = float(RawValue) / 255.0f;
321             Объявляет — int32 Reorder = ChanReorder[ChanIter];
322             Записывает в RawData[Reorder][Y*RawSize.X + X] значение Value
327     Иначе
330       Цикл — for (int32 Y = 0; Y < RawSize.Y; Y++)
332         Объявляет — const uint8* SrcRowDataPtr = &RawDataPtr[Y*RawSize.X*RawNumChan];
334         Объявляет — float* DstRowDataR = &RawData[0][Y*RawSize.X];
335         Объявляет — float* DstRowDataG = &RawData[1][Y*RawSize.X];
336         Объявляет — float* DstRowDataB = &RawData[2][Y*RawSize.X];
337         Объявляет — float* DstRowDataA = &RawData[3][Y*RawSize.X];
339         Объявляет — VectorRegister4Float ColorScale = MakeVectorRegister(1.0f / 255.0f, 1.0f / 255.0f, 1.0f / 255.0f, 1.0f / 255.0f);
342         Цикл — for (int32 X = 0; X < RawSize.X; X++)
344           Объявляет — VectorRegister4Float Color = VectorLoadByte4(&SrcRowDataPtr[X*RawNumChan]);
345           Записывает в Color значение VectorMultiply(Color, ColorScale)
347           Объявляет — const float* RawColorVec = reinterpret_cast<const float *>(&Color);
348           Записывает в DstRowDataR[X] значение RawColorVec[2]
349           Записывает в DstRowDataG[X] значение RawColorVec[1]
350           Записывает в DstRowDataB[X] значение RawColorVec[0]
351           Записывает в DstRowDataA[X] значение RawColorVec[3]
356   Иначе
356     Если (Fmt == EImagePixelType::Float16 && RawNumChan == 4 && RawBitDepth == 16)
358       Объявляет — const uint16* RawDataPtr = static_cast<const uint16*>(SrcRawDataPtr);
361       Цикл — for (int32 Y = 0; Y < RawSize.Y; Y++)
363         Цикл — for (int32 X = 0; X < RawSize.X; X++)
365           Цикл — for (int32 ChanIter = 0; ChanIter < 4; ChanIter++)
367             Объявляет — FFloat16 RawValue;
368             Записывает в RawValue.Encoded значение RawDataPtr[(Y*RawSize.X + X)*RawNumChan + ChanIter]
371             Объявляет — float Value = float(RawValue);
372             Записывает в RawData[ChanIter][Y*RawSize.X + X] значение Value
377     Иначе
377       Если (Fmt == EImagePixelType::Float32 && RawNumChan == 4 && RawBitDepth == 32)
379         Объявляет — const float* RawDataPtr = static_cast<const float*>(SrcRawDataPtr);
382         Цикл — for (int32 Y = 0; Y < RawSize.Y; Y++)
384           Цикл — for (int32 X = 0; X < RawSize.X; X++)
386             Цикл — for (int32 ChanIter = 0; ChanIter < 4; ChanIter++)
388               Объявляет — float Value = RawDataPtr[(Y*RawSize.X + X)*RawNumChan + ChanIter];
389               Записывает в RawData[ChanIter][Y*RawSize.X + X] значение Value
394       Иначе
396         Вызывает check(0)
399   Объявляет — const double AccumulateEndTime = FPlatformTime::Seconds();
401   Объявляет — const float ElapsedMs = float((AccumulateEndTime - AccumulateBeginTime)*1000.0f);
405   Если (AccumulationGamma != 1.0f)
408     Объявляет — float Gamma = AccumulationGamma;
410     Цикл — for (int ChanIter = 0; ChanIter < NumChannels; ChanIter++)
412       Объявляет — float* DstData = RawData[ChanIter].GetData();
413       Объявляет — int32 DstSize = RawSize.X * RawSize.Y;
414       Цикл — for (int32 Iter = 0; Iter < DstSize; Iter++)
416         Записывает в DstData[Iter] значение FMath::Pow(DstData[Iter], Gamma)
421   Объявляет — const double GammaEndTime = FPlatformTime::Seconds();
423   Объявляет — const float ElapsedMs = float((GammaEndTime - AccumulateEndTime)*1000.0f);
427   Цикл — for (int32 ChanIter = 0; ChanIter < NumChannels; ChanIter++)
430     Объявляет — float TileScaleX = 1.0f / float(NumTilesX);
431     Объявляет — float TileScaleY = 1.0f / float(NumTilesY);
433     Объявляет — FVector2D SubpixelOffset;
434     Записывает в SubpixelOffset.X значение (float(InTileX) + InSubpixelOffset.X) * TileScaleX
435     Записывает в SubpixelOffset.Y значение (float(InTileY) + InSubpixelOffset.Y) * TileScaleY
437     Вызывает AccumulateTile(RawData[ChanIter], RawSize.X, RawSize.Y, ChanIter, SubpixelOffset)
```

<a id="sym-510040"></a>

## FImageTileAccumulator::FetchFullImageValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 442 · function

```
void FImageTileAccumulator::FetchFullImageValue(float Rgba[4],const TArray<float> & PlaneScale,int32 FullX,int32 FullY) const
```

AST · строки 442–473

```
444 Объявляет — int32 TileX = static_cast<int32>(FullX) % NumTilesX;
445 Объявляет — int32 TileY = static_cast<int32>(FullY) % NumTilesY;
447 Объявляет — int32 IndexX = static_cast<int32>(FullX) / NumTilesX;
448 Объявляет — int32 IndexY = static_cast<int32>(FullY) / NumTilesY;
450 Записывает в Rgba[0] значение 0.0f
451 Записывает в Rgba[1] значение 0.0f
452 Записывает в Rgba[2] значение 0.0f
453 Записывает в Rgba[3] значение 1.0f
455 Цикл — for (int64 Chan = 0; Chan < NumChannels; Chan++)
457   Объявляет — int32 PlaneId = GetPlaneIndex(TileX, TileY, static_cast<int32>(Chan));
459   Объявляет — float Scale = PlaneScale[PlaneId];
460   Объявляет — float Val = ImagePlanes[PlaneId].ChannelData[IndexY * TileSizeX + IndexX];
462   Записывает в Rgba[Chan] значение Val * Scale
465 Если (AccumulationGamma != 1.0f)
467   Объявляет — float InvGamma = 1.0f / AccumulationGamma;
468   Записывает в Rgba[0] значение FMath::Pow(Rgba[0], InvGamma)
469   Записывает в Rgba[1] значение FMath::Pow(Rgba[1], InvGamma)
470   Записывает в Rgba[2] значение FMath::Pow(Rgba[2], InvGamma)
471   Записывает в Rgba[3] значение FMath::Pow(Rgba[3], InvGamma)
```

<a id="sym-510041"></a>

## FImageTileAccumulator::FetchFinalPlaneScale

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 475 · function

```
void FImageTileAccumulator::FetchFinalPlaneScale(TArray<float> & PlaneScale) const
```

AST · строки 475–484

```
477 Вызывает PlaneScale.SetNum(ImagePlanes.Num())
478 Цикл — for (int32 Index = 0; Index < PlaneScale.Num(); Index++)
480   Объявляет — float Weight = ImagePlanes[Index].AccumulationWeight;
481   Объявляет — float Scale = (Weight != 0.0f) ? 1.0f / Weight : 0.0f;
482   Записывает в PlaneScale[Index] значение Scale
```

<a id="sym-510042"></a>

## FImageTileAccumulator::FetchFinalPixelDataByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 486 · function

```
void FImageTileAccumulator::FetchFinalPixelDataByte(TArray64<FColor> & OutPixelData) const
```

AST · строки 486–509

```
488 Объявляет — int32 FullSizeX = TileSizeX * NumTilesX;
489 Объявляет — int32 FullSizeY = TileSizeY * NumTilesY;
490 Вызывает OutPixelData.SetNumUninitialized(FullSizeX * FullSizeY)
492 Объявляет — TArray<float> PlaneScale;
493 Вызывает FetchFinalPlaneScale(PlaneScale)
495 Цикл — for (int32 FullY = 0L; FullY < FullSizeY; FullY++)
497   Цикл — for (int32 FullX = 0L; FullX < FullSizeX; FullX++)
499     Объявляет — float Rgba[4] = { 0.0f, 0.0f, 0.0f, 1.0f };
501     Вызывает FetchFullImageValue(Rgba, PlaneScale, FullX, FullY)
502     Объявляет — FColor Color = FColor(Rgba[0]*255.0f,Rgba[1]*255.0f,Rgba[2]*255.0f,Rgba[3]*255.0f);
505     Объявляет — int64 DstIndex = int64(FullY) * int64(FullSizeX) + int64(FullX);
506     Записывает в OutPixelData[DstIndex] значение Color
```

<a id="sym-510043"></a>

## FImageTileAccumulator::FetchFinalPixelDataLinearColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Private/MovieRenderTileImage.cpp, строка 511 · function

```
void FImageTileAccumulator::FetchFinalPixelDataLinearColor(TArray64<FLinearColor> & OutPixelData) const
```

AST · строки 511–534

```
513 Объявляет — int32 FullSizeX = TileSizeX * NumTilesX;
514 Объявляет — int32 FullSizeY = TileSizeY * NumTilesY;
515 Вызывает OutPixelData.SetNumUninitialized(FullSizeX * FullSizeY)
517 Объявляет — TArray<float> PlaneScale;
518 Вызывает FetchFinalPlaneScale(PlaneScale)
520 Цикл — for (int32 FullY = 0L; FullY < FullSizeY; FullY++)
522   Цикл — for (int32 FullX = 0L; FullX < FullSizeX; FullX++)
524     Объявляет — float Rgba[4] = { 0.0f, 0.0f, 0.0f, 1.0f };
526     Вызывает FetchFullImageValue(Rgba, PlaneScale, FullX, FullY)
527     Объявляет — FLinearColor Color = FLinearColor(Rgba[0],Rgba[1],Rgba[2],Rgba[3]);
530     Объявляет — int64 DstIndex = int64(FullY) * int64(FullSizeX) + int64(FullX);
531     Записывает в OutPixelData[DstIndex] значение Color
```

<a id="sym-510044"></a>

## UMovieGraphBlueprintLibrary::GetEffectiveFrameRate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 33 · prototype

```
UE_API FFrameRate UMovieGraphBlueprintLibrary::GetEffectiveFrameRate(UMovieGraphGlobalOutputSettingNode * InNode,const FFrameRate & InDefaultRate)
```

[Разбор связанной реализации](symbols-0509.md#sym-508388)

Комментарий исходника

```
If InNode is valid, inspects the provided OutputsettingNode to determine if it wants to override the
Frame Rate, and if so, returns the overwritten frame rate. If nullptr, or it does not have the
bOverride_bUseCustomFrameRate flag set, then InDefaultrate is returned.
@param	InNode			- Optional, setting to inspect for a custom framerate.
@param	InDefaultRate	- The frame rate to use if the node is nullptr or doesn't want to override the rate.
@return					- The effective frame rate (taking into account the node's desire to override it).
```

<a id="sym-510045"></a>

## UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 47 · prototype

```
UE_API FString UMovieGraphBlueprintLibrary::ResolveFilenameFormatArguments(const FString & InFormatString,const FMovieGraphFilenameResolveParams & InParams,FMovieGraphResolveArgs & OutMergedFormatArgs)
```

[Разбор связанной реализации](symbols-0509.md#sym-508386)

Комментарий исходника

```
Takes a Movie Graph format string (in the form of {token}), a list of parameters (which normally come from the running UMovieGraphPipeline) and
resolves them into a file path. Unknown tokens are ignored. Which tokens can be resolved depends on the contents of InParams, tokens from settings
rely on a evaluated config being provided, etc.
@param	InFormatString		- Format string to attempt to resolve. Leave blank if just the format args should be populated.
@param	InParams			- A list of parameters to use as source data for the resolve step. Normally comes from the UMovieGraphPipeline instance,
							- but takes (mostly) POD here to allow using this function outside of the render runtime.
@param	OutMergedFormatArgs - The set of KVP for both filename formats and file metadata that is generated as a result of this. Provided in case you
								- needed to do your own string resolving with the final dataset.
@return						- The resolved file path string. Returns an empty string if InFormatString is blank.
```

<a id="sym-510046"></a>

## UMovieGraphBlueprintLibrary::ResolveFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 54 · prototype

```
UE_API FString UMovieGraphBlueprintLibrary::ResolveFormatArguments(const FString & InFormatString,const FMovieGraphFilenameResolveParams & InParams,FMovieGraphResolveArgs & OutMergedFormatArgs)
```

[Разбор связанной реализации](symbols-0509.md#sym-508387)

Комментарий исходника

```
Functions identically to ResolveFilenameFormatArguments(), with the exception that this variation does not resolve the format string to a
file path (any non-path format string can be provided).
```

<a id="sym-510047"></a>

## UMovieGraphBlueprintLibrary::ResolveVersionNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 62 · prototype

```
UE_API int32 UMovieGraphBlueprintLibrary::ResolveVersionNumber(FMovieGraphFilenameResolveParams InParams,const bool bGetNextVersion=true)
```

[Разбор связанной реализации](symbols-0509.md#sym-508389)

Комментарий исходника

```
If the version number is explicitly specified on the Output Setting node, returns that. Otherwise searches the
output directory for the highest version that already exists (and increments it by one if bGetNextVersion is
true). Returns -1 if the version could not be resolved.
```

<a id="sym-510048"></a>

## UMovieGraphBlueprintLibrary::GetCurrentVersionNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 71 · prototype

```
UE_API int32 UMovieGraphBlueprintLibrary::GetCurrentVersionNumber(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508391)

Комментарий исходника

```
Retrieves the cached version number calculated for the current shot, which depends on where the version token was used in the File Name Output
ie: If {version} comes before {shot_name} then all shots will use the same version number, but if it comes afterwards then each shot may
have a different version (which is the highest number found of that particular shot). This function should retrieve what is used in the
filename writing step either way.
```

<a id="sym-510049"></a>

## UMovieGraphBlueprintLibrary::GetEffectiveOutputResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 81 · prototype

```
UE_API FIntPoint UMovieGraphBlueprintLibrary::GetEffectiveOutputResolution(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float DefaultOverscan=0.0f)
```

[Разбор связанной реализации](symbols-0509.md#sym-508392)

Комментарий исходника

```
In case of overscan percentage being higher than 0, additional pixels are rendered. This function returns the resolution with overscan taken into account.
@param	InEvaluatedGraph	- The evaluated graph that will provide context for resolving the resolution
@param	DefaultOverscan		- The default overscan to use if there are no camera settings that provide an overscan override value, from 0.0 to 1.0
@return						- The output resolution, taking into account overscan
```

<a id="sym-510050"></a>

## UMovieGraphBlueprintLibrary::GetDesiredOutputResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 93 · prototype

```
UE_API FIntPoint UMovieGraphBlueprintLibrary::GetDesiredOutputResolution(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float CameraAspectRatio=0.0f)
```

[Разбор связанной реализации](symbols-0509.md#sym-508393)

Комментарий исходника

```
Gets the desired output resolution for the movie render graph as specified by the user. Does not include overscan, tiling, or aspect ratio constraints,
and is the target resolution that the pipeline will generally output (e.g. when cropping overscan in non-EXR formats). Use GetOverscannedResolution or
GetBackbufferResolution to get resolutions that factor in overscan and tiling, respectively
@param	InEvaluatedGraph	- The evaluated graph that will provide context for resolving the resolution
@param	CameraAspectRatio	- The aspect ratio for the camera. Set to zero if you want to adapt to the output resolution's 
							  aspect ratio (otherwise resolution may be adapted to fit aspect ratio based on config settings).
@return						- The desired output resolution
```

<a id="sym-510051"></a>

## UMovieGraphBlueprintLibrary::GetOverscannedResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 104 · prototype

```
UE_API FIntPoint UMovieGraphBlueprintLibrary::GetOverscannedResolution(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float DefaultOverscan=0.0f,float CameraAspectRatio=0.0f)
```

[Разбор связанной реализации](symbols-0509.md#sym-508394)

Комментарий исходника

```
Gets the desired output resolution scaled by any configured overscan for the movie render graph
@param	InEvaluatedGraph	- The evaluated graph that will provide context for resolving the resolution
@param	DefaultOverscan		- The default overscan to use if there are no camera settings that provide an overscan override value, from 0.0 to 1.0
@param	CameraAspectRatio	- The aspect ratio for the camera. Set to zero if you want to adapt to the output resolution's
							  aspect ratio (otherwise resolution may be adapted to fit aspect ratio based on config settings).
@return						- The overscan-scaled resolution
```

<a id="sym-510052"></a>

## UMovieGraphBlueprintLibrary::GetBackbufferResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 115 · prototype

```
UE_API FIntPoint UMovieGraphBlueprintLibrary::GetBackbufferResolution(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float DefaultOverscan=0.0f,float CameraAspectRatio=0.0f)
```

[Разбор связанной реализации](symbols-0509.md#sym-508395)

Комментарий исходника

```
Gets the resolution that frames will actually be rendered at in MRG, which includes factors such as overscan and tiling
@param	InEvaluatedGraph	- The evaluated graph that will provide context for resolving the resolution
@param	DefaultOverscan		- The default overscan to use if there are no camera settings that provide an overscan override value, from 0.0 to 1.0
@param	CameraAspectRatio	- The aspect ratio for the camera. Set to zero if you want to adapt to the output resolution's
							  aspect ratio (otherwise resolution may be adapted to fit aspect ratio based on config settings).
@return						- The resolution of a rendered frame
```

<a id="sym-510053"></a>

## UMovieGraphBlueprintLibrary::GetOverscanCropRectangle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 126 · prototype

```
UE_API FIntRect UMovieGraphBlueprintLibrary::GetOverscanCropRectangle(UMovieGraphEvaluatedConfig * InEvaluatedGraph,float DefaultOverscan=0.0f,float CameraAspectRatio=0.0f)
```

[Разбор связанной реализации](symbols-0509.md#sym-508396)

Комментарий исходника

```
Gets a rectangle that will crop out any overscan applied to the scene. If there is no overscan, the rectangle returned will match the backbuffer rectangle
@param InEvaluatedGraph		- The evaluated graph that will provide context for resolving the resolution
@param DefaultOverscan		- The default overscan to use if there are no camera settings that provide an overscan override value, from 0.0 to 1.0
@param	CameraAspectRatio	- The aspect ratio for the camera. Set to zero if you want to adapt to the output resolution's
							  aspect ratio (otherwise resolution may be adapted to fit aspect ratio based on config settings).
@return						- The crop rectangle, which will have a resolution matching the requested output resolution
```

<a id="sym-510054"></a>

## UMovieGraphBlueprintLibrary::GetJobName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 133 · prototype

```
UE_API FText UMovieGraphBlueprintLibrary::GetJobName(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508397)

Комментарий исходника

```
Gets the name of the current job.
@param	InMovieGraphPipeline	 - The pipeline to get the job name from.
```

<a id="sym-510055"></a>

## UMovieGraphBlueprintLibrary::GetJobAuthor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 140 · prototype

```
UE_API FText UMovieGraphBlueprintLibrary::GetJobAuthor(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508398)

Комментарий исходника

```
Gets the author of the current job, or the logged in user's username if the job has no specified author.
@param	InMovieGraphPipeline	 - The pipeline to get the job author from.
```

<a id="sym-510056"></a>

## UMovieGraphBlueprintLibrary::GetCompletionPercentage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 144 · prototype

```
UE_API float UMovieGraphBlueprintLibrary::GetCompletionPercentage(const UMovieGraphPipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508399)

Комментарий исходника

```
Gets the completion percent of the Pipeline in 0-1
```

<a id="sym-510057"></a>

## UMovieGraphBlueprintLibrary::GetOverallOutputFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 153 · prototype

```
UE_API void UMovieGraphBlueprintLibrary::GetOverallOutputFrames(const UMovieGraphPipeline * InMovieGraphPipeline,int32 & OutCurrentIndex,int32 & OutTotalCount)
```

[Разбор связанной реализации](symbols-0509.md#sym-508400)

Комментарий исходника

```
Determines the overall current frame number and total number of frames.
@param	InMovieGraphPipeline	- The pipeline to get the frame information from.
@param	OutCurrentIndex			- The current frame number.
@param	OutTotalCount			- The total number of frames.
```

<a id="sym-510058"></a>

## UMovieGraphBlueprintLibrary::GetJobInitializationTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 160 · prototype

```
UE_API FDateTime UMovieGraphBlueprintLibrary::GetJobInitializationTime(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508401)

Комментарий исходника

```
Gets the time the job was initialized.
@param	InMovieGraphPipeline	- The pipeline to get the job initialization time from.
```

<a id="sym-510059"></a>

## UMovieGraphBlueprintLibrary::GetEstimatedTimeRemaining

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 171 · prototype

```
UE_API bool UMovieGraphBlueprintLibrary::GetEstimatedTimeRemaining(const UMovieGraphPipeline * InMovieGraphPipeline,FTimespan & OutEstimate)
```

[Разбор связанной реализации](symbols-0509.md#sym-508402)

Комментарий исходника

```
Get the estimated amount of time remaining for the current pipeline. Based on looking at the total
amount of samples to render vs. how many have been completed so far. Inaccurate when Time Dilation
is used, and gets more accurate over the course of the render.
@param	InMovieGraphPipeline	- The pipeline to get the time estimate from.
@param	OutEstimate				- The resulting estimate, or FTimespan() if estimate is not valid.
@return							- True if a valid estimate can be calculated, or false if it is not ready yet (ie: not enough samples rendered)
```

<a id="sym-510060"></a>

## UMovieGraphBlueprintLibrary::GetPipelineState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 179 · prototype

```
UE_API EMovieRenderPipelineState UMovieGraphBlueprintLibrary::GetPipelineState(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508403)

Комментарий исходника

```
Get the current state of the specified pipeline. See EMovieRenderPipelineState for more detail about each state.
@param	InMovieGraphPipeline	- The pipeline to get the state for.
@return							- The current state.
```

<a id="sym-510061"></a>

## UMovieGraphBlueprintLibrary::GetCurrentSegmentState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 186 · prototype

```
UE_API EMovieRenderShotState UMovieGraphBlueprintLibrary::GetCurrentSegmentState(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508404)

Комментарий исходника

```
Gets the state of the segment (shot) currently being rendered.
@param	InMovieGraphPipeline	- The pipeline to get segment information from.
```

<a id="sym-510062"></a>

## UMovieGraphBlueprintLibrary::GetCurrentSegmentName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 193 · prototype

```
UE_API void UMovieGraphBlueprintLibrary::GetCurrentSegmentName(const UMovieGraphPipeline * InMovieGraphPipeline,FText & OutOuterName,FText & OutInnerName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508405)

Комментарий исходника

```
Gets the name of the segment (shot) currently being rendered.
@param	InMovieGraphPipeline	- The pipeline to get segment information from.
```

<a id="sym-510063"></a>

## UMovieGraphBlueprintLibrary::GetOverallSegmentCounts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 200 · prototype

```
UE_API void UMovieGraphBlueprintLibrary::GetOverallSegmentCounts(const UMovieGraphPipeline * InMovieGraphPipeline,int32 & OutCurrentIndex,int32 & OutTotalCount)
```

[Разбор связанной реализации](symbols-0509.md#sym-508406)

Комментарий исходника

```
Gets the number of segments (shots) that will be rendered.
@param	InMovieGraphPipeline	- The pipeline to get segment information from.
```

<a id="sym-510064"></a>

## UMovieGraphBlueprintLibrary::GetCurrentSegmentWorkMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 207 · prototype

```
UE_API FMoviePipelineSegmentWorkMetrics UMovieGraphBlueprintLibrary::GetCurrentSegmentWorkMetrics(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508407)

Комментарий исходника

```
Gets the work metrics for the segment (shot) that is currently being rendered.
@param	InMovieGraphPipeline	- The pipeline to get segment information from.
```

<a id="sym-510065"></a>

## UMovieGraphBlueprintLibrary::GetRootTimecode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 214 · prototype

```
UE_API FTimecode UMovieGraphBlueprintLibrary::GetRootTimecode(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508408)

Комментарий исходника

```
Gets the timecode of the current render at the root (sequence) level.
@param	InMovieGraphPipeline	- The pipeline to get timecode information from.
```

<a id="sym-510066"></a>

## UMovieGraphBlueprintLibrary::GetRootFrameNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 221 · prototype

```
UE_API FFrameNumber UMovieGraphBlueprintLibrary::GetRootFrameNumber(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508409)

Комментарий исходника

```
Gets the frame number of the current render at the root (sequence) level.
@param	InMovieGraphPipeline	- The pipeline to get frame number information from.
```

<a id="sym-510067"></a>

## UMovieGraphBlueprintLibrary::GetCurrentShotTimecode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 228 · prototype

```
UE_API FTimecode UMovieGraphBlueprintLibrary::GetCurrentShotTimecode(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508410)

Комментарий исходника

```
Gets the timecode of the current render at the shot level.
@param	InMovieGraphPipeline	- The pipeline to get timecode information from.
```

<a id="sym-510068"></a>

## UMovieGraphBlueprintLibrary::GetCurrentShotFrameNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 235 · prototype

```
UE_API FFrameNumber UMovieGraphBlueprintLibrary::GetCurrentShotFrameNumber(const UMovieGraphPipeline * InMovieGraphPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508411)

Комментарий исходника

```
Gets the frame number of the current render at the shot level.
@param	InMovieGraphPipeline	- The pipeline to get frame number information from.
```

<a id="sym-510069"></a>

## UMovieGraphBlueprintLibrary::GetCurrentFocusDistance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 242 · prototype

```
UE_API float UMovieGraphBlueprintLibrary::GetCurrentFocusDistance(const UMovieGraphPipeline * InMovieGraphPipeline,int32 InCameraIndex=-1)
```

[Разбор связанной реализации](symbols-0509.md#sym-508412)

Комментарий исходника

```
Gets the focus distance for the camera currently in use.
@param	InMovieGraphPipeline	- The pipeline to get the camera information from.
```

<a id="sym-510070"></a>

## UMovieGraphBlueprintLibrary::GetCurrentFocalLength

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 249 · prototype

```
UE_API float UMovieGraphBlueprintLibrary::GetCurrentFocalLength(const UMovieGraphPipeline * InMovieGraphPipeline,int32 InCameraIndex=-1)
```

[Разбор связанной реализации](symbols-0509.md#sym-508413)

Комментарий исходника

```
Gets the focal length for the camera currently in use.
@param	InMovieGraphPipeline	- The pipeline to get the camera information from.
```

<a id="sym-510071"></a>

## UMovieGraphBlueprintLibrary::GetCurrentAperture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 256 · prototype

```
UE_API float UMovieGraphBlueprintLibrary::GetCurrentAperture(const UMovieGraphPipeline * InMovieGraphPipeline,int32 InCameraIndex=-1)
```

[Разбор связанной реализации](symbols-0509.md#sym-508414)

Комментарий исходника

```
Gets the aperture for the camera currently in use.
@param	InMovieGraphPipeline	- The pipeline to get the camera information from.
```

<a id="sym-510072"></a>

## UMovieGraphBlueprintLibrary::GetCurrentCineCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 263 · prototype

```
UE_API UCineCameraComponent * UMovieGraphBlueprintLibrary::GetCurrentCineCamera(const UMovieGraphPipeline * InMovieGraphPipeline,int32 InCameraIndex=-1)
```

[Разбор связанной реализации](symbols-0509.md#sym-508415)

Комментарий исходника

```
Gets the currently active cine camera, or nullptr if one was not found.
@param	InMovieGraphPipeline	- The pipeline to get the camera from.
```

<a id="sym-510073"></a>

## UMovieGraphBlueprintLibrary::NamedResolutionFromProfile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 272 · prototype

```
UE_API FMovieGraphNamedResolution UMovieGraphBlueprintLibrary::NamedResolutionFromProfile(const FName & InResolutionProfileName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508416)

Комментарий исходника

```
Create a Named Resolution from the profile name. Throws a Kismet Exception if the profile name isn't found.
The known profiles can be found in UMovieGraphProjectSettings's CDO.
```

<a id="sym-510074"></a>

## UMovieGraphBlueprintLibrary::IsNamedResolutionValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 279 · prototype

```
UE_API bool UMovieGraphBlueprintLibrary::IsNamedResolutionValid(const FName & InResolutionProfileName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508417)

Комментарий исходника

```
Utility function for checking if a given resolution profile name is valid, since NamedResolutionFromProfile
will throw a kismet exception, but blueprints can't actually try/catch them.
```

<a id="sym-510075"></a>

## UMovieGraphBlueprintLibrary::NamedResolutionFromSize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 285 · prototype

```
UE_API FMovieGraphNamedResolution UMovieGraphBlueprintLibrary::NamedResolutionFromSize(const int32 InResX,const int32 InResY)
```

[Разбор связанной реализации](symbols-0509.md#sym-508418)

Комментарий исходника

```
Create a Named Resolution from the given resolution. Given named resolution will be named "Custom".
```

<a id="sym-510076"></a>

## UMovieGraphBlueprintLibrary::GetCurrentExecutorShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 291 · prototype

```
UE_API UMoviePipelineExecutorShot * UMovieGraphBlueprintLibrary::GetCurrentExecutorShot(const UMovieGraphPipeline * InMoviePipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508419)

Комментарий исходника

```
Gets the current shot being rendered by the graph (could be nullptr if rendering hasn't started or has moved to Finalize!)
```

<a id="sym-510077"></a>

## UMovieGraphBlueprintLibrary::GetCurrentPlayWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBlueprintLibrary.h, строка 298 · prototype

```
UE_API UWorld * UMovieGraphBlueprintLibrary::GetCurrentPlayWorld()
```

[Разбор связанной реализации](symbols-0509.md#sym-508420)

Комментарий исходника

```
Returns the current play world (PIE or Game). Useful when a Blueprint does not have a world context object,
such as in MovieGraphScriptBase callbacks. Returns nullptr if no play world is active.
```

<a id="sym-510078"></a>

## UMovieGraphBurnInWidget::UpdateForGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphBurnInWidget.h, строка 26 · prototype

```
UE_API void UMovieGraphBurnInWidget::UpdateForGraph(UMovieGraphPipeline * InGraphPipeline,UMovieGraphEvaluatedConfig * InEvaluatedConfig,int32 InCameraIndex,const FString & CameraName)
```

Явное объявление · строки 26–26

```
26 Объявляет событие UMovieGraphBurnInWidget::UpdateForGraph для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-510079"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMovieGraphVariableChanged,class UMovieGraphMember *)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphVariableChanged,class UMovieGraphMember *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510080"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMovieGraphInputChanged,class UMovieGraphMember *)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphInputChanged,class UMovieGraphMember *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510081"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 23 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMovieGraphOutputChanged,class UMovieGraphMember *)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphOutputChanged,class UMovieGraphMember *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510082"></a>

## UMovieGraphMember::UMovieGraphMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 35 · prototype

```
UMovieGraphMember::UMovieGraphMember()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510083"></a>

## UMovieGraphMember::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 38 · prototype

```
UE_API UMovieGraphConfig * UMovieGraphMember::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508449)

Комментарий исходника

```
Gets the graph that owns this member, or nullptr if one was not found.
```

<a id="sym-510084"></a>

## UMovieGraphMember::GetMemberName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 42 · function

```
FString UMovieGraphMember::GetMemberName() const
```

AST · строки 42–42

```
42 Возвращает Name
```

<a id="sym-510085"></a>

## UMovieGraphMember::SetMemberName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 46 · prototype

```
UE_API bool UMovieGraphMember::SetMemberName(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508450)

Комментарий исходника

```
Sets the name of this member. Returns true if the rename was successful, else false.
```

<a id="sym-510086"></a>

## UMovieGraphMember::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 53 · prototype

```
UE_API bool UMovieGraphMember::CanRename(const FText & InNewName,FText & OutError) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508451)

Комментарий исходника

```
Determines if this member can be renamed to the specified name. If the rename is not possible, returns false
and OutError is populated with the reason, else returns true.
```

<a id="sym-510087"></a>

## UMovieGraphMember::GetGuid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 57 · function

```
const FGuid & UMovieGraphMember::GetGuid() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Guid
```

<a id="sym-510088"></a>

## UMovieGraphMember::SetGuid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 60 · function

```
void UMovieGraphMember::SetGuid(const FGuid & InGuid)
```

Выполняет присваивание Guid из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в Guid значение InGuid
```

<a id="sym-510089"></a>

## UMovieGraphMember::IsDeletable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 64 · function

```
bool UMovieGraphMember::IsDeletable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-510090"></a>

## UMovieGraphMember::IsEditable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 68 · function

```
bool UMovieGraphMember::IsEditable() const
```

AST · строки 68–68

```
68 Возвращает bIsEditable
```

<a id="sym-510091"></a>

## UMovieGraphMember::IsUniqueNameInMemberArray

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 73 · function

```
bool UMovieGraphMember::IsUniqueNameInMemberArray(const FText & InName,const TArray<T * > & InMemberArray) const
```

AST · строки 73–85

```
75 Объявляет — const FString NameString = InName.ToString();
77 Объявляет — const bool bExists = InMemberArray.ContainsByPredicate([&NameString](const T* Member) { return Member->GetMemberName() == NameString; });
84 Возвращает !bExists || (NameString == Name)
```

<a id="sym-510092"></a>

## UMovieGraphMember::IsUniqueNameInMemberArray::__anon604f20b30102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 78 · function

```
UMovieGraphMember::IsUniqueNameInMemberArray::__anon604f20b30102(const T* Member)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [&NameString]
79 Возвращает Member->GetMemberName() == NameString
```

<a id="sym-510093"></a>

## UMovieGraphVariable::UMovieGraphVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 122 · prototype

```
UMovieGraphVariable::UMovieGraphVariable()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510094"></a>

## UMovieGraphVariable::IsGlobal

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 126 · prototype

```
UE_API bool UMovieGraphVariable::IsGlobal() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508452)

Комментарий исходника

```
Returns true if this variable is a global variable.
```

<a id="sym-510095"></a>

## UMovieGraphVariable::GetCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 130 · prototype

```
UE_API const FString & UMovieGraphVariable::GetCategory() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508453)

Комментарий исходника

```
Gets the category (if any) assigned to this variable.
```

<a id="sym-510096"></a>

## UMovieGraphVariable::SetCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 137 · prototype

```
UE_API void UMovieGraphVariable::SetCategory(const FString & InNewCategory)
```

[Разбор связанной реализации](symbols-0509.md#sym-508454)

Комментарий исходника

```
Sets the variable to the provided category. Be aware that the category provided here may not be the final category set on the
variable (InNewCategory will be put through FName::NameToDisplayString().
```

<a id="sym-510097"></a>

## UMovieGraphVariable::IsDeletable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 140 · prototype

```
UE_API bool UMovieGraphVariable::IsDeletable() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508460)

Комментарий исходника

```
~ Begin UMovieGraphMember interface
```

<a id="sym-510098"></a>

## UMovieGraphVariable::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 141 · prototype

```
UE_API bool UMovieGraphVariable::CanRename(const FText & InNewName,FText & OutError) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508461)

<a id="sym-510099"></a>

## UMovieGraphVariable::SetMemberName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 142 · prototype

```
UE_API bool UMovieGraphVariable::SetMemberName(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508462)

<a id="sym-510100"></a>

## UMovieGraphVariable::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 149 · prototype

```
UE_API void UMovieGraphVariable::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0509.md#sym-508463)

Комментарий исходника

```
~ Begin UObject overrides
```

<a id="sym-510101"></a>

## UMovieGraphGlobalVariable::UMovieGraphGlobalVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 169 · prototype

```
UE_API UMovieGraphGlobalVariable::UMovieGraphGlobalVariable()
```

[Разбор связанной реализации](symbols-0509.md#sym-508464)

<a id="sym-510102"></a>

## UMovieGraphGlobalVariable::UpdateValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 172 · prototype

```
void UMovieGraphGlobalVariable::UpdateValue(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphPipeline * InPipeline)
```

Явное объявление · строки 172–172

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-510103"></a>

## UMovieGraphGlobalVariable::IsDeletable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 175 · prototype

```
UE_API bool UMovieGraphGlobalVariable::IsDeletable() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508465)

Комментарий исходника

```
~ Begin UMovieGraphMember interface
```

<a id="sym-510104"></a>

## UMovieGraphGlobalVariable::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 176 · prototype

```
UE_API bool UMovieGraphGlobalVariable::CanRename(const FText & InNewName,FText & OutError) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508466)

<a id="sym-510105"></a>

## UMovieGraphGlobalVariable_ShotName::UMovieGraphGlobalVariable_ShotName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 186 · prototype

```
UMovieGraphGlobalVariable_ShotName::UMovieGraphGlobalVariable_ShotName()
```

[Разбор связанной реализации](symbols-0509.md#sym-508467)

<a id="sym-510106"></a>

## UMovieGraphGlobalVariable_ShotName::UpdateValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 187 · prototype

```
void UMovieGraphGlobalVariable_ShotName::UpdateValue(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphPipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508475)

<a id="sym-510107"></a>

## UMovieGraphGlobalVariable_SequenceName::UMovieGraphGlobalVariable_SequenceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 196 · prototype

```
UMovieGraphGlobalVariable_SequenceName::UMovieGraphGlobalVariable_SequenceName()
```

[Разбор связанной реализации](symbols-0509.md#sym-508469)

<a id="sym-510108"></a>

## UMovieGraphGlobalVariable_SequenceName::UpdateValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 197 · prototype

```
void UMovieGraphGlobalVariable_SequenceName::UpdateValue(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphPipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508476)

<a id="sym-510109"></a>

## UMovieGraphGlobalVariable_FrameNumber::UMovieGraphGlobalVariable_FrameNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 206 · prototype

```
UMovieGraphGlobalVariable_FrameNumber::UMovieGraphGlobalVariable_FrameNumber()
```

[Разбор связанной реализации](symbols-0509.md#sym-508471)

<a id="sym-510110"></a>

## UMovieGraphGlobalVariable_FrameNumber::UpdateValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 207 · prototype

```
void UMovieGraphGlobalVariable_FrameNumber::UpdateValue(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphPipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508477)

<a id="sym-510111"></a>

## UMovieGraphGlobalVariable_CameraName::UMovieGraphGlobalVariable_CameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 216 · prototype

```
UMovieGraphGlobalVariable_CameraName::UMovieGraphGlobalVariable_CameraName()
```

[Разбор связанной реализации](symbols-0509.md#sym-508473)

<a id="sym-510112"></a>

## UMovieGraphGlobalVariable_CameraName::UpdateValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 217 · prototype

```
void UMovieGraphGlobalVariable_CameraName::UpdateValue(const FMovieGraphTraversalContext * InTraversalContext,const UMovieGraphPipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508478)

<a id="sym-510113"></a>

## UMovieGraphInput::UMovieGraphInput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 243 · prototype

```
UMovieGraphInput::UMovieGraphInput()
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510114"></a>

## UMovieGraphInput::IsDeletable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 246 · prototype

```
UE_API bool UMovieGraphInput::IsDeletable() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508479)

Комментарий исходника

```
~ Begin UMovieGraphMember interface
```

<a id="sym-510115"></a>

## UMovieGraphInput::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 247 · prototype

```
UE_API bool UMovieGraphInput::CanRename(const FText & InNewName,FText & OutError) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508480)

<a id="sym-510116"></a>

## UMovieGraphInput::SetMemberName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 248 · prototype

```
UE_API bool UMovieGraphInput::SetMemberName(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508481)

<a id="sym-510117"></a>

## UMovieGraphInput::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 256 · prototype

```
UE_API void UMovieGraphInput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0509.md#sym-508482)

Комментарий исходника

```
~ Begin UObject overrides
```

<a id="sym-510118"></a>

## UMovieGraphOutput::UMovieGraphOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 270 · prototype

```
UMovieGraphOutput::UMovieGraphOutput()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510119"></a>

## UMovieGraphOutput::IsDeletable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 273 · prototype

```
UE_API bool UMovieGraphOutput::IsDeletable() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508483)

Комментарий исходника

```
~ Begin UMovieGraphMember interface
```

<a id="sym-510120"></a>

## UMovieGraphOutput::CanRename

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 274 · prototype

```
UE_API bool UMovieGraphOutput::CanRename(const FText & InNewName,FText & OutError) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508484)

<a id="sym-510121"></a>

## UMovieGraphOutput::SetMemberName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 275 · prototype

```
UE_API bool UMovieGraphOutput::SetMemberName(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508485)

<a id="sym-510122"></a>

## UMovieGraphOutput::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 283 · prototype

```
UE_API void UMovieGraphOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0509.md#sym-508486)

Комментарий исходника

```
~ Begin UObject overrides
```

<a id="sym-510123"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 289 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnMovieGraphChanged)
```

Явное объявление · строки 289–289

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-510124"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 290 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnMovieGraphVariablesChanged)
```

Явное объявление · строки 290–290

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphVariablesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-510125"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 291 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMovieGraphInputAdded,UMovieGraphInput *)
```

Явное объявление · строки 291–291

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphInputAdded,UMovieGraphInput *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510126"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 292 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMovieGraphOutputAdded,UMovieGraphOutput *)
```

Явное объявление · строки 292–292

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphOutputAdded,UMovieGraphOutput *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510127"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 293 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMovieGraphNodesDeleted,TArray<UMovieGraphNode * >)
```

Явное объявление · строки 293–293

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphNodesDeleted,TArray<UMovieGraphNode * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510128"></a>

## FMovieGraphEvaluatedBranchConfig::GetNodeByClassExactMatch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 315 · function

```
UMovieGraphNode * FMovieGraphEvaluatedBranchConfig::GetNodeByClassExactMatch(const TSubclassOf<UMovieGraphNode> & InClass,const FString & InName) const
```

AST · строки 315–329

```
317 Если (const FMovieGraphEvaluatedSettingsStack* FoundStack = NamedNodes.Find(InName))
319   Перебор — for (const TObjectPtr<UMovieGraphNode>& Instance : FoundStack->NodeInstances)
321     Если (Instance && Instance->GetClass() == InClass)
323       Возвращает Instance
328 Возвращает nullptr
```

<a id="sym-510129"></a>

## FMovieGraphEvaluatedBranchConfig::GetNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 331 · function

```
TArray<TObjectPtr<UMovieGraphNode>> FMovieGraphEvaluatedBranchConfig::GetNodes() const
```

AST · строки 331–340

```
333 Объявляет — TArray<TObjectPtr<UMovieGraphNode>> AllNodeInstances;
334 Перебор — for (const TPair<FString, FMovieGraphEvaluatedSettingsStack>& KVP : NamedNodes)
336   Вызывает AllNodeInstances.Append(KVP.Value.NodeInstances)
339 Возвращает AllNodeInstances
```

<a id="sym-510130"></a>

## FMovieGraphEvaluatedBranchConfig::RemoveNodesOfType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 343 · function

```
void FMovieGraphEvaluatedBranchConfig::RemoveNodesOfType(const TSubclassOf<UMovieGraphNode> & InClass)
```

AST · строки 343–366

```
346 Объявляет — TArray<FString> InstanceNamesToRemove;
348 Перебор — for (TTuple<FString, FMovieGraphEvaluatedSettingsStack>& SettingsPair : NamedNodes)
350   Вызывает SettingsPair.Value.NodeInstances.RemoveAll([InClass](const TObjectPtr<UMovieGraphNode>& NodeInstance) { return NodeInstance && (NodeInstance->GetClass() == InClass); })
356   Если (SettingsPair.Value.NodeInstances.IsEmpty())
358     Вызывает InstanceNamesToRemove.Add(SettingsPair.Key)
362 Перебор — for (const FString& KeyToRemove : InstanceNamesToRemove)
364   Вызывает NamedNodes.Remove(KeyToRemove)
```

<a id="sym-510131"></a>

## FMovieGraphEvaluatedBranchConfig::RemoveNodesOfType::__anon604f20b30202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 351 · function

```
FMovieGraphEvaluatedBranchConfig::RemoveNodesOfType::__anon604f20b30202(const TObjectPtr<UMovieGraphNode>& NodeInstance)
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — [InClass]
352 Возвращает NodeInstance && (NodeInstance->GetClass() == InClass)
```

<a id="sym-510132"></a>

## UMovieGraphEvaluatedConfig::GetBranchNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 462 · function

```
const TArray<FName> UMovieGraphEvaluatedConfig::GetBranchNames() const
```

AST · строки 462–467

```
464 Объявляет — TArray<FName> OutKeys;
465 Вызывает BranchConfigMapping.GenerateKeyArray(OutKeys)
466 Возвращает OutKeys
```

<a id="sym-510133"></a>

## UMovieGraphEvaluatedConfig::GetSettingForBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 470 · function

```
UMovieGraphSettingNode * UMovieGraphEvaluatedConfig::GetSettingForBranch(UClass * InClass,const FName InBranchName,bool bIncludeCDOs=true,bool bExactMatch=false) const
```

AST · строки 470–479

```
472 Объявляет — TArray<UMovieGraphSettingNode*> AllSettings = GetSettingsForBranch(InClass, InBranchName, bIncludeCDOs, bExactMatch);
473 Если (AllSettings.Num() > 0)
475   Возвращает AllSettings[0]
478 Возвращает nullptr
```

<a id="sym-510134"></a>

## UMovieGraphEvaluatedConfig::GetSettingsForBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 482 · function

```
TArray<UMovieGraphSettingNode * > UMovieGraphEvaluatedConfig::GetSettingsForBranch(UClass * InClass,const FName InBranchName,bool bIncludeCDOs=true,bool bExactMatch=false) const
```

AST · строки 482–509

```
484 Объявляет — const FMovieGraphEvaluatedBranchConfig* BranchConfig = BranchConfigMapping.Find(InBranchName);
485 Вызывает ensureMsgf(BranchConfig, TEXT("Failed to find branch mapping for Branch: %s"), *InBranchName.ToString())
487 Объявляет — TArray<UMovieGraphSettingNode*> ResultNodes;
488 Если (BranchConfig)
491   Перебор — for (const TObjectPtr<UMovieGraphNode>& Node : BranchConfig->GetNodes())
493     Объявляет — bool bMatches = bExactMatch ? Node->GetClass() == InClass : Node->IsA(InClass);
494     Если (bMatches)
496       Вызывает ResultNodes.Add(Cast<UMovieGraphSettingNode>(Node.Get()))
503 Если (bIncludeCDOs && ResultNodes.Num() == 0)
505   Вызывает ResultNodes.Add(Cast<UMovieGraphSettingNode>(InClass->GetDefaultObject()))
508 Возвращает ResultNodes
```

<a id="sym-510135"></a>

## UMovieGraphEvaluatedConfig::GetSettingsImplementing

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 513 · function

```
TArray<InterfaceType * > UMovieGraphEvaluatedConfig::GetSettingsImplementing(const UClass * InInterfaceClass,const FName InBranchName) const
```

AST · строки 513–534

```
515 Объявляет — const FMovieGraphEvaluatedBranchConfig* BranchConfig = BranchConfigMapping.Find(InBranchName);
516 Вызывает ensureMsgf(BranchConfig, TEXT("Failed to find branch mapping for Branch: %s"), *InBranchName.ToString())
518 Объявляет — TArray<InterfaceType*> ResultNodes;
519 Если (BranchConfig)
521   Перебор — for (const TObjectPtr<UMovieGraphNode>& Node : BranchConfig->GetNodes())
523     Если (Node->GetClass()->ImplementsInterface(InInterfaceClass))
525       Если (InterfaceType* CastNode = Cast<InterfaceType>(Node.Get()))
527         Вызывает ResultNodes.Add(CastNode)
533 Возвращает ResultNodes
```

<a id="sym-510136"></a>

## UMovieGraphEvaluatedConfig::GetSettingForBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 537 · function

```
NodeType * UMovieGraphEvaluatedConfig::GetSettingForBranch(const FName InBranchName,bool bIncludeCDOs=true,bool bExactMatch=false) const
```

AST · строки 537–540

```
539 Возвращает Cast<NodeType>(GetSettingForBranch(NodeType::StaticClass(), InBranchName, bIncludeCDOs, bExactMatch))
```

<a id="sym-510137"></a>

## UMovieGraphEvaluatedConfig::GetSettingsForBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 543 · function

```
TArray<NodeType * > UMovieGraphEvaluatedConfig::GetSettingsForBranch(const FName InBranchName,bool bIncludeCDOs=true,bool bExactMatch=false) const
```

AST · строки 543–555

```
545 Объявляет — TArray<UMovieGraphSettingNode*> UntypedResults = GetSettingsForBranch(NodeType::StaticClass(), InBranchName, bIncludeCDOs, bExactMatch);
547 Объявляет — TArray<TObjectPtr<NodeType>> ResultNodes;
548 Вызывает ResultNodes.Reserve(UntypedResults.Num())
549 Перебор — for (UMovieGraphSettingNode* UntypedNode : UntypedResults)
551   Вызывает ResultNodes.Add(Cast<NodeType>(UntypedNode))
554 Возвращает ResultNodes
```

<a id="sym-510138"></a>

## UMovieGraphEvaluatedConfig::GetVariableValueByName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 567 · prototype

```
bool UMovieGraphEvaluatedConfig::GetVariableValueByName(const FString & InVariableName,UMovieGraphValueContainer * & OutVariableValue) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508487)

Комментарий исходника

```
Gets a variable's value via a "value container". This container lets you fetch the variable's value in its native form, rather than being
forced into a string (see GetVariableStringValueByName()). The variable's value is returned from the container via any of its GetValue*()
methods, like GetValueFloat().

Returns true if a variable with the provided name exists, else false. If the variable does not exist, the value container will be initialized
to an empty one, which defaults to containing a float with value 0. The evaluated graph does not store a reference to this value container, so
if used outside of blueprints, be sure to keep a reference to it in order to prevent it from being garbage collected.
```

<a id="sym-510139"></a>

## UMovieGraphEvaluatedConfig::GetVariableStringValueByName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 577 · prototype

```
bool UMovieGraphEvaluatedConfig::GetVariableStringValueByName(const FString & InVariableName,const FString & InDefaultValue,FString & OutVariableValue) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508488)

Комментарий исходника

```
Convenience function to get a variable's string value, instead of its value container (see GetVariableValueByName()). Uses the provided
default value if a variable by the given name does not exist. For variables that aren't string-typed, this provides the serialized
representation of the variable value. Returns true if a variable with the provided name exists, else false.
```

<a id="sym-510140"></a>

## UMovieGraphEvaluatedConfig::GetEvaluatedGraphs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 584 · prototype

```
const TArray<UMovieGraphConfig * > & UMovieGraphEvaluatedConfig::GetEvaluatedGraphs() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508489)

Комментарий исходника

```
Gets all of the graphs that were included in the evaluation process.
```

<a id="sym-510141"></a>

## IMovieGraphTraversableObject::Merge

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 624 · function

```
void IMovieGraphTraversableObject::Merge(const IMovieGraphTraversableObject * InSourceObject)
```

AST · строки 624–624

```
624 Пустое тело функции.
```

<a id="sym-510142"></a>

## IMovieGraphTraversableObject::GetMergedProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 632 · function

```
TArray<TPair<FString,FString>> IMovieGraphTraversableObject::GetMergedProperties() const
```

AST · строки 632–632

```
632 Возвращает {}
```

<a id="sym-510143"></a>

## UMovieGraphConfig::UMovieGraphConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 646 · prototype

```
UE_API UMovieGraphConfig::UMovieGraphConfig()
```

[Разбор связанной реализации](symbols-0509.md#sym-508490)

<a id="sym-510144"></a>

## UMovieGraphConfig::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 654 · prototype

```
UMovieGraphConfig::DECLARE_DELEGATE_RetVal_TwoParams(bool,FVisitNodesCallback,UMovieGraphNode *,const UMovieGraphPin *)
```

Явное объявление · строки 654–654

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FVisitNodesCallback,UMovieGraphNode *,const UMovieGraphPin *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-510145"></a>

## UMovieGraphConfig::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 657 · prototype

```
UE_API void UMovieGraphConfig::PostLoad()
```

[Разбор связанной реализации](symbols-0509.md#sym-508491)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-510146"></a>

## UMovieGraphConfig::AddLabeledEdge

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 666 · prototype

```
UE_API bool UMovieGraphConfig::AddLabeledEdge(UMovieGraphNode * FromNode,const FName & FromPinLabel,UMovieGraphNode * ToNode,const FName & ToPinLabel)
```

[Разбор связанной реализации](symbols-0509.md#sym-508499)

Комментарий исходника

```
Add a connection in the graph between the given nodes and pin names. Pin name may be empty for basic
nodes (if no name is displayed in the UI). Can be used for either input or output pins.
Returns False if the pin could not be found, or the connection could not be made (type mismatches).
```

<a id="sym-510147"></a>

## UMovieGraphConfig::RemoveLabeledEdge

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 672 · prototype

```
UE_API bool UMovieGraphConfig::RemoveLabeledEdge(UMovieGraphNode * FromNode,const FName & FromPinName,UMovieGraphNode * ToNode,const FName & ToPinName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508500)

Комментарий исходника

```
Like AddLabeledEdge, removes the given connection between Node A and Node B (for the specified pins by name).
```

<a id="sym-510148"></a>

## UMovieGraphConfig::RemoveAllInboundEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 678 · prototype

```
UE_API bool UMovieGraphConfig::RemoveAllInboundEdges(UMovieGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0509.md#sym-508501)

Комментарий исходника

```
Convenience function which removes all Inbound (pins on the left side of a node) edges for the given node.
```

<a id="sym-510149"></a>

## UMovieGraphConfig::RemoveAllOutboundEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 684 · prototype

```
UE_API bool UMovieGraphConfig::RemoveAllOutboundEdges(UMovieGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0509.md#sym-508502)

Комментарий исходника

```
Convenience function which removes all Outbound (pins on the right side of a node) edges for the given node.
```

<a id="sym-510150"></a>

## UMovieGraphConfig::RemoveInboundEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 690 · prototype

```
UE_API bool UMovieGraphConfig::RemoveInboundEdges(UMovieGraphNode * InNode,const FName & InPinName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508503)

Комментарий исходника

```
Convenience function which removes all Inbound (pins on the left side of a node) edges connected to the given inbound pin by name, for the given node.
```

<a id="sym-510151"></a>

## UMovieGraphConfig::RemoveOutboundEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 696 · prototype

```
UE_API bool UMovieGraphConfig::RemoveOutboundEdges(UMovieGraphNode * InNode,const FName & InPinName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508504)

Комментарий исходника

```
Convenience function which removes all Outbound (pins on the right side of a node) edges connected to the given outbound pin by name, for the given node.
```

<a id="sym-510152"></a>

## UMovieGraphConfig::InsertBefore

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 704 · prototype

```
UE_API UMovieGraphNode * UMovieGraphConfig::InsertBefore(UMovieGraphNode * InTargetNode,const TSubclassOf<UMovieGraphNode> InNodeClass,const FName & InTargetPinLabel=FName ())
```

[Разбор связанной реализации](symbols-0509.md#sym-508505)

Комментарий исходника

```
Creates a new node of the given class and inserts it immediately upstream (to the left) of InTargetNode
on the specified input pin (defaults to the unnamed pin). Any node previously connected to that input
is reconnected upstream of the new node. Returns the newly created node, or nullptr on failure.
```

<a id="sym-510153"></a>

## UMovieGraphConfig::InsertAfter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 713 · prototype

```
UE_API UMovieGraphNode * UMovieGraphConfig::InsertAfter(UMovieGraphNode * InTargetNode,const TSubclassOf<UMovieGraphNode> InNodeClass,const FName & InTargetPinLabel=FName ())
```

[Разбор связанной реализации](symbols-0509.md#sym-508506)

Комментарий исходника

```
Creates a new node of the given class and inserts it immediately downstream (to the right) of InTargetNode
on the specified output pin (defaults to the unnamed pin). The first downstream connection on that pin is
reconnected downstream of the new node; if the pin has multiple connections, the caller should manage
additional reconnections manually. Returns the newly created node, or nullptr on failure.
```

<a id="sym-510154"></a>

## UMovieGraphConfig::AddNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 722 · prototype

```
UE_API void UMovieGraphConfig::AddNode(UMovieGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0509.md#sym-508507)

Комментарий исходника

```
Add the specified node instance to the graph. This will rename the node to ensure the graph is the outer
and then it will add it to the internal list of nodes used by the graph. See ConstructRuntimeNode if you
want to construct a node by class and don't already have an instance.

Not currently exposed to the Blueprint API as it's generally internal use only.
```

<a id="sym-510155"></a>

## UMovieGraphConfig::RemoveNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 726 · prototype

```
UE_API bool UMovieGraphConfig::RemoveNode(UMovieGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0509.md#sym-508509)

Комментарий исходника

```
Removes the specified node from the graph, disconnecting connected edges as it goes.
```

<a id="sym-510156"></a>

## UMovieGraphConfig::RemoveNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 730 · prototype

```
UE_API bool UMovieGraphConfig::RemoveNodes(TArray<UMovieGraphNode * > InNodes)
```

[Разбор связанной реализации](symbols-0509.md#sym-508508)

Комментарий исходника

```
Like RemoveNode but takes an entire array at once for convenience.
```

<a id="sym-510157"></a>

## UMovieGraphConfig::GetInputNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 734 · function

```
UMovieGraphNode * UMovieGraphConfig::GetInputNode() const
```

AST · строки 734–734

```
734 Возвращает InputNode
```

<a id="sym-510158"></a>

## UMovieGraphConfig::GetOutputNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 738 · function

```
UMovieGraphNode * UMovieGraphConfig::GetOutputNode() const
```

AST · строки 738–738

```
738 Возвращает OutputNode
```

<a id="sym-510159"></a>

## UMovieGraphConfig::GetNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 740 · function

```
const TArray<TObjectPtr<UMovieGraphNode>> & UMovieGraphConfig::GetNodes() const
```

Границы Ctags · строки 740–740

```
740 Возвращает AllNodes
```

<a id="sym-510160"></a>

## UMovieGraphConfig::GetBranchNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 744 · prototype

```
UE_API TArray<FName> UMovieGraphConfig::GetBranchNames() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508538)

Комментарий исходника

```
Returns an array of the branch names for the OutputNode on this Graph.
```

<a id="sym-510161"></a>

## UMovieGraphConfig::GetNodeForBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 760 · prototype

```
UE_API UMovieGraphNode * UMovieGraphConfig::GetNodeForBranch(UClass * InClass,const FName & InBranchName,bool bExactMatch=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508539)

Комментарий исходника

```
Finds a node (by type) for the given branch name (see GetBranchNames()). Returns the first result
of that type found, even if there are multiple, following traversal order (ie: right to left).
To prevent accidentally editing unrelated assets, does not dive into sub-graphs (but can continue
traversal beyond them), so returned results should only exist in current asset.
Does not contain the Input or Output nodes, see GetInputNode() and GetOutputNode().

@param InClass - The node class type to search for. Use UMovieGraphSettingNode to only include nodes that show up in the final evaluated graph (excludes nodes like the Branch node).
@param InBranchName - The branch to search for these nodes on.
@param bExactMatch - Defaults false. If true, will not consider inherited classes of InClass.
					   (ie: If requesting a base class and only child classes exist, they will not count when using exact matching).
@return First node found (if any) which are of the specified InClass type on the given branch.
```

<a id="sym-510162"></a>

## UMovieGraphConfig::GetNodesForBranch

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 776 · prototype

```
UE_API TArray<UMovieGraphNode * > UMovieGraphConfig::GetNodesForBranch(UClass * InClass,const FName & InBranchName,bool bExactMatch=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508540)

Комментарий исходника

```
Finds all nodes (by type) for the given branch name (see GetBranchNames()). Returns all results of that type
following traversal order (ie: right to left).
To prevent accidentally editing unrelated assets, does not dive into sub-graphs (but can continue
traversal beyond them), so returned results should only exist in current asset.
Does not contain the Input or Output nodes, see GetInputNode() and GetOutputNode().

@param InClass - The node class type to search for. Use UMovieGraphSettingNode to only include nodes that show up in the final evaluated graph (excludes nodes like the Branch node).
@param InBranchName - The branch to search for these nodes on.
@param bExactMatch - Defaults false. If true, will not consider inherited classes of InClass.
					   (ie: If requesting a base class and only child classes exist, they will not count when using exact matching).
@return All nodes found (if any) which are of the specified InClass type on the given branch.
```

<a id="sym-510163"></a>

## UMovieGraphConfig::GetNodeForTag

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 796 · prototype

```
UE_API UMovieGraphNode * UMovieGraphConfig::GetNodeForTag(const FString & ScriptTag,UClass * OptionalClassFilter=nullptr,const FName OptionalBranchFilter=NAME_None,bool bExactMatch=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508542)

Комментарий исходника

```
Finds a node by ScriptTag field. THIS SEARCH IS CASE SENSITIVE. Returns the first result
of that tag found, even if there are multiple, following traversal order (ie: right to left).
If OptionalClassFilter is specified, only matches against nodes that have the right class type and
contain the correct tag.
To prevent accidentally editing unrelated assets, does not dive into sub-graphs (but can continue
traversal beyond them), so returned results should only exist in current asset.
Does not contain the Input or Output nodes, see GetInputNode() and GetOutputNode().

@param ScriptTag - Case sensitive name into the "Script Tags" property on Nodes
@param OptionalClassFilter - Defaults None. If specified, will only return a node of this class that matches the tag. Use UMovieGraphSettingNode to only include nodes
						   that show up in the final evaluated graph (excludes nodes like the Branch node).
@param OptionalBranchFilter - Defaults None. If specified, will only search the specified branch, otherwise searches all branches.
@param bExactMatch - Defaults false. If true, will not consider inherited classes to pass the OptionalClassFilter.
					   (ie: If requesting a base class and only child classes exist, they will not count when using exact matching).
@return The first node found (if any) which contains the case-sensitive tag and is of the correct class type (if using OptionalClassFilter)
```

<a id="sym-510164"></a>

## UMovieGraphConfig::GetNodesForTag

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 816 · prototype

```
UE_API TArray<UMovieGraphNode * > UMovieGraphConfig::GetNodesForTag(const FString & ScriptTag,UClass * OptionalClassFilter=nullptr,const FName OptionalBranchFilter=NAME_None,bool bExactMatch=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508543)

Комментарий исходника

```
Finds nodes by ScriptTag field. THIS SEARCH IS CASE SENSITIVE. Returns all results
of that tag found, following traversal order (ie: right to left).
If OptionalClassFilter is specified, only matches against nodes that have the right class type and
contain the correct tag.
To prevent accidentally editing unrelated assets, does not dive into sub-graphs (but can continue
traversal beyond them), so returned results should only exist in current asset.
Does not contain the Input or Output nodes, see GetInputNode(), GetOutputNode())

@param ScriptTag - Case sensitive name into the "Script Tags" property on Nodes
@param OptionalClassFilter - Defaults None. If specified, will only return a node of this class that matches the tag. Use UMovieGraphSettingNode to only include nodes
						   that show up in the final evaluated graph (excludes nodes like the Branch node).
@param OptionalBranchFilter - Defaults None. If specified, will only search the specified branch, otherwise searches all branches.
@param bExactMatch - Defaults false. If true, will not consider inherited classes to pass the OptionalClassFilter.
					   (ie: If requesting a base class and only child classes exist, they will not count when using exact matching).
@return All nodes found (if any) which contain the case-sensitive tag and are of the correct class type (if using OptionalClassFilter)
```

<a id="sym-510165"></a>

## UMovieGraphConfig::AddVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 823 · prototype

```
UE_API UMovieGraphVariable * UMovieGraphConfig::AddVariable(const FName InCustomBaseName=NAME_None)
```

[Разбор связанной реализации](symbols-0509.md#sym-508512)

Комментарий исходника

```
Adds a new variable member with default values to the graph. The new variable will have a base name of
"Variable" unless specified in InCustomBaseName. Returns the new variable on success, else nullptr.
```

<a id="sym-510166"></a>

## UMovieGraphConfig::AddInput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 832 · prototype

```
UE_API UMovieGraphInput * UMovieGraphConfig::AddInput(const FText & InBaseName=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0509.md#sym-508514)

Комментарий исходника

```
Adds a new input member to the graph. Returns the new input on success, else nullptr.

The default name of the input is "Input". Optionally, InBaseName can be specified to add the input with a specific name. If the name "Input"
(or the custom InBaseName) isn't available, a numerical suffix will be added.
```

<a id="sym-510167"></a>

## UMovieGraphConfig::AddOutput

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 841 · prototype

```
UE_API UMovieGraphOutput * UMovieGraphConfig::AddOutput(const FText & InBaseName=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0509.md#sym-508515)

Комментарий исходника

```
Adds a new output member to the graph. Returns the new output on success, else nullptr.

The default name of the output is "Output". Optionally, InBaseName can be specified to add the output with a specific name. If the name "Output"
(or the custom InBaseName) isn't available, a numerical suffix will be added.
```

<a id="sym-510168"></a>

## UMovieGraphConfig::GetVariableByGuid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 845 · prototype

```
UE_API UMovieGraphVariable * UMovieGraphConfig::GetVariableByGuid(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508516)

Комментарий исходника

```
Gets the variable in the graph with the specified GUID, else nullptr if one could not be found.
```

<a id="sym-510169"></a>

## UMovieGraphConfig::GetVariableByName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 849 · prototype

```
UE_API UMovieGraphVariable * UMovieGraphConfig::GetVariableByName(const FString & InVariableName) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508517)

Комментарий исходника

```
Gets the variable in the graph with the specified name (including global variables), else nullptr if one could not be found.
```

<a id="sym-510170"></a>

## UMovieGraphConfig::GetVariables

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 856 · prototype

```
UE_API TArray<UMovieGraphVariable * > UMovieGraphConfig::GetVariables(const bool bIncludeGlobal=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508518)

Комментарий исходника

```
Gets all variables that are available to be used in the graph. Global variables can optionally be included if
bIncludeGlobal is set to true.
```

<a id="sym-510171"></a>

## UMovieGraphConfig::UpdateGlobalVariableValues

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 860 · prototype

```
UE_API void UMovieGraphConfig::UpdateGlobalVariableValues(const UMovieGraphPipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0509.md#sym-508519)

Комментарий исходника

```
Updates the values of all global variables.
```

<a id="sym-510172"></a>

## UMovieGraphConfig::GetInputs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 864 · prototype

```
UE_API TArray<UMovieGraphInput * > UMovieGraphConfig::GetInputs() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508520)

Комментарий исходника

```
Gets all inputs that have been defined on the graph.
```

<a id="sym-510173"></a>

## UMovieGraphConfig::GetOutputs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 868 · prototype

```
UE_API TArray<UMovieGraphOutput * > UMovieGraphConfig::GetOutputs() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508521)

Комментарий исходника

```
Gets all outputs that have been defined on the graph.
```

<a id="sym-510174"></a>

## UMovieGraphConfig::DeleteMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 872 · prototype

```
UE_API bool UMovieGraphConfig::DeleteMember(UMovieGraphMember * MemberToDelete)
```

[Разбор связанной реализации](symbols-0509.md#sym-508522)

Комментарий исходника

```
Remove the specified member (input, output, variable) from the graph.
```

<a id="sym-510175"></a>

## UMovieGraphConfig::DuplicateVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 876 · prototype

```
UE_API UMovieGraphVariable * UMovieGraphConfig::DuplicateVariable(UMovieGraphVariable * InVariableToDuplicate)
```

[Разбор связанной реализации](symbols-0509.md#sym-508523)

Комментарий исходника

```
Duplicates the provided variable. Returns the new variable on success, else nullptr.
```

<a id="sym-510176"></a>

## UMovieGraphConfig::GetEditorOnlyNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 880 · function

```
const TArray<TObjectPtr<UObject>> & UMovieGraphConfig::GetEditorOnlyNodes() const
```

Границы Ctags · строки 880–880

```
880 Возвращает EditorOnlyNodes
```

<a id="sym-510177"></a>

## UMovieGraphConfig::SetEditorOnlyNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 883 · prototype

```
UE_API void UMovieGraphConfig::SetEditorOnlyNodes(const TArray<TObjectPtr<const UObject>> & InNodes)
```

[Разбор связанной реализации](symbols-0509.md#sym-508526)

Комментарий исходника

```
Sets the editor-only nodes in this graph.
```

<a id="sym-510178"></a>

## UMovieGraphConfig::CreateFlattenedGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 891 · prototype

```
UE_API UMovieGraphEvaluatedConfig * UMovieGraphConfig::CreateFlattenedGraph(const FMovieGraphTraversalContext & InContext,FString & OutError)
```

[Разбор связанной реализации](symbols-0509.md#sym-508559)

Комментарий исходника

```
Given a user-defined evaluation context, evaluate the graph and build a "flattened" list of settings for each branch discovered.
If there was an error while evaluating the graph, nullptr will be returned and OutError will be populated with a description of the problem.
```

<a id="sym-510179"></a>

## UMovieGraphConfig::FindOverridePropertyForRealProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 894 · prototype

```
UE_API FBoolProperty * UMovieGraphConfig::FindOverridePropertyForRealProperty(UClass * InClass,const FProperty * InRealProperty)
```

[Разбор связанной реализации](symbols-0509.md#sym-508529)

Комментарий исходника

```
Given a class and FProperty that belongs to that class, search for a FBoolProperty that matches the name "bOverride_<name of InRealProperty>.
```

<a id="sym-510180"></a>

## UMovieGraphConfig::VisitUpstreamNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 900 · prototype

```
UE_API void UMovieGraphConfig::VisitUpstreamNodes(UMovieGraphNode * FromNode,const FVisitNodesCallback & VisitCallback) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508530)

Комментарий исходника

```
Visits all nodes upstream from FromNode, running VisitCallback on each one. Note this only follows branch connections,
and does not recurse into subgraphs.
```

<a id="sym-510181"></a>

## UMovieGraphConfig::VisitDownstreamNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 906 · prototype

```
UE_API void UMovieGraphConfig::VisitDownstreamNodes(UMovieGraphNode * FromNode,const FVisitNodesCallback & VisitCallback) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508531)

Комментарий исходника

```
Visits all nodes downstream from FromNode, running VisitCallback on each one. Note this only follows branch connections,
and does not recurse into subgraphs.
```

<a id="sym-510182"></a>

## UMovieGraphConfig::GetDownstreamBranchNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 913 · prototype

```
UE_API TArray<FString> UMovieGraphConfig::GetDownstreamBranchNames(UMovieGraphNode * FromNode,const UMovieGraphPin * FromPin,const bool bStopAtSubgraph=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508532)

Комментарий исходника

```
Determines the name(s) of the branches downstream from FromNode, starting at FromPin. Optionally, subgraph nodes can halt graph traversal
if bStopAtSubgraph is set to true.
```

<a id="sym-510183"></a>

## UMovieGraphConfig::GetUpstreamBranchNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 920 · prototype

```
UE_API TArray<FString> UMovieGraphConfig::GetUpstreamBranchNames(UMovieGraphNode * FromNode,const UMovieGraphPin * FromPin,const bool bStopAtSubgraph=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508534)

Комментарий исходника

```
Determines the name(s) of the branches upstream from FromNode, starting at FromPin. Optionally, subgraph nodes can halt graph traversal
if bStopAtSubgraph is set to true.
```

<a id="sym-510184"></a>

## UMovieGraphConfig::GetAllContainedSubgraphs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 924 · prototype

```
UE_API void UMovieGraphConfig::GetAllContainedSubgraphs(TSet<UMovieGraphConfig * > & OutSubgraphs) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508536)

Комментарий исходника

```
Get all subgraphs that this graph contains, recursively (ie, subgraphs of subgraphs are included, etc).
```

<a id="sym-510185"></a>

## UMovieGraphConfig::GetOutputDirectory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 931 · prototype

```
UE_API void UMovieGraphConfig::GetOutputDirectory(FString & OutOutputDirectory) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508544)

Комментарий исходника

```
Walks the graph backward recursively from the output node searching for a UMovieGraphOutputSettings node. Traverses subgraphs as well.
If a node is not found with an override set, value is taken from the CDO of UMovieGraphOutputSettings.
```

<a id="sym-510186"></a>

## UMovieGraphConfig::MoveVariableBefore

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 938 · prototype

```
UE_API void UMovieGraphConfig::MoveVariableBefore(UMovieGraphVariable * InTargetVariable,UMovieGraphVariable * InBeforeVariable)
```

[Разбор связанной реализации](symbols-0509.md#sym-508545)

Комментарий исходника

```
Moves one variable (InTargetVariable) before another variable (InBeforeVariable). Takes care of ensuring the variable's category is
set properly after the move.
```

<a id="sym-510187"></a>

## UMovieGraphConfig::MoveVariableToIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 947 · prototype

```
UE_API void UMovieGraphConfig::MoveVariableToIndex(UMovieGraphVariable * InTargetVariable,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0509.md#sym-508546)

Комментарий исходника

```
Moves one variable (InTargetVariable) to the specified index among all user graph variables.

Note that MoveVariableBefore() should be used in almost all cases unless there is very specific use case. This method will not take care of setting
the category for you after the move unlike MoveVariableBefore().
```

<a id="sym-510188"></a>

## UMovieGraphConfig::MoveCategoryBefore

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 951 · prototype

```
UE_API void UMovieGraphConfig::MoveCategoryBefore(const FString & InCategoryToMove,const FString & InCategoryBefore)
```

[Разбор связанной реализации](symbols-0509.md#sym-508547)

Комментарий исходника

```
Moves one category (InCategoryToMove) and its variables before another category (InCategoryBefore).
```

<a id="sym-510189"></a>

## UMovieGraphConfig::RecurseUpGlobalsBranchToFindOutputDirectory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 955 · prototype

```
UE_API void UMovieGraphConfig::RecurseUpGlobalsBranchToFindOutputDirectory(const UMovieGraphNode * InNode,FString & OutOutputDirectory,TArray<const UMovieGraphConfig * > & VisitedGraphStack) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508537)

Комментарий исходника

```
Look for the output directory in the UMovieGraphOutputSettings nodes found upstream of InNode.
```

<a id="sym-510190"></a>

## UMovieGraphConfig::CopyOverriddenProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 958 · prototype

```
UE_API void UMovieGraphConfig::CopyOverriddenProperties(UMovieGraphNode * FromNode,UMovieGraphNode * ToNode,const FMovieGraphEvaluationContext & InEvaluationContext)
```

[Разбор связанной реализации](symbols-0509.md#sym-508553)

Комментарий исходника

```
Copies properties in FromNode that are marked for override into ToNode, but only if ToNode doesn't already override that value.
```

<a id="sym-510191"></a>

## UMovieGraphConfig::InitializeFlattenedNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 961 · prototype

```
UE_API void UMovieGraphConfig::InitializeFlattenedNode(UMovieGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0509.md#sym-508552)

Комментарий исходника

```
Find all "Overrideable" marked properties, then find their edit condition properties, then set those to false.
```

<a id="sym-510192"></a>

## UMovieGraphConfig::CreateFlattenedGraph_Recursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 967 · prototype

```
UE_API bool UMovieGraphConfig::CreateFlattenedGraph_Recursive(UMovieGraphEvaluatedConfig * InOwningConfig,FMovieGraphEvaluatedBranchConfig & OutBranchConfig,FMovieGraphEvaluationContext & InEvaluationContext,UMovieGraphPin * InPinToFollow)
```

[Разбор связанной реализации](symbols-0509.md#sym-508556)

Комментарий исходника

```
Traverse the graph, generating a combined "flatten" graph as it goes. Returns false if there was an issue (and the evaluation context will be
updated with more details regarding the failure).
```

<a id="sym-510193"></a>

## UMovieGraphConfig::VisitUpstreamNodes_Recursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 971 · prototype

```
UE_API void UMovieGraphConfig::VisitUpstreamNodes_Recursive(UMovieGraphNode * FromNode,const FVisitNodesCallback & VisitCallback,TSet<UMovieGraphNode * > & VisitedNodes) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508557)

Комментарий исходника

```
Recursive helper for VisitUpstreamNodes().
```

<a id="sym-510194"></a>

## UMovieGraphConfig::VisitDownstreamNodes_Recursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 974 · prototype

```
UE_API void UMovieGraphConfig::VisitDownstreamNodes_Recursive(UMovieGraphNode * FromNode,const FVisitNodesCallback & VisitCallback,TSet<UMovieGraphNode * > & VisitedNodes) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508558)

Комментарий исходника

```
Recursive helper for VisitDownstreamNodes().
```

<a id="sym-510195"></a>

## UMovieGraphConfig::CreateNodeByClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 1014 · function

```
UMovieGraphNode * UMovieGraphConfig::CreateNodeByClass(const TSubclassOf<UMovieGraphNode> InClass)
```

AST · строки 1014–1034

```
1016 Если (!InClass)
1018   Вызывает FFrame::KismetExecutionMessage( *FString::Printf( TEXT("%hs: Invalid PipelineGraphNodeClass. Please specify a valid class."), __FUNCTION__), ELogVerbosity::Error)
1023   Возвращает nullptr
1027 Объявляет — UMovieGraphNode* RuntimeNode = NewObject<UMovieGraphNode>(this, InClass, NAME_None, RF_Transactional);
1028 Вызывает RuntimeNode->UpdateDynamicProperties()
1029 Вызывает RuntimeNode->UpdatePins()
1030 Записывает в RuntimeNode->Guid значение FGuid::NewGuid()
1032 Вызывает AddNode(RuntimeNode)
1033 Возвращает RuntimeNode
```

<a id="sym-510196"></a>

## UMovieGraphConfig::ConstructRuntimeNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 1037 · function

```
T * UMovieGraphConfig::ConstructRuntimeNode(TSubclassOf<UMovieGraphNode> PipelineGraphNodeClass=T::StaticClass ())
```

AST · строки 1037–1040

```
1039 Возвращает Cast<T>(CreateNodeByClass(PipelineGraphNodeClass))
```

<a id="sym-510197"></a>

## UMovieGraphConfig::DeleteVariableMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 1044 · prototype

```
UE_API bool UMovieGraphConfig::DeleteVariableMember(UMovieGraphVariable * VariableMemberToDelete)
```

[Разбор связанной реализации](symbols-0509.md#sym-508524)

Комментарий исходника

```
Remove the specified variable member from the graph.
```

<a id="sym-510198"></a>

## UMovieGraphConfig::DeleteInputMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 1047 · prototype

```
UE_API bool UMovieGraphConfig::DeleteInputMember(UMovieGraphInput * InputMemberToDelete)
```

[Разбор связанной реализации](symbols-0509.md#sym-508527)

Комментарий исходника

```
Remove the specified input member from the graph.
```

<a id="sym-510199"></a>

## UMovieGraphConfig::DeleteOutputMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 1050 · prototype

```
UE_API bool UMovieGraphConfig::DeleteOutputMember(UMovieGraphOutput * OutputMemberToDelete)
```

[Разбор связанной реализации](symbols-0509.md#sym-508528)

Комментарий исходника

```
Remove the specified output member from the graph.
```

<a id="sym-510200"></a>

## UMovieGraphConfig::AddMember

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 1057 · prototype

```
RetType * UMovieGraphConfig::AddMember(TArray<TObjectPtr<ArrType>> & InMemberArray,const FName & InBaseName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508510)

Комментарий исходника

```
Add a new member of type RetType to MemberArray (ArrType, which RetType must derive from), with a unique name
that includes BaseName in it.
```

<a id="sym-510201"></a>

## UMovieGraphConfig::AddGlobalVariable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 1061 · prototype

```
T * UMovieGraphConfig::AddGlobalVariable()
```

[Разбор связанной реализации](symbols-0509.md#sym-508494)

Комментарий исходника

```
Adds a global variable of type T to the graph.
```

<a id="sym-510202"></a>

## UMovieGraphConfig::AddDefaultMembers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphConfig.h, строка 1064 · prototype

```
UE_API void UMovieGraphConfig::AddDefaultMembers()
```

[Разбор связанной реализации](symbols-0509.md#sym-508496)

Комментарий исходника

```
Adds members to the graph that should always be available.
```

<a id="sym-510203"></a>

## UMovieGraphCoreTimeStep::UMovieGraphCoreTimeStep

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 29 · prototype

```
UE_API UMovieGraphCoreTimeStep::UMovieGraphCoreTimeStep()
```

[Разбор связанной реализации](symbols-0509.md#sym-508562)

<a id="sym-510204"></a>

## UMovieGraphCoreTimeStep::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 32 · prototype

```
UE_API void UMovieGraphCoreTimeStep::Initialize()
```

[Разбор связанной реализации](symbols-0509.md#sym-508564)

Комментарий исходника

```
UMovieGraphTimeStepBase Interface
```

<a id="sym-510205"></a>

## UMovieGraphCoreTimeStep::Shutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 33 · prototype

```
UE_API void UMovieGraphCoreTimeStep::Shutdown()
```

[Разбор связанной реализации](symbols-0509.md#sym-508563)

<a id="sym-510206"></a>

## UMovieGraphCoreTimeStep::TickProducingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 34 · prototype

```
UE_API void UMovieGraphCoreTimeStep::TickProducingFrames()
```

[Разбор связанной реализации](symbols-0509.md#sym-508565)

<a id="sym-510207"></a>

## UMovieGraphCoreTimeStep::GetCalculatedTimeData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 35 · function

```
FMovieGraphTimeStepData UMovieGraphCoreTimeStep::GetCalculatedTimeData() const
```

AST · строки 35–35

```
35 Возвращает CurrentTimeStepData
```

<a id="sym-510208"></a>

## UMovieGraphCoreTimeStep::IsExpansionForTSRequired

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 36 · prototype

```
UE_API bool UMovieGraphCoreTimeStep::IsExpansionForTSRequired(const TObjectPtr<UMovieGraphEvaluatedConfig> & InConfig) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508571)

<a id="sym-510209"></a>

## UMovieGraphCoreTimeStep::UpdateShutterRanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 41 · prototype

```
UE_API void UMovieGraphCoreTimeStep::UpdateShutterRanges()
```

[Разбор связанной реализации](symbols-0509.md#sym-508566)

Комментарий исходника

```
Update CurrentFrameData.RangeShutterOpen and CurrentFrameData.RangeShutterClosed.
```

<a id="sym-510210"></a>

## UMovieGraphCoreTimeStep::UpdateTemporalRanges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 44 · prototype

```
UE_API void UMovieGraphCoreTimeStep::UpdateTemporalRanges()
```

[Разбор связанной реализации](symbols-0509.md#sym-508567)

Комментарий исходника

```
Update CurrentFrameData.TemporalRanges.
```

<a id="sym-510211"></a>

## UMovieGraphCoreTimeStep::GetNextTemporalRangeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 50 · prototype

```
int32 UMovieGraphCoreTimeStep::GetNextTemporalRangeIndex() const
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-510212"></a>

## UMovieGraphCoreTimeStep::IsLastTemporalSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 53 · prototype

```
UE_API bool UMovieGraphCoreTimeStep::IsLastTemporalSample() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508569)

Комментарий исходника

```
Determines if the current sample being rendered is the last.
```

<a id="sym-510213"></a>

## UMovieGraphCoreTimeStep::GetTemporalSampleCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 56 · prototype

```
int32 UMovieGraphCoreTimeStep::GetTemporalSampleCount() const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-510214"></a>

## UMovieGraphCoreTimeStep::UpdateFrameMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 58 · prototype

```
UE_API void UMovieGraphCoreTimeStep::UpdateFrameMetrics()
```

[Разбор связанной реализации](symbols-0509.md#sym-508572)

<a id="sym-510215"></a>

## UMovieGraphCoreTimeStep::IsFirstTemporalSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 59 · prototype

```
UE_API bool UMovieGraphCoreTimeStep::IsFirstTemporalSample() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508568)

<a id="sym-510216"></a>

## UMovieGraphCoreTimeStep::ResetForEndOfOutputFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 60 · prototype

```
UE_API void UMovieGraphCoreTimeStep::ResetForEndOfOutputFrame()
```

[Разбор связанной реализации](symbols-0509.md#sym-508570)

<a id="sym-510217"></a>

## UMovieGraphCoreTimeStep::GetBlendedMotionBlurAmount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 61 · prototype

```
UE_API float UMovieGraphCoreTimeStep::GetBlendedMotionBlurAmount()
```

[Разбор связанной реализации](symbols-0509.md#sym-508573)

<a id="sym-510218"></a>

## UMovieGraphCoreTimeStep::GetTemporalSampleCountFromConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 62 · prototype

```
UE_API int32 UMovieGraphCoreTimeStep::GetTemporalSampleCountFromConfig(UMovieGraphEvaluatedConfig * InConfig) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508579)

<a id="sym-510219"></a>

## UMovieGraphCoreTimeStep::FOutputFrameMetrics::FOutputFrameMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 71 · function

```
UMovieGraphCoreTimeStep::FOutputFrameMetrics::FOutputFrameMetrics()
```

AST · строки 71–74

```
72 Инициализирует — : MotionBlurAmount(0.f) , TimeDilation(1.f)
74 Пустое тело функции.
```

<a id="sym-510220"></a>

## UMovieGraphCoreTimeStep::FCurrentFrameData::FCurrentFrameData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphCoreTimeStep.h, строка 113 · function

```
UMovieGraphCoreTimeStep::FCurrentFrameData::FCurrentFrameData()
```

AST · строки 113–117

```
114 Инициализирует — : TemporalSampleIndex(0) , TemporalSampleCount(0)
116 Пустое тело функции.
```

<a id="sym-510221"></a>

## FMovieGraphImagePreviewData::FMovieGraphImagePreviewData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 66 · function

```
FMovieGraphImagePreviewData::FMovieGraphImagePreviewData()
```

AST · строки 66–68

```
67 Инициализирует — : Texture(nullptr)
68 Пустое тело функции.
```

<a id="sym-510222"></a>

## FMovieGraphInitConfig::FMovieGraphInitConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 92 · prototype

```
UE_API FMovieGraphInitConfig::FMovieGraphInitConfig()
```

[Разбор связанной реализации](symbols-0509.md#sym-508580)

<a id="sym-510223"></a>

## UMovieGraphTimeStepBase::TickProducingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 131 · function

```
void UMovieGraphTimeStepBase::TickProducingFrames()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-510224"></a>

## UMovieGraphTimeStepBase::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 134 · function

```
void UMovieGraphTimeStepBase::Initialize()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-510225"></a>

## UMovieGraphTimeStepBase::Shutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 136 · function

```
void UMovieGraphTimeStepBase::Shutdown()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-510226"></a>

## UMovieGraphTimeStepBase::GetCalculatedTimeData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 144 · function

```
FMovieGraphTimeStepData UMovieGraphTimeStepBase::GetCalculatedTimeData() const
```

Возвращает результат FMovieGraphTimeStepData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает FMovieGraphTimeStepData()
```

<a id="sym-510227"></a>

## UMovieGraphTimeStepBase::IsExpansionForTSRequired

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 150 · function

```
bool UMovieGraphTimeStepBase::IsExpansionForTSRequired(const TObjectPtr<UMovieGraphEvaluatedConfig> & InConfig) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–150

```
150 Возвращает false
```

<a id="sym-510228"></a>

## UMovieGraphTimeStepBase::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 152 · prototype

```
UE_API UMovieGraphPipeline * UMovieGraphTimeStepBase::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508581)

<a id="sym-510229"></a>

## UMovieGraphEngineTimeStep::UMovieGraphEngineTimeStep

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 161 · prototype

```
UE_API UMovieGraphEngineTimeStep::UMovieGraphEngineTimeStep()
```

[Разбор связанной реализации](symbols-0509.md#sym-508574)

<a id="sym-510230"></a>

## UMovieGraphEngineTimeStep::FTimeStepCache::FTimeStepCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 165 · function

```
UMovieGraphEngineTimeStep::FTimeStepCache::FTimeStepCache()
```

AST · строки 165–167

```
166 Инициализирует — : UndilatedDeltaTime(0.0)
167 Пустое тело функции.
```

<a id="sym-510231"></a>

## UMovieGraphEngineTimeStep::FTimeStepCache::FTimeStepCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 169 · function

```
UMovieGraphEngineTimeStep::FTimeStepCache::FTimeStepCache(double InUndilatedDeltaTime)
```

AST · строки 169–171

```
170 Инициализирует — : UndilatedDeltaTime(InUndilatedDeltaTime)
171 Пустое тело функции.
```

<a id="sym-510232"></a>

## UMovieGraphEngineTimeStep::FSharedData::FSharedData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 178 · function

```
UMovieGraphEngineTimeStep::FSharedData::FSharedData()
```

AST · строки 178–182

```
179 Инициализирует — : OutputFrameNumber(0) , RenderedFrameNumber(0) , bHasTimeDilationBeenUsed(false)
182 Пустое тело функции.
```

<a id="sym-510233"></a>

## UMovieGraphEngineTimeStep::SetCachedFrameTiming

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 202 · prototype

```
UE_API void UMovieGraphEngineTimeStep::SetCachedFrameTiming(const FTimeStepCache & InTimeCache)
```

[Разбор связанной реализации](symbols-0509.md#sym-508577)

<a id="sym-510234"></a>

## UMovieGraphEngineTimeStep::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 205 · prototype

```
UE_API bool UMovieGraphEngineTimeStep::Initialize(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0509.md#sym-508575)

Комментарий исходника

```
UEngineCustomTimeStep Interface
```

<a id="sym-510235"></a>

## UMovieGraphEngineTimeStep::Shutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 206 · prototype

```
UE_API void UMovieGraphEngineTimeStep::Shutdown(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0509.md#sym-508576)

<a id="sym-510236"></a>

## UMovieGraphEngineTimeStep::UpdateTimeStep

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 207 · prototype

```
UE_API bool UMovieGraphEngineTimeStep::UpdateTimeStep(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0509.md#sym-508578)

<a id="sym-510237"></a>

## UMovieGraphEngineTimeStep::GetSynchronizationState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 208 · function

```
ECustomTimeStepSynchronizationState UMovieGraphEngineTimeStep::GetSynchronizationState() const
```

AST · строки 208–208

```
208 Возвращает ECustomTimeStepSynchronizationState::Synchronized
```

<a id="sym-510238"></a>

## UE::MovieGraph::FMinimalCameraInfo::FMinimalCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 231 · function

```
UE::MovieGraph::FMinimalCameraInfo::FMinimalCameraInfo()
```

AST · строки 231–233

```
232 Инициализирует — : ViewActor(nullptr)
233 Пустое тело функции.
```

<a id="sym-510239"></a>

## UMovieGraphRendererBase::GetPreviewData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 249 · function

```
TArray<FMovieGraphImagePreviewData> UMovieGraphRendererBase::GetPreviewData() const
```

AST · строки 249–249

```
249 Возвращает TArray<FMovieGraphImagePreviewData>()
```

<a id="sym-510240"></a>

## UMovieGraphRendererBase::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 251 · function

```
void UMovieGraphRendererBase::Render(const FMovieGraphTimeStepData & InTimeData)
```

AST · строки 251–251

```
251 Пустое тело функции.
```

<a id="sym-510241"></a>

## UMovieGraphRendererBase::SetupRenderingPipelineForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 252 · function

```
void UMovieGraphRendererBase::SetupRenderingPipelineForShot(UMoviePipelineExecutorShot * InShot)
```

AST · строки 252–252

```
252 Пустое тело функции.
```

<a id="sym-510242"></a>

## UMovieGraphRendererBase::TeardownRenderingPipelineForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 253 · function

```
void UMovieGraphRendererBase::TeardownRenderingPipelineForShot(UMoviePipelineExecutorShot * InShot)
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-510243"></a>

## UMovieGraphRendererBase::GetRenderTimeStatistics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 254 · function

```
UE::MovieGraph::FRenderTimeStatistics * UMovieGraphRendererBase::GetRenderTimeStatistics(const int32 InFrameNumber)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 254–254

```
254 Возвращает nullptr
```

<a id="sym-510244"></a>

## UMovieGraphRendererBase::GetMinimalCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 257 · function

```
UE::MovieGraph::FMinimalCameraInfo UMovieGraphRendererBase::GetMinimalCameraInfo(UMovieGraphEvaluatedConfig * InConfig,const int32 InCameraIndex) const
```

Возвращает результат GetMinimalCameraInfo с аргументами InCameraIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает GetMinimalCameraInfo(InCameraIndex)
```

<a id="sym-510245"></a>

## UMovieGraphRendererBase::GetMinimalCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 260 · function

```
UE::MovieGraph::FMinimalCameraInfo UMovieGraphRendererBase::GetMinimalCameraInfo(const int32 InCameraIndex) const
```

Возвращает результат UE::MovieGraph::FMinimalCameraInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает UE::MovieGraph::FMinimalCameraInfo()
```

<a id="sym-510246"></a>

## UMovieGraphRendererBase::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 262 · prototype

```
UE_API UMovieGraphPipeline * UMovieGraphRendererBase::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508582)

<a id="sym-510247"></a>

## UMovieGraphDataSourceBase::GetTickResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 279 · function

```
FFrameRate UMovieGraphDataSourceBase::GetTickResolution() const
```

Возвращает результат FFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает FFrameRate()
```

<a id="sym-510248"></a>

## UMovieGraphDataSourceBase::GetDisplayRate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 282 · function

```
FFrameRate UMovieGraphDataSourceBase::GetDisplayRate() const
```

Возвращает результат FFrameRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает FFrameRate()
```

<a id="sym-510249"></a>

## UMovieGraphDataSourceBase::SyncDataSourceTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 285 · function

```
void UMovieGraphDataSourceBase::SyncDataSourceTime(const FFrameTime & InTime)
```

AST · строки 285–285

```
285 Пустое тело функции.
```

<a id="sym-510250"></a>

## UMovieGraphDataSourceBase::PlayDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 288 · function

```
void UMovieGraphDataSourceBase::PlayDataSource()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-510251"></a>

## UMovieGraphDataSourceBase::PauseDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 291 · function

```
void UMovieGraphDataSourceBase::PauseDataSource()
```

AST · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-510252"></a>

## UMovieGraphDataSourceBase::StopDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 294 · function

```
void UMovieGraphDataSourceBase::StopDataSource()
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-510253"></a>

## UMovieGraphDataSourceBase::JumpDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 297 · function

```
void UMovieGraphDataSourceBase::JumpDataSource(const FFrameTime & InTimeToJumpTo)
```

AST · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-510254"></a>

## UMovieGraphDataSourceBase::CacheDataPreJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 303 · function

```
void UMovieGraphDataSourceBase::CacheDataPreJob(const FMovieGraphInitConfig & InInitConfig)
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-510255"></a>

## UMovieGraphDataSourceBase::RestoreCachedDataPostJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 304 · function

```
void UMovieGraphDataSourceBase::RestoreCachedDataPostJob()
```

AST · строки 304–304

```
304 Пустое тело функции.
```

<a id="sym-510256"></a>

## UMovieGraphDataSourceBase::UpdateShotList

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 305 · function

```
void UMovieGraphDataSourceBase::UpdateShotList()
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-510257"></a>

## UMovieGraphDataSourceBase::InitializeShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 306 · function

```
void UMovieGraphDataSourceBase::InitializeShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot,const FFrameTime & InEvalTime)
```

AST · строки 306–306

```
306 Пустое тело функции.
```

<a id="sym-510258"></a>

## UMovieGraphDataSourceBase::CacheHierarchyForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 307 · function

```
void UMovieGraphDataSourceBase::CacheHierarchyForShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-510259"></a>

## UMovieGraphDataSourceBase::RestoreHierarchyForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 308 · function

```
void UMovieGraphDataSourceBase::RestoreHierarchyForShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-510260"></a>

## UMovieGraphDataSourceBase::MuteShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 309 · function

```
void UMovieGraphDataSourceBase::MuteShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-510261"></a>

## UMovieGraphDataSourceBase::UnmuteShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 310 · function

```
void UMovieGraphDataSourceBase::UnmuteShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-510262"></a>

## UMovieGraphDataSourceBase::ExpandShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 311 · function

```
void UMovieGraphDataSourceBase::ExpandShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot,const int32 InLeftDeltaFrames,const int32 InLeftDeltaFramesUserPoV,const int32 InRightDeltaFrames,const bool bInPrepass)
```

AST · строки 311–312

```
312 Пустое тело функции.
```

<a id="sym-510263"></a>

## UMovieGraphDataSourceBase::GetCameraInformation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 318 · function

```
TArray<UE::MovieGraph::FMinimalCameraInfo> UMovieGraphDataSourceBase::GetCameraInformation(UMoviePipelineExecutorShot * InShot,bool bIncludeSidecar) const
```

AST · строки 318–318

```
318 Возвращает TArray<UE::MovieGraph::FMinimalCameraInfo>()
```

<a id="sym-510264"></a>

## UMovieGraphDataSourceBase::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 320 · prototype

```
UE_API UMovieGraphPipeline * UMovieGraphDataSourceBase::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508583)

<a id="sym-510265"></a>

## UMovieGraphAudioRendererBase::StartAudioRecording

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 331 · function

```
void UMovieGraphAudioRendererBase::StartAudioRecording()
```

AST · строки 331–331

```
331 Пустое тело функции.
```

<a id="sym-510266"></a>

## UMovieGraphAudioRendererBase::StopAudioRecording

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 334 · function

```
void UMovieGraphAudioRendererBase::StopAudioRecording()
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-510267"></a>

## UMovieGraphAudioRendererBase::ProcessAudioTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 337 · function

```
void UMovieGraphAudioRendererBase::ProcessAudioTick()
```

AST · строки 337–337

```
337 Пустое тело функции.
```

<a id="sym-510268"></a>

## UMovieGraphAudioRendererBase::SetupAudioRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 340 · function

```
void UMovieGraphAudioRendererBase::SetupAudioRendering()
```

AST · строки 340–340

```
340 Пустое тело функции.
```

<a id="sym-510269"></a>

## UMovieGraphAudioRendererBase::TeardownAudioRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 343 · function

```
void UMovieGraphAudioRendererBase::TeardownAudioRendering() const
```

AST · строки 343–343

```
343 Пустое тело функции.
```

<a id="sym-510270"></a>

## UMovieGraphAudioRendererBase::GetOwningGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 346 · prototype

```
UE_API UMovieGraphPipeline * UMovieGraphAudioRendererBase::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508584)

Комментарий исходника

```
Gets the pipeline that owns this audio output instance.
```

<a id="sym-510271"></a>

## UMovieGraphAudioRendererBase::GetAudioState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 349 · prototype

```
UE_API const MoviePipeline::FAudioState & UMovieGraphAudioRendererBase::GetAudioState() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508585)

Комментарий исходника

```
Gets the current state of the audio renderer. This is the main data source that audio-related nodes can reference.
```

<a id="sym-510272"></a>

## UE::MovieGraph::FMovieGraphOutputFutureData::FMovieGraphOutputFutureData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 390 · function

```
UE::MovieGraph::FMovieGraphOutputFutureData::FMovieGraphOutputFutureData()
```

AST · строки 390–394

```
391 Инициализирует — : Shot(nullptr) , OriginNodeClass(nullptr) , RenderLayerIndex(0)
394 Пустое тело функции.
```

<a id="sym-510273"></a>

## UE::MovieGraph::FMovieGraphSampleState::FMovieGraphSampleState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 435 · function

```
UE::MovieGraph::FMovieGraphSampleState::FMovieGraphSampleState()
```

AST · строки 435–447

```
436 Инициализирует — : bWriteSampleToDisk(false) , bRequiresAccumulator(false) , bFetchFromAccumulator(false) , bCompositeOnOtherRenders(false) , bAllowsCompositing(true) , bIsBeautyPass(false) , OverscanFraction(0.f) , CompositingSortOrder(0) , RenderLayerIndex(0) , bAllowOCIO(true) , bForceLosslessCompression(false)
447 Пустое тело функции.
```

<a id="sym-510274"></a>

## UE::MovieGraph::FMovieGraphSampleState::Copy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 449 · function

```
TSharedRef<FMovieGraphSampleState> UE::MovieGraph::FMovieGraphSampleState::Copy() const
```

AST · строки 449–452

```
451 Возвращает MakeShared<FMovieGraphSampleState>(*this)
```

<a id="sym-510275"></a>

## UE::MovieGraph::FMovieGraphOutputMergerFrame::FMovieGraphOutputMergerFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 605 · prototype

```
UE::MovieGraph::FMovieGraphOutputMergerFrame::FMovieGraphOutputMergerFrame()
```

Явное объявление · строки 605–605

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510276"></a>

## UE::MovieGraph::FMovieGraphOutputMergerFrame::GetValidationInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 637 · prototype

```
FMovieGraphRenderDataValidationInfo UE::MovieGraph::FMovieGraphOutputMergerFrame::GetValidationInfo(const FMovieGraphRenderDataIdentifier & InRenderID,bool bInDiscardCompositedRenders=true) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508586)

Комментарий исходника

```
Get filename token validation info from the (expected) render passes.
```

<a id="sym-510277"></a>

## UE::MovieGraph::IMovieGraphOutputMerger::~IMovieGraphOutputMerger

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 646 · prototype

```
UE::MovieGraph::IMovieGraphOutputMerger::~IMovieGraphOutputMerger()
```

Явное объявление · строки 646–646

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510278"></a>

## UE::MovieGraph::IMovieGraphOutputMerger::AllocateNewOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 649 · prototype

```
FMovieGraphOutputMergerFrame & UE::MovieGraph::IMovieGraphOutputMerger::AllocateNewOutputFrame_GameThread(const int32 InRenderedFrameNumber)
```

Явное объявление · строки 649–649

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510279"></a>

## UE::MovieGraph::IMovieGraphOutputMerger::GetOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 652 · prototype

```
FMovieGraphOutputMergerFrame & UE::MovieGraph::IMovieGraphOutputMerger::GetOutputFrame_GameThread(const int32 InRenderedFrameNumber)
```

Явное объявление · строки 652–652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510280"></a>

## UE::MovieGraph::IMovieGraphOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 655 · prototype

```
void UE::MovieGraph::IMovieGraphOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

Явное объявление · строки 655–655

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510281"></a>

## UE::MovieGraph::IMovieGraphOutputMerger::OnSingleSampleDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 658 · prototype

```
void UE::MovieGraph::IMovieGraphOutputMerger::OnSingleSampleDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510282"></a>

## UE::MovieGraph::IMovieGraphOutputMerger::AbandonOutstandingWork

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 661 · prototype

```
void UE::MovieGraph::IMovieGraphOutputMerger::AbandonOutstandingWork()
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510283"></a>

## UE::MovieGraph::IMovieGraphOutputMerger::GetNumOutstandingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 664 · prototype

```
int32 UE::MovieGraph::IMovieGraphOutputMerger::GetNumOutstandingFrames() const
```

Явное объявление · строки 664–664

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510284"></a>

## UE::MovieGraph::IMovieGraphOutputMerger::GetFinishedFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDataTypes.h, строка 667 · prototype

```
TQueue<FMovieGraphOutputMergerFrame> & UE::MovieGraph::IMovieGraphOutputMerger::GetFinishedFrames()
```

Явное объявление · строки 667–667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510285"></a>

## UMovieGraphDefaultAudioRenderer::UMovieGraphDefaultAudioRenderer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultAudioRenderer.h, строка 20 · prototype

```
UMovieGraphDefaultAudioRenderer::UMovieGraphDefaultAudioRenderer()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510286"></a>

## UMovieGraphDefaultAudioRenderer::StartAudioRecording

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultAudioRenderer.h, строка 24 · prototype

```
UE_API void UMovieGraphDefaultAudioRenderer::StartAudioRecording()
```

[Разбор связанной реализации](symbols-0509.md#sym-508588)

Комментарий исходника

```
UMovieGraphAudioOutputBase interface
```

<a id="sym-510287"></a>

## UMovieGraphDefaultAudioRenderer::StopAudioRecording

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultAudioRenderer.h, строка 25 · prototype

```
UE_API void UMovieGraphDefaultAudioRenderer::StopAudioRecording()
```

[Разбор связанной реализации](symbols-0509.md#sym-508589)

<a id="sym-510288"></a>

## UMovieGraphDefaultAudioRenderer::ProcessAudioTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultAudioRenderer.h, строка 26 · prototype

```
UE_API void UMovieGraphDefaultAudioRenderer::ProcessAudioTick()
```

[Разбор связанной реализации](symbols-0509.md#sym-508590)

<a id="sym-510289"></a>

## UMovieGraphDefaultAudioRenderer::SetupAudioRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultAudioRenderer.h, строка 27 · prototype

```
UE_API void UMovieGraphDefaultAudioRenderer::SetupAudioRendering()
```

[Разбор связанной реализации](symbols-0509.md#sym-508591)

<a id="sym-510290"></a>

## UMovieGraphDefaultAudioRenderer::TeardownAudioRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultAudioRenderer.h, строка 28 · prototype

```
UE_API void UMovieGraphDefaultAudioRenderer::TeardownAudioRendering() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508592)

<a id="sym-510291"></a>

## UE::MovieGraph::DefaultRenderer::FCameraInfo::FCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 56 · function

```
UE::MovieGraph::DefaultRenderer::FCameraInfo::FCameraInfo()
```

AST · строки 56–61

```
57 Инициализирует — : ViewActor(nullptr) , bAllowCameraAspectRatio(true) , DoFSensorScale(1.0f) , bUseCameraManagerPostProcess(true)
61 Пустое тело функции.
```

<a id="sym-510292"></a>

## UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams::FRenderTargetInitParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 93 · function

```
UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams::FRenderTargetInitParams()
```

AST · строки 93–100

```
94 Инициализирует — : Size(FIntPoint(0, 0)) , TargetGamma(0.f) , bForceLinearGamma(false) , PixelFormat(EPixelFormat::PF_Unknown) , bIncludeInPreviewWindow(true)
99 Пустое тело функции.
```

<a id="sym-510293"></a>

## UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 110 · function

```
bool UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams::operator ==(const FRenderTargetInitParams & InRHS) const
```

AST · строки 110–117

```
112 Возвращает Size == InRHS.Size && TargetGamma == InRHS.TargetGamma && bForceLinearGamma == InRHS.bForceLinearGamma && PixelFormat == InRHS.PixelFormat && bIncludeInPreviewWindow == InRHS.bIncludeInPreviewWindow
```

<a id="sym-510294"></a>

## UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams::operator !=

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 119 · function

```
bool UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams::operator !=(const FRenderTargetInitParams & InRHS) const
```

AST · строки 119–122

```
121 Возвращает !(*this == InRHS)
```

<a id="sym-510295"></a>

## UE::MovieGraph::DefaultRenderer::GetTypeHash

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 124 · function

```
uint32 UE::MovieGraph::DefaultRenderer::GetTypeHash(FRenderTargetInitParams Params)
```

AST · строки 124–131

```
126 Возвращает HashCombineFast(GetTypeHash(Params.Size), HashCombineFast(GetTypeHash(Params.TargetGamma), HashCombineFast(GetTypeHash(Params.bForceLinearGamma), HashCombineFast(GetTypeHash(Params.PixelFormat), GetTypeHash(Params.bIncludeInPreviewWindow)))))
```

<a id="sym-510296"></a>

## UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewDataPoolParams::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 141 · function

```
bool UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewDataPoolParams::operator ==(const FMovieGraphImagePreviewDataPoolParams & InRHS) const
```

AST · строки 141–144

```
143 Возвращает RenderInitParams == InRHS.RenderInitParams && Identifier == InRHS.Identifier
```

<a id="sym-510297"></a>

## UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewDataPoolParams::operator !=

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 146 · function

```
bool UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewDataPoolParams::operator !=(const FMovieGraphImagePreviewDataPoolParams & InRHS) const
```

AST · строки 146–149

```
148 Возвращает !(*this == InRHS)
```

<a id="sym-510298"></a>

## UE::MovieGraph::DefaultRenderer::GetTypeHash

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 151 · function

```
uint32 UE::MovieGraph::DefaultRenderer::GetTypeHash(FMovieGraphImagePreviewDataPoolParams Params)
```

AST · строки 151–154

```
153 Возвращает HashCombineFast(GetTypeHash(Params.RenderInitParams), GetTypeHash(Params.Identifier))
```

<a id="sym-510299"></a>

## UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewPoolState::FMovieGraphImagePreviewPoolState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 160 · function

```
UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewPoolState::FMovieGraphImagePreviewPoolState()
```

Передаёт управление UpdateLastUsedFrame без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает UpdateLastUsedFrame()
```

<a id="sym-510300"></a>

## UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewPoolState::UpdateLastUsedFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 169 · function

```
void UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewPoolState::UpdateLastUsedFrame()
```

Выполняет присваивание LastUsedFrame из GFrameCounter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в LastUsedFrame значение GFrameCounter
```

<a id="sym-510301"></a>

## UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewPoolState::IsStale

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 175 · function

```
bool UE::MovieGraph::DefaultRenderer::FMovieGraphImagePreviewPoolState::IsStale() const
```

AST · строки 175–179

```
177 Объявляет — constexpr int32 StaleThreshold = 3;
178 Возвращает GFrameCounter - LastUsedFrame > StaleThreshold
```

<a id="sym-510302"></a>

## UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::FInstance::FInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 186 · function

```
UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::FInstance::FInstance(TSharedPtr<MoviePipelineOverlappedAccumulatorInterface,ESPMode::ThreadSafe> InAccumulator)
```

AST · строки 186–190

```
188 Записывает в Accumulator значение InAccumulator
189 Вызывает SetIsActive(false)
```

<a id="sym-510303"></a>

## UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::FInstance::IsActive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 192 · function

```
bool UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::FInstance::IsActive() const
```

AST · строки 192–192

```
192 Возвращает bIsActive
```

<a id="sym-510304"></a>

## UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::FInstance::SetIsActive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 195 · function

```
void UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::FInstance::SetIsActive(const bool bInIsActive)
```

AST · строки 195–200

```
197 Записывает в bIsActive значение bInIsActive
198 Записывает в ActiveFrameNumber значение INDEX_NONE
199 Записывает в TaskPrereq значение UE::Tasks::FTask()
```

<a id="sym-510305"></a>

## UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::GetAccumulatorInstance_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 216 · function

```
FSurfaceAccumulatorPool::FInstancePtr UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::GetAccumulatorInstance_GameThread(int32 InFrameNumber,const FMovieGraphRenderDataIdentifier & InPassIdentifier)
```

AST · строки 216–260

```
218 Объявляет — FScopeLock ScopeLock(&CriticalSection);
221 Цикл — for (int32 Index = 0; Index < Accumulators.Num(); Index++)
223   Если (InFrameNumber == Accumulators[Index]->ActiveFrameNumber && InPassIdentifier == Accumulators[Index]->ActivePassIdentifier)
225     Возвращает Accumulators[Index]
231 Объявляет — int32 AvailableIndex = INDEX_NONE;
232 Цикл — for (int32 Index = 0; Index < Accumulators.Num(); Index++)
234   Если (!Accumulators[Index]->IsActive())
236     Записывает в AvailableIndex значение Index
237     Выходит из ближайшего цикла или switch — break;
243 Если (AvailableIndex == INDEX_NONE)
245   Записывает в AvailableIndex значение Accumulators.Num()
247   Объявляет — TSharedPtr<AccumulatorType> NewAccumulatorInstance = MakeShared<AccumulatorType>();
248   Вызывает Accumulators.Add(MakeShared<UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool::FInstance>(NewAccumulatorInstance))
249   Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Allocated a Accumulator for Pool %ls, New Pool Count: %d", *AccumulatorType::GetName().ToString(), Accumulators.Num())
254 Вызывает Accumulators[AvailableIndex]->SetIsActive(true)
255 Записывает в Accumulators[AvailableIndex]->ActiveFrameNumber значение InFrameNumber
256 Записывает в Accumulators[AvailableIndex]->ActivePassIdentifier значение InPassIdentifier
257 Записывает в Accumulators[AvailableIndex]->TaskPrereq значение UE::Tasks::FTask()
259 Возвращает Accumulators[AvailableIndex]
```

<a id="sym-510306"></a>

## UE::MovieGraph::DefaultRenderer::FMovieGraphAccumulationTask::Execute

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 270 · function

```
FGraphEventRef UE::MovieGraph::DefaultRenderer::FMovieGraphAccumulationTask::Execute(TUniqueFunction<void ()> InFunctor)
```

AST · строки 270–281

```
272 Если (LastCompletionEvent)
274   Записывает в LastCompletionEvent значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(InFunctor), GetStatId(), LastCompletionEvent)
276 Иначе
278   Записывает в LastCompletionEvent значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(InFunctor), GetStatId())
280 Возвращает LastCompletionEvent
```

<a id="sym-510307"></a>

## UE::MovieGraph::DefaultRenderer::FMovieGraphAccumulationTask::GetStatId

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 283 · function

```
TStatId UE::MovieGraph::DefaultRenderer::FMovieGraphAccumulationTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMovieGraphAccumulationTask, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMovieGraphAccumulationTask, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-510308"></a>

## UMovieGraphDefaultRenderer::GetPreviewData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 310 · prototype

```
UE_API TArray<FMovieGraphImagePreviewData> UMovieGraphDefaultRenderer::GetPreviewData() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508613)

Комментарий исходника

```
UMovieGraphRendererBase Interface
```

<a id="sym-510309"></a>

## UMovieGraphDefaultRenderer::Render

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 311 · prototype

```
UE_API void UMovieGraphDefaultRenderer::Render(const FMovieGraphTimeStepData & InTimeData)
```

[Разбор связанной реализации](symbols-0509.md#sym-508597)

<a id="sym-510310"></a>

## UMovieGraphDefaultRenderer::SetupRenderingPipelineForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 312 · prototype

```
UE_API void UMovieGraphDefaultRenderer::SetupRenderingPipelineForShot(UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0509.md#sym-508593)

<a id="sym-510311"></a>

## UMovieGraphDefaultRenderer::TeardownRenderingPipelineForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 313 · prototype

```
UE_API void UMovieGraphDefaultRenderer::TeardownRenderingPipelineForShot(UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0509.md#sym-508595)

<a id="sym-510312"></a>

## UMovieGraphDefaultRenderer::GetRenderTimeStatistics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 314 · prototype

```
UE_API UE::MovieGraph::FRenderTimeStatistics * UMovieGraphDefaultRenderer::GetRenderTimeStatistics(const int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0509.md#sym-508612)

<a id="sym-510313"></a>

## UMovieGraphDefaultRenderer::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 318 · prototype

```
UE_API void UMovieGraphDefaultRenderer::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0509.md#sym-508596)

Комментарий исходника

```
UObject Interface
```

<a id="sym-510314"></a>

## UMovieGraphDefaultRenderer::AddOutstandingRenderTask_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 321 · prototype

```
UE_API void UMovieGraphDefaultRenderer::AddOutstandingRenderTask_AnyThread(UE::Tasks::FTask InTask)
```

[Разбор связанной реализации](symbols-0509.md#sym-508601)

<a id="sym-510315"></a>

## UMovieGraphDefaultRenderer::GetCameraInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 332 · prototype

```
UE_API UE::MovieGraph::DefaultRenderer::FCameraInfo UMovieGraphDefaultRenderer::GetCameraInfo(const int32 InCameraIndex,const FMovieGraphRenderCameraSource * InCameraSource=nullptr) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508603)

Комментарий исходника

```
Fetches information for the given camera index.
First, if InCameraSource is provided with a non-negative camera index, its information is used.
Otherwise, it is resolved against default sequence camera or the shot's sidecar camera data.
@param InCameraIndex  Pass INDEX_NONE when using default sequence camera.
                      Pass [0..N) for multi-camera rendering (shot's sidecar or custom source).
@param InCameraSource Optional camera source. If provided but the camera index cannot be
                      resolved, falls back to the default sequence camera.
```

<a id="sym-510316"></a>

## UMovieGraphDefaultRenderer::SetHasRenderedFirstViewThisFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 333 · function

```
void UMovieGraphDefaultRenderer::SetHasRenderedFirstViewThisFrame(bool bInValue)
```

Выполняет присваивание bHasRenderedFirstViewThisFrame из bInValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–333

```
333 Записывает в bHasRenderedFirstViewThisFrame значение bInValue
```

<a id="sym-510317"></a>

## UMovieGraphDefaultRenderer::GetHasRenderedFirstViewThisFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 334 · function

```
bool UMovieGraphDefaultRenderer::GetHasRenderedFirstViewThisFrame() const
```

AST · строки 334–334

```
334 Возвращает bHasRenderedFirstViewThisFrame
```

<a id="sym-510318"></a>

## UMovieGraphDefaultRenderer::GetCameraOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 343 · prototype

```
UE_API float UMovieGraphDefaultRenderer::GetCameraOverscan(int32 InCameraIndex,const FMovieGraphRenderCameraSource * InCameraSource=nullptr)
```

[Разбор связанной реализации](symbols-0509.md#sym-508605)

Комментарий исходника

```
Gets the overscan value for the specified camera.
@param InCameraIndex  Pass INDEX_NONE when using default sequence camera.
                      Pass [0..N) for multi-camera rendering (shot's sidecar or custom source).
@param InCameraSource Optional camera source. If provided but the camera index cannot be
                      resolved, falls back to the default sequence camera.
```

<a id="sym-510319"></a>

## UMovieGraphDefaultRenderer::WarnAboutAnimatedOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 347 · prototype

```
UE_API void UMovieGraphDefaultRenderer::WarnAboutAnimatedOverscan(float InInitialOverscan)
```

[Разбор связанной реализации](symbols-0509.md#sym-508606)

Комментарий исходника

```
Outputs a warning message regarding animated overscan to the MRQ log if one has not already been output
```

<a id="sym-510320"></a>

## UMovieGraphDefaultRenderer::GetOrCreateViewRenderTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 350 · prototype

```
UE_API UTextureRenderTarget2D * UMovieGraphDefaultRenderer::GetOrCreateViewRenderTarget(const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InInitParams,const FMovieGraphRenderDataIdentifier & InIdentifier)
```

[Разбор связанной реализации](symbols-0509.md#sym-508607)

<a id="sym-510321"></a>

## UMovieGraphDefaultRenderer::GetOrCreateSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 351 · prototype

```
UE_API FMoviePipelineSurfaceQueuePtr UMovieGraphDefaultRenderer::GetOrCreateSurfaceQueue(const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InInitParams)
```

[Разбор связанной реализации](symbols-0509.md#sym-508610)

<a id="sym-510322"></a>

## UMovieGraphDefaultRenderer::GetOrCreateAccumulatorPool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 354 · function

```
FMoviePipelineAccumulatorPoolPtr UMovieGraphDefaultRenderer::GetOrCreateAccumulatorPool()
```

AST · строки 354–367

```
356 Если (const FMoviePipelineAccumulatorPoolPtr* ExistingAccumulatorPool = PooledAccumulators.Find(AccumulatorType::GetName()))
358   Возвращает *ExistingAccumulatorPool
361 Объявляет — FMoviePipelineAccumulatorPoolPtr NewAccumulatorPool = MakeShared<UE::MovieGraph::DefaultRenderer::FSurfaceAccumulatorPool, ESPMode::ThreadSafe>();
362 Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "Allocated a Accumulator Pool for AccumulatorType: %ls", *AccumulatorType::GetName().ToString())
364 Вызывает PooledAccumulators.Emplace(AccumulatorType::GetName(), NewAccumulatorPool)
366 Возвращает NewAccumulatorPool
```

<a id="sym-510323"></a>

## UMovieGraphDefaultRenderer::UpdateRenderPassTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 370 · prototype

```
UE_API void UMovieGraphDefaultRenderer::UpdateRenderPassTelemetry(FMoviePipelineEndShotRenderTelemetryContext & InOutTelemetry) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508608)

Комментарий исходника

```
Updates telemetry as needed. Generally should only be called by the pipeline.
```

<a id="sym-510324"></a>

## UMovieGraphDefaultRenderer::CreateViewRenderTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 373 · prototype

```
UE_API TObjectPtr<UTextureRenderTarget2D> UMovieGraphDefaultRenderer::CreateViewRenderTarget(const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InInitParams) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508609)

<a id="sym-510325"></a>

## UMovieGraphDefaultRenderer::CreateSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 374 · prototype

```
UE_API FMoviePipelineSurfaceQueuePtr UMovieGraphDefaultRenderer::CreateSurfaceQueue(const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InInitParams) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508611)

<a id="sym-510326"></a>

## UMovieGraphDefaultRenderer::GetCameraLocationsForFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 380 · prototype

```
UE_API void UMovieGraphDefaultRenderer::GetCameraLocationsForFrame(TArray<FVector> & OutLocations,UMoviePipelineExecutorShot * InShot,bool bIncludeSidecar=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508600)

Комментарий исходника

```
Gets the camera locations for the current frame to inform the grass system of where streaming is required. If bIncludeSidecar is false, only the primary camera location is considered,
otherwise it'll provide all the camera locations for multi-camera streaming (which can increase resource requirements).
```

<a id="sym-510327"></a>

## UMovieGraphDefaultRenderer::FlushAsyncEngineSystems

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 381 · prototype

```
UE_API void UMovieGraphDefaultRenderer::FlushAsyncEngineSystems(const TObjectPtr<UMovieGraphEvaluatedConfig> & InConfig) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508598)

<a id="sym-510328"></a>

## UMovieGraphDefaultRenderer::GetCameraInfoImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 384 · prototype

```
UE_API UE::MovieGraph::DefaultRenderer::FCameraInfo UMovieGraphDefaultRenderer::GetCameraInfoImpl(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508602)

Комментарий исходника

```
Fetches information for the given camera index. Should be "-1" when not using multi-camera rendering, or [0, n] based on the shot's sidecar camera data when using multi-camera rendering.
```

<a id="sym-510329"></a>

## UMovieGraphDefaultRenderer::GetCameraOverscanImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphDefaultRenderer.h, строка 389 · prototype

```
UE_API float UMovieGraphDefaultRenderer::GetCameraOverscanImpl(int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0509.md#sym-508604)

Комментарий исходника

```
Gets the overscan value for the specified camera. First checks to see if any cached overscan value exists and returning it, and if
no cached value was found, gets the camera's live overscan value and caches it.
```

<a id="sym-510330"></a>

## UMovieGraphEdge::IsValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphEdge.h, строка 26 · prototype

```
UE_API bool UMovieGraphEdge::IsValid() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508614)

Комментарий исходника

```
Whether the edge is valid or not. Being valid means it contains a non-null input and output pin.
```

<a id="sym-510331"></a>

## UMovieGraphEdge::GetOtherPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphEdge.h, строка 32 · prototype

```
UE_API UMovieGraphPin * UMovieGraphEdge::GetOtherPin(const UMovieGraphPin * InFirstPin,const bool bFollowRerouteConnections=false)
```

[Разбор связанной реализации](symbols-0509.md#sym-508615)

Комментарий исходника

```
Gets the pin on the other side of the edge. If bFollowRerouteConnections is true, reroute nodes will be passthrough, and this method will
continue traversing edges until a pin on a non-reroute node is found.
```

<a id="sym-510332"></a>

## FMovieGraphResolveArgs::FMovieGraphResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphFilenameResolveParams.h, строка 32 · prototype

```
FMovieGraphResolveArgs::FMovieGraphResolveArgs()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510333"></a>

## FMovieGraphFilenameResolveParams::FMovieGraphFilenameResolveParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphFilenameResolveParams.h, строка 56 · function

```
FMovieGraphFilenameResolveParams::FMovieGraphFilenameResolveParams()
```

AST · строки 56–72

```
57 Инициализирует — : RootFrameNumber(0) , ShotFrameNumber(0) , RootFrameNumberRel(0) , ShotFrameNumberRel(0) , Version(0) , bForceRelativeFrameNumbers(false) , bEnsureAbsolutePath(true) , InitializationTime(0) , ZeroPadFrameNumberCount(0) , Job(nullptr) , Shot(nullptr) , EvaluatedConfig(nullptr) , FrameNumberOffset(0) , DefaultFrameRate(FFrameRate(24, 1))
71 Пустое тело функции.
```

<a id="sym-510334"></a>

## FMovieGraphFilenameResolveParams::MakeResolveParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphFilenameResolveParams.h, строка 75 · prototype

```
UE_API FMovieGraphFilenameResolveParams FMovieGraphFilenameResolveParams::MakeResolveParams(const FMovieGraphRenderDataIdentifier & InRenderId,const UMovieGraphPipeline * InPipeline,const TObjectPtr<UMovieGraphEvaluatedConfig> & InEvaluatedConfig,const FMovieGraphTraversalContext & InTraversalContext,const TMap<FString,FString> & InAdditionalFormatArgs={},const UE::MovieGraph::FMovieGraphSampleState * InSamplePayload=nullptr)
```

[Разбор связанной реализации](symbols-0509.md#sym-508616)

Комментарий исходника

```
Convenience function to make filename resolve parameters for output files, or OCIO contexts.
```

<a id="sym-510335"></a>

## UMovieGraphLinearTimeStep::UMovieGraphLinearTimeStep

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphLinearTimeStep.h, строка 22 · prototype

```
UMovieGraphLinearTimeStep::UMovieGraphLinearTimeStep()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510336"></a>

## UMovieGraphLinearTimeStep::GetNextTemporalRangeIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphLinearTimeStep.h, строка 25 · prototype

```
UE_API int32 UMovieGraphLinearTimeStep::GetNextTemporalRangeIndex() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508617)

<a id="sym-510337"></a>

## UMovieGraphLinearTimeStep::GetTemporalSampleCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphLinearTimeStep.h, строка 26 · prototype

```
UE_API int32 UMovieGraphLinearTimeStep::GetTemporalSampleCount() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508618)

<a id="sym-510338"></a>

## UMovieGraphMultiValueContainer::UMovieGraphMultiValueContainer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 10 · function

```
UMovieGraphMultiValueContainer::UMovieGraphMultiValueContainer()
```

AST · строки 10–17

```
12 Если (!HasAnyFlags(RF_ClassDefaultObject))
14   Записывает в ValuesView значение NewObject<UMovieGraphMutableValueView>(this, TEXT("ValuesView"))
15   Вызывает ValuesView->ViewProperties(&Values)
```

<a id="sym-510339"></a>

## UMovieGraphMultiValueContainer::AddProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 19 · function

```
bool UMovieGraphMultiValueContainer::AddProperty(const FName & InPropertyName,const EMovieGraphValueType ValueType,UObject * InValueTypeObject,const TMap<FName,FString> & InMetadata)
```

Возвращает результат ValuesView->AddProperty с аргументами InPropertyName, ValueType, InValueTypeObject, InMetadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает ValuesView->AddProperty(InPropertyName, ValueType, InValueTypeObject, InMetadata)
```

<a id="sym-510340"></a>

## UMovieGraphMultiValueContainer::RemoveProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 24 · function

```
bool UMovieGraphMultiValueContainer::RemoveProperty(const FName & InPropertyName)
```

Возвращает результат ValuesView->RemoveProperty с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает ValuesView->RemoveProperty(InPropertyName)
```

<a id="sym-510341"></a>

## UMovieGraphMultiValueContainer::HasProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 29 · function

```
bool UMovieGraphMultiValueContainer::HasProperty(const FName & InPropertyName)
```

Возвращает результат ValuesView->HasProperty с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает ValuesView->HasProperty(InPropertyName)
```

<a id="sym-510342"></a>

## UMovieGraphMultiValueContainer::GetNumProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 34 · function

```
int32 UMovieGraphMultiValueContainer::GetNumProperties() const
```

Возвращает результат ValuesView->GetNumProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает ValuesView->GetNumProperties()
```

<a id="sym-510343"></a>

## UMovieGraphMultiValueContainer::GetPropertyNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 39 · function

```
TArray<FName> UMovieGraphMultiValueContainer::GetPropertyNames() const
```

Возвращает результат ValuesView->GetPropertyNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает ValuesView->GetPropertyNames()
```

<a id="sym-510344"></a>

## UMovieGraphMultiValueContainer::GetPropertyMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 45 · function

```
TMap<FName,FString> UMovieGraphMultiValueContainer::GetPropertyMetadata(const FName & InPropertyName) const
```

Возвращает результат ValuesView->GetPropertyMetadata с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает ValuesView->GetPropertyMetadata(InPropertyName)
```

<a id="sym-510345"></a>

## UMovieGraphMultiValueContainer::GetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 51 · function

```
bool UMovieGraphMultiValueContainer::GetValueBool(const FName & InPropertyName,bool & bOutValue) const
```

Возвращает результат ValuesView->GetValueBool с аргументами InPropertyName, bOutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает ValuesView->GetValueBool(InPropertyName, bOutValue)
```

<a id="sym-510346"></a>

## UMovieGraphMultiValueContainer::GetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 56 · function

```
bool UMovieGraphMultiValueContainer::GetValueByte(const FName & InPropertyName,uint8 & OutValue) const
```

Возвращает результат ValuesView->GetValueByte с аргументами InPropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает ValuesView->GetValueByte(InPropertyName, OutValue)
```

<a id="sym-510347"></a>

## UMovieGraphMultiValueContainer::GetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 61 · function

```
bool UMovieGraphMultiValueContainer::GetValueInt32(const FName & InPropertyName,int32 & OutValue) const
```

Возвращает результат ValuesView->GetValueInt32 с аргументами InPropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ValuesView->GetValueInt32(InPropertyName, OutValue)
```

<a id="sym-510348"></a>

## UMovieGraphMultiValueContainer::GetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 66 · function

```
bool UMovieGraphMultiValueContainer::GetValueInt64(const FName & InPropertyName,int64 & OutValue) const
```

Возвращает результат ValuesView->GetValueInt64 с аргументами InPropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает ValuesView->GetValueInt64(InPropertyName, OutValue)
```

<a id="sym-510349"></a>

## UMovieGraphMultiValueContainer::GetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 71 · function

```
bool UMovieGraphMultiValueContainer::GetValueFloat(const FName & InPropertyName,float & OutValue) const
```

Возвращает результат ValuesView->GetValueFloat с аргументами InPropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает ValuesView->GetValueFloat(InPropertyName, OutValue)
```

<a id="sym-510350"></a>

## UMovieGraphMultiValueContainer::GetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 76 · function

```
bool UMovieGraphMultiValueContainer::GetValueDouble(const FName & InPropertyName,double & OutValue) const
```

Возвращает результат ValuesView->GetValueDouble с аргументами InPropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает ValuesView->GetValueDouble(InPropertyName, OutValue)
```

<a id="sym-510351"></a>

## UMovieGraphMultiValueContainer::GetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 81 · function

```
bool UMovieGraphMultiValueContainer::GetValueName(const FName & InPropertyName,FName & OutValue) const
```

Возвращает результат ValuesView->GetValueName с аргументами InPropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает ValuesView->GetValueName(InPropertyName, OutValue)
```

<a id="sym-510352"></a>

## UMovieGraphMultiValueContainer::GetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 86 · function

```
bool UMovieGraphMultiValueContainer::GetValueString(const FName & InPropertyName,FString & OutValue) const
```

Возвращает результат ValuesView->GetValueString с аргументами InPropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает ValuesView->GetValueString(InPropertyName, OutValue)
```

<a id="sym-510353"></a>

## UMovieGraphMultiValueContainer::GetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 91 · function

```
bool UMovieGraphMultiValueContainer::GetValueText(const FName & InPropertyName,FText & OutValue) const
```

Возвращает результат ValuesView->GetValueText с аргументами InPropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает ValuesView->GetValueText(InPropertyName, OutValue)
```

<a id="sym-510354"></a>

## UMovieGraphMultiValueContainer::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 96 · function

```
bool UMovieGraphMultiValueContainer::GetValueEnum(const FName & InPropertyName,uint8 & OutValue,const UEnum * RequestedEnum) const
```

Возвращает результат ValuesView->GetValueEnum с аргументами InPropertyName, OutValue, RequestedEnum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает ValuesView->GetValueEnum(InPropertyName, OutValue, RequestedEnum)
```

<a id="sym-510355"></a>

## UMovieGraphMultiValueContainer::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 101 · function

```
bool UMovieGraphMultiValueContainer::GetValueStruct(const FName & InPropertyName,FStructView & OutValue,const UScriptStruct * RequestedStruct) const
```

Возвращает результат ValuesView->GetValueStruct с аргументами InPropertyName, OutValue, RequestedStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает ValuesView->GetValueStruct(InPropertyName, OutValue, RequestedStruct)
```

<a id="sym-510356"></a>

## UMovieGraphMultiValueContainer::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 106 · function

```
bool UMovieGraphMultiValueContainer::GetValueObject(const FName & InPropertyName,UObject * & OutValue,const UClass * RequestedClass) const
```

Возвращает результат ValuesView->GetValueObject с аргументами InPropertyName, OutValue, RequestedClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает ValuesView->GetValueObject(InPropertyName, OutValue, RequestedClass)
```

<a id="sym-510357"></a>

## UMovieGraphMultiValueContainer::GetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 111 · function

```
bool UMovieGraphMultiValueContainer::GetValueClass(const FName & InPropertyName,UClass * & OutValue) const
```

Возвращает результат ValuesView->GetValueClass с аргументами InPropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает ValuesView->GetValueClass(InPropertyName, OutValue)
```

<a id="sym-510358"></a>

## UMovieGraphMultiValueContainer::GetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 116 · function

```
FString UMovieGraphMultiValueContainer::GetValueSerializedString(const FName & InPropertyName)
```

Возвращает результат ValuesView->GetValueSerializedString с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает ValuesView->GetValueSerializedString(InPropertyName)
```

<a id="sym-510359"></a>

## UMovieGraphMultiValueContainer::SetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 121 · function

```
bool UMovieGraphMultiValueContainer::SetValueBool(const FName & InPropertyName,const bool bInValue)
```

Возвращает результат ValuesView->SetValueBool с аргументами InPropertyName, bInValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает ValuesView->SetValueBool(InPropertyName, bInValue)
```

<a id="sym-510360"></a>

## UMovieGraphMultiValueContainer::SetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 126 · function

```
bool UMovieGraphMultiValueContainer::SetValueByte(const FName & InPropertyName,const uint8 InValue)
```

Возвращает результат ValuesView->SetValueByte с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает ValuesView->SetValueByte(InPropertyName, InValue)
```

<a id="sym-510361"></a>

## UMovieGraphMultiValueContainer::SetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 131 · function

```
bool UMovieGraphMultiValueContainer::SetValueInt32(const FName & InPropertyName,const int32 InValue)
```

Возвращает результат ValuesView->SetValueInt32 с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает ValuesView->SetValueInt32(InPropertyName, InValue)
```

<a id="sym-510362"></a>

## UMovieGraphMultiValueContainer::SetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 136 · function

```
bool UMovieGraphMultiValueContainer::SetValueInt64(const FName & InPropertyName,const int64 InValue)
```

Возвращает результат ValuesView->SetValueInt64 с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает ValuesView->SetValueInt64(InPropertyName, InValue)
```

<a id="sym-510363"></a>

## UMovieGraphMultiValueContainer::SetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 141 · function

```
bool UMovieGraphMultiValueContainer::SetValueFloat(const FName & InPropertyName,const float InValue)
```

Возвращает результат ValuesView->SetValueFloat с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает ValuesView->SetValueFloat(InPropertyName, InValue)
```

<a id="sym-510364"></a>

## UMovieGraphMultiValueContainer::SetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 146 · function

```
bool UMovieGraphMultiValueContainer::SetValueDouble(const FName & InPropertyName,const double InValue)
```

Возвращает результат ValuesView->SetValueDouble с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает ValuesView->SetValueDouble(InPropertyName, InValue)
```

<a id="sym-510365"></a>

## UMovieGraphMultiValueContainer::SetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 151 · function

```
bool UMovieGraphMultiValueContainer::SetValueName(const FName & InPropertyName,const FName InValue)
```

Возвращает результат ValuesView->SetValueName с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает ValuesView->SetValueName(InPropertyName, InValue)
```

<a id="sym-510366"></a>

## UMovieGraphMultiValueContainer::SetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 156 · function

```
bool UMovieGraphMultiValueContainer::SetValueString(const FName & InPropertyName,const FString & InValue)
```

Возвращает результат ValuesView->SetValueString с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает ValuesView->SetValueString(InPropertyName, InValue)
```

<a id="sym-510367"></a>

## UMovieGraphMultiValueContainer::SetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 161 · function

```
bool UMovieGraphMultiValueContainer::SetValueText(const FName & InPropertyName,const FText & InValue)
```

Возвращает результат ValuesView->SetValueText с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает ValuesView->SetValueText(InPropertyName, InValue)
```

<a id="sym-510368"></a>

## UMovieGraphMultiValueContainer::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 166 · function

```
bool UMovieGraphMultiValueContainer::SetValueEnum(const FName & InPropertyName,const uint8 InValue,const UEnum * Enum)
```

Возвращает результат ValuesView->SetValueEnum с аргументами InPropertyName, InValue, Enum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает ValuesView->SetValueEnum(InPropertyName, InValue, Enum)
```

<a id="sym-510369"></a>

## UMovieGraphMultiValueContainer::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 171 · function

```
bool UMovieGraphMultiValueContainer::SetValueStruct(const FName & InPropertyName,FConstStructView InValue)
```

Возвращает результат ValuesView->SetValueStruct с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает ValuesView->SetValueStruct(InPropertyName, InValue)
```

<a id="sym-510370"></a>

## UMovieGraphMultiValueContainer::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 176 · function

```
bool UMovieGraphMultiValueContainer::SetValueObject(const FName & InPropertyName,UObject * InValue)
```

Возвращает результат ValuesView->SetValueObject с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает ValuesView->SetValueObject(InPropertyName, InValue)
```

<a id="sym-510371"></a>

## UMovieGraphMultiValueContainer::SetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 181 · function

```
bool UMovieGraphMultiValueContainer::SetValueClass(const FName & InPropertyName,UClass * InValue)
```

Возвращает результат ValuesView->SetValueClass с аргументами InPropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает ValuesView->SetValueClass(InPropertyName, InValue)
```

<a id="sym-510372"></a>

## UMovieGraphMultiValueContainer::SetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 186 · function

```
bool UMovieGraphMultiValueContainer::SetValueSerializedString(const FName & InPropertyName,const FString & NewValue)
```

Возвращает результат ValuesView->SetValueSerializedString с аргументами InPropertyName, NewValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает ValuesView->SetValueSerializedString(InPropertyName, NewValue)
```

<a id="sym-510373"></a>

## UMovieGraphMultiValueContainer::GetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 191 · function

```
EMovieGraphValueType UMovieGraphMultiValueContainer::GetValueType(const FName & InPropertyName) const
```

Возвращает результат ValuesView->GetValueType с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает ValuesView->GetValueType(InPropertyName)
```

<a id="sym-510374"></a>

## UMovieGraphMultiValueContainer::SetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 196 · function

```
void UMovieGraphMultiValueContainer::SetValueType(const FName & InPropertyName,EMovieGraphValueType ValueType,UObject * InValueTypeObject)
```

AST · строки 196–222

```
198 Если (ValuesView->HasProperty(InPropertyName))
201   Если ((ValuesView->GetValueType(InPropertyName) == ValueType) && (ValuesView->GetValueTypeObject(InPropertyName) == InValueTypeObject))
203     Завершает вызов без значения
206   Вызывает ValuesView->SetValueType(InPropertyName, ValueType, InValueTypeObject)
208   Ветка препроцессора — #if WITH_EDITOR
210     Объявляет — FProperty* ValuesProperty = FindFProperty<FProperty>(StaticClass(), GET_MEMBER_NAME_CHECKED(UMovieGraphMultiValueContainer, Values));
211     Объявляет — FPropertyChangedEvent PropertyEvent(ValuesProperty, EPropertyChangeType::ValueSet);
212     Вызывает PostEditChangeProperty(PropertyEvent)
216     Если (UObject* Owner = GetOuter())
218       Вызывает Owner->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-510375"></a>

## UMovieGraphMultiValueContainer::GetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 224 · function

```
const UObject * UMovieGraphMultiValueContainer::GetValueTypeObject(const FName & InPropertyName) const
```

Возвращает результат ValuesView->GetValueTypeObject с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает ValuesView->GetValueTypeObject(InPropertyName)
```

<a id="sym-510376"></a>

## UMovieGraphMultiValueContainer::SetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 229 · function

```
void UMovieGraphMultiValueContainer::SetValueTypeObject(const FName & InPropertyName,const UObject * ValueTypeObject)
```

AST · строки 229–235

```
231 Если (ValuesView->HasProperty(InPropertyName))
233   Вызывает ValuesView->SetValueTypeObject(InPropertyName, ValueTypeObject)
```

<a id="sym-510377"></a>

## UMovieGraphMultiValueContainer::GetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 237 · function

```
EMovieGraphContainerType UMovieGraphMultiValueContainer::GetValueContainerType(const FName & InPropertyName) const
```

Возвращает результат ValuesView->GetValueContainerType с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает ValuesView->GetValueContainerType(InPropertyName)
```

<a id="sym-510378"></a>

## UMovieGraphMultiValueContainer::SetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 242 · function

```
void UMovieGraphMultiValueContainer::SetValueContainerType(const FName & InPropertyName,EMovieGraphContainerType ContainerType)
```

AST · строки 242–248

```
244 Если (ValuesView->HasProperty(InPropertyName))
246   Вызывает ValuesView->SetValueContainerType(InPropertyName, ContainerType)
```

<a id="sym-510379"></a>

## UMovieGraphMultiValueContainer::GetArrayRef

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.cpp, строка 250 · function

```
TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> UMovieGraphMultiValueContainer::GetArrayRef(const FName & InPropertyName)
```

Возвращает результат ValuesView->GetArrayRef с аргументами InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает ValuesView->GetArrayRef(InPropertyName)
```

<a id="sym-510380"></a>

## UMovieGraphMultiValueContainer::UMovieGraphMultiValueContainer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 27 · prototype

```
UE_API UMovieGraphMultiValueContainer::UMovieGraphMultiValueContainer()
```

[Разбор связанной реализации](symbols-0511.md#sym-510338)

<a id="sym-510381"></a>

## UMovieGraphMultiValueContainer::AddProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 34 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::AddProperty(const FName & InPropertyName,const EMovieGraphValueType ValueType,UObject * InValueTypeObject,const TMap<FName,FString> & InMetadata)
```

[Разбор связанной реализации](symbols-0511.md#sym-510339)

Комментарий исходника

```
Adds a new property to the container. If a property by the given name already exists, no add operation will occur. Returns true
on successful add, otherwise returns false.
```

<a id="sym-510382"></a>

## UMovieGraphMultiValueContainer::RemoveProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 38 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::RemoveProperty(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0511.md#sym-510340)

Комментарий исходника

```
Removes a property by the given name. Returns true on successful remove, otherwise returns false.
```

<a id="sym-510383"></a>

## UMovieGraphMultiValueContainer::HasProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 42 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::HasProperty(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0511.md#sym-510341)

Комментарий исходника

```
Returns true if a property by the given name exists in the container, else false.
```

<a id="sym-510384"></a>

## UMovieGraphMultiValueContainer::GetNumProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 46 · prototype

```
UE_API int32 UMovieGraphMultiValueContainer::GetNumProperties() const
```

[Разбор связанной реализации](symbols-0511.md#sym-510342)

Комментарий исходника

```
Gets the number of properties that this container holds.
```

<a id="sym-510385"></a>

## UMovieGraphMultiValueContainer::GetPropertyNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 50 · prototype

```
UE_API TArray<FName> UMovieGraphMultiValueContainer::GetPropertyNames() const
```

[Разбор связанной реализации](symbols-0511.md#sym-510343)

Комментарий исходника

```
Gets the names of properties in this container.
```

<a id="sym-510386"></a>

## UMovieGraphMultiValueContainer::GetPropertyMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 55 · prototype

```
UE_API TMap<FName,FString> UMovieGraphMultiValueContainer::GetPropertyMetadata(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510344)

Комментарий исходника

```
Gets the metadata for the given property.
```

<a id="sym-510387"></a>

## UMovieGraphMultiValueContainer::GetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 60 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueBool(const FName & InPropertyName,bool & bOutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510345)

Комментарий исходника

```
Gets the bool value of the held data. Returns true on success, else false.
```

<a id="sym-510388"></a>

## UMovieGraphMultiValueContainer::GetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 64 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueByte(const FName & InPropertyName,uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510346)

Комментарий исходника

```
Gets the byte value of the held data. Returns true on success, else false.
```

<a id="sym-510389"></a>

## UMovieGraphMultiValueContainer::GetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 68 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueInt32(const FName & InPropertyName,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510347)

Комментарий исходника

```
Gets the int32 value of the held data. Returns true on success, else false.
```

<a id="sym-510390"></a>

## UMovieGraphMultiValueContainer::GetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 72 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueInt64(const FName & InPropertyName,int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510348)

Комментарий исходника

```
Gets the int64 value of the held data. Returns true on success, else false.
```

<a id="sym-510391"></a>

## UMovieGraphMultiValueContainer::GetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 76 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueFloat(const FName & InPropertyName,float & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510349)

Комментарий исходника

```
Gets the float value of the held data. Returns true on success, else false.
```

<a id="sym-510392"></a>

## UMovieGraphMultiValueContainer::GetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 80 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueDouble(const FName & InPropertyName,double & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510350)

Комментарий исходника

```
Gets the double value of the held data. Returns true on success, else false.
```

<a id="sym-510393"></a>

## UMovieGraphMultiValueContainer::GetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 84 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueName(const FName & InPropertyName,FName & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510351)

Комментарий исходника

```
Gets the FName value of the held data. Returns true on success, else false.
```

<a id="sym-510394"></a>

## UMovieGraphMultiValueContainer::GetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 88 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueString(const FName & InPropertyName,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510352)

Комментарий исходника

```
Gets the FString value of the held data. Returns true on success, else false.
```

<a id="sym-510395"></a>

## UMovieGraphMultiValueContainer::GetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 92 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueText(const FName & InPropertyName,FText & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510353)

Комментарий исходника

```
Gets the FText value of the held data. Returns true on success, else false.
```

<a id="sym-510396"></a>

## UMovieGraphMultiValueContainer::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 96 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueEnum(const FName & InPropertyName,uint8 & OutValue,const UEnum * RequestedEnum=nullptr) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510354)

Комментарий исходника

```
Gets the enum value (for a specific enum) of the held data. Returns true on success, else false.
```

<a id="sym-510397"></a>

## UMovieGraphMultiValueContainer::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 99 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueStruct(const FName & InPropertyName,FStructView & OutValue,const UScriptStruct * RequestedStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510355)

Комментарий исходника

```
Gets the struct value (for a specific struct) of the held data. Returns true on success, else false.
```

<a id="sym-510398"></a>

## UMovieGraphMultiValueContainer::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 103 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueObject(const FName & InPropertyName,UObject * & OutValue,const UClass * RequestedClass=nullptr) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510356)

Комментарий исходника

```
Gets the object value (for a specific class) of the held data. Returns true on success, else false.
```

<a id="sym-510399"></a>

## UMovieGraphMultiValueContainer::GetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 107 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::GetValueClass(const FName & InPropertyName,UClass * & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510357)

Комментарий исходника

```
Gets the UClass value of the held data. Returns true on success, else false.
```

<a id="sym-510400"></a>

## UMovieGraphMultiValueContainer::GetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 111 · prototype

```
UE_API FString UMovieGraphMultiValueContainer::GetValueSerializedString(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0511.md#sym-510358)

Комментарий исходника

```
Gets the serialized string value of the held data.
```

<a id="sym-510401"></a>

## UMovieGraphMultiValueContainer::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 115 · function

```
bool UMovieGraphMultiValueContainer::GetValueEnum(const FName & InPropertyName,T & OutValue) const
```

AST · строки 115–118

```
117 Возвращает ValuesView->GetValueEnum<T>(InPropertyName, OutValue)
```

<a id="sym-510402"></a>

## UMovieGraphMultiValueContainer::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 122 · function

```
bool UMovieGraphMultiValueContainer::GetValueStruct(const FName & InPropertyName,T * & OutValue) const
```

AST · строки 122–125

```
124 Возвращает ValuesView->GetValueStruct<T>(InPropertyName, OutValue)
```

<a id="sym-510403"></a>

## UMovieGraphMultiValueContainer::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 129 · function

```
bool UMovieGraphMultiValueContainer::GetValueObject(const FName & InPropertyName,T * & OutValue) const
```

AST · строки 129–132

```
131 Возвращает ValuesView->GetValueObject<T>(InPropertyName, OutValue)
```

<a id="sym-510404"></a>

## UMovieGraphMultiValueContainer::SetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 136 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueBool(const FName & InPropertyName,const bool bInValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510359)

Комментарий исходника

```
Sets the bool value of the held data. Returns true on success, else false.
```

<a id="sym-510405"></a>

## UMovieGraphMultiValueContainer::SetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 140 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueByte(const FName & InPropertyName,const uint8 InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510360)

Комментарий исходника

```
Sets the byte value of the held data. Returns true on success, else false.
```

<a id="sym-510406"></a>

## UMovieGraphMultiValueContainer::SetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 144 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueInt32(const FName & InPropertyName,const int32 InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510361)

Комментарий исходника

```
Sets the int32 value of the held data. Returns true on success, else false.
```

<a id="sym-510407"></a>

## UMovieGraphMultiValueContainer::SetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 148 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueInt64(const FName & InPropertyName,const int64 InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510362)

Комментарий исходника

```
Sets the int64 value of the held data. Returns true on success, else false.
```

<a id="sym-510408"></a>

## UMovieGraphMultiValueContainer::SetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 152 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueFloat(const FName & InPropertyName,const float InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510363)

Комментарий исходника

```
Sets the float value of the held data. Returns true on success, else false.
```

<a id="sym-510409"></a>

## UMovieGraphMultiValueContainer::SetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 156 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueDouble(const FName & InPropertyName,const double InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510364)

Комментарий исходника

```
Sets the double value of the held data. Returns true on success, else false.
```

<a id="sym-510410"></a>

## UMovieGraphMultiValueContainer::SetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 160 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueName(const FName & InPropertyName,const FName InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510365)

Комментарий исходника

```
Sets the FName value of the held data. Returns true on success, else false.
```

<a id="sym-510411"></a>

## UMovieGraphMultiValueContainer::SetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 164 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueString(const FName & InPropertyName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510366)

Комментарий исходника

```
Sets the FString value of the held data. Returns true on success, else false.
```

<a id="sym-510412"></a>

## UMovieGraphMultiValueContainer::SetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 168 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueText(const FName & InPropertyName,const FText & InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510367)

Комментарий исходника

```
Sets the FText value of the held data. Returns true on success, else false.
```

<a id="sym-510413"></a>

## UMovieGraphMultiValueContainer::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 172 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueEnum(const FName & InPropertyName,const uint8 InValue,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0511.md#sym-510368)

Комментарий исходника

```
Sets the enum value of the held data. Returns true on success, else false.
```

<a id="sym-510414"></a>

## UMovieGraphMultiValueContainer::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 175 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueStruct(const FName & InPropertyName,FConstStructView InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510369)

Комментарий исходника

```
Sets the struct value of the held data. Returns true on success, else false.
```

<a id="sym-510415"></a>

## UMovieGraphMultiValueContainer::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 179 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueObject(const FName & InPropertyName,UObject * InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510370)

Комментарий исходника

```
Sets the object value of the held data. Returns true on success, else false.
```

<a id="sym-510416"></a>

## UMovieGraphMultiValueContainer::SetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 183 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueClass(const FName & InPropertyName,UClass * InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510371)

Комментарий исходника

```
Sets the class value of the held data. Returns true on success, else false.
```

<a id="sym-510417"></a>

## UMovieGraphMultiValueContainer::SetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 187 · prototype

```
UE_API bool UMovieGraphMultiValueContainer::SetValueSerializedString(const FName & InPropertyName,const FString & NewValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510372)

Комментарий исходника

```
Sets the serialized value of the held data. The string should be the serialized representation of the value. Returns true on success, else false.
```

<a id="sym-510418"></a>

## UMovieGraphMultiValueContainer::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 191 · function

```
bool UMovieGraphMultiValueContainer::SetValueEnum(const FName & InPropertyName,const T InValue)
```

AST · строки 191–194

```
193 Возвращает ValuesView->SetValueEnum<T>(InPropertyName, InValue)
```

<a id="sym-510419"></a>

## UMovieGraphMultiValueContainer::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 198 · function

```
bool UMovieGraphMultiValueContainer::SetValueStruct(const FName & InPropertyName,const T & InValue)
```

AST · строки 198–201

```
200 Возвращает ValuesView->SetValueStruct<T>(InPropertyName, InValue)
```

<a id="sym-510420"></a>

## UMovieGraphMultiValueContainer::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 205 · function

```
bool UMovieGraphMultiValueContainer::SetValueObject(const FName & InPropertyName,T * InValue)
```

AST · строки 205–208

```
207 Возвращает ValuesView->SetValueObject<T>(InPropertyName, InValue)
```

<a id="sym-510421"></a>

## UMovieGraphMultiValueContainer::GetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 212 · prototype

```
UE_API EMovieGraphValueType UMovieGraphMultiValueContainer::GetValueType(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510373)

Комментарий исходника

```
Gets the type of the stored data.
```

<a id="sym-510422"></a>

## UMovieGraphMultiValueContainer::SetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 216 · prototype

```
UE_API void UMovieGraphMultiValueContainer::SetValueType(const FName & InPropertyName,EMovieGraphValueType ValueType,UObject * InValueTypeObject=nullptr)
```

[Разбор связанной реализации](symbols-0511.md#sym-510374)

Комментарий исходника

```
Sets the type of the stored data. Enums, structs, and classes must specify a value type object.
```

<a id="sym-510423"></a>

## UMovieGraphMultiValueContainer::GetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 220 · prototype

```
UE_API const UObject * UMovieGraphMultiValueContainer::GetValueTypeObject(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510375)

Комментарий исходника

```
Gets the object that defines the enum, struct, or class.
```

<a id="sym-510424"></a>

## UMovieGraphMultiValueContainer::SetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 224 · prototype

```
UE_API void UMovieGraphMultiValueContainer::SetValueTypeObject(const FName & InPropertyName,const UObject * ValueTypeObject)
```

[Разбор связанной реализации](symbols-0511.md#sym-510376)

Комментарий исходника

```
Sets the object that defines the enum, struct, or class.
```

<a id="sym-510425"></a>

## UMovieGraphMultiValueContainer::GetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 228 · prototype

```
UE_API EMovieGraphContainerType UMovieGraphMultiValueContainer::GetValueContainerType(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510377)

Комментарий исходника

```
Gets the container type of the stored value.
```

<a id="sym-510426"></a>

## UMovieGraphMultiValueContainer::SetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 232 · prototype

```
UE_API void UMovieGraphMultiValueContainer::SetValueContainerType(const FName & InPropertyName,EMovieGraphContainerType ContainerType)
```

[Разбор связанной реализации](symbols-0511.md#sym-510378)

Комментарий исходника

```
Sets the container type of the stored value.
```

<a id="sym-510427"></a>

## UMovieGraphMultiValueContainer::GetArrayRef

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphMultiValueContainer.h, строка 238 · prototype

```
UE_API TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> UMovieGraphMultiValueContainer::GetArrayRef(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0511.md#sym-510379)

Комментарий исходника

```
Gets a reference to the array backing the value, if any. GetValueContainerType() will return
EMovieGraphContainerType::Array if the value is holding an array.
```

<a id="sym-510428"></a>

## FMovieGraphNamedResolution::FMovieGraphNamedResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNamedResolution.h, строка 18 · prototype

```
FMovieGraphNamedResolution::FMovieGraphNamedResolution()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510429"></a>

## FMovieGraphNamedResolution::FMovieGraphNamedResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNamedResolution.h, строка 20 · function

```
FMovieGraphNamedResolution::FMovieGraphNamedResolution(const FName & InResolutionProfileName,const FIntPoint InResolution,const FString & InDescription)
```

AST · строки 20–25

```
22 Инициализирует — : ProfileName(InResolutionProfileName) , Resolution(InResolution) , Description(InDescription)
25 Пустое тело функции.
```

<a id="sym-510430"></a>

## FMovieGraphNamedResolution::IsValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNamedResolution.h, строка 40 · function

```
bool FMovieGraphNamedResolution::IsValid() const
```

AST · строки 40–43

```
42 Возвращает !ProfileName.IsNone() && Resolution.X > 0 && Resolution.Y > 0
```

<a id="sym-510431"></a>

## LexToString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNamedResolution.h, строка 63 · function

```
FString LexToString(const FMovieGraphNamedResolution InResolution)
```

AST · строки 63–66

```
65 Возвращает FString::Printf(TEXT("%s [%d, %d]"), *InResolution.ProfileName.ToString(), InResolution.Resolution.X, InResolution.Resolution.Y)
```

<a id="sym-510432"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnMovieGraphNodeChanged,const UMovieGraphNode *)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphNodeChanged,const UMovieGraphNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510433"></a>

## FMovieGraphPropertyInfo::IsSamePropertyAs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 83 · function

```
bool FMovieGraphPropertyInfo::IsSamePropertyAs(const FMovieGraphPropertyInfo & Other) const
```

AST · строки 83–86

```
85 Возвращает (Name == Other.Name) && (bIsDynamicProperty == Other.bIsDynamicProperty)
```

<a id="sym-510434"></a>

## FMovieGraphPropertyInfo::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 88 · function

```
bool FMovieGraphPropertyInfo::operator ==(const FMovieGraphPropertyInfo & Other) const
```

AST · строки 88–97

```
90 Возвращает (Name == Other.Name) && (ContextMenuName.EqualTo(Other.ContextMenuName)) && (PromotionName == Other.PromotionName) && (bIsDynamicProperty == Other.bIsDynamicProperty) && (ValueType == Other.ValueType) && (ValueTypeObject == Other.ValueTypeObject) && (bIsPermanentlyExposed == Other.bIsPermanentlyExposed)
```

<a id="sym-510435"></a>

## FMovieGraphTokenResolveContext::FMovieGraphTokenResolveContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 109 · prototype

```
FMovieGraphTokenResolveContext::FMovieGraphTokenResolveContext()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510436"></a>

## UMovieGraphNode::UMovieGraphNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 142 · prototype

```
UMovieGraphNode::UMovieGraphNode()
```

[Разбор связанной реализации](symbols-0509.md#sym-508620)

<a id="sym-510437"></a>

## UMovieGraphNode::GetInputPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 146 · function

```
const TArray<UMovieGraphPin * > & UMovieGraphNode::GetInputPins() const
```

Границы Ctags · строки 146–146

```
146 Возвращает InputPins
```

<a id="sym-510438"></a>

## UMovieGraphNode::GetOutputPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 150 · function

```
const TArray<UMovieGraphPin * > & UMovieGraphNode::GetOutputPins() const
```

Границы Ctags · строки 150–150

```
150 Возвращает OutputPins
```

<a id="sym-510439"></a>

## UMovieGraphNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 154 · function

```
TArray<FMovieGraphPinProperties> UMovieGraphNode::GetInputPinProperties() const
```

AST · строки 154–157

```
156 Возвращает TArray<FMovieGraphPinProperties>()
```

<a id="sym-510440"></a>

## UMovieGraphNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 161 · function

```
TArray<FMovieGraphPinProperties> UMovieGraphNode::GetOutputPinProperties() const
```

AST · строки 161–164

```
163 Возвращает TArray<FMovieGraphPinProperties>()
```

<a id="sym-510441"></a>

## UMovieGraphNode::GetResolvedValueForOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 170 · function

```
FString UMovieGraphNode::GetResolvedValueForOutputPin(const FName & InPinName,const FMovieGraphTraversalContext * InContext) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает FString()
```

<a id="sym-510442"></a>

## UMovieGraphNode::GetResolvedValueForOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 179 · function

```
bool UMovieGraphNode::GetResolvedValueForOutputPin(const FName & InPinName,const FMovieGraphTraversalContext * InContext,TObjectPtr<UMovieGraphValueContainer> & OutValueContainer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–182

```
181 Возвращает false
```

<a id="sym-510443"></a>

## UMovieGraphNode::GetDynamicPropertyDescriptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 188 · function

```
TArray<FPropertyBagPropertyDesc> UMovieGraphNode::GetDynamicPropertyDescriptions() const
```

AST · строки 188–191

```
190 Возвращает TArray<FPropertyBagPropertyDesc>()
```

<a id="sym-510444"></a>

## UMovieGraphNode::SetDynamicPropertyValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 197 · prototype

```
bool UMovieGraphNode::SetDynamicPropertyValue(const FName PropertyName,const FString & InNewValue)
```

[Разбор связанной реализации](symbols-0509.md#sym-508650)

Комментарий исходника

```
Sets the value of the dynamic property with the specified name. Note that the provided value must be the serialized
representation of the value. Returns true upon success, else false.
```

<a id="sym-510445"></a>

## UMovieGraphNode::GetDynamicPropertyValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 203 · prototype

```
bool UMovieGraphNode::GetDynamicPropertyValue(const FName PropertyName,FString & OutValue)
```

[Разбор связанной реализации](symbols-0509.md#sym-508651)

Комментарий исходника

```
Gets the value of the dynamic property with the specified name. Provides the serialized value of the property in
"OutValue". Returns true if "OutValue" was set and there were no errors, else returns false.
```

<a id="sym-510446"></a>

## UMovieGraphNode::GetDynamicPropertiesView

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 210 · prototype

```
UMovieGraphMutableValueView * UMovieGraphNode::GetDynamicPropertiesView() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508652)

Комментарий исходника

```
Gets the dynamic properties as a view. The view provides a scripting-friendly way of getting and modifying the values
within the dynamic properties.
```

<a id="sym-510447"></a>

## UMovieGraphNode::FindOverridePropertyForDynamicProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 213 · prototype

```
const FBoolProperty * UMovieGraphNode::FindOverridePropertyForDynamicProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508653)

Комментарий исходника

```
Gets the override property for the specified dynamic property. If one does not exist, returns nullptr.
```

<a id="sym-510448"></a>

## UMovieGraphNode::IsDynamicPropertyOverridden

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 219 · prototype

```
bool UMovieGraphNode::IsDynamicPropertyOverridden(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508654)

Комментарий исходника

```
Returns true if the dynamic property with the provided name has been overridden, else false. Note that the name
provided should not be prefixed with "bOverride_".
```

<a id="sym-510449"></a>

## UMovieGraphNode::SetDynamicPropertyOverridden

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 225 · prototype

```
void UMovieGraphNode::SetDynamicPropertyOverridden(const FName & InPropertyName,const bool bIsOverridden)
```

[Разбор связанной реализации](symbols-0509.md#sym-508655)

Комментарий исходника

```
Sets the dynamic property with the provided name to the specified override state. Note that the name provided
should not be prefixed with "bOverride_".
```

<a id="sym-510450"></a>

## UMovieGraphNode::GetOverrideablePropertyInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 229 · prototype

```
TArray<FMovieGraphPropertyInfo> UMovieGraphNode::GetOverrideablePropertyInfo() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508656)

Комментарий исходника

```
Gets the information about properties which can be exposed as a pin on the node.
```

<a id="sym-510451"></a>

## UMovieGraphNode::GetExposedProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 233 · function

```
TArray<FMovieGraphPropertyInfo> UMovieGraphNode::GetExposedProperties() const
```

AST · строки 233–236

```
235 Возвращает ExposedPropertyInfo
```

<a id="sym-510452"></a>

## UMovieGraphNode::EvaluatePinsToFollow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 247 · prototype

```
TArray<UMovieGraphPin * > UMovieGraphNode::EvaluatePinsToFollow(FMovieGraphEvaluationContext & InContext) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508657)

Комментарий исходника

```
Used to determine which pins we should follow when trying to traverse the graph.
By default we will follow any input pin (with Branch type) on the node, but override this in
inherited classes and change that if you need custom logic, such as boolean nodes that want 
to choose one or the other based on the results of a conditional property.

Note that if custom logic is provided, the case where the node is disabled should be handled
as well.
```

<a id="sym-510453"></a>

## UMovieGraphNode::GetPropertyValueContainerForPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 255 · function

```
UMovieGraphValueContainer * UMovieGraphNode::GetPropertyValueContainerForPin(const FString & InPinName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 255–258

```
257 Возвращает nullptr
```

<a id="sym-510454"></a>

## UMovieGraphNode::TogglePromotePropertyToPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 262 · prototype

```
void UMovieGraphNode::TogglePromotePropertyToPin(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508622)

Комментарий исходника

```
Toggles the promotion of the property with the given name to a pin on the node.
```

<a id="sym-510455"></a>

## UMovieGraphNode::PromotePropertyToPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 266 · prototype

```
void UMovieGraphNode::PromotePropertyToPin(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508624)

Комментарий исходника

```
Promotes the given PropertyName to a pinned property, if it is found in GetOverrideablePropertyInfo(). Throws a kismet (scripting) exception if it isn't a overridable property.
```

<a id="sym-510456"></a>

## UMovieGraphNode::UnpromotePropertyFromPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 270 · prototype

```
void UMovieGraphNode::UnpromotePropertyFromPin(const FName & PropertyName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508625)

Комментарий исходника

```
Unpromotes a given PropertyName from being pinned. Throws a kismet (scripting) exception if it's not already exposed. See GetExposedProperties()
```

<a id="sym-510457"></a>

## UMovieGraphNode::GetCustomPromotionDefaultValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 278 · prototype

```
bool UMovieGraphNode::GetCustomPromotionDefaultValue(const FMovieGraphPropertyInfo & InPropertyInfo,FString & OutSerializedValue) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508628)

Комментарий исходника

```
Allows subclasses to provide a custom serialized default value when a property is promoted
to a variable. Called during "Promote to Variable" before writing the variable's default.
Return true and set OutSerializedValue to override; return false for normal behavior.
```

<a id="sym-510458"></a>

## UMovieGraphNode::CanBeAddedByUser

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 285 · function

```
bool UMovieGraphNode::CanBeAddedByUser() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 285–285

```
285 Возвращает true
```

<a id="sym-510459"></a>

## UMovieGraphNode::GetAllOverrideableProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 292 · prototype

```
TArray<const FProperty * > UMovieGraphNode::GetAllOverrideableProperties() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508629)

Комментарий исходника

```
Gets all overrideable properties that are defined on the node. This includes UPROPERTY-defined properties, as
well as dynamic properties. "Overrideable" means that the property has a corresponding property prefixed with
"bOverride_".
```

<a id="sym-510460"></a>

## UMovieGraphNode::UpdatePins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 294 · prototype

```
void UMovieGraphNode::UpdatePins()
```

[Разбор связанной реализации](symbols-0509.md#sym-508630)

<a id="sym-510461"></a>

## UMovieGraphNode::UpdateDynamicProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 295 · prototype

```
void UMovieGraphNode::UpdateDynamicProperties()
```

[Разбор связанной реализации](symbols-0509.md#sym-508634)

<a id="sym-510462"></a>

## UMovieGraphNode::GetGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 296 · prototype

```
class:UMovieGraphConfig * UMovieGraphNode::GetGraph() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508635)

<a id="sym-510463"></a>

## UMovieGraphNode::GetMutableDynamicProperties_Unsafe

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 304 · prototype

```
FInstancedPropertyBag * UMovieGraphNode::GetMutableDynamicProperties_Unsafe() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508636)

Комментарий исходника

```
Gets the property bag instance that backs the dynamic properties on this node.

Should not be used except for very specific, niche cases where the property bag needs to be accessed/modified directly, like
for details customizations. For normal uses, the other dynamic property methods should be used.
```

<a id="sym-510464"></a>

## UMovieGraphNode::GetInputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 312 · prototype

```
UMovieGraphPin * UMovieGraphNode::GetInputPin(const FName & InPinLabel,const EMovieGraphPinQueryRequirement PinRequirement=EMovieGraphPinQueryRequirement::BuiltInOrDynamic) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508637)

Комментарий исходника

```
Gets the input pin with the specified name, or nullptr if one could not be found. Most pins on a node are
"built-in", meaning they ship with the node. Dynamic pins (pins which are not built-in) can potentially have the
same name as a built-in (eg, the option pins on the Select node). To disambiguate between built-in and dynamic
pins, specify bIsBuiltInPin = false if trying to fetch a pin that is not built-in.
```

<a id="sym-510465"></a>

## UMovieGraphNode::GetOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 316 · prototype

```
UMovieGraphPin * UMovieGraphNode::GetOutputPin(const FName & InPinLabel) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508638)

Комментарий исходника

```
Gets the output pin with the specified name, or nullptr if one could not be found.
```

<a id="sym-510466"></a>

## UMovieGraphNode::GetFirstConnectedInputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 320 · prototype

```
UMovieGraphPin * UMovieGraphNode::GetFirstConnectedInputPin() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508639)

Комментарий исходника

```
Gets the first input pin on the node which has a connection, or nullptr if no pins are connected.
```

<a id="sym-510467"></a>

## UMovieGraphNode::GetFirstConnectedOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 324 · prototype

```
UMovieGraphPin * UMovieGraphNode::GetFirstConnectedOutputPin() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508640)

Комментарий исходника

```
Gets the first output pin on the node which has a connection, or nullptr if no pins are connected.
```

<a id="sym-510468"></a>

## UMovieGraphNode::GetGuid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 327 · function

```
const FGuid & UMovieGraphNode::GetGuid() const
```

Границы Ctags · строки 327–327

```
327 Возвращает Guid
```

<a id="sym-510469"></a>

## UMovieGraphNode::GetBranchRestriction

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 331 · function

```
EMovieGraphBranchRestriction UMovieGraphNode::GetBranchRestriction() const
```

AST · строки 331–331

```
331 Возвращает EMovieGraphBranchRestriction::Any
```

<a id="sym-510470"></a>

## UMovieGraphNode::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 335 · prototype

```
bool UMovieGraphNode::CanBeDisabled() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508641)

Комментарий исходника

```
Determines if this node can be disabled.
```

<a id="sym-510471"></a>

## UMovieGraphNode::SetDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 339 · prototype

```
void UMovieGraphNode::SetDisabled(const bool bNewDisableState)
```

[Разбор связанной реализации](symbols-0509.md#sym-508642)

Комментарий исходника

```
Set whether this node is currently disabled.
```

<a id="sym-510472"></a>

## UMovieGraphNode::IsDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 343 · prototype

```
bool UMovieGraphNode::IsDisabled() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508643)

Комментарий исходника

```
Determines if this node is currently disabled.
```

<a id="sym-510473"></a>

## UMovieGraphNode::GetNodeValidationErrors

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 350 · prototype

```
bool UMovieGraphNode::GetNodeValidationErrors(const FName & InBranchName,const UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<FText> & OutValidationErrors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508644)

Комментарий исходника

```
Gets any validation errors that the node generated. Validation errors will halt the active render, if any. Called on the fully-evaluated
node post-evaluation. Returns true if there were any errors (added to OutValidationErrors), else false.
```

<a id="sym-510474"></a>

## UMovieGraphNode::GetNodePosX

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 354 · function

```
int32 UMovieGraphNode::GetNodePosX() const
```

AST · строки 354–354

```
354 Возвращает NodePosX
```

<a id="sym-510475"></a>

## UMovieGraphNode::GetNodePosY

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 356 · function

```
int32 UMovieGraphNode::GetNodePosY() const
```

AST · строки 356–356

```
356 Возвращает NodePosY
```

<a id="sym-510476"></a>

## UMovieGraphNode::SetNodePosX

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 359 · function

```
void UMovieGraphNode::SetNodePosX(const int32 InNodePosX)
```

Выполняет присваивание NodePosX из InNodePosX. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 359–359

```
359 Записывает в NodePosX значение InNodePosX
```

<a id="sym-510477"></a>

## UMovieGraphNode::SetNodePosY

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 361 · function

```
void UMovieGraphNode::SetNodePosY(const int32 InNodePosY)
```

Выполняет присваивание NodePosY из InNodePosY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 361–361

```
361 Записывает в NodePosY значение InNodePosY
```

<a id="sym-510478"></a>

## UMovieGraphNode::GetNodeTitleColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 364 · prototype

```
FLinearColor UMovieGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508645)

Комментарий исходника

```
Gets the node's title color, as visible in the graph.
```

<a id="sym-510479"></a>

## UMovieGraphNode::GetIconAndTint

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 367 · prototype

```
FSlateIcon UMovieGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508646)

Комментарий исходника

```
Gets the node's icon and icon tint, as visible in the graph.
```

<a id="sym-510480"></a>

## UMovieGraphNode::GetNodeComment

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 370 · function

```
FString UMovieGraphNode::GetNodeComment() const
```

AST · строки 370–370

```
370 Возвращает NodeComment
```

<a id="sym-510481"></a>

## UMovieGraphNode::SetNodeComment

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 372 · function

```
void UMovieGraphNode::SetNodeComment(const FString & InNodeComment)
```

Выполняет присваивание NodeComment из InNodeComment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–372

```
372 Записывает в NodeComment значение InNodeComment
```

<a id="sym-510482"></a>

## UMovieGraphNode::IsCommentBubblePinned

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 375 · function

```
bool UMovieGraphNode::IsCommentBubblePinned() const
```

AST · строки 375–375

```
375 Возвращает bIsCommentBubblePinned
```

<a id="sym-510483"></a>

## UMovieGraphNode::SetIsCommentBubblePinned

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 377 · function

```
void UMovieGraphNode::SetIsCommentBubblePinned(const uint8 bIsPinned)
```

Выполняет присваивание bIsCommentBubblePinned из bIsPinned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 377–377

```
377 Записывает в bIsCommentBubblePinned значение bIsPinned
```

<a id="sym-510484"></a>

## UMovieGraphNode::IsCommentBubbleVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 380 · function

```
bool UMovieGraphNode::IsCommentBubbleVisible() const
```

AST · строки 380–380

```
380 Возвращает bIsCommentBubbleVisible
```

<a id="sym-510485"></a>

## UMovieGraphNode::SetIsCommentBubbleVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 382 · function

```
void UMovieGraphNode::SetIsCommentBubbleVisible(uint8 bIsVisible)
```

Выполняет присваивание bIsCommentBubbleVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 382–382

```
382 Записывает в bIsCommentBubbleVisible значение bIsVisible
```

<a id="sym-510486"></a>

## UMovieGraphNode::GetHiddenProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 391 · prototype

```
TArray<TPair<FName,UClass * >> UMovieGraphNode::GetHiddenProperties() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508647)

Комментарий исходника

```
Gets the properties on this node that should be hidden by the base UMovieGraphNode customization. The FName in the pair is the property
name, and the UClass* is the class that the property is defined on (may be a base class).

Note that other customizations can easily override this behavior, but it's useful in cases where (for example) an inherited
property should be hidden, and there aren't any other customizations needed.
```

<a id="sym-510487"></a>

## UMovieGraphNode::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 395 · prototype

```
void UMovieGraphNode::PostLoad()
```

[Разбор связанной реализации](symbols-0509.md#sym-508648)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-510488"></a>

## UMovieGraphNode::PostDuplicate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 396 · prototype

```
void UMovieGraphNode::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0509.md#sym-508649)

<a id="sym-510489"></a>

## UMovieGraphNode::GetGraphNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 414 · prototype

```
class:UEdGraphNode * UMovieGraphNode::GetGraphNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-510490"></a>

## UMovieGraphNode::GetNodeTitle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 423 · prototype

```
FText UMovieGraphNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

Явное объявление · строки 423–423

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-510491"></a>

## UMovieGraphNode::GetMenuCategory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 427 · prototype

```
FText UMovieGraphNode::GetMenuCategory() const
```

Явное объявление · строки 427–427

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-510492"></a>

## UMovieGraphNode::GetKeywords

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 431 · function

```
FText UMovieGraphNode::GetKeywords() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–431

```
431 Возвращает FText()
```

<a id="sym-510493"></a>

## UMovieGraphNode::GetExposedPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 436 · prototype

```
TArray<FMovieGraphPinProperties> UMovieGraphNode::GetExposedPinProperties() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508621)

Комментарий исходника

```
Gets the pin properties for all properties which have been exposed on the node.
```

<a id="sym-510494"></a>

## UMovieGraphNode::RegisterDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 439 · function

```
void UMovieGraphNode::RegisterDelegates()
```

AST · строки 439–439

```
439 Пустое тело функции.
```

<a id="sym-510495"></a>

## UMovieGraphSettingNode::GetInputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 496 · prototype

```
TArray<FMovieGraphPinProperties> UMovieGraphSettingNode::GetInputPinProperties() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508658)

Комментарий исходника

```
UMovieGraphNode Interface
```

<a id="sym-510496"></a>

## UMovieGraphSettingNode::GetOutputPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 497 · prototype

```
TArray<FMovieGraphPinProperties> UMovieGraphSettingNode::GetOutputPinProperties() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508659)

<a id="sym-510497"></a>

## UMovieGraphSettingNode::GetNodeInstanceName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 505 · function

```
FString UMovieGraphSettingNode::GetNodeInstanceName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–505

```
505 Возвращает FString()
```

<a id="sym-510498"></a>

## UMovieGraphSettingNode::PrepareForFlattening

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 513 · function

```
void UMovieGraphSettingNode::PrepareForFlattening(const UMovieGraphSettingNode * InSourceNode)
```

AST · строки 513–513

```
513 Пустое тело функции.
```

<a id="sym-510499"></a>

## UMovieGraphSettingNode::PostFlatten

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 528 · function

```
void UMovieGraphSettingNode::PostFlatten()
```

AST · строки 528–528

```
528 Пустое тело функции.
```

<a id="sym-510500"></a>

## UMovieGraphSettingNode::GetFormatResolveArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 539 · function

```
void UMovieGraphSettingNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

AST · строки 539–539

```
539 Пустое тело функции.
```

<a id="sym-510501"></a>

## UMovieGraphSettingNode::ResolveTokenContainingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 557 · prototype

```
void UMovieGraphSettingNode::ResolveTokenContainingProperties(TFunction<void (FString &)> & ResolveFunc,const FMovieGraphTokenResolveContext & InContext)
```

[Разбор связанной реализации](symbols-0509.md#sym-508660)

Комментарий исходника

```
Resolves the values of properties that contain {tokens} to their final value. Graph evaluation performs this step after after the graph has
been completely flattened, and it's the node's responsibility to implement this method if any of its properties have {tokens} that need to
be resolved.

All properties that need to be resolved should have ResolveFunc() called on them; this will update the node's property with the resolved
value. Regular MRG tokens, as well as tokens from the Naming Tokens (CAT) system, will be resolved. Nodes can also implement custom resolver
behavior here if needed, using the additional context provided. Select MRG tokens may not be resolved correctly here due to the point in the
graph evaluation lifecycle that this resolve step occurs (eg, {camera_name}).

Nodes that implement this method should also take care to call the super class in order to ensure inherited properties are covered.

If the properties resolved here should use the token autocomplete widget in the details panel, include the MrgTokenAutocomplete
UPROPERTY metadata on them (eg, `meta=(MrgTokenAutocomplete)`). Note that this metadata will only take effect for top-level properties
(ie, properties that are directly declared on the node); properties that are embedded in structs, for example, will not be detected.
```

<a id="sym-510502"></a>

## UMovieGraphSettingNode::BuildNewProcessCommandLineArgsImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 560 · function

```
void UMovieGraphSettingNode::BuildNewProcessCommandLineArgsImpl(TArray<FString> & InOutUnrealURLParams,TArray<FString> & InOutCommandLineArgs,TArray<FString> & InOutDeviceProfileCvars,TArray<FString> & InOutExecCmds) const
```

AST · строки 560–560

```
560 Пустое тело функции.
```

<a id="sym-510503"></a>

## UMovieGraphSettingNode::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 563 · function

```
void UMovieGraphSettingNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 563–563

```
563 Пустое тело функции.
```

<a id="sym-510504"></a>

## IMovieGraphPostRenderNode::BeginExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 581 · prototype

```
void IMovieGraphPostRenderNode::BeginExport(UMovieGraphPipeline * InMoviePipeline,TObjectPtr<UMovieGraphEvaluatedConfig> & InPrimaryJobEvaluatedGraph)
```

Явное объявление · строки 581–581

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510505"></a>

## IMovieGraphPostRenderNode::BeginShotExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 584 · prototype

```
void IMovieGraphPostRenderNode::BeginShotExport(UMovieGraphPipeline * InMoviePipeline)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510506"></a>

## IMovieGraphPostRenderNode::HasFinishedExporting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 587 · prototype

```
bool IMovieGraphPostRenderNode::HasFinishedExporting()
```

Явное объявление · строки 587–587

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-510507"></a>

## IMovieGraphEvaluationNodeInjector::InjectNodesPostEvaluation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphNode.h, строка 612 · prototype

```
void IMovieGraphEvaluationNodeInjector::InjectNodesPostEvaluation(const FName & InBranchName,UMovieGraphEvaluatedConfig * InEvaluatedConfig,TArray<UMovieGraphSettingNode * > & OutInjectedNodes)
```

[Разбор связанной реализации](symbols-0509.md#sym-508661)

Комментарий исходника

```
Injects nodes into the EVALUATED graph. Called on the fully evaluated node. All new nodes should be outered to InEvaluatedConfig. Because these
nodes are injected post-evaluation, the movie pipeline will be immediately shut down if any of the returned nodes already exist in the branch
(having two nodes of the same type in the same branch post-evaluation is not allowed). Note that modifying the Globals branch is not typically
advised because at this stage, it has already been merged into all other branches.
```

<a id="sym-510508"></a>

## FMovieGraphOCIOHelper::FMovieGraphOCIOHelper

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphOCIOHelper.h, строка 18 · prototype

```
FMovieGraphOCIOHelper::FMovieGraphOCIOHelper()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510509"></a>

## FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphOCIOHelper.h, строка 25 · prototype

```
bool FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessor(const UE::MovieGraph::FMovieGraphSampleState * InPayload,const UMovieGraphPipeline * InPipeline,const TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FOpenColorIODisplayConfiguration & InConfiguration,const TMap<FString,FString> & InContext,TArray<FPixelPreProcessor> & OutPixelPreProcessors)
```

[Разбор связанной реализации](symbols-0509.md#sym-508664)

Комментарий исходника

```
Generates a new OCIO pixel PreProcessor and appends it to OutPixelPreProcessors. An OCIO context is generated
based on the provided payload, pipeline, and evaluated graph.
```

<a id="sym-510510"></a>

## FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessorWithContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphOCIOHelper.h, строка 33 · prototype

```
bool FMovieGraphOCIOHelper::GenerateOcioPixelPreProcessorWithContext(const UE::MovieGraph::FMovieGraphSampleState * InPayload,const FOpenColorIODisplayConfiguration & InConfiguration,const TMap<FString,FString> & InResolvedContext,TArray<FPixelPreProcessor> & OutPixelPreProcessors)
```

[Разбор связанной реализации](symbols-0509.md#sym-508665)

Комментарий исходника

```
Generates a new OCIO pixel PreProcessor and appends it to OutPixelPreProcessors. The context used by OCIO is
provided via InResolvedContext.
```

<a id="sym-510511"></a>

## FMovieGraphOCIOHelper::ResolveOpenColorIOContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphOCIOHelper.h, строка 43 · prototype

```
TMap<FString,FString> FMovieGraphOCIOHelper::ResolveOpenColorIOContext(const TMap<FString,FString> & InContext,const FMovieGraphRenderDataIdentifier & InRenderId,const UMovieGraphPipeline * InPipeline,TObjectPtr<UMovieGraphEvaluatedConfig> InEvaluatedConfig,const FMovieGraphTraversalContext & InTraversalContext)
```

[Разбор связанной реализации](symbols-0509.md#sym-508666)

Комментарий исходника

```
Resolves an OpenColorIO context with supported tokens.

@return The resolved key/value context.
```

<a id="sym-510512"></a>

## FMovieGraphOCIOHelper::FOpenColorIOPixelPreProcessor::FOpenColorIOPixelPreProcessor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphOCIOHelper.h, строка 54 · prototype

```
FMovieGraphOCIOHelper::FOpenColorIOPixelPreProcessor::FOpenColorIOPixelPreProcessor(FOpenColorIOWrapperProcessor && InProcessor)
```

[Разбор связанной реализации](symbols-0509.md#sym-508662)

<a id="sym-510513"></a>

## FMovieGraphOCIOHelper::FOpenColorIOPixelPreProcessor::operator ()

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphOCIOHelper.h, строка 56 · prototype

```
void FMovieGraphOCIOHelper::FOpenColorIOPixelPreProcessor::operator ()(const FImagePixelData * PixelData) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508663)

<a id="sym-510514"></a>

## FMovieGraphOCIOHelper::CreateOpenColorIOPixelPreProcessor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphOCIOHelper.h, строка 67 · prototype

```
FPixelPreProcessor FMovieGraphOCIOHelper::CreateOpenColorIOPixelPreProcessor(const FOpenColorIOColorConversionSettings & InConversionSettings,const TMap<FString,FString> & InContext)
```

[Разбор связанной реализации](symbols-0509.md#sym-508667)

Комментарий исходника

```
Convenience function to create an OpenColorIO CPU processor based on the specified conversion settings.
We use the OpenColorIO processor wrapper directly to avoid concurrency issues with the uobjects lifetime.

@return The pixel preprocessor if successful, nullptr otherwise.
```

<a id="sym-510515"></a>

## FMovieGraphOCIOHelper::ValidateDisableTonecurve

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphOCIOHelper.h, строка 71 · prototype

```
void FMovieGraphOCIOHelper::ValidateDisableTonecurve(const UE::MovieGraph::FMovieGraphSampleState & InPayload)
```

[Разбор связанной реализации](symbols-0509.md#sym-508668)

Комментарий исходника

```
Utility function to warn the user in case they forgot to check "Disable Tone Curve", which in turn controls the render's scene capture source.
```

<a id="sym-510516"></a>

## FMovieGraphPinProperties::FMovieGraphPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 21 · prototype

```
FMovieGraphPinProperties::FMovieGraphPinProperties()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510517"></a>

## FMovieGraphPinProperties::FMovieGraphPinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 22 · function

```
FMovieGraphPinProperties::FMovieGraphPinProperties(const FName & InLabel,const EMovieGraphValueType PinType,const TObjectPtr<const UObject> & TypeObject,bool bInAllowMultipleConnections)
```

AST · строки 22–27

```
23 Инициализирует — : Label(InLabel) , Type(PinType) , TypeObject(TypeObject) , bAllowMultipleConnections(bInAllowMultipleConnections)
27 Пустое тело функции.
```

<a id="sym-510518"></a>

## FMovieGraphPinProperties::MakeBranchProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 29 · function

```
FMovieGraphPinProperties FMovieGraphPinProperties::MakeBranchProperties(const FName & InLabel=NAME_None)
```

AST · строки 29–34

```
31 Объявляет — FMovieGraphPinProperties Properties(InLabel, EMovieGraphValueType::None, nullptr, false);
32 Записывает в Properties.bIsBranch значение true
33 Возвращает MoveTemp(Properties)
```

<a id="sym-510519"></a>

## FMovieGraphPinProperties::MakeWildcardProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 36 · function

```
FMovieGraphPinProperties FMovieGraphPinProperties::MakeWildcardProperties(const FName & InLabel=NAME_None)
```

AST · строки 36–41

```
38 Объявляет — FMovieGraphPinProperties Properties(InLabel, EMovieGraphValueType::None, nullptr, false);
39 Записывает в Properties.bIsWildcard значение true
40 Возвращает MoveTemp(Properties)
```

<a id="sym-510520"></a>

## FMovieGraphPinProperties::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 74 · function

```
bool FMovieGraphPinProperties::operator ==(const FMovieGraphPinProperties & Other) const
```

AST · строки 74–82

```
76 Возвращает Label == Other.Label && Type == Other.Type && TypeObject == Other.TypeObject && bAllowMultipleConnections == Other.bAllowMultipleConnections && bIsBranch == Other.bIsBranch && bIsBuiltIn == Other.bIsBuiltIn
```

<a id="sym-510521"></a>

## FMovieGraphPinProperties::operator !=

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 84 · function

```
bool FMovieGraphPinProperties::operator !=(const FMovieGraphPinProperties & Other) const
```

AST · строки 84–87

```
86 Возвращает !(*this == Other)
```

<a id="sym-510522"></a>

## UMovieGraphPin::Modify

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 113 · prototype

```
UE_API bool UMovieGraphPin::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0509.md#sym-508686)

<a id="sym-510523"></a>

## UMovieGraphPin::AddEdgeTo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 117 · prototype

```
UE_API bool UMovieGraphPin::AddEdgeTo(UMovieGraphPin * InOtherPin)
```

[Разбор связанной реализации](symbols-0509.md#sym-508687)

<a id="sym-510524"></a>

## UMovieGraphPin::BreakEdgeTo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 118 · prototype

```
UE_API bool UMovieGraphPin::BreakEdgeTo(UMovieGraphPin * InOtherPin)
```

[Разбор связанной реализации](symbols-0509.md#sym-508688)

<a id="sym-510525"></a>

## UMovieGraphPin::BreakAllEdges

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 119 · prototype

```
UE_API bool UMovieGraphPin::BreakAllEdges()
```

[Разбор связанной реализации](symbols-0509.md#sym-508689)

<a id="sym-510526"></a>

## UMovieGraphPin::CanCreateConnection_PinConnectionResponse

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 120 · prototype

```
UE_API FPinConnectionResponse UMovieGraphPin::CanCreateConnection_PinConnectionResponse(const UMovieGraphPin * InOtherPin) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508690)

<a id="sym-510527"></a>

## UMovieGraphPin::CanCreateConnection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 123 · prototype

```
UE_API bool UMovieGraphPin::CanCreateConnection(const UMovieGraphPin * InOtherPin) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508691)

<a id="sym-510528"></a>

## UMovieGraphPin::IsConnected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 126 · prototype

```
UE_API bool UMovieGraphPin::IsConnected() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508692)

<a id="sym-510529"></a>

## UMovieGraphPin::IsInputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 129 · prototype

```
UE_API bool UMovieGraphPin::IsInputPin() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508693)

<a id="sym-510530"></a>

## UMovieGraphPin::IsOutputPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 132 · prototype

```
UE_API bool UMovieGraphPin::IsOutputPin() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508694)

<a id="sym-510531"></a>

## UMovieGraphPin::EdgeCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 136 · prototype

```
UE_API int32 UMovieGraphPin::EdgeCount() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508695)

Комментарий исходника

```
Gets the number of edges connected to this pin. May include invalid edges (which can happen if connected to an invalid node).
```

<a id="sym-510532"></a>

## UMovieGraphPin::AllowsMultipleConnections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 139 · prototype

```
UE_API bool UMovieGraphPin::AllowsMultipleConnections() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508696)

<a id="sym-510533"></a>

## UMovieGraphPin::GetFirstConnectedPin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 146 · prototype

```
UE_API UMovieGraphPin * UMovieGraphPin::GetFirstConnectedPin(const bool bFollowRerouteConnections=false) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508697)

Комментарий исходника

```
Gets the first pin connected to this pin. Returns nullptr if no valid connection exists. If bFollowRerouteConnections is true,
this method will continue traversing the graph past reroute nodes until a non-reroute pin is found.
```

<a id="sym-510534"></a>

## UMovieGraphPin::GetAllConnectedPins

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 150 · prototype

```
UE_API TArray<UMovieGraphPin * > UMovieGraphPin::GetAllConnectedPins() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508698)

Комментарий исходника

```
Gets all connected pins.
```

<a id="sym-510535"></a>

## UMovieGraphPin::GetConnectedNodes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 158 · prototype

```
UE_API TArray<UMovieGraphNode * > UMovieGraphPin::GetConnectedNodes() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508699)

Комментарий исходника

```
Utility function for scripting which gathers all of the nodes connected
to this particular pin. Equivalent to looping through all of the edges,
getting the connected pin, and then getting the node associated with that pin.
```

<a id="sym-510536"></a>

## UMovieGraphPin::IsConnectionToBranchAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 165 · prototype

```
UE_API bool UMovieGraphPin::IsConnectionToBranchAllowed(const UMovieGraphPin * OtherPin,FText & OutError) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508700)

Комментарий исходника

```
Determines if the connection between this pin and OtherPin follows branch restriction rules. OutError is populated
with an error if the connection should be rejected and the function will return false.
```

<a id="sym-510537"></a>

## UMovieGraphPin::IsPinDirectionCompatibleWith

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 169 · prototype

```
UE_API bool UMovieGraphPin::IsPinDirectionCompatibleWith(const UMovieGraphPin * OtherPin) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508703)

Комментарий исходника

```
Determines if this pin's direction is compatible with another pin's direction. One needs to be an input, and the other an output.
```

<a id="sym-510538"></a>

## UMovieGraphPin::IsTypeCompatibleWith

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 176 · prototype

```
UE_API bool UMovieGraphPin::IsTypeCompatibleWith(const UMovieGraphPin * InOtherPin) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508704)

Комментарий исходника

```
Determines if this pin's type is compatible with another pin's type. Generally the types have to match exactly in order to be compatible, but
there may be cases where different types can be used interchangeably.
```

<a id="sym-510539"></a>

## UMovieGraphPin::PropagatePinType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 198 · prototype

```
UE_API void UMovieGraphPin::PropagatePinType(const UMovieGraphPin * InInputPin,const UMovieGraphPin * InOutputPin)
```

[Разбор связанной реализации](symbols-0509.md#sym-508705)

Комментарий исходника

```
Given a pair of input and output pins which a connection was made between, propagate the type either upstream or downstream depending on
the nodes the connection was made between.
```

<a id="sym-510540"></a>

## UMovieGraphPin::PropagatePinProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 201 · prototype

```
UE_API void UMovieGraphPin::PropagatePinProperties(const FMovieGraphPinProperties PinProperties,const bool bPropagateUpstream) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508708)

Комментарий исходника

```
Propagate the given properties either upstream or downstream from this pin. This pin is not changed.
```

<a id="sym-510541"></a>

## UMovieGraphPin::MaybeRevertToWildcard

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPin.h, строка 208 · prototype

```
UE_API void UMovieGraphPin::MaybeRevertToWildcard(const UMovieGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0509.md#sym-508709)

Комментарий исходника

```
Potentially reverts InPin (and the reroute nodes connected to/from it) to a wildcard if InPin no longer has any upstream or downstream
connections that provide a type. In other words, InPin is part of a reroute "island" where the reroute nodes are only connected to other
reroute nodes.
```

<a id="sym-510542"></a>

## UMovieGraphPipeline::UMovieGraphPipeline

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 38 · prototype

```
UE_API UMovieGraphPipeline::UMovieGraphPipeline()
```

[Разбор связанной реализации](symbols-0509.md#sym-508712)

<a id="sym-510543"></a>

## UMovieGraphPipeline::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 41 · prototype

```
UE_API void UMovieGraphPipeline::Initialize(UMoviePipelineExecutorJob * InJob,const FMovieGraphInitConfig & InitConfig)
```

[Разбор связанной реализации](symbols-0509.md#sym-508713)

<a id="sym-510544"></a>

## UMovieGraphPipeline::GetCurrentJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 49 · function

```
UMoviePipelineExecutorJob * UMovieGraphPipeline::GetCurrentJob() const
```

AST · строки 49–49

```
49 Возвращает CurrentJobDuplicate
```

<a id="sym-510545"></a>

## UMovieGraphPipeline::GetInitializationTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 55 · function

```
FDateTime UMovieGraphPipeline::GetInitializationTime() const
```

AST · строки 55–55

```
55 Возвращает GraphInitializationTime
```

<a id="sym-510546"></a>

## UMovieGraphPipeline::GetInitializationTimeOffset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 63 · function

```
FTimespan UMovieGraphPipeline::GetInitializationTimeOffset() const
```

AST · строки 63–63

```
63 Возвращает InitializationTimeOffset
```

<a id="sym-510547"></a>

## UMovieGraphPipeline::SetInitializationTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 76 · function

```
void UMovieGraphPipeline::SetInitializationTime(const FDateTime & InDateTime)
```

AST · строки 76–76

```
76 Записывает в GraphInitializationTime значение InDateTime
76 Записывает в InitializationTimeOffset значение FTimespan()
```

<a id="sym-510548"></a>

## UMovieGraphPipeline::GetRootGraphForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 79 · prototype

```
UE_API UMovieGraphConfig * UMovieGraphPipeline::GetRootGraphForShot(UMoviePipelineExecutorShot * InShot) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508748)

Комментарий исходника

```
Gets the graph config for the shot if one was specified for the shot. Otherwise, gets the graph config for the associated primary job.
```

<a id="sym-510549"></a>

## UMovieGraphPipeline::GetCurrentTraversalContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 82 · prototype

```
UE_API FMovieGraphTraversalContext UMovieGraphPipeline::GetCurrentTraversalContext(const bool bForShot=true) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508749)

<a id="sym-510550"></a>

## UMovieGraphPipeline::GetActiveShotList

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 85 · function

```
const TArray<TObjectPtr<UMoviePipelineExecutorShot>> & UMovieGraphPipeline::GetActiveShotList() const
```

Границы Ctags · строки 85–85

```
85 Возвращает ActiveShotList
```

<a id="sym-510551"></a>

## UMovieGraphPipeline::GetCurrentShotIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 88 · function

```
int32 UMovieGraphPipeline::GetCurrentShotIndex() const
```

AST · строки 88–88

```
88 Возвращает CurrentShotIndex
```

<a id="sym-510552"></a>

## UMovieGraphPipeline::GetCustomEngineTimeStep

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 91 · function

```
TObjectPtr<UMovieGraphEngineTimeStep> UMovieGraphPipeline::GetCustomEngineTimeStep() const
```

AST · строки 91–91

```
91 Возвращает CustomEngineTimeStep
```

<a id="sym-510553"></a>

## UMovieGraphPipeline::SetupShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 94 · prototype

```
UE_API void UMovieGraphPipeline::SetupShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0509.md#sym-508731)

Комментарий исходника

```
Called by the TimeStepInstance when it's time to set up for another shot. Don't call this unless you know what you're doing.
```

<a id="sym-510554"></a>

## UMovieGraphPipeline::BeginShotSetup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 97 · prototype

```
UE_API void UMovieGraphPipeline::BeginShotSetup(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0509.md#sym-508732)

Комментарий исходника

```
Prepares shot hierarchy and per-shot settings before the shot's first data source evaluation.
```

<a id="sym-510555"></a>

## UMovieGraphPipeline::FinishShotSetup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 100 · prototype

```
UE_API void UMovieGraphPipeline::FinishShotSetup(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0509.md#sym-508733)

Комментарий исходника

```
Initializes render resources that require the shot's data source to have evaluated at least once.
```

<a id="sym-510556"></a>

## UMovieGraphPipeline::TeardownShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 103 · prototype

```
UE_API void UMovieGraphPipeline::TeardownShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0509.md#sym-508734)

Комментарий исходника

```
Called by the TimeStepInstance when it's time to tear down the current shot. Don't call this unless you know what you're doing.
```

<a id="sym-510557"></a>

## UMovieGraphPipeline::GetTimeStepInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 107 · prototype

```
UE_API UMovieGraphTimeStepBase * UMovieGraphPipeline::GetTimeStepInstance() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508737)

Комментарий исходника

```
Used occasionally to cross-reference other components. Don't call this unless you know what you're doing.
```

<a id="sym-510558"></a>

## UMovieGraphPipeline::GetRendererInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 111 · function

```
UMovieGraphRendererBase * UMovieGraphPipeline::GetRendererInstance() const
```

AST · строки 111–111

```
111 Возвращает GraphRendererInstance
```

<a id="sym-510559"></a>

## UMovieGraphPipeline::GetDataSourceInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 114 · function

```
UMovieGraphDataSourceBase * UMovieGraphPipeline::GetDataSourceInstance() const
```

AST · строки 114–114

```
114 Возвращает GraphDataSourceInstance
```

<a id="sym-510560"></a>

## UMovieGraphPipeline::GetAudioRendererInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 117 · function

```
UMovieGraphAudioRendererBase * UMovieGraphPipeline::GetAudioRendererInstance() const
```

AST · строки 117–117

```
117 Возвращает GraphAudioRendererInstance
```

<a id="sym-510561"></a>

## UMovieGraphPipeline::GetOutputMerger

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 120 · function

```
TSharedPtr<UE::MovieGraph::IMovieGraphOutputMerger> UMovieGraphPipeline::GetOutputMerger() const
```

AST · строки 120–120

```
120 Возвращает OutputMerger
```

<a id="sym-510562"></a>

## UMovieGraphPipeline::GetClothSimCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 123 · function

```
const TMap<TWeakObjectPtr<UObject>,TArray<MoviePipeline::FClothSimSettingsCache>> & UMovieGraphPipeline::GetClothSimCache() const
```

Границы Ctags · строки 123–123

```
123 Возвращает ClothSimCache
```

<a id="sym-510563"></a>

## UMovieGraphPipeline::GetClothSimCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 126 · function

```
TMap<TWeakObjectPtr<UObject>,TArray<MoviePipeline::FClothSimSettingsCache>> & UMovieGraphPipeline::GetClothSimCache()
```

Границы Ctags · строки 126–126

```
126 Возвращает ClothSimCache
```

<a id="sym-510564"></a>

## UMovieGraphPipeline::AddOutputFuture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 129 · prototype

```
UE_API void UMovieGraphPipeline::AddOutputFuture(TFuture<bool> && InOutputFuture,const UE::MovieGraph::FMovieGraphOutputFutureData & InData)
```

[Разбор связанной реализации](symbols-0509.md#sym-508746)

Комментарий исходника

```
Writing images to disk is an async process. When you start writing, declare a future with the filename you will eventually write to, and complete the future once it is on disk.
```

<a id="sym-510565"></a>

## UMovieGraphPipeline::SetPreviewWidgetVisible

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 132 · function

```
void UMovieGraphPipeline::SetPreviewWidgetVisible(bool bInIsVisible)
```

Передаёт управление SetPreviewWidgetVisibleImpl с аргументами bInIsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает SetPreviewWidgetVisibleImpl(bInIsVisible)
```

<a id="sym-510566"></a>

## UMovieGraphPipeline::GetGeneratedOutputData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 138 · prototype

```
UE_API TArray<FMovieGraphRenderOutputData> & UMovieGraphPipeline::GetGeneratedOutputData()
```

[Разбор связанной реализации](symbols-0509.md#sym-508719)

Комментарий исходника

```
Gets render data that was generated for each shot. This data is mutable, so processes that run after renders
complete can add their additional outputs to the generated data. Care should be taken when removing output data.
```

<a id="sym-510567"></a>

## UMovieGraphPipeline::CreateLayersInRenderLayerSubsystem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 144 · prototype

```
UE_API void UMovieGraphPipeline::CreateLayersInRenderLayerSubsystem(const UMovieGraphEvaluatedConfig * EvaluatedConfig) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508720)

Комментарий исходника

```
Resets the render layer subsystem and updates it to reflect the render layers that are present in the evaluated
graph. Does not update the contents of the layers, however. See UpdateLayerContentsInRenderLayerSubsystem().
```

<a id="sym-510568"></a>

## UMovieGraphPipeline::UpdateLayerContentsInRenderLayerSubsystem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 151 · prototype

```
UE_API void UMovieGraphPipeline::UpdateLayerContentsInRenderLayerSubsystem(const UMovieGraphEvaluatedConfig * EvaluatedConfig) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508721)

Комментарий исходника

```
Updates the contents of the layers that are currently present in the render layer subsystem by evaluating all
available collections and modifiers. To update the layers that are present in the subsystem, see
CreateLayersInRenderLayerSubsystem().
```

<a id="sym-510569"></a>

## UMovieGraphPipeline::OnMoviePipelineFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 155 · prototype

```
UE_API void UMovieGraphPipeline::OnMoviePipelineFinishedImpl()
```

[Разбор связанной реализации](symbols-0509.md#sym-508744)

<a id="sym-510570"></a>

## UMovieGraphPipeline::OnEngineTickBeginFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 157 · prototype

```
UE_API void UMovieGraphPipeline::OnEngineTickBeginFrame()
```

[Разбор связанной реализации](symbols-0509.md#sym-508723)

<a id="sym-510571"></a>

## UMovieGraphPipeline::OnEngineTickEndFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 158 · prototype

```
UE_API void UMovieGraphPipeline::OnEngineTickEndFrame()
```

[Разбор связанной реализации](symbols-0509.md#sym-508738)

<a id="sym-510572"></a>

## UMovieGraphPipeline::RenderFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 159 · prototype

```
UE_API void UMovieGraphPipeline::RenderFrame()
```

[Разбор связанной реализации](symbols-0509.md#sym-508739)

<a id="sym-510573"></a>

## UMovieGraphPipeline::BuildShotListFromDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 160 · prototype

```
UE_API void UMovieGraphPipeline::BuildShotListFromDataSource()
```

[Разбор связанной реализации](symbols-0509.md#sym-508722)

<a id="sym-510574"></a>

## UMovieGraphPipeline::ProcessOutstandingFinishedFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 167 · prototype

```
UE_API void UMovieGraphPipeline::ProcessOutstandingFinishedFrames()
```

[Разбор связанной реализации](symbols-0509.md#sym-508745)

Комментарий исходника

```
Sends the rendered pixel data to all file output nodes (they will use the "mask" provided to determine if they need to process the data).
OnReceiveImageData() will be called on each of these nodes, and in turn they will typically call AddOutputFuture() on the pipeline to
provide a future that communicates the status of their write task.
```

<a id="sym-510575"></a>

## UMovieGraphPipeline::ProcessOutstandingFutures

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 175 · prototype

```
UE_API void UMovieGraphPipeline::ProcessOutstandingFutures(const bool bStallAndProcessAllFutures=false)
```

[Разбор связанной реализации](symbols-0509.md#sym-508747)

Комментарий исходника

```
Processes any futures that have completed by updating GeneratedOutputData. Futures are processed sequentially in the order that they're
generated. If the future next-in-line to be processed has not completed, this will early exit, and must be called again to continue
processing futures. Optionally, all futures can be processed by setting "bStallAndProcessAllFutures" to true; this will still process
all futures sequentially, but waits for the current one to finish before moving on to the next (and so on).
```

<a id="sym-510576"></a>

## UMovieGraphPipeline::TickProducingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 177 · prototype

```
UE_API void UMovieGraphPipeline::TickProducingFrames()
```

[Разбор связанной реализации](symbols-0509.md#sym-508724)

<a id="sym-510577"></a>

## UMovieGraphPipeline::TickPostFinalizeExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 178 · prototype

```
UE_API void UMovieGraphPipeline::TickPostFinalizeExport(const bool bInForceFinish)
```

[Разбор связанной реализации](symbols-0509.md#sym-508726)

<a id="sym-510578"></a>

## UMovieGraphPipeline::TickFinalizeOutputContainers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 179 · prototype

```
UE_API void UMovieGraphPipeline::TickFinalizeOutputContainers(const bool bInForceFinish)
```

[Разбор связанной реализации](symbols-0509.md#sym-508725)

<a id="sym-510579"></a>

## UMovieGraphPipeline::TransitionToState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 180 · prototype

```
UE_API void UMovieGraphPipeline::TransitionToState(const EMovieRenderPipelineState InNewState)
```

[Разбор связанной реализации](symbols-0509.md#sym-508743)

<a id="sym-510580"></a>

## UMovieGraphPipeline::GetOutputNodesUsed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 181 · prototype

```
UE_API const TSet<TObjectPtr<UMovieGraphFileOutputNode>> UMovieGraphPipeline::GetOutputNodesUsed() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508750)

<a id="sym-510581"></a>

## UMovieGraphPipeline::BeginFinalize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 182 · prototype

```
UE_API void UMovieGraphPipeline::BeginFinalize()
```

[Разбор связанной реализации](symbols-0509.md#sym-508727)

<a id="sym-510582"></a>

## UMovieGraphPipeline::BeginExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 185 · prototype

```
UE_API void UMovieGraphPipeline::BeginExport()
```

[Разбор связанной реализации](symbols-0509.md#sym-508728)

Комментарий исходника

```
Begins the export process for a primary job (not called for shot jobs).
```

<a id="sym-510583"></a>

## UMovieGraphPipeline::StartUnrealInsightsCapture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 188 · prototype

```
UE_API void UMovieGraphPipeline::StartUnrealInsightsCapture(UMovieGraphEvaluatedConfig * EvaluatedConfig)
```

[Разбор связанной реализации](symbols-0509.md#sym-508729)

Комментарий исходника

```
Attempts to start an Unreal Insights capture to a file on disk adjacent to the movie output.
```

<a id="sym-510584"></a>

## UMovieGraphPipeline::StopUnrealInsightsCapture

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 190 · prototype

```
UE_API void UMovieGraphPipeline::StopUnrealInsightsCapture()
```

[Разбор связанной реализации](symbols-0509.md#sym-508730)

Комментарий исходника

```
Attempts to stop an already started Unreal Insights capture.
```

<a id="sym-510585"></a>

## UMovieGraphPipeline::LoadPreviewWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 192 · prototype

```
UE_API void UMovieGraphPipeline::LoadPreviewWidget()
```

[Разбор связанной реализации](symbols-0509.md#sym-508717)

<a id="sym-510586"></a>

## UMovieGraphPipeline::SetPreviewWidgetVisibleImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 193 · prototype

```
UE_API void UMovieGraphPipeline::SetPreviewWidgetVisibleImpl(bool bInIsVisible)
```

[Разбор связанной реализации](symbols-0509.md#sym-508718)

<a id="sym-510587"></a>

## UMovieGraphPipeline::DuplicateJobAndConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 195 · prototype

```
UE_API void UMovieGraphPipeline::DuplicateJobAndConfiguration()
```

[Разбор связанной реализации](symbols-0509.md#sym-508714)

<a id="sym-510588"></a>

## UMovieGraphPipeline::ExecutePreJobScripts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 196 · prototype

```
UE_API void UMovieGraphPipeline::ExecutePreJobScripts()
```

[Разбор связанной реализации](symbols-0509.md#sym-508753)

<a id="sym-510589"></a>

## UMovieGraphPipeline::ExecutePostJobScripts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 197 · prototype

```
UE_API void UMovieGraphPipeline::ExecutePostJobScripts(const FMoviePipelineOutputData & InData)
```

[Разбор связанной реализации](symbols-0509.md#sym-508756)

<a id="sym-510590"></a>

## UMovieGraphPipeline::ExecutePreShotScripts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 198 · prototype

```
UE_API void UMovieGraphPipeline::ExecutePreShotScripts(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0509.md#sym-508754)

<a id="sym-510591"></a>

## UMovieGraphPipeline::ExecutePostShotScripts

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 199 · prototype

```
UE_API void UMovieGraphPipeline::ExecutePostShotScripts(const FMoviePipelineOutputData & InData)
```

[Разбор связанной реализации](symbols-0509.md#sym-508755)

<a id="sym-510592"></a>

## UMovieGraphPipeline::UpdateVariableAssignmentsHelper

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 203 · prototype

```
void UMovieGraphPipeline::UpdateVariableAssignmentsHelper(JobType * InTargetJob,TMap<TObjectPtr<UMovieGraphConfig>,TObjectPtr<UMovieGraphConfig>> & InOriginalToDuplicateGraphMap)
```

[Разбор связанной реализации](symbols-0509.md#sym-508715)

Комментарий исходника

```
Helps update variable assignments on the provided job to use duplicated graphs (reflected in the original-to-duplicate graph mapping).
```

<a id="sym-510593"></a>

## UMovieGraphPipeline::SetSoloShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 206 · prototype

```
UE_API void UMovieGraphPipeline::SetSoloShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0509.md#sym-508735)

Комментарий исходника

```
Update our data source to isolate the shot we're currently working on, so that expanded shots don't interfere with each other.
```

<a id="sym-510594"></a>

## UMovieGraphPipeline::ExpandShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 212 · prototype

```
UE_API void UMovieGraphPipeline::ExpandShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot,const int32 InNumHandleFrames,const bool bInHasMultipleTemporalSamples,const bool bIsPrePass,const FFrameRate & InDisplayRate,const FFrameRate & InTickResolution,const int32 InWarmUpFrames)
```

[Разбор связанной реализации](symbols-0509.md#sym-508736)

Комментарий исходника

```
Expand our data source (for a specific shot) for various rendering features (such as handle frames). Gets called twice, once where it 
expands the ranges, and again later to actually expand the tracks. This is required due to wanting "Handle Frames" to get counted in total frame counts.
```

<a id="sym-510595"></a>

## UMovieGraphPipeline::ResolveVersionForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 216 · prototype

```
UE_API int32 UMovieGraphPipeline::ResolveVersionForShot(const TObjectPtr<UMoviePipelineExecutorShot> & Shot,const TObjectPtr<UMovieGraphEvaluatedConfig> & EvaluatedConfig)
```

[Разбор связанной реализации](symbols-0509.md#sym-508740)

Комментарий исходника

```
Resolve the version number that should be used for the specified shot (in {version} tokens).
```

<a id="sym-510596"></a>

## UMovieGraphPipeline::RequestShutdownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 219 · prototype

```
UE_API void UMovieGraphPipeline::RequestShutdownImpl(bool bIsError)
```

[Разбор связанной реализации](symbols-0509.md#sym-508741)

Комментарий исходника

```
UMoviePipelineBase Interface
```

<a id="sym-510597"></a>

## UMovieGraphPipeline::ShutdownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 220 · prototype

```
UE_API void UMovieGraphPipeline::ShutdownImpl(bool bIsError)
```

[Разбор связанной реализации](symbols-0509.md#sym-508742)

<a id="sym-510598"></a>

## UMovieGraphPipeline::IsShutdownRequestedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 221 · function

```
bool UMovieGraphPipeline::IsShutdownRequestedImpl() const
```

AST · строки 221–221

```
221 Возвращает bShutdownRequested
```

<a id="sym-510599"></a>

## UMovieGraphPipeline::GetPipelineStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 222 · function

```
EMovieRenderPipelineState UMovieGraphPipeline::GetPipelineStateImpl() const
```

AST · строки 222–222

```
222 Возвращает PipelineState
```

<a id="sym-510600"></a>

## UMovieGraphPipeline::IsPostShotCallbackNeeded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 223 · prototype

```
UE_API bool UMovieGraphPipeline::IsPostShotCallbackNeeded() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508751)

<a id="sym-510601"></a>

## UMovieGraphPipeline::BeginDestroy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphPipeline.h, строка 227 · prototype

```
UE_API void UMovieGraphPipeline::BeginDestroy()
```

[Разбор связанной реализации](symbols-0509.md#sym-508752)

Комментарий исходника

```
UObject Interface
```

<a id="sym-510602"></a>

## UMovieGraphProjectSettings::UMovieGraphProjectSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphProjectSettings.h, строка 24 · prototype

```
UE_API UMovieGraphProjectSettings::UMovieGraphProjectSettings()
```

[Разбор связанной реализации](symbols-0509.md#sym-508757)

<a id="sym-510603"></a>

## UMovieGraphProjectSettings::GetContainerName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphProjectSettings.h, строка 27 · function

```
FName UMovieGraphProjectSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FName("Project")
```

<a id="sym-510604"></a>

## UMovieGraphProjectSettings::GetCategoryName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphProjectSettings.h, строка 29 · function

```
FName UMovieGraphProjectSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FName("Plugins")
```

<a id="sym-510605"></a>

## UMovieGraphProjectSettings::FindNamedResolutionForOption

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphProjectSettings.h, строка 36 · prototype

```
UE_API const FMovieGraphNamedResolution * UMovieGraphProjectSettings::FindNamedResolutionForOption(const FName & InOption) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508758)

Комментарий исходника

```
Tries to find a match for the given option in DefaultNamedResolutions.
@param InOption The name of the option.
@return A raw pointer to an FMovieGraphNamedResolution if a match is found, nullptr otherwise.
```

<a id="sym-510606"></a>

## UMovieGraphProjectSettings::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphProjectSettings.h, строка 47 · prototype

```
UE_API void UMovieGraphProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0509.md#sym-508760)

<a id="sym-510607"></a>

## UMovieGraphProjectSettings::EnsureUniqueNamesInDefaultNamedResolutions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphProjectSettings.h, строка 50 · prototype

```
UE_API void UMovieGraphProjectSettings::EnsureUniqueNamesInDefaultNamedResolutions()
```

[Разбор связанной реализации](symbols-0509.md#sym-508764)

<a id="sym-510608"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 77 · prototype

```
EMovieGraphQuickRenderViewportLookFlags DECLARE_MULTICAST_DELEGATE(FOnMovieGraphQuickRenderGraphChanged)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMovieGraphQuickRenderGraphChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-510609"></a>

## UMovieGraphQuickRenderSettings::UMovieGraphQuickRenderSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 87 · prototype

```
UMovieGraphQuickRenderSettings::UMovieGraphQuickRenderSettings()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510610"></a>

## UMovieGraphQuickRenderSettings::GetSavedQuickRenderModeSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 91 · prototype

```
UE_API UMovieGraphQuickRenderModeSettings * UMovieGraphQuickRenderSettings::GetSavedQuickRenderModeSettings(EMovieGraphQuickRenderMode SettingsMode)
```

[Разбор связанной реализации](symbols-0509.md#sym-508765)

Комментарий исходника

```
Gets the Quick Render settings (for a specific mode) that have been persisted to disk (Saved/MovieRenderPipeline/QuickRenderSettings.uasset).
```

<a id="sym-510611"></a>

## UMovieGraphQuickRenderSettings::SaveSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 107 · prototype

```
UE_API void UMovieGraphQuickRenderSettings::SaveSettings(const UMovieGraphQuickRenderSettings * InSettings)
```

[Разбор связанной реализации](symbols-0509.md#sym-508766)

Комментарий исходника

```
Saves the settings to a uasset file (Saved/MovieRenderPipeline/QuickRenderSettings.uasset). The file will be created if it doesn't exist.
```

<a id="sym-510612"></a>

## UMovieGraphQuickRenderSettings::NotifyNeedsSave

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 111 · prototype

```
UE_API void UMovieGraphQuickRenderSettings::NotifyNeedsSave()
```

[Разбор связанной реализации](symbols-0509.md#sym-508767)

<a id="sym-510613"></a>

## UMovieGraphQuickRenderModeSettings::UMovieGraphQuickRenderModeSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 122 · prototype

```
UE_API UMovieGraphQuickRenderModeSettings::UMovieGraphQuickRenderModeSettings()
```

[Разбор связанной реализации](symbols-0509.md#sym-508769)

<a id="sym-510614"></a>

## UMovieGraphQuickRenderModeSettings::RefreshVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 130 · prototype

```
UE_API void UMovieGraphQuickRenderModeSettings::RefreshVariableAssignments(UMovieGraphQuickRenderModeSettings * InSettings)
```

[Разбор связанной реализации](symbols-0509.md#sym-508770)

Комментарий исходника

```
Within the settings object provided, refreshes the variable assignments in the settings to match the setting's GraphPreset. Note that
changing the graph preset within the editor will do this automatically, but if changing the graph outside of the editor, this may need to be
run manually.
```

<a id="sym-510615"></a>

## UMovieGraphQuickRenderModeSettings::GetVariableAssignmentsForGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 139 · prototype

```
UE_API UMovieJobVariableAssignmentContainer * UMovieGraphQuickRenderModeSettings::GetVariableAssignmentsForGraph(const TSoftObjectPtr<UMovieGraphConfig> & InGraphConfigPath) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508771)

Комментарий исходника

```
Gets the variable assignments for the specified graph asset. Note that there will normally only be one variable assignment container for these
quick render settings (the assignments for the graph specified in `GraphPreset`). However, `GraphPreset` may have subgraphs, and subgraphs
store their variable assignments in separate containers. If you need to update the variable assignments for those subgraph(s), this method
provides a convenient way of getting their assignments (instead of iterating through `GraphVariableAssignments`).
```

<a id="sym-510616"></a>

## UMovieGraphQuickRenderModeSettings::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 191 · prototype

```
UE_API void UMovieGraphQuickRenderModeSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0509.md#sym-508772)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-510617"></a>

## UMovieGraphQuickRenderModeSettings::PostTransacted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphQuickRenderSettings.h, строка 192 · prototype

```
UE_API void UMovieGraphQuickRenderModeSettings::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0509.md#sym-508773)

<a id="sym-510618"></a>

## FMovieGraphRenderCameraSource::~FMovieGraphRenderCameraSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 22 · prototype

```
FMovieGraphRenderCameraSource::~FMovieGraphRenderCameraSource()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510619"></a>

## FMovieGraphRenderCameraSource::AddReferencedObjects

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 31 · function

```
UE_API void FMovieGraphRenderCameraSource::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-510620"></a>

## FMovieGraphRenderCameraSource::OnBeginFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 39 · function

```
UE_API void FMovieGraphRenderCameraSource::OnBeginFrame(const UMovieGraphPipeline * InMoviePipeline,const FMovieGraphTimeStepData * InTimeData)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-510621"></a>

## FMovieGraphRenderCameraSource::GetNumCameras

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 42 · function

```
UE_API int32 FMovieGraphRenderCameraSource::GetNumCameras() const
```

AST · строки 42–42

```
42 Возвращает 0
```

<a id="sym-510622"></a>

## FMovieGraphRenderCameraSource::GetCameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 52 · function

```
UE_API bool FMovieGraphRenderCameraSource::GetCameraName(const int32 InCameraIndex,FString & OutCameraName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-510623"></a>

## FMovieGraphRenderCameraSource::GetCameraViewActor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 62 · function

```
UE_API bool FMovieGraphRenderCameraSource::GetCameraViewActor(const int32 InCameraIndex,AActor * & OutCameraActor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-510624"></a>

## FMovieGraphRenderCameraSource::GetCameraOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 71 · function

```
UE_API bool FMovieGraphRenderCameraSource::GetCameraOverscan(const int32 InCameraIndex,float & OutCameraOverscan) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-510625"></a>

## FMovieGraphRenderCameraSource::GetCameraViewInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 80 · function

```
UE_API bool FMovieGraphRenderCameraSource::GetCameraViewInfo(const int32 InCameraIndex,FMinimalViewInfo & OutViewInfo) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-510626"></a>

## FMovieGraphRenderCameraSource::SetupCameraViewProjectionData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 88 · function

```
UE_API void FMovieGraphRenderCameraSource::SetupCameraViewProjectionData(const int32 InCameraIndex,FSceneViewProjectionData & InOutProjectionData) const
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-510627"></a>

## FMovieGraphRenderCameraSource::GetCameraOverscannedResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderCameraSource.h, строка 99 · function

```
UE_API bool FMovieGraphRenderCameraSource::GetCameraOverscannedResolution(const int32 InCameraIndex,FIntPoint & InOutOverscannedResolution,FIntRect & InOutOverscanCropRectangle,float & InOutOverscanFraction) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–103

```
103 Возвращает false
```

<a id="sym-510628"></a>

## FMovieGraphRenderDataIdentifier::FMovieGraphRenderDataIdentifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderDataIdentifier.h, строка 17 · function

```
FMovieGraphRenderDataIdentifier::FMovieGraphRenderDataIdentifier()
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-510629"></a>

## FMovieGraphRenderDataIdentifier::FMovieGraphRenderDataIdentifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderDataIdentifier.h, строка 20 · function

```
FMovieGraphRenderDataIdentifier::FMovieGraphRenderDataIdentifier(const FName & InRootBranchName,const FString & InLayerName,const FString & InRendererName,const FString & InSubRenderResourceName,const FString & InCameraName)
```

AST · строки 20–28

```
22 Инициализирует — : RootBranchName(InRootBranchName) , LayerName(InLayerName) , RendererName(InRendererName) , SubResourceName(InSubRenderResourceName) , CameraName(InCameraName)
27 Пустое тело функции.
```

<a id="sym-510630"></a>

## FMovieGraphRenderDataIdentifier::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderDataIdentifier.h, строка 30 · function

```
bool FMovieGraphRenderDataIdentifier::operator ==(const FMovieGraphRenderDataIdentifier & InRHS) const
```

AST · строки 30–37

```
32 Возвращает RootBranchName == InRHS.RootBranchName && LayerName == InRHS.LayerName && RendererName == InRHS.RendererName && SubResourceName == InRHS.SubResourceName && CameraName == InRHS.CameraName
```

<a id="sym-510631"></a>

## FMovieGraphRenderDataIdentifier::operator !=

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderDataIdentifier.h, строка 39 · function

```
bool FMovieGraphRenderDataIdentifier::operator !=(const FMovieGraphRenderDataIdentifier & InRHS) const
```

AST · строки 39–42

```
41 Возвращает !(*this == InRHS)
```

<a id="sym-510632"></a>

## GetTypeHash

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderDataIdentifier.h, строка 44 · function

```
uint32 GetTypeHash(FMovieGraphRenderDataIdentifier InIdentifier)
```

AST · строки 44–51

```
46 Возвращает HashCombineFast(GetTypeHash(InIdentifier.RootBranchName), HashCombineFast(GetTypeHash(InIdentifier.LayerName), HashCombineFast(GetTypeHash(InIdentifier.RendererName), HashCombineFast(GetTypeHash(InIdentifier.SubResourceName), GetTypeHash(InIdentifier.CameraName)))))
```

<a id="sym-510633"></a>

## LexToString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderDataIdentifier.h, строка 53 · function

```
FString LexToString(const FMovieGraphRenderDataIdentifier InIdentifier)
```

AST · строки 53–56

```
55 Возвращает FString::Printf(TEXT("LayerName: %s RootBranch: %s Renderer:%s SubResource: %s Camera: %s"), *InIdentifier.LayerName, *InIdentifier.RootBranchName.ToString(), *InIdentifier.RendererName, *InIdentifier.SubResourceName, *InIdentifier.CameraName)
```

<a id="sym-510634"></a>

## FMovieGraphRenderDataIdentifier::IsBranchAndCameraEqual

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderDataIdentifier.h, строка 58 · function

```
bool FMovieGraphRenderDataIdentifier::IsBranchAndCameraEqual(const FMovieGraphRenderDataIdentifier & InIdentifier) const
```

AST · строки 58–62

```
60 Возвращает CameraName == InIdentifier.CameraName && RootBranchName == InIdentifier.RootBranchName
```

<a id="sym-510635"></a>

## UMovieGraphConditionGroupQueryBase::UMovieGraphConditionGroupQueryBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 55 · prototype

```
UMovieGraphConditionGroupQueryBase::UMovieGraphConditionGroupQueryBase()
```

[Разбор связанной реализации](symbols-0509.md#sym-508798)

<a id="sym-510636"></a>

## UMovieGraphConditionGroupQueryBase::DECLARE_DELEGATE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 58 · prototype

```
UMovieGraphConditionGroupQueryBase::DECLARE_DELEGATE(FMovieGraphConditionGroupQueryContentsChanged)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FMovieGraphConditionGroupQueryContentsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-510637"></a>

## UMovieGraphConditionGroupQueryBase::GetOperationType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 69 · prototype

```
EMovieGraphConditionGroupQueryOpType UMovieGraphConditionGroupQueryBase::GetOperationType() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508800)

Комментарий исходника

```
Gets the condition group query operation type.
```

<a id="sym-510638"></a>

## UMovieGraphConditionGroupQueryBase::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 77 · prototype

```
void UMovieGraphConditionGroupQueryBase::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508801)

Комментарий исходника

```
Determines which of the provided actors (in the given world) match the query. Matches are added to OutMatchingActors.
Note that this method will not be called if ShouldEvaluateComponents() returns true; EvaluateActorsAndComponents() will
be called instead.
```

<a id="sym-510639"></a>

## UMovieGraphConditionGroupQueryBase::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 84 · prototype

```
void UMovieGraphConditionGroupQueryBase::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508802)

Комментарий исходника

```
Similar to Evaluate(), but returns both actors and components if the query can match both.
Note that this method will only be called if ShouldEvaluateComponents() returns true.
```

<a id="sym-510640"></a>

## UMovieGraphConditionGroupQueryBase::ShouldHidePropertyNames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 93 · prototype

```
bool UMovieGraphConditionGroupQueryBase::ShouldHidePropertyNames() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508803)

Комментарий исходника

```
Determines if the public properties on the query class will have their names hidden in the details panel. Returns
false by default. Most query subclasses will only have one property and do not need to clutter the UI with the
property name (eg, the "Actor Name" query only shows one text box with entries for the actor names, no need to
show the property name).
```

<a id="sym-510641"></a>

## UMovieGraphConditionGroupQueryBase::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 100 · prototype

```
bool UMovieGraphConditionGroupQueryBase::ShouldEvaluateComponents() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508804)

Комментарий исходника

```
Determines if this query should additionally match components, rather than just matching actors. Off by default. If this returns true, then
EvaluateActorsAndComponents() will be called during evaluation instead of Evaluate().
```

<a id="sym-510642"></a>

## UMovieGraphConditionGroupQueryBase::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 103 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQueryBase::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508805)

Комментарий исходника

```
Gets the icon that represents this query class in the UI.
```

<a id="sym-510643"></a>

## UMovieGraphConditionGroupQueryBase::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 106 · prototype

```
const FText & UMovieGraphConditionGroupQueryBase::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508806)

Комментарий исходника

```
Gets the display name for this query class as shown in the UI.
```

<a id="sym-510644"></a>

## UMovieGraphConditionGroupQueryBase::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 113 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQueryBase::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508807)

Комментарий исходника

```
Gets the widgets that should be displayed for this query. If no custom widgets are specified (returning an empty array), the default
name/value widgets will be shown for all query properties tagged with EditAnywhere.
```

<a id="sym-510645"></a>

## UMovieGraphConditionGroupQueryBase::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 120 · prototype

```
bool UMovieGraphConditionGroupQueryBase::HasAddMenu() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508808)

Комментарий исходника

```
Returns true if this query should expose an Add menu, or false if no Add menu is visible.

@see GetAddMenuContents()
```

<a id="sym-510646"></a>

## UMovieGraphConditionGroupQueryBase::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 129 · prototype

```
TSharedRef<SWidget> UMovieGraphConditionGroupQueryBase::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508809)

Комментарий исходника

```
Gets the contents of the "Add" menu in the UI, if any. When the Add menu updates properties within the query, OnAddFinished should be called
in order to give the UI a chance to update itself. Note that HasAddMenu() must return true in order for the contents returned from this method
to be displayed in the UI.

@see HasAddMenu()
```

<a id="sym-510647"></a>

## UMovieGraphConditionGroupQueryBase::IsEditorOnlyQuery

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 134 · prototype

```
bool UMovieGraphConditionGroupQueryBase::IsEditorOnlyQuery() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508810)

Комментарий исходника

```
Determines if this query is only respected when run within the editor. Used for providing a UI hint.
```

<a id="sym-510648"></a>

## UMovieGraphConditionGroupQueryBase::SetEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 138 · prototype

```
void UMovieGraphConditionGroupQueryBase::SetEnabled(const bool bEnabled)
```

[Разбор связанной реализации](symbols-0509.md#sym-508811)

Комментарий исходника

```
Sets whether this query is enabled.
```

<a id="sym-510649"></a>

## UMovieGraphConditionGroupQueryBase::IsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 142 · prototype

```
bool UMovieGraphConditionGroupQueryBase::IsEnabled() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508812)

Комментарий исходника

```
Determines if this query is enabled.
```

<a id="sym-510650"></a>

## UMovieGraphConditionGroupQueryBase::IsFirstConditionGroupQuery

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 146 · prototype

```
bool UMovieGraphConditionGroupQueryBase::IsFirstConditionGroupQuery() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508813)

Комментарий исходника

```
Determines if this is the first condition group query under the parent condition group.
```

<a id="sym-510651"></a>

## UMovieGraphConditionGroupQueryBase::GetActorForCurrentWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 154 · prototype

```
AActor * UMovieGraphConditionGroupQueryBase::GetActorForCurrentWorld(AActor * InActorToConvert)
```

[Разбор связанной реализации](symbols-0509.md#sym-508815)

Комментарий исходника

```
Utility that returns the given actor in the current world. If currently in PIE, converts editor actors to PIE actors, and vice-versa. If no
conversion is needed, returns the provided actor as-is.
```

<a id="sym-510652"></a>

## UMovieGraphConditionGroupQueryBase::GetActorForCurrentWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 159 · prototype

```
AActor * UMovieGraphConditionGroupQueryBase::GetActorForCurrentWorld(AActor * InActorToConvert,const UWorld * InTargetWorld)
```

[Разбор связанной реализации](symbols-0509.md#sym-508816)

Комментарий исходника

```
Utility that returns the given actor in the specified target world. This avoids relying on editor globals, which may be unavailable in remote renders.
```

<a id="sym-510653"></a>

## FMovieGraphActorQueryEntry::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 177 · prototype

```
bool FMovieGraphActorQueryEntry::operator ==(const FMovieGraphActorQueryEntry & InOther) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508817)

<a id="sym-510654"></a>

## UMovieGraphConditionGroupQuery_Actor::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 198 · prototype

```
void UMovieGraphConditionGroupQuery_Actor::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508818)

<a id="sym-510655"></a>

## UMovieGraphConditionGroupQuery_Actor::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 199 · prototype

```
void UMovieGraphConditionGroupQuery_Actor::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508819)

<a id="sym-510656"></a>

## UMovieGraphConditionGroupQuery_Actor::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 200 · prototype

```
bool UMovieGraphConditionGroupQuery_Actor::ShouldEvaluateComponents() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508821)

<a id="sym-510657"></a>

## UMovieGraphConditionGroupQuery_Actor::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 201 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_Actor::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508822)

<a id="sym-510658"></a>

## UMovieGraphConditionGroupQuery_Actor::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 202 · prototype

```
const FText & UMovieGraphConditionGroupQuery_Actor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508823)

<a id="sym-510659"></a>

## UMovieGraphConditionGroupQuery_Actor::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 205 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_Actor::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508824)

<a id="sym-510660"></a>

## UMovieGraphConditionGroupQuery_Actor::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 206 · prototype

```
bool UMovieGraphConditionGroupQuery_Actor::HasAddMenu() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508834)

<a id="sym-510661"></a>

## UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 207 · prototype

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_Actor::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508835)

<a id="sym-510662"></a>

## UMovieGraphConditionGroupQuery_Actor::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 210 · prototype

```
void UMovieGraphConditionGroupQuery_Actor::PostLoad()
```

[Разбор связанной реализации](symbols-0509.md#sym-508842)

<a id="sym-510663"></a>

## UMovieGraphConditionGroupQuery_Actor::AddActors

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 215 · prototype

```
void UMovieGraphConditionGroupQuery_Actor::AddActors(const TArray<AActor * > & InActors,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished,const bool bCloseAddMenu=true)
```

[Разбор связанной реализации](symbols-0509.md#sym-508843)

Комментарий исходника

```
Adds the provided actors to the query, updating the UI as needed. Calls InOnAddFinished when done. Can optionally close the Add menu.
```

<a id="sym-510664"></a>

## UMovieGraphConditionGroupQuery_Actor::RemoveEntries

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 218 · prototype

```
void UMovieGraphConditionGroupQuery_Actor::RemoveEntries(const TArray<FMovieGraphActorQueryEntry> & InEntries)
```

[Разбор связанной реализации](symbols-0509.md#sym-508845)

Комментарий исходника

```
Removes the provided entries from the query, updating the UI as needed.
```

<a id="sym-510665"></a>

## UMovieGraphConditionGroupQuery_Actor::GetListContextMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 221 · prototype

```
void UMovieGraphConditionGroupQuery_Actor::GetListContextMenu(FMenuBuilder & InMenuBuilder,TArray<TSharedPtr<FMovieGraphActorQueryEntry>> SelectedEntries)
```

[Разбор связанной реализации](symbols-0509.md#sym-508847)

Комментарий исходника

```
Gets the context menu for an entry in the list widget.
```

<a id="sym-510666"></a>

## UMovieGraphConditionGroupQuery_Actor::RefreshListDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 224 · prototype

```
void UMovieGraphConditionGroupQuery_Actor::RefreshListDataSource()
```

[Разбор связанной реализации](symbols-0509.md#sym-508855)

Комментарий исходника

```
Refreshes the list's data source to reflect the data model.
```

<a id="sym-510667"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::FActorSelectionColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 243 · function

```
UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::FActorSelectionColumn(const TWeakObjectPtr<UMovieGraphConditionGroupQuery_Actor> InWeakActorQuery)
```

AST · строки 243–245

```
244 Инициализирует — : WeakActorQuery(InWeakActorQuery)
245 Пустое тело функции.
```

<a id="sym-510668"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::GetID

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 247 · prototype

```
FName UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::GetID()
```

[Разбор связанной реализации](symbols-0509.md#sym-508856)

<a id="sym-510669"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::GetColumnID

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 248 · prototype

```
FName UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-0509.md#sym-508857)

<a id="sym-510670"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::ConstructHeaderRowColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 249 · prototype

```
SHeaderRow::FColumn::FArguments UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0509.md#sym-508858)

<a id="sym-510671"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::ConstructRowWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 250 · prototype

```
const TSharedRef<SWidget> UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0509.md#sym-508859)

<a id="sym-510672"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::IsRowChecked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 254 · prototype

```
ECheckBoxState UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::IsRowChecked(const FActorTreeItem * InActorTreeItem) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508860)

Комментарий исходника

```
Determines if the given tree item (corresponding to one actor) is checked.
```

<a id="sym-510673"></a>

## UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::OnCheckStateChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 257 · prototype

```
void UMovieGraphConditionGroupQuery_Actor::FActorSelectionColumn::OnCheckStateChanged(const ECheckBoxState NewState,const FActorTreeItem * InActorTreeItem) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508861)

Комментарий исходника

```
Updates the associated actor query when a row is checked or unchecked.
```

<a id="sym-510674"></a>

## UMovieGraphConditionGroupQuery_Actor::SActorListRow::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 272 · prototype

```
void UMovieGraphConditionGroupQuery_Actor::SActorListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<FMovieGraphActorQueryEntry> InEntry)
```

[Разбор связанной реализации](symbols-0509.md#sym-508862)

<a id="sym-510675"></a>

## UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 274 · prototype

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_Actor::SActorListRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508863)

<a id="sym-510676"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 298 · prototype

```
void UMovieGraphConditionGroupQuery_ActorTagName::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508868)

<a id="sym-510677"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 299 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ActorTagName::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508869)

<a id="sym-510678"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 300 · prototype

```
const FText & UMovieGraphConditionGroupQuery_ActorTagName::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508870)

<a id="sym-510679"></a>

## UMovieGraphConditionGroupQuery_ActorTagName::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 303 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ActorTagName::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508871)

<a id="sym-510680"></a>

## UMovieGraphConditionGroupQuery_ActorName::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 331 · prototype

```
void UMovieGraphConditionGroupQuery_ActorName::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508874)

<a id="sym-510681"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 332 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ActorName::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508875)

<a id="sym-510682"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 333 · prototype

```
const FText & UMovieGraphConditionGroupQuery_ActorName::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508876)

<a id="sym-510683"></a>

## UMovieGraphConditionGroupQuery_ActorName::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 336 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ActorName::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508877)

<a id="sym-510684"></a>

## UMovieGraphConditionGroupQuery_ActorName::IsEditorOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 339 · prototype

```
bool UMovieGraphConditionGroupQuery_ActorName::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508883)

<a id="sym-510685"></a>

## UMovieGraphConditionGroupQuery_ActorType::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 366 · prototype

```
void UMovieGraphConditionGroupQuery_ActorType::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508884)

<a id="sym-510686"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 367 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ActorType::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508885)

<a id="sym-510687"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 368 · prototype

```
const FText & UMovieGraphConditionGroupQuery_ActorType::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508886)

<a id="sym-510688"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 371 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ActorType::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508887)

<a id="sym-510689"></a>

## UMovieGraphConditionGroupQuery_ActorType::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 372 · prototype

```
bool UMovieGraphConditionGroupQuery_ActorType::HasAddMenu() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508893)

<a id="sym-510690"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 373 · prototype

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_ActorType::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508894)

<a id="sym-510691"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 383 · prototype

```
const FSlateBrush * UMovieGraphConditionGroupQuery_ActorType::GetRowIcon(TObjectPtr<UClass> InActorType)
```

[Разбор связанной реализации](symbols-0509.md#sym-508896)

<a id="sym-510692"></a>

## UMovieGraphConditionGroupQuery_ActorType::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 384 · prototype

```
FText UMovieGraphConditionGroupQuery_ActorType::GetRowText(TObjectPtr<UClass> InActorType)
```

[Разбор связанной реализации](symbols-0509.md#sym-508897)

<a id="sym-510693"></a>

## UMovieGraphConditionGroupQuery_ActorType::AddActorTypes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 387 · prototype

```
void UMovieGraphConditionGroupQuery_ActorType::AddActorTypes(const TArray<UClass * > & InActorTypes,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508898)

Комментарий исходника

```
Adds the provided actor types to the query, updating the UI as needed. Calls InOnAddFinished when done.
```

<a id="sym-510694"></a>

## UMovieGraphConditionGroupQuery_LightActorType::UMovieGraphConditionGroupQuery_LightActorType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 404 · prototype

```
UMovieGraphConditionGroupQuery_LightActorType::UMovieGraphConditionGroupQuery_LightActorType()
```

[Разбор связанной реализации](symbols-0509.md#sym-508899)

<a id="sym-510695"></a>

## UMovieGraphConditionGroupQuery_LightActorType::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 406 · prototype

```
void UMovieGraphConditionGroupQuery_LightActorType::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508900)

<a id="sym-510696"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 407 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_LightActorType::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508901)

<a id="sym-510697"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 408 · prototype

```
const FText & UMovieGraphConditionGroupQuery_LightActorType::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508902)

<a id="sym-510698"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 411 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_LightActorType::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508903)

<a id="sym-510699"></a>

## UMovieGraphConditionGroupQuery_LightActorType::SetEnableStateForLightType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 419 · prototype

```
void UMovieGraphConditionGroupQuery_LightActorType::SetEnableStateForLightType(UClass * InLightActorType,const bool bNewEnableState)
```

[Разбор связанной реализации](symbols-0509.md#sym-508906)

Комментарий исходника

```
Sets the enable state for the given light actor type. All enabled light types will be matched by the query. If the given actor type isn't
one of the supported light types, this does nothing.
```

<a id="sym-510700"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetEnableStateForLightType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 423 · prototype

```
bool UMovieGraphConditionGroupQuery_LightActorType::GetEnableStateForLightType(UClass * InLightActorType)
```

[Разбор связанной реализации](symbols-0509.md#sym-508907)

Комментарий исходника

```
Gets the enable state for the given light actor type. If the provided type isn't a supported light type, returns false.
```

<a id="sym-510701"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetSupportedLightActorTypes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 432 · prototype

```
TArray<UClass * > * UMovieGraphConditionGroupQuery_LightActorType::GetSupportedLightActorTypes()
```

[Разбор связанной реализации](symbols-0509.md#sym-508908)

Комментарий исходника

```
Gets the supported light actor types.
```

<a id="sym-510702"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 435 · prototype

```
const FSlateBrush * UMovieGraphConditionGroupQuery_LightActorType::GetRowIcon(UClass * InLightActorType)
```

[Разбор связанной реализации](symbols-0509.md#sym-508909)

<a id="sym-510703"></a>

## UMovieGraphConditionGroupQuery_LightActorType::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 436 · prototype

```
FText UMovieGraphConditionGroupQuery_LightActorType::GetRowText(UClass * InLightActorType)
```

[Разбор связанной реализации](symbols-0509.md#sym-508910)

<a id="sym-510704"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::UMovieGraphConditionGroupQuery_ComponentTagName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 450 · prototype

```
UMovieGraphConditionGroupQuery_ComponentTagName::UMovieGraphConditionGroupQuery_ComponentTagName()
```

[Разбор связанной реализации](symbols-0509.md#sym-508911)

<a id="sym-510705"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 452 · prototype

```
void UMovieGraphConditionGroupQuery_ComponentTagName::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508912)

<a id="sym-510706"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 453 · prototype

```
void UMovieGraphConditionGroupQuery_ComponentTagName::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508913)

<a id="sym-510707"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 454 · prototype

```
bool UMovieGraphConditionGroupQuery_ComponentTagName::ShouldEvaluateComponents() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508914)

<a id="sym-510708"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 455 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ComponentTagName::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508915)

<a id="sym-510709"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 456 · prototype

```
const FText & UMovieGraphConditionGroupQuery_ComponentTagName::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508916)

<a id="sym-510710"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 459 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ComponentTagName::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508917)

<a id="sym-510711"></a>

## UMovieGraphConditionGroupQuery_ComponentTagName::Serialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 463 · prototype

```
void UMovieGraphConditionGroupQuery_ComponentTagName::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0509.md#sym-508922)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-510712"></a>

## UMovieGraphConditionGroupQuery_ComponentType::UMovieGraphConditionGroupQuery_ComponentType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 495 · prototype

```
UMovieGraphConditionGroupQuery_ComponentType::UMovieGraphConditionGroupQuery_ComponentType()
```

[Разбор связанной реализации](symbols-0509.md#sym-508923)

<a id="sym-510713"></a>

## UMovieGraphConditionGroupQuery_ComponentType::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 497 · prototype

```
void UMovieGraphConditionGroupQuery_ComponentType::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508924)

<a id="sym-510714"></a>

## UMovieGraphConditionGroupQuery_ComponentType::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 498 · prototype

```
void UMovieGraphConditionGroupQuery_ComponentType::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508925)

<a id="sym-510715"></a>

## UMovieGraphConditionGroupQuery_ComponentType::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 499 · prototype

```
bool UMovieGraphConditionGroupQuery_ComponentType::ShouldEvaluateComponents() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508926)

<a id="sym-510716"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 500 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ComponentType::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508927)

<a id="sym-510717"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 501 · prototype

```
const FText & UMovieGraphConditionGroupQuery_ComponentType::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508928)

<a id="sym-510718"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 504 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ComponentType::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508929)

<a id="sym-510719"></a>

## UMovieGraphConditionGroupQuery_ComponentType::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 505 · prototype

```
bool UMovieGraphConditionGroupQuery_ComponentType::HasAddMenu() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508935)

<a id="sym-510720"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 506 · prototype

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_ComponentType::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508936)

<a id="sym-510721"></a>

## UMovieGraphConditionGroupQuery_ComponentType::Serialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 510 · prototype

```
void UMovieGraphConditionGroupQuery_ComponentType::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0509.md#sym-508940)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-510722"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 515 · prototype

```
const FSlateBrush * UMovieGraphConditionGroupQuery_ComponentType::GetRowIcon(TObjectPtr<UClass> InComponentType)
```

[Разбор связанной реализации](symbols-0509.md#sym-508938)

<a id="sym-510723"></a>

## UMovieGraphConditionGroupQuery_ComponentType::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 516 · prototype

```
FText UMovieGraphConditionGroupQuery_ComponentType::GetRowText(TObjectPtr<UClass> InComponentType)
```

[Разбор связанной реализации](symbols-0509.md#sym-508939)

<a id="sym-510724"></a>

## UMovieGraphConditionGroupQuery_ComponentName::UMovieGraphConditionGroupQuery_ComponentName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 542 · prototype

```
UMovieGraphConditionGroupQuery_ComponentName::UMovieGraphConditionGroupQuery_ComponentName()
```

[Разбор связанной реализации](symbols-0509.md#sym-508941)

<a id="sym-510725"></a>

## UMovieGraphConditionGroupQuery_ComponentName::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 544 · prototype

```
void UMovieGraphConditionGroupQuery_ComponentName::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508942)

<a id="sym-510726"></a>

## UMovieGraphConditionGroupQuery_ComponentName::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 545 · prototype

```
void UMovieGraphConditionGroupQuery_ComponentName::EvaluateActorsAndComponents(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors,TSet<UActorComponent * > & OutMatchingComponents) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508943)

<a id="sym-510727"></a>

## UMovieGraphConditionGroupQuery_ComponentName::ShouldEvaluateComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 546 · prototype

```
bool UMovieGraphConditionGroupQuery_ComponentName::ShouldEvaluateComponents() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508944)

<a id="sym-510728"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 547 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ComponentName::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508945)

<a id="sym-510729"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 548 · prototype

```
const FText & UMovieGraphConditionGroupQuery_ComponentName::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508946)

<a id="sym-510730"></a>

## UMovieGraphConditionGroupQuery_ComponentName::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 551 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ComponentName::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508947)

<a id="sym-510731"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 571 · prototype

```
void UMovieGraphConditionGroupQuery_EditorFolder::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508952)

<a id="sym-510732"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 572 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_EditorFolder::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508953)

<a id="sym-510733"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 573 · prototype

```
const FText & UMovieGraphConditionGroupQuery_EditorFolder::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508954)

<a id="sym-510734"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::IsEditorOnlyQuery

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 574 · prototype

```
bool UMovieGraphConditionGroupQuery_EditorFolder::IsEditorOnlyQuery() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508955)

<a id="sym-510735"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 577 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_EditorFolder::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508956)

<a id="sym-510736"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 578 · prototype

```
bool UMovieGraphConditionGroupQuery_EditorFolder::HasAddMenu() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508961)

<a id="sym-510737"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 579 · prototype

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_EditorFolder::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508962)

<a id="sym-510738"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 584 · prototype

```
const FSlateBrush * UMovieGraphConditionGroupQuery_EditorFolder::GetRowIcon(FName InFolderPath)
```

[Разбор связанной реализации](symbols-0509.md#sym-508966)

<a id="sym-510739"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 585 · prototype

```
FText UMovieGraphConditionGroupQuery_EditorFolder::GetRowText(FName InFolderPath)
```

[Разбор связанной реализации](symbols-0509.md#sym-508967)

<a id="sym-510740"></a>

## UMovieGraphConditionGroupQuery_EditorFolder::AddFolders

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 588 · prototype

```
void UMovieGraphConditionGroupQuery_EditorFolder::AddFolders(const TArray<FName> & InFolderPaths,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508968)

Комментарий исходника

```
Adds the provided folders to the query, updating the UI as needed. Calls InOnAddFinished when done.
```

<a id="sym-510741"></a>

## UMovieGraphConditionGroupQuery_Sublevel::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 610 · prototype

```
void UMovieGraphConditionGroupQuery_Sublevel::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508969)

<a id="sym-510742"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 611 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_Sublevel::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508970)

<a id="sym-510743"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 612 · prototype

```
const FText & UMovieGraphConditionGroupQuery_Sublevel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508971)

<a id="sym-510744"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 615 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_Sublevel::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508972)

<a id="sym-510745"></a>

## UMovieGraphConditionGroupQuery_Sublevel::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 616 · prototype

```
bool UMovieGraphConditionGroupQuery_Sublevel::HasAddMenu() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508978)

<a id="sym-510746"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 617 · prototype

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_Sublevel::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508979)

<a id="sym-510747"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 622 · prototype

```
const FSlateBrush * UMovieGraphConditionGroupQuery_Sublevel::GetRowIcon(TSharedPtr<TSoftObjectPtr<UWorld>> InSublevel)
```

[Разбор связанной реализации](symbols-0509.md#sym-508984)

<a id="sym-510748"></a>

## UMovieGraphConditionGroupQuery_Sublevel::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 623 · prototype

```
FText UMovieGraphConditionGroupQuery_Sublevel::GetRowText(TSharedPtr<TSoftObjectPtr<UWorld>> InSublevel)
```

[Разбор связанной реализации](symbols-0509.md#sym-508985)

<a id="sym-510749"></a>

## UMovieGraphConditionGroupQuery_Sublevel::IsSublevelInActivePersistentLevel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 624 · prototype

```
bool UMovieGraphConditionGroupQuery_Sublevel::IsSublevelInActivePersistentLevel(FName InSublevelPackageName)
```

[Разбор связанной реализации](symbols-0509.md#sym-508986)

<a id="sym-510750"></a>

## UMovieGraphConditionGroupQuery_Sublevel::AddLevels

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 627 · prototype

```
void UMovieGraphConditionGroupQuery_Sublevel::AddLevels(const TArray<UWorld * > & InLevels,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508987)

Комментарий исходника

```
Adds the provided levels to the query, updating the UI as needed. Calls InOnAddFinished when done.
```

<a id="sym-510751"></a>

## UMovieGraphConditionGroupQuery_Sublevel::RefreshListDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 630 · prototype

```
void UMovieGraphConditionGroupQuery_Sublevel::RefreshListDataSource()
```

[Разбор связанной реализации](symbols-0509.md#sym-508988)

Комментарий исходника

```
Refreshes the list's data source to reflect the data model.
```

<a id="sym-510752"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 665 · prototype

```
void UMovieGraphConditionGroupQuery_ActorLayer::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0509.md#sym-508989)

<a id="sym-510753"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 666 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_ActorLayer::GetIcon() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508990)

<a id="sym-510754"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 667 · prototype

```
const FText & UMovieGraphConditionGroupQuery_ActorLayer::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508991)

<a id="sym-510755"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::IsEditorOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 668 · prototype

```
bool UMovieGraphConditionGroupQuery_ActorLayer::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508992)

<a id="sym-510756"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 671 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_ActorLayer::GetWidgets()
```

[Разбор связанной реализации](symbols-0509.md#sym-508993)

<a id="sym-510757"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 672 · prototype

```
bool UMovieGraphConditionGroupQuery_ActorLayer::HasAddMenu() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508997)

<a id="sym-510758"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 673 · prototype

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_ActorLayer::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

[Разбор связанной реализации](symbols-0509.md#sym-508998)

<a id="sym-510759"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 678 · prototype

```
const FSlateBrush * UMovieGraphConditionGroupQuery_ActorLayer::GetRowIcon(FName InLayerName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509003)

<a id="sym-510760"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 679 · prototype

```
FText UMovieGraphConditionGroupQuery_ActorLayer::GetRowText(FName InLayerName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509004)

<a id="sym-510761"></a>

## UMovieGraphConditionGroupQuery_ActorLayer::AddActorLayers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 682 · prototype

```
void UMovieGraphConditionGroupQuery_ActorLayer::AddActorLayers(const TArray<FName> & InActorLayers,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished)
```

[Разбор связанной реализации](symbols-0510.md#sym-509005)

Комментарий исходника

```
Adds the provided actor layers to the query, updating the UI as needed. Calls InOnAddFinished when done.
```

<a id="sym-510762"></a>

## UMovieGraphConditionGroupQuery_DataLayer::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 704 · prototype

```
void UMovieGraphConditionGroupQuery_DataLayer::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509006)

<a id="sym-510763"></a>

## UMovieGraphConditionGroupQuery_DataLayer::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 705 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_DataLayer::GetIcon() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509007)

<a id="sym-510764"></a>

## UMovieGraphConditionGroupQuery_DataLayer::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 706 · prototype

```
const FText & UMovieGraphConditionGroupQuery_DataLayer::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509008)

<a id="sym-510765"></a>

## UMovieGraphConditionGroupQuery_DataLayer::GetWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 709 · prototype

```
TArray<TSharedRef<SWidget>> UMovieGraphConditionGroupQuery_DataLayer::GetWidgets()
```

[Разбор связанной реализации](symbols-0510.md#sym-509009)

<a id="sym-510766"></a>

## UMovieGraphConditionGroupQuery_DataLayer::HasAddMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 710 · prototype

```
bool UMovieGraphConditionGroupQuery_DataLayer::HasAddMenu() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509013)

<a id="sym-510767"></a>

## UMovieGraphConditionGroupQuery_DataLayer::GetAddMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 711 · prototype

```
TSharedRef<SWidget> UMovieGraphConditionGroupQuery_DataLayer::GetAddMenuContents(const FMovieGraphConditionGroupQueryContentsChanged & OnAddFinished)
```

[Разбор связанной реализации](symbols-0510.md#sym-509014)

<a id="sym-510768"></a>

## UMovieGraphConditionGroupQuery_DataLayer::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 716 · prototype

```
const FSlateBrush * UMovieGraphConditionGroupQuery_DataLayer::GetRowIcon(TSharedPtr<TSoftObjectPtr<UDataLayerAsset>> InDataLayer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509017)

<a id="sym-510769"></a>

## UMovieGraphConditionGroupQuery_DataLayer::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 717 · prototype

```
FText UMovieGraphConditionGroupQuery_DataLayer::GetRowText(TSharedPtr<TSoftObjectPtr<UDataLayerAsset>> InDataLayer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509018)

<a id="sym-510770"></a>

## UMovieGraphConditionGroupQuery_DataLayer::AddDataLayers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 720 · prototype

```
void UMovieGraphConditionGroupQuery_DataLayer::AddDataLayers(const TArray<const UDataLayerAsset * > & InDataLayers,const FMovieGraphConditionGroupQueryContentsChanged & InOnAddFinished)
```

[Разбор связанной реализации](symbols-0510.md#sym-509019)

Комментарий исходника

```
Adds the provided data layers to the query, updating the UI as needed. Calls InOnAddFinished when done.
```

<a id="sym-510771"></a>

## UMovieGraphConditionGroupQuery_DataLayer::RefreshListDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 723 · prototype

```
void UMovieGraphConditionGroupQuery_DataLayer::RefreshListDataSource()
```

[Разбор связанной реализации](symbols-0510.md#sym-509020)

Комментарий исходника

```
Refreshes the list's data source to reflect the data model.
```

<a id="sym-510772"></a>

## UMovieGraphConditionGroupQuery_IsSpawnable::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 749 · prototype

```
void UMovieGraphConditionGroupQuery_IsSpawnable::Evaluate(const TArray<AActor * > & InActorsToQuery,const UWorld * InWorld,TSet<AActor * > & OutMatchingActors) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509021)

<a id="sym-510773"></a>

## UMovieGraphConditionGroupQuery_IsSpawnable::GetIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 750 · prototype

```
const FSlateIcon & UMovieGraphConditionGroupQuery_IsSpawnable::GetIcon() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509022)

<a id="sym-510774"></a>

## UMovieGraphConditionGroupQuery_IsSpawnable::GetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 751 · prototype

```
const FText & UMovieGraphConditionGroupQuery_IsSpawnable::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509023)

<a id="sym-510775"></a>

## FMovieGraphEvaluationResult::FMovieGraphEvaluationResult

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 765 · prototype

```
FMovieGraphEvaluationResult::FMovieGraphEvaluationResult()
```

Явное объявление · строки 765–765

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510776"></a>

## FMovieGraphEvaluationResult::FMovieGraphEvaluationResult

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 766 · prototype

```
FMovieGraphEvaluationResult::FMovieGraphEvaluationResult(TSet<TObjectPtr<AActor>> && InActors,TSet<TObjectPtr<UActorComponent>> && InComponents)
```

[Разбор связанной реализации](symbols-0510.md#sym-509024)

<a id="sym-510777"></a>

## FMovieGraphEvaluationResult::Reset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 769 · prototype

```
void FMovieGraphEvaluationResult::Reset()
```

[Разбор связанной реализации](symbols-0510.md#sym-509025)

Комментарий исходника

```
Empties this evaluation result and resets it to defaults.
```

<a id="sym-510778"></a>

## FMovieGraphEvaluationResult::Append

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 772 · prototype

```
void FMovieGraphEvaluationResult::Append(const FMovieGraphEvaluationResult & InOther)
```

[Разбор связанной реализации](symbols-0510.md#sym-509026)

Комментарий исходника

```
Appends the actors/components in InOther to the actors/components in this evaluation result.
```

<a id="sym-510779"></a>

## FMovieGraphEvaluationResult::Union

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 775 · prototype

```
FMovieGraphEvaluationResult FMovieGraphEvaluationResult::Union(const FMovieGraphEvaluationResult & InOther) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509027)

Комментарий исходника

```
Unions this evaluation result with InOther.
```

<a id="sym-510780"></a>

## FMovieGraphEvaluationResult::Intersect

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 778 · prototype

```
FMovieGraphEvaluationResult FMovieGraphEvaluationResult::Intersect(const FMovieGraphEvaluationResult & InOther) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509028)

Комментарий исходника

```
Intersects this evaluation result with InOther.
```

<a id="sym-510781"></a>

## FMovieGraphEvaluationResult::Difference

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 781 · prototype

```
FMovieGraphEvaluationResult FMovieGraphEvaluationResult::Difference(const FMovieGraphEvaluationResult & InOther) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509030)

Комментарий исходника

```
Differences this evaluation result with InOther.
```

<a id="sym-510782"></a>

## FMovieGraphEvaluationResult::GetAllComponentsOfType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 785 · prototype

```
TArray<T * > FMovieGraphEvaluationResult::GetAllComponentsOfType() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509031)

Комментарий исходника

```
Gets all components of the specified type across MatchingActors and MatchingComponents.
```

<a id="sym-510783"></a>

## UMovieGraphConditionGroup::UMovieGraphConditionGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 803 · prototype

```
UMovieGraphConditionGroup::UMovieGraphConditionGroup()
```

[Разбор связанной реализации](symbols-0510.md#sym-509032)

<a id="sym-510784"></a>

## UMovieGraphConditionGroup::SetOperationType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 810 · prototype

```
void UMovieGraphConditionGroup::SetOperationType(const EMovieGraphConditionGroupOpType OperationType)
```

[Разбор связанной реализации](symbols-0510.md#sym-509033)

Комментарий исходника

```
Sets how the condition group interacts with the collection. This call is ignored for the first condition group
in the collection (the first is always Union).
```

<a id="sym-510785"></a>

## UMovieGraphConditionGroup::GetOperationType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 814 · prototype

```
EMovieGraphConditionGroupOpType UMovieGraphConditionGroup::GetOperationType() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509034)

Комментарий исходника

```
Gets the condition group operation type.
```

<a id="sym-510786"></a>

## UMovieGraphConditionGroup::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 819 · prototype

```
TSet<AActor * > UMovieGraphConditionGroup::Evaluate(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509035)

Комментарий исходника

```
Determines the actors that match the condition group by running the queries contained in it.
```

<a id="sym-510787"></a>

## UMovieGraphConditionGroup::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 823 · prototype

```
FMovieGraphEvaluationResult UMovieGraphConditionGroup::EvaluateActorsAndComponents(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509036)

Комментарий исходника

```
Determines the actors and components that match the condition group by running the queries contained in it.
```

<a id="sym-510788"></a>

## UMovieGraphConditionGroup::AddQuery

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 831 · prototype

```
UMovieGraphConditionGroupQueryBase * UMovieGraphConditionGroup::AddQuery(const TSubclassOf<UMovieGraphConditionGroupQueryBase> & InQueryType,const int32 InsertIndex=-1)
```

[Разбор связанной реализации](symbols-0510.md#sym-509037)

Комментарий исходника

```
Adds a new condition group query to the condition group and returns a ptr to it. The condition group owns the
created query. By default the query is added to the end, but an optional index can be provided if the query
should be placed in a specific location among the existing queries.
```

<a id="sym-510789"></a>

## UMovieGraphConditionGroup::GetQueries

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 835 · prototype

```
const TArray<UMovieGraphConditionGroupQueryBase * > & UMovieGraphConditionGroup::GetQueries() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509038)

Комментарий исходника

```
Gets all queries currently contained in the condition group.
```

<a id="sym-510790"></a>

## UMovieGraphConditionGroup::RemoveQuery

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 839 · prototype

```
bool UMovieGraphConditionGroup::RemoveQuery(UMovieGraphConditionGroupQueryBase * InQuery)
```

[Разбор связанной реализации](symbols-0510.md#sym-509039)

Комментарий исходника

```
Removes the specified query from the condition group if it exists. Returns true on success, else false.
```

<a id="sym-510791"></a>

## UMovieGraphConditionGroup::DuplicateQuery

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 846 · prototype

```
UMovieGraphConditionGroupQueryBase * UMovieGraphConditionGroup::DuplicateQuery(const int32 QueryIndex)
```

[Разбор связанной реализации](symbols-0510.md#sym-509040)

Комментарий исходника

```
Duplicates the condition group query at the specified index. The duplicate is placed at the end of the query list. Returns the duplicate
query on success, else nullptr.
```

<a id="sym-510792"></a>

## UMovieGraphConditionGroup::IsFirstConditionGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 850 · prototype

```
bool UMovieGraphConditionGroup::IsFirstConditionGroup() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509041)

Комментарий исходника

```
Determines if this is the first condition group under the parent collection.
```

<a id="sym-510793"></a>

## UMovieGraphConditionGroup::MoveQueryToIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 857 · prototype

```
bool UMovieGraphConditionGroup::MoveQueryToIndex(UMovieGraphConditionGroupQueryBase * InQuery,const int32 NewIndex)
```

[Разбор связанной реализации](symbols-0510.md#sym-509042)

Комментарий исходника

```
Move the specified query to a new index within the condition group. Returns false if the query was not found or the index
specified is invalid, else true.
```

<a id="sym-510794"></a>

## UMovieGraphConditionGroup::GetId

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 860 · prototype

```
const FGuid & UMovieGraphConditionGroup::GetId() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509043)

Комментарий исходника

```
Gets a persistent unique identifier for this condition group.
```

<a id="sym-510795"></a>

## UMovieGraphCollection::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 892 · prototype

```
UMovieGraphCollection::DECLARE_MULTICAST_DELEGATE_OneParam(FMovieGraphCollectionNameChanged,UMovieGraphCollection *)
```

Явное объявление · строки 892–892

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovieGraphCollectionNameChanged,UMovieGraphCollection *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510796"></a>

## UMovieGraphCollection::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 898 · prototype

```
void UMovieGraphCollection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509050)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-510797"></a>

## UMovieGraphCollection::SetCollectionName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 904 · prototype

```
void UMovieGraphCollection::SetCollectionName(const FString & InName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509051)

Комментарий исходника

```
Sets the name of the collection as seen in the UI.
```

<a id="sym-510798"></a>

## UMovieGraphCollection::GetCollectionName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 908 · prototype

```
const FString & UMovieGraphCollection::GetCollectionName() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509052)

Комментарий исходника

```
Gets the name of the collection as seen in the UI.
```

<a id="sym-510799"></a>

## UMovieGraphCollection::Evaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 916 · prototype

```
TSet<AActor * > UMovieGraphCollection::Evaluate(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509044)

Комментарий исходника

```
Gets matching actors by having condition groups evaluate themselves, and performing set operations on the
condition group results (eg, union'ing condition group A and B).
```

<a id="sym-510800"></a>

## UMovieGraphCollection::EvaluateActorsAndComponents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 923 · prototype

```
FMovieGraphEvaluationResult UMovieGraphCollection::EvaluateActorsAndComponents(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509045)

Комментарий исходника

```
Gets matching actors and components by having condition groups evaluate themselves, and performing set operations on the
condition group results (eg, union'ing condition group A and B).
```

<a id="sym-510801"></a>

## UMovieGraphCollection::AddConditionGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 930 · prototype

```
UMovieGraphConditionGroup * UMovieGraphCollection::AddConditionGroup()
```

[Разбор связанной реализации](symbols-0510.md#sym-509046)

Комментарий исходника

```
Adds a new condition group to the collection and returns a ptr to it. The collection owns the created
condition group.
```

<a id="sym-510802"></a>

## UMovieGraphCollection::GetConditionGroups

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 934 · prototype

```
const TArray<UMovieGraphConditionGroup * > & UMovieGraphCollection::GetConditionGroups() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509047)

Комментарий исходника

```
Gets all condition groups currently contained in the collection.
```

<a id="sym-510803"></a>

## UMovieGraphCollection::RemoveConditionGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 941 · prototype

```
bool UMovieGraphCollection::RemoveConditionGroup(UMovieGraphConditionGroup * InConditionGroup)
```

[Разбор связанной реализации](symbols-0510.md#sym-509048)

Комментарий исходника

```
Removes the specified condition group from the collection if it exists. Returns true on success, else false.
Removes all child queries that belong to this group at the same time.
```

<a id="sym-510804"></a>

## UMovieGraphCollection::MoveConditionGroupToIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 948 · prototype

```
bool UMovieGraphCollection::MoveConditionGroupToIndex(UMovieGraphConditionGroup * InConditionGroup,const int32 NewIndex)
```

[Разбор связанной реализации](symbols-0510.md#sym-509049)

Комментарий исходника

```
Move the specified condition group to a new index within the collection. Returns false if the condition group was not found or the index
specified is invalid, else true.
```

<a id="sym-510805"></a>

## UMovieGraphModifierBase::ApplyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 977 · prototype

```
void UMovieGraphModifierBase::ApplyModifier(const UWorld * World)
```

Явное объявление · строки 977–977

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-510806"></a>

## UMovieGraphModifierBase::UndoModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 981 · prototype

```
void UMovieGraphModifierBase::UndoModifier()
```

Явное объявление · строки 981–981

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-510807"></a>

## UMovieGraphModifierBase::GetModifierName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 985 · prototype

```
FText UMovieGraphModifierBase::GetModifierName()
```

Явное объявление · строки 985–985

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-510808"></a>

## UMovieGraphCollectionModifier::AddCollection

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 999 · prototype

```
void UMovieGraphCollectionModifier::AddCollection(UMovieGraphCollection * Collection)
```

[Разбор связанной реализации](symbols-0509.md#sym-508794)

Комментарий исходника

```
Adds a collection to the existing set of collections in this modifier.
```

<a id="sym-510809"></a>

## UMovieGraphCollectionModifier::SetCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1003 · prototype

```
void UMovieGraphCollectionModifier::SetCollections(const TArray<UMovieGraphCollection * > InCollections)
```

[Разбор связанной реализации](symbols-0509.md#sym-508795)

Комментарий исходника

```
Overwrites the existing collections with the provided array of collections.
```

<a id="sym-510810"></a>

## UMovieGraphCollectionModifier::GetCollections

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1007 · prototype

```
TArray<UMovieGraphCollection * > UMovieGraphCollectionModifier::GetCollections() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508796)

Комментарий исходника

```
Gets all collections that this modifier is using.
```

<a id="sym-510811"></a>

## UMovieGraphCollectionModifier::GetModifierName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1010 · prototype

```
FText UMovieGraphCollectionModifier::GetModifierName()
```

[Разбор связанной реализации](symbols-0509.md#sym-508797)

Комментарий исходника

```
~ Begin UMovieGraphModifierBase Interface
```

<a id="sym-510812"></a>

## UMovieGraphMaterialModifier::SetMaterial

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1029 · function

```
void UMovieGraphMaterialModifier::SetMaterial(TSoftObjectPtr<UMaterialInterface> InMaterial)
```

Выполняет присваивание Material из InMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1029–1029

```
1029 Записывает в Material значение InMaterial
```

<a id="sym-510813"></a>

## UMovieGraphMaterialModifier::ApplyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1032 · prototype

```
void UMovieGraphMaterialModifier::ApplyModifier(const UWorld * World)
```

[Разбор связанной реализации](symbols-0509.md#sym-508778)

Комментарий исходника

```
~ Begin UMovieGraphModifierBase Interface
```

<a id="sym-510814"></a>

## UMovieGraphMaterialModifier::UndoModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1033 · prototype

```
void UMovieGraphMaterialModifier::UndoModifier()
```

[Разбор связанной реализации](symbols-0509.md#sym-508779)

<a id="sym-510815"></a>

## UMovieGraphMaterialModifier::GetModifierName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1034 · prototype

```
FText UMovieGraphMaterialModifier::GetModifierName()
```

[Разбор связанной реализации](symbols-0509.md#sym-508780)

<a id="sym-510816"></a>

## UMovieGraphRenderPropertyModifier::UMovieGraphRenderPropertyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1061 · prototype

```
UMovieGraphRenderPropertyModifier::UMovieGraphRenderPropertyModifier()
```

[Разбор связанной реализации](symbols-0509.md#sym-508781)

<a id="sym-510817"></a>

## UMovieGraphRenderPropertyModifier::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1064 · prototype

```
void UMovieGraphRenderPropertyModifier::PostLoad()
```

[Разбор связанной реализации](symbols-0509.md#sym-508782)

Комментарий исходника

```
~UObject interface
```

<a id="sym-510818"></a>

## UMovieGraphRenderPropertyModifier::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1066 · prototype

```
void UMovieGraphRenderPropertyModifier::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0509.md#sym-508783)

<a id="sym-510819"></a>

## UMovieGraphRenderPropertyModifier::SetHidden

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1071 · function

```
void UMovieGraphRenderPropertyModifier::SetHidden(const bool bInIsHidden)
```

Выполняет присваивание bIsHidden из bInIsHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1071–1071

```
1071 Записывает в bIsHidden значение bInIsHidden
```

<a id="sym-510820"></a>

## UMovieGraphRenderPropertyModifier::IsHidden

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1074 · function

```
bool UMovieGraphRenderPropertyModifier::IsHidden() const
```

AST · строки 1074–1074

```
1074 Возвращает bIsHidden
```

<a id="sym-510821"></a>

## UMovieGraphRenderPropertyModifier::ApplyModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1077 · prototype

```
void UMovieGraphRenderPropertyModifier::ApplyModifier(const UWorld * World)
```

[Разбор связанной реализации](symbols-0509.md#sym-508784)

Комментарий исходника

```
~ Begin UMovieGraphModifierBase Interface
```

<a id="sym-510822"></a>

## UMovieGraphRenderPropertyModifier::UndoModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1078 · prototype

```
void UMovieGraphRenderPropertyModifier::UndoModifier()
```

[Разбор связанной реализации](symbols-0509.md#sym-508787)

<a id="sym-510823"></a>

## UMovieGraphRenderPropertyModifier::GetModifierName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1079 · prototype

```
FText UMovieGraphRenderPropertyModifier::GetModifierName()
```

[Разбор связанной реализации](symbols-0509.md#sym-508788)

<a id="sym-510824"></a>

## UMovieGraphRenderPropertyModifier::SetActorAndComponentState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1110 · prototype

```
void UMovieGraphRenderPropertyModifier::SetActorAndComponentState(const TArray<FActorState> & InActorState,const TArray<FComponentState> & InComponentState,const bool bUseStateFromNode)
```

[Разбор связанной реализации](symbols-0509.md#sym-508789)

Комментарий исходника

```
Updates actor/component state to the state contained in InActorState/InComponentState. If bUseStateFromNode is true, InActorState and InComponent
state will be ignored; the node's state will be applied to all actors and components that are currently cached. This is typically used to set
the state of actors and components before a render after their state has been cached out.
```

<a id="sym-510825"></a>

## UMovieGraphRenderPropertyModifier::ValidateProjectSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1113 · prototype

```
void UMovieGraphRenderPropertyModifier::ValidateProjectSettings() const
```

[Разбор связанной реализации](symbols-0509.md#sym-508792)

Комментарий исходника

```
Convenience function to ensure that output alpha and primitive alpha holdout settings are enabled if required.
```

<a id="sym-510826"></a>

## UMovieGraphRenderLayer::UMovieGraphRenderLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1193 · prototype

```
UMovieGraphRenderLayer::UMovieGraphRenderLayer()
```

Явное объявление · строки 1193–1193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510827"></a>

## UMovieGraphRenderLayer::GetRenderLayerName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1196 · function

```
FName UMovieGraphRenderLayer::GetRenderLayerName() const
```

AST · строки 1196–1196

```
1196 Возвращает RenderLayerName
```

<a id="sym-510828"></a>

## UMovieGraphRenderLayer::SetRenderLayerName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1199 · function

```
void UMovieGraphRenderLayer::SetRenderLayerName(const FName & NewName)
```

Выполняет присваивание RenderLayerName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1199–1199

```
1199 Записывает в RenderLayerName значение NewName
```

<a id="sym-510829"></a>

## UMovieGraphRenderLayer::GetCollectionByName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1202 · prototype

```
UMovieGraphCollection * UMovieGraphRenderLayer::GetCollectionByName(const FString & Name) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509053)

<a id="sym-510830"></a>

## UMovieGraphRenderLayer::AddModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1206 · prototype

```
void UMovieGraphRenderLayer::AddModifier(UMovieGraphCollectionModifier * Modifier)
```

[Разбор связанной реализации](symbols-0510.md#sym-509054)

<a id="sym-510831"></a>

## UMovieGraphRenderLayer::AddLayerModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1209 · prototype

```
void UMovieGraphRenderLayer::AddLayerModifier(UMovieGraphModifierBase * InModifier)
```

[Разбор связанной реализации](symbols-0510.md#sym-509055)

<a id="sym-510832"></a>

## UMovieGraphRenderLayer::GetModifiers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1213 · prototype

```
TArray<UMovieGraphCollectionModifier * > UMovieGraphRenderLayer::GetModifiers() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509056)

<a id="sym-510833"></a>

## UMovieGraphRenderLayer::GetLayerModifiers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1216 · prototype

```
TArray<UMovieGraphModifierBase * > UMovieGraphRenderLayer::GetLayerModifiers() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509057)

<a id="sym-510834"></a>

## UMovieGraphRenderLayer::RemoveModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1220 · prototype

```
void UMovieGraphRenderLayer::RemoveModifier(UMovieGraphCollectionModifier * Modifier)
```

[Разбор связанной реализации](symbols-0510.md#sym-509058)

<a id="sym-510835"></a>

## UMovieGraphRenderLayer::RemoveLayerModifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1223 · prototype

```
void UMovieGraphRenderLayer::RemoveLayerModifier(UMovieGraphModifierBase * Modifier)
```

[Разбор связанной реализации](symbols-0510.md#sym-509059)

<a id="sym-510836"></a>

## UMovieGraphRenderLayer::Apply

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1226 · prototype

```
void UMovieGraphRenderLayer::Apply(const UWorld * World)
```

[Разбор связанной реализации](symbols-0510.md#sym-509060)

<a id="sym-510837"></a>

## UMovieGraphRenderLayer::Revert

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1229 · prototype

```
void UMovieGraphRenderLayer::Revert()
```

[Разбор связанной реализации](symbols-0510.md#sym-509061)

<a id="sym-510838"></a>

## UMovieGraphRenderLayerSubsystem::UMovieGraphRenderLayerSubsystem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1252 · prototype

```
UMovieGraphRenderLayerSubsystem::UMovieGraphRenderLayerSubsystem()
```

Явное объявление · строки 1252–1252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-510839"></a>

## UMovieGraphRenderLayerSubsystem::GetFromWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1256 · prototype

```
UMovieGraphRenderLayerSubsystem * UMovieGraphRenderLayerSubsystem::GetFromWorld(const UWorld * World)
```

[Разбор связанной реализации](symbols-0510.md#sym-509062)

Комментарий исходника

```
Get this subsystem for a specific world. Handy for use from Python.
```

<a id="sym-510840"></a>

## UMovieGraphRenderLayerSubsystem::ShouldCreateSubsystem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1259 · function

```
bool UMovieGraphRenderLayerSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1259–1259

```
1259 Возвращает true
```

<a id="sym-510841"></a>

## UMovieGraphRenderLayerSubsystem::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1260 · prototype

```
void UMovieGraphRenderLayerSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0510.md#sym-509063)

<a id="sym-510842"></a>

## UMovieGraphRenderLayerSubsystem::Deinitialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1261 · prototype

```
void UMovieGraphRenderLayerSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0510.md#sym-509064)

<a id="sym-510843"></a>

## UMovieGraphRenderLayerSubsystem::Reset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1266 · prototype

```
void UMovieGraphRenderLayerSubsystem::Reset()
```

[Разбор связанной реализации](symbols-0510.md#sym-509065)

Комментарий исходника

```
Clear out all tracked render layers and collections.
```

<a id="sym-510844"></a>

## UMovieGraphRenderLayerSubsystem::AddRenderLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1273 · prototype

```
bool UMovieGraphRenderLayerSubsystem::AddRenderLayer(UMovieGraphRenderLayer * RenderLayer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509066)

Комментарий исходника

```
Adds a render layer to the system, which can later be made active by SetActiveRenderLayer*(). Returns true
if the layer was added successfully, else false.
```

<a id="sym-510845"></a>

## UMovieGraphRenderLayerSubsystem::GetRenderLayers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1277 · function

```
const TArray<UMovieGraphRenderLayer * > & UMovieGraphRenderLayerSubsystem::GetRenderLayers()
```

Границы Ctags · строки 1277–1277

```
1277 Возвращает RenderLayers
```

<a id="sym-510846"></a>

## UMovieGraphRenderLayerSubsystem::RemoveRenderLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1281 · prototype

```
void UMovieGraphRenderLayerSubsystem::RemoveRenderLayer(const FString & RenderLayerName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509068)

Комментарий исходника

```
Removes the render layer with the given name. After removal it can no longer be made active with SetActiveRenderLayerBy*().
```

<a id="sym-510847"></a>

## UMovieGraphRenderLayerSubsystem::GetActiveRenderLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1285 · function

```
UMovieGraphRenderLayer * UMovieGraphRenderLayerSubsystem::GetActiveRenderLayer() const
```

AST · строки 1285–1285

```
1285 Возвращает ActiveRenderLayer
```

<a id="sym-510848"></a>

## UMovieGraphRenderLayerSubsystem::SetActiveRenderLayerByName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1289 · prototype

```
void UMovieGraphRenderLayerSubsystem::SetActiveRenderLayerByName(const FName & RenderLayerName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509071)

Комментарий исходника

```
Applies the layer with the given name. The layer needs to have been registered with AddRenderLayer().
```

<a id="sym-510849"></a>

## UMovieGraphRenderLayerSubsystem::SetActiveRenderLayerByObj

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1293 · prototype

```
void UMovieGraphRenderLayerSubsystem::SetActiveRenderLayerByObj(UMovieGraphRenderLayer * RenderLayer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509070)

Комментарий исходника

```
Applies the given layer. The layer does not need to have been registered with AddRenderLayer().
```

<a id="sym-510850"></a>

## UMovieGraphRenderLayerSubsystem::ClearActiveRenderLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1297 · prototype

```
void UMovieGraphRenderLayerSubsystem::ClearActiveRenderLayer()
```

[Разбор связанной реализации](symbols-0510.md#sym-509073)

Комментарий исходника

```
Clears the currently active render layer and reverts its modifiers.
```

<a id="sym-510851"></a>

## UMovieGraphRenderLayerSubsystem::RevertAndClearActiveRenderLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1301 · prototype

```
void UMovieGraphRenderLayerSubsystem::RevertAndClearActiveRenderLayer()
```

[Разбор связанной реализации](symbols-0510.md#sym-509074)

Комментарий исходника

```
Clears the currently active render layer and reverts its modifiers.
```

<a id="sym-510852"></a>

## UMovieGraphRenderLayerSubsystem::SetAndApplyRenderLayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphRenderLayerSubsystem.h, строка 1304 · prototype

```
void UMovieGraphRenderLayerSubsystem::SetAndApplyRenderLayer(UMovieGraphRenderLayer * RenderLayer)
```

[Разбор связанной реализации](symbols-0510.md#sym-509075)

Комментарий исходника

```
Sets the active render layer and applies its modifiers.
```

<a id="sym-510853"></a>

## UE::MovieGraph::FMovieGraphSequenceTimeController::OnRequestCurrentTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 21 · prototype

```
FFrameTime UE::MovieGraph::FMovieGraphSequenceTimeController::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

[Разбор связанной реализации](symbols-0510.md#sym-509098)

<a id="sym-510854"></a>

## UE::MovieGraph::FMovieGraphSequenceTimeController::SetCachedFrameTiming

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 22 · function

```
void UE::MovieGraph::FMovieGraphSequenceTimeController::SetCachedFrameTiming(const FQualifiedFrameTime & InTimeCache)
```

Выполняет присваивание TimeCache из InTimeCache. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в TimeCache значение InTimeCache
```

<a id="sym-510855"></a>

## UMovieGraphSequenceDataSource::UMovieGraphSequenceDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 42 · prototype

```
UE_API UMovieGraphSequenceDataSource::UMovieGraphSequenceDataSource()
```

[Разбор связанной реализации](symbols-0510.md#sym-509076)

<a id="sym-510856"></a>

## UMovieGraphSequenceDataSource::CacheDataPreJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 43 · prototype

```
UE_API void UMovieGraphSequenceDataSource::CacheDataPreJob(const FMovieGraphInitConfig & InInitConfig)
```

[Разбор связанной реализации](symbols-0510.md#sym-509077)

<a id="sym-510857"></a>

## UMovieGraphSequenceDataSource::RestoreCachedDataPostJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 44 · prototype

```
UE_API void UMovieGraphSequenceDataSource::RestoreCachedDataPostJob()
```

[Разбор связанной реализации](symbols-0510.md#sym-509078)

<a id="sym-510858"></a>

## UMovieGraphSequenceDataSource::UpdateShotList

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 45 · prototype

```
UE_API void UMovieGraphSequenceDataSource::UpdateShotList()
```

[Разбор связанной реализации](symbols-0510.md#sym-509079)

<a id="sym-510859"></a>

## UMovieGraphSequenceDataSource::GetTickResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 46 · prototype

```
UE_API FFrameRate UMovieGraphSequenceDataSource::GetTickResolution() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509083)

<a id="sym-510860"></a>

## UMovieGraphSequenceDataSource::GetDisplayRate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 47 · prototype

```
UE_API FFrameRate UMovieGraphSequenceDataSource::GetDisplayRate() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509084)

<a id="sym-510861"></a>

## UMovieGraphSequenceDataSource::SyncDataSourceTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 48 · prototype

```
UE_API void UMovieGraphSequenceDataSource::SyncDataSourceTime(const FFrameTime & InTime)
```

[Разбор связанной реализации](symbols-0510.md#sym-509090)

<a id="sym-510862"></a>

## UMovieGraphSequenceDataSource::PlayDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 49 · prototype

```
UE_API void UMovieGraphSequenceDataSource::PlayDataSource()
```

[Разбор связанной реализации](symbols-0510.md#sym-509091)

<a id="sym-510863"></a>

## UMovieGraphSequenceDataSource::PauseDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 50 · prototype

```
UE_API void UMovieGraphSequenceDataSource::PauseDataSource()
```

[Разбор связанной реализации](symbols-0510.md#sym-509092)

<a id="sym-510864"></a>

## UMovieGraphSequenceDataSource::StopDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 51 · prototype

```
UE_API void UMovieGraphSequenceDataSource::StopDataSource()
```

[Разбор связанной реализации](symbols-0510.md#sym-509093)

<a id="sym-510865"></a>

## UMovieGraphSequenceDataSource::JumpDataSource

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 52 · prototype

```
UE_API void UMovieGraphSequenceDataSource::JumpDataSource(const FFrameTime & InTimeToJumpTo)
```

[Разбор связанной реализации](symbols-0510.md#sym-509094)

<a id="sym-510866"></a>

## UMovieGraphSequenceDataSource::CacheHierarchyForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 53 · prototype

```
UE_API void UMovieGraphSequenceDataSource::CacheHierarchyForShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509085)

<a id="sym-510867"></a>

## UMovieGraphSequenceDataSource::RestoreHierarchyForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 54 · prototype

```
UE_API void UMovieGraphSequenceDataSource::RestoreHierarchyForShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509086)

<a id="sym-510868"></a>

## UMovieGraphSequenceDataSource::MuteShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 55 · prototype

```
UE_API void UMovieGraphSequenceDataSource::MuteShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509087)

<a id="sym-510869"></a>

## UMovieGraphSequenceDataSource::UnmuteShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 56 · prototype

```
UE_API void UMovieGraphSequenceDataSource::UnmuteShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509088)

<a id="sym-510870"></a>

## UMovieGraphSequenceDataSource::ExpandShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 57 · prototype

```
UE_API void UMovieGraphSequenceDataSource::ExpandShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot,const int32 InLeftDeltaFrames,const int32 InLeftDeltaFramesUserPoV,const int32 InRightDeltaFrames,const bool bInPrepass)
```

[Разбор связанной реализации](symbols-0510.md#sym-509089)

<a id="sym-510871"></a>

## UMovieGraphSequenceDataSource::GetCameraInformation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 59 · prototype

```
UE_API TArray<UE::MovieGraph::FMinimalCameraInfo> UMovieGraphSequenceDataSource::GetCameraInformation(UMoviePipelineExecutorShot * InShot,bool bIncludeSidecar) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509096)

<a id="sym-510872"></a>

## UMovieGraphSequenceDataSource::InitializeShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 60 · prototype

```
UE_API void UMovieGraphSequenceDataSource::InitializeShot(const TObjectPtr<UMoviePipelineExecutorShot> & InShot,const FFrameTime & InEvalTime)
```

[Разбор связанной реализации](symbols-0510.md#sym-509095)

<a id="sym-510873"></a>

## UMovieGraphSequenceDataSource::GetSequencePlayer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 64 · prototype

```
UE_API UMovieSceneSequencePlayer * UMovieGraphSequenceDataSource::GetSequencePlayer() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509097)

Комментарий исходника

```
Returns the sequence player used to evaluate the level sequence during rendering.
```

<a id="sym-510874"></a>

## UMovieGraphSequenceDataSource::OverrideSequencePlaybackRangeFromGlobalOutputSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 67 · prototype

```
UE_API void UMovieGraphSequenceDataSource::OverrideSequencePlaybackRangeFromGlobalOutputSettings(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0510.md#sym-509080)

<a id="sym-510875"></a>

## UMovieGraphSequenceDataSource::CacheLevelSequenceData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 68 · prototype

```
UE_API void UMovieGraphSequenceDataSource::CacheLevelSequenceData(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0510.md#sym-509081)

<a id="sym-510876"></a>

## UMovieGraphSequenceDataSource::OnSequenceEvaluated

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSequenceDataSource.h, строка 69 · prototype

```
UE_API void UMovieGraphSequenceDataSource::OnSequenceEvaluated(const UMovieSceneSequencePlayer & Player,FFrameTime CurrentTime,FFrameTime PreviousTime)
```

[Разбор связанной реализации](symbols-0510.md#sym-509082)

<a id="sym-510877"></a>

## SMovieGraphSimpleList::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 34 · prototype

```
SMovieGraphSimpleList::DECLARE_DELEGATE_RetVal_OneParam(const FSlateBrush *,FGetRowIcon,ListType)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (const FSlateBrush *,FGetRowIcon,ListType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-510878"></a>

## SMovieGraphSimpleList::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 35 · prototype

```
SMovieGraphSimpleList::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetRowText,ListType)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetRowText,ListType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-510879"></a>

## SMovieGraphSimpleList::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 36 · prototype

```
SMovieGraphSimpleList::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<ITableRow>,FGetCustomRow,const TSharedRef<STableViewBase> &,ListType)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<ITableRow>,FGetCustomRow,const TSharedRef<STableViewBase> &,ListType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-510880"></a>

## SMovieGraphSimpleList::DECLARE_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 37 · prototype

```
SMovieGraphSimpleList::DECLARE_DELEGATE_OneParam(FOnDelete,TArray<ListType>)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDelete,TArray<ListType>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510881"></a>

## SMovieGraphSimpleList::DECLARE_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 38 · prototype

```
SMovieGraphSimpleList::DECLARE_DELEGATE_TwoParams(FOnGetContextMenuContent,FMenuBuilder &,TArray<ListType>)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetContextMenuContent,FMenuBuilder &,TArray<ListType>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-510882"></a>

## SMovieGraphSimpleList::DECLARE_DELEGATE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 39 · prototype

```
SMovieGraphSimpleList::DECLARE_DELEGATE(FOnRefreshDataSourceRequested)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRefreshDataSourceRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-510883"></a>

## SMovieGraphSimpleList::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 40 · prototype

```
SMovieGraphSimpleList::DECLARE_DELEGATE_RetVal_OneParam(bool,FGetRowEnableState,ListType)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetRowEnableState,ListType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-510884"></a>

## SMovieGraphSimpleList::DECLARE_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 41 · prototype

```
SMovieGraphSimpleList::DECLARE_DELEGATE_TwoParams(FSetRowEnableState,ListType,bool)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetRowEnableState,ListType,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-510885"></a>

## SMovieGraphSimpleList::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 43 · function

```
SMovieGraphSimpleList::SLATE_BEGIN_ARGS(SMovieGraphSimpleList<ListType>)
```

AST · строки 43–46

```
44 Инициализирует — : _SelectionMode(ESelectionMode::Multi) , _ShowEnableDisable(false)
46 Пустое тело функции.
```

<a id="sym-510886"></a>

## SMovieGraphSimpleList::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 49 · prototype

```
SMovieGraphSimpleList::SLATE_ATTRIBUTE(TArray<ListType> *,DataSource)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The source of data that the list will display.
```

<a id="sym-510887"></a>

## SMovieGraphSimpleList::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 71 · prototype

```
SMovieGraphSimpleList::SLATE_ATTRIBUTE(ESelectionMode::Type,SelectionMode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The selection mode the list should be put into. Defaults to Multi.
```

<a id="sym-510888"></a>

## SMovieGraphSimpleList::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 77 · prototype

```
SMovieGraphSimpleList::SLATE_EVENT(FGetRowText,OnGetRowText)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Gets the text for a row in the list. Use OnGetCustomRow if a custom HeaderRow is in use.
```

<a id="sym-510889"></a>

## SMovieGraphSimpleList::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 80 · prototype

```
SMovieGraphSimpleList::SLATE_EVENT(FGetCustomRow,OnGetCustomRow)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
If needed, custom rows can be generated. This is needed if using a custom header row.
```

<a id="sym-510890"></a>

## SMovieGraphSimpleList::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 83 · prototype

```
SMovieGraphSimpleList::SLATE_EVENT(FOnDelete,OnDelete)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked when a delete operation is performed.
```

<a id="sym-510891"></a>

## SMovieGraphSimpleList::SLATE_END_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 99 · function

```
SMovieGraphSimpleList::SLATE_END_ARGS()
```

Границы Ctags · строки 99–180

```
103 Записывает в DataSource значение InArgs._DataSource.Get()
104 Записывает в OnRefreshDataSourceRequested значение InArgs._OnRefreshDataSourceRequested
105 Записывает в DataType значение InArgs._DataType.Get()
106 Записывает в DataTypePlural значение InArgs._DataTypePlural.Get()
107 Записывает в CustomSummaryWidget значение InArgs._CustomSummaryWidget
108 Записывает в SelectionMode значение InArgs._SelectionMode.Get()
109 Записывает в OnGetRowIcon значение InArgs._OnGetRowIcon
110 Записывает в OnGetRowText значение InArgs._OnGetRowText
111 Записывает в OnGetCustomRow значение InArgs._OnGetCustomRow
112 Записывает в OnDelete значение InArgs._OnDelete
113 Записывает в OnGetContextMenuContent значение InArgs._OnGetContextMenuContent
114 Записывает в bShowEnableDisable значение InArgs._ShowEnableDisable.Get()
115 Записывает в OnGetRowEnableState значение InArgs._OnGetRowEnableState
116 Записывает в OnSetRowEnableState значение InArgs._OnSetRowEnableState
117 Записывает в HeaderRow значение InArgs._HeaderRow
119 Записывает в CommandList значение MakeShared<FUICommandList>()
121 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SMovieGraphSimpleList<ListType>::HandleDelete), FCanExecuteAction::CreateLambda([this]() { return OnDelete.IsBound(); }))
131 Объявляет — const TSharedRef<SWidget> SummaryRowContents = CustomSummaryWidget.IsSet() ? CustomSummaryWidget.Get().ToSharedRef() : SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([this]() { return FText::FromString(FString::Printf(TEXT("%i %s"), DataSource->Num(), DataSource->Num() == 1 ? *DataType.ToString() : *DataTypePlural.ToString())); });
140 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ListView, SListView<ListType>) .ListItemsSource(DataSource) .SelectionMode(SelectionMode) .HeaderRow(HeaderRow) .OnKeyDownHandler_Lambda([this](const FGeometry& InGeometry, const FKeyEvent& InKeyEvent) { return CommandList->ProcessCommandBindings(InKeyEvent) ? FReply::Handled() : FReply::Unhandled(); }) .OnGenerateRow(this, &SMovieGraphSimpleList<ListType>::GenerateRow) .OnContextMenuOpening(this, &SMovieGraphSimpleList<ListType>::OnContextMenuOpening) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Visibility_Lambda([this]() { // Hide the summary widget if it's a null widget return CustomSummaryWidget.IsSet() && (CustomSummaryWidget.Get() == SNullWidget::NullWidget.ToSharedPtr()) ? EVisibility::Collapsed : EVisibility::Visible; }) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(FMargin(14, 4, 7, 4)) [ SummaryRowContents ] ] ]
```

<a id="sym-510892"></a>

## SMovieGraphSimpleList::SLATE_END_ARGS::__anond362d72b0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 125 · function

```
SMovieGraphSimpleList::SLATE_END_ARGS::__anond362d72b0102()
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [this]
126 Возвращает OnDelete.IsBound()
```

<a id="sym-510893"></a>

## SMovieGraphSimpleList::SLATE_END_ARGS::__anond362d72b0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 136 · function

```
SMovieGraphSimpleList::SLATE_END_ARGS::__anond362d72b0202()
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this]
137 Возвращает FText::FromString(FString::Printf(TEXT("%i %s"), DataSource->Num(), DataSource->Num() == 1 ? *DataType.ToString() : *DataTypePlural.ToString()))
```

<a id="sym-510894"></a>

## SMovieGraphSimpleList::SLATE_END_ARGS::__anond362d72b0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 153 · function

```
SMovieGraphSimpleList::SLATE_END_ARGS::__anond362d72b0302(const FGeometry& InGeometry, const FKeyEvent& InKeyEvent)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [this]
154 Возвращает CommandList->ProcessCommandBindings(InKeyEvent) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-510895"></a>

## SMovieGraphSimpleList::SLATE_END_ARGS::__anond362d72b0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 165 · function

```
SMovieGraphSimpleList::SLATE_END_ARGS::__anond362d72b0402()
```

Лямбда AST · строки 165–170

```
164 Захват лямбды — [this]
167 Возвращает CustomSummaryWidget.IsSet() && (CustomSummaryWidget.Get() == SNullWidget::NullWidget.ToSharedPtr()) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-510896"></a>

## SMovieGraphSimpleList::Refresh

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 183 · function

```
void SMovieGraphSimpleList::Refresh()
```

AST · строки 183–190

```
185 Если (ListView)
187   Вызывает OnRefreshDataSourceRequested.ExecuteIfBound()
188   Вызывает ListView->RequestListRefresh()
```

<a id="sym-510897"></a>

## SMovieGraphSimpleList::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 194 · function

```
const FSlateBrush * SMovieGraphSimpleList::GetRowIcon(const ListType & InListData) const
```

AST · строки 194–202

```
196 Если (OnGetRowIcon.IsBound())
198   Возвращает OnGetRowIcon.Execute(InListData)
201 Возвращает nullptr
```

<a id="sym-510898"></a>

## SMovieGraphSimpleList::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 205 · function

```
FText SMovieGraphSimpleList::GetRowText(const ListType & InListData) const
```

AST · строки 205–213

```
207 Если (OnGetRowText.IsBound())
209   Возвращает OnGetRowText.Execute(InListData)
212 Возвращает FText()
```

<a id="sym-510899"></a>

## SMovieGraphSimpleList::IsRowEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 216 · function

```
bool SMovieGraphSimpleList::IsRowEnabled(const ListType & InListData) const
```

AST · строки 216–224

```
218 Если (OnGetRowEnableState.IsBound())
220   Возвращает OnGetRowEnableState.Execute(InListData)
223 Возвращает true
```

<a id="sym-510900"></a>

## SMovieGraphSimpleList::HandleDelete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 227 · function

```
void SMovieGraphSimpleList::HandleDelete() const
```

AST · строки 227–239

```
229 Объявляет — TArray<ListType> SelectedItems;
230 Вызывает ListView->GetSelectedItems(SelectedItems)
232 Если (!SelectedItems.IsEmpty())
234   Если (OnDelete.IsBound())
236     Вызывает OnDelete.Execute(SelectedItems)
```

<a id="sym-510901"></a>

## SMovieGraphSimpleList::OnContextMenuOpening

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 241 · function

```
TSharedPtr<SWidget> SMovieGraphSimpleList::OnContextMenuOpening()
```

AST · строки 241–265

```
243 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
244 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
246 Вызывает MenuBuilder.SetSearchable(true)
247 Вызывает MenuBuilder.AddSearchWidget()
249 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ContextMenuSection_Edit", "Edit"))
251 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
253 Вызывает MenuBuilder.EndSection()
256 Если (OnGetContextMenuContent.IsBound())
258   Объявляет — TArray<ListType> SelectedItems;
259   Вызывает ListView->GetSelectedItems(SelectedItems)
261   Вызывает OnGetContextMenuContent.Execute(MenuBuilder, SelectedItems)
264 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-510902"></a>

## SMovieGraphSimpleList::GenerateRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 268 · function

```
TSharedRef<ITableRow> SMovieGraphSimpleList::GenerateRow(ListType InListData,const TSharedRef<STableViewBase> & InOwnerTable) const
```

AST · строки 268–328

```
271 Если (OnGetCustomRow.IsBound())
273   Возвращает OnGetCustomRow.Execute(InOwnerTable, InListData)
276 Объявляет — const FSlateBrush* RowIcon = GetRowIcon(InListData);
278 Возвращает SNew(STableRow<ListType>, InOwnerTable) .Style(FAppStyle::Get(), "TableView.AlternatingRow") .ShowWires(false) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(7.f, 5.f, 7.f, 5.f) [ SNew(SCheckBox) .Visibility_Lambda([this]() { return bShowEnableDisable ? EVisibility::Visible : EVisibility::Collapsed; }) .IsChecked_Lambda([this, InListData]() { return IsRowEnabled(InListData) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, InListData](ECheckBoxState NewState) { if (OnSetRowEnableState.IsBound()) { OnSetRowEnableState.Execute(InListData, NewState == ECheckBoxState::Checked); } }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(3.f, 5.f, 7.f, 5.f) .AutoWidth() [ SNew(SImage) .IsEnabled_Lambda([this, InListData]() { return IsRowEnabled(InListData); }) .Visibility_Lambda([RowIcon]() { return RowIcon ? EVisibility::Visible : EVisibility::Collapsed; }) .Image(RowIcon) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .IsEnabled_Lambda([this, InListData]() { return IsRowEnabled(InListData); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(GetRowText(InListData)) ] ]
```

<a id="sym-510903"></a>

## SMovieGraphSimpleList::GenerateRow::__anond362d72b0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 291 · function

```
SMovieGraphSimpleList::GenerateRow::__anond362d72b0502()
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [this]
292 Возвращает bShowEnableDisable ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-510904"></a>

## SMovieGraphSimpleList::GenerateRow::__anond362d72b0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 295 · function

```
SMovieGraphSimpleList::GenerateRow::__anond362d72b0602()
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [this, InListData]
296 Возвращает IsRowEnabled(InListData) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-510905"></a>

## SMovieGraphSimpleList::GenerateRow::__anond362d72b0702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 299 · function

```
SMovieGraphSimpleList::GenerateRow::__anond362d72b0702(ECheckBoxState NewState)
```

Лямбда AST · строки 299–304

```
298 Захват лямбды — [this, InListData]
300 Если (OnSetRowEnableState.IsBound())
302   Вызывает OnSetRowEnableState.Execute(InListData, NewState == ECheckBoxState::Checked)
```

<a id="sym-510906"></a>

## SMovieGraphSimpleList::GenerateRow::__anond362d72b0802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 313 · function

```
SMovieGraphSimpleList::GenerateRow::__anond362d72b0802()
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [this, InListData]
313 Возвращает IsRowEnabled(InListData)
```

<a id="sym-510907"></a>

## SMovieGraphSimpleList::GenerateRow::__anond362d72b0902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 314 · function

```
SMovieGraphSimpleList::GenerateRow::__anond362d72b0902()
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [RowIcon]
314 Возвращает RowIcon ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-510908"></a>

## SMovieGraphSimpleList::GenerateRow::__anond362d72b0a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 323 · function

```
SMovieGraphSimpleList::GenerateRow::__anond362d72b0a02()
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [this, InListData]
323 Возвращает IsRowEnabled(InListData)
```

<a id="sym-510909"></a>

## SMovieGraphSimpleList::PostUndo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 331 · function

```
void SMovieGraphSimpleList::PostUndo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает Refresh()
```

<a id="sym-510910"></a>

## SMovieGraphSimpleList::PostRedo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 336 · function

```
void SMovieGraphSimpleList::PostRedo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает Refresh()
```

<a id="sym-510911"></a>

## SMovieGraphSimplePicker::DECLARE_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 370 · prototype

```
SMovieGraphSimplePicker::DECLARE_DELEGATE_OneParam(FOnItemPicked,DataType)
```

Явное объявление · строки 370–370

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemPicked,DataType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-510912"></a>

## SMovieGraphSimplePicker::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 371 · prototype

```
SMovieGraphSimplePicker::DECLARE_DELEGATE_RetVal_OneParam(const FSlateBrush *,FGetRowIcon,DataType)
```

Явное объявление · строки 371–371

```
Объявляет одноадресный делегат. Аргументы объявления — (const FSlateBrush *,FGetRowIcon,DataType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-510913"></a>

## SMovieGraphSimplePicker::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 372 · prototype

```
SMovieGraphSimplePicker::DECLARE_DELEGATE_RetVal_OneParam(FText,FGetRowText,DataType)
```

Явное объявление · строки 372–372

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetRowText,DataType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-510914"></a>

## SMovieGraphSimplePicker::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 373 · prototype

```
SMovieGraphSimplePicker::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnFilter,DataType)
```

Явное объявление · строки 373–373

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnFilter,DataType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-510915"></a>

## SMovieGraphSimplePicker::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 375 · function

```
SMovieGraphSimplePicker::SLATE_BEGIN_ARGS(SMovieGraphSimplePicker)
```

AST · строки 375–376

```
376 Пустое тело функции.
```

<a id="sym-510916"></a>

## SMovieGraphSimplePicker::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 379 · prototype

```
SMovieGraphSimplePicker::SLATE_EVENT(FOnItemPicked,OnItemPicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when an item is picked in the list.
```

<a id="sym-510917"></a>

## SMovieGraphSimplePicker::SLATE_EVENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 385 · prototype

```
SMovieGraphSimplePicker::SLATE_EVENT(FGetRowText,OnGetRowText)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Gets the text for a row in the list.
```

<a id="sym-510918"></a>

## SMovieGraphSimplePicker::SLATE_ARGUMENT

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 388 · prototype

```
SMovieGraphSimplePicker::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The title text shown within the picker widget.
```

<a id="sym-510919"></a>

## SMovieGraphSimplePicker::SLATE_END_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 395 · function

```
SMovieGraphSimplePicker::SLATE_END_ARGS()
```

Границы Ctags · строки 395–449

```
399 Записывает в OnItemPicked значение InArgs._OnItemPicked
400 Записывает в OnGetRowIcon значение InArgs._OnGetRowIcon
401 Записывает в OnGetRowText значение InArgs._OnGetRowText
402 Записывает в Title значение InArgs._Title
403 Записывает в DataSourceEmptyMessage значение InArgs._DataSourceEmptyMessage
404 Записывает в DataSource значение InArgs._DataSource
406 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBox) .WidthOverride(200.f) .HeightOverride(200.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.f) .AutoHeight() [ SNew(STextBlock) .Text(Title) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) ] + SVerticalBox::Slot() .VAlign(VAlign_Fill) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this] { return DataSource.IsEmpty() ? 0 : 1; }) + SWidgetSwitcher::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(DataSourceEmptyMessage) ] + SWidgetSwitcher::Slot() [ SNew(SListView<DataType>) .ListItemsSource(&DataSource) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SMovieGraphSimplePicker::OnItemSelected) .OnGenerateRow(this, &SMovieGraphSimplePicker::GenerateRow) ] ] ] ]
```

<a id="sym-510920"></a>

## SMovieGraphSimplePicker::SLATE_END_ARGS::__anond362d72b0b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 428 · function

```
SMovieGraphSimplePicker::SLATE_END_ARGS::__anond362d72b0b02
```

Лямбда AST · строки 428–428

```
428 Захват лямбды — [this]
428 Возвращает DataSource.IsEmpty() ? 0 : 1
```

<a id="sym-510921"></a>

## SMovieGraphSimplePicker::OnItemSelected

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 453 · function

```
void SMovieGraphSimplePicker::OnItemSelected(const DataType Item,ESelectInfo::Type Type) const
```

AST · строки 453–461

```
455 Если (OnItemPicked.IsBound())
457   Вызывает OnItemPicked.Execute(Item)
460 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-510922"></a>

## SMovieGraphSimplePicker::GetRowIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 464 · function

```
const FSlateBrush * SMovieGraphSimplePicker::GetRowIcon(const DataType InItem) const
```

AST · строки 464–472

```
466 Если (OnGetRowIcon.IsBound())
468   Возвращает OnGetRowIcon.Execute(InItem)
471 Возвращает FAppStyle::GetBrush("Icons.FilledCircle")
```

<a id="sym-510923"></a>

## SMovieGraphSimplePicker::GetRowText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 475 · function

```
FText SMovieGraphSimplePicker::GetRowText(const DataType InListData) const
```

AST · строки 475–483

```
477 Если (OnGetRowText.IsBound())
479   Возвращает OnGetRowText.Execute(InListData)
482 Возвращает FText()
```

<a id="sym-510924"></a>

## SMovieGraphSimplePicker::GenerateRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphSharedWidgets.h, строка 486 · function

```
TSharedRef<ITableRow> SMovieGraphSimplePicker::GenerateRow(const DataType InItem,const TSharedRef<STableViewBase> & InOwnerTable) const
```

AST · строки 486–512

```
488 Возвращает SNew(STableRow<FName>, InOwnerTable) .Style(FAppStyle::Get(), "TableView.AlternatingRow") .ShowWires(false) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(7.f, 5.f, 7.f, 5.f) .AutoWidth() [ SNew(SImage) .Image(GetRowIcon(InItem)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(GetRowText(InItem)) ] ]
```

<a id="sym-510925"></a>

## FMovieGraphTimeStepData::FMovieGraphTimeStepData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphTimeStepData.h, строка 21 · function

```
FMovieGraphTimeStepData::FMovieGraphTimeStepData()
```

AST · строки 21–40

```
22 Инициализирует — : OutputFrameNumber(0) , ShotOutputFrameNumber(0) , RenderedFrameNumber(0) , FrameDeltaTime(0.f) , WorldTimeDilation(0.f) , bHasRelativeTimeBeenUsed(false) , WorldSeconds(0.f) , MotionBlurFraction(0.f) , FrameRate(0, 0) , TemporalSampleIndex(0) , TemporalSampleCount(0) , SpatialSampleIndex(0) , SpatialSampleCount(0) , bIsFirstTemporalSampleForFrame(false) , bIsLastTemporalSampleForFrame(false) , bDiscardOutput(false) , bIsCameraCut(false) , bRequiresAccumulator(false)
40 Пустое тело функции.
```

<a id="sym-510926"></a>

## FMovieGraphTraversalContext::FMovieGraphTraversalContext

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphTraversalContext.h, строка 32 · function

```
FMovieGraphTraversalContext::FMovieGraphTraversalContext()
```

AST · строки 32–35

```
33 Инициализирует — : ShotIndex(0) , ShotCount(0)
35 Пустое тело функции.
```

<a id="sym-510927"></a>

## UMovieGraphValueContainer::UMovieGraphValueContainer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 12 · function

```
UMovieGraphValueContainer::UMovieGraphValueContainer()
```

AST · строки 12–26

```
14 Записывает в PropertyName значение PropertyBagDefaultPropertyName
16 Записывает в MultiValueContainer значение CreateDefaultSubobject<UMovieGraphMultiValueContainer>(TEXT("MultiValueContainer"))
18 Если (!HasAnyFlags(RF_ClassDefaultObject))
21   Если (MultiValueContainer->Values.GetNumPropertiesInBag() == 0)
23     Вызывает MultiValueContainer->Values.AddProperty(PropertyName, EPropertyBagPropertyType::Double)
```

<a id="sym-510928"></a>

## UMovieGraphValueContainer::SetPropertyName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 28 · function

```
void UMovieGraphValueContainer::SetPropertyName(const FName & InName)
```

AST · строки 28–47

```
30 Если (const FPropertyBagPropertyDesc* Desc = MultiValueContainer->Values.FindPropertyDescByName(PropertyName))
32   Если (Desc->Name == InName)
34     Завершает вызов без значения
37   Вызывает Modify()
38   Записывает в PropertyName значение InName
41   Объявляет — FPropertyBagPropertyDesc NewDesc(*Desc);
42   Записывает в NewDesc.Name значение InName
44   Объявляет — const UPropertyBag* NewPropBag = UPropertyBag::GetOrCreateFromDescs({NewDesc});
45   Вызывает MultiValueContainer->Values.MigrateToNewBagStruct(NewPropBag)
```

<a id="sym-510929"></a>

## UMovieGraphValueContainer::GetPropertyName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 49 · function

```
FName UMovieGraphValueContainer::GetPropertyName() const
```

AST · строки 49–52

```
51 Возвращает PropertyName
```

<a id="sym-510930"></a>

## UMovieGraphValueContainer::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 54 · function

```
void UMovieGraphValueContainer::PostLoad()
```

AST · строки 54–69

```
56 Вызывает Super::PostLoad()
58 Если (!HasAnyFlags(RF_ClassDefaultObject))
61   Если (Value.GetNumPropertiesInBag() > 0)
63     Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> ExistingDescs = Value.GetPropertyBagStruct()->GetPropertyDescs();
64     Вызывает MultiValueContainer->Values.AddProperties(ExistingDescs)
65     Вызывает MultiValueContainer->Values.CopyMatchingValuesByName(Value)
66     Вызывает Value.Reset()
```

<a id="sym-510931"></a>

## UMovieGraphValueContainer::GetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 71 · function

```
bool UMovieGraphValueContainer::GetValueBool(bool & bOutValue) const
```

Возвращает результат MultiValueContainer->GetValueBool с аргументами PropertyName, bOutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает MultiValueContainer->GetValueBool(PropertyName, bOutValue)
```

<a id="sym-510932"></a>

## UMovieGraphValueContainer::GetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 76 · function

```
bool UMovieGraphValueContainer::GetValueByte(uint8 & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueByte с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает MultiValueContainer->GetValueByte(PropertyName, OutValue)
```

<a id="sym-510933"></a>

## UMovieGraphValueContainer::GetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 81 · function

```
bool UMovieGraphValueContainer::GetValueInt32(int32 & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueInt32 с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает MultiValueContainer->GetValueInt32(PropertyName, OutValue)
```

<a id="sym-510934"></a>

## UMovieGraphValueContainer::GetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 86 · function

```
bool UMovieGraphValueContainer::GetValueInt64(int64 & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueInt64 с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает MultiValueContainer->GetValueInt64(PropertyName, OutValue)
```

<a id="sym-510935"></a>

## UMovieGraphValueContainer::GetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 91 · function

```
bool UMovieGraphValueContainer::GetValueFloat(float & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueFloat с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает MultiValueContainer->GetValueFloat(PropertyName, OutValue)
```

<a id="sym-510936"></a>

## UMovieGraphValueContainer::GetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 96 · function

```
bool UMovieGraphValueContainer::GetValueDouble(double & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueDouble с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает MultiValueContainer->GetValueDouble(PropertyName, OutValue)
```

<a id="sym-510937"></a>

## UMovieGraphValueContainer::GetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 101 · function

```
bool UMovieGraphValueContainer::GetValueName(FName & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueName с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает MultiValueContainer->GetValueName(PropertyName, OutValue)
```

<a id="sym-510938"></a>

## UMovieGraphValueContainer::GetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 106 · function

```
bool UMovieGraphValueContainer::GetValueString(FString & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueString с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает MultiValueContainer->GetValueString(PropertyName, OutValue)
```

<a id="sym-510939"></a>

## UMovieGraphValueContainer::GetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 111 · function

```
bool UMovieGraphValueContainer::GetValueText(FText & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueText с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает MultiValueContainer->GetValueText(PropertyName, OutValue)
```

<a id="sym-510940"></a>

## UMovieGraphValueContainer::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 116 · function

```
bool UMovieGraphValueContainer::GetValueEnum(uint8 & OutValue,const UEnum * RequestedEnum) const
```

Возвращает результат MultiValueContainer->GetValueEnum с аргументами PropertyName, OutValue, RequestedEnum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает MultiValueContainer->GetValueEnum(PropertyName, OutValue, RequestedEnum)
```

<a id="sym-510941"></a>

## UMovieGraphValueContainer::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 121 · function

```
bool UMovieGraphValueContainer::GetValueStruct(FStructView & OutValue,const UScriptStruct * RequestedStruct) const
```

Возвращает результат MultiValueContainer->GetValueStruct с аргументами PropertyName, OutValue, RequestedStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает MultiValueContainer->GetValueStruct(PropertyName, OutValue, RequestedStruct)
```

<a id="sym-510942"></a>

## UMovieGraphValueContainer::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 126 · function

```
bool UMovieGraphValueContainer::GetValueObject(UObject * & OutValue,const UClass * RequestedClass) const
```

Возвращает результат MultiValueContainer->GetValueObject с аргументами PropertyName, OutValue, RequestedClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает MultiValueContainer->GetValueObject(PropertyName, OutValue, RequestedClass)
```

<a id="sym-510943"></a>

## UMovieGraphValueContainer::GetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 131 · function

```
bool UMovieGraphValueContainer::GetValueClass(UClass * & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueClass с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает MultiValueContainer->GetValueClass(PropertyName, OutValue)
```

<a id="sym-510944"></a>

## UMovieGraphValueContainer::GetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 136 · function

```
FString UMovieGraphValueContainer::GetValueSerializedString()
```

Возвращает результат MultiValueContainer->GetValueSerializedString с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает MultiValueContainer->GetValueSerializedString(PropertyName)
```

<a id="sym-510945"></a>

## UMovieGraphValueContainer::SetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 141 · function

```
bool UMovieGraphValueContainer::SetValueBool(const bool bInValue)
```

Возвращает результат MultiValueContainer->SetValueBool с аргументами PropertyName, bInValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает MultiValueContainer->SetValueBool(PropertyName, bInValue)
```

<a id="sym-510946"></a>

## UMovieGraphValueContainer::SetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 146 · function

```
bool UMovieGraphValueContainer::SetValueByte(const uint8 InValue)
```

Возвращает результат MultiValueContainer->SetValueByte с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает MultiValueContainer->SetValueByte(PropertyName, InValue)
```

<a id="sym-510947"></a>

## UMovieGraphValueContainer::SetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 151 · function

```
bool UMovieGraphValueContainer::SetValueInt32(const int32 InValue)
```

Возвращает результат MultiValueContainer->SetValueInt32 с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает MultiValueContainer->SetValueInt32(PropertyName, InValue)
```

<a id="sym-510948"></a>

## UMovieGraphValueContainer::SetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 156 · function

```
bool UMovieGraphValueContainer::SetValueInt64(const int64 InValue)
```

Возвращает результат MultiValueContainer->SetValueInt64 с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает MultiValueContainer->SetValueInt64(PropertyName, InValue)
```

<a id="sym-510949"></a>

## UMovieGraphValueContainer::SetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 161 · function

```
bool UMovieGraphValueContainer::SetValueFloat(const float InValue)
```

Возвращает результат MultiValueContainer->SetValueFloat с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает MultiValueContainer->SetValueFloat(PropertyName, InValue)
```

<a id="sym-510950"></a>

## UMovieGraphValueContainer::SetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 166 · function

```
bool UMovieGraphValueContainer::SetValueDouble(const double InValue)
```

Возвращает результат MultiValueContainer->SetValueDouble с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает MultiValueContainer->SetValueDouble(PropertyName, InValue)
```

<a id="sym-510951"></a>

## UMovieGraphValueContainer::SetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 171 · function

```
bool UMovieGraphValueContainer::SetValueName(const FName InValue)
```

Возвращает результат MultiValueContainer->SetValueName с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает MultiValueContainer->SetValueName(PropertyName, InValue)
```

<a id="sym-510952"></a>

## UMovieGraphValueContainer::SetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 176 · function

```
bool UMovieGraphValueContainer::SetValueString(const FString & InValue)
```

Возвращает результат MultiValueContainer->SetValueString с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает MultiValueContainer->SetValueString(PropertyName, InValue)
```

<a id="sym-510953"></a>

## UMovieGraphValueContainer::SetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 181 · function

```
bool UMovieGraphValueContainer::SetValueText(const FText & InValue)
```

Возвращает результат MultiValueContainer->SetValueText с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает MultiValueContainer->SetValueText(PropertyName, InValue)
```

<a id="sym-510954"></a>

## UMovieGraphValueContainer::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 186 · function

```
bool UMovieGraphValueContainer::SetValueEnum(const uint8 InValue,const UEnum * Enum)
```

Возвращает результат MultiValueContainer->SetValueEnum с аргументами PropertyName, InValue, Enum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает MultiValueContainer->SetValueEnum(PropertyName, InValue, Enum)
```

<a id="sym-510955"></a>

## UMovieGraphValueContainer::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 191 · function

```
bool UMovieGraphValueContainer::SetValueStruct(FConstStructView InValue)
```

Возвращает результат MultiValueContainer->SetValueStruct с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает MultiValueContainer->SetValueStruct(PropertyName, InValue)
```

<a id="sym-510956"></a>

## UMovieGraphValueContainer::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 196 · function

```
bool UMovieGraphValueContainer::SetValueObject(UObject * InValue)
```

Возвращает результат MultiValueContainer->SetValueObject с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает MultiValueContainer->SetValueObject(PropertyName, InValue)
```

<a id="sym-510957"></a>

## UMovieGraphValueContainer::SetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 201 · function

```
bool UMovieGraphValueContainer::SetValueClass(UClass * InValue)
```

Возвращает результат MultiValueContainer->SetValueClass с аргументами PropertyName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает MultiValueContainer->SetValueClass(PropertyName, InValue)
```

<a id="sym-510958"></a>

## UMovieGraphValueContainer::SetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 206 · function

```
bool UMovieGraphValueContainer::SetValueSerializedString(const FString & NewValue)
```

Возвращает результат MultiValueContainer->SetValueSerializedString с аргументами PropertyName, NewValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает MultiValueContainer->SetValueSerializedString(PropertyName, NewValue)
```

<a id="sym-510959"></a>

## UMovieGraphValueContainer::GetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 211 · function

```
EMovieGraphValueType UMovieGraphValueContainer::GetValueType() const
```

Возвращает результат MultiValueContainer->GetValueType с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает MultiValueContainer->GetValueType(PropertyName)
```

<a id="sym-510960"></a>

## UMovieGraphValueContainer::SetValueType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 216 · function

```
void UMovieGraphValueContainer::SetValueType(EMovieGraphValueType ValueType,UObject * InValueTypeObject)
```

Возвращает результат MultiValueContainer->SetValueType с аргументами PropertyName, ValueType, InValueTypeObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает MultiValueContainer->SetValueType(PropertyName, ValueType, InValueTypeObject)
```

<a id="sym-510961"></a>

## UMovieGraphValueContainer::GetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 221 · function

```
const UObject * UMovieGraphValueContainer::GetValueTypeObject() const
```

Возвращает результат MultiValueContainer->GetValueTypeObject с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает MultiValueContainer->GetValueTypeObject(PropertyName)
```

<a id="sym-510962"></a>

## UMovieGraphValueContainer::SetValueTypeObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 226 · function

```
void UMovieGraphValueContainer::SetValueTypeObject(const UObject * ValueTypeObject)
```

Возвращает результат MultiValueContainer->SetValueTypeObject с аргументами PropertyName, ValueTypeObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает MultiValueContainer->SetValueTypeObject(PropertyName, ValueTypeObject)
```

<a id="sym-510963"></a>

## UMovieGraphValueContainer::GetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 231 · function

```
EMovieGraphContainerType UMovieGraphValueContainer::GetValueContainerType() const
```

Возвращает результат MultiValueContainer->GetValueContainerType с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает MultiValueContainer->GetValueContainerType(PropertyName)
```

<a id="sym-510964"></a>

## UMovieGraphValueContainer::SetValueContainerType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 236 · function

```
void UMovieGraphValueContainer::SetValueContainerType(EMovieGraphContainerType ContainerType)
```

Возвращает результат MultiValueContainer->SetValueContainerType с аргументами PropertyName, ContainerType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает MultiValueContainer->SetValueContainerType(PropertyName, ContainerType)
```

<a id="sym-510965"></a>

## UMovieGraphValueContainer::GetArrayRef

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 241 · function

```
TValueOrError<FPropertyBagArrayRef,EPropertyBagResult> UMovieGraphValueContainer::GetArrayRef()
```

Возвращает результат MultiValueContainer->GetArrayRef с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает MultiValueContainer->GetArrayRef(PropertyName)
```

<a id="sym-510966"></a>

## UMovieGraphValueContainer::SetFromDesc

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.cpp, строка 246 · function

```
void UMovieGraphValueContainer::SetFromDesc(const FPropertyBagPropertyDesc * InDesc,const FString & InString)
```

AST · строки 246–265

```
248 Если (InDesc)
250   Вызывает Modify()
252   Объявляет — FPropertyBagPropertyDesc NewDesc;
253   Записывает в NewDesc.Name значение InDesc->Name
254   Записывает в NewDesc.ValueType значение InDesc->ValueType
255   Записывает в NewDesc.ContainerTypes значение InDesc->ContainerTypes
256   Записывает в NewDesc.ValueTypeObject значение InDesc->ValueTypeObject
258   Записывает в PropertyName значение InDesc->Name
260   Вызывает MultiValueContainer->Values.Reset()
261   Вызывает MultiValueContainer->Values.AddProperties({NewDesc})
263   Вызывает SetValueSerializedString(InString)
```

<a id="sym-510967"></a>

## UMovieGraphValueContainer::UMovieGraphValueContainer

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 27 · prototype

```
UE_API UMovieGraphValueContainer::UMovieGraphValueContainer()
```

[Разбор связанной реализации](symbols-0511.md#sym-510927)

<a id="sym-510968"></a>

## UMovieGraphValueContainer::GetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 31 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueBool(bool & bOutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510931)

Комментарий исходника

```
Gets the bool value of the held data. Returns true on success, else false.
```

<a id="sym-510969"></a>

## UMovieGraphValueContainer::GetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 35 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueByte(uint8 & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510932)

Комментарий исходника

```
Gets the byte value of the held data. Returns true on success, else false.
```

<a id="sym-510970"></a>

## UMovieGraphValueContainer::GetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 39 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueInt32(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510933)

Комментарий исходника

```
Gets the int32 value of the held data. Returns true on success, else false.
```

<a id="sym-510971"></a>

## UMovieGraphValueContainer::GetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 43 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueInt64(int64 & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510934)

Комментарий исходника

```
Gets the int64 value of the held data. Returns true on success, else false.
```

<a id="sym-510972"></a>

## UMovieGraphValueContainer::GetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 47 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueFloat(float & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510935)

Комментарий исходника

```
Gets the float value of the held data. Returns true on success, else false.
```

<a id="sym-510973"></a>

## UMovieGraphValueContainer::GetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 51 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueDouble(double & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510936)

Комментарий исходника

```
Gets the double value of the held data. Returns true on success, else false.
```

<a id="sym-510974"></a>

## UMovieGraphValueContainer::GetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 55 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueName(FName & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510937)

Комментарий исходника

```
Gets the FName value of the held data. Returns true on success, else false.
```

<a id="sym-510975"></a>

## UMovieGraphValueContainer::GetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 59 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueString(FString & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510938)

Комментарий исходника

```
Gets the FString value of the held data. Returns true on success, else false.
```

<a id="sym-510976"></a>

## UMovieGraphValueContainer::GetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 63 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueText(FText & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510939)

Комментарий исходника

```
Gets the FText value of the held data. Returns true on success, else false.
```

<a id="sym-510977"></a>

## UMovieGraphValueContainer::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 67 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueEnum(uint8 & OutValue,const UEnum * RequestedEnum=nullptr) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510940)

Комментарий исходника

```
Gets the enum value (for a specific enum) of the held data. Returns true on success, else false.
```

<a id="sym-510978"></a>

## UMovieGraphValueContainer::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 70 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueStruct(FStructView & OutValue,const UScriptStruct * RequestedStruct=nullptr) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510941)

Комментарий исходника

```
Gets the struct value (for a specific struct) of the held data. Returns true on success, else false.
```

<a id="sym-510979"></a>

## UMovieGraphValueContainer::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 74 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueObject(UObject * & OutValue,const UClass * RequestedClass=nullptr) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510942)

Комментарий исходника

```
Gets the object value (for a specific class) of the held data. Returns true on success, else false.
```

<a id="sym-510980"></a>

## UMovieGraphValueContainer::GetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 78 · prototype

```
UE_API bool UMovieGraphValueContainer::GetValueClass(UClass * & OutValue) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510943)

Комментарий исходника

```
Gets the UClass value of the held data. Returns true on success, else false.
```

<a id="sym-510981"></a>

## UMovieGraphValueContainer::GetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 82 · prototype

```
UE_API FString UMovieGraphValueContainer::GetValueSerializedString()
```

[Разбор связанной реализации](symbols-0511.md#sym-510944)

Комментарий исходника

```
Gets the serialized string value of the held data.
```

<a id="sym-510982"></a>

## UMovieGraphValueContainer::GetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 86 · function

```
bool UMovieGraphValueContainer::GetValueEnum(T & OutValue) const
```

Возвращает результат GetValueEnum с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает GetValueEnum(PropertyName, OutValue)
```

<a id="sym-510983"></a>

## UMovieGraphValueContainer::GetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 93 · function

```
bool UMovieGraphValueContainer::GetValueStruct(T * & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueStruct с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает MultiValueContainer->GetValueStruct(PropertyName, OutValue)
```

<a id="sym-510984"></a>

## UMovieGraphValueContainer::GetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 100 · function

```
bool UMovieGraphValueContainer::GetValueObject(T * & OutValue) const
```

Возвращает результат MultiValueContainer->GetValueObject с аргументами PropertyName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает MultiValueContainer->GetValueObject(PropertyName, OutValue)
```

<a id="sym-510985"></a>

## UMovieGraphValueContainer::SetValueBool

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 107 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueBool(const bool bInValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510945)

Комментарий исходника

```
Sets the bool value of the held data. Returns true on success, else false.
```

<a id="sym-510986"></a>

## UMovieGraphValueContainer::SetValueByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 111 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueByte(const uint8 InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510946)

Комментарий исходника

```
Sets the byte value of the held data. Returns true on success, else false.
```

<a id="sym-510987"></a>

## UMovieGraphValueContainer::SetValueInt32

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 115 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueInt32(const int32 InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510947)

Комментарий исходника

```
Sets the int32 value of the held data. Returns true on success, else false.
```

<a id="sym-510988"></a>

## UMovieGraphValueContainer::SetValueInt64

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 119 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueInt64(const int64 InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510948)

Комментарий исходника

```
Sets the int64 value of the held data. Returns true on success, else false.
```

<a id="sym-510989"></a>

## UMovieGraphValueContainer::SetValueFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 123 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueFloat(const float InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510949)

Комментарий исходника

```
Sets the float value of the held data. Returns true on success, else false.
```

<a id="sym-510990"></a>

## UMovieGraphValueContainer::SetValueDouble

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 127 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueDouble(const double InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510950)

Комментарий исходника

```
Sets the double value of the held data. Returns true on success, else false.
```

<a id="sym-510991"></a>

## UMovieGraphValueContainer::SetValueName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 131 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueName(const FName InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510951)

Комментарий исходника

```
Sets the FName value of the held data. Returns true on success, else false.
```

<a id="sym-510992"></a>

## UMovieGraphValueContainer::SetValueString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 135 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueString(const FString & InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510952)

Комментарий исходника

```
Sets the FString value of the held data. Returns true on success, else false.
```

<a id="sym-510993"></a>

## UMovieGraphValueContainer::SetValueText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 139 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueText(const FText & InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510953)

Комментарий исходника

```
Sets the FText value of the held data. Returns true on success, else false.
```

<a id="sym-510994"></a>

## UMovieGraphValueContainer::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 143 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueEnum(const uint8 InValue,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-0511.md#sym-510954)

Комментарий исходника

```
Sets the enum value of the held data. Returns true on success, else false.
```

<a id="sym-510995"></a>

## UMovieGraphValueContainer::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 146 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueStruct(FConstStructView InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510955)

Комментарий исходника

```
Sets the struct value of the held data. Returns true on success, else false.
```

<a id="sym-510996"></a>

## UMovieGraphValueContainer::SetValueObject

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 150 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueObject(UObject * InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510956)

Комментарий исходника

```
Sets the object value of the held data. Returns true on success, else false.
```

<a id="sym-510997"></a>

## UMovieGraphValueContainer::SetValueClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 154 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueClass(UClass * InValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510957)

Комментарий исходника

```
Sets the class value of the held data. Returns true on success, else false.
```

<a id="sym-510998"></a>

## UMovieGraphValueContainer::SetValueSerializedString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 158 · prototype

```
UE_API bool UMovieGraphValueContainer::SetValueSerializedString(const FString & NewValue)
```

[Разбор связанной реализации](symbols-0511.md#sym-510958)

Комментарий исходника

```
Sets the serialized value of the held data. The string should be the serialized representation of the value. Returns true on success, else false.
```

<a id="sym-510999"></a>

## UMovieGraphValueContainer::SetValueEnum

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 162 · function

```
bool UMovieGraphValueContainer::SetValueEnum(const T InValue)
```

AST · строки 162–165

```
164 Возвращает MultiValueContainer->SetValueEnum<T>(PropertyName, InValue)
```

<a id="sym-511000"></a>

## UMovieGraphValueContainer::SetValueStruct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/Graph/MovieGraphValueContainer.h, строка 169 · function

```
bool UMovieGraphValueContainer::SetValueStruct(const T & InValue)
```

AST · строки 169–172

```
171 Возвращает MultiValueContainer->SetValueStruct<T>(PropertyName, InValue)
```

