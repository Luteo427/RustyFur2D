# Записи 188001–189000

[По модулям](README.md) · [Предыдущий том](symbols-0188.md) · [Следующий том](symbols-0190.md)

<a id="sym-188001"></a>

## DataprepSelectionSystemUtils::DoFiltering

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 16 · function

```
void DataprepSelectionSystemUtils::DoFiltering(const FilterClass & Filter,const FetcherClass & Fetcher,const TArrayView<UObject * const> & Objects,TFunctionRef<void (int32 Index,bool bFetchSucceded,const FetchedDataType & FetchedData)> FilteringFunction)
```

AST · строки 16–74

```
18 Если ( Filter.IsThreadSafe() && Fetcher.IsThreadSafe() && bool( Fetcher.GetClass()->ClassFlags & CLASS_Native ) )
20   Вызывает ParallelFor( Objects.Num(), [&Fetcher, &Objects, &FilteringFunction](int32 Index) { bool bFetchSucceded = false; const FetchedDataType FetchedData = Fetcher.Fetch_Implementation( Objects[Index], bFetchSucceded ); FilteringFunction( Index, bFetchSucceded, FetchedData ); })
28 Иначе
28   Если ( Filter.IsThreadSafe() )
30     Объявляет — TArray< TPair< bool, FetchedDataType > > FetcherResults;
31     Вызывает FetcherResults.Reserve( Objects.Num() )
32     Перебор — for ( const UObject* Object : Objects )
34       Объявляет — bool bFetchSucceded = false;
35       Объявляет — const FetchedDataType FetchedData = Fetcher.Fetch( Object, bFetchSucceded );
36       Вызывает FetcherResults.Emplace( bFetchSucceded, FetchedData )
39     Вызывает ParallelFor( Objects.Num(), [&FetcherResults, &FilteringFunction](int32 Index) { const TPair< bool, FetchedDataType >& FetcherResult = FetcherResults[Index]; FilteringFunction( Index, FetcherResult.Key, FetcherResult.Value ); })
46   Иначе
46     Если ( Fetcher.IsThreadSafe() && bool( Fetcher.GetClass()->ClassFlags & CLASS_Native ) )
48       Объявляет — TArray< TPair< bool, FetchedDataType > > FetcherResults;
49       Вызывает FetcherResults.AddZeroed( Objects.Num() )
51       Вызывает ParallelFor( Objects.Num(), [&Fetcher, &Objects, &FetcherResults](int32 Index) { bool bFetchSucceded = false; const FetchedDataType FetchedData = Fetcher.Fetch_Implementation( Objects[Index], bFetchSucceded ); FetcherResults[Index] = TPair< bool, FetchedDataType >( bFetchSucceded, FetchedData ); })
58       Цикл — for (int32 Index = 0; Index < Objects.Num(); Index++)
60         Объявляет — const TPair< bool, FetchedDataType >& FetcherResult = FetcherResults[Index];
61         Вызывает FilteringFunction( Index, FetcherResult.Key, FetcherResult.Value )
65     Иначе
67       Цикл — for (int32 Index = 0; Index < Objects.Num(); Index++)
69         Объявляет — bool bFetchSucceded = false;
70         Объявляет — const FetchedDataType FetchedData = Fetcher.Fetch( Objects[Index], bFetchSucceded );
71         Вызывает FilteringFunction( Index, bFetchSucceded, FetchedData )
```

<a id="sym-188002"></a>

## DataprepSelectionSystemUtils::DoFiltering::__anonf675639d0102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 21 · function

```
DataprepSelectionSystemUtils::DoFiltering::__anonf675639d0102(int32 Index)
```

Лямбда AST · строки 21–25

```
20 Захват лямбды — [&Fetcher, &Objects, &FilteringFunction]
22 Объявляет — bool bFetchSucceded = false;
23 Объявляет — const FetchedDataType FetchedData = Fetcher.Fetch_Implementation( Objects[Index], bFetchSucceded );
24 Вызывает FilteringFunction( Index, bFetchSucceded, FetchedData )
```

<a id="sym-188003"></a>

## DataprepSelectionSystemUtils::DoFiltering::__anonf675639d0202

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 40 · function

```
DataprepSelectionSystemUtils::DoFiltering::__anonf675639d0202(int32 Index)
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — [&FetcherResults, &FilteringFunction]
41 Объявляет — const TPair< bool, FetchedDataType >& FetcherResult = FetcherResults[Index];
42 Вызывает FilteringFunction( Index, FetcherResult.Key, FetcherResult.Value )
```

<a id="sym-188004"></a>

## DataprepSelectionSystemUtils::DoFiltering::__anonf675639d0302

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 52 · function

```
DataprepSelectionSystemUtils::DoFiltering::__anonf675639d0302(int32 Index)
```

Лямбда AST · строки 52–56

```
51 Захват лямбды — [&Fetcher, &Objects, &FetcherResults]
53 Объявляет — bool bFetchSucceded = false;
54 Объявляет — const FetchedDataType FetchedData = Fetcher.Fetch_Implementation( Objects[Index], bFetchSucceded );
55 Записывает в FetcherResults[Index] значение TPair< bool, FetchedDataType >( bFetchSucceded, FetchedData )
```

<a id="sym-188005"></a>

## DataprepSelectionSystemUtils::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 81 · function

```
TArray<UObject * > DataprepSelectionSystemUtils::FilterObjects(const FilterClass & Filter,const FetcherClass & Fetcher,const TArrayView<UObject * const> & Objects)
```

AST · строки 81–124

```
83 Операция — static_assert( TIsDerivedFrom< FilterClass, UDataprepFilter >::IsDerived, "This implementation wasn't tested for a filter that isn't a child of DataprepFilter" );
84 Операция — static_assert( TIsDerivedFrom< FetcherClass, UDataprepFetcher >::IsDerived, "This implementation wasn't tested for a fetcher that isn't a child of DataprepFetcher" );
86 Объявляет — TArray<bool> FilterResultPerObject;
87 Вызывает FilterResultPerObject.AddZeroed( Objects.Num() )
88 Объявляет — TAtomic<int32> ObjectThatPassedCount( 0 );
90 Объявляет — auto UpdateFilterResult = [&Filter, &ObjectThatPassedCount, &FilterResultPerObject] (int32 Index, bool bFetchSucceded, const FetchedDataType& FetchedData ) { if (bFetchSucceded) { bool bPassedFilter = Filter.Filter( FetchedData ); FilterResultPerObject[Index] = bPassedFilter; if ( bPassedFilter ) { ObjectThatPassedCount++; } } else { FilterResultPerObject[Index] = false; } };
107 Вызывает DoFiltering<FilterClass, FetcherClass, FetchedDataType>( Filter, Fetcher, Objects, UpdateFilterResult )
109 Объявляет — const bool bIsExcludingObjectThatPassedFilter = Filter.IsExcludingResult();
111 Объявляет — TArray< UObject* > SelectedObjects;
112 Объявляет — int32 SelectionSize = bIsExcludingObjectThatPassedFilter ? Objects.Num() - ObjectThatPassedCount.Load() : ObjectThatPassedCount.Load();
113 Вызывает SelectedObjects.Reserve( SelectionSize )
114 Цикл — for (int32 Index = 0; Index < Objects.Num(); Index++)
117   Если ( FilterResultPerObject[Index] != bIsExcludingObjectThatPassedFilter )
119     Вызывает SelectedObjects.Add( Objects[Index] )
123 Возвращает SelectedObjects
```

<a id="sym-188006"></a>

## DataprepSelectionSystemUtils::FilterObjects::__anonf675639d0402

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 91 · function

```
DataprepSelectionSystemUtils::FilterObjects::__anonf675639d0402(int32 Index, bool bFetchSucceded, const FetchedDataType& FetchedData )
```

Лямбда AST · строки 91–105

```
90 Захват лямбды — [&Filter, &ObjectThatPassedCount, &FilterResultPerObject]
92 Если (bFetchSucceded)
94   Объявляет — bool bPassedFilter = Filter.Filter( FetchedData );
95   Записывает в FilterResultPerObject[Index] значение bPassedFilter
96   Если ( bPassedFilter )
98     Операция — ObjectThatPassedCount++
101 Иначе
103   Записывает в FilterResultPerObject[Index] значение false
```

<a id="sym-188007"></a>

## DataprepSelectionSystemUtils::UpdateReportedDataIfSupported

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 127 · function

```
void DataprepSelectionSystemUtils::UpdateReportedDataIfSupported(const FetchedDataType & FetchedData,FDataprepSelectionInfo & OutInfo)
```

AST · строки 127–139

```
129 Если (TIsFilterDataDisplayable<FetchedDataType>::Value)
131   Вызывает OutInfo.FetchedData.Set<FetchedDataType>( FetchedData )
132   Записывает в OutInfo.bWasDataFetchedAndCached значение true
134 Иначе
137   Записывает в OutInfo.bWasDataFetchedAndCached значение false
```

<a id="sym-188008"></a>

## DataprepSelectionSystemUtils::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 147 · function

```
void DataprepSelectionSystemUtils::FilterAndGatherInfo(const FilterClass & Filter,const FetcherClass & Fetcher,const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults)
```

AST · строки 147–176

```
149 Операция — static_assert( TIsDerivedFrom< FilterClass, UDataprepFilter >::IsDerived, "This implementation wasn't tested for a filter that isn't a child of DataprepFilter" );
150 Операция — static_assert( TIsDerivedFrom< FetcherClass, UDataprepFetcher >::IsDerived, "This implementation wasn't tested for a fetcher that isn't a child of DataprepFetcher" );
152 Вызывает check( InObjects.Num() == OutFilterResults.Num() )
154 Объявляет — auto UpdateFilterResult = [&Filter, &OutFilterResults] (int32 Index, bool bFetchSucceded, const FetchedDataType& FetchedData ) { FDataprepSelectionInfo& SelectionInfo = OutFilterResults[ Index ]; SelectionInfo.bHasPassFilter = false; if ( bFetchSucceded ) { SelectionInfo.bHasPassFilter = Filter.Filter( FetchedData ); UpdateReportedDataIfSupported<FetchedDataType>( FetchedData, SelectionInfo ); } else { SelectionInfo.bWasDataFetchedAndCached = false; } if ( Filter.IsExcludingResult() ) { SelectionInfo.bHasPassFilter = !SelectionInfo.bHasPassFilter; } };
175 Вызывает DoFiltering<FilterClass, FetcherClass, FetchedDataType>( Filter, Fetcher, InObjects, UpdateFilterResult )
```

<a id="sym-188009"></a>

## DataprepSelectionSystemUtils::FilterAndGatherInfo::__anonf675639d0502

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 155 · function

```
DataprepSelectionSystemUtils::FilterAndGatherInfo::__anonf675639d0502(int32 Index, bool bFetchSucceded, const FetchedDataType& FetchedData )
```

Лямбда AST · строки 155–173

```
154 Захват лямбды — [&Filter, &OutFilterResults]
156 Объявляет — FDataprepSelectionInfo& SelectionInfo = OutFilterResults[ Index ];
157 Записывает в SelectionInfo.bHasPassFilter значение false
159 Если ( bFetchSucceded )
161   Записывает в SelectionInfo.bHasPassFilter значение Filter.Filter( FetchedData )
162   Вызывает UpdateReportedDataIfSupported<FetchedDataType>( FetchedData, SelectionInfo )
164 Иначе
166   Записывает в SelectionInfo.bWasDataFetchedAndCached значение false
169 Если ( Filter.IsExcludingResult() )
171   Записывает в SelectionInfo.bHasPassFilter значение !SelectionInfo.bHasPassFilter
```

<a id="sym-188010"></a>

## DataprepSelectionSystemUtils::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 183 · function

```
void DataprepSelectionSystemUtils::FilterAndStoreInArrayView(const FilterClass & Filter,const FetcherClass & Fetcher,const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults)
```

AST · строки 183–206

```
185 Операция — static_assert( TIsDerivedFrom< FilterClass, UDataprepFilter >::IsDerived, "This implementation wasn't tested for a filter that isn't a child of DataprepFilter" );
186 Операция — static_assert( TIsDerivedFrom< FetcherClass, UDataprepFetcher >::IsDerived, "This implementation wasn't tested for a fetcher that isn't a child of DataprepFetcher" );
188 Вызывает check( InObjects.Num() == OutFilterResults.Num() )
190 Объявляет — auto UpdateFilterResult = [&Filter, &OutFilterResults] (int32 Index, bool bFetchSucceded, const FetchedDataType& FetchedData ) { bool& bHasPass = OutFilterResults[ Index ]; bHasPass = false; if ( bFetchSucceded ) { bHasPass = Filter.Filter( FetchedData ); } if ( Filter.IsExcludingResult() ) { bHasPass = !bHasPass; } };
205 Вызывает DoFiltering<FilterClass, FetcherClass, FetchedDataType>( Filter, Fetcher, InObjects, UpdateFilterResult )
```

<a id="sym-188011"></a>

## DataprepSelectionSystemUtils::FilterAndStoreInArrayView::__anonf675639d0602

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionSystemUtils.h, строка 191 · function

```
DataprepSelectionSystemUtils::FilterAndStoreInArrayView::__anonf675639d0602(int32 Index, bool bFetchSucceded, const FetchedDataType& FetchedData )
```

Лямбда AST · строки 191–203

```
190 Захват лямбды — [&Filter, &OutFilterResults]
192 Объявляет — bool& bHasPass = OutFilterResults[ Index ];
193 Записывает в bHasPass значение false
194 Если ( bFetchSucceded )
196   Записывает в bHasPass значение Filter.Filter( FetchedData )
199 Если ( Filter.IsExcludingResult() )
201   Записывает в bHasPass значение !bHasPass
```

<a id="sym-188012"></a>

## UDataprepSelectionTransform::Execute

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionTransform.cpp, строка 9 · function

```
void UDataprepSelectionTransform::Execute(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

Передаёт управление OnExecution с аргументами InObjects, OutObjects. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает OnExecution(InObjects, OutObjects)
```

<a id="sym-188013"></a>

## UDataprepSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionTransform.cpp, строка 14 · function

```
void UDataprepSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

Передаёт управление UE_LOGF с аргументами LogDataprepCore, Error, "Please override UDataprepSelectionTransform::OnExecution_Implementation.". Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает UE_LOGF(LogDataprepCore, Error, "Please override UDataprepSelectionTransform::OnExecution_Implementation.")
```

<a id="sym-188014"></a>

## UDataprepSelectionTransform::GetDisplayTransformName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionTransform.cpp, строка 19 · function

```
FText UDataprepSelectionTransform::GetDisplayTransformName_Implementation() const
```

AST · строки 19–22

```
21 Возвращает this->GetClass()->GetDisplayNameText()
```

<a id="sym-188015"></a>

## UDataprepSelectionTransform::GetTooltip_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionTransform.cpp, строка 24 · function

```
FText UDataprepSelectionTransform::GetTooltip_Implementation() const
```

AST · строки 24–27

```
26 Возвращает this->GetClass()->GetToolTipText()
```

<a id="sym-188016"></a>

## UDataprepSelectionTransform::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionTransform.cpp, строка 29 · function

```
FText UDataprepSelectionTransform::GetCategory_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "DefaultSelectionTransformCategory", "Selection Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("DefaultSelectionTransformCategory", "Selection Transform")
```

<a id="sym-188017"></a>

## UDataprepSelectionTransform::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionTransform.cpp, строка 34 · function

```
FText UDataprepSelectionTransform::GetAdditionalKeyword_Implementation() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FText()
```

<a id="sym-188018"></a>

## UDataprepRecursiveSelectionTransform::ApplySelectionTransform

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionTransform.cpp, строка 39 · function

```
void UDataprepRecursiveSelectionTransform::ApplySelectionTransform(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

Передаёт управление UE_LOGF с аргументами LogDataprepCore, Error, "Please override UDataprepRecursiveSelectionTransform::ApplySelectionTransform.". Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает UE_LOGF(LogDataprepCore, Error, "Please override UDataprepRecursiveSelectionTransform::ApplySelectionTransform.")
```

<a id="sym-188019"></a>

## UDataprepRecursiveSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepSelectionTransform.cpp, строка 44 · function

```
void UDataprepRecursiveSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

AST · строки 44–95

```
46 Вызывает ApplySelectionTransform(InObjects, OutObjects)
48 Если (AllowRecursionLevels > 0 && OutObjects.Num() > 0)
50   Объявляет — TArray<UObject*> NewInputObjects(OutObjects);
51   Объявляет — TArray<UObject*> NewOutputObjects;
52   Объявляет — TSet<UObject*> ResultSet(OutObjects);
55   Объявляет — TSet<UObject*> PrevInputSet;
56   Объявляет — TSet<UObject*> NewOutputSet;
58   Цикл — for (int32 Level = AllowRecursionLevels; Level > 0; --Level)
60     Вызывает ApplySelectionTransform(NewInputObjects, NewOutputObjects)
62     Если (NewOutputObjects.Num() == 0)
64       Выходит из ближайшего цикла или switch — break;
67     Вызывает NewOutputSet.Empty(NewOutputObjects.Num())
68     Вызывает NewOutputSet.Append(NewOutputObjects)
70     Если (PrevInputSet.Difference(NewOutputSet).Num() == 0)
72       Выходит из ближайшего цикла или switch — break;
75     Объявляет — const int32 PrevResultSetNum = ResultSet.Num();
77     Вызывает ResultSet.Append(NewOutputObjects)
79     Если (PrevResultSetNum == ResultSet.Num())
81       Выходит из ближайшего цикла или switch — break;
85     Вызывает PrevInputSet.Empty(NewInputObjects.Num())
86     Вызывает PrevInputSet.Append(NewInputObjects)
88     Вызывает NewInputObjects.Empty(NewOutputObjects.Num())
89     Вызывает NewInputObjects.Append(NewOutputObjects)
90     Вызывает NewOutputObjects.Empty()
93   Записывает в OutObjects значение ResultSet.Array()
```

<a id="sym-188020"></a>

## UDataprepStringFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 10 · function

```
bool UDataprepStringFilter::Filter(const FString & String) const
```

AST · строки 10–47

```
12 Объявляет — TFunction<bool( const FString& )> MatchString = [this, &String]( const FString& InStringToMatch ) -> bool { switch ( StringMatchingCriteria ) { case EDataprepStringMatchType::Contains: return String.Contains( InStringToMatch ); case EDataprepStringMatchType::ExactMatch: return String.Equals( InStringToMatch ); case EDataprepStringMatchType::MatchesWildcard: return String.MatchesWildcard( InStringToMatch ); default: check( false ); break; } return false; };
30 Если ( bMatchInArray )
32   Вызывает check( UserStringArray )
33   Перебор — for ( const FString& Str : UserStringArray->Strings )
35     Если ( MatchString( Str ) )
37       Возвращает true
41 Иначе
43   Возвращает MatchString( UserString )
46 Возвращает false
```

<a id="sym-188021"></a>

## UDataprepStringFilter::Filter::__anon727923f90102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 13 · function

```
bool UDataprepStringFilter::Filter::__anon727923f90102( const FString& InStringToMatch )
```

Лямбда AST · строки 13–28

```
12 Захват лямбды — [this, &String]
14 Выбор ветви — switch ( StringMatchingCriteria )
16   Ветка EDataprepStringMatchType::Contains
17     Возвращает String.Contains( InStringToMatch )
18   Ветка EDataprepStringMatchType::ExactMatch
19     Возвращает String.Equals( InStringToMatch )
20   Ветка EDataprepStringMatchType::MatchesWildcard
21     Возвращает String.MatchesWildcard( InStringToMatch )
22   Ветка default
23     Вызывает check( false )
24     Выходит из ближайшего цикла или switch — break;
27 Возвращает false
```

<a id="sym-188022"></a>

## UDataprepStringFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 49 · function

```
TArray<UObject * > UDataprepStringFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

AST · строки 49–58

```
51 Если ( StringFetcher )
53   Возвращает DataprepSelectionSystemUtils::FilterObjects< UDataprepStringFilter, UDataprepStringFetcher, FString >( *this, *StringFetcher, Objects )
56 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepStringFilter::FilterObjects: There was no Fetcher" )
57 Возвращает {}
```

<a id="sym-188023"></a>

## UDataprepStringFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 60 · function

```
void UDataprepStringFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

AST · строки 60–68

```
62 Если ( StringFetcher )
64   Возвращает DataprepSelectionSystemUtils::FilterAndGatherInfo< UDataprepStringFilter, UDataprepStringFetcher, FString >( *this, *StringFetcher, InObjects, OutFilterResults )
67 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepStringFilter::FilterAndGatherInfo: There was no Fetcher" )
```

<a id="sym-188024"></a>

## UDataprepStringFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 70 · function

```
void UDataprepStringFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

AST · строки 70–78

```
72 Если ( StringFetcher )
74   Возвращает DataprepSelectionSystemUtils::FilterAndStoreInArrayView< UDataprepStringFilter, UDataprepStringFetcher, FString >( *this, *StringFetcher, InObjects, OutFilterResults )
77 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepStringFilter::FilterAndStoreInArrayView: There was no Fetcher" )
```

<a id="sym-188025"></a>

## UDataprepStringFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 80 · function

```
TSubclassOf<UDataprepFetcher> UDataprepStringFilter::GetAcceptedFetcherClass() const
```

Возвращает результат UDataprepStringFetcher::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает UDataprepStringFetcher::StaticClass()
```

<a id="sym-188026"></a>

## UDataprepStringFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 85 · function

```
void UDataprepStringFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

AST · строки 85–103

```
87 Объявляет — UClass* NewFetcherClass = FetcherClass;
89 Если ( NewFetcherClass && NewFetcherClass->IsChildOf( GetAcceptedFetcherClass() ) )
91   Объявляет — UClass* OldFetcherClass = StringFetcher ? StringFetcher->GetClass() : nullptr;
92   Если ( NewFetcherClass != OldFetcherClass )
94     Вызывает Modify()
95     Записывает в StringFetcher значение NewObject< UDataprepStringFetcher >( this, NewFetcherClass, NAME_None, RF_Transactional )
98 Иначе
100   Вызывает ensure( false )
101   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepStringFilter::SetFetcher: The Fetcher Class is not compatible" )
```

<a id="sym-188027"></a>

## UDataprepStringFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 105 · function

```
const UDataprepFetcher * UDataprepStringFilter::GetFetcherImplementation() const
```

AST · строки 105–108

```
107 Возвращает StringFetcher
```

<a id="sym-188028"></a>

## UDataprepStringFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 110 · function

```
FText UDataprepStringFilter::GetFilterCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "DataprepSringFilter", "StringFilterCategory", "String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает NSLOCTEXT("DataprepSringFilter", "StringFilterCategory", "String")
```

<a id="sym-188029"></a>

## UDataprepStringFilter::GetStringMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 115 · function

```
EDataprepStringMatchType UDataprepStringFilter::GetStringMatchingCriteria() const
```

AST · строки 115–118

```
117 Возвращает StringMatchingCriteria
```

<a id="sym-188030"></a>

## UDataprepStringFilter::GetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 120 · function

```
FString UDataprepStringFilter::GetUserString() const
```

AST · строки 120–123

```
122 Возвращает UserString
```

<a id="sym-188031"></a>

## UDataprepStringFilter::GetMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 125 · function

```
bool UDataprepStringFilter::GetMatchInArray() const
```

AST · строки 125–128

```
127 Возвращает bMatchInArray
```

<a id="sym-188032"></a>

## UDataprepStringFilter::GetStringArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 130 · function

```
UDataprepStringFilterMatchingArray * UDataprepStringFilter::GetStringArray()
```

AST · строки 130–137

```
132 Если ( !UserStringArray )
134   Записывает в UserStringArray значение NewObject< UDataprepStringFilterMatchingArray >( this, NAME_None, RF_Public )
136 Возвращает UserStringArray
```

<a id="sym-188033"></a>

## UDataprepStringFilter::SetStringMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 139 · function

```
void UDataprepStringFilter::SetStringMatchingCriteria(EDataprepStringMatchType InStringMatchingCriteria)
```

AST · строки 139–146

```
141 Если ( StringMatchingCriteria != InStringMatchingCriteria )
143   Вызывает Modify()
144   Записывает в StringMatchingCriteria значение InStringMatchingCriteria
```

<a id="sym-188034"></a>

## UDataprepStringFilter::SetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 148 · function

```
void UDataprepStringFilter::SetUserString(FString InUserString)
```

AST · строки 148–155

```
150 Если ( UserString != InUserString )
152   Вызывает Modify()
153   Записывает в UserString значение InUserString
```

<a id="sym-188035"></a>

## UDataprepStringFilter::SetMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringFilter.cpp, строка 157 · function

```
void UDataprepStringFilter::SetMatchInArray(bool bInSet)
```

Выполняет присваивание bMatchInArray из bInSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в bMatchInArray значение bInSet
```

<a id="sym-188036"></a>

## UDataprepStringsArrayFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 10 · function

```
bool UDataprepStringsArrayFilter::Filter(const TArray<FString> & StringArray) const
```

AST · строки 10–36

```
12 Объявляет — bool bResult = false;
14 Цикл — for (int Index = 0; Index < StringArray.Num(); ++Index)
16   Выбор ветви — switch (StringMatchingCriteria)
18     Ветка EDataprepStringMatchType::Contains
19       Записывает в bResult значение StringArray[Index].Contains(UserString, ESearchCase::IgnoreCase)
20       Выходит из ближайшего цикла или switch — break;
21     Ветка EDataprepStringMatchType::ExactMatch
22       Записывает в bResult значение StringArray[Index].Equals(UserString, ESearchCase::IgnoreCase)
23       Выходит из ближайшего цикла или switch — break;
24     Ветка EDataprepStringMatchType::MatchesWildcard
25       Записывает в bResult значение StringArray[Index].MatchesWildcard(UserString, ESearchCase::IgnoreCase)
26       Выходит из ближайшего цикла или switch — break;
29   Если (bResult)
31     Выходит из ближайшего цикла или switch — break;
35 Возвращает bResult
```

<a id="sym-188037"></a>

## UDataprepStringsArrayFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 38 · function

```
TArray<UObject * > UDataprepStringsArrayFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

AST · строки 38–47

```
40 Если ( StringsArrayFetcher )
42   Возвращает DataprepSelectionSystemUtils::FilterObjects< UDataprepStringsArrayFilter, UDataprepStringsArrayFetcher, TArray<FString> >( *this, *StringsArrayFetcher, Objects )
45 Вызывает UE_LOGF(LogDataprepCore, Error, "UDataprepStringsArrayFilter::FilterObjects: There was no Fetcher")
46 Возвращает {}
```

<a id="sym-188038"></a>

## UDataprepStringsArrayFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 49 · function

```
void UDataprepStringsArrayFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

AST · строки 49–57

```
51 Если ( StringsArrayFetcher )
53   Возвращает DataprepSelectionSystemUtils::FilterAndGatherInfo< UDataprepStringsArrayFilter, UDataprepStringsArrayFetcher, TArray<FString> >( *this, *StringsArrayFetcher, InObjects, OutFilterResults )
56 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepStringsArrayFilter::FilterAndGatherInfo: There was no Fetcher" )
```

<a id="sym-188039"></a>

## UDataprepStringsArrayFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 59 · function

```
void UDataprepStringsArrayFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

AST · строки 59–67

```
61 Если ( StringsArrayFetcher )
63   Возвращает DataprepSelectionSystemUtils::FilterAndStoreInArrayView< UDataprepStringsArrayFilter, UDataprepStringsArrayFetcher, TArray<FString> >( *this, *StringsArrayFetcher, InObjects, OutFilterResults )
66 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepStringsArrayFilter::FilterAndStoreInArrayView: There was no Fetcher" )
```

<a id="sym-188040"></a>

## UDataprepStringsArrayFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 69 · function

```
TSubclassOf<UDataprepFetcher> UDataprepStringsArrayFilter::GetAcceptedFetcherClass() const
```

Возвращает результат UDataprepStringsArrayFetcher::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает UDataprepStringsArrayFetcher::StaticClass()
```

<a id="sym-188041"></a>

## UDataprepStringsArrayFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 74 · function

```
void UDataprepStringsArrayFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

AST · строки 74–92

```
76 Объявляет — UClass* NewFetcherClass = FetcherClass;
78 Если ( NewFetcherClass && NewFetcherClass->IsChildOf( GetAcceptedFetcherClass() ) )
80   Объявляет — UClass* OldFetcherClass = StringsArrayFetcher ? StringsArrayFetcher->GetClass() : nullptr;
81   Если ( NewFetcherClass != OldFetcherClass )
83     Вызывает Modify()
84     Записывает в StringsArrayFetcher значение NewObject< UDataprepStringsArrayFetcher >( this, NewFetcherClass, NAME_None, RF_Transactional )
87 Иначе
89   Вызывает ensure( false )
90   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepStringFilter::SetFetcher: The Fetcher Class is not compatible" )
```

<a id="sym-188042"></a>

## UDataprepStringsArrayFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 94 · function

```
const UDataprepFetcher * UDataprepStringsArrayFilter::GetFetcherImplementation() const
```

AST · строки 94–97

```
96 Возвращает StringsArrayFetcher
```

<a id="sym-188043"></a>

## UDataprepStringsArrayFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 99 · function

```
FText UDataprepStringsArrayFilter::GetFilterCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "DataprepSringsArrayFilter", "StringArrayFilterCategory", "String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает NSLOCTEXT("DataprepSringsArrayFilter", "StringArrayFilterCategory", "String")
```

<a id="sym-188044"></a>

## UDataprepStringsArrayFilter::GetStringMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 104 · function

```
EDataprepStringMatchType UDataprepStringsArrayFilter::GetStringMatchingCriteria() const
```

AST · строки 104–107

```
106 Возвращает StringMatchingCriteria
```

<a id="sym-188045"></a>

## UDataprepStringsArrayFilter::GetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 109 · function

```
FString UDataprepStringsArrayFilter::GetUserString() const
```

AST · строки 109–112

```
111 Возвращает UserString
```

<a id="sym-188046"></a>

## UDataprepStringsArrayFilter::GetMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 114 · function

```
bool UDataprepStringsArrayFilter::GetMatchInArray() const
```

AST · строки 114–117

```
116 Возвращает bMatchInArray
```

<a id="sym-188047"></a>

## UDataprepStringsArrayFilter::GetStringArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 119 · function

```
UDataprepStringFilterMatchingArray * UDataprepStringsArrayFilter::GetStringArray()
```

AST · строки 119–126

```
121 Если ( !UserStringArray )
123   Записывает в UserStringArray значение NewObject< UDataprepStringFilterMatchingArray >( this, NAME_None, RF_Transient )
125 Возвращает UserStringArray
```

<a id="sym-188048"></a>

## UDataprepStringsArrayFilter::SetStringMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 128 · function

```
void UDataprepStringsArrayFilter::SetStringMatchingCriteria(EDataprepStringMatchType InStringMatchingCriteria)
```

AST · строки 128–135

```
130 Если (StringMatchingCriteria != InStringMatchingCriteria)
132   Вызывает Modify()
133   Записывает в StringMatchingCriteria значение InStringMatchingCriteria
```

<a id="sym-188049"></a>

## UDataprepStringsArrayFilter::SetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 137 · function

```
void UDataprepStringsArrayFilter::SetUserString(FString InUserString)
```

AST · строки 137–144

```
139 Если (UserString != InUserString)
141   Вызывает Modify()
142   Записывает в UserString значение InUserString
```

<a id="sym-188050"></a>

## UDataprepStringsArrayFilter::SetMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepStringsArrayFilter.cpp, строка 146 · function

```
void UDataprepStringsArrayFilter::SetMatchInArray(bool bInSet)
```

Выполняет присваивание bMatchInArray из bInSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в bMatchInArray значение bInSet
```

<a id="sym-188051"></a>

## DataprepCorePrivateUtils::MoveArrayElement

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 28 · function

```
bool DataprepCorePrivateUtils::MoveArrayElement(TArrayClass & Array,int32 SourceIndex,int32 DestinationIndex)
```

AST · строки 28–50

```
30 Если ( Array.IsValidIndex( SourceIndex ) && Array.IsValidIndex( DestinationIndex ) && SourceIndex != DestinationIndex )
34   Цикл с условием — while ( SourceIndex < DestinationIndex )
36     Вызывает Array.Swap( SourceIndex, DestinationIndex )
37     Операция — DestinationIndex--
40   Цикл с условием — while ( DestinationIndex < SourceIndex )
42     Вызывает Array.Swap( DestinationIndex, SourceIndex )
43     Операция — DestinationIndex++
46   Возвращает true
49 Возвращает false
```

<a id="sym-188052"></a>

## DataprepCorePrivateUtils::DeleteRegisteredAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 56 · prototype

```
void DataprepCorePrivateUtils::DeleteRegisteredAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0188.md#sym-187567)

Комментарий исходника

```
Mark the input object for kill and unregister it
@param Asset		The object to be deleted
```

<a id="sym-188053"></a>

## DataprepCorePrivateUtils::GetRootTemporaryDir

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 59 · prototype

```
const FString & DataprepCorePrivateUtils::GetRootTemporaryDir()
```

[Разбор связанной реализации](symbols-0188.md#sym-187568)

Комментарий исходника

```
Returns directory where to store temporary files when running Dataprep asset
```

<a id="sym-188054"></a>

## DataprepCorePrivateUtils::GetRootPackagePath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 62 · prototype

```
const FString & DataprepCorePrivateUtils::GetRootPackagePath()
```

[Разбор связанной реализации](symbols-0188.md#sym-187569)

Комментарий исходника

```
Returns content folder where to create temporary assets when running Dataprep asset
```

<a id="sym-188055"></a>

## DataprepCorePrivateUtils::LogMessage

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 71 · prototype

```
void DataprepCorePrivateUtils::LogMessage(EMessageSeverity::Type Severity,const FText & Message,const FText & NotificationText=FText ())
```

[Разбор связанной реализации](symbols-0188.md#sym-187570)

Комментарий исходника

```
Logs messages in output log and message panel using "Dataprep Core" label
@param Severity				Severity of the message to log
@param Message				Message to log
@param NotificationText		Text of the notification to display to alert the user 
@remark Notification is only done ifNotificationText is not empty
```

<a id="sym-188056"></a>

## DataprepCorePrivateUtils::ClearAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 76 · prototype

```
void DataprepCorePrivateUtils::ClearAssets(const TArray<TWeakObjectPtr<UObject>> & Assets)
```

[Разбор связанной реализации](symbols-0188.md#sym-187573)

Комментарий исходника

```
Clear
```

<a id="sym-188057"></a>

## DataprepCorePrivateUtils::BuildStaticMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 79 · prototype

```
void DataprepCorePrivateUtils::BuildStaticMeshes(TSet<UStaticMesh * > & StaticMeshes,TFunction<bool (UStaticMesh *)> ProgressFunction,bool bForceBuild=false)
```

[Разбор связанной реализации](symbols-0188.md#sym-187571)

Комментарий исходника

```
Build the render data based on the current geometry available in the static mesh
```

<a id="sym-188058"></a>

## DataprepCorePrivateUtils::CompileMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 85 · prototype

```
void DataprepCorePrivateUtils::CompileMaterial(UMaterialInterface * MaterialInterface)
```

[Разбор связанной реализации](symbols-0188.md#sym-187574)

Комментарий исходника

```
Ensures the material is ready for rendering
@remark This is only to be shared with the Dataprep editor
```

<a id="sym-188059"></a>

## DataprepCorePrivateUtils::Analytics::RecipeExecuted

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 92 · prototype

```
void DataprepCorePrivateUtils::Analytics::RecipeExecuted(UDataprepAssetInterface * InDataprepAsset)
```

[Разбор связанной реализации](symbols-0188.md#sym-187575)

<a id="sym-188060"></a>

## DataprepCorePrivateUtils::Analytics::DataprepAssetCreated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 93 · prototype

```
void DataprepCorePrivateUtils::Analytics::DataprepAssetCreated(UDataprepAssetInterface * InDataprepAsset)
```

[Разбор связанной реализации](symbols-0188.md#sym-187576)

<a id="sym-188061"></a>

## DataprepCorePrivateUtils::Analytics::DataprepEditorOpened

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 94 · prototype

```
void DataprepCorePrivateUtils::Analytics::DataprepEditorOpened(UDataprepAssetInterface * InDataprepAsset)
```

[Разбор связанной реализации](symbols-0188.md#sym-187577)

<a id="sym-188062"></a>

## DataprepCorePrivateUtils::Analytics::ExecuteTriggered

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 95 · prototype

```
void DataprepCorePrivateUtils::Analytics::ExecuteTriggered(UDataprepAssetInterface * InDataprepAsset)
```

[Разбор связанной реализации](symbols-0188.md#sym-187578)

<a id="sym-188063"></a>

## DataprepCorePrivateUtils::Analytics::ImportTriggered

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 96 · prototype

```
void DataprepCorePrivateUtils::Analytics::ImportTriggered(UDataprepAssetInterface * InDataprepAsset)
```

[Разбор связанной реализации](symbols-0188.md#sym-187579)

<a id="sym-188064"></a>

## DataprepCorePrivateUtils::Analytics::CommitTriggered

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Shared/DataprepCorePrivateUtils.h, строка 97 · prototype

```
void DataprepCorePrivateUtils::Analytics::CommitTriggered(UDataprepAssetInterface * InDataprepAsset)
```

[Разбор связанной реализации](symbols-0188.md#sym-187580)

<a id="sym-188065"></a>

## UK2Node_DataprepActionCore::GetDataprepAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Blueprint/K2Node_DataprepActionCore.h, строка 21 · function

```
UDataprepActionAsset * UK2Node_DataprepActionCore::GetDataprepAction() const
```

AST · строки 21–21

```
21 Возвращает DataprepActionAsset
```

<a id="sym-188066"></a>

## UK2Node_DataprepActionCore::CreateDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Blueprint/K2Node_DataprepActionCore.h, строка 22 · prototype

```
void UK2Node_DataprepActionCore::CreateDataprepActionAsset()
```

[Разбор связанной реализации](symbols-0188.md#sym-187428)

<a id="sym-188067"></a>

## UK2Node_DataprepActionCore::DuplicateExistingDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Blueprint/K2Node_DataprepActionCore.h, строка 23 · prototype

```
void UK2Node_DataprepActionCore::DuplicateExistingDataprepActionAsset(const UDataprepActionAsset & DataprepAction)
```

[Разбор связанной реализации](symbols-0188.md#sym-187429)

<a id="sym-188068"></a>

## UDataprepActionStep::UDataprepActionStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 58 · function

```
UDataprepActionStep::UDataprepActionStep()
```

AST · строки 58–61

```
59 Инициализирует — : bIsEnabled(true) , StepObject(nullptr)
61 Пустое тело функции.
```

<a id="sym-188069"></a>

## UDataprepActionStep::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 64 · prototype

```
void UDataprepActionStep::PostLoad()
```

[Разбор связанной реализации](symbols-0188.md#sym-187445)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-188070"></a>

## UDataprepActionStep::GetStepObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 70 · function

```
UDataprepParameterizableObject * UDataprepActionStep::GetStepObject()
```

AST · строки 70–73

```
72 Возвращает StepObject
```

<a id="sym-188071"></a>

## UDataprepActionStep::GetStepObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 75 · function

```
const UDataprepParameterizableObject * UDataprepActionStep::GetStepObject() const
```

AST · строки 75–78

```
77 Возвращает StepObject
```

<a id="sym-188072"></a>

## UDataprepActionStep::GetPathOfStepObjectClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 80 · function

```
TSoftClassPtr<UDataprepParameterizableObject> UDataprepActionStep::GetPathOfStepObjectClass()
```

AST · строки 80–83

```
82 Возвращает PathOfStepObjectClass
```

<a id="sym-188073"></a>

## FDataprepActionContext::FDataprepActionContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 110 · function

```
FDataprepActionContext::FDataprepActionContext()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-188074"></a>

## FDataprepActionContext::SetWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 112 · function

```
FDataprepActionContext & FDataprepActionContext::SetWorld(UWorld * InWorld)
```

Границы Ctags · строки 112–116

```
114 Записывает в WorldPtr значение TWeakObjectPtr<UWorld>(InWorld)
115 Возвращает *this
```

<a id="sym-188075"></a>

## FDataprepActionContext::SetAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 118 · function

```
FDataprepActionContext & FDataprepActionContext::SetAssets(TArray<TWeakObjectPtr<UObject>> & InAssets)
```

Границы Ctags · строки 118–123

```
120 Вызывает Assets.Empty( InAssets.Num() )
121 Вызывает Assets.Append( InAssets )
122 Возвращает *this
```

<a id="sym-188076"></a>

## FDataprepActionContext::SetProgressReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 125 · function

```
FDataprepActionContext & FDataprepActionContext::SetProgressReporter(const TSharedPtr<IDataprepProgressReporter> & InProgressReporter)
```

Границы Ctags · строки 125–129

```
127 Записывает в ProgressReporterPtr значение InProgressReporter
128 Возвращает *this
```

<a id="sym-188077"></a>

## FDataprepActionContext::SetLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 131 · function

```
FDataprepActionContext & FDataprepActionContext::SetLogger(const TSharedPtr<IDataprepLogger> & InLogger)
```

Границы Ctags · строки 131–135

```
133 Записывает в LoggerPtr значение InLogger
134 Возвращает *this
```

<a id="sym-188078"></a>

## FDataprepActionContext::SetTransientContentFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 137 · function

```
FDataprepActionContext & FDataprepActionContext::SetTransientContentFolder(const FString & InTransientContentFolder)
```

Границы Ctags · строки 137–141

```
139 Записывает в TransientContentFolder значение InTransientContentFolder
140 Возвращает *this
```

<a id="sym-188079"></a>

## FDataprepActionContext::SetCanExecuteNextStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 143 · function

```
FDataprepActionContext & FDataprepActionContext::SetCanExecuteNextStep(DataprepActionAsset::FCanExecuteNextStepFunc InCanExecuteNextStepFunc)
```

Границы Ctags · строки 143–147

```
145 Записывает в ContinueCallback значение InCanExecuteNextStepFunc
146 Возвращает *this
```

<a id="sym-188080"></a>

## FDataprepActionContext::SetActionsContextChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 149 · function

```
FDataprepActionContext & FDataprepActionContext::SetActionsContextChanged(DataprepActionAsset::FActionsContextChangedFunc InActionsContextChangedFunc)
```

Границы Ctags · строки 149–153

```
151 Записывает в ContextChangedCallback значение InActionsContextChangedFunc
152 Возвращает *this
```

<a id="sym-188081"></a>

## DECLARE_EVENT

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 198 · prototype

```
DECLARE_EVENT(UDataprepActionAsset,FOnStepsOrderChanged)
```

Явное объявление · строки 198–198

```
Объявляет событие. Аргументы объявления — (UDataprepActionAsset,FOnStepsOrderChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-188082"></a>

## DECLARE_EVENT_OneParam

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 199 · prototype

```
DECLARE_EVENT_OneParam(UDataprepActionAsset,FOnStepAboutToBeRemoved,UDataprepParameterizableObject *)
```

Явное объявление · строки 199–199

```
Объявляет событие. Аргументы объявления — (UDataprepActionAsset,FOnStepAboutToBeRemoved,UDataprepParameterizableObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-188083"></a>

## UDataprepActionAsset::UDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 209 · prototype

```
UDataprepActionAsset::UDataprepActionAsset()
```

[Разбор связанной реализации](symbols-0188.md#sym-187446)

<a id="sym-188084"></a>

## UDataprepActionAsset::~UDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 211 · prototype

```
UDataprepActionAsset::~UDataprepActionAsset()
```

[Разбор связанной реализации](symbols-0188.md#sym-187447)

<a id="sym-188085"></a>

## UDataprepActionAsset::PostTransacted

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 214 · prototype

```
void UDataprepActionAsset::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187448)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-188086"></a>

## UDataprepActionAsset::Execute

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 222 · prototype

```
void UDataprepActionAsset::Execute(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0188.md#sym-187449)

Комментарий исходника

```
Execute the action on a specific set of objects
@param Objects The objects on which the action will operate
```

<a id="sym-188087"></a>

## UDataprepActionAsset::ExecuteAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 231 · prototype

```
void UDataprepActionAsset::ExecuteAction(const TSharedPtr<FDataprepActionContext> & InActionsContext,UDataprepActionStep * SpecificStep=nullptr,bool bSpecificStepOnly=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187474)

Комментарий исходника

```
Execute the action
@param InActionsContext	Shared context which the action's steps will be executed on 
@param SpecificStep		Specific step to execute within the action
@param bOnly				If true (default), only the specific step is executed,
						otherwise the action is executed up to the specific step
```

<a id="sym-188088"></a>

## UDataprepActionAsset::AddStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 238 · prototype

```
int32 UDataprepActionAsset::AddStep(TSubclassOf<UDataprepParameterizableObject> StepType)
```

[Разбор связанной реализации](symbols-0188.md#sym-187452)

Комментарий исходника

```
Add a new step base on the type of step
@param StepType This type of operation or fetcher(filter) we want to use
@return The index of the added step or index none if the StepType is invalid
```

<a id="sym-188089"></a>

## UDataprepActionAsset::AddStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 245 · prototype

```
int32 UDataprepActionAsset::AddStep(const UDataprepActionStep * ActionStep)
```

[Разбор связанной реализации](symbols-0188.md#sym-187454)

Комментарий исходника

```
Add a copy of the step to the action
@param ActionStep The step we want to duplicate in the action
@return The index of the added step or index none if the step is invalid
```

<a id="sym-188090"></a>

## UDataprepActionAsset::AddSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 252 · prototype

```
int32 UDataprepActionAsset::AddSteps(const TArray<const UDataprepActionStep * > & ActionSteps)
```

[Разбор связанной реализации](symbols-0188.md#sym-187455)

Комментарий исходника

```
Add a copy of each step to the action
@param ActionSteps The array of steps we want to duplicate in the action
@return The index of the last added step or index none if no step is invalid
```

<a id="sym-188091"></a>

## UDataprepActionAsset::AddStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 259 · prototype

```
int32 UDataprepActionAsset::AddStep(const UDataprepParameterizableObject * StepObject)
```

[Разбор связанной реализации](symbols-0188.md#sym-187456)

Комментарий исходника

```
Add a copy of the step object to the action
@param StepObject The step object we want to duplicate in the action
@return The index of the added step or index none if the step is invalid
```

<a id="sym-188092"></a>

## UDataprepActionAsset::InsertStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 267 · prototype

```
bool UDataprepActionAsset::InsertStep(const UDataprepActionStep * ActionStep,int32 Index)
```

[Разбор связанной реализации](symbols-0188.md#sym-187457)

Комментарий исходника

```
Insert a copy of the step into the action at the requested index
@param Index Index to insert the action step at
@param ActionStep The step to duplicate in the action
@return The index of the added step or index none if the step is invalid
```

<a id="sym-188093"></a>

## UDataprepActionAsset::InsertSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 275 · prototype

```
bool UDataprepActionAsset::InsertSteps(const TArray<const UDataprepActionStep * > & ActionSteps,int32 Index)
```

[Разбор связанной реализации](symbols-0188.md#sym-187458)

Комментарий исходника

```
Insert a copy of each step into the action at the requested index
@param Index Index to insert the action step at
@param ActionSteps The array of steps to duplicate in the action
@return The index of the added step or index none if the step is invalid
```

<a id="sym-188094"></a>

## UDataprepActionAsset::GetStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 282 · prototype

```
TWeakObjectPtr<UDataprepActionStep> UDataprepActionAsset::GetStep(int32 Index)
```

[Разбор связанной реализации](symbols-0188.md#sym-187459)

Комментарий исходника

```
Access to a step of the action
@param Index the index of the desired step
@return A pointer to the step if it exist, otherwise nullptr
```

<a id="sym-188095"></a>

## UDataprepActionAsset::GetStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 289 · prototype

```
const TWeakObjectPtr<UDataprepActionStep> UDataprepActionAsset::GetStep(int32 Index) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187460)

Комментарий исходника

```
Access to a step of the action
@param Index the index of the desired step
@return A const pointer to the operation if it exist, otherwise nullptr
```

<a id="sym-188096"></a>

## UDataprepActionAsset::GetStepsCount

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 295 · prototype

```
int32 UDataprepActionAsset::GetStepsCount() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187461)

Комментарий исходника

```
Get the number of steps of this action 
@return The number of steps
```

<a id="sym-188097"></a>

## UDataprepActionAsset::IsStepEnabled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 302 · prototype

```
bool UDataprepActionAsset::IsStepEnabled(int32 Index) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187462)

Комментарий исходника

```
Get enabled status of an operation
@param Index The index of the operation
@return True if the operation is enabled. Always return false if the operation index is invalid
```

<a id="sym-188098"></a>

## UDataprepActionAsset::EnableStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 309 · prototype

```
void UDataprepActionAsset::EnableStep(int32 Index,bool bEnable)
```

[Разбор связанной реализации](symbols-0188.md#sym-187463)

Комментарий исходника

```
Allow to set the enabled state of a step
@param Index The index of the step
@param bEnable The new enabled state of the step
```

<a id="sym-188099"></a>

## UDataprepActionAsset::MoveStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 318 · prototype

```
bool UDataprepActionAsset::MoveStep(int32 StepIndex,int32 DestinationIndex)
```

[Разбор связанной реализации](symbols-0188.md#sym-187464)

Комментарий исходника

```
Move a step to another spot in the order of steps
This operation take O(n) time. Where n is the absolute value of StepIndex - DestinationIndex
@param StepIndex The Index of the step to move
@param DestinationIndex The index of where the step will be move to
@return True if the step was move
```

<a id="sym-188100"></a>

## UDataprepActionAsset::SwapSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 325 · prototype

```
bool UDataprepActionAsset::SwapSteps(int32 FirstIndex,int32 SecondIndex)
```

[Разбор связанной реализации](symbols-0188.md#sym-187465)

Комментарий исходника

```
Swap the steps
@param FirstIndex The index of the first step
@param SecondIndex The index of the seconds step
```

<a id="sym-188101"></a>

## UDataprepActionAsset::RemoveStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 333 · prototype

```
bool UDataprepActionAsset::RemoveStep(int32 Index,bool bDiscardParametrization=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187466)

Комментарий исходника

```
Remove a step from the action
@param Index The index of the step to remove
@param bDiscardParametrization If true, remove parameterization associated with action steps
@return True if a step was removed
```

<a id="sym-188102"></a>

## UDataprepActionAsset::RemoveSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 341 · prototype

```
bool UDataprepActionAsset::RemoveSteps(const TArray<int32> & Indices,bool bDiscardParametrization=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187467)

Комментарий исходника

```
Remove an array of steps from the action
@param Indices Array of step indices to remove
@param bDiscardParametrization If true, remove parameterization associated with action steps
@return True if at least one step has been removed
```

<a id="sym-188103"></a>

## UDataprepActionAsset::GetOnStepsOrderChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 347 · prototype

```
FOnStepsOrderChanged & UDataprepActionAsset::GetOnStepsOrderChanged()
```

[Разбор связанной реализации](symbols-0188.md#sym-187469)

Комментарий исходника

```
Allow an observer to be notified when the steps order changed that also include adding and removing steps
@return The delegate that will be broadcasted when the steps order changed
```

<a id="sym-188104"></a>

## UDataprepActionAsset::GetOnStepAboutToBeRemoved

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 353 · prototype

```
FOnStepAboutToBeRemoved & UDataprepActionAsset::GetOnStepAboutToBeRemoved()
```

[Разбор связанной реализации](symbols-0188.md#sym-187470)

Комментарий исходника

```
Allow an observer to be notified when a step is about to be removed from the action
@return The event that will be broadcasted
```

<a id="sym-188105"></a>

## UDataprepActionAsset::GetOnStepWasEdited

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 359 · prototype

```
FOnStepWasEdited & UDataprepActionAsset::GetOnStepWasEdited()
```

[Разбор связанной реализации](symbols-0188.md#sym-187471)

Комментарий исходника

```
Allow an observer to be notified when a step was edited (the step itself or a sub object of it)
@return The event that will be broadcasted
```

<a id="sym-188106"></a>

## UDataprepActionAsset::GetAppearance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 364 · prototype

```
UDataprepActionAppearance * UDataprepActionAsset::GetAppearance()
```

[Разбор связанной реализации](symbols-0188.md#sym-187472)

Комментарий исходника

```
@return The appearance information associated with this action asset
```

<a id="sym-188107"></a>

## UDataprepActionAsset::GetLabel

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 373 · function

```
const TCHAR * UDataprepActionAsset::GetLabel() const
```

AST · строки 373–373

```
373 Возвращает *Label
```

<a id="sym-188108"></a>

## UDataprepActionAsset::SetLabel

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 374 · function

```
void UDataprepActionAsset::SetLabel(const TCHAR * InLabel)
```

AST · строки 374–374

```
374 Вызывает Modify()
374 Записывает в Label значение InLabel ? InLabel : TEXT("")
```

<a id="sym-188109"></a>

## UDataprepActionAsset::NotifyDataprepSystemsOfRemoval

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 379 · prototype

```
void UDataprepActionAsset::NotifyDataprepSystemsOfRemoval()
```

[Разбор связанной реализации](symbols-0188.md#sym-187473)

Комментарий исходника

```
Do the necessary notification so that the Dataprep system can react properly to removal of this action
```

<a id="sym-188110"></a>

## UDataprepActionAsset::AddOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 387 · prototype

```
int32 UDataprepActionAsset::AddOperation(const TSubclassOf<UDataprepOperation> & OperationClass)
```

[Разбор связанной реализации](symbols-0188.md#sym-187450)

Комментарий исходника

```
Add an operation to the action
@param OperationClass The class of the operation
@return The index of the added operation or index none if the class is
```

<a id="sym-188111"></a>

## UDataprepActionAsset::AddFilterWithAFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 397 · prototype

```
int32 UDataprepActionAsset::AddFilterWithAFetcher(const TSubclassOf<UDataprepFilter> & FilterClass,const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

[Разбор связанной реализации](symbols-0188.md#sym-187451)

Комментарий исходника

```
Add a filter and setup it's fetcher
@param FilterClass The type of filter we want
@param FetcherClass The type of fetcher that we want. 
@return The index of the added filter or index none if the classes are incompatible or invalid
Note that fetcher most be compatible with the filter
```

<a id="sym-188112"></a>

## UDataprepActionAsset::OnAddAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 406 · prototype

```
UObject * UDataprepActionAsset::OnAddAsset(const UObject * Asset,const TCHAR * AssetName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187476)

Комментарий исходника

```
Duplicate and add an asset to the Dataprep's and action's working set
@param Asset			If not null, the asset will be duplicated
@param AssetName		Name of the asset to create. Name collision will be performed before naming the asset
@returns				The asset newly created
```

<a id="sym-188113"></a>

## UDataprepActionAsset::OnCreateAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 414 · prototype

```
UObject * UDataprepActionAsset::OnCreateAsset(UClass * AssetClass,const TCHAR * AssetName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187477)

Комментарий исходника

```
Create and add an asset to the Dataprep's and action's working set
@param AssetClass	If Asset is null, an asset of the given class will be returned
@param AssetName		Name of the asset to create. Name collision will be performed before naming the asset
@returns				The asset newly created
```

<a id="sym-188114"></a>

## UDataprepActionAsset::OnCreateActor

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 422 · prototype

```
AActor * UDataprepActionAsset::OnCreateActor(UClass * ActorClass,const TCHAR * ActorName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187479)

Комментарий исходника

```
Add an actor to the Dataprep's transient world and action's working set
@param ActorClass	Class of the actor to create
@param ActorName		Name of the actor to create. Name collision will be performed before naming the asset
@returns				The actor newly created
```

<a id="sym-188115"></a>

## UDataprepActionAsset::OnRemoveObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 432 · prototype

```
void UDataprepActionAsset::OnRemoveObject(UObject * Object,bool bLocalContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187480)

Комментарий исходника

```
Remove an object from the Dataprep's and/or action's working set
@param Object			Object to be removed from the working set 
@param bLocalContext		If set to true, the object is removed from the current working set.
						The object will not be accessible to any subsequent operation using the current context.
						If set to false, the object is removed from the Dataprep's working set.
						The object will not be accessible to any subsequent operation in the Dataprep's pipeline.
```

<a id="sym-188116"></a>

## UDataprepActionAsset::OnAssetsModified

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 438 · prototype

```
void UDataprepActionAsset::OnAssetsModified(TArray<UObject * > Assets)
```

[Разбор связанной реализации](symbols-0188.md#sym-187481)

Комментарий исходника

```
Add an array of assets to the list of modified assets
@param Assets		An array of assets which have been modifed
```

<a id="sym-188117"></a>

## UDataprepActionAsset::OnDeleteObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 448 · prototype

```
void UDataprepActionAsset::OnDeleteObjects(TArray<UObject * > Objects)
```

[Разбор связанной реализации](symbols-0188.md#sym-187482)

Комментарий исходника

```
Delete an array of objects from the Dataprep's and action's working set
@param Objects		The array of objects to delete
@remark	The deletion of the object is deferred. However, if the object is not an asset, it is removed from
		the Dataprep's transient world. If the object is an asset, it is moved to the transient package, no
		action is taken to clean up any object referencing this asset.
@remark	After execution, the object is not accessible by any subsequent operation in the Dataprep's pipeline.
```

<a id="sym-188118"></a>

## UDataprepActionAsset::ProcessWorkingSetChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 454 · prototype

```
void UDataprepActionAsset::ProcessWorkingSetChanged()
```

[Разбор связанной реализации](symbols-0188.md#sym-187483)

Комментарий исходника

```
Executes the deletion and removal requested by an operation after its execution
Notifies any observer about what has changed
```

<a id="sym-188119"></a>

## UDataprepActionAsset::GetAssetOuterByClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 457 · prototype

```
UObject * UDataprepActionAsset::GetAssetOuterByClass(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-0188.md#sym-187484)

Комментарий исходника

```
Returns the outer to be used according to an asset's class
```

<a id="sym-188120"></a>

## UDataprepActionAsset::AddAssetToContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 460 · prototype

```
void UDataprepActionAsset::AddAssetToContext(UObject * NewAsset,const TCHAR * DesiredName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187478)

Комментарий исходника

```
Add an asset to the execution context
```

<a id="sym-188121"></a>

## UDataprepActionAsset::DuplicateStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepActionAsset.h, строка 463 · prototype

```
UDataprepActionStep * UDataprepActionAsset::DuplicateStep(const UDataprepActionStep * InActionStep)
```

[Разбор связанной реализации](symbols-0188.md#sym-187453)

Комментарий исходника

```
Creates a copy af action step, including its parameterization
```

<a id="sym-188122"></a>

## UDataprepAsset::~UDataprepAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 35 · prototype

```
UDataprepAsset::~UDataprepAsset()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188123"></a>

## UDataprepAsset::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 38 · prototype

```
void UDataprepAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0188.md#sym-187485)

Комментарий исходника

```
UObject interface
```

<a id="sym-188124"></a>

## UDataprepAsset::Rename

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 39 · prototype

```
bool UDataprepAsset::Rename(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

[Разбор связанной реализации](symbols-0188.md#sym-187486)

<a id="sym-188125"></a>

## UDataprepAsset::PreEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 40 · prototype

```
void UDataprepAsset::PreEditUndo()
```

[Разбор связанной реализации](symbols-0188.md#sym-187488)

<a id="sym-188126"></a>

## UDataprepAsset::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 41 · prototype

```
void UDataprepAsset::PostEditUndo()
```

[Разбор связанной реализации](symbols-0188.md#sym-187489)

<a id="sym-188127"></a>

## UDataprepAsset::PostDuplicate

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 42 · prototype

```
void UDataprepAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0188.md#sym-187490)

<a id="sym-188128"></a>

## UDataprepAsset::ExecuteRecipe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 46 · prototype

```
void UDataprepAsset::ExecuteRecipe(const TSharedPtr<FDataprepActionContext> & InActionsContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187493)

Комментарий исходника

```
UDataprepAssetInterface interface
```

<a id="sym-188129"></a>

## UDataprepAsset::HasActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 47 · function

```
bool UDataprepAsset::HasActions() const
```

AST · строки 47–47

```
47 Возвращает ActionAssets.Num() > 0
```

<a id="sym-188130"></a>

## UDataprepAsset::GetActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 48 · function

```
const TArray<UDataprepActionAsset * > & UDataprepAsset::GetActions() const
```

Границы Ctags · строки 48–48

```
48 Возвращает ActionAssets
```

<a id="sym-188131"></a>

## UDataprepAsset::GetCopyOfActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 50 · prototype

```
TArray<UDataprepActionAsset * > UDataprepAsset::GetCopyOfActions(TMap<UObject *,UObject * > & OutOriginalToCopy) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187494)

<a id="sym-188132"></a>

## UDataprepAsset::GetActionCount

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 54 · function

```
int32 UDataprepAsset::GetActionCount() const
```

Возвращает результат ActionAssets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает ActionAssets.Num()
```

<a id="sym-188133"></a>

## UDataprepAsset::GetAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 56 · function

```
UDataprepActionAsset * UDataprepAsset::GetAction(int32 Index)
```

AST · строки 56–59

```
58 Возвращает const_cast<UDataprepActionAsset*>( static_cast<const UDataprepAsset*>(this)->GetAction(Index) )
```

<a id="sym-188134"></a>

## UDataprepAsset::GetAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 61 · prototype

```
const UDataprepActionAsset * UDataprepAsset::GetAction(int32 Index) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187491)

<a id="sym-188135"></a>

## UDataprepAsset::GetActionIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 63 · function

```
int32 UDataprepAsset::GetActionIndex(UDataprepActionAsset * ActionAsset) const
```

Возвращает результат ActionAssets.Find с аргументами ActionAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает ActionAssets.Find(ActionAsset)
```

<a id="sym-188136"></a>

## UDataprepAsset::AddAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 74 · prototype

```
int32 UDataprepAsset::AddAction(const UDataprepActionAsset * Action=nullptr)
```

[Разбор связанной реализации](symbols-0188.md#sym-187502)

Комментарий исходника

```
Add a copy of the action to the Dataprep asset
@param Action The action we want to duplicate in the Dataprep asset. Parameter can be null
@return The index of the added action or index none if the action is invalid
@remark If action is nullptr, a new DataprepActionAsset is simply created
```

<a id="sym-188137"></a>

## UDataprepAsset::AddAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 83 · prototype

```
int32 UDataprepAsset::AddAction(const TArray<const UDataprepActionStep * > & ActionSteps)
```

[Разбор связанной реализации](symbols-0188.md#sym-187504)

Комментарий исходника

```
Creates an action from the array of action steps or one action per action steps
then add the action(s) to the Dataprep asset
@param ActionSteps The array of action steps to process
@param bCreateOne Indicates if one or more action assets should be created. By default one is created
@return The index of the last added action or index none if the action is invalid
```

<a id="sym-188138"></a>

## UDataprepAsset::AddActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 91 · prototype

```
int32 UDataprepAsset::AddActions(const TArray<const UDataprepActionAsset * > & Actions)
```

[Разбор связанной реализации](symbols-0188.md#sym-187503)

Комментарий исходника

```
Add the actions to the Dataprep asset
@param Actions The array of action to add
@param bCreateOne Indicates if one or more action assets should be created. By default one is created
@return The index of the last added action or index none if the action is invalid
```

<a id="sym-188139"></a>

## UDataprepAsset::InsertAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 99 · prototype

```
bool UDataprepAsset::InsertAction(int32 Index)
```

[Разбор связанной реализации](symbols-0188.md#sym-187507)

Комментарий исходника

```
Creates a new action 
then insert the action to the Dataprep asset at the requested index
@param Index The index at which the insertion must happen
@return True if the insertion is successful, false if the index is invalid
```

<a id="sym-188140"></a>

## UDataprepAsset::InsertAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 108 · prototype

```
bool UDataprepAsset::InsertAction(const TArray<const UDataprepActionStep * > & InActionSteps,int32 Index)
```

[Разбор связанной реализации](symbols-0188.md#sym-187508)

Комментарий исходника

```
Creates an action from the array of action steps or one action per action steps
then insert the action(s) to the Dataprep asset at the requested index
@param ActionSteps The array of action steps to process
@param Index The index at which the insertion must happen
@return True if the insertion is successful, false if the action steps or the index are invalid
```

<a id="sym-188141"></a>

## UDataprepAsset::InsertAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 116 · prototype

```
bool UDataprepAsset::InsertAction(const UDataprepActionAsset * InAction,int32 Index)
```

[Разбор связанной реализации](symbols-0188.md#sym-187505)

Комментарий исходника

```
Insert a copy of the action to the Dataprep asset at the requested index
@param Action The action we want to duplicate in the Dataprep asset
@param Index The index at which the insertion must happen
@return True if the insertion is successful, false if the action or the index are invalid
```

<a id="sym-188142"></a>

## UDataprepAsset::InsertActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 124 · prototype

```
bool UDataprepAsset::InsertActions(const TArray<const UDataprepActionAsset * > & InActions,int32 Index)
```

[Разбор связанной реализации](symbols-0188.md#sym-187506)

Комментарий исходника

```
Insert a copy of each action into the Dataprep asset at the requested index
@param Actions The array of actions to insert
@param Index The index at which the insertion must happen
@return True if the insertion is successful, false if the actions or the index are invalid
```

<a id="sym-188143"></a>

## UDataprepAsset::MoveAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 133 · prototype

```
bool UDataprepAsset::MoveAction(int32 SourceIndex,int32 DestinationIndex)
```

[Разбор связанной реализации](symbols-0188.md#sym-187509)

Комментарий исходника

```
Move an action to another spot in the order of actions
This operation take O(n) time. Where n is the absolute value of SourceIndex - DestinationIndex
@param SourceIndex The Index of the action to move
@param DestinationIndex The index of where the action will be move to
@return True if the action was moved
```

<a id="sym-188144"></a>

## UDataprepAsset::MoveActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 142 · prototype

```
bool UDataprepAsset::MoveActions(int32 FirstIndex,int32 Count,int32 MovePositions)
```

[Разбор связанной реализации](symbols-0188.md#sym-187510)

Комментарий исходника

```
Move group of actions to another spot in the order of actions
@param FirstIndex The Index of the first action to move
@param Count Number of actions to move
@param MovePositions How many positions/offset (can be negative too) to move the actions
@return True if the action group was moved
```

<a id="sym-188145"></a>

## UDataprepAsset::SwapActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 149 · prototype

```
bool UDataprepAsset::SwapActions(int32 FirstActionIndex,int32 SecondActionIndex)
```

[Разбор связанной реализации](symbols-0188.md#sym-187511)

Комментарий исходника

```
Swap the actions of a Dataprep asset
@param FirstActionIndex The index of the first action
@param SecondActionIndex The index of the second action
```

<a id="sym-188146"></a>

## UDataprepAsset::RemoveAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 157 · prototype

```
bool UDataprepAsset::RemoveAction(int32 Index,bool bDiscardParametrization=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187512)

Комментарий исходника

```
Remove an action from the Dataprep asset
@param Index The index of the action to remove
@param bDiscardParametrization If true, remove parameterization associated with action steps
@return True if the action was removed
```

<a id="sym-188147"></a>

## UDataprepAsset::RemoveActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 165 · prototype

```
bool UDataprepAsset::RemoveActions(const TArray<int32> & Indices,bool bDiscardParametrization=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187513)

Комментарий исходника

```
Remove a set of actions from the Dataprep asset
@param Index The index of the action to remove
@param bDiscardParametrization If true, remove parameterization associated with action steps
@return True if the action was removed
```

<a id="sym-188148"></a>

## UDataprepAsset::DECLARE_EVENT_TwoParams

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 171 · function

```
UDataprepAsset::DECLARE_EVENT_TwoParams(UDataprepAsset,FOnDataprepActionAssetChange,UObject *,FDataprepAssetChangeType)
```

Границы Ctags · строки 171–172

```
172 Возвращает OnActionChanged
```

<a id="sym-188149"></a>

## UDataprepAsset::DECLARE_EVENT_OneParam

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 177 · function

```
UDataprepAsset::DECLARE_EVENT_OneParam(UDataprepAsset,FOnStepObjectsAboutToBeRemoved,const TArrayView<UDataprepParameterizableObject * > &)
```

Границы Ctags · строки 177–178

```
178 Возвращает OnStepObjectsAboutToBeRemoved
```

<a id="sym-188150"></a>

## UDataprepAsset::FRestrictedToActionAsset::NotifyAssetOfTheRemovalOfSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 184 · prototype

```
void UDataprepAsset::FRestrictedToActionAsset::NotifyAssetOfTheRemovalOfSteps(UDataprepAsset & DataprepAsset,const TArrayView<UDataprepParameterizableObject * > & StepObjects)
```

[Разбор связанной реализации](symbols-0188.md#sym-187501)

<a id="sym-188151"></a>

## UDataprepAsset::CreateParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 187 · prototype

```
bool UDataprepAsset::CreateParameterization()
```

[Разбор связанной реализации](symbols-0188.md#sym-187492)

<a id="sym-188152"></a>

## UDataprepAsset::DECLARE_EVENT_OneParam

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 197 · prototype

```
UDataprepAsset::DECLARE_EVENT_OneParam(UDataprepParameterization,FDataprepParameterizationStatusForObjectsChanged,const TSet<UObject * > *)
```

Явное объявление · строки 197–197

```
Объявляет событие. Аргументы объявления — (UDataprepParameterization,FDataprepParameterizationStatusForObjectsChanged,const TSet<UObject * > *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-188153"></a>

## UDataprepAsset::GetParameterizationObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 201 · prototype

```
UObject * UDataprepAsset::GetParameterizationObject()
```

[Разбор связанной реализации](symbols-0188.md#sym-187495)

Комментарий исходника

```
Internal Use only (the current implementation might be subject to change)
```

<a id="sym-188154"></a>

## UDataprepAsset::BindObjectPropertyToParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 203 · prototype

```
void UDataprepAsset::BindObjectPropertyToParameterization(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & InPropertyChain,const FName & Name)
```

[Разбор связанной реализации](symbols-0188.md#sym-187496)

<a id="sym-188155"></a>

## UDataprepAsset::IsObjectPropertyBinded

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 205 · prototype

```
bool UDataprepAsset::IsObjectPropertyBinded(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & InPropertyChain) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187497)

<a id="sym-188156"></a>

## UDataprepAsset::GetNameOfParameterForObjectProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 207 · prototype

```
FName UDataprepAsset::GetNameOfParameterForObjectProperty(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & InPropertyChain) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187498)

<a id="sym-188157"></a>

## UDataprepAsset::RemoveObjectPropertyFromParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 209 · prototype

```
void UDataprepAsset::RemoveObjectPropertyFromParameterization(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & InPropertyChain)
```

[Разбор связанной реализации](symbols-0188.md#sym-187499)

<a id="sym-188158"></a>

## UDataprepAsset::GetExistingParameterNamesForType

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 211 · prototype

```
void UDataprepAsset::GetExistingParameterNamesForType(FProperty * Property,bool bIsDescribingFullProperty,TSet<FString> & OutValidExistingNames,TSet<FString> & OutInvalidNames) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187500)

<a id="sym-188159"></a>

## UDataprepAsset::GetDataprepParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 214 · function

```
UDataprepParameterization * UDataprepAsset::GetDataprepParameterization()
```

AST · строки 214–214

```
214 Возвращает Parameterization
```

<a id="sym-188160"></a>

## UDataprepAsset::OnOldAssetLoaded

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 234 · prototype

```
void UDataprepAsset::OnOldAssetLoaded(UObject * Asset)
```

[Разбор связанной реализации](symbols-0188.md#sym-187514)

Комментарий исходника

```
Handler for when an Dataprep asset from version prior to 4.25 is loaded
```

<a id="sym-188161"></a>

## UDataprepAsset::HashActionsAppearance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAsset.h, строка 237 · prototype

```
FString UDataprepAsset::HashActionsAppearance() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187487)

Комментарий исходника

```
Create string hash from all of the current actions's appearances
```

<a id="sym-188162"></a>

## UDataprepAssetInstance::UDataprepAssetInstance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 27 · function

```
UDataprepAssetInstance::UDataprepAssetInstance()
```

AST · строки 27–30

```
28 Инициализирует — : Parent(nullptr)
29 Пустое тело функции.
```

<a id="sym-188163"></a>

## UDataprepAssetInstance::~UDataprepAssetInstance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 32 · prototype

```
UDataprepAssetInstance::~UDataprepAssetInstance()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188164"></a>

## UDataprepAssetInstance::PostEditChangeProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 35 · prototype

```
void UDataprepAssetInstance::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187515)

Комментарий исходника

```
UObject interface
```

<a id="sym-188165"></a>

## UDataprepAssetInstance::ExecuteRecipe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 39 · prototype

```
void UDataprepAssetInstance::ExecuteRecipe(const TSharedPtr<FDataprepActionContext> & InActionsContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187516)

Комментарий исходника

```
UDataprepAssetInterface interface
```

<a id="sym-188166"></a>

## UDataprepAssetInstance::HasActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 40 · function

```
bool UDataprepAssetInstance::HasActions() const
```

AST · строки 40–40

```
40 Возвращает Parent ? Parent->HasActions() : false
```

<a id="sym-188167"></a>

## UDataprepAssetInstance::GetParameterizationObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 41 · prototype

```
UObject * UDataprepAssetInstance::GetParameterizationObject()
```

[Разбор связанной реализации](symbols-0188.md#sym-187517)

<a id="sym-188168"></a>

## UDataprepAssetInstance::GetActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 42 · prototype

```
const TArray<UDataprepActionAsset * > & UDataprepAssetInstance::GetActions() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187519)

<a id="sym-188169"></a>

## UDataprepAssetInstance::GetCopyOfActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 44 · prototype

```
TArray<UDataprepActionAsset * > UDataprepAssetInstance::GetCopyOfActions(TMap<UObject *,UObject * > & OutOriginalToCopy) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187518)

<a id="sym-188170"></a>

## UDataprepAssetInstance::GetParent

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 48 · function

```
const UDataprepAssetInterface * UDataprepAssetInstance::GetParent() const
```

AST · строки 48–48

```
48 Возвращает Parent
```

<a id="sym-188171"></a>

## UDataprepAssetInstance::SetParent

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 49 · prototype

```
bool UDataprepAssetInstance::SetParent(UDataprepAssetInterface * InParent,bool bNotifyChanges=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187520)

<a id="sym-188172"></a>

## UDataprepAssetInstance::DECLARE_EVENT

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 55 · function

```
UDataprepAssetInstance::DECLARE_EVENT(UDataprepAssetInstance,FOnDataprepAssetInstanceChanged)
```

Границы Ctags · строки 55–56

```
56 Возвращает OnParentChanged
```

<a id="sym-188173"></a>

## UDataprepAssetInstance::GetRootParent

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInstance.h, строка 71 · prototype

```
UDataprepAsset * UDataprepAssetInstance::GetRootParent(UDataprepAssetInterface * InParent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187521)

Комментарий исходника

```
Returns a pointer to the UDataprepAsset
```

<a id="sym-188174"></a>

## UDataprepRecipeInterface::DECLARE_EVENT

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 49 · function

```
UDataprepRecipeInterface::DECLARE_EVENT(UDataprepRecipeInterface,FOnDataprepRecipeChanged)
```

Границы Ctags · строки 49–50

```
50 Возвращает OnChanged
```

<a id="sym-188175"></a>

## UDataprepAssetInterface::UDataprepAssetInterface

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 63 · prototype

```
UDataprepAssetInterface::UDataprepAssetInterface()
```

[Разбор связанной реализации](symbols-0188.md#sym-187522)

<a id="sym-188176"></a>

## UDataprepAssetInterface::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 66 · prototype

```
void UDataprepAssetInterface::PostLoad()
```

[Разбор связанной реализации](symbols-0188.md#sym-187523)

Комментарий исходника

```
UObject interface
```

<a id="sym-188177"></a>

## UDataprepAssetInterface::PostInitProperties

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 67 · prototype

```
void UDataprepAssetInterface::PostInitProperties()
```

[Разбор связанной реализации](symbols-0188.md#sym-187524)

<a id="sym-188178"></a>

## UDataprepAssetInterface::~UDataprepAssetInterface

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 70 · prototype

```
UDataprepAssetInterface::~UDataprepAssetInterface()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188179"></a>

## UDataprepAssetInterface::GetRecipe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 73 · function

```
const UDataprepRecipeInterface * UDataprepAssetInterface::GetRecipe() const
```

AST · строки 73–73

```
73 Возвращает Recipe
```

<a id="sym-188180"></a>

## UDataprepAssetInterface::GetRecipe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 75 · function

```
UDataprepRecipeInterface * UDataprepAssetInterface::GetRecipe()
```

AST · строки 75–75

```
75 Возвращает Recipe
```

<a id="sym-188181"></a>

## UDataprepAssetInterface::GetConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 78 · function

```
const UDataprepContentConsumer * UDataprepAssetInterface::GetConsumer() const
```

AST · строки 78–78

```
78 Возвращает Output
```

<a id="sym-188182"></a>

## UDataprepAssetInterface::GetConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 80 · function

```
UDataprepContentConsumer * UDataprepAssetInterface::GetConsumer()
```

AST · строки 80–80

```
80 Возвращает Output
```

<a id="sym-188183"></a>

## UDataprepAssetInterface::SetConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 88 · prototype

```
UDataprepContentConsumer * UDataprepAssetInterface::SetConsumer(UClass * NewConsumerClass,bool bNotifyChanges=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187525)

Комментарий исходника

```
Create a new consumer of the given class
@param NewConsumerClass	Class of the consumer create
@param bNotifyChanges	Indicates if observers should be notified of changes 
@return a pointer on the newly created consumer. Null pointer if the creation failed.
```

<a id="sym-188184"></a>

## UDataprepAssetInterface::GetProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 91 · function

```
const UDataprepAssetProducers * UDataprepAssetInterface::GetProducers() const
```

AST · строки 91–91

```
91 Возвращает Inputs
```

<a id="sym-188185"></a>

## UDataprepAssetInterface::GetProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 93 · function

```
UDataprepAssetProducers * UDataprepAssetInterface::GetProducers()
```

AST · строки 93–93

```
93 Возвращает Inputs
```

<a id="sym-188186"></a>

## UDataprepAssetInterface::RunProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 100 · prototype

```
TArray<TWeakObjectPtr<UObject>> UDataprepAssetInterface::RunProducers(const FDataprepProducerContext & InContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187526)

Комментарий исходника

```
Run all producers of the Dataprep asset
@param InContext		Context containing all the data required to properly run producers
@param OutAssets		Array of assets filled up by the producers when run
```

<a id="sym-188187"></a>

## UDataprepAssetInterface::RunConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 107 · prototype

```
bool UDataprepAssetInterface::RunConsumer(const FDataprepConsumerContext & InContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187527)

Комментарий исходника

```
Run the consumer associated with the Dataprep asset
@param InContext		Context containing all the data required to properly run a consumer
@return false if the consumer failed to execute
```

<a id="sym-188188"></a>

## UDataprepAssetInterface::ExecuteRecipe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 114 · function

```
void UDataprepAssetInterface::ExecuteRecipe(const TSharedPtr<FDataprepActionContext> & InActionsContext)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает unimplemented()
```

<a id="sym-188189"></a>

## UDataprepAssetInterface::HasActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 118 · function

```
bool UDataprepAssetInterface::HasActions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-188190"></a>

## UDataprepAssetInterface::GetActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 121 · prototype

```
const TArray<UDataprepActionAsset * > & UDataprepAssetInterface::GetActions() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187532)

Комментарий исходника

```
@return the array of actions of the recipe
```

<a id="sym-188191"></a>

## UDataprepAssetInterface::GetParameterizationObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 124 · function

```
UObject * UDataprepAssetInterface::GetParameterizationObject()
```

AST · строки 124–128

```
126 Вызывает unimplemented()
127 Возвращает {}
```

<a id="sym-188192"></a>

## UDataprepAssetInterface::DECLARE_EVENT_OneParam

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 134 · function

```
UDataprepAssetInterface::DECLARE_EVENT_OneParam(UDataprepAssetInterface,FOnDataprepAssetChanged,FDataprepAssetChangeType)
```

Границы Ctags · строки 134–135

```
135 Возвращает OnChanged
```

<a id="sym-188193"></a>

## UDataprepAssetInterface::OnProducersChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 160 · prototype

```
void UDataprepAssetInterface::OnProducersChanged(FDataprepAssetChangeType,int32)
```

[Разбор связанной реализации](symbols-0188.md#sym-187529)

Комментарий исходника

```
Answer notification that the producer has changed
@param ChangeType	Type of change made on the producers, added, removed or modified
@param Index			Index of the producer which has changed. Unused.
```

<a id="sym-188194"></a>

## UDataprepAssetInterface::OnConsumerChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 163 · prototype

```
void UDataprepAssetInterface::OnConsumerChanged()
```

[Разбор связанной реализации](symbols-0188.md#sym-187528)

Комментарий исходника

```
Answer notification that the consumer has changed
```

<a id="sym-188195"></a>

## UDataprepAssetInterface::OnRecipeChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 166 · prototype

```
void UDataprepAssetInterface::OnRecipeChanged()
```

[Разбор связанной реализации](symbols-0188.md#sym-187530)

Комментарий исходника

```
Answer notification that the recipe has changed
```

<a id="sym-188196"></a>

## UDataprepAssetInterface::ExecuteRecipe_Internal

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 169 · prototype

```
void UDataprepAssetInterface::ExecuteRecipe_Internal(const TSharedPtr<FDataprepActionContext> & InActionsContext,const TArray<UDataprepActionAsset * > & ActionAssets)
```

[Разбор связанной реализации](symbols-0188.md#sym-187531)

Комментарий исходника

```
Does the actual execution of the pipeline with the specified action list
```

<a id="sym-188197"></a>

## UDataprepAssetInterface::GetCopyOfActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetInterface.h, строка 173 · function

```
TArray<UDataprepActionAsset * > UDataprepAssetInterface::GetCopyOfActions(TMap<UObject *,UObject * > & OutOriginalToCopy) const
```

AST · строки 173–177

```
175 Вызывает unimplemented()
176 Возвращает {}
```

<a id="sym-188198"></a>

## FDataprepAssetProducer::FDataprepAssetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 21 · function

```
FDataprepAssetProducer::FDataprepAssetProducer()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-188199"></a>

## FDataprepAssetProducer::FDataprepAssetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 23 · function

```
FDataprepAssetProducer::FDataprepAssetProducer(UDataprepContentProducer * InProducer,bool bInEnabled)
```

AST · строки 23–26

```
24 Инициализирует — : Producer(InProducer) , bIsEnabled( bInEnabled )
26 Пустое тело функции.
```

<a id="sym-188200"></a>

## FDataprepAssetProducer::FDataprepAssetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 28 · function

```
FDataprepAssetProducer::FDataprepAssetProducer(UDataprepContentProducer * InProducer,bool bInEnabled,int32 SuperseedingIndex)
```

AST · строки 28–32

```
29 Инициализирует — : Producer(InProducer) , bIsEnabled( bInEnabled ) , SupersededBy( SuperseedingIndex )
32 Пустое тело функции.
```

<a id="sym-188201"></a>

## UDataprepAssetProducers::~UDataprepAssetProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 55 · prototype

```
UDataprepAssetProducers::~UDataprepAssetProducers()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188202"></a>

## UDataprepAssetProducers::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 58 · prototype

```
void UDataprepAssetProducers::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0188.md#sym-187533)

Комментарий исходника

```
UObject interface
```

<a id="sym-188203"></a>

## UDataprepAssetProducers::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 59 · prototype

```
void UDataprepAssetProducers::PostEditUndo()
```

[Разбор связанной реализации](symbols-0188.md#sym-187534)

<a id="sym-188204"></a>

## UDataprepAssetProducers::AddProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 67 · prototype

```
UDataprepContentProducer * UDataprepAssetProducers::AddProducer(UClass * ProducerClass)
```

[Разбор связанной реализации](symbols-0188.md#sym-187536)

Комментарий исходника

```
Add a producer of a given class
@param ProducerClass Class of the Producer to add
@return true if addition was successful, false otherwise
```

<a id="sym-188205"></a>

## UDataprepAssetProducers::AddProducerAutomated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 74 · prototype

```
UDataprepContentProducer * UDataprepAssetProducers::AddProducerAutomated(UClass * ProducerClass)
```

[Разбор связанной реализации](symbols-0188.md#sym-187537)

Комментарий исходника

```
Add a producer of a given class but don't pop any ui
@param ProducerClass Class of the Producer to add
@return true if addition was successful, false otherwise
```

<a id="sym-188206"></a>

## UDataprepAssetProducers::CopyProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 81 · prototype

```
UDataprepContentProducer * UDataprepAssetProducers::CopyProducer(const UDataprepContentProducer * InProducer)
```

[Разбор связанной реализации](symbols-0188.md#sym-187538)

Комментарий исходника

```
Add a copy of a producer
@param InProducer	Producer to duplicate
@return true if addition was successful, false otherwise
```

<a id="sym-188207"></a>

## UDataprepAssetProducers::RemoveProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 88 · prototype

```
bool UDataprepAssetProducers::RemoveProducer(int32 IndexToRemove)
```

[Разбор связанной реализации](symbols-0188.md#sym-187540)

Комментарий исходника

```
Remove the producer at a given index
@param IndexToRemove Index of the producer to remove
@return true if remove was successful, false otherwise
```

<a id="sym-188208"></a>

## UDataprepAssetProducers::RemoveAllProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 93 · prototype

```
void UDataprepAssetProducers::RemoveAllProducers()
```

[Разбор связанной реализации](symbols-0188.md#sym-187541)

Комментарий исходника

```
Remove all producers
```

<a id="sym-188209"></a>

## UDataprepAssetProducers::EnableProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 99 · prototype

```
void UDataprepAssetProducers::EnableProducer(int32 Index,bool bValue)
```

[Разбор связанной реализации](symbols-0188.md#sym-187542)

Комментарий исходника

```
Enable/Disable the producer at a given index
@param Index Index of the producer to update
```

<a id="sym-188210"></a>

## UDataprepAssetProducers::EnableAllProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 105 · prototype

```
bool UDataprepAssetProducers::EnableAllProducers(bool bValue)
```

[Разбор связанной реализации](symbols-0188.md#sym-187543)

Комментарий исходника

```
Enable/Disable the producer at a given index
@param Index Index of the producer to update
```

<a id="sym-188211"></a>

## UDataprepAssetProducers::ToggleProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 111 · function

```
void UDataprepAssetProducers::ToggleProducer(int32 Index)
```

AST · строки 111–114

```
113 Вызывает EnableProducer( Index, !IsProducerEnabled( Index ) )
```

<a id="sym-188212"></a>

## UDataprepAssetProducers::GetProducersCount

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 116 · function

```
int32 UDataprepAssetProducers::GetProducersCount() const
```

Возвращает результат AssetProducers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает AssetProducers.Num()
```

<a id="sym-188213"></a>

## UDataprepAssetProducers::GetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 119 · prototype

```
const UDataprepContentProducer * UDataprepAssetProducers::GetProducer(int32 Index) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187544)

Комментарий исходника

```
@return pointer on producer at Index-th position in AssetProducers array. nullptr if Index is invalid
```

<a id="sym-188214"></a>

## UDataprepAssetProducers::GetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 122 · function

```
UDataprepContentProducer * UDataprepAssetProducers::GetProducer(int32 Index)
```

AST · строки 122–125

```
124 Возвращает const_cast<UDataprepContentProducer*>( static_cast<const UDataprepAssetProducers*>(this)->GetProducer( Index ) )
```

<a id="sym-188215"></a>

## UDataprepAssetProducers::IsProducerEnabled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 128 · function

```
bool UDataprepAssetProducers::IsProducerEnabled(int32 Index) const
```

AST · строки 128–131

```
130 Возвращает AssetProducers.IsValidIndex(Index) ? AssetProducers[Index].bIsEnabled : false
```

<a id="sym-188216"></a>

## UDataprepAssetProducers::IsProducerSuperseded

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 134 · function

```
bool UDataprepAssetProducers::IsProducerSuperseded(int32 Index) const
```

AST · строки 134–137

```
136 Возвращает AssetProducers.IsValidIndex(Index) ? AssetProducers[Index].SupersededBy != INDEX_NONE && AssetProducers.IsValidIndex(AssetProducers[Index].SupersededBy) && AssetProducers[AssetProducers[Index].SupersededBy].bIsEnabled : false
```

<a id="sym-188217"></a>

## UDataprepAssetProducers::Produce

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 144 · prototype

```
TArray<TWeakObjectPtr<UObject>> UDataprepAssetProducers::Produce(const FDataprepProducerContext & InContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187535)

Комментарий исходника

```
Run all producers of the Dataprep asset
@param InContext		Context containing all the data required to properly run producers
@param OutAssets		Array of assets filled up by the producers when run
```

<a id="sym-188218"></a>

## UDataprepAssetProducers::DECLARE_EVENT_TwoParams

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 150 · function

```
UDataprepAssetProducers::DECLARE_EVENT_TwoParams(UDataprepAssetProducers,FOnDataprepProducersChanged,FDataprepAssetChangeType,int32)
```

Границы Ctags · строки 150–151

```
151 Возвращает OnChanged
```

<a id="sym-188219"></a>

## UDataprepAssetProducers::OnProducerChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 169 · prototype

```
void UDataprepAssetProducers::OnProducerChanged(const UDataprepContentProducer * InProducer)
```

[Разбор связанной реализации](symbols-0188.md#sym-187545)

Комментарий исходника

```
Answer notification that the consumer has changed
@param InProducer Producer which has changed
```

<a id="sym-188220"></a>

## UDataprepAssetProducers::AddAssetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 176 · prototype

```
int32 UDataprepAssetProducers::AddAssetProducer(const FDataprepAssetProducer & AssetProducer)
```

[Разбор связанной реализации](symbols-0188.md#sym-187539)

Комментарий исходника

```
Append an FDataprepAssetProducer
@param AssetProducer		FDataprepAssetProducer to append
@return Index of the added FDataprepAssetProducer. INDEX_NONE if the addition failed
```

<a id="sym-188221"></a>

## UDataprepAssetProducers::ValidateProducerChanges

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 185 · prototype

```
void UDataprepAssetProducers::ValidateProducerChanges(int32 Index,bool & bChangeAll)
```

[Разбор связанной реализации](symbols-0188.md#sym-187546)

Комментарий исходника

```
Helper to check superseding on all producers after changes made on one producer
@param Index Index of the producer to validate against
@param bChangeAll Set to true if changes on input producer implied changes on other producers
```

<a id="sym-188222"></a>

## UDataprepAssetProducers::AddProducer_Internal

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepAssetProducers.h, строка 187 · prototype

```
UDataprepContentProducer * UDataprepAssetProducers::AddProducer_Internal(UClass * ProducerClass,bool bIsAutomated)
```

[Разбор связанной реализации](symbols-0188.md#sym-187547)

<a id="sym-188223"></a>

## TDataprepBindingCommandChange::DECLARE_DELEGATE_RetVal

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepBindingCommandChange.h, строка 12 · prototype

```
TDataprepBindingCommandChange::DECLARE_DELEGATE_RetVal(DelatgateToBindType &,FDelegateAccessor)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (DelatgateToBindType &,FDelegateAccessor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-188224"></a>

## TDataprepBindingCommandChange::DECLARE_DELEGATE_TwoParams

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepBindingCommandChange.h, строка 13 · prototype

```
TDataprepBindingCommandChange::DECLARE_DELEGATE_TwoParams(OnUndoRedoDelegateType,ObservedObjectType &,const FDelegateHandle &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (OnUndoRedoDelegateType,ObservedObjectType &,const FDelegateHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-188225"></a>

## TDataprepBindingCommandChange::TDataprepBindingCommandChange

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepBindingCommandChange.h, строка 17 · prototype

```
TDataprepBindingCommandChange::TDataprepBindingCommandChange(bool bInWasBindingAdded,ObservedObjectType & ObservedObject,FDelegate && InBinding,FDelegateAccessor InDelegateAccessor,OnUndoRedoDelegateType && InOnApply,OnUndoRedoDelegateType && InOnRevert,const FDelegateHandle & InHandle)
```

[Разбор связанной реализации](symbols-0189.md#sym-188229)

<a id="sym-188226"></a>

## TDataprepBindingCommandChange::Apply

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepBindingCommandChange.h, строка 26 · prototype

```
void TDataprepBindingCommandChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0189.md#sym-188230)

<a id="sym-188227"></a>

## TDataprepBindingCommandChange::Revert

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepBindingCommandChange.h, строка 28 · prototype

```
void TDataprepBindingCommandChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0189.md#sym-188231)

<a id="sym-188228"></a>

## TDataprepBindingCommandChange::ToString

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepBindingCommandChange.h, строка 30 · function

```
FString TDataprepBindingCommandChange::ToString() const
```

Возвращает результат TEXT с аргументами "Binding Tracking". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TEXT("Binding Tracking")
```

<a id="sym-188229"></a>

## TDataprepBindingCommandChange::TDataprepBindingCommandChange

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepBindingCommandChange.h, строка 46 · function

```
TDataprepBindingCommandChange::TDataprepBindingCommandChange(bool bInWasBindingAdded,ObservedObjectType & ObservedObject,FDelegate && InBinding,FDelegateAccessor InDelegateAccessor,OnUndoRedoDelegateType && InOnApply,OnUndoRedoDelegateType && InOnRevert,const FDelegateHandle & InHandle)
```

AST · строки 46–63

```
55 Инициализирует — : bWasBindingAdded( bInWasBindingAdded ) , ObservedObjectWeakPtr( &ObservedObject ) , Binding( MoveTemp( InBinding ) ) , DelegateAccessor( MoveTemp( InDelegateAccessor ) ) , OnApply( MoveTemp( InOnApply ) ) , OnRevert( MoveTemp( InOnRevert ) ) , Handle( InHandle )
62 Пустое тело функции.
```

<a id="sym-188230"></a>

## TDataprepBindingCommandChange::Apply

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepBindingCommandChange.h, строка 66 · function

```
void TDataprepBindingCommandChange::Apply(UObject * Object)
```

AST · строки 66–82

```
68 Объявляет — ObservedObjectType* ObservedObject = ObservedObjectWeakPtr.Get();
69 Если ( ObservedObject && DelegateAccessor.IsBound() )
71   Объявляет — DelatgateToBindType& Delegate = DelegateAccessor.Execute();
72   Если ( bWasBindingAdded )
74     Записывает в Handle значение Delegate.Add( Binding )
76   Иначе
78     Вызывает Delegate.Remove( Handle )
80   Вызывает OnApply.ExecuteIfBound( *ObservedObject, Handle )
```

<a id="sym-188231"></a>

## TDataprepBindingCommandChange::Revert

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepBindingCommandChange.h, строка 85 · function

```
void TDataprepBindingCommandChange::Revert(UObject * Object)
```

AST · строки 85–101

```
87 Объявляет — ObservedObjectType* ObservedObject = ObservedObjectWeakPtr.Get();
88 Если ( ObservedObject && DelegateAccessor.IsBound() )
90   Объявляет — DelatgateToBindType& Delegate = DelegateAccessor.Execute();
91   Если ( bWasBindingAdded )
93     Вызывает Delegate.Remove( Handle )
95   Иначе
97     Записывает в Handle значение Delegate.Add( Binding )
99   Вызывает OnRevert.ExecuteIfBound( *ObservedObject, Handle )
```

<a id="sym-188232"></a>

## UDataprepConsumerUserData::AddMarker

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 25 · function

```
void UDataprepConsumerUserData::AddMarker(const FString & MarkerName,const FString & Value)
```

AST · строки 25–28

```
27 Записывает в Markers.FindOrAdd(MarkerName) значение Value
```

<a id="sym-188233"></a>

## UDataprepConsumerUserData::GetMarker

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 30 · prototype

```
const FString & UDataprepConsumerUserData::GetMarker(const FString & MarkerName) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187548)

<a id="sym-188234"></a>

## FDataprepConsumerContext::FDataprepConsumerContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 40 · function

```
FDataprepConsumerContext::FDataprepConsumerContext()
```

AST · строки 40–40

```
40 Инициализирует — : bSilentMode(false)
40 Пустое тело функции.
```

<a id="sym-188235"></a>

## FDataprepConsumerContext::SetWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 42 · function

```
FDataprepConsumerContext & FDataprepConsumerContext::SetWorld(UWorld * InWorld)
```

Границы Ctags · строки 42–46

```
44 Записывает в WorldPtr значение TWeakObjectPtr<UWorld>(InWorld)
45 Возвращает *this
```

<a id="sym-188236"></a>

## FDataprepConsumerContext::SetAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 48 · function

```
FDataprepConsumerContext & FDataprepConsumerContext::SetAssets(TArray<TWeakObjectPtr<UObject>> & InAssets)
```

Границы Ctags · строки 48–53

```
50 Вызывает Assets.Empty(InAssets.Num())
51 Вызывает Assets.Append(InAssets)
52 Возвращает *this
```

<a id="sym-188237"></a>

## FDataprepConsumerContext::SetProgressReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 55 · function

```
FDataprepConsumerContext & FDataprepConsumerContext::SetProgressReporter(const TSharedPtr<IDataprepProgressReporter> & InProgressReporter)
```

Границы Ctags · строки 55–59

```
57 Записывает в ProgressReporterPtr значение InProgressReporter
58 Возвращает *this
```

<a id="sym-188238"></a>

## FDataprepConsumerContext::SetLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 61 · function

```
FDataprepConsumerContext & FDataprepConsumerContext::SetLogger(const TSharedPtr<IDataprepLogger> & InLogger)
```

Границы Ctags · строки 61–65

```
63 Записывает в LoggerPtr значение InLogger
64 Возвращает *this
```

<a id="sym-188239"></a>

## FDataprepConsumerContext::SetTransientContentFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 67 · function

```
FDataprepConsumerContext & FDataprepConsumerContext::SetTransientContentFolder(const FString & InTransientContentFolder)
```

Границы Ctags · строки 67–71

```
69 Записывает в TransientContentFolder значение InTransientContentFolder
70 Возвращает *this
```

<a id="sym-188240"></a>

## FDataprepConsumerContext::SetSilentMode

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 73 · function

```
FDataprepConsumerContext & FDataprepConsumerContext::SetSilentMode(bool InSilentMode)
```

Границы Ctags · строки 73–77

```
75 Записывает в bSilentMode значение InSilentMode
76 Возвращает *this
```

<a id="sym-188241"></a>

## UDataprepContentConsumer::UDataprepContentConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 113 · prototype

```
UDataprepContentConsumer::UDataprepContentConsumer()
```

[Разбор связанной реализации](symbols-0188.md#sym-187549)

<a id="sym-188242"></a>

## UDataprepContentConsumer::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 116 · prototype

```
void UDataprepContentConsumer::PostEditUndo()
```

[Разбор связанной реализации](symbols-0188.md#sym-187550)

Комментарий исходника

```
UObject interface
```

<a id="sym-188243"></a>

## UDataprepContentConsumer::Consume

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 127 · prototype

```
bool UDataprepContentConsumer::Consume(const FDataprepConsumerContext & InContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187551)

Комментарий исходника

```
Successively calls Initialize, Run and Reset.
@param InContext : The world the consumer must process on. This world must be assumed to be transient.
@return true if the calls were successful, false otherwise
@remark A copy of the incoming context is made by the consumer. The internal context is cleared by a call to Reset
@remark If TargetContentFolder member is empty, it is set to the package path of the consumer
@remark The consumer is expected to remove objects it has consumed from the world and/or assets' array
```

<a id="sym-188244"></a>

## UDataprepContentConsumer::GetLabel

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 130 · function

```
const FText & UDataprepContentConsumer::GetLabel() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 130–130

```
130 Возвращает FText::GetEmpty()
```

<a id="sym-188245"></a>

## UDataprepContentConsumer::GetDescription

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 136 · function

```
const FText & UDataprepContentConsumer::GetDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–136

```
136 Возвращает FText::GetEmpty()
```

<a id="sym-188246"></a>

## UDataprepContentConsumer::SetLevelName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 146 · prototype

```
bool UDataprepContentConsumer::SetLevelName(const FString & InLevelName,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0188.md#sym-187556)

Комментарий исходника

```
Sets the name of the level the consumer should move objects to if applicable.
@param InLevelName : New name for the consumer's level.
@param OutFailureReason : String explaining reason of failure to set the level name
@return true if the name has been successfully set
@remark if InLevelName is empty or equal to 'current' (case insensitive), no change is made
```

<a id="sym-188247"></a>

## UDataprepContentConsumer::SetLevelNameAutomated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 157 · prototype

```
bool UDataprepContentConsumer::SetLevelNameAutomated(const FString & InLevelName,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0188.md#sym-187557)

Комментарий исходника

```
Sets the name of the level the consumer should move objects to if applicable.
This version won't pop any ui
@param InLevelName : New name for the consumer's level.
@param OutFailureReason : String explaining reason of failure to set the level name
@return true if the name has been successfully set
@remark if InLevelName is empty or equal to 'current' (case insensitive), no change is made
```

<a id="sym-188248"></a>

## UDataprepContentConsumer::GetLevelName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 160 · function

```
const FString & UDataprepContentConsumer::GetLevelName()
```

Границы Ctags · строки 160–160

```
160 Возвращает LevelName
```

<a id="sym-188249"></a>

## UDataprepContentConsumer::SetTargetContentFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 171 · prototype

```
bool UDataprepContentConsumer::SetTargetContentFolder(const FString & InTargetContentFolder,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0188.md#sym-187552)

Комментарий исходника

```
Sets the path of the package the consumer should move assets to if applicable.
Generally, this package path is substituted to the temporary path the assets are in
@param InTargetContentFolder : Path of the package to save any assets in
@param OutFailureReason : String explaining reason of failure to set the target content folder
@return true if the assignment has been successful, false otherwise
@remark if InPackagePath is empty the package path of the consumer is used
```

<a id="sym-188250"></a>

## UDataprepContentConsumer::SetTargetContentFolderAutomated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 183 · prototype

```
bool UDataprepContentConsumer::SetTargetContentFolderAutomated(const FString & InTargetContentFolder,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0188.md#sym-187553)

Комментарий исходника

```
Sets the path of the package the consumer should move assets to if applicable.
This version won't pop any ui
Generally, this package path is substituted to the temporary path the assets are in
@param InTargetContentFolder : Path of the package to save any assets in
@param OutFailureReason : String explaining reason of failure to set the target content folder
@return true if the assignment has been successful, false otherwise
@remark if InPackagePath is empty the package path of the consumer is used
```

<a id="sym-188251"></a>

## UDataprepContentConsumer::GetTargetContentFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 186 · function

```
const FString & UDataprepContentConsumer::GetTargetContentFolder()
```

Границы Ctags · строки 186–186

```
186 Возвращает TargetContentFolder
```

<a id="sym-188252"></a>

## UDataprepContentConsumer::GetTargetPackagePath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 191 · prototype

```
FString UDataprepContentConsumer::GetTargetPackagePath() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187555)

Комментарий исходника

```
Returns a well-formed path to use when calling CreatePackage to create the target package.
```

<a id="sym-188253"></a>

## UDataprepContentConsumer::DECLARE_EVENT

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 197 · function

```
UDataprepContentConsumer::DECLARE_EVENT(UDataprepContentConsumer,FDataprepConsumerChanged)
```

Границы Ctags · строки 197–201

```
200 Возвращает OnChanged
```

<a id="sym-188254"></a>

## UDataprepContentConsumer::SetLevelNameImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 216 · prototype

```
bool UDataprepContentConsumer::SetLevelNameImplementation(const FString & InLevelName,FText & OutFailureReason,const bool bIsAutomated)
```

[Разбор связанной реализации](symbols-0188.md#sym-187558)

Комментарий исходника

```
Sets the name of the level the consumer should move objects to if applicable.
@param InLevelName : New name for the consumer's level.
@param OutFailureReason : String explaining reason of failure to set the level name
@param bIsAutomated If it is true the function shouldn't require any feedback from the user
@return true if the name has been successfully set
@remark if InLevelName is empty or equal to 'current' (case insensitive), no change should be made
```

<a id="sym-188255"></a>

## UDataprepContentConsumer::SetTargetContentFolderImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 227 · prototype

```
bool UDataprepContentConsumer::SetTargetContentFolderImplementation(const FString & InTargetContentFolder,FText & OutFailureReason,const bool bIsAutomated)
```

[Разбор связанной реализации](symbols-0188.md#sym-187554)

Комментарий исходника

```
Sets the path of the package the consumer should move assets to if applicable.
Generally, this package path is substituted to the temporary path the assets are in
@param InTargetContentFolder : Path of the package to save any assets in
@param OutFailureReason : String explaining reason of failure to set the target content folder
@param bIsAutomated If it is true the function shouldn't require any feedback from the user
@return true if the assignment has been successful, false otherwise
@remark if InPackagePath is empty the package path of the consumer is used
```

<a id="sym-188256"></a>

## UDataprepContentConsumer::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 233 · function

```
bool UDataprepContentConsumer::Initialize()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–233

```
233 Возвращает false
```

<a id="sym-188257"></a>

## UDataprepContentConsumer::Run

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 236 · function

```
bool UDataprepContentConsumer::Run()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–236

```
236 Возвращает false
```

<a id="sym-188258"></a>

## UDataprepContentConsumer::Reset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 242 · function

```
void UDataprepContentConsumer::Reset()
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-188259"></a>

## UDataprepContentConsumer::LogInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 245 · function

```
void UDataprepContentConsumer::LogInfo(const FText & Message)
```

AST · строки 245–251

```
247 Если ( Context.LoggerPtr.IsValid() )
249   Вызывает Context.LoggerPtr->LogInfo( Message, *this )
```

<a id="sym-188260"></a>

## UDataprepContentConsumer::LogWarning

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 253 · function

```
void UDataprepContentConsumer::LogWarning(const FText & Message)
```

AST · строки 253–259

```
255 Если ( Context.LoggerPtr.IsValid() )
257   Вызывает Context.LoggerPtr->LogWarning( Message, *this )
```

<a id="sym-188261"></a>

## UDataprepContentConsumer::LogError

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 261 · function

```
void UDataprepContentConsumer::LogError(const FText & Message)
```

AST · строки 261–267

```
263 Если ( Context.LoggerPtr.IsValid() )
265   Вызывает Context.LoggerPtr->LogError( Message, *this )
```

<a id="sym-188262"></a>

## UDataprepContentConsumer::AddDataprepAssetUserData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentConsumer.h, строка 285 · prototype

```
void UDataprepContentConsumer::AddDataprepAssetUserData()
```

[Разбор связанной реализации](symbols-0188.md#sym-187559)

Комментарий исходника

```
Add a UDataprepAssetUserData object to each asset's and root component's AssetUserData
```

<a id="sym-188263"></a>

## FDataprepProducerContext::FDataprepProducerContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 20 · function

```
FDataprepProducerContext::FDataprepProducerContext()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-188264"></a>

## FDataprepProducerContext::SetWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 38 · function

```
FDataprepProducerContext & FDataprepProducerContext::SetWorld(UWorld * InWorld)
```

Границы Ctags · строки 38–42

```
40 Записывает в WorldPtr значение TWeakObjectPtr< UWorld >(InWorld)
41 Возвращает *this
```

<a id="sym-188265"></a>

## FDataprepProducerContext::SetRootPackage

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 44 · function

```
FDataprepProducerContext & FDataprepProducerContext::SetRootPackage(UPackage * InRootPackage)
```

Границы Ctags · строки 44–48

```
46 Записывает в RootPackagePtr значение TWeakObjectPtr< UPackage >(InRootPackage)
47 Возвращает *this
```

<a id="sym-188266"></a>

## FDataprepProducerContext::SetProgressReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 50 · function

```
FDataprepProducerContext & FDataprepProducerContext::SetProgressReporter(const TSharedPtr<IDataprepProgressReporter> & InProgressReporter)
```

Границы Ctags · строки 50–54

```
52 Записывает в ProgressReporterPtr значение InProgressReporter
53 Возвращает *this
```

<a id="sym-188267"></a>

## FDataprepProducerContext::SetLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 56 · function

```
FDataprepProducerContext & FDataprepProducerContext::SetLogger(const TSharedPtr<IDataprepLogger> & InLogger)
```

Границы Ctags · строки 56–60

```
58 Записывает в LoggerPtr значение InLogger
59 Возвращает *this
```

<a id="sym-188268"></a>

## UDataprepContentProducer::Produce

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 82 · prototype

```
bool UDataprepContentProducer::Produce(const FDataprepProducerContext & InContext,TArray<TWeakObjectPtr<UObject>> & OutAssets)
```

[Разбор связанной реализации](symbols-0188.md#sym-187562)

Комментарий исходника

```
Successively calls the Initialize, Execute and Reset methods
Additionally, to avoid naming collision, rename the newly created actors to include the producer's namespace.
@param InContext		Context containing all the data required to perform a run.
@param OutAssets		Array of assets created by the producer
@param OutReason		Text containing description of failure if the method returns false

@remark The world in the context should be assumed to be transient
```

<a id="sym-188269"></a>

## UDataprepContentProducer::GetLabel

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 85 · function

```
const FText & UDataprepContentProducer::GetLabel() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает FText::GetEmpty()
```

<a id="sym-188270"></a>

## UDataprepContentProducer::GetDescription

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 91 · function

```
const FText & UDataprepContentProducer::GetDescription() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–91

```
91 Возвращает FText::GetEmpty()
```

<a id="sym-188271"></a>

## UDataprepContentProducer::GetNamespace

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 97 · prototype

```
FString UDataprepContentProducer::GetNamespace() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187561)

Комментарий исходника

```
Text briefly describing what the producer is doing to populate the world and assets.
Note: This text will be used as a tooltip in the UI.
```

<a id="sym-188272"></a>

## UDataprepContentProducer::DECLARE_EVENT_OneParam

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 104 · function

```
UDataprepContentProducer::DECLARE_EVENT_OneParam(UDataprepContentProducer,FDataprepProducerChanged,const UDataprepContentProducer *)
```

Границы Ctags · строки 104–108

```
107 Возвращает OnChanged
```

<a id="sym-188273"></a>

## UDataprepContentProducer::Supersede

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 116 · function

```
bool UDataprepContentProducer::Supersede(const UDataprepContentProducer * OtherProducer) const
```

AST · строки 116–116

```
116 Вызывает unimplemented()
116 Возвращает true
```

<a id="sym-188274"></a>

## UDataprepContentProducer::CanAddToProducersArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 122 · function

```
bool UDataprepContentProducer::CanAddToProducersArray(bool bIsAutomated)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–125

```
124 Возвращает true
```

<a id="sym-188275"></a>

## UDataprepContentProducer::IsActive

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 131 · function

```
bool UDataprepContentProducer::IsActive()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 131–134

```
133 Возвращает true
```

<a id="sym-188276"></a>

## UDataprepContentProducer::IsCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 137 · function

```
bool UDataprepContentProducer::IsCancelled()
```

AST · строки 137–137

```
137 Возвращает Context.ProgressReporterPtr.IsValid() ? Context.ProgressReporterPtr->IsWorkCancelled() : false
```

<a id="sym-188277"></a>

## UDataprepContentProducer::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 146 · function

```
bool UDataprepContentProducer::Initialize()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–146

```
146 Возвращает false
```

<a id="sym-188278"></a>

## UDataprepContentProducer::Execute

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 152 · function

```
bool UDataprepContentProducer::Execute(TArray<TWeakObjectPtr<UObject>> & OutAssets)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-188279"></a>

## UDataprepContentProducer::Reset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 158 · function

```
void UDataprepContentProducer::Reset()
```

Границы Ctags · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-188280"></a>

## UDataprepContentProducer::LogInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 161 · function

```
void UDataprepContentProducer::LogInfo(const FText & Message)
```

AST · строки 161–167

```
163 Если ( Context.LoggerPtr.IsValid() )
165   Вызывает Context.LoggerPtr->LogInfo( Message, *this )
```

<a id="sym-188281"></a>

## UDataprepContentProducer::LogWarning

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 169 · function

```
void UDataprepContentProducer::LogWarning(const FText & Message)
```

AST · строки 169–175

```
171 Если ( Context.LoggerPtr.IsValid() )
173   Вызывает Context.LoggerPtr->LogWarning( Message, *this )
```

<a id="sym-188282"></a>

## UDataprepContentProducer::LogError

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 177 · function

```
void UDataprepContentProducer::LogError(const FText & Message)
```

AST · строки 177–183

```
179 Если ( Context.LoggerPtr.IsValid() )
181   Вызывает Context.LoggerPtr->LogError( Message, *this )
```

<a id="sym-188283"></a>

## UDataprepContentProducer::IsValid

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 186 · function

```
bool UDataprepContentProducer::IsValid()
```

AST · строки 186–186

```
186 Возвращает Context.WorldPtr.IsValid() && Context.RootPackagePtr.IsValid()
```

<a id="sym-188284"></a>

## UDataprepContentProducer::Terminate

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepContentProducer.h, строка 199 · function

```
void UDataprepContentProducer::Terminate()
```

AST · строки 199–208

```
201 Вызывает Reset()
204 Вызывает Context.WorldPtr.Reset()
205 Вызывает Context.RootPackagePtr.Reset()
206 Вызывает Context.ProgressReporterPtr.Reset()
207 Вызывает Context.LoggerPtr.Reset()
```

<a id="sym-188285"></a>

## FDataprepCoreUtils::GetDataprepAssetOfObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 32 · prototype

```
UDataprepAsset * FDataprepCoreUtils::GetDataprepAssetOfObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0188.md#sym-187582)

Комментарий исходника

```
Return the Dataprep asset that own the object, if the object is part of a Dataprep asset
@return nullptr if the object is not a part of a Dataprep asset
```

<a id="sym-188286"></a>

## FDataprepCoreUtils::GetDataprepActionAssetOf

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 38 · prototype

```
UDataprepActionAsset * FDataprepCoreUtils::GetDataprepActionAssetOf(UObject * Object)
```

[Разбор связанной реализации](symbols-0188.md#sym-187583)

Комментарий исходника

```
Return the Dataprep action asset that own the object, if the object is part of a Dataprep action asset
@return nullptr if the object is not a part of a Dataprep action asset
```

<a id="sym-188287"></a>

## FDataprepCoreUtils::PurgeObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 41 · prototype

```
void FDataprepCoreUtils::PurgeObjects(TArray<UObject * > Objects)
```

[Разбор связанной реализации](symbols-0188.md#sym-187584)

Комментарий исходника

```
Delete the objects and do the manipulation required to safely delete the assets
```

<a id="sym-188288"></a>

## FDataprepCoreUtils::IsAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 49 · prototype

```
bool FDataprepCoreUtils::IsAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-0188.md#sym-187588)

Комментарий исходника

```
Checks if the input object is an asset even if transient or in a transient package
@param Object	The object to check on
@return	true if Object has the right flags or Object is of predefined classes
@remark	This method is *solely* intended for objects manipulated by a Dataprep asset
```

<a id="sym-188289"></a>

## FDataprepCoreUtils::RenameObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 59 · function

```
void FDataprepCoreUtils::RenameObject(UObject * Object,const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr)
```

AST · строки 59–65

```
61 Если (Object != nullptr)
63   Вызывает Object->Rename( NewName, NewOuter, REN_NonTransactional | REN_DontCreateRedirectors )
```

<a id="sym-188290"></a>

## FDataprepCoreUtils::MoveToTransientPackage

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 73 · function

```
void FDataprepCoreUtils::MoveToTransientPackage(UObject * Object)
```

AST · строки 73–79

```
75 Если (Object != nullptr)
77   Вызывает Object->Rename( nullptr, GetTransientPackage(), REN_NonTransactional | REN_DontCreateRedirectors )
```

<a id="sym-188291"></a>

## FDataprepCoreUtils::ExecuteDataprep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 87 · prototype

```
bool FDataprepCoreUtils::ExecuteDataprep(UDataprepAssetInterface * DataprepAssetInterface,const TSharedPtr<IDataprepLogger> & Logger,const TSharedPtr<IDataprepProgressReporter> & Reporter)
```

[Разбор связанной реализации](symbols-0188.md#sym-187589)

Комментарий исходника

```
Execute a Dataprep asset (import, execute and commit)
@param DataprepAssetInterface The Dataprep asset to execute
@param Logger A optional log manager for the Dataprep producers, operations and consumer
@param Reporter A optional progress reporter for the Dataprep producers, operations and consumer
```

<a id="sym-188292"></a>

## FDataprepCoreUtils::IsClassValidForStepCreation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 95 · prototype

```
bool FDataprepCoreUtils::IsClassValidForStepCreation(const TSubclassOf<UDataprepParameterizableObject> & StepType,UClass * & OutValidRootClass,FText & OutMessageIfInvalid)
```

[Разбор связанной реализации](symbols-0188.md#sym-187591)

Комментарий исходника

```
Check if class can be used to create a step for a Dataprep action
@param StepType The class for the creation of the step
@param OutValidRootClass The valid root class if found.
@param OutMessageIfInvalid A message to report if the class is invalid.
```

<a id="sym-188293"></a>

## FDataprepCoreUtils::GetTypeOfActionStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 100 · prototype

```
UClass * FDataprepCoreUtils::GetTypeOfActionStep(const UDataprepParameterizableObject * Object)
```

[Разбор связанной реализации](symbols-0188.md#sym-187592)

Комментарий исходника

```
Return the type of step that action step might be (Filter or Operation)
```

<a id="sym-188294"></a>

## FDataprepCoreUtils::BuildAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 108 · prototype

```
void FDataprepCoreUtils::BuildAssets(const TArray<TWeakObjectPtr<UObject>> & Assets,const TSharedPtr<IDataprepProgressReporter> & ProgressReporterPtr)
```

[Разбор связанной реализации](symbols-0188.md#sym-187611)

Комментарий исходника

```
Helper function to build assets for use in the Dataprep pipeline

@param	Assets					Array of weak pointer on the assets to be build
@param	ProgressReporterPtr		Pointer to a IDataprepProgressReporter interface. This pointer can be invalid.
```

<a id="sym-188295"></a>

## FDataprepCoreUtils::RemoveSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 120 · prototype

```
bool FDataprepCoreUtils::RemoveSteps(UDataprepActionAsset * ActionAsset,const TArray<int32> & Indices,int32 & ActionIndex,bool bDiscardParametrization=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187613)

Комментарий исходника

```
Helper function to remove a step from an action.
This function will remove the action from the Dataprep asset owning it if this is the last step.

@param	ActionAsset		Action asset to perform the operation on
@param	Indices			Array of step's indices to remove.
@param	ActionIndex		Set to INDEX_NONE if the action was not removed from its owning Dataprep asset. Valid index otherwise.
@param	bDiscardParametrization If true, discrad parameterization associated with the action steps
@return  Returns true if the removal was successful, false otherwise
```

<a id="sym-188296"></a>

## FDataprepCoreUtils::RemoveStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 131 · function

```
bool FDataprepCoreUtils::RemoveStep(UDataprepActionAsset * ActionAsset,int32 Index,int32 & ActionIndex,bool bDiscardParametrization=true)
```

Возвращает результат RemoveSteps с аргументами ActionAsset, { Index }, ActionIndex, bDiscardParametrization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает RemoveSteps(ActionAsset, { Index }, ActionIndex, bDiscardParametrization)
```

<a id="sym-188297"></a>

## FDataprepCoreUtils::FDataprepLogger::~FDataprepLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 139 · function

```
FDataprepCoreUtils::FDataprepLogger::~FDataprepLogger()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-188298"></a>

## FDataprepCoreUtils::FDataprepLogger::LogInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 142 · prototype

```
void FDataprepCoreUtils::FDataprepLogger::LogInfo(const FText & InLogText,const UObject & InObject)
```

[Разбор связанной реализации](symbols-0188.md#sym-187598)

Комментарий исходника

```
Begin IDataprepLogger interface
```

<a id="sym-188299"></a>

## FDataprepCoreUtils::FDataprepLogger::LogWarning

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 143 · prototype

```
void FDataprepCoreUtils::FDataprepLogger::LogWarning(const FText & InLogText,const UObject & InObject)
```

[Разбор связанной реализации](symbols-0188.md#sym-187599)

<a id="sym-188300"></a>

## FDataprepCoreUtils::FDataprepLogger::LogError

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 144 · prototype

```
void FDataprepCoreUtils::FDataprepLogger::LogError(const FText & InLogText,const UObject & InObject)
```

[Разбор связанной реализации](symbols-0188.md#sym-187600)

<a id="sym-188301"></a>

## FDataprepCoreUtils::FDataprepFeedbackContext::ReceivedUserCancel

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 157 · function

```
bool FDataprepCoreUtils::FDataprepFeedbackContext::ReceivedUserCancel()
```

AST · строки 157–164

```
159 Если ( !bTaskWasCancelledCache )
161   Записывает в bTaskWasCancelledCache значение FFeedbackContextEditor::ReceivedUserCancel()
163 Возвращает bTaskWasCancelledCache
```

<a id="sym-188302"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::FDataprepProgressUIReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 173 · function

```
FDataprepCoreUtils::FDataprepProgressUIReporter::FDataprepProgressUIReporter()
```

AST · строки 173–176

```
174 Инициализирует — : bIsCancelled(false)
175 Пустое тело функции.
```

<a id="sym-188303"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::FDataprepProgressUIReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 178 · function

```
FDataprepCoreUtils::FDataprepProgressUIReporter::FDataprepProgressUIReporter(TSharedRef<FFeedbackContext> InFeedbackContext)
```

AST · строки 178–182

```
179 Инициализирует — : FeedbackContext(InFeedbackContext) , bIsCancelled(false)
181 Пустое тело функции.
```

<a id="sym-188304"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::~FDataprepProgressUIReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 184 · function

```
FDataprepCoreUtils::FDataprepProgressUIReporter::~FDataprepProgressUIReporter()
```

AST · строки 184–186

```
185 Пустое тело функции.
```

<a id="sym-188305"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::BeginWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 189 · prototype

```
void FDataprepCoreUtils::FDataprepProgressUIReporter::BeginWork(const FText & InTitle,float InAmountOfWork,bool bInterruptible=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187601)

Комментарий исходника

```
Begin IDataprepProgressReporter interface
```

<a id="sym-188306"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::EndWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 190 · prototype

```
void FDataprepCoreUtils::FDataprepProgressUIReporter::EndWork()
```

[Разбор связанной реализации](symbols-0188.md#sym-187602)

<a id="sym-188307"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::ReportProgress

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 191 · prototype

```
void FDataprepCoreUtils::FDataprepProgressUIReporter::ReportProgress(float Progress,const FText & InMessage)
```

[Разбор связанной реализации](symbols-0188.md#sym-187603)

<a id="sym-188308"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::IsWorkCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 192 · prototype

```
bool FDataprepCoreUtils::FDataprepProgressUIReporter::IsWorkCancelled()
```

[Разбор связанной реализации](symbols-0188.md#sym-187604)

<a id="sym-188309"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::GetFeedbackContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 193 · prototype

```
FFeedbackContext * FDataprepCoreUtils::FDataprepProgressUIReporter::GetFeedbackContext() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187605)

<a id="sym-188310"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::FDataprepProgressTextReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 205 · function

```
FDataprepCoreUtils::FDataprepProgressTextReporter::FDataprepProgressTextReporter()
```

AST · строки 205–209

```
206 Инициализирует — : TaskDepth(0) , FeedbackContext( new FFeedbackContextAnsi )
208 Пустое тело функции.
```

<a id="sym-188311"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::~FDataprepProgressTextReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 211 · function

```
FDataprepCoreUtils::FDataprepProgressTextReporter::~FDataprepProgressTextReporter()
```

AST · строки 211–213

```
212 Пустое тело функции.
```

<a id="sym-188312"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::BeginWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 216 · prototype

```
void FDataprepCoreUtils::FDataprepProgressTextReporter::BeginWork(const FText & InTitle,float InAmountOfWork,bool bInterruptible=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187606)

Комментарий исходника

```
Begin IDataprepProgressReporter interface
```

<a id="sym-188313"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::EndWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 217 · prototype

```
void FDataprepCoreUtils::FDataprepProgressTextReporter::EndWork()
```

[Разбор связанной реализации](symbols-0188.md#sym-187607)

<a id="sym-188314"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::ReportProgress

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 218 · prototype

```
void FDataprepCoreUtils::FDataprepProgressTextReporter::ReportProgress(float Progress,const FText & InMessage)
```

[Разбор связанной реализации](symbols-0188.md#sym-187608)

<a id="sym-188315"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::IsWorkCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 219 · prototype

```
bool FDataprepCoreUtils::FDataprepProgressTextReporter::IsWorkCancelled()
```

[Разбор связанной реализации](symbols-0188.md#sym-187609)

<a id="sym-188316"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::GetFeedbackContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 220 · prototype

```
FFeedbackContext * FDataprepCoreUtils::FDataprepProgressTextReporter::GetFeedbackContext() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187610)

<a id="sym-188317"></a>

## FDataprepCoreUtils::GetActorsFromWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 232 · prototype

```
void FDataprepCoreUtils::GetActorsFromWorld(const UWorld * World,TArray<UObject * > & OutActors)
```

[Разбор связанной реализации](symbols-0188.md#sym-187614)

Комментарий исходника

```
Collect on the valid actors in the input World
@param World			World to parse
@param OutActors		Actors present in the world
```

<a id="sym-188318"></a>

## FDataprepCoreUtils::GetActorsFromWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 239 · prototype

```
void FDataprepCoreUtils::GetActorsFromWorld(const UWorld * World,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-0188.md#sym-187615)

Комментарий исходника

```
Collect on the valid actors in the input World
@param World			World to parse
@param OutActors		Actors present in the world
```

<a id="sym-188319"></a>

## FDataprepCoreUtils::DeleteTemporaryFolders

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepCoreUtils.h, строка 247 · prototype

```
void FDataprepCoreUtils::DeleteTemporaryFolders(const FString & BaseTemporaryPath)
```

[Разбор связанной реализации](symbols-0188.md#sym-187616)

Комментарий исходника

```
Delete the specified folder including all assets and sub-folders inside it.
@param BaseTemporaryPath			Root folder to start from
@remark This is called at the end of the execution of a Dataprep asset to remove all
	   the temporary assets and folders created during its execution.
```

<a id="sym-188320"></a>

## UDataprepAssetFactory::UDataprepAssetFactory

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepFactories.h, строка 21 · prototype

```
UDataprepAssetFactory::UDataprepAssetFactory()
```

[Разбор связанной реализации](symbols-0188.md#sym-187619)

<a id="sym-188321"></a>

## UDataprepAssetFactory::ShouldShowInNewMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepFactories.h, строка 24 · prototype

```
bool UDataprepAssetFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187620)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-188322"></a>

## UDataprepAssetFactory::FactoryCreateNew

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepFactories.h, строка 25 · prototype

```
UObject * UDataprepAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0188.md#sym-187621)

<a id="sym-188323"></a>

## UDataprepAssetInstanceFactory::UDataprepAssetInstanceFactory

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepFactories.h, строка 35 · prototype

```
UDataprepAssetInstanceFactory::UDataprepAssetInstanceFactory()
```

[Разбор связанной реализации](symbols-0188.md#sym-187622)

<a id="sym-188324"></a>

## UDataprepAssetInstanceFactory::FactoryCreateNew

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepFactories.h, строка 44 · prototype

```
UObject * UDataprepAssetInstanceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0188.md#sym-187623)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-188325"></a>

## UDataprepOperation::Execute

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 149 · prototype

```
void UDataprepOperation::Execute(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0188.md#sym-187624)

Комментарий исходника

```
Execute the operation
@param InObjects The objects that the operation will operate on
```

<a id="sym-188326"></a>

## UDataprepOperation::OnExecution

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 159 · prototype

```
void UDataprepOperation::OnExecution(const FDataprepContext & InContext)
```

Явное объявление · строки 159–159

```
159 Событие UDataprepOperation::OnExecution допускает переопределение в Blueprint. Нативная точка реализации — OnExecution_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187625)

<a id="sym-188327"></a>

## UDataprepOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 166 · prototype

```
void UDataprepOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187625)

Комментарий исходника

```
This function is the same has OnExcution, but it's the extension point for an operation defined in c++.
It will be called on the operation execution.
@param InContext The context contains the data that the operation should operate on
```

<a id="sym-188328"></a>

## UDataprepOperation::LogInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 173 · prototype

```
void UDataprepOperation::LogInfo(const FText & InLogText)
```

[Разбор связанной реализации](symbols-0188.md#sym-187626)

Комментарий исходника

```
Add an info to the log
@param InLogText The text to add to the log
```

<a id="sym-188329"></a>

## UDataprepOperation::LogWarning

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 180 · prototype

```
void UDataprepOperation::LogWarning(const FText & InLogText)
```

[Разбор связанной реализации](symbols-0188.md#sym-187627)

Комментарий исходника

```
Add a warning to the log
@param InLogText The text to add to the log
```

<a id="sym-188330"></a>

## UDataprepOperation::LogError

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 187 · prototype

```
void UDataprepOperation::LogError(const FText & InLogError)
```

[Разбор связанной реализации](symbols-0188.md#sym-187628)

Комментарий исходника

```
Add Error to the log
@param InLogText The text to add to the log
```

<a id="sym-188331"></a>

## UDataprepOperation::BeginWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 195 · prototype

```
void UDataprepOperation::BeginWork(const FText & InDescription,float InAmountOfWork)
```

[Разбор связанной реализации](symbols-0188.md#sym-187629)

Комментарий исходника

```
Indicates the beginning of a new work to report on
@param InDescription		Text describing the work about to begin
@param InAmountOfWork	Expected total amount of work
```

<a id="sym-188332"></a>

## UDataprepOperation::EndWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 199 · prototype

```
void UDataprepOperation::EndWork()
```

[Разбор связанной реализации](symbols-0188.md#sym-187630)

Комментарий исходника

```
Indicates the end of the work
```

<a id="sym-188333"></a>

## UDataprepOperation::ReportProgress

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 207 · prototype

```
void UDataprepOperation::ReportProgress(float IncrementOfWork,const FText & InMessage)
```

[Разбор связанной реализации](symbols-0188.md#sym-187631)

Комментарий исходника

```
Report foreseen progress on the current work
@param IncrementOfWork	Amount of progress foreseen until the next call
@param InMessage			Message to be displayed along side the reported progress
```

<a id="sym-188334"></a>

## UDataprepOperation::AssetsModified

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 215 · prototype

```
void UDataprepOperation::AssetsModified(TArray<UObject * > Assets)
```

[Разбор связанной реализации](symbols-0188.md#sym-187639)

Комментарий исходника

```
Indicates an array of assets has changed during the operation. It is important to use this function
if the modifications on the assets impact their appearance
@param Assets			Array of assets which have been modified
```

<a id="sym-188335"></a>

## UDataprepOperation::CreateTask

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 223 · prototype

```
TSharedPtr<FDataprepWorkReporter> UDataprepOperation::CreateTask(const FText & InDescription,float InAmountOfWork,float InIncrementOfWork=1.0f)
```

[Разбор связанной реализации](symbols-0188.md#sym-187632)

Комментарий исходника

```
Create a task to report progress during the execution of an operation
@param InDescription		The description of the task about to be performed
@param InAmountOfWork	Expected amount of work for the task
@param InIncrementOfWork	Expected increment during the execution of the task
```

<a id="sym-188336"></a>

## UDataprepOperation::IsCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 226 · prototype

```
bool UDataprepOperation::IsCancelled()
```

[Разбор связанной реализации](symbols-0188.md#sym-187633)

Комментарий исходника

```
Returns true if the operation was canceled during execution
```

<a id="sym-188337"></a>

## UDataprepOperation::ExecuteOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 236 · prototype

```
void UDataprepOperation::ExecuteOperation(TSharedRef<FDataprepOperationContext> & InOperationContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187634)

Комментарий исходника

```
Prepare the operation for the execution and execute it.
This allow the operation to report information such as log to the operation context
@param InOperationContext This contains the data necessary for the setup of the operation and also the DataprepContext
```

<a id="sym-188338"></a>

## UDataprepOperation::GetDisplayOperationName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 242 · prototype

```
FText UDataprepOperation::GetDisplayOperationName() const
```

Явное объявление · строки 242–242

```
242 Событие UDataprepOperation::GetDisplayOperationName допускает переопределение в Blueprint. Нативная точка реализации — GetDisplayOperationName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187635)

<a id="sym-188339"></a>

## UDataprepOperation::GetTooltip

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 248 · prototype

```
FText UDataprepOperation::GetTooltip() const
```

Явное объявление · строки 248–248

```
248 Событие UDataprepOperation::GetTooltip допускает переопределение в Blueprint. Нативная точка реализации — GetTooltip_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187636)

<a id="sym-188340"></a>

## UDataprepOperation::GetCategory

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 254 · prototype

```
FText UDataprepOperation::GetCategory() const
```

Явное объявление · строки 254–254

```
254 Событие UDataprepOperation::GetCategory допускает переопределение в Blueprint. Нативная точка реализации — GetCategory_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187637)

<a id="sym-188341"></a>

## UDataprepOperation::GetAdditionalKeyword

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 260 · prototype

```
FText UDataprepOperation::GetAdditionalKeyword() const
```

Явное объявление · строки 260–260

```
260 Событие UDataprepOperation::GetAdditionalKeyword допускает переопределение в Blueprint. Нативная точка реализации — GetAdditionalKeyword_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187638)

<a id="sym-188342"></a>

## UDataprepOperation::GetDisplayOperationName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 262 · prototype

```
FText UDataprepOperation::GetDisplayOperationName_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187635)

<a id="sym-188343"></a>

## UDataprepOperation::GetTooltip_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 263 · prototype

```
FText UDataprepOperation::GetTooltip_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187636)

<a id="sym-188344"></a>

## UDataprepOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 264 · prototype

```
FText UDataprepOperation::GetCategory_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187637)

<a id="sym-188345"></a>

## UDataprepOperation::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 265 · prototype

```
FText UDataprepOperation::GetAdditionalKeyword_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187638)

<a id="sym-188346"></a>

## UDataprepEditingOperation::AddAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 294 · prototype

```
UObject * UDataprepEditingOperation::AddAsset(const UObject * Asset,const FString & AssetName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187640)

Комментарий исходника

```
DUplicate and add an asset to the Dataprep's and action's working set
@param Asset			If not null, the asset will be duplicated
@param AssetName		Name of the asset to create. Name collision will be checked and fixed before naming the asset
@returns				The asset newly created
```

<a id="sym-188347"></a>

## UDataprepEditingOperation::CreateAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 303 · prototype

```
UObject * UDataprepEditingOperation::CreateAsset(UClass * AssetClass,const FString & AssetName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187641)

Комментарий исходника

```
Create and add an asset to the Dataprep's and action's working set
@param AssetClass	If Asset is null, an asset of the given class will be returned
@param AssetName		Name of the asset to create. Name collision will be checked and fixed before naming the asset
@returns				The asset newly created
```

<a id="sym-188348"></a>

## UDataprepEditingOperation::CreateActor

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 312 · prototype

```
AActor * UDataprepEditingOperation::CreateActor(UClass * ActorClass,const FString & ActorName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187642)

Комментарий исходника

```
Add an actor to the Dataprep's transient world and action's working set
@param ActorClass	Class of the actor to create
@param ActorName		Name of the actor to create. Name collision will be performed before naming the asset
@returns				The actor newly created
```

<a id="sym-188349"></a>

## UDataprepEditingOperation::RemoveObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 323 · prototype

```
void UDataprepEditingOperation::RemoveObject(UObject * Object,bool bLocalContext=false)
```

[Разбор связанной реализации](symbols-0188.md#sym-187643)

Комментарий исходника

```
Remove an object from the Dataprep's and/or action's working set
@param Object			Object to be removed from the working set 
@param bLocalContext		If set to true, the object is removed from the current working set.
						The object will not be accessible to any subsequent operation using the current context.
						If set to false, the object is removed from the Dataprep's working set.
						The object will not be accessible to any subsequent operation in the Dataprep's pipeline.
```

<a id="sym-188350"></a>

## UDataprepEditingOperation::RemoveObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 334 · prototype

```
void UDataprepEditingOperation::RemoveObjects(TArray<UObject * > Objects,bool bLocalContext=false)
```

[Разбор связанной реализации](symbols-0188.md#sym-187644)

Комментарий исходника

```
Remove an array of objects from the Dataprep's and/or action's working set
@param Objects			An array of objects to be removed from the working set 
@param bLocalContext		If set to true, the object is removed from the current working set.
						The object will not be accessible to any subsequent operation using the current context.
						If set to false, the object is removed from the Dataprep's working set.
						The object will not be accessible to any subsequent operation in the Dataprep's pipeline.
```

<a id="sym-188351"></a>

## UDataprepEditingOperation::DeleteObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 345 · prototype

```
void UDataprepEditingOperation::DeleteObject(UObject * Objects)
```

[Разбор связанной реализации](symbols-0188.md#sym-187645)

Комментарий исходника

```
Delete an object from the Dataprep's working set
@param Object		The object to be deleted
@remark	The deletion of the object is deferred. However, if the object is not an asset, it is removed from
		the Dataprep's transient world. If the object is an asset, it is moved to the transient package, no
		action is taken to clean up any object referencing this asset.
@remark	After execution, the object is not accessible by any subsequent operation in the Dataprep's pipeline.
```

<a id="sym-188352"></a>

## UDataprepEditingOperation::DeleteObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepOperation.h, строка 356 · prototype

```
void UDataprepEditingOperation::DeleteObjects(TArray<UObject * > Objects)
```

[Разбор связанной реализации](symbols-0188.md#sym-187646)

Комментарий исходника

```
Delete an array of objects from the Dataprep's and action's working set
@param Objects		The array of objects to delete
@remark	The deletion of the object is deferred. However, if the object is not an asset, it is removed from
		the Dataprep's transient world. If the object is an asset, it is moved to the transient package, no
		action is taken to clean up any object referencing this asset.
@remark	After execution, the object is not accessible by any subsequent operation in the Dataprep's pipeline.
```

<a id="sym-188353"></a>

## UDataprepParameterizableObject::PostEditChangeChainProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepParameterizableObject.h, строка 24 · prototype

```
void UDataprepParameterizableObject::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187647)

<a id="sym-188354"></a>

## UDataprepParameterizableObject::DECLARE_EVENT_TwoParams

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepParameterizableObject.h, строка 30 · prototype

```
UDataprepParameterizableObject::DECLARE_EVENT_TwoParams(UDataprepParameterizableObject,FOnPostEdit,UDataprepParameterizableObject &,FPropertyChangedChainEvent &)
```

Явное объявление · строки 30–30

```
Объявляет событие. Аргументы объявления — (UDataprepParameterizableObject,FOnPostEdit,UDataprepParameterizableObject &,FPropertyChangedChainEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-188355"></a>

## UDataprepParameterizableObject::GetOnPostEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepParameterizableObject.h, строка 31 · function

```
FOnPostEdit & UDataprepParameterizableObject::GetOnPostEdit()
```

Границы Ctags · строки 31–34

```
33 Возвращает OnPostEdit
```

<a id="sym-188356"></a>

## UDEPRECATED_DataprepRecipe::UDEPRECATED_DataprepRecipe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepRecipe.h, строка 19 · function

```
UDEPRECATED_DataprepRecipe::UDEPRECATED_DataprepRecipe()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-188357"></a>

## UDEPRECATED_DataprepRecipe::IsEditorOnly

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepRecipe.h, строка 22 · function

```
bool UDEPRECATED_DataprepRecipe::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-188358"></a>

## UDEPRECATED_DataprepRecipe::GetActors

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepRecipe.h, строка 31 · function

```
TArray<AActor * > UDEPRECATED_DataprepRecipe::GetActors() const
```

AST · строки 31–34

```
33 Возвращает TArray<AActor*>()
```

<a id="sym-188359"></a>

## UDEPRECATED_DataprepRecipe::GetAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepRecipe.h, строка 41 · function

```
TArray<UObject * > UDEPRECATED_DataprepRecipe::GetAssets() const
```

AST · строки 41–44

```
43 Возвращает TArray<UObject*>()
```

<a id="sym-188360"></a>

## UDEPRECATED_DataprepRecipe::TriggerPipelineTraversal

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/DataprepRecipe.h, строка 52 · prototype

```
void UDEPRECATED_DataprepRecipe::TriggerPipelineTraversal()
```

Явное объявление · строки 52–52

```
52 Объявляет событие UDEPRECATED_DataprepRecipe::TriggerPipelineTraversal для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-188361"></a>

## IDataprepLogger::LogInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepLogger.h, строка 19 · prototype

```
void IDataprepLogger::LogInfo(const FText & InLogText,const UObject & InObject)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-188362"></a>

## IDataprepLogger::LogWarning

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepLogger.h, строка 26 · prototype

```
void IDataprepLogger::LogWarning(const FText & InLogText,const UObject & InObject)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-188363"></a>

## IDataprepLogger::LogError

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepLogger.h, строка 33 · prototype

```
void IDataprepLogger::LogError(const FText & InLogText,const UObject & InObject)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-188364"></a>

## IDataprepLogger::~IDataprepLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepLogger.h, строка 35 · prototype

```
IDataprepLogger::~IDataprepLogger()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188365"></a>

## IDataprepProgressReporter::~IDataprepProgressReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 18 · prototype

```
IDataprepProgressReporter::~IDataprepProgressReporter()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188366"></a>

## IDataprepProgressReporter::BeginWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 25 · prototype

```
void IDataprepProgressReporter::BeginWork(const FText & InDescription,float InAmountOfWork,bool bInterruptible=true)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-188367"></a>

## IDataprepProgressReporter::EndWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 28 · prototype

```
void IDataprepProgressReporter::EndWork()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-188368"></a>

## IDataprepProgressReporter::ReportProgress

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 35 · prototype

```
void IDataprepProgressReporter::ReportProgress(float IncrementOfWork,const FText & InMessage)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-188369"></a>

## IDataprepProgressReporter::IsWorkCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 38 · prototype

```
bool IDataprepProgressReporter::IsWorkCancelled()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-188370"></a>

## IDataprepProgressReporter::GetFeedbackContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 41 · prototype

```
FFeedbackContext * IDataprepProgressReporter::GetFeedbackContext() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-188371"></a>

## FDataprepWorkReporter::FDataprepWorkReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 59 · prototype

```
FDataprepWorkReporter::FDataprepWorkReporter(const TSharedPtr<IDataprepProgressReporter> & InReporter,const FText & InDescription,float InAmountOfWork,float InIncrementOfWork=1.0f,bool bInterruptible=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187593)

Комментарий исходника

```
Report foreseen progress on the current task
@param InDescription			Description of the task
@param InAmountOfWork		Total amount of work for the task
@param InIncrementOfWork		Amount of incremental work at each step within the task
```

<a id="sym-188372"></a>

## FDataprepWorkReporter::~FDataprepWorkReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 61 · prototype

```
FDataprepWorkReporter::~FDataprepWorkReporter()
```

[Разбор связанной реализации](symbols-0188.md#sym-187594)

<a id="sym-188373"></a>

## FDataprepWorkReporter::ReportNextStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 68 · prototype

```
void FDataprepWorkReporter::ReportNextStep(const FText & InMessage,float InIncrementOfWork)
```

[Разбор связанной реализации](symbols-0188.md#sym-187595)

Комментарий исходника

```
Report foreseen incremental amount of work until next call
@param InMessage				Message to be displayed along side the reported progress
@param InIncrementOfWork		Amount of incremental work foreseen during the next step
```

<a id="sym-188374"></a>

## FDataprepWorkReporter::ReportNextStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 74 · function

```
void FDataprepWorkReporter::ReportNextStep(const FText & InMessage)
```

Передаёт управление ReportNextStep с аргументами  InMessage, DefaultIncrementOfWork . Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает ReportNextStep( InMessage, DefaultIncrementOfWork )
```

<a id="sym-188375"></a>

## FDataprepWorkReporter::IsWorkCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/IDataprepProgressReporter.h, строка 79 · prototype

```
bool FDataprepWorkReporter::IsWorkCancelled() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187596)

<a id="sym-188376"></a>

## FDataprepPropertyLink::FDataprepPropertyLink

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 38 · function

```
FDataprepPropertyLink::FDataprepPropertyLink(FProperty * InCachedProperty,const FName & InPropertyName,int32 InContenerIndex)
```

AST · строки 38–42

```
39 Инициализирует — : CachedProperty(InCachedProperty) , PropertyName( InPropertyName ) , ContainerIndex( InContenerIndex )
42 Пустое тело функции.
```

<a id="sym-188377"></a>

## FDataprepPropertyLink::FDataprepPropertyLink

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 44 · prototype

```
FDataprepPropertyLink::FDataprepPropertyLink()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188378"></a>

## FDataprepPropertyLink::FDataprepPropertyLink

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 45 · prototype

```
FDataprepPropertyLink::FDataprepPropertyLink(const FDataprepPropertyLink & Other)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188379"></a>

## FDataprepPropertyLink::FDataprepPropertyLink

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 46 · prototype

```
FDataprepPropertyLink::FDataprepPropertyLink(FDataprepPropertyLink && Other)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188380"></a>

## FDataprepPropertyLink::operator =

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 47 · prototype

```
FDataprepPropertyLink & FDataprepPropertyLink::operator =(const FDataprepPropertyLink & Other)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-188381"></a>

## FDataprepPropertyLink::operator =

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 48 · prototype

```
FDataprepPropertyLink & FDataprepPropertyLink::operator =(FDataprepPropertyLink && Other)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-188382"></a>

## GetTypeHash

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 62 · prototype

```
uint32 GetTypeHash(const FDataprepPropertyLink & PropertyLink)
```

[Разбор связанной реализации](symbols-0188.md#sym-187941)

<a id="sym-188383"></a>

## FDataprepParameterizationUtils::MakePropertyChain

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 72 · prototype

```
TArray<FDataprepPropertyLink> FDataprepParameterizationUtils::MakePropertyChain(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0188.md#sym-187942)

Комментарий исходника

```
Take a property handle from the details view and generate the property for the dataprep parameterization
@param PropertyHandle This is the handle from the details panel
@return A non empty array if we were able make a compatible property chain
```

<a id="sym-188384"></a>

## FDataprepParameterizationUtils::MakePropertyChain

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 79 · prototype

```
TArray<FDataprepPropertyLink> FDataprepParameterizationUtils::MakePropertyChain(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187943)

Комментарий исходника

```
Take a Property Changed Event and extract a dataprep property link chain from it
@param PropertyChangedEvent The event
@return A non empty array if we were able make a compatible property chain
```

<a id="sym-188385"></a>

## FDataprepParameterizationUtils::CreateContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 84 · prototype

```
FDataprepParameterizationContext FDataprepParameterizationUtils::CreateContext(TSharedPtr<IPropertyHandle> PropertyHandle,const FDataprepParameterizationContext & ParameterisationContext)
```

[Разбор связанной реализации](symbols-0188.md#sym-187944)

Комментарий исходника

```
Take a already existing parameterization context and create a new version including the handle.
```

<a id="sym-188386"></a>

## FDataprepParameterizationUtils::GetDataprepAssetForParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 91 · prototype

```
UDataprepAsset * FDataprepParameterizationUtils::GetDataprepAssetForParameterization(UObject * Object)
```

[Разбор связанной реализации](symbols-0188.md#sym-187945)

Комментарий исходника

```
Grab the dataprep used for the parameterization of the object.
@param Object The object from which the bindings would be created
@return A valid pointer if the object was valid for the parameterization
```

<a id="sym-188387"></a>

## FDataprepParameterizationUtils::IsPropertyChainValid

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/Parameterization/DataprepParameterizationUtils.h, строка 97 · prototype

```
bool FDataprepParameterizationUtils::IsPropertyChainValid(const TArray<FDataprepPropertyLink> & PropertyChain)
```

[Разбор связанной реализации](symbols-0188.md#sym-187946)

Комментарий исходника

```
Check if a property is chain supported by the dataprep parameterization systems
Note that the cached properties of the chain must not be null
```

<a id="sym-188388"></a>

## UDataprepBoolFetcher::Fetch

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFetcher.h, строка 31 · prototype

```
bool UDataprepBoolFetcher::Fetch(const UObject * Object,bool & bOutFetchSucceded) const
```

Явное объявление · строки 31–31

```
31 Событие UDataprepBoolFetcher::Fetch допускает переопределение в Blueprint. Нативная точка реализации — Fetch_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188389)

<a id="sym-188389"></a>

## UDataprepBoolFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFetcher.h, строка 40 · function

```
bool UDataprepBoolFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 40–44

```
42 Записывает в bOutFetchSucceded значение false
43 Возвращает {}
```

<a id="sym-188390"></a>

## UDataprepBoolFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFilter.h, строка 21 · prototype

```
bool UDataprepBoolFilter::Filter(const bool bResult) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187947)

<a id="sym-188391"></a>

## UDataprepBoolFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFilter.h, строка 24 · prototype

```
TArray<UObject * > UDataprepBoolFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187948)

Комментарий исходника

```
~ Begin UDataprepFilter Interface
```

<a id="sym-188392"></a>

## UDataprepBoolFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFilter.h, строка 25 · prototype

```
void UDataprepBoolFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187949)

<a id="sym-188393"></a>

## UDataprepBoolFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFilter.h, строка 26 · prototype

```
void UDataprepBoolFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187950)

<a id="sym-188394"></a>

## UDataprepBoolFilter::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFilter.h, строка 27 · function

```
bool UDataprepBoolFilter::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-188395"></a>

## UDataprepBoolFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFilter.h, строка 28 · prototype

```
FText UDataprepBoolFilter::GetFilterCategoryText() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187951)

<a id="sym-188396"></a>

## UDataprepBoolFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFilter.h, строка 29 · prototype

```
TSubclassOf<UDataprepFetcher> UDataprepBoolFilter::GetAcceptedFetcherClass() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187952)

<a id="sym-188397"></a>

## UDataprepBoolFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFilter.h, строка 30 · prototype

```
void UDataprepBoolFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

[Разбор связанной реализации](symbols-0188.md#sym-187953)

<a id="sym-188398"></a>

## UDataprepBoolFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepBoolFilter.h, строка 33 · prototype

```
const UDataprepFetcher * UDataprepBoolFilter::GetFetcherImplementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187954)

<a id="sym-188399"></a>

## UDataprepFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFetcher.h, строка 27 · function

```
bool UDataprepFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-188400"></a>

## UDataprepFetcher::GetDisplayFetcherName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFetcher.h, строка 33 · prototype

```
FText UDataprepFetcher::GetDisplayFetcherName() const
```

Явное объявление · строки 33–33

```
33 Событие UDataprepFetcher::GetDisplayFetcherName допускает переопределение в Blueprint. Нативная точка реализации — GetDisplayFetcherName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187955)

<a id="sym-188401"></a>

## UDataprepFetcher::GetNodeDisplayFetcherName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFetcher.h, строка 39 · prototype

```
FText UDataprepFetcher::GetNodeDisplayFetcherName() const
```

Явное объявление · строки 39–39

```
39 Событие UDataprepFetcher::GetNodeDisplayFetcherName допускает переопределение в Blueprint. Нативная точка реализации — GetNodeDisplayFetcherName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187956)

<a id="sym-188402"></a>

## UDataprepFetcher::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFetcher.h, строка 45 · prototype

```
FText UDataprepFetcher::GetTooltipText() const
```

Явное объявление · строки 45–45

```
45 Событие UDataprepFetcher::GetTooltipText допускает переопределение в Blueprint. Нативная точка реализации — GetTooltipText_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187957)

<a id="sym-188403"></a>

## UDataprepFetcher::GetAdditionalKeyword

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFetcher.h, строка 51 · prototype

```
FText UDataprepFetcher::GetAdditionalKeyword() const
```

Явное объявление · строки 51–51

```
51 Событие UDataprepFetcher::GetAdditionalKeyword допускает переопределение в Blueprint. Нативная точка реализации — GetAdditionalKeyword_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187958)

<a id="sym-188404"></a>

## UDataprepFetcher::GetDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFetcher.h, строка 55 · prototype

```
FText UDataprepFetcher::GetDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187955)

Комментарий исходника

```
The Native way to override the blueprint native events above
```

<a id="sym-188405"></a>

## UDataprepFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFetcher.h, строка 56 · prototype

```
FText UDataprepFetcher::GetNodeDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187956)

<a id="sym-188406"></a>

## UDataprepFetcher::GetTooltipText_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFetcher.h, строка 57 · prototype

```
FText UDataprepFetcher::GetTooltipText_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187957)

<a id="sym-188407"></a>

## UDataprepFetcher::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFetcher.h, строка 58 · prototype

```
FText UDataprepFetcher::GetAdditionalKeyword_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187958)

<a id="sym-188408"></a>

## UDataprepFilter::PostCDOContruct

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 32 · prototype

```
void UDataprepFilter::PostCDOContruct()
```

[Разбор связанной реализации](symbols-0188.md#sym-187959)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-188409"></a>

## UDataprepFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 40 · function

```
TArray<UObject * > UDataprepFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

AST · строки 40–40

```
40 Возвращает {}
```

<a id="sym-188410"></a>

## UDataprepFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 49 · function

```
void UDataprepFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-188411"></a>

## UDataprepFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 56 · function

```
void UDataprepFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

Границы Ctags · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-188412"></a>

## UDataprepFilter::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 61 · function

```
bool UDataprepFilter::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-188413"></a>

## UDataprepFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 68 · function

```
FText UDataprepFilter::GetFilterCategoryText() const
```

AST · строки 68–68

```
68 Возвращает {}
```

<a id="sym-188414"></a>

## UDataprepFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 73 · function

```
TSubclassOf<UDataprepFetcher> UDataprepFilter::GetAcceptedFetcherClass() const
```

AST · строки 73–78

```
76 Вызывает unimplemented()
77 Возвращает {}
```

<a id="sym-188415"></a>

## UDataprepFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 84 · function

```
void UDataprepFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает unimplemented()
```

<a id="sym-188416"></a>

## UDataprepFilter::GetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 87 · function

```
UDataprepFetcher * UDataprepFilter::GetFetcher()
```

AST · строки 87–90

```
89 Возвращает const_cast<UDataprepFetcher*>( static_cast<const UDataprepFilter*>( this )->GetFetcherImplementation() )
```

<a id="sym-188417"></a>

## UDataprepFilter::GetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 92 · function

```
const UDataprepFetcher * UDataprepFilter::GetFetcher() const
```

Возвращает результат GetFetcherImplementation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает GetFetcherImplementation()
```

<a id="sym-188418"></a>

## UDataprepFilter::SetIsExcludingResult

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 101 · function

```
void UDataprepFilter::SetIsExcludingResult(bool bInIsExcludingResult)
```

AST · строки 101–113

```
103 Вызывает Modify()
104 Записывает в bIsExcludingResult значение bInIsExcludingResult
105 Объявляет — FProperty* Property = StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED( UDataprepFilter, bIsExcludingResult ) );
106 Вызывает check(Property)
107 Объявляет — FEditPropertyChain EditChain;
108 Вызывает EditChain.AddHead( Property )
109 Вызывает EditChain.SetActivePropertyNode( Property )
110 Объявляет — FPropertyChangedEvent EditPropertyChangeEvent( Property, EPropertyChangeType::ValueSet );
111 Объявляет — FPropertyChangedChainEvent EditChangeChainEvent( EditChain, EditPropertyChangeEvent );
112 Вызывает PostEditChangeChainProperty( EditChangeChainEvent )
```

<a id="sym-188419"></a>

## UDataprepFilter::IsExcludingResult

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 118 · function

```
bool UDataprepFilter::IsExcludingResult() const
```

AST · строки 118–121

```
120 Возвращает bIsExcludingResult
```

<a id="sym-188420"></a>

## UDataprepFilter::GetFilterTypeForFetcherType

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 126 · prototype

```
UClass * UDataprepFilter::GetFilterTypeForFetcherType(UClass * FetcherClass)
```

[Разбор связанной реализации](symbols-0188.md#sym-187960)

Комментарий исходника

```
Return the type of filter to use for a fetcher
```

<a id="sym-188421"></a>

## UDataprepFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 130 · function

```
const UDataprepFetcher * UDataprepFilter::GetFetcherImplementation() const
```

AST · строки 130–135

```
133 Вызывает unimplemented()
134 Возвращает {}
```

<a id="sym-188422"></a>

## UDataprepFilterNoFetcher::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 162 · function

```
TArray<UObject * > UDataprepFilterNoFetcher::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

AST · строки 162–162

```
162 Возвращает {}
```

<a id="sym-188423"></a>

## UDataprepFilterNoFetcher::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 171 · function

```
void UDataprepFilterNoFetcher::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

Границы Ctags · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-188424"></a>

## UDataprepFilterNoFetcher::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 178 · function

```
void UDataprepFilterNoFetcher::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

Границы Ctags · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-188425"></a>

## UDataprepFilterNoFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 183 · function

```
bool UDataprepFilterNoFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 183–183

```
183 Возвращает false
```

<a id="sym-188426"></a>

## UDataprepFilterNoFetcher::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 190 · function

```
FText UDataprepFilterNoFetcher::GetFilterCategoryText() const
```

AST · строки 190–190

```
190 Возвращает {}
```

<a id="sym-188427"></a>

## UDataprepFilterNoFetcher::GetDisplayFilterName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 196 · prototype

```
FText UDataprepFilterNoFetcher::GetDisplayFilterName() const
```

Явное объявление · строки 196–196

```
196 Событие UDataprepFilterNoFetcher::GetDisplayFilterName допускает переопределение в Blueprint. Нативная точка реализации — GetDisplayFilterName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187961)

<a id="sym-188428"></a>

## UDataprepFilterNoFetcher::GetNodeDisplayFilterName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 202 · prototype

```
FText UDataprepFilterNoFetcher::GetNodeDisplayFilterName() const
```

Явное объявление · строки 202–202

```
202 Событие UDataprepFilterNoFetcher::GetNodeDisplayFilterName допускает переопределение в Blueprint. Нативная точка реализации — GetNodeDisplayFilterName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187962)

<a id="sym-188429"></a>

## UDataprepFilterNoFetcher::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 208 · prototype

```
FText UDataprepFilterNoFetcher::GetTooltipText() const
```

Явное объявление · строки 208–208

```
208 Событие UDataprepFilterNoFetcher::GetTooltipText допускает переопределение в Blueprint. Нативная точка реализации — GetTooltipText_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187963)

<a id="sym-188430"></a>

## UDataprepFilterNoFetcher::GetAdditionalKeyword

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 214 · prototype

```
FText UDataprepFilterNoFetcher::GetAdditionalKeyword() const
```

Явное объявление · строки 214–214

```
214 Событие UDataprepFilterNoFetcher::GetAdditionalKeyword допускает переопределение в Blueprint. Нативная точка реализации — GetAdditionalKeyword_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0188.md#sym-187964)

<a id="sym-188431"></a>

## UDataprepFilterNoFetcher::GetDisplayFilterName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 217 · prototype

```
FText UDataprepFilterNoFetcher::GetDisplayFilterName_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187961)

Комментарий исходника

```
The Native way to override the blueprint native events above
```

<a id="sym-188432"></a>

## UDataprepFilterNoFetcher::GetTooltipText_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 218 · prototype

```
FText UDataprepFilterNoFetcher::GetTooltipText_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187963)

<a id="sym-188433"></a>

## UDataprepFilterNoFetcher::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 219 · prototype

```
FText UDataprepFilterNoFetcher::GetAdditionalKeyword_Implementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187964)

<a id="sym-188434"></a>

## UDataprepFilterNoFetcher::SetIsExcludingResult

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 225 · function

```
void UDataprepFilterNoFetcher::SetIsExcludingResult(bool bInIsExcludingResult)
```

AST · строки 225–237

```
227 Вызывает Modify()
228 Записывает в bIsExcludingResult значение bInIsExcludingResult
229 Объявляет — FProperty* Property = StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED( UDataprepFilterNoFetcher, bIsExcludingResult ) );
230 Вызывает check(Property)
231 Объявляет — FEditPropertyChain EditChain;
232 Вызывает EditChain.AddHead( Property )
233 Вызывает EditChain.SetActivePropertyNode( Property )
234 Объявляет — FPropertyChangedEvent EditPropertyChangeEvent( Property, EPropertyChangeType::ValueSet );
235 Объявляет — FPropertyChangedChainEvent EditChangeChainEvent( EditChain, EditPropertyChangeEvent );
236 Вызывает PostEditChangeChainProperty( EditChangeChainEvent )
```

<a id="sym-188435"></a>

## UDataprepFilterNoFetcher::IsExcludingResult

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFilter.h, строка 242 · function

```
bool UDataprepFilterNoFetcher::IsExcludingResult() const
```

AST · строки 242–245

```
244 Возвращает bIsExcludingResult
```

<a id="sym-188436"></a>

## UDataprepFloatFetcher::Fetch

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFetcher.h, строка 30 · prototype

```
float UDataprepFloatFetcher::Fetch(const UObject * Object,bool & bOutFetchSucceded) const
```

Явное объявление · строки 30–30

```
30 Событие UDataprepFloatFetcher::Fetch допускает переопределение в Blueprint. Нативная точка реализации — Fetch_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188437)

<a id="sym-188437"></a>

## UDataprepFloatFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFetcher.h, строка 39 · function

```
float UDataprepFloatFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 39–43

```
41 Записывает в bOutFetchSucceded значение false
42 Возвращает {}
```

<a id="sym-188438"></a>

## UDataprepFloatFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 29 · prototype

```
bool UDataprepFloatFilter::Filter(float Float) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187965)

<a id="sym-188439"></a>

## UDataprepFloatFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 32 · prototype

```
TArray<UObject * > UDataprepFloatFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187966)

Комментарий исходника

```
Begin UDataprepFilter Interface
```

<a id="sym-188440"></a>

## UDataprepFloatFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 33 · prototype

```
void UDataprepFloatFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187967)

<a id="sym-188441"></a>

## UDataprepFloatFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 34 · prototype

```
void UDataprepFloatFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187968)

<a id="sym-188442"></a>

## UDataprepFloatFilter::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 35 · function

```
bool UDataprepFloatFilter::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-188443"></a>

## UDataprepFloatFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 36 · prototype

```
FText UDataprepFloatFilter::GetFilterCategoryText() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187969)

<a id="sym-188444"></a>

## UDataprepFloatFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 37 · prototype

```
TSubclassOf<UDataprepFetcher> UDataprepFloatFilter::GetAcceptedFetcherClass() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187970)

<a id="sym-188445"></a>

## UDataprepFloatFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 38 · prototype

```
void UDataprepFloatFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

[Разбор связанной реализации](symbols-0188.md#sym-187971)

<a id="sym-188446"></a>

## UDataprepFloatFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 40 · prototype

```
const UDataprepFetcher * UDataprepFloatFilter::GetFetcherImplementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187972)

<a id="sym-188447"></a>

## UDataprepFloatFilter::GetFloatMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 45 · prototype

```
EDataprepFloatMatchType UDataprepFloatFilter::GetFloatMatchingCriteria() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187973)

<a id="sym-188448"></a>

## UDataprepFloatFilter::GetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 46 · prototype

```
float UDataprepFloatFilter::GetEqualValue() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187974)

<a id="sym-188449"></a>

## UDataprepFloatFilter::GetTolerance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 47 · prototype

```
float UDataprepFloatFilter::GetTolerance() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187975)

<a id="sym-188450"></a>

## UDataprepFloatFilter::SetFloatMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 49 · prototype

```
void UDataprepFloatFilter::SetFloatMatchingCriteria(EDataprepFloatMatchType FloatMatchingCriteria)
```

[Разбор связанной реализации](symbols-0188.md#sym-187976)

<a id="sym-188451"></a>

## UDataprepFloatFilter::SetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 50 · prototype

```
void UDataprepFloatFilter::SetEqualValue(float EqualValue)
```

[Разбор связанной реализации](symbols-0188.md#sym-187977)

<a id="sym-188452"></a>

## UDataprepFloatFilter::SetTolerance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepFloatFilter.h, строка 51 · prototype

```
void UDataprepFloatFilter::SetTolerance(float Tolerance)
```

[Разбор связанной реализации](symbols-0188.md#sym-187978)

<a id="sym-188453"></a>

## UDataprepIntegerFetcher::Fetch

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFetcher.h, строка 30 · prototype

```
int32 UDataprepIntegerFetcher::Fetch(const UObject * Object,bool & bOutFetchSucceded) const
```

Явное объявление · строки 30–30

```
30 Событие UDataprepIntegerFetcher::Fetch допускает переопределение в Blueprint. Нативная точка реализации — Fetch_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188454)

<a id="sym-188454"></a>

## UDataprepIntegerFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFetcher.h, строка 39 · function

```
int32 UDataprepIntegerFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 39–43

```
41 Записывает в bOutFetchSucceded значение false
42 Возвращает {}
```

<a id="sym-188455"></a>

## UDataprepIntegerFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 30 · prototype

```
bool UDataprepIntegerFilter::Filter(int Integer) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187979)

<a id="sym-188456"></a>

## UDataprepIntegerFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 33 · prototype

```
TArray<UObject * > UDataprepIntegerFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187980)

Комментарий исходника

```
~ Begin UDataprepFilter Interface
```

<a id="sym-188457"></a>

## UDataprepIntegerFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 34 · prototype

```
void UDataprepIntegerFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187981)

<a id="sym-188458"></a>

## UDataprepIntegerFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 35 · prototype

```
void UDataprepIntegerFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187982)

<a id="sym-188459"></a>

## UDataprepIntegerFilter::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 36 · function

```
bool UDataprepIntegerFilter::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-188460"></a>

## UDataprepIntegerFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 37 · prototype

```
FText UDataprepIntegerFilter::GetFilterCategoryText() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187983)

<a id="sym-188461"></a>

## UDataprepIntegerFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 38 · prototype

```
TSubclassOf<UDataprepFetcher> UDataprepIntegerFilter::GetAcceptedFetcherClass() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187984)

<a id="sym-188462"></a>

## UDataprepIntegerFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 39 · prototype

```
void UDataprepIntegerFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

[Разбор связанной реализации](symbols-0188.md#sym-187985)

<a id="sym-188463"></a>

## UDataprepIntegerFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 42 · prototype

```
const UDataprepFetcher * UDataprepIntegerFilter::GetFetcherImplementation() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187986)

<a id="sym-188464"></a>

## UDataprepIntegerFilter::GetIntegerMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 46 · prototype

```
EDataprepIntegerMatchType UDataprepIntegerFilter::GetIntegerMatchingCriteria() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187987)

<a id="sym-188465"></a>

## UDataprepIntegerFilter::SetIntegerMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 47 · prototype

```
void UDataprepIntegerFilter::SetIntegerMatchingCriteria(EDataprepIntegerMatchType InIntegerMatchingCriteria)
```

[Разбор связанной реализации](symbols-0188.md#sym-187991)

<a id="sym-188466"></a>

## UDataprepIntegerFilter::GetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 49 · prototype

```
int UDataprepIntegerFilter::GetEqualValue() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187988)

<a id="sym-188467"></a>

## UDataprepIntegerFilter::SetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 50 · prototype

```
void UDataprepIntegerFilter::SetEqualValue(int InValue)
```

[Разбор связанной реализации](symbols-0188.md#sym-187992)

<a id="sym-188468"></a>

## UDataprepIntegerFilter::GetFromValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 52 · prototype

```
int UDataprepIntegerFilter::GetFromValue() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187989)

<a id="sym-188469"></a>

## UDataprepIntegerFilter::SetFromValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 53 · prototype

```
void UDataprepIntegerFilter::SetFromValue(int InValue)
```

[Разбор связанной реализации](symbols-0188.md#sym-187993)

<a id="sym-188470"></a>

## UDataprepIntegerFilter::GetToValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 55 · prototype

```
int UDataprepIntegerFilter::GetToValue() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187990)

<a id="sym-188471"></a>

## UDataprepIntegerFilter::SetToValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepIntegerFilter.h, строка 56 · prototype

```
void UDataprepIntegerFilter::SetToValue(int InValue)
```

[Разбор связанной реализации](symbols-0188.md#sym-187994)

<a id="sym-188472"></a>

## UDataprepObjectSelectionFilter::UDataprepObjectSelectionFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 19 · function

```
UDataprepObjectSelectionFilter::UDataprepObjectSelectionFilter()
```

AST · строки 19–19

```
19 Инициализирует — : NumAssets( 0 ), NumActors( 0 )
19 Пустое тело функции.
```

<a id="sym-188473"></a>

## UDataprepObjectSelectionFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 22 · prototype

```
TArray<UObject * > UDataprepObjectSelectionFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187995)

Комментарий исходника

```
~ Begin UDataprepFilterNoFetcher Interface
```

<a id="sym-188474"></a>

## UDataprepObjectSelectionFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 23 · prototype

```
void UDataprepObjectSelectionFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187996)

<a id="sym-188475"></a>

## UDataprepObjectSelectionFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 24 · prototype

```
void UDataprepObjectSelectionFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187997)

<a id="sym-188476"></a>

## UDataprepObjectSelectionFilter::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 25 · function

```
bool UDataprepObjectSelectionFilter::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-188477"></a>

## UDataprepObjectSelectionFilter::SetSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 28 · prototype

```
void UDataprepObjectSelectionFilter::SetSelection(const FString & InTransientContentPath,const TArray<UObject * > & InSelectedObjects)
```

[Разбор связанной реализации](symbols-0188.md#sym-187998)

<a id="sym-188478"></a>

## UDataprepObjectSelectionFilter::GetCachedNames

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 30 · function

```
const TArray<FString> & UDataprepObjectSelectionFilter::GetCachedNames() const
```

Границы Ctags · строки 30–30

```
30 Возвращает CachedNames
```

<a id="sym-188479"></a>

## UDataprepObjectSelectionFilter::GetNumAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 32 · function

```
int32 UDataprepObjectSelectionFilter::GetNumAssets() const
```

AST · строки 32–32

```
32 Возвращает NumAssets
```

<a id="sym-188480"></a>

## UDataprepObjectSelectionFilter::GetNumActors

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 33 · function

```
int32 UDataprepObjectSelectionFilter::GetNumActors() const
```

AST · строки 33–33

```
33 Возвращает NumActors
```

<a id="sym-188481"></a>

## UDataprepObjectSelectionFilter::RunFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepObjectSelectionFilter.h, строка 36 · prototype

```
void UDataprepObjectSelectionFilter::RunFilter(const TArrayView<UObject * const> & InputObjects,TArray<UObject * > & FilteredObjects,const TArrayView<bool> * OutFilterResults) const
```

[Разбор связанной реализации](symbols-0188.md#sym-188000)

<a id="sym-188482"></a>

## UDataprepSelectionTransform::Execute

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 28 · prototype

```
void UDataprepSelectionTransform::Execute(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0189.md#sym-188012)

Комментарий исходника

```
Execute the transform
@param InObjects Input objects the transform will operate on
@param OutObjects Resulting objects after the transform was executed
```

<a id="sym-188483"></a>

## UDataprepSelectionTransform::OnExecution

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 39 · prototype

```
void UDataprepSelectionTransform::OnExecution(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

Явное объявление · строки 39–39

```
39 Событие UDataprepSelectionTransform::OnExecution допускает переопределение в Blueprint. Нативная точка реализации — OnExecution_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188013)

<a id="sym-188484"></a>

## UDataprepSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 47 · prototype

```
void UDataprepSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0189.md#sym-188013)

Комментарий исходника

```
This function is the same has OnExcution, but it's the extension point for an transform defined in c++.
It will be called on the transform execution.
@param InObjects Input objects the transform will operate on
@param OutObjects Resulting objects after the transform was executed
```

<a id="sym-188485"></a>

## UDataprepSelectionTransform::GetDisplayTransformName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 54 · prototype

```
FText UDataprepSelectionTransform::GetDisplayTransformName() const
```

Явное объявление · строки 54–54

```
54 Событие UDataprepSelectionTransform::GetDisplayTransformName допускает переопределение в Blueprint. Нативная точка реализации — GetDisplayTransformName_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188014)

<a id="sym-188486"></a>

## UDataprepSelectionTransform::GetTooltip

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 60 · prototype

```
FText UDataprepSelectionTransform::GetTooltip() const
```

Явное объявление · строки 60–60

```
60 Событие UDataprepSelectionTransform::GetTooltip допускает переопределение в Blueprint. Нативная точка реализации — GetTooltip_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188015)

<a id="sym-188487"></a>

## UDataprepSelectionTransform::GetCategory

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 66 · prototype

```
FText UDataprepSelectionTransform::GetCategory() const
```

Явное объявление · строки 66–66

```
66 Событие UDataprepSelectionTransform::GetCategory допускает переопределение в Blueprint. Нативная точка реализации — GetCategory_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188016)

<a id="sym-188488"></a>

## UDataprepSelectionTransform::GetAdditionalKeyword

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 72 · prototype

```
FText UDataprepSelectionTransform::GetAdditionalKeyword() const
```

Явное объявление · строки 72–72

```
72 Событие UDataprepSelectionTransform::GetAdditionalKeyword допускает переопределение в Blueprint. Нативная точка реализации — GetAdditionalKeyword_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188017)

<a id="sym-188489"></a>

## UDataprepSelectionTransform::GetDisplayTransformName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 74 · prototype

```
FText UDataprepSelectionTransform::GetDisplayTransformName_Implementation() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188014)

<a id="sym-188490"></a>

## UDataprepSelectionTransform::GetTooltip_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 75 · prototype

```
FText UDataprepSelectionTransform::GetTooltip_Implementation() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188015)

<a id="sym-188491"></a>

## UDataprepSelectionTransform::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 76 · prototype

```
FText UDataprepSelectionTransform::GetCategory_Implementation() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188016)

<a id="sym-188492"></a>

## UDataprepSelectionTransform::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 77 · prototype

```
FText UDataprepSelectionTransform::GetAdditionalKeyword_Implementation() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188017)

<a id="sym-188493"></a>

## UDataprepRecursiveSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 90 · prototype

```
void UDataprepRecursiveSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0189.md#sym-188019)

<a id="sym-188494"></a>

## UDataprepRecursiveSelectionTransform::ApplySelectionTransform

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepSelectionTransform.h, строка 92 · prototype

```
void UDataprepRecursiveSelectionTransform::ApplySelectionTransform(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0189.md#sym-188018)

<a id="sym-188495"></a>

## UDataprepStringFetcher::Fetch

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFetcher.h, строка 31 · prototype

```
FString UDataprepStringFetcher::Fetch(const UObject * Object,bool & bOutFetchSucceded) const
```

Явное объявление · строки 31–31

```
31 Событие UDataprepStringFetcher::Fetch допускает переопределение в Blueprint. Нативная точка реализации — Fetch_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188496)

<a id="sym-188496"></a>

## UDataprepStringFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFetcher.h, строка 40 · function

```
FString UDataprepStringFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 40–44

```
42 Записывает в bOutFetchSucceded значение false
43 Возвращает {}
```

<a id="sym-188497"></a>

## UDataprepStringFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 44 · prototype

```
bool UDataprepStringFilter::Filter(const FString & String) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188020)

<a id="sym-188498"></a>

## UDataprepStringFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 47 · prototype

```
TArray<UObject * > UDataprepStringFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188022)

Комментарий исходника

```
~ Begin UDataprepFilter Interface
```

<a id="sym-188499"></a>

## UDataprepStringFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 48 · prototype

```
void UDataprepStringFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188023)

<a id="sym-188500"></a>

## UDataprepStringFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 49 · prototype

```
void UDataprepStringFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188024)

<a id="sym-188501"></a>

## UDataprepStringFilter::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 50 · function

```
bool UDataprepStringFilter::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-188502"></a>

## UDataprepStringFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 51 · prototype

```
FText UDataprepStringFilter::GetFilterCategoryText() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188028)

<a id="sym-188503"></a>

## UDataprepStringFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 52 · prototype

```
TSubclassOf<UDataprepFetcher> UDataprepStringFilter::GetAcceptedFetcherClass() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188025)

<a id="sym-188504"></a>

## UDataprepStringFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 53 · prototype

```
void UDataprepStringFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

[Разбор связанной реализации](symbols-0189.md#sym-188026)

<a id="sym-188505"></a>

## UDataprepStringFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 56 · prototype

```
const UDataprepFetcher * UDataprepStringFilter::GetFetcherImplementation() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188027)

<a id="sym-188506"></a>

## UDataprepStringFilter::GetStringMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 60 · prototype

```
EDataprepStringMatchType UDataprepStringFilter::GetStringMatchingCriteria() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188029)

<a id="sym-188507"></a>

## UDataprepStringFilter::GetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 61 · prototype

```
FString UDataprepStringFilter::GetUserString() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188030)

<a id="sym-188508"></a>

## UDataprepStringFilter::GetMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 62 · prototype

```
bool UDataprepStringFilter::GetMatchInArray() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188031)

<a id="sym-188509"></a>

## UDataprepStringFilter::GetStringArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 63 · prototype

```
UDataprepStringFilterMatchingArray * UDataprepStringFilter::GetStringArray()
```

[Разбор связанной реализации](symbols-0189.md#sym-188032)

<a id="sym-188510"></a>

## UDataprepStringFilter::SetStringMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 65 · prototype

```
void UDataprepStringFilter::SetStringMatchingCriteria(EDataprepStringMatchType StringMatchingCriteria)
```

[Разбор связанной реализации](symbols-0189.md#sym-188033)

<a id="sym-188511"></a>

## UDataprepStringFilter::SetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 66 · prototype

```
void UDataprepStringFilter::SetUserString(FString UserString)
```

[Разбор связанной реализации](symbols-0189.md#sym-188034)

<a id="sym-188512"></a>

## UDataprepStringFilter::SetMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringFilter.h, строка 67 · prototype

```
void UDataprepStringFilter::SetMatchInArray(bool bInSet)
```

[Разбор связанной реализации](symbols-0189.md#sym-188035)

<a id="sym-188513"></a>

## UDataprepStringsArrayFetcher::Fetch

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFetcher.h, строка 28 · prototype

```
TArray<FString> UDataprepStringsArrayFetcher::Fetch(const UObject * Object,bool & bOutFetchSucceded) const
```

Явное объявление · строки 28–28

```
28 Событие UDataprepStringsArrayFetcher::Fetch допускает переопределение в Blueprint. Нативная точка реализации — Fetch_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0189.md#sym-188514)

<a id="sym-188514"></a>

## UDataprepStringsArrayFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFetcher.h, строка 37 · function

```
TArray<FString> UDataprepStringsArrayFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 37–41

```
39 Записывает в bOutFetchSucceded значение false
40 Возвращает {}
```

<a id="sym-188515"></a>

## UDataprepStringsArrayFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 18 · prototype

```
bool UDataprepStringsArrayFilter::Filter(const TArray<FString> & StringArray) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188036)

<a id="sym-188516"></a>

## UDataprepStringsArrayFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 21 · prototype

```
TArray<UObject * > UDataprepStringsArrayFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188037)

Комментарий исходника

```
~ Begin UDataprepFilter Interface
```

<a id="sym-188517"></a>

## UDataprepStringsArrayFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 22 · prototype

```
void UDataprepStringsArrayFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188038)

<a id="sym-188518"></a>

## UDataprepStringsArrayFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 23 · prototype

```
void UDataprepStringsArrayFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188039)

<a id="sym-188519"></a>

## UDataprepStringsArrayFilter::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 24 · function

```
bool UDataprepStringsArrayFilter::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-188520"></a>

## UDataprepStringsArrayFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 25 · prototype

```
FText UDataprepStringsArrayFilter::GetFilterCategoryText() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188043)

<a id="sym-188521"></a>

## UDataprepStringsArrayFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 26 · prototype

```
TSubclassOf<UDataprepFetcher> UDataprepStringsArrayFilter::GetAcceptedFetcherClass() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188040)

<a id="sym-188522"></a>

## UDataprepStringsArrayFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 27 · prototype

```
void UDataprepStringsArrayFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

[Разбор связанной реализации](symbols-0189.md#sym-188041)

<a id="sym-188523"></a>

## UDataprepStringsArrayFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 30 · prototype

```
const UDataprepFetcher * UDataprepStringsArrayFilter::GetFetcherImplementation() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188042)

<a id="sym-188524"></a>

## UDataprepStringsArrayFilter::GetStringMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 34 · prototype

```
EDataprepStringMatchType UDataprepStringsArrayFilter::GetStringMatchingCriteria() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188044)

<a id="sym-188525"></a>

## UDataprepStringsArrayFilter::GetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 35 · prototype

```
FString UDataprepStringsArrayFilter::GetUserString() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188045)

<a id="sym-188526"></a>

## UDataprepStringsArrayFilter::GetMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 36 · prototype

```
bool UDataprepStringsArrayFilter::GetMatchInArray() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188046)

<a id="sym-188527"></a>

## UDataprepStringsArrayFilter::GetStringArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 37 · prototype

```
UDataprepStringFilterMatchingArray * UDataprepStringsArrayFilter::GetStringArray()
```

[Разбор связанной реализации](symbols-0189.md#sym-188047)

<a id="sym-188528"></a>

## UDataprepStringsArrayFilter::SetStringMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 39 · prototype

```
void UDataprepStringsArrayFilter::SetStringMatchingCriteria(EDataprepStringMatchType StringMatchingCriteria)
```

[Разбор связанной реализации](symbols-0189.md#sym-188048)

<a id="sym-188529"></a>

## UDataprepStringsArrayFilter::SetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 40 · prototype

```
void UDataprepStringsArrayFilter::SetUserString(FString UserString)
```

[Разбор связанной реализации](symbols-0189.md#sym-188049)

<a id="sym-188530"></a>

## UDataprepStringsArrayFilter::SetMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Public/SelectionSystem/DataprepStringsArrayFilter.h, строка 41 · prototype

```
void UDataprepStringsArrayFilter::SetMatchInArray(bool bInSet)
```

[Разбор связанной реализации](symbols-0189.md#sym-188050)

<a id="sym-188531"></a>

## UAssetDefinition_DataprepAssetInterface::GetAssetDisplayName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 18 · function

```
FText UAssetDefinition_DataprepAssetInterface::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions_DataprepAssetInterface", "Name", "Dataprep Interface" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "Name", "Dataprep Interface" )
```

<a id="sym-188532"></a>

## UAssetDefinition_DataprepAssetInterface::GetAssetClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 23 · function

```
TSoftClassPtr<> UAssetDefinition_DataprepAssetInterface::GetAssetClass() const
```

Возвращает результат UDataprepAssetInterface::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UDataprepAssetInterface::StaticClass()
```

<a id="sym-188533"></a>

## UAssetDefinition_DataprepAssetInterface::GetAssetCategories

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 28 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataprepAssetInterface::GetAssetCategories() const
```

AST · строки 28–32

```
30 Объявляет — static const auto Categories = { FAssetCategoryPath(NSLOCTEXT("AssetTypeActions_DataprepAsset", "Name", "Dataprep Asset")) };
31 Возвращает Categories
```

<a id="sym-188534"></a>

## UAssetDefinition_DataprepAssetInterface::OpenAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 34 · function

```
EAssetCommandResult UAssetDefinition_DataprepAssetInterface::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 34–43

```
36 Перебор — for (UDataprepAssetInterface* DataprepAssetInterface : OpenArgs.LoadObjects<UDataprepAssetInterface>())
38   Объявляет — TSharedRef<FDataprepEditor> NewDataprepEditor(new FDataprepEditor());
39   Вызывает NewDataprepEditor->InitDataprepEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, DataprepAssetInterface)
42 Возвращает EAssetCommandResult::Handled
```

<a id="sym-188535"></a>

## UAssetDefinition_DataprepAsset::GetAssetDisplayName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 45 · function

```
FText UAssetDefinition_DataprepAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions_DataprepAsset", "Name", "Dataprep Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает NSLOCTEXT("AssetTypeActions_DataprepAsset", "Name", "Dataprep Asset")
```

<a id="sym-188536"></a>

## UAssetDefinition_DataprepAsset::GetAssetClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 50 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataprepAsset::GetAssetClass() const
```

Возвращает результат UDataprepAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает UDataprepAsset::StaticClass()
```

<a id="sym-188537"></a>

## UAssetDefinition_DataprepAssetInstance::GetAssetDisplayName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 55 · function

```
FText UAssetDefinition_DataprepAssetInstance::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions_DataprepAssetInstance", "Name", "Dataprep Asset Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает NSLOCTEXT("AssetTypeActions_DataprepAssetInstance", "Name", "Dataprep Asset Instance")
```

<a id="sym-188538"></a>

## UAssetDefinition_DataprepAssetInstance::GetAssetClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 60 · function

```
TSoftClassPtr<UObject> UAssetDefinition_DataprepAssetInstance::GetAssetClass() const
```

Возвращает результат UDataprepAssetInstance::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает UDataprepAssetInstance::StaticClass()
```

<a id="sym-188539"></a>

## MenuExtension_DataprepAsset::CreateInstance

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 67 · function

```
void MenuExtension_DataprepAsset::CreateInstance(const FToolMenuContext & MenuContext)
```

AST · строки 67–84

```
70 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
72 Вызывает IAssetTools::Get().CreateAssetsFrom<UDataprepAssetInterface>( CBContext->LoadSelectedObjects<UDataprepAssetInterface>(), UDataprepAssetInstance::StaticClass(), TEXT("_Inst"), [](UDataprepAssetInterface* SourceObject) { UDataprepAssetInstanceFactory* Factory = nullptr; if(UDataprepAsset* DataprepAsset = Cast<UDataprepAsset>(SourceObject)) { Factory = NewObject<UDataprepAssetInstanceFactory>(); Factory->Parent = DataprepAsset; } return Factory; } )
```

<a id="sym-188540"></a>

## MenuExtension_DataprepAsset::CreateInstance::__anon26ed22880102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 74 · function

```
MenuExtension_DataprepAsset::CreateInstance::__anon26ed22880102(UDataprepAssetInterface* SourceObject)
```

Лямбда AST · строки 74–82

```
73 Захват лямбды — []
75 Объявляет — UDataprepAssetInstanceFactory* Factory = nullptr;
76 Если (UDataprepAsset* DataprepAsset = Cast<UDataprepAsset>(SourceObject))
78   Записывает в Factory значение NewObject<UDataprepAssetInstanceFactory>()
79   Записывает в Factory->Parent значение DataprepAsset
81 Возвращает Factory
```

<a id="sym-188541"></a>

## MenuExtension_DataprepAsset::ExecuteDataprepAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 86 · function

```
void MenuExtension_DataprepAsset::ExecuteDataprepAssets(const FToolMenuContext & MenuContext)
```

AST · строки 86–99

```
88 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
89 Перебор — for (UDataprepAssetInterface* DataprepAssetInterface : CBContext->LoadSelectedObjects<UDataprepAssetInterface>())
92   Если (DataprepAssetInterface->GetProducers()->GetProducersCount() > 0)
94     Вызывает FDataprepCoreUtils::ExecuteDataprep( DataprepAssetInterface , MakeShared<FDataprepCoreUtils::FDataprepLogger>() , MakeShared<FDataprepCoreUtils::FDataprepProgressUIReporter>() )
```

<a id="sym-188542"></a>

## MenuExtension_DataprepAsset::__anon26ed22880202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 101 · function

```
MenuExtension_DataprepAsset::__anon26ed22880202
```

Лямбда AST · строки 101–151

```
101 Захват лямбды — []
102 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDataprepAssetInterface::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // #ueent_remark: An instance of an instance is not supported for 4.24. // Do not expose 'Create Instance' menu entry if at least one Dataprep asset is an instance bool bContainsAnInstance = Algo::AnyOf(CBContext->SelectedAssets, [](const FAssetData& InAssetData) { return InAssetData.GetClass() == UDataprepAssetInstance::StaticClass(); }); // Disable execute if any of the input assets has no consumer bool bCanExecute = Algo::AllOf(CBContext->SelectedAssets, [](const FAssetData& InAssetData) { if (UDataprepAssetInterface* DataprepAsset = Cast<UDataprepAssetInterface>(InAssetData.GetAsset())) { return DataprepAsset->GetConsumer() != nullptr; } return true; }); if (!bContainsAnInstance) { const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "CreateInstance", "Create Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "CreateInstanceTooltip", "Creates a parameterized Dataprep asset using this Dataprep asset as a base."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&CreateInstance); InSection.AddMenuEntry("DataprepAssetInterface_CreateInstance", Label, ToolTip, Icon, UIAction); } const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "RunAsset", "Execute"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "RunAssetTooltip", "Runs the Dataprep asset's producers, execute its recipe, finally runs the consumer"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteDataprepAssets); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([bCanExecute](const FToolMenuContext& Context){ return bCanExecute; }); InSection.AddMenuEntry("DataprepAssetInterface_Execute", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-188543"></a>

## MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 103 · function

```
MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302()
```

Лямбда AST · строки 103–150

```
102 Захват лямбды — []
104 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
105 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UDataprepAssetInterface::StaticClass());
107 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
108 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { // #ueent_remark: An instance of an instance is not supported for 4.24. // Do not expose 'Create Instance' menu entry if at least one Dataprep asset is an instance bool bContainsAnInstance = Algo::AnyOf(CBContext->SelectedAssets, [](const FAssetData& InAssetData) { return InAssetData.GetClass() == UDataprepAssetInstance::StaticClass(); }); // Disable execute if any of the input assets has no consumer bool bCanExecute = Algo::AllOf(CBContext->SelectedAssets, [](const FAssetData& InAssetData) { if (UDataprepAssetInterface* DataprepAsset = Cast<UDataprepAssetInterface>(InAssetData.GetAsset())) { return DataprepAsset->GetConsumer() != nullptr; } return true; }); if (!bContainsAnInstance) { const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "CreateInstance", "Create Instance"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "CreateInstanceTooltip", "Creates a parameterized Dataprep asset using this Dataprep asset as a base."); const FSlateIcon Icon = FSlateIcon(); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&CreateInstance); InSection.AddMenuEntry("DataprepAssetInterface_CreateInstance", Label, ToolTip, Icon, UIAction); } const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "RunAsset", "Execute"); const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "RunAssetTooltip", "Runs the Dataprep asset's producers, execute its recipe, finally runs the consumer"); const FSlateIcon Icon = FSlateIcon(); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteDataprepAssets); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda([bCanExecute](const FToolMenuContext& Context){ return bCanExecute; }); InSection.AddMenuEntry("DataprepAssetInterface_Execute", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-188544"></a>

## MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302::__anon26ed22880402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 109 · function

```
MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302::__anon26ed22880402(FToolMenuSection& InSection)
```

Лямбда AST · строки 109–149

```
108 Захват лямбды — []
110 Если (const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
114   Объявляет — bool bContainsAnInstance = Algo::AnyOf(CBContext->SelectedAssets, [](const FAssetData& InAssetData) { return InAssetData.GetClass() == UDataprepAssetInstance::StaticClass(); });
120   Объявляет — bool bCanExecute = Algo::AllOf(CBContext->SelectedAssets, [](const FAssetData& InAssetData) { if (UDataprepAssetInterface* DataprepAsset = Cast<UDataprepAssetInterface>(InAssetData.GetAsset())) { return DataprepAsset->GetConsumer() != nullptr; } return true; });
129   Если (!bContainsAnInstance)
131     Объявляет — const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "CreateInstance", "Create Instance");
132     Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "CreateInstanceTooltip", "Creates a parameterized Dataprep asset using this Dataprep asset as a base.");
133     Объявляет — const FSlateIcon Icon = FSlateIcon();
134     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&CreateInstance);
136     Вызывает InSection.AddMenuEntry("DataprepAssetInterface_CreateInstance", Label, ToolTip, Icon, UIAction)
139   Объявляет — const TAttribute<FText> Label = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "RunAsset", "Execute");
140   Объявляет — const TAttribute<FText> ToolTip = NSLOCTEXT("AssetTypeActions_DataprepAssetInterface", "RunAssetTooltip", "Runs the Dataprep asset's producers, execute its recipe, finally runs the consumer");
141   Объявляет — const FSlateIcon Icon = FSlateIcon();
143   Объявляет — FToolUIAction UIAction;
144   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteDataprepAssets)
145   Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda([bCanExecute](const FToolMenuContext& Context){ return bCanExecute; })
147   Вызывает InSection.AddMenuEntry("DataprepAssetInterface_Execute", Label, ToolTip, Icon, UIAction)
```

<a id="sym-188545"></a>

## MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302::__anon26ed22880402::__anon26ed22880502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 115 · function

```
MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302::__anon26ed22880402::__anon26ed22880502(const FAssetData& InAssetData)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — []
116 Возвращает InAssetData.GetClass() == UDataprepAssetInstance::StaticClass()
```

<a id="sym-188546"></a>

## MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302::__anon26ed22880402::__anon26ed22880602

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 121 · function

```
MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302::__anon26ed22880402::__anon26ed22880602(const FAssetData& InAssetData)
```

Лямбда AST · строки 121–127

```
120 Захват лямбды — []
122 Если (UDataprepAssetInterface* DataprepAsset = Cast<UDataprepAssetInterface>(InAssetData.GetAsset()))
124   Возвращает DataprepAsset->GetConsumer() != nullptr
126 Возвращает true
```

<a id="sym-188547"></a>

## MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302::__anon26ed22880402::__anon26ed22880702

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.cpp, строка 145 · function

```
MenuExtension_DataprepAsset::__anon26ed22880202::__anon26ed22880302::__anon26ed22880402::__anon26ed22880702(const FToolMenuContext& Context)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [bCanExecute]
145 Возвращает bCanExecute
```

<a id="sym-188548"></a>

## UAssetDefinition_DataprepAssetInterface::GetAssetDisplayName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 18 · prototype

```
FText UAssetDefinition_DataprepAssetInterface::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188531)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-188549"></a>

## UAssetDefinition_DataprepAssetInterface::GetAssetColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 19 · function

```
FLinearColor UAssetDefinition_DataprepAssetInterface::GetAssetColor() const
```

Возвращает результат FColor с аргументами 0, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FColor(0, 0, 0)
```

<a id="sym-188550"></a>

## UAssetDefinition_DataprepAssetInterface::GetAssetClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 20 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DataprepAssetInterface::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-188551"></a>

## UAssetDefinition_DataprepAssetInterface::OpenAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 21 · prototype

```
EAssetCommandResult UAssetDefinition_DataprepAssetInterface::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188534)

<a id="sym-188552"></a>

## UAssetDefinition_DataprepAssetInterface::GetAssetCategories

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 22 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_DataprepAssetInterface::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188533)

<a id="sym-188553"></a>

## UAssetDefinition_DataprepAssetInterface::CanImport

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 23 · function

```
bool UAssetDefinition_DataprepAssetInterface::CanImport() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-188554"></a>

## UAssetDefinition_DataprepAsset::GetAssetDisplayName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 34 · prototype

```
FText UAssetDefinition_DataprepAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188535)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-188555"></a>

## UAssetDefinition_DataprepAsset::GetAssetColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 35 · function

```
FLinearColor UAssetDefinition_DataprepAsset::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255, 255, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FColor(255, 255, 0)
```

<a id="sym-188556"></a>

## UAssetDefinition_DataprepAsset::GetAssetClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 36 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DataprepAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188536)

<a id="sym-188557"></a>

## UAssetDefinition_DataprepAssetInstance::GetAssetDisplayName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 47 · prototype

```
FText UAssetDefinition_DataprepAssetInstance::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188537)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-188558"></a>

## UAssetDefinition_DataprepAssetInstance::GetAssetColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 48 · function

```
FLinearColor UAssetDefinition_DataprepAssetInstance::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255, 0, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FColor(255, 0, 255)
```

<a id="sym-188559"></a>

## UAssetDefinition_DataprepAssetInstance::GetAssetClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/AssetDefinition_DataprepAsset.h, строка 49 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_DataprepAssetInstance::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188538)

<a id="sym-188560"></a>

## UDEPRECATED_K2Node_DataprepAction::UDEPRECATED_K2Node_DataprepAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 22 · function

```
UDEPRECATED_K2Node_DataprepAction::UDEPRECATED_K2Node_DataprepAction()
```

AST · строки 22–26

```
24 Записывает в bCanRenameNode значение true
25 Записывает в ActionTitle значение LOCTEXT("DefaultNodeTitle", "New Action").ToString()
```

<a id="sym-188561"></a>

## UDEPRECATED_K2Node_DataprepAction::PostReconstructNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 28 · function

```
void UDEPRECATED_K2Node_DataprepAction::PostReconstructNode()
```

AST · строки 28–43

```
30 Вызывает Super::PostReconstructNode()
33 Если (DataprepAction_DEPRECATED)
35   Записывает в DataprepActionAsset значение DataprepAction_DEPRECATED
36   Записывает в DataprepAction_DEPRECATED значение nullptr
39 Если (DataprepActionAsset)
41   Вызывает DataprepActionAsset->SetLabel( *ActionTitle )
```

<a id="sym-188562"></a>

## UDEPRECATED_K2Node_DataprepAction::AllocateDefaultPins

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 46 · function

```
void UDEPRECATED_K2Node_DataprepAction::AllocateDefaultPins()
```

AST · строки 46–80

```
49 Вызывает CreatePin( EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute )
52 Объявляет — bool bIsInADataprepAsset = false;
53 Объявляет — UObject* Outer = GetOuter();
54 Цикл с условием — while ( Outer )
56   Если ( Outer->GetClass() == UDataprepAsset::StaticClass() )
58     Записывает в bIsInADataprepAsset значение true
59     Выходит из ближайшего цикла или switch — break;
62   Записывает в Outer значение Outer->GetOuter()
65 Если ( !bIsInADataprepAsset )
67   Объявляет — UEdGraphNode::FCreatePinParams ArrayPinParams;
68   Записывает в ArrayPinParams.ContainerType значение EPinContainerType::Array
69   Записывает в ArrayPinParams.bIsReference значение true
70   Объявляет — UEdGraphPin* ObjectsPin = CreatePin( EGPD_Input, UEdGraphSchema_K2::PC_Object, InObjectsPinName, ArrayPinParams );
71   Записывает в ObjectsPin->PinType.PinSubCategoryObject значение UObject::StaticClass()
75 Вызывает CreatePin( EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then )
77 Вызывает PreloadObject( DataprepActionAsset )
79 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-188563"></a>

## UDEPRECATED_K2Node_DataprepAction::GetMenuCategory

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 82 · function

```
FText UDEPRECATED_K2Node_DataprepAction::GetMenuCategory() const
```

AST · строки 82–85

```
84 Возвращает DataprepActionCategory
```

<a id="sym-188564"></a>

## UDEPRECATED_K2Node_DataprepAction::GetNodeTitleColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 87 · function

```
FLinearColor UDEPRECATED_K2Node_DataprepAction::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.0036765f, 0.3864294f, 0.2501584f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FLinearColor(0.0036765f, 0.3864294f, 0.2501584f)
```

<a id="sym-188565"></a>

## UDEPRECATED_K2Node_DataprepAction::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 92 · function

```
FText UDEPRECATED_K2Node_DataprepAction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат FText::FromString с аргументами  ActionTitle . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FText::FromString( ActionTitle )
```

<a id="sym-188566"></a>

## UDEPRECATED_K2Node_DataprepAction::OnRenameNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 97 · function

```
void UDEPRECATED_K2Node_DataprepAction::OnRenameNode(const FString & NewName)
```

AST · строки 97–104

```
99 Записывает в ActionTitle значение NewName
100 Если ( DataprepActionAsset )
102   Вызывает DataprepActionAsset->SetLabel( *NewName )
```

<a id="sym-188567"></a>

## UDEPRECATED_K2Node_DataprepAction::DestroyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 106 · function

```
void UDEPRECATED_K2Node_DataprepAction::DestroyNode()
```

AST · строки 106–119

```
108 Если ( DataprepActionAsset )
110   Вызывает Modify()
112   Вызывает DataprepActionAsset->NotifyDataprepSystemsOfRemoval()
115   Записывает в DataprepActionAsset значение nullptr
118 Вызывает Super::DestroyNode()
```

<a id="sym-188568"></a>

## UDEPRECATED_K2Node_DataprepAction::MakeNameValidator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 121 · function

```
TSharedPtr<class INameValidatorInterface> UDEPRECATED_K2Node_DataprepAction::MakeNameValidator() const
```

AST · строки 121–125

```
124 Возвращает MakeShareable(new FDummyNameValidator(EValidatorResult::Ok))
```

<a id="sym-188569"></a>

## UDEPRECATED_K2Node_DataprepAction::GetMenuActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 127 · function

```
void UDEPRECATED_K2Node_DataprepAction::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 127–158

```
133 Объявляет — UClass* ActionKey = GetClass();
138 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
140   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
141   Вызывает check(NodeSpawner != nullptr)
143   Объявляет — auto CustomizeNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode) { UDEPRECATED_K2Node_DataprepAction* DataprepActionNode = CastChecked<UDEPRECATED_K2Node_DataprepAction>(NewNode); UBlueprint* Blueprint = DataprepActionNode->GetBlueprint(); if (Blueprint && Blueprint->GeneratedClass && !bIsTemplateNode ) { Blueprint->Modify(); DataprepActionNode->CreateDataprepActionAsset(); } };
154   Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic( CustomizeNodeLambda )
156   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-188570"></a>

## UDEPRECATED_K2Node_DataprepAction::GetMenuActions::__anon2a26fb7d0102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 144 · function

```
UDEPRECATED_K2Node_DataprepAction::GetMenuActions::__anon2a26fb7d0102(UEdGraphNode* NewNode, bool bIsTemplateNode)
```

Лямбда AST · строки 144–153

```
143 Захват лямбды — []
145 Объявляет — UDEPRECATED_K2Node_DataprepAction* DataprepActionNode = CastChecked<UDEPRECATED_K2Node_DataprepAction>(NewNode);
147 Объявляет — UBlueprint* Blueprint = DataprepActionNode->GetBlueprint();
148 Если (Blueprint && Blueprint->GeneratedClass && !bIsTemplateNode )
150   Вызывает Blueprint->Modify()
151   Вызывает DataprepActionNode->CreateDataprepActionAsset()
```

<a id="sym-188571"></a>

## UDEPRECATED_K2Node_DataprepAction::ExpandNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 160 · function

```
void UDEPRECATED_K2Node_DataprepAction::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 160–177

```
162 Объявляет — UK2Node_CallFunction* CallOperation = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
163 Вызывает CallOperation->FunctionReference.SetExternalMember( GET_FUNCTION_NAME_CHECKED(UDataprepActionAsset, Execute), UDataprepActionAsset::StaticClass() )
164 Вызывает CallOperation->AllocateDefaultPins()
167 Объявляет — UEdGraphPin& CallSelfPin = *CallOperation->FindPinChecked( UEdGraphSchema_K2::PSC_Self, EGPD_Input );
168 Записывает в CallSelfPin.DefaultObject значение DuplicateObject( DataprepActionAsset, GetBlueprint()->GeneratedClass )
171 Объявляет — UEdGraphPin& CallFunctionInObjectsPin = *CallOperation->FindPinChecked( TEXT("InObjects"), EGPD_Input );
172 Вызывает CompilerContext.MovePinLinksToIntermediate( GetInObjectsPin(), CallFunctionInObjectsPin )
175 Вызывает CompilerContext.MovePinLinksToIntermediate( *GetExecPin(), *CallOperation->GetExecPin() )
176 Вызывает CompilerContext.MovePinLinksToIntermediate( *CallOperation->GetThenPin(), GetOutExecutionPin() )
```

<a id="sym-188572"></a>

## UDEPRECATED_K2Node_DataprepAction::GetOutExecutionPin

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 179 · function

```
UEdGraphPin & UDEPRECATED_K2Node_DataprepAction::GetOutExecutionPin() const
```

Границы Ctags · строки 179–182

```
181 Возвращает *FindPinChecked(UEdGraphSchema_K2::PN_Then, EGPD_Output)
```

<a id="sym-188573"></a>

## UDEPRECATED_K2Node_DataprepAction::GetInObjectsPin

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.cpp, строка 184 · function

```
UEdGraphPin & UDEPRECATED_K2Node_DataprepAction::GetInObjectsPin() const
```

Границы Ctags · строки 184–187

```
186 Возвращает *FindPinChecked( InObjectsPinName, EGPD_Input)
```

<a id="sym-188574"></a>

## UDEPRECATED_K2Node_DataprepAction::UDEPRECATED_K2Node_DataprepAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 23 · prototype

```
UDEPRECATED_K2Node_DataprepAction::UDEPRECATED_K2Node_DataprepAction()
```

[Разбор связанной реализации](symbols-0189.md#sym-188560)

<a id="sym-188575"></a>

## UDEPRECATED_K2Node_DataprepAction::AllocateDefaultPins

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 26 · prototype

```
void UDEPRECATED_K2Node_DataprepAction::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0189.md#sym-188562)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-188576"></a>

## UDEPRECATED_K2Node_DataprepAction::GetNodeTitleColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 27 · prototype

```
FLinearColor UDEPRECATED_K2Node_DataprepAction::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188564)

<a id="sym-188577"></a>

## UDEPRECATED_K2Node_DataprepAction::ShowPaletteIconOnNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 28 · function

```
bool UDEPRECATED_K2Node_DataprepAction::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-188578"></a>

## UDEPRECATED_K2Node_DataprepAction::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 29 · prototype

```
FText UDEPRECATED_K2Node_DataprepAction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188565)

<a id="sym-188579"></a>

## UDEPRECATED_K2Node_DataprepAction::OnRenameNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 30 · prototype

```
void UDEPRECATED_K2Node_DataprepAction::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0189.md#sym-188566)

<a id="sym-188580"></a>

## UDEPRECATED_K2Node_DataprepAction::DestroyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 31 · prototype

```
void UDEPRECATED_K2Node_DataprepAction::DestroyNode()
```

[Разбор связанной реализации](symbols-0189.md#sym-188567)

<a id="sym-188581"></a>

## UDEPRECATED_K2Node_DataprepAction::MakeNameValidator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 32 · prototype

```
TSharedPtr<class INameValidatorInterface> UDEPRECATED_K2Node_DataprepAction::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188568)

<a id="sym-188582"></a>

## UDEPRECATED_K2Node_DataprepAction::GetMenuActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 36 · prototype

```
void UDEPRECATED_K2Node_DataprepAction::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188569)

Комментарий исходника

```
Begin UK2Node interface
```

<a id="sym-188583"></a>

## UDEPRECATED_K2Node_DataprepAction::GetMenuCategory

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 37 · prototype

```
FText UDEPRECATED_K2Node_DataprepAction::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188563)

<a id="sym-188584"></a>

## UDEPRECATED_K2Node_DataprepAction::ExpandNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 38 · prototype

```
void UDEPRECATED_K2Node_DataprepAction::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0189.md#sym-188571)

<a id="sym-188585"></a>

## UDEPRECATED_K2Node_DataprepAction::PostReconstructNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 39 · prototype

```
void UDEPRECATED_K2Node_DataprepAction::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0189.md#sym-188561)

<a id="sym-188586"></a>

## UDEPRECATED_K2Node_DataprepAction::GetOutExecutionPin

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 43 · prototype

```
UEdGraphPin & UDEPRECATED_K2Node_DataprepAction::GetOutExecutionPin() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188572)

<a id="sym-188587"></a>

## UDEPRECATED_K2Node_DataprepAction::GetInObjectsPin

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/BlueprintNodes/K2Node_DataprepAction.h, строка 44 · prototype

```
UEdGraphPin & UDEPRECATED_K2Node_DataprepAction::GetInObjectsPin() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188573)

<a id="sym-188588"></a>

## FDataprepEditor::SpawnTabDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepDetailsTab.cpp, строка 12 · function

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabDetails(const FSpawnTabArgs & Args)
```

AST · строки 12–21

```
14 Вызывает check(Args.GetTabId() == DetailsTabId)
16 Возвращает SAssignNew(DetailsTabPtr, SDockTab) .Label(LOCTEXT("DataprepEditor_DetailsTab_Title", "Details")) [ SNullWidget::NullWidget ]
```

<a id="sym-188589"></a>

## FDataprepEditor::CreateDetailsViews

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepDetailsTab.cpp, строка 23 · function

```
void FDataprepEditor::CreateDetailsViews()
```

AST · строки 23–26

```
25 Записывает в DetailsView значение SNew( SGraphNodeDetailsWidget )
```

<a id="sym-188590"></a>

## FDataprepEditor::OnPipelineEditorSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepDetailsTab.cpp, строка 28 · function

```
void FDataprepEditor::OnPipelineEditorSelectionChanged(const TSet<UObject * > & SelectedNodes)
```

AST · строки 28–34

```
30 Если (DetailsView.IsValid())
32   Вызывает SetDetailsObjects(SelectedNodes, true)
```

<a id="sym-188591"></a>

## FDataprepEditor::SetDetailsObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepDetailsTab.cpp, строка 36 · function

```
void FDataprepEditor::SetDetailsObjects(const TSet<UObject * > & Objects,bool bCanEditProperties)
```

AST · строки 36–48

```
38 Если (DetailsView.IsValid())
40   Вызывает DetailsView->ShowDetailsObjects(Objects.Array())
41   Вызывает DetailsView->SetCanEditProperties(bCanEditProperties)
43   Если ( DetailsTabPtr.IsValid() && DetailsTabPtr.Pin()->GetContent() != DetailsView )
45     Вызывает DetailsTabPtr.Pin()->SetContent( DetailsView.ToSharedRef() )
```

<a id="sym-188592"></a>

## FDataprepEditor::TryInvokingDetailsTab

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepDetailsTab.cpp, строка 50 · function

```
void FDataprepEditor::TryInvokingDetailsTab(bool bFlash)
```

AST · строки 50–80

```
52 Если (TabManager->HasTabSpawner(FDataprepEditor::DetailsTabId))
54   Объявляет — TSharedPtr<SDockTab> DataprepTab = FGlobalTabmanager::Get()->GetMajorTabForTabManager(TabManager.ToSharedRef());
58   Если (DataprepTab.IsValid() && DataprepTab->IsForeground())
60     Объявляет — TSharedPtr<SWindow> ParentWindow = DataprepTab->GetParentWindow();
61     Если (ParentWindow.IsValid() && ParentWindow->HasFocusedDescendants())
63       Если (!DetailsTabPtr.IsValid())
66         Вызывает TabManager->TryInvokeTab(FDataprepEditor::DetailsTabId)
72 Если (bFlash)
74   Если (DetailsTabPtr.IsValid())
76     Объявляет — TSharedPtr<SDockTab> DetailsTab = DetailsTabPtr.Pin();
77     Вызывает DetailsTab->FlashTab()
```

<a id="sym-188593"></a>

## UE::Dataprep::Private::FScopeDataprepEditorSelectionCache::FScopeDataprepEditorSelectionCache

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 72 · function

```
UE::Dataprep::Private::FScopeDataprepEditorSelectionCache::FScopeDataprepEditorSelectionCache(FDataprepEditor & InDataprepEditor)
```

AST · строки 72–132

```
73 Инициализирует — : DataprepEditor( InDataprepEditor ) , AssetPaths() , WorldItemPaths() , DetailObjectSource( EDetailObjectsSource::Unknow )
78 Объявляет — TSet<UObject*> SelectedAssets;
79 Если ( DataprepEditor.AssetsTransientPackage )
83   Записывает в SelectedAssets значение DataprepEditor.AssetPreviewView->GetSelectedAssets()
84   Вызывает AssetPaths.Reserve( SelectedAssets.Num() )
85   Объявляет — FString AssetPackagePath = DataprepEditor.AssetsTransientPackage->GetPathName();
86   Перебор — for ( const UObject* Asset : SelectedAssets )
88     Если ( Asset )
90       Объявляет — FString AssetPath = Asset->GetPathName();
91       Если ( AssetPath.RemoveFromStart( AssetPackagePath ) )
93         Вызывает AssetPaths.Add( AssetPath )
99 Если ( DataprepEditor.PreviewWorld )
102   Объявляет — const TSet<TWeakObjectPtr<UObject>>& SelectedItems = DataprepEditor.GetWorldItemsSelection();
103   Вызывает WorldItemPaths.Reserve( SelectedItems.Num() )
104   Перебор — for ( const TWeakObjectPtr<UObject>& WeakObject : SelectedItems )
106     Если ( const UObject* Object = WeakObject.Get() )
108       Вызывает WorldItemPaths.Add( Object->GetPathName( DataprepEditor.PreviewWorld->GetCurrentLevel() ) )
113 Если ( DataprepEditor.DetailsView )
115   Записывает в DetailObjectSource значение EDetailObjectsSource::Unknow
116   Объявляет — TArray<TWeakObjectPtr<UObject>> ShownObjects = DataprepEditor.DetailsView->GetObjectsShowInDetails();
117   Если ( ShownObjects.Num() )
119     Если ( const UObject* ShownObject = ShownObjects[0].Get() )
121       Если ( SelectedAssets.Contains( ShownObject ) )
123         Записывает в DetailObjectSource значение EDetailObjectsSource::Assets
125       Иначе
127         Записывает в DetailObjectSource значение EDetailObjectsSource::World
```

<a id="sym-188594"></a>

## UE::Dataprep::Private::FScopeDataprepEditorSelectionCache::~FScopeDataprepEditorSelectionCache

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 134 · function

```
UE::Dataprep::Private::FScopeDataprepEditorSelectionCache::~FScopeDataprepEditorSelectionCache()
```

AST · строки 134–179

```
137 Если ( UObject* AssetsTransientPackage = DataprepEditor.AssetsTransientPackage )
139   Объявляет — TSet<UObject*> AssetSelection;
140   Вызывает AssetSelection.Reserve( AssetPaths.Num() )
141   Объявляет — FString AssetPackagePath = DataprepEditor.AssetsTransientPackage->GetPathName();
142   Перебор — for ( const FString& AssetPath : AssetPaths )
144     Если ( UObject* Asset = FindObject<UObject>( nullptr, *( AssetPackagePath + AssetPath ) ) )
146       Вызывает AssetSelection.Add( Asset )
150   Если ( DataprepEditor.AssetPreviewView )
152     Вызывает DataprepEditor.AssetPreviewView->SetSelectedAssets( AssetSelection, ESelectInfo::Direct )
155   Если ( DetailObjectSource == EDetailObjectsSource::Assets )
157     Вызывает DataprepEditor.SetDetailsObjects( AssetSelection, false )
161 Если ( UWorld* PreviewWorld = DataprepEditor.PreviewWorld )
163   Объявляет — TSet<TWeakObjectPtr<UObject>> ItemSelection;
164   Вызывает ItemSelection.Reserve( WorldItemPaths.Num() )
166   Перебор — for ( const FString& ItemPath : WorldItemPaths )
168     Если ( UObject* Item = FindObjectFast<UObject>( PreviewWorld->GetCurrentLevel(), *ItemPath ) )
170       Вызывает ItemSelection.Add( Item )
174   Вызывает DataprepEditor.SetWorldObjectsSelection( MoveTemp(ItemSelection), FDataprepEditor::EWorldSelectionFrom::Unknow, DetailObjectSource == EDetailObjectsSource::World )
```

<a id="sym-188595"></a>

## FTimeLogger::FTimeLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 203 · function

```
FTimeLogger::FTimeLogger(const FString & InText)
```

AST · строки 203–211

```
204 Инициализирует — : StartTime( FPlatformTime::Cycles64() ) , Text( InText )
207 Если ( bLogTiming )
209   Вызывает UE_LOGF( LogDataprepEditor, Log, "%ls ...", *Text )
```

<a id="sym-188596"></a>

## FTimeLogger::~FTimeLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 213 · function

```
FTimeLogger::~FTimeLogger()
```

AST · строки 213–224

```
215 Если ( bLogTiming )
218   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
220   Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
221   Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
222   Вызывает UE_LOGF( LogDataprepEditor, Log, "%ls took [%d min %.3f s]", *Text, ElapsedMin, ElapsedSeconds )
```

<a id="sym-188597"></a>

## FDataprepEditor::FDataprepEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 231 · function

```
FDataprepEditor::FDataprepEditor()
```

AST · строки 231–267

```
232 Инициализирует — : bWorldBuilt(false) , bIsFirstRun(false) , bPipelineChanged(false) , bIsDataprepInstance(false) , bIsActionMenuContextSensitive(true) , bSaveIntermediateBuildProducts(false) , PreviewWorld(nullptr) , AssetsTransientPackage(nullptr) , DataprepGraph(nullptr) , bIgnoreCloseRequest(false) , PreviewSystem( MakeShared<FDataprepPreviewSystem>() )
244 Объявляет — FName UniqueWorldName = MakeUniqueObjectName(GetTransientPackage(), UWorld::StaticClass(), FName( *(LOCTEXT("PreviewWorld", "Preview").ToString()) ));
245 Записывает в PreviewWorld значение NewObject<UWorld>(GetTransientPackage(), UniqueWorldName)
246 Записывает в PreviewWorld->WorldType значение EWorldType::EditorPreview
248 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext(PreviewWorld->WorldType);
249 Вызывает WorldContext.SetCurrentWorld(PreviewWorld)
251 Вызывает PreviewWorld->InitializeNewWorld(UWorld::InitializationValues() .AllowAudioPlayback(false) .CreatePhysicsScene(false) .RequiresHitProxies(false) .CreateNavigation(false) .CreateAISystem(false) .ShouldSimulatePhysics(false) .SetTransactional(false))
260 Перебор — for ( ULevel* Level : PreviewWorld->GetLevels() )
262   Перебор — for ( AActor* Actor : Level->Actors )
264     Вызывает DefaultActorsInPreviewWorld.Add( Actor )
```

<a id="sym-188598"></a>

## FDataprepEditor::~FDataprepEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 269 · function

```
FDataprepEditor::~FDataprepEditor()
```

AST · строки 269–334

```
271 Вызывает ResetBuildWorld()
273 Если ( DataprepAssetInterfacePtr.IsValid() )
275   Вызывает DataprepAssetInterfacePtr->GetOnChanged().RemoveAll( this )
278 Если ( PreviewWorld )
280   Вызывает GEngine->DestroyWorldContext( PreviewWorld )
281   Вызывает PreviewWorld->DestroyWorld( true )
282   Записывает в PreviewWorld значение nullptr
285 Объявляет — auto DeleteDirectory = [&](const FString& DirectoryToDelete) { const FString AbsolutePath = FPaths::ConvertRelativePathToFull( DirectoryToDelete ); IFileManager::Get().DeleteDirectory( *AbsolutePath, false, true ); };
294 Вызывает DeleteDirectory( TempDir )
296 Объявляет — FString PackagePathToDeleteOnDisk;
297 Если (FPackageName::TryConvertLongPackageNameToFilename( GetTransientContentFolder(), PackagePathToDeleteOnDisk))
299   Вызывает DeleteDirectory( PackagePathToDeleteOnDisk )
306 Объявляет — auto IsDirectoryEmpty = [&](const TCHAR* Directory) -> bool { bool bDirectoryIsEmpty = true; IFileManager::Get().IterateDirectory(Directory, [&](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { bDirectoryIsEmpty = false; return false; }); return bDirectoryIsEmpty; };
318 Объявляет — FString RootTempDir = FPaths::Combine( DataprepCorePrivateUtils::GetRootTemporaryDir(), FString::FromInt( FPlatformProcess::GetCurrentProcessId() ) );
319 Если (IsDirectoryEmpty( *RootTempDir ))
321   Вызывает DeleteDirectory( RootTempDir )
324 Объявляет — const FString PackagePathToDelete = FPaths::Combine( DataprepCorePrivateUtils::GetRootPackagePath(), FString::FromInt( FPlatformProcess::GetCurrentProcessId() ) );
325 Объявляет — FString PackagePathToDeleteOnDisk;
326 Если (FPackageName::TryConvertLongPackageNameToFilename(PackagePathToDelete, PackagePathToDeleteOnDisk))
328   Если (IsDirectoryEmpty( *PackagePathToDeleteOnDisk ))
330     Вызывает DeleteDirectory( PackagePathToDeleteOnDisk )
```

<a id="sym-188599"></a>

## FDataprepEditor::~FDataprepEditor::__anon9a5feac70102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 286 · function

```
FDataprepEditor::~FDataprepEditor::__anon9a5feac70102(const FString& DirectoryToDelete)
```

Лямбда AST · строки 286–289

```
285 Захват лямбды — [&]
287 Объявляет — const FString AbsolutePath = FPaths::ConvertRelativePathToFull( DirectoryToDelete );
288 Вызывает IFileManager::Get().DeleteDirectory( *AbsolutePath, false, true )
```

<a id="sym-188600"></a>

## FDataprepEditor::~FDataprepEditor::__anon9a5feac70202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 307 · function

```
bool FDataprepEditor::~FDataprepEditor::__anon9a5feac70202(const TCHAR* Directory)
```

Лямбда AST · строки 307–316

```
306 Захват лямбды — [&]
308 Объявляет — bool bDirectoryIsEmpty = true;
309 Вызывает IFileManager::Get().IterateDirectory(Directory, [&](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { bDirectoryIsEmpty = false; return false; })
315 Возвращает bDirectoryIsEmpty
```

<a id="sym-188601"></a>

## FDataprepEditor::~FDataprepEditor::__anon9a5feac70202::__anon9a5feac70302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 310 · function

```
bool FDataprepEditor::~FDataprepEditor::__anon9a5feac70202::__anon9a5feac70302(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 310–313

```
309 Захват лямбды — [&]
311 Записывает в bDirectoryIsEmpty значение false
312 Возвращает false
```

<a id="sym-188602"></a>

## FDataprepEditor::GetToolkitFName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 336 · function

```
FName FDataprepEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "DataprepEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает FName("DataprepEditor")
```

<a id="sym-188603"></a>

## FDataprepEditor::GetBaseToolkitName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 341 · function

```
FText FDataprepEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Dataprep Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает LOCTEXT("AppLabel", "Dataprep Editor")
```

<a id="sym-188604"></a>

## FDataprepEditor::GetWorldCentricTabPrefix

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 346 · function

```
FString FDataprepEditor::GetWorldCentricTabPrefix() const
```

AST · строки 346–349

```
348 Возвращает LOCTEXT("WorldCentricTabPrefix", "Dataprep").ToString()
```

<a id="sym-188605"></a>

## FDataprepEditor::GetWorldCentricTabColorScale

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 351 · function

```
FLinearColor FDataprepEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-188606"></a>

## FDataprepEditor::RegisterTabSpawners

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 356 · function

```
void FDataprepEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 356–408

```
358 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_DataprepEditor", "Data Preparation Editor"))
360 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
362 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
364 Вызывает InTabManager->RegisterTabSpawner(ScenePreviewTabId, FOnSpawnTab::CreateSP(this, &FDataprepEditor::SpawnTabScenePreview)) .SetDisplayName(LOCTEXT("ScenePreviewTab", "Scene Preview")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), "DataprepEditor.Tabs.ScenePreview"))
369 Вызывает InTabManager->RegisterTabSpawner(AssetPreviewTabId, FOnSpawnTab::CreateSP(this, &FDataprepEditor::SpawnTabAssetPreview)) .SetDisplayName(LOCTEXT("AssetPreviewTab", "Asset Preview")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), "DataprepEditor.Tabs.AssetPreview"))
374 Вызывает InTabManager->RegisterTabSpawner(SceneViewportTabId, FOnSpawnTab::CreateSP(this, &FDataprepEditor::SpawnTabSceneViewport)) .SetDisplayName(LOCTEXT("SceneViewportTab", "Scene Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), "DataprepEditor.Tabs.SceneViewport"))
379 Вызывает InTabManager->RegisterTabSpawner(DetailsTabId, FOnSpawnTab::CreateSP(this, &FDataprepEditor::SpawnTabDetails)) .SetDisplayName(LOCTEXT("DetailsTab", "Details")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
384 Вызывает InTabManager->RegisterTabSpawner(DataprepAssetTabId, FOnSpawnTab::CreateSP(this, &FDataprepEditor::SpawnTabDataprep)) .SetDisplayName(LOCTEXT("DataprepAssetTab", "Dataprep")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
389 Вызывает InTabManager->RegisterTabSpawner(DataprepStatisticsTabId, FOnSpawnTab::CreateSP(this, &FDataprepEditor::SpawnTabStatistics)) .SetDisplayName(LOCTEXT("StatisticsTab", "Statistics")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.StatsViewer"))
395 Если (!bIsDataprepInstance)
397   Вызывает InTabManager->RegisterTabSpawner(PaletteTabId, FOnSpawnTab::CreateSP(this, &FDataprepEditor::SpawnTabPalette)) .SetDisplayName(LOCTEXT("PaletteTab", "Palette")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon( FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette"))
402   Вызывает InTabManager->RegisterTabSpawner(DataprepGraphEditorTabId, FOnSpawnTab::CreateSP(this, &FDataprepEditor::SpawnTabGraphEditor)) .SetDisplayName(LOCTEXT("GraphEditorTab", "Recipe Graph")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x"))
```

<a id="sym-188607"></a>

## FDataprepEditor::UnregisterTabSpawners

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 410 · function

```
void FDataprepEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 410–414

```
412 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
413 Вызывает InTabManager->UnregisterAllTabSpawners()
```

<a id="sym-188608"></a>

## FDataprepEditor::CleanUpTemporaryDirectories

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 416 · function

```
void FDataprepEditor::CleanUpTemporaryDirectories()
```

AST · строки 416–466

```
418 Объявляет — const int32 CurrentProcessID = FPlatformProcess::GetCurrentProcessId();
420 Объявляет — TSet<FString> TempDirectories;
421 Вызывает IFileManager::Get().IterateDirectory( *DataprepCorePrivateUtils::GetRootTemporaryDir(), [&](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory) { FString DirectoryName = FPaths::GetBaseFilename( FilenameOrDirectory ); if(FCString::IsNumeric( *DirectoryName )) { int32 ProcessID = FCString::Atoi( *DirectoryName ); if(ProcessID != CurrentProcessID) { FProcHandle ProcHandle = FPlatformProcess::OpenProcess( ProcessID ); // Delete directories if process is not valid bool bDeleteDirectories = !ProcHandle.IsValid(); // Process is valid, check if application associated with process id is UnrealEditor if(!bDeleteDirectories) { const FString ApplicationName = FPlatformProcess::GetApplicationName( ProcessID ); bDeleteDirectories = !ApplicationName.StartsWith(TEXT("UnrealEditor")); } if(bDeleteDirectories) { FString PackagePathToDelete = FPaths::Combine( DataprepCorePrivateUtils::GetRootPackagePath(), DirectoryName ); FString PackagePathToDeleteOnDisk; if (FPackageName::TryConvertLongPackageNameToFilename(PackagePathToDelete, PackagePathToDeleteOnDisk)) { TempDirectories.Add( MoveTemp(PackagePathToDeleteOnDisk) ); } TempDirectories.Emplace( FilenameOrDirectory ); } } } } return true; })
461 Перебор — for(FString& TempDirectory : TempDirectories)
463   Объявляет — FString AbsolutePath = FPaths::ConvertRelativePathToFull( TempDirectory );
464   Вызывает IFileManager::Get().DeleteDirectory( *AbsolutePath, false, true )
```

<a id="sym-188609"></a>

## FDataprepEditor::CleanUpTemporaryDirectories::__anon9a5feac70402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 422 · function

```
bool FDataprepEditor::CleanUpTemporaryDirectories::__anon9a5feac70402(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 422–459

```
421 Захват лямбды — [&]
423 Если (bIsDirectory)
425   Объявляет — FString DirectoryName = FPaths::GetBaseFilename( FilenameOrDirectory );
426   Если (FCString::IsNumeric( *DirectoryName ))
429     Объявляет — int32 ProcessID = FCString::Atoi( *DirectoryName );
430     Если (ProcessID != CurrentProcessID)
432       Объявляет — FProcHandle ProcHandle = FPlatformProcess::OpenProcess( ProcessID );
435       Объявляет — bool bDeleteDirectories = !ProcHandle.IsValid();
438       Если (!bDeleteDirectories)
440         Объявляет — const FString ApplicationName = FPlatformProcess::GetApplicationName( ProcessID );
441         Записывает в bDeleteDirectories значение !ApplicationName.StartsWith(TEXT("UnrealEditor"))
444       Если (bDeleteDirectories)
446         Объявляет — FString PackagePathToDelete = FPaths::Combine( DataprepCorePrivateUtils::GetRootPackagePath(), DirectoryName );
447         Объявляет — FString PackagePathToDeleteOnDisk;
448         Если (FPackageName::TryConvertLongPackageNameToFilename(PackagePathToDelete, PackagePathToDeleteOnDisk))
450           Вызывает TempDirectories.Add( MoveTemp(PackagePathToDeleteOnDisk) )
453         Вызывает TempDirectories.Emplace( FilenameOrDirectory )
458 Возвращает true
```

<a id="sym-188610"></a>

## FDataprepEditor::InitDataprepEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 468 · function

```
void FDataprepEditor::InitDataprepEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDataprepAssetInterface * InDataprepAssetInterface)
```

AST · строки 468–540

```
470 Записывает в DataprepAssetInterfacePtr значение TWeakObjectPtr<UDataprepAssetInterface>(InDataprepAssetInterface)
471 Вызывает check( DataprepAssetInterfacePtr.IsValid() )
473 Вызывает DataprepCorePrivateUtils::Analytics::DataprepEditorOpened( InDataprepAssetInterface )
475 Записывает в bIsDataprepInstance значение InDataprepAssetInterface->IsA<UDataprepAssetInstance>()
477 Вызывает DataprepAssetInterfacePtr->GetOnChanged().AddSP( this, &FDataprepEditor::OnDataprepAssetChanged )
479 Если ( UDataprepAsset* DataprepAsset = Cast<UDataprepAsset>( InDataprepAssetInterface ) )
481   Вызывает DataprepAsset->GetOnStepObjectsAboutToBeRemoved().AddSP( this, &FDataprepEditor::OnStepObjectsAboutToBeDeleted )
485 Записывает в SessionID значение FGuid::NewGuid().ToString()
488 Объявляет — DataprepActionAsset::FCanExecuteNextStepFunc CanExecuteNextStepFunc = [this](UDataprepActionAsset* ActionAsset) -> bool { return this->OnCanExecuteNextStep(ActionAsset); };
493 Объявляет — DataprepActionAsset::FActionsContextChangedFunc ActionsContextChangedFunc = [this](const UDataprepActionAsset* ActionAsset, bool bWorldChanged, bool bAssetsChanged, const TArray< TWeakObjectPtr<UObject> >& NewAssets) { this->OnActionsContextChanged(ActionAsset, bWorldChanged, bAssetsChanged, NewAssets); };
498 Записывает в ActionsContext значение MakeShareable( new FDataprepActionContext() )
500 Вызывает ActionsContext->SetTransientContentFolder( GetTransientContentFolder() / DataprepAssetInterfacePtr->GetName() / TEXT("Pipeline") ) .SetLogger( TSharedPtr<IDataprepLogger>( new FDataprepCoreUtils::FDataprepLogger ) ) .SetCanExecuteNextStep( CanExecuteNextStepFunc ) .SetActionsContextChanged( ActionsContextChangedFunc )
506 Вызывает CleanUpTemporaryDirectories()
507 Записывает в TempDir значение FPaths::Combine( DataprepCorePrivateUtils::GetRootTemporaryDir(), FString::FromInt( FPlatformProcess::GetCurrentProcessId() ), SessionID)
508 Вызывает IFileManager::Get().MakeDirectory(*TempDir)
510 Вызывает GEditor->RegisterForUndo(this)
513 Вызывает FDataprepEditorCommands::Register()
515 Вызывает BindCommands()
517 Вызывает CreateTabs()
520 Вызывает RegisterCopyNameAndLabelMenu()
521 Вызывает RegisterSelectReferencedAssetsMenu()
522 Вызывает RegisterSelectReferencingActorsMenu()
524 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = bIsDataprepInstance ? CreateDataprepInstanceLayout() : CreateDataprepLayout();
526 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
527 Объявляет — const bool bCreateDefaultToolbar = true;
528 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, DataprepEditorAppIdentifier, Layout, bCreateDefaultToolbar, bCreateDefaultStandaloneMenu, InDataprepAssetInterface )
530 Вызывает ExtendMenu()
531 Вызывает ExtendToolBar()
532 Вызывает RegenerateMenusAndToolbars()
534 Ветка препроцессора — #ifdef DATAPREP_EDITOR_VERBOSE
535   Вызывает LogDataprepEditor.SetVerbosity( ELogVerbosity::Verbose )
539 Вызывает PreviewSystem->GetOnPreviewIsDoneProcessing().AddSP( this, &FDataprepEditor::SyncSelectionToPreviewSystem )
```

<a id="sym-188611"></a>

## FDataprepEditor::InitDataprepEditor::__anon9a5feac70502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 489 · function

```
bool FDataprepEditor::InitDataprepEditor::__anon9a5feac70502(UDataprepActionAsset* ActionAsset)
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [this]
490 Возвращает this->OnCanExecuteNextStep(ActionAsset)
```

<a id="sym-188612"></a>

## FDataprepEditor::InitDataprepEditor::__anon9a5feac70602

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 494 · function

```
FDataprepEditor::InitDataprepEditor::__anon9a5feac70602(const UDataprepActionAsset* ActionAsset, bool bWorldChanged, bool bAssetsChanged, const TArray< TWeakObjectPtr<UObject> >& NewAssets)
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — [this]
495 Вызывает this->OnActionsContextChanged(ActionAsset, bWorldChanged, bAssetsChanged, NewAssets)
```

<a id="sym-188613"></a>

## FDataprepEditor::SyncSelectionToPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 542 · function

```
void FDataprepEditor::SyncSelectionToPreviewSystem()
```

AST · строки 542–583

```
545 Объявляет — TArray<UObject*> WorldActors;
546 Вызывает FDataprepCoreUtils::GetActorsFromWorld( PreviewWorld, WorldActors )
548 Объявляет — TSet<TWeakObjectPtr<UObject>> SelectedActors;
550 Перебор — for ( UObject* Actor : WorldActors )
552   Объявляет — TSharedPtr< FDataprepPreviewProcessingResult > Result = PreviewSystem->GetPreviewDataForObject( Actor );
553   Если ( Result.IsValid() && Result->Status == EDataprepPreviewStatus::Pass )
555     Вызывает SelectedActors.Add( Actor )
559 Вызывает SetWorldObjectsSelection( MoveTemp(SelectedActors) )
562 Объявляет — TArray<UObject*> WorldAssets;
563 Перебор — for ( TWeakObjectPtr<UObject>& WeakObjectPtr : Assets )
565   Если ( UObject* Object = WeakObjectPtr.Get() )
567     Вызывает WorldAssets.Add( Object )
571 Объявляет — TSet< UObject* > SelectedAssets;
573 Перебор — for ( UObject* Asset : WorldAssets )
575   Объявляет — TSharedPtr< FDataprepPreviewProcessingResult > Result = PreviewSystem->GetPreviewDataForObject( Asset );
576   Если ( Result.IsValid() && Result->Status == EDataprepPreviewStatus::Pass )
578     Вызывает SelectedAssets.Add( Asset )
582 Вызывает AssetPreviewView->SelectMatchingItems( SelectedAssets )
```

<a id="sym-188614"></a>

## FDataprepEditor::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 585 · function

```
void FDataprepEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 585–590

```
587 Вызывает Collector.AddReferencedObject(PreviewWorld)
588 Вызывает Collector.AddReferencedObject(AssetsTransientPackage)
589 Вызывает Collector.AddReferencedObject(DataprepGraph)
```

<a id="sym-188615"></a>

## FDataprepEditor::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 592 · function

```
FString FDataprepEditor::GetReferencerName() const
```

AST · строки 592–595

```
594 Возвращает "FDataprepEdtior"
```

<a id="sym-188616"></a>

## FDataprepEditor::GetReferencerPropertyName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 597 · function

```
bool FDataprepEditor::GetReferencerPropertyName(UObject * Object,FString & OutPropertyName) const
```

AST · строки 597–617

```
599 Если (Object == PreviewWorld)
601   Записывает в OutPropertyName значение "PreviewWorld"
603 Иначе
603   Если (Object == AssetsTransientPackage)
605     Записывает в OutPropertyName значение "AssetsTransientPackage"
607   Иначе
607     Если (Object == DataprepGraph)
609       Записывает в OutPropertyName значение "DataprepGraph"
611     Иначе
613       Возвращает false
616 Возвращает true
```

<a id="sym-188617"></a>

## FDataprepEditor::BindCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 619 · function

```
void FDataprepEditor::BindCommands()
```

AST · строки 619–638

```
621 Объявляет — const FDataprepEditorCommands& Commands = FDataprepEditorCommands::Get();
623 Объявляет — const TSharedRef<FUICommandList>& UICommandList = GetToolkitCommands();
625 Вызывает UICommandList->MapAction( Commands.SaveScene, FExecuteAction::CreateSP(this, &FDataprepEditor::OnSaveScene))
629 Вызывает UICommandList->MapAction( Commands.ExecutePipeline, FExecuteAction::CreateSP(this, &FDataprepEditor::OnExecutePipeline), FCanExecuteAction::CreateSP(this, &FDataprepEditor::CanExecutePipeline))
634 Вызывает UICommandList->MapAction( Commands.CommitWorld, FExecuteAction::CreateSP(this, &FDataprepEditor::OnCommitWorld), FCanExecuteAction::CreateSP(this, &FDataprepEditor::CanCommitWorld))
```

<a id="sym-188618"></a>

## FDataprepEditor::OnSaveScene

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 640 · function

```
void FDataprepEditor::OnSaveScene()
```

Передаёт управление TRACE_CPUPROFILER_EVENT_SCOPE с аргументами FDataprepEditor::OnSaveScene. Сам вызов записан как отдельная инструкция.

AST · строки 640–644

```
642 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepEditor::OnSaveScene)
```

<a id="sym-188619"></a>

## FDataprepEditor::OnBuildWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 646 · function

```
void FDataprepEditor::OnBuildWorld()
```

AST · строки 646–721

```
648 Объявляет — UE::Dataprep::Private::FScopeDataprepEditorSelectionCache SelectionCache( *this );
650 Объявляет — UDataprepAssetInterface* DataprepAssetInterface = DataprepAssetInterfacePtr.Get();
651 Если (!ensureAlways(DataprepAssetInterface))
653   Завершает вызов без значения
656 Если (!ensureAlways(PreviewWorld) || !ensureAlways(PreviewWorld->IsValidLowLevel()))
658   Завершает вызов без значения
661 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepEditor::OnBuildWorld)
663 Если (DataprepAssetInterface->GetProducers()->GetProducersCount() == 0)
665   Вызывает ResetBuildWorld()
666   Завершает вызов без значения
669 Вызывает DataprepCorePrivateUtils::Analytics::ImportTriggered( DataprepAssetInterfacePtr.Get() )
671 Вызывает CleanPreviewWorld()
673 Записывает в AssetsTransientPackage значение NewObject< UPackage >( nullptr, *GetTransientContentFolder(), RF_Transient )
674 Вызывает AssetsTransientPackage->FullyLoad()
676 Объявляет — TSharedPtr< FDataprepCoreUtils::FDataprepFeedbackContext > FeedbackContext( new FDataprepCoreUtils::FDataprepFeedbackContext );
678 Объявляет — TSharedPtr< IDataprepProgressReporter > ProgressReporter( new FDataprepCoreUtils::FDataprepProgressUIReporter( FeedbackContext.ToSharedRef() ) );
680 Объявляет — FTimeLogger TimeLogger( TEXT("Import") );
682 Объявляет — FDataprepProducerContext Context;
683 Вызывает Context.SetWorld( PreviewWorld ) .SetRootPackage( AssetsTransientPackage ) .SetLogger( TSharedPtr< IDataprepLogger >( new FDataprepCoreUtils::FDataprepLogger ) ) .SetProgressReporter( ProgressReporter )
688 Записывает в Assets значение DataprepAssetInterface->GetProducers()->Produce( Context )
691 Если ( ProgressReporter->IsWorkCancelled() )
694   Вызывает ResetBuildWorld()
695   Завершает вызов без значения
698 Вызывает UpdateDataForPreviewSystem()
700 Вызывает CachedAssets.Empty(Assets.Num())
701 Перебор — for(TWeakObjectPtr<UObject>& WeakObject : Assets)
703   Если (UObject* Object = WeakObject.Get())
705     Вызывает CachedAssets.Emplace( Object )
709 Вызывает TakeSnapshot()
712 Записывает в PreExecuteStatsPtr значение FDataprepStats::GenerateWorldStats(PreviewWorld)
713 Вызывает PostExecuteStatsPtr.Reset()
714 Вызывает RefreshStatsTab()
716 Вызывает UpdatePreviewPanels()
717 Вызывает SceneViewportView->FocusViewportOnScene()
719 Записывает в bWorldBuilt значение true
720 Записывает в bIsFirstRun значение true
```

<a id="sym-188620"></a>

## FDataprepEditor::OnDataprepAssetChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 723 · function

```
void FDataprepEditor::OnDataprepAssetChanged(FDataprepAssetChangeType ChangeType)
```

AST · строки 723–746

```
725 Выбор ветви — switch(ChangeType)
727   Ветка FDataprepAssetChangeType::RecipeModified
729     Записывает в bPipelineChanged значение true
731     Выходит из ближайшего цикла или switch — break;
733   Ветка FDataprepAssetChangeType::ProducerAdded
734   Ветка FDataprepAssetChangeType::ProducerRemoved
735   Ветка FDataprepAssetChangeType::ProducerModified
738     Вызывает ResetBuildWorld()
740     Выходит из ближайшего цикла или switch — break;
742   Ветка default
743     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-188621"></a>

## FDataprepEditor::ResetBuildWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 748 · function

```
void FDataprepEditor::ResetBuildWorld()
```

AST · строки 748–756

```
750 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepEditor::ResetBuildWorld)
752 Записывает в bWorldBuilt значение false
753 Вызывает CleanPreviewWorld()
754 Вызывает UpdatePreviewPanels()
755 Вызывает FDataprepCoreUtils::DeleteTemporaryFolders( GetTransientContentFolder() )
```

<a id="sym-188622"></a>

## FDataprepEditor::CleanPreviewWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 758 · function

```
void FDataprepEditor::CleanPreviewWorld()
```

AST · строки 758–826

```
760 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepEditor::CleanPreviewWorld)
762 Объявляет — FTimeLogger TimeLogger( TEXT("CleanPreviewWorld") );
765 Перебор — for (ULevel* Level : PreviewWorld->GetLevels())
767   Объявляет — TArray<AActor*> LevelActors( Level->Actors );
769   Перебор — for( AActor* Actor : LevelActors )
771     Если (IsValid(Actor) && !DefaultActorsInPreviewWorld.Contains(Actor))
773       Вызывает PreviewWorld->EditorDestroyActor(Actor, true)
777       Вызывает Actor->UObject::Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
782 Вызывает SceneViewportView->ClearScene()
785 Объявляет — const FString TransientContentFolder( GetTransientContentFolder() );
786 Объявляет — TArray<UObject*> ObjectsToDelete;
787 Перебор — for( FSoftObjectPath& SoftObjectPath : CachedAssets )
789   Если (SoftObjectPath.GetLongPackageName().StartsWith(TransientContentFolder))
791     Объявляет — FSoftObjectPath PackagePath(SoftObjectPath.GetLongPackageName());
792     Объявляет — UPackage* Package = Cast<UPackage>(PackagePath.ResolveObject());
794     Объявляет — UObject* ObjectToDelete = StaticFindObjectFast(nullptr, Package, *SoftObjectPath.GetAssetName());
795     Если (!ObjectToDelete)
797       Переходит к следующей итерации — continue;
800     Вызывает ObjectToDelete->ClearFlags(RF_Transactional)
802     Если (UMaterialInstanceConstant* MaterialInstanceConstant = Cast<UMaterialInstanceConstant>(ObjectToDelete))
804       Вызывает MaterialInstanceConstant->SetParentEditorOnly(nullptr)
805       Вызывает MaterialInstanceConstant->PostEditChange()
808     Вызывает FDataprepCoreUtils::MoveToTransientPackage( ObjectToDelete )
809     Вызывает ObjectsToDelete.Add( ObjectToDelete )
814 Объявляет — ELogVerbosity::Type PrevLogStaticMeshVerbosity = LogStaticMesh.GetVerbosity();
815 Вызывает LogStaticMesh.SetVerbosity( ELogVerbosity::Error )
817 Вызывает FDataprepCoreUtils::PurgeObjects( MoveTemp( ObjectsToDelete ) )
820 Вызывает LogStaticMesh.SetVerbosity( PrevLogStaticMeshVerbosity )
822 Вызывает CachedAssets.Reset()
823 Вызывает Assets.Reset()
825 Вызывает PreviewWorld->CleanupActors()
```

<a id="sym-188623"></a>

## FDataprepEditor::OnExecutePipeline

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 828 · function

```
void FDataprepEditor::OnExecutePipeline()
```

AST · строки 828–905

```
830 Объявляет — UE::Dataprep::Private::FScopeDataprepEditorSelectionCache SelectionCache( *this );
832 Если ( DataprepAssetInterfacePtr->GetConsumer() == nullptr )
834   Завершает вызов без значения
837 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepEditor::OnExecutePipeline)
839 Вызывает DataprepCorePrivateUtils::Analytics::ExecuteTriggered( DataprepAssetInterfacePtr.Get() )
842 Вызывает DetailsView->ShowDetailsObjects(TArray<UObject*>())
844 Если (!bIsFirstRun)
846   Вызывает RestoreFromSnapshot()
850 Вызывает SceneViewportView->ClearScene()
854 Объявляет — FTimeLogger TimeLogger( TEXT("ExecutePipeline") );
858 Объявляет — TGuardValue<bool> IgnoreCloseRequestGuard(bIgnoreCloseRequest, true);
860 Объявляет — TSharedPtr< FDataprepCoreUtils::FDataprepFeedbackContext > FeedbackContext(new FDataprepCoreUtils::FDataprepFeedbackContext);
862 Объявляет — FFeedbackContext* OldGWarn = GWarn;
863 Записывает в GWarn значение FeedbackContext.Get()
865 Вызывает ActionsContext->SetProgressReporter( TSharedPtr< IDataprepProgressReporter >( new FDataprepCoreUtils::FDataprepProgressUIReporter( FeedbackContext.ToSharedRef() ) ) )
866 Вызывает ActionsContext->SetWorld( PreviewWorld ).SetAssets( Assets )
868 Вызывает DataprepAssetInterfacePtr->ExecuteRecipe( ActionsContext )
870 Записывает в GWarn значение OldGWarn
873 Записывает в Assets значение ActionsContext->Assets.Array()
876 Если ( ActionsContext->ProgressReporterPtr->IsWorkCancelled() )
878   Вызывает RestoreFromSnapshot()
881 Вызывает UpdateDataForPreviewSystem()
884 Вызывает SceneViewportView->UpdateScene()
887 Перебор — for( TWeakObjectPtr<UObject>& Asset : Assets )
889   Если ( Asset.IsValid() )
891     Вызывает CachedAssets.Emplace( Asset.Get() )
896 Записывает в bIsFirstRun значение false
898 Записывает в bPipelineChanged значение false
900 Вызывает SceneOutliner->FullRefresh()
903 Записывает в PostExecuteStatsPtr значение FDataprepStats::GenerateWorldStats(PreviewWorld)
904 Вызывает RefreshStatsTab()
```

<a id="sym-188624"></a>

## FDataprepEditor::OnCommitWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 907 · function

```
void FDataprepEditor::OnCommitWorld()
```

AST · строки 907–974

```
909 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepEditor::OnCommitWorld)
911 Объявляет — FTimeLogger TimeLogger( TEXT("Commit") );
914 Если ( bIsFirstRun && DataprepAssetInterfacePtr->HasActions())
916   Объявляет — const FText Title( LOCTEXT( "DataprepEditor_ProceedWithCommit", "Proceed with commit" ) );
917   Объявляет — const FText Message( LOCTEXT( "DataprepEditor_ConfirmCommitPipelineNotExecuted", "The action pipeline has not been executed.\nDo you want to proceed with the commit anyway?" ) );
919   Если ( FMessageDialog::Open( EAppMsgType::YesNo, Message, Title ) != EAppReturnType::Yes )
921     Завершает вызов без значения
925 Иначе
925   Если ( !bIsFirstRun && bPipelineChanged )
927     Объявляет — const FText Title( LOCTEXT( "DataprepEditor_ProceedWithCommit", "Proceed with commit" ) );
928     Объявляет — const FText Message( LOCTEXT( "DataprepEditor_ConfirmCommitPipelineChanged", "The action pipeline has changed since last execution.\nDo you want to proceed with the commit anyway?" ) );
930     Если ( FMessageDialog::Open( EAppMsgType::YesNo, Message, Title ) != EAppReturnType::Yes )
932       Завершает вызов без значения
936 Вызывает DataprepCorePrivateUtils::Analytics::CommitTriggered( DataprepAssetInterfacePtr.Get() )
939 Вызывает SceneViewportView->ClearScene()
942 Объявляет — TArray<TWeakObjectPtr<UObject>> ValidAssets( MoveTemp(Assets) );
944 Объявляет — FDataprepConsumerContext Context;
945 Вызывает Context.SetWorld( PreviewWorld ) .SetAssets( ValidAssets ) .SetTransientContentFolder( GetTransientContentFolder() ) .SetLogger( TSharedPtr<IDataprepLogger>( new FDataprepCoreUtils::FDataprepLogger ) ) .SetProgressReporter( TSharedPtr< IDataprepProgressReporter >( new FDataprepCoreUtils::FDataprepProgressUIReporter() ) )
951 Если ( !DataprepAssetInterfacePtr->RunConsumer( Context ) )
953   Вызывает UE_LOGF( LogDataprepEditor, Error, "Consumer failed..." )
956   Вызывает RestoreFromSnapshot()
959   Вызывает SceneViewportView->UpdateScene()
962   Записывает в bIsFirstRun значение true
964   Завершает вызов без значения
967 Вызывает ResetBuildWorld()
969 Вызывает UpdateDataForPreviewSystem()
971 Вызывает PreExecuteStatsPtr.Reset()
972 Вызывает PostExecuteStatsPtr.Reset()
973 Вызывает RefreshStatsTab()
```

<a id="sym-188625"></a>

## FDataprepEditor::ExtendMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 976 · function

```
void FDataprepEditor::ExtendMenu()
```

AST · строки 976–980

```
978 Объявляет — IDataprepEditorModule* DataprepEditorModule = &FModuleManager::LoadModuleChecked<IDataprepEditorModule>("DataprepEditor");
979 Вызывает AddMenuExtender(DataprepEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-188626"></a>

## FDataprepEditor::ExtendToolBar

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 982 · function

```
void FDataprepEditor::ExtendToolBar()
```

AST · строки 982–1012

```
984 Операция — struct Local { static void FillToolbar(FToolBarBuilder& ToolbarBuilder, FDataprepEditor* ThisEditor) { ToolbarBuilder.BeginSection("Run"); { ToolbarBuilder.AddToolBarButton(FDataprepEditorCommands::Get().ExecutePipeline); ToolbarBuilder.AddToolBarButton(FDataprepEditorCommands::Get().CommitWorld); } ToolbarBuilder.EndSection(); } }
997 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
999 Объявляет — FDataprepEditor* ThisEditor = this;
1001 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, ToolkitCommands, FToolBarExtensionDelegate::CreateStatic(&Local::FillToolbar, ThisEditor) )
1008 Вызывает AddToolbarExtender(ToolbarExtender)
1010 Объявляет — IDataprepEditorModule* DataprepEditorModule = &FModuleManager::LoadModuleChecked<IDataprepEditorModule>("DataprepEditor");
1011 Вызывает AddToolbarExtender(DataprepEditorModule->GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-188627"></a>

## FDataprepEditor::ExtendToolBar::Local::FillToolbar

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 986 · function

```
void FDataprepEditor::ExtendToolBar::Local::FillToolbar(FToolBarBuilder & ToolbarBuilder,FDataprepEditor * ThisEditor)
```

AST · строки 986–994

```
988 Вызывает ToolbarBuilder.BeginSection("Run")
990 Вызывает ToolbarBuilder.AddToolBarButton(FDataprepEditorCommands::Get().ExecutePipeline)
991 Вызывает ToolbarBuilder.AddToolBarButton(FDataprepEditorCommands::Get().CommitWorld)
993 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-188628"></a>

## FDataprepEditor::CreateTabs

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1014 · function

```
void FDataprepEditor::CreateTabs()
```

AST · строки 1014–1035

```
1016 Вызывает CreateAssetPreviewTab()
1018 Вызывает CreateGraphEditor()
1020 Записывает в DataprepAssetView значение SNew( SDataprepAssetView, DataprepAssetInterfacePtr.Get() ) .DataprepImportProducersDelegate( FDataprepImportProducers::CreateSP(this, &FDataprepEditor::OnBuildWorld) ) .DataprepImportProducersEnabledDelegate( FDataprepImportProducersEnabled::CreateSP(this, &FDataprepEditor::CanBuildWorld) )
1025 Записывает в SceneViewportView значение SNew( SDataprepEditorViewport, SharedThis(this) ) .WorldToPreview( PreviewWorld )
1028 Вызывает CreateScenePreviewTab()
1031 Вызывает CreateDetailsViews()
1033 Вызывает AssetPreviewView->OnKeyDown().BindSP( SceneViewportView.Get(), &SDataprepEditorViewport::OnKeyDown )
1034 Вызывает ScenePreviewView->OnKeyDown().BindRaw( SceneViewportView.Get(), &SDataprepEditorViewport::OnKeyDown )
```

<a id="sym-188629"></a>

## FDataprepEditor::SpawnTabScenePreview

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1037 · function

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabScenePreview(const FSpawnTabArgs & Args)
```

AST · строки 1037–1046

```
1039 Вызывает check(Args.GetTabId() == ScenePreviewTabId)
1041 Возвращает SNew(SDockTab) .Label(LOCTEXT("DataprepEditor_ScenePreviewTab_Title", "Scene Preview")) [ ScenePreviewView.ToSharedRef() ]
```

<a id="sym-188630"></a>

## FDataprepEditor::SpawnTabAssetPreview

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1048 · function

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabAssetPreview(const FSpawnTabArgs & Args)
```

AST · строки 1048–1062

```
1050 Вызывает check(Args.GetTabId() == AssetPreviewTabId)
1052 Возвращает SNew(SDockTab) .Label(LOCTEXT("DataprepEditor_AssetPreviewTab_Title", "Asset Preview")) [ SNew(SBorder) .Padding(2.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ AssetPreviewView.ToSharedRef() ] ]
```

<a id="sym-188631"></a>

## FDataprepEditor::CreateAssetPreviewTab

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1064 · function

```
void FDataprepEditor::CreateAssetPreviewTab()
```

AST · строки 1064–1085

```
1066 Записывает в AssetPreviewView значение SNew(AssetPreviewWidget::SAssetsPreviewWidget)
1067 Вызывает AssetPreviewView->OnSelectionChanged().AddLambda( [this](TSet< UObject* > Selection) { SetDetailsObjects(MoveTemp(Selection), false); } )
1074 Вызывает AssetPreviewView->OnContextMenu().BindLambda( [this](TSet< UObject* > Selection) -> TSharedPtr<SWidget> { UDataprepEditorContextMenuContext* ContextObject = NewObject<UDataprepEditorContextMenuContext>(); ContextObject->SelectedObjects = Selection.Array(); ContextObject->DataprepAsset = GetDataprepAsset(); UToolMenus* ToolMenus = UToolMenus::Get(); FToolMenuContext MenuContext( ContextObject ); return ToolMenus->GenerateWidget( "DataprepEditor.AssetContextMenu", MenuContext ); })
```

<a id="sym-188632"></a>

## FDataprepEditor::CreateAssetPreviewTab::__anon9a5feac70702

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1069 · function

```
FDataprepEditor::CreateAssetPreviewTab::__anon9a5feac70702(TSet< UObject* > Selection)
```

Лямбда AST · строки 1069–1071

```
1068 Захват лямбды — [this]
1070 Вызывает SetDetailsObjects(MoveTemp(Selection), false)
```

<a id="sym-188633"></a>

## FDataprepEditor::CreateAssetPreviewTab::__anon9a5feac70802

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1076 · function

```
TSharedPtr<SWidget> FDataprepEditor::CreateAssetPreviewTab::__anon9a5feac70802(TSet< UObject* > Selection)
```

Лямбда AST · строки 1076–1084

```
1075 Захват лямбды — [this]
1077 Объявляет — UDataprepEditorContextMenuContext* ContextObject = NewObject<UDataprepEditorContextMenuContext>();
1078 Записывает в ContextObject->SelectedObjects значение Selection.Array()
1079 Записывает в ContextObject->DataprepAsset значение GetDataprepAsset()
1081 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1082 Объявляет — FToolMenuContext MenuContext( ContextObject );
1083 Возвращает ToolMenus->GenerateWidget( "DataprepEditor.AssetContextMenu", MenuContext )
```

<a id="sym-188634"></a>

## FDataprepEditor::RegisterCopyNameAndLabelMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1087 · function

```
void FDataprepEditor::RegisterCopyNameAndLabelMenu()
```

AST · строки 1087–1139

```
1089 Объявляет — TFunction<void(const FName&, const FName&)> RegisterMenu = [](const FName& MenuNameToExtend, const FName& MenuSection) { UToolMenus* ToolMenus = UToolMenus::Get(); UToolMenu* Menu = ToolMenus->ExtendMenu(MenuNameToExtend); if (!Menu) { return; } FToolMenuSection& AssetActionsSection = Menu->FindOrAddSection(MenuSection); AssetActionsSection.AddDynamicEntry("GetCopyName", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UDataprepEditorContextMenuContext* Context = InSection.FindContext<UDataprepEditorContextMenuContext>(); if (Context) { if (Context->SelectedObjects.Num() == 1) { InSection.AddMenuEntry( "CopyName", LOCTEXT("CopyNameLabel", "Copy Name"), LOCTEXT("CopyNameTooltip", "Copy name to clipboard"), FSlateIcon(), FExecuteAction::CreateLambda([Obj = Context->SelectedObjects[0]]() { FPlatformApplicationMisc::ClipboardCopy(*Obj->GetName()); })); if (AActor* Actor = Cast<AActor>(Context->SelectedObjects[0])) { InSection.AddMenuEntry( "CopyLabel", LOCTEXT("CopyLabelLabel", "Copy Label"), LOCTEXT("CopyLabelTooltip", "Copy actor label to clipboard"), FSlateIcon(), FExecuteAction::CreateLambda([Actor]() { FPlatformApplicationMisc::ClipboardCopy(*Actor->GetActorLabel()); })); } } } })); };
1137 Вызывает RegisterMenu("DataprepEditor.AssetContextMenu", "AssetActions")
1138 Вызывает RegisterMenu("DataprepEditor.SceneOutlinerContextMenu", "SceneOutlinerActions")
```

<a id="sym-188635"></a>

## FDataprepEditor::RegisterCopyNameAndLabelMenu::__anon9a5feac70902

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1090 · function

```
FDataprepEditor::RegisterCopyNameAndLabelMenu::__anon9a5feac70902(const FName& MenuNameToExtend, const FName& MenuSection)
```

Лямбда AST · строки 1090–1135

```
1089 Захват лямбды — []
1091 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1093 Объявляет — UToolMenu* Menu = ToolMenus->ExtendMenu(MenuNameToExtend);
1095 Если (!Menu)
1097   Завершает вызов без значения
1100 Объявляет — FToolMenuSection& AssetActionsSection = Menu->FindOrAddSection(MenuSection);
1102 Вызывает AssetActionsSection.AddDynamicEntry("GetCopyName", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UDataprepEditorContextMenuContext* Context = InSection.FindContext<UDataprepEditorContextMenuContext>(); if (Context) { if (Context->SelectedObjects.Num() == 1) { InSection.AddMenuEntry( "CopyName", LOCTEXT("CopyNameLabel", "Copy Name"), LOCTEXT("CopyNameTooltip", "Copy name to clipboard"), FSlateIcon(), FExecuteAction::CreateLambda([Obj = Context->SelectedObjects[0]]() { FPlatformApplicationMisc::ClipboardCopy(*Obj->GetName()); })); if (AActor* Actor = Cast<AActor>(Context->SelectedObjects[0])) { InSection.AddMenuEntry( "CopyLabel", LOCTEXT("CopyLabelLabel", "Copy Label"), LOCTEXT("CopyLabelTooltip", "Copy actor label to clipboard"), FSlateIcon(), FExecuteAction::CreateLambda([Actor]() { FPlatformApplicationMisc::ClipboardCopy(*Actor->GetActorLabel()); })); } } } }))
```

<a id="sym-188636"></a>

## FDataprepEditor::RegisterCopyNameAndLabelMenu::__anon9a5feac70902::__anon9a5feac70a02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1103 · function

```
FDataprepEditor::RegisterCopyNameAndLabelMenu::__anon9a5feac70902::__anon9a5feac70a02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1103–1134

```
1102 Захват лямбды — []
1104 Объявляет — UDataprepEditorContextMenuContext* Context = InSection.FindContext<UDataprepEditorContextMenuContext>();
1105 Если (Context)
1107   Если (Context->SelectedObjects.Num() == 1)
1109     Вызывает InSection.AddMenuEntry( "CopyName", LOCTEXT("CopyNameLabel", "Copy Name"), LOCTEXT("CopyNameTooltip", "Copy name to clipboard"), FSlateIcon(), FExecuteAction::CreateLambda([Obj = Context->SelectedObjects[0]]() { FPlatformApplicationMisc::ClipboardCopy(*Obj->GetName()); }))
1120     Если (AActor* Actor = Cast<AActor>(Context->SelectedObjects[0]))
1122       Вызывает InSection.AddMenuEntry( "CopyLabel", LOCTEXT("CopyLabelLabel", "Copy Label"), LOCTEXT("CopyLabelTooltip", "Copy actor label to clipboard"), FSlateIcon(), FExecuteAction::CreateLambda([Actor]() { FPlatformApplicationMisc::ClipboardCopy(*Actor->GetActorLabel()); }))
```

<a id="sym-188637"></a>

## FDataprepEditor::RegisterCopyNameAndLabelMenu::__anon9a5feac70902::__anon9a5feac70a02::__anon9a5feac70b02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1115 · function

```
FDataprepEditor::RegisterCopyNameAndLabelMenu::__anon9a5feac70902::__anon9a5feac70a02::__anon9a5feac70b02()
```

Лямбда AST · строки 1115–1117

```
1114 Захват лямбды — [Obj = Context->SelectedObjects[0]]
1116 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Obj->GetName())
```

<a id="sym-188638"></a>

## FDataprepEditor::RegisterCopyNameAndLabelMenu::__anon9a5feac70902::__anon9a5feac70a02::__anon9a5feac70c02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1128 · function

```
FDataprepEditor::RegisterCopyNameAndLabelMenu::__anon9a5feac70902::__anon9a5feac70a02::__anon9a5feac70c02()
```

Лямбда AST · строки 1128–1130

```
1127 Захват лямбды — [Actor]
1129 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Actor->GetActorLabel())
```

<a id="sym-188639"></a>

## FDataprepEditor::RegisterSelectReferencedAssetsMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1141 · function

```
void FDataprepEditor::RegisterSelectReferencedAssetsMenu()
```

AST · строки 1141–1187

```
1143 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1144 Объявляет — UToolMenu* Menu = ToolMenus->ExtendMenu("DataprepEditor.SceneOutlinerContextMenu");
1146 Если (!Menu)
1148   Завершает вызов без значения
1151 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("SceneOutlinerActions");
1153 Вызывает Section.AddDynamicEntry("SelectAssets", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { UDataprepEditorContextMenuContext* Context = InSection.FindContext<UDataprepEditorContextMenuContext>(); if (!Context) { return; } TSet<AActor*> SelectedActors; for (UObject* Obj : Context->SelectedObjects) { if (AActor* Actor = Cast<AActor>(Obj)) { SelectedActors.Add(Actor); } } if (SelectedActors.Num() == 0) { return; } TSet<UObject*> AssetSelection = FDataprepEditorUtils::GetReferencedAssets(SelectedActors); InSection.AddMenuEntry( "CopyLabel", LOCTEXT("SelectReferencedAssetsLabel", "Select Referenced Assets"), LOCTEXT("SelectReferencedAssetsTooltip", "Select assets referenced by the selected actors"), FSlateIcon(), FExecuteAction::CreateLambda([this, AssetSelection]() { AssetPreviewView->SelectMatchingItems(AssetSelection); })); }))
```

<a id="sym-188640"></a>

## FDataprepEditor::RegisterSelectReferencedAssetsMenu::__anon9a5feac70d02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1154 · function

```
FDataprepEditor::RegisterSelectReferencedAssetsMenu::__anon9a5feac70d02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1154–1186

```
1153 Захват лямбды — [this]
1155 Объявляет — UDataprepEditorContextMenuContext* Context = InSection.FindContext<UDataprepEditorContextMenuContext>();
1156 Если (!Context)
1158   Завершает вызов без значения
1161 Объявляет — TSet<AActor*> SelectedActors;
1162 Перебор — for (UObject* Obj : Context->SelectedObjects)
1164   Если (AActor* Actor = Cast<AActor>(Obj))
1166     Вызывает SelectedActors.Add(Actor)
1170 Если (SelectedActors.Num() == 0)
1172   Завершает вызов без значения
1175 Объявляет — TSet<UObject*> AssetSelection = FDataprepEditorUtils::GetReferencedAssets(SelectedActors);
1177 Вызывает InSection.AddMenuEntry( "CopyLabel", LOCTEXT("SelectReferencedAssetsLabel", "Select Referenced Assets"), LOCTEXT("SelectReferencedAssetsTooltip", "Select assets referenced by the selected actors"), FSlateIcon(), FExecuteAction::CreateLambda([this, AssetSelection]() { AssetPreviewView->SelectMatchingItems(AssetSelection); }))
```

<a id="sym-188641"></a>

## FDataprepEditor::RegisterSelectReferencedAssetsMenu::__anon9a5feac70d02::__anon9a5feac70e02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1183 · function

```
FDataprepEditor::RegisterSelectReferencedAssetsMenu::__anon9a5feac70d02::__anon9a5feac70e02()
```

Лямбда AST · строки 1183–1185

```
1182 Захват лямбды — [this, AssetSelection]
1184 Вызывает AssetPreviewView->SelectMatchingItems(AssetSelection)
```

<a id="sym-188642"></a>

## FDataprepEditor::RegisterSelectReferencingActorsMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1189 · function

```
void FDataprepEditor::RegisterSelectReferencingActorsMenu()
```

AST · строки 1189–1225

```
1191 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1192 Объявляет — UToolMenu* Menu = ToolMenus->ExtendMenu("DataprepEditor.AssetContextMenu");
1194 Если (!Menu)
1196   Завершает вызов без значения
1199 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("AssetActions");
1201 Вызывает Section.AddDynamicEntry("SelectActors", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { UDataprepEditorContextMenuContext* Context = InSection.FindContext<UDataprepEditorContextMenuContext>(); if (!Context || Context->SelectedObjects.Num() == 0) { return; } TSet<UObject*> ReferencedAssets(Context->SelectedObjects); InSection.AddMenuEntry( "SelectReferencingActors", LOCTEXT("SelectReferencingActorsLabel", "Select Referencing Actors"), LOCTEXT("SelectReferencingActorsTooltip", "Select actors that reference the selected assets"), FSlateIcon(), FExecuteAction::CreateLambda([this, ReferencedAssets]() { TSet<TWeakObjectPtr<UObject>> Actors = FDataprepEditorUtils::GetActorsReferencingAssets(PreviewWorld, ReferencedAssets); if (Actors.Num() > 0) { SetWorldObjectsSelection(MoveTemp(Actors)); } })); }))
```

<a id="sym-188643"></a>

## FDataprepEditor::RegisterSelectReferencingActorsMenu::__anon9a5feac70f02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1202 · function

```
FDataprepEditor::RegisterSelectReferencingActorsMenu::__anon9a5feac70f02(FToolMenuSection& InSection)
```

Лямбда AST · строки 1202–1224

```
1201 Захват лямбды — [this]
1203 Объявляет — UDataprepEditorContextMenuContext* Context = InSection.FindContext<UDataprepEditorContextMenuContext>();
1204 Если (!Context || Context->SelectedObjects.Num() == 0)
1206   Завершает вызов без значения
1209 Объявляет — TSet<UObject*> ReferencedAssets(Context->SelectedObjects);
1211 Вызывает InSection.AddMenuEntry( "SelectReferencingActors", LOCTEXT("SelectReferencingActorsLabel", "Select Referencing Actors"), LOCTEXT("SelectReferencingActorsTooltip", "Select actors that reference the selected assets"), FSlateIcon(), FExecuteAction::CreateLambda([this, ReferencedAssets]() { TSet<TWeakObjectPtr<UObject>> Actors = FDataprepEditorUtils::GetActorsReferencingAssets(PreviewWorld, ReferencedAssets); if (Actors.Num() > 0) { SetWorldObjectsSelection(MoveTemp(Actors)); } }))
```

<a id="sym-188644"></a>

## FDataprepEditor::RegisterSelectReferencingActorsMenu::__anon9a5feac70f02::__anon9a5feac71002

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1217 · function

```
FDataprepEditor::RegisterSelectReferencingActorsMenu::__anon9a5feac70f02::__anon9a5feac71002()
```

Лямбда AST · строки 1217–1223

```
1216 Захват лямбды — [this, ReferencedAssets]
1218 Объявляет — TSet<TWeakObjectPtr<UObject>> Actors = FDataprepEditorUtils::GetActorsReferencingAssets(PreviewWorld, ReferencedAssets);
1219 Если (Actors.Num() > 0)
1221   Вызывает SetWorldObjectsSelection(MoveTemp(Actors))
```

<a id="sym-188645"></a>

## FDataprepEditor::SpawnTabPalette

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1227 · function

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabPalette(const FSpawnTabArgs & Args)
```

AST · строки 1227–1241

```
1229 Вызывает check(Args.GetTabId() == PaletteTabId)
1231 Если (!bIsDataprepInstance)
1233   Возвращает SNew(SDockTab) .Label(LOCTEXT("PaletteTab", "Palette")) [ SNew(SDataprepPalette) ]
1240 Возвращает SNew(SDockTab)
```

<a id="sym-188646"></a>

## FDataprepEditor::SpawnTabDataprep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1243 · function

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabDataprep(const FSpawnTabArgs & Args)
```

AST · строки 1243–1257

```
1245 Вызывает check(Args.GetTabId() == DataprepAssetTabId)
1247 Возвращает SNew(SDockTab) .Label(LOCTEXT("DataprepEditor_DataprepTab_Title", "Dataprep")) [ SNew(SBorder) .Padding(2.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ DataprepAssetView.ToSharedRef() ] ]
```

<a id="sym-188647"></a>

## FDataprepEditor::RefreshStatsTab

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1259 · function

```
void FDataprepEditor::RefreshStatsTab()
```

AST · строки 1259–1307

```
1261 Если (!StatsTabPtr.IsValid())
1263   Завершает вызов без значения
1266 Вызывает check(StatsWidgetPtr.IsValid())
1268 Объявляет — TSharedPtr<SDataprepStats> StatsWidget = StatsWidgetPtr.Pin();
1270 Если (PreExecuteStatsPtr.IsValid())
1273   Объявляет — FDataprepStatPtr StatPtr = StatsWidget->GetStat(StatNameDrawCalls);
1274   Записывает в StatPtr->PreExecuteCount значение TAttribute<int32>::Create(TAttribute<int32>::FGetter::CreateLambda([this]() { return SceneViewportView->GetDrawCallsAverage(); }))
1278   Вызывает StatsWidget->SetStats(PreExecuteStatsPtr, true)
1281   Если (PostExecuteStatsPtr.IsValid())
1284     Объявляет — FDataprepStatPtr StatPtr = StatsWidget->GetStat(StatNameDrawCalls);
1285     Записывает в StatPtr->PreExecuteCount значение SceneViewportView->GetDrawCallsAverage()
1286     Записывает в StatPtr->PostExecuteCount значение TAttribute<int32>::Create(TAttribute<int32>::FGetter::CreateLambda([this]() { return SceneViewportView->GetDrawCallsAverage(); }))
1290     Вызывает StatsWidget->SetStats(PostExecuteStatsPtr, false)
1292   Иначе
1294     Вызывает StatsWidget->ClearStats(false, true)
1297 Иначе
1300   Вызывает StatsWidget->ClearStats(true, true)
1303   Объявляет — FDataprepStatPtr StatPtr = StatsWidget->GetStat(StatNameDrawCalls);
1304   Записывает в StatPtr->PreExecuteCount значение TAttribute<int32>()
1305   Записывает в StatPtr->PostExecuteCount значение TAttribute<int32>()
```

<a id="sym-188648"></a>

## FDataprepEditor::RefreshStatsTab::__anon9a5feac71102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1275 · function

```
FDataprepEditor::RefreshStatsTab::__anon9a5feac71102()
```

Лямбда AST · строки 1275–1277

```
1274 Захват лямбды — [this]
1276 Возвращает SceneViewportView->GetDrawCallsAverage()
```

<a id="sym-188649"></a>

## FDataprepEditor::RefreshStatsTab::__anon9a5feac71202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1287 · function

```
FDataprepEditor::RefreshStatsTab::__anon9a5feac71202()
```

Лямбда AST · строки 1287–1289

```
1286 Захват лямбды — [this]
1288 Возвращает SceneViewportView->GetDrawCallsAverage()
```

<a id="sym-188650"></a>

## FDataprepEditor::SpawnTabStatistics

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1309 · function

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabStatistics(const FSpawnTabArgs & Args)
```

AST · строки 1309–1348

```
1311 Вызывает check(Args.GetTabId() == DataprepStatisticsTabId)
1313 Объявляет — TSharedPtr<SDataprepStats> StatsWidget = SNew(SDataprepStats);
1315 Объявляет — TSharedRef<SDockTab> StatsTab = SNew(SDockTab) .Label(LOCTEXT("DataprepEditor_StatisticsTab_Title", "Statistics")) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(StatsWidget, SDataprepStats) ] ];
1325 Объявляет — const FName CategoryAssets("Assets");
1326 Объявляет — const FName CategoryScene("Scene (World)");
1328 Вызывает StatsWidget->AddStat(StatNameDrawCalls, CategoryScene, FDataprepStat(LOCTEXT("DataprepEditor_Stats_DrawCalls", "Draw Calls")))
1329 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameTriangles, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_Triangles", "Triangles")))
1330 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameVertices, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_Vertices", "Vertices")))
1331 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameNaniteTriangles, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_NaniteTriangles", "Nanite Triangles")))
1332 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameNaniteVertices, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_NaniteVertices", "Nanite Vertices")))
1333 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameTextures, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_Textures", "Textures")))
1334 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameTextureSize, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_TextureSize", "Max Texture Size")))
1335 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameMeshes, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_Meshes", "Meshes")))
1336 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameSkeletalMeshes, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_SkelMeshes", "Skeletal Meshes")))
1337 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameMaterials, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_Materials", "Materials")))
1338 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameLights, CategoryAssets, FDataprepStat(LOCTEXT("DataprepEditor_Stats_Lights", "Lights")))
1339 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameActors, CategoryScene, FDataprepStat(LOCTEXT("DataprepEditor_Stats_Actors", "Actors")))
1340 Вызывает StatsWidget->AddStat(FDataprepStats::StatNameActorComponents, CategoryScene, FDataprepStat(LOCTEXT("DataprepEditor_Stats_ActorComps", "Actor Components")))
1342 Записывает в StatsWidgetPtr значение StatsWidget
1343 Записывает в StatsTabPtr значение StatsTab
1345 Вызывает RefreshStatsTab()
1347 Возвращает StatsTab
```

<a id="sym-188651"></a>

## FDataprepEditor::SpawnTabSceneViewport

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1350 · function

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabSceneViewport(const FSpawnTabArgs & Args)
```

AST · строки 1350–1362

```
1352 Вызывает check( Args.GetTabId() == SceneViewportTabId )
1354 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label( LOCTEXT("DataprepEditor_SceneViewportTab_Title", "Viewport") ) [ SceneViewportView.ToSharedRef() ];
1361 Возвращает SpawnedTab
```

<a id="sym-188652"></a>

## FDataprepEditor::SpawnTabGraphEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1364 · function

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabGraphEditor(const FSpawnTabArgs & Args)
```

AST · строки 1364–1378

```
1366 Вызывает check(Args.GetTabId() == DataprepGraphEditorTabId)
1368 Если (!bIsDataprepInstance)
1370   Возвращает SNew(SDockTab) .Label(LOCTEXT("DataprepEditor_GraphEditorTab_Title", "Recipe Graph")) [ GraphEditor.ToSharedRef() ]
1377 Возвращает SNew(SDockTab)
```

<a id="sym-188653"></a>

## FDataprepEditor::CreateDataprepLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1380 · function

```
TSharedRef<FTabManager::FLayout> FDataprepEditor::CreateDataprepLayout()
```

AST · строки 1380–1458

```
1382 Возвращает FTabManager::NewLayout("Standalone_DataprepEditor_Layout_v0.10") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.75f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(AssetPreviewTabId, ETabState::OpenedTab) ->SetHideTabWell( true ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.55f) ->AddTab(SceneViewportTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(ScenePreviewTabId, ETabState::OpenedTab) ->SetHideTabWell( true ) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.15f) ->AddTab(PaletteTabId, ETabState::OpenedTab) ->SetHideTabWell( true ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.85f) ->AddTab(DataprepGraphEditorTabId, ETabState::OpenedTab) ->SetHideTabWell( true ) ) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(DataprepAssetTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(DetailsTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) ) )
```

<a id="sym-188654"></a>

## FDataprepEditor::CreateDataprepInstanceLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1460 · function

```
TSharedRef<FTabManager::FLayout> FDataprepEditor::CreateDataprepInstanceLayout()
```

AST · строки 1460–1521

```
1462 Возвращает FTabManager::NewLayout("Standalone_DataprepEditor_InstanceLayout_v0.3") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(ScenePreviewTabId, ETabState::OpenedTab) ->SetHideTabWell( true ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(AssetPreviewTabId, ETabState::OpenedTab) ->SetHideTabWell( true ) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.6f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.f) ->AddTab(SceneViewportTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.2f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(DataprepAssetTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(DetailsTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) ) )
```

<a id="sym-188655"></a>

## FDataprepEditor::UpdatePreviewPanels

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1523 · function

```
void FDataprepEditor::UpdatePreviewPanels(bool bInclude3DViewport)
```

AST · строки 1523–1543

```
1525 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepEditor::UpdatePreviewPanels)
1528 Объявляет — FTimeLogger TimeLogger( TEXT("UpdatePreviewPanels") );
1530 Вызывает AssetPreviewView->ClearAssetList()
1531 Объявляет — FString SubstitutePath = DataprepAssetInterfacePtr->GetOutermost()->GetName();
1532 Если (DataprepAssetInterfacePtr->GetConsumer() != nullptr && !DataprepAssetInterfacePtr->GetConsumer()->GetTargetContentFolder().IsEmpty())
1534   Записывает в SubstitutePath значение DataprepAssetInterfacePtr->GetConsumer()->GetTargetContentFolder()
1536 Вызывает AssetPreviewView->SetAssetsList( Assets, GetTransientContentFolder(), SubstitutePath )
1539 Если (bInclude3DViewport)
1541   Вызывает SceneViewportView->UpdateScene()
```

<a id="sym-188656"></a>

## FDataprepEditor::OnRequestClose

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1545 · function

```
bool FDataprepEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 1545–1563

```
1547 Объявляет — const int ActorCount = PreviewWorld->GetActorCount();
1548 Если ( InCloseReason != EAssetEditorCloseReason::AssetForceDeleted && bWorldBuilt && !bIgnoreCloseRequest && ActorCount > DefaultActorsInPreviewWorld.Num() )
1551   Объявляет — const FText Title( LOCTEXT( "DataprepEditor_ProceedWithClose", "Proceed with close") );
1552   Объявляет — const FText Message( LOCTEXT( "DataprepEditor_ConfirmClose", "Imported data was not committed! Closing the editor will discard imported data.\nDo you want to close anyway?" ) );
1554   Если (FMessageDialog::Open(EAppMsgType::YesNo, Message, Title) == EAppReturnType::Yes)
1556     Вызывает ResetBuildWorld()
1557     Возвращает true
1560   Возвращает false
1562 Возвращает !bIgnoreCloseRequest
```

<a id="sym-188657"></a>

## FDataprepEditor::CanBuildWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1565 · function

```
bool FDataprepEditor::CanBuildWorld()
```

AST · строки 1565–1568

```
1567 Возвращает DataprepAssetInterfacePtr->GetProducers()->GetProducersCount() > 0
```

<a id="sym-188658"></a>

## FDataprepEditor::CanExecutePipeline

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1570 · function

```
bool FDataprepEditor::CanExecutePipeline()
```

AST · строки 1570–1573

```
1572 Возвращает bWorldBuilt && DataprepAssetInterfacePtr->GetConsumer() != nullptr
```

<a id="sym-188659"></a>

## FDataprepEditor::CanCommitWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1575 · function

```
bool FDataprepEditor::CanCommitWorld()
```

AST · строки 1575–1579

```
1578 Возвращает bWorldBuilt && DataprepAssetInterfacePtr->GetConsumer() != nullptr
```

<a id="sym-188660"></a>

## FDataprepEditor::GetTransientContentFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1581 · function

```
FString FDataprepEditor::GetTransientContentFolder()
```

AST · строки 1581–1584

```
1583 Возвращает FPaths::Combine( DataprepCorePrivateUtils::GetRootPackagePath(), FString::FromInt( FPlatformProcess::GetCurrentProcessId() ), SessionID )
```

<a id="sym-188661"></a>

## FDataprepEditor::OnCanExecuteNextStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1586 · function

```
bool FDataprepEditor::OnCanExecuteNextStep(UDataprepActionAsset * ActionAsset)
```

AST · строки 1586–1591

```
1589 Вызывает UpdatePreviewPanels(false)
1590 Возвращает true
```

<a id="sym-188662"></a>

## FDataprepEditor::OnActionsContextChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1593 · function

```
void FDataprepEditor::OnActionsContextChanged(const UDataprepActionAsset * ActionAsset,bool bWorldChanged,bool bAssetsChanged,const TArray<TWeakObjectPtr<UObject>> & NewAssets)
```

AST · строки 1593–1599

```
1595 Если (bAssetsChanged)
1597   Записывает в Assets значение NewAssets
```

<a id="sym-188663"></a>

## FDataprepEditor::RefreshColumnsForPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1601 · function

```
void FDataprepEditor::RefreshColumnsForPreviewSystem()
```

AST · строки 1601–1626

```
1603 Если ( PreviewSystem->HasObservedObjects() )
1605   Вызывает SceneOutliner->RemoveColumn( FSceneOutlinerBuiltInColumnTypes::ActorInfo() )
1606   Объявляет — FSceneOutlinerColumnInfo ColumnInfo(ESceneOutlinerColumnVisibility::Visible, 100, FCreateSceneOutlinerColumn::CreateLambda([Preview = PreviewSystem](ISceneOutliner& InSceneOutliner) -> TSharedRef< ISceneOutlinerColumn > { return MakeShared<FDataprepPreviewOutlinerColumn>( InSceneOutliner, Preview ); } ) );
1610   Вызывает SceneOutliner->AddColumn( FDataprepPreviewOutlinerColumn::ColumnID, ColumnInfo )
1612   Вызывает AssetPreviewView->AddColumn( MakeShared<FDataprepPreviewAssetColumn>(PreviewSystem) )
1614 Иначе
1616   Вызывает SceneOutliner->RemoveColumn( FDataprepPreviewOutlinerColumn::ColumnID )
1617   Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
1618   Объявляет — FSceneOutlinerColumnInfo* ActorInfoColumPtr = SceneOutlinerModule.DefaultColumnMap.Find( FSceneOutlinerBuiltInColumnTypes::ActorInfo() );
1619   Если ( ActorInfoColumPtr )
1621     Вызывает SceneOutliner->AddColumn( FSceneOutlinerBuiltInColumnTypes::ActorInfo(), *ActorInfoColumPtr )
1624   Вызывает AssetPreviewView->RemoveColumn( FDataprepPreviewAssetColumn::ColumnID )
```

<a id="sym-188664"></a>

## FDataprepEditor::RefreshColumnsForPreviewSystem::__anon9a5feac71302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1607 · function

```
TSharedRef<ISceneOutlinerColumn> FDataprepEditor::RefreshColumnsForPreviewSystem::__anon9a5feac71302(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 1607–1609

```
1606 Захват лямбды — [Preview = PreviewSystem]
1608 Возвращает MakeShared<FDataprepPreviewOutlinerColumn>( InSceneOutliner, Preview )
```

<a id="sym-188665"></a>

## FDataprepEditor::UpdateDataForPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1628 · function

```
void FDataprepEditor::UpdateDataForPreviewSystem()
```

AST · строки 1628–1641

```
1630 Объявляет — TArray<UObject*> ObjectsForThePreviewSystem;
1631 Вызывает FDataprepCoreUtils::GetActorsFromWorld( PreviewWorld, ObjectsForThePreviewSystem )
1632 Вызывает ObjectsForThePreviewSystem.Reserve( Assets.Num() )
1633 Перебор — for ( TWeakObjectPtr<UObject>& WeakObjectPtr : Assets )
1635   Если ( UObject* Object = WeakObjectPtr.Get() )
1637     Вызывает ObjectsForThePreviewSystem.Add( Object )
1640 Вызывает PreviewSystem->UpdateDataToProcess( MakeArrayView( ObjectsForThePreviewSystem ) )
```

<a id="sym-188666"></a>

## FDataprepEditor::IsPreviewingStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1643 · function

```
bool FDataprepEditor::IsPreviewingStep(const UDataprepParameterizableObject * StepObject) const
```

Возвращает результат PreviewSystem->IsObservingStepObject с аргументами  StepObject . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1643–1646

```
1645 Возвращает PreviewSystem->IsObservingStepObject( StepObject )
```

<a id="sym-188667"></a>

## FDataprepEditor::GetCountOfPreviewedSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1648 · function

```
int32 FDataprepEditor::GetCountOfPreviewedSteps() const
```

Возвращает результат PreviewSystem->GetObservedStepsCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1648–1651

```
1650 Возвращает PreviewSystem->GetObservedStepsCount()
```

<a id="sym-188668"></a>

## FDataprepEditor::OnStepObjectsAboutToBeDeleted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1653 · function

```
void FDataprepEditor::OnStepObjectsAboutToBeDeleted(const TArrayView<UDataprepParameterizableObject * > & StepObjects)
```

AST · строки 1653–1663

```
1655 Перебор — for ( UDataprepParameterizableObject* StepObject : StepObjects )
1657   Если ( IsPreviewingStep( StepObject ) )
1659     Вызывает ClearPreviewedObjects()
1660     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-188669"></a>

## FDataprepEditor::PostUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1665 · function

```
void FDataprepEditor::PostUndo(bool bSuccess)
```

AST · строки 1665–1672

```
1667 Если ( bSuccess )
1669   Вызывает PreviewSystem->EnsureValidityOfTheObservedObjects()
1670   Вызывает RefreshColumnsForPreviewSystem()
```

<a id="sym-188670"></a>

## FDataprepEditor::PostRedo

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1674 · function

```
void FDataprepEditor::PostRedo(bool bSuccess)
```

AST · строки 1674–1681

```
1676 Если ( bSuccess )
1678   Вызывает PreviewSystem->EnsureValidityOfTheObservedObjects()
1679   Вызывает RefreshColumnsForPreviewSystem()
```

<a id="sym-188671"></a>

## FDataprepEditor::SetPreviewedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1683 · function

```
void FDataprepEditor::SetPreviewedObjects(const TArrayView<UDataprepParameterizableObject * > & ObservedObjects)
```

AST · строки 1683–1694

```
1685 Вызывает PreviewSystem->SetObservedObjects( ObservedObjects )
1687 Если ( SDataprepGraphEditor* RawGraphEditor = GraphEditor.Get() )
1690   Вызывает RawGraphEditor->NotifyGraphChanged()
1693 Вызывает RefreshColumnsForPreviewSystem()
```

<a id="sym-188672"></a>

## FDataprepEditor::ClearPreviewedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.cpp, строка 1696 · function

```
void FDataprepEditor::ClearPreviewedObjects()
```

AST · строки 1696–1699

```
1698 Вызывает SetPreviewedObjects( MakeArrayView<UDataprepParameterizableObject*>( nullptr, 0 ) )
```

<a id="sym-188673"></a>

## SDataprepScenePreviewView::OnKeyDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 54 · function

```
FDataprepEditorUtils::FOnKeyDown & SDataprepScenePreviewView::OnKeyDown()
```

Границы Ctags · строки 54–54

```
54 Возвращает OnKeyDownDelegate
```

<a id="sym-188674"></a>

## SDataprepScenePreviewView::OnKeyDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 56 · function

```
FReply SDataprepScenePreviewView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 56–63

```
58 Если ( OnKeyDownDelegate.IsBound() )
60   Возвращает OnKeyDownDelegate.Execute( MyGeometry, InKeyEvent )
62 Возвращает FReply::Unhandled()
```

<a id="sym-188675"></a>

## FDataprepSnapshot::FDataprepSnapshot

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 77 · function

```
FDataprepSnapshot::FDataprepSnapshot()
```

AST · строки 77–77

```
77 Инициализирует — : bIsValid(false)
77 Пустое тело функции.
```

<a id="sym-188676"></a>

## FDataprepEditor::FDataprepEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 85 · prototype

```
FDataprepEditor::FDataprepEditor()
```

[Разбор связанной реализации](symbols-0189.md#sym-188597)

<a id="sym-188677"></a>

## FDataprepEditor::~FDataprepEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 86 · prototype

```
FDataprepEditor::~FDataprepEditor()
```

[Разбор связанной реализации](symbols-0189.md#sym-188598)

<a id="sym-188678"></a>

## FDataprepEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 88 · prototype

```
FDataprepEditor::DECLARE_MULTICAST_DELEGATE(FOnDataprepAssetProducerChanged)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataprepAssetProducerChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-188679"></a>

## FDataprepEditor::OnDataprepAssetProducerChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 90 · function

```
FOnDataprepAssetProducerChanged & FDataprepEditor::OnDataprepAssetProducerChanged()
```

Границы Ctags · строки 90–93

```
92 Возвращает DataprepAssetProducerChangedDelegate
```

<a id="sym-188680"></a>

## FDataprepEditor::DECLARE_MULTICAST_DELEGATE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 95 · prototype

```
FDataprepEditor::DECLARE_MULTICAST_DELEGATE(FOnDataprepAssetConsumerChanged)
```

Явное объявление · строки 95–95

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDataprepAssetConsumerChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-188681"></a>

## FDataprepEditor::OnDataprepAssetConsumerChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 97 · function

```
FOnDataprepAssetConsumerChanged & FDataprepEditor::OnDataprepAssetConsumerChanged()
```

Границы Ctags · строки 97–100

```
99 Возвращает DataprepAssetConsumerChangedDelegate
```

<a id="sym-188682"></a>

## FDataprepEditor::RegisterTabSpawners

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 102 · prototype

```
void FDataprepEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0189.md#sym-188606)

<a id="sym-188683"></a>

## FDataprepEditor::UnregisterTabSpawners

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 103 · prototype

```
void FDataprepEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0189.md#sym-188607)

<a id="sym-188684"></a>

## FDataprepEditor::InitDataprepEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 105 · prototype

```
void FDataprepEditor::InitDataprepEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDataprepAssetInterface * InDataprepAssetInterface)
```

[Разбор связанной реализации](symbols-0189.md#sym-188610)

<a id="sym-188685"></a>

## FDataprepEditor::GetToolkitFName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 108 · prototype

```
FName FDataprepEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188602)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-188686"></a>

## FDataprepEditor::GetBaseToolkitName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 109 · prototype

```
FText FDataprepEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188603)

<a id="sym-188687"></a>

## FDataprepEditor::GetWorldCentricTabPrefix

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 110 · prototype

```
FString FDataprepEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188604)

<a id="sym-188688"></a>

## FDataprepEditor::GetWorldCentricTabColorScale

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 113 · prototype

```
FLinearColor FDataprepEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188605)

Комментарий исходника

```
@return Returns the color and opacity to use for the color that appears behind the tab text for this toolkit's tab in world-centric mode.
```

<a id="sym-188689"></a>

## FDataprepEditor::GetDataprepAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 115 · function

```
UDataprepAssetInterface * FDataprepEditor::GetDataprepAsset() const
```

Возвращает результат DataprepAssetInterfacePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает DataprepAssetInterfacePtr.Get()
```

<a id="sym-188690"></a>

## FDataprepEditor::GetIsContextSensitive

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 121 · function

```
bool & FDataprepEditor::GetIsContextSensitive()
```

Границы Ctags · строки 121–121

```
121 Возвращает bIsActionMenuContextSensitive
```

<a id="sym-188691"></a>

## FDataprepEditor::GetWorldItemsSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 124 · function

```
const TSet<TWeakObjectPtr<UObject>> & FDataprepEditor::GetWorldItemsSelection() const
```

Границы Ctags · строки 124–124

```
124 Возвращает WorldItemsSelection
```

<a id="sym-188692"></a>

## FDataprepEditor::SetWorldObjectsSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 134 · prototype

```
void FDataprepEditor::SetWorldObjectsSelection(TSet<TWeakObjectPtr<UObject>> && NewSelection,EWorldSelectionFrom SelectionFrom=EWorldSelectionFrom::Unknow,bool bSetAsDetailsObject=true)
```

[Разбор связанной реализации](symbols-0189.md#sym-188799)

Комментарий исходника

```
Set the selection of the world items
```

<a id="sym-188693"></a>

## FDataprepEditor::SetPreviewedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 137 · prototype

```
void FDataprepEditor::SetPreviewedObjects(const TArrayView<UDataprepParameterizableObject * > & ObservedObjects)
```

[Разбор связанной реализации](symbols-0189.md#sym-188671)

Комментарий исходника

```
Setup the preview system to observe those steps
```

<a id="sym-188694"></a>

## FDataprepEditor::ClearPreviewedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 140 · prototype

```
void FDataprepEditor::ClearPreviewedObjects()
```

[Разбор связанной реализации](symbols-0189.md#sym-188672)

Комментарий исходника

```
Clear any ongoing preview from the step preview system for this editor
```

<a id="sym-188695"></a>

## FDataprepEditor::IsPreviewingStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 143 · prototype

```
bool FDataprepEditor::IsPreviewingStep(const UDataprepParameterizableObject * StepObject) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188666)

Комментарий исходника

```
Is the preview system observing this step
```

<a id="sym-188696"></a>

## FDataprepEditor::GetCountOfPreviewedSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 146 · prototype

```
int32 FDataprepEditor::GetCountOfPreviewedSteps() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188667)

Комментарий исходника

```
Return the number of steps the preview system is currently previewing
```

<a id="sym-188697"></a>

## FDataprepEditor::SyncSelectionToPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 149 · prototype

```
void FDataprepEditor::SyncSelectionToPreviewSystem()
```

[Разбор связанной реализации](symbols-0189.md#sym-188613)

Комментарий исходника

```
Select all actors and assets that have status Pass from the preview system
```

<a id="sym-188698"></a>

## FDataprepEditor::GetAssetPreviewView

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 152 · function

```
TWeakPtr<AssetPreviewWidget::SAssetsPreviewWidget> FDataprepEditor::GetAssetPreviewView()
```

AST · строки 152–152

```
152 Возвращает AssetPreviewView
```

<a id="sym-188699"></a>

## FDataprepEditor::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 155 · prototype

```
void FDataprepEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0189.md#sym-188614)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-188700"></a>

## FDataprepEditor::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 156 · prototype

```
FString FDataprepEditor::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188615)

<a id="sym-188701"></a>

## FDataprepEditor::GetReferencerPropertyName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 157 · prototype

```
bool FDataprepEditor::GetReferencerPropertyName(UObject * Object,FString & OutPropertyName) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188616)

<a id="sym-188702"></a>

## FDataprepEditor::OnSceneOutlinerSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 159 · prototype

```
void FDataprepEditor::OnSceneOutlinerSelectionChanged(FSceneOutlinerTreeItemPtr ItemPtr,ESelectInfo::Type SelectionMode)
```

[Разбор связанной реализации](symbols-0189.md#sym-188798)

Комментарий исходника

```
Handles change to selection in SceneOutliner
```

<a id="sym-188703"></a>

## FDataprepEditor::GetTransientContentFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 162 · prototype

```
FString FDataprepEditor::GetTransientContentFolder()
```

[Разбор связанной реализации](symbols-0189.md#sym-188660)

Комментарий исходника

```
Returns content folder under which all assets are stored after execution of all producers
```

<a id="sym-188704"></a>

## FDataprepEditor::GetWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 164 · function

```
UWorld * FDataprepEditor::GetWorld()
```

AST · строки 164–167

```
166 Возвращает PreviewWorld
```

<a id="sym-188705"></a>

## FDataprepEditor::BindCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 170 · prototype

```
void FDataprepEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0189.md#sym-188617)

<a id="sym-188706"></a>

## FDataprepEditor::OnSaveScene

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 171 · prototype

```
void FDataprepEditor::OnSaveScene()
```

[Разбор связанной реализации](symbols-0189.md#sym-188618)

<a id="sym-188707"></a>

## FDataprepEditor::OnBuildWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 172 · prototype

```
void FDataprepEditor::OnBuildWorld()
```

[Разбор связанной реализации](symbols-0189.md#sym-188619)

<a id="sym-188708"></a>

## FDataprepEditor::ResetBuildWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 173 · prototype

```
void FDataprepEditor::ResetBuildWorld()
```

[Разбор связанной реализации](symbols-0189.md#sym-188621)

<a id="sym-188709"></a>

## FDataprepEditor::CleanPreviewWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 174 · prototype

```
void FDataprepEditor::CleanPreviewWorld()
```

[Разбор связанной реализации](symbols-0189.md#sym-188622)

<a id="sym-188710"></a>

## FDataprepEditor::OnExecutePipeline

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 175 · prototype

```
void FDataprepEditor::OnExecutePipeline()
```

[Разбор связанной реализации](symbols-0189.md#sym-188623)

<a id="sym-188711"></a>

## FDataprepEditor::OnCommitWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 176 · prototype

```
void FDataprepEditor::OnCommitWorld()
```

[Разбор связанной реализации](symbols-0189.md#sym-188624)

<a id="sym-188712"></a>

## FDataprepEditor::UpdatePreviewPanels

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 179 · prototype

```
void FDataprepEditor::UpdatePreviewPanels(bool bInclude3dViewport=true)
```

[Разбор связанной реализации](symbols-0189.md#sym-188655)

Комментарий исходника

```
Updates asset preview, scene outliner and 3D viewport if applicable
```

<a id="sym-188713"></a>

## FDataprepEditor::CreateTabs

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 181 · prototype

```
void FDataprepEditor::CreateTabs()
```

[Разбор связанной реализации](symbols-0189.md#sym-188628)

<a id="sym-188714"></a>

## FDataprepEditor::RegisterCopyNameAndLabelMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 184 · prototype

```
void FDataprepEditor::RegisterCopyNameAndLabelMenu()
```

[Разбор связанной реализации](symbols-0189.md#sym-188634)

Комментарий исходника

```
Scene outliner context menus
```

<a id="sym-188715"></a>

## FDataprepEditor::RegisterSelectReferencedAssetsMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 185 · prototype

```
void FDataprepEditor::RegisterSelectReferencedAssetsMenu()
```

[Разбор связанной реализации](symbols-0189.md#sym-188639)

<a id="sym-188716"></a>

## FDataprepEditor::RegisterSelectReferencingActorsMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 186 · prototype

```
void FDataprepEditor::RegisterSelectReferencingActorsMenu()
```

[Разбор связанной реализации](symbols-0189.md#sym-188642)

<a id="sym-188717"></a>

## FDataprepEditor::CreateScenePreviewTab

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 188 · prototype

```
void FDataprepEditor::CreateScenePreviewTab()
```

[Разбор связанной реализации](symbols-0189.md#sym-188793)

<a id="sym-188718"></a>

## FDataprepEditor::CreateAssetPreviewTab

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 190 · prototype

```
void FDataprepEditor::CreateAssetPreviewTab()
```

[Разбор связанной реализации](symbols-0189.md#sym-188631)

<a id="sym-188719"></a>

## FDataprepEditor::SpawnTabAssetPreview

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 192 · prototype

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabAssetPreview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0189.md#sym-188630)

<a id="sym-188720"></a>

## FDataprepEditor::SpawnTabScenePreview

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 193 · prototype

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabScenePreview(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0189.md#sym-188629)

<a id="sym-188721"></a>

## FDataprepEditor::SpawnTabPalette

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 194 · prototype

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabPalette(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0189.md#sym-188645)

<a id="sym-188722"></a>

## FDataprepEditor::SpawnTabDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 195 · prototype

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0189.md#sym-188588)

<a id="sym-188723"></a>

## FDataprepEditor::SpawnTabDataprep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 196 · prototype

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabDataprep(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0189.md#sym-188646)

<a id="sym-188724"></a>

## FDataprepEditor::SpawnTabSceneViewport

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 197 · prototype

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabSceneViewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0189.md#sym-188651)

<a id="sym-188725"></a>

## FDataprepEditor::SpawnTabStatistics

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 198 · prototype

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabStatistics(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0189.md#sym-188650)

<a id="sym-188726"></a>

## FDataprepEditor::SpawnTabGraphEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 199 · prototype

```
TSharedRef<SDockTab> FDataprepEditor::SpawnTabGraphEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0189.md#sym-188652)

<a id="sym-188727"></a>

## FDataprepEditor::CreateDataprepLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 201 · prototype

```
TSharedRef<FTabManager::FLayout> FDataprepEditor::CreateDataprepLayout()
```

[Разбор связанной реализации](symbols-0189.md#sym-188653)

<a id="sym-188728"></a>

## FDataprepEditor::CreateDataprepInstanceLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 202 · prototype

```
TSharedRef<FTabManager::FLayout> FDataprepEditor::CreateDataprepInstanceLayout()
```

[Разбор связанной реализации](symbols-0189.md#sym-188654)

<a id="sym-188729"></a>

## FDataprepEditor::TryInvokingDetailsTab

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 204 · prototype

```
void FDataprepEditor::TryInvokingDetailsTab(bool bFlash)
```

[Разбор связанной реализации](symbols-0189.md#sym-188592)

<a id="sym-188730"></a>

## FDataprepEditor::ExtendMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 207 · prototype

```
void FDataprepEditor::ExtendMenu()
```

[Разбор связанной реализации](symbols-0189.md#sym-188625)

Комментарий исходника

```
Extends the toolbar menu to include static mesh editor options
```

<a id="sym-188731"></a>

## FDataprepEditor::ExtendToolBar

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 210 · prototype

```
void FDataprepEditor::ExtendToolBar()
```

[Разбор связанной реализации](symbols-0189.md#sym-188626)

Комментарий исходника

```
Builds the Data Prep Editor toolbar.
```

<a id="sym-188732"></a>

## FDataprepEditor::CreateDetailsViews

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 212 · prototype

```
void FDataprepEditor::CreateDetailsViews()
```

[Разбор связанной реализации](symbols-0189.md#sym-188589)

<a id="sym-188733"></a>

## FDataprepEditor::OnPipelineEditorSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 218 · prototype

```
void FDataprepEditor::OnPipelineEditorSelectionChanged(const TSet<UObject * > & SelectedNodes)
```

[Разбор связанной реализации](symbols-0189.md#sym-188590)

Комментарий исходника

```
Called whenever the selected nodes in the graph editor changes.
```

<a id="sym-188734"></a>

## FDataprepEditor::SetDetailsObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 224 · prototype

```
void FDataprepEditor::SetDetailsObjects(const TSet<UObject * > & Objects,bool bCanEditProperties)
```

[Разбор связанной реализации](symbols-0189.md#sym-188591)

Комментарий исходника

```
Change the objects display by the details panel
@param bCanEditProperties Should the details view let the user modify the objects.
```

<a id="sym-188735"></a>

## FDataprepEditor::CanExecutePipeline

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 226 · prototype

```
bool FDataprepEditor::CanExecutePipeline()
```

[Разбор связанной реализации](symbols-0189.md#sym-188658)

<a id="sym-188736"></a>

## FDataprepEditor::CanBuildWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 227 · prototype

```
bool FDataprepEditor::CanBuildWorld()
```

[Разбор связанной реализации](symbols-0189.md#sym-188657)

<a id="sym-188737"></a>

## FDataprepEditor::CanCommitWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 228 · prototype

```
bool FDataprepEditor::CanCommitWorld()
```

[Разбор связанной реализации](symbols-0189.md#sym-188659)

<a id="sym-188738"></a>

## FDataprepEditor::OnRequestClose

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 230 · prototype

```
bool FDataprepEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0189.md#sym-188656)

<a id="sym-188739"></a>

## FDataprepEditor::TakeSnapshot

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 233 · prototype

```
void FDataprepEditor::TakeSnapshot()
```

[Разбор связанной реализации](symbols-0189.md#sym-188956)

Комментарий исходника

```
Create a snapshot of the world and tracked assets
```

<a id="sym-188740"></a>

## FDataprepEditor::RestoreFromSnapshot

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 236 · prototype

```
void FDataprepEditor::RestoreFromSnapshot(bool bUpdateViewport=false)
```

[Разбор связанной реализации](symbols-0189.md#sym-188961)

Комментарий исходника

```
Recreate preview world from snapshot
```

<a id="sym-188741"></a>

## FDataprepEditor::OnDataprepAssetChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 239 · prototype

```
void FDataprepEditor::OnDataprepAssetChanged(FDataprepAssetChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0189.md#sym-188620)

Комментарий исходника

```
Handles changes in the Dataprep asset
```

<a id="sym-188742"></a>

## FDataprepEditor::CleanUpTemporaryDirectories

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 242 · prototype

```
void FDataprepEditor::CleanUpTemporaryDirectories()
```

[Разбор связанной реализации](symbols-0189.md#sym-188608)

Комментарий исходника

```
Remove all temporary data remaining from previous runs of the Dataprep editor
```

<a id="sym-188743"></a>

## FDataprepEditor::OnCanExecuteNextStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 244 · prototype

```
bool FDataprepEditor::OnCanExecuteNextStep(UDataprepActionAsset * ActionAsset)
```

[Разбор связанной реализации](symbols-0189.md#sym-188661)

<a id="sym-188744"></a>

## FDataprepEditor::OnActionsContextChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 247 · prototype

```
void FDataprepEditor::OnActionsContextChanged(const UDataprepActionAsset * ActionAsset,bool bWorldChanged,bool bAssetsChanged,const TArray<TWeakObjectPtr<UObject>> & NewAssets)
```

[Разбор связанной реализации](symbols-0189.md#sym-188662)

Комментарий исходника

```
Handles change to the content passed to an action
```

<a id="sym-188745"></a>

## FDataprepEditor::RefreshColumnsForPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 250 · prototype

```
void FDataprepEditor::RefreshColumnsForPreviewSystem()
```

[Разбор связанной реализации](symbols-0189.md#sym-188663)

Комментарий исходника

```
Refresh the columns of the scene preview (outliner) and the asset preview
```

<a id="sym-188746"></a>

## FDataprepEditor::UpdateDataForPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 253 · prototype

```
void FDataprepEditor::UpdateDataForPreviewSystem()
```

[Разбор связанной реализации](symbols-0189.md#sym-188665)

Комментарий исходника

```
Update the data used by the preview system
```

<a id="sym-188747"></a>

## FDataprepEditor::OnStepObjectsAboutToBeDeleted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 255 · prototype

```
void FDataprepEditor::OnStepObjectsAboutToBeDeleted(const TArrayView<UDataprepParameterizableObject * > & StepObject)
```

[Разбор связанной реализации](symbols-0189.md#sym-188668)

<a id="sym-188748"></a>

## FDataprepEditor::OnSceneOutlinerContextMenuOpening

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 257 · prototype

```
TSharedPtr<SWidget> FDataprepEditor::OnSceneOutlinerContextMenuOpening()
```

Реализация для этой записи пока не установлена.

<a id="sym-188749"></a>

## FDataprepEditor::PostUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 259 · prototype

```
void FDataprepEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0189.md#sym-188669)

<a id="sym-188750"></a>

## FDataprepEditor::PostRedo

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 260 · prototype

```
void FDataprepEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0189.md#sym-188670)

<a id="sym-188751"></a>

## FDataprepEditor::CreateGraphEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 262 · prototype

```
void FDataprepEditor::CreateGraphEditor()
```

[Разбор связанной реализации](symbols-0189.md#sym-188868)

<a id="sym-188752"></a>

## FDataprepEditor::RefreshStatsTab

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditor.h, строка 264 · prototype

```
void FDataprepEditor::RefreshStatsTab()
```

[Разбор связанной реализации](symbols-0189.md#sym-188647)

<a id="sym-188753"></a>

## FDataprepEditorCommands::RegisterCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorActions.cpp, строка 7 · function

```
void FDataprepEditorCommands::RegisterCommands()
```

AST · строки 7–17

```
10 Вызывает UI_COMMAND(CompileGraph, "Compile", "Compile the Dataprep graph when dirty.", EUserInterfaceActionType::ToggleButton, FInputChord())
13 Вызывает UI_COMMAND(SaveScene, "Save Datasmith Scene", "To be filled.", EUserInterfaceActionType::ToggleButton, FInputChord())
14 Вызывает UI_COMMAND(ShowDatasmithSceneSettings, "Scene Settings", "Edit the scene settings.", EUserInterfaceActionType::ToggleButton, FInputChord())
15 Вызывает UI_COMMAND(ExecutePipeline, "Execute", "Execute the Dataprep graph on the imported data", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(CommitWorld, "Commit", "Copy data from the Dataprep Editor to the project", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-188754"></a>

## FDataprepEditorCommands::FDataprepEditorCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorActions.h, строка 16 · function

```
FDataprepEditorCommands::FDataprepEditorCommands()
```

AST · строки 16–24

```
16 Инициализирует — : TCommands<FDataprepEditorCommands> ( "DataprepEditor", // Context name for fast lookup NSLOCTEXT("Contexts", "DataprepEditor", "Dataprep Editor"), // Localized context name for displaying "EditorViewport", // Parent FDataprepEditorStyle::GetStyleSetName() // Icon Style Set )
23 Пустое тело функции.
```

<a id="sym-188755"></a>

## FDataprepEditorCommands::RegisterCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorActions.h, строка 44 · prototype

```
void FDataprepEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0189.md#sym-188753)

Комментарий исходника

```
Initialize commands
```

<a id="sym-188756"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorLogCategory.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataprepEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-188757"></a>

## FDataprepEditorModule::StartupModule

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorModule.cpp, строка 29 · function

```
void FDataprepEditorModule::StartupModule()
```

AST · строки 29–48

```
31 Вызывает FDataprepEditorStyle::Initialize()
33 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
34 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
37 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked< FPropertyEditorModule >( TEXT("PropertyEditor") );
38 Вызывает PropertyModule.RegisterCustomClassLayout( UDataprepAssetProducers::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic( &FDataprepAssetProducersDetails::MakeDetails ) )
40 Вызывает SDataprepGraphEditor::RegisterFactories()
42 Вызывает SDataprepEditorViewport::LoadDefaultSettings()
44 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FDataprepEditorModule::RegisterMenus))
47 Вызывает FDataprepEditorUtils::RegisterBlueprintCallbacks(this)
```

<a id="sym-188758"></a>

## FDataprepEditorModule::ShutdownModule

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorModule.cpp, строка 50 · function

```
void FDataprepEditorModule::ShutdownModule()
```

AST · строки 50–69

```
52 Вызывает UToolMenus::UnRegisterStartupCallback(this)
53 Вызывает UToolMenus::UnregisterOwner(this)
55 Вызывает FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation(this)
57 Вызывает SDataprepEditorViewport::ReleaseDefaultMaterials()
59 Вызывает SDataprepGraphEditor::UnRegisterFactories()
61 Вызывает MenuExtensibilityManager.Reset()
62 Вызывает ToolBarExtensibilityManager.Reset()
64 Вызывает FDataprepEditorStyle::Shutdown()
67 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked< FPropertyEditorModule >( TEXT("PropertyEditor") );
68 Вызывает PropertyModule.UnregisterCustomClassLayout( TEXT("DataprepAssetProducers") )
```

<a id="sym-188759"></a>

## FDataprepEditorModule::RegisterMenus

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorModule.cpp, строка 71 · function

```
void FDataprepEditorModule::RegisterMenus()
```

AST · строки 71–83

```
74 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
76 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu("DataprepEditor.AssetContextMenu");
77 Вызывает Menu->AddSection("AssetActions", LOCTEXT("AssetActionsMenuHeading", "Asset Actions"))
80 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu("DataprepEditor.SceneOutlinerContextMenu");
81 Вызывает Menu->AddSection("SceneOutlinerActions", LOCTEXT("SceneOutlinerMenuHeading", "Scene Outliner"))
```

<a id="sym-188760"></a>

## FDataprepEditorModule::GetMenuExtensibilityManager

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorModule.cpp, строка 86 · function

```
TSharedPtr<FExtensibilityManager> FDataprepEditorModule::GetMenuExtensibilityManager()
```

AST · строки 86–86

```
86 Возвращает MenuExtensibilityManager
```

<a id="sym-188761"></a>

## FDataprepEditorModule::GetToolBarExtensibilityManager

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorModule.cpp, строка 87 · function

```
TSharedPtr<FExtensibilityManager> FDataprepEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 87–87

```
87 Возвращает ToolBarExtensibilityManager
```

<a id="sym-188762"></a>

## FDataprepEditorModule::CreateDataprepProducersWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorModule.cpp, строка 89 · function

```
TSharedRef<SWidget> FDataprepEditorModule::CreateDataprepProducersWidget(UDataprepAssetProducers * AssetProducers)
```

AST · строки 89–92

```
91 Возвращает AssetProducers ? SNew(SDataprepProducersWidget, AssetProducers) : SNullWidget::NullWidget
```

<a id="sym-188763"></a>

## FDataprepEditorModule::CreateDataprepDetailsView

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorModule.cpp, строка 94 · function

```
TSharedRef<SWidget> FDataprepEditorModule::CreateDataprepDetailsView(UObject * ObjectToDetail)
```

AST · строки 94–102

```
96 Если (ObjectToDetail)
98   Возвращает SNew(SDataprepDetailsView).Object( ObjectToDetail )
101 Возвращает SNullWidget::NullWidget
```

<a id="sym-188764"></a>

## DataprepEditorSceneOutlinerUtils::FGetSelectionFromSceneOutliner::TryAdd

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 31 · function

```
void DataprepEditorSceneOutlinerUtils::FGetSelectionFromSceneOutliner::TryAdd(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 31–41

```
33 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
35   Вызывает Selection.Add(ActorItem->Actor)
37 Иначе
37   Если (const FComponentTreeItem* ComponentItem = Item.CastTo<FComponentTreeItem>())
39     Вызывает Selection.Add(ComponentItem->Component)
```

<a id="sym-188765"></a>

## DataprepEditorSceneOutlinerUtils::SetVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 44 · function

```
void DataprepEditorSceneOutlinerUtils::SetVisibility(ISceneOutlinerTreeItem & Item,bool bIsVisible,TWeakPtr<SDataprepEditorViewport> Viewport)
```

AST · строки 44–81

```
46 Если (FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
48   Объявляет — AActor* Actor = ActorItem->Actor.Get();
49   Если (Actor)
54     Вызывает SaveToTransactionBuffer(Actor, false)
55     Вызывает Actor->SetIsTemporarilyHiddenInEditor(!bIsVisible)
57     Вызывает Viewport.Pin()->SetActorVisibility(Actor, bIsVisible)
60     Перебор — for (auto& ChildPtr : ActorItem->GetChildren())
62       Объявляет — auto Child = ChildPtr.Pin();
63       Если (Child.IsValid())
65         Вызывает SetVisibility(*Child, bIsVisible, Viewport)
70 Иначе
70   Если (Item.IsA<FWorldTreeItem>() || Item.IsA<FFolderTreeItem>())
72     Перебор — for (auto& ChildPtr : Item.GetChildren())
74       Объявляет — auto Child = ChildPtr.Pin();
75       Если (Child.IsValid())
77         Вызывает SetVisibility(*Child, bIsVisible, Viewport)
```

<a id="sym-188766"></a>

## DataprepEditorSceneOutlinerUtils::FVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 87 · prototype

```
DataprepEditorSceneOutlinerUtils::FVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE(FVisibilityDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-188767"></a>

## DataprepEditorSceneOutlinerUtils::FVisibilityDragDropOp::GetDefaultDecorator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 96 · function

```
TSharedPtr<SWidget> DataprepEditorSceneOutlinerUtils::FVisibilityDragDropOp::GetDefaultDecorator() const
```

AST · строки 96–99

```
98 Возвращает SNullWidget::NullWidget
```

<a id="sym-188768"></a>

## DataprepEditorSceneOutlinerUtils::FVisibilityDragDropOp::New

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 102 · function

```
TSharedRef<FVisibilityDragDropOp> DataprepEditorSceneOutlinerUtils::FVisibilityDragDropOp::New(const bool _bHidden,TUniquePtr<FScopedTransaction> & ScopedTransaction)
```

AST · строки 102–111

```
104 Объявляет — TSharedRef<FVisibilityDragDropOp> Operation = MakeShareable(new FVisibilityDragDropOp);
106 Записывает в Operation->bHidden значение _bHidden
107 Записывает в Operation->UndoTransaction значение MoveTemp(ScopedTransaction)
109 Вызывает Operation->Construct()
110 Возвращает Operation
```

<a id="sym-188769"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::FPreviewSceneOutlinerGutter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 117 · function

```
DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::FPreviewSceneOutlinerGutter(ISceneOutliner & Outliner,TWeakPtr<SDataprepEditorViewport> InViewport)
```

AST · строки 117–121

```
119 Записывает в WeakSceneViewport значение InViewport
120 Записывает в WeakOutliner значение StaticCastSharedRef<ISceneOutliner>(Outliner.AsShared())
```

<a id="sym-188770"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::~FPreviewSceneOutlinerGutter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 123 · function

```
DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::~FPreviewSceneOutlinerGutter()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-188771"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::GetID

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 125 · function

```
FName DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::GetID()
```

Возвращает результат FName с аргументами "PreviewGutter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает FName("PreviewGutter")
```

<a id="sym-188772"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 127 · function

```
void DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::Tick(double InCurrentTime,float InDeltaTime)
```

Передаёт управление VisibilityCache.VisibilityInfo.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает VisibilityCache.VisibilityInfo.Empty()
```

<a id="sym-188773"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::GetColumnID

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 132 · function

```
FName DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает GetID()
```

<a id="sym-188774"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::ConstructHeaderRowColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 134 · function

```
SHeaderRow::FColumn::FArguments DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::ConstructHeaderRowColumn()
```

AST · строки 134–141

```
136 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(16.f) [ SNew(SSpacer) ]
```

<a id="sym-188775"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::ConstructRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 143 · prototype

```
const TSharedRef<SWidget> DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0189.md#sym-188792)

<a id="sym-188776"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::SortItems

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 145 · function

```
void DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-188777"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::IsItemVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 148 · function

```
bool DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::IsItemVisible(const ISceneOutlinerTreeItem & Item)
```

Возвращает результат VisibilityCache.GetVisibility с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает VisibilityCache.GetVisibility(Item)
```

<a id="sym-188778"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::GetViewport

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 150 · function

```
TWeakPtr<SDataprepEditorViewport> DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::GetViewport() const
```

AST · строки 150–153

```
152 Возвращает WeakSceneViewport
```

<a id="sym-188779"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 169 · function

```
DataprepEditorSceneOutlinerUtils::SVisibilityWidget::SLATE_BEGIN_ARGS(SVisibilityWidget)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-188780"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 170 · function

```
DataprepEditorSceneOutlinerUtils::SVisibilityWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 170–183

```
175 Записывает в WeakTreeItem значение InWeakTreeItem
176 Записывает в WeakOutliner значение InWeakOutliner
177 Записывает в WeakColumn значение InWeakColumn
179 Вызывает SImage::Construct( SImage::FArguments() .Image(this, &SVisibilityWidget::GetBrush) )
```

<a id="sym-188781"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnDragDetected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 188 · function

```
FReply DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 188–198

```
190 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
192   Возвращает FReply::Handled().BeginDragDrop(FVisibilityDragDropOp::New(!IsVisible(), UndoTransaction))
194 Иначе
196   Возвращает FReply::Unhandled()
```

<a id="sym-188782"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 201 · function

```
void DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 201–208

```
203 Объявляет — auto VisibilityOp = DragDropEvent.GetOperationAs<FVisibilityDragDropOp>();
204 Если (VisibilityOp.IsValid())
206   Вызывает SetIsVisible(!VisibilityOp->bHidden)
```

<a id="sym-188783"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::HandleClick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 210 · function

```
FReply DataprepEditorSceneOutlinerUtils::SVisibilityWidget::HandleClick()
```

AST · строки 210–249

```
212 Объявляет — auto Outliner = WeakOutliner.Pin();
213 Объявляет — auto TreeItem = WeakTreeItem.Pin();
214 Объявляет — auto Column = WeakColumn.Pin();
216 Если (!Outliner.IsValid() || !TreeItem.IsValid() || !Column.IsValid())
218   Возвращает FReply::Unhandled()
222 Вызывает UndoTransaction.Reset(new FScopedTransaction(LOCTEXT("SetActorVisibility", "Set Actor Visibility")))
224 Объявляет — const auto& Tree = Outliner->GetTree();
226 Объявляет — const bool bVisible = !IsVisible();
229 Если (Tree.IsItemSelected(TreeItem.ToSharedRef()))
231   Объявляет — auto Viewport = WeakColumn.Pin()->GetViewport();
233   Перебор — for (auto& SelectedItem : Tree.GetSelectedItems())
235     Если (IsVisible(SelectedItem, Column) != bVisible)
237       Вызывает DataprepEditorSceneOutlinerUtils::SetVisibility(*SelectedItem, bVisible, Viewport)
241   Вызывает GEditor->RedrawAllViewports()
243 Иначе
245   Вызывает SetIsVisible(bVisible)
248 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-188784"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnMouseButtonDoubleClick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 251 · function

```
FReply DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает HandleClick()
```

<a id="sym-188785"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnMouseButtonDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 257 · function

```
FReply DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 257–265

```
259 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
261   Возвращает FReply::Unhandled()
264 Возвращает HandleClick()
```

<a id="sym-188786"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 268 · function

```
FReply DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 268–277

```
270 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
272   Вызывает UndoTransaction.Reset()
273   Возвращает FReply::Handled()
276 Возвращает FReply::Unhandled()
```

<a id="sym-188787"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnMouseCaptureLost

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 280 · function

```
void DataprepEditorSceneOutlinerUtils::SVisibilityWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает UndoTransaction.Reset()
```

<a id="sym-188788"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::GetBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 286 · function

```
const FSlateBrush * DataprepEditorSceneOutlinerUtils::SVisibilityWidget::GetBrush() const
```

AST · строки 286–302

```
288 Если (IsVisible())
290   Объявляет — static const FName NAME_VisibleHoveredBrush = TEXT("Level.VisibleHighlightIcon16x");
291   Объявляет — static const FName NAME_VisibleNotHoveredBrush = TEXT("Level.VisibleIcon16x");
292   Возвращает IsHovered() ? FAppStyle::GetBrush(NAME_VisibleHoveredBrush) : FAppStyle::GetBrush(NAME_VisibleNotHoveredBrush)
295 Иначе
297   Объявляет — static const FName NAME_NotVisibleHoveredBrush = TEXT("Level.NotVisibleHighlightIcon16x");
298   Объявляет — static const FName NAME_NotVisibleNotHoveredBrush = TEXT("Level.NotVisibleIcon16x");
299   Возвращает IsHovered() ? FAppStyle::GetBrush(NAME_NotVisibleHoveredBrush) : FAppStyle::GetBrush(NAME_NotVisibleNotHoveredBrush)
```

<a id="sym-188789"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::IsVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 305 · function

```
bool DataprepEditorSceneOutlinerUtils::SVisibilityWidget::IsVisible(const FSceneOutlinerTreeItemPtr & Item,const TSharedPtr<FPreviewSceneOutlinerGutter> & Column)
```

AST · строки 305–308

```
307 Возвращает Column.IsValid() && Item.IsValid() ? Column->IsItemVisible(*Item) : false
```

<a id="sym-188790"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::IsVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 311 · function

```
bool DataprepEditorSceneOutlinerUtils::SVisibilityWidget::IsVisible() const
```

AST · строки 311–314

```
313 Возвращает IsVisible(WeakTreeItem.Pin(), WeakColumn.Pin())
```

<a id="sym-188791"></a>

## DataprepEditorSceneOutlinerUtils::SVisibilityWidget::SetIsVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 317 · function

```
void DataprepEditorSceneOutlinerUtils::SVisibilityWidget::SetIsVisible(const bool bVisible)
```

AST · строки 317–330

```
319 Объявляет — TSharedPtr<ISceneOutlinerTreeItem> TreeItem = WeakTreeItem.Pin();
320 Объявляет — TSharedPtr<ISceneOutliner> Outliner = WeakOutliner.Pin();
322 Если (TreeItem.IsValid() && Outliner.IsValid() && IsVisible() != bVisible)
324   Вызывает DataprepEditorSceneOutlinerUtils::SetVisibility(*TreeItem, bVisible, WeakColumn.Pin()->GetViewport())
326   Вызывает Outliner->Refresh()
328   Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-188792"></a>

## DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::ConstructRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 345 · function

```
const TSharedRef<SWidget> DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 345–354

```
347 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SVisibilityWidget, SharedThis(this), WeakOutliner, TreeItem) ]
```

<a id="sym-188793"></a>

## FDataprepEditor::CreateScenePreviewTab

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 359 · function

```
void FDataprepEditor::CreateScenePreviewTab()
```

AST · строки 359–409

```
361 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
363 Объявляет — FCreateSceneOutlinerMode ModeFactory = FCreateSceneOutlinerMode::CreateLambda([SpecifiedWorld = TWeakObjectPtr<UWorld>(PreviewWorld), DataprepEditor = StaticCastSharedRef<FDataprepEditor>(AsShared())](SSceneOutliner* Outliner) { return new FDataprepEditorOutlinerMode(Outliner, DataprepEditor, SpecifiedWorld); });
368 Объявляет — FSceneOutlinerInitializationOptions SceneOutlinerOptions;
369 Записывает в SceneOutlinerOptions.ModeFactory значение ModeFactory
371 Записывает в SceneOutliner значение SceneOutlinerModule.CreateSceneOutliner(SceneOutlinerOptions)
375 Объявляет — auto CreateColumn = [this](ISceneOutliner& Outliner) { return TSharedRef< ISceneOutlinerColumn >(MakeShareable(new DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter(Outliner, SceneViewportView.ToSharedRef()))); };
380 Объявляет — FSceneOutlinerColumnInfo ColumnInfo;
381 Записывает в ColumnInfo.Visibility значение ESceneOutlinerColumnVisibility::Visible
382 Записывает в ColumnInfo.PriorityIndex значение 0
383 Вызывает ColumnInfo.Factory.BindLambda([&](ISceneOutliner& Outliner) { return TSharedRef< ISceneOutlinerColumn >(MakeShareable(new DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter(Outliner, SceneViewportView.ToSharedRef()))); })
388 Вызывает SceneOutliner->AddColumn(DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter::GetID(), ColumnInfo)
391 Объявляет — const FSharedSceneOutlinerData& SharedData = SceneOutliner->GetSharedData();
392 Перебор — for (auto& DefaultColumn : SceneOutlinerModule.DefaultColumnMap)
394   Вызывает SceneOutliner->AddColumn(DefaultColumn.Key, DefaultColumn.Value)
397 Операция — SAssignNew(ScenePreviewView, SDataprepScenePreviewView) .Padding(2.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SceneOutliner.ToSharedRef() ] ]
```

<a id="sym-188794"></a>

## FDataprepEditor::CreateScenePreviewTab::__anonb1cb53f90102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 364 · function

```
FDataprepEditor::CreateScenePreviewTab::__anonb1cb53f90102(SSceneOutliner* Outliner)
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [SpecifiedWorld = TWeakObjectPtr<UWorld>(PreviewWorld), DataprepEditor = StaticCastSharedRef<FDataprepEditor>(AsShared())]
365 Возвращает new FDataprepEditorOutlinerMode(Outliner, DataprepEditor, SpecifiedWorld)
```

<a id="sym-188795"></a>

## FDataprepEditor::CreateScenePreviewTab::__anonb1cb53f90202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 376 · function

```
FDataprepEditor::CreateScenePreviewTab::__anonb1cb53f90202(ISceneOutliner& Outliner)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [this]
377 Возвращает TSharedRef< ISceneOutlinerColumn >(MakeShareable(new DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter(Outliner, SceneViewportView.ToSharedRef())))
```

<a id="sym-188796"></a>

## FDataprepEditor::CreateScenePreviewTab::__anonb1cb53f90302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 384 · function

```
FDataprepEditor::CreateScenePreviewTab::__anonb1cb53f90302(ISceneOutliner& Outliner)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — [&]
385 Возвращает TSharedRef< ISceneOutlinerColumn >(MakeShareable(new DataprepEditorSceneOutlinerUtils::FPreviewSceneOutlinerGutter(Outliner, SceneViewportView.ToSharedRef())))
```

<a id="sym-188797"></a>

## FDataprepEditorOutlinerMode::CreateContextMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 411 · function

```
TSharedPtr<SWidget> FDataprepEditorOutlinerMode::CreateContextMenu()
```

AST · строки 411–446

```
413 Объявляет — DataprepEditorSceneOutlinerUtils::FGetSelectionFromSceneOutliner Selector;
415 Перебор — for (FSceneOutlinerTreeItemPtr Item : SceneOutliner->GetTree().GetSelectedItems())
417   Вызывает Selector.TryAdd(*Item)
420 Объявляет — TSet<UObject*> SelectedActors;
422 Перебор — for (TWeakObjectPtr<UObject> ObjectPtr : Selector.Selection)
424   Если (AActor* Actor = Cast<AActor>(ObjectPtr.Get()))
426     Вызывает SelectedActors.Add(Actor)
430 Объявляет — TSharedPtr<FDataprepEditor> DataprepEditor = DataprepEditorPtr.Pin();
432 Если (!DataprepEditor.IsValid() || SelectedActors.Num() == 0)
434   Возвращает TSharedPtr<SWidget>()
439 Объявляет — UDataprepEditorContextMenuContext* ContextObject = NewObject<UDataprepEditorContextMenuContext>();
440 Записывает в ContextObject->SelectedObjects значение SelectedActors.Array()
441 Записывает в ContextObject->DataprepAsset значение DataprepEditor->GetDataprepAsset()
443 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
444 Объявляет — FToolMenuContext MenuContext( nullptr, nullptr, ContextObject );
445 Возвращает ToolMenus->GenerateWidget( "DataprepEditor.SceneOutlinerContextMenu", MenuContext )
```

<a id="sym-188798"></a>

## FDataprepEditor::OnSceneOutlinerSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 448 · function

```
void FDataprepEditor::OnSceneOutlinerSelectionChanged(FSceneOutlinerTreeItemPtr ItemPtr,ESelectInfo::Type SelectionMode)
```

AST · строки 448–458

```
450 Объявляет — DataprepEditorSceneOutlinerUtils::FGetSelectionFromSceneOutliner Selector;
452 Перебор — for (FSceneOutlinerTreeItemPtr Item : SceneOutliner->GetTree().GetSelectedItems())
454   Вызывает Selector.TryAdd(*Item)
457 Вызывает SetWorldObjectsSelection(MoveTemp(Selector.Selection), EWorldSelectionFrom::SceneOutliner)
```

<a id="sym-188799"></a>

## FDataprepEditor::SetWorldObjectsSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutliner.cpp, строка 460 · function

```
void FDataprepEditor::SetWorldObjectsSelection(TSet<TWeakObjectPtr<UObject>> && NewSelection,EWorldSelectionFrom SelectionFrom,bool bSetAsDetailsObject)
```

AST · строки 460–498

```
462 Вызывает WorldItemsSelection.Empty(NewSelection.Num())
463 Вызывает WorldItemsSelection.Append(MoveTemp(NewSelection))
465 Если (SelectionFrom != EWorldSelectionFrom::SceneOutliner)
467   Объявляет — DataprepEditorSceneOutlinerUtils::FSynchroniseSelectionToSceneOutliner Selector(StaticCastSharedRef<FDataprepEditor>(AsShared()));
468   Вызывает SceneOutliner->SetSelection(Selector)
471 Если (SelectionFrom != EWorldSelectionFrom::Viewport)
473   Объявляет — TArray<AActor*> Actors;
474   Вызывает Actors.Reserve(WorldItemsSelection.Num())
476   Перебор — for (TWeakObjectPtr<UObject> ObjectPtr : WorldItemsSelection)
478     Если (AActor* Actor = Cast<AActor>(ObjectPtr.Get()))
480       Вызывает Actors.Add(Actor)
484   Вызывает SceneViewportView->SelectActors(Actors)
487 Если ( bSetAsDetailsObject )
489   Объявляет — TSet<UObject*> Objects;
490   Вызывает Objects.Reserve(WorldItemsSelection.Num())
491   Перебор — for (const TWeakObjectPtr<UObject>& ObjectPtr : WorldItemsSelection)
493     Вызывает Objects.Add(ObjectPtr.Get())
496   Вызывает SetDetailsObjects(Objects, false)
```

<a id="sym-188800"></a>

## DataprepEditorSceneOutlinerUtils::FSynchroniseSelectionToSceneOutliner::FSynchroniseSelectionToSceneOutliner

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutlinerMode.h, строка 19 · function

```
DataprepEditorSceneOutlinerUtils::FSynchroniseSelectionToSceneOutliner::FSynchroniseSelectionToSceneOutliner(TWeakPtr<FDataprepEditor> InDataprepEditor)
```

AST · строки 19–22

```
20 Инициализирует — : DataprepEditorPtr(InDataprepEditor)
21 Пустое тело функции.
```

<a id="sym-188801"></a>

## DataprepEditorSceneOutlinerUtils::FSynchroniseSelectionToSceneOutliner::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutlinerMode.h, строка 24 · function

```
bool DataprepEditorSceneOutlinerUtils::FSynchroniseSelectionToSceneOutliner::operator ()(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 24–42

```
26 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
28   Если (const FDataprepEditor* DataprepEditor = DataprepEditorPtr.Pin().Get())
30     Возвращает DataprepEditor->GetWorldItemsSelection().Contains(ActorItem->Actor)
33 Иначе
33   Если (const FComponentTreeItem* ComponentItem = Item.CastTo<FComponentTreeItem>())
35     Если (const FDataprepEditor* DataprepEditor = DataprepEditorPtr.Pin().Get())
37       Возвращает DataprepEditor->GetWorldItemsSelection().Contains(ComponentItem->Component)
41 Возвращает false
```

<a id="sym-188802"></a>

## FDataprepEditorOutlinerMode::FDataprepEditorOutlinerMode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutlinerMode.h, строка 51 · function

```
FDataprepEditorOutlinerMode::FDataprepEditorOutlinerMode(SSceneOutliner * InSceneOutliner,TWeakPtr<FDataprepEditor> InDataprepEditor,TWeakObjectPtr<UWorld> InSpecifiedWorldToDisplay=nullptr)
```

AST · строки 51–56

```
52 Инициализирует — : FActorMode(FActorModeParams(InSceneOutliner, InSpecifiedWorldToDisplay, true, true)) , DataprepEditorPtr(InDataprepEditor)
55 Вызывает FCoreDelegates::OnActorLabelChanged.AddRaw(this, &FDataprepEditorOutlinerMode::OnActorLabelChanged)
```

<a id="sym-188803"></a>

## FDataprepEditorOutlinerMode::~FDataprepEditorOutlinerMode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutlinerMode.h, строка 58 · function

```
FDataprepEditorOutlinerMode::~FDataprepEditorOutlinerMode()
```

Передаёт управление FCoreDelegates::OnActorLabelChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает FCoreDelegates::OnActorLabelChanged.RemoveAll(this)
```

<a id="sym-188804"></a>

## FDataprepEditorOutlinerMode::CanRenameItem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutlinerMode.h, строка 63 · function

```
bool FDataprepEditorOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-188805"></a>

## FDataprepEditorOutlinerMode::GetSelectionMode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutlinerMode.h, строка 64 · function

```
ESelectionMode::Type FDataprepEditorOutlinerMode::GetSelectionMode() const
```

AST · строки 64–64

```
64 Возвращает ESelectionMode::Multi
```

<a id="sym-188806"></a>

## FDataprepEditorOutlinerMode::OnItemSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutlinerMode.h, строка 66 · function

```
void FDataprepEditorOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 66–73

```
68 Объявляет — auto DataprepEditor = DataprepEditorPtr.Pin();
69 Если (DataprepEditor)
71   Вызывает DataprepEditor->OnSceneOutlinerSelectionChanged(Item, SelectionType)
```

<a id="sym-188807"></a>

## FDataprepEditorOutlinerMode::CreateContextMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutlinerMode.h, строка 75 · prototype

```
TSharedPtr<SWidget> FDataprepEditorOutlinerMode::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0189.md#sym-188797)

<a id="sym-188808"></a>

## FDataprepEditorOutlinerMode::OnActorLabelChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorOutlinerMode.h, строка 78 · function

```
void FDataprepEditorOutlinerMode::OnActorLabelChanged(AActor * InChangedActor)
```

AST · строки 78–103

```
80 Если (!ensure(InChangedActor))
82   Завершает вызов без значения
85 Если (!DataprepEditorPtr.IsValid())
87   Завершает вызов без значения
90 Если (InChangedActor->GetWorld() != DataprepEditorPtr.Pin()->GetWorld())
92   Завершает вызов без значения
95 Если (SceneOutliner && IsActorDisplayable(InChangedActor))
98   Если (FSceneOutlinerTreeItemPtr Item = CreateItemFor<FActorTreeItem>(InChangedActor, true))
100     Вызывает SceneOutliner->OnItemLabelChanged(Item)
```

<a id="sym-188809"></a>

## FDataprepEditorStyle::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.cpp, строка 20 · function

```
void FDataprepEditorStyle::Initialize()
```

AST · строки 20–187

```
22 Если (StyleSet.IsValid())
24   Завершает вызов без значения
27 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
29 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
30 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
32 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
33 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
34 Объявляет — const FVector2D Icon22x22(22.0f, 22.0f);
35 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
36 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
37 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
39 Вызывает StyleSet->Set("DataprepEditor.Producer", new IMAGE_PLUGIN_BRUSH("Icons/Producer24", Icon20x20))
40 Вызывает StyleSet->Set("DataprepEditor.Producer.Selected", new IMAGE_PLUGIN_BRUSH("Icons/Producer24", Icon20x20))
42 Вызывает StyleSet->Set("DataprepEditor.SaveScene", new IMAGE_PLUGIN_BRUSH("Icons/SaveScene", Icon40x40))
43 Вызывает StyleSet->Set("DataprepEditor.SaveScene.Small", new IMAGE_PLUGIN_BRUSH("Icons/SaveScene", Icon20x20))
44 Вызывает StyleSet->Set("DataprepEditor.SaveScene.Selected", new IMAGE_PLUGIN_BRUSH("Icons/SaveScene", Icon40x40))
45 Вызывает StyleSet->Set("DataprepEditor.SaveScene.Selected.Small", new IMAGE_PLUGIN_BRUSH("Icons/SaveScene", Icon20x20))
47 Вызывает StyleSet->Set("DataprepEditor.ShowDataprepSettings", new IMAGE_PLUGIN_BRUSH("Icons/IconOptions", Icon40x40))
48 Вызывает StyleSet->Set("DataprepEditor.ShowDatasmithSceneSettings", new IMAGE_PLUGIN_BRUSH("Icons/IconOptions", Icon40x40))
50 Вызывает StyleSet->Set("DataprepEditor.CommitWorld", new IMAGE_PLUGIN_BRUSH("Icons/CommitWorld", Icon40x40))
51 Вызывает StyleSet->Set("DataprepEditor.CommitWorld.Small", new IMAGE_PLUGIN_BRUSH("Icons/CommitWorld", Icon20x20))
52 Вызывает StyleSet->Set("DataprepEditor.CommitWorld.Selected", new IMAGE_PLUGIN_BRUSH("Icons/CommitWorld", Icon40x40))
53 Вызывает StyleSet->Set("DataprepEditor.CommitWorld.Selected.Small", new IMAGE_PLUGIN_BRUSH("Icons/CommitWorld", Icon20x20))
55 Вызывает StyleSet->Set("DataprepEditor.ExecutePipeline", new IMAGE_PLUGIN_BRUSH("Icons/ExecutePipeline", Icon40x40))
56 Вызывает StyleSet->Set("DataprepEditor.ExecutePipeline.Small", new IMAGE_PLUGIN_BRUSH("Icons/ExecutePipeline", Icon20x20))
57 Вызывает StyleSet->Set("DataprepEditor.ExecutePipeline.Selected", new IMAGE_PLUGIN_BRUSH("Icons/ExecutePipeline", Icon40x40))
58 Вызывает StyleSet->Set("DataprepEditor.ExecutePipeline.Selected.Small", new IMAGE_PLUGIN_BRUSH("Icons/ExecutePipeline", Icon20x20))
60 Вызывает StyleSet->Set("DataprepEditor.Pipeline.GroupActions", new IMAGE_PLUGIN_BRUSH("Icons/GroupActions", Icon16x16))
61 Вызывает StyleSet->Set("DataprepEditor.Pipeline.UngroupActions", new IMAGE_PLUGIN_BRUSH("Icons/UngroupActions", Icon16x16))
62 Вызывает StyleSet->Set("DataprepEditor.Pipeline.EnableActions", new IMAGE_PLUGIN_BRUSH("Icons/EnableActions", Icon16x16))
63 Вызывает StyleSet->Set("DataprepEditor.Pipeline.DisableActions", new IMAGE_PLUGIN_BRUSH("Icons/DisableActions", Icon16x16))
64 Вызывает StyleSet->Set("DataprepEditor.Pipeline.EnableActionGroup", new IMAGE_PLUGIN_BRUSH("Icons/EnableActionGroup", Icon16x16))
65 Вызывает StyleSet->Set("DataprepEditor.Pipeline.DisableActionGroup", new IMAGE_PLUGIN_BRUSH("Icons/DisableActionGroup", Icon16x16))
66 Вызывает StyleSet->Set("DataprepEditor.Pipeline.PreviewFilter", new IMAGE_PLUGIN_BRUSH("Icons/PreviewFilter", Icon16x16))
67 Вызывает StyleSet->Set("DataprepEditor.Pipeline.InversePreviewFilter", new IMAGE_PLUGIN_BRUSH("Icons/InversePreviewFilter", Icon16x16))
68 Вызывает StyleSet->Set("DataprepEditor.Pipeline.ClearPreviewFilter", new IMAGE_PLUGIN_BRUSH("Icons/ClearPreviewFilter", Icon16x16))
70 Вызывает StyleSet->Set("DataprepEditor.TrackNode.Slot", new IMAGE_PLUGIN_BRUSH("CircleBox", Icon22x22))
72 Вызывает StyleSet->Set("DataprepEditor.Node.Body", new BOX_PLUGIN_BRUSH("Node_Body", FMargin(16.f/64.f, 25.f/64.f, 16.f/64.f, 16.f/64.f)))
74 Вызывает StyleSet->Set( "DataprepEditor.SectionFont", DEFAULT_FONT( "Bold", 10 ) )
78 Вызывает StyleSet->Set("Dataprep.Background.Black", FLinearColor(FColor(26, 26, 26)) )
79 Вызывает StyleSet->Set("Dataprep.TextSeparator.Color", FLinearColor(FColor(120, 120, 120, 255)) )
80 Вызывает StyleSet->Set("Dataprep.TextSeparatorActionNode.Color", FLinearColor(FColor(100, 100, 100, 255)) )
82 Вызывает StyleSet->Set("DataprepEditor.SoftwareCursor_Grab", new IMAGE_PLUGIN_BRUSH("Icons/cursor_grab", Icon20x20))
83 Вызывает StyleSet->Set("DataprepEditor.SoftwareCursor_Hand", new IMAGE_PLUGIN_BRUSH("Icons/cursor_hand", Icon20x20))
85 Вызывает StyleSet->Set("DataprepAction.Outter.Regular.Padding", FMargin(1.f, 2.f, 4.f, 2.f))
86 Вызывает StyleSet->Set("DataprepAction.Outter.Selected.Padding", FMargin(0.f))
87 Вызывает StyleSet->Set("DataprepAction.Body.Padding", FMargin(6.f, 2.f, 2.f, 2.f))
88 Вызывает StyleSet->Set("DataprepAction.Steps.Padding", FMargin(11.f, 2.f, 6.f, 2.f))
89 Вызывает StyleSet->Set("DataprepAction.DragAndDrop", FLinearColor(FColor(212, 212, 59)) )
91 Вызывает StyleSet->Set("DataprepAction.Group.OutlineColor", FLinearColor(FColor(0, 102, 255)))
93 Вызывает StyleSet->Set("DataprepAction.OutlineColor", FLinearColor(FColor(10, 177, 51)))
94 Вызывает StyleSet->Set("DataprepAction.BackgroundColor", FLinearColor(FColor(61, 61, 61)))
97 Объявляет — FTextBlockStyle TilteTextStyle = FAppStyle::GetWidgetStyle< FTextBlockStyle >("NormalText");
98 Вызывает TilteTextStyle.SetFont(FCoreStyle::GetDefaultFontStyle("Bold", 11))
99 Вызывает StyleSet->Set("DataprepAction.TitleTextStyle", TilteTextStyle)
101 Объявляет — FEditableTextBoxStyle TitleEditableText = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("LegacyViewportMenu").EditableTextStyle;
102 Вызывает TitleEditableText.SetFont(FCoreStyle::GetDefaultFontStyle("Bold", 11))
104 Вызывает StyleSet->Set( "DataprepAction.TitleInlineEditableText", FInlineEditableTextBlockStyle() .SetTextStyle(TilteTextStyle) .SetEditableTextBoxStyle(TitleEditableText) )
110 Вызывает StyleSet->Set("DataprepAction.EmptyStep.Background.Hovered", FLinearColor(FColor(66, 66, 66)))
111 Вызывает StyleSet->Set("DataprepAction.EmptyStep.Background.Normal", FLinearColor(FColor(57, 57, 57)))
112 Вызывает StyleSet->Set("DataprepAction.EmptyStep.Outer.Hovered", FLinearColor(FColor(117, 117, 117)))
113 Вызывает StyleSet->Set("DataprepAction.EmptyStep.Outer.Normal", FLinearColor(FColor(85, 85, 85)))
114 Вызывает StyleSet->Set("DataprepAction.EmptyStep.Text.Hovered", FLinearColor(FColor(230, 230, 230)))
115 Вызывает StyleSet->Set("DataprepAction.EmptyStep.Text.Normal", FLinearColor(FColor(117, 117, 117)))
117 Вызывает StyleSet->Set("DataprepAction.EmptyStep.Bottom.Padding", FMargin(0.f, 0.f, 0.f, 5.f))
119 Вызывает StyleSet->Set("DataprepActionSteps.BackgroundColor", FLinearColor(FColor(26, 26, 26)))
121 Вызывает StyleSet->Set("DataprepActionStep.BackgroundColor", FLinearColor(FColor(93, 93, 93)) )
122 Вызывает StyleSet->Set("DataprepActionStep.DragAndDrop", FLinearColor(FColor(212, 212, 59)) )
123 Вызывает StyleSet->Set("DataprepActionStep.Selected", FLinearColor(FColor(1, 202, 252)) )
124 Вызывает StyleSet->Set("DataprepActionStep.Filter.OutlineColor", FLinearColor(FColor(220, 125, 67)))
125 Вызывает StyleSet->Set("DataprepActionStep.Operation.OutlineColor", FLinearColor(FColor(67, 177, 220)) )
126 Вызывает StyleSet->Set("DataprepActionStep.SelectionTransform.OutlineColor", FLinearColor(FColor(255, 88, 255)) )
127 Вызывает StyleSet->Set("DataprepActionStep.Separator.Color", FLinearColor(FColor(182, 219, 192)) )
129 Вызывает StyleSet->Set("DataprepActionStep.Outter.Disabled.Padding", FMargin(5.f, 3.f, 6.f, 3.f))
130 Вызывает StyleSet->Set("DataprepActionStep.Outter.Regular.Padding", FMargin(5.f, 3.f, 10.f, 3.f))
131 Вызывает StyleSet->Set("DataprepActionStep.Outter.Selected.Padding", FMargin(5.f, 0.f, 3.f, 0.f))
132 Вызывает StyleSet->Set("DataprepActionStep.Padding", FMargin(10.f, 3.f, 6.f, 3.f))
134 Вызывает StyleSet->Set("DataprepActionStep.DnD.Outter.Padding", FMargin(0.f, 5.f, 0.f, 5.f))
135 Вызывает StyleSet->Set("DataprepActionStep.DnD.Inner.Padding", FMargin(5.f, 5.f, 5.f, 5.f))
137 Вызывает StyleSet->Set("DataprepActionBlock.ContentBackgroundColor.Old", FLinearColor(0.11f, 0.11f, 0.11f))
139 Объявляет — FTextBlockStyle TilteTextBlockStyle = FAppStyle::GetWidgetStyle< FTextBlockStyle >("NormalText");
140 Вызывает TilteTextBlockStyle.SetFont(FCoreStyle::GetDefaultFontStyle("Bold", 10))
141 Вызывает StyleSet->Set("DataprepActionBlock.TitleTextBlockStyle", TilteTextBlockStyle)
145 Вызывает StyleSet->Set("Graph.ActionStepNode.PreviewColor", FLinearColor(0.822786f, 0.715693f, 0.0f, 1.f))
148 Объявляет — FTextBlockStyle TilteTextBlockStyle = FAppStyle::GetWidgetStyle< FTextBlockStyle >("NormalText");
149 Вызывает TilteTextBlockStyle.SetFont(FCoreStyle::GetDefaultFontStyle("Italic", 7)) .SetShadowOffset(FVector2D::ZeroVector) .SetColorAndOpacity(GetColor("Graph.ActionStepNode.PreviewColor")) .SetShadowColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.7f))
153 Вызывает StyleSet->Set("DataprepActionBlock.PreviewTextBlockStyle", TilteTextBlockStyle)
156 Вызывает StyleSet->Set("DataprepEditor.ActionStepNode.ArrowNext", new IMAGE_PLUGIN_BRUSH("Triangle", FVector2D(30.0f, 10.0f)))
161 Вызывает StyleSet->Set("Graph.TrackEnds.BackgroundColor", FLinearColor(0.05f, 0.05f, 0.05f, 0.2f))
162 Вызывает StyleSet->Set("Graph.TrackInner.BackgroundColor", FLinearColor(FColor(50, 50, 50, 200)))
164 Вызывает StyleSet->Set("Graph.ActionNode.BackgroundColor", FLinearColor(0.115861f, 0.115861f, 0.115861f))
166 Объявляет — FTextBlockStyle GraphActionNodeTitle = FTextBlockStyle(/*NormalText*/) .SetColorAndOpacity( FLinearColor(230.0f/255.0f,230.0f/255.0f,230.0f/255.0f) ) .SetFont( FCoreStyle::GetDefaultFontStyle("Bold", 14) );
169 Вызывает StyleSet->Set( "Graph.ActionNode.Title", GraphActionNodeTitle )
171 Объявляет — FEditableTextBoxStyle GraphActionNodeTitleEditableText = FEditableTextBoxStyle() .SetTextStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(GraphActionNodeTitle.Font);
174 Вызывает StyleSet->Set( "Graph.ActionNode.NodeTitleEditableText", GraphActionNodeTitleEditableText )
176 Вызывает StyleSet->Set( "Graph.ActionNode.TitleInlineEditableText", FInlineEditableTextBlockStyle() .SetTextStyle(GraphActionNodeTitle) .SetEditableTextBoxStyle(GraphActionNodeTitleEditableText) )
182 Вызывает StyleSet->Set("Graph.ActionNode.Margin", FMargin(2.f, 0.0f, 2.f, 0.0f))
183 Вызывает StyleSet->Set("Graph.ActionNode.DesiredSize", FVector2D(300.f, 300.f))
186 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-188810"></a>

## FDataprepEditorStyle::Shutdown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.cpp, строка 193 · function

```
void FDataprepEditorStyle::Shutdown()
```

AST · строки 193–201

```
195 Если (StyleSet.IsValid())
197   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
198   Вызывает ensure(StyleSet.IsUnique())
199   Вызывает StyleSet.Reset()
```

<a id="sym-188811"></a>

## FDataprepEditorStyle::GetStyleSetName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.cpp, строка 203 · function

```
FName FDataprepEditorStyle::GetStyleSetName()
```

AST · строки 203–207

```
205 Объявляет — static FName StyleName("DataprepEditorStyle");
206 Возвращает StyleName
```

<a id="sym-188812"></a>

## FDataprepEditorStyle::InContent

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.cpp, строка 209 · function

```
FString FDataprepEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 209–213

```
211 Объявляет — static FString BaseDir = IPluginManager::Get().FindPlugin(DATAPREPEDITOR_MODULE_NAME)->GetBaseDir() + TEXT("/Resources");
212 Возвращает (BaseDir / RelativePath) + Extension
```

<a id="sym-188813"></a>

## FDataprepEditorStyle::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 13 · prototype

```
void FDataprepEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0189.md#sym-188809)

<a id="sym-188814"></a>

## FDataprepEditorStyle::Shutdown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 14 · prototype

```
void FDataprepEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0189.md#sym-188810)

<a id="sym-188815"></a>

## FDataprepEditorStyle::Get

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 15 · function

```
TSharedPtr<ISlateStyle> FDataprepEditorStyle::Get()
```

AST · строки 15–15

```
15 Возвращает StyleSet
```

<a id="sym-188816"></a>

## FDataprepEditorStyle::GetStyleSetName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 17 · prototype

```
FName FDataprepEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0189.md#sym-188811)

<a id="sym-188817"></a>

## FDataprepEditorStyle::GetFloat

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 19 · function

```
float FDataprepEditorStyle::GetFloat(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Возвращает результат StyleSet->GetFloat с аргументами  PropertyName, Specifier . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает StyleSet->GetFloat( PropertyName, Specifier )
```

<a id="sym-188818"></a>

## FDataprepEditorStyle::GetVector

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 24 · function

```
FVector2D FDataprepEditorStyle::GetVector(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Возвращает результат StyleSet->GetVector с аргументами  PropertyName, Specifier . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает StyleSet->GetVector( PropertyName, Specifier )
```

<a id="sym-188819"></a>

## FDataprepEditorStyle::GetColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 29 · function

```
const FLinearColor & FDataprepEditorStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Возвращает результат StyleSet->GetColor с аргументами  PropertyName, Specifier . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–32

```
31 Возвращает StyleSet->GetColor( PropertyName, Specifier )
```

<a id="sym-188820"></a>

## FDataprepEditorStyle::GetMargin

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 34 · function

```
const FMargin & FDataprepEditorStyle::GetMargin(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Возвращает результат StyleSet->GetMargin с аргументами  PropertyName, Specifier . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–37

```
36 Возвращает StyleSet->GetMargin( PropertyName, Specifier )
```

<a id="sym-188821"></a>

## FDataprepEditorStyle::GetBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 39 · function

```
const FSlateBrush * FDataprepEditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Возвращает результат StyleSet->GetBrush с аргументами  PropertyName, Specifier . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает StyleSet->GetBrush( PropertyName, Specifier )
```

<a id="sym-188822"></a>

## FDataprepEditorStyle::GetWidgetStyle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 45 · function

```
const WidgetStyleType & FDataprepEditorStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Границы Ctags · строки 45–48

```
47 Возвращает StyleSet->GetWidgetStyle<WidgetStyleType>( PropertyName, Specifier )
```

<a id="sym-188823"></a>

## FDataprepEditorStyle::InContent

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorStyle.h, строка 51 · prototype

```
FString FDataprepEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0189.md#sym-188812)

<a id="sym-188824"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 45 · function

```
DataprepEditorUtils::SPickFetcherClassDialog::SLATE_BEGIN_ARGS(SPickFetcherClassDialog)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-188825"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 46 · function

```
DataprepEditorUtils::SPickFetcherClassDialog::SLATE_ARGUMENT(TArray<TSharedPtr<FFilterCategory>>,Items)
```

Границы Ctags · строки 46–49

```
49 Возвращает bDialogConfirmed
```

<a id="sym-188826"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::GetSelectedCategoryIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 51 · function

```
int32 DataprepEditorUtils::SPickFetcherClassDialog::GetSelectedCategoryIndex() const
```

AST · строки 51–51

```
51 Возвращает SelectedCategoryIndex
```

<a id="sym-188827"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 53 · function

```
void DataprepEditorUtils::SPickFetcherClassDialog::Construct(const FArguments & InArgs)
```

AST · строки 53–134

```
55 Записывает в Items значение InArgs._Items
57 Записывает в SelectedCategoryIndex значение Items.Num() > 0 ? 0 : -1
59 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(30, 30, 4, 6) [ SNew(STextBlock).Text(LOCTEXT("CategoryLabel", "Category")) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Bottom) .Padding(4, 3, 30, 4) [ SNew(SComboBox< TSharedPtr<FFilterCategory> >) .ContentPadding(FMargin(6.0f, 2.0f)) .OptionsSource(&Items) .OnGenerateWidget_Lambda([](TSharedPtr<FFilterCategory> Item) { return SNew(STextBlock).Text(Item->Name); }) .Content() [ SNew(STextBlock) .Text(this, &SPickFetcherClassDialog::GetItemText) ] .OnSelectionChanged_Lambda([this](TSharedPtr<FFilterCategory> NewItem, ESelectInfo::Type SelectType) { if (!NewItem.IsValid() || Items.Num() < 1) { return; } SelectedCategoryIndex = Items.Find(NewItem); }) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SBox) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(4, 3) [ SNew(SButton) .Text(LOCTEXT("ChooseButtonLabel", "Choose")) .ContentPadding(FMargin(8, 2, 8, 2)) .OnClicked(this, &SPickFetcherClassDialog::OnConfirmClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(4, 3) [ SNew(SButton) .ContentPadding(FMargin(8, 2, 8, 2)) .Text(LOCTEXT("CancelButtonLabel", "Cancel")) .OnClicked(this, &SPickFetcherClassDialog::OnCancelClicked) ] ] ]
```

<a id="sym-188828"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::Construct::__anone878bcd80102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 85 · function

```
DataprepEditorUtils::SPickFetcherClassDialog::Construct::__anone878bcd80102(TSharedPtr<FFilterCategory> Item)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Возвращает SNew(STextBlock).Text(Item->Name)
```

<a id="sym-188829"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::Construct::__anone878bcd80202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 94 · function

```
DataprepEditorUtils::SPickFetcherClassDialog::Construct::__anone878bcd80202(TSharedPtr<FFilterCategory> NewItem, ESelectInfo::Type SelectType)
```

Лямбда AST · строки 94–100

```
93 Захват лямбды — [this]
95 Если (!NewItem.IsValid() || Items.Num() < 1)
97   Завершает вызов без значения
99 Записывает в SelectedCategoryIndex значение Items.Find(NewItem)
```

<a id="sym-188830"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::GetItemText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 142 · function

```
FText DataprepEditorUtils::SPickFetcherClassDialog::GetItemText() const
```

AST · строки 142–145

```
144 Возвращает SelectedCategoryIndex >= 0 ? Items[SelectedCategoryIndex]->Name : FText::FromString( "No filters" )
```

<a id="sym-188831"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::OnConfirmClicked

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 147 · function

```
FReply DataprepEditorUtils::SPickFetcherClassDialog::OnConfirmClicked()
```

AST · строки 147–152

```
149 Записывает в bDialogConfirmed значение true
150 Вызывает CloseDialog()
151 Возвращает FReply::Handled()
```

<a id="sym-188832"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::OnCancelClicked

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 154 · function

```
FReply DataprepEditorUtils::SPickFetcherClassDialog::OnCancelClicked()
```

AST · строки 154–159

```
156 Записывает в bDialogConfirmed значение false
157 Вызывает CloseDialog()
158 Возвращает FReply::Handled()
```

<a id="sym-188833"></a>

## DataprepEditorUtils::SPickFetcherClassDialog::CloseDialog

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 161 · function

```
void DataprepEditorUtils::SPickFetcherClassDialog::CloseDialog()
```

AST · строки 161–169

```
163 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
165 Если (ContainingWindow.IsValid())
167   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-188834"></a>

## DataprepEditorUtils::CreateEditorUtilityBlueprint

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 172 · function

```
bool DataprepEditorUtils::CreateEditorUtilityBlueprint(UClass * ParentClass)
```

AST · строки 172–202

```
174 Объявляет — TSharedRef<SDlgPickPath> PickContentPathDlg = SNew(SDlgPickPath) .Title(LOCTEXT("DataprepPalette_ChooseContentPath", "Choose Location for new asset")) .DefaultPath(FText::FromString("/Game"));
179 Если (PickContentPathDlg->ShowModal() == EAppReturnType::Ok)
181   Объявляет — UClass* FactoryClass = UEditorUtilityBlueprintFactory::StaticClass();
182   Объявляет — UEditorUtilityBlueprintFactory* NewFactory = NewObject<UEditorUtilityBlueprintFactory>(GetTransientPackage(), FactoryClass);
183   Записывает в NewFactory->ParentClass значение ParentClass
185   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
187   Объявляет — FString PackageName = PickContentPathDlg->GetPath().ToString();
188   Объявляет — FString AssetName;
189   Объявляет — FString TempPackageName;
191   Вызывает AssetTools.CreateUniqueAssetName(PackageName / NewFactory->GetDefaultNewAssetName(), FString(), TempPackageName, AssetName)
193   Объявляет — UClass* AssetClass = NewFactory->GetSupportedClass();
195   Если (AssetClass)
197     Вызывает AssetTools.CreateAsset(AssetName, PackageName, AssetClass, NewFactory, FName("ContentBrowserNewAsset"))
198     Возвращает true
201 Возвращает false
```

<a id="sym-188835"></a>

## DataprepEditorUtils::OnNewUserFilterCreated

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 204 · function

```
void DataprepEditorUtils::OnNewUserFilterCreated(UBlueprint * InBlueprint)
```

AST · строки 204–220

```
206 Вызывает check(InBlueprint && InBlueprint->SkeletonGeneratedClass)
208 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(InBlueprint)
210 Объявляет — UFunction* OverrideFunc = nullptr;
211 Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(InBlueprint, FName("Fetch"), &OverrideFunc);
212 Вызывает check(OverrideFunc)
215 Объявляет — UEdGraph* const NewGraph = FBlueprintEditorUtils::CreateNewGraph(InBlueprint, FName("Fetch"), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
217 Вызывает FBlueprintEditorUtils::AddFunctionGraph(InBlueprint, NewGraph, /*bIsUserCreated=*/ false, OverrideFuncClass)
219 Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewGraph)
```

<a id="sym-188836"></a>

## DataprepEditorUtils::OnNewUserOperationCreated

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 222 · function

```
void DataprepEditorUtils::OnNewUserOperationCreated(UBlueprint * InBlueprint)
```

AST · строки 222–269

```
224 Вызывает check(InBlueprint && InBlueprint->SkeletonGeneratedClass)
226 Вызывает FBlueprintEditorUtils::ConformImplementedInterfaces(InBlueprint)
228 Объявляет — UFunction* OverrideFunc = nullptr;
229 Объявляет — UClass* const OverrideFuncClass = FBlueprintEditorUtils::GetOverrideFunctionClass(InBlueprint, FName("OnExecution"), &OverrideFunc);
230 Вызывает check(OverrideFunc)
231 Объявляет — UEdGraph* EventGraph = FBlueprintEditorUtils::FindEventGraph(InBlueprint);
232 Если (EventGraph && UEdGraphSchema_K2::FunctionCanBePlacedAsEvent(OverrideFunc))
235   Объявляет — FName EventName = OverrideFunc->GetFName();
236   Объявляет — UK2Node_Event* NewEventNode = FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_Event>( EventGraph, EventGraph->GetGoodPlaceForNewNode(), EK2NewNodeFlags::SelectNewNode, [EventName, OverrideFuncClass](UK2Node_Event* NewInstance) { NewInstance->EventReference.SetExternalMember(EventName, OverrideFuncClass); NewInstance->bOverrideFunction = true; } );
247   Объявляет — UEdGraphPin* FromPin = NewEventNode->FindPin(FName("InContext"));
249   Объявляет — TArrayView < UEdGraphPin* > Pins = MakeArrayView( &FromPin, 1 );
251   Вызывает FEdGraphSchemaAction_K2NewNode::CreateNode( EventGraph, Pins, EventGraph->GetGoodPlaceForNewNode(), [](UEdGraph* InParentGraph)->UK2Node* { return NewObject<UK2Node_BreakStruct>( InParentGraph ); }, [FromPin](UK2Node* NewNode) { UScriptStruct* StructType = Cast<UScriptStruct>(FromPin->PinType.PinSubCategoryObject.Get()); Cast<UK2Node_BreakStruct>(NewNode)->StructType = StructType; }, EK2NewNodeFlags::None)
267   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject( NewEventNode )
```

<a id="sym-188837"></a>

## DataprepEditorUtils::OnNewUserOperationCreated::__anone878bcd80302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 241 · function

```
DataprepEditorUtils::OnNewUserOperationCreated::__anone878bcd80302(UK2Node_Event* NewInstance)
```

Лямбда AST · строки 241–244

```
240 Захват лямбды — [EventName, OverrideFuncClass]
242 Вызывает NewInstance->EventReference.SetExternalMember(EventName, OverrideFuncClass)
243 Записывает в NewInstance->bOverrideFunction значение true
```

<a id="sym-188838"></a>

## DataprepEditorUtils::OnNewUserOperationCreated::__anone878bcd80402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 256 · function

```
UK2Node * DataprepEditorUtils::OnNewUserOperationCreated::__anone878bcd80402(UEdGraph* InParentGraph)
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — []
257 Возвращает NewObject<UK2Node_BreakStruct>( InParentGraph )
```

<a id="sym-188839"></a>

## DataprepEditorUtils::OnNewUserOperationCreated::__anone878bcd80502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 260 · function

```
DataprepEditorUtils::OnNewUserOperationCreated::__anone878bcd80502(UK2Node* NewNode)
```

Лямбда AST · строки 260–263

```
259 Захват лямбды — [FromPin]
261 Объявляет — UScriptStruct* StructType = Cast<UScriptStruct>(FromPin->PinType.PinSubCategoryObject.Get());
262 Записывает в Cast<UK2Node_BreakStruct>(NewNode)->StructType значение StructType
```

<a id="sym-188840"></a>

## FDataprepParametrizationActionData::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 272 · function

```
void FDataprepParametrizationActionData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 272–276

```
274 Вызывает Collector.AddReferencedObject(DataprepAsset)
275 Вызывает Collector.AddReferencedObject(Object)
```

<a id="sym-188841"></a>

## FDataprepParametrizationActionData::IsValid

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 278 · function

```
bool FDataprepParametrizationActionData::IsValid() const
```

AST · строки 278–281

```
280 Возвращает DataprepAsset && Object && PropertyChain.Num() > 0
```

<a id="sym-188842"></a>

## FDataprepEditorUtils::PopulateMenuForParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 283 · function

```
void FDataprepEditorUtils::PopulateMenuForParameterization(FMenuBuilder & MenuBuilder,UDataprepAsset & DataprepAsset,UDataprepParameterizableObject & Object,const TArray<FDataprepPropertyLink> & PropertyChain)
```

AST · строки 283–322

```
285 Объявляет — TSharedRef<FDataprepParametrizationActionData> ActionData = MakeShared<FDataprepParametrizationActionData>( DataprepAsset, Object, PropertyChain );
287 Вызывает MenuBuilder.BeginSection( NAME_None, LOCTEXT("ParametrizationMenuSection", "Parameterization") )
289 Объявляет — FName ParameterName = DataprepAsset.GetNameOfParameterForObjectProperty( &Object, PropertyChain );
291 Объявляет — FNewMenuDelegate BindToParamerizationDelegate;
294 Вызывает BindToParamerizationDelegate.BindLambda( [ActionData, ParameterName](FMenuBuilder& BindToParamerizationDelegateMenu) { FUIAction DoNothing; BindToParamerizationDelegateMenu.AddWidget( SNew(SDataprepLinkToParameter, ActionData), FText(), true, false ); })
301 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("LinkToParameterLabel", "Link To Parameter"), LOCTEXT("LinkToParameterTooltip", "Link this property to a existing parameter or a new one") , BindToParamerizationDelegate, true, FSlateIcon(), false )
304 Если ( !ParameterName.IsNone() )
307   Объявляет — FUIAction RemoveBinding;
308   Объявляет — FText UnlinkFromParameterLabel = LOCTEXT("UnlinkFromParameterLabel", "Remove Link To Parameter");
309   Вызывает RemoveBinding.ExecuteAction.BindLambda( [ActionData, UnlinkFromParameterLabel]() { if ( ActionData->IsValid() ) { FScopedTransaction ScopedTransaction( UnlinkFromParameterLabel ); ActionData->DataprepAsset->RemoveObjectPropertyFromParameterization( ActionData->Object, ActionData->PropertyChain ); } })
318   Вызывает MenuBuilder.AddMenuEntry( UnlinkFromParameterLabel, TAttribute<FText>(), FSlateIcon(), RemoveBinding )
321 Вызывает MenuBuilder.EndSection()
```

<a id="sym-188843"></a>

## FDataprepEditorUtils::PopulateMenuForParameterization::__anone878bcd80602

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 295 · function

```
FDataprepEditorUtils::PopulateMenuForParameterization::__anone878bcd80602(FMenuBuilder& BindToParamerizationDelegateMenu)
```

Лямбда AST · строки 295–298

```
294 Захват лямбды — [ActionData, ParameterName]
296 Объявляет — FUIAction DoNothing;
297 Вызывает BindToParamerizationDelegateMenu.AddWidget( SNew(SDataprepLinkToParameter, ActionData), FText(), true, false )
```

<a id="sym-188844"></a>

## FDataprepEditorUtils::PopulateMenuForParameterization::__anone878bcd80702

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 310 · function

```
FDataprepEditorUtils::PopulateMenuForParameterization::__anone878bcd80702()
```

Лямбда AST · строки 310–316

```
309 Захват лямбды — [ActionData, UnlinkFromParameterLabel]
311 Если ( ActionData->IsValid() )
313   Объявляет — FScopedTransaction ScopedTransaction( UnlinkFromParameterLabel );
314   Вызывает ActionData->DataprepAsset->RemoveObjectPropertyFromParameterization( ActionData->Object, ActionData->PropertyChain )
```

<a id="sym-188845"></a>

## FDataprepEditorUtils::GetGlyphFont

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 324 · function

```
FSlateFontInfo FDataprepEditorUtils::GetGlyphFont()
```

AST · строки 324–327

```
326 Возвращает FAppStyle::Get().GetFontStyle("FontAwesome.11")
```

<a id="sym-188846"></a>

## FDataprepEditorUtils::MakeContextMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 329 · function

```
TSharedPtr<SWidget> FDataprepEditorUtils::MakeContextMenu(const TSharedPtr<FDataprepParametrizationActionData> & ParameterizationActionData)
```

AST · строки 329–340

```
331 Если ( ParameterizationActionData && ParameterizationActionData->IsValid() )
333   Объявляет — FMenuBuilder MenuBuilder( true, nullptr );
334   Вызывает PopulateMenuForParameterization( MenuBuilder, *ParameterizationActionData->DataprepAsset, *ParameterizationActionData->Object, ParameterizationActionData->PropertyChain )
336   Возвращает MenuBuilder.MakeWidget()
339 Возвращает {}
```

<a id="sym-188847"></a>

## FDataprepEditorUtils::RegisterBlueprintCallbacks

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 342 · function

```
void FDataprepEditorUtils::RegisterBlueprintCallbacks(void * InModule)
```

AST · строки 342–346

```
344 Вызывает FKismetEditorUtilities::RegisterOnBlueprintCreatedCallback(InModule, UDataprepFetcher::StaticClass(), FKismetEditorUtilities::FOnBlueprintCreated::CreateStatic(&DataprepEditorUtils::OnNewUserFilterCreated))
345 Вызывает FKismetEditorUtilities::RegisterOnBlueprintCreatedCallback(InModule, UDataprepOperation::StaticClass(), FKismetEditorUtilities::FOnBlueprintCreated::CreateStatic(&DataprepEditorUtils::OnNewUserOperationCreated))
```

<a id="sym-188848"></a>

## FDataprepEditorUtils::CreateUserDefinedFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 348 · function

```
bool FDataprepEditorUtils::CreateUserDefinedFilter()
```

AST · строки 348–404

```
351 Объявляет — TArray<TSharedPtr<DataprepEditorUtils::FFilterCategory>> FilterCategories;
353 Объявляет — TArray<UClass*> FilterClasses = DataprepMenuActionCollectorUtils::GetNativeChildClasses( *UDataprepFilter::StaticClass() );
355 Перебор — for ( UClass* FilterClass : FilterClasses )
357   Если ( FilterClass )
359     Объявляет — UDataprepFilter* Filter = FilterClass->GetDefaultObject< UDataprepFilter >();
360     Если ( Filter )
362       Объявляет — UClass* FetcherClass = Filter->GetAcceptedFetcherClass().Get();
363       Если ( FetcherClass )
365         Объявляет — TSharedPtr< DataprepEditorUtils::FFilterCategory > Category = MakeShared<DataprepEditorUtils::FFilterCategory>();
366         Записывает в Category->Name значение FetcherClass->GetDisplayNameText()
367         Записывает в Category->FetcherClass значение FetcherClass
368         Вызывает FilterCategories.Add( Category )
374 Объявляет — TSharedRef< DataprepEditorUtils::SPickFetcherClassDialog > FetcherPickDialog = SNew( DataprepEditorUtils::SPickFetcherClassDialog ).Items( FilterCategories );
377 Объявляет — const FVector2D WindowSize( 300.f, 130.f );
378 Объявляет — TSharedRef< SWindow > DialogWindow = SNew( SWindow ) .Title( LOCTEXT( "GenericAssetDialogWindowHeader", "Choose Filter Category" ) ) .ClientSize( WindowSize );
382 Вызывает DialogWindow->SetContent( FetcherPickDialog )
385 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked< IMainFrameModule >( TEXT( "MainFrame" ) );
386 Объявляет — const TSharedPtr<SWindow>& MainFrameParentWindow = MainFrameModule.GetParentWindow();
387 Если ( MainFrameParentWindow.IsValid() )
389   Вызывает FSlateApplication::Get().AddModalWindow( DialogWindow, MainFrameParentWindow.ToSharedRef() )
391 Иначе
393   Вызывает ensureMsgf(false, TEXT("Could not create \"Pick Fetcher Class\" dialog, this should never happen."))
396 Если ( !FetcherPickDialog->IsDialogConfirmed() )
398   Возвращает false
401 Объявляет — UClass* SelectedFetcherClass = FilterCategories[FetcherPickDialog->GetSelectedCategoryIndex()]->FetcherClass;
403 Возвращает DataprepEditorUtils::CreateEditorUtilityBlueprint( SelectedFetcherClass )
```

<a id="sym-188849"></a>

## FDataprepEditorUtils::CreateUserDefinedOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 406 · function

```
bool FDataprepEditorUtils::CreateUserDefinedOperation()
```

AST · строки 406–409

```
408 Возвращает DataprepEditorUtils::CreateEditorUtilityBlueprint( UDataprepEditingOperation::StaticClass() )
```

<a id="sym-188850"></a>

## FDataprepEditorUtils::GetReferencedAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 411 · function

```
TSet<UObject * > FDataprepEditorUtils::GetReferencedAssets(const TSet<AActor * > & InActors)
```

AST · строки 411–472

```
413 Объявляет — auto GetReferencedMeshesAndMaterials = [](const AActor* Actor, TSet<UObject*>& ActorMeshes, TSet<UObject*>& ActorMaterials) { TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents(Actor); for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents) { UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh(); if (Mesh) { ActorMeshes.Add(Mesh); for (FStaticMaterial& StaticMaterial : Mesh->GetStaticMaterials()) { if (StaticMaterial.MaterialInterface) { ActorMaterials.Add(StaticMaterial.MaterialInterface); } } } for (UMaterialInterface* MeshComponentMaterialInterface : StaticMeshComponent->OverrideMaterials) { if (MeshComponentMaterialInterface) { ActorMaterials.Add(MeshComponentMaterialInterface); } } } };
443 Объявляет — TSet<UObject*> StaticMeshes;
444 Объявляет — TSet<UObject*> Materials;
445 Объявляет — TSet<UObject*> Textures;
447 Перебор — for (AActor* Actor : InActors)
449   Вызывает GetReferencedMeshesAndMaterials(Actor, StaticMeshes, Materials)
452 Перебор — for (UObject* Material : Materials)
454   Объявляет — TArray<UTexture*> MaterialTextures;
455   Вызывает Cast<UMaterialInterface>(Material)->GetUsedTextures(MaterialTextures)
456   Перебор — for (UTexture* Texture : MaterialTextures)
458     Если (Texture)
460       Вызывает Textures.Add(Texture)
465 Объявляет — TSet<UObject*> Assets;
467 Вызывает Assets.Append(StaticMeshes)
468 Вызывает Assets.Append(Materials)
469 Вызывает Assets.Append(Textures)
471 Возвращает MoveTemp(Assets)
```

<a id="sym-188851"></a>

## FDataprepEditorUtils::GetReferencedAssets::__anone878bcd80802

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 414 · function

```
FDataprepEditorUtils::GetReferencedAssets::__anone878bcd80802(const AActor* Actor, TSet<UObject*>& ActorMeshes, TSet<UObject*>& ActorMaterials)
```

Лямбда AST · строки 414–441

```
413 Захват лямбды — []
415 Объявляет — TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents(Actor);
416 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
418   Объявляет — UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh();
420   Если (Mesh)
422     Вызывает ActorMeshes.Add(Mesh)
424     Перебор — for (FStaticMaterial& StaticMaterial : Mesh->GetStaticMaterials())
426       Если (StaticMaterial.MaterialInterface)
428         Вызывает ActorMaterials.Add(StaticMaterial.MaterialInterface)
433   Перебор — for (UMaterialInterface* MeshComponentMaterialInterface : StaticMeshComponent->OverrideMaterials)
435     Если (MeshComponentMaterialInterface)
437       Вызывает ActorMaterials.Add(MeshComponentMaterialInterface)
```

<a id="sym-188852"></a>

## FDataprepEditorUtils::GetActorsReferencingAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 474 · function

```
TSet<TWeakObjectPtr<UObject>> FDataprepEditorUtils::GetActorsReferencingAssets(UWorld * InWorld,const TSet<UObject * > & InAssets)
```

AST · строки 474–596

```
476 Объявляет — TSet<UMaterialInterface*> Materials;
477 Объявляет — TSet<UStaticMesh*> StaticMeshes;
478 Объявляет — TSet<UTexture*> Textures;
480 Перебор — for (UObject* Asset : InAssets)
482   Если (!ensure(Asset) || !IsValid(Asset))
484     Переходит к следующей итерации — continue;
487   Если (UStaticMesh* StaticMesh = Cast< UStaticMesh >(Asset))
489     Вызывает StaticMeshes.Add(StaticMesh)
491   Иначе
491     Если (UTexture* Texture = Cast< UTexture >(Asset))
493       Вызывает Textures.Add(Texture)
495     Иначе
495       Если (UMaterialInterface* MaterialInterface = Cast< UMaterialInterface >(Asset))
497         Вызывает Materials.Add(MaterialInterface)
501 Объявляет — auto DoesMaterialUseTexture = [](const UMaterialInterface* Material, const UTexture* CheckTexture) { TArray<UTexture*> Textures; Material->GetUsedTextures(Textures); for (int32 i = 0; i < Textures.Num(); i++) { if (Textures[i] == CheckTexture) { return true; } } return false; };
515 Объявляет — auto GetReferencedMeshesAndMaterials = [](const AActor* Actor, TSet<UStaticMesh*>& ActorMeshes, TSet<UMaterialInterface*>& ActorMaterials) { TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents(Actor); for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents) { UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh(); if (Mesh) { ActorMeshes.Add(Mesh); for (FStaticMaterial& StaticMaterial : Mesh->GetStaticMaterials()) { ActorMaterials.Add(StaticMaterial.MaterialInterface); } } for (UMaterialInterface* MeshComponentMaterialInterface : StaticMeshComponent->OverrideMaterials) { ActorMaterials.Add(MeshComponentMaterialInterface); } } };
540 Объявляет — TSet<TWeakObjectPtr<UObject>> ResultActorSet;
542 Объявляет — const EActorIteratorFlags Flags = EActorIteratorFlags::SkipPendingKill;
543 Цикл — for (TActorIterator<AActor> It(InWorld, AActor::StaticClass(), Flags); It; ++It)
545   Объявляет — AActor* Actor = *It;
546   Если (!IsValid(Actor))
548     Переходит к следующей итерации — continue;
551   Объявляет — TSet<UMaterialInterface*> ActorMaterials;
552   Объявляет — TSet<UStaticMesh*> ActorMeshes;
554   Вызывает GetReferencedMeshesAndMaterials(Actor, ActorMeshes, ActorMaterials)
558   Перебор — for (UStaticMesh* StaticMesh : ActorMeshes)
560     Если (StaticMeshes.Contains(StaticMesh))
562       Вызывает ResultActorSet.Add(Actor)
563       Выходит из ближайшего цикла или switch — break;
566   Если (!ResultActorSet.Contains(Actor))
569     Перебор — for (UMaterialInterface* ActorMaterial : ActorMaterials)
571       Если (Materials.Contains(ActorMaterial))
573         Вызывает ResultActorSet.Add(Actor)
574         Выходит из ближайшего цикла или switch — break;
578   Если (!ResultActorSet.Contains(Actor))
581     Перебор — for (UMaterialInterface* ActorMaterial : ActorMaterials)
583       Перебор — for (UTexture* Texture : Textures)
585         Если (DoesMaterialUseTexture(ActorMaterial, Texture))
587           Вызывает ResultActorSet.Add(Actor)
588           Выходит из ближайшего цикла или switch — break;
595 Возвращает MoveTemp(ResultActorSet)
```

<a id="sym-188853"></a>

## FDataprepEditorUtils::GetActorsReferencingAssets::__anone878bcd80902

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 502 · function

```
FDataprepEditorUtils::GetActorsReferencingAssets::__anone878bcd80902(const UMaterialInterface* Material, const UTexture* CheckTexture)
```

Лямбда AST · строки 502–513

```
501 Захват лямбды — []
503 Объявляет — TArray<UTexture*> Textures;
504 Вызывает Material->GetUsedTextures(Textures)
505 Цикл — for (int32 i = 0; i < Textures.Num(); i++)
507   Если (Textures[i] == CheckTexture)
509     Возвращает true
512 Возвращает false
```

<a id="sym-188854"></a>

## FDataprepEditorUtils::GetActorsReferencingAssets::__anone878bcd80a02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.cpp, строка 516 · function

```
FDataprepEditorUtils::GetActorsReferencingAssets::__anone878bcd80a02(const AActor* Actor, TSet<UStaticMesh*>& ActorMeshes, TSet<UMaterialInterface*>& ActorMaterials)
```

Лямбда AST · строки 516–537

```
515 Захват лямбды — []
517 Объявляет — TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents(Actor);
518 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
520   Объявляет — UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh();
522   Если (Mesh)
524     Вызывает ActorMeshes.Add(Mesh)
526     Перебор — for (FStaticMaterial& StaticMaterial : Mesh->GetStaticMaterials())
528       Вызывает ActorMaterials.Add(StaticMaterial.MaterialInterface)
532   Перебор — for (UMaterialInterface* MeshComponentMaterialInterface : StaticMeshComponent->OverrideMaterials)
534     Вызывает ActorMaterials.Add(MeshComponentMaterialInterface)
```

<a id="sym-188855"></a>

## FDataprepParametrizationActionData::FDataprepParametrizationActionData

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 21 · function

```
FDataprepParametrizationActionData::FDataprepParametrizationActionData(UDataprepAsset & InDataprepAsset,UDataprepParameterizableObject & InObject,const TArray<FDataprepPropertyLink> & InPropertyChain)
```

AST · строки 21–26

```
22 Инициализирует — : FGCObject() , DataprepAsset(&InDataprepAsset) , Object(&InObject) , PropertyChain(InPropertyChain)
26 Пустое тело функции.
```

<a id="sym-188856"></a>

## FDataprepParametrizationActionData::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 32 · prototype

```
void FDataprepParametrizationActionData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0189.md#sym-188840)

<a id="sym-188857"></a>

## FDataprepParametrizationActionData::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 33 · function

```
FString FDataprepParametrizationActionData::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDataprepParametrizationActionData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("FDataprepParametrizationActionData")
```

<a id="sym-188858"></a>

## FDataprepParametrizationActionData::IsValid

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 38 · prototype

```
bool FDataprepParametrizationActionData::IsValid() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188841)

<a id="sym-188859"></a>

## FDataprepEditorUtils::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 44 · prototype

```
FDataprepEditorUtils::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnKeyDown,const FGeometry &,const FKeyEvent &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnKeyDown,const FGeometry &,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-188860"></a>

## FDataprepEditorUtils::GetGlyphFont

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 54 · prototype

```
FSlateFontInfo FDataprepEditorUtils::GetGlyphFont()
```

[Разбор связанной реализации](symbols-0189.md#sym-188845)

<a id="sym-188861"></a>

## FDataprepEditorUtils::MakeContextMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 59 · prototype

```
TSharedPtr<SWidget> FDataprepEditorUtils::MakeContextMenu(const TSharedPtr<FDataprepParametrizationActionData> & ParameterizationActionData)
```

[Разбор связанной реализации](symbols-0189.md#sym-188846)

Комментарий исходника

```
Make a context menu widget to manage parameterization link of a property
```

<a id="sym-188862"></a>

## FDataprepEditorUtils::RegisterBlueprintCallbacks

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 61 · prototype

```
void FDataprepEditorUtils::RegisterBlueprintCallbacks(void * InModule)
```

[Разбор связанной реализации](symbols-0189.md#sym-188847)

<a id="sym-188863"></a>

## FDataprepEditorUtils::CreateUserDefinedFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 67 · prototype

```
bool FDataprepEditorUtils::CreateUserDefinedFilter()
```

[Разбор связанной реализации](symbols-0189.md#sym-188848)

Комментарий исходника

```
Create new user-defined filter, based on blueprint
@return Returns true if the filter was successfully created, false if cancelled
```

<a id="sym-188864"></a>

## FDataprepEditorUtils::CreateUserDefinedOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 73 · prototype

```
bool FDataprepEditorUtils::CreateUserDefinedOperation()
```

[Разбор связанной реализации](symbols-0189.md#sym-188849)

Комментарий исходника

```
Create new user-defined operation, based on blueprint
@return Returns true if the operation was successfully created, false if cancelled
```

<a id="sym-188865"></a>

## FDataprepEditorUtils::GetReferencedAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 79 · prototype

```
TSet<UObject * > FDataprepEditorUtils::GetReferencedAssets(const TSet<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0189.md#sym-188850)

Комментарий исходника

```
Get assets referenced by a set of actors.
@param InActors	Actors to check for assets
```

<a id="sym-188866"></a>

## FDataprepEditorUtils::GetActorsReferencingAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepEditorUtils.h, строка 85 · prototype

```
TSet<TWeakObjectPtr<UObject>> FDataprepEditorUtils::GetActorsReferencingAssets(UWorld * InWorld,const TSet<UObject * > & InAssets)
```

[Разбор связанной реализации](symbols-0189.md#sym-188852)

Комментарий исходника

```
Get all actors that reference any asset in the input assets list
@param InAssets The set of referenced assets to follow
```

<a id="sym-188867"></a>

## UDataprepGraph::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraph.cpp, строка 16 · function

```
void UDataprepGraph::Initialize(UDataprepAsset * InDataprepAsset)
```

AST · строки 16–23

```
18 Записывает в DataprepAssetPtr значение InDataprepAsset
21 Объявляет — UDataprepGraphRecipeNode* RecipeNode = Cast<UDataprepGraphRecipeNode>(CreateNode(UDataprepGraphRecipeNode::StaticClass(), false));
22 Вызывает RecipeNode->SetEnabledState(ENodeEnabledState::Disabled, true)
```

<a id="sym-188868"></a>

## FDataprepEditor::CreateGraphEditor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraph.cpp, строка 25 · function

```
void FDataprepEditor::CreateGraphEditor()
```

AST · строки 25–63

```
27 Если (UDataprepAsset* DataprepAsset = Cast<UDataprepAsset>(DataprepAssetInterfacePtr.Get()) )
29   Объявляет — FGraphAppearanceInfo AppearanceInfo;
30   Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText", "DATAPREP")
33   Объявляет — TSharedRef<SWidget> TitleBarWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) .Padding( 4.f ) [ SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Anchors( FAnchors(0.5) ) .Alignment( FVector2D(0.5,0.5) ) .AutoSize( true ) [ SNew(STextBlock) .Text(LOCTEXT("DataprepRecipeEditor_TitleBar_Label", "Dataprep Recipe")) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) ] ];
51   Объявляет — FName UniqueGraphName = MakeUniqueObjectName( GetTransientPackage(), UWorld::StaticClass(), FName( *(LOCTEXT("DataprepGraph", "Graph").ToString()) ) );
52   Записывает в DataprepGraph значение NewObject< UDataprepGraph >(GetTransientPackage(), UniqueGraphName)
53   Записывает в DataprepGraph->Schema значение UDataprepGraphSchema::StaticClass()
55   Вызывает DataprepGraph->Initialize( DataprepAsset )
57   Записывает в GraphEditor значение SNew(SDataprepGraphEditor, DataprepAsset) .Appearance(AppearanceInfo) .TitleBar(TitleBarWidget) .GraphToEdit(DataprepGraph) .DataprepEditor( StaticCastSharedRef<FDataprepEditor>( this->AsShared() ) )
```

<a id="sym-188869"></a>

## UDataprepGraph::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraph.h, строка 29 · prototype

```
void UDataprepGraph::Initialize(UDataprepAsset * InDataprepAsset)
```

[Разбор связанной реализации](symbols-0189.md#sym-188867)

Комментарий исходника

```
Associate Dataprep asset with graph and add root node
```

<a id="sym-188870"></a>

## UDataprepGraph::GetDataprepAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraph.h, строка 31 · function

```
const UDataprepAsset * UDataprepGraph::GetDataprepAsset() const
```

Возвращает результат DataprepAssetPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает DataprepAssetPtr.Get()
```

<a id="sym-188871"></a>

## UDataprepGraph::GetDataprepAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraph.h, строка 32 · function

```
UDataprepAsset * UDataprepGraph::GetDataprepAsset()
```

Возвращает результат DataprepAssetPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает DataprepAssetPtr.Get()
```

<a id="sym-188872"></a>

## UDataprepGraphRecipeNode::GetWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraph.h, строка 50 · function

```
TSharedPtr<SGraphNode> UDataprepGraphRecipeNode::GetWidget()
```

Возвращает результат Widget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает Widget.Pin()
```

<a id="sym-188873"></a>

## UDataprepGraphRecipeNode::SetWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraph.h, строка 51 · function

```
void UDataprepGraphRecipeNode::SetWidget(TSharedPtr<SGraphNode> InWidget)
```

Выполняет присваивание Widget из InWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в Widget значение InWidget
```

<a id="sym-188874"></a>

## UDataprepGraphRecipeNode::CanDuplicateNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraph.h, строка 54 · function

```
bool UDataprepGraphRecipeNode::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-188875"></a>

## UDataprepGraphRecipeNode::CanUserDeleteNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraph.h, строка 55 · function

```
bool UDataprepGraphRecipeNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-188876"></a>

## UDataprepGraphActionNode::UDataprepGraphActionNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 13 · function

```
UDataprepGraphActionNode::UDataprepGraphActionNode()
```

AST · строки 13–19

```
14 Инициализирует — : DataprepActionAsset(nullptr) , ExecutionOrder(INDEX_NONE)
17 Записывает в bCanRenameNode значение true
18 Записывает в ActionTitle значение LOCTEXT("DefaultActionNodeTitle", "New Action").ToString()
```

<a id="sym-188877"></a>

## UDataprepGraphActionNode::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 21 · function

```
void UDataprepGraphActionNode::Initialize(TWeakObjectPtr<UDataprepAsset> InDataprepAssetPtr,UDataprepActionAsset * InDataprepActionAsset,int32 InExecutionOrder)
```

AST · строки 21–36

```
23 Если (InDataprepActionAsset)
25   Записывает в DataprepAssetPtr значение InDataprepAssetPtr
26   Записывает в DataprepActionAsset значение InDataprepActionAsset
27   Записывает в ActionTitle значение DataprepActionAsset->GetLabel()
28   Записывает в ExecutionOrder значение InExecutionOrder
29   Записывает в NodeWidth значение InDataprepActionAsset->GetAppearance()->NodeSize.X
30   Записывает в NodeHeight значение InDataprepActionAsset->GetAppearance()->NodeSize.Y
32 Иначе
34   Вызывает ensure(false)
```

<a id="sym-188878"></a>

## UDataprepGraphActionNode::GetNodeTitleColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 38 · function

```
FLinearColor UDataprepGraphActionNode::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.0036765f, 0.3864294f, 0.2501584f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FLinearColor(0.0036765f, 0.3864294f, 0.2501584f)
```

<a id="sym-188879"></a>

## UDataprepGraphActionNode::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 43 · function

```
FText UDataprepGraphActionNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат FText::FromString с аргументами  ActionTitle . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FText::FromString( ActionTitle )
```

<a id="sym-188880"></a>

## UDataprepGraphActionNode::OnRenameNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 48 · function

```
void UDataprepGraphActionNode::OnRenameNode(const FString & NewName)
```

AST · строки 48–55

```
50 Записывает в ActionTitle значение NewName
51 Если ( DataprepActionAsset )
53   Вызывает DataprepActionAsset->SetLabel( *NewName )
```

<a id="sym-188881"></a>

## UDataprepGraphActionNode::DestroyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 57 · function

```
void UDataprepGraphActionNode::DestroyNode()
```

AST · строки 57–70

```
59 Если ( DataprepActionAsset )
61   Вызывает Modify()
63   Вызывает DataprepActionAsset->NotifyDataprepSystemsOfRemoval()
66   Записывает в DataprepActionAsset значение nullptr
69 Вызывает Super::DestroyNode()
```

<a id="sym-188882"></a>

## UDataprepGraphActionNode::MakeNameValidator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 72 · function

```
TSharedPtr<class INameValidatorInterface> UDataprepGraphActionNode::MakeNameValidator() const
```

AST · строки 72–76

```
75 Возвращает MakeShareable(new FDummyNameValidator(EValidatorResult::Ok))
```

<a id="sym-188883"></a>

## UDataprepGraphActionNode::ResizeNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 78 · function

```
void UDataprepGraphActionNode::ResizeNode(const FVector2f & NewSize)
```

AST · строки 78–87

```
80 Если ( DataprepActionAsset )
82   Вызывает DataprepAssetPtr->Modify()
83   Вызывает DataprepActionAsset->Modify()
84   Вызывает DataprepActionAsset->GetAppearance()->Modify()
85   Записывает в DataprepActionAsset->GetAppearance()->NodeSize значение NewSize
```

<a id="sym-188884"></a>

## UDataprepGraphActionStepNode::UDataprepGraphActionStepNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 89 · function

```
UDataprepGraphActionStepNode::UDataprepGraphActionStepNode()
```

AST · строки 89–94

```
90 Инициализирует — : DataprepActionAsset(nullptr) , StepIndex(INDEX_NONE)
93 Записывает в bCanRenameNode значение false
```

<a id="sym-188885"></a>

## UDataprepGraphActionStepNode::GetDataprepActionStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 96 · function

```
const UDataprepActionStep * UDataprepGraphActionStepNode::GetDataprepActionStep() const
```

AST · строки 96–99

```
98 Возвращает DataprepActionAsset ? DataprepActionAsset->GetStep(StepIndex).Get() : nullptr
```

<a id="sym-188886"></a>

## UDataprepGraphActionStepNode::GetDataprepActionStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 101 · function

```
UDataprepActionStep * UDataprepGraphActionStepNode::GetDataprepActionStep()
```

AST · строки 101–104

```
103 Возвращает DataprepActionAsset ? DataprepActionAsset->GetStep(StepIndex).Get() : nullptr
```

<a id="sym-188887"></a>

## UDataprepGraphActionStepNode::GetNodeTitleColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 106 · function

```
FLinearColor UDataprepGraphActionStepNode::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.0036765f, 0.3864294f, 0.2501584f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FLinearColor(0.0036765f, 0.3864294f, 0.2501584f)
```

<a id="sym-188888"></a>

## UDataprepGraphActionStepNode::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 111 · function

```
FText UDataprepGraphActionStepNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 111–115

```
113 Объявляет — static FText DummyTitle;
114 Возвращает DummyTitle
```

<a id="sym-188889"></a>

## UDataprepGraphActionStepNode::DestroyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 117 · function

```
void UDataprepGraphActionStepNode::DestroyNode()
```

AST · строки 117–130

```
119 Если ( DataprepActionAsset )
121   Вызывает Modify()
126   Записывает в DataprepActionAsset значение nullptr
129 Вызывает Super::DestroyNode()
```

<a id="sym-188890"></a>

## UDataprepGraphActionGroupNode::UDataprepGraphActionGroupNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 132 · function

```
UDataprepGraphActionGroupNode::UDataprepGraphActionGroupNode()
```

AST · строки 132–137

```
133 Инициализирует — : ExecutionOrder(INDEX_NONE)
135 Записывает в bCanRenameNode значение false
136 Записывает в NodeTitle значение LOCTEXT("DefaultActionGroupNodeTitle", "Action Group").ToString()
```

<a id="sym-188891"></a>

## UDataprepGraphActionGroupNode::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 139 · function

```
void UDataprepGraphActionGroupNode::Initialize(TWeakObjectPtr<UDataprepAsset> InDataprepAssetPtr,TArray<UDataprepActionAsset * > & InActions,int32 InExecutionOrder)
```

AST · строки 139–153

```
141 Записывает в DataprepAssetPtr значение InDataprepAssetPtr
142 Записывает в Actions значение InActions
143 Записывает в ExecutionOrder значение InExecutionOrder
145 Записывает в NodeWidth значение 0
146 Записывает в NodeHeight значение 0
148 Перебор — for ( UDataprepActionAsset* Action : Actions )
150   Записывает в NodeWidth значение FMath::Max( static_cast<int32>( Action->GetAppearance()->NodeSize.X ), NodeWidth )
151   Записывает в NodeHeight значение FMath::Max( static_cast<int32>( Action->GetAppearance()->NodeSize.Y ), NodeHeight )
```

<a id="sym-188892"></a>

## UDataprepGraphActionGroupNode::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 155 · function

```
FText UDataprepGraphActionGroupNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат FText::FromString с аргументами  NodeTitle . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает FText::FromString( NodeTitle )
```

<a id="sym-188893"></a>

## UDataprepGraphActionGroupNode::ResizeNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 160 · function

```
void UDataprepGraphActionGroupNode::ResizeNode(const FVector2f & NewSize)
```

AST · строки 160–171

```
162 Вызывает DataprepAssetPtr->Modify()
165 Перебор — for ( UDataprepActionAsset* Action : Actions )
167   Вызывает Action->Modify()
168   Вызывает Action->GetAppearance()->Modify()
169   Записывает в Action->GetAppearance()->NodeSize значение NewSize
```

<a id="sym-188894"></a>

## UDataprepGraphActionGroupNode::MakeNameValidator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 173 · function

```
TSharedPtr<class INameValidatorInterface> UDataprepGraphActionGroupNode::MakeNameValidator() const
```

AST · строки 173–177

```
176 Возвращает MakeShareable(new FDummyNameValidator(EValidatorResult::Ok))
```

<a id="sym-188895"></a>

## UDataprepGraphActionGroupNode::GetGroupId

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 179 · function

```
int32 UDataprepGraphActionGroupNode::GetGroupId() const
```

AST · строки 179–186

```
181 Если (Actions.Num() == 0)
183   Возвращает INDEX_NONE
185 Возвращает Actions[0]->GetAppearance()->GroupId
```

<a id="sym-188896"></a>

## UDataprepGraphActionGroupNode::IsGroupEnabled

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.cpp, строка 188 · function

```
bool UDataprepGraphActionGroupNode::IsGroupEnabled() const
```

AST · строки 188–195

```
190 Если (Actions.Num() == 0)
192   Возвращает true
194 Возвращает Actions[0]->GetAppearance()->bGroupIsEnabled
```

<a id="sym-188897"></a>

## UDataprepGraphActionStepNode::UDataprepGraphActionStepNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 25 · prototype

```
UDataprepGraphActionStepNode::UDataprepGraphActionStepNode()
```

[Разбор связанной реализации](symbols-0189.md#sym-188884)

<a id="sym-188898"></a>

## UDataprepGraphActionStepNode::GetNodeTitleColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 28 · prototype

```
FLinearColor UDataprepGraphActionStepNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188887)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-188899"></a>

## UDataprepGraphActionStepNode::ShowPaletteIconOnNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 29 · function

```
bool UDataprepGraphActionStepNode::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-188900"></a>

## UDataprepGraphActionStepNode::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 30 · prototype

```
FText UDataprepGraphActionStepNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188888)

<a id="sym-188901"></a>

## UDataprepGraphActionStepNode::DestroyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 31 · prototype

```
void UDataprepGraphActionStepNode::DestroyNode()
```

[Разбор связанной реализации](symbols-0189.md#sym-188889)

<a id="sym-188902"></a>

## UDataprepGraphActionStepNode::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 35 · function

```
void UDataprepGraphActionStepNode::Initialize(UDataprepActionAsset * InDataprepActionAsset,int32 InStepIndex)
```

AST · строки 35–39

```
37 Записывает в DataprepActionAsset значение InDataprepActionAsset
38 Записывает в StepIndex значение InStepIndex
```

<a id="sym-188903"></a>

## UDataprepGraphActionStepNode::GetDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 41 · function

```
const UDataprepActionAsset * UDataprepGraphActionStepNode::GetDataprepActionAsset() const
```

AST · строки 41–41

```
41 Возвращает DataprepActionAsset
```

<a id="sym-188904"></a>

## UDataprepGraphActionStepNode::GetDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 42 · function

```
UDataprepActionAsset * UDataprepGraphActionStepNode::GetDataprepActionAsset()
```

AST · строки 42–42

```
42 Возвращает DataprepActionAsset
```

<a id="sym-188905"></a>

## UDataprepGraphActionStepNode::GetStepIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 44 · function

```
int32 UDataprepGraphActionStepNode::GetStepIndex() const
```

AST · строки 44–44

```
44 Возвращает StepIndex
```

<a id="sym-188906"></a>

## UDataprepGraphActionStepNode::GetDataprepActionStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 46 · prototype

```
const UDataprepActionStep * UDataprepGraphActionStepNode::GetDataprepActionStep() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188885)

<a id="sym-188907"></a>

## UDataprepGraphActionStepNode::GetDataprepActionStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 47 · prototype

```
UDataprepActionStep * UDataprepGraphActionStepNode::GetDataprepActionStep()
```

[Разбор связанной реализации](symbols-0189.md#sym-188886)

<a id="sym-188908"></a>

## UDataprepGraphActionNode::UDataprepGraphActionNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 70 · prototype

```
UDataprepGraphActionNode::UDataprepGraphActionNode()
```

[Разбор связанной реализации](symbols-0189.md#sym-188876)

<a id="sym-188909"></a>

## UDataprepGraphActionNode::GetNodeTitleColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 73 · prototype

```
FLinearColor UDataprepGraphActionNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188878)

Комментарий исходника

```
Begin EdGraphNode interface
```

<a id="sym-188910"></a>

## UDataprepGraphActionNode::ShowPaletteIconOnNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 74 · function

```
bool UDataprepGraphActionNode::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-188911"></a>

## UDataprepGraphActionNode::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 75 · prototype

```
FText UDataprepGraphActionNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188879)

<a id="sym-188912"></a>

## UDataprepGraphActionNode::OnRenameNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 76 · prototype

```
void UDataprepGraphActionNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0189.md#sym-188880)

<a id="sym-188913"></a>

## UDataprepGraphActionNode::DestroyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 77 · prototype

```
void UDataprepGraphActionNode::DestroyNode()
```

[Разбор связанной реализации](symbols-0189.md#sym-188881)

<a id="sym-188914"></a>

## UDataprepGraphActionNode::MakeNameValidator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 78 · prototype

```
TSharedPtr<class INameValidatorInterface> UDataprepGraphActionNode::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188882)

<a id="sym-188915"></a>

## UDataprepGraphActionNode::ResizeNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 79 · prototype

```
void UDataprepGraphActionNode::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-0189.md#sym-188883)

<a id="sym-188916"></a>

## UDataprepGraphActionNode::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 82 · prototype

```
void UDataprepGraphActionNode::Initialize(TWeakObjectPtr<UDataprepAsset> InDataprepAssetPtr,UDataprepActionAsset * InDataprepActionAsset,int32 InExecutionOrder)
```

[Разбор связанной реализации](symbols-0189.md#sym-188877)

<a id="sym-188917"></a>

## UDataprepGraphActionNode::GetDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 84 · function

```
const UDataprepActionAsset * UDataprepGraphActionNode::GetDataprepActionAsset() const
```

AST · строки 84–84

```
84 Возвращает DataprepActionAsset
```

<a id="sym-188918"></a>

## UDataprepGraphActionNode::GetDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 85 · function

```
UDataprepActionAsset * UDataprepGraphActionNode::GetDataprepActionAsset()
```

AST · строки 85–85

```
85 Возвращает DataprepActionAsset
```

<a id="sym-188919"></a>

## UDataprepGraphActionNode::GetExecutionOrder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 87 · function

```
int32 UDataprepGraphActionNode::GetExecutionOrder() const
```

AST · строки 87–87

```
87 Возвращает ExecutionOrder
```

<a id="sym-188920"></a>

## UDataprepGraphActionGroupNode::UDataprepGraphActionGroupNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 109 · prototype

```
UDataprepGraphActionGroupNode::UDataprepGraphActionGroupNode()
```

[Разбор связанной реализации](symbols-0189.md#sym-188890)

<a id="sym-188921"></a>

## UDataprepGraphActionGroupNode::ShowPaletteIconOnNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 112 · function

```
bool UDataprepGraphActionGroupNode::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-188922"></a>

## UDataprepGraphActionGroupNode::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 113 · prototype

```
FText UDataprepGraphActionGroupNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188892)

<a id="sym-188923"></a>

## UDataprepGraphActionGroupNode::MakeNameValidator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 114 · prototype

```
TSharedPtr<class INameValidatorInterface> UDataprepGraphActionGroupNode::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188894)

<a id="sym-188924"></a>

## UDataprepGraphActionGroupNode::ResizeNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 115 · prototype

```
void UDataprepGraphActionGroupNode::ResizeNode(const FVector2f & NewSize)
```

[Разбор связанной реализации](symbols-0189.md#sym-188893)

<a id="sym-188925"></a>

## UDataprepGraphActionGroupNode::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 118 · prototype

```
void UDataprepGraphActionGroupNode::Initialize(TWeakObjectPtr<UDataprepAsset> InDataprepAssetPtr,TArray<UDataprepActionAsset * > & InActions,int32 InExecutionOrder)
```

[Разбор связанной реализации](symbols-0189.md#sym-188891)

<a id="sym-188926"></a>

## UDataprepGraphActionGroupNode::GetExecutionOrder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 120 · function

```
int32 UDataprepGraphActionGroupNode::GetExecutionOrder() const
```

AST · строки 120–120

```
120 Возвращает ExecutionOrder
```

<a id="sym-188927"></a>

## UDataprepGraphActionGroupNode::GetGroupId

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 122 · prototype

```
int32 UDataprepGraphActionGroupNode::GetGroupId() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188895)

<a id="sym-188928"></a>

## UDataprepGraphActionGroupNode::IsGroupEnabled

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 124 · prototype

```
bool UDataprepGraphActionGroupNode::IsGroupEnabled() const
```

[Разбор связанной реализации](symbols-0189.md#sym-188896)

<a id="sym-188929"></a>

## UDataprepGraphActionGroupNode::GetAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 126 · function

```
UDataprepActionAsset * UDataprepGraphActionGroupNode::GetAction(int32 Index) const
```

AST · строки 126–130

```
128 Вызывает check(Index < Actions.Num())
129 Возвращает Actions[Index]
```

<a id="sym-188930"></a>

## UDataprepGraphActionGroupNode::GetDataprepAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 132 · function

```
UDataprepAsset * UDataprepGraphActionGroupNode::GetDataprepAsset()
```

Возвращает результат DataprepAssetPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает DataprepAssetPtr.Get()
```

<a id="sym-188931"></a>

## UDataprepGraphActionGroupNode::GetActionsCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphActionNode.h, строка 137 · function

```
int32 UDataprepGraphActionGroupNode::GetActionsCount() const
```

Возвращает результат Actions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает Actions.Num()
```

<a id="sym-188932"></a>

## UDataprepGraphSchema::GetContextMenuActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphSchema.h, строка 17 · function

```
void UDataprepGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-188933"></a>

## UDataprepGraphSchema::GetParentContextMenuName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepGraph/DataprepGraphSchema.h, строка 18 · function

```
FName UDataprepGraphSchema::GetParentContextMenuName() const
```

AST · строки 18–18

```
18 Возвращает NAME_None
```

<a id="sym-188934"></a>

## DataprepSnapshotUtil::FSnapshotWriter::FSnapshotWriter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 53 · function

```
DataprepSnapshotUtil::FSnapshotWriter::FSnapshotWriter(FSnapshotBuffer & InBytes,bool bIsPersistent=false,bool bSetOffset=false,const FName InArchiveName=NAME_None)
```

AST · строки 53–64

```
54 Инициализирует — : FMemoryArchive() , Bytes(InBytes) , ArchiveName(InArchiveName)
58 Вызывает this->SetIsSaving(true)
59 Вызывает this->SetIsPersistent(bIsPersistent)
60 Если (bSetOffset)
62   Записывает в Offset значение InBytes.Num()
```

<a id="sym-188935"></a>

## DataprepSnapshotUtil::FSnapshotWriter::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 66 · function

```
void DataprepSnapshotUtil::FSnapshotWriter::Serialize(void * Data,int64 Num)
```

AST · строки 66–82

```
68 Объявляет — const int64 NumBytesToAdd = Offset + Num - Bytes.Num();
69 Если ( NumBytesToAdd > 0 )
71   Объявляет — const int64 NewArrayCount = Bytes.Num() + NumBytesToAdd;
72   Вызывает Bytes.AddUninitialized( NumBytesToAdd )
75 Вызывает check((Offset + Num) <= Bytes.Num())
77 Если ( Num )
79   Вызывает FMemory::Memcpy( &Bytes[Offset], Data, Num )
80   Обновляет Offset операцией += с Num
```

<a id="sym-188936"></a>

## DataprepSnapshotUtil::FSnapshotWriter::GetArchiveName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 89 · function

```
FString DataprepSnapshotUtil::FSnapshotWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FSnapshotWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает TEXT("FSnapshotWriter")
```

<a id="sym-188937"></a>

## DataprepSnapshotUtil::FSnapshotWriter::TotalSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 91 · function

```
int64 DataprepSnapshotUtil::FSnapshotWriter::TotalSize()
```

Возвращает результат Bytes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Bytes.Num()
```

<a id="sym-188938"></a>

## DataprepSnapshotUtil::FSnapshotReader::GetArchiveName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 113 · function

```
FString DataprepSnapshotUtil::FSnapshotReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FSnapshotReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает TEXT("FSnapshotReader")
```

<a id="sym-188939"></a>

## DataprepSnapshotUtil::FSnapshotReader::TotalSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 118 · function

```
int64 DataprepSnapshotUtil::FSnapshotReader::TotalSize()
```

AST · строки 118–121

```
120 Возвращает FMath::Min(Bytes.Num(), LimitSize)
```

<a id="sym-188940"></a>

## DataprepSnapshotUtil::FSnapshotReader::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 123 · function

```
void DataprepSnapshotUtil::FSnapshotReader::Serialize(void * Data,int64 Num)
```

AST · строки 123–138

```
125 Если (Num && !ArIsError)
128   Если (Offset + Num <= TotalSize())
130     Вызывает FMemory::Memcpy( Data, &Bytes[Offset], Num )
131     Обновляет Offset операцией += с Num
133   Иначе
135     Записывает в ArIsError значение true
```

<a id="sym-188941"></a>

## DataprepSnapshotUtil::FSnapshotReader::FSnapshotReader

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 140 · function

```
DataprepSnapshotUtil::FSnapshotReader::FSnapshotReader(const FSnapshotBuffer & InBytes,bool bIsPersistent=false)
```

AST · строки 140–146

```
141 Инициализирует — : Bytes (InBytes) , LimitSize(INT64_MAX)
144 Вызывает this->SetIsLoading(true)
145 Вызывает this->SetIsPersistent(bIsPersistent)
```

<a id="sym-188942"></a>

## DataprepSnapshotUtil::FSnapshotReader::SetLimitSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 149 · function

```
void DataprepSnapshotUtil::FSnapshotReader::SetLimitSize(int64 NewLimitSize)
```

Выполняет присваивание LimitSize из NewLimitSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в LimitSize значение NewLimitSize
```

<a id="sym-188943"></a>

## DataprepSnapshotUtil::FSnapshotCustomArchive::FSnapshotCustomArchive

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 164 · function

```
DataprepSnapshotUtil::FSnapshotCustomArchive::FSnapshotCustomArchive(FArchive & InInnerArchive)
```

AST · строки 164–169

```
165 Инициализирует — : FObjectAndNameAsStringProxyArchive(InInnerArchive, false)
168 Вызывает SetIsTransacting( true )
```

<a id="sym-188944"></a>

## DataprepSnapshotUtil::FSnapshotCustomArchive::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 171 · function

```
FArchive & DataprepSnapshotUtil::FSnapshotCustomArchive::operator <<(FLazyObjectPtr & Obj)
```

Границы Ctags · строки 171–183

```
175 Если (IsLoading())
178   Вызывает Obj.Reset()
180 Операция — InnerArchive << Obj.GetUniqueID()
182 Возвращает *this
```

<a id="sym-188945"></a>

## DataprepSnapshotUtil::RemoveSnapshotFiles

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 186 · function

```
void DataprepSnapshotUtil::RemoveSnapshotFiles(const FString & RootDir)
```

AST · строки 186–197

```
188 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DataprepSnapshotUtil::RemoveSnapshotFiles)
190 Объявляет — TArray<FString> FileNames;
191 Вызывает IFileManager::Get().FindFiles( FileNames, *RootDir, SnapshotExtension )
192 Перебор — for ( FString& FileName : FileNames )
194   Вызывает IFileManager::Get().Delete( *FPaths::Combine( RootDir, FileName ), false )
```

<a id="sym-188946"></a>

## DataprepSnapshotUtil::BuildAssetFileName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 199 · function

```
FString DataprepSnapshotUtil::BuildAssetFileName(const FString & RootPath,const FString & AssetPath)
```

AST · строки 199–205

```
201 Объявляет — static FString FileNamePrefix( TEXT("stream_") );
203 Объявляет — FString PackageFileName = FileNamePrefix + FString::Printf( TEXT("%08x"), GetTypeHash( AssetPath ) );
204 Возвращает FPaths::ConvertRelativePathToFull( FPaths::Combine( RootPath, PackageFileName ) + SnapshotExtension )
```

<a id="sym-188947"></a>

## DataprepSnapshotUtil::SerializeObject

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 208 · function

```
void DataprepSnapshotUtil::SerializeObject(FSnapshotCustomArchive & Ar,UObject * Object,TArray<UObject * > & SubObjects)
```

AST · строки 208–235

```
210 Объявляет — bool bIsStaticMesh = Cast<UStaticMesh>(Object) != nullptr;
216 Перебор — for(UObject* SubObject : SubObjects)
218   Если (SubObject && (!bIsStaticMesh || !SubObject->HasAnyFlags(RF_DefaultSubObject)))
222     Вызывает Ar.SetIsPersistent(bIsStaticMesh && SubObject->StaticClass()->IsChildOf(UMeshDescriptionBaseBulkData::StaticClass()))
223     Вызывает SubObject->Serialize(Ar)
230 Вызывает Ar.SetIsPersistent(bIsStaticMesh)
231 Вызывает Ar.SetIsTransacting(!bIsStaticMesh)
234 Вызывает Object->Serialize(Ar)
```

<a id="sym-188948"></a>

## DataprepSnapshotUtil::WriteSnapshotData

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 237 · function

```
void DataprepSnapshotUtil::WriteSnapshotData(UObject * Object,FSnapshotBuffer & OutSerializedData)
```

AST · строки 237–380

```
240 Операция — struct FObjectDependencyAnalyzer : public FArchiveUObject { FObjectDependencyAnalyzer(UObject* InSourceObject, const TSet<UObject*>& InValidObjects) : SourceObject( InSourceObject ) , ValidObjects( InValidObjects ) { } virtual FArchive& operator<<(UObject*& Obj) override { if(Obj != nullptr) { // Limit serialization to sub-object of source object if( Obj == SourceObject->GetOuter() || Obj->IsA<UPackage>() || (Obj->HasAnyFlags(RF_Public) && Obj->GetOuter()->IsA<UPackage>())) { return FArchiveUObject::operator<<(Obj); } // Stop serialization when a dependency is found or has been found else if( Obj != SourceObject && !DependentObjects.Contains( Obj ) && ValidObjects.Contains( Obj ) ) { DependentObjects.Add( Obj ); } } return *this; } UObject* SourceObject; const TSet<UObject*>& ValidObjects; TSet<UObject*> DependentObjects; }
271 Объявляет — FSnapshotWriter MemAr(OutSerializedData);
272 Объявляет — FSnapshotCustomArchive Ar(MemAr);
275 Объявляет — TArray< UObject* > SubObjectsArray;
276 Вызывает GetObjectsWithOuter( Object, SubObjectsArray, EGetObjectsFlags::IncludeNestedObjects)
281 Объявляет — TMap< UObject*, TSet<UObject*> > SubObjectDependencyGraph;
282 Вызывает SubObjectDependencyGraph.Reserve( SubObjectsArray.Num() )
284 Перебор — for(UObject* SubObject : SubObjectsArray)
286   Вызывает SubObjectDependencyGraph.Add( SubObject )
290 Объявляет — TSet<UObject*> SubObjectsSet(SubObjectsArray);
291 Перебор — for(UObject* SubObject : SubObjectsArray)
293   Объявляет — FObjectDependencyAnalyzer Analyzer( SubObject, SubObjectsSet );
294   Вызывает SubObject->Serialize( Analyzer )
296   Если (!Analyzer.DependentObjects.IsEmpty())
298     Объявляет — TSet<UObject*>& SubObjectEntry = SubObjectDependencyGraph.FindOrAdd(SubObject);
299     Перебор — for (UObject* DependentObject : Analyzer.DependentObjects)
302       Если (!SubObjectDependencyGraph.Contains(DependentObject))
304         Вызывает SubObjectEntry.Add(DependentObject)
311 Объявляет — int32 Count = SubObjectsArray.Num();
312 Вызывает SubObjectsArray.Empty(Count)
314 Цикл с условием — while(Count != SubObjectsArray.Num())
316   Перебор — for(auto& Entry : SubObjectDependencyGraph)
318     Если (Entry.Value.Num() == 0)
320       Объявляет — UObject* SubObject = Entry.Key;
322       Вызывает SubObjectDependencyGraph.Remove( SubObject )
324       Вызывает SubObjectsArray.Add(SubObject)
326       Объявляет — bool bNoEndlessLoop = SubObjectDependencyGraph.IsEmpty();
327       Перебор — for(auto& SubEntry : SubObjectDependencyGraph)
329         Если (SubEntry.Value.Num() > 0)
331           Вызывает SubEntry.Value.Remove(SubObject)
334         Обновляет bNoEndlessLoop операцией |= с SubEntry.Value.Num() == 0
337       Вызывает ensure(bNoEndlessLoop)
339       Выходит из ближайшего цикла или switch — break;
346 Объявляет — int32 SubObjectsCount = SubObjectsArray.Num();
347 Операция — MemAr << SubObjectsCount
350 Цикл — for (int32 Index = 0; Index < SubObjectsArray.Num(); ++Index)
352   Объявляет — const UObject* SubObject = SubObjectsArray[Index];
354   Объявляет — UClass* SubObjectClass = SubObject->GetClass();
356   Объявляет — FString ClassName = SubObjectClass->GetPathName();
357   Операция — MemAr << ClassName
359   Объявляет — int32 ObjectFlags = SubObject->GetFlags();
360   Операция — MemAr << ObjectFlags
366 Цикл — for (int32 Index = 0; Index < SubObjectsArray.Num(); ++Index)
368   Объявляет — const UObject* SubObject = SubObjectsArray[Index];
370   Объявляет — FSoftObjectPath SoftPath( SubObject->GetOuter() );
372   Объявляет — FString SoftPathString = SoftPath.ToString();
373   Операция — MemAr << SoftPathString
375   Объявляет — FString SubObjectName = SubObject->GetName();
376   Операция — MemAr << SubObjectName
379 Вызывает SerializeObject(Ar, Object, SubObjectsArray)
```

<a id="sym-188949"></a>

## DataprepSnapshotUtil::WriteSnapshotData::FObjectDependencyAnalyzer::FObjectDependencyAnalyzer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 242 · function

```
DataprepSnapshotUtil::WriteSnapshotData::FObjectDependencyAnalyzer::FObjectDependencyAnalyzer(UObject * InSourceObject,const TSet<UObject * > & InValidObjects)
```

AST · строки 242–245

```
243 Инициализирует — : SourceObject( InSourceObject ) , ValidObjects( InValidObjects )
245 Пустое тело функции.
```

<a id="sym-188950"></a>

## DataprepSnapshotUtil::WriteSnapshotData::FObjectDependencyAnalyzer::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 247 · function

```
FArchive & DataprepSnapshotUtil::WriteSnapshotData::FObjectDependencyAnalyzer::operator <<(UObject * & Obj)
```

Границы Ctags · строки 247–264

```
249 Если (Obj != nullptr)
252   Если ( Obj == SourceObject->GetOuter() || Obj->IsA<UPackage>() || (Obj->HasAnyFlags(RF_Public) && Obj->GetOuter()->IsA<UPackage>()))
254     Возвращает FArchiveUObject::operator<<(Obj)
257   Иначе
257     Если ( Obj != SourceObject && !DependentObjects.Contains( Obj ) && ValidObjects.Contains( Obj ) )
259       Вызывает DependentObjects.Add( Obj )
263 Возвращает *this
```

<a id="sym-188951"></a>

## DataprepSnapshotUtil::ReadSnapshotData

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 382 · function

```
void DataprepSnapshotUtil::ReadSnapshotData(UObject * Object,const FSnapshotBuffer & InSerializedData,TMap<FString,UClass * > & InClassesMap,TArray<UObject * > & ObjectsToDelete)
```

AST · строки 382–481

```
384 Объявляет — bool bIsStaticMesh = Cast<UStaticMesh>(Object) != nullptr;
388 Объявляет — auto RemoveDefaultDependencies = [&ObjectsToDelete, bIsStaticMesh](UObject* InObject) { TArray< UObject* > ObjectsWithOuter; GetObjectsWithOuter( InObject, ObjectsWithOuter, EGetObjectsFlags::IncludeNestedObjects); for(UObject* ObjectWithOuter : ObjectsWithOuter) { // Do not delete default sub-objects if (!bIsStaticMesh || !ObjectWithOuter->HasAnyFlags(RF_DefaultSubObject)) { FDataprepCoreUtils::MoveToTransientPackage( ObjectWithOuter ); ObjectsToDelete.Add( ObjectWithOuter ); } } };
404 Вызывает RemoveDefaultDependencies( Object )
406 Объявляет — FSnapshotReader MemAr(InSerializedData);
407 Объявляет — FSnapshotCustomArchive Ar(MemAr);
410 Объявляет — int32 SubObjectsCount = 0;
411 Операция — MemAr << SubObjectsCount
414 Объявляет — TArray< UObject* > SubObjectsArray;
415 Вызывает SubObjectsArray.SetNumZeroed(SubObjectsCount)
418 Объявляет — FString RootName = FGuid::NewGuid().ToString();
420 Цикл — for (int32 Index = 0; Index < SubObjectsArray.Num(); ++Index)
422   Объявляет — FString ClassName;
423   Операция — MemAr << ClassName
425   Объявляет — UClass* SubObjectClass = UClass::TryFindTypeSlow<UClass>(ClassName);
426   Вызывает check( SubObjectClass )
428   Объявляет — int32 ObjectFlags;
429   Операция — MemAr << ObjectFlags
433   Если (bIsStaticMesh && (ObjectFlags & RF_DefaultSubObject))
435     Переходит к следующей итерации — continue;
438   Объявляет — FString SubObjectName = RootName + FString::FromInt(Index);
440   Объявляет — UObject* SubObject = NewObject<UObject>( Object, SubObjectClass, *SubObjectName, EObjectFlags(ObjectFlags) );
441   Записывает в SubObjectsArray[Index] значение SubObject
443   Вызывает RemoveDefaultDependencies( SubObject )
448 Цикл — for(int32 Index = 0; Index < SubObjectsArray.Num(); ++Index)
450   Объявляет — FString SoftPathString;
451   Операция — MemAr << SoftPathString
453   Объявляет — FString SubObjectName;
454   Операция — MemAr << SubObjectName
456   Объявляет — const FSoftObjectPath SoftPath( SoftPathString );
458   Объявляет — UObject* NewOuter = SoftPath.ResolveObject();
459   Вызывает ensure( NewOuter )
461   Если (UObject* SubObject = SubObjectsArray[Index])
463     Если ( NewOuter != SubObject->GetOuter() )
465       Вызывает FDataprepCoreUtils::RenameObject( SubObject, nullptr, NewOuter )
468     Если ( SubObjectName != SubObject->GetName() && SubObject->Rename( *SubObjectName, nullptr, REN_Test ))
470       Вызывает FDataprepCoreUtils::RenameObject( SubObject, *SubObjectName )
475 Вызывает SerializeObject(Ar, Object, SubObjectsArray)
477 Если (UTexture* Texture = Cast<UTexture>(Object))
479   Вызывает Texture->UpdateResource()
```

<a id="sym-188952"></a>

## DataprepSnapshotUtil::ReadSnapshotData::__anonea9d27500102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 389 · function

```
DataprepSnapshotUtil::ReadSnapshotData::__anonea9d27500102(UObject* InObject)
```

Лямбда AST · строки 389–402

```
388 Захват лямбды — [&ObjectsToDelete, bIsStaticMesh]
390 Объявляет — TArray< UObject* > ObjectsWithOuter;
391 Вызывает GetObjectsWithOuter( InObject, ObjectsWithOuter, EGetObjectsFlags::IncludeNestedObjects)
393 Перебор — for(UObject* ObjectWithOuter : ObjectsWithOuter)
396   Если (!bIsStaticMesh || !ObjectWithOuter->HasAnyFlags(RF_DefaultSubObject))
398     Вызывает FDataprepCoreUtils::MoveToTransientPackage( ObjectWithOuter )
399     Вызывает ObjectsToDelete.Add( ObjectWithOuter )
```

<a id="sym-188953"></a>

## FDataprepExportObjectInnerContext::FDataprepExportObjectInnerContext

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 487 · function

```
FDataprepExportObjectInnerContext::FDataprepExportObjectInnerContext(UWorld * World)
```

AST · строки 487–540

```
489 Инициализирует — : FExportObjectInnerContext(false)
492 Цикл — for ( TObjectIterator<UObject> It; It ; ++It )
494   Объявляет — UObject* InnerObj = *It;
495   Объявляет — UObject* OuterObj = InnerObj->GetOuter();
498   Объявляет — bool bObjectMustBeCopied = false;
500   Объявляет — UObject* TestParent = OuterObj;
501   Цикл с условием — while (TestParent)
503     Объявляет — AActor* TestParentAsActor = Cast<AActor>(TestParent);
505     Объявляет — const bool bIsValidActor = IsValid(TestParentAsActor) && TestParentAsActor->GetWorld() == World && TestParentAsActor->IsEditable() && !TestParentAsActor->IsTemplate() && !FActorEditorUtils::IsABuilderBrush(TestParentAsActor) && !TestParentAsActor->IsA(AWorldSettings::StaticClass());
512     Если ( bIsValidActor )
515       Вызывает SelectedActors.Add(TestParentAsActor)
517       Записывает в bObjectMustBeCopied значение true
518       Выходит из ближайшего цикла или switch — break;
521     Записывает в TestParent значение TestParent->GetOuter()
524   Если (bObjectMustBeCopied)
526     Объявляет — InnerList* Inners = ObjectToInnerMap.Find( OuterObj );
527     Если ( Inners )
530       Вызывает Inners->Add( InnerObj )
532     Иначе
535       Объявляет — InnerList& InnersForOuterObject = ObjectToInnerMap.Add( OuterObj, InnerList() );
536       Вызывает InnersForOuterObject.Add( InnerObj )
```

<a id="sym-188954"></a>

## FDataprepExportObjectInnerContext::IsObjectSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 542 · function

```
bool FDataprepExportObjectInnerContext::IsObjectSelected(const UObject * InObj) const
```

AST · строки 542–546

```
544 Объявляет — const AActor* Actor = Cast<AActor>(InObj);
545 Возвращает Actor && SelectedActors.Contains(Actor)
```

<a id="sym-188955"></a>

## FDataprepExportObjectInnerContext::GetObjectNumber

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 548 · function

```
int32 FDataprepExportObjectInnerContext::GetObjectNumber() const
```

Возвращает результат SelectedActors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает SelectedActors.Num()
```

<a id="sym-188956"></a>

## FDataprepEditor::TakeSnapshot

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 554 · function

```
void FDataprepEditor::TakeSnapshot()
```

AST · строки 554–766

```
556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepEditor::TakeSnapshot)
558 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
559 Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Taking snapshot..." )
561 Объявляет — FScopedSlowTask SlowTask( 100.0f, LOCTEXT("SaveSnapshot_Title", "Creating snapshot of world content ...") );
562 Вызывает SlowTask.MakeDialog(false)
565 Вызывает SlowTask.EnterProgressFrame( 10.0f, LOCTEXT("SaveSnapshot_Cleanup", "Snapshot : Cleaning previous content ...") )
567 Вызывает DataprepSnapshotUtil::RemoveSnapshotFiles( TempDir )
568 Вызывает ContentSnapshot.DataEntries.Empty( Assets.Num() )
569 Вызывает SnapshotClassesMap.Reset()
575 Объявляет — auto GetAssetClassEnum = [&](const UClass* AssetClass) { if (AssetClass->IsChildOf(UStaticMesh::StaticClass())) { return EDataprepAssetClass::EStaticMesh; } else if (AssetClass->IsChildOf(UMaterialFunction::StaticClass())) { return EDataprepAssetClass::EMaterialFunction; } else if (AssetClass->IsChildOf(UMaterialFunctionInstance::StaticClass())) { return EDataprepAssetClass::EMaterialFunctionInstance; } else if (AssetClass->IsChildOf(UMaterial::StaticClass())) { return EDataprepAssetClass::EMaterial; } else if (AssetClass->IsChildOf(UMaterialInstance::StaticClass())) { return EDataprepAssetClass::EMaterialInstance; } else if (AssetClass->IsChildOf(UTexture::StaticClass())) { return EDataprepAssetClass::ETexture; } return EDataprepAssetClass::EOther; };
605 Вызывает Assets.Sort([&](const TWeakObjectPtr<UObject>& A, const TWeakObjectPtr<UObject>& B) { EDataprepAssetClass AValue = A.IsValid() ? GetAssetClassEnum(A->GetClass()) : EDataprepAssetClass::EMaxClasses; EDataprepAssetClass BValue = B.IsValid() ? GetAssetClassEnum(B->GetClass()) : EDataprepAssetClass::EMaxClasses; return AValue < BValue; })
613 Перебор — for( const TWeakObjectPtr<UObject>& AssetPtr : Assets )
615   Если (UObject* AssetObject = AssetPtr.Get())
617     Объявляет — FSoftObjectPath AssetPath( AssetObject );
618     Вызывает ContentSnapshot.DataEntries.Emplace(AssetPath.GetAssetPathString(), AssetObject->GetClass(), AssetObject->GetFlags())
622 Объявляет — TAtomic<bool> bGlobalIsValid(true);
624 Объявляет — FText Message = LOCTEXT("SaveSnapshot_SaveAssets", "Snapshot : Caching assets ...");
625 Вызывает SlowTask.EnterProgressFrame( 40.0f, Message )
627 Объявляет — FScopedSlowTask SlowSaveAssetTask( (float)Assets.Num(), Message );
628 Вызывает SlowSaveAssetTask.MakeDialog(false)
630 Объявляет — TArray<TFuture<bool>> AsyncTasks;
631 Вызывает AsyncTasks.Reserve( Assets.Num() )
633 Перебор — for (TWeakObjectPtr<UObject> AssetObjectPtr : Assets)
635   Вызывает AsyncTasks.Emplace( Async( EAsyncExecution::LargeThreadPool, [this, AssetObjectPtr, &bGlobalIsValid]() { if(UObject* AssetObject = AssetObjectPtr.Get()) { if ( bGlobalIsValid.Load(EMemoryOrder::Relaxed) ) { EObjectFlags ObjectFlags = AssetObject->GetFlags(); AssetObject->ClearFlags(RF_Transient); AssetObject->SetFlags(RF_Public); FSoftObjectPath AssetPath( AssetObject ); const FString AssetPathString = AssetPath.GetAssetPathString(); UE_LOGF( LogDataprepEditor, Verbose, "Saving asset %ls", *AssetPathString ); bool bLocalIsValid = false; // Serialize asset { DataprepSnapshotUtil::FSnapshotBuffer SerializedData; DataprepSnapshotUtil::WriteSnapshotData( AssetObject, SerializedData ); FString AssetFilePath = DataprepSnapshotUtil::BuildAssetFileName( this->TempDir, AssetPathString ); bLocalIsValid = FFileHelper::SaveArrayToFile( SerializedData, *AssetFilePath ); } // Ensure DefaultSubojbect flag persists through the clearing of flags if (AssetObject->HasAllFlags(RF_DefaultSubObject)) { ObjectFlags |= RF_DefaultSubObject; } AssetObject->ClearFlags( RF_AllFlags ); AssetObject->SetFlags( ObjectFlags ); return bLocalIsValid; } else { return false; } } return true; } ) )
687 Цикл — for (int32 Index = 0; Index < AsyncTasks.Num(); ++Index)
689   Если (UObject* AssetObject = Assets[Index].Get())
691     Вызывает SlowSaveAssetTask.EnterProgressFrame()
693     Объявляет — const FSoftObjectPath AssetPath( AssetObject );
694     Объявляет — const FString AssetPathString = AssetPath.GetAssetPathString();
697     Если (!AsyncTasks[Index].Get())
699       Вызывает UE_LOGF( LogDataprepEditor, Log, "Failed to save %ls", *AssetPathString )
701       Записывает в bGlobalIsValid значение false
702       Выходит из ближайшего цикла или switch — break;
704     Иначе
706       Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Asset %ls successfully saved", *AssetPathString )
712 Записывает в ContentSnapshot.bIsValid значение bGlobalIsValid
715 Если (ContentSnapshot.bIsValid)
717   Объявляет — FText Message = LOCTEXT("SaveSnapshot_World", "Snapshot : caching level ...");
718   Вызывает SlowTask.EnterProgressFrame( 50.0f, Message )
719   Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Saving preview world" )
721   Объявляет — FScopedSlowTask SlowSaveAssetTask( (float)PreviewWorld->GetCurrentLevel()->Actors.Num(), Message );
722   Вызывает SlowSaveAssetTask.MakeDialog(false)
724   Вызывает PreviewWorld->ClearFlags(RF_Transient)
727   Объявляет — FStringOutputDevice Ar;
728   Объявляет — uint32 ExportFlags = PPF_DeepCompareInstances | PPF_ExportsNotFullyQualified | PPF_IncludeTransient;
729   Объявляет — const FDataprepExportObjectInnerContext Context( PreviewWorld );
730   Вызывает UExporter::ExportToOutputDevice( &Context, PreviewWorld, nullptr, Ar, TEXT("copy"), 0, ExportFlags)
733   Объявляет — FString PackageFilePath = DataprepSnapshotUtil::BuildAssetFileName( TempDir, GetTransientContentFolder() / SessionID ) + TEXT(".asc");
734   Обновляет ContentSnapshot.bIsValid операцией &= с FFileHelper::SaveStringToFile( Ar, *PackageFilePath )
736   Вызывает PreviewWorld->SetFlags(RF_Transient)
738   Если (ContentSnapshot.bIsValid)
740     Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Level successfully saved" )
742   Иначе
744     Вызывает UE_LOGF( LogDataprepEditor, Warning, "Failed to save level" )
748 Если (!ContentSnapshot.bIsValid)
750   Вызывает DataprepSnapshotUtil::RemoveSnapshotFiles( TempDir )
751   Вызывает ContentSnapshot.DataEntries.Empty()
752   Завершает вызов без значения
755 Вызывает ContentSnapshot.DataEntries.Sort([&](const FSnapshotDataEntry& A, const FSnapshotDataEntry& B) { return GetAssetClassEnum( A.Get<1>() ) < GetAssetClassEnum( B.Get<1>() ); })
761 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
763 Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
764 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
765 Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Snapshot taken in [%d min %.3f s]", ElapsedMin, ElapsedSeconds )
```

<a id="sym-188957"></a>

## FDataprepEditor::TakeSnapshot::__anonea9d27500202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 576 · function

```
FDataprepEditor::TakeSnapshot::__anonea9d27500202(const UClass* AssetClass)
```

Лямбда AST · строки 576–603

```
575 Захват лямбды — [&]
577 Если (AssetClass->IsChildOf(UStaticMesh::StaticClass()))
579   Возвращает EDataprepAssetClass::EStaticMesh
581 Иначе
581   Если (AssetClass->IsChildOf(UMaterialFunction::StaticClass()))
583     Возвращает EDataprepAssetClass::EMaterialFunction
585   Иначе
585     Если (AssetClass->IsChildOf(UMaterialFunctionInstance::StaticClass()))
587       Возвращает EDataprepAssetClass::EMaterialFunctionInstance
589     Иначе
589       Если (AssetClass->IsChildOf(UMaterial::StaticClass()))
591         Возвращает EDataprepAssetClass::EMaterial
593       Иначе
593         Если (AssetClass->IsChildOf(UMaterialInstance::StaticClass()))
595           Возвращает EDataprepAssetClass::EMaterialInstance
597         Иначе
597           Если (AssetClass->IsChildOf(UTexture::StaticClass()))
599             Возвращает EDataprepAssetClass::ETexture
602 Возвращает EDataprepAssetClass::EOther
```

<a id="sym-188958"></a>

## FDataprepEditor::TakeSnapshot::__anonea9d27500302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 606 · function

```
FDataprepEditor::TakeSnapshot::__anonea9d27500302(const TWeakObjectPtr<UObject>& A, const TWeakObjectPtr<UObject>& B)
```

Лямбда AST · строки 606–610

```
605 Захват лямбды — [&]
607 Объявляет — EDataprepAssetClass AValue = A.IsValid() ? GetAssetClassEnum(A->GetClass()) : EDataprepAssetClass::EMaxClasses;
608 Объявляет — EDataprepAssetClass BValue = B.IsValid() ? GetAssetClassEnum(B->GetClass()) : EDataprepAssetClass::EMaxClasses;
609 Возвращает AValue < BValue
```

<a id="sym-188959"></a>

## FDataprepEditor::TakeSnapshot::__anonea9d27500402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 639 · function

```
FDataprepEditor::TakeSnapshot::__anonea9d27500402()
```

Лямбда AST · строки 639–682

```
638 Захват лямбды — [this, AssetObjectPtr, &bGlobalIsValid]
640 Если (UObject* AssetObject = AssetObjectPtr.Get())
642   Если ( bGlobalIsValid.Load(EMemoryOrder::Relaxed) )
644     Объявляет — EObjectFlags ObjectFlags = AssetObject->GetFlags();
645     Вызывает AssetObject->ClearFlags(RF_Transient)
646     Вызывает AssetObject->SetFlags(RF_Public)
648     Объявляет — FSoftObjectPath AssetPath( AssetObject );
649     Объявляет — const FString AssetPathString = AssetPath.GetAssetPathString();
650     Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Saving asset %ls", *AssetPathString )
652     Объявляет — bool bLocalIsValid = false;
656     Объявляет — DataprepSnapshotUtil::FSnapshotBuffer SerializedData;
657     Вызывает DataprepSnapshotUtil::WriteSnapshotData( AssetObject, SerializedData )
659     Объявляет — FString AssetFilePath = DataprepSnapshotUtil::BuildAssetFileName( this->TempDir, AssetPathString );
661     Записывает в bLocalIsValid значение FFileHelper::SaveArrayToFile( SerializedData, *AssetFilePath )
665     Если (AssetObject->HasAllFlags(RF_DefaultSubObject))
667       Обновляет ObjectFlags операцией |= с RF_DefaultSubObject
670     Вызывает AssetObject->ClearFlags( RF_AllFlags )
671     Вызывает AssetObject->SetFlags( ObjectFlags )
673     Возвращает bLocalIsValid
675   Иначе
677     Возвращает false
681 Возвращает true
```

<a id="sym-188960"></a>

## FDataprepEditor::TakeSnapshot::__anonea9d27500502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 756 · function

```
FDataprepEditor::TakeSnapshot::__anonea9d27500502(const FSnapshotDataEntry& A, const FSnapshotDataEntry& B)
```

Лямбда AST · строки 756–758

```
755 Захват лямбды — [&]
757 Возвращает GetAssetClassEnum( A.Get<1>() ) < GetAssetClassEnum( B.Get<1>() )
```

<a id="sym-188961"></a>

## FDataprepEditor::RestoreFromSnapshot

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepSnapshot.cpp, строка 768 · function

```
void FDataprepEditor::RestoreFromSnapshot(bool bUpdateViewport)
```

AST · строки 768–933

```
771 Если ( !ContentSnapshot.bIsValid )
773   Вызывает UE_LOGF( LogDataprepEditor, Log, "Snapshot is invalid. Running the producers..." )
774   Вызывает OnBuildWorld()
775   Завершает вызов без значения
778 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepEditor::RestoreFromSnapshot)
782 Вызывает CleanPreviewWorld()
783 Вызывает Assets.Reset(ContentSnapshot.DataEntries.Num())
786 Объявляет — FScopedSlowTask SlowTask( 100.0f, LOCTEXT("RestoreFromSnapshot_Title", "Restoring world initial content ...") );
787 Вызывает SlowTask.MakeDialog(false)
789 Объявляет — uint64 StartTime = FPlatformTime::Cycles64();
790 Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Restoring snapshot..." )
792 Объявляет — TMap<FString, UPackage*> PackagesCreated;
793 Вызывает PackagesCreated.Reserve(ContentSnapshot.DataEntries.Num())
795 Объявляет — UPackage* RootPackage = NewObject< UPackage >( nullptr, *GetTransientContentFolder(), RF_Transient );
796 Вызывает RootPackage->FullyLoad()
798 Объявляет — uint32 PortFlags = PPF_DeepCompareInstances | PPF_ExportsNotFullyQualified | PPF_IncludeTransient | PPF_Copy;
799 Объявляет — TArray<UObject*> ObjectsToDelete;
801 Вызывает SlowTask.EnterProgressFrame( 40.0f, LOCTEXT("RestoreFromSnapshot_Assets", "Restoring assets ...") )
803 Объявляет — TArray<UMaterialInterface*> MaterialInterfaces;
805 Объявляет — FScopedSlowTask SubSlowTask( ContentSnapshot.DataEntries.Num(), LOCTEXT("RestoreFromSnapshot_Assets", "Restoring assets ...") );
806 Вызывает SubSlowTask.MakeDialog(false)
808 Перебор — for (FSnapshotDataEntry& DataEntry : ContentSnapshot.DataEntries)
810   Объявляет — const FSoftObjectPath ObjectPath( DataEntry.Get<0>() );
811   Объявляет — const FString PackageToLoadPath = ObjectPath.GetLongPackageName();
812   Объявляет — const FString AssetName = ObjectPath.GetAssetName();
814   Вызывает SubSlowTask.EnterProgressFrame( 1.0f, FText::Format( LOCTEXT("RestoreFromSnapshot_OneAsset", "Restoring asset {0}"), FText::FromString( ObjectPath.GetAssetName() ) ) )
815   Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Loading asset %ls", *ObjectPath.GetAssetPathString() )
817   Если (PackagesCreated.Find(PackageToLoadPath) == nullptr)
819     Объявляет — UPackage* PackageCreated = NewObject< UPackage >( nullptr, *PackageToLoadPath, RF_Transient );
820     Вызывает PackageCreated->FullyLoad()
821     Вызывает PackageCreated->MarkPackageDirty()
823     Вызывает PackagesCreated.Add( PackageToLoadPath, PackageCreated )
827   Объявляет — UPackage* Package = PackagesCreated[PackageToLoadPath];
828   Объявляет — UObject* Asset = NewObject<UObject>( Package, DataEntry.Get<1>(), *AssetName, DataEntry.Get<2>() );
831   Объявляет — DataprepSnapshotUtil::FSnapshotBuffer SerializedData;
832   Объявляет — FString AssetFilePath = DataprepSnapshotUtil::BuildAssetFileName( TempDir, ObjectPath.GetAssetPathString() );
833   Если (FFileHelper::LoadFileToArray(SerializedData, *AssetFilePath))
835     Вызывает DataprepSnapshotUtil::ReadSnapshotData( Asset, SerializedData, SnapshotClassesMap, ObjectsToDelete )
837   Иначе
839     Вызывает UE_LOGF( LogDataprepEditor, Error, "Failed to restore asset %ls", *ObjectPath.GetAssetPathString() )
843   Вызывает Assets.Add( Asset )
845   Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Asset %ls loaded", *ObjectPath.GetAssetPathString() )
848 Вызывает FDataprepCoreUtils::PurgeObjects( MoveTemp( ObjectsToDelete ) )
853 Объявляет — TArray<bool> AssetFlags;
854 Вызывает AssetFlags.AddDefaulted( Assets.Num() )
856 Цикл — for(int32 Index = 0; Index < Assets.Num(); ++Index)
858   Если ( UObject* Asset = Assets[Index].Get() )
860     Записывает в AssetFlags[Index] значение bool(Asset->GetFlags() & RF_Public)
861     Вызывает Asset->SetFlags( RF_Public )
865 Вызывает SlowTask.EnterProgressFrame( 60.0f, LOCTEXT("RestoreFromSnapshot_Level", "Restoring level ...") )
868 Объявляет — ULevel* WorldLevel = PreviewWorld->GetCurrentLevel();
870 Объявляет — FString PackageFilePath = DataprepSnapshotUtil::BuildAssetFileName( TempDir, GetTransientContentFolder() / SessionID ) + TEXT(".asc");
871 Объявляет — const bool bBSPAutoUpdate = GetDefault<ULevelEditorMiscSettings>()->bBSPAutoUpdate;
872 Записывает в GetMutableDefault<ULevelEditorMiscSettings>()->bBSPAutoUpdate значение false
875 Объявляет — FString FileBuffer;
876 Вызывает verify( FFileHelper::LoadFileToString(FileBuffer, *PackageFilePath) )
879 Объявляет — UWorld* PrevGWorld = GWorld;
880 Записывает в GWorld значение PreviewWorld
883 Объявляет — TGuardValue<decltype(GEditor->Trans)> NormalTransactor( GEditor->Trans, nullptr );
886 Объявляет — ELogVerbosity::Type PrevLogExecVerbosity = LogExec.GetVerbosity();
887 Вызывает LogExec.SetVerbosity( ELogVerbosity::Error )
890 Объявляет — TGuardValue<bool> EdSelectionLock( GEdSelectionLock, true );
892 Объявляет — const TCHAR* Paste = *FileBuffer;
893 Объявляет — ULevelFactory* Factory = NewObject<ULevelFactory>();
894 Вызывает Factory->FactoryCreateText( ULevel::StaticClass(), WorldLevel, WorldLevel->GetFName(), RF_Transactional, NULL, TEXT("paste"), Paste, Paste + FileBuffer.Len(), GWarn )
897 Вызывает LogExec.SetVerbosity( PrevLogExecVerbosity )
900 Записывает в GetMutableDefault<ULevelEditorMiscSettings>()->bBSPAutoUpdate значение bBSPAutoUpdate
903 Записывает в GWorld значение PrevGWorld
905 Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Level loaded" )
908 Цикл — for(int32 Index = 0; Index < Assets.Num(); ++Index)
910   Если ( UObject* Asset = Assets[Index].Get() )
912     Если ( !AssetFlags[Index] )
914       Вызывает Asset->ClearFlags( RF_Public )
920 Объявляет — TSharedPtr< IDataprepProgressReporter > ProgressReporter( new FDataprepCoreUtils::FDataprepProgressUIReporter() );
921 Вызывает FDataprepCoreUtils::BuildAssets( Assets, ProgressReporter )
925 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
927 Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
928 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
929 Вызывает UE_LOGF( LogDataprepEditor, Verbose, "Preview world restored in [%d min %.3f s]", ElapsedMin, ElapsedSeconds )
932 Вызывает UpdatePreviewPanels( bUpdateViewport )
```

<a id="sym-188962"></a>

## DataprepStatsGenerator::DataprepStatsGenerator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 39 · function

```
DataprepStatsGenerator::DataprepStatsGenerator(UWorld * InWorld)
```

AST · строки 39–42

```
39 Инициализирует — : World(InWorld)
41 Вызывает check(World)
```

<a id="sym-188963"></a>

## DataprepStatsGenerator::GenerateStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 44 · function

```
FDataprepStats DataprepStatsGenerator::GenerateStats()
```

AST · строки 44–89

```
47 Записывает в Stats значение FDataprepStats{}
49 Вызывает Textures.Empty()
50 Вызывает Materials.Empty()
51 Вызывает Meshes.Empty()
52 Вызывает SkeletalMeshes.Empty()
53 Вызывает Actors.Empty()
54 Вызывает Lights.Empty()
56 Вызывает BuildReferencingData()
58 Цикл — for (int32 RefIndex = 0; RefIndex < Referencers.Num(); RefIndex++)
60   Объявляет — const TSet<UObject*> &AssetList = Referencers[RefIndex].AssetList;
63   Цикл — for(TSet<UObject*>::TConstIterator SetIt(AssetList); SetIt; ++SetIt)
65     Объявляет — UObject* Asset = *SetIt;
67     Если (UTexture* CurrentTexture = Cast<UTexture>(Asset))
69       Если (IsTextureValidForStats(CurrentTexture))
71         Вызывает RegisterTexture(CurrentTexture, RefIndex)
74     Иначе
74       Если (UPrimitiveComponent* ReferencedComponent = Cast<UPrimitiveComponent>(Asset))
76         Вызывает RegisterComponent(ReferencedComponent, RefIndex)
81 Вызывает Stats.Set(FDataprepStats::StatNameActors, Actors.Num())
82 Вызывает Stats.Set(FDataprepStats::StatNameLights, Lights.Num())
83 Вызывает Stats.Set(FDataprepStats::StatNameMaterials, Materials.Num())
84 Вызывает Stats.Set(FDataprepStats::StatNameMeshes, Meshes.Num())
85 Вызывает Stats.Set(FDataprepStats::StatNameSkeletalMeshes, SkeletalMeshes.Num())
86 Вызывает Stats.Set(FDataprepStats::StatNameTextures, Textures.Num())
88 Возвращает Stats
```

<a id="sym-188964"></a>

## DataprepStatsGenerator::GetWorldActors

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 103 · function

```
void DataprepStatsGenerator::GetWorldActors()
```

AST · строки 103–120

```
105 Вызывает Actors.Empty(Actors.Num())
107 Перебор — for (ULevel* Level : World->GetLevels())
109   Перебор — for (AActor* Actor : Level->Actors)
111     Объявляет — const bool bIsValidActor = IsValid(Actor);
113     Если (bIsValidActor)
115       Вызывает Stats.AddCount(FDataprepStats::StatNameActorComponents, Actor->GetComponents().Num())
116       Вызывает Actors.Add( Actor )
```

<a id="sym-188965"></a>

## DataprepStatsGenerator::IsTextureValidForStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 122 · function

```
bool DataprepStatsGenerator::IsTextureValidForStats(const UTexture * Texture)
```

AST · строки 122–125

```
124 Возвращает Texture && (Texture->IsA( UTexture2D::StaticClass() ) || Texture->IsA( UTextureCube::StaticClass() ) )
```

<a id="sym-188966"></a>

## DataprepStatsGenerator::BuildReferencingData

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 127 · function

```
void DataprepStatsGenerator::BuildReferencingData()
```

AST · строки 127–186

```
131 Объявляет — TSet<UObject*> BspMats;
133 Цикл — for (int32 Index = 0; Index < World->GetModel()->Surfs.Num(); Index++)
136   Если (World->GetModel()->Surfs[Index].Material != NULL)
138     Вызывает BspMats.Add(World->GetModel()->Surfs[Index].Material)
142 Если (BspMats.Num() > 0)
144   Объявляет — FReferencedAssets* Referencer = new(Referencers) FReferencedAssets(World->GetModel());
147   Записывает в Referencer->AssetList значение BspMats
148   Вызывает ReferenceGraph.Add(World->GetModel(), ObjectPtrWrap(BspMats))
152 Если (World->GetOutermost() == GetTransientPackage())
155   Вызывает IgnorePackages.Remove(GetTransientPackage())
159 Объявляет — const int32 MaxRecursionDepth = 0;
162 Цикл — for (FThreadSafeObjectIterator It; It; ++It)
165   Если ( ShouldSearchForAssets(*It, ObjectPtrDecay(IgnoreClasses), ObjectPtrDecay(IgnorePackages), false) )
167     Вызывает It->Mark(OBJECTMARK_TagExp)
169   Иначе
171     Вызывает It->UnMark(OBJECTMARK_TagExp)
176 Вызывает GetWorldActors()
178 Перебор — for( AActor* Actor : Actors )
181   Объявляет — FReferencedAssets* Referencer = new(Referencers) FReferencedAssets(Actor);
184   Вызывает FFindAssetsArchive(Actor, Referencer->AssetList, &ReferenceGraph, MaxRecursionDepth, false, false)
```

<a id="sym-188967"></a>

## DataprepStatsGenerator::GetWorldLights

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 188 · function

```
void DataprepStatsGenerator::GetWorldLights()
```

AST · строки 188–204

```
190 Цикл — for (TObjectIterator<ULightComponent> LightIt; LightIt; ++LightIt)
192   Объявляет — ULightComponent* const Light = *LightIt;
194   Объявляет — const bool bLightIsInWorld = Light->GetOwner() && !Light->GetOwner()->HasAnyFlags(RF_ClassDefaultObject) && World->ContainsActor(Light->GetOwner());
195   Если (bLightIsInWorld)
197     Если (Light->HasStaticLighting() || Light->HasStaticShadowing())
200       Вызывает Lights.Add(Light)
```

<a id="sym-188968"></a>

## DataprepStatsGenerator::RegisterMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 206 · function

```
void DataprepStatsGenerator::RegisterMaterial(const UMaterialInterface * InMaterial,int InReferencerIndex)
```

AST · строки 206–222

```
208 Объявляет — TArray<UTexture*> UsedTextures;
210 Вызывает InMaterial->GetUsedTextures(UsedTextures, GetCurrentMaterialQualityLevelChecked())
211 Цикл — for (int32 TextureIndex = 0; TextureIndex < UsedTextures.Num(); TextureIndex++)
213   Объявляет — UTexture* CurrentUsedTexture = UsedTextures[TextureIndex];
215   Если (IsTextureValidForStats(CurrentUsedTexture))
217     Вызывает RegisterTexture(CurrentUsedTexture, InReferencerIndex)
221 Вызывает Materials.Add(InMaterial)
```

<a id="sym-188969"></a>

## DataprepStatsGenerator::RegisterTexture

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 224 · function

```
void DataprepStatsGenerator::RegisterTexture(const UTexture * InTexture,int InReferencerIndex)
```

AST · строки 224–234

```
226 Объявляет — const UTexture2D* Texture2D = Cast<const UTexture2D>(InTexture);
227 Если (Texture2D)
229   Вызывает Stats.Set(FDataprepStats::StatNameTextureSize, FMath::Max(Stats.Get(FDataprepStats::StatNameTextureSize), FMath::Max(Texture2D->GetSizeX(), Texture2D->GetSizeY())))
233 Вызывает Textures.Add(InTexture)
```

<a id="sym-188970"></a>

## DataprepStatsGenerator::RegisterComponent

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 236 · function

```
void DataprepStatsGenerator::RegisterComponent(UPrimitiveComponent * InComponent,int InReferencerIndex)
```

AST · строки 236–330

```
239 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
240 Вызывает InComponent->GetUsedMaterials(UsedMaterials)
241 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < UsedMaterials.Num(); MaterialIndex++)
244   Объявляет — const UMaterialInterface* CurrentMaterial = UsedMaterials[MaterialIndex];
245   Если (CurrentMaterial)
247     Вызывает RegisterMaterial(CurrentMaterial, InReferencerIndex)
252 Если ( InComponent->HasAnyFlags( RF_Transient ) )
254   Завершает вызов без значения
258 Если (InComponent->GetOuter() && InComponent->GetOuter()->IsTemplate())
260   Завершает вызов без значения
263 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InComponent);
264 Объявляет — UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(InComponent);
265 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InComponent);
266 Объявляет — ULandscapeComponent* LandscapeComponent = Cast<ULandscapeComponent>(InComponent);
270 Если (InComponent->GetWorld() == World && IsValidChecked(InComponent))
272   Если ( StaticMeshComponent )
274     Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
276     Если ( StaticMesh && StaticMesh->GetRenderData())
278       Вызывает Meshes.Add(StaticMesh)
280       Объявляет — FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
282       Цикл — for (int32 SectionIndex = 0; SectionIndex < RenderData->LODResources[0].Sections.Num(); SectionIndex++ )
284         Объявляет — const FStaticMeshSection& StaticMeshSection = RenderData->LODResources[0].Sections[SectionIndex];
285         Вызывает Stats.AddCount(FDataprepStats::StatNameTriangles, StaticMeshSection.NumTriangles)
286         Вызывает Stats.AddCount(FDataprepStats::StatNameVertices, RenderData->LODResources[0].GetNumVertices())
289       Если (StaticMesh->IsNaniteEnabled() && StaticMesh->HasValidNaniteData())
291         Объявляет — const Nanite::FResources& Resources = *StaticMesh->GetRenderData()->NaniteResourcesPtr.Get();
292         Если (Resources.RootData.Num() > 0)
294           Вызывает Stats.AddCount(FDataprepStats::StatNameNaniteTriangles, Resources.NumInputTriangles)
295           Вызывает Stats.AddCount(FDataprepStats::StatNameNaniteVertices, Resources.NumInputVertices)
300   Иначе
300     Если ( SkeletalMeshComponent )
302       Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
303       Если ( SkeletalMesh )
305         Вызывает SkeletalMeshes.Add(SkeletalMesh)
307         Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = SkeletalMesh->GetResourceForRendering();
308         Если (SkelMeshRenderData->LODRenderData.Num())
310           Объявляет — const FSkeletalMeshLODRenderData& BaseLOD = SkelMeshRenderData->LODRenderData[0];
311           Цикл — for( int32 SectionIndex=0; SectionIndex<BaseLOD.RenderSections.Num(); SectionIndex++ )
313             Объявляет — const FSkelMeshRenderSection& Section = BaseLOD.RenderSections[SectionIndex];
314             Вызывает Stats.AddCount(FDataprepStats::StatNameTriangles, Section.NumVertices)
315             Вызывает Stats.AddCount(FDataprepStats::StatNameVertices, Section.NumVertices)
320     Иначе
320       Если (LandscapeComponent)
322         Объявляет — TSet<UTexture2D*> UniqueTextures;
323         Цикл — for (auto ItComponents = LandscapeComponent->GetLandscapeProxy()->LandscapeComponents.CreateConstIterator(); ItComponents; ++ItComponents)
325           Объявляет — const ULandscapeComponent* CurrentComponent = *ItComponents;
326           Вызывает Stats.AddCount(FDataprepStats::StatNameTriangles, FMath::Square(CurrentComponent->ComponentSizeQuads) * 2)
```

<a id="sym-188971"></a>

## FDataprepStats::GenerateWorldStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.cpp, строка 333 · function

```
TSharedPtr<FDataprepStats> FDataprepStats::GenerateWorldStats(UWorld * InWorld)
```

AST · строки 333–339

```
335 Объявляет — TSharedPtr<FDataprepStats> Result = MakeShared<FDataprepStats>();
336 Объявляет — DataprepStatsGenerator Gen(InWorld);
337 Записывает в *Result значение Gen.GenerateStats()
338 Возвращает Result
```

<a id="sym-188972"></a>

## FDataprepStats::GenerateWorldStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.h, строка 25 · prototype

```
TSharedPtr<FDataprepStats> FDataprepStats::GenerateWorldStats(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0189.md#sym-188971)

<a id="sym-188973"></a>

## FDataprepStats::FDataprepStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.h, строка 27 · function

```
FDataprepStats::FDataprepStats()
```

AST · строки 27–41

```
29 Вызывает StatsMap.Add(StatNameTriangles, 0)
30 Вызывает StatsMap.Add(StatNameVertices, 0)
31 Вызывает StatsMap.Add(StatNameNaniteTriangles, 0)
32 Вызывает StatsMap.Add(StatNameNaniteVertices, 0)
33 Вызывает StatsMap.Add(StatNameTextures, 0)
34 Вызывает StatsMap.Add(StatNameTextureSize, 0)
35 Вызывает StatsMap.Add(StatNameMeshes, 0)
36 Вызывает StatsMap.Add(StatNameSkeletalMeshes, 0)
37 Вызывает StatsMap.Add(StatNameMaterials, 0)
38 Вызывает StatsMap.Add(StatNameLights, 0)
39 Вызывает StatsMap.Add(StatNameActors, 0)
40 Вызывает StatsMap.Add(StatNameActorComponents, 0)
```

<a id="sym-188974"></a>

## FDataprepStats::Set

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.h, строка 43 · function

```
void FDataprepStats::Set(const FName InStatName,int32 InValue)
```

AST · строки 43–47

```
45 Вызывает check(StatsMap.Contains(InStatName))
46 Записывает в StatsMap[InStatName] значение InValue
```

<a id="sym-188975"></a>

## FDataprepStats::Get

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.h, строка 49 · function

```
int32 FDataprepStats::Get(const FName InStatName) const
```

AST · строки 49–56

```
51 Если (!StatsMap.Contains(InStatName))
53   Возвращает 0
55 Возвращает StatsMap[InStatName]
```

<a id="sym-188976"></a>

## FDataprepStats::GetMap

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.h, строка 58 · function

```
const TMap<FName,int32> & FDataprepStats::GetMap() const
```

Границы Ctags · строки 58–61

```
60 Возвращает StatsMap
```

<a id="sym-188977"></a>

## FDataprepStats::AddCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/DataprepStats.h, строка 63 · function

```
void FDataprepStats::AddCount(const FName InStatName,int32 InValue)
```

AST · строки 63–67

```
65 Вызывает check(StatsMap.Contains(InStatName))
66 Обновляет StatsMap[InStatName] операцией += с InValue
```

<a id="sym-188978"></a>

## FDataprepPreviewAssetColumn::FDataprepPreviewAssetColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.cpp, строка 13 · function

```
FDataprepPreviewAssetColumn::FDataprepPreviewAssetColumn(const TSharedRef<FDataprepPreviewSystem> & InPreviewSystem)
```

AST · строки 13–17

```
14 Инициализирует — : AssetPreviewWidget::IAssetPreviewColumn() , PreviewSystem( InPreviewSystem )
16 Пустое тело функции.
```

<a id="sym-188979"></a>

## FDataprepPreviewAssetColumn::ConstructHeaderRowColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.cpp, строка 19 · function

```
SHeaderRow::FColumn::FArguments FDataprepPreviewAssetColumn::ConstructHeaderRowColumn(const TSharedRef<AssetPreviewWidget::SAssetsPreviewWidget> & PreviewWidget)
```

AST · строки 19–28

```
21 Записывает в PreviewWidgetWeakPtr значение PreviewWidget
22 Вызывает PreviewSystem->GetOnPreviewIsDoneProcessing().AddSP( this, &FDataprepPreviewAssetColumn::OnPreviewSystemIsDoneProcessing )
24 Возвращает SHeaderRow::Column( GetColumnID() ) .DefaultLabel( LOCTEXT("Preview_HeaderText", "Preview") ) .DefaultTooltip( LOCTEXT("Preview_HeaderTooltip", "Show the result of the current preview.") ) .FillWidth( 5.0f )
```

<a id="sym-188980"></a>

## FDataprepPreviewAssetColumn::ConstructRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.cpp, строка 30 · function

```
const TSharedRef<SWidget> FDataprepPreviewAssetColumn::ConstructRowWidget(const AssetPreviewWidget::IAssetTreeItemPtr & TreeItem,const STableRow<AssetPreviewWidget::IAssetTreeItemPtr> & Row,const TSharedRef<AssetPreviewWidget::SAssetsPreviewWidget> & PreviewWidget)
```

AST · строки 30–42

```
32 Если ( !TreeItem->IsFolder() )
34   Если ( UObject* Object = static_cast<AssetPreviewWidget::FAssetTreeAssetItem&>( *TreeItem.Get() ).AssetPtr.Get() )
36     Возвращает SNew( SDataprepPreviewRow, PreviewSystem->GetPreviewDataForObject(Object) ) .HighlightText( PreviewWidget, &AssetPreviewWidget::SAssetsPreviewWidget::OnGetHighlightText )
41 Возвращает SNullWidget::NullWidget
```

<a id="sym-188981"></a>

## FDataprepPreviewAssetColumn::PopulateSearchStrings

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.cpp, строка 44 · function

```
void FDataprepPreviewAssetColumn::PopulateSearchStrings(const AssetPreviewWidget::IAssetTreeItemPtr & Item,TArray<FString> & OutSearchStrings,const AssetPreviewWidget::SAssetsPreviewWidget & AssetPreview) const
```

AST · строки 44–53

```
46 Если ( !Item->IsFolder() )
48   Если ( FDataprepPreviewProcessingResult* PreviewData = PreviewSystem->GetPreviewDataForObject( static_cast<AssetPreviewWidget::FAssetTreeAssetItem&>( *Item.Get() ).AssetPtr.Get() ).Get() )
50     Вызывает PreviewData->PopulateSearchStringFromFetchedData( OutSearchStrings )
```

<a id="sym-188982"></a>

## FDataprepPreviewAssetColumn::SortItems

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.cpp, строка 55 · function

```
void FDataprepPreviewAssetColumn::SortItems(TArray<AssetPreviewWidget::IAssetTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 55–104

```
57 Операция — using IItemPtr = AssetPreviewWidget::IAssetTreeItemPtr;
58 Вызывает OutItems.Sort([this, SortMode](const IItemPtr& First, const IItemPtr& Second) { if ( First->IsFolder() || Second->IsFolder() ) { return First->Name < Second->Name; } FDataprepPreviewProcessingResult* FirstPreviewData = PreviewSystem->GetPreviewDataForObject( static_cast<AssetPreviewWidget::FAssetTreeAssetItem&>( *First.Get() ).AssetPtr.Get() ).Get(); FDataprepPreviewProcessingResult* SecondPreviewData = PreviewSystem->GetPreviewDataForObject( static_cast<AssetPreviewWidget::FAssetTreeAssetItem&>( *Second.Get() ).AssetPtr.Get() ).Get(); if ( FirstPreviewData && SecondPreviewData ) { if ( FirstPreviewData->Status == SecondPreviewData->Status && FirstPreviewData->CurrentProcessingIndex == SecondPreviewData->CurrentProcessingIndex ) { EDataprepPreviewResultComparison Comparaison = FirstPreviewData->CompareFetchedDataTo( *SecondPreviewData ); if ( Comparaison != EDataprepPreviewResultComparison::Equal ) { if ( SortMode == EColumnSortMode::Descending ) { return Comparaison == EDataprepPreviewResultComparison::BiggerThan; } return Comparaison == EDataprepPreviewResultComparison::SmallerThan; } } else if ( FirstPreviewData->Status == EDataprepPreviewStatus::Pass ) { return true; } else if ( SecondPreviewData->Status == EDataprepPreviewStatus::Pass) { return false; } else { // Filter by at which index they fail if ( FirstPreviewData->CurrentProcessingIndex != SecondPreviewData->CurrentProcessingIndex ) { return FirstPreviewData->CurrentProcessingIndex > SecondPreviewData->CurrentProcessingIndex; } } } // If all else fail filter by name (always Ascending) return First->Name < Second->Name; })
```

<a id="sym-188983"></a>

## FDataprepPreviewAssetColumn::SortItems::__anon804635a60102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.cpp, строка 59 · function

```
FDataprepPreviewAssetColumn::SortItems::__anon804635a60102(const IItemPtr& First, const IItemPtr& Second)
```

Лямбда AST · строки 59–102

```
58 Захват лямбды — [this, SortMode]
60 Если ( First->IsFolder() || Second->IsFolder() )
62   Возвращает First->Name < Second->Name
65 Объявляет — FDataprepPreviewProcessingResult* FirstPreviewData = PreviewSystem->GetPreviewDataForObject( static_cast<AssetPreviewWidget::FAssetTreeAssetItem&>( *First.Get() ).AssetPtr.Get() ).Get();
66 Объявляет — FDataprepPreviewProcessingResult* SecondPreviewData = PreviewSystem->GetPreviewDataForObject( static_cast<AssetPreviewWidget::FAssetTreeAssetItem&>( *Second.Get() ).AssetPtr.Get() ).Get();
68 Если ( FirstPreviewData && SecondPreviewData )
70   Если ( FirstPreviewData->Status == SecondPreviewData->Status && FirstPreviewData->CurrentProcessingIndex == SecondPreviewData->CurrentProcessingIndex )
72     Объявляет — EDataprepPreviewResultComparison Comparaison = FirstPreviewData->CompareFetchedDataTo( *SecondPreviewData );
73     Если ( Comparaison != EDataprepPreviewResultComparison::Equal )
75       Если ( SortMode == EColumnSortMode::Descending )
77         Возвращает Comparaison == EDataprepPreviewResultComparison::BiggerThan
79       Возвращает Comparaison == EDataprepPreviewResultComparison::SmallerThan
82   Иначе
82     Если ( FirstPreviewData->Status == EDataprepPreviewStatus::Pass )
84       Возвращает true
86     Иначе
86       Если ( SecondPreviewData->Status == EDataprepPreviewStatus::Pass)
88         Возвращает false
90       Иначе
93         Если ( FirstPreviewData->CurrentProcessingIndex != SecondPreviewData->CurrentProcessingIndex )
95           Возвращает FirstPreviewData->CurrentProcessingIndex > SecondPreviewData->CurrentProcessingIndex
101 Возвращает First->Name < Second->Name
```

<a id="sym-188984"></a>

## FDataprepPreviewAssetColumn::OnPreviewSystemIsDoneProcessing

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.cpp, строка 107 · function

```
void FDataprepPreviewAssetColumn::OnPreviewSystemIsDoneProcessing()
```

AST · строки 107–116

```
109 Если (TSharedPtr<AssetPreviewWidget::SAssetsPreviewWidget> PreviewWidget = PreviewWidgetWeakPtr.Pin())
111   Если ( PreviewWidget->GetColumnSortMode( ColumnID ) != EColumnSortMode::None )
113     Вызывает PreviewWidget->RequestSort()
```

<a id="sym-188985"></a>

## FDataprepPreviewAssetColumn::FDataprepPreviewAssetColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.h, строка 13 · prototype

```
FDataprepPreviewAssetColumn::FDataprepPreviewAssetColumn(const TSharedRef<FDataprepPreviewSystem> & InPreviewSystem)
```

[Разбор связанной реализации](symbols-0189.md#sym-188978)

<a id="sym-188986"></a>

## FDataprepPreviewAssetColumn::~FDataprepPreviewAssetColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.h, строка 14 · prototype

```
FDataprepPreviewAssetColumn::~FDataprepPreviewAssetColumn()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-188987"></a>

## FDataprepPreviewAssetColumn::GetCulumnPositionPriorityIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.h, строка 17 · function

```
uint8 FDataprepPreviewAssetColumn::GetCulumnPositionPriorityIndex() const
```

AST · строки 17–20

```
19 Возвращает 60
```

<a id="sym-188988"></a>

## FDataprepPreviewAssetColumn::GetColumnID

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.h, строка 22 · function

```
FName FDataprepPreviewAssetColumn::GetColumnID() const
```

AST · строки 22–25

```
24 Возвращает ColumnID
```

<a id="sym-188989"></a>

## FDataprepPreviewAssetColumn::ConstructHeaderRowColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.h, строка 27 · prototype

```
SHeaderRow::FColumn::FArguments FDataprepPreviewAssetColumn::ConstructHeaderRowColumn(const TSharedRef<AssetPreviewWidget::SAssetsPreviewWidget> & PreviewWidget)
```

[Разбор связанной реализации](symbols-0189.md#sym-188979)

<a id="sym-188990"></a>

## FDataprepPreviewAssetColumn::ConstructRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.h, строка 29 · prototype

```
const TSharedRef<SWidget> FDataprepPreviewAssetColumn::ConstructRowWidget(const AssetPreviewWidget::IAssetTreeItemPtr & TreeItem,const STableRow<AssetPreviewWidget::IAssetTreeItemPtr> & Row,const TSharedRef<AssetPreviewWidget::SAssetsPreviewWidget> & PreviewWidget)
```

[Разбор связанной реализации](symbols-0189.md#sym-188980)

<a id="sym-188991"></a>

## FDataprepPreviewAssetColumn::PopulateSearchStrings

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.h, строка 31 · prototype

```
void FDataprepPreviewAssetColumn::PopulateSearchStrings(const AssetPreviewWidget::IAssetTreeItemPtr & Item,TArray<FString> & OutSearchStrings,const AssetPreviewWidget::SAssetsPreviewWidget & AssetPreview) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188981)

<a id="sym-188992"></a>

## FDataprepPreviewAssetColumn::SortItems

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.h, строка 33 · prototype

```
void FDataprepPreviewAssetColumn::SortItems(TArray<AssetPreviewWidget::IAssetTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188982)

<a id="sym-188993"></a>

## FDataprepPreviewAssetColumn::OnPreviewSystemIsDoneProcessing

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewAssetColumn.h, строка 39 · prototype

```
void FDataprepPreviewAssetColumn::OnPreviewSystemIsDoneProcessing()
```

[Разбор связанной реализации](symbols-0189.md#sym-188984)

Комментарий исходника

```
Request a sort refresh if this column was the one doing the sorting
```

<a id="sym-188994"></a>

## DataprepPreviewOutlinerColumnUtils::GetObjectPtr

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.cpp, строка 18 · function

```
UObject * DataprepPreviewOutlinerColumnUtils::GetObjectPtr(const ISceneOutlinerTreeItem & Item)
```

AST · строки 18–29

```
20 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
22   Возвращает ActorItem->Actor.Get()
24 Иначе
24   Если (const FComponentTreeItem* ComponentItem = Item.CastTo<FComponentTreeItem>())
26     Возвращает ComponentItem->Component.Get()
28 Возвращает nullptr
```

<a id="sym-188995"></a>

## FDataprepPreviewOutlinerColumn::FDataprepPreviewOutlinerColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.cpp, строка 34 · function

```
FDataprepPreviewOutlinerColumn::FDataprepPreviewOutlinerColumn(ISceneOutliner & SceneOutliner,const TSharedRef<FDataprepPreviewSystem> & PreviewData)
```

AST · строки 34–39

```
35 Инициализирует — : ISceneOutlinerColumn() , WeakSceneOutliner( StaticCastSharedRef<ISceneOutliner>( SceneOutliner.AsShared() ) ) , CachedPreviewData( PreviewData )
38 Пустое тело функции.
```

<a id="sym-188996"></a>

## FDataprepPreviewOutlinerColumn::GetColumnID

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.cpp, строка 41 · function

```
FName FDataprepPreviewOutlinerColumn::GetColumnID()
```

AST · строки 41–44

```
43 Возвращает ColumnID
```

<a id="sym-188997"></a>

## FDataprepPreviewOutlinerColumn::ConstructHeaderRowColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.cpp, строка 46 · function

```
SHeaderRow::FColumn::FArguments FDataprepPreviewOutlinerColumn::ConstructHeaderRowColumn()
```

AST · строки 46–54

```
48 Вызывает CachedPreviewData->GetOnPreviewIsDoneProcessing().AddSP( this, &FDataprepPreviewOutlinerColumn::OnPreviewSystemIsDoneProcessing )
50 Возвращает SHeaderRow::Column( GetColumnID() ) .DefaultLabel( LOCTEXT("Preview_HeaderText", "Preview") ) .DefaultTooltip( LOCTEXT("Preview_HeaderTooltip", "Show the result of the current preview.") ) .FillWidth( 5.0f )
```

<a id="sym-188998"></a>

## FDataprepPreviewOutlinerColumn::ConstructRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.cpp, строка 56 · function

```
const TSharedRef<SWidget> FDataprepPreviewOutlinerColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 56–68

```
58 Если ( UObject* Object = DataprepPreviewOutlinerColumnUtils::GetObjectPtr(*TreeItem))
60   Если ( TSharedPtr<ISceneOutliner> SceneOutliner = WeakSceneOutliner.Pin() )
62     Возвращает SNew( SDataprepPreviewRow, CachedPreviewData->GetPreviewDataForObject( Object ) ) .HighlightText( SceneOutliner->GetFilterHighlightText() )
67 Возвращает SNullWidget::NullWidget
```

<a id="sym-188999"></a>

## FDataprepPreviewOutlinerColumn::PopulateSearchStrings

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.cpp, строка 70 · function

```
void FDataprepPreviewOutlinerColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 70–79

```
72 Если (UObject* Object = DataprepPreviewOutlinerColumnUtils::GetObjectPtr(Item))
74   Если ( TSharedPtr<FDataprepPreviewProcessingResult> PreviewResult = CachedPreviewData->GetPreviewDataForObject( Object ) )
76     Вызывает PreviewResult->PopulateSearchStringFromFetchedData( OutSearchStrings )
```

<a id="sym-189000"></a>

## FDataprepPreviewOutlinerColumn::SortItems

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.cpp, строка 81 · function

```
void FDataprepPreviewOutlinerColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 81–137

```
83 Вызывает OutItems.Sort([this, SortMode](const FSceneOutlinerTreeItemPtr& First, const FSceneOutlinerTreeItemPtr& Second) { UObject* FirstObject = DataprepPreviewOutlinerColumnUtils::GetObjectPtr(*First); UObject* SecondObject = DataprepPreviewOutlinerColumnUtils::GetObjectPtr(*Second); if ( FirstObject && SecondObject ) { FDataprepPreviewProcessingResult* FirstPreviewData = CachedPreviewData->GetPreviewDataForObject( FirstObject ).Get(); FDataprepPreviewProcessingResult* SecondPreviewData = CachedPreviewData->GetPreviewDataForObject( SecondObject ).Get(); if ( FirstPreviewData && SecondPreviewData ) { if ( FirstPreviewData->Status == SecondPreviewData->Status && FirstPreviewData->CurrentProcessingIndex == SecondPreviewData->CurrentProcessingIndex ) { EDataprepPreviewResultComparison Comparaison = FirstPreviewData->CompareFetchedDataTo( *SecondPreviewData ); if ( Comparaison != EDataprepPreviewResultComparison::Equal ) { if ( SortMode == EColumnSortMode::Descending ) { return Comparaison == EDataprepPreviewResultComparison::BiggerThan; } return Comparaison == EDataprepPreviewResultComparison::SmallerThan; } } else if ( FirstPreviewData->Status == EDataprepPreviewStatus::Pass ) { return true; } else if ( SecondPreviewData->Status == EDataprepPreviewStatus::Pass ) { return false; } else { // Filter by at which index they fail if ( FirstPreviewData->CurrentProcessingIndex != SecondPreviewData->CurrentProcessingIndex ) { return FirstPreviewData->CurrentProcessingIndex > SecondPreviewData->CurrentProcessingIndex; } } } } // If all else fail filter by name (always Ascending) auto Outliner = WeakSceneOutliner.Pin(); int32 SortPriorityFirst = Outliner->GetTypeSortPriority(*First); int32 SortPrioritySecond = Outliner->GetTypeSortPriority(*Second); if ( SortPriorityFirst != SortPrioritySecond ) { return SortPriorityFirst < SortPrioritySecond; } return First->GetDisplayString() < Second->GetDisplayString(); })
```

