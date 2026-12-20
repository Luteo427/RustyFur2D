# Записи 88001–89000

[По модулям](README.md) · [Предыдущий том](symbols-0088.md) · [Следующий том](symbols-0090.md)

<a id="sym-88001"></a>

## UPoseSearchLibrary::IsAnimationAssetLooping

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 290 · prototype

```
UE_API void UPoseSearchLibrary::IsAnimationAssetLooping(const UObject * Asset,bool & bIsAssetLooping)
```

[Разбор связанной реализации](symbols-0087.md#sym-86601)

<a id="sym-88002"></a>

## UPoseSearchLibrary::GetDatabaseTags

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 293 · prototype

```
UE_API void UPoseSearchLibrary::GetDatabaseTags(const UPoseSearchDatabase * Database,TArray<FName> & Tags)
```

[Разбор связанной реализации](symbols-0087.md#sym-86602)

<a id="sym-88003"></a>

## UPoseSearchLibrary::ClearPoseSearchDatabasesManagement

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 296 · prototype

```
UE_API void UPoseSearchLibrary::ClearPoseSearchDatabasesManagement()
```

[Разбор связанной реализации](symbols-0087.md#sym-86613)

<a id="sym-88004"></a>

## UPoseSearchLibrary::GetActor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 299 · prototype

```
UE_API const AActor * UPoseSearchLibrary::GetActor(const FPoseSearchBlueprintResult & Result)
```

[Разбор связанной реализации](symbols-0087.md#sym-86614)

<a id="sym-88005"></a>

## UPoseSearchLibrary::GetActorForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchLibrary.h, строка 302 · prototype

```
UE_API const AActor * UPoseSearchLibrary::GetActorForRole(const FPoseSearchBlueprintResult & Result,const FName & Role)
```

[Разбор связанной реализации](symbols-0087.md#sym-86615)

<a id="sym-88006"></a>

## UE::PoseSearch::FMirrorDataCache::FMirrorDataCache

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchMirrorDataCache.h, строка 19 · prototype

```
UE_API UE::PoseSearch::FMirrorDataCache::FMirrorDataCache()
```

[Разбор связанной реализации](symbols-0087.md#sym-86616)

<a id="sym-88007"></a>

## UE::PoseSearch::FMirrorDataCache::FMirrorDataCache

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchMirrorDataCache.h, строка 21 · prototype

```
UE_API UE::PoseSearch::FMirrorDataCache::FMirrorDataCache(const UMirrorDataTable * InMirrorDataTable)
```

[Разбор связанной реализации](symbols-0087.md#sym-86617)

Комментарий исходника

```
fast initialization to mirror only the root bone
```

<a id="sym-88008"></a>

## UE::PoseSearch::FMirrorDataCache::FMirrorDataCache

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchMirrorDataCache.h, строка 22 · prototype

```
UE_API UE::PoseSearch::FMirrorDataCache::FMirrorDataCache(const UMirrorDataTable * InMirrorDataTable,const FBoneContainer & BoneContainer)
```

[Разбор связанной реализации](symbols-0087.md#sym-86618)

<a id="sym-88009"></a>

## UE::PoseSearch::FMirrorDataCache::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchMirrorDataCache.h, строка 25 · prototype

```
UE_API void UE::PoseSearch::FMirrorDataCache::Init(const UMirrorDataTable * InMirrorDataTable)
```

[Разбор связанной реализации](symbols-0087.md#sym-86619)

Комментарий исходника

```
fast initialization to mirror only the root bone
```

<a id="sym-88010"></a>

## UE::PoseSearch::FMirrorDataCache::Init

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchMirrorDataCache.h, строка 26 · prototype

```
UE_API void UE::PoseSearch::FMirrorDataCache::Init(const UMirrorDataTable * InMirrorDataTable,const FBoneContainer & BoneContainer)
```

[Разбор связанной реализации](symbols-0087.md#sym-86620)

<a id="sym-88011"></a>

## UE::PoseSearch::FMirrorDataCache::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchMirrorDataCache.h, строка 27 · prototype

```
UE_API void UE::PoseSearch::FMirrorDataCache::Reset()
```

[Разбор связанной реализации](symbols-0087.md#sym-86621)

<a id="sym-88012"></a>

## UE::PoseSearch::FMirrorDataCache::MirrorTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchMirrorDataCache.h, строка 29 · prototype

```
UE_API FTransform UE::PoseSearch::FMirrorDataCache::MirrorTransform(const FTransform & InTransform) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86622)

<a id="sym-88013"></a>

## UE::PoseSearch::FMirrorDataCache::MirrorPose

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchMirrorDataCache.h, строка 30 · prototype

```
UE_API void UE::PoseSearch::FMirrorDataCache::MirrorPose(FCompactPose & Pose) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86623)

<a id="sym-88014"></a>

## UE::PoseSearch::FMirrorDataCache::GetMirrorDataTable

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchMirrorDataCache.h, строка 31 · function

```
const UMirrorDataTable * UE::PoseSearch::FMirrorDataCache::GetMirrorDataTable() const
```

Возвращает результат MirrorDataTable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает MirrorDataTable.Get()
```

<a id="sym-88015"></a>

## UPoseSearchNormalizationSet::AddUniqueDatabases

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchNormalizationSet.h, строка 25 · prototype

```
UE_API void UPoseSearchNormalizationSet::AddUniqueDatabases(TArray<const UPoseSearchDatabase * > & UniqueDatabases) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86630)

<a id="sym-88016"></a>

## UE::PoseSearch::FDatabasePoseIdx::FDatabasePoseIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 30 · prototype

```
UE::PoseSearch::FDatabasePoseIdx::FDatabasePoseIdx()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88017"></a>

## UE::PoseSearch::FDatabasePoseIdx::IsValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 31 · function

```
bool UE::PoseSearch::FDatabasePoseIdx::IsValid() const
```

AST · строки 31–31

```
31 Возвращает PoseIdx != INDEX_NONE && Database != nullptr
```

<a id="sym-88018"></a>

## UE::PoseSearch::FDatabasePoseIdx::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 32 · function

```
bool UE::PoseSearch::FDatabasePoseIdx::operator ==(const FDatabasePoseIdx & Other) const
```

AST · строки 32–32

```
32 Возвращает PoseIdx == Other.PoseIdx && Database == Other.Database
```

<a id="sym-88019"></a>

## UE::PoseSearch::FDatabasePoseIdx::GetSearchIndexAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 34 · prototype

```
UE_API const FSearchIndexAsset * UE::PoseSearch::FDatabasePoseIdx::GetSearchIndexAsset(bool bMandatory=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86631)

<a id="sym-88020"></a>

## UE::PoseSearch::FDatabasePoseIdx::GetCurrentResultAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 36 · prototype

```
UE_API const UAnimationAsset * UE::PoseSearch::FDatabasePoseIdx::GetCurrentResultAnimationAsset() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86632)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88021"></a>

## UE::PoseSearch::FDatabasePoseIdx::GetCurrentResultAnimationAsset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 38 · prototype

```
UE_API const UAnimationAsset * UE::PoseSearch::FDatabasePoseIdx::GetCurrentResultAnimationAsset(const FRole & Role) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86633)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88022"></a>

## UE::PoseSearch::FSearchResult::FSearchResult

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 66 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::PoseSearch::FSearchResult::FSearchResult()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88023"></a>

## UE::PoseSearch::FSearchResult::FSearchResult

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 67 · prototype

```
UE::PoseSearch::FSearchResult::FSearchResult(const FSearchResult & Other)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88024"></a>

## UE::PoseSearch::FSearchResult::FSearchResult

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 68 · prototype

```
UE::PoseSearch::FSearchResult::FSearchResult(FSearchResult && Other)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88025"></a>

## UE::PoseSearch::FSearchResult::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 69 · prototype

```
FSearchResult & UE::PoseSearch::FSearchResult::operator =(const FSearchResult & Other)
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-88026"></a>

## UE::PoseSearch::FSearchResult::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 70 · prototype

```
FSearchResult & UE::PoseSearch::FSearchResult::operator =(FSearchResult && Other)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-88027"></a>

## UE::PoseSearch::FSearchResult::IsAssetTimeValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 72 · function

```
bool UE::PoseSearch::FSearchResult::IsAssetTimeValid(float AssetTime)
```

Результат определяет оператор != для левого операнда AssetTime и правого операнда MAX_flt.

AST · строки 72–72

```
72 Возвращает AssetTime != MAX_flt
```

<a id="sym-88028"></a>

## UE::PoseSearch::FSearchResult::IsAssetTimeValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 73 · function

```
bool UE::PoseSearch::FSearchResult::IsAssetTimeValid() const
```

Возвращает результат IsAssetTimeValid с аргументами AssetTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает IsAssetTimeValid(AssetTime)
```

<a id="sym-88029"></a>

## UE::PoseSearch::FSearchResult::GetAssetTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 74 · function

```
float UE::PoseSearch::FSearchResult::GetAssetTime() const
```

AST · строки 74–74

```
74 Вызывает check(IsAssetTimeValid(AssetTime))
74 Возвращает AssetTime
```

<a id="sym-88030"></a>

## UE::PoseSearch::FSearchResult::SetAssetTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 75 · function

```
void UE::PoseSearch::FSearchResult::SetAssetTime(float InAssetTime)
```

AST · строки 75–75

```
75 Вызывает check(IsAssetTimeValid(InAssetTime))
75 Записывает в AssetTime значение InAssetTime
```

<a id="sym-88031"></a>

## UE::PoseSearch::FSearchResult::UpdateWithNormalizedTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 82 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::PoseSearch::FSearchResult::UpdateWithNormalizedTime(float NormalizedTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86635)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
Attempts to set the internal state to match the provided asset time including updating the internal DbPoseIdx.
If the provided asset time is out of bounds for the currently playing asset then this function will reset the
state back to the default state.
```

<a id="sym-88032"></a>

## UE::PoseSearch::FSearchResult::UpdateWithRealTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 85 · prototype

```
void UE::PoseSearch::FSearchResult::UpdateWithRealTime(float RealTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86636)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88033"></a>

## UE::PoseSearch::FSearchResult::DebugValidate

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 88 · prototype

```
bool UE::PoseSearch::FSearchResult::DebugValidate() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86634)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88034"></a>

## UE::PoseSearch::FSearchResult::IsEventSearchResult

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 91 · function

```
bool UE::PoseSearch::FSearchResult::IsEventSearchResult() const
```

Результат определяет оператор != для левого операнда EventPoseIdx и правого операнда INDEX_NONE.

AST · строки 91–94

```
93 Возвращает EventPoseIdx != INDEX_NONE
```

<a id="sym-88035"></a>

## UE::PoseSearch::FSearchResult::IsEventSearchFromTag

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 98 · prototype

```
bool UE::PoseSearch::FSearchResult::IsEventSearchFromTag(const FGameplayTag & EventTag) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86637)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
returns true if EventPoseIdx is from the input EventTag
```

<a id="sym-88036"></a>

## UE::PoseSearch::FSearchResult::CalculateTimeToEvent

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 101 · prototype

```
float UE::PoseSearch::FSearchResult::CalculateTimeToEvent() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86638)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88037"></a>

## UE::PoseSearch::FSearchResult::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 103 · function

```
void UE::PoseSearch::FSearchResult::Reset()
```

AST · строки 103–103

```
103 Записывает в *this значение FSearchResult()
```

<a id="sym-88038"></a>

## UE::PoseSearch::FSearchResult::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 105 · function

```
bool UE::PoseSearch::FSearchResult::operator ==(const FSearchResult & Other) const
```

AST с фрагментами · строки 105–115

```
108 Возвращает static_cast<const FDatabasePoseIdx&>(*this) == static_cast<const FDatabasePoseIdx&>(Other) && PoseCost == Other.PoseCost && EventPoseIdx == Other.EventPoseIdx && PRAGMA_DISABLE_DEPRECATION_WARNINGS AssetTime == Other.AssetTime && PRAGMA_ENABLE_DEPRECATION_WARNINGS bIsContinuingPoseSearch == Other.bIsContinuingPoseSearch
```

<a id="sym-88039"></a>

## UE::PoseSearch::FSearchResult::InitFrom

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 118 · prototype

```
UE_API void UE::PoseSearch::FSearchResult::InitFrom(const FPoseSearchBlueprintResult & BlueprintResult)
```

[Разбор связанной реализации](symbols-0087.md#sym-86639)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88040"></a>

## UE::PoseSearch::FSearchResults::__anon05ac3ae00102

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 125 · function

```
UE::PoseSearch::FSearchResults::__anon05ac3ae00102(const FSearchResult& SearchResult)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — []
125 Пустое тело функции.
```

<a id="sym-88041"></a>

## UE::PoseSearch::FSearchResults::__anon05ac3ae00202

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 126 · function

```
UE::PoseSearch::FSearchResults::__anon05ac3ae00202()
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Пустое тело функции.
```

<a id="sym-88042"></a>

## UE::PoseSearch::FSearchResults::__anon05ac3ae00302

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 127 · function

```
UE::PoseSearch::FSearchResults::__anon05ac3ae00302()
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает FSearchResult()
```

<a id="sym-88043"></a>

## UE::PoseSearch::FSearchResults::__anon05ac3ae00402

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 128 · function

```
UE::PoseSearch::FSearchResults::__anon05ac3ae00402(float)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — []
128 Возвращает true
```

<a id="sym-88044"></a>

## UE::PoseSearch::FSearchResults::__anon05ac3ae00502

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 129 · function

```
UE::PoseSearch::FSearchResults::__anon05ac3ae00502(const TFunctionRef<bool(FSearchResult& SearchResult)>)
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — []
129 Возвращает true
```

<a id="sym-88045"></a>

## UE::PoseSearch::FSearchResults::FSearchResults

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 124 · function

```
UE::PoseSearch::FSearchResults::FSearchResults()
```

AST · строки 124–131

```
125 Инициализирует — : UpdateWith([](const FSearchResult& SearchResult) {}) , FinalizeResults([]() {}) , GetBestResult([]() { return FSearchResult(); }) , ShouldPerformSearch([](float) { return true; }) , IterateOverSearchResults([](const TFunctionRef<bool(FSearchResult& SearchResult)>) { return true; })
130 Пустое тело функции.
```

<a id="sym-88046"></a>

## UE::PoseSearch::FSearchResults::~FSearchResults

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 133 · prototype

```
UE::PoseSearch::FSearchResults::~FSearchResults()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88047"></a>

## UE::PoseSearch::FSearchResults::FSearchResults

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 135 · prototype

```
UE::PoseSearch::FSearchResults::FSearchResults(const FSearchResults & Other)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-88048"></a>

## UE::PoseSearch::FSearchResults::FSearchResults

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 136 · prototype

```
UE::PoseSearch::FSearchResults::FSearchResults(FSearchResult && Other)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-88049"></a>

## UE::PoseSearch::FSearchResults::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 137 · prototype

```
FSearchResults & UE::PoseSearch::FSearchResults::operator =(const FSearchResults & Other)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-88050"></a>

## UE::PoseSearch::FSearchResults::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 138 · prototype

```
FSearchResults & UE::PoseSearch::FSearchResults::operator =(FSearchResults && Other)
```

Явное объявление · строки 138–138

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-88051"></a>

## UE::PoseSearch::FSearchResults_Single::FSearchResults_Single

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 156 · prototype

```
UE_API UE::PoseSearch::FSearchResults_Single::FSearchResults_Single()
```

[Разбор связанной реализации](symbols-0087.md#sym-86640)

<a id="sym-88052"></a>

## UE::PoseSearch::FSearchResults_Multi::FSearchResults_Multi

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 165 · prototype

```
UE::PoseSearch::FSearchResults_Multi::FSearchResults_Multi(int32 InMaxNumberOfWantedResults=1)
```

[Разбор связанной реализации](symbols-0087.md#sym-86646)

<a id="sym-88053"></a>

## UE::PoseSearch::FSearchResults_AssetBests::FSearchResults_AssetBests

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 177 · prototype

```
UE::PoseSearch::FSearchResults_AssetBests::FSearchResults_AssetBests()
```

[Разбор связанной реализации](symbols-0087.md#sym-86654)

<a id="sym-88054"></a>

## UE::PoseSearch::FSearchResults_AssetBests::FindSearchResultFor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 178 · prototype

```
const FSearchResult * UE::PoseSearch::FSearchResults_AssetBests::FindSearchResultFor(const UPoseSearchDatabase * Database,int32 SourceAssetIdx) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86660)

<a id="sym-88055"></a>

## UE::PoseSearch::FSearchResults_AssetBests::Shrink

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 181 · prototype

```
void UE::PoseSearch::FSearchResults_AssetBests::Shrink(int32 MaxNumResults)
```

[Разбор связанной реализации](symbols-0087.md#sym-86661)

Комментарий исходника

```
shrinks FSearchResults_AssetBests down to MaxNumResults preserving the best results (the ones with less cost)
```

<a id="sym-88056"></a>

## FPoseSearchBlueprintResult::InitFrom

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 261 · prototype

```
UE_API bool FPoseSearchBlueprintResult::InitFrom(const UE::PoseSearch::FSearchResult & SearchResult,float InWantedPlayRate)
```

[Разбор связанной реализации](symbols-0087.md#sym-86663)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88057"></a>

## FPoseSearchBlueprintResult::GetAnimationAssetForRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 264 · prototype

```
UE_API UAnimationAsset * FPoseSearchBlueprintResult::GetAnimationAssetForRole()
```

[Разбор связанной реализации](symbols-0087.md#sym-86664)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88058"></a>

## FPoseSearchBlueprintResult::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchResult.h, строка 267 · prototype

```
bool FPoseSearchBlueprintResult::operator ==(const FPoseSearchBlueprintResult & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86665)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88059"></a>

## UE::PoseSearch::IsValid

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchRole.h, строка 16 · function

```
bool UE::PoseSearch::IsValid(const FRoleToIndex & RoleToIndex)
```

AST · строки 16–35

```
18 Цикл — for (int32 Index = 0; Index < RoleToIndex.Num(); ++Index)
20   Объявляет — bool bIndexFound = false;
21   Перебор — for (const FRoleToIndexPair& RoleToIndexPair : RoleToIndex)
23     Если (RoleToIndexPair.Value == Index)
25       Записывает в bIndexFound значение true
26       Выходит из ближайшего цикла или switch — break;
29   Если (!bIndexFound)
31     Возвращает false
34 Возвращает true
```

<a id="sym-88060"></a>

## UE::PoseSearch::MakeRoleToIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchRole.h, строка 37 · function

```
FRoleToIndex UE::PoseSearch::MakeRoleToIndex(const TConstArrayView<FRole> Roles)
```

AST · строки 37–46

```
39 Объявляет — FRoleToIndex RoleToIndex;
40 Вызывает RoleToIndex.Reserve(Roles.Num())
41 Цикл — for (int32 RoleIndex = 0; RoleIndex < Roles.Num(); ++RoleIndex)
43   Записывает в RoleToIndex.Add(Roles[RoleIndex]) значение RoleIndex
45 Возвращает RoleToIndex
```

<a id="sym-88061"></a>

## FPoseSearchRoledSkeleton::FPoseSearchRoledSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 40 · prototype

```
FPoseSearchRoledSkeleton::FPoseSearchRoledSkeleton()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88062"></a>

## FPoseSearchRoledSkeleton::FPoseSearchRoledSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 41 · prototype

```
UE_API FPoseSearchRoledSkeleton::FPoseSearchRoledSkeleton(const FPoseSearchRoledSkeleton &)
```

[Разбор связанной реализации](symbols-0087.md#sym-86666)

<a id="sym-88063"></a>

## FPoseSearchRoledSkeleton::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 42 · prototype

```
UE_API FPoseSearchRoledSkeleton & FPoseSearchRoledSkeleton::operator =(const FPoseSearchRoledSkeleton &)
```

[Разбор связанной реализации](symbols-0087.md#sym-86667)

<a id="sym-88064"></a>

## UPoseSearchSchema::GetChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 129 · function

```
TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> UPoseSearchSchema::GetChannels() const
```

AST · строки 129–129

```
129 Возвращает FinalizedChannels
```

<a id="sym-88065"></a>

## UPoseSearchSchema::AddChannel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 131 · prototype

```
UE_API void UPoseSearchSchema::AddChannel(UPoseSearchFeatureChannel * Channel)
```

[Разбор связанной реализации](symbols-0087.md#sym-86668)

<a id="sym-88066"></a>

## UPoseSearchSchema::AddTemporaryChannel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 132 · prototype

```
UE_API void UPoseSearchSchema::AddTemporaryChannel(UPoseSearchFeatureChannel * DependentChannel)
```

[Разбор связанной реализации](symbols-0087.md#sym-86669)

<a id="sym-88067"></a>

## UPoseSearchSchema::FindChannel

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 135 · function

```
const UPoseSearchFeatureChannel * UPoseSearchSchema::FindChannel(FindPredicateType FindPredicate) const
```

AST · строки 135–138

```
137 Возвращает FindChannelRecursive(GetChannels(), FindPredicate)
```

<a id="sym-88068"></a>

## UPoseSearchSchema::FindFirstChannelOfType

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 141 · function

```
const ChannelType * UPoseSearchSchema::FindFirstChannelOfType() const
```

AST · строки 141–144

```
143 Возвращает static_cast<const ChannelType*>(FindChannel([this](const UPoseSearchFeatureChannel* Channel) -> const UPoseSearchFeatureChannel* { return Cast<ChannelType>(Channel); }))
```

<a id="sym-88069"></a>

## UPoseSearchSchema::FindFirstChannelOfType::__anon3d2f8ad20102

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 143 · function

```
const UPoseSearchFeatureChannel * UPoseSearchSchema::FindFirstChannelOfType::__anon3d2f8ad20102(const UPoseSearchFeatureChannel* Channel)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [this]
143 Возвращает Cast<ChannelType>(Channel)
```

<a id="sym-88070"></a>

## UPoseSearchSchema::IterateChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 147 · function

```
void UPoseSearchSchema::IterateChannels(IteratePredicateType IteratePredicate) const
```

AST · строки 147–150

```
149 Вызывает IterateChannelsRecursive(GetChannels(), IteratePredicate)
```

<a id="sym-88071"></a>

## UPoseSearchSchema::PostLoad

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 153 · prototype

```
UE_API void UPoseSearchSchema::PostLoad()
```

[Разбор связанной реализации](symbols-0087.md#sym-86686)

Комментарий исходника

```
UObject
```

<a id="sym-88072"></a>

## UPoseSearchSchema::AddBoneReference

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 156 · prototype

```
UE_API int8 UPoseSearchSchema::AddBoneReference(const FBoneReference & BoneReference,const UE::PoseSearch::FRole & Role,bool bDefaultWithRootBone)
```

[Разбор связанной реализации](symbols-0087.md#sym-86682)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88073"></a>

## UPoseSearchSchema::AddBoneReference

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 157 · prototype

```
UE_API int8 UPoseSearchSchema::AddBoneReference(const FBoneReference & BoneReference,const UE::PoseSearch::FRole & Role)
```

[Разбор связанной реализации](symbols-0087.md#sym-86680)

<a id="sym-88074"></a>

## UPoseSearchSchema::AddCurveReference

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 158 · prototype

```
UE_API int8 UPoseSearchSchema::AddCurveReference(const FName & CurveReference,const UE::PoseSearch::FRole & Role)
```

[Разбор связанной реализации](symbols-0087.md#sym-86683)

<a id="sym-88075"></a>

## UPoseSearchSchema::FindSchemaBoneIdx

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 161 · prototype

```
int8 UPoseSearchSchema::FindSchemaBoneIdx(const FName & BoneName,const UE::PoseSearch::FRole & Role,bool bDefaultWithRootBone) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86681)

Комментарий исходника

```
Experimental, this feature might be removed without warning, not for production use
```

<a id="sym-88076"></a>

## UPoseSearchSchema::PostEditChangeProperty

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 164 · prototype

```
UE_API void UPoseSearchSchema::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0087.md#sym-86687)

<a id="sym-88077"></a>

## UPoseSearchSchema::GetDefaultRole

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 166 · prototype

```
UE_API const UE::PoseSearch::FRole UPoseSearchSchema::GetDefaultRole() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86676)

<a id="sym-88078"></a>

## UPoseSearchSchema::GetRoledSkeletons

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 167 · function

```
const TArray<FPoseSearchRoledSkeleton> & UPoseSearchSchema::GetRoledSkeletons() const
```

Границы Ctags · строки 167–167

```
167 Возвращает Skeletons
```

<a id="sym-88079"></a>

## UPoseSearchSchema::BuildQuery

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 169 · prototype

```
UE_API TConstArrayView<float> UPoseSearchSchema::BuildQuery(UE::PoseSearch::FSearchContext & SearchContext) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86670)

<a id="sym-88080"></a>

## UPoseSearchSchema::AddSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 171 · prototype

```
UE_API void UPoseSearchSchema::AddSkeleton(USkeleton * Skeleton,UMirrorDataTable * MirrorDataTable=nullptr,const UE::PoseSearch::FRole & Role=UE::PoseSearch::DefaultRole)
```

[Разбор связанной реализации](symbols-0087.md#sym-86671)

<a id="sym-88081"></a>

## UPoseSearchSchema::AreSkeletonsCompatible

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 172 · prototype

```
UE_API bool UPoseSearchSchema::AreSkeletonsCompatible(const UPoseSearchSchema * Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86672)

<a id="sym-88082"></a>

## UPoseSearchSchema::AddDefaultChannels

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 173 · prototype

```
UE_API void UPoseSearchSchema::AddDefaultChannels()
```

[Разбор связанной реализации](symbols-0087.md#sym-86673)

<a id="sym-88083"></a>

## UPoseSearchSchema::GetRoledSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 175 · prototype

```
UE_API const FPoseSearchRoledSkeleton * UPoseSearchSchema::GetRoledSkeleton(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86674)

<a id="sym-88084"></a>

## UPoseSearchSchema::GetRoledSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 176 · prototype

```
UE_API FPoseSearchRoledSkeleton * UPoseSearchSchema::GetRoledSkeleton(const UE::PoseSearch::FRole & Role)
```

[Разбор связанной реализации](symbols-0087.md#sym-86675)

<a id="sym-88085"></a>

## UPoseSearchSchema::GetSkeleton

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 178 · prototype

```
UE_API USkeleton * UPoseSearchSchema::GetSkeleton(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86677)

<a id="sym-88086"></a>

## UPoseSearchSchema::GetMirrorDataTable

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 179 · prototype

```
UE_API UMirrorDataTable * UPoseSearchSchema::GetMirrorDataTable(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86678)

<a id="sym-88087"></a>

## UPoseSearchSchema::GetBoneReferences

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 180 · prototype

```
UE_API TConstArrayView<FBoneReference> UPoseSearchSchema::GetBoneReferences(const UE::PoseSearch::FRole & Role) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86679)

<a id="sym-88088"></a>

## UPoseSearchSchema::FindChannelRecursive

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 184 · function

```
const UPoseSearchFeatureChannel * UPoseSearchSchema::FindChannelRecursive(TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> Channels,FindPredicateType FindPredicate)
```

AST · строки 184–202

```
186 Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& ChannelPtr : Channels)
188   Если (ChannelPtr)
190     Если (const UPoseSearchFeatureChannel* Channel = FindPredicate(ChannelPtr))
192       Возвращает Channel
195     Если (const UPoseSearchFeatureChannel* Channel = FindChannelRecursive(ChannelPtr->GetSubChannels(), FindPredicate))
197       Возвращает Channel
201 Возвращает nullptr
```

<a id="sym-88089"></a>

## UPoseSearchSchema::IterateChannelsRecursive

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 205 · function

```
void UPoseSearchSchema::IterateChannelsRecursive(TConstArrayView<TObjectPtr<UPoseSearchFeatureChannel>> Channels,IteratePredicateType IteratePredicate)
```

AST · строки 205–215

```
207 Перебор — for (const TObjectPtr<UPoseSearchFeatureChannel>& ChannelPtr : Channels)
209   Если (ChannelPtr)
211     Вызывает IteratePredicate(ChannelPtr)
212     Вызывает IterateChannelsRecursive(ChannelPtr->GetSubChannels(), IteratePredicate)
```

<a id="sym-88090"></a>

## UPoseSearchSchema::Finalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 217 · prototype

```
UE_API void UPoseSearchSchema::Finalize()
```

[Разбор связанной реализации](symbols-0087.md#sym-86685)

<a id="sym-88091"></a>

## UPoseSearchSchema::ResetFinalize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSchema.h, строка 218 · prototype

```
UE_API void UPoseSearchSchema::ResetFinalize()
```

[Разбор связанной реализации](symbols-0087.md#sym-86684)

<a id="sym-88092"></a>

## UPoseSearchSettings::UPoseSearchSettings

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSettings.h, строка 14 · prototype

```
UPoseSearchSettings::UPoseSearchSettings()
```

[Разбор связанной реализации](symbols-0087.md#sym-86688)

<a id="sym-88093"></a>

## UPoseSearchSettings::Get

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchSettings.h, строка 17 · prototype

```
const UPoseSearchSettings & UPoseSearchSettings::Get()
```

[Разбор связанной реализации](symbols-0087.md#sym-86689)

<a id="sym-88094"></a>

## FPoseSearchTrajectoryData::UpdateData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 60 · prototype

```
UE_API bool FPoseSearchTrajectoryData::UpdateData(float DeltaTime,const FAnimInstanceProxy & AnimInstanceProxy,FDerived & TrajectoryDataDerived,FState & TrajectoryDataState) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86690)

<a id="sym-88095"></a>

## FPoseSearchTrajectoryData::UpdateData

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 61 · prototype

```
UE_API bool FPoseSearchTrajectoryData::UpdateData(float DeltaTime,const UObject * Context,FDerived & TrajectoryDataDerived,FState & TrajectoryDataState) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86691)

<a id="sym-88096"></a>

## FPoseSearchTrajectoryData::StepCharacterMovementGroundPrediction

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 62 · prototype

```
UE_API FVector FPoseSearchTrajectoryData::StepCharacterMovementGroundPrediction(float DeltaTime,const FVector & InVelocity,const FVector & InAcceleration,const FDerived & TrajectoryDataDerived) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86692)

<a id="sym-88097"></a>

## UPoseSearchTrajectoryLibrary::UpdateHistory_TransformHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 116 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::UpdateHistory_TransformHistory(FTransformTrajectory & Trajectory,FVector CurrentPosition,FVector CurrentVelocity,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling,float DeltaTime,float CurrentTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86694)

<a id="sym-88098"></a>

## UPoseSearchTrajectoryLibrary::InitTrajectorySamples

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 124 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::InitTrajectorySamples(FTransformTrajectory & Trajectory,FVector DefaultPosition,FQuat DefaultFacing,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling,float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86693)

Комментарий исходника

```
Initialize history and predicted samples based on sampling settings and a default state
```

<a id="sym-88099"></a>

## UPoseSearchTrajectoryLibrary::UpdateHistory_TransformHistory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 131 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::UpdateHistory_TransformHistory(FTransformTrajectory & Trajectory,FVector CurrentPosition,FVector CurrentVelocity,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling,float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86695)

Комментарий исходника

```
Update history by tracking offsets that result from character intent (e.g. movement component velocity) and applying
that to the current world transform. This works well on linearly-translating platforms as it only stores a history
of movement that results from character intent, not movement from platforms. For rotating platforms use
UpdateHistory_TransformHistoryWithRotation instead.
Important: CurrentVelocity should be the velocity relative to the ground as reported by the character movement component or character mover etc
```

<a id="sym-88100"></a>

## UPoseSearchTrajectoryLibrary::UpdateHistory_TransformHistoryWithRotation

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 144 · prototype

```
UPoseSearchTrajectoryLibrary::UpdateHistory_TransformHistoryWithRotation(FTransformTrajectory & Trajectory,FVector CurrentPosition,FVector CurrentVelocity,FQuat CurrentFacing,FVector CurrentAngularVelocityDegrees,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling,float DeltaTime)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 803](symbols-0087.md#sym-86708)

<a id="sym-88101"></a>

## UPoseSearchTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovement

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 153 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovement(FTransformTrajectory & Trajectory,const FPoseSearchTrajectoryData & TrajectoryData,const FPoseSearchTrajectoryData::FDerived & TrajectoryDataDerived,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling,float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86703)

Комментарий исходника

```
Update prediction by simulating the movement math for ground locomotion from UCharacterMovementComponent.
```

<a id="sym-88102"></a>

## UPoseSearchTrajectoryLibrary::UpdatePrediction_SimulateMontage

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 157 · prototype

```
UPoseSearchTrajectoryLibrary::UpdatePrediction_SimulateMontage(const UObject * InContext,const FAnimMontageInstance * MontageInstance,FTransformTrajectory & Trajectory,const FPoseSearchTrajectoryData & TrajectoryData,const FPoseSearchTrajectoryData::FDerived & TrajectoryDataDerived,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling,float DeltaTime,bool bSimulateWarping=true,bool bSimulateCharacterMovement=true,UMotionWarpingComponent * InWarpingComponent=nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 746](symbols-0087.md#sym-86706)

<a id="sym-88103"></a>

## UPoseSearchTrajectoryLibrary::UpdateHistory_WorldSpace

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 170 · prototype

```
UPoseSearchTrajectoryLibrary::UpdateHistory_WorldSpace(FTransformTrajectory & Trajectory,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling,float DeltaTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-88104"></a>

## UPoseSearchTrajectoryLibrary::PoseSearchGenerateTransformTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 176 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::PoseSearchGenerateTransformTrajectory(const UObject * InAnimInstance,const FPoseSearchTrajectoryData & InTrajectoryData,float InDeltaTime,FTransformTrajectory & InOutTrajectory,float & InOutDesiredControllerYawLastUpdate,FTransformTrajectory & OutTrajectory,float InHistorySamplingInterval=0.04f,int32 InTrajectoryHistoryCount=10,float InPredictionSamplingInterval=0.2f,int32 InTrajectoryPredictionCount=8)
```

[Разбор связанной реализации](symbols-0087.md#sym-86705)

Комментарий исходника

```
Generates a prediction trajectory based of the current character intent. For use with Character actors.
```

<a id="sym-88105"></a>

## UPoseSearchTrajectoryLibrary::PoseSearchGenerateWarpedTransformTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 183 · prototype

```
UPoseSearchTrajectoryLibrary::PoseSearchGenerateWarpedTransformTrajectory(const UObject * InAnimInstance,const FPoseSearchTrajectoryData & InTrajectoryData,float InDeltaTime,FTransformTrajectory & InOutTrajectory,float & InOutDesiredControllerYawLastUpdate,FTransformTrajectory & OutTrajectory,float InHistorySamplingInterval=0.04f,int32 InTrajectoryHistoryCount=10,float InPredictionSamplingInterval=0.2f,int32 InTrajectoryPredictionCount=8,bool bSimulateMontages=false,bool bSimulateWarping=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 672](symbols-0087.md#sym-86705)

<a id="sym-88106"></a>

## UPoseSearchTrajectoryLibrary::PoseSearchGeneratePredictorTransformTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 191 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::PoseSearchGeneratePredictorTransformTrajectory(UObject * InPredictor,const FPoseSearchTrajectoryData & InTrajectoryData,float InDeltaTime,FTransformTrajectory & InOutTrajectory,float & InOutDesiredControllerYawLastUpdate,FTransformTrajectory & OutTrajectory,float InHistorySamplingInterval=0.04f,int32 InTrajectoryHistoryCount=10,float InPredictionSamplingInterval=0.2f,int32 InTrajectoryPredictionCount=8)
```

[Разбор связанной реализации](symbols-0087.md#sym-86707)

Комментарий исходника

```
Generates a prediction trajectory based of the current movement intent. For use with predictors. InPredictor must implement IPoseSearchTrajectoryPredictorInterface
```

<a id="sym-88107"></a>

## UPoseSearchTrajectoryLibrary::PoseSearchGenerateTransformTrajectoryWithPredictor

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 198 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::PoseSearchGenerateTransformTrajectoryWithPredictor(TScriptInterface<IPoseSearchTrajectoryPredictorInterface> InPredictor,float InDeltaTime,FTransformTrajectory & InOutTrajectory,float & InOutDesiredControllerYawLastUpdate,FTransformTrajectory & OutTrajectory,float InHistorySamplingInterval=0.04f,int32 InTrajectoryHistoryCount=10,float InPredictionSamplingInterval=0.2f,int32 InTrajectoryPredictionCount=8)
```

[Разбор связанной реализации](symbols-0087.md#sym-86708)

Комментарий исходника

```
Generates a prediction trajectory based of the current movement intent. For use with predictors. InPredictor must implement IPoseSearchTrajectoryPredictorInterface
```

<a id="sym-88108"></a>

## UPoseSearchTrajectoryLibrary::HandleTransformTrajectoryWorldCollisions

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 208 · prototype

```
UPoseSearchTrajectoryLibrary::HandleTransformTrajectoryWorldCollisions(const UObject * WorldContextObject,const UAnimInstance * AnimInstance,const FTransformTrajectory & InTrajectory,bool bApplyGravity,float FloorCollisionsOffset,FTransformTrajectory & OutTrajectory,FPoseSearchTrajectory_WorldCollisionResults & CollisionResult,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,bool bIgnoreSelf=true,float MaxObstacleHeight=10000.f,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

Реализация для этой записи пока не установлена.

<a id="sym-88109"></a>

## UPoseSearchTrajectoryLibrary::HandleTransformTrajectoryWorldCollisionsWithGravity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 216 · prototype

```
UPoseSearchTrajectoryLibrary::HandleTransformTrajectoryWorldCollisionsWithGravity(const UObject * WorldContextObject,const FTransformTrajectory & InTrajectory,FVector StartingVelocity,bool bApplyGravity,FVector GravityAccel,float FloorCollisionsOffset,FTransformTrajectory & OutTrajectory,FPoseSearchTrajectory_WorldCollisionResults & CollisionResult,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,bool bIgnoreSelf=true,float MaxObstacleHeight=10000.f,FLinearColor TraceColor=FLinearColor::Red,FLinearColor TraceHitColor=FLinearColor::Green,float DrawTime=5.0f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 871](symbols-0087.md#sym-86710)

<a id="sym-88110"></a>

## UPoseSearchTrajectoryLibrary::GetTransformTrajectorySampleAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 221 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::GetTransformTrajectorySampleAtTime(const FTransformTrajectory & InTrajectory,float Time,FTransformTrajectorySample & OutTrajectorySample,bool bExtrapolate=false)
```

[Разбор связанной реализации](symbols-0087.md#sym-86712)

<a id="sym-88111"></a>

## UPoseSearchTrajectoryLibrary::GetTransformTrajectoryVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 224 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::GetTransformTrajectoryVelocity(const FTransformTrajectory & InTrajectory,float Time1,float Time2,FVector & OutVelocity,bool bExtrapolate=false)
```

[Разбор связанной реализации](symbols-0087.md#sym-86713)

<a id="sym-88112"></a>

## UPoseSearchTrajectoryLibrary::GetTransformTrajectoryAngularVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 227 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::GetTransformTrajectoryAngularVelocity(const FTransformTrajectory & InTrajectory,float Time1,float Time2,FVector & OutAngularVelocity,bool bExtrapolate=false)
```

[Разбор связанной реализации](symbols-0087.md#sym-86714)

<a id="sym-88113"></a>

## UPoseSearchTrajectoryLibrary::GetTransformTrajectorySampleTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 230 · prototype

```
UE_API FTransform UPoseSearchTrajectoryLibrary::GetTransformTrajectorySampleTransform(const FTransformTrajectorySample & InTrajectorySample)
```

[Разбор связанной реализации](symbols-0087.md#sym-86715)

<a id="sym-88114"></a>

## UPoseSearchTrajectoryLibrary::DrawTransformTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 233 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::DrawTransformTrajectory(const UObject * WorldContextObject,const FTransformTrajectory & InTrajectory,const float DebugThickness,float HeightOffset)
```

[Разбор связанной реализации](symbols-0087.md#sym-86716)

<a id="sym-88115"></a>

## UPoseSearchTrajectoryLibrary::UpdateHistory_TransformHistoryInternal

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 237 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::UpdateHistory_TransformHistoryInternal(FTransformTrajectory & Trajectory,FVector CurrentPosition,FVector CurrentVelocity,FQuat CurrentFacing,FVector CurrentAngularVelocityDegrees,bool bApplyAngularCorrection,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling,float DeltaTime)
```

[Разбор связанной реализации](symbols-0087.md#sym-86697)

<a id="sym-88116"></a>

## UPoseSearchTrajectoryLibrary::RemapVectorMagnitudeWithCurve

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 246 · prototype

```
UE_API FVector UPoseSearchTrajectoryLibrary::RemapVectorMagnitudeWithCurve(const FVector & Vector,bool bUseCurve,const FRuntimeFloatCurve & Curve)
```

[Разбор связанной реализации](symbols-0087.md#sym-86700)

<a id="sym-88117"></a>

## UPoseSearchTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovementInit

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 248 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovementInit(FTransformTrajectory & Trajectory,FVector & OutCurrentPositionWS,FVector & OutCurrentVelocityWS,FVector & OutCurrentAccelerationWS,FQuat & OutCurrentFacingWS,const FPoseSearchTrajectoryData & TrajectoryData,const FPoseSearchTrajectoryData::FDerived & TrajectoryDataDerived)
```

[Разбор связанной реализации](symbols-0087.md#sym-86701)

<a id="sym-88118"></a>

## UPoseSearchTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovementStep

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryLibrary.h, строка 256 · prototype

```
UE_API void UPoseSearchTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovementStep(FTransformTrajectory & Trajectory,FVector & InOutCurrentPositionWS,FVector & InOutCurrentVelocityWS,FVector & InOutCurrentAccelerationWS,FQuat & InOutCurrentFacingWS,const FPoseSearchTrajectoryData & TrajectoryData,const FPoseSearchTrajectoryData::FDerived & TrajectoryDataDerived,const FPoseSearchTrajectoryData::FSampling & TrajectoryDataSampling,float & InOutAccumulatedSeconds)
```

[Разбор связанной реализации](symbols-0087.md#sym-86702)

<a id="sym-88119"></a>

## IPoseSearchTrajectoryPredictorInterface::Predict

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryPredictor.h, строка 27 · prototype

```
void IPoseSearchTrajectoryPredictorInterface::Predict(FTransformTrajectory & InOutTrajectory,int32 NumPredictionSamples,float SecondsPerPredictionSample,int32 NumHistorySamples)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-88120"></a>

## IPoseSearchTrajectoryPredictorInterface::GetGravity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryPredictor.h, строка 30 · prototype

```
void IPoseSearchTrajectoryPredictorInterface::GetGravity(FVector & OutGravityAccel)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-88121"></a>

## IPoseSearchTrajectoryPredictorInterface::GetCurrentState

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryPredictor.h, строка 33 · prototype

```
void IPoseSearchTrajectoryPredictorInterface::GetCurrentState(FVector & OutPosition,FQuat & OutFacing,FVector & OutVelocity)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-88122"></a>

## IPoseSearchTrajectoryPredictorInterface::GetVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryPredictor.h, строка 36 · prototype

```
void IPoseSearchTrajectoryPredictorInterface::GetVelocity(FVector & OutVelocity)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-88123"></a>

## IPoseSearchTrajectoryPredictorInterface::GetAngularVelocity

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryPredictor.h, строка 40 · prototype

```
UE_EXPERIMENTAL (5.8,"Experimental pose search function, API may change in the future")void IPoseSearchTrajectoryPredictorInterface::GetAngularVelocity(FVector & OutAngularVelocityDegrees)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-88124"></a>

## FPoseSearchQueryTrajectorySample::FPoseSearchQueryTrajectorySample

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 21 · prototype

```
UE_API FPoseSearchQueryTrajectorySample::FPoseSearchQueryTrajectorySample(const FQuat & InFacing,const FVector & InPosition,float InAccumulatedSeconds)
```

[Разбор связанной реализации](symbols-0087.md#sym-86717)

<a id="sym-88125"></a>

## FPoseSearchQueryTrajectorySample::FPoseSearchQueryTrajectorySample

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 25 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPoseSearchQueryTrajectorySample::FPoseSearchQueryTrajectorySample()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88126"></a>

## FPoseSearchQueryTrajectorySample::~FPoseSearchQueryTrajectorySample

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 26 · prototype

```
FPoseSearchQueryTrajectorySample::~FPoseSearchQueryTrajectorySample()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88127"></a>

## FPoseSearchQueryTrajectorySample::FPoseSearchQueryTrajectorySample

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 27 · prototype

```
FPoseSearchQueryTrajectorySample::FPoseSearchQueryTrajectorySample(const FPoseSearchQueryTrajectorySample &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88128"></a>

## FPoseSearchQueryTrajectorySample::FPoseSearchQueryTrajectorySample

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 28 · prototype

```
FPoseSearchQueryTrajectorySample::FPoseSearchQueryTrajectorySample(FPoseSearchQueryTrajectorySample &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88129"></a>

## FPoseSearchQueryTrajectorySample::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 29 · prototype

```
FPoseSearchQueryTrajectorySample & FPoseSearchQueryTrajectorySample::operator =(const FPoseSearchQueryTrajectorySample &)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-88130"></a>

## FPoseSearchQueryTrajectorySample::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 30 · prototype

```
FPoseSearchQueryTrajectorySample & FPoseSearchQueryTrajectorySample::operator =(FPoseSearchQueryTrajectorySample &&)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-88131"></a>

## FPoseSearchQueryTrajectorySample::Lerp

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 46 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FPoseSearchQueryTrajectorySample FPoseSearchQueryTrajectorySample::Lerp(const FPoseSearchQueryTrajectorySample & Other,float Alpha) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86718)

<a id="sym-88132"></a>

## FPoseSearchQueryTrajectorySample::SetTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 47 · prototype

```
UE_API void FPoseSearchQueryTrajectorySample::SetTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0087.md#sym-86719)

<a id="sym-88133"></a>

## FPoseSearchQueryTrajectorySample::GetTransform

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 48 · function

```
FTransform FPoseSearchQueryTrajectorySample::GetTransform() const
```

Возвращает результат FTransform с аргументами Facing, Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FTransform(Facing, Position)
```

<a id="sym-88134"></a>

## operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 53 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FArchive & operator <<(FArchive & Ar,FPoseSearchQueryTrajectorySample & TrajectorySample)
```

Реализация для этой записи пока не установлена.

<a id="sym-88135"></a>

## FPoseSearchQueryTrajectory::FPoseSearchQueryTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 64 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPoseSearchQueryTrajectory::FPoseSearchQueryTrajectory()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88136"></a>

## FPoseSearchQueryTrajectory::~FPoseSearchQueryTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 65 · prototype

```
FPoseSearchQueryTrajectory::~FPoseSearchQueryTrajectory()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88137"></a>

## FPoseSearchQueryTrajectory::FPoseSearchQueryTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 66 · prototype

```
FPoseSearchQueryTrajectory::FPoseSearchQueryTrajectory(const FPoseSearchQueryTrajectory &)
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88138"></a>

## FPoseSearchQueryTrajectory::FPoseSearchQueryTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 67 · prototype

```
FPoseSearchQueryTrajectory::FPoseSearchQueryTrajectory(FPoseSearchQueryTrajectory &&)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88139"></a>

## FPoseSearchQueryTrajectory::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 68 · prototype

```
FPoseSearchQueryTrajectory & FPoseSearchQueryTrajectory::operator =(const FPoseSearchQueryTrajectory &)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-88140"></a>

## FPoseSearchQueryTrajectory::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 69 · prototype

```
FPoseSearchQueryTrajectory & FPoseSearchQueryTrajectory::operator =(FPoseSearchQueryTrajectory &&)
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-88141"></a>

## FPoseSearchQueryTrajectory::FPoseSearchQueryTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 73 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API FPoseSearchQueryTrajectory::FPoseSearchQueryTrajectory(const FTransformTrajectory & InTrajectory)
```

[Разбор связанной реализации](symbols-0087.md#sym-86726)

Комментарий исходника

```
Implicit conversion constructor in oreder to facilitate deprecations.
```

<a id="sym-88142"></a>

## FPoseSearchQueryTrajectory::operator FTransformTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 76 · prototype

```
UE_API FPoseSearchQueryTrajectory::operator FTransformTrajectory() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86727)

Комментарий исходника

```
Implicit conversion operator in order to facilitate deprecations.
```

<a id="sym-88143"></a>

## FPoseSearchQueryTrajectory::GetSampleAtTime

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 84 · prototype

```
UE_API FPoseSearchQueryTrajectorySample FPoseSearchQueryTrajectory::GetSampleAtTime(float Time,bool bExtrapolate=false) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86720)

<a id="sym-88144"></a>

## FPoseSearchQueryTrajectory::DebugDrawTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 88 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void FPoseSearchQueryTrajectory::DebugDrawTrajectory(const UWorld * World,const float DebugThickness=0.f,float HeightOffset=0.f) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86722)

<a id="sym-88145"></a>

## FPoseSearchQueryTrajectory::DebugDrawTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 89 · prototype

```
UE_API void FPoseSearchQueryTrajectory::DebugDrawTrajectory(FAnimInstanceProxy & AnimInstanceProxy,const float DebugThickness=0.f,float HeightOffset=0.f,int MaxHistorySamples=-1,int MaxPredictionSamples=-1) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86723)

<a id="sym-88146"></a>

## FPoseSearchQueryTrajectory::DebugDrawTrajectory

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 90 · prototype

```
UE_API void FPoseSearchQueryTrajectory::DebugDrawTrajectory(const UObject * Owner,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,const float DebugThickness=0.f,float HeightOffset=0.f) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86724)

<a id="sym-88147"></a>

## operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/PoseSearchTrajectoryTypes.h, строка 95 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FArchive & operator <<(FArchive & Ar,FPoseSearchQueryTrajectory & Trajectory)
```

Реализация для этой записи пока не установлена.

<a id="sym-88148"></a>

## UE::PoseSearch::FTraceMessage::GetSearchId

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 38 · function

```
int32 UE::PoseSearch::FTraceMessage::GetSearchId() const
```

AST · строки 38–38

```
38 Возвращает NodeId
```

<a id="sym-88149"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 40 · prototype

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FTraceMessage & State)
```

[Разбор связанной реализации](symbols-0087.md#sym-86729)

<a id="sym-88150"></a>

## UE::PoseSearch::FTraceMotionMatchingStatePoseEntry::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 48 · function

```
bool UE::PoseSearch::FTraceMotionMatchingStatePoseEntry::operator ==(const FTraceMotionMatchingStatePoseEntry & Other) const
```

Результат определяет оператор == для левого операнда DbPoseIdx и правого операнда Other.DbPoseIdx.

AST · строки 48–48

```
48 Возвращает DbPoseIdx == Other.DbPoseIdx
```

<a id="sym-88151"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 50 · prototype

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FTraceMotionMatchingStatePoseEntry & Entry)
```

[Разбор связанной реализации](symbols-0087.md#sym-86730)

<a id="sym-88152"></a>

## UE::PoseSearch::FTraceMotionMatchingStateDatabaseEntry::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 58 · function

```
bool UE::PoseSearch::FTraceMotionMatchingStateDatabaseEntry::operator ==(const FTraceMotionMatchingStateDatabaseEntry & Other) const
```

Результат определяет оператор == для левого операнда DatabaseId и правого операнда Other.DatabaseId.

AST · строки 58–58

```
58 Возвращает DatabaseId == Other.DatabaseId
```

<a id="sym-88153"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 60 · prototype

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FTraceMotionMatchingStateDatabaseEntry & Entry)
```

[Разбор связанной реализации](symbols-0087.md#sym-86731)

<a id="sym-88154"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::FTraceMotionMatchingStateMessage

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 68 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::PoseSearch::FTraceMotionMatchingStateMessage::FTraceMotionMatchingStateMessage()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88155"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::FTraceMotionMatchingStateMessage

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 69 · prototype

```
UE::PoseSearch::FTraceMotionMatchingStateMessage::FTraceMotionMatchingStateMessage(const FTraceMotionMatchingStateMessage & Other)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88156"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::FTraceMotionMatchingStateMessage

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 70 · prototype

```
UE::PoseSearch::FTraceMotionMatchingStateMessage::FTraceMotionMatchingStateMessage(FTraceMotionMatchingStateMessage && Other)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88157"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 71 · prototype

```
FTraceMotionMatchingStateMessage & UE::PoseSearch::FTraceMotionMatchingStateMessage::operator =(const FTraceMotionMatchingStateMessage & Other)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-88158"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::operator =

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 72 · prototype

```
FTraceMotionMatchingStateMessage & UE::PoseSearch::FTraceMotionMatchingStateMessage::operator =(FTraceMotionMatchingStateMessage && Other)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-88159"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::Input

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 110 · prototype

```
UE_API void UE::PoseSearch::FTraceMotionMatchingStateMessage::Input(FPoseSearchCustomVersion::Type CustomVersionType,TConstArrayView<uint8> Data)
```

[Разбор связанной реализации](symbols-0087.md#sym-86733)

Комментарий исходника

```
Input the current state from EventData
```

<a id="sym-88160"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::Output

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 112 · prototype

```
UE_API void UE::PoseSearch::FTraceMotionMatchingStateMessage::Output()
```

[Разбор связанной реализации](symbols-0087.md#sym-86734)

Комментарий исходника

```
Output the current state info to the logger
```

<a id="sym-88161"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::GetCurrentDatabase

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 115 · prototype

```
UE_API const UPoseSearchDatabase * UE::PoseSearch::FTraceMotionMatchingStateMessage::GetCurrentDatabase() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86735)

<a id="sym-88162"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::GetCurrentDatabasePoseIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 117 · prototype

```
UE_API int32 UE::PoseSearch::FTraceMotionMatchingStateMessage::GetCurrentDatabasePoseIndex() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86736)

<a id="sym-88163"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::GetCurrentPoseEntry

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 119 · prototype

```
UE_API const FTraceMotionMatchingStatePoseEntry * UE::PoseSearch::FTraceMotionMatchingStateMessage::GetCurrentPoseEntry() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86737)

<a id="sym-88164"></a>

## UE::PoseSearch::FTraceMotionMatchingStateMessage::GetObjectFromId

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 123 · function

```
const T * UE::PoseSearch::FTraceMotionMatchingStateMessage::GetObjectFromId(uint64 ObjectId)
```

AST · строки 123–137

```
125 Ветка препроцессора — #if OBJECT_TRACE_ENABLED
126   Если (ObjectId)
128     Объявляет — UObject* Object = FObjectTrace::GetObjectFromId(ObjectId);
129     Если (Object)
131       Возвращает CastChecked<T>(Object)
136 Возвращает nullptr
```

<a id="sym-88165"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/Trace/PoseSearchTraceLogger.h, строка 143 · prototype

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FTraceMotionMatchingStateMessage & State)
```

[Разбор связанной реализации](symbols-0087.md#sym-86732)

<a id="sym-88166"></a>

## UE::PoseSearch::FIndexDistance::FIndexDistance

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 31 · function

```
UE::PoseSearch::FIndexDistance::FIndexDistance(int32 InIndex=INDEX_NONE,VPTreeScalar InDistance=VPTreeScalar (0))
```

AST · строки 31–35

```
32 Инициализирует — : Index(InIndex) , Distance(InDistance)
34 Пустое тело функции.
```

<a id="sym-88167"></a>

## UE::PoseSearch::FIndexDistance::operator <

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 37 · function

```
bool UE::PoseSearch::FIndexDistance::operator <(const FIndexDistance & Other) const
```

Результат определяет оператор < для левого операнда Distance и правого операнда Other.Distance.

AST · строки 37–40

```
39 Возвращает Distance < Other.Distance
```

<a id="sym-88168"></a>

## UE::PoseSearch::FIndexDistance::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 42 · function

```
bool UE::PoseSearch::FIndexDistance::operator ==(const FIndexDistance & Other) const
```

AST · строки 42–45

```
44 Возвращает Index == Other.Index && Distance == Other.Distance
```

<a id="sym-88169"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 47 · function

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FIndexDistance & IndexDistance)
```

Границы Ctags · строки 47–52

```
49 Операция — Ar << IndexDistance.Index
50 Операция — Ar << IndexDistance.Distance
51 Возвращает Ar
```

<a id="sym-88170"></a>

## UE::PoseSearch::FVPTreeNode::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 63 · function

```
bool UE::PoseSearch::FVPTreeNode::operator ==(const FVPTreeNode & Other) const
```

AST · строки 63–66

```
65 Возвращает FIndexDistance::operator==(Other) && LeftIndex == Other.LeftIndex && RightIndex == Other.RightIndex
```

<a id="sym-88171"></a>

## UE::PoseSearch::operator <<

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 68 · function

```
FArchive & UE::PoseSearch::operator <<(FArchive & Ar,FVPTreeNode & Node)
```

Границы Ctags · строки 68–74

```
70 Операция — Ar << static_cast<FIndexDistance&>(Node)
71 Операция — Ar << Node.LeftIndex
72 Операция — Ar << Node.RightIndex
73 Возвращает Ar
```

<a id="sym-88172"></a>

## UE::PoseSearch::FVPTreeResultSet::FVPTreeResultSet

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 79 · function

```
UE::PoseSearch::FVPTreeResultSet::FVPTreeResultSet(int32 InNumNeighbors)
```

AST · строки 79–88

```
80 Инициализирует — : NumNeighbors(InNumNeighbors)
82 Ветка препроцессора — #if !NO_LOGGING
83   Если (InNumNeighbors > HeapDefaultMaxSize)
85     Вызывает UE_LOGF(LogPoseSearch, Warning, "FVPTreeResultSet - preallocated Heap data size 'HeapDefaultMaxSize' of %d is less than requested %d num neighbors. Performances will be negatively impacted", HeapDefaultMaxSize, InNumNeighbors)
```

<a id="sym-88173"></a>

## UE::PoseSearch::FVPTreeResultSet::GetWorstDistance

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 90 · function

```
VPTreeScalar UE::PoseSearch::FVPTreeResultSet::GetWorstDistance() const
```

AST · строки 90–93

```
92 Возвращает Heap.HeapTop().Distance
```

<a id="sym-88174"></a>

## UE::PoseSearch::FVPTreeResultSet::IsFull

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 95 · function

```
bool UE::PoseSearch::FVPTreeResultSet::IsFull() const
```

AST · строки 95–98

```
97 Возвращает Heap.Num() == NumNeighbors
```

<a id="sym-88175"></a>

## UE::PoseSearch::FVPTreeResultSet::AddPoint

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 100 · function

```
void UE::PoseSearch::FVPTreeResultSet::AddPoint(float Distance,int32 Index,int32 BestIndex=INDEX_NONE)
```

AST · строки 100–134

```
106 Если (!IsFull())
108   Вызывает Heap.HeapPush(FIndexDistance(Index, Distance), HeapCompare())
110   Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
111     Вызывает Heap.VerifyHeap(HeapCompare())
114 Иначе
114   Если (Distance < GetWorstDistance())
117     Объявляет — FIndexDistance Removed;
118     Вызывает Heap.HeapPop(Removed, HeapCompare())
120     Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
121       Если (BestIndex != INDEX_NONE && Removed.Index == BestIndex)
123         Вызывает UE_LOGF(LogPoseSearch, Error, "FVPTreeResultSet::AddPoint - we removed the best node from the ResultSet...")
128     Вызывает Heap.HeapPush(FIndexDistance(Index, Distance), HeapCompare())
130     Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
131       Вызывает Heap.VerifyHeap(HeapCompare())
```

<a id="sym-88176"></a>

## UE::PoseSearch::FVPTreeResultSet::GetSortedResults

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 136 · function

```
TArray<FIndexDistance> UE::PoseSearch::FVPTreeResultSet::GetSortedResults()
```

AST · строки 136–147

```
138 Объявляет — TArray<FIndexDistance> Results;
139 Вызывает Results.SetNumUninitialized(Heap.Num())
141 Объявляет — int32 Index = 0;
142 Цикл с условием — while (!Heap.IsEmpty())
144   Вызывает Heap.HeapPop(Results[Index++], HeapCompare())
146 Возвращает Results
```

<a id="sym-88177"></a>

## UE::PoseSearch::FVPTreeResultSet::GetUnsortedResults

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 149 · function

```
TConstArrayView<FIndexDistance> UE::PoseSearch::FVPTreeResultSet::GetUnsortedResults() const
```

AST · строки 149–152

```
151 Возвращает Heap
```

<a id="sym-88178"></a>

## UE::PoseSearch::FVPTreeResultSet::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 154 · function

```
bool UE::PoseSearch::FVPTreeResultSet::operator ==(const FVPTreeResultSet & Other) const
```

AST · строки 154–157

```
156 Возвращает NumNeighbors == Other.NumNeighbors && Heap == Other.Heap
```

<a id="sym-88179"></a>

## UE::PoseSearch::FVPTreeResultSet::HeapCompare::operator ()

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 162 · function

```
bool UE::PoseSearch::FVPTreeResultSet::HeapCompare::operator ()(const FIndexDistance & A,const FIndexDistance & B) const
```

Результат определяет оператор > для левого операнда A.Distance и правого операнда B.Distance.

AST · строки 162–166

```
165 Возвращает A.Distance > B.Distance
```

<a id="sym-88180"></a>

## UE::PoseSearch::FVPTree::Construct

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 177 · function

```
void UE::PoseSearch::FVPTree::Construct(const TDataSource & DataSource,FRandomStream & RandStream)
```

AST · строки 177–190

```
179 Вызывает Reset()
182 Объявляет — const int32 Count = DataSource.Num();
183 Объявляет — TArray<FIndexDistance> DataSourceIndexMapping;
184 Вызывает DataSourceIndexMapping.SetNumUninitialized(Count)
185 Цикл — for (int32 Index = 0; Index < DataSourceIndexMapping.Num(); ++Index)
187   Записывает в DataSourceIndexMapping[Index].Index значение Index
189 Вызывает ConstructRecursive(DataSource, DataSourceIndexMapping, RandStream)
```

<a id="sym-88181"></a>

## UE::PoseSearch::FVPTree::TestConstruct

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 193 · function

```
bool UE::PoseSearch::FVPTree::TestConstruct(const TDataSource & DataSource,int32 NodeIndex=0) const
```

AST · строки 193–198

```
195 Объявляет — TArray<int32> SubTreeNodeIndexesTempBuffer;
196 Вызывает SubTreeNodeIndexesTempBuffer.Reserve(Nodes.Num())
197 Возвращает TestConstructRecursive(DataSource, NodeIndex, SubTreeNodeIndexesTempBuffer)
```

<a id="sym-88182"></a>

## UE::PoseSearch::FVPTree::FindNeighbors

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 201 · function

```
void UE::PoseSearch::FVPTree::FindNeighbors(const T & Query,TVPTreeResultSet & ResultSet,const TDataSource & DataSource) const
```

AST с фрагментами · строки 201–359

```
203 Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
204   Объявляет — int32 NumEvaluatedQueryDistances = 0;
207   Объявляет — VPTreeScalar BestDistance = VPTreeScalar(UE_BIG_NUMBER);
208   Объявляет — int32 BestNodeIndex = INDEX_NONE;
210   Объявляет — TArray<bool> DoWeHaveAllNodes;
211   Вызывает DoWeHaveAllNodes.SetNumZeroed(Nodes.Num())
213   Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); ++NodeIndex)
215     Вызывает check(Nodes[NodeIndex].Index != INDEX_NONE)
217     Записывает в DoWeHaveAllNodes[Nodes[NodeIndex].Index] значение true
219     Объявляет — const VPTreeScalar Distance = TDataSource::GetDistance(Query, DataSource[Nodes[NodeIndex].Index]);
220     Если (Distance < BestDistance)
223       Записывает в BestDistance значение Distance
224       Записывает в BestNodeIndex значение NodeIndex
228   Вызывает check(!DoWeHaveAllNodes.Contains(false))
230   Объявляет — TArray<int32> SubTreeNodeIndexesTempBuffer;
231   Вызывает SubTreeNodeIndexesTempBuffer.Reserve(Nodes.Num())
233   Объявляет — bool bBestNodeIndexFound = false;
236 Операция — enum { NodesToSearchDefaultMaxSize = 512 }
237 Объявляет — TArray<int32, TInlineAllocator<NodesToSearchDefaultMaxSize>> NodesToSearch;
238 Вызывает NodesToSearch.Emplace(0)
240 Объявляет — VPTreeScalar Tau = VPTreeScalar(UE_BIG_NUMBER);
241 Цикл с условием — while (!NodesToSearch.IsEmpty())
243   Объявляет — const int32 NodeIndex = NodesToSearch.Pop();
244   Объявляет — const FVPTreeNode& Node = Nodes[NodeIndex];
247   Объявляет — const VPTreeScalar QueryDistance = TDataSource::GetDistance(DataSource[Node.Index], Query);
249   Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
250     Операция — ++NumEvaluatedQueryDistances
252     Обновляет bBestNodeIndexFound операцией |= с NodeIndex == BestNodeIndex
253     Объявляет — bool bNodeIndexContainsBestNodeIndex = false;
254     Если (!bBestNodeIndexFound)
256       Вызывает SubTreeNodeIndexesTempBuffer.Reset()
257       Вызывает GetSubTreeNodeIndexes(NodeIndex, SubTreeNodeIndexesTempBuffer)
259       Записывает в bNodeIndexContainsBestNodeIndex значение SubTreeNodeIndexesTempBuffer.Contains(BestNodeIndex)
261       Если (!bNodeIndexContainsBestNodeIndex)
263         Объявляет — bool bOtherNodeIndexContainsBestNodeIndex = false;
264         Перебор — for (int32 OtherNodeIndex : NodesToSearch)
266           Вызывает SubTreeNodeIndexesTempBuffer.Reset()
267           Вызывает GetSubTreeNodeIndexes(OtherNodeIndex, SubTreeNodeIndexesTempBuffer)
268           Записывает в bOtherNodeIndexContainsBestNodeIndex значение SubTreeNodeIndexesTempBuffer.Contains(BestNodeIndex)
269           Если (bOtherNodeIndexContainsBestNodeIndex)
271             Выходит из ближайшего цикла или switch — break;
275         Если (!bOtherNodeIndexContainsBestNodeIndex)
277           Вызывает UE_LOGF(LogPoseSearch, Error, "FVPTree::FindNeighbors - we couldn't find the best node...")
284   Если (QueryDistance <= Tau)
286     Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
287       Если (bBestNodeIndexFound)
289         Вызывает ResultSet.AddPoint(QueryDistance, Node.Index, BestNodeIndex)
291       Фрагмент с неоднозначным синтаксисом — else
294     Вызывает ResultSet.AddPoint(QueryDistance, Node.Index)
297     Если (ResultSet.IsFull())
299       Записывает в Tau значение ResultSet.GetWorstDistance()
302   Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
303     Объявляет — else if (NodeIndex == BestNodeIndex)
305     Вызывает UE_LOGF(LogPoseSearch, Error, "FVPTree::FindNeighbors - we had the best node in our hands and let it slipped away...")
308     Объявляет — bool bIsBestNodeStillReachable = false;
310   Если (Node.LeftIndex != INDEX_NONE && QueryDistance < Node.Distance + Tau)
312     Вызывает NodesToSearch.Emplace(Node.LeftIndex)
313     Ветка препроцессора — #if !NO_LOGGING
314       Если (NodesToSearch.Num() > NodesToSearchDefaultMaxSize)
316         Вызывает UE_LOGF(LogPoseSearch, Warning, "FVPTree::FindNeighbors - requested more than preallocated NodesToSearch data size 'NodesToSearchDefaultMaxSize' (%d / %d)", NodesToSearch.Num(), NodesToSearchDefaultMaxSize)
320     Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
321       Если (bNodeIndexContainsBestNodeIndex)
323         Вызывает SubTreeNodeIndexesTempBuffer.Reset()
324         Вызывает GetSubTreeNodeIndexes(Node.LeftIndex, SubTreeNodeIndexesTempBuffer)
325         Объявляет — const bool bLeftIndexContainsBestNodeIndex = SubTreeNodeIndexesTempBuffer.Contains(BestNodeIndex);
326         Обновляет bIsBestNodeStillReachable операцией |= с bLeftIndexContainsBestNodeIndex
331   Если (Node.RightIndex != INDEX_NONE && QueryDistance >= Node.Distance - Tau)
333     Вызывает NodesToSearch.Emplace(Node.RightIndex)
334     Ветка препроцессора — #if !NO_LOGGING
335       Если (NodesToSearch.Num() > NodesToSearchDefaultMaxSize)
337         Вызывает UE_LOGF(LogPoseSearch, Warning, "FVPTree::FindNeighbors - requested more than preallocated NodesToSearch data size 'NodesToSearchDefaultMaxSize' (%d / %d)", NodesToSearch.Num(), NodesToSearchDefaultMaxSize)
341     Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
342       Если (bNodeIndexContainsBestNodeIndex)
344         Вызывает SubTreeNodeIndexesTempBuffer.Reset()
345         Вызывает GetSubTreeNodeIndexes(Node.RightIndex, SubTreeNodeIndexesTempBuffer)
346         Объявляет — const bool bRightIndexContainsBestNodeIndex = SubTreeNodeIndexesTempBuffer.Contains(BestNodeIndex);
347         Обновляет bIsBestNodeStillReachable операцией |= с bRightIndexContainsBestNodeIndex
352   Ветка препроцессора — #if VALIDATE_FINDNEIGHBORS
353     Если (bNodeIndexContainsBestNodeIndex != bIsBestNodeStillReachable)
355       Вызывает UE_LOGF(LogPoseSearch, Error, "FVPTree::FindNeighbors - we lost strack of the best node...")
```

<a id="sym-88183"></a>

## UE::PoseSearch::FVPTree::Reset

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 361 · prototype

```
void UE::PoseSearch::FVPTree::Reset()
```

[Разбор связанной реализации](symbols-0087.md#sym-86738)

<a id="sym-88184"></a>

## UE::PoseSearch::FVPTree::GetAllocatedSize

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 363 · prototype

```
SIZE_T UE::PoseSearch::FVPTree::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0087.md#sym-86739)

<a id="sym-88185"></a>

## UE::PoseSearch::FVPTree::operator ==

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 365 · prototype

```
bool UE::PoseSearch::FVPTree::operator ==(const FVPTree & Other) const
```

[Разбор связанной реализации](symbols-0087.md#sym-86740)

<a id="sym-88186"></a>

## UE::PoseSearch::FVPTree::GetSubTreeNodeIndexes

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 370 · function

```
void UE::PoseSearch::FVPTree::GetSubTreeNodeIndexes(int32 RootNodeIndex,TArray<int32> & NodeIndexes) const
```

AST · строки 370–378

```
372 Если (RootNodeIndex != INDEX_NONE)
374   Вызывает NodeIndexes.Add(RootNodeIndex)
375   Вызывает GetSubTreeNodeIndexes(Nodes[RootNodeIndex].LeftIndex, NodeIndexes)
376   Вызывает GetSubTreeNodeIndexes(Nodes[RootNodeIndex].RightIndex, NodeIndexes)
```

<a id="sym-88187"></a>

## UE::PoseSearch::FVPTree::ChooseVantagePointMappingIndex

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 382 · function

```
void UE::PoseSearch::FVPTree::ChooseVantagePointMappingIndex(const TDataSource & DataSource,TArrayView<FIndexDistance> DataSourceIndexMapping,FRandomStream & RandStream) const
```

AST · строки 382–393

```
385 Объявляет — const int32 VantagePointMappingIndex = FMath::FloorToInt32(RandStream.FRand() * DataSourceIndexMapping.Num());
388 Объявляет — const int32 VantagePointDataIndex = DataSourceIndexMapping[VantagePointMappingIndex].Index;
390 Записывает в DataSourceIndexMapping[VantagePointMappingIndex] значение DataSourceIndexMapping[0].Index
391 Записывает в DataSourceIndexMapping[0].Index значение VantagePointDataIndex
392 Записывает в DataSourceIndexMapping[0].Distance значение VPTreeScalar(0)
```

<a id="sym-88188"></a>

## UE::PoseSearch::FVPTree::CacheDistancesFromVantagePoint

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 396 · function

```
void UE::PoseSearch::FVPTree::CacheDistancesFromVantagePoint(const TDataSource & DataSource,TArrayView<FIndexDistance> DataSourceIndexMapping) const
```

AST · строки 396–406

```
398 Записывает в DataSourceIndexMapping[0].Distance значение VPTreeScalar(0)
399 Объявляет — const int32 VantagePointDataIndex = DataSourceIndexMapping[0].Index;
401 Вызывает ParallelFor(DataSourceIndexMapping.Num() - 1, [&DataSource, &DataSourceIndexMapping, VantagePointDataIndex](int32 ParallelForIndex) { FIndexDistance& IndexDistance = DataSourceIndexMapping[ParallelForIndex + 1]; IndexDistance.Distance = TDataSource::GetDistance(DataSource[VantagePointDataIndex], DataSource[IndexDistance.Index]); })
```

<a id="sym-88189"></a>

## UE::PoseSearch::FVPTree::CacheDistancesFromVantagePoint::__anon615817aa0302

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 402 · function

```
UE::PoseSearch::FVPTree::CacheDistancesFromVantagePoint::__anon615817aa0302(int32 ParallelForIndex)
```

Лямбда AST · строки 402–405

```
401 Захват лямбды — [&DataSource, &DataSourceIndexMapping, VantagePointDataIndex]
403 Объявляет — FIndexDistance& IndexDistance = DataSourceIndexMapping[ParallelForIndex + 1];
404 Записывает в IndexDistance.Distance значение TDataSource::GetDistance(DataSource[VantagePointDataIndex], DataSource[IndexDistance.Index])
```

<a id="sym-88190"></a>

## UE::PoseSearch::FVPTree::ConstructRecursive

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 409 · function

```
int32 UE::PoseSearch::FVPTree::ConstructRecursive(const TDataSource & DataSource,TArrayView<FIndexDistance> DataSourceIndexMapping,FRandomStream & RandStream)
```

AST · строки 409–443

```
411 Объявляет — int32 NodeIndex = INDEX_NONE;
412 Объявляет — const int32 Num = DataSourceIndexMapping.Num();
413 Если (Num > 0)
415   Записывает в NodeIndex значение Nodes.Num()
416   Вызывает Nodes.SetNum(NodeIndex + 1)
418   Если (Num > 1)
420     Вызывает ChooseVantagePointMappingIndex(DataSource, DataSourceIndexMapping, RandStream)
421     Вызывает CacheDistancesFromVantagePoint(DataSource, DataSourceIndexMapping)
423     Записывает в Nodes[NodeIndex].Index значение DataSourceIndexMapping[0].Index
426     Вызывает DataSourceIndexMapping.Slice(1, Num - 1).StableSort([](const FIndexDistance& A, const FIndexDistance& B) { return A.Distance < B.Distance; })
432     Объявляет — const int32 MedianMappingIndex = Num / 2;
433     Записывает в Nodes[NodeIndex].Distance значение DataSourceIndexMapping[MedianMappingIndex - 1].Distance
434     Записывает в Nodes[NodeIndex].LeftIndex значение ConstructRecursive(DataSource, DataSourceIndexMapping.Slice(1, MedianMappingIndex - 1), RandStream)
435     Записывает в Nodes[NodeIndex].RightIndex значение ConstructRecursive(DataSource, DataSourceIndexMapping.Slice(MedianMappingIndex, Num - MedianMappingIndex), RandStream)
437   Иначе
439     Записывает в Nodes[NodeIndex].Index значение DataSourceIndexMapping[0].Index
442 Возвращает NodeIndex
```

<a id="sym-88191"></a>

## UE::PoseSearch::FVPTree::ConstructRecursive::__anon615817aa0402

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 427 · function

```
UE::PoseSearch::FVPTree::ConstructRecursive::__anon615817aa0402(const FIndexDistance& A, const FIndexDistance& B)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — []
428 Возвращает A.Distance < B.Distance
```

<a id="sym-88192"></a>

## UE::PoseSearch::FVPTree::TestConstructRecursive

Plugins/Animation/PoseSearch/Source/Runtime/Public/PoseSearch/VPTree.h, строка 446 · function

```
bool UE::PoseSearch::FVPTree::TestConstructRecursive(const TDataSource & DataSource,int32 NodeIndex,TArray<int32> & SubTreeNodeIndexesTempBuffer) const
```

AST · строки 446–486

```
448 Если (NodeIndex == INDEX_NONE)
450   Возвращает true
453 Объявляет — const FVPTreeNode Node = Nodes[NodeIndex];
456 Вызывает SubTreeNodeIndexesTempBuffer.Reset()
457 Вызывает GetSubTreeNodeIndexes(Node.LeftIndex, SubTreeNodeIndexesTempBuffer)
458 Перебор — for (int32 SubTreeNodeIndex : SubTreeNodeIndexesTempBuffer)
460   Объявляет — const VPTreeScalar Distance = TDataSource::GetDistance(DataSource[Nodes[NodeIndex].Index], DataSource[Nodes[SubTreeNodeIndex].Index]);
461   Если (Distance > Nodes[NodeIndex].Distance)
463     Возвращает false
468 Вызывает SubTreeNodeIndexesTempBuffer.Reset()
469 Вызывает GetSubTreeNodeIndexes(Node.RightIndex, SubTreeNodeIndexesTempBuffer)
470 Перебор — for (int32 SubTreeNodeIndex : SubTreeNodeIndexesTempBuffer)
472   Объявляет — const VPTreeScalar Distance = TDataSource::GetDistance(DataSource[Nodes[NodeIndex].Index], DataSource[Nodes[SubTreeNodeIndex].Index]);
473   Если (Distance <= Nodes[NodeIndex].Distance)
475     Возвращает false
480 Если (!TestConstructRecursive(DataSource, Node.LeftIndex, SubTreeNodeIndexesTempBuffer))
482   Возвращает false
485 Возвращает TestConstructRecursive(DataSource, Node.RightIndex, SubTreeNodeIndexesTempBuffer)
```

<a id="sym-88193"></a>

## UAnimGraphNode_RigLogic::UAnimGraphNode_RigLogic

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Private/AnimGraphNode_RigLogic.cpp, строка 11 · function

```
UAnimGraphNode_RigLogic::UAnimGraphNode_RigLogic(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-88194"></a>

## UAnimGraphNode_RigLogic::ValidateAnimNodeDuringCompilation

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Private/AnimGraphNode_RigLogic.cpp, строка 15 · function

```
void UAnimGraphNode_RigLogic::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

Передаёт управление Super::ValidateAnimNodeDuringCompilation с аргументами ForSkeleton, MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-88195"></a>

## UAnimGraphNode_RigLogic::GetTooltipText

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Private/AnimGraphNode_RigLogic.cpp, строка 20 · function

```
FText UAnimGraphNode_RigLogic::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RigLogic_Tooltip", "Rig Logic Animation Node". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("AnimGraphNode_RigLogic_Tooltip", "Rig Logic Animation Node")
```

<a id="sym-88196"></a>

## UAnimGraphNode_RigLogic::GetNodeTitle

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Private/AnimGraphNode_RigLogic.cpp, строка 25 · function

```
FText UAnimGraphNode_RigLogic::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RigLogic_Title", "AnimNode_RigLogic". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("AnimGraphNode_RigLogic_Title", "AnimNode_RigLogic")
```

<a id="sym-88197"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Private/RigLogicDeveloper.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogRigLogicDeveloper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-88198"></a>

## FRigLogicDeveloperModule::StartupModule

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Private/RigLogicDeveloper.cpp, строка 11 · function

```
void FRigLogicDeveloperModule::StartupModule()
```

AST · строки 11–19

```
13 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
14 Объявляет — FMessageLogInitializationOptions InitOptions;
15 Записывает в InitOptions.bShowFilters значение true
16 Записывает в InitOptions.bShowPages значение false
17 Записывает в InitOptions.bAllowClear значение true
18 Вызывает MessageLogModule.RegisterLogListing("RigLogicLog", LOCTEXT("RigLogicLog", "RigLogic Log"), InitOptions)
```

<a id="sym-88199"></a>

## FRigLogicDeveloperModule::ShutdownModule

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Private/RigLogicDeveloper.cpp, строка 21 · function

```
void FRigLogicDeveloperModule::ShutdownModule()
```

AST · строки 21–25

```
23 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
24 Вызывает MessageLogModule.UnregisterLogListing("RigLogicLog")
```

<a id="sym-88200"></a>

## UAnimGraphNode_RigLogic::GetTooltipText

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Public/AnimGraphNode_RigLogic.h, строка 20 · prototype

```
UE_API FText UAnimGraphNode_RigLogic::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88195)

<a id="sym-88201"></a>

## UAnimGraphNode_RigLogic::GetNodeTitle

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Public/AnimGraphNode_RigLogic.h, строка 21 · prototype

```
UE_API FText UAnimGraphNode_RigLogic::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88196)

<a id="sym-88202"></a>

## UAnimGraphNode_RigLogic::ValidateAnimNodeDuringCompilation

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Public/AnimGraphNode_RigLogic.h, строка 24 · prototype

```
UE_API void UAnimGraphNode_RigLogic::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0089.md#sym-88194)

<a id="sym-88203"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Public/RigLogicDeveloper.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigLogicDeveloper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-88204"></a>

## FRigLogicDeveloperModule::StartupModule

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Public/RigLogicDeveloper.h, строка 15 · prototype

```
UE_API void FRigLogicDeveloperModule::StartupModule()
```

[Разбор связанной реализации](symbols-0089.md#sym-88198)

<a id="sym-88205"></a>

## FRigLogicDeveloperModule::ShutdownModule

Plugins/Animation/RigLogic/Source/RigLogicDeveloper/Public/RigLogicDeveloper.h, строка 16 · prototype

```
UE_API void FRigLogicDeveloperModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0089.md#sym-88199)

<a id="sym-88206"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDNAAssetDefinition,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-88207"></a>

## MenuExtention_SkelMeshDNAAsset::ExecuteDNAImport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 24 · function

```
void MenuExtention_SkelMeshDNAAsset::ExecuteDNAImport(const UContentBrowserAssetContextMenuContext * InCBContext)
```

AST · строки 24–38

```
26 Объявляет — UDNAImporter* DNAImporter = NewObject<UDNAImporter>();
27 Объявляет — TArray<USkeletalMesh*> SkeletalMeshes;
28 Перебор — for(const FAssetData& SelectedSkeletalMesh : InCBContext->SelectedAssets)
30   Вызывает SkeletalMeshes.Add(Cast<USkeletalMesh>(SelectedSkeletalMesh.GetAsset()))
33 Если (!DNAImporter->ImportDNAWithPrompt(SkeletalMeshes))
35   Объявляет — const FText Message = LOCTEXT("DNAImportFromSkeletalMeshMenuFail", "Importing of DNA failed");
36   Вызывает UE_LOGFMT(LogDNAAssetDefinition, Error, "{Name}", *Message.ToString())
```

<a id="sym-88208"></a>

## MenuExtention_SkelMeshDNAAsset::ExecuteDNAExport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 40 · function

```
void MenuExtention_SkelMeshDNAAsset::ExecuteDNAExport(const UContentBrowserAssetContextMenuContext * InCBContext)
```

AST · строки 40–47

```
42 Объявляет — UDNA* DNAAsset = Cast<UDNA>(InCBContext->SelectedAssets[0].GetAsset());
44 Объявляет — UDNAImporter* DNAImporter = NewObject<UDNAImporter>();
46 Вызывает DNAImporter->ExportDNAWithPrompt(DNAAsset)
```

<a id="sym-88209"></a>

## MenuExtention_SkelMeshDNAAsset::ExecuteDNAConversion

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 49 · function

```
void MenuExtention_SkelMeshDNAAsset::ExecuteDNAConversion(const UContentBrowserAssetContextMenuContext * InCBContext)
```

AST · строки 49–60

```
51 Объявляет — UDNAImporter* DNAImporter = NewObject<UDNAImporter>();
52 Перебор — for (const FAssetData& SelectedSkeletalMesh : InCBContext->SelectedAssets)
54   Объявляет — USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(SelectedSkeletalMesh.GetAsset());
55   Если (SkelMesh->GetAssetUserData<UDNAAsset>())
57     Вызывает DNAImporter->ConvertFromLegacyAssetUserData(SkelMesh)
```

<a id="sym-88210"></a>

## MenuExtention_SkelMeshDNAAsset::ExtendDNASkelMeshAssetActions

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 62 · function

```
void MenuExtention_SkelMeshDNAAsset::ExtendDNASkelMeshAssetActions()
```

AST · строки 62–145

```
64 Объявляет — FToolMenuOwnerScoped OwnderScoped(UE_MODULE_NAME);
66 Вызывает UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(USkeletalMesh::StaticClass()) ->AddDynamicSection( NAME_None, FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext< UContentBrowserAssetContextMenuContext>(); if (Context && Context->SelectedAssets.Num() > 0) { FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("GetAssetActions")); Section.AddSubMenu( "SkeletalMeshDNASubmenu", LOCTEXT("DNASkeletalMeshSubmenu", "MetaHuman DNA"), LOCTEXT("DNAImportSubmenu_ToolTip", "DNA related actions"), FNewToolMenuDelegate::CreateLambda([Context](UToolMenu* SubMenu) { FToolMenuSection& SubSection = SubMenu->AddSection( "DNA Asset Actions", LOCTEXT("DNAAssetActions", "DNA Actions")); { const FText Label = LOCTEXT("DNAAsset_Import", "Import DNA Asset"); const FText Tooltip = LOCTEXT("DNAAsset_ImportTooltip", "Import a new DNA Asset and attach it to this Skeletal Mesh"); const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Icons.MetaHuman" }; const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteDNAImport, Context) ); SubSection.AddMenuEntry(TEXT("DNAAsset_Import"), Label, Tooltip, Icon, UIAction); } { for (FAssetData SelectedSkeletalMesh : Context->SelectedAssets) { USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(SelectedSkeletalMesh.GetAsset()); if(SkelMesh->GetAssetUserData<UDNAAsset>()) { const FText Label = LOCTEXT("DNAAsset_Convert", "Create DNA Asset"); const FText Tooltip = LOCTEXT("DNAAsset_ConvertTooltip", "Convert DNA asset user data to full DNA asset which is attached to this Skeletal Mesh"); const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Icons.MetaHuman" }; const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteDNAConversion, Context) ); SubSection.AddMenuEntry(TEXT("DNAAsset_Convert"), Label, Tooltip, Icon, UIAction); break; } } } }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Import") ); } } ) )
119 Вызывает UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDNA::StaticClass()) ->AddDynamicSection( NAME_None, FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext< UContentBrowserAssetContextMenuContext>(); if (Context && Context->SelectedAssets.Num() > 0) { FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("GetAssetActions")); { { const FText Label = LOCTEXT("DNAAssetExport", "Export DNA"); const FText Tooltip = LOCTEXT("DNAAssetExportTooltip", "Export DNA file from this asset"); const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Themes.Export" }; const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteDNAExport, Context) ); Section.AddMenuEntry(TEXT("DNAAsssetExport"), Label, Tooltip, Icon, UIAction); } } } } ) )
```

<a id="sym-88211"></a>

## MenuExtention_SkelMeshDNAAsset::ExtendDNASkelMeshAssetActions::__anon601a8c0b0102

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 71 · function

```
MenuExtention_SkelMeshDNAAsset::ExtendDNASkelMeshAssetActions::__anon601a8c0b0102(UToolMenu* InMenu)
```

Лямбда AST · строки 71–115

```
70 Захват лямбды — []
72 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext< UContentBrowserAssetContextMenuContext>();
73 Если (Context && Context->SelectedAssets.Num() > 0)
75   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("GetAssetActions"));
76   Вызывает Section.AddSubMenu( "SkeletalMeshDNASubmenu", LOCTEXT("DNASkeletalMeshSubmenu", "MetaHuman DNA"), LOCTEXT("DNAImportSubmenu_ToolTip", "DNA related actions"), FNewToolMenuDelegate::CreateLambda([Context](UToolMenu* SubMenu) { FToolMenuSection& SubSection = SubMenu->AddSection( "DNA Asset Actions", LOCTEXT("DNAAssetActions", "DNA Actions")); { const FText Label = LOCTEXT("DNAAsset_Import", "Import DNA Asset"); const FText Tooltip = LOCTEXT("DNAAsset_ImportTooltip", "Import a new DNA Asset and attach it to this Skeletal Mesh"); const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Icons.MetaHuman" }; const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteDNAImport, Context) ); SubSection.AddMenuEntry(TEXT("DNAAsset_Import"), Label, Tooltip, Icon, UIAction); } { for (FAssetData SelectedSkeletalMesh : Context->SelectedAssets) { USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(SelectedSkeletalMesh.GetAsset()); if(SkelMesh->GetAssetUserData<UDNAAsset>()) { const FText Label = LOCTEXT("DNAAsset_Convert", "Create DNA Asset"); const FText Tooltip = LOCTEXT("DNAAsset_ConvertTooltip", "Convert DNA asset user data to full DNA asset which is attached to this Skeletal Mesh"); const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Icons.MetaHuman" }; const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteDNAConversion, Context) ); SubSection.AddMenuEntry(TEXT("DNAAsset_Convert"), Label, Tooltip, Icon, UIAction); break; } } } }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Import") )
```

<a id="sym-88212"></a>

## MenuExtention_SkelMeshDNAAsset::ExtendDNASkelMeshAssetActions::__anon601a8c0b0102::__anon601a8c0b0202

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 81 · function

```
MenuExtention_SkelMeshDNAAsset::ExtendDNASkelMeshAssetActions::__anon601a8c0b0102::__anon601a8c0b0202(UToolMenu* SubMenu)
```

Лямбда AST · строки 81–110

```
80 Захват лямбды — [Context]
82 Объявляет — FToolMenuSection& SubSection = SubMenu->AddSection( "DNA Asset Actions", LOCTEXT("DNAAssetActions", "DNA Actions"));
85 Объявляет — const FText Label = LOCTEXT("DNAAsset_Import", "Import DNA Asset");
86 Объявляет — const FText Tooltip = LOCTEXT("DNAAsset_ImportTooltip", "Import a new DNA Asset and attach it to this Skeletal Mesh");
87 Объявляет — const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Icons.MetaHuman" };
88 Объявляет — const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteDNAImport, Context) );
91 Вызывает SubSection.AddMenuEntry(TEXT("DNAAsset_Import"), Label, Tooltip, Icon, UIAction)
94 Перебор — for (FAssetData SelectedSkeletalMesh : Context->SelectedAssets)
96   Объявляет — USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(SelectedSkeletalMesh.GetAsset());
97   Если (SkelMesh->GetAssetUserData<UDNAAsset>())
99     Объявляет — const FText Label = LOCTEXT("DNAAsset_Convert", "Create DNA Asset");
100     Объявляет — const FText Tooltip = LOCTEXT("DNAAsset_ConvertTooltip", "Convert DNA asset user data to full DNA asset which is attached to this Skeletal Mesh");
101     Объявляет — const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Icons.MetaHuman" };
102     Объявляет — const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteDNAConversion, Context) );
105     Вызывает SubSection.AddMenuEntry(TEXT("DNAAsset_Convert"), Label, Tooltip, Icon, UIAction)
106     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-88213"></a>

## MenuExtention_SkelMeshDNAAsset::ExtendDNASkelMeshAssetActions::__anon601a8c0b0302

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 124 · function

```
MenuExtention_SkelMeshDNAAsset::ExtendDNASkelMeshAssetActions::__anon601a8c0b0302(UToolMenu* InMenu)
```

Лямбда AST · строки 124–141

```
123 Захват лямбды — []
125 Объявляет — const UContentBrowserAssetContextMenuContext* Context = InMenu->FindContext< UContentBrowserAssetContextMenuContext>();
126 Если (Context && Context->SelectedAssets.Num() > 0)
128   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("GetAssetActions"));
131   Объявляет — const FText Label = LOCTEXT("DNAAssetExport", "Export DNA");
132   Объявляет — const FText Tooltip = LOCTEXT("DNAAssetExportTooltip", "Export DNA file from this asset");
133   Объявляет — const FSlateIcon Icon{ FAppStyle::GetAppStyleSetName(), "Themes.Export" };
134   Объявляет — const FUIAction UIAction = FUIAction( FExecuteAction::CreateStatic(&ExecuteDNAExport, Context) );
137   Вызывает Section.AddMenuEntry(TEXT("DNAAsssetExport"), Label, Tooltip, Icon, UIAction)
```

<a id="sym-88214"></a>

## MenuExtention_SkelMeshDNAAsset::__anon601a8c0b0402

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 150 · function

```
MenuExtention_SkelMeshDNAAsset::__anon601a8c0b0402
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — []
151 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateStatic(&ExtendDNASkelMeshAssetActions))
```

<a id="sym-88215"></a>

## UAssetDefinition_DNAAsset::GetAssetDisplayName

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 157 · function

```
FText UAssetDefinition_DNAAsset::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DNAAssetDisplayName", "DNA". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает LOCTEXT("DNAAssetDisplayName", "DNA")
```

<a id="sym-88216"></a>

## UAssetDefinition_DNAAsset::GetAssetColor

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 162 · function

```
FLinearColor UAssetDefinition_DNAAsset::GetAssetColor() const
```

AST · строки 162–165

```
164 Возвращает FColor::Green
```

<a id="sym-88217"></a>

## UAssetDefinition_DNAAsset::GetAssetClass

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 167 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DNAAsset::GetAssetClass() const
```

Возвращает результат UDNA::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает UDNA::StaticClass()
```

<a id="sym-88218"></a>

## UAssetDefinition_DNAAsset::GetAssetCategories

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 172 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DNAAsset::GetAssetCategories() const
```

AST · строки 172–176

```
174 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath{ LOCTEXT("MetaHumanAssetCategoryPath", "MetaHuman") } };
175 Возвращает Categories
```

<a id="sym-88219"></a>

## UAssetDefinition_DNAAsset::LoadThumbnailInfo

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 179 · function

```
UThumbnailInfo * UAssetDefinition_DNAAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

AST · строки 179–182

```
181 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAssetData.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-88220"></a>

## UAssetDefinition_DNAAsset::OpenAssets

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 184 · function

```
EAssetCommandResult UAssetDefinition_DNAAsset::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

Возвращает результат Super::OpenAssets с аргументами InOpenArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–188

```
187 Возвращает Super::OpenAssets(InOpenArgs)
```

<a id="sym-88221"></a>

## UAssetDefinition_DNAAsset::GetSourceFiles

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.cpp, строка 190 · function

```
EAssetCommandResult UAssetDefinition_DNAAsset::GetSourceFiles(const FAssetSourceFilesArgs & InArgs,TFunctionRef<bool (const FAssetSourceFilesResult & InSourceFile)> SourceFileFunc) const
```

AST · строки 190–235

```
192 Перебор — for (const FAssetData& AssetData : InArgs.Assets)
194   Если (const UDNA* DNAAsset = Cast<UDNA>(AssetData.GetAsset()))
196     Если (DNAAsset->AssetImportData)
198       Объявляет — const FAssetImportInfo& ImportInfo = DNAAsset->AssetImportData->GetSourceData();
200       Перебор — for (const FAssetImportInfo::FSourceFile& SourceFile : ImportInfo.SourceFiles)
202         Объявляет — FAssetSourceFilesResult Result;
204         Объявляет — FString ResolvedFilename = UAssetImportData::ResolveImportFilename( SourceFile.RelativeFilename, DNAAsset->GetPackage());
208         Если (InArgs.FilePathFormat == EPathUse::Display)
210           Записывает в Result.FilePath значение FPaths::GetCleanFilename(ResolvedFilename)
212         Иначе
214           Записывает в Result.FilePath значение ResolvedFilename
217         Записывает в Result.DisplayLabel значение SourceFile.DisplayLabelName.IsEmpty() ? Result.FilePath : SourceFile.DisplayLabelName
220         Записывает в Result.Timestamp значение SourceFile.Timestamp
221         Записывает в Result.FileHash значение SourceFile.FileHash
223         Если (!SourceFileFunc(Result))
225           Выходит из ближайшего цикла или switch — break;
229       Возвращает EAssetCommandResult::Handled
234 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-88222"></a>

## UAssetDefinition_DNAAsset::GetAssetDisplayName

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.h, строка 16 · prototype

```
FText UAssetDefinition_DNAAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88215)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-88223"></a>

## UAssetDefinition_DNAAsset::GetAssetColor

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_DNAAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88216)

<a id="sym-88224"></a>

## UAssetDefinition_DNAAsset::GetAssetClass

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DNAAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88217)

<a id="sym-88225"></a>

## UAssetDefinition_DNAAsset::GetAssetCategories

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.h, строка 19 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DNAAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88218)

<a id="sym-88226"></a>

## UAssetDefinition_DNAAsset::LoadThumbnailInfo

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.h, строка 20 · prototype

```
UThumbnailInfo * UAssetDefinition_DNAAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88219)

<a id="sym-88227"></a>

## UAssetDefinition_DNAAsset::OpenAssets

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_DNAAsset::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88220)

<a id="sym-88228"></a>

## UAssetDefinition_DNAAsset::GetSourceFiles

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.h, строка 22 · prototype

```
EAssetCommandResult UAssetDefinition_DNAAsset::GetSourceFiles(const FAssetSourceFilesArgs & InArgs,TFunctionRef<bool (const FAssetSourceFilesResult & InSourceFile)> SourceFileFunc) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88221)

<a id="sym-88229"></a>

## UAssetDefinition_DNAAsset::CanImport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/AssetDefinitions/AssetDefinition_DNAAsset.h, строка 23 · function

```
bool UAssetDefinition_DNAAsset::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-88230"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/Commandlets/ConvertLegacyDNAAssetsCommandlet.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogConvertLegacyDNA,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-88231"></a>

## UE::RigLogic::ConvertLegacyDNA::ParseSwitch

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/Commandlets/ConvertLegacyDNAAssetsCommandlet.cpp, строка 38 · function

```
bool UE::RigLogic::ConvertLegacyDNA::ParseSwitch(const FString & Params,const TCHAR * SwitchName)
```

Возвращает результат FParse::Param с аргументами *Params, SwitchName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–45

```
44 Возвращает FParse::Param(*Params, SwitchName)
```

<a id="sym-88232"></a>

## UE::RigLogic::ConvertLegacyDNA::ParseValue

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/Commandlets/ConvertLegacyDNAAssetsCommandlet.cpp, строка 47 · function

```
FString UE::RigLogic::ConvertLegacyDNA::ParseValue(const FString & Params,const TCHAR * Key,const FString & Default)
```

AST · строки 47–57

```
49 Объявляет — FString Value;
50 Если (FParse::Value(*Params, Key, Value))
52   Вызывает Value.TrimQuotesInline()
53   Вызывает Value.TrimStartAndEndInline()
54   Возвращает Value
56 Возвращает Default
```

<a id="sym-88233"></a>

## UE::RigLogic::ConvertLegacyDNA::PrintHelp

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/Commandlets/ConvertLegacyDNAAssetsCommandlet.cpp, строка 59 · function

```
void UE::RigLogic::ConvertLegacyDNA::PrintHelp()
```

AST · строки 59–85

```
61 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT(""))
62 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("ConvertLegacyDNAAssets - Convert legacy UDNAAsset user-data on SkeletalMeshes"))
63 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("                          into standalone UDNA assets."))
64 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT(""))
65 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("Usage:"))
66 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  UnrealEditor-Cmd.exe <Project>.uproject -run=ConvertLegacyDNAAssets [options]"))
67 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT(""))
68 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("Options:"))
69 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  -PathFilter=<MountedPath>   Limit scan to this content path (default: /Game)."))
70 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("                              Example: -PathFilter=/Game/MetaHumans"))
71 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  -DryRun                     Report what would change but do not save."))
72 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  -NoSCC                      Do not check files out from source control."))
73 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  -ReimportFromSource         Re-import each mesh's original .dna file (when"))
74 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("                              available) instead of converting in place."))
75 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  -Verbose                    Verbose per-asset logging."))
76 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  -ResaveDNA                  Phase 2: also load and resave every UDNA / orphan"))
77 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("                              UDNAAsset under the path filter so the on-disk"))
78 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("                              FDNAAssetCustomVersion is bumped to LatestVersion."))
79 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("                              Equivalent to running -run=ResavePackages afterwards."))
80 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  -help                       Print this help and exit."))
81 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT(""))
82 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("If you do not pass -ResaveDNA, follow up with -run=ResavePackages instead:"))
83 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  -run=ResavePackages -PackageFolder=/Game/MetaHumans -AutoCheckOut -AutoCheckIn"))
84 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT(""))
```

<a id="sym-88234"></a>

## UE::RigLogic::ConvertLegacyDNA::TrySavePackage

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/Commandlets/ConvertLegacyDNAAssetsCommandlet.cpp, строка 87 · function

```
bool UE::RigLogic::ConvertLegacyDNA::TrySavePackage(UPackage * Package,bool bUseSCC)
```

AST · строки 87–138

```
89 Если (!Package)
91   Возвращает false
94 Объявляет — const FString PackageName = Package->GetName();
95 Объявляет — FString Filename;
96 Если (!FPackageName::TryConvertLongPackageNameToFilename(PackageName, Filename, FPackageName::GetAssetPackageExtension()))
98   Вызывает UE_LOG(LogConvertLegacyDNA, Error, TEXT("Failed to resolve filename for package %s"), *PackageName)
99   Возвращает false
103 Объявляет — const FString DirName = FPaths::GetPath(Filename);
104 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
105 Если (!PlatformFile.DirectoryExists(*DirName))
107   Вызывает PlatformFile.CreateDirectoryTree(*DirName)
110 Если (bUseSCC && ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
112   Если (PlatformFile.FileExists(*Filename))
114     Если (!USourceControlHelpers::CheckOutOrAddFile(Filename, /*bSilent=*/true))
116       Вызывает UE_LOG(LogConvertLegacyDNA, Warning, TEXT("Source control check-out failed for %s; attempting save anyway."), *Filename)
121 Иначе
121   Если (PlatformFile.FileExists(*Filename) && PlatformFile.IsReadOnly(*Filename))
124     Вызывает PlatformFile.SetReadOnly(*Filename, false)
127 Объявляет — FSavePackageArgs SaveArgs;
128 Записывает в SaveArgs.TopLevelFlags значение RF_Public | RF_Standalone
129 Записывает в SaveArgs.SaveFlags значение SAVE_None
130 Записывает в SaveArgs.Error значение GError
132 Объявляет — const bool bSaved = UPackage::SavePackage(Package, /*Asset=*/nullptr, *Filename, SaveArgs);
133 Если (!bSaved)
135   Вызывает UE_LOG(LogConvertLegacyDNA, Error, TEXT("SavePackage failed for %s"), *PackageName)
137 Возвращает bSaved
```

<a id="sym-88235"></a>

## UConvertLegacyDNAAssetsCommandlet::UConvertLegacyDNAAssetsCommandlet

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/Commandlets/ConvertLegacyDNAAssetsCommandlet.cpp, строка 141 · function

```
UConvertLegacyDNAAssetsCommandlet::UConvertLegacyDNAAssetsCommandlet()
```

AST · строки 141–149

```
143 Записывает в IsClient значение false
144 Записывает в IsServer значение false
145 Записывает в IsEditor значение true
146 Записывает в LogToConsole значение true
147 Записывает в ShowErrorCount значение true
148 Записывает в FastExit значение false
```

<a id="sym-88236"></a>

## UConvertLegacyDNAAssetsCommandlet::Main

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/Commandlets/ConvertLegacyDNAAssetsCommandlet.cpp, строка 151 · function

```
int32 UConvertLegacyDNAAssetsCommandlet::Main(const FString & Params)
```

AST · строки 151–570

```
153 Объявляет — using namespace UE::RigLogic::ConvertLegacyDNA;
155 Если (ParseSwitch(Params, TEXT("help")))
157   Вызывает PrintHelp()
158   Возвращает 0
161 Объявляет — const FString PathFilter = ParseValue(Params, TEXT("PathFilter="), TEXT("/Game"));
162 Объявляет — const bool bDryRun = ParseSwitch(Params, TEXT("DryRun"));
163 Объявляет — const bool bNoSCC = ParseSwitch(Params, TEXT("NoSCC"));
164 Объявляет — const bool bReimportFromSrc = ParseSwitch(Params, TEXT("ReimportFromSource"));
165 Объявляет — const bool bVerbose = ParseSwitch(Params, TEXT("Verbose"));
166 Объявляет — const bool bResaveDNA = ParseSwitch(Params, TEXT("ResaveDNA"));
167 Объявляет — const bool bUseSCC = !bNoSCC;
169 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("ConvertLegacyDNAAssets starting"))
170 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  PathFilter         : %s"), *PathFilter)
171 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  DryRun             : %s"), bDryRun ? TEXT("true") : TEXT("false"))
172 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  SourceControl      : %s"), bUseSCC ? TEXT("on") : TEXT("off"))
173 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  ReimportFromSource : %s"), bReimportFromSrc ? TEXT("true") : TEXT("false"))
174 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  ResaveDNA          : %s"), bResaveDNA ? TEXT("true") : TEXT("false"))
177 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
178 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
180 Объявляет — TArray<FString> ScanPaths = { PathFilter };
181 Вызывает AssetRegistry.ScanPathsSynchronous(ScanPaths, /*bForceRescan=*/false)
182 Вызывает AssetRegistry.SearchAllAssets(/*bSynchronousSearch=*/false)
183 Вызывает AssetRegistry.WaitForCompletion()
187 Объявляет — FARFilter Filter;
188 Записывает в Filter.bRecursivePaths значение true
189 Записывает в Filter.bRecursiveClasses значение true
190 Вызывает Filter.PackagePaths.Add(FName(*PathFilter))
191 Вызывает Filter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
193 Объявляет — TArray<FAssetData> SkeletalMeshes;
194 Вызывает AssetRegistry.GetAssets(Filter, SkeletalMeshes)
196 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("Discovered %d SkeletalMesh asset(s) under '%s'"), SkeletalMeshes.Num(), *PathFilter)
198 Объявляет — int32 NumScanned = 0;
199 Объявляет — int32 NumConverted = 0;
200 Объявляет — int32 NumReimported = 0;
201 Объявляет — int32 NumAlreadyMigrated = 0;
202 Объявляет — int32 NumSkipped = 0;
203 Объявляет — int32 NumFailed = 0;
204 Объявляет — int32 NumSaved = 0;
205 Объявляет — int32 NumSaveFailed = 0;
207 Объявляет — const int32 GarbageCollectInterval = 50;
208 Объявляет — int32 SinceLastGC = 0;
211 Объявляет — TSet<FName> SavedPackageNames;
213 Цикл — for (int32 Index = 0; Index < SkeletalMeshes.Num(); ++Index)
215   Объявляет — const FAssetData& AssetData = SkeletalMeshes[Index];
216   Операция — ++NumScanned
218   Если (bVerbose)
220     Вызывает UE_LOG(LogConvertLegacyDNA, Verbose, TEXT("[%d/%d] %s"), Index + 1, SkeletalMeshes.Num(), *AssetData.GetObjectPathString())
223   Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(AssetData.GetAsset());
224   Если (!SkeletalMesh)
226     Вызывает UE_LOG(LogConvertLegacyDNA, Warning, TEXT("Failed to load %s; skipping"), *AssetData.GetObjectPathString())
227     Операция — ++NumFailed
228     Переходит к следующей итерации — continue;
231   Объявляет — UDNAAsset* LegacyDNA = SkeletalMesh->GetAssetUserData<UDNAAsset>();
232   Если (LegacyDNA == nullptr)
236     Вызывает UE_LOG(LogConvertLegacyDNA, Verbose, TEXT("No UDNAAsset in %s; skipping"), *AssetData.GetObjectPathString())
237     Операция — ++NumSkipped
238     Переходит к следующей итерации — continue;
241   Объявляет — const FString MeshPath = SkeletalMesh->GetPathName();
244   Объявляет — const FString TargetDNAName = FString::Printf(TEXT("%s_DNA"), *SkeletalMesh->GetName());
245   Объявляет — const FString TargetDNAFolder = FPackageName::GetLongPackagePath(SkeletalMesh->GetOutermost()->GetName());
246   Объявляет — const FString TargetDNAPackagePath = TargetDNAFolder / TargetDNAName;
247   Объявляет — const FSoftObjectPath TargetDNAObjectPath(FString::Printf(TEXT("%s.%s"), *TargetDNAPackagePath, *TargetDNAName));
248   Объявляет — const FAssetData ExistingTargetDNA = AssetRegistry.GetAssetByObjectPath(TargetDNAObjectPath);
249   Если (ExistingTargetDNA.IsValid() && !bReimportFromSrc)
251     Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("Skipping %s: target asset %s already exists. Re-run with -ReimportFromSource to rebuild."), *MeshPath, *TargetDNAPackagePath)
252     Операция — ++NumAlreadyMigrated
253     Переходит к следующей итерации — continue;
258   Объявляет — TStrongObjectPtr<UPackage> MeshPackage(SkeletalMesh->GetOutermost());
259   Объявляет — TStrongObjectPtr<UPackage> NewDNAPackage;
261   Объявляет — bool bConvertedThisMesh = false;
262   Объявляет — bool bWentReimportPath = false;
265   Если (bReimportFromSrc)
267     Объявляет — FString SourceFile;
268     Если (LegacyDNA->AssetImportData)
270       Записывает в SourceFile значение LegacyDNA->AssetImportData->GetFirstFilename()
273     Если (!SourceFile.IsEmpty() && FPaths::FileExists(SourceFile))
275       Записывает в bWentReimportPath значение true
277       Если (bDryRun)
279         Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("[DryRun] Would re-import DNA for %s from %s"), *MeshPath, *SourceFile)
280         Операция — ++NumReimported
281         Переходит к следующей итерации — continue;
284       Объявляет — TStrongObjectPtr<UDNAImporter> Reimporter(NewObject<UDNAImporter>());
285       Объявляет — const bool bReimportOK = Reimporter->ImportDNAAutomated(SourceFile, SkeletalMesh, /*bReplaceExisting=*/true);
286       Если (!bReimportOK)
288         Вызывает UE_LOG(LogConvertLegacyDNA, Error, TEXT("ImportDNAAutomated failed for %s (source: %s); skipping."), *MeshPath, *SourceFile)
289         Операция — ++NumFailed
290         Переходит к следующей итерации — continue;
293       Если (UDNAAssetUserData* NewUserData = SkeletalMesh->GetAssetUserData<UDNAAssetUserData>())
295         Если (UDNA* NewDNA = NewUserData->DNAAsset)
297           Вызывает NewDNAPackage.Reset(NewDNA->GetOutermost())
298           Записывает в bConvertedThisMesh значение true
302       Если (!bConvertedThisMesh)
304         Вызывает UE_LOG(LogConvertLegacyDNA, Error, TEXT("ImportDNAAutomated did not produce a UDNAAssetUserData on %s; skipping."), *MeshPath)
305         Операция — ++NumFailed
306         Переходит к следующей итерации — continue;
309       Операция — ++NumReimported
311     Иначе
313       Вызывает UE_LOG(LogConvertLegacyDNA, Warning, TEXT("Source .dna not available for %s (legacy import path: '%s'); falling back to in-place conversion."), *MeshPath, *SourceFile)
319   Если (!bConvertedThisMesh && !bWentReimportPath)
327     Если (ExistingTargetDNA.IsValid())
329       Вызывает UE_LOG(LogConvertLegacyDNA, Warning, TEXT("Skipping %s: -ReimportFromSource was requested but the source .dna is unavailable, " "and target %s already exists. Refusing to overwrite via in-place conversion. " "Restore the source .dna or delete the existing target and re-run."), *MeshPath, *TargetDNAPackagePath)
334       Операция — ++NumAlreadyMigrated
335       Переходит к следующей итерации — continue;
338     Если (bDryRun)
340       Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("[DryRun] Would convert legacy DNA on %s -> %s"), *MeshPath, *TargetDNAPackagePath)
341       Операция — ++NumConverted
342       Переходит к следующей итерации — continue;
345     Объявляет — TStrongObjectPtr<UDNAImporter> Importer(NewObject<UDNAImporter>());
346     Объявляет — const bool bConvertOK = Importer->ConvertFromLegacyAssetUserData(SkeletalMesh);
347     Если (!bConvertOK)
349       Вызывает UE_LOG(LogConvertLegacyDNA, Error, TEXT("ConvertFromLegacyAssetUserData failed for %s"), *MeshPath)
350       Операция — ++NumFailed
351       Переходит к следующей итерации — continue;
354     Если (UDNAAssetUserData* NewUserData = SkeletalMesh->GetAssetUserData<UDNAAssetUserData>())
356       Если (UDNA* NewDNA = NewUserData->DNAAsset)
358         Вызывает NewDNAPackage.Reset(NewDNA->GetOutermost())
359         Записывает в bConvertedThisMesh значение true
363     Если (!bConvertedThisMesh)
365       Вызывает UE_LOG(LogConvertLegacyDNA, Error, TEXT("ConvertFromLegacyAssetUserData succeeded but no UDNAAssetUserData found on %s"), *MeshPath)
366       Операция — ++NumFailed
367       Переходит к следующей итерации — continue;
370     Операция — ++NumConverted
373   Если (bVerbose)
375     Вызывает UE_LOG(LogConvertLegacyDNA, Verbose, TEXT("Converted %s"), *MeshPath)
379   Если (NewDNAPackage.IsValid())
381     Если (TrySavePackage(NewDNAPackage.Get(), bUseSCC))
383       Операция — ++NumSaved
384       Вызывает SavedPackageNames.Add(NewDNAPackage->GetFName())
386     Иначе
388       Операция — ++NumSaveFailed
391   Если (MeshPackage.IsValid())
393     Если (TrySavePackage(MeshPackage.Get(), bUseSCC))
395       Операция — ++NumSaved
396       Вызывает SavedPackageNames.Add(MeshPackage->GetFName())
398     Иначе
400       Операция — ++NumSaveFailed
405   Вызывает MeshPackage.Reset()
406   Вызывает NewDNAPackage.Reset()
408   Операция — ++SinceLastGC
409   Если (SinceLastGC >= GarbageCollectInterval)
411     Вызывает CollectGarbage(RF_NoFlags)
412     Записывает в SinceLastGC значение 0
416 Если (!bDryRun)
419   Вызывает CollectGarbage(RF_NoFlags)
430 Объявляет — int32 NumResaveScanned = 0;
431 Объявляет — int32 NumResaveSaved = 0;
432 Объявляет — int32 NumResaveDryRun = 0;
433 Объявляет — int32 NumResaveSaveFailed = 0;
434 Объявляет — int32 NumResaveFailed = 0;
435 Объявляет — int32 NumResaveAlreadySaved = 0;
436 Объявляет — int32 NumResaveSkippedNoLegacy = 0;
438 Если (bResaveDNA)
440   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT(""))
441   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("Phase 2: resaving DNA-bearing packages under '%s'"), *PathFilter)
447   Объявляет — FARFilter DNAFilter;
448   Записывает в DNAFilter.bRecursivePaths значение true
449   Записывает в DNAFilter.bRecursiveClasses значение true
450   Вызывает DNAFilter.PackagePaths.Add(FName(*PathFilter))
451   Вызывает DNAFilter.ClassPaths.Add(UDNA::StaticClass()->GetClassPathName())
452   Вызывает DNAFilter.ClassPaths.Add(USkeletalMesh::StaticClass()->GetClassPathName())
454   Объявляет — TArray<FAssetData> DNAAssets;
455   Вызывает AssetRegistry.GetAssets(DNAFilter, DNAAssets)
457   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("Discovered %d UDNA / SkeletalMesh asset(s) to inspect"), DNAAssets.Num())
459   Объявляет — int32 ResaveSinceGC = 0;
460   Цикл — for (int32 Index = 0; Index < DNAAssets.Num(); ++Index)
462     Объявляет — const FAssetData& AssetData = DNAAssets[Index];
463     Операция — ++NumResaveScanned
465     Если (bVerbose)
467       Вызывает UE_LOG(LogConvertLegacyDNA, Verbose, TEXT("[Resave %d/%d] %s"), Index + 1, DNAAssets.Num(), *AssetData.GetObjectPathString())
470     Объявляет — UObject* Asset = AssetData.GetAsset();
471     Если (!Asset)
473       Вызывает UE_LOG(LogConvertLegacyDNA, Warning, TEXT("Failed to load %s; skipping"), *AssetData.GetObjectPathString())
474       Операция — ++NumResaveFailed
475       Переходит к следующей итерации — continue;
480     Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Asset))
482       Если (SkeletalMesh->GetAssetUserData<UDNAAsset>() == nullptr)
484         Операция — ++NumResaveSkippedNoLegacy
485         Переходит к следующей итерации — continue;
489     Объявляет — TStrongObjectPtr<UPackage> Package(Asset->GetOutermost());
490     Если (!Package.IsValid())
492       Вызывает UE_LOG(LogConvertLegacyDNA, Warning, TEXT("Asset %s has no outer package; skipping"), *AssetData.GetObjectPathString())
494       Операция — ++NumResaveFailed
495       Переходит к следующей итерации — continue;
499     Если (SavedPackageNames.Contains(Package->GetFName()))
501       Вызывает UE_LOG(LogConvertLegacyDNA, Verbose, TEXT("Skipping %s: already saved by Phase 1"), *Package->GetName())
503       Операция — ++NumResaveAlreadySaved
504       Переходит к следующей итерации — continue;
509     Вызывает Package->MarkPackageDirty()
511     Если (bDryRun)
513       Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("[DryRun] Would resave %s"), *Package->GetName())
514       Операция — ++NumResaveDryRun
516     Иначе
516       Если (TrySavePackage(Package.Get(), bUseSCC))
518         Операция — ++NumResaveSaved
519         Вызывает SavedPackageNames.Add(Package->GetFName())
521       Иначе
523         Операция — ++NumResaveSaveFailed
526     Вызывает Package.Reset()
528     Операция — ++ResaveSinceGC
529     Если (!bDryRun && ResaveSinceGC >= GarbageCollectInterval)
531       Вызывает CollectGarbage(RF_NoFlags)
532       Записывает в ResaveSinceGC значение 0
536   Если (!bDryRun)
538     Вызывает CollectGarbage(RF_NoFlags)
542 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT(""))
543 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("ConvertLegacyDNAAssets summary"))
544 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("Mode: %s"), bDryRun ? TEXT("DRY RUN") : TEXT("APPLIED"))
545 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT(""))
546 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("Phase 1 (Convert)"))
547 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Scanned                : %d"), NumScanned)
548 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Converted in place     : %d"), NumConverted)
549 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Reimported from source : %d"), NumReimported)
550 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Already migrated       : %d"), NumAlreadyMigrated)
551 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Skipped (no legacy)    : %d"), NumSkipped)
552 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Failed                 : %d"), NumFailed)
553 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Packages saved         : %d"), NumSaved)
554 Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Save failures          : %d"), NumSaveFailed)
555 Если (bResaveDNA)
557   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT(""))
558   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("Phase 2 (Resave)"))
559   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Scanned                  : %d"), NumResaveScanned)
560   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Packages saved           : %d"), NumResaveSaved)
561   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Would-save (DryRun)      : %d"), NumResaveDryRun)
562   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Skipped (saved by Ph.1)  : %d"), NumResaveAlreadySaved)
563   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Skipped (no legacy DNA)  : %d"), NumResaveSkippedNoLegacy)
564   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Save failures            : %d"), NumResaveSaveFailed)
565   Вызывает UE_LOG(LogConvertLegacyDNA, Display, TEXT("  Load failures            : %d"), NumResaveFailed)
568 Объявляет — const bool bAnyFailure = (NumFailed > 0) || (NumSaveFailed > 0) || (NumResaveFailed > 0) || (NumResaveSaveFailed > 0);
569 Возвращает bAnyFailure ? 1 : 0
```

<a id="sym-88237"></a>

## __anon87f0726b0111::GetDimensionIndex

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 25 · function

```
int32 __anon87f0726b0111::GetDimensionIndex(EDirection Dir)
```

AST · строки 25–34

```
27 Выбор ветви — switch (Dir)
29   Ветка EDirection::Left
29   Ветка EDirection::Right
29     Возвращает 0
30   Ветка EDirection::Up
30   Ветка EDirection::Down
30     Возвращает 1
31   Ветка EDirection::Front
31   Ветка EDirection::Back
31     Возвращает 2
32   Ветка default
32     Возвращает -1
```

<a id="sym-88238"></a>

## __anon87f0726b0111::DirectionFromString

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 36 · function

```
EDirection __anon87f0726b0111::DirectionFromString(const FString & Str)
```

AST · строки 36–46

```
38 Цикл — for (int32 i = 0; i < NumDirections; ++i)
40   Если (Str == DirectionNames[i])
42     Возвращает static_cast<EDirection>(i)
45 Возвращает EDirection::Left
```

<a id="sym-88239"></a>

## __anon87f0726b0111::DirectionToString

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 48 · function

```
const FString & __anon87f0726b0111::DirectionToString(EDirection Dir)
```

Границы Ctags · строки 48–51

```
50 Возвращает DirectionNames[static_cast<int32>(Dir)]
```

<a id="sym-88240"></a>

## __anon87f0726b0111::ReadDirectionFromHandle

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 54 · function

```
FPropertyAccess::Result __anon87f0726b0111::ReadDirectionFromHandle(const TSharedPtr<IPropertyHandle> & Handle,EDirection & OutDir)
```

AST · строки 54–63

```
56 Объявляет — uint8 Value = 0;
57 Объявляет — const FPropertyAccess::Result Result = Handle->GetValue(Value);
58 Если (Result == FPropertyAccess::Success)
60   Записывает в OutDir значение static_cast<EDirection>(Value)
62 Возвращает Result
```

<a id="sym-88241"></a>

## FCoordinateSystemCustomization::MakeInstance

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 67 · function

```
TSharedRef<IPropertyTypeCustomization> FCoordinateSystemCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCoordinateSystemCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает MakeShareable(new FCoordinateSystemCustomization)
```

<a id="sym-88242"></a>

## FCoordinateSystemCustomization::CustomizeHeader

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 72 · function

```
void FCoordinateSystemCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & Utils)
```

AST · строки 72–205

```
74 Записывает в StructPropertyHandle значение PropertyHandle
75 Записывает в DetailFont значение IDetailLayoutBuilder::GetDetailFont()
78 Записывает в AxisHandles[0] значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCoordinateSystem, XAxis))
79 Записывает в AxisHandles[1] значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCoordinateSystem, YAxis))
80 Записывает в AxisHandles[2] значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCoordinateSystem, ZAxis))
83 Цикл — for (int32 i = 0; i < NumDirections; ++i)
85   Вызывает DirectionOptions.Add(MakeShareable(new FString(DirectionNames[i])))
89 Вызывает ReadFromProperty()
93 Вызывает StructPropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FCoordinateSystemCustomization::ReadFromProperty))
95 Объявляет — static const FText AxisLabels[] = { LOCTEXT("XAxis", "X"), LOCTEXT("YAxis", "Y"), LOCTEXT("ZAxis", "Z") };
102 Объявляет — auto MakeAxisSlot = [this](int32 Index) -> TSharedRef<SWidget> { TSharedRef<SComboBox<TSharedPtr<FString>>> Combo = SNew(SComboBox<TSharedPtr<FString>>) .IsEnabled(this, &FCoordinateSystemCustomization::IsValueEditable) .OptionsSource(&DirectionOptions) .InitiallySelectedItem(FindOption(StagedAxes[Index])) .OnSelectionChanged_Lambda([this, Index](TSharedPtr<FString> NewVal, ESelectInfo::Type SelectInfo) { OnAxisSelectionChanged(NewVal, SelectInfo, Index); }) .OnGenerateWidget(this, &FCoordinateSystemCustomization::GenerateDirectionWidget) .Content() [ SNew(STextBlock) .Text(this, &FCoordinateSystemCustomization::GetCurrentText, Index) .Font(DetailFont) ]; AxisCombos[Index] = Combo; return SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(STextBlock) .Text(AxisLabels[Index]) .Font(DetailFont) ] + SHorizontalBox::Slot() .AutoWidth() [ Combo ]; };
142 Вызывает HeaderRow.OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FCoordinateSystemCustomization::IsResetToDefaultVisible), FResetToDefaultHandler::CreateSP(this, &FCoordinateSystemCustomization::OnResetToDefault)))
146 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(400.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ MakeAxisSlot(0) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ MakeAxisSlot(1) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ MakeAxisSlot(2) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.f, 0.f, 0.f) [ SNew(SButton) .OnClicked(this, &FCoordinateSystemCustomization::OnApplyClicked) .Visibility_Lambda([this]() { return IsValueEditable() ? EVisibility::Visible : EVisibility::Collapsed; }) .IsEnabled_Lambda([this]() { return IsValid() && HasPendingChanges(); }) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText_Lambda([this]() { if (!IsValid()) { return LOCTEXT("InvalidTooltip", "Each axis must use a different spatial dimension (Left/Right, Up/Down, Front/Back)."); } if (!HasPendingChanges()) { return LOCTEXT("NoChangesTooltip", "No pending changes"); } return LOCTEXT("ApplyTooltip", "Apply coordinate system changes"); }) [ SNew(STextBlock) .Text(LOCTEXT("Apply", "Apply")) .Font(DetailFont) ] ] ]
```

<a id="sym-88243"></a>

## FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0202

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 103 · function

```
TSharedRef<SWidget> FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0202(int32 Index)
```

Лямбда AST · строки 103–137

```
102 Захват лямбды — [this]
104 Объявляет — TSharedRef<SComboBox<TSharedPtr<FString>>> Combo = SNew(SComboBox<TSharedPtr<FString>>) .IsEnabled(this, &FCoordinateSystemCustomization::IsValueEditable) .OptionsSource(&DirectionOptions) .InitiallySelectedItem(FindOption(StagedAxes[Index])) .OnSelectionChanged_Lambda([this, Index](TSharedPtr<FString> NewVal, ESelectInfo::Type SelectInfo) { OnAxisSelectionChanged(NewVal, SelectInfo, Index); }) .OnGenerateWidget(this, &FCoordinateSystemCustomization::GenerateDirectionWidget) .Content() [ SNew(STextBlock) .Text(this, &FCoordinateSystemCustomization::GetCurrentText, Index) .Font(DetailFont) ];
120 Записывает в AxisCombos[Index] значение Combo
122 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(STextBlock) .Text(AxisLabels[Index]) .Font(DetailFont) ] + SHorizontalBox::Slot() .AutoWidth() [ Combo ]
```

<a id="sym-88244"></a>

## FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0202::__anon87f0726b0302

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 109 · function

```
FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0202::__anon87f0726b0302(TSharedPtr<FString> NewVal, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [this, Index]
110 Вызывает OnAxisSelectionChanged(NewVal, SelectInfo, Index)
```

<a id="sym-88245"></a>

## FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0402

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 180 · function

```
FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0402()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this]
181 Возвращает IsValueEditable() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-88246"></a>

## FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0502

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 183 · function

```
FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0502()
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [this]
183 Возвращает IsValid() && HasPendingChanges()
```

<a id="sym-88247"></a>

## FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0602

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 187 · function

```
FCoordinateSystemCustomization::CustomizeHeader::__anon87f0726b0602()
```

Лямбда AST · строки 187–197

```
186 Захват лямбды — [this]
188 Если (!IsValid())
190   Возвращает LOCTEXT("InvalidTooltip", "Each axis must use a different spatial dimension (Left/Right, Up/Down, Front/Back).")
192 Если (!HasPendingChanges())
194   Возвращает LOCTEXT("NoChangesTooltip", "No pending changes")
196 Возвращает LOCTEXT("ApplyTooltip", "Apply coordinate system changes")
```

<a id="sym-88248"></a>

## FCoordinateSystemCustomization::CustomizeChildren

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 207 · function

```
void FCoordinateSystemCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & Utils)
```

AST · строки 207–210

```
208 Пустое тело функции.
```

<a id="sym-88249"></a>

## FCoordinateSystemCustomization::ReadFromProperty

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 212 · function

```
void FCoordinateSystemCustomization::ReadFromProperty()
```

AST · строки 212–234

```
214 Цикл — for (int32 i = 0; i < 3; ++i)
216   Записывает в bIndeterminate[i] значение false
217   Если (AxisHandles[i].IsValid())
219     Объявляет — EDirection ReadValue = StagedAxes[i];
220     Объявляет — const FPropertyAccess::Result Result = ReadDirectionFromHandle(AxisHandles[i], ReadValue);
221     Если (Result == FPropertyAccess::Success)
223       Записывает в StagedAxes[i] значение ReadValue
225     Иначе
225       Если (Result == FPropertyAccess::MultipleValues)
228         Записывает в bIndeterminate[i] значение true
233 Вызывает RefreshComboSelections()
```

<a id="sym-88250"></a>

## FCoordinateSystemCustomization::RefreshComboSelections

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 236 · function

```
void FCoordinateSystemCustomization::RefreshComboSelections()
```

AST · строки 236–252

```
238 Цикл — for (int32 i = 0; i < 3; ++i)
240   Если (AxisCombos[i].IsValid())
242     Если (bIndeterminate[i])
244       Вызывает AxisCombos[i]->ClearSelection()
246     Иначе
248       Вызывает AxisCombos[i]->SetSelectedItem(FindOption(StagedAxes[i]))
```

<a id="sym-88251"></a>

## FCoordinateSystemCustomization::FindOption

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 254 · function

```
TSharedPtr<FString> FCoordinateSystemCustomization::FindOption(EDirection Dir) const
```

AST · строки 254–262

```
256 Объявляет — const int32 Idx = static_cast<int32>(Dir);
257 Если (DirectionOptions.IsValidIndex(Idx))
259   Возвращает DirectionOptions[Idx]
261 Возвращает nullptr
```

<a id="sym-88252"></a>

## FCoordinateSystemCustomization::HasPendingChanges

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 264 · function

```
bool FCoordinateSystemCustomization::HasPendingChanges() const
```

AST · строки 264–284

```
266 Цикл — for (int32 i = 0; i < 3; ++i)
268   Если (bIndeterminate[i])
271     Переходит к следующей итерации — continue;
273   Если (AxisHandles[i].IsValid())
275     Объявляет — EDirection Committed = StagedAxes[i];
276     Объявляет — const FPropertyAccess::Result Result = ReadDirectionFromHandle(AxisHandles[i], Committed);
277     Если (Result == FPropertyAccess::Success && StagedAxes[i] != Committed)
279       Возвращает true
283 Возвращает false
```

<a id="sym-88253"></a>

## FCoordinateSystemCustomization::IsValid

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 286 · function

```
bool FCoordinateSystemCustomization::IsValid() const
```

AST · строки 286–297

```
289 Если (bIndeterminate[0] || bIndeterminate[1] || bIndeterminate[2])
291   Возвращает false
293 Объявляет — const int32 DimX = GetDimensionIndex(StagedAxes[0]);
294 Объявляет — const int32 DimY = GetDimensionIndex(StagedAxes[1]);
295 Объявляет — const int32 DimZ = GetDimensionIndex(StagedAxes[2]);
296 Возвращает (DimX != DimY) && (DimX != DimZ) && (DimY != DimZ)
```

<a id="sym-88254"></a>

## FCoordinateSystemCustomization::IsValueEditable

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 299 · function

```
bool FCoordinateSystemCustomization::IsValueEditable() const
```

AST · строки 299–302

```
301 Возвращает StructPropertyHandle.IsValid() && !StructPropertyHandle->IsEditConst()
```

<a id="sym-88255"></a>

## FCoordinateSystemCustomization::OnApplyClicked

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 304 · function

```
FReply FCoordinateSystemCustomization::OnApplyClicked()
```

AST · строки 304–331

```
306 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCoordinateSystem", "Set Coordinate System"));
309 Вызывает StructPropertyHandle->NotifyPreChange()
312 Объявляет — TArray<void*> RawData;
313 Вызывает StructPropertyHandle->AccessRawData(RawData)
314 Перебор — for (void* Data : RawData)
316   Если (FCoordinateSystem* CS = static_cast<FCoordinateSystem*>(Data))
318     Записывает в CS->XAxis значение StagedAxes[0]
319     Записывает в CS->YAxis значение StagedAxes[1]
320     Записывает в CS->ZAxis значение StagedAxes[2]
325 Вызывает StructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
328 Вызывает ReadFromProperty()
330 Возвращает FReply::Handled()
```

<a id="sym-88256"></a>

## FCoordinateSystemCustomization::IsResetToDefaultVisible

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 333 · function

```
bool FCoordinateSystemCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle>) const
```

AST · строки 333–350

```
339 Цикл — for (int32 i = 0; i < 3; ++i)
341   Если (AxisHandles[i].IsValid() && AxisHandles[i]->DiffersFromDefault())
343     Возвращает true
349 Возвращает HasPendingChanges()
```

<a id="sym-88257"></a>

## FCoordinateSystemCustomization::OnResetToDefault

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 352 · function

```
void FCoordinateSystemCustomization::OnResetToDefault(TSharedPtr<IPropertyHandle>)
```

AST · строки 352–376

```
354 Если (!StructPropertyHandle.IsValid())
356   Завершает вызов без значения
372 Вызывает StructPropertyHandle->ResetToDefault()
375 Вызывает ReadFromProperty()
```

<a id="sym-88258"></a>

## FCoordinateSystemCustomization::OnAxisSelectionChanged

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 378 · function

```
void FCoordinateSystemCustomization::OnAxisSelectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo,int32 AxisIndex)
```

AST · строки 378–396

```
385 Если (SelectInfo == ESelectInfo::Direct)
387   Завершает вызов без значения
390 Если (NewValue.IsValid() && AxisIndex >= 0 && AxisIndex < 3)
392   Записывает в StagedAxes[AxisIndex] значение DirectionFromString(*NewValue)
394   Записывает в bIndeterminate[AxisIndex] значение false
```

<a id="sym-88259"></a>

## FCoordinateSystemCustomization::GenerateDirectionWidget

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 398 · function

```
TSharedRef<SWidget> FCoordinateSystemCustomization::GenerateDirectionWidget(TSharedPtr<FString> InItem)
```

AST · строки 398–403

```
400 Возвращает SNew(STextBlock) .Text(InItem.IsValid() ? FText::FromString(*InItem) : FText::GetEmpty()) .Font(DetailFont)
```

<a id="sym-88260"></a>

## FCoordinateSystemCustomization::GetCurrentText

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.cpp, строка 405 · function

```
FText FCoordinateSystemCustomization::GetCurrentText(int32 AxisIndex) const
```

AST · строки 405–416

```
407 Если (AxisIndex >= 0 && AxisIndex < 3)
409   Если (bIndeterminate[AxisIndex])
411     Возвращает LOCTEXT("MultipleValues", "Multiple Values")
413   Возвращает FText::FromString(DirectionToString(StagedAxes[AxisIndex]))
415 Возвращает FText::GetEmpty()
```

<a id="sym-88261"></a>

## FCoordinateSystemCustomization::MakeInstance

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> FCoordinateSystemCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0089.md#sym-88241)

<a id="sym-88262"></a>

## FCoordinateSystemCustomization::CustomizeHeader

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 17 · prototype

```
void FCoordinateSystemCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & Utils)
```

[Разбор связанной реализации](symbols-0089.md#sym-88242)

<a id="sym-88263"></a>

## FCoordinateSystemCustomization::CustomizeChildren

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 18 · prototype

```
void FCoordinateSystemCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & Utils)
```

[Разбор связанной реализации](symbols-0089.md#sym-88248)

<a id="sym-88264"></a>

## FCoordinateSystemCustomization::ReadFromProperty

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 22 · prototype

```
void FCoordinateSystemCustomization::ReadFromProperty()
```

[Разбор связанной реализации](symbols-0089.md#sym-88249)

Комментарий исходника

```
Read the current committed values from the property handles
```

<a id="sym-88265"></a>

## FCoordinateSystemCustomization::RefreshComboSelections

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 25 · prototype

```
void FCoordinateSystemCustomization::RefreshComboSelections()
```

[Разбор связанной реализации](symbols-0089.md#sym-88250)

Комментарий исходника

```
Push the current staged values into the combo boxes' selected-item state
```

<a id="sym-88266"></a>

## FCoordinateSystemCustomization::FindOption

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 28 · prototype

```
TSharedPtr<FString> FCoordinateSystemCustomization::FindOption(EDirection Dir) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88251)

Комментарий исходника

```
Look up the shared options pointer for a given direction (combo box compares by pointer)
```

<a id="sym-88267"></a>

## FCoordinateSystemCustomization::HasPendingChanges

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 31 · prototype

```
bool FCoordinateSystemCustomization::HasPendingChanges() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88252)

Комментарий исходника

```
Is the staged state different from the committed property?
```

<a id="sym-88268"></a>

## FCoordinateSystemCustomization::IsValid

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 34 · prototype

```
bool FCoordinateSystemCustomization::IsValid() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88253)

Комментарий исходника

```
Is the staged coordinate system valid? (3 distinct spatial dimensions, no indeterminate axes)
```

<a id="sym-88269"></a>

## FCoordinateSystemCustomization::IsValueEditable

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 41 · prototype

```
bool FCoordinateSystemCustomization::IsValueEditable() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88254)

Комментарий исходника

```
Whether the value widget should accept edits. Mirrors the host
UPROPERTY's edit-const state (e.g. a VisibleAnywhere member is
read-only) so the combo boxes and Apply button don't bypass it.
```

<a id="sym-88270"></a>

## FCoordinateSystemCustomization::OnApplyClicked

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 43 · prototype

```
FReply FCoordinateSystemCustomization::OnApplyClicked()
```

[Разбор связанной реализации](symbols-0089.md#sym-88255)

<a id="sym-88271"></a>

## FCoordinateSystemCustomization::IsResetToDefaultVisible

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 46 · prototype

```
bool FCoordinateSystemCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> Handle) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88256)

Комментарий исходника

```
Reset-to-default override hooks
```

<a id="sym-88272"></a>

## FCoordinateSystemCustomization::OnResetToDefault

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 47 · prototype

```
void FCoordinateSystemCustomization::OnResetToDefault(TSharedPtr<IPropertyHandle> Handle)
```

[Разбор связанной реализации](symbols-0089.md#sym-88257)

<a id="sym-88273"></a>

## FCoordinateSystemCustomization::GenerateDirectionWidget

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 49 · prototype

```
TSharedRef<SWidget> FCoordinateSystemCustomization::GenerateDirectionWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0089.md#sym-88259)

<a id="sym-88274"></a>

## FCoordinateSystemCustomization::GetCurrentText

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 50 · prototype

```
FText FCoordinateSystemCustomization::GetCurrentText(int32 AxisIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88260)

<a id="sym-88275"></a>

## FCoordinateSystemCustomization::OnAxisSelectionChanged

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/CoordinateSystemCustomization.h, строка 51 · prototype

```
void FCoordinateSystemCustomization::OnAxisSelectionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo,int32 AxisIndex)
```

[Разбор связанной реализации](symbols-0089.md#sym-88258)

<a id="sym-88276"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 45 · prototype

```
DEFINE_LOG_CATEGORY(LogDNAImportFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-88277"></a>

## UE::RigLogicEditor::Private::FormatCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 57 · function

```
FText UE::RigLogicEditor::Private::FormatCoordinateSystem(const FCoordinateSystem & CoordinateSystem)
```

AST · строки 57–64

```
59 Объявляет — const UEnum* DirectionEnum = StaticEnum<EDirection>();
60 Объявляет — const FText XText = DirectionEnum->GetDisplayNameTextByValue(static_cast<int64>(CoordinateSystem.XAxis));
61 Объявляет — const FText YText = DirectionEnum->GetDisplayNameTextByValue(static_cast<int64>(CoordinateSystem.YAxis));
62 Объявляет — const FText ZText = DirectionEnum->GetDisplayNameTextByValue(static_cast<int64>(CoordinateSystem.ZAxis));
63 Возвращает FText::Format(LOCTEXT("DNAImportOptions_CoordinateSystemFormat", "({0}, {1}, {2})"), XText, YText, ZText)
```

<a id="sym-88278"></a>

## UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 71 · function

```
bool UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog(const FString & Filename,EDNAImportCoordinateSystemChoice & InOutChoice)
```

AST · строки 71–204

```
73 Объявляет — TSharedRef<EDNAImportCoordinateSystemChoice> SelectedChoice = MakeShared<EDNAImportCoordinateSystemChoice>(InOutChoice);
75 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("DNAImportOptions_Title", "DNA Import Options")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false);
81 Объявляет — auto MakeRadioButton = [&SelectedChoice](EDNAImportCoordinateSystemChoice ThisChoice, const FText& Label, const FText& Tooltip) { return SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .ToolTipText(Tooltip) .IsChecked_Lambda([SelectedChoice, ThisChoice]() { return (*SelectedChoice == ThisChoice) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([SelectedChoice, ThisChoice](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { *SelectedChoice = ThisChoice; } }) [ SNew(STextBlock) .Text(Label) .Margin(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) ]; };
104 Объявляет — bool bConfirmed = false;
106 Вызывает Window->SetContent( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(10.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 8.0f)) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("DNAImportOptions_ImportFile", "Import \"{0}\""), FText::FromString(FPaths::GetCleanFilename(Filename)))) .ToolTipText(FText::FromString(Filename)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 4.0f, 0.0f, 4.0f)) [ SNew(STextBlock) .Text(LOCTEXT("DNAImportOptions_CoordinateSystem", "Coordinate System:")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(12.0f, 2.0f, 0.0f, 2.0f)) [ MakeRadioButton( EDNAImportCoordinateSystemChoice::Default, FText::Format(LOCTEXT("DNAImportOptions_Default", "Default  {0}"), FormatCoordinateSystem(GetDefault<UDNAImportSettings>()->DefaultDNAConfig.CoordinateSystem)), LOCTEXT("DNAImportOptions_Default_Tooltip", "Import the DNA using the project's default coordinate system, configured in " "Project Settings \u2192 Plugins \u2192 RigLogic.")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(12.0f, 2.0f, 0.0f, 2.0f)) [ MakeRadioButton( EDNAImportCoordinateSystemChoice::MetaHumanAssemblyCompatible, FText::Format(LOCTEXT("DNAImportOptions_MetaHumanAssembly", "MetaHuman Assembly Compatible  {0}"), FormatCoordinateSystem(FDNAConfig::Legacy().CoordinateSystem)), LOCTEXT("DNAImportOptions_MetaHumanAssembly_Tooltip", "Import the DNA using the legacy MetaHuman coordinate system (FDNAConfig::Legacy: " "Left/Down/Front, rotation XYZ, face winding CW). Required for compatibility with " "existing MetaHuman skeletal meshes.")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(FMargin(0.0f, 12.0f, 0.0f, 0.0f)) [ SNew(SUniformGridPanel) .SlotPadding(FMargin(4.0f, 0.0f)) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("DNAImportOptions_Import", "Import")) .OnClicked_Lambda([&bConfirmed, WindowPtr = TWeakPtr<SWindow>(Window)]() { bConfirmed = true; if (TSharedPtr<SWindow> Pinned = WindowPtr.Pin()) { Pinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("DNAImportOptions_Cancel", "Cancel")) .OnClicked_Lambda([WindowPtr = TWeakPtr<SWindow>(Window)]() { if (TSharedPtr<SWindow> Pinned = WindowPtr.Pin()) { Pinned->RequestDestroyWindow(); } return FReply::Handled(); }) ] ] ] )
193 Объявляет — TSharedPtr<SWindow> ParentWindow;
194 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
196   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
197   Записывает в ParentWindow значение MainFrame.GetParentWindow()
200 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow)
202 Записывает в InOutChoice значение *SelectedChoice
203 Возвращает bConfirmed
```

<a id="sym-88279"></a>

## UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0102

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 82 · function

```
UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0102(EDNAImportCoordinateSystemChoice ThisChoice, const FText& Label, const FText& Tooltip)
```

Лямбда AST · строки 82–102

```
81 Захват лямбды — [&SelectedChoice]
83 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "RadioButton") .ToolTipText(Tooltip) .IsChecked_Lambda([SelectedChoice, ThisChoice]() { return (*SelectedChoice == ThisChoice) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([SelectedChoice, ThisChoice](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Checked) { *SelectedChoice = ThisChoice; } }) [ SNew(STextBlock) .Text(Label) .Margin(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) ]
```

<a id="sym-88280"></a>

## UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0102::__anon42e3ef8b0202

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 87 · function

```
UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0102::__anon42e3ef8b0202()
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — [SelectedChoice, ThisChoice]
88 Возвращает (*SelectedChoice == ThisChoice) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-88281"></a>

## UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0102::__anon42e3ef8b0302

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 91 · function

```
UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0102::__anon42e3ef8b0302(ECheckBoxState NewState)
```

Лямбда AST · строки 91–96

```
90 Захват лямбды — [SelectedChoice, ThisChoice]
92 Если (NewState == ECheckBoxState::Checked)
94   Записывает в *SelectedChoice значение ThisChoice
```

<a id="sym-88282"></a>

## UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0402

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 166 · function

```
UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0402()
```

Лямбда AST · строки 166–173

```
165 Захват лямбды — [&bConfirmed, WindowPtr = TWeakPtr<SWindow>(Window)]
167 Записывает в bConfirmed значение true
168 Если (TSharedPtr<SWindow> Pinned = WindowPtr.Pin())
170   Вызывает Pinned->RequestDestroyWindow()
172 Возвращает FReply::Handled()
```

<a id="sym-88283"></a>

## UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0502

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 181 · function

```
UE::RigLogicEditor::Private::ShowDNAImportOptionsDialog::__anon42e3ef8b0502()
```

Лямбда AST · строки 181–187

```
180 Захват лямбды — [WindowPtr = TWeakPtr<SWindow>(Window)]
182 Если (TSharedPtr<SWindow> Pinned = WindowPtr.Pin())
184   Вызывает Pinned->RequestDestroyWindow()
186 Возвращает FReply::Handled()
```

<a id="sym-88284"></a>

## UE::RigLogicEditor::Private::BuildMetaHumanAssemblyCompatibleDNAConfig

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 206 · function

```
FDNAConfig UE::RigLogicEditor::Private::BuildMetaHumanAssemblyCompatibleDNAConfig()
```

AST · строки 206–216

```
208 Объявляет — FDNAConfig DNAConfig = GetDefault<UDNAImportSettings>()->DefaultDNAConfig;
209 Объявляет — const FDNAConfig LegacyConfig = FDNAConfig::Source();
210 Записывает в DNAConfig.CoordinateSystem значение LegacyConfig.CoordinateSystem
211 Записывает в DNAConfig.RotationSign значение LegacyConfig.RotationSign
212 Записывает в DNAConfig.RotationSequence значение LegacyConfig.RotationSequence
213 Записывает в DNAConfig.FaceWindingOrder значение LegacyConfig.FaceWindingOrder
214 Записывает в DNAConfig.CoordinateSystemTransformPolicy значение ECoordinateSystemTransformPolicy::Transform
215 Возвращает DNAConfig
```

<a id="sym-88285"></a>

## UE::RigLogicEditor::Private::BuildDefaultDNAConfig

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 219 · function

```
FDNAConfig UE::RigLogicEditor::Private::BuildDefaultDNAConfig()
```

AST · строки 219–224

```
221 Объявляет — FDNAConfig DNAConfig = GetDefault<UDNAImportSettings>()->DefaultDNAConfig;
222 Записывает в DNAConfig.CoordinateSystemTransformPolicy значение ECoordinateSystemTransformPolicy::Transform
223 Возвращает DNAConfig
```

<a id="sym-88286"></a>

## UE::RigLogicEditor::Private::DoesDNAFileMatchLegacyCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 233 · function

```
bool UE::RigLogicEditor::Private::DoesDNAFileMatchLegacyCoordinateSystem(const FString & Path)
```

AST · строки 233–249

```
235 Объявляет — FDNAConfig ProbeConfig;
236 Записывает в ProbeConfig.Layers значение static_cast<int32>(EDNADataLayer::Descriptor)
238 Объявляет — TSharedPtr<IDNAReader> DNAReader = LoadDNAFromFile(Path, ProbeConfig);
239 Если (!DNAReader.IsValid())
241   Возвращает false
244 Объявляет — const FDNAConfig LegacyConfig = FDNAConfig::Legacy();
245 Возвращает DNAReader->GetCoordinateSystem() == LegacyConfig.CoordinateSystem && DNAReader->GetRotationSign() == LegacyConfig.RotationSign && DNAReader->GetRotationSequence() == LegacyConfig.RotationSequence && DNAReader->GetFaceWindingOrder() == LegacyConfig.FaceWindingOrder
```

<a id="sym-88287"></a>

## UDNAAssetImportFactory::UDNAAssetImportFactory

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 252 · function

```
UDNAAssetImportFactory::UDNAAssetImportFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 252–260

```
253 Инициализирует — : Super(ObjectInitializer)
255 Записывает в bCreateNew значение false
256 Записывает в bEditAfterNew значение true
257 Записывает в SupportedClass значение UDNA::StaticClass()
259 Вызывает Formats.Add(TEXT("dna;Character DNA file"))
```

<a id="sym-88288"></a>

## UDNAAssetImportFactory::PostInitProperties

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 262 · function

```
void UDNAAssetImportFactory::PostInitProperties()
```

AST · строки 262–267

```
264 Вызывает Super::PostInitProperties()
265 Записывает в bEditorImport значение true
266 Записывает в bText значение false
```

<a id="sym-88289"></a>

## UDNAAssetImportFactory::CanReimport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 269 · function

```
bool UDNAAssetImportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 269–281

```
271 Объявляет — UDNA* DNAAsset = Cast<UDNA>(Obj);
272 Если (DNAAsset && DNAAsset->AssetImportData)
274   Объявляет — FString Filename = DNAAsset->AssetImportData->GetFirstFilename();
275   Вызывает OutFilenames.Add(Filename)
277   Возвращает !Filename.IsEmpty()
280 Возвращает false
```

<a id="sym-88290"></a>

## UDNAAssetImportFactory::SetReimportPaths

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 283 · function

```
void UDNAAssetImportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 283–290

```
285 Объявляет — UDNA* DNAAsset = Cast<UDNA>(Obj);
286 Если (DNAAsset && ensure(NewReimportPaths.Num() == 1) && DNAAsset->AssetImportData)
288   Вызывает DNAAsset->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-88291"></a>

## UDNAAssetImportFactory::Reimport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 292 · function

```
EReimportResult::Type UDNAAssetImportFactory::Reimport(UObject * Obj)
```

AST · строки 292–317

```
294 Объявляет — UDNA* DNAAsset = Cast<UDNA>(Obj);
295 Объявляет — bool Result = false;
297 Если (DNAAsset && DNAAsset->AssetImportData->GetFirstFilename().Len() > 0)
299   Записывает в Result значение DNAAsset->Init(DNAAsset->AssetImportData->GetFirstFilename(), DNAAsset->DNAConfig)
302 Если (Result)
304   Объявляет — const FDNAConfig LegacyConfig = FDNAConfig::Legacy();
305   Если (DNAAsset->DNAConfig.CoordinateSystem == LegacyConfig.CoordinateSystem && DNAAsset->DNAConfig.RotationSign == LegacyConfig.RotationSign && DNAAsset->DNAConfig.RotationSequence == LegacyConfig.RotationSequence && DNAAsset->DNAConfig.FaceWindingOrder == LegacyConfig.FaceWindingOrder)
310     Вызывает DNAAsset->RestoreLegacyUEMHCCompatibility()
312   Вызывает DNAAsset->MarkPackageDirty()
313   Возвращает EReimportResult::Succeeded
316 Возвращает EReimportResult::Failed
```

<a id="sym-88292"></a>

## UDNAAssetImportFactory::FactoryCreateFile

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 319 · function

```
UObject * UDNAAssetImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 319–420

```
321 Объявляет — FDNAConfig DNAConfig;
322 Объявляет — bool bDNAConfigResolved = false;
323 Если (UDNAConfigHolder* DNAConfigHolder = AssetImportTask ? Cast<UDNAConfigHolder>(AssetImportTask->Options) : nullptr)
325   Записывает в DNAConfig значение DNAConfigHolder->Config
326   Записывает в bDNAConfigResolved значение true
329 Объявляет — using namespace UE::RigLogicEditor::Private;
333 Объявляет — EDNAImportCoordinateSystemChoice Choice = EDNAImportCoordinateSystemChoice::Default;
334 Если (!bDNAConfigResolved && !IsAutomatedImport())
338   Записывает в Choice значение DoesDNAFileMatchLegacyCoordinateSystem(Filename) ? EDNAImportCoordinateSystemChoice::MetaHumanAssemblyCompatible : EDNAImportCoordinateSystemChoice::Default
342   Объявляет — const bool bConfirmed = ShowDNAImportOptionsDialog(Filename, Choice);
343   Если (!bConfirmed)
345     Записывает в bOutOperationCanceled значение true
346     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
347     Возвращает nullptr
350   Выбор ветви — switch (Choice)
352     Ветка EDNAImportCoordinateSystemChoice::MetaHumanAssemblyCompatible
353       Записывает в DNAConfig значение BuildMetaHumanAssemblyCompatibleDNAConfig()
354       Выходит из ближайшего цикла или switch — break;
355     Ветка EDNAImportCoordinateSystemChoice::Default
356     Ветка default
357       Записывает в DNAConfig значение BuildDefaultDNAConfig()
358       Выходит из ближайшего цикла или switch — break;
360   Записывает в bDNAConfigResolved значение true
363 Если (!bDNAConfigResolved)
365   Записывает в DNAConfig значение AutoDetectDNAConfig(Filename)
368 Объявляет — UDNA* DNAAsset = NewObject<UDNA>(InParent, InClass, InName, InFlags | RF_Public | RF_Standalone | RF_Transactional);
373 Записывает в DNAAsset->RigLogicConfiguration значение GetDefault<UDNAImportSettings>()->DefaultRigLogicConfiguration
375 Если (DNAAsset->Init(*Filename, DNAConfig))
377   Если (!DNAAsset->AssetImportData)
379     Записывает в DNAAsset->AssetImportData значение NewObject<UAssetImportData>(DNAAsset)
382   Вызывает DNAAsset->AssetImportData->UpdateFilenameOnly(Filename)
384   Объявляет — const FDNAConfig LegacyConfig = FDNAConfig::Legacy();
385   Объявляет — const bool bIsLegacyDNAConfig = DNAConfig.CoordinateSystem == LegacyConfig.CoordinateSystem && DNAConfig.RotationSign == LegacyConfig.RotationSign && DNAConfig.RotationSequence == LegacyConfig.RotationSequence && DNAConfig.FaceWindingOrder == LegacyConfig.FaceWindingOrder;
391   Если (Choice == EDNAImportCoordinateSystemChoice::MetaHumanAssemblyCompatible || bIsLegacyDNAConfig)
393     Вызывает DNAAsset->RestoreLegacyUEMHCCompatibility()
396   Объявляет — FNotificationInfo Info(LOCTEXT("DNA_ImportSuccessMessage", "DNA file successfully imported!"));
397   Записывает в Info.ExpireDuration значение 3.0f
398   Записывает в Info.bFireAndForget значение true
399   Записывает в Info.bUseLargeFont значение false
400   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
401   Если (Notification.IsValid())
403     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Success)
406   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, DNAAsset)
407   Возвращает DNAAsset
409 Иначе
412   Объявляет — const FText Message = LOCTEXT("DNAImportFailed", "DNA asset failed to initialize from given file:");
413   Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
414   Вызывает UE_LOGFMT(LogDNAImportFactory, Warning, "{} {}", *Message.ToString(), Filename)
418 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
419 Возвращает nullptr
```

<a id="sym-88293"></a>

## UDNAAssetImportFactory::FactoryCanImport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportFactory.cpp, строка 422 · function

```
bool UDNAAssetImportFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 422–432

```
424 Объявляет — const FString Extension = FPaths::GetExtension(Filename);
426 Если (Extension == TEXT("dna"))
428   Возвращает true
431 Возвращает false
```

<a id="sym-88294"></a>

## SDNAAssetImportWindow::Construct

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportWindow.cpp, строка 17 · function

```
void SDNAAssetImportWindow::Construct(const FArguments & InArgs)
```

AST · строки 17–142

```
19 Записывает в WidgetWindow значение InArgs._WidgetWindow
21 Объявляет — TSharedPtr<SBox> ImportTypeDisplay;
22 Объявляет — TSharedPtr<SHorizontalBox> DNAHeaderButtons;
23 Объявляет — TSharedPtr<SBox> InspectorBox;
24 Операция — this->ChildSlot [ SNew(SBox) .MaxDesiredHeight(InArgs._MaxWindowHeight) .MaxDesiredWidth(InArgs._MaxWindowWidth) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(ImportTypeDisplay, SBox) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("Import_CurrentFileTitle", "Current Asset: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) .ToolTipText(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(InspectorBox, SBox) .MaxDesiredHeight(650.0f) .WidthOverride(400.0f) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ IDocumentation::Get()->CreateAnchor(FString("fbx-import-options-reference-in-unreal-engine")) ] + SUniformGridPanel::Slot(1, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("DNAAssetImportWindow_Import", "Import")) .IsEnabled(this, &SDNAAssetImportWindow::CanImport) .OnClicked(this, &SDNAAssetImportWindow::OnImport) ] + SUniformGridPanel::Slot(2, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("DNAAssetImportWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("DNAAssetImportWindow_Cancel_ToolTip", "Cancels importing this DNA file")) .OnClicked(this, &SDNAAssetImportWindow::OnCancel) ] ] ] ]
104 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
105 Объявляет — FDetailsViewArgs DetailsViewArgs;
106 Записывает в DetailsViewArgs.bAllowSearch значение false
107 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
108 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
110 Вызывает InspectorBox->SetContent(DetailsView->AsShared())
112 Вызывает ImportTypeDisplay->SetContent( SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SDNAAssetImportWindow::GetImportTypeDisplayText) ] + SHorizontalBox::Slot() [ SNew(SBox) .HAlign(HAlign_Right) [ SAssignNew(DNAHeaderButtons, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .Text(LOCTEXT("DNAAssetImportWindow_ResetOptions", "Reset to Default")) .OnClicked(this, &SDNAAssetImportWindow::OnResetToDefaultClick) ] ] ] ] )
```

<a id="sym-88295"></a>

## SDNAAssetImportWindow::OnResetToDefaultClick

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportWindow.cpp, строка 144 · function

```
FReply SDNAAssetImportWindow::OnResetToDefaultClick() const
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FReply::Handled()
```

<a id="sym-88296"></a>

## SDNAAssetImportWindow::GetImportTypeDisplayText

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportWindow.cpp, строка 149 · function

```
FText SDNAAssetImportWindow::GetImportTypeDisplayText() const
```

Возвращает результат LOCTEXT с аргументами "DNAAssetImportWindow_ImportTypeAnim", "Import DNA". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает LOCTEXT("DNAAssetImportWindow_ImportTypeAnim", "Import DNA")
```

<a id="sym-88297"></a>

## SDNAAssetImportWindow::CanImport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAssetImportWindow.cpp, строка 154 · function

```
bool SDNAAssetImportWindow::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–158

```
157 Возвращает true
```

<a id="sym-88298"></a>

## AutoDetectDNAConfig

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAutoConfig.cpp, строка 7 · function

```
FDNAConfig AutoDetectDNAConfig(const FString & Path)
```

AST · строки 7–46

```
9 Объявляет — FDNAConfig TempDNAConfig;
11 Записывает в TempDNAConfig.Layers значение static_cast<int32>(EDNADataLayer::GeometryWithoutBlendShapes)
12 Объявляет — TSharedPtr<IDNAReader> DNAReader = LoadDNAFromFile(Path, TempDNAConfig);
13 Если (!DNAReader.IsValid())
15   Возвращает {}
18 Объявляет — const bool HasGeometry = (DNAReader->GetVertexPositionCount(0) != 0);
19 Объявляет — const bool IsLegacyDNAAsset = [DNAReader]() { const FString FNDB("FN"); const FString FNDB_V2("FN_MH_v2"); const FString DBName = DNAReader->GetDBName(); return (DBName == FNDB || DBName == FNDB_V2); }();
28 Объявляет — FDNAConfig DNAConfig = GetDefault<UDNAImportSettings>()->DefaultDNAConfig;
29 Если (IsLegacyDNAAsset && !HasGeometry)
38   Объявляет — const FDNAConfig LegacyConfig = FDNAConfig::Legacy();
39   Записывает в DNAConfig.CoordinateSystem значение LegacyConfig.CoordinateSystem
40   Записывает в DNAConfig.RotationSign значение LegacyConfig.RotationSign
41   Записывает в DNAConfig.RotationSequence значение LegacyConfig.RotationSequence
42   Записывает в DNAConfig.FaceWindingOrder значение LegacyConfig.FaceWindingOrder
44 Записывает в DNAConfig.CoordinateSystemTransformPolicy значение ECoordinateSystemTransformPolicy::Transform
45 Возвращает DNAConfig
```

<a id="sym-88299"></a>

## AutoDetectDNAConfig::__anond4d88e670102

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAutoConfig.cpp, строка 20 · function

```
AutoDetectDNAConfig::__anond4d88e670102()
```

Лямбда AST · строки 20–25

```
19 Захват лямбды — [DNAReader]
21 Объявляет — const FString FNDB("FN");
22 Объявляет — const FString FNDB_V2("FN_MH_v2");
23 Объявляет — const FString DBName = DNAReader->GetDBName();
24 Возвращает (DBName == FNDB || DBName == FNDB_V2)
```

<a id="sym-88300"></a>

## AutoDetectDNAConfig

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAAutoConfig.h, строка 8 · prototype

```
FDNAConfig AutoDetectDNAConfig(const FString & Path)
```

[Разбор связанной реализации](symbols-0089.md#sym-88298)

<a id="sym-88301"></a>

## UDNAImportSettings::UDNAImportSettings

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImportSettings.cpp, строка 7 · function

```
UDNAImportSettings::UDNAImportSettings()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-88302"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporter.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDNAImporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-88303"></a>

## UDNAImporter::ImportDNAWithPrompt

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporter.cpp, строка 30 · function

```
UDNA * UDNAImporter::ImportDNAWithPrompt(TArray<USkeletalMesh * > SkeletalMeshes)
```

AST · строки 30–63

```
32 Объявляет — const FString Filename = PromptForDNAImportFile();
34 Если (SkeletalMeshes.IsEmpty())
36   Объявляет — const FText Message = LOCTEXT("DNA_ImportSkeletalMeshMissing", "Skeletal Mesh was not provided for Import function.");
37   Вызывает UE_LOGFMT(LogDNAImporter, Error, "{}", *Message.ToString())
38   Возвращает nullptr
40 Объявляет — UDNA* ImportedDNA = ImportDNA(Filename, SkeletalMeshes[0]);
42 Если (ImportedDNA)
44   Перебор — for (USkeletalMesh* SkelMesh : SkeletalMeshes)
47     Если (UDNAAsset* LegacyDNA = SkelMesh->GetAssetUserData<UDNAAsset>())
49       Вызывает SkelMesh->RemoveUserDataOfClass(UDNAAsset::StaticClass())
52     Объявляет — UDNAAssetUserData* DNAAssetUserData = NewObject<UDNAAssetUserData>(SkelMesh);
53     Записывает в DNAAssetUserData->DNAAsset значение ImportedDNA
54     Вызывает SkelMesh->AddAssetUserData(DNAAssetUserData)
55     Вызывает SkelMesh->MarkPackageDirty()
57   Возвращает ImportedDNA
59 Иначе
61   Возвращает nullptr
```

<a id="sym-88304"></a>

## UDNAImporter::ImportDNAAutomated

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporter.cpp, строка 65 · function

```
bool UDNAImporter::ImportDNAAutomated(const FString FileName,USkeletalMesh * SkeletalMesh,bool bReplaceExisting)
```

AST · строки 65–81

```
67 Объявляет — UDNA* ImportedDNA = ImportDNA(FileName, SkeletalMesh, bReplaceExisting);
68 Если (ImportedDNA)
70   Вызывает SkeletalMesh->RemoveUserDataOfClass(UDNAAsset::StaticClass())
72   Объявляет — UDNAAssetUserData* DNAUserData = NewObject<UDNAAssetUserData>(SkeletalMesh);
73   Записывает в DNAUserData->DNAAsset значение ImportedDNA
74   Вызывает SkeletalMesh->AddAssetUserData(DNAUserData)
75   Вызывает SkeletalMesh->MarkPackageDirty()
77   Возвращает true
80 Возвращает false
```

<a id="sym-88305"></a>

## UDNAImporter::ImportDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporter.cpp, строка 83 · function

```
UDNA * UDNAImporter::ImportDNA(const FString Filename,USkeletalMesh * SkeletalMesh,bool bReplaceExisting)
```

AST · строки 83–169

```
85 Объявляет — UDNAAssetImportFactory* DNAFactory = NewObject<UDNAAssetImportFactory>(UDNAAssetImportFactory::StaticClass());
87 Объявляет — FString ImportPackagePath = FPackageName::GetLongPackagePath(SkeletalMesh->GetOutermost()->GetName());
88 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
90 Объявляет — FString AssetName = FPaths::GetBaseFilename(Filename);
93 Объявляет — FString PathToCheck = FString::Printf(TEXT("%s/%s.%s"), *ImportPackagePath, *AssetName, *AssetName);
94 Объявляет — FAssetData ExistingData = FAssetRegistryModule::GetRegistry().GetAssetByObjectPath(PathToCheck);
97 Если (ExistingData.IsValid())
100   Если (ExistingData.GetClass()->IsChildOf(UDNA::StaticClass()))
102     Если (!bReplaceExisting)
104       Объявляет — FString BasePackageName = ImportPackagePath / AssetName;
105       Объявляет — FString PackageName;
107       Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, TEXT(""), PackageName, AssetName)
110   Иначе
113     Объявляет — FString DNAAssetName = AssetName + TEXT("_DNA");
114     Объявляет — FString DNAPathToCheck = FString::Printf(TEXT("%s/%s.%s"), *ImportPackagePath, *DNAAssetName, *DNAAssetName);
115     Объявляет — FAssetData ExistingDNAData = FAssetRegistryModule::GetRegistry().GetAssetByObjectPath(DNAPathToCheck);
117     Если (ExistingDNAData.IsValid() && bReplaceExisting)
119       Записывает в AssetName значение DNAAssetName
121     Иначе
123       Объявляет — FString BasePackageName = ImportPackagePath / DNAAssetName;
124       Объявляет — FString PackageName;
125       Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, TEXT(""), PackageName, AssetName)
130 Объявляет — TStrongObjectPtr<UAssetImportTask> ImportTask(NewObject<UAssetImportTask>(this));
131 Записывает в ImportTask->Filename значение Filename
132 Записывает в ImportTask->DestinationPath значение ImportPackagePath
133 Записывает в ImportTask->DestinationName значение AssetName
134 Записывает в ImportTask->bAutomated значение true
135 Записывает в ImportTask->bReplaceExisting значение bReplaceExisting
136 Записывает в ImportTask->Factory значение DNAFactory
138 Если (UDNAAssetUserData* UserData = SkeletalMesh->GetAssetUserData<UDNAAssetUserData>())
140   Если (UDNA* OldDNA = UserData->DNAAsset)
142     Объявляет — UDNAConfigHolder* DNAConfigHolder = NewObject<UDNAConfigHolder>();
143     Записывает в DNAConfigHolder->Config значение OldDNA->DNAConfig
144     Записывает в ImportTask->Options значение DNAConfigHolder
147 Иначе
147   Если (UDNAAsset* OldDNA = SkeletalMesh->GetAssetUserData<UDNAAsset>())
149     Объявляет — UDNAConfigHolder* DNAConfigHolder = NewObject<UDNAConfigHolder>();
150     Записывает в DNAConfigHolder->Config значение FDNAConfig::Legacy(ECoordinateSystemTransformPolicy::Transform)
151     Записывает в ImportTask->Options значение DNAConfigHolder
153   Иначе
155     Объявляет — UDNAConfigHolder* DNAConfigHolder = NewObject<UDNAConfigHolder>();
156     Записывает в DNAConfigHolder->Config значение AutoDetectDNAConfig(Filename)
157     Записывает в ImportTask->Options значение DNAConfigHolder
160 Вызывает FAssetToolsModule::GetModule().Get().ImportAssetTasks({ ImportTask.Get()})
162 Если (ImportTask->ImportedObjectPaths.Num() == 1)
164   Объявляет — UDNA* ImportedDNA = Cast<UDNA>(ImportTask->GetObjects()[0]);
165   Возвращает ImportedDNA
168 Возвращает nullptr
```

<a id="sym-88306"></a>

## UDNAImporter::ExportDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporter.cpp, строка 171 · function

```
void UDNAImporter::ExportDNA(UDNA * DNAToExport,const FString FolderForExport)
```

AST · строки 171–220

```
173 Если (!DNAToExport)
175   Вызывает UE_LOGF(LogDNAImporter, Error, "DNA asset provided for export isn't valid.")
176   Завершает вызов без значения
179 Объявляет — FString FileName = FPaths::MakeValidFileName(DNAToExport->GetName());
180 Объявляет — const FString Extension = TEXT(".dna");
181 Объявляет — const FString FullExportPath = FPaths::Combine(FolderForExport, FileName + Extension);
183 Объявляет — FText Message;
184 Объявляет — FText DNAName = FText::FromString(DNAToExport->GetName());
185 Объявляет — bool bWritingDNAToFileDone = false;
187 Если (!FolderForExport.IsEmpty() && IFileManager::Get().DirectoryExists(*FolderForExport))
190   Объявляет — TSharedPtr<IDNAReader> DNAReader = DNAToExport->GetDNAReader();
191   Объявляет — const bool IsSameCoordinateSystem = (DNAReader->GetCoordinateSystem() == DNAToExport->DNAConfig.CoordinateSystem && DNAReader->GetRotationSequence() == DNAToExport->DNAConfig.RotationSequence && DNAReader->GetRotationSign() == DNAToExport->DNAConfig.RotationSign && DNAReader->GetFaceWindingOrder() == DNAToExport->DNAConfig.FaceWindingOrder);
195   Если (!IsSameCoordinateSystem)
197     Объявляет — TArray<uint8> DNABuffer;
198     Вызывает SaveDNAToBuffer(DNAReader.Get(), EDNADataLayer::All, DNABuffer)
199     Записывает в DNAReader значение LoadDNAFromBuffer(&DNABuffer, DNAToExport->DNAConfig)
202   Вызывает WriteDNAToFile(DNAReader.Get(), EDNADataLayer::All, FullExportPath)
204   Записывает в Message значение FText::Format(LOCTEXT("DNA_ExportMessageSuccess", "DNA Asset {0} successfuly exported!"), DNAName)
205   Записывает в bWritingDNAToFileDone значение true
207 Иначе
209   Записывает в Message значение FText::Format(LOCTEXT("DNA_ExportMessageFailed", "DNA Asset {0} failed to export! Folder or DNA provided aren't valid."), DNAName)
212 Объявляет — FNotificationInfo Info(Message);
213 Записывает в Info.ExpireDuration значение 3.0f
214 Записывает в Info.bUseLargeFont значение false
215 Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
216 Если (Notification.IsValid())
218   Вызывает Notification->SetCompletionState(bWritingDNAToFileDone ? SNotificationItem::CS_Success : SNotificationItem::CS_Fail)
```

<a id="sym-88307"></a>

## UDNAImporter::ConvertFromLegacyAssetUserData

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporter.cpp, строка 222 · function

```
bool UDNAImporter::ConvertFromLegacyAssetUserData(USkeletalMesh * SkeletalMesh)
```

AST · строки 222–279

```
224 Если (UDNAAsset* LegacyDNA = SkeletalMesh->GetAssetUserData<UDNAAsset>())
226   Объявляет — UPackage* SkeletalMeshPackage = SkeletalMesh->GetOutermost();
227   Объявляет — FString SkeletalMeshPackagePath = SkeletalMeshPackage->GetName();
229   Объявляет — const FString DNAName = FString::Printf(TEXT("%s_DNA"), *SkeletalMesh->GetName());
230   Объявляет — FString DNAPackagePath = FPackageName::GetLongPackagePath(SkeletalMeshPackagePath);
231   Обновляет DNAPackagePath операцией /= с DNAName
233   Объявляет — UPackage* DNAPackage = CreatePackage(*DNAPackagePath);
235   Объявляет — UDNA* NewDNAAsset = NewObject<UDNA>(DNAPackage, UDNA::StaticClass());
236   Вызывает NewDNAAsset->SetDNAReader(LegacyDNA->GetDNAReader())
239   Объявляет — const FDNAConfig LegacyConfig = FDNAConfig::Legacy();
240   Если (NewDNAAsset->DNAConfig.CoordinateSystem == LegacyConfig.CoordinateSystem && NewDNAAsset->DNAConfig.RotationSign == LegacyConfig.RotationSign && NewDNAAsset->DNAConfig.RotationSequence == LegacyConfig.RotationSequence && NewDNAAsset->DNAConfig.FaceWindingOrder == LegacyConfig.FaceWindingOrder)
245     Вызывает NewDNAAsset->RestoreLegacyUEMHCCompatibility()
248   Записывает в NewDNAAsset->AssetImportData значение DuplicateObject(LegacyDNA->AssetImportData.Get(), NewDNAAsset)
250   Вызывает NewDNAAsset->Rename(*DNAName, DNAPackage)
251   Вызывает NewDNAAsset->SetFlags(RF_Public | RF_Standalone | RF_Transactional)
252   Вызывает FAssetRegistryModule::AssetCreated(NewDNAAsset)
253   Вызывает NewDNAAsset->MarkPackageDirty()
256   Вызывает SkeletalMesh->RemoveUserDataOfClass(UDNAAsset::StaticClass())
257   Объявляет — UDNAAssetUserData* DNAAssetUserData = NewObject<UDNAAssetUserData>(SkeletalMesh);
258   Записывает в DNAAssetUserData->DNAAsset значение NewDNAAsset
259   Вызывает SkeletalMesh->AddAssetUserData(DNAAssetUserData)
260   Вызывает SkeletalMesh->MarkPackageDirty()
262   Возвращает true
264 Иначе
266   Объявляет — FText SkelMeshName = FText::FromString(SkeletalMesh->GetName());
267   Объявляет — const FText Message = FText::Format(LOCTEXT("DNA_CreateErrorMessage", "{0} SkeletalMesh doesn't have Legacy DNA Asset User Data attached!"), SkelMeshName);
268   Объявляет — FNotificationInfo Info(Message);
269   Записывает в Info.ExpireDuration значение 3.0f
270   Записывает в Info.bUseLargeFont значение false
271   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
272   Если (Notification.IsValid())
274     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
277   Возвращает false
```

<a id="sym-88308"></a>

## UDNAImporter::ReimportDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporter.cpp, строка 281 · function

```
void UDNAImporter::ReimportDNA(UDNA * ReimportDNA)
```

AST · строки 281–318

```
283 Если (!ReimportDNA)
285   Объявляет — const FText Message = LOCTEXT("DNA_ReimportFailedInvalidDNA", "Invalid DNA for reimport!");
286   Вызывает UE_LOGFMT(LogDNAImporter, Error, "{}", *Message.ToString())
287   Завершает вызов без значения
290 Если (ReimportDNA->AssetImportData && !ReimportDNA->AssetImportData->GetFirstFilename().IsEmpty())
292   Объявляет — FString Filename = ReimportDNA->AssetImportData->GetFirstFilename();
293   Объявляет — UDNAAssetImportFactory* DNAFactory = NewObject<UDNAAssetImportFactory>(UDNAAssetImportFactory::StaticClass());
295   Объявляет — bool bSuccess = FReimportManager::Instance()->Reimport(ReimportDNA, false, true, Filename, DNAFactory);
297   Если (!bSuccess)
299     Объявляет — const FText Message = LOCTEXT("DNA_ReimportFailedMessage", "Reimporting of DNA failed");
300     Вызывает UE_LOGFMT(LogDNAImporter, Error, "{}", *Message.ToString())
303 Иначе
305   Объявляет — FText DNAName = FText::FromString(ReimportDNA->GetName());
306   Объявляет — const FText Message = FText::Format(LOCTEXT("DNA_ReimportErrorMessage", "DNA Asset or AssetImportData is missing for Reimport {0} "), DNAName);
307   Объявляет — FNotificationInfo Info(Message);
308   Записывает в Info.ExpireDuration значение 3.0f
309   Записывает в Info.bUseLargeFont значение false
310   Объявляет — TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(Info);
311   Если (Notification.IsValid())
313     Вызывает Notification->SetCompletionState(SNotificationItem::CS_Fail)
316   Вызывает UE_LOGFMT(LogDNAImporter, Error, "{}", *Message.ToString())
```

<a id="sym-88309"></a>

## UDNAImporter::ExportDNAWithPrompt

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporter.cpp, строка 320 · function

```
void UDNAImporter::ExportDNAWithPrompt(UDNA * DNAToExport)
```

AST · строки 320–348

```
322 Если (!DNAToExport)
324   Объявляет — const FText Message = LOCTEXT("DNA_ExportFailedInvalidDNA", "Invalid DNA for export!");
325   Вызывает UE_LOGFMT(LogDNAImporter, Error, "{}", *Message.ToString())
326   Завершает вызов без значения
329 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
332 Если (DesktopPlatform)
334   Объявляет — FString ChosenFolder;
335   Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
336   Объявляет — const bool bPicked = DesktopPlatform->OpenDirectoryDialog( ParentWindowHandle, TEXT("Choose Folder"), TEXT(""), ChosenFolder );
343   Если (bPicked)
345     Вызывает ExportDNA(DNAToExport, ChosenFolder)
```

<a id="sym-88310"></a>

## UDNAImporter::PromptForDNAImportFile

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporter.cpp, строка 350 · function

```
FString UDNAImporter::PromptForDNAImportFile()
```

AST · строки 350–388

```
352 Объявляет — const FText PromptTitle = LOCTEXT("DNAPromptTitle", "Choose a file to import for DNA");
354 Объявляет — FString ChosenFilename("");
356 Объявляет — FString ExtensionStr;
357 Обновляет ExtensionStr операцией += с TEXT("All model files|*.dna|")
358 Обновляет ExtensionStr операцией += с TEXT("DNA files|*.dna|")
359 Обновляет ExtensionStr операцией += с TEXT("All files|*.*")
362 Объявляет — TArray<FString> OpenFilenames;
363 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
364 Объявляет — bool bOpen = false;
365 Если (DesktopPlatform)
367   Записывает в bOpen значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), PromptTitle.ToString(), *FEditorDirectories::Get().GetLastDirectory(ELastDirectory::UNR), TEXT(""), *ExtensionStr, EFileDialogFlags::None, OpenFilenames )
378 Если (bOpen)
380   Если (OpenFilenames.Num() == 1)
382     Записывает в ChosenFilename значение OpenFilenames[0]
383     Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::UNR, FPaths::GetPath(ChosenFilename))
387 Возвращает ChosenFilename
```

<a id="sym-88311"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporterLibrary.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDNAImporterLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-88312"></a>

## UDNAImporterLibrary::ImportSkeletalMeshDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporterLibrary.cpp, строка 15 · function

```
void UDNAImporterLibrary::ImportSkeletalMeshDNA(const FString FileName,UObject * Mesh)
```

AST · строки 15–35

```
18 Объявляет — FString CleanedFileName = FileName.TrimStartAndEnd();
19 Вызывает FPaths::MakeStandardFilename(CleanedFileName)
20 Записывает в CleanedFileName значение FPaths::ConvertRelativePathToFull(CleanedFileName)
22 Если (!IFileManager::Get().FileExists(*CleanedFileName))
24   Вызывает UE_LOGF(LogDNAImporterLibrary, Error, "DNA File doesn't exist.")
25   Завершает вызов без значения
28 Объявляет — TStrongObjectPtr<UDNAImporter> DNAImporter(NewObject<UDNAImporter>());
30 Если (!DNAImporter->ImportDNAAutomated(CleanedFileName, Cast<USkeletalMesh>(Mesh)))
32   Вызывает UE_LOGF(LogDNAImporterLibrary, Error, "Importing of DNA failed.")
```

<a id="sym-88313"></a>

## UDNAImporterLibrary::ImportAndAttachDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/DNAImporterLibrary.cpp, строка 37 · function

```
void UDNAImporterLibrary::ImportAndAttachDNA(const FString FileName,USkeletalMesh * Mesh,bool bReplaceExisting)
```

AST · строки 37–56

```
40 Объявляет — FString CleanedFileName = FileName.TrimStartAndEnd();
41 Вызывает FPaths::MakeStandardFilename(CleanedFileName)
42 Записывает в CleanedFileName значение FPaths::ConvertRelativePathToFull(CleanedFileName)
44 Если (!IFileManager::Get().FileExists(*CleanedFileName))
46   Вызывает UE_LOGF(LogDNAImporterLibrary, Error, "DNA File doesn't exist.")
47   Завершает вызов без значения
50 Объявляет — TStrongObjectPtr<UDNAImporter> DNAImporter(NewObject<UDNAImporter>());
52 Если (!DNAImporter->ImportDNAAutomated(CleanedFileName, Mesh, bReplaceExisting))
54   Вызывает UE_LOGF(LogDNAImporterLibrary, Error, "Importing of DNA failed.")
```

<a id="sym-88314"></a>

## IMPLEMENT_MODULE

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicEditor.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(FRigLogicEditor,RigLogicEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-88315"></a>

## FRigLogicEditor::StartupModule

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicEditor.cpp, строка 28 · function

```
void FRigLogicEditor::StartupModule()
```

AST · строки 28–47

```
30 Вызывает UObject::FAssetRegistryTag::OnGetExtraObjectTagsWithContext.AddStatic(&GetAssetRegistryTagsForDNA)
32 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
33 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( TEXT("CoordinateSystem"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FCoordinateSystemCustomization::MakeInstance) )
38 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( TEXT("PerPlatformERigLogicCalculationType"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerPlatformEnumCustomization::MakeInstanceCalculationType) )
43 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( TEXT("PerPlatformERigLogicFloatingPointType"), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPerPlatformEnumCustomization::MakeInstanceFloatingPointType) )
```

<a id="sym-88316"></a>

## FRigLogicEditor::GetAssetRegistryTagsForDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicEditor.cpp, строка 49 · function

```
void FRigLogicEditor::GetAssetRegistryTagsForDNA(FAssetRegistryTagsContext Context)
```

AST · строки 49–86

```
51 Объявляет — const USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(Context.GetObject());
52 Если (SkelMesh)
54   Объявляет — FString DNAName;
56   Объявляет — USkeletalMesh* MutableSkelMesh = const_cast<USkeletalMesh*>(SkelMesh);
58   Если (const UDNAAssetUserData* DNAAssetUserData = MutableSkelMesh->GetAssetUserData<UDNAAssetUserData>())
60     Если (UDNA* DNA = DNAAssetUserData->DNAAsset)
62       Записывает в DNAName значение DNA->GetName()
67   Если (DNAName.IsEmpty())
69     Если (UDNAAsset* DNAAsset = MutableSkelMesh->GetAssetUserData<UDNAAsset>())
71       Объявляет — TSharedPtr<IDNAReader> DNAReader = DNAAsset->GetDNAReader();
72       Если (DNAReader.IsValid())
74         Записывает в DNAName значение DNAReader->GetName()
79   Если (DNAName.IsEmpty())
81     Записывает в DNAName значение TEXT("No DNA")
84   Вызывает Context.AddTag(UObject::FAssetRegistryTag("DNA", DNAName, UObject::FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-88317"></a>

## FRigLogicEditor::ShutdownModule

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicEditor.cpp, строка 88 · function

```
void FRigLogicEditor::ShutdownModule()
```

AST · строки 88–97

```
90 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
92   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
93   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("CoordinateSystem"))
94   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("PerPlatformERigLogicCalculationType"))
95   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TEXT("PerPlatformERigLogicFloatingPointType"))
```

<a id="sym-88318"></a>

## FPerPlatformEnumCustomization::FPerPlatformEnumCustomization

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 18 · function

```
FPerPlatformEnumCustomization::FPerPlatformEnumCustomization(const UEnum * InEnum)
```

AST · строки 18–20

```
18 Инициализирует — : Enum(InEnum)
19 Пустое тело функции.
```

<a id="sym-88319"></a>

## FPerPlatformEnumCustomization::MakeInstanceCalculationType

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 22 · function

```
TSharedRef<IPropertyTypeCustomization> FPerPlatformEnumCustomization::MakeInstanceCalculationType()
```

AST · строки 22–25

```
24 Возвращает MakeShareable(new FPerPlatformEnumCustomization(StaticEnum<ERigLogicCalculationType>()))
```

<a id="sym-88320"></a>

## FPerPlatformEnumCustomization::MakeInstanceFloatingPointType

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 27 · function

```
TSharedRef<IPropertyTypeCustomization> FPerPlatformEnumCustomization::MakeInstanceFloatingPointType()
```

AST · строки 27–30

```
29 Возвращает MakeShareable(new FPerPlatformEnumCustomization(StaticEnum<ERigLogicFloatingPointType>()))
```

<a id="sym-88321"></a>

## FPerPlatformEnumCustomization::CustomizeChildren

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 32 · function

```
void FPerPlatformEnumCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 32–61

```
34 Записывает в PropertyUtilities значение StructCustomizationUtils.GetPropertyUtilities()
36 Объявляет — TAttribute<TArray<FName>> PlatformOverrideNames = TAttribute<TArray<FName>>::Create( TAttribute<TArray<FName>>::FGetter::CreateSP(this, &FPerPlatformEnumCustomization::GetPlatformOverrideNames, StructPropertyHandle));
39 Объявляет — FPerPlatformPropertyCustomNodeBuilderArgs Args;
40 Записывает в Args.FilterText значение StructPropertyHandle->GetPropertyDisplayName()
41 Записывает в Args.OnGenerateNameWidget значение FOnGetContent::CreateLambda([StructPropertyHandle]() { return StructPropertyHandle->CreatePropertyNameWidget(); })
45 Записывает в Args.PlatformOverrideNames значение PlatformOverrideNames
46 Записывает в Args.OnAddPlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FPerPlatformEnumCustomization::AddPlatformOverride, StructPropertyHandle)
48 Записывает в Args.OnRemovePlatformOverride значение FOnPlatformOverrideAction::CreateSP(this, &FPerPlatformEnumCustomization::RemovePlatformOverride, StructPropertyHandle)
50 Записывает в Args.OnGenerateWidgetForPlatformRow значение FOnGenerateWidget::CreateLambda( [this, StructPropertyHandle](FName PlatformGroupName) { return MakeEnumWidget(PlatformGroupName, StructPropertyHandle); })
55 Записывает в Args.IsEnabled значение TAttribute<bool>::CreateLambda([StructPropertyHandle]() { return StructPropertyHandle->IsEditable(); })
60 Вызывает StructBuilder.AddCustomBuilder(MakeShared<FPerPlatformPropertyCustomNodeBuilder>(MoveTemp(Args)))
```

<a id="sym-88322"></a>

## FPerPlatformEnumCustomization::CustomizeChildren::__anon29a8a87a0102

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 42 · function

```
FPerPlatformEnumCustomization::CustomizeChildren::__anon29a8a87a0102()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [StructPropertyHandle]
43 Возвращает StructPropertyHandle->CreatePropertyNameWidget()
```

<a id="sym-88323"></a>

## FPerPlatformEnumCustomization::CustomizeChildren::__anon29a8a87a0202

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 52 · function

```
FPerPlatformEnumCustomization::CustomizeChildren::__anon29a8a87a0202(FName PlatformGroupName)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [this, StructPropertyHandle]
53 Возвращает MakeEnumWidget(PlatformGroupName, StructPropertyHandle)
```

<a id="sym-88324"></a>

## FPerPlatformEnumCustomization::CustomizeChildren::__anon29a8a87a0302

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 56 · function

```
FPerPlatformEnumCustomization::CustomizeChildren::__anon29a8a87a0302()
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [StructPropertyHandle]
57 Возвращает StructPropertyHandle->IsEditable()
```

<a id="sym-88325"></a>

## FPerPlatformEnumCustomization::MakeEnumWidget

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 63 · function

```
TSharedRef<SWidget> FPerPlatformEnumCustomization::MakeEnumWidget(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

AST · строки 63–125

```
66 Объявляет — TSharedPtr<IPropertyHandle> EditProperty;
68 Если (PlatformGroupName == NAME_None)
70   Записывает в EditProperty значение StructPropertyHandle->GetChildHandle(FName("Default"))
72 Иначе
74   Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerPlatform"));
75   Если (MapProperty.IsValid())
77     Объявляет — uint32 NumChildren = 0;
78     Вызывает MapProperty->GetNumChildren(NumChildren)
79     Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ChildIdx++)
81       Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = MapProperty->GetChildHandle(ChildIdx);
82       Если (ChildProperty.IsValid())
84         Объявляет — TSharedPtr<IPropertyHandle> KeyProperty = ChildProperty->GetKeyHandle();
85         Если (KeyProperty.IsValid())
87           Объявляет — FName KeyName;
88           Если (KeyProperty->GetValue(KeyName) == FPropertyAccess::Success && KeyName == PlatformGroupName)
90             Записывает в EditProperty значение ChildProperty
91             Выходит из ближайшего цикла или switch — break;
99 Если (!EditProperty.IsValid())
101   Возвращает SNullWidget::NullWidget
105 Объявляет — TSharedPtr<IPropertyHandle> SharedEditProperty = EditProperty;
107 Возвращает SNew(SEnumComboBox, Enum) .Font(IDetailLayoutBuilder::GetDetailFont()) .CurrentValue_Lambda([SharedEditProperty]() -> int32 { int32 Value = 0; if (SharedEditProperty.IsValid()) { SharedEditProperty->GetValue(Value); } return Value; }) .OnEnumSelectionChanged_Lambda([SharedEditProperty](int32 NewValue, ESelectInfo::Type) { if (SharedEditProperty.IsValid()) { SharedEditProperty->SetValue(NewValue); } })
```

<a id="sym-88326"></a>

## FPerPlatformEnumCustomization::MakeEnumWidget::__anon29a8a87a0402

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 110 · function

```
int32 FPerPlatformEnumCustomization::MakeEnumWidget::__anon29a8a87a0402()
```

Лямбда AST · строки 110–117

```
109 Захват лямбды — [SharedEditProperty]
111 Объявляет — int32 Value = 0;
112 Если (SharedEditProperty.IsValid())
114   Вызывает SharedEditProperty->GetValue(Value)
116 Возвращает Value
```

<a id="sym-88327"></a>

## FPerPlatformEnumCustomization::MakeEnumWidget::__anon29a8a87a0502

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 119 · function

```
FPerPlatformEnumCustomization::MakeEnumWidget::__anon29a8a87a0502(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 119–124

```
118 Захват лямбды — [SharedEditProperty]
120 Если (SharedEditProperty.IsValid())
122   Вызывает SharedEditProperty->SetValue(NewValue)
```

<a id="sym-88328"></a>

## FPerPlatformEnumCustomization::GetPlatformOverrideNames

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 127 · function

```
TArray<FName> FPerPlatformEnumCustomization::GetPlatformOverrideNames(TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

AST · строки 127–149

```
129 Объявляет — TArray<FName> PlatformOverrideNames;
131 Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerPlatform"));
132 Если (MapProperty.IsValid())
134   Объявляет — TArray<const void*> RawData;
135   Вызывает MapProperty->AccessRawData(RawData)
136   Перебор — for (const void* Data : RawData)
138     Объявляет — const TMap<FName, int32>* PerPlatformMap = static_cast<const TMap<FName, int32>*>(Data);
139     Вызывает check(PerPlatformMap)
140     Объявляет — TArray<FName> KeyArray;
141     Вызывает PerPlatformMap->GenerateKeyArray(KeyArray)
142     Перебор — for (FName PlatformName : KeyArray)
144       Вызывает PlatformOverrideNames.AddUnique(PlatformName)
148 Возвращает PlatformOverrideNames
```

<a id="sym-88329"></a>

## FPerPlatformEnumCustomization::AddPlatformOverride

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 151 · function

```
bool FPerPlatformEnumCustomization::AddPlatformOverride(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 151–190

```
153 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPlatformOverride", "Add Platform Override"));
155 Объявляет — TSharedPtr<IPropertyHandle> PerPlatformProperty = StructPropertyHandle->GetChildHandle(FName("PerPlatform"));
156 Объявляет — TSharedPtr<IPropertyHandle> DefaultProperty = StructPropertyHandle->GetChildHandle(FName("Default"));
158 Если (PerPlatformProperty.IsValid() && DefaultProperty.IsValid())
160   Объявляет — TSharedPtr<IPropertyHandleMap> MapProperty = PerPlatformProperty->AsMap();
161   Если (MapProperty.IsValid())
163     Вызывает MapProperty->AddItem()
164     Объявляет — uint32 NumChildren = 0;
165     Вызывает PerPlatformProperty->GetNumChildren(NumChildren)
166     Цикл — for (uint32 ChildIdx = 0; ChildIdx < NumChildren; ChildIdx++)
168       Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = PerPlatformProperty->GetChildHandle(ChildIdx);
169       Если (ChildProperty.IsValid())
171         Объявляет — TSharedPtr<IPropertyHandle> KeyProperty = ChildProperty->GetKeyHandle();
172         Если (KeyProperty.IsValid())
174           Объявляет — FName KeyName;
175           Если (KeyProperty->GetValue(KeyName) == FPropertyAccess::Success && KeyName == NAME_None)
177             Вызывает KeyProperty->SetValue(PlatformGroupName)
179             Объявляет — FString PropertyValueString;
180             Вызывает DefaultProperty->GetValueAsFormattedString(PropertyValueString)
181             Вызывает ChildProperty->SetValueFromFormattedString(PropertyValueString)
182             Возвращает true
189 Возвращает false
```

<a id="sym-88330"></a>

## FPerPlatformEnumCustomization::RemovePlatformOverride

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.cpp, строка 192 · function

```
bool FPerPlatformEnumCustomization::RemovePlatformOverride(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 192–218

```
194 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemovePlatformOverride", "Remove Platform Override"));
196 Объявляет — TSharedPtr<IPropertyHandle> MapProperty = StructPropertyHandle->GetChildHandle(FName("PerPlatform"));
197 Если (MapProperty.IsValid())
199   Объявляет — TArray<const void*> RawData;
200   Вызывает MapProperty->AccessRawData(RawData)
201   Перебор — for (const void* Data : RawData)
203     Объявляет — TMap<FName, int32>* PerPlatformMap = const_cast<TMap<FName, int32>*>(static_cast<const TMap<FName, int32>*>(Data));
204     Вызывает check(PerPlatformMap)
205     Объявляет — TArray<FName> KeyArray;
206     Вызывает PerPlatformMap->GenerateKeyArray(KeyArray)
207     Перебор — for (FName PlatformName : KeyArray)
209       Если (PlatformName == PlatformGroupName)
211         Вызывает PerPlatformMap->Remove(PlatformName)
212         Возвращает true
217 Возвращает false
```

<a id="sym-88331"></a>

## FPerPlatformEnumCustomization::MakeInstanceCalculationType

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPerPlatformEnumCustomization::MakeInstanceCalculationType()
```

[Разбор связанной реализации](symbols-0089.md#sym-88319)

<a id="sym-88332"></a>

## FPerPlatformEnumCustomization::MakeInstanceFloatingPointType

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPerPlatformEnumCustomization::MakeInstanceFloatingPointType()
```

[Разбор связанной реализации](symbols-0089.md#sym-88320)

<a id="sym-88333"></a>

## FPerPlatformEnumCustomization::FPerPlatformEnumCustomization

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.h, строка 23 · prototype

```
FPerPlatformEnumCustomization::FPerPlatformEnumCustomization(const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-0089.md#sym-88318)

<a id="sym-88334"></a>

## FPerPlatformEnumCustomization::CustomizeHeader

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.h, строка 26 · function

```
void FPerPlatformEnumCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 26–30

```
29 Пустое тело функции.
```

<a id="sym-88335"></a>

## FPerPlatformEnumCustomization::CustomizeChildren

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.h, строка 32 · prototype

```
void FPerPlatformEnumCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0089.md#sym-88321)

<a id="sym-88336"></a>

## FPerPlatformEnumCustomization::MakeEnumWidget

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.h, строка 37 · prototype

```
TSharedRef<SWidget> FPerPlatformEnumCustomization::MakeEnumWidget(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88325)

<a id="sym-88337"></a>

## FPerPlatformEnumCustomization::GetPlatformOverrideNames

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.h, строка 40 · prototype

```
TArray<FName> FPerPlatformEnumCustomization::GetPlatformOverrideNames(TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88328)

<a id="sym-88338"></a>

## FPerPlatformEnumCustomization::AddPlatformOverride

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.h, строка 41 · prototype

```
bool FPerPlatformEnumCustomization::AddPlatformOverride(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-0089.md#sym-88329)

<a id="sym-88339"></a>

## FPerPlatformEnumCustomization::RemovePlatformOverride

Plugins/Animation/RigLogic/Source/RigLogicEditor/Private/RigLogicPerPlatformCustomization.h, строка 42 · prototype

```
bool FPerPlatformEnumCustomization::RemovePlatformOverride(FName PlatformGroupName,TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-0089.md#sym-88330)

<a id="sym-88340"></a>

## UConvertLegacyDNAAssetsCommandlet::UConvertLegacyDNAAssetsCommandlet

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/Commandlets/ConvertLegacyDNAAssetsCommandlet.h, строка 31 · prototype

```
UConvertLegacyDNAAssetsCommandlet::UConvertLegacyDNAAssetsCommandlet()
```

[Разбор связанной реализации](symbols-0089.md#sym-88235)

<a id="sym-88341"></a>

## UConvertLegacyDNAAssetsCommandlet::Main

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/Commandlets/ConvertLegacyDNAAssetsCommandlet.h, строка 34 · prototype

```
int32 UConvertLegacyDNAAssetsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0089.md#sym-88236)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-88342"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportFactory.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDNAImportFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-88343"></a>

## UDNAAssetImportFactory::PostInitProperties

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportFactory.h, строка 34 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UDNAAssetImportFactory::PostInitProperties()
```

[Разбор связанной реализации](symbols-0089.md#sym-88288)

Комментарий исходника

```
UObject properties
```

<a id="sym-88344"></a>

## UDNAAssetImportFactory::CanReimport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportFactory.h, строка 37 · prototype

```
bool UDNAAssetImportFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0089.md#sym-88289)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-88345"></a>

## UDNAAssetImportFactory::SetReimportPaths

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportFactory.h, строка 38 · prototype

```
void UDNAAssetImportFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0089.md#sym-88290)

<a id="sym-88346"></a>

## UDNAAssetImportFactory::Reimport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportFactory.h, строка 39 · prototype

```
EReimportResult::Type UDNAAssetImportFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0089.md#sym-88291)

<a id="sym-88347"></a>

## UDNAAssetImportFactory::PostImportCleanUp

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportFactory.h, строка 40 · function

```
void UDNAAssetImportFactory::PostImportCleanUp()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает CleanUp()
```

<a id="sym-88348"></a>

## UDNAAssetImportFactory::FactoryCreateFile

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportFactory.h, строка 44 · prototype

```
UObject * UDNAAssetImportFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0089.md#sym-88292)

Комментарий исходника

```
UFactory interface
```

<a id="sym-88349"></a>

## UDNAAssetImportFactory::FactoryCanImport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportFactory.h, строка 45 · prototype

```
bool UDNAAssetImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0089.md#sym-88293)

<a id="sym-88350"></a>

## UDNAAssetImportFactory::CleanUp

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportFactory.h, строка 46 · function

```
void UDNAAssetImportFactory::CleanUp()
```

Границы Ctags · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-88351"></a>

## UDEPRECATED_DNAAssetImportUI::ResetToDefault

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportUI.h, строка 28 · function

```
void UDEPRECATED_DNAAssetImportUI::ResetToDefault()
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-88352"></a>

## UDEPRECATED_DNAAssetImportUI::ParseFromJson

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportUI.h, строка 31 · function

```
void UDEPRECATED_DNAAssetImportUI::ParseFromJson(TSharedRef<class FJsonObject> ImportSettingsJson)
```

Границы Ctags · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-88353"></a>

## SDNAAssetImportWindow::SLATE_BEGIN_ARGS

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 18 · function

```
SDNAAssetImportWindow::SLATE_BEGIN_ARGS(SDNAAssetImportWindow)
```

AST · строки 18–23

```
19 Инициализирует — : _WidgetWindow() , _FullPath() , _MaxWindowHeight(0.0f) , _MaxWindowWidth(0.0f)
23 Пустое тело функции.
```

<a id="sym-88354"></a>

## SDNAAssetImportWindow::Construct

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 32 · prototype

```
void SDNAAssetImportWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0089.md#sym-88294)

<a id="sym-88355"></a>

## SDNAAssetImportWindow::SupportsKeyboardFocus

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 33 · function

```
bool SDNAAssetImportWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-88356"></a>

## SDNAAssetImportWindow::OnImport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 35 · function

```
FReply SDNAAssetImportWindow::OnImport()
```

AST · строки 35–43

```
37 Записывает в bShouldImport значение true
38 Если (WidgetWindow.IsValid())
40   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
42 Возвращает FReply::Handled()
```

<a id="sym-88357"></a>

## SDNAAssetImportWindow::OnImportAll

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 45 · function

```
FReply SDNAAssetImportWindow::OnImportAll()
```

Возвращает результат OnImport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает OnImport()
```

<a id="sym-88358"></a>

## SDNAAssetImportWindow::OnCancel

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 50 · function

```
FReply SDNAAssetImportWindow::OnCancel()
```

AST · строки 50–58

```
52 Записывает в bShouldImport значение false
53 Если (WidgetWindow.IsValid())
55   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
57 Возвращает FReply::Handled()
```

<a id="sym-88359"></a>

## SDNAAssetImportWindow::OnKeyDown

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 60 · function

```
FReply SDNAAssetImportWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 60–68

```
62 Если (InKeyEvent.GetKey() == EKeys::Escape)
64   Возвращает OnCancel()
67 Возвращает FReply::Unhandled()
```

<a id="sym-88360"></a>

## SDNAAssetImportWindow::ShouldImport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 70 · function

```
bool SDNAAssetImportWindow::ShouldImport() const
```

AST · строки 70–73

```
72 Возвращает bShouldImport
```

<a id="sym-88361"></a>

## SDNAAssetImportWindow::SDNAAssetImportWindow

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 75 · function

```
SDNAAssetImportWindow::SDNAAssetImportWindow()
```

AST · строки 75–77

```
76 Инициализирует — : bShouldImport(false)
77 Пустое тело функции.
```

<a id="sym-88362"></a>

## SDNAAssetImportWindow::CanImport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 81 · prototype

```
bool SDNAAssetImportWindow::CanImport() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88297)

<a id="sym-88363"></a>

## SDNAAssetImportWindow::OnResetToDefaultClick

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 82 · prototype

```
FReply SDNAAssetImportWindow::OnResetToDefaultClick() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88295)

<a id="sym-88364"></a>

## SDNAAssetImportWindow::GetImportTypeDisplayText

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAAssetImportWindow.h, строка 83 · prototype

```
FText SDNAAssetImportWindow::GetImportTypeDisplayText() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88296)

<a id="sym-88365"></a>

## UDNAImportSettings::UDNAImportSettings

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImportSettings.h, строка 22 · prototype

```
UDNAImportSettings::UDNAImportSettings()
```

[Разбор связанной реализации](symbols-0089.md#sym-88301)

<a id="sym-88366"></a>

## UDNAImportSettings::GetContainerName

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImportSettings.h, строка 24 · function

```
FName UDNAImportSettings::GetContainerName() const
```

AST · строки 24–24

```
24 Возвращает "Project"
```

<a id="sym-88367"></a>

## UDNAImportSettings::GetCategoryName

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImportSettings.h, строка 25 · function

```
FName UDNAImportSettings::GetCategoryName() const
```

AST · строки 25–25

```
25 Возвращает "Plugins"
```

<a id="sym-88368"></a>

## UDNAImportSettings::GetSectionName

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImportSettings.h, строка 26 · function

```
FName UDNAImportSettings::GetSectionName() const
```

AST · строки 26–26

```
26 Возвращает "RigLogic"
```

<a id="sym-88369"></a>

## UDNAImporter::ImportDNAWithPrompt

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporter.h, строка 22 · prototype

```
UDNA * UDNAImporter::ImportDNAWithPrompt(TArray<USkeletalMesh * > SkeletalMeshes)
```

[Разбор связанной реализации](symbols-0089.md#sym-88303)

Комментарий исходника

```
Importing DNA asset with prompt for choosing a DNA file from disk
```

<a id="sym-88370"></a>

## UDNAImporter::ImportDNAAutomated

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporter.h, строка 27 · prototype

```
bool UDNAImporter::ImportDNAAutomated(const FString FileName,USkeletalMesh * SkeletalMesh,bool bReplaceExisting=true)
```

[Разбор связанной реализации](symbols-0089.md#sym-88304)

Комментарий исходника

```
Importing DNA asset automatically from sent file and SkeletalMesh provided
```

<a id="sym-88371"></a>

## UDNAImporter::ConvertFromLegacyAssetUserData

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporter.h, строка 32 · prototype

```
bool UDNAImporter::ConvertFromLegacyAssetUserData(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0089.md#sym-88307)

Комментарий исходника

```
Creating a DNA Asset from legacy DNA Asset User Data that should exist on Skeletal Mesh
```

<a id="sym-88372"></a>

## UDNAImporter::ReimportDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporter.h, строка 37 · prototype

```
void UDNAImporter::ReimportDNA(UDNA * ReimportDNA)
```

[Разбор связанной реализации](symbols-0089.md#sym-88308)

Комментарий исходника

```
Reimporting DNA asset provided
```

<a id="sym-88373"></a>

## UDNAImporter::ExportDNAWithPrompt

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporter.h, строка 42 · prototype

```
void UDNAImporter::ExportDNAWithPrompt(UDNA * DNAToExport)
```

[Разбор связанной реализации](symbols-0089.md#sym-88309)

Комментарий исходника

```
Export DNA asset to choosen folder
```

<a id="sym-88374"></a>

## UDNAImporter::ExportDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporter.h, строка 44 · prototype

```
void UDNAImporter::ExportDNA(UDNA * DNAToExport,const FString FolderToExportTo)
```

[Разбор связанной реализации](symbols-0089.md#sym-88306)

<a id="sym-88375"></a>

## UDNAImporter::PromptForDNAImportFile

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporter.h, строка 48 · prototype

```
FString UDNAImporter::PromptForDNAImportFile()
```

[Разбор связанной реализации](symbols-0089.md#sym-88310)

<a id="sym-88376"></a>

## UDNAImporter::ImportDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporter.h, строка 49 · prototype

```
UDNA * UDNAImporter::ImportDNA(const FString Filename,USkeletalMesh * SkeletalMesh,bool bReplaceExisting=true)
```

[Разбор связанной реализации](symbols-0089.md#sym-88305)

<a id="sym-88377"></a>

## UDNAImporterLibrary::ImportSkeletalMeshDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporterLibrary.h, строка 22 · prototype

```
UE_API void UDNAImporterLibrary::ImportSkeletalMeshDNA(const FString FileName,UObject * Mesh)
```

[Разбор связанной реализации](symbols-0089.md#sym-88312)

Комментарий исходника

```
Import a DNA file onto the specified mesh asset.
```

<a id="sym-88378"></a>

## UDNAImporterLibrary::ImportAndAttachDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/DNAImporterLibrary.h, строка 26 · prototype

```
UE_API void UDNAImporterLibrary::ImportAndAttachDNA(const FString FileName,USkeletalMesh * Mesh,bool bReplaceExisting)
```

[Разбор связанной реализации](symbols-0089.md#sym-88313)

Комментарий исходника

```
Import a DNA file onto the specified mesh asset.
```

<a id="sym-88379"></a>

## FRigLogicEditor::StartupModule

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/RigLogicEditor.h, строка 18 · prototype

```
UE_API void FRigLogicEditor::StartupModule()
```

[Разбор связанной реализации](symbols-0089.md#sym-88315)

<a id="sym-88380"></a>

## FRigLogicEditor::ShutdownModule

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/RigLogicEditor.h, строка 19 · prototype

```
UE_API void FRigLogicEditor::ShutdownModule()
```

[Разбор связанной реализации](symbols-0089.md#sym-88317)

<a id="sym-88381"></a>

## FRigLogicEditor::OnExtendSkelMeshWithDNASelectionMenu

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/RigLogicEditor.h, строка 24 · prototype

```
UE_API TSharedRef<FExtender> FRigLogicEditor::OnExtendSkelMeshWithDNASelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

Реализация для этой записи пока не установлена.

<a id="sym-88382"></a>

## FRigLogicEditor::CreateDnaActionsSubMenu

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/RigLogicEditor.h, строка 25 · prototype

```
UE_API void FRigLogicEditor::CreateDnaActionsSubMenu(FMenuBuilder & MenuBuilder,const TArray<FAssetData> SelectedAssets)
```

Реализация для этой записи пока не установлена.

<a id="sym-88383"></a>

## FRigLogicEditor::GetDNAMenu

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/RigLogicEditor.h, строка 26 · prototype

```
UE_API void FRigLogicEditor::GetDNAMenu(FMenuBuilder & MenuBuilder,const TArray<FAssetData> SelectedAssets)
```

Реализация для этой записи пока не установлена.

<a id="sym-88384"></a>

## FRigLogicEditor::ExecuteDNAImport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/RigLogicEditor.h, строка 28 · prototype

```
UE_API void FRigLogicEditor::ExecuteDNAImport(UObject * Mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-88385"></a>

## FRigLogicEditor::ExecuteDNAReimport

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/RigLogicEditor.h, строка 29 · prototype

```
UE_API void FRigLogicEditor::ExecuteDNAReimport(UObject * Mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-88386"></a>

## FRigLogicEditor::GetAssetRegistryTagsForDNA

Plugins/Animation/RigLogic/Source/RigLogicEditor/Public/RigLogicEditor.h, строка 31 · prototype

```
UE_API void FRigLogicEditor::GetAssetRegistryTagsForDNA(FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-0089.md#sym-88316)

<a id="sym-88387"></a>

## FArchiveMemoryStream::FArchiveMemoryStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 8 · function

```
FArchiveMemoryStream::FArchiveMemoryStream(FArchive * Archive)
```

AST · строки 8–14

```
8 Инициализирует — : Archive{Archive}, Origin{}
12 Вызывает check(Archive != nullptr)
13 Записывает в Origin значение Archive->Tell()
```

<a id="sym-88388"></a>

## FArchiveMemoryStream::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 16 · function

```
void FArchiveMemoryStream::seek(std::uint64_t Position)
```

AST · строки 16–20

```
18 Вызывает ensure(Position <= static_cast<std::uint64_t>(TNumericLimits<int64>::Max()))
19 Вызывает Archive->Seek(Origin + static_cast<int64>(Position))
```

<a id="sym-88389"></a>

## FArchiveMemoryStream::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 22 · function

```
std::uint64_t FArchiveMemoryStream::tell()
```

AST · строки 22–27

```
24 Объявляет — const int64 RelPosition = (Archive->Tell() - Origin);
25 Вызывает ensure(RelPosition >= 0)
26 Возвращает static_cast<std::uint64_t>(RelPosition)
```

<a id="sym-88390"></a>

## FArchiveMemoryStream::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 29 · function

```
void FArchiveMemoryStream::open()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-88391"></a>

## FArchiveMemoryStream::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 33 · function

```
void FArchiveMemoryStream::close()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-88392"></a>

## FArchiveMemoryStream::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 37 · function

```
size_t FArchiveMemoryStream::read(char * ReadToBuffer,size_t Size)
```

AST · строки 37–41

```
39 Вызывает Archive->Serialize(ReadToBuffer, Size)
40 Возвращает Size
```

<a id="sym-88393"></a>

## FArchiveMemoryStream::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 43 · function

```
size_t FArchiveMemoryStream::read(Writable * Destination,size_t Size)
```

AST · строки 43–56

```
45 Объявляет — constexpr size_t BufferSize = 4096ul;
46 Объявляет — char Buffer[BufferSize];
47 Объявляет — size_t SizeToRead = Size;
48 Цикл с условием — while (SizeToRead > BufferSize)
49   Вызывает Archive->Serialize(Buffer, BufferSize)
50   Вызывает Destination->write(Buffer, BufferSize)
51   Обновляет SizeToRead операцией -= с BufferSize
53 Вызывает Archive->Serialize(Buffer, SizeToRead)
54 Вызывает Destination->write(Buffer, SizeToRead)
55 Возвращает Size
```

<a id="sym-88394"></a>

## FArchiveMemoryStream::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 58 · function

```
size_t FArchiveMemoryStream::write(const char * WriteFromBuffer,size_t Size)
```

AST · строки 58–62

```
60 Вызывает Archive->Serialize(const_cast<char*>(WriteFromBuffer), Size)
61 Возвращает Size
```

<a id="sym-88395"></a>

## FArchiveMemoryStream::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 64 · function

```
size_t FArchiveMemoryStream::write(Readable * Source,size_t Size)
```

AST · строки 64–77

```
66 Объявляет — constexpr size_t BufferSize = 4096ul;
67 Объявляет — char Buffer[BufferSize];
68 Объявляет — size_t SizeToWrite = Size;
69 Цикл с условием — while (SizeToWrite > BufferSize)
70   Вызывает Source->read(Buffer, BufferSize)
71   Вызывает Archive->Serialize(const_cast<char*>(Buffer), BufferSize)
72   Обновляет SizeToWrite операцией -= с BufferSize
74 Вызывает Source->read(Buffer, SizeToWrite)
75 Вызывает Archive->Serialize(const_cast<char*>(Buffer), SizeToWrite)
76 Возвращает Size
```

<a id="sym-88396"></a>

## FArchiveMemoryStream::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/ArchiveMemoryStream.cpp, строка 79 · function

```
std::uint64_t FArchiveMemoryStream::size()
```

AST · строки 79–86

```
81 Объявляет — const int64 TotalSize = Archive->GetArchiveState().TotalSize();
82 Вызывает ensure(TotalSize >= 0)
83 Объявляет — const int64 StreamSize = TotalSize - Origin;
84 Вызывает ensure(StreamSize >= 0)
85 Возвращает static_cast<std::uint64_t>(StreamSize)
```

<a id="sym-88397"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/RigLogicLib.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogRigLogicLib)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-88398"></a>

## FRigLogicLib::StartupModule

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/RigLogicLib.cpp, строка 14 · function

```
void FRigLogicLib::StartupModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-88399"></a>

## FRigLogicLib::ShutdownModule

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/RigLogicLib.cpp, строка 18 · function

```
void FRigLogicLib::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-88400"></a>

## dna::BaseImpl::BaseImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/BaseImpl.h, строка 13 · function

```
dna::BaseImpl::BaseImpl(MemoryResource * memRes_)
```

AST · строки 13–16

```
13 Инициализирует — : memRes{memRes_}, dna{UnknownLayerPolicy::Preserve, UpgradeFormatPolicy::Allowed, memRes}
15 Пустое тело функции.
```

<a id="sym-88401"></a>

## dna::BaseImpl::BaseImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/BaseImpl.h, строка 18 · function

```
dna::BaseImpl::BaseImpl(UnknownLayerPolicy unknownPolicy,UpgradeFormatPolicy upgradePolicy,MemoryResource * memRes_)
```

AST · строки 18–21

```
18 Инициализирует — : memRes{memRes_}, dna{unknownPolicy, upgradePolicy, memRes}
20 Пустое тело функции.
```

<a id="sym-88402"></a>

## dna::BaseImpl::~BaseImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/BaseImpl.h, строка 23 · prototype

```
dna::BaseImpl::~BaseImpl()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88403"></a>

## dna::BaseImpl::BaseImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/BaseImpl.h, строка 25 · prototype

```
dna::BaseImpl::BaseImpl(const BaseImpl &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-88404"></a>

## dna::BaseImpl::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/BaseImpl.h, строка 26 · prototype

```
BaseImpl & dna::BaseImpl::operator =(const BaseImpl &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-88405"></a>

## dna::BaseImpl::BaseImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/BaseImpl.h, строка 28 · prototype

```
dna::BaseImpl::BaseImpl(BaseImpl && rhs)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-88406"></a>

## dna::BaseImpl::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/BaseImpl.h, строка 29 · prototype

```
BaseImpl & dna::BaseImpl::operator =(BaseImpl &&)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-88407"></a>

## dna::BaseImpl::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/BaseImpl.h, строка 32 · function

```
MemoryResource * dna::BaseImpl::getMemoryResource()
```

AST · строки 32–34

```
33 Возвращает memRes
```

<a id="sym-88408"></a>

## dna::BaseImpl::rawCopyInto

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/BaseImpl.h, строка 36 · function

```
void dna::BaseImpl::rawCopyInto(DNA & destination,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes_)
```

Передаёт управление copy с аргументами dna, destination, layer, policy, memRes_. Сам вызов записан как отдельная инструкция.

AST · строки 36–38

```
37 Вызывает copy(dna, destination, layer, policy, memRes_)
```

<a id="sym-88409"></a>

## tdm::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 40 · function

```
void tdm::load(Archive & archive,tdm::rot_seq & value)
```

AST · строки 40–45

```
41 Вызывает archive.label("value")
42 Объявляет — std::uint32_t tmp = {};
43 Вызывает archive(tmp)
44 Записывает в value значение static_cast<tdm::rot_seq>(tmp)
```

<a id="sym-88410"></a>

## tdm::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 48 · function

```
void tdm::save(Archive & archive,tdm::rot_seq & value)
```

AST · строки 48–51

```
49 Вызывает archive.label("value")
50 Вызывает archive(static_cast<std::uint32_t>(value))
```

<a id="sym-88411"></a>

## tdm::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 59 · function

```
void tdm::load(Archive & archive,tdm::rot_sign & value)
```

AST · строки 59–73

```
60 Объявляет — std::uint32_t tmp = {};
62 Вызывает archive.label("x")
63 Вызывает archive(tmp)
64 Записывает в value.x значение static_cast<tdm::rot_dir>(tmp)
66 Вызывает archive.label("y")
67 Вызывает archive(tmp)
68 Записывает в value.y значение static_cast<tdm::rot_dir>(tmp)
70 Вызывает archive.label("z")
71 Вызывает archive(tmp)
72 Записывает в value.z значение static_cast<tdm::rot_dir>(tmp)
```

<a id="sym-88412"></a>

## tdm::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 76 · function

```
void tdm::save(Archive & archive,tdm::rot_sign & value)
```

AST · строки 76–85

```
77 Вызывает archive.label("x")
78 Вызывает archive(static_cast<std::uint32_t>(value.x))
80 Вызывает archive.label("y")
81 Вызывает archive(static_cast<std::uint32_t>(value.y))
83 Вызывает archive.label("z")
84 Вызывает archive(static_cast<std::uint32_t>(value.z))
```

<a id="sym-88413"></a>

## dna::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 94 · function

```
void dna::load(Archive & archive,FaceWindingOrder & value)
```

AST · строки 94–99

```
95 Вызывает archive.label("value")
96 Объявляет — std::uint8_t tmp = {};
97 Вызывает archive(tmp)
98 Записывает в value значение static_cast<FaceWindingOrder>(tmp)
```

<a id="sym-88414"></a>

## dna::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 102 · function

```
void dna::save(Archive & archive,FaceWindingOrder & value)
```

AST · строки 102–105

```
103 Вызывает archive.label("value")
104 Вызывает archive(static_cast<std::uint8_t>(value))
```

<a id="sym-88415"></a>

## dna::Dispatcher::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 114 · function

```
void dna::Dispatcher::operator ()(Archive & archive,TSerializable & object,TVersion,bool transparent)
```

AST · строки 114–125

```
119 Объявляет — auto versionedObject = terse::versioned(object, terse::Version<Fallback>{});
120 Если (transparent)
121   Вызывает archive(terse::transparent(versionedObject))
122 Иначе
123   Вызывает archive(versionedObject)
```

<a id="sym-88416"></a>

## dna::Dispatcher::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 133 · function

```
void dna::Dispatcher::operator ()(Archive & archive,TSerializable & object,TVersion version,bool transparent)
```

AST · строки 133–144

```
134 Если (version == Expected)
135   Объявляет — auto versionedObject = terse::versioned(object, terse::Version<Expected>{});
136   Если (transparent)
137     Вызывает archive(terse::transparent(versionedObject))
138   Иначе
139     Вызывает archive(versionedObject)
141 Иначе
142   Вызывает Super::operator()(archive, object, version, transparent)
```

<a id="sym-88417"></a>

## dna::sid4

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 147 · function

```
std::uint32_t dna::sid4(const char * name)
```

AST · строки 147–150

```
148 Возвращает ((static_cast<std::uint32_t>(name[0]) << 24u) + (static_cast<std::uint32_t>(name[1]) << 16u) + (static_cast<std::uint32_t>(name[2]) << 8u) + (static_cast<std::uint32_t>(name[3]) << 0u))
```

<a id="sym-88418"></a>

## dna::rev

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 152 · function

```
std::uint32_t dna::rev(std::uint16_t generation,std::uint16_t version)
```

AST · строки 152–154

```
153 Возвращает (static_cast<std::uint32_t>(generation) << 16u) + static_cast<std::uint32_t>(version)
```

<a id="sym-88419"></a>

## dna::high16

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 156 · function

```
std::uint16_t dna::high16(std::uint32_t packed)
```

AST · строки 156–158

```
157 Возвращает static_cast<std::uint16_t>(packed >> 16u)
```

<a id="sym-88420"></a>

## dna::low16

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 160 · function

```
std::uint16_t dna::low16(std::uint32_t packed)
```

AST · строки 160–162

```
161 Возвращает static_cast<std::uint16_t>(packed & 0x0000FFFFu)
```

<a id="sym-88421"></a>

## dna::Version::Version

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 207 · function

```
dna::Version::Version(FileVersion fileVersion)
```

AST · строки 207–210

```
207 Инициализирует — : generation{high16(static_cast<std::uint32_t>(fileVersion))}, version{low16(static_cast<std::uint32_t>(fileVersion))}
209 Пустое тело функции.
```

<a id="sym-88422"></a>

## dna::Version::operator FileVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 212 · function

```
dna::Version::operator FileVersion() const
```

Границы Ctags · строки 212–214

```
213 Возвращает static_cast<FileVersion>(rev(generation, version))
```

<a id="sym-88423"></a>

## dna::Version::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 217 · function

```
void dna::Version::serialize(Archive & archive)
```

AST · строки 217–222

```
218 Вызывает archive.label("generation")
219 Вызывает archive(generation)
220 Вызывает archive.label("version")
221 Вызывает archive(version)
```

<a id="sym-88424"></a>

## dna::Version::matches

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 224 · function

```
bool dna::Version::matches(FileVersion fileVersion) const
```

AST · строки 224–227

```
225 Объявляет — const Version expected{fileVersion};
226 Возвращает (generation == expected.generation) && (version == expected.version)
```

<a id="sym-88425"></a>

## dna::Version::supported

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 229 · function

```
bool dna::Version::supported() const
```

AST · строки 229–231

```
230 Возвращает (generation == Version{FileVersion::latest}.generation)
```

<a id="sym-88426"></a>

## dna::ExpectedValue::ExpectedValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 239 · function

```
dna::ExpectedValue::ExpectedValue(const T & value)
```

AST · строки 239–242

```
239 Инициализирует — : expected{value}, got{}
241 Пустое тело функции.
```

<a id="sym-88427"></a>

## dna::ExpectedValue::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 245 · function

```
void dna::ExpectedValue::load(Archive & archive)
```

AST · строки 245–248

```
246 Вызывает archive.label("value")
247 Вызывает archive(got)
```

<a id="sym-88428"></a>

## dna::ExpectedValue::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 251 · function

```
void dna::ExpectedValue::save(Archive & archive)
```

AST · строки 251–255

```
252 Вызывает archive.label("value")
253 Вызывает archive(expected)
254 Записывает в got значение expected
```

<a id="sym-88429"></a>

## dna::ExpectedValue::matches

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 257 · function

```
bool dna::ExpectedValue::matches() const
```

AST · строки 257–259

```
258 Возвращает (expected == got)
```

<a id="sym-88430"></a>

## dna::Signature::Signature

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 268 · function

```
dna::Signature::Signature(SignatureValueType bytes)
```

AST · строки 268–270

```
268 Инициализирует — : value{bytes}
269 Пустое тело функции.
```

<a id="sym-88431"></a>

## dna::Signature::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 273 · function

```
void dna::Signature::serialize(Archive & archive)
```

AST · строки 273–276

```
274 Вызывает archive.label("data")
275 Вызывает archive(value)
```

<a id="sym-88432"></a>

## dna::Signature::matches

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 278 · function

```
bool dna::Signature::matches() const
```

Возвращает результат value.matches без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–280

```
279 Возвращает value.matches()
```

<a id="sym-88433"></a>

## dna::SectionLookupTable::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 294 · function

```
void dna::SectionLookupTable::serialize(Archive & archive)
```

AST · строки 294–311

```
295 Вызывает archive.label("descriptor")
296 Вызывает archive(descriptor)
297 Вызывает archive.label("definition")
298 Вызывает archive(definition)
299 Вызывает archive.label("behavior")
300 Вызывает archive(behavior)
301 Вызывает archive.label("controls")
302 Вызывает archive(controls)
303 Вызывает archive.label("joints")
304 Вызывает archive(joints)
305 Вызывает archive.label("blendShapeChannels")
306 Вызывает archive(blendShapeChannels)
307 Вызывает archive.label("animatedMaps")
308 Вызывает archive(animatedMaps)
309 Вызывает archive.label("geometry")
310 Вызывает archive(geometry)
```

<a id="sym-88434"></a>

## dna::Index::label

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 321 · function

```
std::array<char,Length> dna::Index::label()
```

AST · строки 321–329

```
322 Объявляет — std::array<char, Length> output;
323 Вызывает std::memcpy(output.data(), &id, sizeof(id))
324 Вызывает std::reverse(output.begin(), extd::advanced(output.begin(), sizeof(id)))
325 Объявляет — const std::uint32_t major = version >> 16u;
326 Объявляет — const std::uint32_t minor = version & 0x0000FFFFu;
327 Вызывает std::snprintf(output.data() + sizeof(id), output.size() - sizeof(id), "%u.%u", major, minor)
328 Возвращает output
```

<a id="sym-88435"></a>

## dna::Index::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 332 · function

```
void dna::Index::serialize(Archive & archive)
```

AST · строки 332–341

```
333 Вызывает archive.label("id")
334 Вызывает archive(id)
335 Вызывает archive.label("version")
336 Вызывает archive(version)
337 Вызывает archive.label("offset")
338 Вызывает archive(offset)
339 Вызывает archive.label("size")
340 Вызывает archive(size)
```

<a id="sym-88436"></a>

## dna::IndexTable::IndexTable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 347 · function

```
dna::IndexTable::IndexTable(MemoryResource * memRes)
```

AST · строки 347–349

```
347 Инициализирует — : entries{memRes}
348 Пустое тело функции.
```

<a id="sym-88437"></a>

## dna::IndexTable::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 351 · function

```
Index * dna::IndexTable::get(std::uint32_t id,std::uint32_t version)
```

AST · строки 351–358

```
352 Перебор — for (auto& index : entries)
353   Если ((index.id == id) && (index.version == version))
354     Возвращает &index
357 Возвращает nullptr
```

<a id="sym-88438"></a>

## dna::IndexTable::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 360 · function

```
const Index * dna::IndexTable::get(std::uint32_t id,std::uint32_t version) const
```

AST · строки 360–362

```
361 Возвращает const_cast<IndexTable*>(this)->get(id, version)
```

<a id="sym-88439"></a>

## dna::IndexTable::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 364 · function

```
Index * dna::IndexTable::create(std::uint32_t id,std::uint32_t version)
```

AST · строки 364–368

```
365 Вызывает assert(get(id, version) == nullptr)
366 Вызывает entries.push_back({id, version, {}, {}})
367 Возвращает &entries.back()
```

<a id="sym-88440"></a>

## dna::IndexTable::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 370 · function

```
void dna::IndexTable::destroy(std::uint32_t id,std::uint32_t version)
```

AST · строки 370–376

```
371 Вызывает entries.erase( std::remove_if(entries.begin(), entries.end(), [id, version](const Index& index) { return (index.id == id) && (index.version == version); }), entries.end())
```

<a id="sym-88441"></a>

## dna::IndexTable::destroy::__anon209ce6ef0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 374 · function

```
dna::IndexTable::destroy::__anon209ce6ef0102(const Index& index)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [id, version]
374 Возвращает (index.id == id) && (index.version == version)
```

<a id="sym-88442"></a>

## dna::IndexTable::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 379 · function

```
void dna::IndexTable::serialize(Archive & archive)
```

AST · строки 379–382

```
380 Вызывает archive.label("entries")
381 Вызывает archive(entries)
```

<a id="sym-88443"></a>

## dna::UnknownLayer::UnknownLayer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 390 · function

```
dna::UnknownLayer::UnknownLayer(std::uint32_t id_,std::uint32_t version_,MemoryResource * memRes)
```

AST · строки 390–394

```
390 Инициализирует — : id{id_}, version{version_}, data{memRes}
393 Пустое тело функции.
```

<a id="sym-88444"></a>

## dna::UnknownLayer::layerId

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 396 · function

```
std::uint32_t dna::UnknownLayer::layerId()
```

AST · строки 396–398

```
397 Возвращает id
```

<a id="sym-88445"></a>

## dna::UnknownLayer::layerVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 400 · function

```
std::uint32_t dna::UnknownLayer::layerVersion()
```

AST · строки 400–402

```
401 Возвращает version
```

<a id="sym-88446"></a>

## dna::UnknownLayer::layerSupported

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 404 · function

```
bool dna::UnknownLayer::layerSupported(FileVersion)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 404–406

```
405 Возвращает true
```

<a id="sym-88447"></a>

## dna::UnknownLayer::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 409 · function

```
void dna::UnknownLayer::serialize(Archive & archive)
```

AST · строки 409–426

```
412 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
413 Объявляет — auto index = static_cast<Index*>(context->data);
415 Объявляет — const auto layerName = index->label();
416 Вызывает archive.label(layerName.data())
418 Вызывает archive(terse::proxy(index->offset))
419 Объявляет — terse::Anchor<std::uint32_t> base;
420 Вызывает archive(base)
423 Вызывает data.setSize(archive.boundSize(static_cast<std::size_t>(index->size.value)))
424 Вызывает archive(data)
425 Вызывает archive(terse::proxy(index->size, base))
```

<a id="sym-88448"></a>

## dna::Layer::Layer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 433 · function

```
dna::Layer::Layer(Args &&...args)
```

AST · строки 433–435

```
433 Инициализирует — : TData{std::forward<Args>(args)...}
434 Пустое тело функции.
```

<a id="sym-88449"></a>

## dna::Layer::layerId

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 437 · function

```
std::uint32_t dna::Layer::layerId()
```

AST · строки 437–439

```
438 Возвращает Id
```

<a id="sym-88450"></a>

## dna::Layer::layerVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 441 · function

```
std::uint32_t dna::Layer::layerVersion()
```

AST · строки 441–443

```
442 Возвращает Version
```

<a id="sym-88451"></a>

## dna::Layer::layerSupported

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 445 · function

```
bool dna::Layer::layerSupported(FileVersion inVersion)
```

AST · строки 445–447

```
446 Возвращает (inVersion >= AvailableFromFileVersion)
```

<a id="sym-88452"></a>

## dna::Layer::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 450 · function

```
void dna::Layer::serialize(Archive & archive)
```

AST · строки 450–464

```
453 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
454 Объявляет — auto index = static_cast<Index*>(context->data);
456 Объявляет — const auto layerName = index->label();
457 Вызывает archive.label(layerName.data())
459 Вызывает archive(terse::proxy(index->offset))
460 Объявляет — terse::Anchor<std::uint32_t> base;
461 Вызывает archive(base)
462 Вызывает Dispatch()(archive, static_cast<TData&>(*this), context->version, false)
463 Вызывает archive(terse::proxy(index->size, base))
```

<a id="sym-88453"></a>

## dna::LayerContainer::LayerContainer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 476 · function

```
dna::LayerContainer::LayerContainer(UnknownLayerPolicy unknownPolicy_,UpgradeFormatPolicy upgradePolicy_,MemoryResource * memRes)
```

AST · строки 476–480

```
476 Инициализирует — : unknownPolicy{unknownPolicy_}, upgradePolicy{upgradePolicy_}, unknownLayers{memRes}
479 Пустое тело функции.
```

<a id="sym-88454"></a>

## dna::LayerContainer::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 483 · function

```
void dna::LayerContainer::serialize(TArchive & archive)
```

AST · строки 483–505

```
484 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
485 Объявляет — auto index = static_cast<Index*>(context->data);
487 Перебор — for (auto& layer : unknownLayers)
488   Если ((index->id == layer.layerId()) && (index->version == layer.layerVersion()))
489     Вызывает archive(terse::transparent(layer))
490     Завершает вызов без значения
497 Если (unknownPolicy == UnknownLayerPolicy::Preserve)
498   Объявляет — auto memRes = unknownLayers.get_allocator().getMemoryResource();
499   Вызывает unknownLayers.push_back(UnknownLayer{index->id, index->version, memRes})
500   Вызывает archive(terse::transparent(unknownLayers.back()))
501 Иначе
503   Записывает в context->data значение nullptr
```

<a id="sym-88455"></a>

## dna::LayerContainer::updateIndexTable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 507 · function

```
void dna::LayerContainer::updateIndexTable(IndexTable &,FileVersion)
```

AST · строки 507–509

```
507 Пустое тело функции.
```

<a id="sym-88456"></a>

## dna::LayerContainer::LayerContainer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 518 · function

```
dna::LayerContainer::LayerContainer(UnknownLayerPolicy unknownPolicy_,UpgradeFormatPolicy upgradePolicy_,MemoryResource * memRes,TLayer * layer_,TRest * ...rest)
```

AST · строки 518–525

```
522 Инициализирует — : Super{unknownPolicy_, upgradePolicy_, memRes, std::forward<TRest*>(rest)...}, layer{layer_}
524 Пустое тело функции.
```

<a id="sym-88457"></a>

## dna::LayerContainer::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 528 · function

```
void dna::LayerContainer::serialize(TArchive & archive)
```

AST · строки 528–536

```
529 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
530 Объявляет — auto index = static_cast<Index*>(context->data);
531 Если ((index->id == layer->layerId()) && (index->version == layer->layerVersion()))
532   Вызывает archive(terse::transparent(*layer))
533 Иначе
534   Вызывает archive(terse::transparent(static_cast<Super&>(*this)))
```

<a id="sym-88458"></a>

## dna::LayerContainer::updateIndexTable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 538 · function

```
void dna::LayerContainer::updateIndexTable(IndexTable & indexTable,FileVersion fileVersion)
```

AST · строки 538–552

```
539 Объявляет — const bool exists = (indexTable.get(layer->layerId(), layer->layerVersion()) != nullptr);
540 Если (layer->layerSupported(fileVersion))
543   Если (!exists && (this->upgradePolicy == UpgradeFormatPolicy::Allowed))
544     Вызывает indexTable.create(layer->layerId(), layer->layerVersion())
546 Иначе
547   Если (exists && (this->unknownPolicy == UnknownLayerPolicy::Ignore))
548     Вызывает indexTable.destroy(layer->layerId(), layer->layerVersion())
551 Вызывает Super::updateIndexTable(indexTable, fileVersion)
```

<a id="sym-88459"></a>

## dna::RawSurjectiveMapping::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 560 · function

```
void dna::RawSurjectiveMapping::serialize(Archive & archive)
```

AST · строки 560–565

```
561 Вызывает archive.label("from")
562 Вызывает archive(this->from)
563 Вызывает archive.label("to")
564 Вызывает archive(this->to)
```

<a id="sym-88460"></a>

## dna::RawCoordinateSystem::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 573 · function

```
bool dna::RawCoordinateSystem::operator ==(const CoordinateSystem & coordinateSystem) const
```

AST · строки 573–577

```
574 Возвращает (static_cast<std::uint16_t>(coordinateSystem.x) == xAxis && static_cast<std::uint16_t>(coordinateSystem.y) == yAxis && static_cast<std::uint16_t>(coordinateSystem.z) == zAxis)
```

<a id="sym-88461"></a>

## dna::RawCoordinateSystem::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 579 · function

```
bool dna::RawCoordinateSystem::operator !=(const CoordinateSystem & coordinateSystem) const
```

AST · строки 579–581

```
580 Возвращает !(*this == coordinateSystem)
```

<a id="sym-88462"></a>

## dna::RawCoordinateSystem::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 584 · function

```
void dna::RawCoordinateSystem::serialize(Archive & archive)
```

AST · строки 584–591

```
585 Вызывает archive.label("xAxis")
586 Вызывает archive(xAxis)
587 Вызывает archive.label("yAxis")
588 Вызывает archive(yAxis)
589 Вызывает archive.label("zAxis")
590 Вызывает archive(zAxis)
```

<a id="sym-88463"></a>

## dna::RawLODMapping::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 598 · function

```
void dna::RawLODMapping::serialize(Archive & archive)
```

AST · строки 598–603

```
599 Вызывает archive.label("lods")
600 Вызывает archive(lods)
601 Вызывает archive.label("indices")
602 Вызывает archive(indices)
```

<a id="sym-88464"></a>

## dna::RawDescriptor::RawDescriptor

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 622 · function

```
dna::RawDescriptor::RawDescriptor(MemoryResource * memRes)
```

AST · строки 622–635

```
622 Инициализирует — : name{memRes}, archetype{}, gender{}, age{}, metadata{memRes}, translationUnit{}, rotationUnit{}, coordinateSystem{}, lodCount{}, maxLOD{}, complexity{memRes}, dbName{memRes}
634 Пустое тело функции.
```

<a id="sym-88465"></a>

## dna::RawDescriptor::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 638 · function

```
void dna::RawDescriptor::serialize(Archive & archive)
```

AST · строки 638–663

```
639 Вызывает archive.label("name")
640 Вызывает archive(name)
641 Вызывает archive.label("archetype")
642 Вызывает archive(archetype)
643 Вызывает archive.label("gender")
644 Вызывает archive(gender)
645 Вызывает archive.label("age")
646 Вызывает archive(age)
647 Вызывает archive.label("metadata")
648 Вызывает archive(metadata)
649 Вызывает archive.label("translationUnit")
650 Вызывает archive(translationUnit)
651 Вызывает archive.label("rotationUnit")
652 Вызывает archive(rotationUnit)
653 Вызывает archive.label("coordinateSystem")
654 Вызывает archive(coordinateSystem)
655 Вызывает archive.label("lodCount")
656 Вызывает archive(lodCount)
657 Вызывает archive.label("maxLOD")
658 Вызывает archive(maxLOD)
659 Вызывает archive.label("complexity")
660 Вызывает archive(complexity)
661 Вызывает archive.label("dbName")
662 Вызывает archive(dbName)
```

<a id="sym-88466"></a>

## dna::RawDescriptorExt::RawDescriptorExt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 671 · function

```
dna::RawDescriptorExt::RawDescriptorExt(MemoryResource * memRes)
```

AST · строки 671–676

```
671 Инициализирует — : rotationSequence{RotationSequence::xyz}, rotationSign{RotationDirection::positive, RotationDirection::positive, RotationDirection::positive}, faceWindingOrder{FaceWindingOrder::ccw}
675 Вызывает UNUSED(memRes)
```

<a id="sym-88467"></a>

## dna::RawDescriptorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 679 · function

```
void dna::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v21>)
```

AST · строки 679–684

```
680 Вызывает archive.label("rotationSequence")
681 Вызывает archive(rotationSequence)
682 Вызывает archive.label("rotationSign")
683 Вызывает archive(rotationSign)
```

<a id="sym-88468"></a>

## dna::RawDescriptorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 687 · function

```
void dna::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v22>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 687–689

```
688 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-88469"></a>

## dna::RawDescriptorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 692 · function

```
void dna::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v23>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 692–694

```
693 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-88470"></a>

## dna::RawDescriptorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 697 · function

```
void dna::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v24>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 697–699

```
698 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-88471"></a>

## dna::RawDescriptorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 702 · function

```
void dna::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v25>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 702–704

```
703 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-88472"></a>

## dna::RawDescriptorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 707 · function

```
void dna::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v26>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 707–709

```
708 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-88473"></a>

## dna::RawDescriptorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 712 · function

```
void dna::RawDescriptorExt::serialize(Archive & archive,terse::Version<FileVersion::v27>)
```

Передаёт управление serialize с аргументами archive, terse::Version<FileVersion::v21>{}. Сам вызов записан как отдельная инструкция.

AST · строки 712–714

```
713 Вызывает serialize(archive, terse::Version<FileVersion::v21>{})
```

<a id="sym-88474"></a>

## dna::RawDescriptorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 717 · function

```
void dna::RawDescriptorExt::serialize(Archive & archive,AnyVersion)
```

AST · строки 717–724

```
718 Вызывает archive.label("rotationSequence")
719 Вызывает archive(rotationSequence)
720 Вызывает archive.label("rotationSign")
721 Вызывает archive(rotationSign)
722 Вызывает archive.label("faceWindingOrder")
723 Вызывает archive(faceWindingOrder)
```

<a id="sym-88475"></a>

## dna::RawVector3Vector::RawVector3Vector

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 732 · function

```
dna::RawVector3Vector::RawVector3Vector(MemoryResource * memRes)
```

AST · строки 732–736

```
732 Инициализирует — : xs{memRes}, ys{memRes}, zs{memRes}
735 Пустое тело функции.
```

<a id="sym-88476"></a>

## dna::RawVector3Vector::RawVector3Vector

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 738 · function

```
dna::RawVector3Vector::RawVector3Vector(std::size_t size_,float initial,MemoryResource * memRes)
```

AST · строки 738–742

```
738 Инициализирует — : xs{size_, initial, memRes}, ys{size_, initial, memRes}, zs{size_, initial, memRes}
741 Пустое тело функции.
```

<a id="sym-88477"></a>

## dna::RawVector3Vector::RawVector3Vector

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 744 · function

```
dna::RawVector3Vector::RawVector3Vector(ConstArrayView<float> xs_,ConstArrayView<float> ys_,ConstArrayView<float> zs_,MemoryResource * memRes)
```

AST · строки 744–748

```
744 Инициализирует — : xs{xs_.begin(), xs_.end(), memRes}, ys{ys_.begin(), ys_.end(), memRes}, zs{zs_.begin(), zs_.end(), memRes}
747 Пустое тело функции.
```

<a id="sym-88478"></a>

## dna::RawVector3Vector::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 751 · function

```
void dna::RawVector3Vector::serialize(Archive & archive)
```

AST · строки 751–758

```
752 Вызывает archive.label("xs")
753 Вызывает archive(xs)
754 Вызывает archive.label("ys")
755 Вызывает archive(ys)
756 Вызывает archive.label("zs")
757 Вызывает archive(zs)
```

<a id="sym-88479"></a>

## dna::RawVector3Vector::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 760 · function

```
std::size_t dna::RawVector3Vector::size() const
```

AST · строки 760–763

```
761 Вызывает assert(xs.size() == ys.size() && ys.size() == zs.size())
762 Возвращает xs.size()
```

<a id="sym-88480"></a>

## dna::RawVector3Vector::reserve

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 765 · function

```
void dna::RawVector3Vector::reserve(std::size_t count)
```

AST · строки 765–769

```
766 Вызывает xs.resize_uninitialized(count)
767 Вызывает ys.resize_uninitialized(count)
768 Вызывает zs.resize_uninitialized(count)
```

<a id="sym-88481"></a>

## dna::RawVector3Vector::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 771 · function

```
void dna::RawVector3Vector::resize(std::size_t count)
```

AST · строки 771–775

```
772 Вызывает xs.resize(count)
773 Вызывает ys.resize(count)
774 Вызывает zs.resize(count)
```

<a id="sym-88482"></a>

## dna::RawVector3Vector::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 777 · function

```
void dna::RawVector3Vector::resize(std::size_t count,float value)
```

AST · строки 777–781

```
778 Вызывает xs.resize(count, value)
779 Вызывает ys.resize(count, value)
780 Вызывает zs.resize(count, value)
```

<a id="sym-88483"></a>

## dna::RawVector3Vector::clear

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 783 · function

```
void dna::RawVector3Vector::clear()
```

AST · строки 783–787

```
784 Вызывает xs.clear()
785 Вызывает ys.clear()
786 Вызывает zs.clear()
```

<a id="sym-88484"></a>

## dna::RawVector3Vector::assign

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 790 · function

```
void dna::RawVector3Vector::assign(Iterator start,Iterator end)
```

AST · строки 790–798

```
791 Вызывает reserve(static_cast<std::size_t>(std::distance(start, end)))
792 Объявляет — std::size_t i{};
793 Цикл — for (auto it = start; it != end; ++it, ++i)
794   Записывает в xs[i] значение it->x
795   Записывает в ys[i] значение it->y
796   Записывает в zs[i] значение it->z
```

<a id="sym-88485"></a>

## dna::RawDefinition::RawDefinition

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 817 · function

```
dna::RawDefinition::RawDefinition(MemoryResource * memRes)
```

AST · строки 817–832

```
817 Инициализирует — : lodJointMapping{memRes}, lodBlendShapeMapping{memRes}, lodAnimatedMapMapping{memRes}, lodMeshMapping{memRes}, guiControlNames{memRes}, rawControlNames{memRes}, jointNames{memRes}, blendShapeChannelNames{memRes}, animatedMapNames{memRes}, meshNames{memRes}, meshBlendShapeChannelMapping{memRes}, jointHierarchy{memRes}, neutralJointTranslations{memRes}, neutralJointRotations{memRes}
831 Пустое тело функции.
```

<a id="sym-88486"></a>

## dna::RawDefinition::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 835 · function

```
void dna::RawDefinition::serialize(Archive & archive)
```

AST · строки 835–864

```
836 Вызывает archive.label("lodJointMapping")
837 Вызывает archive(lodJointMapping)
838 Вызывает archive.label("lodBlendShapeMapping")
839 Вызывает archive(lodBlendShapeMapping)
840 Вызывает archive.label("lodAnimatedMapMapping")
841 Вызывает archive(lodAnimatedMapMapping)
842 Вызывает archive.label("lodMeshMapping")
843 Вызывает archive(lodMeshMapping)
844 Вызывает archive.label("guiControlNames")
845 Вызывает archive(guiControlNames)
846 Вызывает archive.label("rawControlNames")
847 Вызывает archive(rawControlNames)
848 Вызывает archive.label("jointNames")
849 Вызывает archive(jointNames)
850 Вызывает archive.label("blendShapeChannelNames")
851 Вызывает archive(blendShapeChannelNames)
852 Вызывает archive.label("animatedMapNames")
853 Вызывает archive(animatedMapNames)
854 Вызывает archive.label("meshNames")
855 Вызывает archive(meshNames)
856 Вызывает archive.label("meshBlendShapeChannelMapping")
857 Вызывает archive(meshBlendShapeChannelMapping)
858 Вызывает archive.label("jointHierarchy")
859 Вызывает archive(jointHierarchy)
860 Вызывает archive.label("neutralJointTranslations")
861 Вызывает archive(neutralJointTranslations)
862 Вызывает archive.label("neutralJointRotations")
863 Вызывает archive(neutralJointRotations)
```

<a id="sym-88487"></a>

## dna::RawConditionalTable::RawConditionalTable

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 875 · function

```
dna::RawConditionalTable::RawConditionalTable(MemoryResource * memRes)
```

AST · строки 875–882

```
875 Инициализирует — : inputIndices{memRes}, outputIndices{memRes}, fromValues{memRes}, toValues{memRes}, slopeValues{memRes}, cutValues{memRes}
881 Пустое тело функции.
```

<a id="sym-88488"></a>

## dna::RawConditionalTable::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 885 · function

```
void dna::RawConditionalTable::serialize(Archive & archive)
```

AST · строки 885–898

```
886 Вызывает archive.label("inputIndices")
887 Вызывает archive(inputIndices)
888 Вызывает archive.label("outputIndices")
889 Вызывает archive(outputIndices)
890 Вызывает archive.label("fromValues")
891 Вызывает archive(fromValues)
892 Вызывает archive.label("toValues")
893 Вызывает archive(toValues)
894 Вызывает archive.label("slopeValues")
895 Вызывает archive(slopeValues)
896 Вызывает archive.label("cutValues")
897 Вызывает archive(cutValues)
```

<a id="sym-88489"></a>

## dna::RawPSDMatrix::RawPSDMatrix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 906 · function

```
dna::RawPSDMatrix::RawPSDMatrix(MemoryResource * memRes)
```

AST · строки 906–910

```
906 Инициализирует — : rows{memRes}, columns{memRes}, values{memRes}
909 Пустое тело функции.
```

<a id="sym-88490"></a>

## dna::RawPSDMatrix::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 913 · function

```
void dna::RawPSDMatrix::serialize(Archive & archive)
```

AST · строки 913–920

```
914 Вызывает archive.label("rows")
915 Вызывает archive(rows)
916 Вызывает archive.label("columns")
917 Вызывает archive(columns)
918 Вызывает archive.label("values")
919 Вызывает archive(values)
```

<a id="sym-88491"></a>

## dna::RawControls::RawControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 928 · function

```
dna::RawControls::RawControls(MemoryResource * memRes)
```

AST · строки 928–932

```
928 Инициализирует — : psdCount{}, conditionals{memRes}, psds{memRes}
931 Пустое тело функции.
```

<a id="sym-88492"></a>

## dna::RawControls::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 935 · function

```
void dna::RawControls::serialize(Archive & archive)
```

AST · строки 935–942

```
936 Вызывает archive.label("psdCount")
937 Вызывает archive(psdCount)
938 Вызывает archive.label("conditionals")
939 Вызывает archive(conditionals)
940 Вызывает archive.label("psds")
941 Вызывает archive(psds)
```

<a id="sym-88493"></a>

## dna::RawJointGroup::RawJointGroup

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 961 · function

```
dna::RawJointGroup::RawJointGroup(MemoryResource * memRes)
```

AST · строки 961–967

```
961 Инициализирует — : lods{memRes}, inputIndices{memRes}, outputIndices{memRes}, values{memRes}, jointIndices{memRes}
966 Пустое тело функции.
```

<a id="sym-88494"></a>

## dna::RawJointGroup::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 970 · function

```
void dna::RawJointGroup::serialize(Archive & archive)
```

AST · строки 970–981

```
971 Вызывает archive.label("lods")
972 Вызывает archive(lods)
973 Вызывает archive.label("inputIndices")
974 Вызывает archive(inputIndices)
975 Вызывает archive.label("outputIndices")
976 Вызывает archive(outputIndices)
977 Вызывает archive.label("values")
978 Вызывает archive(values)
979 Вызывает archive.label("jointIndices")
980 Вызывает archive(jointIndices)
```

<a id="sym-88495"></a>

## dna::RawJoints::RawJoints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 989 · function

```
dna::RawJoints::RawJoints(MemoryResource * memRes)
```

AST · строки 989–993

```
989 Инициализирует — : rowCount{}, colCount{}, jointGroups{memRes}
992 Пустое тело функции.
```

<a id="sym-88496"></a>

## dna::RawJoints::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 996 · function

```
void dna::RawJoints::serialize(Archive & archive)
```

AST · строки 996–1003

```
997 Вызывает archive.label("rowCount")
998 Вызывает archive(rowCount)
999 Вызывает archive.label("colCount")
1000 Вызывает archive(colCount)
1001 Вызывает archive.label("jointGroups")
1002 Вызывает archive(jointGroups)
```

<a id="sym-88497"></a>

## dna::RawBlendShapeChannels::RawBlendShapeChannels

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1011 · function

```
dna::RawBlendShapeChannels::RawBlendShapeChannels(MemoryResource * memRes)
```

AST · строки 1011–1015

```
1011 Инициализирует — : lods{memRes}, inputIndices{memRes}, outputIndices{memRes}
1014 Пустое тело функции.
```

<a id="sym-88498"></a>

## dna::RawBlendShapeChannels::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1018 · function

```
void dna::RawBlendShapeChannels::serialize(Archive & archive)
```

AST · строки 1018–1025

```
1019 Вызывает archive.label("lods")
1020 Вызывает archive(lods)
1021 Вызывает archive.label("inputIndices")
1022 Вызывает archive(inputIndices)
1023 Вызывает archive.label("outputIndices")
1024 Вызывает archive(outputIndices)
```

<a id="sym-88499"></a>

## dna::RawAnimatedMaps::RawAnimatedMaps

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1032 · function

```
dna::RawAnimatedMaps::RawAnimatedMaps(MemoryResource * memRes)
```

AST · строки 1032–1035

```
1032 Инициализирует — : lods{memRes}, conditionals{memRes}
1034 Пустое тело функции.
```

<a id="sym-88500"></a>

## dna::RawAnimatedMaps::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1038 · function

```
void dna::RawAnimatedMaps::serialize(Archive & archive)
```

AST · строки 1038–1043

```
1039 Вызывает archive.label("lods")
1040 Вызывает archive(lods)
1041 Вызывает archive.label("conditionals")
1042 Вызывает archive(conditionals)
```

<a id="sym-88501"></a>

## dna::RawBehavior::RawBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1052 · function

```
dna::RawBehavior::RawBehavior(MemoryResource * memRes)
```

AST · строки 1052–1057

```
1052 Инициализирует — : controls{memRes}, joints{memRes}, blendShapeChannels{memRes}, animatedMaps{memRes}
1056 Пустое тело функции.
```

<a id="sym-88502"></a>

## dna::RawBehavior::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1060 · function

```
void dna::RawBehavior::serialize(Archive & archive,terse::Version<FileVersion::v21>)
```

AST · строки 1060–1079

```
1061 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1062 Объявляет — auto sections = static_cast<SectionLookupTable*>(context->data);
1064 Вызывает archive(terse::proxy(sections->controls))
1065 Вызывает archive.label("controls")
1066 Вызывает archive(controls)
1068 Вызывает archive(terse::proxy(sections->joints))
1069 Вызывает archive.label("joints")
1070 Вызывает archive(joints)
1072 Вызывает archive(terse::proxy(sections->blendShapeChannels))
1073 Вызывает archive.label("blendShapeChannels")
1074 Вызывает archive(blendShapeChannels)
1076 Вызывает archive(terse::proxy(sections->animatedMaps))
1077 Вызывает archive.label("animatedMaps")
1078 Вызывает archive(animatedMaps)
```

<a id="sym-88503"></a>

## dna::RawBehavior::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1082 · function

```
void dna::RawBehavior::serialize(Archive & archive,AnyVersion)
```

AST · строки 1082–1091

```
1083 Вызывает archive.label("controls")
1084 Вызывает archive(controls)
1085 Вызывает archive.label("joints")
1086 Вызывает archive(joints)
1087 Вызывает archive.label("blendShapeChannels")
1088 Вызывает archive(blendShapeChannels)
1089 Вызывает archive.label("animatedMaps")
1090 Вызывает archive(animatedMaps)
```

<a id="sym-88504"></a>

## dna::RawTextureCoordinateVector::RawTextureCoordinateVector

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1098 · function

```
dna::RawTextureCoordinateVector::RawTextureCoordinateVector(MemoryResource * memRes)
```

AST · строки 1098–1101

```
1098 Инициализирует — : us{memRes}, vs{memRes}
1100 Пустое тело функции.
```

<a id="sym-88505"></a>

## dna::RawTextureCoordinateVector::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1104 · function

```
void dna::RawTextureCoordinateVector::serialize(Archive & archive)
```

AST · строки 1104–1109

```
1105 Вызывает archive.label("us")
1106 Вызывает archive(us)
1107 Вызывает archive.label("vs")
1108 Вызывает archive(vs)
```

<a id="sym-88506"></a>

## dna::RawTextureCoordinateVector::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1111 · function

```
std::size_t dna::RawTextureCoordinateVector::size() const
```

AST · строки 1111–1114

```
1112 Вызывает assert(us.size() == vs.size())
1113 Возвращает us.size()
```

<a id="sym-88507"></a>

## dna::RawTextureCoordinateVector::clear

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1116 · function

```
void dna::RawTextureCoordinateVector::clear()
```

AST · строки 1116–1119

```
1117 Вызывает us.clear()
1118 Вызывает vs.clear()
```

<a id="sym-88508"></a>

## dna::RawVertexLayoutVector::RawVertexLayoutVector

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1127 · function

```
dna::RawVertexLayoutVector::RawVertexLayoutVector(MemoryResource * memRes)
```

AST · строки 1127–1131

```
1127 Инициализирует — : positions{memRes}, textureCoordinates{memRes}, normals{memRes}
1130 Пустое тело функции.
```

<a id="sym-88509"></a>

## dna::RawVertexLayoutVector::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1134 · function

```
void dna::RawVertexLayoutVector::serialize(Archive & archive)
```

AST · строки 1134–1141

```
1135 Вызывает archive.label("positions")
1136 Вызывает archive(positions)
1137 Вызывает archive.label("textureCoordinates")
1138 Вызывает archive(textureCoordinates)
1139 Вызывает archive.label("normals")
1140 Вызывает archive(normals)
```

<a id="sym-88510"></a>

## dna::RawVertexLayoutVector::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1143 · function

```
std::size_t dna::RawVertexLayoutVector::size() const
```

AST · строки 1143–1146

```
1144 Вызывает assert(positions.size() == textureCoordinates.size() && textureCoordinates.size() == normals.size())
1145 Возвращает positions.size()
```

<a id="sym-88511"></a>

## dna::RawVertexLayoutVector::clear

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1148 · function

```
void dna::RawVertexLayoutVector::clear()
```

AST · строки 1148–1152

```
1149 Вызывает positions.clear()
1150 Вызывает textureCoordinates.clear()
1151 Вызывает normals.clear()
```

<a id="sym-88512"></a>

## dna::RawFace::RawFace

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1158 · function

```
dna::RawFace::RawFace(MemoryResource * memRes)
```

AST · строки 1158–1160

```
1158 Инициализирует — : layoutIndices{memRes}
1159 Пустое тело функции.
```

<a id="sym-88513"></a>

## dna::RawFace::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1163 · function

```
void dna::RawFace::serialize(Archive & archive)
```

AST · строки 1163–1166

```
1164 Вызывает archive.label("layoutIndices")
1165 Вызывает archive(layoutIndices)
```

<a id="sym-88514"></a>

## dna::RawVertexSkinWeights::RawVertexSkinWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1173 · function

```
dna::RawVertexSkinWeights::RawVertexSkinWeights(MemoryResource * memRes)
```

AST · строки 1173–1176

```
1173 Инициализирует — : weights{memRes}, jointIndices{memRes}
1175 Пустое тело функции.
```

<a id="sym-88515"></a>

## dna::RawVertexSkinWeights::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1179 · function

```
void dna::RawVertexSkinWeights::serialize(Archive & archive)
```

AST · строки 1179–1184

```
1180 Вызывает archive.label("weights")
1181 Вызывает archive(weights)
1182 Вызывает archive.label("jointIndices")
1183 Вызывает archive(jointIndices)
```

<a id="sym-88516"></a>

## dna::RawBlendShapeTarget::RawBlendShapeTarget

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1192 · function

```
dna::RawBlendShapeTarget::RawBlendShapeTarget(MemoryResource * memRes)
```

AST · строки 1192–1196

```
1192 Инициализирует — : deltas{memRes}, vertexIndices{memRes}, blendShapeChannelIndex{}
1195 Пустое тело функции.
```

<a id="sym-88517"></a>

## dna::RawBlendShapeTarget::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1199 · function

```
void dna::RawBlendShapeTarget::serialize(Archive & archive)
```

AST · строки 1199–1206

```
1200 Вызывает archive.label("deltas")
1201 Вызывает archive(deltas)
1202 Вызывает archive.label("vertexIndices")
1203 Вызывает archive(vertexIndices)
1204 Вызывает archive.label("blendShapeChannelIndex")
1205 Вызывает archive(blendShapeChannelIndex)
```

<a id="sym-88518"></a>

## dna::RawMesh::RawMesh

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1224 · function

```
dna::RawMesh::RawMesh(MemoryResource * memRes)
```

AST · строки 1224–1238

```
1224 Инициализирует — : offset{}, size{}, baseMarker{}, positions{memRes}, textureCoordinates{memRes}, normals{memRes}, layouts{memRes}, faces{memRes}, maximumInfluencePerVertex{}, skinWeights{memRes}, blendShapeTargets{memRes}, offsetMarker{offset}, sizeMarker{size, baseMarker}
1237 Пустое тело функции.
```

<a id="sym-88519"></a>

## dna::RawMesh::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1241 · function

```
void dna::RawMesh::serialize(Archive & archive)
```

AST · строки 1241–1244

```
1242 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1243 Вызывает Dispatch()(archive, *this, context->version, true)
```

<a id="sym-88520"></a>

## dna::RawMesh::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1247 · function

```
void dna::RawMesh::serialize(Archive & archive,terse::Version<FileVersion::v21>)
```

AST · строки 1247–1270

```
1249 Вызывает archive.label("offset")
1250 Вызывает archive(offset)
1252 Вызывает archive.label("positions")
1253 Вызывает archive(positions)
1254 Вызывает archive.label("textureCoordinates")
1255 Вызывает archive(textureCoordinates)
1256 Вызывает archive.label("normals")
1257 Вызывает archive(normals)
1258 Вызывает archive.label("layouts")
1259 Вызывает archive(layouts)
1260 Вызывает archive.label("faces")
1261 Вызывает archive(faces)
1262 Вызывает archive.label("maximumInfluencePerVertex")
1263 Вызывает archive(maximumInfluencePerVertex)
1264 Вызывает archive.label("skinWeights")
1265 Вызывает archive(skinWeights)
1266 Вызывает archive.label("blendShapeTargets")
1267 Вызывает archive(blendShapeTargets)
1269 Вызывает archive(offsetMarker)
```

<a id="sym-88521"></a>

## dna::RawMesh::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1273 · function

```
void dna::RawMesh::serialize(Archive & archive,AnyVersion)
```

AST · строки 1273–1299

```
1276 Вызывает archive.label("size")
1277 Вызывает archive(size)
1278 Вызывает archive(baseMarker)
1280 Вызывает archive.label("positions")
1281 Вызывает archive(positions)
1282 Вызывает archive.label("textureCoordinates")
1283 Вызывает archive(textureCoordinates)
1284 Вызывает archive.label("normals")
1285 Вызывает archive(normals)
1286 Вызывает archive.label("layouts")
1287 Вызывает archive(layouts)
1288 Вызывает archive.label("faces")
1289 Вызывает archive(faces)
1290 Вызывает archive.label("maximumInfluencePerVertex")
1291 Вызывает archive(maximumInfluencePerVertex)
1292 Вызывает archive.label("skinWeights")
1293 Вызывает archive(skinWeights)
1294 Вызывает archive.label("blendShapeTargets")
1295 Вызывает archive(blendShapeTargets)
1298 Вызывает archive(sizeMarker)
```

<a id="sym-88522"></a>

## dna::RawGeometry::RawGeometry

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1305 · function

```
dna::RawGeometry::RawGeometry(MemoryResource * memRes)
```

AST · строки 1305–1307

```
1305 Инициализирует — : meshes{memRes}
1306 Пустое тело функции.
```

<a id="sym-88523"></a>

## dna::RawGeometry::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1310 · function

```
void dna::RawGeometry::serialize(Archive & archive)
```

AST · строки 1310–1313

```
1311 Вызывает archive.label("meshes")
1312 Вызывает archive(meshes)
```

<a id="sym-88524"></a>

## dna::RawActivationFunction::RawActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1320 · function

```
dna::RawActivationFunction::RawActivationFunction(MemoryResource * memRes)
```

AST · строки 1320–1323

```
1320 Инициализирует — : functionId{}, parameters{memRes}
1322 Пустое тело функции.
```

<a id="sym-88525"></a>

## dna::RawActivationFunction::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1326 · function

```
void dna::RawActivationFunction::serialize(Archive & archive)
```

AST · строки 1326–1331

```
1327 Вызывает archive.label("functionId")
1328 Вызывает archive(functionId)
1329 Вызывает archive.label("parameters")
1330 Вызывает archive(parameters)
```

<a id="sym-88526"></a>

## dna::RawNeuralNetworkLayer::RawNeuralNetworkLayer

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1339 · function

```
dna::RawNeuralNetworkLayer::RawNeuralNetworkLayer(MemoryResource * memRes)
```

AST · строки 1339–1343

```
1339 Инициализирует — : biases{memRes}, weights{memRes}, activationFunction{memRes}
1342 Пустое тело функции.
```

<a id="sym-88527"></a>

## dna::RawNeuralNetworkLayer::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1346 · function

```
void dna::RawNeuralNetworkLayer::serialize(Archive & archive)
```

AST · строки 1346–1353

```
1347 Вызывает archive.label("biases")
1348 Вызывает archive(biases)
1349 Вызывает archive.label("weights")
1350 Вызывает archive(weights)
1351 Вызывает archive.label("activationFunction")
1352 Вызывает archive(activationFunction)
```

<a id="sym-88528"></a>

## dna::RawNeuralNetwork::RawNeuralNetwork

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1364 · function

```
dna::RawNeuralNetwork::RawNeuralNetwork(MemoryResource * memRes)
```

AST · строки 1364–1371

```
1364 Инициализирует — : size{}, baseMarker{}, outputIndices{memRes}, inputIndices{memRes}, layers{memRes}, sizeMarker{size, baseMarker}
1370 Пустое тело функции.
```

<a id="sym-88529"></a>

## dna::RawNeuralNetwork::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1374 · function

```
void dna::RawNeuralNetwork::serialize(Archive & archive)
```

AST · строки 1374–1385

```
1375 Вызывает archive.label("size")
1376 Вызывает archive(size)
1377 Вызывает archive(baseMarker)
1378 Вызывает archive.label("outputIndices")
1379 Вызывает archive(outputIndices)
1380 Вызывает archive.label("inputIndices")
1381 Вызывает archive(inputIndices)
1382 Вызывает archive.label("layers")
1383 Вызывает archive(layers)
1384 Вызывает archive(sizeMarker)
```

<a id="sym-88530"></a>

## dna::RawMeshRegionMembership::RawMeshRegionMembership

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1392 · function

```
dna::RawMeshRegionMembership::RawMeshRegionMembership(MemoryResource * memRes)
```

AST · строки 1392–1395

```
1392 Инициализирует — : regionNames{memRes}, indices{memRes}
1394 Пустое тело функции.
```

<a id="sym-88531"></a>

## dna::RawMeshRegionMembership::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1398 · function

```
void dna::RawMeshRegionMembership::serialize(Archive & archive)
```

AST · строки 1398–1403

```
1399 Вызывает archive.label("regionNames")
1400 Вызывает archive(regionNames)
1401 Вызывает archive.label("indices")
1402 Вызывает archive(indices)
```

<a id="sym-88532"></a>

## dna::RawMachineLearnedBehavior::RawMachineLearnedBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1412 · function

```
dna::RawMachineLearnedBehavior::RawMachineLearnedBehavior(MemoryResource * memRes)
```

AST · строки 1412–1417

```
1412 Инициализирует — : mlControlNames{memRes}, lodNeuralNetworkMapping{memRes}, neuralNetworkToMeshRegion{memRes}, neuralNetworks{memRes}
1416 Пустое тело функции.
```

<a id="sym-88533"></a>

## dna::RawMachineLearnedBehavior::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1420 · function

```
void dna::RawMachineLearnedBehavior::serialize(Archive & archive)
```

AST · строки 1420–1429

```
1421 Вызывает archive.label("mlControlNames")
1422 Вызывает archive(mlControlNames)
1423 Вызывает archive.label("lodNeuralNetworkMapping")
1424 Вызывает archive(lodNeuralNetworkMapping)
1425 Вызывает archive.label("neuralNetworkToMeshRegion")
1426 Вызывает archive(neuralNetworkToMeshRegion)
1427 Вызывает archive.label("neuralNetworks")
1428 Вызывает archive(neuralNetworks)
```

<a id="sym-88534"></a>

## dna::RawRBFPose::RawRBFPose

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1436 · function

```
dna::RawRBFPose::RawRBFPose(MemoryResource * memRes)
```

AST · строки 1436–1439

```
1436 Инициализирует — : name{memRes}, scale{1.0f}
1438 Пустое тело функции.
```

<a id="sym-88535"></a>

## dna::RawRBFPose::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1442 · function

```
void dna::RawRBFPose::serialize(Archive & archive)
```

AST · строки 1442–1447

```
1443 Вызывает archive.label("name")
1444 Вызывает archive(name)
1445 Вызывает archive.label("scale")
1446 Вызывает archive(scale)
```

<a id="sym-88536"></a>

## dna::RawRBFPoseExt::RawRBFPoseExt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1455 · function

```
dna::RawRBFPoseExt::RawRBFPoseExt(MemoryResource * memRes)
```

AST · строки 1455–1459

```
1455 Инициализирует — : inputControlIndices{memRes}, outputControlIndices{memRes}, outputControlWeights{memRes}
1458 Пустое тело функции.
```

<a id="sym-88537"></a>

## dna::RawRBFPoseExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1462 · function

```
void dna::RawRBFPoseExt::serialize(Archive & archive)
```

AST · строки 1462–1469

```
1463 Вызывает archive.label("inputControlIndices")
1464 Вызывает archive(inputControlIndices)
1465 Вызывает archive.label("outputControlIndices")
1466 Вызывает archive(outputControlIndices)
1467 Вызывает archive.label("outputControlWeights")
1468 Вызывает archive(outputControlWeights)
```

<a id="sym-88538"></a>

## dna::RawRBFSolver::RawRBFSolver

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1489 · function

```
dna::RawRBFSolver::RawRBFSolver(MemoryResource * memRes)
```

AST · строки 1489–1505

```
1489 Инициализирует — : size{}, baseMarker{}, name{memRes}, rawControlIndices{memRes}, poseIndices{memRes}, rawControlValues{memRes}, radius{}, weightThreshold{}, solverType{}, automaticRadius{}, distanceMethod{}, normalizeMethod{}, functionType{}, twistAxis{}, sizeMarker{size, baseMarker}
1504 Пустое тело функции.
```

<a id="sym-88539"></a>

## dna::RawRBFSolver::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1508 · function

```
void dna::RawRBFSolver::serialize(Archive & archive)
```

AST · строки 1508–1537

```
1509 Вызывает archive.label("size")
1510 Вызывает archive(size)
1511 Вызывает archive(baseMarker)
1512 Вызывает archive.label("name")
1513 Вызывает archive(name)
1514 Вызывает archive.label("rawControlIndices")
1515 Вызывает archive(rawControlIndices)
1516 Вызывает archive.label("poseIndices")
1517 Вызывает archive(poseIndices)
1518 Вызывает archive.label("rawControlValues")
1519 Вызывает archive(rawControlValues)
1520 Вызывает archive.label("radius")
1521 Вызывает archive(radius)
1522 Вызывает archive.label("weightThreshold")
1523 Вызывает archive(weightThreshold)
1524 Вызывает archive.label("solverType")
1525 Вызывает archive(solverType)
1526 Вызывает archive.label("automaticRadius")
1527 Вызывает archive(automaticRadius)
1528 Вызывает archive.label("distanceMethod")
1529 Вызывает archive(distanceMethod)
1530 Вызывает archive.label("normalizeMethod")
1531 Вызывает archive(normalizeMethod)
1532 Вызывает archive.label("functionType")
1533 Вызывает archive(functionType)
1534 Вызывает archive.label("twistAxis")
1535 Вызывает archive(twistAxis)
1536 Вызывает archive(sizeMarker)
```

<a id="sym-88540"></a>

## dna::RawRBFBehavior::RawRBFBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1545 · function

```
dna::RawRBFBehavior::RawRBFBehavior(MemoryResource * memRes)
```

AST · строки 1545–1549

```
1545 Инициализирует — : lodSolverMapping{memRes}, solvers{memRes}, poses{memRes}
1548 Пустое тело функции.
```

<a id="sym-88541"></a>

## dna::RawRBFBehavior::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1552 · function

```
void dna::RawRBFBehavior::serialize(Archive & archive)
```

AST · строки 1552–1559

```
1553 Вызывает archive.label("lodSolverMapping")
1554 Вызывает archive(lodSolverMapping)
1555 Вызывает archive.label("solvers")
1556 Вызывает archive(solvers)
1557 Вызывает archive.label("poses")
1558 Вызывает archive(poses)
```

<a id="sym-88542"></a>

## dna::RawRBFBehaviorExt::RawRBFBehaviorExt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1566 · function

```
dna::RawRBFBehaviorExt::RawRBFBehaviorExt(MemoryResource * memRes)
```

AST · строки 1566–1569

```
1566 Инициализирует — : poseControlNames{memRes}, poses{memRes}
1568 Пустое тело функции.
```

<a id="sym-88543"></a>

## dna::RawRBFBehaviorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1572 · function

```
void dna::RawRBFBehaviorExt::serialize(Archive & archive)
```

AST · строки 1572–1577

```
1573 Вызывает archive.label("poseControlNames")
1574 Вызывает archive(poseControlNames)
1575 Вызывает archive.label("poses")
1576 Вызывает archive(poses)
```

<a id="sym-88544"></a>

## dna::RawJointRepresentation::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1586 · function

```
void dna::RawJointRepresentation::serialize(Archive & archive)
```

AST · строки 1586–1593

```
1587 Вызывает archive.label("translation")
1588 Вызывает archive(translation)
1589 Вызывает archive.label("rotation")
1590 Вызывает archive(rotation)
1591 Вызывает archive.label("scale")
1592 Вызывает archive(scale)
```

<a id="sym-88545"></a>

## dna::RawJointBehaviorMetadata::RawJointBehaviorMetadata

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1599 · function

```
dna::RawJointBehaviorMetadata::RawJointBehaviorMetadata(MemoryResource * memRes)
```

AST · строки 1599–1601

```
1599 Инициализирует — : jointRepresentations{memRes}
1600 Пустое тело функции.
```

<a id="sym-88546"></a>

## dna::RawJointBehaviorMetadata::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1604 · function

```
void dna::RawJointBehaviorMetadata::serialize(Archive & archive)
```

AST · строки 1604–1607

```
1605 Вызывает archive.label("jointRepresentations")
1606 Вызывает archive(jointRepresentations)
```

<a id="sym-88547"></a>

## dna::RawTwist::RawTwist

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1616 · function

```
dna::RawTwist::RawTwist(MemoryResource * memRes)
```

AST · строки 1616–1621

```
1616 Инициализирует — : twistBlendWeights{memRes}, twistOutputJointIndices{memRes}, twistInputControlIndices{memRes}, twistAxis{}
1620 Пустое тело функции.
```

<a id="sym-88548"></a>

## dna::RawTwist::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1624 · function

```
void dna::RawTwist::serialize(Archive & archive)
```

AST · строки 1624–1633

```
1625 Вызывает archive.label("twistBlendWeights")
1626 Вызывает archive(twistBlendWeights)
1627 Вызывает archive.label("twistOutputJointIndices")
1628 Вызывает archive(twistOutputJointIndices)
1629 Вызывает archive.label("twistInputControlIndices")
1630 Вызывает archive(twistInputControlIndices)
1631 Вызывает archive.label("twistAxis")
1632 Вызывает archive(twistAxis)
```

<a id="sym-88549"></a>

## dna::RawSwing::RawSwing

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1642 · function

```
dna::RawSwing::RawSwing(MemoryResource * memRes)
```

AST · строки 1642–1647

```
1642 Инициализирует — : swingBlendWeights{memRes}, swingOutputJointIndices{memRes}, swingInputControlIndices{memRes}, twistAxis{}
1646 Пустое тело функции.
```

<a id="sym-88550"></a>

## dna::RawSwing::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1650 · function

```
void dna::RawSwing::serialize(Archive & archive)
```

AST · строки 1650–1659

```
1651 Вызывает archive.label("swingBlendWeights")
1652 Вызывает archive(swingBlendWeights)
1653 Вызывает archive.label("swingOutputJointIndices")
1654 Вызывает archive(swingOutputJointIndices)
1655 Вызывает archive.label("swingInputControlIndices")
1656 Вызывает archive(swingInputControlIndices)
1657 Вызывает archive.label("twistAxis")
1658 Вызывает archive(twistAxis)
```

<a id="sym-88551"></a>

## dna::RawTwistSwingBehavior::RawTwistSwingBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1666 · function

```
dna::RawTwistSwingBehavior::RawTwistSwingBehavior(MemoryResource * memRes)
```

AST · строки 1666–1669

```
1666 Инициализирует — : twists{memRes}, swings{memRes}
1668 Пустое тело функции.
```

<a id="sym-88552"></a>

## dna::RawTwistSwingBehavior::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1672 · function

```
void dna::RawTwistSwingBehavior::serialize(Archive & archive)
```

AST · строки 1672–1677

```
1673 Вызывает archive.label("twists")
1674 Вызывает archive(twists)
1675 Вызывает archive.label("swings")
1676 Вызывает archive(swings)
```

<a id="sym-88553"></a>

## dna::RawMLOperation::RawMLOperation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1686 · function

```
dna::RawMLOperation::RawMLOperation(MemoryResource * memRes)
```

AST · строки 1686–1691

```
1686 Инициализирует — : parameters{memRes}, mlOperationSetDependencyIndices{memRes}, mlOperationDependencyIndices{memRes}, operationType{}
1690 Пустое тело функции.
```

<a id="sym-88554"></a>

## dna::RawMLOperation::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1694 · function

```
void dna::RawMLOperation::serialize(Archive & archive)
```

AST · строки 1694–1703

```
1695 Вызывает archive.label("parameters")
1696 Вызывает archive(parameters)
1697 Вызывает archive.label("mlOperationSetDependencyIndices")
1698 Вызывает archive(mlOperationSetDependencyIndices)
1699 Вызывает archive.label("mlOperationDependencyIndices")
1700 Вызывает archive(mlOperationDependencyIndices)
1701 Вызывает archive.label("operationType")
1702 Вызывает archive(operationType)
```

<a id="sym-88555"></a>

## dna::RawMachineLearnedBehaviorTypeData::RawMachineLearnedBehaviorTypeData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1710 · function

```
dna::RawMachineLearnedBehaviorTypeData::RawMachineLearnedBehaviorTypeData(MemoryResource * memRes)
```

AST · строки 1710–1713

```
1710 Инициализирует — : lodMLOperationMappings{memRes}, operations{memRes}
1712 Пустое тело функции.
```

<a id="sym-88556"></a>

## dna::RawMachineLearnedBehaviorTypeData::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1716 · function

```
void dna::RawMachineLearnedBehaviorTypeData::serialize(Archive & archive)
```

AST · строки 1716–1721

```
1717 Вызывает archive.label("lodMLOperationMappings")
1718 Вызывает archive(lodMLOperationMappings)
1719 Вызывает archive.label("operations")
1720 Вызывает archive(operations)
```

<a id="sym-88557"></a>

## dna::RawMachineLearnedBehaviorJoints::RawMachineLearnedBehaviorJoints

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1730 · function

```
dna::RawMachineLearnedBehaviorJoints::RawMachineLearnedBehaviorJoints(MemoryResource * memRes)
```

AST · строки 1730–1735

```
1730 Инициализирует — : parameterKeys{memRes}, parameterValues{memRes}, inputIndices{memRes}, outputIndices{memRes}
1734 Пустое тело функции.
```

<a id="sym-88558"></a>

## dna::RawMachineLearnedBehaviorJoints::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1738 · function

```
void dna::RawMachineLearnedBehaviorJoints::serialize(Archive & archive)
```

AST · строки 1738–1747

```
1739 Вызывает archive.label("parameterKeys")
1740 Вызывает archive(parameterKeys)
1741 Вызывает archive.label("parameterValues")
1742 Вызывает archive(parameterValues)
1743 Вызывает archive.label("inputIndices")
1744 Вызывает archive(inputIndices)
1745 Вызывает archive.label("outputIndices")
1746 Вызывает archive(outputIndices)
```

<a id="sym-88559"></a>

## dna::RawMachineLearnedBehaviorExt::RawMachineLearnedBehaviorExt

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1754 · function

```
dna::RawMachineLearnedBehaviorExt::RawMachineLearnedBehaviorExt(MemoryResource * memRes)
```

AST · строки 1754–1757

```
1754 Инициализирует — : mlbTypeData{memRes}, mlbJoints{memRes}
1756 Пустое тело функции.
```

<a id="sym-88560"></a>

## dna::RawMachineLearnedBehaviorExt::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1760 · function

```
void dna::RawMachineLearnedBehaviorExt::serialize(Archive & archive)
```

AST · строки 1760–1765

```
1761 Вызывает archive.label("mlbTypeData")
1762 Вызывает archive(mlbTypeData)
1763 Вызывает archive.label("mlbJoints")
1764 Вызывает archive(mlbJoints)
```

<a id="sym-88561"></a>

## dna::DNA::DNA

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1798 · function

```
dna::DNA::DNA(UnknownLayerPolicy unknownPolicy,UpgradeFormatPolicy upgradePolicy,MemoryResource * memRes_)
```

AST · строки 1798–1826

```
1798 Инициализирует — : memRes{memRes_}, indexTable{memRes_}, descriptor{memRes}, definition{memRes}, behavior{memRes}, geometry{memRes}, machineLearnedBehavior{memRes}, rbfBehavior{memRes}, rbfBehaviorExt{memRes}, jointBehaviorMetadata{memRes}, twistSwingBehavior{memRes}, machineLearnedBehaviorExt{memRes}, descriptorExt{memRes}, layers{unknownPolicy, upgradePolicy, memRes, &descriptor, &definition, &behavior, &geometry, &machineLearnedBehavior, &rbfBehavior, &rbfBehaviorExt, &jointBehaviorMetadata, &twistSwingBehavior, &machineLearnedBehaviorExt, &descriptorExt}
1825 Пустое тело функции.
```

<a id="sym-88562"></a>

## dna::DNA::DNA

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1828 · function

```
dna::DNA::DNA(MemoryResource * memRes_)
```

AST · строки 1828–1830

```
1828 Инициализирует — : DNA{UnknownLayerPolicy::Preserve, UpgradeFormatPolicy::Allowed, memRes_}
1829 Пустое тело функции.
```

<a id="sym-88563"></a>

## dna::DNA::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1833 · function

```
void dna::DNA::serialize(Archive & archive)
```

AST · строки 1833–1848

```
1834 Вызывает archive.label("signature")
1835 Вызывает archive(signature)
1836 Вызывает archive.label("version")
1837 Вызывает archive(version)
1839 Если (!signature.matches())
1840   Завершает вызов без значения
1843 Объявляет — SerializationContext context{version, nullptr};
1844 Объявляет — auto oldUserData = archive.getUserData();
1845 Вызывает archive.setUserData(&context)
1846 Вызывает Dispatch()(archive, *this, version, true)
1847 Вызывает archive.setUserData(oldUserData)
```

<a id="sym-88564"></a>

## dna::DNA::serialize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1851 · function

```
void dna::DNA::serialize(Archive & archive,terse::Version<FileVersion::v21> v21)
```

AST · строки 1851–1877

```
1852 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1854 Объявляет — SectionLookupTable sections;
1855 Записывает в context->data значение &sections
1857 Вызывает archive.label("sections")
1858 Вызывает archive(sections)
1860 Вызывает archive.label("descriptor")
1861 Вызывает archive(terse::proxy(sections.descriptor))
1862 Вызывает archive(terse::versioned(static_cast<RawDescriptor&>(descriptor), v21))
1863 Вызывает archive.label("definition")
1864 Вызывает archive(terse::proxy(sections.definition))
1865 Вызывает archive(terse::versioned(static_cast<RawDefinition&>(definition), v21))
1866 Вызывает archive.label("behavior")
1867 Вызывает archive(terse::proxy(sections.behavior))
1868 Вызывает archive(terse::versioned(static_cast<RawBehavior&>(behavior), v21))
1869 Вызывает archive.label("geometry")
1870 Вызывает archive(terse::proxy(sections.geometry))
1871 Вызывает archive(terse::versioned(static_cast<RawGeometry&>(geometry), v21))
1873 Объявляет — Signature<3> eof{{'A', 'N', 'D'}};
1874 Вызывает archive(eof)
1876 Записывает в context->data значение nullptr
```

<a id="sym-88565"></a>

## dna::DNA::load

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1880 · function

```
IfHigher<AnyVersion,FileVersion::v21> dna::DNA::load(Archive & archive,AnyVersion)
```

AST · строки 1880–1903

```
1881 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1883 Вызывает archive.label("index")
1884 Вызывает archive(indexTable)
1886 Объявляет — std::size_t indexCount = indexTable.entries.size();
1887 Цикл — for (std::size_t i = {}; i < indexCount;)
1888   Объявляет — auto& index = indexTable.entries[i];
1889   Записывает в context->data значение &index
1890   Вызывает archive(terse::transparent(layers))
1892   Если (context->data == nullptr)
1893     Вызывает indexTable.destroy(index.id, index.version)
1894     Операция — --indexCount
1895   Иначе
1896     Операция — ++i
1900 Записывает в context->data значение nullptr
1902 Вызывает postLoadActions()
```

<a id="sym-88566"></a>

## dna::DNA::save

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1906 · function

```
IfHigher<AnyVersion,FileVersion::v21> dna::DNA::save(Archive & archive,AnyVersion)
```

AST · строки 1906–1919

```
1907 Объявляет — auto context = static_cast<SerializationContext*>(archive.getUserData());
1910 Вызывает layers.updateIndexTable(indexTable, context->version)
1912 Вызывает archive.label("index")
1913 Вызывает archive(indexTable)
1915 Перебор — for (auto& index : indexTable.entries)
1916   Записывает в context->data значение &index
1917   Вызывает archive(terse::transparent(layers))
```

<a id="sym-88567"></a>

## dna::DNA::ensureLayerIndexed

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1921 · function

```
void dna::DNA::ensureLayerIndexed(std::uint32_t layerId,std::uint32_t layerVersion)
```

AST · строки 1921–1925

```
1922 Если (indexTable.get(layerId, layerVersion) == nullptr)
1923   Вызывает indexTable.create(layerId, layerVersion)
```

<a id="sym-88568"></a>

## dna::DNA::postLoadActions

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1927 · function

```
void dna::DNA::postLoadActions()
```

AST · строки 1927–1941

```
1928 Если (rbfBehaviorExt.poses.empty() && !rbfBehavior.poses.empty())
1929   Вызывает rbfBehaviorExt.poses.resize(rbfBehavior.poses.size(), RawRBFPoseExt{memRes})
1930   Вызывает rbfBehaviorExt.poseControlNames.resize(rbfBehavior.poses.size())
1931   Объявляет — const auto controlOffset = (definition.rawControlNames.size() + behavior.controls.psdCount + machineLearnedBehavior.mlControlNames.size());
1933   Цикл — for (std::size_t pi = {}; pi < rbfBehaviorExt.poses.size(); ++pi)
1934     Записывает в rbfBehaviorExt.poseControlNames[pi] значение rbfBehavior.poses[pi].name
1935     Вызывает rbfBehaviorExt.poses[pi].outputControlIndices.resize(1ul)
1936     Вызывает rbfBehaviorExt.poses[pi].outputControlWeights.resize(1ul)
1937     Записывает в rbfBehaviorExt.poses[pi].outputControlIndices[0] значение static_cast<std::uint16_t>(controlOffset + pi)
1938     Записывает в rbfBehaviorExt.poses[pi].outputControlWeights[0] значение 1.0f
```

<a id="sym-88569"></a>

## dna::DNA::unloadDefinition

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1943 · function

```
void dna::DNA::unloadDefinition()
```

AST · строки 1943–1945

```
1944 Записывает в static_cast<RawDefinition&>(definition) значение RawDefinition{memRes}
```

<a id="sym-88570"></a>

## dna::DNA::unloadBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1947 · function

```
void dna::DNA::unloadBehavior()
```

AST · строки 1947–1949

```
1948 Записывает в static_cast<RawBehavior&>(behavior) значение RawBehavior{memRes}
```

<a id="sym-88571"></a>

## dna::DNA::unloadGeometry

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1951 · function

```
void dna::DNA::unloadGeometry()
```

AST · строки 1951–1953

```
1952 Записывает в static_cast<RawGeometry&>(geometry) значение RawGeometry{memRes}
```

<a id="sym-88572"></a>

## dna::DNA::unloadMachineLearnedBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1955 · function

```
void dna::DNA::unloadMachineLearnedBehavior()
```

AST · строки 1955–1958

```
1956 Записывает в static_cast<RawMachineLearnedBehavior&>(machineLearnedBehavior) значение RawMachineLearnedBehavior{memRes}
1957 Записывает в static_cast<RawMachineLearnedBehaviorExt&>(machineLearnedBehaviorExt) значение RawMachineLearnedBehaviorExt{memRes}
```

<a id="sym-88573"></a>

## dna::DNA::unloadRBFBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1960 · function

```
void dna::DNA::unloadRBFBehavior()
```

AST · строки 1960–1963

```
1961 Записывает в static_cast<RawRBFBehavior&>(rbfBehavior) значение RawRBFBehavior{memRes}
1962 Записывает в static_cast<RawRBFBehaviorExt&>(rbfBehaviorExt) значение RawRBFBehaviorExt{memRes}
```

<a id="sym-88574"></a>

## dna::DNA::unloadJointBehaviorMetadata

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1965 · function

```
void dna::DNA::unloadJointBehaviorMetadata()
```

AST · строки 1965–1967

```
1966 Записывает в static_cast<RawJointBehaviorMetadata&>(jointBehaviorMetadata) значение RawJointBehaviorMetadata{memRes}
```

<a id="sym-88575"></a>

## dna::DNA::unloadTwistSwingBehavior

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DNA.h, строка 1969 · function

```
void dna::DNA::unloadTwistSwingBehavior()
```

AST · строки 1969–1971

```
1970 Записывает в static_cast<RawTwistSwingBehavior&>(twistSwingBehavior) значение RawTwistSwingBehavior{memRes}
```

<a id="sym-88576"></a>

## dna::computeDataLayerBitmask

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DataLayerBitmask.h, строка 22 · function

```
DataLayerBitmask dna::computeDataLayerBitmask(DataLayer layer)
```

AST · строки 22–70

```
23 Объявляет — DataLayerBitmask result = DataLayerBitmask::Descriptor;
24 Если (layer == DataLayer::All)
25   Обновляет result операцией |= с DataLayerBitmask::Definition
26   Обновляет result операцией |= с DataLayerBitmask::Behavior
27   Обновляет result операцией |= с DataLayerBitmask::GeometryBlendShapesOnly
28   Обновляет result операцией |= с DataLayerBitmask::GeometryRest
29   Обновляет result операцией |= с DataLayerBitmask::MachineLearnedBehavior
30   Обновляет result операцией |= с DataLayerBitmask::RBFBehavior
31   Обновляет result операцией |= с DataLayerBitmask::JointBehaviorMetadata
32   Обновляет result операцией |= с DataLayerBitmask::TwistSwingBehavior
33   Возвращает result
36 Если (contains(layer, DataLayer::Definition))
37   Обновляет result операцией |= с DataLayerBitmask::Definition
40 Если (contains(layer, DataLayer::Behavior))
41   Обновляет result операцией |= с DataLayerBitmask::Behavior
44 Если (contains(layer, DataLayer::Geometry))
45   Обновляет result операцией |= с DataLayerBitmask::GeometryBlendShapesOnly
46   Обновляет result операцией |= с DataLayerBitmask::GeometryRest
49 Если (contains(layer, DataLayer::GeometryWithoutBlendShapes))
50   Обновляет result операцией |= с DataLayerBitmask::GeometryRest
53 Если (contains(layer, DataLayer::MachineLearnedBehavior))
54   Обновляет result операцией |= с DataLayerBitmask::MachineLearnedBehavior
57 Если (contains(layer, DataLayer::RBFBehavior))
58   Обновляет result операцией |= с DataLayerBitmask::RBFBehavior
61 Если (contains(layer, DataLayer::JointBehaviorMetadata))
62   Обновляет result операцией |= с DataLayerBitmask::JointBehaviorMetadata
65 Если (contains(layer, DataLayer::TwistSwingBehavior))
66   Обновляет result операцией |= с DataLayerBitmask::TwistSwingBehavior
69 Возвращает result
```

<a id="sym-88577"></a>

## dna::DenormalizedData::DenormalizedData

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 37 · function

```
dna::DenormalizedData::DenormalizedData(MemoryResource * memRes)
```

AST · строки 37–47

```
37 Инициализирует — : jointVariableAttributeIndices{memRes}, meshBlendShapeMappingIndices{memRes}, rbfPoseJointOutputIndices{memRes}, rbfPoseJointOutputValues{memRes}, rbfBlendShapeChannelOutputIndices{memRes}, rbfAnimatedMapOutputIndices{memRes}, mlOperationParameters{memRes}, mlDependencyOperationSetIndices{memRes}, mlDependencyOperationIndices{memRes}
46 Пустое тело функции.
```

<a id="sym-88578"></a>

## dna::DenormalizedData::populate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 50 · function

```
void dna::DenormalizedData::populate(const Reader * source)
```

AST · строки 50–60

```
51 Вызывает populateJointVariableAttributeIndices(source)
52 Вызывает populateMeshBlendShapeMappingIndices(source)
53 Вызывает populateRBFPoseJointOutputIndices(source)
54 Вызывает populateRBFPoseJointOutputValues(source)
55 Вызывает populateRBFBlendShapeOutputIndices(source)
56 Вызывает populateRBFAnimatedMapOutputIndices(source)
57 Вызывает populateMLOperationParameters(source)
58 Вызывает populateMLDependencyOperationSetIndices(source)
59 Вызывает populateMLDependencyOperationIndices(source)
```

<a id="sym-88579"></a>

## dna::DenormalizedData::populateJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 62 · function

```
void dna::DenormalizedData::populateJointVariableAttributeIndices(const Reader * source)
```

AST · строки 62–173

```
64 Объявляет — const auto lodCount = source->getLODCount();
65 Вызывает jointVariableAttributeIndices.setLODCount(lodCount)
66 Объявляет — auto memRes = rbfPoseJointOutputIndices.get_allocator().getMemoryResource();
67 Объявляет — UnorderedSet<std::uint16_t> twswAttributeIndicesSet{memRes};
69 Цикл — for (std::uint16_t i = {}; i < source->getTwistCount(); ++i)
70   Объявляет — auto jointIndices = source->getTwistOutputJointIndices(i);
71   Перебор — for (const auto jointIndex : jointIndices)
72     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 3u))
73     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 4u))
74     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 5u))
77 Цикл — for (std::uint16_t i = {}; i < source->getSwingCount(); ++i)
78   Объявляет — auto jointIndices = source->getSwingOutputJointIndices(i);
79   Перебор — for (const auto jointIndex : jointIndices)
80     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 3u))
81     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 4u))
82     Вызывает twswAttributeIndicesSet.emplace(static_cast<std::uint16_t>(jointIndex * 9u + 5u))
86 Объявляет — Vector<UnorderedSet<std::uint16_t>> mlAttributeIndicesSet{memRes};
87 Вызывает mlAttributeIndicesSet.resize(lodCount)
89 Объявляет — auto isJointInLOD = [source](std::uint16_t jointIndex, std::uint16_t lod) { const auto jointsInLOD = source->getJointIndicesForLOD(lod); return std::find(jointsInLOD.begin(), jointsInLOD.end(), jointIndex) != jointsInLOD.end(); };
94 Объявляет — auto getNumMLAttributesPerJoint = [source]() { const auto paramKeys = source->getMLJointsParameterKeys(); const auto paramValues = source->getMLJointsParameterValues(); std::uint32_t numMLAttributesPerJoint = 0u; for (std::size_t i = {}; i < paramKeys.size(); ++i) { if (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointTranslationType)) { const auto translationType = static_cast<TranslationRepresentation>(paramValues[i]); if (translationType == TranslationRepresentation::Vector) { numMLAttributesPerJoint += 3u; } } if (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointRotationType)) { const auto rotationType = static_cast<RotationRepresentation>(paramValues[i]); if (rotationType == RotationRepresentation::EulerAngles) { numMLAttributesPerJoint += 3u; } else if (rotationType == RotationRepresentation::Quaternion) { numMLAttributesPerJoint += 4u; } } if (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointScaleType)) { const auto scaleType = static_cast<ScaleRepresentation>(paramValues[i]); if (scaleType == ScaleRepresentation::Vector) { numMLAttributesPerJoint += 3u; } } } return static_cast<std::uint16_t>(numMLAttributesPerJoint); };
123 Объявляет — const auto numAttributesPerJoint = 9u;
124 Объявляет — const auto numMLAttributesPerJoint = getNumMLAttributesPerJoint();
125 Объявляет — const auto delta = static_cast<std::int32_t>(numAttributesPerJoint) - static_cast<std::int32_t>(numMLAttributesPerJoint);
126 Объявляет — const auto mlJointsOutputIndices = source->getMLJointsOutputIndices();
127 Цикл — for (std::uint16_t i = 0; i < mlJointsOutputIndices.size(); ++i)
128   Объявляет — const auto outputAttrIndex = mlJointsOutputIndices[i];
130   Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputAttrIndex / numMLAttributesPerJoint);
131   Объявляет — const auto newAttrBase = static_cast<std::uint16_t>(jointIndex * numAttributesPerJoint);
132   Объявляет — const auto relAttrIndex = static_cast<std::uint16_t>(outputAttrIndex % numMLAttributesPerJoint);
134   Если (relAttrIndex == 6u)
135     Переходит к следующей итерации — continue;
137   Объявляет — const auto newRelAttrIndex = (relAttrIndex < 6u ? relAttrIndex : static_cast<std::uint16_t>(delta + relAttrIndex));
138   Объявляет — std::uint16_t remappedOutputIndex = static_cast<std::uint16_t>(newAttrBase + newRelAttrIndex);
140   Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
141     Если (isJointInLOD(jointIndex, lod))
142       Вызывает mlAttributeIndicesSet[lod].emplace(remappedOutputIndex)
147 Объявляет — Vector<UnorderedSet<std::uint16_t>> distinctIndicesPerLOD{lodCount, twswAttributeIndicesSet, memRes};
150 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
151   Вызывает distinctIndicesPerLOD[lod].insert(mlAttributeIndicesSet[lod].begin(), mlAttributeIndicesSet[lod].end())
155 Цикл — for (std::uint16_t i = {}; i < source->getJointGroupCount(); ++i)
156   Объявляет — const auto outputIndices = source->getJointGroupOutputIndices(i);
157   Объявляет — const auto lodSizes = source->getJointGroupLODs(i);
158   Вызывает assert(lodSizes.size() == lodCount)
159   Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
162     Цикл — for (std::uint16_t oi = {}; oi < lodSizes[lod]; ++oi)
163       Вызывает distinctIndicesPerLOD[lod].emplace(outputIndices[oi])
168 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
169   Вызывает jointVariableAttributeIndices.addIndices(lod, distinctIndicesPerLOD[lod].begin(), distinctIndicesPerLOD[lod].end())
170   Вызывает jointVariableAttributeIndices.associateLODWithIndices(lod, lod)
172 Вызывает jointVariableAttributeIndices.sortIndices()
```

<a id="sym-88580"></a>

## dna::DenormalizedData::populateJointVariableAttributeIndices::__anon1349d9140102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 89 · function

```
dna::DenormalizedData::populateJointVariableAttributeIndices::__anon1349d9140102(std::uint16_t jointIndex, std::uint16_t lod)
```

Лямбда AST · строки 89–92

```
89 Захват лямбды — [source]
90 Объявляет — const auto jointsInLOD = source->getJointIndicesForLOD(lod);
91 Возвращает std::find(jointsInLOD.begin(), jointsInLOD.end(), jointIndex) != jointsInLOD.end()
```

<a id="sym-88581"></a>

## dna::DenormalizedData::populateJointVariableAttributeIndices::__anon1349d9140202

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 94 · function

```
dna::DenormalizedData::populateJointVariableAttributeIndices::__anon1349d9140202()
```

Лямбда AST · строки 94–121

```
94 Захват лямбды — [source]
95 Объявляет — const auto paramKeys = source->getMLJointsParameterKeys();
96 Объявляет — const auto paramValues = source->getMLJointsParameterValues();
97 Объявляет — std::uint32_t numMLAttributesPerJoint = 0u;
98 Цикл — for (std::size_t i = {}; i < paramKeys.size(); ++i)
99   Если (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointTranslationType))
100     Объявляет — const auto translationType = static_cast<TranslationRepresentation>(paramValues[i]);
101     Если (translationType == TranslationRepresentation::Vector)
102       Обновляет numMLAttributesPerJoint операцией += с 3u
105   Если (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointRotationType))
106     Объявляет — const auto rotationType = static_cast<RotationRepresentation>(paramValues[i]);
107     Если (rotationType == RotationRepresentation::EulerAngles)
108       Обновляет numMLAttributesPerJoint операцией += с 3u
109     Иначе
109       Если (rotationType == RotationRepresentation::Quaternion)
110         Обновляет numMLAttributesPerJoint операцией += с 4u
113   Если (paramKeys[i] == static_cast<std::uint16_t>(MachineLearnedBehaviorParameterKey::JointScaleType))
114     Объявляет — const auto scaleType = static_cast<ScaleRepresentation>(paramValues[i]);
115     Если (scaleType == ScaleRepresentation::Vector)
116       Обновляет numMLAttributesPerJoint операцией += с 3u
120 Возвращает static_cast<std::uint16_t>(numMLAttributesPerJoint)
```

<a id="sym-88582"></a>

## dna::DenormalizedData::populateMeshBlendShapeMappingIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 175 · function

```
void dna::DenormalizedData::populateMeshBlendShapeMappingIndices(const Reader * source)
```

AST · строки 175–202

```
177 Объявляет — const auto lodCount = source->getLODCount();
178 Вызывает meshBlendShapeMappingIndices.setLODCount(lodCount)
181 Цикл — for (std::uint16_t lod = {}; lod < lodCount; ++lod)
182   Объявляет — const auto meshIndices = source->getMeshIndicesForLOD(lod);
183   Объявляет — const auto blendShapeIndices = source->getBlendShapeChannelIndicesForLOD(lod);
185   Объявляет — auto isMappingNeeded = [&meshIndices, &blendShapeIndices](const MeshBlendShapeChannelMapping& mapping) { const bool meshNeeded = extd::contains(meshIndices, mapping.meshIndex); const bool blendShapeNeeded = extd::contains(blendShapeIndices, mapping.blendShapeChannelIndex); return (meshNeeded && blendShapeNeeded); };
191   Цикл — for (std::uint16_t i = {}; i < source->getMeshBlendShapeChannelMappingCount(); ++i)
192     Объявляет — const auto mapping = source->getMeshBlendShapeChannelMapping(i);
193     Если (isMappingNeeded(mapping))
196       Вызывает meshBlendShapeMappingIndices.addIndices(lod, &i, static_cast<std::uint16_t>(1))
200   Вызывает meshBlendShapeMappingIndices.associateLODWithIndices(lod, lod)
```

<a id="sym-88583"></a>

## dna::DenormalizedData::populateMeshBlendShapeMappingIndices::__anon1349d9140302

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 185 · function

```
dna::DenormalizedData::populateMeshBlendShapeMappingIndices::__anon1349d9140302(const MeshBlendShapeChannelMapping& mapping)
```

Лямбда AST · строки 185–189

```
185 Захват лямбды — [&meshIndices, &blendShapeIndices]
186 Объявляет — const bool meshNeeded = extd::contains(meshIndices, mapping.meshIndex);
187 Объявляет — const bool blendShapeNeeded = extd::contains(blendShapeIndices, mapping.blendShapeChannelIndex);
188 Возвращает (meshNeeded && blendShapeNeeded)
```

<a id="sym-88584"></a>

## dna::DenormalizedData::populateRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 204 · function

```
void dna::DenormalizedData::populateRBFPoseJointOutputIndices(const Reader * source)
```

AST · строки 204–228

```
205 Объявляет — const std::uint16_t poseCount = source->getRBFPoseCount();
206 Вызывает rbfPoseJointOutputIndices.resize(poseCount)
207 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
208   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
209   Цикл — for (std::uint16_t gi = {}; gi < source->getJointGroupCount(); ++gi)
210     Объявляет — const auto inputIndices = source->getJointGroupInputIndices(gi);
211     Объявляет — const auto outputIndices = source->getJointGroupOutputIndices(gi);
212     Объявляет — const auto values = source->getJointGroupValues(gi);
213     Объявляет — const auto columnCount = inputIndices.size();
214     Объявляет — const auto rowCount = outputIndices.size();
215     Цикл — for (std::size_t columnIndex = {}; columnIndex < columnCount; ++columnIndex)
216       Объявляет — const auto inputIndex = inputIndices[columnIndex];
217       Если (std::find(poseControlIndices.begin(), poseControlIndices.end(), inputIndex) != poseControlIndices.end())
218         Вызывает rbfPoseJointOutputIndices[pi].reserve(rbfPoseJointOutputIndices[pi].size() + rowCount)
219         Цикл — for (std::uint16_t rowIndex = {}; rowIndex < rowCount; ++rowIndex)
220           Если (std::abs(values[rowIndex * columnCount + columnIndex]) > 0.0f)
221             Вызывает rbfPoseJointOutputIndices[pi].push_back(outputIndices[rowIndex])
```

<a id="sym-88585"></a>

## dna::DenormalizedData::populateRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 230 · function

```
void dna::DenormalizedData::populateRBFPoseJointOutputValues(const Reader * source)
```

AST · строки 230–279

```
231 Объявляет — const std::uint16_t poseCount = source->getRBFPoseCount();
232 Вызывает rbfPoseJointOutputValues.resize(poseCount)
234 Объявляет — auto memRes = rbfPoseJointOutputValues.get_allocator().getMemoryResource();
235 Объявляет — auto jointIndexToJointGroupMap = [&]() { Vector<std::uint16_t> map{source->getJointCount(), {}, memRes}; const auto groupCount = source->getJointGroupCount(); for (std::uint16_t gi = {}; gi < groupCount; ++gi) { const auto jointIndices = source->getJointGroupJointIndices(gi); for (auto ji : jointIndices) { map[ji] = gi; } } return map; }();
247 Объявляет — const auto indexOf = [](ConstArrayView<std::uint16_t> container, std::uint16_t val) { const auto valIt = std::find(container.begin(), container.end(), val); return static_cast<size_t>(std::distance(container.begin(), valIt)); };
252 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
253   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
254   Перебор — for (const auto inputIndex : poseControlIndices)
255     Объявляет — const auto jointOutputIndices = source->getRBFPoseJointOutputIndices(pi);
256     Объявляет — const auto jointOutputIndicesCount = jointOutputIndices.size();
257     Вызывает rbfPoseJointOutputValues[pi].resize(jointOutputIndices.size(), 0.0f)
258     Цикл — for (std::uint16_t oi = {}; oi < jointOutputIndicesCount; ++oi)
259       Объявляет — const auto outputIndex = jointOutputIndices[oi];
260       Объявляет — const auto jointIndex = static_cast<std::uint16_t>(outputIndex / 9);
261       Объявляет — const auto jointGroupIndex = jointIndexToJointGroupMap[jointIndex];
263       Объявляет — const auto jointGroupOutputIndices = source->getJointGroupOutputIndices(jointGroupIndex);
264       Объявляет — const auto rowCount = jointGroupOutputIndices.size();
266       Объявляет — const auto jointGroupInputIndices = source->getJointGroupInputIndices(jointGroupIndex);
267       Объявляет — const auto columnCount = jointGroupInputIndices.size();
269       Объявляет — const auto columnIndex = indexOf(jointGroupInputIndices, inputIndex);
270       Объявляет — const auto rowIndex = indexOf(jointGroupOutputIndices, outputIndex);
272       Если ((columnIndex < columnCount) && (rowIndex < rowCount))
273         Объявляет — const auto values = source->getJointGroupValues(jointGroupIndex);
274         Записывает в rbfPoseJointOutputValues[pi][oi] значение values[rowIndex * columnCount + columnIndex]
```

<a id="sym-88586"></a>

## dna::DenormalizedData::populateRBFPoseJointOutputValues::__anon1349d9140402

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 235 · function

```
dna::DenormalizedData::populateRBFPoseJointOutputValues::__anon1349d9140402()
```

Лямбда AST · строки 235–245

```
235 Захват лямбды — [&]
236 Объявляет — Vector<std::uint16_t> map{source->getJointCount(), {}, memRes};
237 Объявляет — const auto groupCount = source->getJointGroupCount();
238 Цикл — for (std::uint16_t gi = {}; gi < groupCount; ++gi)
239   Объявляет — const auto jointIndices = source->getJointGroupJointIndices(gi);
240   Перебор — for (auto ji : jointIndices)
241     Записывает в map[ji] значение gi
244 Возвращает map
```

<a id="sym-88587"></a>

## dna::DenormalizedData::populateRBFPoseJointOutputValues::__anon1349d9140502

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 247 · function

```
dna::DenormalizedData::populateRBFPoseJointOutputValues::__anon1349d9140502(ConstArrayView<std::uint16_t> container, std::uint16_t val)
```

Лямбда AST · строки 247–250

```
247 Захват лямбды — []
248 Объявляет — const auto valIt = std::find(container.begin(), container.end(), val);
249 Возвращает static_cast<size_t>(std::distance(container.begin(), valIt))
```

<a id="sym-88588"></a>

## dna::DenormalizedData::populateRBFBlendShapeOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 281 · function

```
void dna::DenormalizedData::populateRBFBlendShapeOutputIndices(const Reader * source)
```

AST · строки 281–299

```
282 Объявляет — const std::uint16_t solverCount = source->getRBFSolverCount();
283 Вызывает rbfBlendShapeChannelOutputIndices.resize(solverCount)
284 Объявляет — const auto bscInputIndices = source->getBlendShapeChannelInputIndices();
285 Объявляет — const auto bscOutputIndices = source->getBlendShapeChannelOutputIndices();
286 Объявляет — const auto bscCount = bscInputIndices.size();
287 Объявляет — const auto poseCount = source->getRBFPoseCount();
288 Вызывает rbfBlendShapeChannelOutputIndices.resize(poseCount)
289 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
290   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
291   Перебор — for (const auto inputIndex : poseControlIndices)
292     Цикл — for (std::uint16_t bi = {}; bi < bscCount; ++bi)
293       Если (bscInputIndices[bi] == inputIndex)
294         Вызывает rbfBlendShapeChannelOutputIndices[pi].push_back(bscOutputIndices[bi])
```

<a id="sym-88589"></a>

## dna::DenormalizedData::populateRBFAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 301 · function

```
void dna::DenormalizedData::populateRBFAnimatedMapOutputIndices(const Reader * source)
```

AST · строки 301–318

```
302 Объявляет — const std::uint16_t solverCount = source->getRBFSolverCount();
303 Вызывает rbfAnimatedMapOutputIndices.resize(solverCount)
304 Объявляет — const auto amInputIndices = source->getAnimatedMapInputIndices();
305 Объявляет — const auto amOutputIndices = source->getAnimatedMapOutputIndices();
306 Объявляет — const auto amCount = source->getAnimatedMapCount();
307 Объявляет — const auto poseCount = source->getRBFPoseCount();
308 Цикл — for (std::uint16_t pi = {}; pi < poseCount; ++pi)
309   Объявляет — const auto poseControlIndices = source->getRBFPoseOutputControlIndices(pi);
310   Перебор — for (const auto inputIndex : poseControlIndices)
311     Цикл — for (std::uint16_t ai = {}; ai < amCount; ++ai)
312       Если (amInputIndices[ai] == inputIndex)
313         Вызывает rbfAnimatedMapOutputIndices[pi].push_back(amOutputIndices[ai])
```

<a id="sym-88590"></a>

## dna::DenormalizedData::populateMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 320 · function

```
void dna::DenormalizedData::populateMLOperationParameters(const Reader * source)
```

AST · строки 320–333

```
321 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
322 Вызывает mlOperationParameters.resize(3)
323 Вызывает mlOperationParameters[0].resize(neuralNetCount)
324 Вызывает mlOperationParameters[1].resize(neuralNetCount)
325 Вызывает mlOperationParameters[2].resize(neuralNetCount)
326 Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
327   Объявляет — const auto inputIndices = source->getNeuralNetworkInputIndices(i);
328   Объявляет — const auto outputIndices = source->getNeuralNetworkOutputIndices(i);
329   Вызывает mlOperationParameters[0][i].assign(inputIndices.begin(), inputIndices.end())
330   Вызывает mlOperationParameters[1][i].push_back(i)
331   Вызывает mlOperationParameters[2][i].assign(outputIndices.begin(), outputIndices.end())
```

<a id="sym-88591"></a>

## dna::DenormalizedData::populateMLDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 335 · function

```
void dna::DenormalizedData::populateMLDependencyOperationSetIndices(const Reader * source)
```

AST · строки 335–345

```
336 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
337 Вызывает mlDependencyOperationSetIndices.resize(3)
339 Вызывает mlDependencyOperationSetIndices[1].resize(neuralNetCount)
340 Вызывает mlDependencyOperationSetIndices[2].resize(neuralNetCount)
341 Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
342   Вызывает mlDependencyOperationSetIndices[1][i].push_back(0)
343   Вызывает mlDependencyOperationSetIndices[2][i].push_back(1)
```

<a id="sym-88592"></a>

## dna::DenormalizedData::populateMLDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/DenormalizedData.h, строка 347 · function

```
void dna::DenormalizedData::populateMLDependencyOperationIndices(const Reader * source)
```

AST · строки 347–357

```
348 Объявляет — const auto neuralNetCount = source->getNeuralNetworkCount();
349 Вызывает mlDependencyOperationIndices.resize(3)
351 Вызывает mlDependencyOperationIndices[1].resize(neuralNetCount)
352 Вызывает mlDependencyOperationIndices[2].resize(neuralNetCount)
353 Цикл — for (std::uint16_t i = {}; i < neuralNetCount; ++i)
354   Вызывает mlDependencyOperationIndices[1][i].push_back(i)
355   Вызывает mlDependencyOperationIndices[2][i].push_back(i)
```

<a id="sym-88593"></a>

## dna::copy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Helpers.h, строка 13 · function

```
void dna::copy(DNA & source,DNA & destination,DataLayer layer,UnknownLayerPolicy policy,MemoryResource * memRes)
```

AST · строки 13–35

```
14 Объявляет — auto stream = makeScoped<trio::MemoryStream>(memRes);
15 Объявляет — terse::BinaryOutputArchive<trio::MemoryStream> outArchive{stream.get()};
24 Объявляет — const auto oldUpgradePolicy = source.layers.upgradePolicy;
25 Записывает в source.layers.upgradePolicy значение UpgradeFormatPolicy::Disallowed
26 Операция — outArchive << source
27 Записывает в source.layers.upgradePolicy значение oldUpgradePolicy
29 Записывает в destination.layers.unknownPolicy значение policy
30 Вызывает stream->seek(0ul)
31 Объявляет — const std::uint16_t maxLOD = static_cast<std::uint16_t>(0);
32 Объявляет — const std::uint16_t minLOD = static_cast<std::uint16_t>(source.descriptor.lodCount > 0 ? source.descriptor.lodCount - 1 : 0);
33 Объявляет — FilteredBinaryInputArchive inArchive{stream.get(), layer, LODConstraint(maxLOD, minLOD, memRes), memRes};
34 Операция — inArchive >> destination
```

<a id="sym-88594"></a>

## dna::LODConstraint::LODConstraint

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 20 · function

```
dna::LODConstraint::LODConstraint(std::uint16_t maxLOD,std::uint16_t minLOD,MemoryResource * memRes)
```

AST · строки 20–25

```
20 Инициализирует — : lods{memRes}
22 Вызывает assert(maxLOD <= minLOD)
23 Вызывает lods.resize(static_cast<std::size_t>(minLOD - maxLOD) + 1ul)
24 Вызывает std::iota(lods.begin(), lods.end(), maxLOD)
```

<a id="sym-88595"></a>

## dna::LODConstraint::LODConstraint

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 27 · function

```
dna::LODConstraint::LODConstraint(ConstArrayView<std::uint16_t> lods_,MemoryResource * memRes)
```

AST · строки 27–30

```
27 Инициализирует — : lods{lods_.begin(), lods_.end(), memRes}
29 Вызывает std::sort(lods.begin(), lods.end())
```

<a id="sym-88596"></a>

## dna::LODConstraint::hasImpactOn

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 32 · function

```
bool dna::LODConstraint::hasImpactOn(std::uint16_t lodCount) const
```

AST · строки 32–38

```
33 Объявляет — std::uint16_t lod = {};
34 Цикл — for (auto it = lods.begin(); (it != lods.end()) && (lod < lodCount); ++it)
35   Записывает в lod значение static_cast<std::uint16_t>(lod + static_cast<std::uint16_t>(lod == *it))
37 Возвращает (lod != lodCount)
```

<a id="sym-88597"></a>

## dna::LODConstraint::getMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 40 · function

```
std::uint16_t dna::LODConstraint::getMaxLOD() const
```

AST · строки 40–42

```
41 Возвращает (lods.empty() ? std::uint16_t{} : lods.front())
```

<a id="sym-88598"></a>

## dna::LODConstraint::getMinLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 44 · function

```
std::uint16_t dna::LODConstraint::getMinLOD() const
```

AST · строки 44–46

```
45 Возвращает (lods.empty() ? std::uint16_t{} : lods.back())
```

<a id="sym-88599"></a>

## dna::LODConstraint::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 48 · function

```
std::uint16_t dna::LODConstraint::getLODCount() const
```

AST · строки 48–50

```
49 Возвращает static_cast<std::uint16_t>(lods.size())
```

<a id="sym-88600"></a>

## dna::LODConstraint::clampTo

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 52 · function

```
void dna::LODConstraint::clampTo(std::uint16_t lodCount)
```

AST · строки 52–54

```
53 Вызывает extd::filter(lods, [lodCount](std::uint16_t lod, std::size_t /*unused*/) { return lod < lodCount; })
```

<a id="sym-88601"></a>

## dna::LODConstraint::clampTo::__anonc17df41b0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 53 · function

```
dna::LODConstraint::clampTo::__anonc17df41b0102(std::uint16_t lod, std::size_t )
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [lodCount]
53 Возвращает lod < lodCount
```

<a id="sym-88602"></a>

## dna::LODConstraint::applyTo

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 56 · function

```
void dna::LODConstraint::applyTo(Vector<std::uint16_t> & unconstrainedLODs) const
```

AST · строки 56–58

```
57 Вызывает extd::filter(unconstrainedLODs, extd::byPosition(lods))
```

<a id="sym-88603"></a>

## dna::LODConstraint::applyTo

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.cpp, строка 60 · function

```
void dna::LODConstraint::applyTo(DynArray<std::uint16_t> & unconstrainedLODs) const
```

AST · строки 60–62

```
61 Вызывает extd::filter(unconstrainedLODs, extd::byPosition(lods))
```

<a id="sym-88604"></a>

## dna::LODConstraint::LODConstraint

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.h, строка 13 · prototype

```
dna::LODConstraint::LODConstraint(std::uint16_t maxLOD,std::uint16_t minLOD,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0089.md#sym-88594)

<a id="sym-88605"></a>

## dna::LODConstraint::LODConstraint

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.h, строка 14 · prototype

```
dna::LODConstraint::LODConstraint(ConstArrayView<std::uint16_t> lods,MemoryResource * memRes)
```

[Разбор связанной реализации](symbols-0089.md#sym-88595)

<a id="sym-88606"></a>

## dna::LODConstraint::hasImpactOn

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.h, строка 16 · prototype

```
bool dna::LODConstraint::hasImpactOn(std::uint16_t lodCount) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88596)

<a id="sym-88607"></a>

## dna::LODConstraint::getMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.h, строка 17 · prototype

```
std::uint16_t dna::LODConstraint::getMaxLOD() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88597)

<a id="sym-88608"></a>

## dna::LODConstraint::getMinLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.h, строка 18 · prototype

```
std::uint16_t dna::LODConstraint::getMinLOD() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88598)

<a id="sym-88609"></a>

## dna::LODConstraint::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.h, строка 19 · prototype

```
std::uint16_t dna::LODConstraint::getLODCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88599)

<a id="sym-88610"></a>

## dna::LODConstraint::clampTo

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.h, строка 20 · prototype

```
void dna::LODConstraint::clampTo(std::uint16_t lodCount)
```

[Разбор связанной реализации](symbols-0089.md#sym-88600)

<a id="sym-88611"></a>

## dna::LODConstraint::applyTo

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.h, строка 21 · prototype

```
void dna::LODConstraint::applyTo(Vector<std::uint16_t> & unconstrainedLODs) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88602)

<a id="sym-88612"></a>

## dna::LODConstraint::applyTo

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODConstraint.h, строка 22 · prototype

```
void dna::LODConstraint::applyTo(DynArray<std::uint16_t> & unconstrainedLODs) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88603)

<a id="sym-88613"></a>

## dna::LODMapping::LODMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 23 · function

```
dna::LODMapping::LODMapping(MemoryResource * memRes_)
```

AST · строки 23–26

```
23 Инициализирует — : lods{memRes_}, indices{memRes_}
25 Пустое тело функции.
```

<a id="sym-88614"></a>

## dna::LODMapping::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 28 · function

```
std::uint16_t dna::LODMapping::getLODCount() const
```

AST · строки 28–30

```
29 Возвращает static_cast<std::uint16_t>(lods.size())
```

<a id="sym-88615"></a>

## dna::LODMapping::resetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 32 · function

```
void dna::LODMapping::resetIndices()
```

Передаёт управление indices.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–34

```
33 Вызывает indices.clear()
```

<a id="sym-88616"></a>

## dna::LODMapping::resetLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 36 · function

```
void dna::LODMapping::resetLODs()
```

Передаёт управление lods.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–38

```
37 Вызывает lods.clear()
```

<a id="sym-88617"></a>

## dna::LODMapping::reset

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 40 · function

```
void dna::LODMapping::reset()
```

AST · строки 40–43

```
41 Вызывает lods.clear()
42 Вызывает indices.clear()
```

<a id="sym-88618"></a>

## dna::LODMapping::setLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 45 · function

```
void dna::LODMapping::setLODCount(std::uint16_t lodCount)
```

AST · строки 45–49

```
46 Вызывает reset()
47 Вызывает lods.resize(lodCount)
48 Вызывает indices.resize(lodCount)
```

<a id="sym-88619"></a>

## dna::LODMapping::discardLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 51 · function

```
void dna::LODMapping::discardLODs(const LODConstraint & lodConstraint)
```

AST · строки 51–54

```
52 Вызывает lodConstraint.applyTo(lods)
53 Вызывает cleanupIndices()
```

<a id="sym-88620"></a>

## dna::LODMapping::cleanupIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 56 · function

```
void dna::LODMapping::cleanupIndices()
```

AST · строки 56–68

```
57 Цикл — for (std::size_t i = indices.size(); i > 0ul; --i)
58   Объявляет — const auto idx = (i - 1ul);
59   Если (std::find(lods.begin(), lods.end(), idx) == lods.end())
60     Вызывает indices.erase(extd::advanced(indices.begin(), idx))
61     Перебор — for (auto& l2i : lods)
62       Если (l2i > idx)
63         Операция — --l2i
```

<a id="sym-88621"></a>

## dna::LODMapping::getIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 70 · function

```
ConstArrayView<std::uint16_t> dna::LODMapping::getIndices(std::uint16_t lod) const
```

AST · строки 70–77

```
71 Если (lod >= lods.size())
72   Возвращает {}
74 Вызывает assert(lods[lod] < indices.size())
75 Объявляет — const auto it = extd::advanced(indices.cbegin(), lods[lod]);
76 Возвращает (it == indices.cend() ? ConstArrayView<std::uint16_t>{} : ConstArrayView<std::uint16_t>{it->data(), it->size()})
```

<a id="sym-88622"></a>

## dna::LODMapping::getIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 79 · function

```
std::uint16_t dna::LODMapping::getIndexListCount() const
```

AST · строки 79–81

```
80 Возвращает static_cast<std::uint16_t>(indices.size())
```

<a id="sym-88623"></a>

## dna::LODMapping::clearIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 83 · function

```
void dna::LODMapping::clearIndices(std::uint16_t index)
```

AST · строки 83–89

```
84 Если (index < indices.size())
85   Вызывает indices[index].clear()
86 Иначе
87   Вызывает indices.resize(index + 1ul)
```

<a id="sym-88624"></a>

## dna::LODMapping::addIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 91 · function

```
void dna::LODMapping::addIndices(std::uint16_t index,const std::uint16_t * source,std::uint16_t count)
```

AST · строки 91–97

```
92 Если (index >= indices.size())
93   Вызывает indices.resize(index + 1ul)
95 Вызывает indices[index].reserve(indices[index].size() + count)
96 Вызывает indices[index].insert(indices[index].end(), source, source + count)
```

<a id="sym-88625"></a>

## dna::LODMapping::mapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 99 · function

```
void dna::LODMapping::mapIndices(std::function<std::uint16_t (std::uint16_t)> mapper)
```

AST · строки 99–105

```
100 Перебор — for (auto& row : indices)
101   Перебор — for (auto& value : row)
102     Записывает в value значение mapper(value)
```

<a id="sym-88626"></a>

## dna::LODMapping::filterIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 107 · function

```
void dna::LODMapping::filterIndices(std::function<bool (std::uint16_t)> filterer)
```

AST · строки 107–117

```
108 Перебор — for (auto& row : indices)
109   Цикл — for (auto it = row.begin(); it != row.end();)
110     Если (filterer(*it))
111       Операция — ++it
112     Иначе
113       Записывает в it значение row.erase(it)
```

<a id="sym-88627"></a>

## dna::LODMapping::sortIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 119 · function

```
void dna::LODMapping::sortIndices()
```

AST · строки 119–123

```
120 Перебор — for (auto& row : indices)
121   Вызывает std::sort(row.begin(), row.end())
```

<a id="sym-88628"></a>

## dna::LODMapping::associateLODWithIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 125 · function

```
void dna::LODMapping::associateLODWithIndices(std::uint16_t lod,std::uint16_t index)
```

AST · строки 125–133

```
126 Если (lod >= lods.size())
127   Вызывает lods.resize(lod + 1ul)
129 Если (index >= indices.size())
130   Вызывает indices.resize(index + 1ul)
132 Записывает в lods[lod] значение index
```

<a id="sym-88629"></a>

## dna::LODMapping::getCombinedDistinctIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.cpp, строка 135 · function

```
UnorderedSet<std::uint16_t> dna::LODMapping::getCombinedDistinctIndices(MemoryResource * memRes) const
```

AST · строки 135–141

```
136 Объявляет — UnorderedSet<std::uint16_t> distinctIndices{memRes};
137 Перебор — for (const auto& row : indices)
138   Вызывает distinctIndices.insert(row.begin(), row.end())
140 Возвращает distinctIndices
```

<a id="sym-88630"></a>

## dna::LODMapping::LODMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 24 · prototype

```
dna::LODMapping::LODMapping(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0089.md#sym-88613)

<a id="sym-88631"></a>

## dna::LODMapping::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 26 · prototype

```
std::uint16_t dna::LODMapping::getLODCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88614)

<a id="sym-88632"></a>

## dna::LODMapping::resetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 27 · prototype

```
void dna::LODMapping::resetIndices()
```

[Разбор связанной реализации](symbols-0089.md#sym-88615)

<a id="sym-88633"></a>

## dna::LODMapping::resetLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 28 · prototype

```
void dna::LODMapping::resetLODs()
```

[Разбор связанной реализации](symbols-0089.md#sym-88616)

<a id="sym-88634"></a>

## dna::LODMapping::reset

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 29 · prototype

```
void dna::LODMapping::reset()
```

[Разбор связанной реализации](symbols-0089.md#sym-88617)

<a id="sym-88635"></a>

## dna::LODMapping::setLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 30 · prototype

```
void dna::LODMapping::setLODCount(std::uint16_t lodCount)
```

[Разбор связанной реализации](symbols-0089.md#sym-88618)

<a id="sym-88636"></a>

## dna::LODMapping::discardLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 31 · prototype

```
void dna::LODMapping::discardLODs(const LODConstraint & lodConstraint)
```

[Разбор связанной реализации](symbols-0089.md#sym-88619)

<a id="sym-88637"></a>

## dna::LODMapping::getIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 32 · prototype

```
ConstArrayView<std::uint16_t> dna::LODMapping::getIndices(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88621)

<a id="sym-88638"></a>

## dna::LODMapping::getIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 33 · prototype

```
std::uint16_t dna::LODMapping::getIndexListCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88622)

<a id="sym-88639"></a>

## dna::LODMapping::clearIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 34 · prototype

```
void dna::LODMapping::clearIndices(std::uint16_t index)
```

[Разбор связанной реализации](symbols-0089.md#sym-88623)

<a id="sym-88640"></a>

## dna::LODMapping::addIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 35 · prototype

```
void dna::LODMapping::addIndices(std::uint16_t index,const std::uint16_t * source,std::uint16_t count)
```

[Разбор связанной реализации](symbols-0089.md#sym-88624)

<a id="sym-88641"></a>

## dna::LODMapping::addIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 38 · function

```
void dna::LODMapping::addIndices(std::uint16_t index,TIterator begin,TIterator end)
```

AST · строки 38–44

```
39 Если (index >= indices.size())
40   Вызывает indices.resize(index + 1ul)
42 Вызывает indices[index].reserve(indices[index].size() + static_cast<std::size_t>(std::distance(begin, end)))
43 Вызывает indices[index].insert(indices[index].end(), begin, end)
```

<a id="sym-88642"></a>

## dna::LODMapping::associateLODWithIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 46 · prototype

```
void dna::LODMapping::associateLODWithIndices(std::uint16_t lod,std::uint16_t index)
```

[Разбор связанной реализации](symbols-0089.md#sym-88628)

<a id="sym-88643"></a>

## dna::LODMapping::mapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 47 · prototype

```
void dna::LODMapping::mapIndices(std::function<std::uint16_t (std::uint16_t)> mapper)
```

[Разбор связанной реализации](symbols-0089.md#sym-88625)

<a id="sym-88644"></a>

## dna::LODMapping::filterIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 48 · prototype

```
void dna::LODMapping::filterIndices(std::function<bool (std::uint16_t)> filterer)
```

[Разбор связанной реализации](symbols-0089.md#sym-88626)

<a id="sym-88645"></a>

## dna::LODMapping::sortIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 49 · prototype

```
void dna::LODMapping::sortIndices()
```

[Разбор связанной реализации](symbols-0089.md#sym-88627)

<a id="sym-88646"></a>

## dna::LODMapping::getCombinedDistinctIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 50 · prototype

```
UnorderedSet<std::uint16_t> dna::LODMapping::getCombinedDistinctIndices(MemoryResource * memRes) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88629)

<a id="sym-88647"></a>

## dna::LODMapping::cleanupIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/LODMapping.h, строка 53 · prototype

```
void dna::LODMapping::cleanupIndices()
```

[Разбор связанной реализации](symbols-0089.md#sym-88620)

<a id="sym-88648"></a>

## dna::HeaderReader::~HeaderReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 7 · prototype

```
dna::HeaderReader::~HeaderReader()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88649"></a>

## dna::DescriptorReader::~DescriptorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 8 · prototype

```
dna::DescriptorReader::~DescriptorReader()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88650"></a>

## dna::DefinitionReader::~DefinitionReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 9 · prototype

```
dna::DefinitionReader::~DefinitionReader()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88651"></a>

## dna::BehaviorReader::~BehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 10 · prototype

```
dna::BehaviorReader::~BehaviorReader()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88652"></a>

## dna::GeometryReader::~GeometryReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 11 · prototype

```
dna::GeometryReader::~GeometryReader()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88653"></a>

## dna::MachineLearnedBehaviorReader::~MachineLearnedBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 12 · prototype

```
dna::MachineLearnedBehaviorReader::~MachineLearnedBehaviorReader()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88654"></a>

## dna::RBFBehaviorReader::~RBFBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 13 · prototype

```
dna::RBFBehaviorReader::~RBFBehaviorReader()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88655"></a>

## dna::TwistSwingBehaviorReader::~TwistSwingBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 14 · prototype

```
dna::TwistSwingBehaviorReader::~TwistSwingBehaviorReader()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88656"></a>

## dna::JointBehaviorMetadataReader::~JointBehaviorMetadataReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 15 · prototype

```
dna::JointBehaviorMetadataReader::~JointBehaviorMetadataReader()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88657"></a>

## dna::MachineLearnedBehaviorExtReader::~MachineLearnedBehaviorExtReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 16 · prototype

```
dna::MachineLearnedBehaviorExtReader::~MachineLearnedBehaviorExtReader()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88658"></a>

## dna::Reader::~Reader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/Reader.cpp, строка 17 · prototype

```
dna::Reader::~Reader()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-88659"></a>

## dna::ReaderImpl::ReaderImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 26 · prototype

```
dna::ReaderImpl::ReaderImpl(MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0089.md#sym-88842)

<a id="sym-88660"></a>

## dna::ReaderImpl::getFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 29 · prototype

```
std::uint16_t dna::ReaderImpl::getFileFormatGeneration() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88843)

Комментарий исходника

```
HeaderReader methods
```

<a id="sym-88661"></a>

## dna::ReaderImpl::getFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 30 · prototype

```
std::uint16_t dna::ReaderImpl::getFileFormatVersion() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88844)

<a id="sym-88662"></a>

## dna::ReaderImpl::getName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 33 · prototype

```
StringView dna::ReaderImpl::getName() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88845)

Комментарий исходника

```
DescriptorReader methods
```

<a id="sym-88663"></a>

## dna::ReaderImpl::getArchetype

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 34 · prototype

```
Archetype dna::ReaderImpl::getArchetype() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88846)

<a id="sym-88664"></a>

## dna::ReaderImpl::getGender

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 35 · prototype

```
Gender dna::ReaderImpl::getGender() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88847)

<a id="sym-88665"></a>

## dna::ReaderImpl::getAge

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 36 · prototype

```
std::uint16_t dna::ReaderImpl::getAge() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88848)

<a id="sym-88666"></a>

## dna::ReaderImpl::getMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 37 · prototype

```
std::uint32_t dna::ReaderImpl::getMetaDataCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88849)

<a id="sym-88667"></a>

## dna::ReaderImpl::getMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 38 · prototype

```
StringView dna::ReaderImpl::getMetaDataKey(std::uint32_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88850)

<a id="sym-88668"></a>

## dna::ReaderImpl::getMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 39 · prototype

```
StringView dna::ReaderImpl::getMetaDataValue(const char * key) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88851)

<a id="sym-88669"></a>

## dna::ReaderImpl::getTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 40 · prototype

```
TranslationUnit dna::ReaderImpl::getTranslationUnit() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88852)

<a id="sym-88670"></a>

## dna::ReaderImpl::getRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 41 · prototype

```
RotationUnit dna::ReaderImpl::getRotationUnit() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88853)

<a id="sym-88671"></a>

## dna::ReaderImpl::getCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 42 · prototype

```
CoordinateSystem dna::ReaderImpl::getCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88854)

<a id="sym-88672"></a>

## dna::ReaderImpl::getRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 43 · prototype

```
RotationSequence dna::ReaderImpl::getRotationSequence() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88855)

<a id="sym-88673"></a>

## dna::ReaderImpl::getRotationSign

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 44 · prototype

```
RotationSign dna::ReaderImpl::getRotationSign() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88856)

<a id="sym-88674"></a>

## dna::ReaderImpl::getFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 45 · prototype

```
FaceWindingOrder dna::ReaderImpl::getFaceWindingOrder() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88857)

<a id="sym-88675"></a>

## dna::ReaderImpl::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 46 · prototype

```
std::uint16_t dna::ReaderImpl::getLODCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88858)

<a id="sym-88676"></a>

## dna::ReaderImpl::getDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 47 · prototype

```
std::uint16_t dna::ReaderImpl::getDBMaxLOD() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88859)

<a id="sym-88677"></a>

## dna::ReaderImpl::getDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 48 · prototype

```
StringView dna::ReaderImpl::getDBComplexity() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88860)

<a id="sym-88678"></a>

## dna::ReaderImpl::getDBName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 49 · prototype

```
StringView dna::ReaderImpl::getDBName() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88861)

<a id="sym-88679"></a>

## dna::ReaderImpl::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 52 · prototype

```
std::uint16_t dna::ReaderImpl::getGUIControlCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88862)

Комментарий исходника

```
DefinitionReader methods
```

<a id="sym-88680"></a>

## dna::ReaderImpl::getGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 53 · prototype

```
StringView dna::ReaderImpl::getGUIControlName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88863)

<a id="sym-88681"></a>

## dna::ReaderImpl::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 54 · prototype

```
std::uint16_t dna::ReaderImpl::getRawControlCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88864)

<a id="sym-88682"></a>

## dna::ReaderImpl::getRawControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 55 · prototype

```
StringView dna::ReaderImpl::getRawControlName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88865)

<a id="sym-88683"></a>

## dna::ReaderImpl::getJointCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 56 · prototype

```
std::uint16_t dna::ReaderImpl::getJointCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88866)

<a id="sym-88684"></a>

## dna::ReaderImpl::getJointName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 57 · prototype

```
StringView dna::ReaderImpl::getJointName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88867)

<a id="sym-88685"></a>

## dna::ReaderImpl::getJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 58 · prototype

```
std::uint16_t dna::ReaderImpl::getJointIndexListCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88868)

<a id="sym-88686"></a>

## dna::ReaderImpl::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 59 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88869)

<a id="sym-88687"></a>

## dna::ReaderImpl::getJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 60 · prototype

```
std::uint16_t dna::ReaderImpl::getJointParentIndex(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88870)

<a id="sym-88688"></a>

## dna::ReaderImpl::getBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 61 · prototype

```
std::uint16_t dna::ReaderImpl::getBlendShapeChannelCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88871)

<a id="sym-88689"></a>

## dna::ReaderImpl::getBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 62 · prototype

```
StringView dna::ReaderImpl::getBlendShapeChannelName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88872)

<a id="sym-88690"></a>

## dna::ReaderImpl::getBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 63 · prototype

```
std::uint16_t dna::ReaderImpl::getBlendShapeChannelIndexListCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88873)

<a id="sym-88691"></a>

## dna::ReaderImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 64 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88874)

<a id="sym-88692"></a>

## dna::ReaderImpl::getAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 65 · prototype

```
std::uint16_t dna::ReaderImpl::getAnimatedMapCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88875)

<a id="sym-88693"></a>

## dna::ReaderImpl::getAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 66 · prototype

```
StringView dna::ReaderImpl::getAnimatedMapName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88876)

<a id="sym-88694"></a>

## dna::ReaderImpl::getAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 67 · prototype

```
std::uint16_t dna::ReaderImpl::getAnimatedMapIndexListCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88877)

<a id="sym-88695"></a>

## dna::ReaderImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 68 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88878)

<a id="sym-88696"></a>

## dna::ReaderImpl::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 69 · prototype

```
std::uint16_t dna::ReaderImpl::getMeshCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88879)

<a id="sym-88697"></a>

## dna::ReaderImpl::getMeshName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 70 · prototype

```
StringView dna::ReaderImpl::getMeshName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88880)

<a id="sym-88698"></a>

## dna::ReaderImpl::getMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 71 · prototype

```
std::uint16_t dna::ReaderImpl::getMeshIndexListCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88881)

<a id="sym-88699"></a>

## dna::ReaderImpl::getMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 72 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMeshIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88882)

<a id="sym-88700"></a>

## dna::ReaderImpl::getMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 73 · prototype

```
std::uint16_t dna::ReaderImpl::getMeshBlendShapeChannelMappingCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88883)

<a id="sym-88701"></a>

## dna::ReaderImpl::getMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 74 · prototype

```
MeshBlendShapeChannelMapping dna::ReaderImpl::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88884)

<a id="sym-88702"></a>

## dna::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 75 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88885)

<a id="sym-88703"></a>

## dna::ReaderImpl::getNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 76 · prototype

```
Vector3 dna::ReaderImpl::getNeutralJointTranslation(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88886)

<a id="sym-88704"></a>

## dna::ReaderImpl::getNeutralJointTranslationXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 77 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointTranslationXs() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88887)

<a id="sym-88705"></a>

## dna::ReaderImpl::getNeutralJointTranslationYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 78 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointTranslationYs() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88888)

<a id="sym-88706"></a>

## dna::ReaderImpl::getNeutralJointTranslationZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 79 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointTranslationZs() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88889)

<a id="sym-88707"></a>

## dna::ReaderImpl::getNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 80 · prototype

```
Vector3 dna::ReaderImpl::getNeutralJointRotation(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88890)

<a id="sym-88708"></a>

## dna::ReaderImpl::getNeutralJointRotationXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 81 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointRotationXs() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88891)

<a id="sym-88709"></a>

## dna::ReaderImpl::getNeutralJointRotationYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 82 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointRotationYs() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88892)

<a id="sym-88710"></a>

## dna::ReaderImpl::getNeutralJointRotationZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 83 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointRotationZs() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88893)

<a id="sym-88711"></a>

## dna::ReaderImpl::getGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 86 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getGUIToRawInputIndices() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88894)

Комментарий исходника

```
BehaviorReader methods
```

<a id="sym-88712"></a>

## dna::ReaderImpl::getGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 87 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getGUIToRawOutputIndices() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88895)

<a id="sym-88713"></a>

## dna::ReaderImpl::getGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 88 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getGUIToRawFromValues() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88896)

<a id="sym-88714"></a>

## dna::ReaderImpl::getGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 89 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getGUIToRawToValues() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88897)

<a id="sym-88715"></a>

## dna::ReaderImpl::getGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 90 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getGUIToRawSlopeValues() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88898)

<a id="sym-88716"></a>

## dna::ReaderImpl::getGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 91 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getGUIToRawCutValues() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88899)

<a id="sym-88717"></a>

## dna::ReaderImpl::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 92 · prototype

```
std::uint16_t dna::ReaderImpl::getPSDCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88900)

<a id="sym-88718"></a>

## dna::ReaderImpl::getPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 93 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getPSDRowIndices() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88901)

<a id="sym-88719"></a>

## dna::ReaderImpl::getPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 94 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getPSDColumnIndices() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88902)

<a id="sym-88720"></a>

## dna::ReaderImpl::getPSDValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 95 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getPSDValues() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88903)

<a id="sym-88721"></a>

## dna::ReaderImpl::getJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 96 · prototype

```
std::uint16_t dna::ReaderImpl::getJointRowCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88904)

<a id="sym-88722"></a>

## dna::ReaderImpl::getJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 97 · prototype

```
std::uint16_t dna::ReaderImpl::getJointColumnCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88905)

<a id="sym-88723"></a>

## dna::ReaderImpl::getJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 98 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointVariableAttributeIndices(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88906)

<a id="sym-88724"></a>

## dna::ReaderImpl::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 99 · prototype

```
std::uint16_t dna::ReaderImpl::getJointGroupCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88907)

<a id="sym-88725"></a>

## dna::ReaderImpl::getJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 100 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88908)

<a id="sym-88726"></a>

## dna::ReaderImpl::getJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 101 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88909)

<a id="sym-88727"></a>

## dna::ReaderImpl::getJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 102 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88910)

<a id="sym-88728"></a>

## dna::ReaderImpl::getJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 103 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88911)

<a id="sym-88729"></a>

## dna::ReaderImpl::getJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 104 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88912)

<a id="sym-88730"></a>

## dna::ReaderImpl::getBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 105 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getBlendShapeChannelLODs() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88913)

<a id="sym-88731"></a>

## dna::ReaderImpl::getBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 106 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getBlendShapeChannelOutputIndices() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88915)

<a id="sym-88732"></a>

## dna::ReaderImpl::getBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 107 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getBlendShapeChannelInputIndices() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88914)

<a id="sym-88733"></a>

## dna::ReaderImpl::getAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 108 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getAnimatedMapLODs() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88916)

<a id="sym-88734"></a>

## dna::ReaderImpl::getAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 109 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getAnimatedMapInputIndices() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88917)

<a id="sym-88735"></a>

## dna::ReaderImpl::getAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 110 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getAnimatedMapOutputIndices() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88918)

<a id="sym-88736"></a>

## dna::ReaderImpl::getAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 111 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getAnimatedMapFromValues() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88919)

<a id="sym-88737"></a>

## dna::ReaderImpl::getAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 112 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getAnimatedMapToValues() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88920)

<a id="sym-88738"></a>

## dna::ReaderImpl::getAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 113 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getAnimatedMapSlopeValues() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88921)

<a id="sym-88739"></a>

## dna::ReaderImpl::getAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 114 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getAnimatedMapCutValues() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88922)

<a id="sym-88740"></a>

## dna::ReaderImpl::getVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 117 · prototype

```
std::uint32_t dna::ReaderImpl::getVertexPositionCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88923)

Комментарий исходника

```
GeometryReader methods
```

<a id="sym-88741"></a>

## dna::ReaderImpl::getVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 118 · prototype

```
Position dna::ReaderImpl::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88924)

<a id="sym-88742"></a>

## dna::ReaderImpl::getVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 119 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getVertexPositionXs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88925)

<a id="sym-88743"></a>

## dna::ReaderImpl::getVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 120 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getVertexPositionYs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88926)

<a id="sym-88744"></a>

## dna::ReaderImpl::getVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 121 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getVertexPositionZs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88927)

<a id="sym-88745"></a>

## dna::ReaderImpl::getVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 122 · prototype

```
std::uint32_t dna::ReaderImpl::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88928)

<a id="sym-88746"></a>

## dna::ReaderImpl::getVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 123 · prototype

```
TextureCoordinate dna::ReaderImpl::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88929)

<a id="sym-88747"></a>

## dna::ReaderImpl::getVertexTextureCoordinateUs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 124 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88930)

<a id="sym-88748"></a>

## dna::ReaderImpl::getVertexTextureCoordinateVs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 125 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88931)

<a id="sym-88749"></a>

## dna::ReaderImpl::getVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 126 · prototype

```
std::uint32_t dna::ReaderImpl::getVertexNormalCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88932)

<a id="sym-88750"></a>

## dna::ReaderImpl::getVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 127 · prototype

```
Normal dna::ReaderImpl::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88933)

<a id="sym-88751"></a>

## dna::ReaderImpl::getVertexNormalXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 128 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getVertexNormalXs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88934)

<a id="sym-88752"></a>

## dna::ReaderImpl::getVertexNormalYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 129 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getVertexNormalYs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88935)

<a id="sym-88753"></a>

## dna::ReaderImpl::getVertexNormalZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 130 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getVertexNormalZs(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88936)

<a id="sym-88754"></a>

## dna::ReaderImpl::getFaceCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 131 · prototype

```
std::uint32_t dna::ReaderImpl::getFaceCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88937)

<a id="sym-88755"></a>

## dna::ReaderImpl::getFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 132 · prototype

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88938)

<a id="sym-88756"></a>

## dna::ReaderImpl::getVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 133 · prototype

```
std::uint32_t dna::ReaderImpl::getVertexLayoutCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88939)

<a id="sym-88757"></a>

## dna::ReaderImpl::getVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 134 · prototype

```
VertexLayout dna::ReaderImpl::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88940)

<a id="sym-88758"></a>

## dna::ReaderImpl::getVertexLayoutPositionIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 135 · prototype

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88941)

<a id="sym-88759"></a>

## dna::ReaderImpl::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 136 · prototype

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88942)

<a id="sym-88760"></a>

## dna::ReaderImpl::getVertexLayoutNormalIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 137 · prototype

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88943)

<a id="sym-88761"></a>

## dna::ReaderImpl::getMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 138 · prototype

```
std::uint16_t dna::ReaderImpl::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88944)

<a id="sym-88762"></a>

## dna::ReaderImpl::getSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 139 · prototype

```
std::uint32_t dna::ReaderImpl::getSkinWeightsCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88945)

<a id="sym-88763"></a>

## dna::ReaderImpl::getSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 140 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88946)

<a id="sym-88764"></a>

## dna::ReaderImpl::getSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 141 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88947)

<a id="sym-88765"></a>

## dna::ReaderImpl::getBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 142 · prototype

```
std::uint16_t dna::ReaderImpl::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88948)

<a id="sym-88766"></a>

## dna::ReaderImpl::getBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 143 · prototype

```
std::uint16_t dna::ReaderImpl::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88949)

<a id="sym-88767"></a>

## dna::ReaderImpl::getBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 144 · prototype

```
std::uint32_t dna::ReaderImpl::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88950)

<a id="sym-88768"></a>

## dna::ReaderImpl::getBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 145 · prototype

```
Delta dna::ReaderImpl::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88951)

<a id="sym-88769"></a>

## dna::ReaderImpl::getBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 148 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88952)

<a id="sym-88770"></a>

## dna::ReaderImpl::getBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 149 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88953)

<a id="sym-88771"></a>

## dna::ReaderImpl::getBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 150 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88954)

<a id="sym-88772"></a>

## dna::ReaderImpl::getBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 151 · prototype

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88955)

<a id="sym-88773"></a>

## dna::ReaderImpl::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 154 · prototype

```
std::uint16_t dna::ReaderImpl::getMLControlCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88956)

Комментарий исходника

```
MachineLearnedBehaviorReader methods
```

<a id="sym-88774"></a>

## dna::ReaderImpl::getMLControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 155 · prototype

```
StringView dna::ReaderImpl::getMLControlName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88957)

<a id="sym-88775"></a>

## dna::ReaderImpl::getNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 156 · prototype

```
std::uint16_t dna::ReaderImpl::getNeuralNetworkCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88958)

<a id="sym-88776"></a>

## dna::ReaderImpl::getNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 157 · prototype

```
std::uint16_t dna::ReaderImpl::getNeuralNetworkIndexListCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88959)

<a id="sym-88777"></a>

## dna::ReaderImpl::getNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 158 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88960)

<a id="sym-88778"></a>

## dna::ReaderImpl::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 159 · prototype

```
std::uint16_t dna::ReaderImpl::getMeshRegionCount(std::uint16_t meshIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88961)

<a id="sym-88779"></a>

## dna::ReaderImpl::getMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 160 · prototype

```
StringView dna::ReaderImpl::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88962)

<a id="sym-88780"></a>

## dna::ReaderImpl::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 161 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88963)

<a id="sym-88781"></a>

## dna::ReaderImpl::getNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 163 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getNeuralNetworkInputIndices(std::uint16_t netIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88964)

<a id="sym-88782"></a>

## dna::ReaderImpl::getNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 164 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getNeuralNetworkOutputIndices(std::uint16_t netIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88965)

<a id="sym-88783"></a>

## dna::ReaderImpl::getNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 165 · prototype

```
std::uint16_t dna::ReaderImpl::getNeuralNetworkLayerCount(std::uint16_t netIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88966)

<a id="sym-88784"></a>

## dna::ReaderImpl::getNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 166 · prototype

```
ActivationFunction dna::ReaderImpl::getNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88967)

<a id="sym-88785"></a>

## dna::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 167 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88968)

<a id="sym-88786"></a>

## dna::ReaderImpl::getNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 169 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88969)

<a id="sym-88787"></a>

## dna::ReaderImpl::getNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 170 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88970)

<a id="sym-88788"></a>

## dna::ReaderImpl::getRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 173 · prototype

```
std::uint16_t dna::ReaderImpl::getRBFPoseCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88971)

Комментарий исходника

```
RBFBehaviorReader methods
```

<a id="sym-88789"></a>

## dna::ReaderImpl::getRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 174 · prototype

```
StringView dna::ReaderImpl::getRBFPoseName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88972)

<a id="sym-88790"></a>

## dna::ReaderImpl::getRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 175 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88973)

<a id="sym-88791"></a>

## dna::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 176 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88974)

<a id="sym-88792"></a>

## dna::ReaderImpl::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 177 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88975)

<a id="sym-88793"></a>

## dna::ReaderImpl::getRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 178 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88976)

<a id="sym-88794"></a>

## dna::ReaderImpl::getRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 179 · prototype

```
float dna::ReaderImpl::getRBFPoseScale(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88977)

<a id="sym-88795"></a>

## dna::ReaderImpl::getRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 180 · prototype

```
std::uint16_t dna::ReaderImpl::getRBFPoseControlCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88978)

<a id="sym-88796"></a>

## dna::ReaderImpl::getRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 181 · prototype

```
StringView dna::ReaderImpl::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88979)

<a id="sym-88797"></a>

## dna::ReaderImpl::getRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 182 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88980)

<a id="sym-88798"></a>

## dna::ReaderImpl::getRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 183 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88981)

<a id="sym-88799"></a>

## dna::ReaderImpl::getRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 184 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88982)

<a id="sym-88800"></a>

## dna::ReaderImpl::getRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 185 · prototype

```
std::uint16_t dna::ReaderImpl::getRBFSolverCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88983)

<a id="sym-88801"></a>

## dna::ReaderImpl::getRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 186 · prototype

```
std::uint16_t dna::ReaderImpl::getRBFSolverIndexListCount() const
```

[Разбор связанной реализации](symbols-0089.md#sym-88984)

<a id="sym-88802"></a>

## dna::ReaderImpl::getRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 187 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88985)

<a id="sym-88803"></a>

## dna::ReaderImpl::getRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 188 · prototype

```
StringView dna::ReaderImpl::getRBFSolverName(std::uint16_t index) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88986)

<a id="sym-88804"></a>

## dna::ReaderImpl::getRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 189 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88987)

<a id="sym-88805"></a>

## dna::ReaderImpl::getRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 190 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88988)

<a id="sym-88806"></a>

## dna::ReaderImpl::getRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 191 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88989)

<a id="sym-88807"></a>

## dna::ReaderImpl::getRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 192 · prototype

```
RBFSolverType dna::ReaderImpl::getRBFSolverType(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88990)

<a id="sym-88808"></a>

## dna::ReaderImpl::getRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 193 · prototype

```
float dna::ReaderImpl::getRBFSolverRadius(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88991)

<a id="sym-88809"></a>

## dna::ReaderImpl::getRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 194 · prototype

```
AutomaticRadius dna::ReaderImpl::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88992)

<a id="sym-88810"></a>

## dna::ReaderImpl::getRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 195 · prototype

```
float dna::ReaderImpl::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88993)

<a id="sym-88811"></a>

## dna::ReaderImpl::getRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 196 · prototype

```
RBFDistanceMethod dna::ReaderImpl::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88994)

<a id="sym-88812"></a>

## dna::ReaderImpl::getRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 197 · prototype

```
RBFNormalizeMethod dna::ReaderImpl::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88995)

<a id="sym-88813"></a>

## dna::ReaderImpl::getRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 198 · prototype

```
RBFFunctionType dna::ReaderImpl::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88996)

<a id="sym-88814"></a>

## dna::ReaderImpl::getRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 199 · prototype

```
TwistAxis dna::ReaderImpl::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88997)

<a id="sym-88815"></a>

## dna::ReaderImpl::getJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 202 · prototype

```
TranslationRepresentation dna::ReaderImpl::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88998)

Комментарий исходника

```
JointBehaviorMetadataReader methods
```

<a id="sym-88816"></a>

## dna::ReaderImpl::getJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 203 · prototype

```
RotationRepresentation dna::ReaderImpl::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-88999)

<a id="sym-88817"></a>

## dna::ReaderImpl::getJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 204 · prototype

```
ScaleRepresentation dna::ReaderImpl::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

[Разбор связанной реализации](symbols-0089.md#sym-89000)

<a id="sym-88818"></a>

## dna::ReaderImpl::getTwistCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 207 · prototype

```
std::uint16_t dna::ReaderImpl::getTwistCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89001)

Комментарий исходника

```
TwistSwingBehaviorReader methods
```

<a id="sym-88819"></a>

## dna::ReaderImpl::getTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 208 · prototype

```
TwistAxis dna::ReaderImpl::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89002)

<a id="sym-88820"></a>

## dna::ReaderImpl::getTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 209 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89003)

<a id="sym-88821"></a>

## dna::ReaderImpl::getTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 210 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89004)

<a id="sym-88822"></a>

## dna::ReaderImpl::getTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 211 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getTwistBlendWeights(std::uint16_t twistIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89005)

<a id="sym-88823"></a>

## dna::ReaderImpl::getSwingCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 212 · prototype

```
std::uint16_t dna::ReaderImpl::getSwingCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89006)

<a id="sym-88824"></a>

## dna::ReaderImpl::getSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 213 · prototype

```
TwistAxis dna::ReaderImpl::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89007)

<a id="sym-88825"></a>

## dna::ReaderImpl::getSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 214 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89008)

<a id="sym-88826"></a>

## dna::ReaderImpl::getSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 215 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89009)

<a id="sym-88827"></a>

## dna::ReaderImpl::getSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 216 · prototype

```
ConstArrayView<float> dna::ReaderImpl::getSwingBlendWeights(std::uint16_t swingIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89010)

<a id="sym-88828"></a>

## dna::ReaderImpl::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 219 · prototype

```
std::uint16_t dna::ReaderImpl::getMLTypeCount() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89012)

Комментарий исходника

```
MachineLearnedBehaviorExtReader methods
```

<a id="sym-88829"></a>

## dna::ReaderImpl::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 220 · prototype

```
std::uint16_t dna::ReaderImpl::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89013)

<a id="sym-88830"></a>

## dna::ReaderImpl::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 221 · prototype

```
std::uint16_t dna::ReaderImpl::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89014)

<a id="sym-88831"></a>

## dna::ReaderImpl::getMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 222 · prototype

```
MachineLearnedBehaviorOperationType dna::ReaderImpl::getMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89015)

<a id="sym-88832"></a>

## dna::ReaderImpl::getMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 225 · prototype

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89016)

<a id="sym-88833"></a>

## dna::ReaderImpl::getMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 228 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89017)

<a id="sym-88834"></a>

## dna::ReaderImpl::getMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 231 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89018)

<a id="sym-88835"></a>

## dna::ReaderImpl::getMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 234 · prototype

```
std::uint16_t dna::ReaderImpl::getMLOperationIndexListCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89019)

<a id="sym-88836"></a>

## dna::ReaderImpl::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 235 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLOperationIndicesForLOD(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod) const
```

[Разбор связанной реализации](symbols-0090.md#sym-89020)

<a id="sym-88837"></a>

## dna::ReaderImpl::getMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 238 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLJointsInputIndices() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89021)

<a id="sym-88838"></a>

## dna::ReaderImpl::getMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 239 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLJointsOutputIndices() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89022)

<a id="sym-88839"></a>

## dna::ReaderImpl::getMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 240 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLJointsParameterKeys() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89023)

<a id="sym-88840"></a>

## dna::ReaderImpl::getMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 241 · prototype

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMLJointsParameterValues() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89024)

<a id="sym-88841"></a>

## dna::ReaderImpl::isMLExtLoaded

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 247 · prototype

```
bool dna::ReaderImpl::isMLExtLoaded() const
```

[Разбор связанной реализации](symbols-0090.md#sym-89011)

<a id="sym-88842"></a>

## dna::ReaderImpl::ReaderImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 255 · function

```
dna::ReaderImpl::ReaderImpl(MemoryResource * memRes_)
```

AST · строки 255–258

```
255 Инициализирует — : BaseImpl{memRes_}, cache{memRes_}
257 Пустое тело функции.
```

<a id="sym-88843"></a>

## dna::ReaderImpl::getFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 269 · function

```
std::uint16_t dna::ReaderImpl::getFileFormatGeneration() const
```

AST · строки 269–271

```
270 Возвращает dna.version.generation
```

<a id="sym-88844"></a>

## dna::ReaderImpl::getFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 274 · function

```
std::uint16_t dna::ReaderImpl::getFileFormatVersion() const
```

AST · строки 274–276

```
275 Возвращает dna.version.version
```

<a id="sym-88845"></a>

## dna::ReaderImpl::getName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 279 · function

```
StringView dna::ReaderImpl::getName() const
```

AST · строки 279–281

```
280 Возвращает {dna.descriptor.name.data(), dna.descriptor.name.size()}
```

<a id="sym-88846"></a>

## dna::ReaderImpl::getArchetype

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 284 · function

```
Archetype dna::ReaderImpl::getArchetype() const
```

AST · строки 284–286

```
285 Возвращает static_cast<Archetype>(dna.descriptor.archetype)
```

<a id="sym-88847"></a>

## dna::ReaderImpl::getGender

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 289 · function

```
Gender dna::ReaderImpl::getGender() const
```

AST · строки 289–291

```
290 Возвращает static_cast<Gender>(dna.descriptor.gender)
```

<a id="sym-88848"></a>

## dna::ReaderImpl::getAge

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 294 · function

```
std::uint16_t dna::ReaderImpl::getAge() const
```

AST · строки 294–296

```
295 Возвращает dna.descriptor.age
```

<a id="sym-88849"></a>

## dna::ReaderImpl::getMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 299 · function

```
std::uint32_t dna::ReaderImpl::getMetaDataCount() const
```

AST · строки 299–301

```
300 Возвращает static_cast<std::uint32_t>(dna.descriptor.metadata.size())
```

<a id="sym-88850"></a>

## dna::ReaderImpl::getMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 304 · function

```
StringView dna::ReaderImpl::getMetaDataKey(std::uint32_t index) const
```

AST · строки 304–310

```
305 Если (index < dna.descriptor.metadata.size())
306   Объявляет — const auto& key = std::get<0>(dna.descriptor.metadata[index]);
307   Возвращает {key.data(), key.size()}
309 Возвращает {}
```

<a id="sym-88851"></a>

## dna::ReaderImpl::getMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 313 · function

```
StringView dna::ReaderImpl::getMetaDataValue(const char * key) const
```

AST · строки 313–321

```
314 Перебор — for (const auto& data : dna.descriptor.metadata)
315   Если (std::get<0>(data) == key)
316     Объявляет — const auto& value = std::get<1>(data);
317     Возвращает {value.data(), value.size()}
320 Возвращает {}
```

<a id="sym-88852"></a>

## dna::ReaderImpl::getTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 324 · function

```
TranslationUnit dna::ReaderImpl::getTranslationUnit() const
```

AST · строки 324–326

```
325 Возвращает static_cast<TranslationUnit>(dna.descriptor.translationUnit)
```

<a id="sym-88853"></a>

## dna::ReaderImpl::getRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 329 · function

```
RotationUnit dna::ReaderImpl::getRotationUnit() const
```

AST · строки 329–331

```
330 Возвращает static_cast<RotationUnit>(dna.descriptor.rotationUnit)
```

<a id="sym-88854"></a>

## dna::ReaderImpl::getCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 334 · function

```
CoordinateSystem dna::ReaderImpl::getCoordinateSystem() const
```

AST · строки 334–338

```
335 Возвращает {static_cast<Direction>(dna.descriptor.coordinateSystem.xAxis), static_cast<Direction>(dna.descriptor.coordinateSystem.yAxis), static_cast<Direction>(dna.descriptor.coordinateSystem.zAxis)}
```

<a id="sym-88855"></a>

## dna::ReaderImpl::getRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 341 · function

```
RotationSequence dna::ReaderImpl::getRotationSequence() const
```

AST · строки 341–343

```
342 Возвращает dna.descriptorExt.rotationSequence
```

<a id="sym-88856"></a>

## dna::ReaderImpl::getRotationSign

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 346 · function

```
RotationSign dna::ReaderImpl::getRotationSign() const
```

AST · строки 346–348

```
347 Возвращает dna.descriptorExt.rotationSign
```

<a id="sym-88857"></a>

## dna::ReaderImpl::getFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 351 · function

```
FaceWindingOrder dna::ReaderImpl::getFaceWindingOrder() const
```

AST · строки 351–353

```
352 Возвращает dna.descriptorExt.faceWindingOrder
```

<a id="sym-88858"></a>

## dna::ReaderImpl::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 356 · function

```
std::uint16_t dna::ReaderImpl::getLODCount() const
```

AST · строки 356–358

```
357 Возвращает dna.descriptor.lodCount
```

<a id="sym-88859"></a>

## dna::ReaderImpl::getDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 361 · function

```
std::uint16_t dna::ReaderImpl::getDBMaxLOD() const
```

AST · строки 361–363

```
362 Возвращает dna.descriptor.maxLOD
```

<a id="sym-88860"></a>

## dna::ReaderImpl::getDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 366 · function

```
StringView dna::ReaderImpl::getDBComplexity() const
```

AST · строки 366–368

```
367 Возвращает {dna.descriptor.complexity.data(), dna.descriptor.complexity.size()}
```

<a id="sym-88861"></a>

## dna::ReaderImpl::getDBName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 371 · function

```
StringView dna::ReaderImpl::getDBName() const
```

AST · строки 371–373

```
372 Возвращает {dna.descriptor.dbName.data(), dna.descriptor.dbName.size()}
```

<a id="sym-88862"></a>

## dna::ReaderImpl::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 376 · function

```
std::uint16_t dna::ReaderImpl::getGUIControlCount() const
```

AST · строки 376–378

```
377 Возвращает static_cast<std::uint16_t>(dna.definition.guiControlNames.size())
```

<a id="sym-88863"></a>

## dna::ReaderImpl::getGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 381 · function

```
StringView dna::ReaderImpl::getGUIControlName(std::uint16_t index) const
```

AST · строки 381–387

```
382 Если (index < dna.definition.guiControlNames.size())
383   Объявляет — const auto& guiControlName = dna.definition.guiControlNames[index];
384   Возвращает {guiControlName.data(), guiControlName.size()}
386 Возвращает {}
```

<a id="sym-88864"></a>

## dna::ReaderImpl::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 390 · function

```
std::uint16_t dna::ReaderImpl::getRawControlCount() const
```

AST · строки 390–392

```
391 Возвращает static_cast<std::uint16_t>(dna.definition.rawControlNames.size())
```

<a id="sym-88865"></a>

## dna::ReaderImpl::getRawControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 395 · function

```
StringView dna::ReaderImpl::getRawControlName(std::uint16_t index) const
```

AST · строки 395–401

```
396 Если (index < dna.definition.rawControlNames.size())
397   Объявляет — const auto& rawControlName = dna.definition.rawControlNames[index];
398   Возвращает {rawControlName.data(), rawControlName.size()}
400 Возвращает {}
```

<a id="sym-88866"></a>

## dna::ReaderImpl::getJointCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 404 · function

```
std::uint16_t dna::ReaderImpl::getJointCount() const
```

AST · строки 404–406

```
405 Возвращает static_cast<std::uint16_t>(dna.definition.jointNames.size())
```

<a id="sym-88867"></a>

## dna::ReaderImpl::getJointName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 409 · function

```
StringView dna::ReaderImpl::getJointName(std::uint16_t index) const
```

AST · строки 409–415

```
410 Если (index < dna.definition.jointNames.size())
411   Объявляет — const auto& jointName = dna.definition.jointNames[index];
412   Возвращает {jointName.data(), jointName.size()}
414 Возвращает {}
```

<a id="sym-88868"></a>

## dna::ReaderImpl::getJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 418 · function

```
std::uint16_t dna::ReaderImpl::getJointIndexListCount() const
```

Возвращает результат dna.definition.lodJointMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–420

```
419 Возвращает dna.definition.lodJointMapping.getIndexListCount()
```

<a id="sym-88869"></a>

## dna::ReaderImpl::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 423 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodJointMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–425

```
424 Возвращает dna.definition.lodJointMapping.getIndices(lod)
```

<a id="sym-88870"></a>

## dna::ReaderImpl::getJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 428 · function

```
std::uint16_t dna::ReaderImpl::getJointParentIndex(std::uint16_t index) const
```

AST · строки 428–433

```
429 Если (index < dna.definition.jointHierarchy.size())
430   Возвращает dna.definition.jointHierarchy[index]
432 Возвращает std::numeric_limits<std::uint16_t>::max()
```

<a id="sym-88871"></a>

## dna::ReaderImpl::getBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 436 · function

```
std::uint16_t dna::ReaderImpl::getBlendShapeChannelCount() const
```

AST · строки 436–438

```
437 Возвращает static_cast<std::uint16_t>(dna.definition.blendShapeChannelNames.size())
```

<a id="sym-88872"></a>

## dna::ReaderImpl::getBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 441 · function

```
StringView dna::ReaderImpl::getBlendShapeChannelName(std::uint16_t index) const
```

AST · строки 441–447

```
442 Если (index < dna.definition.blendShapeChannelNames.size())
443   Объявляет — const auto& blendShapeName = dna.definition.blendShapeChannelNames[index];
444   Возвращает {blendShapeName.data(), blendShapeName.size()}
446 Возвращает {}
```

<a id="sym-88873"></a>

## dna::ReaderImpl::getBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 450 · function

```
std::uint16_t dna::ReaderImpl::getBlendShapeChannelIndexListCount() const
```

Возвращает результат dna.definition.lodBlendShapeMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–452

```
451 Возвращает dna.definition.lodBlendShapeMapping.getIndexListCount()
```

<a id="sym-88874"></a>

## dna::ReaderImpl::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 455 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodBlendShapeMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–457

```
456 Возвращает dna.definition.lodBlendShapeMapping.getIndices(lod)
```

<a id="sym-88875"></a>

## dna::ReaderImpl::getAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 460 · function

```
std::uint16_t dna::ReaderImpl::getAnimatedMapCount() const
```

AST · строки 460–462

```
461 Возвращает static_cast<std::uint16_t>(dna.definition.animatedMapNames.size())
```

<a id="sym-88876"></a>

## dna::ReaderImpl::getAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 465 · function

```
StringView dna::ReaderImpl::getAnimatedMapName(std::uint16_t index) const
```

AST · строки 465–471

```
466 Если (index < dna.definition.animatedMapNames.size())
467   Объявляет — const auto& animatedMapName = dna.definition.animatedMapNames[index];
468   Возвращает {animatedMapName.data(), animatedMapName.size()}
470 Возвращает {}
```

<a id="sym-88877"></a>

## dna::ReaderImpl::getAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 474 · function

```
std::uint16_t dna::ReaderImpl::getAnimatedMapIndexListCount() const
```

Возвращает результат dna.definition.lodAnimatedMapMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–476

```
475 Возвращает dna.definition.lodAnimatedMapMapping.getIndexListCount()
```

<a id="sym-88878"></a>

## dna::ReaderImpl::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 479 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodAnimatedMapMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–481

```
480 Возвращает dna.definition.lodAnimatedMapMapping.getIndices(lod)
```

<a id="sym-88879"></a>

## dna::ReaderImpl::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 484 · function

```
std::uint16_t dna::ReaderImpl::getMeshCount() const
```

AST · строки 484–486

```
485 Возвращает static_cast<std::uint16_t>(dna.definition.meshNames.size())
```

<a id="sym-88880"></a>

## dna::ReaderImpl::getMeshName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 489 · function

```
StringView dna::ReaderImpl::getMeshName(std::uint16_t index) const
```

AST · строки 489–495

```
490 Если (index < dna.definition.meshNames.size())
491   Объявляет — const auto& meshName = dna.definition.meshNames[index];
492   Возвращает {meshName.data(), meshName.size()}
494 Возвращает {}
```

<a id="sym-88881"></a>

## dna::ReaderImpl::getMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 498 · function

```
std::uint16_t dna::ReaderImpl::getMeshIndexListCount() const
```

Возвращает результат dna.definition.lodMeshMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–500

```
499 Возвращает dna.definition.lodMeshMapping.getIndexListCount()
```

<a id="sym-88882"></a>

## dna::ReaderImpl::getMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 503 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMeshIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.definition.lodMeshMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–505

```
504 Возвращает dna.definition.lodMeshMapping.getIndices(lod)
```

<a id="sym-88883"></a>

## dna::ReaderImpl::getMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 508 · function

```
std::uint16_t dna::ReaderImpl::getMeshBlendShapeChannelMappingCount() const
```

AST · строки 508–510

```
509 Возвращает static_cast<std::uint16_t>(dna.definition.meshBlendShapeChannelMapping.size())
```

<a id="sym-88884"></a>

## dna::ReaderImpl::getMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 513 · function

```
MeshBlendShapeChannelMapping dna::ReaderImpl::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

AST · строки 513–516

```
514 Объявляет — const auto mapping = dna.definition.meshBlendShapeChannelMapping.get(index);
515 Возвращает {mapping.from, mapping.to}
```

<a id="sym-88885"></a>

## dna::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 520 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

AST · строки 520–525

```
521 Если (cache.meshBlendShapeMappingIndices.getLODCount() == static_cast<std::uint16_t>(0))
522   Вызывает cache.populateMeshBlendShapeMappingIndices(this)
524 Возвращает cache.meshBlendShapeMappingIndices.getIndices(lod)
```

<a id="sym-88886"></a>

## dna::ReaderImpl::getNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 528 · function

```
Vector3 dna::ReaderImpl::getNeutralJointTranslation(std::uint16_t index) const
```

AST · строки 528–534

```
529 Объявляет — const auto& translations = dna.definition.neutralJointTranslations;
530 Если (index < translations.xs.size())
531   Возвращает {translations.xs[index], translations.ys[index], translations.zs[index]}
533 Возвращает {}
```

<a id="sym-88887"></a>

## dna::ReaderImpl::getNeutralJointTranslationXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 537 · function

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointTranslationXs() const
```

AST · строки 537–540

```
538 Объявляет — const auto& xs = dna.definition.neutralJointTranslations.xs;
539 Возвращает {xs.data(), xs.size()}
```

<a id="sym-88888"></a>

## dna::ReaderImpl::getNeutralJointTranslationYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 543 · function

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointTranslationYs() const
```

AST · строки 543–546

```
544 Объявляет — const auto& ys = dna.definition.neutralJointTranslations.ys;
545 Возвращает {ys.data(), ys.size()}
```

<a id="sym-88889"></a>

## dna::ReaderImpl::getNeutralJointTranslationZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 549 · function

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointTranslationZs() const
```

AST · строки 549–552

```
550 Объявляет — const auto& zs = dna.definition.neutralJointTranslations.zs;
551 Возвращает {zs.data(), zs.size()}
```

<a id="sym-88890"></a>

## dna::ReaderImpl::getNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 555 · function

```
Vector3 dna::ReaderImpl::getNeutralJointRotation(std::uint16_t index) const
```

AST · строки 555–561

```
556 Объявляет — const auto& rotations = dna.definition.neutralJointRotations;
557 Если (index < rotations.size())
558   Возвращает {rotations.xs[index], rotations.ys[index], rotations.zs[index]}
560 Возвращает {}
```

<a id="sym-88891"></a>

## dna::ReaderImpl::getNeutralJointRotationXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 564 · function

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointRotationXs() const
```

AST · строки 564–567

```
565 Объявляет — const auto& xs = dna.definition.neutralJointRotations.xs;
566 Возвращает {xs.data(), xs.size()}
```

<a id="sym-88892"></a>

## dna::ReaderImpl::getNeutralJointRotationYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 570 · function

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointRotationYs() const
```

AST · строки 570–573

```
571 Объявляет — const auto& ys = dna.definition.neutralJointRotations.ys;
572 Возвращает {ys.data(), ys.size()}
```

<a id="sym-88893"></a>

## dna::ReaderImpl::getNeutralJointRotationZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 576 · function

```
ConstArrayView<float> dna::ReaderImpl::getNeutralJointRotationZs() const
```

AST · строки 576–579

```
577 Объявляет — const auto& zs = dna.definition.neutralJointRotations.zs;
578 Возвращает {zs.data(), zs.size()}
```

<a id="sym-88894"></a>

## dna::ReaderImpl::getGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 582 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getGUIToRawInputIndices() const
```

AST · строки 582–585

```
583 Объявляет — const auto& inputIndices = dna.behavior.controls.conditionals.inputIndices;
584 Возвращает {inputIndices.data(), inputIndices.size()}
```

<a id="sym-88895"></a>

## dna::ReaderImpl::getGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 588 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getGUIToRawOutputIndices() const
```

AST · строки 588–591

```
589 Объявляет — const auto& outputIndices = dna.behavior.controls.conditionals.outputIndices;
590 Возвращает {outputIndices.data(), outputIndices.size()}
```

<a id="sym-88896"></a>

## dna::ReaderImpl::getGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 594 · function

```
ConstArrayView<float> dna::ReaderImpl::getGUIToRawFromValues() const
```

AST · строки 594–597

```
595 Объявляет — const auto& fromValues = dna.behavior.controls.conditionals.fromValues;
596 Возвращает {fromValues.data(), fromValues.size()}
```

<a id="sym-88897"></a>

## dna::ReaderImpl::getGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 600 · function

```
ConstArrayView<float> dna::ReaderImpl::getGUIToRawToValues() const
```

AST · строки 600–603

```
601 Объявляет — const auto& toValues = dna.behavior.controls.conditionals.toValues;
602 Возвращает {toValues.data(), toValues.size()}
```

<a id="sym-88898"></a>

## dna::ReaderImpl::getGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 606 · function

```
ConstArrayView<float> dna::ReaderImpl::getGUIToRawSlopeValues() const
```

AST · строки 606–609

```
607 Объявляет — const auto& slopeValues = dna.behavior.controls.conditionals.slopeValues;
608 Возвращает {slopeValues.data(), slopeValues.size()}
```

<a id="sym-88899"></a>

## dna::ReaderImpl::getGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 612 · function

```
ConstArrayView<float> dna::ReaderImpl::getGUIToRawCutValues() const
```

AST · строки 612–615

```
613 Объявляет — const auto& cutValues = dna.behavior.controls.conditionals.cutValues;
614 Возвращает {cutValues.data(), cutValues.size()}
```

<a id="sym-88900"></a>

## dna::ReaderImpl::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 618 · function

```
std::uint16_t dna::ReaderImpl::getPSDCount() const
```

AST · строки 618–620

```
619 Возвращает dna.behavior.controls.psdCount
```

<a id="sym-88901"></a>

## dna::ReaderImpl::getPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 623 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getPSDRowIndices() const
```

AST · строки 623–626

```
624 Объявляет — const auto& rows = dna.behavior.controls.psds.rows;
625 Возвращает {rows.data(), rows.size()}
```

<a id="sym-88902"></a>

## dna::ReaderImpl::getPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 629 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getPSDColumnIndices() const
```

AST · строки 629–632

```
630 Объявляет — const auto& columns = dna.behavior.controls.psds.columns;
631 Возвращает {columns.data(), columns.size()}
```

<a id="sym-88903"></a>

## dna::ReaderImpl::getPSDValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 635 · function

```
ConstArrayView<float> dna::ReaderImpl::getPSDValues() const
```

AST · строки 635–638

```
636 Объявляет — const auto& values = dna.behavior.controls.psds.values;
637 Возвращает {values.data(), values.size()}
```

<a id="sym-88904"></a>

## dna::ReaderImpl::getJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 641 · function

```
std::uint16_t dna::ReaderImpl::getJointRowCount() const
```

AST · строки 641–643

```
642 Возвращает dna.behavior.joints.rowCount
```

<a id="sym-88905"></a>

## dna::ReaderImpl::getJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 646 · function

```
std::uint16_t dna::ReaderImpl::getJointColumnCount() const
```

AST · строки 646–648

```
647 Возвращает dna.behavior.joints.colCount
```

<a id="sym-88906"></a>

## dna::ReaderImpl::getJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 651 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointVariableAttributeIndices(std::uint16_t lod) const
```

AST · строки 651–656

```
652 Если (cache.jointVariableAttributeIndices.getLODCount() == static_cast<std::uint16_t>(0))
653   Вызывает cache.populateJointVariableAttributeIndices(this)
655 Возвращает cache.jointVariableAttributeIndices.getIndices(lod)
```

<a id="sym-88907"></a>

## dna::ReaderImpl::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 659 · function

```
std::uint16_t dna::ReaderImpl::getJointGroupCount() const
```

AST · строки 659–661

```
660 Возвращает static_cast<std::uint16_t>(dna.behavior.joints.jointGroups.size())
```

<a id="sym-88908"></a>

## dna::ReaderImpl::getJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 664 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

AST · строки 664–670

```
665 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
666   Объявляет — const auto& lods = dna.behavior.joints.jointGroups[jointGroupIndex].lods;
667   Возвращает {lods.data(), lods.size()}
669 Возвращает {}
```

<a id="sym-88909"></a>

## dna::ReaderImpl::getJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 673 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 673–679

```
674 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
675   Объявляет — const auto& inputIndices = dna.behavior.joints.jointGroups[jointGroupIndex].inputIndices;
676   Возвращает {inputIndices.data(), inputIndices.size()}
678 Возвращает {}
```

<a id="sym-88910"></a>

## dna::ReaderImpl::getJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 682 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 682–688

```
683 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
684   Объявляет — const auto& outputIndices = dna.behavior.joints.jointGroups[jointGroupIndex].outputIndices;
685   Возвращает {outputIndices.data(), outputIndices.size()}
687 Возвращает {}
```

<a id="sym-88911"></a>

## dna::ReaderImpl::getJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 691 · function

```
ConstArrayView<float> dna::ReaderImpl::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

AST · строки 691–697

```
692 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
693   Объявляет — const auto& values = dna.behavior.joints.jointGroups[jointGroupIndex].values;
694   Возвращает {values.data(), values.size()}
696 Возвращает {}
```

<a id="sym-88912"></a>

## dna::ReaderImpl::getJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 700 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

AST · строки 700–706

```
701 Если (jointGroupIndex < dna.behavior.joints.jointGroups.size())
702   Объявляет — const auto& jointIndices = dna.behavior.joints.jointGroups[jointGroupIndex].jointIndices;
703   Возвращает {jointIndices.data(), jointIndices.size()}
705 Возвращает {}
```

<a id="sym-88913"></a>

## dna::ReaderImpl::getBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 709 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getBlendShapeChannelLODs() const
```

AST · строки 709–712

```
710 Объявляет — const auto& lods = dna.behavior.blendShapeChannels.lods;
711 Возвращает {lods.data(), lods.size()}
```

<a id="sym-88914"></a>

## dna::ReaderImpl::getBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 715 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getBlendShapeChannelInputIndices() const
```

AST · строки 715–718

```
716 Объявляет — const auto& inputIndices = dna.behavior.blendShapeChannels.inputIndices;
717 Возвращает {inputIndices.data(), inputIndices.size()}
```

<a id="sym-88915"></a>

## dna::ReaderImpl::getBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 721 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getBlendShapeChannelOutputIndices() const
```

AST · строки 721–724

```
722 Объявляет — const auto& outputIndices = dna.behavior.blendShapeChannels.outputIndices;
723 Возвращает {outputIndices.data(), outputIndices.size()}
```

<a id="sym-88916"></a>

## dna::ReaderImpl::getAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 727 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getAnimatedMapLODs() const
```

AST · строки 727–730

```
728 Объявляет — const auto& lods = dna.behavior.animatedMaps.lods;
729 Возвращает {lods.data(), lods.size()}
```

<a id="sym-88917"></a>

## dna::ReaderImpl::getAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 733 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getAnimatedMapInputIndices() const
```

AST · строки 733–736

```
734 Объявляет — const auto& inputIndices = dna.behavior.animatedMaps.conditionals.inputIndices;
735 Возвращает {inputIndices.data(), inputIndices.size()}
```

<a id="sym-88918"></a>

## dna::ReaderImpl::getAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 739 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getAnimatedMapOutputIndices() const
```

AST · строки 739–742

```
740 Объявляет — const auto& outputIndices = dna.behavior.animatedMaps.conditionals.outputIndices;
741 Возвращает {outputIndices.data(), outputIndices.size()}
```

<a id="sym-88919"></a>

## dna::ReaderImpl::getAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 745 · function

```
ConstArrayView<float> dna::ReaderImpl::getAnimatedMapFromValues() const
```

AST · строки 745–748

```
746 Объявляет — const auto& fromValues = dna.behavior.animatedMaps.conditionals.fromValues;
747 Возвращает {fromValues.data(), fromValues.size()}
```

<a id="sym-88920"></a>

## dna::ReaderImpl::getAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 751 · function

```
ConstArrayView<float> dna::ReaderImpl::getAnimatedMapToValues() const
```

AST · строки 751–754

```
752 Объявляет — const auto& toValues = dna.behavior.animatedMaps.conditionals.toValues;
753 Возвращает {toValues.data(), toValues.size()}
```

<a id="sym-88921"></a>

## dna::ReaderImpl::getAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 757 · function

```
ConstArrayView<float> dna::ReaderImpl::getAnimatedMapSlopeValues() const
```

AST · строки 757–760

```
758 Объявляет — const auto& slopeValues = dna.behavior.animatedMaps.conditionals.slopeValues;
759 Возвращает {slopeValues.data(), slopeValues.size()}
```

<a id="sym-88922"></a>

## dna::ReaderImpl::getAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 763 · function

```
ConstArrayView<float> dna::ReaderImpl::getAnimatedMapCutValues() const
```

AST · строки 763–766

```
764 Объявляет — const auto& cutValues = dna.behavior.animatedMaps.conditionals.cutValues;
765 Возвращает {cutValues.data(), cutValues.size()}
```

<a id="sym-88923"></a>

## dna::ReaderImpl::getVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 769 · function

```
std::uint32_t dna::ReaderImpl::getVertexPositionCount(std::uint16_t meshIndex) const
```

AST · строки 769–774

```
770 Если (meshIndex < dna.geometry.meshes.size())
771   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].positions.xs.size())
773 Возвращает 0u
```

<a id="sym-88924"></a>

## dna::ReaderImpl::getVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 777 · function

```
Position dna::ReaderImpl::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 777–785

```
778 Если (meshIndex < dna.geometry.meshes.size())
779   Объявляет — const auto& positions = dna.geometry.meshes[meshIndex].positions;
780   Если (vertexIndex < positions.size())
781     Возвращает {positions.xs[vertexIndex], positions.ys[vertexIndex], positions.zs[vertexIndex]}
784 Возвращает {}
```

<a id="sym-88925"></a>

## dna::ReaderImpl::getVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 788 · function

```
ConstArrayView<float> dna::ReaderImpl::getVertexPositionXs(std::uint16_t meshIndex) const
```

AST · строки 788–794

```
789 Если (meshIndex < dna.geometry.meshes.size())
790   Объявляет — const auto& xPositions = dna.geometry.meshes[meshIndex].positions.xs;
791   Возвращает {xPositions.data(), xPositions.size()}
793 Возвращает {}
```

<a id="sym-88926"></a>

## dna::ReaderImpl::getVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 797 · function

```
ConstArrayView<float> dna::ReaderImpl::getVertexPositionYs(std::uint16_t meshIndex) const
```

AST · строки 797–803

```
798 Если (meshIndex < dna.geometry.meshes.size())
799   Объявляет — const auto& yPositions = dna.geometry.meshes[meshIndex].positions.ys;
800   Возвращает {yPositions.data(), yPositions.size()}
802 Возвращает {}
```

<a id="sym-88927"></a>

## dna::ReaderImpl::getVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 806 · function

```
ConstArrayView<float> dna::ReaderImpl::getVertexPositionZs(std::uint16_t meshIndex) const
```

AST · строки 806–812

```
807 Если (meshIndex < dna.geometry.meshes.size())
808   Объявляет — const auto& zPositions = dna.geometry.meshes[meshIndex].positions.zs;
809   Возвращает {zPositions.data(), zPositions.size()}
811 Возвращает {}
```

<a id="sym-88928"></a>

## dna::ReaderImpl::getVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 815 · function

```
std::uint32_t dna::ReaderImpl::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

AST · строки 815–820

```
816 Если (meshIndex < dna.geometry.meshes.size())
817   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].textureCoordinates.us.size())
819 Возвращает 0u
```

<a id="sym-88929"></a>

## dna::ReaderImpl::getVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 823 · function

```
TextureCoordinate dna::ReaderImpl::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

AST · строки 823–832

```
825 Если (meshIndex < dna.geometry.meshes.size())
826   Объявляет — const auto& textureCoordinates = dna.geometry.meshes[meshIndex].textureCoordinates;
827   Если (textureCoordinateIndex < textureCoordinates.size())
828     Возвращает {textureCoordinates.us[textureCoordinateIndex], textureCoordinates.vs[textureCoordinateIndex]}
831 Возвращает {}
```

<a id="sym-88930"></a>

## dna::ReaderImpl::getVertexTextureCoordinateUs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 835 · function

```
ConstArrayView<float> dna::ReaderImpl::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

AST · строки 835–840

```
836 Если (meshIndex < dna.geometry.meshes.size())
837   Возвращает dna.geometry.meshes[meshIndex].textureCoordinates.us
839 Возвращает {}
```

<a id="sym-88931"></a>

## dna::ReaderImpl::getVertexTextureCoordinateVs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 843 · function

```
ConstArrayView<float> dna::ReaderImpl::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

AST · строки 843–848

```
844 Если (meshIndex < dna.geometry.meshes.size())
845   Возвращает dna.geometry.meshes[meshIndex].textureCoordinates.vs
847 Возвращает {}
```

<a id="sym-88932"></a>

## dna::ReaderImpl::getVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 851 · function

```
std::uint32_t dna::ReaderImpl::getVertexNormalCount(std::uint16_t meshIndex) const
```

AST · строки 851–856

```
852 Если (meshIndex < dna.geometry.meshes.size())
853   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].normals.xs.size())
855 Возвращает 0u
```

<a id="sym-88933"></a>

## dna::ReaderImpl::getVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 859 · function

```
Normal dna::ReaderImpl::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

AST · строки 859–867

```
860 Если (meshIndex < dna.geometry.meshes.size())
861   Объявляет — const auto& normals = dna.geometry.meshes[meshIndex].normals;
862   Если (normalIndex < normals.size())
863     Возвращает {normals.xs[normalIndex], normals.ys[normalIndex], normals.zs[normalIndex]}
866 Возвращает {}
```

<a id="sym-88934"></a>

## dna::ReaderImpl::getVertexNormalXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 870 · function

```
ConstArrayView<float> dna::ReaderImpl::getVertexNormalXs(std::uint16_t meshIndex) const
```

AST · строки 870–876

```
871 Если (meshIndex < dna.geometry.meshes.size())
872   Объявляет — const auto& xNormals = dna.geometry.meshes[meshIndex].normals.xs;
873   Возвращает {xNormals.data(), xNormals.size()}
875 Возвращает {}
```

<a id="sym-88935"></a>

## dna::ReaderImpl::getVertexNormalYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 879 · function

```
ConstArrayView<float> dna::ReaderImpl::getVertexNormalYs(std::uint16_t meshIndex) const
```

AST · строки 879–885

```
880 Если (meshIndex < dna.geometry.meshes.size())
881   Объявляет — const auto& yNormals = dna.geometry.meshes[meshIndex].normals.ys;
882   Возвращает {yNormals.data(), yNormals.size()}
884 Возвращает {}
```

<a id="sym-88936"></a>

## dna::ReaderImpl::getVertexNormalZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 888 · function

```
ConstArrayView<float> dna::ReaderImpl::getVertexNormalZs(std::uint16_t meshIndex) const
```

AST · строки 888–894

```
889 Если (meshIndex < dna.geometry.meshes.size())
890   Объявляет — const auto& zNormals = dna.geometry.meshes[meshIndex].normals.zs;
891   Возвращает {zNormals.data(), zNormals.size()}
893 Возвращает {}
```

<a id="sym-88937"></a>

## dna::ReaderImpl::getFaceCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 897 · function

```
std::uint32_t dna::ReaderImpl::getFaceCount(std::uint16_t meshIndex) const
```

AST · строки 897–902

```
898 Если (meshIndex < dna.geometry.meshes.size())
899   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].faces.size())
901 Возвращает 0u
```

<a id="sym-88938"></a>

## dna::ReaderImpl::getFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 905 · function

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

AST · строки 905–913

```
907 Объявляет — const auto& meshes = dna.geometry.meshes;
908 Если ((meshIndex < meshes.size()) && (faceIndex < meshes[meshIndex].faces.size()))
909   Объявляет — const auto& layoutIndices = meshes[meshIndex].faces[faceIndex].layoutIndices;
910   Возвращает {layoutIndices.data(), layoutIndices.size()}
912 Возвращает {}
```

<a id="sym-88939"></a>

## dna::ReaderImpl::getVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 916 · function

```
std::uint32_t dna::ReaderImpl::getVertexLayoutCount(std::uint16_t meshIndex) const
```

AST · строки 916–921

```
917 Если (meshIndex < dna.geometry.meshes.size())
918   Возвращает static_cast<std::uint32_t>(dna.geometry.meshes[meshIndex].layouts.positions.size())
920 Возвращает 0u
```

<a id="sym-88940"></a>

## dna::ReaderImpl::getVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 924 · function

```
VertexLayout dna::ReaderImpl::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

AST · строки 924–932

```
925 Если (meshIndex < dna.geometry.meshes.size())
926   Объявляет — const auto& layouts = dna.geometry.meshes[meshIndex].layouts;
927   Если (layoutIndex < layouts.size())
928     Возвращает {layouts.positions[layoutIndex], layouts.textureCoordinates[layoutIndex], layouts.normals[layoutIndex]}
931 Возвращает {}
```

<a id="sym-88941"></a>

## dna::ReaderImpl::getVertexLayoutPositionIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 935 · function

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

AST · строки 935–941

```
936 Если (meshIndex < dna.geometry.meshes.size())
937   Объявляет — const auto& positions = dna.geometry.meshes[meshIndex].layouts.positions;
938   Возвращает {positions.data(), positions.size()}
940 Возвращает {}
```

<a id="sym-88942"></a>

## dna::ReaderImpl::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 945 · function

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

AST · строки 945–951

```
946 Если (meshIndex < dna.geometry.meshes.size())
947   Объявляет — const auto& textureCoordinated = dna.geometry.meshes[meshIndex].layouts.textureCoordinates;
948   Возвращает {textureCoordinated.data(), textureCoordinated.size()}
950 Возвращает {}
```

<a id="sym-88943"></a>

## dna::ReaderImpl::getVertexLayoutNormalIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 954 · function

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

AST · строки 954–960

```
955 Если (meshIndex < dna.geometry.meshes.size())
956   Объявляет — const auto& normals = dna.geometry.meshes[meshIndex].layouts.normals;
957   Возвращает {normals.data(), normals.size()}
959 Возвращает {}
```

<a id="sym-88944"></a>

## dna::ReaderImpl::getMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 963 · function

```
std::uint16_t dna::ReaderImpl::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

AST · строки 963–968

```
964 Если (meshIndex < dna.geometry.meshes.size())
965   Возвращает dna.geometry.meshes[meshIndex].maximumInfluencePerVertex
967 Возвращает {}
```

<a id="sym-88945"></a>

## dna::ReaderImpl::getSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 971 · function

```
std::uint32_t dna::ReaderImpl::getSkinWeightsCount(std::uint16_t meshIndex) const
```

AST · строки 971–977

```
972 Объявляет — const auto& meshes = dna.geometry.meshes;
973 Если (meshIndex < meshes.size())
974   Возвращает static_cast<std::uint32_t>(meshes[meshIndex].skinWeights.size())
976 Возвращает {}
```

<a id="sym-88946"></a>

## dna::ReaderImpl::getSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 980 · function

```
ConstArrayView<float> dna::ReaderImpl::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 980–988

```
982 Объявляет — const auto& meshes = dna.geometry.meshes;
983 Если ((meshIndex < meshes.size()) && (vertexIndex < meshes[meshIndex].skinWeights.size()))
984   Объявляет — const auto& weights = meshes[meshIndex].skinWeights[vertexIndex].weights;
985   Возвращает {weights.data(), weights.size()}
987 Возвращает {}
```

<a id="sym-88947"></a>

## dna::ReaderImpl::getSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 991 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

AST · строки 991–999

```
993 Объявляет — const auto& meshes = dna.geometry.meshes;
994 Если ((meshIndex < meshes.size()) && (vertexIndex < meshes[meshIndex].skinWeights.size()))
995   Объявляет — const auto& jointIndices = meshes[meshIndex].skinWeights[vertexIndex].jointIndices;
996   Возвращает {jointIndices.data(), jointIndices.size()}
998 Возвращает {}
```

<a id="sym-88948"></a>

## dna::ReaderImpl::getBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1002 · function

```
std::uint16_t dna::ReaderImpl::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

AST · строки 1002–1007

```
1003 Если (meshIndex < dna.geometry.meshes.size())
1004   Возвращает static_cast<std::uint16_t>(dna.geometry.meshes[meshIndex].blendShapeTargets.size())
1006 Возвращает {}
```

<a id="sym-88949"></a>

## dna::ReaderImpl::getBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1010 · function

```
std::uint16_t dna::ReaderImpl::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1010–1017

```
1012 Объявляет — const auto& meshes = dna.geometry.meshes;
1013 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1014   Возвращает meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].blendShapeChannelIndex
1016 Возвращает {}
```

<a id="sym-88950"></a>

## dna::ReaderImpl::getBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1020 · function

```
std::uint32_t dna::ReaderImpl::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1020–1027

```
1022 Объявляет — const auto& meshes = dna.geometry.meshes;
1023 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1024   Возвращает static_cast<std::uint32_t>(meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.xs.size())
1026 Возвращает {}
```

<a id="sym-88951"></a>

## dna::ReaderImpl::getBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1030 · function

```
Delta dna::ReaderImpl::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

AST · строки 1030–1040

```
1033 Объявляет — const auto& meshes = dna.geometry.meshes;
1034 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()) && (deltaIndex < meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.size()))
1036   Объявляет — const auto& deltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas;
1037   Возвращает {deltas.xs[deltaIndex], deltas.ys[deltaIndex], deltas.zs[deltaIndex]}
1039 Возвращает {}
```

<a id="sym-88952"></a>

## dna::ReaderImpl::getBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1043 · function

```
ConstArrayView<float> dna::ReaderImpl::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1043–1051

```
1045 Объявляет — const auto& meshes = dna.geometry.meshes;
1046 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1047   Объявляет — const auto& xDeltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.xs;
1048   Возвращает {xDeltas.data(), xDeltas.size()}
1050 Возвращает {}
```

<a id="sym-88953"></a>

## dna::ReaderImpl::getBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1054 · function

```
ConstArrayView<float> dna::ReaderImpl::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1054–1062

```
1056 Объявляет — const auto& meshes = dna.geometry.meshes;
1057 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1058   Объявляет — const auto& yDeltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.ys;
1059   Возвращает {yDeltas.data(), yDeltas.size()}
1061 Возвращает {}
```

<a id="sym-88954"></a>

## dna::ReaderImpl::getBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1065 · function

```
ConstArrayView<float> dna::ReaderImpl::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1065–1073

```
1067 Объявляет — const auto& meshes = dna.geometry.meshes;
1068 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1069   Объявляет — const auto& zDeltas = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].deltas.zs;
1070   Возвращает {zDeltas.data(), zDeltas.size()}
1072 Возвращает {}
```

<a id="sym-88955"></a>

## dna::ReaderImpl::getBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1077 · function

```
ConstArrayView<std::uint32_t> dna::ReaderImpl::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

AST · строки 1077–1084

```
1078 Объявляет — const auto& meshes = dna.geometry.meshes;
1079 Если ((meshIndex < meshes.size()) && (blendShapeTargetIndex < meshes[meshIndex].blendShapeTargets.size()))
1080   Объявляет — const auto& vertexIndices = meshes[meshIndex].blendShapeTargets[blendShapeTargetIndex].vertexIndices;
1081   Возвращает {vertexIndices.data(), vertexIndices.size()}
1083 Возвращает {}
```

<a id="sym-88956"></a>

## dna::ReaderImpl::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1087 · function

```
std::uint16_t dna::ReaderImpl::getMLControlCount() const
```

AST · строки 1087–1089

```
1088 Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehavior.mlControlNames.size())
```

<a id="sym-88957"></a>

## dna::ReaderImpl::getMLControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1092 · function

```
StringView dna::ReaderImpl::getMLControlName(std::uint16_t index) const
```

AST · строки 1092–1098

```
1093 Если (index < dna.machineLearnedBehavior.mlControlNames.size())
1094   Объявляет — const auto& mlControlName = dna.machineLearnedBehavior.mlControlNames[index];
1095   Возвращает {mlControlName.data(), mlControlName.size()}
1097 Возвращает {}
```

<a id="sym-88958"></a>

## dna::ReaderImpl::getNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1101 · function

```
std::uint16_t dna::ReaderImpl::getNeuralNetworkCount() const
```

AST · строки 1101–1103

```
1102 Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehavior.neuralNetworks.size())
```

<a id="sym-88959"></a>

## dna::ReaderImpl::getNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1106 · function

```
std::uint16_t dna::ReaderImpl::getNeuralNetworkIndexListCount() const
```

Возвращает результат dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1108

```
1107 Возвращает dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndexListCount()
```

<a id="sym-88960"></a>

## dna::ReaderImpl::getNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1111 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1113

```
1112 Возвращает dna.machineLearnedBehavior.lodNeuralNetworkMapping.getIndices(lod)
```

<a id="sym-88961"></a>

## dna::ReaderImpl::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1116 · function

```
std::uint16_t dna::ReaderImpl::getMeshRegionCount(std::uint16_t meshIndex) const
```

AST · строки 1116–1121

```
1117 Если (meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.size())
1118   Возвращает static_cast<std::uint16_t>(dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex].size())
1120 Возвращает {}
```

<a id="sym-88962"></a>

## dna::ReaderImpl::getMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1124 · function

```
StringView dna::ReaderImpl::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

AST · строки 1124–1130

```
1125 Если ((meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames.size()) && (regionIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex].size()))
1127   Возвращает StringView{dna.machineLearnedBehavior.neuralNetworkToMeshRegion.regionNames[meshIndex][regionIndex]}
1129 Возвращает {}
```

<a id="sym-88963"></a>

## dna::ReaderImpl::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1134 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

AST · строки 1134–1143

```
1135 Если (meshIndex < dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices.size())
1136   Объявляет — const auto& mesh = dna.machineLearnedBehavior.neuralNetworkToMeshRegion.indices[meshIndex];
1137   Если (regionIndex < mesh.size())
1138     Объявляет — const auto& region = mesh[regionIndex];
1139     Возвращает {region.data(), region.size()}
1142 Возвращает {}
```

<a id="sym-88964"></a>

## dna::ReaderImpl::getNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1146 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getNeuralNetworkInputIndices(std::uint16_t netIndex) const
```

AST · строки 1146–1152

```
1147 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1148 Если (netIndex < neuralNets.size())
1149   Возвращает ConstArrayView<std::uint16_t>{neuralNets[netIndex].inputIndices}
1151 Возвращает {}
```

<a id="sym-88965"></a>

## dna::ReaderImpl::getNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1155 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getNeuralNetworkOutputIndices(std::uint16_t netIndex) const
```

AST · строки 1155–1161

```
1156 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1157 Если (netIndex < neuralNets.size())
1158   Возвращает ConstArrayView<std::uint16_t>{neuralNets[netIndex].outputIndices}
1160 Возвращает {}
```

<a id="sym-88966"></a>

## dna::ReaderImpl::getNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1164 · function

```
std::uint16_t dna::ReaderImpl::getNeuralNetworkLayerCount(std::uint16_t netIndex) const
```

AST · строки 1164–1170

```
1165 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1166 Если (netIndex < neuralNets.size())
1167   Возвращает static_cast<std::uint16_t>(neuralNets[netIndex].layers.size())
1169 Возвращает {}
```

<a id="sym-88967"></a>

## dna::ReaderImpl::getNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1173 · function

```
ActivationFunction dna::ReaderImpl::getNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1173–1180

```
1175 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1176 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1177   Возвращает static_cast<ActivationFunction>(neuralNets[netIndex].layers[layerIndex].activationFunction.functionId)
1179 Возвращает {}
```

<a id="sym-88968"></a>

## dna::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1184 · function

```
ConstArrayView<float> dna::ReaderImpl::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1184–1191

```
1186 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1187 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1188   Возвращает ConstArrayView<float>{neuralNets[netIndex].layers[layerIndex].activationFunction.parameters}
1190 Возвращает {}
```

<a id="sym-88969"></a>

## dna::ReaderImpl::getNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1194 · function

```
ConstArrayView<float> dna::ReaderImpl::getNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1194–1201

```
1196 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1197 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1198   Возвращает ConstArrayView<float>{neuralNets[netIndex].layers[layerIndex].biases}
1200 Возвращает {}
```

<a id="sym-88970"></a>

## dna::ReaderImpl::getNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1204 · function

```
ConstArrayView<float> dna::ReaderImpl::getNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

AST · строки 1204–1211

```
1206 Объявляет — const auto& neuralNets = dna.machineLearnedBehavior.neuralNetworks;
1207 Если ((netIndex < neuralNets.size()) && (layerIndex < neuralNets[netIndex].layers.size()))
1208   Возвращает ConstArrayView<float>{neuralNets[netIndex].layers[layerIndex].weights}
1210 Возвращает {}
```

<a id="sym-88971"></a>

## dna::ReaderImpl::getRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1214 · function

```
std::uint16_t dna::ReaderImpl::getRBFPoseCount() const
```

AST · строки 1214–1216

```
1215 Возвращает static_cast<std::uint16_t>(dna.rbfBehavior.poses.size())
```

<a id="sym-88972"></a>

## dna::ReaderImpl::getRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1219 · function

```
StringView dna::ReaderImpl::getRBFPoseName(std::uint16_t poseIndex) const
```

AST · строки 1219–1225

```
1220 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1221 Если (poseIndex < poses.size())
1222   Возвращает poses[poseIndex].name
1224 Возвращает {}
```

<a id="sym-88973"></a>

## dna::ReaderImpl::getRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1228 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 1228–1237

```
1229 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1230 Если (poseIndex < poses.size())
1231   Если (cache.rbfPoseJointOutputIndices.size() == 0)
1232     Вызывает cache.populateRBFPoseJointOutputIndices(this)
1234   Возвращает cache.rbfPoseJointOutputIndices[poseIndex]
1236 Возвращает {}
```

<a id="sym-88974"></a>

## dna::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1241 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 1241–1250

```
1242 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1243 Если (poseIndex < poses.size())
1244   Если (cache.rbfBlendShapeChannelOutputIndices.size() == 0)
1245     Вызывает cache.populateRBFBlendShapeOutputIndices(this)
1247   Возвращает cache.rbfBlendShapeChannelOutputIndices[poseIndex]
1249 Возвращает {}
```

<a id="sym-88975"></a>

## dna::ReaderImpl::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1253 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

AST · строки 1253–1262

```
1254 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1255 Если (poseIndex < poses.size())
1256   Если (cache.rbfAnimatedMapOutputIndices.size() == 0)
1257     Вызывает cache.populateRBFAnimatedMapOutputIndices(this)
1259   Возвращает cache.rbfAnimatedMapOutputIndices[poseIndex]
1261 Возвращает {}
```

<a id="sym-88976"></a>

## dna::ReaderImpl::getRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1265 · function

```
ConstArrayView<float> dna::ReaderImpl::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

AST · строки 1265–1274

```
1266 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1267 Если (poseIndex < poses.size())
1268   Если (cache.rbfPoseJointOutputValues.size() == 0)
1269     Вызывает cache.populateRBFPoseJointOutputValues(this)
1271   Возвращает cache.rbfPoseJointOutputValues[poseIndex]
1273 Возвращает {}
```

<a id="sym-88977"></a>

## dna::ReaderImpl::getRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1277 · function

```
float dna::ReaderImpl::getRBFPoseScale(std::uint16_t poseIndex) const
```

AST · строки 1277–1283

```
1278 Объявляет — const auto& poses = dna.rbfBehavior.poses;
1279 Если (poseIndex < poses.size())
1280   Возвращает poses[poseIndex].scale
1282 Возвращает 0.0f
```

<a id="sym-88978"></a>

## dna::ReaderImpl::getRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1286 · function

```
std::uint16_t dna::ReaderImpl::getRBFPoseControlCount() const
```

AST · строки 1286–1288

```
1287 Возвращает static_cast<std::uint16_t>(dna.rbfBehaviorExt.poseControlNames.size())
```

<a id="sym-88979"></a>

## dna::ReaderImpl::getRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1291 · function

```
StringView dna::ReaderImpl::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

AST · строки 1291–1297

```
1292 Если (poseControlIndex < dna.rbfBehaviorExt.poseControlNames.size())
1293   Объявляет — const auto& poseControlName = dna.rbfBehaviorExt.poseControlNames[poseControlIndex];
1294   Возвращает {poseControlName.data(), poseControlName.size()}
1296 Возвращает {}
```

<a id="sym-88980"></a>

## dna::ReaderImpl::getRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1300 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 1300–1306

```
1301 Объявляет — const auto& poses = dna.rbfBehaviorExt.poses;
1302 Если (poseIndex < poses.size())
1303   Возвращает poses[poseIndex].inputControlIndices
1305 Возвращает {}
```

<a id="sym-88981"></a>

## dna::ReaderImpl::getRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1309 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

AST · строки 1309–1315

```
1310 Объявляет — const auto& poses = dna.rbfBehaviorExt.poses;
1311 Если (poseIndex < poses.size())
1312   Возвращает poses[poseIndex].outputControlIndices
1314 Возвращает {}
```

<a id="sym-88982"></a>

## dna::ReaderImpl::getRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1318 · function

```
ConstArrayView<float> dna::ReaderImpl::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

AST · строки 1318–1324

```
1319 Объявляет — const auto& poses = dna.rbfBehaviorExt.poses;
1320 Если (poseIndex < poses.size())
1321   Возвращает poses[poseIndex].outputControlWeights
1323 Возвращает {}
```

<a id="sym-88983"></a>

## dna::ReaderImpl::getRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1327 · function

```
std::uint16_t dna::ReaderImpl::getRBFSolverCount() const
```

AST · строки 1327–1329

```
1328 Возвращает static_cast<std::uint16_t>(dna.rbfBehavior.solvers.size())
```

<a id="sym-88984"></a>

## dna::ReaderImpl::getRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1332 · function

```
std::uint16_t dna::ReaderImpl::getRBFSolverIndexListCount() const
```

Возвращает результат dna.rbfBehavior.lodSolverMapping.getIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1332–1334

```
1333 Возвращает dna.rbfBehavior.lodSolverMapping.getIndexListCount()
```

<a id="sym-88985"></a>

## dna::ReaderImpl::getRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1337 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат dna.rbfBehavior.lodSolverMapping.getIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1337–1339

```
1338 Возвращает dna.rbfBehavior.lodSolverMapping.getIndices(lod)
```

<a id="sym-88986"></a>

## dna::ReaderImpl::getRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1342 · function

```
StringView dna::ReaderImpl::getRBFSolverName(std::uint16_t solverIndex) const
```

AST · строки 1342–1347

```
1343 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1344   Возвращает dna.rbfBehavior.solvers[solverIndex].name
1346 Возвращает {}
```

<a id="sym-88987"></a>

## dna::ReaderImpl::getRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1350 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

AST · строки 1350–1355

```
1351 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1352   Возвращает dna.rbfBehavior.solvers[solverIndex].rawControlIndices
1354 Возвращает {}
```

<a id="sym-88988"></a>

## dna::ReaderImpl::getRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1358 · function

```
ConstArrayView<std::uint16_t> dna::ReaderImpl::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

AST · строки 1358–1363

```
1359 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1360   Возвращает dna.rbfBehavior.solvers[solverIndex].poseIndices
1362 Возвращает {}
```

<a id="sym-88989"></a>

## dna::ReaderImpl::getRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1366 · function

```
ConstArrayView<float> dna::ReaderImpl::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

AST · строки 1366–1371

```
1367 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1368   Возвращает dna.rbfBehavior.solvers[solverIndex].rawControlValues
1370 Возвращает {}
```

<a id="sym-88990"></a>

## dna::ReaderImpl::getRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1374 · function

```
RBFSolverType dna::ReaderImpl::getRBFSolverType(std::uint16_t solverIndex) const
```

AST · строки 1374–1379

```
1375 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1376   Возвращает static_cast<RBFSolverType>(dna.rbfBehavior.solvers[solverIndex].solverType)
1378 Возвращает {}
```

<a id="sym-88991"></a>

## dna::ReaderImpl::getRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1382 · function

```
float dna::ReaderImpl::getRBFSolverRadius(std::uint16_t solverIndex) const
```

AST · строки 1382–1387

```
1383 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1384   Возвращает dna.rbfBehavior.solvers[solverIndex].radius
1386 Возвращает 0.0f
```

<a id="sym-88992"></a>

## dna::ReaderImpl::getRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1390 · function

```
AutomaticRadius dna::ReaderImpl::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

AST · строки 1390–1395

```
1391 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1392   Возвращает static_cast<AutomaticRadius>(dna.rbfBehavior.solvers[solverIndex].automaticRadius)
1394 Возвращает {}
```

<a id="sym-88993"></a>

## dna::ReaderImpl::getRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1398 · function

```
float dna::ReaderImpl::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

AST · строки 1398–1403

```
1399 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1400   Возвращает dna.rbfBehavior.solvers[solverIndex].weightThreshold
1402 Возвращает 0.0f
```

<a id="sym-88994"></a>

## dna::ReaderImpl::getRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1406 · function

```
RBFDistanceMethod dna::ReaderImpl::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

AST · строки 1406–1411

```
1407 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1408   Возвращает static_cast<RBFDistanceMethod>(dna.rbfBehavior.solvers[solverIndex].distanceMethod)
1410 Возвращает {}
```

<a id="sym-88995"></a>

## dna::ReaderImpl::getRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1414 · function

```
RBFNormalizeMethod dna::ReaderImpl::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

AST · строки 1414–1419

```
1415 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1416   Возвращает static_cast<RBFNormalizeMethod>(dna.rbfBehavior.solvers[solverIndex].normalizeMethod)
1418 Возвращает {}
```

<a id="sym-88996"></a>

## dna::ReaderImpl::getRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1422 · function

```
RBFFunctionType dna::ReaderImpl::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

AST · строки 1422–1427

```
1423 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1424   Возвращает static_cast<RBFFunctionType>(dna.rbfBehavior.solvers[solverIndex].functionType)
1426 Возвращает {}
```

<a id="sym-88997"></a>

## dna::ReaderImpl::getRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1430 · function

```
TwistAxis dna::ReaderImpl::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

AST · строки 1430–1435

```
1431 Если (dna.rbfBehavior.solvers.size() > solverIndex)
1432   Возвращает static_cast<TwistAxis>(dna.rbfBehavior.solvers[solverIndex].twistAxis)
1434 Возвращает {}
```

<a id="sym-88998"></a>

## dna::ReaderImpl::getJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1438 · function

```
TranslationRepresentation dna::ReaderImpl::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

AST · строки 1438–1443

```
1439 Если (dna.jointBehaviorMetadata.jointRepresentations.size() > jointIndex)
1440   Возвращает static_cast<TranslationRepresentation>(dna.jointBehaviorMetadata.jointRepresentations[jointIndex].translation)
1442 Возвращает {}
```

<a id="sym-88999"></a>

## dna::ReaderImpl::getJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1446 · function

```
RotationRepresentation dna::ReaderImpl::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

AST · строки 1446–1451

```
1447 Если (dna.jointBehaviorMetadata.jointRepresentations.size() > jointIndex)
1448   Возвращает static_cast<RotationRepresentation>(dna.jointBehaviorMetadata.jointRepresentations[jointIndex].rotation)
1450 Возвращает {}
```

<a id="sym-89000"></a>

## dna::ReaderImpl::getJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/dna/ReaderImpl.h, строка 1454 · function

```
ScaleRepresentation dna::ReaderImpl::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

AST · строки 1454–1459

```
1455 Если (dna.jointBehaviorMetadata.jointRepresentations.size() > jointIndex)
1456   Возвращает static_cast<ScaleRepresentation>(dna.jointBehaviorMetadata.jointRepresentations[jointIndex].scale)
1458 Возвращает {}
```

