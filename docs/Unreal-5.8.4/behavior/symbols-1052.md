# Записи 1051001–1052000

[По модулям](README.md) · [Предыдущий том](symbols-1051.md) · [Следующий том](symbols-1053.md)

<a id="sym-1051001"></a>

## FLandscapeImageFileCache::OnLandscapeSettingsChanged

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 60 · prototype

```
void FLandscapeImageFileCache::OnLandscapeSettingsChanged(UObject * InObject,struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050989)

<a id="sym-1051002"></a>

## FLandscapeImageFileCache::MonitorFile

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 62 · prototype

```
bool FLandscapeImageFileCache::MonitorFile(const FString & InFullyQualifiedFileName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050985)

<a id="sym-1051003"></a>

## FLandscapeImageFileCache::UnmonitorFile

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 63 · prototype

```
void FLandscapeImageFileCache::UnmonitorFile(const FString & InFullyQualifiedFileName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050986)

<a id="sym-1051004"></a>

## FLandscapeImageFileCache::MonitorCallback

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 65 · prototype

```
void FLandscapeImageFileCache::MonitorCallback(const TArray<struct FFileChangeData> & Changes)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050984)

<a id="sym-1051005"></a>

## FLandscapeImageFileCache::ChooseCache

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 70 · prototype

```
CacheType & FLandscapeImageFileCache::ChooseCache()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1051.md#sym-1050977) · [вариант 2](symbols-1051.md#sym-1050978)

<a id="sym-1051006"></a>

## FLandscapeImageFileCache::Add

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 84 · prototype

```
void FLandscapeImageFileCache::Add(const FString & InFullyQualifiedFileName,FLandscapeImageDataRef NewImageData)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050987)

<a id="sym-1051007"></a>

## FLandscapeImageFileCache::Remove

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 85 · prototype

```
void FLandscapeImageFileCache::Remove(const FString & InFullyQualifiedFileName)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050988)

<a id="sym-1051008"></a>

## FLandscapeImageFileCache::Trim

Source/Editor/LandscapeEditor/Private/LandscapeImageFileCache.h, строка 87 · prototype

```
void FLandscapeImageFileCache::Trim()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050992)

<a id="sym-1051009"></a>

## FLandscapeImportHelper::ExtractCoordinates

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 16 · function

```
bool FLandscapeImportHelper::ExtractCoordinates(const FString & BaseFilename,FIntPoint & OutCoord,FString & OutBaseFilePattern)
```

AST · строки 16–36

```
19 Объявляет — int32 XPos = BaseFilename.Find(TEXT("_x"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
20 Объявляет — int32 YPos = BaseFilename.Find(TEXT("_y"), ESearchCase::IgnoreCase, ESearchDir::FromEnd);
21 Если (XPos != INDEX_NONE && YPos != INDEX_NONE && XPos < YPos)
23   Объявляет — FString XCoord = BaseFilename.Mid(XPos + 2, YPos - (XPos + 2));
24   Объявляет — FString YCoord = BaseFilename.Mid(YPos + 2, BaseFilename.Len() - (YPos + 2));
26   Если (XCoord.IsNumeric() && YCoord.IsNumeric())
28     Записывает в OutBaseFilePattern значение BaseFilename.Mid(0, XPos)
29     Вызывает TTypeFromString<int32>::FromString(OutCoord.X, *XCoord)
30     Вызывает TTypeFromString<int32>::FromString(OutCoord.Y, *YCoord)
31     Возвращает true
35 Возвращает false
```

<a id="sym-1051010"></a>

## FLandscapeImportHelper::GetMatchingFiles

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 38 · function

```
void FLandscapeImportHelper::GetMatchingFiles(const FString & FilePathPattern,TArray<FString> & OutFileToImport)
```

AST · строки 38–69

```
40 Объявляет — FString BaseFilePathPattern = FPaths::GetBaseFilename(FilePathPattern);
41 Вызывает IFileManager::Get().IterateDirectoryRecursively(*FPaths::GetPath(FilePathPattern), [&OutFileToImport, &FilePathPattern, &BaseFilePathPattern](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (!bIsDirectory) { FString Filename(FilenameOrDirectory); FString BaseFilename = FPaths::GetBaseFilename(Filename); bool bIsValidFile = false; // The file name must match either exactly (e.g. MyHeightmap.png) : if (BaseFilename == BaseFilePathPattern) { bIsValidFile = true; } // Or it must exactly match the pattern (e.g. MyHeightmap_x0_y0.png ok, MyHeightmap0.png not ok) : else { FIntPoint Coord; FString BaseFilePattern; bool bIsValidPatternFileName = FLandscapeImportHelper::ExtractCoordinates(BaseFilename, Coord, BaseFilePattern); bIsValidFile = bIsValidPatternFileName && (BaseFilePattern == BaseFilePathPattern); } if (bIsValidFile) { OutFileToImport.Add(Filename); } } return true; })
```

<a id="sym-1051011"></a>

## FLandscapeImportHelper::GetMatchingFiles::__anon8556f73d0102

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 42 · function

```
FLandscapeImportHelper::GetMatchingFiles::__anon8556f73d0102(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 42–68

```
41 Захват лямбды — [&OutFileToImport, &FilePathPattern, &BaseFilePathPattern]
43 Если (!bIsDirectory)
45   Объявляет — FString Filename(FilenameOrDirectory);
46   Объявляет — FString BaseFilename = FPaths::GetBaseFilename(Filename);
47   Объявляет — bool bIsValidFile = false;
49   Если (BaseFilename == BaseFilePathPattern)
51     Записывает в bIsValidFile значение true
54   Иначе
56     Объявляет — FIntPoint Coord;
57     Объявляет — FString BaseFilePattern;
58     Объявляет — bool bIsValidPatternFileName = FLandscapeImportHelper::ExtractCoordinates(BaseFilename, Coord, BaseFilePattern);
59     Записывает в bIsValidFile значение bIsValidPatternFileName && (BaseFilePattern == BaseFilePathPattern)
62   Если (bIsValidFile)
64     Вызывает OutFileToImport.Add(Filename)
67 Возвращает true
```

<a id="sym-1051012"></a>

## GetImportDataInternal

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 72 · function

```
ELandscapeImportResult GetImportDataInternal(const FLandscapeImportDescriptor & ImportDescriptor,int32 DescriptorIndex,FName LayerName,T DefaultValue,TArray<T> & OutData,FText & OutMessage)
```

AST · строки 72–149

```
74 Если (DescriptorIndex < 0 || DescriptorIndex >= ImportDescriptor.ImportResolutions.Num())
76   Записывает в OutMessage значение LOCTEXT("Import_InvalidDescriptorIndex", "Invalid Descriptor Index")
77   Возвращает ELandscapeImportResult::Error
80 Если (!ImportDescriptor.FileDescriptors.Num() || ImportDescriptor.ImportResolutions.Num() != ImportDescriptor.FileResolutions.Num())
82   Записывает в OutMessage значение LOCTEXT("Import_InvalidDescriptor", "Invalid Descriptor")
83   Возвращает ELandscapeImportResult::Error
86 Объявляет — int64 TotalWidth = ImportDescriptor.ImportResolutions[DescriptorIndex].Width;
87 Объявляет — int64 TotalHeight = ImportDescriptor.ImportResolutions[DescriptorIndex].Height;
89 Если (TotalWidth <= 0 || TotalHeight <= 0)
91   Записывает в OutMessage значение LOCTEXT("Import_InvalidImportResolution", "Import Resolution is not valid")
92   Возвращает ELandscapeImportResult::Error
95 Если (TotalWidth > MAX_int64 / TotalHeight)
97   Записывает в OutMessage значение LOCTEXT("Import_ImageTooLarge", "Landscape image is too large")
98   Возвращает ELandscapeImportResult::Error
101 Объявляет — int64 TotalPixels = TotalWidth * TotalHeight;
103 Вызывает OutData.Reset()
104 Вызывает OutData.SetNumZeroed(TotalPixels)
107 Объявляет — TArray<T> StrideData;
108 Вызывает StrideData.SetNumUninitialized(TotalWidth)
109 Цикл — for (int64 X = 0; X < TotalWidth; ++X)
111   Записывает в StrideData[X] значение DefaultValue
113 Цикл — for (int64 Y = 0; Y < TotalHeight; ++Y)
115   Вызывает FMemory::Memcpy(&OutData[Y * TotalWidth], StrideData.GetData(), sizeof(T) * TotalWidth)
118 Объявляет — ELandscapeImportResult Result = ELandscapeImportResult::Success;
120 Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
121 Объявляет — const ILandscapeFileFormat<T>* FileFormat = LandscapeEditorModule.GetFormatByExtension<T>(*FPaths::GetExtension(ImportDescriptor.FileDescriptors[0].FilePath, true));
122 Вызывает check(FileFormat)
124 Объявляет — int64 FileWidth = ImportDescriptor.FileResolutions[DescriptorIndex].Width;
125 Объявляет — int64 FileHeight = ImportDescriptor.FileResolutions[DescriptorIndex].Height;
127 Перебор — for (const FLandscapeImportFileDescriptor& FileDescriptor : ImportDescriptor.FileDescriptors)
129   Объявляет — FLandscapeImportData<T> ImportData = FileFormat->Import(*FileDescriptor.FilePath, LayerName, ImportDescriptor.FileResolutions[DescriptorIndex]);
130   Записывает в OutMessage значение ImportData.ErrorMessage
131   Записывает в Result значение ImportData.ResultCode
132   Если (ImportData.ResultCode == ELandscapeImportResult::Error)
134     Выходит из ближайшего цикла или switch — break;
138   Объявляет — int64 StartX = FileDescriptor.Coord.X * FileWidth;
139   Объявляет — int64 StartY = FileDescriptor.Coord.Y * FileHeight;
141   Цикл — for (int64 Y = 0; Y < FileHeight; ++Y)
143     Объявляет — int64 DestY = StartY + Y;
144     Вызывает FMemory::Memcpy(&OutData[DestY * TotalWidth + StartX], &ImportData.Data[Y * FileWidth], FileWidth * sizeof(T))
148 Возвращает Result
```

<a id="sym-1051013"></a>

## GetImportDescriptorInternal

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 152 · function

```
ELandscapeImportResult GetImportDescriptorInternal(const FString & FilePath,bool bSingleFile,bool bFlipYAxis,FName LayerName,FLandscapeImportDescriptor & OutImportDescriptor,FText & OutMessage)
```

AST · строки 152–309

```
154 Вызывает OutImportDescriptor.Reset()
155 Если (FilePath.IsEmpty())
157   Записывает в OutMessage значение LOCTEXT("Import_InvalidPath", "Invalid file")
158   Возвращает ELandscapeImportResult::Error
161 Объявляет — FIntPoint OutCoord{};
162 Объявляет — FIntPoint MinCoord(INT32_MAX, INT32_MAX);
163 Объявляет — FIntPoint MaxCoord(INT32_MIN, INT32_MIN);
164 Объявляет — FString OutFileImportPattern;
165 Объявляет — FString FilePathPattern;
166 Объявляет — TArray<FString> OutFilesToImport;
169 Если (!bSingleFile)
171   Если (FLandscapeImportHelper::ExtractCoordinates(FPaths::GetBaseFilename(FilePath), OutCoord, OutFileImportPattern))
173     Записывает в FilePathPattern значение FPaths::GetPath(FilePath) / OutFileImportPattern
175   Иначе
177     Записывает в FilePathPattern значение FPaths::GetBaseFilename(FilePath, false)
180   Вызывает FLandscapeImportHelper::GetMatchingFiles(FilePathPattern, OutFilesToImport)
181   Если (OutFilesToImport.IsEmpty())
183     Возвращает ELandscapeImportResult::Error
186   Если (OutFilesToImport.Contains(FilePath))
189     Если (OutFilesToImport.Num() > 1)
191       Записывает в OutMessage значение FText::Format(LOCTEXT("Import_AmbiguousImportFile", "Ambiguous import files found :\nThere's a single '{0}.{3}' file and {1} {1}|plural(one=file,other=files) whose {1}|plural(one=name,other=names) {1}|plural(one=matches,other=match) the proper input pattern (ex: '{2}_x0_y0.{3}').\nPlease rename the single file."), FText::FromString(FPaths::GetBaseFilename(FilePath)), OutFilesToImport.Num() - 1, FText::FromString(FPaths::GetBaseFilename(FilePathPattern)), FText::FromString(FPaths::GetExtension(FilePath)))
194       Возвращает ELandscapeImportResult::Error
196     Иначе
199       Вызывает check(OutFilesToImport.Num() == 1)
200       Записывает в bSingleFile значение true
204 Иначе
206   Вызывает OutFilesToImport.Add(FilePath)
209 Объявляет — TArray<FLandscapeFileResolution> ImportResolutions;
211 Объявляет — ILandscapeEditorModule& LandscapeEditorModule = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor");
212 Объявляет — const ILandscapeFileFormat<T>* FileFormat = nullptr;
213 Перебор — for (const FString& ImportFilename : OutFilesToImport)
215   Объявляет — const bool bFirst = FileFormat == nullptr;
216   Объявляет — const ILandscapeFileFormat<T>* CurrentFileFormat = LandscapeEditorModule.GetFormatByExtension<T>(*FPaths::GetExtension(ImportFilename, true));
217   Если (FileFormat != nullptr && FileFormat != CurrentFileFormat)
219     Записывает в OutMessage значение LOCTEXT("Import_MismatchFileType", "Not all files have the same file type")
220     Возвращает ELandscapeImportResult::Error
222   Записывает в FileFormat значение CurrentFileFormat
224   Если (FileFormat)
226     Объявляет — FLandscapeFileInfo FileInfo = FileFormat->Validate(*ImportFilename);
227     Если (FileInfo.ResultCode == ELandscapeImportResult::Error)
229       Записывает в OutMessage значение FileInfo.ErrorMessage
230       Возвращает FileInfo.ResultCode
233     Объявляет — FString OutLocalFileImportPattern;
234     Если (!bSingleFile && !FLandscapeImportHelper::ExtractCoordinates(FPaths::GetBaseFilename(ImportFilename), OutCoord, OutLocalFileImportPattern))
236       Записывает в OutMessage значение FText::Format(LOCTEXT("Import_InvalidFilename", "File '{0}' doesn't have the proper pattern(ex: '{1}_x0_y0.{2})'"),FText::FromString(FPaths::GetBaseFilename(ImportFilename)), FText::FromString(OutFileImportPattern), FText::FromString(FPaths::GetExtension(FilePath)))
237       Возвращает ELandscapeImportResult::Error
239     Записывает в MinCoord.X значение FMath::Min(OutCoord.X, MinCoord.X)
240     Записывает в MinCoord.Y значение FMath::Min(OutCoord.Y, MinCoord.Y)
241     Записывает в MaxCoord.X значение FMath::Max(OutCoord.X, MaxCoord.X)
242     Записывает в MaxCoord.Y значение FMath::Max(OutCoord.Y, MaxCoord.Y)
244     Объявляет — FLandscapeImportFileDescriptor FileDescriptor(ImportFilename, OutCoord);
245     Вызывает OutImportDescriptor.FileDescriptors.Add(FileDescriptor)
247     Если (bFirst)
250       Записывает в OutImportDescriptor.FileResolutions значение MoveTemp(FileInfo.PossibleResolutions)
252       Если (FileInfo.DataScale.IsSet())
254         Записывает в OutImportDescriptor.Scale значение FileInfo.DataScale.GetValue()
255         Обновляет OutImportDescriptor.Scale.Z операцией *= с LANDSCAPE_INV_ZSCALE
258     Иначе
260       Если (OutImportDescriptor.FileResolutions != FileInfo.PossibleResolutions)
262         Записывает в OutMessage значение LOCTEXT("Import_MismatchResolution", "Not all files have the same resolution")
263         Возвращает ELandscapeImportResult::Error
265       Иначе
265         Если (FileInfo.DataScale.IsSet())
267           Объявляет — FVector CurrentScale = FileInfo.DataScale.GetValue();
268           Обновляет CurrentScale.Z операцией *= с LANDSCAPE_INV_ZSCALE
270           Если (!OutImportDescriptor.Scale.Equals(CurrentScale))
272             Записывает в OutMessage значение LOCTEXT("Import_MismatchScale", "Not all files have the same data scale")
273             Возвращает ELandscapeImportResult::Error
278   Иначе
280     Записывает в OutMessage значение LOCTEXT("Import_UnknownFileType", "File type not recognized")
281     Возвращает ELandscapeImportResult::Error
285 Вызывает check(OutImportDescriptor.FileDescriptors.Num())
287 Перебор — for (FLandscapeImportFileDescriptor& FileDescriptor : OutImportDescriptor.FileDescriptors)
289   Обновляет FileDescriptor.Coord операцией -= с MinCoord
291 Обновляет MaxCoord операцией -= с MinCoord
294 Если (bFlipYAxis)
296   Перебор — for (FLandscapeImportFileDescriptor& FileDescriptor : OutImportDescriptor.FileDescriptors)
298     Записывает в FileDescriptor.Coord.Y значение MaxCoord.Y - FileDescriptor.Coord.Y
303 Перебор — for (const FLandscapeFileResolution& Resolution : OutImportDescriptor.FileResolutions)
305   Вызывает OutImportDescriptor.ImportResolutions.Add(FLandscapeImportResolution((MaxCoord.X+1)*Resolution.Width, (MaxCoord.Y+1)*Resolution.Height))
308 Возвращает ELandscapeImportResult::Success
```

<a id="sym-1051014"></a>

## TransformImportDataCopySubregion

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 316 · function

```
void TransformImportDataCopySubregion(TConstArrayView<T> InData,TArray<T> & OutData,FIntRect InSrcRegion,int32 InSrcDataPitch,FIntPoint InDestOffset,FIntPoint InDestSize)
```

AST · строки 316–358

```
318 Объявляет — FIntRect DestTotalRegion(0, 0, InDestSize.X, InDestSize.Y);
319 Объявляет — FIntRect DestRegion(InDestOffset, InDestOffset + InSrcRegion.Size());
320 Вызывает DestRegion.Clip(DestTotalRegion)
321 Объявляет — FIntPoint SrcOffsetAdjustment = DestRegion.Min - InDestOffset + InSrcRegion.Min;
322 Объявляет — int32 DestDataPitch = InDestSize.X;
323 Объявляет — int32 DestDataSize = InDestSize.X * InDestSize.Y;
326 Вызывает check(InDestSize.X > 0 && InDestSize.Y > 0)
327 Вызывает OutData.Empty(DestDataSize)
328 Вызывает OutData.AddZeroed(DestDataSize)
330 Если (DestRegion.Area() <= 0)
332   Завершает вызов без значения
335 Вызывает check(InSrcRegion.Min.X >= 0 && InSrcRegion.Min.Y >= 0)
336 Вызывает check(InSrcRegion.Max.X <= InSrcDataPitch)
337 Вызывает check(InData.Num() >= ((InSrcRegion.Max.Y - 1) * InSrcDataPitch) + InSrcRegion.Max.X)
338 Вызывает check(DestDataSize >= ((DestRegion.Max.Y - 1) * DestDataPitch) + DestRegion.Max.X)
341 Объявляет — const int32 XEnd = DestRegion.Width();
342 Объявляет — const int32 YEnd = DestRegion.Height();
344 Цикл — for (int32 Y = 0; Y < YEnd; ++Y)
346   Цикл — for (int32 X = 0; X < XEnd; ++X)
348     Объявляет — FIntPoint CopyCoords = FIntPoint(X, Y);
349     Объявляет — FIntPoint SrcCoords = CopyCoords + SrcOffsetAdjustment;
350     Объявляет — FIntPoint DestCoords = CopyCoords + DestRegion.Min;
352     Объявляет — const int32 SrcIndex = SrcCoords.X + SrcCoords.Y * InSrcDataPitch;
353     Объявляет — const int32 DstIndex = DestCoords.X + DestCoords.Y * DestDataPitch;
355     Записывает в OutData[DstIndex] значение InData[SrcIndex]
```

<a id="sym-1051015"></a>

## TransformImportDataInternal

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 361 · function

```
void TransformImportDataInternal(const TArray<T> & InData,TArray<T> & OutData,const FLandscapeImportResolution & CurrentResolution,const FLandscapeImportResolution & RequiredResolution,ELandscapeImportTransformType TransformType,FIntPoint Offset)
```

AST · строки 361–400

```
364 Вызывает check(InData.Num() == CurrentResolution.Width * CurrentResolution.Height)
365 Если (TransformType == ELandscapeImportTransformType::Resample)
367   Объявляет — const FIntRect SrcRegion(0, 0, CurrentResolution.Width - 1, CurrentResolution.Height - 1);
368   Объявляет — const FIntRect DestRegion(0, 0, RequiredResolution.Width - 1, RequiredResolution.Height - 1);
369   Вызывает FLandscapeConfigHelper::ResampleData<T>(InData, OutData, SrcRegion, DestRegion)
371 Иначе
371   Если (TransformType == ELandscapeImportTransformType::ExpandCentered || TransformType == ELandscapeImportTransformType::ExpandOffset)
373     Объявляет — int32 OffsetX = 0;
374     Объявляет — int32 OffsetY = 0;
375     Если (TransformType == ELandscapeImportTransformType::ExpandCentered)
377       Записывает в OffsetX значение (int32)(RequiredResolution.Width - CurrentResolution.Width) / 2
378       Записывает в OffsetY значение (int32)(RequiredResolution.Height - CurrentResolution.Height) / 2
380     Иначе
380       Если (TransformType == ELandscapeImportTransformType::ExpandOffset)
382         Записывает в OffsetX значение Offset.X
383         Записывает в OffsetY значение Offset.Y
386     Объявляет — const FIntRect SrcRegion(0, 0, CurrentResolution.Width - 1, CurrentResolution.Height - 1);
387     Объявляет — const FIntRect DestRegion(-OffsetX, -OffsetY, RequiredResolution.Width - OffsetX - 1, RequiredResolution.Height - OffsetY - 1);
388     Вызывает FLandscapeConfigHelper::ExpandData<T>(InData, OutData, SrcRegion, DestRegion, OffsetX != 0 || OffsetY != 0)
390   Иначе
390     Если (TransformType == ELandscapeImportTransformType::Subregion)
392       Объявляет — const FIntRect SrcRegion(0, 0, CurrentResolution.Width, CurrentResolution.Height);
393       Объявляет — const FIntPoint DestSize(RequiredResolution.Width, RequiredResolution.Height);
394       Вызывает TransformImportDataCopySubregion<T>(InData, OutData, SrcRegion, CurrentResolution.Width, Offset, DestSize)
396     Иначе
398       Записывает в OutData значение InData
```

<a id="sym-1051016"></a>

## FLandscapeImportHelper::GetHeightmapImportDescriptor

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 402 · function

```
ELandscapeImportResult FLandscapeImportHelper::GetHeightmapImportDescriptor(const FString & FilePath,bool bSingleFile,bool bFlipYAxis,FLandscapeImportDescriptor & OutImportDescriptor,FText & OutMessage)
```

AST · строки 402–405

```
404 Возвращает GetImportDescriptorInternal<uint16>(FilePath, bSingleFile, bFlipYAxis, NAME_None, OutImportDescriptor, OutMessage)
```

<a id="sym-1051017"></a>

## FLandscapeImportHelper::GetWeightmapImportDescriptor

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 407 · function

```
ELandscapeImportResult FLandscapeImportHelper::GetWeightmapImportDescriptor(const FString & FilePath,bool bSingleFile,bool bFlipYAxis,FName LayerName,FLandscapeImportDescriptor & OutImportDescriptor,FText & OutMessage)
```

AST · строки 407–410

```
409 Возвращает GetImportDescriptorInternal<uint8>(FilePath, bSingleFile, bFlipYAxis, LayerName, OutImportDescriptor, OutMessage)
```

<a id="sym-1051018"></a>

## FLandscapeImportHelper::GetHeightmapImportData

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 412 · function

```
ELandscapeImportResult FLandscapeImportHelper::GetHeightmapImportData(const FLandscapeImportDescriptor & ImportDescriptor,int32 DescriptorIndex,TArray<uint16> & OutData,FText & OutMessage)
```

AST · строки 412–415

```
414 Возвращает GetImportDataInternal<uint16>(ImportDescriptor, DescriptorIndex, NAME_None, static_cast<uint16>(LandscapeDataAccess::MidValue), OutData, OutMessage)
```

<a id="sym-1051019"></a>

## FLandscapeImportHelper::GetWeightmapImportData

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 417 · function

```
ELandscapeImportResult FLandscapeImportHelper::GetWeightmapImportData(const FLandscapeImportDescriptor & ImportDescriptor,int32 DescriptorIndex,FName LayerName,TArray<uint8> & OutData,FText & OutMessage)
```

AST · строки 417–420

```
419 Возвращает GetImportDataInternal<uint8>(ImportDescriptor, DescriptorIndex, LayerName, 0, OutData, OutMessage)
```

<a id="sym-1051020"></a>

## FLandscapeImportHelper::TransformWeightmapImportData

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 422 · function

```
void FLandscapeImportHelper::TransformWeightmapImportData(const TArray<uint8> & InData,TArray<uint8> & OutData,const FLandscapeImportResolution & CurrentResolution,const FLandscapeImportResolution & RequiredResolution,ELandscapeImportTransformType TransformType,FIntPoint Offset)
```

AST · строки 422–425

```
424 Вызывает TransformImportDataInternal<uint8>(InData, OutData, CurrentResolution, RequiredResolution, TransformType, Offset)
```

<a id="sym-1051021"></a>

## FLandscapeImportHelper::TransformHeightmapImportData

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 427 · function

```
void FLandscapeImportHelper::TransformHeightmapImportData(const TArray<uint16> & InData,TArray<uint16> & OutData,const FLandscapeImportResolution & CurrentResolution,const FLandscapeImportResolution & RequiredResolution,ELandscapeImportTransformType TransformType,FIntPoint Offset)
```

AST · строки 427–430

```
429 Вызывает TransformImportDataInternal<uint16>(InData, OutData, CurrentResolution, RequiredResolution, TransformType, Offset)
```

<a id="sym-1051022"></a>

## FLandscapeImportHelper::ChooseBestComponentSizeForImport

Source/Editor/LandscapeEditor/Private/LandscapeImportHelper.cpp, строка 432 · function

```
void FLandscapeImportHelper::ChooseBestComponentSizeForImport(int32 Width,int32 Height,int32 & InOutQuadsPerSection,int32 & InOutSectionsPerComponent,FIntPoint & OutComponentCount)
```

AST · строки 432–520

```
434 Объявляет — bool bValidSubsectionSizeParam = false;
435 Объявляет — bool bValidQuadsPerSectionParam = false;
436 Вызывает check(Width > 0 && Height > 0)
438 Объявляет — const int32 MaxComponents = LandscapeEditorUtils::GetMaxSizeInComponents();
439 Объявляет — bool bFoundMatch = false;
441 Цикл — for (int32 SectionSizesIdx = UE_ARRAY_COUNT(FLandscapeConfig::SubsectionSizeQuadsValues) - 1; SectionSizesIdx >= 0; SectionSizesIdx--)
443   Цикл — for (int32 NumSectionsIdx = 0; NumSectionsIdx < UE_ARRAY_COUNT(FLandscapeConfig::NumSectionValues); NumSectionsIdx++)
445     Объявляет — int32 ss = FLandscapeConfig::SubsectionSizeQuadsValues[SectionSizesIdx];
446     Объявляет — int32 ns = FLandscapeConfig::NumSectionValues[NumSectionsIdx];
449     Обновляет bValidSubsectionSizeParam операцией |= с (InOutSectionsPerComponent == ns)
450     Обновляет bValidQuadsPerSectionParam операцией |= с (InOutQuadsPerSection == ss)
452     Если (((Width - 1) % (ss * ns)) == 0 && ((Width - 1) / (ss * ns)) <= MaxComponents && ((Height - 1) % (ss * ns)) == 0 && ((Height - 1) / (ss * ns)) <= MaxComponents)
455       Записывает в bFoundMatch значение true
456       Записывает в InOutQuadsPerSection значение ss
457       Записывает в InOutSectionsPerComponent значение ns
458       Записывает в OutComponentCount.X значение (Width - 1) / (ss * ns)
459       Записывает в OutComponentCount.Y значение (Height - 1) / (ss * ns)
460       Выходит из ближайшего цикла или switch — break;
463   Если (bFoundMatch)
465     Выходит из ближайшего цикла или switch — break;
469 Если (!bFoundMatch)
471   Если (!bValidSubsectionSizeParam)
473     Записывает в InOutSectionsPerComponent значение FLandscapeConfig::NumSectionValues[0]
476   Если (!bValidQuadsPerSectionParam)
478     Записывает в InOutQuadsPerSection значение FLandscapeConfig::SubsectionSizeQuadsValues[0]
482   Объявляет — const int32 CurrentSectionSize = InOutQuadsPerSection;
483   Объявляет — const int32 CurrentNumSections = InOutSectionsPerComponent;
484   Цикл — for (int32 SectionSizesIdx = 0; SectionSizesIdx < UE_ARRAY_COUNT(FLandscapeConfig::SubsectionSizeQuadsValues); SectionSizesIdx++)
486     Если (FLandscapeConfig::SubsectionSizeQuadsValues[SectionSizesIdx] < CurrentSectionSize)
488       Переходит к следующей итерации — continue;
491     Объявляет — const int32 ComponentsX = FMath::DivideAndRoundUp((Width - 1), FLandscapeConfig::SubsectionSizeQuadsValues[SectionSizesIdx] * CurrentNumSections);
492     Объявляет — const int32 ComponentsY = FMath::DivideAndRoundUp((Height - 1), FLandscapeConfig::SubsectionSizeQuadsValues[SectionSizesIdx] * CurrentNumSections);
493     Если (ComponentsX <= 32 && ComponentsY <= 32)
495       Записывает в bFoundMatch значение true
496       Записывает в InOutQuadsPerSection значение FLandscapeConfig::SubsectionSizeQuadsValues[SectionSizesIdx]
497       Записывает в OutComponentCount.X значение ComponentsX
498       Записывает в OutComponentCount.Y значение ComponentsY
499       Выходит из ближайшего цикла или switch — break;
504 Если (!bFoundMatch)
507   Объявляет — const int32 MaxSectionSize = FLandscapeConfig::SubsectionSizeQuadsValues[UE_ARRAY_COUNT(FLandscapeConfig::SubsectionSizeQuadsValues) - 1];
508   Объявляет — const int32 MaxNumSubSections = FLandscapeConfig::NumSectionValues[UE_ARRAY_COUNT(FLandscapeConfig::NumSectionValues) - 1];
509   Объявляет — const int32 ComponentsX = FMath::DivideAndRoundUp((Width - 1), MaxSectionSize * MaxNumSubSections);
510   Объявляет — const int32 ComponentsY = FMath::DivideAndRoundUp((Height - 1), MaxSectionSize * MaxNumSubSections);
512   Записывает в bFoundMatch значение true
513   Записывает в InOutQuadsPerSection значение MaxSectionSize
514   Записывает в InOutSectionsPerComponent значение MaxNumSubSections
515   Записывает в OutComponentCount.X значение ComponentsX
516   Записывает в OutComponentCount.Y значение ComponentsY
519 Вызывает check(bFoundMatch)
```

<a id="sym-1051023"></a>

## FLandscapeProxyUIDetails::FLandscapeProxyUIDetails

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 58 · function

```
FLandscapeProxyUIDetails::FLandscapeProxyUIDetails()
```

AST · строки 58–80

```
61 Объявляет — auto PositionPrecisionValueToDisplayString = [](int32 Value) { if(Value <= 0) { return FString::Printf(TEXT("%dcm"), 1 << (-Value)); } else { const float fValue = static_cast<float>(FMath::Exp2((double)-Value)); return FString::Printf(TEXT("1/%dcm (%.3gcm)"), 1 << Value, fValue); } };
74 Цикл — for (int32 i = MinNanitePrecision; i <= MaxNanitePrecision; i++)
76   Объявляет — TSharedPtr<FString> Option = MakeShared<FString>(PositionPrecisionValueToDisplayString(i));
78   Вызывает PositionPrecisionOptions.Add(Option)
```

<a id="sym-1051024"></a>

## FLandscapeProxyUIDetails::FLandscapeProxyUIDetails::__anon2ccc91880102

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 62 · function

```
FLandscapeProxyUIDetails::FLandscapeProxyUIDetails::__anon2ccc91880102(int32 Value)
```

Лямбда AST · строки 62–72

```
61 Захват лямбды — []
63 Если (Value <= 0)
65   Возвращает FString::Printf(TEXT("%dcm"), 1 << (-Value))
67 Иначе
69   Объявляет — const float fValue = static_cast<float>(FMath::Exp2((double)-Value));
70   Возвращает FString::Printf(TEXT("1/%dcm (%.3gcm)"), 1 << Value, fValue)
```

<a id="sym-1051025"></a>

## FLandscapeProxyUIDetails::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 82 · function

```
TSharedRef<IDetailCustomization> FLandscapeProxyUIDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FLandscapeProxyUIDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает MakeShareable( new FLandscapeProxyUIDetails)
```

<a id="sym-1051026"></a>

## FLandscapeProxyUIDetails::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 87 · function

```
void FLandscapeProxyUIDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 87–517

```
89 Записывает в DetailLayoutBuilder значение &DetailBuilder
91 Объявляет — TArray<TWeakObjectPtr<UObject>> EditingObjects;
92 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditingObjects)
94 Объявляет — auto GenerateTextWidget = [](const FText& InText, bool bInBold = false) -> TSharedRef<SWidget> { return SNew(STextBlock) .Font(bInBold? IDetailLayoutBuilder::GetDetailFontBold() : IDetailLayoutBuilder::GetDetailFont()) .Text(InText); };
101 Объявляет — TArray<TWeakObjectPtr<ALandscapeProxy>> EditingProxies;
102 Вызывает Algo::Transform(EditingObjects, EditingProxies, [](TWeakObjectPtr<UObject> InObject) { return TWeakObjectPtr<ALandscapeProxy>(Cast<ALandscapeProxy>(InObject.Get())); })
104 Объявляет — TArray<TWeakObjectPtr<ALandscape>> LandscapeActors;
105 Объявляет — TArray<TWeakObjectPtr<ALandscapeStreamingProxy>> EditingStreamingProxies;
106 Перебор — for (TWeakObjectPtr<ALandscapeProxy> EditingProxy : EditingProxies)
108   Если (EditingProxy.IsValid())
110     Если (ALandscape* LandscapeActor = EditingProxy->GetLandscapeActor())
112       Вызывает LandscapeActors.AddUnique(LandscapeActor)
115     Если (ALandscapeStreamingProxy* LandscapeStreamingProxy = Cast<ALandscapeStreamingProxy>(EditingProxy.Get()))
117       Вызывает EditingStreamingProxies.Add(LandscapeStreamingProxy)
122 Объявляет — ALandscapeStreamingProxy* LandscapeStreamingProxy = EditingStreamingProxies.IsEmpty() ? nullptr : EditingStreamingProxies[0].Get();
125 Объявляет — const bool bShouldDisplayWorldPartitionProperties = Algo::AnyOf(EditingProxies, [](const TWeakObjectPtr<ALandscapeProxy> InProxy) { UWorld* World = InProxy.IsValid() ? InProxy->GetTypedOuter<UWorld>() : nullptr; return UWorld::IsPartitionedWorld(World); });
131 Если (!bShouldDisplayWorldPartitionProperties)
133   Вызывает DetailBuilder.HideProperty(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ALandscape, bAreNewLandscapeActorsSpatiallyLoaded), ALandscape::StaticClass()))
136 Если (LandscapeActors.Num() == 1)
138   Объявляет — TWeakObjectPtr<ALandscape> LandscapeActor = LandscapeActors[0];
139   Если (ULandscapeInfo* LandscapeInfo = LandscapeActor->GetLandscapeInfo())
141     Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory("Information", FText::GetEmpty(), ECategoryPriority::Important);
143     Объявляет — FText CreateRVTVolumesTooltip = LOCTEXT("Button_CreateVolumes_Tooltip", "Create volumes for the selected Runtime Virtual Textures.");
145     Объявляет — FText RowDisplayText = LOCTEXT("LandscapeComponentResolution", "Component Resolution (Verts)");
146     Операция — CategoryBuilder.AddCustomRow(RowDisplayText) .RowTag(TEXT("LandscapeComponentResolution")) .NameContent() [ GenerateTextWidget(RowDisplayText) ] .ValueContent() [ GenerateTextWidget(FText::Format(LOCTEXT("LandscapeComponentResolutionValue", "{0} x {0}"), LandscapeActor->ComponentSizeQuads+1), true) // Verts ]
157     Записывает в RowDisplayText значение LOCTEXT("LandscapeComponentCount", "Component Count")
158     Объявляет — int32 NumComponents = LandscapeActor->LandscapeComponents.Num();
160     Если (!EditingStreamingProxies.IsEmpty())
162       Записывает в NumComponents значение EditingStreamingProxies[0]->LandscapeComponents.Num()
163       Если (Algo::AnyOf(EditingStreamingProxies, [NumComponents](const TWeakObjectPtr<ALandscapeStreamingProxy> InStreamingProxy) { return InStreamingProxy.Get()->LandscapeComponents.Num() != NumComponents; }))
165         Записывает в NumComponents значение -1
168     Операция — CategoryBuilder.AddCustomRow(RowDisplayText) .RowTag(TEXT("LandscapeComponentCount")) .NameContent() [ GenerateTextWidget(RowDisplayText) ] .ValueContent() [ GenerateTextWidget((NumComponents == -1) ? LOCTEXT("MultipleValues", "Multiple Values") : FText::Format(LOCTEXT("LandscapeComponentCountValue", "{0}"), NumComponents), true) ]
179     Записывает в RowDisplayText значение LOCTEXT("LandscapeComponentSubsections", "Component Subsections")
180     Операция — CategoryBuilder.AddCustomRow(RowDisplayText) .RowTag(TEXT("LandscapeComponentSubsections")) .NameContent() [ GenerateTextWidget(RowDisplayText) ] .ValueContent() [ GenerateTextWidget(FText::Format(LOCTEXT("LandscapeComponentSubSectionsValue", "{0} x {0}"), LandscapeActor->NumSubsections), true) ]
191     Объявляет — FIntRect Rect = LandscapeActor->GetBoundingRect();
192     Объявляет — FIntPoint Size = Rect.Size();
193     Записывает в RowDisplayText значение LOCTEXT("LandscapeResolution", "Resolution (Verts)")
194     Операция — CategoryBuilder.AddCustomRow(RowDisplayText) .RowTag(TEXT("LandscapeResolution")) .NameContent() [ GenerateTextWidget(RowDisplayText) ] .ValueContent() [ GenerateTextWidget(FText::Format(LOCTEXT("LandscapeResolutionValue", "{0} x {1}"), Size.X+1, Size.Y+1), true) ]
205     Объявляет — int32 LandscapeCount = LandscapeInfo->GetSortedStreamingProxies().Num() + (LandscapeInfo->LandscapeActor.Get() ? 1 : 0);
206     Записывает в RowDisplayText значение LOCTEXT("LandscapeCount", "Landscape Proxy Count")
207     Операция — CategoryBuilder.AddCustomRow(RowDisplayText) .RowTag(TEXT("LandscapeCount")) .NameContent() [ GenerateTextWidget(RowDisplayText) ] .ValueContent() [ GenerateTextWidget(FText::Format(LOCTEXT("LandscapeProxyCountValue", "{0}"), LandscapeCount), true) ]
218     Объявляет — int32 TotalComponentCount = LandscapeInfo->XYtoComponentMap.Num();
219     Записывает в RowDisplayText значение LOCTEXT("TotalLandscapeComponentCount", "Total Component Count")
220     Операция — CategoryBuilder.AddCustomRow(RowDisplayText) .RowTag(TEXT("TotalLandscapeComponentCount")) .NameContent() [ GenerateTextWidget(RowDisplayText) ] .ValueContent() [ GenerateTextWidget(FText::Format(LOCTEXT("TotalLandscapeComponentCountValue", "{0}"), TotalComponentCount), true) ]
231     Вызывает LandscapeInfo->GetLandscapeExtent(Rect.Min.X, Rect.Min.Y, Rect.Max.X, Rect.Max.Y)
232     Записывает в Size значение Rect.Size()
233     Записывает в RowDisplayText значение LOCTEXT("LandscapeOverallResolution", "Overall Resolution (Verts)")
234     Операция — CategoryBuilder.AddCustomRow(RowDisplayText) .RowTag(TEXT("LandscapeOverallResolution")) .NameContent() [ GenerateTextWidget(RowDisplayText) ] .ValueContent() [ GenerateTextWidget(FText::Format(LOCTEXT("LandscapeOverallResolutionValue", "{0} x {1}"), Size.X + 1, Size.Y + 1), true) ]
246     Объявляет — TSharedRef<IPropertyHandle> CreateVolumePropertyHandle = DetailBuilder.GetProperty(TEXT("bSetCreateRuntimeVirtualTextureVolumes"));
247     Операция — DetailBuilder.EditDefaultProperty(CreateVolumePropertyHandle)->CustomWidget() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("Button_CreateVolumes", "Create Volumes")) .ToolTipText(CreateRVTVolumesTooltip) ] .ValueContent() .MinDesiredWidth(125.f) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ContentPadding(2.f) .Text(LOCTEXT("Button_CreateVolumes", "Create Volumes")) .OnClicked_Lambda([LandscapeActor, this]() { return CreateRuntimeVirtualTextureVolume(LandscapeActor.Get()); }) .IsEnabled_Lambda([LandscapeActor, this]() { return IsCreateRuntimeVirtualTextureVolumeEnabled(LandscapeActor.Get()); }) .ToolTipText_Lambda([LandscapeActor, this, CreateRVTVolumesTooltip]() { return IsCreateRuntimeVirtualTextureVolumeEnabled(LandscapeActor.Get()) ? CreateRVTVolumesTooltip : LOCTEXT("Button_CreateVolumes_Tooltip_Invalid", "No Runtime Virtual Textures found in the world."); }) ]
274   Объявляет — TSharedRef<IPropertyHandle> NanitePositionPrecisionHandle = DetailBuilder.GetProperty(TEXT("NanitePositionPrecision"));
275   Объявляет — IDetailPropertyRow* DetailRow = DetailBuilder.EditDefaultProperty(NanitePositionPrecisionHandle);
279   Если (LandscapeStreamingProxy->IsPropertyInherited(NanitePositionPrecisionHandle->GetProperty()))
281     Если (LandscapeStreamingProxy != nullptr)
283       Если (DetailRow != nullptr)
286         Объявляет — FText ToolTipText = NanitePositionPrecisionHandle->GetToolTipText();
287         Вызывает DetailRow->ToolTip(FText::Format(LOCTEXT("InheritedProperty", "{0} This property is inherited from the parent Landscape proxy."), ToolTipText))
290         Вызывает DetailRow->IsEnabled(false)
295   Объявляет — auto GetPositionPrecision = [MinNanitePrecision = this->MinNanitePrecision, &PositionOptions = this->PositionPrecisionOptions, LandscapeActor]() { return PositionOptions[LandscapeActor->GetNanitePositionPrecision() - MinNanitePrecision] ; };
300   Объявляет — auto SetPositionPrecision = [NanitePositionPrecisionHandle, MinNanitePrecision = this->MinNanitePrecision, &PositionOptions = this->PositionPrecisionOptions, LandscapeActor](TSharedPtr<FString> NewValue, ESelectInfo::Type SelectInfo) { if (!LandscapeActor.IsValid()) { return; } if (const int32 Index = PositionOptions.Find(NewValue); Index != INDEX_NONE) { NanitePositionPrecisionHandle->SetValue(Index + MinNanitePrecision); } };
313   Операция — DetailRow->CustomWidget() .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("LandscapeNanitePositionPrecision", "Nanite Position Precision")) .ToolTipText(LOCTEXT("LandscapeNanitePositionPrecisionTooltip", "Precision of Nanite vertex positions in World Space.")) ] .ValueContent() .VAlign(VAlign_Center) [ SNew(STextComboBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .OptionsSource(&PositionPrecisionOptions) .InitiallySelectedItem(GetPositionPrecision()) .OnSelectionChanged_Lambda(SetPositionPrecision) ]
333 Если (!EditingProxies.IsEmpty())
335   Объявляет — auto BuildNaniteData = [EditingProxies](UE::Landscape::EBuildFlags InBuildFlags) -> FReply { TArray<ALandscapeProxy*> ProxiesToBuild; Algo::TransformIf(EditingProxies, ProxiesToBuild, [](const TWeakObjectPtr<ALandscapeProxy>& InProxy) { return InProxy.IsValid(); }, [](const TWeakObjectPtr<ALandscapeProxy>& InProxy) { return InProxy.Get(); }); if (ProxiesToBuild.IsEmpty()) { return FReply::Unhandled(); } if (UWorld* World = ProxiesToBuild[0]->GetWorld()) { if (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>()) { LandscapeSubsystem->BuildNanite(InBuildFlags, MakeArrayView(ProxiesToBuild)); } } return FReply::Handled(); };
355   Объявляет — auto GetNumProxiesNeedingRebuild = [EditingProxies](UE::Landscape::EBuildFlags InBuildFlags) -> int32 { const bool bForceRebuild = EnumHasAnyFlags(InBuildFlags, UE::Landscape::EBuildFlags::ForceRebuild); TSet<TWeakObjectPtr<ALandscapeProxy>> ProxiesToBuild; for (TWeakObjectPtr<ALandscapeProxy> EditingProxy : EditingProxies) { if (EditingProxy.IsValid()) { ProxiesToBuild.Add(EditingProxy); // Build all streaming proxies in the case of a ALandscape : if (ALandscape* Landscape = Cast<ALandscape>(EditingProxy.Get())) { ULandscapeInfo* LandscapeInfo = Landscape->GetLandscapeInfo(); if (LandscapeInfo != nullptr) { Algo::Transform(LandscapeInfo->GetSortedStreamingProxies(), ProxiesToBuild, [](const TWeakObjectPtr<ALandscapeStreamingProxy>& InStreamingProxy) { return InStreamingProxy; }); } } } } return static_cast<int32>(Algo::CountIf(ProxiesToBuild, [bForceRebuild](TWeakObjectPtr<ALandscapeProxy> InProxy) { return (InProxy.IsValid() && (bForceRebuild || !InProxy->IsNaniteMeshUpToDate())); })); };
379   Объявляет — auto HasAtLeastOneNaniteLandscape = [LandscapeActors]() -> bool { return Algo::FindByPredicate(LandscapeActors, [](TWeakObjectPtr<ALandscape> InLandscape) { return (InLandscape.IsValid() && InLandscape->IsNaniteEnabled()); }) != nullptr; };
384   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory("Nanite", FText::GetEmpty(), ECategoryPriority::Default);
385   Операция — CategoryBuilder.AddCustomRow(FText::FromString(TEXT("Rebuild Nanite Data"))) .RowTag("RebuildNaniteData") [ SNew(SHorizontalBox) .IsEnabled_Lambda([HasAtLeastOneNaniteLandscape] { return HasAtLeastOneNaniteLandscape(); }) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .Text(LOCTEXT("BuildNaniteData", "Build Data")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText_Lambda([GetNumProxiesNeedingRebuild]() { return FText::Format(LOCTEXT("BuildNaniteDataTooltip", "Builds the Nanite mesh representation from the Landscape data if it's not up to date ({0} {0}|plural(one=actors, other=actors) to build)"), GetNumProxiesNeedingRebuild(UE::Landscape::EBuildFlags::None)); }) .OnClicked_Lambda([BuildNaniteData]() { return BuildNaniteData(UE::Landscape::EBuildFlags::WriteFinalLog); }) .IsEnabled_Lambda([GetNumProxiesNeedingRebuild]() { return (GetNumProxiesNeedingRebuild(UE::Landscape::EBuildFlags::None) > 0); }) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .Text(LOCTEXT("RebuildNaniteData", "Rebuild Data")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText_Lambda([GetNumProxiesNeedingRebuild]() { return FText::Format(LOCTEXT("RebuildNaniteDataTooltip", "Rebuilds the Nanite mesh representation from the Landscape data ({0} {0}|plural(one=actors, other=actors) to build)"), GetNumProxiesNeedingRebuild(UE::Landscape::EBuildFlags::ForceRebuild)); }) .OnClicked_Lambda([BuildNaniteData]() { return BuildNaniteData(UE::Landscape::EBuildFlags::WriteFinalLog | UE::Landscape::EBuildFlags::ForceRebuild); }) ] ]
420 Если (LandscapeStreamingProxy != nullptr)
422   Цикл — for (TFieldIterator<FProperty> PropertyIterator(LandscapeStreamingProxy->GetClass()); PropertyIterator; ++PropertyIterator)
424     Объявляет — FProperty* Property = *PropertyIterator;
426     Если (Property == nullptr)
428       Переходит к следующей итерации — continue;
431     Если (LandscapeStreamingProxy->IsPropertyInherited(Property))
433       Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(Property->GetFName());
435       Если (PropertyHandle->IsValidHandle())
437         Объявляет — IDetailPropertyRow* DetailRow = DetailBuilder.EditDefaultProperty(PropertyHandle);
440         Объявляет — FText ToolTipText = PropertyHandle->GetToolTipText();
441         Вызывает DetailRow->ToolTip(FText::Format(LOCTEXT("InheritedProperty", "{0} This property is inherited from the parent Landscape proxy."), ToolTipText))
444         Вызывает DetailRow->IsEnabled(false)
447     Иначе
447       Если (LandscapeStreamingProxy->IsPropertyOverridable(Property))
449         Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(Property->GetFName());
451         Если (PropertyHandle->IsValidHandle())
453           Объявляет — const FText TooltipText = LOCTEXT("OverriddenProperty", "Check this box to override the parent landscape's property.");
454           Объявляет — FName PropertyName = Property->GetFName();
455           Объявляет — IDetailPropertyRow* DetailRow = DetailBuilder.EditDefaultProperty(PropertyHandle);
456           Объявляет — TSharedPtr<SWidget> NameWidget = nullptr;
457           Объявляет — TSharedPtr<SWidget> ValueWidget = nullptr;
459           Вызывает DetailRow->GetDefaultWidgets(NameWidget, ValueWidget)
461           Объявляет — TAttribute<bool> EnabledAttribute = TAttribute<bool>::Create([LandscapeStreamingProxy, PropertyName]() -> bool { return LandscapeStreamingProxy->IsSharedPropertyOverridden(PropertyName); });
466           Операция — DetailRow->CustomWidget(/*bShowChildren = */true) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .ToolTipText(TooltipText) .IsChecked(this, &FLandscapeProxyUIDetails::IsOverriddenPropertyChecked, EditingStreamingProxies, PropertyName) .OnCheckStateChanged(this, &FLandscapeProxyUIDetails::OnCheckStateChanged, EditingStreamingProxies, PropertyName) ] + SHorizontalBox::Slot() .AutoWidth() [ NameWidget->AsShared() ] ] .ValueContent() [ ValueWidget->AsShared() ]
491           Вызывает NameWidget->SetEnabled(EnabledAttribute)
492           Вызывает ValueWidget->SetEnabled(EnabledAttribute)
495           Вызывает DetailRow->OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([EditingStreamingProxies, PropertyName](TSharedPtr<IPropertyHandle> InPropertyHandle) -> bool { return Algo::AnyOf(EditingStreamingProxies, [PropertyName](TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxy) { return StreamingProxy.IsValid() && StreamingProxy->IsSharedPropertyOverridden(PropertyName); }); }), FResetToDefaultHandler::CreateLambda([EditingStreamingProxies, PropertyName](TSharedPtr<IPropertyHandle> InPropertyHandle) { const FScopedTransaction Transaction(LOCTEXT("ResetSetSharedPropertyOverride", "Reset Property Override")); for (const TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxy : EditingStreamingProxies) { if (!StreamingProxy.IsValid()) { continue; } StreamingProxy->SetSharedPropertyOverride(PropertyName, false); } })))
```

<a id="sym-1051027"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880202

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 95 · function

```
TSharedRef<SWidget> FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880202(const FText& InText, bool bInBold = false)
```

Лямбда AST · строки 95–99

```
94 Захват лямбды — []
96 Возвращает SNew(STextBlock) .Font(bInBold? IDetailLayoutBuilder::GetDetailFontBold() : IDetailLayoutBuilder::GetDetailFont()) .Text(InText)
```

<a id="sym-1051028"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880302

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 102 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880302(TWeakObjectPtr<UObject> InObject)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает TWeakObjectPtr<ALandscapeProxy>(Cast<ALandscapeProxy>(InObject.Get()))
```

<a id="sym-1051029"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880402

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 126 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880402(const TWeakObjectPtr<ALandscapeProxy> InProxy)
```

Лямбда AST · строки 126–129

```
125 Захват лямбды — []
127 Объявляет — UWorld* World = InProxy.IsValid() ? InProxy->GetTypedOuter<UWorld>() : nullptr;
128 Возвращает UWorld::IsPartitionedWorld(World)
```

<a id="sym-1051030"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880502

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 163 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880502(const TWeakObjectPtr<ALandscapeStreamingProxy> InStreamingProxy)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [NumComponents]
163 Возвращает InStreamingProxy.Get()->LandscapeComponents.Num() != NumComponents
```

<a id="sym-1051031"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880602

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 263 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880602()
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [LandscapeActor, this]
263 Возвращает CreateRuntimeVirtualTextureVolume(LandscapeActor.Get())
```

<a id="sym-1051032"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880702

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 264 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880702()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [LandscapeActor, this]
264 Возвращает IsCreateRuntimeVirtualTextureVolumeEnabled(LandscapeActor.Get())
```

<a id="sym-1051033"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880802

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 266 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880802()
```

Лямбда AST · строки 266–270

```
265 Захват лямбды — [LandscapeActor, this, CreateRVTVolumesTooltip]
267 Возвращает IsCreateRuntimeVirtualTextureVolumeEnabled(LandscapeActor.Get()) ? CreateRVTVolumesTooltip : LOCTEXT("Button_CreateVolumes_Tooltip_Invalid", "No Runtime Virtual Textures found in the world.")
```

<a id="sym-1051034"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880902

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 296 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880902()
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [MinNanitePrecision = this->MinNanitePrecision, &PositionOptions = this->PositionPrecisionOptions, LandscapeActor]
297 Возвращает PositionOptions[LandscapeActor->GetNanitePositionPrecision() - MinNanitePrecision]
```

<a id="sym-1051035"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880a02

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 301 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880a02(TSharedPtr<FString> NewValue, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 301–311

```
300 Захват лямбды — [NanitePositionPrecisionHandle, MinNanitePrecision = this->MinNanitePrecision, &PositionOptions = this->PositionPrecisionOptions, LandscapeActor]
302 Если (!LandscapeActor.IsValid())
304   Завершает вызов без значения
307 Если (const int32 Index = PositionOptions.Find(NewValue); Index != INDEX_NONE)
309   Вызывает NanitePositionPrecisionHandle->SetValue(Index + MinNanitePrecision)
```

<a id="sym-1051036"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880b02

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 336 · function

```
FReply FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880b02(UE::Landscape::EBuildFlags InBuildFlags)
```

Лямбда AST · строки 336–353

```
335 Захват лямбды — [EditingProxies]
337 Объявляет — TArray<ALandscapeProxy*> ProxiesToBuild;
338 Вызывает Algo::TransformIf(EditingProxies, ProxiesToBuild, [](const TWeakObjectPtr<ALandscapeProxy>& InProxy) { return InProxy.IsValid(); }, [](const TWeakObjectPtr<ALandscapeProxy>& InProxy) { return InProxy.Get(); })
339 Если (ProxiesToBuild.IsEmpty())
341   Возвращает FReply::Unhandled()
344 Если (UWorld* World = ProxiesToBuild[0]->GetWorld())
346   Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
348     Вызывает LandscapeSubsystem->BuildNanite(InBuildFlags, MakeArrayView(ProxiesToBuild))
352 Возвращает FReply::Handled()
```

<a id="sym-1051037"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880b02::__anon2ccc91880c02

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 338 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880b02::__anon2ccc91880c02(const TWeakObjectPtr<ALandscapeProxy>& InProxy)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1051037)

<a id="sym-1051038"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880b02::__anon2ccc91880d02

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 338 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880b02::__anon2ccc91880d02(const TWeakObjectPtr<ALandscapeProxy>& InProxy)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1051038)

<a id="sym-1051039"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880e02

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 356 · function

```
int32 FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880e02(UE::Landscape::EBuildFlags InBuildFlags)
```

Лямбда AST · строки 356–377

```
355 Захват лямбды — [EditingProxies]
357 Объявляет — const bool bForceRebuild = EnumHasAnyFlags(InBuildFlags, UE::Landscape::EBuildFlags::ForceRebuild);
358 Объявляет — TSet<TWeakObjectPtr<ALandscapeProxy>> ProxiesToBuild;
359 Перебор — for (TWeakObjectPtr<ALandscapeProxy> EditingProxy : EditingProxies)
361   Если (EditingProxy.IsValid())
363     Вызывает ProxiesToBuild.Add(EditingProxy)
365     Если (ALandscape* Landscape = Cast<ALandscape>(EditingProxy.Get()))
367       Объявляет — ULandscapeInfo* LandscapeInfo = Landscape->GetLandscapeInfo();
368       Если (LandscapeInfo != nullptr)
370         Вызывает Algo::Transform(LandscapeInfo->GetSortedStreamingProxies(), ProxiesToBuild, [](const TWeakObjectPtr<ALandscapeStreamingProxy>& InStreamingProxy) { return InStreamingProxy; })
376 Возвращает static_cast<int32>(Algo::CountIf(ProxiesToBuild, [bForceRebuild](TWeakObjectPtr<ALandscapeProxy> InProxy) { return (InProxy.IsValid() && (bForceRebuild || !InProxy->IsNaniteMeshUpToDate())); }))
```

<a id="sym-1051040"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880e02::__anon2ccc91880f02

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 370 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880e02::__anon2ccc91880f02(const TWeakObjectPtr<ALandscapeStreamingProxy>& InStreamingProxy)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — []
370 Возвращает InStreamingProxy
```

<a id="sym-1051041"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880e02::__anon2ccc91881002

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 376 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91880e02::__anon2ccc91881002(TWeakObjectPtr<ALandscapeProxy> InProxy)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [bForceRebuild]
376 Возвращает (InProxy.IsValid() && (bForceRebuild || !InProxy->IsNaniteMeshUpToDate()))
```

<a id="sym-1051042"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881102

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 380 · function

```
bool FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881102()
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [LandscapeActors]
381 Возвращает Algo::FindByPredicate(LandscapeActors, [](TWeakObjectPtr<ALandscape> InLandscape) { return (InLandscape.IsValid() && InLandscape->IsNaniteEnabled()); }) != nullptr
```

<a id="sym-1051043"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881102::__anon2ccc91881202

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 381 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881102::__anon2ccc91881202(TWeakObjectPtr<ALandscape> InLandscape)
```

Лямбда AST · строки 381–381

```
381 Захват лямбды — []
381 Возвращает (InLandscape.IsValid() && InLandscape->IsNaniteEnabled())
```

<a id="sym-1051044"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881302

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 389 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881302
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — [HasAtLeastOneNaniteLandscape]
389 Возвращает HasAtLeastOneNaniteLandscape()
```

<a id="sym-1051045"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881402

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 398 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881402()
```

Лямбда AST · строки 398–400

```
397 Захват лямбды — [GetNumProxiesNeedingRebuild]
399 Возвращает FText::Format(LOCTEXT("BuildNaniteDataTooltip", "Builds the Nanite mesh representation from the Landscape data if it's not up to date ({0} {0}|plural(one=actors, other=actors) to build)"), GetNumProxiesNeedingRebuild(UE::Landscape::EBuildFlags::None))
```

<a id="sym-1051046"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881502

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 401 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881502()
```

Лямбда AST · строки 401–401

```
401 Захват лямбды — [BuildNaniteData]
401 Возвращает BuildNaniteData(UE::Landscape::EBuildFlags::WriteFinalLog)
```

<a id="sym-1051047"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881602

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 402 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881602()
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [GetNumProxiesNeedingRebuild]
402 Возвращает (GetNumProxiesNeedingRebuild(UE::Landscape::EBuildFlags::None) > 0)
```

<a id="sym-1051048"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881702

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 412 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881702()
```

Лямбда AST · строки 412–414

```
411 Захват лямбды — [GetNumProxiesNeedingRebuild]
413 Возвращает FText::Format(LOCTEXT("RebuildNaniteDataTooltip", "Rebuilds the Nanite mesh representation from the Landscape data ({0} {0}|plural(one=actors, other=actors) to build)"), GetNumProxiesNeedingRebuild(UE::Landscape::EBuildFlags::ForceRebuild))
```

<a id="sym-1051049"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881802

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 415 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881802()
```

Лямбда AST · строки 415–415

```
415 Захват лямбды — [BuildNaniteData]
415 Возвращает BuildNaniteData(UE::Landscape::EBuildFlags::WriteFinalLog | UE::Landscape::EBuildFlags::ForceRebuild)
```

<a id="sym-1051050"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881902

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 462 · function

```
bool FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881902()
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [LandscapeStreamingProxy, PropertyName]
463 Возвращает LandscapeStreamingProxy->IsSharedPropertyOverridden(PropertyName)
```

<a id="sym-1051051"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881a02

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 497 · function

```
bool FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881a02(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Лямбда AST · строки 497–499

```
496 Захват лямбды — [EditingStreamingProxies, PropertyName]
498 Возвращает Algo::AnyOf(EditingStreamingProxies, [PropertyName](TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxy) { return StreamingProxy.IsValid() && StreamingProxy->IsSharedPropertyOverridden(PropertyName); })
```

<a id="sym-1051052"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881a02::__anon2ccc91881b02

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 498 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881a02::__anon2ccc91881b02(TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxy)
```

Лямбда AST · строки 498–498

```
498 Захват лямбды — [PropertyName]
498 Возвращает StreamingProxy.IsValid() && StreamingProxy->IsSharedPropertyOverridden(PropertyName)
```

<a id="sym-1051053"></a>

## FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881c02

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 501 · function

```
FLandscapeProxyUIDetails::CustomizeDetails::__anon2ccc91881c02(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

Лямбда AST · строки 501–512

```
500 Захват лямбды — [EditingStreamingProxies, PropertyName]
502 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetSetSharedPropertyOverride", "Reset Property Override"));
503 Перебор — for (const TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxy : EditingStreamingProxies)
505   Если (!StreamingProxy.IsValid())
507     Переходит к следующей итерации — continue;
510   Вызывает StreamingProxy->SetSharedPropertyOverride(PropertyName, false)
```

<a id="sym-1051054"></a>

## FLandscapeProxyUIDetails::IsOverriddenPropertyChecked

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 519 · function

```
ECheckBoxState FLandscapeProxyUIDetails::IsOverriddenPropertyChecked(TArray<TWeakObjectPtr<ALandscapeStreamingProxy>> InEditingStreamingProxies,FName InPropertyName) const
```

AST · строки 519–543

```
521 Объявляет — bool bContainsOverriddenProperty = false;
522 Объявляет — bool bContainsDefaultProperty = false;
524 Перебор — for (const TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxy : InEditingStreamingProxies)
526   Если (!StreamingProxy.IsValid())
528     Переходит к следующей итерации — continue;
531   Объявляет — const bool bIsPropertyOverridden = StreamingProxy->IsSharedPropertyOverridden(InPropertyName);
533   Обновляет bContainsOverriddenProperty операцией |= с bIsPropertyOverridden
534   Обновляет bContainsDefaultProperty операцией |= с !bIsPropertyOverridden
537 Если (bContainsOverriddenProperty && bContainsDefaultProperty)
539   Возвращает ECheckBoxState::Undetermined
542 Возвращает bContainsOverriddenProperty ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1051055"></a>

## FLandscapeProxyUIDetails::OnCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 545 · function

```
void FLandscapeProxyUIDetails::OnCheckStateChanged(ECheckBoxState InNewState,TArray<TWeakObjectPtr<ALandscapeStreamingProxy>> InEditingStreamingProxies,FName InPropertyName)
```

AST · строки 545–569

```
547 Если (InNewState == ECheckBoxState::Undetermined)
549   Завершает вызов без значения
552 Объявляет — const bool bChecked = (InNewState == ECheckBoxState::Checked);
554 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSharedPropertyOverride", "Change Property Override"));
556 Перебор — for (const TWeakObjectPtr<ALandscapeStreamingProxy> StreamingProxy : InEditingStreamingProxies)
558   Если (!StreamingProxy.IsValid())
560     Переходит к следующей итерации — continue;
563   Вызывает StreamingProxy->SetSharedPropertyOverride(InPropertyName, bChecked)
566 Вызывает check(DetailLayoutBuilder != nullptr)
568 Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-1051056"></a>

## GetMissingRuntimeVirtualTextureVolumes

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 571 · function

```
void GetMissingRuntimeVirtualTextureVolumes(ALandscape * InLandscapeActor,TArray<URuntimeVirtualTexture * > & OutVirtualTextures)
```

AST · строки 571–598

```
573 Объявляет — UWorld* World = InLandscapeActor != nullptr ? InLandscapeActor->GetWorld() : nullptr;
574 Если (World == nullptr)
576   Завершает вызов без значения
579 Объявляет — TArray<URuntimeVirtualTexture*> FoundVolumes;
580 Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It(RF_ClassDefaultObject, false, EInternalObjectFlags::Garbage); It; ++It)
582   Если (It->GetWorld() == World)
584     Если (URuntimeVirtualTexture* VirtualTexture = It->GetVirtualTexture())
586       Вызывает FoundVolumes.Add(VirtualTexture)
591 Перебор — for (URuntimeVirtualTexture* VirtualTexture : InLandscapeActor->RuntimeVirtualTextures)
593   Если (VirtualTexture != nullptr && FoundVolumes.Find(VirtualTexture) == INDEX_NONE)
595     Вызывает OutVirtualTextures.Add(VirtualTexture)
```

<a id="sym-1051057"></a>

## FLandscapeProxyUIDetails::IsCreateRuntimeVirtualTextureVolumeEnabled

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 600 · function

```
bool FLandscapeProxyUIDetails::IsCreateRuntimeVirtualTextureVolumeEnabled(ALandscape * InLandscapeActor) const
```

AST · строки 600–610

```
602 Если (InLandscapeActor == nullptr)
604   Возвращает false
607 Объявляет — TArray<URuntimeVirtualTexture*> VirtualTextureVolumesToCreate;
608 Вызывает GetMissingRuntimeVirtualTextureVolumes(InLandscapeActor, VirtualTextureVolumesToCreate)
609 Возвращает VirtualTextureVolumesToCreate.Num() > 0
```

<a id="sym-1051058"></a>

## FLandscapeProxyUIDetails::CreateRuntimeVirtualTextureVolume

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.cpp, строка 612 · function

```
FReply FLandscapeProxyUIDetails::CreateRuntimeVirtualTextureVolume(ALandscape * InLandscapeActor)
```

AST · строки 612–637

```
614 Если (InLandscapeActor == nullptr)
616   Возвращает FReply::Unhandled()
619 Объявляет — TArray<URuntimeVirtualTexture*> VirtualTextureVolumesToCreate;
620 Вызывает GetMissingRuntimeVirtualTextureVolumes(InLandscapeActor, VirtualTextureVolumesToCreate)
621 Если (VirtualTextureVolumesToCreate.Num() == 0)
623   Возвращает FReply::Unhandled()
626 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Transaction_CreateVolumes", "Create Runtime Virtual Texture Volumes"));
628 Перебор — for (URuntimeVirtualTexture* VirtualTexture : VirtualTextureVolumesToCreate)
630   Объявляет — ARuntimeVirtualTextureVolume* NewVolume = InLandscapeActor->GetWorld()->SpawnActor<ARuntimeVirtualTextureVolume>();
631   Вызывает NewVolume->VirtualTextureComponent->SetVirtualTexture(VirtualTexture)
632   Вызывает NewVolume->VirtualTextureComponent->SetBoundsAlignActor(InLandscapeActor)
633   Вызывает RuntimeVirtualTexture::SetBounds(NewVolume->VirtualTextureComponent)
636 Возвращает FReply::Handled()
```

<a id="sym-1051059"></a>

## FLandscapeProxyUIDetails::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeProxyUIDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051025)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1051060"></a>

## FLandscapeProxyUIDetails::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.h, строка 21 · prototype

```
void FLandscapeProxyUIDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051026)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1051061"></a>

## FLandscapeProxyUIDetails::FLandscapeProxyUIDetails

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.h, строка 26 · prototype

```
FLandscapeProxyUIDetails::FLandscapeProxyUIDetails()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051023)

Комментарий исходника

```
Use MakeInstance to create an instance of this class
```

<a id="sym-1051062"></a>

## FLandscapeProxyUIDetails::IsCreateRuntimeVirtualTextureVolumeEnabled

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.h, строка 29 · prototype

```
bool FLandscapeProxyUIDetails::IsCreateRuntimeVirtualTextureVolumeEnabled(ALandscape * InLandscapeActor) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051057)

Комментарий исходника

```
Returns true if SetBounds button is enabled
```

<a id="sym-1051063"></a>

## FLandscapeProxyUIDetails::IsOverriddenPropertyChecked

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.h, строка 32 · prototype

```
ECheckBoxState FLandscapeProxyUIDetails::IsOverriddenPropertyChecked(TArray<TWeakObjectPtr<ALandscapeStreamingProxy>> InEditingStreamingProxies,FName InPropertyName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051054)

Комментарий исходника

```
Callbacks for the override property checkbox
```

<a id="sym-1051064"></a>

## FLandscapeProxyUIDetails::OnCheckStateChanged

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.h, строка 33 · prototype

```
void FLandscapeProxyUIDetails::OnCheckStateChanged(ECheckBoxState InNewState,TArray<TWeakObjectPtr<ALandscapeStreamingProxy>> InEditingStreamingProxies,FName InPropertyName)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051055)

<a id="sym-1051065"></a>

## FLandscapeProxyUIDetails::CreateRuntimeVirtualTextureVolume

Source/Editor/LandscapeEditor/Private/LandscapeProxyUIDetails.h, строка 36 · prototype

```
FReply FLandscapeProxyUIDetails::CreateRuntimeVirtualTextureVolume(ALandscape * InLandscapeActor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051058)

Комментарий исходника

```
Callback for Set Bounds button
```

<a id="sym-1051066"></a>

## LandscapeRegionUtils::CreateLandscapeRegionVolume

Source/Editor/LandscapeEditor/Private/LandscapeRegionUtils.cpp, строка 21 · function

```
ALocationVolume * LandscapeRegionUtils::CreateLandscapeRegionVolume(UWorld * InWorld,ALandscapeProxy * InParentLandscapeActor,const FIntPoint & InRegionCoordinate,double InRegionSize)
```

AST · строки 21–54

```
23 Объявляет — const double Shrink = 0.95;
25 Объявляет — FVector ParentLocation = InParentLandscapeActor->GetActorLocation();
26 Объявляет — FVector Location = ParentLocation + FVector(InRegionCoordinate.X * InRegionSize, InRegionCoordinate.Y * InRegionSize, 0.0) + FVector(InRegionSize / 2.0, InRegionSize / 2.0, 0.0);
27 Объявляет — FRotator Rotation = FRotator::ZeroRotator;
28 Объявляет — FActorSpawnParameters SpawnParameters;
30 Объявляет — const FString Label = FString::Printf(TEXT("LandscapeRegion_%i_%i"), InRegionCoordinate.X, InRegionCoordinate.Y);
31 Записывает в SpawnParameters.Name значение FName(*Label)
32 Записывает в SpawnParameters.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
34 Объявляет — ALocationVolume* LocationVolume = InWorld->SpawnActor<ALocationVolume>(Location, Rotation, SpawnParameters);
35 Если (LocationVolume == nullptr)
37   Возвращает nullptr
39 Вызывает LocationVolume->SetActorLabel(Label)
41 Вызывает LocationVolume->AttachToActor(InParentLandscapeActor, FAttachmentTransformRules::KeepWorldTransform)
42 Объявляет — FVector Scale{ InRegionSize * Shrink, InRegionSize * Shrink, InRegionSize * 0.5f };
43 Вызывает LocationVolume->SetActorScale3D(Scale)
46 Объявляет — UCubeBuilder* Builder = NewObject<UCubeBuilder>();
47 Записывает в Builder->X значение 1.0f
48 Записывает в Builder->Y значение 1.0f
49 Записывает в Builder->Z значение 1.0f
50 Вызывает UActorFactory::CreateBrushForVolumeActor(LocationVolume, Builder)
52 Вызывает LocationVolume->Tags.Add(FName("LandscapeRegion"))
53 Возвращает LocationVolume
```

<a id="sym-1051067"></a>

## LandscapeRegionUtils::ForEachComponentByRegion

Source/Editor/LandscapeEditor/Private/LandscapeRegionUtils.cpp, строка 56 · function

```
void LandscapeRegionUtils::ForEachComponentByRegion(int32 RegionSize,const TArray<FIntPoint> & ComponentCoordinates,TFunctionRef<bool (const FIntPoint &,const TArray<FIntPoint> &)> RegionFn)
```

AST · строки 56–98

```
58 Если (RegionSize <= 0)
60   Вызывает UE_LOGF(LogLandscapeTools, Error, "RegionSize must be greater than zero")
61   Завершает вызов без значения
64 Объявляет — TMap<FIntPoint, TArray< FIntPoint>> Regions;
65 Перебор — for (FIntPoint ComponentCoordinate : ComponentCoordinates)
67   Объявляет — FIntPoint RegionCoordinate;
68   Записывает в RegionCoordinate.X значение (ComponentCoordinate.X) / RegionSize
69   Записывает в RegionCoordinate.Y значение (ComponentCoordinate.Y) / RegionSize
71   Если (TArray<FIntPoint>* ComponentIndices = Regions.Find(RegionCoordinate))
73     Вызывает ComponentIndices->Add(ComponentCoordinate)
75   Иначе
77     Вызывает Regions.Add(RegionCoordinate, TArray<FIntPoint> {ComponentCoordinate})
81 Объявляет — auto Sorter = [](const FIntPoint& A, const FIntPoint& B) { if (A.Y == B.Y) return A.X < B.X; return A.Y < B.Y; };
89 Вызывает Regions.KeySort(Sorter)
91 Перебор — for (const TPair< FIntPoint, TArray< FIntPoint>>& RegionIt : Regions)
93   Если (!RegionFn(RegionIt.Key, RegionIt.Value))
95     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1051068"></a>

## LandscapeRegionUtils::ForEachComponentByRegion::__anoneb9fa1770102

Source/Editor/LandscapeEditor/Private/LandscapeRegionUtils.cpp, строка 82 · function

```
LandscapeRegionUtils::ForEachComponentByRegion::__anoneb9fa1770102(const FIntPoint& A, const FIntPoint& B)
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — []
83 Если (A.Y == B.Y)
84   Возвращает A.X < B.X
86 Возвращает A.Y < B.Y
```

<a id="sym-1051069"></a>

## LandscapeRegionUtils::ForEachRegion_LoadProcessUnload

Source/Editor/LandscapeEditor/Private/LandscapeRegionUtils.cpp, строка 100 · function

```
void LandscapeRegionUtils::ForEachRegion_LoadProcessUnload(ULandscapeInfo * InLandscapeInfo,UWorld * InWorld,TFunctionRef<bool (const FBox &,const TArray<ALandscapeProxy * >)> InRegionFn)
```

AST · строки 100–144

```
102 Объявляет — TArray<AActor*> Children;
103 Вызывает InLandscapeInfo->LandscapeActor->GetAttachedActors(Children)
104 Объявляет — TArray<ALocationVolume*> LandscapeRegions;
106 Перебор — for (AActor* Child : Children)
108   Если (Child->IsA<ALocationVolume>())
110     Вызывает LandscapeRegions.Add(Cast<ALocationVolume>(Child))
114 Перебор — for (ALocationVolume* Region : LandscapeRegions)
116   Вызывает Region->Load()
118   Объявляет — FBox RegionBounds = Region->GetComponentsBoundingBox();
120   Объявляет — TArray<AActor*> AllActors = InWorld->GetLevel(0)->Actors;
121   Объявляет — TArray<ALandscapeProxy*> LandscapeProxies;
122   Перебор — for (AActor* Actor : AllActors)
124     Если (ALandscapeStreamingProxy* Proxy = Cast<ALandscapeStreamingProxy>(Actor))
126       Вызывает LandscapeProxies.Add(Proxy)
131   Объявляет — bool bShouldExit = !InRegionFn(RegionBounds, LandscapeProxies);
133   Вызывает InLandscapeInfo->ForceLayersFullUpdate()
135   Вызывает LandscapeEditorUtils::SaveLandscapeProxies(InWorld, MakeArrayView(LandscapeProxies))
137   Вызывает Region->Unload()
139   Если (bShouldExit)
141     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1051070"></a>

## LandscapeRegionUtils::NumLandscapeRegions

Source/Editor/LandscapeEditor/Private/LandscapeRegionUtils.cpp, строка 146 · function

```
int32 LandscapeRegionUtils::NumLandscapeRegions(ULandscapeInfo * InLandscapeInfo)
```

AST · строки 146–159

```
148 Объявляет — int32 NumRegions = 0;
149 Объявляет — TArray<AActor*> Children;
150 Вызывает InLandscapeInfo->LandscapeActor->GetAttachedActors(Children)
151 Объявляет — TArray<ALocationVolume*> LandscapeRegions;
153 Перебор — for (AActor* Child : Children)
155   Обновляет NumRegions операцией += с Child->IsA<ALocationVolume>() ? 1 : 0
158 Возвращает NumRegions
```

<a id="sym-1051071"></a>

## LandscapeRegionUtils::CreateLandscapeRegionVolume

Source/Editor/LandscapeEditor/Private/LandscapeRegionUtils.h, строка 20 · prototype

```
ALocationVolume * LandscapeRegionUtils::CreateLandscapeRegionVolume(UWorld * World,ALandscapeProxy * ParentLandscapeActor,const FIntPoint & RegionCoordinate,double RegionSize)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051066)

Комментарий исходника

```
Create a LocationVolume for a Region located at RegionCoordinate with a Box shape of dimension RegionSize
```

<a id="sym-1051072"></a>

## LandscapeRegionUtils::ForEachComponentByRegion

Source/Editor/LandscapeEditor/Private/LandscapeRegionUtils.h, строка 23 · prototype

```
void LandscapeRegionUtils::ForEachComponentByRegion(int32 RegionSize,const TArray<FIntPoint> & ComponentCoordinates,TFunctionRef<bool (const FIntPoint &,const TArray<FIntPoint> &)> RegionFn)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051067)

Комментарий исходника

```
Iterate over all Components grouping by Region
```

<a id="sym-1051073"></a>

## LandscapeRegionUtils::ForEachRegion_LoadProcessUnload

Source/Editor/LandscapeEditor/Private/LandscapeRegionUtils.h, строка 26 · prototype

```
void LandscapeRegionUtils::ForEachRegion_LoadProcessUnload(ULandscapeInfo * LandscapeInfo,UWorld * World,TFunctionRef<bool (const FBox &,const TArray<ALandscapeProxy * >)> RegionFn)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051069)

Комментарий исходника

```
Load, Process (call RegionFn) and Unload the Region
```

<a id="sym-1051074"></a>

## LandscapeRegionUtils::NumLandscapeRegions

Source/Editor/LandscapeEditor/Private/LandscapeRegionUtils.h, строка 29 · prototype

```
int32 LandscapeRegionUtils::NumLandscapeRegions(ULandscapeInfo * InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051070)

Комментарий исходника

```
Number of landscape regions in this landscape.
```

<a id="sym-1051075"></a>

## FLandscapeSplineDetails::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> FLandscapeSplineDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLandscapeSplineDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FLandscapeSplineDetails)
```

<a id="sym-1051076"></a>

## FLandscapeSplineDetails::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 27 · function

```
void FLandscapeSplineDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–227

```
29 Объявляет — IDetailCategoryBuilder& LandscapeSplineCategory = DetailBuilder.EditCategory("LandscapeSpline", FText::GetEmpty(), ECategoryPriority::Transform);
31 Операция — LandscapeSplineCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 2, 0) .VAlign(VAlign_Center) .FillWidth(1) [ SNew(STextBlock) .Text_Raw(this, &FLandscapeSplineDetails::OnGetSplineOwningLandscapeText) ] ]
44 Объявляет — FMargin ButtonPadding(2.f, 0.f);
46 Операция — LandscapeSplineCategory.AddCustomRow(LOCTEXT("SelectSplineElements", "Select Spline Elements")) .RowTag("SelectSplineElements") .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(IsSegmentSelectModeEnabled() ? LOCTEXT("SelectSplineSegments", "Select Spline Segments") : LOCTEXT("SelectSplineControlPoints", "Select Spline Points")) ] .ValueContent() .VAlign(VAlign_Fill) .MaxDesiredWidth(170.f) .MinDesiredWidth(170.f) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::ClipToBounds) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectFirst") .ContentPadding(2.0f) .ToolTipText(IsSegmentSelectModeEnabled() ? LOCTEXT("SelectFirstSplineSegmentToolTip", "Select first spline segment.") : LOCTEXT("SelectFirstSplinePointToolTip", "Select first spline point.")) .OnClicked(this, &FLandscapeSplineDetails::OnSelectEndLinearSplineElementButtonClicked, ESplineNavigationFlags::DirectionBackward) .IsEnabled(this, &FLandscapeSplineDetails::HasEndLinearSplineElement, ESplineNavigationFlags::DirectionBackward) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.AddPrev") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(IsSegmentSelectModeEnabled() ? LOCTEXT("SelectAddPrevSplineSegmentToolTip", "Add previous segment to current selection.") : LOCTEXT("SelectAddPrevSplinePointToolTip", "Add previous point to current selection.")) .OnClicked(this, &FLandscapeSplineDetails::OnSelectAdjacentLinearSplineElementButtonClicked, (ESplineNavigationFlags::DirectionBackward | ESplineNavigationFlags::AddToSelection)) .IsEnabled(this, &FLandscapeSplineDetails::HasAdjacentLinearSplineElement, (ESplineNavigationFlags::DirectionBackward | ESplineNavigationFlags::AddToSelection)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectPrev") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(IsSegmentSelectModeEnabled() ? LOCTEXT("SelectPrevSplineSegmentToolTip", "Select previous segment.") : LOCTEXT("SelectPrevPointToolTip", "Select previous point.")) .OnClicked(this, &FLandscapeSplineDetails::OnSelectAdjacentLinearSplineElementButtonClicked, ESplineNavigationFlags::DirectionBackward) .IsEnabled(this, &FLandscapeSplineDetails::HasAdjacentLinearSplineElement, ESplineNavigationFlags::DirectionBackward) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectAll") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(IsSegmentSelectModeEnabled() ? LOCTEXT("SelectAllSplineSegmentToolTip", "Select all segments.") : LOCTEXT("SelectAllSplinePointsToolTip", "Select all points.")) .OnClicked(this, &FLandscapeSplineDetails::OnSelectAllConnectedSplineElementsButtonClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectNext") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(IsSegmentSelectModeEnabled() ? LOCTEXT("SelectNextSplineSegmentToolTip", "Select next segment.") : LOCTEXT("SelectNextSplinePointToolTip", "Select next point.")) .OnClicked(this, &FLandscapeSplineDetails::OnSelectAdjacentLinearSplineElementButtonClicked, ESplineNavigationFlags::DirectionForward) .IsEnabled(this, &FLandscapeSplineDetails::HasAdjacentLinearSplineElement, ESplineNavigationFlags::DirectionForward) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.AddNext") .ContentPadding(2.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(IsSegmentSelectModeEnabled() ? LOCTEXT("SelectAddNextSplineSegmentToolTip", "Add next segment to current selection.") : LOCTEXT("SelectAddNextSplinePointToolTip", "Add next point to current selection.")) .OnClicked(this, &FLandscapeSplineDetails::OnSelectAdjacentLinearSplineElementButtonClicked, (ESplineNavigationFlags::DirectionForward | ESplineNavigationFlags::AddToSelection)) .IsEnabled(this, &FLandscapeSplineDetails::HasAdjacentLinearSplineElement, (ESplineNavigationFlags::DirectionForward | ESplineNavigationFlags::AddToSelection)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(ButtonPadding) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SplineComponentDetails.SelectLast") .ContentPadding(2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(IsSegmentSelectModeEnabled() ? LOCTEXT("SelectLastSplineSegmentToolTip", "Select last spline segment.") : LOCTEXT("SelectLastSplinePointToolTip", "Select last spline point.")) .OnClicked(this, &FLandscapeSplineDetails::OnSelectEndLinearSplineElementButtonClicked, ESplineNavigationFlags::DirectionForward) .IsEnabled(this, &FLandscapeSplineDetails::HasEndLinearSplineElement, ESplineNavigationFlags::DirectionForward) ] // Add a vertical divider to separate navigation with conversion + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(ButtonPadding * 3) [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(2.f) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), IsSegmentSelectModeEnabled() ? "SplineComponentDetails.ConvertToPoints" : "SplineComponentDetails.ConvertToSegments") .ContentPadding(ButtonPadding) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ToolTipText(IsSegmentSelectModeEnabled() ? LOCTEXT("SelectConvertSplineSegmentsToPoints", "Switch selected segments to points.") : LOCTEXT("SelectConvertSplinePointsToSegments", "Switch selected points to segments.")) .OnClicked(this, &FLandscapeSplineDetails::OnToggleSplineSelectionTypeButtonClicked) ] ]
182 Операция — LandscapeSplineCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1) [ SNew(SButton) .Text(LOCTEXT("Move Selected ControlPnts+Segs to Current level", "Move to current level")) .HAlign(HAlign_Center) .OnClicked(this, &FLandscapeSplineDetails::OnMoveToCurrentLevelButtonClicked) .IsEnabled(this, &FLandscapeSplineDetails::IsMoveToCurrentLevelButtonEnabled) ] ]
196 Операция — LandscapeSplineCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1) [ SNew(SButton) .Text(LOCTEXT("Move Spline Mesh Components to Proper level", "Update Spline Mesh Levels")) .HAlign(HAlign_Center) .OnClicked(this, &FLandscapeSplineDetails::OnUpdateSplineMeshLevelsButtonClicked) .IsEnabled(this, &FLandscapeSplineDetails::IsUpdateSplineMeshLevelsButtonEnabled) ] ]
211 Объявляет — IDetailCategoryBuilder& LandscapeSplineSegmentCategory = DetailBuilder.EditCategory("LandscapeSplineSegment", FText::GetEmpty(), ECategoryPriority::Default);
212 Операция — LandscapeSplineSegmentCategory.AddCustomRow(FText::GetEmpty()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 2, 0) .VAlign(VAlign_Center) .FillWidth(1) [ SNew(SButton) .Text(LOCTEXT("FlipSegment", "Flip Selected Segment(s)")) .HAlign(HAlign_Center) .OnClicked(this, &FLandscapeSplineDetails::OnFlipSegmentButtonClicked) .IsEnabled(this, &FLandscapeSplineDetails::IsFlipSegmentButtonEnabled) ] ]
```

<a id="sym-1051077"></a>

## FLandscapeSplineDetails::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 229 · function

```
class:FEdModeLandscape * FLandscapeSplineDetails::GetEditorMode() const
```

AST · строки 229–232

```
231 Возвращает (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)
```

<a id="sym-1051078"></a>

## FLandscapeSplineDetails::IsSegmentSelectModeEnabled

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 234 · function

```
bool FLandscapeSplineDetails::IsSegmentSelectModeEnabled() const
```

AST · строки 234–243

```
236 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
237 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
239   Возвращает LandscapeEdMode->HasSelectedSplineSegments()
242 Возвращает false
```

<a id="sym-1051079"></a>

## FLandscapeSplineDetails::OnFlipSegmentButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 245 · function

```
FReply FLandscapeSplineDetails::OnFlipSegmentButtonClicked()
```

AST · строки 245–253

```
247 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
248 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
250   Вызывает LandscapeEdMode->FlipSelectedSplineSegments()
252 Возвращает FReply::Handled()
```

<a id="sym-1051080"></a>

## FLandscapeSplineDetails::HasAdjacentLinearSplineElement

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 255 · function

```
bool FLandscapeSplineDetails::HasAdjacentLinearSplineElement(ESplineNavigationFlags Flags) const
```

AST · строки 255–265

```
257 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
258 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
261   Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::DirectionMask)) == 1)
262   Возвращает LandscapeEdMode->HasAdjacentLinearSplineConnection(Flags | (IsSegmentSelectModeEnabled() ? ESplineNavigationFlags::SegmentSelectModeEnabled : ESplineNavigationFlags::ControlPointSelectModeEnabled))
264 Возвращает false
```

<a id="sym-1051081"></a>

## FLandscapeSplineDetails::HasEndLinearSplineElement

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 267 · function

```
bool FLandscapeSplineDetails::HasEndLinearSplineElement(ESplineNavigationFlags Flags) const
```

AST · строки 267–277

```
269 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
270 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
273   Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::DirectionMask)) == 1)
274   Возвращает LandscapeEdMode->HasEndLinearSplineConnection(Flags | (IsSegmentSelectModeEnabled() ? ESplineNavigationFlags::SegmentSelectModeEnabled : ESplineNavigationFlags::ControlPointSelectModeEnabled))
276 Возвращает false
```

<a id="sym-1051082"></a>

## FLandscapeSplineDetails::IsFlipSegmentButtonEnabled

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 279 · function

```
bool FLandscapeSplineDetails::IsFlipSegmentButtonEnabled() const
```

AST · строки 279–287

```
281 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
282 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
284   Возвращает LandscapeEdMode->HasSelectedSplineSegments()
286 Возвращает false
```

<a id="sym-1051083"></a>

## FLandscapeSplineDetails::OnGetSplineOwningLandscapeText

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 289 · function

```
FText FLandscapeSplineDetails::OnGetSplineOwningLandscapeText() const
```

AST · строки 289–313

```
291 Объявляет — TSet<AActor*> SplineOwners;
292 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
293 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
295   Вызывает LandscapeEdMode->GetSelectedSplineOwners(SplineOwners)
298 Объявляет — FString SplineOwnersStr;
299 Перебор — for (AActor* Owner : SplineOwners)
301   Если (Owner)
303     Если (!SplineOwnersStr.IsEmpty())
305       Обновляет SplineOwnersStr операцией += с ", "
308     Обновляет SplineOwnersStr операцией += с Owner->GetActorLabel()
312 Возвращает FText::Format(LOCTEXT("SplineOwner", "Owner: {0}"), FText::FromString(SplineOwnersStr))
```

<a id="sym-1051084"></a>

## FLandscapeSplineDetails::OnSelectAdjacentLinearSplineElementButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 315 · function

```
FReply FLandscapeSplineDetails::OnSelectAdjacentLinearSplineElementButtonClicked(ESplineNavigationFlags Flags) const
```

AST · строки 315–326

```
317 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
318 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
321   Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::DirectionMask)) == 1)
322   Вызывает LandscapeEdMode->SelectAdjacentLinearSplineElement(Flags | (IsSegmentSelectModeEnabled() ? ESplineNavigationFlags::SegmentSelectModeEnabled : ESplineNavigationFlags::ControlPointSelectModeEnabled))
325 Возвращает FReply::Handled()
```

<a id="sym-1051085"></a>

## FLandscapeSplineDetails::OnSelectEndLinearSplineElementButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 328 · function

```
FReply FLandscapeSplineDetails::OnSelectEndLinearSplineElementButtonClicked(ESplineNavigationFlags Flags) const
```

AST · строки 328–339

```
330 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
331 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
334   Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::DirectionMask)) == 1)
335   Вызывает LandscapeEdMode->SelectEndLinearSplineElement(Flags | (IsSegmentSelectModeEnabled() ? ESplineNavigationFlags::SegmentSelectModeEnabled : ESplineNavigationFlags::ControlPointSelectModeEnabled))
338 Возвращает FReply::Handled()
```

<a id="sym-1051086"></a>

## FLandscapeSplineDetails::OnToggleSplineSelectionTypeButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 341 · function

```
FReply FLandscapeSplineDetails::OnToggleSplineSelectionTypeButtonClicked() const
```

AST · строки 341–350

```
343 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
344 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
346   Операция — IsSegmentSelectModeEnabled() ? LandscapeEdMode->SelectSplineControlPointsFromCurrentSegmentSelection() : LandscapeEdMode->SelectSplineSegmentsFromCurrentControlPointSelection()
349 Возвращает FReply::Handled()
```

<a id="sym-1051087"></a>

## FLandscapeSplineDetails::OnSelectAllConnectedSplineElementsButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 352 · function

```
FReply FLandscapeSplineDetails::OnSelectAllConnectedSplineElementsButtonClicked() const
```

AST · строки 352–361

```
354 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
355 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
357   Операция — IsSegmentSelectModeEnabled() ? LandscapeEdMode->SelectAllConnectedSplineSegments() : LandscapeEdMode->SelectAllConnectedSplineControlPoints()
360 Возвращает FReply::Handled()
```

<a id="sym-1051088"></a>

## FLandscapeSplineDetails::OnMoveToCurrentLevelButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 363 · function

```
FReply FLandscapeSplineDetails::OnMoveToCurrentLevelButtonClicked()
```

AST · строки 363–372

```
365 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
366 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
368   Вызывает LandscapeEdMode->SplineMoveToCurrentLevel()
371 Возвращает FReply::Handled()
```

<a id="sym-1051089"></a>

## FLandscapeSplineDetails::IsMoveToCurrentLevelButtonEnabled

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 374 · function

```
bool FLandscapeSplineDetails::IsMoveToCurrentLevelButtonEnabled() const
```

AST · строки 374–383

```
376 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
377 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->GetCurrentLevelLandscapeProxy(true))
379   Возвращает LandscapeEdMode->CanMoveSplineToCurrentLevel()
382 Возвращает false
```

<a id="sym-1051090"></a>

## FLandscapeSplineDetails::OnUpdateSplineMeshLevelsButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 385 · function

```
FReply FLandscapeSplineDetails::OnUpdateSplineMeshLevelsButtonClicked()
```

AST · строки 385–394

```
387 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
388 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
390   Вызывает LandscapeEdMode->UpdateSplineMeshLevels()
393 Возвращает FReply::Handled()
```

<a id="sym-1051091"></a>

## FLandscapeSplineDetails::IsUpdateSplineMeshLevelsButtonEnabled

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.cpp, строка 396 · function

```
bool FLandscapeSplineDetails::IsUpdateSplineMeshLevelsButtonEnabled() const
```

AST · строки 396–404

```
398 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
399 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid())
401   Возвращает LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid()
403 Возвращает false
```

<a id="sym-1051092"></a>

## FLandscapeSplineDetails::MakeInstance

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FLandscapeSplineDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051075)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1051093"></a>

## FLandscapeSplineDetails::CustomizeDetails

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 20 · prototype

```
void FLandscapeSplineDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051076)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1051094"></a>

## FLandscapeSplineDetails::GetEditorMode

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 23 · prototype

```
FEdModeLandscape * FLandscapeSplineDetails::GetEditorMode() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051077)

<a id="sym-1051095"></a>

## FLandscapeSplineDetails::OnGetSplineOwningLandscapeText

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 24 · prototype

```
FText FLandscapeSplineDetails::OnGetSplineOwningLandscapeText() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051083)

<a id="sym-1051096"></a>

## FLandscapeSplineDetails::OnMoveToCurrentLevelButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 25 · prototype

```
FReply FLandscapeSplineDetails::OnMoveToCurrentLevelButtonClicked()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051088)

<a id="sym-1051097"></a>

## FLandscapeSplineDetails::IsMoveToCurrentLevelButtonEnabled

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 26 · prototype

```
bool FLandscapeSplineDetails::IsMoveToCurrentLevelButtonEnabled() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051089)

<a id="sym-1051098"></a>

## FLandscapeSplineDetails::IsSegmentSelectModeEnabled

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 27 · prototype

```
bool FLandscapeSplineDetails::IsSegmentSelectModeEnabled() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051078)

<a id="sym-1051099"></a>

## FLandscapeSplineDetails::OnUpdateSplineMeshLevelsButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 29 · prototype

```
FReply FLandscapeSplineDetails::OnUpdateSplineMeshLevelsButtonClicked()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051090)

<a id="sym-1051100"></a>

## FLandscapeSplineDetails::IsUpdateSplineMeshLevelsButtonEnabled

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 30 · prototype

```
bool FLandscapeSplineDetails::IsUpdateSplineMeshLevelsButtonEnabled() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051091)

<a id="sym-1051101"></a>

## FLandscapeSplineDetails::OnFlipSegmentButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 32 · prototype

```
FReply FLandscapeSplineDetails::OnFlipSegmentButtonClicked()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051079)

<a id="sym-1051102"></a>

## FLandscapeSplineDetails::IsFlipSegmentButtonEnabled

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 33 · prototype

```
bool FLandscapeSplineDetails::IsFlipSegmentButtonEnabled() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051082)

<a id="sym-1051103"></a>

## FLandscapeSplineDetails::HasAdjacentLinearSplineElement

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 35 · prototype

```
bool FLandscapeSplineDetails::HasAdjacentLinearSplineElement(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051080)

<a id="sym-1051104"></a>

## FLandscapeSplineDetails::HasEndLinearSplineElement

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 36 · prototype

```
bool FLandscapeSplineDetails::HasEndLinearSplineElement(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051081)

<a id="sym-1051105"></a>

## FLandscapeSplineDetails::OnSelectAdjacentLinearSplineElementButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 37 · prototype

```
FReply FLandscapeSplineDetails::OnSelectAdjacentLinearSplineElementButtonClicked(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051084)

<a id="sym-1051106"></a>

## FLandscapeSplineDetails::OnSelectEndLinearSplineElementButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 38 · prototype

```
FReply FLandscapeSplineDetails::OnSelectEndLinearSplineElementButtonClicked(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051085)

<a id="sym-1051107"></a>

## FLandscapeSplineDetails::OnSelectAllConnectedSplineElementsButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 40 · prototype

```
FReply FLandscapeSplineDetails::OnSelectAllConnectedSplineElementsButtonClicked() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051087)

<a id="sym-1051108"></a>

## FLandscapeSplineDetails::OnToggleSplineSelectionTypeButtonClicked

Source/Editor/LandscapeEditor/Private/LandscapeSplineDetails.h, строка 41 · prototype

```
FReply FLandscapeSplineDetails::OnToggleSplineSelectionTypeButtonClicked() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051086)

<a id="sym-1051109"></a>

## FLandscapeSplineTextObjectFactory::FLandscapeSplineTextObjectFactory

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.cpp, строка 13 · function

```
FLandscapeSplineTextObjectFactory::FLandscapeSplineTextObjectFactory(FFeedbackContext * InWarningContext)
```

AST · строки 13–16

```
14 Инициализирует — : FCustomizableTextObjectFactory(InWarningContext)
15 Пустое тело функции.
```

<a id="sym-1051110"></a>

## FLandscapeSplineTextObjectFactory::ImportSplines

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.cpp, строка 18 · function

```
TArray<UObject * > FLandscapeSplineTextObjectFactory::ImportSplines(UObject * InParent,const TCHAR * TextBuffer)
```

AST · строки 18–28

```
20 Если (FParse::Command(&TextBuffer, *SplineBeginTag))
22   Вызывает ProcessBuffer(InParent, RF_Transactional, TextBuffer)
24   Вызывает check(bProcessedEnd)
27 Возвращает OutObjects
```

<a id="sym-1051111"></a>

## FLandscapeSplineTextObjectFactory::ProcessConstructedObject

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.cpp, строка 30 · function

```
void FLandscapeSplineTextObjectFactory::ProcessConstructedObject(UObject * CreatedObject)
```

AST · строки 30–35

```
32 Вызывает OutObjects.Add(CreatedObject)
34 Вызывает CreatedObject->PostEditImport()
```

<a id="sym-1051112"></a>

## FLandscapeSplineTextObjectFactory::CanCreateClass

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.cpp, строка 37 · function

```
bool FLandscapeSplineTextObjectFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 37–46

```
39 Если (ObjectClass == ULandscapeSplineControlPoint::StaticClass() || ObjectClass == ULandscapeSplineSegment::StaticClass())
42   Возвращает true
45 Возвращает false
```

<a id="sym-1051113"></a>

## FLandscapeSplineTextObjectFactory::ProcessUnidentifiedLine

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.cpp, строка 48 · function

```
void FLandscapeSplineTextObjectFactory::ProcessUnidentifiedLine(const FString & StrLine)
```

AST · строки 48–58

```
50 Если (StrLine.StartsWith(SplineEndTag))
52   Записывает в bProcessedEnd значение true
54 Иначе
54   Если (StrLine.StartsWith(SplineLocationTag))
56     Вызывает SplineLocation.InitFromString(StrLine.Mid(SplineLocationTag.Len()))
```

<a id="sym-1051114"></a>

## FLandscapeSplineTextObjectFactory::FLandscapeSplineTextObjectFactory

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.h, строка 11 · prototype

```
FLandscapeSplineTextObjectFactory::FLandscapeSplineTextObjectFactory(FFeedbackContext * InWarningContext=GWarn)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051109)

<a id="sym-1051115"></a>

## FLandscapeSplineTextObjectFactory::ImportSplines

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.h, строка 13 · prototype

```
TArray<UObject * > FLandscapeSplineTextObjectFactory::ImportSplines(UObject * InParent,const TCHAR * TextBuffer)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051110)

<a id="sym-1051116"></a>

## FLandscapeSplineTextObjectFactory::ProcessConstructedObject

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.h, строка 24 · prototype

```
void FLandscapeSplineTextObjectFactory::ProcessConstructedObject(UObject * CreatedObject)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051111)

<a id="sym-1051117"></a>

## FLandscapeSplineTextObjectFactory::CanCreateClass

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.h, строка 25 · prototype

```
bool FLandscapeSplineTextObjectFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051112)

<a id="sym-1051118"></a>

## FLandscapeSplineTextObjectFactory::ProcessUnidentifiedLine

Source/Editor/LandscapeEditor/Private/LandscapeSplineImportExport.h, строка 26 · prototype

```
void FLandscapeSplineTextObjectFactory::ProcessUnidentifiedLine(const FString & StrLine)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051113)

<a id="sym-1051119"></a>

## ULandscapeSplineSelection::ULandscapeSplineSelection

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 21 · function

```
ULandscapeSplineSelection::ULandscapeSplineSelection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-1051120"></a>

## ULandscapeSplineSelection::SelectSegment

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 26 · function

```
void ULandscapeSplineSelection::SelectSegment(ULandscapeSplineSegment * Segment,ESplineNavigationFlags Flags)
```

AST · строки 26–62

```
28 Вызывает check(EnumOnlyContainsFlags(Flags, ESplineNavigationFlags::UpdatePropertiesWindows | ESplineNavigationFlags::AddToSelection | ESplineNavigationFlags::SegmentSelectModeEnabled))
31 Если (IsSegmentSelected(Segment))
33   Вызывает check(Segment->IsSplineSelected())
34   Завершает вызов без значения
38 Если (SelectedSplineSegments.Num() == 0)
40   Записывает в ControlPointWidgetMode значение GLevelEditorModeTools().GetWidgetMode()
44 Если (!EnumHasAllFlags(Flags, ESplineNavigationFlags::AddToSelection))
46   Вызывает ClearSelection()
49 Вызывает Modify(false)
50 Вызывает SelectedSplineSegments.Add(Segment)
52 Вызывает SelectNavigationSegment(Segment)
54 Вызывает Segment->Modify(false)
55 Вызывает Segment->SetSplineSelected(true)
56 Вызывает GLevelEditorModeTools().SetWidgetMode(UE::Widget::WM_Scale)
58 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::UpdatePropertiesWindows))
60   Вызывает UpdatePropertiesWindows()
```

<a id="sym-1051121"></a>

## ULandscapeSplineSelection::SelectControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 64 · function

```
void ULandscapeSplineSelection::SelectControlPoint(ULandscapeSplineControlPoint * ControlPoint,ESplineNavigationFlags Flags)
```

AST · строки 64–99

```
66 Вызывает check(EnumOnlyContainsFlags(Flags, ESplineNavigationFlags::UpdatePropertiesWindows | ESplineNavigationFlags::AddToSelection | ESplineNavigationFlags::ControlPointSelectModeEnabled))
69 Если (IsControlPointSelected(ControlPoint))
71   Вызывает check(ControlPoint->IsSplineSelected())
72   Завершает вызов без значения
76 Если (SelectedSplineSegments.Num() > 0 && ControlPointWidgetMode.IsSet())
78   Вызывает GLevelEditorModeTools().SetWidgetMode(ControlPointWidgetMode.GetValue())
82 Если (!EnumHasAllFlags(Flags, ESplineNavigationFlags::AddToSelection))
84   Вызывает ClearSelection()
87 Вызывает Modify(false)
88 Вызывает SelectedSplineControlPoints.Add(ControlPoint)
90 Вызывает SelectNavigationControlPoint(ControlPoint)
92 Вызывает ControlPoint->Modify(false)
93 Вызывает ControlPoint->SetSplineSelected(true)
95 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::UpdatePropertiesWindows))
97   Вызывает UpdatePropertiesWindows()
```

<a id="sym-1051122"></a>

## ULandscapeSplineSelection::ClearSelectedControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 101 · function

```
void ULandscapeSplineSelection::ClearSelectedControlPoints()
```

AST · строки 101–112

```
103 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
105   Вызывает check(ControlPoint->IsSplineSelected())
106   Вызывает ControlPoint->Modify(false)
107   Вызывает ControlPoint->SetSplineSelected(false)
110 Вызывает Modify(false)
111 Вызывает SelectedSplineControlPoints.Empty()
```

<a id="sym-1051123"></a>

## ULandscapeSplineSelection::ClearSelectedSegments

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 114 · function

```
void ULandscapeSplineSelection::ClearSelectedSegments()
```

AST · строки 114–125

```
116 Перебор — for (ULandscapeSplineSegment* Segment : SelectedSplineSegments)
118   Вызывает check(Segment->IsSplineSelected())
119   Вызывает Segment->Modify(false)
120   Вызывает Segment->SetSplineSelected(false)
123 Вызывает Modify(false)
124 Вызывает SelectedSplineSegments.Empty()
```

<a id="sym-1051124"></a>

## ULandscapeSplineSelection::ClearSelection

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 127 · function

```
void ULandscapeSplineSelection::ClearSelection()
```

AST · строки 127–133

```
129 Вызывает ClearSelectedControlPoints()
130 Вызывает ClearSelectedSegments()
132 Вызывает UpdatePropertiesWindows()
```

<a id="sym-1051125"></a>

## ULandscapeSplineSelection::DeselectControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 135 · function

```
void ULandscapeSplineSelection::DeselectControlPoint(ULandscapeSplineControlPoint * ControlPoint,ESplineNavigationFlags Flags)
```

AST · строки 135–157

```
137 Вызывает check(EnumOnlyContainsFlags(Flags, ESplineNavigationFlags::UpdatePropertiesWindows))
138 Вызывает check(ControlPoint->IsSplineSelected())
140 Вызывает ControlPoint->Modify(false)
141 Вызывает ControlPoint->SetSplineSelected(false)
143 Вызывает Modify(false)
147 Вызывает SelectedSplineControlPoints.Remove(ControlPoint)
148 Если (!SelectedSplineControlPoints.IsEmpty())
150   Вызывает BuildLinearPathFromLastSelectedPointInternal()
153 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::UpdatePropertiesWindows))
155   Вызывает UpdatePropertiesWindows()
```

<a id="sym-1051126"></a>

## ULandscapeSplineSelection::DeSelectSegment

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 159 · function

```
void ULandscapeSplineSelection::DeSelectSegment(ULandscapeSplineSegment * Segment,ESplineNavigationFlags Flags)
```

AST · строки 159–181

```
161 Вызывает check(EnumOnlyContainsFlags(Flags, ESplineNavigationFlags::UpdatePropertiesWindows))
162 Вызывает check(Segment->IsSplineSelected())
164 Вызывает Segment->Modify(false)
165 Вызывает Segment->SetSplineSelected(false)
167 Вызывает Modify(false)
171 Вызывает SelectedSplineSegments.Remove(Segment)
172 Если (!SelectedSplineSegments.IsEmpty())
174   Вызывает BuildLinearPathFromLastSelectedPointInternal()
177 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::UpdatePropertiesWindows))
179   Вызывает UpdatePropertiesWindows()
```

<a id="sym-1051127"></a>

## ULandscapeSplineSelection::SelectConnected

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 183 · function

```
void ULandscapeSplineSelection::SelectConnected()
```

AST · строки 183–221

```
185 Объявляет — TArray<ULandscapeSplineControlPoint*> ControlPointsToProcess = ObjectPtrDecay(SelectedSplineControlPoints);
187 Цикл с условием — while (ControlPointsToProcess.Num() > 0)
189   Объявляет — const ULandscapeSplineControlPoint* ControlPoint = ControlPointsToProcess.Pop();
191   Перебор — for (const FLandscapeSplineConnection& Connection : ControlPoint->ConnectedSegments)
193     Объявляет — ULandscapeSplineControlPoint* OtherEnd = Connection.GetFarConnection().ControlPoint;
195     Если (!OtherEnd->IsSplineSelected())
197       Вызывает SelectControlPoint(OtherEnd, ESplineNavigationFlags::AddToSelection)
198       Вызывает ControlPointsToProcess.Add(OtherEnd)
203 Объявляет — TArray<ULandscapeSplineSegment*> SegmentsToProcess = ObjectPtrDecay(SelectedSplineSegments);
205 Цикл с условием — while (SegmentsToProcess.Num() > 0)
207   Объявляет — const ULandscapeSplineSegment* Segment = SegmentsToProcess.Pop();
209   Перебор — for (const FLandscapeSplineSegmentConnection& SegmentConnection : Segment->Connections)
211     Перебор — for (const FLandscapeSplineConnection& Connection : SegmentConnection.ControlPoint->ConnectedSegments)
213       Если (Connection.Segment != Segment && !Connection.Segment->IsSplineSelected())
215         Вызывает SelectSegment(Connection.Segment, ESplineNavigationFlags::AddToSelection)
216         Вызывает SegmentsToProcess.Add(Connection.Segment)
```

<a id="sym-1051128"></a>

## ULandscapeSplineSelection::SelectAllSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 223 · function

```
void ULandscapeSplineSelection::SelectAllSplineSegments(const ULandscapeInfo & InLandscapeInfo)
```

AST · строки 223–239

```
225 Объявляет — TArray<TScriptInterface<ILandscapeSplineInterface>> SplineActors(InLandscapeInfo.GetSplineActors());
226 Перебор — for (TScriptInterface<ILandscapeSplineInterface> SplineActor : SplineActors)
228   Если (ULandscapeSplinesComponent* SplineComponent = SplineActor->GetSplinesComponent())
230     Вызывает SplineComponent->ForEachControlPoint([this](ULandscapeSplineControlPoint* ControlPoint) { for (const FLandscapeSplineConnection& Connection : ControlPoint->ConnectedSegments) { SelectSegment(Connection.Segment, ESplineNavigationFlags::AddToSelection); } })
```

<a id="sym-1051129"></a>

## ULandscapeSplineSelection::SelectAllSplineSegments::__anon32fb1a330102

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 231 · function

```
ULandscapeSplineSelection::SelectAllSplineSegments::__anon32fb1a330102(ULandscapeSplineControlPoint* ControlPoint)
```

Лямбда AST · строки 231–236

```
230 Захват лямбды — [this]
232 Перебор — for (const FLandscapeSplineConnection& Connection : ControlPoint->ConnectedSegments)
234   Вызывает SelectSegment(Connection.Segment, ESplineNavigationFlags::AddToSelection)
```

<a id="sym-1051130"></a>

## ULandscapeSplineSelection::SelectAllControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 241 · function

```
void ULandscapeSplineSelection::SelectAllControlPoints(const ULandscapeInfo & InLandscapeInfo)
```

AST · строки 241–251

```
243 Объявляет — TArray<TScriptInterface<ILandscapeSplineInterface>> SplineActors(InLandscapeInfo.GetSplineActors());
244 Перебор — for (TScriptInterface<ILandscapeSplineInterface> SplineActor : SplineActors)
246   Если (ULandscapeSplinesComponent* SplineComponent = SplineActor->GetSplinesComponent())
248     Вызывает SplineComponent->ForEachControlPoint([this](ULandscapeSplineControlPoint* ControlPoint) { SelectControlPoint(ControlPoint, ESplineNavigationFlags::AddToSelection); })
```

<a id="sym-1051131"></a>

## ULandscapeSplineSelection::SelectAllControlPoints::__anon32fb1a330202

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 248 · function

```
ULandscapeSplineSelection::SelectAllControlPoints::__anon32fb1a330202(ULandscapeSplineControlPoint* ControlPoint)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Вызывает SelectControlPoint(ControlPoint, ESplineNavigationFlags::AddToSelection)
```

<a id="sym-1051132"></a>

## ULandscapeSplineSelection::SelectAdjacentControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 253 · function

```
void ULandscapeSplineSelection::SelectAdjacentControlPoints()
```

AST · строки 253–260

```
255 Перебор — for (const ULandscapeSplineSegment* Segment : SelectedSplineSegments)
257   Вызывает SelectControlPoint(Segment->Connections[0].ControlPoint, ESplineNavigationFlags::AddToSelection)
258   Вызывает SelectControlPoint(Segment->Connections[1].ControlPoint, ESplineNavigationFlags::AddToSelection)
```

<a id="sym-1051133"></a>

## ULandscapeSplineSelection::SelectAdjacentSegments

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 262 · function

```
void ULandscapeSplineSelection::SelectAdjacentSegments()
```

AST · строки 262–271

```
264 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
266   Перебор — for (const FLandscapeSplineConnection& Connection : ControlPoint->ConnectedSegments)
268     Вызывает SelectSegment(Connection.Segment, ESplineNavigationFlags::AddToSelection)
```

<a id="sym-1051134"></a>

## ULandscapeSplineSelection::IsSegmentSelected

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 273 · function

```
const bool ULandscapeSplineSelection::IsSegmentSelected(ULandscapeSplineSegment * Segment) const
```

Возвращает результат SelectedSplineSegments.Contains с аргументами Segment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает SelectedSplineSegments.Contains(Segment)
```

<a id="sym-1051135"></a>

## ULandscapeSplineSelection::IsControlPointSelected

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 278 · function

```
const bool ULandscapeSplineSelection::IsControlPointSelected(ULandscapeSplineControlPoint * ControlPoint) const
```

Возвращает результат SelectedSplineControlPoints.Contains с аргументами ControlPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает SelectedSplineControlPoints.Contains(ControlPoint)
```

<a id="sym-1051136"></a>

## ULandscapeSplineSelection::UpdatePropertiesWindows

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 283 · function

```
void ULandscapeSplineSelection::UpdatePropertiesWindows() const
```

AST · строки 283–294

```
285 Объявляет — TArray<UObject*> Objects;
286 Вызывает Objects.Reset(SelectedSplineControlPoints.Num() + SelectedSplineSegments.Num())
287 Вызывает Algo::Copy(SelectedSplineControlPoints, Objects)
288 Вызывает Algo::Copy(SelectedSplineSegments, Objects)
290 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
291 Вызывает PropertyModule.UpdatePropertyViews(Objects)
293 Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-1051137"></a>

## ULandscapeSplineSelection::GetLinearEndControlPointInternal

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 296 · function

```
ULandscapeSplineControlPoint * ULandscapeSplineSelection::GetLinearEndControlPointInternal(ULandscapeSplineControlPoint * SelectedControlPoint)
```

AST · строки 296–348

```
298 Объявляет — TSet<ULandscapeSplineControlPoint*> ControlPointsVisited;
299 Объявляет — TArray<ULandscapeSplineControlPoint*> ControlPointsToProcess;
300 Вызывает ControlPointsToProcess.Add(SelectedControlPoint)
302 Вызывает Modify(false)
304 Вызывает LinearControlPoints.Empty()
307 Если (SelectedControlPoint->ConnectedSegments.IsEmpty() || SelectedControlPoint->ConnectedSegments.Num() > 2)
309   Вызывает LinearControlPoints.Add(SelectedControlPoint)
310   Возвращает SelectedControlPoint
313 Цикл с условием — while (ControlPointsToProcess.Num() > 0)
315   Объявляет — ULandscapeSplineControlPoint* ControlPoint = ControlPointsToProcess.Pop();
316   Вызывает ControlPointsVisited.Add(ControlPoint)
319   Если (!LinearControlPoints.Contains(ControlPoint))
321     Вызывает LinearControlPoints.Add(ControlPoint)
325   Если (ControlPoint->ConnectedSegments.Num() == 1 && ControlPoint != SelectedControlPoint)
327     Возвращает ControlPoint
330   Перебор — for (const FLandscapeSplineConnection& Connection : ControlPoint->ConnectedSegments)
332     Объявляет — ULandscapeSplineControlPoint* OtherEnd = Connection.GetFarConnection().ControlPoint;
333     Вызывает check(OtherEnd != nullptr)
335     Если (OtherEnd->ConnectedSegments.IsEmpty() || OtherEnd->ConnectedSegments.Num() > 2)
337       Переходит к следующей итерации — continue;
340     Если (!ControlPointsVisited.Contains(OtherEnd))
342       Вызывает ControlPointsToProcess.Add(OtherEnd)
347 Возвращает SelectedControlPoint
```

<a id="sym-1051138"></a>

## ULandscapeSplineSelection::ResetNavigationPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 350 · function

```
void ULandscapeSplineSelection::ResetNavigationPath()
```

AST · строки 350–356

```
352 Вызывает Modify(false)
354 Вызывает LinearControlPoints.Empty()
355 Вызывает LinearSegments.Empty()
```

<a id="sym-1051139"></a>

## ULandscapeSplineSelection::BuildLinearPathFromLastSelectedPointInternal

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 358 · function

```
void ULandscapeSplineSelection::BuildLinearPathFromLastSelectedPointInternal()
```

AST · строки 358–384

```
360 Вызывает Modify(false)
363 Объявляет — TObjectPtr<ULandscapeSplineSegment> LastSelectedSegment = SelectedSplineSegments.IsEmpty() ? nullptr : SelectedSplineSegments.Last();
364 Объявляет — TObjectPtr<ULandscapeSplineControlPoint> LastSelectedControlPoint = SelectedSplineControlPoints.IsEmpty() && LastSelectedSegment ? LastSelectedSegment->Connections[0].ControlPoint : SelectedSplineControlPoints.Last();
366 Вызывает check(LastSelectedControlPoint != nullptr)
368 Вызывает LinearControlPoints.Empty()
369 Вызывает LinearSegments.Empty()
371 Объявляет — ULandscapeSplineControlPoint* StartControlPoint = GetLinearEndControlPointInternal(LastSelectedControlPoint);
372 Объявляет — ULandscapeSplineControlPoint* EndControlPoint = GetLinearEndControlPointInternal(StartControlPoint);
374 Перебор — for (const ULandscapeSplineControlPoint* Point : LinearControlPoints)
376   Перебор — for (const FLandscapeSplineConnection& Connection : Point->ConnectedSegments)
378     Если (!LinearSegments.Contains(Connection.Segment))
380       Вызывает LinearSegments.Add(Connection.Segment)
```

<a id="sym-1051140"></a>

## ULandscapeSplineSelection::SelectNavigationSegment

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 386 · function

```
void ULandscapeSplineSelection::SelectNavigationSegment(ULandscapeSplineSegment * Segment)
```

AST · строки 386–394

```
388 Вызывает Modify(false)
390 Если (!LinearSegments.Contains(Segment))
392   Вызывает BuildLinearPathFromLastSelectedPointInternal()
```

<a id="sym-1051141"></a>

## ULandscapeSplineSelection::SelectNavigationControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 396 · function

```
void ULandscapeSplineSelection::SelectNavigationControlPoint(ULandscapeSplineControlPoint * ControlPoint)
```

AST · строки 396–404

```
398 Вызывает Modify(false)
400 Если (!LinearControlPoints.Contains(ControlPoint))
402   Вызывает BuildLinearPathFromLastSelectedPointInternal()
```

<a id="sym-1051142"></a>

## ULandscapeSplineSelection::IsSelectionValidForNavigation

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 406 · function

```
bool ULandscapeSplineSelection::IsSelectionValidForNavigation() const
```

AST · строки 406–426

```
409 Перебор — for (ULandscapeSplineControlPoint* ControlPoint : SelectedSplineControlPoints)
411   Если (!LinearControlPoints.Contains(ControlPoint))
413     Возвращает false
417 Перебор — for (ULandscapeSplineSegment* Segment : SelectedSplineSegments)
419   Если (!LinearSegments.Contains(Segment))
421     Возвращает false
425 Возвращает true
```

<a id="sym-1051143"></a>

## ULandscapeSplineSelection::GetEndSegmentInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 428 · function

```
ULandscapeSplineSegment * ULandscapeSplineSelection::GetEndSegmentInLinearPath(ESplineNavigationFlags Flags) const
```

AST · строки 428–444

```
430 Вызывает check(EnumHasAllFlags(Flags, ESplineNavigationFlags::SegmentSelectModeEnabled))
431 Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::DirectionMask)) == 1)
433 Если (LinearSegments.IsEmpty())
435   Возвращает nullptr
438 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::DirectionForward))
440   Возвращает LinearSegments.Top()
443 Возвращает LinearSegments[0]
```

<a id="sym-1051144"></a>

## ULandscapeSplineSelection::GetEndControlPointInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 446 · function

```
ULandscapeSplineControlPoint * ULandscapeSplineSelection::GetEndControlPointInLinearPath(ESplineNavigationFlags Flags) const
```

AST · строки 446–462

```
448 Вызывает check(EnumHasAllFlags(Flags, ESplineNavigationFlags::ControlPointSelectModeEnabled))
449 Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::SelectModeMask)) == 1)
451 Если (LinearControlPoints.IsEmpty())
453   Возвращает nullptr
456 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::DirectionForward))
458   Возвращает LinearControlPoints.Top()
461 Возвращает LinearControlPoints[0]
```

<a id="sym-1051145"></a>

## ULandscapeSplineSelection::GetAdjacentSegmentInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 464 · function

```
ULandscapeSplineSegment * ULandscapeSplineSelection::GetAdjacentSegmentInLinearPath(ESplineNavigationFlags Flags) const
```

AST · строки 464–478

```
466 Вызывает check(EnumHasAllFlags(Flags, ESplineNavigationFlags::SegmentSelectModeEnabled))
467 Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::SelectModeMask)) == 1)
469 Объявляет — const int32 LastSelectedSegmentIndex = LinearSegments.Find(SelectedSplineSegments.Last());
470 Объявляет — const int32 NextIndexOffset = EnumHasAllFlags(Flags, ESplineNavigationFlags::DirectionForward) ? 1 : -1;
471 Вызывает check(LastSelectedSegmentIndex != INDEX_NONE)
473 Если (LinearSegments.IsValidIndex(LastSelectedSegmentIndex + NextIndexOffset))
475   Возвращает LinearSegments[LastSelectedSegmentIndex + NextIndexOffset]
477 Возвращает nullptr
```

<a id="sym-1051146"></a>

## ULandscapeSplineSelection::GetAdjacentControlPointInPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 480 · function

```
ULandscapeSplineControlPoint * ULandscapeSplineSelection::GetAdjacentControlPointInPath(ESplineNavigationFlags Flags) const
```

AST · строки 480–494

```
482 Вызывает check(EnumHasAllFlags(Flags, ESplineNavigationFlags::ControlPointSelectModeEnabled))
483 Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::SelectModeMask)) == 1)
485 Объявляет — const int32 LastSelectedControlPointIndex = LinearControlPoints.Find(SelectedSplineControlPoints.Last());
486 Объявляет — const int32 NextIndexOffset = EnumHasAllFlags(Flags, ESplineNavigationFlags::DirectionForward) ? 1 : -1;
487 Вызывает check(LastSelectedControlPointIndex != INDEX_NONE)
489 Если (LinearControlPoints.IsValidIndex(LastSelectedControlPointIndex + NextIndexOffset))
491   Возвращает LinearControlPoints[LastSelectedControlPointIndex + NextIndexOffset]
493 Возвращает nullptr
```

<a id="sym-1051147"></a>

## ULandscapeSplineSelection::HasAdjacentSegmentInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 496 · function

```
bool ULandscapeSplineSelection::HasAdjacentSegmentInLinearPath(ESplineNavigationFlags Flags) const
```

AST · строки 496–519

```
498 Вызывает check(EnumHasAllFlags(Flags, ESplineNavigationFlags::SegmentSelectModeEnabled))
499 Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::SelectModeMask)) == 1)
502 Если (!IsSelectionValidForNavigation())
504   Возвращает false
507 Объявляет — const ULandscapeSplineSegment* AdjacentSegment = GetAdjacentSegmentInLinearPath(Flags);
508 Если (!AdjacentSegment)
510   Возвращает false
513 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::AddToSelection))
515   Возвращает !AdjacentSegment->IsSplineSelected()
518 Возвращает true
```

<a id="sym-1051148"></a>

## ULandscapeSplineSelection::HasAdjacentControlPointInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.cpp, строка 521 · function

```
bool ULandscapeSplineSelection::HasAdjacentControlPointInLinearPath(ESplineNavigationFlags Flags) const
```

AST · строки 521–544

```
523 Вызывает check(EnumHasAllFlags(Flags, ESplineNavigationFlags::ControlPointSelectModeEnabled))
524 Вызывает check(FMath::CountBits(static_cast<uint8>(Flags & ESplineNavigationFlags::SelectModeMask)) == 1)
527 Если (!IsSelectionValidForNavigation())
529   Возвращает false
532 Объявляет — const ULandscapeSplineControlPoint* AdjacentPoint = GetAdjacentControlPointInPath(Flags);
533 Если (!AdjacentPoint)
535   Возвращает false
538 Если (EnumHasAllFlags(Flags, ESplineNavigationFlags::AddToSelection))
540   Возвращает !AdjacentPoint->IsSplineSelected()
543 Возвращает true
```

<a id="sym-1051149"></a>

## ENUM_CLASS_FLAGS

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 29 · prototype

```
ENUM_CLASS_FLAGS(ESplineNavigationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1051150"></a>

## ULandscapeSplineSelection::SelectSegment

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 40 · prototype

```
void ULandscapeSplineSelection::SelectSegment(ULandscapeSplineSegment * Segment,ESplineNavigationFlags Flags=ESplineNavigationFlags::None)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051120)

Комментарий исходника

```
Spline Selection
```

<a id="sym-1051151"></a>

## ULandscapeSplineSelection::SelectControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 41 · prototype

```
void ULandscapeSplineSelection::SelectControlPoint(ULandscapeSplineControlPoint * ControlPoint,ESplineNavigationFlags Flags=ESplineNavigationFlags::None)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051121)

<a id="sym-1051152"></a>

## ULandscapeSplineSelection::ClearSelectedControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 43 · prototype

```
void ULandscapeSplineSelection::ClearSelectedControlPoints()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051122)

<a id="sym-1051153"></a>

## ULandscapeSplineSelection::ClearSelectedSegments

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 44 · prototype

```
void ULandscapeSplineSelection::ClearSelectedSegments()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051123)

<a id="sym-1051154"></a>

## ULandscapeSplineSelection::ClearSelection

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 45 · prototype

```
void ULandscapeSplineSelection::ClearSelection()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051124)

<a id="sym-1051155"></a>

## ULandscapeSplineSelection::DeselectControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 46 · prototype

```
void ULandscapeSplineSelection::DeselectControlPoint(ULandscapeSplineControlPoint * ControlPoint,ESplineNavigationFlags Flags)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051125)

<a id="sym-1051156"></a>

## ULandscapeSplineSelection::DeSelectSegment

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 47 · prototype

```
void ULandscapeSplineSelection::DeSelectSegment(ULandscapeSplineSegment * Segment,ESplineNavigationFlags Flags)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051126)

<a id="sym-1051157"></a>

## ULandscapeSplineSelection::SelectConnected

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 49 · prototype

```
void ULandscapeSplineSelection::SelectConnected()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051127)

<a id="sym-1051158"></a>

## ULandscapeSplineSelection::SelectAllSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 50 · prototype

```
void ULandscapeSplineSelection::SelectAllSplineSegments(const ULandscapeInfo & InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051128)

<a id="sym-1051159"></a>

## ULandscapeSplineSelection::SelectAllControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 51 · prototype

```
void ULandscapeSplineSelection::SelectAllControlPoints(const ULandscapeInfo & InLandscapeInfo)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051130)

<a id="sym-1051160"></a>

## ULandscapeSplineSelection::SelectAdjacentControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 52 · prototype

```
void ULandscapeSplineSelection::SelectAdjacentControlPoints()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051132)

<a id="sym-1051161"></a>

## ULandscapeSplineSelection::SelectAdjacentSegments

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 53 · prototype

```
void ULandscapeSplineSelection::SelectAdjacentSegments()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051133)

<a id="sym-1051162"></a>

## ULandscapeSplineSelection::IsSegmentSelected

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 55 · prototype

```
const bool ULandscapeSplineSelection::IsSegmentSelected(ULandscapeSplineSegment * Segment) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051134)

<a id="sym-1051163"></a>

## ULandscapeSplineSelection::IsControlPointSelected

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 56 · prototype

```
const bool ULandscapeSplineSelection::IsControlPointSelected(ULandscapeSplineControlPoint * ControlPoint) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051135)

<a id="sym-1051164"></a>

## ULandscapeSplineSelection::UpdatePropertiesWindows

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 58 · prototype

```
void ULandscapeSplineSelection::UpdatePropertiesWindows() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051136)

<a id="sym-1051165"></a>

## ULandscapeSplineSelection::ResetNavigationPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 61 · prototype

```
void ULandscapeSplineSelection::ResetNavigationPath()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051138)

Комментарий исходника

```
Spline Navigation (path traversal based on current selection)
```

<a id="sym-1051166"></a>

## ULandscapeSplineSelection::SelectNavigationSegment

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 63 · prototype

```
void ULandscapeSplineSelection::SelectNavigationSegment(ULandscapeSplineSegment * Segment)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051140)

<a id="sym-1051167"></a>

## ULandscapeSplineSelection::SelectNavigationControlPoint

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 64 · prototype

```
void ULandscapeSplineSelection::SelectNavigationControlPoint(ULandscapeSplineControlPoint * ControlPoint)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051141)

<a id="sym-1051168"></a>

## ULandscapeSplineSelection::IsSelectionValidForNavigation

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 65 · prototype

```
bool ULandscapeSplineSelection::IsSelectionValidForNavigation() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051142)

<a id="sym-1051169"></a>

## ULandscapeSplineSelection::GetEndSegmentInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 67 · prototype

```
ULandscapeSplineSegment * ULandscapeSplineSelection::GetEndSegmentInLinearPath(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051143)

<a id="sym-1051170"></a>

## ULandscapeSplineSelection::GetEndControlPointInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 68 · prototype

```
ULandscapeSplineControlPoint * ULandscapeSplineSelection::GetEndControlPointInLinearPath(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051144)

<a id="sym-1051171"></a>

## ULandscapeSplineSelection::GetAdjacentSegmentInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 69 · prototype

```
ULandscapeSplineSegment * ULandscapeSplineSelection::GetAdjacentSegmentInLinearPath(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051145)

<a id="sym-1051172"></a>

## ULandscapeSplineSelection::GetAdjacentControlPointInPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 70 · prototype

```
ULandscapeSplineControlPoint * ULandscapeSplineSelection::GetAdjacentControlPointInPath(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051146)

<a id="sym-1051173"></a>

## ULandscapeSplineSelection::HasAdjacentSegmentInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 72 · prototype

```
bool ULandscapeSplineSelection::HasAdjacentSegmentInLinearPath(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051147)

<a id="sym-1051174"></a>

## ULandscapeSplineSelection::HasAdjacentControlPointInLinearPath

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 73 · prototype

```
bool ULandscapeSplineSelection::HasAdjacentControlPointInLinearPath(ESplineNavigationFlags Flags) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051148)

<a id="sym-1051175"></a>

## ULandscapeSplineSelection::GetSelectedSplineControlPoints

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 75 · function

```
TArray<ULandscapeSplineControlPoint * > ULandscapeSplineSelection::GetSelectedSplineControlPoints() const
```

AST · строки 75–78

```
77 Возвращает SelectedSplineControlPoints
```

<a id="sym-1051176"></a>

## ULandscapeSplineSelection::GetSelectedSplineSegments

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 80 · function

```
TArray<ULandscapeSplineSegment * > ULandscapeSplineSelection::GetSelectedSplineSegments() const
```

AST · строки 80–83

```
82 Возвращает SelectedSplineSegments
```

<a id="sym-1051177"></a>

## ULandscapeSplineSelection::BuildLinearPathFromLastSelectedPointInternal

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 87 · prototype

```
void ULandscapeSplineSelection::BuildLinearPathFromLastSelectedPointInternal()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051139)

Комментарий исходника

```
Spline navigation
```

<a id="sym-1051178"></a>

## ULandscapeSplineSelection::GetLinearEndControlPointInternal

Source/Editor/LandscapeEditor/Private/LandscapeSplineSelection.h, строка 88 · prototype

```
ULandscapeSplineControlPoint * ULandscapeSplineSelection::GetLinearEndControlPointInternal(ULandscapeSplineControlPoint * SelectedControlPoint)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051137)

<a id="sym-1051179"></a>

## FLandscapeTiledImage::GetTokenRegex

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.cpp, строка 21 · function

```
FString FLandscapeTiledImage::GetTokenRegex(const FString & Prefix)
```

AST · строки 21–24

```
23 Возвращает Prefix + TEXT("(-?[0-9]+)")
```

<a id="sym-1051180"></a>

## FLandscapeTiledImage::FLandscapeTiledImage

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.cpp, строка 27 · function

```
FLandscapeTiledImage::FLandscapeTiledImage()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1051181"></a>

## FLandscapeTiledImage::Load

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.cpp, строка 32 · function

```
FLandscapeFileInfo FLandscapeTiledImage::Load(const TCHAR * Filename)
```

AST · строки 32–171

```
34 Объявляет — FLandscapeFileInfo Result;
36 Объявляет — TArray<FString> FoundFiles;
37 Вызывает FindFiles(Filename, FoundFiles)
39 Объявляет — FString Path = FPaths::GetPath(Filename);
40 Объявляет — FString FilenameNoPath = FPaths::GetCleanFilename(Filename);
41 Объявляет — FString RegexFilename(FilenameNoPath);
42 Объявляет — TMap<int32, FString> Groups;
44 Перебор — for (const TPair<FString, FString>& It : Tokens)
46   Если (int32 StartIndex = RegexFilename.Find(It.Value); StartIndex != INDEX_NONE)
48     Вызывает Groups.Add(StartIndex, It.Value)
52 Вызывает Groups.KeySort([](int32 A, int32 B) { return A < B; })
54 Перебор — for (const TPair<FString, FString>& It : Tokens)
56   Если (int32 start = RegexFilename.Find(It.Value); start != INDEX_NONE)
58     Вызывает RegexFilename.RemoveAt(start, It.Value.Len())
59     Вызывает RegexFilename.InsertAt(start, GetTokenRegex(""))
63 Объявляет — const bool bExactFilename = RegexFilename == FilenameNoPath;
65 Записывает в SizeInTiles значение FIntPoint::NoneValue
66 Записывает в TileResolution значение FIntPoint::NoneValue
68 Если (FoundFiles.Num() == 1 && bExactFilename)
70   Объявляет — FIntPoint TileCoord(0, 0);
71   Вызывает TileFilenames.Add(TileCoord, FString(Filename))
73 Иначе
75   Перебор — for (const FString& FoundFilname : FoundFiles)
77     Объявляет — FRegexPattern Pattern(RegexFilename);
79     Объявляет — FRegexMatcher Matcher(Pattern, FoundFilname);
81     Если (Matcher.FindNext())
83       Объявляет — int32 X = -1;
84       Объявляет — int32 Y = -1;
86       Объявляет — int32 Group = 1;
87       Перебор — for (const TPair<int32, FString> &it : Groups)
89         Если (it.Value == "<u>")
91           Записывает в X значение FCString::Atoi(*Matcher.GetCaptureGroup(Group++)) - 1
93         Иначе
93           Если (it.Value == "<x>")
95             Записывает в X значение FCString::Atoi(*Matcher.GetCaptureGroup(Group++))
97           Иначе
97             Если (it.Value == "<v>")
99               Записывает в Y значение FCString::Atoi(*Matcher.GetCaptureGroup(Group++)) - 1
101             Иначе
101               Если (it.Value == "<y>")
103                 Записывает в Y значение FCString::Atoi(*Matcher.GetCaptureGroup(Group++))
107       Если (X >= 0 && Y >= 0)
109         Объявляет — FIntPoint TileCoord(X, Y);
110         Объявляет — FString FullPath = FPaths::Combine(Path, FoundFilname);
111         Вызывает TileFilenames.Add(TileCoord, FullPath)
117 Перебор — for (const TPair<FIntPoint, FString> & Tile : TileFilenames)
119   Объявляет — FLandscapeImageDataRef ImageData;
120   Объявляет — FLandscapeImageFileCache& LandscapeImageFileCache = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor").GetImageFileCache();
121   Объявляет — FLandscapeFileInfo TileResult = LandscapeImageFileCache.FindImage<T>(*Tile.Value, ImageData);
122   Если (TileResult.ResultCode == ELandscapeImportResult::Error)
124     Возвращает TileResult
126   Иначе
126     Если (TileResult.ResultCode == ELandscapeImportResult::Warning)
128       Записывает в Result.ResultCode значение TileResult.ResultCode
129       Записывает в Result.ErrorMessage значение TileResult.ErrorMessage
132   Записывает в SizeInTiles.X значение FMath::Max(SizeInTiles.X, Tile.Key.X + 1)
133   Записывает в SizeInTiles.Y значение FMath::Max(SizeInTiles.Y, Tile.Key.Y + 1)
135   Объявляет — uint32 Width = ImageData.Resolution.X;
136   Объявляет — uint32 Height = ImageData.Resolution.Y;
138   Если (TileResolution == FIntPoint::NoneValue)
140     Записывает в TileResolution.X значение Width
141     Записывает в TileResolution.Y значение Height
143   Иначе
143     Если (Width != TileResolution.X && Height != TileResolution.Y)
145       Записывает в Result.ResultCode значение ELandscapeImportResult::Error
146       Записывает в Result.ErrorMessage значение LOCTEXT("FileReadErrorTiledResolutionMismatch", "Mismatched resolution found in tiled image")
147       Возвращает Result
151 Если (TileFilenames.Num() == 0)
153   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
154   Записывает в Result.ErrorMessage значение LOCTEXT("FileReadErrorNoFilesFound", "No files found")
155   Возвращает Result
159 Если (SizeInTiles.X > std::numeric_limits<int32>::max() / TileResolution.X || SizeInTiles.Y > std::numeric_limits<int32>::max() / TileResolution.Y || SizeInTiles.X <= 0 || SizeInTiles.Y <= 0)
163   Записывает в Result.ResultCode значение ELandscapeImportResult::Error
164   Записывает в Result.ErrorMessage значение LOCTEXT("FileReadErrorTileCoordsInvalid", "Invalid tiled image coordinates")
165   Возвращает Result
168 Вызывает Result.PossibleResolutions.Add(FLandscapeFileResolution(GetResolution().X, GetResolution().Y))
170 Возвращает Result
```

<a id="sym-1051182"></a>

## FLandscapeTiledImage::Load::__anone341a4b70102

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.cpp, строка 52 · function

```
FLandscapeTiledImage::Load::__anone341a4b70102(int32 A, int32 B)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Возвращает A < B
```

<a id="sym-1051183"></a>

## FLandscapeTiledImage::Load

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.cpp, строка 173 · prototype

```
FLandscapeFileInfo FLandscapeTiledImage::Load(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051181)

<a id="sym-1051184"></a>

## FLandscapeTiledImage::Load

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.cpp, строка 174 · prototype

```
FLandscapeFileInfo FLandscapeTiledImage::Load(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051181)

<a id="sym-1051185"></a>

## FLandscapeTiledImage::FindFiles

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.cpp, строка 177 · function

```
void FLandscapeTiledImage::FindFiles(const TCHAR * FilenamePattern,TArray<FString> & OutPaths)
```

AST · строки 177–188

```
179 Объявляет — FString GlobFilename(FilenamePattern);
181 Перебор — for (const TPair<FString, FString>& It : Tokens)
183   Записывает в GlobFilename значение GlobFilename.Replace(*It.Value, TEXT("*"))
186 Вызывает OutPaths.Empty()
187 Вызывает IFileManager::Get().FindFiles(OutPaths, *GlobFilename, true, false)
```

<a id="sym-1051186"></a>

## FLandscapeTiledImage::CheckTiledNamePath

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.cpp, строка 190 · function

```
bool FLandscapeTiledImage::CheckTiledNamePath(const FString & Filename,FString & OutTiledFilenamePattern)
```

AST · строки 190–230

```
192 Объявляет — const FString Extension = FPaths::GetExtension(Filename);
193 Объявляет — const FString Root = FPaths::GetPath(Filename);
194 Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(Filename);
196 Объявляет — bool HasMatch = true;
197 Объявляет — FString CurrentFilename = BaseFilename;
198 Объявляет — int32 TokenIndex = 0;
200 Перебор — for (const TPair<FString, FString>& It : Tokens)
202   Цикл с условием — while (true)
204     Объявляет — FRegexMatcher Matcher(FRegexPattern(GetTokenRegex(It.Key)), CurrentFilename);
205     Если (!Matcher.FindNext())
207       Выходит из ближайшего цикла или switch — break;
210     Объявляет — int32 MatchBegin = Matcher.GetMatchBeginning();
211     Объявляет — int32 MatchEnd = Matcher.GetMatchEnding();
213     Вызывает CurrentFilename.RemoveAt(MatchBegin, MatchEnd - MatchBegin)
214     Вызывает CurrentFilename.InsertAt(MatchBegin, It.Key + It.Value)
218 Объявляет — const FString PatternFilename = CurrentFilename + FString(".") + Extension;
219 Объявляет — FString TiledFilenamePattern = FPaths::Combine(Root, PatternFilename);
221 Объявляет — TArray<FString> FoundFiles;
222 Вызывает FLandscapeTiledImage::FindFiles(*TiledFilenamePattern, FoundFiles)
223 Объявляет — const bool bFoundTiledFiles = FoundFiles.Num() > 0 && TiledFilenamePattern != Filename;
225 Если (bFoundTiledFiles )
227   Записывает в OutTiledFilenamePattern значение TiledFilenamePattern
229 Возвращает bFoundTiledFiles
```

<a id="sym-1051187"></a>

## LandscapeImageTraits::DefaultValue

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 15 · function

```
T LandscapeImageTraits::DefaultValue()
```

AST · строки 15–15

```
15 Возвращает 0
```

<a id="sym-1051188"></a>

## LandscapeImageTraits::DefaultValue

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 22 · function

```
uint16 LandscapeImageTraits::DefaultValue()
```

AST · строки 22–22

```
22 Возвращает static_cast<uint16>(LandscapeDataAccess::MidValue)
```

<a id="sym-1051189"></a>

## FLandscapeTiledImage::FLandscapeTiledImage

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 28 · prototype

```
FLandscapeTiledImage::FLandscapeTiledImage()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051180)

<a id="sym-1051190"></a>

## FLandscapeTiledImage::Load

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 31 · prototype

```
FLandscapeFileInfo FLandscapeTiledImage::Load(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051181)

<a id="sym-1051191"></a>

## FLandscapeTiledImage::GetTileResolution

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 33 · function

```
FIntPoint FLandscapeTiledImage::GetTileResolution() const
```

AST · строки 33–33

```
33 Возвращает TileResolution
```

<a id="sym-1051192"></a>

## FLandscapeTiledImage::GetSizeInTiles

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 34 · function

```
FIntPoint FLandscapeTiledImage::GetSizeInTiles() const
```

AST · строки 34–34

```
34 Возвращает SizeInTiles
```

<a id="sym-1051193"></a>

## FLandscapeTiledImage::GetResolution

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 36 · function

```
FIntPoint FLandscapeTiledImage::GetResolution() const
```

Возвращает результат FIntPoint с аргументами TileResolution.X * SizeInTiles.X, TileResolution.Y * SizeInTiles.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–37

```
37 Возвращает FIntPoint(TileResolution.X * SizeInTiles.X, TileResolution.Y * SizeInTiles.Y)
```

<a id="sym-1051194"></a>

## FLandscapeTiledImage::FindFiles

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 39 · prototype

```
void FLandscapeTiledImage::FindFiles(const TCHAR * FilenamePattern,TArray<FString> & OutPaths)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051185)

<a id="sym-1051195"></a>

## FLandscapeTiledImage::Read

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 42 · function

```
void FLandscapeTiledImage::Read(TArray<T> & OutImageData,bool bFlipYAxis=false) const
```

AST · строки 42–46

```
44 Объявляет — const FIntPoint Resolution = GetResolution();
45 Вызывает ReadRegion(FIntRect(0, 0, Resolution.X, Resolution.Y), OutImageData, bFlipYAxis)
```

<a id="sym-1051196"></a>

## FLandscapeTiledImage::CheckTiledNamePath

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 48 · prototype

```
bool FLandscapeTiledImage::CheckTiledNamePath(const FString & Filename,FString & OutTiledFilenamePattern)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051186)

<a id="sym-1051197"></a>

## FLandscapeTiledImage::ReadRegion

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 51 · function

```
FLandscapeFileInfo FLandscapeTiledImage::ReadRegion(const FIntRect & Region,TArray<T> & OutImageData,bool bFlipYAxis=false,T DefaultValue=LandscapeImageTraits<T>::DefaultValue ()) const
```

AST · строки 51–116

```
53 Вызывает OutImageData.Init(DefaultValue, Region.Height() * Region.Width())
55 Объявляет — int32 MinTileX = Region.Min.X / TileResolution.X;
56 Объявляет — int32 MinTileY = Region.Min.Y / TileResolution.Y;
58 Объявляет — int32 MaxTileX = Region.Max.X / TileResolution.X;
59 Объявляет — int32 MaxTileY = Region.Max.Y / TileResolution.Y;
61 Цикл — for (int32 TileY = MinTileY; TileY <= MaxTileY; ++TileY)
63   Цикл — for (int32 TileX = MinTileX; TileX <= MaxTileX; ++TileX)
65     Объявляет — const FIntPoint TileMin(TileX * TileResolution.X, TileY * TileResolution.Y);
67     Объявляет — const FString* TileFilename = TileFilenames.Find(FIntPoint(TileX, TileY));
68     Если (TileFilename)
70       Объявляет — FLandscapeImageDataRef ImageData;
71       Объявляет — FLandscapeImageFileCache& LandscapeImageFileCache = FModuleManager::GetModuleChecked<ILandscapeEditorModule>("LandscapeEditor").GetImageFileCache();
72       Объявляет — FLandscapeFileInfo TileResult = LandscapeImageFileCache.FindImage<T>(**TileFilename, ImageData);
74       Если (TileResult.ResultCode == ELandscapeImportResult::Error)
76         Возвращает TileResult
79       Объявляет — const uint8* TileData = ImageData.Data->GetData();
81       Объявляет — FIntRect TileRegion = Region;
82       Обновляет TileRegion операцией -= с TileMin
83       Вызывает TileRegion.Clip(FIntRect(0, 0, TileResolution.X, TileResolution.Y))
85       Цикл — for (int32 Y = 0; Y < TileRegion.Height(); ++Y)
87         Цикл — for (int32 X = 0; X < TileRegion.Width(); ++X)
89           Объявляет — const FIntPoint TileCoord = FIntPoint(X, Y) + TileRegion.Min;
90           Объявляет — const FIntPoint OutCoord = TileCoord + TileMin - Region.Min;
92           Объявляет — const int32 SrcY = bFlipYAxis ? TileResolution.Y - TileCoord.Y - 1 : TileCoord.Y;
94           Объявляет — T& Dest = OutImageData[OutCoord.Y * Region.Width() + OutCoord.X];
95           Объявляет — const uint8* Src = &TileData[ImageData.BytesPerPixel * (SrcY * TileResolution.X + TileCoord.X)];
97           Если (sizeof(T) == ImageData.BytesPerPixel)
99             Записывает в Dest значение *(reinterpret_cast<const T*>(Src))
101           Иначе
101             Если (ImageData.BytesPerPixel == 2 && sizeof(T) == 1)
103               Записывает в Dest значение *(reinterpret_cast<const uint16*>(Src)) >> 8
105             Иначе
107               Записывает в Dest значение *Src
115 Возвращает FLandscapeFileInfo()
```

<a id="sym-1051198"></a>

## FLandscapeTiledImage::GetTokenRegex

Source/Editor/LandscapeEditor/Private/LandscapeTiledImage.h, строка 121 · prototype

```
FString FLandscapeTiledImage::GetTokenRegex(const FString & Prefix)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051179)

<a id="sym-1051199"></a>

## SFlattenHeightEyeDropperButton::Construct

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.cpp, строка 14 · function

```
void SFlattenHeightEyeDropperButton::Construct(const FArguments & InArgs)
```

AST · строки 14–53

```
16 Записывает в OnBegin значение InArgs._OnBegin
17 Записывает в OnComplete значение InArgs._OnComplete
18 Записывает в bWasClickActivated значение false
19 Записывает в bIsOverButton значение false
23 Вызывает SButton::Construct( SButton::FArguments() .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(1.0f) .OnClicked(this, &SFlattenHeightEyeDropperButton::OnClicked) .OnHovered(this, &SFlattenHeightEyeDropperButton::OnMouseHovered) .OnUnhovered(this, &SFlattenHeightEyeDropperButton::OnMouseUnhovered) [ SNew(SOverlay) + SOverlay::Slot() .Padding(FMargin(1.0f, 0.0f)) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("ColorPicker.EyeDropper")) .ToolTipText(LOCTEXT("EyeDropperButton_ToolTip", "Activates the eye dropper for selecting a landscape height.")) ] + SOverlay::Slot() [ SNew(STextBlock) .Text(LOCTEXT("EscapeCue", "Esc")) .ToolTipText(LOCTEXT("EyeDropperEscapeCue_ToolTip", "Hit Escape key to stop the eye dropper")) .Visibility(this, &SFlattenHeightEyeDropperButton::GetEscapeTextVisibility) ] ] )
51 Вызывает FSlateApplication::Get().OnApplicationPreInputKeyDownListener().AddRaw(this, &SFlattenHeightEyeDropperButton::OnApplicationPreInputKeyDownListener)
52 Вызывает FSlateApplication::Get().OnApplicationMousePreInputButtonDownListener().AddRaw(this, &SFlattenHeightEyeDropperButton::OnApplicationMousePreInputButtonDownListener)
```

<a id="sym-1051200"></a>

## SFlattenHeightEyeDropperButton::~SFlattenHeightEyeDropperButton

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.cpp, строка 55 · function

```
SFlattenHeightEyeDropperButton::~SFlattenHeightEyeDropperButton()
```

AST · строки 55–62

```
57 Если (FSlateApplication::IsInitialized())
59   Вызывает FSlateApplication::Get().OnApplicationPreInputKeyDownListener().RemoveAll(this)
60   Вызывает FSlateApplication::Get().OnApplicationMousePreInputButtonDownListener().RemoveAll(this)
```

<a id="sym-1051201"></a>

## SFlattenHeightEyeDropperButton::OnApplicationPreInputKeyDownListener

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.cpp, строка 64 · function

```
void SFlattenHeightEyeDropperButton::OnApplicationPreInputKeyDownListener(const FKeyEvent & InKeyEvent)
```

AST · строки 64–76

```
66 Если (InKeyEvent.GetKey() == EKeys::Escape && bWasClickActivated)
68   Записывает в bWasClickActivated значение false
71   Вызывает FSlateApplication::Get().QueryCursor()
73   Объявляет — bool bCancelled = true;
74   Вызывает OnComplete.ExecuteIfBound(bCancelled)
```

<a id="sym-1051202"></a>

## SFlattenHeightEyeDropperButton::OnApplicationMousePreInputButtonDownListener

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.cpp, строка 78 · function

```
void SFlattenHeightEyeDropperButton::OnApplicationMousePreInputButtonDownListener(const FPointerEvent & MouseEvent)
```

AST · строки 78–90

```
80 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bWasClickActivated && !bIsOverButton)
82   Записывает в bWasClickActivated значение false
85   Вызывает FSlateApplication::Get().QueryCursor()
87   Объявляет — bool bCancelled = false;
88   Вызывает OnComplete.ExecuteIfBound(bCancelled)
```

<a id="sym-1051203"></a>

## SFlattenHeightEyeDropperButton::OnClicked

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.cpp, строка 92 · function

```
FReply SFlattenHeightEyeDropperButton::OnClicked()
```

AST · строки 92–107

```
94 Если (bWasClickActivated)
96   Записывает в bWasClickActivated значение false
97   Объявляет — const bool bCancelled = false;
98   Вызывает OnComplete.ExecuteIfBound(bCancelled)
100 Иначе
102   Записывает в bWasClickActivated значение true
103   Вызывает OnBegin.ExecuteIfBound()
106 Возвращает FReply::Handled()
```

<a id="sym-1051204"></a>

## SFlattenHeightEyeDropperButton::OnMouseHovered

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.cpp, строка 109 · function

```
void SFlattenHeightEyeDropperButton::OnMouseHovered()
```

Выполняет присваивание bIsOverButton из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в bIsOverButton значение true
```

<a id="sym-1051205"></a>

## SFlattenHeightEyeDropperButton::OnMouseUnhovered

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.cpp, строка 114 · function

```
void SFlattenHeightEyeDropperButton::OnMouseUnhovered()
```

Выполняет присваивание bIsOverButton из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в bIsOverButton значение false
```

<a id="sym-1051206"></a>

## SFlattenHeightEyeDropperButton::GetEscapeTextVisibility

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.cpp, строка 119 · function

```
EVisibility SFlattenHeightEyeDropperButton::GetEscapeTextVisibility() const
```

AST · строки 119–127

```
122 Если (bWasClickActivated)
124   Возвращает EVisibility::Visible
126 Возвращает EVisibility::Hidden
```

<a id="sym-1051207"></a>

## SFlattenHeightEyeDropperButton::~SFlattenHeightEyeDropperButton

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.h, строка 18 · prototype

```
SFlattenHeightEyeDropperButton::~SFlattenHeightEyeDropperButton()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051200)

<a id="sym-1051208"></a>

## SFlattenHeightEyeDropperButton::SLATE_BEGIN_ARGS

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.h, строка 20 · function

```
SFlattenHeightEyeDropperButton::SLATE_BEGIN_ARGS(SFlattenHeightEyeDropperButton)
```

AST · строки 20–23

```
21 Инициализирует — : _OnBegin() , _OnComplete()
23 Пустое тело функции.
```

<a id="sym-1051209"></a>

## SFlattenHeightEyeDropperButton::SLATE_EVENT

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.h, строка 26 · prototype

```
SFlattenHeightEyeDropperButton::SLATE_EVENT(FSimpleDelegate,OnBegin)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked when the dropper goes from inactive to active
```

<a id="sym-1051210"></a>

## SFlattenHeightEyeDropperButton::OnClicked

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.h, строка 37 · prototype

```
FReply SFlattenHeightEyeDropperButton::OnClicked()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051203)

<a id="sym-1051211"></a>

## SFlattenHeightEyeDropperButton::OnMouseHovered

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.h, строка 38 · prototype

```
void SFlattenHeightEyeDropperButton::OnMouseHovered()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051204)

<a id="sym-1051212"></a>

## SFlattenHeightEyeDropperButton::OnMouseUnhovered

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.h, строка 39 · prototype

```
void SFlattenHeightEyeDropperButton::OnMouseUnhovered()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051205)

<a id="sym-1051213"></a>

## SFlattenHeightEyeDropperButton::GetEscapeTextVisibility

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.h, строка 41 · prototype

```
EVisibility SFlattenHeightEyeDropperButton::GetEscapeTextVisibility() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051206)

<a id="sym-1051214"></a>

## SFlattenHeightEyeDropperButton::OnApplicationPreInputKeyDownListener

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.h, строка 43 · prototype

```
void SFlattenHeightEyeDropperButton::OnApplicationPreInputKeyDownListener(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051201)

<a id="sym-1051215"></a>

## SFlattenHeightEyeDropperButton::OnApplicationMousePreInputButtonDownListener

Source/Editor/LandscapeEditor/Private/SFlattenHeightEyeDropperButton.h, строка 44 · prototype

```
void SFlattenHeightEyeDropperButton::OnApplicationMousePreInputButtonDownListener(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051202)

<a id="sym-1051216"></a>

## SLandscapeAssetThumbnail::Construct

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 29 · function

```
void SLandscapeAssetThumbnail::Construct(const FArguments & InArgs,UObject * Asset,TSharedRef<FAssetThumbnailPool> ThumbnailPool,const FName & ClassThumbnailBrushOverride)
```

AST · строки 29–69

```
31 Объявляет — FIntPoint ThumbnailSize = InArgs._ThumbnailSize;
33 Записывает в AssetThumbnail значение MakeShareable(new FAssetThumbnail(Asset, ThumbnailSize.X, ThumbnailSize.Y, ThumbnailPool))
34 Записывает в OnAccessAsset значение InArgs._OnAccessAsset
36 Объявляет — FAssetThumbnailConfig AssetThumbnailConfig;
37 Записывает в AssetThumbnailConfig.ShowAssetColor значение false
40 Если (Asset == nullptr)
42   Записывает в AssetThumbnailConfig.bForceGenericThumbnail значение true
43   Записывает в AssetThumbnailConfig.ClassThumbnailBrushOverride значение ClassThumbnailBrushOverride
44   Записывает в AssetThumbnailConfig.bAllowHintText значение false
45   Записывает в AssetThumbnailConfig.AlwaysExpandTooltip значение false
46   Записывает в AssetThumbnailConfig.AllowAssetStatusThumbnailOverlay значение false
47   Записывает в AssetThumbnailConfig.ThumbnailLabel значение EThumbnailLabel::Type::NoLabel
50 Объявляет — TSharedRef<SWidget> AssetThumbnailWidget = AssetThumbnail->MakeThumbnailWidget(AssetThumbnailConfig);
53 Вызывает AssetThumbnailWidget->SetToolTip(TSharedPtr<IToolTip>())
55 Операция — ChildSlot [ SNew(SBox) .WidthOverride(static_cast<float>(ThumbnailSize.X)) .HeightOverride(static_cast<float>(ThumbnailSize.Y)) [ AssetThumbnailWidget ] ]
65 Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(Asset))
67   Вызывает UMaterial::OnMaterialCompilationFinished().AddSP(this, &SLandscapeAssetThumbnail::OnMaterialCompilationFinished)
```

<a id="sym-1051217"></a>

## SLandscapeAssetThumbnail::~SLandscapeAssetThumbnail

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 71 · function

```
SLandscapeAssetThumbnail::~SLandscapeAssetThumbnail()
```

AST · строки 71–74

```
73 Вызывает UMaterial::OnMaterialCompilationFinished().RemoveAll(this)
```

<a id="sym-1051218"></a>

## SLandscapeAssetThumbnail::OnMaterialCompilationFinished

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 76 · function

```
void SLandscapeAssetThumbnail::OnMaterialCompilationFinished(UMaterialInterface * MaterialInterface)
```

AST · строки 76–87

```
78 Объявляет — UMaterialInterface* MaterialAsset = Cast<UMaterialInterface>(AssetThumbnail->GetAsset());
79 Если (MaterialAsset)
81   Если (MaterialAsset->IsDependent(MaterialInterface))
84     Вызывает AssetThumbnail->SetAsset(AssetThumbnail->GetAsset())
```

<a id="sym-1051219"></a>

## SLandscapeAssetThumbnail::SetAsset

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 89 · function

```
void SLandscapeAssetThumbnail::SetAsset(UObject * Asset)
```

Передаёт управление AssetThumbnail->SetAsset с аргументами Asset. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает AssetThumbnail->SetAsset(Asset)
```

<a id="sym-1051220"></a>

## SLandscapeAssetThumbnail::OnMouseButtonDoubleClick

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 94 · function

```
FReply SLandscapeAssetThumbnail::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 94–107

```
96 Если (InMyGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition()))
98   Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && OnAccessAsset.IsBound())
100     Если (OnAccessAsset.Execute(AssetThumbnail->GetAsset()))
102       Возвращает FReply::Handled()
106 Возвращает FReply::Unhandled()
```

<a id="sym-1051221"></a>

## FLandscapeToolKit::Init

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 113 · function

```
void FLandscapeToolKit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost)
```

AST · строки 113–174

```
115 Объявляет — auto NameToCommandMap = FLandscapeEditorCommands::Get().NameToCommandMap;
117 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
118 Объявляет — TSharedRef<FUICommandList> CommandList = LandscapeEdMode->GetUICommandList();
120 Операция — #define MAP_MODE(ModeName) CommandList->MapAction(NameToCommandMap.FindChecked(ModeName), FUIAction(FExecuteAction::CreateSP(this, &FLandscapeToolKit::OnChangeMode, FName(ModeName)), FCanExecuteAction::CreateSP(this, &FLandscapeToolKit::IsModeEnabled, FName(ModeName)), FIsActionChecked::CreateSP(this, &FLandscapeToolKit::IsModeActive, FName(ModeName))));
121 Вызывает MAP_MODE("ToolMode_Manage")
122 Вызывает MAP_MODE("ToolMode_Sculpt")
123 Вызывает MAP_MODE("ToolMode_Paint")
124 Операция — #undef MAP_MODE
126 Операция — #define MAP_TOOL(ToolName) CommandList->MapAction(NameToCommandMap.FindChecked("Tool_" ToolName), FUIAction(FExecuteAction::CreateSP(this, &FLandscapeToolKit::OnChangeTool, FName(ToolName)), FCanExecuteAction::CreateSP(this, &FLandscapeToolKit::IsToolEnabled, FName(ToolName)), FIsActionChecked::CreateSP(this, &FLandscapeToolKit::IsToolActive, FName(ToolName))));
127 Вызывает MAP_TOOL("NewLandscape")
128 Вызывает MAP_TOOL("ResizeLandscape")
129 Вызывает MAP_TOOL("ImportExport")
131 Вызывает MAP_TOOL("Sculpt")
132 Вызывает MAP_TOOL("Erase")
133 Вызывает MAP_TOOL("Paint")
134 Вызывает MAP_TOOL("Smooth")
135 Вызывает MAP_TOOL("Flatten")
136 Вызывает MAP_TOOL("Ramp")
137 Вызывает MAP_TOOL("Erosion")
138 Вызывает MAP_TOOL("HydraErosion")
139 Вызывает MAP_TOOL("Noise")
140 Вызывает MAP_TOOL("Visibility")
141 Вызывает MAP_TOOL("BlueprintBrush")
143 Вызывает MAP_TOOL("Select")
144 Вызывает MAP_TOOL("AddComponent")
145 Вызывает MAP_TOOL("DeleteComponent")
146 Вызывает MAP_TOOL("MoveToLevel")
148 Вызывает MAP_TOOL("Mask")
149 Вызывает MAP_TOOL("CopyPaste")
150 Вызывает MAP_TOOL("Mirror")
152 Вызывает MAP_TOOL("Splines")
153 Операция — #undef MAP_TOOL
155 Операция — #define MAP_BRUSH_SET(BrushSetName) CommandList->MapAction(NameToCommandMap.FindChecked(BrushSetName), FUIAction(FExecuteAction::CreateSP(this, &FLandscapeToolKit::OnChangeBrushSet, FName(BrushSetName)), FCanExecuteAction::CreateSP(this, &FLandscapeToolKit::IsBrushSetEnabled, FName(BrushSetName)), FIsActionChecked::CreateSP(this, &FLandscapeToolKit::IsBrushSetActive, FName(BrushSetName))));
156 Вызывает MAP_BRUSH_SET("BrushSet_Circle")
157 Вызывает MAP_BRUSH_SET("BrushSet_Alpha")
158 Вызывает MAP_BRUSH_SET("BrushSet_Pattern")
159 Вызывает MAP_BRUSH_SET("BrushSet_Component")
160 Вызывает MAP_BRUSH_SET("BrushSet_Gizmo")
161 Операция — #undef MAP_BRUSH_SET
163 Операция — #define MAP_BRUSH(BrushName) CommandList->MapAction(NameToCommandMap.FindChecked(BrushName), FUIAction(FExecuteAction::CreateSP(this, &FLandscapeToolKit::OnChangeBrush, FName(BrushName)), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLandscapeToolKit::IsBrushActive, FName(BrushName))));
164 Вызывает MAP_BRUSH("Circle_Smooth")
165 Вызывает MAP_BRUSH("Circle_Linear")
166 Вызывает MAP_BRUSH("Circle_Spherical")
167 Вызывает MAP_BRUSH("Circle_Tip")
168 Операция — #undef MAP_BRUSH
170 Записывает в LandscapeEditorWidgets значение SNew(SLandscapeEditor, SharedThis(this))
171 Записывает в BrushesWidgets значение StaticCastSharedRef<FLandscapeEditorDetails>(FLandscapeEditorDetails::MakeInstance())
173 Вызывает FModeToolkit::Init(InitToolkitHost)
```

<a id="sym-1051222"></a>

## FLandscapeToolKit::GetToolkitFName

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 176 · function

```
FName FLandscapeToolKit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "LandscapeEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает FName("LandscapeEditor")
```

<a id="sym-1051223"></a>

## FLandscapeToolKit::GetBaseToolkitName

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 181 · function

```
FText FLandscapeToolKit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitName", "Landscape". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает LOCTEXT("ToolkitName", "Landscape")
```

<a id="sym-1051224"></a>

## FLandscapeToolKit::GetEditorMode

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 186 · function

```
FEdModeLandscape * FLandscapeToolKit::GetEditorMode() const
```

AST · строки 186–189

```
188 Возвращает (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)
```

<a id="sym-1051225"></a>

## FLandscapeToolKit::GetInlineContent

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 191 · function

```
TSharedPtr<SWidget> FLandscapeToolKit::GetInlineContent() const
```

AST · строки 191–194

```
193 Возвращает LandscapeEditorWidgets
```

<a id="sym-1051226"></a>

## FLandscapeToolKit::GetToolPaletteNames

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 198 · function

```
void FLandscapeToolKit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

Выполняет присваивание InPaletteName из PaletteNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в InPaletteName значение PaletteNames
```

<a id="sym-1051227"></a>

## FLandscapeToolKit::GetToolPaletteDisplayName

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 203 · function

```
FText FLandscapeToolKit::GetToolPaletteDisplayName(FName PaletteName) const
```

AST · строки 203–220

```
206 Если (PaletteName == LandscapeEditorNames::Manage)
208   Возвращает LOCTEXT("Mode.Manage", "Manage")
210 Иначе
210   Если (PaletteName == LandscapeEditorNames::Sculpt)
212     Возвращает LOCTEXT("Mode.Sculpt", "Sculpt")
214   Иначе
214     Если (PaletteName == LandscapeEditorNames::Paint)
216       Возвращает LOCTEXT("Mode.Paint", "Paint")
219 Возвращает FText()
```

<a id="sym-1051228"></a>

## FLandscapeToolKit::BuildToolPalette

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 222 · function

```
void FLandscapeToolKit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolBarBuilder)
```

AST · строки 222–274

```
224 Объявляет — auto Commands = FLandscapeEditorCommands::Get();
225 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
226 Объявляет — const ULandscapeSettings* Settings = GetDefault<ULandscapeSettings>();
228 Если (PaletteName == LandscapeEditorNames::Manage)
230   Вызывает ToolBarBuilder.BeginSection("Manage")
232   Вызывает ToolBarBuilder.AddToolBarButton(Commands.NewLandscape)
233   Вызывает ToolBarBuilder.AddToolBarButton(Commands.ImportExportTool)
234   Вызывает ToolBarBuilder.AddToolBarButton(Commands.SelectComponentTool)
235   Вызывает ToolBarBuilder.AddToolBarButton(Commands.AddComponentTool)
236   Вызывает ToolBarBuilder.AddToolBarButton(Commands.DeleteComponentTool)
237   Вызывает ToolBarBuilder.AddToolBarButton(Commands.MoveToLevelTool)
238   Вызывает ToolBarBuilder.AddToolBarButton(Commands.ResizeLandscape)
239   Вызывает ToolBarBuilder.AddToolBarButton(Commands.SplineTool)
240   Если (Settings->AreBlueprintToolsAllowed())
242     Вызывает ToolBarBuilder.AddToolBarButton(Commands.BlueprintBrushTool)
246 Иначе
246   Если (PaletteName == LandscapeEditorNames::Sculpt)
249     Вызывает ToolBarBuilder.AddToolBarButton(Commands.SculptTool)
250     Вызывает ToolBarBuilder.AddToolBarButton(Commands.EraseTool)
251     Вызывает ToolBarBuilder.AddToolBarButton(Commands.SmoothTool)
252     Вызывает ToolBarBuilder.AddToolBarButton(Commands.FlattenTool)
253     Вызывает ToolBarBuilder.AddToolBarButton(Commands.RampTool)
254     Вызывает ToolBarBuilder.AddToolBarButton(Commands.ErosionTool)
255     Вызывает ToolBarBuilder.AddToolBarButton(Commands.HydroErosionTool)
256     Вызывает ToolBarBuilder.AddToolBarButton(Commands.NoiseTool)
257     Вызывает ToolBarBuilder.AddToolBarButton(Commands.VisibilityTool)
259     Вызывает ToolBarBuilder.AddToolBarButton(Commands.MirrorTool)
260     Вызывает ToolBarBuilder.AddToolBarButton(Commands.RegionCopyPasteTool)
262     Вызывает ToolBarBuilder.AddToolBarButton(Commands.RegionSelectTool)
265   Иначе
265     Если (PaletteName == LandscapeEditorNames::Paint)
267       Вызывает ToolBarBuilder.AddToolBarButton(Commands.PaintTool)
268       Вызывает ToolBarBuilder.AddToolBarButton(Commands.SmoothTool)
269       Вызывает ToolBarBuilder.AddToolBarButton(Commands.FlattenTool)
270       Вызывает ToolBarBuilder.AddToolBarButton(Commands.NoiseTool)
271       Вызывает ToolBarBuilder.AddToolBarButton(Commands.RegionSelectTool)
```

<a id="sym-1051229"></a>

## FLandscapeToolKit::OnToolPaletteChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 276 · function

```
void FLandscapeToolKit::OnToolPaletteChanged(FName PaletteName)
```

AST · строки 276–290

```
278 Если (PaletteName == LandscapeEditorNames::Manage && !IsModeActive(LandscapeEditorNames::Manage ))
280   Вызывает OnChangeMode(LandscapeEditorNames::Manage)
282 Иначе
282   Если (PaletteName == LandscapeEditorNames::Sculpt && !IsModeActive(LandscapeEditorNames::Sculpt ))
284     Вызывает OnChangeMode(LandscapeEditorNames::Sculpt)
286   Иначе
286     Если (PaletteName == LandscapeEditorNames::Paint && !IsModeActive(LandscapeEditorNames::Paint ))
288       Вызывает OnChangeMode(LandscapeEditorNames::Paint)
```

<a id="sym-1051230"></a>

## FLandscapeToolKit::GetActiveToolDisplayName

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 292 · function

```
FText FLandscapeToolKit::GetActiveToolDisplayName() const
```

AST · строки 292–300

```
294 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
295 Если (LandscapeEdMode && LandscapeEdMode->CurrentTool)
297   Возвращает LandscapeEdMode->CurrentTool->GetDisplayName()
299 Возвращает FText::GetEmpty()
```

<a id="sym-1051231"></a>

## FLandscapeToolKit::GetActiveToolMessage

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 302 · function

```
FText FLandscapeToolKit::GetActiveToolMessage() const
```

AST · строки 302–310

```
304 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
305 Если (LandscapeEdMode && LandscapeEdMode->CurrentTool)
307   Возвращает LandscapeEdMode->CurrentTool->GetDisplayMessage()
309 Возвращает FText::GetEmpty()
```

<a id="sym-1051232"></a>

## FLandscapeToolKit::NotifyToolChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 312 · function

```
void FLandscapeToolKit::NotifyToolChanged()
```

Передаёт управление LandscapeEditorWidgets->NotifyToolChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает LandscapeEditorWidgets->NotifyToolChanged()
```

<a id="sym-1051233"></a>

## FLandscapeToolKit::NotifyBrushChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 317 · function

```
void FLandscapeToolKit::NotifyBrushChanged()
```

Передаёт управление LandscapeEditorWidgets->NotifyBrushChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает LandscapeEditorWidgets->NotifyBrushChanged()
```

<a id="sym-1051234"></a>

## FLandscapeToolKit::RefreshDetailPanel

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 322 · function

```
void FLandscapeToolKit::RefreshDetailPanel()
```

Передаёт управление LandscapeEditorWidgets->RefreshDetailPanel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает LandscapeEditorWidgets->RefreshDetailPanel()
```

<a id="sym-1051235"></a>

## FLandscapeToolKit::RefreshInspectedObjectsDetailPanel

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 327 · function

```
void FLandscapeToolKit::RefreshInspectedObjectsDetailPanel()
```

AST · строки 327–348

```
330 Если (TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin())
332   Объявляет — TSharedPtr<FTabManager> TabManagerPtr = ModeUILayerPtr->GetTabManager();
333   Если (!TabManagerPtr)
335     Завершает вызов без значения
337   Записывает в InspectedObjectsTab значение TabManagerPtr->TryInvokeTab(UAssetEditorUISubsystem::BottomLeftTabID)
340   Если (InspectedObjectsTab.IsValid())
343     Вызывает check(InspectedObjectsDetailsView != nullptr)
345     Вызывает InspectedObjectsDetailsView->RefreshDetailPanel()
```

<a id="sym-1051236"></a>

## FLandscapeToolKit::OnChangeMode

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 350 · function

```
void FLandscapeToolKit::OnChangeMode(FName ModeName)
```

AST · строки 350–357

```
352 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
353 Если (LandscapeEdMode)
355   Вызывает LandscapeEdMode->SetCurrentToolMode(ModeName)
```

<a id="sym-1051237"></a>

## FLandscapeToolKit::IsModeEnabled

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 359 · function

```
bool FLandscapeToolKit::IsModeEnabled(FName ModeName) const
```

AST · строки 359–372

```
361 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
362 Если (LandscapeEdMode)
365   Если (ModeName == LandscapeEditorNames::Manage || (LandscapeEdMode->GetLandscapeList().Num() > 0 && LandscapeEdMode->CanEditCurrentTarget()))
367     Возвращает true
371 Возвращает false
```

<a id="sym-1051238"></a>

## FLandscapeToolKit::IsModeActive

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 374 · function

```
bool FLandscapeToolKit::IsModeActive(FName ModeName) const
```

AST · строки 374–383

```
376 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
377 Если (LandscapeEdMode && LandscapeEdMode->CurrentToolMode)
379   Возвращает LandscapeEdMode->CurrentToolMode->ToolModeName == ModeName
382 Возвращает false
```

<a id="sym-1051239"></a>

## FLandscapeToolKit::OnChangeTool

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 385 · function

```
void FLandscapeToolKit::OnChangeTool(FName ToolName)
```

AST · строки 385–392

```
387 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
388 Если (LandscapeEdMode != nullptr)
390   Вызывает LandscapeEdMode->SetCurrentTool(ToolName)
```

<a id="sym-1051240"></a>

## FLandscapeToolKit::IsToolEnabled

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 394 · function

```
bool FLandscapeToolKit::IsToolEnabled(FName ToolName) const
```

AST · строки 394–422

```
396 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
397 Если (LandscapeEdMode != nullptr)
402   Если (LandscapeEdMode->IsGridBased() && (ToolName == "MoveToLevel" || ToolName == "ResizeLandscape"))
405     Возвращает false
409   Если (ToolName == "NewLandscape")
411     Возвращает true
415   Если (LandscapeEdMode->GetLandscapeList().Num() > 0 && LandscapeEdMode->CanEditCurrentTarget())
417     Возвращает true
421 Возвращает false
```

<a id="sym-1051241"></a>

## FLandscapeToolKit::IsToolActive

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 424 · function

```
bool FLandscapeToolKit::IsToolActive(FName ToolName) const
```

AST · строки 424–434

```
426 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
427 Если (LandscapeEdMode != nullptr && LandscapeEdMode->CurrentTool != nullptr)
429   Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
430   Возвращает CurrentToolName == ToolName
433 Возвращает false
```

<a id="sym-1051242"></a>

## FLandscapeToolKit::OnChangeBrushSet

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 436 · function

```
void FLandscapeToolKit::OnChangeBrushSet(FName BrushSetName)
```

AST · строки 436–443

```
438 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
439 Если (LandscapeEdMode != nullptr)
441   Вызывает LandscapeEdMode->SetCurrentBrushSet(BrushSetName)
```

<a id="sym-1051243"></a>

## FLandscapeToolKit::IsBrushSetEnabled

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 445 · function

```
bool FLandscapeToolKit::IsBrushSetEnabled(FName BrushSetName) const
```

AST · строки 445–456

```
447 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
448 Если (LandscapeEdMode && LandscapeEdMode->IsEditingEnabled() && LandscapeEdMode->CurrentTool )
452   Возвращает LandscapeEdMode->CurrentTool->ValidBrushes.Contains(BrushSetName)
455 Возвращает false
```

<a id="sym-1051244"></a>

## FLandscapeToolKit::IsBrushSetActive

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 458 · function

```
bool FLandscapeToolKit::IsBrushSetActive(FName BrushSetName) const
```

AST · строки 458–468

```
460 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
461 Если (LandscapeEdMode && LandscapeEdMode->LandscapeBrushSets.IsValidIndex(LandscapeEdMode->CurrentBrushSetIndex))
463   Объявляет — const FName CurrentBrushSetName = LandscapeEdMode->LandscapeBrushSets[LandscapeEdMode->CurrentBrushSetIndex].BrushSetName;
464   Возвращает CurrentBrushSetName == BrushSetName
467 Возвращает false
```

<a id="sym-1051245"></a>

## FLandscapeToolKit::OnChangeBrush

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 470 · function

```
void FLandscapeToolKit::OnChangeBrush(FName BrushName)
```

AST · строки 470–477

```
472 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
473 Если (LandscapeEdMode != nullptr)
475   Вызывает LandscapeEdMode->SetCurrentBrush(BrushName)
```

<a id="sym-1051246"></a>

## FLandscapeToolKit::IsBrushActive

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 479 · function

```
bool FLandscapeToolKit::IsBrushActive(FName BrushName) const
```

AST · строки 479–489

```
481 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
482 Если (LandscapeEdMode && LandscapeEdMode->CurrentBrush)
484   Объявляет — const FName CurrentBrushName = LandscapeEdMode->CurrentBrush->GetBrushName();
485   Возвращает CurrentBrushName == BrushName
488 Возвращает false
```

<a id="sym-1051247"></a>

## FLandscapeToolKit::RequestModeUITabs

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 491 · function

```
void FLandscapeToolKit::RequestModeUITabs()
```

AST · строки 491–509

```
493 Вызывает FModeToolkit::RequestModeUITabs()
494 Если (TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin())
496   Объявляет — TSharedPtr<FWorkspaceItem> MenuModeCategoryPtr = ModeUILayerPtr->GetModeMenuCategory();
498   Если (!MenuModeCategoryPtr)
500     Завершает вызов без значения
503   Записывает в InspectedObjectsTabInfo.OnSpawnTab значение FOnSpawnTab::CreateSP(SharedThis(this), &FLandscapeToolKit::CreateInspectedObjectsDetailsViewTab)
504   Записывает в InspectedObjectsTabInfo.TabLabel значение LOCTEXT("LandscapeModeDetailsViewToolboxTabLabel", "Landscape Details")
505   Записывает в InspectedObjectsTabInfo.TabTooltip значение LOCTEXT("LandscapeModeDetailsViewToolboxTabTooltipText", "Open the Landscape Details tab, which contains the landscape editor mode's inspected object details.")
506   Записывает в InspectedObjectsTabInfo.TabIcon значение GetEditorModeIcon()
507   Вызывает ModeUILayerPtr->SetModePanelInfo(UAssetEditorUISubsystem::BottomLeftTabID, InspectedObjectsTabInfo)
```

<a id="sym-1051248"></a>

## FLandscapeToolKit::InvokeUI

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 511 · function

```
void FLandscapeToolKit::InvokeUI()
```

Передаёт управление FModeToolkit::InvokeUI без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает FModeToolkit::InvokeUI()
```

<a id="sym-1051249"></a>

## FLandscapeToolKit::CreateInspectedObjectsDetailsViewTab

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 516 · function

```
TSharedRef<SDockTab> FLandscapeToolKit::CreateInspectedObjectsDetailsViewTab(const FSpawnTabArgs & Args)
```

AST · строки 516–532

```
518 Объявляет — TSharedPtr<SDockTab> CreatedTab = SNew(SDockTab) .Label(LOCTEXT("LandscapeDetailsTab", "Landscape Details")) .ToolTipText(LOCTEXT("LandscapeDetailsTabToolTip", "Landscape Details")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.0) [ SAssignNew(InspectedObjectsDetailsView, SLandscapeEditorInspectedDetailsView) ] ];
530 Записывает в InspectedObjectsTab значение CreatedTab
531 Возвращает CreatedTab.ToSharedRef()
```

<a id="sym-1051250"></a>

## SLandscapeEditor::Construct

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 537 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SLandscapeEditor::Construct(const FArguments & InArgs,TSharedRef<FLandscapeToolKit> InParentToolkit)
```

AST · строки 537–579

```
539 Записывает в ParentToolkit значение InParentToolkit
541 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
542 Объявляет — FDetailsViewArgs DetailsViewArgs;
543 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
544 Записывает в DetailsViewArgs.bAllowSearch значение false
546 Записывает в DetailsViewArgs.RightColumnMinWidth значение 35
548 Записывает в DetailsPanel значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
549 Вызывает DetailsPanel->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SLandscapeEditor::GetIsPropertyVisible))
551 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
552 Если (LandscapeEdMode)
554   Вызывает DetailsPanel->SetObject(LandscapeEdMode->UISettings)
557 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 5) [ SAssignNew(Error, SErrorText) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0) [ SNew(SVerticalBox) .IsEnabled(this, &SLandscapeEditor::GetLandscapeEditorIsEnabled) + SVerticalBox::Slot() .Padding(0) [ DetailsPanel.ToSharedRef() ] ] ]
```

<a id="sym-1051251"></a>

## SLandscapeEditor::GetEditorMode

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 582 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FEdModeLandscape * SLandscapeEditor::GetEditorMode() const
```

AST · строки 582–585

```
584 Возвращает (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)
```

<a id="sym-1051252"></a>

## SLandscapeEditor::GetErrorText

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 587 · function

```
FText SLandscapeEditor::GetErrorText() const
```

AST · строки 587–645

```
589 Объявляет — const FEdModeLandscape* LandscapeEdMode = GetEditorMode();
590 Если (LandscapeEdMode == nullptr)
592   Возвращает FText::GetEmpty()
595 Объявляет — ELandscapeEditingState EditState = LandscapeEdMode->GetEditingState();
596 Выбор ветви — switch (EditState)
598   Ветка ELandscapeEditingState::SIEWorld
601     Если (LandscapeEdMode->NewLandscapePreviewMode != ENewLandscapePreviewMode::None)
603       Возвращает LOCTEXT("IsSimulatingError_create", "Can't create landscape while simulating!")
605     Иначе
607       Возвращает LOCTEXT("IsSimulatingError_edit", "Can't edit landscape while simulating!")
610   Ветка ELandscapeEditingState::PIEWorld
612     Если (LandscapeEdMode->NewLandscapePreviewMode != ENewLandscapePreviewMode::None)
614       Возвращает LOCTEXT("IsPIEError_create", "Can't create landscape in PIE!")
616     Иначе
618       Возвращает LOCTEXT("IsPIEError_edit", "Can't edit landscape in PIE!")
621   Ветка ELandscapeEditingState::BadFeatureLevel
623     Если (LandscapeEdMode->NewLandscapePreviewMode != ENewLandscapePreviewMode::None)
625       Возвращает LOCTEXT("IsFLError_create", "Can't create landscape with a feature level less than SM5!")
627     Иначе
629       Возвращает LOCTEXT("IsFLError_edit", "Can't edit landscape with a feature level less than SM5!")
632   Ветка ELandscapeEditingState::NoLandscape
634     Возвращает LOCTEXT("NoLandscapeError", "No Landscape!")
636   Ветка ELandscapeEditingState::Enabled
638     Возвращает FText::GetEmpty()
640   Ветка default
641     Вызывает checkNoEntry()
644 Возвращает FText::GetEmpty()
```

<a id="sym-1051253"></a>

## SLandscapeEditor::GetLandscapeEditorIsEnabled

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 647 · function

```
bool SLandscapeEditor::GetLandscapeEditorIsEnabled() const
```

AST · строки 647–656

```
649 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
650 Если (LandscapeEdMode)
652   Вызывает Error->SetError(GetErrorText())
653   Возвращает LandscapeEdMode->GetEditingState() == ELandscapeEditingState::Enabled
655 Возвращает false
```

<a id="sym-1051254"></a>

## SLandscapeEditor::GetInspectedObjectsDetailsIsVisible

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 658 · function

```
bool SLandscapeEditor::GetInspectedObjectsDetailsIsVisible() const
```

AST · строки 658–665

```
660 Если (FEdModeLandscape* LandscapeEdMode = GetEditorMode())
662   Возвращает !LandscapeEdMode->GetInspectedObjects().IsEmpty()
664 Возвращает false
```

<a id="sym-1051255"></a>

## SLandscapeEditor::GetIsPropertyVisible

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 667 · function

```
bool SLandscapeEditor::GetIsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 667–670

```
669 Возвращает ParentToolkit.Pin()->GetIsPropertyVisibleFromProperty(PropertyAndParent.Property)
```

<a id="sym-1051256"></a>

## FLandscapeToolKit::GetIsPropertyVisibleFromProperty

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 672 · function

```
bool FLandscapeToolKit::GetIsPropertyVisibleFromProperty(const FProperty & Property) const
```

AST · строки 672–756

```
674 Объявляет — FEdModeLandscape* LandscapeEdMode = GetEditorMode();
676 Если (LandscapeEdMode != nullptr && LandscapeEdMode->CurrentTool != nullptr)
679   Если (LandscapeEdMode->CurrentTool->GetToolName() != FName("NewLandscape") && !LandscapeEdMode->CanEditCurrentTarget())
682     Возвращает false
685   Если (Property.HasMetaData("ShowForMask"))
687     Объявляет — const bool bMaskEnabled = LandscapeEdMode->CurrentTool && LandscapeEdMode->CurrentTool->SupportsMask() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo.IsValid() && LandscapeEdMode->CurrentToolTarget.LandscapeInfo->SelectedRegion.Num() > 0;
692     Если (bMaskEnabled)
694       Возвращает true
697   Если (Property.HasMetaData("ShowForTools"))
699     Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
701     Объявляет — TArray<FString> ShowForTools;
702     Вызывает Property.GetMetaData("ShowForTools").ParseIntoArray(ShowForTools, TEXT(","), true)
703     Если (!ShowForTools.Contains(CurrentToolName.ToString()))
705       Возвращает false
708   Если (Property.HasMetaData("ShowForBrushes") && LandscapeEdMode->LandscapeBrushSets.IsValidIndex(LandscapeEdMode->CurrentBrushSetIndex))
710     Объявляет — const FName CurrentBrushSetName = LandscapeEdMode->LandscapeBrushSets[LandscapeEdMode->CurrentBrushSetIndex].BrushSetName;
713     Объявляет — TArray<FString> ShowForBrushes;
714     Вызывает Property.GetMetaData("ShowForBrushes").ParseIntoArray(ShowForBrushes, TEXT(","), true)
715     Если (!ShowForBrushes.Contains(CurrentBrushSetName.ToString()))
718       Возвращает false
721   Если (Property.HasMetaData("ShowForTargetTypes"))
723     Объявляет — static const TCHAR* TargetTypeNames[] = { TEXT("Heightmap"), TEXT("Weightmap"), TEXT("Visibility") };
725     Объявляет — TArray<FString> ShowForTargetTypes;
726     Вызывает Property.GetMetaData("ShowForTargetTypes").ParseIntoArray(ShowForTargetTypes, TEXT(","), true)
728     Объявляет — const ELandscapeToolTargetType CurrentTargetType = LandscapeEdMode->CurrentToolTarget.TargetType;
731     Если ((CurrentTargetType == ELandscapeToolTargetType::Invalid) && (ShowForTargetTypes.FindByKey(TargetTypeNames[static_cast<uint8>(ELandscapeToolTargetType::Weightmap)]) != nullptr))
734       Возвращает true
737     Иначе
737       Если ((CurrentTargetType == ELandscapeToolTargetType::Invalid) || (ShowForTargetTypes.FindByKey(TargetTypeNames[static_cast<uint8>(CurrentTargetType)]) == nullptr))
740         Возвращает false
743   Если (Property.HasMetaData("ShowForBlueprintBrushTool"))
745     Объявляет — const FName CurrentToolName = LandscapeEdMode->CurrentTool->GetToolName();
747     Если (CurrentToolName != TEXT("BlueprintBrush"))
749       Возвращает false
752   Возвращает true
755 Возвращает false
```

<a id="sym-1051257"></a>

## SLandscapeEditor::NotifyToolChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 758 · function

```
void SLandscapeEditor::NotifyToolChanged()
```

Передаёт управление RefreshDetailPanel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 758–761

```
760 Вызывает RefreshDetailPanel()
```

<a id="sym-1051258"></a>

## SLandscapeEditor::NotifyBrushChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 763 · function

```
void SLandscapeEditor::NotifyBrushChanged()
```

Передаёт управление RefreshDetailPanel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 763–766

```
765 Вызывает RefreshDetailPanel()
```

<a id="sym-1051259"></a>

## SLandscapeEditor::RefreshDetailPanel

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 768 · function

```
void SLandscapeEditor::RefreshDetailPanel()
```

AST · строки 768–775

```
770 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode())
773   Вызывает DetailsPanel->SetObject(LandscapeEdMode->UISettings, true)
```

<a id="sym-1051260"></a>

## SLandscapeEditorInspectedDetailsView::Construct

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 779 · function

```
void SLandscapeEditorInspectedDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 779–812

```
781 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
783 Объявляет — FDetailsViewArgs DetailsViewArgs;
784 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
785 Записывает в DetailsViewArgs.bAllowSearch значение false
786 Записывает в DetailsViewArgs.bShowScrollBar значение true
787 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
789 Записывает в DetailsViewArgs.RightColumnMinWidth значение 35
791 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
793 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(10.f, 6.f, 0.f, 4.f) .AutoHeight() [ DetailsView->GetNameAreaWidget().ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ DetailsView.ToSharedRef() ] ]
811 Вызывает RefreshDetailPanel()
```

<a id="sym-1051261"></a>

## SLandscapeEditorInspectedDetailsView::GetEditorMode

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 814 · function

```
FEdModeLandscape * SLandscapeEditorInspectedDetailsView::GetEditorMode() const
```

AST · строки 814–817

```
816 Возвращает (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape)
```

<a id="sym-1051262"></a>

## SLandscapeEditorInspectedDetailsView::RefreshDetailPanel

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.cpp, строка 819 · function

```
void SLandscapeEditorInspectedDetailsView::RefreshDetailPanel()
```

AST · строки 819–825

```
821 Если (const FEdModeLandscape* LandscapeEdMode = GetEditorMode())
823   Вызывает DetailsView->SetObjects(LandscapeEdMode->GetInspectedObjects())
```

<a id="sym-1051263"></a>

## SLandscapeAssetThumbnail::SLATE_BEGIN_ARGS

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 28 · function

```
SLandscapeAssetThumbnail::SLATE_BEGIN_ARGS(SLandscapeAssetThumbnail)
```

AST · строки 28–29

```
29 Инициализирует — : _ThumbnailSize( 64,64 )
29 Пустое тело функции.
```

<a id="sym-1051264"></a>

## SLandscapeAssetThumbnail::SLATE_ARGUMENT

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 30 · prototype

```
SLandscapeAssetThumbnail::SLATE_ARGUMENT(FIntPoint,ThumbnailSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1051265"></a>

## SLandscapeAssetThumbnail::~SLandscapeAssetThumbnail

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 35 · prototype

```
SLandscapeAssetThumbnail::~SLandscapeAssetThumbnail()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051217)

<a id="sym-1051266"></a>

## SLandscapeAssetThumbnail::SetAsset

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 37 · prototype

```
void SLandscapeAssetThumbnail::SetAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051219)

<a id="sym-1051267"></a>

## SLandscapeAssetThumbnail::OnMouseButtonDoubleClick

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 38 · prototype

```
FReply SLandscapeAssetThumbnail::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051220)

<a id="sym-1051268"></a>

## SLandscapeAssetThumbnail::OnMaterialCompilationFinished

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 41 · prototype

```
void SLandscapeAssetThumbnail::OnMaterialCompilationFinished(UMaterialInterface * MaterialInterface)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051218)

<a id="sym-1051269"></a>

## FLandscapeToolKit::Init

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 61 · prototype

```
void FLandscapeToolKit::Init(const TSharedPtr<class IToolkitHost> & InitToolkitHost)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051221)

Комментарий исходника

```
Initializes the landscape mode toolkit
```

<a id="sym-1051270"></a>

## FLandscapeToolKit::GetToolkitFName

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 64 · prototype

```
FName FLandscapeToolKit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051222)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1051271"></a>

## FLandscapeToolKit::GetBaseToolkitName

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 65 · prototype

```
FText FLandscapeToolKit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051223)

<a id="sym-1051272"></a>

## FLandscapeToolKit::GetEditorMode

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 66 · prototype

```
FEdModeLandscape * FLandscapeToolKit::GetEditorMode() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051224)

<a id="sym-1051273"></a>

## FLandscapeToolKit::GetInlineContent

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 67 · prototype

```
TSharedPtr<SWidget> FLandscapeToolKit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051225)

<a id="sym-1051274"></a>

## FLandscapeToolKit::NotifyToolChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 69 · prototype

```
void FLandscapeToolKit::NotifyToolChanged()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051232)

<a id="sym-1051275"></a>

## FLandscapeToolKit::NotifyBrushChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 70 · prototype

```
void FLandscapeToolKit::NotifyBrushChanged()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051233)

<a id="sym-1051276"></a>

## FLandscapeToolKit::RefreshDetailPanel

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 71 · prototype

```
void FLandscapeToolKit::RefreshDetailPanel()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051234)

<a id="sym-1051277"></a>

## FLandscapeToolKit::RefreshInspectedObjectsDetailPanel

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 72 · prototype

```
void FLandscapeToolKit::RefreshInspectedObjectsDetailPanel()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051235)

<a id="sym-1051278"></a>

## FLandscapeToolKit::GetToolPaletteNames

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 75 · prototype

```
void FLandscapeToolKit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051226)

Комментарий исходника

```
Mode Toolbar Palettes *
```

<a id="sym-1051279"></a>

## FLandscapeToolKit::GetToolPaletteDisplayName

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 76 · prototype

```
FText FLandscapeToolKit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051227)

<a id="sym-1051280"></a>

## FLandscapeToolKit::BuildToolPalette

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 77 · prototype

```
void FLandscapeToolKit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051228)

<a id="sym-1051281"></a>

## FLandscapeToolKit::OnToolPaletteChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 78 · prototype

```
void FLandscapeToolKit::OnToolPaletteChanged(FName PaletteName)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051229)

<a id="sym-1051282"></a>

## FLandscapeToolKit::GetActiveToolDisplayName

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 81 · prototype

```
FText FLandscapeToolKit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051230)

Комментарий исходника

```
Modes Panel Header Information *
```

<a id="sym-1051283"></a>

## FLandscapeToolKit::GetActiveToolMessage

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 82 · prototype

```
FText FLandscapeToolKit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051231)

<a id="sym-1051284"></a>

## FLandscapeToolKit::GetIsPropertyVisibleFromProperty

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 84 · prototype

```
bool FLandscapeToolKit::GetIsPropertyVisibleFromProperty(const FProperty & Property) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051256)

<a id="sym-1051285"></a>

## FLandscapeToolKit::OnChangeMode

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 87 · prototype

```
void FLandscapeToolKit::OnChangeMode(FName ModeName)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051236)

<a id="sym-1051286"></a>

## FLandscapeToolKit::IsModeEnabled

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 88 · prototype

```
bool FLandscapeToolKit::IsModeEnabled(FName ModeName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051237)

<a id="sym-1051287"></a>

## FLandscapeToolKit::IsModeActive

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 89 · prototype

```
bool FLandscapeToolKit::IsModeActive(FName ModeName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051238)

<a id="sym-1051288"></a>

## FLandscapeToolKit::OnChangeTool

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 91 · prototype

```
void FLandscapeToolKit::OnChangeTool(FName ToolName)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051239)

<a id="sym-1051289"></a>

## FLandscapeToolKit::IsToolEnabled

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 92 · prototype

```
bool FLandscapeToolKit::IsToolEnabled(FName ToolName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051240)

<a id="sym-1051290"></a>

## FLandscapeToolKit::IsToolActive

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 93 · prototype

```
bool FLandscapeToolKit::IsToolActive(FName ToolName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051241)

<a id="sym-1051291"></a>

## FLandscapeToolKit::OnChangeBrushSet

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 95 · prototype

```
void FLandscapeToolKit::OnChangeBrushSet(FName BrushSetName)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051242)

<a id="sym-1051292"></a>

## FLandscapeToolKit::IsBrushSetEnabled

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 96 · prototype

```
bool FLandscapeToolKit::IsBrushSetEnabled(FName BrushSetName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051243)

<a id="sym-1051293"></a>

## FLandscapeToolKit::IsBrushSetActive

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 97 · prototype

```
bool FLandscapeToolKit::IsBrushSetActive(FName BrushSetName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051244)

<a id="sym-1051294"></a>

## FLandscapeToolKit::OnChangeBrush

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 99 · prototype

```
void FLandscapeToolKit::OnChangeBrush(FName BrushName)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051245)

<a id="sym-1051295"></a>

## FLandscapeToolKit::IsBrushActive

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 100 · prototype

```
bool FLandscapeToolKit::IsBrushActive(FName BrushName) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051246)

<a id="sym-1051296"></a>

## FLandscapeToolKit::RequestModeUITabs

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 103 · prototype

```
void FLandscapeToolKit::RequestModeUITabs()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051247)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-1051297"></a>

## FLandscapeToolKit::InvokeUI

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 104 · prototype

```
void FLandscapeToolKit::InvokeUI()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051248)

<a id="sym-1051298"></a>

## FLandscapeToolKit::CreateInspectedObjectsDetailsViewTab

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 106 · prototype

```
TSharedRef<SDockTab> FLandscapeToolKit::CreateInspectedObjectsDetailsViewTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051249)

<a id="sym-1051299"></a>

## SLandscapeEditor::SLATE_BEGIN_ARGS

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 125 · function

```
SLandscapeEditor::SLATE_BEGIN_ARGS(SLandscapeEditor)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1051300"></a>

## SLandscapeEditor::SLATE_END_ARGS

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 126 · prototype

```
SLandscapeEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1051301"></a>

## SLandscapeEditor::NotifyToolChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 130 · prototype

```
void SLandscapeEditor::NotifyToolChanged()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051257)

<a id="sym-1051302"></a>

## SLandscapeEditor::NotifyBrushChanged

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 131 · prototype

```
void SLandscapeEditor::NotifyBrushChanged()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051258)

<a id="sym-1051303"></a>

## SLandscapeEditor::RefreshDetailPanel

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 132 · prototype

```
void SLandscapeEditor::RefreshDetailPanel()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051259)

<a id="sym-1051304"></a>

## SLandscapeEditor::GetEditorMode

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 135 · prototype

```
class:FEdModeLandscape * SLandscapeEditor::GetEditorMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1051305"></a>

## SLandscapeEditor::GetErrorText

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 137 · prototype

```
FText SLandscapeEditor::GetErrorText() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051252)

<a id="sym-1051306"></a>

## SLandscapeEditor::GetLandscapeEditorIsEnabled

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 139 · prototype

```
bool SLandscapeEditor::GetLandscapeEditorIsEnabled() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051253)

<a id="sym-1051307"></a>

## SLandscapeEditor::GetInspectedObjectsDetailsIsVisible

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 140 · prototype

```
bool SLandscapeEditor::GetInspectedObjectsDetailsIsVisible() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051254)

<a id="sym-1051308"></a>

## SLandscapeEditor::GetIsPropertyVisible

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 142 · prototype

```
bool SLandscapeEditor::GetIsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051255)

<a id="sym-1051309"></a>

## SLandscapeEditorInspectedDetailsView::SLATE_BEGIN_ARGS

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 156 · function

```
SLandscapeEditorInspectedDetailsView::SLATE_BEGIN_ARGS(SLandscapeEditorInspectedDetailsView)
```

AST · строки 156–158

```
157 Пустое тело функции.
```

<a id="sym-1051310"></a>

## SLandscapeEditorInspectedDetailsView::SLATE_END_ARGS

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 159 · prototype

```
SLandscapeEditorInspectedDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1051311"></a>

## SLandscapeEditorInspectedDetailsView::RefreshDetailPanel

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 162 · prototype

```
void SLandscapeEditorInspectedDetailsView::RefreshDetailPanel()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051262)

<a id="sym-1051312"></a>

## SLandscapeEditorInspectedDetailsView::GetEditorMode

Source/Editor/LandscapeEditor/Private/SLandscapeEditor.h, строка 165 · prototype

```
class:FEdModeLandscape * SLandscapeEditorInspectedDetailsView::GetEditorMode() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051261)

<a id="sym-1051313"></a>

## FWidgetLayerListItem::FWidgetLayerListItem

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 18 · function

```
FWidgetLayerListItem::FWidgetLayerListItem(const ULandscapeEditLayerBase * InEditLayer,const TFunction<void (void)> & InOnLayerListUpdated,TArray<TSharedPtr<FWidgetLayerListItem>> * InWidgetLayerList)
```

AST · строки 18–24

```
19 Инициализирует — : LayerName(InEditLayer->GetName()) , LayerGuid(InEditLayer->GetGuid()) , OnLayerListUpdated(InOnLayerListUpdated) , WidgetLayerList(InWidgetLayerList)
23 Пустое тело функции.
```

<a id="sym-1051314"></a>

## FWidgetLayerListDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 39 · prototype

```
FWidgetLayerListDragDropOp::DRAG_DROP_OPERATOR_TYPE(FWidgetLayerListDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1051315"></a>

## FWidgetLayerListDragDropOp::New

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 45 · function

```
TSharedRef<FWidgetLayerListDragDropOp> FWidgetLayerListDragDropOp::New(const TSharedPtr<FWidgetLayerListItem> & InListItem,FText InDragText)
```

AST · строки 45–52

```
47 Объявляет — TSharedRef<FWidgetLayerListDragDropOp> Operation = MakeShared<FWidgetLayerListDragDropOp>();
48 Записывает в Operation->ListItem значение InListItem
49 Вызывает Operation->Construct()
51 Возвращает Operation
```

<a id="sym-1051316"></a>

## SWidgetLayerListItem::SLATE_BEGIN_ARGS

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 58 · function

```
SWidgetLayerListItem::SLATE_BEGIN_ARGS(SWidgetLayerListItem)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1051317"></a>

## SWidgetLayerListItem::SLATE_END_ARGS

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 59 · function

```
SWidgetLayerListItem::SLATE_END_ARGS()
```

Границы Ctags · строки 59–103

```
63 Записывает в ListItem значение InListItem
65 Вызывает STableRow<TSharedPtr<FWidgetLayerListItem>>::Construct( STableRow<TSharedPtr<FWidgetLayerListItem>>::FArguments() .OnDragDetected(this, &SWidgetLayerListItem::OnDragDetected) .OnCanAcceptDrop(this, &SWidgetLayerListItem::OnCanAcceptDrop) .OnAcceptDrop(this, &SWidgetLayerListItem::OnAcceptDrop) .Padding(FMargin(0, 0, 30, 0)) .Content() [ SNew(SBox) .Padding(FMargin(0, 2)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5, 0, 0, 0) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) .Visibility_Lambda([this, InListItem]() { return IsHovered() && InListItem->bAllowedToDrag ? EVisibility::Visible : EVisibility::Hidden; }) ] + SHorizontalBox::Slot() .Padding(FMargin(10, 0, 0, 0)) [ SAssignNew(TextBlock, STextBlock) .Font(FCoreStyle::Get().GetFontStyle("NormalFont")) .MinDesiredWidth(150) .Text(this, &SWidgetLayerListItem::GetLayerName) .Justification(ETextJustify::Left) .ColorAndOpacity(InListItem->bAllowedToDrag ? FLinearColor::White : FLinearColor(0.25, 0.25, 0.25)) ] ] ], InOwnerTableView)
```

<a id="sym-1051318"></a>

## SWidgetLayerListItem::SLATE_END_ARGS::__anon0d80f41e0102

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 85 · function

```
SWidgetLayerListItem::SLATE_END_ARGS::__anon0d80f41e0102()
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this, InListItem]
86 Возвращает IsHovered() && InListItem->bAllowedToDrag ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1051319"></a>

## SWidgetLayerListItem::GetLayerName

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 106 · function

```
FText SWidgetLayerListItem::GetLayerName() const
```

AST · строки 106–109

```
108 Возвращает ListItem.IsValid() ? FText::FromName(ListItem.Pin()->LayerName) : FText::GetEmpty()
```

<a id="sym-1051320"></a>

## SWidgetLayerListItem::OnDragDetected

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 112 · function

```
FReply SWidgetLayerListItem::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 112–126

```
114 Объявляет — const TSharedPtr<FWidgetLayerListItem> ListItemPinned = ListItem.Pin();
115 Если (ListItemPinned.IsValid())
117   Если (ListItemPinned->bAllowedToDrag == false)
119     Возвращает FReply::Unhandled()
122   Объявляет — const FText DefaultText = FText::Format(LOCTEXT("DefaultDragDropText", "Move {0}"), GetLayerName());
123   Возвращает FReply::Handled().BeginDragDrop(FWidgetLayerListDragDropOp::New(ListItemPinned, DefaultText))
125 Возвращает FReply::Unhandled()
```

<a id="sym-1051321"></a>

## SWidgetLayerListItem::OnCanAcceptDrop

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 129 · function

```
TOptional<EItemDropZone> SWidgetLayerListItem::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FWidgetLayerListItem> InListItem)
```

AST · строки 129–144

```
131 Объявляет — const TSharedPtr<FWidgetLayerListDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FWidgetLayerListDragDropOp>();
133 Если (DragDropOp.IsValid() && InListItem.Get()->LayerGuid != DragDropOp.Get()->ListItem.Get()->LayerGuid)
135   Если (InItemDropZone == EItemDropZone::OntoItem)
137     Возвращает TOptional<EItemDropZone>()
140   Возвращает InItemDropZone
143 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1051322"></a>

## SWidgetLayerListItem::OnAcceptDrop

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 147 · function

```
FReply SWidgetLayerListItem::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,TSharedPtr<FWidgetLayerListItem> InListItem)
```

AST · строки 147–170

```
149 Объявляет — const TSharedPtr<FWidgetLayerListDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FWidgetLayerListDragDropOp>();
150 Если (DragDropOp.IsValid() && DragDropOp->ListItem.IsValid() && InListItem.IsValid() && DragDropOp->ListItem->LayerGuid != InListItem->LayerGuid)
155   Объявляет — const TSharedPtr<FWidgetLayerListItem> LayerToMove = DragDropOp->ListItem;
156   Вызывает DragDropOp->ListItem->WidgetLayerList->RemoveAt(InListItem->WidgetLayerList->IndexOfByKey(DragDropOp->ListItem))
159   Объявляет — const int32 RelativeNewIndex = InListItem->WidgetLayerList->IndexOfByKey(InListItem) + (InItemDropZone == EItemDropZone::AboveItem ? 0 : 1);
162   Вызывает DragDropOp->ListItem->WidgetLayerList->Insert(LayerToMove, RelativeNewIndex)
165   Вызывает InListItem->OnLayerListUpdated()
167   Возвращает FReply::Handled()
169 Возвращает FReply::Unhandled()
```

<a id="sym-1051323"></a>

## SLandscapeLayerListDialog::Construct

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 179 · function

```
void SLandscapeLayerListDialog::Construct(const FArguments & InArgs,const TWeakObjectPtr<ALandscape> & InLandscape)
```

AST · строки 179–241

```
181 Записывает в Landscape значение InLandscape
182 Вызывает check(Landscape.IsValid())
184 Объявляет — int32 LayerIndex = 0;
185 Объявляет — const TArray<const ULandscapeEditLayerBase*> LandscapeEditLayers = Landscape->GetEditLayersConst();
186 Перебор — for (const ULandscapeEditLayerBase* EditLayer : LandscapeEditLayers)
188   Вызывает WidgetLayerList.Add(MakeShared<FWidgetLayerListItem>(LandscapeEditLayers[LandscapeEditLayers.Num() - 1 - LayerIndex], [this](){ OnLayerListUpdated(); }, &WidgetLayerList))
189   Операция — ++LayerIndex
192 Записывает в WidgetLayerList[0]->bAllowedToDrag значение true
193 Записывает в InsertedLayerIndex значение LandscapeEditLayers.Num() - 1
196 Вызывает SAssignNew(LayerListView, SWidgetLayerListView) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SLandscapeLayerListDialog::OnGenerateRow) .ListItemsSource(&WidgetLayerList)
202 Вызывает SCustomDialog::Construct(SCustomDialog::FArguments() .Title(FText(LOCTEXT("LandscapeLayerListDialogTitleText", "Insert New Landscape Edit Layer"))) .UseScrollBox(false) .HAlignButtonBox(HAlign_Center) .WindowArguments(SWindow::FArguments() .HasCloseButton(false)) .ContentAreaPadding(10.0f) .Content() [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("NormalFont")) .WrapTextAt(350) .Text(FText::Format(LOCTEXT( "LandscapeLayerListDialogInstructionText", "Drag/drop the \"{0}\" layer in the list to choose where in the edit layer stack it should be inserted.\n"), FText::FromName(WidgetLayerList[0]->LayerName))) ] + SVerticalBox::Slot() .MaxHeight(125) .HAlign(HAlign_Center) [ SNew(SBorder) [ LayerListView.ToSharedRef() ] ] ] ] .Buttons({ FButton(LOCTEXT("CompleteButtonText", "Complete"), FSimpleDelegate::CreateSP(this, &SLandscapeLayerListDialog::OnComplete), SCustomDialog::EButtonRole::Confirm) .SetPrimary(true) }) )
```

<a id="sym-1051324"></a>

## SLandscapeLayerListDialog::Construct::__anon0d80f41e0202

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 188 · function

```
SLandscapeLayerListDialog::Construct::__anon0d80f41e0202()
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — [this]
188 Вызывает OnLayerListUpdated()
```

<a id="sym-1051325"></a>

## SLandscapeLayerListDialog::OnLayerListUpdated

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 243 · function

```
void SLandscapeLayerListDialog::OnLayerListUpdated()
```

AST · строки 243–249

```
245 Если (LayerListView.IsValid())
247   Вызывает LayerListView->RequestListRefresh()
```

<a id="sym-1051326"></a>

## SLandscapeLayerListDialog::OnGenerateRow

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 251 · function

```
TSharedRef<ITableRow> SLandscapeLayerListDialog::OnGenerateRow(TSharedPtr<FWidgetLayerListItem> InListItem,const TSharedRef<STableViewBase> & InOwnerTableView) const
```

Возвращает результат SNew с аргументами  SWidgetLayerListItem, InOwnerTableView, InListItem . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает SNew( SWidgetLayerListItem, InOwnerTableView, InListItem )
```

<a id="sym-1051327"></a>

## SLandscapeLayerListDialog::OnComplete

Source/Editor/LandscapeEditor/Private/SLandscapeLayerListDialog.cpp, строка 256 · function

```
void SLandscapeLayerListDialog::OnComplete()
```

AST · строки 256–283

```
258 Вызывает check(Landscape.IsValid())
259 Объявляет — const TArray<const ULandscapeEditLayerBase*> LandscapeEditLayers = Landscape->GetEditLayersConst();
261 Цикл — for (int WidgetLayerListIndex = 0; WidgetLayerListIndex < WidgetLayerList.Num(); ++WidgetLayerListIndex)
263   Объявляет — const TSharedPtr<FWidgetLayerListItem>& WidgetLayer = WidgetLayerList[WidgetLayerList.Num() - 1 - WidgetLayerListIndex];
265   Если (WidgetLayer->bAllowedToDrag)
268     Цикл — for (int32 LayerIndex = 0; LayerIndex < LandscapeEditLayers.Num(); ++LayerIndex)
270       Объявляет — const ULandscapeEditLayerBase* EditLayer = LandscapeEditLayers[LayerIndex];
273       Если (WidgetLayer->LayerGuid == EditLayer->GetGuid())
275         Записывает в InsertedLayerIndex значение WidgetLayerListIndex
276         Вызывает Landscape->ReorderLayer(LayerIndex, InsertedLayerIndex)
278         Завершает вызов без значения
```

<a id="sym-1051328"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLandscapeAutomationTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1051329"></a>

## LandscapeTestUtils::FindSelectedViewport

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 42 · function

```
FLevelEditorViewportClient * LandscapeTestUtils::FindSelectedViewport()
```

AST · строки 42–55

```
44 Объявляет — FLevelEditorViewportClient* SelectedViewport = NULL;
46 Перебор — for(FLevelEditorViewportClient* ViewportClient : GEditor->GetLevelViewportClients())
48   Если (!ViewportClient->IsOrtho())
50     Записывает в SelectedViewport значение ViewportClient
54 Возвращает SelectedViewport
```

<a id="sym-1051330"></a>

## LandscapeTestUtils::LandscapeTestCommands::Import

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 59 · prototype

```
void LandscapeTestUtils::LandscapeTestCommands::Import(const FString & HeightMapFilenamee)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051332)

<a id="sym-1051331"></a>

## LandscapeTestUtils::LandscapeTestCommands::CreateNewMapWithLandscape

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 60 · prototype

```
bool LandscapeTestUtils::LandscapeTestCommands::CreateNewMapWithLandscape(int32 ComponentCountXY,int32 QuadsPerComponent)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051333)

<a id="sym-1051332"></a>

## LandscapeTestUtils::LandscapeTestCommands::Import

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 63 · function

```
void LandscapeTestUtils::LandscapeTestCommands::Import(const FString & HeightMapFilename)
```

AST · строки 63–79

```
66 Вызывает GLevelEditorModeTools().ActivateMode(FBuiltinEditorModes::EM_Landscape)
67 Объявляет — FEdModeLandscape* LandscapeEdMode = (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape);
69 Объявляет — TSharedPtr<FLandscapeEditorDetailCustomization_MiscTools> Customization_MiscTools = MakeShareable(new FLandscapeEditorDetailCustomization_MiscTools);
70 Объявляет — TSharedPtr<FLandscapeEditorDetailCustomization_ImportExport> Customization_ImportExportLandscape = MakeShareable(new FLandscapeEditorDetailCustomization_ImportExport);
72 Записывает в LandscapeEdMode->UISettings->ImportLandscape_HeightmapFilename значение HeightMapFilename
73 Записывает в LandscapeEdMode->UISettings->bHeightmapSelected значение true
74 Записывает в LandscapeEdMode->UISettings->ImportExportMode значение ELandscapeImportExportMode::All
75 Записывает в LandscapeEdMode->UISettings->ImportType значение ELandscapeImportTransformType::Resample
77 Вызывает Customization_MiscTools->ResetGizmoToOrigin()
78 Вызывает Customization_ImportExportLandscape->OnImportExportButtonClicked()
```

<a id="sym-1051333"></a>

## LandscapeTestUtils::LandscapeTestCommands::CreateNewMapWithLandscape

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 81 · function

```
bool LandscapeTestUtils::LandscapeTestCommands::CreateNewMapWithLandscape(int32 ComponentCountXY,int32 QuadsPerComponent)
```

AST · строки 81–116

```
83 Вызывает UE_LOGF(LogLandscapeAutomationTests, Display, "Creating a new map...")
84 Объявляет — UWorld* NewMap = FAutomationEditorCommonUtils::CreateNewMap();
85 Если (!NewMap)
87   Вызывает UE_LOGF(LogLandscapeAutomationTests, Error, "Unable to create new map")
88   Возвращает false
91 Вызывает UE_LOGF(LogLandscapeAutomationTests, Display, "Switching to Landscape Editor Mode...")
92 Вызывает GLevelEditorModeTools().ActivateMode(FBuiltinEditorModes::EM_Landscape)
93 Объявляет — FEdModeLandscape* LandscapeEditMode = (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape);
94 Если (!LandscapeEditMode)
96   Вызывает UE_LOGF(LogLandscapeAutomationTests, Error, "Unable to enter Landscape Edit Mode")
97   Возвращает false
100 Вызывает UE_LOGF(LogLandscapeAutomationTests, Display, "Creating a new landscape...")
101 Записывает в LandscapeEditMode->UISettings->NewLandscape_QuadsPerSection значение QuadsPerComponent
102 Записывает в LandscapeEditMode->UISettings->NewLandscape_ComponentCount.X значение ComponentCountXY
103 Записывает в LandscapeEditMode->UISettings->NewLandscape_ComponentCount.Y значение ComponentCountXY
104 Вызывает LandscapeEditMode->UISettings->NewLandscape_ClampSize()
106 Объявляет — TSharedPtr<FLandscapeEditorDetailCustomization_NewLandscape> Customization_NewLandscape = MakeShareable(new FLandscapeEditorDetailCustomization_NewLandscape);
107 Вызывает Customization_NewLandscape->OnCreateButtonClicked()
109 Если (!LandscapeEditMode->GetLandscape())
111   Вызывает UE_LOGF(LogLandscapeAutomationTests, Error, "Unable to create a new landscape")
112   Возвращает false
115 Возвращает true
```

<a id="sym-1051334"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 122 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_TWO_PARAMETER(FCreateNewMapWithLandscapeCommand,int32,ComponentCountXY,int32,QuadsPerComponent)
```

[Одноимённые определения макроса](macros.md#macro-420)

Комментарий исходника

```
Latent command to create a new landscape
```

<a id="sym-1051335"></a>

## FCreateNewMapWithLandscapeCommand::Update

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 123 · function

```
bool FCreateNewMapWithLandscapeCommand::Update()
```

AST · строки 123–127

```
125 Вызывает LandscapeTestUtils::LandscapeTestCommands::CreateNewMapWithLandscape(ComponentCountXY, QuadsPerComponent)
126 Возвращает true
```

<a id="sym-1051336"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 129 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FImportLandscapeCommand,FString,HeightMapFilename)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-1051337"></a>

## FImportLandscapeCommand::Update

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 130 · function

```
bool FImportLandscapeCommand::Update()
```

AST · строки 130–134

```
132 Вызывает LandscapeTestUtils::LandscapeTestCommands::Import(HeightMapFilename)
133 Возвращает true
```

<a id="sym-1051338"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 137 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND(FAddDirectionalLight)
```

[Одноимённые определения макроса](macros.md#macro-415)

<a id="sym-1051339"></a>

## FAddDirectionalLight::Update

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 138 · function

```
bool FAddDirectionalLight::Update()
```

AST · строки 138–145

```
140 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
142 Объявляет — ADirectionalLight* DirectionalLight = World->SpawnActor<ADirectionalLight>();
144 Возвращает true
```

<a id="sym-1051340"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 150 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND(FBeginModifyLandscapeCommand)
```

[Одноимённые определения макроса](macros.md#macro-415)

Комментарий исходника

```
Latent command to start using the sculpting tool
```

<a id="sym-1051341"></a>

## FBeginModifyLandscapeCommand::Update

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 151 · function

```
bool FBeginModifyLandscapeCommand::Update()
```

AST · строки 151–175

```
154 Объявляет — FEdModeLandscape* LandscapeEdMode = (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape);
157 Объявляет — FVector LandscapeSizePerComponent = LandscapeEdMode->UISettings->NewLandscape_QuadsPerSection * LandscapeEdMode->UISettings->NewLandscape_SectionsPerComponent * LandscapeEdMode->UISettings->NewLandscape_Scale;
158 Объявляет — FVector TargetLoctaion(0);
159 Записывает в TargetLoctaion.X значение -LandscapeSizePerComponent.X * (LandscapeEdMode->UISettings->NewLandscape_ComponentCount.X / 2.f)
161 Объявляет — ALandscapeProxy* Proxy = LandscapeEdMode->CurrentToolTarget.LandscapeInfo.Get()->GetCurrentLevelLandscapeProxy(true);
162 Если (Proxy)
164   Записывает в TargetLoctaion значение Proxy->LandscapeActorToWorld().InverseTransformPosition(TargetLoctaion)
168 Объявляет — FLevelEditorViewportClient* SelectedViewport = LandscapeTestUtils::FindSelectedViewport();
169 Вызывает LandscapeEdMode->CurrentTool->BeginTool(SelectedViewport, LandscapeEdMode->CurrentToolTarget, TargetLoctaion)
170 Вызывает SelectedViewport->Invalidate()
172 Вызывает UE_LOGF(LogLandscapeAutomationTests, Display, "Modified the landscape using the sculpt tool")
174 Возвращает true
```

<a id="sym-1051342"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 180 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND(FEndModifyLandscapeCommand)
```

[Одноимённые определения макроса](macros.md#macro-415)

Комментарий исходника

```
Latent command to stop using the sculpting tool
```

<a id="sym-1051343"></a>

## FEndModifyLandscapeCommand::Update

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 181 · function

```
bool FEndModifyLandscapeCommand::Update()
```

AST · строки 181–191

```
184 Объявляет — FEdModeLandscape* LandscapeEdMode = (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape);
187 Объявляет — FLevelEditorViewportClient* SelectedViewport = LandscapeTestUtils::FindSelectedViewport();
188 Вызывает LandscapeEdMode->CurrentTool->EndTool(SelectedViewport)
190 Возвращает true
```

<a id="sym-1051344"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 193 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND(FCheckHeight)
```

[Одноимённые определения макроса](macros.md#macro-415)

<a id="sym-1051345"></a>

## FCheckHeight::Update

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 194 · function

```
bool FCheckHeight::Update()
```

AST · строки 194–217

```
196 Объявляет — FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest();
197 Если (!CurrentTest)
199   Возвращает true
202 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
203 Если (!World)
205   Возвращает true
209 Если (auto It = ULandscapeInfoMap::GetLandscapeInfoMap(World).Map.CreateConstIterator(); It)
211   Объявляет — const auto& InfoMapPair = *It;
212   Объявляет — TOptional<float> Height = InfoMapPair.Value->GetLandscapeProxy()->GetHeightAtLocation(FVector(0, 0, 0), EHeightfieldSource::Editor);
213   Вызывает CurrentTest->TestEqual("Has Height Value at 0,0", Height.IsSet(), true)
214   Вызывает CurrentTest->TestNearlyEqual("Height Value at 0,0 is 0", Height.GetValue(), 0.0f, 1e-4f)
216 Возвращает true
```

<a id="sym-1051346"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 222 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND(FResetToDefaultModeCommand)
```

[Одноимённые определения макроса](macros.md#macro-415)

Комментарий исходника

```
Latent command resetting to Editor Mode defaults
```

<a id="sym-1051347"></a>

## FResetToDefaultModeCommand::Update

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 223 · function

```
bool FResetToDefaultModeCommand::Update()
```

AST · строки 223–228

```
226 Вызывает GLevelEditorModeTools().ActivateDefaultMode()
227 Возвращает true
```

<a id="sym-1051348"></a>

## IMPLEMENT_SIMPLE_AUTOMATION_TEST

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 235 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST(FLandscapeEditorTest,LandscapeEditorTestName,LandscapeTestUtils::LandscapeTestFlags)
```

Границы Ctags · строки 235–249

```
240 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCreateNewMapWithLandscapeCommand(/* NumComponents = */ 8, /* QuadsPerComponent = */ 7))
243 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(1.0f))
244 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FBeginModifyLandscapeCommand())
245 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FEndModifyLandscapeCommand())
246 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FResetToDefaultModeCommand())
248 Возвращает true
```

<a id="sym-1051349"></a>

## IMPLEMENT_SIMPLE_AUTOMATION_TEST

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 256 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST(FLandscapeEditorImportTest,LandscapeEditorImportTestName,LandscapeTestUtils::LandscapeTestFlags)
```

Границы Ctags · строки 256–277

```
261 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCreateNewMapWithLandscapeCommand(/* NumComponents = */ 8, /* QuadsPerComponent = */ 7))
264 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitLatentCommand(1.0f))
266 Объявляет — FString HeightMapFilename = FPaths::Combine(FPaths::EngineContentDir(), FString(TEXT("FunctionalTesting\\height-505-flat.png")));
267 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FImportLandscapeCommand(HeightMapFilename))
269 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FAddDirectionalLight())
271 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FCheckHeight())
274 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FResetToDefaultModeCommand())
276 Возвращает true
```

<a id="sym-1051350"></a>

## IMPLEMENT_SIMPLE_AUTOMATION_TEST

Source/Editor/LandscapeEditor/Private/Tests/LandscapeAutomationTests.cpp, строка 285 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST(FLandscapeEditorCreateNewLayer,LandscapeEditorNewLayerTestName,LandscapeTestUtils::LandscapeTestFlags)
```

Границы Ctags · строки 285–307

```
290 Вызывает LandscapeTestUtils::LandscapeTestCommands::CreateNewMapWithLandscape(8, 63)
292 Вызывает UE_LOGF(LogLandscapeAutomationTests, Display, "Verifying that new landscapes start with 1 layer...")
293 Объявляет — FEdModeLandscape* LandscapeEditMode = (FEdModeLandscape*)GLevelEditorModeTools().GetActiveMode(FBuiltinEditorModes::EM_Landscape);
294 Объявляет — ALandscape* CurrentLandscape = LandscapeEditMode->GetLandscape();
295 Вызывает TestNotNull("Current landscape should not be null", CurrentLandscape)
296 Вызывает TestEqual("New landscapes should start with one edit layer", LandscapeEditMode->GetLayerCount(), 1)
298 Вызывает UE_LOGF(LogLandscapeAutomationTests, Display, "Verifying that we successfully added a new layer...")
299 Объявляет — FName LayerName = TEXT("TestLayer");
300 Вызывает CurrentLandscape->CreateLayer(LayerName)
301 Вызывает TestEqual("The landscape should now have a new edit layer", LandscapeEditMode->GetLayerCount(), 2)
302 Вызывает TestNotNull("There should be a new layer with the specified name", CurrentLandscape->GetLayerConst(LayerName))
304 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FResetToDefaultModeCommand())
306 Возвращает true
```

<a id="sym-1051351"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LandscapeTestsLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1051352"></a>

## BEFORE_EACH

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 44 · function

```
BEFORE_EACH()
```

AST · строки 44–65

```
47 Объявляет — FWorldInitializationValues InitializationValues = {};
50 Объявляет — const FString TemplateMap = TEXT("Basic");
53 Вызывает InitializationValues.CreateWorldPartition(false)
54 Вызывает InitializationValues.EnableWorldPartitionStreaming(false)
57 Записывает в ScopedEditorWorld значение FAutomationEditorCommonUtils::CreateScopedEditorWorld(TemplateMap, InitializationValues)
60 Записывает в World значение ScopedEditorWorld->GetWorld()
61 Вызывает ASSERT_THAT(IsNotNull(World, TEXT("World in invalid")))
64 Вызывает CleanupActorsByLabel(TEXT("Floor"))
```

<a id="sym-1051353"></a>

## TEST_METHOD

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 68 · function

```
TEST_METHOD(Verify_Landscape_Mode_Is_Visible_In_SelectionPanel)
```

AST · строки 68–83

```
70 Объявляет — bool bIsModeVisible = false;
72 Если (const UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
75   Объявляет — FEditorModeInfo ModeInfo;
76   Если (AssetEditorSubsystem->FindEditorModeInfo(LandscapeMode, ModeInfo))
78     Записывает в bIsModeVisible значение ModeInfo.IsVisible()
82 Вызывает ASSERT_THAT(IsTrue(bIsModeVisible, TEXT("Landscape Mode is not visible in the mode selection panel.")))
```

<a id="sym-1051354"></a>

## TEST_METHOD

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 86 · function

```
TEST_METHOD(Verify_Activate_Landscape_Mode_With_Hotkey)
```

AST · строки 86–130

```
89 Вызывает ASSERT_THAT(IsTrue(FSlateApplication::IsInitialized(), TEXT("SlateApplication should be initialized before proceeding.")))
91 Объявляет — FSlateApplication& Slate = FSlateApplication::Get();
94 Объявляет — const FModifierKeysState KeyTwoDown = { true, // Shift is held down false, false, false, false, false, false, false, false };
99 Объявляет — const FModifierKeysState KeyTwoRelease = { false, // Shift is released false, false, false, false, false, false, false, false };
106 Объявляет — const FKeyEvent HotkeyDownEvent = FKeyEvent(EKeys::Two, KeyTwoDown, 0, false, 0, 0);
107 Объявляет — const FKeyEvent HotkeyUpEvent = FKeyEvent(EKeys::Two, KeyTwoRelease, 0, false, 0, 0);
110 Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
111 Вызывает ASSERT_THAT(IsNotNull(LevelEditorModule, TEXT("Failed to load LevelEditor module.")))
113 Объявляет — const TSharedPtr<IAssetViewport> ActiveViewport = LevelEditorModule->GetFirstActiveViewport();
114 Вызывает ASSERT_THAT(IsNotNull(ActiveViewport, TEXT("Failed to find active Level Editor viewport.")))
117 Вызывает Slate.ClearAllUserFocus(EFocusCause::SetDirectly)
118 Объявляет — const bool bFocusSet = Slate.SetKeyboardFocus(ActiveViewport->AsWidget(), EFocusCause::SetDirectly);
119 Вызывает ASSERT_THAT(IsTrue(bFocusSet, TEXT("Failed to set keyboard focus to the active viewport.")))
122 Вызывает Slate.ProcessKeyDownEvent(HotkeyDownEvent)
123 Вызывает Slate.ProcessKeyUpEvent(HotkeyUpEvent)
126 Записывает в LandscapeEditMode значение static_cast<FEdModeLandscape*>(GLevelEditorModeTools(). GetActiveMode(FBuiltinEditorModes::EM_Landscape))
129 Вызывает ASSERT_THAT(IsNotNull(LandscapeEditMode, TEXT("Landscape Mode panel is not properly exposed after pressing the hotkey (Shift + 2).")))
```

<a id="sym-1051355"></a>

## TEST_METHOD

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 133 · function

```
TEST_METHOD(Verify_Landscape_Creation_In_Viewport)
```

AST · строки 133–154

```
136 Объявляет — FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
137 Вызывает EditorModeTools.ActivateMode(LandscapeMode)
138 Вызывает ASSERT_THAT(IsTrue(EditorModeTools.IsModeActive(LandscapeMode), TEXT("Failed to activate Landscape Mode.")))
140 Записывает в LandscapeEditMode значение static_cast<FEdModeLandscape*>(EditorModeTools.GetActiveMode(LandscapeMode))
141 Вызывает ASSERT_THAT(IsNotNull(LandscapeEditMode, TEXT("Failed to retrieve the Landscape Edit Mode.")))
144 Объявляет — ALandscape* CreatedLandscape = CreateLandscape();
147 Вызывает ASSERT_THAT(IsNotNull(CreatedLandscape, TEXT("Failed to create a landscape in the viewport.")))
150 Объявляет — const UMaterialInterface* LandscapeMaterial = CreatedLandscape->GetLandscapeMaterial();
151 Объявляет — const FString MaterialName = LandscapeMaterial->GetName();
152 Вызывает ASSERT_THAT(IsTrue(MaterialName.Contains(TEXT("WorldGridMaterial")), TEXT("WorldGridMaterial is not applied by default as a landscape material")))
```

<a id="sym-1051356"></a>

## TEST_METHOD

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 157 · function

```
TEST_METHOD(Verify_Creating_Landscape_Activates_Sculpt_Tool_By_Default)
```

AST · строки 157–180

```
160 Объявляет — FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
161 Вызывает EditorModeTools.ActivateMode(LandscapeMode)
162 Вызывает ASSERT_THAT(IsTrue(EditorModeTools.IsModeActive(LandscapeMode), TEXT("Failed to activate Landscape Mode.")))
164 Записывает в LandscapeEditMode значение static_cast<FEdModeLandscape*>(EditorModeTools.GetActiveMode(LandscapeMode))
165 Вызывает ASSERT_THAT(IsNotNull(LandscapeEditMode, TEXT("Failed to retrieve the Landscape Edit Mode.")))
168 Объявляет — ALandscape* CreatedLandscape = CreateLandscape();
170 Вызывает ASSERT_THAT(IsNotNull(CreatedLandscape, TEXT("Failed to create a landscape in the viewport.")))
173 Объявляет — FLandscapeToolMode* ToolMode = LandscapeEditMode->CurrentToolMode;
174 Вызывает ASSERT_THAT(IsNotNull(ToolMode, TEXT("Failed to retrieve current tool for landscape mode.")))
177 Объявляет — const FName SculptToolName = TEXT("Sculpt");
178 Объявляет — const FName ToolName = ToolMode->CurrentToolName;
179 Вызывает ASSERT_THAT(IsTrue(ToolName == SculptToolName, TEXT("Sculpt tool is not activated by default.")))
```

<a id="sym-1051357"></a>

## TEST_METHOD

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 183 · function

```
TEST_METHOD(Verify_Landscape_Sculpt_Brush_Gizmo_Enabled_By_Default)
```

AST · строки 183–211

```
186 Объявляет — FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
187 Вызывает EditorModeTools.ActivateMode(LandscapeMode)
188 Вызывает ASSERT_THAT(IsTrue(EditorModeTools.IsModeActive(LandscapeMode), TEXT("Failed to activate Landscape Mode.")))
190 Записывает в LandscapeEditMode значение static_cast<FEdModeLandscape*>(EditorModeTools.GetActiveMode(LandscapeMode))
191 Вызывает ASSERT_THAT(IsNotNull(LandscapeEditMode, TEXT("Failed to retrieve the Landscape Edit Mode.")))
194 Объявляет — ALandscape* CreatedLandscape = CreateLandscape();
196 Вызывает ASSERT_THAT(IsNotNull(CreatedLandscape, TEXT("Failed to create a landscape in the viewport.")))
199 Объявляет — FLandscapeToolMode* ToolMode = LandscapeEditMode->CurrentToolMode;
200 Вызывает ASSERT_THAT(IsNotNull(ToolMode, TEXT("Failed to retrieve current tool for landscape mode.")))
203 Объявляет — FLandscapeBrush* SculptBrush = LandscapeEditMode->CurrentBrush;
204 Вызывает ASSERT_THAT(IsNotNull(SculptBrush, TEXT("Failed to retrieve the active landscape sculpt brush.")))
207 Объявляет — const FString ActiveBrushName = FString(SculptBrush->GetBrushName());
208 Объявляет — const FString ExpectedBrushName = TEXT("Circle_Smooth");
210 Вызывает ASSERT_THAT(IsTrue(ActiveBrushName == ExpectedBrushName, TEXT("The default landscape sculpt brush is not 'Circle_Smooth'.")))
```

<a id="sym-1051358"></a>

## TEST_METHOD

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 215 · function

```
TEST_METHOD(Verify_Landscape_EditLayers_Update_With_Overlapping_Component)
```

AST · строки 215–261

```
217 Объявляет — FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
218 Вызывает EditorModeTools.ActivateMode(LandscapeMode)
219 Вызывает ASSERT_THAT(IsTrue(EditorModeTools.IsModeActive(LandscapeMode), TEXT("Failed to activate Landscape Mode.")))
221 Записывает в LandscapeEditMode значение static_cast<FEdModeLandscape*>(EditorModeTools.GetActiveMode(LandscapeMode))
222 Вызывает ASSERT_THAT(IsNotNull(LandscapeEditMode, TEXT("Failed to retrieve the Landscape Edit Mode.")))
224 Объявляет — ALandscape* CreatedLandscape = CreateLandscape();
225 Вызывает ASSERT_THAT(IsNotNull(CreatedLandscape, TEXT("Failed to create a landscape in the viewport.")))
227 Объявляет — ULandscapeInfo* LandscapeInfo = CreatedLandscape->GetLandscapeInfo();
228 Вызывает ASSERT_THAT(IsNotNull(LandscapeInfo, TEXT("Failed to retrieve the landscape info.")))
230 Объявляет — const FIntPoint OverlappedComponentKey(0, 0);
231 Объявляет — ULandscapeComponent* ExistingComponent = LandscapeInfo->XYtoComponentMap.FindRef(OverlappedComponentKey);
232 Вызывает ASSERT_THAT(IsNotNull(ExistingComponent, TEXT("Failed to retrieve the landscape component to overlap.")))
234 Объявляет — ULandscapeComponent* OverlappingComponent = AddOverlappingComponent(*CreatedLandscape, *ExistingComponent);
235 Вызывает ASSERT_THAT(IsNotNull(OverlappingComponent, TEXT("Failed to add a component overlapping an existing one.")))
238 Вызывает ASSERT_THAT(AreEqual(ExistingComponent, LandscapeInfo->XYtoComponentMap.FindRef(OverlappedComponentKey), TEXT("The overlapping component unexpectedly replaced the already-registered one.")))
241 Вызывает CreatedLandscape->RequestLayersContentUpdateForceAll(ELandscapeLayerUpdateMode::Update_All, /*bInUserTriggered = */true)
244 Вызывает CreatedLandscape->ForceUpdateLayersContent()
245 Вызывает CreatedLandscape->ForceUpdateLayersContent()
248 Объявляет — bool bAllMappedComponentsUpdated = true;
249 Вызывает LandscapeInfo->ForAllLandscapeComponents([OverlappingComponent, &bAllMappedComponentsUpdated](ULandscapeComponent* Component) { if ((Component != OverlappingComponent) && ((Component->GetLayerUpdateFlagPerMode() != 0) || Component->GetUserTriggeredChangeRequested())) { bAllMappedComponentsUpdated = false; } })
257 Вызывает ASSERT_THAT(IsTrue(bAllMappedComponentsUpdated, TEXT("The edit layers update left pending update flags on a mapped landscape component.")))
258 Вызывает ASSERT_THAT(IsTrue(CreatedLandscape->IsUpToDate(), TEXT("The landscape still has pending edit layers updates.")))
259 Вызывает ASSERT_THAT(AreEqual(ExistingComponent, LandscapeInfo->XYtoComponentMap.FindRef(OverlappedComponentKey), TEXT("The overlapping component unexpectedly got mapped.")))
```

<a id="sym-1051359"></a>

## TEST_METHOD::__anon846bc5bb0102

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 250 · function

```
TEST_METHOD::__anon846bc5bb0102(ULandscapeComponent* Component)
```

Лямбда AST · строки 250–256

```
249 Захват лямбды — [OverlappingComponent, &bAllMappedComponentsUpdated]
251 Если ((Component != OverlappingComponent) && ((Component->GetLayerUpdateFlagPerMode() != 0) || Component->GetUserTriggeredChangeRequested()))
254   Записывает в bAllMappedComponentsUpdated значение false
```

<a id="sym-1051360"></a>

## AFTER_EACH

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 263 · function

```
AFTER_EACH()
```

AST с фрагментами · строки 263–277

```
265 Объявляет — FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
267 Объявляет — const FEditorModeID DefaultMode = FBuiltinEditorModes::EM_Default;
268 Если (!EditorModeTools.IsModeActive(DefaultMode))
270   Вызывает EditorModeTools.ActivateMode(DefaultMode)
272 Операция — ON_SCOPE_EXIT { ScopedEditorWorld.Reset()
275 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-1051361"></a>

## CleanupActorsByLabel

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 279 · function

```
void CleanupActorsByLabel(const FString & ActorLabel) const
```

AST · строки 279–296

```
281 Объявляет — const FString ActorName = ActorLabel;
282 Перебор — for (AActor* Actor : TActorRange<AActor>(World))
284   Если (Actor->GetActorLabel() == ActorName)
286     Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
287     Если (Actor->CanModify())
289       Вызывает GEditor->SelectActor(Actor, false, false)
290       Вызывает Layers->DisassociateActorFromLayers(Actor)
291       Вызывает World->EditorDestroyActor(Actor, true)
292       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1051362"></a>

## AddOverlappingComponent

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 299 · function

```
ULandscapeComponent * AddOverlappingComponent(ALandscape & InLandscape,const ULandscapeComponent & InExistingComponent)
```

AST · строки 299–336

```
301 Объявляет — ALandscapeProxy* LandscapeProxy = InExistingComponent.GetLandscapeProxy();
302 Если (LandscapeProxy == nullptr)
304   Вызывает UE_LOGF(LandscapeTestsLog, Error, "Failed to retrieve the landscape proxy of the component to overlap.")
305   Возвращает nullptr
308 Объявляет — ULandscapeComponent* OverlappingComponent = NewObject<ULandscapeComponent>(LandscapeProxy, NAME_None, RF_Transactional);
309 Объявляет — const FIntPoint SectionBase = InExistingComponent.GetSectionBase();
310 Вызывает OverlappingComponent->Init( SectionBase.X, SectionBase.Y, LandscapeProxy->ComponentSizeQuads, LandscapeProxy->NumSubsections, LandscapeProxy->SubsectionSizeQuads )
318 Объявляет — TArray<FColor> HeightData;
319 Объявляет — const int32 ComponentVerts = (OverlappingComponent->SubsectionSizeQuads + 1) * OverlappingComponent->NumSubsections;
320 Вызывает HeightData.Init(LandscapeDataAccess::GetDefaultPackedHeightColor(), FMath::Square(ComponentVerts))
321 Вызывает OverlappingComponent->InitHeightmapData(HeightData, /*bUpdateCollision = */false)
323 Перебор — for (const ULandscapeEditLayerBase* EditLayer : InLandscape.GetEditLayersConst())
325   Если (EditLayer != nullptr)
327     Объявляет — TMap<UTexture2D*, UTexture2D*> CreatedHeightmapTextures;
328     Вызывает OverlappingComponent->AddDefaultLayerData(EditLayer->GetGuid(), { OverlappingComponent }, CreatedHeightmapTextures)
332 Вызывает OverlappingComponent->UpdateMaterialInstances()
333 Вызывает OverlappingComponent->RegisterComponent()
335 Возвращает OverlappingComponent
```

<a id="sym-1051363"></a>

## CreateLandscape

Source/Editor/LandscapeEditor/Private/Tests/LandscapeCoreWorkflowTests.cpp, строка 338 · function

```
ALandscape * CreateLandscape()
```

AST · строки 338–387

```
341 Объявляет — FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
343 Объявляет — const FEdModeLandscape* LandscapeEditMode = static_cast<FEdModeLandscape*>(EditorModeTools.GetActiveMode(FBuiltinEditorModes::EM_Landscape));
344 Если (!LandscapeEditMode)
346   Вызывает UE_LOGF(LandscapeTestsLog, Error, "Failed to retrieve the Landscape Edit Mode.")
347   Возвращает nullptr
351 Записывает в LandscapeEditMode->UISettings->NewLandscape_QuadsPerSection значение 63
352 Записывает в LandscapeEditMode->UISettings->NewLandscape_SectionsPerComponent значение 1
353 Записывает в LandscapeEditMode->UISettings->NewLandscape_ComponentCount.X значение 8
354 Записывает в LandscapeEditMode->UISettings->NewLandscape_ComponentCount.Y значение 8
355 Вызывает LandscapeEditMode->UISettings->NewLandscape_ClampSize()
358 Если (const ULandscapeSettings* LandscapeSettings = GetDefault<ULandscapeSettings>())
360   Записывает в LandscapeEditMode->UISettings->NewLandscape_Material значение LandscapeSettings->GetDefaultLandscapeMaterial().LoadSynchronous()
364 Объявляет — const TSharedPtr<FLandscapeEditorDetailCustomization_NewLandscape> Customization = MakeShareable(new FLandscapeEditorDetailCustomization_NewLandscape);
365 Объявляет — const FReply Reply = Customization->OnCreateButtonClicked();
368 Если (!Reply.IsEventHandled())
370   Вызывает UE_LOGF(LandscapeTestsLog, Error, "Create button click event was not handled successfully.")
371   Возвращает nullptr
375 Объявляет — UWorld* EditorWorld = EditorModeTools.GetWorld();
376 Перебор — for (ALandscape* Landscape : TActorRange<ALandscape>(EditorWorld))
378   Если (LandscapeEditMode->GetLandscape()->GetActorNameOrLabel() == Landscape->GetActorNameOrLabel())
380     Возвращает Landscape
385 Вызывает UE_LOGF(LandscapeTestsLog, Error, "No landscape was created in the viewport.")
386 Возвращает nullptr
```

<a id="sym-1051364"></a>

## IEditLayerCustomization::~IEditLayerCustomization

Source/Editor/LandscapeEditor/Public/LandscapeEditLayerCustomization.h, строка 26 · prototype

```
IEditLayerCustomization::~IEditLayerCustomization()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1051365"></a>

## IEditLayerCustomization::CustomizeContextMenu

Source/Editor/LandscapeEditor/Public/LandscapeEditLayerCustomization.h, строка 29 · prototype

```
void IEditLayerCustomization::CustomizeContextMenu(ULandscapeEditLayerBase * InEditLayer,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051366"></a>

## DECLARE_DELEGATE_RetVal

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 26 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<IEditLayerCustomization>,FOnGetLandscapeEditLayerCustomizationInstance)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IEditLayerCustomization>,FOnGetLandscapeEditLayerCustomizationInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1051367"></a>

## ILandscapeEditorModule::RegisterHeightmapFileFormat

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 37 · prototype

```
void ILandscapeEditorModule::RegisterHeightmapFileFormat(TSharedRef<ILandscapeHeightmapFileFormat> FileFormat)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051368"></a>

## ILandscapeEditorModule::RegisterWeightmapFileFormat

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 38 · prototype

```
void ILandscapeEditorModule::RegisterWeightmapFileFormat(TSharedRef<ILandscapeWeightmapFileFormat> FileFormat)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051369"></a>

## ILandscapeEditorModule::UnregisterHeightmapFileFormat

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 39 · prototype

```
void ILandscapeEditorModule::UnregisterHeightmapFileFormat(TSharedRef<ILandscapeHeightmapFileFormat> FileFormat)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051370"></a>

## ILandscapeEditorModule::UnregisterWeightmapFileFormat

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 40 · prototype

```
void ILandscapeEditorModule::UnregisterWeightmapFileFormat(TSharedRef<ILandscapeWeightmapFileFormat> FileFormat)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051371"></a>

## ILandscapeEditorModule::GetHeightmapImportDialogTypeString

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 43 · prototype

```
const TCHAR * ILandscapeEditorModule::GetHeightmapImportDialogTypeString() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051372"></a>

## ILandscapeEditorModule::GetWeightmapImportDialogTypeString

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 44 · prototype

```
const TCHAR * ILandscapeEditorModule::GetWeightmapImportDialogTypeString() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051373"></a>

## ILandscapeEditorModule::GetHeightmapExportDialogTypeString

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 45 · prototype

```
const TCHAR * ILandscapeEditorModule::GetHeightmapExportDialogTypeString() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051374"></a>

## ILandscapeEditorModule::GetWeightmapExportDialogTypeString

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 46 · prototype

```
const TCHAR * ILandscapeEditorModule::GetWeightmapExportDialogTypeString() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051375"></a>

## ILandscapeEditorModule::RegisterCustomEditLayerClassLayout

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 49 · prototype

```
void ILandscapeEditorModule::RegisterCustomEditLayerClassLayout(FName ClassName,FOnGetLandscapeEditLayerCustomizationInstance EditLayerLayoutDelegate)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051376"></a>

## ILandscapeEditorModule::UnregisterCustomEditLayerClassLayout

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 50 · prototype

```
void ILandscapeEditorModule::UnregisterCustomEditLayerClassLayout(FName ClassName)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051377"></a>

## ILandscapeEditorModule::QueryCustomEditLayerLayoutRecursive

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 52 · prototype

```
TArray<TSharedRef<IEditLayerCustomization>> ILandscapeEditorModule::QueryCustomEditLayerLayoutRecursive(UStruct * InClass)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051378"></a>

## ILandscapeEditorModule::QueryCustomEditLayerLayoutForClass

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 53 · prototype

```
TSharedPtr<IEditLayerCustomization> ILandscapeEditorModule::QueryCustomEditLayerLayoutForClass(UStruct * InClass)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051379"></a>

## ILandscapeEditorModule::ApplyEditLayerContextMenuCustomizations

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 55 · prototype

```
void ILandscapeEditorModule::ApplyEditLayerContextMenuCustomizations(ULandscapeEditLayerBase * InEditLayer,const TArray<TSharedRef<IEditLayerCustomization>> & InCustomizations,FEditLayerCategoryToEntryMap & OutContextMenuEntryMap)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051380"></a>

## ILandscapeEditorModule::GetHeightmapFormatByExtension

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 58 · prototype

```
const ILandscapeHeightmapFileFormat * ILandscapeEditorModule::GetHeightmapFormatByExtension(const TCHAR * Extension) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051381"></a>

## ILandscapeEditorModule::GetWeightmapFormatByExtension

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 59 · prototype

```
const ILandscapeWeightmapFileFormat * ILandscapeEditorModule::GetWeightmapFormatByExtension(const TCHAR * Extension) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051382"></a>

## ILandscapeEditorModule::GetFormatByExtension

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 62 · function

```
TEnableIf<std::is_same_v<T,uint16>,const ILandscapeHeightmapFileFormat * >::Type ILandscapeEditorModule::GetFormatByExtension(const TCHAR * Extension)
```

Возвращает результат GetHeightmapFormatByExtension с аргументами Extension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GetHeightmapFormatByExtension(Extension)
```

<a id="sym-1051383"></a>

## ILandscapeEditorModule::GetFormatByExtension

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 68 · function

```
TEnableIf<std::is_same_v<T,uint8>,const ILandscapeWeightmapFileFormat * >::Type ILandscapeEditorModule::GetFormatByExtension(const TCHAR * Extension)
```

Возвращает результат GetWeightmapFormatByExtension с аргументами Extension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает GetWeightmapFormatByExtension(Extension)
```

<a id="sym-1051384"></a>

## ILandscapeEditorModule::GetLandscapeLevelViewportCommandList

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 73 · prototype

```
TSharedPtr<FUICommandList> ILandscapeEditorModule::GetLandscapeLevelViewportCommandList() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051385"></a>

## ILandscapeEditorModule::GetImageFileCache

Source/Editor/LandscapeEditor/Public/LandscapeEditorModule.h, строка 75 · prototype

```
FLandscapeImageFileCache & ILandscapeEditorModule::GetImageFileCache() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051386"></a>

## NoiseModeConversion

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 85 · function

```
float NoiseModeConversion(ELandscapeToolNoiseMode Mode,float NoiseAmount,float OriginalValue)
```

AST · строки 85–99

```
87 Выбор ветви — switch (Mode)
89   Ветка ELandscapeToolNoiseMode::Add
90     Обновляет OriginalValue операцией += с NoiseAmount
91     Выходит из ближайшего цикла или switch — break;
92   Ветка ELandscapeToolNoiseMode::Sub
93     Обновляет OriginalValue операцией -= с NoiseAmount
94     Выходит из ближайшего цикла или switch — break;
95   Ветка ELandscapeToolNoiseMode::Both
96     Выходит из ближайшего цикла или switch — break;
98 Возвращает OriginalValue
```

<a id="sym-1051387"></a>

## FGizmoImportLayer::GENERATED_USTRUCT_BODY

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 157 · prototype

```
FGizmoImportLayer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1051388"></a>

## FGizmoImportLayer::FGizmoImportLayer

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 168 · function

```
FGizmoImportLayer::FGizmoImportLayer()
```

AST · строки 168–173

```
169 Инициализирует — : LayerFilename("") , LayerName("") , bNoImport(false)
172 Пустое тело функции.
```

<a id="sym-1051389"></a>

## FLandscapeImportLayer::GENERATED_USTRUCT_BODY

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 201 · prototype

```
FLandscapeImportLayer::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1051390"></a>

## FLandscapeImportLayer::FLandscapeImportLayer

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 220 · function

```
FLandscapeImportLayer::FLandscapeImportLayer()
```

AST · строки 220–227

```
221 Инициализирует — : FLandscapeImportLayerInfo() , ThumbnailMIC(nullptr) , ImportResult(ELandscapeImportResult::Success) , ErrorMessage(FText()) , bSelected(false)
226 Пустое тело функции.
```

<a id="sym-1051391"></a>

## FLandscapePatternBrushWorldSpaceSettings::GENERATED_USTRUCT_BODY

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 233 · prototype

```
FLandscapePatternBrushWorldSpaceSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1051392"></a>

## FLandscapePatternBrushWorldSpaceSettings::FLandscapePatternBrushWorldSpaceSettings

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 249 · function

```
FLandscapePatternBrushWorldSpaceSettings::FLandscapePatternBrushWorldSpaceSettings()
```

AST · строки 249–254

```
250 Инициализирует — : Origin(ForceInit) , Rotation(0.0f) , bCenterTextureOnOrigin(false) , RepeatSize(0.0f)
254 Пустое тело функции.
```

<a id="sym-1051393"></a>

## FLandscapePatternBrushWorldSpaceSettings::FLandscapePatternBrushWorldSpaceSettings

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 256 · function

```
FLandscapePatternBrushWorldSpaceSettings::FLandscapePatternBrushWorldSpaceSettings(const FVector2D & InOrigin,float InRotation,bool bInCenterTextureOnOrigin,float bRepeatSize)
```

AST · строки 256–261

```
257 Инициализирует — : Origin(InOrigin) , Rotation(InRotation) , bCenterTextureOnOrigin(bInCenterTextureOnOrigin) , RepeatSize(bRepeatSize)
261 Пустое тело функции.
```

<a id="sym-1051394"></a>

## FLandscapeTargetLayerAssetFilePath::GENERATED_USTRUCT_BODY

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 267 · prototype

```
FLandscapeTargetLayerAssetFilePath::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1051395"></a>

## FLandscapeTargetLayerAssetFilePath::FLandscapeTargetLayerAssetFilePath

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 275 · function

```
FLandscapeTargetLayerAssetFilePath::FLandscapeTargetLayerAssetFilePath()
```

AST · строки 275–279

```
276 Инициализирует — : bUseAssetDirectoryPath(false) , DirectoryPath()
278 Пустое тело функции.
```

<a id="sym-1051396"></a>

## ULandscapeEditorObject::PostEditChangeProperty

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 797 · prototype

```
void ULandscapeEditorObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050880)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1051397"></a>

## ULandscapeEditorObject::Load

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 801 · prototype

```
void ULandscapeEditorObject::Load()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050882)

<a id="sym-1051398"></a>

## ULandscapeEditorObject::Save

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 802 · prototype

```
void ULandscapeEditorObject::Save()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050883)

<a id="sym-1051399"></a>

## ULandscapeEditorObject::SetbUseSelectedRegion

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 805 · prototype

```
void ULandscapeEditorObject::SetbUseSelectedRegion(bool InbUseSelectedRegion)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050884)

Комментарий исходника

```
Region
```

<a id="sym-1051400"></a>

## ULandscapeEditorObject::SetbUseNegativeMask

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 806 · prototype

```
void ULandscapeEditorObject::SetbUseNegativeMask(bool InbUseNegativeMask)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050885)

<a id="sym-1051401"></a>

## ULandscapeEditorObject::SetPasteMode

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 809 · prototype

```
void ULandscapeEditorObject::SetPasteMode(ELandscapeToolPasteMode InPasteMode)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050886)

Комментарий исходника

```
Copy/Paste
```

<a id="sym-1051402"></a>

## ULandscapeEditorObject::SetAlphaTexture

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 812 · prototype

```
void ULandscapeEditorObject::SetAlphaTexture(UTexture2D * InTexture,ELandscapeTextureColorChannel InTextureChannel)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050890)

Комментарий исходника

```
Alpha/Pattern Brush
```

<a id="sym-1051403"></a>

## ULandscapeEditorObject::HasValidAlphaTextureData

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 813 · prototype

```
bool ULandscapeEditorObject::HasValidAlphaTextureData() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050891)

<a id="sym-1051404"></a>

## ULandscapeEditorObject::GetImportLandscapeData

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 818 · function

```
const TArray<uint16> & ULandscapeEditorObject::GetImportLandscapeData() const
```

Границы Ctags · строки 818–818

```
818 Возвращает ImportLandscape_Data
```

<a id="sym-1051405"></a>

## ULandscapeEditorObject::ClearImportLandscapeData

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 819 · function

```
void ULandscapeEditorObject::ClearImportLandscapeData()
```

Передаёт управление ImportLandscape_Data.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 819–819

```
819 Вызывает ImportLandscape_Data.Empty()
```

<a id="sym-1051406"></a>

## ULandscapeEditorObject::ChooseBestComponentSizeForImport

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 820 · prototype

```
void ULandscapeEditorObject::ChooseBestComponentSizeForImport()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050892)

<a id="sym-1051407"></a>

## ULandscapeEditorObject::ImportLandscapeData

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 821 · prototype

```
void ULandscapeEditorObject::ImportLandscapeData()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050898)

<a id="sym-1051408"></a>

## ULandscapeEditorObject::RefreshImportLayersList

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 822 · prototype

```
void ULandscapeEditorObject::RefreshImportLayersList(bool bRefreshFromTarget=false,bool bRegenerateThumbnails=false)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050903)

<a id="sym-1051409"></a>

## ULandscapeEditorObject::AutoFillTargetLayers

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 823 · prototype

```
void ULandscapeEditorObject::AutoFillTargetLayers(const FString & DefaultTargetLayerAssetPath,const bool bCreateAssetForEmptyLayers)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050904)

<a id="sym-1051410"></a>

## ULandscapeEditorObject::CreateImportLayersInfo

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 824 · prototype

```
ELandscapeImportResult ULandscapeEditorObject::CreateImportLayersInfo(TArray<FLandscapeImportLayerInfo> & OutImportLayerInfos)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050899)

<a id="sym-1051411"></a>

## ULandscapeEditorObject::CreateNewLayersInfo

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 825 · prototype

```
ELandscapeImportResult ULandscapeEditorObject::CreateNewLayersInfo(TArray<FLandscapeImportLayerInfo> & OutNewLayerInfos)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050900)

<a id="sym-1051412"></a>

## ULandscapeEditorObject::InitializeDefaultHeightData

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 826 · prototype

```
void ULandscapeEditorObject::InitializeDefaultHeightData(TArray<uint16> & OutData)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050901)

<a id="sym-1051413"></a>

## ULandscapeEditorObject::ExpandImportData

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 827 · prototype

```
void ULandscapeEditorObject::ExpandImportData(TArray<uint16> & OutHeightData,TArray<FLandscapeImportLayerInfo> & OutImportLayerInfos)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050902)

<a id="sym-1051414"></a>

## ULandscapeEditorObject::UpdateComponentLayerAllowList

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 828 · prototype

```
void ULandscapeEditorObject::UpdateComponentLayerAllowList()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050905)

<a id="sym-1051415"></a>

## ULandscapeEditorObject::UseSingleFileImport

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 829 · prototype

```
bool ULandscapeEditorObject::UseSingleFileImport() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050893)

<a id="sym-1051416"></a>

## ULandscapeEditorObject::OnChangeImportLandscapeResolution

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 830 · prototype

```
void ULandscapeEditorObject::OnChangeImportLandscapeResolution(int32 DescriptorIndex)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050897)

<a id="sym-1051417"></a>

## ULandscapeEditorObject::OnImportHeightmapFilenameChanged

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 831 · function

```
void ULandscapeEditorObject::OnImportHeightmapFilenameChanged()
```

Передаёт управление RefreshImports без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 831–831

```
831 Вызывает RefreshImports()
```

<a id="sym-1051418"></a>

## ULandscapeEditorObject::RefreshImports

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 832 · prototype

```
void ULandscapeEditorObject::RefreshImports()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050894)

<a id="sym-1051419"></a>

## ULandscapeEditorObject::OnImportWeightmapFilenameChanged

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 833 · function

```
void ULandscapeEditorObject::OnImportWeightmapFilenameChanged()
```

Передаёт управление RefreshLayerImports без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 833–833

```
833 Вызывает RefreshLayerImports()
```

<a id="sym-1051420"></a>

## ULandscapeEditorObject::RefreshLayerImports

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 834 · prototype

```
void ULandscapeEditorObject::RefreshLayerImports()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050895)

<a id="sym-1051421"></a>

## ULandscapeEditorObject::RefreshLayerImport

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 835 · prototype

```
void ULandscapeEditorObject::RefreshLayerImport(FLandscapeImportLayer & ImportLayer)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050896)

<a id="sym-1051422"></a>

## ULandscapeEditorObject::ClampLandscapeSize

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 837 · function

```
int32 ULandscapeEditorObject::ClampLandscapeSize(int32 InComponentsCount) const
```

AST · строки 837–841

```
840 Возвращает FMath::Clamp(InComponentsCount, 1, FMath::Min(256, FMath::FloorToInt(8191.0f / (float)(NewLandscape_SectionsPerComponent * NewLandscape_QuadsPerSection))))
```

<a id="sym-1051423"></a>

## ULandscapeEditorObject::CalcComponentsCount

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 843 · function

```
int32 ULandscapeEditorObject::CalcComponentsCount(int32 InResolution) const
```

AST · строки 843–846

```
845 Возвращает ClampLandscapeSize(InResolution / (NewLandscape_SectionsPerComponent * NewLandscape_QuadsPerSection))
```

<a id="sym-1051424"></a>

## ULandscapeEditorObject::NewLandscape_ClampSize

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 848 · function

```
void ULandscapeEditorObject::NewLandscape_ClampSize()
```

AST · строки 848–852

```
850 Записывает в NewLandscape_ComponentCount.X значение ClampLandscapeSize(NewLandscape_ComponentCount.X)
851 Записывает в NewLandscape_ComponentCount.Y значение ClampLandscapeSize(NewLandscape_ComponentCount.Y)
```

<a id="sym-1051425"></a>

## ULandscapeEditorObject::UpdateComponentCount

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 854 · function

```
void ULandscapeEditorObject::UpdateComponentCount()
```

AST · строки 854–880

```
857 Если (ResizeLandscape_QuadsPerSection == 0 || ResizeLandscape_SectionsPerComponent == 0 ||ResizeLandscape_ComponentCount.X == 0 || ResizeLandscape_ComponentCount.Y == 0)
859   Завершает вызов без значения
861 Объявляет — const int32 ComponentSizeQuads = ResizeLandscape_QuadsPerSection * ResizeLandscape_SectionsPerComponent;
862 Объявляет — const int32 Original_ComponentSizeQuads = ResizeLandscape_Original_QuadsPerSection * ResizeLandscape_Original_SectionsPerComponent;
863 Объявляет — const FIntPoint OriginalResolution = ResizeLandscape_Original_ComponentCount * Original_ComponentSizeQuads;
864 Выбор ветви — switch (ResizeLandscape_ConvertMode)
866   Ветка ELandscapeConvertMode::Expand
867     Записывает в ResizeLandscape_ComponentCount.X значение FMath::DivideAndRoundUp(OriginalResolution.X, ComponentSizeQuads)
868     Записывает в ResizeLandscape_ComponentCount.Y значение FMath::DivideAndRoundUp(OriginalResolution.Y, ComponentSizeQuads)
869     Выходит из ближайшего цикла или switch — break;
870   Ветка ELandscapeConvertMode::Clip
871     Записывает в ResizeLandscape_ComponentCount.X значение FMath::Max(1, OriginalResolution.X / ComponentSizeQuads)
872     Записывает в ResizeLandscape_ComponentCount.Y значение FMath::Max(1, OriginalResolution.Y / ComponentSizeQuads)
873     Выходит из ближайшего цикла или switch — break;
874   Ветка ELandscapeConvertMode::Resample
875     Записывает в ResizeLandscape_ComponentCount значение ResizeLandscape_Original_ComponentCount
876     Выходит из ближайшего цикла или switch — break;
877   Ветка default
878     Вызывает check(0)
```

<a id="sym-1051426"></a>

## ULandscapeEditorObject::SetGizmoSnapMode

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 882 · prototype

```
void ULandscapeEditorObject::SetGizmoSnapMode(ELandscapeGizmoSnapType SnapMode)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050887)

<a id="sym-1051427"></a>

## ULandscapeEditorObject::SetParent

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 884 · function

```
void ULandscapeEditorObject::SetParent(FEdModeLandscape * LandscapeParent)
```

Выполняет присваивание ParentMode из LandscapeParent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 884–887

```
886 Записывает в ParentMode значение LandscapeParent
```

<a id="sym-1051428"></a>

## ULandscapeEditorObject::UpdateTargetLayerDisplayOrder

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 889 · prototype

```
void ULandscapeEditorObject::UpdateTargetLayerDisplayOrder()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050906)

<a id="sym-1051429"></a>

## ULandscapeEditorObject::GetCurrentToolStrength

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 891 · prototype

```
float ULandscapeEditorObject::GetCurrentToolStrength() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050907)

<a id="sym-1051430"></a>

## ULandscapeEditorObject::SetCurrentToolStrength

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 892 · prototype

```
void ULandscapeEditorObject::SetCurrentToolStrength(float NewToolStrength)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050908)

<a id="sym-1051431"></a>

## ULandscapeEditorObject::GetCurrentToolBrushRadius

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 894 · prototype

```
float ULandscapeEditorObject::GetCurrentToolBrushRadius() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050909)

<a id="sym-1051432"></a>

## ULandscapeEditorObject::SetCurrentToolBrushRadius

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 895 · prototype

```
void ULandscapeEditorObject::SetCurrentToolBrushRadius(float NewBrushStrength)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050910)

<a id="sym-1051433"></a>

## ULandscapeEditorObject::GetCurrentToolBrushFalloff

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 897 · prototype

```
float ULandscapeEditorObject::GetCurrentToolBrushFalloff() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050911)

<a id="sym-1051434"></a>

## ULandscapeEditorObject::SetCurrentToolBrushFalloff

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 898 · prototype

```
void ULandscapeEditorObject::SetCurrentToolBrushFalloff(float NewBrushFalloff)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050912)

<a id="sym-1051435"></a>

## ULandscapeEditorObject::GetFlattenTarget

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 900 · prototype

```
float ULandscapeEditorObject::GetFlattenTarget(bool bInReturnPreviewValueIfActive) const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050913)

<a id="sym-1051436"></a>

## ULandscapeEditorObject::IsWeightmapTarget

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 904 · prototype

```
bool ULandscapeEditorObject::IsWeightmapTarget() const
```

[Разбор связанной реализации](symbols-1051.md#sym-1050888)

<a id="sym-1051437"></a>

## ULandscapeEditorObject::LoadAlphaTextureSourceData

Source/Editor/LandscapeEditor/Public/LandscapeEditorObject.h, строка 906 · prototype

```
bool ULandscapeEditorObject::LoadAlphaTextureSourceData(UTexture2D * InTexture,TArray<uint8> & OutSourceData,int32 & OutSourceDataSizeX,int32 & OutSourceDataSizeY,ELandscapeTextureColorChannel & InOutTextureChannel)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050889)

<a id="sym-1051438"></a>

## LandscapeEditorUtils::SetHeightmapData

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 18 · prototype

```
bool LandscapeEditorUtils::SetHeightmapData(ALandscapeProxy * Landscape,const TArray<uint16> & Data)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049001)

<a id="sym-1051439"></a>

## LandscapeEditorUtils::SetWeightmapData

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 19 · prototype

```
bool LandscapeEditorUtils::SetWeightmapData(ALandscapeProxy * Landscape,ULandscapeLayerInfoObject * LayerObject,const TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049002)

<a id="sym-1051440"></a>

## LandscapeEditorUtils::GetMaxSizeInComponents

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 21 · prototype

```
int32 LandscapeEditorUtils::GetMaxSizeInComponents()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050915)

<a id="sym-1051441"></a>

## LandscapeEditorUtils::GetImportExportFilename

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 22 · prototype

```
TOptional<FString> LandscapeEditorUtils::GetImportExportFilename(const FString & InDialogTitle,const FString & InStartPath,const FString & InDialogTypeString,bool bInImporting)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050916)

<a id="sym-1051442"></a>

## LandscapeEditorUtils::SaveObjects

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 25 · function

```
void LandscapeEditorUtils::SaveObjects(TArrayView<T * > InObjects)
```

AST · строки 25–30

```
27 Объявляет — TArray<UPackage*> Packages;
28 Вызывает Algo::Transform(InObjects, Packages, [](UObject* InObject) { return InObject->GetPackage(); })
29 Вызывает UEditorLoadingAndSavingUtils::SavePackages(Packages, /* bOnlyDirty = */ false)
```

<a id="sym-1051443"></a>

## LandscapeEditorUtils::SaveObjects::__anonbdfc9c830102

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 28 · function

```
LandscapeEditorUtils::SaveObjects::__anonbdfc9c830102(UObject* InObject)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — []
28 Возвращает InObject->GetPackage()
```

<a id="sym-1051444"></a>

## LandscapeEditorUtils::SaveLandscapeProxies

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 32 · prototype

```
void LandscapeEditorUtils::SaveLandscapeProxies(UWorld * InWorld,TArrayView<ALandscapeProxy * > Proxies)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050917)

<a id="sym-1051445"></a>

## LandscapeEditorUtils::GetLandscapeTargetLayerInfoAssets

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 34 · prototype

```
TArray<FAssetData> LandscapeEditorUtils::GetLandscapeTargetLayerInfoAssets()
```

[Разбор связанной реализации](symbols-1051.md#sym-1050918)

<a id="sym-1051446"></a>

## LandscapeEditorUtils::FindLandscapeTargetLayerInfoAsset

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 35 · prototype

```
TOptional<FAssetData> LandscapeEditorUtils::FindLandscapeTargetLayerInfoAsset(const FName & LayerName,const FString & TargetLayerAssetPackagePath)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050919)

<a id="sym-1051447"></a>

## LandscapeEditorUtils::BuildContextMenuFromCategoryEntryMap

Source/Editor/LandscapeEditor/Public/LandscapeEditorUtils.h, строка 38 · prototype

```
void LandscapeEditorUtils::BuildContextMenuFromCategoryEntryMap(const FEditLayerCategoryToEntryMap & InMap,FMenuBuilder & OutMenuBuilder)
```

[Разбор связанной реализации](symbols-1051.md#sym-1050920)

Комментарий исходника

```
Edit layer context menu customization
```

<a id="sym-1051448"></a>

## FLandscapeFileResolution::FLandscapeFileResolution

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 39 · function

```
GENERATED_USTRUCT_BODY () FLandscapeFileResolution::FLandscapeFileResolution()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1051449"></a>

## FLandscapeFileResolution::FLandscapeFileResolution

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 40 · function

```
FLandscapeFileResolution::FLandscapeFileResolution(uint32 InWidth,uint32 InHeight)
```

AST · строки 40–40

```
40 Инициализирует — : Width(InWidth), Height(InHeight)
40 Пустое тело функции.
```

<a id="sym-1051450"></a>

## operator ==

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 49 · function

```
bool operator ==(const FLandscapeFileResolution & Lhs,const FLandscapeFileResolution & Rhs)
```

AST · строки 49–52

```
51 Возвращает Lhs.Width == Rhs.Width && Lhs.Height == Rhs.Height
```

<a id="sym-1051451"></a>

## operator !=

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 54 · function

```
bool operator !=(const FLandscapeFileResolution & Lhs,const FLandscapeFileResolution & Rhs)
```

AST · строки 54–57

```
56 Возвращает !(Lhs == Rhs)
```

<a id="sym-1051452"></a>

## ILandscapeFileFormat::GetInfo

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 102 · prototype

```
const FLandscapeFileTypeInfo & ILandscapeFileFormat::GetInfo() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051453"></a>

## ILandscapeFileFormat::Validate

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 111 · prototype

```
FLandscapeFileInfo ILandscapeFileFormat::Validate(const TCHAR * Filename,FName LayerName) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051454"></a>

## ILandscapeFileFormat::Validate

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 113 · function

```
FLandscapeFileInfo ILandscapeFileFormat::Validate(const TCHAR * Filename) const
```

Возвращает результат Validate с аргументами Filename, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает Validate(Filename, NAME_None)
```

<a id="sym-1051455"></a>

## ILandscapeFileFormat::Import

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 121 · prototype

```
FLandscapeImportData<T> ILandscapeFileFormat::Import(const TCHAR * Filename,FName LayerName,FLandscapeFileResolution ExpectedResolution) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051456"></a>

## ILandscapeFileFormat::Import

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 123 · function

```
FLandscapeImportData<T> ILandscapeFileFormat::Import(const TCHAR * Filename,FLandscapeFileResolution ExpectedResolution) const
```

Возвращает результат Import с аргументами Filename, NAME_None, ExpectedResolution. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает Import(Filename, NAME_None, ExpectedResolution)
```

<a id="sym-1051457"></a>

## ILandscapeFileFormat::Export

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 132 · function

```
void ILandscapeFileFormat::Export(const TCHAR * Filename,FName LayerName,TArrayView<const T> Data,FLandscapeFileResolution DataResolution,FVector Scale) const
```

AST · строки 132–135

```
134 Вызывает checkf(0, TEXT("File type hasn't implemented support for export - %s"), *FPaths::GetExtension(Filename, true))
```

<a id="sym-1051458"></a>

## ILandscapeFileFormat::Export

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 137 · function

```
void ILandscapeFileFormat::Export(const TCHAR * Filename,TArrayView<const T> Data,FLandscapeFileResolution DataResolution,FVector Scale)
```

Передаёт управление Export с аргументами Filename, NAME_None, Data, DataResolution, Scale. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает Export(Filename, NAME_None, Data, DataResolution, Scale)
```

<a id="sym-1051459"></a>

## ILandscapeFileFormat::~ILandscapeFileFormat

Source/Editor/LandscapeEditor/Public/LandscapeFileFormatInterface.h, строка 145 · prototype

```
ILandscapeFileFormat::~ILandscapeFileFormat()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1051460"></a>

## FLandscapeImportFileDescriptor::FLandscapeImportFileDescriptor

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 19 · function

```
GENERATED_USTRUCT_BODY () FLandscapeImportFileDescriptor::FLandscapeImportFileDescriptor(const FString & InFilePath,const FIntPoint & InCoord)
```

AST · строки 19–20

```
20 Инициализирует — : Coord(InCoord), FilePath(InFilePath)
20 Пустое тело функции.
```

<a id="sym-1051461"></a>

## FLandscapeImportFileDescriptor::FLandscapeImportFileDescriptor

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 22 · function

```
FLandscapeImportFileDescriptor::FLandscapeImportFileDescriptor()
```

AST · строки 22–23

```
23 Инициализирует — : Coord(EForceInit::ForceInit)
23 Пустое тело функции.
```

<a id="sym-1051462"></a>

## FLandscapeImportResolution::FLandscapeImportResolution

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 38 · function

```
GENERATED_USTRUCT_BODY () FLandscapeImportResolution::FLandscapeImportResolution(uint32 InWidth,uint32 InHeight)
```

AST · строки 38–38

```
38 Инициализирует — : Width(InWidth), Height(InHeight)
38 Пустое тело функции.
```

<a id="sym-1051463"></a>

## FLandscapeImportResolution::FLandscapeImportResolution

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 40 · function

```
FLandscapeImportResolution::FLandscapeImportResolution()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1051464"></a>

## operator ==

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 59 · function

```
bool operator ==(const FLandscapeImportResolution & Lhs,const FLandscapeImportResolution & Rhs)
```

AST · строки 59–62

```
61 Возвращает Lhs.Width == Rhs.Width && Lhs.Height == Rhs.Height
```

<a id="sym-1051465"></a>

## operator !=

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 64 · function

```
bool operator !=(const FLandscapeImportResolution & Lhs,const FLandscapeImportResolution & Rhs)
```

AST · строки 64–67

```
66 Возвращает !(Lhs == Rhs)
```

<a id="sym-1051466"></a>

## FLandscapeImportDescriptor::FLandscapeImportDescriptor

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 74 · function

```
GENERATED_USTRUCT_BODY () FLandscapeImportDescriptor::FLandscapeImportDescriptor()
```

AST · строки 74–75

```
75 Инициализирует — : Scale(100, 100, 100)
75 Пустое тело функции.
```

<a id="sym-1051467"></a>

## FLandscapeImportDescriptor::Reset

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 77 · function

```
void FLandscapeImportDescriptor::Reset()
```

AST · строки 77–83

```
79 Вызывает ImportResolutions.Reset()
80 Вызывает FileResolutions.Reset()
81 Вызывает FileDescriptors.Reset()
82 Записывает в Scale значение FVector(100, 100, 100)
```

<a id="sym-1051468"></a>

## FLandscapeImportDescriptor::FindDescriptorIndex

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 85 · function

```
int32 FLandscapeImportDescriptor::FindDescriptorIndex(int32 ImportWidth,int32 ImportHeight)
```

AST · строки 85–96

```
87 Цикл — for (int32 Index = 0; Index < ImportResolutions.Num(); ++Index)
89   Если (ImportResolutions[Index].Width == ImportWidth && ImportResolutions[Index].Height == ImportHeight)
91     Возвращает Index
95 Возвращает INDEX_NONE
```

<a id="sym-1051469"></a>

## FLandscapeImportHelper::GetHeightmapImportDescriptor

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 122 · prototype

```
UE_API ELandscapeImportResult FLandscapeImportHelper::GetHeightmapImportDescriptor(const FString & FilePath,bool bSingleFile,bool bFlipYAxis,FLandscapeImportDescriptor & OutImportDescriptor,FText & OutMessage)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051016)

Комментарий исходника

```
@param FilePath File to import when bSingleFile is true.
@param bSingleFile If false FilePath will be used as the seed to find matching "_xA_yB" files in the same directory.
@param OutImportDescriptor Descriptor output which contains all the information needed to call GetHeightmapImportData.
@param OutMessage In case the result of the operation is  an error or warning, this will contain the reason.
@return If the operation was a Success/Error/Warning.
```

<a id="sym-1051470"></a>

## FLandscapeImportHelper::GetWeightmapImportDescriptor

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 132 · prototype

```
UE_API ELandscapeImportResult FLandscapeImportHelper::GetWeightmapImportDescriptor(const FString & FilePath,bool bSingleFile,bool bFlipYAxis,FName LayerName,FLandscapeImportDescriptor & OutImportDescriptor,FText & OutMessage)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051017)

Комментарий исходника

```
@param FilePath File to import when bSingleFile is true.
@param bSingleFile If false FilePath will be used as the seed to find matching "_xA_yB" files in the same directory.
@param LayerName Name of the Weightmap layer being imported. This can be used by the file formats.
@param OutImportDescriptor Descriptor output which contains all the information needed to call GetHeightmapImportData.
@param OutMessage In case the result of the operation is  an error or warning, this will contain the reason.
@return If the operation was a Success/Error/Warning.
```

<a id="sym-1051471"></a>

## FLandscapeImportHelper::GetHeightmapImportData

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 134 · prototype

```
UE_API ELandscapeImportResult FLandscapeImportHelper::GetHeightmapImportData(const FLandscapeImportDescriptor & ImportDescriptor,int32 DescriptorIndex,TArray<uint16> & OutData,FText & OutMessage)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051018)

<a id="sym-1051472"></a>

## FLandscapeImportHelper::GetWeightmapImportData

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 135 · prototype

```
UE_API ELandscapeImportResult FLandscapeImportHelper::GetWeightmapImportData(const FLandscapeImportDescriptor & ImportDescriptor,int32 DescriptorIndex,FName LayerName,TArray<uint8> & OutData,FText & OutMessage)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051019)

<a id="sym-1051473"></a>

## FLandscapeImportHelper::TransformWeightmapImportData

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 137 · prototype

```
UE_API void FLandscapeImportHelper::TransformWeightmapImportData(const TArray<uint8> & InData,TArray<uint8> & OutData,const FLandscapeImportResolution & CurrentResolution,const FLandscapeImportResolution & RequiredResolution,ELandscapeImportTransformType TransformType=ELandscapeImportTransformType::ExpandCentered,FIntPoint Offset=FIntPoint (0,0))
```

[Разбор связанной реализации](symbols-1052.md#sym-1051020)

<a id="sym-1051474"></a>

## FLandscapeImportHelper::TransformHeightmapImportData

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 138 · prototype

```
UE_API void FLandscapeImportHelper::TransformHeightmapImportData(const TArray<uint16> & InData,TArray<uint16> & OutData,const FLandscapeImportResolution & CurrentResolution,const FLandscapeImportResolution & RequiredResolution,ELandscapeImportTransformType TransformType=ELandscapeImportTransformType::ExpandCentered,FIntPoint Offset=FIntPoint (0,0))
```

[Разбор связанной реализации](symbols-1052.md#sym-1051021)

<a id="sym-1051475"></a>

## FLandscapeImportHelper::ChooseBestComponentSizeForImport

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 140 · prototype

```
UE_API void FLandscapeImportHelper::ChooseBestComponentSizeForImport(int32 Width,int32 Height,int32 & InOutQuadsPerSection,int32 & InOutSectionsPerComponent,FIntPoint & OutComponentCount)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051022)

<a id="sym-1051476"></a>

## FLandscapeImportHelper::ExtractCoordinates

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 142 · prototype

```
UE_API bool FLandscapeImportHelper::ExtractCoordinates(const FString & BaseFilename,FIntPoint & OutCoord,FString & OutBaseFilePattern)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051009)

<a id="sym-1051477"></a>

## FLandscapeImportHelper::GetMatchingFiles

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 143 · prototype

```
UE_API void FLandscapeImportHelper::GetMatchingFiles(const FString & FilePathPattern,TArray<FString> & OutFilePaths)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051010)

<a id="sym-1051478"></a>

## FLandscapeImportHelper::GetImportDescriptor

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 147 · function

```
TEnableIf<std::is_same_v<T,uint16>,ELandscapeImportResult>::Type FLandscapeImportHelper::GetImportDescriptor(const FString & FilePath,bool bSingleFile,bool bFlipYAxis,FName LayerName,FLandscapeImportDescriptor & OutImportDescriptor,FText & OutMessage)
```

Возвращает результат GetHeightmapImportDescriptor с аргументами FilePath, bSingleFile, bFlipYAxis, OutImportDescriptor, OutMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает GetHeightmapImportDescriptor(FilePath, bSingleFile, bFlipYAxis, OutImportDescriptor, OutMessage)
```

<a id="sym-1051479"></a>

## FLandscapeImportHelper::GetImportData

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 153 · function

```
TEnableIf<std::is_same_v<T,uint16>,ELandscapeImportResult>::Type FLandscapeImportHelper::GetImportData(const FLandscapeImportDescriptor & ImportDescriptor,int32 DescriptorIndex,FName LayerName,TArray<T> & OutData,FText & OutMessage)
```

Возвращает результат GetHeightmapImportData с аргументами ImportDescriptor, DescriptorIndex, OutData, OutMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает GetHeightmapImportData(ImportDescriptor, DescriptorIndex, OutData, OutMessage)
```

<a id="sym-1051480"></a>

## FLandscapeImportHelper::TransformImportData

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 158 · function

```
TEnableIf<std::is_same_v<T,uint16>,void>::Type FLandscapeImportHelper::TransformImportData(const TArray<T> & InData,TArray<T> & OutData,const FLandscapeImportResolution & CurrentResolution,const FLandscapeImportResolution & RequiredResolution,ELandscapeImportTransformType TransformType=ELandscapeImportTransformType::ExpandCentered,FIntPoint Offset=FIntPoint (0,0))
```

Возвращает результат TransformHeightmapImportData с аргументами InData, OutData, CurrentResolution, RequiredResolution, TransformType, Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает TransformHeightmapImportData(InData, OutData, CurrentResolution, RequiredResolution, TransformType, Offset)
```

<a id="sym-1051481"></a>

## FLandscapeImportHelper::GetImportDescriptor

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 164 · function

```
TEnableIf<std::is_same_v<T,uint8>,ELandscapeImportResult>::Type FLandscapeImportHelper::GetImportDescriptor(const FString & FilePath,bool bSingleFile,bool bFlipYAxis,FName LayerName,FLandscapeImportDescriptor & OutImportDescriptor,FText & OutMessage)
```

Возвращает результат GetWeightmapImportDescriptor с аргументами FilePath, bSingleFile, bFlipYAxis, LayerName, OutImportDescriptor, OutMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает GetWeightmapImportDescriptor(FilePath, bSingleFile, bFlipYAxis, LayerName, OutImportDescriptor, OutMessage)
```

<a id="sym-1051482"></a>

## FLandscapeImportHelper::GetImportData

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 169 · function

```
TEnableIf<std::is_same_v<T,uint8>,ELandscapeImportResult>::Type FLandscapeImportHelper::GetImportData(const FLandscapeImportDescriptor & ImportDescriptor,int32 DescriptorIndex,FName LayerName,TArray<T> & OutData,FText & OutMessage)
```

Возвращает результат GetWeightmapImportData с аргументами ImportDescriptor, DescriptorIndex, LayerName, OutData, OutMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает GetWeightmapImportData(ImportDescriptor, DescriptorIndex, LayerName, OutData, OutMessage)
```

<a id="sym-1051483"></a>

## FLandscapeImportHelper::TransformImportData

Source/Editor/LandscapeEditor/Public/LandscapeImportHelper.h, строка 174 · function

```
TEnableIf<std::is_same_v<T,uint8>,void>::Type FLandscapeImportHelper::TransformImportData(const TArray<T> & InData,TArray<T> & OutData,const FLandscapeImportResolution & CurrentResolution,const FLandscapeImportResolution & RequiredResolution,ELandscapeImportTransformType TransformType=ELandscapeImportTransformType::ExpandCentered,FIntPoint Offset=FIntPoint (0,0))
```

Возвращает результат TransformWeightmapImportData с аргументами InData, OutData, CurrentResolution, RequiredResolution, TransformType, Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает TransformWeightmapImportData(InData, OutData, CurrentResolution, RequiredResolution, TransformType, Offset)
```

<a id="sym-1051484"></a>

## FLandscapeToolInteractorPosition::FLandscapeToolInteractorPosition

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 32 · function

```
FLandscapeToolInteractorPosition::FLandscapeToolInteractorPosition(FVector2D InPosition,const bool bInModifierPressed,const bool bInAlternateModifierPressed)
```

AST · строки 32–37

```
33 Инициализирует — : Position(InPosition) , bModifierPressed(bInModifierPressed) , bAlternateModifierPressed(bInAlternateModifierPressed)
36 Пустое тело функции.
```

<a id="sym-1051485"></a>

## FLandscapeBrushData::FLandscapeBrushData

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 56 · function

```
FLandscapeBrushData::FLandscapeBrushData()
```

AST · строки 56–59

```
57 Инициализирует — : Bounds()
58 Пустое тело функции.
```

<a id="sym-1051486"></a>

## FLandscapeBrushData::FLandscapeBrushData

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 61 · function

```
FLandscapeBrushData::FLandscapeBrushData(FIntRect InBounds)
```

AST · строки 61–65

```
62 Инициализирует — : Bounds(InBounds)
64 Вызывает BrushAlpha.SetNumZeroed(Bounds.Area())
```

<a id="sym-1051487"></a>

## FLandscapeBrushData::GetBounds

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 67 · function

```
FIntRect FLandscapeBrushData::GetBounds() const
```

AST · строки 67–70

```
69 Возвращает Bounds
```

<a id="sym-1051488"></a>

## FLandscapeBrushData::GetInclusiveBounds

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 73 · function

```
void FLandscapeBrushData::GetInclusiveBounds(int32 & X1,int32 & Y1,int32 & X2,int32 & Y2) const
```

AST · строки 73–79

```
75 Записывает в X1 значение Bounds.Min.X
76 Записывает в Y1 значение Bounds.Min.Y
77 Записывает в X2 значение Bounds.Max.X - 1
78 Записывает в Y2 значение Bounds.Max.Y - 1
```

<a id="sym-1051489"></a>

## FLandscapeBrushData::GetDataPtr

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 81 · function

```
float * FLandscapeBrushData::GetDataPtr(FIntPoint Position)
```

AST · строки 81–84

```
83 Возвращает BrushAlpha.GetData() + (Position.Y - Bounds.Min.Y) * Bounds.Width() + (Position.X - Bounds.Min.X)
```

<a id="sym-1051490"></a>

## FLandscapeBrushData::GetDataPtr

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 85 · function

```
const float * FLandscapeBrushData::GetDataPtr(FIntPoint Position) const
```

AST · строки 85–88

```
87 Возвращает BrushAlpha.GetData() + (Position.Y - Bounds.Min.Y) * Bounds.Width() + (Position.X - Bounds.Min.X)
```

<a id="sym-1051491"></a>

## FLandscapeBrushData::operator bool

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 90 · function

```
FLandscapeBrushData::operator bool() const
```

Границы Ctags · строки 90–93

```
92 Возвращает BrushAlpha.Num() != 0
```

<a id="sym-1051492"></a>

## FLandscapeBrushData::operator !

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 95 · function

```
bool FLandscapeBrushData::operator !() const
```

AST · строки 95–98

```
97 Возвращает !(bool)*this
```

<a id="sym-1051493"></a>

## FLandscapeBrush::MouseMove

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 104 · prototype

```
void FLandscapeBrush::MouseMove(float LandscapeX,float LandscapeY)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051494"></a>

## FLandscapeBrush::GetLastMousePosition

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 105 · function

```
TOptional<FVector2D> FLandscapeBrush::GetLastMousePosition() const
```

AST · строки 105–105

```
105 Возвращает TOptional<FVector2D>()
```

<a id="sym-1051495"></a>

## FLandscapeBrush::ApplyBrush

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 106 · prototype

```
FLandscapeBrushData FLandscapeBrush::ApplyBrush(const TArray<FLandscapeToolInteractorPosition> & InteractorPositions)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051496"></a>

## FLandscapeBrush::FOverlapInfo::operator bool

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 110 · function

```
FLandscapeBrush::FOverlapInfo::operator bool() const
```

Границы Ctags · строки 110–113

```
112 Возвращает ExclusiveBounds.Area() > 0
```

<a id="sym-1051497"></a>

## FLandscapeBrush::FOverlapInfo::operator !

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 115 · function

```
bool FLandscapeBrush::FOverlapInfo::operator !() const
```

AST · строки 115–118

```
117 Возвращает !(bool)*this
```

<a id="sym-1051498"></a>

## FLandscapeBrush::GetOverlapInfo

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 125 · function

```
FOverlapInfo FLandscapeBrush::GetOverlapInfo(const TArray<FLandscapeToolInteractorPosition> & InteractorPositions) const
```

Возвращает результат FOverlapInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает FOverlapInfo()
```

<a id="sym-1051499"></a>

## FLandscapeBrush::InputKey

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 127 · function

```
TOptional<bool> FLandscapeBrush::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 127–127

```
127 Возвращает TOptional<bool>()
```

<a id="sym-1051500"></a>

## FLandscapeBrush::Tick

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 128 · function

```
void FLandscapeBrush::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

Границы Ctags · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1051501"></a>

## FLandscapeBrush::BeginStroke

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 129 · prototype

```
void FLandscapeBrush::BeginStroke(float LandscapeX,float LandscapeY,class FLandscapeTool * CurrentTool)
```

[Разбор связанной реализации](symbols-1050.md#sym-1049244)

<a id="sym-1051502"></a>

## FLandscapeBrush::EndStroke

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 130 · prototype

```
void FLandscapeBrush::EndStroke()
```

[Разбор связанной реализации](symbols-1050.md#sym-1049245)

<a id="sym-1051503"></a>

## FLandscapeBrush::EnterBrush

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 131 · function

```
void FLandscapeBrush::EnterBrush()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1051504"></a>

## FLandscapeBrush::LeaveBrush

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 132 · function

```
void FLandscapeBrush::LeaveBrush()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1051505"></a>

## FLandscapeBrush::~FLandscapeBrush

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 133 · prototype

```
FLandscapeBrush::~FLandscapeBrush()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1051506"></a>

## FLandscapeBrush::GetBrushMaterial

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 134 · function

```
UMaterialInterface * FLandscapeBrush::GetBrushMaterial()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 134–134

```
134 Возвращает nullptr
```

<a id="sym-1051507"></a>

## FLandscapeBrush::GetBrushName

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 135 · prototype

```
const TCHAR * FLandscapeBrush::GetBrushName()
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051508"></a>

## FLandscapeBrush::GetDisplayName

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 136 · prototype

```
FText FLandscapeBrush::GetDisplayName()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051509"></a>

## FLandscapeBrush::GetBrushType

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 137 · function

```
ELandscapeBrushType FLandscapeBrush::GetBrushType()
```

AST · строки 137–137

```
137 Возвращает ELandscapeBrushType::Normal
```

<a id="sym-1051510"></a>

## FLandscapeBrush::AddReferencedObjects

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 140 · function

```
void FLandscapeBrush::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1051511"></a>

## FLandscapeBrush::GetReferencerName

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 141 · function

```
FString FLandscapeBrush::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FLandscapeBrush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает TEXT("FLandscapeBrush")
```

<a id="sym-1051512"></a>

## FLandscapeBrushSet::FLandscapeBrushSet

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 149 · function

```
FLandscapeBrushSet::FLandscapeBrushSet(const TCHAR * InBrushSetName)
```

AST · строки 149–153

```
150 Инициализирует — : BrushSetName(InBrushSetName) , PreviousBrushIndex(0)
152 Пустое тело функции.
```

<a id="sym-1051513"></a>

## FLandscapeBrushSet::~FLandscapeBrushSet

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 159 · function

```
FLandscapeBrushSet::~FLandscapeBrushSet()
```

AST · строки 159–165

```
161 Цикл — for (int32 BrushIdx = 0; BrushIdx < Brushes.Num(); BrushIdx++)
163   Операция — delete Brushes[BrushIdx]
```

<a id="sym-1051514"></a>

## ELandscapeToolTargetTypeMask::FromType

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 182 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ELandscapeToolTargetTypeMask::Type ELandscapeToolTargetTypeMask::FromType(ELandscapeToolTargetType TargetType)
```

AST с фрагментами · строки 182–190

```
184 Если (TargetType == ELandscapeToolTargetType::Invalid)
186   Возвращает ELandscapeToolTargetTypeMask::NA
188 Возвращает (ELandscapeToolTargetTypeMask::Type)(1 << static_cast<uint8>(TargetType))
189 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1051515"></a>

## FLandscapeToolTarget::GetLayerInfos

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 202 · function

```
TArray<ULandscapeLayerInfoObject * > FLandscapeToolTarget::GetLayerInfos() const
```

AST · строки 202–205

```
204 Возвращает { LayerInfo.Get() }
```

<a id="sym-1051516"></a>

## FLandscapeToolTarget::FLandscapeToolTarget

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 207 · function

```
FLandscapeToolTarget::FLandscapeToolTarget()
```

AST · строки 207–213

```
208 Инициализирует — : LandscapeInfo() , TargetType(ELandscapeToolTargetType::Heightmap) , LayerInfo() , LayerName(NAME_None)
212 Пустое тело функции.
```

<a id="sym-1051517"></a>

## FLandscapeTool::EnterTool

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 236 · function

```
void FLandscapeTool::EnterTool()
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1051518"></a>

## FLandscapeTool::IsToolActive

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 237 · function

```
bool FLandscapeTool::IsToolActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 237–237

```
237 Возвращает false
```

<a id="sym-1051519"></a>

## FLandscapeTool::ExitTool

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 238 · function

```
void FLandscapeTool::ExitTool()
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-1051520"></a>

## FLandscapeTool::BeginTool

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 239 · prototype

```
bool FLandscapeTool::BeginTool(FEditorViewportClient * ViewportClient,const FLandscapeToolTarget & Target,const FVector & InHitLocation)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051521"></a>

## FLandscapeTool::EndTool

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 240 · prototype

```
void FLandscapeTool::EndTool(FEditorViewportClient * ViewportClient)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051522"></a>

## FLandscapeTool::Tick

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 241 · function

```
void FLandscapeTool::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

Границы Ctags · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1051523"></a>

## FLandscapeTool::MouseEnter

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 242 · function

```
bool FLandscapeTool::MouseEnter(FEditorViewportClient * InViewportClient,FViewport * InViewport,int32 MouseX,int32 MouseY)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 242–242

```
242 Возвращает true
```

<a id="sym-1051524"></a>

## FLandscapeTool::MouseLeave

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 243 · function

```
bool FLandscapeTool::MouseLeave(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 243–243

```
243 Возвращает true
```

<a id="sym-1051525"></a>

## FLandscapeTool::MouseMove

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 244 · prototype

```
bool FLandscapeTool::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051526"></a>

## FLandscapeTool::HandleClick

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 245 · function

```
bool FLandscapeTool::HandleClick(HHitProxy * HitProxy,const FViewportClick & Click)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–245

```
245 Возвращает false
```

<a id="sym-1051527"></a>

## FLandscapeTool::InputKey

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 246 · function

```
bool FLandscapeTool::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 246–246

```
246 Возвращает false
```

<a id="sym-1051528"></a>

## FLandscapeTool::InputDelta

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 247 · function

```
bool FLandscapeTool::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 247–247

```
247 Возвращает false
```

<a id="sym-1051529"></a>

## FLandscapeTool::GetCursor

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 248 · function

```
bool FLandscapeTool::GetCursor(EMouseCursor::Type & OutCursor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–248

```
248 Возвращает false
```

<a id="sym-1051530"></a>

## FLandscapeTool::BeginTransform

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 251 · function

```
bool FLandscapeTool::BeginTransform(const FGizmoState & InState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 251–251

```
251 Возвращает false
```

<a id="sym-1051531"></a>

## FLandscapeTool::EndTransform

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 254 · function

```
bool FLandscapeTool::EndTransform(const FGizmoState & InState)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 254–254

```
254 Возвращает false
```

<a id="sym-1051532"></a>

## FLandscapeTool::FLandscapeTool

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 256 · function

```
FLandscapeTool::FLandscapeTool()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1051533"></a>

## FLandscapeTool::~FLandscapeTool

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 257 · prototype

```
FLandscapeTool::~FLandscapeTool()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1051534"></a>

## FLandscapeTool::GetToolName

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 258 · prototype

```
const TCHAR * FLandscapeTool::GetToolName() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051535"></a>

## FLandscapeTool::GetDisplayName

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 259 · prototype

```
FText FLandscapeTool::GetDisplayName() const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051536"></a>

## FLandscapeTool::GetDisplayMessage

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 260 · prototype

```
FText FLandscapeTool::GetDisplayMessage() const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1051537"></a>

## FLandscapeTool::SetEditRenderType

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 261 · prototype

```
void FLandscapeTool::SetEditRenderType()
```

[Разбор связанной реализации](symbols-1049.md#sym-1048839)

<a id="sym-1051538"></a>

## FLandscapeTool::Render

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 262 · function

```
void FLandscapeTool::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1051539"></a>

## FLandscapeTool::HitTrace

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 263 · function

```
bool FLandscapeTool::HitTrace(const FVector & TraceStart,const FVector & TraceEnd,FVector & OutHitLocation)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 263–263

```
263 Возвращает false
```

<a id="sym-1051540"></a>

## FLandscapeTool::UseSphereTrace

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 264 · function

```
bool FLandscapeTool::UseSphereTrace() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 264–264

```
264 Возвращает true
```

<a id="sym-1051541"></a>

## FLandscapeTool::SupportsMask

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 265 · function

```
bool FLandscapeTool::SupportsMask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 265–265

```
265 Возвращает true
```

<a id="sym-1051542"></a>

## FLandscapeTool::OverrideSelection

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 266 · function

```
bool FLandscapeTool::OverrideSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 266–266

```
266 Возвращает false
```

<a id="sym-1051543"></a>

## FLandscapeTool::IsSelectionAllowed

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 267 · function

```
bool FLandscapeTool::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–267

```
267 Возвращает false
```

<a id="sym-1051544"></a>

## FLandscapeTool::UsesTransformWidget

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 268 · function

```
bool FLandscapeTool::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–268

```
268 Возвращает false
```

<a id="sym-1051545"></a>

## FLandscapeTool::GetWidgetAxisToDraw

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 269 · function

```
EAxisList::Type FLandscapeTool::GetWidgetAxisToDraw(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 269–269

```
269 Возвращает EAxisList::All
```

<a id="sym-1051546"></a>

## FLandscapeTool::AffectsEditLayers

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 270 · function

```
bool FLandscapeTool::AffectsEditLayers() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 270–270

```
270 Возвращает true
```

<a id="sym-1051547"></a>

## FLandscapeTool::OverrideWidgetLocation

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 272 · function

```
bool FLandscapeTool::OverrideWidgetLocation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 272–272

```
272 Возвращает true
```

<a id="sym-1051548"></a>

## FLandscapeTool::OverrideWidgetRotation

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 273 · function

```
bool FLandscapeTool::OverrideWidgetRotation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 273–273

```
273 Возвращает true
```

<a id="sym-1051549"></a>

## FLandscapeTool::GetWidgetLocation

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 274 · function

```
FVector FLandscapeTool::GetWidgetLocation() const
```

AST · строки 274–274

```
274 Возвращает FVector::ZeroVector
```

<a id="sym-1051550"></a>

## FLandscapeTool::GetWidgetRotation

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 275 · function

```
FMatrix FLandscapeTool::GetWidgetRotation() const
```

AST · строки 275–275

```
275 Возвращает FMatrix::Identity
```

<a id="sym-1051551"></a>

## FLandscapeTool::DisallowMouseDeltaTracking

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 276 · function

```
bool FLandscapeTool::DisallowMouseDeltaTracking() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 276–276

```
276 Возвращает false
```

<a id="sym-1051552"></a>

## FLandscapeTool::GetOverrideCursorVisibility

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 279 · function

```
bool FLandscapeTool::GetOverrideCursorVisibility(bool & bWantsOverride,bool & bHardwareCursorVisible,bool bSoftwareCursorVisible) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 279–279

```
279 Возвращает false
```

<a id="sym-1051553"></a>

## FLandscapeTool::PreConvertMouseMovement

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 282 · function

```
bool FLandscapeTool::PreConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 282–282

```
282 Возвращает false
```

<a id="sym-1051554"></a>

## FLandscapeTool::PostConvertMouseMovement

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 285 · function

```
bool FLandscapeTool::PostConvertMouseMovement(FEditorViewportClient * InViewportClient)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 285–285

```
285 Возвращает false
```

<a id="sym-1051555"></a>

## FLandscapeTool::SetCanToolBeActivated

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 287 · function

```
void FLandscapeTool::SetCanToolBeActivated(bool Value)
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1051556"></a>

## FLandscapeTool::CanToolBeActivated

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 288 · function

```
bool FLandscapeTool::CanToolBeActivated() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 288–288

```
288 Возвращает true
```

<a id="sym-1051557"></a>

## FLandscapeTool::GetActionEditDuplicate

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 290 · function

```
EEditAction::Type FLandscapeTool::GetActionEditDuplicate()
```

AST · строки 290–290

```
290 Возвращает EEditAction::Skip
```

<a id="sym-1051558"></a>

## FLandscapeTool::GetActionEditDelete

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 291 · function

```
EEditAction::Type FLandscapeTool::GetActionEditDelete()
```

AST · строки 291–291

```
291 Возвращает EEditAction::Skip
```

<a id="sym-1051559"></a>

## FLandscapeTool::GetActionEditCut

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 292 · function

```
EEditAction::Type FLandscapeTool::GetActionEditCut()
```

AST · строки 292–292

```
292 Возвращает EEditAction::Skip
```

<a id="sym-1051560"></a>

## FLandscapeTool::GetActionEditCopy

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 293 · function

```
EEditAction::Type FLandscapeTool::GetActionEditCopy()
```

AST · строки 293–293

```
293 Возвращает EEditAction::Skip
```

<a id="sym-1051561"></a>

## FLandscapeTool::GetActionEditPaste

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 294 · function

```
EEditAction::Type FLandscapeTool::GetActionEditPaste()
```

AST · строки 294–294

```
294 Возвращает EEditAction::Skip
```

<a id="sym-1051562"></a>

## FLandscapeTool::ProcessEditDuplicate

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 295 · function

```
bool FLandscapeTool::ProcessEditDuplicate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 295–295

```
295 Возвращает false
```

<a id="sym-1051563"></a>

## FLandscapeTool::ProcessEditDelete

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 296 · function

```
bool FLandscapeTool::ProcessEditDelete()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 296–296

```
296 Возвращает false
```

<a id="sym-1051564"></a>

## FLandscapeTool::ProcessEditCut

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 297 · function

```
bool FLandscapeTool::ProcessEditCut()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 297–297

```
297 Возвращает false
```

<a id="sym-1051565"></a>

## FLandscapeTool::ProcessEditCopy

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 298 · function

```
bool FLandscapeTool::ProcessEditCopy()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 298–298

```
298 Возвращает false
```

<a id="sym-1051566"></a>

## FLandscapeTool::ProcessEditPaste

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 299 · function

```
bool FLandscapeTool::ProcessEditPaste()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 299–299

```
299 Возвращает false
```

<a id="sym-1051567"></a>

## FLandscapeTool::GetToolActionResolutionDelta

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 302 · function

```
int32 FLandscapeTool::GetToolActionResolutionDelta() const
```

AST · строки 302–302

```
302 Возвращает 0
```

<a id="sym-1051568"></a>

## FLandscapeTool::Process

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 305 · function

```
void FLandscapeTool::Process(int32 Index,int32 Arg)
```

AST · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-1051569"></a>

## FLandscapeTool::GetToolType

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 306 · function

```
ELandscapeToolType FLandscapeTool::GetToolType() const
```

AST · строки 306–306

```
306 Возвращает ELandscapeToolType::Normal
```

<a id="sym-1051570"></a>

## FLandscapeTool::GetSupportedTargetType

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 312 · function

```
ELandscapeToolTargetType FLandscapeTool::GetSupportedTargetType() const
```

AST · строки 312–312

```
312 Возвращает ELandscapeToolTargetType::Invalid
```

<a id="sym-1051571"></a>

## FLandscapeTool::GetTargetLayerActionType

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 321 · function

```
ELandscapeTargetLayerActionType FLandscapeTool::GetTargetLayerActionType(const ULandscapeLayerInfoObject * InLayerInfo,bool bInIsModifierPressed,bool bInIsAlternateModifierPressed) const
```

AST · строки 321–324

```
323 Возвращает ELandscapeTargetLayerActionType::None
```

<a id="sym-1051572"></a>

## FLandscapeTool::AddReferencedObjects

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 327 · function

```
void FLandscapeTool::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-1051573"></a>

## FLandscapeTool::GetReferencerName

Source/Editor/LandscapeEditor/Public/LandscapeToolInterface.h, строка 328 · function

```
FString FLandscapeTool::GetReferencerName() const
```

AST · строки 328–331

```
330 Возвращает FString(TEXT("FLandscapeTool::")).Append(GetToolName())
```

<a id="sym-1051574"></a>

## SLandscapeLayerListDialog::~SLandscapeLayerListDialog

Source/Editor/LandscapeEditor/Public/SLandscapeLayerListDialog.h, строка 21 · prototype

```
SLandscapeLayerListDialog::~SLandscapeLayerListDialog()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1051575"></a>

## SLandscapeLayerListDialog::SLATE_BEGIN_ARGS

Source/Editor/LandscapeEditor/Public/SLandscapeLayerListDialog.h, строка 23 · function

```
SLandscapeLayerListDialog::SLATE_BEGIN_ARGS(SLandscapeLayerListDialog)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1051576"></a>

## SLandscapeLayerListDialog::SLATE_END_ARGS

Source/Editor/LandscapeEditor/Public/SLandscapeLayerListDialog.h, строка 24 · prototype

```
SLandscapeLayerListDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1051577"></a>

## SLandscapeLayerListDialog::GetInsertedLayerIndex

Source/Editor/LandscapeEditor/Public/SLandscapeLayerListDialog.h, строка 33 · function

```
int32 SLandscapeLayerListDialog::GetInsertedLayerIndex() const
```

AST · строки 33–33

```
33 Возвращает InsertedLayerIndex
```

<a id="sym-1051578"></a>

## SLandscapeLayerListDialog::OnLayerListUpdated

Source/Editor/LandscapeEditor/Public/SLandscapeLayerListDialog.h, строка 37 · prototype

```
void SLandscapeLayerListDialog::OnLayerListUpdated()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051325)

Комментарий исходника

```
Called when LayerList is changed to update WidgetLayerList and the dialog window.
```

<a id="sym-1051579"></a>

## SLandscapeLayerListDialog::OnGenerateRow

Source/Editor/LandscapeEditor/Public/SLandscapeLayerListDialog.h, строка 40 · prototype

```
TSharedRef<ITableRow> SLandscapeLayerListDialog::OnGenerateRow(TSharedPtr<FWidgetLayerListItem> InListItem,const TSharedRef<STableViewBase> & InOwnerTableView) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051326)

Комментарий исходника

```
Called when a new row is being generated. Converts FWidgetLayerListItem to ITableRow.
```

<a id="sym-1051580"></a>

## SLandscapeLayerListDialog::OnComplete

Source/Editor/LandscapeEditor/Public/SLandscapeLayerListDialog.h, строка 43 · prototype

```
void SLandscapeLayerListDialog::OnComplete()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051327)

Комментарий исходника

```
Called when Complete button is pressed
```

<a id="sym-1051581"></a>

## ALandscapeBlueprintBrush::ALandscapeBlueprintBrush

Source/Editor/LandscapeEditorUtilities/Private/LandscapeBlueprintBrush.cpp, строка 12 · function

```
ALandscapeBlueprintBrush::ALandscapeBlueprintBrush(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1051582"></a>

## IMPLEMENT_MODULE

Source/Editor/LandscapeEditorUtilities/Private/LandscapeEditorUtilitiesModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FLandscapeEditorUtilitiesModule,LandscapeEditorUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1051583"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorLayerCollectionViewModel,Fatal,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1051584"></a>

## FActorLayerCollectionViewModel::FActorLayerCollectionViewModel

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 13 · function

```
FActorLayerCollectionViewModel::FActorLayerCollectionViewModel(const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 13–27

```
14 Инициализирует — : bIsRefreshing( false ) , Editor(InEditor) , WorldLayers(Editor.IsValid() ? Editor->GetEditorSubsystem<ULayersSubsystem>() : nullptr)
19 Если (!Editor.IsValid())
21   Вызывает UE_LOGF(LogActorLayerCollectionViewModel, Fatal, "This function requires Editor.IsValid() == true.")
23 Иначе
23   Если (WorldLayers == nullptr)
25     Вызывает UE_LOGF(LogActorLayerCollectionViewModel, Fatal, "This function requires Editor->GetEditorSubsystem<ULayersSubsystem>() to be already loaded rather than being a nullptr.")
```

<a id="sym-1051585"></a>

## FActorLayerCollectionViewModel::~FActorLayerCollectionViewModel

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 30 · function

```
FActorLayerCollectionViewModel::~FActorLayerCollectionViewModel()
```

AST · строки 30–38

```
32 Если ( Editor.IsValid() )
34   Вызывает WorldLayers->OnLayersChanged().RemoveAll(this)
36   Вызывает Editor->UnregisterForUndo( this )
```

<a id="sym-1051586"></a>

## FActorLayerCollectionViewModel::Initialize

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 41 · function

```
void FActorLayerCollectionViewModel::Initialize()
```

AST · строки 41–51

```
43 Если ( Editor.IsValid() )
45   Вызывает WorldLayers->OnLayersChanged().AddSP(this, &FActorLayerCollectionViewModel::OnLayersChanged)
47   Вызывает Editor->RegisterForUndo( this )
50 Вызывает RefreshLayers()
```

<a id="sym-1051587"></a>

## FActorLayerCollectionViewModel::GetLayers

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 54 · function

```
TArray<TSharedPtr<FActorLayerViewModel>> & FActorLayerCollectionViewModel::GetLayers()
```

Границы Ctags · строки 54–57

```
56 Возвращает Layers
```

<a id="sym-1051588"></a>

## FActorLayerCollectionViewModel::GetActors

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 60 · function

```
const TArray<TWeakObjectPtr<AActor>> & FActorLayerCollectionViewModel::GetActors() const
```

Границы Ctags · строки 60–63

```
62 Возвращает Actors
```

<a id="sym-1051589"></a>

## FActorLayerCollectionViewModel::SetActors

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 66 · function

```
void FActorLayerCollectionViewModel::SetActors(const TArray<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 66–71

```
68 Вызывает Actors.Empty()
69 Вызывает Actors.Append( InActors )
70 Вызывает Refresh()
```

<a id="sym-1051590"></a>

## FActorLayerCollectionViewModel::Refresh

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 74 · function

```
void FActorLayerCollectionViewModel::Refresh()
```

Передаёт управление OnLayersChanged с аргументами  ELayersAction::Reset, NULL, NAME_None . Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает OnLayersChanged( ELayersAction::Reset, NULL, NAME_None )
```

<a id="sym-1051591"></a>

## FActorLayerCollectionViewModel::OnLayersChanged

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 80 · function

```
void FActorLayerCollectionViewModel::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

AST · строки 80–124

```
82 Вызывает check( !bIsRefreshing )
83 Записывает в bIsRefreshing значение true
85 Выбор ветви — switch ( Action )
87   Ветка ELayersAction::Add
89     Если ( ChangedLayer.IsValid() )
91       Объявляет — TSharedRef< FActorLayerViewModel > NewFLayer = FActorLayerViewModel::Create( ChangedLayer, Actors, Editor );
93       Если ( DoAllActorsBelongtoLayer( NewFLayer ) )
95         Вызывает Layers.Add( NewFLayer )
96         Вызывает SortLayers()
99     Иначе
101       Вызывает RefreshLayers()
104     Выходит из ближайшего цикла или switch — break;
106   Ветка ELayersAction::Rename
108     Вызывает SortLayers()
110     Выходит из ближайшего цикла или switch — break;
112   Ветка ELayersAction::Modify
113   Ветка ELayersAction::Delete
114   Ветка ELayersAction::Reset
115   Ветка default
117     Вызывает RefreshLayers()
119     Выходит из ближайшего цикла или switch — break;
122 Вызывает LayersChanged.Broadcast( Action, ChangedLayer, ChangedProperty )
123 Записывает в bIsRefreshing значение false
```

<a id="sym-1051592"></a>

## FActorLayerCollectionViewModel::RefreshLayers

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 127 · function

```
void FActorLayerCollectionViewModel::RefreshLayers()
```

AST · строки 127–145

```
129 Вызывает Layers.Empty()
131 Объявляет — TArray< TWeakObjectPtr< ULayer > > TempLayers;
132 Вызывает WorldLayers->AddAllLayersTo( TempLayers )
134 Цикл — for( auto LayersIt = TempLayers.CreateIterator(); LayersIt; ++LayersIt )
136   Объявляет — TSharedRef< FActorLayerViewModel > NewFLayer = FActorLayerViewModel::Create( *LayersIt, Actors, Editor );
138   Если ( DoAllActorsBelongtoLayer( NewFLayer ) )
140     Вызывает Layers.Add( NewFLayer )
144 Вызывает SortLayers()
```

<a id="sym-1051593"></a>

## FActorLayerCollectionViewModel::DoAllActorsBelongtoLayer

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 148 · function

```
bool FActorLayerCollectionViewModel::DoAllActorsBelongtoLayer(const TSharedRef<FActorLayerViewModel> & Layer)
```

AST · строки 148–167

```
150 Если ( Actors.Num() == 0 )
152   Возвращает false
155 Объявляет — bool result = true;
156 Цикл — for( auto ActorIt = Actors.CreateConstIterator(); result && ActorIt; ++ActorIt )
158   Объявляет — const auto& Actor = *ActorIt;
160   Если ( Actor.IsValid() )
162     Записывает в result значение Actor->Layers.Contains( Layer->GetFName() )
166 Возвращает result
```

<a id="sym-1051594"></a>

## FActorLayerCollectionViewModel::SortLayers

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 170 · function

```
void FActorLayerCollectionViewModel::SortLayers()
```

AST с фрагментами · строки 170–181

```
172 Операция — struct FCompareLayers { FORCEINLINE bool operator()( const TSharedPtr< FActorLayerViewModel >& Lhs, const TSharedPtr< FActorLayerViewModel >& Rhs ) const { return Lhs->GetFName().Compare( Rhs->GetFName() ) < 0; } }
180 Вызывает Layers.Sort( FCompareLayers() )
```

<a id="sym-1051595"></a>

## FActorLayerCollectionViewModel::SortLayers::FCompareLayers::operator ()

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 174 · function

```
bool FActorLayerCollectionViewModel::SortLayers::FCompareLayers::operator ()(const TSharedPtr<FActorLayerViewModel> & Lhs,const TSharedPtr<FActorLayerViewModel> & Rhs) const
```

AST · строки 174–177

```
176 Возвращает Lhs->GetFName().Compare( Rhs->GetFName() ) < 0
```

<a id="sym-1051596"></a>

## FActorLayerCollectionViewModel::AppendLayerNames

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 184 · function

```
void FActorLayerCollectionViewModel::AppendLayerNames(TArray<FName> & OutLayerNames)
```

AST · строки 184–191

```
186 Цикл — for(auto LayersIt = Layers.CreateIterator(); LayersIt; ++LayersIt)
188   Объявляет — const TSharedPtr< FActorLayerViewModel >& Layer = *LayersIt;
189   Вызывает OutLayerNames.Add( Layer->GetFName() )
```

<a id="sym-1051597"></a>

## FActorLayerCollectionViewModel::RemoveActorsFromAllLayers

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 194 · function

```
void FActorLayerCollectionViewModel::RemoveActorsFromAllLayers()
```

AST с фрагментами · строки 194–201

```
196 Объявляет — TArray< FName > LayerNames;
197 Фрагмент с неоднозначным синтаксисом — AppendLayerNames( OUT LayerNames )
197 Операция — ;
199 Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveActorsFromAllLayers", "Remove Actors from Layers") );
200 Вызывает WorldLayers->RemoveActorsFromLayers( Actors, LayerNames )
```

<a id="sym-1051598"></a>

## FActorLayerCollectionViewModel::RemoveActorsFromLayer

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.cpp, строка 204 · function

```
void FActorLayerCollectionViewModel::RemoveActorsFromLayer(const TSharedPtr<FActorLayerViewModel> & Layer)
```

AST · строки 204–208

```
206 Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveActorsFromLayer", "Remove Actors from Layer") );
207 Вызывает WorldLayers->RemoveActorsFromLayer( Actors, Layer->GetFName() )
```

<a id="sym-1051599"></a>

## FActorLayerCollectionViewModel::~FActorLayerCollectionViewModel

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 23 · prototype

```
FActorLayerCollectionViewModel::~FActorLayerCollectionViewModel()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051585)

Комментарий исходника

```
FLayerCloud destructor
```

<a id="sym-1051600"></a>

## FActorLayerCollectionViewModel::Create

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 30 · function

```
TSharedRef<FActorLayerCollectionViewModel> FActorLayerCollectionViewModel::Create(const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 30–36

```
32 Объявляет — const TSharedRef< FActorLayerCollectionViewModel > ViewModel( new FActorLayerCollectionViewModel( InEditor ) );
33 Вызывает ViewModel->Initialize()
35 Возвращает ViewModel
```

<a id="sym-1051601"></a>

## FActorLayerCollectionViewModel::GetLayers

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 42 · prototype

```
TArray<TSharedPtr<FActorLayerViewModel>> & FActorLayerCollectionViewModel::GetLayers()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051587)

Комментарий исходника

```
@return	The list of FLayer objects to be displayed
```

<a id="sym-1051602"></a>

## FActorLayerCollectionViewModel::GetActors

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 45 · prototype

```
const TArray<TWeakObjectPtr<AActor>> & FActorLayerCollectionViewModel::GetActors() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051588)

Комментарий исходника

```
@return	The Actors whose layers should be displayed
```

<a id="sym-1051603"></a>

## FActorLayerCollectionViewModel::SetActors

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 52 · prototype

```
void FActorLayerCollectionViewModel::SetActors(const TArray<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051589)

Комментарий исходника

```
Sets the specified array of Actors whose layers should be displayed

@param	InActors	The Actors whose layers should be displayed
```

<a id="sym-1051604"></a>

## FActorLayerCollectionViewModel::RemoveActorsFromAllLayers

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 55 · prototype

```
void FActorLayerCollectionViewModel::RemoveActorsFromAllLayers()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051597)

Комментарий исходника

```
Removes the set list of Actors from all of their currently assigned Layers
```

<a id="sym-1051605"></a>

## FActorLayerCollectionViewModel::RemoveActorsFromLayer

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 62 · prototype

```
void FActorLayerCollectionViewModel::RemoveActorsFromLayer(const TSharedPtr<FActorLayerViewModel> & Layer)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051598)

Комментарий исходника

```
Removes the set list of Actors from the specified Layer

@param	Layer	The Layer to remove from the actors
```

<a id="sym-1051606"></a>

## FActorLayerCollectionViewModel::DECLARE_DERIVED_EVENT

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 69 · prototype

```
FActorLayerCollectionViewModel::DECLARE_DERIVED_EVENT(FActorLayerCollectionViewModel,ULayersSubsystem::FOnLayersChanged,FOnLayersChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Broadcasts whenever the number of layers changes
```

<a id="sym-1051607"></a>

## FActorLayerCollectionViewModel::OnLayersChanged

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 70 · function

```
FOnLayersChanged & FActorLayerCollectionViewModel::OnLayersChanged()
```

Границы Ctags · строки 70–70

```
70 Возвращает LayersChanged
```

<a id="sym-1051608"></a>

## FActorLayerCollectionViewModel::FActorLayerCollectionViewModel

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 80 · prototype

```
FActorLayerCollectionViewModel::FActorLayerCollectionViewModel(const TWeakObjectPtr<UEditorEngine> & InEditor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051584)

Комментарий исходника

```
in the LayerCloud Constructor

@param	InEditor		The UEditorEngine to use
```

<a id="sym-1051609"></a>

## FActorLayerCollectionViewModel::Initialize

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 83 · prototype

```
void FActorLayerCollectionViewModel::Initialize()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051586)

Комментарий исходника

```
Initializes the FActorLayerCollectionViewModel for use
```

<a id="sym-1051610"></a>

## FActorLayerCollectionViewModel::Refresh

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 86 · prototype

```
void FActorLayerCollectionViewModel::Refresh()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051590)

Комментарий исходника

```
Refreshes any cached information
```

<a id="sym-1051611"></a>

## FActorLayerCollectionViewModel::OnLayersChanged

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 89 · prototype

```
void FActorLayerCollectionViewModel::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051591)

Комментарий исходника

```
Refreshes the Layers list
```

<a id="sym-1051612"></a>

## FActorLayerCollectionViewModel::RefreshLayers

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 92 · prototype

```
void FActorLayerCollectionViewModel::RefreshLayers()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051592)

Комментарий исходника

```
Refreshes the Layers list
```

<a id="sym-1051613"></a>

## FActorLayerCollectionViewModel::SortLayers

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 95 · prototype

```
void FActorLayerCollectionViewModel::SortLayers()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051594)

Комментарий исходника

```
Sorts the Layers list
```

<a id="sym-1051614"></a>

## FActorLayerCollectionViewModel::AppendLayerNames

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 98 · prototype

```
void FActorLayerCollectionViewModel::AppendLayerNames(TArray<FName> & OutLayerNames)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051596)

Комментарий исходника

```
Appends names of the currently exposed layers to the specified array
```

<a id="sym-1051615"></a>

## FActorLayerCollectionViewModel::DoAllActorsBelongtoLayer

Source/Editor/Layers/Private/ActorLayerCollectionViewModel.h, строка 106 · prototype

```
bool FActorLayerCollectionViewModel::DoAllActorsBelongtoLayer(const TSharedRef<FActorLayerViewModel> & Layer)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051593)

Комментарий исходника

```
Returns whether the specified layer has all the specified Actors assigned to it

 @param	Layer		The layer to check actor assignment on
@return				Whether the Layer includes all the specified Actors
```

<a id="sym-1051616"></a>

## FActorLayerViewModel::FActorLayerViewModel

Source/Editor/Layers/Private/ActorLayerViewModel.cpp, строка 9 · function

```
FActorLayerViewModel::FActorLayerViewModel(const TWeakObjectPtr<ULayer> & InLayer,const TArray<TWeakObjectPtr<AActor>> & InActors,const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 9–14

```
10 Инициализирует — : Editor( InEditor ) , Layer( InLayer )
13 Вызывает Actors.Append( InActors )
```

<a id="sym-1051617"></a>

## FActorLayerViewModel::Initialize

Source/Editor/Layers/Private/ActorLayerViewModel.cpp, строка 17 · function

```
void FActorLayerViewModel::Initialize()
```

AST · строки 17–26

```
19 Если ( Editor.IsValid() )
21   Объявляет — ULayersSubsystem* WorldLayers = Editor->GetEditorSubsystem<ULayersSubsystem>();
22   Вызывает WorldLayers->OnLayersChanged().AddSP(this, &FActorLayerViewModel::OnLayersChanged)
24   Вызывает Editor->RegisterForUndo(this)
```

<a id="sym-1051618"></a>

## FActorLayerViewModel::~FActorLayerViewModel

Source/Editor/Layers/Private/ActorLayerViewModel.cpp, строка 29 · function

```
FActorLayerViewModel::~FActorLayerViewModel()
```

AST · строки 29–38

```
31 Если ( Editor.IsValid() )
33   Объявляет — ULayersSubsystem* WorldLayers = Editor->GetEditorSubsystem<ULayersSubsystem>();
34   Вызывает WorldLayers->OnLayersChanged().RemoveAll(this)
36   Вызывает Editor->UnregisterForUndo(this)
```

<a id="sym-1051619"></a>

## FActorLayerViewModel::GetFName

Source/Editor/Layers/Private/ActorLayerViewModel.cpp, строка 41 · function

```
FName FActorLayerViewModel::GetFName() const
```

AST · строки 41–49

```
43 Если ( !Layer.IsValid() )
45   Возвращает NAME_None
48 Возвращает Layer->GetLayerName()
```

<a id="sym-1051620"></a>

## FActorLayerViewModel::GetName

Source/Editor/Layers/Private/ActorLayerViewModel.cpp, строка 52 · function

```
FText FActorLayerViewModel::GetName() const
```

AST · строки 52–60

```
54 Если ( !Layer.IsValid() )
56   Возвращает FText::GetEmpty()
59 Возвращает FText::FromName(Layer->GetLayerName())
```

<a id="sym-1051621"></a>

## FActorLayerViewModel::IsVisible

Source/Editor/Layers/Private/ActorLayerViewModel.cpp, строка 63 · function

```
bool FActorLayerViewModel::IsVisible() const
```

AST · строки 63–71

```
65 Если ( !Layer.IsValid() )
67   Возвращает false
70 Возвращает Layer->IsVisible()
```

<a id="sym-1051622"></a>

## FActorLayerViewModel::OnLayersChanged

Source/Editor/Layers/Private/ActorLayerViewModel.cpp, строка 74 · function

```
void FActorLayerViewModel::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

AST · строки 74–87

```
76 Если ( Action != ELayersAction::Modify && Action != ELayersAction::Reset )
78   Завершает вызов без значения
81 Если ( ChangedLayer.IsValid() && ChangedLayer != Layer )
83   Завершает вызов без значения
86 Вызывает Changed.Broadcast()
```

<a id="sym-1051623"></a>

## FActorLayerViewModel::Refresh

Source/Editor/Layers/Private/ActorLayerViewModel.cpp, строка 90 · function

```
void FActorLayerViewModel::Refresh()
```

Передаёт управление OnLayersChanged с аргументами  ELayersAction::Reset, NULL, NAME_None . Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает OnLayersChanged( ELayersAction::Reset, NULL, NAME_None )
```

<a id="sym-1051624"></a>

## FActorLayerViewModel::~FActorLayerViewModel

Source/Editor/Layers/Private/ActorLayerViewModel.h, строка 22 · prototype

```
FActorLayerViewModel::~FActorLayerViewModel()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051618)

Комментарий исходника

```
FActorLayerViewModel destructor
```

<a id="sym-1051625"></a>

## FActorLayerViewModel::Create

Source/Editor/Layers/Private/ActorLayerViewModel.h, строка 30 · function

```
TSharedRef<FActorLayerViewModel> FActorLayerViewModel::Create(const TWeakObjectPtr<ULayer> & InLayer,const TArray<TWeakObjectPtr<AActor>> & InActors,const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 30–36

```
32 Объявляет — const TSharedRef< FActorLayerViewModel > NewLayer( new FActorLayerViewModel( InLayer, InActors, InEditor ) );
33 Вызывает NewLayer->Initialize()
35 Возвращает NewLayer
```

<a id="sym-1051626"></a>

## FActorLayerViewModel::GetFName

Source/Editor/Layers/Private/ActorLayerViewModel.h, строка 42 · prototype

```
FName FActorLayerViewModel::GetFName() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051619)

Комментарий исходника

```
@return	The Layer's display name as a FName
```

<a id="sym-1051627"></a>

## FActorLayerViewModel::GetName

Source/Editor/Layers/Private/ActorLayerViewModel.h, строка 45 · prototype

```
FText FActorLayerViewModel::GetName() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051620)

Комментарий исходника

```
@return	The Layer's display name as a FString
```

<a id="sym-1051628"></a>

## FActorLayerViewModel::IsVisible

Source/Editor/Layers/Private/ActorLayerViewModel.h, строка 48 · prototype

```
bool FActorLayerViewModel::IsVisible() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051621)

Комментарий исходника

```
@return Whether the Layer is visible
```

<a id="sym-1051629"></a>

## FActorLayerViewModel::FActorLayerViewModel

Source/Editor/Layers/Private/ActorLayerViewModel.h, строка 66 · prototype

```
FActorLayerViewModel::FActorLayerViewModel(const TWeakObjectPtr<ULayer> & InLayer,const TArray<TWeakObjectPtr<AActor>> & InActors,const TWeakObjectPtr<UEditorEngine> & InEditor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051616)

Комментарий исходника

```
FActorLayerViewModel Constructor

@param	InLayer			The Layer to represent
@param	InEditor		The UEditorEngine to use
```

<a id="sym-1051630"></a>

## FActorLayerViewModel::Initialize

Source/Editor/Layers/Private/ActorLayerViewModel.h, строка 69 · prototype

```
void FActorLayerViewModel::Initialize()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051617)

Комментарий исходника

```
Initializes the FActorLayerViewModel for use
```

<a id="sym-1051631"></a>

## FActorLayerViewModel::OnLayersChanged

Source/Editor/Layers/Private/ActorLayerViewModel.h, строка 72 · prototype

```
void FActorLayerViewModel::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051622)

Комментарий исходника

```
Called when a change occurs regarding Layers
```

<a id="sym-1051632"></a>

## FActorLayerViewModel::Refresh

Source/Editor/Layers/Private/ActorLayerViewModel.h, строка 75 · prototype

```
void FActorLayerViewModel::Refresh()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051623)

Комментарий исходника

```
Refreshes any cached information in the FActorLayerViewModel
```

<a id="sym-1051633"></a>

## FActorsAssignedToSpecificLayersFilter::FActorsAssignedToSpecificLayersFilter

Source/Editor/Layers/Private/ActorsAssignedToSpecificLayersFilter.h, строка 14 · function

```
FActorsAssignedToSpecificLayersFilter::FActorsAssignedToSpecificLayersFilter()
```

AST · строки 14–16

```
15 Инициализирует — : TSceneOutlinerFilter<FActorTreeItem>(FSceneOutlinerFilter::EDefaultBehaviour::Fail)
16 Пустое тело функции.
```

<a id="sym-1051634"></a>

## FActorsAssignedToSpecificLayersFilter::PassesFilterImpl

Source/Editor/Layers/Private/ActorsAssignedToSpecificLayersFilter.h, строка 24 · function

```
bool FActorsAssignedToSpecificLayersFilter::PassesFilterImpl(const FActorTreeItem & InItem) const
```

AST · строки 24–44

```
26 Объявляет — const AActor* InActor = InItem.Actor.Get();
27 Если ( LayerNames.Num() == 0 )
29   Возвращает false
32 Если ( InActor->Layers.Num() < LayerNames.Num() )
34   Возвращает false
37 Объявляет — bool bBelongsToLayers = true;
38 Цикл — for( auto LayerIter = LayerNames.CreateConstIterator(); bBelongsToLayers && LayerIter; ++LayerIter )
40   Записывает в bBelongsToLayers значение InActor->Layers.Contains( *LayerIter )
43 Возвращает bBelongsToLayers
```

<a id="sym-1051635"></a>

## FActorsAssignedToSpecificLayersFilter::SetLayers

Source/Editor/Layers/Private/ActorsAssignedToSpecificLayersFilter.h, строка 49 · function

```
void FActorsAssignedToSpecificLayersFilter::SetLayers(const TArray<FName> & InLayerNames)
```

AST · строки 49–59

```
51 Вызывает LayerNames.Empty()
53 Цикл — for( auto LayerNameIter = InLayerNames.CreateConstIterator(); LayerNameIter; ++LayerNameIter )
55   Вызывает LayerNames.AddUnique( *LayerNameIter )
58 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1051636"></a>

## FActorsAssignedToSpecificLayersFilter::AddLayer

Source/Editor/Layers/Private/ActorsAssignedToSpecificLayersFilter.h, строка 64 · function

```
void FActorsAssignedToSpecificLayersFilter::AddLayer(FName LayerName)
```

AST · строки 64–68

```
66 Вызывает LayerNames.AddUnique( LayerName )
67 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1051637"></a>

## FActorsAssignedToSpecificLayersFilter::RemoveLayer

Source/Editor/Layers/Private/ActorsAssignedToSpecificLayersFilter.h, строка 73 · function

```
bool FActorsAssignedToSpecificLayersFilter::RemoveLayer(FName LayerName)
```

AST · строки 73–76

```
75 Возвращает LayerNames.Remove( LayerName ) > 0
```

<a id="sym-1051638"></a>

## FActorsAssignedToSpecificLayersFilter::ClearLayers

Source/Editor/Layers/Private/ActorsAssignedToSpecificLayersFilter.h, строка 81 · function

```
void FActorsAssignedToSpecificLayersFilter::ClearLayers()
```

AST · строки 81–85

```
83 Вызывает LayerNames.Empty()
84 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1051639"></a>

## FLayersViewCommands::FLayersViewCommands

Source/Editor/Layers/Private/LayerCollectionViewCommands.h, строка 22 · function

```
FLayersViewCommands::FLayersViewCommands()
```

AST · строки 22–30

```
22 Инициализирует — : TCommands<FLayersViewCommands> ( "LayersView", // Context name for fast lookup NSLOCTEXT("Contexts", "LayersView", "Layers"), // Localized context name for displaying "LevelEditor", // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
29 Пустое тело функции.
```

<a id="sym-1051640"></a>

## FLayersViewCommands::RegisterCommands

Source/Editor/Layers/Private/LayerCollectionViewCommands.h, строка 35 · function

```
void FLayersViewCommands::RegisterCommands()
```

AST · строки 35–50

```
37 Вызывает UI_COMMAND( CreateEmptyLayer, "Create Empty Layer", "Creates a new empty Layer", EUserInterfaceActionType::Button, FInputChord() )
38 Вызывает UI_COMMAND( AddSelectedActorsToNewLayer, "Add Selected Actors to New Layer", "Adds the actors currently selected in the active viewport to a new layer", EUserInterfaceActionType::Button, FInputChord() )
39 Вызывает UI_COMMAND( AddSelectedActorsToSelectedLayer, "Add Selected Actors to Selected Layers", "Adds the actors currently selected in the viewport to the selected layers", EUserInterfaceActionType::Button, FInputChord() )
40 Вызывает UI_COMMAND( RemoveSelectedActorsFromSelectedLayer, "Remove Selected Actors from Layers", "Removes the actors currently selected in the viewport from the selected layers", EUserInterfaceActionType::Button, FInputChord() )
42 Вызывает UI_COMMAND( SelectActors, "Select Actors", "Actors in the selected Layers becomes the viewport's selection", EUserInterfaceActionType::Button, FInputChord() )
43 Вызывает UI_COMMAND( AppendActorsToSelection, "Append Actors to Selection", "Adds the Actors in the selected Layers to the viewport's existing selection", EUserInterfaceActionType::Button, FInputChord() )
44 Вызывает UI_COMMAND( DeselectActors, "Deselect Actors", "Removes the Actors in the selected Layers from the viewport's existing selection", EUserInterfaceActionType::Button, FInputChord() )
46 Вызывает UI_COMMAND( ToggleSelectedLayersVisibility, "Toggle Visibility of Selected Layers", "Toggles the visibility of the selected layers in the viewports", EUserInterfaceActionType::Button, FInputChord() )
47 Вызывает UI_COMMAND( MakeAllLayersVisible, "Make All Layers Visible", "Toggles all layers to a visible state in the viewports", EUserInterfaceActionType::Button, FInputChord() )
49 Вызывает UI_COMMAND( RequestRenameLayer, "Rename", "Rename the selected layer.", EUserInterfaceActionType::Button, FInputChord( EKeys::F2 ) )
```

<a id="sym-1051641"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLayerCollectionViewModel,Fatal,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1051642"></a>

## FLayerCollectionViewModel::FLayerCollectionViewModel

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 14 · function

```
FLayerCollectionViewModel::FLayerCollectionViewModel(const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 14–30

```
15 Инициализирует — : bIsRefreshing( false ) , Filters( MakeShareable( new LayerFilterCollection ) ) , CommandList( MakeShareable( new FUICommandList ) ) , Editor( InEditor ) , WorldLayers(Editor.IsValid() ? Editor->GetEditorSubsystem<ULayersSubsystem>() : nullptr)
22 Если (!Editor.IsValid())
24   Вызывает UE_LOGF(LogLayerCollectionViewModel, Fatal, "This function requires Editor.IsValid() == true.")
26 Иначе
26   Если (WorldLayers == nullptr)
28     Вызывает UE_LOGF(LogLayerCollectionViewModel, Fatal, "This function requires Editor->GetEditorSubsystem<ULayersSubsystem>() to be already loaded rather than being a nullptr.")
```

<a id="sym-1051643"></a>

## FLayerCollectionViewModel::~FLayerCollectionViewModel

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 33 · function

```
FLayerCollectionViewModel::~FLayerCollectionViewModel()
```

AST · строки 33–42

```
35 Вызывает Filters->OnChanged().RemoveAll( this )
36 Вызывает WorldLayers->OnLayersChanged().RemoveAll( this )
38 Если ( Editor.IsValid() )
40   Вызывает Editor->UnregisterForUndo( this )
```

<a id="sym-1051644"></a>

## FLayerCollectionViewModel::Initialize

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 45 · function

```
void FLayerCollectionViewModel::Initialize()
```

AST · строки 45–58

```
47 Вызывает BindCommands()
49 Вызывает Filters->OnChanged().AddSP( this, &FLayerCollectionViewModel::OnFilterChanged )
50 Вызывает WorldLayers->OnLayersChanged().AddSP( this, &FLayerCollectionViewModel::OnLayersChanged )
52 Если ( Editor.IsValid() )
54   Вызывает Editor->RegisterForUndo( this )
57 Вызывает Refresh()
```

<a id="sym-1051645"></a>

## FLayerCollectionViewModel::BindCommands

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 61 · function

```
void FLayerCollectionViewModel::BindCommands()
```

AST · строки 61–112

```
63 Объявляет — const FLayersViewCommands& Commands = FLayersViewCommands::Get();
64 Объявляет — FUICommandList& ActionList = *CommandList;
66 Вызывает ActionList.MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::DeleteLayer_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::DeleteLayer_CanExecute ) )
70 Вызывает ActionList.MapAction( Commands.AddSelectedActorsToSelectedLayer, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_CanExecute ) )
74 Вызывает ActionList.MapAction( Commands.CreateEmptyLayer, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::CreateEmptyLayer_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::CreateEmptyLayer_CanExecute ) )
78 Вызывает ActionList.MapAction( Commands.AddSelectedActorsToNewLayer, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::AddSelectedActorsToNewLayer_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::AddSelectedActorsToNewLayer_CanExecute ) )
82 Вызывает ActionList.MapAction( Commands.RemoveSelectedActorsFromSelectedLayer, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_CanExecute ) )
87 Вызывает ActionList.MapAction( Commands.SelectActors, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::SelectActors_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::SelectActors_CanExecute ) )
91 Вызывает ActionList.MapAction( Commands.AppendActorsToSelection, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::AppendActorsToSelection_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::AppendActorsToSelection_CanExecute ) )
95 Вызывает ActionList.MapAction( Commands.DeselectActors, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::DeselectActors_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::DeselectActors_CanExecute ) )
100 Вызывает ActionList.MapAction( Commands.ToggleSelectedLayersVisibility, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::ToggleSelectedLayersVisibility_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::ToggleSelectedLayersVisibility_CanExecute ) )
104 Вызывает ActionList.MapAction( Commands.MakeAllLayersVisible, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::MakeAllLayersVisible_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::MakeAllLayersVisible_CanExecute ) )
109 Вызывает ActionList.MapAction( Commands.RequestRenameLayer, FExecuteAction::CreateSP( this, &FLayerCollectionViewModel::RequestRenameLayer_Executed ), FCanExecuteAction::CreateSP( this, &FLayerCollectionViewModel::RequestRenameLayer_CanExecute ) )
```

<a id="sym-1051646"></a>

## FLayerCollectionViewModel::AddFilter

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 115 · function

```
void FLayerCollectionViewModel::AddFilter(const TSharedRef<LayerFilter> & InFilter)
```

AST · строки 115–119

```
117 Вызывает Filters->Add( InFilter )
118 Вызывает OnFilterChanged()
```

<a id="sym-1051647"></a>

## FLayerCollectionViewModel::RemoveFilter

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 122 · function

```
void FLayerCollectionViewModel::RemoveFilter(const TSharedRef<LayerFilter> & InFilter)
```

AST · строки 122–126

```
124 Вызывает Filters->Remove( InFilter )
125 Вызывает OnFilterChanged()
```

<a id="sym-1051648"></a>

## FLayerCollectionViewModel::GetLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 129 · function

```
TArray<TSharedPtr<FLayerViewModel>> & FLayerCollectionViewModel::GetLayers()
```

Границы Ctags · строки 129–132

```
131 Возвращает FilteredLayerViewModels
```

<a id="sym-1051649"></a>

## FLayerCollectionViewModel::GetSelectedLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 135 · function

```
const TArray<TSharedPtr<FLayerViewModel>> & FLayerCollectionViewModel::GetSelectedLayers() const
```

Границы Ctags · строки 135–138

```
137 Возвращает SelectedLayers
```

<a id="sym-1051650"></a>

## FLayerCollectionViewModel::GetSelectedLayerNames

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 141 · function

```
void FLayerCollectionViewModel::GetSelectedLayerNames(OUT TArray<FName> & OutSelectedLayerNames) const
```

Передаёт управление AppendSelectLayerNames с аргументами  OutSelectedLayerNames . Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает AppendSelectLayerNames( OutSelectedLayerNames )
```

<a id="sym-1051651"></a>

## FLayerCollectionViewModel::SetSelectedLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 147 · function

```
void FLayerCollectionViewModel::SetSelectedLayers(const TArray<TSharedPtr<FLayerViewModel>> & InSelectedLayers)
```

AST · строки 147–152

```
149 Вызывает SelectedLayers.Empty()
150 Вызывает SelectedLayers.Append( InSelectedLayers )
151 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1051652"></a>

## FLayerCollectionViewModel::SetSelectedLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 155 · function

```
void FLayerCollectionViewModel::SetSelectedLayers(const TArray<FName> & LayerNames)
```

AST · строки 155–169

```
157 Вызывает SelectedLayers.Empty()
158 Цикл — for( auto LayerIter = FilteredLayerViewModels.CreateConstIterator(); LayerIter; ++LayerIter )
160   Объявляет — const auto LayerViewModel = *LayerIter;
162   Если ( LayerNames.Contains( LayerViewModel->GetFName() ) )
164     Вызывает SelectedLayers.Add( LayerViewModel )
168 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1051653"></a>

## FLayerCollectionViewModel::SetSelectedLayer

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 172 · function

```
void FLayerCollectionViewModel::SetSelectedLayer(const FName & LayerName)
```

AST · строки 172–187

```
174 Вызывает SelectedLayers.Empty()
175 Цикл — for( auto LayerIter = FilteredLayerViewModels.CreateConstIterator(); LayerIter; ++LayerIter )
177   Объявляет — const auto LayerViewModel = *LayerIter;
179   Если ( LayerName == LayerViewModel->GetFName() )
181     Вызывает SelectedLayers.Add( LayerViewModel )
182     Выходит из ближайшего цикла или switch — break;
186 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-1051654"></a>

## FLayerCollectionViewModel::GetCommandList

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 190 · function

```
const TSharedRef<FUICommandList> FLayerCollectionViewModel::GetCommandList() const
```

AST · строки 190–193

```
192 Возвращает CommandList
```

<a id="sym-1051655"></a>

## FLayerCollectionViewModel::OnFilterChanged

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 196 · function

```
void FLayerCollectionViewModel::OnFilterChanged()
```

AST · строки 196–200

```
198 Вызывает RefreshFilteredLayers()
199 Вызывает LayersChanged.Broadcast( ELayersAction::Reset, NULL, NAME_None )
```

<a id="sym-1051656"></a>

## FLayerCollectionViewModel::Refresh

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 203 · function

```
void FLayerCollectionViewModel::Refresh()
```

AST · строки 203–207

```
205 Вызывает WorldLayers->UpdateAllActorsVisibility( true, true )
206 Вызывает OnLayersChanged( ELayersAction::Reset, NULL, NAME_None )
```

<a id="sym-1051657"></a>

## FLayerCollectionViewModel::OnLayersChanged

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 210 · function

```
void FLayerCollectionViewModel::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

AST · строки 210–242

```
212 Вызывает check( !bIsRefreshing )
213 Записывает в bIsRefreshing значение true
215 Выбор ветви — switch ( Action )
217   Ветка ELayersAction::Add
218     Вызывает OnLayerAdded( ChangedLayer )
219     Выходит из ближайшего цикла или switch — break;
221   Ветка ELayersAction::Rename
223     Вызывает SortFilteredLayers()
224     Выходит из ближайшего цикла или switch — break;
226   Ветка ELayersAction::Modify
227     Вызывает RefreshFilteredLayers()
228     Выходит из ближайшего цикла или switch — break;
230   Ветка ELayersAction::Delete
231     Вызывает OnLayerDelete()
232     Выходит из ближайшего цикла или switch — break;
234   Ветка ELayersAction::Reset
235   Ветка default
236     Вызывает OnResetLayers()
237     Выходит из ближайшего цикла или switch — break;
240 Вызывает LayersChanged.Broadcast( Action, ChangedLayer, ChangedProperty )
241 Записывает в bIsRefreshing значение false
```

<a id="sym-1051658"></a>

## FLayerCollectionViewModel::OnResetLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 245 · function

```
void FLayerCollectionViewModel::OnResetLayers()
```

AST · строки 245–261

```
247 Объявляет — TArray< TWeakObjectPtr< ULayer > > ActualLayers;
248 Вызывает WorldLayers->AddAllLayersTo( ActualLayers )
250 Вызывает FilteredLayerViewModels.Empty()
254 Вызывает DestructivelyPurgeInvalidViewModels( ActualLayers )
257 Вызывает CreateViewModels( ActualLayers )
260 Вызывает RefreshFilteredLayers()
```

<a id="sym-1051659"></a>

## FLayerCollectionViewModel::OnLayerAdded

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 264 · function

```
void FLayerCollectionViewModel::OnLayerAdded(const TWeakObjectPtr<ULayer> & AddedLayer)
```

AST · строки 264–279

```
266 Если ( !AddedLayer.IsValid() )
268   Вызывает OnResetLayers()
269   Завершает вызов без значения
272 Объявляет — const TSharedRef< FLayerViewModel > NewLayerViewModel = FLayerViewModel::Create( AddedLayer, Editor );
273 Вызывает NewLayerViewModel->OnVisibilityToggled().AddSP( this, &FLayerCollectionViewModel::ToggleLayerVisibility )
274 Вызывает AllLayerViewModels.Add( NewLayerViewModel )
277 Вызывает FilteredLayerViewModels.Add( NewLayerViewModel )
278 Вызывает SortFilteredLayers()
```

<a id="sym-1051660"></a>

## FLayerCollectionViewModel::OnLayerDelete

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 282 · function

```
void FLayerCollectionViewModel::OnLayerDelete()
```

AST · строки 282–288

```
284 Объявляет — TArray< TWeakObjectPtr< ULayer > > ActualLayers;
285 Вызывает WorldLayers->AddAllLayersTo( ActualLayers )
287 Вызывает DestructivelyPurgeInvalidViewModels( ActualLayers )
```

<a id="sym-1051661"></a>

## FLayerCollectionViewModel::DestructivelyPurgeInvalidViewModels

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 291 · function

```
void FLayerCollectionViewModel::DestructivelyPurgeInvalidViewModels(TArray<TWeakObjectPtr<ULayer>> & InLayers)
```

AST · строки 291–307

```
293 Цикл — for( int LayerIndex = AllLayerViewModels.Num() - 1; LayerIndex >= 0; --LayerIndex )
295   Объявляет — const auto LayerViewModel = AllLayerViewModels[ LayerIndex ];
296   Объявляет — const auto Layer = LayerViewModel->GetDataSource();
300   Если ( !Layer.IsValid() || InLayers.Remove( Layer ) == 0 )
302     Вызывает AllLayerViewModels.RemoveAt( LayerIndex )
303     Вызывает FilteredLayerViewModels.Remove( LayerViewModel )
304     Вызывает SelectedLayers.Remove( LayerViewModel )
```

<a id="sym-1051662"></a>

## FLayerCollectionViewModel::CreateViewModels

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 310 · function

```
void FLayerCollectionViewModel::CreateViewModels(const TArray<TWeakObjectPtr<ULayer>> & InLayers)
```

AST · строки 310–323

```
312 Цикл — for( auto LayerIt = InLayers.CreateConstIterator(); LayerIt; ++LayerIt )
314   Объявляет — const TSharedRef< FLayerViewModel > NewLayerViewModel = FLayerViewModel::Create( *LayerIt, Editor );
315   Вызывает NewLayerViewModel->OnVisibilityToggled().AddSP( this, &FLayerCollectionViewModel::ToggleLayerVisibility )
316   Вызывает AllLayerViewModels.Add( NewLayerViewModel )
318   Если ( Filters->PassesAllFilters( NewLayerViewModel ) )
320     Вызывает FilteredLayerViewModels.Add( NewLayerViewModel )
```

<a id="sym-1051663"></a>

## FLayerCollectionViewModel::RefreshFilteredLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 326 · function

```
void FLayerCollectionViewModel::RefreshFilteredLayers()
```

AST · строки 326–340

```
328 Вызывает FilteredLayerViewModels.Empty()
330 Цикл — for( auto LayerIt = AllLayerViewModels.CreateIterator(); LayerIt; ++LayerIt )
332   Объявляет — const auto LayerViewModel = *LayerIt;
333   Если ( Filters->PassesAllFilters( LayerViewModel ) )
335     Вызывает FilteredLayerViewModels.Add( LayerViewModel )
339 Вызывает SortFilteredLayers()
```

<a id="sym-1051664"></a>

## FLayerCollectionViewModel::SortFilteredLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 343 · function

```
void FLayerCollectionViewModel::SortFilteredLayers()
```

AST с фрагментами · строки 343–354

```
345 Операция — struct FCompareLayers { FORCEINLINE bool operator()( const TSharedPtr< FLayerViewModel >& Lhs, const TSharedPtr< FLayerViewModel >& Rhs ) const { return Lhs->GetFName().Compare( Rhs->GetFName() ) < 0; } }
353 Вызывает FilteredLayerViewModels.Sort( FCompareLayers() )
```

<a id="sym-1051665"></a>

## FLayerCollectionViewModel::SortFilteredLayers::FCompareLayers::operator ()

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 347 · function

```
bool FLayerCollectionViewModel::SortFilteredLayers::FCompareLayers::operator ()(const TSharedPtr<FLayerViewModel> & Lhs,const TSharedPtr<FLayerViewModel> & Rhs) const
```

AST · строки 347–350

```
349 Возвращает Lhs->GetFName().Compare( Rhs->GetFName() ) < 0
```

<a id="sym-1051666"></a>

## FLayerCollectionViewModel::AppendSelectLayerNames

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 357 · function

```
void FLayerCollectionViewModel::AppendSelectLayerNames(TArray<FName> & OutLayerNames) const
```

AST · строки 357–364

```
359 Цикл — for(auto LayersIt = SelectedLayers.CreateConstIterator(); LayersIt; ++LayersIt)
361   Объявляет — const TSharedPtr< FLayerViewModel >& Layer = *LayersIt;
362   Вызывает OutLayerNames.Add( Layer->GetFName() )
```

<a id="sym-1051667"></a>

## FLayerCollectionViewModel::AddActorsToNewLayer

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 366 · function

```
void FLayerCollectionViewModel::AddActorsToNewLayer(TArray<TWeakObjectPtr<AActor>> Actors)
```

AST · строки 366–373

```
368 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddActorsToNewLayer", "Add Selected Actors to New Layer") );
369 Объявляет — const FName NewLayerName = GenerateUniqueLayerName();
370 Вызывает WorldLayers->AddActorsToLayer( Actors, NewLayerName )
372 Вызывает SetSelectedLayer( NewLayerName )
```

<a id="sym-1051668"></a>

## FLayerCollectionViewModel::GenerateUniqueLayerName

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 375 · function

```
FName FLayerCollectionViewModel::GenerateUniqueLayerName() const
```

AST · строки 375–387

```
377 Объявляет — FName DefaultName;
378 Объявляет — int32 LayerIndex = 0;
379 Тело цикла — do
381   Операция — ++LayerIndex
382   Записывает в DefaultName значение FName( *FString::Printf( TEXT("Layer%d"), LayerIndex ) )
379 Условие продолжения — ( WorldLayers->IsLayer( DefaultName ) )
386 Возвращает DefaultName
```

<a id="sym-1051669"></a>

## FLayerCollectionViewModel::DeleteLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 391 · function

```
void FLayerCollectionViewModel::DeleteLayer_Executed()
```

AST · строки 391–404

```
393 Если (SelectedLayers.Num() == 0)
395   Завершает вызов без значения
398 Объявляет — TArray< FName > SelectedLayerNames;
399 Вызывает AppendSelectLayerNames(SelectedLayerNames)
401 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteLayer", "Delete Layer"));
403 Вызывает WorldLayers->DeleteLayers(SelectedLayerNames)
```

<a id="sym-1051670"></a>

## FLayerCollectionViewModel::DeleteLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 406 · function

```
bool FLayerCollectionViewModel::DeleteLayer_CanExecute() const
```

AST · строки 406–409

```
408 Возвращает SelectedLayers.Num() > 0
```

<a id="sym-1051671"></a>

## FLayerCollectionViewModel::CreateEmptyLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 413 · function

```
void FLayerCollectionViewModel::CreateEmptyLayer_Executed()
```

AST · строки 413–425

```
415 Объявляет — const FScopedTransaction Transaction( LOCTEXT("CreateEmptyLayer", "Create Empty Layer") );
416 Объявляет — const FName NewLayerName = GenerateUniqueLayerName();
417 Вызывает WorldLayers->CreateLayer( NewLayerName )
419 Вызывает SetSelectedLayer( NewLayerName )
421 Если (RequestRenameLayer_CanExecute())
423   Вызывает RequestRenameLayer_Executed()
```

<a id="sym-1051672"></a>

## FLayerCollectionViewModel::CreateEmptyLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 427 · function

```
bool FLayerCollectionViewModel::CreateEmptyLayer_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 427–430

```
429 Возвращает true
```

<a id="sym-1051673"></a>

## FLayerCollectionViewModel::AddSelectedActorsToNewLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 434 · function

```
void FLayerCollectionViewModel::AddSelectedActorsToNewLayer_Executed()
```

AST · строки 434–446

```
436 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddSelectedActorsToNewLayer", "Add Actors to New Layer") );
437 Объявляет — const FName NewLayerName = GenerateUniqueLayerName();
438 Вызывает WorldLayers->AddSelectedActorsToLayer( NewLayerName )
440 Вызывает SetSelectedLayer( NewLayerName )
442 Если (RequestRenameLayer_CanExecute())
444   Вызывает RequestRenameLayer_Executed()
```

<a id="sym-1051674"></a>

## FLayerCollectionViewModel::AddSelectedActorsToNewLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 448 · function

```
bool FLayerCollectionViewModel::AddSelectedActorsToNewLayer_CanExecute() const
```

AST · строки 448–451

```
450 Возвращает Editor->GetSelectedActorCount() > 0
```

<a id="sym-1051675"></a>

## FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 455 · function

```
void FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_Executed()
```

AST · строки 455–468

```
457 Если ( SelectedLayers.Num() == 0 )
459   Завершает вызов без значения
462 Объявляет — TArray< FName > SelectedLayerNames;
463 Вызывает AppendSelectLayerNames( SelectedLayerNames )
465 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddSelectedActorsToSelectedLayer", "Add Selected Actors to Layer") );
467 Вызывает WorldLayers->AddSelectedActorsToLayers( SelectedLayerNames )
```

<a id="sym-1051676"></a>

## FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 470 · function

```
bool FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_CanExecute() const
```

AST · строки 470–473

```
472 Возвращает SelectedLayers.Num() > 0 && Editor->GetSelectedActorCount() > 0
```

<a id="sym-1051677"></a>

## FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 477 · function

```
void FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_Executed()
```

AST · строки 477–490

```
479 Если ( SelectedLayers.Num() == 0 )
481   Завершает вызов без значения
484 Объявляет — TArray< FName > SelectedLayerNames;
485 Вызывает AppendSelectLayerNames( SelectedLayerNames )
487 Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveSelectedActorsFromSelectedLayer", "Remove Selected Actors to Layer") );
489 Вызывает WorldLayers->RemoveSelectedActorsFromLayers( SelectedLayerNames )
```

<a id="sym-1051678"></a>

## FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 492 · function

```
bool FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_CanExecute() const
```

AST · строки 492–495

```
494 Возвращает SelectedLayers.Num() > 0 && Editor->GetSelectedActorCount() > 0
```

<a id="sym-1051679"></a>

## FLayerCollectionViewModel::SelectActors_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 499 · function

```
void FLayerCollectionViewModel::SelectActors_Executed()
```

AST · строки 499–519

```
501 Если ( SelectedLayers.Num() == 0 )
503   Завершает вызов без значения
506 Объявляет — const FScopedTransaction Transaction( LOCTEXT("SelectActors", "Select Actors in Layer") );
508 Объявляет — const bool bNotifySelectNone = false;
509 Объявляет — const bool bDeselectBSPSurfs = true;
510 Вызывает Editor->SelectNone( bNotifySelectNone, bDeselectBSPSurfs )
512 Объявляет — TArray< FName > SelectedLayerNames;
513 Вызывает AppendSelectLayerNames( SelectedLayerNames )
515 Объявляет — const bool bSelectActors = true;
516 Объявляет — const bool bNotifySelectActors = true;
517 Объявляет — const bool bSelectEvenIfHidden = true;
518 Вызывает WorldLayers->SelectActorsInLayers( SelectedLayerNames, bSelectActors, bNotifySelectActors, bSelectEvenIfHidden )
```

<a id="sym-1051680"></a>

## FLayerCollectionViewModel::SelectActors_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 521 · function

```
bool FLayerCollectionViewModel::SelectActors_CanExecute() const
```

AST · строки 521–524

```
523 Возвращает SelectedLayers.Num() > 0
```

<a id="sym-1051681"></a>

## FLayerCollectionViewModel::AppendActorsToSelection_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 528 · function

```
void FLayerCollectionViewModel::AppendActorsToSelection_Executed()
```

AST · строки 528–544

```
530 Если ( SelectedLayers.Num() == 0 )
532   Завершает вызов без значения
535 Объявляет — TArray< FName > SelectedLayerNames;
536 Вызывает AppendSelectLayerNames( SelectedLayerNames )
538 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AppendActorsToSelection", "Append Actors in Layer to Selection") );
540 Объявляет — const bool bSelect = true;
541 Объявляет — const bool bNotifySelectActors = true;
542 Объявляет — const bool bSelectEvenIfHidden = true;
543 Вызывает WorldLayers->SelectActorsInLayers( SelectedLayerNames, bSelect, bNotifySelectActors, bSelectEvenIfHidden )
```

<a id="sym-1051682"></a>

## FLayerCollectionViewModel::AppendActorsToSelection_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 546 · function

```
bool FLayerCollectionViewModel::AppendActorsToSelection_CanExecute() const
```

AST · строки 546–549

```
548 Возвращает SelectedLayers.Num() > 0
```

<a id="sym-1051683"></a>

## FLayerCollectionViewModel::DeselectActors_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 553 · function

```
void FLayerCollectionViewModel::DeselectActors_Executed()
```

AST · строки 553–568

```
555 Если ( SelectedLayers.Num() == 0 )
557   Завершает вызов без значения
560 Объявляет — TArray< FName > SelectedLayerNames;
561 Вызывает AppendSelectLayerNames( SelectedLayerNames )
563 Объявляет — const FScopedTransaction Transaction( LOCTEXT("DeselectActors", "Deselect Actors in Layer") );
565 Объявляет — const bool bSelect = false;
566 Объявляет — const bool bNotifySelectActors = true;
567 Вызывает WorldLayers->SelectActorsInLayers( SelectedLayerNames, bSelect, bNotifySelectActors )
```

<a id="sym-1051684"></a>

## FLayerCollectionViewModel::DeselectActors_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 570 · function

```
bool FLayerCollectionViewModel::DeselectActors_CanExecute() const
```

AST · строки 570–573

```
572 Возвращает SelectedLayers.Num() > 0
```

<a id="sym-1051685"></a>

## FLayerCollectionViewModel::ToggleLayerVisibility

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 577 · function

```
void FLayerCollectionViewModel::ToggleLayerVisibility(const TSharedPtr<FLayerViewModel> & InLayer)
```

AST · строки 577–603

```
579 Если ( SelectedLayers.Find( InLayer ) == INDEX_NONE )
582   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "ToggleVisibility", "Toggle Layer Visibility" ) );
583   Вызывает WorldLayers->ToggleLayerVisibility( InLayer->GetFName() )
585 Иначе
588   Объявляет — bool bVisible = InLayer->IsVisible();
590   Объявляет — TArray< FName > SelectedLayerNames;
591   Цикл — for( auto LayersIt = SelectedLayers.CreateConstIterator(); LayersIt; ++LayersIt )
593     Объявляет — const TSharedPtr< FLayerViewModel >& Layer = *LayersIt;
594     Если ( Layer->IsVisible() == bVisible )
596       Вызывает SelectedLayerNames.Add( Layer->GetFName() )
600   Объявляет — const FScopedTransaction Transaction( LOCTEXT("ToggleSelectedLayersVisibility", "Toggle Layer Visibility") );
601   Вызывает WorldLayers->ToggleLayersVisibility( SelectedLayerNames )
```

<a id="sym-1051686"></a>

## FLayerCollectionViewModel::ToggleSelectedLayersVisibility_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 607 · function

```
void FLayerCollectionViewModel::ToggleSelectedLayersVisibility_Executed()
```

AST · строки 607–620

```
609 Если ( SelectedLayers.Num() == 0 )
611   Завершает вызов без значения
614 Объявляет — TArray< FName > SelectedLayerNames;
615 Вызывает AppendSelectLayerNames( SelectedLayerNames )
617 Объявляет — const FScopedTransaction Transaction( LOCTEXT("ToggleSelectedLayersVisibility", "Toggle Layer Visibility") );
619 Вызывает WorldLayers->ToggleLayersVisibility( SelectedLayerNames )
```

<a id="sym-1051687"></a>

## FLayerCollectionViewModel::ToggleSelectedLayersVisibility_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 622 · function

```
bool FLayerCollectionViewModel::ToggleSelectedLayersVisibility_CanExecute() const
```

AST · строки 622–625

```
624 Возвращает SelectedLayers.Num() > 0
```

<a id="sym-1051688"></a>

## FLayerCollectionViewModel::MakeAllLayersVisible_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 629 · function

```
void FLayerCollectionViewModel::MakeAllLayersVisible_Executed()
```

AST · строки 629–633

```
631 Объявляет — const FScopedTransaction Transaction( LOCTEXT("MakeAllLayersVisible", "Make All Layers Visible") );
632 Вызывает WorldLayers->MakeAllLayersVisible()
```

<a id="sym-1051689"></a>

## FLayerCollectionViewModel::MakeAllLayersVisible_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 635 · function

```
bool FLayerCollectionViewModel::MakeAllLayersVisible_CanExecute() const
```

AST · строки 635–638

```
637 Возвращает AllLayerViewModels.Num() > 0
```

<a id="sym-1051690"></a>

## FLayerCollectionViewModel::RequestRenameLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 642 · function

```
void FLayerCollectionViewModel::RequestRenameLayer_Executed()
```

AST · строки 642–648

```
644 Если (SelectedLayers.Num() == 1)
646   Вызывает OnRenameRequested().Broadcast()
```

<a id="sym-1051691"></a>

## FLayerCollectionViewModel::RequestRenameLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.cpp, строка 650 · function

```
bool FLayerCollectionViewModel::RequestRenameLayer_CanExecute() const
```

AST · строки 650–653

```
652 Возвращает SelectedLayers.Num() == 1
```

<a id="sym-1051692"></a>

## FLayerCollectionViewModel::~FLayerCollectionViewModel

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 28 · prototype

```
FLayerCollectionViewModel::~FLayerCollectionViewModel()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051643)

Комментарий исходника

```
FLayerCollectionViewModel destructor
```

<a id="sym-1051693"></a>

## FLayerCollectionViewModel::Create

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 36 · function

```
TSharedRef<FLayerCollectionViewModel> FLayerCollectionViewModel::Create(const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 36–42

```
38 Объявляет — TSharedRef< FLayerCollectionViewModel > LayersView( new FLayerCollectionViewModel( InEditor ) );
39 Вызывает LayersView->Initialize()
41 Возвращает LayersView
```

<a id="sym-1051694"></a>

## FLayerCollectionViewModel::AddFilter

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 52 · prototype

```
void FLayerCollectionViewModel::AddFilter(const TSharedRef<LayerFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051646)

Комментарий исходника

```
Adds a filter which restricts the layers shown in the LayersView

@param	InFilter	The Filter to add
```

<a id="sym-1051695"></a>

## FLayerCollectionViewModel::RemoveFilter

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 59 · prototype

```
void FLayerCollectionViewModel::RemoveFilter(const TSharedRef<LayerFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051647)

Комментарий исходника

```
Removes a filter which restricted the layers shown in the LayersView

@param	InFilter	The Filter to remove
```

<a id="sym-1051696"></a>

## FLayerCollectionViewModel::GetLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 62 · prototype

```
TArray<TSharedPtr<FLayerViewModel>> & FLayerCollectionViewModel::GetLayers()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051648)

Комментарий исходника

```
@return	The list of ULayer objects to be displayed in the LayersView
```

<a id="sym-1051697"></a>

## FLayerCollectionViewModel::GetSelectedLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 65 · prototype

```
const TArray<TSharedPtr<FLayerViewModel>> & FLayerCollectionViewModel::GetSelectedLayers() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051649)

Комментарий исходника

```
@return	The selected ULayer objects in the LayersView
```

<a id="sym-1051698"></a>

## FLayerCollectionViewModel::GetSelectedLayerNames

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 72 · prototype

```
void FLayerCollectionViewModel::GetSelectedLayerNames(OUT TArray<FName> & OutSelectedLayerNames) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051650)

Комментарий исходника

```
Appends the names of the currently selected layers to the provided array

@param	OutSelectedLayerNames	The array to append the layer names to
```

<a id="sym-1051699"></a>

## FLayerCollectionViewModel::SetSelectedLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 79 · prototype

```
void FLayerCollectionViewModel::SetSelectedLayers(const TArray<TSharedPtr<FLayerViewModel>> & InSelectedLayers)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051651)

Комментарий исходника

```
Sets the specified array of ULayer objects as the currently selected layers

@param	InSelectedLayers	The layers to select
```

<a id="sym-1051700"></a>

## FLayerCollectionViewModel::SetSelectedLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 82 · prototype

```
void FLayerCollectionViewModel::SetSelectedLayers(const TArray<FName> & LayerNames)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051652)

Комментарий исходника

```
Set the current selection to the specified Layer names
```

<a id="sym-1051701"></a>

## FLayerCollectionViewModel::SetSelectedLayer

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 85 · prototype

```
void FLayerCollectionViewModel::SetSelectedLayer(const FName & LayerName)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051653)

Комментарий исходника

```
Set the current selection to the specified Layer
```

<a id="sym-1051702"></a>

## FLayerCollectionViewModel::GetCommandList

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 88 · prototype

```
const TSharedRef<FUICommandList> FLayerCollectionViewModel::GetCommandList() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051654)

Комментарий исходника

```
@return	The UICommandList supported by the LayersView
```

<a id="sym-1051703"></a>

## FLayerCollectionViewModel::AddActorsToNewLayer

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 95 · prototype

```
void FLayerCollectionViewModel::AddActorsToNewLayer(TArray<TWeakObjectPtr<AActor>> Actors)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051667)

Комментарий исходника

```
Adds the specified actors to a new layer

@param	Actors	The actors to add to the new layer
```

<a id="sym-1051704"></a>

## FLayerCollectionViewModel::ToggleLayerVisibility

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 98 · prototype

```
void FLayerCollectionViewModel::ToggleLayerVisibility(const TSharedPtr<FLayerViewModel> & InLayer)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051685)

Комментарий исходника

```
Toggles the visibility of the given layer and those of the other layers selected with it
```

<a id="sym-1051705"></a>

## FLayerCollectionViewModel::DECLARE_DERIVED_EVENT

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 105 · prototype

```
FLayerCollectionViewModel::DECLARE_DERIVED_EVENT(FLayerCollectionViewModel,ULayersSubsystem::FOnLayersChanged,FOnLayersChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Broadcasts whenever the number of layers changes
```

<a id="sym-1051706"></a>

## FLayerCollectionViewModel::OnLayersChanged

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 106 · function

```
FOnLayersChanged & FLayerCollectionViewModel::OnLayersChanged()
```

Границы Ctags · строки 106–106

```
106 Возвращает LayersChanged
```

<a id="sym-1051707"></a>

## FLayerCollectionViewModel::DECLARE_EVENT

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 109 · prototype

```
FLayerCollectionViewModel::DECLARE_EVENT(FLayerCollectionViewModel,FOnSelectionChanged)
```

Явное объявление · строки 109–109

```
Объявляет событие. Аргументы объявления — (FLayerCollectionViewModel,FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1051708"></a>

## FLayerCollectionViewModel::OnSelectionChanged

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 110 · function

```
FOnSelectionChanged & FLayerCollectionViewModel::OnSelectionChanged()
```

Границы Ctags · строки 110–110

```
110 Возвращает SelectionChanged
```

<a id="sym-1051709"></a>

## FLayerCollectionViewModel::DECLARE_EVENT

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 113 · prototype

```
FLayerCollectionViewModel::DECLARE_EVENT(FLayerCollectionViewModel,FOnRenameRequested)
```

Явное объявление · строки 113–113

```
Объявляет событие. Аргументы объявления — (FLayerCollectionViewModel,FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1051710"></a>

## FLayerCollectionViewModel::OnRenameRequested

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 114 · function

```
FOnRenameRequested & FLayerCollectionViewModel::OnRenameRequested()
```

Границы Ctags · строки 114–114

```
114 Возвращает RenameRequested
```

<a id="sym-1051711"></a>

## FLayerCollectionViewModel::FLayerCollectionViewModel

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 123 · prototype

```
FLayerCollectionViewModel::FLayerCollectionViewModel(const TWeakObjectPtr<UEditorEngine> & InEditor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051642)

Комментарий исходника

```
FLayerCollectionViewModel Constructor

@param	InWorldLayers	The layer management logic object
@param	InEditor		The UEditorEngine to use
```

<a id="sym-1051712"></a>

## FLayerCollectionViewModel::Initialize

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 126 · prototype

```
void FLayerCollectionViewModel::Initialize()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051644)

Комментарий исходника

```
Initializes the LayersView for use
```

<a id="sym-1051713"></a>

## FLayerCollectionViewModel::Refresh

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 129 · prototype

```
void FLayerCollectionViewModel::Refresh()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051656)

Комментарий исходника

```
Refreshes any cached information
```

<a id="sym-1051714"></a>

## FLayerCollectionViewModel::OnFilterChanged

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 132 · prototype

```
void FLayerCollectionViewModel::OnFilterChanged()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051655)

Комментарий исходника

```
Handles updating the viewmodel when one of its filters changes
```

<a id="sym-1051715"></a>

## FLayerCollectionViewModel::OnLayersChanged

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 135 · prototype

```
void FLayerCollectionViewModel::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051657)

Комментарий исходника

```
Refreshes the Layers list
```

<a id="sym-1051716"></a>

## FLayerCollectionViewModel::OnResetLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 138 · prototype

```
void FLayerCollectionViewModel::OnResetLayers()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051658)

Комментарий исходника

```
Refreshes the Layers list
```

<a id="sym-1051717"></a>

## FLayerCollectionViewModel::OnLayerAdded

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 141 · prototype

```
void FLayerCollectionViewModel::OnLayerAdded(const TWeakObjectPtr<ULayer> & AddedLayer)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051659)

Комментарий исходника

```
Handles updating the internal viewmodels when new layers are created
```

<a id="sym-1051718"></a>

## FLayerCollectionViewModel::OnLayerDelete

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 144 · prototype

```
void FLayerCollectionViewModel::OnLayerDelete()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051660)

Комментарий исходника

```
Handles updating the internal viewmodels when layers are deleted
```

<a id="sym-1051719"></a>

## FLayerCollectionViewModel::DestructivelyPurgeInvalidViewModels

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 147 · prototype

```
void FLayerCollectionViewModel::DestructivelyPurgeInvalidViewModels(TArray<TWeakObjectPtr<ULayer>> & ActualLayers)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051661)

Комментарий исходника

```
Discards any viewmodels which are invalid
```

<a id="sym-1051720"></a>

## FLayerCollectionViewModel::CreateViewModels

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 150 · prototype

```
void FLayerCollectionViewModel::CreateViewModels(const TArray<TWeakObjectPtr<ULayer>> & ActualLayers)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051662)

Комментарий исходника

```
Creates ViewModels for all the layers in the specified list
```

<a id="sym-1051721"></a>

## FLayerCollectionViewModel::RefreshFilteredLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 153 · prototype

```
void FLayerCollectionViewModel::RefreshFilteredLayers()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051663)

Комментарий исходника

```
Rebuilds the list of filtered layers
```

<a id="sym-1051722"></a>

## FLayerCollectionViewModel::SortFilteredLayers

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 156 · prototype

```
void FLayerCollectionViewModel::SortFilteredLayers()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051664)

Комментарий исходника

```
Sorts the filtered layers list
```

<a id="sym-1051723"></a>

## FLayerCollectionViewModel::BindCommands

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 159 · prototype

```
void FLayerCollectionViewModel::BindCommands()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051645)

Комментарий исходника

```
Binds all layer browser commands to delegates
```

<a id="sym-1051724"></a>

## FLayerCollectionViewModel::AppendSelectLayerNames

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 162 · prototype

```
void FLayerCollectionViewModel::AppendSelectLayerNames(TArray<FName> & OutLayerNames) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051666)

Комментарий исходника

```
Appends the selected layer names to the specified array
```

<a id="sym-1051725"></a>

## FLayerCollectionViewModel::GenerateUniqueLayerName

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 165 · prototype

```
FName FLayerCollectionViewModel::GenerateUniqueLayerName() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051668)

Комментарий исходника

```
@return	A guaranteed unique name for a layer
```

<a id="sym-1051726"></a>

## FLayerCollectionViewModel::DeleteLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 171 · prototype

```
void FLayerCollectionViewModel::DeleteLayer_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051669)

Комментарий исходника

```
Deletes the currently selected layers
```

<a id="sym-1051727"></a>

## FLayerCollectionViewModel::DeleteLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 174 · prototype

```
bool FLayerCollectionViewModel::DeleteLayer_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051670)

Комментарий исходника

```
@return	whether the currently selected layers can be deleted
```

<a id="sym-1051728"></a>

## FLayerCollectionViewModel::CreateEmptyLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 177 · prototype

```
void FLayerCollectionViewModel::CreateEmptyLayer_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051671)

Комментарий исходника

```
@return	creates a new empty layer
```

<a id="sym-1051729"></a>

## FLayerCollectionViewModel::CreateEmptyLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 180 · prototype

```
bool FLayerCollectionViewModel::CreateEmptyLayer_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051672)

Комментарий исходника

```
@return	whether a new layer empty layer can be created
```

<a id="sym-1051730"></a>

## FLayerCollectionViewModel::AddSelectedActorsToNewLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 183 · prototype

```
void FLayerCollectionViewModel::AddSelectedActorsToNewLayer_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051673)

Комментарий исходника

```
Adds the currently selected actors to the a new layer
```

<a id="sym-1051731"></a>

## FLayerCollectionViewModel::AddSelectedActorsToNewLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 186 · prototype

```
bool FLayerCollectionViewModel::AddSelectedActorsToNewLayer_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051674)

Комментарий исходника

```
@return	whether the currently selected layers can be added to a new layer
```

<a id="sym-1051732"></a>

## FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 189 · prototype

```
void FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051675)

Комментарий исходника

```
Adds the currently selected actors to the selected layers
```

<a id="sym-1051733"></a>

## FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 192 · prototype

```
bool FLayerCollectionViewModel::AddSelectedActorsToSelectedLayer_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051676)

Комментарий исходника

```
@return	whether the currently selected actors can be added to the selected layers
```

<a id="sym-1051734"></a>

## FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 195 · prototype

```
void FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051677)

Комментарий исходника

```
Removes the selected actors from the selected layers
```

<a id="sym-1051735"></a>

## FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 198 · prototype

```
bool FLayerCollectionViewModel::RemoveSelectedActorsFromSelectedLayer_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051678)

Комментарий исходника

```
@return	whether the selected actors can be remove from the selected layers
```

<a id="sym-1051736"></a>

## FLayerCollectionViewModel::SelectActors_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 201 · prototype

```
void FLayerCollectionViewModel::SelectActors_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051679)

Комментарий исходника

```
Selects the actors in the selected layers
```

<a id="sym-1051737"></a>

## FLayerCollectionViewModel::SelectActors_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 204 · prototype

```
bool FLayerCollectionViewModel::SelectActors_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051680)

Комментарий исходника

```
@return	whether the actors in the selected layers can be selected
```

<a id="sym-1051738"></a>

## FLayerCollectionViewModel::AppendActorsToSelection_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 207 · prototype

```
void FLayerCollectionViewModel::AppendActorsToSelection_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051681)

Комментарий исходника

```
Appends the actors of the selected layers to the editors current actor selection
```

<a id="sym-1051739"></a>

## FLayerCollectionViewModel::AppendActorsToSelection_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 210 · prototype

```
bool FLayerCollectionViewModel::AppendActorsToSelection_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051682)

Комментарий исходника

```
@return	whether the actors of the selected layers can be added to the editors current actor selection
```

<a id="sym-1051740"></a>

## FLayerCollectionViewModel::DeselectActors_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 213 · prototype

```
void FLayerCollectionViewModel::DeselectActors_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051683)

Комментарий исходника

```
Deselects the actors belonging to the selected layers
```

<a id="sym-1051741"></a>

## FLayerCollectionViewModel::DeselectActors_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 216 · prototype

```
bool FLayerCollectionViewModel::DeselectActors_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051684)

Комментарий исходника

```
@return	whether the actors belonging to the selected layers can be deselected
```

<a id="sym-1051742"></a>

## FLayerCollectionViewModel::ToggleSelectedLayersVisibility_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 219 · prototype

```
void FLayerCollectionViewModel::ToggleSelectedLayersVisibility_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051686)

Комментарий исходника

```
Toggles the selected layers visibility
```

<a id="sym-1051743"></a>

## FLayerCollectionViewModel::ToggleSelectedLayersVisibility_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 222 · prototype

```
bool FLayerCollectionViewModel::ToggleSelectedLayersVisibility_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051687)

Комментарий исходника

```
@return	whether the selected layers visibility can be toggled
```

<a id="sym-1051744"></a>

## FLayerCollectionViewModel::MakeAllLayersVisible_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 225 · prototype

```
void FLayerCollectionViewModel::MakeAllLayersVisible_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051688)

Комментарий исходника

```
Makes all layers visible
```

<a id="sym-1051745"></a>

## FLayerCollectionViewModel::MakeAllLayersVisible_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 228 · prototype

```
bool FLayerCollectionViewModel::MakeAllLayersVisible_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051689)

Комментарий исходника

```
@return	whether all layers can be made visible
```

<a id="sym-1051746"></a>

## FLayerCollectionViewModel::RequestRenameLayer_Executed

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 231 · prototype

```
void FLayerCollectionViewModel::RequestRenameLayer_Executed()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051690)

Комментарий исходника

```
Requests renaming of selected layers
```

<a id="sym-1051747"></a>

## FLayerCollectionViewModel::RequestRenameLayer_CanExecute

Source/Editor/Layers/Private/LayerCollectionViewModel.h, строка 234 · prototype

```
bool FLayerCollectionViewModel::RequestRenameLayer_CanExecute() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051691)

Комментарий исходника

```
@return true if the layer can be renamed
```

<a id="sym-1051748"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLayerViewModel,Fatal,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1051749"></a>

## FLayerViewModel::FLayerViewModel

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 12 · function

```
FLayerViewModel::FLayerViewModel(const TWeakObjectPtr<ULayer> & InLayer,const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 12–26

```
13 Инициализирует — : Editor( InEditor ) , WorldLayers(Editor.IsValid() ? Editor->GetEditorSubsystem<ULayersSubsystem>() : nullptr) , Layer( InLayer )
18 Если (!Editor.IsValid())
20   Вызывает UE_LOGF(LogLayerViewModel, Fatal, "This function requires Editor.IsValid() == true.")
22 Иначе
22   Если (WorldLayers == nullptr)
24     Вызывает UE_LOGF(LogLayerViewModel, Fatal, "This function requires Editor->GetEditorSubsystem<ULayersSubsystem>() to be already loaded rather than being a nullptr.")
```

<a id="sym-1051750"></a>

## FLayerViewModel::Initialize

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 29 · function

```
void FLayerViewModel::Initialize()
```

AST · строки 29–39

```
31 Вызывает WorldLayers->OnLayersChanged().AddSP( this, &FLayerViewModel::OnLayersChanged )
33 Если ( Editor.IsValid() )
35   Вызывает Editor->RegisterForUndo(this)
38 Вызывает RefreshActorStats()
```

<a id="sym-1051751"></a>

## FLayerViewModel::~FLayerViewModel

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 42 · function

```
FLayerViewModel::~FLayerViewModel()
```

AST · строки 42–50

```
44 Вызывает WorldLayers->OnLayersChanged().RemoveAll( this )
46 Если ( Editor.IsValid() )
48   Вызывает Editor->UnregisterForUndo(this)
```

<a id="sym-1051752"></a>

## FLayerViewModel::GetFName

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 53 · function

```
FName FLayerViewModel::GetFName() const
```

AST · строки 53–61

```
55 Если ( !Layer.IsValid() )
57   Возвращает NAME_None
60 Возвращает Layer->GetLayerName()
```

<a id="sym-1051753"></a>

## FLayerViewModel::GetName

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 64 · function

```
FString FLayerViewModel::GetName() const
```

AST · строки 64–72

```
66 Объявляет — FString name;
67 Если ( Layer.IsValid() )
69   Записывает в name значение Layer->GetLayerName().ToString()
71 Возвращает name
```

<a id="sym-1051754"></a>

## FLayerViewModel::GetNameAsText

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 74 · function

```
FText FLayerViewModel::GetNameAsText() const
```

AST · строки 74–82

```
76 Если ( !Layer.IsValid() )
78   Возвращает FText::GetEmpty()
81 Возвращает FText::FromName(Layer->GetLayerName())
```

<a id="sym-1051755"></a>

## FLayerViewModel::IsVisible

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 85 · function

```
bool FLayerViewModel::IsVisible() const
```

AST · строки 85–93

```
87 Если ( !Layer.IsValid() )
89   Возвращает false
92 Возвращает Layer->IsVisible()
```

<a id="sym-1051756"></a>

## FLayerViewModel::ToggleVisibility

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 96 · function

```
void FLayerViewModel::ToggleVisibility()
```

AST · строки 96–104

```
98 Если ( !Layer.IsValid() )
100   Завершает вызов без значения
103 Вызывает VisibilityToggledEvent.Broadcast( AsShared() )
```

<a id="sym-1051757"></a>

## FLayerViewModel::CanRenameTo

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 107 · function

```
bool FLayerViewModel::CanRenameTo(const FName & NewLayerName,FString & OutMessage) const
```

AST · строки 107–123

```
109 Если (NewLayerName.IsNone())
111   Записывает в OutMessage значение LOCTEXT("EmptyLayerName", "Layer must be given a name").ToString()
112   Возвращает false
115 Объявляет — ULayer* FoundLayer;
116 Если ( WorldLayers->TryGetLayer( NewLayerName, FoundLayer ) && FoundLayer != Layer.Get() )
118   Записывает в OutMessage значение LOCTEXT("RenameFailed_AlreadyExists", "This layer already exists").ToString()
119   Возвращает false
122 Возвращает true
```

<a id="sym-1051758"></a>

## FLayerViewModel::RenameTo

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 126 · function

```
void FLayerViewModel::RenameTo(const FName & NewLayerName)
```

AST · строки 126–148

```
128 Если ( !Layer.IsValid() )
130   Завершает вызов без значения
133 Если ( Layer->GetLayerName() == NewLayerName)
135   Завершает вызов без значения
138 Объявляет — int32 LayerIndex = 0;
139 Объявляет — FName UniqueNewLayerName = NewLayerName;
140 Цикл с условием — while( WorldLayers->IsLayer( UniqueNewLayerName ) )
142   Записывает в UniqueNewLayerName значение FName( *FString::Printf( TEXT( "%s_%d" ), *NewLayerName.ToString(), ++LayerIndex ) )
145 Объявляет — const FScopedTransaction Transaction( LOCTEXT("RenameTo", "Rename Layer") );
147 Вызывает WorldLayers->RenameLayer( Layer->GetLayerName(), UniqueNewLayerName )
```

<a id="sym-1051759"></a>

## FLayerViewModel::CanAssignActors

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 151 · function

```
bool FLayerViewModel::CanAssignActors(const TArray<TWeakObjectPtr<AActor>> Actors,FText & OutMessage) const
```

AST · строки 151–206

```
153 Если ( !Layer.IsValid() )
155   Записывает в OutMessage значение LOCTEXT("InvalidLayer", "Invalid Layer")
156   Возвращает false
159 Объявляет — FFormatNamedArguments LayerArgs;
160 Вызывает LayerArgs.Add(TEXT("LayerName"), FText::FromName(Layer->GetLayerName()))
162 Объявляет — bool bHasValidActorToAssign = false;
163 Объявляет — int32 bAlreadyAssignedActors = 0;
164 Цикл — for( auto ActorIt = Actors.CreateConstIterator(); ActorIt; ++ActorIt )
166   Объявляет — TWeakObjectPtr< AActor > Actor = *ActorIt;
167   Если ( !Actor.IsValid() )
169     Записывает в OutMessage значение FText::Format(LOCTEXT("InvalidActors", "Cannot add invalid Actors to {LayerName}"), LayerArgs)
170     Возвращает false
173   Объявляет — FFormatNamedArguments ActorArgs;
174   Вызывает ActorArgs.Add(TEXT("ActorName"), FText::FromName(Actor->GetFName()))
176   Если ( !WorldLayers->IsActorValidForLayer( Actor.Get() ) )
178     Записывает в OutMessage значение FText::Format(LOCTEXT("InvalidLayers", "Actor '{ActorName}' cannot be associated with Layers"), ActorArgs)
179     Возвращает false
182   Если ( Actor->Layers.Contains( Layer->GetLayerName() ) )
184     Операция — bAlreadyAssignedActors++
186   Иначе
188     Записывает в bHasValidActorToAssign значение true
192 Если ( bAlreadyAssignedActors == Actors.Num() )
194   Записывает в OutMessage значение FText::Format(LOCTEXT("AlreadyAssignedActors", "All Actors already assigned to {LayerName}"), LayerArgs)
195   Возвращает false
198 Если ( bHasValidActorToAssign )
200   Записывает в OutMessage значение FText::Format(LOCTEXT("AssignActors", "Assign Actors to {LayerName}"), LayerArgs)
201   Возвращает true
204 Записывает в OutMessage значение FText::GetEmpty()
205 Возвращает false
```

<a id="sym-1051760"></a>

## FLayerViewModel::CanAssignActor

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 209 · function

```
bool FLayerViewModel::CanAssignActor(const TWeakObjectPtr<AActor> Actor,FText & OutMessage) const
```

AST · строки 209–242

```
211 Если ( !Layer.IsValid() )
213   Записывает в OutMessage значение LOCTEXT("InvalidLayer", "Invalid Layer")
214   Возвращает false
217 Объявляет — FFormatNamedArguments Args;
218 Вызывает Args.Add(TEXT("LayerName"), FText::FromName(Layer->GetLayerName()))
220 Если ( !Actor.IsValid() )
222   Записывает в OutMessage значение FText::Format(LOCTEXT("InvalidActor", "Cannot add invalid Actors to {LayerName}"), Args)
223   Возвращает false
226 Вызывает Args.Add(TEXT("ActorName"), FText::FromName(Actor->GetFName()))
228 Если ( !WorldLayers->IsActorValidForLayer( Actor.Get()) )
230   Записывает в OutMessage значение FText::Format(LOCTEXT("InvalidLayers", "Actor '{ActorName}' cannot be associated with Layers"), Args)
231   Возвращает false
234 Если ( Actor->Layers.Contains( Layer->GetLayerName() ) )
236   Записывает в OutMessage значение FText::Format(LOCTEXT("AlreadyAssignedActor", "Already assigned to {LayerName}"), Args)
237   Возвращает false
240 Записывает в OutMessage значение FText::Format(LOCTEXT("AssignActor", "Assign to {LayerName}"), Args)
241 Возвращает true
```

<a id="sym-1051761"></a>

## FLayerViewModel::AppendActors

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 245 · function

```
void FLayerViewModel::AppendActors(TArray<TWeakObjectPtr<AActor>> & InActors) const
```

AST · строки 245–253

```
247 Если ( !Layer.IsValid() )
249   Завершает вызов без значения
252 Вызывает WorldLayers->AppendActorsFromLayer( Layer->GetLayerName(), InActors )
```

<a id="sym-1051762"></a>

## FLayerViewModel::AppendActorsOfSpecificType

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 256 · function

```
void FLayerViewModel::AppendActorsOfSpecificType(TArray<TWeakObjectPtr<AActor>> & InActors,const TWeakObjectPtr<UClass> & Class)
```

AST · строки 256–273

```
258 Если ( !Layer.IsValid() )
260   Завершает вызов без значения
263 Операция — struct Local { static bool ActorIsOfClass( const TWeakObjectPtr< AActor >& Actor, const TWeakObjectPtr< UClass > InClass ) { return Actor->GetClass() == InClass.Get(); } }
271 Объявляет — TSharedRef< TDelegateFilter< const TWeakObjectPtr< AActor >& > > Filter = MakeShareable( new TDelegateFilter< const TWeakObjectPtr< AActor >& >( TDelegateFilter< const TWeakObjectPtr< AActor >& >::FPredicate::CreateStatic( &Local::ActorIsOfClass, Class ) ) );
272 Вызывает WorldLayers->AppendActorsFromLayer( Layer->GetLayerName(), InActors, Filter )
```

<a id="sym-1051763"></a>

## FLayerViewModel::AppendActorsOfSpecificType::Local::ActorIsOfClass

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 265 · function

```
bool FLayerViewModel::AppendActorsOfSpecificType::Local::ActorIsOfClass(const TWeakObjectPtr<AActor> & Actor,const TWeakObjectPtr<UClass> InClass)
```

AST · строки 265–268

```
267 Возвращает Actor->GetClass() == InClass.Get()
```

<a id="sym-1051764"></a>

## FLayerViewModel::AddActor

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 276 · function

```
void FLayerViewModel::AddActor(const TWeakObjectPtr<AActor> & Actor)
```

AST · строки 276–285

```
278 Если ( !Layer.IsValid() )
280   Завершает вызов без значения
283 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddActor", "Add Actor to Layer") );
284 Вызывает WorldLayers->AddActorToLayer( Actor.Get(), Layer->GetLayerName() )
```

<a id="sym-1051765"></a>

## FLayerViewModel::AddActors

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 288 · function

```
void FLayerViewModel::AddActors(const TArray<TWeakObjectPtr<AActor>> & Actors)
```

AST · строки 288–297

```
290 Если ( !Layer.IsValid() )
292   Завершает вызов без значения
295 Объявляет — const FScopedTransaction Transaction( LOCTEXT("AddActors", "Add Actors to Layer") );
296 Вызывает WorldLayers->AddActorsToLayer( Actors, Layer->GetLayerName() )
```

<a id="sym-1051766"></a>

## FLayerViewModel::RemoveActors

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 300 · function

```
void FLayerViewModel::RemoveActors(const TArray<TWeakObjectPtr<AActor>> & Actors)
```

AST · строки 300–309

```
302 Если ( !Layer.IsValid() )
304   Завершает вызов без значения
307 Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveActors", "Remove Actors from Layer") );
308 Вызывает WorldLayers->RemoveActorsFromLayer( Actors, Layer->GetLayerName() )
```

<a id="sym-1051767"></a>

## FLayerViewModel::RemoveActor

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 312 · function

```
void FLayerViewModel::RemoveActor(const TWeakObjectPtr<AActor> & Actor)
```

AST · строки 312–321

```
314 Если ( !Layer.IsValid() )
316   Завершает вызов без значения
319 Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveActor", "Remove Actor from Layer") );
320 Вызывает WorldLayers->RemoveActorFromLayer( Actor.Get(), Layer->GetLayerName() )
```

<a id="sym-1051768"></a>

## FLayerViewModel::SelectActors

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 324 · function

```
void FLayerViewModel::SelectActors(bool bSelect,bool bNotify,bool bSelectEvenIfHidden,const TSharedPtr<IFilter<const TWeakObjectPtr<AActor> &>> & Filter)
```

AST · строки 324–338

```
326 Если ( !Layer.IsValid() )
328   Завершает вызов без значения
331 Объявляет — const FScopedTransaction Transaction( LOCTEXT("SelectActors", "Select Actors in Layer") );
333 Объявляет — const bool bNotifySelectNone = false;
334 Объявляет — const bool bDeselectBSPSurfs = true;
335 Вызывает Editor->SelectNone( bNotifySelectNone, bDeselectBSPSurfs )
337 Вызывает WorldLayers->SelectActorsInLayer( Layer->GetLayerName(), bSelect, bNotify, bSelectEvenIfHidden, Filter )
```

<a id="sym-1051769"></a>

## FLayerViewModel::GetActorStatTotal

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 341 · function

```
FText FLayerViewModel::GetActorStatTotal(int32 StatsIndex) const
```

AST · строки 341–354

```
343 Если ( !Layer.IsValid() )
345   Возвращает FText::AsNumber(0)
348 Если ( ActorStats.Num() <= StatsIndex )
350   Возвращает LOCTEXT("InvalidActorStatTotal", "Invalid")
353 Возвращает FText::AsNumber(ActorStats[ StatsIndex ].Total)
```

<a id="sym-1051770"></a>

## FLayerViewModel::SelectActorsOfSpecificType

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 357 · function

```
void FLayerViewModel::SelectActorsOfSpecificType(const TWeakObjectPtr<UClass> & Class)
```

AST · строки 357–377

```
359 Если ( !Layer.IsValid() )
361   Завершает вызов без значения
364 Операция — struct Local { static bool ActorIsOfClass( const TWeakObjectPtr< AActor >& Actor, const TWeakObjectPtr< UClass > InClass ) { return Actor->GetClass() == InClass.Get(); } }
372 Объявляет — const bool bSelect = true;
373 Объявляет — const bool bNotify = true;
374 Объявляет — const bool bSelectEvenIfHidden = true;
375 Объявляет — TSharedRef< TDelegateFilter< const TWeakObjectPtr< AActor >& > > Filter = MakeShareable( new TDelegateFilter< const TWeakObjectPtr< AActor >& >( TDelegateFilter< const TWeakObjectPtr< AActor >& >::FPredicate::CreateStatic( &Local::ActorIsOfClass, Class ) ) );
376 Вызывает SelectActors( bSelect, bNotify, bSelectEvenIfHidden, Filter )
```

<a id="sym-1051771"></a>

## FLayerViewModel::SelectActorsOfSpecificType::Local::ActorIsOfClass

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 366 · function

```
bool FLayerViewModel::SelectActorsOfSpecificType::Local::ActorIsOfClass(const TWeakObjectPtr<AActor> & Actor,const TWeakObjectPtr<UClass> InClass)
```

AST · строки 366–369

```
368 Возвращает Actor->GetClass() == InClass.Get()
```

<a id="sym-1051772"></a>

## FLayerViewModel::GetActorStats

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 380 · function

```
const TArray<FLayerActorStats> & FLayerViewModel::GetActorStats() const
```

Границы Ctags · строки 380–383

```
382 Возвращает ActorStats
```

<a id="sym-1051773"></a>

## FLayerViewModel::SetDataSource

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 386 · function

```
void FLayerViewModel::SetDataSource(const TWeakObjectPtr<ULayer> & InLayer)
```

AST · строки 386–395

```
388 Если ( Layer == InLayer )
390   Завершает вызов без значения
393 Записывает в Layer значение InLayer
394 Вызывает Refresh()
```

<a id="sym-1051774"></a>

## FLayerViewModel::GetDataSource

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 398 · function

```
const TWeakObjectPtr<ULayer> FLayerViewModel::GetDataSource()
```

AST · строки 398–401

```
400 Возвращает Layer
```

<a id="sym-1051775"></a>

## FLayerViewModel::OnLayersChanged

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 404 · function

```
void FLayerViewModel::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

AST · строки 404–422

```
406 Если ( Action != ELayersAction::Modify && Action != ELayersAction::Reset )
408   Завершает вызов без значения
411 Если ( ChangedLayer.IsValid() && ChangedLayer != Layer )
413   Завершает вызов без значения
416 Если ( Action == ELayersAction::Reset || ChangedProperty == TEXT( "ActorStats" ) )
418   Вызывает RefreshActorStats()
421 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1051776"></a>

## FLayerViewModel::RefreshActorStats

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 425 · function

```
void FLayerViewModel::RefreshActorStats()
```

AST с фрагментами · строки 425–446

```
427 Вызывает ActorStats.Empty()
429 Если ( !Layer.IsValid() )
431   Завершает вызов без значения
434 Вызывает ActorStats.Append( Layer->GetActorStats() )
436 Операция — struct FCompareLayerActorStats { FORCEINLINE bool operator()( const FLayerActorStats& Lhs, const FLayerActorStats& Rhs ) const { int32 Result = Lhs.Type->GetFName().Compare( Rhs.Type->GetFName() ); return Result > 0; } }
445 Вызывает ActorStats.Sort( FCompareLayerActorStats() )
```

<a id="sym-1051777"></a>

## FLayerViewModel::RefreshActorStats::FCompareLayerActorStats::operator ()

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 438 · function

```
bool FLayerViewModel::RefreshActorStats::FCompareLayerActorStats::operator ()(const FLayerActorStats & Lhs,const FLayerActorStats & Rhs) const
```

AST · строки 438–442

```
440 Объявляет — int32 Result = Lhs.Type->GetFName().Compare( Rhs.Type->GetFName() );
441 Возвращает Result > 0
```

<a id="sym-1051778"></a>

## FLayerViewModel::Refresh

Source/Editor/Layers/Private/LayerViewModel.cpp, строка 449 · function

```
void FLayerViewModel::Refresh()
```

Передаёт управление OnLayersChanged с аргументами  ELayersAction::Reset, NULL, NAME_None . Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает OnLayersChanged( ELayersAction::Reset, NULL, NAME_None )
```

<a id="sym-1051779"></a>

## FLayerViewModel::~FLayerViewModel

Source/Editor/Layers/Private/LayerViewModel.h, строка 22 · prototype

```
FLayerViewModel::~FLayerViewModel()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051751)

Комментарий исходника

```
FLayerViewModel destructor
```

<a id="sym-1051780"></a>

## FLayerViewModel::Create

Source/Editor/Layers/Private/LayerViewModel.h, строка 31 · function

```
TSharedRef<FLayerViewModel> FLayerViewModel::Create(const TWeakObjectPtr<ULayer> & InLayer,const TWeakObjectPtr<UEditorEngine> & InEditor)
```

AST · строки 31–37

```
33 Объявляет — TSharedRef< FLayerViewModel > NewLayer( new FLayerViewModel( InLayer, InEditor ) );
34 Вызывает NewLayer->Initialize()
36 Возвращает NewLayer
```

<a id="sym-1051781"></a>

## FLayerViewModel::GetFName

Source/Editor/Layers/Private/LayerViewModel.h, строка 43 · prototype

```
FName FLayerViewModel::GetFName() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051752)

Комментарий исходника

```
@return	The Layer's display name as a FName
```

<a id="sym-1051782"></a>

## FLayerViewModel::GetName

Source/Editor/Layers/Private/LayerViewModel.h, строка 46 · prototype

```
FString FLayerViewModel::GetName() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051753)

Комментарий исходника

```
@return	The Layer's display name as a FString
```

<a id="sym-1051783"></a>

## FLayerViewModel::GetNameAsText

Source/Editor/Layers/Private/LayerViewModel.h, строка 49 · prototype

```
FText FLayerViewModel::GetNameAsText() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051754)

Комментарий исходника

```
@return	The Layer's display name as a FString
```

<a id="sym-1051784"></a>

## FLayerViewModel::IsVisible

Source/Editor/Layers/Private/LayerViewModel.h, строка 52 · prototype

```
bool FLayerViewModel::IsVisible() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051755)

Комментарий исходника

```
@return Whether the Layer is visible
```

<a id="sym-1051785"></a>

## FLayerViewModel::ToggleVisibility

Source/Editor/Layers/Private/LayerViewModel.h, строка 57 · prototype

```
void FLayerViewModel::ToggleVisibility()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051756)

Комментарий исходника

```
Toggles the specified layer's visibility
```

<a id="sym-1051786"></a>

## FLayerViewModel::CanRenameTo

Source/Editor/Layers/Private/LayerViewModel.h, строка 66 · prototype

```
bool FLayerViewModel::CanRenameTo(const FName & NewLayerName,FString & OutMessage) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051757)

Комментарий исходника

```
Returns whether the layer can be assigned the specified name

@param	NewLayerName		The Layers new name
@param	OutMessage [OUT]	A returned description explaining the boolean result
@return						true then the name can be assigned
```

<a id="sym-1051787"></a>

## FLayerViewModel::RenameTo

Source/Editor/Layers/Private/LayerViewModel.h, строка 73 · prototype

```
void FLayerViewModel::RenameTo(const FName & NewLayerName)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051758)

Комментарий исходника

```
Renames the Layer to the specified name

@param	NewLayerName	The Layers new name
```

<a id="sym-1051788"></a>

## FLayerViewModel::CanAssignActors

Source/Editor/Layers/Private/LayerViewModel.h, строка 83 · prototype

```
bool FLayerViewModel::CanAssignActors(const TArray<TWeakObjectPtr<AActor>> Actors,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051759)

Комментарий исходника

```
Returns whether the specified actors can be assigned to the Layer

@param	Actors				The Actors to check if assignment is valid
@param	OutMessage [OUT]	A returned description explaining the boolean result
@return						if true then at least one actor can be assigned; 
							If false, either Invalid actors were discovered or all actors are already assigned
```

<a id="sym-1051789"></a>

## FLayerViewModel::CanAssignActor

Source/Editor/Layers/Private/LayerViewModel.h, строка 93 · prototype

```
bool FLayerViewModel::CanAssignActor(const TWeakObjectPtr<AActor> Actor,FText & OutMessage) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051760)

Комментарий исходника

```
Returns whether the specified actor can be assigned to the Layer

@param	Actor				The Actor to check if assignment is valid
@param	OutMessage [OUT]	A returned description explaining the boolean result
@return						if true then at least one actor can be assigned; 
							If false, either the Actor is Invalid or already assigned
```

<a id="sym-1051790"></a>

## FLayerViewModel::AppendActors

Source/Editor/Layers/Private/LayerViewModel.h, строка 100 · prototype

```
void FLayerViewModel::AppendActors(TArray<TWeakObjectPtr<AActor>> & InActors) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051761)

Комментарий исходника

```
Appends all of the actors associated with this layer to the specified list

@param	InActors	the list to append to
```

<a id="sym-1051791"></a>

## FLayerViewModel::AppendActorsOfSpecificType

Source/Editor/Layers/Private/LayerViewModel.h, строка 107 · prototype

```
void FLayerViewModel::AppendActorsOfSpecificType(TArray<TWeakObjectPtr<AActor>> & InActors,const TWeakObjectPtr<UClass> & Class)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051762)

Комментарий исходника

```
Appends all of the actors associated with this layer to the specified list

@param	InActors	the list to append to
```

<a id="sym-1051792"></a>

## FLayerViewModel::AddActor

Source/Editor/Layers/Private/LayerViewModel.h, строка 114 · prototype

```
void FLayerViewModel::AddActor(const TWeakObjectPtr<AActor> & Actor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051764)

Комментарий исходника

```
Adds the specified actor to the layer

@param	Actor	the actor to add
```

<a id="sym-1051793"></a>

## FLayerViewModel::AddActors

Source/Editor/Layers/Private/LayerViewModel.h, строка 122 · prototype

```
void FLayerViewModel::AddActors(const TArray<TWeakObjectPtr<AActor>> & Actors)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051765)

Комментарий исходника

```
Adds the specified actors to the layer

@param	Actors		The actors to add
@param	LayerName	The layer to add the actors to
```

<a id="sym-1051794"></a>

## FLayerViewModel::RemoveActors

Source/Editor/Layers/Private/LayerViewModel.h, строка 130 · prototype

```
void FLayerViewModel::RemoveActors(const TArray<TWeakObjectPtr<AActor>> & Actors)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051766)

Комментарий исходника

```
Removes the specified actors from the layer

@param	Actors		The actors to add
@param	LayerName	The layer to add the actors to
```

<a id="sym-1051795"></a>

## FLayerViewModel::RemoveActor

Source/Editor/Layers/Private/LayerViewModel.h, строка 137 · prototype

```
void FLayerViewModel::RemoveActor(const TWeakObjectPtr<AActor> & Actor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051767)

Комментарий исходника

```
Removes the specified actor from the layer

@param	Actor	the actor to remove
```

<a id="sym-1051796"></a>

## FLayerViewModel::SelectActors

Source/Editor/Layers/Private/LayerViewModel.h, строка 147 · prototype

```
void FLayerViewModel::SelectActors(bool bSelect,bool bNotify,bool bSelectEvenIfHidden,const TSharedPtr<IFilter<const TWeakObjectPtr<AActor> &>> & Filter)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051768)

Комментарий исходника

```
Selects in the Editor all the Actors assigned to the Layer, based on the specified conditions.

@param	bSelect					if true actors will be selected; If false, actors will be deselected
@param	bNotify					if true the editor will be notified of the selection change; If false, the editor will not
@param	bSelectEvenIfHidden		if true actors that are hidden will be selected; If false, they will be skipped
@param	Filter					Only actors which pass the filters restrictions will be selected
```

<a id="sym-1051797"></a>

## FLayerViewModel::GetActorStatTotal

Source/Editor/Layers/Private/LayerViewModel.h, строка 155 · prototype

```
FText FLayerViewModel::GetActorStatTotal(int32 StatsIndex) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051769)

Комментарий исходника

```
Retrieves the total number of actors of a specific type currently assigned to the Layer as a FString

@param	StatsIndex		The array index of the FLayerActorStats
@return					The total actors as a FString
```

<a id="sym-1051798"></a>

## FLayerViewModel::SelectActorsOfSpecificType

Source/Editor/Layers/Private/LayerViewModel.h, строка 160 · prototype

```
void FLayerViewModel::SelectActorsOfSpecificType(const TWeakObjectPtr<UClass> & Class)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051770)

Комментарий исходника

```
Selected the Actors assigned to the Layer that are of a certain type
```

<a id="sym-1051799"></a>

## FLayerViewModel::GetActorStats

Source/Editor/Layers/Private/LayerViewModel.h, строка 163 · prototype

```
const TArray<FLayerActorStats> & FLayerViewModel::GetActorStats() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051772)

Комментарий исходника

```
@return	An array of Actor stats regarding the Layer
```

<a id="sym-1051800"></a>

## FLayerViewModel::SetDataSource

Source/Editor/Layers/Private/LayerViewModel.h, строка 166 · prototype

```
void FLayerViewModel::SetDataSource(const TWeakObjectPtr<ULayer> & InLayer)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051773)

Комментарий исходника

```
Sets the ULayer this viewmodel should represent
```

<a id="sym-1051801"></a>

## FLayerViewModel::GetDataSource

Source/Editor/Layers/Private/LayerViewModel.h, строка 169 · prototype

```
const TWeakObjectPtr<ULayer> FLayerViewModel::GetDataSource()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051774)

Комментарий исходника

```
@return The ULayer this viewmodel represents
```

<a id="sym-1051802"></a>

## FLayerViewModel::DECLARE_EVENT

Source/Editor/Layers/Private/LayerViewModel.h, строка 176 · function

```
FLayerViewModel::DECLARE_EVENT(FLayerViewModel,FChangedEvent)
```

Границы Ctags · строки 176–177

```
177 Возвращает ChangedEvent
```

<a id="sym-1051803"></a>

## FLayerViewModel::DECLARE_EVENT

Source/Editor/Layers/Private/LayerViewModel.h, строка 180 · function

```
FLayerViewModel::DECLARE_EVENT(FLayerViewModel,FRenamedRequestEvent)
```

Границы Ctags · строки 180–181

```
181 Возвращает RenamedRequestEvent
```

<a id="sym-1051804"></a>

## FLayerViewModel::BroadcastRenameRequest

Source/Editor/Layers/Private/LayerViewModel.h, строка 182 · function

```
void FLayerViewModel::BroadcastRenameRequest()
```

Передаёт управление RenamedRequestEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–182

```
182 Вызывает RenamedRequestEvent.Broadcast()
```

<a id="sym-1051805"></a>

## FLayerViewModel::DECLARE_EVENT_OneParam

Source/Editor/Layers/Private/LayerViewModel.h, строка 185 · function

```
FLayerViewModel::DECLARE_EVENT_OneParam(FLayerViewModel,FVisibilityToggledEvent,const TSharedPtr<FLayerViewModel> &)
```

Границы Ctags · строки 185–186

```
186 Возвращает VisibilityToggledEvent
```

<a id="sym-1051806"></a>

## FLayerViewModel::FLayerViewModel

Source/Editor/Layers/Private/LayerViewModel.h, строка 196 · prototype

```
FLayerViewModel::FLayerViewModel(const TWeakObjectPtr<ULayer> & InLayer,const TWeakObjectPtr<UEditorEngine> & InEditor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051749)

Комментарий исходника

```
FLayerViewModel Constructor

@param	InLayer			The Layer to represent
@param	InEditor		The UEditorEngine to use
```

<a id="sym-1051807"></a>

## FLayerViewModel::Initialize

Source/Editor/Layers/Private/LayerViewModel.h, строка 199 · prototype

```
void FLayerViewModel::Initialize()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051750)

Комментарий исходника

```
Initializes the FLayerViewModel for use
```

<a id="sym-1051808"></a>

## FLayerViewModel::OnLayersChanged

Source/Editor/Layers/Private/LayerViewModel.h, строка 202 · prototype

```
void FLayerViewModel::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051775)

Комментарий исходника

```
Called when a change occurs regarding Layers
```

<a id="sym-1051809"></a>

## FLayerViewModel::Refresh

Source/Editor/Layers/Private/LayerViewModel.h, строка 205 · prototype

```
void FLayerViewModel::Refresh()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051778)

Комментарий исходника

```
Refreshes any cached information in the FLayerViewModel
```

<a id="sym-1051810"></a>

## FLayerViewModel::RefreshActorStats

Source/Editor/Layers/Private/LayerViewModel.h, строка 208 · prototype

```
void FLayerViewModel::RefreshActorStats()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051776)

Комментарий исходника

```
Refreshes the cached ActorStats
```

<a id="sym-1051811"></a>

## FLayerViewModel::PostUndo

Source/Editor/Layers/Private/LayerViewModel.h, строка 211 · function

```
void FLayerViewModel::PostUndo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–211

```
211 Вызывает Refresh()
```

<a id="sym-1051812"></a>

## FLayerViewModel::PostRedo

Source/Editor/Layers/Private/LayerViewModel.h, строка 212 · function

```
void FLayerViewModel::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 212–212

```
212 Вызывает PostUndo(bSuccess)
```

<a id="sym-1051813"></a>

## FLayersDragDropOp::Construct

Source/Editor/Layers/Private/LayersDragDropOp.cpp, строка 13 · function

```
void FLayersDragDropOp::Construct()
```

AST · строки 13–28

```
15 Объявляет — const FSlateBrush* Icon = FAppStyle::GetBrush(TEXT("Layer.Icon16x"));
16 Если (Layers.Num() == 1)
18   Вызывает SetToolTip(FText::FromName(Layers[0]), Icon)
20 Иначе
22   Объявляет — FText Text = FText::Format(NSLOCTEXT("FLayersDragDropOp", "MultipleFormat", "{0} Layers"), Layers.Num());
23   Вызывает SetToolTip(Text, Icon)
26 Вызывает SetupDefaults()
27 Вызывает FDecoratedDragDropOp::Construct()
```

<a id="sym-1051814"></a>

## IMPLEMENT_MODULE

Source/Editor/Layers/Private/LayersModule.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FLayersModule,Layers)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1051815"></a>

## FLayersModule::StartupModule

Source/Editor/Layers/Private/LayersModule.cpp, строка 15 · function

```
void FLayersModule::StartupModule()
```

Передаёт управление FLayersViewCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FLayersViewCommands::Register()
```

<a id="sym-1051816"></a>

## FLayersModule::ShutdownModule

Source/Editor/Layers/Private/LayersModule.cpp, строка 21 · function

```
void FLayersModule::ShutdownModule()
```

Передаёт управление FLayersViewCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FLayersViewCommands::Unregister()
```

<a id="sym-1051817"></a>

## FLayersModule::CreateLayerBrowser

Source/Editor/Layers/Private/LayersModule.cpp, строка 27 · function

```
TSharedRef<SWidget> FLayersModule::CreateLayerBrowser()
```

Возвращает результат SNew с аргументами  SLayerBrowser . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает SNew( SLayerBrowser )
```

<a id="sym-1051818"></a>

## FLayersModule::CreateLayerCloud

Source/Editor/Layers/Private/LayersModule.cpp, строка 33 · function

```
TSharedRef<class SWidget> FLayersModule::CreateLayerCloud(const TArray<TWeakObjectPtr<AActor>> & Actors)
```

AST · строки 33–39

```
35 Объявляет — TSharedRef< class FActorLayerCollectionViewModel > CloudViewModel( FActorLayerCollectionViewModel::Create( GEditor ) );
36 Вызывает CloudViewModel->SetActors( Actors )
38 Возвращает SNew( SActorLayerCloud, CloudViewModel )
```

<a id="sym-1051819"></a>

## SActorLayerCloud::SLATE_BEGIN_ARGS

Source/Editor/Layers/Private/SActorLayerCloud.h, строка 33 · function

```
SActorLayerCloud::SLATE_BEGIN_ARGS(SActorLayerCloud)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1051820"></a>

## SActorLayerCloud::~SActorLayerCloud

Source/Editor/Layers/Private/SActorLayerCloud.h, строка 36 · function

```
SLATE_END_ARGS () SActorLayerCloud::~SActorLayerCloud()
```

AST · строки 36–40

```
39 Вызывает ViewModel->OnLayersChanged().RemoveAll( this )
```

<a id="sym-1051821"></a>

## SActorLayerCloud::Construct

Source/Editor/Layers/Private/SActorLayerCloud.h, строка 48 · function

```
void SActorLayerCloud::Construct(const FArguments & InArgs,const TSharedRef<FActorLayerCollectionViewModel> & InViewModel)
```

AST · строки 48–74

```
50 Записывает в ViewModel значение InViewModel
52 Операция — ChildSlot [ SNew( SOverlay ) +SOverlay::Slot() [ SAssignNew( TagArea, SWrapBox ) .UseAllottedSize( true ) ] +SOverlay::Slot() .VAlign( VAlign_Center ) .HAlign( HAlign_Center ) [ SNew( STextBlock ) .Text( LOCTEXT("NoLayersMessage", "No Layers") ) .Visibility( this, &SActorLayerCloud::GetNoLayersMessageVisibility ) ] ]
71 Вызывает Reconstruct()
73 Вызывает ViewModel->OnLayersChanged().AddSP( this, &SActorLayerCloud::OnLayersChanged )
```

<a id="sym-1051822"></a>

## SActorLayerCloud::Reconstruct

Source/Editor/Layers/Private/SActorLayerCloud.h, строка 80 · function

```
void SActorLayerCloud::Reconstruct()
```

AST · строки 80–127

```
82 Вызывает TagArea->ClearChildren()
84 Цикл — for( auto LayerIt = ViewModel->GetLayers().CreateConstIterator(); LayerIt; ++LayerIt )
86   Объявляет — const TSharedPtr< FActorLayerViewModel > Layer = *LayerIt;
88   Операция — TagArea->AddSlot() .Padding( 4, 4 ) [ SNew( SBorder ) .BorderBackgroundColor( FLinearColor(.2f,.2f,.2f,.2f) ) .BorderImage( FAppStyle::GetBrush( TEXT( "LayerCloud.Item.BorderImage" ) ) ) .Content() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Center ) .Padding( 4, 0 ) [ SNew( STextBlock ) .Font( FAppStyle::GetFontStyle( FName( "LayerCloud.Item.LabelFont" ) ) ) .ColorAndOpacity( FSlateColor::UseForeground() ) .Text( Layer.Get(), &FActorLayerViewModel::GetName ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding( 2, 0 ) [ SNew( SButton ) .ContentPadding( 0 ) .VAlign( VAlign_Center ) .OnClicked( this, &SActorLayerCloud::OnRemoveLayerFromActorsClicked, Layer ) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ToolTipText( LOCTEXT("RemoveLayerButton", "Remove from Layer") ) .Content() [ SNew( SImage ) .Image( FAppStyle::GetBrush( TEXT( "LayerCloud.Item.ClearButton" ) ) ) ] ] ] ]
```

<a id="sym-1051823"></a>

## SActorLayerCloud::OnLayersChanged

Source/Editor/Layers/Private/SActorLayerCloud.h, строка 136 · function

```
void SActorLayerCloud::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

AST · строки 136–144

```
138 Если ( Action == ELayersAction::Rename )
140   Завершает вызов без значения
143 Вызывает Reconstruct()
```

<a id="sym-1051824"></a>

## SActorLayerCloud::GetNoLayersMessageVisibility

Source/Editor/Layers/Private/SActorLayerCloud.h, строка 149 · function

```
EVisibility SActorLayerCloud::GetNoLayersMessageVisibility() const
```

AST · строки 149–152

```
151 Возвращает ( TagArea->GetChildren()->Num() == 0 ) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1051825"></a>

## SActorLayerCloud::OnRemoveAllLayersClicked

Source/Editor/Layers/Private/SActorLayerCloud.h, строка 159 · function

```
FReply SActorLayerCloud::OnRemoveAllLayersClicked()
```

AST · строки 159–163

```
161 Вызывает ViewModel->RemoveActorsFromAllLayers()
162 Возвращает FReply::Handled()
```

<a id="sym-1051826"></a>

## SActorLayerCloud::OnRemoveLayerFromActorsClicked

Source/Editor/Layers/Private/SActorLayerCloud.h, строка 170 · function

```
FReply SActorLayerCloud::OnRemoveLayerFromActorsClicked(const TSharedPtr<FActorLayerViewModel> Layer)
```

AST · строки 170–174

```
172 Вызывает ViewModel->RemoveActorsFromLayer( Layer )
173 Возвращает FReply::Handled()
```

<a id="sym-1051827"></a>

## SLayerBrowser::Construct

Source/Editor/Layers/Private/SLayerBrowser.cpp, строка 16 · function

```
void SLayerBrowser::Construct(const FArguments & InArgs)
```

AST · строки 16–179

```
19 Записывает в Mode значение ELayerBrowserMode::Layers
21 Записывает в LayerCollectionViewModel значение FLayerCollectionViewModel::Create(GEditor)
22 Записывает в SelectedLayersFilter значение MakeShareable(new FActorsAssignedToSpecificLayersFilter())
23 Записывает в SelectedLayerViewModel значение FLayerViewModel::Create(NULL, GEditor)
25 Записывает в SearchBoxLayerFilter значение MakeShareable(new LayerTextFilter(LayerTextFilter::FItemToStringArray::CreateSP(this, &SLayerBrowser::TransformLayerToString)))
27 Вызывает LayerCollectionViewModel->AddFilter(SearchBoxLayerFilter.ToSharedRef())
28 Вызывает LayerCollectionViewModel->OnLayersChanged().AddSP(this, &SLayerBrowser::OnLayersChanged)
29 Вызывает LayerCollectionViewModel->OnSelectionChanged().AddSP(this, &SLayerBrowser::UpdateSelectedLayer)
30 Вызывает LayerCollectionViewModel->OnRenameRequested().AddSP(this, &SLayerBrowser::OnRenameRequested)
34 Операция — SAssignNew(LayersSection, SBorder) .Padding(5) .BorderImage(FAppStyle::GetBrush("NoBrush")) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBoxPtr, SSearchBox) .ToolTipText(LOCTEXT("FilterSearchToolTip", "Type here to search layers")) .HintText(LOCTEXT("FilterSearchHint", "Search Layers")) .OnTextChanged(this, &SLayerBrowser::OnFilterTextChanged) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(LayersView, SLayersView, LayerCollectionViewModel.ToSharedRef()) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .ConstructContextMenu(FOnContextMenuOpening::CreateSP(this, &SLayerBrowser::ConstructLayerContextMenu)) .HighlightText(SearchBoxLayerFilter.Get(), &LayerTextFilter::GetRawFilterText) ] ]
61 Операция — SAssignNew(LayerContentsHeader, SBorder) .BorderImage(FAppStyle::GetBrush("LayerBrowser.LayerContentsQuickbarBackground")) .Visibility(TAttribute< EVisibility >(this, &SLayerBrowser::GetLayerContentsHeaderVisibility)) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 0, 2, 0)) [ SAssignNew(ToggleModeButton, SButton) .ContentPadding(FMargin(2, 0, 2, 0)) .ButtonStyle(FAppStyle::Get(), "LayerBrowserButton") .OnClicked(this, &SLayerBrowser::ToggleLayerContents) .ForegroundColor(FSlateColor::UseForeground()) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0, 1, 3, 1) [ SNew(SImage) .Image(this, &SLayerBrowser::GetToggleModeButtonImageBrush) .ColorAndOpacity(this, &SLayerBrowser::GetInvertedForegroundIfHovered) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ContentsLabel", "See Contents")) .Visibility(this, &SLayerBrowser::IsVisibleIfModeIs, ELayerBrowserMode::Layers) .ColorAndOpacity(this, &SLayerBrowser::GetInvertedForegroundIfHovered) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SLayerBrowser::GetLayerContentsHeaderText) .Visibility(this, &SLayerBrowser::IsVisibleIfModeIs, ELayerBrowserMode::LayerContents) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(1.0f) [ SNew(SLayerStats, SelectedLayerViewModel.ToSharedRef()) ] ]
125 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked< FSceneOutlinerModule >("SceneOutliner");
127 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
130 Записывает в InitOptions.bShowHeaderRow значение false
131 Записывает в InitOptions.bShowParentTree значение false
132 Записывает в InitOptions.bShowCreateNewFolder значение false
134 Объявляет — auto CustomDelete = [this](TArray<TWeakPtr<ISceneOutlinerTreeItem>> Items) { TArray<TWeakObjectPtr<AActor>> Actors; Actors.Reserve(Items.Num()); for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : Items) { if (FActorTreeItem* ActorItem = Item.Pin()->CastTo<FActorTreeItem>()) { Actors.Add(ActorItem->Actor); } } RemoveActorsFromSelectedLayer(Actors); };
148 Записывает в InitOptions.CustomDelete значение FCustomSceneOutlinerDeleteDelegate::CreateLambda(CustomDelete)
151 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Gutter(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0) )
153 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10) )
155 Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerLayerContentsColumn::GetID(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 20, FCreateSceneOutlinerColumn::CreateSP( this, &SLayerBrowser::CreateCustomLayerColumn )) )
158 Вызывает InitOptions.Filters->Add(SelectedLayersFilter)
161 Операция — SAssignNew(LayerContentsSection, SBorder) .Padding(5) .BorderImage(FAppStyle::GetBrush("NoBrush")) .Content() [ SceneOutlinerModule.CreateActorBrowser(InitOptions) ]
172 Операция — ChildSlot [ SAssignNew(ContentAreaBox, SVerticalBox) .IsEnabled_Lambda([]() { return !UWorld::IsPartitionedWorld(GWorld); }) ]
178 Вызывает SetupLayersMode()
```

<a id="sym-1051828"></a>

## SLayerBrowser::Construct::__anonc2965c490102

Source/Editor/Layers/Private/SLayerBrowser.cpp, строка 135 · function

```
SLayerBrowser::Construct::__anonc2965c490102(TArray<TWeakPtr<ISceneOutlinerTreeItem>> Items)
```

Лямбда AST · строки 135–146

```
134 Захват лямбды — [this]
136 Объявляет — TArray<TWeakObjectPtr<AActor>> Actors;
137 Вызывает Actors.Reserve(Items.Num())
138 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : Items)
140   Если (FActorTreeItem* ActorItem = Item.Pin()->CastTo<FActorTreeItem>())
142     Вызывает Actors.Add(ActorItem->Actor)
145 Вызывает RemoveActorsFromSelectedLayer(Actors)
```

<a id="sym-1051829"></a>

## SLayerBrowser::Construct::__anonc2965c490202

Source/Editor/Layers/Private/SLayerBrowser.cpp, строка 175 · function

```
SLayerBrowser::Construct::__anonc2965c490202()
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — []
175 Возвращает !UWorld::IsPartitionedWorld(GWorld)
```

<a id="sym-1051830"></a>

## SLayerBrowser::GetLayerContentsHeaderText

Source/Editor/Layers/Private/SLayerBrowser.cpp, строка 181 · function

```
FText SLayerBrowser::GetLayerContentsHeaderText() const
```

AST · строки 181–184

```
183 Возвращает FText::Format(LOCTEXT("SelectedContentsLabel", "{0} Contents"), FText::FromString(SelectedLayerViewModel->GetName()))
```

<a id="sym-1051831"></a>

## SLayerBrowser::OnFilterTextChanged

Source/Editor/Layers/Private/SLayerBrowser.cpp, строка 186 · function

```
void SLayerBrowser::OnFilterTextChanged(const FText & InNewText)
```

AST · строки 186–190

```
188 Вызывает SearchBoxLayerFilter->SetRawFilterText(InNewText)
189 Вызывает SearchBoxPtr->SetError(SearchBoxLayerFilter->GetFilterErrorText())
```

<a id="sym-1051832"></a>

## SLayerBrowser::SLATE_BEGIN_ARGS

Source/Editor/Layers/Private/SLayerBrowser.h, строка 49 · function

```
SLayerBrowser::SLATE_BEGIN_ARGS(SLayerBrowser)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1051833"></a>

## SLayerBrowser::~SLayerBrowser

Source/Editor/Layers/Private/SLayerBrowser.h, строка 52 · function

```
SLATE_END_ARGS () SLayerBrowser::~SLayerBrowser()
```

AST · строки 52–58

```
54 Вызывает LayerCollectionViewModel->OnLayersChanged().RemoveAll( this )
55 Вызывает LayerCollectionViewModel->OnSelectionChanged().RemoveAll( this )
56 Вызывает LayerCollectionViewModel->OnRenameRequested().RemoveAll( this )
57 Вызывает LayerCollectionViewModel->RemoveFilter( SearchBoxLayerFilter.ToSharedRef() )
```

<a id="sym-1051834"></a>

## SLayerBrowser::Construct

Source/Editor/Layers/Private/SLayerBrowser.h, строка 66 · prototype

```
void SLayerBrowser::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051827)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs				Declaration used by the SNew() macro to construct this widget
@param	InViewModel			The UI logic not specific to slate
```

<a id="sym-1051835"></a>

## SLayerBrowser::OnKeyDown

Source/Editor/Layers/Private/SLayerBrowser.h, строка 72 · function

```
FReply SLayerBrowser::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 72–81

```
74 Если ( InKeyEvent.GetKey() == EKeys::Escape && Mode == ELayerBrowserMode::LayerContents )
76   Вызывает SetupLayersMode()
77   Возвращает FReply::Handled()
80 Возвращает FReply::Unhandled()
```

<a id="sym-1051836"></a>

## SLayerBrowser::OnDragLeave

Source/Editor/Layers/Private/SLayerBrowser.h, строка 88 · function

```
void SLayerBrowser::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 88–95

```
90 Объявляет — TSharedPtr< FDecoratedDragDropOp > DragOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
91 Если (DragOp.IsValid())
93   Вызывает DragOp->ResetToDefaultToolTip()
```

<a id="sym-1051837"></a>

## SLayerBrowser::OnDragOver

Source/Editor/Layers/Private/SLayerBrowser.h, строка 105 · function

```
FReply SLayerBrowser::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST с фрагментами · строки 105–191

```
107 Если (!SelectedLayerViewModel->GetDataSource().IsValid())
109   Возвращает FReply::Unhandled()
112 Объявляет — TArray<TWeakObjectPtr<AActor>> Actors;
113 Объявляет — TSharedPtr<FActorDragDropOp> ActorDragOp = nullptr;
114 Объявляет — TSharedPtr<FFolderDragDropOp> FolderDragOp = nullptr;
116 Если (const TSharedPtr<FCompositeDragDropOp> CompositeDragOp = DragDropEvent.GetOperationAs<FCompositeDragDropOp>())
118   Записывает в ActorDragOp значение CompositeDragOp->GetSubOp<FActorDragDropOp>()
119   Записывает в FolderDragOp значение CompositeDragOp->GetSubOp<FFolderDragDropOp>()
121 Иначе
123   Записывает в ActorDragOp значение DragDropEvent.GetOperationAs<FActorDragDropOp>()
124   Записывает в FolderDragOp значение DragDropEvent.GetOperationAs<FFolderDragDropOp>()
127 Если (ActorDragOp.IsValid() || FolderDragOp.IsValid())
129   Объявляет — const FGeometry LayerContentsHeaderGeometry = SWidget::FindChildGeometry( MyGeometry, LayerContentsHeader.ToSharedRef() );
130   Объявляет — bool bValidDrop = LayerContentsHeaderGeometry.IsUnderLocation( DragDropEvent.GetScreenSpacePosition() );
132   Если ( !bValidDrop && Mode == ELayerBrowserMode::LayerContents )
134     Объявляет — const FGeometry LayerContentsSectionGeometry = SWidget::FindChildGeometry( MyGeometry, LayerContentsSection.ToSharedRef() );
135     Записывает в bValidDrop значение LayerContentsSectionGeometry.IsUnderLocation( DragDropEvent.GetScreenSpacePosition() )
138   Если ( bValidDrop && ActorDragOp.IsValid() && ActorDragOp->Actors.Num() > 0)
140     Записывает в Actors значение ActorDragOp->Actors
143   Если (bValidDrop && FolderDragOp.IsValid())
145     Если (UWorld* World = FolderDragOp->World.Get())
147       Вызывает FActorFolders::GetWeakActorsFromFolders(*World, FolderDragOp->Folders, Actors, FolderDragOp->RootObject)
152 Если (Actors.Num() > 0)
154   Объявляет — bool bCanAssign = false;
155   Объявляет — FText Message;
156   Если (Actors.Num() > 1)
158     Записывает в bCanAssign значение SelectedLayerViewModel->CanAssignActors(Actors, OUT Message)
160   Иначе
162     Записывает в bCanAssign значение SelectedLayerViewModel->CanAssignActor(Actors[0], OUT Message)
165   Если (bCanAssign)
167     Если (ActorDragOp.IsValid())
169       Вызывает ActorDragOp->SetToolTip(Message, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
171     Если (FolderDragOp.IsValid())
173       Вызывает FolderDragOp->SetToolTip(Message, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
176   Иначе
178     Если (ActorDragOp.IsValid())
180       Вызывает ActorDragOp->SetToolTip(Message, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
182     Если (FolderDragOp.IsValid())
184       Вызывает FolderDragOp->SetToolTip(Message, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
190 Возвращает FReply::Unhandled()
```

<a id="sym-1051838"></a>

## SLayerBrowser::OnDrop

Source/Editor/Layers/Private/SLayerBrowser.h, строка 201 · function

```
FReply SLayerBrowser::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 201–258

```
203 Если (!SelectedLayerViewModel->GetDataSource().IsValid())
205   Возвращает FReply::Unhandled()
208 Объявляет — bool bHandled = false;
209 Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsToDrop;
211 Объявляет — TSharedPtr<FActorDragDropOp> ActorDragOp = nullptr;
212 Объявляет — TSharedPtr<FFolderDragDropOp> FolderDragOp = nullptr;
214 Если (const TSharedPtr<FCompositeDragDropOp> CompositeDragOp = DragDropEvent.GetOperationAs<FCompositeDragDropOp>())
216   Записывает в ActorDragOp значение CompositeDragOp->GetSubOp<FActorDragDropOp>()
217   Записывает в FolderDragOp значение CompositeDragOp->GetSubOp<FFolderDragDropOp>()
219 Иначе
221   Записывает в ActorDragOp значение DragDropEvent.GetOperationAs<FActorDragDropOp>()
222   Записывает в FolderDragOp значение DragDropEvent.GetOperationAs<FFolderDragDropOp>()
225 Если (ActorDragOp.IsValid())
227   Объявляет — const FGeometry LayerContentsHeaderGeometry = SWidget::FindChildGeometry(MyGeometry, LayerContentsHeader.ToSharedRef());
228   Объявляет — bool bValidDrop = LayerContentsHeaderGeometry.IsUnderLocation(DragDropEvent.GetScreenSpacePosition());
230   Если (!bValidDrop && Mode == ELayerBrowserMode::LayerContents)
232     Объявляет — const FGeometry LayerContentsSectionGeometry = SWidget::FindChildGeometry(MyGeometry, LayerContentsSection.ToSharedRef());
233     Записывает в bValidDrop значение LayerContentsSectionGeometry.IsUnderLocation(DragDropEvent.GetScreenSpacePosition())
236   Если (bValidDrop)
238     Записывает в ActorsToDrop значение ActorDragOp->Actors
239     Записывает в bHandled значение true
243 Если (FolderDragOp.IsValid())
245   Если (UWorld* World = FolderDragOp->World.Get())
247     Вызывает FActorFolders::GetWeakActorsFromFolders(*World, FolderDragOp->Folders, ActorsToDrop, FolderDragOp->RootObject)
248     Записывает в bHandled значение true
252 Если (ActorsToDrop.Num() > 0)
254   Вызывает SelectedLayerViewModel->AddActors(ActorsToDrop)
257 Возвращает bHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1051839"></a>

## SLayerBrowser::RemoveActorsFromSelectedLayer

Source/Editor/Layers/Private/SLayerBrowser.h, строка 263 · function

```
void SLayerBrowser::RemoveActorsFromSelectedLayer(const TArray<TWeakObjectPtr<AActor>> & Actors)
```

Передаёт управление SelectedLayerViewModel->RemoveActors с аргументами  Actors . Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает SelectedLayerViewModel->RemoveActors( Actors )
```

<a id="sym-1051840"></a>

## SLayerBrowser::CreateCustomLayerColumn

Source/Editor/Layers/Private/SLayerBrowser.h, строка 268 · function

```
TSharedRef<ISceneOutlinerColumn> SLayerBrowser::CreateCustomLayerColumn(ISceneOutliner & SceneOutliner) const
```

AST · строки 268–271

```
270 Возвращает MakeShareable( new FSceneOutlinerLayerContentsColumn( SelectedLayerViewModel.ToSharedRef() ) )
```

<a id="sym-1051841"></a>

## SLayerBrowser::GetInvertedForegroundIfHovered

Source/Editor/Layers/Private/SLayerBrowser.h, строка 273 · function

```
FSlateColor SLayerBrowser::GetInvertedForegroundIfHovered() const
```

AST · строки 273–277

```
275 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
276 Возвращает ( ToggleModeButton.IsValid() && ( ToggleModeButton->IsHovered() || ToggleModeButton->IsPressed() ) ) ? FAppStyle::GetSlateColor(InvertedForegroundName): FSlateColor::UseForeground()
```

<a id="sym-1051842"></a>

## SLayerBrowser::GetToggleModeButtonImageBrush

Source/Editor/Layers/Private/SLayerBrowser.h, строка 279 · function

```
const FSlateBrush * SLayerBrowser::GetToggleModeButtonImageBrush() const
```

AST · строки 279–284

```
281 Объявляет — static const FName ExploreLayerContents("LayerBrowser.ExploreLayerContents");
282 Объявляет — static const FName ReturnToLayersList("LayerBrowser.ReturnToLayersList");
283 Возвращает ( Mode == ELayerBrowserMode::Layers ) ? FAppStyle::GetBrush( ExploreLayerContents ) : FAppStyle::GetBrush( ReturnToLayersList )
```

<a id="sym-1051843"></a>

## SLayerBrowser::GetLayerContentsHeaderText

Source/Editor/Layers/Private/SLayerBrowser.h, строка 286 · prototype

```
FText SLayerBrowser::GetLayerContentsHeaderText() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051830)

<a id="sym-1051844"></a>

## SLayerBrowser::IsVisibleIfModeIs

Source/Editor/Layers/Private/SLayerBrowser.h, строка 289 · function

```
EVisibility SLayerBrowser::IsVisibleIfModeIs(ELayerBrowserMode::Type DesiredMode) const
```

AST · строки 289–292

```
291 Возвращает ( Mode == DesiredMode ) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1051845"></a>

## SLayerBrowser::GetLayerContentsHeaderVisibility

Source/Editor/Layers/Private/SLayerBrowser.h, строка 294 · function

```
EVisibility SLayerBrowser::GetLayerContentsHeaderVisibility() const
```

AST · строки 294–297

```
296 Возвращает ( SelectedLayerViewModel->GetDataSource().IsValid() ) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1051846"></a>

## SLayerBrowser::ToggleLayerContents

Source/Editor/Layers/Private/SLayerBrowser.h, строка 299 · function

```
FReply SLayerBrowser::ToggleLayerContents()
```

AST · строки 299–314

```
301 Выбор ветви — switch( Mode )
303   Ветка default
304   Ветка ELayerBrowserMode::Layers
305     Вызывает SetupLayerContentsMode()
306     Выходит из ближайшего цикла или switch — break;
308   Ветка ELayerBrowserMode::LayerContents
309     Вызывает SetupLayersMode()
310     Выходит из ближайшего цикла или switch — break;
313 Возвращает FReply::Handled()
```

<a id="sym-1051847"></a>

## SLayerBrowser::SetupLayersMode

Source/Editor/Layers/Private/SLayerBrowser.h, строка 316 · function

```
void SLayerBrowser::SetupLayersMode()
```

AST · строки 316–334

```
318 Вызывает ContentAreaBox->ClearChildren()
319 Операция — ContentAreaBox->AddSlot() .FillHeight( 1.0f ) [ LayersSection.ToSharedRef() ]
325 Операция — ContentAreaBox->AddSlot() .AutoHeight() .VAlign( VAlign_Bottom ) .MaxHeight( 23 ) [ LayerContentsHeader.ToSharedRef() ]
333 Записывает в Mode значение ELayerBrowserMode::Layers
```

<a id="sym-1051848"></a>

## SLayerBrowser::SetupLayerContentsMode

Source/Editor/Layers/Private/SLayerBrowser.h, строка 336 · function

```
void SLayerBrowser::SetupLayerContentsMode()
```

AST · строки 336–355

```
338 Вызывает ContentAreaBox->ClearChildren()
339 Операция — ContentAreaBox->AddSlot() .AutoHeight() .VAlign( VAlign_Top ) .MaxHeight( 23 ) [ LayerContentsHeader.ToSharedRef() ]
347 Операция — ContentAreaBox->AddSlot() .AutoHeight() .FillHeight( 1.0f ) [ LayerContentsSection.ToSharedRef() ]
354 Записывает в Mode значение ELayerBrowserMode::LayerContents
```

<a id="sym-1051849"></a>

## SLayerBrowser::TransformLayerToString

Source/Editor/Layers/Private/SLayerBrowser.h, строка 357 · function

```
void SLayerBrowser::TransformLayerToString(const TSharedPtr<FLayerViewModel> & Layer,OUT TArray<FString> & OutSearchStrings) const
```

AST · строки 357–365

```
359 Если ( !Layer.IsValid() )
361   Завершает вызов без значения
364 Вызывает OutSearchStrings.Add( Layer->GetName() )
```

<a id="sym-1051850"></a>

## SLayerBrowser::UpdateLayerContentsFilter

Source/Editor/Layers/Private/SLayerBrowser.h, строка 367 · function

```
void SLayerBrowser::UpdateLayerContentsFilter()
```

AST · строки 367–372

```
369 Объявляет — TArray< FName > LayerNames;
370 Вызывает LayerCollectionViewModel->GetSelectedLayerNames( LayerNames )
371 Вызывает SelectedLayersFilter->SetLayers( LayerNames )
```

<a id="sym-1051851"></a>

## SLayerBrowser::UpdateSelectedLayer

Source/Editor/Layers/Private/SLayerBrowser.h, строка 374 · function

```
void SLayerBrowser::UpdateSelectedLayer()
```

AST · строки 374–388

```
376 Вызывает UpdateLayerContentsFilter()
378 Если ( LayerCollectionViewModel->GetSelectedLayers().Num() == 1 )
380   Объявляет — const auto Layers = LayerCollectionViewModel->GetSelectedLayers();
381   Вызывает check( Layers.Num() == 1 )
382   Вызывает SelectedLayerViewModel->SetDataSource( Layers[ 0 ]->GetDataSource() )
384 Иначе
386   Вызывает SelectedLayerViewModel->SetDataSource( NULL )
```

<a id="sym-1051852"></a>

## SLayerBrowser::OnLayersChanged

Source/Editor/Layers/Private/SLayerBrowser.h, строка 390 · function

```
void SLayerBrowser::OnLayersChanged(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

AST · строки 390–408

```
392 Если ( Action != ELayersAction::Reset && Action != ELayersAction::Delete )
394   Если ( !ChangedLayer.IsValid() || SelectedLayerViewModel->GetDataSource() == ChangedLayer )
396     Вызывает UpdateLayerContentsFilter()
399   Завершает вызов без значения
402 Вызывает UpdateSelectedLayer()
404 Если ( Mode == ELayerBrowserMode::LayerContents && !SelectedLayerViewModel->GetDataSource().IsValid() )
406   Вызывает SetupLayersMode()
```

<a id="sym-1051853"></a>

## SLayerBrowser::OnRenameRequested

Source/Editor/Layers/Private/SLayerBrowser.h, строка 411 · function

```
void SLayerBrowser::OnRenameRequested()
```

Передаёт управление LayersView->RequestRenameOnSelectedLayer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает LayersView->RequestRenameOnSelectedLayer()
```

<a id="sym-1051854"></a>

## SLayerBrowser::ConstructLayerContextMenu

Source/Editor/Layers/Private/SLayerBrowser.h, строка 416 · function

```
TSharedPtr<SWidget> SLayerBrowser::ConstructLayerContextMenu()
```

AST · строки 416–419

```
418 Возвращает SNew( SLayersCommandsMenu, LayerCollectionViewModel.ToSharedRef() )
```

<a id="sym-1051855"></a>

## SLayerBrowser::OnFilterTextChanged

Source/Editor/Layers/Private/SLayerBrowser.h, строка 421 · prototype

```
void SLayerBrowser::OnFilterTextChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051831)

<a id="sym-1051856"></a>

## SLayerStats::SLATE_BEGIN_ARGS

Source/Editor/Layers/Private/SLayerStats.h, строка 28 · function

```
SLayerStats::SLATE_BEGIN_ARGS(SLayerStats)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1051857"></a>

## SLayerStats::~SLayerStats

Source/Editor/Layers/Private/SLayerStats.h, строка 32 · function

```
SLATE_END_ARGS () SLayerStats::~SLayerStats()
```

AST · строки 32–36

```
35 Вызывает ViewModel->OnChanged().RemoveAll( this )
```

<a id="sym-1051858"></a>

## SLayerStats::Construct

Source/Editor/Layers/Private/SLayerStats.h, строка 44 · function

```
void SLayerStats::Construct(const FArguments & InArgs,const TSharedRef<FLayerViewModel> & InViewModel)
```

AST · строки 44–56

```
46 Записывает в ViewModel значение InViewModel
48 Операция — ChildSlot [ SAssignNew( StatsArea, SHorizontalBox ) ]
53 Вызывает Reconstruct()
55 Вызывает ViewModel->OnChanged().AddSP( this, &SLayerStats::Reconstruct )
```

<a id="sym-1051859"></a>

## SLayerStats::Reconstruct

Source/Editor/Layers/Private/SLayerStats.h, строка 61 · function

```
void SLayerStats::Reconstruct()
```

AST · строки 61–106

```
63 Вызывает StatButtonWidgets.Empty()
64 Вызывает StatsArea->ClearChildren()
66 Объявляет — const TArray< FLayerActorStats >& ActorStats = ViewModel->GetActorStats();
67 Цикл — for( int StatsIndex = 0; StatsIndex < ActorStats.Num(); ++StatsIndex )
69   Объявляет — const TWeakObjectPtr< UClass > StatsActorClass = ActorStats[ StatsIndex ].Type;
71   Объявляет — TSharedPtr< SButton > LastCreatedButton;
72   Операция — StatsArea->AddSlot() .AutoWidth() .Padding( 0.0f, 0.0f, 6.0f, 0.0f ) [ SAssignNew( LastCreatedButton, SButton ) .ButtonStyle( FAppStyle::Get(), "ToggleButton" ) .ContentPadding( FMargin( 1 ) ) .ForegroundColor( FSlateColor::UseForeground() ) .OnClicked( this, &SLayerStats::SelectLayerActorsOfSpecificType, StatsActorClass ) .ToolTipText( this, &SLayerStats::GetStatButtonToolTipText, StatsActorClass ) .Content() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(ActorStats[StatsIndex].Type)) .ColorAndOpacity( this, &SLayerStats::GetForegroundColorForButton, StatsIndex ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding( 3.0f, 0.0f, 3.0f, 0.0f ) [ SNew(STextBlock) .Text( ViewModel.Get(), &FLayerViewModel::GetActorStatTotal, StatsIndex ) .ColorAndOpacity( this, &SLayerStats::GetForegroundColorForButton, StatsIndex ) ] ] ]
104   Вызывает StatButtonWidgets.Add( LastCreatedButton )
```

<a id="sym-1051860"></a>

## SLayerStats::GetVisibility

Source/Editor/Layers/Private/SLayerStats.h, строка 117 · function

```
EVisibility SLayerStats::GetVisibility(int StatsIndex) const
```

AST · строки 117–127

```
119 Если ( StatsIndex >= StatButtonWidgets.Num() )
121   Возвращает EVisibility::Collapsed
124 Объявляет — const auto Button = StatButtonWidgets[ StatsIndex ];
126 Возвращает ( Button.IsValid() && ( Button->IsHovered() || Button->IsPressed() ) ) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1051861"></a>

## SLayerStats::GetForegroundColorForButton

Source/Editor/Layers/Private/SLayerStats.h, строка 135 · function

```
FSlateColor SLayerStats::GetForegroundColorForButton(int StatsIndex) const
```

AST · строки 135–147

```
137 Если ( StatsIndex >= StatButtonWidgets.Num() )
139   Возвращает FSlateColor::UseForeground()
142 Объявляет — const auto Button = StatButtonWidgets[ StatsIndex ];
144 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
146 Возвращает ( Button.IsValid() && ( Button->IsHovered() || Button->IsPressed() ) ) ? FAppStyle::GetSlateColor(InvertedForegroundName): FSlateColor::UseForeground()
```

<a id="sym-1051862"></a>

## SLayerStats::SelectLayerActorsOfSpecificType

Source/Editor/Layers/Private/SLayerStats.h, строка 154 · function

```
FReply SLayerStats::SelectLayerActorsOfSpecificType(const TWeakObjectPtr<UClass> Class)
```

AST · строки 154–158

```
156 Вызывает ViewModel->SelectActorsOfSpecificType( Class )
157 Возвращает FReply::Handled()
```

<a id="sym-1051863"></a>

## SLayerStats::RemoveAllLayerActorsOfSpecificType

Source/Editor/Layers/Private/SLayerStats.h, строка 165 · function

```
FReply SLayerStats::RemoveAllLayerActorsOfSpecificType(const TWeakObjectPtr<UClass> Class)
```

AST · строки 165–171

```
167 Объявляет — TArray< TWeakObjectPtr< AActor > > Actors;
168 Вызывает ViewModel->AppendActorsOfSpecificType( Actors, Class )
169 Вызывает ViewModel->RemoveActors( Actors )
170 Возвращает FReply::Handled()
```

<a id="sym-1051864"></a>

## SLayerStats::GetStatButtonToolTipText

Source/Editor/Layers/Private/SLayerStats.h, строка 178 · function

```
FText SLayerStats::GetStatButtonToolTipText(const TWeakObjectPtr<UClass> Class) const
```

AST · строки 178–181

```
180 Возвращает FText::Format( LOCTEXT("StatButtonToolTipFmt", "Select All {0} Actors in {1}"), FText::FromName(Class->GetFName()), FText::FromString(ViewModel->GetName()) )
```

<a id="sym-1051865"></a>

## SLayerStats::GetRemoveStatButtonToolTipText

Source/Editor/Layers/Private/SLayerStats.h, строка 188 · function

```
FText SLayerStats::GetRemoveStatButtonToolTipText(const TWeakObjectPtr<UClass> Class) const
```

Возвращает результат LOCTEXT с аргументами "RemoveStatButtonToolTip", "Remove All". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает LOCTEXT("RemoveStatButtonToolTip", "Remove All")
```

<a id="sym-1051866"></a>

## SLayersCommandsMenu::Construct

Source/Editor/Layers/Private/SLayersCommandsMenu.cpp, строка 24 · function

```
void SLayersCommandsMenu::Construct(const FArguments & InArgs,const TSharedRef<FLayerCollectionViewModel> InViewModel)
```

AST · строки 24–82

```
26 Записывает в ViewModel значение InViewModel
27 Объявляет — const FLayersViewCommands& Commands = FLayersViewCommands::Get();
30 Объявляет — FLayersModule& LayersModule = FModuleManager::GetModuleChecked<FLayersModule>(TEXT("Layers"));
31 Объявляет — TArray<FLayersModule::FLayersMenuExtender> MenuExtenderDelegates = LayersModule.GetAllLayersMenuExtenders();
33 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
34 Цикл — for (int32 i = 0; i < MenuExtenderDelegates.Num(); ++i)
36   Если (MenuExtenderDelegates[i].IsBound())
38     Вызывает Extenders.Add(MenuExtenderDelegates[i].Execute(ViewModel->GetCommandList()))
41 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(Extenders);
44 Объявляет — FMenuBuilder MenuBuilder(InArgs._CloseWindowAfterMenuSelection, ViewModel->GetCommandList(), MenuExtender);
46 Вызывает MenuBuilder.BeginSection("LayersCreate", LOCTEXT("MenuHeader", "Layers"))
48 Вызывает MenuBuilder.AddMenuEntry(Commands.CreateEmptyLayer)
49 Вызывает MenuBuilder.AddMenuEntry(Commands.AddSelectedActorsToNewLayer)
50 Вызывает MenuBuilder.AddMenuEntry(Commands.AddSelectedActorsToSelectedLayer)
52 Вызывает MenuBuilder.EndSection()
54 Вызывает MenuBuilder.BeginSection("LayersRemoveActors")
56 Вызывает MenuBuilder.AddMenuEntry(Commands.RemoveSelectedActorsFromSelectedLayer)
58 Вызывает MenuBuilder.EndSection()
60 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, "DeleteLayer", LOCTEXT("DeleteLayer", "Delete Layer"), LOCTEXT("DeleteLayerToolTip", "Removes all actors from the selected layers and then deletes the layers"))
61 Вызывает MenuBuilder.AddMenuEntry(Commands.RequestRenameLayer)
63 Вызывает MenuBuilder.BeginSection("LayersSelection", LOCTEXT("SelectionMenuHeader", "Selection"))
65 Вызывает MenuBuilder.AddMenuEntry(Commands.SelectActors)
66 Вызывает MenuBuilder.AddMenuEntry(Commands.AppendActorsToSelection)
67 Вызывает MenuBuilder.AddMenuEntry(Commands.DeselectActors)
69 Вызывает MenuBuilder.EndSection()
71 Вызывает MenuBuilder.BeginSection("LayersVisibility", LOCTEXT("VisibilityMenuHeader", "Visibility"))
73 Вызывает MenuBuilder.AddMenuEntry(Commands.MakeAllLayersVisible)
75 Вызывает MenuBuilder.EndSection()
78 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-1051867"></a>

## SLayersCommandsMenu::SLATE_BEGIN_ARGS

Source/Editor/Layers/Private/SLayersCommandsMenu.h, строка 18 · function

```
SLayersCommandsMenu::SLATE_BEGIN_ARGS(SLayersCommandsMenu)
```

AST · строки 18–19

```
19 Инициализирует — :_CloseWindowAfterMenuSelection( true )
19 Пустое тело функции.
```

<a id="sym-1051868"></a>

## SLayersCommandsMenu::SLATE_ARGUMENT

Source/Editor/Layers/Private/SLayersCommandsMenu.h, строка 21 · prototype

```
SLayersCommandsMenu::SLATE_ARGUMENT(bool,CloseWindowAfterMenuSelection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1051869"></a>

## SLayersView::SLATE_BEGIN_ARGS

Source/Editor/Layers/Private/SLayersView.h, строка 38 · function

```
SLayersView::SLATE_BEGIN_ARGS(SLayersView)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1051870"></a>

## SLayersView::SLATE_ATTRIBUTE

Source/Editor/Layers/Private/SLayersView.h, строка 39 · function

```
SLayersView::SLATE_ATTRIBUTE(FText,HighlightText)
```

Границы Ctags · строки 39–48

```
46 Пустое тело функции.
```

<a id="sym-1051871"></a>

## SLayersView::~SLayersView

Source/Editor/Layers/Private/SLayersView.h, строка 51 · function

```
SLayersView::~SLayersView()
```

AST · строки 51–56

```
54 Вызывает ViewModel->OnLayersChanged().RemoveAll( this )
55 Вызывает ViewModel->OnSelectionChanged().RemoveAll( this )
```

<a id="sym-1051872"></a>

## SLayersView::Construct

Source/Editor/Layers/Private/SLayersView.h, строка 64 · function

```
void SLayersView::Construct(const FArguments & InArgs,const TSharedRef<FLayerCollectionViewModel> & InViewModel)
```

AST · строки 64–130

```
66 Записывает в ViewModel значение InViewModel
68 Записывает в HighlightText значение InArgs._HighlightText
69 Объявляет — FOnGenerateRow OnGenerateRowDelegate = InArgs._OnGenerateRow;
71 Если ( !OnGenerateRowDelegate.IsBound() )
73   Записывает в OnGenerateRowDelegate значение FOnGenerateRow::CreateSP( this, &SLayersView::OnGenerateRowDefault )
76 Объявляет — TSharedRef< SHeaderRow > HeaderRowWidget = SNew( SHeaderRow ) /** We don't want the normal header to be visible */ .Visibility( EVisibility::Collapsed ) /** Layer visibility column */ +SHeaderRow::Column(LayersView::ColumnID_Visibility) .DefaultLabel(NSLOCTEXT("LayersView", "Visibility", "Visibility")) .FixedWidth(40.0f) /** LayerName label column */ +SHeaderRow::Column(LayersView::ColumnID_LayerLabel) .DefaultLabel(LOCTEXT("Column_LayerNameLabel", "Layer"));
91 Операция — ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .FillHeight( 1.0f ) [ SAssignNew( ListView, SLayersListView ) // Enable multi-select if we're in browsing mode, single-select if we're in picking mode .SelectionMode( ESelectionMode::Multi ) // Point the tree to our array of root-level items. Whenever this changes, we'll call RequestTreeRefresh() .ListItemsSource( &ViewModel->GetLayers() ) // Find out when the user selects something in the tree .OnSelectionChanged( this, &SLayersView::OnSelectionChanged ) // Called when the user double-clicks with LMB on an item in the list .OnMouseButtonDoubleClick( this, &SLayersView::OnListViewMouseButtonDoubleClick ) // Generates the actual widget for a tree item .OnGenerateRow( OnGenerateRowDelegate ) // Use the level viewport context menu as the right click menu for list items .OnContextMenuOpening( InArgs._ConstructContextMenu ) // Header for the tree .HeaderRow( HeaderRowWidget ) // Items scrolled into view .OnItemScrolledIntoView( this, &SLayersView::OnItemScrolledIntoView) // Help text .ToolTipText(LOCTEXT("HelpText", "Drag actors from the outliner or right click to add a new layer.")) ] ]
128 Вызывает ViewModel->OnLayersChanged().AddSP( this, &SLayersView::RequestRefresh )
129 Вызывает ViewModel->OnSelectionChanged().AddSP( this, &SLayersView::UpdateSelection )
```

<a id="sym-1051873"></a>

## SLayersView::RequestRenameOnSelectedLayer

Source/Editor/Layers/Private/SLayersView.h, строка 133 · function

```
void SLayersView::RequestRenameOnSelectedLayer()
```

AST · строки 133–140

```
135 Если (ListView->GetNumItemsSelected() == 1)
137   Записывает в RequestedRenameLayer значение ListView->GetSelectedItems()[0]
138   Вызывает ListView->RequestScrollIntoView(ListView->GetSelectedItems()[0])
```

<a id="sym-1051874"></a>

## SLayersView::SupportsKeyboardFocus

Source/Editor/Layers/Private/SLayersView.h, строка 149 · function

```
bool SLayersView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–152

```
151 Возвращает true
```

<a id="sym-1051875"></a>

## SLayersView::OnKeyDown

Source/Editor/Layers/Private/SLayersView.h, строка 162 · function

```
FReply SLayersView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 162–165

```
164 Возвращает ViewModel->GetCommandList()->ProcessCommandBindings( InKeyEvent ) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1051876"></a>

## SLayersView::OnDragLeave

Source/Editor/Layers/Private/SLayersView.h, строка 172 · function

```
void SLayersView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 172–179

```
174 Объявляет — TSharedPtr< FDecoratedDragDropOp > DragOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
175 Если (DragOp.IsValid())
177   Вызывает DragOp->ResetToDefaultToolTip()
```

<a id="sym-1051877"></a>

## SLayersView::OnDragOver

Source/Editor/Layers/Private/SLayersView.h, строка 189 · function

```
FReply SLayersView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 189–200

```
191 Объявляет — TSharedPtr< FDecoratedDragDropOp > DecoratedDragDropOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
193 Если (DecoratedDragDropOp.IsValid())
195   Вызывает DecoratedDragDropOp->SetToolTip(LOCTEXT("OnDragOver", "Add Actors to New Layer"), FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
199 Возвращает FReply::Unhandled()
```

<a id="sym-1051878"></a>

## SLayersView::OnDrop

Source/Editor/Layers/Private/SLayersView.h, строка 210 · function

```
FReply SLayersView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 210–251

```
212 Объявляет — bool bHandled = false;
213 Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsToDrop;
215 Объявляет — TSharedPtr<FActorDragDropOp> ActorDragOp = nullptr;
216 Объявляет — TSharedPtr<FFolderDragDropOp> FolderDragOp = nullptr;
218 Если (const TSharedPtr<FCompositeDragDropOp> CompositeDragOp = DragDropEvent.GetOperationAs<FCompositeDragDropOp>())
220   Записывает в ActorDragOp значение CompositeDragOp->GetSubOp<FActorDragDropOp>()
221   Записывает в FolderDragOp значение CompositeDragOp->GetSubOp<FFolderDragDropOp>()
223 Иначе
225   Записывает в ActorDragOp значение DragDropEvent.GetOperationAs<FActorDragDropOp>()
226   Записывает в FolderDragOp значение DragDropEvent.GetOperationAs<FFolderDragDropOp>()
229 Если (ActorDragOp.IsValid())
231   Записывает в ActorsToDrop значение ActorDragOp->Actors
232   Записывает в bHandled значение true
235 Если (FolderDragOp.IsValid())
237   Если (UWorld* World = FolderDragOp->World.Get())
239     Вызывает FActorFolders::GetWeakActorsFromFolders(*World, FolderDragOp->Folders, ActorsToDrop, FolderDragOp->RootObject)
241     Записывает в bHandled значение true
245 Если (ActorsToDrop.Num() > 0)
247   Вызывает ViewModel->AddActorsToNewLayer(ActorsToDrop)
250 Возвращает bHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1051879"></a>

## SLayersView::OnDragRow

Source/Editor/Layers/Private/SLayersView.h, строка 253 · function

```
FReply SLayersView::OnDragRow(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 253–273

```
255 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && ViewModel->GetSelectedLayers().Num() > 0)
257   Объявляет — TSharedRef<FLayersDragDropOp> DragDropOp = MakeShared<FLayersDragDropOp>();
259   Перебор — for (TSharedPtr<FLayerViewModel> Layer : ViewModel->GetSelectedLayers())
261     Объявляет — FName LayerName = Layer->GetFName();
262     Если (LayerName != NAME_None)
264       Вызывает DragDropOp->Layers.Add(LayerName)
268   Вызывает DragDropOp->Construct()
269   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
272 Возвращает FReply::Unhandled()
```

<a id="sym-1051880"></a>

## SLayersView::OnGenerateRowDefault

Source/Editor/Layers/Private/SLayersView.h, строка 285 · function

```
TSharedRef<ITableRow> SLayersView::OnGenerateRowDefault(const TSharedPtr<FLayerViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 285–290

```
287 Возвращает SNew( SLayersViewRow, Item.ToSharedRef(), OwnerTable ) .HighlightText( HighlightText ) .OnDragDetected(this, &SLayersView::OnDragRow)
```

<a id="sym-1051881"></a>

## SLayersView::RequestRefresh

Source/Editor/Layers/Private/SLayersView.h, строка 299 · function

```
void SLayersView::RequestRefresh(const ELayersAction::Type Action,const TWeakObjectPtr<ULayer> & ChangedLayer,const FName & ChangedProperty)
```

Передаёт управление ListView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает ListView->RequestListRefresh()
```

<a id="sym-1051882"></a>

## SLayersView::UpdateSelection

Source/Editor/Layers/Private/SLayersView.h, строка 307 · function

```
void SLayersView::UpdateSelection()
```

AST · строки 307–327

```
309 Если ( bUpdatingSelection )
311   Завершает вызов без значения
314 Записывает в bUpdatingSelection значение true
315 Объявляет — const auto& SelectedLayers = ViewModel->GetSelectedLayers();
316 Вызывает ListView->ClearSelection()
317 Цикл — for( auto LayerIter = SelectedLayers.CreateConstIterator(); LayerIter; ++LayerIter )
319   Вызывает ListView->SetItemSelection( *LayerIter, true )
322 Если ( SelectedLayers.Num() == 1 )
324   Вызывает ListView->RequestScrollIntoView( SelectedLayers[ 0 ] )
326 Записывает в bUpdatingSelection значение false
```

<a id="sym-1051883"></a>

## SLayersView::OnSelectionChanged

Source/Editor/Layers/Private/SLayersView.h, строка 335 · function

```
void SLayersView::OnSelectionChanged(const TSharedPtr<FLayerViewModel> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 335–345

```
337 Если ( bUpdatingSelection )
339   Завершает вызов без значения
342 Записывает в bUpdatingSelection значение true
343 Вызывает ViewModel->SetSelectedLayers( ListView->GetSelectedItems() )
344 Записывает в bUpdatingSelection значение false
```

<a id="sym-1051884"></a>

## SLayersView::OnListViewMouseButtonDoubleClick

Source/Editor/Layers/Private/SLayersView.h, строка 352 · function

```
void SLayersView::OnListViewMouseButtonDoubleClick(const TSharedPtr<FLayerViewModel> Item)
```

AST · строки 352–356

```
354 Объявляет — const FLayersViewCommands& Commands = FLayersViewCommands::Get();
355 Вызывает ViewModel->GetCommandList()->TryExecuteAction( Commands.SelectActors.ToSharedRef() )
```

<a id="sym-1051885"></a>

## SLayersView::OnItemScrolledIntoView

Source/Editor/Layers/Private/SLayersView.h, строка 359 · function

```
void SLayersView::OnItemScrolledIntoView(TSharedPtr<FLayerViewModel> LayerItem,const TSharedPtr<ITableRow> & Widget)
```

AST · строки 359–367

```
362 Если (LayerItem == RequestedRenameLayer.Pin())
364   Вызывает LayerItem->BroadcastRenameRequest()
365   Вызывает RequestedRenameLayer.Reset()
```

<a id="sym-1051886"></a>

## SLayersViewRow::Construct

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 18 · function

```
void SLayersViewRow::Construct(const FArguments & InArgs,TSharedRef<FLayerViewModel> InViewModel,TSharedRef<STableViewBase> InOwnerTableView)
```

AST · строки 18–25

```
20 Записывает в ViewModel значение InViewModel
22 Записывает в HighlightText значение InArgs._HighlightText
24 Вызывает SMultiColumnTableRow< TSharedPtr< FLayerViewModel > >::Construct(FSuperRowType::FArguments().OnDragDetected(InArgs._OnDragDetected), InOwnerTableView)
```

<a id="sym-1051887"></a>

## SLayersViewRow::~SLayersViewRow

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 27 · function

```
SLayersViewRow::~SLayersViewRow()
```

AST · строки 27–30

```
29 Вызывает ViewModel->OnRenamedRequest().Remove(EnterEditingModeDelegateHandle)
```

<a id="sym-1051888"></a>

## SLayersViewRow::GenerateWidgetForColumn

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 32 · function

```
TSharedRef<SWidget> SLayersViewRow::GenerateWidgetForColumn(const FName & ColumnID)
```

AST · строки 32–89

```
34 Объявляет — TSharedPtr< SWidget > TableRowContent;
36 Если (ColumnID == LayersView::ColumnID_LayerLabel)
38   Записывает в TableRowContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 1.0f, 3.0f, 1.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Layer.Icon16x"))) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Font(FAppStyle::GetFontStyle("LayersView.LayerNameFont")) .Text(ViewModel.Get(), &FLayerViewModel::GetNameAsText) .ColorAndOpacity(this, &SLayersViewRow::GetColorAndOpacity) .HighlightText(HighlightText) .ToolTipText(LOCTEXT("DoubleClickToolTip", "Double Click to Select All Actors")) .OnVerifyTextChanged(this, &SLayersViewRow::OnRenameLayerTextChanged) .OnTextCommitted(this, &SLayersViewRow::OnRenameLayerTextCommitted) .IsSelected(this, &SLayersViewRow::IsSelectedExclusively) ]
64   Записывает в EnterEditingModeDelegateHandle значение ViewModel->OnRenamedRequest().AddSP(InlineTextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
66 Иначе
66   Если (ColumnID == LayersView::ColumnID_Visibility)
68     Записывает в TableRowContent значение SAssignNew(VisibilityButton, SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SLayersViewRow::OnToggleVisibility) .ToolTipText(LOCTEXT("VisibilityButtonToolTip", "Toggle Layer Visibility")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(this, &SLayersViewRow::GetVisibilityBrushForLayer) ]
83   Иначе
85     Вызывает checkf(false, TEXT("Unknown ColumnID provided to SLayersView"))
88 Возвращает TableRowContent.ToSharedRef()
```

<a id="sym-1051889"></a>

## SLayersViewRow::OnRenameLayerTextCommitted

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 91 · function

```
void SLayersViewRow::OnRenameLayerTextCommitted(const FText & InText,ETextCommit::Type eInCommitType)
```

AST · строки 91–97

```
93 Если (!InText.IsEmpty())
95   Вызывает ViewModel->RenameTo(*InText.ToString())
```

<a id="sym-1051890"></a>

## SLayersViewRow::OnRenameLayerTextChanged

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 99 · function

```
bool SLayersViewRow::OnRenameLayerTextChanged(const FText & NewText,FText & OutErrorMessage)
```

AST · строки 99–109

```
101 Объявляет — FString OutMessage;
102 Если (!ViewModel->CanRenameTo(*NewText.ToString(), OutMessage))
104   Записывает в OutErrorMessage значение FText::FromString(OutMessage)
105   Возвращает false
108 Возвращает true
```

<a id="sym-1051891"></a>

## SLayersViewRow::OnDragLeave

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 111 · function

```
void SLayersViewRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 111–118

```
113 Объявляет — TSharedPtr< FDecoratedDragDropOp > DragOp = DragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
114 Если (DragOp.IsValid())
116   Вызывает DragOp->ResetToDefaultToolTip()
```

<a id="sym-1051892"></a>

## SLayersViewRow::OnDragOver

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 120 · function

```
FReply SLayersViewRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST с фрагментами · строки 120–189

```
122 Объявляет — TArray<TWeakObjectPtr<AActor>> Actors;
123 Объявляет — TSharedPtr<FActorDragDropOp> ActorDragOp = nullptr;
124 Объявляет — TSharedPtr<FFolderDragDropOp> FolderDragOp = nullptr;
126 Если (const TSharedPtr<FCompositeDragDropOp> CompositeDragOp = DragDropEvent.GetOperationAs<FCompositeDragDropOp>())
128   Записывает в ActorDragOp значение CompositeDragOp->GetSubOp<FActorDragDropOp>()
129   Записывает в FolderDragOp значение CompositeDragOp->GetSubOp<FFolderDragDropOp>()
131 Иначе
133   Записывает в ActorDragOp значение DragDropEvent.GetOperationAs<FActorDragDropOp>()
134   Записывает в FolderDragOp значение DragDropEvent.GetOperationAs<FFolderDragDropOp>()
137 Если (ActorDragOp.IsValid() && ActorDragOp->Actors.Num() > 0)
139   Записывает в Actors значение ActorDragOp->Actors
142 Если (FolderDragOp.IsValid())
144   Если (UWorld* World = FolderDragOp->World.Get())
146     Вызывает FActorFolders::GetWeakActorsFromFolders(*World, FolderDragOp->Folders, Actors, FolderDragOp->RootObject)
150 Если (Actors.Num() > 0)
152   Объявляет — bool bCanAssign = false;
153   Объявляет — FText Message;
154   Если (Actors.Num() > 1)
156     Записывает в bCanAssign значение ViewModel->CanAssignActors(Actors, OUT Message)
158   Иначе
160     Записывает в bCanAssign значение ViewModel->CanAssignActor(Actors[0], OUT Message)
163   Если (bCanAssign)
165     Если (ActorDragOp.IsValid())
167       Вызывает ActorDragOp->SetToolTip(Message, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
169     Если (FolderDragOp.IsValid())
171       Вызывает FolderDragOp->SetToolTip(Message, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")))
174   Иначе
176     Если (ActorDragOp.IsValid())
178       Вызывает ActorDragOp->SetToolTip(Message, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
180     Если (FolderDragOp.IsValid())
182       Вызывает FolderDragOp->SetToolTip(Message, FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error")))
185   Возвращает FReply::Handled()
188 Возвращает FReply::Unhandled()
```

<a id="sym-1051893"></a>

## SLayersViewRow::OnDrop

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 191 · function

```
FReply SLayersViewRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 191–232

```
193 Объявляет — bool bHandled = false;
194 Объявляет — TArray<TWeakObjectPtr<AActor>> ActorsToDrop;
196 Если (const TSharedPtr<FActorDragDropOp> ActorDragOp = DragDropEvent.GetOperationAs<FActorDragDropOp>())
198   Записывает в ActorsToDrop значение ActorDragOp->Actors
199   Записывает в bHandled значение true
201 Иначе
201   Если (const TSharedPtr<FFolderDragDropOp> FolderDragOp = DragDropEvent.GetOperationAs<FFolderDragDropOp>())
203     Если (UWorld* World = FolderDragOp->World.Get())
205       Вызывает FActorFolders::GetWeakActorsFromFolders(*World, FolderDragOp->Folders, ActorsToDrop, FolderDragOp->RootObject)
206       Записывает в bHandled значение true
209   Иначе
209     Если (const TSharedPtr<FCompositeDragDropOp> CompositeDragOp = DragDropEvent.GetOperationAs<FCompositeDragDropOp>())
211       Если (const TSharedPtr<FActorDragDropOp> ActorSubOp = CompositeDragOp->GetSubOp<FActorDragDropOp>())
213         Записывает в ActorsToDrop значение ActorSubOp->Actors
214         Записывает в bHandled значение true
216       Если (const TSharedPtr<FFolderDragDropOp> FolderSubOp = CompositeDragOp->GetSubOp<FFolderDragDropOp>())
218         Если (UWorld* World = FolderDragOp->World.Get())
220           Вызывает FActorFolders::GetWeakActorsFromFolders(*World, FolderSubOp->Folders, ActorsToDrop, FolderDragOp->RootObject)
221           Записывает в bHandled значение true
226 Если (ActorsToDrop.Num() > 0)
228   Вызывает ViewModel->AddActors(ActorsToDrop)
231 Возвращает bHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1051894"></a>

## SLayersViewRow::GetColorAndOpacity

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 234 · function

```
FSlateColor SLayersViewRow::GetColorAndOpacity() const
```

AST с фрагментами · строки 234–289

```
236 Если (!FSlateApplication::Get().IsDragDropping())
238   Возвращает FSlateColor::UseForeground()
241 Объявляет — bool bCanAcceptDrop = false;
242 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = FSlateApplication::Get().GetDragDroppingContent();
244 Если (DragDropOp.IsValid() && (DragDropOp->IsOfType<FActorDragDropOp>() || DragDropOp->IsOfType<FFolderDragDropOp>() || DragDropOp->IsOfType<FCompositeDragDropOp>()))
246   Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors;
248   Объявляет — TSharedPtr<FActorDragDropOp> ActorDragOp;
249   Объявляет — TSharedPtr<FFolderDragDropOp> FolderDragOp;
251   Если (DragDropOp->IsOfType<FActorDragDropOp>())
253     Записывает в ActorDragOp значение StaticCastSharedPtr<FActorDragDropOp>(DragDropOp)
255   Иначе
255     Если (DragDropOp->IsOfType<FFolderDragDropOp>())
257       Записывает в FolderDragOp значение StaticCastSharedPtr<FFolderDragDropOp>(DragDropOp)
259     Иначе
259       Если (DragDropOp->IsOfType<FCompositeDragDropOp>())
261         Если (const TSharedPtr<FCompositeDragDropOp> CompositeDrop = StaticCastSharedPtr<FCompositeDragDropOp>(DragDropOp))
263           Записывает в ActorDragOp значение CompositeDrop->GetSubOp<FActorDragDropOp>()
264           Записывает в FolderDragOp значение CompositeDrop->GetSubOp<FFolderDragDropOp>()
268   Если (ActorDragOp.IsValid())
270     Записывает в DraggedActors значение ActorDragOp->Actors
272   Если (FolderDragOp.IsValid())
274     Объявляет — auto World = FolderDragOp->World;
275     Если (UWorld* WorldPtr = World.Get())
277       Вызывает FActorFolders::GetWeakActorsFromFolders(*WorldPtr, FolderDragOp->Folders, DraggedActors, FolderDragOp->RootObject)
281   Если (DraggedActors.Num() > 0)
283     Объявляет — FText Message;
284     Записывает в bCanAcceptDrop значение ViewModel->CanAssignActors(DraggedActors, OUT Message)
288 Возвращает (bCanAcceptDrop) ? FSlateColor::UseForeground() : FLinearColor(0.30f, 0.30f, 0.30f)
```

<a id="sym-1051895"></a>

## SLayersViewRow::GetVisibilityBrushForLayer

Source/Editor/Layers/Private/SLayersViewRow.cpp, строка 291 · function

```
const FSlateBrush * SLayersViewRow::GetVisibilityBrushForLayer() const
```

AST · строки 291–303

```
293 Если (ViewModel->IsVisible())
295   Возвращает IsHovered() ? FAppStyle::GetBrush("Level.VisibleHighlightIcon16x") : FAppStyle::GetBrush("Level.VisibleIcon16x")
298 Иначе
300   Возвращает IsHovered() ? FAppStyle::GetBrush("Level.NotVisibleHighlightIcon16x") : FAppStyle::GetBrush("Level.NotVisibleIcon16x")
```

<a id="sym-1051896"></a>

## SLayersViewRow::SLATE_BEGIN_ARGS

Source/Editor/Layers/Private/SLayersViewRow.h, строка 33 · function

```
SLayersViewRow::SLATE_BEGIN_ARGS(SLayersViewRow)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1051897"></a>

## SLayersViewRow::SLATE_ATTRIBUTE

Source/Editor/Layers/Private/SLayersViewRow.h, строка 34 · prototype

```
SLayersViewRow::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1051898"></a>

## SLayersViewRow::~SLayersViewRow

Source/Editor/Layers/Private/SLayersViewRow.h, строка 47 · prototype

```
SLayersViewRow::~SLayersViewRow()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051887)

<a id="sym-1051899"></a>

## SLayersViewRow::GenerateWidgetForColumn

Source/Editor/Layers/Private/SLayersViewRow.h, строка 58 · prototype

```
TSharedRef<SWidget> SLayersViewRow::GenerateWidgetForColumn(const FName & ColumnID)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051888)

Комментарий исходника

```
Constructs the widget that represents the specified ColumnID for this Row

@param ColumnName    A unique ID for a column in this TableView; see SHeaderRow::FColumn for more info.

@return a widget to represent the contents of a cell in this row of a TableView.
```

<a id="sym-1051900"></a>

## SLayersViewRow::OnRenameLayerTextCommitted

Source/Editor/Layers/Private/SLayersViewRow.h, строка 61 · prototype

```
void SLayersViewRow::OnRenameLayerTextCommitted(const FText & InText,ETextCommit::Type eInCommitType)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051889)

Комментарий исходника

```
Callback when the SInlineEditableTextBlock is committed, to update the name of the layer this row represents.
```

<a id="sym-1051901"></a>

## SLayersViewRow::OnRenameLayerTextChanged

Source/Editor/Layers/Private/SLayersViewRow.h, строка 64 · prototype

```
bool SLayersViewRow::OnRenameLayerTextChanged(const FText & NewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051890)

Комментарий исходника

```
Callback when the SInlineEditableTextBlock is changed, to check for error conditions.
```

<a id="sym-1051902"></a>

## SLayersViewRow::OnDragLeave

Source/Editor/Layers/Private/SLayersViewRow.h, строка 71 · prototype

```
void SLayersViewRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051891)

Комментарий исходника

```
Called during drag and drop when the drag leaves a widget.

@param DragDropEvent   The drag and drop event.
```

<a id="sym-1051903"></a>

## SLayersViewRow::OnDragOver

Source/Editor/Layers/Private/SLayersViewRow.h, строка 81 · prototype

```
FReply SLayersViewRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051892)

Комментарий исходника

```
Called during drag and drop when the the mouse is being dragged over a widget.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-1051904"></a>

## SLayersViewRow::OnDrop

Source/Editor/Layers/Private/SLayersViewRow.h, строка 91 · prototype

```
FReply SLayersViewRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051893)

Комментарий исходника

```
Called when the user is dropping something onto a widget; terminates drag and drop.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-1051905"></a>

## SLayersViewRow::GetColorAndOpacity

Source/Editor/Layers/Private/SLayersViewRow.h, строка 102 · prototype

```
FSlateColor SLayersViewRow::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051894)

Комментарий исходника

```
Returns the Color and Opacity for displaying the bound Layer's Name.
The Color and Opacity changes depending on whether a drag/drop operation is occurring

@return	The SlateColor to render the Layer's name in
```

<a id="sym-1051906"></a>

## SLayersViewRow::OnToggleVisibility

Source/Editor/Layers/Private/SLayersViewRow.h, строка 109 · function

```
FReply SLayersViewRow::OnToggleVisibility()
```

AST · строки 109–113

```
111 Вызывает ViewModel->ToggleVisibility()
112 Возвращает FReply::Handled()
```

<a id="sym-1051907"></a>

## SLayersViewRow::GetVisibilityBrushForLayer

Source/Editor/Layers/Private/SLayersViewRow.h, строка 121 · prototype

```
const FSlateBrush * SLayersViewRow::GetVisibilityBrushForLayer() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051895)

Комментарий исходника

```
Called to get the Slate Image Brush representing the visibility state of
the layer this row widget represents

@return	The SlateBrush representing the layer's visibility state
```

<a id="sym-1051908"></a>

## FSceneOutlinerLayerContentsColumn::FSceneOutlinerLayerContentsColumn

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.cpp, строка 27 · function

```
FSceneOutlinerLayerContentsColumn::FSceneOutlinerLayerContentsColumn(const TSharedRef<FLayerViewModel> & InViewModel)
```

AST · строки 27–31

```
28 Инициализирует — : ViewModel( InViewModel )
29 Пустое тело функции.
```

<a id="sym-1051909"></a>

## FSceneOutlinerLayerContentsColumn::GetID

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.cpp, строка 33 · function

```
FName FSceneOutlinerLayerContentsColumn::GetID()
```

Возвращает результат FName с аргументами  "LayerContents" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FName( "LayerContents" )
```

<a id="sym-1051910"></a>

## FSceneOutlinerLayerContentsColumn::GetColumnID

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.cpp, строка 38 · function

```
FName FSceneOutlinerLayerContentsColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает GetID()
```

<a id="sym-1051911"></a>

## FSceneOutlinerLayerContentsColumn::ConstructHeaderRowColumn

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.cpp, строка 44 · function

```
SHeaderRow::FColumn::FArguments FSceneOutlinerLayerContentsColumn::ConstructHeaderRowColumn()
```

AST · строки 44–51

```
46 Возвращает SHeaderRow::Column( GetColumnID() ) .FillWidth( 2.f ) [ SNew( SSpacer ) ]
```

<a id="sym-1051912"></a>

## FSceneOutlinerLayerContentsColumn::ConstructRowWidget

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.cpp, строка 53 · function

```
const TSharedRef<SWidget> FSceneOutlinerLayerContentsColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 53–70

```
55 Если (FActorTreeItem* ActorItem = TreeItem->CastTo<FActorTreeItem>())
57   Возвращает SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "LayerBrowserButton") .ContentPadding(0) .OnClicked(this, &FSceneOutlinerLayerContentsColumn::OnRemoveFromLayerClicked, ActorItem->Actor) .ToolTipText(LOCTEXT("RemoveFromLayerButtonText", "Remove from Layer")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("LayerBrowser.Actor.RemoveFromLayer"))) ]
69 Возвращает SNullWidget::NullWidget
```

<a id="sym-1051913"></a>

## FSceneOutlinerLayerContentsColumn::OnRemoveFromLayerClicked

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.cpp, строка 72 · function

```
FReply FSceneOutlinerLayerContentsColumn::OnRemoveFromLayerClicked(const TWeakObjectPtr<AActor> Actor)
```

AST · строки 72–76

```
74 Вызывает ViewModel->RemoveActor( Actor )
75 Возвращает FReply::Handled()
```

<a id="sym-1051914"></a>

## FSceneOutlinerLayerContentsColumn::FSceneOutlinerLayerContentsColumn

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.h, строка 30 · prototype

```
FSceneOutlinerLayerContentsColumn::FSceneOutlinerLayerContentsColumn(const TSharedRef<class FLayerViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051908)

Комментарий исходника

```
Constructor
```

<a id="sym-1051915"></a>

## FSceneOutlinerLayerContentsColumn::~FSceneOutlinerLayerContentsColumn

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.h, строка 32 · prototype

```
FSceneOutlinerLayerContentsColumn::~FSceneOutlinerLayerContentsColumn()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1051916"></a>

## FSceneOutlinerLayerContentsColumn::GetID

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.h, строка 34 · prototype

```
FName FSceneOutlinerLayerContentsColumn::GetID()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051909)

<a id="sym-1051917"></a>

## FSceneOutlinerLayerContentsColumn::GetColumnID

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.h, строка 39 · prototype

```
FName FSceneOutlinerLayerContentsColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051910)

<a id="sym-1051918"></a>

## FSceneOutlinerLayerContentsColumn::ConstructHeaderRowColumn

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.h, строка 41 · prototype

```
SHeaderRow::FColumn::FArguments FSceneOutlinerLayerContentsColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051911)

<a id="sym-1051919"></a>

## FSceneOutlinerLayerContentsColumn::ConstructRowWidget

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.h, строка 43 · prototype

```
const TSharedRef<SWidget> FSceneOutlinerLayerContentsColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051912)

<a id="sym-1051920"></a>

## FSceneOutlinerLayerContentsColumn::OnRemoveFromLayerClicked

Source/Editor/Layers/Private/SceneOutlinerLayerContentsColumn.h, строка 49 · prototype

```
FReply FSceneOutlinerLayerContentsColumn::OnRemoveFromLayerClicked(const TWeakObjectPtr<AActor> Actor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051913)

<a id="sym-1051921"></a>

## FLayersDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/Layers/Public/LayersDragDropOp.h, строка 18 · prototype

```
FLayersDragDropOp::DRAG_DROP_OPERATOR_TYPE(FLayersDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1051922"></a>

## FLayersDragDropOp::Construct

Source/Editor/Layers/Public/LayersDragDropOp.h, строка 23 · prototype

```
UE_API void FLayersDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051813)

<a id="sym-1051923"></a>

## FLayersModule::StartupModule

Source/Editor/Layers/Public/LayersModule.h, строка 22 · prototype

```
void FLayersModule::StartupModule()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051815)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1051924"></a>

## FLayersModule::ShutdownModule

Source/Editor/Layers/Public/LayersModule.h, строка 27 · prototype

```
void FLayersModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051816)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1051925"></a>

## FLayersModule::CreateLayerBrowser

Source/Editor/Layers/Public/LayersModule.h, строка 32 · prototype

```
TSharedRef<class SWidget> FLayersModule::CreateLayerBrowser()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051817)

Комментарий исходника

```
Creates a Layer Browser widget
```

<a id="sym-1051926"></a>

## FLayersModule::CreateLayerCloud

Source/Editor/Layers/Public/LayersModule.h, строка 37 · prototype

```
TSharedRef<class SWidget> FLayersModule::CreateLayerCloud(const TArray<TWeakObjectPtr<AActor>> & Actors)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051818)

Комментарий исходника

```
Creates a widget that represents the layers the specified actors share in common as a cloud
```

<a id="sym-1051927"></a>

## FLayersModule::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/Layers/Public/LayersModule.h, строка 40 · prototype

```
FLayersModule::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<FExtender>,FLayersMenuExtender,const TSharedRef<FUICommandList>)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FExtender>,FLayersMenuExtender,const TSharedRef<FUICommandList>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1051928"></a>

## FLayersModule::GetAllLayersMenuExtenders

Source/Editor/Layers/Public/LayersModule.h, строка 41 · function

```
TArray<FLayersMenuExtender> & FLayersModule::GetAllLayersMenuExtenders()
```

Границы Ctags · строки 41–41

```
41 Возвращает LayersMenuExtenders
```

<a id="sym-1051929"></a>

## FActorDetailsSCSEditorUICustomization::NewInstance

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 6 · function

```
TSharedPtr<FActorDetailsSCSEditorUICustomization> FActorDetailsSCSEditorUICustomization::NewInstance()
```

AST · строки 6–9

```
8 Возвращает MakeShared<FActorDetailsSCSEditorUICustomization>(FPrivateToken())
```

<a id="sym-1051930"></a>

## FActorDetailsSCSEditorUICustomization::FActorDetailsSCSEditorUICustomization

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 11 · function

```
FActorDetailsSCSEditorUICustomization::FActorDetailsSCSEditorUICustomization(FPrivateToken)
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1051931"></a>

## FActorDetailsSCSEditorUICustomization::HideComponentsTree

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 15 · function

```
bool FActorDetailsSCSEditorUICustomization::HideComponentsTree(TArrayView<UObject * > Context) const
```

AST · строки 15–26

```
17 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
19   Если (Customization->HideComponentsTree(Context))
21     Возвращает true
25 Возвращает false
```

<a id="sym-1051932"></a>

## FActorDetailsSCSEditorUICustomization::HideComponentsFilterBox

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 28 · function

```
bool FActorDetailsSCSEditorUICustomization::HideComponentsFilterBox(TArrayView<UObject * > Context) const
```

AST · строки 28–39

```
30 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
32   Если (Customization->HideComponentsFilterBox(Context))
34     Возвращает true
38 Возвращает false
```

<a id="sym-1051933"></a>

## FActorDetailsSCSEditorUICustomization::HideAddComponentButton

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 41 · function

```
bool FActorDetailsSCSEditorUICustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

AST · строки 41–52

```
43 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
45   Если (Customization->HideAddComponentButton(Context))
47     Возвращает true
51 Возвращает false
```

<a id="sym-1051934"></a>

## FActorDetailsSCSEditorUICustomization::HideBlueprintButtons

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 54 · function

```
bool FActorDetailsSCSEditorUICustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

AST · строки 54–65

```
56 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
58   Если (Customization->HideBlueprintButtons(Context))
60     Возвращает true
64 Возвращает false
```

<a id="sym-1051935"></a>

## FActorDetailsSCSEditorUICustomization::GetIconBrush

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 67 · function

```
const FSlateBrush * FActorDetailsSCSEditorUICustomization::GetIconBrush(const FSubobjectData & SubobjectData) const
```

AST · строки 67–77

```
69 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
71   Если (const FSlateBrush* IconBrush = Customization->GetIconBrush(SubobjectData))
73     Возвращает IconBrush
76 Возвращает ISCSEditorUICustomization::GetIconBrush(SubobjectData)
```

<a id="sym-1051936"></a>

## FActorDetailsSCSEditorUICustomization::GetControlsWidget

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 79 · function

```
TSharedPtr<SWidget> FActorDetailsSCSEditorUICustomization::GetControlsWidget(TSharedRef<SSubobjectEditor> & SubobjectEditor,const FSubobjectData & SubobjectData) const
```

AST · строки 79–89

```
81 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
83   Если (TSharedPtr<SWidget> ControlsWidget = Customization->GetControlsWidget(SubobjectEditor, SubobjectData))
85     Возвращает ControlsWidget
88 Возвращает ISCSEditorUICustomization::GetControlsWidget(SubobjectEditor, SubobjectData)
```

<a id="sym-1051937"></a>

## FActorDetailsSCSEditorUICustomization::OverrideDesiredVisibility

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 91 · function

```
bool FActorDetailsSCSEditorUICustomization::OverrideDesiredVisibility(const UE::Editor::FSubobjectEditorContext & Context,EVisibility & VisibilityOut) const
```

AST · строки 91–101

```
93 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
95   Если (Customization->OverrideDesiredVisibility(Context, VisibilityOut))
97     Возвращает true
100 Возвращает ISCSEditorUICustomization::OverrideDesiredVisibility(Context, VisibilityOut)
```

<a id="sym-1051938"></a>

## FActorDetailsSCSEditorUICustomization::GetChildActorVisualizationMode

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 103 · function

```
EChildActorComponentTreeViewVisualizationMode FActorDetailsSCSEditorUICustomization::GetChildActorVisualizationMode() const
```

AST · строки 103–115

```
105 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
107   Объявляет — EChildActorComponentTreeViewVisualizationMode VisualizationMode = Customization->GetChildActorVisualizationMode();
108   Если (VisualizationMode != EChildActorComponentTreeViewVisualizationMode::UseDefault)
110     Возвращает VisualizationMode
114 Возвращает EChildActorComponentTreeViewVisualizationMode::UseDefault
```

<a id="sym-1051939"></a>

## FActorDetailsSCSEditorUICustomization::GetComponentTypeFilter

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 117 · function

```
TSubclassOf<UActorComponent> FActorDetailsSCSEditorUICustomization::GetComponentTypeFilter(TArrayView<UObject * > Context) const
```

AST · строки 117–128

```
119 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
121   Если (TSubclassOf<UActorComponent> SubClass = Customization->GetComponentTypeFilter(Context))
123     Возвращает SubClass
127 Возвращает nullptr
```

<a id="sym-1051940"></a>

## FActorDetailsSCSEditorUICustomization::FilterSubobjectData

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 130 · function

```
bool FActorDetailsSCSEditorUICustomization::FilterSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData) const
```

AST · строки 130–138

```
132 Объявляет — bool bChanged = false;
133 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
135   Записывает в bChanged значение Customization->FilterSubobjectData(SubobjectData) || bChanged
137 Возвращает bChanged
```

<a id="sym-1051941"></a>

## FActorDetailsSCSEditorUICustomization::PrePotentialTargetChange

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 140 · function

```
void FActorDetailsSCSEditorUICustomization::PrePotentialTargetChange(SSubobjectEditor & SubobjectEditor)
```

AST · строки 140–146

```
142 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
144   Вызывает Customization->PrePotentialTargetChange(SubobjectEditor)
```

<a id="sym-1051942"></a>

## FActorDetailsSCSEditorUICustomization::SelectDefaultSubobject

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 148 · function

```
bool FActorDetailsSCSEditorUICustomization::SelectDefaultSubobject(SSubobjectEditor & SubobjectEditor)
```

AST · строки 148–158

```
150 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
152   Если (Customization->SelectDefaultSubobject(SubobjectEditor))
154     Возвращает true
157 Возвращает false
```

<a id="sym-1051943"></a>

## FActorDetailsSCSEditorUICustomization::AddCustomization

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 160 · function

```
void FActorDetailsSCSEditorUICustomization::AddCustomization(TSharedPtr<ISCSEditorUICustomization> Customization)
```

Передаёт управление Customizations.AddUnique с аргументами Customization. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает Customizations.AddUnique(Customization)
```

<a id="sym-1051944"></a>

## FActorDetailsSCSEditorUICustomization::RemoveCustomization

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 165 · function

```
void FActorDetailsSCSEditorUICustomization::RemoveCustomization(TSharedPtr<ISCSEditorUICustomization> Customization)
```

Передаёт управление Customizations.Remove с аргументами Customization. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает Customizations.Remove(Customization)
```

<a id="sym-1051945"></a>

## FActorDetailsSCSEditorUICustomization::SupportsTreeViewOverlay

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 170 · function

```
bool FActorDetailsSCSEditorUICustomization::SupportsTreeViewOverlay(const SSubobjectEditor & Editor) const
```

AST · строки 170–180

```
172 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
174   Если (Customization->SupportsTreeViewOverlay(Editor))
176     Возвращает true
179 Возвращает false
```

<a id="sym-1051946"></a>

## FActorDetailsSCSEditorUICustomization::ConstructTreeViewOverlay

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.cpp, строка 182 · function

```
TSharedRef<SWidget> FActorDetailsSCSEditorUICustomization::ConstructTreeViewOverlay(TWeakPtr<SSubobjectEditor> Editor) const
```

AST · строки 182–194

```
184 Перебор — for (const TSharedPtr<ISCSEditorUICustomization>& Customization : Customizations)
186   Объявляет — const TSharedRef<SWidget> Overlay = Customization->ConstructTreeViewOverlay(Editor);
187   Если (Overlay != SNullWidget::NullWidget)
189     Возвращает Overlay
193 Возвращает SNullWidget::NullWidget
```

<a id="sym-1051947"></a>

## FActorDetailsSCSEditorUICustomization::FPrivateToken::FPrivateToken

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 12 · prototype

```
FActorDetailsSCSEditorUICustomization::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1051948"></a>

## FActorDetailsSCSEditorUICustomization::NewInstance

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 14 · prototype

```
TSharedPtr<FActorDetailsSCSEditorUICustomization> FActorDetailsSCSEditorUICustomization::NewInstance()
```

[Разбор связанной реализации](symbols-1052.md#sym-1051929)

<a id="sym-1051949"></a>

## FActorDetailsSCSEditorUICustomization::FActorDetailsSCSEditorUICustomization

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 16 · prototype

```
FActorDetailsSCSEditorUICustomization::FActorDetailsSCSEditorUICustomization(FPrivateToken)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051930)

<a id="sym-1051950"></a>

## FActorDetailsSCSEditorUICustomization::~FActorDetailsSCSEditorUICustomization

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 17 · function

```
FActorDetailsSCSEditorUICustomization::~FActorDetailsSCSEditorUICustomization()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1051951"></a>

## FActorDetailsSCSEditorUICustomization::HideComponentsTree

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 19 · prototype

```
bool FActorDetailsSCSEditorUICustomization::HideComponentsTree(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051931)

<a id="sym-1051952"></a>

## FActorDetailsSCSEditorUICustomization::HideComponentsFilterBox

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 21 · prototype

```
bool FActorDetailsSCSEditorUICustomization::HideComponentsFilterBox(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051932)

<a id="sym-1051953"></a>

## FActorDetailsSCSEditorUICustomization::HideAddComponentButton

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 23 · prototype

```
bool FActorDetailsSCSEditorUICustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051933)

<a id="sym-1051954"></a>

## FActorDetailsSCSEditorUICustomization::HideBlueprintButtons

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 25 · prototype

```
bool FActorDetailsSCSEditorUICustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051934)

<a id="sym-1051955"></a>

## FActorDetailsSCSEditorUICustomization::GetIconBrush

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 27 · prototype

```
const FSlateBrush * FActorDetailsSCSEditorUICustomization::GetIconBrush(const FSubobjectData &) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051935)

<a id="sym-1051956"></a>

## FActorDetailsSCSEditorUICustomization::GetControlsWidget

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 28 · prototype

```
TSharedPtr<SWidget> FActorDetailsSCSEditorUICustomization::GetControlsWidget(TSharedRef<SSubobjectEditor> &,const FSubobjectData &) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051936)

<a id="sym-1051957"></a>

## FActorDetailsSCSEditorUICustomization::OverrideDesiredVisibility

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 29 · prototype

```
bool FActorDetailsSCSEditorUICustomization::OverrideDesiredVisibility(const UE::Editor::FSubobjectEditorContext & Context,EVisibility & VisibilityOut) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051937)

<a id="sym-1051958"></a>

## FActorDetailsSCSEditorUICustomization::GetChildActorVisualizationMode

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 31 · prototype

```
EChildActorComponentTreeViewVisualizationMode FActorDetailsSCSEditorUICustomization::GetChildActorVisualizationMode() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051938)

<a id="sym-1051959"></a>

## FActorDetailsSCSEditorUICustomization::GetComponentTypeFilter

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 33 · prototype

```
TSubclassOf<UActorComponent> FActorDetailsSCSEditorUICustomization::GetComponentTypeFilter(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051939)

<a id="sym-1051960"></a>

## FActorDetailsSCSEditorUICustomization::FilterSubobjectData

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 35 · prototype

```
bool FActorDetailsSCSEditorUICustomization::FilterSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051940)

<a id="sym-1051961"></a>

## FActorDetailsSCSEditorUICustomization::PrePotentialTargetChange

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 37 · prototype

```
void FActorDetailsSCSEditorUICustomization::PrePotentialTargetChange(SSubobjectEditor & SubobjectEditor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051941)

<a id="sym-1051962"></a>

## FActorDetailsSCSEditorUICustomization::SelectDefaultSubobject

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 38 · prototype

```
bool FActorDetailsSCSEditorUICustomization::SelectDefaultSubobject(SSubobjectEditor & SubobjectEditor)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051942)

<a id="sym-1051963"></a>

## FActorDetailsSCSEditorUICustomization::SupportsTreeViewOverlay

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 40 · prototype

```
bool FActorDetailsSCSEditorUICustomization::SupportsTreeViewOverlay(const SSubobjectEditor & Editor) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051945)

<a id="sym-1051964"></a>

## FActorDetailsSCSEditorUICustomization::ConstructTreeViewOverlay

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 41 · prototype

```
TSharedRef<SWidget> FActorDetailsSCSEditorUICustomization::ConstructTreeViewOverlay(TWeakPtr<SSubobjectEditor> Editor) const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051946)

<a id="sym-1051965"></a>

## FActorDetailsSCSEditorUICustomization::AddCustomization

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 43 · prototype

```
void FActorDetailsSCSEditorUICustomization::AddCustomization(TSharedPtr<ISCSEditorUICustomization> Customization)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051943)

<a id="sym-1051966"></a>

## FActorDetailsSCSEditorUICustomization::RemoveCustomization

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 44 · prototype

```
void FActorDetailsSCSEditorUICustomization::RemoveCustomization(TSharedPtr<ISCSEditorUICustomization> Customization)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051944)

<a id="sym-1051967"></a>

## FActorDetailsSCSEditorUICustomization::FActorDetailsSCSEditorUICustomization

Source/Editor/LevelEditor/Private/ActorDetailsSCSEditorUICustomization.h, строка 47 · function

```
FActorDetailsSCSEditorUICustomization::FActorDetailsSCSEditorUICustomization()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1051968"></a>

## SDlgDeltaTransform::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 32 · function

```
SDlgDeltaTransform::SLATE_BEGIN_ARGS(SDlgDeltaTransform)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1051969"></a>

## SDlgDeltaTransform::SLATE_ATTRIBUTE

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 36 · function

```
SDlgDeltaTransform::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

Границы Ctags · строки 36–119

```
44 Записывает в ParentWindow значение InArgs._ParentWindow.Get()
45 Вызывает ParentWindow->SetWidgetToFocusOnActivate(SharedThis(this))
47 Вызывает DeltaTransform.Set(FVector::ZeroVector)
49 Операция — using SVectorEntryBox = SNumericVectorInputBox<FVector::FReal, FVector, 3>;
51 Операция — ChildSlot [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ SNew(SVerticalBox) // Add user input block +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .FillWidth(1) .VAlign( VAlign_Center ) [ SNew( SVectorEntryBox ) .X( this, &SDlgDeltaTransform::GetDeltaX ) .Y( this, &SDlgDeltaTransform::GetDeltaY ) .Z( this, &SDlgDeltaTransform::GetDeltaZ ) .XDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Forward)) .YDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Left)) .ZDisplayName(AxisDisplayInfo::GetAxisToolTip(EAxisList::Up)) .bColorAxisLabels( true ) .Swizzle(AxisDisplayInfo::GetTransformAxisSwizzle()) .AllowSpin( false ) .OnXCommitted( this, &SDlgDeltaTransform::OnSetDelta, 0 ) .OnYCommitted( this, &SDlgDeltaTransform::OnSetDelta, 1 ) .OnZCommitted( this, &SDlgDeltaTransform::OnSetDelta, 2 ) ] ] ] // Add Ok, Ok to all and Cancel buttons. +SVerticalBox::Slot() .AutoHeight() .Padding(5) .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text( NSLOCTEXT("ModalDialogs", "SDlgDeltaTransform_OK", "OK") ) .OnClicked( this, &SDlgDeltaTransform::OnButtonClick, FDlgDeltaTransform::OK ) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text( NSLOCTEXT("ModalDialogs", "SDlgDeltaTransform_Cancel", "Cancel") ) .OnClicked( this, &SDlgDeltaTransform::OnButtonClick, FDlgDeltaTransform::Cancel ) ] ] ] ]
```

<a id="sym-1051970"></a>

## SDlgDeltaTransform::SDlgDeltaTransform

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 121 · function

```
SDlgDeltaTransform::SDlgDeltaTransform()
```

AST · строки 121–124

```
122 Инициализирует — : bUserResponse(FDlgDeltaTransform::Cancel)
123 Пустое тело функции.
```

<a id="sym-1051971"></a>

## SDlgDeltaTransform::GetUserResponse

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 130 · function

```
FDlgDeltaTransform::EResult SDlgDeltaTransform::GetUserResponse() const
```

AST · строки 130–133

```
132 Возвращает bUserResponse
```

<a id="sym-1051972"></a>

## SDlgDeltaTransform::SupportsKeyboardFocus

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 136 · function

```
bool SDlgDeltaTransform::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–139

```
138 Возвращает true
```

<a id="sym-1051973"></a>

## SDlgDeltaTransform::OnKeyDown

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 142 · function

```
FReply SDlgDeltaTransform::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 142–151

```
145 Если ( InKeyEvent.GetKey() == EKeys::Escape )
147   Возвращает OnButtonClick(FDlgDeltaTransform::Cancel)
150 Возвращает FReply::Unhandled()
```

<a id="sym-1051974"></a>

## SDlgDeltaTransform::FOptionalVector::Set

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 160 · function

```
void SDlgDeltaTransform::FOptionalVector::Set(const FVector & InVec)
```

AST · строки 160–165

```
162 Записывает в X значение InVec.X
163 Записывает в Y значение InVec.Y
164 Записывает в Z значение InVec.Z
```

<a id="sym-1051975"></a>

## SDlgDeltaTransform::FOptionalVector::Set

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 170 · function

```
void SDlgDeltaTransform::FOptionalVector::Set(const FRotator & InRot)
```

AST · строки 170–175

```
172 Записывает в X значение InRot.Roll
173 Записывает в Y значение InRot.Pitch
174 Записывает в Z значение InRot.Yaw
```

<a id="sym-1051976"></a>

## SDlgDeltaTransform::FOptionalVector::IsSet

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 178 · function

```
bool SDlgDeltaTransform::FOptionalVector::IsSet() const
```

AST · строки 178–182

```
181 Возвращает X.IsSet() && Y.IsSet() && Z.IsSet()
```

<a id="sym-1051977"></a>

## SDlgDeltaTransform::OnButtonClick

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 194 · function

```
FReply SDlgDeltaTransform::OnButtonClick(FDlgDeltaTransform::EResult ButtonID)
```

AST · строки 194–213

```
196 Вызывает ParentWindow->RequestDestroyWindow()
197 Записывает в bUserResponse значение ButtonID
199 Если (ButtonID == FDlgDeltaTransform::OK)
201   Объявляет — const bool bIsAxisDisplayLeftUpForward = AxisDisplayInfo::GetAxisDisplayCoordinateSystem() == EAxisList::LeftUpForward;
203   Объявляет — const FVector::FReal DeltaX = DeltaTransform.X.GetValue();
204   Объявляет — const FVector::FReal DeltaY = DeltaTransform.Y.GetValue();
205   Объявляет — const FVector::FReal DeltaZ = DeltaTransform.Z.GetValue();
207   Вызывает GUnrealEd->Exec( GEditor->GetEditorWorldContext().World(), *FString::Printf(TEXT("ELEMENT DELTAMOVE X=%.5f Y=%.5f Z=%.5f"), DeltaX, bIsAxisDisplayLeftUpForward ? -DeltaY : DeltaY, DeltaZ) )
212 Возвращает FReply::Handled()
```

<a id="sym-1051978"></a>

## SDlgDeltaTransform::GetDeltaX

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 215 · function

```
TOptional<FVector::FReal> SDlgDeltaTransform::GetDeltaX() const
```

AST · строки 215–218

```
217 Возвращает DeltaTransform.X
```

<a id="sym-1051979"></a>

## SDlgDeltaTransform::GetDeltaY

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 220 · function

```
TOptional<FVector::FReal> SDlgDeltaTransform::GetDeltaY() const
```

AST · строки 220–223

```
222 Возвращает DeltaTransform.Y
```

<a id="sym-1051980"></a>

## SDlgDeltaTransform::GetDeltaZ

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 225 · function

```
TOptional<FVector::FReal> SDlgDeltaTransform::GetDeltaZ() const
```

AST · строки 225–228

```
227 Возвращает DeltaTransform.Z
```

<a id="sym-1051981"></a>

## SDlgDeltaTransform::OnSetDelta

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 230 · function

```
void SDlgDeltaTransform::OnSetDelta(FVector::FReal NewValue,ETextCommit::Type CommitInfo,int32 Axis)
```

AST · строки 230–246

```
232 Выбор ветви — switch (Axis)
234   Ветка 0
235     Записывает в DeltaTransform.X значение NewValue
236     Выходит из ближайшего цикла или switch — break;
237   Ветка 1
238     Записывает в DeltaTransform.Y значение NewValue
239     Выходит из ближайшего цикла или switch — break;
240   Ветка 2
241     Записывает в DeltaTransform.Z значение NewValue
242     Выходит из ближайшего цикла или switch — break;
243   Ветка default
244     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1051982"></a>

## FDlgDeltaTransform::FDlgDeltaTransform

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 262 · function

```
FDlgDeltaTransform::FDlgDeltaTransform()
```

AST · строки 262–276

```
264 Если (FSlateApplication::IsInitialized())
266   Записывает в DeltaTransformWindow значение SNew(SWindow) .Title(LOCTEXT("DeltaTransformDlgTitle", "Delta Transform")) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule( ESizingRule::Autosized )
271   Записывает в DeltaTransformWidget значение SNew(SDlgDeltaTransform) .ParentWindow(DeltaTransformWindow)
274   Вызывает DeltaTransformWindow->SetContent( DeltaTransformWidget.ToSharedRef() )
```

<a id="sym-1051983"></a>

## FDlgDeltaTransform::ShowModal

Source/Editor/LevelEditor/Private/DlgDeltaTransform.cpp, строка 278 · function

```
FDlgDeltaTransform::EResult FDlgDeltaTransform::ShowModal()
```

AST · строки 278–282

```
280 Вызывает GEditor->EditorAddModalWindow(DeltaTransformWindow.ToSharedRef())
281 Возвращает (EResult)DeltaTransformWidget->GetUserResponse()
```

<a id="sym-1051984"></a>

## FActorElementLevelEditorCommonActionsCustomization::IsCopyCapable

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.cpp, строка 12 · function

```
bool FActorElementLevelEditorCommonActionsCustomization::IsCopyCapable() const
```

Возвращает результат TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled()
```

<a id="sym-1051985"></a>

## FActorElementLevelEditorCommonActionsCustomization::CanCopyElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.cpp, строка 17 · function

```
bool FActorElementLevelEditorCommonActionsCustomization::CanCopyElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles)
```

Возвращает результат TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–21

```
20 Возвращает TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled()
```

<a id="sym-1051986"></a>

## FActorElementLevelEditorCommonActionsCustomization::CopyElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.cpp, строка 23 · function

```
void FActorElementLevelEditorCommonActionsCustomization::CopyElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

AST · строки 23–34

```
26 Если (TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled())
28   Вызывает FEditorDelegates::OnEditCopyActorsBegin.Broadcast()
30   Вызывает FTypedElementCommonActionsCustomization::CopyElements(InWorldInterface, InElementHandles, Out)
32   Вызывает FEditorDelegates::OnEditCopyActorsEnd.Broadcast()
```

<a id="sym-1051987"></a>

## FActorElementLevelEditorCommonActionsCustomization::CutElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.cpp, строка 38 · function

```
void FActorElementLevelEditorCommonActionsCustomization::CutElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions,FOutputDevice & Out)
```

AST · строки 38–54

```
42 Если (TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled())
44   Вызывает FEditorDelegates::OnEditCutActorsBegin.Broadcast()
48   Вызывает FTypedElementCommonActionsCustomization::CopyElements(InWorldInterface, InElementHandles, Out)
50   Вызывает DeleteElements(InWorldInterface, InElementHandles, InWorld, InSelectionSet, InDeletionOptions)
52   Вызывает FEditorDelegates::OnEditCutActorsEnd.Broadcast()
```

<a id="sym-1051988"></a>

## FActorElementLevelEditorCommonActionsCustomization::DeleteElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.cpp, строка 56 · function

```
bool FActorElementLevelEditorCommonActionsCustomization::DeleteElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

AST · строки 56–68

```
58 Если (const IToolkitHost* ToolkitHostPtr = GetToolkitHost())
61   Если (ToolkitHostPtr->GetEditorModeManager().ProcessEditDelete())
63     Возвращает true
67 Возвращает FTypedElementCommonActionsCustomization::DeleteElements(InWorldInterface, InElementHandles, InWorld, InSelectionSet, InDeletionOptions)
```

<a id="sym-1051989"></a>

## FActorElementLevelEditorCommonActionsCustomization::DuplicateElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.cpp, строка 70 · function

```
void FActorElementLevelEditorCommonActionsCustomization::DuplicateElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

AST · строки 70–82

```
72 Если (const IToolkitHost* ToolkitHostPtr = GetToolkitHost())
75   Если (ToolkitHostPtr->GetEditorModeManager().ProcessEditDuplicate())
77     Завершает вызов без значения
81 Вызывает FTypedElementCommonActionsCustomization::DuplicateElements(InWorldInterface, InElementHandles, InWorld, InLocationOffset, OutNewElements)
```

<a id="sym-1051990"></a>

## FActorElementLevelEditorCommonActionsCustomization::GetPasteImporter

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.cpp, строка 84 · function

```
TSharedPtr<FWorldElementPasteImporter> FActorElementLevelEditorCommonActionsCustomization::GetPasteImporter(ITypedElementWorldInterface * InWorldInterface,const FTypedElementListConstPtr & InSelectedHandles,UWorld * InWorld)
```

AST · строки 84–92

```
87 Если (TypedElementCommonActionsUtils::IsElementCopyAndPasteEnabled())
89   Возвращает Super::GetPasteImporter(InWorldInterface, InSelectedHandles, InWorld)
91 Возвращает nullptr
```

<a id="sym-1051991"></a>

## FActorElementLevelEditorCommonActionsCustomization::IsCopyCapable

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.h, строка 12 · prototype

```
bool FActorElementLevelEditorCommonActionsCustomization::IsCopyCapable() const
```

[Разбор связанной реализации](symbols-1052.md#sym-1051984)

<a id="sym-1051992"></a>

## FActorElementLevelEditorCommonActionsCustomization::CanCopyElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.h, строка 13 · prototype

```
bool FActorElementLevelEditorCommonActionsCustomization::CanCopyElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051985)

<a id="sym-1051993"></a>

## FActorElementLevelEditorCommonActionsCustomization::CopyElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.h, строка 14 · prototype

```
void FActorElementLevelEditorCommonActionsCustomization::CopyElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051986)

<a id="sym-1051994"></a>

## FActorElementLevelEditorCommonActionsCustomization::CutElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.h, строка 15 · prototype

```
void FActorElementLevelEditorCommonActionsCustomization::CutElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions,FOutputDevice & Out)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051987)

<a id="sym-1051995"></a>

## FActorElementLevelEditorCommonActionsCustomization::DeleteElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.h, строка 18 · prototype

```
bool FActorElementLevelEditorCommonActionsCustomization::DeleteElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,UTypedElementSelectionSet * InSelectionSet,const FTypedElementDeletionOptions & InDeletionOptions)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051988)

<a id="sym-1051996"></a>

## FActorElementLevelEditorCommonActionsCustomization::DuplicateElements

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.h, строка 19 · prototype

```
void FActorElementLevelEditorCommonActionsCustomization::DuplicateElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051989)

<a id="sym-1051997"></a>

## FActorElementLevelEditorCommonActionsCustomization::GetPasteImporter

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorCommonActionsCustomization.h, строка 20 · prototype

```
TSharedPtr<FWorldElementPasteImporter> FActorElementLevelEditorCommonActionsCustomization::GetPasteImporter(ITypedElementWorldInterface * InWorldInterface,const FTypedElementListConstPtr & InSelectedHandles,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1052.md#sym-1051990)

<a id="sym-1051998"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorSelectionCustomization.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorLevelEditorSelection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1051999"></a>

## FActorElementLevelEditorSelectionCustomization::CanSelectElement

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorSelectionCustomization.cpp, строка 23 · function

```
bool FActorElementLevelEditorSelectionCustomization::CanSelectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

Возвращает результат CanSelectActorElement с аргументами InElementSelectionHandle, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает CanSelectActorElement(InElementSelectionHandle, InSelectionOptions)
```

<a id="sym-1052000"></a>

## FActorElementLevelEditorSelectionCustomization::CanDeselectElement

Source/Editor/LevelEditor/Private/Elements/Actor/ActorElementLevelEditorSelectionCustomization.cpp, строка 28 · function

```
bool FActorElementLevelEditorSelectionCustomization::CanDeselectElement(const TTypedElement<ITypedElementSelectionInterface> & InElementSelectionHandle,const FTypedElementSelectionOptions & InSelectionOptions)
```

Возвращает результат CanDeselectActorElement с аргументами InElementSelectionHandle, InSelectionOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает CanDeselectActorElement(InElementSelectionHandle, InSelectionOptions)
```

