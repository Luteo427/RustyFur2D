# Записи 1195001–1196000

[По модулям](README.md) · [Предыдущий том](symbols-1195.md) · [Следующий том](symbols-1197.md)

<a id="sym-1195001"></a>

## LoadInternationalizationConfigArray

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 407 · function

```
TArray<FString> LoadInternationalizationConfigArray(const TCHAR * InKey)
```

AST · строки 407–432

```
409 Вызывает check(GConfig && GConfig->IsReadyForUse())
411 Объявляет — const bool ShouldLoadEditor = GIsEditor;
412 Объявляет — const bool ShouldLoadGame = FApp::IsGame();
414 Объявляет — TArray<FString> FinalArray;
415 Вызывает GConfig->GetArray(TEXT("Internationalization"), InKey, FinalArray, GEngineIni)
417 Если (ShouldLoadEditor)
419   Объявляет — TArray<FString> EditorArray;
420   Вызывает GConfig->GetArray(TEXT("Internationalization"), InKey, EditorArray, GEditorIni)
421   Вызывает FinalArray.Append(MoveTemp(EditorArray))
424 Если (ShouldLoadGame)
426   Объявляет — TArray<FString> GameArray;
427   Вызывает GConfig->GetArray(TEXT("Internationalization"), InKey, GameArray, GGameIni)
428   Вызывает FinalArray.Append(MoveTemp(GameArray))
431 Возвращает FinalArray
```

<a id="sym-1195002"></a>

## FICUInternationalization::ConditionalInitializeCultureMappings

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 434 · function

```
void FICUInternationalization::ConditionalInitializeCultureMappings()
```

AST · строки 434–464

```
436 Если (bHasInitializedCultureMappings || !GConfig || !GConfig->IsReadyForUse())
438   Завершает вызов без значения
441 Записывает в bHasInitializedCultureMappings значение true
443 Объявляет — const TArray<FString> CultureMappingsArray = LoadInternationalizationConfigArray(TEXT("CultureMappings"));
446 Вызывает CultureMappings.Reserve(CultureMappingsArray.Num())
447 Перебор — for (const FString& CultureMappingStr : CultureMappingsArray)
449   Объявляет — FString SourceCulture;
450   Объявляет — FString DestCulture;
451   Если (CultureMappingStr.Split(TEXT(";"), &SourceCulture, &DestCulture, ESearchCase::CaseSensitive))
453     Если (AllAvailableCulturesMap.Contains(DestCulture))
455       Вызывает CultureMappings.Add(MoveTemp(SourceCulture), MoveTemp(DestCulture))
457     Иначе
459       Вызывает UE_LOGF(LogICUInternationalization, Warning, "Culture mapping '%ls' contains an unknown culture and has been ignored.", *CultureMappingStr)
463 Вызывает CultureMappings.Compact()
```

<a id="sym-1195003"></a>

## FICUInternationalization::ConditionalInitializeAllowedCultures

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 466 · function

```
void FICUInternationalization::ConditionalInitializeAllowedCultures()
```

AST · строки 466–480

```
468 Если (bHasInitializedAllowedCultures || !GConfig || !GConfig->IsReadyForUse())
470   Завершает вызов без значения
473 Записывает в bHasInitializedAllowedCultures значение true
475 Объявляет — TSet<FString> AvailableCulturesSet;
476 Вызывает AvailableCulturesSet.Reserve(AllAvailableCulturesMap.Num())
477 Вызывает Algo::Transform(AllAvailableCulturesMap, AvailableCulturesSet, &TTuple<FString, int32>::Key)
479 Записывает в AllowedCulturesFilter значение MakePimpl<FCultureFilter>(&AvailableCulturesSet)
```

<a id="sym-1195004"></a>

## FICUInternationalization::IsCultureRemapped

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 482 · function

```
bool FICUInternationalization::IsCultureRemapped(const FString & Name,FString * OutMappedCulture)
```

AST · строки 482–495

```
485 Вызывает ConditionalInitializeCultureMappings()
488 Объявляет — const FString* const MappedCulture = CultureMappings.Find(Name);
489 Если (MappedCulture && OutMappedCulture)
491   Записывает в *OutMappedCulture значение *MappedCulture
494 Возвращает MappedCulture != nullptr
```

<a id="sym-1195005"></a>

## FICUInternationalization::IsCultureAllowed

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 497 · function

```
bool FICUInternationalization::IsCultureAllowed(const FString & Name)
```

AST · строки 497–503

```
500 Вызывает ConditionalInitializeAllowedCultures()
502 Возвращает AllowedCulturesFilter->IsCultureAllowed(Name)
```

<a id="sym-1195006"></a>

## FICUInternationalization::RefreshCultureDisplayNames

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 505 · function

```
void FICUInternationalization::RefreshCultureDisplayNames(const TArray<FString> & InPrioritizedDisplayCultureNames)
```

AST · строки 505–513

```
508 Объявляет — FScopeLock Lock(&CachedCulturesCS);
509 Перебор — for (const auto& CachedCulturePair : CachedCultures)
511   Вызывает CachedCulturePair.Value->RefreshCultureDisplayNames(InPrioritizedDisplayCultureNames)
```

<a id="sym-1195007"></a>

## FICUInternationalization::RefreshCachedConfigData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 515 · function

```
void FICUInternationalization::RefreshCachedConfigData()
```

AST · строки 515–524

```
517 Записывает в bHasInitializedCultureMappings значение false
518 Вызывает CultureMappings.Reset()
519 Вызывает ConditionalInitializeCultureMappings()
521 Записывает в bHasInitializedAllowedCultures значение false
522 Вызывает AllowedCulturesFilter.Reset()
523 Вызывает ConditionalInitializeAllowedCultures()
```

<a id="sym-1195008"></a>

## FICUInternationalization::HandleLanguageChanged

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 526 · function

```
void FICUInternationalization::HandleLanguageChanged(const FCultureRef InNewLanguage)
```

AST · строки 526–539

```
528 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
529 Вызывает uloc_setDefault(StringCast<char>(*InNewLanguage->GetName()).Get(), &ICUStatus)
531 Записывает в CachedPrioritizedDisplayCultureNames значение InNewLanguage->GetPrioritizedParentCultureNames()
534 Объявляет — FScopeLock Lock(&CachedCulturesCS);
535 Перебор — for (const auto& CachedCulturePair : CachedCultures)
537   Вызывает CachedCulturePair.Value->RefreshCultureDisplayNames(CachedPrioritizedDisplayCultureNames, /*bFullRefresh*/false)
```

<a id="sym-1195009"></a>

## FICUInternationalization::GetCultureNames

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 541 · function

```
void FICUInternationalization::GetCultureNames(TArray<FString> & CultureNames) const
```

AST · строки 541–552

```
543 Вызывает CultureNames.Reset(AllAvailableCultures.Num() + I18N->CustomCultures.Num())
544 Перебор — for (const FICUCultureData& CultureData : AllAvailableCultures)
546   Вызывает CultureNames.Add(CultureData.Name)
548 Перебор — for (const FCultureRef& CustomCulture : I18N->CustomCultures)
550   Вызывает CultureNames.Add(CustomCulture->GetName())
```

<a id="sym-1195010"></a>

## FICUInternationalization::GetPrioritizedCultureNames

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 554 · function

```
TArray<FString> FICUInternationalization::GetPrioritizedCultureNames(const FString & Name)
```

AST · строки 554–657

```
556 Объявляет — auto PopulateCultureData = [&](const FString& InCultureName, FICUCultureData& OutCultureData) -> bool { // First, try and find the data in the map (although it seems that not all data is in here) const int32* CultureDataIndexPtr = AllAvailableCulturesMap.Find(InCultureName); if (CultureDataIndexPtr) { OutCultureData = AllAvailableCultures[*CultureDataIndexPtr]; return true; } // Failing that, try and find the culture directly (this will cause its resource data to be loaded) FCulturePtr Culture = FindOrMakeCanonizedCulture(InCultureName, EAllowDefaultCultureFallback::No); if (Culture.IsValid()) { OutCultureData.Name = Culture->GetName(); OutCultureData.LanguageCode = Culture->GetTwoLetterISOLanguageName(); OutCultureData.ScriptCode = Culture->GetScript(); OutCultureData.CountryCode = Culture->GetRegion(); return true; } return false; };
581 Объявляет — FString GivenCulture = FCultureImplementation::GetCanonicalName(Name, *I18N);
582 Вызывает IsCultureRemapped(Name, &GivenCulture)
584 Объявляет — TArray<FString> PrioritizedCultureNames;
586 Объявляет — FICUCultureData GivenCultureData;
587 Если (PopulateCultureData(GivenCulture, GivenCultureData))
591   Объявляет — TArray<FICUCultureData> ParentCultureData;
592   Если (GivenCultureData.ScriptCode.IsEmpty() && !GivenCultureData.CountryCode.IsEmpty())
594     Объявляет — const TArray<int32>* const CulturesForLanguage = AllAvailableLanguagesToSubCulturesMap.Find(GivenCultureData.LanguageCode);
595     Если (CulturesForLanguage)
597       Перебор — for (const int32 CultureIndex : *CulturesForLanguage)
599         Объявляет — const FICUCultureData& CultureData = AllAvailableCultures[CultureIndex];
600         Если (!CultureData.ScriptCode.IsEmpty() && GivenCultureData.CountryCode == CultureData.CountryCode)
602           Вызывает ParentCultureData.Add(CultureData)
608   Если (ParentCultureData.Num() == 0)
610     Вызывает ParentCultureData.Add(GivenCultureData)
613   Объявляет — TArray<FICUCultureData> PrioritizedCultureData;
615   Вызывает PrioritizedCultureData.Reserve(ParentCultureData.Num() * 3)
616   Перебор — for (const FICUCultureData& CultureData : ParentCultureData)
618     Объявляет — const TArray<FString> PrioritizedParentCultures = FCulture::GetPrioritizedParentCultureNames(CultureData.LanguageCode, CultureData.ScriptCode, CultureData.CountryCode);
619     Перебор — for (const FString& PrioritizedParentCultureName : PrioritizedParentCultures)
621       Объявляет — FICUCultureData PrioritizedParentCultureData;
622       Если (PopulateCultureData(PrioritizedParentCultureName, PrioritizedParentCultureData))
624         Вызывает PrioritizedCultureData.AddUnique(PrioritizedParentCultureData)
631   Объявляет — const bool bPreferTraditionalChinese = GivenCultureData.CountryCode == TEXT("HK") || GivenCultureData.CountryCode == TEXT("MO");
632   Вызывает PrioritizedCultureData.Sort([bPreferTraditionalChinese](const FICUCultureData& DataOne, const FICUCultureData& DataTwo) -> bool { const int32 DataOneSortWeight = (DataOne.CountryCode.IsEmpty() ? 0 : 4) + (DataOne.ScriptCode.IsEmpty() ? 0 : 2) + (bPreferTraditionalChinese && DataOne.ScriptCode == TEXT("Hant") ? 1 : 0); const int32 DataTwoSortWeight = (DataTwo.CountryCode.IsEmpty() ? 0 : 4) + (DataTwo.ScriptCode.IsEmpty() ? 0 : 2) + (bPreferTraditionalChinese && DataTwo.ScriptCode == TEXT("Hant") ? 1 : 0); return DataOneSortWeight >= DataTwoSortWeight; })
639   Вызывает PrioritizedCultureNames.Reserve(PrioritizedCultureData.Num())
640   Перебор — for (const FICUCultureData& CultureData : PrioritizedCultureData)
643     Если (IsCultureAllowed(CultureData.Name))
645       Вызывает PrioritizedCultureNames.Add(CultureData.Name)
651 Если (PrioritizedCultureNames.Num() == 0)
653   Вызывает PrioritizedCultureNames.Add(TEXT("en"))
656 Возвращает PrioritizedCultureNames
```

<a id="sym-1195011"></a>

## FICUInternationalization::GetPrioritizedCultureNames::__anon85a51ee70502

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 557 · function

```
bool FICUInternationalization::GetPrioritizedCultureNames::__anon85a51ee70502(const FString& InCultureName, FICUCultureData& OutCultureData)
```

Лямбда AST · строки 557–578

```
556 Захват лямбды — [&]
559 Объявляет — const int32* CultureDataIndexPtr = AllAvailableCulturesMap.Find(InCultureName);
560 Если (CultureDataIndexPtr)
562   Записывает в OutCultureData значение AllAvailableCultures[*CultureDataIndexPtr]
563   Возвращает true
567 Объявляет — FCulturePtr Culture = FindOrMakeCanonizedCulture(InCultureName, EAllowDefaultCultureFallback::No);
568 Если (Culture.IsValid())
570   Записывает в OutCultureData.Name значение Culture->GetName()
571   Записывает в OutCultureData.LanguageCode значение Culture->GetTwoLetterISOLanguageName()
572   Записывает в OutCultureData.ScriptCode значение Culture->GetScript()
573   Записывает в OutCultureData.CountryCode значение Culture->GetRegion()
574   Возвращает true
577 Возвращает false
```

<a id="sym-1195012"></a>

## FICUInternationalization::GetPrioritizedCultureNames::__anon85a51ee70602

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 633 · function

```
bool FICUInternationalization::GetPrioritizedCultureNames::__anon85a51ee70602(const FICUCultureData& DataOne, const FICUCultureData& DataTwo)
```

Лямбда AST · строки 633–637

```
632 Захват лямбды — [bPreferTraditionalChinese]
634 Объявляет — const int32 DataOneSortWeight = (DataOne.CountryCode.IsEmpty() ? 0 : 4) + (DataOne.ScriptCode.IsEmpty() ? 0 : 2) + (bPreferTraditionalChinese && DataOne.ScriptCode == TEXT("Hant") ? 1 : 0);
635 Объявляет — const int32 DataTwoSortWeight = (DataTwo.CountryCode.IsEmpty() ? 0 : 4) + (DataTwo.ScriptCode.IsEmpty() ? 0 : 2) + (bPreferTraditionalChinese && DataTwo.ScriptCode == TEXT("Hant") ? 1 : 0);
636 Возвращает DataOneSortWeight >= DataTwoSortWeight
```

<a id="sym-1195013"></a>

## FICUInternationalization::GetCulture

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 659 · function

```
FCulturePtr FICUInternationalization::GetCulture(const FString & Name)
```

Возвращает результат FindOrMakeCulture с аргументами Name, EAllowDefaultCultureFallback::No. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает FindOrMakeCulture(Name, EAllowDefaultCultureFallback::No)
```

<a id="sym-1195014"></a>

## FICUInternationalization::FindOrMakeCulture

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 664 · function

```
FCulturePtr FICUInternationalization::FindOrMakeCulture(const FString & Name,const EAllowDefaultCultureFallback AllowDefaultFallback)
```

AST · строки 664–667

```
666 Возвращает FindOrMakeCanonizedCulture(FCultureImplementation::GetCanonicalName(Name, *I18N), AllowDefaultFallback)
```

<a id="sym-1195015"></a>

## FICUInternationalization::FindOrMakeCanonizedCulture

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 669 · function

```
FCulturePtr FICUInternationalization::FindOrMakeCanonizedCulture(const FString & Name,const EAllowDefaultCultureFallback AllowDefaultFallback)
```

AST · строки 669–722

```
671 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FICUInternationalization::FindOrMakeCanonizedCulture)
675 Объявляет — FScopeLock Lock(&CachedCulturesCS);
676 Объявляет — FCultureRef* FoundCulture = CachedCultures.Find(Name);
677 Если (FoundCulture)
679   Возвращает *FoundCulture
684 Объявляет — FCulturePtr NewCulture;
687 Если (FCulturePtr CustomCulture = I18N->GetCustomCulture(Name))
689   Записывает в NewCulture значение CustomCulture
692 Иначе
692   Если (AllAvailableCulturesMap.Contains(Name))
694     Записывает в NewCulture значение FCulture::Create(MakeUnique<FICUCultureImplementation>(Name))
696   Иначе
699     Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
700     Если (UResourceBundle* ICUResourceBundle = ures_open(nullptr, StringCast<char>(*Name).Get(), &ICUStatus))
702       Если (ICUStatus != U_USING_DEFAULT_WARNING || AllowDefaultFallback == EAllowDefaultCultureFallback::Yes)
704         Записывает в NewCulture значение FCulture::Create(MakeUnique<FICUCultureImplementation>(Name))
706       Вызывает ures_close(ICUResourceBundle)
710 Если (NewCulture.IsValid())
713   Вызывает NewCulture->RefreshCultureDisplayNames(CachedPrioritizedDisplayCultureNames, /*bFullRefresh*/false)
716   Объявляет — FScopeLock Lock(&CachedCulturesCS);
717   Вызывает CachedCultures.Add(Name, NewCulture.ToSharedRef())
721 Возвращает NewCulture
```

<a id="sym-1195016"></a>

## FICUInternationalization::InitializeTimeZone

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 724 · function

```
void FICUInternationalization::InitializeTimeZone()
```

AST · строки 724–735

```
726 Объявляет — const FString TimeZoneId = FPlatformMisc::GetTimeZoneId();
728 Объявляет — icu::TimeZone* ICUDefaultTz = TimeZoneId.IsEmpty() ? icu::TimeZone::createDefault() : icu::TimeZone::createTimeZone(ICUUtilities::ConvertString(TimeZoneId));
729 Вызывает icu::TimeZone::adoptDefault(ICUDefaultTz)
731 Объявляет — const int32 DefaultTzOffsetMinutes = ICUDefaultTz->getRawOffset() / 60000;
732 Объявляет — const int32 RawOffsetHours = DefaultTzOffsetMinutes / 60;
733 Объявляет — const int32 RawOffsetMinutes = DefaultTzOffsetMinutes % 60;
734 Вызывает UE_LOGF(LogICUInternationalization, Log, "ICU TimeZone Detection - Raw Offset: %+d:%02d, Platform Override: '%ls'", RawOffsetHours, RawOffsetMinutes, *TimeZoneId)
```

<a id="sym-1195017"></a>

## FICUInternationalization::InitializeInvariantGregorianCalendar

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 737 · function

```
void FICUInternationalization::InitializeInvariantGregorianCalendar()
```

AST · строки 737–745

```
739 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
740 Записывает в InvariantGregorianCalendar значение MakeUnique<icu::GregorianCalendar>(ICUStatus)
741 Если (InvariantGregorianCalendar)
743   Вызывает InvariantGregorianCalendar->setTimeZone(icu::TimeZone::getUnknown())
```

<a id="sym-1195018"></a>

## FICUInternationalization::UEDateTimeToICUDate

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 747 · function

```
UDate FICUInternationalization::UEDateTimeToICUDate(const FDateTime & DateTime)
```

AST · строки 747–779

```
749 Объявляет — UDate ICUDate = 0;
751 Если (InvariantGregorianCalendar)
756   Объявляет — int32 Year, Month, Day;
757   Вызывает DateTime.GetDate(Year, Month, Day)
758   Объявляет — const int32 Hour = DateTime.GetHour();
759   Объявляет — const int32 Minute = DateTime.GetMinute();
760   Объявляет — const int32 Second = DateTime.GetSecond();
763   Объявляет — FScopeLock Lock(&InvariantGregorianCalendarCS);
765   Вызывает InvariantGregorianCalendar->set(Year, Month - 1, Day, Hour, Minute, Second)
767   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
768   Записывает в ICUDate значение InvariantGregorianCalendar->getTime(ICUStatus)
771 Иначе
774   Объявляет — const int64 UnixTimestamp = DateTime.ToUnixTimestamp();
775   Записывает в ICUDate значение static_cast<UDate>(static_cast<double>(UnixTimestamp) * U_MILLIS_PER_SECOND)
778 Возвращает ICUDate
```

<a id="sym-1195019"></a>

## FICUInternationalization::OpenDataFile

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 792 · function

```
UBool FICUInternationalization::OpenDataFile(const void * InContext,void ** OutFileContext,void ** OutContents,const char * InPath,int32_t * OutLength)
```

AST · строки 792–878

```
797 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/ICU"))
799 Объявляет — FICUInternationalization* This = (FICUInternationalization*)InContext;
800 Вызывает check(This)
802 Объявляет — FString PathStr = StringCast<TCHAR>(InPath).Get();
803 Вызывает FPaths::NormalizeFilename(PathStr)
806 Объявляет — const bool bIsWithinDataDirectory = PathStr.StartsWith(This->ICUDataDirectory);
807 Если (!bIsWithinDataDirectory)
809   Записывает в *OutFileContext значение nullptr
810   Записывает в *OutContents значение nullptr
811   Возвращает false
814 Объявляет — FScopeLock Lock(&This->PathToCachedFileDataMapCS);
815 Объявляет — FICUCachedFileData* CachedFileData = This->PathToCachedFileDataMap.Find(PathStr);
818 Если (!CachedFileData)
820   Ветка препроцессора — #if !UE_BUILD_SHIPPING
821     Объявляет — FScopedLoadingState ScopedLoadingState(*PathStr);
825   Объявляет — FArchive* FileAr = IFileManager::Get().CreateFileReader(*PathStr);
826   Если (FileAr)
828     Объявляет — const int64 FileSize = FileAr->TotalSize();
831     Записывает в CachedFileData значение &This->PathToCachedFileDataMap.Emplace(PathStr, FICUCachedFileData(FileSize))
834     Вызывает FileAr->Serialize(CachedFileData->Buffer, FileSize)
835     Операция — delete FileAr
838     Ветка препроцессора — #if STATS
839       Обновляет DataFileBytesInUseCount операцией += с FMemory::GetAllocSize(CachedFileData->Buffer)
840       Если (FThreadStats::IsThreadingReady() && CachedDataFileBytesInUseCount != DataFileBytesInUseCount)
842         Вызывает SET_MEMORY_STAT(STAT_MemoryICUDataFileAllocationSize, DataFileBytesInUseCount)
843         Записывает в CachedDataFileBytesInUseCount значение DataFileBytesInUseCount
846     Обновляет This->TotalCachedFileDataBytes операцией += с FileSize
847     Вызывает UE_LOGF(LogICUInternationalization, Verbose, "Loaded: %ls (%.1f KB, %d files cached, %.1f KB total)", *PathStr, static_cast<double>(FileSize) / 1024.0, This->PathToCachedFileDataMap.Num(), static_cast<double>(This->TotalCachedFileDataBytes) / 1024.0)
852 Если (CachedFileData)
855   Операция — ++CachedFileData->ReferenceCount
858   Записывает в *OutFileContext значение new FString(PathStr)
861   Записывает в *OutContents значение CachedFileData->Buffer
863   Ветка препроцессора — #if WITH_ICU_V78
868     Вызывает checkf(OutLength, TEXT("uprv_mapFileFromCallback must always pass a non-null OutLength — contract of UE Patch 2 to ICU 78 (umapfile.cpp)"))
869     Записывает в *OutLength значение CachedFileData->FileSize
872   Возвращает true
875 Записывает в *OutFileContext значение nullptr
876 Записывает в *OutContents значение nullptr
877 Возвращает false
```

<a id="sym-1195020"></a>

## FICUInternationalization::CloseDataFile

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 880 · function

```
void FICUInternationalization::CloseDataFile(const void * InContext,void * const InFileContext,void * const InContents)
```

AST · строки 880–927

```
882 Объявляет — FICUInternationalization* This = (FICUInternationalization*)InContext;
883 Вызывает check(This)
886 Если (!InFileContext)
888   Завершает вызов без значения
892 Объявляет — FString* const Path = reinterpret_cast<FString*>(InFileContext);
893 Вызывает check(Path)
896 Объявляет — FScopeLock Lock(&This->PathToCachedFileDataMapCS);
897 Объявляет — FICUCachedFileData* const CachedFileData = This->PathToCachedFileDataMap.Find(*Path);
898 Вызывает check(CachedFileData)
899 Вызывает check(CachedFileData->Buffer == InContents)
902 Операция — --(CachedFileData->ReferenceCount)
905 Если (CachedFileData->ReferenceCount == 0)
908   Ветка препроцессора — #if STATS
909     Обновляет DataFileBytesInUseCount операцией -= с FMemory::GetAllocSize(CachedFileData->Buffer)
910     Если (FThreadStats::IsThreadingReady() && CachedDataFileBytesInUseCount != DataFileBytesInUseCount)
912       Вызывает SET_MEMORY_STAT(STAT_MemoryICUDataFileAllocationSize, DataFileBytesInUseCount)
913       Записывает в CachedDataFileBytesInUseCount значение DataFileBytesInUseCount
917   Обновляет This->TotalCachedFileDataBytes операцией -= с CachedFileData->FileSize
918   Вызывает UE_LOGF(LogICUInternationalization, Verbose, "Unloaded: %ls (%.1f KB, %d files remain, %.1f KB total)", **Path, CachedFileData->FileSize / 1024.0, This->PathToCachedFileDataMap.Num() - 1, static_cast<double>(This->TotalCachedFileDataBytes) / 1024.0)
922   Вызывает This->PathToCachedFileDataMap.Remove(*Path)
926 Операция — delete Path
```

<a id="sym-1195021"></a>

## FICUInternationalization::FICUCachedFileData::FICUCachedFileData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 929 · function

```
FICUInternationalization::FICUCachedFileData::FICUCachedFileData(const int64 InFileSize)
```

Границы Ctags · строки 929–935

```
934 Вызывает checkf(InFileSize <= static_cast<int64>(TNumericLimits<int32>::Max()), TEXT("ICU data file exceeds int32 capacity: %lld bytes"), InFileSize)
```

<a id="sym-1195022"></a>

## FICUInternationalization::FICUCachedFileData::FICUCachedFileData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 937 · function

```
FICUInternationalization::FICUCachedFileData::FICUCachedFileData(FICUCachedFileData && Source)
```

Границы Ctags · строки 937–945

```
942 Записывает в Source.ReferenceCount значение 0
943 Записывает в Source.FileSize значение 0
944 Записывает в Source.Buffer значение nullptr
```

<a id="sym-1195023"></a>

## FICUInternationalization::FICUCachedFileData::~FICUCachedFileData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.cpp, строка 947 · function

```
FICUInternationalization::FICUCachedFileData::~FICUCachedFileData()
```

Границы Ctags · строки 947–956

```
949 Если (Buffer)
954   Вызывает FICUOverrides::Free(nullptr, Buffer)
```

<a id="sym-1195024"></a>

## FICUInternationalization::FICUInternationalization

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 34 · prototype

```
FICUInternationalization::FICUInternationalization(FInternationalization * const I18N)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194992)

<a id="sym-1195025"></a>

## FICUInternationalization::Initialize

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 36 · prototype

```
bool FICUInternationalization::Initialize()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194993)

<a id="sym-1195026"></a>

## FICUInternationalization::Terminate

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 37 · prototype

```
void FICUInternationalization::Terminate()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194995)

<a id="sym-1195027"></a>

## FICUInternationalization::LoadAllCultureData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 39 · prototype

```
void FICUInternationalization::LoadAllCultureData()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194998)

<a id="sym-1195028"></a>

## FICUInternationalization::IsCultureRemapped

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 41 · prototype

```
bool FICUInternationalization::IsCultureRemapped(const FString & Name,FString * OutMappedCulture)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195004)

<a id="sym-1195029"></a>

## FICUInternationalization::IsCultureAllowed

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 42 · prototype

```
bool FICUInternationalization::IsCultureAllowed(const FString & Name)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195005)

<a id="sym-1195030"></a>

## FICUInternationalization::RefreshCultureDisplayNames

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 44 · prototype

```
void FICUInternationalization::RefreshCultureDisplayNames(const TArray<FString> & InPrioritizedDisplayCultureNames)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195006)

<a id="sym-1195031"></a>

## FICUInternationalization::RefreshCachedConfigData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 45 · prototype

```
void FICUInternationalization::RefreshCachedConfigData()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195007)

<a id="sym-1195032"></a>

## FICUInternationalization::HandleLanguageChanged

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 47 · prototype

```
void FICUInternationalization::HandleLanguageChanged(const FCultureRef InNewLanguage)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195008)

<a id="sym-1195033"></a>

## FICUInternationalization::GetCultureNames

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 48 · prototype

```
void FICUInternationalization::GetCultureNames(TArray<FString> & CultureNames) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195009)

<a id="sym-1195034"></a>

## FICUInternationalization::GetPrioritizedCultureNames

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 49 · prototype

```
TArray<FString> FICUInternationalization::GetPrioritizedCultureNames(const FString & Name)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195010)

<a id="sym-1195035"></a>

## FICUInternationalization::GetCulture

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 50 · prototype

```
FCulturePtr FICUInternationalization::GetCulture(const FString & Name)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195013)

<a id="sym-1195036"></a>

## FICUInternationalization::UEDateTimeToICUDate

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 52 · prototype

```
UDate FICUInternationalization::UEDateTimeToICUDate(const FDateTime & DateTime)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195018)

<a id="sym-1195037"></a>

## FICUInternationalization::LoadDLLs

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 56 · prototype

```
void FICUInternationalization::LoadDLLs()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194996)

<a id="sym-1195038"></a>

## FICUInternationalization::UnloadDLLs

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 57 · prototype

```
void FICUInternationalization::UnloadDLLs()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194997)

<a id="sym-1195039"></a>

## FICUInternationalization::InitializeAvailableCultures

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 60 · prototype

```
void FICUInternationalization::InitializeAvailableCultures()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194999)

<a id="sym-1195040"></a>

## FICUInternationalization::ConditionalInitializeCultureMappings

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 61 · prototype

```
void FICUInternationalization::ConditionalInitializeCultureMappings()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195002)

<a id="sym-1195041"></a>

## FICUInternationalization::ConditionalInitializeAllowedCultures

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 62 · prototype

```
void FICUInternationalization::ConditionalInitializeAllowedCultures()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195003)

<a id="sym-1195042"></a>

## FICUInternationalization::FindOrMakeCulture

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 65 · prototype

```
FCulturePtr FICUInternationalization::FindOrMakeCulture(const FString & Name,const EAllowDefaultCultureFallback AllowDefaultFallback)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195014)

<a id="sym-1195043"></a>

## FICUInternationalization::FindOrMakeCanonizedCulture

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 66 · prototype

```
FCulturePtr FICUInternationalization::FindOrMakeCanonizedCulture(const FString & Name,const EAllowDefaultCultureFallback AllowDefaultFallback)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195015)

<a id="sym-1195044"></a>

## FICUInternationalization::InitializeTimeZone

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 68 · prototype

```
void FICUInternationalization::InitializeTimeZone()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195016)

<a id="sym-1195045"></a>

## FICUInternationalization::InitializeInvariantGregorianCalendar

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 69 · prototype

```
void FICUInternationalization::InitializeInvariantGregorianCalendar()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195017)

<a id="sym-1195046"></a>

## FICUInternationalization::FICUCultureData::operator ==

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 79 · function

```
bool FICUInternationalization::FICUCultureData::operator ==(const FICUCultureData & Other) const
```

Результат определяет оператор == для левого операнда Name и правого операнда Other.Name.

AST · строки 79–82

```
81 Возвращает Name == Other.Name
```

<a id="sym-1195047"></a>

## FICUInternationalization::FICUCultureData::operator !=

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 84 · function

```
bool FICUInternationalization::FICUCultureData::operator !=(const FICUCultureData & Other) const
```

Результат определяет оператор != для левого операнда Name и правого операнда Other.Name.

AST · строки 84–87

```
86 Возвращает Name != Other.Name
```

<a id="sym-1195048"></a>

## FICUInternationalization::OpenDataFile

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 115 · prototype

```
UBool FICUInternationalization::OpenDataFile(const void * InContext,void ** OutFileContext,void ** OutContents,const char * InPath,int32_t * OutLength)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195019)

<a id="sym-1195049"></a>

## FICUInternationalization::OpenDataFile

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 117 · prototype

```
UBool FICUInternationalization::OpenDataFile(const void * InContext,void ** OutFileContext,void ** OutContents,const char * InPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1195050"></a>

## FICUInternationalization::CloseDataFile

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 119 · prototype

```
void FICUInternationalization::CloseDataFile(const void * InContext,void * const InFileContext,void * const InContents)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195020)

<a id="sym-1195051"></a>

## FICUInternationalization::FICUCachedFileData::FICUCachedFileData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 124 · prototype

```
FICUInternationalization::FICUCachedFileData::FICUCachedFileData(const int64 FileSize)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195021)

<a id="sym-1195052"></a>

## FICUInternationalization::FICUCachedFileData::FICUCachedFileData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 125 · prototype

```
FICUInternationalization::FICUCachedFileData::FICUCachedFileData(FICUCachedFileData && Source)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195022)

<a id="sym-1195053"></a>

## FICUInternationalization::FICUCachedFileData::~FICUCachedFileData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 126 · prototype

```
FICUInternationalization::FICUCachedFileData::~FICUCachedFileData()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195023)

<a id="sym-1195054"></a>

## FICUInternationalization::FICUCachedFileData::FICUCachedFileData

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 128 · prototype

```
FICUInternationalization::FICUCachedFileData::FICUCachedFileData(const FICUCachedFileData &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1195055"></a>

## FICUInternationalization::FICUCachedFileData::operator =

Source/Runtime/Core/Private/Internationalization/ICUInternationalization.h, строка 129 · prototype

```
FICUCachedFileData & FICUInternationalization::FICUCachedFileData::operator =(const FICUCachedFileData &)
```

Явное объявление · строки 129–129

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1195056"></a>

## GetHangulTextWrappingMethod

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 31 · function

```
EHangulTextWrappingMethod GetHangulTextWrappingMethod()
```

AST · строки 31–39

```
33 Объявляет — const int32 HangulTextWrappingMethodAsInt = CVarHangulTextWrappingMethod.AsVariable()->GetInt();
34 Если (HangulTextWrappingMethodAsInt >= static_cast<int32>(EHangulTextWrappingMethod::PerSyllable) && HangulTextWrappingMethodAsInt <= static_cast<int32>(EHangulTextWrappingMethod::PerWord))
36   Возвращает static_cast<EHangulTextWrappingMethod>(HangulTextWrappingMethodAsInt)
38 Возвращает EHangulTextWrappingMethod::PerWord
```

<a id="sym-1195057"></a>

## IsHangul

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 41 · function

```
bool IsHangul(const UChar32 InChar)
```

AST · строки 41–44

```
43 Возвращает InChar >= 0xAC00 && InChar <= 0xD7A3
```

<a id="sym-1195058"></a>

## FICULineBreakIterator::FICULineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 49 · prototype

```
FICULineBreakIterator::FICULineBreakIterator()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195072)

<a id="sym-1195059"></a>

## FICULineBreakIterator::~FICULineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 50 · prototype

```
FICULineBreakIterator::~FICULineBreakIterator()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195073)

<a id="sym-1195060"></a>

## FICULineBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 52 · prototype

```
void FICULineBreakIterator::SetString(FString && InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195074)

<a id="sym-1195061"></a>

## FICULineBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 53 · prototype

```
void FICULineBreakIterator::SetStringRef(FStringView InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195075)

<a id="sym-1195062"></a>

## FICULineBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 55 · prototype

```
int32 FICULineBreakIterator::GetCurrentPosition() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195076)

<a id="sym-1195063"></a>

## FICULineBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 57 · prototype

```
int32 FICULineBreakIterator::ResetToBeginning()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195077)

<a id="sym-1195064"></a>

## FICULineBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 58 · prototype

```
int32 FICULineBreakIterator::ResetToEnd()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195078)

<a id="sym-1195065"></a>

## FICULineBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 60 · prototype

```
int32 FICULineBreakIterator::MoveToPrevious()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195079)

<a id="sym-1195066"></a>

## FICULineBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 61 · prototype

```
int32 FICULineBreakIterator::MoveToNext()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195080)

<a id="sym-1195067"></a>

## FICULineBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 62 · prototype

```
int32 FICULineBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195081)

<a id="sym-1195068"></a>

## FICULineBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 63 · prototype

```
int32 FICULineBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195082)

<a id="sym-1195069"></a>

## FICULineBreakIterator::MoveToPreviousImpl

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 66 · prototype

```
int32 FICULineBreakIterator::MoveToPreviousImpl()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195083)

<a id="sym-1195070"></a>

## FICULineBreakIterator::MoveToNextImpl

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 67 · prototype

```
int32 FICULineBreakIterator::MoveToNextImpl()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195084)

<a id="sym-1195071"></a>

## FICULineBreakIterator::GetInternalLineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 69 · prototype

```
TSharedRef<icu::BreakIterator> FICULineBreakIterator::GetInternalLineBreakIterator() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195085)

<a id="sym-1195072"></a>

## FICULineBreakIterator::FICULineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 76 · function

```
FICULineBreakIterator::FICULineBreakIterator()
```

AST · строки 76–80

```
77 Инициализирует — : ICULineBreakIteratorHandle(FICUBreakIteratorManager::Get().CreateLineBreakIterator()) , CurrentPosition(0)
79 Пустое тело функции.
```

<a id="sym-1195073"></a>

## FICULineBreakIterator::~FICULineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 82 · function

```
FICULineBreakIterator::~FICULineBreakIterator()
```

AST · строки 82–89

```
84 Если (FICUBreakIteratorManager::IsInitialized())
87   Вызывает FICUBreakIteratorManager::Get().DestroyIterator(ICULineBreakIteratorHandle)
```

<a id="sym-1195074"></a>

## FICULineBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 91 · function

```
void FICULineBreakIterator::SetString(FString && InString)
```

AST · строки 91–95

```
93 Вызывает GetInternalLineBreakIterator()->adoptText(new FICUTextCharacterIterator(MoveTemp(InString)))
94 Вызывает ResetToBeginning()
```

<a id="sym-1195075"></a>

## FICULineBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 97 · function

```
void FICULineBreakIterator::SetStringRef(FStringView InString)
```

AST · строки 97–101

```
99 Вызывает GetInternalLineBreakIterator()->adoptText(new FICUTextCharacterIterator(InString))
100 Вызывает ResetToBeginning()
```

<a id="sym-1195076"></a>

## FICULineBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 103 · function

```
int32 FICULineBreakIterator::GetCurrentPosition() const
```

AST · строки 103–106

```
105 Возвращает CurrentPosition
```

<a id="sym-1195077"></a>

## FICULineBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 108 · function

```
int32 FICULineBreakIterator::ResetToBeginning()
```

AST · строки 108–114

```
110 Объявляет — TSharedRef<icu::BreakIterator> LineBrkIt = GetInternalLineBreakIterator();
111 Записывает в CurrentPosition значение LineBrkIt->first()
112 Записывает в CurrentPosition значение static_cast<FICUTextCharacterIterator&>(LineBrkIt->getText()).InternalIndexToSourceIndex(CurrentPosition)
113 Возвращает CurrentPosition
```

<a id="sym-1195078"></a>

## FICULineBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 116 · function

```
int32 FICULineBreakIterator::ResetToEnd()
```

AST · строки 116–122

```
118 Объявляет — TSharedRef<icu::BreakIterator> LineBrkIt = GetInternalLineBreakIterator();
119 Записывает в CurrentPosition значение LineBrkIt->last()
120 Записывает в CurrentPosition значение static_cast<FICUTextCharacterIterator&>(LineBrkIt->getText()).InternalIndexToSourceIndex(CurrentPosition)
121 Возвращает CurrentPosition
```

<a id="sym-1195079"></a>

## FICULineBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 124 · function

```
int32 FICULineBreakIterator::MoveToPrevious()
```

Возвращает результат MoveToPreviousImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает MoveToPreviousImpl()
```

<a id="sym-1195080"></a>

## FICULineBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 129 · function

```
int32 FICULineBreakIterator::MoveToNext()
```

Возвращает результат MoveToNextImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает MoveToNextImpl()
```

<a id="sym-1195081"></a>

## FICULineBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 134 · function

```
int32 FICULineBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

AST · строки 134–138

```
136 Записывает в CurrentPosition значение InIndex
137 Возвращает MoveToPreviousImpl()
```

<a id="sym-1195082"></a>

## FICULineBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 140 · function

```
int32 FICULineBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

AST · строки 140–144

```
142 Записывает в CurrentPosition значение InIndex
143 Возвращает MoveToNextImpl()
```

<a id="sym-1195083"></a>

## FICULineBreakIterator::MoveToPreviousImpl

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 146 · function

```
int32 FICULineBreakIterator::MoveToPreviousImpl()
```

AST · строки 146–173

```
148 Объявляет — TSharedRef<icu::BreakIterator> LineBrkIt = GetInternalLineBreakIterator();
149 Объявляет — FICUTextCharacterIterator& CharIt = static_cast<FICUTextCharacterIterator&>(LineBrkIt->getText());
151 Объявляет — int32 InternalPosition = CharIt.SourceIndexToInternalIndex(CurrentPosition);
155 Если (GetHangulTextWrappingMethod() == EHangulTextWrappingMethod::PerWord)
157   Вызывает CharIt.setIndex32(InternalPosition)
159   Если (IsHangul(CharIt.current32()))
162     Цикл с условием — while (CharIt.hasPrevious() && IsHangul(CharIt.previous32()))
164       Записывает в InternalPosition значение CharIt.getIndex()
169 Записывает в InternalPosition значение LineBrkIt->preceding(InternalPosition)
170 Записывает в CurrentPosition значение CharIt.InternalIndexToSourceIndex(InternalPosition)
172 Возвращает CurrentPosition
```

<a id="sym-1195084"></a>

## FICULineBreakIterator::MoveToNextImpl

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 175 · function

```
int32 FICULineBreakIterator::MoveToNextImpl()
```

AST · строки 175–202

```
177 Объявляет — TSharedRef<icu::BreakIterator> LineBrkIt = GetInternalLineBreakIterator();
178 Объявляет — FICUTextCharacterIterator& CharIt = static_cast<FICUTextCharacterIterator&>(LineBrkIt->getText());
180 Объявляет — int32 InternalPosition = CharIt.SourceIndexToInternalIndex(CurrentPosition);
184 Если (GetHangulTextWrappingMethod() == EHangulTextWrappingMethod::PerWord)
186   Вызывает CharIt.setIndex32(InternalPosition)
188   Если (IsHangul(CharIt.current32()))
191     Цикл с условием — while (CharIt.hasNext() && IsHangul(CharIt.next32()))
193       Записывает в InternalPosition значение CharIt.getIndex()
198 Записывает в InternalPosition значение LineBrkIt->following(InternalPosition)
199 Записывает в CurrentPosition значение CharIt.InternalIndexToSourceIndex(InternalPosition)
201 Возвращает CurrentPosition
```

<a id="sym-1195085"></a>

## FICULineBreakIterator::GetInternalLineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 204 · function

```
TSharedRef<icu::BreakIterator> FICULineBreakIterator::GetInternalLineBreakIterator() const
```

AST · строки 204–207

```
206 Возвращает ICULineBreakIteratorHandle.Pin().ToSharedRef()
```

<a id="sym-1195086"></a>

## FBreakIterator::CreateLineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 209 · function

```
TSharedRef<IBreakIterator> FBreakIterator::CreateLineBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 209–212

```
211 Возвращает MakeShareable(new FICULineBreakIterator())
```

<a id="sym-1195087"></a>

## FBreakIterator::GetLineBreakIterator

Source/Runtime/Core/Private/Internationalization/ICULineBreakIterator.cpp, строка 215 · function

```
TSharedRef<IBreakIterator> FBreakIterator::GetLineBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 215–225

```
217 Объявляет — static thread_local TSharedPtr<IBreakIterator> CachedLineBreakIterator;
218 Если (!CachedLineBreakIterator.IsValid())
220   Записывает в CachedLineBreakIterator значение MakeShareable(new FICULineBreakIterator())
223 Вызывает check(CachedLineBreakIterator.IsValid())
224 Возвращает CachedLineBreakIterator.ToSharedRef()
```

<a id="sym-1195088"></a>

## FRegexPatternImplementation::GetICURegexFlags

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 13 · function

```
uint32_t FRegexPatternImplementation::GetICURegexFlags(ERegexPatternFlags Flags)
```

AST · строки 13–22

```
15 Объявляет — uint32_t OutFlags = 0;
16 Если (EnumHasAnyFlags(Flags, ERegexPatternFlags::CaseInsensitive))
18   Обновляет OutFlags операцией |= с UREGEX_CASE_INSENSITIVE
21 Возвращает OutFlags
```

<a id="sym-1195089"></a>

## FRegexPatternImplementation::FRegexPatternImplementation

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 24 · function

```
FRegexPatternImplementation::FRegexPatternImplementation(const FString & SourceString,ERegexPatternFlags Flags)
```

AST · строки 24–27

```
25 Инициализирует — : ICURegexPattern(FICURegexManager::Get().CreateRegexPattern(SourceString, GetICURegexFlags(Flags)))
26 Пустое тело функции.
```

<a id="sym-1195090"></a>

## FRegexPatternImplementation::~FRegexPatternImplementation

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 29 · function

```
FRegexPatternImplementation::~FRegexPatternImplementation()
```

AST · строки 29–35

```
31 Если (FICURegexManager::IsInitialized())
33   Вызывает FICURegexManager::Get().DestroyRegexPattern(ICURegexPattern)
```

<a id="sym-1195091"></a>

## FRegexPatternImplementation::GetInternalRegexPattern

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 37 · function

```
TSharedPtr<const icu::RegexPattern> FRegexPatternImplementation::GetInternalRegexPattern() const
```

Возвращает результат ICURegexPattern.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает ICURegexPattern.Pin()
```

<a id="sym-1195092"></a>

## FRegexMatcherImplementation::FRegexMatcherImplementation

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 50 · function

```
FRegexMatcherImplementation::FRegexMatcherImplementation(const FRegexPatternImplementation & Pattern,const FString & InputString)
```

AST · строки 50–55

```
51 Инициализирует — : ICUString(ICUUtilities::ConvertString(InputString)) , ICURegexMatcher(FICURegexManager::Get().CreateRegexMatcher(Pattern.GetInternalRegexPattern().Get(), &ICUString)) , OriginalString(InputString)
54 Пустое тело функции.
```

<a id="sym-1195093"></a>

## FRegexMatcherImplementation::~FRegexMatcherImplementation

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 57 · function

```
FRegexMatcherImplementation::~FRegexMatcherImplementation()
```

AST · строки 57–63

```
59 Если (FICURegexManager::IsInitialized())
61   Вызывает FICURegexManager::Get().DestroyRegexMatcher(ICURegexMatcher)
```

<a id="sym-1195094"></a>

## FRegexMatcherImplementation::GetInternalRegexMatcher

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 65 · function

```
TSharedPtr<icu::RegexMatcher> FRegexMatcherImplementation::GetInternalRegexMatcher() const
```

Возвращает результат ICURegexMatcher.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает ICURegexMatcher.Pin()
```

<a id="sym-1195095"></a>

## FRegexMatcherImplementation::GetInternalString

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 70 · function

```
const FString & FRegexMatcherImplementation::GetInternalString() const
```

Границы Ctags · строки 70–73

```
72 Возвращает OriginalString
```

<a id="sym-1195096"></a>

## FICURegexManager::Create

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 84 · function

```
void FICURegexManager::Create()
```

AST · строки 84–88

```
86 Вызывает check(!Singleton)
87 Записывает в Singleton значение new FICURegexManager()
```

<a id="sym-1195097"></a>

## FICURegexManager::Destroy

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 90 · function

```
void FICURegexManager::Destroy()
```

AST · строки 90–95

```
92 Вызывает check(Singleton)
93 Операция — delete Singleton
94 Записывает в Singleton значение nullptr
```

<a id="sym-1195098"></a>

## FICURegexManager::IsInitialized

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 97 · function

```
bool FICURegexManager::IsInitialized()
```

Результат определяет оператор != для левого операнда Singleton и правого операнда nullptr.

AST · строки 97–100

```
99 Возвращает Singleton != nullptr
```

<a id="sym-1195099"></a>

## FICURegexManager::Get

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 102 · function

```
FICURegexManager & FICURegexManager::Get()
```

Границы Ctags · строки 102–106

```
104 Вызывает check(Singleton)
105 Возвращает *Singleton
```

<a id="sym-1195100"></a>

## FICURegexManager::CreateRegexPattern

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 108 · function

```
TWeakPtr<const icu::RegexPattern> FICURegexManager::CreateRegexPattern(const FString & InSourceString,uint32_t InICURegexFlags)
```

AST · строки 108–123

```
110 Объявляет — icu::UnicodeString ICUSourceString;
111 Вызывает ICUUtilities::ConvertString(InSourceString, ICUSourceString)
113 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
114 Объявляет — TSharedPtr<const icu::RegexPattern> ICURegexPattern = MakeShareable(icu::RegexPattern::compile(ICUSourceString, InICURegexFlags, ICUStatus));
116 Если (ICURegexPattern.IsValid())
118   Объявляет — FScopeLock ScopeLock(&AllocatedRegexPatternsCS);
119   Вызывает AllocatedRegexPatterns.Add(ICURegexPattern)
122 Возвращает ICURegexPattern
```

<a id="sym-1195101"></a>

## FICURegexManager::DestroyRegexPattern

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 125 · function

```
void FICURegexManager::DestroyRegexPattern(TWeakPtr<const icu::RegexPattern> & InICURegexPattern)
```

AST · строки 125–134

```
127 Объявляет — TSharedPtr<const icu::RegexPattern> ICURegexPattern = InICURegexPattern.Pin();
128 Если (ICURegexPattern.IsValid())
130   Объявляет — FScopeLock ScopeLock(&AllocatedRegexPatternsCS);
131   Вызывает AllocatedRegexPatterns.Remove(ICURegexPattern)
133 Вызывает InICURegexPattern.Reset()
```

<a id="sym-1195102"></a>

## FICURegexManager::CreateRegexMatcher

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 136 · function

```
TWeakPtr<icu::RegexMatcher> FICURegexManager::CreateRegexMatcher(const icu::RegexPattern * InPattern,const icu::UnicodeString * InInputString)
```

AST · строки 136–153

```
138 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher;
140 Если (InPattern && InInputString)
142   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
143   Записывает в ICURegexMatcher значение MakeShareable(InPattern->matcher(*InInputString, ICUStatus))
146 Если (ICURegexMatcher.IsValid())
148   Объявляет — FScopeLock ScopeLock(&AllocatedRegexMatchersCS);
149   Вызывает AllocatedRegexMatchers.Add(ICURegexMatcher)
152 Возвращает ICURegexMatcher
```

<a id="sym-1195103"></a>

## FICURegexManager::DestroyRegexMatcher

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 155 · function

```
void FICURegexManager::DestroyRegexMatcher(TWeakPtr<icu::RegexMatcher> & InICURegexMatcher)
```

AST · строки 155–164

```
157 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = InICURegexMatcher.Pin();
158 Если (ICURegexMatcher.IsValid())
160   Объявляет — FScopeLock ScopeLock(&AllocatedRegexMatchersCS);
161   Вызывает AllocatedRegexMatchers.Remove(ICURegexMatcher)
163 Вызывает InICURegexMatcher.Reset()
```

<a id="sym-1195104"></a>

## FRegexPattern::FRegexPattern

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 167 · function

```
FRegexPattern::FRegexPattern(const FString & SourceString,ERegexPatternFlags Flags)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 167–170

```
168 Инициализирует — : Implementation(MakeShared<FRegexPatternImplementation>(SourceString, Flags))
169 Пустое тело функции.
```

<a id="sym-1195105"></a>

## FRegexMatcher::FRegexMatcher

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 173 · function

```
FRegexMatcher::FRegexMatcher(const FRegexPattern & SourcePattern,const FString & InputString)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 173–177

```
174 Инициализирует — : Pattern(SourcePattern) , Implementation(MakeShared<FRegexMatcherImplementation>(Pattern.Implementation.Get(), InputString))
176 Пустое тело функции.
```

<a id="sym-1195106"></a>

## FRegexMatcher::FRegexMatcher

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 179 · function

```
FRegexMatcher::FRegexMatcher(FRegexPattern && SourcePattern,const FString & InputString)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 179–183

```
180 Инициализирует — : Pattern(MoveTemp(SourcePattern)) , Implementation(MakeShared<FRegexMatcherImplementation>(Pattern.Implementation.Get(), InputString))
182 Пустое тело функции.
```

<a id="sym-1195107"></a>

## FRegexMatcher::FindNext

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 185 · function

```
bool FRegexMatcher::FindNext()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 185–189

```
187 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
188 Возвращает ICURegexMatcher.IsValid() && ICURegexMatcher->find() != 0
```

<a id="sym-1195108"></a>

## FRegexMatcher::ReplaceFirst

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 191 · function

```
FString FRegexMatcher::ReplaceFirst(FStringView Replacement)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 191–203

```
193 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
194 Если (ICURegexMatcher.IsValid())
196   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
197   Объявляет — icu::UnicodeString ReplacementString = ICUUtilities::ConvertString(Replacement);
198   Объявляет — icu::UnicodeString Result = ICURegexMatcher->replaceFirst(ReplacementString, ICUStatus);
199   Возвращает ICUUtilities::ConvertString(Result)
202 Возвращает FString(Replacement)
```

<a id="sym-1195109"></a>

## FRegexMatcher::ReplaceAll

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 205 · function

```
FString FRegexMatcher::ReplaceAll(FStringView Replacement)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 205–217

```
207 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
208 Если (ICURegexMatcher.IsValid())
210   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
211   Объявляет — icu::UnicodeString ReplacementString = ICUUtilities::ConvertString(Replacement);
212   Объявляет — icu::UnicodeString Result = ICURegexMatcher->replaceAll(ReplacementString, ICUStatus);
213   Возвращает ICUUtilities::ConvertString(Result)
216 Возвращает FString(Replacement)
```

<a id="sym-1195110"></a>

## FRegexMatcher::GetMatchBeginning

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 219 · function

```
int32 FRegexMatcher::GetMatchBeginning()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 219–224

```
221 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
222 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
223 Возвращает ICURegexMatcher.IsValid() ? ICURegexMatcher->start(ICUStatus) : INDEX_NONE
```

<a id="sym-1195111"></a>

## FRegexMatcher::GetMatchEnding

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 226 · function

```
int32 FRegexMatcher::GetMatchEnding()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 226–231

```
228 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
229 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
230 Возвращает ICURegexMatcher.IsValid() ? ICURegexMatcher->end(ICUStatus) : INDEX_NONE
```

<a id="sym-1195112"></a>

## FRegexMatcher::GetCaptureGroupBeginning

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 233 · function

```
int32 FRegexMatcher::GetCaptureGroupBeginning(const int32 Index)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 233–238

```
235 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
236 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
237 Возвращает ICURegexMatcher.IsValid() ? ICURegexMatcher->start(Index, ICUStatus) : INDEX_NONE
```

<a id="sym-1195113"></a>

## FRegexMatcher::GetCaptureGroupEnding

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 240 · function

```
int32 FRegexMatcher::GetCaptureGroupEnding(const int32 Index)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 240–245

```
242 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
243 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
244 Возвращает ICURegexMatcher.IsValid() ? ICURegexMatcher->end(Index, ICUStatus) : INDEX_NONE
```

<a id="sym-1195114"></a>

## FRegexMatcher::GetCaptureGroup

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 247 · function

```
FString FRegexMatcher::GetCaptureGroup(const int32 Index)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 247–264

```
249 Объявляет — int32 CaptureGroupBeginning = 0;
250 Объявляет — int32 CaptureGroupEnding = 0;
252 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
253 Если (ICURegexMatcher.IsValid())
255   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
256   Записывает в CaptureGroupBeginning значение ICURegexMatcher->start(Index, ICUStatus)
257   Записывает в CaptureGroupEnding значение ICURegexMatcher->end(Index, ICUStatus)
260 Записывает в CaptureGroupBeginning значение FMath::Max(0, CaptureGroupBeginning)
261 Записывает в CaptureGroupEnding значение FMath::Max(CaptureGroupBeginning, CaptureGroupEnding)
263 Возвращает Implementation->GetInternalString().Mid(CaptureGroupBeginning, CaptureGroupEnding - CaptureGroupBeginning)
```

<a id="sym-1195115"></a>

## FRegexMatcher::GetBeginLimit

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 266 · function

```
int32 FRegexMatcher::GetBeginLimit()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 266–270

```
268 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
269 Возвращает ICURegexMatcher.IsValid() ? ICURegexMatcher->regionStart() : INDEX_NONE
```

<a id="sym-1195116"></a>

## FRegexMatcher::GetEndLimit

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 272 · function

```
int32 FRegexMatcher::GetEndLimit()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 272–276

```
274 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
275 Возвращает ICURegexMatcher.IsValid() ? ICURegexMatcher->regionEnd() : INDEX_NONE
```

<a id="sym-1195117"></a>

## FRegexMatcher::SetLimits

Source/Runtime/Core/Private/Internationalization/ICURegex.cpp, строка 278 · function

```
void FRegexMatcher::SetLimits(const int32 BeginIndex,const int32 EndIndex)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 278–286

```
280 Объявляет — TSharedPtr<icu::RegexMatcher> ICURegexMatcher = Implementation->GetInternalRegexMatcher();
281 Если (ICURegexMatcher.IsValid())
283   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
284   Вызывает ICURegexMatcher->region(BeginIndex, EndIndex, ICUStatus)
```

<a id="sym-1195118"></a>

## FICURegexManager::Create

Source/Runtime/Core/Private/Internationalization/ICURegex.h, строка 21 · prototype

```
void FICURegexManager::Create()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195096)

<a id="sym-1195119"></a>

## FICURegexManager::Destroy

Source/Runtime/Core/Private/Internationalization/ICURegex.h, строка 22 · prototype

```
void FICURegexManager::Destroy()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195097)

<a id="sym-1195120"></a>

## FICURegexManager::IsInitialized

Source/Runtime/Core/Private/Internationalization/ICURegex.h, строка 23 · prototype

```
bool FICURegexManager::IsInitialized()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195098)

<a id="sym-1195121"></a>

## FICURegexManager::Get

Source/Runtime/Core/Private/Internationalization/ICURegex.h, строка 24 · prototype

```
FICURegexManager & FICURegexManager::Get()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195099)

<a id="sym-1195122"></a>

## FICURegexManager::CreateRegexPattern

Source/Runtime/Core/Private/Internationalization/ICURegex.h, строка 26 · prototype

```
TWeakPtr<const icu::RegexPattern> FICURegexManager::CreateRegexPattern(const FString & InSourceString,uint32_t InICURegexFlags)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195100)

<a id="sym-1195123"></a>

## FICURegexManager::DestroyRegexPattern

Source/Runtime/Core/Private/Internationalization/ICURegex.h, строка 27 · prototype

```
void FICURegexManager::DestroyRegexPattern(TWeakPtr<const icu::RegexPattern> & InICURegexPattern)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195101)

<a id="sym-1195124"></a>

## FICURegexManager::CreateRegexMatcher

Source/Runtime/Core/Private/Internationalization/ICURegex.h, строка 29 · prototype

```
TWeakPtr<icu::RegexMatcher> FICURegexManager::CreateRegexMatcher(const icu::RegexPattern * InPattern,const icu::UnicodeString * InInputString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195102)

<a id="sym-1195125"></a>

## FICURegexManager::DestroyRegexMatcher

Source/Runtime/Core/Private/Internationalization/ICURegex.h, строка 30 · prototype

```
void FICURegexManager::DestroyRegexMatcher(TWeakPtr<icu::RegexMatcher> & InICURegexMatcher)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195103)

<a id="sym-1195126"></a>

## FTextChronoFormatter::AsDate

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 31 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FString FTextChronoFormatter::AsDate(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle,const FString & TimeZone,const FCulture & TargetCulture)
```

AST · строки 31–42

```
33 Объявляет — FInternationalization& I18N = FInternationalization::Get();
34 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
35 Объявляет — const UDate ICUDate = I18N.Implementation->UEDateTimeToICUDate(DateTime);
37 Объявляет — const TSharedRef<const icu::DateFormat, ESPMode::ThreadSafe> ICUDateFormat( TargetCulture.Implementation->GetDateFormatter(DateStyle, TimeZone) );
38 Объявляет — icu::UnicodeString FormattedString;
39 Вызывает ICUDateFormat->format(ICUDate, FormattedString)
41 Возвращает ICUUtilities::ConvertString(FormattedString)
```

<a id="sym-1195127"></a>

## FTextChronoFormatter::AsTime

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 44 · function

```
FString FTextChronoFormatter::AsTime(const FDateTime & DateTime,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone,const FCulture & TargetCulture)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 44–55

```
46 Объявляет — FInternationalization& I18N = FInternationalization::Get();
47 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
48 Объявляет — const UDate ICUDate = I18N.Implementation->UEDateTimeToICUDate(DateTime);
50 Объявляет — const TSharedRef<const icu::DateFormat, ESPMode::ThreadSafe> ICUDateFormat( TargetCulture.Implementation->GetTimeFormatter(TimeStyle, TimeZone) );
51 Объявляет — icu::UnicodeString FormattedString;
52 Вызывает ICUDateFormat->format(ICUDate, FormattedString)
54 Возвращает ICUUtilities::ConvertString(FormattedString)
```

<a id="sym-1195128"></a>

## FTextChronoFormatter::AsDateTime

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 57 · function

```
FString FTextChronoFormatter::AsDateTime(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone,const FCulture & TargetCulture)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 57–68

```
59 Объявляет — FInternationalization& I18N = FInternationalization::Get();
60 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
61 Объявляет — const UDate ICUDate = I18N.Implementation->UEDateTimeToICUDate(DateTime);
63 Объявляет — const TSharedRef<const icu::DateFormat, ESPMode::ThreadSafe> ICUDateFormat( TargetCulture.Implementation->GetDateTimeFormatter(DateStyle, TimeStyle, TimeZone) );
64 Объявляет — icu::UnicodeString FormattedString;
65 Вызывает ICUDateFormat->format(ICUDate, FormattedString)
67 Возвращает ICUUtilities::ConvertString(FormattedString)
```

<a id="sym-1195129"></a>

## FTextChronoFormatter::AsDateTime

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 70 · function

```
FString FTextChronoFormatter::AsDateTime(const FDateTime & DateTime,const FString & CustomPattern,const FString & TimeZone,const FCulture & TargetCulture)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 70–81

```
72 Объявляет — FInternationalization& I18N = FInternationalization::Get();
73 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
74 Объявляет — const UDate ICUDate = I18N.Implementation->UEDateTimeToICUDate(DateTime);
76 Объявляет — const TSharedRef<const icu::DateFormat, ESPMode::ThreadSafe> ICUDateFormat(TargetCulture.Implementation->GetDateTimeFormatter(CustomPattern, TimeZone));
77 Объявляет — icu::UnicodeString FormattedString;
78 Вызывает ICUDateFormat->format(ICUDate, FormattedString)
80 Возвращает ICUUtilities::ConvertString(FormattedString)
```

<a id="sym-1195130"></a>

## FTextTransformer::ToLower

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 83 · function

```
FString FTextTransformer::ToLower(const FString & InStr)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 83–95

```
85 Объявляет — FInternationalization& I18N = FInternationalization::Get();
86 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
91 Возвращает AutoRTFM::Open([&] { return ICUUtilities::ConvertString(ICUUtilities::ConvertString(InStr).toLower()); })
```

<a id="sym-1195131"></a>

## FTextTransformer::ToLower::__anonb955eab60102

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 92 · function

```
FTextTransformer::ToLower::__anonb955eab60102
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [&]
93 Возвращает ICUUtilities::ConvertString(ICUUtilities::ConvertString(InStr).toLower())
```

<a id="sym-1195132"></a>

## FTextTransformer::ToUpper

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 97 · function

```
FString FTextTransformer::ToUpper(const FString & InStr)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 97–109

```
99 Объявляет — FInternationalization& I18N = FInternationalization::Get();
100 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
105 Возвращает AutoRTFM::Open([&] { return ICUUtilities::ConvertString(ICUUtilities::ConvertString(InStr).toUpper()); })
```

<a id="sym-1195133"></a>

## FTextTransformer::ToUpper::__anonb955eab60202

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 106 · function

```
FTextTransformer::ToUpper::__anonb955eab60202
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [&]
107 Возвращает ICUUtilities::ConvertString(ICUUtilities::ConvertString(InStr).toUpper())
```

<a id="sym-1195134"></a>

## FTextChar::IsAlpha

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 111 · function

```
bool FTextChar::IsAlpha(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 111–114

```
113 Возвращает u_isalpha(Codepoint) != 0
```

<a id="sym-1195135"></a>

## FTextChar::IsGraph

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 116 · function

```
bool FTextChar::IsGraph(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 116–119

```
118 Возвращает u_isgraph(Codepoint) != 0
```

<a id="sym-1195136"></a>

## FTextChar::IsPrint

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 121 · function

```
bool FTextChar::IsPrint(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 121–124

```
123 Возвращает u_isprint(Codepoint) != 0
```

<a id="sym-1195137"></a>

## FTextChar::IsPunct

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 126 · function

```
bool FTextChar::IsPunct(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 126–129

```
128 Возвращает u_ispunct(Codepoint) != 0
```

<a id="sym-1195138"></a>

## FTextChar::IsAlnum

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 131 · function

```
bool FTextChar::IsAlnum(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 131–134

```
133 Возвращает u_isalnum(Codepoint) != 0
```

<a id="sym-1195139"></a>

## FTextChar::IsDigit

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 136 · function

```
bool FTextChar::IsDigit(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 136–139

```
138 Возвращает u_isdigit(Codepoint) != 0
```

<a id="sym-1195140"></a>

## FTextChar::IsHexDigit

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 141 · function

```
bool FTextChar::IsHexDigit(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 141–144

```
143 Возвращает u_isxdigit(Codepoint) != 0
```

<a id="sym-1195141"></a>

## FTextChar::IsControl

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 146 · function

```
bool FTextChar::IsControl(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 146–149

```
148 Возвращает u_iscntrl(Codepoint) != 0
```

<a id="sym-1195142"></a>

## FTextChar::IsWhitespace

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 151 · function

```
bool FTextChar::IsWhitespace(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 151–154

```
153 Возвращает u_isWhitespace(Codepoint) != 0
```

<a id="sym-1195143"></a>

## FTextChar::IsUpper

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 156 · function

```
bool FTextChar::IsUpper(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 156–159

```
158 Возвращает u_isupper(Codepoint) != 0
```

<a id="sym-1195144"></a>

## FTextChar::IsLower

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 161 · function

```
bool FTextChar::IsLower(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 161–164

```
163 Возвращает u_islower(Codepoint) != 0
```

<a id="sym-1195145"></a>

## FTextChar::ToLower

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 166 · function

```
UTF32CHAR FTextChar::ToLower(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

Возвращает результат u_tolower с аргументами Codepoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает u_tolower(Codepoint)
```

<a id="sym-1195146"></a>

## FTextChar::ToUpper

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 171 · function

```
UTF32CHAR FTextChar::ToUpper(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

Возвращает результат u_toupper с аргументами Codepoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает u_toupper(Codepoint)
```

<a id="sym-1195147"></a>

## FTextComparison::CompareTo

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 176 · function

```
int32 FTextComparison::CompareTo(const FString & A,const FString & B,const ETextComparisonLevel::Type ComparisonLevel)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 176–196

```
178 Объявляет — const TSharedRef<const icu::Collator, ESPMode::ThreadSafe> Collator( FInternationalization::Get().GetCurrentLanguage()->Implementation->GetCollator(ComparisonLevel) );
181 Объявляет — FStringView AView = A;
182 Объявляет — UCharIterator ADisplayStringICUIterator;
183 Объявляет — FICUTextCharacterIterator ADisplayStringIterator(AView);
184 Вызывает uiter_setCharacterIterator(&ADisplayStringICUIterator, &ADisplayStringIterator)
187 Объявляет — FStringView BView = B;
188 Объявляет — UCharIterator BDisplayStringICUIterator;
189 Объявляет — FICUTextCharacterIterator BDisplayStringIterator(BView);
190 Вызывает uiter_setCharacterIterator(&BDisplayStringICUIterator, &BDisplayStringIterator)
192 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
193 Объявляет — const UCollationResult Result = Collator->compare(ADisplayStringICUIterator, BDisplayStringICUIterator, ICUStatus);
195 Возвращает Result
```

<a id="sym-1195148"></a>

## FTextComparison::CompareToCaseIgnored

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 198 · function

```
int32 FTextComparison::CompareToCaseIgnored(const FString & A,const FString & B)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

Возвращает результат CompareTo с аргументами A, B, ETextComparisonLevel::Secondary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает CompareTo(A, B, ETextComparisonLevel::Secondary)
```

<a id="sym-1195149"></a>

## FTextComparison::EqualTo

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 203 · function

```
bool FTextComparison::EqualTo(const FString & A,const FString & B,const ETextComparisonLevel::Type ComparisonLevel)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 203–206

```
205 Возвращает CompareTo(A, B, ComparisonLevel) == 0
```

<a id="sym-1195150"></a>

## FTextComparison::EqualToCaseIgnored

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 208 · function

```
bool FTextComparison::EqualToCaseIgnored(const FString & A,const FString & B)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

Возвращает результат EqualTo с аргументами A, B, ETextComparisonLevel::Secondary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает EqualTo(A, B, ETextComparisonLevel::Secondary)
```

<a id="sym-1195151"></a>

## FText::FSortPredicate::FSortPredicateImplementation::FSortPredicateImplementation

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 216 · function

```
FText::FSortPredicate::FSortPredicateImplementation::FSortPredicateImplementation(const ETextComparisonLevel::Type InComparisonLevel)
```

AST · строки 216–219

```
217 Инициализирует — : ICUCollator(FInternationalization::Get().GetCurrentLanguage()->Implementation->GetCollator(InComparisonLevel))
218 Пустое тело функции.
```

<a id="sym-1195152"></a>

## FText::FSortPredicate::FSortPredicateImplementation::Compare

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 221 · function

```
bool FText::FSortPredicate::FSortPredicateImplementation::Compare(const FText & A,const FText & B)
```

AST · строки 221–237

```
224 Объявляет — UCharIterator ADisplayStringICUIterator;
225 Объявляет — FICUTextCharacterIterator ADisplayStringIterator(FStringView(A.ToString()));
226 Вызывает uiter_setCharacterIterator(&ADisplayStringICUIterator, &ADisplayStringIterator)
229 Объявляет — UCharIterator BDisplayStringICUIterator;
230 Объявляет — FICUTextCharacterIterator BDisplayStringIterator(FStringView(B.ToString()));
231 Вызывает uiter_setCharacterIterator(&BDisplayStringICUIterator, &BDisplayStringIterator)
233 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
234 Объявляет — const UCollationResult Result = ICUCollator->compare(ADisplayStringICUIterator, BDisplayStringICUIterator, ICUStatus);
236 Возвращает Result != UCOL_GREATER
```

<a id="sym-1195153"></a>

## FText::FSortPredicate::FSortPredicate

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 243 · function

```
FText::FSortPredicate::FSortPredicate(const ETextComparisonLevel::Type ComparisonLevel)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

Границы Ctags · строки 243–247

```
245 Пустое тело функции.
```

<a id="sym-1195154"></a>

## FText::FSortPredicate::operator ()

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 249 · function

```
bool FText::FSortPredicate::operator ()(const FText & A,const FText & B) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

Возвращает результат Implementation->Compare с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 249–252

```
251 Возвращает Implementation->Compare(A, B)
```

<a id="sym-1195155"></a>

## TextBiDi::Internal::ICUToUE

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 260 · function

```
ETextDirection TextBiDi::Internal::ICUToUE(const UBiDiDirection InDirection)
```

AST · строки 260–275

```
262 Выбор ветви — switch (InDirection)
264   Ветка UBIDI_LTR
265     Возвращает ETextDirection::LeftToRight
266   Ветка UBIDI_RTL
267     Возвращает ETextDirection::RightToLeft
268   Ветка UBIDI_MIXED
269     Возвращает ETextDirection::Mixed
270   Ветка default
271     Выходит из ближайшего цикла или switch — break;
274 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195156"></a>

## TextBiDi::Internal::GetParagraphDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 277 · function

```
UBiDiLevel TextBiDi::Internal::GetParagraphDirection(const ETextDirection InBaseDirection)
```

AST · строки 277–281

```
279 Вызывает check(InBaseDirection != ETextDirection::Mixed)
280 Возвращает (InBaseDirection == ETextDirection::LeftToRight) ? 0 : 1
```

<a id="sym-1195157"></a>

## TextBiDi::Internal::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 283 · function

```
ETextDirection TextBiDi::Internal::ComputeTextDirection(UBiDi * InICUBiDi,const icu::UnicodeString & InICUString)
```

AST · строки 283–299

```
285 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
287 Вызывает ubidi_setPara(InICUBiDi, InICUString.getBuffer(), InICUString.length(), GetParagraphDirection(ETextDirection::LeftToRight), nullptr, &ICUStatus)
289 Если (U_SUCCESS(ICUStatus))
291   Возвращает Internal::ICUToUE(ubidi_getDirection(InICUBiDi))
293 Иначе
295   Вызывает UE_LOGF(LogCore, Warning, "Failed to set the string data on the ICU BiDi object (error code: %d). Text will assumed to be left-to-right", static_cast<int32>(ICUStatus))
298 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195158"></a>

## TextBiDi::Internal::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 301 · function

```
ETextDirection TextBiDi::Internal::ComputeTextDirection(UBiDi * InICUBiDi,const icu::UnicodeString & InICUString,const int32 InStringOffset,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

AST · строки 301–334

```
303 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
305 Вызывает ubidi_setPara(InICUBiDi, InICUString.getBuffer(), InICUString.length(), GetParagraphDirection(InBaseDirection), nullptr, &ICUStatus)
307 Если (U_SUCCESS(ICUStatus))
309   Объявляет — const ETextDirection ReturnDirection = Internal::ICUToUE(ubidi_getDirection(InICUBiDi));
311   Объявляет — const int32 RunCount = ubidi_countRuns(InICUBiDi, &ICUStatus);
312   Вызывает OutTextDirectionInfo.AddZeroed(RunCount)
313   Цикл — for (int32 RunIndex = 0; RunIndex < RunCount; ++RunIndex)
315     Объявляет — FTextDirectionInfo& CurTextDirectionInfo = OutTextDirectionInfo[RunIndex];
317     Объявляет — int32 InternalStartIndex = 0;
318     Объявляет — int32 InternalLength = 0;
319     Записывает в CurTextDirectionInfo.TextDirection значение Internal::ICUToUE(ubidi_getVisualRun(InICUBiDi, RunIndex, &InternalStartIndex, &InternalLength))
322     Записывает в CurTextDirectionInfo.StartIndex значение InStringOffset + ICUUtilities::GetNativeStringLength(InICUString, 0, InternalStartIndex)
323     Записывает в CurTextDirectionInfo.Length значение ICUUtilities::GetNativeStringLength(InICUString, InternalStartIndex, InternalLength)
326   Возвращает ReturnDirection
328 Иначе
330   Вызывает UE_LOGF(LogCore, Warning, "Failed to set the string data on the ICU BiDi object (error code: %d). Text will assumed to be left-to-right", static_cast<int32>(ICUStatus))
333 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195159"></a>

## TextBiDi::Internal::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 336 · function

```
ETextDirection TextBiDi::Internal::ComputeBaseDirection(const icu::UnicodeString & InICUString)
```

AST · строки 336–342

```
338 Объявляет — const UBiDiDirection ICUBaseDirection = ubidi_getBaseDirection(InICUString.getBuffer(), InICUString.length());
341 Возвращает Internal::ICUToUE(ICUBaseDirection)
```

<a id="sym-1195160"></a>

## TextBiDi::Internal::FICUTextBiDi::FICUTextBiDi

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 347 · function

```
TextBiDi::Internal::FICUTextBiDi::FICUTextBiDi()
```

AST · строки 347–350

```
348 Инициализирует — : ICUBiDi(ubidi_open())
349 Пустое тело функции.
```

<a id="sym-1195161"></a>

## TextBiDi::Internal::FICUTextBiDi::~FICUTextBiDi

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 352 · function

```
TextBiDi::Internal::FICUTextBiDi::~FICUTextBiDi()
```

AST · строки 352–356

```
354 Вызывает ubidi_close(ICUBiDi)
355 Записывает в ICUBiDi значение nullptr
```

<a id="sym-1195162"></a>

## TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 358 · function

```
ETextDirection TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection(const FText & InText)
```

AST · строки 358–361

```
360 Возвращает FICUTextBiDi::ComputeTextDirection(InText.ToString())
```

<a id="sym-1195163"></a>

## TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 363 · function

```
ETextDirection TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection(const FString & InString)
```

AST · строки 363–366

```
365 Возвращает FICUTextBiDi::ComputeTextDirection(*InString, 0, InString.Len())
```

<a id="sym-1195164"></a>

## TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 368 · function

```
ETextDirection TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

AST · строки 368–378

```
370 Если (InStringLen == 0)
372   Возвращает ETextDirection::LeftToRight
375 Вызывает StringConverter.ConvertString(InString, InStringStartIndex, InStringLen, ICUString)
377 Возвращает Internal::ComputeTextDirection(ICUBiDi, ICUString)
```

<a id="sym-1195165"></a>

## TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 380 · function

```
ETextDirection TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection(const FText & InText,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

AST · строки 380–383

```
382 Возвращает FICUTextBiDi::ComputeTextDirection(InText.ToString(), InBaseDirection, OutTextDirectionInfo)
```

<a id="sym-1195166"></a>

## TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 385 · function

```
ETextDirection TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection(const FString & InString,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

AST · строки 385–388

```
387 Возвращает FICUTextBiDi::ComputeTextDirection(*InString, 0, InString.Len(), InBaseDirection, OutTextDirectionInfo)
```

<a id="sym-1195167"></a>

## TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 390 · function

```
ETextDirection TextBiDi::Internal::FICUTextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

AST · строки 390–402

```
392 Вызывает OutTextDirectionInfo.Reset()
394 Если (InStringLen == 0)
396   Возвращает ETextDirection::LeftToRight
399 Вызывает StringConverter.ConvertString(InString, InStringStartIndex, InStringLen, ICUString)
401 Возвращает Internal::ComputeTextDirection(ICUBiDi, ICUString, InStringStartIndex, InBaseDirection, OutTextDirectionInfo)
```

<a id="sym-1195168"></a>

## TextBiDi::Internal::FICUTextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 404 · function

```
ETextDirection TextBiDi::Internal::FICUTextBiDi::ComputeBaseDirection(const FText & InText)
```

AST · строки 404–407

```
406 Возвращает FICUTextBiDi::ComputeBaseDirection(InText.ToString())
```

<a id="sym-1195169"></a>

## TextBiDi::Internal::FICUTextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 409 · function

```
ETextDirection TextBiDi::Internal::FICUTextBiDi::ComputeBaseDirection(const FString & InString)
```

AST · строки 409–412

```
411 Возвращает FICUTextBiDi::ComputeBaseDirection(*InString, 0, InString.Len())
```

<a id="sym-1195170"></a>

## TextBiDi::Internal::FICUTextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 414 · function

```
ETextDirection TextBiDi::Internal::FICUTextBiDi::ComputeBaseDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

AST · строки 414–424

```
416 Если (InStringLen == 0)
418   Возвращает ETextDirection::LeftToRight
421 Вызывает StringConverter.ConvertString(InString, InStringStartIndex, InStringLen, ICUString)
423 Возвращает Internal::ComputeBaseDirection(ICUString)
```

<a id="sym-1195171"></a>

## TextBiDi::Internal::FICUTextBiDi::FICUTextBiDi

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 428 · prototype

```
TextBiDi::Internal::FICUTextBiDi::FICUTextBiDi(const FICUTextBiDi &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1195172"></a>

## TextBiDi::Internal::FICUTextBiDi::operator =

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 429 · prototype

```
FICUTextBiDi & TextBiDi::Internal::FICUTextBiDi::operator =(const FICUTextBiDi &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1195173"></a>

## TextBiDi::CreateTextBiDi

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 438 · function

```
TUniquePtr<ITextBiDi> TextBiDi::CreateTextBiDi()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 438–441

```
440 Возвращает MakeUnique<Internal::FICUTextBiDi>()
```

<a id="sym-1195174"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 443 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const FText & InText)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 443–446

```
445 Возвращает ComputeTextDirection(InText.ToString())
```

<a id="sym-1195175"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 448 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const FString & InString)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 448–451

```
450 Возвращает ComputeTextDirection(*InString, 0, InString.Len())
```

<a id="sym-1195176"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 453 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 453–479

```
455 Если (InStringLen == 0)
457   Возвращает ETextDirection::LeftToRight
460 Объявляет — icu::UnicodeString ICUString = ICUUtilities::ConvertString(InString, InStringStartIndex, InStringLen);
462 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
463 Объявляет — UBiDi* ICUBiDi = ubidi_openSized(ICUString.length(), 0, &ICUStatus);
464 Если (ICUBiDi && U_SUCCESS(ICUStatus))
466   Объявляет — const ETextDirection ReturnDirection = Internal::ComputeTextDirection(ICUBiDi, ICUString);
468   Вызывает ubidi_close(ICUBiDi)
469   Записывает в ICUBiDi значение nullptr
471   Возвращает ReturnDirection
473 Иначе
475   Вызывает UE_LOGF(LogCore, Warning, "Failed to create ICU BiDi object (error code: %d). Text will assumed to be left-to-right", static_cast<int32>(ICUStatus))
478 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195177"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 481 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const FText & InText,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 481–484

```
483 Возвращает ComputeTextDirection(InText.ToString(), InBaseDirection, OutTextDirectionInfo)
```

<a id="sym-1195178"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 486 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const FString & InString,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 486–489

```
488 Возвращает ComputeTextDirection(*InString, 0, InString.Len(), InBaseDirection, OutTextDirectionInfo)
```

<a id="sym-1195179"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 491 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 491–519

```
493 Вызывает OutTextDirectionInfo.Reset()
495 Если (InStringLen == 0)
497   Возвращает ETextDirection::LeftToRight
500 Объявляет — icu::UnicodeString ICUString = ICUUtilities::ConvertString(InString, InStringStartIndex, InStringLen);
502 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
503 Объявляет — UBiDi* ICUBiDi = ubidi_openSized(ICUString.length(), 0, &ICUStatus);
504 Если (ICUBiDi && U_SUCCESS(ICUStatus))
506   Объявляет — const ETextDirection ReturnDirection = Internal::ComputeTextDirection(ICUBiDi, ICUString, InStringStartIndex, InBaseDirection, OutTextDirectionInfo);
508   Вызывает ubidi_close(ICUBiDi)
509   Записывает в ICUBiDi значение nullptr
511   Возвращает ReturnDirection
513 Иначе
515   Вызывает UE_LOGF(LogCore, Warning, "Failed to create ICU BiDi object (error code: %d). Text will assumed to be left-to-right", static_cast<int32>(ICUStatus))
518 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195180"></a>

## TextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 521 · function

```
ETextDirection TextBiDi::ComputeBaseDirection(const FText & InText)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 521–524

```
523 Возвращает ComputeBaseDirection(InText.ToString())
```

<a id="sym-1195181"></a>

## TextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 526 · function

```
ETextDirection TextBiDi::ComputeBaseDirection(const FString & InString)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 526–529

```
528 Возвращает ComputeBaseDirection(*InString, 0, InString.Len())
```

<a id="sym-1195182"></a>

## TextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/ICUText.cpp, строка 531 · function

```
ETextDirection TextBiDi::ComputeBaseDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 531–541

```
533 Если (InStringLen == 0)
535   Возвращает ETextDirection::LeftToRight
538 Объявляет — icu::UnicodeString ICUString = ICUUtilities::ConvertString(InString, InStringStartIndex, InStringLen);
540 Возвращает Internal::ComputeBaseDirection(ICUString)
```

<a id="sym-1195183"></a>

## UOBJECT_DEFINE_RTTI_IMPLEMENTATION

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 10 · function

```
UOBJECT_DEFINE_RTTI_IMPLEMENTATION(FICUTextCharacterIterator_NativeUTF16)
```

Передаёт управление SetTextFromStringRef без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 10–17

```
16 Вызывает SetTextFromStringRef()
```

<a id="sym-1195184"></a>

## FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 19 · function

```
FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16(FStringView InString)
```

AST · строки 19–23

```
20 Инициализирует — : StringRef(InString)
22 Вызывает SetTextFromStringRef()
```

<a id="sym-1195185"></a>

## FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 25 · function

```
FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16(const FICUTextCharacterIterator_NativeUTF16 & Other)
```

AST · строки 25–31

```
26 Инициализирует — : icu::UCharCharacterIterator(Other) , InternalString(FString::ConstructFromPtrSize(Other.StringRef.GetData(), Other.StringRef.Len())) , StringRef(InternalString)
30 Вызывает SetTextFromStringRef()
```

<a id="sym-1195186"></a>

## FICUTextCharacterIterator_NativeUTF16::~FICUTextCharacterIterator_NativeUTF16

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 33 · function

```
FICUTextCharacterIterator_NativeUTF16::~FICUTextCharacterIterator_NativeUTF16()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1195187"></a>

## FICUTextCharacterIterator_NativeUTF16::InternalIndexToSourceIndex

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 37 · function

```
int32 FICUTextCharacterIterator_NativeUTF16::InternalIndexToSourceIndex(const int32 InInternalIndex) const
```

AST · строки 37–41

```
40 Возвращает InInternalIndex
```

<a id="sym-1195188"></a>

## FICUTextCharacterIterator_NativeUTF16::SourceIndexToInternalIndex

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 43 · function

```
int32 FICUTextCharacterIterator_NativeUTF16::SourceIndexToInternalIndex(const int32 InSourceIndex) const
```

AST · строки 43–47

```
46 Возвращает InSourceIndex
```

<a id="sym-1195189"></a>

## FICUTextCharacterIterator_NativeUTF16::clone

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 52 · function

```
FICUTextCharacterIterator_NativeUTF16 * FICUTextCharacterIterator_NativeUTF16::clone() const
```

AST · строки 52–58

```
57 Возвращает new FICUTextCharacterIterator_NativeUTF16(*this)
```

<a id="sym-1195190"></a>

## FICUTextCharacterIterator_NativeUTF16::SetTextFromStringRef

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 60 · function

```
void FICUTextCharacterIterator_NativeUTF16::SetTextFromStringRef()
```

AST · строки 60–63

```
62 Вызывает setText(reinterpret_cast<const UChar*>(StringRef.GetData()), StringRef.Len())
```

<a id="sym-1195191"></a>

## UOBJECT_DEFINE_RTTI_IMPLEMENTATION

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 66 · function

```
UOBJECT_DEFINE_RTTI_IMPLEMENTATION(FICUTextCharacterIterator_ConvertToUnicodeString)
```

Границы Ctags · строки 66–72

```
71 Пустое тело функции.
```

<a id="sym-1195192"></a>

## FICUTextCharacterIterator_ConvertToUnicodeStringPrivate::FICUTextCharacterIterator_ConvertToUnicodeStringPrivate

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 74 · function

```
FICUTextCharacterIterator_ConvertToUnicodeStringPrivate::FICUTextCharacterIterator_ConvertToUnicodeStringPrivate(const FICUTextCharacterIterator_ConvertToUnicodeStringPrivate & Other)
```

AST · строки 74–78

```
75 Инициализирует — : SourceString(Other.SourceString) , InternalString(Other.InternalString)
77 Пустое тело функции.
```

<a id="sym-1195193"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 80 · function

```
FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString(FString && InString)
```

AST · строки 80–84

```
81 Инициализирует — : FICUTextCharacterIterator_ConvertToUnicodeStringPrivate(MoveTemp(InString)) , icu::StringCharacterIterator(InternalString)
83 Пустое тело функции.
```

<a id="sym-1195194"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 86 · function

```
FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString(FStringView InString)
```

AST · строки 86–90

```
87 Инициализирует — : FICUTextCharacterIterator_ConvertToUnicodeStringPrivate(FString::ConstructFromPtrSize(InString.GetData(), InString.Len())) , icu::StringCharacterIterator(InternalString)
89 Пустое тело функции.
```

<a id="sym-1195195"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 92 · function

```
FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString(const FICUTextCharacterIterator_ConvertToUnicodeString & Other)
```

AST · строки 92–96

```
93 Инициализирует — : FICUTextCharacterIterator_ConvertToUnicodeStringPrivate(Other) , icu::StringCharacterIterator(Other)
95 Пустое тело функции.
```

<a id="sym-1195196"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::~FICUTextCharacterIterator_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 98 · function

```
FICUTextCharacterIterator_ConvertToUnicodeString::~FICUTextCharacterIterator_ConvertToUnicodeString()
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-1195197"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::InternalIndexToSourceIndex

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 102 · function

```
int32 FICUTextCharacterIterator_ConvertToUnicodeString::InternalIndexToSourceIndex(const int32 InInternalIndex) const
```

AST · строки 102–106

```
105 Возвращает InInternalIndex == INDEX_NONE ? INDEX_NONE : ICUUtilities::GetNativeStringLength(InternalString, 0, InInternalIndex)
```

<a id="sym-1195198"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::SourceIndexToInternalIndex

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 108 · function

```
int32 FICUTextCharacterIterator_ConvertToUnicodeString::SourceIndexToInternalIndex(const int32 InSourceIndex) const
```

AST · строки 108–112

```
111 Возвращает InSourceIndex == INDEX_NONE ? INDEX_NONE : ICUUtilities::GetUnicodeStringLength(*SourceString, 0, InSourceIndex)
```

<a id="sym-1195199"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::clone

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.cpp, строка 117 · function

```
FICUTextCharacterIterator_ConvertToUnicodeString * FICUTextCharacterIterator_ConvertToUnicodeString::clone() const
```

AST · строки 117–123

```
122 Возвращает new FICUTextCharacterIterator_ConvertToUnicodeString(*this)
```

<a id="sym-1195200"></a>

## FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 25 · prototype

```
FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16(FString && InString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1195201"></a>

## FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 26 · prototype

```
FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16(FStringView InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195184)

<a id="sym-1195202"></a>

## FICUTextCharacterIterator_NativeUTF16::~FICUTextCharacterIterator_NativeUTF16

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 27 · prototype

```
FICUTextCharacterIterator_NativeUTF16::~FICUTextCharacterIterator_NativeUTF16()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195186)

<a id="sym-1195203"></a>

## FICUTextCharacterIterator_NativeUTF16::InternalIndexToSourceIndex

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 29 · prototype

```
int32 FICUTextCharacterIterator_NativeUTF16::InternalIndexToSourceIndex(const int32 InInternalIndex) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195187)

<a id="sym-1195204"></a>

## FICUTextCharacterIterator_NativeUTF16::SourceIndexToInternalIndex

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 30 · prototype

```
int32 FICUTextCharacterIterator_NativeUTF16::SourceIndexToInternalIndex(const int32 InSourceIndex) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195188)

<a id="sym-1195205"></a>

## FICUTextCharacterIterator_NativeUTF16::getStaticClassID

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 33 · prototype

```
UClassID FICUTextCharacterIterator_NativeUTF16::getStaticClassID()
```

Комментарий исходника

```
ICU RTTI
```

<a id="sym-1195206"></a>

## FICUTextCharacterIterator_NativeUTF16::getDynamicClassID

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 34 · prototype

```
UClassID FICUTextCharacterIterator_NativeUTF16::getDynamicClassID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1195207"></a>

## FICUTextCharacterIterator_NativeUTF16::clone

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 38 · prototype

```
FICUTextCharacterIterator_NativeUTF16 * FICUTextCharacterIterator_NativeUTF16::clone() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195189)

<a id="sym-1195208"></a>

## FICUTextCharacterIterator_NativeUTF16::clone

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 40 · prototype

```
icu::CharacterIterator * FICUTextCharacterIterator_NativeUTF16::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1195209"></a>

## FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 44 · prototype

```
FICUTextCharacterIterator_NativeUTF16::FICUTextCharacterIterator_NativeUTF16(const FICUTextCharacterIterator_NativeUTF16 & Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195185)

<a id="sym-1195210"></a>

## FICUTextCharacterIterator_NativeUTF16::operator =

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 45 · prototype

```
FICUTextCharacterIterator_NativeUTF16 & FICUTextCharacterIterator_NativeUTF16::operator =(const FICUTextCharacterIterator_NativeUTF16 &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1195211"></a>

## FICUTextCharacterIterator_NativeUTF16::SetTextFromStringRef

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 47 · prototype

```
void FICUTextCharacterIterator_NativeUTF16::SetTextFromStringRef()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195190)

<a id="sym-1195212"></a>

## FICUTextCharacterIterator_ConvertToUnicodeStringPrivate::FICUTextCharacterIterator_ConvertToUnicodeStringPrivate

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 64 · prototype

```
FICUTextCharacterIterator_ConvertToUnicodeStringPrivate::FICUTextCharacterIterator_ConvertToUnicodeStringPrivate(FString && InString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1195213"></a>

## FICUTextCharacterIterator_ConvertToUnicodeStringPrivate::FICUTextCharacterIterator_ConvertToUnicodeStringPrivate

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 67 · prototype

```
FICUTextCharacterIterator_ConvertToUnicodeStringPrivate::FICUTextCharacterIterator_ConvertToUnicodeStringPrivate(const FICUTextCharacterIterator_ConvertToUnicodeStringPrivate & Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195192)

<a id="sym-1195214"></a>

## FICUTextCharacterIterator_ConvertToUnicodeStringPrivate::operator =

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 68 · prototype

```
FICUTextCharacterIterator_ConvertToUnicodeStringPrivate & FICUTextCharacterIterator_ConvertToUnicodeStringPrivate::operator =(const FICUTextCharacterIterator_ConvertToUnicodeStringPrivate &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1195215"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 85 · prototype

```
FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString(FString && InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195193)

<a id="sym-1195216"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 86 · prototype

```
FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString(FStringView InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195194)

<a id="sym-1195217"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::~FICUTextCharacterIterator_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 87 · prototype

```
FICUTextCharacterIterator_ConvertToUnicodeString::~FICUTextCharacterIterator_ConvertToUnicodeString()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195196)

<a id="sym-1195218"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::InternalIndexToSourceIndex

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 89 · prototype

```
int32 FICUTextCharacterIterator_ConvertToUnicodeString::InternalIndexToSourceIndex(const int32 InInternalIndex) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195197)

<a id="sym-1195219"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::SourceIndexToInternalIndex

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 90 · prototype

```
int32 FICUTextCharacterIterator_ConvertToUnicodeString::SourceIndexToInternalIndex(const int32 InSourceIndex) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195198)

<a id="sym-1195220"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::getStaticClassID

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 93 · prototype

```
UClassID FICUTextCharacterIterator_ConvertToUnicodeString::getStaticClassID()
```

Комментарий исходника

```
ICU RTTI
```

<a id="sym-1195221"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::getDynamicClassID

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 94 · prototype

```
UClassID FICUTextCharacterIterator_ConvertToUnicodeString::getDynamicClassID() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1195222"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::clone

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 98 · prototype

```
FICUTextCharacterIterator_ConvertToUnicodeString * FICUTextCharacterIterator_ConvertToUnicodeString::clone() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195199)

<a id="sym-1195223"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::clone

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 100 · prototype

```
icu::CharacterIterator * FICUTextCharacterIterator_ConvertToUnicodeString::clone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1195224"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 104 · prototype

```
FICUTextCharacterIterator_ConvertToUnicodeString::FICUTextCharacterIterator_ConvertToUnicodeString(const FICUTextCharacterIterator_ConvertToUnicodeString & Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195195)

<a id="sym-1195225"></a>

## FICUTextCharacterIterator_ConvertToUnicodeString::operator =

Source/Runtime/Core/Private/Internationalization/ICUTextCharacterIterator.h, строка 105 · prototype

```
FICUTextCharacterIterator_ConvertToUnicodeString & FICUTextCharacterIterator_ConvertToUnicodeString::operator =(const FICUTextCharacterIterator_ConvertToUnicodeString &)
```

Явное объявление · строки 105–105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1195226"></a>

## ICUUtilities::FStringConverterImpl_NativeUTF16::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 12 · function

```
void ICUUtilities::FStringConverterImpl_NativeUTF16::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,icu::UnicodeString & Destination,const bool ShouldNullTerminate)
```

AST · строки 12–33

```
14 Если (SourceLen > 0)
17   Объявляет — UChar* InternalStringBuffer = Destination.getBuffer(SourceLen + 1);
20   Вызывает FMemory::Memcpy(InternalStringBuffer, Source + SourceStartIndex, SourceLen * sizeof(TCHAR))
21   Если (ShouldNullTerminate)
23     Записывает в InternalStringBuffer[SourceLen] значение 0
27   Вызывает Destination.releaseBuffer(SourceLen)
29 Иначе
31   Вызывает Destination.remove()
```

<a id="sym-1195227"></a>

## ICUUtilities::FStringConverterImpl_NativeUTF16::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 35 · function

```
void ICUUtilities::FStringConverterImpl_NativeUTF16::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen,FString & Destination)
```

AST · строки 35–51

```
37 Если (SourceLen > 0)
40   Объявляет — TArray<TCHAR, FString::AllocatorType>& InternalStringBuffer = Destination.GetCharArray();
41   Вызывает InternalStringBuffer.SetNumUninitialized(SourceLen + 1)
44   Вызывает FMemory::Memcpy(InternalStringBuffer.GetData(), Source.getBuffer() + SourceStartIndex, SourceLen * sizeof(TCHAR))
45   Записывает в InternalStringBuffer[SourceLen] значение 0
47 Иначе
49   Вызывает Destination.Reset()
```

<a id="sym-1195228"></a>

## ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::FStringConverterImpl_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 53 · function

```
ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::FStringConverterImpl_ConvertToUnicodeString()
```

AST · строки 53–59

```
54 Инициализирует — : ICUConverter(nullptr)
56 Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
57 Записывает в ICUConverter значение ucnv_open(FPlatformString::GetEncodingName(), &ICUStatus)
58 Вызывает check(U_SUCCESS(ICUStatus))
```

<a id="sym-1195229"></a>

## ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::~FStringConverterImpl_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 61 · function

```
ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::~FStringConverterImpl_ConvertToUnicodeString()
```

Передаёт управление ucnv_close с аргументами ICUConverter. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает ucnv_close(ICUConverter)
```

<a id="sym-1195230"></a>

## ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 66 · function

```
void ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,icu::UnicodeString & Destination,const bool ShouldNullTerminate)
```

AST · строки 66–97

```
68 Если (SourceLen > 0)
70   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
72   Вызывает ucnv_reset(ICUConverter)
75   Объявляет — const int32_t DestinationCapacityUChars = SourceLen * 2;
76   Объявляет — UChar* InternalStringBuffer = Destination.getBuffer(DestinationCapacityUChars);
79   Объявляет — const int32_t SourceSizeBytes = SourceLen * sizeof(TCHAR);
80   Объявляет — const int32_t DestinationLength = ucnv_toUChars(ICUConverter, InternalStringBuffer, DestinationCapacityUChars, reinterpret_cast<const char*>(Source + SourceStartIndex), SourceSizeBytes, &ICUStatus);
83   Если (ShouldNullTerminate)
85     Записывает в InternalStringBuffer[DestinationLength] значение 0
89   Вызывает Destination.releaseBuffer(DestinationLength)
91   Вызывает check(U_SUCCESS(ICUStatus))
93 Иначе
95   Вызывает Destination.remove()
```

<a id="sym-1195231"></a>

## ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 99 · function

```
void ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen,FString & Destination)
```

AST · строки 99–127

```
101 Если (SourceLen > 0)
103   Объявляет — UErrorCode ICUStatus = U_ZERO_ERROR;
105   Вызывает ucnv_reset(ICUConverter)
108   Объявляет — TArray<TCHAR, FString::AllocatorType>& InternalStringBuffer = Destination.GetCharArray();
111   Объявляет — const int32_t DestinationCapacityBytes = UCNV_GET_MAX_BYTES_FOR_STRING(SourceLen, ucnv_getMaxCharSize(ICUConverter));
112   Объявляет — const int32 DestinationCapacityTCHARs = DestinationCapacityBytes / sizeof(TCHAR);
113   Вызывает InternalStringBuffer.SetNumUninitialized(DestinationCapacityTCHARs)
116   Объявляет — const int32_t DestinationSizeBytes = ucnv_fromUChars(ICUConverter, reinterpret_cast<char*>(InternalStringBuffer.GetData()), DestinationCapacityBytes, Source.getBuffer() + SourceStartIndex, SourceLen, &ICUStatus);
117   Объявляет — const int32 DestinationSizeTCHARs = DestinationSizeBytes / sizeof(TCHAR);
118   Записывает в InternalStringBuffer[DestinationSizeTCHARs] значение 0
119   Вызывает InternalStringBuffer.SetNum(DestinationSizeTCHARs + 1, EAllowShrinking::No)
121   Вызывает check(U_SUCCESS(ICUStatus))
123 Иначе
125   Вызывает Destination.Reset()
```

<a id="sym-1195232"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 129 · function

```
void ICUUtilities::FStringConverter::ConvertString(FStringView Source,icu::UnicodeString & Destination,const bool ShouldNullTerminate)
```

AST · строки 129–132

```
131 Вызывает ConvertString(Source.GetData(), 0, Source.Len(), Destination, ShouldNullTerminate)
```

<a id="sym-1195233"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 134 · function

```
void ICUUtilities::FStringConverter::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,icu::UnicodeString & Destination,const bool ShouldNullTerminate)
```

Передаёт управление Impl.ConvertString с аргументами Source, SourceStartIndex, SourceLen, Destination, ShouldNullTerminate. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает Impl.ConvertString(Source, SourceStartIndex, SourceLen, Destination, ShouldNullTerminate)
```

<a id="sym-1195234"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 139 · function

```
icu::UnicodeString ICUUtilities::FStringConverter::ConvertString(FStringView Source,const bool ShouldNullTerminate)
```

AST · строки 139–144

```
141 Объявляет — icu::UnicodeString Destination;
142 Вызывает ConvertString(Source, Destination, ShouldNullTerminate)
143 Возвращает Destination
```

<a id="sym-1195235"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 146 · function

```
icu::UnicodeString ICUUtilities::FStringConverter::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,const bool ShouldNullTerminate)
```

AST · строки 146–151

```
148 Объявляет — icu::UnicodeString Destination;
149 Вызывает ConvertString(Source, SourceStartIndex, SourceLen, Destination, ShouldNullTerminate)
150 Возвращает Destination
```

<a id="sym-1195236"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 153 · function

```
void ICUUtilities::FStringConverter::ConvertString(const icu::UnicodeString & Source,FString & Destination)
```

AST · строки 153–156

```
155 Возвращает ConvertString(Source, 0, Source.length(), Destination)
```

<a id="sym-1195237"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 158 · function

```
void ICUUtilities::FStringConverter::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen,FString & Destination)
```

Передаёт управление Impl.ConvertString с аргументами Source, SourceStartIndex, SourceLen, Destination. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает Impl.ConvertString(Source, SourceStartIndex, SourceLen, Destination)
```

<a id="sym-1195238"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 163 · function

```
FString ICUUtilities::FStringConverter::ConvertString(const icu::UnicodeString & Source)
```

AST · строки 163–168

```
165 Объявляет — FString Destination;
166 Вызывает ConvertString(Source, Destination)
167 Возвращает Destination
```

<a id="sym-1195239"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 170 · function

```
FString ICUUtilities::FStringConverter::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen)
```

AST · строки 170–175

```
172 Объявляет — FString Destination;
173 Вызывает ConvertString(Source, SourceStartIndex, SourceLen, Destination)
174 Возвращает Destination
```

<a id="sym-1195240"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 177 · function

```
void ICUUtilities::ConvertString(FStringView Source,icu::UnicodeString & Destination,const bool ShouldNullTerminate)
```

AST · строки 177–188

```
179 Если (Source.Len() > 0)
181   Объявляет — FStringConverter StringConverter;
182   Вызывает StringConverter.ConvertString(Source, Destination, ShouldNullTerminate)
184 Иначе
186   Вызывает Destination.remove()
```

<a id="sym-1195241"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 190 · function

```
void ICUUtilities::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,icu::UnicodeString & Destination,const bool ShouldNullTerminate)
```

AST · строки 190–201

```
192 Если (SourceLen > 0)
194   Объявляет — FStringConverter StringConverter;
195   Вызывает StringConverter.ConvertString(Source, SourceStartIndex, SourceLen, Destination, ShouldNullTerminate)
197 Иначе
199   Вызывает Destination.remove()
```

<a id="sym-1195242"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 203 · function

```
icu::UnicodeString ICUUtilities::ConvertString(FStringView Source,const bool ShouldNullTerminate)
```

AST · строки 203–208

```
205 Объявляет — icu::UnicodeString Destination;
206 Вызывает ConvertString(Source, Destination, ShouldNullTerminate)
207 Возвращает Destination
```

<a id="sym-1195243"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 210 · function

```
icu::UnicodeString ICUUtilities::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,const bool ShouldNullTerminate)
```

AST · строки 210–215

```
212 Объявляет — icu::UnicodeString Destination;
213 Вызывает ConvertString(Source, SourceStartIndex, SourceLen, Destination, ShouldNullTerminate)
214 Возвращает Destination
```

<a id="sym-1195244"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 217 · function

```
void ICUUtilities::ConvertString(const icu::UnicodeString & Source,FString & Destination)
```

AST · строки 217–220

```
219 Возвращает ConvertString(Source, 0, Source.length(), Destination)
```

<a id="sym-1195245"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 222 · function

```
void ICUUtilities::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen,FString & Destination)
```

AST · строки 222–233

```
224 Если (SourceLen)
226   Объявляет — FStringConverter StringConverter;
227   Вызывает StringConverter.ConvertString(Source, SourceStartIndex, SourceLen, Destination)
229 Иначе
231   Вызывает Destination.Empty()
```

<a id="sym-1195246"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 235 · function

```
FString ICUUtilities::ConvertString(const icu::UnicodeString & Source)
```

AST · строки 235–240

```
237 Объявляет — FString Destination;
238 Вызывает ConvertString(Source, Destination)
239 Возвращает Destination
```

<a id="sym-1195247"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 242 · function

```
FString ICUUtilities::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen)
```

AST · строки 242–247

```
244 Объявляет — FString Destination;
245 Вызывает ConvertString(Source, SourceStartIndex, SourceLen, Destination)
246 Возвращает Destination
```

<a id="sym-1195248"></a>

## ICUUtilities::GetNativeStringLengthImpl

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 250 · function

```
int32 ICUUtilities::GetNativeStringLengthImpl(const icu::UnicodeString & Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

AST · строки 250–258

```
252 Если (InSourceLength > 0)
254   Объявляет — const FString TmpStr = ConvertString(Source, InSourceStartIndex, InSourceLength);
255   Возвращает TmpStr.Len()
257 Возвращает 0
```

<a id="sym-1195249"></a>

## ICUUtilities::GetNativeStringLengthImpl

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 262 · function

```
int32 ICUUtilities::GetNativeStringLengthImpl(const icu::UnicodeString & Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

AST · строки 262–266

```
265 Возвращает InSourceLength
```

<a id="sym-1195250"></a>

## ICUUtilities::GetNativeStringLengthImpl

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 270 · function

```
int32 ICUUtilities::GetNativeStringLengthImpl(const icu::UnicodeString & Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

AST · строки 270–273

```
272 Возвращает InSourceLength == 0 ? 0 : Source.countChar32(InSourceStartIndex, InSourceLength)
```

<a id="sym-1195251"></a>

## ICUUtilities::GetNativeStringLength

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 275 · function

```
int32 ICUUtilities::GetNativeStringLength(const icu::UnicodeString & Source)
```

AST · строки 275–278

```
277 Возвращает GetNativeStringLength(Source, 0, Source.length())
```

<a id="sym-1195252"></a>

## ICUUtilities::GetNativeStringLength

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 280 · function

```
int32 ICUUtilities::GetNativeStringLength(const icu::UnicodeString & Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

AST · строки 280–283

```
282 Возвращает GetNativeStringLengthImpl<FPlatformString::IsUnicodeEncoded, sizeof(TCHAR)>(Source, InSourceStartIndex, InSourceLength)
```

<a id="sym-1195253"></a>

## ICUUtilities::GetUnicodeStringLengthImpl

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 286 · function

```
int32 ICUUtilities::GetUnicodeStringLengthImpl(const TCHAR * Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

AST · строки 286–294

```
288 Если (InSourceLength > 0)
290   Объявляет — const icu::UnicodeString TmpStr = ConvertString(Source, InSourceStartIndex, InSourceLength);
291   Возвращает TmpStr.length()
293 Возвращает 0
```

<a id="sym-1195254"></a>

## ICUUtilities::GetUnicodeStringLengthImpl

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 298 · function

```
int32 ICUUtilities::GetUnicodeStringLengthImpl(const TCHAR * Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

AST · строки 298–302

```
301 Возвращает InSourceLength
```

<a id="sym-1195255"></a>

## ICUUtilities::GetUnicodeStringLengthImpl

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 306 · function

```
int32 ICUUtilities::GetUnicodeStringLengthImpl(const TCHAR * Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

AST · строки 306–319

```
308 Объявляет — int32 Len = 0;
309 Если (InSourceLength > 0)
311   Объявляет — const TCHAR* SourceStartChar = Source + InSourceStartIndex;
312   Объявляет — const TCHAR* SourceEndChar = SourceStartChar + InSourceLength;
313   Цикл — for (const TCHAR* SourceChar = SourceStartChar; SourceChar < SourceEndChar; ++SourceChar)
315     Обновляет Len операцией += с (*SourceChar > 0xFFFF ? 2 : 1)
318 Возвращает Len
```

<a id="sym-1195256"></a>

## ICUUtilities::GetUnicodeStringLength

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 321 · function

```
int32 ICUUtilities::GetUnicodeStringLength(FStringView Source)
```

AST · строки 321–324

```
323 Возвращает GetUnicodeStringLength(Source.GetData(), 0, Source.Len())
```

<a id="sym-1195257"></a>

## ICUUtilities::GetUnicodeStringLength

Source/Runtime/Core/Private/Internationalization/ICUUtilities.cpp, строка 326 · function

```
int32 ICUUtilities::GetUnicodeStringLength(const TCHAR * Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

AST · строки 326–329

```
328 Возвращает GetUnicodeStringLengthImpl<FPlatformString::IsUnicodeEncoded, sizeof(TCHAR)>(Source, InSourceStartIndex, InSourceLength)
```

<a id="sym-1195258"></a>

## ICUUtilities::FStringConverterImpl_NativeUTF16::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 36 · prototype

```
void ICUUtilities::FStringConverterImpl_NativeUTF16::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,icu::UnicodeString & Destination,const bool ShouldNullTerminate)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195226)

<a id="sym-1195259"></a>

## ICUUtilities::FStringConverterImpl_NativeUTF16::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 37 · prototype

```
void ICUUtilities::FStringConverterImpl_NativeUTF16::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen,FString & Destination)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195227)

<a id="sym-1195260"></a>

## ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::FStringConverterImpl_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 47 · prototype

```
ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::FStringConverterImpl_ConvertToUnicodeString()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195228)

<a id="sym-1195261"></a>

## ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::~FStringConverterImpl_ConvertToUnicodeString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 48 · prototype

```
ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::~FStringConverterImpl_ConvertToUnicodeString()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195229)

<a id="sym-1195262"></a>

## ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 50 · prototype

```
void ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,icu::UnicodeString & Destination,const bool ShouldNullTerminate)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195230)

<a id="sym-1195263"></a>

## ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 51 · prototype

```
void ICUUtilities::FStringConverterImpl_ConvertToUnicodeString::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen,FString & Destination)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195231)

<a id="sym-1195264"></a>

## ICUUtilities::FStringConverter::FStringConverter

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 69 · prototype

```
ICUUtilities::FStringConverter::FStringConverter()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1195265"></a>

## ICUUtilities::FStringConverter::FStringConverter

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 70 · prototype

```
ICUUtilities::FStringConverter::FStringConverter(const FStringConverter &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1195266"></a>

## ICUUtilities::FStringConverter::operator =

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 71 · prototype

```
FStringConverter & ICUUtilities::FStringConverter::operator =(const FStringConverter &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1195267"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 74 · prototype

```
void ICUUtilities::FStringConverter::ConvertString(FStringView Source,icu::UnicodeString & Destination,const bool ShouldNullTerminate=true)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195232)

Комментарий исходника

```
Convert FString -> icu::UnicodeString
```

<a id="sym-1195268"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 75 · prototype

```
void ICUUtilities::FStringConverter::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,icu::UnicodeString & Destination,const bool ShouldNullTerminate=true)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195233)

<a id="sym-1195269"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 76 · prototype

```
icu::UnicodeString ICUUtilities::FStringConverter::ConvertString(FStringView Source,const bool ShouldNullTerminate=true)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195234)

<a id="sym-1195270"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 77 · prototype

```
icu::UnicodeString ICUUtilities::FStringConverter::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,const bool ShouldNullTerminate=true)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195235)

<a id="sym-1195271"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 80 · prototype

```
void ICUUtilities::FStringConverter::ConvertString(const icu::UnicodeString & Source,FString & Destination)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195236)

Комментарий исходника

```
Convert icu::UnicodeString -> FString
```

<a id="sym-1195272"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 81 · prototype

```
void ICUUtilities::FStringConverter::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen,FString & Destination)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195237)

<a id="sym-1195273"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 82 · prototype

```
FString ICUUtilities::FStringConverter::ConvertString(const icu::UnicodeString & Source)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195238)

<a id="sym-1195274"></a>

## ICUUtilities::FStringConverter::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 83 · prototype

```
FString ICUUtilities::FStringConverter::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195239)

<a id="sym-1195275"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 90 · prototype

```
void ICUUtilities::ConvertString(FStringView Source,icu::UnicodeString & Destination,const bool ShouldNullTerminate=true)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195240)

Комментарий исходника

```
Convert FString -> icu::UnicodeString
```

<a id="sym-1195276"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 91 · prototype

```
void ICUUtilities::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,icu::UnicodeString & Destination,const bool ShouldNullTerminate=true)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195241)

<a id="sym-1195277"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 92 · prototype

```
icu::UnicodeString ICUUtilities::ConvertString(FStringView Source,const bool ShouldNullTerminate=true)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195242)

<a id="sym-1195278"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 93 · prototype

```
icu::UnicodeString ICUUtilities::ConvertString(const TCHAR * Source,const int32 SourceStartIndex,const int32 SourceLen,const bool ShouldNullTerminate=true)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195243)

<a id="sym-1195279"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 96 · prototype

```
void ICUUtilities::ConvertString(const icu::UnicodeString & Source,FString & Destination)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195244)

Комментарий исходника

```
Convert icu::UnicodeString -> FString
```

<a id="sym-1195280"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 97 · prototype

```
void ICUUtilities::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen,FString & Destination)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195245)

<a id="sym-1195281"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 98 · prototype

```
FString ICUUtilities::ConvertString(const icu::UnicodeString & Source)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195246)

<a id="sym-1195282"></a>

## ICUUtilities::ConvertString

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 99 · prototype

```
FString ICUUtilities::ConvertString(const icu::UnicodeString & Source,const int32 SourceStartIndex,const int32 SourceLen)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195247)

<a id="sym-1195283"></a>

## ICUUtilities::GetNativeStringLength

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 102 · prototype

```
int32 ICUUtilities::GetNativeStringLength(const icu::UnicodeString & Source)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195251)

Комментарий исходника

```
Given an icu::UnicodeString, count how many characters it would be if converted into an FString (as FString may not always be UTF-16)
```

<a id="sym-1195284"></a>

## ICUUtilities::GetNativeStringLength

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 103 · prototype

```
int32 ICUUtilities::GetNativeStringLength(const icu::UnicodeString & Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195252)

<a id="sym-1195285"></a>

## ICUUtilities::GetUnicodeStringLength

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 106 · prototype

```
int32 ICUUtilities::GetUnicodeStringLength(FStringView Source)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195256)

Комментарий исходника

```
Given an FString, count how many characters it would be if converted to an icu::UnicodeString (as FString may not always be UTF-16)
```

<a id="sym-1195286"></a>

## ICUUtilities::GetUnicodeStringLength

Source/Runtime/Core/Private/Internationalization/ICUUtilities.h, строка 107 · prototype

```
int32 ICUUtilities::GetUnicodeStringLength(const TCHAR * Source,const int32 InSourceStartIndex,const int32 InSourceLength)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195257)

<a id="sym-1195287"></a>

## FBreakIterator::CreateWordBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUWordBreakIterator.cpp, строка 11 · function

```
TSharedRef<IBreakIterator> FBreakIterator::CreateWordBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 11–14

```
13 Возвращает MakeShareable(new FICUBreakIterator(FICUBreakIteratorManager::Get().CreateWordBreakIterator()))
```

<a id="sym-1195288"></a>

## FBreakIterator::GetWordBreakIterator

Source/Runtime/Core/Private/Internationalization/ICUWordBreakIterator.cpp, строка 16 · function

```
TSharedRef<IBreakIterator> FBreakIterator::GetWordBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_ENABLE_ICU
```

AST · строки 16–26

```
18 Объявляет — static thread_local TSharedPtr<IBreakIterator> CachedWordBreakIterator;
19 Если (!CachedWordBreakIterator.IsValid())
21   Записывает в CachedWordBreakIterator значение MakeShareable(new FICUBreakIterator(FICUBreakIteratorManager::Get().CreateWordBreakIterator()))
24 Вызывает check(CachedWordBreakIterator.IsValid())
25 Возвращает CachedWordBreakIterator.ToSharedRef()
```

<a id="sym-1195289"></a>

## FInternationalization::Get

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 21 · function

```
FInternationalization & FInternationalization::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает TLazySingleton<FInternationalization>::Get()
```

<a id="sym-1195290"></a>

## FInternationalization::IsAvailable

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 26 · function

```
bool FInternationalization::IsAvailable()
```

AST · строки 26–30

```
28 Объявляет — FInternationalization* Singleton = TLazySingleton<FInternationalization>::TryGet();
29 Возвращает Singleton && Singleton->bIsInitialized
```

<a id="sym-1195291"></a>

## FInternationalization::TearDown

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 32 · function

```
void FInternationalization::TearDown()
```

AST · строки 32–35

```
34 Вызывает TLazySingleton<FInternationalization>::TearDown()
```

<a id="sym-1195292"></a>

## FInternationalization::SetCurrentCulture

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 37 · function

```
bool FInternationalization::SetCurrentCulture(const FString & InCultureName)
```

AST · строки 37–56

```
39 Объявляет — FCulturePtr NewCulture = GetCulture(InCultureName);
41 Если (NewCulture.IsValid())
43   Если (CurrentLanguage != NewCulture || CurrentLocale != NewCulture || CurrentAssetGroupCultures.Num() > 0)
45     Записывает в CurrentLanguage значение NewCulture
46     Записывает в CurrentLocale значение NewCulture
47     Вызывает CurrentAssetGroupCultures.Reset()
49     Вызывает Implementation->HandleLanguageChanged(CurrentLanguage.ToSharedRef())
51     Вызывает BroadcastCultureChanged()
55 Возвращает CurrentLanguage == NewCulture && CurrentLocale == NewCulture && CurrentAssetGroupCultures.Num() == 0
```

<a id="sym-1195293"></a>

## FInternationalization::SetCurrentLanguage

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 58 · function

```
bool FInternationalization::SetCurrentLanguage(const FString & InCultureName)
```

AST · строки 58–75

```
60 Объявляет — FCulturePtr NewCulture = GetCulture(InCultureName);
62 Если (NewCulture.IsValid())
64   Если (CurrentLanguage != NewCulture)
66     Записывает в CurrentLanguage значение NewCulture
68     Вызывает Implementation->HandleLanguageChanged(CurrentLanguage.ToSharedRef())
70     Вызывает BroadcastCultureChanged()
74 Возвращает CurrentLanguage == NewCulture
```

<a id="sym-1195294"></a>

## FInternationalization::SetCurrentLocale

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 77 · function

```
bool FInternationalization::SetCurrentLocale(const FString & InCultureName)
```

AST · строки 77–92

```
79 Объявляет — FCulturePtr NewCulture = GetCulture(InCultureName);
81 Если (NewCulture.IsValid())
83   Если (CurrentLocale != NewCulture)
85     Записывает в CurrentLocale значение NewCulture
87     Вызывает BroadcastCultureChanged()
91 Возвращает CurrentLocale == NewCulture
```

<a id="sym-1195295"></a>

## FInternationalization::SetCurrentLanguageAndLocale

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 94 · function

```
bool FInternationalization::SetCurrentLanguageAndLocale(const FString & InCultureName)
```

AST · строки 94–112

```
96 Объявляет — FCulturePtr NewCulture = GetCulture(InCultureName);
98 Если (NewCulture.IsValid())
100   Если (CurrentLanguage != NewCulture || CurrentLocale != NewCulture)
102     Записывает в CurrentLanguage значение NewCulture
103     Записывает в CurrentLocale значение NewCulture
105     Вызывает Implementation->HandleLanguageChanged(CurrentLanguage.ToSharedRef())
107     Вызывает BroadcastCultureChanged()
111 Возвращает CurrentLanguage == NewCulture && CurrentLocale == NewCulture
```

<a id="sym-1195296"></a>

## FInternationalization::SetCurrentAssetGroupCulture

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 114 · function

```
bool FInternationalization::SetCurrentAssetGroupCulture(const FName & InAssetGroupName,const FString & InCultureName)
```

AST · строки 114–149

```
116 Объявляет — FCulturePtr NewCulture = GetCulture(InCultureName);
118 Если (NewCulture.IsValid())
120   Объявляет — TTuple<FName, FCulturePtr>* EntryToUpdate = CurrentAssetGroupCultures.FindByPredicate([InAssetGroupName](const TTuple<FName, FCulturePtr>& InCurrentAssetGroupCulturePair) { return InCurrentAssetGroupCulturePair.Key == InAssetGroupName; });
125   Объявляет — bool bChangedCulture = false;
126   Если (EntryToUpdate)
128     Если (EntryToUpdate->Value != NewCulture)
130       Записывает в bChangedCulture значение true
131       Записывает в EntryToUpdate->Value значение NewCulture
134   Иначе
136     Записывает в bChangedCulture значение true
137     Вызывает CurrentAssetGroupCultures.Add(MakeTuple(InAssetGroupName, NewCulture))
140   Если (bChangedCulture)
142     Вызывает BroadcastCultureChanged()
145   Возвращает true
148 Возвращает false
```

<a id="sym-1195297"></a>

## FInternationalization::SetCurrentAssetGroupCulture::__anon7e8be0c60102

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 121 · function

```
FInternationalization::SetCurrentAssetGroupCulture::__anon7e8be0c60102(const TTuple<FName, FCulturePtr>& InCurrentAssetGroupCulturePair)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [InAssetGroupName]
122 Возвращает InCurrentAssetGroupCulturePair.Key == InAssetGroupName
```

<a id="sym-1195298"></a>

## FInternationalization::GetCurrentAssetGroupCulture

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 151 · function

```
FCultureRef FInternationalization::GetCurrentAssetGroupCulture(const FName & InAssetGroupName) const
```

AST · строки 151–161

```
153 Перебор — for (const TTuple<FName, FCulturePtr>& CurrentAssetGroupCulturePair : CurrentAssetGroupCultures)
155   Если (CurrentAssetGroupCulturePair.Key == InAssetGroupName)
157     Возвращает CurrentAssetGroupCulturePair.Value.ToSharedRef()
160 Возвращает GetCurrentLanguage()
```

<a id="sym-1195299"></a>

## FInternationalization::ClearCurrentAssetGroupCulture

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 163 · function

```
void FInternationalization::ClearCurrentAssetGroupCulture(const FName & InAssetGroupName)
```

AST · строки 163–169

```
165 Вызывает CurrentAssetGroupCultures.RemoveAll([InAssetGroupName](const TTuple<FName, FCulturePtr>& InCurrentAssetGroupCulturePair) { return InCurrentAssetGroupCulturePair.Key == InAssetGroupName; })
```

<a id="sym-1195300"></a>

## FInternationalization::ClearCurrentAssetGroupCulture::__anon7e8be0c60202

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 166 · function

```
FInternationalization::ClearCurrentAssetGroupCulture::__anon7e8be0c60202(const TTuple<FName, FCulturePtr>& InCurrentAssetGroupCulturePair)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [InAssetGroupName]
167 Возвращает InCurrentAssetGroupCulturePair.Key == InAssetGroupName
```

<a id="sym-1195301"></a>

## FInternationalization::GetCurrentCultures

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 171 · function

```
TArray<FCultureRef> FInternationalization::GetCurrentCultures(const bool bIncludeLanguage,const bool bIncludeLocale,const bool bIncludeAssetGroups) const
```

AST · строки 171–194

```
173 Объявляет — TArray<FCultureRef> CurrentCultures;
175 Если (bIncludeLanguage)
177   Вызывает CurrentCultures.AddUnique(CurrentLanguage.ToSharedRef())
180 Если (bIncludeLocale)
182   Вызывает CurrentCultures.AddUnique(CurrentLocale.ToSharedRef())
185 Если (bIncludeAssetGroups)
187   Перебор — for (const TTuple<FName, FCulturePtr>& CurrentAssetGroupCulturePair : CurrentAssetGroupCultures)
189     Вызывает CurrentCultures.AddUnique(CurrentAssetGroupCulturePair.Value.ToSharedRef())
193 Возвращает CurrentCultures
```

<a id="sym-1195302"></a>

## FInternationalization::BackupCultureState

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 196 · function

```
void FInternationalization::BackupCultureState(FCultureStateSnapshot & OutSnapshot) const
```

AST · строки 196–206

```
198 Записывает в OutSnapshot.Language значение CurrentLanguage->GetName()
199 Записывает в OutSnapshot.Locale значение CurrentLocale->GetName()
201 Вызывает OutSnapshot.AssetGroups.Reset(CurrentAssetGroupCultures.Num())
202 Перебор — for (const TTuple<FName, FCulturePtr>& CurrentAssetGroupCulturePair : CurrentAssetGroupCultures)
204   Вызывает OutSnapshot.AssetGroups.Add(MakeTuple(CurrentAssetGroupCulturePair.Key, CurrentAssetGroupCulturePair.Value->GetName()))
```

<a id="sym-1195303"></a>

## FInternationalization::RestoreCultureState

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 208 · function

```
void FInternationalization::RestoreCultureState(const FCultureStateSnapshot & InSnapshot)
```

AST · строки 208–263

```
210 Объявляет — bool bChangedCulture = false;
213 Если (!InSnapshot.Language.IsEmpty())
215   Объявляет — FCulturePtr NewCulture = GetCulture(InSnapshot.Language);
217   Если (NewCulture.IsValid())
219     Если (CurrentLanguage != NewCulture)
221       Записывает в bChangedCulture значение true
223       Записывает в CurrentLanguage значение NewCulture
225       Вызывает Implementation->HandleLanguageChanged(CurrentLanguage.ToSharedRef())
231 Если (!InSnapshot.Locale.IsEmpty())
233   Объявляет — FCulturePtr NewCulture = GetCulture(InSnapshot.Locale);
235   Если (NewCulture.IsValid())
237     Если (CurrentLocale != NewCulture)
239       Записывает в bChangedCulture значение true
241       Записывает в CurrentLocale значение NewCulture
247 Обновляет bChangedCulture операцией |= с CurrentAssetGroupCultures.Num() > 0
248 Вызывает CurrentAssetGroupCultures.Reset(InSnapshot.AssetGroups.Num())
249 Перебор — for (const auto& AssetGroupCultureNamePair : InSnapshot.AssetGroups)
251   Объявляет — FCulturePtr NewCulture = GetCulture(AssetGroupCultureNamePair.Value);
252   Если (NewCulture.IsValid())
254     Записывает в bChangedCulture значение true
255     Вызывает CurrentAssetGroupCultures.Add(MakeTuple(AssetGroupCultureNamePair.Key, NewCulture))
259 Если (bChangedCulture)
261   Вызывает BroadcastCultureChanged()
```

<a id="sym-1195304"></a>

## FInternationalization::GetCulture

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 265 · function

```
FCulturePtr FInternationalization::GetCulture(const FString & InCultureName)
```

Возвращает результат Implementation->GetCulture с аргументами InCultureName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает Implementation->GetCulture(InCultureName)
```

<a id="sym-1195305"></a>

## FInternationalization::Initialize

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 270 · function

```
void FInternationalization::Initialize()
```

AST · строки 270–285

```
272 Объявляет — static bool IsInitializing = false;
274 Если (IsInitialized() || IsInitializing)
276   Завершает вызов без значения
278 Объявляет — struct FInitializingGuard { FInitializingGuard() {IsInitializing = true;} ~FInitializingGuard() {IsInitializing = false;} } InitializingGuard;
284 Записывает в bIsInitialized значение Implementation->Initialize()
```

<a id="sym-1195306"></a>

## FInternationalization::Initialize::FInitializingGuard::FInitializingGuard

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 280 · function

```
FInternationalization::Initialize::FInitializingGuard::FInitializingGuard()
```

Выполняет присваивание IsInitializing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–280

```
280 Записывает в IsInitializing значение true
```

<a id="sym-1195307"></a>

## FInternationalization::Initialize::FInitializingGuard::~FInitializingGuard

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 281 · function

```
FInternationalization::Initialize::FInitializingGuard::~FInitializingGuard()
```

Выполняет присваивание IsInitializing из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–281

```
281 Записывает в IsInitializing значение false
```

<a id="sym-1195308"></a>

## FInternationalization::Terminate

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 287 · function

```
void FInternationalization::Terminate()
```

AST · строки 287–302

```
289 Вызывает CurrentLanguage.Reset()
290 Вызывает CurrentLocale.Reset()
291 Вызывает CurrentAssetGroupCultures.Reset()
293 Вызывает DefaultLanguage.Reset()
294 Вызывает DefaultLocale.Reset()
296 Вызывает CustomCultures.Reset()
297 Вызывает InvariantCulture.Reset()
299 Вызывает Implementation->Terminate()
301 Записывает в bIsInitialized значение false
```

<a id="sym-1195309"></a>

## FInternationalization::Leetify

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 305 · function

```
FString & FInternationalization::Leetify(FString & SourceString)
```

Границы Ctags · строки 305–407

```
307 Объявляет — static const TCHAR LeetifyTextStartMarker = TEXT('\x2021');
308 Объявляет — static const TCHAR LeetifyTextEndMarker = TEXT('\x2021');
309 Объявляет — static const TCHAR LeetifyArgumentStartMarker = TEXT('\x00AB');
310 Объявляет — static const TCHAR LeetifyArgumentEndMarker = TEXT('\x00BB');
311 Объявляет — static const TCHAR SourceArgumentStartMarker = TEXT('{');
312 Объявляет — static const TCHAR SourceArgumentEndMarker = TEXT('}');
313 Объявляет — static const TCHAR SourceEscapeMarker = TEXT('`');
315 Объявляет — auto LeetifyCharacter = [](const TCHAR InChar) -> TCHAR { switch (InChar) { case TEXT('A'): return TEXT('4'); case TEXT('a'): return TEXT('@'); case TEXT('B'): return TEXT('8'); case TEXT('b'): return TEXT('8'); case TEXT('E'): return TEXT('3'); case TEXT('e'): return TEXT('3'); case TEXT('G'): return TEXT('9'); case TEXT('g'): return TEXT('9'); case TEXT('I'): return TEXT('1'); case TEXT('i'): return TEXT('!'); case TEXT('O'): return TEXT('0'); case TEXT('o'): return TEXT('0'); case TEXT('S'): return TEXT('5'); case TEXT('s'): return TEXT('$'); case TEXT('T'): return TEXT('7'); case TEXT('t'): return TEXT('7'); case TEXT('Z'): return TEXT('2'); case TEXT('z'): return TEXT('2'); default: return InChar; } };
341 Если (SourceString.IsEmpty() || (SourceString.Len() >= 2 && SourceString[0] == LeetifyTextStartMarker && SourceString[SourceString.Len() - 1] == LeetifyTextEndMarker))
344   Возвращает SourceString
348 Объявляет — FString LeetifiedString;
349 Вызывает LeetifiedString.Reserve(SourceString.Len() + 18)
352 Вызывает LeetifiedString.AppendChar(LeetifyTextStartMarker)
356 Объявляет — bool bEscapeNextChar = false;
358 Объявляет — const int32 SourceStringLen = SourceString.Len();
359 Цикл — for (int32 SourceCharIndex = 0; SourceCharIndex < SourceStringLen; ++SourceCharIndex)
361   Объявляет — const TCHAR SourceChar = SourceString[SourceCharIndex];
363   Если (!bEscapeNextChar && SourceChar == SourceArgumentStartMarker)
365     Объявляет — const TCHAR* RawSourceStringPtr = SourceString.GetCharArray().GetData();
368     Объявляет — const TCHAR* ArgumentEndPtr = FCString::Strchr(RawSourceStringPtr + SourceCharIndex + 1, SourceArgumentEndMarker);
369     Если (ArgumentEndPtr)
371       Объявляет — const int32 ArgumentEndIndex = UE_PTRDIFF_TO_INT32(ArgumentEndPtr - RawSourceStringPtr);
374       Вызывает LeetifiedString.AppendChar(LeetifyArgumentStartMarker)
377       Вызывает check(ArgumentEndIndex >= SourceCharIndex)
378       Вызывает LeetifiedString.AppendChars(RawSourceStringPtr + SourceCharIndex, (ArgumentEndIndex - SourceCharIndex) + 1)
381       Вызывает LeetifiedString.AppendChar(LeetifyArgumentEndMarker)
384       Записывает в SourceCharIndex значение ArgumentEndIndex
385       Переходит к следующей итерации — continue;
389   Если (SourceChar == SourceEscapeMarker)
391     Записывает в bEscapeNextChar значение !bEscapeNextChar
393   Иначе
395     Записывает в bEscapeNextChar значение false
398   Вызывает LeetifiedString.AppendChar(LeetifyCharacter(SourceChar))
403 Вызывает LeetifiedString.AppendChar(LeetifyTextEndMarker)
405 Записывает в SourceString значение LeetifiedString
406 Возвращает SourceString
```

<a id="sym-1195310"></a>

## FInternationalization::Leetify::__anon7e8be0c60302

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 316 · function

```
TCHAR FInternationalization::Leetify::__anon7e8be0c60302(const TCHAR InChar)
```

Лямбда AST · строки 316–339

```
315 Захват лямбды — []
317 Выбор ветви — switch (InChar)
319   Ветка TEXT('A')
319     Возвращает TEXT('4')
320   Ветка TEXT('a')
320     Возвращает TEXT('@')
321   Ветка TEXT('B')
321     Возвращает TEXT('8')
322   Ветка TEXT('b')
322     Возвращает TEXT('8')
323   Ветка TEXT('E')
323     Возвращает TEXT('3')
324   Ветка TEXT('e')
324     Возвращает TEXT('3')
325   Ветка TEXT('G')
325     Возвращает TEXT('9')
326   Ветка TEXT('g')
326     Возвращает TEXT('9')
327   Ветка TEXT('I')
327     Возвращает TEXT('1')
328   Ветка TEXT('i')
328     Возвращает TEXT('!')
329   Ветка TEXT('O')
329     Возвращает TEXT('0')
330   Ветка TEXT('o')
330     Возвращает TEXT('0')
331   Ветка TEXT('S')
331     Возвращает TEXT('5')
332   Ветка TEXT('s')
332     Возвращает TEXT('$')
333   Ветка TEXT('T')
333     Возвращает TEXT('7')
334   Ветка TEXT('t')
334     Возвращает TEXT('7')
335   Ветка TEXT('Z')
335     Возвращает TEXT('2')
336   Ветка TEXT('z')
336     Возвращает TEXT('2')
337   Ветка default
337     Возвращает InChar
```

<a id="sym-1195311"></a>

## FInternationalization::LoadAllCultureData

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 410 · function

```
void FInternationalization::LoadAllCultureData()
```

AST · строки 410–414

```
412 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FInternationalization::LoadAllCultureData)
413 Вызывает Implementation->LoadAllCultureData()
```

<a id="sym-1195312"></a>

## FInternationalization::AddCustomCulture

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 416 · function

```
void FInternationalization::AddCustomCulture(const TSharedRef<ICustomCulture> & InCustomCulture)
```

AST · строки 416–419

```
418 Вызывает CustomCultures.Add(FCulture::Create(MakeUnique<FCustomCultureImplementation>(InCustomCulture)))
```

<a id="sym-1195313"></a>

## FInternationalization::GetCustomCulture

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 421 · function

```
FCulturePtr FInternationalization::GetCustomCulture(const FString & InCultureName) const
```

AST · строки 421–428

```
423 Объявляет — const FCultureRef* CulturePtr = CustomCultures.FindByPredicate([&InCultureName](const FCultureRef& InPotentialCulture) { return InPotentialCulture->GetName() == InCultureName; });
427 Возвращает CulturePtr ? FCulturePtr(*CulturePtr) : FCulturePtr()
```

<a id="sym-1195314"></a>

## FInternationalization::GetCustomCulture::__anon7e8be0c60402

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 424 · function

```
FInternationalization::GetCustomCulture::__anon7e8be0c60402(const FCultureRef& InPotentialCulture)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [&InCultureName]
425 Возвращает InPotentialCulture->GetName() == InCultureName
```

<a id="sym-1195315"></a>

## FInternationalization::IsCultureRemapped

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 430 · function

```
bool FInternationalization::IsCultureRemapped(const FString & Name,FString * OutMappedCulture)
```

Возвращает результат Implementation->IsCultureRemapped с аргументами Name, OutMappedCulture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает Implementation->IsCultureRemapped(Name, OutMappedCulture)
```

<a id="sym-1195316"></a>

## FInternationalization::IsCultureAllowed

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 435 · function

```
bool FInternationalization::IsCultureAllowed(const FString & Name)
```

Возвращает результат Implementation->IsCultureAllowed с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает Implementation->IsCultureAllowed(Name)
```

<a id="sym-1195317"></a>

## FInternationalization::RefreshCultureDisplayNames

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 440 · function

```
void FInternationalization::RefreshCultureDisplayNames(const TArray<FString> & InPrioritizedDisplayCultureNames)
```

Передаёт управление Implementation->RefreshCultureDisplayNames с аргументами InPrioritizedDisplayCultureNames. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает Implementation->RefreshCultureDisplayNames(InPrioritizedDisplayCultureNames)
```

<a id="sym-1195318"></a>

## FInternationalization::RefreshCachedConfigData

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 445 · function

```
void FInternationalization::RefreshCachedConfigData()
```

Передаёт управление Implementation->RefreshCachedConfigData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает Implementation->RefreshCachedConfigData()
```

<a id="sym-1195319"></a>

## FInternationalization::GetCultureNames

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 450 · function

```
void FInternationalization::GetCultureNames(TArray<FString> & CultureNames) const
```

Передаёт управление Implementation->GetCultureNames с аргументами CultureNames. Сам вызов записан как отдельная инструкция.

AST · строки 450–453

```
452 Вызывает Implementation->GetCultureNames(CultureNames)
```

<a id="sym-1195320"></a>

## FInternationalization::GetPrioritizedCultureNames

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 455 · function

```
TArray<FString> FInternationalization::GetPrioritizedCultureNames(const FString & Name)
```

Возвращает результат Implementation->GetPrioritizedCultureNames с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает Implementation->GetPrioritizedCultureNames(Name)
```

<a id="sym-1195321"></a>

## FInternationalization::GetAvailableCultures

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 460 · function

```
TArray<FCultureRef> FInternationalization::GetAvailableCultures(const TArray<FString> & InCultureNames,const bool bIncludeDerivedCultures)
```

AST · строки 460–500

```
462 Объявляет — TArray<FCultureRef> AvailableCultures;
465 Если (bIncludeDerivedCultures)
467   Объявляет — TArray<FString> CultureNames;
468   Вызывает GetCultureNames(CultureNames)
469   Перебор — for (const FString& CultureName : CultureNames)
471     Объявляет — FCulturePtr Culture = GetCulture(CultureName);
472     Если (Culture.IsValid())
474       Объявляет — const TArray<FString> PrioritizedParentCultureNames = Culture->GetPrioritizedParentCultureNames();
475       Перебор — for (const FString& PrioritizedParentCultureName : PrioritizedParentCultureNames)
477         Если (InCultureNames.Contains(PrioritizedParentCultureName) && IsCultureAllowed(Culture->GetName()))
479           Вызывает AvailableCultures.AddUnique(Culture.ToSharedRef())
480           Выходит из ближайшего цикла или switch — break;
487 Иначе
489   Перебор — for (const FString& CultureNames : InCultureNames)
491     Объявляет — FCulturePtr Culture = GetCulture(CultureNames);
492     Если (Culture.IsValid())
494       Вызывает AvailableCultures.AddUnique(Culture.ToSharedRef())
499 Возвращает AvailableCultures
```

<a id="sym-1195322"></a>

## FInternationalization::FInternationalization

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 502 · function

```
FInternationalization::FInternationalization()
```

AST · строки 502–506

```
503 Инициализирует — : Implementation(this)
505 Вызывает Initialize()
```

<a id="sym-1195323"></a>

## FInternationalization::~FInternationalization

Source/Runtime/Core/Private/Internationalization/Internationalization.cpp, строка 508 · function

```
FInternationalization::~FInternationalization()
```

AST · строки 508–514

```
510 Если (IsInitialized())
512   Вызывает Terminate()
```

<a id="sym-1195324"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Internationalization/InternationalizationArchive.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGatherArchiveObject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1195325"></a>

## FArchiveEntry::FArchiveEntry

Source/Runtime/Core/Private/Internationalization/InternationalizationArchive.cpp, строка 11 · function

```
FArchiveEntry::FArchiveEntry(const FLocKey & InNamespace,const FLocKey & InKey,const FLocItem & InSource,const FLocItem & InTranslation,TSharedPtr<FLocMetadataObject> InKeyMetadataObj,bool IsOptional)
```

AST · строки 11–22

```
12 Инициализирует — : Namespace(InNamespace) , Key(InKey) , Source(InSource) , Translation(InTranslation) , bIsOptional(IsOptional)
18 Если (InKeyMetadataObj.IsValid())
20   Записывает в KeyMetadataObj значение MakeShareable(new FLocMetadataObject(*InKeyMetadataObj))
```

<a id="sym-1195326"></a>

## FInternationalizationArchive::AddEntry

Source/Runtime/Core/Private/Internationalization/InternationalizationArchive.cpp, строка 24 · function

```
bool FInternationalizationArchive::AddEntry(const FLocKey & Namespace,const FLocKey & Key,const FLocItem & Source,const FLocItem & Translation,const TSharedPtr<FLocMetadataObject> KeyMetadataObj,const bool bOptional)
```

AST · строки 24–49

```
26 Если (Key.IsEmpty())
28   Возвращает false
31 Объявляет — TSharedPtr<FArchiveEntry> ExistingEntry = FindEntryByKey(Namespace, Key, KeyMetadataObj);
32 Если (ExistingEntry.IsValid() && ExistingEntry->Source == Source)
34   Возвращает (ExistingEntry->Translation == Translation)
37 Объявляет — TSharedRef<FArchiveEntry> NewEntry = MakeShareable(new FArchiveEntry(Namespace, Key, Source, Translation, KeyMetadataObj, bOptional));
38 Если (ExistingEntry.IsValid())
40   Вызывает UpdateEntry(ExistingEntry.ToSharedRef(), NewEntry)
42 Иначе
44   Вызывает EntriesBySourceText.Add(Source.Text, NewEntry)
45   Вызывает EntriesByKey.Add(Key, NewEntry)
48 Возвращает true
```

<a id="sym-1195327"></a>

## FInternationalizationArchive::AddEntry

Source/Runtime/Core/Private/Internationalization/InternationalizationArchive.cpp, строка 51 · function

```
bool FInternationalizationArchive::AddEntry(const TSharedRef<FArchiveEntry> & InEntry)
```

Возвращает результат AddEntry с аргументами InEntry->Namespace, InEntry->Key, InEntry->Source, InEntry->Translation, InEntry->KeyMetadataObj, InEntry->bIsOptional. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает AddEntry(InEntry->Namespace, InEntry->Key, InEntry->Source, InEntry->Translation, InEntry->KeyMetadataObj, InEntry->bIsOptional)
```

<a id="sym-1195328"></a>

## FInternationalizationArchive::UpdateEntry

Source/Runtime/Core/Private/Internationalization/InternationalizationArchive.cpp, строка 56 · function

```
void FInternationalizationArchive::UpdateEntry(const TSharedRef<FArchiveEntry> & OldEntry,const TSharedRef<FArchiveEntry> & NewEntry)
```

AST · строки 56–63

```
58 Вызывает EntriesBySourceText.RemoveSingle(OldEntry->Source.Text, OldEntry)
59 Вызывает EntriesBySourceText.Add(NewEntry->Source.Text, NewEntry)
61 Вызывает EntriesByKey.RemoveSingle(OldEntry->Key, OldEntry)
62 Вызывает EntriesByKey.Add(NewEntry->Key, NewEntry)
```

<a id="sym-1195329"></a>

## FInternationalizationArchive::SetTranslation

Source/Runtime/Core/Private/Internationalization/InternationalizationArchive.cpp, строка 65 · function

```
bool FInternationalizationArchive::SetTranslation(const FLocKey & Namespace,const FLocKey & Key,const FLocItem & Source,const FLocItem & Translation,const TSharedPtr<FLocMetadataObject> KeyMetadataObj)
```

AST · строки 65–83

```
67 Объявляет — TSharedPtr<FArchiveEntry> Entry = FindEntryByKey(Namespace, Key, KeyMetadataObj);
68 Если (Entry.IsValid())
70   Если (Entry->Source != Source)
72     Вызывает UpdateEntry(Entry.ToSharedRef(), MakeShareable(new FArchiveEntry(Namespace, Key, Source, Translation, KeyMetadataObj, Entry->bIsOptional)))
74   Иначе
76     Записывает в Entry->Translation значение Translation
79   Возвращает true
82 Возвращает false
```

<a id="sym-1195330"></a>

## FInternationalizationArchive::FindEntryByKey

Source/Runtime/Core/Private/Internationalization/InternationalizationArchive.cpp, строка 85 · function

```
TSharedPtr<FArchiveEntry> FInternationalizationArchive::FindEntryByKey(const FLocKey & Namespace,const FLocKey & Key,const TSharedPtr<FLocMetadataObject> KeyMetadataObj) const
```

AST · строки 85–114

```
87 Объявляет — TArray<TSharedRef<FArchiveEntry>, TInlineAllocator<4>> MatchingEntries;
88 Вызывает EntriesByKey.MultiFind(Key, MatchingEntries)
90 Перебор — for (const TSharedRef<FArchiveEntry>& Entry : MatchingEntries)
92   Если (Entry->Namespace == Namespace)
94     Если (!Entry->KeyMetadataObj.IsValid() && !KeyMetadataObj.IsValid())
96       Возвращает Entry
98     Иначе
98       Если ((KeyMetadataObj.IsValid() != Entry->KeyMetadataObj.IsValid()))
101         Если ((KeyMetadataObj.IsValid() && KeyMetadataObj->Values.Num() == 0) || (Entry->KeyMetadataObj.IsValid() && Entry->KeyMetadataObj->Values.Num() == 0))
103           Возвращает Entry
106       Иначе
106         Если (*Entry->KeyMetadataObj == *KeyMetadataObj)
108           Возвращает Entry
113 Возвращает nullptr
```

<a id="sym-1195331"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInternationalizationManifestObject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1195332"></a>

## FManifestContext::FManifestContext

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 11 · function

```
FManifestContext::FManifestContext(const FManifestContext & Other)
```

AST · строки 11–27

```
12 Инициализирует — : Key(Other.Key) , SourceLocation(Other.SourceLocation) , PlatformName(Other.PlatformName) , bIsOptional(Other.bIsOptional) , DevNotes(Other.DevNotes)
18 Если (Other.InfoMetadataObj.IsValid())
20   Записывает в InfoMetadataObj значение MakeShareable(new FLocMetadataObject(*Other.InfoMetadataObj))
23 Если (Other.KeyMetadataObj.IsValid())
25   Записывает в KeyMetadataObj значение MakeShareable(new FLocMetadataObject(*Other.KeyMetadataObj))
```

<a id="sym-1195333"></a>

## FManifestContext::operator =

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 29 · function

```
FManifestContext & FManifestContext::operator =(const FManifestContext & Other)
```

Границы Ctags · строки 29–51

```
31 Если (this != &Other)
33   Записывает в Key значение Other.Key
34   Записывает в SourceLocation значение Other.SourceLocation
35   Записывает в PlatformName значение Other.PlatformName
36   Записывает в bIsOptional значение Other.bIsOptional
37   Записывает в DevNotes значение Other.DevNotes
38   Вызывает InfoMetadataObj.Reset()
39   Вызывает KeyMetadataObj.Reset()
40   Если (Other.InfoMetadataObj.IsValid())
42     Записывает в InfoMetadataObj значение MakeShareable(new FLocMetadataObject(*(Other.InfoMetadataObj)))
45   Если (Other.KeyMetadataObj.IsValid())
47     Записывает в KeyMetadataObj значение MakeShareable(new FLocMetadataObject(*(Other.KeyMetadataObj)))
50 Возвращает *this
```

<a id="sym-1195334"></a>

## FManifestContext::operator ==

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 53 · function

```
bool FManifestContext::operator ==(const FManifestContext & Other) const
```

AST · строки 53–76

```
55 Если (Key == Other.Key)
57   Если (!KeyMetadataObj.IsValid() && !Other.KeyMetadataObj.IsValid())
59     Возвращает true
61   Иначе
61     Если (KeyMetadataObj.IsValid() != Other.KeyMetadataObj.IsValid())
64       Если ((KeyMetadataObj.IsValid() && KeyMetadataObj->Values.Num() == 0) || (Other.KeyMetadataObj.IsValid() && Other.KeyMetadataObj->Values.Num() == 0))
66         Возвращает true
68       Иначе
70         Возвращает false
73   Возвращает *(KeyMetadataObj) == *(Other.KeyMetadataObj)
75 Возвращает false
```

<a id="sym-1195335"></a>

## FManifestContext::operator <

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 78 · function

```
bool FManifestContext::operator <(const FManifestContext & Other) const
```

AST · строки 78–107

```
80 Объявляет — int32 Result = Key.Compare(Other.Key);
82 Объявляет — bool bResult = false;
83 Если (Result == -1)
85   Записывает в bResult значение true
87 Иначе
87   Если (Result == 0)
89     Если (KeyMetadataObj.IsValid() != Other.KeyMetadataObj.IsValid())
92       Если ((KeyMetadataObj.IsValid() && KeyMetadataObj->Values.Num() == 0) || (Other.KeyMetadataObj.IsValid() && Other.KeyMetadataObj->Values.Num() == 0))
94         Возвращает false
96       Иначе
98         Записывает в bResult значение Other.KeyMetadataObj.IsValid()
101     Иначе
101       Если (KeyMetadataObj.IsValid() && Other.KeyMetadataObj.IsValid())
103         Записывает в bResult значение (*(KeyMetadataObj) < *(Other.KeyMetadataObj))
106 Возвращает bResult
```

<a id="sym-1195336"></a>

## FLocItem::FLocItem

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 109 · function

```
FLocItem::FLocItem(const FLocItem & Other)
```

AST · строки 109–116

```
110 Инициализирует — : Text(Other.Text)
112 Если (Other.MetadataObj.IsValid())
114   Записывает в MetadataObj значение MakeShareable(new FLocMetadataObject(*Other.MetadataObj))
```

<a id="sym-1195337"></a>

## FLocItem::operator =

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 118 · function

```
FLocItem & FLocItem::operator =(const FLocItem & Other)
```

Границы Ctags · строки 118–131

```
120 Если (this != &Other)
122   Записывает в Text значение Other.Text
123   Вызывает MetadataObj.Reset()
125   Если (Other.MetadataObj.IsValid())
127     Записывает в MetadataObj значение MakeShareable(new FLocMetadataObject(*Other.MetadataObj))
130 Возвращает *this
```

<a id="sym-1195338"></a>

## FLocItem::operator ==

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 133 · function

```
bool FLocItem::operator ==(const FLocItem & Other) const
```

AST · строки 133–149

```
135 Если (Text.Equals(Other.Text, ESearchCase::CaseSensitive))
137   Если (!MetadataObj.IsValid() && !Other.MetadataObj.IsValid())
139     Возвращает true
141   Иначе
141     Если (MetadataObj.IsValid() != Other.MetadataObj.IsValid())
144       Возвращает ((MetadataObj.IsValid() && MetadataObj->Values.Num() == 0) || (Other.MetadataObj.IsValid() && Other.MetadataObj->Values.Num() == 0))
146   Возвращает *MetadataObj == *Other.MetadataObj
148 Возвращает false
```

<a id="sym-1195339"></a>

## FLocItem::operator <

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 151 · function

```
bool FLocItem::operator <(const FLocItem & Other) const
```

AST · строки 151–180

```
153 Объявляет — int32 Result = Text.Compare(Other.Text, ESearchCase::CaseSensitive);
155 Объявляет — bool bResult = false;
156 Если (Result == -1)
158   Записывает в bResult значение true
160 Иначе
160   Если (Result == 0)
162     Если (MetadataObj.IsValid() != Other.MetadataObj.IsValid())
165       Если ((MetadataObj.IsValid() && MetadataObj->Values.Num() == 0) || (Other.MetadataObj.IsValid() && Other.MetadataObj->Values.Num() == 0))
167         Возвращает false
169       Иначе
171         Записывает в bResult значение Other.MetadataObj.IsValid()
174     Иначе
174       Если (MetadataObj.IsValid() && Other.MetadataObj.IsValid())
176         Записывает в bResult значение (*MetadataObj < *Other.MetadataObj)
179 Возвращает bResult
```

<a id="sym-1195340"></a>

## FLocItem::IsExactMatch

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 182 · function

```
bool FLocItem::IsExactMatch(const FLocItem & Other) const
```

AST · строки 182–189

```
184 Если (Text.Equals(Other.Text, ESearchCase::CaseSensitive))
186   Возвращает FLocMetadataObject::IsMetadataExactMatch(MetadataObj.Get(), Other.MetadataObj.Get())
188 Возвращает false
```

<a id="sym-1195341"></a>

## FInternationalizationManifest::AddSource

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 191 · function

```
bool FInternationalizationManifest::AddSource(const FLocKey & Namespace,const FLocItem & Source,const FManifestContext & Context)
```

AST · строки 191–223

```
193 Если (Context.Key.IsEmpty())
195   Возвращает false
198 Объявляет — TSharedPtr<FManifestEntry> ExistingEntry = FindEntryByContext(Namespace, Context);
200 Если (ExistingEntry.IsValid())
202   Возвращает (Source.IsExactMatch(ExistingEntry->Source))
205 Записывает в ExistingEntry значение FindEntryBySource(Namespace, Source)
207 Если (ExistingEntry.IsValid() && !Source.IsExactMatch(ExistingEntry->Source))
209   Возвращает false
212 Если (!ExistingEntry.IsValid())
214   Объявляет — TSharedRef<FManifestEntry> NewEntry = MakeShareable(new FManifestEntry(Namespace, Source));
215   Вызывает EntriesBySourceText.Add(NewEntry->Source.Text, NewEntry)
217   Записывает в ExistingEntry значение NewEntry
220 Вызывает ExistingEntry->Contexts.Add(Context)
221 Вызывает EntriesByKey.Add(Context.Key, ExistingEntry.ToSharedRef())
222 Возвращает true
```

<a id="sym-1195342"></a>

## FInternationalizationManifest::UpdateEntry

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 225 · function

```
void FInternationalizationManifest::UpdateEntry(const TSharedRef<FManifestEntry> & OldEntry,TSharedRef<FManifestEntry> & NewEntry)
```

AST · строки 225–238

```
227 Перебор — for (const FManifestContext& Context : OldEntry->Contexts)
229   Вызывает EntriesByKey.RemoveSingle(Context.Key, OldEntry)
231 Перебор — for (const FManifestContext& Context : NewEntry->Contexts)
233   Вызывает EntriesByKey.Add(Context.Key, NewEntry)
236 Вызывает EntriesBySourceText.RemoveSingle(OldEntry->Source.Text, OldEntry)
237 Вызывает EntriesBySourceText.Add(NewEntry->Source.Text, NewEntry)
```

<a id="sym-1195343"></a>

## FInternationalizationManifest::FindEntryBySource

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 240 · function

```
TSharedPtr<FManifestEntry> FInternationalizationManifest::FindEntryBySource(const FLocKey & Namespace,const FLocItem & Source) const
```

AST · строки 240–254

```
242 Объявляет — TArray<TSharedRef<FManifestEntry>, TInlineAllocator<4>> MatchingEntries;
243 Вызывает EntriesBySourceText.MultiFind(Source.Text, /*OUT*/MatchingEntries)
245 Перебор — for (const TSharedRef<FManifestEntry>& Entry : MatchingEntries)
247   Если (Entry->Source == Source && Entry->Namespace == Namespace)
249     Возвращает Entry
253 Возвращает nullptr
```

<a id="sym-1195344"></a>

## FInternationalizationManifest::FindEntryByContext

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 256 · function

```
TSharedPtr<FManifestEntry> FInternationalizationManifest::FindEntryByContext(const FLocKey & Namespace,const FManifestContext & Context) const
```

AST · строки 256–276

```
258 Объявляет — TArray<TSharedRef<FManifestEntry>, TInlineAllocator<4>> MatchingEntries;
259 Вызывает EntriesByKey.MultiFind(Context.Key, MatchingEntries)
261 Перебор — for (const TSharedRef<FManifestEntry>& Entry : MatchingEntries)
263   Если (Entry->Namespace == Namespace)
265     Перебор — for (const FManifestContext& EntryContext : Entry->Contexts)
267       Если (EntryContext == Context)
269         Возвращает Entry
275 Возвращает nullptr
```

<a id="sym-1195345"></a>

## FInternationalizationManifest::FindEntryByKey

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 278 · function

```
TSharedPtr<FManifestEntry> FInternationalizationManifest::FindEntryByKey(const FLocKey & Namespace,const FLocKey & Key,const FString * SourceText) const
```

AST · строки 278–292

```
280 Объявляет — TArray<TSharedRef<FManifestEntry>, TInlineAllocator<4>> MatchingEntries;
281 Вызывает EntriesByKey.MultiFind(Key, MatchingEntries)
283 Перебор — for (const TSharedRef<FManifestEntry>& MatchingEntry : MatchingEntries)
285   Если (MatchingEntry->Namespace == Namespace && (!SourceText || MatchingEntry->Source.Text.Equals(*SourceText, ESearchCase::CaseSensitive)))
287     Возвращает MatchingEntry
291 Возвращает nullptr
```

<a id="sym-1195346"></a>

## FInternationalizationManifest::ClearEntries

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 294 · function

```
void FInternationalizationManifest::ClearEntries()
```

AST · строки 294–298

```
296 Вызывает EntriesBySourceText.Empty()
297 Вызывает EntriesByKey.Empty()
```

<a id="sym-1195347"></a>

## FManifestEntry::FindContext

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 300 · function

```
const FManifestContext * FManifestEntry::FindContext(const FLocKey & ContextKey,const TSharedPtr<FLocMetadataObject> & KeyMetadata) const
```

AST · строки 300–320

```
302 Перебор — for (const FManifestContext& Context : Contexts)
304   Если (Context.Key == ContextKey)
306     Если (Context.KeyMetadataObj.IsValid() != KeyMetadata.IsValid())
308       Переходит к следующей итерации — continue;
312     Если (!Context.KeyMetadataObj.IsValid() || *Context.KeyMetadataObj == *KeyMetadata)
314       Возвращает &Context
319 Возвращает nullptr
```

<a id="sym-1195348"></a>

## FManifestEntry::FindContextByKey

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 322 · function

```
const FManifestContext * FManifestEntry::FindContextByKey(const FLocKey & ContextKey) const
```

AST · строки 322–333

```
324 Перебор — for (const FManifestContext& Context : Contexts)
326   Если (Context.Key == ContextKey)
328     Возвращает &Context
332 Возвращает nullptr
```

<a id="sym-1195349"></a>

## FManifestEntry::MergeContextPlatformInfo

Source/Runtime/Core/Private/Internationalization/InternationalizationManifest.cpp, строка 335 · function

```
void FManifestEntry::MergeContextPlatformInfo(const FManifestContext & InContext)
```

AST · строки 335–365

```
337 Перебор — for (FManifestContext& Context : Contexts)
339   Если (Context.Key == InContext.Key)
341     Если (Context.KeyMetadataObj.IsValid() != InContext.KeyMetadataObj.IsValid())
343       Переходит к следующей итерации — continue;
347     Если (!Context.KeyMetadataObj.IsValid() || *Context.KeyMetadataObj == *InContext.KeyMetadataObj)
352       Если (!Context.PlatformName.IsNone() && Context.PlatformName != InContext.PlatformName)
354         Записывает в Context.PlatformName значение FName()
355         Вызывает Context.SourceLocation.Reset()
357       Если (InContext.PlatformName.IsNone() && Context.SourceLocation.IsEmpty())
360         Записывает в Context.SourceLocation значение InContext.SourceLocation
```

<a id="sym-1195350"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogInternationalizationMetadata,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1195351"></a>

## FLocMetadataValue::~FLocMetadataValue

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 21 · prototype

```
FLocMetadataValue::~FLocMetadataValue()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1195352"></a>

## FLocMetadataValue::ErrorMessage

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 23 · function

```
void FLocMetadataValue::ErrorMessage(const FString & InType)
```

AST · строки 23–26

```
25 Вызывает UE_LOGF(LogInternationalizationMetadata, Fatal, "LocMetadata Value of type '%ls' used as a '%ls'.", *GetTypeString(), *InType)
```

<a id="sym-1195353"></a>

## FLocMetadataObject::FLocMetadataObject

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 28 · function

```
FLocMetadataObject::FLocMetadataObject(const FLocMetadataObject & Other)
```

AST · строки 28–40

```
30 Цикл — for( auto KeyIter = Other.Values.CreateConstIterator(); KeyIter; ++KeyIter )
32   Объявляет — const FString& Key = (*KeyIter).Key;
33   Объявляет — const TSharedPtr< FLocMetadataValue > Value = (*KeyIter).Value;
35   Если ( Value.IsValid() )
37     Вызывает this->Values.Add( Key, Value->Clone() )
```

<a id="sym-1195354"></a>

## FLocMetadataObject::SetField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 42 · function

```
void FLocMetadataObject::SetField(const FString & FieldName,const TSharedPtr<FLocMetadataValue> & Value)
```

Передаёт управление this->Values.Add с аргументами  FieldName, Value . Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает this->Values.Add( FieldName, Value )
```

<a id="sym-1195355"></a>

## FLocMetadataObject::RemoveField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 47 · function

```
void FLocMetadataObject::RemoveField(const FString & FieldName)
```

Передаёт управление this->Values.Remove с аргументами FieldName. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает this->Values.Remove(FieldName)
```

<a id="sym-1195356"></a>

## FLocMetadataObject::GetStringField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 52 · function

```
FString FLocMetadataObject::GetStringField(const FString & FieldName)
```

AST · строки 52–55

```
54 Возвращает GetField<ELocMetadataType::String>(FieldName)->AsString()
```

<a id="sym-1195357"></a>

## FLocMetadataObject::SetStringField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 57 · function

```
void FLocMetadataObject::SetStringField(const FString & FieldName,const FString & StringValue)
```

AST · строки 57–60

```
59 Вызывает this->Values.Add( FieldName, MakeShareable(new FLocMetadataValueString(StringValue)) )
```

<a id="sym-1195358"></a>

## FLocMetadataObject::GetBoolField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 62 · function

```
bool FLocMetadataObject::GetBoolField(const FString & FieldName)
```

AST · строки 62–65

```
64 Возвращает GetField<ELocMetadataType::Boolean>(FieldName)->AsBool()
```

<a id="sym-1195359"></a>

## FLocMetadataObject::SetBoolField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 67 · function

```
void FLocMetadataObject::SetBoolField(const FString & FieldName,bool InValue)
```

AST · строки 67–70

```
69 Вызывает this->Values.Add( FieldName, MakeShareable( new FLocMetadataValueBoolean(InValue) ) )
```

<a id="sym-1195360"></a>

## FLocMetadataObject::GetArrayField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 72 · function

```
TArray<TSharedPtr<FLocMetadataValue>> FLocMetadataObject::GetArrayField(const FString & FieldName)
```

AST · строки 72–75

```
74 Возвращает GetField<ELocMetadataType::Array>(FieldName)->AsArray()
```

<a id="sym-1195361"></a>

## FLocMetadataObject::SetArrayField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 77 · function

```
void FLocMetadataObject::SetArrayField(const FString & FieldName,const TArray<TSharedPtr<FLocMetadataValue>> & Array)
```

AST · строки 77–80

```
79 Вызывает this->Values.Add( FieldName, MakeShareable( new FLocMetadataValueArray(Array) ) )
```

<a id="sym-1195362"></a>

## FLocMetadataObject::GetObjectField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 82 · function

```
TSharedPtr<FLocMetadataObject> FLocMetadataObject::GetObjectField(const FString & FieldName)
```

AST · строки 82–85

```
84 Возвращает GetField<ELocMetadataType::Object>(FieldName)->AsObject()
```

<a id="sym-1195363"></a>

## FLocMetadataObject::SetObjectField

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 87 · function

```
void FLocMetadataObject::SetObjectField(const FString & FieldName,const TSharedPtr<FLocMetadataObject> & LocMetadataObject)
```

AST · строки 87–93

```
89 Если (LocMetadataObject.IsValid())
91   Вызывает this->Values.Add( FieldName, MakeShareable(new FLocMetadataValueObject(LocMetadataObject.ToSharedRef())) )
```

<a id="sym-1195364"></a>

## FLocMetadataObject::operator =

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 95 · function

```
FLocMetadataObject & FLocMetadataObject::operator =(const FLocMetadataObject & Other)
```

Границы Ctags · строки 95–112

```
97 Если ( this != &Other )
99   Вызывает this->Values.Empty( Other.Values.Num() )
100   Цикл — for( auto KeyIter = Other.Values.CreateConstIterator(); KeyIter; ++KeyIter )
102     Объявляет — const FString& Key = (*KeyIter).Key;
103     Объявляет — const TSharedPtr< FLocMetadataValue > Value = (*KeyIter).Value;
105     Если ( Value.IsValid() )
107       Вызывает this->Values.Add( Key, Value->Clone() )
111 Возвращает *this
```

<a id="sym-1195365"></a>

## FLocMetadataObject::operator ==

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 114 · function

```
bool FLocMetadataObject::operator ==(const FLocMetadataObject & Other) const
```

AST · строки 114–147

```
116 Если ( Values.Num() != Other.Values.Num() )
118   Возвращает false
121 Цикл — for( auto KeyIter = Values.CreateConstIterator(); KeyIter; ++KeyIter )
123   Объявляет — const FString& Key = (*KeyIter).Key;
124   Объявляет — const TSharedPtr< FLocMetadataValue > Value = (*KeyIter).Value;
126   Объявляет — const TSharedPtr< FLocMetadataValue >* OtherValue = Other.Values.Find( Key );
128   Если ( OtherValue && (*OtherValue).IsValid() )
132     Если ( Key.StartsWith( COMPARISON_MODIFIER_PREFIX ) )
134       Переходит к следующей итерации — continue;
136     Иначе
136       Если ( Value->GetType() == (*OtherValue)->GetType() && *(Value) == *(*OtherValue) )
138         Переходит к следующей итерации — continue;
140       Иначе
142         Возвращает false
146 Возвращает true
```

<a id="sym-1195366"></a>

## FLocMetadataObject::IsExactMatch

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 150 · function

```
bool FLocMetadataObject::IsExactMatch(const FLocMetadataObject & Other) const
```

AST · строки 150–177

```
152 Если ( Values.Num() != Other.Values.Num() )
154   Возвращает false
157 Цикл — for( auto KeyIter = Values.CreateConstIterator(); KeyIter; ++KeyIter )
159   Объявляет — const FString& Key = (*KeyIter).Key;
160   Объявляет — const TSharedPtr< FLocMetadataValue > Value = (*KeyIter).Value;
162   Объявляет — const TSharedPtr< FLocMetadataValue >* OtherValue = Other.Values.Find( Key );
164   Если ( OtherValue && (*OtherValue).IsValid() )
166     Если ( Value->GetType() == (*OtherValue)->GetType() && *(Value) == *(*OtherValue) )
168       Переходит к следующей итерации — continue;
170     Иначе
172       Возвращает false
176 Возвращает true
```

<a id="sym-1195367"></a>

## FLocMetadataObject::operator <

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 179 · function

```
bool FLocMetadataObject::operator <(const FLocMetadataObject & Other) const
```

AST · строки 179–243

```
181 Объявляет — TArray< FString > MetaKeys;
182 Вызывает Values.GetKeys( MetaKeys )
184 Объявляет — TArray< FString > OtherMetaKeys;
185 Вызывает Other.Values.GetKeys( OtherMetaKeys )
187 Вызывает MetaKeys.Sort( TLess<FString>() )
188 Вызывает OtherMetaKeys.Sort( TLess<FString>() )
190 Цикл — for( int32 MetaKeyIdx = 0; MetaKeyIdx < MetaKeys.Num(); ++MetaKeyIdx )
192   Если ( MetaKeyIdx >= OtherMetaKeys.Num() )
195     Возвращает false
197   Иначе
197     Если ( MetaKeys[ MetaKeyIdx ] != OtherMetaKeys[ MetaKeyIdx ] )
199       Возвращает MetaKeys[ MetaKeyIdx ] < OtherMetaKeys[ MetaKeyIdx ]
203 Если ( OtherMetaKeys.Num() > MetaKeys.Num() )
206   Возвращает true
210 Цикл — for( int32 MetaKeyIdx = 0; MetaKeyIdx < MetaKeys.Num(); ++MetaKeyIdx )
212   Объявляет — const TSharedPtr< FLocMetadataValue >* Value = Values.Find( MetaKeys[ MetaKeyIdx ] );
213   Объявляет — const TSharedPtr< FLocMetadataValue >* OtherValue = Other.Values.Find( MetaKeys[ MetaKeyIdx ] );
215   Если ( !Value && !OtherValue )
217     Переходит к следующей итерации — continue;
219   Иначе
219     Если ( (Value == NULL) != (OtherValue == NULL) )
221       Возвращает (OtherValue == NULL)
224   Если ( !(*Value).IsValid() && !(*OtherValue).IsValid() )
226     Переходит к следующей итерации — continue;
228   Иначе
228     Если ( (*Value).IsValid() != (*OtherValue).IsValid() )
230       Возвращает (*OtherValue).IsValid()
232     Иначе
232       Если (*(*Value) < *(*OtherValue))
234         Возвращает true
236       Иначе
236         Если (!(*(*Value) == *(*OtherValue)) )
238           Возвращает false
242 Возвращает false
```

<a id="sym-1195368"></a>

## FLocMetadataObject::IsMetadataExactMatch

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 245 · function

```
bool FLocMetadataObject::IsMetadataExactMatch(const FLocMetadataObject * const MetadataA,const FLocMetadataObject * const MetadataB)
```

AST · строки 245–268

```
247 Если ( !MetadataA && !MetadataB )
249   Возвращает true
251 Иначе
251   Если ( (MetadataA != nullptr) != (MetadataB != nullptr) )
255     Если ( (MetadataA && MetadataA->Values.Num() == 0) || (MetadataB && MetadataB->Values.Num() == 0) )
258       Возвращает true
260     Иначе
262       Возвращает false
267 Возвращает MetadataA->IsExactMatch( *(MetadataB) )
```

<a id="sym-1195369"></a>

## FLocMetadataObject::ToString

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 270 · function

```
FString FLocMetadataObject::ToString() const
```

AST · строки 270–280

```
272 Объявляет — FString MemberList;
273 Перебор — for (const auto& Pair : Values)
275   Объявляет — const FString MemberName = Pair.Key;
276   Объявляет — const TSharedPtr<FLocMetadataValue> MemberValue = Pair.Value;
277   Обновляет MemberList операцией += с (MemberList.IsEmpty() ? TEXT("") : TEXT(",")) + MemberValue->ToString()
279 Возвращает FString::Printf(TEXT("{%s}"), *MemberList)
```

<a id="sym-1195370"></a>

## __anon93d171c70111::SerializeLocMetadataValue

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 284 · function

```
void __anon93d171c70111::SerializeLocMetadataValue(FStructuredArchive::FSlot Slot,TSharedPtr<FLocMetadataValue> & Value)
```

AST · строки 284–357

```
286 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
287 Объявляет — FArchive& BaseArchive = Slot.GetUnderlyingArchive();
289 Объявляет — bool bIsLoading = BaseArchive.IsLoading();
291 Если (bIsLoading)
293   Вызывает check(!Value.IsValid())
295 Иначе
297   Вызывает check(Value.IsValid())
300 Объявляет — ELocMetadataType MetaDataType = ELocMetadataType::None;
301 Если (!bIsLoading)
303   Записывает в MetaDataType значение Value->GetType()
306 Объявляет — int32 MetaDataTypeAsInt = static_cast<int32>(MetaDataType);
307 Операция — Record << SA_VALUE(TEXT("Type"), MetaDataTypeAsInt)
308 Записывает в MetaDataType значение static_cast<ELocMetadataType>(MetaDataTypeAsInt)
310 Объявляет — FStructuredArchive::FSlot ValueSlot = Record.EnterField(TEXT("Value"));
312 Выбор ветви — switch (MetaDataType)
314   Ветка ELocMetadataType::Array
315     Если (bIsLoading)
317       Записывает в Value значение MakeShareable(new FLocMetadataValueArray(ValueSlot))
319     Иначе
321       Вызывает FLocMetadataValueArray::Serialize(static_cast<FLocMetadataValueArray&>(*Value), ValueSlot)
323     Выходит из ближайшего цикла или switch — break;
324   Ветка ELocMetadataType::Boolean
325     Если (bIsLoading)
327       Записывает в Value значение MakeShareable(new FLocMetadataValueBoolean(ValueSlot))
329     Иначе
331       Вызывает FLocMetadataValueBoolean::Serialize(static_cast<FLocMetadataValueBoolean&>(*Value), ValueSlot)
333     Выходит из ближайшего цикла или switch — break;
334   Ветка ELocMetadataType::Object
335     Если (bIsLoading)
337       Записывает в Value значение MakeShareable(new FLocMetadataValueObject(ValueSlot))
339     Иначе
341       Вызывает FLocMetadataValueObject::Serialize(static_cast<FLocMetadataValueObject&>(*Value), ValueSlot)
343     Выходит из ближайшего цикла или switch — break;
344   Ветка ELocMetadataType::String
345     Если (bIsLoading)
347       Записывает в Value значение MakeShareable(new FLocMetadataValueString(ValueSlot))
349     Иначе
351       Вызывает FLocMetadataValueString::Serialize(static_cast<FLocMetadataValueString&>(*Value), ValueSlot)
353     Выходит из ближайшего цикла или switch — break;
354   Ветка default
355     Вызывает checkNoEntry()
```

<a id="sym-1195371"></a>

## operator <<

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 360 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FLocMetadataObject & Object)
```

AST · строки 360–401

```
362 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
363 Объявляет — int32 ValueCount = Object.Values.Num();
364 Операция — Record << SA_VALUE(TEXT("ValueCount"), ValueCount)
366 Объявляет — bool bIsLoading = Slot.GetArchiveState().IsLoading();
368 Если (bIsLoading)
370   Вызывает Object.Values.Reserve(ValueCount)
373 Объявляет — FStructuredArchive::FStream Stream = Record.EnterStream(TEXT("Values"));
374 Объявляет — TArray<FString> MapKeys;
375 Вызывает Object.Values.GetKeys(MapKeys)
376 Цикл — for (int32 i = 0; i < ValueCount; ++i)
378   Объявляет — FStructuredArchive::FRecord ValueRecord = Stream.EnterElement().EnterRecord();
380   Объявляет — FString Key;
382   Если (!bIsLoading)
384     Записывает в Key значение MapKeys[i]
387   Операция — ValueRecord << SA_VALUE(TEXT("Key"), Key)
389   Объявляет — FStructuredArchive::FSlot ValueSlot = ValueRecord.EnterField(TEXT("Value"));
390   Если (bIsLoading)
392     Объявляет — TSharedPtr<FLocMetadataValue> Value;
393     Вызывает SerializeLocMetadataValue(ValueSlot, Value)
394     Вызывает Object.Values.Add(Key, Value)
396   Иначе
398     Вызывает SerializeLocMetadataValue(ValueSlot, Object.Values[Key])
```

<a id="sym-1195372"></a>

## operator <<

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 403 · function

```
FArchive & operator <<(FArchive & Archive,FLocMetadataObject & Object)
```

Границы Ctags · строки 403–407

```
405 Операция — FStructuredArchiveFromArchive(Archive).GetSlot() << Object
406 Возвращает Archive
```

<a id="sym-1195373"></a>

## FLocMetadataValueString::EqualTo

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 409 · function

```
bool FLocMetadataValueString::EqualTo(const FLocMetadataValue & Other) const
```

AST · строки 409–413

```
411 Объявляет — const FLocMetadataValueString* OtherObj = (FLocMetadataValueString*) &Other;
412 Возвращает (Value == OtherObj->Value)
```

<a id="sym-1195374"></a>

## FLocMetadataValueString::LessThan

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 415 · function

```
bool FLocMetadataValueString::LessThan(const FLocMetadataValue & Other) const
```

AST · строки 415–419

```
417 Объявляет — const FLocMetadataValueString* OtherObj = (FLocMetadataValueString*) &Other;
418 Возвращает (Value < OtherObj->Value)
```

<a id="sym-1195375"></a>

## FLocMetadataValueString::Clone

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 421 · function

```
TSharedRef<FLocMetadataValue> FLocMetadataValueString::Clone() const
```

AST · строки 421–424

```
423 Возвращает MakeShareable( new FLocMetadataValueString( Value ) )
```

<a id="sym-1195376"></a>

## FLocMetadataValueString::FLocMetadataValueString

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 426 · function

```
FLocMetadataValueString::FLocMetadataValueString(FStructuredArchive::FSlot Slot)
```

AST · строки 426–430

```
428 Вызывает check(Slot.GetArchiveState().IsLoading())
429 Операция — Slot << Value
```

<a id="sym-1195377"></a>

## FLocMetadataValueString::Serialize

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 432 · function

```
void FLocMetadataValueString::Serialize(FLocMetadataValueString & Value,FStructuredArchive::FSlot Slot)
```

AST · строки 432–438

```
434 Вызывает check(!Slot.GetArchiveState().IsLoading())
436 Объявляет — FString StringValue = Value.Value;
437 Операция — Slot << StringValue
```

<a id="sym-1195378"></a>

## FLocMetadataValueBoolean::EqualTo

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 440 · function

```
bool FLocMetadataValueBoolean::EqualTo(const FLocMetadataValue & Other) const
```

AST · строки 440–444

```
442 Объявляет — const FLocMetadataValueBoolean* OtherObj = (FLocMetadataValueBoolean*) &Other;
443 Возвращает (Value == OtherObj->Value)
```

<a id="sym-1195379"></a>

## FLocMetadataValueBoolean::LessThan

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 446 · function

```
bool FLocMetadataValueBoolean::LessThan(const FLocMetadataValue & Other) const
```

AST · строки 446–450

```
448 Объявляет — const FLocMetadataValueBoolean* OtherObj = (FLocMetadataValueBoolean*) &Other;
449 Возвращает (Value != OtherObj->Value) ? (!Value) : false
```

<a id="sym-1195380"></a>

## FLocMetadataValueBoolean::Clone

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 452 · function

```
TSharedRef<FLocMetadataValue> FLocMetadataValueBoolean::Clone() const
```

AST · строки 452–455

```
454 Возвращает MakeShareable( new FLocMetadataValueBoolean( Value ) )
```

<a id="sym-1195381"></a>

## FLocMetadataValueBoolean::FLocMetadataValueBoolean

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 457 · function

```
FLocMetadataValueBoolean::FLocMetadataValueBoolean(FStructuredArchive::FSlot Slot)
```

AST · строки 457–462

```
459 Вызывает check(Slot.GetArchiveState().IsLoading())
461 Операция — Slot << Value
```

<a id="sym-1195382"></a>

## FLocMetadataValueBoolean::Serialize

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 464 · function

```
void FLocMetadataValueBoolean::Serialize(FLocMetadataValueBoolean & Value,FStructuredArchive::FSlot Slot)
```

AST · строки 464–470

```
466 Вызывает check(!Slot.GetArchiveState().IsLoading())
468 Объявляет — bool BoolValue = Value.Value;
469 Операция — Slot << BoolValue
```

<a id="sym-1195383"></a>

## FCompareMetadataValue::operator ()

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 474 · function

```
bool FCompareMetadataValue::operator ()(TSharedPtr<FLocMetadataValue> A,TSharedPtr<FLocMetadataValue> B) const
```

AST · строки 474–485

```
476 Если ( !A.IsValid() && !B.IsValid() )
478   Возвращает false
480 Иначе
480   Если ( A.IsValid() != B.IsValid() )
482     Возвращает B.IsValid()
484 Возвращает *A < *B
```

<a id="sym-1195384"></a>

## FLocMetadataValueArray::EqualTo

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 488 · function

```
bool FLocMetadataValueArray::EqualTo(const FLocMetadataValue & Other) const
```

AST · строки 488–512

```
490 Объявляет — const FLocMetadataValueArray* OtherObj = (FLocMetadataValueArray*) &Other;
492 Если ( Value.Num() != OtherObj->Value.Num() )
494   Возвращает false
497 Объявляет — TArray< TSharedPtr<FLocMetadataValue> > Sorted = Value;
498 Объявляет — TArray< TSharedPtr<FLocMetadataValue> > OtherSorted = OtherObj->Value;
500 Вызывает Sorted.Sort( FCompareMetadataValue() )
501 Вызывает OtherSorted.Sort( FCompareMetadataValue() )
503 Цикл — for( int32 idx = 0; idx < Sorted.Num(); ++idx )
505   Если ( !(*(Sorted[idx]) == *(OtherSorted[idx]) ) )
507     Возвращает false
511 Возвращает true
```

<a id="sym-1195385"></a>

## FLocMetadataValueArray::LessThan

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 514 · function

```
bool FLocMetadataValueArray::LessThan(const FLocMetadataValue & Other) const
```

AST · строки 514–542

```
516 Объявляет — const FLocMetadataValueArray* OtherObj = (FLocMetadataValueArray*) &Other;
518 Объявляет — TArray< TSharedPtr<FLocMetadataValue> > Sorted = Value;
519 Объявляет — TArray< TSharedPtr<FLocMetadataValue> > OtherSorted = OtherObj->Value;
521 Вызывает Sorted.Sort( FCompareMetadataValue() )
522 Вызывает OtherSorted.Sort( FCompareMetadataValue() )
524 Цикл — for( int32 idx = 0; idx < Sorted.Num(); ++idx )
526   Если ( idx >= OtherSorted.Num() )
528     Возвращает false
530   Иначе
530     Если ( !( *(Sorted[idx]) == *(OtherSorted[idx]) ) )
532       Возвращает *(Sorted[idx]) < *(OtherSorted[idx])
536 Если ( OtherSorted.Num() > Sorted.Num() )
538   Возвращает true
541 Возвращает false
```

<a id="sym-1195386"></a>

## FLocMetadataValueArray::Clone

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 544 · function

```
TSharedRef<FLocMetadataValue> FLocMetadataValueArray::Clone() const
```

AST · строки 544–552

```
546 Объявляет — TArray< TSharedPtr<FLocMetadataValue> > NewValue;
547 Цикл — for( auto Iter = Value.CreateConstIterator(); Iter; ++Iter )
549   Вызывает NewValue.Add( (*Iter)->Clone() )
551 Возвращает MakeShareable( new FLocMetadataValueArray( NewValue ) )
```

<a id="sym-1195387"></a>

## FLocMetadataValueArray::ToString

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 554 · function

```
FString FLocMetadataValueArray::ToString() const
```

AST · строки 554–562

```
556 Объявляет — FString ElementList;
557 Перебор — for (const TSharedPtr<FLocMetadataValue>& Element : Value)
559   Обновляет ElementList операцией += с (ElementList.IsEmpty() ? TEXT("") : TEXT(",")) + Element->ToString()
561 Возвращает FString::Printf(TEXT("[%s]"), *ElementList)
```

<a id="sym-1195388"></a>

## FLocMetadataValueArray::FLocMetadataValueArray

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 564 · function

```
FLocMetadataValueArray::FLocMetadataValueArray(FStructuredArchive::FSlot Slot)
```

AST · строки 564–576

```
566 Вызывает check(Slot.GetArchiveState().IsLoading())
568 Объявляет — int32 ElementCount;
569 Объявляет — FStructuredArchive::FArray Array = Slot.EnterArray(ElementCount);
570 Вызывает Value.SetNum(ElementCount)
572 Перебор — for (TSharedPtr<FLocMetadataValue>& Element : Value)
574   Вызывает SerializeLocMetadataValue(Array.EnterElement(), Element)
```

<a id="sym-1195389"></a>

## FLocMetadataValueArray::Serialize

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 578 · function

```
void FLocMetadataValueArray::Serialize(FLocMetadataValueArray & Value,FStructuredArchive::FSlot Slot)
```

AST · строки 578–589

```
580 Вызывает check(!Slot.GetArchiveState().IsLoading())
582 Объявляет — int32 ElementCount = Value.Value.Num();
583 Объявляет — FStructuredArchive::FArray Array = Slot.EnterArray(ElementCount);
585 Перебор — for (TSharedPtr<FLocMetadataValue>& Element : Value.Value)
587   Вызывает SerializeLocMetadataValue(Array.EnterElement(), Element)
```

<a id="sym-1195390"></a>

## FLocMetadataValueObject::EqualTo

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 591 · function

```
bool FLocMetadataValueObject::EqualTo(const FLocMetadataValue & Other) const
```

AST · строки 591–603

```
593 Объявляет — const FLocMetadataValueObject* OtherObj = (FLocMetadataValueObject*) &Other;
594 Если ( !Value.IsValid() && !OtherObj->Value.IsValid() )
596   Возвращает true
598 Иначе
598   Если ( Value.IsValid() != OtherObj->Value.IsValid() )
600     Возвращает false
602 Возвращает *(Value) == *(OtherObj->Value)
```

<a id="sym-1195391"></a>

## FLocMetadataValueObject::LessThan

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 605 · function

```
bool FLocMetadataValueObject::LessThan(const FLocMetadataValue & Other) const
```

AST · строки 605–617

```
607 Объявляет — const FLocMetadataValueObject* OtherObj = (FLocMetadataValueObject*) &Other;
608 Если ( !Value.IsValid() && !OtherObj->Value.IsValid() )
610   Возвращает false
612 Иначе
612   Если ( Value.IsValid() != OtherObj->Value.IsValid() )
614     Возвращает OtherObj->Value.IsValid()
616 Возвращает *(Value) < *(OtherObj->Value)
```

<a id="sym-1195392"></a>

## FLocMetadataValueObject::Clone

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 619 · function

```
TSharedRef<FLocMetadataValue> FLocMetadataValueObject::Clone() const
```

AST · строки 619–623

```
621 Объявляет — TSharedRef<FLocMetadataObject> NewLocMetadataObject = MakeShareable( new FLocMetadataObject( *(this->Value) ) );
622 Возвращает MakeShareable( new FLocMetadataValueObject( NewLocMetadataObject ) )
```

<a id="sym-1195393"></a>

## FLocMetadataValueObject::ToString

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 625 · function

```
FString FLocMetadataValueObject::ToString() const
```

Возвращает результат Value->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает Value->ToString()
```

<a id="sym-1195394"></a>

## FLocMetadataValueObject::FLocMetadataValueObject

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 630 · function

```
FLocMetadataValueObject::FLocMetadataValueObject(FStructuredArchive::FSlot Slot)
```

AST · строки 630–636

```
631 Инициализирует — : Value(new FLocMetadataObject)
633 Вызывает check(Slot.GetArchiveState().IsLoading())
635 Операция — Slot << *Value
```

<a id="sym-1195395"></a>

## FLocMetadataValueObject::Serialize

Source/Runtime/Core/Private/Internationalization/InternationalizationMetadata.cpp, строка 638 · function

```
void FLocMetadataValueObject::Serialize(FLocMetadataValueObject & Value,FStructuredArchive::FSlot Slot)
```

AST · строки 638–643

```
640 Вызывает check(!Slot.GetArchiveState().IsLoading())
642 Операция — Slot << *(Value.Value)
```

<a id="sym-1195396"></a>

## InternationalizationUtilities::SanitizeCultureCode

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 10 · function

```
FString InternationalizationUtilities::SanitizeCultureCode(const FString & InCultureCode)
```

AST · строки 10–31

```
12 Если (InCultureCode.IsEmpty())
14   Возвращает InCultureCode
18 Объявляет — FString SanitizedCultureCode = InCultureCode;
20 Вызывает SanitizedCultureCode.GetCharArray().RemoveAll([](const TCHAR InChar) { if (InChar != 0) { const bool bIsValid = (InChar >= TEXT('A') && InChar <= TEXT('Z')) || (InChar >= TEXT('a') && InChar <= TEXT('z')) || (InChar >= TEXT('0') && InChar <= TEXT('9')) || (InChar == TEXT('-')) || (InChar == TEXT('_')) || (InChar == TEXT('@')) || (InChar == TEXT(';')) || (InChar == TEXT('=')) || (InChar == TEXT('.')); return !bIsValid; } return false; })
30 Возвращает SanitizedCultureCode
```

<a id="sym-1195397"></a>

## InternationalizationUtilities::SanitizeCultureCode::__anon675b3dc20102

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 21 · function

```
InternationalizationUtilities::SanitizeCultureCode::__anon675b3dc20102(const TCHAR InChar)
```

Лямбда AST · строки 21–28

```
20 Захват лямбды — []
22 Если (InChar != 0)
24   Объявляет — const bool bIsValid = (InChar >= TEXT('A') && InChar <= TEXT('Z')) || (InChar >= TEXT('a') && InChar <= TEXT('z')) || (InChar >= TEXT('0') && InChar <= TEXT('9')) || (InChar == TEXT('-')) || (InChar == TEXT('_')) || (InChar == TEXT('@')) || (InChar == TEXT(';')) || (InChar == TEXT('=')) || (InChar == TEXT('.'));
25   Возвращает !bIsValid
27 Возвращает false
```

<a id="sym-1195398"></a>

## InternationalizationUtilities::SanitizeTimezoneCode

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 33 · function

```
FString InternationalizationUtilities::SanitizeTimezoneCode(const FString & InTimezoneCode)
```

AST · строки 33–63

```
35 Если (InTimezoneCode.IsEmpty())
37   Возвращает InTimezoneCode
41 Объявляет — FString SanitizedTimezoneCode = InTimezoneCode;
43 Объявляет — int32 NumValidChars = 0;
44 Вызывает SanitizedTimezoneCode.GetCharArray().RemoveAll([&NumValidChars](const TCHAR InChar) { if (InChar != 0) { if (InChar == TEXT('/')) { NumValidChars = 0; return false; } else { const bool bIsValid = (InChar >= TEXT('A') && InChar <= TEXT('Z')) || (InChar >= TEXT('a') && InChar <= TEXT('z')) || (InChar >= TEXT('0') && InChar <= TEXT('9')) || (InChar == TEXT(':')) || (InChar == TEXT('+')) || (InChar == TEXT('-')) || (InChar == TEXT('_')); return !bIsValid || ++NumValidChars > 14; } } return false; })
62 Возвращает SanitizedTimezoneCode
```

<a id="sym-1195399"></a>

## InternationalizationUtilities::SanitizeTimezoneCode::__anon675b3dc20202

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 45 · function

```
InternationalizationUtilities::SanitizeTimezoneCode::__anon675b3dc20202(const TCHAR InChar)
```

Лямбда AST · строки 45–60

```
44 Захват лямбды — [&NumValidChars]
46 Если (InChar != 0)
48   Если (InChar == TEXT('/'))
50     Записывает в NumValidChars значение 0
51     Возвращает false
53   Иначе
55     Объявляет — const bool bIsValid = (InChar >= TEXT('A') && InChar <= TEXT('Z')) || (InChar >= TEXT('a') && InChar <= TEXT('z')) || (InChar >= TEXT('0') && InChar <= TEXT('9')) || (InChar == TEXT(':')) || (InChar == TEXT('+')) || (InChar == TEXT('-')) || (InChar == TEXT('_'));
56     Возвращает !bIsValid || ++NumValidChars > 14
59 Возвращает false
```

<a id="sym-1195400"></a>

## InternationalizationUtilities::SanitizeCurrencyCode

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 65 · function

```
FString InternationalizationUtilities::SanitizeCurrencyCode(const FString & InCurrencyCode)
```

AST · строки 65–87

```
67 Если (InCurrencyCode.IsEmpty())
69   Возвращает InCurrencyCode
73 Объявляет — FString SanitizedCurrencyCode = InCurrencyCode;
75 Объявляет — int32 NumValidChars = 0;
76 Вызывает SanitizedCurrencyCode.GetCharArray().RemoveAll([&NumValidChars](const TCHAR InChar) { if (InChar != 0) { const bool bIsValid = IsValidCurencyCodeCharacter(InChar); return !bIsValid || ++NumValidChars > 3; } return false; })
86 Возвращает SanitizedCurrencyCode
```

<a id="sym-1195401"></a>

## InternationalizationUtilities::SanitizeCurrencyCode::__anon675b3dc20302

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 77 · function

```
InternationalizationUtilities::SanitizeCurrencyCode::__anon675b3dc20302(const TCHAR InChar)
```

Лямбда AST · строки 77–84

```
76 Захват лямбды — [&NumValidChars]
78 Если (InChar != 0)
80   Объявляет — const bool bIsValid = IsValidCurencyCodeCharacter(InChar);
81   Возвращает !bIsValid || ++NumValidChars > 3
83 Возвращает false
```

<a id="sym-1195402"></a>

## InternationalizationUtilities::GetCanonicalCultureName

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 89 · function

```
FString InternationalizationUtilities::GetCanonicalCultureName(const FString & Name,const FString & FallbackCulture,FInternationalization & I18N)
```

AST с фрагментами · строки 89–428

```
91 Объявляет — auto IsLanguageCode = [](const FString& InCode) { // Language codes must be 2 or 3 letters, or our special "LEET"/"keys" languages return InCode.Len() == 2 || InCode.Len() == 3 #if ENABLE_LOC_TESTING || InCode == FLeetCulture::StaticGetName() || InCode == FKeysCulture::StaticGetName() #endif ; };
103 Объявляет — auto IsScriptCode = [](const FString& InCode) { // Script codes must be 4 letters return InCode.Len() == 4; };
109 Объявляет — auto IsRegionCode = [](const FString& InCode) { // Region codes must be 2 or 3 letters return InCode.Len() == 2 || InCode.Len() == 3; };
115 Объявляет — auto ConditionLanguageCode = [](FString& InOutCode) { // Language codes are lowercase InOutCode.ToLowerInline(); };
121 Объявляет — auto ConditionScriptCode = [](FString& InOutCode) { // Script codes are titlecase InOutCode.ToLowerInline(); if (InOutCode.Len() > 0) { InOutCode[0] = FChar::ToUpper(InOutCode[0]); } };
131 Объявляет — auto ConditionRegionCode = [](FString& InOutCode) { // Region codes are uppercase InOutCode.ToUpperInline(); };
137 Объявляет — auto ConditionVariant = [](FString& InOutVariant) { // Variants are uppercase InOutVariant.ToUpperInline(); };
143 Объявляет — auto ConditionKeywordArgKey = [](FString& InOutKey) { static const FString ValidKeywords[] = { TEXT("calendar"), TEXT("collation"), TEXT("currency"), TEXT("numbers"), }; // Keyword argument keys are lowercase InOutKey.ToLowerInline(); // Only certain argument keys are accepted for (const FString& ValidKeyword : ValidKeywords) { if (InOutKey.Equals(ValidKeyword, ESearchCase::CaseSensitive)) { return; } } // Invalid key - clear it InOutKey.Reset(); };
168 Операция — enum class ENameTagType : uint8 { Language, Script, Region, Variant, }
176 Операция — struct FNameTag { FString Str; ENameTagType Type; }
182 Операция — struct FCanonizedTagData { const TCHAR* CanonizedNameTag; const TCHAR* KeywordArgKey; const TCHAR* KeywordArgValue; }
189 Объявляет — static const TSortedMap<FString, FCanonizedTagData> CanonizedTagMap = []() { TSortedMap<FString, FCanonizedTagData> TmpCanonizedTagMap; TmpCanonizedTagMap.Add(TEXT(""), { TEXT("en-US-POSIX"), nullptr, nullptr }); TmpCanonizedTagMap.Add(TEXT("c"), { TEXT("en-US-POSIX"), nullptr, nullptr }); TmpCanonizedTagMap.Add(TEXT("posix"), { TEXT("en-US-POSIX"), nullptr, nullptr }); TmpCanonizedTagMap.Add(TEXT("ca-ES-PREEURO"), { TEXT("ca-ES"), TEXT("currency"), TEXT("ESP") }); TmpCanonizedTagMap.Add(TEXT("de-AT-PREEURO"), { TEXT("de-AT"), TEXT("currency"), TEXT("ATS") }); TmpCanonizedTagMap.Add(TEXT("de-DE-PREEURO"), { TEXT("de-DE"), TEXT("currency"), TEXT("DEM") }); TmpCanonizedTagMap.Add(TEXT("de-LU-PREEURO"), { TEXT("de-LU"), TEXT("currency"), TEXT("LUF") }); TmpCanonizedTagMap.Add(TEXT("el-GR-PREEURO"), { TEXT("el-GR"), TEXT("currency"), TEXT("GRD") }); TmpCanonizedTagMap.Add(TEXT("en-BE-PREEURO"), { TEXT("en-BE"), TEXT("currency"), TEXT("BEF") }); TmpCanonizedTagMap.Add(TEXT("en-IE-PREEURO"), { TEXT("en-IE"), TEXT("currency"), TEXT("IEP") }); TmpCanonizedTagMap.Add(TEXT("es-ES-PREEURO"), { TEXT("es-ES"), TEXT("currency"), TEXT("ESP") }); TmpCanonizedTagMap.Add(TEXT("eu-ES-PREEURO"), { TEXT("eu-ES"), TEXT("currency"), TEXT("ESP") }); TmpCanonizedTagMap.Add(TEXT("fi-FI-PREEURO"), { TEXT("fi-FI"), TEXT("currency"), TEXT("FIM") }); TmpCanonizedTagMap.Add(TEXT("fr-BE-PREEURO"), { TEXT("fr-BE"), TEXT("currency"), TEXT("BEF") }); TmpCanonizedTagMap.Add(TEXT("fr-FR-PREEURO"), { TEXT("fr-FR"), TEXT("currency"), TEXT("FRF") }); TmpCanonizedTagMap.Add(TEXT("fr-LU-PREEURO"), { TEXT("fr-LU"), TEXT("currency"), TEXT("LUF") }); TmpCanonizedTagMap.Add(TEXT("ga-IE-PREEURO"), { TEXT("ga-IE"), TEXT("currency"), TEXT("IEP") }); TmpCanonizedTagMap.Add(TEXT("gl-ES-PREEURO"), { TEXT("gl-ES"), TEXT("currency"), TEXT("ESP") }); TmpCanonizedTagMap.Add(TEXT("it-IT-PREEURO"), { TEXT("it-IT"), TEXT("currency"), TEXT("ITL") }); TmpCanonizedTagMap.Add(TEXT("nl-BE-PREEURO"), { TEXT("nl-BE"), TEXT("currency"), TEXT("BEF") }); TmpCanonizedTagMap.Add(TEXT("nl-NL-PREEURO"), { TEXT("nl-NL"), TEXT("currency"), TEXT("NLG") }); TmpCanonizedTagMap.Add(TEXT("pt-PT-PREEURO"), { TEXT("pt-PT"), TEXT("currency"), TEXT("PTE") }); return TmpCanonizedTagMap; }();
217 Объявляет — static const TSortedMap<FString, FCanonizedTagData> VariantMap = []() { TSortedMap<FString, FCanonizedTagData> TmpVariantMap; TmpVariantMap.Add(TEXT("EURO"), { nullptr, TEXT("currency"), TEXT("EUR") }); return TmpVariantMap; }();
225 Объявляет — const FString SanitizedName = SanitizeCultureCode(Name);
228 Если (I18N.GetCustomCulture(SanitizedName))
230   Возвращает SanitizedName
234 Объявляет — TArray<FNameTag, TInlineAllocator<4>> ParsedNameTags;
235 Объявляет — TSortedMap<FString, FString, TInlineAllocator<4>> ParsedKeywords;
240 Объявляет — FString NameTag;
241 Объявляет — FString NameKeywords;
243 Объявляет — int32 NameKeywordsSplitIndex = INDEX_NONE;
244 Вызывает SanitizedName.FindChar(TEXT('@'), NameKeywordsSplitIndex)
246 Объявляет — int32 EncodingSplitIndex = INDEX_NONE;
247 Вызывает SanitizedName.FindChar(TEXT('.'), EncodingSplitIndex)
250 Объявляет — const int32 NameTagEndIndex = FMath::Min( NameKeywordsSplitIndex == INDEX_NONE ? SanitizedName.Len() : NameKeywordsSplitIndex, EncodingSplitIndex == INDEX_NONE ? SanitizedName.Len() : EncodingSplitIndex );
255 Записывает в NameTag значение SanitizedName.Left(NameTagEndIndex)
256 Вызывает NameTag.ReplaceCharInline(TEXT('_'), TEXT('-'), ESearchCase::CaseSensitive)
258 Если (NameKeywordsSplitIndex != INDEX_NONE)
260   Записывает в NameKeywords значение SanitizedName.Mid(NameKeywordsSplitIndex + 1)
265 Если (const FCanonizedTagData* CanonizedTagData = CanonizedTagMap.Find(NameTag))
267   Записывает в NameTag значение CanonizedTagData->CanonizedNameTag
268   Если (CanonizedTagData->KeywordArgKey && CanonizedTagData->KeywordArgValue)
270     Вызывает ParsedKeywords.Add(CanonizedTagData->KeywordArgKey, CanonizedTagData->KeywordArgValue)
276 Объявляет — int32 NameTagStartIndex = 0;
277 Объявляет — int32 NameTagEndIndex = 0;
278 Тело цикла — do
281   Цикл — for (; NameTagEndIndex < NameTag.Len() && NameTag[NameTagEndIndex] != TEXT('-'); ++NameTagEndIndex)
285   Объявляет — FString NameTagStr = NameTag.Mid(NameTagStartIndex, NameTagEndIndex - NameTagStartIndex);
286   Объявляет — const FCanonizedTagData* VariantTagData = nullptr;
289   Объявляет — ENameTagType NameTagType = ENameTagType::Variant;
290   Если (ParsedNameTags.Num() == 0 && IsLanguageCode(NameTagStr))
293     Записывает в NameTagType значение ENameTagType::Language
294     Вызывает ConditionLanguageCode(NameTagStr)
296   Иначе
296     Если (ParsedNameTags.Num() == 1 && ParsedNameTags.Last().Type == ENameTagType::Language && IsScriptCode(NameTagStr))
298       Записывает в NameTagType значение ENameTagType::Script
299       Вызывает ConditionScriptCode(NameTagStr)
301     Иначе
301       Если (ParsedNameTags.Num() > 0 && ParsedNameTags.Num() <= 2 && (ParsedNameTags.Last().Type == ENameTagType::Language || ParsedNameTags.Last().Type == ENameTagType::Script) && IsRegionCode(NameTagStr))
304         Записывает в NameTagType значение ENameTagType::Region
305         Вызывает ConditionRegionCode(NameTagStr)
307       Иначе
309         Вызывает ConditionVariant(NameTagStr)
310         Записывает в VariantTagData значение VariantMap.Find(NameTagStr)
313   Если (VariantTagData)
315     Вызывает check(VariantTagData->KeywordArgKey && VariantTagData->KeywordArgValue)
316     Вызывает ParsedKeywords.Add(VariantTagData->KeywordArgKey, VariantTagData->KeywordArgValue)
318   Иначе
318     Если (NameTagStr.Len() > 0)
320       Вызывает ParsedNameTags.Add({ MoveTemp(NameTagStr), NameTagType })
325   Записывает в NameTagStartIndex значение NameTagEndIndex + 1
326   Записывает в NameTagEndIndex значение NameTagStartIndex
278 Условие продолжения — (NameTagEndIndex < NameTag.Len())
332 Объявляет — TArray<FString> NameKeywordArgs;
333 Вызывает NameKeywords.ParseIntoArray(NameKeywordArgs, TEXT(";"))
335 Перебор — for (FString& NameKeywordArg : NameKeywordArgs)
337   Объявляет — int32 KeyValueSplitIndex = INDEX_NONE;
338   Вызывает NameKeywordArg.FindChar(TEXT('='), KeyValueSplitIndex)
340   Если (KeyValueSplitIndex == INDEX_NONE)
343     Вызывает ConditionVariant(NameKeywordArg)
344     Если (NameKeywordArg.Len() > 0)
346       Вызывает ParsedNameTags.Add({ MoveTemp(NameKeywordArg), ENameTagType::Variant })
349   Иначе
352     Объявляет — FString NameKeywordArgKey = NameKeywordArg.Left(KeyValueSplitIndex);
353     Вызывает ConditionKeywordArgKey(NameKeywordArgKey)
354     Объявляет — FString NameKeywordArgValue = NameKeywordArg.Mid(KeyValueSplitIndex + 1);
355     Если (NameKeywordArgKey.Len() > 0 && NameKeywordArgValue.Len() > 0)
357       Если (!ParsedKeywords.Contains(NameKeywordArgKey))
359         Вызывает ParsedKeywords.Add(MoveTemp(NameKeywordArgKey), MoveTemp(NameKeywordArgValue))
368 Объявляет — FString CanonicalName;
372 Если (ParsedNameTags.Num() > 0 && ParsedNameTags[0].Type == ENameTagType::Language)
374   Цикл — for (int32 NameTagIndex = 0; NameTagIndex < ParsedNameTags.Num(); ++NameTagIndex)
376     Объявляет — const FNameTag& NameTag = ParsedNameTags[NameTagIndex];
378     Выбор ветви — switch (NameTag.Type)
380       Ветка ENameTagType::Language
381         Записывает в CanonicalName значение NameTag.Str
382         Выходит из ближайшего цикла или switch — break;
384       Ветка ENameTagType::Script
385       Ветка ENameTagType::Region
386         Обновляет CanonicalName операцией += с TEXT('-')
387         Обновляет CanonicalName операцией += с NameTag.Str
388         Выходит из ближайшего цикла или switch — break;
390       Ветка ENameTagType::Variant
392         Если (ParsedNameTags.IsValidIndex(NameTagIndex - 1) && ParsedNameTags[NameTagIndex - 1].Type == ENameTagType::Language && !NameTag.Str.IsEmpty())
394           Обновляет CanonicalName операцией += с TEXT('-')
396         Обновляет CanonicalName операцией += с TEXT('-')
397         Обновляет CanonicalName операцией += с NameTag.Str
398         Выходит из ближайшего цикла или switch — break;
400       Ветка default
401         Выходит из ближайшего цикла или switch — break;
407 Если (CanonicalName.Len() > 0 && ParsedKeywords.Num() > 0)
409   Объявляет — TCHAR NextToken = TEXT('@');
410   Перебор — for (const auto& ParsedKeywordPair : ParsedKeywords)
412     Обновляет CanonicalName операцией += с NextToken
413     Записывает в NextToken значение TEXT(';')
415     Обновляет CanonicalName операцией += с ParsedKeywordPair.Key
416     Обновляет CanonicalName операцией += с TEXT('=')
417     Обновляет CanonicalName операцией += с ParsedKeywordPair.Value
422 Если (CanonicalName.IsEmpty())
424   Записывает в CanonicalName значение FallbackCulture
427 Возвращает CanonicalName
```

<a id="sym-1195403"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20402

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 92 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20402(const FString& InCode)
```

Лямбда AST с фрагментами · строки 92–101

```
91 Захват лямбды — []
94 Возвращает InCode.Len() == 2 || InCode.Len() == 3 #if ENABLE_LOC_TESTING || InCode == FLeetCulture::StaticGetName() || InCode == FKeysCulture::StaticGetName() #endif
```

<a id="sym-1195404"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20502

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 104 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20502(const FString& InCode)
```

Лямбда AST · строки 104–107

```
103 Захват лямбды — []
106 Возвращает InCode.Len() == 4
```

<a id="sym-1195405"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20602

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 110 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20602(const FString& InCode)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — []
112 Возвращает InCode.Len() == 2 || InCode.Len() == 3
```

<a id="sym-1195406"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20702

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 116 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20702(FString& InOutCode)
```

Лямбда AST · строки 116–119

```
115 Захват лямбды — []
118 Вызывает InOutCode.ToLowerInline()
```

<a id="sym-1195407"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20802

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 122 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20802(FString& InOutCode)
```

Лямбда AST · строки 122–129

```
121 Захват лямбды — []
124 Вызывает InOutCode.ToLowerInline()
125 Если (InOutCode.Len() > 0)
127   Записывает в InOutCode[0] значение FChar::ToUpper(InOutCode[0])
```

<a id="sym-1195408"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20902

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 132 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20902(FString& InOutCode)
```

Лямбда AST · строки 132–135

```
131 Захват лямбды — []
134 Вызывает InOutCode.ToUpperInline()
```

<a id="sym-1195409"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20a02

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 138 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20a02(FString& InOutVariant)
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — []
140 Вызывает InOutVariant.ToUpperInline()
```

<a id="sym-1195410"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20b02

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 144 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20b02(FString& InOutKey)
```

Лямбда AST · строки 144–166

```
143 Захват лямбды — []
145 Объявляет — static const FString ValidKeywords[] = { TEXT("calendar"), TEXT("collation"), TEXT("currency"), TEXT("numbers"), };
153 Вызывает InOutKey.ToLowerInline()
156 Перебор — for (const FString& ValidKeyword : ValidKeywords)
158   Если (InOutKey.Equals(ValidKeyword, ESearchCase::CaseSensitive))
160     Завершает вызов без значения
165 Вызывает InOutKey.Reset()
```

<a id="sym-1195411"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20c02

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 190 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20c02()
```

Лямбда AST · строки 190–215

```
189 Захват лямбды — []
191 Объявляет — TSortedMap<FString, FCanonizedTagData> TmpCanonizedTagMap;
192 Вызывает TmpCanonizedTagMap.Add(TEXT(""), { TEXT("en-US-POSIX"), nullptr, nullptr })
193 Вызывает TmpCanonizedTagMap.Add(TEXT("c"), { TEXT("en-US-POSIX"), nullptr, nullptr })
194 Вызывает TmpCanonizedTagMap.Add(TEXT("posix"), { TEXT("en-US-POSIX"), nullptr, nullptr })
195 Вызывает TmpCanonizedTagMap.Add(TEXT("ca-ES-PREEURO"), { TEXT("ca-ES"), TEXT("currency"), TEXT("ESP") })
196 Вызывает TmpCanonizedTagMap.Add(TEXT("de-AT-PREEURO"), { TEXT("de-AT"), TEXT("currency"), TEXT("ATS") })
197 Вызывает TmpCanonizedTagMap.Add(TEXT("de-DE-PREEURO"), { TEXT("de-DE"), TEXT("currency"), TEXT("DEM") })
198 Вызывает TmpCanonizedTagMap.Add(TEXT("de-LU-PREEURO"), { TEXT("de-LU"), TEXT("currency"), TEXT("LUF") })
199 Вызывает TmpCanonizedTagMap.Add(TEXT("el-GR-PREEURO"), { TEXT("el-GR"), TEXT("currency"), TEXT("GRD") })
200 Вызывает TmpCanonizedTagMap.Add(TEXT("en-BE-PREEURO"), { TEXT("en-BE"), TEXT("currency"), TEXT("BEF") })
201 Вызывает TmpCanonizedTagMap.Add(TEXT("en-IE-PREEURO"), { TEXT("en-IE"), TEXT("currency"), TEXT("IEP") })
202 Вызывает TmpCanonizedTagMap.Add(TEXT("es-ES-PREEURO"), { TEXT("es-ES"), TEXT("currency"), TEXT("ESP") })
203 Вызывает TmpCanonizedTagMap.Add(TEXT("eu-ES-PREEURO"), { TEXT("eu-ES"), TEXT("currency"), TEXT("ESP") })
204 Вызывает TmpCanonizedTagMap.Add(TEXT("fi-FI-PREEURO"), { TEXT("fi-FI"), TEXT("currency"), TEXT("FIM") })
205 Вызывает TmpCanonizedTagMap.Add(TEXT("fr-BE-PREEURO"), { TEXT("fr-BE"), TEXT("currency"), TEXT("BEF") })
206 Вызывает TmpCanonizedTagMap.Add(TEXT("fr-FR-PREEURO"), { TEXT("fr-FR"), TEXT("currency"), TEXT("FRF") })
207 Вызывает TmpCanonizedTagMap.Add(TEXT("fr-LU-PREEURO"), { TEXT("fr-LU"), TEXT("currency"), TEXT("LUF") })
208 Вызывает TmpCanonizedTagMap.Add(TEXT("ga-IE-PREEURO"), { TEXT("ga-IE"), TEXT("currency"), TEXT("IEP") })
209 Вызывает TmpCanonizedTagMap.Add(TEXT("gl-ES-PREEURO"), { TEXT("gl-ES"), TEXT("currency"), TEXT("ESP") })
210 Вызывает TmpCanonizedTagMap.Add(TEXT("it-IT-PREEURO"), { TEXT("it-IT"), TEXT("currency"), TEXT("ITL") })
211 Вызывает TmpCanonizedTagMap.Add(TEXT("nl-BE-PREEURO"), { TEXT("nl-BE"), TEXT("currency"), TEXT("BEF") })
212 Вызывает TmpCanonizedTagMap.Add(TEXT("nl-NL-PREEURO"), { TEXT("nl-NL"), TEXT("currency"), TEXT("NLG") })
213 Вызывает TmpCanonizedTagMap.Add(TEXT("pt-PT-PREEURO"), { TEXT("pt-PT"), TEXT("currency"), TEXT("PTE") })
214 Возвращает TmpCanonizedTagMap
```

<a id="sym-1195412"></a>

## InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20d02

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.cpp, строка 218 · function

```
InternationalizationUtilities::GetCanonicalCultureName::__anon675b3dc20d02()
```

Лямбда AST · строки 218–222

```
217 Захват лямбды — []
219 Объявляет — TSortedMap<FString, FCanonizedTagData> TmpVariantMap;
220 Вызывает TmpVariantMap.Add(TEXT("EURO"), { nullptr, TEXT("currency"), TEXT("EUR") })
221 Возвращает TmpVariantMap
```

<a id="sym-1195413"></a>

## InternationalizationUtilities::SanitizeCultureCode

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.h, строка 13 · prototype

```
FString InternationalizationUtilities::SanitizeCultureCode(const FString & InCultureCode)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195396)

Комментарий исходника

```
Sanitize the given culture code so that it is safe to use
```

<a id="sym-1195414"></a>

## InternationalizationUtilities::SanitizeTimezoneCode

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.h, строка 16 · prototype

```
FString InternationalizationUtilities::SanitizeTimezoneCode(const FString & InTimezoneCode)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195398)

Комментарий исходника

```
Sanitize the given timezone code so that it is safe to use
```

<a id="sym-1195415"></a>

## InternationalizationUtilities::SanitizeCurrencyCode

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.h, строка 19 · prototype

```
FString InternationalizationUtilities::SanitizeCurrencyCode(const FString & InCurrencyCode)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195400)

Комментарий исходника

```
Sanitize the given currency code so that it is safe to use
```

<a id="sym-1195416"></a>

## InternationalizationUtilities::IsValidCurencyCodeCharacter

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.h, строка 22 · function

```
bool InternationalizationUtilities::IsValidCurencyCodeCharacter(const TCHAR InChar)
```

AST · строки 22–25

```
24 Возвращает (InChar >= TEXT('A') && InChar <= TEXT('Z')) || (InChar >= TEXT('a') && InChar <= TEXT('z'))
```

<a id="sym-1195417"></a>

## InternationalizationUtilities::GetCanonicalCultureName

Source/Runtime/Core/Private/Internationalization/InternationalizationUtilities.h, строка 28 · prototype

```
FString InternationalizationUtilities::GetCanonicalCultureName(const FString & Name,const FString & FallbackCulture,FInternationalization & I18N)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195402)

Комментарий исходника

```
Get the canonical version of the given culture code (will also sanitize it)
```

<a id="sym-1195418"></a>

## FLegacyCamelCaseBreakIterator::TokenizeString

Source/Runtime/Core/Private/Internationalization/LegacyCamelCaseBreakIterator.cpp, строка 15 · prototype

```
void FLegacyCamelCaseBreakIterator::TokenizeString(FTokensArray & OutTokens)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195419)

<a id="sym-1195419"></a>

## FLegacyCamelCaseBreakIterator::TokenizeString

Source/Runtime/Core/Private/Internationalization/LegacyCamelCaseBreakIterator.cpp, строка 18 · function

```
void FLegacyCamelCaseBreakIterator::TokenizeString(FTokensArray & OutTokens)
```

AST · строки 18–47

```
20 Вызывает OutTokens.Empty(String.Len())
22 Цикл — for(int32 CurrentCharIndex = 0; CurrentCharIndex < String.Len(); ++CurrentCharIndex)
24   Объявляет — const TCHAR CurrentChar = String[CurrentCharIndex];
26   Объявляет — ETokenType TokenType = ETokenType::Other;
27   Если (FChar::IsLower(CurrentChar))
29     Записывает в TokenType значение ETokenType::Lowercase
31   Иначе
31     Если (FChar::IsUpper(CurrentChar))
33       Записывает в TokenType значение ETokenType::Uppercase
35     Иначе
35       Если (FChar::IsDigit(CurrentChar))
37         Записывает в TokenType значение ETokenType::Digit
40   Вызывает OutTokens.Emplace(FToken(TokenType, CurrentCharIndex))
43 Вызывает OutTokens.Emplace(FToken(ETokenType::Null, String.Len()))
46 Вызывает check(OutTokens.Num())
```

<a id="sym-1195420"></a>

## FBreakIterator::CreateCamelCaseBreakIterator

Source/Runtime/Core/Private/Internationalization/LegacyCamelCaseBreakIterator.cpp, строка 49 · function

```
TSharedRef<IBreakIterator> FBreakIterator::CreateCamelCaseBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 49–52

```
51 Возвращает MakeShareable(new FLegacyCamelCaseBreakIterator())
```

<a id="sym-1195421"></a>

## FLegacyCharacterBoundaryIterator::FLegacyCharacterBoundaryIterator

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 16 · prototype

```
FLegacyCharacterBoundaryIterator::FLegacyCharacterBoundaryIterator()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195431)

<a id="sym-1195422"></a>

## FLegacyCharacterBoundaryIterator::SetString

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 18 · prototype

```
void FLegacyCharacterBoundaryIterator::SetString(FString && InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195432)

<a id="sym-1195423"></a>

## FLegacyCharacterBoundaryIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 19 · prototype

```
void FLegacyCharacterBoundaryIterator::SetStringRef(FStringView InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195433)

<a id="sym-1195424"></a>

## FLegacyCharacterBoundaryIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 21 · prototype

```
int32 FLegacyCharacterBoundaryIterator::GetCurrentPosition() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195434)

<a id="sym-1195425"></a>

## FLegacyCharacterBoundaryIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 23 · prototype

```
int32 FLegacyCharacterBoundaryIterator::ResetToBeginning()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195435)

<a id="sym-1195426"></a>

## FLegacyCharacterBoundaryIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 24 · prototype

```
int32 FLegacyCharacterBoundaryIterator::ResetToEnd()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195436)

<a id="sym-1195427"></a>

## FLegacyCharacterBoundaryIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 26 · prototype

```
int32 FLegacyCharacterBoundaryIterator::MoveToPrevious()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195437)

<a id="sym-1195428"></a>

## FLegacyCharacterBoundaryIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 27 · prototype

```
int32 FLegacyCharacterBoundaryIterator::MoveToNext()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195438)

<a id="sym-1195429"></a>

## FLegacyCharacterBoundaryIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 28 · prototype

```
int32 FLegacyCharacterBoundaryIterator::MoveToCandidateBefore(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195439)

<a id="sym-1195430"></a>

## FLegacyCharacterBoundaryIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 29 · prototype

```
int32 FLegacyCharacterBoundaryIterator::MoveToCandidateAfter(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195440)

<a id="sym-1195431"></a>

## FLegacyCharacterBoundaryIterator::FLegacyCharacterBoundaryIterator

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 37 · function

```
FLegacyCharacterBoundaryIterator::FLegacyCharacterBoundaryIterator()
```

AST · строки 37–40

```
38 Инициализирует — : CurrentPosition(0)
39 Пустое тело функции.
```

<a id="sym-1195432"></a>

## FLegacyCharacterBoundaryIterator::SetString

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 42 · function

```
void FLegacyCharacterBoundaryIterator::SetString(FString && InString)
```

AST · строки 42–47

```
44 Записывает в InternalString значение MoveTemp(InString)
45 Записывает в String значение InternalString
46 Вызывает ResetToBeginning()
```

<a id="sym-1195433"></a>

## FLegacyCharacterBoundaryIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 49 · function

```
void FLegacyCharacterBoundaryIterator::SetStringRef(FStringView InString)
```

AST · строки 49–54

```
51 Вызывает InternalString.Reset()
52 Записывает в String значение InString
53 Вызывает ResetToBeginning()
```

<a id="sym-1195434"></a>

## FLegacyCharacterBoundaryIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 56 · function

```
int32 FLegacyCharacterBoundaryIterator::GetCurrentPosition() const
```

AST · строки 56–59

```
58 Возвращает CurrentPosition
```

<a id="sym-1195435"></a>

## FLegacyCharacterBoundaryIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 61 · function

```
int32 FLegacyCharacterBoundaryIterator::ResetToBeginning()
```

AST · строки 61–64

```
63 Возвращает CurrentPosition = 0
```

<a id="sym-1195436"></a>

## FLegacyCharacterBoundaryIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 66 · function

```
int32 FLegacyCharacterBoundaryIterator::ResetToEnd()
```

AST · строки 66–69

```
68 Возвращает CurrentPosition = String.Len()
```

<a id="sym-1195437"></a>

## FLegacyCharacterBoundaryIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 71 · function

```
int32 FLegacyCharacterBoundaryIterator::MoveToPrevious()
```

Возвращает результат MoveToCandidateBefore с аргументами CurrentPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает MoveToCandidateBefore(CurrentPosition)
```

<a id="sym-1195438"></a>

## FLegacyCharacterBoundaryIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 76 · function

```
int32 FLegacyCharacterBoundaryIterator::MoveToNext()
```

Возвращает результат MoveToCandidateAfter с аргументами CurrentPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает MoveToCandidateAfter(CurrentPosition)
```

<a id="sym-1195439"></a>

## FLegacyCharacterBoundaryIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 81 · function

```
int32 FLegacyCharacterBoundaryIterator::MoveToCandidateBefore(const int32 InIndex)
```

AST · строки 81–85

```
83 Записывает в CurrentPosition значение FMath::Clamp( InIndex - 1, 0, String.Len() )
84 Возвращает CurrentPosition >= InIndex ? INDEX_NONE : CurrentPosition
```

<a id="sym-1195440"></a>

## FLegacyCharacterBoundaryIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 87 · function

```
int32 FLegacyCharacterBoundaryIterator::MoveToCandidateAfter(const int32 InIndex)
```

AST · строки 87–91

```
89 Записывает в CurrentPosition значение FMath::Clamp( InIndex + 1, 0, String.Len() )
90 Возвращает CurrentPosition <= InIndex ? INDEX_NONE : CurrentPosition
```

<a id="sym-1195441"></a>

## FBreakIterator::CreateCharacterBoundaryIterator

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 93 · function

```
TSharedRef<IBreakIterator> FBreakIterator::CreateCharacterBoundaryIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 93–96

```
95 Возвращает MakeShareable(new FLegacyCharacterBoundaryIterator())
```

<a id="sym-1195442"></a>

## FBreakIterator::GetCharacterBoundaryIterator

Source/Runtime/Core/Private/Internationalization/LegacyCharacterBoundaryIterator.cpp, строка 98 · function

```
TSharedRef<IBreakIterator> FBreakIterator::GetCharacterBoundaryIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 98–108

```
100 Объявляет — static thread_local TSharedPtr<IBreakIterator> CachedCharacterBoundaryIterator;
101 Если (!CachedCharacterBoundaryIterator.IsValid())
103   Записывает в CachedCharacterBoundaryIterator значение MakeShareable(new FLegacyCharacterBoundaryIterator())
106 Вызывает check(CachedCharacterBoundaryIterator.IsValid())
107 Возвращает CachedCharacterBoundaryIterator.ToSharedRef()
```

<a id="sym-1195443"></a>

## FLegacyCultureImplementation::FLegacyCultureImplementation

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 10 · function

```
FLegacyCultureImplementation::FLegacyCultureImplementation(const FText & InDisplayName,const FString & InEnglishName,const int InKeyboardLayoutId,const int InLCID,const FString & InName,const FString & InNativeName,const FString & InUnrealLegacyThreeLetterISOLanguageName,const FString & InThreeLetterISOLanguageName,const FString & InTwoLetterISOLanguageName,const FDecimalNumberFormattingRules & InDecimalNumberFormattingRules,const FDecimalNumberFormattingRules & InPercentFormattingRules,const FDecimalNumberFormattingRules & InBaseCurrencyFormattingRules,bool InIsRightToLeft)
```

AST · строки 10–39

```
25 Инициализирует — : DisplayName(InDisplayName) , EnglishName(InEnglishName) , KeyboardLayoutId(InKeyboardLayoutId) , LCID(InLCID) , Name( InName ) , NativeName(InNativeName) , UnrealLegacyThreeLetterISOLanguageName( InUnrealLegacyThreeLetterISOLanguageName ) , ThreeLetterISOLanguageName( InThreeLetterISOLanguageName ) , TwoLetterISOLanguageName( InTwoLetterISOLanguageName ) , DecimalNumberFormattingRules( InDecimalNumberFormattingRules ) , PercentFormattingRules( InPercentFormattingRules ) , BaseCurrencyFormattingRules( InBaseCurrencyFormattingRules ) , bIsRightToLeft(InIsRightToLeft)
38 Пустое тело функции.
```

<a id="sym-1195444"></a>

## FLegacyCultureImplementation::GetDisplayName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 41 · function

```
FString FLegacyCultureImplementation::GetDisplayName() const
```

Возвращает результат DisplayName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает DisplayName.ToString()
```

<a id="sym-1195445"></a>

## FLegacyCultureImplementation::GetEnglishName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 46 · function

```
FString FLegacyCultureImplementation::GetEnglishName() const
```

AST · строки 46–49

```
48 Возвращает EnglishName
```

<a id="sym-1195446"></a>

## FLegacyCultureImplementation::GetKeyboardLayoutId

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 51 · function

```
int FLegacyCultureImplementation::GetKeyboardLayoutId() const
```

AST · строки 51–54

```
53 Возвращает KeyboardLayoutId
```

<a id="sym-1195447"></a>

## FLegacyCultureImplementation::GetLCID

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 56 · function

```
int FLegacyCultureImplementation::GetLCID() const
```

AST · строки 56–59

```
58 Возвращает LCID
```

<a id="sym-1195448"></a>

## FLegacyCultureImplementation::GetName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 61 · function

```
FString FLegacyCultureImplementation::GetName() const
```

AST · строки 61–64

```
63 Возвращает Name
```

<a id="sym-1195449"></a>

## FLegacyCultureImplementation::GetCanonicalName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 66 · function

```
FString FLegacyCultureImplementation::GetCanonicalName(const FString & Name,FInternationalization & I18N)
```

AST · строки 66–73

```
68 Если (!Name.IsEmpty())
70   Возвращает InternationalizationUtilities::GetCanonicalCultureName(Name, FString(), I18N)
72 Возвращает Name
```

<a id="sym-1195450"></a>

## FLegacyCultureImplementation::GetNativeName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 75 · function

```
FString FLegacyCultureImplementation::GetNativeName() const
```

AST · строки 75–78

```
77 Возвращает NativeName
```

<a id="sym-1195451"></a>

## FLegacyCultureImplementation::GetNativeLanguage

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 80 · function

```
FString FLegacyCultureImplementation::GetNativeLanguage() const
```

AST · строки 80–89

```
82 Объявляет — int32 LastBracket = INDEX_NONE;
83 Объявляет — int32 FirstBracket = INDEX_NONE;
84 Если ( NativeName.FindLastChar( TEXT(')'), LastBracket ) && NativeName.FindChar( TEXT('('), FirstBracket ) && LastBracket != FirstBracket )
86   Возвращает NativeName.Left( FirstBracket-1 )
88 Возвращает NativeName
```

<a id="sym-1195452"></a>

## FLegacyCultureImplementation::GetNativeRegion

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 91 · function

```
FString FLegacyCultureImplementation::GetNativeRegion() const
```

AST · строки 91–100

```
93 Объявляет — int32 LastBracket = INDEX_NONE;
94 Объявляет — int32 FirstBracket = INDEX_NONE;
95 Если ( NativeName.FindLastChar( TEXT(')'), LastBracket ) && NativeName.FindChar( TEXT('('), FirstBracket ) && LastBracket != FirstBracket )
97   Возвращает NativeName.Mid( FirstBracket+1, LastBracket-FirstBracket-1 )
99 Возвращает NativeName
```

<a id="sym-1195453"></a>

## FLegacyCultureImplementation::GetRegion

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 102 · function

```
FString FLegacyCultureImplementation::GetRegion() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FString()
```

<a id="sym-1195454"></a>

## FLegacyCultureImplementation::GetScript

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 107 · function

```
FString FLegacyCultureImplementation::GetScript() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает FString()
```

<a id="sym-1195455"></a>

## FLegacyCultureImplementation::GetVariant

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 112 · function

```
FString FLegacyCultureImplementation::GetVariant() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает FString()
```

<a id="sym-1195456"></a>

## FLegacyCultureImplementation::IsRightToLeft

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 117 · function

```
bool FLegacyCultureImplementation::IsRightToLeft() const
```

AST · строки 117–120

```
119 Возвращает bIsRightToLeft
```

<a id="sym-1195457"></a>

## FLegacyCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 122 · function

```
FString FLegacyCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName() const
```

AST · строки 122–125

```
124 Возвращает UnrealLegacyThreeLetterISOLanguageName
```

<a id="sym-1195458"></a>

## FLegacyCultureImplementation::GetThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 127 · function

```
FString FLegacyCultureImplementation::GetThreeLetterISOLanguageName() const
```

AST · строки 127–130

```
129 Возвращает ThreeLetterISOLanguageName
```

<a id="sym-1195459"></a>

## FLegacyCultureImplementation::GetTwoLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 132 · function

```
FString FLegacyCultureImplementation::GetTwoLetterISOLanguageName() const
```

AST · строки 132–135

```
134 Возвращает TwoLetterISOLanguageName
```

<a id="sym-1195460"></a>

## FLegacyCultureImplementation::GetDecimalNumberFormattingRules

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 137 · function

```
const FDecimalNumberFormattingRules & FLegacyCultureImplementation::GetDecimalNumberFormattingRules()
```

Границы Ctags · строки 137–140

```
139 Возвращает DecimalNumberFormattingRules
```

<a id="sym-1195461"></a>

## FLegacyCultureImplementation::GetPercentFormattingRules

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 142 · function

```
const FDecimalNumberFormattingRules & FLegacyCultureImplementation::GetPercentFormattingRules()
```

Границы Ctags · строки 142–145

```
144 Возвращает PercentFormattingRules
```

<a id="sym-1195462"></a>

## FLegacyCultureImplementation::GetCurrencyFormattingRules

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 147 · function

```
const FDecimalNumberFormattingRules & FLegacyCultureImplementation::GetCurrencyFormattingRules(const FString & InCurrencyCode)
```

Границы Ctags · строки 147–186

```
149 Объявляет — const bool bUseDefaultFormattingRules = InCurrencyCode.IsEmpty();
151 Если (bUseDefaultFormattingRules)
153   Возвращает BaseCurrencyFormattingRules
155 Иначе
157   Объявляет — UE::TScopeLock MapLock(UEAlternateCurrencyFormattingRulesCS);
159   Объявляет — auto FoundUEAlternateCurrencyFormattingRules = UEAlternateCurrencyFormattingRules.FindRef(InCurrencyCode);
160   Если (FoundUEAlternateCurrencyFormattingRules.IsValid())
162     Возвращает *FoundUEAlternateCurrencyFormattingRules
166 Объявляет — FDecimalNumberFormattingRules NewUECurrencyFormattingRules = BaseCurrencyFormattingRules;
167 Вызывает NewUECurrencyFormattingRules.NegativePrefixString.ReplaceInline(TEXT("$"), *InCurrencyCode, ESearchCase::CaseSensitive)
168 Вызывает NewUECurrencyFormattingRules.NegativeSuffixString.ReplaceInline(TEXT("$"), *InCurrencyCode, ESearchCase::CaseSensitive)
169 Вызывает NewUECurrencyFormattingRules.PositivePrefixString.ReplaceInline(TEXT("$"), *InCurrencyCode, ESearchCase::CaseSensitive)
170 Вызывает NewUECurrencyFormattingRules.PositiveSuffixString.ReplaceInline(TEXT("$"), *InCurrencyCode, ESearchCase::CaseSensitive)
173 Объявляет — UE::TScopeLock MapLock(UEAlternateCurrencyFormattingRulesCS);
176 Объявляет — auto FoundUEAlternateCurrencyFormattingRules = UEAlternateCurrencyFormattingRules.FindRef(InCurrencyCode);
177 Если (FoundUEAlternateCurrencyFormattingRules.IsValid())
179   Возвращает *FoundUEAlternateCurrencyFormattingRules
182 Записывает в FoundUEAlternateCurrencyFormattingRules значение MakeShareable(new FDecimalNumberFormattingRules(NewUECurrencyFormattingRules))
183 Вызывает UEAlternateCurrencyFormattingRules.Add(InCurrencyCode, FoundUEAlternateCurrencyFormattingRules)
184 Возвращает *FoundUEAlternateCurrencyFormattingRules
```

<a id="sym-1195463"></a>

## __anon7543f3490111::GetDefaultPluralForm

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 192 · function

```
ETextPluralForm __anon7543f3490111::GetDefaultPluralForm(T Val,const ETextPluralType PluralType)
```

AST · строки 192–217

```
194 Если (PluralType == ETextPluralType::Cardinal)
196   Возвращает (Val == 1) ? ETextPluralForm::One : ETextPluralForm::Other
198 Иначе
200   Вызывает check(PluralType == ETextPluralType::Ordinal)
202   Если (Val % 10 == 1 && Val % 100 != 11)
204     Возвращает ETextPluralForm::One
206   Если (Val % 10 == 2 && Val % 100 != 12)
208     Возвращает ETextPluralForm::Two
210   Если (Val % 10 == 3 && Val % 100 != 13)
212     Возвращает ETextPluralForm::Few
216 Возвращает ETextPluralForm::Other
```

<a id="sym-1195464"></a>

## FLegacyCultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 221 · function

```
ETextPluralForm FLegacyCultureImplementation::GetPluralForm(int32 Val,const ETextPluralType PluralType) const
```

AST · строки 221–225

```
223 Вызывает checkf(Val >= 0, TEXT("GetPluralFormImpl requires a positive value"))
224 Возвращает GetDefaultPluralForm(Val, PluralType)
```

<a id="sym-1195465"></a>

## FLegacyCultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 227 · function

```
ETextPluralForm FLegacyCultureImplementation::GetPluralForm(double Val,const ETextPluralType PluralType) const
```

AST · строки 227–231

```
229 Вызывает checkf(!FMath::IsNegativeOrNegativeZero(Val), TEXT("GetPluralFormImpl requires a positive value"))
230 Возвращает GetDefaultPluralForm((int64)Val, PluralType)
```

<a id="sym-1195466"></a>

## FLegacyCultureImplementation::GetValidPluralForms

Source/Runtime/Core/Private/Internationalization/LegacyCulture.cpp, строка 233 · function

```
const TArray<ETextPluralForm> & FLegacyCultureImplementation::GetValidPluralForms(const ETextPluralType PluralType) const
```

Границы Ctags · строки 233–253

```
235 Если (PluralType == ETextPluralType::Cardinal)
237   Объявляет — static const TArray<ETextPluralForm> PluralForms = TArrayBuilder<ETextPluralForm>() .Add(ETextPluralForm::One) .Add(ETextPluralForm::Other);
240   Возвращает PluralForms
242 Иначе
244   Вызывает check(PluralType == ETextPluralType::Ordinal)
246   Объявляет — static const TArray<ETextPluralForm> PluralForms = TArrayBuilder<ETextPluralForm>() .Add(ETextPluralForm::One) .Add(ETextPluralForm::Two) .Add(ETextPluralForm::Few) .Add(ETextPluralForm::Other);
251   Возвращает PluralForms
```

<a id="sym-1195467"></a>

## FLegacyCultureImplementation::FLegacyCultureImplementation

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 21 · prototype

```
FLegacyCultureImplementation::FLegacyCultureImplementation(const FText & InDisplayName,const FString & InEnglishName,const int InKeyboardLayoutId,const int InLCID,const FString & InName,const FString & InNativeName,const FString & InUnrealLegacyThreeLetterISOLanguageName,const FString & InThreeLetterISOLanguageName,const FString & InTwoLetterISOLanguageName,const FDecimalNumberFormattingRules & InDecimalNumberFormattingRules,const FDecimalNumberFormattingRules & InPercentFormattingRules,const FDecimalNumberFormattingRules & InBaseCurrencyFormattingRules,bool InIsRightToLeft)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195443)

<a id="sym-1195468"></a>

## FLegacyCultureImplementation::~FLegacyCultureImplementation

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 36 · prototype

```
FLegacyCultureImplementation::~FLegacyCultureImplementation()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1195469"></a>

## FLegacyCultureImplementation::GetDisplayName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 39 · prototype

```
FString FLegacyCultureImplementation::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195444)

Комментарий исходника

```
~ ICultureImplementation interface
```

<a id="sym-1195470"></a>

## FLegacyCultureImplementation::GetEnglishName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 40 · prototype

```
FString FLegacyCultureImplementation::GetEnglishName() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195445)

<a id="sym-1195471"></a>

## FLegacyCultureImplementation::GetKeyboardLayoutId

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 41 · prototype

```
int FLegacyCultureImplementation::GetKeyboardLayoutId() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195446)

<a id="sym-1195472"></a>

## FLegacyCultureImplementation::GetLCID

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 42 · prototype

```
int FLegacyCultureImplementation::GetLCID() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195447)

<a id="sym-1195473"></a>

## FLegacyCultureImplementation::GetName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 43 · prototype

```
FString FLegacyCultureImplementation::GetName() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195448)

<a id="sym-1195474"></a>

## FLegacyCultureImplementation::GetNativeName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 44 · prototype

```
FString FLegacyCultureImplementation::GetNativeName() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195450)

<a id="sym-1195475"></a>

## FLegacyCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 45 · prototype

```
FString FLegacyCultureImplementation::GetUnrealLegacyThreeLetterISOLanguageName() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195457)

<a id="sym-1195476"></a>

## FLegacyCultureImplementation::GetThreeLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 46 · prototype

```
FString FLegacyCultureImplementation::GetThreeLetterISOLanguageName() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195458)

<a id="sym-1195477"></a>

## FLegacyCultureImplementation::GetTwoLetterISOLanguageName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 47 · prototype

```
FString FLegacyCultureImplementation::GetTwoLetterISOLanguageName() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195459)

<a id="sym-1195478"></a>

## FLegacyCultureImplementation::GetNativeLanguage

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 48 · prototype

```
FString FLegacyCultureImplementation::GetNativeLanguage() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195451)

<a id="sym-1195479"></a>

## FLegacyCultureImplementation::GetNativeRegion

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 49 · prototype

```
FString FLegacyCultureImplementation::GetNativeRegion() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195452)

<a id="sym-1195480"></a>

## FLegacyCultureImplementation::GetRegion

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 50 · prototype

```
FString FLegacyCultureImplementation::GetRegion() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195453)

<a id="sym-1195481"></a>

## FLegacyCultureImplementation::GetScript

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 51 · prototype

```
FString FLegacyCultureImplementation::GetScript() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195454)

<a id="sym-1195482"></a>

## FLegacyCultureImplementation::GetVariant

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 52 · prototype

```
FString FLegacyCultureImplementation::GetVariant() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195455)

<a id="sym-1195483"></a>

## FLegacyCultureImplementation::IsRightToLeft

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 53 · prototype

```
bool FLegacyCultureImplementation::IsRightToLeft() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195456)

<a id="sym-1195484"></a>

## FLegacyCultureImplementation::GetDecimalNumberFormattingRules

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 54 · prototype

```
const FDecimalNumberFormattingRules & FLegacyCultureImplementation::GetDecimalNumberFormattingRules()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195460)

<a id="sym-1195485"></a>

## FLegacyCultureImplementation::GetPercentFormattingRules

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 55 · prototype

```
const FDecimalNumberFormattingRules & FLegacyCultureImplementation::GetPercentFormattingRules()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195461)

<a id="sym-1195486"></a>

## FLegacyCultureImplementation::GetCurrencyFormattingRules

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 56 · prototype

```
const FDecimalNumberFormattingRules & FLegacyCultureImplementation::GetCurrencyFormattingRules(const FString & InCurrencyCode)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195462)

<a id="sym-1195487"></a>

## FLegacyCultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 57 · prototype

```
ETextPluralForm FLegacyCultureImplementation::GetPluralForm(int32 Val,const ETextPluralType PluralType) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195464)

<a id="sym-1195488"></a>

## FLegacyCultureImplementation::GetPluralForm

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 58 · prototype

```
ETextPluralForm FLegacyCultureImplementation::GetPluralForm(double Val,const ETextPluralType PluralType) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195465)

<a id="sym-1195489"></a>

## FLegacyCultureImplementation::GetValidPluralForms

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 59 · prototype

```
const TArray<ETextPluralForm> & FLegacyCultureImplementation::GetValidPluralForms(const ETextPluralType PluralType) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195466)

<a id="sym-1195490"></a>

## FLegacyCultureImplementation::GetCanonicalName

Source/Runtime/Core/Private/Internationalization/LegacyCulture.h, строка 61 · prototype

```
FString FLegacyCultureImplementation::GetCanonicalName(const FString & Name,FInternationalization & I18N)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195449)

<a id="sym-1195491"></a>

## FLegacyInternationalization::FLegacyInternationalization

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 11 · function

```
FLegacyInternationalization::FLegacyInternationalization(FInternationalization * const InI18N)
```

AST · строки 11–15

```
12 Инициализирует — : I18N(InI18N)
13 Пустое тело функции.
```

<a id="sym-1195492"></a>

## FLegacyInternationalization::Initialize

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 17 · function

```
bool FLegacyInternationalization::Initialize()
```

AST · строки 17–31

```
19 Записывает в I18N->InvariantCulture значение FInvariantCulture::Create()
20 Записывает в I18N->DefaultLanguage значение I18N->InvariantCulture
21 Записывает в I18N->DefaultLocale значение I18N->InvariantCulture
22 Записывает в I18N->CurrentLanguage значение I18N->InvariantCulture
23 Записывает в I18N->CurrentLocale значение I18N->InvariantCulture
25 Ветка препроцессора — #if ENABLE_LOC_TESTING
26   Вызывает I18N->AddCustomCulture(MakeShared<FLeetCulture>(I18N->InvariantCulture.ToSharedRef()))
27   Вызывает I18N->AddCustomCulture(MakeShared<FKeysCulture>(I18N->InvariantCulture.ToSharedRef()))
30 Возвращает true
```

<a id="sym-1195493"></a>

## FLegacyInternationalization::Terminate

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 33 · function

```
void FLegacyInternationalization::Terminate()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1195494"></a>

## FLegacyInternationalization::LoadAllCultureData

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 37 · function

```
void FLegacyInternationalization::LoadAllCultureData()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1195495"></a>

## FLegacyInternationalization::IsCultureRemapped

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 41 · function

```
bool FLegacyInternationalization::IsCultureRemapped(const FString & Name,FString * OutMappedCulture)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–44

```
43 Возвращает false
```

<a id="sym-1195496"></a>

## FLegacyInternationalization::IsCultureAllowed

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 46 · function

```
bool FLegacyInternationalization::IsCultureAllowed(const FString & Name)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-1195497"></a>

## FLegacyInternationalization::RefreshCultureDisplayNames

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 51 · function

```
void FLegacyInternationalization::RefreshCultureDisplayNames(const TArray<FString> & InPrioritizedDisplayCultureNames)
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1195498"></a>

## FLegacyInternationalization::RefreshCachedConfigData

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 55 · function

```
void FLegacyInternationalization::RefreshCachedConfigData()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1195499"></a>

## FLegacyInternationalization::HandleLanguageChanged

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 59 · function

```
void FLegacyInternationalization::HandleLanguageChanged(const FCultureRef InNewLanguage)
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1195500"></a>

## FLegacyInternationalization::GetCultureNames

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 63 · function

```
void FLegacyInternationalization::GetCultureNames(TArray<FString> & CultureNames) const
```

AST · строки 63–71

```
65 Вызывает CultureNames.Reset(1 + I18N->CustomCultures.Num())
66 Вызывает CultureNames.Add(FString())
67 Перебор — for (const FCultureRef& CustomCulture : I18N->CustomCultures)
69   Вызывает CultureNames.Add(CustomCulture->GetName())
```

<a id="sym-1195501"></a>

## FLegacyInternationalization::GetPrioritizedCultureNames

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 73 · function

```
TArray<FString> FLegacyInternationalization::GetPrioritizedCultureNames(const FString & Name)
```

AST · строки 73–105

```
75 Объявляет — const FString CanonicalName = FCultureImplementation::GetCanonicalName(Name, *I18N);
76 Объявляет — TArray<FString> PrioritizedCultureNames;
78 Если (!CanonicalName.IsEmpty())
80   Объявляет — TArray<FString> CultureFragments;
81   Вызывает CanonicalName.ParseIntoArray(CultureFragments, TEXT("-"), true)
83   Выбор ветви — switch (CultureFragments.Num())
85     Ветка 1
86       Записывает в PrioritizedCultureNames значение FCulture::GetPrioritizedParentCultureNames(CultureFragments[0], FString(), FString())
87       Выходит из ближайшего цикла или switch — break;
88     Ветка 2
89       Записывает в PrioritizedCultureNames значение FCulture::GetPrioritizedParentCultureNames(CultureFragments[0], FString(), CultureFragments[1])
90       Выходит из ближайшего цикла или switch — break;
91     Ветка 3
92       Записывает в PrioritizedCultureNames значение FCulture::GetPrioritizedParentCultureNames(CultureFragments[0], CultureFragments[1], CultureFragments[2])
93       Выходит из ближайшего цикла или switch — break;
94     Ветка default
95       Выходит из ближайшего цикла или switch — break;
99 Если (PrioritizedCultureNames.Num() == 0)
101   Вызывает PrioritizedCultureNames.Add(CanonicalName)
104 Возвращает PrioritizedCultureNames
```

<a id="sym-1195502"></a>

## FLegacyInternationalization::GetCulture

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.cpp, строка 107 · function

```
FCulturePtr FLegacyInternationalization::GetCulture(const FString & Name)
```

AST · строки 107–115

```
109 Объявляет — FCulturePtr Culture = I18N->GetCustomCulture(Name);
110 Если (!Culture && Name.IsEmpty())
112   Записывает в Culture значение I18N->InvariantCulture
114 Возвращает Culture
```

<a id="sym-1195503"></a>

## FLegacyInternationalization::FLegacyInternationalization

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 16 · prototype

```
FLegacyInternationalization::FLegacyInternationalization(FInternationalization * const I18N)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195491)

<a id="sym-1195504"></a>

## FLegacyInternationalization::Initialize

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 18 · prototype

```
bool FLegacyInternationalization::Initialize()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195492)

<a id="sym-1195505"></a>

## FLegacyInternationalization::Terminate

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 19 · prototype

```
void FLegacyInternationalization::Terminate()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195493)

<a id="sym-1195506"></a>

## FLegacyInternationalization::LoadAllCultureData

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 21 · prototype

```
void FLegacyInternationalization::LoadAllCultureData()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195494)

<a id="sym-1195507"></a>

## FLegacyInternationalization::IsCultureRemapped

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 23 · prototype

```
bool FLegacyInternationalization::IsCultureRemapped(const FString & Name,FString * OutMappedCulture)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195495)

<a id="sym-1195508"></a>

## FLegacyInternationalization::IsCultureAllowed

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 24 · prototype

```
bool FLegacyInternationalization::IsCultureAllowed(const FString & Name)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195496)

<a id="sym-1195509"></a>

## FLegacyInternationalization::RefreshCultureDisplayNames

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 26 · prototype

```
void FLegacyInternationalization::RefreshCultureDisplayNames(const TArray<FString> & InPrioritizedDisplayCultureNames)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195497)

<a id="sym-1195510"></a>

## FLegacyInternationalization::RefreshCachedConfigData

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 27 · prototype

```
void FLegacyInternationalization::RefreshCachedConfigData()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195498)

<a id="sym-1195511"></a>

## FLegacyInternationalization::HandleLanguageChanged

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 29 · prototype

```
void FLegacyInternationalization::HandleLanguageChanged(const FCultureRef InNewLanguage)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195499)

<a id="sym-1195512"></a>

## FLegacyInternationalization::GetCultureNames

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 30 · prototype

```
void FLegacyInternationalization::GetCultureNames(TArray<FString> & CultureNames) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195500)

<a id="sym-1195513"></a>

## FLegacyInternationalization::GetPrioritizedCultureNames

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 31 · prototype

```
TArray<FString> FLegacyInternationalization::GetPrioritizedCultureNames(const FString & Name)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195501)

<a id="sym-1195514"></a>

## FLegacyInternationalization::GetCulture

Source/Runtime/Core/Private/Internationalization/LegacyInternationalization.h, строка 32 · prototype

```
FCulturePtr FLegacyInternationalization::GetCulture(const FString & Name)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195502)

<a id="sym-1195515"></a>

## FLegacyLineBreakIterator::FLegacyLineBreakIterator

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 16 · prototype

```
FLegacyLineBreakIterator::FLegacyLineBreakIterator()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195525)

<a id="sym-1195516"></a>

## FLegacyLineBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 18 · prototype

```
void FLegacyLineBreakIterator::SetString(FString && InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195526)

<a id="sym-1195517"></a>

## FLegacyLineBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 19 · prototype

```
void FLegacyLineBreakIterator::SetStringRef(FStringView InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195527)

<a id="sym-1195518"></a>

## FLegacyLineBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 21 · prototype

```
int32 FLegacyLineBreakIterator::GetCurrentPosition() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195528)

<a id="sym-1195519"></a>

## FLegacyLineBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 23 · prototype

```
int32 FLegacyLineBreakIterator::ResetToBeginning()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195529)

<a id="sym-1195520"></a>

## FLegacyLineBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 24 · prototype

```
int32 FLegacyLineBreakIterator::ResetToEnd()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195530)

<a id="sym-1195521"></a>

## FLegacyLineBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 26 · prototype

```
int32 FLegacyLineBreakIterator::MoveToPrevious()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195531)

<a id="sym-1195522"></a>

## FLegacyLineBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 27 · prototype

```
int32 FLegacyLineBreakIterator::MoveToNext()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195532)

<a id="sym-1195523"></a>

## FLegacyLineBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 28 · prototype

```
int32 FLegacyLineBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195533)

<a id="sym-1195524"></a>

## FLegacyLineBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 29 · prototype

```
int32 FLegacyLineBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195534)

<a id="sym-1195525"></a>

## FLegacyLineBreakIterator::FLegacyLineBreakIterator

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 37 · function

```
FLegacyLineBreakIterator::FLegacyLineBreakIterator()
```

AST · строки 37–40

```
38 Инициализирует — : CurrentPosition(0)
39 Пустое тело функции.
```

<a id="sym-1195526"></a>

## FLegacyLineBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 42 · function

```
void FLegacyLineBreakIterator::SetString(FString && InString)
```

AST · строки 42–47

```
44 Записывает в InternalString значение MoveTemp(InString)
45 Записывает в String значение InternalString
46 Вызывает ResetToBeginning()
```

<a id="sym-1195527"></a>

## FLegacyLineBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 49 · function

```
void FLegacyLineBreakIterator::SetStringRef(FStringView InString)
```

AST · строки 49–54

```
51 Вызывает InternalString.Reset()
52 Записывает в String значение InString
53 Вызывает ResetToBeginning()
```

<a id="sym-1195528"></a>

## FLegacyLineBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 56 · function

```
int32 FLegacyLineBreakIterator::GetCurrentPosition() const
```

AST · строки 56–59

```
58 Возвращает CurrentPosition
```

<a id="sym-1195529"></a>

## FLegacyLineBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 61 · function

```
int32 FLegacyLineBreakIterator::ResetToBeginning()
```

AST · строки 61–64

```
63 Возвращает CurrentPosition = 0
```

<a id="sym-1195530"></a>

## FLegacyLineBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 66 · function

```
int32 FLegacyLineBreakIterator::ResetToEnd()
```

AST · строки 66–69

```
68 Возвращает CurrentPosition = String.Len()
```

<a id="sym-1195531"></a>

## FLegacyLineBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 71 · function

```
int32 FLegacyLineBreakIterator::MoveToPrevious()
```

Возвращает результат MoveToCandidateBefore с аргументами CurrentPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает MoveToCandidateBefore(CurrentPosition)
```

<a id="sym-1195532"></a>

## FLegacyLineBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 76 · function

```
int32 FLegacyLineBreakIterator::MoveToNext()
```

Возвращает результат MoveToCandidateAfter с аргументами CurrentPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает MoveToCandidateAfter(CurrentPosition)
```

<a id="sym-1195533"></a>

## FLegacyLineBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 81 · function

```
int32 FLegacyLineBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

AST · строки 81–95

```
84 Цикл — for(CurrentPosition = FMath::Clamp( InIndex - 1, 0, String.Len() ); CurrentPosition >= 1; --CurrentPosition)
86   Объявляет — bool bPreviousCharWasWhitespace = FChar::IsWhitespace(String[CurrentPosition - 1]);
87   Объявляет — bool bCurrentCharIsWhiteSpace = FChar::IsWhitespace(String[CurrentPosition]);
88   Если (bPreviousCharWasWhitespace != bCurrentCharIsWhiteSpace)
90     Выходит из ближайшего цикла или switch — break;
94 Возвращает CurrentPosition >= InIndex ? INDEX_NONE : CurrentPosition
```

<a id="sym-1195534"></a>

## FLegacyLineBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 97 · function

```
int32 FLegacyLineBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

AST · строки 97–111

```
100 Цикл — for(CurrentPosition = FMath::Clamp( InIndex + 1, 0, String.Len() ); CurrentPosition < String.Len(); ++CurrentPosition)
102   Объявляет — bool bPreviousCharWasWhitespace = FChar::IsWhitespace(String[CurrentPosition - 1]);
103   Объявляет — bool bCurrentCharIsWhiteSpace = FChar::IsWhitespace(String[CurrentPosition]);
104   Если (bPreviousCharWasWhitespace != bCurrentCharIsWhiteSpace)
106     Выходит из ближайшего цикла или switch — break;
110 Возвращает (CurrentPosition <= InIndex) ? INDEX_NONE : CurrentPosition
```

<a id="sym-1195535"></a>

## FBreakIterator::CreateLineBreakIterator

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 113 · function

```
TSharedRef<IBreakIterator> FBreakIterator::CreateLineBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 113–116

```
115 Возвращает MakeShareable(new FLegacyLineBreakIterator())
```

<a id="sym-1195536"></a>

## FBreakIterator::GetLineBreakIterator

Source/Runtime/Core/Private/Internationalization/LegacyLineBreakIterator.cpp, строка 118 · function

```
TSharedRef<IBreakIterator> FBreakIterator::GetLineBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 118–128

```
120 Объявляет — static thread_local TSharedPtr<IBreakIterator> CachedLineBreakIterator;
121 Если (!CachedLineBreakIterator.IsValid())
123   Записывает в CachedLineBreakIterator значение MakeShareable(new FLegacyLineBreakIterator())
126 Вызывает check(CachedLineBreakIterator.IsValid())
127 Возвращает CachedLineBreakIterator.ToSharedRef()
```

<a id="sym-1195537"></a>

## FRegexPattern::FRegexPattern

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 14 · function

```
FRegexPattern::FRegexPattern(const FString & SourceString,ERegexPatternFlags Flags)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 14–17

```
15 Инициализирует — : Implementation(MakeShared<FRegexPatternImplementation>())
16 Пустое тело функции.
```

<a id="sym-1195538"></a>

## FRegexMatcher::FRegexMatcher

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 24 · function

```
FRegexMatcher::FRegexMatcher(const FRegexPattern & SourcePattern,const FString & InputString)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 24–28

```
25 Инициализирует — : Pattern(SourcePattern) , Implementation(MakeShared<FRegexMatcherImplementation>())
27 Пустое тело функции.
```

<a id="sym-1195539"></a>

## FRegexMatcher::FRegexMatcher

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 30 · function

```
FRegexMatcher::FRegexMatcher(FRegexPattern && SourcePattern,const FString & InputString)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 30–34

```
31 Инициализирует — : Pattern(MoveTemp(SourcePattern)) , Implementation(MakeShared<FRegexMatcherImplementation>())
33 Пустое тело функции.
```

<a id="sym-1195540"></a>

## FRegexMatcher::FindNext

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 36 · function

```
bool FRegexMatcher::FindNext()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-1195541"></a>

## FRegexMatcher::ReplaceFirst

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 41 · function

```
FString FRegexMatcher::ReplaceFirst(FStringView Replacement)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FString()
```

<a id="sym-1195542"></a>

## FRegexMatcher::ReplaceAll

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 46 · function

```
FString FRegexMatcher::ReplaceAll(FStringView Replacement)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FString()
```

<a id="sym-1195543"></a>

## FRegexMatcher::GetMatchBeginning

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 51 · function

```
int32 FRegexMatcher::GetMatchBeginning()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 51–54

```
53 Возвращает INDEX_NONE
```

<a id="sym-1195544"></a>

## FRegexMatcher::GetMatchEnding

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 56 · function

```
int32 FRegexMatcher::GetMatchEnding()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 56–59

```
58 Возвращает INDEX_NONE
```

<a id="sym-1195545"></a>

## FRegexMatcher::GetCaptureGroupBeginning

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 61 · function

```
int32 FRegexMatcher::GetCaptureGroupBeginning(const int32 Index)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 61–64

```
63 Возвращает INDEX_NONE
```

<a id="sym-1195546"></a>

## FRegexMatcher::GetCaptureGroupEnding

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 66 · function

```
int32 FRegexMatcher::GetCaptureGroupEnding(const int32 Index)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 66–69

```
68 Возвращает INDEX_NONE
```

<a id="sym-1195547"></a>

## FRegexMatcher::GetCaptureGroup

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 71 · function

```
FString FRegexMatcher::GetCaptureGroup(const int32 Index)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FString()
```

<a id="sym-1195548"></a>

## FRegexMatcher::GetBeginLimit

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 76 · function

```
int32 FRegexMatcher::GetBeginLimit()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 76–79

```
78 Возвращает INDEX_NONE
```

<a id="sym-1195549"></a>

## FRegexMatcher::GetEndLimit

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 81 · function

```
int32 FRegexMatcher::GetEndLimit()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 81–84

```
83 Возвращает INDEX_NONE
```

<a id="sym-1195550"></a>

## FRegexMatcher::SetLimits

Source/Runtime/Core/Private/Internationalization/LegacyRegex.cpp, строка 86 · function

```
void FRegexMatcher::SetLimits(const int32 BeginIndex,const int32 EndIndex)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1195551"></a>

## FTextChronoFormatter::AsDate

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 15 · function

```
FString FTextChronoFormatter::AsDate(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle,const FString & TimeZone,const FCulture & TargetCulture)
```

AST · строки 15–19

```
17 Вызывает checkf(FInternationalization::Get().IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
18 Возвращает DateTime.ToString(TEXT("%Y.%m.%d"))
```

<a id="sym-1195552"></a>

## FTextChronoFormatter::AsTime

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 21 · function

```
FString FTextChronoFormatter::AsTime(const FDateTime & DateTime,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone,const FCulture & TargetCulture)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 21–25

```
23 Вызывает checkf(FInternationalization::Get().IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
24 Возвращает DateTime.ToString(TEXT("%H.%M.%S"))
```

<a id="sym-1195553"></a>

## FTextChronoFormatter::AsDateTime

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 27 · function

```
FString FTextChronoFormatter::AsDateTime(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone,const FCulture & TargetCulture)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 27–31

```
29 Вызывает checkf(FInternationalization::Get().IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
30 Возвращает DateTime.ToString(TEXT("%Y.%m.%d-%H.%M.%S"))
```

<a id="sym-1195554"></a>

## FTextChronoFormatter::AsDateTime

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 33 · function

```
FString FTextChronoFormatter::AsDateTime(const FDateTime & DateTime,const FString & CustomPattern,const FString & TimeZone,const FCulture & TargetCulture)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 33–37

```
35 Вызывает checkf(FInternationalization::Get().IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
36 Возвращает DateTime.ToFormattedString(*CustomPattern)
```

<a id="sym-1195555"></a>

## FTextTransformer::ToLower

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 39 · function

```
FString FTextTransformer::ToLower(const FString & InStr)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Возвращает результат InStr.ToLower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает InStr.ToLower()
```

<a id="sym-1195556"></a>

## FTextTransformer::ToUpper

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 44 · function

```
FString FTextTransformer::ToUpper(const FString & InStr)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Возвращает результат InStr.ToUpper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает InStr.ToUpper()
```

<a id="sym-1195557"></a>

## FTextChar::IsAlpha

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 49 · function

```
bool FTextChar::IsAlpha(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 49–52

```
51 Возвращает FChar::IsAlpha(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195558"></a>

## FTextChar::IsGraph

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 54 · function

```
bool FTextChar::IsGraph(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 54–57

```
56 Возвращает FChar::IsGraph(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195559"></a>

## FTextChar::IsPrint

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 59 · function

```
bool FTextChar::IsPrint(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 59–62

```
61 Возвращает FChar::IsPrint(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195560"></a>

## FTextChar::IsPunct

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 64 · function

```
bool FTextChar::IsPunct(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 64–67

```
66 Возвращает FChar::IsPunct(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195561"></a>

## FTextChar::IsAlnum

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 69 · function

```
bool FTextChar::IsAlnum(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 69–72

```
71 Возвращает FChar::IsAlnum(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195562"></a>

## FTextChar::IsDigit

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 74 · function

```
bool FTextChar::IsDigit(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 74–77

```
76 Возвращает FChar::IsDigit(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195563"></a>

## FTextChar::IsHexDigit

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 79 · function

```
bool FTextChar::IsHexDigit(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 79–82

```
81 Возвращает FChar::IsHexDigit(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195564"></a>

## FTextChar::IsControl

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 84 · function

```
bool FTextChar::IsControl(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 84–87

```
86 Возвращает FChar::IsControl(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195565"></a>

## FTextChar::IsWhitespace

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 89 · function

```
bool FTextChar::IsWhitespace(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 89–92

```
91 Возвращает FChar::IsWhitespace(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195566"></a>

## FTextChar::IsUpper

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 94 · function

```
bool FTextChar::IsUpper(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 94–97

```
96 Возвращает FChar::IsUpper(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195567"></a>

## FTextChar::IsLower

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 99 · function

```
bool FTextChar::IsLower(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 99–102

```
101 Возвращает FChar::IsLower(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195568"></a>

## FTextChar::ToLower

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 104 · function

```
UTF32CHAR FTextChar::ToLower(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 104–107

```
106 Возвращает FChar::ToLower(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195569"></a>

## FTextChar::ToUpper

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 109 · function

```
UTF32CHAR FTextChar::ToUpper(const UTF32CHAR Codepoint)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 109–112

```
111 Возвращает FChar::ToUpper(static_cast<TCHAR>(Codepoint))
```

<a id="sym-1195570"></a>

## FTextComparison::CompareTo

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 114 · function

```
int32 FTextComparison::CompareTo(const FString & A,const FString & B,const ETextComparisonLevel::Type ComparisonLevel)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Возвращает результат A.Compare с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает A.Compare(B, ESearchCase::CaseSensitive)
```

<a id="sym-1195571"></a>

## FTextComparison::CompareToCaseIgnored

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 119 · function

```
int32 FTextComparison::CompareToCaseIgnored(const FString & A,const FString & B)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Возвращает результат A.Compare с аргументами B, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает A.Compare(B, ESearchCase::IgnoreCase)
```

<a id="sym-1195572"></a>

## FTextComparison::EqualTo

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 124 · function

```
bool FTextComparison::EqualTo(const FString & A,const FString & B,const ETextComparisonLevel::Type ComparisonLevel)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1195573"></a>

## FTextComparison::EqualToCaseIgnored

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 129 · function

```
bool FTextComparison::EqualToCaseIgnored(const FString & A,const FString & B)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Возвращает результат A.Equals с аргументами B, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает A.Equals(B, ESearchCase::IgnoreCase)
```

<a id="sym-1195574"></a>

## FText::FSortPredicate::FSortPredicate

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 134 · function

```
FText::FSortPredicate::FSortPredicate(const ETextComparisonLevel::Type ComparisonLevel)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Границы Ctags · строки 134–137

```
135 Пустое тело функции.
```

<a id="sym-1195575"></a>

## FText::FSortPredicate::operator ()

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 139 · function

```
bool FText::FSortPredicate::operator ()(const FText & A,const FText & B) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

Границы Ctags · строки 139–142

```
141 Возвращает A.ToString() < B.ToString()
```

<a id="sym-1195576"></a>

## TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 153 · function

```
ETextDirection TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection(const FText & InText)
```

AST · строки 153–156

```
155 Возвращает FLegacyTextBiDi::ComputeTextDirection(InText.ToString())
```

<a id="sym-1195577"></a>

## TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 158 · function

```
ETextDirection TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection(const FString & InString)
```

AST · строки 158–161

```
160 Возвращает FLegacyTextBiDi::ComputeTextDirection(*InString, 0, InString.Len())
```

<a id="sym-1195578"></a>

## TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 163 · function

```
ETextDirection TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection(const TCHAR *,const int32 InStringStartIndex,const int32 InStringLen)
```

AST · строки 163–166

```
165 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195579"></a>

## TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 168 · function

```
ETextDirection TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection(const FText & InText,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

AST · строки 168–171

```
170 Возвращает FLegacyTextBiDi::ComputeTextDirection(InText.ToString(), InBaseDirection, OutTextDirectionInfo)
```

<a id="sym-1195580"></a>

## TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 173 · function

```
ETextDirection TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection(const FString & InString,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

AST · строки 173–176

```
175 Возвращает FLegacyTextBiDi::ComputeTextDirection(*InString, 0, InString.Len(), InBaseDirection, OutTextDirectionInfo)
```

<a id="sym-1195581"></a>

## TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 178 · function

```
ETextDirection TextBiDi::Internal::FLegacyTextBiDi::ComputeTextDirection(const TCHAR *,const int32 InStringStartIndex,const int32 InStringLen,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

AST · строки 178–192

```
180 Вызывает OutTextDirectionInfo.Reset()
182 Если (InStringLen > 0)
184   Объявляет — FTextDirectionInfo TextDirectionInfo;
185   Записывает в TextDirectionInfo.StartIndex значение InStringStartIndex
186   Записывает в TextDirectionInfo.Length значение InStringLen
187   Записывает в TextDirectionInfo.TextDirection значение ETextDirection::LeftToRight
188   Вызывает OutTextDirectionInfo.Add(MoveTemp(TextDirectionInfo))
191 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195582"></a>

## TextBiDi::Internal::FLegacyTextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 194 · function

```
ETextDirection TextBiDi::Internal::FLegacyTextBiDi::ComputeBaseDirection(const FText & InText)
```

AST · строки 194–197

```
196 Возвращает FLegacyTextBiDi::ComputeBaseDirection(InText.ToString())
```

<a id="sym-1195583"></a>

## TextBiDi::Internal::FLegacyTextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 199 · function

```
ETextDirection TextBiDi::Internal::FLegacyTextBiDi::ComputeBaseDirection(const FString & InString)
```

AST · строки 199–202

```
201 Возвращает FLegacyTextBiDi::ComputeBaseDirection(*InString, 0, InString.Len())
```

<a id="sym-1195584"></a>

## TextBiDi::Internal::FLegacyTextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 204 · function

```
ETextDirection TextBiDi::Internal::FLegacyTextBiDi::ComputeBaseDirection(const TCHAR *,const int32 InStringStartIndex,const int32 InStringLen)
```

AST · строки 204–207

```
206 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195585"></a>

## TextBiDi::CreateTextBiDi

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 212 · function

```
TUniquePtr<ITextBiDi> TextBiDi::CreateTextBiDi()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 212–215

```
214 Возвращает MakeUnique<Internal::FLegacyTextBiDi>()
```

<a id="sym-1195586"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 217 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const FText & InText)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 217–220

```
219 Возвращает ComputeTextDirection(InText.ToString())
```

<a id="sym-1195587"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 222 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const FString & InString)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 222–225

```
224 Возвращает ComputeTextDirection(*InString, 0, InString.Len())
```

<a id="sym-1195588"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 227 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 227–230

```
229 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195589"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 232 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const FText & InText,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 232–235

```
234 Возвращает ComputeTextDirection(InText.ToString(), InBaseDirection, OutTextDirectionInfo)
```

<a id="sym-1195590"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 237 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const FString & InString,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 237–240

```
239 Возвращает ComputeTextDirection(*InString, 0, InString.Len(), InBaseDirection, OutTextDirectionInfo)
```

<a id="sym-1195591"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 242 · function

```
ETextDirection TextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 242–256

```
244 Вызывает OutTextDirectionInfo.Reset()
246 Если (InStringLen > 0)
248   Объявляет — FTextDirectionInfo TextDirectionInfo;
249   Записывает в TextDirectionInfo.StartIndex значение InStringStartIndex
250   Записывает в TextDirectionInfo.Length значение InStringLen
251   Записывает в TextDirectionInfo.TextDirection значение ETextDirection::LeftToRight
252   Вызывает OutTextDirectionInfo.Add(MoveTemp(TextDirectionInfo))
255 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195592"></a>

## TextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 258 · function

```
ETextDirection TextBiDi::ComputeBaseDirection(const FText & InText)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 258–261

```
260 Возвращает ComputeBaseDirection(InText.ToString())
```

<a id="sym-1195593"></a>

## TextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 263 · function

```
ETextDirection TextBiDi::ComputeBaseDirection(const FString & InString)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 263–266

```
265 Возвращает ComputeBaseDirection(*InString, 0, InString.Len())
```

<a id="sym-1195594"></a>

## TextBiDi::ComputeBaseDirection

Source/Runtime/Core/Private/Internationalization/LegacyText.cpp, строка 268 · function

```
ETextDirection TextBiDi::ComputeBaseDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 268–271

```
270 Возвращает ETextDirection::LeftToRight
```

<a id="sym-1195595"></a>

## FLegacyWordBreakIterator::FLegacyWordBreakIterator

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 16 · prototype

```
FLegacyWordBreakIterator::FLegacyWordBreakIterator()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195605)

<a id="sym-1195596"></a>

## FLegacyWordBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 18 · prototype

```
void FLegacyWordBreakIterator::SetString(FString && InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195606)

<a id="sym-1195597"></a>

## FLegacyWordBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 19 · prototype

```
void FLegacyWordBreakIterator::SetStringRef(FStringView InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195607)

<a id="sym-1195598"></a>

## FLegacyWordBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 21 · prototype

```
int32 FLegacyWordBreakIterator::GetCurrentPosition() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195608)

<a id="sym-1195599"></a>

## FLegacyWordBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 23 · prototype

```
int32 FLegacyWordBreakIterator::ResetToBeginning()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195609)

<a id="sym-1195600"></a>

## FLegacyWordBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 24 · prototype

```
int32 FLegacyWordBreakIterator::ResetToEnd()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195610)

<a id="sym-1195601"></a>

## FLegacyWordBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 26 · prototype

```
int32 FLegacyWordBreakIterator::MoveToPrevious()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195611)

<a id="sym-1195602"></a>

## FLegacyWordBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 27 · prototype

```
int32 FLegacyWordBreakIterator::MoveToNext()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195612)

<a id="sym-1195603"></a>

## FLegacyWordBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 28 · prototype

```
int32 FLegacyWordBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195613)

<a id="sym-1195604"></a>

## FLegacyWordBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 29 · prototype

```
int32 FLegacyWordBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195614)

<a id="sym-1195605"></a>

## FLegacyWordBreakIterator::FLegacyWordBreakIterator

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 37 · function

```
FLegacyWordBreakIterator::FLegacyWordBreakIterator()
```

AST · строки 37–40

```
38 Инициализирует — : CurrentPosition(0)
39 Пустое тело функции.
```

<a id="sym-1195606"></a>

## FLegacyWordBreakIterator::SetString

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 42 · function

```
void FLegacyWordBreakIterator::SetString(FString && InString)
```

AST · строки 42–47

```
44 Записывает в InternalString значение MoveTemp(InString)
45 Записывает в String значение InternalString
46 Вызывает ResetToBeginning()
```

<a id="sym-1195607"></a>

## FLegacyWordBreakIterator::SetStringRef

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 49 · function

```
void FLegacyWordBreakIterator::SetStringRef(FStringView InString)
```

AST · строки 49–54

```
51 Вызывает InternalString.Reset()
52 Записывает в String значение InString
53 Вызывает ResetToBeginning()
```

<a id="sym-1195608"></a>

## FLegacyWordBreakIterator::GetCurrentPosition

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 56 · function

```
int32 FLegacyWordBreakIterator::GetCurrentPosition() const
```

AST · строки 56–59

```
58 Возвращает CurrentPosition
```

<a id="sym-1195609"></a>

## FLegacyWordBreakIterator::ResetToBeginning

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 61 · function

```
int32 FLegacyWordBreakIterator::ResetToBeginning()
```

AST · строки 61–64

```
63 Возвращает CurrentPosition = 0
```

<a id="sym-1195610"></a>

## FLegacyWordBreakIterator::ResetToEnd

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 66 · function

```
int32 FLegacyWordBreakIterator::ResetToEnd()
```

AST · строки 66–69

```
68 Возвращает CurrentPosition = String.Len()
```

<a id="sym-1195611"></a>

## FLegacyWordBreakIterator::MoveToPrevious

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 71 · function

```
int32 FLegacyWordBreakIterator::MoveToPrevious()
```

Возвращает результат MoveToCandidateBefore с аргументами CurrentPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает MoveToCandidateBefore(CurrentPosition)
```

<a id="sym-1195612"></a>

## FLegacyWordBreakIterator::MoveToNext

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 76 · function

```
int32 FLegacyWordBreakIterator::MoveToNext()
```

Возвращает результат MoveToCandidateAfter с аргументами CurrentPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает MoveToCandidateAfter(CurrentPosition)
```

<a id="sym-1195613"></a>

## FLegacyWordBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 81 · function

```
int32 FLegacyWordBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

AST · строки 81–95

```
84 Цикл — for(CurrentPosition = FMath::Clamp( InIndex - 1, 0, String.Len() ); CurrentPosition >= 1; --CurrentPosition)
86   Объявляет — bool bPreviousCharWasWhitespace = FChar::IsWhitespace(String[CurrentPosition - 1]);
87   Объявляет — bool bCurrentCharIsWhiteSpace = FChar::IsWhitespace(String[CurrentPosition]);
88   Если (bPreviousCharWasWhitespace != bCurrentCharIsWhiteSpace)
90     Выходит из ближайшего цикла или switch — break;
94 Возвращает CurrentPosition >= InIndex ? INDEX_NONE : CurrentPosition
```

<a id="sym-1195614"></a>

## FLegacyWordBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 97 · function

```
int32 FLegacyWordBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

AST · строки 97–111

```
100 Цикл — for(CurrentPosition = FMath::Clamp( InIndex + 1, 0, String.Len() ); CurrentPosition < String.Len(); ++CurrentPosition)
102   Объявляет — bool bPreviousCharWasWhitespace = FChar::IsWhitespace(String[CurrentPosition - 1]);
103   Объявляет — bool bCurrentCharIsWhiteSpace = FChar::IsWhitespace(String[CurrentPosition]);
104   Если (bPreviousCharWasWhitespace != bCurrentCharIsWhiteSpace)
106     Выходит из ближайшего цикла или switch — break;
110 Возвращает CurrentPosition <= InIndex ? INDEX_NONE : CurrentPosition
```

<a id="sym-1195615"></a>

## FBreakIterator::CreateWordBreakIterator

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 113 · function

```
TSharedRef<IBreakIterator> FBreakIterator::CreateWordBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 113–116

```
115 Возвращает MakeShareable(new FLegacyWordBreakIterator())
```

<a id="sym-1195616"></a>

## FBreakIterator::GetWordBreakIterator

Source/Runtime/Core/Private/Internationalization/LegacyWordBreakIterator.cpp, строка 119 · function

```
TSharedRef<IBreakIterator> FBreakIterator::GetWordBreakIterator()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_ENABLE_ICU
```

AST · строки 119–129

```
121 Объявляет — static thread_local TSharedPtr<IBreakIterator> CachedWordBreakIterator;
122 Если (!CachedWordBreakIterator.IsValid())
124   Записывает в CachedWordBreakIterator значение MakeShareable(new FLegacyWordBreakIterator())
127 Вызывает check(CachedWordBreakIterator.IsValid())
128 Возвращает CachedWordBreakIterator.ToSharedRef()
```

<a id="sym-1195617"></a>

## FLocalizationResourceTextSource::GetNativeCultureName

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 15 · function

```
bool FLocalizationResourceTextSource::GetNativeCultureName(const ELocalizedTextSourceCategory InCategory,FString & OutNativeCultureName)
```

AST · строки 15–24

```
17 Объявляет — FString NativeCultureName = TextLocalizationResourceUtil::GetNativeCultureName(InCategory);
18 Если (!NativeCultureName.IsEmpty())
20   Записывает в OutNativeCultureName значение MoveTemp(NativeCultureName)
21   Возвращает true
23 Возвращает false
```

<a id="sym-1195618"></a>

## FLocalizationResourceTextSource::GetLocalizedCultureNames

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 26 · function

```
void FLocalizationResourceTextSource::GetLocalizedCultureNames(const ELocalizationLoadFlags InLoadFlags,TSet<FString> & OutLocalizedCultureNames)
```

AST · строки 26–48

```
28 Объявляет — TArray<FString> LocalizationPaths;
29 Если (EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Editor))
31   Обновляет LocalizationPaths операцией += с FPaths::GetEditorLocalizationPaths()
33 Если (EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Game))
35   Обновляет LocalizationPaths операцией += с FPaths::GetGameLocalizationPaths()
37 Если (EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Engine))
39   Обновляет LocalizationPaths операцией += с FPaths::GetEngineLocalizationPaths()
41 Если (EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Additional))
43   Вызывает FCoreDelegates::GatherAdditionalLocResPathsCallback.Broadcast(LocalizationPaths)
46 Объявляет — TArray<FString> LocalizedCultureNames = TextLocalizationResourceUtil::GetLocalizedCultureNames(LocalizationPaths);
47 Вызывает OutLocalizedCultureNames.Append(MoveTemp(LocalizedCultureNames))
```

<a id="sym-1195619"></a>

## FLocalizationResourceTextSource::LoadLocalizedResources

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 50 · function

```
void FLocalizationResourceTextSource::LoadLocalizedResources(const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource)
```

AST · строки 50–152

```
52 Объявляет — auto AppendChunkedLocalizationPaths = [this](TArray<FString>& OutLocalizationPaths) { if (ChunkIds.Num() > 0) { // Filter the list of chunked targets against the list of targets we're actually loading data for TArray<FString> ChunkedLocalizationTargets = GetChunkedLocalizationTargets(); ChunkedLocalizationTargets.RemoveAll([&OutLocalizationPaths](const FString& LocalizationTarget) { // Note: We only allow game localization targets to be chunked, and the layout is assumed to follow our standard pattern (as used by the localization dashboard and FLocTextHelper) return !OutLocalizationPaths.Contains(FPaths::ProjectContentDir() / TEXT("Localization") / LocalizationTarget); }); for (const FString& LocalizationTarget : ChunkedLocalizationTargets) { for (const int32 ChunkId : ChunkIds) { // Note: We only allow game localization targets to be chunked, and the layout is assumed to follow our standard pattern (as used by the localization dashboard and FLocTextHelper) const FString LocalizationTargetForChunk = TextLocalizationResourceUtil::GetLocalizationTargetNameForChunkId(LocalizationTarget, ChunkId); OutLocalizationPaths.Add(FPaths::ProjectContentDir() / TEXT("Localization") / LocalizationTargetForChunk); } } } };
76 Объявляет — auto GetGameLocalizationPaths = [&AppendChunkedLocalizationPaths]() { TArray<FString> LocalizationPaths = FPaths::GetGameLocalizationPaths(); AppendChunkedLocalizationPaths(LocalizationPaths); return LocalizationPaths; };
84 Объявляет — TArray<FString> GameNativePaths;
85 Объявляет — TArray<FString> GameLocalizationPaths;
86 Если (ShouldLoadNativeGameData(InLoadFlags))
88   Обновляет GameNativePaths операцией += с GetGameLocalizationPaths()
90 Иначе
90   Если (ShouldLoadGame(InLoadFlags))
92     Обновляет GameLocalizationPaths операцией += с GetGameLocalizationPaths()
95 Объявляет — TArray<FString> EditorNativePaths;
96 Объявляет — TArray<FString> EditorLocalizationPaths;
97 Если (ShouldLoadEditor(InLoadFlags))
99   Обновляет EditorLocalizationPaths операцией += с FPaths::GetEditorLocalizationPaths()
100   Обновляет EditorLocalizationPaths операцией += с FPaths::GetToolTipLocalizationPaths()
102   Объявляет — bool bShouldUseLocalizedPropertyNames = false;
103   Если (!GConfig->GetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedPropertyNames"), bShouldUseLocalizedPropertyNames, GEditorSettingsIni))
105     Вызывает GConfig->GetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedPropertyNames"), bShouldUseLocalizedPropertyNames, GEngineIni)
108   Если (bShouldUseLocalizedPropertyNames)
110     Обновляет EditorLocalizationPaths операцией += с FPaths::GetPropertyNameLocalizationPaths()
112   Иначе
114     Обновляет EditorNativePaths операцией += с FPaths::GetPropertyNameLocalizationPaths()
118 Объявляет — TArray<FString> EngineLocalizationPaths;
119 Если (ShouldLoadEngine(InLoadFlags))
121   Обновляет EngineLocalizationPaths операцией += с FPaths::GetEngineLocalizationPaths()
125 Объявляет — TArray<FString> AdditionalLocalizationPaths;
126 Если (ShouldLoadAdditional(InLoadFlags))
128   Вызывает FCoreDelegates::GatherAdditionalLocResPathsCallback.Broadcast(AdditionalLocalizationPaths)
131 Объявляет — TArray<FString> PrioritizedLocalizationPaths;
132 Обновляет PrioritizedLocalizationPaths операцией += с GameLocalizationPaths
133 Обновляет PrioritizedLocalizationPaths операцией += с EditorLocalizationPaths
134 Обновляет PrioritizedLocalizationPaths операцией += с EngineLocalizationPaths
135 Обновляет PrioritizedLocalizationPaths операцией += с AdditionalLocalizationPaths
137 Объявляет — TArray<FString> PrioritizedNativePaths;
138 Если (ShouldLoadNative(InLoadFlags))
140   Записывает в PrioritizedNativePaths значение PrioritizedLocalizationPaths
142   Если (EditorNativePaths.Num() > 0)
144     Перебор — for (const FString& LocalizationPath : EditorNativePaths)
146       Вызывает PrioritizedNativePaths.AddUnique(LocalizationPath)
151 Вызывает LoadLocalizedResourcesFromPaths(PrioritizedNativePaths, PrioritizedLocalizationPaths, GameNativePaths, InLoadFlags, InPrioritizedCultures, InOutNativeResource, InOutLocalizedResource)
```

<a id="sym-1195620"></a>

## FLocalizationResourceTextSource::LoadLocalizedResources::__anonf3ff35f70102

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 53 · function

```
FLocalizationResourceTextSource::LoadLocalizedResources::__anonf3ff35f70102(TArray<FString>& OutLocalizationPaths)
```

Лямбда AST · строки 53–74

```
52 Захват лямбды — [this]
54 Если (ChunkIds.Num() > 0)
57   Объявляет — TArray<FString> ChunkedLocalizationTargets = GetChunkedLocalizationTargets();
58   Вызывает ChunkedLocalizationTargets.RemoveAll([&OutLocalizationPaths](const FString& LocalizationTarget) { // Note: We only allow game localization targets to be chunked, and the layout is assumed to follow our standard pattern (as used by the localization dashboard and FLocTextHelper) return !OutLocalizationPaths.Contains(FPaths::ProjectContentDir() / TEXT("Localization") / LocalizationTarget); })
64   Перебор — for (const FString& LocalizationTarget : ChunkedLocalizationTargets)
66     Перебор — for (const int32 ChunkId : ChunkIds)
69       Объявляет — const FString LocalizationTargetForChunk = TextLocalizationResourceUtil::GetLocalizationTargetNameForChunkId(LocalizationTarget, ChunkId);
70       Вызывает OutLocalizationPaths.Add(FPaths::ProjectContentDir() / TEXT("Localization") / LocalizationTargetForChunk)
```

<a id="sym-1195621"></a>

## FLocalizationResourceTextSource::LoadLocalizedResources::__anonf3ff35f70102::__anonf3ff35f70202

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 59 · function

```
FLocalizationResourceTextSource::LoadLocalizedResources::__anonf3ff35f70102::__anonf3ff35f70202(const FString& LocalizationTarget)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — [&OutLocalizationPaths]
61 Возвращает !OutLocalizationPaths.Contains(FPaths::ProjectContentDir() / TEXT("Localization") / LocalizationTarget)
```

<a id="sym-1195622"></a>

## FLocalizationResourceTextSource::LoadLocalizedResources::__anonf3ff35f70302

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 77 · function

```
FLocalizationResourceTextSource::LoadLocalizedResources::__anonf3ff35f70302()
```

Лямбда AST · строки 77–81

```
76 Захват лямбды — [&AppendChunkedLocalizationPaths]
78 Объявляет — TArray<FString> LocalizationPaths = FPaths::GetGameLocalizationPaths();
79 Вызывает AppendChunkedLocalizationPaths(LocalizationPaths)
80 Возвращает LocalizationPaths
```

<a id="sym-1195623"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 154 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,LoadLocalizationResourcesForCulture,NoSync)
```

Границы Ctags · строки 154–263

```
161 Вызывает SCOPED_BOOT_TIMING("LoadLocalizedResourcesFromPaths")
163 Объявляет — const int32 BaseResourcePriority = GetPriority() * -1;
164 Объявляет — const int32 NativeResourcePriority = BaseResourcePriority + InPrioritizedCultures.Num();
166 Объявляет — static const FString PlatformLocalizationFolderName = FPaths::GetPlatformLocalizationFolderName();
167 Объявляет — static const FString PlatformName = ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName());
168 Объявляет — auto LoadLocalizationResourcesForCulture = [](FTextLocalizationResource& InOutLocRes, const FString& InLocalizationPath, const FString& InCulture, const FString& InLocResFilename, const int32 InLocResPriority) { const TArray<FString>& DisabledLocalizationTargets = TextLocalizationResourceUtil::GetDisabledLocalizationTargets(); if (DisabledLocalizationTargets.Num() > 0) { const FString LocalizationTargetName = FPaths::GetBaseFilename(InLocResFilename); if (DisabledLocalizationTargets.Contains(LocalizationTargetName)) { return; } } { const FString PlatformAgnosticLocResFilename = InLocalizationPath / InCulture / InLocResFilename; #if CPUPROFILERTRACE_ENABLED UE_TRACE_LOG_SCOPED_T(Cpu, LoadLocalizationResourcesForCulture, CpuChannel) << LoadLocalizationResourcesForCulture.Culture(*InCulture) << LoadLocalizationResourcesForCulture.Filename(*PlatformAgnosticLocResFilename); #endif // CPUPROFILERTRACE_ENABLED InOutLocRes.LoadFromFile(PlatformAgnosticLocResFilename, InLocResPriority); } const FString PlatformSpecificLocResFilename = InLocalizationPath / PlatformLocalizationFolderName / PlatformName / InCulture / InLocResFilename; if (FPaths::FileExists(PlatformSpecificLocResFilename)) { #if CPUPROFILERTRACE_ENABLED UE_TRACE_LOG_SCOPED_T(Cpu, LoadLocalizationResourcesForCulture, CpuChannel) << LoadLocalizationResourcesForCulture.Culture(*InCulture) << LoadLocalizationResourcesForCulture.Filename(*PlatformSpecificLocResFilename); #endif // CPUPROFILERTRACE_ENABLED InOutLocRes.LoadFromFile(PlatformSpecificLocResFilename, InLocResPriority); } };
203 Если (ShouldLoadNative(InLoadFlags) && InPrioritizedNativePaths.Num() > 0)
205   Перебор — for (const FString& LocalizationPath : InPrioritizedNativePaths)
207     Если (!IFileManager::Get().DirectoryExists(*LocalizationPath))
209       Переходит к следующей итерации — continue;
212     Объявляет — const FString LocMetaFilename = FPaths::GetBaseFilename(LocalizationPath) + TEXT(".locmeta");
214     Объявляет — FTextLocalizationMetaDataResource LocMetaResource;
215     Если (LocMetaResource.LoadFromFile(LocalizationPath / LocMetaFilename))
218       Если (!LocMetaResource.NativeCulture.IsEmpty() && !InPrioritizedCultures.Contains(LocMetaResource.NativeCulture))
220         Вызывает LoadLocalizationResourcesForCulture(InOutNativeResource, LocalizationPath, LocMetaResource.NativeCulture, FPaths::GetCleanFilename(LocMetaResource.NativeLocRes), NativeResourcePriority)
227 Если (ShouldLoadNativeGameData(InLoadFlags) && InGameNativePaths.Num() > 0)
229   Объявляет — const FString NativeGameCulture = TextLocalizationResourceUtil::GetNativeProjectCultureName();
230   Если (!NativeGameCulture.IsEmpty())
232     Перебор — for (const FString& LocalizationPath : InGameNativePaths)
234       Если (!IFileManager::Get().DirectoryExists(*LocalizationPath))
236         Переходит к следующей итерации — continue;
239       Объявляет — const FString LocResFilename = FPaths::GetBaseFilename(LocalizationPath) + TEXT(".locres");
240       Вызывает LoadLocalizationResourcesForCulture(InOutLocalizedResource, LocalizationPath, NativeGameCulture, LocResFilename, NativeResourcePriority)
246 Если (InPrioritizedLocalizationPaths.Num() > 0)
248   Цикл — for (int32 CultureIndex = 0; CultureIndex < InPrioritizedCultures.Num(); ++CultureIndex)
250     Объявляет — const FString& PrioritizedCultureName = InPrioritizedCultures[CultureIndex];
251     Перебор — for (const FString& LocalizationPath : InPrioritizedLocalizationPaths)
253       Если (!IFileManager::Get().DirectoryExists(*LocalizationPath))
255         Переходит к следующей итерации — continue;
258       Объявляет — const FString LocResFilename = FPaths::GetBaseFilename(LocalizationPath) + TEXT(".locres");
259       Вызывает LoadLocalizationResourcesForCulture(InOutLocalizedResource, LocalizationPath, PrioritizedCultureName, LocResFilename, BaseResourcePriority + CultureIndex)
```

<a id="sym-1195624"></a>

## UE_TRACE_EVENT_BEGIN::__anonf3ff35f70402

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 169 · function

```
UE_TRACE_EVENT_BEGIN::__anonf3ff35f70402(FTextLocalizationResource& InOutLocRes, const FString& InLocalizationPath, const FString& InCulture, const FString& InLocResFilename, const int32 InLocResPriority)
```

Лямбда AST · строки 169–200

```
168 Захват лямбды — []
170 Объявляет — const TArray<FString>& DisabledLocalizationTargets = TextLocalizationResourceUtil::GetDisabledLocalizationTargets();
171 Если (DisabledLocalizationTargets.Num() > 0)
173   Объявляет — const FString LocalizationTargetName = FPaths::GetBaseFilename(InLocResFilename);
174   Если (DisabledLocalizationTargets.Contains(LocalizationTargetName))
176     Завершает вызов без значения
181 Объявляет — const FString PlatformAgnosticLocResFilename = InLocalizationPath / InCulture / InLocResFilename;
182 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
183   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, LoadLocalizationResourcesForCulture, CpuChannel) << LoadLocalizationResourcesForCulture.Culture(*InCulture) << LoadLocalizationResourcesForCulture.Filename(*PlatformAgnosticLocResFilename)
187 Вызывает InOutLocRes.LoadFromFile(PlatformAgnosticLocResFilename, InLocResPriority)
190 Объявляет — const FString PlatformSpecificLocResFilename = InLocalizationPath / PlatformLocalizationFolderName / PlatformName / InCulture / InLocResFilename;
191 Если (FPaths::FileExists(PlatformSpecificLocResFilename))
193   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
194     Операция — UE_TRACE_LOG_SCOPED_T(Cpu, LoadLocalizationResourcesForCulture, CpuChannel) << LoadLocalizationResourcesForCulture.Culture(*InCulture) << LoadLocalizationResourcesForCulture.Filename(*PlatformSpecificLocResFilename)
198   Вызывает InOutLocRes.LoadFromFile(PlatformSpecificLocResFilename, InLocResPriority)
```

<a id="sym-1195625"></a>

## FLocalizationResourceTextSource::GetChunkedLocalizationTargets

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 265 · function

```
TArray<FString> FLocalizationResourceTextSource::GetChunkedLocalizationTargets()
```

AST · строки 265–280

```
267 Объявляет — TArray<FString> ChunkedLocalizationTargets;
268 Вызывает GConfig->GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("LocalizationTargetsToChunk"), ChunkedLocalizationTargets, GGameIni)
270 Объявляет — const TArray<FString>& DisabledLocalizationTargets = TextLocalizationResourceUtil::GetDisabledLocalizationTargets();
271 Если (DisabledLocalizationTargets.Num() > 0)
273   Вызывает ChunkedLocalizationTargets.RemoveAll([&DisabledLocalizationTargets](const FString& LocalizationTarget) { return DisabledLocalizationTargets.Contains(LocalizationTarget); })
279 Возвращает ChunkedLocalizationTargets
```

<a id="sym-1195626"></a>

## FLocalizationResourceTextSource::GetChunkedLocalizationTargets::__anonf3ff35f70502

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.cpp, строка 274 · function

```
FLocalizationResourceTextSource::GetChunkedLocalizationTargets::__anonf3ff35f70502(const FString& LocalizationTarget)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [&DisabledLocalizationTargets]
275 Возвращает DisabledLocalizationTargets.Contains(LocalizationTarget)
```

<a id="sym-1195627"></a>

## FLocalizationResourceTextSource::GetNativeCultureName

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.h, строка 18 · prototype

```
bool FLocalizationResourceTextSource::GetNativeCultureName(const ELocalizedTextSourceCategory InCategory,FString & OutNativeCultureName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195617)

Комментарий исходника

```
~ ILocalizedTextSource interface
```

<a id="sym-1195628"></a>

## FLocalizationResourceTextSource::GetLocalizedCultureNames

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.h, строка 19 · prototype

```
void FLocalizationResourceTextSource::GetLocalizedCultureNames(const ELocalizationLoadFlags InLoadFlags,TSet<FString> & OutLocalizedCultureNames)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195618)

<a id="sym-1195629"></a>

## FLocalizationResourceTextSource::LoadLocalizedResources

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.h, строка 20 · prototype

```
void FLocalizationResourceTextSource::LoadLocalizedResources(const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195619)

<a id="sym-1195630"></a>

## FLocalizationResourceTextSource::LoadLocalizedResourcesFromPaths

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.h, строка 25 · prototype

```
void FLocalizationResourceTextSource::LoadLocalizedResourcesFromPaths(TArrayView<const FString> InPrioritizedNativePaths,TArrayView<const FString> InPrioritizedLocalizationPaths,TArrayView<const FString> InGameNativePaths,const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource) const
```

Комментарий исходника

```
Load the localized resources from the LocRes files for the given cultures at the given paths into the given maps (ELocalizationLoadFlags controls which resources should be loaded).
```

<a id="sym-1195631"></a>

## FLocalizationResourceTextSource::RegisterChunkId

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.h, строка 30 · function

```
void FLocalizationResourceTextSource::RegisterChunkId(const int32 InChunkId)
```

Передаёт управление ChunkIds.AddUnique с аргументами InChunkId. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает ChunkIds.AddUnique(InChunkId)
```

<a id="sym-1195632"></a>

## FLocalizationResourceTextSource::HasRegisteredChunkId

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.h, строка 38 · function

```
bool FLocalizationResourceTextSource::HasRegisteredChunkId(const int32 InChunkId)
```

Возвращает результат ChunkIds.Contains с аргументами InChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает ChunkIds.Contains(InChunkId)
```

<a id="sym-1195633"></a>

## FLocalizationResourceTextSource::GetChunkedLocalizationTargets

Source/Runtime/Core/Private/Internationalization/LocalizationResourceTextSource.h, строка 46 · prototype

```
TArray<FString> FLocalizationResourceTextSource::GetChunkedLocalizationTargets()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195625)

Комментарий исходника

```
Get the list of localization targets that were chunked during cooking.
```

<a id="sym-1195634"></a>

## FPolyglotTextData::FPolyglotTextData

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 13 · function

```
FPolyglotTextData::FPolyglotTextData(const ELocalizedTextSourceCategory & InCategory,const FString & InNamespace,const FString & InKey,const FString & InNativeString,const FString & InNativeCulture)
```

AST · строки 13–22

```
14 Инициализирует — : Category(InCategory) , NativeCulture(InNativeCulture) , Namespace(InNamespace) , Key(InKey) , NativeString(InNativeString)
20 Вызывает checkf(!Key.IsEmpty(), TEXT("Polyglot data cannot have an empty key! (Namespace: '%s', Key: '%s', Native String: '%s')"), *Namespace, *Key, *NativeString)
21 Вызывает checkf(!NativeString.IsEmpty(), TEXT("Polyglot data cannot have an empty native string! (Namespace: '%s', Key: '%s', Native String: '%s')"), *Namespace, *Key, *NativeString)
```

<a id="sym-1195635"></a>

## FPolyglotTextData::IsValid

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 24 · function

```
bool FPolyglotTextData::IsValid(FText * OutFailureReason) const
```

AST · строки 24–45

```
26 Если (Key.IsEmpty())
28   Если (OutFailureReason)
30     Записывает в *OutFailureReason значение LOCTEXT("ValidationError_NoKey", "Polyglot data has no key set")
32   Возвращает false
35 Если (NativeString.IsEmpty())
37   Если (OutFailureReason)
39     Записывает в *OutFailureReason значение LOCTEXT("ValidationError_NoNativeString", "Polyglot data has no native string set")
41   Возвращает false
44 Возвращает true
```

<a id="sym-1195636"></a>

## FPolyglotTextData::SetCategory

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 47 · function

```
void FPolyglotTextData::SetCategory(const ELocalizedTextSourceCategory InCategory)
```

AST · строки 47–51

```
49 Вызывает ClearCache()
50 Записывает в Category значение InCategory
```

<a id="sym-1195637"></a>

## FPolyglotTextData::GetCategory

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 53 · function

```
ELocalizedTextSourceCategory FPolyglotTextData::GetCategory() const
```

AST · строки 53–56

```
55 Возвращает Category
```

<a id="sym-1195638"></a>

## FPolyglotTextData::SetNativeCulture

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 58 · function

```
void FPolyglotTextData::SetNativeCulture(const FString & InNativeCulture)
```

AST · строки 58–62

```
60 Вызывает ClearCache()
61 Записывает в NativeCulture значение InNativeCulture
```

<a id="sym-1195639"></a>

## FPolyglotTextData::GetNativeCulture

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 64 · function

```
const FString & FPolyglotTextData::GetNativeCulture() const
```

Границы Ctags · строки 64–67

```
66 Возвращает NativeCulture
```

<a id="sym-1195640"></a>

## FPolyglotTextData::ResolveNativeCulture

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 69 · function

```
FString FPolyglotTextData::ResolveNativeCulture() const
```

AST · строки 69–83

```
71 Если (!NativeCulture.IsEmpty())
73   Возвращает NativeCulture
76 Объявляет — FString ResolvedNativeCulture = TextLocalizationResourceUtil::GetNativeCultureName(Category);
77 Если (ResolvedNativeCulture.IsEmpty())
79   Записывает в ResolvedNativeCulture значение TEXT("en")
82 Возвращает ResolvedNativeCulture
```

<a id="sym-1195641"></a>

## FPolyglotTextData::GetLocalizedCultures

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 85 · function

```
TArray<FString> FPolyglotTextData::GetLocalizedCultures() const
```

AST · строки 85–91

```
87 Объявляет — TArray<FString> LocalizedCultureNames;
88 Вызывает LocalizedStrings.GenerateKeyArray(LocalizedCultureNames)
89 Вызывает LocalizedCultureNames.Sort()
90 Возвращает LocalizedCultureNames
```

<a id="sym-1195642"></a>

## FPolyglotTextData::SetIdentity

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 93 · function

```
void FPolyglotTextData::SetIdentity(const FString & InNamespace,const FString & InKey)
```

AST · строки 93–100

```
95 Вызывает checkf(!InKey.IsEmpty(), TEXT("Polyglot data cannot have an empty key!"))
97 Вызывает ClearCache()
98 Записывает в Namespace значение InNamespace
99 Записывает в Key значение InKey
```

<a id="sym-1195643"></a>

## FPolyglotTextData::GetIdentity

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 102 · function

```
void FPolyglotTextData::GetIdentity(FString & OutNamespace,FString & OutKey) const
```

AST · строки 102–106

```
104 Записывает в OutNamespace значение Namespace
105 Записывает в OutKey значение Key
```

<a id="sym-1195644"></a>

## FPolyglotTextData::GetNamespace

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 108 · function

```
const FString & FPolyglotTextData::GetNamespace() const
```

Границы Ctags · строки 108–111

```
110 Возвращает Namespace
```

<a id="sym-1195645"></a>

## FPolyglotTextData::GetKey

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 113 · function

```
const FString & FPolyglotTextData::GetKey() const
```

Границы Ctags · строки 113–116

```
115 Возвращает Key
```

<a id="sym-1195646"></a>

## FPolyglotTextData::SetNativeString

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 118 · function

```
void FPolyglotTextData::SetNativeString(const FString & InNativeString)
```

AST · строки 118–124

```
120 Вызывает checkf(!InNativeString.IsEmpty(), TEXT("Polyglot data cannot have an empty native string!"))
122 Вызывает ClearCache()
123 Записывает в NativeString значение InNativeString
```

<a id="sym-1195647"></a>

## FPolyglotTextData::GetNativeString

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 126 · function

```
const FString & FPolyglotTextData::GetNativeString() const
```

Границы Ctags · строки 126–129

```
128 Возвращает NativeString
```

<a id="sym-1195648"></a>

## FPolyglotTextData::AddLocalizedString

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 131 · function

```
void FPolyglotTextData::AddLocalizedString(const FString & InCulture,const FString & InLocalizedString)
```

AST · строки 131–136

```
133 Вызывает checkf(!InCulture.IsEmpty(), TEXT("Culture name cannot be empty!"))
135 Вызывает LocalizedStrings.Add(InCulture, InLocalizedString)
```

<a id="sym-1195649"></a>

## FPolyglotTextData::RemoveLocalizedString

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 138 · function

```
void FPolyglotTextData::RemoveLocalizedString(const FString & InCulture)
```

AST · строки 138–143

```
140 Вызывает checkf(!InCulture.IsEmpty(), TEXT("Culture name cannot be empty!"))
142 Вызывает LocalizedStrings.Remove(InCulture)
```

<a id="sym-1195650"></a>

## FPolyglotTextData::GetLocalizedString

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 145 · function

```
bool FPolyglotTextData::GetLocalizedString(const FString & InCulture,FString & OutLocalizedString) const
```

AST · строки 145–156

```
147 Вызывает checkf(!InCulture.IsEmpty(), TEXT("Culture name cannot be empty!"))
149 Если (const FString* FoundLocalizedString = LocalizedStrings.Find(InCulture))
151   Записывает в OutLocalizedString значение *FoundLocalizedString
152   Возвращает true
155 Возвращает false
```

<a id="sym-1195651"></a>

## FPolyglotTextData::ClearLocalizedStrings

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 158 · function

```
void FPolyglotTextData::ClearLocalizedStrings()
```

Передаёт управление LocalizedStrings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает LocalizedStrings.Reset()
```

<a id="sym-1195652"></a>

## FPolyglotTextData::IsMinimalPatch

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 163 · function

```
void FPolyglotTextData::IsMinimalPatch(const bool InIsMinimalPatch)
```

Выполняет присваивание bIsMinimalPatch из InIsMinimalPatch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в bIsMinimalPatch значение InIsMinimalPatch
```

<a id="sym-1195653"></a>

## FPolyglotTextData::IsMinimalPatch

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 168 · function

```
bool FPolyglotTextData::IsMinimalPatch() const
```

AST · строки 168–171

```
170 Возвращает bIsMinimalPatch
```

<a id="sym-1195654"></a>

## FPolyglotTextData::GetText

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 173 · function

```
FText FPolyglotTextData::GetText() const
```

AST · строки 173–180

```
175 Если (CachedText.IsEmpty())
177   Вызывает const_cast<FPolyglotTextData*>(this)->CacheText()
179 Возвращает CachedText
```

<a id="sym-1195655"></a>

## FPolyglotTextData::CacheText

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 182 · function

```
void FPolyglotTextData::CacheText(FText * OutFailureReason)
```

AST · строки 182–196

```
184 Если (IsValid(OutFailureReason))
186   Вызывает FTextLocalizationManager::Get().RegisterPolyglotTextData(*this)
187   Если (!FText::FindTextInLiveTable_Advanced(Namespace, Key, CachedText, &NativeString))
189     Вызывает ClearCache()
192 Иначе
194   Вызывает ClearCache()
```

<a id="sym-1195656"></a>

## FPolyglotTextData::ClearCache

Source/Runtime/Core/Private/Internationalization/PolyglotTextData.cpp, строка 198 · function

```
void FPolyglotTextData::ClearCache()
```

AST · строки 198–201

```
200 Записывает в CachedText значение FText::GetEmpty()
```

<a id="sym-1195657"></a>

## FPolyglotTextSource::GetNativeCultureName

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 16 · function

```
bool FPolyglotTextSource::GetNativeCultureName(const ELocalizedTextSourceCategory InCategory,FString & OutNativeCultureName)
```

AST · строки 16–30

```
18 Объявляет — FScopeLock ScopeLock(&PolyglotDataCS);
20 Если (FCultureInfo* CultureInfo = AvailableCultureInfo.Find(InCategory))
22   Если (CultureInfo->NativeCultures.Num() > 0)
24     Записывает в OutNativeCultureName значение CultureInfo->NativeCultures.CreateConstIterator()->Key
25     Возвращает true
29 Возвращает false
```

<a id="sym-1195658"></a>

## FPolyglotTextSource::GetLocalizedCultureNames

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 32 · function

```
void FPolyglotTextSource::GetLocalizedCultureNames(const ELocalizationLoadFlags InLoadFlags,TSet<FString> & OutLocalizedCultureNames)
```

AST · строки 32–64

```
34 Объявляет — auto AppendCulturesForCategory = [this, &OutLocalizedCultureNames](const ELocalizedTextSourceCategory InCategory) { auto AppendCulturesForMap = [&OutLocalizedCultureNames](const TMap<FString, int32>& CulturesMap) { TArray<FString> Cultures; CulturesMap.GenerateKeyArray(Cultures); OutLocalizedCultureNames.Append(MoveTemp(Cultures)); }; if (FCultureInfo* CultureInfo = AvailableCultureInfo.Find(InCategory)) { AppendCulturesForMap(CultureInfo->NativeCultures); AppendCulturesForMap(CultureInfo->LocalizedCultures); } };
50 Объявляет — FScopeLock ScopeLock(&PolyglotDataCS);
52 Если (EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Editor))
54   Вызывает AppendCulturesForCategory(ELocalizedTextSourceCategory::Editor)
56 Если (EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Game))
58   Вызывает AppendCulturesForCategory(ELocalizedTextSourceCategory::Game)
60 Если (EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Engine))
62   Вызывает AppendCulturesForCategory(ELocalizedTextSourceCategory::Engine)
```

<a id="sym-1195659"></a>

## FPolyglotTextSource::GetLocalizedCultureNames::__anonc9e801400102

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 35 · function

```
FPolyglotTextSource::GetLocalizedCultureNames::__anonc9e801400102(const ELocalizedTextSourceCategory InCategory)
```

Лямбда AST · строки 35–48

```
34 Захват лямбды — [this, &OutLocalizedCultureNames]
36 Объявляет — auto AppendCulturesForMap = [&OutLocalizedCultureNames](const TMap<FString, int32>& CulturesMap) { TArray<FString> Cultures; CulturesMap.GenerateKeyArray(Cultures); OutLocalizedCultureNames.Append(MoveTemp(Cultures)); };
43 Если (FCultureInfo* CultureInfo = AvailableCultureInfo.Find(InCategory))
45   Вызывает AppendCulturesForMap(CultureInfo->NativeCultures)
46   Вызывает AppendCulturesForMap(CultureInfo->LocalizedCultures)
```

<a id="sym-1195660"></a>

## FPolyglotTextSource::GetLocalizedCultureNames::__anonc9e801400102::__anonc9e801400202

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 37 · function

```
FPolyglotTextSource::GetLocalizedCultureNames::__anonc9e801400102::__anonc9e801400202(const TMap<FString, int32>& CulturesMap)
```

Лямбда AST · строки 37–41

```
36 Захват лямбды — [&OutLocalizedCultureNames]
38 Объявляет — TArray<FString> Cultures;
39 Вызывает CulturesMap.GenerateKeyArray(Cultures)
40 Вызывает OutLocalizedCultureNames.Append(MoveTemp(Cultures))
```

<a id="sym-1195661"></a>

## FPolyglotTextSource::AddPolyglotDataToResource

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 66 · function

```
void FPolyglotTextSource::AddPolyglotDataToResource(const FPolyglotTextData & InPolyglotTextData,const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource) const
```

AST · строки 66–173

```
68 Объявляет — auto ShouldLoadLocalizedText = [InLoadFlags, &InPolyglotTextData]() -> bool { switch (InPolyglotTextData.GetCategory()) { case ELocalizedTextSourceCategory::Game: return ShouldLoadGame(InLoadFlags); case ELocalizedTextSourceCategory::Engine: return ShouldLoadEngine(InLoadFlags); case ELocalizedTextSourceCategory::Editor: return ShouldLoadEditor(InLoadFlags); default: checkf(false, TEXT("Unknown ELocalizedTextSourceCategory!")); break; } return false; };
85 Объявляет — auto GetLocalizedStringForPolyglotData = [&InPolyglotTextData](TArrayView<const FString> InCulturesToCheck, FString& OutLocalizedString, int32* OutLocalizedPriority = nullptr) -> bool { for (int32 CultureIndex = 0; CultureIndex < InCulturesToCheck.Num(); ++CultureIndex) { const FString& CultureName = InCulturesToCheck[CultureIndex]; if (InPolyglotTextData.GetLocalizedString(CultureName, OutLocalizedString)) { if (OutLocalizedPriority) { *OutLocalizedPriority = CultureIndex; } return true; } } if (InPolyglotTextData.IsMinimalPatch()) { return false; } if (OutLocalizedPriority) { *OutLocalizedPriority = 0; } OutLocalizedString = InPolyglotTextData.GetNativeString(); return true; };
114 Объявляет — const int32 BaseResourcePriority = GetPriority() * -1;
115 Объявляет — const int32 NativeResourcePriority = BaseResourcePriority + InPrioritizedCultures.Num();
116 Объявляет — const int32 NormalNativeResourcePriority = ELocalizedTextSourcePriority::Normal + InPrioritizedCultures.Num();
117 Объявляет — const FString NativeCulture = InPolyglotTextData.ResolveNativeCulture();
120 Если (ShouldLoadNative(InLoadFlags) && !InPrioritizedCultures.Contains(NativeCulture))
122   Объявляет — FString LocalizedString;
123   Если (GetLocalizedStringForPolyglotData(TArrayView<const FString>(&NativeCulture, 1), LocalizedString))
127     Объявляет — const int32 ResolvedNativeResourcePriority = InPolyglotTextData.IsMinimalPatch() ? NormalNativeResourcePriority : NativeResourcePriority;
129     Вызывает InOutNativeResource.AddEntry( InPolyglotTextData.GetNamespace(), InPolyglotTextData.GetKey(), InPolyglotTextData.GetNativeString(), LocalizedString, ResolvedNativeResourcePriority )
139 Если (ShouldLoadLocalizedText())
141   Если (InPolyglotTextData.GetCategory() == ELocalizedTextSourceCategory::Game && ShouldLoadNativeGameData(InLoadFlags))
144     Объявляет — FString LocalizedString;
145     Если (GetLocalizedStringForPolyglotData(TArrayView<const FString>(&NativeCulture, 1), LocalizedString))
147       Вызывает InOutLocalizedResource.AddEntry( InPolyglotTextData.GetNamespace(), InPolyglotTextData.GetKey(), InPolyglotTextData.GetNativeString(), LocalizedString, NativeResourcePriority )
156   Иначе
159     Объявляет — int32 LocalizedPriority = 0;
160     Объявляет — FString LocalizedString;
161     Если (GetLocalizedStringForPolyglotData(InPrioritizedCultures, LocalizedString, &LocalizedPriority))
163       Вызывает InOutLocalizedResource.AddEntry( InPolyglotTextData.GetNamespace(), InPolyglotTextData.GetKey(), InPolyglotTextData.GetNativeString(), LocalizedString, BaseResourcePriority + LocalizedPriority )
```

<a id="sym-1195662"></a>

## FPolyglotTextSource::AddPolyglotDataToResource::__anonc9e801400302

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 69 · function

```
bool FPolyglotTextSource::AddPolyglotDataToResource::__anonc9e801400302()
```

Лямбда AST · строки 69–83

```
68 Захват лямбды — [InLoadFlags, &InPolyglotTextData]
70 Выбор ветви — switch (InPolyglotTextData.GetCategory())
72   Ветка ELocalizedTextSourceCategory::Game
73     Возвращает ShouldLoadGame(InLoadFlags)
74   Ветка ELocalizedTextSourceCategory::Engine
75     Возвращает ShouldLoadEngine(InLoadFlags)
76   Ветка ELocalizedTextSourceCategory::Editor
77     Возвращает ShouldLoadEditor(InLoadFlags)
78   Ветка default
79     Вызывает checkf(false, TEXT("Unknown ELocalizedTextSourceCategory!"))
80     Выходит из ближайшего цикла или switch — break;
82 Возвращает false
```

<a id="sym-1195663"></a>

## FPolyglotTextSource::AddPolyglotDataToResource::__anonc9e801400402

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 86 · function

```
bool FPolyglotTextSource::AddPolyglotDataToResource::__anonc9e801400402(TArrayView<const FString> InCulturesToCheck, FString& OutLocalizedString, int32* OutLocalizedPriority = nullptr)
```

Лямбда AST · строки 86–112

```
85 Захват лямбды — [&InPolyglotTextData]
87 Цикл — for (int32 CultureIndex = 0; CultureIndex < InCulturesToCheck.Num(); ++CultureIndex)
89   Объявляет — const FString& CultureName = InCulturesToCheck[CultureIndex];
91   Если (InPolyglotTextData.GetLocalizedString(CultureName, OutLocalizedString))
93     Если (OutLocalizedPriority)
95       Записывает в *OutLocalizedPriority значение CultureIndex
97     Возвращает true
101 Если (InPolyglotTextData.IsMinimalPatch())
103   Возвращает false
106 Если (OutLocalizedPriority)
108   Записывает в *OutLocalizedPriority значение 0
110 Записывает в OutLocalizedString значение InPolyglotTextData.GetNativeString()
111 Возвращает true
```

<a id="sym-1195664"></a>

## FPolyglotTextSource::LoadLocalizedResources

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 175 · function

```
void FPolyglotTextSource::LoadLocalizedResources(const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource)
```

AST · строки 175–184

```
177 Объявляет — FScopeLock ScopeLock(&PolyglotDataCS);
179 Перебор — for (const auto& PolyglotTextDataPair : PolyglotTextDataMap)
181   Объявляет — const FPolyglotTextData& PolyglotTextData = PolyglotTextDataPair.Value;
182   Вызывает AddPolyglotDataToResource(PolyglotTextData, InLoadFlags, InPrioritizedCultures, InOutNativeResource, InOutLocalizedResource)
```

<a id="sym-1195665"></a>

## FPolyglotTextSource::QueryLocalizedResource

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 186 · function

```
EQueryLocalizedResourceResult FPolyglotTextSource::QueryLocalizedResource(const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,const FTextId InTextId,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource)
```

AST · строки 186–197

```
188 Объявляет — FScopeLock ScopeLock(&PolyglotDataCS);
190 Если (const FPolyglotTextData* PolyglotTextData = PolyglotTextDataMap.Find(InTextId))
192   Вызывает AddPolyglotDataToResource(*PolyglotTextData, InLoadFlags, InPrioritizedCultures, InOutNativeResource, InOutLocalizedResource)
193   Возвращает EQueryLocalizedResourceResult::Found
196 Возвращает EQueryLocalizedResourceResult::NotFound
```

<a id="sym-1195666"></a>

## FPolyglotTextSource::RegisterPolyglotTextData

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 199 · function

```
void FPolyglotTextSource::RegisterPolyglotTextData(const FPolyglotTextData & InPolyglotTextData)
```

AST · строки 199–217

```
201 Вызывает check(InPolyglotTextData.IsValid())
203 Объявляет — FScopeLock ScopeLock(&PolyglotDataCS);
205 Объявляет — const FTextId Identity = FTextId(FTextKey(*InPolyglotTextData.GetNamespace()), FTextKey(*InPolyglotTextData.GetKey()));
206 Если (FPolyglotTextData* CurrentPolyglotData = PolyglotTextDataMap.Find(Identity))
208   Вызывает UnregisterCultureNames(*CurrentPolyglotData)
209   Записывает в *CurrentPolyglotData значение InPolyglotTextData
210   Вызывает RegisterCultureNames(*CurrentPolyglotData)
212 Иначе
214   Вызывает PolyglotTextDataMap.Add(Identity, InPolyglotTextData)
215   Вызывает RegisterCultureNames(InPolyglotTextData)
```

<a id="sym-1195667"></a>

## FPolyglotTextSource::RegisterCultureNames

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 219 · function

```
void FPolyglotTextSource::RegisterCultureNames(const FPolyglotTextData & InPolyglotTextData)
```

AST · строки 219–240

```
221 Объявляет — auto IncrementCultureCount = [](TMap<FString, int32>& CulturesMap, const FString& CultureName) { if (!CultureName.IsEmpty()) { int32& CultureCount = CulturesMap.FindOrAdd(CultureName); ++CultureCount; } };
230 Объявляет — FCultureInfo& CultureInfo = AvailableCultureInfo.FindOrAdd(InPolyglotTextData.GetCategory());
232 Объявляет — const FString& NativeCulture = InPolyglotTextData.GetNativeCulture();
233 Вызывает IncrementCultureCount(CultureInfo.NativeCultures, NativeCulture)
235 Объявляет — const TArray<FString> LocalizedCultures = InPolyglotTextData.GetLocalizedCultures();
236 Перебор — for (const FString& LocalizedCulture : LocalizedCultures)
238   Вызывает IncrementCultureCount(CultureInfo.LocalizedCultures, LocalizedCulture)
```

<a id="sym-1195668"></a>

## FPolyglotTextSource::RegisterCultureNames::__anonc9e801400502

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 222 · function

```
FPolyglotTextSource::RegisterCultureNames::__anonc9e801400502(TMap<FString, int32>& CulturesMap, const FString& CultureName)
```

Лямбда AST · строки 222–228

```
221 Захват лямбды — []
223 Если (!CultureName.IsEmpty())
225   Объявляет — int32& CultureCount = CulturesMap.FindOrAdd(CultureName);
226   Операция — ++CultureCount
```

<a id="sym-1195669"></a>

## FPolyglotTextSource::UnregisterCultureNames

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 242 · function

```
void FPolyglotTextSource::UnregisterCultureNames(const FPolyglotTextData & InPolyglotTextData)
```

AST · строки 242–268

```
244 Объявляет — auto DecrementCultureCount = [](TMap<FString, int32>& CulturesMap, const FString& CultureName) { if (!CultureName.IsEmpty()) { int32& CultureCount = CulturesMap.FindOrAdd(CultureName); --CultureCount; check(CultureCount >= 0); if (CultureCount == 0) { CulturesMap.Remove(CultureName); } } };
258 Объявляет — FCultureInfo& CultureInfo = AvailableCultureInfo.FindOrAdd(InPolyglotTextData.GetCategory());
260 Объявляет — const FString& NativeCulture = InPolyglotTextData.GetNativeCulture();
261 Вызывает DecrementCultureCount(CultureInfo.NativeCultures, NativeCulture)
263 Объявляет — const TArray<FString> LocalizedCultures = InPolyglotTextData.GetLocalizedCultures();
264 Перебор — for (const FString& LocalizedCulture : LocalizedCultures)
266   Вызывает DecrementCultureCount(CultureInfo.LocalizedCultures, LocalizedCulture)
```

<a id="sym-1195670"></a>

## FPolyglotTextSource::UnregisterCultureNames::__anonc9e801400602

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.cpp, строка 245 · function

```
FPolyglotTextSource::UnregisterCultureNames::__anonc9e801400602(TMap<FString, int32>& CulturesMap, const FString& CultureName)
```

Лямбда AST · строки 245–256

```
244 Захват лямбды — []
246 Если (!CultureName.IsEmpty())
248   Объявляет — int32& CultureCount = CulturesMap.FindOrAdd(CultureName);
249   Операция — --CultureCount
250   Вызывает check(CultureCount >= 0)
251   Если (CultureCount == 0)
253     Вызывает CulturesMap.Remove(CultureName)
```

<a id="sym-1195671"></a>

## FPolyglotTextSource::GetPriority

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.h, строка 18 · function

```
int32 FPolyglotTextSource::GetPriority() const
```

AST · строки 18–18

```
18 Возвращает ELocalizedTextSourcePriority::Highest
```

<a id="sym-1195672"></a>

## FPolyglotTextSource::GetNativeCultureName

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.h, строка 19 · prototype

```
bool FPolyglotTextSource::GetNativeCultureName(const ELocalizedTextSourceCategory InCategory,FString & OutNativeCultureName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195657)

<a id="sym-1195673"></a>

## FPolyglotTextSource::GetLocalizedCultureNames

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.h, строка 20 · prototype

```
void FPolyglotTextSource::GetLocalizedCultureNames(const ELocalizationLoadFlags InLoadFlags,TSet<FString> & OutLocalizedCultureNames)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195658)

<a id="sym-1195674"></a>

## FPolyglotTextSource::LoadLocalizedResources

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.h, строка 21 · prototype

```
void FPolyglotTextSource::LoadLocalizedResources(const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195664)

<a id="sym-1195675"></a>

## FPolyglotTextSource::QueryLocalizedResource

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.h, строка 22 · prototype

```
EQueryLocalizedResourceResult FPolyglotTextSource::QueryLocalizedResource(const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,const FTextId InTextId,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195665)

<a id="sym-1195676"></a>

## FPolyglotTextSource::RegisterPolyglotTextData

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.h, строка 27 · prototype

```
void FPolyglotTextSource::RegisterPolyglotTextData(const FPolyglotTextData & InPolyglotTextData)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195666)

Комментарий исходника

```
Register a polyglot text data with this localized text source.
```

<a id="sym-1195677"></a>

## FPolyglotTextSource::RegisterCultureNames

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.h, строка 33 · prototype

```
void FPolyglotTextSource::RegisterCultureNames(const FPolyglotTextData & InPolyglotTextData)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195667)

Комментарий исходника

```
Register the culture names associated with the given polyglot data (called as it is added to the map).
```

<a id="sym-1195678"></a>

## FPolyglotTextSource::UnregisterCultureNames

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.h, строка 38 · prototype

```
void FPolyglotTextSource::UnregisterCultureNames(const FPolyglotTextData & InPolyglotTextData)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195669)

Комментарий исходника

```
Unregister the culture names associated with the given polyglot data (called as it is removed from the map).
```

<a id="sym-1195679"></a>

## FPolyglotTextSource::AddPolyglotDataToResource

Source/Runtime/Core/Private/Internationalization/PolyglotTextSource.h, строка 43 · prototype

```
void FPolyglotTextSource::AddPolyglotDataToResource(const FPolyglotTextData & InPolyglotTextData,const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195661)

Комментарий исходника

```
Add the given polyglot data to the output localization resources (common logic to LoadLocalizedResources and QueryLocalizedResource).
```

<a id="sym-1195680"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogStringTable)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1195681"></a>

## FStringTableEntry::FStringTableEntry

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 40 · function

```
FStringTableEntry::FStringTableEntry()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1195682"></a>

## FStringTableEntry::FStringTableEntry

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 45 · function

```
FStringTableEntry::FStringTableEntry(FStringTableConstRef InOwnerTable,FString InSourceString,FTextId InDisplayStringId,FString InDevNotes)
```

Границы Ctags · строки 45–56

```
55 Пустое тело функции.
```

<a id="sym-1195683"></a>

## FStringTableEntry::IsOwned

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 58 · function

```
bool FStringTableEntry::IsOwned() const
```

Возвращает результат OwnerTable.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает OwnerTable.IsValid()
```

<a id="sym-1195684"></a>

## FStringTableEntry::Disown

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 63 · function

```
void FStringTableEntry::Disown()
```

Передаёт управление OwnerTable.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает OwnerTable.Reset()
```

<a id="sym-1195685"></a>

## FStringTableEntry::IsOwnedBy

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 68 · function

```
bool FStringTableEntry::IsOwnedBy(const FStringTable & InStringTable) const
```

AST · строки 68–71

```
70 Возвращает OwnerTable.Pin().Get() == &InStringTable
```

<a id="sym-1195686"></a>

## FStringTableEntry::GetSourceString

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 73 · function

```
const FString & FStringTableEntry::GetSourceString() const
```

Границы Ctags · строки 73–76

```
75 Возвращает SourceString
```

<a id="sym-1195687"></a>

## FStringTableEntry::GetDisplayString

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 78 · function

```
FTextConstDisplayStringPtr FStringTableEntry::GetDisplayString() const
```

AST · строки 78–85

```
80 Если (FTextLocalizationManager::IsDisplayStringSupportEnabled())
82   Возвращает FTextLocalizationManager::Get().GetDisplayString(DisplayStringId.GetNamespace(), DisplayStringId.GetKey(), &SourceString)
84 Возвращает nullptr
```

<a id="sym-1195688"></a>

## FStringTableEntry::GetDisplayStringId

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 87 · function

```
FTextId FStringTableEntry::GetDisplayStringId() const
```

AST · строки 87–90

```
89 Возвращает DisplayStringId
```

<a id="sym-1195689"></a>

## FStringTableEntry::GetPlaceholderSourceString

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 92 · function

```
const FString & FStringTableEntry::GetPlaceholderSourceString()
```

Границы Ctags · строки 92–96

```
94 Объявляет — static const FString MissingSourceString = "<MISSING STRING TABLE ENTRY>";
95 Возвращает MissingSourceString
```

<a id="sym-1195690"></a>

## FStringTable::FStringTable

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 99 · function

```
FStringTable::FStringTable()
```

AST · строки 99–104

```
100 Инициализирует — : OwnerAsset(nullptr) , bIsLoaded(true) , bIsInternal(false)
103 Пустое тело функции.
```

<a id="sym-1195691"></a>

## FStringTable::~FStringTable

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 106 · function

```
FStringTable::~FStringTable()
```

Передаёт управление ClearSourceStrings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–110

```
109 Вызывает ClearSourceStrings()
```

<a id="sym-1195692"></a>

## FStringTable::GetOwnerAsset

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 112 · function

```
UStringTable * FStringTable::GetOwnerAsset() const
```

AST · строки 112–115

```
114 Возвращает OwnerAsset
```

<a id="sym-1195693"></a>

## FStringTable::SetOwnerAsset

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 117 · function

```
void FStringTable::SetOwnerAsset(UStringTable * InOwnerAsset)
```

Выполняет присваивание OwnerAsset из InOwnerAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в OwnerAsset значение InOwnerAsset
```

<a id="sym-1195694"></a>

## FStringTable::IsLoaded

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 122 · function

```
bool FStringTable::IsLoaded() const
```

AST · строки 122–125

```
124 Возвращает bIsLoaded
```

<a id="sym-1195695"></a>

## FStringTable::IsLoaded

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 127 · function

```
void FStringTable::IsLoaded(const bool bInIsLoaded)
```

Выполняет присваивание bIsLoaded из bInIsLoaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в bIsLoaded значение bInIsLoaded
```

<a id="sym-1195696"></a>

## FStringTable::IsInternal

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 132 · function

```
bool FStringTable::IsInternal() const
```

AST · строки 132–135

```
134 Возвращает bIsInternal
```

<a id="sym-1195697"></a>

## FStringTable::IsInternal

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 137 · function

```
void FStringTable::IsInternal(const bool bInIsInternal)
```

Выполняет присваивание bIsInternal из bInIsInternal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в bIsInternal значение bInIsInternal
```

<a id="sym-1195698"></a>

## FStringTable::GetNamespace

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 142 · function

```
FString FStringTable::GetNamespace() const
```

Возвращает результат TableNamespace.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает TableNamespace.ToString()
```

<a id="sym-1195699"></a>

## FStringTable::SetNamespace

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 147 · function

```
void FStringTable::SetNamespace(const FTextKey & InNamespace)
```

AST · строки 147–168

```
149 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
151 Если (TableNamespace != InNamespace)
153   Записывает в TableNamespace значение InNamespace
156   Перебор — for (auto& KeyToEntryPair : KeysToEntries)
158     Объявляет — FStringTableEntryPtr OldEntry = KeyToEntryPair.Value;
159     Вызывает OldEntry->Disown()
161     Ветка препроцессора — #if WITH_EDITORONLY_DATA
162       Записывает в KeyToEntryPair.Value значение FStringTableEntry::NewStringTableEntry(AsShared(), OldEntry->GetSourceString(), FTextId(TableNamespace, KeyToEntryPair.Key), OldEntry->GetDevNotes())
163       Ветка препроцессора — #else
164         Записывает в KeyToEntryPair.Value значение FStringTableEntry::NewStringTableEntry(AsShared(), OldEntry->GetSourceString(), FTextId(TableNamespace, KeyToEntryPair.Key))
```

<a id="sym-1195700"></a>

## FStringTable::GetSourceString

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 170 · function

```
bool FStringTable::GetSourceString(const FTextKey & InKey,FString & OutSourceString) const
```

AST · строки 170–181

```
172 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
174 Объявляет — FStringTableEntryPtr TableEntry = KeysToEntries.FindRef(InKey);
175 Если (TableEntry.IsValid())
177   Записывает в OutSourceString значение TableEntry->GetSourceString()
178   Возвращает true
180 Возвращает false
```

<a id="sym-1195701"></a>

## FStringTable::SetSourceString

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 184 · function

```
void FStringTable::SetSourceString(const FTextKey & InKey,const FString & InSourceString,const FString & InDevNotes)
```

AST · строки 184–205

```
189 Вызывает checkf(!InKey.IsEmpty(), TEXT("String table key cannot be empty!"))
191 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
193 Объявляет — FStringTableEntryPtr TableEntry = KeysToEntries.FindRef(InKey);
194 Если (TableEntry.IsValid())
196   Вызывает TableEntry->Disown()
199 Ветка препроцессора — #if WITH_EDITORONLY_DATA
200   Записывает в TableEntry значение FStringTableEntry::NewStringTableEntry(AsShared(), InSourceString, FTextId(TableNamespace, InKey), InDevNotes)
201   Ветка препроцессора — #else
202     Записывает в TableEntry значение FStringTableEntry::NewStringTableEntry(AsShared(), InSourceString, FTextId(TableNamespace, InKey))
204 Вызывает KeysToEntries.Emplace(InKey, TableEntry)
```

<a id="sym-1195702"></a>

## FStringTable::RemoveSourceString

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 207 · function

```
void FStringTable::RemoveSourceString(const FTextKey & InKey)
```

AST · строки 207–218

```
209 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
211 Объявляет — FStringTableEntryPtr TableEntry = KeysToEntries.FindRef(InKey);
212 Если (TableEntry.IsValid())
214   Вызывает TableEntry->Disown()
215   Вызывает KeysToEntries.Remove(InKey)
216   Вызывает ClearMetaData(InKey)
```

<a id="sym-1195703"></a>

## FStringTable::EnumerateSourceStrings

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 221 · function

```
void FStringTable::EnumerateSourceStrings(const TFunctionRef<bool (const FString &,const FString &,const FString &)> & InEnumerator) const
```

AST · строки 221–227

```
223 Вызывает EnumerateKeysAndSourceStrings([&InEnumerator](const FTextKey& InKey, const FString& InSourceString, const FString& InDevNotes) -> bool { return InEnumerator(InKey.ToString(), InSourceString, InDevNotes); })
```

<a id="sym-1195704"></a>

## FStringTable::EnumerateSourceStrings::__anon3ec6d9380102

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 224 · function

```
bool FStringTable::EnumerateSourceStrings::__anon3ec6d9380102(const FTextKey& InKey, const FString& InSourceString, const FString& InDevNotes)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [&InEnumerator]
225 Возвращает InEnumerator(InKey.ToString(), InSourceString, InDevNotes)
```

<a id="sym-1195705"></a>

## FStringTable::EnumerateKeysAndSourceStrings

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 229 · function

```
void FStringTable::EnumerateKeysAndSourceStrings(const TFunctionRef<bool (const FTextKey &,const FString &,const FString &)> & InEnumerator) const
```

AST · строки 229–240

```
231 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
233 Перебор — for (const auto& KeyToEntryPair : KeysToEntries)
235   Если (!InEnumerator(KeyToEntryPair.Key, KeyToEntryPair.Value->GetSourceString(), KeyToEntryPair.Value->GetDevNotes()))
237     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195706"></a>

## FStringTable::EnumerateSourceStrings

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 243 · function

```
void FStringTable::EnumerateSourceStrings(const TFunctionRef<bool (const FString &,const FString &)> & InEnumerator) const
```

AST · строки 243–249

```
245 Вызывает EnumerateKeysAndSourceStrings([&InEnumerator](const FTextKey& InKey, const FString& InSourceString) -> bool { return InEnumerator(InKey.ToString(), InSourceString); })
```

<a id="sym-1195707"></a>

## FStringTable::EnumerateSourceStrings::__anon3ec6d9380202

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 246 · function

```
bool FStringTable::EnumerateSourceStrings::__anon3ec6d9380202(const FTextKey& InKey, const FString& InSourceString)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [&InEnumerator]
247 Возвращает InEnumerator(InKey.ToString(), InSourceString)
```

<a id="sym-1195708"></a>

## FStringTable::EnumerateKeysAndSourceStrings

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 251 · function

```
void FStringTable::EnumerateKeysAndSourceStrings(const TFunctionRef<bool (const FTextKey &,const FString &)> & InEnumerator) const
```

AST · строки 251–262

```
253 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
255 Перебор — for (const auto& KeyToEntryPair : KeysToEntries)
257   Если (!InEnumerator(KeyToEntryPair.Key, KeyToEntryPair.Value->GetSourceString()))
259     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195709"></a>

## FStringTable::ClearSourceStrings

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 264 · function

```
void FStringTable::ClearSourceStrings(const int32 InSlack)
```

AST · строки 264–276

```
266 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
268 Перебор — for (const auto& KeyToEntryPair : KeysToEntries)
270   Вызывает KeyToEntryPair.Value->Disown()
273 Вызывает KeysToEntries.Empty(InSlack)
275 Вызывает ClearMetaData(InSlack)
```

<a id="sym-1195710"></a>

## FStringTable::FindEntry

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 278 · function

```
FStringTableEntryConstPtr FStringTable::FindEntry(const FTextKey & InKey) const
```

AST · строки 278–282

```
280 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
281 Возвращает KeysToEntries.FindRef(InKey)
```

<a id="sym-1195711"></a>

## FStringTable::FindKey

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 284 · function

```
bool FStringTable::FindKey(const FStringTableEntryConstRef & InEntry,FString & OutKey) const
```

AST · строки 284–293

```
286 Объявляет — FTextKey TmpKey;
287 Если (FindKey(InEntry, TmpKey))
289   Вызывает TmpKey.ToString(OutKey)
290   Возвращает true
292 Возвращает false
```

<a id="sym-1195712"></a>

## FStringTable::FindKey

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 295 · function

```
bool FStringTable::FindKey(const FStringTableEntryConstRef & InEntry,FTextKey & OutKey) const
```

AST · строки 295–311

```
297 Если (InEntry->IsOwnedBy(*this))
299   Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
301   Перебор — for (const auto& KeyToEntryPair : KeysToEntries)
303     Если (KeyToEntryPair.Value == InEntry)
305       Записывает в OutKey значение KeyToEntryPair.Key
306       Возвращает true
310 Возвращает false
```

<a id="sym-1195713"></a>

## FStringTable::GetMetaData

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 313 · function

```
FString FStringTable::GetMetaData(const FTextKey & InKey,const FName InMetaDataId) const
```

AST · строки 313–323

```
315 Объявляет — UE::TScopeLock MetaDataLock(KeysToMetaDataCS);
317 Объявляет — const FMetaDataMap* MetaDataMap = KeysToMetaData.Find(InKey);
318 Если (MetaDataMap)
320   Возвращает MetaDataMap->FindRef(InMetaDataId)
322 Возвращает FString()
```

<a id="sym-1195714"></a>

## FStringTable::SetMetaData

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 325 · function

```
void FStringTable::SetMetaData(const FTextKey & InKey,const FName InMetaDataId,const FString & InMetaDataValue)
```

AST · строки 325–331

```
327 Объявляет — UE::TScopeLock MetaDataLock(KeysToMetaDataCS);
329 Объявляет — FMetaDataMap& MetaDataMap = KeysToMetaData.FindOrAdd(InKey);
330 Вызывает MetaDataMap.Add(InMetaDataId, InMetaDataValue)
```

<a id="sym-1195715"></a>

## FStringTable::RemoveMetaData

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 333 · function

```
void FStringTable::RemoveMetaData(const FTextKey & InKey,const FName InMetaDataId)
```

AST · строки 333–346

```
335 Объявляет — UE::TScopeLock MetaDataLock(KeysToMetaDataCS);
337 Объявляет — FMetaDataMap* MetaDataMap = KeysToMetaData.Find(InKey);
338 Если (MetaDataMap)
340   Вызывает MetaDataMap->Remove(InMetaDataId)
341   Если (MetaDataMap->Num() == 0)
343     Вызывает KeysToMetaData.Remove(InKey)
```

<a id="sym-1195716"></a>

## FStringTable::EnumerateMetaData

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 348 · function

```
void FStringTable::EnumerateMetaData(const FTextKey & InKey,const TFunctionRef<bool (FName,const FString &)> & InEnumerator) const
```

AST · строки 348–363

```
350 Объявляет — UE::TScopeLock MetaDataLock(KeysToMetaDataCS);
352 Объявляет — const FMetaDataMap* MetaDataMap = KeysToMetaData.Find(InKey);
353 Если (MetaDataMap)
355   Перебор — for (const auto& IdToMetaDataPair : *MetaDataMap)
357     Если (!InEnumerator(IdToMetaDataPair.Key, IdToMetaDataPair.Value))
359       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195717"></a>

## FStringTable::ClearMetaData

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 365 · function

```
void FStringTable::ClearMetaData(const FTextKey & InKey)
```

AST · строки 365–369

```
367 Объявляет — UE::TScopeLock MetaDataLock(KeysToMetaDataCS);
368 Вызывает KeysToMetaData.Remove(InKey)
```

<a id="sym-1195718"></a>

## FStringTable::ClearMetaData

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 371 · function

```
void FStringTable::ClearMetaData(const int32 InSlack)
```

AST · строки 371–375

```
373 Объявляет — UE::TScopeLock MetaDataLock(KeysToMetaDataCS);
374 Вызывает KeysToMetaData.Empty(InSlack)
```

<a id="sym-1195719"></a>

## FStringTable::Serialize

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 377 · function

```
void FStringTable::Serialize(FArchive & Ar)
```

AST · строки 377–472

```
379 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
380 Объявляет — UE::TScopeLock MetaDataLock(KeysToMetaDataCS);
382 Вызывает TableNamespace.SerializeAsString(Ar)
383 Ветка препроцессора — #if WITH_EDITORONLY_DATA
384   Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
387 Если (Ar.IsSaving())
391   Объявляет — int32 NumEntries = KeysToEntries.Num();
392   Операция — Ar << NumEntries
394   Перебор — for (const auto& KeyToEntryPair : KeysToEntries)
396     Объявляет — FTextKey Key = KeyToEntryPair.Key;
397     Вызывает Key.SerializeAsString(Ar)
399     Объявляет — FString SourceString = KeyToEntryPair.Value->GetSourceString();
400     Операция — Ar << SourceString
402     Ветка препроцессора — #if WITH_EDITORONLY_DATA
403       Если (!Ar.IsCooking() && !Ar.IsFilterEditorOnly())
405         Объявляет — FString DevNotes = KeyToEntryPair.Value->GetDevNotes();
406         Операция — Ar << DevNotes
414   Объявляет — TMap<FString, FMetaDataMap, FDefaultSetAllocator, FLocKeyMapFuncs<FMetaDataMap>> TmpKeysToMetaData;
415   Вызывает TmpKeysToMetaData.Reserve(KeysToMetaData.Num())
416   Перебор — for (const auto& KeyToMetaDataPair : KeysToMetaData)
418     Вызывает TmpKeysToMetaData.Add(KeyToMetaDataPair.Key.ToString(), KeyToMetaDataPair.Value)
421   Операция — Ar << TmpKeysToMetaData
424 Иначе
424   Если (Ar.IsLoading())
428     Объявляет — int32 NumEntries = 0;
429     Операция — Ar << NumEntries
431     Вызывает ClearSourceStrings(NumEntries)
432     Цикл — for (int32 EntryIndex = 0; EntryIndex < NumEntries; ++EntryIndex)
434       Объявляет — FTextKey Key;
435       Вызывает Key.SerializeAsString(Ar)
437       Объявляет — FString SourceString;
438       Операция — Ar << SourceString
439       Ветка препроцессора — #if WITH_EDITORONLY_DATA
440         Объявляет — FString DevNotes;
441         Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AddDevNotesToFText && !Ar.IsFilterEditorOnly())
443           Операция — Ar << DevNotes
446         Объявляет — FStringTableEntryRef TableEntry = FStringTableEntry::NewStringTableEntry(AsShared(), SourceString, FTextId(TableNamespace, Key), DevNotes);
447         Ветка препроцессора — #else
448           Объявляет — FStringTableEntryRef TableEntry = FStringTableEntry::NewStringTableEntry(AsShared(), SourceString, FTextId(TableNamespace, Key));
450       Вызывает KeysToEntries.Emplace(Key, TableEntry)
456     Объявляет — TMap<FString, FMetaDataMap, FDefaultSetAllocator, FLocKeyMapFuncs<FMetaDataMap>> TmpKeysToMetaData;
457     Операция — Ar << TmpKeysToMetaData
459     Вызывает KeysToMetaData.Reset()
460     Вызывает KeysToMetaData.Reserve(TmpKeysToMetaData.Num())
461     Перебор — for (auto& TmpKeyToMetaDataPair : TmpKeysToMetaData)
463       Вызывает KeysToMetaData.Add(TmpKeyToMetaDataPair.Key, MoveTemp(TmpKeyToMetaDataPair.Value))
468 Если (KeysToEntries.Num() > 0)
470   Вызывает Ar.ThisRequiresLocalizationGather()
```

<a id="sym-1195720"></a>

## FStringTable::ExportStrings

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 474 · function

```
bool FStringTable::ExportStrings(const FString & InFilename) const
```

Возвращает результат ExportStringsToCSVFile с аргументами InFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает ExportStringsToCSVFile(InFilename)
```

<a id="sym-1195721"></a>

## FStringTable::ExportStringsToCSVString

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 479 · function

```
FString FStringTable::ExportStringsToCSVString() const
```

AST · строки 479–557

```
481 Объявляет — FString ExportedStrings;
484 Объявляет — UE::TScopeLock KeyMappingLock(KeyMappingCS);
485 Объявляет — UE::TScopeLock MetaDataLock(KeysToMetaDataCS);
488 Объявляет — TSet<FName> MetaDataColumnNames;
489 Перебор — for (const auto& KeyToMetaDataPair : KeysToMetaData)
491   Перебор — for (const auto& IdToMetaDataPair : KeyToMetaDataPair.Value)
493     Вызывает MetaDataColumnNames.Add(IdToMetaDataPair.Key)
498 Обновляет ExportedStrings операцией += с TEXT("Key,SourceString")
499 Ветка препроцессора — #if WITH_EDITORONLY_DATA
500   Обновляет ExportedStrings операцией += с TEXT(",DevNotes")
502 Перебор — for (const FName& MetaDataColumnName : MetaDataColumnNames)
504   Обновляет ExportedStrings операцией += с TEXT(",")
505   Обновляет ExportedStrings операцией += с MetaDataColumnName.ToString()
507 Обновляет ExportedStrings операцией += с TEXT("\n")
510 Перебор — for (const auto& KeyToEntryPair : KeysToEntries)
512   Объявляет — FString ExportedKey = KeyToEntryPair.Key.ToString();
513   Вызывает ExportedKey.ReplaceCharWithEscapedCharInline()
514   Вызывает ExportedKey.ReplaceInline(TEXT("\""), TEXT("\"\""))
516   Объявляет — FString ExportedSourceString = KeyToEntryPair.Value->GetSourceString().ReplaceCharWithEscapedChar();
517   Вызывает ExportedSourceString.ReplaceInline(TEXT("\""), TEXT("\"\""))
519   Обновляет ExportedStrings операцией += с TEXT("\"")
520   Обновляет ExportedStrings операцией += с ExportedKey
521   Обновляет ExportedStrings операцией += с TEXT("\"")
523   Обновляет ExportedStrings операцией += с TEXT(",")
525   Обновляет ExportedStrings операцией += с TEXT("\"")
526   Обновляет ExportedStrings операцией += с ExportedSourceString
527   Обновляет ExportedStrings операцией += с TEXT("\"")
529   Ветка препроцессора — #if WITH_EDITORONLY_DATA
530     Объявляет — FString ExportedDevNotes = KeyToEntryPair.Value->GetDevNotes().ReplaceCharWithEscapedChar();
531     Вызывает ExportedDevNotes.ReplaceInline(TEXT("\""), TEXT("\"\""))
533     Обновляет ExportedStrings операцией += с TEXT(",")
535     Обновляет ExportedStrings операцией += с TEXT("\"")
536     Обновляет ExportedStrings операцией += с ExportedDevNotes
537     Обновляет ExportedStrings операцией += с TEXT("\"")
540   Перебор — for (const FName& MetaDataColumnName : MetaDataColumnNames)
542     Объявляет — FString ExportedMetaData = GetMetaData(KeyToEntryPair.Key, MetaDataColumnName);
543     Вызывает ExportedMetaData.ReplaceInline(TEXT("\""), TEXT("\"\""))
545     Обновляет ExportedStrings операцией += с TEXT(",")
547     Обновляет ExportedStrings операцией += с TEXT("\"")
548     Обновляет ExportedStrings операцией += с ExportedMetaData
549     Обновляет ExportedStrings операцией += с TEXT("\"")
552   Обновляет ExportedStrings операцией += с TEXT("\n")
556 Возвращает ExportedStrings
```

<a id="sym-1195722"></a>

## FStringTable::ExportStringsToCSVFile

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 559 · function

```
bool FStringTable::ExportStringsToCSVFile(const FString & InFilename) const
```

AST · строки 559–563

```
561 Объявляет — FString ExportedStrings = ExportStringsToCSVString();
562 Возвращает FFileHelper::SaveStringToFile(ExportedStrings, *InFilename)
```

<a id="sym-1195723"></a>

## FStringTable::ImportStrings

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 565 · function

```
bool FStringTable::ImportStrings(const FString & InFilename)
```

Возвращает результат ImportStringsFromCSVFile с аргументами InFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–568

```
567 Возвращает ImportStringsFromCSVFile(InFilename)
```

<a id="sym-1195724"></a>

## FStringTable::ImportStringsFromCSVString

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 570 · function

```
bool FStringTable::ImportStringsFromCSVString(const FString & InCSVString,const TCHAR * InErrorContext)
```

AST с фрагментами · строки 570–685

```
572 Объявляет — const FCsvParser ImportedStringsParser(InCSVString);
573 Объявляет — const FCsvParser::FRows& Rows = ImportedStringsParser.GetRows();
576 Если (Rows.Num() <= 1)
578   Вызывает UE_LOGF(LogStringTable, Warning, "Failed to import string table from '%ls'. Incorrect number of rows (must be at least 2).", InErrorContext)
579   Возвращает false
582 Объявляет — int32 KeyColumn = INDEX_NONE;
583 Объявляет — int32 SourceStringColumn = INDEX_NONE;
584 Ветка препроцессора — #if WITH_EDITORONLY_DATA
585   Объявляет — int32 DevNotesColumn = INDEX_NONE;
587 Объявляет — TMap<FName, int32> MetaDataColumns;
591 Объявляет — const TArray<const TCHAR*>& Cells = Rows[0];
593 Цикл — for (int32 CellIdx = 0; CellIdx < Cells.Num(); ++CellIdx)
595   Объявляет — const TCHAR* Cell = Cells[CellIdx];
596   Если (FCString::Stricmp(Cell, TEXT("Key")) == 0 && KeyColumn == INDEX_NONE)
598     Записывает в KeyColumn значение CellIdx
600   Иначе
600     Если (FCString::Stricmp(Cell, TEXT("SourceString")) == 0 && SourceStringColumn == INDEX_NONE)
602       Записывает в SourceStringColumn значение CellIdx
604   Ветка препроцессора — #if WITH_EDITORONLY_DATA
605     Объявляет — else if(FCString::Stricmp(Cell, TEXT("DevNotes")) == 0 && DevNotesColumn == INDEX_NONE)
607     Записывает в DevNotesColumn значение CellIdx
610   Операция — else { const FName MetaDataName = Cell
613   Если (!MetaDataName.IsNone())
615     Вызывает MetaDataColumns.Add(MetaDataName, CellIdx)
620 Объявляет — bool bValidHeader = true;
621 Если (KeyColumn == INDEX_NONE)
623   Записывает в bValidHeader значение false
624   Вызывает UE_LOGF(LogStringTable, Warning, "Failed to import string table from '%ls'. Failed to find required column 'Key'.", InErrorContext)
626 Если (SourceStringColumn == INDEX_NONE)
628   Записывает в bValidHeader значение false
629   Вызывает UE_LOGF(LogStringTable, Warning, "Failed to import string table from '%ls'. Failed to find required column 'SourceString'.", InErrorContext)
631 Если (!bValidHeader)
633   Возвращает false
```

<a id="sym-1195725"></a>

## FStringTable::ImportStringsFromCSVFile

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 687 · function

```
bool FStringTable::ImportStringsFromCSVFile(const FString & InFilename)
```

AST · строки 687–696

```
689 Объявляет — FString ImportedStrings;
690 Если (!FFileHelper::LoadFileToString(ImportedStrings, *InFilename))
692   Вызывает UE_LOGF(LogStringTable, Warning, "Failed to import string table from '%ls'. Could not open file.", *InFilename)
693   Возвращает false
695 Возвращает ImportStringsFromCSVString(ImportedStrings, *InFilename)
```

<a id="sym-1195726"></a>

## FStringTableRedirects::InitStringTableRedirects

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 699 · function

```
void FStringTableRedirects::InitStringTableRedirects()
```

AST · строки 699–749

```
701 Вызывает check(GConfig)
703 Объявляет — const FConfigSection* CoreStringTableSection = GConfig->GetSection(TEXT("Core.StringTable"), false, GEngineIni);
704 Если (CoreStringTableSection)
706   Цикл — for (FConfigSection::TConstIterator It(*CoreStringTableSection); It; ++It)
708     Объявляет — static const FName StringTableRedirectsName = "StringTableRedirects";
709     Если (It.Key() == StringTableRedirectsName)
711       Объявляет — const FString& ConfigValue = It.Value().GetValue();
713       Объявляет — FName OldStringTable;
714       Объявляет — FName NewStringTable;
716       Объявляет — FString OldKey;
717       Объявляет — FString NewKey;
719       Если (FParse::Value(*ConfigValue, TEXT("OldStringTable="), OldStringTable))
721         Вызывает FParse::Value(*ConfigValue, TEXT("NewStringTable="), NewStringTable)
722         Вызывает UE_CLOGF(NewStringTable.IsNone(), LogStringTable, Warning, "Failed to parse string table redirect '%ls'. Missing or empty 'NewStringTable'.", *ConfigValue)
724         Если (!NewStringTable.IsNone())
726           Вызывает StringTableRedirects::TableIdRedirects.Add(OldStringTable, NewStringTable)
729       Иначе
729         Если (FParse::Value(*ConfigValue, TEXT("StringTable="), OldStringTable))
731           Вызывает FParse::Value(*ConfigValue, TEXT("OldKey="), OldKey)
732           Вызывает UE_CLOGF(OldKey.IsEmpty(), LogStringTable, Warning, "Failed to parse string table redirect '%ls'. Missing or empty 'OldKey'.", *ConfigValue)
734           Вызывает FParse::Value(*ConfigValue, TEXT("NewKey="), NewKey)
735           Вызывает UE_CLOGF(NewKey.IsEmpty(), LogStringTable, Warning, "Failed to parse string table redirect '%ls'. Missing or empty 'NewKey'.", *ConfigValue)
737           Если (!OldKey.IsEmpty() && !NewKey.IsEmpty())
739             Вызывает StringTableRedirects::TableKeyRedirects.FindOrAdd(OldStringTable).Add(OldKey, NewKey)
742         Иначе
744           Вызывает UE_LOGF(LogStringTable, Warning, "Failed to parse string table redirect '%ls'. Expected 'OldStringTable' and 'NewStringTable' for a table ID redirect, or 'StringTable', 'OldKey', 'NewKey' for a key redirect.", *ConfigValue)
```

<a id="sym-1195727"></a>

## FStringTableRedirects::RedirectTableId

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 751 · function

```
void FStringTableRedirects::RedirectTableId(FName & InOutTableId)
```

AST · строки 751–765

```
754 Объявляет — const FName* RedirectedTableId = StringTableRedirects::TableIdRedirects.Find(InOutTableId);
755 Если (RedirectedTableId)
757   Записывает в InOutTableId значение *RedirectedTableId
761 Если (IStringTableEngineBridge::CanFindOrLoadStringTableAsset())
763   Вызывает IStringTableEngineBridge::RedirectStringTableAsset(InOutTableId)
```

<a id="sym-1195728"></a>

## FStringTableRedirects::RedirectKey

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 767 · function

```
void FStringTableRedirects::RedirectKey(const FName InTableId,FTextKey & InOutKey)
```

AST · строки 767–778

```
769 Объявляет — const auto* RedirectedKeyMap = StringTableRedirects::TableKeyRedirects.Find(InTableId);
770 Если (RedirectedKeyMap)
772   Объявляет — const FTextKey RedirectedKey = RedirectedKeyMap->FindRef(InOutKey);
773   Если (!RedirectedKey.IsEmpty())
775     Записывает в InOutKey значение RedirectedKey
```

<a id="sym-1195729"></a>

## FStringTableRedirects::RedirectTableIdAndKey

Source/Runtime/Core/Private/Internationalization/StringTableCore.cpp, строка 780 · function

```
void FStringTableRedirects::RedirectTableIdAndKey(FName & InOutTableId,FTextKey & InOutKey)
```

AST · строки 780–784

```
782 Вызывает RedirectTableId(InOutTableId)
783 Вызывает RedirectKey(InOutTableId, InOutKey)
```

<a id="sym-1195730"></a>

## FStringTableRegistry::Get

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 13 · function

```
FStringTableRegistry & FStringTableRegistry::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FStringTableRegistry Instance;
16 Возвращает Instance
```

<a id="sym-1195731"></a>

## FStringTableRegistry::FStringTableRegistry

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 19 · function

```
FStringTableRegistry::FStringTableRegistry()
```

AST · строки 19–36

```
21 Ветка препроцессора — #if WITH_EDITOR
23   Если (!IsRunningCommandlet() && GIsEditor)
25     Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
26     Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
28     Если (DirectoryWatcher)
30       Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle(FPaths::EngineContentDir(), IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FStringTableRegistry::OnDirectoryChanged), EngineDirectoryWatcherHandle)
32       Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle(FPaths::ProjectContentDir(), IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FStringTableRegistry::OnDirectoryChanged), GameDirectoryWatcherHandle)
```

<a id="sym-1195732"></a>

## FStringTableRegistry::~FStringTableRegistry

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 38 · function

```
FStringTableRegistry::~FStringTableRegistry()
```

AST · строки 38–61

```
40 Ветка препроцессора — #if WITH_EDITOR
42   Если (!IsRunningCommandlet() && GIsEditor)
45     Если (FModuleManager::Get().IsModuleLoaded("DirectoryWatcher"))
47       Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::GetModuleChecked<FDirectoryWatcherModule>("DirectoryWatcher");
48       Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
50       Если (DirectoryWatcher)
52         Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(FPaths::EngineContentDir(), EngineDirectoryWatcherHandle)
53         Вызывает EngineDirectoryWatcherHandle.Reset()
55         Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(FPaths::ProjectContentDir(), GameDirectoryWatcherHandle)
56         Вызывает GameDirectoryWatcherHandle.Reset()
```

<a id="sym-1195733"></a>

## FStringTableRegistry::RegisterStringTable

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 63 · function

```
void FStringTableRegistry::RegisterStringTable(const FName InTableId,FStringTableRef InTable)
```

AST · строки 63–76

```
65 Объявляет — UE::TScopeLock RegisteredStringTablesLock(RegisteredStringTablesCS);
67 Вызывает checkf(!InTableId.IsNone(), TEXT("String table ID cannot be 'None'!"))
68 Ветка препроцессора — #if DO_CHECK
70   Объявляет — FStringTableConstPtr ExistingStringTable = RegisteredStringTables.FindRef(InTableId);
71   Вызывает checkf(!ExistingStringTable.IsValid() || IStringTableEngineBridge::IsStringTableAssetBeingReplaced(ExistingStringTable->GetOwnerAsset()), TEXT("String table ID '%s' is already in use!"), *InTableId.ToString())
75 Вызывает RegisteredStringTables.Add(InTableId, MoveTemp(InTable))
```

<a id="sym-1195734"></a>

## FStringTableRegistry::UnregisterStringTable

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 78 · function

```
bool FStringTableRegistry::UnregisterStringTable(const FName InTableId)
```

AST · строки 78–101

```
80 Объявляет — bool bDidUnregister = false;
83 Объявляет — UE::TScopeLock RegisteredStringTablesLock(RegisteredStringTablesCS);
84 Записывает в bDidUnregister значение RegisteredStringTables.Remove(InTableId) > 0
87 Ветка препроцессора — #if WITH_EDITOR
89   Объявляет — FScopeLock CSVFilesToWatchLock(&CSVFilesToWatchCS);
90   Цикл — for (auto It = CSVFilesToWatch.CreateIterator(); It; ++It)
92     Если (It->Value == InTableId)
94       Вызывает It.RemoveCurrent()
100 Возвращает bDidUnregister
```

<a id="sym-1195735"></a>

## FStringTableRegistry::FindMutableStringTable

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 103 · function

```
FStringTablePtr FStringTableRegistry::FindMutableStringTable(const FName InTableId) const
```

AST · строки 103–107

```
105 Объявляет — UE::TScopeLock RegisteredStringTablesLock(RegisteredStringTablesCS);
106 Возвращает RegisteredStringTables.FindRef(InTableId)
```

<a id="sym-1195736"></a>

## FStringTableRegistry::FindStringTable

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 109 · function

```
FStringTableConstPtr FStringTableRegistry::FindStringTable(const FName InTableId) const
```

AST · строки 109–113

```
111 Объявляет — UE::TScopeLock RegisteredStringTablesLock(RegisteredStringTablesCS);
112 Возвращает RegisteredStringTables.FindRef(InTableId)
```

<a id="sym-1195737"></a>

## FStringTableRegistry::FindStringTableAsset

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 115 · function

```
UStringTable * FStringTableRegistry::FindStringTableAsset(const FName InTableId) const
```

AST · строки 115–126

```
117 Объявляет — UStringTable* StringTableAsset = nullptr;
119 Объявляет — FStringTableConstPtr StringTable = FindStringTable(InTableId);
120 Если (StringTable.IsValid())
122   Записывает в StringTableAsset значение StringTable->GetOwnerAsset()
125 Возвращает StringTableAsset
```

<a id="sym-1195738"></a>

## FStringTableRegistry::EnumerateStringTables

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 128 · function

```
void FStringTableRegistry::EnumerateStringTables(const TFunctionRef<bool (const FName &,const FStringTableConstRef &)> & InEnumerator) const
```

AST · строки 128–139

```
130 Объявляет — UE::TScopeLock RegisteredStringTablesLock(RegisteredStringTablesCS);
132 Перебор — for (const auto& RegisteredStringTablePair : RegisteredStringTables)
134   Если (!InEnumerator(RegisteredStringTablePair.Key, RegisteredStringTablePair.Value.ToSharedRef()))
136     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195739"></a>

## FStringTableRegistry::LogMissingStringTableEntry

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 141 · function

```
void FStringTableRegistry::LogMissingStringTableEntry(const FName InTableId,const FTextKey & InKey)
```

AST · строки 141–157

```
143 Объявляет — UE::TScopeLock LoggedMissingEntriesLock(LoggedMissingEntriesCS);
145 Если (const FLocKeySet* LoggedMissingKeys = LoggedMissingEntries.Find(InTableId))
147   Если (LoggedMissingKeys->Contains(InKey))
149     Завершает вызов без значения
153 Объявляет — FLocKeySet& LoggedMissingKeys = LoggedMissingEntries.FindOrAdd(InTableId);
154 Вызывает LoggedMissingKeys.Add(InKey)
156 Вызывает UE_LOGF(LogStringTable, Warning, "Failed to find string table entry for '%ls' '%ls'. Did you forget to add a string table redirector?", *InTableId.ToString(), *InKey.ToString())
```

<a id="sym-1195740"></a>

## FStringTableRegistry::OnDirectoryChanged

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 160 · function

```
void FStringTableRegistry::OnDirectoryChanged(const TArray<FFileChangeData> & InFileChanges)
```

AST · строки 160–182

```
162 Объявляет — FScopeLock CSVFilesToWatchLock(&CSVFilesToWatchCS);
164 Перебор — for (const FFileChangeData& FileChange : InFileChanges)
166   Если (FileChange.Action == FFileChangeData::FCA_Added || FileChange.Action == FFileChangeData::FCA_Modified)
168     Объявляет — const FName TableId = CSVFilesToWatch.FindRef(FPaths::ConvertRelativePathToFull(FileChange.Filename));
169     Если (!TableId.IsNone())
171       Объявляет — FStringTablePtr StringTable = FindMutableStringTable(TableId);
172       Если (StringTable.IsValid())
174         Если (!StringTable->ImportStringsFromCSVFile(FileChange.Filename))
176           Вызывает UE_LOGF(LogStringTable, Warning, "Failed to import strings from '%ls'", *FileChange.Filename)
```

<a id="sym-1195741"></a>

## FStringTableRegistry::Internal_NewLocTable

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 185 · function

```
void FStringTableRegistry::Internal_NewLocTable(const FName InTableId,const FTextKey & InNamespace)
```

AST · строки 185–191

```
187 Объявляет — FStringTableRef StringTable = FStringTable::NewStringTable();
188 Вызывает StringTable->SetNamespace(InNamespace)
190 Вызывает RegisterStringTable(InTableId, StringTable)
```

<a id="sym-1195742"></a>

## FStringTableRegistry::Internal_LocTableFromFile

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 193 · function

```
void FStringTableRegistry::Internal_LocTableFromFile(const FName InTableId,const FTextKey & InNamespace,const FString & InFilePath,const FString & InRootPath)
```

AST · строки 193–212

```
195 Объявляет — FStringTableRef StringTable = FStringTable::NewStringTable();
196 Вызывает StringTable->SetNamespace(InNamespace)
198 Объявляет — const FString FullPath = InRootPath / InFilePath;
199 Если (!StringTable->ImportStringsFromCSVFile(FullPath))
201   Вызывает UE_LOGF(LogStringTable, Warning, "Failed to import strings from '%ls'", *FullPath)
204 Вызывает RegisterStringTable(InTableId, StringTable)
206 Ветка препроцессора — #if WITH_EDITOR
208   Объявляет — FScopeLock CSVFilesToWatchLock(&CSVFilesToWatchCS);
209   Вызывает CSVFilesToWatch.Add(FPaths::ConvertRelativePathToFull(FullPath), InTableId)
```

<a id="sym-1195743"></a>

## FStringTableRegistry::Internal_SetLocTableEntry

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 215 · function

```
void FStringTableRegistry::Internal_SetLocTableEntry(const FName InTableId,const FTextKey & InKey,const FString & InSourceString,const FString & InDevNotes)
```

AST · строки 215–227

```
220 Объявляет — FStringTablePtr StringTable = FindMutableStringTable(InTableId);
221 Вызывает checkf(StringTable.IsValid(), TEXT("Attempting to add a string table entry to the unknown string table '%s'"), *InTableId.ToString())
222 Ветка препроцессора — #if WITH_EDITORONLY_DATA
223   Вызывает StringTable->SetSourceString(InKey, InSourceString, InDevNotes)
224   Ветка препроцессора — #else
225     Вызывает StringTable->SetSourceString(InKey, InSourceString)
```

<a id="sym-1195744"></a>

## FStringTableRegistry::Internal_SetLocTableEntryMetaData

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 229 · function

```
void FStringTableRegistry::Internal_SetLocTableEntryMetaData(const FName InTableId,const FTextKey & InKey,const FName InMetaDataId,const FString & InMetaData)
```

AST · строки 229–235

```
231 Объявляет — FStringTablePtr StringTable = FindMutableStringTable(InTableId);
232 Вызывает checkf(StringTable.IsValid(), TEXT("Attempting to add string table entry meta-data to the unknown string table '%s'"), *InTableId.ToString())
234 Вызывает StringTable->SetMetaData(InKey, InMetaDataId, InMetaData)
```

<a id="sym-1195745"></a>

## FStringTableRegistry::Internal_FindLocTableEntry

Source/Runtime/Core/Private/Internationalization/StringTableRegistry.cpp, строка 237 · function

```
FText FStringTableRegistry::Internal_FindLocTableEntry(const FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy) const
```

Возвращает результат FText с аргументами InTableId, InKey, InLoadingPolicy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает FText(InTableId, InKey, InLoadingPolicy)
```

<a id="sym-1195746"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 36 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogText,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1195747"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY(LogText)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1195748"></a>

## FTextInspector::ShouldGatherForLocalization

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 42 · function

```
bool FTextInspector::ShouldGatherForLocalization(const FText & Text)
```

Возвращает результат Text.ShouldGatherForLocalization без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Text.ShouldGatherForLocalization()
```

<a id="sym-1195749"></a>

## FTextInspector::GetNamespace

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 47 · function

```
TOptional<FString> FTextInspector::GetNamespace(const FText & Text)
```

AST · строки 47–55

```
49 Объявляет — const FTextId TextId = FTextInspector::GetTextId(Text);
50 Если (!TextId.IsEmpty())
52   Возвращает TextId.GetNamespace().ToString()
54 Возвращает TOptional<FString>()
```

<a id="sym-1195750"></a>

## FTextInspector::GetKey

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 57 · function

```
TOptional<FString> FTextInspector::GetKey(const FText & Text)
```

AST · строки 57–65

```
59 Объявляет — const FTextId TextId = FTextInspector::GetTextId(Text);
60 Если (!TextId.IsEmpty())
62   Возвращает TextId.GetKey().ToString()
64 Возвращает TOptional<FString>()
```

<a id="sym-1195751"></a>

## FTextInspector::GetTextId

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 67 · function

```
FTextId FTextInspector::GetTextId(const FText & Text)
```

AST · строки 67–70

```
69 Возвращает Text.GetTextData().GetTextHistory().GetTextId()
```

<a id="sym-1195752"></a>

## FTextInspector::GetSourceString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 72 · function

```
const FString * FTextInspector::GetSourceString(const FText & Text)
```

AST · строки 72–75

```
74 Возвращает &Text.GetTextData().GetSourceString()
```

<a id="sym-1195753"></a>

## FTextInspector::GetDisplayString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 77 · function

```
const FString & FTextInspector::GetDisplayString(const FText & Text)
```

Границы Ctags · строки 77–81

```
79 Вызывает Text.Rebuild()
80 Возвращает Text.GetTextData().GetDisplayString()
```

<a id="sym-1195754"></a>

## FTextInspector::GetTableIdAndKey

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 83 · function

```
bool FTextInspector::GetTableIdAndKey(const FText & Text,FName & OutTableId,FString & OutKey)
```

AST · строки 83–93

```
85 Объявляет — FTextKey TmpKey;
86 Если (GetTableIdAndKey(Text, OutTableId, TmpKey))
88   Вызывает TmpKey.ToString(OutKey)
89   Возвращает true
92 Возвращает false
```

<a id="sym-1195755"></a>

## FTextInspector::GetTableIdAndKey

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 95 · function

```
bool FTextInspector::GetTableIdAndKey(const FText & Text,FName & OutTableId,FTextKey & OutKey)
```

AST · строки 95–104

```
97 Если (Text.IsFromStringTable())
99   Вызывает static_cast<const FTextHistory_StringTableEntry&>(Text.TextData->GetTextHistory()).GetTableIdAndKey(OutTableId, OutKey)
100   Возвращает true
103 Возвращает false
```

<a id="sym-1195756"></a>

## FTextInspector::GetFlags

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 106 · function

```
uint32 FTextInspector::GetFlags(const FText & Text)
```

AST · строки 106–109

```
108 Возвращает Text.Flags
```

<a id="sym-1195757"></a>

## FTextInspector::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 111 · function

```
void FTextInspector::GetHistoricFormatData(const FText & Text,TArray<FHistoricTextFormatData> & OutHistoricFormatData)
```

Передаёт управление Text.GetHistoricFormatData с аргументами OutHistoricFormatData. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает Text.GetHistoricFormatData(OutHistoricFormatData)
```

<a id="sym-1195758"></a>

## FTextInspector::GetHistoricNumericData

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 116 · function

```
bool FTextInspector::GetHistoricNumericData(const FText & Text,FHistoricTextNumericData & OutHistoricNumericData)
```

Возвращает результат Text.GetHistoricNumericData с аргументами OutHistoricNumericData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает Text.GetHistoricNumericData(OutHistoricNumericData)
```

<a id="sym-1195759"></a>

## FTextInspector::GetSharedDataId

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 121 · function

```
const void * FTextInspector::GetSharedDataId(const FText & Text)
```

AST · строки 121–124

```
123 Возвращает &Text.GetTextData()
```

<a id="sym-1195760"></a>

## FNumberFormattingOptions::FNumberFormattingOptions

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 127 · function

```
FNumberFormattingOptions::FNumberFormattingOptions()
```

AST · строки 127–138

```
128 Инициализирует — : AlwaysSign(false) , UseGrouping(true) , IndicateNearlyInteger(false) , RoundingMode(ERoundingMode::HalfToEven) , MinimumIntegralDigits(1) , MaximumIntegralDigits(DBL_MAX_10_EXP + DBL_DIG + 1) , MinimumFractionalDigits(0) , MaximumFractionalDigits(3)
136 Пустое тело функции.
```

<a id="sym-1195761"></a>

## operator <<

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 140 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FNumberFormattingOptions & Value)
```

AST · строки 140–161

```
142 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
143 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
144 Вызывает UnderlyingArchive.UsingCustomVersion(FEditorObjectVersion::GUID)
146 Если (UnderlyingArchive.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::AddedAlwaysSignNumberFormattingOption)
148   Операция — Record << SA_VALUE(TEXT("AlwaysSign"), Value.AlwaysSign)
151 Операция — Record << SA_VALUE(TEXT("UseGrouping"), Value.UseGrouping)
153 Объявляет — int8 RoundingModeInt8 = (int8)Value.RoundingMode;
154 Операция — Record << SA_VALUE(TEXT("RoundingMode"), RoundingModeInt8)
155 Записывает в Value.RoundingMode значение (ERoundingMode)RoundingModeInt8
157 Операция — Record << SA_VALUE(TEXT("MinimumIntegralDigits"), Value.MinimumIntegralDigits)
158 Операция — Record << SA_VALUE(TEXT("MaximumIntegralDigits"), Value.MaximumIntegralDigits)
159 Операция — Record << SA_VALUE(TEXT("MinimumFractionalDigits"), Value.MinimumFractionalDigits)
160 Операция — Record << SA_VALUE(TEXT("MaximumFractionalDigits"), Value.MaximumFractionalDigits)
```

<a id="sym-1195762"></a>

## GetTypeHash

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 163 · function

```
uint32 GetTypeHash(const FNumberFormattingOptions & Key)
```

AST · строки 163–174

```
165 Объявляет — uint32 Hash = 0;
166 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.AlwaysSign))
167 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.UseGrouping))
168 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.RoundingMode))
169 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.MinimumIntegralDigits))
170 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.MaximumIntegralDigits))
171 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.MinimumFractionalDigits))
172 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.MaximumFractionalDigits))
173 Возвращает Hash
```

<a id="sym-1195763"></a>

## FNumberFormattingOptions::IsIdentical

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 176 · function

```
bool FNumberFormattingOptions::IsIdentical(const FNumberFormattingOptions & Other) const
```

AST · строки 176–185

```
178 Возвращает AlwaysSign == Other.AlwaysSign && UseGrouping == Other.UseGrouping && RoundingMode == Other.RoundingMode && MinimumIntegralDigits == Other.MinimumIntegralDigits && MaximumIntegralDigits == Other.MaximumIntegralDigits && MinimumFractionalDigits == Other.MinimumFractionalDigits && MaximumFractionalDigits == Other.MaximumFractionalDigits
```

<a id="sym-1195764"></a>

## FNumberFormattingOptions::DefaultWithGrouping

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 187 · function

```
const FNumberFormattingOptions & FNumberFormattingOptions::DefaultWithGrouping()
```

Границы Ctags · строки 187–191

```
189 Объявляет — static const FNumberFormattingOptions Options = FNumberFormattingOptions().SetUseGrouping(true);
190 Возвращает Options
```

<a id="sym-1195765"></a>

## FNumberFormattingOptions::DefaultNoGrouping

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 193 · function

```
const FNumberFormattingOptions & FNumberFormattingOptions::DefaultNoGrouping()
```

Границы Ctags · строки 193–197

```
195 Объявляет — static const FNumberFormattingOptions Options = FNumberFormattingOptions().SetUseGrouping(false);
196 Возвращает Options
```

<a id="sym-1195766"></a>

## FNumberParsingOptions::FNumberParsingOptions

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 200 · function

```
FNumberParsingOptions::FNumberParsingOptions()
```

AST · строки 200–206

```
201 Инициализирует — : UseGrouping(true) , InsideLimits(false) , UseClamping(false)
204 Пустое тело функции.
```

<a id="sym-1195767"></a>

## operator <<

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 208 · function

```
FArchive & operator <<(FArchive & Ar,FNumberParsingOptions & Value)
```

Границы Ctags · строки 208–219

```
210 Вызывает Ar.UsingCustomVersion(FEditorObjectVersion::GUID)
212 Операция — Ar << Value.UseGrouping
213 Если (Ar.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::NumberParsingOptionsNumberLimitsAndClamping)
215   Операция — Ar << Value.InsideLimits
216   Операция — Ar << Value.UseClamping
218 Возвращает Ar
```

<a id="sym-1195768"></a>

## GetTypeHash

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 221 · function

```
uint32 GetTypeHash(const FNumberParsingOptions & Key)
```

AST · строки 221–225

```
223 Объявляет — uint32 Hash = HashCombine(GetTypeHash(Key.UseGrouping), GetTypeHash(Key.InsideLimits));
224 Возвращает HashCombine(Hash, GetTypeHash(Key.UseClamping))
```

<a id="sym-1195769"></a>

## FNumberParsingOptions::IsIdentical

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 227 · function

```
bool FNumberParsingOptions::IsIdentical(const FNumberParsingOptions & Other) const
```

AST · строки 227–232

```
229 Возвращает UseGrouping == Other.UseGrouping && InsideLimits == Other.InsideLimits && UseClamping == Other.UseClamping
```

<a id="sym-1195770"></a>

## FNumberParsingOptions::DefaultWithGrouping

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 234 · function

```
const FNumberParsingOptions & FNumberParsingOptions::DefaultWithGrouping()
```

Границы Ctags · строки 234–238

```
236 Объявляет — static const FNumberParsingOptions Options = FNumberParsingOptions().SetUseGrouping(true);
237 Возвращает Options
```

<a id="sym-1195771"></a>

## FNumberParsingOptions::DefaultNoGrouping

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 240 · function

```
const FNumberParsingOptions & FNumberParsingOptions::DefaultNoGrouping()
```

Границы Ctags · строки 240–244

```
242 Объявляет — static const FNumberParsingOptions Options = FNumberParsingOptions().SetUseGrouping(false);
243 Возвращает Options
```

<a id="sym-1195772"></a>

## FText::FText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 246 · function

```
FText::FText()
```

AST · строки 246–250

```
247 Инициализирует — : TextData(FText::GetEmpty().TextData) , Flags(0)
249 Пустое тело функции.
```

<a id="sym-1195773"></a>

## FText::GetEmpty

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 252 · function

```
const FText & FText::GetEmpty()
```

Границы Ctags · строки 252–256

```
254 Объявляет — static const FText StaticEmptyText = FText(MakeRefCount<FTextHistory_Base>());
255 Возвращает StaticEmptyText
```

<a id="sym-1195774"></a>

## FText::FText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 258 · function

```
FText::FText(FString && InSourceString)
```

AST · строки 258–262

```
259 Инициализирует — : TextData(MakeRefCount<FTextHistory_Base>(FTextId(), MoveTemp(InSourceString))) , Flags(0)
261 Пустое тело функции.
```

<a id="sym-1195775"></a>

## FText::FText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 264 · function

```
FText::FText(FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy)
```

AST · строки 264–268

```
265 Инициализирует — : TextData(MakeRefCount<FTextHistory_StringTableEntry>(InTableId, InKey, InLoadingPolicy)) , Flags(0)
267 Пустое тело функции.
```

<a id="sym-1195776"></a>

## FText::FText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 270 · function

```
FText::FText(FString && InSourceString,const FTextKey & InNamespace,const FTextKey & InKey,uint32 InFlags)
```

AST · строки 270–274

```
271 Инициализирует — : TextData(MakeRefCount<FTextHistory_Base>(FTextId(InNamespace, InKey), MoveTemp(InSourceString))) , Flags(InFlags)
273 Пустое тело функции.
```

<a id="sym-1195777"></a>

## FText::FText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 277 · function

```
FText::FText(FString && InSourceString,const FTextKey & InNamespace,const FTextKey & InKey,FString InDevNotes,uint32 InFlags)
```

AST · строки 277–281

```
278 Инициализирует — : TextData(MakeRefCount<FTextHistory_Base>(FTextId(InNamespace, InKey), MoveTemp(InSourceString), MoveTemp(InDevNotes))) , Flags(InFlags)
280 Пустое тело функции.
```

<a id="sym-1195778"></a>

## FText::FText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 284 · function

```
FText::FText(FText && Other)
```

AST · строки 284–291

```
285 Инициализирует — : TextData(MoveTemp(Other.TextData)) , Flags(Other.Flags)
289 Записывает в Other.TextData значение FText::GetEmpty().TextData
290 Записывает в Other.Flags значение 0
```

<a id="sym-1195779"></a>

## FText::operator =

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 293 · function

```
FText & FText::operator =(FText && Other)
```

Границы Ctags · строки 293–305

```
295 Если (this != &Other)
297   Записывает в TextData значение MoveTemp(Other.TextData)
298   Записывает в Flags значение Other.Flags
301   Записывает в Other.TextData значение FText::GetEmpty().TextData
302   Записывает в Other.Flags значение 0
304 Возвращает *this
```

<a id="sym-1195780"></a>

## FText::GetTextData

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 307 · function

```
const ITextData & FText::GetTextData() const
```

Границы Ctags · строки 307–315

```
310 Ветка препроцессора — #if WITH_EDITOR && WITH_LIVE_CODING
311   Возвращает ensure(TextData) ? *TextData : *FText::GetEmpty().TextData
312   Ветка препроцессора — #else
313     Возвращает *TextData
```

<a id="sym-1195781"></a>

## FText::IsEmpty

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 317 · function

```
bool FText::IsEmpty() const
```

AST · строки 317–320

```
319 Возвращает ToString().IsEmpty()
```

<a id="sym-1195782"></a>

## FText::IsEmptyOrWhitespace

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 322 · function

```
bool FText::IsEmptyOrWhitespace() const
```

AST · строки 322–339

```
324 Объявляет — const FString& DisplayString = ToString();
325 Если (DisplayString.IsEmpty())
327   Возвращает true
330 Перебор — for( const TCHAR Character : DisplayString )
332   Если (!FTextChar::IsWhitespace(Character))
334     Возвращает false
338 Возвращает true
```

<a id="sym-1195783"></a>

## FText::ToLower

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 341 · function

```
FText FText::ToLower() const
```

AST · строки 341–351

```
343 Объявляет — FString ResultString = FTextTransformer::ToLower(ToString());
345 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_Transform>(MoveTemp(ResultString), *this, FTextHistory_Transform::ETransformType::ToLower));
346 Если (!GIsEditor)
348   Обновляет Result.Flags операцией |= с ETextFlag::Transient
350 Возвращает Result
```

<a id="sym-1195784"></a>

## FText::ToUpper

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 353 · function

```
FText FText::ToUpper() const
```

AST · строки 353–363

```
355 Объявляет — FString ResultString = FTextTransformer::ToUpper(ToString());
357 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_Transform>(MoveTemp(ResultString), *this, FTextHistory_Transform::ETransformType::ToUpper));
358 Если (!GIsEditor)
360   Обновляет Result.Flags операцией |= с ETextFlag::Transient
362 Возвращает Result
```

<a id="sym-1195785"></a>

## FText::TrimPreceding

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 365 · function

```
FText FText::TrimPreceding(const FText & InText)
```

AST · строки 365–389

```
367 Объявляет — const FString& CurrentString = InText.ToString();
369 Объявляет — int32 StartPos = 0;
370 Цикл с условием — while (StartPos < CurrentString.Len())
372   Если (!FTextChar::IsWhitespace(CurrentString[StartPos]))
374     Выходит из ближайшего цикла или switch — break;
377   Операция — ++StartPos
380 Если (StartPos == 0)
383   Возвращает InText
387 Объявляет — FString TrimmedString = CurrentString.Right(CurrentString.Len() - StartPos);
388 Возвращает InText.IsCultureInvariant() ? FText::AsCultureInvariant(MoveTemp(TrimmedString)) : FText::FromString(MoveTemp(TrimmedString))
```

<a id="sym-1195786"></a>

## FText::TrimTrailing

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 391 · function

```
FText FText::TrimTrailing(const FText & InText)
```

AST · строки 391–415

```
393 Объявляет — const FString& CurrentString = InText.ToString();
395 Объявляет — int32 EndPos = CurrentString.Len() - 1;
396 Цикл с условием — while (EndPos >= 0)
398   Если (!FTextChar::IsWhitespace(CurrentString[EndPos]))
400     Выходит из ближайшего цикла или switch — break;
403   Операция — --EndPos
406 Если (EndPos == CurrentString.Len() - 1)
409   Возвращает InText
413 Объявляет — FString TrimmedString = CurrentString.Left(EndPos + 1);
414 Возвращает InText.IsCultureInvariant() ? FText::AsCultureInvariant(MoveTemp(TrimmedString)) : FText::FromString(MoveTemp(TrimmedString))
```

<a id="sym-1195787"></a>

## FText::TrimPrecedingAndTrailing

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 417 · function

```
FText FText::TrimPrecedingAndTrailing(const FText & InText)
```

AST · строки 417–452

```
419 Объявляет — const FString& CurrentString = InText.ToString();
421 Объявляет — int32 StartPos = 0;
422 Цикл с условием — while (StartPos < CurrentString.Len())
424   Если (!FTextChar::IsWhitespace(CurrentString[StartPos]))
426     Выходит из ближайшего цикла или switch — break;
429   Операция — ++StartPos
432 Объявляет — int32 EndPos = CurrentString.Len() - 1;
433 Цикл с условием — while (EndPos > StartPos)
435   Если (!FTextChar::IsWhitespace(CurrentString[EndPos]))
437     Выходит из ближайшего цикла или switch — break;
440   Операция — --EndPos
443 Если (StartPos == 0 && EndPos == CurrentString.Len() - 1)
446   Возвращает InText
450 Объявляет — FString TrimmedString = CurrentString.Mid(StartPos, EndPos - StartPos + 1);
451 Возвращает InText.IsCultureInvariant() ? FText::AsCultureInvariant(MoveTemp(TrimmedString)) : FText::FromString(MoveTemp(TrimmedString))
```

<a id="sym-1195788"></a>

## FText::IsWhitespace

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 454 · function

```
bool FText::IsWhitespace(const TCHAR Char)
```

AST · строки 454–459

```
458 Возвращает FTextChar::IsWhitespace(static_cast<UTF32CHAR>(Char))
```

<a id="sym-1195789"></a>

## FText::GetFormatPatternParameters

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 461 · function

```
void FText::GetFormatPatternParameters(const FTextFormat & Fmt,TArray<FString> & ParameterNames)
```

Возвращает результат Fmt.GetFormatArgumentNames с аргументами ParameterNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает Fmt.GetFormatArgumentNames(ParameterNames)
```

<a id="sym-1195790"></a>

## FText::Format

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 466 · function

```
FText FText::Format(FTextFormat Fmt,const FFormatNamedArguments & InArguments)
```

AST · строки 466–469

```
468 Возвращает FTextFormatter::Format(MoveTemp(Fmt), CopyTemp(InArguments), false, false)
```

<a id="sym-1195791"></a>

## FText::Format

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 471 · function

```
FText FText::Format(FTextFormat Fmt,FFormatNamedArguments && InArguments)
```

AST · строки 471–474

```
473 Возвращает FTextFormatter::Format(MoveTemp(Fmt), MoveTemp(InArguments), false, false)
```

<a id="sym-1195792"></a>

## FText::Format

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 476 · function

```
FText FText::Format(FTextFormat Fmt,const FFormatOrderedArguments & InArguments)
```

AST · строки 476–479

```
478 Возвращает FTextFormatter::Format(MoveTemp(Fmt), CopyTemp(InArguments), false, false)
```

<a id="sym-1195793"></a>

## FText::Format

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 481 · function

```
FText FText::Format(FTextFormat Fmt,FFormatOrderedArguments && InArguments)
```

AST · строки 481–484

```
483 Возвращает FTextFormatter::Format(MoveTemp(Fmt), MoveTemp(InArguments), false, false)
```

<a id="sym-1195794"></a>

## FText::FormatNamedImpl

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 486 · function

```
FText FText::FormatNamedImpl(FTextFormat && Fmt,FFormatNamedArguments && InArguments)
```

AST · строки 486–489

```
488 Возвращает FTextFormatter::Format(MoveTemp(Fmt), MoveTemp(InArguments), false, false)
```

<a id="sym-1195795"></a>

## FText::FormatOrderedImpl

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 491 · function

```
FText FText::FormatOrderedImpl(FTextFormat && Fmt,FFormatOrderedArguments && InArguments)
```

AST · строки 491–494

```
493 Возвращает FTextFormatter::Format(MoveTemp(Fmt), MoveTemp(InArguments), false, false)
```

<a id="sym-1195796"></a>

## TextJoinImpl

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 497 · function

```
FText TextJoinImpl(const FText & Delimiter,const TArray<T> & Args)
```

AST · строки 497–532

```
499 Если (Args.Num() > 0)
501   Объявляет — FText NamedFmtPattern;
502   Объявляет — FFormatNamedArguments NamedArgs;
504   Объявляет — FString FmtPattern;
506   Объявляет — const int32 ArgsCount = Args.Num();
507   Вызывает NamedArgs.Reserve(ArgsCount + 1)
508   Вызывает NamedArgs.Add(TEXT("Delimiter"), Delimiter)
510   Цикл — for (int32 ArgIndex = 0; ArgIndex < ArgsCount; ++ArgIndex)
512     Объявляет — const T& Arg = Args[ArgIndex];
513     Вызывает NamedArgs.Add(FString::Printf(TEXT("%d"), ArgIndex), Arg)
515     Обновляет FmtPattern операцией += с TEXT('{')
516     Вызывает FmtPattern.AppendInt(ArgIndex)
517     Обновляет FmtPattern операцией += с TEXT('}')
519     Если (ArgIndex + 1 < ArgsCount)
521       Обновляет FmtPattern операцией += с TEXT("{Delimiter}")
525   Записывает в NamedFmtPattern значение FText::AsCultureInvariant(MoveTemp(FmtPattern))
528   Возвращает FTextFormatter::Format(MoveTemp(NamedFmtPattern), MoveTemp(NamedArgs), false, false)
531 Возвращает FText::GetEmpty()
```

<a id="sym-1195797"></a>

## FText::Join

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 534 · function

```
FText FText::Join(const FText & Delimiter,const FFormatOrderedArguments & Args)
```

Возвращает результат TextJoinImpl с аргументами Delimiter, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает TextJoinImpl(Delimiter, Args)
```

<a id="sym-1195798"></a>

## FText::Join

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 539 · function

```
FText FText::Join(const FText & Delimiter,const TArray<FText> & Args)
```

AST · строки 539–546

```
541 Если (Args.Num() == 1)
543   Возвращает Args[0]
545 Возвращает TextJoinImpl(Delimiter, Args)
```

<a id="sym-1195799"></a>

## FText::FromTextGenerator

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 548 · function

```
FText FText::FromTextGenerator(const TSharedRef<ITextGenerator> & TextGenerator)
```

AST · строки 548–558

```
550 Объявляет — FString ResultString = TextGenerator->BuildLocalizedDisplayString();
552 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_TextGenerator>(MoveTemp(ResultString), TextGenerator));
553 Если (!GIsEditor)
555   Обновляет Result.Flags операцией |= с ETextFlag::Transient
557 Возвращает Result
```

<a id="sym-1195800"></a>

## FText::FindRegisteredTextGenerator

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 560 · function

```
FText::FCreateTextGeneratorDelegate FText::FindRegisteredTextGenerator(FName TypeID)
```

AST · строки 560–563

```
562 Возвращает FTextGeneratorRegistry::Get().FindRegisteredTextGenerator(TypeID)
```

<a id="sym-1195801"></a>

## FText::RegisterTextGenerator

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 565 · function

```
void FText::RegisterTextGenerator(FName TypeID,FCreateTextGeneratorDelegate FactoryFunction)
```

AST · строки 565–568

```
567 Вызывает FTextGeneratorRegistry::Get().RegisterTextGenerator(TypeID, MoveTemp(FactoryFunction))
```

<a id="sym-1195802"></a>

## FText::UnregisterTextGenerator

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 570 · function

```
void FText::UnregisterTextGenerator(FName TypeID)
```

AST · строки 570–573

```
572 Вызывает FTextGeneratorRegistry::Get().UnregisterTextGenerator(TypeID)
```

<a id="sym-1195803"></a>

## DEF_ASNUMBER

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 585 · function

```
float DEF_ASNUMBER(double)
```

Границы Ctags · строки 585–614

```
600 Объявляет — FInternationalization& I18N = FInternationalization::Get();
601 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
602 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
604 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetDecimalNumberFormattingRules();
605 Объявляет — const FNumberFormattingOptions& FormattingOptions = (Options) ? *Options : FormattingRules.CultureDefaultFormattingOptions;
606 Объявляет — FString NativeString = FastDecimalFormat::NumberToString(Val, FormattingRules, FormattingOptions);
608 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_AsNumber>(MoveTemp(NativeString), Val, Options, TargetCulture));
609 Если (!GIsEditor)
611   Обновляет Result.Flags операцией |= с ETextFlag::Transient
613 Возвращает Result
```

<a id="sym-1195804"></a>

## DEF_ASCURRENCY

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 622 · function

```
float DEF_ASCURRENCY(double)
```

Границы Ctags · строки 622–651

```
637 Объявляет — FInternationalization& I18N = FInternationalization::Get();
638 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
639 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
641 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(CurrencyCode);
642 Объявляет — const FNumberFormattingOptions& FormattingOptions = (Options) ? *Options : FormattingRules.CultureDefaultFormattingOptions;
643 Объявляет — FString NativeString = FastDecimalFormat::NumberToString(Val, FormattingRules, FormattingOptions);
645 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_AsCurrency>(MoveTemp(NativeString), Val, CurrencyCode, Options, TargetCulture));
646 Если (!GIsEditor)
648   Обновляет Result.Flags операцией |= с ETextFlag::Transient
650 Возвращает Result
```

<a id="sym-1195805"></a>

## FText::AsCurrencyBase

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 653 · function

```
FText FText::AsCurrencyBase(int64 BaseVal,const FString & CurrencyCode,const FCulturePtr & TargetCulture,int32 ForceDecimalPlaces)
```

AST · строки 653–671

```
655 Объявляет — FInternationalization& I18N = FInternationalization::Get();
656 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
657 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
659 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(CurrencyCode);
660 Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
661 Объявляет — int32 DecimalPlaces = ForceDecimalPlaces >= 0 ? ForceDecimalPlaces : FormattingOptions.MaximumFractionalDigits;
662 Объявляет — double Val = static_cast<double>(BaseVal) / static_cast<double>(FastDecimalFormat::Pow10(DecimalPlaces));
663 Объявляет — FString NativeString = FastDecimalFormat::NumberToString(Val, FormattingRules, FormattingOptions);
665 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_AsCurrency>(MoveTemp(NativeString), Val, CurrencyCode, nullptr, TargetCulture));
666 Если (!GIsEditor)
668   Обновляет Result.Flags операцией |= с ETextFlag::Transient
670 Возвращает Result
```

<a id="sym-1195806"></a>

## DEF_ASPERCENT

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 680 · function

```
double DEF_ASPERCENT(float)
```

Границы Ctags · строки 680–701

```
687 Объявляет — FInternationalization& I18N = FInternationalization::Get();
688 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
689 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
691 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetPercentFormattingRules();
692 Объявляет — const FNumberFormattingOptions& FormattingOptions = (Options) ? *Options : FormattingRules.CultureDefaultFormattingOptions;
693 Объявляет — FString NativeString = FastDecimalFormat::NumberToString(Val * static_cast<T1>(100), FormattingRules, FormattingOptions);
695 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_AsPercent>(MoveTemp(NativeString), Val, Options, TargetCulture));
696 Если (!GIsEditor)
698   Обновляет Result.Flags операцией |= с ETextFlag::Transient
700 Возвращает Result
```

<a id="sym-1195807"></a>

## FText::AsDate

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 703 · function

```
FText FText::AsDate(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle,const FString & TimeZone,const FCulturePtr & TargetCulture)
```

AST · строки 703–716

```
705 Объявляет — FInternationalization& I18N = FInternationalization::Get();
706 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
707 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
709 Объявляет — FString ChronoSting = FTextChronoFormatter::AsDate(DateTime, DateStyle, TimeZone, Culture);
710 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_AsDate>(MoveTemp(ChronoSting), DateTime, DateStyle, TimeZone, TargetCulture));
711 Если (!GIsEditor)
713   Обновляет Result.Flags операцией |= с ETextFlag::Transient
715 Возвращает Result
```

<a id="sym-1195808"></a>

## FText::AsDateTime

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 718 · function

```
FText FText::AsDateTime(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone,const FCulturePtr & TargetCulture)
```

AST · строки 718–731

```
720 Объявляет — FInternationalization& I18N = FInternationalization::Get();
721 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
722 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
724 Объявляет — FString ChronoString = FTextChronoFormatter::AsDateTime(DateTime, DateStyle, TimeStyle, TimeZone, Culture);
725 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_AsDateTime>(MoveTemp(ChronoString), DateTime, DateStyle, TimeStyle, TimeZone, TargetCulture));
726 Если (!GIsEditor)
728   Обновляет Result.Flags операцией |= с ETextFlag::Transient
730 Возвращает Result
```

<a id="sym-1195809"></a>

## FText::AsDateTime

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 733 · function

```
FText FText::AsDateTime(const FDateTime & DateTime,const FString & CustomPattern,const FString & TimeZone,const FCulturePtr & TargetCulture)
```

AST · строки 733–746

```
735 Объявляет — FInternationalization& I18N = FInternationalization::Get();
736 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
737 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
739 Объявляет — FString ChronoString = FTextChronoFormatter::AsDateTime(DateTime, CustomPattern, TimeZone, Culture);
740 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_AsDateTime>(MoveTemp(ChronoString), DateTime, CustomPattern, TimeZone, TargetCulture));
741 Если (!GIsEditor)
743   Обновляет Result.Flags операцией |= с ETextFlag::Transient
745 Возвращает Result
```

<a id="sym-1195810"></a>

## FText::AsTime

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 748 · function

```
FText FText::AsTime(const FDateTime & DateTime,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone,const FCulturePtr & TargetCulture)
```

AST · строки 748–761

```
750 Объявляет — FInternationalization& I18N = FInternationalization::Get();
751 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
752 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
754 Объявляет — FString ChronoString = FTextChronoFormatter::AsTime(DateTime, TimeStyle, TimeZone, Culture);
755 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_AsTime>(MoveTemp(ChronoString), DateTime, TimeStyle, TimeZone, TargetCulture));
756 Если (!GIsEditor)
758   Обновляет Result.Flags операцией |= с ETextFlag::Transient
760 Возвращает Result
```

<a id="sym-1195811"></a>

## FText::AsTimespan

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 763 · function

```
FText FText::AsTimespan(const FTimespan & Timespan,const FCulturePtr & TargetCulture)
```

AST · строки 763–795

```
765 Объявляет — FInternationalization& I18N = FInternationalization::Get();
766 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
767 Объявляет — FCultureRef Culture = TargetCulture.IsValid() ? TargetCulture.ToSharedRef() : I18N.GetCurrentLocale();
769 Объявляет — double TotalHours = Timespan.GetTotalHours();
770 Объявляет — int32 Hours = static_cast<int32>(TotalHours);
771 Объявляет — int32 Minutes = Timespan.GetMinutes();
772 Объявляет — int32 Seconds = Timespan.GetSeconds();
774 Объявляет — FNumberFormattingOptions NumberFormattingOptions;
775 Записывает в NumberFormattingOptions.MinimumIntegralDigits значение 2
776 Записывает в NumberFormattingOptions.MaximumIntegralDigits значение 2
778 Если (Hours > 0)
780   Объявляет — FText TimespanFormatPattern = NSLOCTEXT("Timespan", "Format_HoursMinutesSeconds", "{Hours}:{Minutes}:{Seconds}");
781   Объявляет — FFormatNamedArguments TimeArguments;
782   Вызывает TimeArguments.Add(TEXT("Hours"), Hours)
783   Вызывает TimeArguments.Add(TEXT("Minutes"), FText::AsNumber(Minutes, &NumberFormattingOptions, Culture))
784   Вызывает TimeArguments.Add(TEXT("Seconds"), FText::AsNumber(Seconds, &NumberFormattingOptions, Culture))
785   Возвращает FText::Format(TimespanFormatPattern, TimeArguments)
787 Иначе
789   Объявляет — FText TimespanFormatPattern = NSLOCTEXT("Timespan", "Format_MinutesSeconds", "{Minutes}:{Seconds}");
790   Объявляет — FFormatNamedArguments TimeArguments;
791   Вызывает TimeArguments.Add(TEXT("Minutes"), Minutes)
792   Вызывает TimeArguments.Add(TEXT("Seconds"), FText::AsNumber(Seconds, &NumberFormattingOptions, Culture))
793   Возвращает FText::Format(TimespanFormatPattern, TimeArguments)
```

<a id="sym-1195812"></a>

## FText::AsMemory

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 797 · function

```
FText FText::AsMemory(uint64 NumBytes,const FNumberFormattingOptions * const Options,const FCulturePtr & TargetCulture,EMemoryUnitStandard UnitStandard)
```

AST · строки 797–830

```
799 Вызывает checkf(FInternationalization::Get().IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
800 Объявляет — FFormatNamedArguments Args;
802 Объявляет — static const TCHAR* Prefixes = TEXT("KMGTPEZYkMGTPEZY");
803 Объявляет — int32 Prefix = 0;
804 Объявляет — FString Suffix = "iB";
805 Объявляет — uint64 Unit = 1024;
806 Если (UnitStandard == EMemoryUnitStandard::SI)
808   Записывает в Prefix значение 8
809   Записывает в Suffix значение TEXT("B")
810   Записывает в Unit значение 1000
814 Если (NumBytes < 1000)
816   Вызывает Args.Add( TEXT("Number"), FText::AsNumber( NumBytes, Options, TargetCulture) )
817   Вызывает Args.Add( TEXT("Unit"), FText::FromString( FString( "B" ) ) )
818   Возвращает FText::Format( NSLOCTEXT("Internationalization", "ComputerMemoryFormatting", "{Number} {Unit}"), Args )
820 Цикл с условием — while (NumBytes >= (1000000))
822   Обновляет NumBytes операцией /= с Unit
823   Операция — ++Prefix
826 Объявляет — const double MemorySizeAsDouble = (double)NumBytes / (double)Unit;
827 Вызывает Args.Add( TEXT("Number"), FText::AsNumber( MemorySizeAsDouble, Options, TargetCulture) )
828 Вызывает Args.Add( TEXT("Unit"), FText::FromString( FString::ConstructFromPtrSize( &Prefixes[Prefix], 1 ) + Suffix) )
829 Возвращает FText::Format( NSLOCTEXT("Internationalization", "ComputerMemoryFormatting", "{Number} {Unit}"), Args)
```

<a id="sym-1195813"></a>

## FText::AsMemory

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 832 · function

```
FText FText::AsMemory(uint64 NumBytes,EMemoryUnitStandard UnitStandard)
```

Возвращает результат FText::AsMemory с аргументами NumBytes, nullptr, nullptr, UnitStandard. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает FText::AsMemory(NumBytes, nullptr, nullptr, UnitStandard)
```

<a id="sym-1195814"></a>

## FText::AsMemory

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 837 · function

```
FText FText::AsMemory(uint64 NumBytes,EMemoryUnit Unit,const FNumberFormattingOptions * const Options,const FCulturePtr & TargetCulture)
```

AST · строки 837–881

```
839 Если (Unit == EMemoryUnit::Auto_IEC || Unit == EMemoryUnit::Auto_SI)
841   Возвращает FText::AsMemory(NumBytes, Options, TargetCulture, Unit == EMemoryUnit::Auto_IEC ? EMemoryUnitStandard::IEC : EMemoryUnitStandard::SI)
844 Вызывает checkf(FInternationalization::Get().IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
846 Если (Unit == EMemoryUnit::Unit_Bytes)
848   Объявляет — FFormatNamedArguments Args;
849   Вызывает Args.Add(TEXT("Number"), FText::AsNumber(NumBytes, Options, TargetCulture))
850   Вызывает Args.Add(TEXT("Unit"), FText::FromString(TEXT("B")))
851   Возвращает FText::Format(NSLOCTEXT("Internationalization", "ComputerMemoryFormatting", "{Number} {Unit}"), Args)
854 Операция — static_assert((int32)EMemoryUnit::Unit_EiB - (int32)EMemoryUnit::Unit_KiB == 5, "IEC units must be contiguous in ascending order from Unit_KiB to Unit_EiB");
855 Операция — static_assert((int32)EMemoryUnit::Unit_EB - (int32)EMemoryUnit::Unit_KB == 5, "SI units must be contiguous in ascending order from Unit_KB to Unit_EB");
856 Операция — static_assert((int32)EMemoryUnit::Auto_SI > (int32)EMemoryUnit::Unit_EiB, "Auto_SI must be ordered after all IEC units for the bIEC range check to be correct");
857 Операция — static_assert((int32)EMemoryUnit::Unit_KB > (int32)EMemoryUnit::Auto_SI, "SI units must be ordered after Auto_SI for the offset calculation to be correct");
859 Объявляет — static const TCHAR* IECPrefixes = TEXT("KMGTPE");
860 Объявляет — static const TCHAR* SIPrefixes = TEXT("kMGTPE");
862 Объявляет — const bool bIEC = (Unit >= EMemoryUnit::Unit_KiB && Unit <= EMemoryUnit::Unit_EiB);
863 Объявляет — const int32 PrefixIndex = bIEC ? (int32)Unit - (int32)EMemoryUnit::Unit_KiB : (int32)Unit - (int32)EMemoryUnit::Unit_KB;
866 Объявляет — const uint64 UnitDivisor = bIEC ? 1024ull : 1000ull;
867 Объявляет — const TCHAR* Prefixes = bIEC ? IECPrefixes : SIPrefixes;
868 Объявляет — const TCHAR* Suffix = bIEC ? TEXT("iB") : TEXT("B");
870 Объявляет — uint64 Divisor = 1;
871 Цикл — for (int32 i = 0; i <= PrefixIndex; ++i)
873   Обновляет Divisor операцией *= с UnitDivisor
876 Объявляет — const double Value = (double)NumBytes / (double)Divisor;
877 Объявляет — FFormatNamedArguments Args;
878 Вызывает Args.Add(TEXT("Number"), FText::AsNumber(Value, Options, TargetCulture))
879 Вызывает Args.Add(TEXT("Unit"), FText::FromString(FString::ConstructFromPtrSize(&Prefixes[PrefixIndex], 1) + Suffix))
880 Возвращает FText::Format(NSLOCTEXT("Internationalization", "ComputerMemoryFormatting", "{Number} {Unit}"), Args)
```

<a id="sym-1195815"></a>

## FText::GetInvariantTimeZone

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 883 · function

```
FString FText::GetInvariantTimeZone()
```

Возвращает результат TEXT с аргументами "Etc/Unknown". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–886

```
885 Возвращает TEXT("Etc/Unknown")
```

<a id="sym-1195816"></a>

## FText::SerializeText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 888 · function

```
void FText::SerializeText(FArchive & Ar,FText & Value)
```

AST · строки 888–891

```
890 Вызывает SerializeText(FStructuredArchiveFromArchive(Ar).GetSlot(), Value)
```

<a id="sym-1195817"></a>

## FText::SerializeText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 893 · function

```
void FText::SerializeText(FStructuredArchive::FSlot Slot,FText & Value)
```

AST с фрагментами · строки 893–1105

```
895 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
896 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
898 Вызывает UnderlyingArchive.UsingCustomVersion(FEditorObjectVersion::GUID)
905 Если (UnderlyingArchive.IsLoading() && UnderlyingArchive.UEVer() < VER_UE4_FTEXT_HISTORY)
907   Объявляет — FString SourceStringToImplantIntoHistory;
908   Операция — Record << SA_VALUE(TEXT("SourceStringToImplantIntoHistory"), SourceStringToImplantIntoHistory)
911   Объявляет — FTextId TextId;
912   Если (UnderlyingArchive.UEVer() >= VER_UE4_ADDED_NAMESPACE_AND_KEY_DATA_TO_FTEXT)
914     Объявляет — FTextKey Namespace;
915     Вызывает Namespace.SerializeAsString(Record.EnterField(TEXT("Namespace")))
917     Объявляет — FTextKey Key;
918     Вызывает Key.SerializeAsString(Record.EnterField(TEXT("Key")))
921     Записывает в TextId значение FTextId(Namespace, Key)
924   Записывает в Value.TextData значение MakeRefCount<FTextHistory_Base>(TextId, MoveTemp(SourceStringToImplantIntoHistory))
927 Ветка препроцессора — #if WITH_EDITOR
928   Если (UnderlyingArchive.IsCooking() && UnderlyingArchive.IsSaving() && UnderlyingArchive.IsPersistent() && (UnderlyingArchive.GetDebugSerializationFlags() & DSF_EnableCookerWarnings))
930     Если (!!(Value.Flags & ETextFlag::ConvertedProperty))
932       Вызывает UE_LOGF(LogText, Warning, "Saving FText \"%ls\" which has been converted at load time please resave source package %ls to avoid determinisitic cook and localization issues.", *Value.ToString(), *UnderlyingArchive.GetArchiveName())
934     Иначе
934       Если (!!(Value.Flags & ETextFlag::InitializedFromString))
936         Вызывает UE_LOGF(LogText, Warning, "Saving FText \"%ls\" which has been initialized from FString at cook time resave of source package %ls may fix issue.", *Value.ToString(), *UnderlyingArchive.GetArchiveName())
941 Объявляет — const int32 OriginalFlags = Value.Flags;
943 Если (UnderlyingArchive.IsSaving())
945   Если (UnderlyingArchive.IsPersistent())
947     Обновляет Value.Flags операцией &= с ~(ETextFlag::ConvertedProperty | ETextFlag::InitializedFromString)
950 Операция — Record << SA_VALUE(TEXT("Flags"), Value.Flags)
952 Если (UnderlyingArchive.IsLoading() && UnderlyingArchive.IsPersistent())
954   Обновляет Value.Flags операцией &= с ~(ETextFlag::ConvertedProperty | ETextFlag::InitializedFromString)
957 Если (UnderlyingArchive.IsSaving())
959   Записывает в Value.Flags значение OriginalFlags
962 Если (UnderlyingArchive.UEVer() >= VER_UE4_FTEXT_HISTORY)
964   Объявляет — bool bSerializeHistory = true;
966   Если (UnderlyingArchive.IsSaving())
969     Записывает в bSerializeHistory значение !Value.IsEmpty() && !Value.IsCultureInvariant()
971     Если (bSerializeHistory)
973       Объявляет — int8 HistoryType = (int8)Value.GetTextData().GetTextHistory().GetType();
974       Операция — Record << SA_VALUE(TEXT("HistoryType"), HistoryType)
976     Иначе
978       Объявляет — int8 HistoryType = (int8)ETextHistoryType::None;
979       Операция — Record << SA_VALUE(TEXT("HistoryType"), HistoryType)
981       Объявляет — bool bHasCultureInvariantString = !Value.IsEmpty() && Value.IsCultureInvariant();
982       Операция — Record << SA_VALUE(TEXT("bHasCultureInvariantString"), bHasCultureInvariantString)
983       Если (bHasCultureInvariantString)
985         Объявляет — FString CultureInvariantString = Value.GetTextData().GetSourceString();
986         Операция — Record << SA_VALUE(TEXT("CultureInvariantString"), CultureInvariantString)
990   Иначе
990     Если (UnderlyingArchive.IsLoading())
992       Объявляет — int8 HistoryType = (int8)ETextHistoryType::None;
993       Операция — Record << SA_VALUE(TEXT("HistoryType"), HistoryType)
996       Выбор ветви — switch((ETextHistoryType)HistoryType)
998         Ветка ETextHistoryType::Base
1000           Записывает в Value.TextData значение MakeRefCount<FTextHistory_Base>()
1001           Выходит из ближайшего цикла или switch — break;
1003         Ветка ETextHistoryType::NamedFormat
1005           Записывает в Value.TextData значение MakeRefCount<FTextHistory_NamedFormat>()
1006           Выходит из ближайшего цикла или switch — break;
1008         Ветка ETextHistoryType::OrderedFormat
1010           Записывает в Value.TextData значение MakeRefCount<FTextHistory_OrderedFormat>()
1011           Выходит из ближайшего цикла или switch — break;
1013         Ветка ETextHistoryType::ArgumentFormat
1015           Записывает в Value.TextData значение MakeRefCount<FTextHistory_ArgumentDataFormat>()
1016           Выходит из ближайшего цикла или switch — break;
1018         Ветка ETextHistoryType::AsNumber
1020           Записывает в Value.TextData значение MakeRefCount<FTextHistory_AsNumber>()
1021           Выходит из ближайшего цикла или switch — break;
1023         Ветка ETextHistoryType::AsPercent
1025           Записывает в Value.TextData значение MakeRefCount<FTextHistory_AsPercent>()
1026           Выходит из ближайшего цикла или switch — break;
1028         Ветка ETextHistoryType::AsCurrency
1030           Записывает в Value.TextData значение MakeRefCount<FTextHistory_AsCurrency>()
1031           Выходит из ближайшего цикла или switch — break;
1033         Ветка ETextHistoryType::AsDate
1035           Записывает в Value.TextData значение MakeRefCount<FTextHistory_AsDate>()
1036           Выходит из ближайшего цикла или switch — break;
1038         Ветка ETextHistoryType::AsTime
1040           Записывает в Value.TextData значение MakeRefCount<FTextHistory_AsTime>()
1041           Выходит из ближайшего цикла или switch — break;
1043         Ветка ETextHistoryType::AsDateTime
1045           Записывает в Value.TextData значение MakeRefCount<FTextHistory_AsDateTime>()
1046           Выходит из ближайшего цикла или switch — break;
1048         Ветка ETextHistoryType::Transform
1050           Записывает в Value.TextData значение MakeRefCount<FTextHistory_Transform>()
1051           Выходит из ближайшего цикла или switch — break;
1053         Ветка ETextHistoryType::StringTableEntry
1055           Записывает в Value.TextData значение MakeRefCount<FTextHistory_StringTableEntry>()
1056           Выходит из ближайшего цикла или switch — break;
1058         Ветка ETextHistoryType::TextGenerator
1060           Записывает в Value.TextData значение MakeRefCount<FTextHistory_TextGenerator>()
1061           Выходит из ближайшего цикла или switch — break;
1063         Ветка default
1065           Записывает в bSerializeHistory значение false
1066           Записывает в Value.TextData значение FText::GetEmpty().TextData
1068           Если (UnderlyingArchive.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::CultureInvariantTextSerializationKeyStability)
1070             Объявляет — bool bHasCultureInvariantString = false;
1071             Операция — Record << SA_VALUE(TEXT("bHasCultureInvariantString"), bHasCultureInvariantString)
1072             Если (bHasCultureInvariantString)
1074               Объявляет — FString CultureInvariantString;
1075               Операция — Record << SA_VALUE(TEXT("CultureInvariantString"), CultureInvariantString)
1076               Записывает в Value.TextData значение FText(MoveTemp(CultureInvariantString)).TextData
1083   Если (bSerializeHistory)
1085     Вызывает check(Value.TextData)
1086     Вызывает Value.TextData->GetMutableTextHistory().Serialize(Record)
1090 Если (UnderlyingArchive.IsLoading())
1092   Вызывает Value.Rebuild()
1101 Если ( Value.ShouldGatherForLocalization() )
1103   Вызывает UnderlyingArchive.ThisRequiresLocalizationGather()
```

<a id="sym-1195818"></a>

## FText::ChangeKey

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1108 · function

```
FText FText::ChangeKey(const FTextKey & Namespace,const FTextKey & Key,const FText & Text)
```

AST · строки 1108–1111

```
1110 Возвращает FText(FString(*Text.GetTextData().GetSourceString()), Namespace, Key, 0)
```

<a id="sym-1195819"></a>

## FText::ChangeKey

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1113 · function

```
FText FText::ChangeKey(const FTextKey & Namespace,const FTextKey & Key,const FText & Text,const FString & Notes)
```

AST · строки 1113–1116

```
1115 Возвращает FText(FString(*Text.GetTextData().GetSourceString()), Namespace, Key, Notes, 0)
```

<a id="sym-1195820"></a>

## FText::GetDevNotes

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1118 · function

```
const FString & FText::GetDevNotes() const
```

Границы Ctags · строки 1118–1121

```
1120 Возвращает GetTextData().GetTextHistory().GetDevNotes()
```

<a id="sym-1195821"></a>

## FText::FromStringTable

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1124 · function

```
FText FText::FromStringTable(const FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy)
```

AST · строки 1124–1127

```
1126 Возвращает FStringTableRegistry::Get().Internal_FindLocTableEntry(InTableId, InKey, InLoadingPolicy)
```

<a id="sym-1195822"></a>

## FText::FromName

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1129 · function

```
FText FText::FromName(const FName & Val)
```

AST · строки 1129–1132

```
1131 Возвращает FText::FromString(Val.ToString())
```

<a id="sym-1195823"></a>

## FText::FromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1134 · function

```
FText FText::FromString(const ANSICHAR * String)
```

AST · строки 1134–1137

```
1136 Возвращает FText::FromString(FString(String))
```

<a id="sym-1195824"></a>

## FText::FromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1139 · function

```
FText FText::FromString(const UTF8CHAR * String)
```

AST · строки 1139–1142

```
1141 Возвращает FText::FromString(FString(String))
```

<a id="sym-1195825"></a>

## FText::FromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1144 · function

```
FText FText::FromString(const WIDECHAR * String)
```

AST · строки 1144–1147

```
1146 Возвращает FText::FromString(FString(String))
```

<a id="sym-1195826"></a>

## FText::FromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1149 · function

```
FText FText::FromString(const FAnsiString & String)
```

AST · строки 1149–1152

```
1151 Возвращает FText::FromString(FString::ConstructFromPtrSize(*String, String.Len()))
```

<a id="sym-1195827"></a>

## FText::FromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1154 · function

```
FText FText::FromString(const FString & String)
```

AST · строки 1154–1165

```
1156 Объявляет — FText NewText = String.IsEmpty() ? FText::GetEmpty() : FText(CopyTemp(String));
1158 Если (!GIsEditor)
1160   Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1162 Обновляет NewText.Flags операцией |= с ETextFlag::InitializedFromString
1164 Возвращает NewText
```

<a id="sym-1195828"></a>

## FText::FromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1167 · function

```
FText FText::FromString(FString && String)
```

AST · строки 1167–1178

```
1169 Объявляет — FText NewText = String.IsEmpty() ? FText::GetEmpty() : FText(MoveTemp(String));
1171 Если (!GIsEditor)
1173   Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1175 Обновляет NewText.Flags операцией |= с ETextFlag::InitializedFromString
1177 Возвращает NewText
```

<a id="sym-1195829"></a>

## FText::FromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1180 · function

```
FText FText::FromString(const FUtf8String & String)
```

AST · строки 1180–1183

```
1182 Возвращает FText::FromString(FString::ConstructFromPtrSize(*String, String.Len()))
```

<a id="sym-1195830"></a>

## FText::FromStringView

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1185 · function

```
FText FText::FromStringView(FAnsiStringView InString)
```

AST · строки 1185–1196

```
1187 Объявляет — FText NewText = InString.IsEmpty() ? FText::GetEmpty() : FText(FString(InString));
1189 Если (!GIsEditor)
1191   Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1193 Обновляет NewText.Flags операцией |= с ETextFlag::InitializedFromString
1195 Возвращает NewText
```

<a id="sym-1195831"></a>

## FText::FromStringView

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1198 · function

```
FText FText::FromStringView(FUtf8StringView InString)
```

AST · строки 1198–1209

```
1200 Объявляет — FText NewText = InString.IsEmpty() ? FText::GetEmpty() : FText(FString(InString));
1202 Если (!GIsEditor)
1204   Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1206 Обновляет NewText.Flags операцией |= с ETextFlag::InitializedFromString
1208 Возвращает NewText
```

<a id="sym-1195832"></a>

## FText::FromStringView

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1211 · function

```
FText FText::FromStringView(FWideStringView InString)
```

AST · строки 1211–1222

```
1213 Объявляет — FText NewText = InString.IsEmpty() ? FText::GetEmpty() : FText(FString(InString));
1215 Если (!GIsEditor)
1217   Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1219 Обновляет NewText.Flags операцией |= с ETextFlag::InitializedFromString
1221 Возвращает NewText
```

<a id="sym-1195833"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1224 · function

```
FText FText::AsCultureInvariant(const ANSICHAR * String)
```

AST · строки 1224–1227

```
1226 Возвращает FText::AsCultureInvariant(FAnsiStringView(String))
```

<a id="sym-1195834"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1229 · function

```
FText FText::AsCultureInvariant(const UTF8CHAR * String)
```

AST · строки 1229–1232

```
1231 Возвращает FText::AsCultureInvariant(FUtf8StringView(String))
```

<a id="sym-1195835"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1234 · function

```
FText FText::AsCultureInvariant(const WIDECHAR * String)
```

AST · строки 1234–1237

```
1236 Возвращает FText::AsCultureInvariant(FWideStringView(String))
```

<a id="sym-1195836"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1239 · function

```
FText FText::AsCultureInvariant(FAnsiStringView String)
```

AST · строки 1239–1245

```
1241 Объявляет — FText NewText = String.IsEmpty() ? FText::GetEmpty() : FText(FString(String));
1242 Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1244 Возвращает NewText
```

<a id="sym-1195837"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1247 · function

```
FText FText::AsCultureInvariant(FUtf8StringView String)
```

AST · строки 1247–1253

```
1249 Объявляет — FText NewText = String.IsEmpty() ? FText::GetEmpty() : FText(FString(String));
1250 Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1252 Возвращает NewText
```

<a id="sym-1195838"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1255 · function

```
FText FText::AsCultureInvariant(FWideStringView String)
```

AST · строки 1255–1261

```
1257 Объявляет — FText NewText = String.IsEmpty() ? FText::GetEmpty() : FText(FString(String));
1258 Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1260 Возвращает NewText
```

<a id="sym-1195839"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1263 · function

```
FText FText::AsCultureInvariant(FString && String)
```

AST · строки 1263–1269

```
1265 Объявляет — FText NewText = String.IsEmpty() ? FText::GetEmpty() : FText(MoveTemp(String));
1266 Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1268 Возвращает NewText
```

<a id="sym-1195840"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1271 · function

```
FText FText::AsCultureInvariant(FText Text)
```

AST · строки 1271–1277

```
1273 Объявляет — FText NewText = FText(MoveTemp(Text));
1274 Обновляет NewText.Flags операцией |= с ETextFlag::CultureInvariant
1276 Возвращает NewText
```

<a id="sym-1195841"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1280 · function

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,const TCHAR * String,FStringView InDevNotes)
```

AST · строки 1280–1283

```
1282 Возвращает FText::AsLocalizable_Advanced(Namespace, Key, FStringView(String), InDevNotes)
```

<a id="sym-1195842"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1285 · function

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FStringView String,FStringView InDevNotes)
```

AST · строки 1285–1290

```
1287 Возвращает String.IsEmpty() ? FText::GetEmpty() : FTextCache::Get().FindOrCache(String, FTextId(Namespace, Key), InDevNotes)
```

<a id="sym-1195843"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1292 · function

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FString && String,FStringView InDevNotes)
```

AST · строки 1292–1297

```
1294 Возвращает String.IsEmpty() ? FText::GetEmpty() : FTextCache::Get().FindOrCache(MoveTemp(String), FTextId(Namespace, Key), InDevNotes)
```

<a id="sym-1195844"></a>

## FText::AsLocalizable_Advanced_LocText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1299 · function

```
FText FText::AsLocalizable_Advanced_LocText(const TCHAR * Namespace,const TCHAR * Key,const TCHAR * String,FStringView InDevNotes)
```

AST · строки 1299–1302

```
1301 Возвращает FText::AsLocalizable_Advanced(Namespace, Key, FStringView(String), InDevNotes)
```

<a id="sym-1195845"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1304 · function

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,const TCHAR * String)
```

AST · строки 1304–1307

```
1306 Возвращает FText::AsLocalizable_Advanced(Namespace, Key, FStringView(String))
```

<a id="sym-1195846"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1309 · function

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FStringView String)
```

AST · строки 1309–1314

```
1311 Возвращает String.IsEmpty() ? FText::GetEmpty() : FTextCache::Get().FindOrCache(String, FTextId(Namespace, Key))
```

<a id="sym-1195847"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1316 · function

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FString && String)
```

AST · строки 1316–1321

```
1318 Возвращает String.IsEmpty() ? FText::GetEmpty() : FTextCache::Get().FindOrCache(MoveTemp(String), FTextId(Namespace, Key))
```

<a id="sym-1195848"></a>

## FText::AsLocalizable_Advanced_LocText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1323 · function

```
FText FText::AsLocalizable_Advanced_LocText(const TCHAR * Namespace,const TCHAR * Key,const TCHAR * String)
```

AST · строки 1323–1326

```
1325 Возвращает FText::AsLocalizable_Advanced(Namespace, Key, FStringView(String))
```

<a id="sym-1195849"></a>

## FText::FindTextInLiveTable_Advanced

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1329 · function

```
bool FText::FindTextInLiveTable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FText & OutText,const FString * const SourceString)
```

AST · строки 1329–1340

```
1331 Объявляет — FTextConstDisplayStringPtr FoundString = FTextLocalizationManager::Get().FindDisplayString(Namespace, Key, SourceString);
1333 Если (FoundString.IsValid())
1335   Записывает в OutText значение FText(MakeRefCount<FTextHistory_Base>(FTextId(Namespace, Key), SourceString ? FString(*SourceString) : FString(), FoundString.ToSharedRef()))
1336   Возвращает true
1339 Возвращает false
```

<a id="sym-1195850"></a>

## FText::ToString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1342 · function

```
const FString & FText::ToString() const
```

Границы Ctags · строки 1342–1346

```
1344 Вызывает Rebuild()
1345 Возвращает GetTextData().GetDisplayString()
```

<a id="sym-1195851"></a>

## FText::BuildSourceString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1348 · function

```
FString FText::BuildSourceString() const
```

AST · строки 1348–1351

```
1350 Возвращает GetTextData().GetTextHistory().BuildInvariantDisplayString()
```

<a id="sym-1195852"></a>

## FText::IsNumeric

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1353 · function

```
bool FText::IsNumeric() const
```

AST · строки 1353–1356

```
1355 Возвращает ToString().IsNumeric()
```

<a id="sym-1195853"></a>

## FText::CompareTo

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1358 · function

```
int32 FText::CompareTo(const FText & Other,const ETextComparisonLevel::Type ComparisonLevel) const
```

AST · строки 1358–1361

```
1360 Возвращает FTextComparison::CompareTo(ToString(), Other.ToString(), ComparisonLevel)
```

<a id="sym-1195854"></a>

## FText::CompareToCaseIgnored

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1363 · function

```
int32 FText::CompareToCaseIgnored(const FText & Other) const
```

AST · строки 1363–1366

```
1365 Возвращает FTextComparison::CompareToCaseIgnored(ToString(), Other.ToString())
```

<a id="sym-1195855"></a>

## FText::EqualTo

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1368 · function

```
bool FText::EqualTo(const FText & Other,const ETextComparisonLevel::Type ComparisonLevel) const
```

AST · строки 1368–1371

```
1370 Возвращает FTextComparison::EqualTo(ToString(), Other.ToString(), ComparisonLevel)
```

<a id="sym-1195856"></a>

## FText::EqualToCaseIgnored

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1373 · function

```
bool FText::EqualToCaseIgnored(const FText & Other) const
```

AST · строки 1373–1376

```
1375 Возвращает FTextComparison::EqualToCaseIgnored(ToString(), Other.ToString())
```

<a id="sym-1195857"></a>

## FText::Rebuild

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1378 · function

```
void FText::Rebuild() const
```

AST · строки 1378–1384

```
1380 Если (TextData)
1382   Вызывает TextData->GetMutableTextHistory().UpdateDisplayStringIfOutOfDate()
```

<a id="sym-1195858"></a>

## FText::IsTransient

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1386 · function

```
bool FText::IsTransient() const
```

AST · строки 1386–1389

```
1388 Возвращает (Flags & ETextFlag::Transient) != 0
```

<a id="sym-1195859"></a>

## FText::IsCultureInvariant

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1391 · function

```
bool FText::IsCultureInvariant() const
```

AST · строки 1391–1394

```
1393 Возвращает (Flags & ETextFlag::CultureInvariant) != 0
```

<a id="sym-1195860"></a>

## FText::IsInitializedFromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1396 · function

```
bool FText::IsInitializedFromString() const
```

AST · строки 1396–1399

```
1398 Возвращает (Flags & ETextFlag::InitializedFromString) != 0
```

<a id="sym-1195861"></a>

## FText::IsFromStringTable

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1401 · function

```
bool FText::IsFromStringTable() const
```

AST · строки 1401–1404

```
1403 Возвращает GetTextData().GetTextHistory().GetType() == ETextHistoryType::StringTableEntry
```

<a id="sym-1195862"></a>

## FText::ShouldGatherForLocalization

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1406 · function

```
bool FText::ShouldGatherForLocalization() const
```

AST · строки 1406–1416

```
1408 Если ( ! FPlatformProcess::SupportsMultithreading() )
1410   Возвращает false
1413 Возвращает !(Flags & (ETextFlag::CultureInvariant | ETextFlag::Transient)) && !IsFromStringTable() && FText::ShouldGatherForLocalization(GetTextData().GetSourceString())
```

<a id="sym-1195863"></a>

## FText::ShouldGatherForLocalization

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1418 · function

```
bool FText::ShouldGatherForLocalization(FStringView SourceString)
```

AST · строки 1418–1435

```
1421 Если (SourceString.IsEmpty())
1423   Возвращает false
1427 Перебор — for (const TCHAR Char : SourceString)
1429   Если (!FTextChar::IsWhitespace(Char))
1431     Возвращает true
1434 Возвращает false
```

<a id="sym-1195864"></a>

## FText::PreloadStringTable

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1437 · function

```
void FText::PreloadStringTable(FName InTableId,const FTextKey & InKey)
```

Передаёт управление FTextHistory_StringTableEntry с аргументами InTableId, InKey, EStringTableLoadingPolicy::FindOrLoad. Сам вызов записан как отдельная инструкция.

AST · строки 1437–1440

```
1439 Вызывает FTextHistory_StringTableEntry(InTableId, InKey, EStringTableLoadingPolicy::FindOrLoad)
```

<a id="sym-1195865"></a>

## FText::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1442 · function

```
void FText::GetHistoricFormatData(TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

AST · строки 1442–1445

```
1444 Вызывает GetTextData().GetTextHistory().GetHistoricFormatData(*this, OutHistoricFormatData)
```

<a id="sym-1195866"></a>

## FText::GetHistoricNumericData

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1447 · function

```
bool FText::GetHistoricNumericData(FHistoricTextNumericData & OutHistoricNumericData) const
```

AST · строки 1447–1450

```
1449 Возвращает GetTextData().GetTextHistory().GetHistoricNumericData(*this, OutHistoricNumericData)
```

<a id="sym-1195867"></a>

## FText::IdenticalTo

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1452 · function

```
bool FText::IdenticalTo(const FText & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 1452–1496

```
1455 Если (TextData == Other.TextData)
1457   Возвращает true
1460 Вызывает Rebuild()
1461 Вызывает Other.Rebuild()
1467 Объявляет — FTextConstDisplayStringPtr DisplayStringPtr = GetTextData().GetLocalizedString();
1468 Объявляет — FTextConstDisplayStringPtr OtherDisplayStringPtr = Other.GetTextData().GetLocalizedString();
1469 Если (DisplayStringPtr && OtherDisplayStringPtr && DisplayStringPtr == OtherDisplayStringPtr)
1471   Возвращает true
1475 Если (EnumHasAnyFlags(CompareModeFlags, ETextIdenticalModeFlags::DeepCompare))
1477   Объявляет — const FTextHistory& ThisTextHistory = GetTextData().GetTextHistory();
1478   Объявляет — const FTextHistory& OtherTextHistory = Other.GetTextData().GetTextHistory();
1479   Если (ThisTextHistory.GetType() == OtherTextHistory.GetType() && ThisTextHistory.IdenticalTo(OtherTextHistory, CompareModeFlags))
1481     Возвращает true
1485 Если (EnumHasAnyFlags(CompareModeFlags, ETextIdenticalModeFlags::LexicalCompareInvariants))
1487   Объявляет — const bool bThisIsInvariant = (Flags & (ETextFlag::CultureInvariant | ETextFlag::InitializedFromString)) != 0;
1488   Объявляет — const bool bOtherIsInvariant = (Other.Flags & (ETextFlag::CultureInvariant | ETextFlag::InitializedFromString)) != 0;
1489   Если (bThisIsInvariant && bOtherIsInvariant && ToString().Equals(Other.ToString(), ESearchCase::CaseSensitive))
1491     Возвращает true
1495 Возвращает false
```

<a id="sym-1195868"></a>

## operator <<

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1498 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FFormatArgumentValue & Value)
```

AST · строки 1498–1538

```
1500 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
1501 Объявляет — int8 TypeAsInt8 = (int8)Value.GetType();
1502 Операция — Record << SA_VALUE(TEXT("Type"), TypeAsInt8)
1503 Записывает в Value.Type значение (EFormatArgumentType::Type)TypeAsInt8
1505 Выбор ветви — switch(Value.Type)
1507   Ветка EFormatArgumentType::Double
1509     Операция — Record << SA_VALUE(TEXT("Value"), Value.DoubleValue)
1510     Выходит из ближайшего цикла или switch — break;
1512   Ветка EFormatArgumentType::Float
1514     Операция — Record << SA_VALUE(TEXT("Value"), Value.FloatValue)
1515     Выходит из ближайшего цикла или switch — break;
1517   Ветка EFormatArgumentType::Int
1519     Операция — Record << SA_VALUE(TEXT("Value"), Value.IntValue)
1520     Выходит из ближайшего цикла или switch — break;
1522   Ветка EFormatArgumentType::UInt
1523   Ветка EFormatArgumentType::Gender
1525     Операция — Record << SA_VALUE(TEXT("Value"), Value.UIntValue)
1526     Выходит из ближайшего цикла или switch — break;
1528   Ветка EFormatArgumentType::Text
1530     Если (Slot.GetArchiveState().IsLoading())
1532       Записывает в Value.TextValue значение FText()
1534     Операция — Record << SA_VALUE(TEXT("Value"), Value.TextValue.GetValue())
1535     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195869"></a>

## FFormatArgumentValue::IdenticalTo

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1540 · function

```
bool FFormatArgumentValue::IdenticalTo(const FFormatArgumentValue & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 1540–1564

```
1542 Если (Type == Other.Type)
1544   Выбор ветви — switch (Type)
1546     Ветка EFormatArgumentType::Int
1547       Возвращает IntValue == Other.IntValue
1548     Ветка EFormatArgumentType::UInt
1549       Возвращает UIntValue == Other.UIntValue
1550     Ветка EFormatArgumentType::Float
1551       Возвращает FloatValue == Other.FloatValue
1552     Ветка EFormatArgumentType::Double
1553       Возвращает DoubleValue == Other.DoubleValue
1554     Ветка EFormatArgumentType::Text
1555       Возвращает GetTextValue().IdenticalTo(Other.GetTextValue(), CompareModeFlags)
1556     Ветка EFormatArgumentType::Gender
1557       Возвращает GetGenderValue() == Other.GetGenderValue()
1558     Ветка default
1559       Выходит из ближайшего цикла или switch — break;
1563 Возвращает false
```

<a id="sym-1195870"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1567 · function

```
FFormatArgumentValue::FFormatArgumentValue(const class FCbValue & Value)
```

AST · строки 1567–1604

```
1569 Выбор ветви — switch (Value.GetType())
1571   Ветка ECbFieldType::String
1572     Записывает в Type значение EFormatArgumentType::Text
1573     Записывает в TextValue значение FText::FromString(FString(Value.AsString()))
1574     Выходит из ближайшего цикла или switch — break;
1575   Ветка ECbFieldType::IntegerPositive
1576     Записывает в Type значение EFormatArgumentType::UInt
1577     Записывает в UIntValue значение Value.AsIntegerPositive()
1578     Выходит из ближайшего цикла или switch — break;
1579   Ветка ECbFieldType::IntegerNegative
1580     Записывает в Type значение EFormatArgumentType::Int
1581     Записывает в UIntValue значение Value.AsIntegerNegative()
1582     Выходит из ближайшего цикла или switch — break;
1583   Ветка ECbFieldType::Float32
1584     Записывает в Type значение EFormatArgumentType::Float
1585     Записывает в FloatValue значение Value.AsFloat32()
1586     Выходит из ближайшего цикла или switch — break;
1587   Ветка ECbFieldType::Float64
1588     Записывает в Type значение EFormatArgumentType::Double
1589     Записывает в DoubleValue значение Value.AsFloat64()
1590     Выходит из ближайшего цикла или switch — break;
1591   Ветка ECbFieldType::BoolFalse
1592     Записывает в Type значение EFormatArgumentType::Int
1593     Записывает в IntValue значение 0
1594     Выходит из ближайшего цикла или switch — break;
1595   Ветка ECbFieldType::BoolTrue
1596     Записывает в Type значение EFormatArgumentType::Int
1597     Записывает в IntValue значение 1
1598     Выходит из ближайшего цикла или switch — break;
1599   Ветка default
1600     Записывает в Type значение EFormatArgumentType::Text
1601     Записывает в TextValue значение FText::GetEmpty()
```

<a id="sym-1195871"></a>

## FFormatArgumentValue::ToFormattedString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1606 · function

```
FString FFormatArgumentValue::ToFormattedString(const bool bInRebuildText,const bool bInRebuildAsSource) const
```

AST · строки 1606–1611

```
1608 Объявляет — FString Result;
1609 Вызывает ToFormattedString(bInRebuildText, bInRebuildAsSource, Result)
1610 Возвращает Result
```

<a id="sym-1195872"></a>

## FFormatArgumentValue::ToFormattedString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1613 · function

```
void FFormatArgumentValue::ToFormattedString(const bool bInRebuildText,const bool bInRebuildAsSource,FString & OutResult) const
```

AST · строки 1613–1658

```
1615 Если (Type == EFormatArgumentType::Text)
1617   Объявляет — const FText& LocalText = GetTextValue();
1620   Если (bInRebuildText)
1622     Вызывает LocalText.Rebuild()
1625   Обновляет OutResult операцией += с (bInRebuildAsSource) ? LocalText.BuildSourceString() : LocalText.ToString()
1627 Иначе
1627   Если (Type == EFormatArgumentType::Gender)
1631   Иначе
1633     Объявляет — FInternationalization& I18N = FInternationalization::Get();
1634     Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1635     Объявляет — const FCulture& Culture = *I18N.GetCurrentLocale();
1637     Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetDecimalNumberFormattingRules();
1638     Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
1640     Выбор ветви — switch (Type)
1642       Ветка EFormatArgumentType::Int
1643         Вызывает FastDecimalFormat::NumberToString(IntValue, FormattingRules, FormattingOptions, OutResult)
1644         Выходит из ближайшего цикла или switch — break;
1645       Ветка EFormatArgumentType::UInt
1646         Вызывает FastDecimalFormat::NumberToString(UIntValue, FormattingRules, FormattingOptions, OutResult)
1647         Выходит из ближайшего цикла или switch — break;
1648       Ветка EFormatArgumentType::Float
1649         Вызывает FastDecimalFormat::NumberToString(FloatValue, FormattingRules, FormattingOptions, OutResult)
1650         Выходит из ближайшего цикла или switch — break;
1651       Ветка EFormatArgumentType::Double
1652         Вызывает FastDecimalFormat::NumberToString(DoubleValue, FormattingRules, FormattingOptions, OutResult)
1653         Выходит из ближайшего цикла или switch — break;
1654       Ветка default
1655         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195873"></a>

## FFormatArgumentValue::ToExportedString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1660 · function

```
FString FFormatArgumentValue::ToExportedString(const bool bStripPackageNamespace) const
```

AST · строки 1660–1665

```
1662 Объявляет — FString Result;
1663 Вызывает ToExportedString(Result, bStripPackageNamespace)
1664 Возвращает Result
```

<a id="sym-1195874"></a>

## FFormatArgumentValue::ToExportedString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1667 · function

```
void FFormatArgumentValue::ToExportedString(FString & OutResult,const bool bStripPackageNamespace) const
```

AST · строки 1667–1694

```
1669 Выбор ветви — switch (Type)
1671   Ветка EFormatArgumentType::Int
1672     Обновляет OutResult операцией += с LexToString(IntValue)
1673     Выходит из ближайшего цикла или switch — break;
1674   Ветка EFormatArgumentType::UInt
1675     Обновляет OutResult операцией += с LexToString(UIntValue)
1676     Обновляет OutResult операцией += с TEXT('u')
1677     Выходит из ближайшего цикла или switch — break;
1678   Ветка EFormatArgumentType::Float
1679     Обновляет OutResult операцией += с LexToString(FloatValue)
1680     Обновляет OutResult операцией += с TEXT('f')
1681     Выходит из ближайшего цикла или switch — break;
1682   Ветка EFormatArgumentType::Double
1683     Обновляет OutResult операцией += с LexToString(DoubleValue)
1684     Выходит из ближайшего цикла или switch — break;
1685   Ветка EFormatArgumentType::Text
1686     Вызывает FTextStringHelper::WriteToBuffer(OutResult, GetTextValue(), /*bRequiresQuotes*/true, bStripPackageNamespace)
1687     Выходит из ближайшего цикла или switch — break;
1688   Ветка EFormatArgumentType::Gender
1689     Вызывает TextStringificationUtil::WriteScopedEnumToBuffer(OutResult, TEXT("ETextGender::"), GetGenderValue())
1690     Выходит из ближайшего цикла или switch — break;
1691   Ветка default
1692     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195875"></a>

## FFormatArgumentValue::FromExportedString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1696 · function

```
const TCHAR * FFormatArgumentValue::FromExportedString(const TCHAR * Buffer)
```

AST · строки 1696–1734

```
1700 Объявляет — static const FString TextGenderMarker = "ETextGender::";
1702 Объявляет — ETextGender LocalGender = ETextGender::Masculine;
1703 Объявляет — const TCHAR* Result = TextStringificationUtil::ReadScopedEnumFromBuffer(Buffer, TextGenderMarker, LocalGender);
1704 Если (Result)
1707   Записывает в Type значение EFormatArgumentType::Gender
1708   Записывает в UIntValue значение (uint64)LocalGender
1710   Возвращает Result
1716 Объявляет — const TCHAR* Result = TextStringificationUtil::ReadNumberFromBuffer(Buffer, *this);
1717 Если (Result)
1719   Возвращает Result
1725 Объявляет — FText LocalText;
1726 Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(FTextStringHelper::ReadFromBuffer, LocalText, nullptr, nullptr, true)
1729 Записывает в Type значение EFormatArgumentType::Text
1730 Записывает в TextValue значение MoveTemp(LocalText)
1732 Возвращает Buffer
```

<a id="sym-1195876"></a>

## FFormatArgumentData::ResetValue

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1736 · function

```
void FFormatArgumentData::ResetValue()
```

AST · строки 1736–1744

```
1738 Записывает в ArgumentValueType значение EFormatArgumentType::Text
1739 Записывает в ArgumentValue значение FText::GetEmpty()
1740 Записывает в ArgumentValueInt значение 0
1741 Записывает в ArgumentValueFloat значение 0.0f
1742 Записывает в ArgumentValueDouble значение 0.0
1743 Записывает в ArgumentValueGender значение ETextGender::Masculine
```

<a id="sym-1195877"></a>

## FFormatArgumentData::ToArgumentValue

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1746 · function

```
FFormatArgumentValue FFormatArgumentData::ToArgumentValue() const
```

AST · строки 1746–1764

```
1748 Выбор ветви — switch (ArgumentValueType)
1750   Ветка EFormatArgumentType::Int
1751     Возвращает FFormatArgumentValue(ArgumentValueInt)
1752   Ветка EFormatArgumentType::Float
1753     Возвращает FFormatArgumentValue(ArgumentValueFloat)
1754   Ветка EFormatArgumentType::Double
1755     Возвращает FFormatArgumentValue(ArgumentValueDouble)
1756   Ветка EFormatArgumentType::Text
1757     Возвращает FFormatArgumentValue(ArgumentValue)
1758   Ветка EFormatArgumentType::Gender
1759     Возвращает FFormatArgumentValue(ArgumentValueGender)
1760   Ветка default
1761     Выходит из ближайшего цикла или switch — break;
1763 Возвращает FFormatArgumentValue()
```

<a id="sym-1195878"></a>

## operator <<

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1766 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FFormatArgumentData & Value)
```

AST · строки 1766–1847

```
1768 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
1769 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
1771 Вызывает UnderlyingArchive.UsingCustomVersion(FEditorObjectVersion::GUID)
1772 Вызывает UnderlyingArchive.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
1774 Если (UnderlyingArchive.IsLoading())
1777   Если (UnderlyingArchive.UEVer() >= VER_UE4_K2NODE_VAR_REFERENCEGUIDS)
1779     Операция — Record << SA_VALUE(TEXT("ArgumentName"), Value.ArgumentName)
1781   Иначе
1783     Объявляет — FText TempValue;
1784     Операция — Record << SA_VALUE(TEXT("ArgumentName"), TempValue)
1785     Записывает в Value.ArgumentName значение TempValue.ToString()
1788 Если (UnderlyingArchive.IsSaving())
1790   Операция — Record << SA_VALUE(TEXT("ArgumentName"), Value.ArgumentName)
1793 Объявляет — uint8 TypeAsByte = (uint8)Value.ArgumentValueType;
1794 Если (UnderlyingArchive.IsLoading())
1796   Вызывает Value.ResetValue()
1798   Если (UnderlyingArchive.CustomVer(FEditorObjectVersion::GUID) >= FEditorObjectVersion::TextFormatArgumentDataIsVariant)
1800     Операция — Record << SA_VALUE(TEXT("Type"), TypeAsByte)
1802   Иначе
1805     Записывает в TypeAsByte значение EFormatArgumentType::Text
1808 Иначе
1808   Если (UnderlyingArchive.IsSaving())
1810     Операция — Record << SA_VALUE(TEXT("Type"), TypeAsByte)
1813 Записывает в Value.ArgumentValueType значение (EFormatArgumentType::Type)TypeAsByte
1814 Выбор ветви — switch (Value.ArgumentValueType)
1816   Ветка EFormatArgumentType::Int
1817     Если (UnderlyingArchive.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::TextFormatArgumentData64bitSupport)
1819       Операция — Record << SA_VALUE(TEXT("Value"), Value.ArgumentValueInt)
1822     Иначе
1824       Объявляет — int32 IntValue = static_cast<int32>(Value.ArgumentValueInt);
1825       Операция — Record << SA_VALUE(TEXT("Value"), IntValue)
1826       Записывает в Value.ArgumentValueInt значение static_cast<int64>(IntValue)
1828     Выходит из ближайшего цикла или switch — break;
1829   Ветка EFormatArgumentType::Float
1830     Операция — Record << SA_VALUE(TEXT("Value"), Value.ArgumentValueFloat)
1831     Выходит из ближайшего цикла или switch — break;
1832   Ветка EFormatArgumentType::Double
1833     Операция — Record << SA_VALUE(TEXT("Value"), Value.ArgumentValueDouble)
1834     Выходит из ближайшего цикла или switch — break;
1835   Ветка EFormatArgumentType::Text
1836     Операция — Record << SA_VALUE(TEXT("Value"), Value.ArgumentValue)
1837     Выходит из ближайшего цикла или switch — break;
1838   Ветка EFormatArgumentType::Gender
1840     Объявляет — uint8& Gender = (uint8&)Value.ArgumentValueGender;
1841     Операция — Record << SA_VALUE(TEXT("Value"), Gender)
1842     Выходит из ближайшего цикла или switch — break;
1844   Ветка default
1845     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195879"></a>

## FTextSnapshot::FTextSnapshot

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1849 · function

```
FTextSnapshot::FTextSnapshot()
```

AST · строки 1849–1851

```
1850 Пустое тело функции.
```

<a id="sym-1195880"></a>

## FTextSnapshot::FTextSnapshot

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1853 · function

```
FTextSnapshot::FTextSnapshot(const FText & InText)
```

AST · строки 1853–1860

```
1854 Инициализирует — : TextDataPtr(InText.TextData) , LocalizedStringPtr(InText.GetTextData().GetLocalizedString()) , GlobalHistoryRevision(GetGlobalHistoryRevisionForText(InText)) , LocalHistoryRevision(GetLocalHistoryRevisionForText(InText)) , Flags(InText.Flags)
1859 Пустое тело функции.
```

<a id="sym-1195881"></a>

## FTextSnapshot::IdenticalTo

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1862 · function

```
bool FTextSnapshot::IdenticalTo(const FText & InText) const
```

AST · строки 1862–1874

```
1866 Вызывает InText.Rebuild()
1868 Возвращает TextDataPtr && TextDataPtr == InText.TextData && LocalizedStringPtr == InText.GetTextData().GetLocalizedString() && GlobalHistoryRevision == GetGlobalHistoryRevisionForText(InText) && LocalHistoryRevision == GetLocalHistoryRevisionForText(InText) && Flags == InText.Flags
```

<a id="sym-1195882"></a>

## FTextSnapshot::IsDisplayStringEqualTo

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1876 · function

```
bool FTextSnapshot::IsDisplayStringEqualTo(const FText & InText) const
```

AST · строки 1876–1888

```
1880 Вызывает InText.Rebuild()
1884 Возвращает TextDataPtr && GlobalHistoryRevision == GetGlobalHistoryRevisionForText(InText) && LocalHistoryRevision == GetLocalHistoryRevisionForText(InText) && TextDataPtr->GetDisplayString().Equals(InText.GetTextData().GetDisplayString(), ESearchCase::CaseSensitive)
```

<a id="sym-1195883"></a>

## FTextSnapshot::GetGlobalHistoryRevisionForText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1890 · function

```
uint16 FTextSnapshot::GetGlobalHistoryRevisionForText(const FText & InText)
```

AST · строки 1890–1893

```
1892 Возвращает (InText.IsEmpty() || InText.IsCultureInvariant()) ? 0 : InText.GetTextData().GetGlobalHistoryRevision()
```

<a id="sym-1195884"></a>

## FTextSnapshot::GetLocalHistoryRevisionForText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1895 · function

```
uint16 FTextSnapshot::GetLocalHistoryRevisionForText(const FText & InText)
```

AST · строки 1895–1898

```
1897 Возвращает (InText.IsEmpty() || InText.IsCultureInvariant()) ? 0 : InText.GetTextData().GetLocalHistoryRevision()
```

<a id="sym-1195885"></a>

## TextBiDi::IsControlCharacter

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1900 · function

```
bool TextBiDi::IsControlCharacter(const TCHAR InChar)
```

AST · строки 1900–1914

```
1902 Возвращает InChar == TEXT('\u061C') // ARABIC LETTER MARK || InChar == TEXT('\u200E') // LEFT-TO-RIGHT MARK || InChar == TEXT('\u200F') // RIGHT-TO-LEFT MARK || InChar == TEXT('\u202A') // LEFT-TO-RIGHT EMBEDDING || InChar == TEXT('\u202B') // RIGHT-TO-LEFT EMBEDDING || InChar == TEXT('\u202C') // POP DIRECTIONAL FORMATTING || InChar == TEXT('\u202D') // LEFT-TO-RIGHT OVERRIDE || InChar == TEXT('\u202E') // RIGHT-TO-LEFT OVERRIDE || InChar == TEXT('\u2066') // LEFT-TO-RIGHT ISOLATE || InChar == TEXT('\u2067') // RIGHT-TO-LEFT ISOLATE || InChar == TEXT('\u2068') // FIRST STRONG ISOLATE || InChar == TEXT('\u2069')
```

<a id="sym-1195886"></a>

## FTextStringHelper::CreateFromBuffer

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1916 · function

```
FText FTextStringHelper::CreateFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace,const bool bRequiresQuotes)
```

AST · строки 1916–1924

```
1918 Объявляет — FText Value;
1919 Если (!ReadFromBuffer(Buffer, Value, TextNamespace, PackageNamespace, bRequiresQuotes))
1921   Записывает в Value значение FText::FromString(Buffer)
1923 Возвращает Value
```

<a id="sym-1195887"></a>

## FTextStringHelper::ReadFromBuffer_ComplexText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1926 · function

```
const TCHAR * FTextStringHelper::ReadFromBuffer_ComplexText(const TCHAR * Buffer,FText & OutValue,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 1926–1995

```
1929 Если (TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::InvTextMarker))
1931   Операция — #define LOC_DEFINE_REGION
1933   Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::InvTextMarker)
1936   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
1939   Объявляет — FString InvariantString;
1940   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1941   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(InvariantString)
1944   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
1946   Записывает в OutValue значение FText::AsCultureInvariant(MoveTemp(InvariantString))
1948   Возвращает Buffer
1949   Операция — #undef LOC_DEFINE_REGION
1954 Объявляет — auto CreateTextHistory = [&](FText& InOutTmpText) -> bool { #define CONDITIONAL_CREATE_TEXT_HISTORY(HistoryClass) \ if (HistoryClass::StaticShouldReadFromBuffer(Buffer)) \ { \ InOutTmpText.TextData = MakeRefCount<HistoryClass>(); \ return true; \ } CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_Base); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_NamedFormat); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_OrderedFormat); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_ArgumentDataFormat); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsNumber); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsPercent); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsCurrency); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsDateTime); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsDate); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsTime); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_Transform); CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_StringTableEntry); #undef CONDITIONAL_CREATE_TEXT_HISTORY return false; };
1978 Объявляет — FText TmpText;
1979 Если (CreateTextHistory(TmpText))
1982   Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(TmpText.TextData->GetMutableTextHistory().ReadFromBuffer, TextNamespace, PackageNamespace)
1985   Вызывает TmpText.Rebuild()
1988   Записывает в OutValue значение MoveTemp(TmpText)
1990   Возвращает Buffer
1994 Возвращает nullptr
```

<a id="sym-1195888"></a>

## FTextStringHelper::ReadFromBuffer_ComplexText::__anonab0ace950102

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1955 · function

```
bool FTextStringHelper::ReadFromBuffer_ComplexText::__anonab0ace950102(FText& InOutTmpText)
```

Лямбда AST · строки 1955–1976

```
1954 Захват лямбды — [&]
1956 Операция — #define CONDITIONAL_CREATE_TEXT_HISTORY(HistoryClass) \ if (HistoryClass::StaticShouldReadFromBuffer(Buffer)) \ { \ InOutTmpText.TextData = MakeRefCount<HistoryClass>(); \ return true; \ }
1962 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_Base)
1963 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_NamedFormat)
1964 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_OrderedFormat)
1965 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_ArgumentDataFormat)
1966 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsNumber)
1967 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsPercent)
1968 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsCurrency)
1969 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsDateTime)
1970 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsDate)
1971 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_AsTime)
1972 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_Transform)
1973 Вызывает CONDITIONAL_CREATE_TEXT_HISTORY(FTextHistory_StringTableEntry)
1974 Операция — #undef CONDITIONAL_CREATE_TEXT_HISTORY
1975 Возвращает false
```

<a id="sym-1195889"></a>

## FTextStringHelper::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 1997 · function

```
const TCHAR * FTextStringHelper::ReadFromBuffer(const TCHAR * Buffer,FText & OutValue,const TCHAR * TextNamespace,const TCHAR * PackageNamespace,const bool bRequiresQuotes)
```

AST · строки 1997–2047

```
1999 Вызывает check(Buffer)
2002 Если (*Buffer == 0)
2004   Если (bRequiresQuotes)
2006     Возвращает nullptr
2009   Записывает в OutValue значение FText::GetEmpty()
2010   Возвращает Buffer
2015 Объявляет — const TCHAR* Result = ReadFromBuffer_ComplexText(Buffer, OutValue, TextNamespace, PackageNamespace);
2016 Если (Result)
2018   Записывает в Buffer значение Result
2019   Возвращает Buffer
2024 Если (bRequiresQuotes)
2027   Объявляет — FString LiteralString;
2029   Объявляет — int32 SubNumCharsRead = 0;
2030   Если (FParse::QuotedString(Buffer, LiteralString, &SubNumCharsRead))
2032     Записывает в OutValue значение FText::FromString(MoveTemp(LiteralString))
2033     Обновляет Buffer операцией += с SubNumCharsRead
2034     Возвращает Buffer
2037   Возвращает nullptr
2042 Объявляет — FString LiteralString = Buffer;
2043 Обновляет Buffer операцией += с LiteralString.Len()
2044 Записывает в OutValue значение FText::FromString(MoveTemp(LiteralString))
2045 Возвращает Buffer
```

<a id="sym-1195890"></a>

## FTextStringHelper::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2049 · function

```
void FTextStringHelper::WriteToBuffer(FString & Buffer,const FText & Value,const bool bRequiresQuotes,const bool bStripPackageNamespace)
```

AST · строки 2049–2076

```
2052 Если (Value.IsCultureInvariant())
2054   Операция — #define LOC_DEFINE_REGION
2056   Обновляет Buffer операцией += с TEXT("INVTEXT(\"")
2057   Обновляет Buffer операцией += с Value.ToString().ReplaceCharWithEscapedChar()
2058   Обновляет Buffer операцией += с TEXT("\")")
2059   Операция — #undef LOC_DEFINE_REGION
2062 Иначе
2062   Если (Value.GetTextData().GetTextHistory().WriteToBuffer(Buffer, bStripPackageNamespace))
2066   Иначе
2066     Если (bRequiresQuotes)
2068       Обновляет Buffer операцией += с TEXT("\"")
2069       Обновляет Buffer операцией += с Value.ToString().ReplaceCharWithEscapedChar()
2070       Обновляет Buffer операцией += с TEXT("\"")
2072     Иначе
2074       Обновляет Buffer операцией += с Value.ToString()
```

<a id="sym-1195891"></a>

## FTextStringHelper::IsComplexText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2078 · function

```
bool FTextStringHelper::IsComplexText(const TCHAR * Buffer)
```

AST · строки 2078–2095

```
2080 Операция — #define LOC_DEFINE_REGION
2081 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::InvTextMarker) || FTextHistory_Base::StaticShouldReadFromBuffer(Buffer) || FTextHistory_NamedFormat::StaticShouldReadFromBuffer(Buffer) || FTextHistory_OrderedFormat::StaticShouldReadFromBuffer(Buffer) || FTextHistory_ArgumentDataFormat::StaticShouldReadFromBuffer(Buffer) || FTextHistory_AsNumber::StaticShouldReadFromBuffer(Buffer) || FTextHistory_AsPercent::StaticShouldReadFromBuffer(Buffer) || FTextHistory_AsCurrency::StaticShouldReadFromBuffer(Buffer) || FTextHistory_AsDateTime::StaticShouldReadFromBuffer(Buffer) || FTextHistory_AsDate::StaticShouldReadFromBuffer(Buffer) || FTextHistory_AsTime::StaticShouldReadFromBuffer(Buffer) || FTextHistory_Transform::StaticShouldReadFromBuffer(Buffer) || FTextHistory_StringTableEntry::StaticShouldReadFromBuffer(Buffer)
2094 Операция — #undef LOC_DEFINE_REGION
```

<a id="sym-1195892"></a>

## FTextBuilder::Indent

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2097 · function

```
void FTextBuilder::Indent()
```

AST · строки 2097–2100

```
2099 Операция — ++IndentCount
```

<a id="sym-1195893"></a>

## FTextBuilder::Unindent

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2102 · function

```
void FTextBuilder::Unindent()
```

AST · строки 2102–2105

```
2104 Операция — --IndentCount
```

<a id="sym-1195894"></a>

## FTextBuilder::AppendLine

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2107 · function

```
void FTextBuilder::AppendLine()
```

AST · строки 2107–2110

```
2109 Вызывает BuildAndAppendLine(FText())
```

<a id="sym-1195895"></a>

## FTextBuilder::AppendLine

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2112 · function

```
void FTextBuilder::AppendLine(const FText & Text)
```

AST · строки 2112–2115

```
2114 Вызывает BuildAndAppendLine(CopyTemp(Text))
```

<a id="sym-1195896"></a>

## FTextBuilder::AppendLine

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2117 · function

```
void FTextBuilder::AppendLine(const FString & String)
```

AST · строки 2117–2120

```
2119 Вызывает BuildAndAppendLine(CopyTemp(String))
```

<a id="sym-1195897"></a>

## FTextBuilder::AppendLine

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2122 · function

```
void FTextBuilder::AppendLine(const FName & Name)
```

AST · строки 2122–2125

```
2124 Вызывает BuildAndAppendLine(Name.ToString())
```

<a id="sym-1195898"></a>

## FTextBuilder::AppendLineFormat

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2127 · function

```
void FTextBuilder::AppendLineFormat(const FTextFormat & Pattern,const FFormatNamedArguments & Arguments)
```

AST · строки 2127–2130

```
2129 Вызывает BuildAndAppendLine(FText::Format(Pattern, Arguments))
```

<a id="sym-1195899"></a>

## FTextBuilder::AppendLineFormat

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2132 · function

```
void FTextBuilder::AppendLineFormat(const FTextFormat & Pattern,const FFormatOrderedArguments & Arguments)
```

AST · строки 2132–2135

```
2134 Вызывает BuildAndAppendLine(FText::Format(Pattern, Arguments))
```

<a id="sym-1195900"></a>

## FTextBuilder::Clear

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2137 · function

```
void FTextBuilder::Clear()
```

Передаёт управление Lines.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2137–2140

```
2139 Вызывает Lines.Reset()
```

<a id="sym-1195901"></a>

## FTextBuilder::IsEmpty

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2142 · function

```
bool FTextBuilder::IsEmpty() const
```

AST · строки 2142–2145

```
2144 Возвращает Lines.Num() == 0
```

<a id="sym-1195902"></a>

## FTextBuilder::GetNumLines

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2147 · function

```
int32 FTextBuilder::GetNumLines() const
```

Возвращает результат Lines.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2147–2150

```
2149 Возвращает Lines.Num()
```

<a id="sym-1195903"></a>

## FTextBuilder::ToText

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2152 · function

```
FText FTextBuilder::ToText() const
```

AST · строки 2152–2155

```
2154 Возвращает FText::Join(FText::AsCultureInvariant(LINE_TERMINATOR), Lines)
```

<a id="sym-1195904"></a>

## FTextBuilder::BuildAndAppendLine

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2157 · function

```
void FTextBuilder::BuildAndAppendLine(FString && Data)
```

AST · строки 2157–2174

```
2159 Если (IndentCount <= 0)
2161   Вызывает Lines.Emplace(FText::AsCultureInvariant(MoveTemp(Data)))
2163 Иначе
2165   Объявляет — FString IndentedLine;
2166   Вызывает IndentedLine.Reserve((4 * IndentCount) + Data.Len())
2167   Цикл — for (int32 Index = 0; Index < IndentCount; ++Index)
2169     Обновляет IndentedLine операцией += с TEXT("    ")
2171   Обновляет IndentedLine операцией += с Data
2172   Вызывает Lines.Emplace(FText::AsCultureInvariant(MoveTemp(IndentedLine)))
```

<a id="sym-1195905"></a>

## FTextBuilder::BuildAndAppendLine

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2176 · function

```
void FTextBuilder::BuildAndAppendLine(FText && Data)
```

AST · строки 2176–2193

```
2178 Если (IndentCount <= 0)
2180   Вызывает Lines.Emplace(MoveTemp(Data))
2182 Иначе
2184   Объявляет — FString IndentedFmtPattern;
2185   Вызывает IndentedFmtPattern.Reserve((4 * IndentCount) + 3)
2186   Цикл — for (int32 Index = 0; Index < IndentCount; ++Index)
2188     Обновляет IndentedFmtPattern операцией += с TEXT("    ")
2190   Обновляет IndentedFmtPattern операцией += с TEXT("{0}")
2191   Вызывает Lines.Emplace(FText::Format(FText::AsCultureInvariant(MoveTemp(IndentedFmtPattern)), MoveTemp(Data)))
```

<a id="sym-1195906"></a>

## FTextChar::GetCodepoint

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2195 · function

```
UTF32CHAR FTextChar::GetCodepoint(const TCHAR * Buffer,int32 * OutNumTCHARInCodepoint)
```

AST · строки 2195–2225

```
2197 Операция — static_assert(sizeof(TCHAR) == 2 || sizeof(TCHAR) == 4, "Expected TCHAR to be UTF-16 or UTF-32");
2199 Если (!Buffer || !Buffer[0])
2201   Возвращает 0
2204 Объявляет — UTF32CHAR Codepoint = 0;
2206 Объявляет — const TCHAR NextChar = *(Buffer + 1);
2207 Если (NextChar && StringConv::IsHighSurrogate(*Buffer) && StringConv::IsLowSurrogate(NextChar))
2209   Записывает в Codepoint значение StringConv::EncodeSurrogate(*Buffer, NextChar)
2210   Если (OutNumTCHARInCodepoint)
2212     Записывает в *OutNumTCHARInCodepoint значение 2
2215 Иначе
2217   Записывает в Codepoint значение *Buffer
2218   Если (OutNumTCHARInCodepoint)
2220     Записывает в *OutNumTCHARInCodepoint значение 1
2224 Возвращает Codepoint
```

<a id="sym-1195907"></a>

## FTextChar::ConvertCodepointToString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2227 · function

```
bool FTextChar::ConvertCodepointToString(const UTF32CHAR Codepoint,FString & OutString)
```

AST · строки 2227–2231

```
2229 Вызывает OutString.Reset()
2230 Возвращает FTextChar::AppendCodepointToString(Codepoint, OutString)
```

<a id="sym-1195908"></a>

## FTextChar::AppendCodepointToString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2233 · function

```
bool FTextChar::AppendCodepointToString(const UTF32CHAR Codepoint,FString & OutString)
```

AST · строки 2233–2267

```
2235 Операция — static_assert(sizeof(TCHAR) == 2 || sizeof(TCHAR) == 4, "Expected TCHAR to be UTF-16 or UTF-32");
2237 Если (!StringConv::IsValidCodepoint(Codepoint))
2239   Возвращает false
2242 Если (StringConv::IsHighSurrogate(Codepoint) || StringConv::IsLowSurrogate(Codepoint))
2244   Возвращает false
2247 Если (StringConv::IsEncodedSurrogate(Codepoint))
2249   Объявляет — uint16 HighSurrogate = 0;
2250   Объявляет — uint16 LowSurrogate = 0;
2251   Вызывает StringConv::DecodeSurrogate(Codepoint, HighSurrogate, LowSurrogate)
2253   Вызывает OutString.AppendChar((TCHAR)HighSurrogate)
2254   Вызывает OutString.AppendChar((TCHAR)LowSurrogate)
2256 Иначе
2256   Если (Codepoint > ENCODED_SURROGATE_END_CODEPOINT)
2259     Возвращает false
2261   Иначе
2263     Вызывает OutString.AppendChar((TCHAR)Codepoint)
2266 Возвращает true
```

<a id="sym-1195909"></a>

## FUnicodeChar::CodepointToString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2269 · function

```
bool FUnicodeChar::CodepointToString(const uint32 InCodepoint,FString & OutString)
```

Возвращает результат FTextChar::ConvertCodepointToString с аргументами InCodepoint, OutString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2269–2272

```
2271 Возвращает FTextChar::ConvertCodepointToString(InCodepoint, OutString)
```

<a id="sym-1195910"></a>

## LexTryParseString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2274 · function

```
bool LexTryParseString(ETextGender & OutValue,const TCHAR * Buffer)
```

AST · строки 2274–2282

```
2276 Операция — #define ENUM_CASE_FROM_STRING(Enum) if (FCString::Stricmp(Buffer, TEXT(#Enum)) == 0) { OutValue = ETextGender::Enum; return true; }
2277 Вызывает ENUM_CASE_FROM_STRING(Masculine)
2278 Вызывает ENUM_CASE_FROM_STRING(Feminine)
2279 Вызывает ENUM_CASE_FROM_STRING(Neuter)
2280 Операция — #undef ENUM_CASE_FROM_STRING
2281 Возвращает false
```

<a id="sym-1195911"></a>

## LexFromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2284 · function

```
void LexFromString(ETextGender & OutValue,const TCHAR * Buffer)
```

AST · строки 2284–2288

```
2286 Записывает в OutValue значение ETextGender::Masculine
2287 Вызывает LexTryParseString(OutValue, Buffer)
```

<a id="sym-1195912"></a>

## LexToString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2290 · function

```
const TCHAR * LexToString(ETextGender InValue)
```

AST · строки 2290–2302

```
2292 Выбор ветви — switch (InValue)
2294   Операция — #define ENUM_CASE_TO_STRING(Enum) case ETextGender::Enum: return TEXT(#Enum)
2295   Вызывает ENUM_CASE_TO_STRING(Masculine)
2296   Вызывает ENUM_CASE_TO_STRING(Feminine)
2297   Вызывает ENUM_CASE_TO_STRING(Neuter)
2298   Операция — #undef ENUM_CASE_TO_STRING
2299   Ветка default
2300     Возвращает TEXT("<Unknown ETextGender>")
```

<a id="sym-1195913"></a>

## LexTryParseString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2304 · function

```
bool LexTryParseString(EDateTimeStyle::Type & OutValue,const TCHAR * Buffer)
```

AST · строки 2304–2315

```
2306 Операция — #define ENUM_CASE_FROM_STRING(Enum) if (FCString::Stricmp(Buffer, TEXT(#Enum)) == 0) { OutValue = EDateTimeStyle::Enum; return true; }
2307 Вызывает ENUM_CASE_FROM_STRING(Default)
2308 Вызывает ENUM_CASE_FROM_STRING(Short)
2309 Вызывает ENUM_CASE_FROM_STRING(Medium)
2310 Вызывает ENUM_CASE_FROM_STRING(Long)
2311 Вызывает ENUM_CASE_FROM_STRING(Full)
2312 Вызывает ENUM_CASE_FROM_STRING(Custom)
2313 Операция — #undef ENUM_CASE_FROM_STRING
2314 Возвращает false
```

<a id="sym-1195914"></a>

## LexFromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2317 · function

```
void LexFromString(EDateTimeStyle::Type & OutValue,const TCHAR * Buffer)
```

AST · строки 2317–2321

```
2319 Записывает в OutValue значение EDateTimeStyle::Default
2320 Вызывает LexTryParseString(OutValue, Buffer)
```

<a id="sym-1195915"></a>

## LexToString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2323 · function

```
const TCHAR * LexToString(EDateTimeStyle::Type InValue)
```

AST · строки 2323–2338

```
2325 Выбор ветви — switch (InValue)
2327   Операция — #define ENUM_CASE_TO_STRING(Enum) case EDateTimeStyle::Enum: return TEXT(#Enum)
2328   Вызывает ENUM_CASE_TO_STRING(Default)
2329   Вызывает ENUM_CASE_TO_STRING(Short)
2330   Вызывает ENUM_CASE_TO_STRING(Medium)
2331   Вызывает ENUM_CASE_TO_STRING(Long)
2332   Вызывает ENUM_CASE_TO_STRING(Full)
2333   Вызывает ENUM_CASE_TO_STRING(Custom)
2334   Операция — #undef ENUM_CASE_TO_STRING
2335   Ветка default
2336     Возвращает TEXT("<Unknown EDateTimeStyle>")
```

<a id="sym-1195916"></a>

## LexTryParseString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2340 · function

```
bool LexTryParseString(ERoundingMode & OutValue,const TCHAR * Buffer)
```

AST · строки 2340–2352

```
2342 Операция — #define ENUM_CASE_FROM_STRING(Enum) if (FCString::Stricmp(Buffer, TEXT(#Enum)) == 0) { OutValue = ERoundingMode::Enum; return true; }
2343 Вызывает ENUM_CASE_FROM_STRING(HalfToEven)
2344 Вызывает ENUM_CASE_FROM_STRING(HalfFromZero)
2345 Вызывает ENUM_CASE_FROM_STRING(HalfToZero)
2346 Вызывает ENUM_CASE_FROM_STRING(FromZero)
2347 Вызывает ENUM_CASE_FROM_STRING(ToZero)
2348 Вызывает ENUM_CASE_FROM_STRING(ToNegativeInfinity)
2349 Вызывает ENUM_CASE_FROM_STRING(ToPositiveInfinity)
2350 Операция — #undef ENUM_CASE_FROM_STRING
2351 Возвращает false
```

<a id="sym-1195917"></a>

## LexFromString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2354 · function

```
void LexFromString(ERoundingMode & OutValue,const TCHAR * Buffer)
```

AST · строки 2354–2358

```
2356 Записывает в OutValue значение ERoundingMode::HalfToEven
2357 Вызывает LexTryParseString(OutValue, Buffer)
```

<a id="sym-1195918"></a>

## LexToString

Source/Runtime/Core/Private/Internationalization/Text.cpp, строка 2360 · function

```
const TCHAR * LexToString(ERoundingMode InValue)
```

AST · строки 2360–2376

```
2362 Выбор ветви — switch (InValue)
2364   Операция — #define ENUM_CASE_TO_STRING(Enum) case ERoundingMode::Enum: return TEXT(#Enum)
2365   Вызывает ENUM_CASE_TO_STRING(HalfToEven)
2366   Вызывает ENUM_CASE_TO_STRING(HalfFromZero)
2367   Вызывает ENUM_CASE_TO_STRING(HalfToZero)
2368   Вызывает ENUM_CASE_TO_STRING(FromZero)
2369   Вызывает ENUM_CASE_TO_STRING(ToZero)
2370   Вызывает ENUM_CASE_TO_STRING(ToNegativeInfinity)
2371   Вызывает ENUM_CASE_TO_STRING(ToPositiveInfinity)
2372   Операция — #undef ENUM_CASE_TO_STRING
2373   Ветка default
2374     Возвращает TEXT("<Unknown ERoundingMode>")
```

<a id="sym-1195919"></a>

## FTextCache::Get

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 13 · function

```
FTextCache & FTextCache::Get()
```

Границы Ctags · строки 13–16

```
15 Возвращает TLazySingleton<FTextCache>::Get()
```

<a id="sym-1195920"></a>

## FTextCache::TearDown

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 18 · function

```
void FTextCache::TearDown()
```

AST · строки 18–21

```
20 Возвращает TLazySingleton<FTextCache>::TearDown()
```

<a id="sym-1195921"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 24 · function

```
FText FTextCache::FindOrCache(const TCHAR * InTextLiteral,const FTextId & InTextId,FStringView InDevNotes)
```

AST · строки 24–27

```
26 Возвращает FindOrCache(FStringView(InTextLiteral), InTextId, InDevNotes)
```

<a id="sym-1195922"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 29 · function

```
FText FTextCache::FindOrCache(const TCHAR * InTextLiteral,const FTextId & InTextId)
```

AST · строки 29–32

```
31 Возвращает FindOrCache(FStringView(InTextLiteral), InTextId)
```

<a id="sym-1195923"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 36 · function

```
FText FTextCache::FindOrCache(const FStringView InTextLiteral,const FTextId & InTextId,FStringView InDevNotes)
```

AST · строки 36–76

```
41 Вызывает LLM_SCOPE(ELLMTag::Localization)
45 Объявляет — FText Text;
46 Объявляет — bool bTextFound = false;
47 Вызывает CachedText.FindAndApply(InTextId, [&InTextLiteral, &Text, &bTextFound](const FText& FoundText) { const FString* FoundTextLiteral = FTextInspector::GetSourceString(FoundText); if (FoundTextLiteral && InTextLiteral.Equals(*FoundTextLiteral, ESearchCase::CaseSensitive)) { Text = FoundText; bTextFound = true; } } )
59 Если (bTextFound)
61   Возвращает Text
66 Ветка препроцессора — #if WITH_EDITORONLY_DATA
67   Объявляет — FText NewText = FText(FString(InTextLiteral), InTextId.GetNamespace(), InTextId.GetKey(), FString(InDevNotes), ETextFlag::Immutable);
68   Ветка препроцессора — #else
69     Объявляет — FText NewText = FText(FString(InTextLiteral), InTextId.GetNamespace(), InTextId.GetKey(), ETextFlag::Immutable);
73 Вызывает CachedText.Add(InTextId, NewText)
75 Возвращает NewText
```

<a id="sym-1195924"></a>

## FTextCache::FindOrCache::__anonc51e0c890102

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 49 · function

```
FTextCache::FindOrCache::__anonc51e0c890102(const FText& FoundText)
```

Лямбда AST · строки 49–56

```
48 Захват лямбды — [&InTextLiteral, &Text, &bTextFound]
50 Объявляет — const FString* FoundTextLiteral = FTextInspector::GetSourceString(FoundText);
51 Если (FoundTextLiteral && InTextLiteral.Equals(*FoundTextLiteral, ESearchCase::CaseSensitive))
53   Записывает в Text значение FoundText
54   Записывает в bTextFound значение true
```

<a id="sym-1195925"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 79 · function

```
FText FTextCache::FindOrCache(FString && InTextLiteral,const FTextId & InTextId,FStringView InDevNotes)
```

AST · строки 79–119

```
84 Вызывает LLM_SCOPE(ELLMTag::Localization)
88 Объявляет — FText Text;
89 Объявляет — bool bTextFound = false;
90 Вызывает CachedText.FindAndApply(InTextId, [&InTextLiteral, &Text, &bTextFound](const FText& FoundText) { const FString* FoundTextLiteral = FTextInspector::GetSourceString(FoundText); if (FoundTextLiteral && InTextLiteral.Equals(*FoundTextLiteral, ESearchCase::CaseSensitive)) { Text = FoundText; bTextFound = true; } } )
102 Если (bTextFound)
104   Возвращает Text
109 Ветка препроцессора — #if WITH_EDITORONLY_DATA
110   Объявляет — FText NewText = FText(FString(InTextLiteral), InTextId.GetNamespace(), InTextId.GetKey(), FString(InDevNotes), ETextFlag::Immutable);
111   Ветка препроцессора — #else
112     Объявляет — FText NewText = FText(FString(InTextLiteral), InTextId.GetNamespace(), InTextId.GetKey(), ETextFlag::Immutable);
116 Вызывает CachedText.Add(InTextId, NewText)
118 Возвращает NewText
```

<a id="sym-1195926"></a>

## FTextCache::FindOrCache::__anonc51e0c890202

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 92 · function

```
FTextCache::FindOrCache::__anonc51e0c890202(const FText& FoundText)
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — [&InTextLiteral, &Text, &bTextFound]
93 Объявляет — const FString* FoundTextLiteral = FTextInspector::GetSourceString(FoundText);
94 Если (FoundTextLiteral && InTextLiteral.Equals(*FoundTextLiteral, ESearchCase::CaseSensitive))
96   Записывает в Text значение FoundText
97   Записывает в bTextFound значение true
```

<a id="sym-1195927"></a>

## FTextCache::RemoveCache

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 121 · function

```
void FTextCache::RemoveCache(const FTextId & InTextId)
```

AST · строки 121–124

```
123 Возвращает RemoveCache(MakeArrayView(&InTextId, 1))
```

<a id="sym-1195928"></a>

## FTextCache::RemoveCache

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 126 · function

```
void FTextCache::RemoveCache(TArrayView<const FTextId> InTextIds)
```

AST · строки 126–132

```
128 Перебор — for (const FTextId& TextId : InTextIds)
130   Вызывает CachedText.Remove(TextId)
```

<a id="sym-1195929"></a>

## FTextCache::RemoveCache

Source/Runtime/Core/Private/Internationalization/TextCache.cpp, строка 134 · function

```
void FTextCache::RemoveCache(const TSet<FTextId> & InTextIds)
```

AST · строки 134–140

```
136 Перебор — for (const FTextId& TextId : InTextIds)
138   Вызывает CachedText.Remove(TextId)
```

<a id="sym-1195930"></a>

## FTextCache::Get

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 20 · prototype

```
FTextCache & FTextCache::Get()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195919)

Комментарий исходника

```
Get the singleton instance of the text cache.
```

<a id="sym-1195931"></a>

## FTextCache::TearDown

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 21 · prototype

```
void FTextCache::TearDown()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195920)

<a id="sym-1195932"></a>

## FTextCache::FTextCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 23 · prototype

```
FTextCache::FTextCache()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1195933"></a>

## FTextCache::FTextCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 26 · prototype

```
FTextCache::FTextCache(const FTextCache &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1195934"></a>

## FTextCache::operator =

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 27 · prototype

```
FTextCache & FTextCache::operator =(const FTextCache &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1195935"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 34 · prototype

```
FText FTextCache::FindOrCache(const TCHAR * InTextLiteral,const FTextId & InTextId,FStringView InDevNotes={})
```

[Разбор связанной реализации](symbols-1196.md#sym-1195921)

<a id="sym-1195936"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 35 · prototype

```
FText FTextCache::FindOrCache(FStringView InTextLiteral,const FTextId & InTextId,FStringView InDevNotes={})
```

[Разбор связанной реализации](symbols-1196.md#sym-1195923)

<a id="sym-1195937"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 36 · prototype

```
FText FTextCache::FindOrCache(FString && InTextLiteral,const FTextId & InTextId,FStringView InDevNotes={})
```

[Разбор связанной реализации](symbols-1196.md#sym-1195925)

<a id="sym-1195938"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 38 · prototype

```
FText FTextCache::FindOrCache(const TCHAR * InTextLiteral,const FTextId & InTextId)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195922)

<a id="sym-1195939"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 39 · prototype

```
FText FTextCache::FindOrCache(FStringView InTextLiteral,const FTextId & InTextId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1195940"></a>

## FTextCache::FindOrCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 40 · prototype

```
FText FTextCache::FindOrCache(FString && InTextLiteral,const FTextId & InTextId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1195941"></a>

## FTextCache::RemoveCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 46 · prototype

```
void FTextCache::RemoveCache(const FTextId & InTextId)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195927)

Комментарий исходника

```
Remove any cached entries for the given text IDs.
```

<a id="sym-1195942"></a>

## FTextCache::RemoveCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 47 · prototype

```
void FTextCache::RemoveCache(TArrayView<const FTextId> InTextIds)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195928)

<a id="sym-1195943"></a>

## FTextCache::RemoveCache

Source/Runtime/Core/Private/Internationalization/TextCache.h, строка 48 · prototype

```
void FTextCache::RemoveCache(const TSet<FTextId> & InTextIds)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195929)

<a id="sym-1195944"></a>

## ITextFormatArgumentModifier::ParseKeyValueArgs

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 17 · function

```
bool ITextFormatArgumentModifier::ParseKeyValueArgs(const FTextFormatString & InArgsString,TSortedMap<FTextFormatString,FTextFormatString> & OutArgKeyValues,const TCHAR InValueSeparator,const TCHAR InArgSeparator)
```

AST · строки 17–108

```
19 Объявляет — const TCHAR* BufferPtr = InArgsString.StringPtr;
20 Объявляет — const TCHAR* BufferEnd = InArgsString.StringPtr + InArgsString.StringLen;
22 Объявляет — auto SkipWhitespace = [&]() { while (BufferPtr < BufferEnd && FChar::IsWhitespace(*BufferPtr)) { ++BufferPtr; } };
30 Объявляет — auto ParseKey = [&]() -> FTextFormatString { const TCHAR* KeyStartPtr = BufferPtr; while (BufferPtr < BufferEnd && FChar::IsIdentifier(*BufferPtr) && *BufferPtr != InValueSeparator) { ++BufferPtr; } return FTextFormatString::MakeReference(KeyStartPtr, UE_PTRDIFF_TO_INT32(BufferPtr - KeyStartPtr)); };
40 Объявляет — auto ParseValue = [&]() -> FTextFormatString { if (*BufferPtr == TEXT('"')) { FString QuotedString; int32 NumCharsRead = 0; if (FParse::QuotedString(BufferPtr, QuotedString, &NumCharsRead)) { BufferPtr += NumCharsRead; return FTextFormatString(MoveTemp(QuotedString)); } } const TCHAR* ValueStartPtr = BufferPtr; while (BufferPtr < BufferEnd && *BufferPtr != InArgSeparator) { ++BufferPtr; } return FTextFormatString::MakeReference(ValueStartPtr, UE_PTRDIFF_TO_INT32(BufferPtr - ValueStartPtr)); };
62 Вызывает SkipWhitespace()
64 Цикл с условием — while (BufferPtr < BufferEnd)
67   Вызывает SkipWhitespace()
70   Объявляет — FTextFormatString Key = ParseKey();
71   Если (Key.StringLen == 0)
73     Возвращает false
77   Вызывает SkipWhitespace()
80   Если (BufferPtr < BufferEnd && *BufferPtr++ != InValueSeparator)
82     Возвращает false
86   Вызывает SkipWhitespace()
89   Объявляет — FTextFormatString Value = ParseValue();
90   Если (Value.StringLen == 0)
92     Возвращает false
96   Вызывает SkipWhitespace()
99   Если (BufferPtr < BufferEnd && *BufferPtr++ != InArgSeparator)
101     Возвращает false
104   Вызывает OutArgKeyValues.Add(MoveTemp(Key), MoveTemp(Value))
107 Возвращает true
```

<a id="sym-1195945"></a>

## ITextFormatArgumentModifier::ParseKeyValueArgs::__anond49966300102

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 23 · function

```
ITextFormatArgumentModifier::ParseKeyValueArgs::__anond49966300102()
```

Лямбда AST · строки 23–28

```
22 Захват лямбды — [&]
24 Цикл с условием — while (BufferPtr < BufferEnd && FChar::IsWhitespace(*BufferPtr))
26   Операция — ++BufferPtr
```

<a id="sym-1195946"></a>

## ITextFormatArgumentModifier::ParseKeyValueArgs::__anond49966300202

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 31 · function

```
FTextFormatString ITextFormatArgumentModifier::ParseKeyValueArgs::__anond49966300202()
```

Лямбда AST · строки 31–38

```
30 Захват лямбды — [&]
32 Объявляет — const TCHAR* KeyStartPtr = BufferPtr;
33 Цикл с условием — while (BufferPtr < BufferEnd && FChar::IsIdentifier(*BufferPtr) && *BufferPtr != InValueSeparator)
35   Операция — ++BufferPtr
37 Возвращает FTextFormatString::MakeReference(KeyStartPtr, UE_PTRDIFF_TO_INT32(BufferPtr - KeyStartPtr))
```

<a id="sym-1195947"></a>

## ITextFormatArgumentModifier::ParseKeyValueArgs::__anond49966300302

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 41 · function

```
FTextFormatString ITextFormatArgumentModifier::ParseKeyValueArgs::__anond49966300302()
```

Лямбда AST · строки 41–59

```
40 Захват лямбды — [&]
42 Если (*BufferPtr == TEXT('"'))
44   Объявляет — FString QuotedString;
45   Объявляет — int32 NumCharsRead = 0;
46   Если (FParse::QuotedString(BufferPtr, QuotedString, &NumCharsRead))
48     Обновляет BufferPtr операцией += с NumCharsRead
49     Возвращает FTextFormatString(MoveTemp(QuotedString))
53 Объявляет — const TCHAR* ValueStartPtr = BufferPtr;
54 Цикл с условием — while (BufferPtr < BufferEnd && *BufferPtr != InArgSeparator)
56   Операция — ++BufferPtr
58 Возвращает FTextFormatString::MakeReference(ValueStartPtr, UE_PTRDIFF_TO_INT32(BufferPtr - ValueStartPtr))
```

<a id="sym-1195948"></a>

## ITextFormatArgumentModifier::ParseValueArgs

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 110 · function

```
bool ITextFormatArgumentModifier::ParseValueArgs(const FTextFormatString & InArgsString,TArray<FTextFormatString> & OutArgValues,const TCHAR InArgSeparator)
```

AST · строки 110–172

```
112 Объявляет — const TCHAR* BufferPtr = InArgsString.StringPtr;
113 Объявляет — const TCHAR* BufferEnd = InArgsString.StringPtr + InArgsString.StringLen;
115 Объявляет — auto SkipWhitespace = [&]() { while (BufferPtr < BufferEnd && FChar::IsWhitespace(*BufferPtr)) { ++BufferPtr; } };
123 Объявляет — auto ParseValue = [&]() -> FTextFormatString { if (*BufferPtr == TEXT('"')) { FString QuotedString; int32 NumCharsRead = 0; if (FParse::QuotedString(BufferPtr, QuotedString, &NumCharsRead)) { BufferPtr += NumCharsRead; return QuotedString; } } const TCHAR* ValueStartPtr = BufferPtr; while (BufferPtr < BufferEnd && *BufferPtr != InArgSeparator) { ++BufferPtr; } return FTextFormatString::MakeReference(ValueStartPtr, UE_PTRDIFF_TO_INT32(BufferPtr - ValueStartPtr)); };
145 Вызывает SkipWhitespace()
147 Цикл с условием — while (BufferPtr < BufferEnd)
150   Вызывает SkipWhitespace()
153   Объявляет — FTextFormatString Value = ParseValue();
154   Если (Value.StringLen == 0)
156     Возвращает false
160   Вызывает SkipWhitespace()
163   Если (BufferPtr < BufferEnd && *BufferPtr++ != InArgSeparator)
165     Возвращает false
168   Вызывает OutArgValues.Add(MoveTemp(Value))
171 Возвращает true
```

<a id="sym-1195949"></a>

## ITextFormatArgumentModifier::ParseValueArgs::__anond49966300402

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 116 · function

```
ITextFormatArgumentModifier::ParseValueArgs::__anond49966300402()
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [&]
117 Цикл с условием — while (BufferPtr < BufferEnd && FChar::IsWhitespace(*BufferPtr))
119   Операция — ++BufferPtr
```

<a id="sym-1195950"></a>

## ITextFormatArgumentModifier::ParseValueArgs::__anond49966300502

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 124 · function

```
FTextFormatString ITextFormatArgumentModifier::ParseValueArgs::__anond49966300502()
```

Лямбда AST · строки 124–142

```
123 Захват лямбды — [&]
125 Если (*BufferPtr == TEXT('"'))
127   Объявляет — FString QuotedString;
128   Объявляет — int32 NumCharsRead = 0;
129   Если (FParse::QuotedString(BufferPtr, QuotedString, &NumCharsRead))
131     Обновляет BufferPtr операцией += с NumCharsRead
132     Возвращает QuotedString
136 Объявляет — const TCHAR* ValueStartPtr = BufferPtr;
137 Цикл с условием — while (BufferPtr < BufferEnd && *BufferPtr != InArgSeparator)
139   Операция — ++BufferPtr
141 Возвращает FTextFormatString::MakeReference(ValueStartPtr, UE_PTRDIFF_TO_INT32(BufferPtr - ValueStartPtr))
```

<a id="sym-1195951"></a>

## FTextFormatArgumentModifier_PluralForm::Create

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 175 · function

```
TSharedPtr<ITextFormatArgumentModifier> FTextFormatArgumentModifier_PluralForm::Create(const ETextPluralType InPluralType,const FTextFormatString & InArgsString,const FTextFormatPatternDefinitionConstRef & InPatternDef)
```

AST · строки 175–208

```
177 Объявляет — TSortedMap<FTextFormatString, FTextFormatString> ArgKeyValues;
178 Если (ParseKeyValueArgs(InArgsString, ArgKeyValues))
180   Объявляет — int32 LongestPluralFormStringLen = 0;
181   Объявляет — bool bDoPluralFormsUseFormatArgs = false;
184   Объявляет — TSortedMap<FTextFormatString, FTextFormat> PluralForms;
185   Вызывает PluralForms.Reserve(ArgKeyValues.Num())
186   Перебор — for (const auto& Pair : ArgKeyValues)
188     Объявляет — FTextFormat PluralForm = FTextFormat::FromString(FString::ConstructFromPtrSize(Pair.Value.StringPtr, Pair.Value.StringLen), InPatternDef);
189     Если (!PluralForm.IsValid())
191       Выходит из ближайшего цикла или switch — break;
194     Записывает в LongestPluralFormStringLen значение FMath::Max(LongestPluralFormStringLen, Pair.Value.StringLen)
195     Обновляет bDoPluralFormsUseFormatArgs операцией |= с PluralForm.GetExpressionType() == FTextFormat::EExpressionType::Complex
197     Вызывает PluralForms.Add(Pair.Key, MoveTemp(PluralForm))
201   Если (PluralForms.Num() == ArgKeyValues.Num())
203     Возвращает MakeShareable(new FTextFormatArgumentModifier_PluralForm(InPluralType, PluralForms, LongestPluralFormStringLen, bDoPluralFormsUseFormatArgs))
207 Возвращает nullptr
```

<a id="sym-1195952"></a>

## FTextFormatArgumentModifier_PluralForm::Validate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 210 · function

```
bool FTextFormatArgumentModifier_PluralForm::Validate(const FCultureRef & InCulture,TArray<FString> & OutValidationErrors) const
```

AST · строки 210–285

```
212 Объявляет — auto PluralTypeToString = [](const ETextPluralType InPluralType) -> const TCHAR* { return (InPluralType == ETextPluralType::Cardinal) ? TEXT("Cardinal") : TEXT("Ordinal"); };
219 Объявляет — auto PluralFormToString = [](const ETextPluralForm InPluralForm) -> const TCHAR* { switch (InPluralForm) { case ETextPluralForm::Zero: return TEXT("zero"); case ETextPluralForm::One: return TEXT("one"); case ETextPluralForm::Two: return TEXT("two"); case ETextPluralForm::Few: return TEXT("few"); case ETextPluralForm::Many: return TEXT("many"); default: return TEXT("other"); } };
238 Объявляет — bool bIsValid = true;
240 Объявляет — const TArray<ETextPluralForm> ValidPluralForms = InCulture->GetValidPluralForms(PluralType);
241 Если (ValidPluralForms.Num() == 1)
243   Записывает в bIsValid значение false
244   Вызывает OutValidationErrors.Add(FString::Printf(TEXT("%s plural form argument modifier is redundant as this culture only has a single plural form"), PluralTypeToString(PluralType)))
245   Если (CompiledPluralForms[(int32)ETextPluralForm::Other].GetSourceString().IsEmpty())
247     Вызывает OutValidationErrors.Add(FString::Printf(TEXT("%s plural form argument modifier is missing a required plural form for '%s'"), PluralTypeToString(PluralType), PluralFormToString(ETextPluralForm::Other)))
250 Иначе
252   Цикл — for (int32 CompiledPluralFormIndex = 0; CompiledPluralFormIndex < (int32)ETextPluralForm::Count; ++CompiledPluralFormIndex)
254     Объявляет — const ETextPluralForm CompiledPluralFormType = (ETextPluralForm)CompiledPluralFormIndex;
255     Объявляет — const FTextFormat& CompiledPluralForm = CompiledPluralForms[CompiledPluralFormIndex];
256     Объявляет — const bool bPluralFormRequired = ValidPluralForms.Contains(CompiledPluralFormType);
258     Если (CompiledPluralForm.GetSourceString().IsEmpty())
261       Если (bPluralFormRequired)
263         Записывает в bIsValid значение false
264         Вызывает OutValidationErrors.Add(FString::Printf(TEXT("%s plural form argument modifier is missing a required plural form for '%s'"), PluralTypeToString(PluralType), PluralFormToString(CompiledPluralFormType)))
267     Иначе
270       Если (!bPluralFormRequired)
272         Записывает в bIsValid значение false
273         Вызывает OutValidationErrors.Add(FString::Printf(TEXT("%s plural form argument modifier has an unused plural form for '%s'"), PluralTypeToString(PluralType), PluralFormToString(CompiledPluralFormType)))
279 Перебор — for (const FTextFormat& CompiledPluralForm : CompiledPluralForms)
281   Обновляет bIsValid операцией &= с CompiledPluralForm.ValidatePattern(InCulture, OutValidationErrors)
284 Возвращает bIsValid
```

<a id="sym-1195953"></a>

## FTextFormatArgumentModifier_PluralForm::Validate::__anond49966300602

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 213 · function

```
const TCHAR * FTextFormatArgumentModifier_PluralForm::Validate::__anond49966300602(const ETextPluralType InPluralType)
```

Лямбда AST · строки 213–217

```
212 Захват лямбды — []
214 Возвращает (InPluralType == ETextPluralType::Cardinal) ? TEXT("Cardinal") : TEXT("Ordinal")
```

<a id="sym-1195954"></a>

## FTextFormatArgumentModifier_PluralForm::Validate::__anond49966300702

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 220 · function

```
const TCHAR * FTextFormatArgumentModifier_PluralForm::Validate::__anond49966300702(const ETextPluralForm InPluralForm)
```

Лямбда AST · строки 220–236

```
219 Захват лямбды — []
221 Выбор ветви — switch (InPluralForm)
223   Ветка ETextPluralForm::Zero
224     Возвращает TEXT("zero")
225   Ветка ETextPluralForm::One
226     Возвращает TEXT("one")
227   Ветка ETextPluralForm::Two
228     Возвращает TEXT("two")
229   Ветка ETextPluralForm::Few
230     Возвращает TEXT("few")
231   Ветка ETextPluralForm::Many
232     Возвращает TEXT("many")
233   Ветка default
234     Возвращает TEXT("other")
```

<a id="sym-1195955"></a>

## FTextFormatArgumentModifier_PluralForm::Evaluate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 287 · function

```
void FTextFormatArgumentModifier_PluralForm::Evaluate(const FFormatArgumentValue & InValue,const FPrivateTextFormatArguments & InFormatArgs,FString & OutResult) const
```

AST · строки 287–332

```
289 Объявляет — FInternationalization& I18N = FInternationalization::Get();
290 Объявляет — const FCulture& Culture = *I18N.GetCurrentLanguage();
292 Объявляет — auto TryGetPluralFormForArgument = [this, &Culture](const FFormatArgumentValue& InArgValue, const int32 InArgValueMultiplier, ETextPluralForm& OutArgValuePluralForm) -> bool { switch (InArgValue.GetType()) { case EFormatArgumentType::Int: OutArgValuePluralForm = Culture.GetPluralForm(InArgValue.GetIntValue() * static_cast<int64>(InArgValueMultiplier), PluralType); return true; case EFormatArgumentType::UInt: OutArgValuePluralForm = Culture.GetPluralForm(InArgValue.GetUIntValue() * static_cast<uint64>(InArgValueMultiplier), PluralType); return true; case EFormatArgumentType::Float: OutArgValuePluralForm = Culture.GetPluralForm(InArgValue.GetFloatValue() * static_cast<float>(InArgValueMultiplier), PluralType); return true; case EFormatArgumentType::Double: OutArgValuePluralForm = Culture.GetPluralForm(InArgValue.GetDoubleValue() * static_cast<double>(InArgValueMultiplier), PluralType); return true; default: break; } return false; };
314 Объявляет — ETextPluralForm ValuePluralForm = ETextPluralForm::Other;
315 Если (!TryGetPluralFormForArgument(InValue, 1, ValuePluralForm) && InValue.GetType() == EFormatArgumentType::Text)
317   Объявляет — const FText TextValue = InValue.GetTextValue();
320   Объявляет — FHistoricTextNumericData TextValueNumericData;
321   Если (FTextInspector::GetHistoricNumericData(TextValue, TextValueNumericData))
323     Вызывает TryGetPluralFormForArgument( TextValueNumericData.SourceValue, TextValueNumericData.FormatType == FHistoricTextNumericData::EType::AsPercent ? 100 : 1, ValuePluralForm )
331 Обновляет OutResult операцией += с FTextFormatter::Format(CompiledPluralForms[(int32)ValuePluralForm], InFormatArgs)
```

<a id="sym-1195956"></a>

## FTextFormatArgumentModifier_PluralForm::Evaluate::__anond49966300802

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 293 · function

```
bool FTextFormatArgumentModifier_PluralForm::Evaluate::__anond49966300802(const FFormatArgumentValue& InArgValue, const int32 InArgValueMultiplier, ETextPluralForm& OutArgValuePluralForm)
```

Лямбда AST · строки 293–312

```
292 Захват лямбды — [this, &Culture]
294 Выбор ветви — switch (InArgValue.GetType())
296   Ветка EFormatArgumentType::Int
297     Записывает в OutArgValuePluralForm значение Culture.GetPluralForm(InArgValue.GetIntValue() * static_cast<int64>(InArgValueMultiplier), PluralType)
298     Возвращает true
299   Ветка EFormatArgumentType::UInt
300     Записывает в OutArgValuePluralForm значение Culture.GetPluralForm(InArgValue.GetUIntValue() * static_cast<uint64>(InArgValueMultiplier), PluralType)
301     Возвращает true
302   Ветка EFormatArgumentType::Float
303     Записывает в OutArgValuePluralForm значение Culture.GetPluralForm(InArgValue.GetFloatValue() * static_cast<float>(InArgValueMultiplier), PluralType)
304     Возвращает true
305   Ветка EFormatArgumentType::Double
306     Записывает в OutArgValuePluralForm значение Culture.GetPluralForm(InArgValue.GetDoubleValue() * static_cast<double>(InArgValueMultiplier), PluralType)
307     Возвращает true
308   Ветка default
309     Выходит из ближайшего цикла или switch — break;
311 Возвращает false
```

<a id="sym-1195957"></a>

## FTextFormatArgumentModifier_PluralForm::GetFormatArgumentNames

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 334 · function

```
void FTextFormatArgumentModifier_PluralForm::GetFormatArgumentNames(TArray<FString> & OutArgumentNames) const
```

AST · строки 334–342

```
336 Вызывает CompiledPluralForms[(int32)ETextPluralForm::Zero].GetFormatArgumentNames(OutArgumentNames)
337 Вызывает CompiledPluralForms[(int32)ETextPluralForm::One].GetFormatArgumentNames(OutArgumentNames)
338 Вызывает CompiledPluralForms[(int32)ETextPluralForm::Two].GetFormatArgumentNames(OutArgumentNames)
339 Вызывает CompiledPluralForms[(int32)ETextPluralForm::Few].GetFormatArgumentNames(OutArgumentNames)
340 Вызывает CompiledPluralForms[(int32)ETextPluralForm::Many].GetFormatArgumentNames(OutArgumentNames)
341 Вызывает CompiledPluralForms[(int32)ETextPluralForm::Other].GetFormatArgumentNames(OutArgumentNames)
```

<a id="sym-1195958"></a>

## FTextFormatArgumentModifier_PluralForm::EstimateLength

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 344 · function

```
void FTextFormatArgumentModifier_PluralForm::EstimateLength(int32 & OutLength,bool & OutUsesFormatArgs) const
```

AST · строки 344–348

```
346 Записывает в OutLength значение LongestPluralFormStringLen
347 Записывает в OutUsesFormatArgs значение bDoPluralFormsUseFormatArgs
```

<a id="sym-1195959"></a>

## FTextFormatArgumentModifier_PluralForm::FTextFormatArgumentModifier_PluralForm

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 350 · function

```
FTextFormatArgumentModifier_PluralForm::FTextFormatArgumentModifier_PluralForm(const ETextPluralType InPluralType,const TSortedMap<FTextFormatString,FTextFormat> & InPluralForms,const int32 InLongestPluralFormStringLen,const bool InDoPluralFormsUseFormatArgs)
```

AST · строки 350–368

```
351 Инициализирует — : PluralType(InPluralType) , LongestPluralFormStringLen(InLongestPluralFormStringLen) , bDoPluralFormsUseFormatArgs(InDoPluralFormsUseFormatArgs)
355 Объявляет — static const FTextFormatString ZeroString = FTextFormatString::MakeReference(TEXT("zero"));
356 Объявляет — static const FTextFormatString OneString = FTextFormatString::MakeReference(TEXT("one"));
357 Объявляет — static const FTextFormatString TwoString = FTextFormatString::MakeReference(TEXT("two"));
358 Объявляет — static const FTextFormatString FewString = FTextFormatString::MakeReference(TEXT("few"));
359 Объявляет — static const FTextFormatString ManyString = FTextFormatString::MakeReference(TEXT("many"));
360 Объявляет — static const FTextFormatString OtherString = FTextFormatString::MakeReference(TEXT("other"));
362 Записывает в CompiledPluralForms[(int32)ETextPluralForm::Zero] значение InPluralForms.FindRef(ZeroString)
363 Записывает в CompiledPluralForms[(int32)ETextPluralForm::One] значение InPluralForms.FindRef(OneString)
364 Записывает в CompiledPluralForms[(int32)ETextPluralForm::Two] значение InPluralForms.FindRef(TwoString)
365 Записывает в CompiledPluralForms[(int32)ETextPluralForm::Few] значение InPluralForms.FindRef(FewString)
366 Записывает в CompiledPluralForms[(int32)ETextPluralForm::Many] значение InPluralForms.FindRef(ManyString)
367 Записывает в CompiledPluralForms[(int32)ETextPluralForm::Other] значение InPluralForms.FindRef(OtherString)
```

<a id="sym-1195960"></a>

## FTextFormatArgumentModifier_GenderForm::Create

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 371 · function

```
TSharedPtr<ITextFormatArgumentModifier> FTextFormatArgumentModifier_GenderForm::Create(const FTextFormatString & InArgsString,const FTextFormatPatternDefinitionConstRef & InPatternDef)
```

AST · строки 371–403

```
373 Объявляет — TArray<FTextFormatString> ArgValues;
374 Если (ParseValueArgs(InArgsString, ArgValues) && (ArgValues.Num() == 2 || ArgValues.Num() == 3))
377   Объявляет — FTextFormat MasculineForm = FTextFormat::FromString(FString::ConstructFromPtrSize(ArgValues[0].StringPtr, ArgValues[0].StringLen), InPatternDef);
378   Объявляет — FTextFormat FeminineForm = FTextFormat::FromString(FString::ConstructFromPtrSize(ArgValues[1].StringPtr, ArgValues[1].StringLen), InPatternDef);
379   Объявляет — FTextFormat NeuterForm;
380   Если (ArgValues.Num() == 3)
382     Записывает в NeuterForm значение FTextFormat::FromString(FString::ConstructFromPtrSize(ArgValues[2].StringPtr, ArgValues[2].StringLen), InPatternDef)
386   Если (MasculineForm.IsValid() && FeminineForm.IsValid())
388     Объявляет — int32 LongestGenderFormStringLen = FMath::Max(ArgValues[0].StringLen, ArgValues[1].StringLen);
389     Если (ArgValues.Num() == 3)
391       Записывает в LongestGenderFormStringLen значение FMath::Max(LongestGenderFormStringLen, ArgValues[2].StringLen)
394     Объявляет — const bool bDoGenderFormsUseFormatArgs = MasculineForm.GetExpressionType() == FTextFormat::EExpressionType::Complex || FeminineForm.GetExpressionType() == FTextFormat::EExpressionType::Complex || NeuterForm.GetExpressionType() == FTextFormat::EExpressionType::Complex;
398     Возвращает MakeShareable(new FTextFormatArgumentModifier_GenderForm(MoveTemp(MasculineForm), MoveTemp(FeminineForm), MoveTemp(NeuterForm), LongestGenderFormStringLen, bDoGenderFormsUseFormatArgs))
402 Возвращает nullptr
```

<a id="sym-1195961"></a>

## FTextFormatArgumentModifier_GenderForm::Validate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 405 · function

```
bool FTextFormatArgumentModifier_GenderForm::Validate(const FCultureRef & InCulture,TArray<FString> & OutValidationErrors) const
```

AST · строки 405–414

```
407 Объявляет — bool bIsValid = true;
409 Обновляет bIsValid операцией &= с MasculineForm.ValidatePattern(InCulture, OutValidationErrors)
410 Обновляет bIsValid операцией &= с FeminineForm.ValidatePattern(InCulture, OutValidationErrors)
411 Обновляет bIsValid операцией &= с NeuterForm.ValidatePattern(InCulture, OutValidationErrors)
413 Возвращает bIsValid
```

<a id="sym-1195962"></a>

## FTextFormatArgumentModifier_GenderForm::Evaluate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 416 · function

```
void FTextFormatArgumentModifier_GenderForm::Evaluate(const FFormatArgumentValue & InValue,const FPrivateTextFormatArguments & InFormatArgs,FString & OutResult) const
```

AST · строки 416–435

```
418 Если (InValue.GetType() == EFormatArgumentType::Gender)
420   Выбор ветви — switch (InValue.GetGenderValue())
422     Ветка ETextGender::Masculine
423       Обновляет OutResult операцией += с FTextFormatter::Format(MasculineForm, InFormatArgs)
424       Выходит из ближайшего цикла или switch — break;
425     Ветка ETextGender::Feminine
426       Обновляет OutResult операцией += с FTextFormatter::Format(FeminineForm, InFormatArgs)
427       Выходит из ближайшего цикла или switch — break;
428     Ветка ETextGender::Neuter
429       Обновляет OutResult операцией += с FTextFormatter::Format(NeuterForm, InFormatArgs)
430       Выходит из ближайшего цикла или switch — break;
431     Ветка default
432       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195963"></a>

## FTextFormatArgumentModifier_GenderForm::GetFormatArgumentNames

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 437 · function

```
void FTextFormatArgumentModifier_GenderForm::GetFormatArgumentNames(TArray<FString> & OutArgumentNames) const
```

AST · строки 437–442

```
439 Вызывает MasculineForm.GetFormatArgumentNames(OutArgumentNames)
440 Вызывает FeminineForm.GetFormatArgumentNames(OutArgumentNames)
441 Вызывает NeuterForm.GetFormatArgumentNames(OutArgumentNames)
```

<a id="sym-1195964"></a>

## FTextFormatArgumentModifier_GenderForm::EstimateLength

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 444 · function

```
void FTextFormatArgumentModifier_GenderForm::EstimateLength(int32 & OutLength,bool & OutUsesFormatArgs) const
```

AST · строки 444–448

```
446 Записывает в OutLength значение LongestGenderFormStringLen
447 Записывает в OutUsesFormatArgs значение bDoGenderFormsUseFormatArgs
```

<a id="sym-1195965"></a>

## FTextFormatArgumentModifier_GenderForm::FTextFormatArgumentModifier_GenderForm

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 450 · function

```
FTextFormatArgumentModifier_GenderForm::FTextFormatArgumentModifier_GenderForm(FTextFormat && InMasculineForm,FTextFormat && InFeminineForm,FTextFormat && InNeuterForm,const int32 InLongestGenderFormStringLen,const bool InDoGenderFormsUseFormatArgs)
```

AST · строки 450–457

```
451 Инициализирует — : LongestGenderFormStringLen(InLongestGenderFormStringLen) , bDoGenderFormsUseFormatArgs(InDoGenderFormsUseFormatArgs) , MasculineForm(MoveTemp(InMasculineForm)) , FeminineForm(MoveTemp(InFeminineForm)) , NeuterForm(MoveTemp(InNeuterForm))
456 Пустое тело функции.
```

<a id="sym-1195966"></a>

## FTextFormatArgumentModifier_HangulPostPositions::Create

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 460 · function

```
TSharedPtr<ITextFormatArgumentModifier> FTextFormatArgumentModifier_HangulPostPositions::Create(const FTextFormatString & InArgsString)
```

AST · строки 460–469

```
462 Объявляет — TArray<FTextFormatString> ArgValues;
463 Если (ParseValueArgs(InArgsString, ArgValues) && ArgValues.Num() == 2)
465   Возвращает MakeShareable(new FTextFormatArgumentModifier_HangulPostPositions(MoveTemp(ArgValues[0]), MoveTemp(ArgValues[1])))
468 Возвращает nullptr
```

<a id="sym-1195967"></a>

## FTextFormatArgumentModifier_HangulPostPositions::Validate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 471 · function

```
bool FTextFormatArgumentModifier_HangulPostPositions::Validate(const FCultureRef & InCulture,TArray<FString> & OutValidationErrors) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 471–474

```
473 Возвращает true
```

<a id="sym-1195968"></a>

## FTextFormatArgumentModifier_HangulPostPositions::Evaluate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 476 · function

```
void FTextFormatArgumentModifier_HangulPostPositions::Evaluate(const FFormatArgumentValue & InValue,const FPrivateTextFormatArguments & InFormatArgs,FString & OutResult) const
```

AST · строки 476–511

```
478 Объявляет — const int32 ArgStartPos = OutResult.Len();
479 Вызывает FTextFormatter::ArgumentValueToFormattedString(InValue, InFormatArgs, OutResult)
480 Объявляет — const int32 ArgEndPos = OutResult.Len();
482 Если (ArgStartPos != ArgEndPos)
484   Объявляет — const TCHAR LastArgChar = OutResult[ArgEndPos - 1];
487   Если ((LastArgChar >= 0xAC00 && LastArgChar <= 0xD7A3) || (LastArgChar >= TEXT('0') && LastArgChar <= TEXT('9')))
489     Объявляет — bool bIsConsonant = ((LastArgChar - 0xAC00) % 28 != 0) || LastArgChar == TEXT('0') || LastArgChar == TEXT('1') || LastArgChar == TEXT('3') || LastArgChar == TEXT('6') || LastArgChar == TEXT('7') || LastArgChar == TEXT('8');
490     Если (bIsConsonant && SuffixMode == ESuffixMode::ConsonantNotRieulOrVowel)
493       Объявляет — const bool bIsRieul = ((LastArgChar - 0xAC00) % 28 == 8) || LastArgChar == TEXT('1') || LastArgChar == TEXT('7') || LastArgChar == TEXT('8');
494       Если (bIsRieul)
496         Записывает в bIsConsonant значение false
501     Если (bIsConsonant)
503       Вызывает OutResult.AppendChars(ConsonantSuffix.StringPtr, ConsonantSuffix.StringLen)
505     Иначе
507       Вызывает OutResult.AppendChars(VowelSuffix.StringPtr, VowelSuffix.StringLen)
```

<a id="sym-1195969"></a>

## FTextFormatArgumentModifier_HangulPostPositions::GetFormatArgumentNames

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 513 · function

```
void FTextFormatArgumentModifier_HangulPostPositions::GetFormatArgumentNames(TArray<FString> & OutArgumentNames) const
```

AST · строки 513–515

```
514 Пустое тело функции.
```

<a id="sym-1195970"></a>

## FTextFormatArgumentModifier_HangulPostPositions::EstimateLength

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 517 · function

```
void FTextFormatArgumentModifier_HangulPostPositions::EstimateLength(int32 & OutLength,bool & OutUsesFormatArgs) const
```

AST · строки 517–521

```
519 Записывает в OutLength значение 2
520 Записывает в OutUsesFormatArgs значение false
```

<a id="sym-1195971"></a>

## FTextFormatArgumentModifier_HangulPostPositions::FTextFormatArgumentModifier_HangulPostPositions

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.cpp, строка 523 · function

```
FTextFormatArgumentModifier_HangulPostPositions::FTextFormatArgumentModifier_HangulPostPositions(FTextFormatString && InConsonantSuffix,FTextFormatString && InVowelSuffix)
```

AST · строки 523–533

```
524 Инициализирует — : ConsonantSuffix(MoveTemp(InConsonantSuffix)) , VowelSuffix(MoveTemp(InVowelSuffix)) , SuffixMode(ESuffixMode::ConsonantOrVowel)
529 Если (ConsonantSuffix.StringLen == 2 && VowelSuffix.StringLen == 1 && FCString::Strncmp(ConsonantSuffix.StringPtr, TEXT("\uC73C\uB85C"), 2) == 0 && FCString::Strncmp(VowelSuffix.StringPtr, TEXT("\uB85C"), 1) == 0)
531   Записывает в SuffixMode значение ESuffixMode::ConsonantNotRieulOrVowel
```

<a id="sym-1195972"></a>

## FTextFormatArgumentModifier_PluralForm::Create

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 25 · prototype

```
TSharedPtr<ITextFormatArgumentModifier> FTextFormatArgumentModifier_PluralForm::Create(const ETextPluralType InPluralType,const FTextFormatString & InArgsString,const FTextFormatPatternDefinitionConstRef & InPatternDef)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195951)

<a id="sym-1195973"></a>

## FTextFormatArgumentModifier_PluralForm::Validate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 27 · prototype

```
bool FTextFormatArgumentModifier_PluralForm::Validate(const FCultureRef & InCulture,TArray<FString> & OutValidationErrors) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195952)

<a id="sym-1195974"></a>

## FTextFormatArgumentModifier_PluralForm::Evaluate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 29 · prototype

```
void FTextFormatArgumentModifier_PluralForm::Evaluate(const FFormatArgumentValue & InValue,const FPrivateTextFormatArguments & InFormatArgs,FString & OutResult) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195955)

<a id="sym-1195975"></a>

## FTextFormatArgumentModifier_PluralForm::GetFormatArgumentNames

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 31 · prototype

```
void FTextFormatArgumentModifier_PluralForm::GetFormatArgumentNames(TArray<FString> & OutArgumentNames) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195957)

<a id="sym-1195976"></a>

## FTextFormatArgumentModifier_PluralForm::EstimateLength

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 33 · prototype

```
void FTextFormatArgumentModifier_PluralForm::EstimateLength(int32 & OutLength,bool & OutUsesFormatArgs) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195958)

<a id="sym-1195977"></a>

## FTextFormatArgumentModifier_PluralForm::FTextFormatArgumentModifier_PluralForm

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 36 · prototype

```
FTextFormatArgumentModifier_PluralForm::FTextFormatArgumentModifier_PluralForm(const ETextPluralType InPluralType,const TSortedMap<FTextFormatString,FTextFormat> & InPluralForms,const int32 InLongestPluralFormStringLen,const bool InDoPluralFormsUseFormatArgs)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195959)

<a id="sym-1195978"></a>

## FTextFormatArgumentModifier_GenderForm::Create

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 52 · prototype

```
TSharedPtr<ITextFormatArgumentModifier> FTextFormatArgumentModifier_GenderForm::Create(const FTextFormatString & InArgsString,const FTextFormatPatternDefinitionConstRef & InPatternDef)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195960)

<a id="sym-1195979"></a>

## FTextFormatArgumentModifier_GenderForm::Validate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 54 · prototype

```
bool FTextFormatArgumentModifier_GenderForm::Validate(const FCultureRef & InCulture,TArray<FString> & OutValidationErrors) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195961)

<a id="sym-1195980"></a>

## FTextFormatArgumentModifier_GenderForm::Evaluate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 56 · prototype

```
void FTextFormatArgumentModifier_GenderForm::Evaluate(const FFormatArgumentValue & InValue,const FPrivateTextFormatArguments & InFormatArgs,FString & OutResult) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195962)

<a id="sym-1195981"></a>

## FTextFormatArgumentModifier_GenderForm::GetFormatArgumentNames

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 58 · prototype

```
void FTextFormatArgumentModifier_GenderForm::GetFormatArgumentNames(TArray<FString> & OutArgumentNames) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195963)

<a id="sym-1195982"></a>

## FTextFormatArgumentModifier_GenderForm::EstimateLength

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 60 · prototype

```
void FTextFormatArgumentModifier_GenderForm::EstimateLength(int32 & OutLength,bool & OutUsesFormatArgs) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195964)

<a id="sym-1195983"></a>

## FTextFormatArgumentModifier_GenderForm::FTextFormatArgumentModifier_GenderForm

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 63 · prototype

```
FTextFormatArgumentModifier_GenderForm::FTextFormatArgumentModifier_GenderForm(FTextFormat && InMasculineForm,FTextFormat && InFeminineForm,FTextFormat && InNeuterForm,const int32 InLongestGenderFormStringLen,const bool InDoGenderFormsUseFormatArgs)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195965)

<a id="sym-1195984"></a>

## FTextFormatArgumentModifier_HangulPostPositions::Create

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 79 · prototype

```
TSharedPtr<ITextFormatArgumentModifier> FTextFormatArgumentModifier_HangulPostPositions::Create(const FTextFormatString & InArgsString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195966)

<a id="sym-1195985"></a>

## FTextFormatArgumentModifier_HangulPostPositions::Validate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 81 · prototype

```
bool FTextFormatArgumentModifier_HangulPostPositions::Validate(const FCultureRef & InCulture,TArray<FString> & OutValidationErrors) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195967)

<a id="sym-1195986"></a>

## FTextFormatArgumentModifier_HangulPostPositions::Evaluate

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 83 · prototype

```
void FTextFormatArgumentModifier_HangulPostPositions::Evaluate(const FFormatArgumentValue & InValue,const FPrivateTextFormatArguments & InFormatArgs,FString & OutResult) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195968)

<a id="sym-1195987"></a>

## FTextFormatArgumentModifier_HangulPostPositions::GetFormatArgumentNames

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 85 · prototype

```
void FTextFormatArgumentModifier_HangulPostPositions::GetFormatArgumentNames(TArray<FString> & OutArgumentNames) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195969)

<a id="sym-1195988"></a>

## FTextFormatArgumentModifier_HangulPostPositions::EstimateLength

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 87 · prototype

```
void FTextFormatArgumentModifier_HangulPostPositions::EstimateLength(int32 & OutLength,bool & OutUsesFormatArgs) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195970)

<a id="sym-1195989"></a>

## FTextFormatArgumentModifier_HangulPostPositions::FTextFormatArgumentModifier_HangulPostPositions

Source/Runtime/Core/Private/Internationalization/TextFormatArgumentModifier.h, строка 99 · prototype

```
FTextFormatArgumentModifier_HangulPostPositions::FTextFormatArgumentModifier_HangulPostPositions(FTextFormatString && InConsonantSuffix,FTextFormatString && InVowelSuffix)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195971)

<a id="sym-1195990"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextFormatter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1195991"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(LogTextFormatter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1195992"></a>

## TextFormatTokens::FStringLiteral::FStringLiteral

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 46 · function

```
TextFormatTokens::FStringLiteral::FStringLiteral(const FStringToken & InString)
```

AST · строки 46–50

```
47 Инициализирует — : StringStartPos(InString.GetTokenStartPos()) , StringLen(UE_PTRDIFF_TO_INT32(InString.GetTokenEndPos() - InString.GetTokenStartPos()))
49 Пустое тело функции.
```

<a id="sym-1195993"></a>

## TextFormatTokens::FArgumentTokenSpecifier::FArgumentTokenSpecifier

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 62 · function

```
TextFormatTokens::FArgumentTokenSpecifier::FArgumentTokenSpecifier(const FStringToken & InArgument)
```

AST · строки 62–86

```
63 Инициализирует — : ArgumentNameStartPos(InArgument.GetTokenStartPos()) , ArgumentNameLen(UE_PTRDIFF_TO_INT32(InArgument.GetTokenEndPos() - InArgument.GetTokenStartPos())) , ArgumentIndex(INDEX_NONE)
67 Если (ArgumentNameLen > 0)
69   Записывает в ArgumentIndex значение 0
70   Цикл — for (int32 NameOffset = 0; NameOffset < ArgumentNameLen; ++NameOffset)
72     Объявляет — const TCHAR C = *(ArgumentNameStartPos + NameOffset);
74     Если (C >= '0' && C <= '9')
76       Обновляет ArgumentIndex операцией *= с 10
77       Обновляет ArgumentIndex операцией += с C - '0'
79     Иначе
81       Записывает в ArgumentIndex значение INDEX_NONE
82       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1195994"></a>

## TextFormatTokens::FArgumentModifierTokenSpecifier::FArgumentModifierTokenSpecifier

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 101 · function

```
TextFormatTokens::FArgumentModifierTokenSpecifier::FArgumentModifierTokenSpecifier(const FStringToken & InModifierPatternWithPipe,TSharedRef<ITextFormatArgumentModifier> InTextFormatArgumentModifier)
```

AST · строки 101–106

```
102 Инициализирует — : ModifierPatternStartPos(InModifierPatternWithPipe.GetTokenStartPos() + 1) // We don't want to store the pipe , ModifierPatternLen(UE_PTRDIFF_TO_INT32(InModifierPatternWithPipe.GetTokenEndPos() - InModifierPatternWithPipe.GetTokenStartPos() - 1)) , TextFormatArgumentModifier(MoveTemp(InTextFormatArgumentModifier))
105 Пустое тело функции.
```

<a id="sym-1195995"></a>

## TextFormatTokens::FEscapedCharacter::FEscapedCharacter

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 121 · function

```
TextFormatTokens::FEscapedCharacter::FEscapedCharacter(TCHAR InChar)
```

AST · строки 121–124

```
122 Инициализирует — : Character(InChar)
123 Пустое тело функции.
```

<a id="sym-1195996"></a>

## TextFormatTokens::ParseArgument

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 130 · function

```
TOptional<FExpressionError> TextFormatTokens::ParseArgument(const FTextFormatPatternDefinition & InPatternDef,FExpressionTokenConsumer & Consumer)
```

AST · строки 130–165

```
133 Объявляет — FTokenStream& Stream = Consumer.GetStream();
135 Объявляет — TOptional<FStringToken> OpeningChar = Stream.ParseSymbol(InPatternDef.ArgStartChar);
136 Если (!OpeningChar.IsSet())
138   Возвращает TOptional<FExpressionError>()
141 Объявляет — FStringToken& EntireToken = OpeningChar.GetValue();
144 Объявляет — TOptional<FStringToken> Identifier = Stream.ParseToken([&InPatternDef](TCHAR InC) { if (InC == InPatternDef.ArgEndChar) { return EParseState::StopBefore; } else { return EParseState::Continue; } }, &EntireToken);
156 Если (!Identifier.IsSet() || !Stream.ParseSymbol(InPatternDef.ArgEndChar, &EntireToken).IsSet())
158   Возвращает TOptional<FExpressionError>()
162 Объявляет — FStringToken& IdentifierValue = Identifier.GetValue();
163 Вызывает Consumer.Add(EntireToken, FArgumentTokenSpecifier(IdentifierValue))
164 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1195997"></a>

## TextFormatTokens::ParseArgument::__anon5245af290102

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 145 · function

```
TextFormatTokens::ParseArgument::__anon5245af290102(TCHAR InC)
```

Лямбда AST · строки 145–154

```
144 Захват лямбды — [&InPatternDef]
146 Если (InC == InPatternDef.ArgEndChar)
148   Возвращает EParseState::StopBefore
150 Иначе
152   Возвращает EParseState::Continue
```

<a id="sym-1195998"></a>

## TextFormatTokens::ParseArgumentModifier

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 167 · function

```
TOptional<FExpressionError> TextFormatTokens::ParseArgumentModifier(const FTextFormatPatternDefinition & InPatternDef,FExpressionTokenConsumer & Consumer)
```

AST · строки 167–265

```
170 Объявляет — FTokenStream& Stream = Consumer.GetStream();
172 Объявляет — TOptional<FStringToken> PipeToken = Stream.ParseSymbol(InPatternDef.ArgModChar);
173 Если (!PipeToken.IsSet())
175   Возвращает TOptional<FExpressionError>()
178 Объявляет — FStringToken& EntireToken = PipeToken.GetValue();
181 Объявляет — TOptional<FStringToken> Identifier = Stream.ParseToken([](TCHAR InC) { if (InC == '(') { return EParseState::StopBefore; } else if (FChar::IsIdentifier(InC)) { return EParseState::Continue; } else { return EParseState::Cancel; } }, &EntireToken);
197 Если (!Identifier.IsSet() || !Stream.ParseSymbol(TEXT('('), &EntireToken).IsSet())
199   Возвращает TOptional<FExpressionError>()
203 Объявляет — FStringToken& IdentifierValue = Identifier.GetValue();
204 Объявляет — FTextFormatter::FCompileTextArgumentModifierFuncPtr CompileTextArgumentModifierFunc = FTextFormatter::Get().FindTextArgumentModifier(FTextFormatString::MakeReference(IdentifierValue.GetTokenStartPos(), UE_PTRDIFF_TO_INT32(IdentifierValue.GetTokenEndPos() - IdentifierValue.GetTokenStartPos())));
205 Если (!CompileTextArgumentModifierFunc)
207   Возвращает TOptional<FExpressionError>()
211 Объявляет — TOptional<FStringToken> Parameters;
213 Объявляет — TCHAR QuoteChar = TEXT('\0');
214 Объявляет — int32 NumConsecutiveSlashes = 0;
215 Записывает в Parameters значение Stream.ParseToken([&](TCHAR InC) { if (InC == ')' && QuoteChar == 0) { return EParseState::StopBefore; } else if (InC == '"') { if (InC == QuoteChar) { if (NumConsecutiveSlashes%2 == 0) { QuoteChar = TEXT('\0'); } } else { QuoteChar = InC; } } if (InC == '\\') { ++NumConsecutiveSlashes; } else { NumConsecutiveSlashes = 0; } return EParseState::Continue; }, &EntireToken)
249 Если (!Parameters.IsSet() || !Stream.ParseSymbol(TEXT(')'), &EntireToken).IsSet())
251   Возвращает TOptional<FExpressionError>()
255 Объявляет — FStringToken& ParametersValue = Parameters.GetValue();
256 Объявляет — TSharedPtr<ITextFormatArgumentModifier> CompiledTextArgumentModifier = CompileTextArgumentModifierFunc(FTextFormatString::MakeReference(ParametersValue.GetTokenStartPos(), UE_PTRDIFF_TO_INT32(ParametersValue.GetTokenEndPos() - ParametersValue.GetTokenStartPos())), InPatternDef.AsShared());
257 Если (!CompiledTextArgumentModifier.IsValid())
259   Возвращает TOptional<FExpressionError>()
263 Вызывает Consumer.Add(EntireToken, FArgumentModifierTokenSpecifier(EntireToken, CompiledTextArgumentModifier.ToSharedRef()))
264 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1195999"></a>

## TextFormatTokens::ParseArgumentModifier::__anon5245af290202

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 182 · function

```
TextFormatTokens::ParseArgumentModifier::__anon5245af290202(TCHAR InC)
```

Лямбда AST · строки 182–195

```
181 Захват лямбды — []
183 Если (InC == '(')
185   Возвращает EParseState::StopBefore
187 Иначе
187   Если (FChar::IsIdentifier(InC))
189     Возвращает EParseState::Continue
191   Иначе
193     Возвращает EParseState::Cancel
```

<a id="sym-1196000"></a>

## TextFormatTokens::ParseArgumentModifier::__anon5245af290302

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 216 · function

```
TextFormatTokens::ParseArgumentModifier::__anon5245af290302(TCHAR InC)
```

Лямбда AST · строки 216–246

```
215 Захват лямбды — [&]
217 Если (InC == ')' && QuoteChar == 0)
219   Возвращает EParseState::StopBefore
221 Иначе
221   Если (InC == '"')
223     Если (InC == QuoteChar)
225       Если (NumConsecutiveSlashes%2 == 0)
227         Записывает в QuoteChar значение TEXT('\0')
230     Иначе
232       Записывает в QuoteChar значение InC
236 Если (InC == '\\')
238   Операция — ++NumConsecutiveSlashes
240 Иначе
242   Записывает в NumConsecutiveSlashes значение 0
245 Возвращает EParseState::Continue
```

