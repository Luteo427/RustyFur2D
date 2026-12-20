# Записи 1239001–1240000

[По модулям](README.md) · [Предыдущий том](symbols-1239.md) · [Следующий том](symbols-1241.md)

<a id="sym-1239001"></a>

## FPackageLocalizationCache::ConditionalUpdatePackageNameToAssetGroupCache_NoLock

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 337 · function

```
void FPackageLocalizationCache::ConditionalUpdatePackageNameToAssetGroupCache_NoLock()
```

AST · строки 337–351

```
339 Если (!bPackageNameToAssetGroupDirty)
341   Завершает вызов без значения
344 Вызывает PackageNameToAssetGroup.Reset()
345 Перебор — for (const auto& AssetClassGroupPair : AssetClassesToAssetGroups)
347   Вызывает FindAssetGroupPackages(AssetClassGroupPair.Value, AssetClassGroupPair.Key)
350 Записывает в bPackageNameToAssetGroupDirty значение false
```

<a id="sym-1239002"></a>

## FPackageLocalizationCache::HandleContentPathMounted

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 353 · function

```
void FPackageLocalizationCache::HandleContentPathMounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 353–363

```
355 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
357 Перебор — for (auto& CultureCachePair : AllCultureCaches)
359   Вызывает CultureCachePair.Value->AddRootSourcePath(InAssetPath)
362 Записывает в bPackageNameToAssetGroupDirty значение true
```

<a id="sym-1239003"></a>

## FPackageLocalizationCache::HandleContentPathDismounted

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 365 · function

```
void FPackageLocalizationCache::HandleContentPathDismounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 365–375

```
367 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
369 Перебор — for (auto& CultureCachePair : AllCultureCaches)
371   Вызывает CultureCachePair.Value->RemoveRootSourcePath(InAssetPath)
374 Записывает в bPackageNameToAssetGroupDirty значение true
```

<a id="sym-1239004"></a>

## FPackageLocalizationCache::HandleCultureChanged

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationCache.cpp, строка 377 · function

```
void FPackageLocalizationCache::HandleCultureChanged()
```

AST · строки 377–402

```
379 Объявляет — FScopeLock Lock(&LocalizedCachesCS);
382 Вызывает CurrentCultureCache.Reset()
383 Вызывает AllCultureCaches.Empty()
385 Объявляет — const FString CurrentCultureName = FInternationalization::Get().GetCurrentLanguage()->GetName();
386 Записывает в CurrentCultureCache значение FindOrAddCacheForCulture_NoLock(CurrentCultureName)
388 Если (!GIsEditor)
391   Объявляет — const TArray<FCultureRef> CurrentCultures = FInternationalization::Get().GetCurrentCultures(/*bIncludeLanguage*/true, /*bIncludeLocale*/false, /*bIncludeAssetGroups*/true);
392   Перебор — for (const FCultureRef& CurrentCulture : CurrentCultures)
394     Если (TSharedPtr<FPackageLocalizationCultureCache> CultureCache = FindOrAddCacheForCulture_NoLock(CurrentCulture->GetName()))
396       Вызывает CultureCache->ConditionalUpdateCache()
400   Вызывает ConditionalUpdatePackageNameToAssetGroupCache_NoLock()
```

<a id="sym-1239005"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPackageLocalizationManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1239006"></a>

## PackageLocalizationInternal::ShouldSkipPackageRemapping

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 24 · function

```
bool PackageLocalizationInternal::ShouldSkipPackageRemapping()
```

Возвращает результат применения оператора ! к GEnableLocalizationPackageRemapping.

AST · строки 24–27

```
26 Возвращает !GEnableLocalizationPackageRemapping
```

<a id="sym-1239007"></a>

## FDefaultPackageLocalizationCache::~FDefaultPackageLocalizationCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 33 · function

```
FDefaultPackageLocalizationCache::~FDefaultPackageLocalizationCache()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1239008"></a>

## FDefaultPackageLocalizationCache::FindLocalizedPackages

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 37 · prototype

```
void FDefaultPackageLocalizationCache::FindLocalizedPackages(const TMap<FString,TArray<FString>> & NewSourceToLocalizedPaths,TMap<FName,TArray<FName>> & InOutSourcePackagesToLocalizedPackages)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239010)

Комментарий исходника

```
~ FPackageLocalizationCache interface
```

<a id="sym-1239009"></a>

## FDefaultPackageLocalizationCache::FindAssetGroupPackages

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 38 · prototype

```
void FDefaultPackageLocalizationCache::FindAssetGroupPackages(const FName InAssetGroupName,const FTopLevelAssetPath & InAssetClassName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239012)

<a id="sym-1239010"></a>

## FDefaultPackageLocalizationCache::FindLocalizedPackages

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 41 · function

```
void FDefaultPackageLocalizationCache::FindLocalizedPackages(const TMap<FString,TArray<FString>> & NewSourceToLocalizedPaths,TMap<FName,TArray<FName>> & InOutSourcePackagesToLocalizedPackages)
```

AST · строки 41–68

```
44 Перебор — for (const TPair<FString, TArray<FString>>& Pair : NewSourceToLocalizedPaths)
46   Объявляет — const FString& SourceRoot = Pair.Key;
47   Перебор — for (const FString& LocalizedRoot : Pair.Value)
49     Объявляет — FString LocalizedPackageFilePath;
50     Если (!FPackageName::TryConvertLongPackageNameToFilename(LocalizedRoot / TEXT(""), LocalizedPackageFilePath))
52       Переходит к следующей итерации — continue;
55     Вызывает FPackageName::IteratePackagesInDirectory(LocalizedPackageFilePath, FPackageName::FPackageNameVisitor([&](const TCHAR* InPackageFileName) -> bool { const FString PackageSubPath = FPaths::ChangeExtension(InPackageFileName + LocalizedPackageFilePath.Len(), FString()); const FName SourcePackageName = *(SourceRoot / PackageSubPath); const FName LocalizedPackageName = *(LocalizedRoot / PackageSubPath); TArray<FName>& PrioritizedLocalizedPackageNames = InOutSourcePackagesToLocalizedPackages.FindOrAdd(SourcePackageName); PrioritizedLocalizedPackageNames.AddUnique(LocalizedPackageName); return true; }))
```

<a id="sym-1239011"></a>

## FDefaultPackageLocalizationCache::FindLocalizedPackages::__anonc38bf86c0102

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 56 · function

```
bool FDefaultPackageLocalizationCache::FindLocalizedPackages::__anonc38bf86c0102(const TCHAR* InPackageFileName)
```

Лямбда AST · строки 56–65

```
55 Захват лямбды — [&]
57 Объявляет — const FString PackageSubPath = FPaths::ChangeExtension(InPackageFileName + LocalizedPackageFilePath.Len(), FString());
58 Объявляет — const FName SourcePackageName = *(SourceRoot / PackageSubPath);
59 Объявляет — const FName LocalizedPackageName = *(LocalizedRoot / PackageSubPath);
61 Объявляет — TArray<FName>& PrioritizedLocalizedPackageNames = InOutSourcePackagesToLocalizedPackages.FindOrAdd(SourcePackageName);
62 Вызывает PrioritizedLocalizedPackageNames.AddUnique(LocalizedPackageName)
64 Возвращает true
```

<a id="sym-1239012"></a>

## FDefaultPackageLocalizationCache::FindAssetGroupPackages

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 70 · function

```
void FDefaultPackageLocalizationCache::FindAssetGroupPackages(const FName InAssetGroupName,const FTopLevelAssetPath & InAssetClassName)
```

AST · строки 70–73

```
71 Пустое тело функции.
```

<a id="sym-1239013"></a>

## FPackageLocalizationManager::PerformLazyInitialization

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 75 · function

```
void FPackageLocalizationManager::PerformLazyInitialization()
```

AST · строки 75–98

```
77 Если (PackageLocalizationInternal::ShouldSkipPackageRemapping())
79   Вызывает UE_LOGF(LogPackageLocalizationManager, Display, "Localization packages disabled.")
80   Завершает вызов без значения
83 Если (!bIsInitialized.load(std::memory_order_acquire) && LazyInitFunc)
85   Объявляет — UE::TUniqueLock ScopeLock(InitializationMutex);
86   Если (ActiveCache.IsValid())
88     Завершает вызов без значения
91   Вызывает LazyInitFunc(*this)
93   Если (!ActiveCache.IsValid())
95     Вызывает UE_LOGF(LogPackageLocalizationManager, Warning, "InitializeFromLazyCallback was bound to a callback that didn't initialize the active cache.")
```

<a id="sym-1239014"></a>

## FPackageLocalizationManager::InitializeFromLazyCallback

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 100 · function

```
void FPackageLocalizationManager::InitializeFromLazyCallback(FLazyInitFunc InLazyInitFunc)
```

AST · строки 100–105

```
102 Записывает в LazyInitFunc значение MoveTemp(InLazyInitFunc)
103 Вызывает ActiveCache.Reset()
104 Записывает в bIsInitialized значение false
```

<a id="sym-1239015"></a>

## FPackageLocalizationManager::InitializeFromCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 107 · function

```
void FPackageLocalizationManager::InitializeFromCache(const TSharedRef<IPackageLocalizationCache> & InCache)
```

AST · строки 107–120

```
109 Записывает в ActiveCache значение InCache
114 Если (!GIsEditor && !PackageLocalizationInternal::ShouldSkipPackageRemapping())
116   Вызывает ActiveCache->ConditionalUpdateCache()
119 Вызывает bIsInitialized.store(true, std::memory_order_release)
```

<a id="sym-1239016"></a>

## FPackageLocalizationManager::InitializeFromDefaultCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 122 · function

```
void FPackageLocalizationManager::InitializeFromDefaultCache()
```

AST · строки 122–125

```
124 Вызывает InitializeFromCache(MakeShared<FDefaultPackageLocalizationCache>())
```

<a id="sym-1239017"></a>

## FPackageLocalizationManager::FindLocalizedPackageName

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 127 · function

```
FName FPackageLocalizationManager::FindLocalizedPackageName(const FName InSourcePackageName)
```

AST · строки 127–153

```
129 Если (PackageLocalizationInternal::ShouldSkipPackageRemapping())
131   Возвращает InSourcePackageName
134 Вызывает PerformLazyInitialization()
136 Объявляет — FName LocalizedPackageName;
138 Если (ActiveCache.IsValid())
140   Записывает в LocalizedPackageName значение ActiveCache->FindLocalizedPackageName(InSourcePackageName)
142 Иначе
144   Вызывает UE_LOGF(LogPackageLocalizationManager, Warning, "Localized package requested for '%ls' before the package localization manager cache was ready. Falling back to a non-cached look-up...", *InSourcePackageName.ToString())
146   Объявляет — const FString CurrentCultureName = FInternationalization::Get().GetCurrentLanguage()->GetName();
147   Записывает в LocalizedPackageName значение FindLocalizedPackageNameNoCache(InSourcePackageName, CurrentCultureName)
150 Вызывает UE_CLOGF(!LocalizedPackageName.IsNone(), LogPackageLocalizationManager, Verbose, "Resolved localized package '%ls' for source package '%ls'", *LocalizedPackageName.ToString(), *InSourcePackageName.ToString())
152 Возвращает LocalizedPackageName
```

<a id="sym-1239018"></a>

## FPackageLocalizationManager::FindLocalizedPackageNameForCulture

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 155 · function

```
FName FPackageLocalizationManager::FindLocalizedPackageNameForCulture(const FName InSourcePackageName,const FString & InCultureName)
```

AST · строки 155–180

```
157 Если (PackageLocalizationInternal::ShouldSkipPackageRemapping())
159   Возвращает InSourcePackageName
162 Вызывает PerformLazyInitialization()
164 Объявляет — FName LocalizedPackageName;
166 Если (ActiveCache.IsValid())
168   Записывает в LocalizedPackageName значение ActiveCache->FindLocalizedPackageNameForCulture(InSourcePackageName, InCultureName)
170 Иначе
172   Вызывает UE_LOGF(LogPackageLocalizationManager, Warning, "Localized package requested for '%ls' before the package localization manager cache was ready. Falling back to a non-cached look-up...", *InSourcePackageName.ToString())
174   Записывает в LocalizedPackageName значение FindLocalizedPackageNameNoCache(InSourcePackageName, InCultureName)
177 Вызывает UE_CLOGF(!LocalizedPackageName.IsNone(), LogPackageLocalizationManager, Verbose, "Resolved localized package '%ls' for source package '%ls'", *LocalizedPackageName.ToString(), *InSourcePackageName.ToString())
179 Возвращает LocalizedPackageName
```

<a id="sym-1239019"></a>

## FPackageLocalizationManager::FindLocalizedPackageNameNoCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 182 · function

```
FName FPackageLocalizationManager::FindLocalizedPackageNameNoCache(const FName InSourcePackageName,const FString & InCultureName) const
```

AST · строки 182–236

```
184 Если (PackageLocalizationInternal::ShouldSkipPackageRemapping())
186   Возвращает InSourcePackageName
190 Объявляет — FString PackageNameRoot;
191 Объявляет — FString PackageNameSubPath;
193 Объявляет — const FString SourcePackageNameStr = InSourcePackageName.ToString();
195 Объявляет — TArray<FString> RootPaths;
196 Вызывает FPackageName::QueryRootContentPaths(RootPaths)
198 Перебор — for (const FString& RootPath : RootPaths)
200   Если (SourcePackageNameStr.StartsWith(RootPath, ESearchCase::IgnoreCase))
202     Записывает в PackageNameRoot значение RootPath
203     Записывает в PackageNameSubPath значение SourcePackageNameStr.Mid(RootPath.Len())
204     Выходит из ближайшего цикла или switch — break;
209 Если (PackageNameRoot.IsEmpty() || PackageNameSubPath.IsEmpty())
211   Возвращает NAME_None
214 Объявляет — const TArray<FString> PrioritizedCultureNames = FInternationalization::Get().GetPrioritizedCultureNames(InCultureName);
215 Перебор — for (const FString& PrioritizedCultureName : PrioritizedCultureNames)
218   Объявляет — const FString VerseIdentifier = FCulture::CultureNameToVerseIdentifier(PrioritizedCultureName);
219   Если (PrioritizedCultureName != VerseIdentifier)
221     Объявляет — const FString LocalizedPackageNameForVerseIdentifier = PackageNameRoot / TEXT("L10N") / VerseIdentifier / PackageNameSubPath;
222     Если (FPackageName::DoesPackageExist(LocalizedPackageNameForVerseIdentifier))
224       Возвращает *LocalizedPackageNameForVerseIdentifier
228   Объявляет — const FString LocalizedPackageNameForPrioritizedCulture = PackageNameRoot / TEXT("L10N") / PrioritizedCultureName / PackageNameSubPath;
229   Если (FPackageName::DoesPackageExist(LocalizedPackageNameForPrioritizedCulture))
231     Возвращает *LocalizedPackageNameForPrioritizedCulture
235 Возвращает NAME_None
```

<a id="sym-1239020"></a>

## FPackageLocalizationManager::InvalidateRootSourcePath

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 238 · function

```
void FPackageLocalizationManager::InvalidateRootSourcePath(const FString & InRootPath)
```

AST · строки 238–244

```
240 Если (ActiveCache.IsValid())
242   Вызывает ActiveCache->InvalidateRootSourcePath(InRootPath)
```

<a id="sym-1239021"></a>

## FPackageLocalizationManager::ConditionalUpdateCache

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 246 · function

```
void FPackageLocalizationManager::ConditionalUpdateCache()
```

AST · строки 246–252

```
248 Если (!PackageLocalizationInternal::ShouldSkipPackageRemapping() && ActiveCache.IsValid())
250   Вызывает ActiveCache->ConditionalUpdateCache()
```

<a id="sym-1239022"></a>

## FPackageLocalizationManager::Get

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationManager.cpp, строка 254 · function

```
FPackageLocalizationManager & FPackageLocalizationManager::Get()
```

Границы Ctags · строки 254–258

```
256 Объявляет — static FPackageLocalizationManager PackageLocalizationManager;
257 Возвращает PackageLocalizationManager
```

<a id="sym-1239023"></a>

## FPackageLocalizationUtilInternal::L10NCulturesOnDiskVisitor::L10NCulturesOnDiskVisitor

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 15 · function

```
FPackageLocalizationUtilInternal::L10NCulturesOnDiskVisitor::L10NCulturesOnDiskVisitor(const FStringView & InPackageName)
```

AST · строки 15–22

```
17 Объявляет — FString PackageName(InPackageName);
18 Объявляет — FString MountPoint = FPackageName::GetPackageMountPoint(PackageName).ToString();
19 Объявляет — FString MountPointRelativePath;
20 Вызывает FPackageName::TryConvertLongPackageNameToFilename(TEXT("/") + MountPoint, MountPointRelativePath)
21 Записывает в MountPointAbsolutePath значение FPaths::ConvertRelativePathToFull(MountPointRelativePath)
```

<a id="sym-1239024"></a>

## FPackageLocalizationUtilInternal::L10NCulturesOnDiskVisitor::GetAllL10NCulturesIDOnDisk

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 24 · function

```
const TArray<FString> & FPackageLocalizationUtilInternal::L10NCulturesOnDiskVisitor::GetAllL10NCulturesIDOnDisk()
```

Границы Ctags · строки 24–28

```
26 Вызывает LazyVisit()
27 Возвращает CulturesIDVisited
```

<a id="sym-1239025"></a>

## FPackageLocalizationUtilInternal::L10NCulturesOnDiskVisitor::LazyVisit

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 31 · function

```
void FPackageLocalizationUtilInternal::L10NCulturesOnDiskVisitor::LazyVisit()
```

AST · строки 31–39

```
33 Если (!bVisitedAlready)
35   Записывает в bVisitedAlready значение true
36   Объявляет — FString L10NAbsolutePath = MountPointAbsolutePath + TEXT("/L10N/");
37   Вызывает IFileManager::Get().IterateDirectory(*L10NAbsolutePath, *this)
```

<a id="sym-1239026"></a>

## FPackageLocalizationUtilInternal::L10NCulturesOnDiskVisitor::Visit

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 41 · function

```
bool FPackageLocalizationUtilInternal::L10NCulturesOnDiskVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 41–48

```
43 Объявляет — FString CultureAbsoluteDirectory(FilenameOrDirectory);
44 Объявляет — int CultureSlashIndex = -1;
45 Вызывает CultureAbsoluteDirectory.FindLastChar('/', CultureSlashIndex)
46 Вызывает CulturesIDVisited.Add(CultureAbsoluteDirectory.RightChop(CultureSlashIndex + 1))
47 Возвращает true
```

<a id="sym-1239027"></a>

## FPackageLocalizationUtil::ConvertLocalizedToSource

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 58 · function

```
bool FPackageLocalizationUtil::ConvertLocalizedToSource(const FStringView & InLocalized,FString & OutSource)
```

AST · строки 58–87

```
60 Объявляет — int32 L10NStart = InLocalized.Find(TEXT("/L10N/"), ESearchCase::IgnoreCase);
61 Если (L10NStart != INDEX_NONE)
65   Операция — ++L10NStart
66   Объявляет — int32 CultureStart = L10NStart + 5;
67   Объявляет — int32 CultureEnd = CultureStart;
68   Цикл — for (; CultureEnd < InLocalized.Len(); ++CultureEnd)
70     Если (InLocalized[CultureEnd] == TEXT('/'))
72       Выходит из ближайшего цикла или switch — break;
76   Если (CultureEnd == InLocalized.Len())
78     Возвращает false
81   Записывает в OutSource значение InLocalized
82   Вызывает OutSource.RemoveAt(L10NStart, CultureEnd - L10NStart + 1, EAllowShrinking::No)
83   Возвращает true
86 Возвращает false
```

<a id="sym-1239028"></a>

## FPackageLocalizationUtil::ConvertToSource

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 89 · function

```
void FPackageLocalizationUtil::ConvertToSource(const FStringView & InPath,FString & OutSource)
```

AST · строки 89–95

```
91 Если (!ConvertLocalizedToSource(InPath, OutSource))
93   Записывает в OutSource значение InPath
```

<a id="sym-1239029"></a>

## FPackageLocalizationUtil::ConvertSourceToLocalized

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 97 · function

```
bool FPackageLocalizationUtil::ConvertSourceToLocalized(const FStringView & InSource,const FStringView & InCulture,FString & OutLocalized)
```

AST · строки 97–115

```
99 Если (!FPackageName::IsLocalizedPackage(InSource))
101   Если (InSource.Len() > 0 && InSource[0] == TEXT('/'))
103     Объявляет — const int32 RootPathEnd = InSource.Find(TEXT("/"), 1, ESearchCase::IgnoreCase);
104     Если (RootPathEnd != INDEX_NONE)
106       Объявляет — FString Culture(InCulture);
107       Записывает в OutLocalized значение InSource
108       Вызывает OutLocalized.InsertAt(RootPathEnd, TEXT("/L10N") / Culture)
109       Возвращает true
114 Возвращает false
```

<a id="sym-1239030"></a>

## FPackageLocalizationUtil::ConvertSourceToRegexLocalized

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 117 · function

```
bool FPackageLocalizationUtil::ConvertSourceToRegexLocalized(const FStringView & InSource,FString & OutLocalized)
```

AST · строки 117–120

```
119 Возвращает ConvertSourceToLocalized(InSource, TEXT("*"), OutLocalized)
```

<a id="sym-1239031"></a>

## FPackageLocalizationUtil::GetLocalizedRoot

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 122 · function

```
bool FPackageLocalizationUtil::GetLocalizedRoot(const FString & InPath,const FString & InCulture,FString & OutLocalized)
```

AST · строки 122–140

```
124 Если (InPath.Len() > 0 && InPath[0] == TEXT('/'))
126   Объявляет — const int32 RootPathEnd = InPath.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromStart, 1);
127   Если (RootPathEnd != INDEX_NONE)
129     Записывает в OutLocalized значение InPath.Left(RootPathEnd)
130     Обновляет OutLocalized операцией /= с TEXT("L10N")
131     Если (InCulture.Len() > 0)
133       Обновляет OutLocalized операцией /= с InCulture
135     Возвращает true
139 Возвращает false
```

<a id="sym-1239032"></a>

## FPackageLocalizationUtil::ExtractCultureFromLocalized

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 142 · function

```
bool FPackageLocalizationUtil::ExtractCultureFromLocalized(const FStringView & InLocalized,FString & OutCulture)
```

AST · строки 142–169

```
144 Объявляет — const int32 L10NStart = InLocalized.Find(TEXT("/L10N/"), ESearchCase::IgnoreCase);
145 Если (L10NStart != INDEX_NONE)
149   Объявляет — const int32 CultureStart = L10NStart + 6;
150   Объявляет — int32 CultureEnd = CultureStart;
151   Цикл — for (; CultureEnd < InLocalized.Len(); ++CultureEnd)
153     Если (InLocalized[CultureEnd] == TEXT('/'))
155       Выходит из ближайшего цикла или switch — break;
159   Если (CultureEnd == InLocalized.Len())
161     Возвращает false
164   Записывает в OutCulture значение InLocalized.Mid(CultureStart, CultureEnd - CultureStart)
165   Возвращает true
168 Возвращает false
```

<a id="sym-1239033"></a>

## FPackageLocalizationUtil::GetLocalizedVariantsAbsolutePaths

Source/Runtime/CoreUObject/Private/Internationalization/PackageLocalizationUtil.cpp, строка 171 · function

```
void FPackageLocalizationUtil::GetLocalizedVariantsAbsolutePaths(const FStringView & InSource,TArray<FString> & OutLocalizedAbsolutePaths)
```

AST · строки 171–186

```
173 Объявляет — FPackageLocalizationUtilInternal::L10NCulturesOnDiskVisitor L10NCulturesOnDisk(InSource);
174 Объявляет — const TArray<FString>& CulturesID = L10NCulturesOnDisk.GetAllL10NCulturesIDOnDisk();
176 Перебор — for (const FString& CultureID : CulturesID)
178   Объявляет — FString LocalizedVariantPackage;
179   Вызывает ConvertSourceToLocalized(InSource, CultureID, LocalizedVariantPackage)
180   Объявляет — FString OutFilename;
181   Если (FPackageName::DoesPackageExist(LocalizedVariantPackage, &OutFilename))
183     Вызывает OutLocalizedAbsolutePaths.Add(FPaths::ConvertRelativePathToFull(OutFilename))
```

<a id="sym-1239034"></a>

## StabilizeLocalizationKeys::StabilizeLocalizationKeysForProperty

Source/Runtime/CoreUObject/Private/Internationalization/StabilizeLocalizationKeys.cpp, строка 9 · function

```
void StabilizeLocalizationKeys::StabilizeLocalizationKeysForProperty(FProperty * InProp,void * InPropData,const FString & InNamespace,const FString & InKeyRoot,const bool bAppendPropertyNameToKey)
```

AST · строки 9–184

```
11 Объявляет — auto ShouldStabilizeInnerProperty = [](FProperty* InnerProperty) -> bool { return InnerProperty->IsA<FTextProperty>() || InnerProperty->IsA<FStructProperty>(); };
16 Объявляет — auto GetPropertyName = [InProp]() -> FString { // UserDefinedStructs should use the display name rather than the raw name, since the raw name doesn't match what the user generally sees or entered as the property name for (UStruct* PropOwnerStruct : InProp->GetOwnerStruct()->GetSuperStructIterator()) { static const FName UserDefinedStructName = "UserDefinedStruct"; if (PropOwnerStruct->GetClass()->GetFName() == UserDefinedStructName) { static const FName DisplayNameKey = "DisplayName"; return InProp->HasMetaData(DisplayNameKey) ? InProp->GetMetaData(DisplayNameKey) : InProp->GetName(); } } return InProp->GetName(); };
31 Объявляет — const FString PropKeyRoot = bAppendPropertyNameToKey ? FString::Printf(TEXT("%s_%s"), *InKeyRoot, *GetPropertyName()) : InKeyRoot;
33 Если (FTextProperty* TextProp = CastField<FTextProperty>(InProp))
35   Цикл — for (int32 ArrIndex = 0; ArrIndex < TextProp->ArrayDim; ++ArrIndex)
37     Объявляет — void* PropValueData = ((uint8*)InPropData) + (TextProp->GetElementSize() * ArrIndex);
39     Объявляет — FText* TextValuePtr = TextProp->GetPropertyValuePtr(PropValueData);
40     Вызывает check(TextValuePtr)
42     Если (TextValuePtr->IsInitializedFromString())
44       Если (TextProp->ArrayDim > 1)
46         Записывает в *TextValuePtr значение FText::ChangeKey(InNamespace, FString::Printf(TEXT("%s_Index%d"), *PropKeyRoot, ArrIndex), *TextValuePtr)
48       Иначе
50         Записывает в *TextValuePtr значение FText::ChangeKey(InNamespace, PropKeyRoot, *TextValuePtr)
54   Завершает вызов без значения
57 Если (FStructProperty* StructProp = CastField<FStructProperty>(InProp))
59   Цикл — for (int32 ArrIndex = 0; ArrIndex < StructProp->ArrayDim; ++ArrIndex)
61     Объявляет — void* PropValueData = ((uint8*)InPropData) + (StructProp->GetElementSize() * ArrIndex);
63     Если (StructProp->ArrayDim > 1)
65       Вызывает StabilizeLocalizationKeysForStruct( StructProp->Struct, PropValueData, InNamespace, FString::Printf(TEXT("%s_Index%d"), *PropKeyRoot, ArrIndex) )
72     Иначе
74       Вызывает StabilizeLocalizationKeysForStruct( StructProp->Struct, PropValueData, InNamespace, PropKeyRoot )
82   Завершает вызов без значения
85 Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(InProp))
87   Если (ShouldStabilizeInnerProperty(ArrayProp->Inner))
89     Объявляет — FScriptArrayHelper ScriptArrayHelper(ArrayProp, InPropData);
91     Объявляет — const int32 ElementCount = ScriptArrayHelper.Num();
92     Цикл — for (int32 ArrIndex = 0; ArrIndex < ElementCount; ++ArrIndex)
94       Вызывает StabilizeLocalizationKeysForProperty( ArrayProp->Inner, ScriptArrayHelper.GetRawPtr(ArrIndex), InNamespace, FString::Printf(TEXT("%s_Index%d"), *PropKeyRoot, ArrIndex), /*bAppendPropertyNameToKey*/false )
103   Завершает вызов без значения
106 Если (FSetProperty* SetProp = CastField<FSetProperty>(InProp))
108   Если (ShouldStabilizeInnerProperty(SetProp->ElementProp))
110     Объявляет — FScriptSetHelper ScriptSetHelper(SetProp, InPropData);
112     Цикл — for (FScriptSetHelper::FIterator It(ScriptSetHelper); It; ++It)
114       Вызывает StabilizeLocalizationKeysForProperty( SetProp->ElementProp, ScriptSetHelper.GetElementPtr(It), InNamespace, FString::Printf(TEXT("%s_Index%d"), *PropKeyRoot, It.GetLogicalIndex()), /*bAppendPropertyNameToKey*/false )
123     Вызывает ScriptSetHelper.Rehash()
125   Завершает вызов без значения
128 Если (FMapProperty* MapProp = CastField<FMapProperty>(InProp))
130   Если (ShouldStabilizeInnerProperty(MapProp->KeyProp) || ShouldStabilizeInnerProperty(MapProp->ValueProp))
132     Объявляет — FScriptMapHelper ScriptMapHelper(MapProp, InPropData);
134     Цикл — for (FScriptMapHelper::FIterator It(ScriptMapHelper); It; ++It)
136       Если (ShouldStabilizeInnerProperty(MapProp->KeyProp))
138         Вызывает StabilizeLocalizationKeysForProperty( MapProp->KeyProp, ScriptMapHelper.GetKeyPtr(It), InNamespace, FString::Printf(TEXT("%s_KeyIndex%d"), *PropKeyRoot, It.GetLogicalIndex()), /*bAppendPropertyNameToKey*/false )
147       Если (ShouldStabilizeInnerProperty(MapProp->ValueProp))
149         Вызывает StabilizeLocalizationKeysForProperty( MapProp->ValueProp, ScriptMapHelper.GetValuePtr(It), InNamespace, FString::Printf(TEXT("%s_ValueIndex%d"), *PropKeyRoot, It.GetLogicalIndex()), /*bAppendPropertyNameToKey*/false )
159     Если (ShouldStabilizeInnerProperty(MapProp->KeyProp))
161       Вызывает ScriptMapHelper.Rehash()
164   Завершает вызов без значения
167 Если (FOptionalProperty* OptionalProp = CastField<FOptionalProperty>(InProp))
169   Объявляет — FProperty* OptionalValueProp = OptionalProp->GetValueProperty();
170   Если (ShouldStabilizeInnerProperty(OptionalValueProp))
172     Если (void* ValueData = OptionalProp->GetValuePointerForReplaceIfSet(InPropData))
174       Вызывает StabilizeLocalizationKeysForProperty( OptionalValueProp, ValueData, InNamespace, PropKeyRoot, /*bAppendPropertyNameToKey*/false )
```

<a id="sym-1239035"></a>

## StabilizeLocalizationKeys::StabilizeLocalizationKeysForProperty::__anon0523ad080102

Source/Runtime/CoreUObject/Private/Internationalization/StabilizeLocalizationKeys.cpp, строка 12 · function

```
bool StabilizeLocalizationKeys::StabilizeLocalizationKeysForProperty::__anon0523ad080102(FProperty* InnerProperty)
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — []
13 Возвращает InnerProperty->IsA<FTextProperty>() || InnerProperty->IsA<FStructProperty>()
```

<a id="sym-1239036"></a>

## StabilizeLocalizationKeys::StabilizeLocalizationKeysForProperty::__anon0523ad080202

Source/Runtime/CoreUObject/Private/Internationalization/StabilizeLocalizationKeys.cpp, строка 17 · function

```
FString StabilizeLocalizationKeys::StabilizeLocalizationKeysForProperty::__anon0523ad080202()
```

Лямбда AST · строки 17–29

```
16 Захват лямбды — [InProp]
19 Перебор — for (UStruct* PropOwnerStruct : InProp->GetOwnerStruct()->GetSuperStructIterator())
21   Объявляет — static const FName UserDefinedStructName = "UserDefinedStruct";
22   Если (PropOwnerStruct->GetClass()->GetFName() == UserDefinedStructName)
24     Объявляет — static const FName DisplayNameKey = "DisplayName";
25     Возвращает InProp->HasMetaData(DisplayNameKey) ? InProp->GetMetaData(DisplayNameKey) : InProp->GetName()
28 Возвращает InProp->GetName()
```

<a id="sym-1239037"></a>

## StabilizeLocalizationKeys::StabilizeLocalizationKeysForStruct

Source/Runtime/CoreUObject/Private/Internationalization/StabilizeLocalizationKeys.cpp, строка 186 · function

```
void StabilizeLocalizationKeys::StabilizeLocalizationKeysForStruct(UStruct * InStruct,void * InStructData,const FString & InNamespace,const FString & InKeyRoot)
```

AST · строки 186–192

```
188 Цикл — for (TFieldIterator<FProperty> It(InStruct); It; ++It)
190   Вызывает StabilizeLocalizationKeysForProperty(*It, It->ContainerPtrToValuePtr<void>(InStructData), InNamespace, InKeyRoot)
```

<a id="sym-1239038"></a>

## TextNamespaceUtilImpl::FindOrAddPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 22 · function

```
FString TextNamespaceUtilImpl::FindOrAddPackageNamespace(UPackage * InPackage,const bool bCanAdd)
```

AST · строки 22–65

```
24 Вызывает checkf(!bCanAdd || GIsEditor, TEXT("An attempt was made to add a localization namespace while running as a non-editor. Please wrap the call to TextNamespaceUtil::EnsurePackageNamespace with a test for GIsEditor, or use TextNamespaceUtil::GetPackageNamespace instead."))
26 Если (InPackage)
28   Объявляет — const bool bIsTransientPackage = InPackage->HasAnyFlags(RF_Transient) || InPackage == GetTransientPackage();
29   Объявляет — const FString PackageName = InPackage->GetName();
31   Если (FPackageName::IsScriptPackage(PackageName))
33     Если (!bIsTransientPackage)
36       Возвращает PackageName
39   Иначе
42     Объявляет — FMetaData& PackageMetaData = InPackage->GetMetaData();
44     Если (bCanAdd && !bIsTransientPackage)
46       Объявляет — FString& PackageLocalizationNamespaceValue = PackageMetaData.RootMetaDataMap.FindOrAdd(PackageLocalizationNamespaceKey);
47       Если (PackageLocalizationNamespaceValue.IsEmpty())
49         Записывает в PackageLocalizationNamespaceValue значение TextNamespaceUtil::GenerateDeterministicPackageNamespace(InPackage)
51       Возвращает PackageLocalizationNamespaceValue
53     Иначе
55       Объявляет — const FString* PackageLocalizationNamespaceValue = PackageMetaData.RootMetaDataMap.Find(PackageLocalizationNamespaceKey);
56       Если (PackageLocalizationNamespaceValue)
58         Возвращает *PackageLocalizationNamespaceValue
64 Возвращает FString()
```

<a id="sym-1239039"></a>

## TextNamespaceUtilImpl::ClearPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 67 · function

```
void TextNamespaceUtilImpl::ClearPackageNamespace(UPackage * InPackage)
```

AST · строки 67–79

```
69 Если (InPackage)
71   Объявляет — const FString PackageName = InPackage->GetName();
73   Если (!FPackageName::IsScriptPackage(PackageName))
75     Объявляет — FMetaData& PackageMetaData = InPackage->GetMetaData();
76     Вызывает PackageMetaData.RootMetaDataMap.Remove(PackageLocalizationNamespaceKey)
```

<a id="sym-1239040"></a>

## TextNamespaceUtilImpl::ForcePackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 81 · function

```
void TextNamespaceUtilImpl::ForcePackageNamespace(UPackage * InPackage,const FString & InNamespace)
```

AST · строки 81–94

```
83 Если (InPackage)
85   Объявляет — const FString PackageName = InPackage->GetName();
87   Если (!FPackageName::IsScriptPackage(PackageName))
89     Объявляет — FMetaData& PackageMetaData = InPackage->GetMetaData();
90     Объявляет — FString& PackageLocalizationNamespaceValue = PackageMetaData.RootMetaDataMap.FindOrAdd(PackageLocalizationNamespaceKey);
91     Записывает в PackageLocalizationNamespaceValue значение InNamespace
```

<a id="sym-1239041"></a>

## TextNamespaceUtilImpl::GenerateDeterministicPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 96 · function

```
FString TextNamespaceUtilImpl::GenerateDeterministicPackageNamespace(const FString & InPackagePath,const FGuid & InNonUniqueGuid)
```

AST · строки 96–110

```
99 Объявляет — FBlake3 Builder;
100 Вызывает Builder.Update(&InNonUniqueGuid, sizeof(FGuid))
101 Вызывает Builder.Update(*InPackagePath, InPackagePath.Len() * sizeof(**InPackagePath))
102 Объявляет — FBlake3Hash Hash = Builder.Finalize();
106 Объявляет — uint32* HashBytes = (uint32*)Hash.GetBytes();
107 Объявляет — FGuid NewGuid(HashBytes[0], HashBytes[1], HashBytes[2], HashBytes[3]);
109 Возвращает NewGuid.ToString()
```

<a id="sym-1239042"></a>

## TextNamespaceUtilImpl::HasDeterministicPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 112 · function

```
bool TextNamespaceUtilImpl::HasDeterministicPackageNamespace(const FString & InPackagePath,const FString & InCurrentPackageNamespace,const FGuid & InPersistentGuid)
```

AST · строки 112–129

```
114 Если (!InCurrentPackageNamespace.IsEmpty())
116   Если (FPackageName::IsScriptPackage(InPackagePath))
118     Возвращает true
121   Объявляет — const FString& DeterministicPackageNamespace = GenerateDeterministicPackageNamespace(InPackagePath, InPersistentGuid);
122   Если (InCurrentPackageNamespace.Equals(DeterministicPackageNamespace))
124     Возвращает true
128 Возвращает false
```

<a id="sym-1239043"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::FImpl

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 138 · function

```
TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::FImpl(UPackage * InPackage)
```

AST · строки 138–142

```
139 Инициализирует — : Package(InPackage) , ActualPackageNamespace(TextNamespaceUtil::EnsurePackageNamespace(InPackage))
141 Пустое тело функции.
```

<a id="sym-1239044"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::UpdateTextsPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 144 · function

```
void TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::UpdateTextsPackageNamespace(TextNamespaceUtil::FUpdateTextsPackageNamespace * InOriginalUpdateTextsPackageNamespace)
```

AST · строки 144–180

```
146 Вызывает this->SetIsSaving(true)
148 Объявляет — TArray<UObject*> AllObjectsInPackage;
149 Вызывает GetObjectsWithOuter(Package, AllObjectsInPackage, EGetObjectsFlags::IncludeNestedObjects, RF_Transient, EInternalObjectFlags::Garbage)
151 Перебор — for (UObject* Obj : AllObjectsInPackage)
153   Объявляет — UClass* CurrentClass = nullptr;
154   Если (InOriginalUpdateTextsPackageNamespace)
156     Записывает в CurrentClass значение Obj->GetClass()
159   Цикл с условием — while (CurrentClass)
161     Объявляет — const TextNamespaceUtil::FUpdateTextsPackageNamespace::FProcessObjectCallback* CustomCallback = TextNamespaceUtil::FUpdateTextsPackageNamespace::GetTypeSpecificProcessObjectCallbacks().Find(CurrentClass);
163     Если (CustomCallback)
165       Вызывает (*CustomCallback)(Obj, *InOriginalUpdateTextsPackageNamespace)
166       Выходит из ближайшего цикла или switch — break;
168     Иначе
170       Записывает в CurrentClass значение CurrentClass->GetSuperClass()
175   Если (CurrentClass == nullptr)
177     Вызывает Obj->Serialize(*this)
```

<a id="sym-1239045"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::UpdateSingleText

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 182 · function

```
bool TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::UpdateSingleText(FText & InOutText)
```

AST · строки 182–219

```
184 Если (!InOutText.ShouldGatherForLocalization())
186   Возвращает false
189 Объявляет — const FTextId TextId = FTextInspector::GetTextId(InOutText);
190 Если (TextId.IsEmpty())
192   Возвращает false
195 Объявляет — const FString CurrentNamespace = TextId.GetNamespace().ToString();
196 Объявляет — const FString ExpectedNamespace = TextNamespaceUtil::BuildFullNamespace(CurrentNamespace, ActualPackageNamespace);
197 Если (CurrentNamespace.Equals(ExpectedNamespace, ESearchCase::CaseSensitive))
199   Возвращает false
202 Объявляет — FTextKey NewNamespace;
203 Объявляет — FTextKey NewKey;
204 Если (const FTextId* ExistingMapping = PackageTextIdMap.Find(TextId))
206   Записывает в NewNamespace значение ExistingMapping->GetNamespace()
207   Записывает в NewKey значение ExistingMapping->GetKey()
209 Иначе
211   Записывает в NewNamespace значение ExpectedNamespace
212   Записывает в NewKey значение FGuid::NewGuid().ToString()
214   Вызывает PackageTextIdMap.Add(TextId, FTextId(NewNamespace, NewKey))
217 Записывает в InOutText значение FText::ChangeKey(NewNamespace, NewKey, InOutText)
218 Возвращает true
```

<a id="sym-1239046"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::CallBackSerialize

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 221 · function

```
void TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::CallBackSerialize(UObject * InObject)
```

Передаёт управление InObject->Serialize с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает InObject->Serialize(*this)
```

<a id="sym-1239047"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::operator <<

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 228 · function

```
FArchive & TextNamespaceUtil::FUpdateTextsPackageNamespace::FImpl::operator <<(FText & Value)
```

Границы Ctags · строки 228–232

```
230 Вызывает UpdateSingleText(Value)
231 Возвращает *this
```

<a id="sym-1239048"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::UpdatePackage

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 241 · function

```
void TextNamespaceUtil::FUpdateTextsPackageNamespace::UpdatePackage(UPackage * InPackage)
```

Границы Ctags · строки 241–244

```
243 Объявляет — FUpdateTextsPackageNamespace UpdateTextsPackageNamespace(InPackage);
```

<a id="sym-1239049"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::FUpdateTextsPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 246 · function

```
TextNamespaceUtil::FUpdateTextsPackageNamespace::FUpdateTextsPackageNamespace(UPackage * InPackage)
```

Границы Ctags · строки 246–250

```
248 Записывает в PImpl значение MakePimpl<FImpl>(InPackage)
249 Вызывает PImpl->UpdateTextsPackageNamespace(this)
```

<a id="sym-1239050"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::UpdateSingleText

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 252 · function

```
bool TextNamespaceUtil::FUpdateTextsPackageNamespace::UpdateSingleText(FText & InOutText)
```

Возвращает результат PImpl->UpdateSingleText с аргументами InOutText. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 252–255

```
254 Возвращает PImpl->UpdateSingleText(InOutText)
```

<a id="sym-1239051"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::Serialize

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 257 · function

```
void TextNamespaceUtil::FUpdateTextsPackageNamespace::Serialize(UObject * InObject)
```

Передаёт управление PImpl->CallBackSerialize с аргументами InObject. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 257–260

```
259 Вызывает PImpl->CallBackSerialize(InObject)
```

<a id="sym-1239052"></a>

## TextNamespaceUtil::FUpdateTextsPackageNamespace::GetTypeSpecificProcessObjectCallbacks

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 262 · function

```
TextNamespaceUtil::FUpdateTextsPackageNamespace::FProcessObjectCallbackMap & TextNamespaceUtil::FUpdateTextsPackageNamespace::GetTypeSpecificProcessObjectCallbacks()
```

Границы Ctags · строки 262–266

```
264 Объявляет — static TextNamespaceUtil::FUpdateTextsPackageNamespace::FProcessObjectCallbackMap CallbackMap;
265 Возвращает CallbackMap
```

<a id="sym-1239053"></a>

## TextNamespaceUtil::GenerateDeterministicPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 268 · function

```
FString TextNamespaceUtil::GenerateDeterministicPackageNamespace(const UPackage * InPackage)
```

AST · строки 268–273

```
270 Объявляет — FString PackagePath = InPackage->GetName();
271 Объявляет — FGuid NonUniqueGuid = InPackage->GetPersistentGuid();
272 Возвращает TextNamespaceUtilImpl::GenerateDeterministicPackageNamespace(PackagePath, NonUniqueGuid)
```

<a id="sym-1239054"></a>

## TextNamespaceUtil::HasDeterministicPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 275 · function

```
bool TextNamespaceUtil::HasDeterministicPackageNamespace(const UPackage * InPackage)
```

AST · строки 275–288

```
277 Если (InPackage)
279   Объявляет — FString PackagePath = InPackage->GetName();
280   Объявляет — FString CurrentPackageNamespace = TextNamespaceUtil::GetPackageNamespace(InPackage);
281   Объявляет — FGuid PersistentGuid = InPackage->GetPersistentGuid();
282   Возвращает TextNamespaceUtilImpl::HasDeterministicPackageNamespace(PackagePath, CurrentPackageNamespace, PersistentGuid)
284 Иначе
286   Возвращает false
```

<a id="sym-1239055"></a>

## TextNamespaceUtil::HasDeterministicPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 290 · function

```
bool TextNamespaceUtil::HasDeterministicPackageNamespace(UObject * InObject)
```

AST · строки 290–294

```
292 Объявляет — UPackage* Package = InObject ? InObject->GetOutermost() : nullptr;
293 Возвращает HasDeterministicPackageNamespace(Package)
```

<a id="sym-1239056"></a>

## TextNamespaceUtil::HasDeterministicPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 296 · function

```
bool TextNamespaceUtil::HasDeterministicPackageNamespace(const FString & InPackagePath,const FPackageFileSummary & InPackageFileSummary)
```

AST · строки 296–301

```
298 Объявляет — const FString& CurrentPackageNamespace = InPackageFileSummary.LocalizationId;
299 Объявляет — const FGuid& PersistentGuid = InPackageFileSummary.PersistentGuid;
300 Возвращает TextNamespaceUtilImpl::HasDeterministicPackageNamespace(InPackagePath, CurrentPackageNamespace, PersistentGuid)
```

<a id="sym-1239057"></a>

## TextNamespaceUtil::ResetPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 303 · function

```
bool TextNamespaceUtil::ResetPackageNamespace(UPackage * InPackage)
```

AST · строки 303–317

```
305 Если (InPackage && !HasDeterministicPackageNamespace(InPackage))
307   Вызывает TextNamespaceUtil::ClearPackageNamespace(InPackage)
308   Вызывает TextNamespaceUtil::EnsurePackageNamespace(InPackage)
311   Вызывает TextNamespaceUtil::FUpdateTextsPackageNamespace::UpdatePackage(InPackage)
313   Возвращает true
316 Возвращает false
```

<a id="sym-1239058"></a>

## TextNamespaceUtil::ResetPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 319 · function

```
bool TextNamespaceUtil::ResetPackageNamespace(UObject * InObject)
```

AST · строки 319–323

```
321 Объявляет — UPackage* Package = InObject ? InObject->GetOutermost() : nullptr;
322 Возвращает ResetPackageNamespace(Package)
```

<a id="sym-1239059"></a>

## TextNamespaceUtil::GetPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 325 · function

```
FString TextNamespaceUtil::GetPackageNamespace(const UPackage * InPackage)
```

AST · строки 325–328

```
327 Возвращает TextNamespaceUtilImpl::FindOrAddPackageNamespace(const_cast<UPackage*>(InPackage), /*bCanAdd*/false)
```

<a id="sym-1239060"></a>

## TextNamespaceUtil::GetPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 330 · function

```
FString TextNamespaceUtil::GetPackageNamespace(const UObject * InObject)
```

AST · строки 330–334

```
332 Объявляет — const UPackage* Package = InObject ? InObject->GetOutermost() : nullptr;
333 Возвращает GetPackageNamespace(Package)
```

<a id="sym-1239061"></a>

## TextNamespaceUtil::EnsurePackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 336 · function

```
FString TextNamespaceUtil::EnsurePackageNamespace(UPackage * InPackage)
```

Возвращает результат TextNamespaceUtilImpl::FindOrAddPackageNamespace с аргументами InPackage, /*bCanAdd*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает TextNamespaceUtilImpl::FindOrAddPackageNamespace(InPackage, /*bCanAdd*/true)
```

<a id="sym-1239062"></a>

## TextNamespaceUtil::EnsurePackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 341 · function

```
FString TextNamespaceUtil::EnsurePackageNamespace(UObject * InObject)
```

AST · строки 341–345

```
343 Объявляет — UPackage* Package = InObject ? InObject->GetOutermost() : nullptr;
344 Возвращает EnsurePackageNamespace(Package)
```

<a id="sym-1239063"></a>

## TextNamespaceUtil::ClearPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 347 · function

```
void TextNamespaceUtil::ClearPackageNamespace(UPackage * InPackage)
```

Передаёт управление TextNamespaceUtilImpl::ClearPackageNamespace с аргументами InPackage. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает TextNamespaceUtilImpl::ClearPackageNamespace(InPackage)
```

<a id="sym-1239064"></a>

## TextNamespaceUtil::ClearPackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 352 · function

```
void TextNamespaceUtil::ClearPackageNamespace(UObject * InObject)
```

AST · строки 352–356

```
354 Объявляет — UPackage* Package = InObject ? InObject->GetOutermost() : nullptr;
355 Вызывает ClearPackageNamespace(Package)
```

<a id="sym-1239065"></a>

## TextNamespaceUtil::ForcePackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 358 · function

```
void TextNamespaceUtil::ForcePackageNamespace(UPackage * InPackage,const FString & InNamespace)
```

Передаёт управление TextNamespaceUtilImpl::ForcePackageNamespace с аргументами InPackage, InNamespace. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает TextNamespaceUtilImpl::ForcePackageNamespace(InPackage, InNamespace)
```

<a id="sym-1239066"></a>

## TextNamespaceUtil::ForcePackageNamespace

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 363 · function

```
void TextNamespaceUtil::ForcePackageNamespace(UObject * InObject,const FString & InNamespace)
```

AST · строки 363–367

```
365 Объявляет — UPackage* Package = InObject ? InObject->GetOutermost() : nullptr;
366 Вызывает ForcePackageNamespace(Package, InNamespace)
```

<a id="sym-1239067"></a>

## TextNamespaceUtil::CopyTextToPackage

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 371 · function

```
FText TextNamespaceUtil::CopyTextToPackage(const FText & InText,UPackage * InPackage,const ETextCopyMethod InCopyMethod,const bool bAlwaysApplyPackageNamespace)
```

AST · строки 371–378

```
373 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
374   Возвращает CopyTextToPackage(InText, EnsurePackageNamespace(InPackage), InCopyMethod, bAlwaysApplyPackageNamespace)
375   Ветка препроцессора — #else // USE_STABLE_LOCALIZATION_KEYS
376     Возвращает CopyTextToPackage(InText, FString(), InCopyMethod, bAlwaysApplyPackageNamespace)
```

<a id="sym-1239068"></a>

## TextNamespaceUtil::CopyTextToPackage

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 380 · function

```
FText TextNamespaceUtil::CopyTextToPackage(const FText & InText,UObject * InObject,const ETextCopyMethod InCopyMethod,const bool bAlwaysApplyPackageNamespace)
```

AST · строки 380–387

```
382 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
383   Возвращает CopyTextToPackage(InText, EnsurePackageNamespace(InObject), InCopyMethod, bAlwaysApplyPackageNamespace)
384   Ветка препроцессора — #else // USE_STABLE_LOCALIZATION_KEYS
385     Возвращает CopyTextToPackage(InText, FString(), InCopyMethod, bAlwaysApplyPackageNamespace)
```

<a id="sym-1239069"></a>

## TextNamespaceUtil::GenerateRandomTextKey

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 389 · function

```
FString TextNamespaceUtil::GenerateRandomTextKey()
```

AST · строки 389–392

```
391 Возвращает FGuid::NewGuid().ToString()
```

<a id="sym-1239070"></a>

## TextNamespaceUtil::GenerateDeterministicTextKey

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 394 · function

```
FString TextNamespaceUtil::GenerateDeterministicTextKey(UObject * InTextOwner,const FTextProperty * InTextProperty,const bool bApplyPackageNamespace)
```

AST · строки 394–397

```
396 Возвращает GenerateDeterministicTextKey(InTextOwner, InTextProperty->GetFName(), bApplyPackageNamespace)
```

<a id="sym-1239071"></a>

## TextNamespaceUtil::GenerateDeterministicTextKey

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 399 · function

```
FString TextNamespaceUtil::GenerateDeterministicTextKey(UObject * InTextOwner,const FName InTextPropertyName,const bool bApplyPackageNamespace)
```

AST · строки 399–428

```
401 Объявляет — auto GetNameKeyHash = [](const FName Name) { FNameBuilder Builder(Name); return TextKeyUtil::HashString(Builder.ToView()); };
407 Объявляет — auto GetObjectKeyHash = [](const UObject* Obj) { FNameBuilder Builder; if (Obj) { Obj->GetPathName(nullptr, Builder); } return TextKeyUtil::HashString(Builder.ToView()); };
418 Объявляет — FGuid KeyGuid(GetObjectKeyHash(InTextOwner->GetOuter()), GetNameKeyHash(InTextOwner->GetFName()), GetNameKeyHash(InTextOwner->GetClass()->GetFName()), GetNameKeyHash(InTextPropertyName));
419 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
420   Если (const FString PackageNamespace = bApplyPackageNamespace ? EnsurePackageNamespace(InTextOwner) : FString(); !PackageNamespace.IsEmpty())
424     Записывает в KeyGuid.A значение TextKeyUtil::HashString(PackageNamespace, KeyGuid.A)
427 Возвращает KeyGuid.ToString()
```

<a id="sym-1239072"></a>

## TextNamespaceUtil::GenerateDeterministicTextKey::__anon6d9139380102

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 402 · function

```
TextNamespaceUtil::GenerateDeterministicTextKey::__anon6d9139380102(const FName Name)
```

Лямбда AST · строки 402–405

```
401 Захват лямбды — []
403 Объявляет — FNameBuilder Builder(Name);
404 Возвращает TextKeyUtil::HashString(Builder.ToView())
```

<a id="sym-1239073"></a>

## TextNamespaceUtil::GenerateDeterministicTextKey::__anon6d9139380202

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 408 · function

```
TextNamespaceUtil::GenerateDeterministicTextKey::__anon6d9139380202(const UObject* Obj)
```

Лямбда AST · строки 408–415

```
407 Захват лямбды — []
409 Объявляет — FNameBuilder Builder;
410 Если (Obj)
412   Вызывает Obj->GetPathName(nullptr, Builder)
414 Возвращает TextKeyUtil::HashString(Builder.ToView())
```

<a id="sym-1239074"></a>

## TextNamespaceUtil::GetTextIdForEdit

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 430 · function

```
void TextNamespaceUtil::GetTextIdForEdit(UPackage * InPackage,const ETextEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey,TFunctionRef<FString ()> InTextKeyGenerator,const bool bApplyPackageNamespace)
```

AST с фрагментами · строки 430–488

```
432 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
433   Объявляет — bool bPersistKey = false;
435   Если (const FString PackageNamespace = bApplyPackageNamespace ? EnsurePackageNamespace(InPackage) : FString(); !PackageNamespace.IsEmpty())
439     Записывает в OutStableNamespace значение BuildFullNamespace(InProposedNamespace, PackageNamespace, /*bAlwaysApplyPackageNamespace*/true)
441     Если (InProposedNamespace.Equals(OutStableNamespace, ESearchCase::CaseSensitive) || InEditAction == ETextEditAction::Namespace)
444       Если (!InProposedKey.IsEmpty())
448         Объявляет — const FTextReferenceCollector::EComparisonMode ReferenceComparisonMode = InEditAction == ETextEditAction::SourceString ? FTextReferenceCollector::EComparisonMode::MatchId : FTextReferenceCollector::EComparisonMode::MismatchSource;
449         Объявляет — const int32 RequiredReferenceCount = InEditAction == ETextEditAction::SourceString ? 1 : 0;
451         Объявляет — int32 ReferenceCount = 0;
452         Объявляет — FTextReferenceCollector Collector(InPackage, ReferenceComparisonMode, OutStableNamespace, InProposedKey, InTextSource, ReferenceCount);
454         Если (ReferenceCount == RequiredReferenceCount)
456           Записывает в bPersistKey значение true
457           Записывает в OutStableKey значение InProposedKey
461     Иначе
461       Если (InEditAction != ETextEditAction::Namespace)
465         Записывает в OutStableNamespace значение BuildFullNamespace(FString(), PackageNamespace, /*bAlwaysApplyPackageNamespace*/true)
469   Если (!bPersistKey)
469     Операция — 
472 Записывает в OutStableKey значение InTextKeyGenerator()
474 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
478   Объявляет — int32 ReferenceCount = 0;
479   Объявляет — FTextReferenceCollector Collector(InPackage, FTextReferenceCollector::EComparisonMode::MismatchSource, OutStableNamespace, OutStableKey, InTextSource, ReferenceCount);
481   Если (ReferenceCount != 0)
483     Записывает в OutStableKey значение GenerateRandomTextKey()
```

<a id="sym-1239075"></a>

## TextNamespaceUtil::EditTextProperty

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 490 · function

```
bool TextNamespaceUtil::EditTextProperty(UObject * InTextOwner,const FTextProperty * InTextProperty,const ETextEditAction InEditAction,const FString & InEditValue,TFunctionRef<FString ()> InTextKeyGenerator,const bool bApplyPackageNamespace)
```

AST · строки 490–498

```
492 Если (!InTextOwner->GetClass()->HasProperty(InTextProperty))
494   Возвращает false
497 Возвращает EditTextProperty_Direct(InTextOwner->GetPackage(), InTextProperty->GetPropertyValuePtr_InContainer(InTextOwner), InTextProperty, InEditAction, InEditValue, InTextKeyGenerator, bApplyPackageNamespace)
```

<a id="sym-1239076"></a>

## TextNamespaceUtil::EditTextProperty_Direct

Source/Runtime/CoreUObject/Private/Internationalization/TextPackageNamespaceUtil.cpp, строка 500 · function

```
bool TextNamespaceUtil::EditTextProperty_Direct(UPackage * InPackage,void * InTextValue,const FTextProperty * InTextProperty,const ETextEditAction InEditAction,const FString & InEditValue,TFunctionRef<FString ()> InTextKeyGenerator,const bool bApplyPackageNamespace)
```

AST · строки 500–557

```
502 Если (InEditAction == ETextEditAction::SourceString && InEditValue.IsEmpty())
505   Вызывает InTextProperty->SetPropertyValue(InTextValue, FText())
506   Возвращает true
509 Объявляет — const FText CurrentTextValue = InTextProperty->GetPropertyValue(InTextValue);
510 Объявляет — const FTextId CurrentTextId = FTextInspector::GetTextId(CurrentTextValue);
511 Объявляет — const FString* CurrentSourceString = FTextInspector::GetSourceString(CurrentTextValue);
512 Объявляет — const bool bIsCurrentTextLocalized = !CurrentTextValue.IsCultureInvariant() && !CurrentTextValue.IsFromStringTable();
515 Если (bIsCurrentTextLocalized)
517   Выбор ветви — switch (InEditAction)
519     Ветка ETextEditAction::Namespace
520       Если (const FString CurrentTextNamespace = StripPackageNamespace(CurrentTextId.GetNamespace().ToString()); CurrentTextNamespace.Equals(InEditValue, ESearchCase::CaseSensitive))
523         Возвращает true
525       Выходит из ближайшего цикла или switch — break;
527     Ветка ETextEditAction::Key
528       Если (CurrentTextId.GetKey().ToString().Equals(InEditValue, ESearchCase::CaseSensitive))
530         Возвращает true
532       Выходит из ближайшего цикла или switch — break;
534     Ветка ETextEditAction::SourceString
535       Если (CurrentSourceString && CurrentSourceString->Equals(InEditValue, ESearchCase::CaseSensitive))
537         Возвращает true
539       Выходит из ближайшего цикла или switch — break;
541     Ветка default
542       Вызывает checkf(false, TEXT("Unknown ETextEditAction!"))
543       Выходит из ближайшего цикла или switch — break;
547 Объявляет — const FString ProposedNamespace = (InEditAction == ETextEditAction::Namespace ? InEditValue : CurrentTextId.GetNamespace().ToString());
548 Объявляет — const FString ProposedKey = (InEditAction == ETextEditAction::Key ? InEditValue : CurrentTextId.GetKey().ToString());
549 Объявляет — FString SourceString = (InEditAction == ETextEditAction::SourceString ? InEditValue : CurrentSourceString ? *CurrentSourceString : FString());
551 Объявляет — FString StableNamespace;
552 Объявляет — FString StableKey;
553 Вызывает GetTextIdForEdit(InPackage, InEditAction, SourceString, ProposedNamespace, ProposedKey, StableNamespace, StableKey, InTextKeyGenerator, bApplyPackageNamespace)
555 Вызывает InTextProperty->SetPropertyValue(InTextValue, FText::AsLocalizable_Advanced(StableNamespace, StableKey, MoveTemp(SourceString)))
556 Возвращает true
```

<a id="sym-1239077"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAssetReadLogger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1239078"></a>

## __anon23f634ce0102

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 40 · function

```
__anon23f634ce0102()
```

Лямбда AST · строки 40–50

```
39 Захват лямбды — []
41 Объявляет — FAssetReadLogger& Logger = FAssetReadLogger::Get();
42 Если (Logger.IsEnabled())
44   Вызывает Logger.SweepAndFlushToFile()
46 Иначе
48   Вызывает UE_LOG(LogAssetReadLogger, Warning, TEXT("AssetReadLogger is not enabled. Use -LogAssetReads to enable."))
```

<a id="sym-1239079"></a>

## __anon23f634ce0202

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 59 · function

```
__anon23f634ce0202()
```

Лямбда AST · строки 59–69

```
58 Захват лямбды — []
60 Объявляет — FAssetReadLogger& Logger = FAssetReadLogger::Get();
61 Если (Logger.IsEnabled())
63   Вызывает Logger.AppendCSVMetadataStats()
65 Иначе
67   Вызывает UE_LOG(LogAssetReadLogger, Warning, TEXT("AssetReadLogger is not enabled. Use -LogAssetReads to enable."))
```

<a id="sym-1239080"></a>

## LexToString

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 72 · function

```
const TCHAR * LexToString(EAssetContainerType ContainerType)
```

AST · строки 72–91

```
74 Выбор ветви — switch (ContainerType)
76   Ветка EAssetContainerType::Unknown
77     Возвращает TEXT("Unknown")
78   Ветка EAssetContainerType::LooseFile
79     Возвращает TEXT("Loose")
80   Ветка EAssetContainerType::Pak
81     Возвращает TEXT("Pak")
82   Ветка EAssetContainerType::IoStoreOnDemand
83     Возвращает TEXT("IAD")
84   Ветка EAssetContainerType::IoStoreStreaming
85     Возвращает TEXT("IAS")
86   Ветка EAssetContainerType::IoStoreLocal
87     Возвращает TEXT("IoStore")
88   Ветка default
89     Возвращает TEXT("Unknown")
```

<a id="sym-1239081"></a>

## FAssetReadInfo::FAssetReadInfo

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 93 · function

```
FAssetReadInfo::FAssetReadInfo(const FString & InAssetPath,EAssetContainerType InContainerType,int32 InChunkID,const FString & InContainerName,int64 InSize,double InTime,const FString & InThreadName)
```

AST · строки 93–106

```
96 Инициализирует — : AssetPath(InAssetPath) , MountPoint(ExtractMountPoint(InAssetPath)) , ContainerType(InContainerType) , ChunkID(InChunkID) , ContainerName(InContainerName) , SizeBytes(InSize) , LoadTimestamp(InTime) , ThreadName(InThreadName)
105 Записывает в PathHash значение CityHash64(reinterpret_cast<const char*>(*AssetPath), AssetPath.Len() * sizeof(TCHAR))
```

<a id="sym-1239082"></a>

## FAssetReadInfo::ExtractMountPoint

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 108 · function

```
FString FAssetReadInfo::ExtractMountPoint(const FString & AssetPath)
```

AST · строки 108–124

```
112 Если (AssetPath.IsEmpty() || AssetPath[0] != TEXT('/'))
114   Возвращает TEXT("/Unknown/")
117 Объявляет — int32 SecondSlash = AssetPath.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, 1);
118 Если (SecondSlash != INDEX_NONE && SecondSlash > 1)
120   Возвращает AssetPath.Left(SecondSlash + 1)
123 Возвращает TEXT("/Unknown/")
```

<a id="sym-1239083"></a>

## FAssetReadInfo::GetContainerTypeString

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 126 · function

```
const TCHAR * FAssetReadInfo::GetContainerTypeString() const
```

Возвращает результат LexToString с аргументами ContainerType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает LexToString(ContainerType)
```

<a id="sym-1239084"></a>

## FAssetReadLogger::Get

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 131 · function

```
FAssetReadLogger & FAssetReadLogger::Get()
```

Границы Ctags · строки 131–135

```
133 Объявляет — static FAssetReadLogger Instance;
134 Возвращает Instance
```

<a id="sym-1239085"></a>

## FAssetReadLogger::FAssetReadLogger

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 137 · function

```
FAssetReadLogger::FAssetReadLogger()
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-1239086"></a>

## FAssetReadLogger::~FAssetReadLogger

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 141 · function

```
FAssetReadLogger::~FAssetReadLogger()
```

AST · строки 141–147

```
143 Если (bIsEnabled.load())
145   Вызывает Shutdown()
```

<a id="sym-1239087"></a>

## FAssetReadLogger::Initialize

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 152 · function

```
bool FAssetReadLogger::Initialize()
```

AST · строки 152–236

```
154 Объявляет — FString OutputPath;
155 Объявляет — bool bHasExplicitPath = FParse::Value(FCommandLine::Get(), TEXT("-LogAssetReads="), OutputPath);
156 Объявляет — bool bHasFlag = bHasExplicitPath || FParse::Param(FCommandLine::Get(), TEXT("LogAssetReads"));
158 Если (!bHasFlag)
160   Возвращает false
163 Если (bHasExplicitPath)
165   Записывает в OutputPath значение OutputPath.TrimQuotes()
166   Вызывает FPaths::NormalizeFilename(OutputPath)
167   Если (FPaths::IsRelative(OutputPath))
169     Записывает в OutputPath значение FPaths::ProjectSavedDir() / OutputPath
172 Иначе
174   Объявляет — FString Timestamp = FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S"));
175   Записывает в OutputPath значение FPaths::ProjectSavedDir() / TEXT("Profiling") / FString::Printf(TEXT("AssetReads_%s.csv"), *Timestamp)
178 Объявляет — FString OutputDir = FPaths::GetPath(OutputPath);
179 Если (!OutputDir.IsEmpty())
181   Если (!IFileManager::Get().MakeDirectory(*OutputDir, true))
183     Вызывает UE_LOG(LogAssetReadLogger, Error, TEXT("Failed to create output directory: %s"), *OutputDir)
184     Возвращает false
188 Записывает в OutputFilePath значение OutputPath
189 Записывает в StartTime значение FPlatformTime::Seconds()
191 Записывает в OutputFileArchive значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*OutputFilePath))
192 Если (!OutputFileArchive)
194   Вызывает UE_LOG(LogAssetReadLogger, Error, TEXT("Failed to create output file: %s"), *OutputFilePath)
195   Возвращает false
199 Вызывает WriteMetadataBlock()
201 Объявляет — FString Header = TEXT("AssetPath,MountPoint,ContainerType,ChunkID,ContainerName,SizeBytes,LoadTimestamp,Thread\n");
202 Объявляет — FTCHARToUTF8 HeaderUtf8(*Header);
203 Вызывает OutputFileArchive->Serialize(const_cast<ANSICHAR*>(HeaderUtf8.Get()), HeaderUtf8.Length())
204 Вызывает OutputFileArchive->Flush()
206 Вызывает bIsEnabled.store(true)
207 Вызывает RegisterAssetLoadingHooks()
209 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Asset read logging enabled. Output: %s"), *OutputFilePath)
210 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Tracking: Pak, IoStore (IAD/IAS), and Loose files"))
214 Записывает в EngineInitCompleteDelegateHandle значение FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([this]() { BackfillLoadedPackages(); FCoreDelegates::OnFEngineLoopInitComplete.Remove(EngineInitCompleteDelegateHandle); EngineInitCompleteDelegateHandle.Reset(); })
221 Ветка препроцессора — #if CSV_PROFILER
222   Если (FCsvProfiler* const CsvProfiler = FCsvProfiler::Get())
224     Вызывает CsvProfiler->OnCSVProfileEnd().AddLambda([]() { FAssetReadLogger& Logger = FAssetReadLogger::Get(); if (Logger.IsEnabled()) { Logger.AppendCSVMetadataStats(); } })
235 Возвращает true
```

<a id="sym-1239088"></a>

## FAssetReadLogger::Initialize::__anon23f634ce0302

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 215 · function

```
FAssetReadLogger::Initialize::__anon23f634ce0302()
```

Лямбда AST · строки 215–219

```
214 Захват лямбды — [this]
216 Вызывает BackfillLoadedPackages()
217 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(EngineInitCompleteDelegateHandle)
218 Вызывает EngineInitCompleteDelegateHandle.Reset()
```

<a id="sym-1239089"></a>

## FAssetReadLogger::Initialize::__anon23f634ce0402

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 225 · function

```
FAssetReadLogger::Initialize::__anon23f634ce0402()
```

Лямбда AST · строки 225–231

```
224 Захват лямбды — []
226 Объявляет — FAssetReadLogger& Logger = FAssetReadLogger::Get();
227 Если (Logger.IsEnabled())
229   Вызывает Logger.AppendCSVMetadataStats()
```

<a id="sym-1239090"></a>

## FAssetReadLogger::IsEnabled

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 238 · function

```
bool FAssetReadLogger::IsEnabled() const
```

Возвращает результат bIsEnabled.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает bIsEnabled.load()
```

<a id="sym-1239091"></a>

## FAssetReadLogger::LogAssetRead

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 245 · function

```
void FAssetReadLogger::LogAssetRead(const FString & AssetPath,EAssetContainerType ContainerType,int32 ChunkID,const FString & ContainerName,int64 SizeBytes,const FString & ThreadName)
```

AST · строки 245–289

```
249 Если (!bIsEnabled.load())
251   Завершает вызов без значения
254 Вызывает TotalReadsAttempted.fetch_add(1)
255 Объявляет — double CurrentTime = FPlatformTime::Seconds() - StartTime;
256 Объявляет — FString ActualThreadName = ThreadName.IsEmpty() ? GetCurrentThreadName() : ThreadName;
257 Объявляет — FAssetReadInfo AssetInfo(AssetPath, ContainerType, ChunkID, ContainerName, SizeBytes, CurrentTime, ActualThreadName);
259 Объявляет — bool bIsNewAsset = false;
261 Объявляет — FRWScopeLock WriteLock(AssetReadLock, SLT_Write);
263 Объявляет — bool bWasAlreadyInSet = false;
264 Вызывает UniqueAssetReads.Add(AssetInfo, &bWasAlreadyInSet)
266 Если (!bWasAlreadyInSet)
268   Записывает в bIsNewAsset значение true
269   Вызывает UniqueReadsLogged.fetch_add(1)
272   Объявляет — FAssetContainerStats& Stats = StatsByContainerType.FindOrAdd(ContainerType);
273   Операция — Stats.Count++
274   Обновляет Stats.TotalSize операцией += с SizeBytes
278 Если (bIsNewAsset)
280   Объявляет — FScopeLock FileLock(&OutputFileLock);
281   Если (OutputFileArchive)
283     Объявляет — FString Line = FormatCSVLine(AssetInfo) + TEXT("\n");
284     Объявляет — FTCHARToUTF8 LineUtf8(*Line);
285     Вызывает OutputFileArchive->Serialize(const_cast<ANSICHAR*>(LineUtf8.Get()), LineUtf8.Length())
286     Вызывает OutputFileArchive->Flush()
```

<a id="sym-1239092"></a>

## FAssetReadLogger::Shutdown

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 291 · function

```
void FAssetReadLogger::Shutdown()
```

AST · строки 291–341

```
293 Если (!bIsEnabled.load())
295   Завершает вызов без значения
298 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Shutting down asset read logger..."))
301 Если (IsInGameThread())
303   Вызывает SweepForMissedPackages()
306 Если (EngineInitCompleteDelegateHandle.IsValid())
308   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(EngineInitCompleteDelegateHandle)
309   Вызывает EngineInitCompleteDelegateHandle.Reset()
313 Вызывает UnregisterAssetLoadingHooks()
315 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Total read attempts: %lld"), TotalReadsAttempted.load())
316 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Unique assets logged: %lld"), UniqueReadsLogged.load())
318 Если (IsInGameThread())
320   Объявляет — int32 TrackableCount = CountLoadedPackages();
321   Объявляет — int64 CapturedCount = UniqueReadsLogged.load();
322   Объявляет — float CoveragePercent = TrackableCount > 0 ? (float)CapturedCount / (float)TrackableCount * 100.0f : 0.0f;
323   Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Final coverage: %lld captured / %d trackable packages (%.1f%%)"), CapturedCount, TrackableCount, CoveragePercent)
327 Вызывает PrintContainerStatistics()
330 Объявляет — FScopeLock FileLock(&OutputFileLock);
331 Если (OutputFileArchive)
333   Вызывает OutputFileArchive->Flush()
334   Вызывает OutputFileArchive->Close()
335   Вызывает OutputFileArchive.Reset()
336   Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Asset read log saved to: %s"), *OutputFilePath)
340 Вызывает bIsEnabled.store(false)
```

<a id="sym-1239093"></a>

## FAssetReadLogger::SweepAndFlushToFile

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 344 · function

```
void FAssetReadLogger::SweepAndFlushToFile()
```

AST · строки 344–376

```
346 Если (!bIsEnabled.load())
348   Завершает вызов без значения
351 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Flushing asset read logs to file..."))
353 Вызывает SweepForMissedPackages()
355 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Total read attempts: %lld"), TotalReadsAttempted.load())
356 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Unique assets logged: %lld"), UniqueReadsLogged.load())
358 Объявляет — int32 TrackableCount = CountLoadedPackages();
359 Объявляет — int64 CapturedCount = UniqueReadsLogged.load();
360 Объявляет — float CoveragePercent = TrackableCount > 0 ? (float)CapturedCount / (float)TrackableCount * 100.0f : 0.0f;
361 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Coverage: %lld captured / %d trackable packages in memory (%.1f%%)"), CapturedCount, TrackableCount, CoveragePercent)
364 Вызывает PrintContainerStatistics()
368 Объявляет — FScopeLock FileLock(&OutputFileLock);
369 Если (OutputFileArchive)
371   Вызывает OutputFileArchive->Flush()
375 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Flush complete. Logger still active."))
```

<a id="sym-1239094"></a>

## FAssetReadLogger::GetUniqueAssetCount

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 378 · function

```
int64 FAssetReadLogger::GetUniqueAssetCount() const
```

Возвращает результат UniqueReadsLogged.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает UniqueReadsLogged.load()
```

<a id="sym-1239095"></a>

## FAssetReadLogger::GetTotalReadAttempts

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 383 · function

```
int64 FAssetReadLogger::GetTotalReadAttempts() const
```

Возвращает результат TotalReadsAttempted.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает TotalReadsAttempted.load()
```

<a id="sym-1239096"></a>

## FAssetReadLogger::AppendCSVMetadataStats

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 390 · function

```
void FAssetReadLogger::AppendCSVMetadataStats() const
```

AST · строки 390–545

```
392 Ветка препроцессора — #if CSV_PROFILER
393   Если (!bIsEnabled.load())
395     Завершает вызов без значения
398   Объявляет — int64 TotalAssets = 0;
399   Объявляет — int64 TotalBytes = 0;
400   Объявляет — int64 LargestBytes = 0;
401   Объявляет — FString LargestPath;
402   Объявляет — int64 PreInitBytes = 0;
403   Объявляет — TSet<FString> UniqueContainerNames;
404   Объявляет — TSet<int32> UniqueChunkIDs;
405   Объявляет — TMap<EAssetContainerType, int64> AssetsByContainer;
406   Объявляет — TMap<EAssetContainerType, int64> BytesByContainer;
407   Объявляет — TMap<int32, int64> BytesByChunk;
410   Объявляет — FRWScopeLock ReadLock(AssetReadLock, SLT_ReadOnly);
412   Перебор — for (const FAssetReadInfo& Info : UniqueAssetReads)
414     Операция — TotalAssets++
415     Обновляет TotalBytes операцией += с Info.SizeBytes
417     Операция — AssetsByContainer.FindOrAdd(Info.ContainerType, 0)++
418     Обновляет BytesByContainer.FindOrAdd(Info.ContainerType, 0) операцией += с Info.SizeBytes
420     Если (!Info.ContainerName.IsEmpty())
422       Вызывает UniqueContainerNames.Add(Info.ContainerName)
424     Если (Info.ChunkID >= 0)
426       Вызывает UniqueChunkIDs.Add(Info.ChunkID)
427       Обновляет BytesByChunk.FindOrAdd(Info.ChunkID, 0) операцией += с Info.SizeBytes
430     Если (Info.SizeBytes > LargestBytes)
432       Записывает в LargestBytes значение Info.SizeBytes
433       Записывает в LargestPath значение Info.AssetPath
436     Если (Info.ThreadName == TEXT("PreInit"))
438       Обновляет PreInitBytes операцией += с Info.SizeBytes
443   Если (TotalAssets == 0)
445     Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("AppendCSVMetadataStats: no tracked reads, skipping CsvProfiler metadata push."))
446     Завершает вызов без значения
449   Объявляет — FCsvProfiler* const CsvProfiler = FCsvProfiler::Get();
450   Если (!CsvProfiler)
452     Вызывает UE_LOG(LogAssetReadLogger, Warning, TEXT("AppendCSVMetadataStats: CSV Profiler is null. Skipping..."))
453     Завершает вызов без значения
456   Объявляет — constexpr double BytesPerMB = 1048576.0;
457   Объявляет — auto BytesToMB = [](int64 Bytes) -> double { return static_cast<double>(Bytes) / BytesPerMB; };
459   Объявляет — const TCHAR* KeyPrefix = TEXT("assetreads_");
460   Объявляет — auto MakeKey = [KeyPrefix](const FString& Suffix) -> FString { return FString::Printf(TEXT("%s%s"), KeyPrefix, *Suffix); };
465   Объявляет — auto SetInt = [&MakeKey, CsvProfiler](const FString& Suffix, int64 Value) { const FString Key = MakeKey(Suffix); const FString Value64 = FString::Printf(TEXT("%lld"), Value); CsvProfiler->SetMetadata(*Key, *Value64); };
472   Объявляет — auto SetMB = [&MakeKey, CsvProfiler](const FString& Suffix, double Mb) { const FString Key = MakeKey(Suffix); const FString Value = FString::Printf(TEXT("%.1f"), Mb); CsvProfiler->SetMetadata(*Key, *Value); };
479   Объявляет — auto SetStr = [&MakeKey, CsvProfiler](const FString& Suffix, const FString& Value) { const FString Key = MakeKey(Suffix); CsvProfiler->SetMetadata(*Key, *Value); };
485   Вызывает SetInt(TEXT("totalAssets"), TotalAssets)
486   Вызывает SetMB(TEXT("totalMB"), BytesToMB(TotalBytes))
487   Вызывает SetInt(TEXT("uniqueContainers"), UniqueContainerNames.Num())
488   Вызывает SetInt(TEXT("uniqueChunks"), UniqueChunkIDs.Num())
490   Перебор — for (const TPair<EAssetContainerType, int64>& Pair : AssetsByContainer)
492     Объявляет — const FString TypeName(LexToString(Pair.Key));
493     Вызывает SetInt(FString::Printf(TEXT("%s_assets"), *TypeName), Pair.Value)
496   Перебор — for (const TPair<EAssetContainerType, int64>& Pair : BytesByContainer)
498     Объявляет — const FString TypeName(LexToString(Pair.Key));
499     Вызывает SetMB(FString::Printf(TEXT("%s_MB"), *TypeName), BytesToMB(Pair.Value))
502   Вызывает SetMB(TEXT("largestAssetMB"), BytesToMB(LargestBytes))
503   Вызывает SetStr(TEXT("largestAssetPath"), LargestPath)
505   Если (TotalBytes > 0)
507     Объявляет — const double PreInitPct = 100.0 * static_cast<double>(PreInitBytes) / static_cast<double>(TotalBytes);
508     Вызывает SetMB(TEXT("preinitPct"), PreInitPct)
511   Если (BytesByChunk.Num() > 0)
514     Объявляет — constexpr int32 TopN = 5;
515     Объявляет — TArray<TPair<int32, int64>> SortedChunks;
516     Вызывает SortedChunks.Reserve(BytesByChunk.Num())
517     Перебор — for (const TPair<int32, int64>& Pair : BytesByChunk)
519       Вызывает SortedChunks.Add(Pair)
521     Вызывает SortedChunks.Sort([](const TPair<int32, int64>& A, const TPair<int32, int64>& B) { return A.Value > B.Value; })
526     Объявляет — FString TopChunks;
527     Объявляет — const int32 Limit = FMath::Min(TopN, SortedChunks.Num());
528     Цикл — for (int32 i = 0; i < Limit; ++i)
530       Если (i > 0)
532         Обновляет TopChunks операцией += с TEXT(",")
534       Обновляет TopChunks операцией += с FString::Printf(TEXT("%d:%.1f"), SortedChunks[i].Key, BytesToMB(SortedChunks[i].Value))
536     Вызывает SetStr(TEXT("topChunks"), TopChunks)
539   Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("AppendCSVMetadataStats: pushed assets=%lld totalMB=%.1f containers=%d chunks=%d to CsvProfiler"), TotalAssets, BytesToMB(TotalBytes), UniqueContainerNames.Num(), UniqueChunkIDs.Num())
542   Ветка препроцессора — #else
543     Вызывает UE_LOG(LogAssetReadLogger, Warning, TEXT("AppendCSVMetadataStats: CsvProfiler disabled."))
```

<a id="sym-1239097"></a>

## FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0502

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 457 · function

```
double FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0502(int64 Bytes)
```

Лямбда AST · строки 457–457

```
457 Захват лямбды — []
457 Возвращает static_cast<double>(Bytes) / BytesPerMB
```

<a id="sym-1239098"></a>

## FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0602

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 461 · function

```
FString FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0602(const FString& Suffix)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [KeyPrefix]
462 Возвращает FString::Printf(TEXT("%s%s"), KeyPrefix, *Suffix)
```

<a id="sym-1239099"></a>

## FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0702

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 466 · function

```
FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0702(const FString& Suffix, int64 Value)
```

Лямбда AST · строки 466–470

```
465 Захват лямбды — [&MakeKey, CsvProfiler]
467 Объявляет — const FString Key = MakeKey(Suffix);
468 Объявляет — const FString Value64 = FString::Printf(TEXT("%lld"), Value);
469 Вызывает CsvProfiler->SetMetadata(*Key, *Value64)
```

<a id="sym-1239100"></a>

## FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0802

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 473 · function

```
FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0802(const FString& Suffix, double Mb)
```

Лямбда AST · строки 473–477

```
472 Захват лямбды — [&MakeKey, CsvProfiler]
474 Объявляет — const FString Key = MakeKey(Suffix);
475 Объявляет — const FString Value = FString::Printf(TEXT("%.1f"), Mb);
476 Вызывает CsvProfiler->SetMetadata(*Key, *Value)
```

<a id="sym-1239101"></a>

## FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0902

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 480 · function

```
FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0902(const FString& Suffix, const FString& Value)
```

Лямбда AST · строки 480–483

```
479 Захват лямбды — [&MakeKey, CsvProfiler]
481 Объявляет — const FString Key = MakeKey(Suffix);
482 Вызывает CsvProfiler->SetMetadata(*Key, *Value)
```

<a id="sym-1239102"></a>

## FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0a02

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 522 · function

```
FAssetReadLogger::AppendCSVMetadataStats::__anon23f634ce0a02(const TPair<int32, int64>& A, const TPair<int32, int64>& B)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — []
523 Возвращает A.Value > B.Value
```

<a id="sym-1239103"></a>

## FAssetReadLogger::RegisterAssetLoadingHooks

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 552 · function

```
void FAssetReadLogger::RegisterAssetLoadingHooks()
```

AST · строки 552–580

```
554 Записывает в PackageLoadedDelegateHandle значение FCoreUObjectDelegates::OnEndLoadPackage.AddRaw( this, &FAssetReadLogger::OnEndLoadPackage)
557 Записывает в SyncLoadPackageDelegateHandle значение FCoreDelegates::OnSyncLoadPackage.AddRaw( this, &FAssetReadLogger::OnSyncLoadPackageStarted)
561 Записывает в AsyncLoadPackageDelegateHandle значение FCoreDelegates::GetOnAsyncLoadPackage().AddRaw( this, &FAssetReadLogger::OnAsyncLoadPackageRequested)
565 Записывает в PakFileMountedDelegateHandle значение FCoreDelegates::GetOnPakFileMounted2().AddRaw( this, &FAssetReadLogger::OnPakFileMounted)
568 Если (FCoreInternalDelegates::GetCurrentlyMountedPaksDelegate().IsBound())
570   Объявляет — TArray<FMountedPakInfo> MountedPaks = FCoreInternalDelegates::GetCurrentlyMountedPaksDelegate().Execute();
571   Перебор — for (const FMountedPakInfo& PakInfo : MountedPaks)
573     Если (PakInfo.PakFile != nullptr)
575       Вызывает OnPakFileMounted(*PakInfo.PakFile)
578   Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Cached package mappings from %d already-mounted paks"), MountedPaks.Num())
```

<a id="sym-1239104"></a>

## FAssetReadLogger::UnregisterAssetLoadingHooks

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 582 · function

```
void FAssetReadLogger::UnregisterAssetLoadingHooks()
```

AST · строки 582–607

```
584 Если (PackageLoadedDelegateHandle.IsValid())
586   Вызывает FCoreUObjectDelegates::OnEndLoadPackage.Remove(PackageLoadedDelegateHandle)
587   Вызывает PackageLoadedDelegateHandle.Reset()
590 Если (SyncLoadPackageDelegateHandle.IsValid())
592   Вызывает FCoreDelegates::OnSyncLoadPackage.Remove(SyncLoadPackageDelegateHandle)
593   Вызывает SyncLoadPackageDelegateHandle.Reset()
596 Если (AsyncLoadPackageDelegateHandle.IsValid())
598   Вызывает FCoreDelegates::GetOnAsyncLoadPackage().Remove(AsyncLoadPackageDelegateHandle)
599   Вызывает AsyncLoadPackageDelegateHandle.Reset()
602 Если (PakFileMountedDelegateHandle.IsValid())
604   Вызывает FCoreDelegates::GetOnPakFileMounted2().Remove(PakFileMountedDelegateHandle)
605   Вызывает PakFileMountedDelegateHandle.Reset()
```

<a id="sym-1239105"></a>

## FAssetReadLogger::OnEndLoadPackage

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 613 · function

```
void FAssetReadLogger::OnEndLoadPackage(const FEndLoadPackageContext & Context)
```

AST · строки 613–659

```
615 Если (!bIsEnabled.load())
617   Завершает вызов без значения
620 Объявляет — TArray<FPackageLoadSnapshot> Snapshots;
621 Вызывает Snapshots.Reserve(Context.LoadedPackages.Num())
623 Перебор — for (UPackage* Package : Context.LoadedPackages)
625   Объявляет — FPackageLoadSnapshot Snap;
626   Если (!TryCapturePackageSnapshot(Package, Snap))
628     Переходит к следующей итерации — continue;
633   Объявляет — FScopeLock Lock(&AsyncLoadRequestLock);
634   Если (FString* FoundThread = AsyncLoadRequestThreads.Find(Snap.PackageName))
636     Записывает в Snap.ThreadName значение MoveTemp(*FoundThread)
637     Вызывает AsyncLoadRequestThreads.Remove(Snap.PackageName)
641   Если (Snap.ThreadName.IsEmpty())
643     Объявляет — bool bWasSyncLoad = false;
645     Объявляет — FScopeLock Lock(&PendingSyncLoadLock);
646     Если (PendingSyncLoadPackages.Contains(Snap.AssetPath))
648       Вызывает PendingSyncLoadPackages.Remove(Snap.AssetPath)
649       Записывает в bWasSyncLoad значение true
652     Записывает в Snap.ThreadName значение bWasSyncLoad ? TEXT("GameThread_Sync") : GetCurrentThreadName()
655   Вызывает Snapshots.Add(MoveTemp(Snap))
658 Вызывает ProcessSnapshots(MoveTemp(Snapshots))
```

<a id="sym-1239106"></a>

## FAssetReadLogger::TryCapturePackageSnapshot

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 664 · function

```
bool FAssetReadLogger::TryCapturePackageSnapshot(UPackage * Package,FPackageLoadSnapshot & OutSnapshot)
```

AST · строки 664–683

```
666 Если (Package == nullptr)
668   Возвращает false
671 Объявляет — FString AssetPath = Package->GetPathName();
672 Если (!IsTrackableAssetPath(AssetPath))
674   Возвращает false
677 Записывает в OutSnapshot.AssetPath значение MoveTemp(AssetPath)
678 Записывает в OutSnapshot.PackageName значение Package->GetName()
679 Записывает в OutSnapshot.LoadedPath значение Package->GetLoadedPath()
680 Записывает в OutSnapshot.PackageId значение Package->GetPackageId()
681 Записывает в OutSnapshot.PreloadedFileSize значение Package->GetFileSize()
682 Возвращает true
```

<a id="sym-1239107"></a>

## FAssetReadLogger::ProcessSnapshots

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 688 · function

```
void FAssetReadLogger::ProcessSnapshots(TArray<FPackageLoadSnapshot> Snapshots)
```

AST · строки 688–708

```
690 Перебор — for (const FPackageLoadSnapshot& Snap : Snapshots)
692   Если (!bIsEnabled.load())
694     Выходит из ближайшего цикла или switch — break;
697   Объявляет — FAssetContainerInfo ContainerInfo = DetectAssetContainer(Snap);
699   Объявляет — int64 SizeBytes = GetPackageSizeBytes(Snap);
700   Если (SizeBytes <= 0)
702     Переходит к следующей итерации — continue;
705   Вызывает LogAssetRead(Snap.AssetPath, ContainerInfo.Type, ContainerInfo.ChunkID, ContainerInfo.Name, SizeBytes, Snap.ThreadName)
```

<a id="sym-1239108"></a>

## FAssetReadLogger::OnSyncLoadPackageStarted

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 713 · function

```
void FAssetReadLogger::OnSyncLoadPackageStarted(const FString & PackageName)
```

AST · строки 713–731

```
715 Если (!bIsEnabled.load())
717   Завершает вызов без значения
720 Если (!IsTrackableAssetPath(PackageName))
722   Завершает вызов без значения
726 Объявляет — FScopeLock Lock(&PendingSyncLoadLock);
727 Вызывает PendingSyncLoadPackages.Add(PackageName)
730 Вызывает UE_LOG(LogAssetReadLogger, Verbose, TEXT("Sync load started: %s"), *PackageName)
```

<a id="sym-1239109"></a>

## FAssetReadLogger::DetectAssetContainer

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 737 · function

```
FAssetContainerInfo FAssetReadLogger::DetectAssetContainer(const FPackageLoadSnapshot & Snap) const
```

AST · строки 737–801

```
739 Объявляет — FString PackageFileName;
740 Если (!Snap.LoadedPath.IsEmpty())
742   Записывает в PackageFileName значение Snap.LoadedPath.GetLocalFullPath()
745 Если (PackageFileName.IsEmpty() && !Snap.PackageName.IsEmpty())
747   Вызывает FPackageName::DoesPackageExist(Snap.PackageName, &PackageFileName)
750 Если (PackageFileName.IsEmpty() && !Snap.PackageName.IsEmpty())
752   Объявляет — FString BaseFilename;
753   Если (FPackageName::TryConvertLongPackageNameToFilename(Snap.PackageName, BaseFilename))
755     Перебор — for (const TCHAR* Extension : { TEXT(".uasset"), TEXT(".umap") })
757       Объявляет — FString TestPath = BaseFilename + Extension;
758       Объявляет — IPlatformFile* PakPlatformFile = FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile"));
759       Если (PakPlatformFile && PakPlatformFile->FileExists(*TestPath))
761         Записывает в PackageFileName значение MoveTemp(TestPath)
762         Выходит из ближайшего цикла или switch — break;
766   Иначе
768     Записывает в PackageFileName значение Snap.PackageName
772 Если (!PackageFileName.IsEmpty())
774   Объявляет — FAssetContainerInfo PakInfo = GetPakContainerInfo(PackageFileName);
775   Если (PakInfo.bIsValid)
777     Возвращает PakInfo
780   Если (IFileManager::Get().FileExists(*PackageFileName))
782     Возвращает FAssetContainerInfo{ EAssetContainerType::LooseFile, -1, TEXT("Loose"), true }
791 Если (Snap.PackageId.IsValid() && FIoDispatcher::IsInitialized())
793   Объявляет — FAssetContainerInfo IoStoreInfo = GetIoStoreContainerInfo(Snap.PackageId, Snap.PackageName);
794   Если (IoStoreInfo.bIsValid)
796     Возвращает IoStoreInfo
800 Возвращает FAssetContainerInfo{EAssetContainerType::Unknown, -1, TEXT("Unknown"), false}
```

<a id="sym-1239110"></a>

## FAssetReadLogger::GetIoStoreContainerInfo

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 805 · function

```
FAssetContainerInfo FAssetReadLogger::GetIoStoreContainerInfo(FPackageId PackageId,const FString & PackageName) const
```

AST · строки 805–872

```
807 Если (!PackageId.IsValid() || !FIoDispatcher::IsInitialized())
809   Возвращает FAssetContainerInfo{EAssetContainerType::Unknown, -1, TEXT(""), false}
812 Объявляет — FIoChunkId ChunkId = CreatePackageDataChunkId(PackageId);
813 Объявляет — FIoDispatcher& IoDispatcher = FIoDispatcher::Get();
815 Если (!IoDispatcher.DoesChunkExist(ChunkId))
817   Возвращает FAssetContainerInfo{EAssetContainerType::Unknown, -1, TEXT(""), false}
821 Объявляет — FUtf8StringView IoContainerName;
822 Объявляет — TUtf8StringBuilder<256> FileName;
823 Вызывает FIoDispatcherInternal::GetFilename(ChunkId, FileName, IoContainerName)
824 Если (!IoContainerName.IsEmpty())
826   Объявляет — const FUtf8String Str(IoContainerName);
827   Объявляет — const FString PakFileName = StringCast<TCHAR>(*Str).Get();
828   Объявляет — const EAssetContainerType Type = DetermineIoStoreType(PakFileName);
829   Объявляет — const int32 Chunk = ExtractChunkIDFromPakFilename(PakFileName);
830   Если (Type == EAssetContainerType::IoStoreLocal)
832     Возвращает FAssetContainerInfo{EAssetContainerType::Pak, Chunk, PakFileName, true}
834   Иначе
836     Возвращает FAssetContainerInfo{Type, Chunk, PakFileName, true}
843 Объявляет — FAssetContainerInfo CachedInfo = LookupCachedContainerInfo(PackageName);
844 Если (CachedInfo.bIsValid)
846   Возвращает CachedInfo
851 Объявляет — EAssetContainerType ContainerType = EAssetContainerType::IoStoreLocal;
852 Объявляет — FString ContainerName = TEXT("IoStore");
854 Объявляет — FString LowerPackageName = PackageName.ToLower();
855 Если (LowerPackageName.Contains(TEXT("ondemand")) || LowerPackageName.Contains(TEXT("/oad/")))
857   Записывает в ContainerType значение EAssetContainerType::IoStoreOnDemand
858   Записывает в ContainerName значение TEXT("OnDemand")
860 Иначе
860   Если (LowerPackageName.Contains(TEXT("streaming")) || LowerPackageName.Contains(TEXT("/str/")))
862     Записывает в ContainerType значение EAssetContainerType::IoStoreStreaming
863     Записывает в ContainerName значение TEXT("Streaming")
866 Возвращает FAssetContainerInfo{ ContainerType, 0, ContainerName, true }
```

<a id="sym-1239111"></a>

## FAssetReadLogger::GetPakContainerInfo

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 877 · function

```
FAssetContainerInfo FAssetReadLogger::GetPakContainerInfo(const FString & PackageFileName) const
```

AST · строки 877–958

```
879 Объявляет — IPlatformFile* PakPlatformFile = FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile"));
880 Если (PakPlatformFile == nullptr)
882   Возвращает FAssetContainerInfo{EAssetContainerType::Unknown, -1, TEXT(""), false}
885 Объявляет — TArray<FString> PathsToTry;
886 Вызывает PathsToTry.Add(PackageFileName)
888 Объявляет — FString NormalizedPath = PackageFileName;
889 Вызывает FPaths::NormalizeFilename(NormalizedPath)
890 Если (NormalizedPath != PackageFileName)
892   Вызывает PathsToTry.Add(NormalizedPath)
895 Объявляет — FString StandardPath = PackageFileName;
896 Вызывает FPaths::MakeStandardFilename(StandardPath)
897 Если (StandardPath != PackageFileName && StandardPath != NormalizedPath)
899   Вызывает PathsToTry.Add(StandardPath)
902 Перебор — for (const FString& TestPath : PathsToTry)
904   Если (TestPath.IsEmpty())
906     Переходит к следующей итерации — continue;
909   Объявляет — FString PathToUse = TestPath;
912   Объявляет — FString AbsolutePath = PakPlatformFile->ConvertToAbsolutePathForExternalAppForRead(*PathToUse);
913   Объявляет — bool bExists = PakPlatformFile->FileExists(*PathToUse);
914   Если (!bExists)
916     Записывает в bExists значение PakPlatformFile->FileExists(*AbsolutePath)
917     Записывает в PathToUse значение AbsolutePath
920   Если (!bExists)
922     Переходит к следующей итерации — continue;
926   Объявляет — IPlatformFile& PhysicalPlatformFile = FPlatformFileManager::Get().GetPlatformPhysical();
927   Если (PhysicalPlatformFile.FileExists(*PathToUse))
929     Возвращает FAssetContainerInfo{EAssetContainerType::Unknown, -1, TEXT(""), false}
932   Объявляет — int32 ChunkID = 0;
933   Объявляет — FString PakFileName;
935   Объявляет — static const FString PakPrefix = TEXT("Pak: ");
936   Если (AbsolutePath.StartsWith(PakPrefix))
938     Объявляет — FString PathAfterPrefix = AbsolutePath.Mid(PakPrefix.Len());
939     Объявляет — int32 PakExtPos = PathAfterPrefix.Find(TEXT(".pak"), ESearchCase::IgnoreCase);
940     Если (PakExtPos != INDEX_NONE)
942       Объявляет — int32 PakEndPos = PakExtPos + 4;
943       Объявляет — FString FullPakPath = PathAfterPrefix.Left(PakEndPos);
944       Записывает в PakFileName значение FPaths::GetCleanFilename(FullPakPath)
945       Записывает в ChunkID значение ExtractChunkIDFromPakFilename(PakFileName)
949   Возвращает FAssetContainerInfo{ EAssetContainerType::Pak, ChunkID, PakFileName.IsEmpty() ? TEXT("PakFile") : PakFileName, true }
957 Возвращает FAssetContainerInfo{EAssetContainerType::Unknown, -1, TEXT(""), false}
```

<a id="sym-1239112"></a>

## FAssetReadLogger::DetermineIoStoreType

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 961 · function

```
EAssetContainerType FAssetReadLogger::DetermineIoStoreType(const FString & ContainerName) const
```

AST · строки 961–982

```
963 Объявляет — uint8 CachedFlags = GetCachedContainerFlags(ContainerName);
964 Если (IsOnDemandContainer(CachedFlags))
966   Возвращает EAssetContainerType::IoStoreOnDemand
969 Объявляет — FString LowerName = ContainerName.ToLower();
971 Если (LowerName.Contains(TEXT("ondemand")) || LowerName.Contains(TEXT("_oad")))
973   Возвращает EAssetContainerType::IoStoreOnDemand
976 Если (LowerName.Contains(TEXT("streaming")) || LowerName.Contains(TEXT("_str")))
978   Возвращает EAssetContainerType::IoStoreStreaming
981 Возвращает EAssetContainerType::IoStoreLocal
```

<a id="sym-1239113"></a>

## FAssetReadLogger::GetCachedContainerFlags

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 984 · function

```
uint8 FAssetReadLogger::GetCachedContainerFlags(const FString & ContainerName) const
```

AST · строки 984–1005

```
987 Объявляет — FRWScopeLock ReadLock(ContainerFlagsCacheLock, SLT_ReadOnly);
988 Если (const uint8* Found = ContainerFlagsCache.Find(ContainerName))
990   Возвращает *Found
994 Объявляет — FString BaseName = FPaths::GetBaseFilename(ContainerName);
995 Если (BaseName != ContainerName)
997   Объявляет — FRWScopeLock ReadLock(ContainerFlagsCacheLock, SLT_ReadOnly);
998   Если (const uint8* Found = ContainerFlagsCache.Find(BaseName))
1000     Возвращает *Found
1004 Возвращает 0
```

<a id="sym-1239114"></a>

## FAssetReadLogger::IsOnDemandContainer

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1007 · function

```
bool FAssetReadLogger::IsOnDemandContainer(uint8 Flags) const
```

AST · строки 1007–1011

```
1009 Объявляет — constexpr uint8 OnDemandFlag = 0x10;
1010 Возвращает (Flags & OnDemandFlag) != 0
```

<a id="sym-1239115"></a>

## FAssetReadLogger::ExtractChunkIDFromPakFilename

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1014 · function

```
int32 FAssetReadLogger::ExtractChunkIDFromPakFilename(const FString & FileName) const
```

AST · строки 1014–1048

```
1016 Объявляет — static const FString PakChunkPrefix = TEXT("pakchunk");
1017 Объявляет — int32 StartPos = FileName.Find(PakChunkPrefix, ESearchCase::IgnoreCase);
1019 Если (StartPos == INDEX_NONE)
1021   Возвращает 0
1024 Обновляет StartPos операцией += с PakChunkPrefix.Len()
1026 Объявляет — int32 EndPos = INDEX_NONE;
1027 Цикл — for (int32 i = StartPos; i < FileName.Len(); ++i)
1029   Объявляет — TCHAR C = FileName[i];
1030   Если (C == TEXT('-') || C == TEXT('.'))
1032     Записывает в EndPos значение i
1033     Выходит из ближайшего цикла или switch — break;
1035   Если (!FChar::IsDigit(C))
1037     Выходит из ближайшего цикла или switch — break;
1041 Если (EndPos == INDEX_NONE || EndPos <= StartPos)
1043   Возвращает 0
1046 Объявляет — FString ChunkString = FileName.Mid(StartPos, EndPos - StartPos);
1047 Возвращает FCString::Atoi(*ChunkString)
```

<a id="sym-1239116"></a>

## FAssetReadLogger::GetPackageSizeBytes

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1052 · function

```
int64 FAssetReadLogger::GetPackageSizeBytes(const FPackageLoadSnapshot & Snap) const
```

AST · строки 1052–1090

```
1054 Если (Snap.PreloadedFileSize > 0)
1056   Возвращает Snap.PreloadedFileSize
1059 Если (Snap.PackageId.IsValid() && FIoDispatcher::IsInitialized())
1061   Объявляет — FIoChunkId ChunkId = CreatePackageDataChunkId(Snap.PackageId);
1062   Объявляет — TIoStatusOr<uint64> ChunkSize = FIoDispatcher::Get().GetSizeForChunk(ChunkId);
1063   Если (ChunkSize.IsOk())
1065     Возвращает static_cast<int64>(ChunkSize.ValueOrDie())
1069 Объявляет — FString PackageFileName;
1070 Если (!Snap.LoadedPath.IsEmpty())
1072   Записывает в PackageFileName значение Snap.LoadedPath.GetLocalFullPath()
1075 Если (PackageFileName.IsEmpty() && !Snap.PackageName.IsEmpty())
1077   Вызывает FPackageName::DoesPackageExist(Snap.PackageName, &PackageFileName)
1080 Если (!PackageFileName.IsEmpty())
1082   Объявляет — int64 Size = IFileManager::Get().FileSize(*PackageFileName);
1083   Если (Size >= 0)
1085     Возвращает Size
1089 Возвращает 0
```

<a id="sym-1239117"></a>

## FAssetReadLogger::WriteMetadataBlock

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1094 · function

```
void FAssetReadLogger::WriteMetadataBlock()
```

AST · строки 1094–1150

```
1096 Если (!OutputFileArchive)
1098   Завершает вызов без значения
1101 Объявляет — const FString PlatformName(FPlatformProperties::PlatformName());
1102 Объявляет — FString EngineVersion = FEngineVersion::Current().ToString();
1104 Ветка препроцессора — #if UE_BUILD_DEBUG
1105   Объявляет — const TCHAR* BuildConfig = TEXT("Debug");
1106   Ветка препроцессора — #elif UE_BUILD_DEVELOPMENT
1107     Объявляет — const TCHAR* BuildConfig = TEXT("Development");
1108     Ветка препроцессора — #elif UE_BUILD_TEST
1109       Объявляет — const TCHAR* BuildConfig = TEXT("Test");
1110       Ветка препроцессора — #elif UE_BUILD_SHIPPING
1111         Объявляет — const TCHAR* BuildConfig = TEXT("Shipping");
1112         Ветка препроцессора — #else
1113           Объявляет — const TCHAR* BuildConfig = TEXT("Unknown");
1116 Объявляет — FString OSVersion = FPlatformMisc::GetOSVersion();
1117 Объявляет — const FString LogTimestamp = FDateTime::UtcNow().ToString(TEXT("%Y-%m-%dT%H:%M:%S"));
1119 Объявляет — auto SanitizeForJson = [](FString& Str) { Str.ReplaceInline(TEXT("\\"), TEXT("\\\\")); Str.ReplaceInline(TEXT("\""), TEXT("\\\"")); };
1125 Объявляет — FString SafePlatform = PlatformName;
1126 Объявляет — FString SafeEngineVer = EngineVersion;
1127 Объявляет — FString SafeOSVersion = OSVersion;
1128 Объявляет — FString SafeTimestamp = LogTimestamp;
1130 Вызывает SanitizeForJson(SafePlatform)
1131 Вызывает SanitizeForJson(SafeEngineVer)
1132 Вызывает SanitizeForJson(SafeOSVersion)
1133 Вызывает SanitizeForJson(SafeTimestamp)
1135 Объявляет — const FString MetadataLine = FString::Printf( TEXT("# METADATA: {\"platform\":\"%s\",\"engine_version\":\"%s\",\"build_config\":\"%s\",\"os_version\":\"%s\",\"log_timestamp\":\"%s\"}\n"), *SafePlatform, *SafeEngineVer, BuildConfig, *SafeOSVersion, *SafeTimestamp );
1144 Объявляет — FTCHARToUTF8 MetadataUtf8(*MetadataLine);
1145 Вызывает OutputFileArchive->Serialize(const_cast<ANSICHAR*>(MetadataUtf8.Get()), MetadataUtf8.Length())
1146 Вызывает OutputFileArchive->Flush()
1148 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Platform metadata: platform=%s engine=%s config=%s"), *PlatformName, *EngineVersion, BuildConfig)
```

<a id="sym-1239118"></a>

## FAssetReadLogger::WriteMetadataBlock::__anon23f634ce0b02

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1120 · function

```
FAssetReadLogger::WriteMetadataBlock::__anon23f634ce0b02(FString& Str)
```

Лямбда AST · строки 1120–1123

```
1119 Захват лямбды — []
1121 Вызывает Str.ReplaceInline(TEXT("\\"), TEXT("\\\\"))
1122 Вызывает Str.ReplaceInline(TEXT("\""), TEXT("\\\""))
```

<a id="sym-1239119"></a>

## FAssetReadLogger::FormatCSVLine

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1152 · function

```
FString FAssetReadLogger::FormatCSVLine(const FAssetReadInfo & Asset) const
```

AST · строки 1152–1163

```
1154 Возвращает FString::Printf(TEXT("%s,%s,%s,%d,%s,%lld,%.3f,%s"), *EscapeCSVField(Asset.AssetPath), *EscapeCSVField(Asset.MountPoint), Asset.GetContainerTypeString(), Asset.ChunkID, *EscapeCSVField(Asset.ContainerName), Asset.SizeBytes, Asset.LoadTimestamp, *EscapeCSVField(Asset.ThreadName))
```

<a id="sym-1239120"></a>

## FAssetReadLogger::EscapeCSVField

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1166 · function

```
FString FAssetReadLogger::EscapeCSVField(const FString & Field)
```

AST · строки 1166–1174

```
1168 Если (Field.Contains(TEXT(",")) || Field.Contains(TEXT("\"")) || Field.Contains(TEXT("\n")))
1170   Объявляет — FString Escaped = Field.Replace(TEXT("\""), TEXT("\"\""));
1171   Возвращает FString::Printf(TEXT("\"%s\""), *Escaped)
1173 Возвращает Field
```

<a id="sym-1239121"></a>

## FAssetReadLogger::GetCurrentThreadName

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1176 · function

```
FString FAssetReadLogger::GetCurrentThreadName()
```

AST · строки 1176–1194

```
1178 Если (IsInGameThread())
1180   Возвращает TEXT("GameThread")
1182 Объявляет — FRunnableThread* CurrentThread = FRunnableThread::GetRunnableThread();
1183 Если (CurrentThread)
1185   Объявляет — FString Name = CurrentThread->GetThreadName();
1186   Если (!Name.IsEmpty())
1188     Возвращает Name
1192 Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
1193 Возвращает FString::Printf(TEXT("Thread_%u"), ThreadId)
```

<a id="sym-1239122"></a>

## FAssetReadLogger::PrintContainerStatistics

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1196 · function

```
void FAssetReadLogger::PrintContainerStatistics() const
```

AST · строки 1196–1213

```
1198 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT(""))
1199 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Assets by container type:"))
1201 Объявляет — FRWScopeLock ReadLock(AssetReadLock, SLT_ReadOnly);
1203 Перебор — for (const auto& Pair : StatsByContainerType)
1205   Объявляет — const TCHAR* TypeName = LexToString(Pair.Key);
1206   Объявляет — const FAssetContainerStats& Stats = Pair.Value;
1208   Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("  %s: %d assets, %.2f MB"), TypeName, Stats.Count, (double)Stats.TotalSize / (1024.0 * 1024.0))
```

<a id="sym-1239123"></a>

## FAssetReadLogger::OnAsyncLoadPackageRequested

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1216 · function

```
void FAssetReadLogger::OnAsyncLoadPackageRequested(FStringView PackageName)
```

AST · строки 1216–1230

```
1218 Если (!bIsEnabled.load())
1220   Завершает вызов без значения
1223 Объявляет — FString PackageNameStr(PackageName);
1224 Объявляет — FString ThreadName = GetCurrentThreadName();
1227 Объявляет — FScopeLock Lock(&AsyncLoadRequestLock);
1228 Вызывает AsyncLoadRequestThreads.Add(MoveTemp(PackageNameStr), MoveTemp(ThreadName))
```

<a id="sym-1239124"></a>

## FAssetReadLogger::IsTrackableAssetPath

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1232 · function

```
bool FAssetReadLogger::IsTrackableAssetPath(const FString & AssetPath)
```

AST · строки 1232–1245

```
1234 Если (AssetPath.StartsWith(TEXT("/Temp/")) || AssetPath.StartsWith(TEXT("/Memory/")) || AssetPath.StartsWith(TEXT("/Script/")) || AssetPath.StartsWith(TEXT("/Engine/Transient")) || AssetPath == TEXT("None") || AssetPath.IsEmpty())
1241   Возвращает false
1244 Возвращает true
```

<a id="sym-1239125"></a>

## FAssetReadLogger::BackfillLoadedPackages

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1250 · function

```
void FAssetReadLogger::BackfillLoadedPackages()
```

AST · строки 1250–1281

```
1252 Вызывает check(IsInGameThread())
1254 Если (!bIsEnabled.load())
1256   Завершает вызов без значения
1259 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Backfilling already-loaded packages..."))
1261 Объявляет — TArray<FPackageLoadSnapshot> Snapshots;
1262 Объявляет — int32 SkippedCount = 0;
1264 Вызывает ForEachObjectOfClass(UPackage::StaticClass(), [&Snapshots, &SkippedCount](UObject* Obj) { FPackageLoadSnapshot Snap; if (!TryCapturePackageSnapshot(Cast<UPackage>(Obj), Snap)) { SkippedCount++; return; } Snap.ThreadName = TEXT("PreInit"); Snapshots.Add(MoveTemp(Snap)); })
1276 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Backfill: processing %d packages (%d skipped)"), Snapshots.Num(), SkippedCount)
1280 Вызывает ProcessSnapshots(MoveTemp(Snapshots))
```

<a id="sym-1239126"></a>

## FAssetReadLogger::BackfillLoadedPackages::__anon23f634ce0c02

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1265 · function

```
FAssetReadLogger::BackfillLoadedPackages::__anon23f634ce0c02(UObject* Obj)
```

Лямбда AST · строки 1265–1274

```
1264 Захват лямбды — [&Snapshots, &SkippedCount]
1266 Объявляет — FPackageLoadSnapshot Snap;
1267 Если (!TryCapturePackageSnapshot(Cast<UPackage>(Obj), Snap))
1269   Операция — SkippedCount++
1270   Завершает вызов без значения
1272 Записывает в Snap.ThreadName значение TEXT("PreInit")
1273 Вызывает Snapshots.Add(MoveTemp(Snap))
```

<a id="sym-1239127"></a>

## FAssetReadLogger::SweepForMissedPackages

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1286 · function

```
void FAssetReadLogger::SweepForMissedPackages()
```

AST · строки 1286–1330

```
1288 Вызывает check(IsInGameThread())
1289 Если (!bIsEnabled.load())
1291   Завершает вызов без значения
1294 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Sweeping for missed packages..."))
1296 Объявляет — TArray<FPackageLoadSnapshot> Snapshots;
1297 Объявляет — int32 AlreadyTrackedCount = 0;
1299 Вызывает ForEachObjectOfClass(UPackage::StaticClass(), [this, &Snapshots, &AlreadyTrackedCount](UObject* Obj) { FPackageLoadSnapshot Snap; if (!TryCapturePackageSnapshot(Cast<UPackage>(Obj), Snap)) { return; } // Cheap PathHash dedup on GameThread avoids allocating snapshots for already-tracked packages. // LogAssetRead still dedupes authoritatively, so a race here is harmless — just redundant work. uint64 PathHash = CityHash64(reinterpret_cast<const char*>(*Snap.AssetPath), Snap.AssetPath.Len() * sizeof(TCHAR)); { FRWScopeLock ReadLock(AssetReadLock, SLT_ReadOnly); FAssetReadInfo LookupInfo; LookupInfo.PathHash = PathHash; if (UniqueAssetReads.Contains(LookupInfo)) { AlreadyTrackedCount++; return; } } Snap.ThreadName = TEXT("Sweep"); Snapshots.Add(MoveTemp(Snap)); })
1325 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Sweep: processing %d new packages, %d already tracked"), Snapshots.Num(), AlreadyTrackedCount)
1329 Вызывает ProcessSnapshots(MoveTemp(Snapshots))
```

<a id="sym-1239128"></a>

## FAssetReadLogger::SweepForMissedPackages::__anon23f634ce0d02

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1300 · function

```
FAssetReadLogger::SweepForMissedPackages::__anon23f634ce0d02(UObject* Obj)
```

Лямбда AST · строки 1300–1323

```
1299 Захват лямбды — [this, &Snapshots, &AlreadyTrackedCount]
1301 Объявляет — FPackageLoadSnapshot Snap;
1302 Если (!TryCapturePackageSnapshot(Cast<UPackage>(Obj), Snap))
1304   Завершает вызов без значения
1309 Объявляет — uint64 PathHash = CityHash64(reinterpret_cast<const char*>(*Snap.AssetPath), Snap.AssetPath.Len() * sizeof(TCHAR));
1311 Объявляет — FRWScopeLock ReadLock(AssetReadLock, SLT_ReadOnly);
1312 Объявляет — FAssetReadInfo LookupInfo;
1313 Записывает в LookupInfo.PathHash значение PathHash
1314 Если (UniqueAssetReads.Contains(LookupInfo))
1316   Операция — AlreadyTrackedCount++
1317   Завершает вызов без значения
1321 Записывает в Snap.ThreadName значение TEXT("Sweep")
1322 Вызывает Snapshots.Add(MoveTemp(Snap))
```

<a id="sym-1239129"></a>

## FAssetReadLogger::CountLoadedPackages

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1332 · function

```
int32 FAssetReadLogger::CountLoadedPackages() const
```

AST · строки 1332–1355

```
1334 Объявляет — int32 TotalCount = 0;
1335 Объявляет — int32 TrackableCount = 0;
1337 Вызывает ForEachObjectOfClass(UPackage::StaticClass(), [&TotalCount, &TrackableCount](UObject* Obj) { TotalCount++; UPackage* Package = Cast<UPackage>(Obj); if (Package) { FString AssetPath = Package->GetPathName(); if (IsTrackableAssetPath(AssetPath)) { TrackableCount++; } } })
1351 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Total UPackage objects in memory: %d (%d trackable)"), TotalCount, TrackableCount)
1354 Возвращает TrackableCount
```

<a id="sym-1239130"></a>

## FAssetReadLogger::CountLoadedPackages::__anon23f634ce0e02

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1338 · function

```
FAssetReadLogger::CountLoadedPackages::__anon23f634ce0e02(UObject* Obj)
```

Лямбда AST · строки 1338–1349

```
1337 Захват лямбды — [&TotalCount, &TrackableCount]
1339 Операция — TotalCount++
1340 Объявляет — UPackage* Package = Cast<UPackage>(Obj);
1341 Если (Package)
1343   Объявляет — FString AssetPath = Package->GetPathName();
1344   Если (IsTrackableAssetPath(AssetPath))
1346     Операция — TrackableCount++
```

<a id="sym-1239131"></a>

## FAssetReadLogger::OnPakFileMounted

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1359 · function

```
void FAssetReadLogger::OnPakFileMounted(const IPakFile & PakFile)
```

AST · строки 1359–1446

```
1361 Если (!bIsEnabled.load())
1363   Завершает вызов без значения
1366 Объявляет — const FString& PakFileName = PakFile.PakGetPakFilename();
1367 Объявляет — const FString PakBaseName = FPaths::GetCleanFilename(PakFileName);
1368 Объявляет — const int32 ChunkID = PakFile.PakGetPakchunkIndex();
1369 Объявляет — EAssetContainerType ContainerType = DetermineIoStoreType(PakBaseName);
1370 Объявляет — const FString& MountPoint = PakFile.PakGetMountPoint();
1372 Объявляет — FString TocPath = FPaths::ChangeExtension(PakFileName, TEXT(".utoc"));
1373 Если (FPaths::FileExists(TocPath))
1375   Объявляет — FIoStoreTocResource TocResource;
1376   Объявляет — FIoStatus Status = FIoStoreTocResource::Read(*TocPath, EIoStoreTocReadOptions::ReadTocMeta, TocResource);
1377   Если (Status.IsOk())
1379     Объявляет — EIoContainerFlags Flags = TocResource.Header.ContainerFlags;
1380     Объявляет — FString ContainerName = FPaths::GetBaseFilename(TocPath);
1383     Объявляет — FRWScopeLock WriteLock(ContainerFlagsCacheLock, SLT_Write);
1384     Вызывает ContainerFlagsCache.Add(ContainerName, static_cast<uint8>(Flags))
1387     Если (EnumHasAnyFlags(Flags, EIoContainerFlags::OnDemand))
1389       Записывает в ContainerType значение EAssetContainerType::IoStoreOnDemand
1390       Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Container %s has OnDemand flag - marking as IAD"), *ContainerName)
1395 Вызывает UE_LOG(LogAssetReadLogger, Verbose, TEXT("Caching package mappings for pak: %s (Chunk %d, Mount: %s)"), *PakBaseName, ChunkID, *MountPoint)
1398 Объявляет — FCachedContainerInfo CachedInfo;
1399 Записывает в CachedInfo.ContainerName значение PakBaseName
1400 Записывает в CachedInfo.ChunkID значение ChunkID
1401 Записывает в CachedInfo.Type значение (ContainerType == EAssetContainerType::IoStoreLocal) ? EAssetContainerType::Pak : ContainerType
1403 Объявляет — int32 CachedCount = 0;
1405 Операция — class FPakVisitor : public IPlatformFile::FDirectoryVisitor { public: FAssetReadLogger* Owner; const FCachedContainerInfo* Info; const FString* MountPointPtr; int32* CountPtr; virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if (!bIsDirectory) { FString FullPath = *MountPointPtr / FilenameOrDirectory; FullPath.ToLowerInline(); FPaths::NormalizeFilename(FullPath); int32 OutIndex; if(FullPath.FindLastChar('.', OutIndex)) { FullPath = FullPath.Left(OutIndex); } { FRWScopeLock WriteLock(Owner->PackageContainerCacheLock, SLT_Write); Owner->PackageToContainerCache.Add(FullPath, *Info); } (*CountPtr)++; } return true; } }
1437 Объявляет — FPakVisitor Visitor;
1438 Записывает в Visitor.Owner значение this
1439 Записывает в Visitor.Info значение &CachedInfo
1440 Записывает в Visitor.MountPointPtr значение &MountPoint
1441 Записывает в Visitor.CountPtr значение &CachedCount
1443 Вызывает PakFile.PakVisitPrunedFilenames(Visitor)
1445 Вызывает UE_LOG(LogAssetReadLogger, Log, TEXT("Cached %d package mappings from pak: %s"), CachedCount, *PakBaseName)
```

<a id="sym-1239132"></a>

## FAssetReadLogger::OnPakFileMounted::FPakVisitor::Visit

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1413 · function

```
bool FAssetReadLogger::OnPakFileMounted::FPakVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 1413–1434

```
1415 Если (!bIsDirectory)
1417   Объявляет — FString FullPath = *MountPointPtr / FilenameOrDirectory;
1418   Вызывает FullPath.ToLowerInline()
1419   Вызывает FPaths::NormalizeFilename(FullPath)
1421   Объявляет — int32 OutIndex;
1422   Если (FullPath.FindLastChar('.', OutIndex))
1424     Записывает в FullPath значение FullPath.Left(OutIndex)
1428   Объявляет — FRWScopeLock WriteLock(Owner->PackageContainerCacheLock, SLT_Write);
1429   Вызывает Owner->PackageToContainerCache.Add(FullPath, *Info)
1431   Операция — (*CountPtr)++
1433 Возвращает true
```

<a id="sym-1239133"></a>

## FAssetReadLogger::LookupCachedContainerInfo

Source/Runtime/CoreUObject/Private/Misc/AssetReadLogger.cpp, строка 1448 · function

```
FAssetContainerInfo FAssetReadLogger::LookupCachedContainerInfo(const FString & PackageName) const
```

AST · строки 1448–1472

```
1450 Объявляет — FString PackageFilePath;
1451 Если (!FPackageName::TryConvertLongPackageNameToFilename(PackageName, PackageFilePath))
1453   Возвращает FAssetContainerInfo{EAssetContainerType::Unknown, -1, TEXT(""), false}
1456 Объявляет — FString FullPath = PackageFilePath;
1457 Вызывает FullPath.ToLowerInline()
1458 Вызывает FPaths::NormalizeFilename(FullPath)
1460 Объявляет — FRWScopeLock ReadLock(PackageContainerCacheLock, SLT_ReadOnly);
1461 Если (const FCachedContainerInfo* CachedInfo = PackageToContainerCache.Find(FullPath))
1463   Возвращает FAssetContainerInfo{ CachedInfo->Type, CachedInfo->ChunkID, CachedInfo->ContainerName, true }
1471 Возвращает FAssetContainerInfo{EAssetContainerType::Unknown, -1, TEXT(""), false}
```

<a id="sym-1239134"></a>

## IAssetRegistryInterface::GetPtr

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 18 · function

```
IAssetRegistryInterface * IAssetRegistryInterface::GetPtr()
```

AST · строки 18–21

```
20 Возвращает Default
```

<a id="sym-1239135"></a>

## UE::AssetRegistry::FFiltering::SetSkipClasses

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 36 · function

```
void UE::AssetRegistry::FFiltering::SetSkipClasses(const TSet<FTopLevelAssetPath> & InSkipUncookedClasses,const TSet<FTopLevelAssetPath> & InSkipCookedClasses)
```

AST · строки 36–42

```
38 Записывает в bInitializedSkipClasses значение true
39 Объявляет — UE::TWriteScopeLock WriteLock(SkipClassesLock);
40 Записывает в SkipUncookedClasses значение InSkipUncookedClasses
41 Записывает в SkipCookedClasses значение InSkipCookedClasses
```

<a id="sym-1239136"></a>

## UE::AssetRegistry::FFiltering::InitializeShouldSkipAsset

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 44 · function

```
void UE::AssetRegistry::FFiltering::InitializeShouldSkipAsset()
```

AST · строки 44–58

```
46 Если (!bInitializedSkipClasses)
52   Объявляет — UE::TWriteScopeLock WriteLock(SkipClassesLock);
53   Вызывает Utils::PopulateSkipClasses(SkipUncookedClasses, SkipCookedClasses)
56   Записывает в bInitializedSkipClasses значение true
```

<a id="sym-1239137"></a>

## UE::AssetRegistry::Utils::ShouldSkipAsset

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 65 · function

```
bool UE::AssetRegistry::Utils::ShouldSkipAsset(const FTopLevelAssetPath & AssetClass,uint32 PackageFlags,const TSet<FTopLevelAssetPath> & InSkipUncookedClasses,const TSet<FTopLevelAssetPath> & InSkipCookedClasses)
```

AST · строки 65–79

```
67 Если (PackageFlags & PKG_ContainsNoAsset)
69   Возвращает true
72 Объявляет — const bool bIsCooked = (PackageFlags & PKG_FilterEditorOnly);
73 Если ((bIsCooked && InSkipCookedClasses.Contains(AssetClass)) || (!bIsCooked && InSkipUncookedClasses.Contains(AssetClass)))
76   Возвращает true
78 Возвращает false
```

<a id="sym-1239138"></a>

## UE::AssetRegistry::Utils::ShouldSkipAsset

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 81 · function

```
bool UE::AssetRegistry::Utils::ShouldSkipAsset(const UObject * InAsset,const TSet<FTopLevelAssetPath> & InSkipUncookedClasses,const TSet<FTopLevelAssetPath> & InSkipCookedClasses)
```

AST · строки 81–93

```
83 Если (!InAsset)
85   Возвращает false
87 Объявляет — UPackage* Package = InAsset->GetPackage();
88 Если (!Package)
90   Возвращает false
92 Возвращает ShouldSkipAsset(InAsset->GetClass()->GetClassPathName(), Package->GetPackageFlags(), InSkipUncookedClasses, InSkipCookedClasses)
```

<a id="sym-1239139"></a>

## UE::AssetRegistry::Utils::PopulateSkipClasses

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 95 · function

```
void UE::AssetRegistry::Utils::PopulateSkipClasses(TSet<FTopLevelAssetPath> & OutSkipUncookedClasses,TSet<FTopLevelAssetPath> & OutSkipCookedClasses)
```

AST · строки 95–149

```
97 Объявляет — const FName NAME_EnginePackage(GetScriptPackageNameEngine());
98 Объявляет — UPackage* EnginePackage = Cast<UPackage>(StaticFindObjectFast(UPackage::StaticClass(), nullptr, NAME_EnginePackage));
100 Вызывает OutSkipUncookedClasses.Reset()
102 Объявляет — const FName NAME_BlueprintGeneratedClass(GetClassNameBlueprintGeneratedClass());
103 Объявляет — UClass* BlueprintGeneratedClass = nullptr;
104 Если (EnginePackage)
106   Записывает в BlueprintGeneratedClass значение Cast<UClass>(StaticFindObjectFast(UClass::StaticClass(), EnginePackage, NAME_BlueprintGeneratedClass))
108 Если (!BlueprintGeneratedClass)
110   Вызывает UE_LOGF(LogCore, Warning, "Could not find BlueprintGeneratedClass; will not be able to filter uncooked BPGC")
112 Иначе
114   Вызывает OutSkipUncookedClasses.Add(BlueprintGeneratedClass->GetClassPathName())
115   Цикл — for (TObjectIterator<UClass> It; It; ++It)
117     Если (It->IsChildOf(BlueprintGeneratedClass) && !It->HasAnyClassFlags(CLASS_Abstract))
119       Вызывает OutSkipUncookedClasses.Add(It->GetClassPathName())
125 Вызывает OutSkipCookedClasses.Reset()
127 Объявляет — const FName NAME_Blueprint(GetClassNameBlueprint());
128 Объявляет — UClass* BlueprintClass = nullptr;
129 Если (EnginePackage)
131   Записывает в BlueprintClass значение Cast<UClass>(StaticFindObjectFast(UClass::StaticClass(), EnginePackage, NAME_Blueprint))
133 Если (!BlueprintClass)
135   Вызывает UE_LOGF(LogCore, Warning, "Could not find BlueprintClass; will not be able to filter cooked BP")
137 Иначе
139   Вызывает OutSkipCookedClasses.Add(BlueprintClass->GetClassPathName())
140   Цикл — for (TObjectIterator<UClass> It; It; ++It)
142     Если (It->IsChildOf(BlueprintClass) && !It->HasAnyClassFlags(CLASS_Abstract))
144       Вызывает OutSkipCookedClasses.Add(It->GetClassPathName())
```

<a id="sym-1239140"></a>

## UE::AssetRegistry::FFiltering::ShouldSkipAsset

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 154 · function

```
bool UE::AssetRegistry::FFiltering::ShouldSkipAsset(const FTopLevelAssetPath & AssetClass,uint32 PackageFlags)
```

AST · строки 154–168

```
156 Ветка препроцессора — #if WITH_ENGINE && WITH_EDITOR
161   Вызывает InitializeShouldSkipAsset()
163   Объявляет — UE::TReadScopeLock ReadLock(SkipClassesLock);
164   Возвращает Utils::ShouldSkipAsset(AssetClass, PackageFlags, SkipUncookedClasses, SkipCookedClasses)
165   Ветка препроцессора — #else
166     Возвращает false
```

<a id="sym-1239141"></a>

## UE::AssetRegistry::FFiltering::ShouldSkipAsset

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 170 · function

```
bool UE::AssetRegistry::FFiltering::ShouldSkipAsset(const UObject * InAsset)
```

AST · строки 170–182

```
172 Если (!InAsset)
174   Возвращает false
176 Объявляет — UPackage* Package = InAsset->GetPackage();
177 Если (!Package)
179   Возвращает false
181 Возвращает ShouldSkipAsset(InAsset->GetClass()->GetClassPathName(), Package->GetPackageFlags())
```

<a id="sym-1239142"></a>

## UE::AssetRegistry::FFiltering::MarkDirty

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 184 · function

```
void UE::AssetRegistry::FFiltering::MarkDirty()
```

AST · строки 184–189

```
186 Ветка препроцессора — #if WITH_ENGINE && WITH_EDITOR
187   Записывает в bInitializedSkipClasses значение false
```

<a id="sym-1239143"></a>

## UE::AssetRegistry::GetScriptPackageNameCoreUObject

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 201 · function

```
FName UE::AssetRegistry::GetScriptPackageNameCoreUObject()
```

AST · строки 201–204

```
203 Возвращает ScriptPackageNameCoreUObject
```

<a id="sym-1239144"></a>

## UE::AssetRegistry::GetScriptPackageNameEngine

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 205 · function

```
FName UE::AssetRegistry::GetScriptPackageNameEngine()
```

AST · строки 205–208

```
207 Возвращает ScriptPackageNameEngine
```

<a id="sym-1239145"></a>

## UE::AssetRegistry::GetScriptPackageNameBlueprintGraph

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 209 · function

```
FName UE::AssetRegistry::GetScriptPackageNameBlueprintGraph()
```

AST · строки 209–212

```
211 Возвращает ScriptPackageNameBlueprintGraph
```

<a id="sym-1239146"></a>

## UE::AssetRegistry::GetScriptPackageNameUnrealEd

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 213 · function

```
FName UE::AssetRegistry::GetScriptPackageNameUnrealEd()
```

AST · строки 213–216

```
215 Возвращает ScriptPackageNameUnrealEd
```

<a id="sym-1239147"></a>

## UE::AssetRegistry::GetClassNameObject

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 217 · function

```
FName UE::AssetRegistry::GetClassNameObject()
```

AST · строки 217–220

```
219 Возвращает ClassNameObject
```

<a id="sym-1239148"></a>

## UE::AssetRegistry::GetClassNameObjectRedirector

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 221 · function

```
FName UE::AssetRegistry::GetClassNameObjectRedirector()
```

AST · строки 221–224

```
223 Возвращает ClassNameObjectRedirector
```

<a id="sym-1239149"></a>

## UE::AssetRegistry::GetClassNameBlueprintCore

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 225 · function

```
FName UE::AssetRegistry::GetClassNameBlueprintCore()
```

AST · строки 225–228

```
227 Возвращает ClassNameBlueprintCore
```

<a id="sym-1239150"></a>

## UE::AssetRegistry::GetClassNameBlueprint

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 229 · function

```
FName UE::AssetRegistry::GetClassNameBlueprint()
```

AST · строки 229–232

```
231 Возвращает ClassNameBlueprint
```

<a id="sym-1239151"></a>

## UE::AssetRegistry::GetClassNameBlueprintGeneratedClass

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 233 · function

```
FName UE::AssetRegistry::GetClassNameBlueprintGeneratedClass()
```

AST · строки 233–236

```
235 Возвращает ClassNameBlueprintGeneratedClass
```

<a id="sym-1239152"></a>

## UE::AssetRegistry::GetClassPathObject

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 237 · function

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathObject()
```

AST · строки 237–240

```
239 Возвращает FTopLevelAssetPath(GetScriptPackageNameCoreUObject(), GetClassNameObject())
```

<a id="sym-1239153"></a>

## UE::AssetRegistry::GetClassPathObjectRedirector

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 241 · function

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathObjectRedirector()
```

AST · строки 241–244

```
243 Возвращает FTopLevelAssetPath(GetScriptPackageNameCoreUObject(), GetClassNameObjectRedirector())
```

<a id="sym-1239154"></a>

## UE::AssetRegistry::GetClassPathBlueprintCore

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 245 · function

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathBlueprintCore()
```

AST · строки 245–248

```
247 Возвращает FTopLevelAssetPath(GetScriptPackageNameEngine(), GetClassNameBlueprintCore())
```

<a id="sym-1239155"></a>

## UE::AssetRegistry::GetClassPathBlueprint

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 249 · function

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathBlueprint()
```

AST · строки 249–252

```
251 Возвращает FTopLevelAssetPath(GetScriptPackageNameEngine(), GetClassNameBlueprint())
```

<a id="sym-1239156"></a>

## UE::AssetRegistry::GetClassPathBlueprintGeneratedClass

Source/Runtime/CoreUObject/Private/Misc/AssetRegistryInterface.cpp, строка 253 · function

```
FTopLevelAssetPath UE::AssetRegistry::GetClassPathBlueprintGeneratedClass()
```

AST · строки 253–256

```
255 Возвращает FTopLevelAssetPath(GetScriptPackageNameEngine(), GetClassNameBlueprintGeneratedClass())
```

<a id="sym-1239157"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChunkDependencyInfo,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1239158"></a>

## ChunkDependencyInfo::BuildTopologicallySortedArray

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 16 · function

```
TArray<int32> ChunkDependencyInfo::BuildTopologicallySortedArray(const FChunkDependencyTreeNode * RootNode)
```

AST · строки 16–44

```
18 Объявляет — TArray<int32> OutArray;
19 Если (!RootNode)
21   Возвращает OutArray
23 Объявляет — TQueue<const FChunkDependencyTreeNode*> Nodes;
24 Вызывает Nodes.Enqueue(RootNode)
26 Объявляет — TSet<const FChunkDependencyTreeNode*> ProcessedNodes;
27 Объявляет — const FChunkDependencyTreeNode* CurrentNode = nullptr;
28 Цикл с условием — while (!Nodes.IsEmpty())
30   Вызывает Nodes.Dequeue(CurrentNode)
31   Если (ProcessedNodes.Contains(CurrentNode))
33     Переходит к следующей итерации — continue;
35   Вызывает ProcessedNodes.Add(CurrentNode)
36   Вызывает OutArray.Add(CurrentNode->ChunkID)
37   Перебор — for (const FChunkDependencyTreeNode& ChildNode : CurrentNode->ChildNodes)
39     Вызывает Nodes.Enqueue(&ChildNode)
43 Возвращает OutArray
```

<a id="sym-1239159"></a>

## UChunkDependencyInfo::UChunkDependencyInfo

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 47 · function

```
UChunkDependencyInfo::UChunkDependencyInfo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 47–51

```
48 Инициализирует — : Super(ObjectInitializer)
50 Записывает в CachedHighestChunk значение -1
```

<a id="sym-1239160"></a>

## UChunkDependencyInfo::GetOrBuildChunkDependencyGraph

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 53 · function

```
const FChunkDependencyTreeNode * UChunkDependencyInfo::GetOrBuildChunkDependencyGraph(int32 HighestChunk,bool bForceRebuild)
```

AST · строки 53–64

```
55 Если (HighestChunk > CachedHighestChunk)
57   Возвращает BuildChunkDependencyGraph(HighestChunk)
59 Иначе
59   Если (bForceRebuild)
61     Возвращает BuildChunkDependencyGraph(CachedHighestChunk)
63 Возвращает &RootTreeNode
```

<a id="sym-1239161"></a>

## UChunkDependencyInfo::BuildChunkDependencyGraph

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 66 · function

```
const FChunkDependencyTreeNode * UChunkDependencyInfo::BuildChunkDependencyGraph(int32 HighestChunk)
```

AST · строки 66–123

```
69 Записывает в RootTreeNode.ChunkID значение 0
70 Вызывает RootTreeNode.ChildNodes.Reset(0)
72 Вызывает ChildToParentMap.Reset()
73 Вызывает ChildToParentMap.Add(0)
74 Записывает в CachedHighestChunk значение HighestChunk
77 Цикл — for (int32 DepIndex = DependencyArray.Num() - 1; DepIndex >= 0; DepIndex --)
79   Объявляет — const FChunkDependency& Dep = DependencyArray[DepIndex];
80   Если (Dep.ChunkID > HighestChunk)
82     Записывает в HighestChunk значение Dep.ChunkID
84   Если (Dep.ParentChunkID > HighestChunk)
86     Записывает в HighestChunk значение Dep.ParentChunkID
88   Если (Dep.ChunkID == Dep.ParentChunkID || !ensureMsgf(Dep.ChunkID != 0, TEXT("Primary chunk 0 must not have a parent chunk, but ParentChunkID=%d was specified. This creates a cyclic dependency."), Dep.ParentChunkID))
92     Вызывает DependencyArray.RemoveAtSwap(DepIndex)
96 Цикл — for (int32 i = 1; i <= HighestChunk; ++i)
98   Если (!DependencyArray.FindByPredicate([=](const FChunkDependency& RHS){ return i == RHS.ChunkID; }))
100     Объявляет — FChunkDependency Dep;
101     Записывает в Dep.ChunkID значение i
102     Записывает в Dep.ParentChunkID значение 0
103     Вызывает DependencyArray.Add(Dep)
107 Вызывает DependencyArray.StableSort([](const FChunkDependency& LHS, const FChunkDependency& RHS) { return LHS.ChunkID < RHS.ChunkID; })
108 Цикл — for (int32 i = 0; i < DependencyArray.Num() - 1;)
110   Если (DependencyArray[i] == DependencyArray[i + 1])
112     Вызывает DependencyArray.RemoveAt(i + 1)
114   Иначе
116     Операция — ++i
120 Вызывает AddChildrenRecursive(RootTreeNode, DependencyArray, TSet<int32>())
121 Записывает в TopologicallySortedChunks значение ChunkDependencyInfo::BuildTopologicallySortedArray(&RootTreeNode)
122 Возвращает &RootTreeNode
```

<a id="sym-1239162"></a>

## UChunkDependencyInfo::BuildChunkDependencyGraph::__anon7d4d76f60102

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 98 · function

```
UChunkDependencyInfo::BuildChunkDependencyGraph::__anon7d4d76f60102(const FChunkDependency& RHS)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [=]
98 Возвращает i == RHS.ChunkID
```

<a id="sym-1239163"></a>

## UChunkDependencyInfo::BuildChunkDependencyGraph::__anon7d4d76f60202

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 107 · function

```
UChunkDependencyInfo::BuildChunkDependencyGraph::__anon7d4d76f60202(const FChunkDependency& LHS, const FChunkDependency& RHS)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Возвращает LHS.ChunkID < RHS.ChunkID
```

<a id="sym-1239164"></a>

## UChunkDependencyInfo::PostInitProperties

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 125 · function

```
void UChunkDependencyInfo::PostInitProperties()
```

AST · строки 125–151

```
127 Вызывает Super::PostInitProperties()
131 Объявляет — TArray<FString> DeprecatedDependencyStrings;
132 Если (GConfig->GetArray(TEXT("/Script/UnrealEd.ChunkDependencyInfo"), TEXT("DependencyArray"), DeprecatedDependencyStrings, GEngineIni))
134   Вызывает UE_LOGF(LogChunkDependencyInfo, Warning, "Configuration [/Script/UnrealEd.ChunkDependencyInfo]:DependencyArray is deprecated since UE 5.8; Use [/Script/CoreUObject.ChunkDependencyInfo]:DependencyArray instead!")
135   Если (DependencyArray.IsEmpty())
137     Объявляет — UScriptStruct* StructType = FChunkDependency::StaticStruct();
138     Перебор — for (const FString& Entry : DeprecatedDependencyStrings)
140       Вызывает StructType->ImportText(*Entry, &DependencyArray.AddDefaulted_GetRef(), nullptr, PPF_None, GLog, StructType->GetName())
143   Иначе
145     Вызывает UE_LOGF(LogChunkDependencyInfo, Error, "Conflict between deprecated config [/Script/UnrealEd.ChunkDependencyInfo]:DependencyArray (Size=%d) and new config [/Script/CoreUObject.ChunkDependencyInfo]:DependencyArray (Size=%d)", DeprecatedDependencyStrings.Num(), DependencyArray.Num())
```

<a id="sym-1239165"></a>

## UChunkDependencyInfo::AddChildrenRecursive

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 153 · function

```
void UChunkDependencyInfo::AddChildrenRecursive(FChunkDependencyTreeNode & Node,TArray<FChunkDependency> & DepInfo,TSet<int32> Parents)
```

AST · строки 153–174

```
155 Если (Parents.Num() > 0)
157   Вызывает ChildToParentMap.FindOrAdd(Node.ChunkID).Append(Parents)
160 Вызывает Parents.Add(Node.ChunkID)
161 Объявляет — auto ChildNodeIndices = DepInfo.FilterByPredicate( [&](const FChunkDependency& RHS) { return Node.ChunkID == RHS.ParentChunkID; });
166 Перебор — for (const auto& ChildIndex : ChildNodeIndices)
168   Вызывает Node.ChildNodes.Add(FChunkDependencyTreeNode(ChildIndex.ChunkID))
170 Перебор — for (auto& Child : Node.ChildNodes)
172   Вызывает AddChildrenRecursive(Child, DepInfo, Parents)
```

<a id="sym-1239166"></a>

## UChunkDependencyInfo::AddChildrenRecursive::__anon7d4d76f60302

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 163 · function

```
UChunkDependencyInfo::AddChildrenRecursive::__anon7d4d76f60302(const FChunkDependency& RHS)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [&]
164 Возвращает Node.ChunkID == RHS.ParentChunkID
```

<a id="sym-1239167"></a>

## UChunkDependencyInfo::RemoveRedundantChunks

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 176 · function

```
void UChunkDependencyInfo::RemoveRedundantChunks(TArray<int32> & ChunkIDs) const
```

AST · строки 176–194

```
178 Цикл — for (int32 ChunkIndex = ChunkIDs.Num() - 1; ChunkIndex >= 0; ChunkIndex--)
180   Объявляет — const TSet<int32>* FoundParents = ChildToParentMap.Find(ChunkIDs[ChunkIndex]);
182   Если (FoundParents)
184     Перебор — for (int32 ParentChunk : *FoundParents)
186       Если (ChunkIDs.Contains(ParentChunk))
188         Вызывает ChunkIDs.RemoveAt(ChunkIndex)
189         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1239168"></a>

## UChunkDependencyInfo::FindHighestSharedChunk

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 196 · function

```
int32 UChunkDependencyInfo::FindHighestSharedChunk(const TArray<int32> & ChunkIDs) const
```

AST · строки 196–243

```
198 Объявляет — TArray<int32> TestChunkIds;
199 Вызывает TestChunkIds.Append(ChunkIDs)
200 Вызывает Algo::Sort(TestChunkIds)
201 Вызывает TestChunkIds.SetNum(Algo::Unique(TestChunkIds))
203 Перебор — for (int32 ChunkId : TestChunkIds)
205   Если (!ChildToParentMap.Contains(ChunkId))
207     Возвращает INDEX_NONE
211 Если (TestChunkIds.Num() == 0)
213   Возвращает INDEX_NONE
215 Если (TestChunkIds.Num() == 1)
217   Возвращает TestChunkIds[0]
220 Объявляет — TSet<int32> CommonParentSet;
221 Вызывает CommonParentSet.Append(ChildToParentMap[TestChunkIds[0]])
222 Вызывает CommonParentSet.Add(TestChunkIds[0])
224 Цикл — for (int32 Index = 1; Index < TestChunkIds.Num(); Index++)
226   Объявляет — TSet<int32> OtherSet;
227   Вызывает OtherSet.Append(ChildToParentMap[TestChunkIds[Index]])
228   Вызывает OtherSet.Add(TestChunkIds[Index])
229   Записывает в CommonParentSet значение CommonParentSet.Intersect(OtherSet)
232 Объявляет — int32 HighestIndex = INDEX_NONE;
233 Перебор — for (int32 ChunkId : CommonParentSet)
235   Записывает в HighestIndex значение FMath::Max(HighestIndex, TopologicallySortedChunks.IndexOfByKey(ChunkId))
237 Если (HighestIndex == INDEX_NONE)
239   Вызывает UE_LOGF(LogChunkDependencyInfo, Error, "Unable to find parent.")
240   Возвращает 0
242 Возвращает TopologicallySortedChunks[HighestIndex]
```

<a id="sym-1239169"></a>

## UChunkDependencyInfo::GetChunkDependencies

Source/Runtime/CoreUObject/Private/Misc/ChunkDependencyInfo.cpp, строка 245 · function

```
void UChunkDependencyInfo::GetChunkDependencies(const int32 InChunk,TSet<int32> & OutChunkDependencies) const
```

AST · строки 245–251

```
247 Если (const TSet<int32>* Parents = ChildToParentMap.Find(InChunk))
249   Вызывает OutChunkDependencies.Append(*Parents)
```

<a id="sym-1239170"></a>

## UE::CoreUObject::Private::DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 144 · prototype

```
UE::CoreUObject::Private::DEFINE_LOG_CATEGORY_STATIC(PluginHandlerLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1239171"></a>

## UE::CoreUObject::Private::PluginHandler::Install

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 148 · function

```
void UE::CoreUObject::Private::PluginHandler::Install()
```

Передаёт управление UE::PluginManager::Private::SetCoreUObjectPluginManager с аргументами GPluginHandler. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает UE::PluginManager::Private::SetCoreUObjectPluginManager(GPluginHandler)
```

<a id="sym-1239172"></a>

## UE::CoreUObject::Private::HandlePossibleAssetLeaks

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 155 · function

```
void UE::CoreUObject::Private::HandlePossibleAssetLeaks(const TSet<FString> & PluginNames)
```

AST с фрагментами · строки 155–305

```
157 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(HandlePossibleAssetLeaks)
160 Ветка препроцессора — #if !UE_BUILD_SHIPPING
161   Ветка препроцессора — #if WITH_EDITOR
162     Объявляет — const int32 LeakedAssetSeverity = GLeakedAssetTrace_EditorSeverity >= 0 ? GLeakedAssetTrace_EditorSeverity : GLeakedAssetTrace_Severity;
163     Ветка препроцессора — #else
164       Объявляет — const int32 LeakedAssetSeverity = GLeakedAssetTrace_EditorSeverity >= 0 && IsRunningCommandlet() ? GLeakedAssetTrace_EditorSeverity : GLeakedAssetTrace_Severity;
166   Ветка препроцессора — #else
167     Объявляет — const int32 LeakedAssetSeverity = GLeakedAssetTrace_Severity;
169 Объявляет — const bool bFindLeakedPackages = GVerifyUnload && (LeakedAssetSeverity != 0 || GRenameLeakedPackages);
170 Если (!bFindLeakedPackages)
172   Завершает вызов без значения
175 Объявляет — TArray<UPackage*> LeakedPackages;
178 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PackageLoop)
179 Объявляет — FPermanentObjectPoolExtents PermanentPool;
180 Вызывает ForEachObjectOfClass(UPackage::StaticClass(), [&](UObject* Obj) { if (UPackage* Package = CastChecked<UPackage>(Obj, ECastCheckedType::NullAllowed)) { if (PermanentPool.Contains(Package)) { return; } FNameBuilder NameBuffer(Package->GetFName()); FStringView PluginNameOfPackage = FPathViews::GetMountPointNameFromPath(NameBuffer.ToView()); if (PluginNames.ContainsByHash(GetTypeHash(PluginNameOfPackage), PluginNameOfPackage)) { LeakedPackages.Add(Package); } } })
198 Если (LeakedPackages.Num() == 0)
200   Завершает вызов без значения
203 Ветка препроцессора — #if WITH_LOW_LEVEL_TESTS
204   Если (bEnsureOnLeakedPackages)
206     Вызывает check(LeakedPackages.Num() == 0)
210 Если (LeakedAssetSeverity != 0)
212   Объявляет — EPrintStaleReferencesOptions Options = EPrintStaleReferencesOptions::None;
213   Выбор ветви — switch (LeakedAssetSeverity)
215     Ветка 3
216       Записывает в Options значение EPrintStaleReferencesOptions::Fatal
217       Выходит из ближайшего цикла или switch — break;
218     Ветка 2
219       Записывает в Options значение EPrintStaleReferencesOptions::Ensure | EPrintStaleReferencesOptions::Error
220       Выходит из ближайшего цикла или switch — break;
221     Ветка 1
222     Ветка default
223       Записывает в Options значение EPrintStaleReferencesOptions::Error
224       Выходит из ближайшего цикла или switch — break;
227   Если (GLeakedAssetTrace_TraceMode == 0)
229     Обновляет Options операцией |= с EPrintStaleReferencesOptions::Minimal
234   Вызывает check(IsInGameThread())
236   Объявляет — TSet<UObject*> ObjectsThatHadStandaloneCleared;
237   Объявляет — TArray<UObject*> ObjectsInPackage;
239   Объявляет — TArray<UPackage*> PackagesToSearchFor;
240   Объявляет — TMap<FString, int32> PackageCountPerMountPoint;
241   Вызывает PackageCountPerMountPoint.Reserve(PluginNames.Num())
242   Перебор — for (UPackage* Package : LeakedPackages)
244     Вызывает ObjectsInPackage.Reset()
248     Вызывает GetObjectsWithPackage(Package, ObjectsInPackage, EGetObjectsFlags::None)
250     Перебор — for (UObject* Object : ObjectsInPackage)
252       Если (Object->HasAnyFlags(RF_Standalone))
254         Вызывает Object->ClearFlags(RF_Standalone)
255         Вызывает ObjectsThatHadStandaloneCleared.Add(Object)
259     Объявляет — const FNameBuilder PackageName(Package->GetFName());
260     Объявляет — const FString MountPointName(FPathViews::GetMountPointNameFromPath(PackageName.ToView()));
262     Если (PackageCountPerMountPoint.FindOrAdd(MountPointName)++ < GLeakedAssetTrace_MaxReportCount)
264       Вызывает PackagesToSearchFor.Add(Package)
268   Объявляет — const int32 OmittedCount = FMath::Max(0, LeakedPackages.Num() - PackagesToSearchFor.Num());
269   Вызывает UE_LOGF(PluginHandlerLog, Display, "Searching for references to %d leaked packages (%d omitted for speed)", LeakedPackages.Num(), OmittedCount)
270   Объявляет — TArray<FString> ReferenceChains = FReferenceChainSearch::FindAndPrintStaleReferencesToObjects(MakeArrayView((UObject**)PackagesToSearchFor.GetData(), PackagesToSearchFor.Num()), Options);
272   Объявляет — IPluginManager& Manager = IPluginManager::Get();
273   Если (Manager.OnLeakedPackagesFound().IsBound())
275     Вызывает Manager.OnLeakedPackagesFound().Broadcast(PackageCountPerMountPoint)
278   Перебор — for (UObject* Object : ObjectsThatHadStandaloneCleared)
280     Вызывает Object->SetFlags(RF_Standalone)
285 Перебор — for (UPackage* Package : LeakedPackages)
287   Вызывает UE_LOGF(PluginHandlerLog, Warning, "Marking leaking package %ls as Garbage", *Package->GetName())
288   Вызывает ForEachObjectWithPackage(Package, [](UObject* Object) { Object->MarkAsGarbage(); return true; }, EGetObjectsFlags::None)
294   Вызывает Package->MarkAsGarbage()
296   Если (!UObject::IsGarbageEliminationEnabled() #if WITH_LOW_LEVEL_TESTS || GRenameLeakedPackages #endif )
302     Вызывает UE::Object::RenameLeakedPackage(Package)
```

<a id="sym-1239173"></a>

## UE::CoreUObject::Private::HandlePossibleAssetLeaks::__anon77b865710102

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 181 · function

```
UE::CoreUObject::Private::HandlePossibleAssetLeaks::__anon77b865710102(UObject* Obj)
```

Лямбда AST · строки 181–195

```
180 Захват лямбды — [&]
182 Если (UPackage* Package = CastChecked<UPackage>(Obj, ECastCheckedType::NullAllowed))
184   Если (PermanentPool.Contains(Package))
186     Завершает вызов без значения
188   Объявляет — FNameBuilder NameBuffer(Package->GetFName());
189   Объявляет — FStringView PluginNameOfPackage = FPathViews::GetMountPointNameFromPath(NameBuffer.ToView());
190   Если (PluginNames.ContainsByHash(GetTypeHash(PluginNameOfPackage), PluginNameOfPackage))
192     Вызывает LeakedPackages.Add(Package)
```

<a id="sym-1239174"></a>

## UE::CoreUObject::Private::HandlePossibleAssetLeaks::__anon77b865710202

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 289 · function

```
UE::CoreUObject::Private::HandlePossibleAssetLeaks::__anon77b865710202(UObject* Object)
```

Лямбда AST · строки 289–292

```
288 Захват лямбды — []
290 Вызывает Object->MarkAsGarbage()
291 Возвращает true
```

<a id="sym-1239175"></a>

## UE::CoreUObject::Private::PluginHandler::OnPluginLoad

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 307 · function

```
void UE::CoreUObject::Private::PluginHandler::OnPluginLoad(IPlugin & Plugin)
```

AST · строки 307–313

```
309 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("CoreUObjectPluginManager OnPluginLoad")
310 Вызывает check(IsInGameThread())
312 Вызывает DeferredPluginsToGC.Remove(Plugin.GetName())
```

<a id="sym-1239176"></a>

## UE::CoreUObject::Private::PluginHandler::OnPluginUnload

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 315 · function

```
void UE::CoreUObject::Private::PluginHandler::OnPluginUnload(IPlugin & Plugin)
```

AST · строки 315–326

```
317 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("CoreUObjectPluginManager OnPluginUnload")
318 Вызывает check(IsInGameThread())
320 Вызывает DeferredPluginsToGC.Add(Plugin.GetName())
322 Если (SuppressGCRefCount == 0)
324   Вызывает DeferGCUntilSafe()
```

<a id="sym-1239177"></a>

## UE::CoreUObject::Private::PluginHandler::SuppressPluginUnloadGC

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 328 · function

```
void UE::CoreUObject::Private::PluginHandler::SuppressPluginUnloadGC()
```

AST · строки 328–333

```
330 Вызывает check(IsInGameThread())
332 Операция — ++SuppressGCRefCount
```

<a id="sym-1239178"></a>

## UE::CoreUObject::Private::PluginHandler::ResumePluginUnloadGC

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 335 · function

```
void UE::CoreUObject::Private::PluginHandler::ResumePluginUnloadGC()
```

AST · строки 335–351

```
337 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("CoreUObjectPluginManager ResumePluginUnloadGC")
338 Вызывает check(IsInGameThread())
340 Операция — --SuppressGCRefCount
342 Вызывает ensure(SuppressGCRefCount >= 0)
344 Если (SuppressGCRefCount == 0)
346   Если (!DeferredPluginsToGC.IsEmpty())
348     Вызывает DeferGCUntilSafe()
```

<a id="sym-1239179"></a>

## UE::CoreUObject::Private::PluginHandler::DeferGCUntilSafe

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 353 · function

```
void UE::CoreUObject::Private::PluginHandler::DeferGCUntilSafe()
```

AST · строки 353–372

```
355 Если (!DeferredGCDelegate.IsValid())
357   Записывает в DeferredGCDelegate значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float){ const bool bPerformFullPurge = true; if (GLeakDetectorRunGCTwice) { // Run GC twice, first time to destroy objects holding StreambleHandles // and second time to clear stale objects inside StreamableManager CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true); } CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, bPerformFullPurge); HandlePossibleAssetLeaks(DeferredPluginsToGC); DeferredPluginsToGC.Empty(); DeferredGCDelegate.Reset(); return false; }))
```

<a id="sym-1239180"></a>

## UE::CoreUObject::Private::PluginHandler::DeferGCUntilSafe::__anon77b865710302

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.cpp, строка 357 · function

```
UE::CoreUObject::Private::PluginHandler::DeferGCUntilSafe::__anon77b865710302(float)
```

Лямбда AST · строки 357–370

```
357 Захват лямбды — [this]
358 Объявляет — const bool bPerformFullPurge = true;
359 Если (GLeakDetectorRunGCTwice)
363   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, true)
365 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, bPerformFullPurge)
366 Вызывает HandlePossibleAssetLeaks(DeferredPluginsToGC)
367 Вызывает DeferredPluginsToGC.Empty()
368 Вызывает DeferredGCDelegate.Reset()
369 Возвращает false
```

<a id="sym-1239181"></a>

## UE::CoreUObject::Private::PluginHandler::Install

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.h, строка 14 · prototype

```
void UE::CoreUObject::Private::PluginHandler::Install()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239171)

<a id="sym-1239182"></a>

## UE::CoreUObject::Private::PluginHandler::OnPluginLoad

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.h, строка 16 · prototype

```
void UE::CoreUObject::Private::PluginHandler::OnPluginLoad(IPlugin & Plugin)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239175)

<a id="sym-1239183"></a>

## UE::CoreUObject::Private::PluginHandler::OnPluginUnload

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.h, строка 17 · prototype

```
void UE::CoreUObject::Private::PluginHandler::OnPluginUnload(IPlugin & Plugin)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239176)

<a id="sym-1239184"></a>

## UE::CoreUObject::Private::PluginHandler::SuppressPluginUnloadGC

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.h, строка 19 · prototype

```
void UE::CoreUObject::Private::PluginHandler::SuppressPluginUnloadGC()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239177)

<a id="sym-1239185"></a>

## UE::CoreUObject::Private::PluginHandler::ResumePluginUnloadGC

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.h, строка 20 · prototype

```
void UE::CoreUObject::Private::PluginHandler::ResumePluginUnloadGC()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239178)

<a id="sym-1239186"></a>

## UE::CoreUObject::Private::PluginHandler::~PluginHandler

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.h, строка 22 · prototype

```
UE::CoreUObject::Private::PluginHandler::~PluginHandler()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1239187"></a>

## UE::CoreUObject::Private::PluginHandler::DeferGCUntilSafe

Source/Runtime/CoreUObject/Private/Misc/CoreUObjectPluginManager.h, строка 26 · prototype

```
void UE::CoreUObject::Private::PluginHandler::DeferGCUntilSafe()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239179)

<a id="sym-1239188"></a>

## CombineDataValidationResults

Source/Runtime/CoreUObject/Private/Misc/DataValidation.cpp, строка 16 · function

```
EDataValidationResult CombineDataValidationResults(EDataValidationResult Result1,EDataValidationResult Result2)
```

AST · строки 16–42

```
31 Если (Result1 == EDataValidationResult::Invalid || Result2 == EDataValidationResult::Invalid)
33   Возвращает EDataValidationResult::Invalid
36 Если (Result1 == EDataValidationResult::Valid || Result2 == EDataValidationResult::Valid)
38   Возвращает EDataValidationResult::Valid
41 Возвращает EDataValidationResult::NotValidated
```

<a id="sym-1239189"></a>

## FDataValidationContext::AddMessage

Source/Runtime/CoreUObject/Private/Misc/DataValidation.cpp, строка 44 · function

```
void FDataValidationContext::AddMessage(TSharedRef<FTokenizedMessage> InMessage)
```

AST · строки 44–60

```
46 Выбор ветви — switch(InMessage->GetSeverity())
48   Ветка EMessageSeverity::Error
49     Операция — ++NumErrors
50     Выходит из ближайшего цикла или switch — break;
51   Ветка EMessageSeverity::Warning
52   Ветка EMessageSeverity::PerformanceWarning
53     Операция — ++NumWarnings
54     Выходит из ближайшего цикла или switch — break;
55   Ветка EMessageSeverity::Info
56   Ветка default
57     Выходит из ближайшего цикла или switch — break;
59 Вызывает Issues.Emplace(InMessage)
```

<a id="sym-1239190"></a>

## FDataValidationContext::AddMessage

Source/Runtime/CoreUObject/Private/Misc/DataValidation.cpp, строка 62 · function

```
TSharedRef<FTokenizedMessage> FDataValidationContext::AddMessage(const FAssetData & ForAsset,EMessageSeverity::Type InSeverity,FText InText)
```

AST · строки 62–75

```
64 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(InSeverity);
65 Если (ForAsset.IsValid())
67   Вызывает Message->AddToken(FAssetDataToken::Create(ForAsset))
69 Если (!InText.IsEmpty())
71   Вызывает Message->AddText(InText)
73 Вызывает AddMessage(Message)
74 Возвращает Message
```

<a id="sym-1239191"></a>

## FDataValidationContext::AddMessage

Source/Runtime/CoreUObject/Private/Misc/DataValidation.cpp, строка 77 · function

```
TSharedRef<FTokenizedMessage> FDataValidationContext::AddMessage(EMessageSeverity::Type InSeverity,FText InText)
```

AST · строки 77–82

```
79 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(InSeverity, InText);
80 Вызывает AddMessage(Message)
81 Возвращает Message
```

<a id="sym-1239192"></a>

## FDataValidationContext::SplitIssues

Source/Runtime/CoreUObject/Private/Misc/DataValidation.cpp, строка 84 · function

```
void FDataValidationContext::SplitIssues(TArray<FText> & Warnings,TArray<FText> & Errors,TArray<TSharedRef<FTokenizedMessage>> * Messages) const
```

AST · строки 84–118

```
86 Перебор — for (const FIssue& Issue : GetIssues())
88   Если (Issue.Severity == EMessageSeverity::Error || Issue.Severity == EMessageSeverity::Warning)
90     Объявляет — FText Message = Issue.Message;
91     Если (Issue.TokenizedMessage)
93       Записывает в Message значение Issue.TokenizedMessage->ToText()
96     Если (Issue.Severity == EMessageSeverity::Error)
98       Вызывает Errors.Add(MoveTemp(Message))
100     Иначе
100       Если (Issue.Severity == EMessageSeverity::Warning)
102         Вызывает Warnings.Add(MoveTemp(Message))
106   Если (Messages)
108     Если (Issue.TokenizedMessage)
110       Вызывает Messages->Add(Issue.TokenizedMessage.ToSharedRef())
112     Иначе
114       Вызывает Messages->Add(FTokenizedMessage::Create(Issue.Severity, Issue.Message))
```

<a id="sym-1239193"></a>

## UE::DataValidation::IFixer::CreateToken

Source/Runtime/CoreUObject/Private/Misc/DataValidation/Fixer.cpp, строка 12 · function

```
TSharedRef<FFixToken> UE::DataValidation::IFixer::CreateToken(const FText & Label)
```

AST · строки 12–15

```
14 Возвращает FFixToken::Create(FText::Format(LOCTEXT("SingleFix", "Fix: {0}"), Label), AsShared(), 0)
```

<a id="sym-1239194"></a>

## FEditorPathHelper::IsEnabled

Source/Runtime/CoreUObject/Private/Misc/EditorPathHelper.cpp, строка 17 · function

```
bool FEditorPathHelper::IsEnabled()
```

AST · строки 17–20

```
19 Возвращает GIsEditorPathFeatureEnabled
```

<a id="sym-1239195"></a>

## FEditorPathHelper::GetEditorPathOwner

Source/Runtime/CoreUObject/Private/Misc/EditorPathHelper.cpp, строка 22 · function

```
UObject * FEditorPathHelper::GetEditorPathOwner(const UObject * InObject)
```

AST · строки 22–33

```
24 Если (IsEnabled() && InObject)
26   Если (IEditorPathObjectInterface* EditorPathObject = InObject->GetImplementingOuter<IEditorPathObjectInterface>())
28     Возвращает EditorPathObject->GetEditorPathOwner()
32 Возвращает nullptr
```

<a id="sym-1239196"></a>

## FEditorPathHelper::IsInEditorPath

Source/Runtime/CoreUObject/Private/Misc/EditorPathHelper.cpp, строка 35 · function

```
bool FEditorPathHelper::IsInEditorPath(const UObject * InEditorPathOwner,const UObject * InObject)
```

AST · строки 35–51

```
37 Если (InEditorPathOwner)
39   Цикл с условием — while (UObject* CurrentEditorPathOwner = FEditorPathHelper::GetEditorPathOwner(InObject))
41     Если (CurrentEditorPathOwner == InEditorPathOwner)
43       Возвращает true
46     Записывает в InObject значение CurrentEditorPathOwner
50 Возвращает false
```

<a id="sym-1239197"></a>

## FEditorPathHelper::GetEditorPath

Source/Runtime/CoreUObject/Private/Misc/EditorPathHelper.cpp, строка 53 · function

```
FSoftObjectPath FEditorPathHelper::GetEditorPath(const UObject * InObject)
```

Возвращает результат GetEditorPathFromEditorPathOwner с аргументами InObject, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает GetEditorPathFromEditorPathOwner(InObject, nullptr)
```

<a id="sym-1239198"></a>

## FEditorPathHelper::GetEditorPathFromReferencer

Source/Runtime/CoreUObject/Private/Misc/EditorPathHelper.cpp, строка 58 · function

```
FSoftObjectPath FEditorPathHelper::GetEditorPathFromReferencer(const UObject * InObject,const UObject * InReferencer)
```

AST · строки 58–61

```
60 Возвращает GetEditorPathFromEditorPathOwner(InObject, GetEditorPathOwner(InReferencer))
```

<a id="sym-1239199"></a>

## FEditorPathHelper::GetEditorPathFromEditorPathOwner

Source/Runtime/CoreUObject/Private/Misc/EditorPathHelper.cpp, строка 63 · function

```
FSoftObjectPath FEditorPathHelper::GetEditorPathFromEditorPathOwner(const UObject * InObject,const UObject * InEditorPathOwner)
```

AST · строки 63–114

```
65 Вызывает check(InObject)
66 Объявляет — FSoftObjectPath SoftObjectPath(InObject);
67 Если (!IsEnabled())
69   Возвращает SoftObjectPath
72 Объявляет — UObject* EditorPathOwner = GetEditorPathOwner(InObject);
74 Если (EditorPathOwner && EditorPathOwner != InEditorPathOwner)
76   Объявляет — TArray<FString> EditorPathOwnerNames;
77   Объявляет — FString SubObjectString;
78   Объявляет — FString SubObjectContext;
79   Вызывает check(SoftObjectPath.GetSubPathString().Split(TEXT("."), &SubObjectContext, &SubObjectString))
80   Вызывает check(SubObjectContext == TEXT("PersistentLevel"))
82   Вызывает EditorPathOwnerNames.Add(EditorPathOwner->GetName())
84   Цикл с условием — while (UObject* ParentEditorPathOwner = GetEditorPathOwner(EditorPathOwner))
87     Если (ParentEditorPathOwner == InEditorPathOwner)
89       Выходит из ближайшего цикла или switch — break;
92     Записывает в EditorPathOwner значение ParentEditorPathOwner
93     Вызывает EditorPathOwnerNames.Add(ParentEditorPathOwner->GetName())
96   Объявляет — TStringBuilder<512> SubPathStringBuilder;
97   Вызывает SubPathStringBuilder.Append(SubObjectContext)
98   Цикл — for (int i = EditorPathOwnerNames.Num() - 1; i >= 0; --i)
100     Вызывает SubPathStringBuilder.Append(TEXT("."))
101     Вызывает SubPathStringBuilder.Append(EditorPathOwnerNames[i])
104   Если (!SubObjectString.IsEmpty())
106     Вызывает SubPathStringBuilder.Append(TEXT("."))
107     Вызывает SubPathStringBuilder.Append(SubObjectString)
110   Возвращает FSoftObjectPath(FTopLevelAssetPath(EditorPathOwner->GetOutermostObject()), SubPathStringBuilder.ToString())
113 Возвращает SoftObjectPath
```

<a id="sym-1239200"></a>

## UEditorPathObjectInterface::UEditorPathObjectInterface

Source/Runtime/CoreUObject/Private/Misc/EditorPathObjectInterface.cpp, строка 7 · function

```
UEditorPathObjectInterface::UEditorPathObjectInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–9

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1239201"></a>

## FExclusiveLoadPackageTimeTracker::FExclusiveLoadPackageTimeTracker

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 18 · function

```
FExclusiveLoadPackageTimeTracker::FExclusiveLoadPackageTimeTracker()
```

AST · строки 18–31

```
19 Инициализирует — : TrackerOverhead(0.f) , EndLoadName(FName("EndLoad")) , UnknownAssetName(FName("Unknown")) , DumpReportCommand( TEXT("LoadTimes.DumpReport"), *LOCTEXT("CommandText_DumpReport", "Dumps a report about the amount of time spent loading assets").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FExclusiveLoadPackageTimeTracker::DumpReportCommandHandler)) , ResetReportCommand( TEXT("LoadTimes.Reset"), *LOCTEXT("CommandText_ResetReport", "Resets accumulated report data").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FExclusiveLoadPackageTimeTracker::ResetReportCommandHandler))
30 Пустое тело функции.
```

<a id="sym-1239202"></a>

## FExclusiveLoadPackageTimeTracker::Construct

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 33 · function

```
FExclusiveLoadPackageTimeTracker & FExclusiveLoadPackageTimeTracker::Construct()
```

Границы Ctags · строки 33–38

```
35 Объявляет — static FExclusiveLoadPackageTimeTracker Tracker;
36 Записывает в TrackerInstance значение &Tracker
37 Возвращает Tracker
```

<a id="sym-1239203"></a>

## FExclusiveLoadPackageTimeTracker::InternalPushLoadPackage

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 40 · function

```
void FExclusiveLoadPackageTimeTracker::InternalPushLoadPackage(FName PackageName)
```

AST · строки 40–54

```
42 Объявляет — FScopeLock Lock(&TimesCritical);
43 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
45 Если (TimeStack.Num() > 0)
47   Объявляет — FLoadTime& Time = TimeStack.Last();
48   Обновляет Time.ExclusiveTime операцией += с (CurrentTime - Time.LastStartTime)
51 Вызывает TimeStack.Push(FLoadTime(PackageName, CurrentTime))
53 Обновляет TrackerOverhead операцией += с (FPlatformTime::Seconds() - CurrentTime)
```

<a id="sym-1239204"></a>

## FExclusiveLoadPackageTimeTracker::InternalPopLoadPackage

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 56 · function

```
void FExclusiveLoadPackageTimeTracker::InternalPopLoadPackage(UPackage * LoadedPackage,UObject * LoadedAsset)
```

AST · строки 56–110

```
60 Объявляет — FName ClassName = UnknownAssetName;
61 Если (LoadedAsset)
63   Записывает в ClassName значение LoadedAsset->GetClass()->GetFName()
65 Иначе
65   Если (LoadedPackage)
67     Вызывает ForEachObjectWithPackage(LoadedPackage, [&ClassName](UObject* Object) { if (Object && Object->IsAsset()) { ClassName = Object->GetClass()->GetFName(); return false; } return true; }, EGetObjectsFlags::None)
78 Объявляет — FScopeLock Lock(&TimesCritical);
79 Если (ensure(TimeStack.Num() > 0))
81   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
82   Объявляет — FLoadTime& Time = TimeStack.Last();
83   Обновляет Time.ExclusiveTime операцией += с (CurrentTime - Time.LastStartTime)
85   Объявляет — double InclusiveTime = CurrentTime - Time.OriginalStartTime;
86   Объявляет — FLoadTime* LoadTimePtr = LoadTimes.Find(Time.TimeName);
87   Если ( LoadTimePtr )
90     Записывает в LoadTimePtr->AssetClass значение ClassName
91     Обновляет LoadTimePtr->ExclusiveTime операцией += с Time.ExclusiveTime
92     Обновляет LoadTimePtr->InclusiveTime операцией += с InclusiveTime
94   Иначе
96     Вызывает LoadTimes.Add(Time.TimeName, FLoadTime(Time.TimeName, ClassName, Time.ExclusiveTime, InclusiveTime))
99   Вызывает TimeStack.RemoveAt(TimeStack.Num() - 1, EAllowShrinking::No)
101   Если (TimeStack.Num() > 0)
103     Объявляет — const double NewCurrentTime = FPlatformTime::Seconds();
104     Объявляет — FLoadTime& InnerTime = TimeStack.Last();
105     Записывает в InnerTime.LastStartTime значение NewCurrentTime
108   Обновляет TrackerOverhead операцией += с (FPlatformTime::Seconds() - CurrentTime)
```

<a id="sym-1239205"></a>

## FExclusiveLoadPackageTimeTracker::InternalPopLoadPackage::__anonec9384f10102

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 68 · function

```
FExclusiveLoadPackageTimeTracker::InternalPopLoadPackage::__anonec9384f10102(UObject* Object)
```

Лямбда AST · строки 68–75

```
67 Захват лямбды — [&ClassName]
69 Если (Object && Object->IsAsset())
71   Записывает в ClassName значение Object->GetClass()->GetFName()
72   Возвращает false
74 Возвращает true
```

<a id="sym-1239206"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 112 · function

```
void FExclusiveLoadPackageTimeTracker::InternalDumpReport(const TArray<FString> & Args) const
```

AST · строки 112–297

```
114 Объявляет — FScopeLock Lock(&TimesCritical);
116 Объявляет — const bool bLogOutputToFile = Args.ContainsByPredicate([](const FString& Arg) { return Arg.Compare(TEXT("FILE"), ESearchCase::IgnoreCase) == 0; });
117 Объявляет — const bool bAlphaSort = Args.ContainsByPredicate([](const FString& Arg) { return Arg.Compare(TEXT("-ALPHASORT"), ESearchCase::IgnoreCase) == 0; });
119 Объявляет — FOutputDevice* ReportAr = GLog;
120 Объявляет — FArchive* FileAr = nullptr;
121 Объявляет — FOutputDeviceArchiveWrapper* FileArWrapper = nullptr;
122 Объявляет — FString FilenameFull;
124 Если (bLogOutputToFile)
126   Объявляет — const FString PathName = *(FPaths::ProfilingDir() + TEXT("LoadReports/"));
127   Вызывает IFileManager::Get().MakeDirectory(*PathName)
129   Объявляет — const FString Filename = CreateProfileFilename(TEXT(""), TEXT(".loadreport"), true);
130   Записывает в FilenameFull значение PathName + Filename
132   Ветка препроцессора — #if ALLOW_DEBUG_FILES
133     Записывает в FileAr значение IFileManager::Get().CreateDebugFileWriter(*FilenameFull)
134     Ветка препроцессора — #else
135       Записывает в FileAr значение IFileManager::Get().CreateFileWriter(*FilenameFull)
137   Записывает в FileArWrapper значение new FOutputDeviceArchiveWrapper(FileAr)
138   Записывает в ReportAr значение FileArWrapper
140   Вызывает UE_LOGF(LogLoad, Log, "LoadTimes.DumpReport: saving to %ls", *FilenameFull)
144 Операция — struct FTimeCount { FName AssetClass; double ExclusiveTime; int32 Count; FTimeCount() : ExclusiveTime(0), Count(0) {} }
153 Объявляет — double LongestLoadTime = 0;
154 Объявляет — double SlowAssetTime = 0;
155 Объявляет — FName LongestLoadName;
156 Объявляет — double TotalLoadTime = 0;
157 Объявляет — const double SlowAssetThreshold = 0.10f;
158 Объявляет — TMap<FName, FTimeCount> AssetTypeLoadTimes;
159 Перебор — for (const auto& LoadTimeIt : LoadTimes)
161   Объявляет — const FLoadTime& Time = LoadTimeIt.Value;
162   Если (IsPackageLoadTime(Time))
164     Если (Time.ExclusiveTime > LongestLoadTime)
166       Записывает в LongestLoadName значение LoadTimeIt.Key
167       Записывает в LongestLoadTime значение Time.ExclusiveTime
170     Если (Time.ExclusiveTime > SlowAssetThreshold)
172       Обновляет SlowAssetTime операцией += с Time.ExclusiveTime
175     Объявляет — FTimeCount& TypeTimeCount = AssetTypeLoadTimes.FindOrAdd(Time.AssetClass);
176     Записывает в TypeTimeCount.AssetClass значение Time.AssetClass
177     Обновляет TypeTimeCount.ExclusiveTime операцией += с Time.ExclusiveTime
178     Операция — TypeTimeCount.Count++
181   Обновляет TotalLoadTime операцией += с Time.ExclusiveTime
184 Объявляет — const FLoadTime* EndLoadTime = LoadTimes.Find(EndLoadName);
185 Объявляет — const int32 NumNonAssetTimes = EndLoadTime ? 1 : 0;
186 Вызывает ReportAr->Logf(TEXT("Loaded: %d packages"), LoadTimes.Num() - NumNonAssetTimes)
187 Вызывает ReportAr->Logf(TEXT("Total time loading packages: %.3f seconds"), TotalLoadTime)
188 Вызывает ReportAr->Logf(TEXT("Time spent loading assets slower than %.1fms: %.3f seconds"), SlowAssetThreshold * 1000, SlowAssetTime)
189 Вызывает ReportAr->Logf(TEXT("Slowest asset: %s (%.1fms)"), *LongestLoadName.ToString(), LongestLoadTime * 1000)
190 Вызывает ReportAr->Logf(TEXT("Time spent in EndLoad: %.3f seconds"), EndLoadTime ? EndLoadTime->ExclusiveTime : 0.f)
191 Вызывает ReportAr->Logf(TEXT("Time spent in overhead tracking asset load times: %.6f seconds"), TrackerOverhead)
193 Вызывает ReportAr->Logf(TEXT("Dumping asset type load times sorted by exclusive time:"))
194 Объявляет — TArray<FTimeCount> SortedAssetTypeLoadTimes;
195 Вызывает AssetTypeLoadTimes.GenerateValueArray(SortedAssetTypeLoadTimes)
196 Вызывает SortedAssetTypeLoadTimes.Sort([](const FTimeCount& A, const FTimeCount& B){ return A.ExclusiveTime >= B.ExclusiveTime; })
197 Перебор — for (const FTimeCount& TimeCount : SortedAssetTypeLoadTimes)
199   Вызывает ReportAr->Logf(TEXT("    %.3f: %s (%d packages, %.1fms per package)"), TimeCount.ExclusiveTime, *TimeCount.AssetClass.ToString(), TimeCount.Count, TimeCount.ExclusiveTime / TimeCount.Count * 1000)
203 Объявляет — double LowTimeThreshold = 0.05;
205 Объявляет — const FString* LowTimeArg = Args.FindByPredicate([](const FString& Arg) { return Arg.StartsWith(TEXT("LOWTIME="), ESearchCase::IgnoreCase); });
206 Если (LowTimeArg != nullptr)
208   Объявляет — float LowTimeThresholdParam = 0.0F;
209   Если (FParse::Value(**LowTimeArg, TEXT("LOWTIME="), LowTimeThresholdParam))
211     Записывает в LowTimeThreshold значение (double)LowTimeThresholdParam
216 Объявляет — TArray<FLoadTime> SortedLoadTimes;
217 Вызывает LoadTimes.GenerateValueArray(SortedLoadTimes)
220 Вызывает ReportAr->Logf(TEXT("Dumping all loaded assets by exclusive load time:"))
221 Если (bAlphaSort)
223   Вызывает SortedLoadTimes.Sort([](const FLoadTime& A, const FLoadTime& B) { return A.TimeName.LexicalLess(B.TimeName); })
225 Иначе
227   Вызывает SortedLoadTimes.Sort([](const FLoadTime& A, const FLoadTime& B) { return A.ExclusiveTime >= B.ExclusiveTime; })
230 Объявляет — int32 LowThresholdCount = 0;
231 Объявляет — double TotalLowTime = 0;
232 Цикл — for (int32 LoadTimeIdx = 0; LoadTimeIdx < SortedLoadTimes.Num(); ++LoadTimeIdx)
234   Объявляет — const FLoadTime& LoadTime = SortedLoadTimes[LoadTimeIdx];
235   Если (IsPackageLoadTime(LoadTime))
237     Если (LoadTime.ExclusiveTime > LowTimeThreshold)
239       Вызывает ReportAr->Logf(TEXT("    %.1fms: %s"), LoadTime.ExclusiveTime * 1000, *LoadTime.TimeName.ToString())
241     Иначе
243       Операция — LowThresholdCount++
244       Обновляет TotalLowTime операцией += с LoadTime.ExclusiveTime
249 Если (LowThresholdCount > 0)
251   Вызывает ReportAr->Logf(TEXT("    ... skipped %d assets that loaded in less than %.1fms totaling %.1fms"), LowThresholdCount, LowTimeThreshold * 1000, TotalLowTime * 1000)
256 Вызывает ReportAr->Logf(TEXT("Dumping all loaded assets by inclusive load time:"))
257 Если (bAlphaSort)
259   Вызывает SortedLoadTimes.Sort([](const FLoadTime& A, const FLoadTime& B) { return A.TimeName.LexicalLess(B.TimeName); })
261 Иначе
263   Вызывает SortedLoadTimes.Sort([](const FLoadTime& A, const FLoadTime& B) { return A.InclusiveTime >= B.InclusiveTime; })
266 Объявляет — int32 LowThresholdCount = 0;
267 Объявляет — double TotalLowTime = 0;
268 Цикл — for (int32 LoadTimeIdx = 0; LoadTimeIdx < SortedLoadTimes.Num(); ++LoadTimeIdx)
270   Объявляет — const FLoadTime& LoadTime = SortedLoadTimes[LoadTimeIdx];
271   Если (IsPackageLoadTime(LoadTime))
273     Если (LoadTime.InclusiveTime > LowTimeThreshold)
275       Вызывает ReportAr->Logf(TEXT("    %.1fms: %s"), LoadTime.InclusiveTime * 1000, *LoadTime.TimeName.ToString())
277     Иначе
279       Операция — LowThresholdCount++
280       Обновляет TotalLowTime операцией += с LoadTime.InclusiveTime
285 Если (LowThresholdCount > 0)
287   Вызывает ReportAr->Logf(TEXT("    ... skipped %d assets slower than %.1fms totaling %.1fms"), LowThresholdCount, LowTimeThreshold * 1000, TotalLowTime * 1000)
291 Если (FileArWrapper != nullptr)
293   Вызывает FileArWrapper->TearDown()
294   Операция — delete FileArWrapper
295   Операция — delete FileAr
```

<a id="sym-1239207"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10202

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 116 · function

```
FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10202(const FString& Arg)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Возвращает Arg.Compare(TEXT("FILE"), ESearchCase::IgnoreCase) == 0
```

<a id="sym-1239208"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10302

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 117 · function

```
FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10302(const FString& Arg)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Возвращает Arg.Compare(TEXT("-ALPHASORT"), ESearchCase::IgnoreCase) == 0
```

<a id="sym-1239209"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport::FTimeCount::FTimeCount

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 150 · function

```
FExclusiveLoadPackageTimeTracker::InternalDumpReport::FTimeCount::FTimeCount()
```

AST · строки 150–150

```
150 Инициализирует — : ExclusiveTime(0), Count(0)
150 Пустое тело функции.
```

<a id="sym-1239210"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10402

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 196 · function

```
FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10402(const FTimeCount& A, const FTimeCount& B)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Возвращает A.ExclusiveTime >= B.ExclusiveTime
```

<a id="sym-1239211"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10502

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 205 · function

```
FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10502(const FString& Arg)
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — []
205 Возвращает Arg.StartsWith(TEXT("LOWTIME="), ESearchCase::IgnoreCase)
```

<a id="sym-1239212"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10602

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 223 · function

```
FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10602(const FLoadTime& A, const FLoadTime& B)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — []
223 Возвращает A.TimeName.LexicalLess(B.TimeName)
```

<a id="sym-1239213"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10702

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 227 · function

```
FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10702(const FLoadTime& A, const FLoadTime& B)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает A.ExclusiveTime >= B.ExclusiveTime
```

<a id="sym-1239214"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10802

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 259 · function

```
FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10802(const FLoadTime& A, const FLoadTime& B)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — []
259 Возвращает A.TimeName.LexicalLess(B.TimeName)
```

<a id="sym-1239215"></a>

## FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10902

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 263 · function

```
FExclusiveLoadPackageTimeTracker::InternalDumpReport::__anonec9384f10902(const FLoadTime& A, const FLoadTime& B)
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — []
263 Возвращает A.InclusiveTime >= B.InclusiveTime
```

<a id="sym-1239216"></a>

## FExclusiveLoadPackageTimeTracker::InternalResetReport

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 299 · function

```
void FExclusiveLoadPackageTimeTracker::InternalResetReport()
```

AST · строки 299–304

```
301 Объявляет — FScopeLock Lock(&TimesCritical);
302 Вызывает LoadTimes.Reset()
303 Вызывает TimeStack.Reset()
```

<a id="sym-1239217"></a>

## FExclusiveLoadPackageTimeTracker::InternalGetExclusiveLoadTime

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 306 · function

```
double FExclusiveLoadPackageTimeTracker::InternalGetExclusiveLoadTime(FName PackageName) const
```

AST · строки 306–316

```
308 Объявляет — FScopeLock Lock(&TimesCritical);
309 Объявляет — const FLoadTime* LoadTime = LoadTimes.Find(PackageName);
310 Если (LoadTime)
312   Возвращает LoadTime->ExclusiveTime
315 Возвращает -1
```

<a id="sym-1239218"></a>

## FExclusiveLoadPackageTimeTracker::InternalGetInclusiveLoadTime

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 318 · function

```
double FExclusiveLoadPackageTimeTracker::InternalGetInclusiveLoadTime(FName PackageName) const
```

AST · строки 318–328

```
320 Объявляет — FScopeLock Lock(&TimesCritical);
321 Объявляет — const FLoadTime* LoadTime = LoadTimes.Find(PackageName);
322 Если (LoadTime)
324   Возвращает LoadTime->InclusiveTime
327 Возвращает -1
```

<a id="sym-1239219"></a>

## FExclusiveLoadPackageTimeTracker::IsPackageLoadTime

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 330 · function

```
bool FExclusiveLoadPackageTimeTracker::IsPackageLoadTime(const FLoadTime & Time) const
```

Результат определяет оператор != для левого операнда Time.TimeName и правого операнда EndLoadName.

AST · строки 330–333

```
332 Возвращает Time.TimeName != EndLoadName
```

<a id="sym-1239220"></a>

## FExclusiveLoadPackageTimeTracker::DumpReportCommandHandler

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 335 · function

```
void FExclusiveLoadPackageTimeTracker::DumpReportCommandHandler(const TArray<FString> & Args)
```

Передаёт управление DumpReport с аргументами Args. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает DumpReport(Args)
```

<a id="sym-1239221"></a>

## FExclusiveLoadPackageTimeTracker::ResetReportCommandHandler

Source/Runtime/CoreUObject/Private/Misc/ExclusiveLoadPackageTimeTracker.cpp, строка 340 · function

```
void FExclusiveLoadPackageTimeTracker::ResetReportCommandHandler(const TArray<FString> & Args)
```

Передаёт управление ResetReport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает ResetReport()
```

<a id="sym-1239222"></a>

## UGCObjectReferencer::UGCObjectReferencer

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 42 · function

```
UGCObjectReferencer::UGCObjectReferencer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–45

```
43 Инициализирует — : Super(ObjectInitializer) , Impl(new FImpl)
45 Пустое тело функции.
```

<a id="sym-1239223"></a>

## UGCObjectReferencer::UGCObjectReferencer

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 47 · function

```
UGCObjectReferencer::UGCObjectReferencer(FVTableHelper & Helper)
```

AST · строки 47–50

```
48 Инициализирует — : Super(Helper) , Impl(new FImpl)
50 Пустое тело функции.
```

<a id="sym-1239224"></a>

## UGCObjectReferencer::~UGCObjectReferencer

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 52 · prototype

```
UGCObjectReferencer::~UGCObjectReferencer()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1239225"></a>

## UGCObjectReferencer::AddReferencedObjects

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 54 · function

```
void UGCObjectReferencer::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 54–81

```
56 Объявляет — UGCObjectReferencer* This = CastChecked<UGCObjectReferencer>(InThis);
58 Вызывает check(!This->CurrentlySerializingObject)
61 Объявляет — UE::TConditionalScopeLock ReferencedObjectsLock(This->Impl->ReferencedObjectsCritical, !IsGarbageCollecting());
64 Если (Collector.NeedsInitialReferences())
66   Перебор — for (FGCObject* Object : This->Impl->InitialReferencedObjects)
68     Записывает в This->CurrentlySerializingObject значение Object
69     Вызывает Object->AddReferencedObjects(Collector)
73 Перебор — for (FGCObject* Object : This->Impl->RemainingReferencedObjects)
75   Записывает в This->CurrentlySerializingObject значение Object
76   Вызывает Object->AddReferencedObjects(Collector)
79 Записывает в This->CurrentlySerializingObject значение nullptr
80 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-1239226"></a>

## IsUnrealGCMarkingPassInProgress

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 83 · function

```
bool IsUnrealGCMarkingPassInProgress()
```

AST · строки 83–86

```
85 Возвращает !GObjUnhashUnreachableIsInProgress && !GObjIncrementalPurgeIsInProgress && IsGarbageCollectingAndLockingUObjectHashTables()
```

<a id="sym-1239227"></a>

## IsFrankenGCDestroyingPassInProgress

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 88 · function

```
bool IsFrankenGCDestroyingPassInProgress()
```

AST · строки 88–100

```
90 Ветка препроцессора — #if WITH_VERSE_VM
96   Возвращает UE::GC::GIsFrankenGCCollecting && Verse::FHeap::IsDestroying()
97   Ветка препроцессора — #else
98     Возвращает false
```

<a id="sym-1239228"></a>

## UGCObjectReferencer::AddObject

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 102 · function

```
void UGCObjectReferencer::AddObject(FGCObject * Object)
```

AST · строки 102–118

```
104 Вызывает check(Object)
105 Вызывает check(!IsUnrealGCMarkingPassInProgress() || IsFrankenGCDestroyingPassInProgress())
107 Объявляет — UE::TScopeLock ReferencedObjectsLock(Impl->ReferencedObjectsCritical);
109 Объявляет — TArray<FGCObject*>* ReferencedObjects = Object->bCanMakeInitialReferences ? &Impl->InitialReferencedObjects : &Impl->RemainingReferencedObjects;
112 Вызывает checkSlow(!ReferencedObjects->Contains(Object))
113 Вызывает ReferencedObjects->Add(Object)
115 Ветка препроцессора — #if WITH_EDITORONLY_DATA
116   Вызывает OnGCObjectAdded.Broadcast(Object)
```

<a id="sym-1239229"></a>

## UGCObjectReferencer::RemoveObject

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 120 · function

```
void UGCObjectReferencer::RemoveObject(FGCObject * Object)
```

AST · строки 120–130

```
122 Вызывает check(Object)
123 Вызывает check(!IsUnrealGCMarkingPassInProgress() || IsFrankenGCDestroyingPassInProgress())
125 Объявляет — UE::TScopeLock ReferencedObjectsLock(Impl->ReferencedObjectsCritical);
127 Объявляет — TArray<FGCObject*>* ReferencedObjects = Object->bCanMakeInitialReferences ? &Impl->InitialReferencedObjects : &Impl->RemainingReferencedObjects;
128 Объявляет — int32 NumRemoved = ReferencedObjects->RemoveSingleSwap(Object);
129 Вызывает check(NumRemoved == 1)
```

<a id="sym-1239230"></a>

## UGCObjectReferencer::GetReferencerName

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 132 · function

```
bool UGCObjectReferencer::GetReferencerName(UObject * Object,FString & OutName,bool bOnlyIfAddingReferenced) const
```

AST · строки 132–175

```
134 Если (bOnlyIfAddingReferenced)
136   Если (!CurrentlySerializingObject)
138     Возвращает false
140   Записывает в OutName значение CurrentlySerializingObject->GetReferencerName()
141   Объявляет — FString ReferencerProperty;
142   Если (CurrentlySerializingObject->GetReferencerPropertyName(Object, ReferencerProperty))
144     Обновляет OutName операцией += с TEXT(":") + ReferencerProperty
146   Возвращает true
150 Перебор — for (TArrayView<FGCObject*> ReferencedObjects : { MakeArrayView(Impl->RemainingReferencedObjects), MakeArrayView(Impl->InitialReferencedObjects) })
153   Перебор — for (FGCObject* GCReporter : ReferencedObjects)
155     Объявляет — TArray<UObject*> ObjectArray;
156     Объявляет — FReferenceFinder Collector(ObjectArray);
158     Вызывает check(GCReporter)
159     Вызывает GCReporter->AddReferencedObjects(Collector)
161     Если (ObjectArray.Contains(Object))
163       Записывает в OutName значение GCReporter->GetReferencerName()
164       Объявляет — FString ReferencerProperty;
165       Если (GCReporter->GetReferencerPropertyName(Object, ReferencerProperty))
167         Обновляет OutName операцией += с TEXT(":") + ReferencerProperty
169       Возвращает true
174 Возвращает false
```

<a id="sym-1239231"></a>

## UGCObjectReferencer::FinishDestroy

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 177 · function

```
void UGCObjectReferencer::FinishDestroy()
```

AST · строки 177–189

```
179 Если ( !HasAnyFlags(RF_ClassDefaultObject) )
183   Вызывает check( FGCObject::GGCObjectReferencer == this )
184   Записывает в FGCObject::GGCObjectReferencer значение nullptr
185   Вызывает Impl.Reset()
188 Вызывает Super::FinishDestroy()
```

<a id="sym-1239232"></a>

## FInitialReferenceCollector::AddStableReference

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 196 · function

```
void FInitialReferenceCollector::AddStableReference(UObject ** Object)
```

Передаёт управление Result.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает Result.Add(Object)
```

<a id="sym-1239233"></a>

## FInitialReferenceCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 201 · function

```
void FInitialReferenceCollector::AddStableReferenceArray(TArray<UObject * > * Objects)
```

AST · строки 201–207

```
203 Перебор — for (UObject*& Object : *Objects)
205   Вызывает Result.Add(&Object)
```

<a id="sym-1239234"></a>

## FInitialReferenceCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 209 · function

```
void FInitialReferenceCollector::AddStableReferenceSet(TSet<UObject * > * Objects)
```

AST · строки 209–215

```
211 Перебор — for (UObject*& Object : *Objects)
213   Вызывает Result.Add(&Object)
```

<a id="sym-1239235"></a>

## FInitialReferenceCollector::AddStableReference

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 217 · function

```
void FInitialReferenceCollector::AddStableReference(TObjectPtr<UObject> * Object)
```

AST · строки 217–220

```
219 Вызывает Result.Add(&UE::Core::Private::Unsafe::Decay(*Object))
```

<a id="sym-1239236"></a>

## FInitialReferenceCollector::AddStableReferenceArray

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 222 · function

```
void FInitialReferenceCollector::AddStableReferenceArray(TArray<TObjectPtr<UObject>> * Objects)
```

AST · строки 222–228

```
224 Перебор — for (TObjectPtr<UObject>& Object : *Objects)
226   Вызывает Result.Add(&UE::Core::Private::Unsafe::Decay(Object))
```

<a id="sym-1239237"></a>

## FInitialReferenceCollector::AddStableReferenceSet

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 230 · function

```
void FInitialReferenceCollector::AddStableReferenceSet(TSet<TObjectPtr<UObject>> * Objects)
```

AST · строки 230–236

```
232 Перебор — for (TObjectPtr<UObject>& Object : *Objects)
234   Вызывает Result.Add(&UE::Core::Private::Unsafe::Decay(Object))
```

<a id="sym-1239238"></a>

## FInitialReferenceCollector::HandleObjectReference

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 238 · function

```
void FInitialReferenceCollector::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 238–241

```
240 Вызывает checkf(false, TEXT("FGCObject constructed with AddStableNativeReferencesOnly should only call AddStableReference, not HandleObjectReference"))
```

<a id="sym-1239239"></a>

## FInitialReferenceCollector::HandleVCellReference

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 244 · function

```
void FInitialReferenceCollector::HandleVCellReference(Verse::VCell * InCell,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 244–247

```
246 Вызывает checkf(false, TEXT("FGCObject constructed with AddStableNativeReferencesOnly should only call AddStableReference, not HandleVCellReference"))
```

<a id="sym-1239240"></a>

## FInitialReferenceCollector::SetIsProcessingNativeReferences

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 250 · function

```
void FInitialReferenceCollector::SetIsProcessingNativeReferences(bool)
```

AST · строки 250–253

```
252 Вызывает checkf(false, TEXT("FGCObject constructed with AddStableNativeReferencesOnly should never flip to non-native references"))
```

<a id="sym-1239241"></a>

## FInitialReferenceCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 255 · function

```
bool FInitialReferenceCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 255–255

```
255 Возвращает false
```

<a id="sym-1239242"></a>

## FInitialReferenceCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 256 · function

```
bool FInitialReferenceCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–256

```
256 Возвращает false
```

<a id="sym-1239243"></a>

## FInitialReferenceCollector::FInitialReferenceCollector

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 259 · function

```
FInitialReferenceCollector::FInitialReferenceCollector(TArray<UObject ** > & Out)
```

AST · строки 259–259

```
259 Инициализирует — : Result(Out)
259 Пустое тело функции.
```

<a id="sym-1239244"></a>

## UGCObjectReferencer::AddInitialReferences

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 263 · function

```
void UGCObjectReferencer::AddInitialReferences(TArray<UObject ** > & Out)
```

AST · строки 263–270

```
265 Объявляет — FInitialReferenceCollector Collector(Out);
266 Перебор — for (FGCObject* Object : Impl->InitialReferencedObjects)
268   Вызывает Object->AddReferencedObjects(Collector)
```

<a id="sym-1239245"></a>

## FGCObject::StaticInit

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 279 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FGCObject::StaticInit()
```

AST · строки 279–286

```
281 Если (GGCObjectReferencer == nullptr)
283   Записывает в GGCObjectReferencer значение NewObject<UGCObjectReferencer>()
284   Вызывает GGCObjectReferencer->AddToRoot()
```

<a id="sym-1239246"></a>

## FGCObject::RegisterGCObject

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 288 · function

```
void FGCObject::RegisterGCObject()
```

AST · строки 288–299

```
291 Если (!IsEngineExitRequested() && !bReferenceAdded)
293   Вызывает StaticInit()
295   Вызывает GGCObjectReferencer->AddObject(this)
297   Записывает в bReferenceAdded значение true
```

<a id="sym-1239247"></a>

## FGCObject::UnregisterGCObject

Source/Runtime/CoreUObject/Private/Misc/GCObjectReferencer.cpp, строка 301 · function

```
void FGCObject::UnregisterGCObject()
```

AST · строки 301–311

```
305 Если (GGCObjectReferencer && bReferenceAdded)
307   Вызывает GGCObjectReferencer->RemoveObject(this)
309   Записывает в bReferenceAdded значение false
```

<a id="sym-1239248"></a>

## FNotifyHook::NotifyPreChange

Source/Runtime/CoreUObject/Private/Misc/NotifyHook.cpp, строка 11 · function

```
void FNotifyHook::NotifyPreChange(FEditPropertyChain * PropertyAboutToChange)
```

AST · строки 11–14

```
13 Вызывает NotifyPreChange( PropertyAboutToChange != NULL && PropertyAboutToChange->Num() > 0 ? PropertyAboutToChange->GetActiveNode()->GetValue() : NULL )
```

<a id="sym-1239249"></a>

## FNotifyHook::NotifyPostChange

Source/Runtime/CoreUObject/Private/Misc/NotifyHook.cpp, строка 16 · function

```
void FNotifyHook::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,class FEditPropertyChain * PropertyThatChanged)
```

AST · строки 16–19

```
18 Вызывает NotifyPostChange( PropertyChangedEvent, PropertyThatChanged != NULL && PropertyThatChanged->Num() > 0 ? PropertyThatChanged->GetActiveNode()->GetValue() : NULL )
```

<a id="sym-1239250"></a>

## PackageAccessTracking_Private::IsBuildOpName

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 18 · function

```
bool PackageAccessTracking_Private::IsBuildOpName(FName OpName)
```

AST · строки 18–30

```
23 Возвращает (OpName == PackageAccessTrackingOps::NAME_Load) || (OpName == PackageAccessTrackingOps::NAME_PreLoad) || (OpName == PackageAccessTrackingOps::NAME_PostLoad) || (OpName == PackageAccessTrackingOps::NAME_Save) || (OpName == PackageAccessTrackingOps::NAME_CookerBuildObject) // || (OpName == PackageAccessTrackingOps::NAME_CreateDefaultObject)
```

<a id="sym-1239251"></a>

## PackageAccessTracking_Private::FTrackedData::FTrackedData

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 46 · function

```
PackageAccessTracking_Private::FTrackedData::FTrackedData(FName InPackageName,FName InOpName,FName InCookResultProjection,const ITargetPlatform * InTargetPlatform,const UObject * InObject)
```

AST · строки 46–55

```
48 Инициализирует — : PackageName(InPackageName) , OpName(InOpName) , BuildOpName(IsBuildOpName(InOpName) ? InOpName : NAME_None) , CookResultProjection(InCookResultProjection) , Object(InObject) , TargetPlatform(InTargetPlatform)
54 Пустое тело функции.
```

<a id="sym-1239252"></a>

## PackageAccessTracking_Private::FTrackedData::FTrackedData

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 57 · function

```
PackageAccessTracking_Private::FTrackedData::FTrackedData(FName InPackageName,FName InOpName,FName InBuildOpName,FName InCookResultProjection,const ITargetPlatform * InTargetPlatform,const UObject * InObject)
```

AST · строки 57–66

```
59 Инициализирует — : PackageName(InPackageName) , OpName(InOpName) , BuildOpName(InBuildOpName) , CookResultProjection(InCookResultProjection) , Object(InObject) , TargetPlatform(InTargetPlatform)
65 Пустое тело функции.
```

<a id="sym-1239253"></a>

## PackageAccessTracking_Private::FTrackedData::FTrackedData

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 68 · function

```
PackageAccessTracking_Private::FTrackedData::FTrackedData(FTrackedData & DirectData,FTrackedData * OuterAccumulatedData)
```

AST · строки 68–114

```
70 Если (OuterAccumulatedData)
80   Записывает в PackageName значение !DirectData.PackageName.IsNone() ? DirectData.PackageName : OuterAccumulatedData->PackageName
83   Записывает в OpName значение !DirectData.OpName.IsNone() ? DirectData.OpName : OuterAccumulatedData->OpName
85   Записывает в CookResultProjection значение !DirectData.CookResultProjection.IsNone() ? DirectData.CookResultProjection : OuterAccumulatedData->CookResultProjection
90   Если (OpName == PackageAccessTrackingOps::NAME_ResetContext)
92     Записывает в BuildOpName значение NAME_None
94   Иначе
96     Записывает в BuildOpName значение !DirectData.BuildOpName.IsNone() ? DirectData.BuildOpName : OuterAccumulatedData->BuildOpName
100   Записывает в Object значение DirectData.Object ? DirectData.Object : OuterAccumulatedData->Object
103   Записывает в TargetPlatform значение DirectData.TargetPlatform ? DirectData.TargetPlatform : OuterAccumulatedData->TargetPlatform
105 Иначе
107   Записывает в PackageName значение DirectData.PackageName
108   Записывает в OpName значение DirectData.OpName
109   Записывает в BuildOpName значение DirectData.BuildOpName
110   Записывает в CookResultProjection значение DirectData.CookResultProjection
111   Записывает в Object значение DirectData.Object
112   Записывает в TargetPlatform значение DirectData.TargetPlatform
```

<a id="sym-1239254"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 116 · function

```
UE::FInheritedContextExtension & PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension()
```

Границы Ctags · строки 116–169

```
118 Объявляет — static UE::FInheritedContextExtension Extension = []() { UE::FInheritedContextExtension Ext; Ext.Impl = MakeShared<UE::FInheritedContextExtension::FInterface>(); Ext.Impl->Capture = [](void* DataDst, void* /*UserData*/) { auto* Dst = static_cast<FCapturedPackageTrackingData*>(DataDst); FTrackedData* Accumulated = GetCurrentThreadAccumulatedData(); if (Accumulated) { Dst->PackageName = Accumulated->PackageName; Dst->OpName = Accumulated->OpName; Dst->BuildOpName = Accumulated->BuildOpName; Dst->CookResultProjection = Accumulated->CookResultProjection; Dst->Object = Accumulated->Object; Dst->TargetPlatform = Accumulated->TargetPlatform; Dst->bHasData = true; } else { Dst->bHasData = false; } }; Ext.Impl->Apply = [](const void* DataSrc, void* SaveDst, void* /*UserData*/) { auto* Src = static_cast<const FCapturedPackageTrackingData*>(DataSrc); FPackageAccessRefScope** SaveSlot = static_cast<FPackageAccessRefScope**>(SaveDst); if (Src->bHasData) { *SaveSlot = new FPackageAccessRefScope(FInheritedContextTag{}, Src->PackageName, Src->OpName, Src->BuildOpName, Src->CookResultProjection, Src->Object, Src->TargetPlatform); } else { *SaveSlot = nullptr; } }; Ext.Impl->Restore = [](const void* SaveSrc, void* /*UserData*/) { FPackageAccessRefScope* const* Slot = static_cast<FPackageAccessRefScope* const*>(SaveSrc); delete *Slot; // this may delete nullptr, which is fine }; static_assert(std::is_trivially_destructible_v<FCapturedPackageTrackingData>); Ext.Impl->Destroy = nullptr; Ext.Impl->DataSize = static_cast<uint32>(FMath::Max(sizeof(FCapturedPackageTrackingData), sizeof(FPackageAccessRefScope*))); Ext.Impl->DataAlign = static_cast<uint32>(FMath::Max(alignof(FCapturedPackageTrackingData), alignof(FPackageAccessRefScope*))); Ext.Impl->UserData = nullptr; return Ext; }();
168 Возвращает Extension
```

<a id="sym-1239255"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension::__anonbabce2c30202

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 119 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension::__anonbabce2c30202()
```

Лямбда AST · строки 119–167

```
118 Захват лямбды — []
120 Объявляет — UE::FInheritedContextExtension Ext;
121 Записывает в Ext.Impl значение MakeShared<UE::FInheritedContextExtension::FInterface>()
122 Записывает в Ext.Impl->Capture значение [](void* DataDst, void* /*UserData*/) { auto* Dst = static_cast<FCapturedPackageTrackingData*>(DataDst); FTrackedData* Accumulated = GetCurrentThreadAccumulatedData(); if (Accumulated) { Dst->PackageName = Accumulated->PackageName; Dst->OpName = Accumulated->OpName; Dst->BuildOpName = Accumulated->BuildOpName; Dst->CookResultProjection = Accumulated->CookResultProjection; Dst->Object = Accumulated->Object; Dst->TargetPlatform = Accumulated->TargetPlatform; Dst->bHasData = true; } else { Dst->bHasData = false; } }
141 Записывает в Ext.Impl->Apply значение [](const void* DataSrc, void* SaveDst, void* /*UserData*/) { auto* Src = static_cast<const FCapturedPackageTrackingData*>(DataSrc); FPackageAccessRefScope** SaveSlot = static_cast<FPackageAccessRefScope**>(SaveDst); if (Src->bHasData) { *SaveSlot = new FPackageAccessRefScope(FInheritedContextTag{}, Src->PackageName, Src->OpName, Src->BuildOpName, Src->CookResultProjection, Src->Object, Src->TargetPlatform); } else { *SaveSlot = nullptr; } }
156 Записывает в Ext.Impl->Restore значение [](const void* SaveSrc, void* /*UserData*/) { FPackageAccessRefScope* const* Slot = static_cast<FPackageAccessRefScope* const*>(SaveSrc); delete *Slot; // this may delete nullptr, which is fine }
161 Операция — static_assert(std::is_trivially_destructible_v<FCapturedPackageTrackingData>);
162 Записывает в Ext.Impl->Destroy значение nullptr
163 Записывает в Ext.Impl->DataSize значение static_cast<uint32>(FMath::Max(sizeof(FCapturedPackageTrackingData), sizeof(FPackageAccessRefScope*)))
164 Записывает в Ext.Impl->DataAlign значение static_cast<uint32>(FMath::Max(alignof(FCapturedPackageTrackingData), alignof(FPackageAccessRefScope*)))
165 Записывает в Ext.Impl->UserData значение nullptr
166 Возвращает Ext
```

<a id="sym-1239256"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension::__anonbabce2c30202::__anonbabce2c30302

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 123 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension::__anonbabce2c30202::__anonbabce2c30302(void* DataDst, void* )
```

Лямбда AST · строки 123–140

```
122 Захват лямбды — []
124 Объявляет — auto* Dst = static_cast<FCapturedPackageTrackingData*>(DataDst);
125 Объявляет — FTrackedData* Accumulated = GetCurrentThreadAccumulatedData();
126 Если (Accumulated)
128   Записывает в Dst->PackageName значение Accumulated->PackageName
129   Записывает в Dst->OpName значение Accumulated->OpName
130   Записывает в Dst->BuildOpName значение Accumulated->BuildOpName
131   Записывает в Dst->CookResultProjection значение Accumulated->CookResultProjection
132   Записывает в Dst->Object значение Accumulated->Object
133   Записывает в Dst->TargetPlatform значение Accumulated->TargetPlatform
134   Записывает в Dst->bHasData значение true
136 Иначе
138   Записывает в Dst->bHasData значение false
```

<a id="sym-1239257"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension::__anonbabce2c30202::__anonbabce2c30402

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 142 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension::__anonbabce2c30202::__anonbabce2c30402(const void* DataSrc, void* SaveDst, void* )
```

Лямбда AST · строки 142–155

```
141 Захват лямбды — []
143 Объявляет — auto* Src = static_cast<const FCapturedPackageTrackingData*>(DataSrc);
144 Объявляет — FPackageAccessRefScope** SaveSlot = static_cast<FPackageAccessRefScope**>(SaveDst);
145 Если (Src->bHasData)
147   Записывает в *SaveSlot значение new FPackageAccessRefScope(FInheritedContextTag{}, Src->PackageName, Src->OpName, Src->BuildOpName, Src->CookResultProjection, Src->Object, Src->TargetPlatform)
151 Иначе
153   Записывает в *SaveSlot значение nullptr
```

<a id="sym-1239258"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension::__anonbabce2c30202::__anonbabce2c30502

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 157 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::GetInheritedContextExtension::__anonbabce2c30202::__anonbabce2c30502(const void* SaveSrc, void* )
```

Лямбда AST · строки 157–160

```
156 Захват лямбды — []
158 Объявляет — FPackageAccessRefScope* const* Slot = static_cast<FPackageAccessRefScope* const*>(SaveSrc);
159 Операция — delete *Slot
```

<a id="sym-1239259"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 171 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(FInheritedContextTag,FName InPackageName,FName InOpName,FName InBuildOpName,FName InCookResultProjection,const UObject * InObject,const ITargetPlatform * InTargetPlatform)
```

AST · строки 171–180

```
175 Инициализирует — : DirectData(InPackageName, InOpName, InBuildOpName, InCookResultProjection, InTargetPlatform, InObject) , AccumulatedData(DirectData, GetCurrentThreadAccumulatedData()) , Outer(CurrentThreadScope)
179 Записывает в CurrentThreadScope значение this
```

<a id="sym-1239260"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 182 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(FName InPackageName,FName InOpName,FName InCookResultProjection,const ITargetPlatform * InTargetPlatform,const UObject * InObject)
```

AST · строки 182–194

```
184 Инициализирует — : DirectData(InPackageName, InOpName, InCookResultProjection, InTargetPlatform, InObject) , AccumulatedData(DirectData, GetCurrentThreadAccumulatedData()) , Outer(CurrentThreadScope)
188 Записывает в CurrentThreadScope значение this
190 Если (!Outer)
192   Записывает в InheritedExtensionScope значение MakeUnique<UE::FInheritedContextExtensionScope>(GetInheritedContextExtension())
```

<a id="sym-1239261"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 196 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(FName InPackageName,FName InOpName)
```

AST · строки 196–205

```
197 Инициализирует — : FPackageAccessRefScope(InPackageName, InOpName #if WITH_EDITOR , UE::Cook::ResultProjection::All #else , NAME_None #endif , nullptr, nullptr)
204 Пустое тело функции.
```

<a id="sym-1239262"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 207 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(const UObject * InObject,FName InOpName)
```

AST · строки 207–216

```
208 Инициализирует — : FPackageAccessRefScope(InObject->GetPackage()->GetFName(), InOpName #if WITH_EDITOR , UE::Cook::ResultProjection::All #else , NAME_None #endif , nullptr, InObject)
215 Пустое тело функции.
```

<a id="sym-1239263"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 218 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(FName InOpName)
```

AST · строки 218–227

```
219 Инициализирует — : FPackageAccessRefScope(NAME_None, InOpName #if WITH_EDITOR , UE::Cook::ResultProjection::All #else , NAME_None #endif , nullptr, nullptr)
226 Пустое тело функции.
```

<a id="sym-1239264"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 229 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(const ITargetPlatform * InTargetPlatform)
```

AST · строки 229–232

```
230 Инициализирует — : FPackageAccessRefScope(NAME_None, NAME_None, NAME_None, InTargetPlatform, nullptr)
231 Пустое тело функции.
```

<a id="sym-1239265"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 234 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::FPackageAccessRefScope(FPackageAccessRefScope::ECookResultProjectionType,FName InCookResultProjection)
```

AST · строки 234–238

```
236 Инициализирует — : FPackageAccessRefScope(NAME_None, NAME_None, InCookResultProjection, nullptr, nullptr)
237 Пустое тело функции.
```

<a id="sym-1239266"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::~FPackageAccessRefScope

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 240 · function

```
PackageAccessTracking_Private::FPackageAccessRefScope::~FPackageAccessRefScope()
```

AST · строки 240–244

```
242 Вызывает check(CurrentThreadScope == this)
243 Записывает в CurrentThreadScope значение Outer
```

<a id="sym-1239267"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::SetPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 246 · function

```
void PackageAccessTracking_Private::FPackageAccessRefScope::SetPackageName(FName InPackageName)
```

AST · строки 246–261

```
248 Вызывает checkfSlow(FPackageName::IsValidLongPackageName(InPackageName.ToString(), true), TEXT("Invalid package name: %s"), *InPackageName.ToString())
249 Вызывает checkf(CurrentThreadScope == this, TEXT("Invalid SetPackageName while a child scope is already on the stack. We have not yet implemented propagating a change in PackageName to child scopes' AccumulatedData."))
251 Записывает в DirectData.PackageName значение InPackageName
252 Если (Outer)
255   Записывает в AccumulatedData.PackageName значение !DirectData.PackageName.IsNone() ? DirectData.PackageName : Outer->AccumulatedData.PackageName
257 Иначе
259   Записывает в AccumulatedData.PackageName значение DirectData.PackageName
```

<a id="sym-1239268"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadScope

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 263 · function

```
FPackageAccessRefScope * PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadScope()
```

AST · строки 263–266

```
265 Возвращает CurrentThreadScope
```

<a id="sym-1239269"></a>

## PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData

Source/Runtime/CoreUObject/Private/Misc/PackageAccessTracking.cpp, строка 268 · function

```
FTrackedData * PackageAccessTracking_Private::FPackageAccessRefScope::GetCurrentThreadAccumulatedData()
```

AST · строки 268–271

```
270 Возвращает CurrentThreadScope ? &CurrentThreadScope->AccumulatedData : nullptr
```

<a id="sym-1239270"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 50 · prototype

```
DEFINE_LOG_CATEGORY(LogPackageName)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1239271"></a>

## FPackageName::IsShortPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 69 · function

```
bool FPackageName::IsShortPackageName(FStringView PossiblyLongName)
```

AST · строки 69–81

```
72 Перебор — for (TCHAR Char : PossiblyLongName)
74   Если (Char == '/')
76     Возвращает false
80 Возвращает true
```

<a id="sym-1239272"></a>

## FPackageName::IsShortPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 83 · function

```
bool FPackageName::IsShortPackageName(const FString & PossiblyLongName)
```

AST · строки 83–86

```
85 Возвращает IsShortPackageName(FStringView(PossiblyLongName))
```

<a id="sym-1239273"></a>

## FPackageName::IsShortPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 88 · function

```
bool FPackageName::IsShortPackageName(FName PossiblyLongName)
```

AST · строки 88–94

```
91 Объявляет — TCHAR Buffer[NAME_SIZE];
92 Объявляет — uint32 Len = PossiblyLongName.GetPlainNameString(Buffer);
93 Возвращает IsShortPackageName(FStringView(Buffer, static_cast<int32>(Len)))
```

<a id="sym-1239274"></a>

## FPackageName::GetShortName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 96 · function

```
FString FPackageName::GetShortName(FStringView LongName)
```

AST · строки 96–102

```
99 Объявляет — int32 IndexOfLastSlash = INDEX_NONE;
100 Вызывает LongName.FindLastChar(TEXT('/'), IndexOfLastSlash)
101 Возвращает FString(LongName.Mid(IndexOfLastSlash + 1))
```

<a id="sym-1239275"></a>

## FPackageName::GetShortName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 104 · function

```
FString FPackageName::GetShortName(const UPackage * Package)
```

AST · строки 104–108

```
106 Вызывает check(Package != NULL)
107 Возвращает GetShortName(Package->GetName())
```

<a id="sym-1239276"></a>

## FPackageName::GetShortName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 110 · function

```
FString FPackageName::GetShortName(const FName & LongName)
```

AST · строки 110–113

```
112 Возвращает GetShortName(LongName.ToString())
```

<a id="sym-1239277"></a>

## FPackageName::GetShortName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 115 · function

```
FString FPackageName::GetShortName(const TCHAR * LongName)
```

AST · строки 115–118

```
117 Возвращает GetShortName(FString(LongName))
```

<a id="sym-1239278"></a>

## FPackageName::GetShortFName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 120 · function

```
FName FPackageName::GetShortFName(FStringView LongName)
```

AST · строки 120–126

```
123 Объявляет — int32 IndexOfLastSlash = INDEX_NONE;
124 Вызывает LongName.FindLastChar(TEXT('/'), IndexOfLastSlash)
125 Возвращает FName(LongName.Mid(IndexOfLastSlash + 1))
```

<a id="sym-1239279"></a>

## FPackageName::GetShortFName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 128 · function

```
FName FPackageName::GetShortFName(const FName & LongName)
```

AST · строки 128–139

```
130 Объявляет — TCHAR LongNameStr[FName::StringBufferSize];
131 Вызывает LongName.ToString(LongNameStr)
133 Если (const TCHAR* Slash = FCString::Strrchr(LongNameStr, '/'))
135   Возвращает FName(Slash + 1)
138 Возвращает LongName
```

<a id="sym-1239280"></a>

## FPackageName::GetShortFName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 141 · function

```
FName FPackageName::GetShortFName(const TCHAR * LongName)
```

AST · строки 141–154

```
143 Если (LongName == nullptr)
145   Возвращает FName()
148 Если (const TCHAR* Slash = FCString::Strrchr(LongName, '/'))
150   Возвращает FName(Slash + 1)
153 Возвращает FName(LongName)
```

<a id="sym-1239281"></a>

## FPackageName::TryConvertGameRelativePackagePathToLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 156 · function

```
bool FPackageName::TryConvertGameRelativePackagePathToLocalPath(FStringView RelativePackagePath,FString & OutLocalPath)
```

AST · строки 156–170

```
158 Если (RelativePackagePath.StartsWith(TEXT("/"), ESearchCase::CaseSensitive))
161   Возвращает FPackageName::TryConvertLongPackageNameToFilename(FString(RelativePackagePath), OutLocalPath)
163 Иначе
166   Объявляет — const FString AbsoluteGameContentDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir());
167   Записывает в OutLocalPath значение AbsoluteGameContentDir / FString(RelativePackagePath)
168   Возвращает true
```

<a id="sym-1239282"></a>

## FLongPackagePathsSingleton::Get

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 172 · function

```
FLongPackagePathsSingleton & FLongPackagePathsSingleton::Get()
```

Границы Ctags · строки 172–176

```
174 Объявляет — static FLongPackagePathsSingleton Singleton;
175 Возвращает Singleton
```

<a id="sym-1239283"></a>

## RegisterMountPointForPluginManager

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 182 · function

```
void RegisterMountPointForPluginManager(const FString & RootPath,const FString & ContentPath)
```

AST · строки 182–185

```
184 Операция — (void)FPackageName::RegisterMountPoint(RootPath, ContentPath)
```

<a id="sym-1239284"></a>

## FLongPackagePathsSingleton::OnCoreUObjectInitialized

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 187 · function

```
void FLongPackagePathsSingleton::OnCoreUObjectInitialized()
```

AST · строки 187–195

```
191 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
192 Вызывает PluginManager.SetRegisterMountPointDelegate(IPluginManager::FRegisterMountPointDelegate::CreateStatic(&RegisterMountPointForPluginManager))
193 Вызывает PluginManager.SetUnRegisterMountPointDelegate(IPluginManager::FRegisterMountPointDelegate::CreateStatic(&FPackageName::UnRegisterMountPoint))
194 Вызывает UE::CoreUObject::Private::PluginHandler::Install()
```

<a id="sym-1239285"></a>

## FLongPackagePathsSingleton::TryNormalizePaths

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 197 · function

```
bool FLongPackagePathsSingleton::TryNormalizePaths(FStringView InLongPackageName,FStringView InLocalPath,FString & OutLongPackageName,FString & OutLocalPathStandard,FString & OutLocalPathAbsolute,bool bSilenceLogs)
```

AST · строки 197–209

```
200 Если (!TryNormalizeLongPackageNamePath(InLongPackageName, OutLongPackageName, bSilenceLogs))
202   Возвращает false
204 Если (!TryNormalizeLocalPath(InLocalPath, OutLocalPathStandard, OutLocalPathAbsolute, bSilenceLogs))
206   Возвращает false
208 Возвращает true
```

<a id="sym-1239286"></a>

## FLongPackagePathsSingleton::TryNormalizeLongPackageNamePath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 211 · function

```
bool FLongPackagePathsSingleton::TryNormalizeLongPackageNamePath(FStringView InLongPackageName,FString & OutLongPackageName,bool bSilenceLogs)
```

AST · строки 211–242

```
214 Объявляет — int32 NumBackSlashes = 0;
215 Объявляет — int32 LenLongPackageName = InLongPackageName.Len();
216 Цикл — for (int32 N = 0; N < LenLongPackageName; ++N)
218   Объявляет — TCHAR C = InLongPackageName.GetData()[N];
219   Если (C == '\\')
221     Операция — ++NumBackSlashes
224 Если (LenLongPackageName == 0 || InLongPackageName[0] != '/' || NumBackSlashes > 0)
226   Если (!bSilenceLogs)
228     Вызывает UE_LOGF(LogPackageName, Error, "Invalid LongPackageName for mount point: \"%.*ls\". Callstack:", InLongPackageName.Len(), InLongPackageName.GetData())
231     Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
233   Возвращает false
236 Записывает в OutLongPackageName значение InLongPackageName
237 Если (!OutLongPackageName.EndsWith("/"))
239   Обновляет OutLongPackageName операцией += с TEXT("/")
241 Возвращает true
```

<a id="sym-1239287"></a>

## FLongPackagePathsSingleton::TryNormalizeLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 244 · function

```
bool FLongPackagePathsSingleton::TryNormalizeLocalPath(FStringView InLocalPath,FString & OutLocalPathStandard,FString & OutLocalPathAbsolute,bool bSilenceLogs)
```

AST · строки 244–281

```
248 Записывает в OutLocalPathAbsolute значение InLocalPath
249 Если (FPaths::IsRelative(OutLocalPathAbsolute))
251   Записывает в OutLocalPathAbsolute значение FPaths::ConvertRelativePathToFull(OutLocalPathAbsolute)
254   Если (OutLocalPathAbsolute.Len() <= 1)
256     Записывает в OutLocalPathAbsolute значение InLocalPath
257     Если (!bSilenceLogs)
259       Вызывает UE_LOGF(LogPackageName, Warning, "Unable to convert mount point relative path: %.*ls", InLocalPath.Len(), InLocalPath.GetData())
266 Записывает в OutLocalPathStandard значение IFileManager::Get().ConvertToRelativePath(*OutLocalPathAbsolute)
269 Если (!OutLocalPathStandard.EndsWith(TEXT("/"), ESearchCase::CaseSensitive))
271   Обновляет OutLocalPathStandard операцией += с TEXT("/")
276 Объявляет — TStringBuilder<256> AbsolutePathBuilder;
277 Вызывает FPathViews::ToAbsolutePath(OutLocalPathStandard, AbsolutePathBuilder)
278 Записывает в OutLocalPathAbsolute значение AbsolutePathBuilder
280 Возвращает true
```

<a id="sym-1239288"></a>

## FLongPackagePathsSingleton::InsertMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 283 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::InsertMountPoint(const FString & RootPath,const FString & ContentPath)
```

AST · строки 283–332

```
285 Объявляет — using namespace UE::PackageName;
287 Объявляет — FMountPointKeyByStrings SearchKey;
288 Объявляет — FString LocalPathAbsolute;
289 Если (!TryNormalizePaths(RootPath, ContentPath, SearchKey.LongPackageName, SearchKey.LocalPathStandard, LocalPathAbsolute, false /* bSilenceLogs */))
292   Возвращает TRefCountPtr<UE::PackageName::IMountPoint>()
294 Объявляет — uint32 SearchHash = GetTypeHash(SearchKey);
296 Объявляет — TRefCountPtr<IMountPoint> PublicMountPoint;
297 Объявляет — FMountPoint* MountPoint = nullptr;
299 Объявляет — UE::TWriteScopeLock ScopeLock(MountLock);
302 Объявляет — FMountPointKeyByPtr* Existing = MountPoints.FindByHash(SearchHash, SearchKey);
303 Если (Existing)
305   Записывает в MountPoint значение Existing->GetMountPoint()
307 Иначе
309   Записывает в MountPoint значение new FMountPoint(FString(SearchKey.LongPackageName), FString(SearchKey.LocalPathStandard), FString(LocalPathAbsolute), EMountFlags::Removable)
311   Вызывает MountPoints.AddByHash(SearchHash, FMountPointKeyByPtr(*MountPoint))
313 Записывает в PublicMountPoint значение MountPoint
314 Записывает в RootPathTree.FindOrAdd(MountPoint->GetRootPath()) значение MountPoint
315 Записывает в ContentPathTree.FindOrAdd(MountPoint->GetContentPathRelative()) значение MountPoint
316 Записывает в ContentPathTree.FindOrAdd(MountPoint->GetContentPathAbsolute()) значение MountPoint
318 Объявляет — bool bRemoveFromContainer;
319 Вызывает MountPoint->SetMounted(true, ScopeLock, PublicMountPoint, bRemoveFromContainer)
321 Вызывает MountPoint->SetMountOrder(NextMountOrder++)
322 Если (NextMountOrder == 0)
325   Вызывает ReassignMountOrders()
327 Вызывает check(!bRemoveFromContainer)
330 Вызывает BroadcastMountPointMounted(PublicMountPoint, MountPoint)
331 Возвращает PublicMountPoint
```

<a id="sym-1239289"></a>

## FLongPackagePathsSingleton::BroadcastMountPointMounted

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 334 · function

```
void FLongPackagePathsSingleton::BroadcastMountPointMounted(const TRefCountPtr<UE::PackageName::IMountPoint> & PublicMountPoint,UE::PackageName::FMountPoint * MountPoint)
```

AST · строки 334–358

```
337 Объявляет — using namespace UE::PackageName;
339 Вызывает check(PublicMountPoint && PublicMountPoint.GetReference() == MountPoint)
342 Ветка препроцессора — #if !NO_LOGGING
343   Объявляет — FString Message = FString::Printf(TEXT("FPackageName: Mount point added: '%s' mounted to '%s'"), *MountPoint->GetContentPathRelative(), *MountPoint->GetRootPath());
345   Если (IsEngineStartupModuleLoadingComplete())
347     Вызывает UE_LOGF(LogPackageName, Log, "%ls", *Message)
349   Иначе
351     Вызывает UE_LOGF(LogPackageName, Verbose, "%ls", *Message)
356 Вызывает FPackageName::OnMountPointMounted().Broadcast(PublicMountPoint)
357 Вызывает FPackageName::OnContentPathMounted().Broadcast(MountPoint->GetRootPath(), MountPoint->GetContentPathRelative())
```

<a id="sym-1239290"></a>

## FLongPackagePathsSingleton::InsertMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 360 · function

```
void FLongPackagePathsSingleton::InsertMountPoint(const TRefCountPtr<UE::PackageName::IMountPoint> & PublicMountPoint)
```

AST · строки 360–399

```
362 Объявляет — using namespace UE::PackageName;
364 Если (!PublicMountPoint)
366   Завершает вызов без значения
368 Объявляет — FMountPoint* MountPoint = PublicMountPoint->AsFMountPoint();
369 Если (!MountPoint)
371   Вызывает UE_LOGF(LogPackageName, Error, "IMountPoint passed to FPackageName that is not an FMountPoint subclass. This is unexpected, all IMountPoints should be FMountPoint. " "LongPackageName: %.*ls, LocalPathStandard: %.*ls", PublicMountPoint->GetLongPackageName().Len(), PublicMountPoint->GetLongPackageName().GetData(), PublicMountPoint->GetLocalPathStandard().Len(), PublicMountPoint->GetLocalPathStandard().GetData())
375   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
376   Завершает вызов без значения
380 Объявляет — UE::TWriteScopeLock ScopeLock(MountLock);
382 Записывает в RootPathTree.FindOrAdd(MountPoint->GetRootPath()) значение MountPoint
383 Записывает в ContentPathTree.FindOrAdd(MountPoint->GetContentPathRelative()) значение MountPoint
384 Записывает в ContentPathTree.FindOrAdd(MountPoint->GetContentPathAbsolute()) значение MountPoint
386 Объявляет — bool bRemoveFromContainer;
387 Вызывает MountPoint->SetMounted(true, ScopeLock, PublicMountPoint, bRemoveFromContainer)
389 Вызывает MountPoint->SetMountOrder(NextMountOrder++)
390 Если (NextMountOrder == 0)
393   Вызывает ReassignMountOrders()
395 Вызывает check(!bRemoveFromContainer)
398 Вызывает BroadcastMountPointMounted(PublicMountPoint, MountPoint)
```

<a id="sym-1239291"></a>

## FLongPackagePathsSingleton::ReassignMountOrders

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 401 · function

```
void FLongPackagePathsSingleton::ReassignMountOrders()
```

AST · строки 401–424

```
403 Объявляет — using namespace UE::PackageName;
406 Объявляет — TArray<FMountPoint*> SortedMountPoints;
407 Вызывает SortedMountPoints.Reserve(MountPoints.Num())
408 Перебор — for (const FMountPointKeyByPtr& Ptr : MountPoints)
410   Вызывает SortedMountPoints.Add(Ptr.GetMountPoint())
415 Вызывает Algo::Sort(SortedMountPoints, [](const FMountPoint* A, const FMountPoint* B) { return A->GetMountOrder() < B->GetMountOrder(); })
419 Записывает в NextMountOrder значение 0
420 Перебор — for (FMountPoint* MountPoint : SortedMountPoints)
422   Вызывает MountPoint->SetMountOrder(NextMountOrder++)
```

<a id="sym-1239292"></a>

## FLongPackagePathsSingleton::ReassignMountOrders::__anonfcec017f0102

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 416 · function

```
FLongPackagePathsSingleton::ReassignMountOrders::__anonfcec017f0102(const FMountPoint* A, const FMountPoint* B)
```

Лямбда AST · строки 416–418

```
415 Захват лямбды — []
417 Возвращает A->GetMountOrder() < B->GetMountOrder()
```

<a id="sym-1239293"></a>

## FLongPackagePathsSingleton::RemoveMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 426 · function

```
void FLongPackagePathsSingleton::RemoveMountPoint(const FString & RootPath,const FString & ContentPath)
```

AST · строки 426–462

```
428 Объявляет — using namespace UE::PackageName;
430 Объявляет — FMountPointKeyByStrings SearchKey;
431 Объявляет — FString LocalPathAbsolute;
432 Если (!TryNormalizePaths(RootPath, ContentPath, SearchKey.LongPackageName, SearchKey.LocalPathStandard, LocalPathAbsolute, true /* bSilenceLogs */))
435   Вызывает UE_LOGF(LogPackageName, Display, "FPackageName: Mount point remove failed: invalid input LongPackageName ('%ls') or LocalPath ('%ls').", *RootPath, *ContentPath)
438   Завершает вызов без значения
440 Объявляет — uint32 SearchHash = GetTypeHash(SearchKey);
442 Объявляет — TRefCountPtr<IMountPoint> PublicMountPoint;
443 Объявляет — FMountPoint* MountPoint = nullptr;
445 Объявляет — UE::TWriteScopeLock ScopeLock(MountLock);
446 Объявляет — FMountPointKeyByPtr* ExistingPtr = MountPoints.FindByHash(SearchHash, SearchKey);
447 Если (!ExistingPtr)
449   Вызывает UE_LOGF(LogPackageName, Display, "FPackageName: Mount point remove failed: no MountPoint found mapping '%ls' to '%ls'", *SearchKey.LocalPathStandard, *SearchKey.LongPackageName)
452   Завершает вызов без значения
454 Записывает в MountPoint значение ExistingPtr->GetMountPoint()
455 Записывает в PublicMountPoint значение MountPoint
456 Если (!TryRemoveMountPointInternal(PublicMountPoint, ScopeLock, MountPoint))
458   Завершает вызов без значения
461 Вызывает BroadcastMountPointDismounted(PublicMountPoint, MountPoint)
```

<a id="sym-1239294"></a>

## FLongPackagePathsSingleton::TryRemoveMountPointInternal

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 464 · function

```
bool FLongPackagePathsSingleton::TryRemoveMountPointInternal(const TRefCountPtr<UE::PackageName::IMountPoint> & InternallyHeldMountPoint,UE::TWriteScopeLock<FTransactionallySafeRWLock> & ProofOfWriteLock,UE::PackageName::FMountPoint * MountPoint)
```

AST · строки 464–551

```
468 Объявляет — using namespace UE::PackageName;
473 Если (!MountPoint->IsRemovable())
475   Вызывает UE_LOGF(LogPackageName, Display, "FPackageName: Mount point remove failed: MountPoint mapping '%ls' to '%ls' is a default mapping and is not removable.", *MountPoint->GetContentPathRelative(), *MountPoint->GetRootPath())
477   Возвращает false
480 Объявляет — bool bRootPathExisted;
481 Объявляет — bool bContentPathRelativeExisted;
482 Объявляет — bool bContentPathAbsoluteExisted;
483 Вызывает RootPathTree.Remove(MountPoint->GetRootPath(), &bRootPathExisted)
484 Вызывает ContentPathTree.Remove(MountPoint->GetContentPathRelative(), &bContentPathRelativeExisted)
485 Вызывает ContentPathTree.Remove(MountPoint->GetContentPathAbsolute(), &bContentPathAbsoluteExisted)
486 Если (bRootPathExisted || bContentPathRelativeExisted || bContentPathAbsoluteExisted)
490   Объявляет — FMountPoint* NewRootPath = nullptr;
491   Объявляет — FMountPoint* NewContentPathRelative = nullptr;
492   Объявляет — FMountPoint* NewContentPathAbsolute = nullptr;
493   Перебор — for (const FMountPointKeyByPtr& OtherMountPtr : MountPoints)
495     Объявляет — FMountPoint* OtherMount = OtherMountPtr.GetMountPoint();
496     Вызывает CA_ASSUME(OtherMount != nullptr)
497     Если (OtherMount == MountPoint || !OtherMount->IsMounted())
499       Переходит к следующей итерации — continue;
501     Если (bRootPathExisted && OtherMount->GetRootPath().Equals( MountPoint->GetRootPath(), ESearchCase::IgnoreCase))
504       Если (NewRootPath == nullptr || OtherMount->GetMountOrder() > NewRootPath->GetMountOrder())
507         Записывает в NewRootPath значение OtherMount
510     Если (bContentPathRelativeExisted && OtherMount->GetContentPathRelative().Equals( MountPoint->GetContentPathRelative(), ESearchCase::IgnoreCase))
513       Если (NewContentPathRelative == nullptr || OtherMount->GetMountOrder() > NewContentPathRelative->GetMountOrder())
516         Записывает в NewContentPathRelative значение OtherMount
519     Если (bContentPathAbsoluteExisted && OtherMount->GetContentPathAbsolute().Equals( MountPoint->GetContentPathAbsolute(), ESearchCase::IgnoreCase))
522       Если (NewContentPathAbsolute == nullptr || OtherMount->GetMountOrder() > NewContentPathAbsolute->GetMountOrder())
525         Записывает в NewContentPathAbsolute значение OtherMount
529   Если (NewRootPath)
531     Записывает в RootPathTree.FindOrAdd(NewRootPath->GetRootPath()) значение NewRootPath
533   Если (NewContentPathRelative)
535     Записывает в ContentPathTree.FindOrAdd(NewContentPathRelative->GetContentPathRelative()) значение NewContentPathRelative
537   Если (NewContentPathAbsolute)
539     Записывает в ContentPathTree.FindOrAdd(NewContentPathAbsolute->GetContentPathAbsolute()) значение NewContentPathAbsolute
543 Объявляет — bool bRemoveFromContainer;
544 Вызывает MountPoint->SetMounted(false, ProofOfWriteLock, InternallyHeldMountPoint, bRemoveFromContainer)
545 Если (bRemoveFromContainer)
547   Вызывает MountPoints.Remove(FMountPointKeyByPtr(*MountPoint))
550 Возвращает true
```

<a id="sym-1239295"></a>

## FLongPackagePathsSingleton::BroadcastMountPointDismounted

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 553 · function

```
void FLongPackagePathsSingleton::BroadcastMountPointDismounted(const TRefCountPtr<UE::PackageName::IMountPoint> & PublicMountPoint,UE::PackageName::FMountPoint * MountPoint)
```

AST · строки 553–564

```
556 Объявляет — using namespace UE::PackageName;
558 Вызывает check(PublicMountPoint && PublicMountPoint.GetReference() == MountPoint)
559 Вызывает UE_LOGF(LogPackageName, Display, "FPackageName: Mount point removed: '%ls' unmounted from '%ls'", *MountPoint->GetContentPathRelative(), *MountPoint->GetRootPath())
562 Вызывает FPackageName::OnMountPointDismounted().Broadcast(PublicMountPoint)
563 Вызывает FPackageName::OnContentPathDismounted().Broadcast(MountPoint->GetRootPath(), MountPoint->GetContentPathRelative())
```

<a id="sym-1239296"></a>

## FLongPackagePathsSingleton::RemoveMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 566 · function

```
void FLongPackagePathsSingleton::RemoveMountPoint(const TRefCountPtr<UE::PackageName::IMountPoint> & PublicMountPoint)
```

AST · строки 566–598

```
568 Объявляет — using namespace UE::PackageName;
570 Если (!PublicMountPoint)
572   Завершает вызов без значения
574 Объявляет — FMountPoint* MountPoint = PublicMountPoint->AsFMountPoint();
575 Если (!MountPoint)
577   Вызывает UE_LOGF(LogPackageName, Error, "IMountPoint passed to FPackageName that is not an FMountPoint subclass. This is unexpected, all IMountPoints should be FMountPoint. " "LongPackageName: %.*ls, LocalPathStandard: %.*ls", PublicMountPoint->GetLongPackageName().Len(), PublicMountPoint->GetLongPackageName().GetData(), PublicMountPoint->GetLocalPathStandard().Len(), PublicMountPoint->GetLocalPathStandard().GetData())
581   Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
582   Завершает вызов без значения
589 Объявляет — TRefCountPtr<IMountPoint> InternallyHeldMountPoint = PublicMountPoint;
591 Объявляет — UE::TWriteScopeLock ScopeLock(MountLock);
592 Если (!TryRemoveMountPointInternal(InternallyHeldMountPoint, ScopeLock, MountPoint))
594   Завершает вызов без значения
597 Вызывает BroadcastMountPointDismounted(InternallyHeldMountPoint, MountPoint)
```

<a id="sym-1239297"></a>

## FLongPackagePathsSingleton::FindMountPointByRootPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 601 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindMountPointByRootPackageName(FStringView RootLongPackageName)
```

AST · строки 601–640

```
603 Объявляет — using namespace UE::PackageName;
605 Объявляет — FString LongPackageName;
606 Если (!TryNormalizeLongPackageNamePath(RootLongPackageName, LongPackageName, true /* bSilenceLogs */))
608   Возвращает TRefCountPtr<UE::PackageName::IMountPoint>()
612 Объявляет — UE::TReadScopeLock ScopeLock(MountLock);
615 Объявляет — FMountPoint** ExistingPtr = RootPathTree.Find(LongPackageName);
616 Если (ExistingPtr)
618   Возвращает TRefCountPtr<IMountPoint>(*ExistingPtr)
622 Объявляет — FMountPoint* HighestPriorityExisting = nullptr;
623 Перебор — for (const FMountPointKeyByPtr& ExistingKey : MountPoints)
625   Объявляет — FMountPoint* Existing = ExistingKey.GetMountPoint();
626   Если (Existing->GetLongPackageName().Equals(LongPackageName, ESearchCase::IgnoreCase))
628     Если (FMountPoint::IsHigherOverridePriority(Existing, HighestPriorityExisting))
630       Записывает в HighestPriorityExisting значение Existing
634 Если (HighestPriorityExisting)
636   Возвращает TRefCountPtr<IMountPoint>(HighestPriorityExisting)
639 Возвращает TRefCountPtr<UE::PackageName::IMountPoint>()
```

<a id="sym-1239298"></a>

## FLongPackagePathsSingleton::FindMountPointByRootLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 643 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindMountPointByRootLocalPath(FStringView RootLocalPath)
```

AST · строки 643–683

```
645 Объявляет — using namespace UE::PackageName;
647 Объявляет — FString LocalPathStandard;
648 Объявляет — FString LocalPathAbsolute;
649 Если (!TryNormalizeLocalPath(RootLocalPath, LocalPathStandard, LocalPathAbsolute, true /* bSilenceLogs */))
651   Возвращает TRefCountPtr<UE::PackageName::IMountPoint>()
655 Объявляет — UE::TReadScopeLock ScopeLock(MountLock);
658 Объявляет — FMountPoint** ExistingPtr = ContentPathTree.Find(LocalPathStandard);
659 Если (ExistingPtr)
661   Возвращает TRefCountPtr<IMountPoint>(*ExistingPtr)
665 Объявляет — FMountPoint* HighestPriorityExisting = nullptr;
666 Перебор — for (const FMountPointKeyByPtr& ExistingKey : MountPoints)
668   Объявляет — FMountPoint* Existing = ExistingKey.GetMountPoint();
669   Если (Existing->GetLocalPathStandard().Equals(LocalPathStandard, ESearchCase::IgnoreCase))
671     Если (FMountPoint::IsHigherOverridePriority(Existing, HighestPriorityExisting))
673       Записывает в HighestPriorityExisting значение Existing
677 Если (HighestPriorityExisting)
679   Возвращает TRefCountPtr<IMountPoint>(HighestPriorityExisting)
682 Возвращает TRefCountPtr<UE::PackageName::IMountPoint>()
```

<a id="sym-1239299"></a>

## FLongPackagePathsSingleton::FindMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 686 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindMountPoint(FStringView RootLongPackageName,FStringView RootLocalPath)
```

AST · строки 686–710

```
688 Объявляет — using namespace UE::PackageName;
690 Объявляет — FMountPointKeyByStrings SearchKey;
691 Объявляет — FString LocalPathAbsolute;
692 Если (!TryNormalizePaths(RootLongPackageName, RootLocalPath, SearchKey.LongPackageName, SearchKey.LocalPathStandard, LocalPathAbsolute, true /* bSilenceLogs */))
695   Возвращает TRefCountPtr<UE::PackageName::IMountPoint>()
697 Объявляет — uint32 SearchHash = GetTypeHash(SearchKey);
700 Объявляет — UE::TReadScopeLock ScopeLock(MountLock);
701 Объявляет — FMountPoint* MountPoint = nullptr;
703 Объявляет — FMountPointKeyByPtr* Existing = MountPoints.FindByHash(SearchHash, SearchKey);
704 Если (Existing)
706   Возвращает TRefCountPtr<IMountPoint>(Existing->GetMountPoint())
708 Возвращает TRefCountPtr<UE::PackageName::IMountPoint>()
```

<a id="sym-1239300"></a>

## FLongPackagePathsSingleton::FindOrAddMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 713 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindOrAddMountPoint(FStringView RootLongPackageName,FStringView RootLocalPath)
```

AST · строки 713–751

```
715 Объявляет — using namespace UE::PackageName;
717 Объявляет — FMountPointKeyByStrings SearchKey;
718 Объявляет — FString LocalPathAbsolute;
719 Если (!TryNormalizePaths(RootLongPackageName, RootLocalPath, SearchKey.LongPackageName, SearchKey.LocalPathStandard, LocalPathAbsolute, false /* bSilenceLogs */))
722   Возвращает TRefCountPtr<UE::PackageName::IMountPoint>()
724 Объявляет — uint32 SearchHash = GetTypeHash(SearchKey);
728 Объявляет — UE::TReadScopeLock ReadScopeLock(MountLock);
729 Объявляет — FMountPointKeyByPtr* Existing = MountPoints.FindByHash(SearchHash, SearchKey);
730 Если (Existing)
732   Возвращает TRefCountPtr<IMountPoint>(Existing->GetMountPoint())
737 Объявляет — UE::TWriteScopeLock WriteScopeLock(MountLock);
740 Объявляет — FMountPointKeyByPtr* Existing = MountPoints.FindByHash(SearchHash, SearchKey);
741 Если (Existing)
743   Возвращает TRefCountPtr<IMountPoint>(Existing->GetMountPoint())
746 Объявляет — FMountPoint* MountPoint = new FMountPoint(MoveTemp(SearchKey.LongPackageName), MoveTemp(SearchKey.LocalPathStandard), MoveTemp(LocalPathAbsolute), EMountFlags::Removable);
748 Вызывает MountPoints.AddByHash(SearchHash, FMountPointKeyByPtr(*MountPoint))
749 Возвращает TRefCountPtr<UE::PackageName::IMountPoint>(MountPoint)
```

<a id="sym-1239301"></a>

## FLongPackagePathsSingleton::FindMountPointByChildLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 754 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindMountPointByChildLongPackageName(FStringView ChildLongPackageName)
```

AST · строки 754–775

```
756 Объявляет — using namespace UE::PackageName;
758 Объявляет — FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
760 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
761 Объявляет — FMountPoint* const* MountPointPtr = Paths.RootPathTree.FindClosestValue(ChildLongPackageName);
762 Если (!MountPointPtr)
764   Возвращает TRefCountPtr<IMountPoint>()
766 Объявляет — FMountPoint* MountPoint = *MountPointPtr;
770 Если (!FPathViews::IsParentPathOf(MountPoint->GetRootPath(), ChildLongPackageName))
772   Возвращает TRefCountPtr<IMountPoint>()
774 Возвращает TRefCountPtr<IMountPoint>(MountPoint)
```

<a id="sym-1239302"></a>

## FLongPackagePathsSingleton::MountPointExists

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 777 · function

```
bool FLongPackagePathsSingleton::MountPointExists(FStringView RootPath)
```

AST · строки 777–781

```
779 Объявляет — UE::TReadScopeLock ScopeLock(MountLock);
780 Возвращает RootPathTree.Contains(RootPath) || RootPath == MemoryRootPath
```

<a id="sym-1239303"></a>

## FLongPackagePathsSingleton::FLongPackagePathsSingleton

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 783 · function

```
FLongPackagePathsSingleton::FLongPackagePathsSingleton()
```

Границы Ctags · строки 783–924

```
799 Объявляет — using namespace UE::PackageName;
801 Вызывает SCOPED_BOOT_TIMING("FPackageName::FLongPackagePathsSingleton")
803 Записывает в ConfigRootPath значение TEXT("/Config/")
804 Записывает в EngineRootPath значение TEXT("/Engine/")
805 Записывает в GameRootPath значение TEXT("/Game/")
806 Записывает в ScriptRootPath значение TEXT("/Script/")
807 Записывает в MemoryRootPath значение TEXT("/Memory/")
808 Записывает в TempRootPath значение TEXT("/Temp/")
810 Записывает в VerseSubPath значение TEXT("/_Verse")
812 Записывает в EngineContentPath значение FPaths::EngineContentDir()
813 Записывает в ContentPathShort значение TEXT("../../Content/")
814 Записывает в EngineShadersPath значение FPaths::EngineDir() / TEXT("Shaders/")
815 Записывает в EngineShadersPathShort значение TEXT("../../Shaders/")
816 Записывает в GameContentPath значение FPaths::ProjectContentDir()
817 Записывает в GameConfigPath значение FPaths::ProjectConfigDir()
818 Записывает в GameScriptPath значение FPaths::ProjectDir() / TEXT("Script/")
819 Записывает в GameSavedPath значение FPaths::ProjectSavedDir()
821 Объявляет — FString RebasedGameDir = FString::Printf(TEXT("../../../%s/"), FApp::GetProjectName());
823 Записывает в GameContentPathRebased значение RebasedGameDir / TEXT("Content/")
824 Записывает в GameConfigPathRebased значение RebasedGameDir / TEXT("Config/")
825 Записывает в GameScriptPathRebased значение RebasedGameDir / TEXT("Script/")
826 Записывает в GameSavedPathRebased значение RebasedGameDir / TEXT("Saved/")
827 Объявляет — UE::TWriteScopeLock ScopeLock(MountLock);
829 Объявляет — auto LocalInsertMountPoint = [this, &ScopeLock](const FString& RootPath, const FString& ContentPathRelative, EMountFlags InFlags) { // Don't call TryNormalizePaths, because that calls FPaths::ConvertRelativePathToFull followed by
		// IFileManager::Get().ConvertToRelativePath, and that combination will convert ../../../Engine/Content
		// into ../../Content, which we don't want here; we want to enter in the full ../../.. path for some entries. TStringBuilder<256> AbsolutePathBuilder; FPathViews::ToAbsolutePath(ContentPathRelative, AbsolutePathBuilder); FMountPointKeyByStrings SearchKey(RootPath, ContentPathRelative); FMountPointKeyByPtr* ExistingFullKey = MountPoints.FindByHash(GetTypeHash(SearchKey), SearchKey); if (ExistingFullKey) { // Duplicates can occur in our manual list if e.g. GameContentPathRebased == GameContentPath. // If we call LocalInsertMountPoint with the same pair of LongPackageName, LocalPath as one we've done // earlier, just skip it. return; } FMountPoint* MountPoint = new FMountPoint(FString(RootPath), FString(ContentPathRelative), FString(AbsolutePathBuilder), InFlags); TRefCountPtr<IMountPoint> MountPointRefCount = MountPoint; MountPoint->SetMountOrder(NextMountOrder++); bool bAlreadyExisted; MountPoints.Add(FMountPointKeyByPtr(*MountPoint), &bAlreadyExisted); check(!bAlreadyExisted); // Impossible for it to already exist, because we called Find above. bool bRemoveFromContainer; MountPoint->SetMounted(true, ScopeLock, MountPointRefCount, bRemoveFromContainer); check(!bRemoveFromContainer); // Should only be settable to true when calling SetMounted(false). // We are appending to the MountPoint list, and will have only a few duplicates. If any duplicates do occur, // keep the MountPoint that was appended earlier as the registered mountpoint, and mark it as higher priority // than the current one. FMountPoint*& ExistingRootPath = RootPathTree.FindOrAdd(MountPoint->GetRootPath()); if (!ExistingRootPath) { ExistingRootPath = MountPoint; } else { if (ExistingRootPath->GetMountOrder() < MountPoint->GetMountOrder()) { ExistingRootPath->SetMountOrder(NextMountOrder++); } } FMountPoint*& ExistingContentPathRelative = ContentPathTree.FindOrAdd(MountPoint->GetContentPathRelative()); if (!ExistingContentPathRelative) { ExistingContentPathRelative = MountPoint; } else { if (ExistingContentPathRelative->GetMountOrder() < MountPoint->GetMountOrder()) { ExistingContentPathRelative->SetMountOrder(NextMountOrder++); } } FMountPoint*& ExistingContentPathAbsolute = ContentPathTree.FindOrAdd(MountPoint->GetContentPathAbsolute()); if (!ExistingContentPathAbsolute) { ExistingContentPathAbsolute = MountPoint; } else { if (ExistingContentPathAbsolute->GetMountOrder() < MountPoint->GetMountOrder()) { ExistingContentPathAbsolute->SetMountOrder(NextMountOrder++); } } };
900 Вызывает LocalInsertMountPoint(EngineRootPath, EngineContentPath, EMountFlags::NotReadOnly)
901 Вызывает LocalInsertMountPoint(EngineRootPath, EngineShadersPath, EMountFlags::NotReadOnly | EMountFlags::Alias)
902 Вызывает LocalInsertMountPoint(GameRootPath, GameContentPath, EMountFlags::NotReadOnly)
903 Вызывает LocalInsertMountPoint(ScriptRootPath, GameScriptPath, EMountFlags::ReadOnly)
904 Вызывает LocalInsertMountPoint(TempRootPath, GameSavedPath, EMountFlags::ReadOnly)
905 Вызывает LocalInsertMountPoint(ConfigRootPath, GameConfigPath, EMountFlags::ReadOnly)
908 Вызывает LocalInsertMountPoint(EngineRootPath, EngineShadersPathShort, EMountFlags::NotReadOnly | EMountFlags::Alias)
909 Если (FPaths::IsSamePath(GameContentPath, ContentPathShort))
914   Вызывает LocalInsertMountPoint(GameRootPath, ContentPathShort, EMountFlags::NotReadOnly | EMountFlags::Alias)
916 Иначе
918   Вызывает LocalInsertMountPoint(EngineRootPath, ContentPathShort, EMountFlags::NotReadOnly | EMountFlags::Alias)
920 Вызывает LocalInsertMountPoint(GameRootPath, GameContentPathRebased, EMountFlags::NotReadOnly | EMountFlags::Alias)
921 Вызывает LocalInsertMountPoint(ScriptRootPath, GameScriptPathRebased, EMountFlags::ReadOnly | EMountFlags::Alias)
922 Вызывает LocalInsertMountPoint(TempRootPath, GameSavedPathRebased, EMountFlags::ReadOnly | EMountFlags::Alias)
923 Вызывает LocalInsertMountPoint(ConfigRootPath, GameConfigPathRebased, EMountFlags::ReadOnly | EMountFlags::Alias)
```

<a id="sym-1239304"></a>

## FLongPackagePathsSingleton::FLongPackagePathsSingleton::__anonfcec017f0202

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 831 · function

```
FLongPackagePathsSingleton::FLongPackagePathsSingleton::__anonfcec017f0202(const FString& RootPath, const FString& ContentPathRelative, EMountFlags InFlags)
```

Лямбда AST · строки 831–898

```
829 Захват лямбды — [this, &ScopeLock]
835 Объявляет — TStringBuilder<256> AbsolutePathBuilder;
836 Вызывает FPathViews::ToAbsolutePath(ContentPathRelative, AbsolutePathBuilder)
837 Объявляет — FMountPointKeyByStrings SearchKey(RootPath, ContentPathRelative);
838 Объявляет — FMountPointKeyByPtr* ExistingFullKey = MountPoints.FindByHash(GetTypeHash(SearchKey), SearchKey);
839 Если (ExistingFullKey)
844   Завершает вызов без значения
847 Объявляет — FMountPoint* MountPoint = new FMountPoint(FString(RootPath), FString(ContentPathRelative), FString(AbsolutePathBuilder), InFlags);
849 Объявляет — TRefCountPtr<IMountPoint> MountPointRefCount = MountPoint;
850 Вызывает MountPoint->SetMountOrder(NextMountOrder++)
851 Объявляет — bool bAlreadyExisted;
852 Вызывает MountPoints.Add(FMountPointKeyByPtr(*MountPoint), &bAlreadyExisted)
853 Вызывает check(!bAlreadyExisted)
855 Объявляет — bool bRemoveFromContainer;
856 Вызывает MountPoint->SetMounted(true, ScopeLock, MountPointRefCount, bRemoveFromContainer)
857 Вызывает check(!bRemoveFromContainer)
862 Объявляет — FMountPoint*& ExistingRootPath = RootPathTree.FindOrAdd(MountPoint->GetRootPath());
863 Если (!ExistingRootPath)
865   Записывает в ExistingRootPath значение MountPoint
867 Иначе
869   Если (ExistingRootPath->GetMountOrder() < MountPoint->GetMountOrder())
871     Вызывает ExistingRootPath->SetMountOrder(NextMountOrder++)
874 Объявляет — FMountPoint*& ExistingContentPathRelative = ContentPathTree.FindOrAdd(MountPoint->GetContentPathRelative());
875 Если (!ExistingContentPathRelative)
877   Записывает в ExistingContentPathRelative значение MountPoint
879 Иначе
881   Если (ExistingContentPathRelative->GetMountOrder() < MountPoint->GetMountOrder())
883     Вызывает ExistingContentPathRelative->SetMountOrder(NextMountOrder++)
886 Объявляет — FMountPoint*& ExistingContentPathAbsolute = ContentPathTree.FindOrAdd(MountPoint->GetContentPathAbsolute());
887 Если (!ExistingContentPathAbsolute)
889   Записывает в ExistingContentPathAbsolute значение MountPoint
891 Иначе
893   Если (ExistingContentPathAbsolute->GetMountOrder() < MountPoint->GetMountOrder())
895     Вызывает ExistingContentPathAbsolute->SetMountOrder(NextMountOrder++)
```

<a id="sym-1239305"></a>

## FLongPackagePathsSingleton::~FLongPackagePathsSingleton

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 926 · function

```
FLongPackagePathsSingleton::~FLongPackagePathsSingleton()
```

AST · строки 926–963

```
928 Объявляет — using namespace UE::PackageName;
934 Объявляет — TArray<TRefCountPtr<IMountPoint>> RemainingMountPoints;
936 Объявляет — UE::TWriteScopeLock ScopeLock(MountLock);
937 Вызывает RemainingMountPoints.Reserve(MountPoints.Num())
938 Перебор — for (FMountPointKeyByPtr& Key : MountPoints)
940   Объявляет — FMountPoint* MountPoint = Key.GetMountPoint();
941   Объявляет — TRefCountPtr<IMountPoint>& MountPointRefCount = RemainingMountPoints.Emplace_GetRef(MountPoint);
942   Объявляет — bool bRemoveFromContainer;
943   Вызывает MountPoint->SetMounted(false, ScopeLock, MountPointRefCount, bRemoveFromContainer)
944   Если (!bRemoveFromContainer)
947     Объявляет — constexpr bool bAllowedToCallLog = false;
948     Если (bAllowedToCallLog)
950       Вызывает UE_LOGF(LogPackageName, Error, "MountPoint is still referenced during FLongPackagePathsSingleton destruction; this will leak memory or will cause a crash if the MountPoint is released later. MountPoint: %ls, %ls", *MountPoint->GetRootPath(), *MountPoint->GetContentPathRelative())
956 Вызывает RootPathTree.Empty()
957 Вызывает ContentPathTree.Empty()
958 Вызывает MountPoints.Empty()
962 Вызывает RemainingMountPoints.Empty()
```

<a id="sym-1239306"></a>

## FLongPackagePathsSingleton::ExecDumpMountPoints

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 966 · function

```
void FLongPackagePathsSingleton::ExecDumpMountPoints(const TArray<FString> & Args)
```

AST · строки 966–1003

```
968 Объявляет — using namespace UE::PackageName;
970 Вызывает UE_LOGF(LogPackageName, Log, "Valid mount points:")
972 Объявляет — TArray<TRefCountPtr<FMountPoint>> ReportMountPoints;
974 Объявляет — UE::TReadScopeLock ScopeLock(MountLock);
975 Вызывает ReportMountPoints.Reserve(MountPoints.Num())
976 Перебор — for (const FMountPointKeyByPtr& MountPoint : MountPoints)
978   Если (MountPoint.GetMountPoint()->IsMounted())
980     Вызывает ReportMountPoints.Emplace(MountPoint.GetMountPoint())
986 Вызывает Algo::Sort(ReportMountPoints, [](const TRefCountPtr<FMountPoint>& A, const TRefCountPtr<FMountPoint>& B) { return A->GetMountOrder() > B->GetMountOrder(); })
990 Перебор — for (TRefCountPtr<FMountPoint>& MountPoint : ReportMountPoints)
992   Вызывает UE_LOGF(LogPackageName, Log, "	'%ls' -> '%ls'", *MountPoint->GetRootPath(), *MountPoint->GetContentPathRelative())
995 Вызывает UE_LOGF(LogPackageName, Log, "Removable mount points:")
996 Перебор — for (TRefCountPtr<FMountPoint>& MountPoint : ReportMountPoints)
998   Если (MountPoint->IsRemovable())
1000     Вызывает UE_LOGF(LogPackageName, Log, "	'%ls'", *MountPoint->GetRootPath())
```

<a id="sym-1239307"></a>

## FLongPackagePathsSingleton::ExecDumpMountPoints::__anonfcec017f0302

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 987 · function

```
FLongPackagePathsSingleton::ExecDumpMountPoints::__anonfcec017f0302(const TRefCountPtr<FMountPoint>& A, const TRefCountPtr<FMountPoint>& B)
```

Лямбда AST · строки 987–989

```
986 Захват лямбды — []
988 Возвращает A->GetMountOrder() > B->GetMountOrder()
```

<a id="sym-1239308"></a>

## FLongPackagePathsSingleton::ExecInsertMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1005 · function

```
void FLongPackagePathsSingleton::ExecInsertMountPoint(const TArray<FString> & Args)
```

AST · строки 1005–1037

```
1007 Если ( Args.Num() < 2 )
1009   Вызывает UE_LOGF(LogPackageName, Log, "Usage: PackageName.RegisterMountPoint <RootPath> <ContentPath>")
1010   Вызывает UE_LOGF(LogPackageName, Log, "Example ContentPath: '../../../ProjectName/Content/'")
1011   Вызывает UE_LOGF(LogPackageName, Log, "Example RootPath: '/Game/'")
1012   Завершает вызов без значения
1015 Объявляет — const FString& RootPath = Args[0];
1016 Объявляет — const FString& ContentPath = Args[1];
1018 Если (RootPath.IsEmpty() || ContentPath.IsEmpty())
1020   Вызывает UE_LOGF(LogPackageName, Error, "PackageName.RegisterMountPoint: Invalid empty path, expected non-empty RootPath and ContentPath.")
1021   Завершает вызов без значения
1024 Если (ContentPath[0] == TEXT('/'))
1026   Вызывает UE_LOGF(LogPackageName, Error, "PackageName.RegisterMountPoint: Invalid ContentPath, should not start with '/'! Example: '../../../ProjectName/Content/'")
1027   Завершает вызов без значения
1030 Если (RootPath[0] != TEXT('/'))
1032   Вызывает UE_LOGF(LogPackageName, Error, "PackageName.RegisterMountPoint: Invalid RootPath, should start with a '/'! Example: '/Game/'")
1033   Завершает вызов без значения
1036 Вызывает Get().InsertMountPoint(RootPath, ContentPath)
```

<a id="sym-1239309"></a>

## FLongPackagePathsSingleton::ExecRemoveMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1039 · function

```
void FLongPackagePathsSingleton::ExecRemoveMountPoint(const TArray<FString> & Args)
```

AST · строки 1039–1154

```
1041 Объявляет — using namespace UE::PackageName;
1043 Если ( Args.Num() < 1 || Args.Num() > 2 )
1045   Вызывает UE_LOGF(LogPackageName, Log, "Usage: PackageName.UnregisterMountPoint <Path>")
1046   Вызывает UE_LOGF(LogPackageName, Log, "Removes either a Root or Content path if the path is unambiguous")
1047   Вызывает UE_LOGF(LogPackageName, Log, "Usage: PackageName.UnregisterMountPoint <RootPath> <ContentPath>")
1048   Вызывает UE_LOGF(LogPackageName, Log, "Removes a specific Root path to Content path mapping")
1049   Вызывает UE_LOGF(LogPackageName, Log, "Example ContentPath: '../../../ProjectName/Content/'")
1050   Вызывает UE_LOGF(LogPackageName, Log, "Example RootPath: '/Game/'")
1051   Завершает вызов без значения
1054 Перебор — for (const FString& Arg : Args)
1056   Если (Arg.IsEmpty())
1058     Вызывает UE_LOGF(LogPackageName, Error, "PackageName.UnregisterMountPoint: Invalid empty path, expected non-empty root or content paths.")
1059     Завершает вызов без значения
1063 Если (Args.Num() == 1)
1065   Объявляет — const FString& Path = Args[0];
1066   Объявляет — const bool IsRootPath = Path[0] == TEXT('/');
1068   Объявляет — FString LongPackageName;
1069   Объявляет — FString LocalPathStandard;
1071   Если (IsRootPath)
1073     Если (!TryNormalizeLongPackageNamePath(Path, LongPackageName, false /* bSilenceLogs */))
1075       Завершает вызов без значения
1077     Объявляет — UE::TReadScopeLock ScopeLock(MountLock);
1079     Объявляет — TArray<FString> ContentPathRelatives;
1080     Перебор — for (const FMountPointKeyByPtr& ExistingKey : MountPoints)
1082       Объявляет — FMountPoint* ExistingMount = ExistingKey.GetMountPoint();
1083       Если (ExistingMount->IsMounted() && ExistingMount->GetRootPath() == LongPackageName)
1085         Вызывает ContentPathRelatives.Add(ExistingMount->GetContentPathRelative())
1088     Если (ContentPathRelatives.Num() == 0)
1090       Вызывает UE_LOGF(LogPackageName, Error, "PackageName.UnregisterMountPoint: Root path '%ls' is not mounted!", *LongPackageName)
1092       Завершает вызов без значения
1095     Если (ContentPathRelatives.Num() > 1)
1097       Вызывает UE_LOGF(LogPackageName, Error, "PackageName.UnregisterMountPoint: Root path '%ls' is mounted to multiple content paths, specify content path to unmount explicitly!", *LongPackageName)
1100       Перебор — for (const FString& ContentPathRelative : ContentPathRelatives)
1102         Вызывает UE_LOGF(LogPackageName, Error, "- %ls", *ContentPathRelative)
1104       Завершает вызов без значения
1107     Записывает в LocalPathStandard значение ContentPathRelatives[0]
1109   Иначе
1111     Объявляет — FString LocalPathAbsolute;
1112     Если (!TryNormalizeLocalPath(Path, LocalPathStandard, LocalPathAbsolute, false /* bSilenceLogs */))
1114       Завершает вызов без значения
1117     Объявляет — UE::TReadScopeLock ScopeLock(MountLock);
1119     Объявляет — TArray<FString> RootPaths;
1120     Перебор — for (const FMountPointKeyByPtr& ExistingKey : MountPoints)
1122       Объявляет — FMountPoint* ExistingMount = ExistingKey.GetMountPoint();
1123       Если (ExistingMount->IsMounted() && ExistingMount->GetContentPathRelative() == LocalPathStandard)
1125         Вызывает RootPaths.Add(ExistingMount->GetRootPath())
1129     Если (RootPaths.Num() == 0)
1131       Вызывает UE_LOGF(LogPackageName, Error, "PackageName.UnregisterMountPoint: Content path '%ls' is not mounted!", *LocalPathStandard)
1132       Завершает вызов без значения
1135     Если (RootPaths.Num() > 1)
1137       Вызывает UE_LOGF(LogPackageName, Error, "PackageName.UnregisterMountPoint: Content path '%ls' is mounted to multiple root paths, specify root path to unmount explicitly!", *LocalPathStandard)
1138       Перебор — for (const FString& MountRootPath: RootPaths)
1140         Вызывает UE_LOGF(LogPackageName, Error, "- %ls", *MountRootPath)
1142       Завершает вызов без значения
1145     Записывает в LongPackageName значение RootPaths[0]
1148   Вызывает Get().RemoveMountPoint(LongPackageName, LocalPathStandard)
1150 Иначе
1152   Вызывает Get().RemoveMountPoint(Args[0], Args[1])
```

<a id="sym-1239310"></a>

## FPackageName::InternalFilenameToLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1157 · function

```
void FPackageName::InternalFilenameToLongPackageName(FStringView InFilename,FStringBuilderBase & OutPackageName)
```

AST · строки 1157–1259

```
1159 Объявляет — using namespace UE::PackageName;
1161 Объявляет — const FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
1162 Объявляет — FString Filename(InFilename);
1163 Вызывает FPaths::NormalizeFilename(Filename)
1166 Объявляет — bool bIsValidLongPackageName = false;
1168 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
1169 Объявляет — const FMountPoint* const* MountPointPtr = Paths.RootPathTree.FindClosestValue(Filename);
1170 Если (MountPointPtr)
1172   Записывает в bIsValidLongPackageName значение true
1176 Если (!bIsValidLongPackageName)
1178   Записывает в Filename значение IFileManager::Get().ConvertToRelativePath(*Filename)
1179   Если (InFilename.Len() > 0 && InFilename[InFilename.Len() - 1] == '/')
1182     Объявляет — bool bEndsInSlash = Filename.Len() > 0 && Filename[Filename.Len() - 1] == '/';
1184     Если (!bEndsInSlash)
1186       Обновляет Filename операцией += с TEXT("/")
1191 Объявляет — FStringView SplitOutPath;
1192 Объявляет — FStringView SplitOutName;
1193 Объявляет — FStringView SplitOutExtension;
1194 Вызывает FPathViews::Split(Filename, SplitOutPath, SplitOutName, SplitOutExtension)
1198 Объявляет — FStringView Result;
1199 Если (!SplitOutName.IsEmpty() || SplitOutExtension.IsEmpty())
1201   Записывает в Result значение FStringView(SplitOutPath.GetData(), UE_PTRDIFF_TO_INT32(SplitOutName.GetData() + SplitOutName.Len() - SplitOutPath.GetData()))
1204 Если (bIsValidLongPackageName && Result.Len() != Filename.Len())
1206   Вызывает UE_LOGF(LogPackageName, Warning, "TryConvertFilenameToLongPackageName was passed an ObjectPath (%.*ls) rather than a PackageName or FilePath; it will be converted to the PackageName. " "Accepting ObjectPaths is deprecated behavior and will be removed in a future release; TryConvertFilenameToLongPackageName will fail on ObjectPaths.", InFilename.Len(), InFilename.GetData())
1210 Объявляет — auto TryGetLocalPathResult = [&Paths, &OutPackageName](FStringView SearchName) { UE::TReadScopeLock ScopeLock(Paths.MountLock); const FMountPoint* const* MountPointPtr = Paths.ContentPathTree.FindClosestValue(SearchName); if (!MountPointPtr) { return false; } const FMountPoint* MountPoint = *MountPointPtr; FStringView RelPath; if (!FPathViews::TryMakeChildPathRelativeTo(SearchName, MountPoint->GetContentPathRelative(), RelPath)) { if (!FPathViews::TryMakeChildPathRelativeTo(SearchName, MountPoint->GetContentPathAbsolute(), RelPath)) { // DirectoryTree is less conservative than TryMakeChildPathRelativeTo; e.g. d:/Dir//Root will match // d:/Dir/Root/Child in DirectoryTree but not in TryMakeChildPathRelativeTo. Treat this as PathNotMounted, // since no mountdir will match it according to TryMakeChildPathRelativeTo. return false; } } OutPackageName << MountPoint->GetRootPath(); FPathViews::AppendPath(OutPackageName, RelPath); return true; };
1235 Если (TryGetLocalPathResult(Result))
1237   Завершает вызов без значения
1242 Если (!bIsValidLongPackageName)
1245   Записывает в Filename значение InFilename
1246   Если (!FPaths::IsRelative(Filename))
1248     Вызывает FPaths::NormalizeFilename(Filename)
1249     Записывает в Result значение FPathViews::GetBaseFilenameWithPath(Filename)
1250     Если (TryGetLocalPathResult(Result))
1252       Завершает вызов без значения
1258 Операция — OutPackageName << Result
```

<a id="sym-1239311"></a>

## FPackageName::InternalFilenameToLongPackageName::__anonfcec017f0402

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1211 · function

```
FPackageName::InternalFilenameToLongPackageName::__anonfcec017f0402(FStringView SearchName)
```

Лямбда AST · строки 1211–1233

```
1210 Захват лямбды — [&Paths, &OutPackageName]
1212 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
1213 Объявляет — const FMountPoint* const* MountPointPtr = Paths.ContentPathTree.FindClosestValue(SearchName);
1214 Если (!MountPointPtr)
1216   Возвращает false
1218 Объявляет — const FMountPoint* MountPoint = *MountPointPtr;
1219 Объявляет — FStringView RelPath;
1220 Если (!FPathViews::TryMakeChildPathRelativeTo(SearchName, MountPoint->GetContentPathRelative(), RelPath))
1222   Если (!FPathViews::TryMakeChildPathRelativeTo(SearchName, MountPoint->GetContentPathAbsolute(), RelPath))
1227     Возвращает false
1230 Операция — OutPackageName << MountPoint->GetRootPath()
1231 Вызывает FPathViews::AppendPath(OutPackageName, RelPath)
1232 Возвращает true
```

<a id="sym-1239312"></a>

## FPackageName::TryConvertFilenameToLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1261 · function

```
bool FPackageName::TryConvertFilenameToLongPackageName(const FString & InFilename,FString & OutPackageName,FString * OutFailureReason,const EConvertFlags Flags)
```

AST · строки 1261–1281

```
1263 Объявляет — TStringBuilder<256> FailureReasonBuilder;
1264 Объявляет — FStringBuilderBase* FailureReasonBuilderPtr = nullptr;
1265 Если (OutFailureReason != nullptr)
1267   Записывает в FailureReasonBuilderPtr значение &FailureReasonBuilder
1270 Объявляет — TStringBuilder<256> PackageNameBuilder;
1271 Объявляет — const bool bResult = TryConvertFilenameToLongPackageName(MakeStringView(InFilename), PackageNameBuilder, FailureReasonBuilderPtr, Flags);
1272 Если (bResult)
1274   Записывает в OutPackageName значение PackageNameBuilder.ToView()
1276 Иначе
1276   Если (OutFailureReason != nullptr)
1278     Записывает в *OutFailureReason значение FailureReasonBuilder.ToView()
1280 Возвращает bResult
```

<a id="sym-1239313"></a>

## FPackageName::TryConvertFilenameToLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1283 · function

```
bool FPackageName::TryConvertFilenameToLongPackageName(FStringView InFilename,FStringBuilderBase & OutPackageName,FStringBuilderBase * OutFailureReason,const EConvertFlags Flags)
```

AST · строки 1283–1350

```
1285 Объявляет — TStringBuilder<256> LongPackageNameBuilder;
1286 Вызывает InternalFilenameToLongPackageName(InFilename, LongPackageNameBuilder)
1287 Объявляет — const FStringView LongPackageName = LongPackageNameBuilder.ToView();
1289 Если (LongPackageName.IsEmpty())
1291   Если (OutFailureReason != nullptr)
1293     Объявляет — FStringView FilenameWithoutExtension = FPathViews::GetBaseFilenameWithPath(InFilename);
1294     Вызывает OutFailureReason->Reset()
1295     Операция — *OutFailureReason << TEXTVIEW("FilenameToLongPackageName failed to convert '") << InFilename << TEXTVIEW("'. ")
1296     Операция — *OutFailureReason << TEXTVIEW("The Result would be indistinguishable from using '") << FilenameWithoutExtension << TEXTVIEW("' as the InFilename.")
1298   Возвращает false
1302 Объявляет — int32 CharacterIndex;
1303 Объявляет — const bool bContainsDot = LongPackageName.FindChar(TEXT('.'), CharacterIndex);
1304 Объявляет — const bool bContainsBackslash = LongPackageName.FindChar(TEXT('\\'), CharacterIndex);
1305 Объявляет — const bool bContainsColon = LongPackageName.FindChar(TEXT(':'), CharacterIndex);
1308 Если (!((!EnumHasAnyFlags(Flags, EConvertFlags::AllowDots) && bContainsDot) || bContainsBackslash || bContainsColon))
1310   Записывает в OutPackageName значение LongPackageName
1311   Возвращает true
1316 Если (FPathViews::IsRelativePath(InFilename))
1318   Объявляет — TStringBuilder<256> AbsPath;
1319   Вызывает FPathViews::ToAbsolutePath(InFilename, AbsPath)
1320   Если (!FPathViews::IsRelativePath(AbsPath) && AbsPath.Len() > 1)
1322     Если (TryConvertFilenameToLongPackageName(AbsPath, OutPackageName, nullptr, Flags))
1324       Возвращает true
1329 Если (OutFailureReason != nullptr)
1331   Объявляет — TStringBuilder<16> InvalidChars;
1332   Если (bContainsDot)
1334     Операция — InvalidChars << TEXT('.')
1336   Если (bContainsBackslash)
1338     Операция — InvalidChars << TEXT('\\')
1340   Если (bContainsColon)
1342     Операция — InvalidChars << TEXT(':')
1344   Вызывает OutFailureReason->Reset()
1345   Операция — *OutFailureReason << TEXTVIEW("FilenameToLongPackageName failed to convert '") << InFilename << TEXTVIEW("'. ")
1346   Операция — *OutFailureReason << TEXTVIEW("Attempt result was '") << LongPackageName << TEXTVIEW("', but the path contains illegal characters '") << InvalidChars << TEXTVIEW("'.")
1349 Возвращает false
```

<a id="sym-1239314"></a>

## FPackageName::FilenameToLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1352 · function

```
FString FPackageName::FilenameToLongPackageName(const FString & InFilename)
```

AST с фрагментами · строки 1352–1400

```
1354 Объявляет — using namespace UE::PackageName;
1356 Объявляет — FString FailureReason;
1357 Объявляет — FString Result;
1358 Если (!TryConvertFilenameToLongPackageName(InFilename, Result, &FailureReason))
1360   Объявляет — TArray<FString> ContentRootsArrayRelative;
1361   Объявляет — TArray<FString> ContentRootsArrayAbsolute;
1363   Объявляет — const auto& Paths = FLongPackagePathsSingleton::Get();
1364   Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
1365   Перебор — for (const FMountPointKeyByPtr& MountPointKey : Paths.MountPoints)
1367     Объявляет — FMountPoint* MountPoint = MountPointKey.GetMountPoint();
1368     Если (MountPoint->IsMounted())
1370       Вызывает ContentRootsArrayRelative.Add(MountPoint->GetContentPathRelative())
1371       Вызывает ContentRootsArrayAbsolute.Add(MountPoint->GetContentPathAbsolute())
1376   Вызывает UE_LOGF(LogPackageName, Display, "FilenameToLongPackageName failed, we will issue a fatal log. Diagnostics:" "\n\tInFilename=%ls" "\n\tConvertToRelativePath=%ls" "\n\tConvertRelativePathToFull=%ls" "\n\tRootDir=%ls" "\n\tBaseDir=%ls" "\n\tContentRoots listed below...", *InFilename, *IFileManager::Get().ConvertToRelativePath(*InFilename), *FPaths::ConvertRelativePathToFull(InFilename), FPlatformMisc::RootDir(), FPlatformProcess::BaseDir() )
1386   Если (ensure(ContentRootsArrayRelative.Num() == ContentRootsArrayAbsolute.Num()))
1388     Цикл — for (int32 RootIdx = 0; RootIdx < ContentRootsArrayRelative.Num(); ++RootIdx)
1390       Объявляет — const FString& RelativeRoot = ContentRootsArrayRelative[RootIdx];
1391       Объявляет — const FString& AbsoluteRoot = ContentRootsArrayAbsolute[RootIdx];
1392       Вызывает UE_LOGF(LogPackageName, Display, "\t\t%ls", *RelativeRoot)
1393       Вызывает UE_LOGF(LogPackageName, Display, "\t\t\t%ls", *AbsoluteRoot)
1397   Вызывает UE_LOGF(LogPackageName, Fatal, "%ls", *FailureReason)
1399 Возвращает Result
```

<a id="sym-1239315"></a>

## FPackageName::TryConvertLongPackageNameToFilename

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1402 · function

```
bool FPackageName::TryConvertLongPackageNameToFilename(const FString & InLongPackageName,FString & OutFilename,const FString & InExtension)
```

AST · строки 1402–1405

```
1404 Возвращает TryConvertLongPackageNameToFilename(FStringView(InLongPackageName), OutFilename, InExtension)
```

<a id="sym-1239316"></a>

## FPackageName::TryConvertLongPackageNameToFilename

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1407 · function

```
bool FPackageName::TryConvertLongPackageNameToFilename(FStringView InLongPackageName,FString & OutFilename,FStringView InExtension)
```

AST · строки 1407–1435

```
1409 Объявляет — using namespace UE::PackageName;
1411 Объявляет — const auto& Paths = FLongPackagePathsSingleton::Get();
1412 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
1413 Объявляет — const FMountPoint* const* MountPointPtr = Paths.RootPathTree.FindClosestValue(InLongPackageName);
1414 Если (!MountPointPtr)
1417   Возвращает false
1420 Объявляет — const FMountPoint* MountPoint = *MountPointPtr;
1421 Объявляет — FStringView RelPath;
1422 Если (!FPathViews::TryMakeChildPathRelativeTo(InLongPackageName, MountPoint->GetRootPath(), RelPath))
1427   Возвращает false
1429 Объявляет — TStringBuilder<256> Builder;
1430 Операция — Builder << MountPoint->GetContentPathRelative()
1431 Вызывает FPathViews::AppendPath(Builder, RelPath)
1432 Операция — Builder << InExtension
1433 Записывает в OutFilename значение Builder.ToView()
1434 Возвращает true
```

<a id="sym-1239317"></a>

## FPackageName::LongPackageNameToFilename

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1437 · function

```
FString FPackageName::LongPackageNameToFilename(const FString & InLongPackageName,const FString & InExtension)
```

AST · строки 1437–1445

```
1439 Объявляет — FString Result;
1440 Если (!TryConvertLongPackageNameToFilename(InLongPackageName, Result, InExtension))
1442   Вызывает UE_LOGF(LogPackageName, Fatal,"LongPackageNameToFilename failed to convert '%ls'. Path does not map to any roots.", *InLongPackageName)
1444 Возвращает Result
```

<a id="sym-1239318"></a>

## FPackageName::TryConvertToMountedPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1447 · function

```
bool FPackageName::TryConvertToMountedPath(FStringView InFilePathOrPackageName,FString * OutLocalPathNoExtension,FString * OutPackageName,FString * OutObjectName,FString * OutSubObjectName,FString * OutExtension,EFlexNameType * OutFlexNameType,EErrorCode * OutFailureReason)
```

AST · строки 1447–1494

```
1451 Объявляет — TStringBuilder<256> MountPointPackageName;
1452 Объявляет — TStringBuilder<256> MountPointFilePath;
1453 Объявляет — TStringBuilder<256> PackageNameRelPath;
1454 Объявляет — TStringBuilder<128> ObjectPath;
1455 Объявляет — TStringBuilder<16> CustomExtension;
1456 Объявляет — EPackageExtension ExtensionType;
1458 Объявляет — bool bResult = TryConvertToMountedPathComponents(InFilePathOrPackageName, MountPointPackageName, MountPointFilePath, PackageNameRelPath, ObjectPath, ExtensionType, CustomExtension, OutFlexNameType, OutFailureReason);
1461 Если (!bResult)
1463   Если (OutLocalPathNoExtension)
1463     Вызывает OutLocalPathNoExtension->Reset()
1464   Если (OutPackageName)
1464     Вызывает OutPackageName->Reset()
1465   Если (OutObjectName)
1465     Вызывает OutObjectName->Reset()
1466   Если (OutSubObjectName)
1466     Вызывает OutSubObjectName->Reset()
1467   Если (OutExtension)
1467     Вызывает OutExtension->Reset()
1468   Если (OutFlexNameType)
1468     Записывает в *OutFlexNameType значение EFlexNameType::Invalid
1469   Возвращает false
1472 Если (OutLocalPathNoExtension)
1472   Записывает в *OutLocalPathNoExtension значение FString(MountPointFilePath) + PackageNameRelPath
1473 Если (OutPackageName)
1473   Записывает в *OutPackageName значение FString(MountPointPackageName) + PackageNameRelPath
1474 Если (OutObjectName || OutSubObjectName)
1476   Объявляет — FStringView ObjectPathView(ObjectPath);
1477   Объявляет — int32 SubObjectStart;
1478   Если (ObjectPathView.FindChar(SUBOBJECT_DELIMITER_CHAR, SubObjectStart))
1480     Если (OutObjectName)
1480       Записывает в *OutObjectName значение ObjectPathView.Left(SubObjectStart)
1481     Если (OutSubObjectName)
1481       Записывает в *OutSubObjectName значение ObjectPathView.RightChop(SubObjectStart + 1)
1483   Иначе
1485     Если (OutObjectName)
1485       Записывает в *OutObjectName значение ObjectPathView
1486     Если (OutSubObjectName)
1486       Вызывает OutSubObjectName->Reset()
1489 Если (OutExtension)
1491   Записывает в *OutExtension значение ExtensionType == EPackageExtension::Custom ? *CustomExtension : LexToString(ExtensionType)
1493 Возвращает true
```

<a id="sym-1239319"></a>

## FPackageName::GetLongPackagePath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1495 · function

```
FString FPackageName::GetLongPackagePath(const FString & InLongPackageName)
```

AST · строки 1495–1506

```
1497 Объявляет — int32 IndexOfLastSlash = INDEX_NONE;
1498 Если (InLongPackageName.FindLastChar(TEXT('/'), IndexOfLastSlash))
1500   Возвращает InLongPackageName.Left(IndexOfLastSlash)
1502 Иначе
1504   Возвращает InLongPackageName
```

<a id="sym-1239320"></a>

## FPackageName::SplitFullObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1508 · function

```
void FPackageName::SplitFullObjectPath(const FString & InFullObjectPath,FString & OutClassName,FString & OutPackageName,FString & OutObjectName,FString & OutSubObjectName,bool bDetectClassName)
```

AST · строки 1508–1520

```
1511 Объявляет — FStringView ClassName;
1512 Объявляет — FStringView PackageName;
1513 Объявляет — FStringView ObjectName;
1514 Объявляет — FStringView SubObjectName;
1515 Вызывает SplitFullObjectPath(InFullObjectPath, ClassName, PackageName, ObjectName, SubObjectName, bDetectClassName)
1516 Записывает в OutClassName значение ClassName
1517 Записывает в OutPackageName значение PackageName
1518 Записывает в OutObjectName значение ObjectName
1519 Записывает в OutSubObjectName значение SubObjectName
```

<a id="sym-1239321"></a>

## FPackageName::SplitFullObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1522 · function

```
void FPackageName::SplitFullObjectPath(FStringView InFullObjectPath,FStringView & OutClassName,FStringView & OutPackageName,FStringView & OutObjectName,FStringView & OutSubObjectName,bool bDetectClassName)
```

AST · строки 1522–1573

```
1525 Объявляет — FStringView Remaining = InFullObjectPath.TrimStartAndEnd();
1527 Объявляет — auto ExtractBeforeDelim = [&Remaining](TCHAR Delim, FStringView& OutStringView) { int32 DelimIndex; if (Remaining.FindChar(Delim, DelimIndex)) { OutStringView = Remaining.Left(DelimIndex); Remaining.RightChopInline(DelimIndex + 1); return true; } else { OutStringView.Reset(); return false; } };
1545 Если (bDetectClassName)
1547   Вызывает ExtractBeforeDelim(TEXT(' '), OutClassName)
1549 Иначе
1551   Вызывает OutClassName.Reset()
1553 Если (ExtractBeforeDelim(TEXT('.'), OutPackageName))
1555   Если (ExtractBeforeDelim(TEXT(':'), OutObjectName))
1557     Записывает в OutSubObjectName значение Remaining
1559   Иначе
1562     Записывает в OutObjectName значение Remaining
1563     Записывает в OutSubObjectName значение FStringView()
1566 Иначе
1569   Записывает в OutPackageName значение Remaining
1570   Записывает в OutObjectName значение FStringView()
1571   Записывает в OutSubObjectName значение FStringView()
```

<a id="sym-1239322"></a>

## FPackageName::SplitFullObjectPath::__anonfcec017f0502

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1528 · function

```
FPackageName::SplitFullObjectPath::__anonfcec017f0502(TCHAR Delim, FStringView& OutStringView)
```

Лямбда AST · строки 1528–1541

```
1527 Захват лямбды — [&Remaining]
1529 Объявляет — int32 DelimIndex;
1530 Если (Remaining.FindChar(Delim, DelimIndex))
1532   Записывает в OutStringView значение Remaining.Left(DelimIndex)
1533   Вызывает Remaining.RightChopInline(DelimIndex + 1)
1534   Возвращает true
1536 Иначе
1538   Вызывает OutStringView.Reset()
1539   Возвращает false
```

<a id="sym-1239323"></a>

## FPackageName::SplitFullObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1575 · function

```
void FPackageName::SplitFullObjectPath(const FString & InFullObjectPath,FString & OutClassName,FString & OutPackageName,FString & OutObjectName,TArray<FString> & OutSubobjectNames,bool bDetectClassName)
```

AST · строки 1575–1588

```
1578 Объявляет — FStringView ClassName;
1579 Объявляет — FStringView PackageName;
1580 Объявляет — FStringView ObjectName;
1581 Объявляет — TArray<FStringView> SubObjectNames;
1582 Вызывает SplitFullObjectPath(InFullObjectPath, ClassName, PackageName, ObjectName, SubObjectNames, bDetectClassName)
1583 Записывает в OutClassName значение ClassName
1584 Записывает в OutPackageName значение PackageName
1585 Записывает в OutObjectName значение ObjectName
1586 Вызывает OutSubobjectNames.Empty()
1587 Вызывает OutSubobjectNames.Append(SubObjectNames)
```

<a id="sym-1239324"></a>

## FPackageName::SplitFullObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1590 · function

```
void FPackageName::SplitFullObjectPath(FStringView InFullObjectPath,FStringView & OutClassName,FStringView & OutPackageName,FStringView & OutObjectName,TArray<FStringView> & OutSubobjectNames,bool bDetectClassName)
```

AST · строки 1590–1632

```
1593 Объявляет — FStringView FullSubobjectString;
1594 Вызывает SplitFullObjectPath(InFullObjectPath, OutClassName, OutPackageName, OutObjectName, FullSubobjectString, bDetectClassName)
1596 Если (FullSubobjectString.Len() > 0)
1598   Вызывает OutSubobjectNames.Empty()
1600   Объявляет — auto ExtractBeforeDotDelim = [&FullSubobjectString](FStringView& OutStringView) { int32 DelimIndex; if (FullSubobjectString.FindChar(TCHAR('.'), DelimIndex)) { OutStringView = FullSubobjectString.Left(DelimIndex); FullSubobjectString.RightChopInline(DelimIndex + 1); return true; } else { OutStringView.Reset(); return false; } };
1616   Объявляет — bool bFoundDelim = false;
1617   Тело цикла — do
1619     Объявляет — FStringView SubobjectName;
1620     Записывает в bFoundDelim значение ExtractBeforeDotDelim(SubobjectName)
1621     Объявляет — const bool bSubobjectNameIsNotEmpty = (SubobjectName.Len() > 0);
1622     Если (bFoundDelim && bSubobjectNameIsNotEmpty)
1624       Вызывает OutSubobjectNames.Add(SubobjectName)
1626     Иначе
1626       Если (FullSubobjectString.Len() > 0)
1628         Вызывает OutSubobjectNames.Add(FullSubobjectString)
1617   Условие продолжения — (bFoundDelim)
```

<a id="sym-1239325"></a>

## FPackageName::SplitFullObjectPath::__anonfcec017f0602

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1601 · function

```
FPackageName::SplitFullObjectPath::__anonfcec017f0602(FStringView& OutStringView)
```

Лямбда AST · строки 1601–1614

```
1600 Захват лямбды — [&FullSubobjectString]
1602 Объявляет — int32 DelimIndex;
1603 Если (FullSubobjectString.FindChar(TCHAR('.'), DelimIndex))
1605   Записывает в OutStringView значение FullSubobjectString.Left(DelimIndex)
1606   Вызывает FullSubobjectString.RightChopInline(DelimIndex + 1)
1607   Возвращает true
1609 Иначе
1611   Вызывает OutStringView.Reset()
1612   Возвращает false
```

<a id="sym-1239326"></a>

## FPackageName::GetLongPackageAssetName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1634 · function

```
FString FPackageName::GetLongPackageAssetName(const FString & InLongPackageName)
```

Возвращает результат GetShortName с аргументами InLongPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1634–1637

```
1636 Возвращает GetShortName(InLongPackageName)
```

<a id="sym-1239327"></a>

## FPackageName::DoesPackageNameContainInvalidCharacters

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1639 · function

```
bool FPackageName::DoesPackageNameContainInvalidCharacters(FStringView InLongPackageName,FText * OutReason)
```

AST · строки 1639–1648

```
1641 Объявляет — EErrorCode Reason;
1642 Если (DoesPackageNameContainInvalidCharacters(InLongPackageName, &Reason))
1644   Если (OutReason)
1644     Записывает в *OutReason значение FormatErrorAsText(InLongPackageName, Reason)
1645   Возвращает true
1647 Возвращает false
```

<a id="sym-1239328"></a>

## FPackageName::DoesPackageNameContainInvalidCharacters

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1650 · function

```
bool FPackageName::DoesPackageNameContainInvalidCharacters(FStringView InLongPackageName,EErrorCode * OutReason)
```

AST · строки 1650–1669

```
1653 Объявляет — TStringBuilder<32> MatchedInvalidChars;
1654 Цикл — for (const TCHAR* InvalidCharacters = INVALID_LONGPACKAGE_CHARACTERS; *InvalidCharacters; ++InvalidCharacters)
1656   Объявляет — int32 OutIndex;
1657   Если (InLongPackageName.FindChar(*InvalidCharacters, OutIndex))
1659     Обновляет MatchedInvalidChars операцией += с *InvalidCharacters
1662 Если (MatchedInvalidChars.Len())
1664   Если (OutReason)
1664     Записывает в *OutReason значение EErrorCode::PackageNameContainsInvalidCharacters
1665   Возвращает true
1667 Если (OutReason)
1667   Записывает в *OutReason значение EErrorCode::PackageNameUnknown
1668 Возвращает false
```

<a id="sym-1239329"></a>

## FPackageName::IsValidTextForLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1671 · function

```
bool FPackageName::IsValidTextForLongPackageName(FStringView InLongPackageName,FText * OutReason)
```

AST · строки 1671–1680

```
1673 Объявляет — EErrorCode Reason;
1674 Если (!IsValidTextForLongPackageName(InLongPackageName, &Reason))
1676   Если (OutReason)
1676     Записывает в *OutReason значение FormatErrorAsText(InLongPackageName, Reason)
1677   Возвращает false
1679 Возвращает true
```

<a id="sym-1239330"></a>

## FPackageName::IsValidTextForLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1682 · function

```
bool FPackageName::IsValidTextForLongPackageName(FStringView InLongPackageName,EErrorCode * OutReason)
```

AST · строки 1682–1714

```
1685 Если (InLongPackageName.Len() < PackageNameConstants::MinPackageNameLength)
1687   Если (OutReason)
1687     Записывает в *OutReason значение EErrorCode::LongPackageNames_PathTooShort
1688   Возвращает false
1691 Если (InLongPackageName[0] != '/')
1693   Если (OutReason)
1693     Записывает в *OutReason значение EErrorCode::LongPackageNames_PathWithNoStartingSlash
1694   Возвращает false
1697 Если (InLongPackageName[InLongPackageName.Len() - 1] == '/')
1699   Если (OutReason)
1699     Записывает в *OutReason значение EErrorCode::LongPackageNames_PathWithTrailingSlash
1700   Возвращает false
1702 Если (InLongPackageName.Contains(TEXT("//")))
1704   Если (OutReason)
1704     Записывает в *OutReason значение EErrorCode::LongPackageNames_PathWithDoubleSlash
1705   Возвращает false
1708 Если (DoesPackageNameContainInvalidCharacters(InLongPackageName, OutReason))
1710   Возвращает false
1712 Если (OutReason)
1712   Записывает в *OutReason значение EErrorCode::PackageNameUnknown
1713 Возвращает true
```

<a id="sym-1239331"></a>

## FPackageName::IsValidLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1716 · function

```
bool FPackageName::IsValidLongPackageName(FStringView InLongPackageName,bool bIncludeReadOnlyRoots,FText * OutReason)
```

AST · строки 1716–1756

```
1718 Объявляет — using namespace UE::PackageName;
1720 Объявляет — EErrorCode Reason;
1721 Если (!IsValidLongPackageName(InLongPackageName, bIncludeReadOnlyRoots, &Reason))
1723   Если (OutReason)
1725     Если (Reason == EErrorCode::PackageNamePathNotMounted)
1727       Объявляет — const FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
1729       Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
1730       Объявляет — TStringBuilder<2048> ValidRootsString;
1731       Перебор — for (const FMountPointKeyByPtr& MountPointKey : Paths.MountPoints)
1733         Объявляет — FMountPoint* MountPoint = MountPointKey.GetMountPoint();
1734         Если (MountPoint->IsMounted() && (bIncludeReadOnlyRoots || !MountPoint->IsReadOnly()))
1736           Операция — ValidRootsString << MountPoint->GetRootPath() << TEXT(", ")
1739       Если (bIncludeReadOnlyRoots)
1741         Объявляет — const FString& ExtraMountRootPath = Paths.MemoryRootPath;
1742         Операция — ValidRootsString << ExtraMountRootPath << TEXT(", ")
1744       Вызывает ValidRootsString.RemoveSuffix(2)
1745       Записывает в *OutReason значение FText::Format( NSLOCTEXT("Core", "LongPackageNames_InvalidRoot", "Path does not start with a valid root. Path must begin with one of: {0}"), FText::FromString( FString(ValidRootsString) ) )
1748     Иначе
1750       Записывает в *OutReason значение FormatErrorAsText(InLongPackageName, Reason)
1753   Возвращает false
1755 Возвращает true
```

<a id="sym-1239332"></a>

## FPackageName::IsValidLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1758 · function

```
bool FPackageName::IsValidLongPackageName(FStringView InLongPackageName,bool bIncludeReadOnlyRoots,EErrorCode * OutReason)
```

AST · строки 1758–1801

```
1760 Объявляет — using namespace UE::PackageName;
1762 Если (!IsValidTextForLongPackageName(InLongPackageName, OutReason))
1764   Возвращает false
1768 Объявляет — const FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
1769 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
1771 Объявляет — const FMountPoint* const* MountPointPtr = Paths.RootPathTree.FindClosestValue(InLongPackageName);
1772 Если (MountPointPtr)
1774   Если (bIncludeReadOnlyRoots || !(*MountPointPtr)->IsReadOnly())
1779     Если (FPathViews::IsParentPathOf((*MountPointPtr)->GetRootPath(), InLongPackageName))
1781       Если (OutReason)
1781         Записывает в *OutReason значение EErrorCode::PackageNameUnknown
1782       Возвращает true
1786 Иначе
1788   Если (bIncludeReadOnlyRoots)
1790     Объявляет — const FString& ExtraPackageRoot = Paths.MemoryRootPath;
1791     Если (FPathViews::IsParentPathOf(ExtraPackageRoot, InLongPackageName))
1793       Если (OutReason)
1793         Записывает в *OutReason значение EErrorCode::PackageNameUnknown
1794       Возвращает true
1799 Если (OutReason)
1799   Записывает в *OutReason значение EErrorCode::PackageNamePathNotMounted
1800 Возвращает false
```

<a id="sym-1239333"></a>

## FPackageName::IsValidObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1803 · function

```
bool FPackageName::IsValidObjectPath(FStringView InObjectPath,FText * OutReason)
```

AST · строки 1803–1865

```
1805 Объявляет — FStringView PackageName;
1806 Объявляет — FStringView RemainingObjectPath;
1809 Объявляет — int32 ObjectDelimiterIdx;
1810 Если (InObjectPath.FindChar(TEXT('.'), ObjectDelimiterIdx))
1812   Если (ObjectDelimiterIdx == InObjectPath.Len() - 1)
1814     Если (OutReason)
1816       Записывает в *OutReason значение NSLOCTEXT("Core", "ObjectPath_EndWithPeriod", "Object Path may not end with .")
1818     Возвращает false
1821   Записывает в PackageName значение InObjectPath.Mid(0, ObjectDelimiterIdx)
1822   Записывает в RemainingObjectPath значение InObjectPath.Mid(ObjectDelimiterIdx + 1)
1824 Иначе
1826   Записывает в PackageName значение InObjectPath
1829 Если (!IsValidLongPackageName(PackageName, true, OutReason))
1831   Возвращает false
1834 Если (RemainingObjectPath.Len() > 0)
1836   Объявляет — FText PathContext = NSLOCTEXT("Core", "ObjectPathContext", "Object Path");
1837   Если (!FName::IsValidXName(RemainingObjectPath, INVALID_OBJECTPATH_CHARACTERS, OutReason, &PathContext))
1839     Возвращает false
1842   Объявляет — TCHAR LastChar = RemainingObjectPath[RemainingObjectPath.Len() - 1];
1843   Если (LastChar == '.' || LastChar == ':')
1845     Если (OutReason)
1847       Записывает в *OutReason значение NSLOCTEXT("Core", "ObjectPath_PathWithTrailingSeperator", "Object Path may not end with : or .")
1849     Возвращает false
1852   Объявляет — int32 SlashIndex;
1853   Если (RemainingObjectPath.FindChar(TEXT('/'), SlashIndex))
1855     Если (OutReason)
1857       Записывает в *OutReason значение NSLOCTEXT("Core", "ObjectPath_SlashAfterPeriod", "Object Path may not have / after first .")
1860     Возвращает false
1864 Возвращает true
```

<a id="sym-1239334"></a>

## FPackageName::IsValidPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1867 · function

```
bool FPackageName::IsValidPath(FStringView InPath)
```

AST · строки 1867–1874

```
1869 Объявляет — const FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
1870 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
1872 Возвращает Paths.RootPathTree.FindClosestValue(InPath) != nullptr || IsMemoryPackage(InPath)
```

<a id="sym-1239335"></a>

## FPackageName::RegisterMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1876 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::RegisterMountPoint(const FString & RootPath,const FString & ContentPath)
```

AST · строки 1876–1879

```
1878 Возвращает FLongPackagePathsSingleton::Get().InsertMountPoint(RootPath, ContentPath)
```

<a id="sym-1239336"></a>

## FPackageName::RegisterMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1881 · function

```
void FPackageName::RegisterMountPoint(const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

AST · строки 1881–1884

```
1883 Вызывает FLongPackagePathsSingleton::Get().InsertMountPoint(MountPoint)
```

<a id="sym-1239337"></a>

## FPackageName::UnRegisterMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1886 · function

```
void FPackageName::UnRegisterMountPoint(const FString & RootPath,const FString & ContentPath)
```

AST · строки 1886–1889

```
1888 Вызывает FLongPackagePathsSingleton::Get().RemoveMountPoint(RootPath, ContentPath)
```

<a id="sym-1239338"></a>

## FPackageName::UnRegisterMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1891 · function

```
void FPackageName::UnRegisterMountPoint(const TRefCountPtr<UE::PackageName::IMountPoint> & MountPoint)
```

AST · строки 1891–1894

```
1893 Вызывает FLongPackagePathsSingleton::Get().RemoveMountPoint(MountPoint)
```

<a id="sym-1239339"></a>

## FPackageName::MountPointExists

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1896 · function

```
bool FPackageName::MountPointExists(FStringView RootPath)
```

AST · строки 1896–1899

```
1898 Возвращает FLongPackagePathsSingleton::Get().MountPointExists(RootPath)
```

<a id="sym-1239340"></a>

## FPackageName::MountPointExists

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1901 · function

```
bool FPackageName::MountPointExists(const FString & RootPath)
```

AST · строки 1901–1904

```
1903 Возвращает FLongPackagePathsSingleton::Get().MountPointExists(RootPath)
```

<a id="sym-1239341"></a>

## FPackageName::MountPointExists

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1906 · function

```
bool FPackageName::MountPointExists(const TCHAR * RootPath)
```

AST · строки 1906–1909

```
1908 Возвращает FLongPackagePathsSingleton::Get().MountPointExists(FStringView(RootPath))
```

<a id="sym-1239342"></a>

## FPackageName::FindMountPointByRootPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1912 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindMountPointByRootPackageName(FStringView RootLongPackageName)
```

AST · строки 1912–1915

```
1914 Возвращает FLongPackagePathsSingleton::Get().FindMountPointByRootPackageName(RootLongPackageName)
```

<a id="sym-1239343"></a>

## FPackageName::FindMountPointByRootLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1918 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindMountPointByRootLocalPath(FStringView RootLocalPath)
```

AST · строки 1918–1921

```
1920 Возвращает FLongPackagePathsSingleton::Get().FindMountPointByRootLocalPath(RootLocalPath)
```

<a id="sym-1239344"></a>

## FPackageName::FindMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1924 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindMountPoint(FStringView RootLongPackageName,FStringView RootLocalPath)
```

AST · строки 1924–1927

```
1926 Возвращает FLongPackagePathsSingleton::Get().FindMountPoint(RootLongPackageName, RootLocalPath)
```

<a id="sym-1239345"></a>

## FPackageName::FindOrAddMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1930 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindOrAddMountPoint(FStringView RootLongPackageName,FStringView RootLocalPath)
```

AST · строки 1930–1933

```
1932 Возвращает FLongPackagePathsSingleton::Get().FindOrAddMountPoint(RootLongPackageName, RootLocalPath)
```

<a id="sym-1239346"></a>

## FPackageName::FindMountPointByChildLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1936 · function

```
TRefCountPtr<UE::PackageName::IMountPoint> FPackageName::FindMountPointByChildLongPackageName(FStringView ChildLongPackageName)
```

AST · строки 1936–1939

```
1938 Возвращает FLongPackagePathsSingleton::Get().FindMountPointByChildLongPackageName(ChildLongPackageName)
```

<a id="sym-1239347"></a>

## FPackageName::GetPackageMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1941 · function

```
FName FPackageName::GetPackageMountPoint(FStringView InPackagePath,bool InWithoutSlashes)
```

AST · строки 1941–1976

```
1943 Объявляет — using namespace UE::PackageName;
1945 Объявляет — FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
1947 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
1948 Объявляет — int32 WithoutSlashes = InWithoutSlashes ? 1 : 0;
1949 Объявляет — auto TryRootPath = [InPackagePath, WithoutSlashes](FStringView RootPath) { if (FPathViews::IsParentPathOf(RootPath, InPackagePath)) { return FName(RootPath.Mid(WithoutSlashes, RootPath.Len() - (2 * WithoutSlashes))); } return FName(); };
1957 Объявляет — const FMountPoint* const* MountPointPtr = Paths.RootPathTree.FindClosestValue(InPackagePath);
1958 Если (MountPointPtr)
1963   Возвращает TryRootPath((*MountPointPtr)->GetRootPath())
1965 Иначе
1967   Объявляет — const FString& ExtraPackageRoot = Paths.MemoryRootPath;
1968   Объявляет — FName Result = TryRootPath(ExtraPackageRoot);
1969   Если (Result.IsValid())
1971     Возвращает Result
1975 Возвращает FName()
```

<a id="sym-1239348"></a>

## FPackageName::GetPackageMountPoint::__anonfcec017f0702

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1950 · function

```
FPackageName::GetPackageMountPoint::__anonfcec017f0702(FStringView RootPath)
```

Лямбда AST · строки 1950–1956

```
1949 Захват лямбды — [InPackagePath, WithoutSlashes]
1951 Если (FPathViews::IsParentPathOf(RootPath, InPackagePath))
1953   Возвращает FName(RootPath.Mid(WithoutSlashes, RootPath.Len() - (2 * WithoutSlashes)))
1955 Возвращает FName()
```

<a id="sym-1239349"></a>

## FPackageName::GetPackageMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1978 · function

```
FName FPackageName::GetPackageMountPoint(const FString & InPackagePath,bool InWithoutSlashes)
```

AST · строки 1978–1981

```
1980 Возвращает GetPackageMountPoint(FStringView(InPackagePath), InWithoutSlashes)
```

<a id="sym-1239350"></a>

## FPackageName::GetPackageMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1983 · function

```
FName FPackageName::GetPackageMountPoint(const TCHAR * InPackagePath,bool InWithoutSlashes)
```

AST · строки 1983–1986

```
1985 Возвращает GetPackageMountPoint(FStringView(InPackagePath), InWithoutSlashes)
```

<a id="sym-1239351"></a>

## FPackageName::GetContentPathForPackageRoot

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 1988 · function

```
FString FPackageName::GetContentPathForPackageRoot(FStringView InMountPoint)
```

AST · строки 1988–2002

```
1990 Объявляет — using namespace UE::PackageName;
1992 Объявляет — FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
1994 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
1995 Объявляет — const FMountPoint* const* MountPointPtr = Paths.RootPathTree.FindClosestValue(InMountPoint);
1996 Если (!MountPointPtr)
1998   Возвращает FString()
2000 Объявляет — const FMountPoint* MountPoint = *MountPointPtr;
2001 Возвращает MountPoint->GetContentPathAbsolute()
```

<a id="sym-1239352"></a>

## FPackageName::TryConvertToMountedPathComponents

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2004 · function

```
bool FPackageName::TryConvertToMountedPathComponents(FStringView InFilePathOrPackageName,FStringBuilderBase & OutMountPointPackageName,FStringBuilderBase & OutMountPointFilePath,FStringBuilderBase & OutRelPath,FStringBuilderBase & OutObjectName,EPackageExtension & OutExtension,FStringBuilderBase & OutCustomExtension,EFlexNameType * OutFlexNameType,EErrorCode * OutFailureReason)
```

AST · строки 2004–2135

```
2009 Объявляет — auto ClearSuccessOutputs = [&OutMountPointPackageName, &OutMountPointFilePath, &OutRelPath, &OutObjectName, &OutExtension, &OutCustomExtension, OutFlexNameType]() { OutMountPointPackageName.Reset(); OutMountPointFilePath.Reset(); OutRelPath.Reset(); OutObjectName.Reset(); OutExtension = EPackageExtension::Unspecified; OutCustomExtension.Reset(); if (OutFlexNameType) *OutFlexNameType = EFlexNameType::Invalid; };
2021 Объявляет — EFlexNameType PathFlexNameType;
2022 Объявляет — bool bResult = TryGetMountPointForPath(InFilePathOrPackageName, OutMountPointPackageName, OutMountPointFilePath, OutRelPath, &PathFlexNameType, OutFailureReason);
2024 Если (!bResult)
2028   Объявляет — int32 UnusedIndex;
2029   Если (OutFailureReason && *OutFailureReason == EErrorCode::PackageNamePathNotMounted && InFilePathOrPackageName.FindChar(TEXT(' '), UnusedIndex))
2032     Записывает в *OutFailureReason значение EErrorCode::PackageNameSpacesNotAllowed
2034   Вызывает ClearSuccessOutputs()
2035   Возвращает false
2038 Вызывает OutObjectName.Reset()
2039 Записывает в OutExtension значение EPackageExtension::Unspecified
2040 Вызывает OutCustomExtension.Reset()
2042 Если (PathFlexNameType == EFlexNameType::LocalPath)
2045   Объявляет — int32 ExtensionStart;
2046   Записывает в OutExtension значение FPackagePath::ParseExtension(OutRelPath, &ExtensionStart)
2047   Если (OutExtension == EPackageExtension::Custom)
2049     Операция — OutCustomExtension << FStringView(OutRelPath).RightChop(ExtensionStart)
2051   Вызывает OutRelPath.RemoveSuffix(OutRelPath.Len() - ExtensionStart)
2054 Иначе
2054   Если (PathFlexNameType == EFlexNameType::ObjectPath)
2057     Объявляет — TStringBuilder<256> ObjectPath;
2058     Операция — ObjectPath << OutMountPointPackageName << OutRelPath
2059     Объявляет — FStringView ClassName;
2060     Объявляет — FStringView PackageName;
2061     Объявляет — FStringView ObjectName;
2062     Объявляет — FStringView SubObjectName;
2063     Вызывает SplitFullObjectPath(ObjectPath, ClassName, PackageName, ObjectName, SubObjectName)
2064     Если (ClassName.Len() > 0)
2071       Объявляет — bool bObjectNameErrorCase = false;
2072       Если (!IsValidTextForLongPackageName(PackageName))
2074         Вызывает SplitFullObjectPath(ObjectPath, ClassName, PackageName, ObjectName, SubObjectName, false /* bDetectClassName */)
2075         Если (IsValidTextForLongPackageName(PackageName))
2077           Записывает в bObjectNameErrorCase значение true
2080       Если (!bObjectNameErrorCase)
2085         Вызывает ClearSuccessOutputs()
2086         Если (OutFailureReason)
2086           Записывает в *OutFailureReason значение EErrorCode::PackageNameSpacesNotAllowed
2087         Возвращает false
2091     Если (!IsValidTextForLongPackageName(PackageName, OutFailureReason))
2093       Вызывает ClearSuccessOutputs()
2094       Возвращает false
2096     Операция — OutObjectName << ObjectName
2097     Если (SubObjectName.Len())
2099       Операция — OutObjectName << SUBOBJECT_DELIMITER << SubObjectName
2101     Вызывает check(FStringView(PackageName).StartsWith(OutMountPointPackageName))
2102     Объявляет — int32 RelPathPackageNameLen = PackageName.Len() - OutMountPointPackageName.Len();
2103     Вызывает OutRelPath.RemoveSuffix(OutRelPath.Len() - RelPathPackageNameLen)
2105   Иначе
2107     Вызывает check(PathFlexNameType == EFlexNameType::PackageName)
2108     Объявляет — TStringBuilder<256> PackageNameBuffer;
2109     Операция — PackageNameBuffer << OutMountPointPackageName << OutRelPath
2110     Объявляет — FStringView PackageName(PackageNameBuffer);
2111     Объявляет — FStringView PackageNameNoTrailingSlash = PackageName;
2112     Если (PackageName.Len() > 0 && FPathViews::IsSeparator(PackageName[PackageName.Len() - 1]))
2116       Вызывает PackageNameNoTrailingSlash.LeftChopInline(1)
2118     Объявляет — int32 UnusedIndex;
2119     Если (PackageNameNoTrailingSlash.FindChar(TEXT(' '), UnusedIndex))
2121       Вызывает ClearSuccessOutputs()
2122       Если (OutFailureReason)
2122         Записывает в *OutFailureReason значение EErrorCode::PackageNameSpacesNotAllowed
2123       Возвращает false
2125     Иначе
2125       Если (!IsValidTextForLongPackageName(PackageNameNoTrailingSlash, OutFailureReason))
2127         Вызывает ClearSuccessOutputs()
2128         Возвращает false
2132 Если (OutFlexNameType)
2132   Записывает в *OutFlexNameType значение PathFlexNameType
2133 Если (OutFailureReason)
2133   Записывает в *OutFailureReason значение EErrorCode::PackageNameUnknown
2134 Возвращает true
```

<a id="sym-1239353"></a>

## FPackageName::TryConvertToMountedPathComponents::__anonfcec017f0802

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2011 · function

```
FPackageName::TryConvertToMountedPathComponents::__anonfcec017f0802()
```

Лямбда AST · строки 2011–2019

```
2009 Захват лямбды — [&OutMountPointPackageName, &OutMountPointFilePath, &OutRelPath, &OutObjectName, &OutExtension, &OutCustomExtension, OutFlexNameType]
2012 Вызывает OutMountPointPackageName.Reset()
2013 Вызывает OutMountPointFilePath.Reset()
2014 Вызывает OutRelPath.Reset()
2015 Вызывает OutObjectName.Reset()
2016 Записывает в OutExtension значение EPackageExtension::Unspecified
2017 Вызывает OutCustomExtension.Reset()
2018 Если (OutFlexNameType)
2018   Записывает в *OutFlexNameType значение EFlexNameType::Invalid
```

<a id="sym-1239354"></a>

## FPackageName::TryGetMountPointForPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2137 · function

```
bool FPackageName::TryGetMountPointForPath(FStringView InFilePathOrPackageName,FStringBuilderBase & OutMountPointPackageName,FStringBuilderBase & OutMountPointFilePath,FStringBuilderBase & OutRelPath,EFlexNameType * OutFlexNameType,EErrorCode * OutFailureReason)
```

AST · строки 2137–2254

```
2139 Объявляет — using namespace UE::PackageName;
2141 Вызывает OutMountPointPackageName.Reset()
2142 Вызывает OutMountPointFilePath.Reset()
2143 Вызывает OutRelPath.Reset()
2145 Если (InFilePathOrPackageName.IsEmpty())
2147   Если (OutFlexNameType)
2149     Записывает в *OutFlexNameType значение EFlexNameType::Invalid
2151   Если (OutFailureReason)
2153     Записывает в *OutFailureReason значение EErrorCode::PackageNameEmptyPath
2155   Возвращает false
2158 Объявляет — TStringBuilder<256> PossibleAbsFilePath;
2159 Вызывает FPathViews::ToAbsolutePath(InFilePathOrPackageName, PossibleAbsFilePath)
2160 Объявляет — FStringView RelPath;
2161 Объявляет — const FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
2162 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
2163 Объявляет — const FMountPoint* const* MountPointPtr = Paths.RootPathTree.FindClosestValue(InFilePathOrPackageName);
2164 Если (MountPointPtr)
2166   Объявляет — const FMountPoint* MountPoint = *MountPointPtr;
2167   Если (!FPathViews::TryMakeChildPathRelativeTo(InFilePathOrPackageName, MountPoint->GetRootPath(), RelPath))
2172     Если (OutFlexNameType)
2174       Записывает в *OutFlexNameType значение EFlexNameType::Invalid
2176     Если (OutFailureReason)
2178       Записывает в *OutFailureReason значение EErrorCode::PackageNamePathNotMounted
2180     Возвращает false
2182   Операция — OutMountPointPackageName << MountPoint->GetRootPath()
2183   Операция — OutMountPointFilePath << MountPoint->GetContentPathRelative()
2184   Операция — OutRelPath << RelPath
2185   Если (OutFlexNameType)
2187     Если (Algo::Find(RelPath, TEXT('.')))
2189       Записывает в *OutFlexNameType значение EFlexNameType::ObjectPath
2191     Иначе
2193       Записывает в *OutFlexNameType значение EFlexNameType::PackageName
2196   Если (OutFailureReason)
2198     Записывает в *OutFailureReason значение EErrorCode::PackageNameUnknown
2200   Возвращает true
2203 Записывает в MountPointPtr значение Paths.ContentPathTree.FindClosestValue(PossibleAbsFilePath)
2204 Если (MountPointPtr)
2206   Объявляет — const FMountPoint* MountPoint = *MountPointPtr;
2207   Если (!FPathViews::TryMakeChildPathRelativeTo(PossibleAbsFilePath, MountPoint->GetContentPathAbsolute(), RelPath))
2209     Если (!FPathViews::TryMakeChildPathRelativeTo(PossibleAbsFilePath, MountPoint->GetContentPathRelative(), RelPath))
2214       Если (OutFlexNameType)
2216         Записывает в *OutFlexNameType значение EFlexNameType::Invalid
2218       Если (OutFailureReason)
2220         Записывает в *OutFailureReason значение EErrorCode::PackageNamePathNotMounted
2222       Возвращает false
2225   Операция — OutMountPointPackageName << MountPoint->GetRootPath()
2226   Операция — OutMountPointFilePath << MountPoint->GetContentPathRelative()
2227   Операция — OutRelPath << RelPath
2228   Если (OutFlexNameType)
2230     Записывает в *OutFlexNameType значение EFlexNameType::LocalPath
2232   Если (OutFailureReason)
2234     Записывает в *OutFailureReason значение EErrorCode::PackageNameUnknown
2236   Возвращает true
2238 Если (OutFlexNameType)
2240   Записывает в *OutFlexNameType значение EFlexNameType::Invalid
2242 Если (OutFailureReason)
2244   Если (FPathViews::TryMakeChildPathRelativeTo(InFilePathOrPackageName, Paths.MemoryRootPath, RelPath))
2246     Записывает в *OutFailureReason значение EErrorCode::PackageNamePathIsMemoryOnly
2248   Иначе
2250     Записывает в *OutFailureReason значение EErrorCode::PackageNamePathNotMounted
2253 Возвращает false
```

<a id="sym-1239355"></a>

## FPackageName::GetExplanationForUnavailablePackageDelegate

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2256 · function

```
FPackageName::FGetExplanationForUnavailablePackageDelegate & FPackageName::GetExplanationForUnavailablePackageDelegate()
```

Границы Ctags · строки 2256–2260

```
2258 Объявляет — static FPackageName::FGetExplanationForUnavailablePackageDelegate Delegate;
2259 Возвращает Delegate
```

<a id="sym-1239356"></a>

## FPackageName::GetExplanationForUnavailablePackage

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2262 · function

```
void FPackageName::GetExplanationForUnavailablePackage(const FName & UnavailablePackageName,FStringBuilderBase & InOutExplanation)
```

AST · строки 2262–2315

```
2264 Объявляет — FString PackageRoot = FString::Printf(TEXT("/%s"), *FPackageName::SplitPackageNameRoot(UnavailablePackageName, nullptr));
2265 Если (FPackageName::MountPointExists(PackageRoot))
2268   Объявляет — const EPackageLocationFilter BothLocationsMask = (EPackageLocationFilter)((uint8)EPackageLocationFilter::FileSystem | (uint8)EPackageLocationFilter::IoDispatcher);
2269   Объявляет — FPackagePath SkippedPackagePath;
2270   Объявляет — const FString& UnavailablePackageNameString = UnavailablePackageName.ToString();
2271   Объявляет — bool ConvertedToPath = FPackagePath::TryFromMountedName(UnavailablePackageNameString, SkippedPackagePath);
2272   Если (ensure(ConvertedToPath))
2274     Объявляет — EPackageLocationFilter PackageLocations = DoesPackageExistEx(SkippedPackagePath, BothLocationsMask);
2276     Если (PackageLocations == EPackageLocationFilter::None)
2278       Вызывает InOutExplanation.Appendf(TEXT("FPackageName: Skipped package %s has a valid, mounted, mount point but does not exist either on disk or in iostore."), *UnavailablePackageNameString)
2280       Вызывает SkippedPackagePath.SetHeaderExtension(EPackageExtension::EmptyString)
2281       Объявляет — const FString& LocalFullPath = SkippedPackagePath.GetLocalFullPath();
2282       Если (LocalFullPath.Len())
2284         Объявляет — FString PathToPrint = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*LocalFullPath);
2285         Если (PathToPrint.Len() == 0)
2287           Записывает в PathToPrint значение LocalFullPath
2289         Вызывает InOutExplanation.Appendf(TEXT(" The uncooked file would be expected on disk at '%s'. Perhaps it has been deleted or was not synced?\n"), *PathToPrint)
2291       Иначе
2293         Вызывает InOutExplanation.Append(TEXT("\n"))
2296     Иначе
2298       Вызывает InOutExplanation.Appendf(TEXT("FPackageName: Skipped package %s was found %s but for some reason could not be found or used by the loader. This could occur if the loader is only considering cooked packages but the package exists only on disk.\n"), *UnavailablePackageNameString, (PackageLocations == BothLocationsMask) ? TEXT("on disk and in iodispatcher") : ((PackageLocations == EPackageLocationFilter::FileSystem) ? TEXT("on disk") : TEXT("in iodispatcher")))
2305 Иначе
2307   Вызывает InOutExplanation.Appendf(TEXT("FPackageName: Unable to identify a valid mount point associated with skipped package %s. The package root is unknown.\n"), *UnavailablePackageName.ToString())
2311 Вызывает IPluginManager::Get().GetExplanationForUnavailablePackage(UnavailablePackageName, InOutExplanation)
2314 Вызывает GetExplanationForUnavailablePackageDelegate().Broadcast(UnavailablePackageName, InOutExplanation)
```

<a id="sym-1239357"></a>

## FPackageName::GetModuleScriptPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2317 · function

```
FString FPackageName::GetModuleScriptPackageName(FStringView InModuleName)
```

AST · строки 2317–2320

```
2319 Возвращает FString::Printf(TEXT("/Script/%.*s"), InModuleName.Len(), InModuleName.GetData())
```

<a id="sym-1239358"></a>

## FPackageName::GetModuleScriptPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2322 · function

```
FName FPackageName::GetModuleScriptPackageName(FName InModuleName)
```

AST · строки 2322–2325

```
2324 Возвращает FName(WriteToString<128>(TEXT("/Script/"), InModuleName))
```

<a id="sym-1239359"></a>

## FPackageName::TryConvertScriptPackageNameToModuleName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2327 · function

```
bool FPackageName::TryConvertScriptPackageNameToModuleName(FStringView PackageName,FStringView & OutModuleName)
```

AST · строки 2327–2337

```
2329 Объявляет — constexpr FStringView ScriptPrefix(TEXTVIEW("/Script/"));
2330 Если (!PackageName.StartsWith(ScriptPrefix))
2332   Вызывает OutModuleName.Reset()
2333   Возвращает false
2335 Записывает в OutModuleName значение PackageName.RightChop(ScriptPrefix.Len())
2336 Возвращает true
```

<a id="sym-1239360"></a>

## FPackageName::ConvertToLongScriptPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2340 · function

```
FString FPackageName::ConvertToLongScriptPackageName(const TCHAR * InShortName)
```

AST · строки 2340–2350

```
2342 Если (IsShortPackageName(FString(InShortName)))
2344   Возвращает GetModuleScriptPackageName(FStringView(InShortName))
2346 Иначе
2348   Возвращает InShortName
```

<a id="sym-1239361"></a>

## FPackageName::RegisterShortPackageNamesForUObjectModules

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2358 · function

```
void FPackageName::RegisterShortPackageNamesForUObjectModules()
```

AST · строки 2358–2370

```
2364 Объявляет — TArray<FName> AllModuleNames;
2365 Вызывает FModuleManager::Get().FindModules( TEXT( "*" ), AllModuleNames )
2366 Цикл — for( TArray<FName>::TConstIterator ModuleNameIt( AllModuleNames ); ModuleNameIt; ++ModuleNameIt )
2368   Вызывает ScriptPackageNames.Add(*ModuleNameIt, GetModuleScriptPackageName(*ModuleNameIt))
```

<a id="sym-1239362"></a>

## FPackageName::FindScriptPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2372 · function

```
FName * FPackageName::FindScriptPackageName(FName InShortName)
```

Возвращает результат ScriptPackageNames.Find с аргументами InShortName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2372–2375

```
2374 Возвращает ScriptPackageNames.Find(InShortName)
```

<a id="sym-1239363"></a>

## FPackageName::FindPackageFileWithoutExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2377 · function

```
bool FPackageName::FindPackageFileWithoutExtension(const FString & InPackageFilename,FString & OutFilename)
```

AST · строки 2377–2389

```
2379 Объявляет — FPackagePath PackagePath = FPackagePath::FromLocalPath(InPackageFilename);
2380 Если (IPackageResourceManager::Get().DoesPackageExist(PackagePath, &PackagePath))
2382   Записывает в OutFilename значение PackagePath.GetLocalFullPath()
2383   Возвращает true
2385 Иначе
2387   Возвращает false
```

<a id="sym-1239364"></a>

## FPackageName::FixPackageNameCase

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2391 · function

```
bool FPackageName::FixPackageNameCase(FString & LongPackageName,FStringView Extension)
```

AST · строки 2391–2407

```
2393 Объявляет — FPackagePath PackagePath;
2394 Если (!FPackagePath::TryFromPackageName(LongPackageName, PackagePath))
2396   Возвращает false
2398 Если (!IPackageResourceManager::Get().TryMatchCaseOnDisk(PackagePath, &PackagePath))
2400   Возвращает false
2402 Объявляет — TStringBuilder<256> DiskPackageName;
2403 Вызывает PackagePath.AppendPackageName(DiskPackageName)
2404 Вызывает check(FStringView(LongPackageName).Equals(DiskPackageName, ESearchCase::IgnoreCase))
2405 Записывает в LongPackageName значение DiskPackageName
2406 Возвращает true
```

<a id="sym-1239365"></a>

## FPackageName::DoesPackageExist

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2409 · function

```
bool FPackageName::DoesPackageExist(const FString & LongPackageName,FString * OutFilename,bool InAllowTextFormats)
```

AST · строки 2409–2432

```
2411 Объявляет — FPackagePath PackagePath;
2412 Объявляет — EErrorCode FailureReason;
2413 Если (!TryConvertToMountedPackagePath(LongPackageName, PackagePath, FailureReason))
2415   Объявляет — FString Message = FString::Printf(TEXT("DoesPackageExist called on PackageName that will always return false. Reason: %s"), *FormatErrorAsString(LongPackageName, FailureReason));
2416   Вызывает UE_LOGF(LogPackageName, Warning, "%ls", *Message)
2417   Возвращает false
2419 Если (!DoesPackageExist(PackagePath, false /* bMatchCaseOnDisk */, &PackagePath))
2421   Возвращает false
2423 Если (!InAllowTextFormats && IsTextPackageExtension(PackagePath.GetHeaderExtension()))
2425   Возвращает false
2427 Если (OutFilename)
2429   Записывает в *OutFilename значение PackagePath.GetLocalFullPath()
2431 Возвращает true
```

<a id="sym-1239366"></a>

## FPackageName::DoesPackageExist

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2434 · function

```
bool FPackageName::DoesPackageExist(const FPackagePath & PackagePath,FPackagePath * OutPackagePath)
```

Возвращает результат DoesPackageExist с аргументами PackagePath, false, OutPackagePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2434–2437

```
2436 Возвращает DoesPackageExist(PackagePath, false, OutPackagePath)
```

<a id="sym-1239367"></a>

## FPackageName::DoesPackageExist

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2439 · function

```
bool FPackageName::DoesPackageExist(const FPackagePath & PackagePath,bool bMatchCaseOnDisk,FPackagePath * OutPackagePath)
```

AST · строки 2439–2442

```
2441 Возвращает DoesPackageExistEx(PackagePath, EPackageLocationFilter::Any, bMatchCaseOnDisk, OutPackagePath) != EPackageLocationFilter::None
```

<a id="sym-1239368"></a>

## FPackageName::DoesPackageExistEx

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2444 · function

```
FPackageName::EPackageLocationFilter FPackageName::DoesPackageExistEx(const FPackagePath & PackagePath,EPackageLocationFilter Filter,bool bMatchCaseOnDisk,FPackagePath * OutPackagePath)
```

AST · строки 2444–2508

```
2447 Если (!PackagePath.IsMountedPath())
2449   Возвращает EPackageLocationFilter::None
2452 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPackageName::DoesPackageExistEx)
2454 Ветка препроцессора — #if WITH_EDITOR
2455   Объявляет — IAssetRegistryInterface* AssetRegistry = IAssetRegistryInterface::GetPtr();
2456   Если (AssetRegistry)
2458     Объявляет — FName CorrectCasePackageName;
2459     Объявляет — FAssetPackageData AssetPackageData;
2460     Объявляет — FName PackageName = PackagePath.GetPackageFName();
2461     Объявляет — UE::AssetRegistry::EExists ExistsStatus = AssetRegistry->TryGetAssetPackageData(PackageName, AssetPackageData, CorrectCasePackageName, true /*bFailIfLockHeld*/);
2462     Если (ExistsStatus == UE::AssetRegistry::EExists::Exists)
2464       Объявляет — EPackageLocationFilter PackageLocation = AssetPackageData.GetPackageLocation();
2467       Если (PackageLocation != EPackageLocationFilter::None)
2469         Записывает в PackageLocation значение EPackageLocationFilter((uint8)Filter & (uint8)PackageLocation)
2470         Если (!OutPackagePath)
2472           Возвращает PackageLocation
2475         Записывает в *OutPackagePath значение FPackagePath::FromPackageNameUnchecked(MoveTemp(CorrectCasePackageName))
2476         Если ((uint8)PackageLocation & (uint8)EPackageLocationFilter::FileSystem)
2480           Если (AssetPackageData.Extension != EPackageExtension::Unspecified && AssetPackageData.Extension != EPackageExtension::Custom)
2482             Вызывает OutPackagePath->SetHeaderExtension(AssetPackageData.Extension)
2483             Возвращает PackageLocation
2489         Иначе
2496           Если (OutPackagePath->GetHeaderExtension() == EPackageExtension::Unspecified)
2498             Вызывает OutPackagePath->SetHeaderExtension(EPackageExtension::EmptyString)
2500           Возвращает PackageLocation
2507 Возвращает InternalDoesPackageExistEx(PackagePath, Filter, bMatchCaseOnDisk, OutPackagePath)
```

<a id="sym-1239369"></a>

## FPackageName::TryConvertToMountedPackagePath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2510 · function

```
bool FPackageName::TryConvertToMountedPackagePath(const FString & InPath,FPackagePath & OutPackagePath,EErrorCode & OutFailureReason)
```

AST · строки 2510–2525

```
2512 Вызывает SCOPED_LOADTIMER(TryConvertToPackagePath)
2513 Объявляет — TStringBuilder<64> PackageNameRoot;
2514 Объявляет — TStringBuilder<64> FilePathRoot;
2515 Объявляет — TStringBuilder<256> RelPath;
2516 Объявляет — TStringBuilder<64> UnusedObjectName;
2517 Объявляет — TStringBuilder<16> CustomExtension;
2518 Объявляет — EPackageExtension Extension;
2519 Если (!FPackageName::TryConvertToMountedPathComponents(InPath, PackageNameRoot, FilePathRoot, RelPath, UnusedObjectName, Extension, CustomExtension, nullptr /* OutFlexNameType */, &OutFailureReason))
2521   Возвращает false
2523 Записывает в OutPackagePath значение FPackagePath::FromMountedComponents(PackageNameRoot, FilePathRoot, RelPath, Extension, CustomExtension)
2524 Возвращает true
```

<a id="sym-1239370"></a>

## FPackageName::InternalDoesPackageExistEx

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2527 · function

```
FPackageName::EPackageLocationFilter FPackageName::InternalDoesPackageExistEx(const FString & LongPackageName,EPackageLocationFilter Filter,bool bMatchCaseOnDisk,FPackagePath * OutPackagePath)
```

AST · строки 2527–2539

```
2529 Объявляет — FPackagePath PackagePath;
2530 Объявляет — EErrorCode FailureReason;
2531 Если (!TryConvertToMountedPackagePath(LongPackageName, PackagePath, FailureReason))
2533   Объявляет — FString Message = FString::Printf(TEXT("DoesPackageExist called on PackageName that will always return false. Reason: %s"), *FormatErrorAsString(LongPackageName, FailureReason));
2534   Вызывает UE_LOGF(LogPackageName, Warning, "%ls", *Message)
2535   Возвращает EPackageLocationFilter::None
2538 Возвращает InternalDoesPackageExistEx(PackagePath, Filter, bMatchCaseOnDisk, OutPackagePath)
```

<a id="sym-1239371"></a>

## FPackageName::InternalDoesPackageExistEx

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2541 · function

```
FPackageName::EPackageLocationFilter FPackageName::InternalDoesPackageExistEx(const FPackagePath & PackagePath,EPackageLocationFilter Filter,bool bMatchCaseOnDisk,FPackagePath * OutPackagePath)
```

AST · строки 2541–2632

```
2543 Объявляет — TStringBuilder<256> PackageName;
2544 Вызывает PackagePath.AppendPackageName(PackageName)
2547 Если (IsScriptPackage(PackageName))
2549   Возвращает EPackageLocationFilter::None
2552 Если (IsMemoryPackage(PackageName))
2554   Возвращает EPackageLocationFilter::None
2557 Объявляет — FText Reason;
2558 Если (!FPackageName::IsValidTextForLongPackageName(PackageName, &Reason))
2560   Вызывает UE_LOGF(LogPackageName, Error, "DoesPackageExist: DoesPackageExist FAILED: '%ls' is not a long packagename name. Reason: %ls", *PackageName, *Reason.ToString())
2561   Возвращает EPackageLocationFilter::None
2564 Объявляет — EPackageLocationFilter Result = EPackageLocationFilter::None;
2566 Если ((uint8)Filter & (uint8)EPackageLocationFilter::FileSystem)
2568   Объявляет — bool bFoundInFileSystem = false;
2569   Если (bMatchCaseOnDisk)
2571     Записывает в bFoundInFileSystem значение IPackageResourceManager::Get().TryMatchCaseOnDisk(PackagePath, OutPackagePath)
2573   Иначе
2575     Записывает в bFoundInFileSystem значение IPackageResourceManager::Get().DoesPackageExist(PackagePath, OutPackagePath)
2578   Если (bFoundInFileSystem)
2580     Записывает в Result значение EPackageLocationFilter((uint8)Result | (uint8)EPackageLocationFilter::FileSystem)
2583     Если (Filter == EPackageLocationFilter::Any)
2585       Возвращает Result
2590 Если (((uint8)Filter & (uint8)EPackageLocationFilter::IoDispatcher))
2592   Объявляет — bool bFoundInIoDispatcher = false;
2593   Если (DoesPackageExistOverrideDelegate.IsBound())
2595     Если (DoesPackageExistOverrideDelegate.Execute(PackagePath.GetPackageFName()))
2597       Записывает в bFoundInIoDispatcher значение true
2600   Иначе
2600     Если (FIoDispatcher::IsInitialized())
2602       Записывает в bFoundInIoDispatcher значение FIoDispatcher::Get().DoesChunkExist(CreatePackageDataChunkId(FPackageId::FromName(PackagePath.GetPackageFName())))
2605   Если (bFoundInIoDispatcher)
2607     Если (OutPackagePath)
2609       Записывает в *OutPackagePath значение PackagePath
2615       Если (OutPackagePath->GetHeaderExtension() == EPackageExtension::Unspecified)
2617         Вызывает OutPackagePath->SetHeaderExtension(EPackageExtension::EmptyString)
2621     Записывает в Result значение EPackageLocationFilter((uint8)Result | (uint8)EPackageLocationFilter::IoDispatcher)
2624     Если (Filter == EPackageLocationFilter::Any)
2626       Возвращает Result
2631 Возвращает Result
```

<a id="sym-1239372"></a>

## FPackageName::SearchForPackageOnDisk

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2634 · function

```
bool FPackageName::SearchForPackageOnDisk(const FString & PackageName,FString * OutLongPackageName,FString * OutFilename)
```

AST · строки 2634–2747

```
2636 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPackageName::SearchForPackageOnDisk)
2637 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FPackageName::SearchForPackageOnDisk"), STAT_PackageName_SearchForPackageOnDisk, STATGROUP_LoadTime)
2640 Объявляет — FSlowHeartBeatScope SlowHeartBeatScope;
2642 Объявляет — bool bResult = false;
2643 Объявляет — double StartTime = FPlatformTime::Seconds();
2644 Если (FPackageName::IsShortPackageName(PackageName) == false)
2647   Объявляет — FString Filename;
2648   Если (DoesPackageExist(PackageName, &Filename))
2650     Если (OutLongPackageName)
2652       Записывает в *OutLongPackageName значение PackageName
2654     Если (OutFilename)
2656       Записывает в *OutFilename значение Filename
2658     Записывает в bResult значение true
2661 Иначе
2664   Объявляет — TArray<TPair<FString,FString>> RootsNameAndFile;
2666   Объявляет — TArray<FString> RootContentPaths;
2667   Вызывает FPackageName::QueryRootContentPaths( RootContentPaths )
2668   Цикл — for( TArray<FString>::TConstIterator RootPathIt( RootContentPaths ); RootPathIt; ++RootPathIt )
2670     Объявляет — const FString& RootPackageName = *RootPathIt;
2671     Объявляет — const FString& RootFilePath = FPackageName::LongPackageNameToFilename(RootPackageName, TEXT(""));
2672     Вызывает RootsNameAndFile.Add(TPair<FString,FString>(RootPackageName, RootFilePath))
2676   Объявляет — int32 ExtensionStart;
2677   Объявляет — EPackageExtension RequiredExtension = FPackagePath::ParseExtension(PackageName, &ExtensionStart);
2678   Если (RequiredExtension == EPackageExtension::Custom || ExtensionToSegment(RequiredExtension) != EPackageSegment::Header)
2680     Вызывает UE_LOGF(LogPackageName, Warning, "SearchForPackageOnDisk: Invalid extension in packagename %ls. Searching for any header extension instead.", *PackageName)
2681     Записывает в RequiredExtension значение EPackageExtension::Unspecified
2683   Объявляет — TStringBuilder<128> PackageWildCard;
2684   Операция — PackageWildCard << FStringView(PackageName).Left(ExtensionStart) << TEXT(".*")
2686   Объявляет — FPackagePath FirstResult;
2687   Объявляет — TArray<FPackagePath> FoundResults;
2688   Объявляет — IPackageResourceManager& PackageResourceManager = IPackageResourceManager::Get();
2689   Перебор — for (const TPair<FString, FString>& RootNameAndFile : RootsNameAndFile)
2691     Объявляет — const FString& RootPackageName = RootNameAndFile.Get<0>();
2692     Объявляет — const FString& RootFilePath = RootNameAndFile.Get<1>();
2693     Вызывает check(RootPackageName.EndsWith(TEXT("/")))
2694     Вызывает check(RootFilePath.EndsWith(TEXT("/")))
2696     Вызывает FoundResults.Reset()
2697     Вызывает PackageResourceManager.FindPackagesRecursive(FoundResults, RootPackageName, RootFilePath, FStringView(), PackageWildCard)
2699     Перебор — for (const FPackagePath& FoundPackagePath: FoundResults)
2701       Объявляет — FStringView UnusedCustomExtension;
2702       Если (RequiredExtension != EPackageExtension::Unspecified && FoundPackagePath.GetHeaderExtension() != RequiredExtension)
2704         Переходит к следующей итерации — continue;
2707       Записывает в bResult значение true
2708       Если (OutLongPackageName || OutFilename)
2710         Если (!FirstResult.IsEmpty())
2712           Вызывает UE_LOGF(LogPackageName, Warning, "SearchForPackageOnDisk: Found ambiguous long package name for '%ls'. Returning '%ls', but could also be '%ls'.", *PackageName, *FirstResult.GetDebugNameWithExtension(), *FoundPackagePath.GetDebugNameWithExtension())
2715         Иначе
2717           Если (OutLongPackageName)
2719             Записывает в *OutLongPackageName значение FoundPackagePath.GetPackageName()
2721           Если (OutFilename)
2723             Записывает в *OutFilename значение FoundPackagePath.GetLocalFullPath()
2725           Записывает в FirstResult значение FoundPackagePath
2729     Если (bResult)
2731       Выходит из ближайшего цикла или switch — break;
2735 Объявляет — const double ThisTime = FPlatformTime::Seconds() - StartTime;
2737 Если ( bResult )
2739   Вызывает UE_LOGF(LogPackageName, Log, "SearchForPackageOnDisk took %7.3fs to resolve %ls.", ThisTime, *PackageName)
2741 Иначе
2743   Вызывает UE_LOGF(LogPackageName, Log, "SearchForPackageOnDisk took %7.3fs, but failed to resolve %ls.", ThisTime, *PackageName)
2746 Возвращает bResult
```

<a id="sym-1239373"></a>

## FPackageName::TryConvertShortPackagePathToLongInObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2749 · function

```
bool FPackageName::TryConvertShortPackagePathToLongInObjectPath(const FString & ObjectPath,FString & ConvertedObjectPath)
```

AST · строки 2749–2773

```
2751 Объявляет — FString PackagePath;
2752 Объявляет — FString ObjectName;
2754 Объявляет — int32 DotPosition = ObjectPath.Find(TEXT("."), ESearchCase::CaseSensitive);
2755 Если (DotPosition != INDEX_NONE)
2757   Записывает в PackagePath значение ObjectPath.Mid(0, DotPosition)
2758   Записывает в ObjectName значение ObjectPath.Mid(DotPosition + 1)
2760 Иначе
2762   Записывает в PackagePath значение ObjectPath
2765 Объявляет — FString LongPackagePath;
2766 Если (!SearchForPackageOnDisk(PackagePath, &LongPackagePath))
2768   Возвращает false
2771 Записывает в ConvertedObjectPath значение FString::Printf(TEXT("%s.%s"), *LongPackagePath, *ObjectName)
2772 Возвращает true
```

<a id="sym-1239374"></a>

## FPackageName::GetNormalizedObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2775 · function

```
FString FPackageName::GetNormalizedObjectPath(const FString & ObjectPath)
```

AST · строки 2775–2795

```
2777 Если (!ObjectPath.IsEmpty() && FPackageName::IsShortPackageName(ObjectPath))
2779   Объявляет — FString LongPath;
2781   Вызывает UE_LOGF(LogPackageName, Warning, "Asset path \"%ls\" is in short form, which is unsupported and -- even if valid -- resolving it will be really slow.", *ObjectPath)
2782   Вызывает UE_LOGF(LogPackageName, Warning, "Please consider resaving package in order to speed-up loading.")
2784   Если (!FPackageName::TryConvertShortPackagePathToLongInObjectPath(ObjectPath, LongPath))
2786     Вызывает UE_LOGF(LogPackageName, Warning, "Asset path \"%ls\" could not be resolved.", *ObjectPath)
2789   Возвращает LongPath
2791 Иначе
2793   Возвращает ObjectPath
```

<a id="sym-1239375"></a>

## FPackageName::GetDelegateResolvedPackagePath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2797 · function

```
FString FPackageName::GetDelegateResolvedPackagePath(const FString & InSourcePackagePath)
```

AST · строки 2797–2845

```
2799 Если (FCoreDelegates::PackageNameResolvers.Num() > 0)
2801   Объявляет — bool WasResolved = false;
2804   Объявляет — FString PathName = InSourcePackagePath;
2805   Объявляет — FString ObjectName;
2806   Объявляет — int32 DotIndex = INDEX_NONE;
2808   Если (PathName.FindChar(TEXT('.'), DotIndex))
2810     Записывает в ObjectName значение PathName.Mid(DotIndex + 1)
2811     Вызывает PathName.LeftInline(DotIndex, EAllowShrinking::No)
2814   Перебор — for (auto Delegate : FCoreDelegates::PackageNameResolvers)
2816     Объявляет — FString ResolvedPath;
2817     Если (Delegate.Execute(PathName, ResolvedPath))
2819       Вызывает UE_LOGF(LogPackageName, Display, "Package '%ls' was resolved to '%ls'", *PathName, *ResolvedPath)
2820       Записывает в PathName значение ResolvedPath
2821       Записывает в WasResolved значение true
2825   Если (WasResolved)
2828     Если (ObjectName.Len())
2830       Объявляет — int32 LastSlashIndex = INDEX_NONE;
2831       Если (PathName.FindLastChar(TEXT('/'), LastSlashIndex))
2833         Записывает в ObjectName значение PathName.Mid(LastSlashIndex + 1)
2836       Обновляет PathName операцией += с TEXT(".")
2837       Обновляет PathName операцией += с ObjectName
2840     Возвращает PathName
2844 Возвращает InSourcePackagePath
```

<a id="sym-1239376"></a>

## FPackageName::GetSourcePackagePath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2847 · function

```
FString FPackageName::GetSourcePackagePath(const FString & InLocalizedPackagePath)
```

AST · строки 2847–2902

```
2850 Объявляет — auto GetL10NTrimRange = [](const FString& InPath, int32& OutL10NStart, int32& OutL10NLength) { const TCHAR* CurChar = *InPath; // Must start with a slash if (*CurChar++ != TEXT('/')) { return false; } // Find the end of the first part of the path, eg /Game/ while (*CurChar && *CurChar++ != TEXT('/')) {} if (!*CurChar) { // Found end-of-string return false; } if (FCString::Strnicmp(CurChar, TEXT("L10N/"), 5) == 0) // StartsWith "L10N/" { CurChar -= 1; // -1 because we need to eat the slash before L10N OutL10NStart = UE_PTRDIFF_TO_INT32(CurChar - *InPath); OutL10NLength = 6; // "/L10N/" // Walk to the next slash as that will be the end of the culture code CurChar += OutL10NLength; while (*CurChar && *CurChar++ != TEXT('/')) { ++OutL10NLength; } return true; } else if (FCString::Stricmp(CurChar, TEXT("L10N")) == 0) // Is "L10N" { CurChar -= 1; // -1 because we need to eat the slash before L10N OutL10NStart = UE_PTRDIFF_TO_INT32(CurChar - *InPath); OutL10NLength = 5; // "/L10N" return true; } return false; };
2892 Объявляет — FString SourcePackagePath = InLocalizedPackagePath;
2894 Объявляет — int32 L10NStart = INDEX_NONE;
2895 Объявляет — int32 L10NLength = 0;
2896 Если (GetL10NTrimRange(SourcePackagePath, L10NStart, L10NLength))
2898   Вызывает SourcePackagePath.RemoveAt(L10NStart, L10NLength)
2901 Возвращает SourcePackagePath
```

<a id="sym-1239377"></a>

## FPackageName::GetSourcePackagePath::__anonfcec017f0902

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2851 · function

```
FPackageName::GetSourcePackagePath::__anonfcec017f0902(const FString& InPath, int32& OutL10NStart, int32& OutL10NLength)
```

Лямбда AST · строки 2851–2890

```
2850 Захват лямбды — []
2852 Объявляет — const TCHAR* CurChar = *InPath;
2855 Если (*CurChar++ != TEXT('/'))
2857   Возвращает false
2861 Цикл с условием — while (*CurChar && *CurChar++ != TEXT('/'))
2862 Если (!*CurChar)
2865   Возвращает false
2868 Если (FCString::Strnicmp(CurChar, TEXT("L10N/"), 5) == 0)
2870   Обновляет CurChar операцией -= с 1
2871   Записывает в OutL10NStart значение UE_PTRDIFF_TO_INT32(CurChar - *InPath)
2872   Записывает в OutL10NLength значение 6
2875   Обновляет CurChar операцией += с OutL10NLength
2876   Цикл с условием — while (*CurChar && *CurChar++ != TEXT('/'))
2876     Операция — ++OutL10NLength
2878   Возвращает true
2880 Иначе
2880   Если (FCString::Stricmp(CurChar, TEXT("L10N")) == 0)
2882     Обновляет CurChar операцией -= с 1
2883     Записывает в OutL10NStart значение UE_PTRDIFF_TO_INT32(CurChar - *InPath)
2884     Записывает в OutL10NLength значение 5
2886     Возвращает true
2889 Возвращает false
```

<a id="sym-1239378"></a>

## FPackageName::GetLocalizedPackagePath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2904 · function

```
FString FPackageName::GetLocalizedPackagePath(const FString & InSourcePackagePath)
```

AST · строки 2904–2908

```
2906 Объявляет — const FName LocalizedPackageName = FPackageLocalizationManager::Get().FindLocalizedPackageName(*InSourcePackagePath);
2907 Возвращает (LocalizedPackageName.IsNone()) ? InSourcePackagePath : LocalizedPackageName.ToString()
```

<a id="sym-1239379"></a>

## FPackageName::GetLocalizedPackagePath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2910 · function

```
FString FPackageName::GetLocalizedPackagePath(const FString & InSourcePackagePath,const FString & InCultureName)
```

AST · строки 2910–2914

```
2912 Объявляет — const FName LocalizedPackageName = FPackageLocalizationManager::Get().FindLocalizedPackageNameForCulture(*InSourcePackagePath, InCultureName);
2913 Возвращает (LocalizedPackageName.IsNone()) ? InSourcePackagePath : LocalizedPackageName.ToString()
```

<a id="sym-1239380"></a>

## FPackageName::GetVersePath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2916 · function

```
UE::Core::FVersePath FPackageName::GetVersePath(const FTopLevelAssetPath & AssetPath)
```

AST · строки 2916–2991

```
2919 Если (!AssetPath.IsValid() || AssetPath.GetAssetName().IsNone())
2921   Возвращает {}
2924 Объявляет — TStringBuilder<128> PackageNameBuilder;
2925 Вызывает AssetPath.GetPackageName().ToString(PackageNameBuilder)
2926 Объявляет — const FStringView PackageName = PackageNameBuilder.ToView();
2929 Объявляет — bool bHadClassesPrefix = false;
2930 Объявляет — const FStringView MountPointName = FPathViews::GetMountPointNameFromPath(PackageName, &bHadClassesPrefix);
2931 Если (MountPointName.IsEmpty() || bHadClassesPrefix)
2933   Возвращает {}
2937 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(MountPointName);
2938 Если (!Plugin)
2940   Возвращает {}
2944 Объявляет — const FString& PluginVersePath = Plugin->GetVersePath();
2945 Если (PluginVersePath.IsEmpty())
2947   Возвращает {}
2950 Объявляет — FStringView RelativePath = PackageName.RightChop(MountPointName.Len() + 1);
2953 Объявляет — int32 IndexOfLastSlash = INDEX_NONE;
2954 Если (RelativePath.FindLastChar(TEXT('/'), IndexOfLastSlash))
2956   Если (!ensureMsgf(IndexOfLastSlash != RelativePath.Len() - 1, TEXT("Top level asset path '%s' missing leaf name."), *PackageNameBuilder))
2958     Возвращает {}
2961   Вызывает RelativePath.LeftInline(IndexOfLastSlash)
2963 Если (!ensureMsgf(IndexOfLastSlash != INDEX_NONE, TEXT("Top level asset path '%s' should have at least two forward slashes."), *PackageNameBuilder))
2965   Возвращает {}
2968 Объявляет — TStringBuilder<128> AssetNameBuilder;
2969 Вызывает AssetPath.GetAssetName().ToString(AssetNameBuilder)
2971 Объявляет — FString VerseModule = FPaths::Combine(PluginVersePath, RelativePath, AssetNameBuilder);
2973 Объявляет — UE::Core::FVersePath Result;
2974 Ветка препроцессора — #if NO_LOGGING
2975   Вызывает UE::Core::FVersePath::TryMake(Result, MoveTemp(VerseModule))
2976   Ветка препроцессора — #else
2977     Если (!UE::Core::FVersePath::TryMake(Result, VerseModule))
2979       Объявляет — static thread_local TSet<FString> AlreadyLogged;
2981       Объявляет — bool bAlreadyInSet = false;
2982       Вызывает AlreadyLogged.Add(VerseModule, &bAlreadyInSet)
2983       Если (!bAlreadyInSet)
2985         Вызывает UE_LOGF(LogCore, Display, "Unable to make a VersePath for object '%ls' with path '%ls'", *AssetPath.ToString(), *VerseModule)
2990 Возвращает Result
```

<a id="sym-1239381"></a>

## FPackageName::LongPackagePathToVersePath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 2993 · function

```
UE::Core::FVersePath FPackageName::LongPackagePathToVersePath(FStringView LongPackagePath)
```

AST · строки 2993–3022

```
2996 Объявляет — bool bHadClassesPrefix = false;
2997 Объявляет — const FStringView MountPointName = FPathViews::GetMountPointNameFromPath(LongPackagePath, &bHadClassesPrefix);
2998 Если (MountPointName.IsEmpty() || bHadClassesPrefix)
3000   Возвращает {}
3004 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(MountPointName);
3005 Если (!Plugin)
3007   Возвращает {}
3011 Объявляет — const FString& PluginVersePath = Plugin->GetVersePath();
3012 Если (PluginVersePath.IsEmpty())
3014   Возвращает {}
3018 Объявляет — const int32 CharCount = MountPointName.Len() + 1;
3019 Объявляет — UE::Core::FVersePath Result;
3020 Вызывает UE::Core::FVersePath::TryMake(Result, LongPackagePath.Len() == CharCount ? PluginVersePath : FPaths::Combine(PluginVersePath, LongPackagePath.RightChop(CharCount)))
3021 Возвращает Result
```

<a id="sym-1239382"></a>

## FPackageName::GetAssetPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3024 · function

```
const FString & FPackageName::GetAssetPackageExtension()
```

Границы Ctags · строки 3024–3028

```
3026 Объявляет — static FString AssetPackageExtension(LexToString(EPackageExtension::Asset));
3027 Возвращает AssetPackageExtension
```

<a id="sym-1239383"></a>

## FPackageName::GetMapPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3030 · function

```
const FString & FPackageName::GetMapPackageExtension()
```

Границы Ctags · строки 3030–3034

```
3032 Объявляет — static FString MapPackageExtension(LexToString(EPackageExtension::Map));
3033 Возвращает MapPackageExtension
```

<a id="sym-1239384"></a>

## FPackageName::GetTextAssetPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3036 · function

```
const FString & FPackageName::GetTextAssetPackageExtension()
```

Границы Ctags · строки 3036–3040

```
3038 Объявляет — static FString TextAssetPackageExtension(LexToString(EPackageExtension::TextAsset));
3039 Возвращает TextAssetPackageExtension
```

<a id="sym-1239385"></a>

## FPackageName::GetTextMapPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3042 · function

```
const FString & FPackageName::GetTextMapPackageExtension()
```

Границы Ctags · строки 3042–3046

```
3044 Объявляет — static FString TextMapPackageExtension(LexToString(EPackageExtension::TextMap));
3045 Возвращает TextMapPackageExtension
```

<a id="sym-1239386"></a>

## FPackageName::IsTextPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3048 · function

```
bool FPackageName::IsTextPackageExtension(const TCHAR * Ext)
```

AST · строки 3048–3051

```
3050 Возвращает IsTextAssetPackageExtension(Ext) || IsTextMapPackageExtension(Ext)
```

<a id="sym-1239387"></a>

## FPackageName::IsTextPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3053 · function

```
bool FPackageName::IsTextPackageExtension(EPackageExtension Extension)
```

AST · строки 3053–3056

```
3055 Возвращает Extension == EPackageExtension::TextAsset || Extension == EPackageExtension::TextMap
```

<a id="sym-1239388"></a>

## FPackageName::IsTextAssetPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3058 · function

```
bool FPackageName::IsTextAssetPackageExtension(const TCHAR * Ext)
```

AST · строки 3058–3069

```
3060 Объявляет — FStringView TextAssetPackageExtension(LexToString(EPackageExtension::TextAsset));
3061 Если (*Ext != TEXT('.') && *Ext != TEXT('\0'))
3063   Возвращает (TextAssetPackageExtension.RightChop(1) == Ext)
3065 Иначе
3067   Возвращает (TextAssetPackageExtension == Ext)
```

<a id="sym-1239389"></a>

## FPackageName::IsTextMapPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3071 · function

```
bool FPackageName::IsTextMapPackageExtension(const TCHAR * Ext)
```

AST · строки 3071–3082

```
3073 Объявляет — FStringView TextMapPackageExtension(LexToString(EPackageExtension::TextMap));
3074 Если (*Ext != TEXT('.') && *Ext != TEXT('\0'))
3076   Возвращает (TextMapPackageExtension.RightChop(1) == Ext)
3078 Иначе
3080   Возвращает (TextMapPackageExtension == Ext)
```

<a id="sym-1239390"></a>

## FPackageName::IsPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3084 · function

```
bool FPackageName::IsPackageExtension(const TCHAR * Ext)
```

AST · строки 3084–3087

```
3086 Возвращает IsAssetPackageExtension(Ext) || IsMapPackageExtension(Ext)
```

<a id="sym-1239391"></a>

## FPackageName::IsPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3089 · function

```
bool FPackageName::IsPackageExtension(EPackageExtension Extension)
```

AST · строки 3089–3092

```
3091 Возвращает Extension == EPackageExtension::Asset || Extension == EPackageExtension::Map
```

<a id="sym-1239392"></a>

## FPackageName::IsAssetPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3094 · function

```
bool FPackageName::IsAssetPackageExtension(const TCHAR * Ext)
```

AST · строки 3094–3105

```
3096 Объявляет — FStringView AssetPackageExtension(LexToString(EPackageExtension::Asset));
3097 Если (*Ext != TEXT('.'))
3099   Возвращает (AssetPackageExtension.RightChop(1) == Ext)
3101 Иначе
3103   Возвращает (AssetPackageExtension == Ext)
```

<a id="sym-1239393"></a>

## FPackageName::IsMapPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3107 · function

```
bool FPackageName::IsMapPackageExtension(const TCHAR * Ext)
```

AST · строки 3107–3118

```
3109 Объявляет — FStringView MapPackageExtension(LexToString(EPackageExtension::Map));
3110 Если (*Ext != TEXT('.'))
3112   Возвращает (MapPackageExtension.RightChop(1) == Ext)
3114 Иначе
3116   Возвращает (MapPackageExtension == Ext)
```

<a id="sym-1239394"></a>

## FPackageName::IsVerseExtension

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3120 · function

```
bool FPackageName::IsVerseExtension(const TCHAR * Ext)
```

AST · строки 3120–3132

```
3122 Объявляет — FStringView VerseExtension = TEXTVIEW(".verse");
3123 Объявляет — FStringView VModuleExtension = TEXTVIEW(".vmodule");
3124 Если (*Ext != TEXT('.'))
3126   Возвращает (VerseExtension.RightChop(1) == Ext) || (VModuleExtension.RightChop(1) == Ext)
3128 Иначе
3130   Возвращает (VerseExtension == Ext) || (VModuleExtension == Ext)
```

<a id="sym-1239395"></a>

## FPackageName::GetGeneratedPackageSubPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3134 · function

```
const TCHAR * FPackageName::GetGeneratedPackageSubPath()
```

Возвращает результат TEXT с аргументами "_Generated_". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3134–3137

```
3136 Возвращает TEXT("_Generated_")
```

<a id="sym-1239396"></a>

## FPackageName::IsUnderGeneratedPackageSubPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3139 · function

```
bool FPackageName::IsUnderGeneratedPackageSubPath(FStringView FileOrLongPackagePath)
```

AST · строки 3139–3159

```
3141 Объявляет — FStringView GeneratedSubDir(GetGeneratedPackageSubPath());
3142 Объявляет — int32 Index = FileOrLongPackagePath.Find(GeneratedSubDir, ESearchCase::IgnoreCase);
3143 Если (Index < 0)
3145   Возвращает false
3147 Если (Index == 0 || !FPathViews::IsSeparator(FileOrLongPackagePath[Index - 1]))
3150   Возвращает false
3152 Если (Index + GeneratedSubDir.Len() < FileOrLongPackagePath.Len() && !FPathViews::IsSeparator(FileOrLongPackagePath[Index + GeneratedSubDir.Len()]))
3156   Возвращает false
3158 Возвращает true
```

<a id="sym-1239397"></a>

## FPackageName::FindPackagesInDirectory

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3162 · function

```
bool FPackageName::FindPackagesInDirectory(TArray<FString> & OutPackages,const FString & RootDir)
```

AST · строки 3162–3172

```
3165 Объявляет — const int32 PreviousPackagesCount = OutPackages.Num();
3166 Вызывает IteratePackagesInDirectory(RootDir, [&OutPackages](const TCHAR* PackageFilename) -> bool { OutPackages.Add(PackageFilename); return true; })
3171 Возвращает OutPackages.Num() > PreviousPackagesCount
```

<a id="sym-1239398"></a>

## FPackageName::FindPackagesInDirectory::__anonfcec017f0a02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3167 · function

```
bool FPackageName::FindPackagesInDirectory::__anonfcec017f0a02(const TCHAR* PackageFilename)
```

Лямбда AST · строки 3167–3170

```
3166 Захват лямбды — [&OutPackages]
3168 Вызывает OutPackages.Add(PackageFilename)
3169 Возвращает true
```

<a id="sym-1239399"></a>

## FPackageName::FindPackagesInDirectories

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3174 · function

```
bool FPackageName::FindPackagesInDirectories(TArray<FString> & OutPackages,const TArrayView<const FString> & RootDirs)
```

AST · строки 3174–3193

```
3176 Объявляет — TSet<FString> Packages;
3177 Объявляет — TArray<FString> DirPackages;
3178 Перебор — for (const FString& RootDir : RootDirs)
3180   Вызывает DirPackages.Reset()
3181   Вызывает FindPackagesInDirectory(DirPackages, RootDir)
3182   Перебор — for (FString& DirPackage : DirPackages)
3184     Вызывает Packages.Add(MoveTemp(DirPackage))
3187 Вызывает OutPackages.Reserve(Packages.Num() + OutPackages.Num())
3188 Перебор — for (FString& Package : Packages)
3190   Вызывает OutPackages.Add(MoveTemp(Package))
3192 Возвращает Packages.Num() > 0
```

<a id="sym-1239400"></a>

## FPackageName::IteratePackagesInDirectory

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3195 · function

```
void FPackageName::IteratePackagesInDirectory(const FString & RootDir,const FPackageNameVisitor & Callback)
```

AST · строки 3195–3214

```
3197 Объявляет — auto LocalCallback = [&Callback](const FPackagePath& PackagePath) -> bool { return Callback(*PackagePath.GetLocalFullPath()); };
3202 Объявляет — TStringBuilder<256> PackageNameRoot;
3203 Объявляет — TStringBuilder<256> FilePathRoot;
3204 Объявляет — TStringBuilder<256> RelRootDir;
3205 Если (TryGetMountPointForPath(RootDir, PackageNameRoot, FilePathRoot, RelRootDir))
3207   Вызывает IPackageResourceManager::Get().IteratePackagesInPath(PackageNameRoot, FilePathRoot, RelRootDir, LocalCallback)
3209 Иначе
3212   Вызывает IPackageResourceManager::Get().IteratePackagesInLocalOnlyDirectory(RootDir, LocalCallback)
```

<a id="sym-1239401"></a>

## FPackageName::IteratePackagesInDirectory::__anonfcec017f0b02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3198 · function

```
bool FPackageName::IteratePackagesInDirectory::__anonfcec017f0b02(const FPackagePath& PackagePath)
```

Лямбда AST · строки 3198–3200

```
3197 Захват лямбды — [&Callback]
3199 Возвращает Callback(*PackagePath.GetLocalFullPath())
```

<a id="sym-1239402"></a>

## FPackageName::IteratePackagesInDirectory

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3216 · function

```
void FPackageName::IteratePackagesInDirectory(const FString & RootDir,const FPackageNameStatVisitor & Callback)
```

AST · строки 3216–3235

```
3218 Объявляет — auto LocalCallback = [&Callback](const FPackagePath& PackagePath, const FFileStatData& StatData) -> bool { return Callback(*PackagePath.GetLocalFullPath(), StatData); };
3223 Объявляет — TStringBuilder<256> PackageNameRoot;
3224 Объявляет — TStringBuilder<256> FilePathRoot;
3225 Объявляет — TStringBuilder<256> RelRootDir;
3226 Если (TryGetMountPointForPath(RootDir, PackageNameRoot, FilePathRoot, RelRootDir))
3228   Вызывает IPackageResourceManager::Get().IteratePackagesStatInPath(PackageNameRoot, FilePathRoot, RelRootDir, LocalCallback)
3230 Иначе
3233   Вызывает IPackageResourceManager::Get().IteratePackagesStatInLocalOnlyDirectory(RootDir, LocalCallback)
```

<a id="sym-1239403"></a>

## FPackageName::IteratePackagesInDirectory::__anonfcec017f0c02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3219 · function

```
bool FPackageName::IteratePackagesInDirectory::__anonfcec017f0c02(const FPackagePath& PackagePath, const FFileStatData& StatData)
```

Лямбда AST · строки 3219–3221

```
3218 Захват лямбды — [&Callback]
3220 Возвращает Callback(*PackagePath.GetLocalFullPath(), StatData)
```

<a id="sym-1239404"></a>

## FPackageName::QueryRootContentPaths

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3237 · function

```
void FPackageName::QueryRootContentPaths(TArray<FString> & OutRootContentPaths,bool bIncludeReadOnlyRoots,bool bWithoutLeadingSlashes,bool bWithoutTrailingSlashes)
```

AST · строки 3237–3308

```
3239 Объявляет — using namespace UE::PackageName;
3241 Объявляет — const FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
3244 Объявляет — TArray<TRefCountPtr<FMountPoint>> ReportMountPoints;
3246 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
3247 Вызывает ReportMountPoints.Reserve(Paths.MountPoints.Num())
3248 Перебор — for (const FMountPointKeyByPtr& MountPointKey : Paths.MountPoints)
3250   Объявляет — FMountPoint* MountPoint = MountPointKey.GetMountPoint();
3251   Если (MountPoint->IsMounted())
3253     Вызывает ReportMountPoints.Emplace(MountPoint)
3258 Вызывает Algo::Sort(ReportMountPoints, [](const TRefCountPtr<FMountPoint>& A, const TRefCountPtr<FMountPoint>& B) { return A->GetMountOrder() > B->GetMountOrder(); })
3263 Вызывает OutRootContentPaths.Reserve(ReportMountPoints.Num() + (bIncludeReadOnlyRoots ? 1 : 0))
3265 Перебор — for (TRefCountPtr<FMountPoint>& MountPoint : ReportMountPoints)
3267   Если (!MountPoint->IsRemovable() && !MountPoint->IsReadOnly() && !MountPoint->IsAlias())
3269     Вызывает OutRootContentPaths.Add(MountPoint->GetRootPath())
3272 Перебор — for (TRefCountPtr<FMountPoint>& MountPoint : ReportMountPoints)
3274   Если (MountPoint->IsRemovable())
3276     Вызывает OutRootContentPaths.Add(MountPoint->GetRootPath())
3279 Если (bIncludeReadOnlyRoots)
3281   Перебор — for (TRefCountPtr<FMountPoint>& MountPoint : ReportMountPoints)
3283     Если (!MountPoint->IsRemovable() && MountPoint->IsReadOnly() && !MountPoint->IsAlias())
3285       Вызывает OutRootContentPaths.Add(MountPoint->GetRootPath())
3288   Объявляет — const FString& ExtraRoot = Paths.MemoryRootPath;
3289   Вызывает OutRootContentPaths.Add(ExtraRoot)
3293 Если (bWithoutTrailingSlashes || bWithoutLeadingSlashes)
3295   Перебор — for (FString& It : OutRootContentPaths)
3297     Если (bWithoutTrailingSlashes && It.Len() > 1 && It[It.Len() - 1] == TEXT('/'))
3299       Вызывает It.RemoveAt(It.Len() - 1, /*Count*/ 1, EAllowShrinking::No)
3302     Если (bWithoutLeadingSlashes && It.Len() > 1 && It[0] == TEXT('/'))
3304       Вызывает It.RemoveAt(0, /*Count*/ 1, EAllowShrinking::No)
```

<a id="sym-1239405"></a>

## FPackageName::QueryRootContentPaths::__anonfcec017f0d02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3259 · function

```
FPackageName::QueryRootContentPaths::__anonfcec017f0d02(const TRefCountPtr<FMountPoint>& A, const TRefCountPtr<FMountPoint>& B)
```

Лямбда AST · строки 3259–3261

```
3258 Захват лямбды — []
3260 Возвращает A->GetMountOrder() > B->GetMountOrder()
```

<a id="sym-1239406"></a>

## FPackageName::QueryMountPointLocalAbsPaths

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3310 · function

```
TArray<FString> FPackageName::QueryMountPointLocalAbsPaths()
```

AST · строки 3310–3345

```
3312 Объявляет — using namespace UE::PackageName;
3314 Объявляет — const FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
3315 Объявляет — TArray<FString> OutAbsPaths;
3317 Объявляет — TArray<TRefCountPtr<FMountPoint>> ReportMountPoints;
3319 Объявляет — UE::TReadScopeLock ScopeLock(Paths.MountLock);
3320 Вызывает ReportMountPoints.Reserve(Paths.MountPoints.Num())
3321 Перебор — for (const FMountPointKeyByPtr& MountPointKey : Paths.MountPoints)
3323   Объявляет — FMountPoint* MountPoint = MountPointKey.GetMountPoint();
3324   Если (MountPoint->IsMounted())
3326     Вызывает ReportMountPoints.Emplace(MountPoint)
3331 Вызывает Algo::Sort(ReportMountPoints, [](const TRefCountPtr<FMountPoint>& A, const TRefCountPtr<FMountPoint>& B) { return A->GetMountOrder() > B->GetMountOrder(); })
3336 Вызывает OutAbsPaths.Reserve(ReportMountPoints.Num())
3337 Перебор — for (TRefCountPtr<FMountPoint>& MountPoint : ReportMountPoints)
3339   Если (!MountPoint->IsAlias() && !MountPoint->GetContentPathAbsolute().IsEmpty())
3341     Вызывает OutAbsPaths.Add(MountPoint->GetContentPathAbsolute())
3344 Возвращает OutAbsPaths
```

<a id="sym-1239407"></a>

## FPackageName::QueryMountPointLocalAbsPaths::__anonfcec017f0e02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3332 · function

```
FPackageName::QueryMountPointLocalAbsPaths::__anonfcec017f0e02(const TRefCountPtr<FMountPoint>& A, const TRefCountPtr<FMountPoint>& B)
```

Лямбда AST · строки 3332–3334

```
3331 Захват лямбды — []
3333 Возвращает A->GetMountOrder() > B->GetMountOrder()
```

<a id="sym-1239408"></a>

## FPackageName::OnCoreUObjectInitialized

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3347 · function

```
void FPackageName::OnCoreUObjectInitialized()
```

AST · строки 3347–3350

```
3349 Вызывает FLongPackagePathsSingleton::Get().OnCoreUObjectInitialized()
```

<a id="sym-1239409"></a>

## ParseExportTextPathImpl

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3353 · function

```
bool ParseExportTextPathImpl(const T & InExportTextPath,T * OutClassName,T * OutObjectPath)
```

AST · строки 3353–3372

```
3355 Объявляет — int32 Index;
3356 Если (InExportTextPath.FindChar('\'', Index) && InExportTextPath.IsValidIndex(Index + 1) && InExportTextPath[InExportTextPath.Len() - 1] == '\'')
3358   Если (OutClassName)
3360     Записывает в *OutClassName значение InExportTextPath.Left(Index)
3363   Если (OutObjectPath)
3365     Записывает в *OutObjectPath значение InExportTextPath.Mid(Index + 1, InExportTextPath.Len() - Index - 2)
3368   Возвращает true
3371 Возвращает false
```

<a id="sym-1239410"></a>

## FPackageName::ParseExportTextPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3374 · function

```
bool FPackageName::ParseExportTextPath(const FString & InExportTextPath,FString * OutClassName,FString * OutObjectPath)
```

Возвращает результат ParseExportTextPathImpl с аргументами InExportTextPath, OutClassName, OutObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3374–3377

```
3376 Возвращает ParseExportTextPathImpl(InExportTextPath, OutClassName, OutObjectPath)
```

<a id="sym-1239411"></a>

## FPackageName::ParseExportTextPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3379 · function

```
bool FPackageName::ParseExportTextPath(FWideStringView InExportTextPath,FWideStringView * OutClassName,FWideStringView * OutObjectPath)
```

Возвращает результат ParseExportTextPathImpl с аргументами InExportTextPath, OutClassName, OutObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3379–3382

```
3381 Возвращает ParseExportTextPathImpl(InExportTextPath, OutClassName, OutObjectPath)
```

<a id="sym-1239412"></a>

## FPackageName::ParseExportTextPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3384 · function

```
bool FPackageName::ParseExportTextPath(FAnsiStringView InExportTextPath,FAnsiStringView * OutClassName,FAnsiStringView * OutObjectPath)
```

Возвращает результат ParseExportTextPathImpl с аргументами InExportTextPath, OutClassName, OutObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3384–3387

```
3386 Возвращает ParseExportTextPathImpl(InExportTextPath, OutClassName, OutObjectPath)
```

<a id="sym-1239413"></a>

## FPackageName::ParseExportTextPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3389 · function

```
bool FPackageName::ParseExportTextPath(const TCHAR * InExportTextPath,FStringView * OutClassName,FStringView * OutObjectPath)
```

AST · строки 3389–3392

```
3391 Возвращает ParseExportTextPath(FStringView(InExportTextPath), OutClassName, OutObjectPath)
```

<a id="sym-1239414"></a>

## ExportTextPathToObjectPathImpl

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3395 · function

```
T ExportTextPathToObjectPathImpl(const T & InExportTextPath)
```

AST · строки 3395–3405

```
3397 Объявляет — T ObjectPath;
3398 Если (FPackageName::ParseExportTextPath(InExportTextPath, nullptr, &ObjectPath))
3400   Возвращает ObjectPath
3404 Возвращает InExportTextPath
```

<a id="sym-1239415"></a>

## FPackageName::ExportTextPathToObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3407 · function

```
FWideStringView FPackageName::ExportTextPathToObjectPath(FWideStringView InExportTextPath)
```

Возвращает результат ExportTextPathToObjectPathImpl с аргументами InExportTextPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3407–3410

```
3409 Возвращает ExportTextPathToObjectPathImpl(InExportTextPath)
```

<a id="sym-1239416"></a>

## FPackageName::ExportTextPathToObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3412 · function

```
FAnsiStringView FPackageName::ExportTextPathToObjectPath(FAnsiStringView InExportTextPath)
```

Возвращает результат ExportTextPathToObjectPathImpl с аргументами InExportTextPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3412–3415

```
3414 Возвращает ExportTextPathToObjectPathImpl(InExportTextPath)
```

<a id="sym-1239417"></a>

## FPackageName::ExportTextPathToObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3417 · function

```
FString FPackageName::ExportTextPathToObjectPath(const FString & InExportTextPath)
```

Возвращает результат ExportTextPathToObjectPathImpl с аргументами InExportTextPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3417–3420

```
3419 Возвращает ExportTextPathToObjectPathImpl(InExportTextPath)
```

<a id="sym-1239418"></a>

## FPackageName::ExportTextPathToObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3422 · function

```
FString FPackageName::ExportTextPathToObjectPath(const TCHAR * InExportTextPath)
```

AST · строки 3422–3425

```
3424 Возвращает ExportTextPathToObjectPath(FString(InExportTextPath))
```

<a id="sym-1239419"></a>

## FPackageName::SplitPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3427 · function

```
void FPackageName::SplitPackageName(FStringView InPackageName,FStringView * OutPackageRoot,FStringView * OutPackagePath,FStringView * OutPackageLeafName,EPathFormatFlags Flags)
```

AST · строки 3427–3502

```
3430 Объявляет — auto SetOutput = [OutPackageRoot, OutPackagePath, OutPackageLeafName] (FStringView InPackageRoot, FStringView InPackagePath, FStringView InPackageLeafName) { if (OutPackageRoot) { *OutPackageRoot = InPackageRoot; } if (OutPackagePath) { *OutPackagePath = InPackagePath; } if (OutPackageLeafName) { *OutPackageLeafName = InPackageLeafName; } };
3447 Если (!InPackageName.StartsWith(TEXT("/")))
3449   Вызывает SetOutput(FStringView(), FStringView(), FStringView())
3450   Завершает вызов без значения
3453 Объявляет — int32 SecondSlashIndex;
3454 Если (!InPackageName.RightChop(1).FindChar('/', SecondSlashIndex))
3456   Вызывает SetOutput(FStringView(), FStringView(), FStringView())
3457   Завершает вызов без значения
3459 Вызывает check(SecondSlashIndex != INDEX_NONE)
3461 Обновляет SecondSlashIndex операцией += с 1
3463 Объявляет — FStringView PackageRoot(InPackageName.Left(SecondSlashIndex + 1));
3464 Объявляет — FStringView RemainingPath = InPackageName.RightChop(SecondSlashIndex + 1);
3465 Объявляет — FStringView PackagePath;
3466 Объявляет — FStringView PackageNameLeaf;
3471 Объявляет — int32 LastSlashIndex;
3472 Если (!RemainingPath.FindLastChar('/', LastSlashIndex))
3475   Записывает в PackageNameLeaf значение RemainingPath
3477 Иначе
3479   Если (LastSlashIndex == RemainingPath.Len() - 1)
3482     Записывает в PackagePath значение RemainingPath
3484   Иначе
3487     Записывает в PackagePath значение RemainingPath.Left(LastSlashIndex + 1)
3488     Записывает в PackageNameLeaf значение RemainingPath.RightChop(LastSlashIndex + 1)
3493 Если (!EnumHasAnyFlags(Flags, EPathFormatFlags::MountPointLeadingSlash))
3495   Вызывает PackageRoot.RightChopInline(1)
3497 Если (!EnumHasAnyFlags(Flags, EPathFormatFlags::MountPointTrailingSlash))
3499   Вызывает PackageRoot.LeftChopInline(1)
3501 Вызывает SetOutput(PackageRoot, PackagePath, PackageNameLeaf)
```

<a id="sym-1239420"></a>

## FPackageName::SplitPackageName::__anonfcec017f0f02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3432 · function

```
FPackageName::SplitPackageName::__anonfcec017f0f02(FStringView InPackageRoot, FStringView InPackagePath, FStringView InPackageLeafName)
```

Лямбда AST · строки 3432–3445

```
3430 Захват лямбды — [OutPackageRoot, OutPackagePath, OutPackageLeafName]
3433 Если (OutPackageRoot)
3435   Записывает в *OutPackageRoot значение InPackageRoot
3437 Если (OutPackagePath)
3439   Записывает в *OutPackagePath значение InPackagePath
3441 Если (OutPackageLeafName)
3443   Записывает в *OutPackageLeafName значение InPackageLeafName
```

<a id="sym-1239421"></a>

## FPackageName::SplitPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3504 · function

```
void FPackageName::SplitPackageName(const FString & InLongPackageName,FString * OutPackageRoot,FString * OutPackagePath,FString * OutPackageLeafName,EPathFormatFlags Flags)
```

AST · строки 3504–3523

```
3507 Объявляет — FStringView PackageRoot;
3508 Объявляет — FStringView PackagePath;
3509 Объявляет — FStringView PackageLeafName;
3510 Вызывает SplitPackageName(InLongPackageName, &PackageRoot, &PackagePath, &PackageLeafName, Flags)
3511 Если (OutPackageRoot)
3513   Записывает в *OutPackageRoot значение PackageRoot
3515 Если (OutPackagePath)
3517   Записывает в *OutPackagePath значение PackagePath
3519 Если (OutPackageLeafName)
3521   Записывает в *OutPackageLeafName значение PackageLeafName
```

<a id="sym-1239422"></a>

## FPackageName::SplitLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3525 · function

```
bool FPackageName::SplitLongPackageName(const FString & InLongPackageName,FString & OutPackageRoot,FString & OutPackagePath,FString & OutPackageName,const bool bStripRootLeadingSlash)
```

AST · строки 3525–3539

```
3528 Если (!IsValidPath(InLongPackageName))
3530   Вызывает OutPackageRoot.Reset()
3531   Вызывает OutPackagePath.Reset()
3532   Вызывает OutPackageName.Reset()
3533   Возвращает false
3536 Вызывает SplitPackageName(InLongPackageName, &OutPackageRoot, &OutPackagePath, &OutPackageName, bStripRootLeadingSlash ? EPathFormatFlags::MountPointTrailingSlash : EPathFormatFlags::MountPointSlashes)
3538 Возвращает true
```

<a id="sym-1239423"></a>

## FPackageName::SplitPackageNameRoot

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3541 · function

```
FString FPackageName::SplitPackageNameRoot(FName InPackageName,FString * OutRelativePath,EPathFormatFlags Flags)
```

AST · строки 3541–3554

```
3543 Объявляет — TStringBuilder<FName::StringBufferSize> PackageNameStr(InPlace, InPackageName);
3544 Объявляет — FStringView PackageName(PackageNameStr);
3546 Объявляет — FStringView RelativePath;
3547 Объявляет — FStringView Root = SplitPackageNameRoot(PackageName, &RelativePath, Flags);
3549 Если (OutRelativePath)
3551   Записывает в *OutRelativePath значение FString(RelativePath)
3553 Возвращает FString(Root)
```

<a id="sym-1239424"></a>

## FPackageName::SplitPackageNameRoot

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3556 · function

```
FStringView FPackageName::SplitPackageNameRoot(FStringView InPackageName,FStringView * OutRelativePath,EPathFormatFlags Flags)
```

AST · строки 3556–3604

```
3559 Если (!InPackageName.StartsWith(TEXT("/")))
3561   Если (OutRelativePath)
3563     Записывает в *OutRelativePath значение InPackageName
3565   Возвращает FStringView()
3568 Объявляет — int32 SecondSlashIndex;
3569 Если (!InPackageName.RightChop(1).FindChar('/', SecondSlashIndex))
3571   Если (OutRelativePath)
3573     Записывает в *OutRelativePath значение FStringView()
3575   Объявляет — FStringView PackageRoot = InPackageName;
3577   Если (!EnumHasAnyFlags(Flags, EPathFormatFlags::MountPointLeadingSlash))
3579     Вызывает PackageRoot.RightChopInline(1)
3582   Возвращает PackageRoot
3584 Вызывает check(SecondSlashIndex != INDEX_NONE)
3586 Обновляет SecondSlashIndex операцией += с 1
3588 Если (OutRelativePath)
3590   Записывает в *OutRelativePath значение InPackageName.RightChop(SecondSlashIndex + 1)
3593 Объявляет — FStringView PackageRoot = InPackageName.Left(SecondSlashIndex + 1);
3595 Если (!EnumHasAnyFlags(Flags, EPathFormatFlags::MountPointLeadingSlash))
3597   Вызывает PackageRoot.RightChopInline(1)
3599 Если (!EnumHasAnyFlags(Flags, EPathFormatFlags::MountPointTrailingSlash))
3601   Вызывает PackageRoot.LeftChopInline(1)
3603 Возвращает PackageRoot
```

<a id="sym-1239425"></a>

## ObjectPathToPackageNameImpl

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3608 · function

```
T ObjectPathToPackageNameImpl(const T & InObjectPath)
```

AST · строки 3608–3619

```
3611 Объявляет — int32 ObjectDelimiterIdx;
3612 Если (InObjectPath.FindChar('.', ObjectDelimiterIdx))
3614   Возвращает InObjectPath.Mid(0, ObjectDelimiterIdx)
3618 Возвращает InObjectPath
```

<a id="sym-1239426"></a>

## FPackageName::ObjectPathToPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3621 · function

```
FWideStringView FPackageName::ObjectPathToPackageName(FWideStringView InObjectPath)
```

Возвращает результат ObjectPathToPackageNameImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3621–3624

```
3623 Возвращает ObjectPathToPackageNameImpl(InObjectPath)
```

<a id="sym-1239427"></a>

## FPackageName::ObjectPathToPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3626 · function

```
FAnsiStringView FPackageName::ObjectPathToPackageName(FAnsiStringView InObjectPath)
```

Возвращает результат ObjectPathToPackageNameImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3626–3629

```
3628 Возвращает ObjectPathToPackageNameImpl(InObjectPath)
```

<a id="sym-1239428"></a>

## FPackageName::ObjectPathToPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3631 · function

```
FString FPackageName::ObjectPathToPackageName(const FString & InObjectPath)
```

Возвращает результат ObjectPathToPackageNameImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3631–3634

```
3633 Возвращает ObjectPathToPackageNameImpl(InObjectPath)
```

<a id="sym-1239429"></a>

## ObjectPathToPathWithinPackageImpl

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3637 · function

```
T ObjectPathToPathWithinPackageImpl(const T & InObjectPath)
```

AST · строки 3637–3648

```
3640 Объявляет — int32 ObjectDelimiterIdx;
3641 Если (InObjectPath.FindChar('.', ObjectDelimiterIdx))
3643   Возвращает InObjectPath.Mid(ObjectDelimiterIdx + 1)
3647 Возвращает T()
```

<a id="sym-1239430"></a>

## FPackageName::ObjectPathToPathWithinPackage

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3650 · function

```
FWideStringView FPackageName::ObjectPathToPathWithinPackage(FWideStringView InObjectPath)
```

Возвращает результат ObjectPathToPathWithinPackageImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3650–3653

```
3652 Возвращает ObjectPathToPathWithinPackageImpl(InObjectPath)
```

<a id="sym-1239431"></a>

## FPackageName::ObjectPathToPathWithinPackage

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3655 · function

```
FAnsiStringView FPackageName::ObjectPathToPathWithinPackage(FAnsiStringView InObjectPath)
```

Возвращает результат ObjectPathToPathWithinPackageImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3655–3658

```
3657 Возвращает ObjectPathToPathWithinPackageImpl(InObjectPath)
```

<a id="sym-1239432"></a>

## FPackageName::ObjectPathToPathWithinPackage

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3660 · function

```
FString FPackageName::ObjectPathToPathWithinPackage(const FString & InObjectPath)
```

Возвращает результат ObjectPathToPathWithinPackageImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3660–3663

```
3662 Возвращает ObjectPathToPathWithinPackageImpl(InObjectPath)
```

<a id="sym-1239433"></a>

## ObjectPathToOuterPathImpl

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3666 · function

```
T ObjectPathToOuterPathImpl(const T & InObjectPath)
```

AST · строки 3666–3681

```
3668 Объявляет — auto* LeafObjectDelimeterPtr = Algo::FindLastByPredicate(InObjectPath, [](auto Ch) { return Ch == ':' || Ch == '.'; });
3673 Если (LeafObjectDelimeterPtr)
3675   Объявляет — int32 LeafObjectDelimeterIdx = UE_PTRDIFF_TO_INT32(LeafObjectDelimeterPtr - GetData(InObjectPath));
3676   Возвращает InObjectPath.Left(LeafObjectDelimeterIdx)
3680 Возвращает T()
```

<a id="sym-1239434"></a>

## ObjectPathToOuterPathImpl::__anonfcec017f1002

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3669 · function

```
ObjectPathToOuterPathImpl::__anonfcec017f1002(auto Ch)
```

Лямбда AST · строки 3669–3671

```
3668 Захват лямбды — []
3670 Возвращает Ch == ':' || Ch == '.'
```

<a id="sym-1239435"></a>

## FPackageName::ObjectPathToOuterPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3683 · function

```
FString FPackageName::ObjectPathToOuterPath(const FString & InObjectPath)
```

Возвращает результат ObjectPathToOuterPathImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3683–3686

```
3685 Возвращает ObjectPathToOuterPathImpl(InObjectPath)
```

<a id="sym-1239436"></a>

## FPackageName::ObjectPathToOuterPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3688 · function

```
FAnsiStringView FPackageName::ObjectPathToOuterPath(FAnsiStringView InObjectPath)
```

Возвращает результат ObjectPathToOuterPathImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3688–3691

```
3690 Возвращает ObjectPathToOuterPathImpl(InObjectPath)
```

<a id="sym-1239437"></a>

## FPackageName::ObjectPathToOuterPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3693 · function

```
FWideStringView FPackageName::ObjectPathToOuterPath(FWideStringView InObjectPath)
```

Возвращает результат ObjectPathToOuterPathImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3693–3696

```
3695 Возвращает ObjectPathToOuterPathImpl(InObjectPath)
```

<a id="sym-1239438"></a>

## ObjectPathToSubObjectPathImpl

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3699 · function

```
T ObjectPathToSubObjectPathImpl(const T & InObjectPath)
```

AST · строки 3699–3717

```
3702 Объявляет — int32 SubObjectDelimiterIdx;
3703 Если (InObjectPath.FindChar(':', SubObjectDelimiterIdx))
3705   Возвращает InObjectPath.Mid(SubObjectDelimiterIdx + 1)
3709 Объявляет — int32 ObjectDelimiterIdx;
3710 Если (InObjectPath.FindChar('.', ObjectDelimiterIdx))
3712   Возвращает InObjectPath.Mid(ObjectDelimiterIdx + 1)
3716 Возвращает InObjectPath
```

<a id="sym-1239439"></a>

## FPackageName::ObjectPathToSubObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3719 · function

```
FWideStringView FPackageName::ObjectPathToSubObjectPath(FWideStringView InObjectPath)
```

Возвращает результат ObjectPathToSubObjectPathImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3719–3722

```
3721 Возвращает ObjectPathToSubObjectPathImpl(InObjectPath)
```

<a id="sym-1239440"></a>

## FPackageName::ObjectPathToSubObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3724 · function

```
FAnsiStringView FPackageName::ObjectPathToSubObjectPath(FAnsiStringView InObjectPath)
```

Возвращает результат ObjectPathToSubObjectPathImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3724–3727

```
3726 Возвращает ObjectPathToSubObjectPathImpl(InObjectPath)
```

<a id="sym-1239441"></a>

## FPackageName::ObjectPathToSubObjectPath

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3729 · function

```
FString FPackageName::ObjectPathToSubObjectPath(const FString & InObjectPath)
```

Возвращает результат ObjectPathToSubObjectPathImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3729–3732

```
3731 Возвращает ObjectPathToSubObjectPathImpl(InObjectPath)
```

<a id="sym-1239442"></a>

## ObjectPathToObjectNameImpl

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3735 · function

```
T ObjectPathToObjectNameImpl(const T & InObjectPath)
```

AST · строки 3735–3750

```
3737 Объявляет — auto* LeafObjectDelimeterPtr = Algo::FindLastByPredicate(InObjectPath, [](auto Ch) { return Ch == ':' || Ch == '.'; });
3742 Если (LeafObjectDelimeterPtr)
3744   Объявляет — int32 LeafObjectDelimeterIdx = UE_PTRDIFF_TO_INT32(LeafObjectDelimeterPtr - GetData(InObjectPath));
3745   Возвращает InObjectPath.Mid(LeafObjectDelimeterIdx + 1)
3749 Возвращает InObjectPath
```

<a id="sym-1239443"></a>

## ObjectPathToObjectNameImpl::__anonfcec017f1102

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3738 · function

```
ObjectPathToObjectNameImpl::__anonfcec017f1102(auto Ch)
```

Лямбда AST · строки 3738–3740

```
3737 Захват лямбды — []
3739 Возвращает Ch == ':' || Ch == '.'
```

<a id="sym-1239444"></a>

## FPackageName::ObjectPathToObjectName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3752 · function

```
FString FPackageName::ObjectPathToObjectName(const FString & InObjectPath)
```

Возвращает результат ObjectPathToObjectNameImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3752–3755

```
3754 Возвращает ObjectPathToObjectNameImpl(InObjectPath)
```

<a id="sym-1239445"></a>

## FPackageName::ObjectPathToObjectName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3757 · function

```
FAnsiStringView FPackageName::ObjectPathToObjectName(FAnsiStringView InObjectPath)
```

Возвращает результат ObjectPathToObjectNameImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3757–3760

```
3759 Возвращает ObjectPathToObjectNameImpl(InObjectPath)
```

<a id="sym-1239446"></a>

## FPackageName::ObjectPathToObjectName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3762 · function

```
FWideStringView FPackageName::ObjectPathToObjectName(FWideStringView InObjectPath)
```

Возвращает результат ObjectPathToObjectNameImpl с аргументами InObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3762–3765

```
3764 Возвращает ObjectPathToObjectNameImpl(InObjectPath)
```

<a id="sym-1239447"></a>

## ObjectPathSplitFirstNameImpl

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3768 · function

```
void ObjectPathSplitFirstNameImpl(TStringView<CharType> Text,TStringView<CharType> & OutFirst,TStringView<CharType> & OutRemainder)
```

AST · строки 3768–3780

```
3771 Объявляет — int32 DelimiterIndex = UE::String::FindFirstOfAnyChar(Text, { CharType(':'), CharType('.') });
3772 Если (DelimiterIndex < 0)
3774   Записывает в OutFirst значение Text
3775   Вызывает OutRemainder.Reset()
3776   Завершает вызов без значения
3778 Записывает в OutFirst значение Text.Left(DelimiterIndex)
3779 Записывает в OutRemainder значение Text.RightChop(DelimiterIndex + 1)
```

<a id="sym-1239448"></a>

## FPackageName::ObjectPathSplitFirstName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3782 · function

```
void FPackageName::ObjectPathSplitFirstName(FWideStringView Text,FWideStringView & OutFirst,FWideStringView & OutRemainder)
```

Передаёт управление ObjectPathSplitFirstNameImpl с аргументами Text, OutFirst, OutRemainder. Сам вызов записан как отдельная инструкция.

AST · строки 3782–3786

```
3785 Вызывает ObjectPathSplitFirstNameImpl(Text, OutFirst, OutRemainder)
```

<a id="sym-1239449"></a>

## FPackageName::ObjectPathSplitFirstName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3788 · function

```
void FPackageName::ObjectPathSplitFirstName(FAnsiStringView Text,FAnsiStringView & OutFirst,FAnsiStringView & OutRemainder)
```

Передаёт управление ObjectPathSplitFirstNameImpl с аргументами Text, OutFirst, OutRemainder. Сам вызов записан как отдельная инструкция.

AST · строки 3788–3791

```
3790 Вызывает ObjectPathSplitFirstNameImpl(Text, OutFirst, OutRemainder)
```

<a id="sym-1239450"></a>

## FPackageName::ObjectPathAppend

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3793 · function

```
void FPackageName::ObjectPathAppend(FStringBuilderBase & ObjectPath,FStringView NextName)
```

AST · строки 3793–3845

```
3795 Если (ObjectPath.Len() == 0)
3797   Операция — ObjectPath << NextName
3798   Завершает вызов без значения
3800 Если (NextName.IsEmpty())
3802   Завершает вызов без значения
3804 Если (NextName[0] == '/')
3806   Вызывает ObjectPath.Reset()
3807   Операция — ObjectPath << NextName
3808   Завершает вызов без значения
3811 Объявляет — int32 NumObjectDelimiters = 0;
3813 Объявляет — int32 LastSlash;
3814 Объявляет — FStringView ObjectPathView(ObjectPath);
3815 Вызывает ObjectPathView.FindLastChar('/', LastSlash)
3816 Если (LastSlash == INDEX_NONE)
3819   Записывает в NumObjectDelimiters значение 2
3821 Иначе
3823   Вызывает ObjectPathView.RightChopInline(LastSlash + 1)
3824   Цикл — for (NumObjectDelimiters = 0; NumObjectDelimiters < 2; // Stop counting after the second delimiter since behavior no longer changes ++NumObjectDelimiters)
3828     Объявляет — int32 NextDelimiter = UE::String::FindFirstOfAnyChar(ObjectPathView, { TCHAR('.'), TCHAR(':') });
3829     Если (NextDelimiter == INDEX_NONE)
3831       Выходит из ближайшего цикла или switch — break;
3833     Вызывает ObjectPathView.RightChopInline(NextDelimiter + 1)
3838 Вызывает UE::String::ParseTokensMultiple(NextName, { TCHAR(':'), TCHAR('.') }, [&ObjectPath, &NumObjectDelimiters](FStringView NextSingleName) { TCHAR Delimiter = NumObjectDelimiters++ == 1 ? ':' : '.'; ObjectPath << Delimiter << NextSingleName; }, UE::String::EParseTokensOptions::SkipEmpty)
```

<a id="sym-1239451"></a>

## FPackageName::ObjectPathAppend::__anonfcec017f1202

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3840 · function

```
FPackageName::ObjectPathAppend::__anonfcec017f1202(FStringView NextSingleName)
```

Лямбда AST · строки 3840–3843

```
3839 Захват лямбды — [&ObjectPath, &NumObjectDelimiters]
3841 Объявляет — TCHAR Delimiter = NumObjectDelimiters++ == 1 ? ':' : '.';
3842 Операция — ObjectPath << Delimiter << NextSingleName
```

<a id="sym-1239452"></a>

## FPackageName::ObjectPathCombine

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3847 · function

```
FString FPackageName::ObjectPathCombine(FStringView ObjectPath,FStringView NextName)
```

AST · строки 3847–3852

```
3849 Объявляет — TStringBuilder<256> Base(InPlace, ObjectPath);
3850 Вызывает ObjectPathAppend(Base, NextName)
3851 Возвращает FString(Base)
```

<a id="sym-1239453"></a>

## FPackageName::IsVersePackage

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3854 · function

```
bool FPackageName::IsVersePackage(FStringView InPackageName)
```

AST · строки 3854–3857

```
3856 Возвращает InPackageName.Contains(FLongPackagePathsSingleton::Get().VerseSubPath)
```

<a id="sym-1239454"></a>

## FPackageName::IsScriptPackage

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3859 · function

```
bool FPackageName::IsScriptPackage(FStringView InPackageName)
```

AST · строки 3859–3862

```
3861 Возвращает FPathViews::IsParentPathOf(FLongPackagePathsSingleton::Get().ScriptRootPath, InPackageName)
```

<a id="sym-1239455"></a>

## FPackageName::IsMemoryPackage

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3864 · function

```
bool FPackageName::IsMemoryPackage(FStringView InPackageName)
```

AST · строки 3864–3867

```
3866 Возвращает FPathViews::IsParentPathOf(FLongPackagePathsSingleton::Get().MemoryRootPath, InPackageName)
```

<a id="sym-1239456"></a>

## FPackageName::IsTempPackage

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3869 · function

```
bool FPackageName::IsTempPackage(FStringView InPackageName)
```

AST · строки 3869–3872

```
3871 Возвращает FPathViews::IsParentPathOf(FLongPackagePathsSingleton::Get().TempRootPath, InPackageName)
```

<a id="sym-1239457"></a>

## FPackageName::IsInEngineTransientPackages

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3874 · function

```
bool FPackageName::IsInEngineTransientPackages(FStringView InPackageName)
```

AST · строки 3874–3879

```
3876 Объявляет — constexpr FStringView EngineTransientPrefix(TEXTVIEW("/Engine/Transient"));
3877 Возвращает InPackageName.StartsWith(EngineTransientPrefix, ESearchCase::IgnoreCase) && (InPackageName.Len() == EngineTransientPrefix.Len() || InPackageName[EngineTransientPrefix.Len()] == '/')
```

<a id="sym-1239458"></a>

## FPackageName::IsLocalizedPackage

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3881 · function

```
bool FPackageName::IsLocalizedPackage(FStringView InPackageName)
```

AST · строки 3881–3910

```
3884 Если (InPackageName.Len() < 7)
3886   Возвращает false
3889 Объявляет — const TCHAR* CurChar = InPackageName.GetData();
3890 Объявляет — const TCHAR* EndChar = InPackageName.GetData() + InPackageName.Len();
3893 Если (CurChar == EndChar || *CurChar++ != TEXT('/'))
3895   Возвращает false
3899 Цикл с условием — while (CurChar != EndChar && *CurChar++ != TEXT('/'))
3900 Если (CurChar == EndChar)
3903   Возвращает false
3907 Объявляет — FStringView Remaining(CurChar, UE_PTRDIFF_TO_INT32(EndChar - CurChar));
3909 Возвращает Remaining.StartsWith(TEXTVIEW("L10N"), ESearchCase::IgnoreCase) && (Remaining.Len() == 4 || Remaining[4] == '/')
```

<a id="sym-1239459"></a>

## FPackageName::FormatErrorAsString

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3912 · function

```
FString FPackageName::FormatErrorAsString(FStringView InPath,EErrorCode ErrorCode)
```

AST · строки 3912–3916

```
3914 Объявляет — FText ErrorText = FormatErrorAsText(InPath, ErrorCode);
3915 Возвращает ErrorText.ToString()
```

<a id="sym-1239460"></a>

## FPackageName::FormatErrorAsText

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3918 · function

```
FText FPackageName::FormatErrorAsText(FStringView InPath,EErrorCode ErrorCode)
```

AST · строки 3918–3955

```
3920 Объявляет — FFormatNamedArguments Args;
3921 Вызывает Args.Add(TEXT("InPath"), FText::FromString(FString(InPath)))
3922 Выбор ветви — switch (ErrorCode)
3924   Ветка EErrorCode::PackageNameUnknown
3925     Возвращает FText::Format(NSLOCTEXT("Core", "PackageNameUnknownError", "Input '{InPath}' caused undocumented internal error."), Args)
3926   Ветка EErrorCode::PackageNameEmptyPath
3927     Возвращает FText::Format(NSLOCTEXT("Core", "PackageNameEmptyPath", "Input '{InPath}' was empty."), Args)
3928   Ветка EErrorCode::PackageNamePathNotMounted
3929     Возвращает FText::Format(NSLOCTEXT("Core", "PackageNamePathNotMounted", "Input '{InPath}' is not a child of an existing mount point."), Args)
3930   Ветка EErrorCode::PackageNamePathIsMemoryOnly
3931     Возвращает FText::Format(NSLOCTEXT("Core", "PackageNamePathIsMemoryOnly", "Input '{InPath}' is in a memory-only mount point."), Args)
3932   Ветка EErrorCode::PackageNameSpacesNotAllowed
3933     Возвращает FText::Format(NSLOCTEXT("Core", "PackageNameSpacesNotAllowed", "Input '{InPath}' includes a space. A space is not valid in ObjectPaths unless it is delimiting a ClassName in a full ObjectPath, and full ObjectPaths are not supported in this function."), Args)
3934   Ветка EErrorCode::PackageNameContainsInvalidCharacters
3935     Вызывает Args.Add(TEXT("IllegalNameCharacters"), FText::FromString(FString(INVALID_LONGPACKAGE_CHARACTERS)))
3936     Возвращает FText::Format(NSLOCTEXT("Core", "PackageNameContainsInvalidCharacters", "Input '{InPath}' contains one of the invalid characters for LongPackageNames: '{IllegalNameCharacters}'."), Args)
3937   Ветка EErrorCode::LongPackageNames_PathTooShort
3940     Объявляет — FFormatOrderedArguments OrderedArgs;
3941     Вызывает OrderedArgs.Add(FText::AsNumber(PackageNameConstants::MinPackageNameLength))
3942     Вызывает OrderedArgs.Add(FText::FromString(FString(InPath)))
3943     Возвращает FText::Format(NSLOCTEXT("Core", "LongPackageNames_PathTooShort", "Input '{1}' contains fewer than the minimum number of characters {0} for LongPackageNames."), OrderedArgs)
3945   Ветка EErrorCode::LongPackageNames_PathWithNoStartingSlash
3946     Возвращает FText::Format(NSLOCTEXT("Core", "LongPackageNames_PathWithNoStartingSlash", "Input '{InPath}' does not start with a '/', which is required for LongPackageNames."), Args)
3947   Ветка EErrorCode::LongPackageNames_PathWithTrailingSlash
3948     Возвращает FText::Format(NSLOCTEXT("Core", "LongPackageNames_PathWithTrailingSlash", "Input '{InPath}' ends with a '/', which is invalid for LongPackageNames."), Args)
3949   Ветка EErrorCode::LongPackageNames_PathWithDoubleSlash
3950     Возвращает FText::Format(NSLOCTEXT("Core", "LongPackageNames_PathWithDoubleSlash", "Input '{InPath}' contains '//', which is invalid for LongPackageNames."), Args)
3951   Ветка default
3952     Вызывает UE_LOGF(LogPackageName, Warning, "FPackageName::FormatErrorAsText: Invalid ErrorCode %d", static_cast<int32>(ErrorCode))
3953     Возвращает FText::Format(NSLOCTEXT("Core", "PackageNameUndocumentedError", "Input '{InPath} caused undocumented internal error."), Args)
```

<a id="sym-1239461"></a>

## ConsoleCommandImplConvertFilenameToLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3958 · function

```
void ConsoleCommandImplConvertFilenameToLongPackageName(const TArray<FString> & Args)
```

AST · строки 3958–3974

```
3960 Если (Args.IsEmpty())
3962   Вызывает UE_LOGF(LogPackageName, Display, "Invalid arguments. Usage: PackageName.ConvertFilenameToLongPackageName <Filename>.")
3963   Завершает вызов без значения
3966 Объявляет — FString LongPackageName;
3967 Если (!FPackageName::TryConvertFilenameToLongPackageName(Args[0], LongPackageName))
3969   Вызывает UE_LOGF(LogPackageName, Display, "")
3970   Завершает вызов без значения
3973 Вызывает UE_LOGF(LogPackageName, Display, "%ls", *LongPackageName)
```

<a id="sym-1239462"></a>

## ConsoleCommandImplConvertLongPackageNameToFilename

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 3982 · function

```
void ConsoleCommandImplConvertLongPackageNameToFilename(const TArray<FString> & Args)
```

AST · строки 3982–3998

```
3984 Если (Args.IsEmpty())
3986   Вызывает UE_LOGF(LogPackageName, Display, "Invalid arguments. Usage: PackageName.ConvertFilenameToLongPackageName <Filename>.")
3987   Завершает вызов без значения
3990 Объявляет — FString Filename;
3991 Если (!FPackageName::TryConvertLongPackageNameToFilename(Args[0], Filename))
3993   Вызывает UE_LOGF(LogPackageName, Display, "")
3994   Завершает вызов без значения
3997 Вызывает UE_LOGF(LogPackageName, Display, "%ls", *Filename)
```

<a id="sym-1239463"></a>

## FPackageNameTests::RunTest

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4011 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackageNameTests,"System.Core.Misc.PackageNames",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FPackageNameTests::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 4011–4372

```
4013 Объявляет — auto AggressiveNormalize = [](FStringView Path) { FString Norm(Path); Norm.ReplaceCharInline('\\', '/'); // Strip trailing / if (Norm.Len() >= 2) { TCHAR Last = Norm[Norm.Len() - 1]; TCHAR Next = Norm[Norm.Len() - 2]; if (Last == '/' && (Next != '/' && Next != ':')) { Norm.LeftChopInline(1); } } // Replace // with / except at beginning if (Norm.StartsWith(TEXT("//"))) { FString Suffix = Norm.RightChop(2); Suffix.ReplaceInline(TEXT("//"), TEXT("/")); Norm = TEXT("//") + Suffix; } else { Norm.ReplaceInline(TEXT("//"), TEXT("/")); } return Norm; };
4040 Объявляет — auto IsSamePath = [&AggressiveNormalize](FStringView A, FStringView B) { FString NormA(AggressiveNormalize(A)); FString NormB(AggressiveNormalize(B)); return FPaths::IsSamePath(NormA, NormB); };
4049 Объявляет — auto TestIsLocalizedPackage = [&](const FString& InPath, const bool InExpected) { const bool bResult = FPackageName::IsLocalizedPackage(InPath); if (bResult != InExpected) { AddError(FString::Printf(TEXT("Path '%s' failed FPackageName::IsLocalizedPackage (got '%d', expected '%d')."), *InPath, bResult, InExpected)); } };
4058 Вызывает TestIsLocalizedPackage(TEXT("/Game"), false)
4059 Вызывает TestIsLocalizedPackage(TEXT("/Game/MyAsset"), false)
4060 Вызывает TestIsLocalizedPackage(TEXT("/Game/L10N"), true)
4061 Вызывает TestIsLocalizedPackage(TEXT("/Game/L10N/en"), true)
4062 Вызывает TestIsLocalizedPackage(TEXT("/Game/L10N/en/MyAsset"), true)
4067 Объявляет — auto TestGetSourcePackagePath = [this](const FString& InPath, const FString& InExpected) { const FString Result = FPackageName::GetSourcePackagePath(InPath); if (Result != InExpected) { AddError(FString::Printf(TEXT("Path '%s' failed FPackageName::GetSourcePackagePath (got '%s', expected '%s')."), *InPath, *Result, *InExpected)); } };
4076 Вызывает TestGetSourcePackagePath(TEXT("/Game"), TEXT("/Game"))
4077 Вызывает TestGetSourcePackagePath(TEXT("/Game/MyAsset"), TEXT("/Game/MyAsset"))
4078 Вызывает TestGetSourcePackagePath(TEXT("/Game/L10N"), TEXT("/Game"))
4079 Вызывает TestGetSourcePackagePath(TEXT("/Game/L10N/en"), TEXT("/Game"))
4080 Вызывает TestGetSourcePackagePath(TEXT("/Game/L10N/en/MyAsset"), TEXT("/Game/MyAsset"))
4085 Объявляет — FStringView SourceObjectPaths[] = { TEXT("/Game/MyAsset.MyAsset:SubObject.AnotherObject"), TEXT("/Game/MyAsset.MyAsset:SubObject"), TEXT("/Game/MyAsset.MyAsset"), TEXT("/Game/MyAsset"), };
4092 Объявляет — auto RunObjectPathTests = [this, &SourceObjectPaths](FStringView SubTestName, TArrayView<const FStringView> ExpectedOutputPaths, TFunctionRef<FStringView(FStringView)> ObjectPathFunc) { check(UE_ARRAY_COUNT(SourceObjectPaths) == ExpectedOutputPaths.Num()); for (int32 Index = 0; Index < UE_ARRAY_COUNT(SourceObjectPaths); ++Index) { FStringView ActualOutputPath = ObjectPathFunc(SourceObjectPaths[Index]); if (ActualOutputPath != ExpectedOutputPaths[Index]) { AddError(*WriteToString<256>(SubTestName, TEXT(": Expected '"), ExpectedOutputPaths[Index], TEXT("' but got '"), ActualOutputPath, TEXT("' for input '"), SourceObjectPaths[Index], TEXT("'"))); } } };
4108 Объявляет — FStringView ExpectedOutputPaths[] = { TEXT("/Game/MyAsset"), TEXT("/Game/MyAsset"), TEXT("/Game/MyAsset"), TEXT("/Game/MyAsset"), };
4114 Вызывает RunObjectPathTests(TEXT("ObjectPathToPackageName"), ExpectedOutputPaths, [](FStringView ObjectPath) { return FPackageName::ObjectPathToPackageName(ObjectPath); })
4119 Объявляет — FStringView ExpectedOutputPaths[] = { TEXT("MyAsset:SubObject.AnotherObject"), TEXT("MyAsset:SubObject"), TEXT("MyAsset"), TEXT(""), };
4125 Вызывает RunObjectPathTests(TEXT("ObjectPathToPathWithinPackage"), ExpectedOutputPaths, [](FStringView ObjectPath) { return FPackageName::ObjectPathToPathWithinPackage(ObjectPath); })
4130 Объявляет — FStringView ExpectedOutputPaths[] = { TEXT("/Game/MyAsset.MyAsset:SubObject"), TEXT("/Game/MyAsset.MyAsset"), TEXT("/Game/MyAsset"), TEXT(""), };
4136 Вызывает RunObjectPathTests(TEXT("ObjectPathToOuterPath"), ExpectedOutputPaths, [](FStringView ObjectPath) { return FPackageName::ObjectPathToOuterPath(ObjectPath); })
4141 Объявляет — FStringView ExpectedOutputPaths[] = { TEXT("SubObject.AnotherObject"), TEXT("SubObject"), TEXT("MyAsset"), TEXT("/Game/MyAsset"), };
4147 Вызывает RunObjectPathTests(TEXT("ObjectPathToSubObjectPath"), ExpectedOutputPaths, [](FStringView ObjectPath) { return FPackageName::ObjectPathToSubObjectPath(ObjectPath); })
4152 Объявляет — FStringView ExpectedOutputPaths[] = { TEXT("AnotherObject"), TEXT("SubObject"), TEXT("MyAsset"), TEXT("/Game/MyAsset"), };
4158 Вызывает RunObjectPathTests(TEXT("ObjectPathToObjectName"), ExpectedOutputPaths, [](FStringView ObjectPath) { return FPackageName::ObjectPathToObjectName(ObjectPath); })
4163 Объявляет — auto ObjectPathSplitFirstNameTest = [this](FStringView Text, FStringView ExpectedFirst, FStringView ExpectedRemainder) { FStringView ActualFirst; FStringView ActualRemainder; FPackageName::ObjectPathSplitFirstName(Text, ActualFirst, ActualRemainder); if (!ActualFirst.Equals(ExpectedFirst, ESearchCase::CaseSensitive) || !ActualRemainder.Equals(ExpectedRemainder, ESearchCase::CaseSensitive)) { AddError(*WriteToString<256>(TEXT("ObjectPathSplitFirstName"), TEXT(": Expected {'"), ExpectedFirst, TEXT("', '"), ExpectedRemainder, TEXT("'} but got {'"), ActualFirst, TEXT("', '"), ActualRemainder, TEXT("'} for input '"), Text, TEXT("'"))); } };
4176 Вызывает ObjectPathSplitFirstNameTest(TEXT("/Game/MyAsset.MyAsset:SubObject.AnotherObject"), TEXT("/Game/MyAsset"), TEXT("MyAsset:SubObject.AnotherObject"))
4177 Вызывает ObjectPathSplitFirstNameTest(TEXT("/Game/MyAsset.MyAsset:SubObject"), TEXT("/Game/MyAsset"), TEXT("MyAsset:SubObject"))
4178 Вызывает ObjectPathSplitFirstNameTest(TEXT("/Game/MyAsset.MyAsset"), TEXT("/Game/MyAsset"), TEXT("MyAsset"))
4179 Вызывает ObjectPathSplitFirstNameTest(TEXT("/Game/MyAsset"), TEXT("/Game/MyAsset"), TEXT(""))
4180 Вызывает ObjectPathSplitFirstNameTest(TEXT("MyAsset:SubObject"), TEXT("MyAsset"), TEXT("SubObject"))
4181 Вызывает ObjectPathSplitFirstNameTest(TEXT("MyAsset.SubObject"), TEXT("MyAsset"), TEXT("SubObject"))
4182 Вызывает ObjectPathSplitFirstNameTest(TEXT("MyAsset"), TEXT("MyAsset"), TEXT(""))
4183 Вызывает ObjectPathSplitFirstNameTest(TEXT(""), TEXT(""), TEXT(""))
4188 Объявляет — auto ObjectPathAppendTest = [this](FStringView A, FStringView B, FStringView Expected) { TStringBuilder<256> Base(InPlace, A); FPackageName::ObjectPathAppend(Base, B); if (!Base.ToView().Equals(Expected, ESearchCase::CaseSensitive)) { AddError(*WriteToString<256>(TEXT("ObjectPathAppend"), TEXT(": Expected '"), Expected, TEXT("' but got '"), Base, TEXT("' for input {'"), A, TEXT("', '"), B, TEXT("'}"))); } };
4199 Вызывает ObjectPathAppendTest(TEXT("/Package"), TEXT("Object"), TEXT("/Package.Object"))
4200 Вызывает ObjectPathAppendTest(TEXT("/Package.Object"), TEXT("SubObject"), TEXT("/Package.Object:SubObject"))
4201 Вызывает ObjectPathAppendTest(TEXT("/Package.Object:SubObject"), TEXT("NextSubObject"), TEXT("/Package.Object:SubObject.NextSubObject"))
4202 Вызывает ObjectPathAppendTest(TEXT("/Package"), TEXT("Object.SubObject"), TEXT("/Package.Object:SubObject"))
4203 Вызывает ObjectPathAppendTest(TEXT("/Package"), TEXT("/OtherPackage.Object:SubObject"), TEXT("/OtherPackage.Object:SubObject"))
4204 Вызывает ObjectPathAppendTest(TEXT("/Package"), TEXT(""), TEXT("/Package"))
4205 Вызывает ObjectPathAppendTest(TEXT(""), TEXT("/Package.Object:SubObject"), TEXT("/Package.Object:SubObject"))
4206 Вызывает ObjectPathAppendTest(TEXT(""), TEXT("Object"), TEXT("Object"))
4207 Вызывает ObjectPathAppendTest(TEXT(""), TEXT(""), TEXT(""))
4213 Объявляет — auto TestConvert = [this](FStringView InPath, bool bExpectedResult, FStringView ExpectedLocalPath, FStringView ExpectedPackageName, FStringView ExpectedObjectName, FStringView ExpectedSubObjectName, FStringView ExpectedExtension, FPackageName::EFlexNameType ExpectedFlexNameType, FPackageName::EErrorCode ExpectedFailureReason) { bool bActualResult; FString ActualLocalPath; FString ActualPackageName; FString ActualObjectName; FString ActualSubObjectName; FString ActualExtension; FPackageName::EFlexNameType ActualFlexNameType; FPackageName::EErrorCode ActualFailureReason; bActualResult = FPackageName::TryConvertToMountedPath(InPath, &ActualLocalPath, &ActualPackageName, &ActualObjectName, &ActualSubObjectName, &ActualExtension, &ActualFlexNameType, &ActualFailureReason); if (bActualResult != bExpectedResult || ActualLocalPath != ExpectedLocalPath || ActualPackageName != ExpectedPackageName || ActualObjectName != ExpectedObjectName || ActualSubObjectName != ExpectedSubObjectName || ActualExtension != ExpectedExtension || ActualFlexNameType != ExpectedFlexNameType || ActualFailureReason != ExpectedFailureReason) { AddError(FString::Printf(TEXT("Path '%.*s' failed FPackageName::TryConvertToMountedPath\n" "got      %s,'%s','%s','%s','%s','%s',%d,%d,\nexpected %s,'%.*s','%.*s','%.*s','%.*s','%.*s',%d,%d."), InPath.Len(), InPath.GetData(), bActualResult ? TEXT("true") : TEXT("false"), *ActualLocalPath, *ActualPackageName, *ActualObjectName, *ActualSubObjectName, *ActualExtension, (int32)ActualFlexNameType, (int32)ActualFailureReason, bExpectedResult ? TEXT("true") : TEXT("false"), ExpectedLocalPath.Len(), ExpectedLocalPath.GetData(), ExpectedPackageName.Len(), ExpectedPackageName.GetData(), ExpectedObjectName.Len(), ExpectedObjectName.GetData(), ExpectedSubObjectName.Len(), ExpectedSubObjectName.GetData(), ExpectedExtension.Len(), ExpectedExtension.GetData(), (int32)ExpectedFlexNameType, (int32)ExpectedFailureReason)); } };
4249 Объявляет — FString EngineFileRoot = FPaths::EngineContentDir();
4250 Объявляет — auto EngineLocalPath = [&EngineFileRoot](FStringView RelPath) { return FPaths::Combine(EngineFileRoot, FString(RelPath)); };
4254 Вызывает TestConvert(TEXT("/Engine"), true, EngineFileRoot, TEXT("/Engine/"), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::PackageName, FPackageName::EErrorCode::PackageNameUnknown)
4257 Вызывает TestConvert(TEXT("/Engine/"), true, EngineFileRoot, TEXT("/Engine/"), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::PackageName, FPackageName::EErrorCode::PackageNameUnknown)
4260 Вызывает TestConvert(EngineFileRoot, true, EngineFileRoot, TEXT("/Engine/"), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::LocalPath, FPackageName::EErrorCode::PackageNameUnknown)
4263 Вызывает TestConvert(TEXT("/Engine/Foo"), true, EngineLocalPath(TEXT("Foo")), TEXT("/Engine/Foo"), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::PackageName, FPackageName::EErrorCode::PackageNameUnknown)
4266 Вызывает TestConvert(EngineLocalPath(TEXT("Foo")), true, EngineLocalPath(TEXT("Foo")), TEXT("/Engine/Foo"), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::LocalPath, FPackageName::EErrorCode::PackageNameUnknown)
4269 Вызывает TestConvert(EngineLocalPath(TEXT("Foo.uasset")), true, EngineLocalPath(TEXT("Foo")), TEXT("/Engine/Foo"), FStringView(), FStringView(), TEXT(".uasset"), FPackageName::EFlexNameType::LocalPath, FPackageName::EErrorCode::PackageNameUnknown)
4272 Вызывает TestConvert(EngineLocalPath(TEXT("Foo.Bar")), true, EngineLocalPath(TEXT("Foo")), TEXT("/Engine/Foo"), FStringView(), FStringView(), TEXT(".Bar"), FPackageName::EFlexNameType::LocalPath, FPackageName::EErrorCode::PackageNameUnknown)
4275 Вызывает TestConvert(TEXT("/Engine/Foo.Bar"), true, EngineLocalPath(TEXT("Foo")), TEXT("/Engine/Foo"), TEXT("Bar"), FStringView(), FStringView(), FPackageName::EFlexNameType::ObjectPath, FPackageName::EErrorCode::PackageNameUnknown)
4278 Вызывает TestConvert(TEXT("/Engine/Foo.Bar:Baz"), true, EngineLocalPath(TEXT("Foo")), TEXT("/Engine/Foo"), TEXT("Bar"), TEXT("Baz"), FStringView(), FPackageName::EFlexNameType::ObjectPath, FPackageName::EErrorCode::PackageNameUnknown)
4281 Вызывает TestConvert(TEXT("/Engine/Foo.Spaces Ignored"), true, EngineLocalPath(TEXT("Foo")), TEXT("/Engine/Foo"), TEXT("Spaces Ignored"), FStringView(), FStringView(), FPackageName::EFlexNameType::ObjectPath, FPackageName::EErrorCode::PackageNameUnknown)
4284 Вызывает TestConvert(TEXT("/Engine/Foo.Spaces Ignored:For Spaces"), true, EngineLocalPath(TEXT("Foo")), TEXT("/Engine/Foo"), TEXT("Spaces Ignored"), TEXT("For Spaces"), FStringView(), FPackageName::EFlexNameType::ObjectPath, FPackageName::EErrorCode::PackageNameUnknown)
4288 Вызывает TestConvert(TEXT("/Engine/Package Spaces"), false, FStringView(), FStringView(), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::Invalid, FPackageName::EErrorCode::PackageNameSpacesNotAllowed)
4291 Вызывает TestConvert(TEXT("/Engine/PackageNameWithInvalidChar?"), false, FStringView(), FStringView(), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::Invalid, FPackageName::EErrorCode::PackageNameContainsInvalidCharacters)
4294 Вызывает TestConvert(TEXT("Texture2D /Engine/Foo"), false, FStringView(), FStringView(), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::Invalid, FPackageName::EErrorCode::PackageNameSpacesNotAllowed)
4297 Вызывает TestConvert(TEXT("/FPackageNameTests_DNE/Foo"), false, FStringView(), FStringView(), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::Invalid, FPackageName::EErrorCode::PackageNamePathNotMounted)
4300 Вызывает TestConvert(TEXT("../../../FPackageNameTests_DNE/Foo"), false, FStringView(), FStringView(), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::Invalid, FPackageName::EErrorCode::PackageNamePathNotMounted)
4303 Вызывает TestConvert(TEXT(""), false, FStringView(), FStringView(), FStringView(), FStringView(), FStringView(), FPackageName::EFlexNameType::Invalid, FPackageName::EErrorCode::PackageNameEmptyPath)
4310 Объявляет — auto TestTryGetMountPointForPath = [this, &IsSamePath](FStringView InPath, bool bExpectedResult, FStringView ExpectedPackageName, FStringView ExpectedFilePath, FStringView ExpectedRelPath, FPackageName::EFlexNameType ExpectedFlexNameType, FPackageName::EErrorCode ExpectedFailureReason) { bool bActualResult; TStringBuilder<256> ActualMountPointPackageName; TStringBuilder<256> ActualMountPointFilePath; TStringBuilder<256> ActualRelPath; FPackageName::EFlexNameType ActualFlexNameType; FPackageName::EErrorCode ActualFailureReason; bActualResult = FPackageName::TryGetMountPointForPath(InPath, ActualMountPointPackageName, ActualMountPointFilePath, ActualRelPath, &ActualFlexNameType, &ActualFailureReason); bool bActualMatchesExpected = bActualResult == bExpectedResult && ActualFlexNameType == ExpectedFlexNameType && ActualFailureReason == ExpectedFailureReason; if (bActualMatchesExpected && bExpectedResult) { bActualMatchesExpected = IsSamePath(FString(ExpectedPackageName), FString(ActualMountPointPackageName)) && IsSamePath(FString(ExpectedFilePath), FString(ActualMountPointFilePath)) && IsSamePath(FString(ExpectedRelPath), FString(ActualRelPath)); } if (!bActualMatchesExpected) { if (!bActualResult) { ActualMountPointPackageName.Reset(); ActualMountPointFilePath.Reset(); ActualRelPath.Reset(); } AddError(FString::Printf(TEXT("Path '%.*s' failed FPackageName::TestTryGetMountPointForPath\n") TEXT("got      %s,'%s','%s','%s',%d,%d,\nexpected %s,'%s','%s','%s',%d,%d."), InPath.Len(), InPath.GetData(), (bActualResult ? TEXT("true") : TEXT("false")), *FString(ActualMountPointPackageName), *FString(ActualMountPointFilePath), *FString(ActualRelPath), (int32)ActualFlexNameType, (int32)ActualFailureReason, (bExpectedResult ? TEXT("true") : TEXT("false")), *FString(ExpectedPackageName), *FString(ExpectedFilePath), *FString(ExpectedRelPath), (int32)ExpectedFlexNameType, (int32)ExpectedFailureReason)); } };
4352 Вызывает TestTryGetMountPointForPath(FPaths::ProjectContentDir(), true, TEXT("/Game"), FPaths::ProjectContentDir(), TEXT(""), FPackageName::EFlexNameType::LocalPath, FPackageName::EErrorCode::PackageNameUnknown)
4354 Вызывает TestTryGetMountPointForPath(TEXT("/Game"), true, TEXT("/Game"), FPaths::ProjectContentDir(), TEXT(""), FPackageName::EFlexNameType::PackageName, FPackageName::EErrorCode::PackageNameUnknown)
4360 Объявляет — FString MalformedContentDir = FPaths::ProjectContentDir();
4361 Вызывает MalformedContentDir.ReplaceCharInline('\\', '/')
4362 Объявляет — int32 LastSlashIndex;
4363 Если (FStringView(MalformedContentDir).LeftChop(1).FindLastChar('/', LastSlashIndex))
4365   Записывает в MalformedContentDir значение MalformedContentDir.Left(LastSlashIndex) + TEXT("/") + MalformedContentDir.RightChop(LastSlashIndex)
4366   Вызывает TestTryGetMountPointForPath(MalformedContentDir, false, TEXT(""), TEXT(""), TEXT(""), FPackageName::EFlexNameType::Invalid, FPackageName::EErrorCode::PackageNamePathNotMounted)
4371 Возвращает true
```

<a id="sym-1239464"></a>

## FPackageNameTests::RunTest::__anonfcec017f1302

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4014 · function

```
FPackageNameTests::RunTest::__anonfcec017f1302(FStringView Path)
```

Лямбда AST · строки 4014–4039

```
4013 Захват лямбды — []
4015 Объявляет — FString Norm(Path);
4016 Вызывает Norm.ReplaceCharInline('\\', '/')
4018 Если (Norm.Len() >= 2)
4020   Объявляет — TCHAR Last = Norm[Norm.Len() - 1];
4021   Объявляет — TCHAR Next = Norm[Norm.Len() - 2];
4022   Если (Last == '/' && (Next != '/' && Next != ':'))
4024     Вызывает Norm.LeftChopInline(1)
4028 Если (Norm.StartsWith(TEXT("//")))
4030   Объявляет — FString Suffix = Norm.RightChop(2);
4031   Вызывает Suffix.ReplaceInline(TEXT("//"), TEXT("/"))
4032   Записывает в Norm значение TEXT("//") + Suffix
4034 Иначе
4036   Вызывает Norm.ReplaceInline(TEXT("//"), TEXT("/"))
4038 Возвращает Norm
```

<a id="sym-1239465"></a>

## FPackageNameTests::RunTest::__anonfcec017f1402

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4041 · function

```
FPackageNameTests::RunTest::__anonfcec017f1402(FStringView A, FStringView B)
```

Лямбда AST · строки 4041–4045

```
4040 Захват лямбды — [&AggressiveNormalize]
4042 Объявляет — FString NormA(AggressiveNormalize(A));
4043 Объявляет — FString NormB(AggressiveNormalize(B));
4044 Возвращает FPaths::IsSamePath(NormA, NormB)
```

<a id="sym-1239466"></a>

## FPackageNameTests::RunTest::__anonfcec017f1502

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4050 · function

```
FPackageNameTests::RunTest::__anonfcec017f1502(const FString& InPath, const bool InExpected)
```

Лямбда AST · строки 4050–4056

```
4049 Захват лямбды — [&]
4051 Объявляет — const bool bResult = FPackageName::IsLocalizedPackage(InPath);
4052 Если (bResult != InExpected)
4054   Вызывает AddError(FString::Printf(TEXT("Path '%s' failed FPackageName::IsLocalizedPackage (got '%d', expected '%d')."), *InPath, bResult, InExpected))
```

<a id="sym-1239467"></a>

## FPackageNameTests::RunTest::__anonfcec017f1602

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4068 · function

```
FPackageNameTests::RunTest::__anonfcec017f1602(const FString& InPath, const FString& InExpected)
```

Лямбда AST · строки 4068–4074

```
4067 Захват лямбды — [this]
4069 Объявляет — const FString Result = FPackageName::GetSourcePackagePath(InPath);
4070 Если (Result != InExpected)
4072   Вызывает AddError(FString::Printf(TEXT("Path '%s' failed FPackageName::GetSourcePackagePath (got '%s', expected '%s')."), *InPath, *Result, *InExpected))
```

<a id="sym-1239468"></a>

## FPackageNameTests::RunTest::__anonfcec017f1702

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4093 · function

```
FPackageNameTests::RunTest::__anonfcec017f1702(FStringView SubTestName, TArrayView<const FStringView> ExpectedOutputPaths, TFunctionRef<FStringView(FStringView)> ObjectPathFunc)
```

Лямбда AST · строки 4093–4104

```
4092 Захват лямбды — [this, &SourceObjectPaths]
4094 Вызывает check(UE_ARRAY_COUNT(SourceObjectPaths) == ExpectedOutputPaths.Num())
4096 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(SourceObjectPaths); ++Index)
4098   Объявляет — FStringView ActualOutputPath = ObjectPathFunc(SourceObjectPaths[Index]);
4099   Если (ActualOutputPath != ExpectedOutputPaths[Index])
4101     Вызывает AddError(*WriteToString<256>(SubTestName, TEXT(": Expected '"), ExpectedOutputPaths[Index], TEXT("' but got '"), ActualOutputPath, TEXT("' for input '"), SourceObjectPaths[Index], TEXT("'")))
```

<a id="sym-1239469"></a>

## FPackageNameTests::RunTest::__anonfcec017f1802

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4114 · function

```
FPackageNameTests::RunTest::__anonfcec017f1802(FStringView ObjectPath)
```

Лямбда AST · строки 4114–4114

```
4114 Захват лямбды — []
4114 Возвращает FPackageName::ObjectPathToPackageName(ObjectPath)
```

<a id="sym-1239470"></a>

## FPackageNameTests::RunTest::__anonfcec017f1902

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4125 · function

```
FPackageNameTests::RunTest::__anonfcec017f1902(FStringView ObjectPath)
```

Лямбда AST · строки 4125–4125

```
4125 Захват лямбды — []
4125 Возвращает FPackageName::ObjectPathToPathWithinPackage(ObjectPath)
```

<a id="sym-1239471"></a>

## FPackageNameTests::RunTest::__anonfcec017f1a02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4136 · function

```
FPackageNameTests::RunTest::__anonfcec017f1a02(FStringView ObjectPath)
```

Лямбда AST · строки 4136–4136

```
4136 Захват лямбды — []
4136 Возвращает FPackageName::ObjectPathToOuterPath(ObjectPath)
```

<a id="sym-1239472"></a>

## FPackageNameTests::RunTest::__anonfcec017f1b02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4147 · function

```
FPackageNameTests::RunTest::__anonfcec017f1b02(FStringView ObjectPath)
```

Лямбда AST · строки 4147–4147

```
4147 Захват лямбды — []
4147 Возвращает FPackageName::ObjectPathToSubObjectPath(ObjectPath)
```

<a id="sym-1239473"></a>

## FPackageNameTests::RunTest::__anonfcec017f1c02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4158 · function

```
FPackageNameTests::RunTest::__anonfcec017f1c02(FStringView ObjectPath)
```

Лямбда AST · строки 4158–4158

```
4158 Захват лямбды — []
4158 Возвращает FPackageName::ObjectPathToObjectName(ObjectPath)
```

<a id="sym-1239474"></a>

## FPackageNameTests::RunTest::__anonfcec017f1d02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4164 · function

```
FPackageNameTests::RunTest::__anonfcec017f1d02(FStringView Text, FStringView ExpectedFirst, FStringView ExpectedRemainder)
```

Лямбда AST · строки 4164–4175

```
4163 Захват лямбды — [this]
4165 Объявляет — FStringView ActualFirst;
4166 Объявляет — FStringView ActualRemainder;
4167 Вызывает FPackageName::ObjectPathSplitFirstName(Text, ActualFirst, ActualRemainder)
4168 Если (!ActualFirst.Equals(ExpectedFirst, ESearchCase::CaseSensitive) || !ActualRemainder.Equals(ExpectedRemainder, ESearchCase::CaseSensitive))
4171   Вызывает AddError(*WriteToString<256>(TEXT("ObjectPathSplitFirstName"), TEXT(": Expected {'"), ExpectedFirst, TEXT("', '"), ExpectedRemainder, TEXT("'} but got {'"), ActualFirst, TEXT("', '"), ActualRemainder, TEXT("'} for input '"), Text, TEXT("'")))
```

<a id="sym-1239475"></a>

## FPackageNameTests::RunTest::__anonfcec017f1e02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4189 · function

```
FPackageNameTests::RunTest::__anonfcec017f1e02(FStringView A, FStringView B, FStringView Expected)
```

Лямбда AST · строки 4189–4198

```
4188 Захват лямбды — [this]
4190 Объявляет — TStringBuilder<256> Base(InPlace, A);
4191 Вызывает FPackageName::ObjectPathAppend(Base, B)
4192 Если (!Base.ToView().Equals(Expected, ESearchCase::CaseSensitive))
4194   Вызывает AddError(*WriteToString<256>(TEXT("ObjectPathAppend"), TEXT(": Expected '"), Expected, TEXT("' but got '"), Base, TEXT("' for input {'"), A, TEXT("', '"), B, TEXT("'}")))
```

<a id="sym-1239476"></a>

## FPackageNameTests::RunTest::__anonfcec017f1f02

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4217 · function

```
FPackageNameTests::RunTest::__anonfcec017f1f02(FStringView InPath, bool bExpectedResult, FStringView ExpectedLocalPath, FStringView ExpectedPackageName, FStringView ExpectedObjectName, FStringView ExpectedSubObjectName, FStringView ExpectedExtension, FPackageName::EFlexNameType ExpectedFlexNameType, FPackageName::EErrorCode ExpectedFailureReason)
```

Лямбда AST · строки 4217–4248

```
4213 Захват лямбды — [this]
4218 Объявляет — bool bActualResult;
4219 Объявляет — FString ActualLocalPath;
4220 Объявляет — FString ActualPackageName;
4221 Объявляет — FString ActualObjectName;
4222 Объявляет — FString ActualSubObjectName;
4223 Объявляет — FString ActualExtension;
4224 Объявляет — FPackageName::EFlexNameType ActualFlexNameType;
4225 Объявляет — FPackageName::EErrorCode ActualFailureReason;
4227 Записывает в bActualResult значение FPackageName::TryConvertToMountedPath(InPath, &ActualLocalPath, &ActualPackageName, &ActualObjectName, &ActualSubObjectName, &ActualExtension, &ActualFlexNameType, &ActualFailureReason)
4229 Если (bActualResult != bExpectedResult || ActualLocalPath != ExpectedLocalPath || ActualPackageName != ExpectedPackageName || ActualObjectName != ExpectedObjectName || ActualSubObjectName != ExpectedSubObjectName || ActualExtension != ExpectedExtension || ActualFlexNameType != ExpectedFlexNameType || ActualFailureReason != ExpectedFailureReason)
4234   Вызывает AddError(FString::Printf(TEXT("Path '%.*s' failed FPackageName::TryConvertToMountedPath\n" "got      %s,'%s','%s','%s','%s','%s',%d,%d,\nexpected %s,'%.*s','%.*s','%.*s','%.*s','%.*s',%d,%d."), InPath.Len(), InPath.GetData(), bActualResult ? TEXT("true") : TEXT("false"), *ActualLocalPath, *ActualPackageName, *ActualObjectName, *ActualSubObjectName, *ActualExtension, (int32)ActualFlexNameType, (int32)ActualFailureReason, bExpectedResult ? TEXT("true") : TEXT("false"), ExpectedLocalPath.Len(), ExpectedLocalPath.GetData(), ExpectedPackageName.Len(), ExpectedPackageName.GetData(), ExpectedObjectName.Len(), ExpectedObjectName.GetData(), ExpectedSubObjectName.Len(), ExpectedSubObjectName.GetData(), ExpectedExtension.Len(), ExpectedExtension.GetData(), (int32)ExpectedFlexNameType, (int32)ExpectedFailureReason))
```

<a id="sym-1239477"></a>

## FPackageNameTests::RunTest::__anonfcec017f2002

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4251 · function

```
FPackageNameTests::RunTest::__anonfcec017f2002(FStringView RelPath)
```

Лямбда AST · строки 4251–4253

```
4250 Захват лямбды — [&EngineFileRoot]
4252 Возвращает FPaths::Combine(EngineFileRoot, FString(RelPath))
```

<a id="sym-1239478"></a>

## FPackageNameTests::RunTest::__anonfcec017f2102

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4313 · function

```
FPackageNameTests::RunTest::__anonfcec017f2102(FStringView InPath, bool bExpectedResult, FStringView ExpectedPackageName, FStringView ExpectedFilePath, FStringView ExpectedRelPath, FPackageName::EFlexNameType ExpectedFlexNameType, FPackageName::EErrorCode ExpectedFailureReason)
```

Лямбда AST с фрагментами · строки 4313–4350

```
4310 Захват лямбды — [this, &IsSamePath]
4314 Объявляет — bool bActualResult;
4315 Объявляет — TStringBuilder<256> ActualMountPointPackageName;
4316 Объявляет — TStringBuilder<256> ActualMountPointFilePath;
4317 Объявляет — TStringBuilder<256> ActualRelPath;
4318 Объявляет — FPackageName::EFlexNameType ActualFlexNameType;
4319 Объявляет — FPackageName::EErrorCode ActualFailureReason;
4321 Записывает в bActualResult значение FPackageName::TryGetMountPointForPath(InPath, ActualMountPointPackageName, ActualMountPointFilePath, ActualRelPath, &ActualFlexNameType, &ActualFailureReason)
4323 Объявляет — bool bActualMatchesExpected = bActualResult == bExpectedResult && ActualFlexNameType == ExpectedFlexNameType && ActualFailureReason == ExpectedFailureReason;
4325 Если (bActualMatchesExpected && bExpectedResult)
4327   Записывает в bActualMatchesExpected значение IsSamePath(FString(ExpectedPackageName), FString(ActualMountPointPackageName)) && IsSamePath(FString(ExpectedFilePath), FString(ActualMountPointFilePath)) && IsSamePath(FString(ExpectedRelPath), FString(ActualRelPath))
4332 Если (!bActualMatchesExpected)
4334   Если (!bActualResult)
4336     Вызывает ActualMountPointPackageName.Reset()
4337     Вызывает ActualMountPointFilePath.Reset()
4338     Вызывает ActualRelPath.Reset()
4340   Вызывает AddError(FString::Printf(TEXT("Path '%.*s' failed FPackageName::TestTryGetMountPointForPath\n") TEXT("got      %s,'%s','%s','%s',%d,%d,\nexpected %s,'%s','%s','%s',%d,%d."), InPath.Len(), InPath.GetData(), (bActualResult ? TEXT("true") : TEXT("false")), *FString(ActualMountPointPackageName), *FString(ActualMountPointFilePath), *FString(ActualRelPath), (int32)ActualFlexNameType, (int32)ActualFailureReason, (bExpectedResult ? TEXT("true") : TEXT("false")), *FString(ExpectedPackageName), *FString(ExpectedFilePath), *FString(ExpectedRelPath), (int32)ExpectedFlexNameType, (int32)ExpectedFailureReason))
```

<a id="sym-1239479"></a>

## FPackageNameTestsExtended::RunTest

Source/Runtime/CoreUObject/Private/Misc/PackageName.cpp, строка 4377 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FPackageNameTestsExtended,"System.Core.Misc.PackageNamesExtended",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FPackageNameTestsExtended::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 4377–4465

```
4381 Объявляет — FString TestMountLongPackageName("/PackageNameTestDNE");
4382 Объявляет — FString TestMountLocalPathRoot("../../../Engine/Intermediate/PackageNameTestDNE");
4383 Объявляет — FString TestMountLocalPath("../../../Engine/Intermediate/PackageNameTestDNE/Content");
4384 Объявляет — FString TestLongPackageName("/PackageNameTestDNE/Package1");
4385 Объявляет — FString TestLocalPath("../../../Engine/Intermediate/PackageNameTestDNE/Content/Package1.uasset");
4386 Объявляет — FString TestExtension(".uasset");
4387 Объявляет — FString ActualLocalPath;
4388 Операция — ON_SCOPE_EXIT { IFileManager::Get().DeleteDirectory(*TestMountLocalPathRoot, false /* bRequireExists */, true /* Delete Tree */); }
4393 Если (FPackageName::TryConvertLongPackageNameToFilename(TestLongPackageName, ActualLocalPath, TestExtension))
4395   Вызывает AddError(FString("Mounting test: TestPath is unexpectedly before Register."))
4400 Вызывает FPackageName::RegisterMountPoint(TestMountLongPackageName, TestMountLocalPath)
4401 Если (!FPackageName::TryConvertLongPackageNameToFilename(TestLongPackageName, ActualLocalPath, TestExtension))
4403   Вызывает AddError(FString("Mounting test: TestPath not mounted after Register."))
4405 Иначе
4405   Если (!FPaths::IsSamePath(TestLocalPath, ActualLocalPath))
4407     Вызывает AddError(FString("Mounting test: TestPath mounted to wrong location after Register."))
4411 Вызывает FPackageName::UnRegisterMountPoint(TestMountLongPackageName, TestMountLocalPath)
4412 Если (FPackageName::TryConvertLongPackageNameToFilename(TestLongPackageName, ActualLocalPath, TestExtension))
4414   Вызывает AddError(FString("Mounting test: TestPath is unexpectedly mounted after Register, Unregister."))
4418 Вызывает FPackageName::RegisterMountPoint(TestMountLongPackageName, TestMountLocalPath)
4419 Если (!FPackageName::TryConvertLongPackageNameToFilename(TestLongPackageName, ActualLocalPath, TestExtension))
4421   Вызывает AddError(FString("Mounting test: TestPath not mounted after Register, Unregister, Register."))
4423 Иначе
4423   Если (!FPaths::IsSamePath(TestLocalPath, ActualLocalPath))
4425     Вызывает AddError(FString("Mounting test: TestPath mounted to wrong location after Register, Unregister, Register."))
4429 Вызывает FPackageName::UnRegisterMountPoint(TestMountLongPackageName, TestMountLocalPath)
4430 Если (FPackageName::TryConvertLongPackageNameToFilename(TestLongPackageName, ActualLocalPath, TestExtension))
4432   Вызывает AddError(FString("Mounting test: TestPath is unexpectedly mounted after Register, Unregister, Register, Unregister."))
4438 Вызывает FPackageName::RegisterMountPoint(TestMountLongPackageName, TestMountLocalPath)
4439 Если (!FPackageName::TryConvertLongPackageNameToFilename(TestLongPackageName, ActualLocalPath, TestExtension))
4441   Вызывает AddError(FString("Mounting test: TestPath not mounted after Register."))
4443 Иначе
4443   Если (!FPaths::IsSamePath(TestLocalPath, ActualLocalPath))
4445     Вызывает AddError(FString("Mounting test: TestPath mounted to wrong location after Register."))
4448 Вызывает FPackageName::RegisterMountPoint(TestMountLongPackageName, TestMountLocalPath)
4449 Если (!FPackageName::TryConvertLongPackageNameToFilename(TestLongPackageName, ActualLocalPath, TestExtension))
4451   Вызывает AddError(FString("Mounting test: TestPath not mounted after Register, RegisterDuplicate."))
4453 Иначе
4453   Если (!FPaths::IsSamePath(TestLocalPath, ActualLocalPath))
4455     Вызывает AddError(FString("Mounting test: TestPath mounted to wrong location after Register, RegisterDuplicate."))
4458 Вызывает FPackageName::UnRegisterMountPoint(TestMountLongPackageName, TestMountLocalPath)
4459 Если (FPackageName::TryConvertLongPackageNameToFilename(TestLongPackageName, ActualLocalPath, TestExtension))
4461   Вызывает AddError(FString("Mounting test: TestPath is unexpectedly mounted after Register, RegisterDuplicate, Unregister."))
4464 Возвращает true
```

<a id="sym-1239480"></a>

## UE::PackageName::FMountPoint::FMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPoint.cpp, строка 11 · function

```
UE::PackageName::FMountPoint::FMountPoint(FString && InLongPackageName,FString && InLocalPathStandard,FString && InLocalPathAbsolute,EMountFlags Flags)
```

AST · строки 11–20

```
13 Инициализирует — : LongPackageName(MoveTemp(InLongPackageName)) , LocalPathStandard(MoveTemp(InLocalPathStandard)) , LocalPathAbsolute(MoveTemp(InLocalPathAbsolute)) , bRemovable(!!(Flags & EMountFlags::Removable)) , bReadOnly(!!(Flags & EMountFlags::ReadOnly)) , bAlias(!!(Flags & EMountFlags::Alias))
19 Пустое тело функции.
```

<a id="sym-1239481"></a>

## UE::PackageName::FMountPoint::IsMounted

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPoint.cpp, строка 22 · function

```
bool UE::PackageName::FMountPoint::IsMounted() const
```

Возвращает результат bMounted.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает bMounted.load(std::memory_order_relaxed)
```

<a id="sym-1239482"></a>

## UE::PackageName::FMountPoint::SetMounted

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPoint.cpp, строка 27 · function

```
void UE::PackageName::FMountPoint::SetMounted(bool bInMounted,UE::TWriteScopeLock<FTransactionallySafeRWLock> &,const TRefCountPtr<IMountPoint> &,bool & bOutRemoveFromContainer)
```

AST · строки 27–61

```
30 Записывает в bOutRemoveFromContainer значение false
33 Объявляет — bool bWasMounted = bMounted.load(std::memory_order_relaxed);
38 Вызывает check(RefCount.load(std::memory_order_relaxed) >= (bWasMounted ? 2U : 1U))
39 Если (bWasMounted == bInMounted)
41   Завершает вызов без значения
44 Вызывает bMounted.store(bInMounted, std::memory_order_relaxed)
47 Если (bInMounted)
49   Вызывает AddRef()
51 Иначе
53   Вызывает Release()
58   Записывает в bOutRemoveFromContainer значение RefCount.load(std::memory_order_relaxed) == 1
59   Записывает в bAlreadyRemovedFromContainer значение bOutRemoveFromContainer
```

<a id="sym-1239483"></a>

## UE::PackageName::FMountPoint::AddRef

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPoint.cpp, строка 63 · function

```
void UE::PackageName::FMountPoint::AddRef() const
```

Передаёт управление RefCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает RefCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1239484"></a>

## UE::PackageName::FMountPoint::Release

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPoint.cpp, строка 68 · function

```
FReturnedRefCountValue UE::PackageName::FMountPoint::Release() const
```

AST · строки 68–77

```
70 Объявляет — uint32 OldValue = RefCount.fetch_add(-1, std::memory_order_relaxed);
71 Вызывает check(OldValue > 0)
72 Если (OldValue == 1)
74   Вызывает const_cast<FMountPoint*>(this)->TryUnregisterAndDelete()
76 Возвращает FReturnedRefCountValue{ OldValue - 1 }
```

<a id="sym-1239485"></a>

## UE::PackageName::FMountPoint::TryUnregisterAndDelete

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPoint.cpp, строка 79 · function

```
void UE::PackageName::FMountPoint::TryUnregisterAndDelete()
```

AST · строки 79–112

```
86 Объявляет — FLongPackagePathsSingleton& Paths = FLongPackagePathsSingleton::Get();
87 Объявляет — UE::TWriteScopeLock<FTransactionallySafeRWLock> ScopeLock(Paths.MountLock);
88 Если (RefCount.load(std::memory_order_relaxed) != 0)
90   Завершает вызов без значения
95 Если (!bAlreadyRemovedFromContainer)
99   Ветка препроцессора — #if DO_CHECK
100     Объявляет — FMountPoint** Existing = Paths.RootPathTree.Find(LongPackageName);
101     Вызывает check(!Existing || *Existing != this)
102     Записывает в Existing значение Paths.ContentPathTree.Find(LocalPathStandard)
103     Вызывает check(!Existing || *Existing != this)
104     Записывает в Existing значение Paths.ContentPathTree.Find(LocalPathAbsolute)
105     Вызывает check(!Existing || *Existing != this)
108   Вызывает Paths.MountPoints.Remove(FMountPointKeyByPtr(*this))
111 Операция — delete this
```

<a id="sym-1239486"></a>

## UE::PackageName::FMountPoint::GetRefCount

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPoint.cpp, строка 114 · function

```
FReturnedRefCountValue UE::PackageName::FMountPoint::GetRefCount() const
```

AST · строки 114–117

```
116 Возвращает FReturnedRefCountValue{ RefCount.load(std::memory_order_relaxed) }
```

<a id="sym-1239487"></a>

## UE::PackageName::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 26 · prototype

```
UE::PackageName::ENUM_CLASS_FLAGS(EMountFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1239488"></a>

## UE::PackageName::GetTypeHash

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 32 · prototype

```
uint32 UE::PackageName::GetTypeHash(const FMountPointKeyByPtr & Key)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239538)

<a id="sym-1239489"></a>

## UE::PackageName::GetTypeHash

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 33 · prototype

```
uint32 UE::PackageName::GetTypeHash(const FMountPointKeyByStrings & Key)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239543)

<a id="sym-1239490"></a>

## UE::PackageName::FMountPoint::FMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 43 · prototype

```
UE::PackageName::FMountPoint::FMountPoint(FString && InLongPackageName,FString && InLocalPathStandard,FString && InLocalPathAbsolute,EMountFlags Flags)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239480)

<a id="sym-1239491"></a>

## UE::PackageName::FMountPoint::GetLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 47 · prototype

```
FStringView UE::PackageName::FMountPoint::GetLongPackageName() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239522)

Комментарий исходника

```
IMountPoint API
```

<a id="sym-1239492"></a>

## UE::PackageName::FMountPoint::GetLocalPathStandard

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 48 · prototype

```
FStringView UE::PackageName::FMountPoint::GetLocalPathStandard() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239523)

<a id="sym-1239493"></a>

## UE::PackageName::FMountPoint::GetLocalPathAbsolute

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 49 · prototype

```
FStringView UE::PackageName::FMountPoint::GetLocalPathAbsolute() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239524)

<a id="sym-1239494"></a>

## UE::PackageName::FMountPoint::IsRemovable

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 51 · prototype

```
bool UE::PackageName::FMountPoint::IsRemovable() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239526)

<a id="sym-1239495"></a>

## UE::PackageName::FMountPoint::IsReadOnly

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 52 · prototype

```
bool UE::PackageName::FMountPoint::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239527)

<a id="sym-1239496"></a>

## UE::PackageName::FMountPoint::IsMounted

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 53 · prototype

```
bool UE::PackageName::FMountPoint::IsMounted() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239481)

<a id="sym-1239497"></a>

## UE::PackageName::FMountPoint::AddRef

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 55 · prototype

```
void UE::PackageName::FMountPoint::AddRef() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239483)

<a id="sym-1239498"></a>

## UE::PackageName::FMountPoint::Release

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 56 · prototype

```
FReturnedRefCountValue UE::PackageName::FMountPoint::Release() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239484)

<a id="sym-1239499"></a>

## UE::PackageName::FMountPoint::GetRefCount

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 57 · prototype

```
FReturnedRefCountValue UE::PackageName::FMountPoint::GetRefCount() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239486)

<a id="sym-1239500"></a>

## UE::PackageName::FMountPoint::AsFMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 59 · prototype

```
FMountPoint * UE::PackageName::FMountPoint::AsFMountPoint()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239525)

<a id="sym-1239501"></a>

## UE::PackageName::FMountPoint::GetRootPath

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 65 · prototype

```
const FString & UE::PackageName::FMountPoint::GetRootPath() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239528)

Комментарий исходника

```
Same value as GetLongPackageName
```

<a id="sym-1239502"></a>

## UE::PackageName::FMountPoint::GetContentPathRelative

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 67 · prototype

```
const FString & UE::PackageName::FMountPoint::GetContentPathRelative() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239529)

Комментарий исходника

```
Same value as GetLocalPathStandard
```

<a id="sym-1239503"></a>

## UE::PackageName::FMountPoint::GetContentPathAbsolute

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 69 · prototype

```
const FString & UE::PackageName::FMountPoint::GetContentPathAbsolute() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239530)

Комментарий исходника

```
Same value as GetLocalPathAbsolute
```

<a id="sym-1239504"></a>

## UE::PackageName::FMountPoint::IsAlias

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 72 · prototype

```
bool UE::PackageName::FMountPoint::IsAlias() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239531)

Комментарий исходника

```
Whether this mountpoint is the same RootPath as another mountpoint but bound to a different ContentPath.
```

<a id="sym-1239505"></a>

## UE::PackageName::FMountPoint::SetMounted

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 82 · prototype

```
void UE::PackageName::FMountPoint::SetMounted(bool bInMounted,UE::TWriteScopeLock<FTransactionallySafeRWLock> & ProofOfWriteLock,const TRefCountPtr<IMountPoint> & ProofOfCallerRefCount,bool & bOutRemoveFromContainer)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239482)

Комментарий исходника

```
Mark mounted or unmounted. Must only be called within Paths.MountLock, so that the
change in value is atomic with external queries about whether a path is mounted.
When unmounting, caller must hold a refcount to prevent the possibility of deletion.

Caller should hold exactly 1 refcount when unmounting. In that case bOutRemoveFromContainer will
be set to true and we will skip the effort in TryUnregisterAndDelete of removing it from the container.
```

<a id="sym-1239506"></a>

## UE::PackageName::FMountPoint::GetMountOrder

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 93 · prototype

```
uint32 UE::PackageName::FMountPoint::GetMountOrder() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239532)

Комментарий исходника

```
Get/Set the Ephemeral ordering value. MountPoints that have the same RootPath or ContentPath as other
mountpoints are selectively returned from queries where they overlap based on higher priority == higher value.
Setting higher values higher in priority allows us to easily implement our contract that MountPoints added
later are higher in priority than MountPoints added earlier.
The exact value of this field can change arbitrarily in MountPoints, when e.g. we reorder the list. Only
the relative ordering is guaranteed unchanged for an existing MountPoint.
```

<a id="sym-1239507"></a>

## UE::PackageName::FMountPoint::SetMountOrder

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 94 · prototype

```
void UE::PackageName::FMountPoint::SetMountOrder(uint32 MountOrder)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239533)

<a id="sym-1239508"></a>

## UE::PackageName::FMountPoint::Equals

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 96 · prototype

```
bool UE::PackageName::FMountPoint::Equals(const FMountPointKeyByStrings & Key) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239544)

<a id="sym-1239509"></a>

## UE::PackageName::FMountPoint::GetTypeHashKey

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 97 · prototype

```
uint32 UE::PackageName::FMountPoint::GetTypeHashKey(const FString & LongPackageNameOfKey,const FString & LocalPathStandardOfKey)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239545)

<a id="sym-1239510"></a>

## UE::PackageName::FMountPoint::KeysAreEqual

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 98 · prototype

```
bool UE::PackageName::FMountPoint::KeysAreEqual(const FString & LongPackageNameA,const FString & LocalPathStandardA,const FString & LongPackageNameB,const FString & LocalPathStandardB)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239546)

<a id="sym-1239511"></a>

## UE::PackageName::FMountPoint::IsHigherOverridePriority

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 100 · prototype

```
bool UE::PackageName::FMountPoint::IsHigherOverridePriority(FMountPoint * A,FMountPoint * B)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239547)

<a id="sym-1239512"></a>

## UE::PackageName::FMountPoint::TryUnregisterAndDelete

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 107 · prototype

```
void UE::PackageName::FMountPoint::TryUnregisterAndDelete()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239485)

Комментарий исходника

```
Called when refcount goes to zero. Enters the critical section and if still zero in critical section,
removes this from FMountPoint's registration maps and deletes this.
```

<a id="sym-1239513"></a>

## UE::PackageName::FMountPointKeyByPtr::FMountPointKeyByPtr

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 140 · prototype

```
UE::PackageName::FMountPointKeyByPtr::FMountPointKeyByPtr(FMountPoint & InMountPoint)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239534)

<a id="sym-1239514"></a>

## UE::PackageName::FMountPointKeyByPtr::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 141 · prototype

```
bool UE::PackageName::FMountPointKeyByPtr::operator ==(const FMountPointKeyByPtr & Other) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239535)

<a id="sym-1239515"></a>

## UE::PackageName::FMountPointKeyByPtr::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 142 · prototype

```
bool UE::PackageName::FMountPointKeyByPtr::operator ==(const FMountPointKeyByStrings & Other) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239536)

<a id="sym-1239516"></a>

## UE::PackageName::FMountPointKeyByPtr::GetMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 143 · prototype

```
FMountPoint * UE::PackageName::FMountPointKeyByPtr::GetMountPoint() const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239537)

<a id="sym-1239517"></a>

## UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 157 · prototype

```
UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1239518"></a>

## UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 158 · prototype

```
UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings(const FMountPoint & InMountPoint)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239539)

<a id="sym-1239519"></a>

## UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 159 · prototype

```
UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings(FString InLongPackageName,FString InLocalPathStandard)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239540)

<a id="sym-1239520"></a>

## UE::PackageName::FMountPointKeyByStrings::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 161 · prototype

```
bool UE::PackageName::FMountPointKeyByStrings::operator ==(const FMountPointKeyByPtr & Other) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239541)

<a id="sym-1239521"></a>

## UE::PackageName::FMountPointKeyByStrings::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 162 · prototype

```
bool UE::PackageName::FMountPointKeyByStrings::operator ==(const FMountPointKeyByStrings & Other) const
```

[Разбор связанной реализации](symbols-1240.md#sym-1239542)

<a id="sym-1239522"></a>

## UE::PackageName::FMountPoint::GetLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 174 · function

```
FStringView UE::PackageName::FMountPoint::GetLongPackageName() const
```

AST · строки 174–177

```
176 Возвращает LongPackageName
```

<a id="sym-1239523"></a>

## UE::PackageName::FMountPoint::GetLocalPathStandard

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 179 · function

```
FStringView UE::PackageName::FMountPoint::GetLocalPathStandard() const
```

AST · строки 179–182

```
181 Возвращает LocalPathStandard
```

<a id="sym-1239524"></a>

## UE::PackageName::FMountPoint::GetLocalPathAbsolute

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 184 · function

```
FStringView UE::PackageName::FMountPoint::GetLocalPathAbsolute() const
```

AST · строки 184–187

```
186 Возвращает LocalPathAbsolute
```

<a id="sym-1239525"></a>

## UE::PackageName::FMountPoint::AsFMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 189 · function

```
FMountPoint * UE::PackageName::FMountPoint::AsFMountPoint()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 189–192

```
191 Возвращает this
```

<a id="sym-1239526"></a>

## UE::PackageName::FMountPoint::IsRemovable

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 194 · function

```
bool UE::PackageName::FMountPoint::IsRemovable() const
```

AST · строки 194–197

```
196 Возвращает bRemovable
```

<a id="sym-1239527"></a>

## UE::PackageName::FMountPoint::IsReadOnly

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 199 · function

```
bool UE::PackageName::FMountPoint::IsReadOnly() const
```

AST · строки 199–202

```
201 Возвращает bReadOnly
```

<a id="sym-1239528"></a>

## UE::PackageName::FMountPoint::GetRootPath

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 204 · function

```
const FString & UE::PackageName::FMountPoint::GetRootPath() const
```

Границы Ctags · строки 204–207

```
206 Возвращает LongPackageName
```

<a id="sym-1239529"></a>

## UE::PackageName::FMountPoint::GetContentPathRelative

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 209 · function

```
const FString & UE::PackageName::FMountPoint::GetContentPathRelative() const
```

Границы Ctags · строки 209–212

```
211 Возвращает LocalPathStandard
```

<a id="sym-1239530"></a>

## UE::PackageName::FMountPoint::GetContentPathAbsolute

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 214 · function

```
const FString & UE::PackageName::FMountPoint::GetContentPathAbsolute() const
```

Границы Ctags · строки 214–217

```
216 Возвращает LocalPathAbsolute
```

<a id="sym-1239531"></a>

## UE::PackageName::FMountPoint::IsAlias

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 219 · function

```
bool UE::PackageName::FMountPoint::IsAlias() const
```

AST · строки 219–222

```
221 Возвращает bAlias
```

<a id="sym-1239532"></a>

## UE::PackageName::FMountPoint::GetMountOrder

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 224 · function

```
uint32 UE::PackageName::FMountPoint::GetMountOrder() const
```

AST · строки 224–227

```
226 Возвращает MountOrder
```

<a id="sym-1239533"></a>

## UE::PackageName::FMountPoint::SetMountOrder

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 229 · function

```
void UE::PackageName::FMountPoint::SetMountOrder(uint32 InMountOrder)
```

Выполняет присваивание MountOrder из InMountOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в MountOrder значение InMountOrder
```

<a id="sym-1239534"></a>

## UE::PackageName::FMountPointKeyByPtr::FMountPointKeyByPtr

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 234 · function

```
UE::PackageName::FMountPointKeyByPtr::FMountPointKeyByPtr(FMountPoint & InMountPoint)
```

AST · строки 234–237

```
235 Инициализирует — : MountPoint(&InMountPoint)
236 Пустое тело функции.
```

<a id="sym-1239535"></a>

## UE::PackageName::FMountPointKeyByPtr::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 239 · function

```
bool UE::PackageName::FMountPointKeyByPtr::operator ==(const FMountPointKeyByPtr & Other) const
```

AST · строки 239–243

```
241 Возвращает FMountPoint::KeysAreEqual(MountPoint->GetRootPath(), MountPoint->GetContentPathRelative(), Other.MountPoint->GetRootPath(), Other.MountPoint->GetContentPathRelative())
```

<a id="sym-1239536"></a>

## UE::PackageName::FMountPointKeyByPtr::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 245 · function

```
bool UE::PackageName::FMountPointKeyByPtr::operator ==(const FMountPointKeyByStrings & Other) const
```

AST · строки 245–249

```
247 Возвращает FMountPoint::KeysAreEqual(MountPoint->GetRootPath(), MountPoint->GetContentPathRelative(), Other.LongPackageName, Other.LocalPathStandard)
```

<a id="sym-1239537"></a>

## UE::PackageName::FMountPointKeyByPtr::GetMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 251 · function

```
FMountPoint * UE::PackageName::FMountPointKeyByPtr::GetMountPoint() const
```

AST · строки 251–254

```
253 Возвращает MountPoint
```

<a id="sym-1239538"></a>

## UE::PackageName::GetTypeHash

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 256 · function

```
uint32 UE::PackageName::GetTypeHash(const FMountPointKeyByPtr & Key)
```

AST · строки 256–259

```
258 Возвращает FMountPoint::GetTypeHashKey(Key.MountPoint->GetRootPath(), Key.MountPoint->GetContentPathRelative())
```

<a id="sym-1239539"></a>

## UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 261 · function

```
UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings(const FMountPoint & InMountPoint)
```

AST · строки 261–265

```
262 Инициализирует — : LongPackageName(InMountPoint.GetLongPackageName()) , LocalPathStandard(InMountPoint.GetLocalPathStandard())
264 Пустое тело функции.
```

<a id="sym-1239540"></a>

## UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 267 · function

```
UE::PackageName::FMountPointKeyByStrings::FMountPointKeyByStrings(FString InLongPackageName,FString InLocalPathStandard)
```

AST · строки 267–271

```
268 Инициализирует — : LongPackageName(MoveTemp(InLongPackageName)) , LocalPathStandard(MoveTemp(InLocalPathStandard))
270 Пустое тело функции.
```

<a id="sym-1239541"></a>

## UE::PackageName::FMountPointKeyByStrings::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 273 · function

```
bool UE::PackageName::FMountPointKeyByStrings::operator ==(const FMountPointKeyByPtr & Other) const
```

AST · строки 273–277

```
275 Возвращает FMountPoint::KeysAreEqual(LongPackageName, LocalPathStandard, Other.MountPoint->GetRootPath(), Other.MountPoint->GetContentPathRelative())
```

<a id="sym-1239542"></a>

## UE::PackageName::FMountPointKeyByStrings::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 279 · function

```
bool UE::PackageName::FMountPointKeyByStrings::operator ==(const FMountPointKeyByStrings & Other) const
```

Возвращает результат FMountPoint::KeysAreEqual с аргументами LongPackageName, LocalPathStandard, Other.LongPackageName, Other.LocalPathStandard. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–283

```
281 Возвращает FMountPoint::KeysAreEqual(LongPackageName, LocalPathStandard, Other.LongPackageName, Other.LocalPathStandard)
```

<a id="sym-1239543"></a>

## UE::PackageName::GetTypeHash

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 285 · function

```
uint32 UE::PackageName::GetTypeHash(const FMountPointKeyByStrings & Key)
```

Возвращает результат FMountPoint::GetTypeHashKey с аргументами Key.LongPackageName, Key.LocalPathStandard. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает FMountPoint::GetTypeHashKey(Key.LongPackageName, Key.LocalPathStandard)
```

<a id="sym-1239544"></a>

## UE::PackageName::FMountPoint::Equals

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 290 · function

```
bool UE::PackageName::FMountPoint::Equals(const FMountPointKeyByStrings & Key) const
```

Возвращает результат KeysAreEqual с аргументами LongPackageName, LocalPathStandard, Key.LongPackageName, Key.LocalPathStandard. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает KeysAreEqual(LongPackageName, LocalPathStandard, Key.LongPackageName, Key.LocalPathStandard)
```

<a id="sym-1239545"></a>

## UE::PackageName::FMountPoint::GetTypeHashKey

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 295 · function

```
uint32 UE::PackageName::FMountPoint::GetTypeHashKey(const FString & LongPackageNameOfKey,const FString & LocalPathStandardOfKey)
```

AST · строки 295–298

```
297 Возвращает 101 * GetTypeHash(LongPackageNameOfKey) + GetTypeHash(LocalPathStandardOfKey)
```

<a id="sym-1239546"></a>

## UE::PackageName::FMountPoint::KeysAreEqual

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 300 · function

```
bool UE::PackageName::FMountPoint::KeysAreEqual(const FString & LongPackageNameA,const FString & LocalPathStandardA,const FString & LongPackageNameB,const FString & LocalPathStandardB)
```

AST · строки 300–305

```
303 Возвращает LongPackageNameA.Equals(LongPackageNameB, ESearchCase::IgnoreCase) && LocalPathStandardA.Equals(LocalPathStandardB, ESearchCase::IgnoreCase)
```

<a id="sym-1239547"></a>

## UE::PackageName::FMountPoint::IsHigherOverridePriority

Source/Runtime/CoreUObject/Private/Misc/PackageName/MountPointPrivate.h, строка 307 · function

```
bool UE::PackageName::FMountPoint::IsHigherOverridePriority(FMountPoint * A,FMountPoint * B)
```

AST · строки 307–325

```
310 Если ((A != nullptr) != (B != nullptr))
312   Возвращает A != nullptr
314 Если (A == nullptr)
316   Возвращает false
318 Вызывает CA_ASSUME(B != nullptr)
320 Если (A->IsMounted() != B->IsMounted())
322   Возвращает A->IsMounted()
324 Возвращает A->GetMountOrder() > B->GetMountOrder()
```

<a id="sym-1239548"></a>

## FLongPackagePathsSingleton::Get

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 56 · prototype

```
FLongPackagePathsSingleton & FLongPackagePathsSingleton::Get()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239282)

Комментарий исходника

```
singleton
```

<a id="sym-1239549"></a>

## FLongPackagePathsSingleton::OnCoreUObjectInitialized

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 59 · prototype

```
void FLongPackagePathsSingleton::OnCoreUObjectInitialized()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239284)

Комментарий исходника

```
Initialization function to setup content paths that cannot be run until CoreUObject/PluginManager have been initialized.
```

<a id="sym-1239550"></a>

## FLongPackagePathsSingleton::TryNormalizePaths

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 67 · prototype

```
bool FLongPackagePathsSingleton::TryNormalizePaths(FStringView InLongPackageName,FStringView InLocalPath,FString & OutLongPackageName,FString & OutLocalPathStandard,FString & OutLocalPathAbsolute,bool bSilenceLogs)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239285)

Комментарий исходника

```
Given LongPackageName and LocalPath, return the consistently-formatted LongPackageName, LocalPathStandard, and
LocalPathAbsolute, suitable for lookup in our maps of string to MountPoint.
LocalPathStandard is a relative path and is consistent with FileManager relative paths.
@return false if the input strings are not recognizable as mountpoint strings, else true.
```

<a id="sym-1239551"></a>

## FLongPackagePathsSingleton::TryNormalizeLongPackageNamePath

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 69 · prototype

```
bool FLongPackagePathsSingleton::TryNormalizeLongPackageNamePath(FStringView InLongPackageName,FString & OutLongPackageName,bool bSilenceLogs)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239286)

<a id="sym-1239552"></a>

## FLongPackagePathsSingleton::TryNormalizeLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 71 · prototype

```
bool FLongPackagePathsSingleton::TryNormalizeLocalPath(FStringView InLocalPath,FString & OutLocalPathStandard,FString & OutLocalPathAbsolute,bool bSilenceLogs)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239287)

<a id="sym-1239553"></a>

## FLongPackagePathsSingleton::InsertMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 74 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::InsertMountPoint(const FString & RootPath,const FString & ContentPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239288)

<a id="sym-1239554"></a>

## FLongPackagePathsSingleton::InsertMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 75 · prototype

```
void FLongPackagePathsSingleton::InsertMountPoint(const TRefCountPtr<UE::PackageName::IMountPoint> & InMountPoint)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239290)

<a id="sym-1239555"></a>

## FLongPackagePathsSingleton::RemoveMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 78 · prototype

```
void FLongPackagePathsSingleton::RemoveMountPoint(const FString & RootPath,const FString & ContentPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239293)

Комментарий исходника

```
This will remove a previously inserted mount point.
```

<a id="sym-1239556"></a>

## FLongPackagePathsSingleton::RemoveMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 79 · prototype

```
void FLongPackagePathsSingleton::RemoveMountPoint(const TRefCountPtr<UE::PackageName::IMountPoint> & InMountPoint)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239296)

<a id="sym-1239557"></a>

## FLongPackagePathsSingleton::FindMountPointByRootPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 81 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindMountPointByRootPackageName(FStringView RootLongPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239297)

<a id="sym-1239558"></a>

## FLongPackagePathsSingleton::FindMountPointByRootLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 82 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindMountPointByRootLocalPath(FStringView RootLocalPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239298)

<a id="sym-1239559"></a>

## FLongPackagePathsSingleton::FindMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 83 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindMountPoint(FStringView RootLongPackageName,FStringView RootLocalPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239299)

<a id="sym-1239560"></a>

## FLongPackagePathsSingleton::FindOrAddMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 85 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindOrAddMountPoint(FStringView RootLongPackageName,FStringView RootLocalPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239300)

<a id="sym-1239561"></a>

## FLongPackagePathsSingleton::FindMountPointByChildLongPackageName

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 87 · prototype

```
TRefCountPtr<UE::PackageName::IMountPoint> FLongPackagePathsSingleton::FindMountPointByChildLongPackageName(FStringView ChildLongPackageName)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239301)

<a id="sym-1239562"></a>

## FLongPackagePathsSingleton::MountPointExists

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 90 · prototype

```
bool FLongPackagePathsSingleton::MountPointExists(FStringView RootPath)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239302)

Комментарий исходника

```
Checks whether the specific root path is a valid mount point.
```

<a id="sym-1239563"></a>

## FLongPackagePathsSingleton::FLongPackagePathsSingleton

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 99 · prototype

```
FLongPackagePathsSingleton::FLongPackagePathsSingleton()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239303)

<a id="sym-1239564"></a>

## FLongPackagePathsSingleton::~FLongPackagePathsSingleton

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 100 · prototype

```
FLongPackagePathsSingleton::~FLongPackagePathsSingleton()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239305)

<a id="sym-1239565"></a>

## FLongPackagePathsSingleton::ReassignMountOrders

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 101 · prototype

```
void FLongPackagePathsSingleton::ReassignMountOrders()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239291)

<a id="sym-1239566"></a>

## FLongPackagePathsSingleton::BroadcastMountPointMounted

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 102 · prototype

```
void FLongPackagePathsSingleton::BroadcastMountPointMounted(const TRefCountPtr<UE::PackageName::IMountPoint> & PublicMountPoint,UE::PackageName::FMountPoint * MountPoint)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239289)

<a id="sym-1239567"></a>

## FLongPackagePathsSingleton::TryRemoveMountPointInternal

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 104 · prototype

```
bool FLongPackagePathsSingleton::TryRemoveMountPointInternal(const TRefCountPtr<UE::PackageName::IMountPoint> & InternallyHeldMountPoint,UE::TWriteScopeLock<FTransactionallySafeRWLock> & ProofOfWriteLock,UE::PackageName::FMountPoint * MountPoint)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239294)

<a id="sym-1239568"></a>

## FLongPackagePathsSingleton::BroadcastMountPointDismounted

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 106 · prototype

```
void FLongPackagePathsSingleton::BroadcastMountPointDismounted(const TRefCountPtr<UE::PackageName::IMountPoint> & PublicMountPoint,UE::PackageName::FMountPoint * MountPoint)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239295)

<a id="sym-1239569"></a>

## FLongPackagePathsSingleton::ExecDumpMountPoints

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 110 · prototype

```
void FLongPackagePathsSingleton::ExecDumpMountPoints(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239306)

<a id="sym-1239570"></a>

## FLongPackagePathsSingleton::ExecInsertMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 111 · prototype

```
void FLongPackagePathsSingleton::ExecInsertMountPoint(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239308)

<a id="sym-1239571"></a>

## FLongPackagePathsSingleton::ExecRemoveMountPoint

Source/Runtime/CoreUObject/Private/Misc/PackageName/PackageNamePrivate.h, строка 112 · prototype

```
void FLongPackagePathsSingleton::ExecRemoveMountPoint(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239309)

<a id="sym-1239572"></a>

## LexToString

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 17 · function

```
const TCHAR * LexToString(EPackageSegment PackageSegment)
```

AST · строки 17–37

```
19 Выбор ветви — switch (PackageSegment)
21   Ветка EPackageSegment::Header
22     Возвращает TEXT("Header")
23   Ветка EPackageSegment::Exports
24     Возвращает TEXT("Exports")
25   Ветка EPackageSegment::BulkDataDefault
26     Возвращает TEXT("BulkDataDefault")
27   Ветка EPackageSegment::BulkDataOptional
28     Возвращает TEXT("BulkDataOptional")
29   Ветка EPackageSegment::BulkDataMemoryMapped
30     Возвращает TEXT("BulkDataMemoryMapped")
31   Ветка EPackageSegment::PayloadSidecar
32     Возвращает TEXT("PayloadSidecar")
33   Ветка default
34     Вызывает checkNoEntry()
35     Возвращает TEXT("")
```

<a id="sym-1239573"></a>

## ExtensionToSegment

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 39 · function

```
EPackageSegment ExtensionToSegment(EPackageExtension PackageExtension)
```

AST · строки 39–71

```
41 Выбор ветви — switch (PackageExtension)
43   Ветка EPackageExtension::Unspecified
44     Возвращает EPackageSegment::Header
45   Ветка EPackageExtension::Asset
46     Возвращает EPackageSegment::Header
47   Ветка EPackageExtension::Map
48     Возвращает EPackageSegment::Header
49   Ветка EPackageExtension::TextAsset
50     Возвращает EPackageSegment::Header
51   Ветка EPackageExtension::TextMap
52     Возвращает EPackageSegment::Header
53   Ветка EPackageExtension::Custom
54     Возвращает EPackageSegment::Header
55   Ветка EPackageExtension::EmptyString
56     Возвращает EPackageSegment::Header
57   Ветка EPackageExtension::Exports
58     Возвращает EPackageSegment::Exports
59   Ветка EPackageExtension::BulkDataDefault
60     Возвращает EPackageSegment::BulkDataDefault
61   Ветка EPackageExtension::BulkDataOptional
62     Возвращает EPackageSegment::BulkDataDefault
63   Ветка EPackageExtension::BulkDataMemoryMapped
64     Возвращает EPackageSegment::BulkDataDefault
65   Ветка EPackageExtension::PayloadSidecar
66     Возвращает EPackageSegment::PayloadSidecar
67   Ветка default
68     Вызывает checkNoEntry()
69     Возвращает EPackageSegment::Header
```

<a id="sym-1239574"></a>

## SegmentToExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 73 · function

```
EPackageExtension SegmentToExtension(EPackageSegment PackageSegment)
```

AST · строки 73–93

```
75 Выбор ветви — switch (PackageSegment)
77   Ветка EPackageSegment::Header
78     Возвращает EPackageExtension::Unspecified
79   Ветка EPackageSegment::Exports
80     Возвращает EPackageExtension::Exports
81   Ветка EPackageSegment::BulkDataDefault
82     Возвращает EPackageExtension::BulkDataDefault
83   Ветка EPackageSegment::BulkDataOptional
84     Возвращает EPackageExtension::BulkDataOptional
85   Ветка EPackageSegment::BulkDataMemoryMapped
86     Возвращает EPackageExtension::BulkDataMemoryMapped
87   Ветка EPackageSegment::PayloadSidecar
88     Возвращает EPackageExtension::PayloadSidecar
89   Ветка default
90     Вызывает checkNoEntry()
91     Возвращает EPackageExtension::Unspecified
```

<a id="sym-1239575"></a>

## LexToString

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 95 · function

```
const TCHAR * LexToString(EPackageExtension PackageExtension)
```

AST · строки 95–127

```
97 Выбор ветви — switch (PackageExtension)
99   Ветка EPackageExtension::Unspecified
100     Возвращает TEXT("")
101   Ветка EPackageExtension::Asset
102     Возвращает TEXT(".uasset")
103   Ветка EPackageExtension::Map
104     Возвращает TEXT(".umap")
105   Ветка EPackageExtension::TextAsset
106     Возвращает TEXT(".utxt")
107   Ветка EPackageExtension::TextMap
108     Возвращает TEXT(".utxtmap")
109   Ветка EPackageExtension::Custom
110     Возвращает TEXT(".CustomExtension")
111   Ветка EPackageExtension::EmptyString
112     Возвращает TEXT("")
113   Ветка EPackageExtension::Exports
114     Возвращает TEXT(".uexp")
115   Ветка EPackageExtension::BulkDataDefault
116     Возвращает TEXT(".ubulk")
117   Ветка EPackageExtension::BulkDataOptional
118     Возвращает TEXT(".uptnl")
119   Ветка EPackageExtension::BulkDataMemoryMapped
120     Возвращает TEXT(".m.ubulk")
121   Ветка EPackageExtension::PayloadSidecar
122     Возвращает TEXT(".upayload")
123   Ветка default
124     Вызывает checkNoEntry()
125     Возвращает TEXT("")
```

<a id="sym-1239576"></a>

## FPackagePath::ParseExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 129 · function

```
EPackageExtension FPackagePath::ParseExtension(FStringView Filename,int32 * OutExtensionStart)
```

AST · строки 129–188

```
131 Объявляет — FStringView Extension = FPathViews::GetExtension(Filename, true /* bIncludeDot */);
132 Если (OutExtensionStart)
134   Записывает в *OutExtensionStart значение Filename.Len() - Extension.Len()
137 Если (Extension.IsEmpty())
139   Возвращает EPackageExtension::Unspecified
141 Если (Extension.Equals(TEXTVIEW(".uasset"), ESearchCase::IgnoreCase))
143   Возвращает EPackageExtension::Asset
145 Если (Extension.Equals(TEXTVIEW(".umap"), ESearchCase::IgnoreCase))
147   Возвращает EPackageExtension::Map
149 Если (Extension.Equals(TEXTVIEW(".utxt"), ESearchCase::IgnoreCase))
151   Возвращает EPackageExtension::TextAsset
153 Если (Extension.Equals(TEXTVIEW(".utxtmap"), ESearchCase::IgnoreCase))
155   Возвращает EPackageExtension::TextMap
157 Если (Extension.Equals(TEXTVIEW(".uexp"), ESearchCase::IgnoreCase))
159   Возвращает EPackageExtension::Exports
161 Если (Extension.Equals(TEXTVIEW(".ubulk"), ESearchCase::IgnoreCase))
165   Объявляет — FStringView MemoryMappedExtension(TEXTVIEW(".m"));
166   Если (FPathViews::GetExtension(Filename.LeftChop(Extension.Len()), true /* bIncludeDot */).Equals(MemoryMappedExtension, ESearchCase::IgnoreCase))
168     Если (OutExtensionStart)
170       Обновляет *OutExtensionStart операцией -= с MemoryMappedExtension.Len()
172     Возвращает EPackageExtension::BulkDataMemoryMapped
174   Иначе
176     Возвращает EPackageExtension::BulkDataDefault
179 Если (Extension.Equals(TEXTVIEW(".uptnl"), ESearchCase::IgnoreCase))
181   Возвращает EPackageExtension::BulkDataOptional
183 Если (Extension.Equals(TEXTVIEW(".upayload"), ESearchCase::IgnoreCase))
185   Возвращает EPackageExtension::PayloadSidecar
187 Возвращает EPackageExtension::Custom
```

<a id="sym-1239577"></a>

## FPackagePath::GetOptionalSegmentExtensionModifier

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 190 · function

```
const TCHAR * FPackagePath::GetOptionalSegmentExtensionModifier()
```

Возвращает результат TEXT с аргументами ".o". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает TEXT(".o")
```

<a id="sym-1239578"></a>

## FPackagePath::GetExternalActorsFolderName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 195 · function

```
const TCHAR * FPackagePath::GetExternalActorsFolderName()
```

Возвращает результат TEXT с аргументами "__ExternalActors__". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает TEXT("__ExternalActors__")
```

<a id="sym-1239579"></a>

## FPackagePath::GetExternalObjectsFolderName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 200 · function

```
const TCHAR * FPackagePath::GetExternalObjectsFolderName()
```

Возвращает результат TEXT с аргументами "__ExternalObjects__". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает TEXT("__ExternalObjects__")
```

<a id="sym-1239580"></a>

## FPackagePath::FPackagePath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 205 · function

```
FPackagePath::FPackagePath(const FPackagePath & Other)
```

AST · строки 205–208

```
207 Записывает в *this значение Other
```

<a id="sym-1239581"></a>

## FPackagePath::Empty

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 210 · function

```
void FPackagePath::Empty()
```

AST · строки 210–213

```
212 Записывает в *this значение FPackagePath()
```

<a id="sym-1239582"></a>

## FPackagePath::FromPackageNameChecked

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 215 · function

```
FPackagePath FPackagePath::FromPackageNameChecked(FStringView InPackageName)
```

AST с фрагментами · строки 215–224

```
217 Объявляет — FPackagePath PackagePath;
218 Если (!TryFromPackageName(InPackageName, PackagePath))
220   Вызывает UE_LOGF(LogPackageName, Error, "FromPackageNameChecked: Invalid LongPackageName \"%.*ls\"", InPackageName.Len(), InPackageName.GetData())
223 Возвращает PackagePath
```

<a id="sym-1239583"></a>

## FPackagePath::FromPackageNameChecked

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 226 · function

```
FPackagePath FPackagePath::FromPackageNameChecked(FName InPackageName)
```

AST · строки 226–231

```
228 Объявляет — TStringBuilder<256> PackageNameString;
229 Вызывает InPackageName.AppendString(PackageNameString)
230 Возвращает FromPackageNameChecked(PackageNameString)
```

<a id="sym-1239584"></a>

## FPackagePath::FromPackageNameChecked

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 233 · function

```
FPackagePath FPackagePath::FromPackageNameChecked(const TCHAR * InPackageName)
```

AST · строки 233–236

```
235 Возвращает FromPackageNameChecked(FStringView(InPackageName))
```

<a id="sym-1239585"></a>

## FPackagePath::TryFromPackageName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 238 · function

```
bool FPackagePath::TryFromPackageName(const TCHAR * InPackageName,FPackagePath & OutPackagePath)
```

AST · строки 238–241

```
240 Возвращает TryFromPackageName(FStringView(InPackageName), OutPackagePath)
```

<a id="sym-1239586"></a>

## FPackagePath::FromLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 243 · function

```
FPackagePath FPackagePath::FromLocalPath(FStringView InFilename)
```

AST · строки 243–247

```
245 Объявляет — EPackageSegment PackageSegment;
246 Возвращает FromLocalPath(InFilename, PackageSegment)
```

<a id="sym-1239587"></a>

## FPackagePath::operator !=

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 249 · function

```
bool FPackagePath::operator !=(const FPackagePath & Other) const
```

AST · строки 249–252

```
251 Возвращает !(*this == Other)
```

<a id="sym-1239588"></a>

## FPackagePath::GetPackageName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 254 · function

```
FString FPackagePath::GetPackageName() const
```

AST · строки 254–259

```
256 Объявляет — TStringBuilder<256> Result;
257 Вызывает AppendPackageName(Result)
258 Возвращает FString(Result)
```

<a id="sym-1239589"></a>

## FPackagePath::GetLocalFullPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 261 · function

```
FString FPackagePath::GetLocalFullPath() const
```

Возвращает результат GetLocalFullPath с аргументами EPackageSegment::Header. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает GetLocalFullPath(EPackageSegment::Header)
```

<a id="sym-1239590"></a>

## FPackagePath::GetHeaderExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 266 · function

```
EPackageExtension FPackagePath::GetHeaderExtension() const
```

AST · строки 266–269

```
268 Возвращает HeaderExtension
```

<a id="sym-1239591"></a>

## FPackagePath::GetExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 271 · function

```
EPackageExtension FPackagePath::GetExtension(EPackageSegment PackageSegment,FStringView & OutCustomExtension) const
```

AST · строки 271–282

```
273 Выбор ветви — switch (PackageSegment)
275   Ветка EPackageSegment::Header
276     Записывает в OutCustomExtension значение GetCustomExtension()
277     Возвращает HeaderExtension
278   Ветка default
279     Записывает в OutCustomExtension значение FStringView()
280     Возвращает SegmentToExtension(PackageSegment)
```

<a id="sym-1239592"></a>

## FPackagePath::GetExtensionString

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 284 · function

```
FStringView FPackagePath::GetExtensionString(EPackageSegment PackageSegment) const
```

AST · строки 284–300

```
286 Выбор ветви — switch (PackageSegment)
288   Ветка EPackageSegment::Header
289     Если (HeaderExtension == EPackageExtension::Custom)
291       Возвращает GetCustomExtension()
293     Иначе
295       Возвращает LexToString(HeaderExtension)
297   Ветка default
298     Возвращает LexToString(SegmentToExtension(PackageSegment))
```

<a id="sym-1239593"></a>

## FPackagePath::GetPossibleExtensions

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 325 · function

```
TConstArrayView<EPackageExtension> FPackagePath::GetPossibleExtensions(EPackageSegment PackageSegment) const
```

AST · строки 325–343

```
327 Объявляет — FStringView OutCustomExtension;
328 Объявляет — EPackageExtension Extension = GetExtension(PackageSegment, OutCustomExtension);
329 Если (Extension != EPackageExtension::Unspecified)
331   Возвращает TConstArrayView<EPackageExtension>(&UE::PackagePathPrivate::AllExtensions[static_cast<int>(Extension)], 1)
333 Иначе
335   Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
336     Объявляет — constexpr int NumHeaderSearchExtensions = 4;
337     Ветка препроцессора — #else
338       Объявляет — constexpr int NumHeaderSearchExtensions = 2;
340   Операция — static_assert(static_cast<int>(EPackageExtension::TextMap) == static_cast<int>(EPackageExtension::Asset) + 3, "Need to update the list of header extensions");
341   Возвращает TConstArrayView<EPackageExtension>(&UE::PackagePathPrivate::AllExtensions[static_cast<int>(EPackageExtension::Asset)], NumHeaderSearchExtensions)
```

<a id="sym-1239594"></a>

## FPackagePath::GetDebugName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 345 · function

```
FString FPackagePath::GetDebugName() const
```

Возвращает результат GetDebugName с аргументами EPackageSegment::Header. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает GetDebugName(EPackageSegment::Header)
```

<a id="sym-1239595"></a>

## FPackagePath::GetDebugNameText

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 350 · function

```
FText FPackagePath::GetDebugNameText() const
```

Возвращает результат GetDebugNameText с аргументами EPackageSegment::Header. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает GetDebugNameText(EPackageSegment::Header)
```

<a id="sym-1239596"></a>

## FPackagePath::GetDebugNameText

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 355 · function

```
FText FPackagePath::GetDebugNameText(EPackageSegment PackageSegment) const
```

AST · строки 355–358

```
357 Возвращает FText::FromString(GetDebugName(PackageSegment))
```

<a id="sym-1239597"></a>

## FPackagePath::GetDebugNameWithExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 360 · function

```
FString FPackagePath::GetDebugNameWithExtension() const
```

Возвращает результат GetDebugNameWithExtension с аргументами EPackageSegment::Header. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает GetDebugNameWithExtension(EPackageSegment::Header)
```

<a id="sym-1239598"></a>

## FPackagePath::GetDebugNameWithExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 365 · function

```
FString FPackagePath::GetDebugNameWithExtension(EPackageSegment PackageSegment) const
```

AST · строки 365–370

```
367 Объявляет — FString Result = GetDebugName(EPackageSegment::Header);
368 Обновляет Result операцией += с GetExtensionString(PackageSegment)
369 Возвращает Result
```

<a id="sym-1239599"></a>

## FPackagePath::operator =

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 374 · function

```
FPackagePath & FPackagePath::operator =(const FPackagePath & Other)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

Границы Ctags · строки 374–394

```
376 Если (this == &Other)
378   Возвращает *this
380 Записывает в PathDataLen значение Other.PathDataLen
381 Записывает в PackageNameRootLen значение Other.PackageNameRootLen
382 Записывает в FilePathRootLen значение Other.FilePathRootLen
383 Записывает в ExtensionLen значение Other.ExtensionLen
384 Записывает в IdType значение Other.IdType
385 Записывает в HeaderExtension значение Other.HeaderExtension
387 Объявляет — int32 StringDataLen = Other.GetStringDataLen();
388 Если (StringDataLen > 0)
390   Записывает в StringData значение MakeUnique<TCHAR[]>(StringDataLen)
391   Вызывает FMemory::Memcpy(StringData.Get(), Other.StringData.Get(), StringDataLen * sizeof(StringData.Get()[0]))
393 Возвращает *this
```

<a id="sym-1239600"></a>

## FPackagePath::TryFromMountedName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 396 · function

```
bool FPackagePath::TryFromMountedName(FStringView InPackageNameOrFilePath,FPackagePath & OutPackagePath)
```

AST · строки 396–418

```
398 Объявляет — TStringBuilder<64> PackageNameRoot;
399 Объявляет — TStringBuilder<64> FilePathRoot;
400 Объявляет — TStringBuilder<256> RelPath;
401 Объявляет — TStringBuilder<64> ObjectName;
402 Объявляет — TStringBuilder<16> CustomExtension;
403 Объявляет — EPackageExtension Extension;
404 Если (FPackageName::TryConvertToMountedPathComponents(InPackageNameOrFilePath, PackageNameRoot, FilePathRoot, RelPath, ObjectName, Extension, CustomExtension))
407   Если (ObjectName.Len() > 0)
409     Вызывает UE_LOGF(LogPackageName, Warning, "FPackagePath::TryFromMountedName was passed an ObjectPath (%.*ls) rather than a PackageName or FilePath;" " it will be converted to the PackageName." " Accepting ObjectPaths is deprecated behavior and will be removed in a future release;" " TryFromMountedName will fail on ObjectPaths.", InPackageNameOrFilePath.Len(), InPackageNameOrFilePath.GetData())
413   Записывает в OutPackagePath значение FromMountedComponents(PackageNameRoot, FilePathRoot, RelPath, Extension, CustomExtension)
414   Возвращает true
417 Возвращает false
```

<a id="sym-1239601"></a>

## FPackagePath::TryFromPackageName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 420 · function

```
bool FPackagePath::TryFromPackageName(FStringView InPackageName,FPackagePath & OutPackagePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 420–429

```
422 Если (!FPackageName::IsValidTextForLongPackageName(InPackageName))
424   Возвращает false
426 Записывает в OutPackagePath.IdType значение EPackageIdType::PackageOnlyPath
427 Вызывает OutPackagePath.SetStringData(InPackageName, FStringView(), FStringView(), FStringView())
428 Возвращает true
```

<a id="sym-1239602"></a>

## FPackagePath::TryFromPackageName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 431 · function

```
bool FPackagePath::TryFromPackageName(FName InPackageName,FPackagePath & OutPackagePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 431–436

```
433 Объявляет — TCHAR Buffer[FName::StringBufferSize];
434 Объявляет — FStringView PackageName(Buffer, InPackageName.ToString(Buffer));
435 Возвращает TryFromPackageName(PackageName, OutPackagePath)
```

<a id="sym-1239603"></a>

## FPackagePath::FromPackageNameUnchecked

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 438 · function

```
FPackagePath FPackagePath::FromPackageNameUnchecked(FName InPackageName)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 438–446

```
440 Объявляет — FPackagePath PackagePath;
441 Объявляет — TStringBuilder<256> PackageNameString;
442 Вызывает InPackageName.AppendString(PackageNameString)
443 Записывает в PackagePath.IdType значение EPackageIdType::PackageOnlyPath
444 Вызывает PackagePath.SetStringData(PackageNameString, FStringView(), FStringView(), FStringView())
445 Возвращает PackagePath
```

<a id="sym-1239604"></a>

## FPackagePath::FromLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 448 · function

```
FPackagePath FPackagePath::FromLocalPath(FStringView InFilename,EPackageSegment & PackageSegment)
```

AST · строки 448–472

```
450 Объявляет — FPackagePath PackagePath;
451 Записывает в PackagePath.IdType значение EPackageIdType::LocalOnlyPath
452 Объявляет — int32 ExtensionStart;
453 Объявляет — EPackageExtension Extension = ParseExtension(InFilename, &ExtensionStart);
454 Объявляет — FStringView CustomExtension;
455 Если (Extension == EPackageExtension::Custom)
457   Записывает в CustomExtension значение InFilename.RightChop(ExtensionStart)
459 Записывает в PackageSegment значение ExtensionToSegment(Extension)
460 Если (PackageSegment != EPackageSegment::Header)
462   Записывает в Extension значение EPackageExtension::Unspecified
463   Записывает в CustomExtension значение FStringView()
466 Объявляет — FString Filename(InFilename.Left(ExtensionStart));
467 Вызывает FPaths::NormalizeFilename(Filename)
469 Вызывает PackagePath.SetStringData(Filename, FStringView(), FStringView(), CustomExtension)
470 Записывает в PackagePath.HeaderExtension значение Extension
471 Возвращает PackagePath
```

<a id="sym-1239605"></a>

## FPackagePath::FromMountedComponents

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 474 · function

```
FPackagePath FPackagePath::FromMountedComponents(FStringView PackageNameRoot,FStringView FilePathRoot,FStringView RelPath,EPackageExtension InExtension,FStringView InCustomExtension)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 474–488

```
477 Если (ExtensionToSegment(InExtension) != EPackageSegment::Header)
479   Записывает в InExtension значение EPackageExtension::Unspecified
480   Записывает в InCustomExtension значение FStringView()
483 Объявляет — FPackagePath PackagePath;
484 Записывает в PackagePath.IdType значение EPackageIdType::MountedPath
485 Вызывает PackagePath.SetStringData(RelPath, PackageNameRoot, FilePathRoot, InCustomExtension)
486 Записывает в PackagePath.HeaderExtension значение InExtension
487 Возвращает PackagePath
```

<a id="sym-1239606"></a>

## FPackagePath::TryMatchCase

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 490 · function

```
bool FPackagePath::TryMatchCase(const FPackagePath & SourcePackagePath,FStringView FilePathToMatch,FPackagePath & OutPackagePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 490–544

```
493 Выбор ветви — switch (SourcePackagePath.IdType)
495   Ветка EPackageIdType::Empty
496     Возвращает false
497   Ветка EPackageIdType::MountedPath
499     Объявляет — FString RootPath = FPaths::ConvertRelativePathToFull(FString(SourcePackagePath.GetFilePathRoot()));
500     Объявляет — FString RelativePathOnDisk = FPaths::ConvertRelativePathToFull( FString(FPathViews::GetBaseFilenameWithPath(FilePathToMatch)));
503     Если (!FPaths::MakePathRelativeTo(RelativePathOnDisk, *RootPath) || !FStringView(RelativePathOnDisk).Equals(SourcePackagePath.GetPathData(), ESearchCase::IgnoreCase))
506       Возвращает false
510     Объявляет — FPackagePath Result = FromMountedComponents(SourcePackagePath.GetPackageNameRoot(), SourcePackagePath.GetFilePathRoot(), RelativePathOnDisk, SourcePackagePath.GetHeaderExtension(), SourcePackagePath.GetCustomExtension());
513     Записывает в OutPackagePath значение MoveTemp(Result)
514     Возвращает true
516   Ветка EPackageIdType::PackageOnlyPath
518     Если (!SourcePackagePath.TryConvertToMounted())
520       Возвращает false
522     Возвращает TryMatchCase(SourcePackagePath, FilePathToMatch, OutPackagePath)
524   Ветка EPackageIdType::LocalOnlyPath
526     Объявляет — FString SourceBasePath = FPaths::ConvertRelativePathToFull(SourcePackagePath.GetLocalBaseFilenameWithPath());
527     Объявляет — FString TargetBasePath = FPaths::ConvertRelativePathToFull( FString(FPathViews::GetBaseFilenameWithPath(FilePathToMatch)));
529     Если (!SourceBasePath.Equals(TargetBasePath, ESearchCase::IgnoreCase))
531       Возвращает false
535     Объявляет — FPackagePath Result = FromLocalPath(TargetBasePath);
536     Вызывает Result.SetHeaderExtension(SourcePackagePath.HeaderExtension, SourcePackagePath.GetCustomExtension())
537     Записывает в OutPackagePath значение MoveTemp(Result)
538     Возвращает true
540   Ветка default
541     Вызывает checkNoEntry()
542     Возвращает false
```

<a id="sym-1239607"></a>

## FPackagePath::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 546 · function

```
bool FPackagePath::operator ==(const FPackagePath & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 546–625

```
549 Объявляет — auto CompareByLocalPath = [](const FPackagePath& A, const FPackagePath& B) { FString ABaseFilenameWithPath = FPaths::ConvertRelativePathToFull(A.GetLocalBaseFilenameWithPath()); FString BBaseFilenameWithPath = FPaths::ConvertRelativePathToFull(B.GetLocalBaseFilenameWithPath()); return ABaseFilenameWithPath.Equals(BBaseFilenameWithPath, ESearchCase::IgnoreCase); };
555 Объявляет — auto CompareByPackageName = [](const FPackagePath& A, const FPackagePath& B) { TStringBuilder<256> AName; TStringBuilder<256> BName; A.AppendPackageName(AName); B.AppendPackageName(BName); return FStringView(AName).Equals(FStringView(BName), ESearchCase::IgnoreCase); };
564 Выбор ветви — switch (IdType)
566   Ветка EPackageIdType::Empty
567     Возвращает Other.IsEmpty()
568   Ветка EPackageIdType::MountedPath
569     Выбор ветви — switch (Other.IdType)
571       Ветка EPackageIdType::Empty
572         Возвращает false
573       Ветка EPackageIdType::MountedPath
574         Возвращает CompareByPackageName(*this, Other)
575       Ветка EPackageIdType::PackageOnlyPath
576         Возвращает CompareByPackageName(*this, Other)
577       Ветка EPackageIdType::LocalOnlyPath
578         Возвращает CompareByLocalPath(*this, Other)
579       Ветка default
580         Вызывает checkNoEntry()
581         Возвращает false
583   Ветка EPackageIdType::PackageOnlyPath
584     Выбор ветви — switch (Other.IdType)
586       Ветка EPackageIdType::Empty
587         Возвращает false
588       Ветка EPackageIdType::MountedPath
589         Возвращает CompareByPackageName(*this, Other)
590       Ветка EPackageIdType::PackageOnlyPath
591         Возвращает CompareByPackageName(*this, Other)
592       Ветка EPackageIdType::LocalOnlyPath
593         Если (!TryConvertToMounted() || !Other.TryConvertToMounted())
595           Возвращает false
597         Возвращает CompareByPackageName(*this, Other)
598       Ветка default
599         Вызывает checkNoEntry()
600         Возвращает false
602   Ветка EPackageIdType::LocalOnlyPath
603     Выбор ветви — switch (Other.IdType)
605       Ветка EPackageIdType::Empty
606         Возвращает false
607       Ветка EPackageIdType::MountedPath
608         Возвращает CompareByLocalPath(*this, Other)
609       Ветка EPackageIdType::PackageOnlyPath
610         Если (!TryConvertToMounted() || !Other.TryConvertToMounted())
612           Возвращает false
614         Возвращает CompareByPackageName(*this, Other)
615       Ветка EPackageIdType::LocalOnlyPath
616         Возвращает CompareByLocalPath(*this, Other)
617       Ветка default
618         Вызывает checkNoEntry()
619         Возвращает false
621   Ветка default
622     Вызывает checkNoEntry()
623     Возвращает false
```

<a id="sym-1239608"></a>

## FPackagePath::operator ==::__anone5fa112b0102

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 550 · function

```
FPackagePath::operator ==::__anone5fa112b0102(const FPackagePath& A, const FPackagePath& B)
```

Лямбда AST · строки 550–554

```
549 Захват лямбды — []
551 Объявляет — FString ABaseFilenameWithPath = FPaths::ConvertRelativePathToFull(A.GetLocalBaseFilenameWithPath());
552 Объявляет — FString BBaseFilenameWithPath = FPaths::ConvertRelativePathToFull(B.GetLocalBaseFilenameWithPath());
553 Возвращает ABaseFilenameWithPath.Equals(BBaseFilenameWithPath, ESearchCase::IgnoreCase)
```

<a id="sym-1239609"></a>

## FPackagePath::operator ==::__anone5fa112b0202

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 556 · function

```
FPackagePath::operator ==::__anone5fa112b0202(const FPackagePath& A, const FPackagePath& B)
```

Лямбда AST · строки 556–562

```
555 Захват лямбды — []
557 Объявляет — TStringBuilder<256> AName;
558 Объявляет — TStringBuilder<256> BName;
559 Вызывает A.AppendPackageName(AName)
560 Вызывает B.AppendPackageName(BName)
561 Возвращает FStringView(AName).Equals(FStringView(BName), ESearchCase::IgnoreCase)
```

<a id="sym-1239610"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 627 · function

```
FArchive & operator <<(FArchive & Ar,FPackagePath & PackagePath)
```

Границы Ctags · строки 627–667

```
629 Вызывает checkf(!Ar.IsPersistent(), TEXT("PackagePath is transient and does not support serialization to Persistent storage."))
630 Объявляет — uint8 IntIdType = static_cast<uint8>(PackagePath.IdType);
631 Объявляет — uint8 IntHeaderExtension = static_cast<uint8>(PackagePath.HeaderExtension);
632 Объявляет — TUniquePtr<TCHAR[]> StringData = nullptr;
634 Операция — Ar << IntIdType
635 Операция — Ar << IntHeaderExtension
636 Операция — Ar << PackagePath.PathDataLen
637 Операция — Ar << PackagePath.PackageNameRootLen
638 Операция — Ar << PackagePath.FilePathRootLen
639 Операция — Ar << PackagePath.ExtensionLen
641 Объявляет — const int32 StringDataLen = PackagePath.GetStringDataLen();
642 Если (Ar.IsLoading())
644   Записывает в PackagePath.IdType значение static_cast<FPackagePath::EPackageIdType>(IntIdType)
645   Записывает в PackagePath.HeaderExtension значение static_cast<EPackageExtension>(IntHeaderExtension)
646   Если (StringDataLen > 0)
648     Объявляет — FString SerializerString;
649     Операция — Ar << SerializerString
650     Вызывает PackagePath.StringData.Reset(new TCHAR[StringDataLen])
651     Вызывает FMemory::Memcpy(PackagePath.StringData.Get(), *SerializerString, StringDataLen * sizeof(SerializerString[0]))
653   Иначе
655     Вызывает PackagePath.StringData.Reset()
658 Иначе
660   Если (StringDataLen > 0)
662     Объявляет — FString SerializerString = FString::ConstructFromPtrSize(PackagePath.StringData.Get(), StringDataLen);
663     Операция — Ar << SerializerString
666 Возвращает Ar
```

<a id="sym-1239611"></a>

## FPackagePath::IsEmpty

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 669 · function

```
bool FPackagePath::IsEmpty() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

Результат определяет оператор == для левого операнда IdType и правого операнда EPackageIdType::Empty.

AST · строки 669–672

```
671 Возвращает IdType == EPackageIdType::Empty
```

<a id="sym-1239612"></a>

## FPackagePath::IsMountedPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 674 · function

```
bool FPackagePath::IsMountedPath() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 674–690

```
676 Выбор ветви — switch (IdType)
678   Ветка EPackageIdType::Empty
679     Возвращает false
680   Ветка EPackageIdType::MountedPath
681     Возвращает true
682   Ветка EPackageIdType::PackageOnlyPath
683     Возвращает TryConvertToMounted()
684   Ветка EPackageIdType::LocalOnlyPath
685     Возвращает TryConvertToMounted()
686   Ветка default
687     Вызывает checkNoEntry()
688     Возвращает false
```

<a id="sym-1239613"></a>

## FPackagePath::HasPackageName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 692 · function

```
bool FPackagePath::HasPackageName() const
```

AST · строки 692–708

```
694 Выбор ветви — switch (IdType)
696   Ветка EPackageIdType::Empty
697     Возвращает false
698   Ветка EPackageIdType::MountedPath
699     Возвращает true
700   Ветка EPackageIdType::PackageOnlyPath
701     Возвращает true
702   Ветка EPackageIdType::LocalOnlyPath
703     Возвращает TryConvertToMounted()
704   Ветка default
705     Вызывает checkNoEntry()
706     Возвращает false
```

<a id="sym-1239614"></a>

## FPackagePath::HasLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 710 · function

```
bool FPackagePath::HasLocalPath() const
```

AST · строки 710–726

```
712 Выбор ветви — switch (IdType)
714   Ветка EPackageIdType::Empty
715     Возвращает false
716   Ветка EPackageIdType::MountedPath
717     Возвращает true
718   Ветка EPackageIdType::PackageOnlyPath
719     Возвращает TryConvertToMounted()
720   Ветка EPackageIdType::LocalOnlyPath
721     Возвращает true
722   Ветка default
723     Вызывает checkNoEntry()
724     Возвращает false
```

<a id="sym-1239615"></a>

## FPackagePath::AppendPackageName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 728 · function

```
void FPackagePath::AppendPackageName(FStringBuilderBase & Builder) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 728–751

```
730 Выбор ветви — switch (IdType)
732   Ветка EPackageIdType::Empty
733     Завершает вызов без значения
734   Ветка EPackageIdType::MountedPath
735     Операция — Builder << GetPackageNameRoot() << GetPathData()
736     Завершает вызов без значения
737   Ветка EPackageIdType::PackageOnlyPath
738     Операция — Builder << GetPathData()
739     Завершает вызов без значения
740   Ветка EPackageIdType::LocalOnlyPath
741     Если (!TryConvertToMounted())
743       Завершает вызов без значения
745     Вызывает AppendPackageName(Builder)
746     Завершает вызов без значения
747   Ветка default
748     Вызывает checkNoEntry()
749     Завершает вызов без значения
```

<a id="sym-1239616"></a>

## FPackagePath::GetPackageFName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 753 · function

```
FName FPackagePath::GetPackageFName() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 753–762

```
755 Объявляет — TStringBuilder<256> Builder;
756 Вызывает AppendPackageName(Builder)
757 Если (Builder.Len() == 0)
759   Возвращает NAME_None
761 Возвращает FName(Builder)
```

<a id="sym-1239617"></a>

## FPackagePath::GetLocalFullPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 764 · function

```
FString FPackagePath::GetLocalFullPath(EPackageSegment PackageSegment) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 764–769

```
766 Объявляет — TStringBuilder<256> Result;
767 Вызывает AppendLocalFullPath(Result, PackageSegment)
768 Возвращает FString(Result)
```

<a id="sym-1239618"></a>

## FPackagePath::AppendLocalFullPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 771 · function

```
void FPackagePath::AppendLocalFullPath(FStringBuilderBase & Builder) const
```

Передаёт управление AppendLocalFullPath с аргументами Builder, EPackageSegment::Header. Сам вызов записан как отдельная инструкция.

AST · строки 771–774

```
773 Вызывает AppendLocalFullPath(Builder, EPackageSegment::Header)
```

<a id="sym-1239619"></a>

## FPackagePath::AppendLocalFullPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 776 · function

```
void FPackagePath::AppendLocalFullPath(FStringBuilderBase & Builder,EPackageSegment PackageSegment) const
```

AST · строки 776–822

```
778 Объявляет — const int32 BeforeLen = Builder.Len();
779 Вызывает AppendLocalBaseFilenameWithPath(Builder)
780 Если (Builder.Len() == BeforeLen)
782   Завершает вызов без значения
785 Объявляет — FStringView UnusedCustomExtension;
786 Объявляет — EPackageExtension Extension = GetExtension(PackageSegment, UnusedCustomExtension);
787 Если (Extension == EPackageExtension::Custom)
789   Операция — Builder << GetCustomExtension()
791 Иначе
793   Если (Extension == EPackageExtension::Unspecified)
795     Вызывает check(PackageSegment == EPackageSegment::Header)
796     Объявляет — FPackagePath FoundPackage;
797     Если (FPackageName::DoesPackageExist(*this, &FoundPackage))
799       Записывает в Extension значение FoundPackage.GetHeaderExtension()
801       Вызывает check(Extension != EPackageExtension::Custom)
804       Вызывает SetHeaderExtension(Extension)
806     Иначе
808       Вызывает UE_LOGF(LogPackageName, Warning, "GetLocalFullPath called on FPackagePath %ls which has an unspecified header extension," " and the path does not exist on disk. Assuming EPackageExtension::Asset.", Builder.ToString() + BeforeLen)
813       Вызывает UE_CALL_ONCE([]() { FDebug::DumpStackTraceToLog(ELogVerbosity::Display); })
817       Записывает в Extension значение EPackageExtension::Asset
820   Операция — Builder << LexToString(Extension)
```

<a id="sym-1239620"></a>

## FPackagePath::AppendLocalFullPath::__anone5fa112b0302

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 814 · function

```
FPackagePath::AppendLocalFullPath::__anone5fa112b0302()
```

Лямбда AST · строки 814–816

```
813 Захват лямбды — []
815 Вызывает FDebug::DumpStackTraceToLog(ELogVerbosity::Display)
```

<a id="sym-1239621"></a>

## FPackagePath::GetLocalBaseFilenameWithPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 824 · function

```
FString FPackagePath::GetLocalBaseFilenameWithPath() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 824–829

```
826 Объявляет — TStringBuilder<256> Result;
827 Вызывает AppendLocalBaseFilenameWithPath(Result)
828 Возвращает FString(Result)
```

<a id="sym-1239622"></a>

## FPackagePath::AppendLocalBaseFilenameWithPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 831 · function

```
void FPackagePath::AppendLocalBaseFilenameWithPath(FStringBuilderBase & Builder) const
```

AST · строки 831–854

```
833 Выбор ветви — switch (IdType)
835   Ветка EPackageIdType::Empty
836     Завершает вызов без значения
837   Ветка EPackageIdType::MountedPath
838     Операция — Builder << GetFilePathRoot() << GetPathData()
839     Завершает вызов без значения
840   Ветка EPackageIdType::PackageOnlyPath
841     Если (!TryConvertToMounted())
843       Завершает вызов без значения
845     Вызывает AppendLocalBaseFilenameWithPath(Builder)
846     Завершает вызов без значения
847   Ветка EPackageIdType::LocalOnlyPath
848     Операция — Builder << GetPathData()
849     Завершает вызов без значения
850   Ветка default
851     Вызывает checkNoEntry()
852     Завершает вызов без значения
```

<a id="sym-1239623"></a>

## FPackagePath::GetDebugName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 856 · function

```
FString FPackagePath::GetDebugName(EPackageSegment PackageSegment) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 856–883

```
858 Объявляет — FString Result;
859 Выбор ветви — switch (IdType)
861   Ветка EPackageIdType::MountedPath
862     Записывает в Result значение GetPackageName()
863     Выходит из ближайшего цикла или switch — break;
864   Ветка EPackageIdType::PackageOnlyPath
865     Записывает в Result значение GetPackageName()
866     Выходит из ближайшего цикла или switch — break;
867   Ветка EPackageIdType::LocalOnlyPath
868     Записывает в Result значение GetLocalFullPath()
869     Выходит из ближайшего цикла или switch — break;
870   Ветка EPackageIdType::Empty
871     Записывает в Result значение FString()
872     Выходит из ближайшего цикла или switch — break;
873   Ветка default
875     Записывает в Result значение TEXT("InvalidPackagePathIdType")
876     Выходит из ближайшего цикла или switch — break;
878 Если (PackageSegment != EPackageSegment::Header)
880   Обновляет Result операцией += с FString::Printf(TEXT("(%s)"), LexToString(PackageSegment))
882 Возвращает Result
```

<a id="sym-1239624"></a>

## FPackagePath::GetPackageNameOrFallback

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 885 · function

```
FString FPackagePath::GetPackageNameOrFallback() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 885–901

```
887 Выбор ветви — switch (IdType)
889   Ветка EPackageIdType::Empty
890     Возвращает TEXT("")
891   Ветка EPackageIdType::MountedPath
892     Возвращает GetPackageName()
893   Ветка EPackageIdType::PackageOnlyPath
894     Возвращает GetPackageName()
895   Ветка EPackageIdType::LocalOnlyPath
896     Возвращает GetLocalFullPath()
897   Ветка default
898     Вызывает checkNoEntry()
899     Возвращает TEXT("")
```

<a id="sym-1239625"></a>

## FPackagePath::SetHeaderExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 903 · function

```
void FPackagePath::SetHeaderExtension(EPackageExtension Extension,FStringView CustomExtension) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 903–915

```
905 Если (IsEmpty())
907   Завершает вызов без значения
909 Вызывает check(ExtensionToSegment(Extension) == EPackageSegment::Header)
910 Если (Extension == EPackageExtension::Custom)
912   Вызывает SetStringData(GetPathData(), GetPackageNameRoot(), GetFilePathRoot(), CustomExtension)
914 Записывает в HeaderExtension значение Extension
```

<a id="sym-1239626"></a>

## FPackagePath::GetPathData

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 917 · function

```
FStringView FPackagePath::GetPathData() const
```

AST · строки 917–920

```
919 Возвращает FStringView(StringData.Get(), PathDataLen)
```

<a id="sym-1239627"></a>

## FPackagePath::GetPackageNameRoot

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 922 · function

```
FStringView FPackagePath::GetPackageNameRoot() const
```

AST · строки 922–925

```
924 Возвращает FStringView(StringData.Get() + PathDataLen, PackageNameRootLen)
```

<a id="sym-1239628"></a>

## FPackagePath::GetFilePathRoot

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 927 · function

```
FStringView FPackagePath::GetFilePathRoot() const
```

AST · строки 927–930

```
929 Возвращает FStringView(StringData.Get() + PathDataLen + PackageNameRootLen, FilePathRootLen)
```

<a id="sym-1239629"></a>

## FPackagePath::GetCustomExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 932 · function

```
FStringView FPackagePath::GetCustomExtension() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH
```

AST · строки 932–935

```
934 Возвращает FStringView(StringData.Get() + PathDataLen + PackageNameRootLen + FilePathRootLen, ExtensionLen)
```

<a id="sym-1239630"></a>

## FPackagePath::SetStringData

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 937 · function

```
void FPackagePath::SetStringData(FStringView PathData,FStringView PackageNameRoot,FStringView FilePathRoot,FStringView CustomExtension) const
```

AST · строки 937–975

```
939 Вызывает checkf(PathData.Len() <= TNumericLimits<decltype(PathDataLen)>::Max(), TEXT("Maximum length for FPackagePath::PathData is %d"), TNumericLimits<decltype(PathDataLen)>::Max())
942 Вызывает checkf(PackageNameRoot.Len() <= TNumericLimits<decltype(PackageNameRootLen)>::Max(), TEXT("Maximum length for FPackagePath::PackageNameRoot is %d"), TNumericLimits<decltype(PackageNameRootLen)>::Max())
945 Вызывает checkf(FilePathRoot.Len() <= TNumericLimits<decltype(FilePathRootLen)>::Max(), TEXT("Maximum length for FPackagePath::FilePathRoot is %d"), TNumericLimits<decltype(FilePathRootLen)>::Max())
947 Вызывает checkf(CustomExtension.Len() <= TNumericLimits<decltype(ExtensionLen)>::Max(), TEXT("Maximum length for FPackagePath::CustomExtension is %d"), TNumericLimits<decltype(ExtensionLen)>::Max())
949 Записывает в PathDataLen значение static_cast<uint16>(PathData.Len())
950 Записывает в PackageNameRootLen значение static_cast<uint16>(PackageNameRoot.Len())
951 Записывает в FilePathRootLen значение static_cast<uint16>(FilePathRoot.Len())
952 Записывает в ExtensionLen значение static_cast<uint16>(CustomExtension.Len())
954 Объявляет — int32 StringDataLen = GetStringDataLen();
955 Если (StringDataLen != 0)
959   Объявляет — TUniquePtr<TCHAR[]> NewStringData(new TCHAR[StringDataLen]);
960   Объявляет — TCHAR* StringPtr = NewStringData.Get();
961   Объявляет — int32 Offset = 0;
962   Вызывает FMemory::Memcpy(StringPtr + Offset, PathData.GetData(), PathDataLen * sizeof(PathData[0]))
963   Обновляет Offset операцией += с PathDataLen
964   Вызывает FMemory::Memcpy(StringPtr + Offset, PackageNameRoot.GetData(), PackageNameRootLen * sizeof(PackageNameRoot[0]))
965   Обновляет Offset операцией += с PackageNameRootLen
966   Вызывает FMemory::Memcpy(StringPtr + Offset, FilePathRoot.GetData(), FilePathRootLen * sizeof(FilePathRoot[0]))
967   Обновляет Offset операцией += с FilePathRootLen
968   Вызывает FMemory::Memcpy(StringPtr + Offset, CustomExtension.GetData(), ExtensionLen * sizeof(CustomExtension[0]))
969   Записывает в StringData значение MoveTemp(NewStringData)
971 Иначе
973   Вызывает StringData.Reset()
```

<a id="sym-1239631"></a>

## FPackagePath::GetStringDataLen

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 977 · function

```
int32 FPackagePath::GetStringDataLen() const
```

AST · строки 977–980

```
979 Возвращает static_cast<int32>(PathDataLen + PackageNameRootLen + FilePathRootLen + ExtensionLen)
```

<a id="sym-1239632"></a>

## FPackagePath::TryConvertToMounted

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 982 · function

```
bool FPackagePath::TryConvertToMounted() const
```

AST · строки 982–1015

```
984 Объявляет — FPackagePath NewPath;
985 Выбор ветви — switch (IdType)
987   Ветка EPackageIdType::Empty
988     Возвращает false
989   Ветка EPackageIdType::MountedPath
990     Возвращает true
991   Ветка EPackageIdType::PackageOnlyPath
993     Если (!TryFromMountedName(GetPathData(), NewPath))
995       Возвращает false
997     Выходит из ближайшего цикла или switch — break;
999   Ветка EPackageIdType::LocalOnlyPath
1001     Если (!TryFromMountedName(GetPathData(), NewPath))
1003       Возвращает false
1005     Выходит из ближайшего цикла или switch — break;
1007   Ветка default
1008     Вызывает checkNoEntry()
1009     Возвращает false
1012 Записывает в IdType значение EPackageIdType::MountedPath
1013 Вызывает SetStringData(NewPath.GetPathData(), NewPath.GetPackageNameRoot(), NewPath.GetFilePathRoot(), GetCustomExtension())
1014 Возвращает true
```

<a id="sym-1239633"></a>

## FPackagePath::operator =

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1019 · function

```
FPackagePath & FPackagePath::operator =(const FPackagePath & Other)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

Границы Ctags · строки 1019–1024

```
1021 Записывает в PackageName значение Other.PackageName
1022 Записывает в HeaderExtension значение Other.HeaderExtension
1023 Возвращает *this
```

<a id="sym-1239634"></a>

## FPackagePath::TryFromMountedName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1026 · function

```
bool FPackagePath::TryFromMountedName(FStringView InPackageNameOrHeaderFilePath,FPackagePath & OutPackagePath)
```

AST · строки 1026–1037

```
1028 Если (FPackageName::IsValidLongPackageName(InPackageNameOrHeaderFilePath))
1030   Записывает в OutPackagePath.PackageName значение FName(InPackageNameOrHeaderFilePath)
1032 Иначе
1034   Записывает в OutPackagePath.PackageName значение FName(FPackageName::FilenameToLongPackageName(FString(InPackageNameOrHeaderFilePath)))
1036 Возвращает true
```

<a id="sym-1239635"></a>

## FPackagePath::TryFromPackageName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1039 · function

```
bool FPackagePath::TryFromPackageName(FStringView InPackageName,FPackagePath & OutPackagePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

AST · строки 1039–1047

```
1041 Если (!FPackageName::IsValidTextForLongPackageName(InPackageName))
1043   Возвращает false
1045 Записывает в OutPackagePath.PackageName значение FName(InPackageName)
1046 Возвращает true
```

<a id="sym-1239636"></a>

## FPackagePath::TryFromPackageName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1049 · function

```
bool FPackagePath::TryFromPackageName(FName InPackageName,FPackagePath & OutPackagePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

AST · строки 1049–1059

```
1051 Объявляет — TStringBuilder<256> PackageNameString;
1052 Вызывает InPackageName.AppendString(PackageNameString)
1053 Если (!FPackageName::IsValidTextForLongPackageName(PackageNameString))
1055   Возвращает false
1057 Записывает в OutPackagePath.PackageName значение InPackageName
1058 Возвращает true
```

<a id="sym-1239637"></a>

## FPackagePath::FromPackageNameUnchecked

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1061 · function

```
FPackagePath FPackagePath::FromPackageNameUnchecked(FName InPackageName)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

AST · строки 1061–1066

```
1063 Объявляет — FPackagePath PackagePath;
1064 Записывает в PackagePath.PackageName значение InPackageName
1065 Возвращает PackagePath
```

<a id="sym-1239638"></a>

## FPackagePath::FromLocalPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1068 · function

```
FPackagePath FPackagePath::FromLocalPath(FStringView InFilename,EPackageSegment & OutPackageSegment)
```

AST · строки 1068–1087

```
1070 Объявляет — int32 ExtensionStart;
1071 Объявляет — EPackageExtension Extension = ParseExtension(InFilename, &ExtensionStart);
1072 Записывает в OutPackageSegment значение ExtensionToSegment(Extension)
1073 Если (OutPackageSegment != EPackageSegment::Header)
1075   Записывает в Extension значение EPackageExtension::Unspecified
1077 Объявляет — FString FileNameString(InFilename.Left(ExtensionStart));
1078 Объявляет — FString PackageNameString;
1079 Если (!FPackageName::TryConvertFilenameToLongPackageName(FileNameString, PackageNameString))
1081   Вызывает UE_LOGF(LogPackageName, Error, "FromLocalPath: Failed converting filename \"%ls\" to package name", *FileNameString)
1083 Объявляет — FPackagePath PackagePath;
1084 Записывает в PackagePath.PackageName значение FName(PackageNameString)
1085 Записывает в PackagePath.HeaderExtension значение Extension
1086 Возвращает PackagePath
```

<a id="sym-1239639"></a>

## FPackagePath::FromMountedComponents

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1089 · function

```
FPackagePath FPackagePath::FromMountedComponents(FStringView PackageNameRoot,FStringView FilePathRoot,FStringView RelPath,EPackageExtension InExtension,FStringView InCustomExtension)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

AST · строки 1089–1114

```
1092 Если (ExtensionToSegment(InExtension) != EPackageSegment::Header)
1094   Записывает в InExtension значение EPackageExtension::Unspecified
1095   Записывает в InCustomExtension значение FStringView()
1097 Если (!InCustomExtension.IsEmpty())
1099   Вызывает checkNoEntry()
1101 Объявляет — TStringBuilder<256> FileNameString;
1102 Вызывает FileNameString.Append(FilePathRoot)
1103 Вызывает FileNameString.Append(RelPath)
1105 Объявляет — FString PackageNameString;
1106 Если (!FPackageName::TryConvertFilenameToLongPackageName(FString(FileNameString), PackageNameString))
1108   Вызывает UE_LOGF(LogPackageName, Error, "FromMountedComponents: Invalid FileName \"%ls\"", *FileNameString)
1110 Объявляет — FPackagePath PackagePath;
1111 Записывает в PackagePath.PackageName значение FName(PackageNameString)
1112 Записывает в PackagePath.HeaderExtension значение InExtension
1113 Возвращает PackagePath
```

<a id="sym-1239640"></a>

## FPackagePath::TryMatchCase

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1116 · function

```
bool FPackagePath::TryMatchCase(const FPackagePath & SourcePackagePath,FStringView FilePathToMatch,FPackagePath & OutPackagePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1116–1119

```
1118 Возвращает true
```

<a id="sym-1239641"></a>

## FPackagePath::operator ==

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1121 · function

```
bool FPackagePath::operator ==(const FPackagePath & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

Результат определяет оператор == для левого операнда Other.PackageName и правого операнда PackageName.

AST · строки 1121–1124

```
1123 Возвращает Other.PackageName == PackageName
```

<a id="sym-1239642"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1126 · function

```
FArchive & operator <<(FArchive & Ar,FPackagePath & PackagePath)
```

Границы Ctags · строки 1126–1130

```
1128 Вызывает unimplemented()
1129 Возвращает Ar
```

<a id="sym-1239643"></a>

## FPackagePath::IsEmpty

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1132 · function

```
bool FPackagePath::IsEmpty() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

Возвращает результат PackageName.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1135

```
1134 Возвращает PackageName.IsNone()
```

<a id="sym-1239644"></a>

## FPackagePath::IsMountedPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1137 · function

```
bool FPackagePath::IsMountedPath() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1137–1140

```
1139 Возвращает true
```

<a id="sym-1239645"></a>

## FPackagePath::AppendPackageName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1142 · function

```
void FPackagePath::AppendPackageName(FStringBuilderBase & Builder) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

Передаёт управление PackageName.AppendString с аргументами Builder. Сам вызов записан как отдельная инструкция.

AST · строки 1142–1145

```
1144 Вызывает PackageName.AppendString(Builder)
```

<a id="sym-1239646"></a>

## FPackagePath::GetPackageFName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1147 · function

```
FName FPackagePath::GetPackageFName() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

AST · строки 1147–1150

```
1149 Возвращает PackageName
```

<a id="sym-1239647"></a>

## FPackagePath::GetLocalFullPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1152 · function

```
FString FPackagePath::GetLocalFullPath(EPackageSegment PackageSegment) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

AST · строки 1152–1169

```
1154 Если (!PackageName.IsNone())
1156   Объявляет — FString PackageNameString = PackageName.ToString();
1157   Объявляет — EPackageExtension Extension = PackageSegment == EPackageSegment::Header ? HeaderExtension : SegmentToExtension(PackageSegment);
1158   Объявляет — FString Result;
1159   Если (FPackageName::TryConvertLongPackageNameToFilename(PackageNameString, Result, LexToString(Extension)))
1161     Возвращает Result
1163   Иначе
1165     Вызывает UE_LOGF(LogPackageName, Error, "GetLocalFullPath: Failed converting package name \"%ls\" to file name", *PackageNameString)
1168 Возвращает TEXT("")
```

<a id="sym-1239648"></a>

## FPackagePath::GetLocalBaseFilenameWithPath

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1171 · function

```
FString FPackagePath::GetLocalBaseFilenameWithPath() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

AST · строки 1171–1187

```
1173 Если (!PackageName.IsNone())
1175   Объявляет — FString PackageNameString = PackageName.ToString();
1176   Объявляет — FString Result;
1177   Если (FPackageName::TryConvertLongPackageNameToFilename(PackageNameString, Result))
1179     Возвращает Result
1181   Иначе
1183     Вызывает UE_LOGF(LogPackageName, Error, "GetLocalBaseFilenameWithPath: Failed converting package name \"%ls\" to file name", *PackageNameString)
1186 Возвращает TEXT("")
```

<a id="sym-1239649"></a>

## FPackagePath::GetDebugName

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1189 · function

```
FString FPackagePath::GetDebugName(EPackageSegment PackageSegment) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

Возвращает результат PackageName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1189–1192

```
1191 Возвращает PackageName.ToString()
```

<a id="sym-1239650"></a>

## FPackagePath::GetPackageNameOrFallback

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1194 · function

```
FString FPackagePath::GetPackageNameOrFallback() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

Возвращает результат GetPackageName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1194–1197

```
1196 Возвращает GetPackageName()
```

<a id="sym-1239651"></a>

## FPackagePath::SetHeaderExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1199 · function

```
void FPackagePath::SetHeaderExtension(EPackageExtension Extension,FStringView CustomExtension) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

AST · строки 1199–1206

```
1201 Если (!CustomExtension.IsEmpty())
1203   Вызывает checkNoEntry()
1205 Записывает в HeaderExtension значение Extension
```

<a id="sym-1239652"></a>

## FPackagePath::GetCustomExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePath.cpp, строка 1208 · function

```
FStringView FPackagePath::GetCustomExtension() const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_SUPPORT_FULL_PACKAGEPATH → #else
```

Возвращает результат FStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1211

```
1210 Возвращает FStringView()
```

<a id="sym-1239653"></a>

## FPackagePathTest::FPackagePathTest

Source/Runtime/CoreUObject/Private/Misc/PackagePathTest.cpp, строка 19 · function

```
FPackagePathTest::FPackagePathTest(const FString & InName,const bool bInComplexTask)
```

AST · строки 19–22

```
20 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
21 Пустое тело функции.
```

<a id="sym-1239654"></a>

## FPackagePathTest::Errorf

Source/Runtime/CoreUObject/Private/Misc/PackagePathTest.cpp, строка 25 · function

```
const TCHAR * FPackagePathTest::Errorf(const FmtType & Format,Types...Args)
```

AST · строки 25–30

```
27 Вызывает ErrorText.Reset()
28 Вызывает ErrorText.Appendf(Format, Forward<Types>(Args)...)
29 Возвращает ErrorText.ToString()
```

<a id="sym-1239655"></a>

## FPackagePathTest::RunTest

Source/Runtime/CoreUObject/Private/Misc/PackagePathTest.cpp, строка 32 · function

```
bool FPackagePathTest::RunTest(const FString & Parameters)
```

AST · строки 32–37

```
34 Вызывает RunTestParseExtension()
35 Вызывает RunTestIsPackageExtension()
36 Возвращает !HasAnyErrors()
```

<a id="sym-1239656"></a>

## FPackagePathTest::RunTestParseExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePathTest.cpp, строка 39 · function

```
void FPackagePathTest::RunTestParseExtension()
```

AST · строки 39–75

```
41 Объявляет — auto TestExtension = [this](EPackageExtension Extension) { TStringBuilder<64> Path; const FStringView PathWithoutExtension = TEXTVIEW("d:\\Root\\Dir\\Filename"); Path << PathWithoutExtension << LexToString(Extension); int32 ExtensionStart; EPackageExtension ParsedExtension = FPackagePath::ParseExtension(Path, &ExtensionStart); TestEqual(Errorf(TEXT("ParsedExtension returns correct extension for %s"), LexToString(Extension)), ParsedExtension, Extension); TestEqual(Errorf(TEXT("ParsedExtension sets correct ExtensionStart for %s"), LexToString(Extension)), ExtensionStart, PathWithoutExtension.Len()); };
51 Операция — static_assert(EPackageExtensionCount == 12, "Need to add extensions to the test");
52 Вызывает TestExtension(EPackageExtension::Unspecified)
53 Вызывает TestExtension(EPackageExtension::Asset)
54 Вызывает TestExtension(EPackageExtension::Map)
55 Вызывает TestExtension(EPackageExtension::TextAsset)
56 Вызывает TestExtension(EPackageExtension::TextMap)
59 Вызывает TestExtension(EPackageExtension::Exports)
60 Вызывает TestExtension(EPackageExtension::BulkDataDefault)
61 Вызывает TestExtension(EPackageExtension::BulkDataOptional)
62 Вызывает TestExtension(EPackageExtension::BulkDataMemoryMapped)
63 Вызывает TestExtension(EPackageExtension::PayloadSidecar)
67 Объявляет — TStringBuilder<64> Path;
68 Объявляет — const FStringView PathWithoutExtension = TEXTVIEW("d:\\Root\\Dir\\Filename");
69 Операция — Path << PathWithoutExtension << TEXT(".SomeOtherExtension")
70 Объявляет — int32 ExtensionStart;
71 Объявляет — EPackageExtension ParsedExtension = FPackagePath::ParseExtension(Path, &ExtensionStart);
72 Вызывает TestEqual(Errorf(TEXT("ParsedExtension returns correct extension for %s"), LexToString(EPackageExtension::Custom)), ParsedExtension, EPackageExtension::Custom)
73 Вызывает TestEqual(Errorf(TEXT("ParsedExtension sets correct ExtensionStart for %s"), LexToString(EPackageExtension::Custom)), ExtensionStart, PathWithoutExtension.Len())
```

<a id="sym-1239657"></a>

## FPackagePathTest::RunTestParseExtension::__anon3cc18aeb0102

Source/Runtime/CoreUObject/Private/Misc/PackagePathTest.cpp, строка 42 · function

```
FPackagePathTest::RunTestParseExtension::__anon3cc18aeb0102(EPackageExtension Extension)
```

Лямбда AST · строки 42–50

```
41 Захват лямбды — [this]
43 Объявляет — TStringBuilder<64> Path;
44 Объявляет — const FStringView PathWithoutExtension = TEXTVIEW("d:\\Root\\Dir\\Filename");
45 Операция — Path << PathWithoutExtension << LexToString(Extension)
46 Объявляет — int32 ExtensionStart;
47 Объявляет — EPackageExtension ParsedExtension = FPackagePath::ParseExtension(Path, &ExtensionStart);
48 Вызывает TestEqual(Errorf(TEXT("ParsedExtension returns correct extension for %s"), LexToString(Extension)), ParsedExtension, Extension)
49 Вызывает TestEqual(Errorf(TEXT("ParsedExtension sets correct ExtensionStart for %s"), LexToString(Extension)), ExtensionStart, PathWithoutExtension.Len())
```

<a id="sym-1239658"></a>

## FPackagePathTest::RunTestIsPackageExtension

Source/Runtime/CoreUObject/Private/Misc/PackagePathTest.cpp, строка 77 · function

```
void FPackagePathTest::RunTestIsPackageExtension()
```

AST · строки 77–128

```
79 Вызывает TestTrue(TEXT("IsPackageExtension returns true for .uasset"), FPackageName::IsPackageExtension(TEXT(".uasset")))
80 Вызывает TestTrue(TEXT("IsAssetPackageExtension returns true for .uasset"), FPackageName::IsAssetPackageExtension(TEXT(".uasset")))
81 Вызывает TestFalse(TEXT("IsMapPackageExtension returns false for .uasset"), FPackageName::IsMapPackageExtension(TEXT(".uasset")))
82 Вызывает TestTrue(TEXT("IsPackageExtension returns true for uasset"), FPackageName::IsPackageExtension(TEXT("uasset")))
83 Вызывает TestTrue(TEXT("IsPackageExtension returns true for .umap"), FPackageName::IsPackageExtension(TEXT(".umap")))
84 Вызывает TestFalse(TEXT("IsAssetPackageExtension returns false for .umap"), FPackageName::IsAssetPackageExtension(TEXT(".umap")))
85 Вызывает TestTrue(TEXT("IsMapPackageExtension returns true for .umap"), FPackageName::IsMapPackageExtension(TEXT(".umap")))
86 Вызывает TestTrue(TEXT("IsPackageExtension returns true for umap"), FPackageName::IsPackageExtension(TEXT("umap")))
87 Вызывает TestFalse(TEXT("IsPackageExtension returns false for .set"), FPackageName::IsPackageExtension(TEXT(".set")))
88 Вызывает TestFalse(TEXT("IsPackageExtension returns false for set"), FPackageName::IsPackageExtension(TEXT("set")))
89 Вызывает TestFalse(TEXT("IsPackageExtension returns false for .ap"), FPackageName::IsPackageExtension(TEXT(".set")))
90 Вызывает TestFalse(TEXT("IsPackageExtension returns false for ap"), FPackageName::IsPackageExtension(TEXT("ap")))
91 Вызывает TestFalse(TEXT("IsPackageExtension returns false for .uassetWarglBargl"), FPackageName::IsPackageExtension(TEXT(".uassetWarglBargl")))
92 Вызывает TestFalse(TEXT("IsPackageExtension returns false for uassetWarglBargl"), FPackageName::IsPackageExtension(TEXT("uassetWarglBargl")))
93 Вызывает TestFalse(TEXT("IsPackageExtension returns false for .umapBarglWargl"), FPackageName::IsPackageExtension(TEXT(".umapBarglWargl")))
94 Вызывает TestFalse(TEXT("IsPackageExtension returns false for umapBarglWargl"), FPackageName::IsPackageExtension(TEXT("umapBarglWargl")))
95 Вызывает TestFalse(TEXT("IsPackageExtension returns false for .utxt"), FPackageName::IsPackageExtension(TEXT(".utxt")))
96 Вызывает TestFalse(TEXT("IsPackageExtension returns false for utxt"), FPackageName::IsPackageExtension(TEXT("utxt")))
97 Вызывает TestFalse(TEXT("IsPackageExtension returns false for .utxtmap"), FPackageName::IsPackageExtension(TEXT(".utxtmap")))
98 Вызывает TestFalse(TEXT("IsPackageExtension returns false for utxtmap"), FPackageName::IsPackageExtension(TEXT("utxtmap")))
99 Вызывает TestFalse(TEXT("IsPackageExtension returns false for .ubulk"), FPackageName::IsPackageExtension(TEXT(".ubulk")))
100 Вызывает TestFalse(TEXT("IsPackageExtension returns false for ubulk"), FPackageName::IsPackageExtension(TEXT("ubulk")))
101 Вызывает TestFalse(TEXT("IsPackageExtension returns false for empty string"), FPackageName::IsPackageExtension(TEXT("")))
102 Вызывает TestFalse(TEXT("IsPackageExtension returns false for \".\""), FPackageName::IsPackageExtension(TEXT(".")))
104 Вызывает TestTrue(TEXT("IsTextPackageExtension returns true for .utxt"), FPackageName::IsTextPackageExtension(TEXT(".utxt")))
105 Вызывает TestTrue(TEXT("IsTextAssetPackageExtension returns true for .utxt"), FPackageName::IsTextAssetPackageExtension(TEXT(".utxt")))
106 Вызывает TestFalse(TEXT("IsTextMapPackageExtension returns false for .utxt"), FPackageName::IsTextMapPackageExtension(TEXT(".utxt")))
107 Вызывает TestTrue(TEXT("IsTextPackageExtension returns true for utxt"), FPackageName::IsTextPackageExtension(TEXT("utxt")))
108 Вызывает TestTrue(TEXT("IsTextPackageExtension returns true for .utxtmap"), FPackageName::IsTextPackageExtension(TEXT(".utxtmap")))
109 Вызывает TestFalse(TEXT("IsTextAssetPackageExtension returns false for .utxtmap"), FPackageName::IsTextAssetPackageExtension(TEXT(".utxtmap")))
110 Вызывает TestTrue(TEXT("IsTextMapPackageExtension returns true for .utxtmap"), FPackageName::IsTextMapPackageExtension(TEXT(".utxtmap")))
111 Вызывает TestTrue(TEXT("IsTextPackageExtension returns true for utxtmap"), FPackageName::IsTextPackageExtension(TEXT("utxtmap")))
112 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for .xt"), FPackageName::IsPackageExtension(TEXT(".xt")))
113 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for xt"), FPackageName::IsPackageExtension(TEXT("xt")))
114 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for .map"), FPackageName::IsPackageExtension(TEXT(".map")))
115 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for map"), FPackageName::IsPackageExtension(TEXT("map")))
116 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for .utxtWarglBargl"), FPackageName::IsPackageExtension(TEXT(".utxtWarglBargl")))
117 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for utxtWarglBargl"), FPackageName::IsPackageExtension(TEXT("utxtWarglBargl")))
118 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for .utxtmapBarglWargl"), FPackageName::IsPackageExtension(TEXT(".utxtmapBarglWargl")))
119 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for utxtmapBarglWargl"), FPackageName::IsPackageExtension(TEXT("utxtmapBarglWargl")))
120 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for .uasset"), FPackageName::IsTextPackageExtension(TEXT(".uasset")))
121 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for uasset"), FPackageName::IsTextPackageExtension(TEXT("uasset")))
122 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for .umap"), FPackageName::IsTextPackageExtension(TEXT(".umap")))
123 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for umap"), FPackageName::IsTextPackageExtension(TEXT("umap")))
124 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for .ubulk"), FPackageName::IsTextPackageExtension(TEXT(".ubulk")))
125 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for ubulk"), FPackageName::IsTextPackageExtension(TEXT("ubulk")))
126 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for empty string"), FPackageName::IsTextPackageExtension(TEXT("")))
127 Вызывает TestFalse(TEXT("IsTextPackageExtension returns false for \".\""), FPackageName::IsTextPackageExtension(TEXT(".")))
```

<a id="sym-1239659"></a>

## FPackagePathTestSubClass::RunTest

Source/Runtime/CoreUObject/Private/Misc/PackagePathTest.cpp, строка 132 · function

```
bool FPackagePathTestSubClass::RunTest(const FString & Parameters)
```

Возвращает результат FPackagePathTest::RunTest с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FPackagePathTest::RunTest(Parameters)
```

<a id="sym-1239660"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRedirectors,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1239661"></a>

## __anonda3550ab0102

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 30 · function

```
__anonda3550ab0102
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — []
31 Вызывает GRedirectCollector.ResolveAllSoftObjectPaths()
```

<a id="sym-1239662"></a>

## RedirectCollectorDumpAllAssetRedirects

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 35 · prototype

```
void RedirectCollectorDumpAllAssetRedirects()
```

[Разбор связанной реализации](symbols-1240.md#sym-1239663)

<a id="sym-1239663"></a>

## RedirectCollectorDumpAllAssetRedirects

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 43 · function

```
void RedirectCollectorDumpAllAssetRedirects()
```

AST · строки 43–60

```
45 Объявляет — FString FullyQualifiedFileName = FPaths::ProfilingDir() + FString::Printf(TEXT("AllRedirects (%s).csv"), *FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S")));
46 Объявляет — TUniquePtr<FArchive> OutputFile(IFileManager::Get().CreateFileWriter(*FullyQualifiedFileName));
47 Если (OutputFile.IsValid())
49   Объявляет — TAnsiStringBuilder<4096> StringBuilder;
51   Вызывает GRedirectCollector.EnumerateRedirectsUnderLock([&StringBuilder](FRedirectCollector::FRedirectionData& Data) { StringBuilder << WriteToAnsiString<256>(Data.GetSource().ToString()).ToString() << TEXT(",") << WriteToAnsiString<256>(Data.GetFirstTarget().ToString()).ToString() << LINE_TERMINATOR; })
58   Вызывает OutputFile->Serialize(StringBuilder.GetData(), StringBuilder.Len())
```

<a id="sym-1239664"></a>

## RedirectCollectorDumpAllAssetRedirects::__anonda3550ab0202

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 52 · function

```
RedirectCollectorDumpAllAssetRedirects::__anonda3550ab0202(FRedirectCollector::FRedirectionData& Data)
```

Лямбда AST · строки 52–57

```
51 Захват лямбды — [&StringBuilder]
53 Операция — StringBuilder << WriteToAnsiString<256>(Data.GetSource().ToString()).ToString() << TEXT(",") << WriteToAnsiString<256>(Data.GetFirstTarget().ToString()).ToString() << LINE_TERMINATOR
```

<a id="sym-1239665"></a>

## FRedirectCollector::OnSoftObjectPathLoaded

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 62 · function

```
void FRedirectCollector::OnSoftObjectPathLoaded(const FSoftObjectPath & ObjectPath,FArchive * InArchive)
```

AST · строки 62–110

```
64 Если (ObjectPath.IsNull() || !GIsEditor)
67   Завершает вызов без значения
70 Объявляет — FSoftObjectPathThreadContext& ThreadContext = FSoftObjectPathThreadContext::Get();
72 Объявляет — FName PackageName, PropertyName;
73 Объявляет — ESoftObjectPathCollectType CollectType = ESoftObjectPathCollectType::AlwaysCollect;
74 Объявляет — ESoftObjectPathSerializeType SerializeType = ESoftObjectPathSerializeType::AlwaysSerialize;
76 Вызывает ThreadContext.GetSerializationOptions(PackageName, PropertyName, CollectType, SerializeType, InArchive)
81 Если (!UE::SoftObjectPath::IsObjectType(CollectType))
83   Завершает вызов без значения
86 Объявляет — const bool bReferencedByEditorOnlyProperty = (CollectType == ESoftObjectPathCollectType::EditorOnlyCollect);
87 Объявляет — FTopLevelAssetPath AssetPath = ObjectPath.GetAssetPath();
89 Объявляет — FScopeLock ScopeLock(&CriticalSection);
90 Если (UE::SoftObjectPath::IsCollectable(CollectType))
93   Объявляет — FSoftObjectPathProperty SoftObjectPathProperty(FSoftObjectPath(AssetPath, {}), PropertyName, bReferencedByEditorOnlyProperty);
94   Вызывает SoftObjectPathMap.FindOrAdd(PackageName).Add(SoftObjectPathProperty)
97 Если (ShouldTrackPackageReferenceTypes())
100   Объявляет — TStringBuilder<FName::StringBufferSize> ObjectPathString;
101   Вызывает ObjectPath.AppendString(ObjectPathString)
102   Объявляет — FName ReferencedPackageName = FName(FPackageName::ObjectPathToPackageName(ObjectPathString));
103   Если (PackageName != ReferencedPackageName)
105     Объявляет — TMap<FName, ESoftObjectPathCollectType>& PackageReferences = PackageReferenceTypes.FindOrAdd(PackageName);
106     Объявляет — ESoftObjectPathCollectType& ExistingCollectType = PackageReferences.FindOrAdd(ReferencedPackageName, ESoftObjectPathCollectType::NeverCollect);
107     Записывает в ExistingCollectType значение FMath::Max(ExistingCollectType, CollectType)
```

<a id="sym-1239666"></a>

## FRedirectCollector::CollectSavedSoftPackageReferences

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 112 · function

```
void FRedirectCollector::CollectSavedSoftPackageReferences(FName ReferencingPackage,const TSet<FName> & PackageNames,bool bEditorOnlyReferences)
```

AST · строки 112–122

```
114 Объявляет — TArray<FSoftObjectPathProperty, TInlineAllocator<4>> SoftObjectPathArray;
115 Вызывает Algo::Transform(PackageNames, SoftObjectPathArray, [ReferencingPackage, bEditorOnlyReferences](const FName& PackageName) { return FSoftObjectPathProperty(FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(PackageName, NAME_None)), NAME_None, bEditorOnlyReferences); })
120 Объявляет — FScopeLock ScopeLock(&CriticalSection);
121 Вызывает SoftObjectPathMap.FindOrAdd(ReferencingPackage).Append(SoftObjectPathArray)
```

<a id="sym-1239667"></a>

## FRedirectCollector::CollectSavedSoftPackageReferences::__anonda3550ab0302

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 116 · function

```
FRedirectCollector::CollectSavedSoftPackageReferences::__anonda3550ab0302(const FName& PackageName)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [ReferencingPackage, bEditorOnlyReferences]
117 Возвращает FSoftObjectPathProperty(FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath(PackageName, NAME_None)), NAME_None, bEditorOnlyReferences)
```

<a id="sym-1239668"></a>

## FRedirectCollector::ResolveAllSoftObjectPaths

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 124 · function

```
void FRedirectCollector::ResolveAllSoftObjectPaths(FName FilterPackage)
```

AST · строки 124–203

```
126 Объявляет — auto LoadSoftObjectPathLambda = [this](const FSoftObjectPathProperty& SoftObjectPathProperty, const FName ReferencerPackageName) { FSoftObjectPath ToLoadPath = SoftObjectPathProperty.GetObjectPath(); const FString ToLoad = ToLoadPath.ToString(); if (ToLoad.Len() > 0 ) { UE_LOGF(LogRedirectors, Verbose, "Resolving Soft Object Path '%ls'", *ToLoad); UE_CLOGF(SoftObjectPathProperty.GetPropertyName().ToString().Len(), LogRedirectors, Verbose, "    Referenced by '%ls'", *SoftObjectPathProperty.GetPropertyName().ToString()); int32 DotIndex = ToLoad.Find(TEXT(".")); FString PackageName = DotIndex != INDEX_NONE ? ToLoad.Left(DotIndex) : ToLoad; // If is known missing don't try
			if (FLinkerLoad::IsKnownMissingPackage(FName(*PackageName)))
			{
				return;
			}

			UObject *Loaded = LoadObject<UObject>(NULL, *ToLoad, NULL, SoftObjectPathProperty.GetReferencedByEditorOnlyProperty() ? LOAD_EditorOnly | LOAD_NoWarn : LOAD_NoWarn, NULL);

			if (Loaded)
			{
				FSoftObjectPath Dest(Loaded);
				UE_LOGF(LogRedirectors, Verbose, "    Resolved to '%ls'", *Dest.ToString());
				if (Dest.ToString() != ToLoad)
				{
					AddObjectPathRedirectionInternal(ToLoadPath, Dest);
					FCoreRedirects::RecordAddedObjectRedirector(ToLoadPath, Dest);
				}
			}
			else
			{
				const FString Referencer = SoftObjectPathProperty.GetPropertyName().ToString().Len() ? SoftObjectPathProperty.GetPropertyName().ToString() : TEXT("Unknown");
				UE_LOGF(LogRedirectors, Display, "Soft Object Path '%ls' was not found when resolving paths! (Referencer '%ls:%ls')", *ToLoad, *ReferencerPackageName.ToString(), *Referencer); } } };
165 Объявляет — FScopeLock ScopeLock(&CriticalSection);
167 Объявляет — FSoftObjectPathMap KeepSoftObjectPathMap;
168 Вызывает KeepSoftObjectPathMap.Reserve(SoftObjectPathMap.Num())
169 Цикл с условием — while (SoftObjectPathMap.Num())
171   Объявляет — FSoftObjectPathMap LocalSoftObjectPathMap;
172   Вызывает Swap(SoftObjectPathMap, LocalSoftObjectPathMap)
174   Перебор — for (TPair<FName, FSoftObjectPathPropertySet>& CurrentPackage : LocalSoftObjectPathMap)
176     Объявляет — const FName& CurrentPackageName = CurrentPackage.Key;
177     Объявляет — FSoftObjectPathPropertySet& SoftObjectPathProperties = CurrentPackage.Value;
179     Если ((FilterPackage != NAME_None) && // not using a filter (FilterPackage != CurrentPackageName) && // this is the package we are looking for (CurrentPackageName != NAME_None) // if we have an empty package name then process it straight away )
185       Вызывает KeepSoftObjectPathMap.FindOrAdd(CurrentPackageName).Append(MoveTemp(SoftObjectPathProperties))
186       Переходит к следующей итерации — continue;
190     Перебор — for (const FSoftObjectPathProperty& SoftObjecPathProperty : SoftObjectPathProperties)
192       Вызывает LoadSoftObjectPathLambda(SoftObjecPathProperty, CurrentPackageName)
196 Вызывает PackageReferenceTypes.Empty()
198 Вызывает check(SoftObjectPathMap.Num() == 0)
200 Вызывает Swap(SoftObjectPathMap, KeepSoftObjectPathMap)
202 Вызывает check((SoftObjectPathMap.Num() == 0) || (FilterPackage != NAME_None))
```

<a id="sym-1239669"></a>

## FRedirectCollector::ResolveAllSoftObjectPaths::__anonda3550ab0402

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 127 · function

```
FRedirectCollector::ResolveAllSoftObjectPaths::__anonda3550ab0402(const FSoftObjectPathProperty& SoftObjectPathProperty, const FName ReferencerPackageName)
```

Лямбда AST · строки 127–163

```
126 Захват лямбды — [this]
128 Объявляет — FSoftObjectPath ToLoadPath = SoftObjectPathProperty.GetObjectPath();
129 Объявляет — const FString ToLoad = ToLoadPath.ToString();
131 Если (ToLoad.Len() > 0 )
133   Вызывает UE_LOGF(LogRedirectors, Verbose, "Resolving Soft Object Path '%ls'", *ToLoad)
134   Вызывает UE_CLOGF(SoftObjectPathProperty.GetPropertyName().ToString().Len(), LogRedirectors, Verbose, "    Referenced by '%ls'", *SoftObjectPathProperty.GetPropertyName().ToString())
136   Объявляет — int32 DotIndex = ToLoad.Find(TEXT("."));
137   Объявляет — FString PackageName = DotIndex != INDEX_NONE ? ToLoad.Left(DotIndex) : ToLoad;
140   Если (FLinkerLoad::IsKnownMissingPackage(FName(*PackageName)))
142     Завершает вызов без значения
145   Объявляет — UObject *Loaded = LoadObject<UObject>(NULL, *ToLoad, NULL, SoftObjectPathProperty.GetReferencedByEditorOnlyProperty() ? LOAD_EditorOnly | LOAD_NoWarn : LOAD_NoWarn, NULL);
147   Если (Loaded)
149     Объявляет — FSoftObjectPath Dest(Loaded);
150     Вызывает UE_LOGF(LogRedirectors, Verbose, "    Resolved to '%ls'", *Dest.ToString())
151     Если (Dest.ToString() != ToLoad)
153       Вызывает AddObjectPathRedirectionInternal(ToLoadPath, Dest)
154       Вызывает FCoreRedirects::RecordAddedObjectRedirector(ToLoadPath, Dest)
157   Иначе
159     Объявляет — const FString Referencer = SoftObjectPathProperty.GetPropertyName().ToString().Len() ? SoftObjectPathProperty.GetPropertyName().ToString() : TEXT("Unknown");
160     Вызывает UE_LOGF(LogRedirectors, Display, "Soft Object Path '%ls' was not found when resolving paths! (Referencer '%ls:%ls')", *ToLoad, *ReferencerPackageName.ToString(), *Referencer)
```

<a id="sym-1239670"></a>

## FRedirectCollector::ProcessSoftObjectPathPackageList

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 205 · function

```
void FRedirectCollector::ProcessSoftObjectPathPackageList(FName FilterPackage,bool bGetEditorOnly,TSet<FName> & OutReferencedPackages)
```

AST · строки 205–228

```
207 Объявляет — TSet<FSoftObjectPathProperty> SoftObjectPathProperties;
209 Объявляет — FScopeLock ScopeLock(&CriticalSection);
211 Если (!SoftObjectPathMap.RemoveAndCopyValue(FilterPackage, SoftObjectPathProperties))
213   Завершает вызов без значения
218 Вызывает OutReferencedPackages.Reserve(SoftObjectPathProperties.Num())
219 Перебор — for (const FSoftObjectPathProperty& SoftObjectPathProperty : SoftObjectPathProperties)
221   Если (!SoftObjectPathProperty.GetReferencedByEditorOnlyProperty() || bGetEditorOnly)
223     Объявляет — FSoftObjectPath ToLoadPath = SoftObjectPathProperty.GetObjectPath();
224     Объявляет — FString PackageNameString = FPackageName::ObjectPathToPackageName(ToLoadPath.ToString());
225     Вызывает OutReferencedPackages.Add(FName(*PackageNameString))
```

<a id="sym-1239671"></a>

## FRedirectCollector::RemoveAndCopySoftObjectPathExclusions

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 230 · function

```
bool FRedirectCollector::RemoveAndCopySoftObjectPathExclusions(FName PackageName,TSet<FName> & OutExcludedReferences)
```

AST · строки 230–248

```
232 Вызывает OutExcludedReferences.Reset()
233 Объявляет — FScopeLock ScopeLock(&CriticalSection);
234 Объявляет — TMap<FName, ESoftObjectPathCollectType> PackageTypes;
235 Если (!PackageReferenceTypes.RemoveAndCopyValue(PackageName, PackageTypes))
237   Возвращает false
240 Перебор — for (TPair<FName, ESoftObjectPathCollectType>& Pair : PackageTypes)
242   Если (Pair.Value < ESoftObjectPathCollectType::AlwaysCollect)
244     Вызывает OutExcludedReferences.Add(Pair.Key)
247 Возвращает OutExcludedReferences.Num() != 0
```

<a id="sym-1239672"></a>

## FRedirectCollector::OnStartupPackageLoadComplete

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 250 · function

```
void FRedirectCollector::OnStartupPackageLoadComplete()
```

AST · строки 250–255

```
253 Объявляет — FScopeLock ScopeLock(&CriticalSection);
254 Записывает в TrackingReferenceTypesState значение ETrackingReferenceTypesState::Disabled
```

<a id="sym-1239673"></a>

## FRedirectCollector::GetAllSourcePathsForTargetPath

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 257 · function

```
void FRedirectCollector::GetAllSourcePathsForTargetPath(const FSoftObjectPath & TargetPath,TArray<FSoftObjectPath> & OutSourcePaths) const
```

AST · строки 257–266

```
259 Объявляет — FScopeLock ScopeLock(&CriticalSection);
261 Вызывает OutSourcePaths.Reset()
262 Если (const ObjectPathSourcesArray* Sources = ObjectPathRedirectionReverseMap.Find(TargetPath))
264   Записывает в OutSourcePaths значение *Sources
```

<a id="sym-1239674"></a>

## FRedirectCollector::AddObjectPathRedirectionInternal

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 268 · function

```
void FRedirectCollector::AddObjectPathRedirectionInternal(const FSoftObjectPath & Source,const FSoftObjectPath & Destination)
```

AST · строки 268–340

```
270 Объявляет — FSimpleOrChainedRedirect& ExistingRedirect = ObjectPathRedirectionMap.FindOrAdd(Source);
271 Если (!ExistingRedirect.GetFirstTarget().IsNull())
273   Если (ExistingRedirect.GetFirstTarget() == Destination)
275     Завершает вызов без значения
287   Объявляет — FSoftObjectPath OldFinalTarget = ExistingRedirect.GetFinalTarget();
288   Записывает в ExistingRedirect значение FSimpleOrChainedRedirect(Destination)
292   Объявляет — ObjectPathSourcesArray SourcesThatWentToOldTarget;
293   Вызывает ObjectPathRedirectionReverseMap.RemoveAndCopyValue(OldFinalTarget, SourcesThatWentToOldTarget)
298   Перебор — for (const FSoftObjectPath& SourceThatWentToOldTarget : SourcesThatWentToOldTarget)
300     Если (FSimpleOrChainedRedirect* OldRedirectionTarget = ObjectPathRedirectionMap.Find(SourceThatWentToOldTarget))
303       Объявляет — FSoftObjectPath FirstTarget = OldRedirectionTarget->GetFirstTarget();
304       Объявляет — const FSoftObjectPath& FinalTarget = TraverseToFinalTarget(&FirstTarget);
306       Вызывает ObjectPathRedirectionReverseMap.FindOrAdd(FinalTarget).AddUnique(SourceThatWentToOldTarget)
308       Записывает в *OldRedirectionTarget значение FSimpleOrChainedRedirect::ConstructSimpleOrChained( FirstTarget, FinalTarget)
313 Иначе
317   Записывает в ExistingRedirect значение FSimpleOrChainedRedirect(Destination)
318   Объявляет — const FSoftObjectPath& FinalTarget = TraverseToFinalTarget(&Destination);
319   Если (FinalTarget != Destination)
321     Записывает в ExistingRedirect значение FSimpleOrChainedRedirect(Destination, FinalTarget)
327   Объявляет — ObjectPathSourcesArray OldReverseLookupArray;
328   Вызывает ObjectPathRedirectionReverseMap.RemoveAndCopyValue(Source, OldReverseLookupArray)
329   Перебор — for (const FSoftObjectPath& ChainedPath : OldReverseLookupArray)
331     Объявляет — FSimpleOrChainedRedirect* ChainedRedirect = ObjectPathRedirectionMap.Find(ChainedPath);
332     Вызывает check(ChainedRedirect)
333     Записывает в *ChainedRedirect значение FSimpleOrChainedRedirect(ChainedRedirect->GetFirstTarget(), FinalTarget)
336   Объявляет — ObjectPathSourcesArray& FinalTargetArray = ObjectPathRedirectionReverseMap.FindOrAdd(FinalTarget);
337   Вызывает FinalTargetArray.Add(Source)
338   Вызывает FinalTargetArray.Append(MoveTemp(OldReverseLookupArray))
```

<a id="sym-1239675"></a>

## FRedirectCollector::TraverseToFinalTarget

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 342 · function

```
const FSoftObjectPath & FRedirectCollector::TraverseToFinalTarget(const FSoftObjectPath * FirstTarget) const
```

Границы Ctags · строки 342–389

```
350 Объявляет — const FSimpleOrChainedRedirect* NextRedirect = ObjectPathRedirectionMap.Find(*FirstTarget);
351 Если (!NextRedirect)
354   Возвращает *FirstTarget
358 Объявляет — TSet<FSoftObjectPath> SeenPaths;
359 Вызывает SeenPaths.Add(*FirstTarget)
361 Объявляет — const FSimpleOrChainedRedirect* CurrentRedirect;
362 Тело цикла — do
364   Записывает в CurrentRedirect значение NextRedirect
365   Объявляет — const FSoftObjectPath& CurrentTarget = CurrentRedirect->GetFirstTarget();
366   Объявляет — bool bAlreadySeen = false;
367   Вызывает SeenPaths.Add(CurrentTarget, &bAlreadySeen)
368   Если (bAlreadySeen)
372     Вызывает ensureMsgf(!SeenPaths.Contains(CurrentTarget), TEXT("Found circular redirect from %s to itself! Setting FinalDestination of %s to %s."), *CurrentTarget.ToString(), *FirstTarget->ToString(), *CurrentTarget.ToString())
375     Вызывает UE_LOGF(LogRedirectors, Error, "Logging redirection chain: ")
376     Перебор — for (const FSoftObjectPath& Entry : SeenPaths)
378       Вызывает UE_LOGF(LogRedirectors, Error, " %ls", *Entry.ToString())
380     Вызывает UE_LOGF(LogRedirectors, Error, " %ls", *CurrentTarget.ToString())
382     Возвращает CurrentTarget
385   Записывает в NextRedirect значение ObjectPathRedirectionMap.Find(CurrentTarget)
362 Условие продолжения — (NextRedirect)
388 Возвращает CurrentRedirect->GetFirstTarget()
```

<a id="sym-1239676"></a>

## FRedirectCollector::ShouldTrackPackageReferenceTypes

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 391 · function

```
bool FRedirectCollector::ShouldTrackPackageReferenceTypes()
```

AST · строки 391–401

```
394 Если (TrackingReferenceTypesState == ETrackingReferenceTypesState::Uninitialized)
398   Записывает в TrackingReferenceTypesState значение IsRunningCookCommandlet() ? ETrackingReferenceTypesState::Enabled : ETrackingReferenceTypesState::Disabled
400 Возвращает TrackingReferenceTypesState == ETrackingReferenceTypesState::Enabled
```

<a id="sym-1239677"></a>

## FRedirectCollector::AddAssetPathRedirection

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 403 · function

```
void FRedirectCollector::AddAssetPathRedirection(const FSoftObjectPath & OriginalPath,const FSoftObjectPath & RedirectedPath)
```

AST · строки 403–423

```
405 Объявляет — FScopeLock ScopeLock(&CriticalSection);
407 Если (!ensureMsgf(!OriginalPath.IsNull(), TEXT("Cannot add redirect from Name_None!")))
409   Завершает вызов без значения
412 Объявляет — FSoftObjectPath FinalRedirection = GetAssetPathRedirection(RedirectedPath);
413 Если (FinalRedirection == OriginalPath)
417   Вызывает TryRemoveObjectPathRedirectionInternal(RedirectedPath)
421 Вызывает AddObjectPathRedirectionInternal(OriginalPath, RedirectedPath)
422 Вызывает FCoreRedirects::RecordAddedObjectRedirector(OriginalPath, RedirectedPath)
```

<a id="sym-1239678"></a>

## FRedirectCollector::TryRemoveObjectPathRedirectionInternal

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 425 · function

```
bool FRedirectCollector::TryRemoveObjectPathRedirectionInternal(const FSoftObjectPath & Source)
```

AST · строки 425–462

```
427 Объявляет — FSimpleOrChainedRedirect OldRedirect;
428 Если (!ObjectPathRedirectionMap.RemoveAndCopyValue(Source, OldRedirect))
430   Возвращает false
433 Вызывает FCoreRedirects::RecordRemovedObjectRedirector(Source, OldRedirect.GetFirstTarget())
437 Объявляет — ObjectPathSourcesArray SourcesThatWentToOldTarget;
438 Вызывает ObjectPathRedirectionReverseMap.RemoveAndCopyValue(OldRedirect.GetFinalTarget(), SourcesThatWentToOldTarget)
443 Перебор — for (const FSoftObjectPath& SourceThatWentToOldTarget : SourcesThatWentToOldTarget)
445   Если (SourceThatWentToOldTarget == Source)
447     Переходит к следующей итерации — continue;
450   Если (FSimpleOrChainedRedirect* OldRedirectionTarget = ObjectPathRedirectionMap.Find(SourceThatWentToOldTarget))
453     Объявляет — FSoftObjectPath FirstTarget = OldRedirectionTarget->GetFirstTarget();
454     Объявляет — const FSoftObjectPath& FinalTarget = TraverseToFinalTarget(&FirstTarget);
456     Вызывает ObjectPathRedirectionReverseMap.FindOrAdd(FinalTarget).AddUnique(SourceThatWentToOldTarget)
458     Записывает в *OldRedirectionTarget значение FSimpleOrChainedRedirect::ConstructSimpleOrChained(FirstTarget, FinalTarget)
461 Возвращает true
```

<a id="sym-1239679"></a>

## FRedirectCollector::RemoveAssetPathRedirection

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 464 · function

```
void FRedirectCollector::RemoveAssetPathRedirection(const FSoftObjectPath & OriginalPath)
```

AST · строки 464–469

```
466 Объявляет — FScopeLock ScopeLock(&CriticalSection);
468 Вызывает TryRemoveObjectPathRedirectionInternal(OriginalPath)
```

<a id="sym-1239680"></a>

## FRedirectCollector::GetAssetPathRedirection

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 471 · function

```
FSoftObjectPath FRedirectCollector::GetAssetPathRedirection(const FSoftObjectPath & OriginalPath) const
```

AST · строки 471–485

```
473 Объявляет — FScopeLock ScopeLock(&CriticalSection);
475 Объявляет — const FSimpleOrChainedRedirect* Redirection;
476 Если (Redirection = ObjectPathRedirectionMap.Find(OriginalPath); Redirection)
478   Возвращает Redirection->GetFinalTarget()
480 Если (Redirection = ObjectPathRedirectionMap.Find(OriginalPath.GetWithoutSubPath()); Redirection)
482   Возвращает FSoftObjectPath(Redirection->GetFinalTarget().GetAssetPath(), OriginalPath.GetSubPathString())
484 Возвращает FSoftObjectPath()
```

<a id="sym-1239681"></a>

## FRedirectCollector::EnumerateRedirectsUnderLock

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 487 · function

```
void FRedirectCollector::EnumerateRedirectsUnderLock(TFunctionRef<void (FRedirectionData &)> Callback) const
```

AST · строки 487–496

```
489 Объявляет — FScopeLock ScopeLock(&CriticalSection);
491 Перебор — for (const TPair<FSoftObjectPath, FSimpleOrChainedRedirect>& Pair : ObjectPathRedirectionMap)
493   Объявляет — FRedirectionData RedirectionData{ Pair.Key, Pair.Value.GetFirstTarget(), Pair.Value.GetFinalTarget() };
494   Вызывает Callback(RedirectionData)
```

<a id="sym-1239682"></a>

## FRedirectCollectorReverseLookupTest::RunTest

Source/Runtime/CoreUObject/Private/Misc/RedirectCollector.cpp, строка 504 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRedirectCollectorReverseLookupTest,"System.Core.Misc.RedirectCollector.ReverseLookup",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FRedirectCollectorReverseLookupTest::RunTest(const FString & Parameters)
```

AST · строки 504–557

```
506 Объявляет — FScopeLock ScopeLock(&GRedirectCollector.CriticalSection);
507 Объявляет — bool bSuccess = true;
510 Перебор — for (const TPair<FSoftObjectPath, FRedirectCollector::FSimpleOrChainedRedirect>& ForwardRedirect : GRedirectCollector.ObjectPathRedirectionMap)
513   Объявляет — bool bFoundReverseEntry = false;
514   Если (const FRedirectCollector::ObjectPathSourcesArray* Sources = GRedirectCollector.ObjectPathRedirectionReverseMap.Find(ForwardRedirect.Value.GetFinalTarget()))
517     Если (Sources->Contains(ForwardRedirect.Key))
519       Записывает в bFoundReverseEntry значение true
523   Если (!bFoundReverseEntry)
525     Записывает в bSuccess значение false
526     Вызывает AddError(FString::Printf(TEXT("Failed to find matching reverse lookup for redirect %s --> (%s, %s)"), *ForwardRedirect.Key.ToString(), *ForwardRedirect.Value.GetFirstTarget().ToString(), *ForwardRedirect.Value.GetFinalTarget().ToString()))
533 Перебор — for (const TPair<FSoftObjectPath, FRedirectCollector::ObjectPathSourcesArray>& ReverseRedirectList : GRedirectCollector.ObjectPathRedirectionReverseMap)
536   Перебор — for (const FSoftObjectPath& Source : ReverseRedirectList.Value)
538     Объявляет — bool bFoundForwardEntry = false;
539     Если (const FRedirectCollector::FSimpleOrChainedRedirect* Target = GRedirectCollector.ObjectPathRedirectionMap.Find(Source))
542       Если (Target->GetFinalTarget() == ReverseRedirectList.Key)
544         Записывает в bFoundForwardEntry значение true
548     Если (!bFoundForwardEntry)
550       Записывает в bSuccess значение false
551       Вызывает AddError(FString::Printf(TEXT("Failed to find matching forward lookup for reverse redirect %s <-- %s"), *ReverseRedirectList.Key.ToString(), *Source.ToString()))
556 Возвращает bSuccess
```

<a id="sym-1239683"></a>

## FindPackageReferencesInObject

Source/Runtime/CoreUObject/Private/Misc/ReferenceDebugging.cpp, строка 7 · function

```
void FindPackageReferencesInObject(const UObject * RootObject,const TArray<FName> & PackagesReferenced,TFunctionRef<void (FName,const FString &)> Callback)
```

AST · строки 7–60

```
9 Объявляет — TArray<FString> PathStack;
10 Объявляет — TFunction<void(const UObject*)> InnerLoop = [&InnerLoop, &PackagesReferenced, &PathStack, Callback](const UObject* RootObject) { for (TPropertyValueIterator<FObjectProperty> It(RootObject->GetClass(), RootObject, EPropertyValueIteratorFlags::FullRecursion, EFieldIteratorFlags::ExcludeDeprecated); It; ++It) { const FObjectProperty* Property = It.Key(); if (const UObject* Object = Property->GetObjectPtrPropertyValueRef(It.Value())) { if (Object->HasAnyFlags(RF_Public) && Object->IsAsset()) { const FName ObjectPackageName = Object->GetOutermost()->GetFName(); if (PackagesReferenced.Contains(ObjectPackageName)) { TStringBuilder<FName::StringBufferSize> FullPropertyPath; for (const FString& Path : PathStack) { FullPropertyPath.Append(Path); FullPropertyPath.Append(TEXT("→")); } FullPropertyPath.Append(It.GetPropertyPathDebugString()); Callback(ObjectPackageName, FullPropertyPath.ToString()); } } else if (Property->HasAllPropertyFlags(CPF_ExportObject) && Object->GetClass()->HasAllClassFlags(CLASS_EditInlineNew)) { TStringBuilder<FName::StringBufferSize> PathFragment; PathFragment.Append(It.GetPropertyPathDebugString()); // When we encounter an embedded UObject, to make the path easy to understand we should include the // class name in the expression, the idea being that the user will see something like, // PathFragment.Append(TEXT("(")); PathFragment.Append(GetNameSafe(Object->GetClass())); PathFragment.Append(TEXT(")")); { PathStack.Add(PathFragment.ToString()); // Add the inner properties of this instanced object. InnerLoop(Object); PathStack.Pop(); } } } } };
59 Вызывает InnerLoop(RootObject)
```

<a id="sym-1239684"></a>

## FindPackageReferencesInObject::__anone194128d0102

Source/Runtime/CoreUObject/Private/Misc/ReferenceDebugging.cpp, строка 11 · function

```
FindPackageReferencesInObject::__anone194128d0102(const UObject* RootObject)
```

Лямбда AST · строки 11–57

```
10 Захват лямбды — [&InnerLoop, &PackagesReferenced, &PathStack, Callback]
12 Цикл — for (TPropertyValueIterator<FObjectProperty> It(RootObject->GetClass(), RootObject, EPropertyValueIteratorFlags::FullRecursion, EFieldIteratorFlags::ExcludeDeprecated); It; ++It)
14   Объявляет — const FObjectProperty* Property = It.Key();
15   Если (const UObject* Object = Property->GetObjectPtrPropertyValueRef(It.Value()))
17     Если (Object->HasAnyFlags(RF_Public) && Object->IsAsset())
19       Объявляет — const FName ObjectPackageName = Object->GetOutermost()->GetFName();
20       Если (PackagesReferenced.Contains(ObjectPackageName))
22         Объявляет — TStringBuilder<FName::StringBufferSize> FullPropertyPath;
23         Перебор — for (const FString& Path : PathStack)
25           Вызывает FullPropertyPath.Append(Path)
26           Вызывает FullPropertyPath.Append(TEXT("→"))
29         Вызывает FullPropertyPath.Append(It.GetPropertyPathDebugString())
31         Вызывает Callback(ObjectPackageName, FullPropertyPath.ToString())
34     Иначе
34       Если (Property->HasAllPropertyFlags(CPF_ExportObject) && Object->GetClass()->HasAllClassFlags(CLASS_EditInlineNew))
36         Объявляет — TStringBuilder<FName::StringBufferSize> PathFragment;
37         Вызывает PathFragment.Append(It.GetPropertyPathDebugString())
42         Вызывает PathFragment.Append(TEXT("("))
43         Вызывает PathFragment.Append(GetNameSafe(Object->GetClass()))
44         Вызывает PathFragment.Append(TEXT(")"))
47         Вызывает PathStack.Add(PathFragment.ToString())
50         Вызывает InnerLoop(Object)
52         Вызывает PathStack.Pop()
```

<a id="sym-1239685"></a>

## UTextBuffer::UTextBuffer

Source/Runtime/CoreUObject/Private/Misc/TextBuffer.cpp, строка 17 · function

```
UTextBuffer::UTextBuffer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1239686"></a>

## UTextBuffer::UTextBuffer

Source/Runtime/CoreUObject/Private/Misc/TextBuffer.cpp, строка 22 · function

```
UTextBuffer::UTextBuffer(const TCHAR * InText)
```

AST · строки 22–25

```
23 Инициализирует — : UObject(FObjectInitializer::Get()) , Text(InText)
25 Пустое тело функции.
```

<a id="sym-1239687"></a>

## UTextBuffer::UTextBuffer

Source/Runtime/CoreUObject/Private/Misc/TextBuffer.cpp, строка 27 · function

```
UTextBuffer::UTextBuffer(const FObjectInitializer & ObjectInitializer,const TCHAR * InText)
```

AST · строки 27–30

```
28 Инициализирует — : UObject(ObjectInitializer) , Text(InText)
30 Пустое тело функции.
```

<a id="sym-1239688"></a>

## UTextBuffer::Serialize

Source/Runtime/CoreUObject/Private/Misc/TextBuffer.cpp, строка 36 · function

```
void UTextBuffer::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 36–39

```
38 Обновляет Text операцией += с (TCHAR*)Data
```

<a id="sym-1239689"></a>

## UTextBuffer::Serialize

Source/Runtime/CoreUObject/Private/Misc/TextBuffer.cpp, строка 41 · function

```
void UTextBuffer::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

AST · строки 41–44

```
43 Обновляет Text операцией += с (TCHAR*)Data
```

<a id="sym-1239690"></a>

## UTextBuffer::Serialize

Source/Runtime/CoreUObject/Private/Misc/TextBuffer.cpp, строка 49 · function

```
void UTextBuffer::Serialize(FArchive & Ar)
```

AST · строки 49–54

```
51 Вызывает Super::Serialize(Ar)
53 Операция — Ar << Pos << Top << Text
```

<a id="sym-1239691"></a>

## IMPLEMENT_FSTRUCTUREDARCHIVE_SERIALIZER

Source/Runtime/CoreUObject/Private/Misc/TextBuffer.cpp, строка 56 · prototype

```
IMPLEMENT_FSTRUCTUREDARCHIVE_SERIALIZER(UTextBuffer)
```

[Одноимённые определения макроса](macros.md#macro-642)

<a id="sym-1239692"></a>

## UE::Transaction::FPersistentObjectRef::FPersistentObjectRef

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 10 · function

```
UE::Transaction::FPersistentObjectRef::FPersistentObjectRef(UObject * InObject)
```

AST · строки 10–83

```
16 Записывает в RootObject значение nullptr
18 Объявляет — auto UseOuter = [](const UObject* Obj) { check(Obj); const bool bIsClassCDO = Obj->HasAllFlags(RF_ClassDefaultObject) && Obj->GetClass()->GetDefaultObject(false) == Obj; // Guard against a trashed CDO const bool bIsDSO = Obj->HasAnyFlags(RF_DefaultSubObject); if (bIsClassCDO || bIsDSO) { return true; } for (OnUseOuterDelegate Delegate : GetOnUseOuterDelegates()) { if (Delegate(Obj)) { return true; } } return false; };
41 Цикл — for (UObject* CurObject = InObject; CurObject; CurObject = CurObject->GetOuter())
43   Если (CurObject->IsCapturingAsRootObjectForTransaction())
46     Если (!RootObject)
48       Записывает в RootObject значение CurObject
50     Выходит из ближайшего цикла или switch — break;
52   Если (UseOuter(CurObject))
55     Записывает в RootObject значение nullptr
57   Иначе
57     Если (!RootObject)
59       Записывает в RootObject значение CurObject
64 Цикл — for (UObject* CurObject = InObject; CurObject && CurObject != RootObject; CurObject = CurObject->GetOuter())
66   Вызывает SubObjectHierarchyIDs.Add(CurObject->GetFName())
69 Вызывает check(RootObject)
71 Если (SubObjectHierarchyIDs.Num() > 0)
73   Записывает в ReferenceType значение EReferenceType::SubObject
74   Вызывает Algo::Reverse(SubObjectHierarchyIDs)
76 Иначе
78   Записывает в ReferenceType значение EReferenceType::RootObject
82 Вызывает checkSlow(Get() == InObject)
```

<a id="sym-1239693"></a>

## UE::Transaction::FPersistentObjectRef::FPersistentObjectRef::__anona9a3a7e10102

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 19 · function

```
UE::Transaction::FPersistentObjectRef::FPersistentObjectRef::__anona9a3a7e10102(const UObject* Obj)
```

Лямбда AST · строки 19–38

```
18 Захват лямбды — []
20 Вызывает check(Obj)
22 Объявляет — const bool bIsClassCDO = Obj->HasAllFlags(RF_ClassDefaultObject) && Obj->GetClass()->GetDefaultObject(false) == Obj;
23 Объявляет — const bool bIsDSO = Obj->HasAnyFlags(RF_DefaultSubObject);
24 Если (bIsClassCDO || bIsDSO)
26   Возвращает true
29 Перебор — for (OnUseOuterDelegate Delegate : GetOnUseOuterDelegates())
31   Если (Delegate(Obj))
33     Возвращает true
37 Возвращает false
```

<a id="sym-1239694"></a>

## UE::Transaction::FPersistentObjectRef::Get

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 85 · function

```
UObject * UE::Transaction::FPersistentObjectRef::Get() const
```

AST · строки 85–146

```
87 Если (ReferenceType == EReferenceType::SubObject)
89   Вызывает check(SubObjectHierarchyIDs.Num() > 0)
91   Объявляет — UObject* CurrentObject = nullptr;
94   Если (!CachedRootObject.IsExplicitlyNull() && SubObjectHierarchyIDs.Num() == CachedSubObjectHierarchy.Num())
98     Записывает в CurrentObject значение CachedRootObject.GetEvenIfUnreachable()
99     Если (CurrentObject != RootObject)
101       Записывает в CurrentObject значение nullptr
106     Цикл — for (int32 SubObjectIndex = 0; CurrentObject && SubObjectIndex < SubObjectHierarchyIDs.Num(); ++SubObjectIndex)
108       Записывает в CurrentObject значение CachedSubObjectHierarchy[SubObjectIndex].GetEvenIfUnreachable()
109       Если (CurrentObject && CurrentObject->GetFName() != SubObjectHierarchyIDs[SubObjectIndex])
111         Записывает в CurrentObject значение nullptr
115   Если (CurrentObject)
117     Возвращает CurrentObject
121   Вызывает CachedRootObject.Reset()
122   Вызывает CachedSubObjectHierarchy.Reset()
125   Записывает в CachedRootObject значение RootObject
126   Записывает в CurrentObject значение RootObject
127   Цикл — for (int32 SubObjectIndex = 0; CurrentObject && SubObjectIndex < SubObjectHierarchyIDs.Num(); ++SubObjectIndex)
129     Записывает в CurrentObject значение StaticFindObjectFast(UObject::StaticClass(), CurrentObject, SubObjectHierarchyIDs[SubObjectIndex])
130     Вызывает CachedSubObjectHierarchy.Add(CurrentObject)
132   Если (CurrentObject)
134     Вызывает check(!CachedRootObject.IsExplicitlyNull() && SubObjectHierarchyIDs.Num() == CachedSubObjectHierarchy.Num())
135     Возвращает CurrentObject
139   Вызывает CachedRootObject.Reset()
140   Вызывает CachedSubObjectHierarchy.Reset()
142   Возвращает nullptr
145 Возвращает RootObject
```

<a id="sym-1239695"></a>

## UE::Transaction::FPersistentObjectRef::AddReferencedObjects

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 148 · function

```
void UE::Transaction::FPersistentObjectRef::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 148–163

```
150 Вызывает Collector.AddReferencedObject(RootObject)
152 Если (ReferenceType == EReferenceType::SubObject)
158   Перебор — for (TWeakObjectPtr<UObject>& CachedSubObject : CachedSubObjectHierarchy)
160     Вызывает Collector.AddReferencedObject(CachedSubObject)
```

<a id="sym-1239696"></a>

## UE::Transaction::FPersistentObjectRef::GetOnUseOuterDelegates

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 165 · function

```
TArray<FPersistentObjectRef::OnUseOuterDelegate> & UE::Transaction::FPersistentObjectRef::GetOnUseOuterDelegates()
```

Границы Ctags · строки 165–169

```
167 Объявляет — static TArray<FPersistentObjectRef::OnUseOuterDelegate> Delegates;
168 Возвращает Delegates
```

<a id="sym-1239697"></a>

## UE::Transaction::FSerializedTaggedData::FromOffsetAndSize

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 171 · function

```
FSerializedTaggedData UE::Transaction::FSerializedTaggedData::FromOffsetAndSize(const int64 InOffset,const int64 InSize)
```

AST · строки 171–174

```
173 Возвращает FSerializedTaggedData{ InOffset, InSize }
```

<a id="sym-1239698"></a>

## UE::Transaction::FSerializedTaggedData::FromStartAndEnd

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 176 · function

```
FSerializedTaggedData UE::Transaction::FSerializedTaggedData::FromStartAndEnd(const int64 InStart,const int64 InEnd)
```

AST · строки 176–179

```
178 Возвращает FSerializedTaggedData{ InStart, InEnd - InStart }
```

<a id="sym-1239699"></a>

## UE::Transaction::FSerializedTaggedData::AppendSerializedData

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 181 · function

```
void UE::Transaction::FSerializedTaggedData::AppendSerializedData(const int64 InOffset,const int64 InSize)
```

AST · строки 181–193

```
183 Если (DataOffset == INDEX_NONE)
185   Записывает в DataOffset значение InOffset
186   Записывает в DataSize значение InSize
188 Иначе
190   Записывает в DataOffset значение FMath::Min(DataOffset, InOffset)
191   Записывает в DataSize значение FMath::Max(InOffset + InSize - DataOffset, DataSize)
```

<a id="sym-1239700"></a>

## UE::Transaction::FSerializedTaggedData::AppendSerializedData

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 195 · function

```
void UE::Transaction::FSerializedTaggedData::AppendSerializedData(const FSerializedTaggedData & InData)
```

AST · строки 195–201

```
197 Если (InData.HasSerializedData())
199   Вызывает AppendSerializedData(InData.DataOffset, InData.DataSize)
```

<a id="sym-1239701"></a>

## UE::Transaction::FSerializedTaggedData::HasSerializedData

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 203 · function

```
bool UE::Transaction::FSerializedTaggedData::HasSerializedData() const
```

AST · строки 203–206

```
205 Возвращает DataOffset != INDEX_NONE && DataSize != 0
```

<a id="sym-1239702"></a>

## UE::Transaction::FSerializedObjectData::Read

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 209 · function

```
void UE::Transaction::FSerializedObjectData::Read(void * Dest,int64 Offset,int64 Num) const
```

AST · строки 209–213

```
211 Вызывает checkSlow(Offset + Num <= Data.Num())
212 Вызывает FMemory::Memcpy(Dest, &Data[Offset], Num)
```

<a id="sym-1239703"></a>

## UE::Transaction::FSerializedObjectData::Write

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 215 · function

```
void UE::Transaction::FSerializedObjectData::Write(const void * Src,int64 Offset,int64 Num)
```

AST · строки 215–222

```
217 Если (Offset == Data.Num())
219   Вызывает Data.AddUninitialized(Num)
221 Вызывает FMemory::Memcpy(&Data[Offset], Src, Num)
```

<a id="sym-1239704"></a>

## UE::Transaction::FSerializedObjectDataReader::FSerializedObjectDataReader

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 228 · function

```
UE::Transaction::FSerializedObjectDataReader::FSerializedObjectDataReader(const FSerializedObject & InSerializedObject)
```

AST · строки 228–232

```
229 Инициализирует — : SerializedObject(InSerializedObject)
231 Вызывает SetIsLoading(true)
```

<a id="sym-1239705"></a>

## UE::Transaction::FSerializedObjectDataReader::Serialize

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 234 · function

```
void UE::Transaction::FSerializedObjectDataReader::Serialize(void * SerData,int64 Num)
```

AST · строки 234–241

```
236 Если (Num)
238   Вызывает SerializedObject.SerializedData.Read(SerData, Offset, Num)
239   Обновляет Offset операцией += с Num
```

<a id="sym-1239706"></a>

## UE::Transaction::FSerializedObjectDataReader::operator <<

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 243 · function

```
FArchive & UE::Transaction::FSerializedObjectDataReader::operator <<(FName & N)
```

Границы Ctags · строки 243–249

```
245 Объявляет — int32 NameIndex = 0;
246 Операция — *this << NameIndex
247 Записывает в N значение SerializedObject.ReferencedNames[NameIndex]
248 Возвращает *this
```

<a id="sym-1239707"></a>

## UE::Transaction::FSerializedObjectDataReader::operator <<

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 251 · function

```
FArchive & UE::Transaction::FSerializedObjectDataReader::operator <<(UObject * & Res)
```

Границы Ctags · строки 251–264

```
253 Объявляет — int32 ObjectIndex = 0;
254 Операция — *this << ObjectIndex
255 Если (ObjectIndex != INDEX_NONE)
257   Записывает в Res значение SerializedObject.ReferencedObjects[ObjectIndex].Get()
259 Иначе
261   Записывает в Res значение nullptr
263 Возвращает *this
```

<a id="sym-1239708"></a>

## UE::Transaction::Internal::FSerializedObjectDataWriterCommon::FSerializedObjectDataWriterCommon

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 270 · function

```
UE::Transaction::Internal::FSerializedObjectDataWriterCommon::FSerializedObjectDataWriterCommon(FSerializedObjectData & InSerializedData)
```

AST · строки 270–274

```
271 Инициализирует — : SerializedData(InSerializedData)
273 Вызывает SetIsSaving(true)
```

<a id="sym-1239709"></a>

## UE::Transaction::Internal::FSerializedObjectDataWriterCommon::Serialize

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 276 · function

```
void UE::Transaction::Internal::FSerializedObjectDataWriterCommon::Serialize(void * SerData,int64 Num)
```

AST · строки 276–286

```
278 Если (Num)
280   Объявляет — int64 DataIndex = Offset;
281   Вызывает SerializedData.Write(SerData, Offset, Num)
282   Обновляет Offset операцией += с Num
284   Вызывает OnDataSerialized(DataIndex, Num)
```

<a id="sym-1239710"></a>

## UE::Transaction::FSerializedObjectDataWriter::FSerializedObjectDataWriter

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 291 · function

```
UE::Transaction::FSerializedObjectDataWriter::FSerializedObjectDataWriter(FSerializedObject & InSerializedObject)
```

AST · строки 291–304

```
292 Инициализирует — : Internal::FSerializedObjectDataWriterCommon(InSerializedObject.SerializedData) , SerializedObject(InSerializedObject)
295 Цикл — for (int32 ObjIndex = 0; ObjIndex < SerializedObject.ReferencedObjects.Num(); ++ObjIndex)
297   Вызывает ObjectMap.Add(SerializedObject.ReferencedObjects[ObjIndex].Get(), ObjIndex)
300 Цикл — for (int32 NameIndex = 0; NameIndex < SerializedObject.ReferencedNames.Num(); ++NameIndex)
302   Вызывает NameMap.Add(SerializedObject.ReferencedNames[NameIndex], NameIndex)
```

<a id="sym-1239711"></a>

## UE::Transaction::FSerializedObjectDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 306 · function

```
FArchive & UE::Transaction::FSerializedObjectDataWriter::operator <<(FName & N)
```

Границы Ctags · строки 306–321

```
308 Объявляет — int32 NameIndex = INDEX_NONE;
309 Объявляет — const int32* NameIndexPtr = NameMap.Find(N);
310 Если (NameIndexPtr)
312   Записывает в NameIndex значение *NameIndexPtr
314 Иначе
316   Записывает в NameIndex значение SerializedObject.ReferencedNames.Add(N)
317   Вызывает NameMap.Add(N, NameIndex)
320 Возвращает *this << NameIndex
```

<a id="sym-1239712"></a>

## UE::Transaction::FSerializedObjectDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 323 · function

```
FArchive & UE::Transaction::FSerializedObjectDataWriter::operator <<(UObject * & Res)
```

Границы Ctags · строки 323–338

```
325 Объявляет — int32 ObjectIndex = INDEX_NONE;
326 Объявляет — const int32* ObjIndexPtr = ObjectMap.Find(Res);
327 Если (ObjIndexPtr)
329   Записывает в ObjectIndex значение *ObjIndexPtr
331 Иначе
331   Если (Res)
333     Записывает в ObjectIndex значение SerializedObject.ReferencedObjects.Add(FPersistentObjectRef(Res))
334     Вызывает ObjectMap.Add(Res, ObjectIndex)
337 Возвращает *this << ObjectIndex
```

<a id="sym-1239713"></a>

## UE::Transaction::FDiffableObjectDataWriter::FDiffableObjectDataWriter

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 341 · function

```
UE::Transaction::FDiffableObjectDataWriter::FDiffableObjectDataWriter(FDiffableObject & InDiffableObject,TArrayView<const FProperty * > InPropertiesToSerialize)
```

AST · строки 341–347

```
342 Инициализирует — : Internal::FSerializedObjectDataWriterCommon(InDiffableObject.SerializedData) , DiffableObject(InDiffableObject) , PropertiesToSerialize(InPropertiesToSerialize)
346 Вызывает SetWantBinaryPropertySerialization(true)
```

<a id="sym-1239714"></a>

## UE::Transaction::FDiffableObjectDataWriter::GetTaggedDataKey

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 349 · function

```
FName UE::Transaction::FDiffableObjectDataWriter::GetTaggedDataKey() const
```

AST · строки 349–388

```
351 Объявляет — FName TaggedDataKey;
354 Если (TaggedDataKey.IsNone())
356   Объявляет — const FArchiveSerializedPropertyChain* PropertyChain = GetSerializedPropertyChain();
357   Если (PropertyChain && PropertyChain->GetNumProperties() > 0)
359     Записывает в TaggedDataKey значение CachedSerializedTaggedPropertyKey.SyncCache(*PropertyChain)
364 Если (TaggedDataKey.IsNone() && bIsPerformingScriptSerialization)
366   Записывает в bWasUsingTaggedDataKey_ScriptData значение true
367   Записывает в TaggedDataKey значение FName(TaggedDataKey_ScriptData, TaggedDataKeyIndex_ScriptData)
369 Иначе
369   Если (bWasUsingTaggedDataKey_ScriptData)
371     Операция — ++TaggedDataKeyIndex_ScriptData
372     Записывает в bWasUsingTaggedDataKey_ScriptData значение false
376 Если (TaggedDataKey.IsNone())
378   Записывает в bWasUsingTaggedDataKey_UnknownData значение true
379   Записывает в TaggedDataKey значение FName(TaggedDataKey_UnknownData, TaggedDataKeyIndex_UnknownData)
381 Иначе
381   Если (bWasUsingTaggedDataKey_UnknownData)
383     Операция — ++TaggedDataKeyIndex_UnknownData
384     Записывает в bWasUsingTaggedDataKey_UnknownData значение false
387 Возвращает TaggedDataKey
```

<a id="sym-1239715"></a>

## UE::Transaction::FDiffableObjectDataWriter::DoesObjectMatchDiffableObject

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 390 · function

```
bool UE::Transaction::FDiffableObjectDataWriter::DoesObjectMatchDiffableObject(const UObject * Obj) const
```

AST · строки 390–395

```
392 Объявляет — FNameBuilder ObjPathName;
393 Вызывает Obj->GetPathName(nullptr, ObjPathName)
394 Возвращает FName(ObjPathName) == DiffableObject.ObjectInfo.ObjectPathName
```

<a id="sym-1239716"></a>

## UE::Transaction::FDiffableObjectDataWriter::ShouldSkipProperty

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 397 · function

```
bool UE::Transaction::FDiffableObjectDataWriter::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 397–402

```
399 Возвращает (PropertiesToSerialize.Num() > 0 && !PropertiesToSerialize.Contains(InProperty)) || InProperty->HasAnyPropertyFlags(CPF_NonTransactional | CPF_Deprecated) || Internal::FSerializedObjectDataWriterCommon::ShouldSkipProperty(InProperty)
```

<a id="sym-1239717"></a>

## UE::Transaction::FDiffableObjectDataWriter::MarkScriptSerializationStart

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 404 · function

```
void UE::Transaction::FDiffableObjectDataWriter::MarkScriptSerializationStart(const UObject * Obj)
```

AST · строки 404–412

```
406 Вызывает FArchiveUObject::MarkScriptSerializationStart(Obj)
408 Если (DoesObjectMatchDiffableObject(Obj))
410   Записывает в bIsPerformingScriptSerialization значение true
```

<a id="sym-1239718"></a>

## UE::Transaction::FDiffableObjectDataWriter::MarkScriptSerializationEnd

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 414 · function

```
void UE::Transaction::FDiffableObjectDataWriter::MarkScriptSerializationEnd(const UObject * Obj)
```

AST · строки 414–422

```
416 Вызывает FArchiveUObject::MarkScriptSerializationEnd(Obj)
418 Если (DoesObjectMatchDiffableObject(Obj))
420   Записывает в bIsPerformingScriptSerialization значение false
```

<a id="sym-1239719"></a>

## UE::Transaction::FDiffableObjectDataWriter::OnDataSerialized

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 424 · function

```
void UE::Transaction::FDiffableObjectDataWriter::OnDataSerialized(int64 InOffset,int64 InNum)
```

AST · строки 424–433

```
427 Объявляет — const FName SerializedTaggedDataKey = GetTaggedDataKey();
428 Если (!SerializedTaggedDataKey.IsNone())
430   Объявляет — FSerializedTaggedData& SerializedTaggedData = CachedSerializedTaggedDataEntry.SyncCache(DiffableObject, SerializedTaggedDataKey);
431   Вызывает SerializedTaggedData.AppendSerializedData(InOffset, InNum)
```

<a id="sym-1239720"></a>

## UE::Transaction::FDiffableObjectDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 435 · function

```
FArchive & UE::Transaction::FDiffableObjectDataWriter::operator <<(FName & N)
```

Границы Ctags · строки 435–440

```
437 Объявляет — uint32 NameDisplayIndex = N.GetDisplayIndex().ToUnstableInt();
438 Объявляет — int32 NameNumericSuffix = N.GetNumber();
439 Возвращает *this << NameDisplayIndex << NameNumericSuffix
```

<a id="sym-1239721"></a>

## UE::Transaction::FDiffableObjectDataWriter::operator <<

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 442 · function

```
FArchive & UE::Transaction::FDiffableObjectDataWriter::operator <<(UObject * & Res)
```

Границы Ctags · строки 442–452

```
444 Объявляет — FName ResPathName;
445 Если (Res)
447   Объявляет — FNameBuilder ResPathNameBuilder;
448   Вызывает Res->GetPathName(nullptr, ResPathNameBuilder)
449   Записывает в ResPathName значение FName(ResPathNameBuilder)
451 Возвращает *this << ResPathName
```

<a id="sym-1239722"></a>

## UE::Transaction::FDiffableObjectDataWriter::FCachedPropertyKey::SyncCache

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 454 · function

```
FName UE::Transaction::FDiffableObjectDataWriter::FCachedPropertyKey::SyncCache(const FArchiveSerializedPropertyChain & InPropertyChain)
```

Границы Ctags · строки 454–464

```
456 Объявляет — const uint32 CurrentUpdateCount = InPropertyChain.GetUpdateCount();
457 Если (CurrentUpdateCount != LastUpdateCount)
459   Записывает в CachedKey значение InPropertyChain.GetNumProperties() > 0 ? InPropertyChain.GetPropertyFromRoot(0)->GetFName() : FName()
460   Записывает в LastUpdateCount значение CurrentUpdateCount
463 Возвращает CachedKey
```

<a id="sym-1239723"></a>

## UE::Transaction::FDiffableObjectDataWriter::FCachedTaggedDataEntry::SyncCache

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 466 · function

```
FSerializedTaggedData & UE::Transaction::FDiffableObjectDataWriter::FCachedTaggedDataEntry::SyncCache(FDiffableObject & InDiffableObject,const FName InSerializedTaggedDataKey)
```

Границы Ctags · строки 466–475

```
468 Если (CachedKey != InSerializedTaggedDataKey)
470   Записывает в CachedKey значение InSerializedTaggedDataKey
471   Записывает в CachedEntryPtr значение &InDiffableObject.SerializedTaggedData.FindOrAdd(InSerializedTaggedDataKey)
474 Возвращает *CachedEntryPtr
```

<a id="sym-1239724"></a>

## UE::Transaction::DiffUtil::IsGeneratingDiffableObject

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 482 · function

```
bool UE::Transaction::DiffUtil::IsGeneratingDiffableObject(const FArchive & Ar)
```

AST · строки 482–485

```
484 Возвращает GCurrentDiffableObjectDataWriter == &Ar
```

<a id="sym-1239725"></a>

## UE::Transaction::DiffUtil::GetDiffableObject

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 487 · function

```
FDiffableObject UE::Transaction::DiffUtil::GetDiffableObject(const UObject * Object,const FGetDiffableObjectOptions & Options)
```

AST · строки 487–516

```
489 Объявляет — FDiffableObject DiffableObject;
490 Вызывает DiffableObject.SetObject(Object)
492 Если (Options.bSerializeEvenIfPendingKill || !DiffableObject.ObjectInfo.bIsPendingKill)
494   Объявляет — FDiffableObjectDataWriter DiffWriter(DiffableObject, Options.PropertiesToSerialize);
495   Объявляет — TGuardValue<FArchive*> GuardGCurrentDiffableObjectDataWriter(GCurrentDiffableObjectDataWriter, &DiffWriter);
497   Выбор ветви — switch (Options.ObjectSerializationMode)
499     Ветка EGetDiffableObjectMode::SerializeObject
500       Вызывает const_cast<UObject*>(Object)->Serialize(DiffWriter)
501       Выходит из ближайшего цикла или switch — break;
502     Ветка EGetDiffableObjectMode::SerializeProperties
503       Вызывает const_cast<UObject*>(Object)->SerializeScriptProperties(DiffWriter)
504       Выходит из ближайшего цикла или switch — break;
505     Ветка EGetDiffableObjectMode::Custom
506       Вызывает check(Options.CustomSerializer)
507       Вызывает Options.CustomSerializer(DiffWriter)
508       Выходит из ближайшего цикла или switch — break;
509     Ветка default
510       Вызывает checkf(false, TEXT("Unknown EGetDiffableObjectMode!"))
511       Выходит из ближайшего цикла или switch — break;
515 Возвращает DiffableObject
```

<a id="sym-1239726"></a>

## UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache::GetArchetypeDiffableObject

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 518 · function

```
const FDiffableObject & UE::Transaction::DiffUtil::FDiffableObjectArchetypeCache::GetArchetypeDiffableObject(const UObject * Archetype,const FGetDiffableObjectOptions & Options)
```

Границы Ctags · строки 518–534

```
520 Если (Archetype)
522   Если (const FDiffableObject* ExistingDiffableObject = ArchetypeDiffableObjects.Find(Archetype))
524     Возвращает *ExistingDiffableObject
526   Иначе
528     Возвращает ArchetypeDiffableObjects.Add(Archetype, GetDiffableObject(Archetype, Options))
532 Объявляет — static const FDiffableObject EmptyDiffableObject;
533 Возвращает EmptyDiffableObject
```

<a id="sym-1239727"></a>

## UE::Transaction::DiffUtil::GenerateObjectDataDiff_Impl

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 536 · function

```
void UE::Transaction::DiffUtil::GenerateObjectDataDiff_Impl(const FDiffableObject & OldDiffableObject,const FDiffableObject & NewDiffableObject,FTransactionObjectDeltaChange & OutDeltaChange,const FGenerateObjectDiffOptions & DiffOptions)
```

AST · строки 536–619

```
538 Объявляет — auto IsTaggedDataBlockIdentical = [&OldDiffableObject, &NewDiffableObject, &OutDeltaChange](const FName TaggedDataKey, const FSerializedTaggedData& OldSerializedTaggedData, const FSerializedTaggedData& NewSerializedTaggedData) -> bool { // Binary compare the serialized data to see if something has changed for this property bool bIsTaggedDataIdentical = OldSerializedTaggedData.DataSize == NewSerializedTaggedData.DataSize; if (bIsTaggedDataIdentical && OldSerializedTaggedData.HasSerializedData()) { bIsTaggedDataIdentical = FMemory::Memcmp(OldDiffableObject.SerializedData.GetPtr(OldSerializedTaggedData.DataOffset), NewDiffableObject.SerializedData.GetPtr(NewSerializedTaggedData.DataOffset), NewSerializedTaggedData.DataSize) == 0; } return bIsTaggedDataIdentical; };
549 Объявляет — auto ShouldCompareTaggedData = [&DiffOptions](const FName TaggedDataKey) -> bool { if (TaggedDataKey.GetComparisonIndex() == TaggedDataKey_ScriptData.GetComparisonIndex()) { // Never compare script data, as it's assumed to be overhead around the tagged property serialization return false; } if (DiffOptions.ShouldSkipProperty && DiffOptions.ShouldSkipProperty(TaggedDataKey)) { return false; } return true; };
565 Объявляет — auto ShouldCompareAsNonPropertyData = [](const FName TaggedDataKey) { return TaggedDataKey.GetComparisonIndex() == TaggedDataKey_UnknownData.GetComparisonIndex(); };
570 Перебор — for (const TPair<FName, FSerializedTaggedData>& NewNamePropertyPair : NewDiffableObject.SerializedTaggedData)
572   Если (!ShouldCompareTaggedData(NewNamePropertyPair.Key))
574     Переходит к следующей итерации — continue;
577   Объявляет — const FSerializedTaggedData* OldSerializedTaggedData = OldDiffableObject.SerializedTaggedData.Find(NewNamePropertyPair.Key);
578   Если (ShouldCompareAsNonPropertyData(NewNamePropertyPair.Key))
580     Если (DiffOptions.bFullDiff && !OutDeltaChange.bHasNonPropertyChanges && (!OldSerializedTaggedData || !IsTaggedDataBlockIdentical(NewNamePropertyPair.Key, *OldSerializedTaggedData, NewNamePropertyPair.Value)))
582       Записывает в OutDeltaChange.bHasNonPropertyChanges значение true
585   Иначе
585     Если (OldSerializedTaggedData)
587       Если (!IsTaggedDataBlockIdentical(NewNamePropertyPair.Key, *OldSerializedTaggedData, NewNamePropertyPair.Value))
589         Вызывает OutDeltaChange.ChangedProperties.AddUnique(NewNamePropertyPair.Key)
592     Иначе
592       Если (DiffOptions.bFullDiff)
595         Вызывает OutDeltaChange.ChangedProperties.AddUnique(NewNamePropertyPair.Key)
599 Если (DiffOptions.bFullDiff)
601   Перебор — for (const TPair<FName, FSerializedTaggedData>& OldNamePropertyPair : OldDiffableObject.SerializedTaggedData)
603     Если (!ShouldCompareTaggedData(OldNamePropertyPair.Key) || NewDiffableObject.SerializedTaggedData.Contains(OldNamePropertyPair.Key))
605       Переходит к следующей итерации — continue;
608     Если (ShouldCompareAsNonPropertyData(OldNamePropertyPair.Key))
610       Записывает в OutDeltaChange.bHasNonPropertyChanges значение true
612     Иначе
615       Вызывает OutDeltaChange.ChangedProperties.AddUnique(OldNamePropertyPair.Key)
```

<a id="sym-1239728"></a>

## UE::Transaction::DiffUtil::GenerateObjectDataDiff_Impl::__anona9a3a7e10202

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 539 · function

```
bool UE::Transaction::DiffUtil::GenerateObjectDataDiff_Impl::__anona9a3a7e10202(const FName TaggedDataKey, const FSerializedTaggedData& OldSerializedTaggedData, const FSerializedTaggedData& NewSerializedTaggedData)
```

Лямбда AST · строки 539–547

```
538 Захват лямбды — [&OldDiffableObject, &NewDiffableObject, &OutDeltaChange]
541 Объявляет — bool bIsTaggedDataIdentical = OldSerializedTaggedData.DataSize == NewSerializedTaggedData.DataSize;
542 Если (bIsTaggedDataIdentical && OldSerializedTaggedData.HasSerializedData())
544   Записывает в bIsTaggedDataIdentical значение FMemory::Memcmp(OldDiffableObject.SerializedData.GetPtr(OldSerializedTaggedData.DataOffset), NewDiffableObject.SerializedData.GetPtr(NewSerializedTaggedData.DataOffset), NewSerializedTaggedData.DataSize) == 0
546 Возвращает bIsTaggedDataIdentical
```

<a id="sym-1239729"></a>

## UE::Transaction::DiffUtil::GenerateObjectDataDiff_Impl::__anona9a3a7e10302

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 550 · function

```
bool UE::Transaction::DiffUtil::GenerateObjectDataDiff_Impl::__anona9a3a7e10302(const FName TaggedDataKey)
```

Лямбда AST · строки 550–563

```
549 Захват лямбды — [&DiffOptions]
551 Если (TaggedDataKey.GetComparisonIndex() == TaggedDataKey_ScriptData.GetComparisonIndex())
554   Возвращает false
557 Если (DiffOptions.ShouldSkipProperty && DiffOptions.ShouldSkipProperty(TaggedDataKey))
559   Возвращает false
562 Возвращает true
```

<a id="sym-1239730"></a>

## UE::Transaction::DiffUtil::GenerateObjectDataDiff_Impl::__anona9a3a7e10402

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 566 · function

```
UE::Transaction::DiffUtil::GenerateObjectDataDiff_Impl::__anona9a3a7e10402(const FName TaggedDataKey)
```

Лямбда AST · строки 566–568

```
565 Захват лямбды — []
567 Возвращает TaggedDataKey.GetComparisonIndex() == TaggedDataKey_UnknownData.GetComparisonIndex()
```

<a id="sym-1239731"></a>

## UE::Transaction::DiffUtil::GenerateObjectDiff

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 621 · function

```
FTransactionObjectDeltaChange UE::Transaction::DiffUtil::GenerateObjectDiff(const FDiffableObject & OldDiffableObject,const FDiffableObject & NewDiffableObject,const FGenerateObjectDiffOptions & DiffOptions,FDiffableObjectArchetypeCache * ArchetypeCache)
```

AST · строки 621–626

```
623 Объявляет — FTransactionObjectDeltaChange DeltaChange;
624 Вызывает GenerateObjectDiff(OldDiffableObject, NewDiffableObject, DeltaChange, DiffOptions, ArchetypeCache)
625 Возвращает DeltaChange
```

<a id="sym-1239732"></a>

## UE::Transaction::DiffUtil::GenerateObjectDiff

Source/Runtime/CoreUObject/Private/Misc/TransactionCommon.cpp, строка 628 · function

```
void UE::Transaction::DiffUtil::GenerateObjectDiff(const FDiffableObject & OldDiffableObject,const FDiffableObject & NewDiffableObject,FTransactionObjectDeltaChange & OutDeltaChange,const FGenerateObjectDiffOptions & DiffOptions,FDiffableObjectArchetypeCache * ArchetypeCache)
```

AST · строки 628–657

```
630 Если (DiffOptions.bFullDiff)
632   Обновляет OutDeltaChange.bHasNameChange операцией |= с OldDiffableObject.ObjectInfo.ObjectName != NewDiffableObject.ObjectInfo.ObjectName
633   Обновляет OutDeltaChange.bHasOuterChange операцией |= с OldDiffableObject.ObjectInfo.ObjectOuterPathName != NewDiffableObject.ObjectInfo.ObjectOuterPathName
634   Обновляет OutDeltaChange.bHasExternalPackageChange операцией |= с OldDiffableObject.ObjectInfo.ObjectExternalPackageName != NewDiffableObject.ObjectInfo.ObjectExternalPackageName
635   Обновляет OutDeltaChange.bHasPendingKillChange операцией |= с OldDiffableObject.ObjectInfo.bIsPendingKill != NewDiffableObject.ObjectInfo.bIsPendingKill
638 Если (DiffOptions.bDiffDataEvenIfPendingKill || OldDiffableObject.ObjectInfo.bIsPendingKill == NewDiffableObject.ObjectInfo.bIsPendingKill)
640   Вызывает GenerateObjectDataDiff_Impl(OldDiffableObject, NewDiffableObject, OutDeltaChange, DiffOptions)
642 Иначе
644   Если (!NewDiffableObject.ObjectInfo.bIsPendingKill)
646     Вызывает check(OldDiffableObject.ObjectInfo.bIsPendingKill)
648     Объявляет — FDiffableObjectArchetypeCache LocalArchetypeCache;
649     Объявляет — FDiffableObjectArchetypeCache& ArchetypeCacheRef = ArchetypeCache ? *ArchetypeCache : LocalArchetypeCache;
652     Объявляет — const FDiffableObject& DiffableArchetypeObject = ArchetypeCacheRef.GetArchetypeDiffableObject(NewDiffableObject.ObjectArchetype.Get(), DiffOptions.ArchetypeOptions);
653     Вызывает GenerateObjectDataDiff_Impl(DiffableArchetypeObject, NewDiffableObject, OutDeltaChange, DiffOptions)
```

<a id="sym-1239733"></a>

## FTransactionObjectId::SetObject

Source/Runtime/CoreUObject/Private/Misc/TransactionObjectEvent.cpp, строка 9 · function

```
void FTransactionObjectId::SetObject(const UObject * Object)
```

AST · строки 9–39

```
11 Объявляет — auto GetPathNameHelper = [](const UObject* ObjectToGet) -> FName { FNameBuilder ObjectPathNameBuilder; ObjectToGet->GetPathName(nullptr, ObjectPathNameBuilder); return FName(ObjectPathNameBuilder); };
18 Объявляет — auto ObjectPathHelper = [GetPathNameHelper](const UObject* ObjectToGet) -> FName { #if WITH_EDITOR FSoftObjectPath Path = FEditorPathHelper::GetEditorPath(ObjectToGet); return FName(Path.ToString()); #else return GetPathNameHelper(ObjectToGet); #endif };
27 Ветка препроцессора — #if WITH_EDITOR
28   Объявляет — const bool bEditorPathHelper = FEditorPathHelper::IsEnabled();
29   Ветка препроцессора — #else
30     Объявляет — const bool bEditorPathHelper = false;
32 Объявляет — const UPackage* ObjectPackage = Object->GetPackage();
33 Записывает в ObjectPackageName значение bEditorPathHelper ? ObjectPathHelper(ObjectPackage) : ObjectPackage->GetFName()
34 Записывает в ObjectName значение Object->GetFName()
35 Записывает в ObjectPathName значение ObjectPathHelper(Object)
36 Записывает в ObjectOuterPathName значение Object->GetOuter() ? ObjectPathHelper(Object->GetOuter()) : FName()
37 Записывает в ObjectExternalPackageName значение Object->GetExternalPackage() ? Object->GetExternalPackage()->GetFName() : FName()
38 Записывает в ObjectClassPathName значение GetPathNameHelper(Object->GetClass())
```

<a id="sym-1239734"></a>

## FTransactionObjectId::SetObject::__anon7e15e2b10102

Source/Runtime/CoreUObject/Private/Misc/TransactionObjectEvent.cpp, строка 12 · function

```
FName FTransactionObjectId::SetObject::__anon7e15e2b10102(const UObject* ObjectToGet)
```

Лямбда AST · строки 12–16

```
11 Захват лямбды — []
13 Объявляет — FNameBuilder ObjectPathNameBuilder;
14 Вызывает ObjectToGet->GetPathName(nullptr, ObjectPathNameBuilder)
15 Возвращает FName(ObjectPathNameBuilder)
```

<a id="sym-1239735"></a>

## FTransactionObjectId::SetObject::__anon7e15e2b10202

Source/Runtime/CoreUObject/Private/Misc/TransactionObjectEvent.cpp, строка 19 · function

```
FName FTransactionObjectId::SetObject::__anon7e15e2b10202(const UObject* ObjectToGet)
```

Лямбда AST · строки 19–26

```
18 Захват лямбды — [GetPathNameHelper]
20 Ветка препроцессора — #if WITH_EDITOR
21   Объявляет — FSoftObjectPath Path = FEditorPathHelper::GetEditorPath(ObjectToGet);
22   Возвращает FName(Path.ToString())
23   Ветка препроцессора — #else
24     Возвращает GetPathNameHelper(ObjectToGet)
```

<a id="sym-1239736"></a>

## FUObjectToken::FUObjectToken

Source/Runtime/CoreUObject/Private/Misc/UObjectToken.cpp, строка 10 · function

```
FUObjectToken::FUObjectToken(const UObject * InObject,const FText & InLabelOverride)
```

AST · строки 10–37

```
11 Инициализирует — : ObjectBeingReferenced(InObject)
13 Если (InObject)
15   Записывает в OriginalObjectPathName значение InObject->GetPathName()
18 Если ( !InLabelOverride.IsEmpty() )
20   Записывает в CachedText значение InLabelOverride
22 Иначе
24   Если ( DefaultGetObjectDisplayName.IsBound() )
26     Записывает в CachedText значение DefaultGetObjectDisplayName.Execute(InObject, false)
28   Иначе
28     Если ( InObject )
30       Записывает в CachedText значение FText::FromString( InObject->GetPathName() )
32     Иначе
34       Записывает в CachedText значение NSLOCTEXT("MessageLog", "NoneObjectToken", "<None>")
```

<a id="sym-1239737"></a>

## FUObjectToken::Create

Source/Runtime/CoreUObject/Private/Misc/UObjectToken.cpp, строка 39 · function

```
TSharedRef<FUObjectToken> FUObjectToken::Create(const UObject * InObject,const FText & InLabelOverride)
```

AST · строки 39–42

```
41 Возвращает MakeShareable(new FUObjectToken(InObject, InLabelOverride))
```

<a id="sym-1239738"></a>

## FUObjectToken::GetOnMessageTokenActivated

Source/Runtime/CoreUObject/Private/Misc/UObjectToken.cpp, строка 44 · function

```
const FOnMessageTokenActivated & FUObjectToken::GetOnMessageTokenActivated() const
```

Границы Ctags · строки 44–54

```
46 Если (MessageTokenActivated.IsBound())
48   Возвращает MessageTokenActivated
50 Иначе
52   Возвращает DefaultMessageTokenActivated
```

<a id="sym-1239739"></a>

## FWarnIfAssetsLoadedInScope::FWarnIfAssetsLoadedInScope

Source/Runtime/CoreUObject/Private/Misc/WarnIfAssetsLoadedInScope.cpp, строка 17 · function

```
FWarnIfAssetsLoadedInScope::FWarnIfAssetsLoadedInScope()
```

AST · строки 17–20

```
19 Записывает в AssetsLoadedHandle значение FCoreUObjectDelegates::OnAssetLoaded.AddRaw(this, &FWarnIfAssetsLoadedInScope::OnAssetLoaded)
```

<a id="sym-1239740"></a>

## FWarnIfAssetsLoadedInScope::FWarnIfAssetsLoadedInScope

Source/Runtime/CoreUObject/Private/Misc/WarnIfAssetsLoadedInScope.cpp, строка 22 · function

```
FWarnIfAssetsLoadedInScope::FWarnIfAssetsLoadedInScope(TConstArrayView<FAssetData> InSpecificAssets)
```

AST · строки 22–26

```
23 Инициализирует — : SpecificAssets(InSpecificAssets)
25 Записывает в AssetsLoadedHandle значение FCoreUObjectDelegates::OnAssetLoaded.AddRaw(this, &FWarnIfAssetsLoadedInScope::OnAssetLoaded)
```

<a id="sym-1239741"></a>

## FWarnIfAssetsLoadedInScope::~FWarnIfAssetsLoadedInScope

Source/Runtime/CoreUObject/Private/Misc/WarnIfAssetsLoadedInScope.cpp, строка 28 · function

```
FWarnIfAssetsLoadedInScope::~FWarnIfAssetsLoadedInScope()
```

AST · строки 28–54

```
30 Вызывает FCoreUObjectDelegates::OnAssetLoaded.Remove(AssetsLoadedHandle)
32 Объявляет — FMessageLog AssetLoadsLog("EditorErrors");
34 Перебор — for (const FLoadEvent& LoadEvent : ObjectsLoaded)
36   Объявляет — TSharedRef<FTokenizedMessage> ErrorMessage = AssetLoadsLog.Error();
37   Вызывает ErrorMessage->AddToken(FAssetNameToken::Create(LoadEvent.ObjectPath.ToString(),FText::FromString(LoadEvent.ObjectPath.ToString())))
38   Вызывает ErrorMessage->AddToken(FTextToken::Create(LOCTEXT("DontLoadAssetsNow", "was loaded")))
40   Перебор — for (const FProgramCounterSymbolInfo& CallInfo : LoadEvent.Callstack)
42     Объявляет — ANSICHAR HumanReadableString[1024] = { '\0' };
43     Если (FPlatformStackWalk::SymbolInfoToHumanReadableString(CallInfo, HumanReadableString, sizeof(HumanReadableString)))
45       Вызывает ErrorMessage->AddToken(FTextToken::Create(FText::FromString(FString(HumanReadableString) + TEXT("\n"))))
50 Если (ObjectsLoaded.Num() > 0)
52   Вызывает AssetLoadsLog.Notify(LOCTEXT("AssetsLoadedUnexpectedly", "Asset Unexpectedly Loaded!"))
```

<a id="sym-1239742"></a>

## FWarnIfAssetsLoadedInScope::OnAssetLoaded

Source/Runtime/CoreUObject/Private/Misc/WarnIfAssetsLoadedInScope.cpp, строка 56 · function

```
void FWarnIfAssetsLoadedInScope::OnAssetLoaded(UObject * InObject)
```

AST · строки 56–77

```
59 Если (!IsEnabled())
61   Завершает вызов без значения
65 Если (!AssetsLoadedHandle.IsValid())
67   Завершает вызов без значения
70 Если (SpecificAssets.Num() == 0 || Algo::AnyOf(SpecificAssets, [InObject](const FAssetData& Asset){ return Asset.IsUAsset(InObject); }))
72   Объявляет — FLoadEvent Event;
73   Записывает в Event.ObjectPath значение FSoftObjectPath(InObject)
74   Записывает в Event.Callstack значение FPlatformStackWalk::GetStack(4, 15)
75   Вызывает ObjectsLoaded.Add(MoveTemp(Event))
```

<a id="sym-1239743"></a>

## FWarnIfAssetsLoadedInScope::OnAssetLoaded::__anon6b223f460102

Source/Runtime/CoreUObject/Private/Misc/WarnIfAssetsLoadedInScope.cpp, строка 70 · function

```
FWarnIfAssetsLoadedInScope::OnAssetLoaded::__anon6b223f460102(const FAssetData& Asset)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [InObject]
70 Возвращает Asset.IsUAsset(InObject)
```

<a id="sym-1239744"></a>

## FWarnIfAssetsLoadedInScope::IsEnabled

Source/Runtime/CoreUObject/Private/Misc/WarnIfAssetsLoadedInScope.cpp, строка 79 · function

```
bool FWarnIfAssetsLoadedInScope::IsEnabled() const
```

AST · строки 79–92

```
81 Объявляет — auto WarnIfAssetsLoadedEnabled = []() { if (FParse::Param(FCommandLine::Get(), TEXT("WarnIfAssetsLoaded"))) { return true; } return false; };
89 Объявляет — static const bool bWarnIfAssetsLoadedEnabled = WarnIfAssetsLoadedEnabled();
91 Возвращает bWarnIfAssetsLoadedEnabled
```

<a id="sym-1239745"></a>

## FWarnIfAssetsLoadedInScope::IsEnabled::__anon6b223f460202

Source/Runtime/CoreUObject/Private/Misc/WarnIfAssetsLoadedInScope.cpp, строка 82 · function

```
FWarnIfAssetsLoadedInScope::IsEnabled::__anon6b223f460202()
```

Лямбда AST · строки 82–88

```
81 Захват лямбды — []
83 Если (FParse::Param(FCommandLine::Get(), TEXT("WarnIfAssetsLoaded")))
85   Возвращает true
87 Возвращает false
```

<a id="sym-1239746"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Misc/WorldCompositionUtility.cpp, строка 14 · function

```
FArchive & operator <<(FArchive & Ar,FWorldTileLayer & D)
```

Границы Ctags · строки 14–30

```
17 Операция — Ar << D.Name << D.Reserved0 << D.Reserved1
19 Если (Ar.UEVer() >= VER_UE4_WORLD_LEVEL_INFO_UPDATED)
21   Операция — Ar << D.StreamingDistance
24 Если (Ar.UEVer() >= VER_UE4_WORLD_LAYER_ENABLE_DISTANCE_STREAMING)
26   Операция — Ar << D.DistanceStreamingEnabled
29 Возвращает Ar
```

<a id="sym-1239747"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Misc/WorldCompositionUtility.cpp, строка 32 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FWorldTileLayer & D)
```

AST · строки 32–49

```
34 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
35 Объявляет — const FPackageFileVersion Version = Slot.GetUnderlyingArchive().UEVer();
38 Операция — Record << SA_VALUE(TEXT("Name"), D.Name) << SA_VALUE(TEXT("Reserved0"), D.Reserved0) << SA_VALUE(TEXT("Reserved1"), D.Reserved1)
40 Если (Version >= VER_UE4_WORLD_LEVEL_INFO_UPDATED)
42   Операция — Record << SA_VALUE(TEXT("StreamingDistance"), D.StreamingDistance)
45 Если (Version >= VER_UE4_WORLD_LAYER_ENABLE_DISTANCE_STREAMING)
47   Операция — Record << SA_VALUE(TEXT("DistanceStreamingEnabled"), D.DistanceStreamingEnabled)
```

<a id="sym-1239748"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Misc/WorldCompositionUtility.cpp, строка 51 · function

```
FArchive & operator <<(FArchive & Ar,FWorldTileLODInfo & D)
```

Границы Ctags · строки 51–60

```
54 Операция — Ar << D.RelativeStreamingDistance << D.Reserved0 << D.Reserved1 << D.Reserved2 << D.Reserved3
59 Возвращает Ar
```

<a id="sym-1239749"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Misc/WorldCompositionUtility.cpp, строка 62 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FWorldTileLODInfo & D)
```

AST · строки 62–72

```
64 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
67 Операция — Record << SA_VALUE(TEXT("RelativeStreamingDistance"), D.RelativeStreamingDistance) << SA_VALUE(TEXT("Reserved0"), D.Reserved0) << SA_VALUE(TEXT("Reserved1"), D.Reserved1) << SA_VALUE(TEXT("Reserved2"), D.Reserved2) << SA_VALUE(TEXT("Reserved3"), D.Reserved3)
```

<a id="sym-1239750"></a>

## FWorldTileInfo::StreamArchive

Source/Runtime/CoreUObject/Private/Misc/WorldCompositionUtility.cpp, строка 74 · function

```
void FWorldTileInfo::StreamArchive(FArchive & Ar)
```

AST · строки 74–113

```
76 Объявляет — FWorldTileInfo& D = *this;
78 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
80 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::WorldCompositionTile3DOffset)
82   Объявляет — FIntPoint Position2D;
83   Операция — Ar << Position2D
84   Записывает в D.Position значение FIntVector(Position2D.X, Position2D.Y, 0)
86 Иначе
88   Операция — Ar << D.Position
91 Операция — Ar << D.Bounds
92 Операция — Ar << D.Layer
94 Если (Ar.UEVer() >= VER_UE4_WORLD_LEVEL_INFO_UPDATED)
96   Операция — Ar << D.bHideInTileView << D.ParentTilePackageName
99 Если (Ar.UEVer() >= VER_UE4_WORLD_LEVEL_INFO_LOD_LIST)
101   Операция — Ar << D.LODList
104 Если (Ar.UEVer() >= VER_UE4_WORLD_LEVEL_INFO_ZORDER)
106   Операция — Ar << D.ZOrder
109 Если (Ar.GetPortFlags() & PPF_DuplicateForPIE)
111   Операция — Ar << D.AbsolutePosition
```

<a id="sym-1239751"></a>

## FWorldTileInfo::StreamStructuredArchive

Source/Runtime/CoreUObject/Private/Misc/WorldCompositionUtility.cpp, строка 115 · function

```
void FWorldTileInfo::StreamStructuredArchive(FStructuredArchive::FSlot Slot)
```

AST · строки 115–143

```
117 Объявляет — FWorldTileInfo& D = *this;
118 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
119 Объявляет — const FPackageFileVersion ArchiveVersion = Slot.GetUnderlyingArchive().UEVer();
122 Операция — Record << SA_VALUE(TEXT("Position"), D.Position) << SA_VALUE(TEXT("Bounds"), D.Bounds) << SA_VALUE(TEXT("Layer"), D.Layer)
124 Если (ArchiveVersion >= VER_UE4_WORLD_LEVEL_INFO_UPDATED)
126   Операция — Record << SA_VALUE(TEXT("HideInTileView"), D.bHideInTileView) << SA_VALUE(TEXT("ParentTilePackageName"), D.ParentTilePackageName)
129 Если (ArchiveVersion >= VER_UE4_WORLD_LEVEL_INFO_LOD_LIST)
131   Операция — Record << SA_VALUE(TEXT("LODList"), D.LODList)
134 Если (ArchiveVersion >= VER_UE4_WORLD_LEVEL_INFO_ZORDER)
136   Операция — Record << SA_VALUE(TEXT("ZOrder"), D.ZOrder)
139 Если (Slot.GetUnderlyingArchive().GetPortFlags() & PPF_DuplicateForPIE)
141   Операция — Record << SA_VALUE(TEXT("AbsolutePosition"), D.AbsolutePosition)
```

<a id="sym-1239752"></a>

## FWorldTileInfo::Read

Source/Runtime/CoreUObject/Private/Misc/WorldCompositionUtility.cpp, строка 145 · function

```
bool FWorldTileInfo::Read(const FString & InPackageFileName,FWorldTileInfo & OutInfo)
```

AST · строки 145–186

```
148 Записывает в OutInfo значение FWorldTileInfo()
151 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*InPackageFileName));
152 Если (FileReader == NULL)
155   Возвращает false
159 Объявляет — FPackageFileSummary FileSummary;
160 Операция — (*FileReader) << FileSummary
163 Если (FileSummary.Tag != PACKAGE_FILE_TAG)
166   Возвращает false
170 Если (FileSummary.WorldTileInfoDataOffset != 0)
173   Вызывает FileReader->Seek(FileSummary.WorldTileInfoDataOffset)
176   Вызывает FileReader->SetUEVer(FileSummary.GetFileVersionUE())
177   Вызывает FileReader->SetEngineVer(FileSummary.SavedByEngineVersion)
178   Вызывает FileReader->SetLicenseeUEVer(FileSummary.GetFileVersionLicenseeUE())
179   Вызывает FileReader->SetCustomVersions(FileSummary.GetCustomVersionContainer())
182   Операция — *FileReader << OutInfo
185 Возвращает true
```

<a id="sym-1239753"></a>

## FArchiveCrc32::FArchiveCrc32

Source/Runtime/CoreUObject/Private/Serialization/ArchiveCrc32.cpp, строка 9 · function

```
FArchiveCrc32::FArchiveCrc32(uint32 InCRC,UObject * InRootObject)
```

AST · строки 9–14

```
10 Инициализирует — : CRC(InCRC) , InitialCRC(InCRC) , RootObject(InRootObject)
13 Пустое тело функции.
```

<a id="sym-1239754"></a>

## FArchiveCrc32::Serialize

Source/Runtime/CoreUObject/Private/Serialization/ArchiveCrc32.cpp, строка 16 · function

```
void FArchiveCrc32::Serialize(void * Data,int64 Num)
```

AST · строки 16–28

```
18 Объявляет — uint8* BytePointer = static_cast<uint8*>(Data);
19 Цикл с условием — while (Num > 0)
21   Объявляет — const int32 BytesToHash = static_cast<int32>(FMath::Min(Num, int64(MAX_int32)));
23   Записывает в CRC значение FCrc::MemCrc32(BytePointer, BytesToHash, CRC)
25   Обновляет Num операцией -= с BytesToHash
26   Обновляет BytePointer операцией += с BytesToHash
```

<a id="sym-1239755"></a>

## FArchiveCrc32::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveCrc32.cpp, строка 30 · function

```
FArchive & FArchiveCrc32::operator <<(class FName & Name)
```

Границы Ctags · строки 30–34

```
32 Записывает в CRC значение FCrc::StrCrc32(*Name.ToString(), CRC)
33 Возвращает *this
```

<a id="sym-1239756"></a>

## FArchiveCrc32::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveCrc32.cpp, строка 36 · function

```
FArchive & FArchiveCrc32::operator <<(class UObject * & Object)
```

Границы Ctags · строки 36–48

```
38 Если (!RootObject || !Object || !Object->IsIn(RootObject))
40   Записывает в CRC значение FCrc::StrCrc32(*GetPathNameSafe(Object), CRC)
42 Иначе
44   Записывает в CRC значение FArchiveObjectCrc32().Crc32(Object, RootObject, CRC)
47 Возвращает *this
```

<a id="sym-1239757"></a>

## FArchiveCrc32::Reset

Source/Runtime/CoreUObject/Private/Serialization/ArchiveCrc32.cpp, строка 50 · function

```
void FArchiveCrc32::Reset()
```

AST · строки 50–54

```
52 Вызывает FArchiveUObject::Reset()
53 Записывает в CRC значение InitialCRC
```

<a id="sym-1239758"></a>

## FArchiveDescribeReference::FArchiveDescribeReference

Source/Runtime/CoreUObject/Private/Serialization/ArchiveDescribeReference.cpp, строка 7 · function

```
FArchiveDescribeReference::FArchiveDescribeReference(UObject * Src,UObject * InTarget,FOutputDevice & InOutput)
```

AST · строки 7–19

```
7 Инициализирует — : Source(Src) , Target(InTarget) , Output(InOutput)
12 Записывает в ArIsObjectReferenceCollector значение true
14 Записывает в ArIgnoreArchetypeRef значение false
15 Записывает в ArIgnoreOuterRef значение true
16 Записывает в ArIgnoreClassRef значение false
18 Вызывает Source->Serialize( *this )
```

<a id="sym-1239759"></a>

## FArchiveDescribeReference::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveDescribeReference.cpp, строка 21 · function

```
FArchive & FArchiveDescribeReference::operator <<(class UObject * & Obj)
```

Границы Ctags · строки 21–52

```
23 Если (Obj == Target)
25   Если (GetSerializedProperty())
27     Вызывает Output.Logf(TEXT("        [%s]"), *GetSerializedProperty()->GetFullName())
29   Иначе
31     Вызывает Output.Logf(TEXT("        [native]"))
33   Объявляет — PTRINT BigOffset = ((uint8*)&Obj) - (uint8*)Source;
34   Если (BigOffset > 0 && BigOffset < Source->GetClass()->GetPropertiesSize())
36     Объявляет — int32 Offset = int32(BigOffset);
37     Объявляет — UClass* UseClass = Source->GetClass();
38     Объявляет — UClass* SuperClass = UseClass->GetSuperClass();
39     Цикл с условием — while (1)
41       Если (!SuperClass || Offset >= SuperClass->GetPropertiesSize())
43         Выходит из ближайшего цикла или switch — break;
45       Записывает в UseClass значение SuperClass
46       Записывает в SuperClass значение UseClass->GetSuperClass()
48     Вызывает Output.Logf(TEXT("            class %s offset %d, offset from UObject %d "), *UseClass->GetName(), SuperClass ? Offset - SuperClass->GetPropertiesSize() : Offset, Offset)
51 Возвращает *this
```

<a id="sym-1239760"></a>

## FArchiveDescribeReference::FArchiveDescribeReference

Source/Runtime/CoreUObject/Private/Serialization/ArchiveDescribeReference.h, строка 17 · prototype

```
FArchiveDescribeReference::FArchiveDescribeReference(UObject * Src,UObject * InTarget,FOutputDevice & InOutput)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239758)

Комментарий исходника

```
Constructor

@param	Src		the object to serialize which may contain a references
```

<a id="sym-1239761"></a>

## FArchiveDescribeReference::GetArchiveName

Source/Runtime/CoreUObject/Private/Serialization/ArchiveDescribeReference.h, строка 18 · function

```
FString FArchiveDescribeReference::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveFindAllRefs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("FArchiveFindAllRefs")
```

<a id="sym-1239762"></a>

## FArchiveDescribeReference::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveDescribeReference.h, строка 25 · prototype

```
FArchive & FArchiveDescribeReference::operator <<(class UObject * & Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239759)

Комментарий исходника

```
Serialize a reference *
```

<a id="sym-1239763"></a>

## FArchiveFindAllRefs::FArchiveFindAllRefs

Source/Runtime/CoreUObject/Private/Serialization/ArchiveFindAllRefs.cpp, строка 7 · function

```
FArchiveFindAllRefs::FArchiveFindAllRefs(UObject * Src)
```

AST · строки 7–17

```
10 Записывает в ArIsObjectReferenceCollector значение true
12 Записывает в ArIgnoreArchetypeRef значение false
13 Записывает в ArIgnoreOuterRef значение true
14 Записывает в ArIgnoreClassRef значение false
16 Вызывает Src->Serialize( *this )
```

<a id="sym-1239764"></a>

## FArchiveFindAllRefs::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveFindAllRefs.cpp, строка 19 · function

```
FArchive & FArchiveFindAllRefs::operator <<(class UObject * & Obj)
```

Границы Ctags · строки 19–26

```
21 Если (Obj)
23   Вызывает References.AddUnique(Obj)
25 Возвращает *this
```

<a id="sym-1239765"></a>

## FArchiveFindAllRefs::FArchiveFindAllRefs

Source/Runtime/CoreUObject/Private/Serialization/ArchiveFindAllRefs.h, строка 17 · prototype

```
FArchiveFindAllRefs::FArchiveFindAllRefs(UObject * Src)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239763)

Комментарий исходника

```
Constructor

@param	Src		the object to serialize which may contain a references
```

<a id="sym-1239766"></a>

## FArchiveFindAllRefs::GetArchiveName

Source/Runtime/CoreUObject/Private/Serialization/ArchiveFindAllRefs.h, строка 18 · function

```
FString FArchiveFindAllRefs::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveFindAllRefs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("FArchiveFindAllRefs")
```

<a id="sym-1239767"></a>

## FArchiveFindAllRefs::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveFindAllRefs.h, строка 25 · prototype

```
FArchive & FArchiveFindAllRefs::operator <<(class UObject * & Obj)
```

[Разбор связанной реализации](symbols-1240.md#sym-1239764)

Комментарий исходника

```
Serialize a reference *
```

<a id="sym-1239768"></a>

## FArchiveFindCulprit::FArchiveFindCulprit

Source/Runtime/CoreUObject/Private/Serialization/ArchiveFindCulprit.cpp, строка 17 · function

```
FArchiveFindCulprit::FArchiveFindCulprit(UObject * InFind,UObject * Src,bool InPretendSaving)
```

AST · строки 17–33

```
18 Инициализирует — : Find(InFind), Count(0), PretendSaving(InPretendSaving)
21 Записывает в ArIsObjectReferenceCollector значение true
24 Записывает в ArIgnoreOuterRef значение false
26 Если ( PretendSaving )
28   Вызывает this->SetIsSaving(true)
29   Вызывает this->SetIsPersistent(true)
32 Вызывает Src->Serialize( *this )
```

<a id="sym-1239769"></a>

## FArchiveFindCulprit::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveFindCulprit.cpp, строка 35 · function

```
FArchive & FArchiveFindCulprit::operator <<(UObject * & Obj)
```

Границы Ctags · строки 35–64

```
37 Если (Obj == Find)
39   Если (GetSerializedProperty() != nullptr)
41     Вызывает Referencers.AddUnique(GetSerializedProperty())
43   Операция — Count++
46 Если (PretendSaving && IsValid(Obj))
48   Если ((!Obj->HasAnyFlags(RF_Transient) || Obj->HasAnyFlags(RF_Public)) && !Obj->HasAnyMarks(OBJECTMARK_TagExp))
50     Если (Obj->HasAnyFlags(RF_Standalone) || Obj->HasAnyInternalFlags(EInternalObjectFlags::Native | EInternalObjectFlags::RootSet))
54       Объявляет — UObject* Outer = Obj->GetOuter();
55       Операция — *this << Outer
59     Объявляет — UObject* ObjectArchetype = Obj->GetArchetype();
60     Операция — *this << ObjectArchetype
63 Возвращает *this
```

<a id="sym-1239770"></a>

## FArchiveHasReferences::FArchiveHasReferences

Source/Runtime/CoreUObject/Private/Serialization/ArchiveHasReferences.cpp, строка 7 · function

```
FArchiveHasReferences::FArchiveHasReferences(UObject * InTarget,const TSet<UObject * > & InPotentiallyReferencedObjects)
```

AST · строки 7–52

```
8 Инициализирует — : Target(InTarget) , PotentiallyReferencedObjects(InPotentiallyReferencedObjects) , Result(false)
12 Вызывает check(InTarget)
14 Записывает в ArIsObjectReferenceCollector значение true
15 Вызывает InTarget->Serialize(*this)
17 Объявляет — class FArchiveProxyCollector : public FReferenceCollector { /** Archive we are a proxy for */ FArchive& Archive; public: FArchiveProxyCollector(FArchive& InArchive) : Archive(InArchive) { } virtual void HandleObjectReference(UObject*& Object, const UObject* ReferencingObject, const FProperty* ReferencingProperty) override { Archive << Object; } virtual void HandleObjectReferences(UObject** InObjects, const int32 ObjectNum, const UObject* InReferencingObject, const FProperty* InReferencingProperty) override { for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex) { UObject*& Object = InObjects[ObjectIndex]; Archive << Object; } } virtual bool IsIgnoringArchetypeRef() const override { return false; } virtual bool IsIgnoringTransient() const override { return false; } } ArchiveProxyCollector(*this);
48 Если (!Result)
50   Вызывает InTarget->GetClass()->CallAddReferencedObjects(InTarget, ArchiveProxyCollector)
```

<a id="sym-1239771"></a>

## FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::FArchiveProxyCollector

Source/Runtime/CoreUObject/Private/Serialization/ArchiveHasReferences.cpp, строка 22 · function

```
FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::FArchiveProxyCollector(FArchive & InArchive)
```

AST · строки 22–25

```
23 Инициализирует — : Archive(InArchive)
24 Пустое тело функции.
```

<a id="sym-1239772"></a>

## FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::HandleObjectReference

Source/Runtime/CoreUObject/Private/Serialization/ArchiveHasReferences.cpp, строка 26 · function

```
void FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 26–29

```
28 Операция — Archive << Object
```

<a id="sym-1239773"></a>

## FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Private/Serialization/ArchiveHasReferences.cpp, строка 30 · function

```
void FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::HandleObjectReferences(UObject ** InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 30–37

```
32 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
34   Объявляет — UObject*& Object = InObjects[ObjectIndex];
35   Операция — Archive << Object
```

<a id="sym-1239774"></a>

## FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/Serialization/ArchiveHasReferences.cpp, строка 38 · function

```
bool FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-1239775"></a>

## FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/Serialization/ArchiveHasReferences.cpp, строка 42 · function

```
bool FArchiveHasReferences::FArchiveHasReferences::FArchiveProxyCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1239776"></a>

## FArchiveHasReferences::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveHasReferences.cpp, строка 54 · function

```
FArchive & FArchiveHasReferences::operator <<(UObject * & Obj)
```

Границы Ctags · строки 54–64

```
56 Если ( Obj != nullptr && Obj != Target )
58   Если (PotentiallyReferencedObjects.Contains(Obj))
60     Записывает в Result значение true
63 Возвращает *this
```

<a id="sym-1239777"></a>

## FArchiveHasReferences::GetAllReferencers

Source/Runtime/CoreUObject/Private/Serialization/ArchiveHasReferences.cpp, строка 66 · function

```
TArray<UObject * > FArchiveHasReferences::GetAllReferencers(const TArray<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore)
```

AST · строки 66–69

```
68 Возвращает GetAllReferencers(TSet<UObject*>(Referencees), ObjectsToIgnore)
```

<a id="sym-1239778"></a>

## FArchiveHasReferences::GetAllReferencers

Source/Runtime/CoreUObject/Private/Serialization/ArchiveHasReferences.cpp, строка 71 · function

```
TArray<UObject * > FArchiveHasReferences::GetAllReferencers(const TSet<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore)
```

AST · строки 71–96

```
73 Объявляет — TArray<UObject*> Ret;
74 Если (Referencees.Num() > 0)
76   Цикл — for (FThreadSafeObjectIterator It; It; ++It)
78     Объявляет — UObject* PotentialReferencer = *It;
79     Если (ObjectsToIgnore && ObjectsToIgnore->Contains(PotentialReferencer))
81       Переходит к следующей итерации — continue;
84     Если ( !Referencees.Contains(PotentialReferencer) )
87       Объявляет — FArchiveHasReferences HasReferences(PotentialReferencer, Referencees);
88       Если (HasReferences.HasReferences())
90         Вызывает Ret.Add(PotentialReferencer)
95 Возвращает Ret
```

<a id="sym-1239779"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Serialization/ArchiveObjectCrc32.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogArchiveObjectCrc32,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1239780"></a>

## FArchiveObjectCrc32::FArchiveObjectCrc32

Source/Runtime/CoreUObject/Private/Serialization/ArchiveObjectCrc32.cpp, строка 15 · function

```
FArchiveObjectCrc32::FArchiveObjectCrc32()
```

AST · строки 15–27

```
16 Инициализирует — : MemoryWriter(SerializedObjectData) , ObjectBeingSerialized(NULL) , RootObject(NULL)
20 Записывает в ArIgnoreOuterRef значение true
26 Вызывает SetIsSaving(true)
```

<a id="sym-1239781"></a>

## FArchiveObjectCrc32::~FArchiveObjectCrc32

Source/Runtime/CoreUObject/Private/Serialization/ArchiveObjectCrc32.cpp, строка 29 · prototype

```
FArchiveObjectCrc32::~FArchiveObjectCrc32()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1239782"></a>

## FArchiveObjectCrc32::Serialize

Source/Runtime/CoreUObject/Private/Serialization/ArchiveObjectCrc32.cpp, строка 31 · function

```
void FArchiveObjectCrc32::Serialize(void * Data,int64 Length)
```

Передаёт управление MemoryWriter.Serialize с аргументами Data, Length. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает MemoryWriter.Serialize(Data, Length)
```

<a id="sym-1239783"></a>

## FArchiveObjectCrc32::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveObjectCrc32.cpp, строка 36 · function

```
FArchive & FArchiveObjectCrc32::operator <<(class FName & Name)
```

Границы Ctags · строки 36–47

```
38 Вызывает checkSlow(ObjectBeingSerialized)
41 Если (Name != ObjectBeingSerialized->GetFName())
43   Операция — MemoryWriter << Name
46 Возвращает *this
```

<a id="sym-1239784"></a>

## FArchiveObjectCrc32::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveObjectCrc32.cpp, строка 49 · function

```
FArchive & FArchiveObjectCrc32::operator <<(class UObject * & Object)
```

Границы Ctags · строки 49–53

```
51 Объявляет — FObjectPtr ObjectPtr(Object);
52 Возвращает *this << ObjectPtr
```

<a id="sym-1239785"></a>

## FArchiveObjectCrc32::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveObjectCrc32.cpp, строка 55 · function

```
FArchive & FArchiveObjectCrc32::operator <<(FObjectPtr & ObjectPtr)
```

Границы Ctags · строки 55–73

```
57 Если (!ObjectPtr)
59   Объявляет — FString UniqueName("None");
60   Операция — *this << UniqueName
62 Иначе
62   Если (!RootObject || !ObjectPtr.IsIn(FObjectPtr(const_cast<UObject*>(RootObject))))
64     Объявляет — FString UniqueName = ObjectPtr.GetPathName();
65     Операция — *this << UniqueName
67   Иначе
69     Вызывает ObjectsToSerialize.Enqueue(ObjectPtr.Get())
72 Возвращает *this
```

<a id="sym-1239786"></a>

## FArchiveObjectCrc32::Crc32

Source/Runtime/CoreUObject/Private/Serialization/ArchiveObjectCrc32.cpp, строка 75 · function

```
uint32 FArchiveObjectCrc32::Crc32(UObject * Object,UObject * Root,uint32 CRC)
```

AST · строки 75–128

```
77 Ветка препроцессора — #ifdef DEBUG_ARCHIVE_OBJECT_CRC32
78   Объявляет — const double StartTime = FPlatformTime::Seconds();
79   Вызывает UE_LOGF(LogArchiveObjectCrc32, Log, "### Calculating CRC for object: %ls with outer: %ls", *Object->GetName(), Object->GetOuter() ? *Object->GetOuter()->GetName() : TEXT("NULL"))
81 Записывает в RootObject значение Root
82 Если (Object)
84   Объявляет — TSet<UObject*> SerializedObjects;
87   Вызывает ObjectsToSerialize.Enqueue(Object)
90   Цикл с условием — while (ObjectsToSerialize.Dequeue(Object))
92     Объявляет — bool bAlreadyProcessed = false;
93     Вызывает SerializedObjects.Add(Object, &bAlreadyProcessed)
95     Если (!bAlreadyProcessed)
97       Ветка препроцессора — #ifdef DEBUG_ARCHIVE_OBJECT_CRC32
98         Вызывает UE_LOGF(LogArchiveObjectCrc32, Log, "- Serializing object: %ls with outer: %ls", *Object->GetName(), Object->GetOuter() ? *Object->GetOuter()->GetName() : TEXT("NULL"))
101       Записывает в ObjectBeingSerialized значение Object
102       Если (!CustomSerialize(Object))
104         Вызывает Object->Serialize(*this)
106       Записывает в ObjectBeingSerialized значение NULL
109       Записывает в CRC значение FCrc::MemCrc32(SerializedObjectData.GetData(), SerializedObjectData.Num(), CRC)
110       Ветка препроцессора — #ifdef DEBUG_ARCHIVE_OBJECT_CRC32
111         Вызывает UE_LOGF(LogArchiveObjectCrc32, Log, "=> object: '%ls', total size: %d bytes, checksum: 0x%08x", *GetPathNameSafe(Object), SerializedObjectData.Num(), CRC)
114       Вызывает MemoryWriter.Seek(0L)
115       Вызывает SerializedObjectData.Empty()
120   Вызывает SerializedObjects.Empty()
121   Записывает в RootObject значение NULL
124 Ветка препроцессора — #ifdef DEBUG_ARCHIVE_OBJECT_CRC32
125   Вызывает UE_LOGF(LogArchiveObjectCrc32, Log, "### Finished (%.02f ms), final checksum: 0x%08x", (FPlatformTime::Seconds() - StartTime) * 1000.0f, CRC)
127 Возвращает CRC
```

<a id="sym-1239787"></a>

## FArchiveObjectCrc32::Crc32

Source/Runtime/CoreUObject/Private/Serialization/ArchiveObjectCrc32.cpp, строка 130 · function

```
uint32 FArchiveObjectCrc32::Crc32(UObject * Object,uint32 CRC)
```

Возвращает результат Crc32 с аргументами Object, Object, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает Crc32(Object, Object, CRC)
```

<a id="sym-1239788"></a>

## FArchiveShowReferences::FArchiveShowReferences

Source/Runtime/CoreUObject/Private/Serialization/ArchiveShowReferences.cpp, строка 17 · function

```
FArchiveShowReferences::FArchiveShowReferences(FOutputDevice & inOutputAr,UObject * inOuter,UObject * inSource,TArray<UObject * > & inExclude)
```

AST · строки 17–54

```
18 Инициализирует — : SourceObject(inSource) , SourceOuter(inOuter) , OutputAr(inOutputAr) , Exclude(inExclude) , DidRef(false)
24 Записывает в ArIsObjectReferenceCollector значение true
31 Вызывает check(SourceObject)
32 Вызывает check(SourceObject->IsValidLowLevel())
35 Вызывает Found.AddUnique(SourceOuter)
38 Цикл — for ( UClass* ObjectClass = SourceObject->GetClass(); ObjectClass; ObjectClass = ObjectClass->GetSuperClass() )
40   Вызывает Found.AddUnique( ObjectClass )
44 Если ( UClass* SourceObjectClass = dynamic_cast<UClass*>(SourceObject) )
46   Цикл — for ( UClass* ParentClass = SourceObjectClass->GetSuperClass(); ParentClass; ParentClass = ParentClass->GetSuperClass() )
48     Вызывает Found.AddUnique( ParentClass )
53 Вызывает SourceObject->Serialize( *this )
```

<a id="sym-1239789"></a>

## FArchiveShowReferences::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveShowReferences.cpp, строка 56 · function

```
FArchive & FArchiveShowReferences::operator <<(UObject * & Obj)
```

Границы Ctags · строки 56–82

```
58 Если ( Obj && Obj->GetOuter() != SourceOuter )
60   Объявляет — int32 i;
61   Цикл — for( i=0; i<Exclude.Num(); i++ )
63     Если ( Exclude[i] == Obj->GetOuter() )
65       Выходит из ближайшего цикла или switch — break;
69   Если ( i==Exclude.Num() )
71     Если ( !DidRef )
73       Вызывает OutputAr.Logf( TEXT("   %s references:"), *Obj->GetFullName() )
76     Вызывает OutputAr.Logf( TEXT("      %s"), *Obj->GetFullName() )
78     Записывает в DidRef значение 1
81 Возвращает *this
```

<a id="sym-1239790"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogArchiveDiff,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1239791"></a>

## FDiffFormatHelper::FDiffFormatHelper

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 39 · function

```
FDiffFormatHelper::FDiffFormatHelper()
```

AST · строки 39–42

```
40 Инициализирует — : Indent(FCString::Spc(FOutputDeviceHelper::FormatLogLine(ELogVerbosity::Warning, LogArchiveDiff.GetCategoryName(), TEXT(""), GPrintLogTimes).Len())) , LineTerminator(TEXT("\n"))
42 Пустое тело функции.
```

<a id="sym-1239792"></a>

## FDiffFormatHelper::Get

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 43 · function

```
FDiffFormatHelper & FDiffFormatHelper::Get()
```

Границы Ctags · строки 43–47

```
45 Объявляет — static FDiffFormatHelper Instance;
46 Возвращает Instance
```

<a id="sym-1239793"></a>

## FIgnoreDiffManager::FIgnoreDiffManager

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 57 · prototype

```
FIgnoreDiffManager::FIgnoreDiffManager()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1239794"></a>

## FIgnoreDiffManager::Push

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 58 · function

```
void FIgnoreDiffManager::Push()
```

AST · строки 58–61

```
60 Операция — IgnoreCount++
```

<a id="sym-1239795"></a>

## FIgnoreDiffManager::Pop

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 62 · function

```
void FIgnoreDiffManager::Pop()
```

AST · строки 62–66

```
64 Операция — IgnoreCount--
65 Вызывает check(IgnoreCount >= 0)
```

<a id="sym-1239796"></a>

## FIgnoreDiffManager::ShouldIgnoreDiff

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 67 · function

```
bool FIgnoreDiffManager::ShouldIgnoreDiff() const
```

AST · строки 67–70

```
69 Возвращает !!IgnoreCount
```

<a id="sym-1239797"></a>

## FIgnoreDiffManager::PushDisabled

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 71 · function

```
void FIgnoreDiffManager::PushDisabled()
```

AST · строки 71–74

```
73 Операция — DisabledCount++
```

<a id="sym-1239798"></a>

## FIgnoreDiffManager::PopDisabled

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 75 · function

```
void FIgnoreDiffManager::PopDisabled()
```

AST · строки 75–79

```
77 Операция — DisabledCount--
78 Вызывает check(DisabledCount >= 0)
```

<a id="sym-1239799"></a>

## FIgnoreDiffManager::ShouldBypassDiff

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 80 · function

```
bool FIgnoreDiffManager::ShouldBypassDiff() const
```

AST · строки 80–83

```
82 Возвращает !!DisabledCount
```

<a id="sym-1239800"></a>

## FArchiveStackTraceIgnoreScope::FArchiveStackTraceIgnoreScope

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 90 · function

```
FArchiveStackTraceIgnoreScope::FArchiveStackTraceIgnoreScope(bool bInIgnore)
```

AST · строки 90–97

```
91 Инициализирует — : bIgnore(bInIgnore)
93 Если (bIgnore)
95   Вызывает GIgnoreDiffManager.Push()
```

<a id="sym-1239801"></a>

## FArchiveStackTraceIgnoreScope::~FArchiveStackTraceIgnoreScope

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 98 · function

```
FArchiveStackTraceIgnoreScope::~FArchiveStackTraceIgnoreScope()
```

AST · строки 98–104

```
100 Если (bIgnore)
102   Вызывает GIgnoreDiffManager.Pop()
```

<a id="sym-1239802"></a>

## FArchiveStackTraceDisabledScope::FArchiveStackTraceDisabledScope

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 106 · function

```
FArchiveStackTraceDisabledScope::FArchiveStackTraceDisabledScope()
```

Передаёт управление GIgnoreDiffManager.PushDisabled без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает GIgnoreDiffManager.PushDisabled()
```

<a id="sym-1239803"></a>

## FArchiveStackTraceDisabledScope::~FArchiveStackTraceDisabledScope

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 111 · function

```
FArchiveStackTraceDisabledScope::~FArchiveStackTraceDisabledScope()
```

Передаёт управление GIgnoreDiffManager.PopDisabled без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает GIgnoreDiffManager.PopDisabled()
```

<a id="sym-1239804"></a>

## UE::ArchiveStackTrace::LoadPackageIntoMemory

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 119 · function

```
bool UE::ArchiveStackTrace::LoadPackageIntoMemory(const TCHAR * InFilename,UE::ArchiveStackTrace::FPackageData & OutPackageData,TUniquePtr<uint8,FDeleteByFree> & OutLoadedBytes)
```

AST · строки 119–161

```
122 Объявляет — TUniquePtr<FArchive> UAssetFileArchive(IFileManager::Get().CreateFileReader(InFilename));
123 Если (!UAssetFileArchive || UAssetFileArchive->TotalSize() == 0)
126   Вызывает OutLoadedBytes.Reset()
127   Записывает в OutPackageData.Data значение nullptr
128   Записывает в OutPackageData.Size значение 0
129   Записывает в OutPackageData.HeaderSize значение 0
130   Записывает в OutPackageData.StartOffset значение 0
131   Возвращает false
133 Иначе
136   Объявляет — TUniquePtr<FArchive> ExpFileArchive = nullptr;
137   Записывает в OutPackageData.Size значение UAssetFileArchive->TotalSize()
139   Объявляет — FString UExpFilename = FPaths::ChangeExtension(InFilename, TEXT("uexp"));
140   Вызывает ExpFileArchive.Reset(IFileManager::Get().CreateFileReader(*UExpFilename))
141   Если (ExpFileArchive)
144     Записывает в OutPackageData.HeaderSize значение OutPackageData.Size
146     Обновляет OutPackageData.Size операцией += с ExpFileArchive->TotalSize()
149   Вызывает OutLoadedBytes.Reset(reinterpret_cast<uint8*>(FMemory::Malloc(OutPackageData.Size)))
150   Записывает в OutPackageData.Data значение OutLoadedBytes.Get()
151   Вызывает UAssetFileArchive->Serialize(OutPackageData.Data, UAssetFileArchive->TotalSize())
153   Если (ExpFileArchive)
156     Вызывает ExpFileArchive->Serialize(OutPackageData.Data + OutPackageData.HeaderSize, ExpFileArchive->TotalSize())
160 Возвращает true
```

<a id="sym-1239805"></a>

## UE::ArchiveStackTrace::ForceKillPackageAndLinker

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 163 · function

```
void UE::ArchiveStackTrace::ForceKillPackageAndLinker(FLinkerLoad * Linker)
```

AST · строки 163–173

```
165 Объявляет — UPackage* Package = Linker->LinkerRoot;
166 Вызывает Linker->Detach()
167 Вызывает FLinkerManager::Get().RemoveLinker(Linker)
168 Если (Package)
170   Вызывает Package->ClearPackageFlags(PKG_ContainsMapData | PKG_ContainsMap)
171   Вызывает Package->MarkAsGarbage()
```

<a id="sym-1239806"></a>

## UE::ArchiveStackTrace::ShouldIgnoreDiff

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 175 · function

```
bool UE::ArchiveStackTrace::ShouldIgnoreDiff()
```

Возвращает результат GIgnoreDiffManager.ShouldIgnoreDiff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает GIgnoreDiffManager.ShouldIgnoreDiff()
```

<a id="sym-1239807"></a>

## UE::ArchiveStackTrace::ShouldBypassDiff

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 179 · function

```
bool UE::ArchiveStackTrace::ShouldBypassDiff()
```

Возвращает результат GIgnoreDiffManager.ShouldBypassDiff без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает GIgnoreDiffManager.ShouldBypassDiff()
```

<a id="sym-1239808"></a>

## FArchiveStackTraceReader::FSerializeData::FSerializeData

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 186 · function

```
FArchiveStackTraceReader::FSerializeData::FSerializeData(int64 InOffset,int64 InSize,UObject * InObject,FProperty * InProperty)
```

Границы Ctags · строки 186–193

```
193 Пустое тело функции.
```

<a id="sym-1239809"></a>

## FArchiveStackTraceReader::FArchiveStackTraceReader

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 195 · function

```
FArchiveStackTraceReader::FArchiveStackTraceReader(const TCHAR * InFilename,const uint8 * InData,const int64 Num)
```

AST · строки 195–200

```
196 Инициализирует — : FLargeMemoryReader(InData, Num, ELargeMemoryReaderFlags::TakeOwnership, InFilename) , ThreadContext(FUObjectThreadContext::Get())
198 Пустое тело функции.
```

<a id="sym-1239810"></a>

## FArchiveStackTraceReader::Serialize

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 202 · function

```
void FArchiveStackTraceReader::Serialize(void * OutData,int64 Num)
```

AST · строки 202–224

```
204 Объявляет — bool bAddData = true;
205 Объявляет — FSerializeData NewData(Tell(), Num, ThreadContext.GetSerializeContext()->SerializedObject, GetSerializedProperty());
206 Если (SerializeTrace.Num())
208   Объявляет — FSerializeData& Last = SerializeTrace.Last();
209   Если (NewData.IsContiguousSerialization(Last))
211     Вызывает SerializeTrace.Add(NewData)
213   Иначе
215     Обновляет Last.Size операцией += с Num
216     Операция — Last.Count++
219 Иначе
221   Вызывает SerializeTrace.Add(NewData)
223 Вызывает FLargeMemoryReader::Serialize(OutData, Num)
```

<a id="sym-1239811"></a>

## FArchiveStackTraceReader::CreateFromFile

Source/Runtime/CoreUObject/Private/Serialization/ArchiveStackTrace.cpp, строка 226 · function

```
FArchiveStackTraceReader * FArchiveStackTraceReader::CreateFromFile(const TCHAR * InFilename)
```

AST · строки 226–236

```
228 Объявляет — FArchiveStackTraceReader* Reader = nullptr;
229 Объявляет — TUniquePtr<uint8, UE::ArchiveStackTrace::FDeleteByFree> PackageBytes;
230 Объявляет — UE::ArchiveStackTrace::FPackageData PackageData;
231 Если (UE::ArchiveStackTrace::LoadPackageIntoMemory(InFilename, PackageData, PackageBytes))
233   Записывает в Reader значение new FArchiveStackTraceReader(InFilename, PackageBytes.Release(), PackageData.Size)
235 Возвращает Reader
```

<a id="sym-1239812"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogArchiveUObject,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1239813"></a>

## FArchiveUObject::SerializeLazyObjectPtr

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 26 · function

```
FArchive & FArchiveUObject::SerializeLazyObjectPtr(FArchive & Ar,FLazyObjectPtr & Value)
```

Границы Ctags с фрагментами · строки 26–62

```
33 Если (!Ar.IsObjectReferenceCollector() || Ar.IsModifyingWeakAndStrongReferences())
35   Ветка препроцессора — #if WITH_EDITORONLY_DATA
38     Если (Ar.IsTransacting())
40       Если (Ar.IsLoading())
43         Вызывает Value.Reset()
45       Операция — Ar << Value.GetUniqueID()
47     Фрагмент с неоднозначным синтаксисом — else
50   Объявляет — UObject* Object = Value.Get();
52   Операция — Ar << Object
54   Если (Ar.IsLoading() || (Object && Ar.IsModifyingWeakAndStrongReferences()))
56     Записывает в Value значение Object
61 Возвращает Ar
```

<a id="sym-1239814"></a>

## FArchiveUObject::SerializeObjectPtr

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 64 · function

```
FArchive & FArchiveUObject::SerializeObjectPtr(FArchive & Ar,FObjectPtr & Value)
```

Границы Ctags · строки 64–94

```
66 Если (Ar.IsCountingMemory() && !(Ar.IsLoading() || Ar.IsSaving()) && !Value.IsResolved())
68   Возвращает Ar
82 Объявляет — UObject* const DummyValue = (UObject* const)0xFFFF'FEFB'F123'4567;
83 Объявляет — UObject* Object = DummyValue;
84 Если (!Ar.IsLoading())
86   Записывает в Object значение Value.Get()
88 Операция — Ar << Object
89 Если ((Ar.IsLoading() || Ar.IsModifyingWeakAndStrongReferences()) && (Object != DummyValue))
91   Записывает в Value значение Object
93 Возвращает Ar
```

<a id="sym-1239815"></a>

## FArchiveUObject::SerializeSoftObjectPtr

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 96 · function

```
FArchive & FArchiveUObject::SerializeSoftObjectPtr(FArchive & Ar,FSoftObjectPtr & Value)
```

Границы Ctags · строки 96–125

```
98 Если (Ar.IsSaving() || Ar.IsLoading())
100   Если (Ar.IsLoading())
103     Вызывает Value.ResetWeakPtr()
105   Операция — Ar << Value.GetUniqueID()
107 Иначе
107   Если (!Ar.IsObjectReferenceCollector() || Ar.IsModifyingWeakAndStrongReferences())
110     Объявляет — UObject* Object = Value.Get();
112     Операция — Ar << Object
114     Если (Ar.IsLoading() || (Object && Ar.IsModifyingWeakAndStrongReferences()))
116       Ветка препроцессора — #if WITH_EDITOR
117         Записывает в Value значение FEditorPathHelper::GetEditorPath(Object)
118         Ветка препроцессора — #else
119           Записывает в Value значение Object
124 Возвращает Ar
```

<a id="sym-1239816"></a>

## FArchiveUObject::SerializeSoftObjectPath

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 127 · function

```
FArchive & FArchiveUObject::SerializeSoftObjectPath(FArchive & Ar,FSoftObjectPath & Value)
```

Границы Ctags · строки 127–131

```
129 Вызывает Value.SerializePath(Ar)
130 Возвращает Ar
```

<a id="sym-1239817"></a>

## FArchiveUObject::SerializeWeakObjectPtr

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 133 · function

```
FArchive & FArchiveUObject::SerializeWeakObjectPtr(FArchive & Ar,FWeakObjectPtr & Value)
```

Границы Ctags · строки 133–155

```
141 Если (!Ar.IsObjectReferenceCollector() || Ar.IsModifyingWeakAndStrongReferences())
143   Объявляет — UObject* Object = Value.Get(true);
145   Операция — Ar << Object
148   Если (Ar.IsLoading() || (Ar.IsModifyingWeakAndStrongReferences() && !Ar.IsSaving()))
150     Записывает в Value значение Object
154 Возвращает Ar
```

<a id="sym-1239818"></a>

## FObjectAndNameAsStringProxyArchive::FObjectAndNameAsStringProxyArchive

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 161 · function

```
FObjectAndNameAsStringProxyArchive::FObjectAndNameAsStringProxyArchive(FArchive & InInnerArchive,bool bInLoadIfFindFails)
```

AST · строки 161–165

```
162 Инициализирует — : FNameAsStringProxyArchive(InInnerArchive) , bLoadIfFindFails(bInLoadIfFindFails)
164 Пустое тело функции.
```

<a id="sym-1239819"></a>

## FObjectAndNameAsStringProxyArchive::~FObjectAndNameAsStringProxyArchive

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 167 · prototype

```
FObjectAndNameAsStringProxyArchive::~FObjectAndNameAsStringProxyArchive()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1239820"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 172 · function

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(UObject * & Obj)
```

Границы Ctags · строки 172–260

```
174 Если (IsLoading())
177   Объявляет — FString LoadedString;
178   Операция — InnerArchive << LoadedString
181   Если (LoadedString.IsEmpty())
183     Записывает в Obj значение nullptr
184     Возвращает *this
188   Записывает в Obj значение FindObject<UObject>(nullptr, *LoadedString, EFindObjectFlags::None)
190   Если (!Obj && bLoadIfFindFails)
192     Записывает в Obj значение LoadObject<UObject>(nullptr, *LoadedString)
196   Если (!Obj && bResolveCoreRedirects)
198     Объявляет — const FCoreRedirectObjectName OldRedirectObjectName(LoadedString);
201     Объявляет — const bool bIsNative = FPackageName::IsScriptPackage(LoadedString);
202     Объявляет — const FCoreRedirectObjectName NewRedirectObjectName = FCoreRedirects::GetRedirectedName( bIsNative ? ECoreRedirectFlags::Type_AllMask : ECoreRedirectFlags::Type_Object, OldRedirectObjectName );
207     Если (NewRedirectObjectName != OldRedirectObjectName)
210       Записывает в LoadedString значение NewRedirectObjectName.ToString()
211       Записывает в Obj значение FindObject<UObject>(nullptr, *LoadedString, EFindObjectFlags::None)
214       Если (!Obj && bLoadIfFindFails)
216         Записывает в Obj значение LoadObject<UObject>(nullptr, *LoadedString)
221   Если (bResolveRedirectors && Obj && Obj->IsA(UObjectRedirector::StaticClass()))
223     Объявляет — int32 Count = 0;
224     Объявляет — constexpr int32 MaxCountBeforeUseSet = 5;
225     Цикл с условием — while (Obj && Obj->IsA(UObjectRedirector::StaticClass()) && ++Count <= MaxCountBeforeUseSet)
227       Записывает в Obj значение static_cast<UObjectRedirector*>(Obj)->DestinationObject
229     Если (Obj && Obj->IsA(UObjectRedirector::StaticClass()))
231       Объявляет — TSet<UObject*> Seen;
232       Вызывает Seen.Add(Obj)
233       Цикл с условием — while (Obj && Obj->IsA(UObjectRedirector::StaticClass()))
235         Записывает в Obj значение static_cast<UObjectRedirector*>(Obj)->DestinationObject
236         Объявляет — bool bExists;
237         Вызывает Seen.Add(Obj, &bExists)
238         Если (bExists)
241           Записывает в Obj значение nullptr
247 Иначе
247   Если (Obj)
250     Объявляет — FString SavedString(Obj->GetPathName());
251     Операция — InnerArchive << SavedString
253   Иначе
256     Объявляет — FString EmptyString;
257     Операция — InnerArchive << EmptyString
259 Возвращает *this
```

<a id="sym-1239821"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 262 · function

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(FWeakObjectPtr & Obj)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 262–265

```
264 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Obj)
```

<a id="sym-1239822"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 267 · function

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 267–276

```
269 Если (IsLoading())
272   Вызывает Value.ResetWeakPtr()
274 Операция — *this << Value.GetUniqueID()
275 Возвращает *this
```

<a id="sym-1239823"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 278 · function

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 278–282

```
280 Вызывает Value.SerializePath(*this)
281 Возвращает *this
```

<a id="sym-1239824"></a>

## FObjectAndNameAsStringProxyArchive::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 284 · function

```
FArchive & FObjectAndNameAsStringProxyArchive::operator <<(FObjectPtr & Obj)
```

Возвращает результат FArchiveUObject::SerializeObjectPtr с аргументами *this, Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 284–287

```
286 Возвращает FArchiveUObject::SerializeObjectPtr(*this, Obj)
```

<a id="sym-1239825"></a>

## FSerializedPropertyScope::PushProperty

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 289 · function

```
void FSerializedPropertyScope::PushProperty()
```

AST · строки 289–295

```
291 Если (Property)
293   Вызывает Ar.PushSerializedProperty(Property, Property->IsEditorOnlyProperty())
```

<a id="sym-1239826"></a>

## FSerializedPropertyScope::PopProperty

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 297 · function

```
void FSerializedPropertyScope::PopProperty()
```

AST · строки 297–303

```
299 Если (Property)
301   Вызывает Ar.PopSerializedProperty(Property, Property->IsEditorOnlyProperty())
```

<a id="sym-1239827"></a>

## FArchiveReplaceObjectRefBase::GetReplacedReferences

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 305 · function

```
const TMap<UObject *,TArray<FProperty * >> & FArchiveReplaceObjectRefBase::GetReplacedReferences() const
```

Границы Ctags · строки 305–309

```
307 Вызывает ensure(bTrackReplacedReferences)
308 Возвращает ReplacedReferences
```

<a id="sym-1239828"></a>

## FArchiveReplaceObjectRefBase::SerializeObject

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 311 · function

```
void FArchiveReplaceObjectRefBase::SerializeObject(UObject * ObjectToSerialize)
```

AST · строки 311–391

```
314 Объявляет — class FReplaceObjectRefCollector : public FReferenceCollector { FArchive& Ar; bool bAllowReferenceElimination; public: FReplaceObjectRefCollector(FArchive& InAr) : Ar(InAr) , bAllowReferenceElimination(true) { } virtual bool IsIgnoringArchetypeRef() const override { return Ar.IsIgnoringArchetypeRef(); } virtual bool IsIgnoringTransient() const override { return false; } virtual void AllowEliminatingReferences(bool bAllow) override { bAllowReferenceElimination = bAllow; } virtual void HandleObjectReference(UObject*& InObject, const UObject* InReferencingObject, const FProperty* InReferencingProperty) override { if (bAllowReferenceElimination) { FProperty* NewSerializedProperty = const_cast<FProperty*>(InReferencingProperty); FSerializedPropertyScope SerializedPropertyScope(Ar, NewSerializedProperty ? NewSerializedProperty : Ar.GetSerializedProperty()); Ar << InObject; } } #if WITH_VERSE_VM || defined(__INTELLISENSE__) virtual void HandleVCellReference(Verse::VCell* InCell, const UObject* InReferencingObject, const FProperty* InReferencingProperty) override { if (bAllowReferenceElimination) { FProperty* NewSerializedProperty = const_cast<FProperty*>(InReferencingProperty); FSerializedPropertyScope SerializedPropertyScope(Ar, NewSerializedProperty ? NewSerializedProperty : Ar.GetSerializedProperty()); Ar << InCell; } } #endif } ReplaceRefCollector(*this);
362 Объявляет — UClass* ObjectClass = ObjectToSerialize->GetClass();
363 Если (ObjectToSerialize->HasAnyFlags(RF_ClassDefaultObject))
365   Вызывает StartSerializingDefaults()
366   Если (!WantBinaryPropertySerialization() && (IsLoading() || IsSaving()))
368     Вызывает ObjectClass->SerializeTaggedProperties(*this, (uint8*)ObjectToSerialize, ObjectClass, nullptr)
370   Иначе
372     Вызывает ObjectClass->SerializeBin(*this, ObjectToSerialize)
374   Вызывает StopSerializingDefaults()
376 Иначе
378   Вызывает ObjectToSerialize->Serialize(*this)
380 Вызывает ObjectClass->CallAddReferencedObjects(ObjectToSerialize, ReplaceRefCollector)
382 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
383   Объявляет — Verse::FRunningContext Context = Verse::FRunningContextPromise{};
384   Цикл — for (int32 CellIter = 0; CellIter < PendingSerializationCells.Num(); CellIter++)
386     Вызывает AutoRTFM::UnreachableIfClosed("VerseVM does not support serialization in the closed")
387     Вызывает PendingSerializationCells[CellIter]->Serialize(Context, *this)
389   Вызывает PendingSerializationCells.Reset()
```

<a id="sym-1239829"></a>

## FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::FReplaceObjectRefCollector

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 319 · function

```
FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::FReplaceObjectRefCollector(FArchive & InAr)
```

AST · строки 319–323

```
320 Инициализирует — : Ar(InAr) , bAllowReferenceElimination(true)
322 Пустое тело функции.
```

<a id="sym-1239830"></a>

## FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 324 · function

```
bool FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::IsIgnoringArchetypeRef() const
```

Возвращает результат Ar.IsIgnoringArchetypeRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает Ar.IsIgnoringArchetypeRef()
```

<a id="sym-1239831"></a>

## FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 328 · function

```
bool FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 328–331

```
330 Возвращает false
```

<a id="sym-1239832"></a>

## FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::AllowEliminatingReferences

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 332 · function

```
void FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::AllowEliminatingReferences(bool bAllow)
```

Выполняет присваивание bAllowReferenceElimination из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 332–335

```
334 Записывает в bAllowReferenceElimination значение bAllow
```

<a id="sym-1239833"></a>

## FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::HandleObjectReference

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 336 · function

```
void FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 336–344

```
338 Если (bAllowReferenceElimination)
340   Объявляет — FProperty* NewSerializedProperty = const_cast<FProperty*>(InReferencingProperty);
341   Объявляет — FSerializedPropertyScope SerializedPropertyScope(Ar, NewSerializedProperty ? NewSerializedProperty : Ar.GetSerializedProperty());
342   Операция — Ar << InObject
```

<a id="sym-1239834"></a>

## FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::HandleVCellReference

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObject.cpp, строка 346 · function

```
void FArchiveReplaceObjectRefBase::SerializeObject::FReplaceObjectRefCollector::HandleVCellReference(Verse::VCell * InCell,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 346–354

```
348 Если (bAllowReferenceElimination)
350   Объявляет — FProperty* NewSerializedProperty = const_cast<FProperty*>(InReferencingProperty);
351   Объявляет — FSerializedPropertyScope SerializedPropertyScope(Ar, NewSerializedProperty ? NewSerializedProperty : Ar.GetSerializedProperty());
352   Операция — Ar << InCell
```

<a id="sym-1239835"></a>

## FArchiveUObjectFromStructuredArchiveImpl::FArchiveUObjectFromStructuredArchiveImpl

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObjectFromStructuredArchive.cpp, строка 9 · function

```
FArchiveUObjectFromStructuredArchiveImpl::FArchiveUObjectFromStructuredArchiveImpl(FStructuredArchive::FSlot Slot)
```

AST · строки 9–12

```
10 Инициализирует — : Super(Slot)
11 Пустое тело функции.
```

<a id="sym-1239836"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObjectFromStructuredArchive.cpp, строка 14 · function

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 14–42

```
16 Вызывает OpenArchive()
18 Если (InnerArchive.IsTextFormat())
20   Если (IsLoading())
22     Объявляет — int32 ObjectIdx = 0;
23     Вызывает Serialize(&ObjectIdx, sizeof(ObjectIdx))
24     Записывает в Value значение LazyObjectPtrs[ObjectIdx]
26   Иначе
28     Объявляет — int32* IdxPtr = LazyObjectPtrToIndex.Find(Value);
29     Если (IdxPtr == nullptr)
31       Записывает в IdxPtr значение &(LazyObjectPtrToIndex.Add(Value))
32       Записывает в *IdxPtr значение LazyObjectPtrs.Add(Value)
34     Вызывает Serialize(IdxPtr, sizeof(*IdxPtr))
37 Иначе
39   Операция — InnerArchive << Value
41 Возвращает *this
```

<a id="sym-1239837"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObjectFromStructuredArchive.cpp, строка 44 · function

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 44–72

```
46 Вызывает OpenArchive()
48 Если (InnerArchive.IsTextFormat())
50   Если (IsLoading())
52     Объявляет — int32 ObjectIdx = 0;
53     Вызывает Serialize(&ObjectIdx, sizeof(ObjectIdx))
54     Записывает в Value значение SoftObjectPtrs[ObjectIdx]
56   Иначе
58     Объявляет — int32* IdxPtr = SoftObjectPtrToIndex.Find(Value);
59     Если (IdxPtr == nullptr)
61       Записывает в IdxPtr значение &(SoftObjectPtrToIndex.Add(Value))
62       Записывает в *IdxPtr значение SoftObjectPtrs.Add(Value)
64     Вызывает Serialize(IdxPtr, sizeof(*IdxPtr))
67 Иначе
69   Операция — InnerArchive << Value
71 Возвращает *this
```

<a id="sym-1239838"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObjectFromStructuredArchive.cpp, строка 74 · function

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 74–119

```
76 Вызывает OpenArchive()
78 Если (InnerArchive.IsTextFormat())
80   Если (IsLoading())
82     Объявляет — int32 ObjectIdx = 0;
83     Вызывает Serialize(&ObjectIdx, sizeof(ObjectIdx))
84     Записывает в Value значение SoftObjectPaths[ObjectIdx]
86   Иначе
88     Объявляет — int32* IdxPtr = SoftObjectPathToIndex.Find(Value);
89     Если (IdxPtr == nullptr)
91       Записывает в IdxPtr значение &(SoftObjectPathToIndex.Add(Value))
92       Записывает в *IdxPtr значение SoftObjectPaths.Add(Value)
95     Ветка препроцессора — #if 1
99       Объявляет — FName PackageName, PropertyName;
100       Объявляет — ESoftObjectPathCollectType CollectType = ESoftObjectPathCollectType::AlwaysCollect;
101       Объявляет — ESoftObjectPathSerializeType SerializeType = ESoftObjectPathSerializeType::AlwaysSerialize;
102       Объявляет — FSoftObjectPathThreadContext& ThreadContext = FSoftObjectPathThreadContext::Get();
103       Вызывает ThreadContext.GetSerializationOptions(PackageName, PropertyName, CollectType, SerializeType, this)
105       Если (SerializeType == ESoftObjectPathSerializeType::AlwaysSerialize)
107         Вызывает Serialize(IdxPtr, sizeof(*IdxPtr))
109       Ветка препроцессора — #else
110         Вызывает Serialize(IdxPtr, sizeof(*IdxPtr))
114 Иначе
116   Операция — InnerArchive << Value
118 Возвращает *this
```

<a id="sym-1239839"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObjectFromStructuredArchive.cpp, строка 121 · function

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 121–149

```
123 Вызывает OpenArchive()
125 Если (InnerArchive.IsTextFormat())
127   Если (IsLoading())
129     Объявляет — int32 ObjectIdx = 0;
130     Вызывает Serialize(&ObjectIdx, sizeof(ObjectIdx))
131     Записывает в Value значение WeakObjectPtrs[ObjectIdx]
133   Иначе
135     Объявляет — int32* IdxPtr = WeakObjectPtrToIndex.Find(Value);
136     Если (IdxPtr == nullptr)
138       Записывает в IdxPtr значение &(WeakObjectPtrToIndex.Add(Value))
139       Записывает в *IdxPtr значение WeakObjectPtrs.Add(Value)
141     Вызывает Serialize(IdxPtr, sizeof(*IdxPtr))
144 Иначе
146   Операция — InnerArchive << Value
148 Возвращает *this
```

<a id="sym-1239840"></a>

## FArchiveUObjectFromStructuredArchiveImpl::operator <<

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObjectFromStructuredArchive.cpp, строка 151 · function

```
FArchive & FArchiveUObjectFromStructuredArchiveImpl::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 151–166

```
153 Вызывает OpenArchive()
155 Если (InnerArchive.IsTextFormat())
157   Объявляет — UObject* Obj = Value.Get();
158   Операция — *this << Obj
159   Записывает в Value значение Obj
161 Иначе
163   Операция — InnerArchive << Value
165 Возвращает *this
```

<a id="sym-1239841"></a>

## FArchiveUObjectFromStructuredArchiveImpl::PushFileRegionType

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObjectFromStructuredArchive.cpp, строка 168 · function

```
void FArchiveUObjectFromStructuredArchiveImpl::PushFileRegionType(EFileRegionType Type)
```

AST · строки 168–175

```
170 Вызывает check(CurrentFileRegionType == EFileRegionType::None)
171 Вызывает check(Type != EFileRegionType::None)
173 Записывает в CurrentFileRegionType значение Type
174 Записывает в FileRegionStart значение Tell()
```

<a id="sym-1239842"></a>

## FArchiveUObjectFromStructuredArchiveImpl::PopFileRegionType

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObjectFromStructuredArchive.cpp, строка 177 · function

```
void FArchiveUObjectFromStructuredArchiveImpl::PopFileRegionType()
```

AST · строки 177–194

```
179 Вызывает check(CurrentFileRegionType != EFileRegionType::None)
181 Если (IsCooking() && CookingTarget()->SupportsFeature(ETargetPlatformFeatures::CookFileRegionMetadata))
183   Объявляет — FLinkerSave* LinkerSave = Cast<FLinkerSave>(GetLinker());
184   Вызывает check(LinkerSave)
186   Объявляет — int64 Length = Tell() - FileRegionStart;
187   Если (Length > 0)
189     Вызывает LinkerSave->FileRegions.Add(FFileRegion(FileRegionStart, Length, CurrentFileRegionType))
193 Записывает в CurrentFileRegionType значение EFileRegionType::None
```

<a id="sym-1239843"></a>

## FArchiveUObjectFromStructuredArchiveImpl::Finalize

Source/Runtime/CoreUObject/Private/Serialization/ArchiveUObjectFromStructuredArchive.cpp, строка 196 · function

```
bool FArchiveUObjectFromStructuredArchiveImpl::Finalize(FStructuredArchive::FRecord Record)
```

AST · строки 196–228

```
198 Вызывает check(CurrentFileRegionType == EFileRegionType::None)
200 Объявляет — bool bShouldSerialize = Super::Finalize(Record);
201 Если (bShouldSerialize)
203   Объявляет — TOptional<FStructuredArchive::FSlot> LazyObjectPtrsSlot = Record.TryEnterField(TEXT("LazyObjectPtrs"), LazyObjectPtrs.Num() > 0);
204   Если (LazyObjectPtrsSlot.IsSet())
206     Операция — LazyObjectPtrsSlot.GetValue() << LazyObjectPtrs
209   Объявляет — TOptional<FStructuredArchive::FSlot> SoftObjectPtrsSlot = Record.TryEnterField(TEXT("SoftObjectPtrs"), SoftObjectPtrs.Num() > 0);
210   Если (SoftObjectPtrsSlot.IsSet())
212     Операция — SoftObjectPtrsSlot.GetValue() << SoftObjectPtrs
215   Объявляет — TOptional<FStructuredArchive::FSlot> SoftObjectPathsSlot = Record.TryEnterField(TEXT("SoftObjectPaths"), SoftObjectPaths.Num() > 0);
216   Если (SoftObjectPathsSlot.IsSet())
218     Операция — SoftObjectPathsSlot.GetValue() << SoftObjectPaths
221   Объявляет — TOptional<FStructuredArchive::FSlot> WeakObjectPtrsSlot = Record.TryEnterField(TEXT("WeakObjectPtrs"), WeakObjectPtrs.Num() > 0);
222   Если (WeakObjectPtrsSlot.IsSet())
224     Операция — WeakObjectPtrsSlot.GetValue() << WeakObjectPtrs
227 Возвращает bShouldSerialize
```

<a id="sym-1239844"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 65 · prototype

```
DEFINE_LOG_CATEGORY(LogLoadingDev)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1239845"></a>

## LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 101 · prototype

```
LLM_DEFINE_TAG(UObject_FAsyncPackage)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1239846"></a>

## StaticGetNativeClassName

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 105 · function

```
FName StaticGetNativeClassName(UClass * InClass)
```

AST · строки 105–113

```
107 Цикл с условием — while(InClass && !InClass->HasAnyClassFlags(CLASS_Native))
109   Записывает в InClass значение InClass->GetSuperClass()
112 Возвращает InClass ? InClass->GetFName() : NAME_None
```

<a id="sym-1239847"></a>

## IsGarbageCollectionLocked

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 116 · prototype

```
bool IsGarbageCollectionLocked()
```

Комментарий исходника

```
Returns true if we're inside a FGCScopeGuard
```

<a id="sym-1239848"></a>

## GetAsyncIOPriority

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 193 · function

```
EAsyncIOPriorityAndFlags GetAsyncIOPriority()
```

AST · строки 193–198

```
195 Вызывает check(GAsyncLoadingPrecachePriority >= AIOP_MIN && GAsyncLoadingPrecachePriority <= AIOP_MAX)
196 Объявляет — EAsyncIOPriorityAndFlags Priority = (EAsyncIOPriorityAndFlags)FMath::Clamp(GAsyncLoadingPrecachePriority, (int32)AIOP_MIN, (int32)AIOP_MAX);
197 Возвращает Priority
```

<a id="sym-1239849"></a>

## GetAsyncIOPrecachePriorityAndFlags

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 200 · function

```
EAsyncIOPriorityAndFlags GetAsyncIOPrecachePriorityAndFlags()
```

AST · строки 200–203

```
202 Возвращает GetAsyncIOPriority() | AIOP_FLAG_PRECACHE
```

<a id="sym-1239850"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 205 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAsyncArchive,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1239851"></a>

## FAsyncArchive::LogItem

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 215 · function

```
void FAsyncArchive::LogItem(const TCHAR * Item,int64 Offset,int64 Size,double StartTime)
```

AST с фрагментами · строки 215–248

```
217 Фрагмент с неоднозначным синтаксисом — if (UE_LOG_ACTIVE(LogAsyncArchive, Verbose)
218 Ветка препроцессора — #if defined(ASYNC_WATCH_FILE)
219   Фрагмент с неоднозначным синтаксисом — || PackagePath.GetLocalFullPath().Contains(TEXT(ASYNC_WATCH_FILE)) #endif )
223   Объявляет — FString FileName = PackagePath.GetLocalFullPath();
225   Объявляет — static double GlobalStartTime(FPlatformTime::Seconds());
226   Объявляет — double Now(FPlatformTime::Seconds());
228   Объявляет — float ThisTime = (StartTime != 0.0) ? float(1000.0 * (Now - StartTime)) : 0.0f;
230   Если (!UE_LOG_ACTIVE(LogAsyncArchive, VeryVerbose) && ThisTime < 1.0f #if defined(ASYNC_WATCH_FILE) && !FileName.Contains(TEXT(ASYNC_WATCH_FILE)) #endif )
236     Завершает вызов без значения
239   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%32s%3s    %12lld %12lld    %6.2fms    (+%9.2fms)      %s\r\n"), Item, (ThisTime > 1.0f) ? TEXT("***") : TEXT(""), Offset, ((Size == MAX_int64) ? TotalSize() : Offset + Size), ThisTime, float(1000.0 * (Now - GlobalStartTime)), *FileName)
```

<a id="sym-1239852"></a>

## FMaxPackageSummarySize::Init

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 252 · function

```
void FMaxPackageSummarySize::Init()
```

AST · строки 252–270

```
256 Ветка препроцессора — #if WITH_EDITORONLY_DATA
257   Объявляет — const int32 MinimumPackageSummarySize = 1024;
258   Вызывает check(GConfig || IsEngineExitRequested())
259   Записывает в Value значение 16384
260   Если (GConfig)
262     Вызывает GConfig->GetInt(TEXT("/Script/Engine.StreamingSettings"), TEXT("s.MaxPackageSummarySize"), Value, GEngineIni)
263     Если (Value <= MinimumPackageSummarySize)
265       Вызывает UE_LOGF(LogStreaming, Warning, "Invalid minimum package file summary size (s.MaxPackageSummarySize=%d), %d is min.", Value, MinimumPackageSummarySize)
266       Записывает в Value значение MinimumPackageSummarySize
```

<a id="sym-1239853"></a>

## FAsyncArchiveMemTracker::Allocate

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 282 · function

```
void FAsyncArchiveMemTracker::Allocate(const FString & Filename,int64 Mem)
```

AST · строки 282–287

```
284 Объявляет — FScopeLock AllocatedMemLock(&AllocatedMemCritical);
285 Объявляет — int64& AllocatedMemAmount = AllocatedMem.FindOrAdd(Filename);
286 Обновляет AllocatedMemAmount операцией += с Mem
```

<a id="sym-1239854"></a>

## FAsyncArchiveMemTracker::Deallocate

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 289 · function

```
void FAsyncArchiveMemTracker::Deallocate(const FString & Filename,int64 Mem)
```

AST · строки 289–299

```
291 Объявляет — FScopeLock AllocatedMemLock(&AllocatedMemCritical);
292 Объявляет — int64& AllocatedMemAmount = AllocatedMem.FindOrAdd(Filename);
293 Обновляет AllocatedMemAmount операцией -= с Mem
294 Вызывает check(AllocatedMemAmount >= 0)
295 Если (AllocatedMemAmount == 0)
297   Вызывает AllocatedMem.Remove(Filename)
```

<a id="sym-1239855"></a>

## FAsyncArchiveMemTracker::Dump

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 301 · function

```
void FAsyncArchiveMemTracker::Dump()
```

AST · строки 301–310

```
303 Объявляет — FScopeLock AllocatedMemLock(&AllocatedMemCritical);
305 Вызывает UE_LOGF(LogStreaming, Display, "Dumping FAsyncArchie allocated memory (%d)", AllocatedMem.Num())
306 Перебор — for (TPair<FString, int64>& ArchiveMem : AllocatedMem)
308   Вызывает UE_LOGF(LogStreaming, Display, "  %ls %lldb", *ArchiveMem.Key, ArchiveMem.Value)
```

<a id="sym-1239856"></a>

## DumpAsyncArchiveMem

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 313 · function

```
void DumpAsyncArchiveMem(const TArray<FString> & Args)
```

Передаёт управление GAsyncArchiveMemTracker.Dump без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает GAsyncArchiveMemTracker.Dump()
```

<a id="sym-1239857"></a>

## FAsyncArchive::FAsyncArchive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 327 · function

```
FAsyncArchive::FAsyncArchive(const FPackagePath & InPackagePath,FLinkerLoad * InOwner,TFunction<void ()> && InSummaryReadyCallback)
```

AST · строки 327–376

```
328 Инициализирует — : Handle(nullptr) , SizeRequestPtr(nullptr) , EditorPrecacheRequestPtr(nullptr) , SummaryRequestPtr(nullptr) , SummaryPrecacheRequestPtr(nullptr) , ReadRequestPtr(nullptr) , CanceledReadRequestPtr(nullptr) , PrecacheBuffer(nullptr) , FileSize(-1) , CurrentPos(0) , PrecacheStartPos(0) , PrecacheEndPos(0) , ReadRequestOffset(0) , ReadRequestSize(0) , HeaderSize(0) , HeaderSizeWhenReadingExportsFromSplitFile(0) , LoadPhase(ELoadPhase::WaitingForSize) , LoadError(ELoadError::Unknown) , bCookedForEDLInEditor(false) , bNeedsEngineVersionChecks(true) , PackagePath(InPackagePath) , OpenTime(FPlatformTime::Seconds()) , SummaryReadTime(0.0) , ExportReadTime(0.0) , SummaryReadyCallback(Forward<TFunction<void()>>(InSummaryReadyCallback)) , OwnerLinker(InOwner)
356 Вызывает SetIsLoading(true)
358 Вызывает LogItem(TEXT("Open"))
359 Объявляет — FOpenAsyncPackageResult OpenResult = IPackageResourceManager::Get().OpenAsyncReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Header);
360 Записывает в Handle значение OpenResult.Handle.Release()
361 Вызывает check(Handle)
362 Если (OpenResult.Format != EPackageFormat::Binary)
364   Вызывает SetError()
365   Записывает в LoadError значение ELoadError::UnsupportedFormat
367 Записывает в bNeedsEngineVersionChecks значение OpenResult.bNeedsEngineVersionChecks
369 Записывает в ReadCallbackFunction значение [this](bool bWasCancelled, IAsyncReadRequest* Request) { ReadCallback(bWasCancelled, Request); }
374 Записывает в SizeRequestPtr значение Handle->SizeRequest(&ReadCallbackFunction)
```

<a id="sym-1239858"></a>

## FAsyncArchive::FAsyncArchive::__anon8b2e01600102

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 370 · function

```
FAsyncArchive::FAsyncArchive::__anon8b2e01600102(bool bWasCancelled, IAsyncReadRequest* Request)
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [this]
371 Вызывает ReadCallback(bWasCancelled, Request)
```

<a id="sym-1239859"></a>

## FAsyncArchive::~FAsyncArchive

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 378 · function

```
FAsyncArchive::~FAsyncArchive()
```

AST · строки 378–391

```
380 Вызывает UE_CLOGF(OwnerLinker && !(OwnerLinker->GetLoader_Unsafe() == this && OwnerLinker->IsDestroyingLoader()), LogStreaming, Fatal, "Destroying FAsyncArchive %ls that belongs to linker %ls outside of the linker's DestroyLoader code!", *GetArchiveName(), *OwnerLinker->GetArchiveName())
384 Вызывает FlushCache()
385 Если (Handle)
387   Операция — delete Handle
388   Записывает в Handle значение nullptr
390 Вызывает LogItem(TEXT("~FAsyncArchive"), 0, 0)
```

<a id="sym-1239860"></a>

## FAsyncArchive::ReadCallback

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 393 · function

```
void FAsyncArchive::ReadCallback(bool bWasCancelled,IAsyncReadRequest * Request)
```

AST · строки 393–475

```
395 Если (bWasCancelled || IsError())
397   Если (!IsError())
399     Записывает в LoadError значение ELoadError::Cancelled
401   Вызывает SetError()
402   Завершает вызов без значения
404 Если (LoadPhase == ELoadPhase::WaitingForSize)
406   Записывает в LoadPhase значение ELoadPhase::WaitingForSummary
407   Записывает в FileSize значение Request->GetSizeResults()
408   Если (FileSize < 32)
410     Вызывает SetError()
411     Записывает в LoadError значение FileSize > 0 ? ELoadError::CorruptData : ELoadError::FileDoesNotExist
413   Иначе
415     Объявляет — int64 Size = FMath::Min<int64>(FMaxPackageSummarySize::Value, FileSize);
416     Вызывает LogItem(TEXT("Starting Summary"), 0, Size)
417     Записывает в SummaryRequestPtr значение Handle->ReadRequest(0, Size, GetAsyncIOPriority(), &ReadCallbackFunction)
419     Записывает в SummaryPrecacheRequestPtr значение Handle->ReadRequest(0, Size, GetAsyncIOPrecachePriorityAndFlags() )
420     Ветка препроцессора — #if WITH_EDITOR
421       Если (FileSize > Size && GEditorLoadPrecacheSizeKB > 0)
423         Объявляет — const int64 MaxEditorPrecacheSize = int64(GEditorLoadPrecacheSizeKB) * 1024;
424         Записывает в EditorPrecacheRequestPtr значение Handle->ReadRequest(Size, FMath::Min<int64>(FileSize - Size, MaxEditorPrecacheSize), GetAsyncIOPrecachePriorityAndFlags())
429 Иначе
429   Если (LoadPhase == ELoadPhase::WaitingForSummary)
431     Объявляет — uint8* Mem = Request->GetReadResults();
432     Если (!Mem)
434       Вызывает SetError()
435       Записывает в LoadError значение ELoadError::CorruptData
436       Вызывает FPlatformMisc::MemoryBarrier()
437       Записывает в LoadPhase значение ELoadPhase::WaitingForHeader
439     Иначе
441       Объявляет — FBufferReader Ar(Mem, FMath::Min<int64>(FMaxPackageSummarySize::Value, FileSize),/*bInFreeOnClose=*/ false, /*bIsPersistent=*/ true);
442       Объявляет — FPackageFileSummary Sum;
443       Операция — Ar << Sum
444       Если (Ar.IsError() || Sum.TotalHeaderSize > FileSize || Sum.IsFileVersionTooOld() || (IsEnforcePackageCompatibleVersionCheck() && Sum.IsFileVersionTooNew()))
447         Вызывает SetError()
448         Записывает в LoadError значение ELoadError::CorruptData
450       Иначе
452         Объявляет — FScopeLock Lock(&SummaryRacePreventer);
455         Вызывает checkf(Ar.Tell() < FMaxPackageSummarySize::Value / 2, TEXT("The initial read request was too small (%d) compared to package %s header size (%lld). Try increasing s.MaxPackageSummarySize value in DefaultEngine.ini."), FMaxPackageSummarySize::Value, *PackagePath.GetDebugName(), Ar.Tell())
460         Записывает в bCookedForEDLInEditor значение !FPlatformProperties::RequiresCookedData() && (Sum.GetPackageFlags() & PKG_FilterEditorOnly) && Sum.PreloadDependencyCount > 0 && Sum.PreloadDependencyOffset > 0
462         Записывает в HeaderSize значение Sum.TotalHeaderSize
463         Вызывает LogItem(TEXT("Starting Header"), 0, HeaderSize)
464         Вызывает PrecacheInternal(0, HeaderSize)
465         Вызывает FPlatformMisc::MemoryBarrier()
466         Записывает в LoadPhase значение ELoadPhase::WaitingForHeader
468       Вызывает FMemory::Free(Mem)
471   Иначе
473     Вызывает check(0)
```

<a id="sym-1239861"></a>

## FAsyncArchive::FlushPrecacheBlock

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 477 · function

```
void FAsyncArchive::FlushPrecacheBlock()
```

AST · строки 477–493

```
479 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
480   Вызывает DiscardInlineBufferAndUpdateCurrentPos()
482 Если (PrecacheBuffer)
484   Вызывает DEC_MEMORY_STAT_BY(STAT_FAsyncArchiveMem, PrecacheEndPos - PrecacheStartPos)
485   Вызывает FMemory::Free(PrecacheBuffer)
486   Ветка препроцессора — #if USE_DETAILED_FASYNCARCHIVE_MEMORY_TRACKING
487     Вызывает GAsyncArchieMemTracker.Deallocate(FileName, PrecacheEndPos - PrecacheStartPos)
490 Записывает в PrecacheBuffer значение nullptr
491 Записывает в PrecacheStartPos значение 0
492 Записывает в PrecacheEndPos значение 0
```

<a id="sym-1239862"></a>

## FAsyncArchive::FlushCache

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 495 · function

```
void FAsyncArchive::FlushCache()
```

AST с фрагментами · строки 495–548

```
497 Объявляет — bool nNonRedundantFlush = PrecacheEndPos || PrecacheBuffer || ReadRequestPtr;
498 Вызывает LogItem(TEXT("Flush"))
499 Вызывает WaitForIntialPhases()
500 Вызывает WaitRead()
501 Вызывает CompleteCancel()
502 Вызывает FlushPrecacheBlock()
504 Если (EditorPrecacheRequestPtr)
506   Вызывает EditorPrecacheRequestPtr->WaitCompletion()
507   Операция — delete EditorPrecacheRequestPtr
508   Записывает в EditorPrecacheRequestPtr значение nullptr
511 Если (Handle)
513   Вызывает Handle->ShrinkHandleBuffers()
516 Если ((UE_LOG_ACTIVE(LogAsyncArchive, Verbose) #if defined(ASYNC_WATCH_FILE) || FileName.Contains(TEXT(ASYNC_WATCH_FILE)) #endif )
522   Объявляет — double Now(FPlatformTime::Seconds());
523   Объявляет — float TotalLifetime = float(1000.0 * (Now - OpenTime));
525   Если (!UE_LOG_ACTIVE(LogAsyncArchive, VeryVerbose) && TotalLifetime < 100.0f #if defined(ASYNC_WATCH_FILE) && !FileName.Contains(TEXT(ASYNC_WATCH_FILE)) #endif )
531     Завершает вызов без значения
534   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Flush     Lifeitme %6.2fms   Open->Summary %6.2fms    Summary->Export1 %6.2fms    Export1->Now %6.2fms       %s\r\n"), TotalLifetime, float(1000.0 * (SummaryReadTime - OpenTime)), float(1000.0 * (ExportReadTime - SummaryReadTime)), float(1000.0 * (Now - ExportReadTime)), *PackagePath.GetDebugName())
540   Ветка препроцессора — #if defined(ASYNC_WATCH_FILE)
541     Если (FileName.Contains(TEXT(ASYNC_WATCH_FILE)))
543       Вызывает UE_LOGF(LogAsyncArchive, Warning, "Handy Breakpoint after flush.")
```

<a id="sym-1239863"></a>

## FAsyncArchive::Close

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 550 · function

```
bool FAsyncArchive::Close()
```

AST · строки 550–556

```
553 Вызывает FlushCache()
555 Возвращает !IsError()
```

<a id="sym-1239864"></a>

## FAsyncArchive::SetCompressionMap

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 558 · function

```
bool FAsyncArchive::SetCompressionMap(TArray<FCompressedChunk> * InCompressedChunks,ECompressionFlags InCompressionFlags)
```

AST · строки 558–562

```
560 Вызывает check(0)
561 Возвращает false
```

<a id="sym-1239865"></a>

## FAsyncArchive::TotalSize

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 564 · function

```
int64 FAsyncArchive::TotalSize()
```

AST · строки 564–578

```
566 Если (SizeRequestPtr)
568   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FArchiveAsync2_TotalSize)
569   Вызывает SizeRequestPtr->WaitCompletion()
570   Если (HeaderSizeWhenReadingExportsFromSplitFile)
572     Записывает в FileSize значение SizeRequestPtr->GetSizeResults()
574   Операция — delete SizeRequestPtr
575   Записывает в SizeRequestPtr значение nullptr
577 Возвращает FileSize + HeaderSizeWhenReadingExportsFromSplitFile
```

<a id="sym-1239866"></a>

## FAsyncArchive::SetPosAndUpdatePrecacheBuffer

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 581 · function

```
void FAsyncArchive::SetPosAndUpdatePrecacheBuffer(int64 Pos)
```

AST · строки 581–598

```
583 Вызывает check(Pos >= 0 && Pos <= TotalSizeOrMaxInt64IfNotReady())
584 Если (Pos < PrecacheStartPos || Pos >= PrecacheEndPos)
586   Вызывает ActiveFPLB->Reset()
587   Записывает в CurrentPos значение Pos
589 Иначе
591   Вызывает check(PrecacheBuffer)
592   Записывает в ActiveFPLB->OriginalFastPathLoadBuffer значение PrecacheBuffer
593   Записывает в ActiveFPLB->StartFastPathLoadBuffer значение PrecacheBuffer + (Pos - PrecacheStartPos)
594   Записывает в ActiveFPLB->EndFastPathLoadBuffer значение PrecacheBuffer + (PrecacheEndPos - PrecacheStartPos)
595   Записывает в CurrentPos значение PrecacheStartPos
597 Вызывает check(Tell() == Pos)
```

<a id="sym-1239867"></a>

## FAsyncArchive::Seek

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 601 · function

```
void FAsyncArchive::Seek(int64 InPos)
```

AST · строки 601–621

```
603 Если (LoadPhase < ELoadPhase::ProcessingExports)
606   Если (!HeaderSizeWhenReadingExportsFromSplitFile && HeaderSize && TotalSize() == HeaderSize)
608     Если (InPos >= HeaderSize)
610       Вызывает FirstExportStarting()
614 Вызывает checkf(InPos >= 0 && InPos <= TotalSizeOrMaxInt64IfNotReady(), TEXT("Bad position in FAsyncArchive::Seek. Filename:%s InPos:%llu, Size:%llu"), *PackagePath.GetDebugName(), InPos, TotalSizeOrMaxInt64IfNotReady())
616 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
617   Вызывает SetPosAndUpdatePrecacheBuffer(InPos)
618   Ветка препроцессора — #else
619     Записывает в CurrentPos значение InPos
```

<a id="sym-1239868"></a>

## FAsyncArchive::WaitRead

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 623 · function

```
bool FAsyncArchive::WaitRead(double TimeLimit)
```

AST · строки 623–641

```
625 Если (ReadRequestPtr)
627   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FArchiveAsync2_WaitRead)
628   Объявляет — const int64 Offset = ReadRequestOffset;
629   Объявляет — const int64 Size = ReadRequestSize;
630   Вызывает check(Size > 0)
631   Объявляет — const double StartTime = FPlatformTime::Seconds();
632   Объявляет — const bool bResult = ReadRequestPtr->WaitCompletion((float)TimeLimit);
633   Вызывает LogItem(TEXT("Wait Read"), Offset, Size, StartTime)
634   Если (!bResult)
636     Возвращает false
638   Вызывает CompleteRead()
640 Возвращает true
```

<a id="sym-1239869"></a>

## FAsyncArchive::CompleteRead

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 643 · function

```
void FAsyncArchive::CompleteRead()
```

AST · строки 643–684

```
645 Объявляет — double StartTime = FPlatformTime::Seconds();
646 Вызывает check(LoadPhase != ELoadPhase::WaitingForSize && LoadPhase != ELoadPhase::WaitingForSummary)
647 Вызывает check(ReadRequestPtr && ReadRequestPtr->PollCompletion())
648 Если (PrecacheBuffer)
650   Вызывает FlushPrecacheBlock()
652 Если (!IsError())
654   Объявляет — uint8* Mem = ReadRequestPtr->GetReadResults();
655   Если (!Mem)
657     Вызывает SetError()
658     Записывает в LoadError значение ELoadError::CorruptData
660   Иначе
662     Записывает в PrecacheBuffer значение Mem
663     Записывает в PrecacheStartPos значение ReadRequestOffset
664     Записывает в PrecacheEndPos значение ReadRequestOffset + ReadRequestSize
665     Вызывает check(ReadRequestSize > 0 && PrecacheStartPos >= 0)
666     Вызывает INC_MEMORY_STAT_BY(STAT_FAsyncArchiveMem, PrecacheEndPos - PrecacheStartPos)
667     Ветка препроцессора — #if USE_DETAILED_FASYNCARCHIVE_MEMORY_TRACKING
668       Вызывает GAsyncArchiveMemTracker.Allocate(FileName, PrecacheEndPos - PrecacheStartPos)
671     Если (LoadPhase != ELoadPhase::ProcessingExports && Handle->UsesCache())
673       Вызывает CompleteCancel()
674       Записывает в CanceledReadRequestPtr значение Handle->ReadRequest(PrecacheEndPos - HeaderSizeWhenReadingExportsFromSplitFile - 1, 1, GetAsyncIOPrecachePriorityAndFlags())
679 Операция — delete ReadRequestPtr
680 Записывает в ReadRequestPtr значение nullptr
681 Вызывает LogItem(TEXT("CompleteRead"), ReadRequestOffset, ReadRequestSize)
682 Записывает в ReadRequestOffset значение 0
683 Записывает в ReadRequestSize значение 0
```

<a id="sym-1239870"></a>

## FAsyncArchive::CompleteCancel

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 686 · function

```
void FAsyncArchive::CompleteCancel()
```

AST · строки 686–697

```
688 Если (CanceledReadRequestPtr)
690   Объявляет — double StartTime = FPlatformTime::Seconds();
691   Вызывает CanceledReadRequestPtr->WaitCompletion()
693   Операция — delete CanceledReadRequestPtr
694   Записывает в CanceledReadRequestPtr значение nullptr
695   Вызывает LogItem(TEXT("Complete Cancel"), 0, 0, StartTime)
```

<a id="sym-1239871"></a>

## FAsyncArchive::CancelRead

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 700 · function

```
void FAsyncArchive::CancelRead()
```

AST · строки 700–711

```
702 Если (ReadRequestPtr)
704   Вызывает ReadRequestPtr->Cancel()
705   Вызывает CompleteCancel()
706   Записывает в CanceledReadRequestPtr значение ReadRequestPtr
707   Записывает в ReadRequestPtr значение nullptr
709 Записывает в ReadRequestOffset значение 0
710 Записывает в ReadRequestSize значение 0
```

<a id="sym-1239872"></a>

## FAsyncArchive::WaitForIntialPhases

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 713 · function

```
bool FAsyncArchive::WaitForIntialPhases(double InTimeLimit)
```

AST · строки 713–782

```
715 Если (SizeRequestPtr || SummaryRequestPtr || SummaryPrecacheRequestPtr)
717   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FArchiveAsync2_WaitForIntialPhases)
718   Объявляет — double StartTime = FPlatformTime::Seconds();
719   Если (SizeRequestPtr)
721     Если (SizeRequestPtr->WaitCompletion((float)InTimeLimit))
723       Операция — delete SizeRequestPtr
724       Записывает в SizeRequestPtr значение nullptr
726     Иначе
728       Вызывает check(InTimeLimit > 0.0)
729       Возвращает false
734   Если (SummaryRequestPtr)
736     Объявляет — double TimeLimit = 0.0;
737     Если (InTimeLimit > 0.0)
739       Записывает в TimeLimit значение InTimeLimit - (FPlatformTime::Seconds() - StartTime)
740       Если (TimeLimit < MIN_REMAIN_TIME)
742         Возвращает false
745     Если (SummaryRequestPtr->WaitCompletion((float)TimeLimit))
747       Операция — delete SummaryRequestPtr
748       Записывает в SummaryRequestPtr значение nullptr
750     Иначе
752       Вызывает check(InTimeLimit > 0.0)
753       Возвращает false
756   Если (SummaryPrecacheRequestPtr)
758     Объявляет — double TimeLimit = 0.0;
759     Если (InTimeLimit > 0.0)
761       Записывает в TimeLimit значение InTimeLimit - (FPlatformTime::Seconds() - StartTime)
762       Если (TimeLimit < MIN_REMAIN_TIME)
764         Возвращает false
767     Если (SummaryPrecacheRequestPtr->WaitCompletion((float)TimeLimit))
769       Операция — delete SummaryPrecacheRequestPtr
770       Записывает в SummaryPrecacheRequestPtr значение nullptr
772     Иначе
774       Вызывает check(InTimeLimit > 0.0)
775       Возвращает false
779   Вызывает LogItem(TEXT("Wait Summary"), 0, HeaderSize, StartTime)
781 Возвращает true
```

<a id="sym-1239873"></a>

## FAsyncArchive::PrecacheInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 784 · function

```
bool FAsyncArchive::PrecacheInternal(int64 RequestOffset,int64 RequestSize,bool bApplyMinReadSize,IAsyncReadRequest * Read)
```

AST · строки 784–885

```
788 Объявляет — bool bIsWaitingForSummary =( LoadPhase == ELoadPhase::WaitingForSummary);
790 Объявляет — bool bReadIsActualRequest = !Handle->UsesCache();
792 Если (!bIsWaitingForSummary)
794   Если (RequestSize == 0 || (RequestOffset >= PrecacheStartPos && RequestOffset + RequestSize <= PrecacheEndPos))
797     Операция — delete Read
798     Возвращает true
800   Если (ReadRequestPtr && RequestOffset >= ReadRequestOffset && RequestOffset + RequestSize <= ReadRequestOffset + ReadRequestSize)
803     Объявляет — bool bResult = false;
804     Если (ReadRequestPtr->PollCompletion())
806       Вызывает CompleteRead()
807       Если (GetLoadError() == ELoadError::Unknown)
809         Вызывает check(RequestOffset >= PrecacheStartPos && RequestOffset + RequestSize <= PrecacheEndPos)
810         Записывает в bResult значение true
813     Операция — delete Read
814     Возвращает bResult
816   Если (ReadRequestPtr)
819     Вызывает UE_LOGF(LogStreaming, Warning, "FAsyncArchive::PrecacheInternal Canceled read for %ls  Offset = %lld   Size = %lld", *PackagePath.GetDebugName(), RequestOffset, ReadRequestSize)
820     Вызывает CancelRead()
823 Вызывает check(!ReadRequestPtr)
824 Записывает в ReadRequestOffset значение RequestOffset
825 Записывает в ReadRequestSize значение RequestSize
828 Если (bApplyMinReadSize && !bIsWaitingForSummary && !bReadIsActualRequest)
830   Ветка препроцессора — #if WITH_EDITOR
831     Объявляет — static int64 MinimumReadSize = 1024 * 1024;
832     Ветка препроцессора — #else
833       Объявляет — static int64 MinimumReadSize = 65536;
835   Вызывает checkSlow(MinimumReadSize >= 2048 && MinimumReadSize <= 1024 * 1024)
836   Если (ReadRequestSize < MinimumReadSize)
838     Записывает в ReadRequestSize значение MinimumReadSize
839     Объявляет — int64 LocalFileSize = TotalSize();
840     Записывает в ReadRequestSize значение FMath::Min(ReadRequestOffset + ReadRequestSize, LocalFileSize) - ReadRequestOffset
843 Если (ReadRequestSize <= 0)
845   Вызывает SetError()
846   Записывает в LoadError значение ELoadError::CorruptData
847   Возвращает true
849 Объявляет — double StartTime = FPlatformTime::Seconds();
850 Ветка препроцессора — #if defined(ASYNC_WATCH_FILE)
851   Если (FileName.Contains(TEXT(ASYNC_WATCH_FILE)) && ReadRequestOffset == 80203)
853     Вызывает UE_LOGF(LogAsyncArchive, Warning, "Handy Breakpoint Read")
856 Вызывает check(ReadRequestOffset - HeaderSizeWhenReadingExportsFromSplitFile >= 0 && ReadRequestSize > 0)
858 Если (Read && bReadIsActualRequest)
860   Записывает в ReadRequestPtr значение Read
861   Записывает в Read значение nullptr
863 Иначе
866   Записывает в ReadRequestPtr значение Handle->ReadRequest(ReadRequestOffset - HeaderSizeWhenReadingExportsFromSplitFile, ReadRequestSize, GetAsyncIOPriority(), nullptr)
868 Операция — delete Read
869 Если (!bIsWaitingForSummary && ReadRequestPtr->PollCompletion())
871   Вызывает LogItem(TEXT("Read Start Hot"), ReadRequestOffset - HeaderSizeWhenReadingExportsFromSplitFile, ReadRequestSize, StartTime)
872   Вызывает CompleteRead()
873   Вызывает check(RequestOffset >= PrecacheStartPos && RequestOffset + RequestSize <= PrecacheEndPos)
874   Возвращает true
876 Иначе
876   Если (bIsWaitingForSummary)
878     Вызывает LogItem(TEXT("Read Start Summary"), ReadRequestOffset - HeaderSizeWhenReadingExportsFromSplitFile, ReadRequestSize, StartTime)
880   Иначе
882     Вызывает LogItem(TEXT("Read Start Cold"), ReadRequestOffset - HeaderSizeWhenReadingExportsFromSplitFile, ReadRequestSize, StartTime)
884 Возвращает false
```

<a id="sym-1239874"></a>

## FAsyncArchive::FirstExportStarting

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 887 · function

```
void FAsyncArchive::FirstExportStarting()
```

AST · строки 887–918

```
889 Записывает в ExportReadTime значение FPlatformTime::Seconds()
890 Вызывает LogItem(TEXT("Exports"))
891 Записывает в LoadPhase значение ELoadPhase::ProcessingExports
895 Если (!HeaderSizeWhenReadingExportsFromSplitFile && HeaderSize && TotalSize() == HeaderSize)
897   Вызывает FlushCache()
898   Если (Handle)
900     Операция — delete Handle
901     Записывает в Handle значение nullptr
904   Записывает в HeaderSizeWhenReadingExportsFromSplitFile значение HeaderSize
906   Объявляет — FOpenAsyncPackageResult OpenResult = IPackageResourceManager::Get().OpenAsyncReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Exports);
907   Записывает в Handle значение OpenResult.Handle.Release()
908   Вызывает check(Handle)
910   Вызывает check(!SizeRequestPtr)
911   Записывает в SizeRequestPtr значение Handle->SizeRequest()
912   Если (SizeRequestPtr->PollCompletion())
914     Вызывает TotalSize()
```

<a id="sym-1239875"></a>

## FAsyncArchive::MakeEventDrivenPrecacheRequest

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 920 · function

```
IAsyncReadRequest * FAsyncArchive::MakeEventDrivenPrecacheRequest(int64 Offset,int64 BytesToRead,FAsyncFileCallBack * CompleteCallback)
```

AST · строки 920–970

```
922 Вызывает check(false)
923 Если (LoadPhase == ELoadPhase::WaitingForFirstExport)
926   Записывает в HeaderSizeWhenReadingExportsFromSplitFile значение HeaderSize
927   Объявляет — IAsyncReadFileHandle* NewHandle;
929   Объявляет — double StartTime = FPlatformTime::Seconds();
930   Объявляет — FOpenAsyncPackageResult OpenResult = IPackageResourceManager::Get().OpenAsyncReadPackage(PackagePath, FBulkDataCookedIndex::Default, EPackageSegment::Exports);
931   Записывает в NewHandle значение OpenResult.Handle.Release()
932   Вызывает check(NewHandle)
933   Вызывает LogItem(TEXT("Open UExp"), Offset - HeaderSizeWhenReadingExportsFromSplitFile, BytesToRead, StartTime)
936   Объявляет — double StartTime = FPlatformTime::Seconds();
938   Вызывает check(Offset - HeaderSizeWhenReadingExportsFromSplitFile >= 0)
940   Объявляет — EAsyncIOPriorityAndFlags Prio = NewHandle->UsesCache() ? GetAsyncIOPrecachePriorityAndFlags() : GetAsyncIOPriority();
942   Объявляет — IAsyncReadRequest* Precache = NewHandle->ReadRequest(Offset - HeaderSizeWhenReadingExportsFromSplitFile, BytesToRead, Prio, CompleteCallback);
943   Вызывает FlushCache()
944   Если (Handle)
946     Операция — delete Handle
947     Записывает в Handle значение nullptr
949   Записывает в Handle значение NewHandle
951   Вызывает FirstExportStarting()
953   Вызывает check(!SizeRequestPtr)
954   Записывает в SizeRequestPtr значение Handle->SizeRequest()
955   Если (SizeRequestPtr->PollCompletion())
957     Вызывает TotalSize()
959   Вызывает LogItem(TEXT("First Precache"), Offset - HeaderSizeWhenReadingExportsFromSplitFile, BytesToRead, StartTime)
960   Возвращает Precache
963 Объявляет — double StartTime = FPlatformTime::Seconds();
964 Вызывает check(Offset - HeaderSizeWhenReadingExportsFromSplitFile >= 0)
965 Вызывает check(Offset + BytesToRead <= TotalSizeOrMaxInt64IfNotReady())
966 Объявляет — EAsyncIOPriorityAndFlags Prio = Handle->UsesCache() ? GetAsyncIOPrecachePriorityAndFlags() : GetAsyncIOPriority();
967 Объявляет — IAsyncReadRequest* Precache = Handle->ReadRequest(Offset - HeaderSizeWhenReadingExportsFromSplitFile, BytesToRead, Prio, CompleteCallback);
968 Вызывает LogItem(TEXT("Event Precache"), Offset - HeaderSizeWhenReadingExportsFromSplitFile, BytesToRead, StartTime)
969 Возвращает Precache
```

<a id="sym-1239876"></a>

## FAsyncArchive::PrecacheWithTimeLimit

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 973 · function

```
bool FAsyncArchive::PrecacheWithTimeLimit(int64 RequestOffset,int64 RequestSize,bool bUseTimeLimit,bool bUseFullTimeLimit,double TickStartTime,double TimeLimit)
```

AST · строки 973–1004

```
975 Ветка препроцессора — #if defined(ASYNC_WATCH_FILE)
976   Если (FileName.Contains(TEXT(ASYNC_WATCH_FILE)) && RequestOffset == 878129)
978     Вызывает UE_LOGF(LogAsyncArchive, Warning, "Handy Breakpoint Raw Precache %lld", RequestOffset)
981 Если (LoadPhase == ELoadPhase::WaitingForSize || LoadPhase == ELoadPhase::WaitingForSummary || LoadPhase == ELoadPhase::WaitingForHeader)
983   Вызывает check(0)
984   Возвращает false
986 Если (LoadPhase == ELoadPhase::WaitingForFirstExport)
988   Вызывает FirstExportStarting()
990 Если (!bUseTimeLimit)
992   Возвращает true
994 Объявляет — bool bResult = PrecacheInternal(RequestOffset, RequestSize);
995 Если (!bResult && bUseFullTimeLimit)
997   Объявляет — double RemainingTime = TimeLimit - (FPlatformTime::Seconds() - TickStartTime);
998   Если (RemainingTime > MIN_REMAIN_TIME && WaitRead(RemainingTime))
1000     Записывает в bResult значение true
1003 Возвращает bResult
```

<a id="sym-1239877"></a>

## FAsyncArchive::Precache

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 1006 · function

```
bool FAsyncArchive::Precache(int64 RequestOffset,int64 RequestSize)
```

AST · строки 1006–1018

```
1008 Если (LoadPhase == ELoadPhase::WaitingForSize || LoadPhase == ELoadPhase::WaitingForSummary)
1010   Возвращает false
1012 Если (LoadPhase == ELoadPhase::WaitingForHeader)
1015   Вызывает check(RequestOffset == 0 && RequestOffset + RequestSize <= HeaderSize)
1017 Возвращает PrecacheInternal(RequestOffset, RequestSize)
```

<a id="sym-1239878"></a>

## FAsyncArchive::PrecacheForEvent

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 1020 · function

```
bool FAsyncArchive::PrecacheForEvent(IAsyncReadRequest * Read,int64 RequestOffset,int64 RequestSize)
```

AST · строки 1020–1024

```
1022 Вызывает check(int32(LoadPhase) > int32(ELoadPhase::WaitingForHeader))
1023 Возвращает PrecacheInternal(RequestOffset, RequestSize, false, Read)
```

<a id="sym-1239879"></a>

## FAsyncArchive::StartReadingHeader

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 1027 · function

```
void FAsyncArchive::StartReadingHeader()
```

AST · строки 1027–1040

```
1030 Вызывает WaitForIntialPhases()
1031 Если (!IsError())
1033   Если (int32(LoadPhase) < int32(ELoadPhase::WaitingForHeader))
1035     Объявляет — FScopeLock Lock(&SummaryRacePreventer);
1037   Вызывает check(LoadPhase == ELoadPhase::WaitingForHeader && ReadRequestPtr)
1038   Вызывает WaitRead()
```

<a id="sym-1239880"></a>

## FAsyncArchive::EndReadingHeader

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 1042 · function

```
void FAsyncArchive::EndReadingHeader()
```

AST · строки 1042–1052

```
1044 Вызывает LogItem(TEXT("End Header"))
1046 Если (!IsError())
1048   Вызывает check(LoadPhase == ELoadPhase::WaitingForHeader)
1049   Записывает в LoadPhase значение ELoadPhase::WaitingForFirstExport
1050   Вызывает FlushPrecacheBlock()
```

<a id="sym-1239881"></a>

## FAsyncArchive::ReadyToStartReadingHeader

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 1054 · function

```
bool FAsyncArchive::ReadyToStartReadingHeader(bool bUseTimeLimit,bool bUseFullTimeLimit,double TickStartTime,double TimeLimit)
```

AST · строки 1054–1082

```
1056 Если (SummaryReadTime == 0.0)
1058   Записывает в SummaryReadTime значение FPlatformTime::Seconds()
1060 Если (!bUseTimeLimit)
1062   Возвращает true
1064 Если (LoadPhase == ELoadPhase::WaitingForSize || LoadPhase == ELoadPhase::WaitingForSummary)
1066   Если (bUseFullTimeLimit)
1068     Объявляет — double RemainingTime = TimeLimit - (FPlatformTime::Seconds() - TickStartTime);
1069     Если (RemainingTime < MIN_REMAIN_TIME || !WaitForIntialPhases(RemainingTime))
1071       Возвращает false
1074   Иначе
1076     Возвращает false
1079 Вызывает check(LoadPhase == ELoadPhase::WaitingForHeader)
1080 Вызывает LogItem(TEXT("Ready For Header"))
1081 Возвращает true
```

<a id="sym-1239882"></a>

## CallSerializeHook

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 1085 · prototype

```
void CallSerializeHook()
```

Реализация для этой записи пока не установлена.

<a id="sym-1239883"></a>

## FAsyncArchive::Serialize

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 1088 · function

```
void FAsyncArchive::Serialize(void * Data,int64 Count)
```

AST · строки 1088–1240

```
1090 Если (!Count || IsError())
1092   Завершает вызов без значения
1094 Вызывает check(Count > 0)
1095 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1096   Если (ActiveFPLB->StartFastPathLoadBuffer + Count <= ActiveFPLB->EndFastPathLoadBuffer)
1099     Вызывает FMemory::ParallelMemcpy(Data, ActiveFPLB->StartFastPathLoadBuffer, Count)
1100     Обновляет ActiveFPLB->StartFastPathLoadBuffer операцией += с Count
1101     Завершает вызов без значения
1104   Вызывает DiscardInlineBufferAndUpdateCurrentPos()
1107 Ветка препроцессора — #if TRACK_SERIALIZE
1108   Вызывает CallSerializeHook()
1111 Ветка препроцессора — #if PLATFORM_DESKTOP
1113   Если (CurrentPos + Count > TotalSize())
1115     Объявляет — FText ErrorMessage, ErrorCaption;
1116     Вызывает GConfig->GetText(TEXT("/Script/Engine.Engine"), TEXT("SerializationOutOfBoundsErrorMessage"), ErrorMessage, GEngineIni)
1120     Вызывает GConfig->GetText(TEXT("/Script/Engine.Engine"), TEXT("SerializationOutOfBoundsErrorMessageCaption"), ErrorCaption, GEngineIni)
1125     Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorMessage, ErrorCaption)
1129 Вызывает checkf(CurrentPos + Count <= TotalSizeOrMaxInt64IfNotReady(), TEXT("Seeked past end of file %s (%lld / %lld)"), *PackagePath.GetDebugName(), CurrentPos + Count, TotalSize())
1131 Объявляет — int64 BeforeBlockOffset = 0;
1132 Объявляет — int64 BeforeBlockSize = 0;
1133 Объявляет — int64 AfterBlockOffset = 0;
1134 Объявляет — int64 AfterBlockSize = 0;
1136 Если (CurrentPos + Count <= PrecacheStartPos || CurrentPos >= PrecacheEndPos)
1139   Записывает в AfterBlockOffset значение CurrentPos
1140   Записывает в AfterBlockSize значение Count
1142 Иначе
1144   Если (CurrentPos >= PrecacheStartPos)
1147     Объявляет — int64 CopyLen = FMath::Min(PrecacheEndPos - CurrentPos, Count);
1148     Вызывает check(CopyLen > 0)
1149     Вызывает check(PrecacheBuffer)
1150     Вызывает FMemory::Memcpy(Data, PrecacheBuffer + CurrentPos - PrecacheStartPos, CopyLen)
1151     Записывает в AfterBlockSize значение Count - CopyLen
1152     Вызывает check(AfterBlockSize >= 0)
1153     Записывает в AfterBlockOffset значение PrecacheEndPos
1155   Иначе
1158     Записывает в BeforeBlockSize значение PrecacheStartPos - CurrentPos
1159     Вызывает check(BeforeBlockSize > 0)
1160     Записывает в BeforeBlockOffset значение CurrentPos
1161     Если (CurrentPos + Count > PrecacheStartPos)
1164       Объявляет — int64 CopyLen = FMath::Min(PrecacheEndPos - CurrentPos - BeforeBlockSize, Count - BeforeBlockSize);
1165       Вызывает check(CopyLen > 0)
1166       Вызывает check(PrecacheBuffer)
1167       Вызывает FMemory::Memcpy(((uint8*)Data) + BeforeBlockSize, PrecacheBuffer, CopyLen)
1168       Записывает в AfterBlockSize значение Count - CopyLen - BeforeBlockSize
1169       Вызывает check(AfterBlockSize >= 0)
1170       Записывает в AfterBlockOffset значение PrecacheEndPos
1174 Если (BeforeBlockSize)
1176   Вызывает LogItem(TEXT("Sync Before Block"), BeforeBlockOffset, BeforeBlockSize)
1177   Если (!PrecacheInternal(BeforeBlockOffset, BeforeBlockSize))
1179     Вызывает WaitRead()
1181   Если (IsError())
1183     Завершает вызов без значения
1185   Вызывает check(BeforeBlockOffset >= PrecacheStartPos && BeforeBlockOffset + BeforeBlockSize <= PrecacheEndPos)
1186   Вызывает check(PrecacheBuffer)
1187   Вызывает FMemory::Memcpy(Data, PrecacheBuffer + BeforeBlockOffset - PrecacheStartPos, BeforeBlockSize)
1189 Если (AfterBlockSize)
1191   Ветка препроцессора — #if defined(ASYNC_WATCH_FILE)
1192     Если (FileName.Contains(TEXT(ASYNC_WATCH_FILE)))
1194       Вызывает UE_LOGF(LogAsyncArchive, Warning, "Handy Breakpoint AfterBlockSize")
1197   Вызывает LogItem(TEXT("Sync After Block"), AfterBlockOffset, AfterBlockSize)
1198   Вызывает check(int32(LoadPhase) > int32(ELoadPhase::WaitingForSummary))
1200   Объявляет — int64_t OldPrecacheStartPos = PrecacheStartPos;
1201   Объявляет — int64_t OldPrecacheEndPos = PrecacheEndPos;
1202   Объявляет — void* OldRead = ReadRequestPtr;
1203   Объявляет — int64_t OldReadRequestOffset = ReadRequestOffset;
1204   Объявляет — int64_t OldReadRequestSize = ReadRequestSize;
1206   Объявляет — int64_t OldFileSize = FileSize;
1207   Объявляет — int64_t OldHeaderSizeWhenReadingExportsFromSplitFile = HeaderSizeWhenReadingExportsFromSplitFile;
1211   Если (!PrecacheInternal(AfterBlockOffset, AfterBlockSize))
1213     Вызывает verify(WaitRead())
1214     Объявляет — void* OldRead2 = ReadRequestPtr;
1215     Если (!IsError())
1217       Вызывает checkf(AfterBlockOffset >= PrecacheStartPos && AfterBlockOffset + AfterBlockSize <= PrecacheEndPos, TEXT("Sync After Block Wait ????  %lld %lld     %lld %lld <-  %lld %lld     %lld %lld <-  %lld %lld    %p <- %p <- %p    %lld %lld <-  %lld %lld"), AfterBlockOffset, AfterBlockSize, PrecacheStartPos, PrecacheEndPos, OldPrecacheStartPos, OldPrecacheEndPos, ReadRequestOffset, ReadRequestSize, OldReadRequestOffset, OldReadRequestSize, ReadRequestPtr, OldRead2, OldRead, HeaderSizeWhenReadingExportsFromSplitFile, FileSize, OldHeaderSizeWhenReadingExportsFromSplitFile, OldFileSize )
1227   Если (IsError())
1229     Завершает вызов без значения
1231   Вызывает checkf(AfterBlockOffset >= PrecacheStartPos && AfterBlockOffset + AfterBlockSize <= PrecacheEndPos, TEXT("Sync After Block ????   %lld %lld %lld %lld"), AfterBlockOffset, AfterBlockSize, PrecacheStartPos, PrecacheEndPos)
1232   Вызывает check(PrecacheBuffer)
1233   Вызывает FMemory::Memcpy(((uint8*)Data) + Count - AfterBlockSize, PrecacheBuffer + AfterBlockOffset - PrecacheStartPos, AfterBlockSize)
1235 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1236   Вызывает SetPosAndUpdatePrecacheBuffer(CurrentPos + Count)
1237   Ветка препроцессора — #else
1238     Обновляет CurrentPos операцией += с Count
```

<a id="sym-1239884"></a>

## FAsyncArchive::DiscardInlineBufferAndUpdateCurrentPos

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 1243 · function

```
void FAsyncArchive::DiscardInlineBufferAndUpdateCurrentPos()
```

AST · строки 1243–1247

```
1245 Обновляет CurrentPos операцией += с (ActiveFPLB->StartFastPathLoadBuffer - ActiveFPLB->OriginalFastPathLoadBuffer)
1246 Вызывает ActiveFPLB->Reset()
```

<a id="sym-1239885"></a>

## IsEventDrivenLoaderEnabled

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading.cpp, строка 1250 · function

```
bool IsEventDrivenLoaderEnabled()
```

Возвращает результат FPlatformProperties::RequiresCookedData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1250–1253

```
1252 Возвращает FPlatformProperties::RequiresCookedData()
```

<a id="sym-1239886"></a>

## CSV_DEFINE_STAT

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 132 · prototype

```
CSV_DEFINE_STAT(FileIO,FrameCompletedExportBundleLoadsKB)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1239887"></a>

## LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 134 · prototype

```
LLM_DEFINE_TAG(UObject_FAsyncPackage2)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1239888"></a>

## LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 135 · prototype

```
LLM_DEFINE_TAG(AsyncLoading_GlobalImportStore)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1239889"></a>

## FAsyncLoadingCsvRegionScope::FAsyncLoadingCsvRegionScope

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 141 · function

```
FAsyncLoadingCsvRegionScope::FAsyncLoadingCsvRegionScope()
```

AST · строки 141–148

```
143 Записывает в bEnable значение CVarAsyncLoadingCsvRegions.GetValueOnAnyThread()
144 Если (bEnable)
146   Вызывает CSV_REGION_BEGIN(FileIO, TEXT("AsyncLoading"))
```

<a id="sym-1239890"></a>

## FAsyncLoadingCsvRegionScope::~FAsyncLoadingCsvRegionScope

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 149 · function

```
FAsyncLoadingCsvRegionScope::~FAsyncLoadingCsvRegionScope()
```

AST · строки 149–155

```
151 Если (bEnable)
153   Вызывает CSV_REGION_END(FileIO, TEXT("AsyncLoading"))
```

<a id="sym-1239891"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 164 · function

```
FArchive & operator <<(FArchive & Ar,FZenPackageVersioningInfo & VersioningInfo)
```

Границы Ctags · строки 164–171

```
166 Операция — Ar << VersioningInfo.ZenVersion
167 Операция — Ar << VersioningInfo.PackageVersion
168 Операция — Ar << VersioningInfo.LicenseeVersion
169 Вызывает VersioningInfo.CustomVersions.Serialize(Ar)
170 Возвращает Ar
```

<a id="sym-1239892"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 173 · function

```
FArchive & operator <<(FArchive & Ar,FZenPackageImportedPackageNamesContainer & Container)
```

Границы Ctags · строки 173–207

```
175 Объявляет — TArray<FDisplayNameEntryId> NameEntries;
176 Если (Ar.IsSaving())
178   Ветка препроцессора — #if ALLOW_NAME_BATCH_SAVING
179     Вызывает NameEntries.Reserve(Container.Names.Num())
180     Перебор — for (FName ImportedPackageName : Container.Names)
182       Вызывает NameEntries.Emplace(ImportedPackageName)
184     Вызывает SaveNameBatch(NameEntries, Ar)
185     Перебор — for (FName ImportedPackageName : Container.Names)
187       Объявляет — int32 Number = ImportedPackageName.GetNumber();
188       Операция — Ar << Number
190     Ветка препроцессора — #else
191       Вызывает check(false)
194 Иначе
196   Записывает в NameEntries значение LoadNameBatch(Ar)
197   Вызывает Container.Names.SetNum(NameEntries.Num())
198   Цикл — for (int32 Index = 0; Index < NameEntries.Num(); ++Index)
200     Объявляет — int32 Number;
201     Операция — Ar << Number
202     Записывает в Container.Names[Index] значение NameEntries[Index].ToName(Number)
206 Возвращает Ar
```

<a id="sym-1239893"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 209 · function

```
FArchive & operator <<(FArchive & Ar,FExportBundleEntry & ExportBundleEntry)
```

Границы Ctags · строки 209–215

```
211 Операция — Ar << ExportBundleEntry.LocalExportIndex
212 Операция — Ar << ExportBundleEntry.CommandType
214 Возвращает Ar
```

<a id="sym-1239894"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 217 · function

```
FArchive & operator <<(FArchive & Ar,FDependencyBundleEntry & DependencyBundleEntry)
```

Границы Ctags · строки 217–222

```
219 Операция — Ar << DependencyBundleEntry.LocalImportOrExportIndex
221 Возвращает Ar
```

<a id="sym-1239895"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 224 · function

```
FArchive & operator <<(FArchive & Ar,FDependencyBundleHeader & DependencyBundleHeader)
```

Границы Ctags · строки 224–236

```
226 Операция — Ar << DependencyBundleHeader.FirstEntryIndex
227 Цикл — for (int32 I = 0; I < FExportBundleEntry::ExportCommandType_Count; ++I)
229   Цикл — for (int32 J = 0; J < FExportBundleEntry::ExportCommandType_Count; ++J)
231     Операция — Ar << DependencyBundleHeader.EntryCount[I][J]
235 Возвращает Ar
```

<a id="sym-1239896"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 238 · function

```
FArchive & operator <<(FArchive & Ar,FScriptObjectEntry & ScriptObjectEntry)
```

Границы Ctags · строки 238–245

```
240 Операция — Ar << ScriptObjectEntry.Mapped
241 Операция — Ar << ScriptObjectEntry.GlobalIndex
242 Операция — Ar << ScriptObjectEntry.OuterIndex
243 Операция — Ar << ScriptObjectEntry.CDOClassIndex
244 Возвращает Ar
```

<a id="sym-1239897"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 247 · function

```
FArchive & operator <<(FArchive & Ar,FExportMapEntry & ExportMapEntry)
```

Границы Ctags · строки 247–277

```
249 Операция — Ar << ExportMapEntry.CookedSerialOffset
250 Операция — Ar << ExportMapEntry.CookedSerialSize
251 Операция — Ar << ExportMapEntry.ObjectName
252 Операция — Ar << ExportMapEntry.OuterIndex
253 Операция — Ar << ExportMapEntry.ClassIndex
254 Операция — Ar << ExportMapEntry.SuperIndex
255 Операция — Ar << ExportMapEntry.TemplateIndex
256 Операция — Ar << ExportMapEntry.PublicExportHash
258 Объявляет — uint32 ObjectFlags = uint32(ExportMapEntry.ObjectFlags);
259 Операция — Ar << ObjectFlags
261 Если (Ar.IsLoading())
263   Записывает в ExportMapEntry.ObjectFlags значение EObjectFlags(ObjectFlags)
266 Объявляет — uint8 FilterFlags = uint8(ExportMapEntry.FilterFlags);
267 Операция — Ar << FilterFlags
269 Если (Ar.IsLoading())
271   Записывает в ExportMapEntry.FilterFlags значение EExportFilterFlags(FilterFlags)
274 Вызывает Ar.Serialize(&ExportMapEntry.Pad, sizeof(ExportMapEntry.Pad))
276 Возвращает Ar
```

<a id="sym-1239898"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 279 · function

```
FArchive & operator <<(FArchive & Ar,FCellExportMapEntry & CellExportMapEntry)
```

Границы Ctags · строки 279–288

```
281 Операция — Ar << CellExportMapEntry.CookedSerialOffset
282 Операция — Ar << CellExportMapEntry.CookedSerialLayoutSize
283 Операция — Ar << CellExportMapEntry.CookedSerialSize
284 Операция — Ar << CellExportMapEntry.CppClassInfo
285 Операция — Ar << CellExportMapEntry.PublicExportHash
287 Возвращает Ar
```

<a id="sym-1239899"></a>

## operator <<

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 290 · function

```
FArchive & operator <<(FArchive & Ar,FBulkDataMapEntry & BulkDataEntry)
```

Границы Ctags · строки 290–300

```
292 Операция — Ar << BulkDataEntry.SerialOffset
293 Операция — Ar << BulkDataEntry.DuplicateSerialOffset
294 Операция — Ar << BulkDataEntry.SerialSize
295 Операция — Ar << BulkDataEntry.Flags
296 Операция — Ar << BulkDataEntry.CookedIndex
297 Вызывает Ar.Serialize(&BulkDataEntry.Pad, 3)
299 Возвращает Ar
```

<a id="sym-1239900"></a>

## FPackageObjectIndex::GenerateImportHashFromObjectPath

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 302 · function

```
uint64 FPackageObjectIndex::GenerateImportHashFromObjectPath(const FStringView & ObjectPath)
```

AST · строки 302–321

```
304 Объявляет — TArray<TCHAR, TInlineAllocator<FName::StringBufferSize>> FullImportPath;
305 Объявляет — const int32 Len = ObjectPath.Len();
306 Вызывает FullImportPath.AddUninitialized(Len)
307 Цикл — for (int32 I = 0; I < Len; ++I)
309   Если (ObjectPath[I] == TEXT('.') || ObjectPath[I] == TEXT(':'))
311     Записывает в FullImportPath[I] значение TEXT('/')
313   Иначе
315     Записывает в FullImportPath[I] значение TChar<TCHAR>::ToLower(ObjectPath[I])
318 Объявляет — uint64 Hash = CityHash64(reinterpret_cast<const char*>(FullImportPath.GetData()), Len * sizeof(TCHAR));
319 Обновляет Hash операцией &= с ~(3ull << 62ull)
320 Возвращает Hash
```

<a id="sym-1239901"></a>

## FPackageObjectIndex::GenerateImportHashFromVersePath

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 323 · function

```
uint64 FPackageObjectIndex::GenerateImportHashFromVersePath(FUtf8StringView VersePath)
```

AST · строки 323–328

```
325 Объявляет — uint64 Hash = CityHash64(reinterpret_cast<const char*>(VersePath.GetData()), VersePath.Len());
326 Обновляет Hash операцией &= с ~(3ull << 62ull)
327 Возвращает Hash
```

<a id="sym-1239902"></a>

## FindAllRuntimeScriptPackages

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 330 · function

```
void FindAllRuntimeScriptPackages(FRuntimeScriptPackages & OutPackages)
```

AST · строки 330–351

```
332 Вызывает OutPackages.Script.Empty(256)
333 Вызывает OutPackages.VerseVNI.Empty(256)
334 Вызывает ForEachObjectOfClass(UPackage::StaticClass(), [&OutPackages](UObject* InPackageObj) { UPackage* Package = CastChecked<UPackage>(InPackageObj); if (Package->HasAnyPackageFlags(PKG_CompiledIn)) { TCHAR Buffer[FName::StringBufferSize]; FStringView NameView(Buffer, Package->GetFName().ToString(Buffer)); if (NameView.StartsWith(TEXT("/Script/"), ESearchCase::CaseSensitive)) { OutPackages.Script.Add(Package); } else if (NameView.Contains(TEXT("/_Verse/VNI/"), ESearchCase::CaseSensitive)) { OutPackages.VerseVNI.Add(Package); } } }, /*bIncludeDerivedClasses*/false)
```

<a id="sym-1239903"></a>

## FindAllRuntimeScriptPackages::__anonf11948720102

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 335 · function

```
FindAllRuntimeScriptPackages::__anonf11948720102(UObject* InPackageObj)
```

Лямбда AST · строки 335–350

```
334 Захват лямбды — [&OutPackages]
336 Объявляет — UPackage* Package = CastChecked<UPackage>(InPackageObj);
337 Если (Package->HasAnyPackageFlags(PKG_CompiledIn))
339   Объявляет — TCHAR Buffer[FName::StringBufferSize];
340   Объявляет — FStringView NameView(Buffer, Package->GetFName().ToString(Buffer));
341   Если (NameView.StartsWith(TEXT("/Script/"), ESearchCase::CaseSensitive))
343     Вызывает OutPackages.Script.Add(Package)
345   Иначе
345     Если (NameView.Contains(TEXT("/_Verse/VNI/"), ESearchCase::CaseSensitive))
347       Вызывает OutPackages.VerseVNI.Add(Package)
```

<a id="sym-1239904"></a>

## ParsePackageNames

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 406 · function

```
void ParsePackageNames(const FString & PackageNamesString,TSet<FPackageId> & PackageIds)
```

AST · строки 406–425

```
408 Объявляет — TArray<FString> Args;
409 Объявляет — const TCHAR* Delimiters[] = { TEXT(","), TEXT(" ") };
410 Вызывает PackageNamesString.ParseIntoArray(Args, Delimiters, UE_ARRAY_COUNT(Delimiters), true)
411 Вызывает PackageIds.Reserve(PackageIds.Num() + Args.Num())
412 Перебор — for (const FString& PackageName : Args)
414   Если (PackageName.Len() > 0 && FChar::IsDigit(PackageName[0]))
416     Объявляет — uint64 Value;
417     Вызывает LexFromString(Value, *PackageName)
418     Вызывает PackageIds.Add(*(FPackageId*)(&Value))
420   Иначе
422     Вызывает PackageIds.Add(FPackageId::FromName(FName(*PackageName)))
```

<a id="sym-1239905"></a>

## __anonf11948720202

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 431 · function

```
__anonf11948720202(IConsoleVariable* Variable)
```

Лямбда AST · строки 431–436

```
430 Захват лямбды — []
432 Вызывает GAsyncLoading2_DebugPackageIds.Reset()
433 Вызывает ParsePackageNames(Variable->GetString(), GAsyncLoading2_DebugPackageIds)
434 Вызывает ParsePackageNames(Variable->GetString(), GAsyncLoading2_VerbosePackageIds)
435 Записывает в GAsyncLoading2_VerboseLogFilter значение GAsyncLoading2_VerbosePackageIds.Num() > 0 ? 1 : 2
```

<a id="sym-1239906"></a>

## __anonf11948720302

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 443 · function

```
__anonf11948720302(IConsoleVariable* Variable)
```

Лямбда AST · строки 443–447

```
442 Захват лямбды — []
444 Вызывает GAsyncLoading2_VerbosePackageIds.Reset()
445 Вызывает ParsePackageNames(Variable->GetString(), GAsyncLoading2_VerbosePackageIds)
446 Записывает в GAsyncLoading2_VerboseLogFilter значение GAsyncLoading2_VerbosePackageIds.Num() > 0 ? 1 : 2
```

<a id="sym-1239907"></a>

## FormatPackageId

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 663 · function

```
FString FormatPackageId(FPackageId PackageId)
```

AST · строки 663–670

```
665 Ветка препроцессора — #if WITH_PACKAGEID_NAME_MAP
666   Возвращает FString::Printf(TEXT("0x%s (%s)"), *LexToString(PackageId), *PackageId.GetName().ToString())
667   Ветка препроцессора — #else
668     Возвращает FString::Printf(TEXT("0x%s"), *LexToString(PackageId))
```

<a id="sym-1239908"></a>

## AsyncLoading2_ShouldSkipLoadingExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 674 · function

```
bool AsyncLoading2_ShouldSkipLoadingExport(const EExportFilterFlags FilterFlags)
```

AST · строки 674–698

```
676 Ветка препроцессора — #if WITH_EDITOR
677   Возвращает false
678   Ветка препроцессора — #elif UE_SERVER
679     Возвращает !!(static_cast<uint32>(FilterFlags) & static_cast<uint32>(EExportFilterFlags::NotForServer))
680     Ветка препроцессора — #elif !WITH_SERVER_CODE
681       Возвращает !!(static_cast<uint32>(FilterFlags) & static_cast<uint32>(EExportFilterFlags::NotForClient))
682       Ветка препроцессора — #else
683         Объявляет — static const bool bIsDedicatedServer = !GIsClient && GIsServer;
684         Объявляет — static const bool bIsClientOnly = GIsClient && !GIsServer;
686         Если (bIsDedicatedServer && static_cast<uint32>(FilterFlags) & static_cast<uint32>(EExportFilterFlags::NotForServer))
688           Возвращает true
691         Если (bIsClientOnly && static_cast<uint32>(FilterFlags) & static_cast<uint32>(EExportFilterFlags::NotForClient))
693           Возвращает true
696         Возвращает false
```

<a id="sym-1239909"></a>

## ApplyPackageNameRedirections

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 701 · function

```
FName ApplyPackageNameRedirections(FName PackageName)
```

AST · строки 701–710

```
703 Объявляет — FName RedirectedName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(NAME_None, NAME_None, PackageName)).PackageName;
704 Если (RedirectedName != PackageName)
706   Вызывает UE_LOGF(LogStreaming, Verbose, "Applying core redirection for package %ls to package %ls", *PackageName.ToString(), *RedirectedName.ToString())
709 Возвращает RedirectedName
```

<a id="sym-1239910"></a>

## ApplyLooseFileLocalizationPackageNameRedirects

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 713 · function

```
FName ApplyLooseFileLocalizationPackageNameRedirects(FName PackageName)
```

AST · строки 713–726

```
715 Если (!GIsEditor && FAsyncLoadingThreadSettings::Get().bLooseFileLoadingEnabled)
717   Объявляет — UE::Core::Private::FPlayInEditorLoadingScope PlayInEditorIDScope(INDEX_NONE);
718   Объявляет — FName RedirectedName = FPackageLocalizationManager::Get().FindLocalizedPackageName(PackageName);
719   Если (!RedirectedName.IsNone())
721     Вызывает UE_LOGF(LogStreaming, Verbose, "Applying localization redirection for package %ls to package %ls", *PackageName.ToString(), *RedirectedName.ToString())
722     Записывает в PackageName значение RedirectedName
725 Возвращает PackageName
```

<a id="sym-1239911"></a>

## FPackageReferencer::FromImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 757 · function

```
FPackageReferencer FPackageReferencer::FromImport(FName ReferencerName)
```

AST · строки 757–768

```
759 Объявляет — FPackageReferencer Result;
760 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
761   Записывает в Result.ReferencerPackageName значение ReferencerName
762   Записывает в Result.ReferencerPackageOp значение PackageAccessTrackingOps::NAME_Load
764 Ветка препроцессора — #if WITH_EDITOR
765   Записывает в Result.CookLoadType значение ECookLoadType::Unspecified
767 Возвращает Result
```

<a id="sym-1239912"></a>

## FPackageRequest::GetInstancingContext

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 794 · function

```
FLinkerInstancingContext * FPackageRequest::GetInstancingContext()
```

Применяет унарный оператор & к InstancingContext и возвращает результат.

AST · строки 794–797

```
796 Возвращает &InstancingContext
```

<a id="sym-1239913"></a>

## FPackageRequest::Create

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 799 · function

```
FPackageRequest FPackageRequest::Create(int32 RequestId,EPackageFlags PackageFlags,uint32 LoadFlags,int32 PIEInstanceID,int32 Priority,const FLinkerInstancingContext * InstancingContext,const FPackagePath & PackagePath,FName CustomName,TUniquePtr<FLoadPackageAsyncDelegate> PackageLoadedDelegate,TSharedPtr<FLoadPackageAsyncProgressDelegate> PackageProgressDelegate,FPackageReferencer PackageReferencer)
```

AST с фрагментами · строки 799–818

```
801 Возвращает FPackageRequest { RequestId, Priority, PackageFlags, #if WITH_EDITOR LoadFlags, PIEInstanceID, #endif InstancingContext ? FLinkerInstancingContext(*InstancingContext, FLinkerInstancingContext::EContextSharingMode::Link) : FLinkerInstancingContext(), CustomName, PackagePath, MoveTemp(PackageLoadedDelegate), PackageProgressDelegate, nullptr, PackageReferencer }
```

<a id="sym-1239914"></a>

## LexToString

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 821 · function

```
const TCHAR * LexToString(EPackageLoader PackageLoader)
```

AST · строки 821–832

```
823 Выбор ветви — switch (PackageLoader)
825   Ветка EPackageLoader::LinkerLoad
825     Возвращает TEXT("LinkerLoad")
826   Ветка EPackageLoader::Zen
826     Возвращает TEXT("Zen")
827   Ветка EPackageLoader::Unknown
827     Возвращает TEXT("Unknown")
828   Ветка default
829     Вызывает checkNoEntry()
830     Возвращает TEXT("Not Implemented")
```

<a id="sym-1239915"></a>

## FAsyncPackageDesc2::FromPackageRequest

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 867 · function

```
FAsyncPackageDesc2 FAsyncPackageDesc2::FromPackageRequest(FPackageRequest & Request,FName UPackageName,FPackageId PackageIdToLoad,EPackageLoader Loader)
```

AST с фрагментами · строки 867–893

```
875 Возвращает FAsyncPackageDesc2 { Request.RequestId, Request.Priority, Request.PackageFlags, #if WITH_EDITOR Request.LoadFlags, Request.PIEInstanceID, #endif MoveTemp(Request.InstancingContext), FPackageId::FromName(UPackageName), PackageIdToLoad, UPackageName, MoveTemp(Request.PackagePath), Request.PackageReferencer, true, Loader }
```

<a id="sym-1239916"></a>

## FAsyncPackageDesc2::FromPackageImport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 895 · function

```
FAsyncPackageDesc2 FAsyncPackageDesc2::FromPackageImport(const FAsyncPackageDesc2 & ImportingPackageDesc,FName UPackageName,FPackageId ImportedPackageId,FPackageId PackageIdToLoad,FPackagePath && PackagePathToLoad,EPackageLoader Loader)
```

AST с фрагментами · строки 895–923

```
905 Возвращает FAsyncPackageDesc2 { INDEX_NONE, ImportingPackageDesc.Priority, PKG_None, #if WITH_EDITOR LOAD_None, INDEX_NONE, #endif FLinkerInstancingContext(), ImportedPackageId, PackageIdToLoad, UPackageName, MoveTemp(PackagePathToLoad), FPackageReferencer::FromImport(ImportingPackageDesc.UPackageName), true, Loader }
```

<a id="sym-1239917"></a>

## FAsyncLoadingMutex::Lock

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 940 · function

```
void FAsyncLoadingMutex::Lock()
```

AST · строки 940–947

```
942 Если (!Mutex.TryLock())
944   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncLoadingMutexWriteLockContention)
945   Вызывает Mutex.Lock()
```

<a id="sym-1239918"></a>

## FAsyncLoadingMutex::IsLocked

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 949 · function

```
bool FAsyncLoadingMutex::IsLocked() const
```

Возвращает результат Mutex.IsLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–952

```
951 Возвращает Mutex.IsLocked()
```

<a id="sym-1239919"></a>

## FAsyncLoadingMutex::Unlock

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 954 · function

```
void FAsyncLoadingMutex::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 954–957

```
956 Вызывает Mutex.Unlock()
```

<a id="sym-1239920"></a>

## FAsyncLoadingMutex::LockShared

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 959 · function

```
void FAsyncLoadingMutex::LockShared()
```

AST · строки 959–966

```
961 Если (!Mutex.TryLockShared())
963   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAsyncLoadingMutexReadLockContention)
964   Вызывает Mutex.LockShared()
```

<a id="sym-1239921"></a>

## FAsyncLoadingMutex::IsLockShared

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 968 · function

```
bool FAsyncLoadingMutex::IsLockShared() const
```

Возвращает результат Mutex.IsLockShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает Mutex.IsLockShared()
```

<a id="sym-1239922"></a>

## FAsyncLoadingMutex::UnlockShared

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 973 · function

```
void FAsyncLoadingMutex::UnlockShared()
```

Передаёт управление Mutex.UnlockShared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 973–976

```
975 Вызывает Mutex.UnlockShared()
```

<a id="sym-1239923"></a>

## FLoadedPackageRef::FPublicExportMap::FPublicExportMap

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 995 · prototype

```
FLoadedPackageRef::FPublicExportMap::FPublicExportMap()
```

Явное объявление · строки 995–995

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1239924"></a>

## FLoadedPackageRef::FPublicExportMap::FPublicExportMap

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 997 · prototype

```
FLoadedPackageRef::FPublicExportMap::FPublicExportMap(const FPublicExportMap &)
```

Явное объявление · строки 997–997

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1239925"></a>

## FLoadedPackageRef::FPublicExportMap::FPublicExportMap

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 999 · function

```
FLoadedPackageRef::FPublicExportMap::FPublicExportMap(FPublicExportMap && Other)
```

AST · строки 999–1008

```
1001 Записывает в Allocation значение Other.Allocation
1002 Записывает в Capacity значение Other.Capacity
1003 Записывает в Count значение Other.Count
1004 Записывает в SingleItemValue значение Other.SingleItemValue
1005 Записывает в Other.Allocation значение nullptr
1006 Записывает в Other.Capacity значение 0
1007 Записывает в Other.Count значение 0
```

<a id="sym-1239926"></a>

## FLoadedPackageRef::FPublicExportMap::operator =

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1010 · prototype

```
FPublicExportMap & FLoadedPackageRef::FPublicExportMap::operator =(const FPublicExportMap &)
```

Явное объявление · строки 1010–1010

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1239927"></a>

## FLoadedPackageRef::FPublicExportMap::operator =

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1012 · function

```
FPublicExportMap & FLoadedPackageRef::FPublicExportMap::operator =(FPublicExportMap && Other)
```

Границы Ctags · строки 1012–1026

```
1014 Если (Capacity > 1)
1016   Вызывает FMemory::Free(Allocation)
1018 Записывает в Allocation значение Other.Allocation
1019 Записывает в Capacity значение Other.Capacity
1020 Записывает в Count значение Other.Count
1021 Записывает в SingleItemValue значение Other.SingleItemValue
1022 Записывает в Other.Allocation значение nullptr
1023 Записывает в Other.Capacity значение 0
1024 Записывает в Other.Count значение 0
1025 Возвращает *this
```

<a id="sym-1239928"></a>

## FLoadedPackageRef::FPublicExportMap::~FPublicExportMap

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1028 · function

```
FLoadedPackageRef::FPublicExportMap::~FPublicExportMap()
```

AST · строки 1028–1034

```
1030 Если (Capacity > 1)
1032   Вызывает FMemory::Free(Allocation)
```

<a id="sym-1239929"></a>

## FLoadedPackageRef::FPublicExportMap::Reserve

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1035 · function

```
void FLoadedPackageRef::FPublicExportMap::Reserve(int32 NewCapacity)
```

AST · строки 1035–1066

```
1037 Если (NewCapacity <= Capacity)
1039   Завершает вызов без значения
1042 Если (NewCapacity > 1)
1044   Объявляет — TArrayView<uint64> OldKeys = GetKeys();
1045   Объявляет — TArrayView<int32> OldValues = GetValues();
1046   Объявляет — const uint64 OldKeysSize = Capacity * sizeof(uint64);
1047   Объявляет — const uint64 NewKeysSize = NewCapacity * sizeof(uint64);
1048   Объявляет — const uint64 OldValuesSize = Capacity * sizeof(int32);
1049   Объявляет — const uint64 NewValuesSize = NewCapacity * sizeof(int32);
1050   Объявляет — const uint64 KeysToAddSize = NewKeysSize - OldKeysSize;
1051   Объявляет — const uint64 ValuesToAddSize = NewValuesSize - OldValuesSize;
1053   Объявляет — uint8* NewAllocation = reinterpret_cast<uint8*>(FMemory::Malloc(NewKeysSize + NewValuesSize));
1054   Вызывает FMemory::Memzero(NewAllocation, KeysToAddSize)
1055   Вызывает FMemory::Memcpy(NewAllocation + KeysToAddSize, OldKeys.GetData(), OldKeysSize)
1056   Вызывает FMemory::Memset(NewAllocation + NewKeysSize, 0xFF, ValuesToAddSize)
1057   Вызывает FMemory::Memcpy(NewAllocation + NewKeysSize + ValuesToAddSize, OldValues.GetData(), OldValuesSize)
1059   Если (Capacity > 1)
1061     Вызывает FMemory::Free(Allocation)
1063   Записывает в Allocation значение NewAllocation
1065 Записывает в Capacity значение NewCapacity
```

<a id="sym-1239930"></a>

## FLoadedPackageRef::FPublicExportMap::PreInsertPublicExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1068 · function

```
void FLoadedPackageRef::FPublicExportMap::PreInsertPublicExports(TConstArrayView<TConstArrayView<FExportMapEntry>> ExportLists)
```

AST · строки 1068–1212

```
1070 Если (Capacity <= 1)
1072   Объявляет — int32 PublicExportCount = 0;
1073   Объявляет — uint64 LastNewKeySeen = 0;
1074   Перебор — for (TConstArrayView<FExportMapEntry> Exports : ExportLists)
1076     Перебор — for (const FExportMapEntry& Entry : Exports)
1078       Если (Entry.PublicExportHash && !AsyncLoading2_ShouldSkipLoadingExport(Entry.FilterFlags))
1080         Операция — PublicExportCount++
1081         Записывает в LastNewKeySeen значение Entry.PublicExportHash
1086   Если (PublicExportCount == 0)
1088     Завершает вызов без значения
1094   Объявляет — const uint64 OldKey = Capacity == 1 ? SingleItemKey : 0;
1095   Объявляет — const int32 OldValue = Capacity == 1 ? SingleItemValue : InvalidValue;
1099   Записывает в Count значение 0
1101   Если (PublicExportCount == 1)
1103     Записывает в SingleItemKey значение LastNewKeySeen
1104     Записывает в SingleItemValue значение InvalidValue
1105     Записывает в Capacity значение 1
1107   Иначе
1109     Объявляет — const int32 NewCapacity = PublicExportCount;
1110     Объявляет — const uint64 NewKeysSize = NewCapacity * sizeof(uint64);
1111     Объявляет — const uint64 NewValuesSize = NewCapacity * sizeof(int32);
1112     Объявляет — uint8* NewAllocation = reinterpret_cast<uint8*>(FMemory::Malloc(NewKeysSize + NewValuesSize));
1114     Объявляет — TArrayView<uint64> NewKeys = MakeArrayView(reinterpret_cast<uint64*>(NewAllocation), NewCapacity);
1115     Объявляет — TArrayView<int32> NewValues = MakeArrayView(reinterpret_cast<int32*>(NewAllocation + sizeof(uint64) * NewCapacity), NewCapacity);
1116     Объявляет — int32 Index = 0;
1118     Перебор — for (TConstArrayView<FExportMapEntry> Exports : ExportLists)
1120       Перебор — for (const FExportMapEntry& Entry : Exports)
1122         Если (Entry.PublicExportHash && !AsyncLoading2_ShouldSkipLoadingExport(Entry.FilterFlags))
1124           Записывает в NewKeys[Index++] значение Entry.PublicExportHash
1129     Вызывает Algo::Sort(NewKeys)
1132     Вызывает FMemory::Memset(NewValues.GetData(), 0xFF, NewValues.NumBytes())
1133     Записывает в Allocation значение NewAllocation
1134     Записывает в Capacity значение NewCapacity
1140   Если (OldValue != InvalidValue)
1142     Вызывает Store(OldKey, OldValue)
1145 Иначе
1147   Вызывает check(Allocation)
1148   Объявляет — const int32 OldCapacity = Capacity;
1149   Объявляет — TArrayView<uint64> OldKeys = GetKeys();
1150   Объявляет — TArrayView<int32> OldValues = GetValues();
1151   Объявляет — TArray<uint64, TInlineAllocator<256>> KeysToAdd;
1152   Объявляет — int32 MaxKeysToAdd = 0;
1153   Перебор — for (TConstArrayView<FExportMapEntry> Exports : ExportLists)
1155     Обновляет MaxKeysToAdd операцией += с Exports.Num()
1157   Вызывает KeysToAdd.Reserve(MaxKeysToAdd)
1159   Перебор — for (TConstArrayView<FExportMapEntry> Exports : ExportLists)
1161     Перебор — for (const FExportMapEntry& Entry : Exports)
1163       Если (Entry.PublicExportHash && !AsyncLoading2_ShouldSkipLoadingExport(Entry.FilterFlags))
1165         Объявляет — int32 Index = Algo::LowerBound(OldKeys, Entry.PublicExportHash);
1166         Если (Index >= Capacity || OldKeys[Index] != Entry.PublicExportHash)
1168           Вызывает KeysToAdd.Add(Entry.PublicExportHash)
1177   Если (KeysToAdd.Num() > 0)
1180     Вызывает Algo::Sort(KeysToAdd)
1181     Объявляет — const int32 KeysToAddCount = KeysToAdd.Num();
1184     Объявляет — const int32 NewCapacity = OldCapacity + KeysToAddCount;
1185     Объявляет — const uint64 NewKeysSize = NewCapacity * sizeof(uint64);
1186     Объявляет — const uint64 NewValuesSize = NewCapacity * sizeof(int32);
1187     Объявляет — uint8* NewAllocation = reinterpret_cast<uint8*>(FMemory::Malloc(NewKeysSize + NewValuesSize));
1189     Объявляет — TArrayView<uint64> NewKeys = MakeArrayView(reinterpret_cast<uint64*>(NewAllocation), NewCapacity);
1190     Объявляет — TArrayView<int32> NewValues = MakeArrayView(reinterpret_cast<int32*>(NewAllocation + sizeof(uint64) * NewCapacity), NewCapacity);
1191     Цикл — for (int32 InsertIndex = 0, OldIndex = 0, ToAddIndex = 0; InsertIndex < NewCapacity; ++InsertIndex)
1193       Если (OldKeys.IsValidIndex(OldIndex) && (!KeysToAdd.IsValidIndex(ToAddIndex) || OldKeys[OldIndex] < KeysToAdd[ToAddIndex]))
1196         Записывает в NewKeys[InsertIndex] значение OldKeys[OldIndex]
1197         Записывает в NewValues[InsertIndex] значение OldValues[OldIndex]
1198         Операция — ++OldIndex
1200       Иначе
1202         Записывает в NewKeys[InsertIndex] значение KeysToAdd[ToAddIndex]
1203         Записывает в NewValues[InsertIndex] значение InvalidValue
1204         Операция — ++ToAddIndex
1207     Вызывает FMemory::Free(Allocation)
1208     Записывает в Allocation значение NewAllocation
1209     Записывает в Capacity значение NewCapacity
```

<a id="sym-1239931"></a>

## FLoadedPackageRef::FPublicExportMap::Store

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1214 · function

```
void FLoadedPackageRef::FPublicExportMap::Store(uint64 ExportHash,int32 ObjectIndex,int32 Index=INDEX_NONE)
```

AST · строки 1214–1258

```
1216 Вызывает checkf(ExportHash, TEXT("Invalid to store a hash of 0 in this map"))
1217 Вызывает checkf(ObjectIndex != InvalidValue, TEXT("Use Remove() instead"))
1219 Объявляет — TArrayView<uint64> Keys = GetKeys();
1220 Объявляет — TArrayView<int32> Values = GetValues();
1221 Если (Index == INDEX_NONE)
1223   Записывает в Index значение Algo::LowerBound(Keys, ExportHash)
1225 Если (Index < Capacity && Keys[Index] == ExportHash)
1228   Объявляет — int32& ExistingValue = Values[Index];
1232   Обновляет Count операцией += с ExistingValue == InvalidValue
1233   Записывает в ExistingValue значение ObjectIndex
1234   Завершает вызов без значения
1237 Если (Capacity == 0 || Keys[0] != 0)
1240   Вызывает Reserve(Capacity + 1)
1241   Записывает в Keys значение GetKeys()
1242   Записывает в Values значение GetValues()
1244 Иначе
1246   Операция — --Index
1249 Если (Index > 0)
1252   Вызывает FMemory::Memmove(Keys.GetData(), Keys.GetData() + 1, Index * sizeof(uint64))
1253   Вызывает FMemory::Memmove(Values.GetData(), Values.GetData() + 1, Index * sizeof(int32))
1255 Записывает в Keys[Index] значение ExportHash
1256 Записывает в Values[Index] значение ObjectIndex
1257 Операция — Count++
```

<a id="sym-1239932"></a>

## FLoadedPackageRef::FPublicExportMap::Remove

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1260 · function

```
bool FLoadedPackageRef::FPublicExportMap::Remove(uint64 ExportHash)
```

AST · строки 1260–1277

```
1262 Объявляет — TArrayView<uint64> Keys = GetKeys();
1263 Объявляет — int32 Index = Algo::LowerBound(Keys, ExportHash);
1264 Если (Index < Capacity && Keys[Index] == ExportHash)
1266   Объявляет — TArrayView<int32> Values = GetValues();
1267   Объявляет — int32& ExistingValue = Values[Index];
1269   Объявляет — const bool bRemovedValue = ExistingValue != InvalidValue;
1270   Обновляет Count операцией -= с bRemovedValue
1271   Записывает в ExistingValue значение InvalidValue
1273   Возвращает bRemovedValue
1276 Возвращает false
```

<a id="sym-1239933"></a>

## FLoadedPackageRef::FPublicExportMap::Find

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1280 · function

```
int32 FLoadedPackageRef::FPublicExportMap::Find(uint64 ExportHash,int32 * OutHashIndex=nullptr)
```

AST · строки 1280–1294

```
1282 Объявляет — TArrayView<uint64> Keys = GetKeys();
1283 Объявляет — int32 Index = Algo::LowerBound(Keys, ExportHash);
1284 Если (OutHashIndex)
1286   Записывает в *OutHashIndex значение Index
1288 Если (Index < Capacity && Keys[Index] == ExportHash)
1290   Объявляет — TArrayView<int32> Values = GetValues();
1291   Возвращает Values[Index]
1293 Возвращает InvalidValue
```

<a id="sym-1239934"></a>

## FLoadedPackageRef::FPublicExportMap::PinForGC

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1296 · function

```
bool FLoadedPackageRef::FPublicExportMap::PinForGC(TArray<int32> & OutUnreachableObjectIndices)
```

AST · строки 1296–1323

```
1298 Вызывает OutUnreachableObjectIndices.Reset()
1299 Объявляет — int ValidExportCount = 0;
1300 Перебор — for (int32& ObjectIndex : GetValues())
1302   Если (ObjectIndex >= 0)
1304     Объявляет — FUObjectItem* ObjectItem = GUObjectArray.IndexToObject(ObjectIndex);
1305     Если (!ObjectItem->IsUnreachable())
1307       Объявляет — UObject* Object = static_cast<UObject*>(ObjectItem->GetObject());
1308       Вызывает checkObject(Object, !ObjectItem->HasAnyFlags(EInternalObjectFlags::LoaderImport))
1309       Вызывает ObjectItem->SetFlags(EInternalObjectFlags::LoaderImport)
1310       Операция — ValidExportCount++
1312     Иначе
1314       Вызывает OutUnreachableObjectIndices.Reserve(Capacity)
1315       Вызывает OutUnreachableObjectIndices.Add(ObjectIndex)
1316       Записывает в ObjectIndex значение InvalidValue
1317       Операция — Count--
1321 Вызывает check(ValidExportCount == Count)
1322 Возвращает OutUnreachableObjectIndices.Num() == 0
```

<a id="sym-1239935"></a>

## FLoadedPackageRef::FPublicExportMap::UnpinForGC

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1325 · function

```
void FLoadedPackageRef::FPublicExportMap::UnpinForGC()
```

AST · строки 1325–1336

```
1327 Перебор — for (int32 ObjectIndex : GetValues())
1329   Если (ObjectIndex >= 0)
1331     Объявляет — UObject* Object = static_cast<UObject*>(GUObjectArray.IndexToObject(ObjectIndex)->GetObject());
1332     Вызывает checkObject(Object, Object->HasAnyInternalFlags(EInternalObjectFlags::LoaderImport))
1333     Вызывает Object->AtomicallyClearInternalFlags(EInternalObjectFlags::LoaderImport)
```

<a id="sym-1239936"></a>

## FLoadedPackageRef::FPublicExportMap::GetKeys

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1338 · function

```
TArrayView<uint64> FLoadedPackageRef::FPublicExportMap::GetKeys()
```

AST · строки 1338–1348

```
1340 Если (Capacity == 1)
1342   Возвращает MakeArrayView(&SingleItemKey, 1)
1344 Иначе
1346   Возвращает MakeArrayView(reinterpret_cast<uint64*>(Allocation), Capacity)
```

<a id="sym-1239937"></a>

## FLoadedPackageRef::FPublicExportMap::GetValues

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1350 · function

```
TArrayView<int32> FLoadedPackageRef::FPublicExportMap::GetValues()
```

AST · строки 1350–1360

```
1352 Если (Capacity == 1)
1354   Возвращает MakeArrayView(&SingleItemValue, 1)
1356 Иначе
1358   Возвращает MakeArrayView(reinterpret_cast<int32*>(Allocation + Capacity * sizeof(uint64)), Capacity)
```

<a id="sym-1239938"></a>

## FLoadedPackageRef::FPublicExportMap::FValueIterator::FValueIterator

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1367 · function

```
FLoadedPackageRef::FPublicExportMap::FValueIterator::FValueIterator(const TArrayView<int32> & Data)
```

AST · строки 1367–1376

```
1367 Инициализирует — : Array(Data), Pos(0)
1369 Объявляет — const int32 ArraySize = Array.Num();
1372 Цикл с условием — while (Pos < ArraySize && Array[Pos] == FPublicExportMap::InvalidValue)
1374   Операция — ++Pos
```

<a id="sym-1239939"></a>

## FLoadedPackageRef::FPublicExportMap::FValueIterator::operator ==

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1378 · function

```
bool FLoadedPackageRef::FPublicExportMap::FValueIterator::operator ==(const FValueIterator & Other) const
```

AST · строки 1378–1381

```
1380 Возвращает Pos == Other.Pos && Array.GetData() == Other.Array.GetData()
```

<a id="sym-1239940"></a>

## FLoadedPackageRef::FPublicExportMap::FValueIterator::operator !=

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1383 · function

```
bool FLoadedPackageRef::FPublicExportMap::FValueIterator::operator !=(const FValueIterator & Other) const
```

AST · строки 1383–1386

```
1385 Возвращает !(Pos == Other.Pos && Array.GetData() == Other.Array.GetData())
```

<a id="sym-1239941"></a>

## FLoadedPackageRef::FPublicExportMap::FValueIterator::operator bool

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1388 · function

```
FLoadedPackageRef::FPublicExportMap::FValueIterator::operator bool() const
```

Границы Ctags · строки 1388–1391

```
1390 Возвращает Pos < Array.Num()
```

<a id="sym-1239942"></a>

## FLoadedPackageRef::FPublicExportMap::FValueIterator::operator ++

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1393 · function

```
FValueIterator & FLoadedPackageRef::FPublicExportMap::FValueIterator::operator ++()
```

Границы Ctags · строки 1393–1401

```
1395 Объявляет — const int32 ArraySize = Array.Num();
1396 Тело цикла — do
1398   Операция — ++Pos
1396 Условие продолжения — (Pos < ArraySize && Array[Pos] == FPublicExportMap::InvalidValue)
1400 Возвращает *this
```

<a id="sym-1239943"></a>

## FLoadedPackageRef::FPublicExportMap::FValueIterator::operator *

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1403 · function

```
int32 FLoadedPackageRef::FPublicExportMap::FValueIterator::operator *()
```

Возвращает результат индексирования Array значением Pos. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

AST · строки 1403–1406

```
1405 Возвращает Array[Pos]
```

<a id="sym-1239944"></a>

## FLoadedPackageRef::FPublicExportMap::FValueIterator::RemoveCurrent

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1408 · function

```
void FLoadedPackageRef::FPublicExportMap::FValueIterator::RemoveCurrent()
```

AST · строки 1408–1411

```
1410 Записывает в Array[Pos] значение FPublicExportMap::InvalidValue
```

<a id="sym-1239945"></a>

## FLoadedPackageRef::FPublicExportMap::CreateValueIterator

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1414 · function

```
FValueIterator FLoadedPackageRef::FPublicExportMap::CreateValueIterator()
```

AST · строки 1414–1424

```
1416 Если (Capacity == 1)
1418   Возвращает FValueIterator{ MakeArrayView(&SingleItemValue, 1) }
1420 Иначе
1422   Возвращает FValueIterator{ MakeArrayView(reinterpret_cast<int32*>(Allocation + Capacity * sizeof(uint64)), Capacity) }
```

<a id="sym-1239946"></a>

## FLoadedPackageRef::FPublicExportMap::Num

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1426 · function

```
int32 FLoadedPackageRef::FPublicExportMap::Num() const
```

AST · строки 1426–1429

```
1428 Возвращает Count
```

<a id="sym-1239947"></a>

## FLoadedPackageRef::Reset

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1468 · function

```
void FLoadedPackageRef::Reset()
```

AST · строки 1468–1486

```
1470 Вызывает check(Mutex.IsLocked())
1471 Записывает в PublicExportMap значение FPublicExportMap()
1472 Записывает в OriginalPackageName значение FName()
1473 Записывает в PackageObjectIndex значение -1
1474 Записывает в PackageRefCount значение 0
1475 Ветка препроцессора — #if WITH_EDITOR
1476   Записывает в ExportCount значение -1
1478 Записывает в PackageHeaderExtension значение EPackageExtension::Unspecified
1479 Записывает в PackageLoader значение EPackageLoader::Unknown
1480 Записывает в bWasFullyLoaded значение false
1481 Записывает в bAreAllPublicExportsLoaded значение false
1482 Записывает в bIsNotInstalled значение false
1483 Записывает в bIsMissing значение false
1484 Записывает в bHasFailed значение false
1485 Записывает в bHasBeenLoadedDebug значение false
```

<a id="sym-1239948"></a>

## FLoadedPackageRef::AddRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1488 · function

```
void FLoadedPackageRef::AddRef()
```

AST · строки 1488–1492

```
1490 Вызывает check(GetRefCount() < TNumericLimits<decltype(RefCount.load())>::Max())
1491 Вызывает RefCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1239949"></a>

## FLoadedPackageRef::Release

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1494 · function

```
void FLoadedPackageRef::Release()
```

AST · строки 1494–1500

```
1496 Если (RefCount.fetch_sub(1, std::memory_order_relaxed) == 1)
1498   Операция — delete this
```

<a id="sym-1239950"></a>

## FLoadedPackageRef::GetRefCount

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1502 · function

```
int32 FLoadedPackageRef::GetRefCount() const
```

Возвращает результат RefCount.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1502–1505

```
1504 Возвращает RefCount.load(std::memory_order_relaxed)
```

<a id="sym-1239951"></a>

## FLoadedPackageRef::FLoadedPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1507 · prototype

```
FLoadedPackageRef::FLoadedPackageRef()
```

Явное объявление · строки 1507–1507

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1239952"></a>

## FLoadedPackageRef::FLoadedPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1509 · prototype

```
FLoadedPackageRef::FLoadedPackageRef(const FLoadedPackageRef & Other)
```

Явное объявление · строки 1509–1509

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1239953"></a>

## FLoadedPackageRef::FLoadedPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1510 · prototype

```
FLoadedPackageRef::FLoadedPackageRef(FLoadedPackageRef && Other)
```

Явное объявление · строки 1510–1510

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1239954"></a>

## FLoadedPackageRef::operator =

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1511 · prototype

```
FLoadedPackageRef & FLoadedPackageRef::operator =(const FLoadedPackageRef & Other)
```

Явное объявление · строки 1511–1511

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1239955"></a>

## FLoadedPackageRef::operator =

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1512 · prototype

```
FLoadedPackageRef & FLoadedPackageRef::operator =(FLoadedPackageRef && Other)
```

Явное объявление · строки 1512–1512

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1239956"></a>

## FLoadedPackageRef::AddPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1514 · function

```
void FLoadedPackageRef::AddPackageRef()
```

AST · строки 1514–1519

```
1516 Вызывает check(Mutex.IsLocked())
1517 Вызывает check(PackageRefCount < TNumericLimits<decltype(PackageRefCount)>::Max())
1518 Операция — ++PackageRefCount
```

<a id="sym-1239957"></a>

## FLoadedPackageRef::ReleasePackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1521 · function

```
void FLoadedPackageRef::ReleasePackageRef()
```

AST · строки 1521–1526

```
1523 Вызывает check(Mutex.IsLocked())
1524 Вызывает check(PackageRefCount > 0)
1525 Операция — --PackageRefCount
```

<a id="sym-1239958"></a>

## FLoadedPackageRef::GetPackageRefCount

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1528 · function

```
int32 FLoadedPackageRef::GetPackageRefCount() const
```

AST · строки 1528–1532

```
1530 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1531 Возвращает PackageRefCount
```

<a id="sym-1239959"></a>

## FLoadedPackageRef::GetOriginalPackageName

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1534 · function

```
FName FLoadedPackageRef::GetOriginalPackageName() const
```

AST · строки 1534–1538

```
1536 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1537 Возвращает OriginalPackageName
```

<a id="sym-1239960"></a>

## FLoadedPackageRef::HasPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1540 · function

```
bool FLoadedPackageRef::HasPackage() const
```

AST · строки 1540–1544

```
1542 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1543 Возвращает PackageObjectIndex >= 0
```

<a id="sym-1239961"></a>

## FLoadedPackageRef::HasErrors

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1546 · function

```
bool FLoadedPackageRef::HasErrors() const
```

AST · строки 1546–1550

```
1548 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1549 Возвращает bHasFailed || bIsMissing || bIsNotInstalled
```

<a id="sym-1239962"></a>

## FLoadedPackageRef::IsFailed

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1552 · function

```
bool FLoadedPackageRef::IsFailed() const
```

AST · строки 1552–1556

```
1554 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1555 Возвращает bHasFailed
```

<a id="sym-1239963"></a>

## FLoadedPackageRef::IsMissing

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1558 · function

```
bool FLoadedPackageRef::IsMissing() const
```

AST · строки 1558–1562

```
1560 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1561 Возвращает bIsMissing
```

<a id="sym-1239964"></a>

## FLoadedPackageRef::IsNotInstalled

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1564 · function

```
bool FLoadedPackageRef::IsNotInstalled() const
```

AST · строки 1564–1568

```
1566 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1567 Возвращает bIsNotInstalled
```

<a id="sym-1239965"></a>

## FLoadedPackageRef::GetPackageLoader

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1570 · function

```
EPackageLoader FLoadedPackageRef::GetPackageLoader() const
```

AST · строки 1570–1574

```
1572 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1573 Возвращает PackageLoader
```

<a id="sym-1239966"></a>

## FLoadedPackageRef::GetPackageHeaderExtension

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1576 · function

```
EPackageExtension FLoadedPackageRef::GetPackageHeaderExtension() const
```

AST · строки 1576–1580

```
1578 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1579 Возвращает PackageHeaderExtension
```

<a id="sym-1239967"></a>

## FLoadedPackageRef::GetPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1582 · function

```
UPackage * FLoadedPackageRef::GetPackage() const
```

AST · строки 1582–1590

```
1584 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1585 Если (HasPackage())
1587   Возвращает static_cast<UPackage*>(GUObjectArray.IndexToObject(PackageObjectIndex)->GetObject())
1589 Возвращает nullptr
```

<a id="sym-1239968"></a>

## FLoadedPackageRef::SetPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1592 · function

```
void FLoadedPackageRef::SetPackage(UPackage * InPackage)
```

AST · строки 1592–1611

```
1594 Вызывает check(Mutex.IsLocked())
1595 Вызывает check(!bWasFullyLoaded)
1596 Вызывает check(!bAreAllPublicExportsLoaded)
1597 Вызывает check(!bIsMissing)
1598 Вызывает check(!bIsNotInstalled)
1599 Вызывает check(!bHasFailed)
1600 Вызывает check(!HasPackage())
1601 Если (InPackage)
1603   Записывает в PackageObjectIndex значение GUObjectArray.ObjectToIndex(InPackage)
1604   Записывает в OriginalPackageName значение InPackage->GetFName()
1606 Иначе
1608   Записывает в PackageObjectIndex значение -1
1609   Записывает в OriginalPackageName значение FName()
```

<a id="sym-1239969"></a>

## FLoadedPackageRef::RemoveUnreferencedObsoletePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1613 · function

```
void FLoadedPackageRef::RemoveUnreferencedObsoletePackage()
```

AST · строки 1613–1617

```
1615 Вызывает check(PackageRefCount == 0)
1616 Вызывает Reset()
```

<a id="sym-1239970"></a>

## FLoadedPackageRef::ReplaceReferencedRenamedPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1619 · function

```
void FLoadedPackageRef::ReplaceReferencedRenamedPackage(UPackage * NewPackage)
```

AST · строки 1619–1631

```
1621 Вызывает check(Mutex.IsLocked())
1624 Записывает в bWasFullyLoaded значение false
1625 Записывает в bAreAllPublicExportsLoaded значение false
1626 Записывает в bIsMissing значение false
1627 Записывает в bHasFailed значение false
1628 Записывает в bHasBeenLoadedDebug значение false
1629 Записывает в PackageObjectIndex значение GUObjectArray.ObjectToIndex(NewPackage)
1630 Записывает в OriginalPackageName значение NewPackage->GetFName()
```

<a id="sym-1239971"></a>

## FLoadedPackageRef::AreAllPublicExportsLoaded

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1633 · function

```
bool FLoadedPackageRef::AreAllPublicExportsLoaded() const
```

AST · строки 1633–1637

```
1635 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1636 Возвращает bAreAllPublicExportsLoaded && OriginalPackageName == GetPackage()->GetFName()
```

<a id="sym-1239972"></a>

## FLoadedPackageRef::SetAllPublicExportsLoaded

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1639 · function

```
void FLoadedPackageRef::SetAllPublicExportsLoaded(bool bSnapshotExportCount)
```

AST · строки 1639–1656

```
1641 Вызывает check(Mutex.IsLocked())
1642 Вызывает check(!bIsMissing)
1643 Вызывает check(!bIsNotInstalled)
1644 Вызывает check(!bHasFailed)
1645 Вызывает check(HasPackage())
1646 Записывает в bIsMissing значение false
1647 Записывает в bWasFullyLoaded значение true
1648 Записывает в bAreAllPublicExportsLoaded значение true
1649 Записывает в bHasBeenLoadedDebug значение true
1650 Ветка препроцессора — #if WITH_EDITOR
1651   Если (bSnapshotExportCount)
1653     Записывает в ExportCount значение PublicExportMap.Num()
```

<a id="sym-1239973"></a>

## FLoadedPackageRef::SetIsMissingPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1658 · function

```
void FLoadedPackageRef::SetIsMissingPackage()
```

AST · строки 1658–1667

```
1660 Вызывает check(Mutex.IsLocked())
1661 Вызывает check(!bWasFullyLoaded)
1662 Вызывает check(!bAreAllPublicExportsLoaded)
1663 Вызывает check(!HasPackage())
1664 Записывает в bIsMissing значение true
1665 Записывает в bWasFullyLoaded значение false
1666 Записывает в bAreAllPublicExportsLoaded значение false
```

<a id="sym-1239974"></a>

## FLoadedPackageRef::SetIsNotInstalledPackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1669 · function

```
void FLoadedPackageRef::SetIsNotInstalledPackage()
```

AST · строки 1669–1678

```
1671 Вызывает check(Mutex.IsLocked())
1672 Вызывает check(!bWasFullyLoaded)
1673 Вызывает check(!bAreAllPublicExportsLoaded)
1674 Вызывает check(!HasPackage())
1675 Записывает в bIsNotInstalled значение true
1676 Записывает в bWasFullyLoaded значение false
1677 Записывает в bAreAllPublicExportsLoaded значение false
```

<a id="sym-1239975"></a>

## FLoadedPackageRef::ClearErrorFlags

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1680 · function

```
void FLoadedPackageRef::ClearErrorFlags()
```

AST · строки 1680–1686

```
1682 Вызывает check(Mutex.IsLocked())
1683 Записывает в bIsNotInstalled значение false
1684 Записывает в bIsMissing значение false
1685 Записывает в bHasFailed значение false
```

<a id="sym-1239976"></a>

## FLoadedPackageRef::SetHasFailed

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1688 · function

```
void FLoadedPackageRef::SetHasFailed()
```

AST · строки 1688–1692

```
1690 Вызывает check(Mutex.IsLocked())
1691 Записывает в bHasFailed значение true
```

<a id="sym-1239977"></a>

## FLoadedPackageRef::GetPublicExportObjectIndices

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1694 · function

```
FPublicExportMap::FValueIterator FLoadedPackageRef::GetPublicExportObjectIndices()
```

AST · строки 1694–1698

```
1696 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1697 Возвращает PublicExportMap.CreateValueIterator()
```

<a id="sym-1239978"></a>

## FLoadedPackageRef::PreInsertPublicExports

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1701 · function

```
void FLoadedPackageRef::PreInsertPublicExports(TConstArrayView<TConstArrayView<FExportMapEntry>> Exports)
```

AST · строки 1701–1705

```
1703 Вызывает check(Mutex.IsLocked())
1704 Вызывает PublicExportMap.PreInsertPublicExports(Exports)
```

<a id="sym-1239979"></a>

## FLoadedPackageRef::StorePublicExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1707 · function

```
void FLoadedPackageRef::StorePublicExport(uint64 ExportHash,int32 HashIndex,UObject * Object)
```

AST · строки 1707–1711

```
1709 Вызывает check(Mutex.IsLocked())
1710 Вызывает PublicExportMap.Store(ExportHash, GUObjectArray.ObjectToIndex(Object), HashIndex)
```

<a id="sym-1239980"></a>

## FLoadedPackageRef::RemovePublicExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1713 · function

```
void FLoadedPackageRef::RemovePublicExport(uint64 ExportHash,FName ObjectName=NAME_None)
```

AST с фрагментами · строки 1713–1724

```
1715 Вызывает check(Mutex.IsLocked())
1716 Вызывает check(!bIsMissing)
1717 Вызывает check(!bIsNotInstalled)
1718 Вызывает check(HasPackage())
1719 Если (PublicExportMap.Remove(ExportHash))
1721   Вызывает UE_LOG(LogStreaming, VeryVerbose, TEXT("Package %s got its export %" UINT64_X_FMT " removed %s"), *GetPackage()->GetPathName(), ExportHash, *ObjectName.ToString())
1722   Записывает в bAreAllPublicExportsLoaded значение false
```

<a id="sym-1239981"></a>

## FLoadedPackageRef::GetPublicExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1726 · function

```
UObject * FLoadedPackageRef::GetPublicExport(uint64 ExportHash,int32 * OutHashIndex=nullptr)
```

AST · строки 1726–1735

```
1728 Вызывает check(Mutex.IsLocked() || Mutex.IsLockShared())
1729 Объявляет — int32 ObjectIndex = PublicExportMap.Find(ExportHash, OutHashIndex);
1730 Если (ObjectIndex >= 0)
1732   Возвращает static_cast<UObject*>(GUObjectArray.IndexToObject(ObjectIndex)->GetObject())
1734 Возвращает nullptr
```

<a id="sym-1239982"></a>

## FLoadedPackageRef::PinPublicExportsForGC

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1737 · function

```
void FLoadedPackageRef::PinPublicExportsForGC(TArray<int32> & OutUnreachableObjectIndices)
```

AST · строки 1737–1765

```
1739 Вызывает check(Mutex.IsLocked())
1740 Объявляет — UPackage* Package = GetPackage();
1741 Вызывает UE_ASYNC_UPACKAGE_DEBUG(Package)
1743 Если (GUObjectArray.IsDisregardForGC(Package))
1745   Завершает вызов без значения
1751 Если (!PublicExportMap.PinForGC(OutUnreachableObjectIndices))
1753   Записывает в bAreAllPublicExportsLoaded значение false
1755 Ветка препроцессора — #if WITH_EDITOR
1757   Если (GReloadPackagesWithGCedExports && bAreAllPublicExportsLoaded && ExportCount > PublicExportMap.Num())
1759     Вызывает UE_LOGF(LogStreaming, Log, "Reloading %ls because %d on %d exports were GCed since it was loaded", *Package->GetPathName(), ExportCount - PublicExportMap.Num(), ExportCount)
1760     Записывает в bAreAllPublicExportsLoaded значение false
1763 Вызывает checkObject(Package, !Package->HasAnyInternalFlags(EInternalObjectFlags::LoaderImport))
1764 Вызывает Package->SetInternalFlags(EInternalObjectFlags::LoaderImport)
```

<a id="sym-1239983"></a>

## FLoadedPackageRef::UnpinPublicExportsForGC

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1767 · function

```
void FLoadedPackageRef::UnpinPublicExportsForGC()
```

AST · строки 1767–1780

```
1769 Вызывает check(Mutex.IsLocked())
1770 Объявляет — UPackage* Package = GetPackage();
1771 Вызывает UE_ASYNC_UPACKAGE_DEBUG(Package)
1773 Если (GUObjectArray.IsDisregardForGC(Package))
1775   Завершает вызов без значения
1777 Вызывает PublicExportMap.UnpinForGC()
1778 Вызывает checkObject(Package, Package->HasAnyInternalFlags(EInternalObjectFlags::LoaderImport))
1779 Вызывает Package->AtomicallyClearInternalFlags(EInternalObjectFlags::LoaderImport)
```

<a id="sym-1239984"></a>

## FLoadedPackageCellsRef::FLoadedPackageCellsRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1793 · function

```
FLoadedPackageCellsRef::FLoadedPackageCellsRef(EInPlace)
```

AST · строки 1793–1793

```
1793 Пустое тело функции.
```

<a id="sym-1239985"></a>

## FLoadedPackageCellsRef::RemoveUnreferencedObsoletePackage

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1795 · function

```
void FLoadedPackageCellsRef::RemoveUnreferencedObsoletePackage()
```

AST · строки 1795–1799

```
1797 Объявляет — UE::TUniqueLock Lock(Mutex);
1798 Вызывает PublicExportMap.Empty()
```

<a id="sym-1239986"></a>

## FLoadedPackageCellsRef::StorePublicCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1801 · function

```
void FLoadedPackageCellsRef::StorePublicCellExport(uint64 ExportHash,Verse::VCell * Cell)
```

AST · строки 1801–1810

```
1803 Вызывает check(bPinned)
1804 Объявляет — UE::TUniqueLock Lock(Mutex);
1805 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1806   Объявляет — Verse::FRunningContext Context = Verse::FRunningContextPromise{};
1807   Вызывает Context.RunWriteBarrier(Cell)
1809 Вызывает PublicExportMap.Add(ExportHash, Cell)
```

<a id="sym-1239987"></a>

## FLoadedPackageCellsRef::GetPublicCellExport

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1812 · function

```
Verse::VCell * FLoadedPackageCellsRef::GetPublicCellExport(uint64 ExportHash) const
```

AST · строки 1812–1817

```
1814 Вызывает check(bPinned)
1815 Объявляет — UE::TUniqueLock Lock(Mutex);
1816 Возвращает PublicExportMap.FindRef(ExportHash)
```

<a id="sym-1239988"></a>

## FLoadedPackageCellsRef::PinPublicCellExportsForGC

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1819 · function

```
void FLoadedPackageCellsRef::PinPublicCellExportsForGC()
```

AST · строки 1819–1837

```
1821 Объявляет — UE::TUniqueLock Lock(Mutex);
1822 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1823   Объявляет — Verse::FRunningContext Context = Verse::FRunningContextPromise{};
1824   Цикл — for (auto It = PublicExportMap.CreateIterator(); It; ++It)
1826     Если (Verse::VCell* Cell = Context.RunWeakReadBarrier(It->Value))
1828       Вызывает Context.RunWriteBarrier(Cell)
1830     Иначе
1832       Вызывает It.RemoveCurrent()
1836 Вызывает bPinned.store(true, std::memory_order_release)
```

<a id="sym-1239989"></a>

## FLoadedPackageCellsRef::UnpinPublicCellExportsForGC

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1839 · function

```
void FLoadedPackageCellsRef::UnpinPublicCellExportsForGC()
```

Передаёт управление bPinned.store с аргументами false, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 1839–1842

```
1841 Вызывает bPinned.store(false, std::memory_order_release)
```

<a id="sym-1239990"></a>

## FCookedScriptObjectsDebug::LoadDebugData

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1868 · prototype

```
void FCookedScriptObjectsDebug::LoadDebugData()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240419)

<a id="sym-1239991"></a>

## FCookedScriptObjectsDebug::GetPathNameInternal

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1869 · prototype

```
void FCookedScriptObjectsDebug::GetPathNameInternal(const TPair<FMinimalName,FPackageObjectIndex> & Entry,FStringBuilderBase & PathName,int32 & NumParts) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240423)

<a id="sym-1239992"></a>

## FCookedScriptObjectsDebug::FCookedScriptObjectsDebug

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1871 · prototype

```
FCookedScriptObjectsDebug::FCookedScriptObjectsDebug()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240416)

<a id="sym-1239993"></a>

## FCookedScriptObjectsDebug::~FCookedScriptObjectsDebug

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1872 · prototype

```
FCookedScriptObjectsDebug::~FCookedScriptObjectsDebug()
```

[Разбор связанной реализации](symbols-1241.md#sym-1240417)

<a id="sym-1239994"></a>

## FCookedScriptObjectsDebug::IsEnabled

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1873 · function

```
bool FCookedScriptObjectsDebug::IsEnabled() const
```

AST · строки 1873–1873

```
1873 Возвращает Objects.Num() > 0
```

<a id="sym-1239995"></a>

## FCookedScriptObjectsDebug::TrimDebugData

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1874 · prototype

```
void FCookedScriptObjectsDebug::TrimDebugData(const TAsyncLoadingStripedMap<4,FPackageObjectIndex,UObject * > & RuntimeScriptObjects)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240420)

<a id="sym-1239996"></a>

## FCookedScriptObjectsDebug::OnCompiledInUObjectsRegistered

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1875 · prototype

```
void FCookedScriptObjectsDebug::OnCompiledInUObjectsRegistered(FName,ECompiledInUObjectsRegisteredStatus Status)
```

[Разбор связанной реализации](symbols-1241.md#sym-1240418)

<a id="sym-1239997"></a>

## FCookedScriptObjectsDebug::GetPathName

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1876 · prototype

```
FString FCookedScriptObjectsDebug::GetPathName(FPackageObjectIndex Index) const
```

[Разбор связанной реализации](symbols-1241.md#sym-1240424)

<a id="sym-1239998"></a>

## FLockedPackageRef::FLockedPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1886 · prototype

```
FLockedPackageRef::FLockedPackageRef(const FLockedPackageRef &)
```

Явное объявление · строки 1886–1886

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1239999"></a>

## FLockedPackageRef::operator =

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1887 · prototype

```
FLockedPackageRef & FLockedPackageRef::operator =(const FLockedPackageRef &)
```

Явное объявление · строки 1887–1887

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1240000"></a>

## FLockedPackageRef::FLockedPackageRef

Source/Runtime/CoreUObject/Private/Serialization/AsyncLoading2.cpp, строка 1889 · function

```
FLockedPackageRef::FLockedPackageRef(FLockedPackageRef && Other)
```

AST · строки 1889–1893

```
1891 Записывает в PackageRef значение Other.PackageRef
1892 Записывает в Other.PackageRef значение nullptr
```

