# Записи 987001–988000

[По модулям](README.md) · [Предыдущий том](symbols-0987.md) · [Следующий том](symbols-0989.md)

<a id="sym-987001"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateValues

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 64 · function

```
void TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,int64)> Callback) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 64–67

```
66 Вызывает unimplemented()
```

<a id="sym-987002"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateFloatValues

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 69 · function

```
void TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateFloatValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,double)> Callback) const
```

Границы Ctags · строки 69–94

```
71 Если (Frames.Num() == 0)
73   Завершает вызов без значения
75 Объявляет — int32 FirstFrameIndex = FMath::Max(0, int32(FMath::RoundToZero(IntervalStart / FLoadTimeProfilerProvider::LoaderFrameLength)) - 1);
76 Объявляет — int32 LastFrameIndex = FMath::Min(int32(Frames.Num()) - 1, int32(FMath::RoundToZero(IntervalEnd / FLoadTimeProfilerProvider::LoaderFrameLength)) + 1);
77 Цикл — for (int32 FrameIndex = FirstFrameIndex; FrameIndex <= LastFrameIndex; ++FrameIndex)
79   Объявляет — double Time = (FrameIndex + 0.5) * FLoadTimeProfilerProvider::LoaderFrameLength;
80   Если (bIncludeExternalBounds || (IntervalStart <= Time && Time <= IntervalEnd))
82     Объявляет — const FLoaderFrame& Frame = Frames[FrameIndex];
83     Выбор ветви — switch (Type)
85       Ветка LoaderFrameCounterType_LoaderThroughput
86         Вызывает Callback(Time, double(Frame.HeaderLoadedBytes + Frame.ExportLoadedBytes) / FLoadTimeProfilerProvider::LoaderFrameLength)
87         Выходит из ближайшего цикла или switch — break;
88       Ветка LoaderFrameCounterType_IoDispatcherThroughput
89         Вызывает Callback(Time, double(Frame.IoDispatcherReadBytes) / FLoadTimeProfilerProvider::LoaderFrameLength)
90         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-987003"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateOps

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 96 · function

```
void TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,int64)> Callback) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 96–99

```
98 Вызывает unimplemented()
```

<a id="sym-987004"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateFloatOps

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 101 · function

```
void TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateFloatOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,double)> Callback) const
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 101–104

```
103 Вызывает unimplemented()
```

<a id="sym-987005"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 106 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider(IAnalysisSession & InSession,IEditableCounterProvider & InEditableCounterProvider)
```

AST · строки 106–225

```
107 Инициализирует — : Session(InSession) , EditableCounterProvider(InEditableCounterProvider) , ClassInfos(Session.GetLinearAllocator(), 16384) , Requests(Session.GetLinearAllocator(), 16384) , Packages(Session.GetLinearAllocator(), 16384) , IoDispatcherBatches(Session.GetLinearAllocator(), 16384) , Exports(Session.GetLinearAllocator(), 16384) , RequestsTable(Requests) , Frames(Session.GetLinearAllocator(), 4096)
117 Вызывает RequestsTable.EditLayout(). AddColumn(&FLoadRequest::Name, TEXT("Name")). AddColumn(&FLoadRequest::ThreadId, TEXT("ThreadId")). AddColumn(&FLoadRequest::StartTime, TEXT("StartTime"), TableColumnDisplayHint_Time). AddColumn(&FLoadRequest::EndTime, TEXT("EndTime"), TableColumnDisplayHint_Time). AddColumn<int32>( [](const FLoadRequest& Row) { return Row.Packages.Num(); }, TEXT("PackageCount"), TableColumnDisplayHint_Summable). AddColumn(&FLoadTimeProfilerProvider::PackageSizeSum, TEXT("Size"), TableColumnDisplayHint_Memory | TableColumnDisplayHint_Summable). AddColumn<const TCHAR*>( [](const FLoadRequest& Row) { return Row.Packages.Num() ? Row.Packages[0]->Name : TEXT("N/A"); }, TEXT("FirstPackage"))
137 Вызывает AggregatedStatsTableLayout. AddColumn(&FLoadTimeProfilerAggregatedStats::Name, TEXT("Name")). AddColumn(&FLoadTimeProfilerAggregatedStats::Count, TEXT("Count"), TableColumnDisplayHint_Summable). AddColumn(&FLoadTimeProfilerAggregatedStats::Total, TEXT("Total"), TableColumnDisplayHint_Time | TableColumnDisplayHint_Summable). AddColumn(&FLoadTimeProfilerAggregatedStats::Min, TEXT("Min"), TableColumnDisplayHint_Time). AddColumn(&FLoadTimeProfilerAggregatedStats::Max, TEXT("Max"), TableColumnDisplayHint_Time). AddColumn(&FLoadTimeProfilerAggregatedStats::Average, TEXT("Avg"), TableColumnDisplayHint_Time). AddColumn(&FLoadTimeProfilerAggregatedStats::Median, TEXT("Med"), TableColumnDisplayHint_Time)
146 Вызывает PackagesTableLayout. AddColumn<const TCHAR*>([](const FPackagesTableRow& Row) { return Row.PackageInfo->Name; }, TEXT("Package")). AddColumn<uint64>([](const FPackagesTableRow& Row) { return Row.PackageInfo ? Row.PackageInfo->RequestId : 0; }, TEXT("RequestId")). AddColumn(&FPackagesTableRow::TotalSerializedSize, TEXT("SerializedSize"), TableColumnDisplayHint_Memory | TableColumnDisplayHint_Summable). AddColumn(&FPackagesTableRow::SerializedHeaderSize, TEXT("SerializedHeaderSize"), TableColumnDisplayHint_Memory | TableColumnDisplayHint_Summable). AddColumn(&FPackagesTableRow::SerializedExportsCount, TEXT("SerializedExportsCount"), TableColumnDisplayHint_Summable). AddColumn(&FPackagesTableRow::SerializedExportsSize, TEXT("SerializedExportsSize"), TableColumnDisplayHint_Memory | TableColumnDisplayHint_Summable). AddColumn(&FPackagesTableRow::MainThreadTime, TEXT("MainThreadTime"), TableColumnDisplayHint_Time | TableColumnDisplayHint_Summable). AddColumn(&FPackagesTableRow::AsyncLoadingThreadTime, TEXT("AsyncLoadingThreadTime"), TableColumnDisplayHint_Time | TableColumnDisplayHint_Summable). AddColumn<int32>([](const FPackagesTableRow& Row) { return Row.PackageInfo ? Row.PackageInfo->ImportedPackages.Num() : 0; }, TEXT("ImportedPackagesCount"), TableColumnDisplayHint_Summable)
169 Вызывает ExportsTableLayout. AddColumn<const TCHAR*>([](const FExportsTableRow& Row) { return Row.ExportInfo->Package ? Row.ExportInfo->Package->Name : TEXT("[unknown]"); }, TEXT("Package")). AddColumn<uint64>([](const FExportsTableRow& Row) { return Row.ExportInfo->Package ? Row.ExportInfo->Package->RequestId : 0; }, TEXT("RequestId")). AddColumn<const TCHAR*>([](const FExportsTableRow& Row) { return Row.ExportInfo->Class ? Row.ExportInfo->Class->Name : TEXT("[unknown]"); }, TEXT("Class")). AddColumn<const TCHAR*>([](const FExportsTableRow& Row) { return GetLoadTimeProfilerObjectEventTypeString(Row.EventType); }, TEXT("EventType")). AddColumn(&FExportsTableRow::SerializedSize, TEXT("SerializedSize"), TableColumnDisplayHint_Memory | TableColumnDisplayHint_Summable). AddColumn(&FExportsTableRow::MainThreadTime, TEXT("MainThreadTime"), TableColumnDisplayHint_Time | TableColumnDisplayHint_Summable). AddColumn(&FExportsTableRow::AsyncLoadingThreadTime, TEXT("AsyncLoadingThreadTime"), TableColumnDisplayHint_Time | TableColumnDisplayHint_Summable)
194 Вызывает RequestsTableLayout. AddColumn(&FRequestsTableRow::Id, TEXT("Id")). AddColumn(&FRequestsTableRow::Name, TEXT("Name")). AddColumn(&FRequestsTableRow::StartTime, TEXT("StartTime"), TableColumnDisplayHint_Time). AddColumn(&FRequestsTableRow::Duration, TEXT("Duration"), TableColumnDisplayHint_Time | TableColumnDisplayHint_Summable). AddColumn<int32>( [](const FRequestsTableRow& Row) { return Row.Packages.Num(); }, TEXT("PackageCount"), TableColumnDisplayHint_Summable). AddColumn<uint64>([](const FRequestsTableRow& Row) { uint64 Sum = 0; for (const FPackageInfo* Package : Row.Packages) { Sum += Package->Summary.TotalHeaderSize; for (const FPackageExportInfo* Export : Package->Exports) { Sum += Export->SerialSize; } } return Sum; }, TEXT("SerializedSize"), TableColumnDisplayHint_Memory | TableColumnDisplayHint_Summable). AddColumn<const TCHAR*>( [](const FRequestsTableRow& Row) { return Row.Packages.Num() ? Row.Packages[0]->Name : TEXT("N/A"); }, TEXT("FirstPackage"))
```

<a id="sym-987006"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690102

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 124 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690102(const FLoadRequest& Row)
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — []
125 Возвращает Row.Packages.Num()
```

<a id="sym-987007"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690202

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 132 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690202(const FLoadRequest& Row)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — []
133 Возвращает Row.Packages.Num() ? Row.Packages[0]->Name : TEXT("N/A")
```

<a id="sym-987008"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690302

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 148 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690302(const FPackagesTableRow& Row)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — []
149 Возвращает Row.PackageInfo->Name
```

<a id="sym-987009"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690402

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 153 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690402(const FPackagesTableRow& Row)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — []
154 Возвращает Row.PackageInfo ? Row.PackageInfo->RequestId : 0
```

<a id="sym-987010"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690502

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 164 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690502(const FPackagesTableRow& Row)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — []
165 Возвращает Row.PackageInfo ? Row.PackageInfo->ImportedPackages.Num() : 0
```

<a id="sym-987011"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690602

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 171 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690602(const FExportsTableRow& Row)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — []
172 Возвращает Row.ExportInfo->Package ? Row.ExportInfo->Package->Name : TEXT("[unknown]")
```

<a id="sym-987012"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690702

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 176 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690702(const FExportsTableRow& Row)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — []
177 Возвращает Row.ExportInfo->Package ? Row.ExportInfo->Package->RequestId : 0
```

<a id="sym-987013"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690802

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 181 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690802(const FExportsTableRow& Row)
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — []
182 Возвращает Row.ExportInfo->Class ? Row.ExportInfo->Class->Name : TEXT("[unknown]")
```

<a id="sym-987014"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690902

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 186 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690902(const FExportsTableRow& Row)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — []
187 Возвращает GetLoadTimeProfilerObjectEventTypeString(Row.EventType)
```

<a id="sym-987015"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690a02

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 201 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690a02(const FRequestsTableRow& Row)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — []
202 Возвращает Row.Packages.Num()
```

<a id="sym-987016"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690b02

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 206 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690b02(const FRequestsTableRow& Row)
```

Лямбда AST · строки 206–217

```
205 Захват лямбды — []
207 Объявляет — uint64 Sum = 0;
208 Перебор — for (const FPackageInfo* Package : Row.Packages)
210   Обновляет Sum операцией += с Package->Summary.TotalHeaderSize
211   Перебор — for (const FPackageExportInfo* Export : Package->Exports)
213     Обновляет Sum операцией += с Export->SerialSize
216 Возвращает Sum
```

<a id="sym-987017"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690c02

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 221 · function

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider::__anon7c8de3690c02(const FRequestsTableRow& Row)
```

Лямбда AST · строки 221–223

```
220 Захват лямбды — []
222 Возвращает Row.Packages.Num() ? Row.Packages[0]->Name : TEXT("N/A")
```

<a id="sym-987018"></a>

## TraceServices::FLoadTimeProfilerProvider::GetCpuThreadTimelineIndex

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 227 · function

```
bool TraceServices::FLoadTimeProfilerProvider::GetCpuThreadTimelineIndex(uint32 ThreadId,uint32 & OutTimelineIndex) const
```

AST · строки 227–240

```
229 Вызывает Session.ReadAccessCheck()
230 Объявляет — const uint32* FindTimelineIndex = CpuTimelinesThreadMap.Find(ThreadId);
231 Если (FindTimelineIndex)
233   Записывает в OutTimelineIndex значение *FindTimelineIndex
234   Возвращает true
236 Иначе
238   Возвращает false
```

<a id="sym-987019"></a>

## TraceServices::FLoadTimeProfilerProvider::ReadTimeline

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 242 · function

```
bool TraceServices::FLoadTimeProfilerProvider::ReadTimeline(uint32 Index,TFunctionRef<void (const CpuTimeline &)> Callback) const
```

AST · строки 242–251

```
244 Вызывает Session.ReadAccessCheck()
245 Если (Index >= uint32(CpuTimelines.Num()))
247   Возвращает false
249 Вызывает Callback(*CpuTimelines[Index])
250 Возвращает true
```

<a id="sym-987020"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateEventAggregation

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 253 · function

```
ITable<FLoadTimeProfilerAggregatedStats> * TraceServices::FLoadTimeProfilerProvider::CreateEventAggregation(double IntervalStart,double IntervalEnd) const
```

AST · строки 253–291

```
255 Объявляет — TArray<const CpuTimelineInternal*> Timelines;
256 Перебор — for (const TSharedRef<CpuTimelineInternal>& Timeline : CpuTimelines)
258   Вызывает Timelines.Add(&Timeline.Get())
261 Объявляет — auto BucketMapper = [](const FLoadTimeProfilerCpuEvent& Event) { return Event.Package; };
266 Объявляет — FTimelineStatistics::TAggregationResult<const FPackageInfo*, FAggregatedTimingStats> Aggregation;
269 Объявляет — TSharedPtr<TraceServices::FCancellationToken> bIsCancelRequested = MakeShared<TraceServices::FCancellationToken>();
271 Вызывает FTimelineStatistics::CreateAggregation(Timelines, BucketMapper, IntervalStart, IntervalEnd, bIsCancelRequested, Aggregation)
273 Объявляет — TTable<FLoadTimeProfilerAggregatedStats>* Table = new TTable<FLoadTimeProfilerAggregatedStats>(AggregatedStatsTableLayout);
274 Перебор — for (const auto& KV : Aggregation.GetMap())
276   Объявляет — const FPackageInfo* Package = KV.Key;
277   Если (Package)
279     Объявляет — FLoadTimeProfilerAggregatedStats& Row = Table->AddRow();
280     Записывает в Row.Name значение Package->Name
281     Объявляет — const FAggregatedTimingStats& Stats = KV.Value;
282     Записывает в Row.Count значение Stats.InstanceCount
283     Записывает в Row.Total значение Stats.TotalExclusiveTime
284     Записывает в Row.Min значение Stats.MinExclusiveTime
285     Записывает в Row.Max значение Stats.MaxExclusiveTime
286     Записывает в Row.Average значение Stats.AverageExclusiveTime
287     Записывает в Row.Median значение Stats.MedianExclusiveTime
290 Возвращает Table
```

<a id="sym-987021"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateEventAggregation::__anon7c8de3690d02

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 262 · function

```
TraceServices::FLoadTimeProfilerProvider::CreateEventAggregation::__anon7c8de3690d02(const FLoadTimeProfilerCpuEvent& Event)
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — []
263 Возвращает Event.Package
```

<a id="sym-987022"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateObjectTypeAggregation

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 293 · function

```
ITable<FLoadTimeProfilerAggregatedStats> * TraceServices::FLoadTimeProfilerProvider::CreateObjectTypeAggregation(double IntervalStart,double IntervalEnd) const
```

AST · строки 293–330

```
295 Объявляет — TArray<const CpuTimelineInternal*> Timelines;
296 Перебор — for (const TSharedRef<CpuTimelineInternal>& Timeline : CpuTimelines)
298   Вызывает Timelines.Add(&Timeline.Get())
301 Объявляет — auto BucketMapper = [](const FLoadTimeProfilerCpuEvent& Event) -> const FClassInfo* { return Event.Export ? Event.Export->Class : nullptr; };
306 Объявляет — FTimelineStatistics::TAggregationResult<const FClassInfo*, FAggregatedTimingStats> Aggregation;
309 Объявляет — TSharedPtr<TraceServices::FCancellationToken> CancellationToken = MakeShared<TraceServices::FCancellationToken>();
311 Вызывает FTimelineStatistics::CreateAggregation(Timelines, BucketMapper, IntervalStart, IntervalEnd, CancellationToken, Aggregation)
312 Объявляет — TTable<FLoadTimeProfilerAggregatedStats>* Table = new TTable<FLoadTimeProfilerAggregatedStats>(AggregatedStatsTableLayout);
313 Перебор — for (const auto& KV : Aggregation.GetMap())
315   Объявляет — const FClassInfo* ClassInfo = KV.Key;
316   Если (ClassInfo)
318     Объявляет — FLoadTimeProfilerAggregatedStats& Row = Table->AddRow();
319     Объявляет — const FAggregatedTimingStats& Stats = KV.Value;
320     Записывает в Row.Name значение ClassInfo->Name
321     Записывает в Row.Count значение Stats.InstanceCount
322     Записывает в Row.Total значение Stats.TotalExclusiveTime
323     Записывает в Row.Min значение Stats.MinExclusiveTime
324     Записывает в Row.Max значение Stats.MaxExclusiveTime
325     Записывает в Row.Average значение Stats.AverageExclusiveTime
326     Записывает в Row.Median значение Stats.MedianExclusiveTime
329 Возвращает Table
```

<a id="sym-987023"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateObjectTypeAggregation::__anon7c8de3690e02

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 302 · function

```
const FClassInfo * TraceServices::FLoadTimeProfilerProvider::CreateObjectTypeAggregation::__anon7c8de3690e02(const FLoadTimeProfilerCpuEvent& Event)
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — []
303 Возвращает Event.Export ? Event.Export->Class : nullptr
```

<a id="sym-987024"></a>

## TraceServices::FLoadTimeProfilerProvider::CreatePackageDetailsTable

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 332 · function

```
ITable<FPackagesTableRow> * TraceServices::FLoadTimeProfilerProvider::CreatePackageDetailsTable(double IntervalStart,double IntervalEnd) const
```

AST · строки 332–436

```
334 Операция — struct FTempRow { double StartTime = 0.0; const FPackageInfo* PackageInfo = nullptr; uint64 SerializedHeaderSize = 0; uint64 SerializedExportsCount = 0; uint64 SerializedExportsSize = 0; double MainThreadTime = 0.0; double AsyncLoadingThreadTime = 0.0; }
344 Объявляет — TArray<FTempRow> Rows;
345 Операция — struct FStackEntry { double StartTime; int32 RowIndex; }
350 Объявляет — TArray<FStackEntry, TInlineAllocator<64>> Stack;
351 Объявляет — double LastTime = 0.0;
352 Объявляет — int32 TimelineIndex = 0;
353 Объявляет — TMap<const FPackageInfo*, int32> RowMap;
354 Перебор — for (const TSharedRef<CpuTimelineInternal>& Timeline : CpuTimelines)
356   Вызывает Timeline->EnumerateEvents(IntervalStart, IntervalEnd, [&Stack, &Rows, &RowMap, IntervalStart, IntervalEnd, &LastTime, TimelineIndex](bool IsEnter, double Time, const FLoadTimeProfilerCpuEvent& Event) { if (!Event.Package) { return EEventEnumerate::Continue; } double ClampedTime = FMath::Clamp(Time, IntervalStart, IntervalEnd); if (Stack.Num()) { FStackEntry& StackEntry = Stack.Top(); FTempRow& Row = Rows[StackEntry.RowIndex]; if (TimelineIndex == 0) { Row.MainThreadTime += ClampedTime - LastTime; } else { Row.AsyncLoadingThreadTime += ClampedTime - LastTime; } } LastTime = ClampedTime; if (IsEnter) { FTempRow* Row; int32 RowIndex = -1; int32* FindRowIndex = RowMap.Find(Event.Package); if (FindRowIndex) { Row = &Rows[*FindRowIndex]; RowIndex = *FindRowIndex; } else { RowIndex = Rows.Num(); Row = &Rows.AddDefaulted_GetRef(); Row->StartTime = Time; Row->PackageInfo = Event.Package; RowMap.Add(Event.Package, RowIndex); } FStackEntry& StackEntry = Stack.AddDefaulted_GetRef(); StackEntry.StartTime = ClampedTime; StackEntry.RowIndex = RowIndex; if (Event.Export && Event.EventType == LoadTimeProfilerObjectEventType_Serialize) { Row->SerializedExportsSize += Event.Export->SerialSize; ++Row->SerializedExportsCount; } else if (!Event.Export && Event.Package && !Row->SerializedHeaderSize) { Row->SerializedHeaderSize = Event.Package->Summary.TotalHeaderSize; } } else { Stack.Pop(EAllowShrinking::No); } return EEventEnumerate::Continue; })
414   Операция — ++TimelineIndex
417 Вызывает Algo::Sort(Rows, [](const FTempRow& A, const FTempRow& B) { return A.StartTime < B.StartTime; })
421 Объявляет — TTable<FPackagesTableRow>* Table = new TTable<FPackagesTableRow>(PackagesTableLayout);
422 Перебор — for (const FTempRow& TempRow : Rows)
424   Объявляет — FPackagesTableRow& Row = Table->AddRow();
425   Записывает в Row.PackageInfo значение TempRow.PackageInfo
426   Записывает в Row.TotalSerializedSize значение TempRow.SerializedHeaderSize + TempRow.SerializedExportsSize
427   Записывает в Row.SerializedHeaderSize значение TempRow.SerializedHeaderSize
428   Записывает в Row.SerializedExportsCount значение TempRow.SerializedExportsCount
429   Записывает в Row.SerializedExportsSize значение TempRow.SerializedExportsSize
431   Записывает в Row.MainThreadTime значение TempRow.MainThreadTime
432   Записывает в Row.AsyncLoadingThreadTime значение TempRow.AsyncLoadingThreadTime
435 Возвращает Table
```

<a id="sym-987025"></a>

## TraceServices::FLoadTimeProfilerProvider::CreatePackageDetailsTable::__anon7c8de3690f02

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 357 · function

```
TraceServices::FLoadTimeProfilerProvider::CreatePackageDetailsTable::__anon7c8de3690f02(bool IsEnter, double Time, const FLoadTimeProfilerCpuEvent& Event)
```

Лямбда AST · строки 357–413

```
356 Захват лямбды — [&Stack, &Rows, &RowMap, IntervalStart, IntervalEnd, &LastTime, TimelineIndex]
358 Если (!Event.Package)
360   Возвращает EEventEnumerate::Continue
362 Объявляет — double ClampedTime = FMath::Clamp(Time, IntervalStart, IntervalEnd);
363 Если (Stack.Num())
365   Объявляет — FStackEntry& StackEntry = Stack.Top();
366   Объявляет — FTempRow& Row = Rows[StackEntry.RowIndex];
367   Если (TimelineIndex == 0)
369     Обновляет Row.MainThreadTime операцией += с ClampedTime - LastTime
371   Иначе
373     Обновляет Row.AsyncLoadingThreadTime операцией += с ClampedTime - LastTime
376 Записывает в LastTime значение ClampedTime
377 Если (IsEnter)
379   Объявляет — FTempRow* Row;
380   Объявляет — int32 RowIndex = -1;
381   Объявляет — int32* FindRowIndex = RowMap.Find(Event.Package);
382   Если (FindRowIndex)
384     Записывает в Row значение &Rows[*FindRowIndex]
385     Записывает в RowIndex значение *FindRowIndex
387   Иначе
389     Записывает в RowIndex значение Rows.Num()
390     Записывает в Row значение &Rows.AddDefaulted_GetRef()
391     Записывает в Row->StartTime значение Time
392     Записывает в Row->PackageInfo значение Event.Package
393     Вызывает RowMap.Add(Event.Package, RowIndex)
395   Объявляет — FStackEntry& StackEntry = Stack.AddDefaulted_GetRef();
396   Записывает в StackEntry.StartTime значение ClampedTime
397   Записывает в StackEntry.RowIndex значение RowIndex
398   Если (Event.Export && Event.EventType == LoadTimeProfilerObjectEventType_Serialize)
400     Обновляет Row->SerializedExportsSize операцией += с Event.Export->SerialSize
401     Операция — ++Row->SerializedExportsCount
403   Иначе
403     Если (!Event.Export && Event.Package && !Row->SerializedHeaderSize)
405       Записывает в Row->SerializedHeaderSize значение Event.Package->Summary.TotalHeaderSize
408 Иначе
410   Вызывает Stack.Pop(EAllowShrinking::No)
412 Возвращает EEventEnumerate::Continue
```

<a id="sym-987026"></a>

## TraceServices::FLoadTimeProfilerProvider::CreatePackageDetailsTable::__anon7c8de3691002

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 418 · function

```
TraceServices::FLoadTimeProfilerProvider::CreatePackageDetailsTable::__anon7c8de3691002(const FTempRow& A, const FTempRow& B)
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — []
419 Возвращает A.StartTime < B.StartTime
```

<a id="sym-987027"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateExportDetailsTable

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 438 · function

```
ITable<FExportsTableRow> * TraceServices::FLoadTimeProfilerProvider::CreateExportDetailsTable(double IntervalStart,double IntervalEnd) const
```

AST · строки 438–520

```
440 Операция — struct FTempRow { double StartTime = 0.0; const FPackageExportInfo* ExportInfo = nullptr; uint64 SerializedSize = 0; double MainThreadTime = 0.0; double AsyncLoadingThreadTime = 0.0; ELoadTimeProfilerObjectEventType EventType; }
449 Объявляет — TArray<FTempRow> Rows;
450 Операция — struct FStackEntry { double StartTime; int32 RowIndex; }
455 Объявляет — TArray<FStackEntry, TInlineAllocator<64>> Stack;
456 Объявляет — double LastTime = 0.0;
457 Объявляет — int32 TimelineIndex = 0;
458 Перебор — for (const TSharedRef<CpuTimelineInternal>& Timeline : CpuTimelines)
460   Вызывает Timeline->EnumerateEvents(IntervalStart, IntervalEnd, [&Stack, &Rows, IntervalStart, IntervalEnd, &LastTime, TimelineIndex](bool IsEnter, double Time, const FLoadTimeProfilerCpuEvent& Event) { if (!Event.Export) { return EEventEnumerate::Continue; } double ClampedTime = FMath::Clamp(Time, IntervalStart, IntervalEnd); if (Stack.Num()) { FStackEntry& StackEntry = Stack.Top(); FTempRow& Row = Rows[StackEntry.RowIndex]; if (TimelineIndex == 0) { Row.MainThreadTime += ClampedTime - LastTime; } else { Row.AsyncLoadingThreadTime += ClampedTime - LastTime; } } LastTime = ClampedTime; if (IsEnter) { FStackEntry& StackEntry = Stack.AddDefaulted_GetRef(); StackEntry.StartTime = ClampedTime; StackEntry.RowIndex = Rows.Num(); FTempRow& Row = Rows.AddDefaulted_GetRef(); Row.StartTime = Time; Row.ExportInfo = Event.Export; Row.EventType = Event.EventType; if ( Event.EventType == LoadTimeProfilerObjectEventType_Serialize) { Row.SerializedSize = Event.Export->SerialSize; } } else { Stack.Pop(EAllowShrinking::No); } return EEventEnumerate::Continue; })
501   Операция — ++TimelineIndex
504 Вызывает Algo::Sort(Rows, [](const FTempRow& A, const FTempRow& B) { return A.StartTime < B.StartTime; })
508 Объявляет — TTable<FExportsTableRow>* Table = new TTable<FExportsTableRow>(ExportsTableLayout);
509 Перебор — for (const FTempRow& TempRow : Rows)
511   Объявляет — FExportsTableRow& Row = Table->AddRow();
512   Записывает в Row.ExportInfo значение TempRow.ExportInfo
513   Записывает в Row.SerializedSize значение TempRow.SerializedSize
514   Записывает в Row.MainThreadTime значение TempRow.MainThreadTime
515   Записывает в Row.AsyncLoadingThreadTime значение TempRow.AsyncLoadingThreadTime
516   Записывает в Row.EventType значение TempRow.EventType
519 Возвращает Table
```

<a id="sym-987028"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateExportDetailsTable::__anon7c8de3691102

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 461 · function

```
TraceServices::FLoadTimeProfilerProvider::CreateExportDetailsTable::__anon7c8de3691102(bool IsEnter, double Time, const FLoadTimeProfilerCpuEvent& Event)
```

Лямбда AST · строки 461–500

```
460 Захват лямбды — [&Stack, &Rows, IntervalStart, IntervalEnd, &LastTime, TimelineIndex]
462 Если (!Event.Export)
464   Возвращает EEventEnumerate::Continue
466 Объявляет — double ClampedTime = FMath::Clamp(Time, IntervalStart, IntervalEnd);
467 Если (Stack.Num())
469   Объявляет — FStackEntry& StackEntry = Stack.Top();
470   Объявляет — FTempRow& Row = Rows[StackEntry.RowIndex];
471   Если (TimelineIndex == 0)
473     Обновляет Row.MainThreadTime операцией += с ClampedTime - LastTime
475   Иначе
477     Обновляет Row.AsyncLoadingThreadTime операцией += с ClampedTime - LastTime
480 Записывает в LastTime значение ClampedTime
481 Если (IsEnter)
483   Объявляет — FStackEntry& StackEntry = Stack.AddDefaulted_GetRef();
484   Записывает в StackEntry.StartTime значение ClampedTime
485   Записывает в StackEntry.RowIndex значение Rows.Num()
486   Объявляет — FTempRow& Row = Rows.AddDefaulted_GetRef();
487   Записывает в Row.StartTime значение Time
488   Записывает в Row.ExportInfo значение Event.Export
489   Записывает в Row.EventType значение Event.EventType
490   Если ( Event.EventType == LoadTimeProfilerObjectEventType_Serialize)
492     Записывает в Row.SerializedSize значение Event.Export->SerialSize
495 Иначе
497   Вызывает Stack.Pop(EAllowShrinking::No)
499 Возвращает EEventEnumerate::Continue
```

<a id="sym-987029"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateExportDetailsTable::__anon7c8de3691202

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 505 · function

```
TraceServices::FLoadTimeProfilerProvider::CreateExportDetailsTable::__anon7c8de3691202(const FTempRow& A, const FTempRow& B)
```

Лямбда AST · строки 505–507

```
504 Захват лямбды — []
506 Возвращает A.StartTime < B.StartTime
```

<a id="sym-987030"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateRequestsTable

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 522 · function

```
ITable<FRequestsTableRow> * TraceServices::FLoadTimeProfilerProvider::CreateRequestsTable(double IntervalStart,double IntervalEnd) const
```

AST · строки 522–540

```
524 Объявляет — TTable<FRequestsTableRow>* Table = new TTable<FRequestsTableRow>(RequestsTableLayout);
525 Перебор — for (const FLoadRequest& Request : Requests)
527   Если (Request.EndTime < IntervalStart || Request.StartTime > IntervalEnd)
529     Переходит к следующей итерации — continue;
531   Объявляет — FRequestsTableRow& Row = Table->AddRow();
532   Записывает в Row.Id значение Request.Id
533   Записывает в Row.Name значение Request.Name
534   Записывает в Row.StartTime значение Request.StartTime
535   Записывает в Row.Duration значение Request.EndTime - Request.StartTime
536   Записывает в Row.Packages значение Request.Packages
539 Возвращает Table
```

<a id="sym-987031"></a>

## TraceServices::FLoadTimeProfilerProvider::AddClassInfo

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 542 · function

```
const FClassInfo & TraceServices::FLoadTimeProfilerProvider::AddClassInfo(const TCHAR * ClassName)
```

Границы Ctags · строки 542–549

```
544 Вызывает Session.WriteAccessCheck()
546 Объявляет — FClassInfo& ClassInfo = ClassInfos.PushBack();
547 Записывает в ClassInfo.Name значение Session.StoreString(ClassName)
548 Возвращает ClassInfo
```

<a id="sym-987032"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateRequest

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 551 · function

```
FLoadRequest & TraceServices::FLoadTimeProfilerProvider::CreateRequest()
```

Границы Ctags · строки 551–558

```
553 Вызывает Session.WriteAccessCheck()
555 Объявляет — FLoadRequest& RequestInfo = Requests.PushBack();
556 Записывает в RequestInfo.Id значение Requests.Num()
557 Возвращает RequestInfo
```

<a id="sym-987033"></a>

## TraceServices::FLoadTimeProfilerProvider::CreatePackage

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 560 · function

```
FPackageInfo & TraceServices::FLoadTimeProfilerProvider::CreatePackage()
```

Границы Ctags · строки 560–568

```
562 Вызывает Session.WriteAccessCheck()
564 Объявляет — uint32 PackageId = uint32(Packages.Num());
565 Объявляет — FPackageInfo& Package = Packages.PushBack();
566 Записывает в Package.Id значение PackageId
567 Возвращает Package
```

<a id="sym-987034"></a>

## TraceServices::FLoadTimeProfilerProvider::DistributeBytesAcrossFrames

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 570 · function

```
void TraceServices::FLoadTimeProfilerProvider::DistributeBytesAcrossFrames(uint64 ByteCount,double StartTime,double EndTime,uint64 FLoaderFrame::* FrameVariable)
```

AST · строки 570–620

```
572 Объявляет — uint64 OriginalByteCount = ByteCount;
574 Объявляет — int32 BeginFrameIndex = int32(FMath::RoundToZero(StartTime / LoaderFrameLength));
575 Объявляет — int32 EndFrameIndex = int32(FMath::RoundToZero(EndTime / LoaderFrameLength));
576 Цикл с условием — while (Frames.Num() <= EndFrameIndex + 1)
578   Вызывает Frames.PushBack()
581 Если (BeginFrameIndex == EndFrameIndex)
583   Объявляет — FLoaderFrame& Frame = Frames[BeginFrameIndex];
584   Обновляет Frame.*FrameVariable операцией += с ByteCount
585   Завершает вызов без значения
588 Объявляет — double TotalTime = EndTime - StartTime;
589 Объявляет — double TimeInFirstFrame = (BeginFrameIndex + 1) * LoaderFrameLength - StartTime;
590 Вызывает check(TimeInFirstFrame >= 0.0)
591 Объявляет — uint64 BytesInFirstFrame = uint64(FMath::RoundToZero(TimeInFirstFrame / TotalTime * double(ByteCount)));
592 Обновляет Frames[BeginFrameIndex].*FrameVariable операцией += с BytesInFirstFrame
594 Объявляет — uint64 TotalDistributed = BytesInFirstFrame;
596 Объявляет — double TimeInLastFrame = EndTime - EndFrameIndex * LoaderFrameLength;
597 Вызывает check(TimeInLastFrame >= 0.0)
598 Объявляет — uint64 BytesInLastFrame = uint64(FMath::RoundToZero(TimeInLastFrame / TotalTime * double(ByteCount)));
600 Вызывает check(BytesInFirstFrame + BytesInLastFrame <= ByteCount)
601 Обновляет ByteCount операцией -= с BytesInFirstFrame + BytesInLastFrame
603 Объявляет — int32 FullFramesLeft = EndFrameIndex - BeginFrameIndex - 1;
604 Цикл — for (int32 FrameIndex = BeginFrameIndex + 1; FrameIndex < EndFrameIndex; ++FrameIndex)
606   Объявляет — uint64 BytesInFrame = ByteCount / FullFramesLeft;
607   Обновляет Frames[FrameIndex].*FrameVariable операцией += с BytesInFrame
609   Обновляет TotalDistributed операцией += с BytesInFrame
611   Обновляет ByteCount операцией -= с BytesInFrame
612   Операция — --FullFramesLeft
615 Обновляет BytesInLastFrame операцией += с ByteCount
616 Обновляет Frames[EndFrameIndex].*FrameVariable операцией += с BytesInLastFrame
617 Обновляет TotalDistributed операцией += с BytesInLastFrame
619 Вызывает check(TotalDistributed == OriginalByteCount)
```

<a id="sym-987035"></a>

## TraceServices::FLoadTimeProfilerProvider::BeginIoDispatcherBatch

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 622 · function

```
uint64 TraceServices::FLoadTimeProfilerProvider::BeginIoDispatcherBatch(uint64 BatchId,double Time)
```

AST · строки 622–636

```
624 Вызывает Session.WriteAccessCheck()
626 Вызывает CreateCounters()
628 Вызывает ActiveIoDispatcherBatchesCounter->AddValue(Time, int64(1))
630 Объявляет — uint64 BatchHandle = IoDispatcherBatches.Num();
632 Объявляет — FIoDispatcherBatch& Batch = IoDispatcherBatches.PushBack();
633 Записывает в Batch.StartTime значение Time
635 Возвращает BatchHandle
```

<a id="sym-987036"></a>

## TraceServices::FLoadTimeProfilerProvider::EndIoDispatcherBatch

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 638 · function

```
void TraceServices::FLoadTimeProfilerProvider::EndIoDispatcherBatch(uint64 BatchHandle,double Time,uint64 TotalSize)
```

AST · строки 638–652

```
640 Вызывает Session.WriteAccessCheck()
642 Объявляет — FIoDispatcherBatch& Batch = IoDispatcherBatches[BatchHandle];
643 Записывает в Batch.EndTime значение Time
644 Записывает в Batch.TotalSize значение TotalSize
646 Вызывает check(Batch.EndTime >= Batch.StartTime)
648 Вызывает DistributeBytesAcrossFrames(Batch.TotalSize, Batch.StartTime, Batch.EndTime, &FLoaderFrame::IoDispatcherReadBytes)
650 Вызывает TotalIoDispatcherBytesReadCounter->AddValue(Time, int64(Batch.TotalSize))
651 Вызывает ActiveIoDispatcherBatchesCounter->AddValue(Time, int64(-1))
```

<a id="sym-987037"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateExport

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 654 · function

```
FPackageExportInfo & TraceServices::FLoadTimeProfilerProvider::CreateExport()
```

Границы Ctags · строки 654–662

```
656 Вызывает Session.WriteAccessCheck()
658 Объявляет — uint32 ExportId = uint32(Exports.Num());
659 Объявляет — FPackageExportInfo& Export = Exports.PushBack();
660 Записывает в Export.Id значение ExportId
661 Возвращает Export
```

<a id="sym-987038"></a>

## TraceServices::FLoadTimeProfilerProvider::EditCpuTimeline

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 664 · function

```
FLoadTimeProfilerProvider::CpuTimelineInternal & TraceServices::FLoadTimeProfilerProvider::EditCpuTimeline(uint32 ThreadId)
```

Границы Ctags · строки 664–681

```
666 Вызывает Session.WriteAccessCheck()
668 Объявляет — uint32* FindTimelineIndex = CpuTimelinesThreadMap.Find(ThreadId);
669 Если (FindTimelineIndex)
671   Возвращает CpuTimelines[*FindTimelineIndex].Get()
673 Иначе
675   Объявляет — TSharedRef<CpuTimelineInternal> Timeline = MakeShared<CpuTimelineInternal>(Session.GetLinearAllocator());
676   Объявляет — uint32 TimelineIndex = CpuTimelines.Num();
677   Вызывает CpuTimelinesThreadMap.Add(ThreadId, TimelineIndex)
678   Вызывает CpuTimelines.Add(Timeline)
679   Возвращает Timeline.Get()
```

<a id="sym-987039"></a>

## TraceServices::FLoadTimeProfilerProvider::PackageSizeSum

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 683 · function

```
uint64 TraceServices::FLoadTimeProfilerProvider::PackageSizeSum(const FLoadRequest & Row)
```

AST · строки 683–695

```
685 Объявляет — uint64 Sum = 0;
686 Перебор — for (const FPackageInfo* Package : Row.Packages)
688   Обновляет Sum операцией += с Package->Summary.TotalHeaderSize
689   Перебор — for (const FPackageExportInfo* Export : Package->Exports)
691     Обновляет Sum операцией += с Export->SerialSize
694 Возвращает Sum
```

<a id="sym-987040"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateCounters

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 697 · function

```
void TraceServices::FLoadTimeProfilerProvider::CreateCounters()
```

AST · строки 697–722

```
699 Если (!bHasCreatedCounters)
701   Цикл — for (int32 CounterType = 0; CounterType < FLoaderFrameCounter::LoaderFrameCounterType_Count; ++CounterType)
703     Вызывает EditableCounterProvider.AddCounter(new FLoaderFrameCounter(FLoaderFrameCounter::ELoaderFrameCounterType(CounterType), Frames))
706   Записывает в ActiveIoDispatcherBatchesCounter значение EditableCounterProvider.CreateEditableCounter()
707   Вызывает ActiveIoDispatcherBatchesCounter->SetName(TEXT("AssetLoading/IoDispatcher/ActiveBatches"))
709   Записывает в TotalIoDispatcherBytesReadCounter значение EditableCounterProvider.CreateEditableCounter()
710   Вызывает TotalIoDispatcherBytesReadCounter->SetName(TEXT("AssetLoading/IoDispatcher/TotalBytesRead"))
711   Вызывает TotalIoDispatcherBytesReadCounter->SetDisplayHint(CounterDisplayHint_Memory)
713   Записывает в LoadingPackagesCounter значение EditableCounterProvider.CreateEditableCounter()
714   Вызывает LoadingPackagesCounter->SetName(TEXT("AssetLoading/AsyncLoading/ActiveLoadingPackages"))
716   Записывает в TotalLoaderBytesLoadedCounter значение EditableCounterProvider.CreateEditableCounter()
717   Вызывает TotalLoaderBytesLoadedCounter->SetName(TEXT("AssetLoading/AsyncLoading/TotalBytesLoaded"))
718   Вызывает TotalLoaderBytesLoadedCounter->SetDisplayHint(CounterDisplayHint_Memory)
720   Записывает в bHasCreatedCounters значение true
```

<a id="sym-987041"></a>

## TraceServices::GetLoadTimeProfilerObjectEventTypeString

Source/Developer/TraceServices/Private/Model/LoadTimeProfiler.cpp, строка 724 · function

```
const TCHAR * TraceServices::GetLoadTimeProfilerObjectEventTypeString(ELoadTimeProfilerObjectEventType EventType)
```

AST · строки 724–738

```
726 Выбор ветви — switch (EventType)
728   Ветка LoadTimeProfilerObjectEventType_Create
729     Возвращает TEXT("Create")
730   Ветка LoadTimeProfilerObjectEventType_Serialize
731     Возвращает TEXT("Serialize")
732   Ветка LoadTimeProfilerObjectEventType_PostLoad
733     Возвращает TEXT("PostLoad")
734   Ветка LoadTimeProfilerObjectEventType_None
735     Возвращает TEXT("None")
737 Возвращает TEXT("[invalid]")
```

<a id="sym-987042"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 24 · prototype

```
TraceServices::FLoadTimeProfilerProvider::FLoadTimeProfilerProvider(IAnalysisSession & Session,IEditableCounterProvider & EditableCounterProvider)
```

[Разбор связанной реализации](symbols-0988.md#sym-987005)

<a id="sym-987043"></a>

## TraceServices::FLoadTimeProfilerProvider::~FLoadTimeProfilerProvider

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 25 · prototype

```
TraceServices::FLoadTimeProfilerProvider::~FLoadTimeProfilerProvider()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987044"></a>

## TraceServices::FLoadTimeProfilerProvider::GetTimelineCount

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 27 · function

```
uint32 TraceServices::FLoadTimeProfilerProvider::GetTimelineCount() const
```

Возвращает результат CpuTimelines.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает CpuTimelines.Num()
```

<a id="sym-987045"></a>

## TraceServices::FLoadTimeProfilerProvider::GetCpuThreadTimelineIndex

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 28 · prototype

```
bool TraceServices::FLoadTimeProfilerProvider::GetCpuThreadTimelineIndex(uint32 ThreadId,uint32 & OutTimelineIndex) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987018)

<a id="sym-987046"></a>

## TraceServices::FLoadTimeProfilerProvider::ReadTimeline

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 29 · prototype

```
bool TraceServices::FLoadTimeProfilerProvider::ReadTimeline(uint32 Index,TFunctionRef<void (const CpuTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987019)

<a id="sym-987047"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateEventAggregation

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 30 · prototype

```
ITable<FLoadTimeProfilerAggregatedStats> * TraceServices::FLoadTimeProfilerProvider::CreateEventAggregation(double IntervalStart,double IntervalEnd) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987020)

<a id="sym-987048"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateObjectTypeAggregation

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 31 · prototype

```
ITable<FLoadTimeProfilerAggregatedStats> * TraceServices::FLoadTimeProfilerProvider::CreateObjectTypeAggregation(double IntervalStart,double IntervalEnd) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987022)

<a id="sym-987049"></a>

## TraceServices::FLoadTimeProfilerProvider::CreatePackageDetailsTable

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 32 · prototype

```
ITable<FPackagesTableRow> * TraceServices::FLoadTimeProfilerProvider::CreatePackageDetailsTable(double IntervalStart,double IntervalEnd) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987024)

<a id="sym-987050"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateExportDetailsTable

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 33 · prototype

```
ITable<FExportsTableRow> * TraceServices::FLoadTimeProfilerProvider::CreateExportDetailsTable(double IntervalStart,double IntervalEnd) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987027)

<a id="sym-987051"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateRequestsTable

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 34 · prototype

```
ITable<FRequestsTableRow> * TraceServices::FLoadTimeProfilerProvider::CreateRequestsTable(double IntervalStart,double IntervalEnd) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987030)

<a id="sym-987052"></a>

## TraceServices::FLoadTimeProfilerProvider::GetRequestsTable

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 35 · function

```
const ITable<FLoadRequest> & TraceServices::FLoadTimeProfilerProvider::GetRequestsTable() const
```

Границы Ctags · строки 35–35

```
35 Возвращает RequestsTable
```

<a id="sym-987053"></a>

## TraceServices::FLoadTimeProfilerProvider::AddClassInfo

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 36 · prototype

```
const FClassInfo & TraceServices::FLoadTimeProfilerProvider::AddClassInfo(const TCHAR * ClassName)
```

[Разбор связанной реализации](symbols-0988.md#sym-987031)

<a id="sym-987054"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateRequest

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 37 · prototype

```
FLoadRequest & TraceServices::FLoadTimeProfilerProvider::CreateRequest()
```

[Разбор связанной реализации](symbols-0988.md#sym-987032)

<a id="sym-987055"></a>

## TraceServices::FLoadTimeProfilerProvider::CreatePackage

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 38 · prototype

```
FPackageInfo & TraceServices::FLoadTimeProfilerProvider::CreatePackage()
```

[Разбор связанной реализации](symbols-0988.md#sym-987033)

<a id="sym-987056"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateExport

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 39 · prototype

```
FPackageExportInfo & TraceServices::FLoadTimeProfilerProvider::CreateExport()
```

[Разбор связанной реализации](symbols-0988.md#sym-987037)

<a id="sym-987057"></a>

## TraceServices::FLoadTimeProfilerProvider::EditCpuTimeline

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 40 · prototype

```
CpuTimelineInternal & TraceServices::FLoadTimeProfilerProvider::EditCpuTimeline(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987038)

<a id="sym-987058"></a>

## TraceServices::FLoadTimeProfilerProvider::BeginIoDispatcherBatch

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 41 · prototype

```
uint64 TraceServices::FLoadTimeProfilerProvider::BeginIoDispatcherBatch(uint64 BatchId,double Time)
```

[Разбор связанной реализации](symbols-0988.md#sym-987035)

<a id="sym-987059"></a>

## TraceServices::FLoadTimeProfilerProvider::EndIoDispatcherBatch

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 42 · prototype

```
void TraceServices::FLoadTimeProfilerProvider::EndIoDispatcherBatch(uint64 BatchHandle,double Time,uint64 TotalSize)
```

[Разбор связанной реализации](symbols-0988.md#sym-987036)

<a id="sym-987060"></a>

## TraceServices::FLoadTimeProfilerProvider::PackageSizeSum

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 47 · prototype

```
uint64 TraceServices::FLoadTimeProfilerProvider::PackageSizeSum(const FLoadRequest & Row)
```

[Разбор связанной реализации](symbols-0988.md#sym-987039)

<a id="sym-987061"></a>

## TraceServices::FLoadTimeProfilerProvider::CreateCounters

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 48 · prototype

```
void TraceServices::FLoadTimeProfilerProvider::CreateCounters()
```

[Разбор связанной реализации](symbols-0988.md#sym-987040)

<a id="sym-987062"></a>

## TraceServices::FLoadTimeProfilerProvider::DistributeBytesAcrossFrames

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 49 · prototype

```
void TraceServices::FLoadTimeProfilerProvider::DistributeBytesAcrossFrames(uint64 ByteCount,double StartTime,double EndTime,uint64 FLoaderFrame::* FrameVariable)
```

[Разбор связанной реализации](symbols-0988.md#sym-987034)

<a id="sym-987063"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::FLoaderFrameCounter

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 85 · prototype

```
TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::FLoaderFrameCounter(ELoaderFrameCounterType Type,const TPagedArray<FLoaderFrame> & Frames)
```

[Разбор связанной реализации](symbols-0987.md#sym-986995)

<a id="sym-987064"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::~FLoaderFrameCounter

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 86 · prototype

```
TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::~FLoaderFrameCounter()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987065"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetName

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 88 · prototype

```
const TCHAR * TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetName() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986996)

<a id="sym-987066"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetGroup

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 89 · prototype

```
const TCHAR * TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetGroup() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986997)

<a id="sym-987067"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetDescription

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 90 · prototype

```
const TCHAR * TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetDescription() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986998)

<a id="sym-987068"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::IsFloatingPoint

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 91 · prototype

```
bool TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::IsFloatingPoint() const
```

[Разбор связанной реализации](symbols-0987.md#sym-986999)

<a id="sym-987069"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetDisplayHint

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 92 · prototype

```
ECounterDisplayHint TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::GetDisplayHint() const
```

[Разбор связанной реализации](symbols-0987.md#sym-987000)

<a id="sym-987070"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateValues

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 93 · prototype

```
void TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,int64)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987001)

<a id="sym-987071"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateFloatValues

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 94 · prototype

```
void TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateFloatValues(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,double)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987002)

<a id="sym-987072"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateOps

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 95 · prototype

```
void TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,int64)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987003)

<a id="sym-987073"></a>

## TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateFloatOps

Source/Developer/TraceServices/Private/Model/LoadTimeProfilerPrivate.h, строка 96 · prototype

```
void TraceServices::FLoadTimeProfilerProvider::FLoaderFrameCounter::EnumerateFloatOps(double IntervalStart,double IntervalEnd,bool bIncludeExternalBounds,TFunctionRef<void (double,ECounterOpType,double)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987004)

<a id="sym-987074"></a>

## TraceServices::FLogProvider::FLogProvider

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 12 · function

```
TraceServices::FLogProvider::FLogProvider(IAnalysisSession & InSession)
```

AST · строки 12–42

```
13 Инициализирует — : Session(InSession) , Categories(InSession.GetLinearAllocator(), 128) , MessageSpecs(InSession.GetLinearAllocator(), 1024) , Messages(InSession.GetLinearAllocator(), 1024) , MessagesTable(Messages)
19 Вызывает MessagesTable.EditLayout(). AddColumn(&FLogMessageInternal::Time, TEXT("Time")). AddColumn<const TCHAR*>([](const FLogMessageInternal& Message) { return ToString(Message.Spec->Verbosity); }, TEXT("Verbosity")). AddColumn<const TCHAR*>([](const FLogMessageInternal& Message) { return Message.Spec->Category->Name; }, TEXT("Category")). AddColumn<const TCHAR*>([](const FLogMessageInternal& Message) { return Message.Spec->File; }, TEXT("File")). AddColumn<int32>([](const FLogMessageInternal& Message) { return Message.Spec->Line; }, TEXT("Line")). AddColumn(&FLogMessageInternal::Message, TEXT("Message"))
```

<a id="sym-987075"></a>

## TraceServices::FLogProvider::FLogProvider::__anonfb11fbb90102

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 22 · function

```
TraceServices::FLogProvider::FLogProvider::__anonfb11fbb90102(const FLogMessageInternal& Message)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает ToString(Message.Spec->Verbosity)
```

<a id="sym-987076"></a>

## TraceServices::FLogProvider::FLogProvider::__anonfb11fbb90202

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 27 · function

```
TraceServices::FLogProvider::FLogProvider::__anonfb11fbb90202(const FLogMessageInternal& Message)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — []
28 Возвращает Message.Spec->Category->Name
```

<a id="sym-987077"></a>

## TraceServices::FLogProvider::FLogProvider::__anonfb11fbb90302

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 32 · function

```
TraceServices::FLogProvider::FLogProvider::__anonfb11fbb90302(const FLogMessageInternal& Message)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Возвращает Message.Spec->File
```

<a id="sym-987078"></a>

## TraceServices::FLogProvider::FLogProvider::__anonfb11fbb90402

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 37 · function

```
TraceServices::FLogProvider::FLogProvider::__anonfb11fbb90402(const FLogMessageInternal& Message)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Возвращает Message.Spec->Line
```

<a id="sym-987079"></a>

## TraceServices::FLogProvider::~FLogProvider

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 44 · function

```
TraceServices::FLogProvider::~FLogProvider()
```

AST · строки 44–54

```
46 Перебор — for (const auto& KV : MissingLogPoints)
48   Если (KV.Value.FormatArgs)
50     Вызывает FMemory::Free(KV.Value.FormatArgs)
53 Вызывает MissingLogPoints.Reset()
```

<a id="sym-987080"></a>

## TraceServices::FLogProvider::RegisterCategory

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 56 · function

```
uint64 TraceServices::FLogProvider::RegisterCategory()
```

AST · строки 56–60

```
58 Объявляет — static uint64 IdGenerator = 0;
59 Возвращает IdGenerator++
```

<a id="sym-987081"></a>

## TraceServices::FLogProvider::GetCategory

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 62 · function

```
FLogCategoryInfo & TraceServices::FLogProvider::GetCategory(uint64 CategoryPointer)
```

Границы Ctags · строки 62–78

```
64 Вызывает Session.WriteAccessCheck()
65 Объявляет — FLogCategoryInfo** FoundCategory = CategoryMap.Find(CategoryPointer);
66 Если (FoundCategory)
68   Возвращает **FoundCategory
70 Иначе
72   Объявляет — FLogCategoryInfo& Category = Categories.PushBack();
73   Записывает в Category.Name значение TEXT("N/A")
74   Записывает в Category.DefaultVerbosity значение ELogVerbosity::All
75   Вызывает CategoryMap.Add(CategoryPointer, &Category)
76   Возвращает Category
```

<a id="sym-987082"></a>

## TraceServices::FLogProvider::GetMessageSpec

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 80 · function

```
FLogMessageSpec & TraceServices::FLogProvider::GetMessageSpec(uint64 LogPoint)
```

Границы Ctags · строки 80–94

```
82 Вызывает Session.WriteAccessCheck()
83 Объявляет — FLogMessageSpec** FoundMessageSpec = SpecMap.Find(LogPoint);
84 Если (FoundMessageSpec)
86   Возвращает **FoundMessageSpec
88 Иначе
90   Объявляет — FLogMessageSpec& Spec = MessageSpecs.PushBack();
91   Вызывает SpecMap.Add(LogPoint, &Spec)
92   Возвращает Spec
```

<a id="sym-987083"></a>

## TraceServices::FLogProvider::UpdateMessageCategory

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 96 · function

```
void TraceServices::FLogProvider::UpdateMessageCategory(uint64 LogPoint,uint64 InCategoryPointer)
```

AST · строки 96–101

```
98 Вызывает Session.WriteAccessCheck()
99 Объявляет — FLogMessageSpec& LogMessageSpec = GetMessageSpec(LogPoint);
100 Записывает в LogMessageSpec.Category значение &GetCategory(InCategoryPointer)
```

<a id="sym-987084"></a>

## TraceServices::FLogProvider::UpdateMessageFormatString

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 103 · function

```
void TraceServices::FLogProvider::UpdateMessageFormatString(uint64 LogPoint,const TCHAR * InFormatString)
```

AST · строки 103–108

```
105 Вызывает Session.WriteAccessCheck()
106 Объявляет — FLogMessageSpec& LogMessageSpec = GetMessageSpec(LogPoint);
107 Записывает в LogMessageSpec.FormatString значение InFormatString
```

<a id="sym-987085"></a>

## TraceServices::FLogProvider::UpdateMessageFile

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 110 · function

```
void TraceServices::FLogProvider::UpdateMessageFile(uint64 LogPoint,const TCHAR * InFile,int32 InLine)
```

AST · строки 110–116

```
112 Вызывает Session.WriteAccessCheck()
113 Объявляет — FLogMessageSpec& LogMessageSpec = GetMessageSpec(LogPoint);
114 Записывает в LogMessageSpec.File значение InFile
115 Записывает в LogMessageSpec.Line значение InLine
```

<a id="sym-987086"></a>

## TraceServices::FLogProvider::UpdateMessageVerbosity

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 118 · function

```
void TraceServices::FLogProvider::UpdateMessageVerbosity(uint64 LogPoint,ELogVerbosity::Type InVerbosity)
```

AST · строки 118–123

```
120 Вызывает Session.WriteAccessCheck()
121 Объявляет — FLogMessageSpec& LogMessageSpec = GetMessageSpec(LogPoint);
122 Записывает в LogMessageSpec.Verbosity значение InVerbosity
```

<a id="sym-987087"></a>

## TraceServices::FLogProvider::UpdateMessageSpec

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 125 · function

```
void TraceServices::FLogProvider::UpdateMessageSpec(uint64 LogPoint,uint64 InCategoryPointer,const TCHAR * InFormatString,const TCHAR * InFile,int32 InLine,ELogVerbosity::Type InVerbosity)
```

AST · строки 125–135

```
127 Вызывает Session.WriteAccessCheck()
128 Объявляет — FLogMessageSpec& LogMessageSpec = GetMessageSpec(LogPoint);
129 Записывает в LogMessageSpec.Category значение &GetCategory(InCategoryPointer)
130 Записывает в LogMessageSpec.FormatString значение InFormatString
131 Записывает в LogMessageSpec.File значение InFile
132 Записывает в LogMessageSpec.Line значение InLine
133 Записывает в LogMessageSpec.Verbosity значение InVerbosity
134 Вызывает UpdateMessageSpec(LogPoint)
```

<a id="sym-987088"></a>

## TraceServices::FLogProvider::UpdateMessageSpec

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 137 · function

```
void TraceServices::FLogProvider::UpdateMessageSpec(uint64 LogPoint)
```

AST · строки 137–169

```
139 Вызывает Session.WriteAccessCheck()
141 Если (!MissingLogPoints.Contains(LogPoint))
143   Завершает вызов без значения
146 Объявляет — FLogMessageSpec** FoundMessageSpec = SpecMap.Find(LogPoint);
147 Если (!FoundMessageSpec)
149   Завершает вызов без значения
151 Объявляет — const FLogMessageSpec* Spec = *FoundMessageSpec;
152 Вызывает check(Spec != nullptr)
154 Объявляет — TArray<FMissingMessage> MissingMessages;
155 Вызывает MissingLogPoints.MultiFind(LogPoint, MissingMessages, false)
156 Перебор — for (const FMissingMessage& MissingMessage : MissingMessages)
158   Вызывает check(MissingMessage.Index < Messages.Num())
159   Объявляет — FLogMessageInternal& InternalMessage = Messages[MissingMessage.Index];
160   Вызывает check(InternalMessage.Spec == Spec)
161   Вызывает FFormatArgsHelper::Format(FormatBuffer, FormatBufferSize - 1, TempBuffer, FormatBufferSize - 1, Spec->FormatString, MissingMessage.FormatArgs)
162   Записывает в InternalMessage.Message значение Session.StoreString(FormatBuffer)
163   Если (MissingMessage.FormatArgs)
165     Вызывает FMemory::Free(MissingMessage.FormatArgs)
168 Вызывает MissingLogPoints.Remove(LogPoint)
```

<a id="sym-987089"></a>

## TraceServices::FLogProvider::AppendMessageInternal

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 171 · function

```
FLogMessageInternal & TraceServices::FLogProvider::AppendMessageInternal(double Time,uint64 * OutIndex)
```

Границы Ctags · строки 171–198

```
174 Объявляет — uint64 Index = TraceServices::PagedArrayAlgo::UpperBoundBy(Messages, Time, [](const FLogMessageInternal& Item) { return Item.Time; });
177 Если (Index < Messages.Num())
179   Операция — ++NumInserts
182 Перебор — for (auto& KV : MissingLogPoints)
184   Если (KV.Value.Index >= Index)
186     Операция — KV.Value.Index++
190 Если (OutIndex)
192   Записывает в *OutIndex значение Index
195 Объявляет — FLogMessageInternal& InternalMessage = Messages.Insert(Index);
196 Записывает в InternalMessage.Time значение Time
197 Возвращает InternalMessage
```

<a id="sym-987090"></a>

## TraceServices::FLogProvider::AppendMessageInternal::__anonfb11fbb90502

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 175 · function

```
TraceServices::FLogProvider::AppendMessageInternal::__anonfb11fbb90502(const FLogMessageInternal& Item)
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — []
175 Возвращает Item.Time
```

<a id="sym-987091"></a>

## TraceServices::FLogProvider::AppendUnknownMessageInternal

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 200 · function

```
void TraceServices::FLogProvider::AppendUnknownMessageInternal(uint64 LogPoint,double Time,const FStringView Message)
```

AST · строки 200–212

```
202 Объявляет — FLogMessageSpec& Spec = GetMessageSpec(~0ull);
203 Объявляет — FLogCategoryInfo& Category = GetCategory(~0ull);
204 Записывает в Spec.Category значение &Category
205 Записывает в Spec.Line значение 0
206 Записывает в Spec.Verbosity значение ELogVerbosity::Error
207 Записывает в Spec.FormatString значение TEXT("%s")
209 Объявляет — FLogMessageInternal& InternalMessage = AppendMessageInternal(Time);
210 Записывает в InternalMessage.Spec значение &Spec
211 Записывает в InternalMessage.Message значение Session.StoreString(*FString::Printf(TEXT("Unknown log message spec (LogPoint=0x%llX)! Message: \"%.*s\""), LogPoint, Message.Len(), Message.GetData()))
```

<a id="sym-987092"></a>

## TraceServices::FLogProvider::AppendMessage

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 214 · function

```
void TraceServices::FLogProvider::AppendMessage(uint64 LogPoint,double Time,const uint8 * FormatArgs)
```

AST · строки 214–234

```
216 Вызывает Session.WriteAccessCheck()
217 Объявляет — FLogMessageSpec* Spec = SpecMap.FindRef(LogPoint);
218 Если (Spec)
220   Если (Spec->Verbosity != ELogVerbosity::SetColor)
222     Объявляет — FLogMessageInternal& InternalMessage = AppendMessageInternal(Time);
223     Записывает в InternalMessage.Spec значение Spec
224     Вызывает FFormatArgsHelper::Format(FormatBuffer, FormatBufferSize - 1, TempBuffer, FormatBufferSize - 1, Spec->FormatString, FormatArgs)
225     Записывает в InternalMessage.Message значение Session.StoreString(FormatBuffer)
228 Иначе
230   Вызывает FFormatArgsHelper::Format(FormatBuffer, FormatBufferSize - 1, TempBuffer, FormatBufferSize - 1, TEXT("%s"), FormatArgs)
231   Вызывает AppendUnknownMessageInternal(LogPoint, Time, FStringView(FormatBuffer))
233 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-987093"></a>

## TraceServices::FLogProvider::AppendMessage

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 236 · function

```
void TraceServices::FLogProvider::AppendMessage(uint64 LogPoint,double Time,TArrayView<const uint8> FormatArgsView)
```

AST · строки 236–277

```
238 Вызывает Session.WriteAccessCheck()
240 Объявляет — FLogMessageSpec* Spec = SpecMap.FindRef(LogPoint);
241 Если (Spec)
243   Если (Spec->Verbosity != ELogVerbosity::SetColor)
245     Объявляет — FLogMessageInternal& InternalMessage = AppendMessageInternal(Time);
246     Записывает в InternalMessage.Spec значение Spec
247     Вызывает FFormatArgsHelper::Format(FormatBuffer, FormatBufferSize - 1, TempBuffer, FormatBufferSize - 1, Spec->FormatString, FormatArgsView.GetData())
248     Записывает в InternalMessage.Message значение Session.StoreString(FormatBuffer)
251 Иначе
253   Записывает в Spec значение &GetMessageSpec(LogPoint)
254   Объявляет — FLogCategoryInfo& Category = GetCategory(~0ull);
255   Записывает в Spec->Category значение &Category
256   Записывает в Spec->Line значение 0
257   Записывает в Spec->Verbosity значение ELogVerbosity::Error
258   Записывает в Spec->FormatString значение TEXT("%s")
260   Объявляет — uint64 Index = 0;
261   Объявляет — FLogMessageInternal& InternalMessage = AppendMessageInternal(Time, &Index);
262   Записывает в InternalMessage.Spec значение Spec
263   Вызывает FFormatArgsHelper::Format(FormatBuffer, FormatBufferSize - 1, TempBuffer, FormatBufferSize - 1, TEXT("%s"), FormatArgsView.GetData())
264   Объявляет — FStringView Message(FormatBuffer);
265   Записывает в InternalMessage.Message значение Session.StoreString(*FString::Printf(TEXT("Unknown log message spec (LogPoint=0x%llX)! Message: \"%.*s\""), LogPoint, Message.Len(), Message.GetData()))
266   Объявляет — uint8* FormatArgs = nullptr;
267   Если (FormatArgsView.Num() > 0)
269     Записывает в FormatArgs значение (uint8*)FMemory::Malloc(FormatArgsView.Num())
270     Вызывает FMemory::Memcpy(FormatArgs, FormatArgsView.GetData(), FormatArgsView.Num())
272   Вызывает MissingLogPoints.Add(LogPoint, { Index, FormatArgs })
273   Операция — ++NumUnknownSpecs
276 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-987094"></a>

## TraceServices::FLogProvider::AppendMessage

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 279 · function

```
void TraceServices::FLogProvider::AppendMessage(uint64 LogPoint,double Time,const TCHAR * StoredText)
```

AST · строки 279–302

```
281 Вызывает Session.WriteAccessCheck()
283 Объявляет — FLogMessageSpec* Spec = SpecMap.FindRef(LogPoint);
284 Если (!Spec)
286   Записывает в Spec значение &GetMessageSpec(LogPoint)
287   Объявляет — FLogCategoryInfo& Category = GetCategory(~0ull);
288   Записывает в Spec->Category значение &Category
289   Записывает в Spec->Line значение 0
290   Записывает в Spec->Verbosity значение ELogVerbosity::Error
291   Записывает в Spec->FormatString значение TEXT("%s")
294 Если (Spec->Verbosity != ELogVerbosity::SetColor)
296   Объявляет — FLogMessageInternal& InternalMessage = AppendMessageInternal(Time);
297   Записывает в InternalMessage.Spec значение Spec
298   Записывает в InternalMessage.Message значение StoredText
301 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-987095"></a>

## TraceServices::FLogProvider::AppendMessage

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 304 · function

```
void TraceServices::FLogProvider::AppendMessage(uint64 LogPoint,double Time,const FStringView Message)
```

AST · строки 304–324

```
306 Вызывает Session.WriteAccessCheck()
308 Объявляет — FLogMessageSpec* Spec = SpecMap.FindRef(LogPoint);
309 Если (Spec)
311   Если (Spec->Verbosity != ELogVerbosity::SetColor)
313     Объявляет — FLogMessageInternal& InternalMessage = AppendMessageInternal(Time);
314     Записывает в InternalMessage.Spec значение Spec
315     Записывает в InternalMessage.Message значение Session.StoreString(Message)
318 Иначе
320   Вызывает AppendUnknownMessageInternal(LogPoint, Time, Message)
323 Вызывает Session.UpdateDurationSeconds(Time)
```

<a id="sym-987096"></a>

## TraceServices::FLogProvider::ReadMessage

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 326 · function

```
bool TraceServices::FLogProvider::ReadMessage(uint64 Index,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

AST · строки 326–338

```
328 Вызывает Session.ReadAccessCheck()
330 Если (Index >= Messages.Num())
332   Возвращает false
335 Вызывает ConstructMessage(Messages[Index], Index, Callback)
337 Возвращает true
```

<a id="sym-987097"></a>

## TraceServices::FLogProvider::EnumerateMessagesByIndex

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 340 · function

```
void TraceServices::FLogProvider::EnumerateMessagesByIndex(uint64 StartIndex,uint64 EndIndex,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

AST · строки 340–358

```
342 Вызывает Session.ReadAccessCheck()
344 Объявляет — uint64 Count = Messages.Num();
345 Если (EndIndex > Count)
347   Записывает в EndIndex значение Count
349 Если (StartIndex >= EndIndex)
351   Завершает вызов без значения
354 Цикл — for (auto It = Messages.GetIteratorFromItem(StartIndex); It && It.GetCurrentItemIndex() < EndIndex; ++It)
356   Вызывает ConstructMessage(*It.GetCurrentItem(), It.GetCurrentItemIndex(), Callback)
```

<a id="sym-987098"></a>

## TraceServices::FLogProvider::EnumerateMessages

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 360 · function

```
void TraceServices::FLogProvider::EnumerateMessages(double StartTime,double EndTime,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

AST · строки 360–393

```
362 Вызывает Session.ReadAccessCheck()
364 Если (StartTime > EndTime)
366   Завершает вызов без значения
369 Объявляет — uint64 MessageCount = Messages.Num();
370 Если (MessageCount == 0)
372   Завершает вызов без значения
376 Объявляет — uint64 StartIndex = TraceServices::PagedArrayAlgo::LowerBoundBy(Messages, StartTime, [](const FLogMessageInternal& Item) { return Item.Time; });
378 Если (StartIndex >= Messages.Num())
380   Завершает вызов без значения
384 Цикл — for (auto It = Messages.GetIteratorFromItem(StartIndex); It; ++It)
386   Объявляет — double Time = It.GetCurrentItem()->Time;
387   Если (Time > EndTime)
389     Выходит из ближайшего цикла или switch — break;
391   Вызывает ConstructMessage(*It.GetCurrentItem(), It.GetCurrentItemIndex(), Callback)
```

<a id="sym-987099"></a>

## TraceServices::FLogProvider::EnumerateMessages::__anonfb11fbb90602

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 377 · function

```
TraceServices::FLogProvider::EnumerateMessages::__anonfb11fbb90602(const FLogMessageInternal& Item)
```

Лямбда AST · строки 377–377

```
377 Захват лямбды — []
377 Возвращает Item.Time
```

<a id="sym-987100"></a>

## TraceServices::FLogProvider::ReverseEnumerateMessages

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 395 · function

```
void TraceServices::FLogProvider::ReverseEnumerateMessages(double StartTime,double EndTime,TFunctionRef<bool (const FLogMessageInfo &)> Callback) const
```

AST · строки 395–433

```
397 Вызывает Session.ReadAccessCheck()
399 Если (StartTime < EndTime)
401   Завершает вызов без значения
404 Объявляет — uint64 MessageCount = Messages.Num();
405 Если (MessageCount == 0)
407   Завершает вызов без значения
411 Объявляет — uint64 StartIndex = TraceServices::PagedArrayAlgo::LowerBoundBy(Messages, StartTime, [](const FLogMessageInternal& Item) { return Item.Time; });
413 Если (StartIndex == 0 || StartIndex >= Messages.Num())
415   Завершает вызов без значения
417 Операция — --StartIndex
420 Цикл — for (auto It = Messages.GetIteratorFromItem(StartIndex); It; --It)
422   Объявляет — double Time = It.GetCurrentItem()->Time;
423   Если (Time < EndTime)
425     Выходит из ближайшего цикла или switch — break;
428   Если (ConstructMessage(*It.GetCurrentItem(), It.GetCurrentItemIndex(), Callback))
430     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-987101"></a>

## TraceServices::FLogProvider::ReverseEnumerateMessages::__anonfb11fbb90702

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 412 · function

```
TraceServices::FLogProvider::ReverseEnumerateMessages::__anonfb11fbb90702(const FLogMessageInternal& Item)
```

Лямбда AST · строки 412–412

```
412 Захват лямбды — []
412 Возвращает Item.Time
```

<a id="sym-987102"></a>

## TraceServices::FLogProvider::LowerBoundByTime

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 435 · function

```
uint64 TraceServices::FLogProvider::LowerBoundByTime(double Time) const
```

AST · строки 435–441

```
437 Вызывает Session.ReadAccessCheck()
439 Возвращает TraceServices::PagedArrayAlgo::LowerBoundBy(Messages, Time, [](const FLogMessageInternal& Item) { return Item.Time; })
```

<a id="sym-987103"></a>

## TraceServices::FLogProvider::LowerBoundByTime::__anonfb11fbb90802

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 440 · function

```
TraceServices::FLogProvider::LowerBoundByTime::__anonfb11fbb90802(const FLogMessageInternal& Item)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — []
440 Возвращает Item.Time
```

<a id="sym-987104"></a>

## TraceServices::FLogProvider::UpperBoundByTime

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 443 · function

```
uint64 TraceServices::FLogProvider::UpperBoundByTime(double Time) const
```

AST · строки 443–449

```
445 Вызывает Session.ReadAccessCheck()
447 Возвращает TraceServices::PagedArrayAlgo::UpperBoundBy(Messages, Time, [](const FLogMessageInternal& Item) { return Item.Time; })
```

<a id="sym-987105"></a>

## TraceServices::FLogProvider::UpperBoundByTime::__anonfb11fbb90902

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 448 · function

```
TraceServices::FLogProvider::UpperBoundByTime::__anonfb11fbb90902(const FLogMessageInternal& Item)
```

Лямбда AST · строки 448–448

```
448 Захват лямбды — []
448 Возвращает Item.Time
```

<a id="sym-987106"></a>

## TraceServices::FLogProvider::BinarySearchClosestByTime

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 451 · function

```
uint64 TraceServices::FLogProvider::BinarySearchClosestByTime(double Time) const
```

AST · строки 451–457

```
453 Вызывает Session.ReadAccessCheck()
455 Возвращает TraceServices::PagedArrayAlgo::BinarySearchClosestBy(Messages, Time, [](const FLogMessageInternal& Item) { return Item.Time; })
```

<a id="sym-987107"></a>

## TraceServices::FLogProvider::BinarySearchClosestByTime::__anonfb11fbb90a02

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 456 · function

```
TraceServices::FLogProvider::BinarySearchClosestByTime::__anonfb11fbb90a02(const FLogMessageInternal& Item)
```

Лямбда AST · строки 456–456

```
456 Захват лямбды — []
456 Возвращает Item.Time
```

<a id="sym-987108"></a>

## TraceServices::FLogProvider::ConstructMessage

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 459 · function

```
bool TraceServices::FLogProvider::ConstructMessage(const FLogMessageInternal & InternalMessage,uint64 Index,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

AST · строки 459–471

```
461 Объявляет — FLogMessageInfo Message;
462 Записывает в Message.Index значение Index
463 Записывает в Message.Time значение InternalMessage.Time
464 Записывает в Message.Category значение InternalMessage.Spec->Category
465 Записывает в Message.File значение InternalMessage.Spec->File
466 Записывает в Message.Line значение InternalMessage.Spec->Line
467 Записывает в Message.Verbosity значение InternalMessage.Spec->Verbosity
468 Записывает в Message.Message значение InternalMessage.Message
469 Вызывает Callback(Message)
470 Возвращает true
```

<a id="sym-987109"></a>

## TraceServices::FLogProvider::ConstructMessage

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 473 · function

```
bool TraceServices::FLogProvider::ConstructMessage(const FLogMessageInternal & InternalMessage,uint64 Index,TFunctionRef<bool (const FLogMessageInfo &)> Callback) const
```

AST · строки 473–484

```
475 Объявляет — FLogMessageInfo Message;
476 Записывает в Message.Index значение Index
477 Записывает в Message.Time значение InternalMessage.Time
478 Записывает в Message.Category значение InternalMessage.Spec->Category
479 Записывает в Message.File значение InternalMessage.Spec->File
480 Записывает в Message.Line значение InternalMessage.Spec->Line
481 Записывает в Message.Verbosity значение InternalMessage.Spec->Verbosity
482 Записывает в Message.Message значение InternalMessage.Message
483 Возвращает Callback(Message)
```

<a id="sym-987110"></a>

## TraceServices::FLogProvider::EnumerateCategories

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 486 · function

```
void TraceServices::FLogProvider::EnumerateCategories(TFunctionRef<void (const FLogCategoryInfo &)> Callback) const
```

AST · строки 486–493

```
488 Вызывает Session.ReadAccessCheck()
489 Цикл — for (auto Iterator = Categories.GetIteratorFromItem(0); Iterator; ++Iterator)
491   Вызывает Callback(*Iterator)
```

<a id="sym-987111"></a>

## TraceServices::GetLogProviderName

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 495 · function

```
FName TraceServices::GetLogProviderName()
```

AST · строки 495–499

```
497 Объявляет — static const FName Name("LogProvider");
498 Возвращает Name
```

<a id="sym-987112"></a>

## TraceServices::ReadLogProvider

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 501 · function

```
const ILogProvider & TraceServices::ReadLogProvider(const IAnalysisSession & Session)
```

Границы Ctags · строки 501–504

```
503 Возвращает *Session.ReadProvider<ILogProvider>(GetLogProviderName())
```

<a id="sym-987113"></a>

## TraceServices::EditLogProvider

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 506 · function

```
IEditableLogProvider & TraceServices::EditLogProvider(IAnalysisSession & Session)
```

Границы Ctags · строки 506–509

```
508 Возвращает *Session.EditProvider<IEditableLogProvider>(GetLogProviderName())
```

<a id="sym-987114"></a>

## TraceServices::FormatString

Source/Developer/TraceServices/Private/Model/Log.cpp, строка 511 · function

```
void TraceServices::FormatString(TCHAR * OutputString,uint32 OutputStringCount,const TCHAR * FormatString,const uint8 * FormatArgs)
```

AST · строки 511–515

```
513 Объявляет — TCHAR* TempBuffer = (TCHAR*)FMemory_Alloca(OutputStringCount * sizeof(TCHAR));
514 Вызывает FFormatArgsHelper::Format(OutputString, OutputStringCount - 1, TempBuffer, OutputStringCount - 1, FormatString, FormatArgs)
```

<a id="sym-987115"></a>

## TraceServices::FLogProvider::FLogProvider

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 42 · prototype

```
TraceServices::FLogProvider::FLogProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987074)

<a id="sym-987116"></a>

## TraceServices::FLogProvider::~FLogProvider

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 43 · prototype

```
TraceServices::FLogProvider::~FLogProvider()
```

[Разбор связанной реализации](symbols-0988.md#sym-987079)

<a id="sym-987117"></a>

## TraceServices::FLogProvider::GetMessageCount

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 48 · function

```
uint64 TraceServices::FLogProvider::GetMessageCount() const
```

AST · строки 48–48

```
48 Вызывает Session.ReadAccessCheck()
48 Возвращает Messages.Num()
```

<a id="sym-987118"></a>

## TraceServices::FLogProvider::ReadMessage

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 49 · prototype

```
bool TraceServices::FLogProvider::ReadMessage(uint64 Index,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987096)

<a id="sym-987119"></a>

## TraceServices::FLogProvider::EnumerateMessagesByIndex

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 50 · prototype

```
void TraceServices::FLogProvider::EnumerateMessagesByIndex(uint64 StartIndex,uint64 EndIndex,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987097)

<a id="sym-987120"></a>

## TraceServices::FLogProvider::EnumerateMessages

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 51 · prototype

```
void TraceServices::FLogProvider::EnumerateMessages(double StartTime,double EndTime,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987098)

<a id="sym-987121"></a>

## TraceServices::FLogProvider::ReverseEnumerateMessages

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 52 · prototype

```
void TraceServices::FLogProvider::ReverseEnumerateMessages(double StartTime,double EndTime,TFunctionRef<bool (const FLogMessageInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987100)

<a id="sym-987122"></a>

## TraceServices::FLogProvider::LowerBoundByTime

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 54 · prototype

```
uint64 TraceServices::FLogProvider::LowerBoundByTime(double Time) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987102)

<a id="sym-987123"></a>

## TraceServices::FLogProvider::UpperBoundByTime

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 55 · prototype

```
uint64 TraceServices::FLogProvider::UpperBoundByTime(double Time) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987104)

<a id="sym-987124"></a>

## TraceServices::FLogProvider::BinarySearchClosestByTime

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 56 · prototype

```
uint64 TraceServices::FLogProvider::BinarySearchClosestByTime(double Time) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987106)

<a id="sym-987125"></a>

## TraceServices::FLogProvider::GetMessageSpecCount

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 58 · function

```
uint64 TraceServices::FLogProvider::GetMessageSpecCount() const
```

AST · строки 58–58

```
58 Вызывает Session.ReadAccessCheck()
58 Возвращает MessageSpecs.Num()
```

<a id="sym-987126"></a>

## TraceServices::FLogProvider::GetCategoryCount

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 60 · function

```
uint64 TraceServices::FLogProvider::GetCategoryCount() const
```

AST · строки 60–60

```
60 Вызывает Session.ReadAccessCheck()
60 Возвращает Categories.Num()
```

<a id="sym-987127"></a>

## TraceServices::FLogProvider::EnumerateCategories

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 61 · prototype

```
void TraceServices::FLogProvider::EnumerateCategories(TFunctionRef<void (const FLogCategoryInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987110)

<a id="sym-987128"></a>

## TraceServices::FLogProvider::GetMessagesTable

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 63 · function

```
const IUntypedTable & TraceServices::FLogProvider::GetMessagesTable() const
```

Границы Ctags · строки 63–63

```
63 Возвращает MessagesTable
```

<a id="sym-987129"></a>

## TraceServices::FLogProvider::GetInsertCount

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 65 · function

```
uint64 TraceServices::FLogProvider::GetInsertCount() const
```

AST · строки 65–65

```
65 Вызывает Session.ReadAccessCheck()
65 Возвращает NumInserts
```

<a id="sym-987130"></a>

## TraceServices::FLogProvider::GetUnknownSpecTotalCount

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 66 · function

```
uint64 TraceServices::FLogProvider::GetUnknownSpecTotalCount() const
```

AST · строки 66–66

```
66 Вызывает Session.ReadAccessCheck()
66 Возвращает NumUnknownSpecs
```

<a id="sym-987131"></a>

## TraceServices::FLogProvider::GetUnresolvedSpecCount

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 67 · function

```
uint64 TraceServices::FLogProvider::GetUnresolvedSpecCount() const
```

AST · строки 67–67

```
67 Вызывает Session.ReadAccessCheck()
67 Возвращает uint64(MissingLogPoints.Num())
```

<a id="sym-987132"></a>

## TraceServices::FLogProvider::RegisterCategory

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 72 · prototype

```
uint64 TraceServices::FLogProvider::RegisterCategory()
```

[Разбор связанной реализации](symbols-0988.md#sym-987080)

<a id="sym-987133"></a>

## TraceServices::FLogProvider::GetCategory

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 73 · prototype

```
FLogCategoryInfo & TraceServices::FLogProvider::GetCategory(uint64 CategoryPointer)
```

[Разбор связанной реализации](symbols-0988.md#sym-987081)

<a id="sym-987134"></a>

## TraceServices::FLogProvider::GetMessageSpec

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 75 · prototype

```
FLogMessageSpec & TraceServices::FLogProvider::GetMessageSpec(uint64 LogPoint)
```

[Разбор связанной реализации](symbols-0988.md#sym-987082)

<a id="sym-987135"></a>

## TraceServices::FLogProvider::UpdateMessageCategory

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 76 · prototype

```
void TraceServices::FLogProvider::UpdateMessageCategory(uint64 LogPoint,uint64 InCategoryPointer)
```

[Разбор связанной реализации](symbols-0988.md#sym-987083)

<a id="sym-987136"></a>

## TraceServices::FLogProvider::UpdateMessageFormatString

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 77 · prototype

```
void TraceServices::FLogProvider::UpdateMessageFormatString(uint64 LogPoint,const TCHAR * InFormatString)
```

[Разбор связанной реализации](symbols-0988.md#sym-987084)

<a id="sym-987137"></a>

## TraceServices::FLogProvider::UpdateMessageFile

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 78 · prototype

```
void TraceServices::FLogProvider::UpdateMessageFile(uint64 LogPoint,const TCHAR * InFile,int32 InLine)
```

[Разбор связанной реализации](symbols-0988.md#sym-987085)

<a id="sym-987138"></a>

## TraceServices::FLogProvider::UpdateMessageVerbosity

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 79 · prototype

```
void TraceServices::FLogProvider::UpdateMessageVerbosity(uint64 LogPoint,ELogVerbosity::Type InVerbosity)
```

[Разбор связанной реализации](symbols-0988.md#sym-987086)

<a id="sym-987139"></a>

## TraceServices::FLogProvider::UpdateMessageSpec

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 80 · prototype

```
void TraceServices::FLogProvider::UpdateMessageSpec(uint64 LogPoint,uint64 InCategoryPointer,const TCHAR * InFormatString,const TCHAR * InFile,int32 InLine,ELogVerbosity::Type InVerbosity)
```

[Разбор связанной реализации](symbols-0988.md#sym-987087)

<a id="sym-987140"></a>

## TraceServices::FLogProvider::UpdateMessageSpec

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 81 · prototype

```
void TraceServices::FLogProvider::UpdateMessageSpec(uint64 LogPoint)
```

[Разбор связанной реализации](symbols-0988.md#sym-987088)

<a id="sym-987141"></a>

## TraceServices::FLogProvider::AppendMessage

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 83 · prototype

```
void TraceServices::FLogProvider::AppendMessage(uint64 LogPoint,double Time,const uint8 * FormatArgs)
```

[Разбор связанной реализации](symbols-0988.md#sym-987092)

<a id="sym-987142"></a>

## TraceServices::FLogProvider::AppendMessage

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 84 · prototype

```
void TraceServices::FLogProvider::AppendMessage(uint64 LogPoint,double Time,TArrayView<const uint8> FormatArgsView)
```

[Разбор связанной реализации](symbols-0988.md#sym-987093)

<a id="sym-987143"></a>

## TraceServices::FLogProvider::AppendMessage

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 85 · prototype

```
void TraceServices::FLogProvider::AppendMessage(uint64 LogPoint,double Time,const TCHAR * StoredText)
```

[Разбор связанной реализации](symbols-0988.md#sym-987094)

<a id="sym-987144"></a>

## TraceServices::FLogProvider::AppendMessage

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 86 · prototype

```
void TraceServices::FLogProvider::AppendMessage(uint64 LogPoint,double Time,const FStringView Message)
```

[Разбор связанной реализации](symbols-0988.md#sym-987095)

<a id="sym-987145"></a>

## TraceServices::FLogProvider::AppendMessageInternal

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 91 · prototype

```
FLogMessageInternal & TraceServices::FLogProvider::AppendMessageInternal(double Time,uint64 * OutIndex=nullptr)
```

[Разбор связанной реализации](symbols-0988.md#sym-987089)

<a id="sym-987146"></a>

## TraceServices::FLogProvider::AppendUnknownMessageInternal

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 92 · prototype

```
void TraceServices::FLogProvider::AppendUnknownMessageInternal(uint64 LogPoint,double Time,const FStringView Message)
```

[Разбор связанной реализации](symbols-0988.md#sym-987091)

<a id="sym-987147"></a>

## TraceServices::FLogProvider::ConstructMessage

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 93 · prototype

```
bool TraceServices::FLogProvider::ConstructMessage(const FLogMessageInternal & InternalMessage,uint64 Index,TFunctionRef<void (const FLogMessageInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987108)

<a id="sym-987148"></a>

## TraceServices::FLogProvider::ConstructMessage

Source/Developer/TraceServices/Private/Model/LogPrivate.h, строка 94 · prototype

```
bool TraceServices::FLogProvider::ConstructMessage(const FLogMessageInternal & InternalMessage,uint64 Index,TFunctionRef<bool (const FLogMessageInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987109)

<a id="sym-987149"></a>

## TraceServices::FMemoryProvider::FMemoryProvider

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 13 · function

```
TraceServices::FMemoryProvider::FMemoryProvider(IAnalysisSession & InSession)
```

AST · строки 13–19

```
14 Инициализирует — : Session(InSession) , SnapshotTimes(Session.GetLinearAllocator(), 8 * 1024)
17 Записывает в bIsInitialized значение true
18 Вызывает InternalAddTagSetSpec((FMemoryTagSetId)0, TEXT("Default"))
```

<a id="sym-987150"></a>

## TraceServices::FMemoryProvider::~FMemoryProvider

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 21 · function

```
TraceServices::FMemoryProvider::~FMemoryProvider()
```

AST · строки 21–53

```
23 Записывает в bIsInitialized значение false
25 Перебор — for (FTrackerData* Tracker : AvailableTrackers)
27   Если (Tracker)
29     Операция — delete Tracker->Info
30     Операция — delete Tracker
33 Вызывает AvailableTrackers.Reset()
34 Записывает в NumTrackers значение 0
36 Перебор — for (FTagSetData* TagSet : AvailableTagSets)
38   Если (TagSet)
40     Операция — delete TagSet->Info
41     Операция — delete TagSet
44 Вызывает AvailableTagSets.Reset()
45 Записывает в NumTagSets значение 0
47 Перебор — for (FMemoryTagInfo* TagInfo : AvailableTags)
49   Операция — delete TagInfo
51 Вызывает AvailableTags.Reset()
52 Вызывает TagMap.Reset()
```

<a id="sym-987151"></a>

## TraceServices::FMemoryProvider::AddTrackerSpec

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 55 · function

```
void TraceServices::FMemoryProvider::AddTrackerSpec(FMemoryTrackerId TrackerId,const FString & Name)
```

AST · строки 55–59

```
57 Вызывает EditAccessCheck()
58 Вызывает InternalAddTrackerSpec(TrackerId, Name)
```

<a id="sym-987152"></a>

## TraceServices::FMemoryProvider::InternalAddTrackerSpec

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 61 · function

```
void TraceServices::FMemoryProvider::InternalAddTrackerSpec(FMemoryTrackerId TrackerId,const FString & Name)
```

AST · строки 61–88

```
63 Если (TrackerId < 0 || TrackerId >= FMemoryTrackerInfo::MaxTrackers)
66   Завершает вызов без значения
69 Цикл с условием — while (AvailableTrackers.Num() <= TrackerId)
71   Вызывает AvailableTrackers.AddDefaulted()
74 Объявляет — FTrackerData* Tracker = AvailableTrackers[TrackerId];
75 Если (Tracker)
78   Вызывает check(Tracker->Info)
81   Записывает в Tracker->Info->Name значение Name
82   Завершает вызов без значения
85 Объявляет — FMemoryTrackerInfo* TrackerInfo = new FMemoryTrackerInfo({ TrackerId, Name });
86 Записывает в AvailableTrackers[(int32)TrackerId] значение new FTrackerData(TrackerInfo)
87 Операция — ++NumTrackers
```

<a id="sym-987153"></a>

## TraceServices::FMemoryProvider::GetTracker

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 90 · function

```
FMemoryProvider::FTrackerData * TraceServices::FMemoryProvider::GetTracker(FMemoryTrackerId TrackerId) const
```

AST · строки 90–97

```
92 Если (TrackerId >= 0 && TrackerId < AvailableTrackers.Num())
94   Возвращает AvailableTrackers[TrackerId]
96 Возвращает nullptr
```

<a id="sym-987154"></a>

## TraceServices::FMemoryProvider::GetOrAddTracker

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 99 · function

```
FMemoryProvider::FTrackerData * TraceServices::FMemoryProvider::GetOrAddTracker(FMemoryTrackerId TrackerId)
```

AST · строки 99–108

```
101 Объявляет — FTrackerData* Tracker = (TrackerId >= 0 && TrackerId < AvailableTrackers.Num()) ? AvailableTrackers[TrackerId] : nullptr;
102 Если (Tracker)
104   Возвращает Tracker
106 Вызывает InternalAddTrackerSpec(TrackerId, TEXT("<unknown>"))
107 Возвращает AvailableTrackers[TrackerId]
```

<a id="sym-987155"></a>

## TraceServices::FMemoryProvider::AddTagSetSpec

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 110 · function

```
void TraceServices::FMemoryProvider::AddTagSetSpec(FMemoryTagSetId TagSetId,const FString & Name)
```

AST · строки 110–114

```
112 Вызывает EditAccessCheck()
113 Вызывает InternalAddTagSetSpec(TagSetId, Name)
```

<a id="sym-987156"></a>

## TraceServices::FMemoryProvider::InternalAddTagSetSpec

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 116 · function

```
void TraceServices::FMemoryProvider::InternalAddTagSetSpec(FMemoryTagSetId TagSetId,const FString & Name)
```

AST · строки 116–144

```
118 Если (TagSetId < 0 || TagSetId >= FMemoryTagSetInfo::MaxTagSets)
121   Завершает вызов без значения
124 Цикл с условием — while (AvailableTagSets.Num() <= TagSetId)
126   Вызывает AvailableTagSets.AddDefaulted()
129 Объявляет — FTagSetData* TagSet = AvailableTagSets[TagSetId];
130 Если (TagSet)
133   Вызывает check(TagSet->Info)
136   Записывает в TagSet->Info->Name значение Name
138   Завершает вызов без значения
141 Объявляет — FMemoryTagSetInfo* TagSetInfo = new FMemoryTagSetInfo({ TagSetId, Name });
142 Записывает в AvailableTagSets[TagSetId] значение new FTagSetData(TagSetInfo)
143 Операция — ++NumTagSets
```

<a id="sym-987157"></a>

## TraceServices::FMemoryProvider::GetTagSet

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 146 · function

```
FMemoryProvider::FTagSetData * TraceServices::FMemoryProvider::GetTagSet(FMemoryTagSetId TagSetId) const
```

AST · строки 146–153

```
148 Если (TagSetId >= 0 && TagSetId < AvailableTagSets.Num())
150   Возвращает AvailableTagSets[TagSetId]
152 Возвращает nullptr
```

<a id="sym-987158"></a>

## TraceServices::FMemoryProvider::GetOrAddTagSet

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 155 · function

```
FMemoryProvider::FTagSetData * TraceServices::FMemoryProvider::GetOrAddTagSet(FMemoryTagSetId TagSetId)
```

AST · строки 155–164

```
157 Объявляет — FTagSetData* TagSet = (TagSetId >= 0 && TagSetId < AvailableTagSets.Num()) ? AvailableTagSets[TagSetId] : nullptr;
158 Если (TagSet)
160   Возвращает TagSet
162 Вызывает InternalAddTagSetSpec(TagSetId, TEXT("<unknown>"))
163 Возвращает AvailableTagSets[TagSetId]
```

<a id="sym-987159"></a>

## TraceServices::FMemoryProvider::AddTagSpec

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 166 · function

```
void TraceServices::FMemoryProvider::AddTagSpec(FMemoryTagId TagId,const FString & Name,FMemoryTagId ParentTagId,FMemoryTagSetId TagSetId)
```

AST · строки 166–170

```
168 Вызывает EditAccessCheck()
169 Вызывает InternalAddTagSpec(TagId, Name, ParentTagId, TagSetId)
```

<a id="sym-987160"></a>

## TraceServices::FMemoryProvider::InternalAddTagSpec

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 172 · function

```
void TraceServices::FMemoryProvider::InternalAddTagSpec(FMemoryTagId TagId,const FString & Name,FMemoryTagId ParentTagId,FMemoryTagSetId TagSetId)
```

AST · строки 172–211

```
174 Если (TagId == FMemoryTagInfo::InvalidTagId || TagId == -1)
177   Завершает вызов без значения
180 Если (ParentTagId == -1)
182   Записывает в ParentTagId значение FMemoryTagInfo::InvalidTagId
185 Если (TagSetId < 0 || TagSetId >= FMemoryTagSetInfo::MaxTagSets)
188   Завершает вызов без значения
190 Объявляет — FTagSetData* TagSet = GetOrAddTagSet(TagSetId);
191 Вызывает check(TagSet)
193 Объявляет — FMemoryTagInfo** FoundTagInfo = TagMap.Find(TagId);
194 Если (FoundTagInfo)
197   Записывает в (*FoundTagInfo)->ParentId значение ParentTagId
198   Записывает в (*FoundTagInfo)->TagSetId значение TagSetId
199   Записывает в (*FoundTagInfo)->Name значение Name
200   Завершает вызов без значения
203 Объявляет — uint64 Trackers = 0;
204 Объявляет — FMemoryTagInfo* TagInfo = new FMemoryTagInfo({ TagId, ParentTagId, TagSetId, Trackers, Name });
205 Вызывает TagMap.Add(TagId, TagInfo)
207 Вызывает AvailableTags.Add(TagInfo)
208 Вызывает TagSet->Tags.Add(TagId, TagInfo)
210 Операция — ++TagsSerial
```

<a id="sym-987161"></a>

## TraceServices::FMemoryProvider::AddTagSnapshot

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 213 · function

```
void TraceServices::FMemoryProvider::AddTagSnapshot(FMemoryTrackerId TrackerId,double Time,const int64 * Tags,const FMemoryTagSample * Values,uint32 TagCount)
```

AST · строки 213–276

```
215 Вызывает EditAccessCheck()
217 Если (TrackerId < 0 || TrackerId >= FMemoryTrackerInfo::MaxTrackers)
220   Завершает вызов без значения
222 Объявляет — FTrackerData* Tracker = GetOrAddTracker(TrackerId);
223 Вызывает check(Tracker)
225 Вызывает SnapshotTimes.EmplaceBack(Time)
226 Объявляет — const uint64 SampleCount = SnapshotTimes.Num();
228 Цикл — for (uint32 TagIndex = 0; TagIndex < TagCount; ++TagIndex)
230   Объявляет — const FMemoryTagId TagId = FMemoryTagId(Tags[TagIndex]);
231   Объявляет — const FMemoryTagSample& Value = Values[TagIndex];
233   Объявляет — FTagSampleData* TagSamples = Tracker->Samples.FindRef(TagId);
234   Если (!TagSamples)
236     Записывает в TagSamples значение new FTagSampleData(Session.GetLinearAllocator())
237     Вызывает Tracker->Samples.Add(TagId, TagSamples)
240   Объявляет — auto& TagValues = TagSamples->Values;
244   Объявляет — uint64 CurrentSampleCount = TagValues.Num();
245   Если (CurrentSampleCount < SampleCount - 1)
247     Объявляет — const FMemoryTagSample LastValue = (CurrentSampleCount > 0) ? TagValues.Last() : FMemoryTagSample { 0 };
248     Цикл — for (uint64 ValueIndex = SampleCount - 1; ValueIndex > CurrentSampleCount; --ValueIndex)
250       Записывает в TagValues.PushBack() значение LastValue
254   Записывает в TagValues.PushBack() значение Values[TagIndex]
255   Вызывает check(int32(TagValues.Num()) == SampleCount)
257   Если (!TagSamples->TagInfo)
260     Если (FMemoryTagInfo* TagInfo = const_cast<FMemoryTagInfo*>(GetTag(TagId)))
262       Записывает в TagSamples->TagInfo значение TagInfo
266   Если (TagSamples->TagInfo)
268     Объявляет — const uint64 TrackerFlag = 1ULL << TrackerId;
269     Если ((TagSamples->TagInfo->Trackers & TrackerFlag) == 0)
271       Обновляет TagSamples->TagInfo->Trackers операцией |= с TrackerFlag
272       Операция — ++TagsSerial
```

<a id="sym-987162"></a>

## TraceServices::FMemoryProvider::OnAnalysisCompleted

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 278 · function

```
void TraceServices::FMemoryProvider::OnAnalysisCompleted()
```

AST · строки 278–285

```
280 Вызывает EditAccessCheck()
282 Записывает в bIsCompleted значение true
284 Вызывает UE_LOGF(LogTraceServices, Log, "[MemTags] Analysis completed (%u trackers, %u tag sets, %d tags).", NumTrackers, NumTagSets, AvailableTags.Num())
```

<a id="sym-987163"></a>

## TraceServices::FMemoryProvider::GetTagSerial

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 287 · function

```
uint32 TraceServices::FMemoryProvider::GetTagSerial() const
```

AST · строки 287–291

```
289 Вызывает ReadAccessCheck()
290 Возвращает TagsSerial
```

<a id="sym-987164"></a>

## TraceServices::FMemoryProvider::GetTagCount

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 293 · function

```
uint32 TraceServices::FMemoryProvider::GetTagCount() const
```

AST · строки 293–297

```
295 Вызывает ReadAccessCheck()
296 Возвращает AvailableTags.Num()
```

<a id="sym-987165"></a>

## TraceServices::FMemoryProvider::EnumerateTags

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 299 · function

```
void TraceServices::FMemoryProvider::EnumerateTags(TFunctionRef<void (const FMemoryTagInfo &)> Callback) const
```

AST · строки 299–307

```
301 Вызывает ReadAccessCheck()
303 Перебор — for (const FMemoryTagInfo* Tag : AvailableTags)
305   Вызывает Callback(*Tag)
```

<a id="sym-987166"></a>

## TraceServices::FMemoryProvider::EnumerateTags

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 309 · function

```
void TraceServices::FMemoryProvider::EnumerateTags(FMemoryTagSetId TagSetId,TFunctionRef<void (const FMemoryTagInfo &)> Callback) const
```

AST · строки 309–323

```
311 Вызывает ReadAccessCheck()
313 Объявляет — FTagSetData* TagSet = GetTagSet(TagSetId);
314 Если (!TagSet)
316   Завершает вызов без значения
319 Перебор — for (const auto& KV : TagSet->Tags)
321   Вызывает Callback(*KV.Value)
```

<a id="sym-987167"></a>

## TraceServices::FMemoryProvider::GetTag

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 325 · function

```
const FMemoryTagInfo * TraceServices::FMemoryProvider::GetTag(FMemoryTagId TagId) const
```

AST · строки 325–329

```
327 Вызывает ReadAccessCheck()
328 Возвращает TagMap.FindRef(TagId)
```

<a id="sym-987168"></a>

## TraceServices::FMemoryProvider::GetTrackerCount

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 331 · function

```
uint32 TraceServices::FMemoryProvider::GetTrackerCount() const
```

AST · строки 331–335

```
333 Вызывает ReadAccessCheck()
334 Возвращает NumTrackers
```

<a id="sym-987169"></a>

## TraceServices::FMemoryProvider::EnumerateTrackers

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 337 · function

```
void TraceServices::FMemoryProvider::EnumerateTrackers(TFunctionRef<void (const FMemoryTrackerInfo &)> Callback) const
```

AST · строки 337–348

```
339 Вызывает ReadAccessCheck()
341 Перебор — for (const FTrackerData* Tracker : AvailableTrackers)
343   Если (Tracker)
345     Вызывает Callback(*Tracker->Info)
```

<a id="sym-987170"></a>

## TraceServices::FMemoryProvider::GetTagSetCount

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 350 · function

```
uint32 TraceServices::FMemoryProvider::GetTagSetCount() const
```

AST · строки 350–354

```
352 Вызывает ReadAccessCheck()
353 Возвращает NumTagSets
```

<a id="sym-987171"></a>

## TraceServices::FMemoryProvider::EnumerateTagSets

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 356 · function

```
void TraceServices::FMemoryProvider::EnumerateTagSets(TFunctionRef<void (const FMemoryTagSetInfo &)> Callback) const
```

AST · строки 356–367

```
358 Вызывает ReadAccessCheck()
360 Перебор — for (const FTagSetData* TagSet : AvailableTagSets)
362   Если (TagSet)
364     Вызывает Callback(*TagSet->Info)
```

<a id="sym-987172"></a>

## TraceServices::FMemoryProvider::GetTagSampleCount

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 369 · function

```
uint64 TraceServices::FMemoryProvider::GetTagSampleCount(FMemoryTrackerId TrackerId,FMemoryTagId TagId) const
```

AST · строки 369–388

```
371 Вызывает ReadAccessCheck()
373 Объявляет — FTrackerData* Tracker = GetTracker(TrackerId);
374 Если (!Tracker)
377   Возвращает 0
380 Объявляет — const FTagSampleData* TagSamples = Tracker->Samples.FindRef(TagId);
381 Если (!TagSamples)
384   Возвращает 0
387 Возвращает TagSamples->Values.Num()
```

<a id="sym-987173"></a>

## TraceServices::FMemoryProvider::EnumerateTagSamples

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 390 · function

```
void TraceServices::FMemoryProvider::EnumerateTagSamples(FMemoryTrackerId TrackerId,FMemoryTagId TagId,double StartTime,double EndTime,bool bIncludeRangeNeighbours,TFunctionRef<void (double Time,double Duration,const FMemoryTagSample &)> Callback) const
```

AST · строки 390–447

```
392 Вызывает ReadAccessCheck()
394 Объявляет — FTrackerData* Tracker = GetTracker(TrackerId);
395 Если (!Tracker)
398   Завершает вызов без значения
401 Объявляет — const FTagSampleData* TagSamples = Tracker->Samples.FindRef(TagId);
402 Если (!TagSamples)
405   Завершает вызов без значения
408 Объявляет — const TPagedArray<FMemoryTagSample>& SampleValues = TagSamples->Values;
410 Объявляет — int32 IndexStart = (int32)PagedArrayAlgo::LowerBound(SnapshotTimes, StartTime);
411 Объявляет — int32 IndexEnd = (int32)PagedArrayAlgo::UpperBound(SnapshotTimes, EndTime);
413 Если (bIncludeRangeNeighbours)
415   Записывает в IndexStart значение FMath::Max(IndexStart - 1, 0)
416   Записывает в IndexEnd значение FMath::Min(IndexEnd + 1, static_cast<int32>(SampleValues.Num()))
418 Иначе
420   Записывает в IndexStart значение FMath::Max(IndexStart, 0)
421   Записывает в IndexEnd значение FMath::Min(IndexEnd, static_cast<int32>(SampleValues.Num()))
424 Если (IndexStart >= IndexEnd)
426   Завершает вызов без значения
429 Объявляет — auto TimeIt = SnapshotTimes.GetIteratorFromItem(IndexStart);
430 Объявляет — auto ValueIt = SampleValues.GetIteratorFromItem(IndexStart);
432 Объявляет — double Time = *TimeIt;
433 Цикл — for (int32 SampleIndex = IndexStart; SampleIndex < IndexEnd; ++SampleIndex)
435   Если (TimeIt.NextItem())
437     Объявляет — double NextTime = *TimeIt;
438     Вызывает Callback(Time, NextTime - Time, SampleValues[SampleIndex])
439     Записывает в Time значение NextTime
441   Иначе
444     Вызывает Callback(Time, 0.0, *ValueIt)
```

<a id="sym-987174"></a>

## TraceServices::GetMemoryProviderName

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 449 · function

```
FName TraceServices::GetMemoryProviderName()
```

AST · строки 449–453

```
451 Объявляет — static const FName Name("MemoryProvider");
452 Возвращает Name
```

<a id="sym-987175"></a>

## TraceServices::ReadMemoryProvider

Source/Developer/TraceServices/Private/Model/Memory.cpp, строка 455 · function

```
const IMemoryProvider * TraceServices::ReadMemoryProvider(const IAnalysisSession & Session)
```

AST · строки 455–458

```
457 Возвращает Session.ReadProvider<IMemoryProvider>(GetMemoryProviderName())
```

<a id="sym-987176"></a>

## TraceServices::FMemoryProvider::FMemoryProvider

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 19 · prototype

```
TraceServices::FMemoryProvider::FMemoryProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987149)

<a id="sym-987177"></a>

## TraceServices::FMemoryProvider::~FMemoryProvider

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 20 · prototype

```
TraceServices::FMemoryProvider::~FMemoryProvider()
```

[Разбор связанной реализации](symbols-0988.md#sym-987150)

<a id="sym-987178"></a>

## TraceServices::FMemoryProvider::BeginRead

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 25 · function

```
void TraceServices::FMemoryProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GMemoryProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает Lock.BeginRead(GMemoryProviderLockState)
```

<a id="sym-987179"></a>

## TraceServices::FMemoryProvider::EndRead

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 26 · function

```
void TraceServices::FMemoryProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GMemoryProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает Lock.EndRead(GMemoryProviderLockState)
```

<a id="sym-987180"></a>

## TraceServices::FMemoryProvider::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 27 · function

```
void TraceServices::FMemoryProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GMemoryProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает Lock.ReadAccessCheck(GMemoryProviderLockState)
```

<a id="sym-987181"></a>

## TraceServices::FMemoryProvider::IsInitialized

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 29 · function

```
bool TraceServices::FMemoryProvider::IsInitialized() const
```

AST · строки 29–29

```
29 Возвращает bIsInitialized
```

<a id="sym-987182"></a>

## TraceServices::FMemoryProvider::IsCompleted

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 30 · function

```
bool TraceServices::FMemoryProvider::IsCompleted() const
```

AST · строки 30–30

```
30 Возвращает bIsCompleted
```

<a id="sym-987183"></a>

## TraceServices::FMemoryProvider::GetTagSerial

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 32 · prototype

```
uint32 TraceServices::FMemoryProvider::GetTagSerial() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987163)

<a id="sym-987184"></a>

## TraceServices::FMemoryProvider::GetTagCount

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 33 · prototype

```
uint32 TraceServices::FMemoryProvider::GetTagCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987164)

<a id="sym-987185"></a>

## TraceServices::FMemoryProvider::GetTag

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 34 · prototype

```
const FMemoryTagInfo * TraceServices::FMemoryProvider::GetTag(FMemoryTagId Id) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987167)

<a id="sym-987186"></a>

## TraceServices::FMemoryProvider::EnumerateTags

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 36 · prototype

```
void TraceServices::FMemoryProvider::EnumerateTags(TFunctionRef<void (const FMemoryTagInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987165)

<a id="sym-987187"></a>

## TraceServices::FMemoryProvider::EnumerateTags

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 37 · prototype

```
void TraceServices::FMemoryProvider::EnumerateTags(FMemoryTagSetId TagSetId,TFunctionRef<void (const FMemoryTagInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987166)

<a id="sym-987188"></a>

## TraceServices::FMemoryProvider::GetTrackerCount

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 39 · prototype

```
uint32 TraceServices::FMemoryProvider::GetTrackerCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987168)

<a id="sym-987189"></a>

## TraceServices::FMemoryProvider::EnumerateTrackers

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 40 · prototype

```
void TraceServices::FMemoryProvider::EnumerateTrackers(TFunctionRef<void (const FMemoryTrackerInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987169)

<a id="sym-987190"></a>

## TraceServices::FMemoryProvider::GetTagSetCount

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 42 · prototype

```
uint32 TraceServices::FMemoryProvider::GetTagSetCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987170)

<a id="sym-987191"></a>

## TraceServices::FMemoryProvider::EnumerateTagSets

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 43 · prototype

```
void TraceServices::FMemoryProvider::EnumerateTagSets(TFunctionRef<void (const FMemoryTagSetInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987171)

<a id="sym-987192"></a>

## TraceServices::FMemoryProvider::GetTagSampleCount

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 45 · prototype

```
uint64 TraceServices::FMemoryProvider::GetTagSampleCount(FMemoryTrackerId Tracker,FMemoryTagId Tag) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987172)

<a id="sym-987193"></a>

## TraceServices::FMemoryProvider::EnumerateTagSamples

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 46 · prototype

```
void TraceServices::FMemoryProvider::EnumerateTagSamples(FMemoryTrackerId Tracker,FMemoryTagId Tag,double StartTime,double EnddTime,bool bIncludeRangeNeighbours,TFunctionRef<void (double Time,double Duration,const FMemoryTagSample &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987173)

<a id="sym-987194"></a>

## TraceServices::FMemoryProvider::BeginEdit

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 57 · function

```
void TraceServices::FMemoryProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GMemoryProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает Lock.BeginWrite(GMemoryProviderLockState)
```

<a id="sym-987195"></a>

## TraceServices::FMemoryProvider::EndEdit

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 58 · function

```
void TraceServices::FMemoryProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GMemoryProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает Lock.EndWrite(GMemoryProviderLockState)
```

<a id="sym-987196"></a>

## TraceServices::FMemoryProvider::EditAccessCheck

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 59 · function

```
void TraceServices::FMemoryProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GMemoryProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает Lock.WriteAccessCheck(GMemoryProviderLockState)
```

<a id="sym-987197"></a>

## TraceServices::FMemoryProvider::AddTrackerSpec

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 61 · prototype

```
void TraceServices::FMemoryProvider::AddTrackerSpec(FMemoryTrackerId TrackerId,const FString & Name)
```

[Разбор связанной реализации](symbols-0988.md#sym-987151)

<a id="sym-987198"></a>

## TraceServices::FMemoryProvider::AddTagSetSpec

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 62 · prototype

```
void TraceServices::FMemoryProvider::AddTagSetSpec(FMemoryTagSetId TagSetId,const FString & Name)
```

[Разбор связанной реализации](symbols-0988.md#sym-987155)

<a id="sym-987199"></a>

## TraceServices::FMemoryProvider::AddTagSpec

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 63 · prototype

```
void TraceServices::FMemoryProvider::AddTagSpec(FMemoryTagId Tag,const FString & Name,FMemoryTagId ParentTag,FMemoryTagSetId TagSet)
```

[Разбор связанной реализации](symbols-0988.md#sym-987159)

<a id="sym-987200"></a>

## TraceServices::FMemoryProvider::AddTagSnapshot

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 65 · prototype

```
void TraceServices::FMemoryProvider::AddTagSnapshot(FMemoryTrackerId TrackerId,double Time,const int64 * Tags,const FMemoryTagSample * Values,uint32 TagCount)
```

[Разбор связанной реализации](symbols-0988.md#sym-987161)

<a id="sym-987201"></a>

## TraceServices::FMemoryProvider::OnAnalysisCompleted

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 67 · prototype

```
void TraceServices::FMemoryProvider::OnAnalysisCompleted()
```

[Разбор связанной реализации](symbols-0988.md#sym-987162)

<a id="sym-987202"></a>

## TraceServices::FMemoryProvider::FTagSampleData::FTagSampleData

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 79 · function

```
TraceServices::FMemoryProvider::FTagSampleData::FTagSampleData(ILinearAllocator & Allocator)
```

AST · строки 79–81

```
80 Инициализирует — : Values(Allocator, 65536)
81 Пустое тело функции.
```

<a id="sym-987203"></a>

## TraceServices::FMemoryProvider::FTagSampleData::FTagSampleData

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 82 · function

```
TraceServices::FMemoryProvider::FTagSampleData::FTagSampleData(const FTagSampleData & Other)
```

AST · строки 82–84

```
83 Инициализирует — : Values(Other.Values)
84 Пустое тело функции.
```

<a id="sym-987204"></a>

## TraceServices::FMemoryProvider::FTrackerData::FTrackerData

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 95 · function

```
TraceServices::FMemoryProvider::FTrackerData::FTrackerData(FMemoryTrackerInfo * InInfo)
```

AST · строки 95–95

```
95 Инициализирует — : Info(InInfo)
95 Пустое тело функции.
```

<a id="sym-987205"></a>

## TraceServices::FMemoryProvider::FTrackerData::FTrackerData

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 98 · prototype

```
TraceServices::FMemoryProvider::FTrackerData::FTrackerData(const FTrackerData &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-987206"></a>

## TraceServices::FMemoryProvider::FTagSetData::FTagSetData

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 109 · function

```
TraceServices::FMemoryProvider::FTagSetData::FTagSetData(FMemoryTagSetInfo * InInfo)
```

AST · строки 109–109

```
109 Инициализирует — : Info(InInfo)
109 Пустое тело функции.
```

<a id="sym-987207"></a>

## TraceServices::FMemoryProvider::FTagSetData::FTagSetData

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 112 · prototype

```
TraceServices::FMemoryProvider::FTagSetData::FTagSetData(const FTagSetData &)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-987208"></a>

## TraceServices::FMemoryProvider::InternalAddTrackerSpec

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 116 · prototype

```
void TraceServices::FMemoryProvider::InternalAddTrackerSpec(FMemoryTrackerId TrackerId,const FString & Name)
```

[Разбор связанной реализации](symbols-0988.md#sym-987152)

<a id="sym-987209"></a>

## TraceServices::FMemoryProvider::InternalAddTagSetSpec

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 117 · prototype

```
void TraceServices::FMemoryProvider::InternalAddTagSetSpec(FMemoryTagSetId TagSetId,const FString & Name)
```

[Разбор связанной реализации](symbols-0988.md#sym-987156)

<a id="sym-987210"></a>

## TraceServices::FMemoryProvider::InternalAddTagSpec

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 118 · prototype

```
void TraceServices::FMemoryProvider::InternalAddTagSpec(FMemoryTagId Tag,const FString & Name,FMemoryTagId ParentTag,FMemoryTagSetId TagSet)
```

[Разбор связанной реализации](symbols-0988.md#sym-987160)

<a id="sym-987211"></a>

## TraceServices::FMemoryProvider::GetTracker

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 119 · prototype

```
FTrackerData * TraceServices::FMemoryProvider::GetTracker(FMemoryTrackerId TrackerId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987153)

<a id="sym-987212"></a>

## TraceServices::FMemoryProvider::GetOrAddTracker

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 120 · prototype

```
FTrackerData * TraceServices::FMemoryProvider::GetOrAddTracker(FMemoryTrackerId TrackerId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987154)

<a id="sym-987213"></a>

## TraceServices::FMemoryProvider::GetTagSet

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 121 · prototype

```
FTagSetData * TraceServices::FMemoryProvider::GetTagSet(FMemoryTagSetId TagSetId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987157)

<a id="sym-987214"></a>

## TraceServices::FMemoryProvider::GetOrAddTagSet

Source/Developer/TraceServices/Private/Model/MemoryPrivate.h, строка 122 · prototype

```
FTagSetData * TraceServices::FMemoryProvider::GetOrAddTagSet(FMemoryTagSetId TagSetId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987158)

<a id="sym-987215"></a>

## TraceServices::FMetadataProvider::FMetadataProvider

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 21 · function

```
TraceServices::FMetadataProvider::FMetadataProvider(IAnalysisSession & InSession)
```

AST · строки 21–26

```
22 Инициализирует — : Session(InSession) , RegisteredTypes(Session.GetLinearAllocator(), 16) , MetadataStore(Session.GetLinearAllocator(), 1024)
25 Пустое тело функции.
```

<a id="sym-987216"></a>

## TraceServices::FMetadataProvider::~FMetadataProvider

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 30 · function

```
TraceServices::FMetadataProvider::~FMetadataProvider()
```

AST · строки 30–54

```
32 Перебор — for (const auto& KV : Threads)
34   Перебор — for (const FMetadataStackEntry& StackEntry : KV.Value->CurrentStack)
36     Если (StackEntry.StoreIndex == InvalidMetadataStoreIndex)
38       Вызывает InternalFreeStoreEntry(StackEntry.StoreEntry)
41   Операция — delete KV.Value
44 Если (MetadataStore.Num() > 0)
46   Перебор — for (const FMetadataStoreEntry& StoreEntry : MetadataStore)
48     Вызывает InternalFreeStoreEntry(StoreEntry)
52 Вызывает check(AllocationCount == 0)
53 Вызывает check(TotalAllocatedMemory == 0)
```

<a id="sym-987217"></a>

## TraceServices::FMetadataProvider::RegisterMetadataType

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 58 · function

```
uint16 TraceServices::FMetadataProvider::RegisterMetadataType(const TCHAR * InName,const FMetadataSchema & InSchema)
```

AST · строки 58–68

```
60 Вызывает EditAccessCheck()
62 Вызывает check(RegisteredTypes.Num() <= MaxMetadataTypeId)
63 Объявляет — const uint16 Type = static_cast<uint16>(RegisteredTypes.Num());
64 Вызывает RegisteredTypes.EmplaceBack(InSchema)
65 Вызывает RegisteredTypesMap.Add(InName, Type)
67 Возвращает Type
```

<a id="sym-987218"></a>

## TraceServices::FMetadataProvider::GetRegisteredMetadataType

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 72 · function

```
uint16 TraceServices::FMetadataProvider::GetRegisteredMetadataType(FName InName) const
```

AST · строки 72–78

```
74 Вызывает ReadAccessCheck()
76 Объявляет — const uint16* TypePtr = RegisteredTypesMap.Find(InName);
77 Возвращает TypePtr ? *TypePtr : InvalidMetadataType
```

<a id="sym-987219"></a>

## TraceServices::FMetadataProvider::GetRegisteredMetadataName

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 82 · function

```
FName TraceServices::FMetadataProvider::GetRegisteredMetadataName(uint16 InType) const
```

AST · строки 82–88

```
84 Вызывает ReadAccessCheck()
86 Объявляет — const FName* Name = RegisteredTypesMap.FindKey(InType);
87 Возвращает Name ? *Name : FName()
```

<a id="sym-987220"></a>

## TraceServices::FMetadataProvider::GetRegisteredMetadataSchema

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 92 · function

```
const FMetadataSchema * TraceServices::FMetadataProvider::GetRegisteredMetadataSchema(uint16 InType) const
```

AST · строки 92–98

```
94 Вызывает ReadAccessCheck()
96 Объявляет — const int32 Index = (int32)InType;
97 Возвращает Index < RegisteredTypes.Num() ? &RegisteredTypes[Index] : nullptr
```

<a id="sym-987221"></a>

## TraceServices::FMetadataProvider::FMetadataThread::FMetadataThread

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 102 · function

```
TraceServices::FMetadataProvider::FMetadataThread::FMetadataThread(uint32 InThreadId,ILinearAllocator & InAllocator)
```

Границы Ctags · строки 102–107

```
106 Пустое тело функции.
```

<a id="sym-987222"></a>

## TraceServices::FMetadataProvider::GetOrAddThread

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 111 · function

```
FMetadataProvider::FMetadataThread & TraceServices::FMetadataProvider::GetOrAddThread(uint32 InThreadId)
```

Границы Ctags · строки 111–121

```
113 Объявляет — FMetadataThread** MetadataThreadPtr = Threads.Find(InThreadId);
114 Если (MetadataThreadPtr)
116   Возвращает **MetadataThreadPtr
118 Объявляет — FMetadataThread* MetadataThread = new FMetadataThread(InThreadId, Session.GetLinearAllocator());
119 Вызывает Threads.Add(InThreadId, MetadataThread)
120 Возвращает *MetadataThread
```

<a id="sym-987223"></a>

## TraceServices::FMetadataProvider::GetThread

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 125 · function

```
FMetadataProvider::FMetadataThread * TraceServices::FMetadataProvider::GetThread(uint32 InThreadId)
```

AST · строки 125–129

```
127 Объявляет — FMetadataThread** MetadataThreadPtr = Threads.Find(InThreadId);
128 Возвращает (MetadataThreadPtr) ? *MetadataThreadPtr : nullptr
```

<a id="sym-987224"></a>

## TraceServices::FMetadataProvider::GetThread

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 133 · function

```
const FMetadataProvider::FMetadataThread * TraceServices::FMetadataProvider::GetThread(uint32 InThreadId) const
```

AST · строки 133–137

```
135 Объявляет — FMetadataThread* const* MetadataThreadPtr = Threads.Find(InThreadId);
136 Возвращает (MetadataThreadPtr) ? *MetadataThreadPtr : nullptr
```

<a id="sym-987225"></a>

## TraceServices::FMetadataProvider::InternalAllocStoreEntry

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 141 · function

```
void TraceServices::FMetadataProvider::InternalAllocStoreEntry(FMetadataStoreEntry & InStoreEntry,uint16 InType,const void * InData,uint32 InSize)
```

AST · строки 141–157

```
143 Если (InSize > MaxInlinedMetadataSize)
145   Записывает в InStoreEntry.Ptr значение FMemory::Malloc(InSize)
146   Операция — ++AllocationEventCount
147   Операция — ++AllocationCount
148   Обновляет TotalAllocatedMemory операцией += с InSize
149   Вызывает FMemory::Memcpy(InStoreEntry.Ptr, InData, InSize)
151 Иначе
153   Вызывает FMemory::Memcpy(InStoreEntry.Value, InData, InSize)
155 Записывает в InStoreEntry.Size значение static_cast<uint16>(InSize)
156 Записывает в InStoreEntry.Type значение InType
```

<a id="sym-987226"></a>

## TraceServices::FMetadataProvider::InternalFreeStoreEntry

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 161 · function

```
void TraceServices::FMetadataProvider::InternalFreeStoreEntry(const FMetadataStoreEntry & InStoreEntry)
```

AST · строки 161–171

```
163 Если (InStoreEntry.Size > MaxInlinedMetadataSize)
165   Вызывает FMemory::Free(InStoreEntry.Ptr)
166   Вызывает check(AllocationCount > 0)
167   Операция — --AllocationCount
168   Вызывает check(TotalAllocatedMemory >= InStoreEntry.Size)
169   Обновляет TotalAllocatedMemory операцией -= с InStoreEntry.Size
```

<a id="sym-987227"></a>

## TraceServices::FMetadataProvider::InternalPushStackEntry

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 175 · function

```
void TraceServices::FMetadataProvider::InternalPushStackEntry(FMetadataThread & InMetadataThread,uint16 InType,const void * InData,uint32 InSize)
```

AST · строки 175–184

```
177 Объявляет — FMetadataStackEntry StackEntry;
178 Вызывает InternalAllocStoreEntry(StackEntry.StoreEntry, InType, InData, InSize)
179 Записывает в StackEntry.StoreIndex значение InvalidMetadataStoreIndex
180 Записывает в StackEntry.PinnedId значение InvalidMetadataId
181 Вызывает InMetadataThread.CurrentStack.Push(StackEntry)
183 Вызывает METADATA_PROVIDER_DEBUG_LOG(InMetadataThread.ThreadId, TEXT("  --> push stack : size %d"), InMetadataThread.CurrentStack.Num())
```

<a id="sym-987228"></a>

## TraceServices::FMetadataProvider::InternalPopStackEntry

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 188 · function

```
void TraceServices::FMetadataProvider::InternalPopStackEntry(FMetadataThread & InMetadataThread)
```

AST · строки 188–198

```
190 Объявляет — const FMetadataStackEntry& Top = InMetadataThread.CurrentStack.Top();
191 Если (Top.StoreIndex == InvalidMetadataStoreIndex)
193   Вызывает InternalFreeStoreEntry(Top.StoreEntry)
195 Вызывает InMetadataThread.CurrentStack.Pop()
197 Вызывает METADATA_PROVIDER_DEBUG_LOG(InMetadataThread.ThreadId, TEXT("  --> pop stack : size %d"), InMetadataThread.CurrentStack.Num())
```

<a id="sym-987229"></a>

## TraceServices::FMetadataProvider::InternalClearStack

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 202 · function

```
void TraceServices::FMetadataProvider::InternalClearStack(FMetadataThread & InMetadataThread)
```

AST · строки 202–210

```
204 Вызывает METADATA_PROVIDER_DEBUG_LOG(InMetadataThread.ThreadId, TEXT("  --> clear stack of %d"), InMetadataThread.CurrentStack.Num())
206 Цикл с условием — while (InMetadataThread.CurrentStack.Num() > 0)
208   Вызывает InternalPopStackEntry(InMetadataThread)
```

<a id="sym-987230"></a>

## TraceServices::FMetadataProvider::InternalPushSavedStack

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 214 · function

```
void TraceServices::FMetadataProvider::InternalPushSavedStack(FMetadataThread & InMetadataThread,FMetadataThread & InSavedMetadataThread,uint32 InSavedMetadataId)
```

AST · строки 214–240

```
216 Вызывает METADATA_PROVIDER_DEBUG_LOG(InMetadataThread.ThreadId, TEXT("  --> push metadata %u (from thread %u)"), InSavedMetadataId, InSavedMetadataThread.ThreadId)
218 Объявляет — auto Iterator = InSavedMetadataThread.Metadata.GetIteratorFromItem(InSavedMetadataId);
219 Объявляет — const FMetadataEntry* Entry = Iterator.GetCurrentItem();
220 Цикл с условием — while (true)
222   Вызывает check(Entry->StoreIndex < MetadataStore.Num())
223   Объявляет — const FMetadataStoreEntry& StoreEntry = *MetadataStore.GetIteratorFromItem(Entry->StoreIndex);
224   Объявляет — const void* Data = (StoreEntry.Size > MaxInlinedMetadataSize) ? StoreEntry.Ptr : StoreEntry.Value;
226   Если (InMetadataThread.CurrentStack.Num() == MaxMetadataStackSize)
228     Вызывает METADATA_PROVIDER_ERROR(PushSavedStackErrors, TEXT("[Meta] Cannot push saved metadata %u (from thread %u) to thread %u. Stack size is too large."), InSavedMetadataId, InSavedMetadataThread.ThreadId, InMetadataThread.ThreadId)
229     Выходит из ближайшего цикла или switch — break;
232   Вызывает InternalPushStackEntry(InMetadataThread, StoreEntry.Type, Data, StoreEntry.Size)
234   Если (Entry->StackSize == 1)
236     Выходит из ближайшего цикла или switch — break;
238   Записывает в Entry значение Iterator.PrevItem()
```

<a id="sym-987231"></a>

## TraceServices::FMetadataProvider::PushScopedMetadata

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 244 · function

```
void TraceServices::FMetadataProvider::PushScopedMetadata(uint32 InThreadId,uint16 InType,const void * InData,uint32 InSize)
```

AST · строки 244–269

```
246 Вызывает EditAccessCheck()
247 Операция — ++EventCount
249 Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("PushScopedMetadata(type=%u, size=%u)"), uint32(InType), InSize)
251 Вызывает check(InType < RegisteredTypes.Num())
252 Вызывает check(InData != nullptr && InSize > 0)
254 Если (InSize > MaxMetadataSize)
256   Вызывает METADATA_PROVIDER_ERROR(MetaScopeErrors, TEXT("[Meta] Cannot push metadata (thread %u, type %u, size %u). Data size is too large."), InThreadId, InType, InSize)
257   Завершает вызов без значения
260 Объявляет — FMetadataThread& MetadataThread = GetOrAddThread(InThreadId);
262 Если (MetadataThread.CurrentStack.Num() == MaxMetadataStackSize)
264   Вызывает METADATA_PROVIDER_ERROR(MetaScopeErrors, TEXT("[Meta] Cannot push metadata (thread %u, type %u). Stack size is too large."), InThreadId, InType)
265   Завершает вызов без значения
268 Вызывает InternalPushStackEntry(MetadataThread, InType, InData, InSize)
```

<a id="sym-987232"></a>

## TraceServices::FMetadataProvider::PopScopedMetadata

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 273 · function

```
void TraceServices::FMetadataProvider::PopScopedMetadata(uint32 InThreadId,uint16 InType)
```

AST · строки 273–297

```
275 Вызывает EditAccessCheck()
276 Операция — ++EventCount
278 Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("PopScopedMetadata(type=%u)"), uint32(InType))
280 Объявляет — FMetadataThread& MetadataThread = GetOrAddThread(InThreadId);
282 Если (MetadataThread.CurrentStack.Num() == 0)
284   Вызывает METADATA_PROVIDER_ERROR(MetaScopeErrors, TEXT("[Meta] Cannot pop metadata (thread %u, type %u). Stack is empty."), InThreadId, uint32(InType))
285   Завершает вызов без значения
288 Объявляет — const FMetadataStackEntry& Top = MetadataThread.CurrentStack.Top();
290 Если (Top.StoreEntry.Type != InType)
292   Вызывает METADATA_PROVIDER_ERROR(MetaScopeErrors, TEXT("[Meta] Cannot pop metadata (thread %u, type %u). Type mismatch."), InThreadId, uint32(InType))
293   Завершает вызов без значения
296 Вызывает InternalPopStackEntry(MetadataThread)
```

<a id="sym-987233"></a>

## TraceServices::FMetadataProvider::BeginClearStackScope

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 301 · function

```
void TraceServices::FMetadataProvider::BeginClearStackScope(uint32 InThreadId)
```

AST · строки 301–321

```
303 Вызывает EditAccessCheck()
304 Операция — ++EventCount
306 Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("BeginClearStackScope()"))
308 Объявляет — FMetadataThread& MetadataThread = GetOrAddThread(InThreadId);
311 Объявляет — const uint32 SavedMetadataId = PinAndGetId(InThreadId);
312 Вызывает MetadataThread.SavedMetadataStack.Push(SavedMetadataId)
314 Если (SavedMetadataId != InvalidMetadataId)
316   Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("  --> id = %u"), SavedMetadataId)
320 Вызывает InternalClearStack(MetadataThread)
```

<a id="sym-987234"></a>

## TraceServices::FMetadataProvider::EndClearStackScope

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 325 · function

```
void TraceServices::FMetadataProvider::EndClearStackScope(uint32 InThreadId)
```

AST · строки 325–364

```
327 Вызывает EditAccessCheck()
328 Операция — ++EventCount
330 Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("EndClearStackScope()"))
332 Объявляет — FMetadataThread& MetadataThread = GetOrAddThread(InThreadId);
333 Если (MetadataThread.SavedMetadataStack.IsEmpty())
335   Вызывает METADATA_PROVIDER_ERROR(ClearScopeErrors, TEXT("[Meta] Cannot end clear stack (thread %u). Clear scope stack is already empty."), InThreadId)
336   Завершает вызов без значения
339 Если (MetadataThread.CurrentStack.Num() > 0)
341   Вызывает UE_LOGF(LogTraceServices, Warning, "[Meta] Invalid end clear stack event (thread %u). Current metadata stack is not empty.", InThreadId)
344 Объявляет — const uint32 SavedMetadataId = MetadataThread.SavedMetadataStack.Pop();
346 Если (SavedMetadataId == InvalidMetadataId)
348   Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("  --> empty"))
351   Завершает вызов без значения
354 Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("  --> id = %u"), SavedMetadataId)
356 Если (SavedMetadataId >= MetadataThread.Metadata.Num())
358   Вызывает METADATA_PROVIDER_ERROR(ClearScopeErrors, TEXT("[Meta] Cannot end clear stack (thread %u). Invalid saved metadata."), InThreadId)
359   Завершает вызов без значения
363 Вызывает InternalPushSavedStack(MetadataThread, MetadataThread, SavedMetadataId)
```

<a id="sym-987235"></a>

## TraceServices::FMetadataProvider::SaveStack

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 368 · function

```
void TraceServices::FMetadataProvider::SaveStack(uint32 InThreadId,uint32 InSavedStackId)
```

AST · строки 368–375

```
370 Вызывает EditAccessCheck()
371 Операция — ++EventCount
373 Объявляет — const uint32 MetadataId = PinAndGetId(InThreadId);
374 Вызывает SavedStackMap.Add(InSavedStackId, { InThreadId, MetadataId })
```

<a id="sym-987236"></a>

## TraceServices::FMetadataProvider::BeginRestoreSavedStackScope

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 379 · function

```
void TraceServices::FMetadataProvider::BeginRestoreSavedStackScope(uint32 InThreadId,uint32 InSavedStackId)
```

AST · строки 379–423

```
381 Вызывает EditAccessCheck()
382 Операция — ++EventCount
384 Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("BeginRestoreSavedStackScope()"))
386 Объявляет — FMetadataThread& MetadataThread = GetOrAddThread(InThreadId);
389 Объявляет — const uint32 SavedMetadataId = PinAndGetId(InThreadId);
390 Вызывает MetadataThread.SavedMetadataStack.Push(SavedMetadataId)
392 Если (SavedMetadataId != InvalidMetadataId)
394   Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("  --> id = %u"), SavedMetadataId)
398 Вызывает InternalClearStack(MetadataThread)
400 Объявляет — const FMetadataSavedStackInfo* SavedStackInfo = SavedStackMap.Find(InSavedStackId);
401 Если (!SavedStackInfo)
403   Вызывает METADATA_PROVIDER_ERROR(RestoreScopeErrors, TEXT("[Meta] Cannot begin restore saved stack (thread %u, id %u). Invalid saved stack."), InThreadId, InSavedStackId)
404   Завершает вызов без значения
407 Если (SavedStackInfo->MetadataId == InvalidMetadataId)
410   Завершает вызов без значения
413 Объявляет — FMetadataThread* SavedMetadataThread = GetThread(SavedStackInfo->ThreadId);
415 Если (!SavedMetadataThread || SavedStackInfo->MetadataId >= SavedMetadataThread->Metadata.Num())
417   Вызывает METADATA_PROVIDER_ERROR(RestoreScopeErrors, TEXT("[Meta] Cannot begin restore saved stack (thread %u, id %u). Invalid saved metadata."), InThreadId, InSavedStackId)
418   Завершает вызов без значения
422 Вызывает InternalPushSavedStack(MetadataThread, *SavedMetadataThread, SavedStackInfo->MetadataId)
```

<a id="sym-987237"></a>

## TraceServices::FMetadataProvider::EndRestoreSavedStackScope

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 427 · function

```
void TraceServices::FMetadataProvider::EndRestoreSavedStackScope(uint32 InThreadId)
```

AST · строки 427–464

```
429 Вызывает EditAccessCheck()
430 Операция — ++EventCount
432 Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("EndRestoreSavedStackScope()"))
434 Объявляет — FMetadataThread& MetadataThread = GetOrAddThread(InThreadId);
435 Если (MetadataThread.SavedMetadataStack.IsEmpty())
437   Вызывает METADATA_PROVIDER_ERROR(RestoreScopeErrors, TEXT("[Meta] Cannot end restore saved stack (thread %u). Restore scope stack is already empty."), InThreadId)
438   Завершает вызов без значения
442 Вызывает InternalClearStack(MetadataThread)
444 Объявляет — const uint32 SavedMetadataId = MetadataThread.SavedMetadataStack.Pop();
446 Если (SavedMetadataId == InvalidMetadataId)
448   Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("  --> empty"))
451   Завершает вызов без значения
454 Вызывает METADATA_PROVIDER_DEBUG_LOG(InThreadId, TEXT("  --> id = %u"), SavedMetadataId)
456 Если (SavedMetadataId >= MetadataThread.Metadata.Num())
458   Вызывает METADATA_PROVIDER_ERROR(ClearScopeErrors, TEXT("[Meta] Cannot end restore saved stack (thread %u). Invalid saved metadata."), InThreadId)
459   Завершает вызов без значения
463 Вызывает InternalPushSavedStack(MetadataThread, MetadataThread, SavedMetadataId)
```

<a id="sym-987238"></a>

## TraceServices::FMetadataProvider::PinAndGetId

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 468 · function

```
uint32 TraceServices::FMetadataProvider::PinAndGetId(uint32 InThreadId)
```

AST · строки 468–540

```
470 Вызывает EditAccessCheck()
472 Объявляет — FMetadataThread* MetadataThread = GetThread(InThreadId);
474 Если (!MetadataThread || MetadataThread->CurrentStack.Num() == 0)
476   Возвращает InvalidMetadataId
479 Объявляет — TArray<FMetadataStackEntry>& CurrentStack = MetadataThread->CurrentStack;
480 Объявляет — TPagedArray<FMetadataEntry>& Metadata = MetadataThread->Metadata;
482 Объявляет — const uint32 LastPinnedId = CurrentStack.Top().PinnedId;
483 Если (LastPinnedId != InvalidMetadataId)
485   Возвращает LastPinnedId
488 Объявляет — const int32 StackSize = CurrentStack.Num();
491 Цикл — for (int32 StackIndex = StackSize - 1; StackIndex >= 0; --StackIndex)
493   Объявляет — FMetadataStackEntry& StackEntry = CurrentStack[StackIndex];
494   Если (StackEntry.PinnedId != InvalidMetadataId)
496     Выходит из ближайшего цикла или switch — break;
498   Если (StackEntry.StoreIndex == InvalidMetadataStoreIndex)
500     Записывает в StackEntry.StoreIndex значение static_cast<uint32>(MetadataStore.Num())
501     Вызывает MetadataStore.EmplaceBack(StackEntry.StoreEntry)
506 Объявляет — int32 LastPinnedStackIndex = -1;
507 Если (Metadata.Num() > 0)
509   Объявляет — const uint32 LastPinnedMetadataId = static_cast<uint32>(Metadata.Num()) - 1;
510   Цикл — for (int32 StackIndex = StackSize - 2; StackIndex >= 0; --StackIndex)
512     Объявляет — const FMetadataStackEntry& StackEntry = CurrentStack[StackIndex];
513     Если (StackEntry.PinnedId != InvalidMetadataId)
515       Если (StackEntry.PinnedId == LastPinnedMetadataId)
519         Записывает в LastPinnedStackIndex значение StackIndex
521       Выходит из ближайшего цикла или switch — break;
529 Цикл — for (int32 StackIndex = LastPinnedStackIndex + 1; StackIndex < StackSize; ++StackIndex)
531   Объявляет — FMetadataStackEntry& StackEntry = CurrentStack[StackIndex];
532   Записывает в StackEntry.PinnedId значение static_cast<uint32>(Metadata.Num())
533   Объявляет — FMetadataEntry& Entry = Metadata.PushBack();
534   Записывает в Entry.StoreIndex значение StackEntry.StoreIndex
535   Записывает в Entry.Type значение StackEntry.StoreEntry.Type
536   Записывает в Entry.StackSize значение static_cast<uint16>(StackIndex + 1)
539 Возвращает CurrentStack.Top().PinnedId
```

<a id="sym-987239"></a>

## TraceServices::FMetadataProvider::OnAnalysisCompleted

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 544 · function

```
void TraceServices::FMetadataProvider::OnAnalysisCompleted()
```

AST · строки 544–563

```
546 Вызывает EditAccessCheck()
548 Если (MetaScopeErrors > 0)
550   Вызывает UE_LOGF(LogTraceServices, Error, "[Meta] Meta scope errors: %u", MetaScopeErrors)
552 Если (ClearScopeErrors > 0)
554   Вызывает UE_LOGF(LogTraceServices, Error, "[Meta] Clear scope errors: %u", ClearScopeErrors)
556 Если (RestoreScopeErrors > 0)
558   Вызывает UE_LOGF(LogTraceServices, Error, "[Meta] Restore scope errors: %u", RestoreScopeErrors)
561 Вызывает UE_LOGF(LogTraceServices, Log, "[Meta] Analysis completed (%llu events, %llu alloc events, %llu allocs, %llu bytes).", EventCount, AllocationEventCount, AllocationCount, TotalAllocatedMemory)
```

<a id="sym-987240"></a>

## TraceServices::FMetadataProvider::GetMetadataStackSize

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 567 · function

```
uint32 TraceServices::FMetadataProvider::GetMetadataStackSize(uint32 InThreadId,uint32 InMetadataId) const
```

AST · строки 567–582

```
569 Вызывает ReadAccessCheck()
571 Объявляет — const FMetadataThread* MetadataThread = GetThread(InThreadId);
573 Если (!MetadataThread || InMetadataId >= MetadataThread->Metadata.Num())
575   Вызывает UE_LOGF(LogTraceServices, Warning, "[Meta] Invalid metadata id (thread %u, id %u).", InThreadId, InMetadataId)
576   Возвращает 0
579 Объявляет — auto Iterator = MetadataThread->Metadata.GetIteratorFromItem(InMetadataId);
580 Объявляет — const FMetadataEntry* Entry = Iterator.GetCurrentItem();
581 Возвращает Entry->StackSize
```

<a id="sym-987241"></a>

## TraceServices::FMetadataProvider::GetMetadata

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 586 · function

```
bool TraceServices::FMetadataProvider::GetMetadata(uint32 InThreadId,uint32 InMetadataId,uint32 InStackDepth,uint16 & OutType,const void * & OutData,uint32 & OutSize) const
```

AST · строки 586–623

```
588 Вызывает ReadAccessCheck()
590 Объявляет — const FMetadataThread* MetadataThread = GetThread(InThreadId);
592 Если (!MetadataThread || InMetadataId >= MetadataThread->Metadata.Num())
594   Вызывает UE_LOGF(LogTraceServices, Warning, "[Meta] Invalid metadata id (thread %u, id %u).", InThreadId, InMetadataId)
595   Записывает в OutType значение InvalidMetadataType
596   Записывает в OutData значение nullptr
597   Записывает в OutSize значение 0
598   Возвращает false
601 Объявляет — auto Iterator = MetadataThread->Metadata.GetIteratorFromItem(InMetadataId);
602 Объявляет — const FMetadataEntry* Entry = Iterator.GetCurrentItem();
603 Если (InStackDepth >= Entry->StackSize)
605   Вызывает UE_LOGF(LogTraceServices, Warning, "[Meta] Invalid metadata stack detph (thread %u, id %u, depth %u).", InThreadId, InMetadataId, InStackDepth)
606   Записывает в OutType значение InvalidMetadataType
607   Записывает в OutData значение nullptr
608   Записывает в OutSize значение 0
609   Возвращает false
611 Цикл с условием — while (Entry->StackSize != InStackDepth + 1)
613   Записывает в Entry значение Iterator.PrevItem()
614   Вызывает check(Entry != nullptr)
617 Вызывает check(Entry->StoreIndex < MetadataStore.Num())
618 Объявляет — const FMetadataStoreEntry& StoreEntry = *MetadataStore.GetIteratorFromItem(Entry->StoreIndex);
619 Записывает в OutType значение StoreEntry.Type
620 Записывает в OutData значение (StoreEntry.Size > MaxInlinedMetadataSize) ? StoreEntry.Ptr : StoreEntry.Value
621 Записывает в OutSize значение StoreEntry.Size
622 Возвращает true
```

<a id="sym-987242"></a>

## TraceServices::FMetadataProvider::EnumerateMetadata

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 627 · function

```
void TraceServices::FMetadataProvider::EnumerateMetadata(uint32 InThreadId,uint32 InMetadataId,TFunctionRef<bool (uint32 StackDepth,uint16 Type,const void * Data,uint32 Size)> Callback) const
```

AST · строки 627–656

```
629 Вызывает ReadAccessCheck()
631 Объявляет — const FMetadataThread* MetadataThread = GetThread(InThreadId);
633 Если (!MetadataThread || InMetadataId >= MetadataThread->Metadata.Num())
635   Вызывает UE_LOGF(LogTraceServices, Warning, "[Meta] Invalid metadata id (thread %u, id %u).", InThreadId, InMetadataId)
636   Завершает вызов без значения
639 Объявляет — auto Iterator = MetadataThread->Metadata.GetIteratorFromItem(InMetadataId);
640 Объявляет — const FMetadataEntry* Entry = Iterator.GetCurrentItem();
641 Цикл с условием — while (true)
643   Вызывает check(Entry->StoreIndex < MetadataStore.Num())
644   Объявляет — const FMetadataStoreEntry& StoreEntry = *MetadataStore.GetIteratorFromItem(Entry->StoreIndex);
645   Объявляет — const void* Data = (StoreEntry.Size > MaxInlinedMetadataSize) ? StoreEntry.Ptr : StoreEntry.Value;
646   Если (!Callback(Entry->StackSize - 1, StoreEntry.Type, Data, StoreEntry.Size))
648     Выходит из ближайшего цикла или switch — break;
650   Если (Entry->StackSize == 1)
652     Выходит из ближайшего цикла или switch — break;
654   Записывает в Entry значение Iterator.PrevItem()
```

<a id="sym-987243"></a>

## TraceServices::GetMetadataProviderName

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 660 · function

```
FName TraceServices::GetMetadataProviderName()
```

AST · строки 660–664

```
662 Объявляет — static const FName Name("MetadataProvider");
663 Возвращает Name
```

<a id="sym-987244"></a>

## TraceServices::ReadMetadataProvider

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 668 · function

```
const IMetadataProvider * TraceServices::ReadMetadataProvider(const IAnalysisSession & Session)
```

AST · строки 668–671

```
670 Возвращает Session.ReadProvider<IMetadataProvider>(GetMetadataProviderName())
```

<a id="sym-987245"></a>

## TraceServices::EditMetadataProvider

Source/Developer/TraceServices/Private/Model/MetadataProvider.cpp, строка 675 · function

```
IEditableMetadataProvider * TraceServices::EditMetadataProvider(IAnalysisSession & Session)
```

AST · строки 675–678

```
677 Возвращает Session.EditProvider<IEditableMetadataProvider>(GetMetadataProviderName())
```

<a id="sym-987246"></a>

## TraceServices::FMetadataProviderLock::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 22 · prototype

```
void TraceServices::FMetadataProviderLock::ReadAccessCheck() const
```

Реализация для этой записи пока не установлена.

<a id="sym-987247"></a>

## TraceServices::FMetadataProviderLock::WriteAccessCheck

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 23 · prototype

```
void TraceServices::FMetadataProviderLock::WriteAccessCheck() const
```

Реализация для этой записи пока не установлена.

<a id="sym-987248"></a>

## TraceServices::FMetadataProviderLock::BeginRead

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 25 · prototype

```
void TraceServices::FMetadataProviderLock::BeginRead()
```

Реализация для этой записи пока не установлена.

<a id="sym-987249"></a>

## TraceServices::FMetadataProviderLock::EndRead

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 26 · prototype

```
void TraceServices::FMetadataProviderLock::EndRead()
```

Реализация для этой записи пока не установлена.

<a id="sym-987250"></a>

## TraceServices::FMetadataProviderLock::BeginWrite

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 28 · prototype

```
void TraceServices::FMetadataProviderLock::BeginWrite()
```

Реализация для этой записи пока не установлена.

<a id="sym-987251"></a>

## TraceServices::FMetadataProviderLock::EndWrite

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 29 · prototype

```
void TraceServices::FMetadataProviderLock::EndWrite()
```

Реализация для этой записи пока не установлена.

<a id="sym-987252"></a>

## TraceServices::FMetadataProvider::FMetadataThread::FMetadataThread

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 82 · prototype

```
TraceServices::FMetadataProvider::FMetadataThread::FMetadataThread(uint32 InThreadId,ILinearAllocator &)
```

[Разбор связанной реализации](symbols-0988.md#sym-987221)

<a id="sym-987253"></a>

## TraceServices::FMetadataProvider::FMetadataProvider

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 97 · prototype

```
TraceServices::FMetadataProvider::FMetadataProvider(IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0988.md#sym-987215)

<a id="sym-987254"></a>

## TraceServices::FMetadataProvider::~FMetadataProvider

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 98 · prototype

```
TraceServices::FMetadataProvider::~FMetadataProvider()
```

[Разбор связанной реализации](symbols-0988.md#sym-987216)

<a id="sym-987255"></a>

## TraceServices::FMetadataProvider::BeginRead

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 103 · function

```
void TraceServices::FMetadataProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GMetadataProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает Lock.BeginRead(GMetadataProviderLockState)
```

<a id="sym-987256"></a>

## TraceServices::FMetadataProvider::EndRead

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 104 · function

```
void TraceServices::FMetadataProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GMetadataProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает Lock.EndRead(GMetadataProviderLockState)
```

<a id="sym-987257"></a>

## TraceServices::FMetadataProvider::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 105 · function

```
void TraceServices::FMetadataProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GMetadataProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает Lock.ReadAccessCheck(GMetadataProviderLockState)
```

<a id="sym-987258"></a>

## TraceServices::FMetadataProvider::GetRegisteredMetadataType

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 107 · prototype

```
uint16 TraceServices::FMetadataProvider::GetRegisteredMetadataType(FName InName) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987218)

<a id="sym-987259"></a>

## TraceServices::FMetadataProvider::GetRegisteredMetadataName

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 108 · prototype

```
FName TraceServices::FMetadataProvider::GetRegisteredMetadataName(uint16 InType) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987219)

<a id="sym-987260"></a>

## TraceServices::FMetadataProvider::GetRegisteredMetadataSchema

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 109 · prototype

```
const FMetadataSchema * TraceServices::FMetadataProvider::GetRegisteredMetadataSchema(uint16) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987220)

<a id="sym-987261"></a>

## TraceServices::FMetadataProvider::GetMetadataStackSize

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 111 · prototype

```
uint32 TraceServices::FMetadataProvider::GetMetadataStackSize(uint32 InThreadId,uint32 InMetadataId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987240)

<a id="sym-987262"></a>

## TraceServices::FMetadataProvider::GetMetadata

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 112 · prototype

```
bool TraceServices::FMetadataProvider::GetMetadata(uint32 InThreadId,uint32 InMetadataId,uint32 InStackDepth,uint16 & OutType,const void * & OutData,uint32 & OutSize) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987241)

<a id="sym-987263"></a>

## TraceServices::FMetadataProvider::EnumerateMetadata

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 113 · prototype

```
void TraceServices::FMetadataProvider::EnumerateMetadata(uint32 InThreadId,uint32 InMetadataId,TFunctionRef<bool (uint32 StackDepth,uint16 Type,const void * Data,uint32 Size)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987242)

<a id="sym-987264"></a>

## TraceServices::FMetadataProvider::BeginEdit

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 118 · function

```
void TraceServices::FMetadataProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GMetadataProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает Lock.BeginWrite(GMetadataProviderLockState)
```

<a id="sym-987265"></a>

## TraceServices::FMetadataProvider::EndEdit

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 119 · function

```
void TraceServices::FMetadataProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GMetadataProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает Lock.EndWrite(GMetadataProviderLockState)
```

<a id="sym-987266"></a>

## TraceServices::FMetadataProvider::EditAccessCheck

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 120 · function

```
void TraceServices::FMetadataProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GMetadataProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает Lock.WriteAccessCheck(GMetadataProviderLockState)
```

<a id="sym-987267"></a>

## TraceServices::FMetadataProvider::RegisterMetadataType

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 122 · prototype

```
uint16 TraceServices::FMetadataProvider::RegisterMetadataType(const TCHAR * InName,const FMetadataSchema & InSchema)
```

[Разбор связанной реализации](symbols-0988.md#sym-987217)

<a id="sym-987268"></a>

## TraceServices::FMetadataProvider::PushScopedMetadata

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 124 · prototype

```
void TraceServices::FMetadataProvider::PushScopedMetadata(uint32 InThreadId,uint16 InType,const void * InData,uint32 InSize)
```

[Разбор связанной реализации](symbols-0988.md#sym-987231)

<a id="sym-987269"></a>

## TraceServices::FMetadataProvider::PopScopedMetadata

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 125 · prototype

```
void TraceServices::FMetadataProvider::PopScopedMetadata(uint32 InThreadId,uint16 InType)
```

[Разбор связанной реализации](symbols-0988.md#sym-987232)

<a id="sym-987270"></a>

## TraceServices::FMetadataProvider::BeginClearStackScope

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 127 · prototype

```
void TraceServices::FMetadataProvider::BeginClearStackScope(uint32 InThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987233)

<a id="sym-987271"></a>

## TraceServices::FMetadataProvider::EndClearStackScope

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 128 · prototype

```
void TraceServices::FMetadataProvider::EndClearStackScope(uint32 InThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987234)

<a id="sym-987272"></a>

## TraceServices::FMetadataProvider::SaveStack

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 130 · prototype

```
void TraceServices::FMetadataProvider::SaveStack(uint32 InThreadId,uint32 InSavedStackId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987235)

<a id="sym-987273"></a>

## TraceServices::FMetadataProvider::BeginRestoreSavedStackScope

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 131 · prototype

```
void TraceServices::FMetadataProvider::BeginRestoreSavedStackScope(uint32 InThreadId,uint32 InSavedStackId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987236)

<a id="sym-987274"></a>

## TraceServices::FMetadataProvider::EndRestoreSavedStackScope

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 132 · prototype

```
void TraceServices::FMetadataProvider::EndRestoreSavedStackScope(uint32 InThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987237)

<a id="sym-987275"></a>

## TraceServices::FMetadataProvider::PinAndGetId

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 135 · prototype

```
uint32 TraceServices::FMetadataProvider::PinAndGetId(uint32 InThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987238)

Комментарий исходника

```
Pins the metadata stack and returns an id for it.
```

<a id="sym-987276"></a>

## TraceServices::FMetadataProvider::OnAnalysisCompleted

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 137 · prototype

```
void TraceServices::FMetadataProvider::OnAnalysisCompleted()
```

[Разбор связанной реализации](symbols-0988.md#sym-987239)

<a id="sym-987277"></a>

## TraceServices::FMetadataProvider::GetOrAddThread

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 142 · prototype

```
FMetadataThread & TraceServices::FMetadataProvider::GetOrAddThread(uint32 InThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987222)

<a id="sym-987278"></a>

## TraceServices::FMetadataProvider::GetThread

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 143 · prototype

```
FMetadataThread * TraceServices::FMetadataProvider::GetThread(uint32 InThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987223)

<a id="sym-987279"></a>

## TraceServices::FMetadataProvider::GetThread

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 144 · prototype

```
const FMetadataThread * TraceServices::FMetadataProvider::GetThread(uint32 InThreadId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-987280"></a>

## TraceServices::FMetadataProvider::InternalAllocStoreEntry

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 145 · prototype

```
void TraceServices::FMetadataProvider::InternalAllocStoreEntry(FMetadataStoreEntry & InStoreEntry,uint16 InType,const void * InData,uint32 InSize)
```

[Разбор связанной реализации](symbols-0988.md#sym-987225)

<a id="sym-987281"></a>

## TraceServices::FMetadataProvider::InternalFreeStoreEntry

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 146 · prototype

```
void TraceServices::FMetadataProvider::InternalFreeStoreEntry(const FMetadataStoreEntry & InStoreEntry)
```

[Разбор связанной реализации](symbols-0988.md#sym-987226)

<a id="sym-987282"></a>

## TraceServices::FMetadataProvider::InternalPushStackEntry

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 147 · prototype

```
void TraceServices::FMetadataProvider::InternalPushStackEntry(FMetadataThread & InMetadataThread,uint16 InType,const void * InData,uint32 InSize)
```

[Разбор связанной реализации](symbols-0988.md#sym-987227)

<a id="sym-987283"></a>

## TraceServices::FMetadataProvider::InternalPopStackEntry

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 148 · prototype

```
void TraceServices::FMetadataProvider::InternalPopStackEntry(FMetadataThread & InMetadataThread)
```

[Разбор связанной реализации](symbols-0988.md#sym-987228)

<a id="sym-987284"></a>

## TraceServices::FMetadataProvider::InternalClearStack

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 149 · prototype

```
void TraceServices::FMetadataProvider::InternalClearStack(FMetadataThread & InMetadataThread)
```

[Разбор связанной реализации](symbols-0988.md#sym-987229)

<a id="sym-987285"></a>

## TraceServices::FMetadataProvider::InternalPushSavedStack

Source/Developer/TraceServices/Private/Model/MetadataProvider.h, строка 150 · prototype

```
void TraceServices::FMetadataProvider::InternalPushSavedStack(FMetadataThread & InMetadataThread,FMetadataThread & InSavedMetadataThread,uint32 InSavedMetadataId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987230)

<a id="sym-987286"></a>

## TraceServices::FResolvedSymbolFilter::FResolvedSymbolFilter

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 50 · prototype

```
TraceServices::FResolvedSymbolFilter::FResolvedSymbolFilter()
```

[Разбор связанной реализации](symbols-0988.md#sym-987327)

<a id="sym-987287"></a>

## TraceServices::FResolvedSymbolFilter::~FResolvedSymbolFilter

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 51 · prototype

```
TraceServices::FResolvedSymbolFilter::~FResolvedSymbolFilter()
```

[Разбор связанной реализации](symbols-0988.md#sym-987328)

<a id="sym-987288"></a>

## TraceServices::FResolvedSymbolFilter::Update

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 53 · prototype

```
void TraceServices::FResolvedSymbolFilter::Update(FResolvedSymbol & InSymbol) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987329)

<a id="sym-987289"></a>

## TraceServices::TModuleProvider::TModuleProvider

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 67 · prototype

```
TraceServices::TModuleProvider::TModuleProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987305)

<a id="sym-987290"></a>

## TraceServices::TModuleProvider::~TModuleProvider

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 68 · prototype

```
TraceServices::TModuleProvider::~TModuleProvider()
```

[Разбор связанной реализации](symbols-0988.md#sym-987306)

<a id="sym-987291"></a>

## TraceServices::TModuleProvider::GetSymbol

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 71 · prototype

```
const FResolvedSymbol * TraceServices::TModuleProvider::GetSymbol(uint64 Address)
```

[Разбор связанной реализации](symbols-0988.md#sym-987307)

Комментарий исходника

```
Query interface
```

<a id="sym-987292"></a>

## TraceServices::TModuleProvider::GetNumModules

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 72 · prototype

```
uint32 TraceServices::TModuleProvider::GetNumModules() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987308)

<a id="sym-987293"></a>

## TraceServices::TModuleProvider::EnumerateModules

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 73 · prototype

```
void TraceServices::TModuleProvider::EnumerateModules(uint32 Start,TFunctionRef<void (const FModule & Module)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987309)

<a id="sym-987294"></a>

## TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 74 · prototype

```
FGraphEventRef TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath(uint64 Base,const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0988.md#sym-987310)

<a id="sym-987295"></a>

## TraceServices::TModuleProvider::EnumerateSymbolSearchPaths

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 75 · prototype

```
void TraceServices::TModuleProvider::EnumerateSymbolSearchPaths(TFunctionRef<void (FStringView Path)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987314)

<a id="sym-987296"></a>

## TraceServices::TModuleProvider::GetStats

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 76 · prototype

```
void TraceServices::TModuleProvider::GetStats(FStats * OutStats) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987315)

<a id="sym-987297"></a>

## TraceServices::TModuleProvider::HasFinishedResolving

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 77 · prototype

```
bool TraceServices::TModuleProvider::HasFinishedResolving() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987316)

<a id="sym-987298"></a>

## TraceServices::TModuleProvider::OnModuleLoad

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 80 · prototype

```
void TraceServices::TModuleProvider::OnModuleLoad(const FStringView & Module,uint64 Base,uint32 Size,const uint8 * Checksum,uint32 ChecksumSize)
```

[Разбор связанной реализации](symbols-0988.md#sym-987319)

Комментарий исходника

```
Analysis interface
```

<a id="sym-987299"></a>

## TraceServices::TModuleProvider::OnModuleUnload

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 81 · prototype

```
void TraceServices::TModuleProvider::OnModuleUnload(uint64 Base)
```

[Разбор связанной реализации](symbols-0988.md#sym-987320)

<a id="sym-987300"></a>

## TraceServices::TModuleProvider::OnAnalysisComplete

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 82 · prototype

```
void TraceServices::TModuleProvider::OnAnalysisComplete()
```

[Разбор связанной реализации](symbols-0988.md#sym-987321)

<a id="sym-987301"></a>

## TraceServices::TModuleProvider::SaveSymbolsToCache

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 84 · prototype

```
void TraceServices::TModuleProvider::SaveSymbolsToCache(IAnalysisCache & Cache)
```

[Разбор связанной реализации](symbols-0988.md#sym-987322)

<a id="sym-987302"></a>

## TraceServices::TModuleProvider::LoadSymbolsFromCache

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 85 · prototype

```
void TraceServices::TModuleProvider::LoadSymbolsFromCache(IAnalysisCache & Cache)
```

[Разбор связанной реализации](symbols-0988.md#sym-987324)

<a id="sym-987303"></a>

## TraceServices::TModuleProvider::GetNumCachedSymbolsFromModule

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 88 · prototype

```
uint32 TraceServices::TModuleProvider::GetNumCachedSymbolsFromModule(uint64 Base,uint32 Size)
```

[Разбор связанной реализации](symbols-0988.md#sym-987326)

<a id="sym-987304"></a>

## TraceServices::TModuleProvider::GetSafeFullName

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 89 · prototype

```
const TCHAR * TraceServices::TModuleProvider::GetSafeFullName(FStringView InName)
```

[Разбор связанной реализации](symbols-0988.md#sym-987317)

<a id="sym-987305"></a>

## TraceServices::TModuleProvider::TModuleProvider

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 127 · function

```
TraceServices::TModuleProvider::TModuleProvider(IAnalysisSession & Session)
```

AST · строки 127–136

```
128 Инициализирует — : Modules(Session.GetLinearAllocator(), 128) , Strings(TEXT("ModuleProvider.Strings"), Session.GetCache()) , SymbolCache(Session.GetLinearAllocator(), 1024*1024) , NumCachedSymbols(0) , Session(Session)
134 Записывает в Resolver значение TUniquePtr<SymbolResolverType>(new SymbolResolverType(Session, SymbolFilter))
135 Вызывает LoadSymbolsFromCache(Session.GetCache())
```

<a id="sym-987306"></a>

## TraceServices::TModuleProvider::~TModuleProvider

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 141 · function

```
TraceServices::TModuleProvider::~TModuleProvider()
```

AST · строки 141–151

```
143 Если (LoadSymbolsTask)
145   Записывает в LoadSymbolsAbort значение true
146   Вызывает LoadSymbolsTask->Wait()
149 Вызывает Resolver.Reset()
150 Вызывает SaveSymbolsToCache(Session.GetCache())
```

<a id="sym-987307"></a>

## TraceServices::TModuleProvider::GetSymbol

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 156 · function

```
const FResolvedSymbol * TraceServices::TModuleProvider::GetSymbol(uint64 Address)
```

AST · строки 156–190

```
160 Объявляет — FReadScopeLock _(SymbolsLock);
161 Если (const FResolvedSymbol** Entry = SymbolCacheLookup.Find(Address))
163   Возвращает *Entry
167 Объявляет — FResolvedSymbol* ResolvedSymbol = nullptr;
169 Объявляет — FWriteScopeLock _(SymbolsLock);
172 Объявляет — const FResolvedSymbol* CachedResolvedSymbol = SymbolCacheLookup.FindRef(Address);
173 Если (CachedResolvedSymbol)
175   Возвращает CachedResolvedSymbol
179 Записывает в ResolvedSymbol значение &SymbolCache.EmplaceBack(ESymbolQueryResult::Pending, nullptr, nullptr, nullptr, (uint16)0, EResolvedSymbolFilterStatus::Unknown)
180 Вызывает SymbolCacheLookup.Add(Address, ResolvedSymbol)
182 Операция — ++SymbolsDiscovered
184 Вызывает check(ResolvedSymbol)
187 Вызывает Resolver->QueueSymbolResolve(Address, ResolvedSymbol)
189 Возвращает ResolvedSymbol
```

<a id="sym-987308"></a>

## TraceServices::TModuleProvider::GetNumModules

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 195 · function

```
uint32 TraceServices::TModuleProvider::GetNumModules() const
```

AST · строки 195–199

```
197 Объявляет — FReadScopeLock _(ModulesLock);
198 Возвращает static_cast<uint32>(Modules.Num())
```

<a id="sym-987309"></a>

## TraceServices::TModuleProvider::EnumerateModules

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 204 · function

```
void TraceServices::TModuleProvider::EnumerateModules(uint32 Start,TFunctionRef<void (const FModule & Module)> Callback) const
```

AST · строки 204–211

```
206 Объявляет — FReadScopeLock _(ModulesLock);
207 Цикл — for (uint32 ModuleIndex = Start; ModuleIndex < Modules.Num(); ++ModuleIndex)
209   Вызывает Callback(Modules[ModuleIndex])
```

<a id="sym-987310"></a>

## TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 216 · function

```
FGraphEventRef TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath(uint64 Base,const TCHAR * Path)
```

AST · строки 216–315

```
218 Объявляет — FReadScopeLock _(ModulesLock);
219 Объявляет — FModule* Module = nullptr;
220 Цикл — for (uint32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex)
222   Если (Modules[ModuleIndex].Base == Base)
224     Записывает в Module значение &Modules[ModuleIndex]
225     Выходит из ближайшего цикла или switch — break;
228 Если (Module)
230   Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(Path);
231   Если (Resolver && !FullPath.IsEmpty() && Module->Status.load() != EModuleStatus::Loaded)
235     Записывает в LoadSymbolsTask значение FFunctionGraphTask::CreateAndDispatchWhenReady([this, Module, FullPath]() { auto ReloadModuleFn = [this] (FModule* InModule, const TCHAR* InPath) { const uint32 DiscoveredSymbols = InModule->Stats.Discovered.load(); const uint64 ModuleBegin = InModule->Base; const uint64 ModuleEnd = InModule->Base + InModule->Size; auto ReresolveOnSuccess = [this, DiscoveredSymbols, ModuleBegin, ModuleEnd] (TArray<TTuple<uint64,FResolvedSymbol*>>& OutSymbols) { OutSymbols.Reserve(DiscoveredSymbols); FReadScopeLock _(SymbolsLock); for (auto Pair : SymbolCacheLookup) { const uint64 Address = Pair.template Get<0>(); FResolvedSymbol* Symbol = const_cast<FResolvedSymbol*>(Pair.template Get<1>()); if (FMath::IsWithin(Address, ModuleBegin, ModuleEnd)) { OutSymbols.Add(TTuple<uint64,FResolvedSymbol*>(Address, Symbol)); } } }; Resolver->QueueModuleReload(InModule, InPath, ReresolveOnSuccess); // Wait for the resolver to do it's work do { FPlatformProcess::Sleep(0.1f); } while (InModule->Status.load() == EModuleStatus::Pending); return InModule->Status.load(); }; UE_LOGF(LogTraceServices, Display, "[Modules] Queuing symbol loading using path %ls.", *FullPath); // Load the requested module const EModuleStatus Result = ReloadModuleFn(Module, *FullPath); if (Result == EModuleStatus::Loaded) { // Queue up any other failed module using the directory. IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile(); const FString Directory = PlatformFile->DirectoryExists(*FullPath) ? FullPath : FPaths::GetPath(FullPath); TArray<FModule*> OtherModules; { FReadScopeLock _(ModulesLock); for (uint32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex) { FModule* OtherModule = &Modules[ModuleIndex]; if (OtherModule != Module) { const EModuleStatus ModuleStatus = OtherModule->Status.load(); if (ModuleStatus >= EModuleStatus::FailedStatusStart) { OtherModules.Add(OtherModule); } } } } for (FModule* OtherModule : OtherModules) { if (LoadSymbolsAbort) { return; } ReloadModuleFn(OtherModule, *Directory); } } UE_LOGF(LogTraceServices, Display, "[Modules] Completed loading symbols for path %ls.", *FullPath); })
311     Возвращает LoadSymbolsTask
314 Возвращает FGraphEventRef()
```

<a id="sym-987311"></a>

## TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath::__anonaca14de80102

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 236 · function

```
TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath::__anonaca14de80102()
```

Лямбда AST · строки 236–309

```
235 Захват лямбды — [this, Module, FullPath]
237 Объявляет — auto ReloadModuleFn = [this] (FModule* InModule, const TCHAR* InPath) { const uint32 DiscoveredSymbols = InModule->Stats.Discovered.load(); const uint64 ModuleBegin = InModule->Base; const uint64 ModuleEnd = InModule->Base + InModule->Size; auto ReresolveOnSuccess = [this, DiscoveredSymbols, ModuleBegin, ModuleEnd] (TArray<TTuple<uint64,FResolvedSymbol*>>& OutSymbols) { OutSymbols.Reserve(DiscoveredSymbols); FReadScopeLock _(SymbolsLock); for (auto Pair : SymbolCacheLookup) { const uint64 Address = Pair.template Get<0>(); FResolvedSymbol* Symbol = const_cast<FResolvedSymbol*>(Pair.template Get<1>()); if (FMath::IsWithin(Address, ModuleBegin, ModuleEnd)) { OutSymbols.Add(TTuple<uint64,FResolvedSymbol*>(Address, Symbol)); } } }; Resolver->QueueModuleReload(InModule, InPath, ReresolveOnSuccess); // Wait for the resolver to do it's work do { FPlatformProcess::Sleep(0.1f); } while (InModule->Status.load() == EModuleStatus::Pending); return InModule->Status.load(); };
271 Вызывает UE_LOGF(LogTraceServices, Display, "[Modules] Queuing symbol loading using path %ls.", *FullPath)
274 Объявляет — const EModuleStatus Result = ReloadModuleFn(Module, *FullPath);
276 Если (Result == EModuleStatus::Loaded)
279   Объявляет — IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
280   Объявляет — const FString Directory = PlatformFile->DirectoryExists(*FullPath) ? FullPath : FPaths::GetPath(FullPath);
282   Объявляет — TArray<FModule*> OtherModules;
284   Объявляет — FReadScopeLock _(ModulesLock);
285   Цикл — for (uint32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex)
287     Объявляет — FModule* OtherModule = &Modules[ModuleIndex];
288     Если (OtherModule != Module)
290       Объявляет — const EModuleStatus ModuleStatus = OtherModule->Status.load();
291       Если (ModuleStatus >= EModuleStatus::FailedStatusStart)
293         Вызывает OtherModules.Add(OtherModule)
298   Перебор — for (FModule* OtherModule : OtherModules)
300     Если (LoadSymbolsAbort)
302       Завершает вызов без значения
304     Вызывает ReloadModuleFn(OtherModule, *Directory)
308 Вызывает UE_LOGF(LogTraceServices, Display, "[Modules] Completed loading symbols for path %ls.", *FullPath)
```

<a id="sym-987312"></a>

## TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath::__anonaca14de80102::__anonaca14de80202

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 238 · function

```
TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath::__anonaca14de80102::__anonaca14de80202(FModule* InModule, const TCHAR* InPath)
```

Лямбда AST · строки 238–269

```
237 Захват лямбды — [this]
239 Объявляет — const uint32 DiscoveredSymbols = InModule->Stats.Discovered.load();
240 Объявляет — const uint64 ModuleBegin = InModule->Base;
241 Объявляет — const uint64 ModuleEnd = InModule->Base + InModule->Size;
243 Объявляет — auto ReresolveOnSuccess = [this, DiscoveredSymbols, ModuleBegin, ModuleEnd] (TArray<TTuple<uint64,FResolvedSymbol*>>& OutSymbols) { OutSymbols.Reserve(DiscoveredSymbols); FReadScopeLock _(SymbolsLock); for (auto Pair : SymbolCacheLookup) { const uint64 Address = Pair.template Get<0>(); FResolvedSymbol* Symbol = const_cast<FResolvedSymbol*>(Pair.template Get<1>()); if (FMath::IsWithin(Address, ModuleBegin, ModuleEnd)) { OutSymbols.Add(TTuple<uint64,FResolvedSymbol*>(Address, Symbol)); } } };
259 Вызывает Resolver->QueueModuleReload(InModule, InPath, ReresolveOnSuccess)
262 Тело цикла — do
264   Вызывает FPlatformProcess::Sleep(0.1f)
262 Условие продолжения — (InModule->Status.load() == EModuleStatus::Pending)
268 Возвращает InModule->Status.load()
```

<a id="sym-987313"></a>

## TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath::__anonaca14de80102::__anonaca14de80202::__anonaca14de80302

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 244 · function

```
TraceServices::TModuleProvider::LoadSymbolsForModuleUsingPath::__anonaca14de80102::__anonaca14de80202::__anonaca14de80302(TArray<TTuple<uint64,FResolvedSymbol*>>& OutSymbols)
```

Лямбда AST · строки 244–257

```
243 Захват лямбды — [this, DiscoveredSymbols, ModuleBegin, ModuleEnd]
245 Вызывает OutSymbols.Reserve(DiscoveredSymbols)
247 Объявляет — FReadScopeLock _(SymbolsLock);
248 Перебор — for (auto Pair : SymbolCacheLookup)
250   Объявляет — const uint64 Address = Pair.template Get<0>();
251   Объявляет — FResolvedSymbol* Symbol = const_cast<FResolvedSymbol*>(Pair.template Get<1>());
252   Если (FMath::IsWithin(Address, ModuleBegin, ModuleEnd))
254     Вызывает OutSymbols.Add(TTuple<uint64,FResolvedSymbol*>(Address, Symbol))
```

<a id="sym-987314"></a>

## TraceServices::TModuleProvider::EnumerateSymbolSearchPaths

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 320 · function

```
void TraceServices::TModuleProvider::EnumerateSymbolSearchPaths(TFunctionRef<void (FStringView Path)> Callback) const
```

Передаёт управление Resolver->EnumerateSymbolSearchPaths с аргументами Callback. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает Resolver->EnumerateSymbolSearchPaths(Callback)
```

<a id="sym-987315"></a>

## TraceServices::TModuleProvider::GetStats

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 328 · function

```
void TraceServices::TModuleProvider::GetStats(FStats * OutStats) const
```

AST · строки 328–339

```
331 Вызывает Resolver->GetStats(OutStats)
337 Записывает в OutStats->SymbolsDiscovered значение SymbolsDiscovered.load() + NumCachedSymbols
338 Записывает в OutStats->SymbolsCached значение NumCachedSymbols
```

<a id="sym-987316"></a>

## TraceServices::TModuleProvider::HasFinishedResolving

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 344 · function

```
bool TraceServices::TModuleProvider::HasFinishedResolving() const
```

Возвращает результат Resolver->HasFinishedResolving без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает Resolver->HasFinishedResolving()
```

<a id="sym-987317"></a>

## TraceServices::TModuleProvider::GetSafeFullName

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 352 · function

```
const TCHAR * TraceServices::TModuleProvider::GetSafeFullName(FStringView InFullName)
```

AST · строки 352–380

```
355 Если (InFullName.StartsWith(TEXT("\\\\")))
358   Объявляет — static TArray<FString> AllowedNetworkPaths = [](){ FString SettingsIni; TArray<FString> OutPaths; if (FConfigContext::ReadIntoGConfig().Load(TEXT("UnrealInsightsSettings"), SettingsIni) && GConfig != nullptr) { GConfig->GetArray(TEXT("Insights"), TEXT("AllowedNetworkPaths"), OutPaths, SettingsIni); } return MoveTemp(OutPaths); }();
368   Перебор — for (const auto& AllowedNetworkPath : AllowedNetworkPaths)
370     Если (FPathViews::IsParentPathOf(AllowedNetworkPath, InFullName))
372       Возвращает Session.StoreString(InFullName)
376   Вызывает UE_LOGF(LogTraceServices, Warning, "[Modules] Module '%.*ls' is ignored. If trusted add to 'AllowedNetworkPaths' setting.", InFullName.Len(), InFullName.GetData())
377   Возвращает nullptr
379 Возвращает Session.StoreString(InFullName)
```

<a id="sym-987318"></a>

## TraceServices::TModuleProvider::GetSafeFullName::__anonaca14de80402

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 358 · function

```
TraceServices::TModuleProvider::GetSafeFullName::__anonaca14de80402()
```

Лямбда AST · строки 358–366

```
358 Захват лямбды — []
359 Объявляет — FString SettingsIni;
360 Объявляет — TArray<FString> OutPaths;
361 Если (FConfigContext::ReadIntoGConfig().Load(TEXT("UnrealInsightsSettings"), SettingsIni) && GConfig != nullptr)
363   Вызывает GConfig->GetArray(TEXT("Insights"), TEXT("AllowedNetworkPaths"), OutPaths, SettingsIni)
365 Возвращает MoveTemp(OutPaths)
```

<a id="sym-987319"></a>

## TraceServices::TModuleProvider::OnModuleLoad

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 385 · function

```
void TraceServices::TModuleProvider::OnModuleLoad(const FStringView & ModuleName,uint64 Base,uint32 Size,const uint8 * ImageId,uint32 ImageIdSize)
```

AST · строки 385–445

```
387 Если (ModuleName.Len() == 0)
389   Вызывает UE_LOGF(LogTraceServices, Warning, "[Modules] No name module is ignored (Base=0x%llX, Size=%u) !!!", Base, Size)
390   Завершает вызов без значения
393 Объявляет — const FStringView NameTemp = FPathViews::GetCleanFilename(ModuleName);
394 Объявляет — const TCHAR* Name = Session.StoreString(NameTemp);
395 Объявляет — const TCHAR* FullName = GetSafeFullName(ModuleName);
396 Если (!FullName)
398   Завершает вызов без значения
401 Объявляет — FWriteScopeLock _(ModulesLock);
403 Цикл — for (uint32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex)
405   Объявляет — FModule& LoadedModule = Modules[ModuleIndex];
408   Если (LoadedModule.Name == Name && // only comparing pointers from session's string store LoadedModule.Base == Base && LoadedModule.Size == Size)
412     Если (LoadedModule.bIsUnloaded)
414       Вызывает UE_LOGF(LogTraceServices, Log, "[Modules] Re-loaded module %ls (Base=0x%llX, Size=%u).", LoadedModule.Name, LoadedModule.Base, LoadedModule.Size)
415       Записывает в LoadedModule.bIsUnloaded значение false
417     Иначе
420       Вызывает UE_LOGF(LogTraceServices, Warning, "[Modules] Duplicated module %ls (Base=0x%llX, Size=%u) !!!", LoadedModule.Name, LoadedModule.Base, LoadedModule.Size)
422     Завершает вызов без значения
426   Если (!LoadedModule.bIsUnloaded && Base + Size > LoadedModule.Base && Base < LoadedModule.Base + LoadedModule.Size)
431     Вызывает UE_LOGF(LogTraceServices, Warning, "[Modules] Module %ls (Base=0x%llX, Size=%u) overlaps with module %ls (Base=0x%llX, Size=%u) !!!", Name, Base, Size, LoadedModule.Name, LoadedModule.Base, LoadedModule.Size)
436 Объявляет — FModule& NewModule = Modules.EmplaceBack(Name, FullName, Base, Size, EModuleStatus::Discovered);
438 Вызывает UE_LOGF(LogTraceServices, Log, "[Modules] Loaded module %ls (Base=0x%llX, Size=%u).", NewModule.Name, NewModule.Base, NewModule.Size)
442 Записывает в NewModule.Stats.Cached значение GetNumCachedSymbolsFromModule(Base, Size)
444 Вызывает Resolver->QueueModuleLoad(ImageId, ImageIdSize, &NewModule)
```

<a id="sym-987320"></a>

## TraceServices::TModuleProvider::OnModuleUnload

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 450 · function

```
void TraceServices::TModuleProvider::OnModuleUnload(uint64 Base)
```

AST · строки 450–469

```
452 Объявляет — FWriteScopeLock _(ModulesLock);
455 Цикл — for (uint32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex)
457   Объявляет — FModule& LoadedModule = Modules[ModuleIndex];
459   Если (LoadedModule.Base == Base && !LoadedModule.bIsUnloaded)
461     Записывает в LoadedModule.bIsUnloaded значение true
462     Вызывает UE_LOGF(LogTraceServices, Log, "[Modules] Unloaded module %ls (Base=0x%llX, Size=%u).", LoadedModule.Name, LoadedModule.Base, LoadedModule.Size)
463     Завершает вызов без значения
468 Вызывает UE_LOGF(LogTraceServices, Warning, "[Modules] No module to unload with Base=0x%llX !!!", Base)
```

<a id="sym-987321"></a>

## TraceServices::TModuleProvider::OnAnalysisComplete

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 474 · function

```
void TraceServices::TModuleProvider::OnAnalysisComplete()
```

Передаёт управление Resolver->OnAnalysisComplete без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает Resolver->OnAnalysisComplete()
```

<a id="sym-987322"></a>

## TraceServices::TModuleProvider::SaveSymbolsToCache

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 482 · function

```
void TraceServices::TModuleProvider::SaveSymbolsToCache(IAnalysisCache & Cache)
```

AST · строки 482–511

```
485 Объявляет — TMap<const FResolvedSymbol*, uint64> SymbolReverseLookup;
486 Вызывает SymbolReverseLookup.Reserve(SymbolCacheLookup.Num())
487 Вызывает Algo::Transform(SymbolCacheLookup, SymbolReverseLookup, [](const TTuple<uint64, const FResolvedSymbol*>& Pair) { return TTuple<const FResolvedSymbol*, uint64>(Pair.Value, Pair.Key); })
492 Объявляет — TCachedPagedArray<FSavedSymbol, 1024> SavedSymbols(TEXT("ModuleProvider.Symbols"), Cache);
493 Объявляет — const uint32 NumPreviouslySavedSymbols = static_cast<uint32>(SavedSymbols.Num());
494 Объявляет — const uint32 NumSymbols = static_cast<uint32>(SymbolCache.Num());
495 Объявляет — uint32 NumSavedSymbols = 0;
496 Цикл — for (uint32 SymbolIndex = NumPreviouslySavedSymbols; SymbolIndex < NumSymbols; ++SymbolIndex)
498   Объявляет — const FResolvedSymbol& Symbol = SymbolCache[SymbolIndex];
499   Если (Symbol.GetResult() != ESymbolQueryResult::OK)
501     Переходит к следующей итерации — continue;
503   Объявляет — const uint64* Address = SymbolReverseLookup.Find(&Symbol);
504   Объявляет — const uint32 ModuleOffset = static_cast<uint32>(Strings.Store_GetOffset(Symbol.Module));
505   Объявляет — const uint32 NameOffset = static_cast<uint32>(Strings.Store_GetOffset(Symbol.Name));
506   Объявляет — const uint32 FileOffset = static_cast<uint32>(Strings.Store_GetOffset(Symbol.File));
507   Вызывает SavedSymbols.EmplaceBack(FSavedSymbol{*Address, ModuleOffset, NameOffset, FileOffset, Symbol.Line})
508   Операция — ++NumSavedSymbols
510 Вызывает UE_LOGF(LogTraceServices, Display, "[Modules] Added %d symbols to the %d previously saved symbols.", NumSavedSymbols, NumPreviouslySavedSymbols)
```

<a id="sym-987323"></a>

## TraceServices::TModuleProvider::SaveSymbolsToCache::__anonaca14de80502

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 487 · function

```
TraceServices::TModuleProvider::SaveSymbolsToCache::__anonaca14de80502(const TTuple<uint64, const FResolvedSymbol*>& Pair)
```

Лямбда AST · строки 487–489

```
487 Захват лямбды — []
488 Возвращает TTuple<const FResolvedSymbol*, uint64>(Pair.Value, Pair.Key)
```

<a id="sym-987324"></a>

## TraceServices::TModuleProvider::LoadSymbolsFromCache

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 516 · function

```
void TraceServices::TModuleProvider::LoadSymbolsFromCache(IAnalysisCache & Cache)
```

AST · строки 516–544

```
519 Объявляет — TCachedPagedArray<FSavedSymbol, 1024> SavedSymbols(TEXT("ModuleProvider.Symbols"), Cache);
520 Цикл — for (uint64 SymbolIndex = 0; SymbolIndex < SavedSymbols.Num(); ++SymbolIndex)
522   Объявляет — const FSavedSymbol& Symbol = SavedSymbols[SymbolIndex];
523   Объявляет — const TCHAR* Module = Strings.GetStringAtOffset(Symbol.ModuleOffset);
524   Объявляет — const TCHAR* Name = Strings.GetStringAtOffset(Symbol.NameOffset);
525   Объявляет — const TCHAR* File = Strings.GetStringAtOffset(Symbol.FileOffset);
526   Если (Module == nullptr || Name == nullptr || File == nullptr)
528     Вызывает UE_LOGF(LogTraceServices, Warning, "[Modules] Found cached symbol (address 0x%llX) which referenced unknown string !!!", Symbol.Address)
529     Переходит к следующей итерации — continue;
531   Объявляет — FResolvedSymbol& Resolved = SymbolCache.EmplaceBack(ESymbolQueryResult::OK, Module, Name, File, static_cast<uint16>(Symbol.Line), EResolvedSymbolFilterStatus::Unknown);
532   Вызывает SymbolCacheLookup.Add(Symbol.Address, &Resolved)
534 Записывает в NumCachedSymbols значение SymbolCacheLookup.Num()
537 Вызывает ParallelFor(static_cast<int32>(SymbolCache.Num()), [this](int32 Index) { SymbolFilter.Update(SymbolCache[Index]); }, EParallelForFlags::BackgroundPriority)
543 Вызывает UE_LOGF(LogTraceServices, Display, "[Modules] Loaded %d symbols from cache.", SymbolCacheLookup.Num())
```

<a id="sym-987325"></a>

## TraceServices::TModuleProvider::LoadSymbolsFromCache::__anonaca14de80602

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 538 · function

```
TraceServices::TModuleProvider::LoadSymbolsFromCache::__anonaca14de80602(int32 Index)
```

Лямбда AST · строки 538–540

```
537 Захват лямбды — [this]
539 Вызывает SymbolFilter.Update(SymbolCache[Index])
```

<a id="sym-987326"></a>

## TraceServices::TModuleProvider::GetNumCachedSymbolsFromModule

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 549 · function

```
uint32 TraceServices::TModuleProvider::GetNumCachedSymbolsFromModule(uint64 Base,uint32 Size)
```

AST · строки 549–564

```
551 Объявляет — uint32 Count(0);
552 Объявляет — const uint64 Start = Base;
553 Объявляет — const uint64 End = Base + Size;
554 Объявляет — FWriteScopeLock _(SymbolsLock);
555 Перебор — for (auto& AddressSymbolPair : SymbolCacheLookup)
557   Объявляет — const uint64 Address = AddressSymbolPair.template Get<0>();
558   Если (FMath::IsWithin(Address, Start, End))
560     Операция — ++Count
563 Возвращает Count
```

<a id="sym-987327"></a>

## TraceServices::FResolvedSymbolFilter::FResolvedSymbolFilter

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 568 · function

```
TraceServices::FResolvedSymbolFilter::FResolvedSymbolFilter()
```

AST · строки 568–601

```
575 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("FMemory::"))
576 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("FMallocWrapper::"))
577 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("FMallocPoisonProxy::"))
578 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("FMallocLeakDetectionProxy::"))
579 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("FVirtualWinApiHooks::"))
580 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("Malloc"))
581 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("Realloc"))
582 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("Free"))
583 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("MemoryTrace_"))
584 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("operator new"))
585 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("operator delete"))
586 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("std::"))
587 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("FWindowsPlatformMemory::"))
588 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("FCachedOSPageAllocator::"))
589 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("FMallocBinned"))
590 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("FD3D12Adapter::TraceMemoryAllocation"))
591 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("AnsiMalloc"))
592 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("AnsiRealloc"))
593 Вызывает IgnoreSymbolsByFunctionName.Add(TEXTVIEW("AnsiFree"))
596 Вызывает IgnoreSymbolsByFilePath.Add(TEXTVIEW("/Containers/"))
597 Вызывает IgnoreSymbolsByFilePath.Add(TEXTVIEW("/ConcurrentLinearAllocator"))
598 Вызывает IgnoreSymbolsByFilePath.Add(TEXTVIEW("/D3D12PoolAllocator"))
599 Вызывает IgnoreSymbolsByFilePath.Add(TEXTVIEW("/AutoRTFM/"))
600 Вызывает IgnoreSymbolsByFilePath.Add(TEXTVIEW("/HAL/FMemory.inl"))
```

<a id="sym-987328"></a>

## TraceServices::FResolvedSymbolFilter::~FResolvedSymbolFilter

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 605 · function

```
TraceServices::FResolvedSymbolFilter::~FResolvedSymbolFilter()
```

AST · строки 605–607

```
606 Пустое тело функции.
```

<a id="sym-987329"></a>

## TraceServices::FResolvedSymbolFilter::Update

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 611 · function

```
void TraceServices::FResolvedSymbolFilter::Update(FResolvedSymbol & InSymbol) const
```

AST · строки 611–664

```
613 Объявляет — bool bIsFiltered = false;
615 Если (InSymbol.GetResult() == ESymbolQueryResult::NotLoaded)
617   Записывает в bIsFiltered значение true
620 Если (!bIsFiltered && InSymbol.Module)
623   Перебор — for (const FStringView& Prefix : IgnoreSymbolsByModuleName)
625     Если (FCString::Strnicmp(InSymbol.Module, Prefix.GetData(), Prefix.Len()) == 0)
627       Записывает в bIsFiltered значение true
628       Выходит из ближайшего цикла или switch — break;
633 Если (!bIsFiltered && InSymbol.Name)
636   Перебор — for (const FStringView& Prefix : IgnoreSymbolsByFunctionName)
638     Если (FCString::Strnicmp(InSymbol.Name, Prefix.GetData(), Prefix.Len()) == 0)
640       Записывает в bIsFiltered значение true
641       Выходит из ближайшего цикла или switch — break;
646 Если (!bIsFiltered && InSymbol.File)
648   Объявляет — FString File(InSymbol.File);
649   Вызывает File.ReplaceCharInline(TEXT('\\'), TEXT('/'), ESearchCase::CaseSensitive)
652   Перебор — for (const FStringView& SubString : IgnoreSymbolsByFilePath)
654     Если (File.Contains(SubString, ESearchCase::CaseSensitive))
656       Записывает в bIsFiltered значение true
657       Выходит из ближайшего цикла или switch — break;
662 Объявляет — EResolvedSymbolFilterStatus FilterStatus = bIsFiltered ? TraceServices::EResolvedSymbolFilterStatus::Filtered : TraceServices::EResolvedSymbolFilterStatus::NotFiltered;
663 Вызывает InSymbol.FilterStatus.store(FilterStatus, std::memory_order_release)
```

<a id="sym-987330"></a>

## TraceServices::CreateModuleProvider

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 668 · function

```
TSharedPtr<IModuleAnalysisProvider> TraceServices::CreateModuleProvider(IAnalysisSession & InSession,const FAnsiStringView & InSymbolFormat)
```

AST · строки 668–691

```
670 Объявляет — TSharedPtr<IModuleAnalysisProvider> Provider;
672 Ветка препроцессора — #if USE_SYMSLIB && UE_SYMSLIB_AVAILABLE
673   Если (!Provider && (InSymbolFormat.Equals("pdb") || InSymbolFormat.Equals("dwarf")))
675     Записывает в Provider значение MakeShared<TModuleProvider<FSymslibResolver>>(InSession)
678 Ветка препроцессора — #if PLATFORM_WINDOWS && USE_DBGHELP
679   Если (!Provider && InSymbolFormat.Equals("pdb"))
681     Записывает в Provider значение MakeShared<TModuleProvider<FDbgHelpResolver>>(InSession)
684 Ветка препроцессора — #if USE_PSYMRESOLVER
685   Если (!Provider && InSymbolFormat.Equals("psym"))
687     Записывает в Provider значение MakeShared<TModuleProvider<FPsymResolver>>(InSession)
690 Возвращает Provider
```

<a id="sym-987331"></a>

## TraceServices::GetModuleProviderName

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 695 · function

```
FName TraceServices::GetModuleProviderName()
```

AST · строки 695–699

```
697 Объявляет — static const FName Name("ModuleProvider");
698 Возвращает Name
```

<a id="sym-987332"></a>

## TraceServices::ReadModuleProvider

Source/Developer/TraceServices/Private/Model/ModuleProvider.cpp, строка 703 · function

```
const IModuleProvider * TraceServices::ReadModuleProvider(const IAnalysisSession & Session)
```

AST · строки 703–706

```
705 Возвращает Session.ReadProvider<IModuleProvider>(GetModuleProviderName())
```

<a id="sym-987333"></a>

## TraceServices::IModuleAnalysisProvider::OnModuleLoad

Source/Developer/TraceServices/Private/Model/ModuleProvider.h, строка 16 · prototype

```
void TraceServices::IModuleAnalysisProvider::OnModuleLoad(const FStringView & Module,uint64 Base,uint32 Size,const uint8 * ImageId,uint32 ImageIdSize)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-987334"></a>

## TraceServices::IModuleAnalysisProvider::OnModuleUnload

Source/Developer/TraceServices/Private/Model/ModuleProvider.h, строка 17 · prototype

```
void TraceServices::IModuleAnalysisProvider::OnModuleUnload(uint64 Base)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-987335"></a>

## TraceServices::IModuleAnalysisProvider::OnAnalysisComplete

Source/Developer/TraceServices/Private/Model/ModuleProvider.h, строка 18 · prototype

```
void TraceServices::IModuleAnalysisProvider::OnAnalysisComplete()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-987336"></a>

## TraceServices::CreateModuleProvider

Source/Developer/TraceServices/Private/Model/ModuleProvider.h, строка 22 · prototype

```
TSharedPtr<IModuleAnalysisProvider> TraceServices::CreateModuleProvider(IAnalysisSession & Session,const FAnsiStringView & SymbolFormat)
```

[Разбор связанной реализации](symbols-0988.md#sym-987330)

Комментарий исходника

```
Create a module provider with the given symbol format.
```

<a id="sym-987337"></a>

## TraceServices::LexToString

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 11 · function

```
const TCHAR * TraceServices::LexToString(const ENetProfilerChannelCloseReason Value)
```

AST · строки 11–28

```
13 Выбор ветви — switch (Value)
15   Ветка ENetProfilerChannelCloseReason::Destroyed
16     Возвращает TEXT("Destroyed")
17   Ветка ENetProfilerChannelCloseReason::Dormancy
18     Возвращает TEXT("Dormancy")
19   Ветка ENetProfilerChannelCloseReason::LevelUnloaded
20     Возвращает TEXT("LevelUnloaded")
21   Ветка ENetProfilerChannelCloseReason::Relevancy
22     Возвращает TEXT("Relevancy")
23   Ветка ENetProfilerChannelCloseReason::TearOff
24     Возвращает TEXT("TearOff")
27 Возвращает TEXT("Unknown")
```

<a id="sym-987338"></a>

## TraceServices::LexToString

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 30 · function

```
const TCHAR * TraceServices::LexToString(const ENetProfilerConnectionState Value)
```

AST · строки 30–44

```
32 Выбор ветви — switch (Value)
34   Ветка ENetProfilerConnectionState::USOCK_Closed
35     Возвращает TEXT("Closed")
36   Ветка ENetProfilerConnectionState::USOCK_Open
37     Возвращает TEXT("Open")
38   Ветка ENetProfilerConnectionState::USOCK_Pending
39     Возвращает TEXT("Pending")
40   Ветка ENetProfilerConnectionState::USOCK_Invalid
41   Ветка default
42     Возвращает TEXT("Invalid")
```

<a id="sym-987339"></a>

## TraceServices::FNetProfilerProvider::FNetProfilerProvider

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 46 · function

```
TraceServices::FNetProfilerProvider::FNetProfilerProvider(IAnalysisSession & InSession)
```

AST · строки 46–64

```
47 Инициализирует — : Session(InSession) , Connections(InSession.GetLinearAllocator(), 4096) , NetTraceVersion(0U) , ConnectionChangeCount(0u) , GameInstanceChangeCount(0u)
54 Вызывает AddNetProfilerName(TEXT("N/A"))
56 Вызывает AggregatedStatsTableLayout. AddColumn(&FNetProfilerAggregatedStats::EventTypeIndex, TEXT("EventTypeIndex")). AddColumn(&FNetProfilerAggregatedStats::InstanceCount, TEXT("Count")). AddColumn(&FNetProfilerAggregatedStats::TotalInclusive, TEXT("Incl")). AddColumn(&FNetProfilerAggregatedStats::MaxInclusive, TEXT("I.Max")). AddColumn(&FNetProfilerAggregatedStats::AverageInclusive, TEXT("I.Avg")). AddColumn(&FNetProfilerAggregatedStats::TotalExclusive, TEXT("Excl")). AddColumn(&FNetProfilerAggregatedStats::MaxExclusive, TEXT("E.Max"))
```

<a id="sym-987340"></a>

## TraceServices::FNetProfilerProvider::~FNetProfilerProvider

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 66 · function

```
TraceServices::FNetProfilerProvider::~FNetProfilerProvider()
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-987341"></a>

## TraceServices::FNetProfilerProvider::SetNetTraceVersion

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 70 · function

```
void TraceServices::FNetProfilerProvider::SetNetTraceVersion(uint32 Version)
```

AST · строки 70–75

```
72 Вызывает Session.WriteAccessCheck()
74 Записывает в NetTraceVersion значение Version
```

<a id="sym-987342"></a>

## TraceServices::FNetProfilerProvider::GetNetTraceVersion

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 77 · function

```
uint32 TraceServices::FNetProfilerProvider::GetNetTraceVersion() const
```

AST · строки 77–80

```
79 Возвращает NetTraceVersion
```

<a id="sym-987343"></a>

## TraceServices::FNetProfilerProvider::AddNetProfilerName

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 82 · function

```
FNetProfilerNameIndexType TraceServices::FNetProfilerProvider::AddNetProfilerName(const TCHAR * Name)
```

AST · строки 82–91

```
84 Вызывает Session.WriteAccessCheck()
86 Объявляет — FNetProfilerName& NewName = Names.AddDefaulted_GetRef();
87 Записывает в NewName.NameIndex значение Names.Num() - 1
88 Записывает в NewName.Name значение Session.StoreString(Name)
90 Возвращает NewName.NameIndex
```

<a id="sym-987344"></a>

## TraceServices::FNetProfilerProvider::GetNetProfilerName

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 93 · function

```
const FNetProfilerName * TraceServices::FNetProfilerProvider::GetNetProfilerName(FNetProfilerNameIndexType NameIndex) const
```

AST · строки 93–96

```
95 Возвращает NameIndex < (uint32)Names.Num() ? &Names[NameIndex] : nullptr
```

<a id="sym-987345"></a>

## TraceServices::FNetProfilerProvider::AddNetProfilerEventType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 98 · function

```
uint32 TraceServices::FNetProfilerProvider::AddNetProfilerEventType(FNetProfilerNameIndexType NameIndex,uint32 Level)
```

AST · строки 98–109

```
100 Вызывает Session.WriteAccessCheck()
102 Объявляет — FNetProfilerEventType& NewEventType = EventTypes.AddDefaulted_GetRef();
103 Записывает в NewEventType.EventTypeIndex значение EventTypes.Num() - 1
104 Записывает в NewEventType.NameIndex значение NameIndex
105 Записывает в NewEventType.Name значение GetNetProfilerName(NameIndex)->Name
106 Записывает в NewEventType.Level значение IntCastChecked<uint16>(Level)
108 Возвращает NewEventType.EventTypeIndex
```

<a id="sym-987346"></a>

## TraceServices::FNetProfilerProvider::GetNetProfilerEventType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 111 · function

```
const FNetProfilerEventType * TraceServices::FNetProfilerProvider::GetNetProfilerEventType(uint32 EventTypeIndex) const
```

AST · строки 111–114

```
113 Возвращает EventTypeIndex < (uint32)EventTypes.Num() ? &EventTypes[EventTypeIndex] : nullptr
```

<a id="sym-987347"></a>

## TraceServices::FNetProfilerProvider::AddNetProfilerStatsCounterType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 116 · function

```
uint32 TraceServices::FNetProfilerProvider::AddNetProfilerStatsCounterType(FNetProfilerNameIndexType NameIndex,ENetProfilerStatsCounterType Type)
```

AST · строки 116–126

```
118 Вызывает Session.WriteAccessCheck()
120 Объявляет — FNetProfilerStatsCounterType& NewStatsCounterType = StatsCounterTypes.AddDefaulted_GetRef();
121 Записывает в NewStatsCounterType.StatsCounterTypeIndex значение StatsCounterTypes.Num() - 1
122 Записывает в NewStatsCounterType.NameIndex значение NameIndex
123 Записывает в NewStatsCounterType.Type значение Type
125 Возвращает NewStatsCounterType.StatsCounterTypeIndex
```

<a id="sym-987348"></a>

## TraceServices::FNetProfilerProvider::GetNetProfilerStatsCounterType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 128 · function

```
const FNetProfilerStatsCounterType * TraceServices::FNetProfilerProvider::GetNetProfilerStatsCounterType(uint32 StatsCounterTypeIndex) const
```

AST · строки 128–131

```
130 Возвращает StatsCounterTypeIndex < (uint32)StatsCounterTypes.Num() ? &StatsCounterTypes[StatsCounterTypeIndex] : nullptr
```

<a id="sym-987349"></a>

## TraceServices::FNetProfilerProvider::CreateGameInstance

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 133 · function

```
FNetProfilerGameInstanceInternal & TraceServices::FNetProfilerProvider::CreateGameInstance()
```

Границы Ctags · строки 133–157

```
135 Вызывает Session.WriteAccessCheck()
137 Объявляет — FNetProfilerGameInstanceInternal& GameInstance = GameInstances.AddDefaulted_GetRef();
138 Записывает в GameInstance.Instance.GameInstanceIndex значение GameInstances.Num() - 1
140 Записывает в GameInstance.Objects значение (TPagedArray<FNetProfilerObjectInstance>*)Session.GetLinearAllocator().Allocate(sizeof(TPagedArray<FNetProfilerObjectInstance>))
141 Операция — new (GameInstance.Objects) TPagedArray<FNetProfilerObjectInstance>(Session.GetLinearAllocator(), 4096)
142 Записывает в GameInstance.ObjectsChangeCount значение 0u
144 Записывает в GameInstance.Frames значение (TPagedArray<FNetProfilerFrame>*)Session.GetLinearAllocator().Allocate(sizeof(TPagedArray<FNetProfilerFrame>))
145 Операция — new (GameInstance.Frames) TPagedArray<FNetProfilerFrame>(Session.GetLinearAllocator(), 4096)
146 Записывает в GameInstance.FramesChangeCount значение 0u
148 Записывает в GameInstance.FrameStats значение (TPagedArray<FNetProfilerStats>*)Session.GetLinearAllocator().Allocate(sizeof(TPagedArray<FNetProfilerStats>))
149 Операция — new (GameInstance.FrameStats) TPagedArray<FNetProfilerStats>(Session.GetLinearAllocator(), 4096)
152 Вызывает CreateObject(GameInstance.Instance.GameInstanceIndex)
154 Вызывает MarkGameInstancesDirty()
156 Возвращает GameInstance
```

<a id="sym-987350"></a>

## TraceServices::FNetProfilerProvider::EditGameInstance

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 159 · function

```
FNetProfilerGameInstanceInternal * TraceServices::FNetProfilerProvider::EditGameInstance(uint32 GameInstanceIndex)
```

AST · строки 159–171

```
161 Вызывает Session.WriteAccessCheck()
163 Если (ensure(GameInstanceIndex < (uint32)GameInstances.Num()))
165   Возвращает &GameInstances[GameInstanceIndex]
167 Иначе
169   Возвращает nullptr
```

<a id="sym-987351"></a>

## TraceServices::FNetProfilerProvider::MarkGameInstancesDirty

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 173 · function

```
void TraceServices::FNetProfilerProvider::MarkGameInstancesDirty()
```

AST · строки 173–177

```
175 Вызывает Session.WriteAccessCheck()
176 Операция — ++GameInstanceChangeCount
```

<a id="sym-987352"></a>

## TraceServices::FNetProfilerProvider::CreateConnection

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 179 · function

```
FNetProfilerConnectionInternal & TraceServices::FNetProfilerProvider::CreateConnection(uint32 GameInstanceIndex)
```

Границы Ctags · строки 179–207

```
181 Вызывает Session.WriteAccessCheck()
183 Объявляет — FNetProfilerGameInstanceInternal* GameInstance = EditGameInstance(GameInstanceIndex);
184 Вызывает check(GameInstance)
187 Объявляет — uint32 ConnectionIndex = static_cast<uint32>(Connections.Num());
188 Объявляет — FNetProfilerConnectionInternal& Connection = Connections.PushBack();
190 Записывает в Connection.Connection.ConnectionIndex значение ConnectionIndex
191 Записывает в Connection.Connection.GameInstanceIndex значение GameInstanceIndex
192 Записывает в Connection.Connection.bHasIncomingData значение false
193 Записывает в Connection.Connection.bHasOutgoingData значение false
195 Вызывает GameInstance->Connections.Push(ConnectionIndex)
198 Записывает в Connection.Data[ENetProfilerConnectionMode::Outgoing] значение (FNetProfilerConnectionData*)Session.GetLinearAllocator().Allocate(sizeof(FNetProfilerConnectionData))
199 Операция — new (Connection.Data[ENetProfilerConnectionMode::Outgoing]) FNetProfilerConnectionData(Session.GetLinearAllocator())
201 Записывает в Connection.Data[ENetProfilerConnectionMode::Incoming] значение (FNetProfilerConnectionData*)Session.GetLinearAllocator().Allocate(sizeof(FNetProfilerConnectionData))
202 Операция — new (Connection.Data[ENetProfilerConnectionMode::Incoming]) FNetProfilerConnectionData(Session.GetLinearAllocator())
204 Операция — ++ConnectionChangeCount
206 Возвращает Connection
```

<a id="sym-987353"></a>

## TraceServices::FNetProfilerProvider::CreateObject

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 209 · function

```
FNetProfilerObjectInstance & TraceServices::FNetProfilerProvider::CreateObject(uint32 GameInstanceIndex)
```

Границы Ctags · строки 209–221

```
211 Вызывает Session.WriteAccessCheck()
213 Объявляет — FNetProfilerGameInstanceInternal* GameInstance = EditGameInstance(GameInstanceIndex);
214 Вызывает check(GameInstance)
216 Объявляет — FNetProfilerObjectInstance& Object = GameInstance->Objects->PushBack();
217 Записывает в Object.ObjectIndex значение static_cast<uint32>(GameInstance->Objects->Num()) - 1
218 Операция — ++GameInstance->ObjectsChangeCount
220 Возвращает Object
```

<a id="sym-987354"></a>

## TraceServices::FNetProfilerProvider::EditObject

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 223 · function

```
FNetProfilerObjectInstance * TraceServices::FNetProfilerProvider::EditObject(uint32 GameInstanceIndex,uint32 ObjectIndex)
```

AST · строки 223–239

```
225 Вызывает Session.WriteAccessCheck()
227 Объявляет — FNetProfilerGameInstanceInternal* GameInstance = EditGameInstance(GameInstanceIndex);
228 Вызывает check(GameInstance)
230 Если (ensure(ObjectIndex < (uint32)GameInstance->Objects->Num()))
232   Операция — ++GameInstance->ObjectsChangeCount
233   Возвращает &(*GameInstance->Objects)[ObjectIndex]
235 Иначе
237   Возвращает nullptr
```

<a id="sym-987355"></a>

## TraceServices::FNetProfilerProvider::EditConnection

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 241 · function

```
FNetProfilerConnectionInternal * TraceServices::FNetProfilerProvider::EditConnection(uint32 ConnectionIndex)
```

AST · строки 241–254

```
243 Вызывает Session.WriteAccessCheck()
245 Если (ensure(ConnectionIndex < (uint32)Connections.Num()))
247   Операция — ++ConnectionChangeCount
248   Возвращает &Connections[ConnectionIndex]
250 Иначе
252   Возвращает nullptr
```

<a id="sym-987356"></a>

## TraceServices::FNetProfilerProvider::EditPacketDeliveryStatus

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 256 · function

```
void TraceServices::FNetProfilerProvider::EditPacketDeliveryStatus(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 SequenceNumber,ENetProfilerDeliveryStatus DeliveryStatus)
```

AST · строки 256–275

```
258 Вызывает check(ConnectionIndex < (uint32)Connections.Num())
260 Объявляет — FNetProfilerConnectionInternal& Connection = Connections[ConnectionIndex];
261 Объявляет — FNetProfilerConnectionData& Data = *Connections[ConnectionIndex].Data[Mode];
264 Объявляет — uint32 PacketCount = static_cast<uint32>(Data.Packets.Num());
265 Цикл — for (uint32 It = 0; It < PacketCount; ++It)
267   Объявляет — const uint32 PacketIndex = PacketCount - It - 1u;
268   Если (Data.Packets[PacketIndex].SequenceNumber == SequenceNumber)
270     Записывает в Data.Packets[PacketIndex].DeliveryStatus значение DeliveryStatus
271     Операция — ++Data.PacketChangeCount
272     Завершает вызов без значения
```

<a id="sym-987357"></a>

## TraceServices::FNetProfilerProvider::EditConnectionData

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 277 · function

```
FNetProfilerConnectionData & TraceServices::FNetProfilerProvider::EditConnectionData(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode)
```

Границы Ctags · строки 277–295

```
279 Вызывает check(ConnectionIndex < (uint32)Connections.Num())
281 Объявляет — FNetProfilerConnectionInternal& Connection = Connections[ConnectionIndex];
283 Если (Mode == ENetProfilerConnectionMode::Incoming && !Connection.Connection.bHasIncomingData)
285   Записывает в Connection.Connection.bHasIncomingData значение true
286   Операция — ++ConnectionChangeCount
288 Если (Mode == ENetProfilerConnectionMode::Outgoing && !Connection.Connection.bHasOutgoingData)
290   Записывает в Connection.Connection.bHasOutgoingData значение true
291   Операция — ++ConnectionChangeCount
294 Возвращает *Connections[ConnectionIndex].Data[Mode]
```

<a id="sym-987358"></a>

## TraceServices::FNetProfilerProvider::ReadNames

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 297 · function

```
void TraceServices::FNetProfilerProvider::ReadNames(TFunctionRef<void (const FNetProfilerName *,uint64)> Callback) const
```

AST · строки 297–302

```
299 Вызывает Session.ReadAccessCheck()
301 Вызывает Callback(Names.GetData(), Names.Num())
```

<a id="sym-987359"></a>

## TraceServices::FNetProfilerProvider::ReadName

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 304 · function

```
void TraceServices::FNetProfilerProvider::ReadName(uint32 NameIndex,TFunctionRef<void (const FNetProfilerName &)> Callback) const
```

AST · строки 304–310

```
306 Вызывает Session.ReadAccessCheck()
307 Вызывает check(NameIndex < (uint32)Names.Num())
309 Вызывает Callback(*GetNetProfilerName(NameIndex))
```

<a id="sym-987360"></a>

## TraceServices::FNetProfilerProvider::ReadEventTypes

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 312 · function

```
void TraceServices::FNetProfilerProvider::ReadEventTypes(TFunctionRef<void (const FNetProfilerEventType *,uint64)> Callback) const
```

AST · строки 312–317

```
314 Вызывает Session.ReadAccessCheck()
316 Вызывает Callback(EventTypes.GetData(), EventTypes.Num())
```

<a id="sym-987361"></a>

## TraceServices::FNetProfilerProvider::ReadEventType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 319 · function

```
void TraceServices::FNetProfilerProvider::ReadEventType(uint32 EventTypeIndex,TFunctionRef<void (const FNetProfilerEventType &)> Callback) const
```

AST · строки 319–325

```
321 Вызывает Session.ReadAccessCheck()
322 Вызывает check(EventTypeIndex < (uint32)EventTypes.Num())
324 Вызывает Callback(*GetNetProfilerEventType(EventTypeIndex))
```

<a id="sym-987362"></a>

## TraceServices::FNetProfilerProvider::ReadNetStatsCounterTypes

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 327 · function

```
void TraceServices::FNetProfilerProvider::ReadNetStatsCounterTypes(TFunctionRef<void (const FNetProfilerStatsCounterType *,uint64)> Callback) const
```

AST · строки 327–332

```
329 Вызывает Session.ReadAccessCheck()
331 Вызывает Callback(StatsCounterTypes.GetData(), StatsCounterTypes.Num())
```

<a id="sym-987363"></a>

## TraceServices::FNetProfilerProvider::ReadNetStatsCounterType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 334 · function

```
void TraceServices::FNetProfilerProvider::ReadNetStatsCounterType(uint32 TypeIndex,TFunctionRef<void (const FNetProfilerStatsCounterType &)> Callback) const
```

AST · строки 334–340

```
336 Вызывает Session.ReadAccessCheck()
337 Вызывает check(TypeIndex < (uint32)StatsCounterTypes.Num())
339 Вызывает Callback(*GetNetProfilerStatsCounterType(TypeIndex))
```

<a id="sym-987364"></a>

## TraceServices::FNetProfilerProvider::ReadGameInstances

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 342 · function

```
void TraceServices::FNetProfilerProvider::ReadGameInstances(TFunctionRef<void (const FNetProfilerGameInstance &)> Callback) const
```

AST · строки 342–350

```
344 Вызывает Session.ReadAccessCheck()
346 Перебор — for (const FNetProfilerGameInstanceInternal& Instance : GameInstances)
348   Вызывает Callback(Instance.Instance)
```

<a id="sym-987365"></a>

## TraceServices::FNetProfilerProvider::GetConnectionCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 352 · function

```
uint32 TraceServices::FNetProfilerProvider::GetConnectionCount(uint32 GameInstanceIndex) const
```

AST · строки 352–361

```
354 Вызывает Session.ReadAccessCheck()
356 Вызывает check(GameInstanceIndex < (uint32)GameInstances.Num())
358 Объявляет — const FNetProfilerGameInstanceInternal& GameInstance = GameInstances[GameInstanceIndex];
360 Возвращает GameInstance.Connections.Num()
```

<a id="sym-987366"></a>

## TraceServices::FNetProfilerProvider::ReadConnections

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 363 · function

```
void TraceServices::FNetProfilerProvider::ReadConnections(uint32 GameInstanceIndex,TFunctionRef<void (const FNetProfilerConnection &)> Callback) const
```

AST · строки 363–375

```
365 Вызывает Session.ReadAccessCheck()
367 Вызывает check(GameInstanceIndex < (uint32)GameInstances.Num())
369 Объявляет — const FNetProfilerGameInstanceInternal& GameInstance = GameInstances[GameInstanceIndex];
371 Перебор — for (uint32 ConnectionIndex : MakeArrayView(GameInstance.Connections.GetData(), GameInstance.Connections.Num()))
373   Вызывает Callback(Connections[ConnectionIndex].Connection)
```

<a id="sym-987367"></a>

## TraceServices::FNetProfilerProvider::ReadConnection

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 377 · function

```
void TraceServices::FNetProfilerProvider::ReadConnection(uint32 ConnectionIndex,TFunctionRef<void (const FNetProfilerConnection &)> Callback) const
```

AST · строки 377–384

```
379 Вызывает Session.ReadAccessCheck()
381 Вызывает check(ConnectionIndex < Connections.Num())
383 Вызывает Callback(Connections[ConnectionIndex].Connection)
```

<a id="sym-987368"></a>

## TraceServices::FNetProfilerProvider::GetObjectCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 386 · function

```
uint32 TraceServices::FNetProfilerProvider::GetObjectCount(uint32 GameInstanceIndex) const
```

AST · строки 386–395

```
388 Вызывает Session.ReadAccessCheck()
390 Вызывает check(GameInstanceIndex < (uint32)GameInstances.Num())
392 Объявляет — const FNetProfilerGameInstanceInternal& GameInstance = GameInstances[GameInstanceIndex];
394 Возвращает static_cast<uint32>(GameInstance.Objects->Num())
```

<a id="sym-987369"></a>

## TraceServices::FNetProfilerProvider::ReadObjects

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 397 · function

```
void TraceServices::FNetProfilerProvider::ReadObjects(uint32 GameInstanceIndex,TFunctionRef<void (const FNetProfilerObjectInstance &)> Callback) const
```

AST · строки 397–411

```
399 Вызывает Session.ReadAccessCheck()
401 Вызывает check(GameInstanceIndex < (uint32)GameInstances.Num())
403 Объявляет — const FNetProfilerGameInstanceInternal& GameInstance = GameInstances[GameInstanceIndex];
404 Объявляет — const auto& Objects = *GameInstance.Objects;
406 Объявляет — const uint32 ObjectsEndIt = static_cast<uint32>(GameInstance.Objects->Num());
407 Цикл — for (uint32 ObjectsIt = 0; ObjectsIt < ObjectsEndIt; ++ObjectsIt)
409   Вызывает Callback(Objects[ObjectsIt])
```

<a id="sym-987370"></a>

## TraceServices::FNetProfilerProvider::ReadObject

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 413 · function

```
void TraceServices::FNetProfilerProvider::ReadObject(uint32 GameInstanceIndex,uint32 ObjectIndex,TFunctionRef<void (const FNetProfilerObjectInstance &)> Callback) const
```

AST · строки 413–424

```
415 Вызывает Session.ReadAccessCheck()
417 Вызывает check(GameInstanceIndex < (uint32)GameInstances.Num())
419 Объявляет — const FNetProfilerGameInstanceInternal& GameInstance = GameInstances[GameInstanceIndex];
421 Вызывает check(ObjectIndex < GameInstance.Objects->Num())
423 Вызывает Callback((*GameInstance.Objects)[ObjectIndex])
```

<a id="sym-987371"></a>

## TraceServices::FNetProfilerProvider::GetObjectsChangeCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 426 · function

```
uint32 TraceServices::FNetProfilerProvider::GetObjectsChangeCount(uint32 GameInstanceIndex) const
```

AST · строки 426–435

```
428 Вызывает Session.ReadAccessCheck()
430 Вызывает check(GameInstanceIndex < (uint32)GameInstances.Num())
432 Объявляет — const FNetProfilerGameInstanceInternal& GameInstance = GameInstances[GameInstanceIndex];
434 Возвращает GameInstance.ObjectsChangeCount
```

<a id="sym-987372"></a>

## TraceServices::FNetProfilerProvider::FindPacketIndexFromPacketSequence

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 437 · function

```
int32 TraceServices::FNetProfilerProvider::FindPacketIndexFromPacketSequence(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 SequenceNumber) const
```

AST · строки 437–471

```
439 Вызывает Session.ReadAccessCheck()
441 Вызывает check(ConnectionIndex < Connections.Num())
443 Объявляет — const auto& Packets = Connections[ConnectionIndex].Data[Mode]->Packets;
444 Объявляет — const int32 PacketCount = (int32)Packets.Num();
446 Если (PacketCount == 0)
448   Возвращает -1
451 Если (SequenceNumber < Packets[0].SequenceNumber)
453   Возвращает -1
456 Если (SequenceNumber > Packets[PacketCount - 1].SequenceNumber)
458   Возвращает -1
462 Цикл — for (int32 PacketIt = 0, PacketEndIt = PacketCount - 1; PacketIt <= PacketEndIt; ++PacketIt)
464   Если (Packets[PacketIt].SequenceNumber == SequenceNumber)
466     Возвращает PacketIt
470 Возвращает -1
```

<a id="sym-987373"></a>

## TraceServices::FNetProfilerProvider::GetPacketCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 473 · function

```
uint32 TraceServices::FNetProfilerProvider::GetPacketCount(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode) const
```

AST · строки 473–482

```
475 Вызывает Session.ReadAccessCheck()
477 Вызывает check(ConnectionIndex < Connections.Num())
479 Объявляет — const auto& Packets = Connections[ConnectionIndex].Data[Mode]->Packets;
481 Возвращает static_cast<uint32>(Packets.Num())
```

<a id="sym-987374"></a>

## TraceServices::FNetProfilerProvider::EnumeratePackets

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 484 · function

```
void TraceServices::FNetProfilerProvider::EnumeratePackets(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndexIntervalStart,uint32 PacketIndexIntervalEnd,TFunctionRef<void (const FNetProfilerPacket &)> Callback) const
```

AST · строки 484–504

```
486 Вызывает Session.ReadAccessCheck()
488 Вызывает check(ConnectionIndex < Connections.Num())
490 Объявляет — const auto& Packets = Connections[ConnectionIndex].Data[Mode]->Packets;
492 Объявляет — const uint32 PacketCount = static_cast<uint32>(Packets.Num());
495 Если (PacketCount == 0 || PacketIndexIntervalStart > PacketIndexIntervalEnd)
497   Завершает вызов без значения
500 Цикл — for (uint32 PacketIt = PacketIndexIntervalStart, PacketEndIt = FMath::Min(PacketIndexIntervalEnd, PacketCount - 1u); PacketIt <= PacketEndIt; ++PacketIt)
502   Вызывает Callback(Packets[PacketIt])
```

<a id="sym-987375"></a>

## TraceServices::FNetProfilerProvider::EnumeratePacketContentEventsByIndex

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 507 · function

```
void TraceServices::FNetProfilerProvider::EnumeratePacketContentEventsByIndex(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 StartEventIndex,uint32 EndEventIndex,TFunctionRef<void (const FNetProfilerContentEvent &)> Callback) const
```

AST · строки 507–527

```
509 Вызывает Session.ReadAccessCheck()
511 Вызывает check(ConnectionIndex < Connections.Num())
513 Объявляет — const auto& ContentEvents = Connections[ConnectionIndex].Data[Mode]->ContentEvents;
515 Объявляет — const uint32 EventCount = static_cast<uint32>(ContentEvents.Num());
518 Если (EventCount == 0 || StartEventIndex > EndEventIndex)
520   Завершает вызов без значения
523 Цикл — for (uint32 EventIt = StartEventIndex, EventEndIt = FMath::Min(EndEventIndex, EventCount - 1u); EventIt <= EventEndIt; ++EventIt)
525   Вызывает Callback(ContentEvents[EventIt])
```

<a id="sym-987376"></a>

## TraceServices::FNetProfilerProvider::EnumeratePacketContentEventsByPosition

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 529 · function

```
void TraceServices::FNetProfilerProvider::EnumeratePacketContentEventsByPosition(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndex,uint32 StartPos,uint32 EndPos,TFunctionRef<void (const FNetProfilerContentEvent &)> Callback) const
```

AST · строки 529–565

```
531 Вызывает Session.ReadAccessCheck()
533 Вызывает check(ConnectionIndex < Connections.Num())
535 Объявляет — const FNetProfilerConnectionData& ConnectionData = * Connections[ConnectionIndex].Data[Mode];
537 Объявляет — const FNetProfilerPacket& Packet = ConnectionData.Packets[PacketIndex];
538 Если (Packet.EventCount == 0u)
540   Завершает вызов без значения
543 Объявляет — const uint32 StartEventIndex = Packet.StartEventIndex;
544 Объявляет — const uint32 EndEventIndex = StartEventIndex + Packet.EventCount - 1u;
546 Объявляет — const auto& ContentEvents = ConnectionData.ContentEvents;
551 Объявляет — uint32 EventIt = StartEventIndex;
553 Цикл с условием — while (EventIt <= EndEventIndex && ContentEvents[EventIt].EndPos <= StartPos)
555   Операция — ++EventIt
559 Цикл с условием — while (EventIt <= EndEventIndex && ContentEvents[EventIt].StartPos < EndPos)
561   Вызывает Callback(ContentEvents[EventIt])
562   Записывает в EndPos значение FMath::Max(EndPos, (uint32)ContentEvents[EventIt].EndPos)
563   Операция — ++EventIt
```

<a id="sym-987377"></a>

## TraceServices::FNetProfilerProvider::GetPacketChangeCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 567 · function

```
uint32 TraceServices::FNetProfilerProvider::GetPacketChangeCount(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode) const
```

AST · строки 567–573

```
569 Вызывает Session.ReadAccessCheck()
570 Вызывает check(ConnectionIndex < Connections.Num())
572 Возвращает Connections[ConnectionIndex].Data[Mode]->PacketChangeCount
```

<a id="sym-987378"></a>

## TraceServices::FNetProfilerProvider::GetPacketContentEventChangeCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 575 · function

```
uint32 TraceServices::FNetProfilerProvider::GetPacketContentEventChangeCount(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode) const
```

AST · строки 575–581

```
577 Вызывает Session.ReadAccessCheck()
578 Вызывает check(ConnectionIndex < Connections.Num())
580 Возвращает Connections[ConnectionIndex].Data[Mode]->ContentEventChangeCount
```

<a id="sym-987379"></a>

## TraceServices::FNetProfilerProvider::CreateAggregation

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 583 · function

```
ITable<FNetProfilerAggregatedStats> * TraceServices::FNetProfilerProvider::CreateAggregation(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndexIntervalStart,uint32 PacketIndexIntervalEnd,uint32 StartPosition,uint32 EndPosition) const
```

AST · строки 583–738

```
585 Вызывает Session.ReadAccessCheck()
587 Если (!ensure(ConnectionIndex < Connections.Num()))
589   Возвращает nullptr
593 Если (!ensure(PacketIndexIntervalStart <= PacketIndexIntervalEnd))
595   Возвращает nullptr
598 Объявляет — const auto& Packets = Connections[ConnectionIndex].Data[Mode]->Packets;
599 Объявляет — const uint32 PacketCount = static_cast<uint32>(Packets.Num());
601 Если (!ensure(PacketCount > 0))
603   Возвращает nullptr
606 Операция — struct FStackEntry { uint32 EventTypeIndex = 0U; uint32 StartPos = 0U; uint32 EndPos = 0U; uint32 ExclusiveAccumulator = 0U; }
614 Операция — struct FStatsHelper { TMap<uint32, FNetProfilerAggregatedStats> AggregatedStats; uint64 StackSize; TArray<FStackEntry> Stack; }
621 Объявляет — FStatsHelper Helper;
622 Вызывает Helper.AggregatedStats.Reserve(EventTypes.Num())
623 Записывает в Helper.StackSize значение 0
624 Вызывает Helper.Stack.SetNum(256)
626 Объявляет — auto GetStatsFunction = [&Helper, this](const FNetProfilerContentEvent& ContentEvent) { FNetProfilerAggregatedStats* StatsEntry = Helper.AggregatedStats.Find(ContentEvent.EventTypeIndex); if (!StatsEntry) { StatsEntry = &Helper.AggregatedStats.Add(ContentEvent.EventTypeIndex); StatsEntry->EventTypeIndex = ContentEvent.EventTypeIndex; } // Fill in basics. const uint32 InclusiveSize = static_cast<uint32>(ContentEvent.EndPos - ContentEvent.StartPos); ++StatsEntry->InstanceCount; StatsEntry->TotalInclusive += InclusiveSize; StatsEntry->MaxInclusive = FMath::Max(InclusiveSize, StatsEntry->MaxInclusive); // Pops events from the stack. Keeps only the parent hierarchy of the current event. while (Helper.StackSize > ContentEvent.Level) { --Helper.StackSize; FStackEntry& StackEntry = Helper.Stack[static_cast<uint32>(Helper.StackSize)]; // Finalize exclusive for each poped event (all its children were already processed). FNetProfilerAggregatedStats& Stats = Helper.AggregatedStats.FindChecked(StackEntry.EventTypeIndex); const uint32 ExclusiveSize = (StackEntry.EndPos - StackEntry.StartPos) - StackEntry.ExclusiveAccumulator; Stats.TotalExclusive += ExclusiveSize; Stats.MaxExclusive = FMath::Max(Stats.MaxExclusive, ExclusiveSize); } // Pushes the new event on the stack. ensure(ContentEvent.Level == Helper.StackSize); Helper.StackSize = ContentEvent.Level + 1; // push FStackEntry& CurrentEventLevelStackEntry = Helper.Stack[ContentEvent.Level]; // We track what we have visited to be able to update exclusive bits for our parent. // We accumulate during the first pass and finalize the values during the second. CurrentEventLevelStackEntry.EventTypeIndex = ContentEvent.EventTypeIndex; CurrentEventLevelStackEntry.StartPos = ContentEvent.StartPos; CurrentEventLevelStackEntry.EndPos = ContentEvent.EndPos; CurrentEventLevelStackEntry.ExclusiveAccumulator = 0U; if (ContentEvent.Level > 0U) { // Update parent event with the contribution from current event. FStackEntry& ParentStackEntry = Helper.Stack[static_cast<uint32>(ContentEvent.Level) - 1]; ParentStackEntry.ExclusiveAccumulator += InclusiveSize; } };
675 Если (PacketIndexIntervalStart == PacketIndexIntervalEnd)
677   Вызывает EnumeratePacketContentEventsByPosition(ConnectionIndex, Mode, PacketIndexIntervalStart, StartPosition, EndPosition, GetStatsFunction)
680   Цикл с условием — while (Helper.StackSize > 0)
682     Операция — --Helper.StackSize
683     Объявляет — FStackEntry& StackEntry = Helper.Stack[static_cast<uint32>(Helper.StackSize)];
686     Объявляет — FNetProfilerAggregatedStats& Stats = Helper.AggregatedStats.FindChecked(StackEntry.EventTypeIndex);
687     Объявляет — const uint32 ExclusiveSize = (StackEntry.EndPos - StackEntry.StartPos) - StackEntry.ExclusiveAccumulator;
688     Обновляет Stats.TotalExclusive операцией += с ExclusiveSize
689     Записывает в Stats.MaxExclusive значение FMath::Max(Stats.MaxExclusive, ExclusiveSize)
692 Иначе
695   Цикл — for (uint32 PacketIt = PacketIndexIntervalStart, PacketEndIt = FMath::Min(PacketIndexIntervalEnd, PacketCount - 1u); PacketIt <= PacketEndIt; ++PacketIt)
697     Объявляет — const auto& ContentEvents = Connections[ConnectionIndex].Data[Mode]->ContentEvents;
698     Объявляет — const uint32 EventCount = static_cast<uint32>(ContentEvents.Num());
700     Объявляет — const FNetProfilerPacket& Packet = Packets[PacketIt];
701     Если (Packet.EventCount > 0U)
703       Вызывает ensure(Helper.StackSize == 0)
705       Объявляет — const uint32 StartEventIndex = Packet.StartEventIndex;
706       Цикл — for (uint32 It = 0U; It < Packet.EventCount; ++It)
708         Вызывает GetStatsFunction(ContentEvents[StartEventIndex + It])
712       Цикл с условием — while (Helper.StackSize > 0)
714         Операция — --Helper.StackSize
715         Объявляет — FStackEntry& StackEntry = Helper.Stack[static_cast<uint32>(Helper.StackSize)];
718         Объявляет — FNetProfilerAggregatedStats& Stats = Helper.AggregatedStats.FindChecked(StackEntry.EventTypeIndex);
719         Объявляет — const uint32 ExclusiveSize = (StackEntry.EndPos - StackEntry.StartPos) - StackEntry.ExclusiveAccumulator;
720         Обновляет Stats.TotalExclusive операцией += с ExclusiveSize
721         Записывает в Stats.MaxExclusive значение FMath::Max(Stats.MaxExclusive, ExclusiveSize)
728 Объявляет — TTable<FNetProfilerAggregatedStats>* Table = new TTable<FNetProfilerAggregatedStats>(AggregatedStatsTableLayout);
729 Перебор — for (const auto& KV : Helper.AggregatedStats)
731   Объявляет — FNetProfilerAggregatedStats& Row = Table->AddRow();
732   Записывает в Row значение KV.Value
735   Записывает в Row.AverageInclusive значение (uint64)((double)KV.Value.TotalInclusive / KV.Value.InstanceCount)
737 Возвращает Table
```

<a id="sym-987380"></a>

## TraceServices::FNetProfilerProvider::CreateAggregation::__anon6a3e2bcc0102

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 627 · function

```
TraceServices::FNetProfilerProvider::CreateAggregation::__anon6a3e2bcc0102(const FNetProfilerContentEvent& ContentEvent)
```

Лямбда AST · строки 627–672

```
626 Захват лямбды — [&Helper, this]
628 Объявляет — FNetProfilerAggregatedStats* StatsEntry = Helper.AggregatedStats.Find(ContentEvent.EventTypeIndex);
629 Если (!StatsEntry)
631   Записывает в StatsEntry значение &Helper.AggregatedStats.Add(ContentEvent.EventTypeIndex)
632   Записывает в StatsEntry->EventTypeIndex значение ContentEvent.EventTypeIndex
636 Объявляет — const uint32 InclusiveSize = static_cast<uint32>(ContentEvent.EndPos - ContentEvent.StartPos);
637 Операция — ++StatsEntry->InstanceCount
638 Обновляет StatsEntry->TotalInclusive операцией += с InclusiveSize
639 Записывает в StatsEntry->MaxInclusive значение FMath::Max(InclusiveSize, StatsEntry->MaxInclusive)
642 Цикл с условием — while (Helper.StackSize > ContentEvent.Level)
644   Операция — --Helper.StackSize
645   Объявляет — FStackEntry& StackEntry = Helper.Stack[static_cast<uint32>(Helper.StackSize)];
648   Объявляет — FNetProfilerAggregatedStats& Stats = Helper.AggregatedStats.FindChecked(StackEntry.EventTypeIndex);
649   Объявляет — const uint32 ExclusiveSize = (StackEntry.EndPos - StackEntry.StartPos) - StackEntry.ExclusiveAccumulator;
650   Обновляет Stats.TotalExclusive операцией += с ExclusiveSize
651   Записывает в Stats.MaxExclusive значение FMath::Max(Stats.MaxExclusive, ExclusiveSize)
655 Вызывает ensure(ContentEvent.Level == Helper.StackSize)
656 Записывает в Helper.StackSize значение ContentEvent.Level + 1
657 Объявляет — FStackEntry& CurrentEventLevelStackEntry = Helper.Stack[ContentEvent.Level];
661 Записывает в CurrentEventLevelStackEntry.EventTypeIndex значение ContentEvent.EventTypeIndex
662 Записывает в CurrentEventLevelStackEntry.StartPos значение ContentEvent.StartPos
663 Записывает в CurrentEventLevelStackEntry.EndPos значение ContentEvent.EndPos
664 Записывает в CurrentEventLevelStackEntry.ExclusiveAccumulator значение 0U
666 Если (ContentEvent.Level > 0U)
669   Объявляет — FStackEntry& ParentStackEntry = Helper.Stack[static_cast<uint32>(ContentEvent.Level) - 1];
670   Обновляет ParentStackEntry.ExclusiveAccumulator операцией += с InclusiveSize
```

<a id="sym-987381"></a>

## TraceServices::FNetProfilerProvider::CreateStatsCountersAggregation

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 740 · function

```
ITable<FNetProfilerAggregatedStatsCounterStats> * TraceServices::FNetProfilerProvider::CreateStatsCountersAggregation(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndexIntervalStart,uint32 PacketIndexIntervalEnd) const
```

AST · строки 740–822

```
742 Вызывает Session.ReadAccessCheck()
744 Если (!ensure(ConnectionIndex < Connections.Num()))
746   Возвращает nullptr
750 Если (!ensure(PacketIndexIntervalStart <= PacketIndexIntervalEnd))
752   Возвращает nullptr
755 Объявляет — const FNetProfilerConnectionData* ConnectionData = Connections[ConnectionIndex].Data[Mode];
756 Объявляет — const auto& Packets = ConnectionData->Packets;
758 Объявляет — const uint32 PacketCount = static_cast<uint32>(Packets.Num());
760 Если (!ensure(PacketCount > 0))
762   Возвращает nullptr
765 Объявляет — TMap<uint32, FNetProfilerAggregatedStatsCounterStats> AggregatedStatsMap;
766 Вызывает AggregatedStatsMap.Reserve(StatsCounterTypes.Num())
768 Объявляет — auto AccumulateStatsFunction = [&AggregatedStatsMap, this](const FNetProfilerStats& StatsCounter) { FNetProfilerAggregatedStatsCounterStats* StatsEntry = AggregatedStatsMap.Find(StatsCounter.StatsCounterTypeIndex); if (!StatsEntry) { StatsEntry = &AggregatedStatsMap.Add(StatsCounter.StatsCounterTypeIndex); StatsEntry->StatsCounterTypeIndex = StatsCounter.StatsCounterTypeIndex; } const uint32 StatsValue = StatsCounter.StatsValue; StatsEntry->Sum += StatsValue; StatsEntry->Max = FMath::Max(StatsValue, StatsEntry->Max); ++StatsEntry->Count; };
782 Объявляет — const FNetProfilerGameInstanceInternal& GameInstance = GameInstances[Connections[ConnectionIndex].Connection.GameInstanceIndex];
783 Объявляет — const auto& PacketStatsCounters = ConnectionData->PacketStats;
784 Объявляет — const auto& FrameStatsCounters = *GameInstance.FrameStats;
785 Объявляет — const auto& Frames = *GameInstance.Frames;
788 Цикл — for (uint32 PacketIt = PacketIndexIntervalStart, PacketEndIt = FMath::Min(PacketIndexIntervalEnd, PacketCount - 1u); PacketIt <= PacketEndIt; ++PacketIt)
790   Объявляет — const FNetProfilerPacket& Packet = Packets[PacketIt];
791   Объявляет — const uint32 StatsCounterCount = static_cast<uint32>(PacketStatsCounters.Num());
794   Цикл — for (uint32 StatsCounterIt = 0; StatsCounterIt < Packet.StatsCount; ++StatsCounterIt)
796     Вызывает AccumulateStatsFunction(PacketStatsCounters[Packet.StartStatsIndex + StatsCounterIt])
800   Объявляет — const uint32 NetProfilerFrameIndex = Packet.NetProfilerFrameIndex;
801   Если (NetProfilerFrameIndex < Frames.Num())
803     Объявляет — const FNetProfilerFrame& Frame = Frames[Packet.NetProfilerFrameIndex];
804     Цикл — for (uint32 StatsCounterIt = 0; StatsCounterIt < Frame.StatsCount; ++StatsCounterIt)
806       Вызывает AccumulateStatsFunction(FrameStatsCounters[Frame.StartStatsIndex + StatsCounterIt])
812 Объявляет — TTable<FNetProfilerAggregatedStatsCounterStats>* Table = new TTable<FNetProfilerAggregatedStatsCounterStats>(AggregatedStatsCounterStatsTableLayout);
813 Перебор — for (const auto& KV : AggregatedStatsMap)
815   Объявляет — FNetProfilerAggregatedStatsCounterStats& Row = Table->AddRow();
816   Записывает в Row значение KV.Value
819   Записывает в Row.Average значение (uint64)((double)KV.Value.Sum / KV.Value.Count)
821 Возвращает Table
```

<a id="sym-987382"></a>

## TraceServices::FNetProfilerProvider::CreateStatsCountersAggregation::__anon6a3e2bcc0202

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 769 · function

```
TraceServices::FNetProfilerProvider::CreateStatsCountersAggregation::__anon6a3e2bcc0202(const FNetProfilerStats& StatsCounter)
```

Лямбда AST · строки 769–780

```
768 Захват лямбды — [&AggregatedStatsMap, this]
770 Объявляет — FNetProfilerAggregatedStatsCounterStats* StatsEntry = AggregatedStatsMap.Find(StatsCounter.StatsCounterTypeIndex);
771 Если (!StatsEntry)
773   Записывает в StatsEntry значение &AggregatedStatsMap.Add(StatsCounter.StatsCounterTypeIndex)
774   Записывает в StatsEntry->StatsCounterTypeIndex значение StatsCounter.StatsCounterTypeIndex
776 Объявляет — const uint32 StatsValue = StatsCounter.StatsValue;
777 Обновляет StatsEntry->Sum операцией += с StatsValue
778 Записывает в StatsEntry->Max значение FMath::Max(StatsValue, StatsEntry->Max)
779 Операция — ++StatsEntry->Count
```

<a id="sym-987383"></a>

## TraceServices::GetNetProfilerProviderName

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 824 · function

```
FName TraceServices::GetNetProfilerProviderName()
```

AST · строки 824–828

```
826 Объявляет — static const FName Name("NetProfilerProvider");
827 Возвращает Name
```

<a id="sym-987384"></a>

## TraceServices::ReadNetProfilerProvider

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.cpp, строка 830 · function

```
const INetProfilerProvider * TraceServices::ReadNetProfilerProvider(const IAnalysisSession & Session)
```

AST · строки 830–833

```
832 Возвращает Session.ReadProvider<INetProfilerProvider>(GetNetProfilerProviderName())
```

<a id="sym-987385"></a>

## TraceServices::FNetProfilerConnectionData::FNetProfilerConnectionData

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 31 · function

```
TraceServices::FNetProfilerConnectionData::FNetProfilerConnectionData(ILinearAllocator & Allocator)
```

AST · строки 31–38

```
32 Инициализирует — : Packets(Allocator, 1024) , PacketStats(Allocator, 4096) , ContentEvents(Allocator, 8192) , PacketChangeCount(0u) , PacketStatsChangeCount(0u) , ContentEventChangeCount(0u)
38 Пустое тело функции.
```

<a id="sym-987386"></a>

## TraceServices::FNetProfilerProvider::FNetProfilerProvider

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 60 · prototype

```
TraceServices::FNetProfilerProvider::FNetProfilerProvider(IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0988.md#sym-987339)

<a id="sym-987387"></a>

## TraceServices::FNetProfilerProvider::~FNetProfilerProvider

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 61 · prototype

```
TraceServices::FNetProfilerProvider::~FNetProfilerProvider()
```

[Разбор связанной реализации](symbols-0988.md#sym-987340)

<a id="sym-987388"></a>

## TraceServices::FNetProfilerProvider::SetNetTraceVersion

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 63 · prototype

```
void TraceServices::FNetProfilerProvider::SetNetTraceVersion(uint32 NetTraceVersion)
```

[Разбор связанной реализации](symbols-0988.md#sym-987341)

<a id="sym-987389"></a>

## TraceServices::FNetProfilerProvider::AddNetProfilerName

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 65 · prototype

```
FNetProfilerNameIndexType TraceServices::FNetProfilerProvider::AddNetProfilerName(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0988.md#sym-987343)

<a id="sym-987390"></a>

## TraceServices::FNetProfilerProvider::AddNetProfilerEventType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 67 · prototype

```
uint32 TraceServices::FNetProfilerProvider::AddNetProfilerEventType(uint32 NameIndex,uint32 Level)
```

Реализация для этой записи пока не установлена.

<a id="sym-987391"></a>

## TraceServices::FNetProfilerProvider::AddNetProfilerStatsCounterType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 69 · prototype

```
uint32 TraceServices::FNetProfilerProvider::AddNetProfilerStatsCounterType(uint32 NameIndex,ENetProfilerStatsCounterType Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-987392"></a>

## TraceServices::FNetProfilerProvider::CreateGameInstance

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 71 · prototype

```
FNetProfilerGameInstanceInternal & TraceServices::FNetProfilerProvider::CreateGameInstance()
```

[Разбор связанной реализации](symbols-0988.md#sym-987349)

<a id="sym-987393"></a>

## TraceServices::FNetProfilerProvider::EditGameInstance

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 72 · prototype

```
FNetProfilerGameInstanceInternal * TraceServices::FNetProfilerProvider::EditGameInstance(uint32 GameInstanceIndex)
```

[Разбор связанной реализации](symbols-0988.md#sym-987350)

<a id="sym-987394"></a>

## TraceServices::FNetProfilerProvider::MarkGameInstancesDirty

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 73 · prototype

```
void TraceServices::FNetProfilerProvider::MarkGameInstancesDirty()
```

[Разбор связанной реализации](symbols-0988.md#sym-987351)

<a id="sym-987395"></a>

## TraceServices::FNetProfilerProvider::CreateConnection

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 75 · prototype

```
FNetProfilerConnectionInternal & TraceServices::FNetProfilerProvider::CreateConnection(uint32 GameInstanceIndex)
```

[Разбор связанной реализации](symbols-0988.md#sym-987352)

<a id="sym-987396"></a>

## TraceServices::FNetProfilerProvider::EditConnection

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 76 · prototype

```
FNetProfilerConnectionInternal * TraceServices::FNetProfilerProvider::EditConnection(uint32 ConnectionIndex)
```

[Разбор связанной реализации](symbols-0988.md#sym-987355)

<a id="sym-987397"></a>

## TraceServices::FNetProfilerProvider::EditConnectionData

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 77 · prototype

```
FNetProfilerConnectionData & TraceServices::FNetProfilerProvider::EditConnectionData(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode)
```

[Разбор связанной реализации](symbols-0988.md#sym-987357)

<a id="sym-987398"></a>

## TraceServices::FNetProfilerProvider::EditPacketDeliveryStatus

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 79 · prototype

```
void TraceServices::FNetProfilerProvider::EditPacketDeliveryStatus(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 SequenceNumber,ENetProfilerDeliveryStatus DeliveryStatus)
```

[Разбор связанной реализации](symbols-0988.md#sym-987356)

<a id="sym-987399"></a>

## TraceServices::FNetProfilerProvider::CreateObject

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 81 · prototype

```
FNetProfilerObjectInstance & TraceServices::FNetProfilerProvider::CreateObject(uint32 GameInstanceIndex)
```

[Разбор связанной реализации](symbols-0988.md#sym-987353)

<a id="sym-987400"></a>

## TraceServices::FNetProfilerProvider::EditObject

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 82 · prototype

```
FNetProfilerObjectInstance * TraceServices::FNetProfilerProvider::EditObject(uint32 GameInstanceIndex,uint32 ObjectIndex)
```

[Разбор связанной реализации](symbols-0988.md#sym-987354)

<a id="sym-987401"></a>

## TraceServices::FNetProfilerProvider::GetNetTraceVersion

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 86 · prototype

```
uint32 TraceServices::FNetProfilerProvider::GetNetTraceVersion() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987342)

<a id="sym-987402"></a>

## TraceServices::FNetProfilerProvider::GetNameCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 89 · function

```
uint32 TraceServices::FNetProfilerProvider::GetNameCount() const
```

Возвращает результат Names.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает Names.Num()
```

<a id="sym-987403"></a>

## TraceServices::FNetProfilerProvider::ReadNames

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 90 · prototype

```
void TraceServices::FNetProfilerProvider::ReadNames(TFunctionRef<void (const FNetProfilerName *,uint64)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987358)

<a id="sym-987404"></a>

## TraceServices::FNetProfilerProvider::ReadName

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 91 · prototype

```
void TraceServices::FNetProfilerProvider::ReadName(uint32 NameIndex,TFunctionRef<void (const FNetProfilerName &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987359)

<a id="sym-987405"></a>

## TraceServices::FNetProfilerProvider::GetEventTypesCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 94 · function

```
uint32 TraceServices::FNetProfilerProvider::GetEventTypesCount() const
```

Возвращает результат EventTypes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает EventTypes.Num()
```

<a id="sym-987406"></a>

## TraceServices::FNetProfilerProvider::ReadEventTypes

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 95 · prototype

```
void TraceServices::FNetProfilerProvider::ReadEventTypes(TFunctionRef<void (const FNetProfilerEventType *,uint64)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987360)

<a id="sym-987407"></a>

## TraceServices::FNetProfilerProvider::ReadEventType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 96 · prototype

```
void TraceServices::FNetProfilerProvider::ReadEventType(uint32 EventTypeIndex,TFunctionRef<void (const FNetProfilerEventType &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987361)

<a id="sym-987408"></a>

## TraceServices::FNetProfilerProvider::GetGameInstanceCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 99 · function

```
uint32 TraceServices::FNetProfilerProvider::GetGameInstanceCount() const
```

Возвращает результат GameInstances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает GameInstances.Num()
```

<a id="sym-987409"></a>

## TraceServices::FNetProfilerProvider::ReadGameInstances

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 100 · prototype

```
void TraceServices::FNetProfilerProvider::ReadGameInstances(TFunctionRef<void (const FNetProfilerGameInstance &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987364)

<a id="sym-987410"></a>

## TraceServices::FNetProfilerProvider::GetGameInstanceChangeCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 101 · function

```
uint32 TraceServices::FNetProfilerProvider::GetGameInstanceChangeCount() const
```

AST · строки 101–101

```
101 Возвращает GameInstanceChangeCount
```

<a id="sym-987411"></a>

## TraceServices::FNetProfilerProvider::GetConnectionCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 104 · prototype

```
uint32 TraceServices::FNetProfilerProvider::GetConnectionCount(uint32 GameInstanceIndex) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987365)

Комментарий исходника

```
Access Connections
```

<a id="sym-987412"></a>

## TraceServices::FNetProfilerProvider::ReadConnections

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 105 · prototype

```
void TraceServices::FNetProfilerProvider::ReadConnections(uint32 GameInstanceIndex,TFunctionRef<void (const FNetProfilerConnection &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987366)

<a id="sym-987413"></a>

## TraceServices::FNetProfilerProvider::ReadConnection

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 106 · prototype

```
void TraceServices::FNetProfilerProvider::ReadConnection(uint32 ConnectionIndex,TFunctionRef<void (const FNetProfilerConnection &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987367)

<a id="sym-987414"></a>

## TraceServices::FNetProfilerProvider::GetConnectionChangeCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 107 · function

```
uint32 TraceServices::FNetProfilerProvider::GetConnectionChangeCount() const
```

AST · строки 107–107

```
107 Возвращает ConnectionChangeCount
```

<a id="sym-987415"></a>

## TraceServices::FNetProfilerProvider::GetObjectCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 110 · prototype

```
uint32 TraceServices::FNetProfilerProvider::GetObjectCount(uint32 GameInstanceIndex) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987368)

Комментарий исходника

```
Access Object Instances
```

<a id="sym-987416"></a>

## TraceServices::FNetProfilerProvider::ReadObjects

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 111 · prototype

```
void TraceServices::FNetProfilerProvider::ReadObjects(uint32 GameInstanceIndex,TFunctionRef<void (const FNetProfilerObjectInstance &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987369)

<a id="sym-987417"></a>

## TraceServices::FNetProfilerProvider::ReadObject

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 112 · prototype

```
void TraceServices::FNetProfilerProvider::ReadObject(uint32 GameInstanceIndex,uint32 ObjectIndex,TFunctionRef<void (const FNetProfilerObjectInstance &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987370)

<a id="sym-987418"></a>

## TraceServices::FNetProfilerProvider::GetObjectsChangeCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 113 · prototype

```
uint32 TraceServices::FNetProfilerProvider::GetObjectsChangeCount(uint32 GameInstanceIndex) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987371)

<a id="sym-987419"></a>

## TraceServices::FNetProfilerProvider::FindPacketIndexFromPacketSequence

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 116 · prototype

```
int32 TraceServices::FNetProfilerProvider::FindPacketIndexFromPacketSequence(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 SequenceNumber) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987372)

Комментарий исходника

```
Find Packet Index from SequenceNumber
```

<a id="sym-987420"></a>

## TraceServices::FNetProfilerProvider::GetPacketCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 119 · prototype

```
uint32 TraceServices::FNetProfilerProvider::GetPacketCount(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987373)

Комментарий исходника

```
Enumerate packets in the provided packet interval
```

<a id="sym-987421"></a>

## TraceServices::FNetProfilerProvider::EnumeratePackets

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 120 · prototype

```
void TraceServices::FNetProfilerProvider::EnumeratePackets(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndexIntervalStart,uint32 PacketIndexIntervalEnd,TFunctionRef<void (const FNetProfilerPacket &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987374)

<a id="sym-987422"></a>

## TraceServices::FNetProfilerProvider::GetPacketChangeCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 121 · prototype

```
uint32 TraceServices::FNetProfilerProvider::GetPacketChangeCount(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987377)

<a id="sym-987423"></a>

## TraceServices::FNetProfilerProvider::EnumeratePacketContentEventsByIndex

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 124 · prototype

```
void TraceServices::FNetProfilerProvider::EnumeratePacketContentEventsByIndex(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 StartEventIndex,uint32 EndEventIndex,TFunctionRef<void (const FNetProfilerContentEvent &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987375)

Комментарий исходника

```
Enumerate packet content events by range
```

<a id="sym-987424"></a>

## TraceServices::FNetProfilerProvider::EnumeratePacketContentEventsByPosition

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 125 · prototype

```
void TraceServices::FNetProfilerProvider::EnumeratePacketContentEventsByPosition(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndex,uint32 StartPos,uint32 EndPos,TFunctionRef<void (const FNetProfilerContentEvent &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987376)

<a id="sym-987425"></a>

## TraceServices::FNetProfilerProvider::GetPacketContentEventChangeCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 126 · prototype

```
uint32 TraceServices::FNetProfilerProvider::GetPacketContentEventChangeCount(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987378)

<a id="sym-987426"></a>

## TraceServices::FNetProfilerProvider::GetNetStatsCounterTypesCount

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 129 · function

```
uint32 TraceServices::FNetProfilerProvider::GetNetStatsCounterTypesCount() const
```

Возвращает результат StatsCounterTypes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает StatsCounterTypes.Num()
```

<a id="sym-987427"></a>

## TraceServices::FNetProfilerProvider::ReadNetStatsCounterTypes

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 130 · prototype

```
void TraceServices::FNetProfilerProvider::ReadNetStatsCounterTypes(TFunctionRef<void (const FNetProfilerStatsCounterType *,uint64)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987362)

<a id="sym-987428"></a>

## TraceServices::FNetProfilerProvider::ReadNetStatsCounterType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 131 · prototype

```
void TraceServices::FNetProfilerProvider::ReadNetStatsCounterType(uint32 TypeIndex,TFunctionRef<void (const FNetProfilerStatsCounterType &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987363)

<a id="sym-987429"></a>

## TraceServices::FNetProfilerProvider::CreateAggregation

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 134 · prototype

```
ITable<FNetProfilerAggregatedStats> * TraceServices::FNetProfilerProvider::CreateAggregation(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndexIntervalStart,uint32 PacketIndexIntervalEnd,uint32 StartPosition,uint32 EndPosition) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987379)

Комментарий исходника

```
Stats queries
```

<a id="sym-987430"></a>

## TraceServices::FNetProfilerProvider::CreateStatsCountersAggregation

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 135 · prototype

```
ITable<FNetProfilerAggregatedStatsCounterStats> * TraceServices::FNetProfilerProvider::CreateStatsCountersAggregation(uint32 ConnectionIndex,ENetProfilerConnectionMode Mode,uint32 PacketIndexIntervalStart,uint32 PacketIndexIntervalEnd) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987381)

<a id="sym-987431"></a>

## TraceServices::FNetProfilerProvider::InternalGetNetProfilerName

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 137 · function

```
const TCHAR * TraceServices::FNetProfilerProvider::InternalGetNetProfilerName(FNetProfilerNameIndexType NameIndex) const
```

AST · строки 137–137

```
137 Возвращает Names[NameIndex].Name
```

<a id="sym-987432"></a>

## TraceServices::FNetProfilerProvider::GetNetProfilerName

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 140 · prototype

```
const FNetProfilerName * TraceServices::FNetProfilerProvider::GetNetProfilerName(FNetProfilerNameIndexType ProfilerNameId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987344)

<a id="sym-987433"></a>

## TraceServices::FNetProfilerProvider::GetNetProfilerEventType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 141 · prototype

```
const FNetProfilerEventType * TraceServices::FNetProfilerProvider::GetNetProfilerEventType(uint32 ProfilerEventTypeId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987346)

<a id="sym-987434"></a>

## TraceServices::FNetProfilerProvider::GetNetProfilerStatsCounterType

Source/Developer/TraceServices/Private/Model/NetProfilerProvider.h, строка 142 · prototype

```
const FNetProfilerStatsCounterType * TraceServices::FNetProfilerProvider::GetNetProfilerStatsCounterType(uint32 ProfilerStatsCounterTypeId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987348)

<a id="sym-987435"></a>

## TraceServices::FObjectSnapshot::FObjectSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 27 · function

```
TraceServices::FObjectSnapshot::FObjectSnapshot()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-987436"></a>

## TraceServices::FObjectSnapshot::~FObjectSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 33 · function

```
TraceServices::FObjectSnapshot::~FObjectSnapshot()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-987437"></a>

## TraceServices::FObjectSnapshot::GetOrAddObject

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 39 · function

```
FObjectInfo & TraceServices::FObjectSnapshot::GetOrAddObject(uint32 ObjectId)
```

Границы Ctags · строки 39–47

```
41 Вызывает check(ObjectId < MaxNumObjects)
42 Если (ObjectId >= uint32(Objects.Num()))
44   Вызывает Objects.AddDefaulted(int32(ObjectId) + 1 - Objects.Num())
46 Возвращает Objects[ObjectId]
```

<a id="sym-987438"></a>

## TraceServices::FObjectSnapshot::EnumerateObjects

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 51 · function

```
void TraceServices::FObjectSnapshot::EnumerateObjects(TFunctionRef<bool (const FObjectInfo &)> Callback) const
```

AST · строки 51–65

```
53 Объявляет — const uint32 TotalObjectCount = GetObjectArrayNum();
54 Цикл — for (uint32 ObjectId = 0; ObjectId < TotalObjectCount; ++ObjectId)
56   Объявляет — const FObjectInfo& Object = Objects[ObjectId];
57   Если (Object.Id == ObjectId)
59     Если (!Callback(Object))
61       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-987439"></a>

## TraceServices::FObjectSnapshot::FindObject

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 69 · function

```
const FObjectInfo * TraceServices::FObjectSnapshot::FindObject(FStringView Name) const
```

AST · строки 69–82

```
71 Объявляет — const uint32 TotalObjectCount = GetObjectArrayNum();
72 Цикл — for (uint32 ObjectId = 0; ObjectId < TotalObjectCount; ++ObjectId)
74   Объявляет — const FObjectInfo& Object = Objects[ObjectId];
75   Если (Object.Id == ObjectId && Name.Equals(Object.Name, ESearchCase::CaseSensitive))
78     Возвращает &Object
81 Возвращает nullptr
```

<a id="sym-987440"></a>

## TraceServices::FObjectSnapshot::Validate

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 86 · function

```
void TraceServices::FObjectSnapshot::Validate()
```

AST с фрагментами · строки 86–274

```
88 Вызывает UE_LOGF(LogTraceServices, Log, "[Obj] Validating objects...")
90 Операция — struct FObjectValidationStats { const TCHAR* BaseClassName; uint32 BaseClassId; EObjectInfoFlags SingleFlag; EObjectInfoFlags ExpectedFlags; uint32 NumClasses; uint32 NumInstances; }
100 Объявляет — constexpr EObjectInfoFlags ExpectedClassFlags = EObjectInfoFlags::IsClass | EObjectInfoFlags::IsStruct | EObjectInfoFlags::IsField;
102 Фрагмент с неоднозначным синтаксисом — FObjectValidationStats ValidationStats[] = { #define DECLARE_VALIDATION_STATS(ClassName, ExpectedFlags) \ { TEXT(
105 Операция — #ClassName), InvalidObjectId, EObjectInfoFlags::Is##ClassName, ExpectedFlags, 0, 0 },
106 Вызывает DECLARE_VALIDATION_STATS(Class, ExpectedClassFlags)
107 Вызывает DECLARE_VALIDATION_STATS(Function, EObjectInfoFlags::IsFunction | EObjectInfoFlags::IsStruct | EObjectInfoFlags::IsField)
108 Вызывает DECLARE_VALIDATION_STATS(Struct, EObjectInfoFlags::IsStruct | EObjectInfoFlags::IsField)
109 Вызывает DECLARE_VALIDATION_STATS(Field, EObjectInfoFlags::IsField)
110 Вызывает DECLARE_VALIDATION_STATS(Package, EObjectInfoFlags::IsPackage)
111 Операция — #undef DECLARE_VALIDATION_STATS
```

<a id="sym-987441"></a>

## TraceServices::FObjectSnapshot::ValidateExpectedFlags

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 278 · function

```
void TraceServices::FObjectSnapshot::ValidateExpectedFlags(FObjectInfo & Obj,EObjectInfoFlags ExpectedFlags)
```

AST · строки 278–287

```
280 Если (!EnumHasAllFlags(Obj.FlagsEx, ExpectedFlags))
282   Вызывает UE_LOGF(LogTraceServices, Warning, "[Obj] Object %u \"%ls\" (class id %u, super id %d) does not have all expected flags (current: %u, expected: %u)!", Obj.Id, Obj.Name, Obj.ClassId, int32(Obj.SuperId), EnumToUnderlyingType(Obj.FlagsEx), EnumToUnderlyingType(ExpectedFlags))
```

<a id="sym-987442"></a>

## TraceServices::FObjectSnapshot::ValidateClassesRec

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 291 · function

```
uint32 TraceServices::FObjectSnapshot::ValidateClassesRec(const TArray<uint32> & Classes,uint32 ClassClassId,uint32 BaseClassId,EObjectInfoFlags ExpectedClassFlags)
```

AST · строки 291–314

```
293 Объявляет — uint32 Count = 0;
294 Перебор — for (uint32 CurrentClassId : Classes)
296   Объявляет — FObjectInfo& Obj = Objects[CurrentClassId];
297   Если (Obj.SuperId == BaseClassId)
299     Объявляет — FObjectInfo& ClassObj = Objects[Obj.ClassId];
300     Вызывает UE_LOGF(LogTraceServices, Verbose, "[Obj] Object %u (%ls) with class id %u (%ls) has super id %d, inheritance super id %d and flags %u.", Obj.Id, Obj.Name, ClassObj.Id, ClassObj.Name, int32(Obj.SuperId), int32(Obj.InheritanceSuperId), EnumToUnderlyingType(Obj.FlagsEx))
303     Если (Obj.ClassId != ClassClassId)
305       Вызывает UE_LOGF(LogTraceServices, Warning, "[Obj] Object %u (%ls) is not class! It is %u (%ls)!", Obj.Id, Obj.Name, Obj.ClassId, Objects[Obj.ClassId].Name)
309     Операция — ++Count
310     Обновляет Count операцией += с ValidateClassesRec(Classes, ClassClassId, Obj.Id, ExpectedClassFlags)
313 Возвращает Count
```

<a id="sym-987443"></a>

## TraceServices::FObjectSnapshot::SaveAs

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 318 · function

```
void TraceServices::FObjectSnapshot::SaveAs(const TCHAR * CsvFileName) const
```

AST · строки 318–349

```
320 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
321 Объявляет — IFileHandle* File = PlatformFile.OpenWrite(CsvFileName, false, false);
322 Если (File)
324   Объявляет — FUtf8StringView Header = UTF8TEXTVIEW("Id,ClassId,OuterId,Flags,StructureSize,SystemMemoryBytes,VideoMemoryBytes,TotalSystemMemoryBytes,TotalVideoMemoryBytes,Name,VersePath\n");
325   Вызывает File->Write((const uint8*)Header.GetData(), Header.NumBytes())
326   Перебор — for (const FObjectInfo& Obj : Objects)
328     Если (Obj.Id == InvalidObjectId)
330       Переходит к следующей итерации — continue;
332     Объявляет — FUtf8String Str = FUtf8String::Printf(UTF8TEXT("%d,%d,%d,0x%08X,%d,%llu,%llu,%llu,%llu,%s,%s\n"), int32(Obj.Id), int32(Obj.ClassId), int32(Obj.OuterId), Obj.Flags, //TCHAR_TO_UTF8(*LexToString((EObjectFlags)Flags)), Obj.StructureSize, Obj.SystemMemoryBytes, Obj.VideoMemoryBytes, Obj.TotalSystemMemoryBytes, Obj.TotalVideoMemoryBytes, TCHAR_TO_UTF8(Obj.Name), TCHAR_TO_UTF8(Obj.VersePath));
344     Объявляет — const auto& Data = Str.GetCharArray();
345     Вызывает File->Write((const uint8*)Data.GetData(), Data.NumBytes())
347   Операция — delete File
```

<a id="sym-987444"></a>

## TraceServices::FObjectProvider::FObjectProvider

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 355 · function

```
TraceServices::FObjectProvider::FObjectProvider(IAnalysisSession & InSession)
```

AST · строки 355–358

```
356 Инициализирует — : Session(InSession)
357 Пустое тело функции.
```

<a id="sym-987445"></a>

## TraceServices::FObjectProvider::~FObjectProvider

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 362 · function

```
TraceServices::FObjectProvider::~FObjectProvider()
```

Передаёт управление InternalReset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает InternalReset()
```

<a id="sym-987446"></a>

## TraceServices::FObjectProvider::InternalReset

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 369 · function

```
void TraceServices::FObjectProvider::InternalReset()
```

AST · строки 369–382

```
371 Если (CurrentSnapshot)
373   Операция — delete CurrentSnapshot
374   Записывает в CurrentSnapshot значение nullptr
377 Перебор — for (const FObjectSnapshot* Snapshot : Snapshots)
379   Операция — delete Snapshot
381 Вызывает Snapshots.Reset()
```

<a id="sym-987447"></a>

## TraceServices::FObjectProvider::EnumerateObjects

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 386 · function

```
void TraceServices::FObjectProvider::EnumerateObjects(uint32 SnapshotId,TFunctionRef<bool (const FObjectInfo &)> Callback) const
```

AST · строки 386–397

```
388 Вызывает ReadAccessCheck()
390 Если (SnapshotId >= uint32(Snapshots.Num()))
392   Завершает вызов без значения
394 Вызывает checkSlow(Snapshots[SnapshotId])
395 Объявляет — const FObjectSnapshot& Snapshot = *Snapshots[SnapshotId];
396 Вызывает Snapshot.EnumerateObjects(Callback)
```

<a id="sym-987448"></a>

## TraceServices::FObjectProvider::GetObject

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 401 · function

```
const FObjectInfo * TraceServices::FObjectProvider::GetObject(uint32 SnapshotId,uint32 ObjectId) const
```

AST · строки 401–412

```
403 Вызывает ReadAccessCheck()
405 Если (SnapshotId >= uint32(Snapshots.Num()))
407   Возвращает nullptr
409 Вызывает checkSlow(Snapshots[SnapshotId])
410 Объявляет — const FObjectSnapshot& Snapshot = *Snapshots[SnapshotId];
411 Возвращает Snapshot.GetObject(ObjectId)
```

<a id="sym-987449"></a>

## TraceServices::FObjectProvider::FindObject

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 416 · function

```
const FObjectInfo * TraceServices::FObjectProvider::FindObject(uint32 SnapshotId,FStringView Name) const
```

AST · строки 416–427

```
418 Вызывает ReadAccessCheck()
420 Если (SnapshotId >= uint32(Snapshots.Num()))
422   Возвращает nullptr
424 Вызывает checkSlow(Snapshots[SnapshotId])
425 Объявляет — const FObjectSnapshot& Snapshot = *Snapshots[SnapshotId];
426 Возвращает Snapshot.FindObject(Name)
```

<a id="sym-987450"></a>

## TraceServices::FObjectProvider::GetCurrentSnapshotObjectCount

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 431 · function

```
uint32 TraceServices::FObjectProvider::GetCurrentSnapshotObjectCount() const
```

AST · строки 431–441

```
433 Вызывает ReadAccessCheck()
435 Если (CurrentSnapshot)
437   Возвращает CurrentSnapshot->GetObjectArrayNum()
440 Возвращает 0
```

<a id="sym-987451"></a>

## TraceServices::FObjectProvider::GetCurrentSnapshotTotalObjectCount

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 445 · function

```
uint32 TraceServices::FObjectProvider::GetCurrentSnapshotTotalObjectCount() const
```

AST · строки 445–455

```
447 Вызывает ReadAccessCheck()
449 Если (CurrentSnapshot)
451   Возвращает CurrentSnapshot->GetTracedObjectArrayNum()
454 Возвращает 0
```

<a id="sym-987452"></a>

## TraceServices::FObjectProvider::GetNumSnapshots

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 459 · function

```
uint32 TraceServices::FObjectProvider::GetNumSnapshots() const
```

AST · строки 459–464

```
461 Вызывает ReadAccessCheck()
463 Возвращает uint32(Snapshots.Num())
```

<a id="sym-987453"></a>

## TraceServices::FObjectProvider::EnumerateSnapshots

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 468 · function

```
void TraceServices::FObjectProvider::EnumerateSnapshots(TFunctionRef<bool (const IObjectSnapshot &)> Callback) const
```

AST · строки 468–480

```
470 Вызывает ReadAccessCheck()
472 Перебор — for (const FObjectSnapshot* Snapshot : Snapshots)
474   Вызывает checkSlow(Snapshot)
475   Если (!Callback(*Snapshot))
477     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-987454"></a>

## TraceServices::FObjectProvider::GetSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 484 · function

```
const IObjectSnapshot * TraceServices::FObjectProvider::GetSnapshot(uint32 SnapshotId) const
```

AST · строки 484–489

```
486 Вызывает ReadAccessCheck()
488 Возвращает (SnapshotId < uint32(Snapshots.Num())) ? Snapshots[SnapshotId] : nullptr
```

<a id="sym-987455"></a>

## TraceServices::FObjectProvider::IsCurrentSnapshotValid

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 493 · function

```
bool TraceServices::FObjectProvider::IsCurrentSnapshotValid() const
```

AST · строки 493–498

```
495 Вызывает ReadAccessCheck()
497 Возвращает CurrentSnapshot != nullptr
```

<a id="sym-987456"></a>

## TraceServices::FObjectProvider::GetLowerBoundSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 502 · function

```
const IObjectSnapshot * TraceServices::FObjectProvider::GetLowerBoundSnapshot(double Time) const
```

AST · строки 502–512

```
504 Вызывает ReadAccessCheck()
506 Объявляет — const int32 Index = Algo::UpperBound(Snapshots, Time, [](double Value, const FObjectSnapshot* Snapshot) { return Value < Snapshot->StartTime; });
507 Если (Index > 0 && Index <= Snapshots.Num())
509   Возвращает Snapshots[Index - 1]
511 Возвращает nullptr
```

<a id="sym-987457"></a>

## TraceServices::FObjectProvider::GetLowerBoundSnapshot::__anonb9d4a7390102

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 506 · function

```
TraceServices::FObjectProvider::GetLowerBoundSnapshot::__anonb9d4a7390102(double Value, const FObjectSnapshot* Snapshot)
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — []
506 Возвращает Value < Snapshot->StartTime
```

<a id="sym-987458"></a>

## TraceServices::FObjectProvider::GetCurrentSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 516 · function

```
IObjectEditableSnapshot * TraceServices::FObjectProvider::GetCurrentSnapshot()
```

AST · строки 516–521

```
518 Вызывает EditAccessCheck()
520 Возвращает CurrentSnapshot
```

<a id="sym-987459"></a>

## TraceServices::FObjectProvider::BeginSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 525 · function

```
IObjectEditableSnapshot * TraceServices::FObjectProvider::BeginSnapshot(double Time)
```

AST · строки 525–540

```
527 Вызывает EditAccessCheck()
529 Если (CurrentSnapshot)
531   Возвращает nullptr
534 Записывает в CurrentSnapshot значение new FObjectSnapshot()
535 Записывает в CurrentSnapshot->Id значение uint32(Snapshots.Num())
536 Записывает в CurrentSnapshot->StartTime значение Time
537 Записывает в CurrentSnapshot->EndTime значение std::numeric_limits<double>::infinity()
539 Возвращает CurrentSnapshot
```

<a id="sym-987460"></a>

## TraceServices::FObjectProvider::EndSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 544 · function

```
IObjectEditableSnapshot * TraceServices::FObjectProvider::EndSnapshot(double Time)
```

AST · строки 544–573

```
546 Вызывает EditAccessCheck()
548 Если (!CurrentSnapshot)
550   Возвращает nullptr
553 Ветка препроцессора — #if 0
555   Если (CurrentSnapshot->IsEmpty())
557     Операция — delete CurrentSnapshot
558     Записывает в CurrentSnapshot значение nullptr
559     Возвращает nullptr
563 Записывает в CurrentSnapshot->EndTime значение FMath::Max(Time, CurrentSnapshot->StartTime)
564 Вызывает check(CurrentSnapshot->Id == uint32(Snapshots.Num()))
565 Ветка препроцессора — #if !UE_BUILD_SHIPPING
566   Вызывает CurrentSnapshot->Validate()
568 Вызывает Snapshots.Add(CurrentSnapshot)
570 Объявляет — FObjectSnapshot* Snapshot = CurrentSnapshot;
571 Записывает в CurrentSnapshot значение nullptr
572 Возвращает Snapshot
```

<a id="sym-987461"></a>

## TraceServices::FObjectProvider::AddObject

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 577 · function

```
FObjectInfo * TraceServices::FObjectProvider::AddObject(uint32 Id,uint32 ClassId,uint32 OuterId,uint32 Flags,const TCHAR * PersistentName)
```

AST · строки 577–600

```
579 Вызывает EditAccessCheck()
581 Если (!ensure(CurrentSnapshot))
583   Возвращает nullptr
586 Если (!FObjectSnapshot::IsValidObjectId(Id))
588   Возвращает nullptr
591 Объявляет — FObjectInfo& Object = CurrentSnapshot->GetOrAddObject(Id);
592 Записывает в Object.Id значение Id
593 Записывает в Object.ClassId значение ClassId
594 Записывает в Object.OuterId значение OuterId
595 Записывает в Object.Name значение PersistentName
596 Записывает в Object.Flags значение Flags
598 Операция — CurrentSnapshot->ObjectCount++
599 Возвращает &Object
```

<a id="sym-987462"></a>

## TraceServices::FObjectProvider::GetEditableObject

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 604 · function

```
FObjectInfo * TraceServices::FObjectProvider::GetEditableObject(uint32 Id)
```

AST · строки 604–619

```
606 Вызывает EditAccessCheck()
608 Если (!ensure(CurrentSnapshot))
610   Возвращает nullptr
613 Если (!FObjectSnapshot::IsValidObjectId(Id))
615   Возвращает nullptr
618 Возвращает CurrentSnapshot->GetEditableObject(Id)
```

<a id="sym-987463"></a>

## TraceServices::FObjectProvider::AddObjectReference

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 623 · function

```
FObjectReferenceInfo * TraceServices::FObjectProvider::AddObjectReference(uint32 ReferencerId,uint32 ObjectId)
```

AST · строки 623–643

```
625 Вызывает EditAccessCheck()
627 Если (!ensure(CurrentSnapshot))
629   Возвращает nullptr
632 Если (!FObjectSnapshot::IsValidObjectId(ReferencerId) || !FObjectSnapshot::IsValidObjectId(ObjectId))
635   Возвращает nullptr
638 Объявляет — FObjectReferenceInfo& ReferenceInfo = CurrentSnapshot->References.AddDefaulted_GetRef();
639 Записывает в ReferenceInfo.ReferencerId значение ReferencerId
640 Записывает в ReferenceInfo.ObjectId значение ObjectId
642 Возвращает &ReferenceInfo
```

<a id="sym-987464"></a>

## TraceServices::FunctionFlagsToUtf8String

Source/Developer/TraceServices/Private/Model/ObjectProvider.cpp, строка 647 · function

```
FUtf8String TraceServices::FunctionFlagsToUtf8String(uint32 Flags)
```

AST · строки 647–709

```
649 Если (Flags == 0)
651   Возвращает FUtf8String()
654 Объявляет — const ANSICHAR* FlagNames[] = { "Final", "RequiredAPI", "BlueprintAuthorityOnly", "BlueprintCosmetic", "_UnusedBit4", "_UnusedBit5", "Net", "NetReliable", "NetRequest", "Exec", "Native", "Event", "NetResponse", "Static", "NetMulticast", "UbergraphFunction", "MulticastDelegate", "Public", "Private", "Protected", "Delegate", "NetServer", "HasOutParms", "HasDefaults", "NetClient", "DLLImport", "BlueprintCallable", "BlueprintEvent", "BlueprintPure", "EditorOnly", "Const", "NetValidate" };
689 Операция — static_assert(UE_ARRAY_COUNT(FlagNames) == 32, "");
691 Объявляет — bool bFirst = true;
692 Объявляет — TUtf8StringBuilder<256> Str;
693 Цикл — for (int32 BitIndex = 0; BitIndex < 32; ++BitIndex)
695   Если ((Flags & (1u << BitIndex)) != 0)
697     Если (bFirst)
699       Записывает в bFirst значение false
701     Иначе
703       Вызывает Str.Append(" | ")
705     Вызывает Str.Append(FlagNames[BitIndex])
708 Возвращает FUtf8String(Str.ToView())
```

<a id="sym-987465"></a>

## TraceServices::FObjectSnapshot::FObjectSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 26 · prototype

```
TraceServices::FObjectSnapshot::FObjectSnapshot()
```

[Разбор связанной реализации](symbols-0988.md#sym-987435)

<a id="sym-987466"></a>

## TraceServices::FObjectSnapshot::~FObjectSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 27 · prototype

```
TraceServices::FObjectSnapshot::~FObjectSnapshot()
```

[Разбор связанной реализации](symbols-0988.md#sym-987436)

<a id="sym-987467"></a>

## TraceServices::FObjectSnapshot::GetId

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 29 · function

```
uint32 TraceServices::FObjectSnapshot::GetId() const
```

AST · строки 29–29

```
29 Возвращает Id
```

<a id="sym-987468"></a>

## TraceServices::FObjectSnapshot::IsValidObjectId

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 31 · function

```
bool TraceServices::FObjectSnapshot::IsValidObjectId(uint32 ObjectId)
```

Результат определяет оператор < для левого операнда ObjectId и правого операнда MaxNumObjects.

AST · строки 31–34

```
33 Возвращает ObjectId < MaxNumObjects
```

<a id="sym-987469"></a>

## TraceServices::FObjectSnapshot::IsValidObject

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 35 · function

```
bool TraceServices::FObjectSnapshot::IsValidObject(uint32 ObjectId)
```

AST · строки 35–38

```
37 Возвращает ObjectId < uint32(Objects.Num()) ? Objects[ObjectId].Id == ObjectId : false
```

<a id="sym-987470"></a>

## TraceServices::FObjectSnapshot::GetStartTime

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 40 · function

```
double TraceServices::FObjectSnapshot::GetStartTime() const
```

AST · строки 40–40

```
40 Возвращает StartTime
```

<a id="sym-987471"></a>

## TraceServices::FObjectSnapshot::GetEndTime

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 41 · function

```
double TraceServices::FObjectSnapshot::GetEndTime() const
```

AST · строки 41–41

```
41 Возвращает EndTime
```

<a id="sym-987472"></a>

## TraceServices::FObjectSnapshot::GetObjectArrayNum

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 43 · function

```
uint32 TraceServices::FObjectSnapshot::GetObjectArrayNum() const
```

AST · строки 43–43

```
43 Возвращает uint32(Objects.Num())
```

<a id="sym-987473"></a>

## TraceServices::FObjectSnapshot::GetObjectCount

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 44 · function

```
uint32 TraceServices::FObjectSnapshot::GetObjectCount() const
```

AST · строки 44–44

```
44 Возвращает ObjectCount
```

<a id="sym-987474"></a>

## TraceServices::FObjectSnapshot::GetNumReferences

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 45 · function

```
uint32 TraceServices::FObjectSnapshot::GetNumReferences() const
```

AST · строки 45–45

```
45 Возвращает uint32(References.Num())
```

<a id="sym-987475"></a>

## TraceServices::FObjectSnapshot::HasTotalMemorySizes

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 47 · function

```
bool TraceServices::FObjectSnapshot::HasTotalMemorySizes() const
```

AST · строки 47–47

```
47 Возвращает bHasTotalMemorySizes
```

<a id="sym-987476"></a>

## TraceServices::FObjectSnapshot::EnableTotalMemorySizes

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 48 · function

```
void TraceServices::FObjectSnapshot::EnableTotalMemorySizes()
```

Выполняет присваивание bHasTotalMemorySizes из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в bHasTotalMemorySizes значение true
```

<a id="sym-987477"></a>

## TraceServices::FObjectSnapshot::GetTracedObjectArrayNum

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 50 · function

```
uint32 TraceServices::FObjectSnapshot::GetTracedObjectArrayNum() const
```

AST · строки 50–50

```
50 Возвращает TracedObjectArrayNum
```

<a id="sym-987478"></a>

## TraceServices::FObjectSnapshot::SetTracedObjectArrayNum

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 51 · function

```
void TraceServices::FObjectSnapshot::SetTracedObjectArrayNum(uint32 Count)
```

Выполняет присваивание TracedObjectArrayNum из Count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в TracedObjectArrayNum значение Count
```

<a id="sym-987479"></a>

## TraceServices::FObjectSnapshot::GetTracedObjectArrayNumMinusAvailable

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 53 · function

```
uint32 TraceServices::FObjectSnapshot::GetTracedObjectArrayNumMinusAvailable() const
```

AST · строки 53–53

```
53 Возвращает TracedObjectArrayNumMinusAvailable
```

<a id="sym-987480"></a>

## TraceServices::FObjectSnapshot::SetTracedObjectArrayNumMinusAvailable

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 54 · function

```
void TraceServices::FObjectSnapshot::SetTracedObjectArrayNumMinusAvailable(uint32 Count)
```

Выполняет присваивание TracedObjectArrayNumMinusAvailable из Count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в TracedObjectArrayNumMinusAvailable значение Count
```

<a id="sym-987481"></a>

## TraceServices::FObjectSnapshot::GetTracedObjectArrayNumPermanent

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 56 · function

```
uint32 TraceServices::FObjectSnapshot::GetTracedObjectArrayNumPermanent() const
```

AST · строки 56–56

```
56 Возвращает TracedObjectArrayNumPermanent
```

<a id="sym-987482"></a>

## TraceServices::FObjectSnapshot::SetTracedObjectArrayNumPermanent

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 57 · function

```
void TraceServices::FObjectSnapshot::SetTracedObjectArrayNumPermanent(uint32 Count)
```

Выполняет присваивание TracedObjectArrayNumPermanent из Count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в TracedObjectArrayNumPermanent значение Count
```

<a id="sym-987483"></a>

## TraceServices::FObjectSnapshot::GetObject

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 59 · function

```
const FObjectInfo * TraceServices::FObjectSnapshot::GetObject(uint32 ObjectId) const
```

AST · строки 59–62

```
61 Возвращает ObjectId < uint32(Objects.Num()) && Objects[ObjectId].Id == ObjectId ? &Objects[ObjectId] : nullptr
```

<a id="sym-987484"></a>

## TraceServices::FObjectSnapshot::GetEditableObject

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 63 · function

```
FObjectInfo * TraceServices::FObjectSnapshot::GetEditableObject(uint32 ObjectId)
```

AST · строки 63–66

```
65 Возвращает ObjectId < uint32(Objects.Num()) && Objects[ObjectId].Id == ObjectId ? &Objects[ObjectId] : nullptr
```

<a id="sym-987485"></a>

## TraceServices::FObjectSnapshot::GetObjectsArray

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 68 · function

```
TConstArrayView<FObjectInfo> TraceServices::FObjectSnapshot::GetObjectsArray() const
```

AST · строки 68–68

```
68 Возвращает Objects
```

<a id="sym-987486"></a>

## TraceServices::FObjectSnapshot::GetReferencesArray

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 69 · function

```
TConstArrayView<FObjectReferenceInfo> TraceServices::FObjectSnapshot::GetReferencesArray() const
```

AST · строки 69–69

```
69 Возвращает References
```

<a id="sym-987487"></a>

## TraceServices::FObjectSnapshot::IsEmpty

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 71 · function

```
bool TraceServices::FObjectSnapshot::IsEmpty() const
```

AST · строки 71–74

```
73 Возвращает Objects.IsEmpty() && References.IsEmpty()
```

<a id="sym-987488"></a>

## TraceServices::FObjectSnapshot::GetOrAddObject

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 76 · prototype

```
FObjectInfo & TraceServices::FObjectSnapshot::GetOrAddObject(uint32 ObjectId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987437)

<a id="sym-987489"></a>

## TraceServices::FObjectSnapshot::EnumerateObjects

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 77 · prototype

```
void TraceServices::FObjectSnapshot::EnumerateObjects(TFunctionRef<bool (const FObjectInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987438)

<a id="sym-987490"></a>

## TraceServices::FObjectSnapshot::FindObject

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 78 · prototype

```
const FObjectInfo * TraceServices::FObjectSnapshot::FindObject(FStringView Name) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987439)

<a id="sym-987491"></a>

## TraceServices::FObjectSnapshot::Validate

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 80 · prototype

```
void TraceServices::FObjectSnapshot::Validate()
```

[Разбор связанной реализации](symbols-0988.md#sym-987440)

<a id="sym-987492"></a>

## TraceServices::FObjectSnapshot::SaveAs

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 82 · prototype

```
void TraceServices::FObjectSnapshot::SaveAs(const TCHAR * CsvFileName) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987443)

<a id="sym-987493"></a>

## TraceServices::FObjectSnapshot::ValidateExpectedFlags

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 85 · prototype

```
void TraceServices::FObjectSnapshot::ValidateExpectedFlags(FObjectInfo & Obj,EObjectInfoFlags ExpectedFlags)
```

[Разбор связанной реализации](symbols-0988.md#sym-987441)

<a id="sym-987494"></a>

## TraceServices::FObjectSnapshot::ValidateClassesRec

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 86 · prototype

```
uint32 TraceServices::FObjectSnapshot::ValidateClassesRec(const TArray<uint32> & Classes,uint32 ClassClassId,uint32 BaseClassId,EObjectInfoFlags ExpectedClassFlags)
```

[Разбор связанной реализации](symbols-0988.md#sym-987442)

<a id="sym-987495"></a>

## TraceServices::FObjectProvider::FObjectProvider

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 104 · prototype

```
TraceServices::FObjectProvider::FObjectProvider(IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0988.md#sym-987444)

<a id="sym-987496"></a>

## TraceServices::FObjectProvider::~FObjectProvider

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 105 · prototype

```
TraceServices::FObjectProvider::~FObjectProvider()
```

[Разбор связанной реализации](symbols-0988.md#sym-987445)

<a id="sym-987497"></a>

## TraceServices::FObjectProvider::BeginRead

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 111 · function

```
void TraceServices::FObjectProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GObjectProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает Lock.BeginRead(GObjectProviderLockState)
```

<a id="sym-987498"></a>

## TraceServices::FObjectProvider::EndRead

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 112 · function

```
void TraceServices::FObjectProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GObjectProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает Lock.EndRead(GObjectProviderLockState)
```

<a id="sym-987499"></a>

## TraceServices::FObjectProvider::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 113 · function

```
void TraceServices::FObjectProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GObjectProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает Lock.ReadAccessCheck(GObjectProviderLockState)
```

<a id="sym-987500"></a>

## TraceServices::FObjectProvider::EnumerateObjects

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 116 · prototype

```
void TraceServices::FObjectProvider::EnumerateObjects(uint32 SnapshotId,TFunctionRef<bool (const FObjectInfo &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987447)

Комментарий исходника

```
IObjectProvider
```

<a id="sym-987501"></a>

## TraceServices::FObjectProvider::GetObject

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 117 · prototype

```
const FObjectInfo * TraceServices::FObjectProvider::GetObject(uint32 SnapshotId,uint32 ObjectId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987448)

<a id="sym-987502"></a>

## TraceServices::FObjectProvider::FindObject

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 118 · prototype

```
const FObjectInfo * TraceServices::FObjectProvider::FindObject(uint32 SnapshotId,FStringView Name) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987449)

<a id="sym-987503"></a>

## TraceServices::FObjectProvider::GetCurrentSnapshotObjectCount

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 119 · prototype

```
uint32 TraceServices::FObjectProvider::GetCurrentSnapshotObjectCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987450)

<a id="sym-987504"></a>

## TraceServices::FObjectProvider::GetCurrentSnapshotTotalObjectCount

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 120 · prototype

```
uint32 TraceServices::FObjectProvider::GetCurrentSnapshotTotalObjectCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987451)

<a id="sym-987505"></a>

## TraceServices::FObjectProvider::GetNumSnapshots

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 121 · prototype

```
uint32 TraceServices::FObjectProvider::GetNumSnapshots() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987452)

<a id="sym-987506"></a>

## TraceServices::FObjectProvider::EnumerateSnapshots

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 122 · prototype

```
void TraceServices::FObjectProvider::EnumerateSnapshots(TFunctionRef<bool (const IObjectSnapshot &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987453)

<a id="sym-987507"></a>

## TraceServices::FObjectProvider::GetSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 123 · prototype

```
const IObjectSnapshot * TraceServices::FObjectProvider::GetSnapshot(uint32 SnapshotId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987454)

<a id="sym-987508"></a>

## TraceServices::FObjectProvider::IsCurrentSnapshotValid

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 124 · prototype

```
bool TraceServices::FObjectProvider::IsCurrentSnapshotValid() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987455)

<a id="sym-987509"></a>

## TraceServices::FObjectProvider::GetLowerBoundSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 125 · prototype

```
const IObjectSnapshot * TraceServices::FObjectProvider::GetLowerBoundSnapshot(double Time) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987456)

<a id="sym-987510"></a>

## TraceServices::FObjectProvider::BeginEdit

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 131 · function

```
void TraceServices::FObjectProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GObjectProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает Lock.BeginWrite(GObjectProviderLockState)
```

<a id="sym-987511"></a>

## TraceServices::FObjectProvider::EndEdit

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 132 · function

```
void TraceServices::FObjectProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GObjectProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает Lock.EndWrite(GObjectProviderLockState)
```

<a id="sym-987512"></a>

## TraceServices::FObjectProvider::EditAccessCheck

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 133 · function

```
void TraceServices::FObjectProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GObjectProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает Lock.WriteAccessCheck(GObjectProviderLockState)
```

<a id="sym-987513"></a>

## TraceServices::FObjectProvider::GetCurrentSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 136 · prototype

```
IObjectEditableSnapshot * TraceServices::FObjectProvider::GetCurrentSnapshot()
```

[Разбор связанной реализации](symbols-0988.md#sym-987458)

Комментарий исходника

```
IEditableObjectProvider
```

<a id="sym-987514"></a>

## TraceServices::FObjectProvider::BeginSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 137 · prototype

```
IObjectEditableSnapshot * TraceServices::FObjectProvider::BeginSnapshot(double Time)
```

[Разбор связанной реализации](symbols-0988.md#sym-987459)

<a id="sym-987515"></a>

## TraceServices::FObjectProvider::EndSnapshot

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 138 · prototype

```
IObjectEditableSnapshot * TraceServices::FObjectProvider::EndSnapshot(double Time)
```

[Разбор связанной реализации](symbols-0988.md#sym-987460)

<a id="sym-987516"></a>

## TraceServices::FObjectProvider::AddObject

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 139 · prototype

```
FObjectInfo * TraceServices::FObjectProvider::AddObject(uint32 Id,uint32 ClassId,uint32 OuterId,uint32 Flags,const TCHAR * PersistentName)
```

[Разбор связанной реализации](symbols-0988.md#sym-987461)

<a id="sym-987517"></a>

## TraceServices::FObjectProvider::GetEditableObject

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 140 · prototype

```
FObjectInfo * TraceServices::FObjectProvider::GetEditableObject(uint32 Id)
```

[Разбор связанной реализации](symbols-0988.md#sym-987462)

<a id="sym-987518"></a>

## TraceServices::FObjectProvider::AddObjectReference

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 141 · prototype

```
FObjectReferenceInfo * TraceServices::FObjectProvider::AddObjectReference(uint32 ReferencerId,uint32 ObjectId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987463)

<a id="sym-987519"></a>

## TraceServices::FObjectProvider::GetReadProvider

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 142 · function

```
const IObjectProvider * TraceServices::FObjectProvider::GetReadProvider() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 142–142

```
142 Возвращает this
```

<a id="sym-987520"></a>

## TraceServices::FObjectProvider::InternalReset

Source/Developer/TraceServices/Private/Model/ObjectProviderPrivate.h, строка 147 · prototype

```
void TraceServices::FObjectProvider::InternalReset()
```

[Разбор связанной реализации](symbols-0988.md#sym-987446)

<a id="sym-987521"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogPsymResolver)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-987522"></a>

## TraceServices::FPsymResolver::FPsymResolver

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 41 · function

```
TraceServices::FPsymResolver::FPsymResolver(IAnalysisSession & InSession,IResolvedSymbolFilter & InSymbolFilter)
```

AST · строки 41–58

```
42 Инициализирует — : bRunWorkerThread(false) , bDrainThenStop(false) , Session(InSession) , SymbolFilter(InSymbolFilter)
55 Вызывает FSymbolHelper::GetSymbolSearchPaths(LogPsymResolver, ConfigSymbolSearchPaths)
57 Вызывает Start()
```

<a id="sym-987523"></a>

## TraceServices::FPsymResolver::~FPsymResolver

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 61 · function

```
TraceServices::FPsymResolver::~FPsymResolver()
```

AST · строки 61–68

```
63 Записывает в bRunWorkerThread значение false
64 Если (Thread)
66   Вызывает Thread->WaitForCompletion()
```

<a id="sym-987524"></a>

## TraceServices::FPsymResolver::QueueModuleLoad

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 71 · function

```
void TraceServices::FPsymResolver::QueueModuleLoad(const uint8 * ImageId,uint32 ImageIdSize,FModule * Module)
```

AST · строки 71–103

```
73 Вызывает check(Module != nullptr)
75 Объявляет — FScopeLock _(&ModulesCs);
77 Объявляет — const FStringView ModuleName = FPathViews::GetCleanFilename(Module->FullName);
80 Объявляет — const int32 Index = LoadedModules.Add(FModuleEntry{ Module->Base, Module->Size, Session.StoreString(ModuleName), Session.StoreString(Module->FullName), Module, TArray(ImageId, ImageIdSize) });
84 Вызывает Algo::Sort(LoadedModules, [](const FModuleEntry& Lhs, const FModuleEntry& Rhs) { return Lhs.Base < Rhs.Base; })
87 Вызывает Module->Stats.Discovered.store(0u)
88 Вызывает Module->Stats.Resolved.store(0u)
89 Вызывает Module->Stats.Failed.store(0u)
90 Вызывает Module->Stats.Available.store(0u)
92 Ветка препроцессора — #if 0
94   Объявляет — const TCHAR* PsymPath = nullptr;
96   Вызывает Module->Status.store(EModuleStatus::Pending)
99   Вызывает LoadSymbolsQueue.Enqueue(FQueuedModule{ Module, PsymPath, LoadedModules[Index].ImageId })
102 Операция — ++ModulesDiscovered
```

<a id="sym-987525"></a>

## TraceServices::FPsymResolver::QueueModuleLoad::__anon64c952520102

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 84 · function

```
TraceServices::FPsymResolver::QueueModuleLoad::__anon64c952520102(const FModuleEntry& Lhs, const FModuleEntry& Rhs)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает Lhs.Base < Rhs.Base
```

<a id="sym-987526"></a>

## TraceServices::FPsymResolver::QueueModuleReload

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 106 · function

```
void TraceServices::FPsymResolver::QueueModuleReload(FModule * Module,const TCHAR * InPath,TFunction<void (SymbolArray &)> ResolveOnSuccess)
```

AST · строки 106–148

```
108 Вызывает check(Module != nullptr)
110 Объявляет — FScopeLock _(&ModulesCs);
112 Объявляет — const FModuleEntry* Entry = GetEntryForModule(Module);
113 Если (!Entry)
115   Завершает вызов без значения
117 Вызывает check(Entry->Module == Module)
120 Если (Module->Status == EModuleStatus::Loaded)
122   Завершает вызов без значения
126 Вызывает Module->Stats.Discovered.store(0u)
127 Вызывает Module->Stats.Resolved.store(0u)
128 Вызывает Module->Stats.Failed.store(0u)
129 Вызывает Module->Stats.Available.store(0u)
131 Вызывает Module->Status.store(EModuleStatus::Pending)
134 Вызывает LoadSymbolsQueue.Enqueue(FQueuedModule{ Module, Session.StoreString(InPath), TArrayView<const uint8>(Entry->ImageId) })
136 Объявляет — SymbolArray SymbolsToResolve;
137 Вызывает ResolveOnSuccess(SymbolsToResolve)
138 Перебор — for(TTuple<uint64, FResolvedSymbol*> Pair : SymbolsToResolve)
140   Вызывает QueueSymbolResolve(Pair.Get<0>(), Pair.Get<1>())
143 Если (!bRunWorkerThread && Thread)
146   Вызывает Start()
```

<a id="sym-987527"></a>

## TraceServices::FPsymResolver::QueueSymbolResolve

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 151 · function

```
void TraceServices::FPsymResolver::QueueSymbolResolve(uint64 Address,FResolvedSymbol * Symbol)
```

Передаёт управление ResolveQueue.Enqueue с аргументами FQueuedAddress{Address, Symbol}. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает ResolveQueue.Enqueue(FQueuedAddress{Address, Symbol})
```

<a id="sym-987528"></a>

## TraceServices::FPsymResolver::GetStats

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 157 · function

```
void TraceServices::FPsymResolver::GetStats(IModuleProvider::FStats * OutStats) const
```

AST · строки 157–173

```
159 Объявляет — FScopeLock _(&ModulesCs);
160 Вызывает FMemory::Memzero(*OutStats)
161 Перебор — for(const FModuleEntry& Entry : LoadedModules)
163   Объявляет — const FModule::SymbolStats& ModuleStats = Entry.Module->Stats;
164   Обновляет OutStats->SymbolsDiscovered операцией += с ModuleStats.Discovered.load()
165   Обновляет OutStats->SymbolsCached операцией += с ModuleStats.Cached.load()
166   Обновляет OutStats->SymbolsResolved операцией += с ModuleStats.Resolved.load()
167   Обновляет OutStats->SymbolsFailed операцией += с ModuleStats.Failed.load()
169 Обновляет OutStats->SymbolsFailed операцией += с NoModuleSymbols
170 Записывает в OutStats->ModulesDiscovered значение ModulesDiscovered.load()
171 Записывает в OutStats->ModulesFailed значение ModulesFailed.load()
172 Записывает в OutStats->ModulesLoaded значение ModulesLoaded.load()
```

<a id="sym-987529"></a>

## TraceServices::FPsymResolver::HasFinishedResolving

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 176 · function

```
bool TraceServices::FPsymResolver::HasFinishedResolving() const
```

AST · строки 176–179

```
178 Возвращает LoadSymbolsQueue.IsEmpty() && ResolveQueue.IsEmpty()
```

<a id="sym-987530"></a>

## TraceServices::FPsymResolver::EnumerateSymbolSearchPaths

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 182 · function

```
void TraceServices::FPsymResolver::EnumerateSymbolSearchPaths(TFunctionRef<void (FStringView Path)> Callback) const
```

AST · строки 182–190

```
185 Объявляет — FReadScopeLock _(CustomSymbolSearchPathsLock);
186 Вызывает Algo::ForEach(CustomSymbolSearchPaths, Callback)
189 Вызывает Algo::ForEach(ConfigSymbolSearchPaths, Callback)
```

<a id="sym-987531"></a>

## TraceServices::FPsymResolver::OnAnalysisComplete

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 193 · function

```
void TraceServices::FPsymResolver::OnAnalysisComplete()
```

Выполняет присваивание bDrainThenStop из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–198

```
197 Записывает в bDrainThenStop значение true
```

<a id="sym-987532"></a>

## TraceServices::FPsymResolver::Run

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 201 · function

```
uint32 TraceServices::FPsymResolver::Run()
```

AST · строки 201–235

```
203 Цикл с условием — while (bRunWorkerThread)
206   Цикл с условием — while (!LoadSymbolsQueue.IsEmpty() && bRunWorkerThread)
208     Объявляет — FQueuedModule Item;
209     Если (LoadSymbolsQueue.Dequeue(Item))
211       Вызывает LoadModuleSymbols(Item.Module, Item.Path, Item.ImageId)
216   Цикл с условием — while (!ResolveQueue.IsEmpty() && LoadSymbolsQueue.IsEmpty() && bRunWorkerThread)
218     Объявляет — FQueuedAddress Item;
219     Если (ResolveQueue.Dequeue(Item))
221       Вызывает ResolveSymbol(Item.Address, *Item.Target)
225   Если (bDrainThenStop && ResolveQueue.IsEmpty() && LoadSymbolsQueue.IsEmpty())
227     Записывает в bRunWorkerThread значение false
231   Вызывает FPlatformProcess::Sleep(0.2f)
234 Возвращает 0
```

<a id="sym-987533"></a>

## TraceServices::FPsymResolver::Start

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 238 · function

```
void TraceServices::FPsymResolver::Start()
```

AST · строки 238–243

```
241 Записывает в bRunWorkerThread значение true
242 Записывает в Thread значение FRunnableThread::Create(this, TEXT("PSymHelpWorker"), 0, TPri_Normal)
```

<a id="sym-987534"></a>

## TraceServices::FPsymResolver::Stop

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 246 · function

```
void TraceServices::FPsymResolver::Stop()
```

Выполняет присваивание bRunWorkerThread из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в bRunWorkerThread значение false
```

<a id="sym-987535"></a>

## TraceServices::FPsymResolver::UpdateResolvedSymbol

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 252 · function

```
void TraceServices::FPsymResolver::UpdateResolvedSymbol(FResolvedSymbol & Symbol,ESymbolQueryResult Result,const TCHAR * Module,const TCHAR * Name,const TCHAR * File,uint16 Line)
```

AST · строки 252–259

```
254 Записывает в Symbol.Module значение Module
255 Записывает в Symbol.Name значение Name
256 Записывает в Symbol.File значение File
257 Записывает в Symbol.Line значение Line
258 Вызывает Symbol.Result.store(Result, std::memory_order_release)
```

<a id="sym-987536"></a>

## TraceServices::FPsymResolver::GetEntryForModule

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 262 · function

```
const FPsymResolver::FModuleEntry * TraceServices::FPsymResolver::GetEntryForModule(const FModule * Module) const
```

AST · строки 262–270

```
264 Объявляет — const int32 EntryIdx = Algo::BinarySearchBy(LoadedModules, Module->Base, [](const FModuleEntry& Entry) { return Entry.Base; });
265 Если (EntryIdx != INDEX_NONE)
267   Возвращает &LoadedModules[EntryIdx]
269 Возвращает nullptr
```

<a id="sym-987537"></a>

## TraceServices::FPsymResolver::GetEntryForModule::__anon64c952520202

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 264 · function

```
TraceServices::FPsymResolver::GetEntryForModule::__anon64c952520202(const FModuleEntry& Entry)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — []
264 Возвращает Entry.Base
```

<a id="sym-987538"></a>

## TraceServices::FPsymResolver::GetModuleForAddress

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 273 · function

```
const FPsymResolver::FModuleEntry * TraceServices::FPsymResolver::GetModuleForAddress(uint64 Address) const
```

AST · строки 273–281

```
275 Объявляет — const int32 EntryIdx = Algo::LowerBoundBy(LoadedModules, Address, [](const FModuleEntry& Entry) { return Entry.Base; }) - 1;
276 Если (EntryIdx >= 0 && EntryIdx < LoadedModules.Num())
278   Возвращает &LoadedModules[EntryIdx]
280 Возвращает nullptr
```

<a id="sym-987539"></a>

## TraceServices::FPsymResolver::GetModuleForAddress::__anon64c952520302

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 275 · function

```
TraceServices::FPsymResolver::GetModuleForAddress::__anon64c952520302(const FModuleEntry& Entry)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — []
275 Возвращает Entry.Base
```

<a id="sym-987540"></a>

## TraceServices::IsWhiteSpace

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 285 · function

```
bool TraceServices::IsWhiteSpace(TCHAR Value)
```

AST · строки 285–288

```
287 Возвращает Value == TCHAR(' ') || Value == TCHAR('\n') || Value == TCHAR('\r')
```

<a id="sym-987541"></a>

## TraceServices::NextToken

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 291 · function

```
FString TraceServices::NextToken(const FStringView & InStringView,int32 & InIndex)
```

AST · строки 291–312

```
293 Объявляет — FString Result;
296 Вызывает Result.Empty(32)
299 Цикл с условием — while (InIndex < InStringView.Len() && IsWhiteSpace(InStringView[InIndex]))
301   Операция — InIndex++
305 Цикл с условием — while (InIndex < InStringView.Len() && (!IsWhiteSpace(InStringView[InIndex])))
307   Обновляет Result операцией += с InStringView[InIndex]
308   Операция — InIndex++
311 Возвращает Result
```

<a id="sym-987542"></a>

## TraceServices::FPsymResolver::LoadModuleSymbols

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 315 · function

```
void TraceServices::FPsymResolver::LoadModuleSymbols(const FModule * Module,const TCHAR * Path,const TArrayView<const uint8> ImageId)
```

AST · строки 315–469

```
317 Вызывает check(Module)
319 Если (!Path)
321   Вызывает const_cast<FModule*>(Module)->Status.store(EModuleStatus::NotFound)
322   Завершает вызов без значения
326 Объявляет — FScopeLock _(&ModulesCs);
327 Объявляет — const FModuleEntry* EntryPtr = GetEntryForModule(Module);
328 Вызывает check(EntryPtr && EntryPtr->Module == Module)
329 Объявляет — const FModuleEntry& Entry = *EntryPtr;
331 Вызывает Entry.Module->Stats.Available.store(0u)
333 Объявляет — uint64 BaseAddress = Module->Base;
335 Объявляет — FSymbolStringAllocator StringAllocator(Session.GetLinearAllocator(), (64 << 10) / sizeof(TCHAR));
351 Объявляет — constexpr uint32 BuildIdSize = 16;
352 Объявляет — uint8 BuildId[BuildIdSize] = { 0 };
353 Объявляет — auto LineVisitor = [this, BaseAddress, &BuildId, BuildIdSize, Entry, &StringAllocator](FStringView Line) { int32 Index = 0; FString Command = NextToken(Line, Index); if (Command == TEXT("MODULE")) { FString OS = NextToken(Line, Index); FString Architecture = NextToken(Line, Index); FString BuildIdStr = NextToken(Line, Index); int i = 0; for (const TCHAR* Ptr = *BuildIdStr; *Ptr && *(Ptr+1) && i < BuildIdSize; Ptr+=2, i++) { BuildId[i] = (uint8)((FParse::HexDigit(*Ptr) << 4) + (FParse::HexDigit(*(Ptr+1)))); } FString Name = NextToken(Line, Index); } else if (Command == TEXT("FILE")) { FString FileIndex = NextToken(Line, Index); FString FileName = NextToken(Line, Index); PsymSourceFiles.Add(FCString::Atoi(*FileIndex), StringAllocator.Store(*FileName)); } else if (Command == TEXT("FUNC")) { constexpr int32 MaxSymbolLength = 255; FString Address = NextToken(Line, Index); if (Address == "m") { Address = NextToken(Line, Index); } FString Size = NextToken(Line, Index); FString ParamSize = NextToken(Line, Index); // find first non-whitespace char while (Index < Line.Len() && IsWhiteSpace(Line[Index])) { Index++; } FString Name = Index == Line.Len() ? FString(TEXT("")) : FString(Line.RightChop(Index).Left(MaxSymbolLength)); ++Entry.Module->Stats.Available; PsymSymbols.Add(FPsymSymbol(FParse::HexNumber64(*Address) + BaseAddress, FParse::HexNumber(*Size), StringAllocator.Store(*Name))); } else if (Command == TEXT("PUBLIC")) { FString Address = NextToken(Line, Index); if (Address == "m") { Address = NextToken(Line, Index); } FString ParamSize = NextToken(Line, Index); FString Name = NextToken(Line, Index); ++Entry.Module->Stats.Available; PsymSymbols.Add(FPsymSymbol(FParse::HexNumber64(*Address) + BaseAddress, FParse::HexNumber(*ParamSize), StringAllocator.Store(*Name))); } else if (Command == TEXT("STACK")) { // ignore } else if (Command == TEXT("INFO")) { // ignore } else { FString Size = NextToken(Line, Index); FString LineNumber = NextToken(Line, Index); FString FileNumber = NextToken(Line, Index); PsymSourceLines.Add(FPsymLine(FParse::HexNumber64(*Command) + BaseAddress, FParse::HexNumber(*Size), FCString::Atoi(*LineNumber), FCString::Atoi(*FileNumber))); } };
430 Вызывает FFileHelper::LoadFileToStringWithLineVisitor(Path, LineVisitor)
432 Вызывает Algo::Sort(PsymSymbols, [](const FPsymSymbol& Left, const FPsymSymbol& Right) { return Left.Address < Right.Address; })
436 Вызывает Algo::Sort(PsymSourceLines, [](const FPsymLine& Left, const FPsymLine& Right) { return Left.Address < Right.Address; })
441 Объявляет — TStringBuilder<256> StatusMessage;
442 Объявляет — EModuleStatus Status;
445 Если (FMemory::Memcmp(Entry.ImageId.GetData(), BuildId, FMath::Min<int>(Entry.ImageId.Num(), BuildIdSize)) != 0)
447   Вызывает StatusMessage.Appendf(TEXT("Build ID of psym does not match that of trace! Is this the correct psym (%s) for module %s?"), Path, Module->Name)
448   Записывает в Status значение EModuleStatus::VersionMismatch
449   Операция — ++ModulesFailed
451 Иначе
453   Вызывает StatusMessage.Append(Path)
454   Записывает в Status значение EModuleStatus::Loaded
455   Операция — ++ModulesLoaded
459 Записывает в Entry.Module->StatusMessage значение Session.StoreString(StatusMessage.ToView())
460 Вызывает Entry.Module->Status.store(Status)
462 Объявляет — uint64 BytesAllocated = StringAllocator.GetAllocatedSize();
463 Объявляет — uint64 BytesUsed = StringAllocator.GetUsedSize();
464 Объявляет — uint64 BytesWasted = BytesAllocated - BytesUsed;
465 Вызывает UE_LOGF(LogPsymResolver, VeryVerbose, "String allocator: %.02f KiB used (+ %.02f KiB wasted) in %d blocks", (double)BytesUsed / 1024.0, (double)BytesWasted / 1024.0, StringAllocator.GetNumAllocatedBlocks())
```

<a id="sym-987543"></a>

## TraceServices::FPsymResolver::LoadModuleSymbols::__anon64c952520402

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 354 · function

```
TraceServices::FPsymResolver::LoadModuleSymbols::__anon64c952520402(FStringView Line)
```

Лямбда AST · строки 354–428

```
353 Захват лямбды — [this, BaseAddress, &BuildId, BuildIdSize, Entry, &StringAllocator]
355 Объявляет — int32 Index = 0;
356 Объявляет — FString Command = NextToken(Line, Index);
357 Если (Command == TEXT("MODULE"))
359   Объявляет — FString OS = NextToken(Line, Index);
360   Объявляет — FString Architecture = NextToken(Line, Index);
361   Объявляет — FString BuildIdStr = NextToken(Line, Index);
362   Объявляет — int i = 0;
363   Цикл — for (const TCHAR* Ptr = *BuildIdStr; *Ptr && *(Ptr+1) && i < BuildIdSize; Ptr+=2, i++)
365     Записывает в BuildId[i] значение (uint8)((FParse::HexDigit(*Ptr) << 4) + (FParse::HexDigit(*(Ptr+1))))
367   Объявляет — FString Name = NextToken(Line, Index);
369 Иначе
369   Если (Command == TEXT("FILE"))
371     Объявляет — FString FileIndex = NextToken(Line, Index);
372     Объявляет — FString FileName = NextToken(Line, Index);
374     Вызывает PsymSourceFiles.Add(FCString::Atoi(*FileIndex), StringAllocator.Store(*FileName))
376   Иначе
376     Если (Command == TEXT("FUNC"))
378       Объявляет — constexpr int32 MaxSymbolLength = 255;
380       Объявляет — FString Address = NextToken(Line, Index);
381       Если (Address == "m")
383         Записывает в Address значение NextToken(Line, Index)
386       Объявляет — FString Size = NextToken(Line, Index);
387       Объявляет — FString ParamSize = NextToken(Line, Index);
390       Цикл с условием — while (Index < Line.Len() && IsWhiteSpace(Line[Index]))
392         Операция — Index++
394       Объявляет — FString Name = Index == Line.Len() ? FString(TEXT("")) : FString(Line.RightChop(Index).Left(MaxSymbolLength));
396       Операция — ++Entry.Module->Stats.Available
397       Вызывает PsymSymbols.Add(FPsymSymbol(FParse::HexNumber64(*Address) + BaseAddress, FParse::HexNumber(*Size), StringAllocator.Store(*Name)))
399     Иначе
399       Если (Command == TEXT("PUBLIC"))
401         Объявляет — FString Address = NextToken(Line, Index);
402         Если (Address == "m")
404           Записывает в Address значение NextToken(Line, Index)
406         Объявляет — FString ParamSize = NextToken(Line, Index);
407         Объявляет — FString Name = NextToken(Line, Index);
409         Операция — ++Entry.Module->Stats.Available
410         Вызывает PsymSymbols.Add(FPsymSymbol(FParse::HexNumber64(*Address) + BaseAddress, FParse::HexNumber(*ParamSize), StringAllocator.Store(*Name)))
412       Иначе
412         Если (Command == TEXT("STACK"))
416         Иначе
416           Если (Command == TEXT("INFO"))
420           Иначе
422             Объявляет — FString Size = NextToken(Line, Index);
423             Объявляет — FString LineNumber = NextToken(Line, Index);
424             Объявляет — FString FileNumber = NextToken(Line, Index);
426             Вызывает PsymSourceLines.Add(FPsymLine(FParse::HexNumber64(*Command) + BaseAddress, FParse::HexNumber(*Size), FCString::Atoi(*LineNumber), FCString::Atoi(*FileNumber)))
```

<a id="sym-987544"></a>

## TraceServices::FPsymResolver::LoadModuleSymbols::__anon64c952520502

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 433 · function

```
TraceServices::FPsymResolver::LoadModuleSymbols::__anon64c952520502(const FPsymSymbol& Left, const FPsymSymbol& Right)
```

Лямбда AST · строки 433–435

```
432 Захват лямбды — []
434 Возвращает Left.Address < Right.Address
```

<a id="sym-987545"></a>

## TraceServices::FPsymResolver::LoadModuleSymbols::__anon64c952520602

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 437 · function

```
TraceServices::FPsymResolver::LoadModuleSymbols::__anon64c952520602(const FPsymLine& Left, const FPsymLine& Right)
```

Лямбда AST · строки 437–439

```
436 Захват лямбды — []
438 Возвращает Left.Address < Right.Address
```

<a id="sym-987546"></a>

## TraceServices::FPsymResolver::ResolveSymbol

Source/Developer/TraceServices/Private/Model/PsymResolver.cpp, строка 472 · function

```
void TraceServices::FPsymResolver::ResolveSymbol(uint64 Address,FResolvedSymbol & Target)
```

AST · строки 472–552

```
474 Объявляет — const ESymbolQueryResult PreviousResult = Target.Result.load();
475 Если (PreviousResult == ESymbolQueryResult::OK)
477   Операция — ++AlreadyResolvedSymbols
478   Завершает вызов без значения
481 Объявляет — const FModuleEntry* Entry = GetModuleForAddress(Address);
482 Если (!Entry)
484   Вызывает UE_LOGF(LogPsymResolver, Warning, "No module mapped to address 0x%llX.", Address)
485   Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::NotLoaded, GUnknownModuleTextPsym, GUnknownModuleTextPsym, GUnknownModuleTextPsym, 0)
491   Вызывает SymbolFilter.Update(Target)
492   Операция — ++NoModuleSymbols
493   Завершает вызов без значения
496 Объявляет — FModule::SymbolStats& ModuleStats = Entry->Module->Stats;
497 Операция — ++ModuleStats.Discovered
499 Если (Entry->Module->Status == EModuleStatus::Loaded)
501   Объявляет — int32 SymbolIndex = Algo::UpperBoundBy(PsymSymbols, Address, &FPsymSymbol::Address) - 1;
502   Если (PsymSymbols.IsValidIndex(SymbolIndex))
504     Объявляет — int32 LineIndex = Algo::UpperBoundBy(PsymSourceLines, Address, &FPsymLine::Address) - 1;
506     Объявляет — int32 LineNumber = 0;
507     Объявляет — const TCHAR* FileName = TEXT("?");
508     Если (PsymSourceLines.IsValidIndex(LineIndex))
510       Записывает в LineNumber значение PsymSourceLines[LineIndex].LineNumber
511       Объявляет — int32 FileIndex = PsymSourceLines[LineIndex].FileIndex;
513       Объявляет — const TCHAR** FileNamePtr = PsymSourceFiles.Find(FileIndex);
514       Если (FileNamePtr)
516         Записывает в FileName значение *FileNamePtr
520     Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::OK, Entry->Name, PsymSymbols[SymbolIndex].Name, FileName, static_cast<uint16>(LineNumber))
526     Вызывает SymbolFilter.Update(Target)
527     Операция — ++ModuleStats.Resolved
529   Иначе
531     Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::NotFound, Entry->Name, GUnknownModuleTextPsym, GUnknownModuleTextPsym, 0)
537     Вызывает SymbolFilter.Update(Target)
538     Операция — ++ModuleStats.Failed
541 Иначе
543   Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::NotLoaded, Entry->Name, GUnknownModuleTextPsym, GUnknownModuleTextPsym, 0)
549   Вызывает SymbolFilter.Update(Target)
550   Операция — ++ModuleStats.Failed
```

<a id="sym-987547"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPsymResolver,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-987548"></a>

## TraceServices::FPsymResolver::FPsymResolver

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 26 · prototype

```
TraceServices::FPsymResolver::FPsymResolver(IAnalysisSession & InSession,IResolvedSymbolFilter & InSymbolFilter)
```

[Разбор связанной реализации](symbols-0988.md#sym-987522)

<a id="sym-987549"></a>

## TraceServices::FPsymResolver::~FPsymResolver

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 27 · prototype

```
TraceServices::FPsymResolver::~FPsymResolver()
```

[Разбор связанной реализации](symbols-0988.md#sym-987523)

<a id="sym-987550"></a>

## TraceServices::FPsymResolver::Start

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 29 · prototype

```
void TraceServices::FPsymResolver::Start()
```

[Разбор связанной реализации](symbols-0988.md#sym-987533)

<a id="sym-987551"></a>

## TraceServices::FPsymResolver::QueueModuleLoad

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 30 · prototype

```
void TraceServices::FPsymResolver::QueueModuleLoad(const uint8 * ImageId,uint32 ImageIdSize,FModule * Module)
```

[Разбор связанной реализации](symbols-0988.md#sym-987524)

<a id="sym-987552"></a>

## TraceServices::FPsymResolver::QueueModuleReload

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 31 · prototype

```
void TraceServices::FPsymResolver::QueueModuleReload(FModule * Module,const TCHAR * Path,TFunction<void (SymbolArray &)> ResolveOnSuccess)
```

[Разбор связанной реализации](symbols-0988.md#sym-987526)

<a id="sym-987553"></a>

## TraceServices::FPsymResolver::QueueSymbolResolve

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 32 · prototype

```
void TraceServices::FPsymResolver::QueueSymbolResolve(uint64 Address,FResolvedSymbol * Symbol)
```

[Разбор связанной реализации](symbols-0988.md#sym-987527)

<a id="sym-987554"></a>

## TraceServices::FPsymResolver::OnAnalysisComplete

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 33 · prototype

```
void TraceServices::FPsymResolver::OnAnalysisComplete()
```

[Разбор связанной реализации](symbols-0988.md#sym-987531)

<a id="sym-987555"></a>

## TraceServices::FPsymResolver::GetStats

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 34 · prototype

```
void TraceServices::FPsymResolver::GetStats(IModuleProvider::FStats * OutStats) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987528)

<a id="sym-987556"></a>

## TraceServices::FPsymResolver::HasFinishedResolving

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 35 · prototype

```
bool TraceServices::FPsymResolver::HasFinishedResolving() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987529)

<a id="sym-987557"></a>

## TraceServices::FPsymResolver::EnumerateSymbolSearchPaths

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 36 · prototype

```
void TraceServices::FPsymResolver::EnumerateSymbolSearchPaths(TFunctionRef<void (FStringView Path)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987530)

<a id="sym-987558"></a>

## TraceServices::FPsymResolver::Run

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 66 · prototype

```
uint32 TraceServices::FPsymResolver::Run()
```

[Разбор связанной реализации](symbols-0988.md#sym-987532)

<a id="sym-987559"></a>

## TraceServices::FPsymResolver::Stop

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 67 · prototype

```
void TraceServices::FPsymResolver::Stop()
```

[Разбор связанной реализации](symbols-0988.md#sym-987534)

<a id="sym-987560"></a>

## TraceServices::FPsymResolver::UpdateResolvedSymbol

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 68 · prototype

```
void TraceServices::FPsymResolver::UpdateResolvedSymbol(FResolvedSymbol & Symbol,ESymbolQueryResult Result,const TCHAR * Module,const TCHAR * Name,const TCHAR * File,uint16 Line)
```

[Разбор связанной реализации](symbols-0988.md#sym-987535)

<a id="sym-987561"></a>

## TraceServices::FPsymResolver::ResolveSymbol

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 70 · prototype

```
void TraceServices::FPsymResolver::ResolveSymbol(uint64 Address,FResolvedSymbol & Target)
```

[Разбор связанной реализации](symbols-0988.md#sym-987546)

<a id="sym-987562"></a>

## TraceServices::FPsymResolver::LoadModuleSymbols

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 71 · prototype

```
void TraceServices::FPsymResolver::LoadModuleSymbols(const FModule * Module,const TCHAR * Path,const TArrayView<const uint8> ImageId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987542)

<a id="sym-987563"></a>

## TraceServices::FPsymResolver::GetEntryForModule

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 72 · prototype

```
const FModuleEntry * TraceServices::FPsymResolver::GetEntryForModule(const FModule * Module) const
```

Реализация для этой записи пока не установлена.

<a id="sym-987564"></a>

## TraceServices::FPsymResolver::GetModuleForAddress

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 73 · prototype

```
const FModuleEntry * TraceServices::FPsymResolver::GetModuleForAddress(uint64 Address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-987565"></a>

## TraceServices::FPsymResolver::FPsymSymbol::FPsymSymbol

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 103 · function

```
TraceServices::FPsymResolver::FPsymSymbol::FPsymSymbol(uint64 InAddress,uint32 InSize,const TCHAR * InName)
```

AST · строки 103–107

```
104 Инициализирует — : Address(InAddress) , Size(InSize) , Name(InName)
107 Пустое тело функции.
```

<a id="sym-987566"></a>

## TraceServices::FPsymResolver::FPsymLine::FPsymLine

Source/Developer/TraceServices/Private/Model/PsymResolver.h, строка 116 · function

```
TraceServices::FPsymResolver::FPsymLine::FPsymLine(uint64 InAddress,uint32 InSize,int32 InLineNumber,int32 InFileIndex)
```

AST · строки 116–121

```
117 Инициализирует — : Address(InAddress) , Size(InSize) , LineNumber(InLineNumber) , FileIndex(InFileIndex)
121 Пустое тело функции.
```

<a id="sym-987567"></a>

## TraceServices::FRegionTimeline::GetCategoryName

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 25 · function

```
const TCHAR * TraceServices::FRegionTimeline::GetCategoryName() const
```

AST · строки 25–29

```
27 Вызывает Provider.ReadAccessCheck()
28 Возвращает Category ? Category->Name : nullptr
```

<a id="sym-987568"></a>

## TraceServices::FRegionTimeline::GetCategory

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 33 · function

```
const FRegionCategory * TraceServices::FRegionTimeline::GetCategory() const
```

AST · строки 33–37

```
35 Вызывает Provider.ReadAccessCheck()
36 Возвращает Category
```

<a id="sym-987569"></a>

## TraceServices::FRegionTimeline::GetLaneCount

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 41 · function

```
int32 TraceServices::FRegionTimeline::GetLaneCount() const
```

AST · строки 41–45

```
43 Вызывает Provider.ReadAccessCheck()
44 Возвращает Lanes.Num()
```

<a id="sym-987570"></a>

## TraceServices::FRegionTimeline::GetLane

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 49 · function

```
const FRegionLane * TraceServices::FRegionTimeline::GetLane(int32 Index) const
```

AST · строки 49–58

```
51 Вызывает Provider.ReadAccessCheck()
53 Если (Index >= 0 && Index < Lanes.Num())
55   Возвращает &(Lanes[Index])
57 Возвращает nullptr
```

<a id="sym-987571"></a>

## TraceServices::FRegionTimeline::EnumerateRegions

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 62 · function

```
bool TraceServices::FRegionTimeline::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

AST · строки 62–115

```
65 Вызывает Provider.ReadAccessCheck()
67 Если (IntervalStart > IntervalEnd)
69   Возвращает false
72 Объявляет — TArray<FLaneEnumeration> SearchLanes;
73 Перебор — for (const FRegionLane& Lane: Lanes)
75   Объявляет — const FInt32Interval OverlapRange = GetElementRangeOverlappingGivenRange<FTimeRegion>(Lane.Regions, IntervalStart, IntervalEnd, [](const FTimeRegion& r) { return r.BeginTime; }, [](const FTimeRegion& r) { return r.EndTime; });
79   Если (OverlapRange.Min != -1 && OverlapRange.Size() >= 0)
81     Объявляет — FLaneEnumeration EnumLane = { Lane, OverlapRange.Min, OverlapRange.Max };
82     Вызывает SearchLanes.Add(EnumLane)
86 Вызывает SearchLanes.Heapify([](const FLaneEnumeration& A, const FLaneEnumeration& B) { return A < B; })
91 Цикл с условием — while (SearchLanes.Num() > 0)
93   Объявляет — FLaneEnumeration& TopLane = SearchLanes.HeapTop();
95   Если (!Callback(TopLane.Lane.Regions[TopLane.IntervalStart]))
97     Возвращает false
100   Если (TopLane.IntervalStart >= TopLane.IntervalEnd)
102     Вызывает SearchLanes.HeapPopDiscard()
104   Иначе
106     Операция — TopLane.IntervalStart++
107     Вызывает SearchLanes.Heapify([](const FLaneEnumeration& A, const FLaneEnumeration& B) { return A < B; })
114 Возвращает true
```

<a id="sym-987572"></a>

## TraceServices::FRegionTimeline::EnumerateRegions::__anone8fb930e0102

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 76 · function

```
TraceServices::FRegionTimeline::EnumerateRegions::__anone8fb930e0102(const FTimeRegion& r)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Возвращает r.BeginTime
```

<a id="sym-987573"></a>

## TraceServices::FRegionTimeline::EnumerateRegions::__anone8fb930e0202

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 77 · function

```
TraceServices::FRegionTimeline::EnumerateRegions::__anone8fb930e0202(const FTimeRegion& r)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Возвращает r.EndTime
```

<a id="sym-987574"></a>

## TraceServices::FRegionTimeline::EnumerateRegions::__anone8fb930e0302

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 87 · function

```
TraceServices::FRegionTimeline::EnumerateRegions::__anone8fb930e0302(const FLaneEnumeration& A, const FLaneEnumeration& B)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — []
88 Возвращает A < B
```

<a id="sym-987575"></a>

## TraceServices::FRegionTimeline::EnumerateRegions::__anone8fb930e0402

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 108 · function

```
TraceServices::FRegionTimeline::EnumerateRegions::__anone8fb930e0402(const FLaneEnumeration& A, const FLaneEnumeration& B)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — []
109 Возвращает A < B
```

<a id="sym-987576"></a>

## TraceServices::FRegionTimeline::EnumerateRegionsBackwards

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 119 · function

```
bool TraceServices::FRegionTimeline::EnumerateRegionsBackwards(double IntervalEnd,double IntervalStart,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

AST · строки 119–172

```
122 Вызывает Provider.ReadAccessCheck()
124 Если (IntervalStart > IntervalEnd)
126   Возвращает false
129 Объявляет — TArray<FLaneEnumeration> SearchLanes;
130 Перебор — for (const FRegionLane& Lane: Lanes)
132   Объявляет — const FInt32Interval OverlapRange = GetElementRangeOverlappingGivenRange<FTimeRegion>(Lane.Regions, IntervalStart, IntervalEnd, [](const FTimeRegion& r) { return r.BeginTime; }, [](const FTimeRegion& r) { return r.EndTime; });
136   Если (OverlapRange.Min != -1 && OverlapRange.Size() >= 0)
138     Объявляет — FLaneEnumeration EnumLane = { Lane, OverlapRange.Min, OverlapRange.Max };
139     Вызывает SearchLanes.Add(EnumLane)
143 Вызывает SearchLanes.Heapify([](const FLaneEnumeration& A, const FLaneEnumeration& B) { return A > B; })
148 Цикл с условием — while (SearchLanes.Num() > 0)
150   Объявляет — FLaneEnumeration& TopLane = SearchLanes.HeapTop();
152   Если (!Callback(TopLane.Lane.Regions[TopLane.IntervalEnd]))
154     Возвращает false
157   Если (TopLane.IntervalEnd <= TopLane.IntervalStart)
159     Вызывает SearchLanes.HeapPopDiscard()
161   Иначе
163     Операция — TopLane.IntervalEnd--
164     Вызывает SearchLanes.Heapify([](const FLaneEnumeration& A, const FLaneEnumeration& B) { return A > B; })
171 Возвращает true
```

<a id="sym-987577"></a>

## TraceServices::FRegionTimeline::EnumerateRegionsBackwards::__anone8fb930e0502

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 133 · function

```
TraceServices::FRegionTimeline::EnumerateRegionsBackwards::__anone8fb930e0502(const FTimeRegion& r)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — []
133 Возвращает r.BeginTime
```

<a id="sym-987578"></a>

## TraceServices::FRegionTimeline::EnumerateRegionsBackwards::__anone8fb930e0602

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 134 · function

```
TraceServices::FRegionTimeline::EnumerateRegionsBackwards::__anone8fb930e0602(const FTimeRegion& r)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Возвращает r.EndTime
```

<a id="sym-987579"></a>

## TraceServices::FRegionTimeline::EnumerateRegionsBackwards::__anone8fb930e0702

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 144 · function

```
TraceServices::FRegionTimeline::EnumerateRegionsBackwards::__anone8fb930e0702(const FLaneEnumeration& A, const FLaneEnumeration& B)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Возвращает A > B
```

<a id="sym-987580"></a>

## TraceServices::FRegionTimeline::EnumerateRegionsBackwards::__anone8fb930e0802

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 165 · function

```
TraceServices::FRegionTimeline::EnumerateRegionsBackwards::__anone8fb930e0802(const FLaneEnumeration& A, const FLaneEnumeration& B)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — []
166 Возвращает A > B
```

<a id="sym-987581"></a>

## TraceServices::FRegionTimeline::EnumerateLanes

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 176 · function

```
void TraceServices::FRegionTimeline::EnumerateLanes(TFunctionRef<void (const FRegionLane &,const int32)> Callback) const
```

AST · строки 176–184

```
178 Вызывает Provider.ReadAccessCheck()
180 Цикл — for (int32 LaneIndex = 0; LaneIndex < Lanes.Num(); ++LaneIndex)
182   Вызывает Callback(Lanes[LaneIndex], LaneIndex)
```

<a id="sym-987582"></a>

## TraceServices::FRegionTimeline::InsertNewRegion

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 188 · function

```
FTimeRegion * TraceServices::FRegionTimeline::InsertNewRegion(const FRegionTimerImpl & Timer,double BeginTime,uint64 Id)
```

AST с фрагментами · строки 188–212

```
190 Вызывает Provider.EditAccessCheck()
192 Объявляет — FTimeRegion Region;
193 Записывает в Region.Timer значение &Timer
194 Записывает в Region.BeginTime значение BeginTime
195 Записывает в Region.Id значение Id
196 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Region.Text = Timer.Name;
198 Записывает в Region.Category значение Timer.Category ? Timer.Category->Name : nullptr
199 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Region.Depth = CalculateRegionDepth(Region);
202 Если (Region.Depth == Lanes.Num())
204   Вызывает Lanes.Emplace(Session.GetLinearAllocator())
206 Объявляет — FRegionLane& NewLane = Lanes[Region.Depth];
207 Вызывает NewLane.Regions.EmplaceBack(Region)
209 Объявляет — FTimeRegion* NewOpenRegion = &(Lanes[Region.Depth].Regions.Last());
211 Возвращает NewOpenRegion
```

<a id="sym-987583"></a>

## TraceServices::FRegionTimeline::CalculateRegionDepth

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 214 · function

```
int32 TraceServices::FRegionTimeline::CalculateRegionDepth(const FTimeRegion & Region) const
```

AST · строки 214–238

```
216 Объявляет — constexpr int32 DepthLimit = 100;
217 Объявляет — int32 NewDepth = 0;
220 Цикл с условием — while (NewDepth < DepthLimit)
222   Если (!Lanes.IsValidIndex(NewDepth))
224     Выходит из ближайшего цикла или switch — break;
227   Объявляет — const FTimeRegion& LastRegion = Lanes[NewDepth].Regions.Last();
228   Если (LastRegion.EndTime <= Region.BeginTime)
230     Выходит из ближайшего цикла или switch — break;
232   Операция — NewDepth++
235 Вызывает ensureMsgf(NewDepth < DepthLimit, TEXT("Regions are nested too deep."))
237 Возвращает NewDepth
```

<a id="sym-987584"></a>

## TraceServices::FRegionProvider::FRegionProvider

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 245 · function

```
TraceServices::FRegionProvider::FRegionProvider(IAnalysisSession & InSession)
```

AST · строки 245–251

```
246 Инициализирует — : Session(InSession) , Categories(InSession.GetLinearAllocator(), 1024) , Timers(InSession.GetLinearAllocator(), 1024) , AllRegionsTimeline(*this, InSession, nullptr)
250 Пустое тело функции.
```

<a id="sym-987585"></a>

## TraceServices::FRegionProvider::EnumerateCategories

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 255 · function

```
bool TraceServices::FRegionProvider::EnumerateCategories(TFunctionRef<bool (const FRegionCategory &)> Callback) const
```

AST · строки 255–271

```
257 Вызывает ReadAccessCheck()
259 Объявляет — auto CategoryIterator = Categories.GetIterator();
260 Объявляет — const FRegionCategory* Category = CategoryIterator.GetCurrentItem();
261 Цикл с условием — while (Category)
263   Если (!Callback(*Category))
265     Возвращает false
267   Записывает в Category значение CategoryIterator.NextItem()
270 Возвращает true
```

<a id="sym-987586"></a>

## TraceServices::FRegionProvider::EnumerateTimers

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 275 · function

```
bool TraceServices::FRegionProvider::EnumerateTimers(TFunctionRef<bool (const FRegionTimer &)> Callback) const
```

AST · строки 275–291

```
277 Вызывает ReadAccessCheck()
279 Объявляет — auto TimerIterator = Timers.GetIterator();
280 Объявляет — const FRegionTimer* Timer = TimerIterator.GetCurrentItem();
281 Цикл с условием — while (Timer)
283   Если (!Callback(*Timer))
285     Возвращает false
287   Записывает в Timer значение TimerIterator.NextItem()
290 Возвращает true
```

<a id="sym-987587"></a>

## TraceServices::FRegionProvider::EnumerateTimelinesByCategory

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 295 · function

```
void TraceServices::FRegionProvider::EnumerateTimelinesByCategory(TFunctionRef<void (const IRegionTimeline &,const TCHAR *)> Callback) const
```

AST · строки 295–306

```
297 Вызывает ReadAccessCheck()
299 Объявляет — auto CategoryIterator = Categories.GetIterator();
300 Объявляет — const FRegionCategoryImpl* Category = CategoryIterator.GetCurrentItem();
301 Цикл с условием — while (Category)
303   Вызывает Callback(Category->Timeline, Category->Name)
304   Записывает в Category значение CategoryIterator.NextItem()
```

<a id="sym-987588"></a>

## TraceServices::FRegionProvider::GetDefaultTimeline

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 310 · function

```
const IRegionTimeline & TraceServices::FRegionProvider::GetDefaultTimeline() const
```

Границы Ctags · строки 310–315

```
312 Вызывает ReadAccessCheck()
314 Возвращает AllRegionsTimeline
```

<a id="sym-987589"></a>

## TraceServices::FRegionProvider::GetTimelineForCategory

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 319 · function

```
const IRegionTimeline * TraceServices::FRegionProvider::GetTimelineForCategory(const TCHAR * CategoryName) const
```

AST · строки 319–335

```
321 Вызывает ReadAccessCheck()
323 Если (!CategoryName)
325   Возвращает &AllRegionsTimeline
328 Объявляет — FRegionCategoryImpl* const* FoundCategory = CategoriesByName.Find(CategoryName);
329 Если (FoundCategory)
331   Возвращает &(*FoundCategory)->Timeline
334 Возвращает nullptr
```

<a id="sym-987590"></a>

## TraceServices::FRegionProvider::GetRegionCount

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 339 · function

```
uint64 TraceServices::FRegionProvider::GetRegionCount() const
```

AST · строки 339–346

```
341 Вызывает ReadAccessCheck()
343 Объявляет — uint64 RegionCount = 0;
344 Вызывает AllRegionsTimeline.EnumerateLanes([&RegionCount](const FRegionLane& Lane, const int32 Index) { RegionCount += Lane.Num(); })
345 Возвращает RegionCount
```

<a id="sym-987591"></a>

## TraceServices::FRegionProvider::GetRegionCount::__anone8fb930e0902

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 344 · function

```
TraceServices::FRegionProvider::GetRegionCount::__anone8fb930e0902(const FRegionLane& Lane, const int32 Index)
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [&RegionCount]
344 Обновляет RegionCount операцией += с Lane.Num()
```

<a id="sym-987592"></a>

## TraceServices::FRegionProvider::GetLane

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 350 · function

```
const FRegionLane * TraceServices::FRegionProvider::GetLane(int32 index) const
```

AST · строки 350–355

```
352 Вызывает ReadAccessCheck()
354 Возвращает AllRegionsTimeline.GetLane(index)
```

<a id="sym-987593"></a>

## TraceServices::FRegionProvider::GetOrAddRegionCategory

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 359 · function

```
FRegionCategoryImpl & TraceServices::FRegionProvider::GetOrAddRegionCategory(const TCHAR * CategoryName)
```

Границы Ctags · строки 359–374

```
361 Вызывает check(CategoryName)
363 Объявляет — FRegionCategoryImpl** FoundCategory = CategoriesByName.Find(CategoryName);
364 Если (FoundCategory)
366   Возвращает **FoundCategory
369 Объявляет — FRegionCategoryImpl& Category = Categories.EmplaceBack(*this, Session);
370 Записывает в Category.Name значение CategoryName
371 Вызывает CategoriesByName.Add(CategoryName, &Category)
373 Возвращает Category
```

<a id="sym-987594"></a>

## TraceServices::FRegionProvider::GetOrAddRegionTimer

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 378 · function

```
FRegionTimerImpl & TraceServices::FRegionProvider::GetOrAddRegionTimer(const TCHAR * TimerName,const FRegionCategory * Category)
```

Границы Ctags · строки 378–394

```
380 Вызывает check(TimerName)
382 Объявляет — FRegionTimerImpl** FoundTimer = TimersByName.Find(TimerName);
383 Если (FoundTimer)
385   Возвращает **FoundTimer
388 Объявляет — FRegionTimerImpl& Timer = Timers.EmplaceBack();
389 Записывает в Timer.Name значение TimerName
390 Записывает в Timer.Category значение Category
391 Вызывает TimersByName.Add(TimerName, &Timer)
393 Возвращает Timer
```

<a id="sym-987595"></a>

## TraceServices::FRegionProvider::AddRegionToTimelines

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 398 · function

```
FRegionProvider::FOpenRegions TraceServices::FRegionProvider::AddRegionToTimelines(double BeginTime,const TCHAR * Name,uint64 Id,const TCHAR * CategoryName)
```

AST · строки 398–417

```
400 Объявляет — const TCHAR* StoredCategoryName = CategoryName ? Session.StoreString(CategoryName) : UncategorizedName;
401 Объявляет — FRegionCategoryImpl& Category = GetOrAddRegionCategory(StoredCategoryName);
403 Объявляет — const TCHAR* StoredName = Session.StoreString(Name);
404 Объявляет — FRegionTimerImpl& Timer = GetOrAddRegionTimer(StoredName, &Category);
406 Объявляет — FOpenRegions OpenRegions;
409 Записывает в OpenRegions.Region значение AllRegionsTimeline.InsertNewRegion(Timer, BeginTime, Id)
410 Вызывает check(OpenRegions.Region)
413 Записывает в OpenRegions.CategoryRegion значение Category.Timeline.InsertNewRegion(Timer, BeginTime, Id)
414 Вызывает check(OpenRegions.CategoryRegion)
416 Возвращает OpenRegions
```

<a id="sym-987596"></a>

## TraceServices::FRegionProvider::AppendRegionBegin

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 421 · function

```
void TraceServices::FRegionProvider::AppendRegionBegin(const TCHAR * Name,double Time,const TCHAR * CategoryName)
```

AST с фрагментами · строки 421–446

```
423 Вызывает EditAccessCheck()
425 Вызывает check(Name)
427 Объявляет — FOpenRegions* FoundOpenRegions = OpenRegionsByName.Find(Name);
429 Если (FoundOpenRegions)
431   Операция — ++NumWarnings
432   Если (NumWarnings <= MaxWarningMessages)
434     Вызывает UE_LOGF(LogTraceServices, Warning, "[Regions] A region begin event (BeginTime=%f, Name=\"%ls\", Category=\"%ls\") was encountered while a region with same name is already open.", Time, Name, CategoryName ? CategoryName : TEXT(""))
439   Вызывает AppendRegionEnd(Name, Time)
442 Объявляет — FOpenRegions OpenRegions = AddRegionToTimelines(Time, Name, 0, CategoryName);
443 Вызывает OpenRegionsByName.Add(OpenRegions.Region->Timer->Name, OpenRegions)
445 Операция — UpdateCounter++
```

<a id="sym-987597"></a>

## TraceServices::FRegionProvider::AppendRegionBeginWithId

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 450 · function

```
void TraceServices::FRegionProvider::AppendRegionBeginWithId(const TCHAR * Name,uint64 Id,double Time,const TCHAR * CategoryName)
```

AST с фрагментами · строки 450–475

```
452 Вызывает EditAccessCheck()
454 Вызывает check(Name && Id)
456 Объявляет — FOpenRegions* FoundOpenRegions = OpenRegionsById.Find(Id);
458 Если (FoundOpenRegions)
460   Операция — ++NumWarnings
461   Если (NumWarnings <= MaxWarningMessages)
463     Вызывает UE_LOGF(LogTraceServices, Warning, "[Regions] A region begin event (BeginTime=%f, Id=%llu, Name=\"%ls\", Category=\"%ls\") was encountered while a region with same name is already open.", Time, Id, Name, CategoryName ? CategoryName : TEXT(""))
468   Вызывает AppendRegionEndWithId(Id, Time)
471 Объявляет — FOpenRegions OpenRegions = AddRegionToTimelines(Time, Name, Id, CategoryName);
472 Вызывает OpenRegionsById.Add(Id, OpenRegions)
474 Операция — UpdateCounter++
```

<a id="sym-987598"></a>

## TraceServices::FRegionProvider::AppendRegionEnd

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 479 · function

```
void TraceServices::FRegionProvider::AppendRegionEnd(const TCHAR * Name,double Time)
```

AST с фрагментами · строки 479–508

```
481 Вызывает EditAccessCheck()
483 Вызывает check(Name)
484 Объявляет — FOpenRegions* OpenRegionsPos = OpenRegionsByName.Find(Name);
486 Если (!OpenRegionsPos)
488   Операция — ++NumWarnings
489   Если (NumWarnings <= MaxWarningMessages)
491     Вызывает UE_LOGF(LogTraceServices, Warning, "[Regions] A region end event (EndTime=%f, Name=\"%ls\") was encountered without having seen a matching region begin event first.", Time, Name)
494   Вызывает AppendRegionBegin(Name, Time)
495   Записывает в OpenRegionsPos значение OpenRegionsByName.Find(Name)
496   Вызывает check(OpenRegionsPos)
499 Вызывает check(OpenRegionsPos->Region)
500 Записывает в OpenRegionsPos->Region->EndTime значение Time
502 Вызывает check(OpenRegionsPos->CategoryRegion)
503 Записывает в OpenRegionsPos->CategoryRegion->EndTime значение Time
505 Вызывает OpenRegionsByName.Remove(Name)
507 Операция — UpdateCounter++
```

<a id="sym-987599"></a>

## TraceServices::FRegionProvider::AppendRegionEndWithId

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 512 · function

```
void TraceServices::FRegionProvider::AppendRegionEndWithId(uint64 Id,double Time)
```

AST с фрагментами · строки 512–553

```
514 Вызывает EditAccessCheck()
516 Если (!Id)
518   Операция — ++NumWarnings
519   Если (NumWarnings <= MaxWarningMessages)
521     Вызывает UE_LOGF(LogTraceServices, Warning, "[Regions] A region end event with id 0 was encountered, ignoring (EndTime=%f.", Time)
523   Завершает вызов без значения
526 Объявляет — FOpenRegions* OpenRegionsPos = OpenRegionsById.Find(Id);
528 Если (!OpenRegionsPos)
530   Операция — ++NumWarnings
531   Если (NumWarnings <= MaxWarningMessages)
533     Вызывает UE_LOGF(LogTraceServices, Warning, "[Regions] A region end event (EndTime=%f, Id=%llu) was encountered without having seen a matching region begin event first.", Time, Id)
538   Объявляет — FString GeneratedName = FString::Printf(TEXT("Unknown Region (missing begin, Id=%llu)"), Id);
539   Вызывает AppendRegionBeginWithId(*GeneratedName, Id, Time)
540   Записывает в OpenRegionsPos значение OpenRegionsById.Find(Id)
541   Вызывает check(OpenRegionsPos)
544 Вызывает check(OpenRegionsPos->Region)
545 Записывает в OpenRegionsPos->Region->EndTime значение Time
547 Вызывает check(OpenRegionsPos->CategoryRegion)
548 Записывает в OpenRegionsPos->CategoryRegion->EndTime значение Time
550 Вызывает OpenRegionsById.Remove(Id)
552 Операция — UpdateCounter++
```

<a id="sym-987600"></a>

## TraceServices::FRegionProvider::OnAnalysisSessionEnded

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 557 · function

```
void TraceServices::FRegionProvider::OnAnalysisSessionEnded()
```

AST · строки 557–591

```
559 Вызывает EditAccessCheck()
561 Объявляет — auto PrintOpenRegionMessage = [this](const auto& KV) { ++NumWarnings; if (NumWarnings <= MaxWarningMessages) { check(KV.Value.Region); const FTimeRegion& Region = *KV.Value.Region; check(Region.Timer && Region.Timer->Name); UE_LOGF(LogTraceServices, Warning, "[Regions] A region (BeginTime=%f, Id=%llu, Name=\"%ls\", Category=\"%ls\") was never closed.", Region.BeginTime, Region.Id, Region.Timer->Name, Region.Timer->Category && Region.Timer->Category->Name ? Region.Timer->Category->Name : TEXT("")); } };
576 Вызывает Algo::ForEach(OpenRegionsById, PrintOpenRegionMessage)
577 Вызывает Algo::ForEach(OpenRegionsByName, PrintOpenRegionMessage)
579 Если (NumWarnings > 0)
581   Вызывает UE_LOGF(LogTraceServices, Warning, "[Regions] %u warnings", NumWarnings)
583 Если (NumErrors > 0)
585   Вызывает UE_LOGF(LogTraceServices, Error, "[Regions] %u errors", NumErrors)
588 Объявляет — const uint64 TotalRegionCount = GetRegionCount();
589 Вызывает UE_LOGF(LogTraceServices, Log, "[Regions] Analysis completed (%llu timers, %llu categories, %llu timing regions, %d lanes).", Timers.Num(), Categories.Num(), TotalRegionCount, AllRegionsTimeline.Lanes.Num())
```

<a id="sym-987601"></a>

## TraceServices::FRegionProvider::OnAnalysisSessionEnded::__anone8fb930e0a02

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 562 · function

```
TraceServices::FRegionProvider::OnAnalysisSessionEnded::__anone8fb930e0a02(const auto& KV)
```

Лямбда AST · строки 562–575

```
561 Захват лямбды — [this]
563 Операция — ++NumWarnings
564 Если (NumWarnings <= MaxWarningMessages)
566   Вызывает check(KV.Value.Region)
567   Объявляет — const FTimeRegion& Region = *KV.Value.Region;
568   Вызывает check(Region.Timer && Region.Timer->Name)
569   Вызывает UE_LOGF(LogTraceServices, Warning, "[Regions] A region (BeginTime=%f, Id=%llu, Name=\"%ls\", Category=\"%ls\") was never closed.", Region.BeginTime, Region.Id, Region.Timer->Name, Region.Timer->Category && Region.Timer->Category->Name ? Region.Timer->Category->Name : TEXT(""))
```

<a id="sym-987602"></a>

## TraceServices::FRegionProvider::EnumerateLanes

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 595 · function

```
void TraceServices::FRegionProvider::EnumerateLanes(TFunctionRef<void (const FRegionLane &,int32)> Callback) const
```

AST · строки 595–599

```
597 Вызывает ReadAccessCheck()
598 Вызывает AllRegionsTimeline.EnumerateLanes(Callback)
```

<a id="sym-987603"></a>

## TraceServices::FRegionProvider::EnumerateRegions

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 603 · function

```
bool TraceServices::FRegionProvider::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

AST · строки 603–607

```
605 Вызывает ReadAccessCheck()
606 Возвращает AllRegionsTimeline.EnumerateRegions(IntervalStart, IntervalEnd, Callback)
```

<a id="sym-987604"></a>

## TraceServices::FRegionLane::EnumerateRegions

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 613 · function

```
bool TraceServices::FRegionLane::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

AST · строки 613–633

```
615 Объявляет — const FInt32Interval OverlapRange = GetElementRangeOverlappingGivenRange<FTimeRegion>(Regions, IntervalStart, IntervalEnd, [](const FTimeRegion& r) { return r.BeginTime; }, [](const FTimeRegion& r) { return r.EndTime; });
619 Если (OverlapRange.Min == -1)
621   Возвращает true
624 Цикл — for (int32 Index = OverlapRange.Min; Index <= OverlapRange.Max; ++Index)
626   Если (!Callback(Regions[Index]))
628     Возвращает false
632 Возвращает true
```

<a id="sym-987605"></a>

## TraceServices::FRegionLane::EnumerateRegions::__anone8fb930e0b02

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 616 · function

```
TraceServices::FRegionLane::EnumerateRegions::__anone8fb930e0b02(const FTimeRegion& r)
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — []
616 Возвращает r.BeginTime
```

<a id="sym-987606"></a>

## TraceServices::FRegionLane::EnumerateRegions::__anone8fb930e0c02

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 617 · function

```
TraceServices::FRegionLane::EnumerateRegions::__anone8fb930e0c02(const FTimeRegion& r)
```

Лямбда AST · строки 617–617

```
617 Захват лямбды — []
617 Возвращает r.EndTime
```

<a id="sym-987607"></a>

## TraceServices::FRegionLane::EnumerateRegionsBackwards

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 637 · function

```
bool TraceServices::FRegionLane::EnumerateRegionsBackwards(double IntervalEnd,double IntervalStart,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

AST · строки 637–657

```
639 Объявляет — const FInt32Interval OverlapRange = GetElementRangeOverlappingGivenRange<FTimeRegion>(Regions, IntervalStart, IntervalEnd, [](const FTimeRegion& r) { return r.BeginTime; }, [](const FTimeRegion& r) { return r.EndTime; });
643 Если (OverlapRange.Min == -1)
645   Возвращает true
648 Цикл — for (int32 Index = OverlapRange.Max; Index >= OverlapRange.Min; --Index)
650   Если (!Callback(Regions[Index]))
652     Возвращает false
656 Возвращает true
```

<a id="sym-987608"></a>

## TraceServices::FRegionLane::EnumerateRegionsBackwards::__anone8fb930e0d02

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 640 · function

```
TraceServices::FRegionLane::EnumerateRegionsBackwards::__anone8fb930e0d02(const FTimeRegion& r)
```

Лямбда AST · строки 640–640

```
640 Захват лямбды — []
640 Возвращает r.BeginTime
```

<a id="sym-987609"></a>

## TraceServices::FRegionLane::EnumerateRegionsBackwards::__anone8fb930e0e02

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 641 · function

```
TraceServices::FRegionLane::EnumerateRegionsBackwards::__anone8fb930e0e02(const FTimeRegion& r)
```

Лямбда AST · строки 641–641

```
641 Захват лямбды — []
641 Возвращает r.EndTime
```

<a id="sym-987610"></a>

## TraceServices::GetRegionProviderName

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 662 · function

```
FName TraceServices::GetRegionProviderName()
```

AST · строки 662–666

```
664 Объявляет — static const FName Name("RegionProvider");
665 Возвращает Name
```

<a id="sym-987611"></a>

## TraceServices::ReadRegionProvider

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 670 · function

```
const IRegionProvider & TraceServices::ReadRegionProvider(const IAnalysisSession & Session)
```

Границы Ctags · строки 670–673

```
672 Возвращает *Session.ReadProvider<IRegionProvider>(GetRegionProviderName())
```

<a id="sym-987612"></a>

## TraceServices::EditRegionProvider

Source/Developer/TraceServices/Private/Model/Regions.cpp, строка 677 · function

```
IEditableRegionProvider & TraceServices::EditRegionProvider(IAnalysisSession & Session)
```

Границы Ctags · строки 677–680

```
679 Возвращает *Session.EditProvider<IEditableRegionProvider>(GetRegionProviderName())
```

<a id="sym-987613"></a>

## TraceServices::FRegionTimeline::~FRegionTimeline

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 29 · prototype

```
TraceServices::FRegionTimeline::~FRegionTimeline()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987614"></a>

## TraceServices::FRegionTimeline::FRegionTimeline

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 31 · function

```
TraceServices::FRegionTimeline::FRegionTimeline(FRegionProvider & InProvider,IAnalysisSession & InSession,const FRegionCategoryImpl * InCategory)
```

AST · строки 31–35

```
32 Инициализирует — : Provider(InProvider) , Session(InSession) , Category(InCategory)
35 Пустое тело функции.
```

<a id="sym-987615"></a>

## TraceServices::FRegionTimeline::GetCategoryName

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 40 · prototype

```
const TCHAR * TraceServices::FRegionTimeline::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987567)

Комментарий исходника

```
@return the category name of this timeline if filtered or nullptr
```

<a id="sym-987616"></a>

## TraceServices::FRegionTimeline::GetCategory

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 45 · prototype

```
const FRegionCategory * TraceServices::FRegionTimeline::GetCategory() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987568)

Комментарий исходника

```
@return the category of this timeline if filtered or nullptr
```

<a id="sym-987617"></a>

## TraceServices::FRegionTimeline::GetLaneCount

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 50 · prototype

```
int32 TraceServices::FRegionTimeline::GetLaneCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987569)

Комментарий исходника

```
@return the number of lanes
```

<a id="sym-987618"></a>

## TraceServices::FRegionTimeline::GetLane

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 57 · prototype

```
const FRegionLane * TraceServices::FRegionTimeline::GetLane(int32 Index) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987570)

Комментарий исходника

```
Direct access to a certain lane at a given index/depth.
The pointer is valid only in the current read scope.
@return a pointer to the lane at the specified depth index or nullptr if Index is invalid
```

<a id="sym-987619"></a>

## TraceServices::FRegionTimeline::EnumerateRegions

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 65 · prototype

```
bool TraceServices::FRegionTimeline::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987571)

Комментарий исходника

```
Enumerates all regions that overlap a certain time interval. Will enumerate by depth but does not expose lanes.

@param Callback a callback called for each region. Return false to abort iteration.
@returns true if the enumeration finished, false if it was aborted by the callback returning false
```

<a id="sym-987620"></a>

## TraceServices::FRegionTimeline::EnumerateRegionsBackwards

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 73 · prototype

```
bool TraceServices::FRegionTimeline::EnumerateRegionsBackwards(double IntervalEnd,double IntervalStart,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987576)

Комментарий исходника

```
Enumerates all regions that overlap a certain time interval in reverse. Will enumerate by depth but does not expose lanes.

@param Callback a callback called for each region. Return false to abort iteration.
@returns true if the enumeration finished, false if it was aborted by the callback returning false
```

<a id="sym-987621"></a>

## TraceServices::FRegionTimeline::EnumerateLanes

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 78 · prototype

```
void TraceServices::FRegionTimeline::EnumerateLanes(TFunctionRef<void (const FRegionLane &,const int32)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987581)

Комментарий исходника

```
Will call Callback(Lane, Depth) for each lane in order.
```

<a id="sym-987622"></a>

## TraceServices::FRegionTimeline::InsertNewRegion

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 86 · prototype

```
FTimeRegion * TraceServices::FRegionTimeline::InsertNewRegion(const FRegionTimerImpl & Timer,double BeginTime,uint64 Id)
```

[Разбор связанной реализации](symbols-0988.md#sym-987582)

Комментарий исходника

```
Inserts a new Region into the stack, returns the created Region to allow the update of the region end time when it closes.
```

<a id="sym-987623"></a>

## TraceServices::FRegionTimeline::CalculateRegionDepth

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 91 · prototype

```
int32 TraceServices::FRegionTimeline::CalculateRegionDepth(const FTimeRegion & Item) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987583)

Комментарий исходника

```
Update the depth member of a region to allow overlapping regions to be displayed on separate lanes.
```

<a id="sym-987624"></a>

## TraceServices::FRegionCategoryImpl::FRegionCategoryImpl

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 109 · function

```
TraceServices::FRegionCategoryImpl::FRegionCategoryImpl(FRegionProvider & InProvider,IAnalysisSession & InSession)
```

AST · строки 109–112

```
110 Инициализирует — : Timeline(InProvider, InSession, this)
111 Пустое тело функции.
```

<a id="sym-987625"></a>

## TraceServices::FRegionProvider::FRegionProvider

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 124 · prototype

```
TraceServices::FRegionProvider::FRegionProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987584)

<a id="sym-987626"></a>

## TraceServices::FRegionProvider::~FRegionProvider

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 125 · prototype

```
TraceServices::FRegionProvider::~FRegionProvider()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987627"></a>

## TraceServices::FRegionProvider::BeginRead

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 130 · function

```
void TraceServices::FRegionProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 130–130

```
130 Вызывает Lock.BeginRead(GRegionsProviderLockState)
```

<a id="sym-987628"></a>

## TraceServices::FRegionProvider::EndRead

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 131 · function

```
void TraceServices::FRegionProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает Lock.EndRead(GRegionsProviderLockState)
```

<a id="sym-987629"></a>

## TraceServices::FRegionProvider::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 132 · function

```
void TraceServices::FRegionProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает Lock.ReadAccessCheck(GRegionsProviderLockState)
```

<a id="sym-987630"></a>

## TraceServices::FRegionProvider::EnumerateCategories

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 134 · prototype

```
bool TraceServices::FRegionProvider::EnumerateCategories(TFunctionRef<bool (const FRegionCategory &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987585)

<a id="sym-987631"></a>

## TraceServices::FRegionProvider::EnumerateTimers

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 135 · prototype

```
bool TraceServices::FRegionProvider::EnumerateTimers(TFunctionRef<bool (const FRegionTimer &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987586)

<a id="sym-987632"></a>

## TraceServices::FRegionProvider::EnumerateTimelinesByCategory

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 137 · prototype

```
void TraceServices::FRegionProvider::EnumerateTimelinesByCategory(TFunctionRef<void (const IRegionTimeline &,const TCHAR *)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987587)

<a id="sym-987633"></a>

## TraceServices::FRegionProvider::GetDefaultTimeline

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 138 · prototype

```
const IRegionTimeline & TraceServices::FRegionProvider::GetDefaultTimeline() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987588)

<a id="sym-987634"></a>

## TraceServices::FRegionProvider::GetTimelineForCategory

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 139 · prototype

```
const IRegionTimeline * TraceServices::FRegionProvider::GetTimelineForCategory(const TCHAR * Category) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987589)

<a id="sym-987635"></a>

## TraceServices::FRegionProvider::GetUncategorizedRegionCategoryName

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 140 · function

```
const TCHAR * TraceServices::FRegionProvider::GetUncategorizedRegionCategoryName() const
```

AST · строки 140–140

```
140 Возвращает UncategorizedName
```

<a id="sym-987636"></a>

## TraceServices::FRegionProvider::GetRegionCount

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 142 · prototype

```
uint64 TraceServices::FRegionProvider::GetRegionCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987590)

<a id="sym-987637"></a>

## TraceServices::FRegionProvider::GetLaneCount

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 143 · function

```
int32 TraceServices::FRegionProvider::GetLaneCount() const
```

AST · строки 143–143

```
143 Вызывает ReadAccessCheck()
143 Возвращает AllRegionsTimeline.GetLaneCount()
```

<a id="sym-987638"></a>

## TraceServices::FRegionProvider::GetLane

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 145 · prototype

```
const FRegionLane * TraceServices::FRegionProvider::GetLane(int32 Index) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987592)

<a id="sym-987639"></a>

## TraceServices::FRegionProvider::EnumerateRegions

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 147 · prototype

```
bool TraceServices::FRegionProvider::EnumerateRegions(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FTimeRegion &)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987603)

<a id="sym-987640"></a>

## TraceServices::FRegionProvider::EnumerateLanes

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 149 · prototype

```
void TraceServices::FRegionProvider::EnumerateLanes(TFunctionRef<void (const FRegionLane &,const int32)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-987641"></a>

## TraceServices::FRegionProvider::GetUpdateCounter

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 151 · function

```
uint64 TraceServices::FRegionProvider::GetUpdateCounter() const
```

AST · строки 151–151

```
151 Вызывает ReadAccessCheck()
151 Возвращает UpdateCounter
```

<a id="sym-987642"></a>

## TraceServices::FRegionProvider::BeginEdit

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 156 · function

```
void TraceServices::FRegionProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 156–156

```
156 Вызывает Lock.BeginWrite(GRegionsProviderLockState)
```

<a id="sym-987643"></a>

## TraceServices::FRegionProvider::EndEdit

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 157 · function

```
void TraceServices::FRegionProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 157–157

```
157 Вызывает Lock.EndWrite(GRegionsProviderLockState)
```

<a id="sym-987644"></a>

## TraceServices::FRegionProvider::EditAccessCheck

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 158 · function

```
void TraceServices::FRegionProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает Lock.WriteAccessCheck(GRegionsProviderLockState)
```

<a id="sym-987645"></a>

## TraceServices::FRegionProvider::RegisterRegionCategory

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 160 · function

```
const FRegionCategory * TraceServices::FRegionProvider::RegisterRegionCategory(const TCHAR * Name)
```

AST · строки 160–164

```
162 Вызывает EditAccessCheck()
163 Возвращает &GetOrAddRegionCategory(Name)
```

<a id="sym-987646"></a>

## TraceServices::FRegionProvider::RegisterRegionTimer

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 165 · function

```
const FRegionTimer * TraceServices::FRegionProvider::RegisterRegionTimer(const TCHAR * Name,const FRegionCategory * Category=nullptr)
```

AST · строки 165–169

```
167 Вызывает EditAccessCheck()
168 Возвращает &GetOrAddRegionTimer(Name, Category)
```

<a id="sym-987647"></a>

## TraceServices::FRegionProvider::AppendRegionBegin

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 171 · prototype

```
void TraceServices::FRegionProvider::AppendRegionBegin(const TCHAR * Name,double Time,const TCHAR * Category=nullptr)
```

[Разбор связанной реализации](symbols-0988.md#sym-987596)

<a id="sym-987648"></a>

## TraceServices::FRegionProvider::AppendRegionBeginWithId

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 172 · prototype

```
void TraceServices::FRegionProvider::AppendRegionBeginWithId(const TCHAR * Name,uint64 Id,double Time,const TCHAR * Category=nullptr)
```

[Разбор связанной реализации](symbols-0988.md#sym-987597)

<a id="sym-987649"></a>

## TraceServices::FRegionProvider::AppendRegionEnd

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 173 · prototype

```
void TraceServices::FRegionProvider::AppendRegionEnd(const TCHAR * Name,double Time)
```

[Разбор связанной реализации](symbols-0988.md#sym-987598)

<a id="sym-987650"></a>

## TraceServices::FRegionProvider::AppendRegionEndWithId

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 174 · prototype

```
void TraceServices::FRegionProvider::AppendRegionEndWithId(uint64 Id,double Time)
```

[Разбор связанной реализации](symbols-0988.md#sym-987599)

<a id="sym-987651"></a>

## TraceServices::FRegionProvider::OnAnalysisSessionEnded

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 176 · prototype

```
void TraceServices::FRegionProvider::OnAnalysisSessionEnded()
```

[Разбор связанной реализации](symbols-0988.md#sym-987600)

<a id="sym-987652"></a>

## TraceServices::FRegionProvider::GetOrAddRegionCategory

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 181 · prototype

```
FRegionCategoryImpl & TraceServices::FRegionProvider::GetOrAddRegionCategory(const TCHAR * CategoryName)
```

[Разбор связанной реализации](symbols-0988.md#sym-987593)

<a id="sym-987653"></a>

## TraceServices::FRegionProvider::GetOrAddRegionTimer

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 182 · prototype

```
FRegionTimerImpl & TraceServices::FRegionProvider::GetOrAddRegionTimer(const TCHAR * TimerName,const FRegionCategory * Category=nullptr)
```

[Разбор связанной реализации](symbols-0988.md#sym-987594)

<a id="sym-987654"></a>

## TraceServices::FRegionProvider::AddRegionToTimelines

Source/Developer/TraceServices/Private/Model/RegionsPrivate.h, строка 192 · prototype

```
FOpenRegions TraceServices::FRegionProvider::AddRegionToTimelines(double BeginTime,const TCHAR * Name,uint64 Id,const TCHAR * Category)
```

[Разбор связанной реализации](symbols-0988.md#sym-987595)

Комментарий исходника

```
Adds a new region to the AllRegions timeline and to the category timeline (which can be the uncategorized timeline).
@return The two added regions.
```

<a id="sym-987655"></a>

## TraceServices::FSbTreeUtils::GetMaxDepth

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 20 · function

```
uint32 TraceServices::FSbTreeUtils::GetMaxDepth(uint32 TotalColumns)
```

AST · строки 20–23

```
22 Возвращает 32 - FMath::CountLeadingZeros(TotalColumns)
```

<a id="sym-987656"></a>

## TraceServices::FSbTreeUtils::GetCellAtDepth

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 27 · function

```
uint32 TraceServices::FSbTreeUtils::GetCellAtDepth(uint32 Column,uint32 Depth)
```

AST · строки 27–33

```
30 Объявляет — uint32 LeafIndex = Column * 2;
31 Объявляет — uint32 K = 1 << Depth;
32 Возвращает (LeafIndex & ~K) | (K - 1)
```

<a id="sym-987657"></a>

## TraceServices::FSbTreeUtils::GetCommonDepth

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 37 · function

```
uint32 TraceServices::FSbTreeUtils::GetCommonDepth(uint32 ColumnA,uint32 ColumnB)
```

AST · строки 37–41

```
39 Объявляет — uint32 Xor = ColumnA ^ ColumnB;
40 Возвращает FSbTreeUtils::GetMaxDepth(Xor)
```

<a id="sym-987658"></a>

## TraceServices::FSbTreeUtils::GetCellWidth

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 45 · function

```
uint32 TraceServices::FSbTreeUtils::GetCellWidth(uint32 CellIndex)
```

AST · строки 45–48

```
47 Возвращает ((CellIndex ^ (CellIndex + 1)) >> 1) + 1
```

<a id="sym-987659"></a>

## TraceServices::FSbTreeCell::FSbTreeCell

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 54 · function

```
TraceServices::FSbTreeCell::FSbTreeCell(ILinearAllocator & InAllocator)
```

AST · строки 54–62

```
55 Инициализирует — : Allocator(InAllocator) //, Allocs(InAllocator, 1024) , MinStartEventIndex(std::numeric_limits<uint32>::max()) , MaxEndEventIndex(0) , MinStartTime(std::numeric_limits<double>::max()) , MaxEndTime(0.0)
61 Пустое тело функции.
```

<a id="sym-987660"></a>

## TraceServices::FSbTreeCell::~FSbTreeCell

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 66 · function

```
TraceServices::FSbTreeCell::~FSbTreeCell()
```

AST · строки 66–72

```
68 Перебор — for (const FAllocationItem* Alloc : Allocs)
70   Операция — delete Alloc
```

<a id="sym-987661"></a>

## TraceServices::FSbTreeCell::AddAlloc

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 76 · function

```
void TraceServices::FSbTreeCell::AddAlloc(const FAllocationItem * Alloc)
```

AST · строки 76–97

```
78 Вызывает Allocs.Add(Alloc)
80 Если (Alloc->StartEventIndex < MinStartEventIndex)
82   Записывает в MinStartEventIndex значение Alloc->StartEventIndex
84 Если (Alloc->EndEventIndex > MaxEndEventIndex)
86   Записывает в MaxEndEventIndex значение Alloc->EndEventIndex
89 Если (Alloc->StartTime < MinStartTime)
91   Записывает в MinStartTime значение Alloc->StartTime
93 Если (Alloc->EndTime > MaxEndTime)
95   Записывает в MaxEndTime значение Alloc->EndTime
```

<a id="sym-987662"></a>

## TraceServices::FSbTreeCell::Query

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 101 · function

```
void TraceServices::FSbTreeCell::Query(TArray<const FAllocationItem * > & OutAllocs,const IAllocationsProvider::FQueryParams & Params) const
```

AST · строки 101–335

```
103 Выбор ветви — switch (Params.Rule)
105   Ветка IAllocationsProvider::EQueryRule::aAf
107     Объявляет — const double Time = Params.TimeA;
108     Перебор — for (const FAllocationItem* Alloc : Allocs)
110       Если (Alloc->StartTime <= Time && Time <= Alloc->EndTime)
112         Вызывает OutAllocs.Add(Alloc)
116     Выходит из ближайшего цикла или switch — break;
118   Ветка IAllocationsProvider::EQueryRule::afA
120     Объявляет — const double Time = Params.TimeA;
121     Перебор — for (const FAllocationItem* Alloc : Allocs)
123       Если (Alloc->EndTime <= Time)
125         Вызывает OutAllocs.Add(Alloc)
129     Выходит из ближайшего цикла или switch — break;
131   Ветка IAllocationsProvider::EQueryRule::Aaf
133     Объявляет — const double Time = Params.TimeA;
134     Перебор — for (const FAllocationItem* Alloc : Allocs)
136       Если (Alloc->StartTime >= Time)
138         Вызывает OutAllocs.Add(Alloc)
142     Выходит из ближайшего цикла или switch — break;
144   Ветка IAllocationsProvider::EQueryRule::aAfB
146     Объявляет — const double TimeA = Params.TimeA;
147     Объявляет — const double TimeB = Params.TimeB;
148     Перебор — for (const FAllocationItem* Alloc : Allocs)
150       Если (Alloc->StartTime <= TimeA && Alloc->EndTime >= TimeA && Alloc->EndTime <= TimeB)
152         Вызывает OutAllocs.Add(Alloc)
156     Выходит из ближайшего цикла или switch — break;
158   Ветка IAllocationsProvider::EQueryRule::AaBf
160     Объявляет — const double TimeA = Params.TimeA;
161     Объявляет — const double TimeB = Params.TimeB;
162     Перебор — for (const FAllocationItem* Alloc : Allocs)
164       Если (Alloc->StartTime >= TimeA && Alloc->StartTime <= TimeB && Alloc->EndTime >= TimeB)
166         Вызывает OutAllocs.Add(Alloc)
170     Выходит из ближайшего цикла или switch — break;
172   Ветка IAllocationsProvider::EQueryRule::aAfaBf
174     Объявляет — const double TimeA = Params.TimeA;
175     Объявляет — const double TimeB = Params.TimeB;
176     Перебор — for (const FAllocationItem* Alloc : Allocs)
178       Если ((Alloc->StartTime <= TimeA && Alloc->EndTime >= TimeA && Alloc->EndTime <= TimeB) || // decline (Alloc->StartTime >= TimeA && Alloc->StartTime <= TimeB && Alloc->EndTime >= TimeB))
181         Вызывает OutAllocs.Add(Alloc)
185     Выходит из ближайшего цикла или switch — break;
187   Ветка IAllocationsProvider::EQueryRule::AfB
189     Объявляет — const double TimeA = Params.TimeA;
190     Объявляет — const double TimeB = Params.TimeB;
191     Перебор — for (const FAllocationItem* Alloc : Allocs)
193       Если (Alloc->EndTime >= TimeA && Alloc->EndTime <= TimeB)
195         Вызывает OutAllocs.Add(Alloc)
199     Выходит из ближайшего цикла или switch — break;
201   Ветка IAllocationsProvider::EQueryRule::AaB
203     Объявляет — const double TimeA = Params.TimeA;
204     Объявляет — const double TimeB = Params.TimeB;
205     Перебор — for (const FAllocationItem* Alloc : Allocs)
207       Если (Alloc->StartTime >= TimeA && Alloc->StartTime <= TimeB)
209         Вызывает OutAllocs.Add(Alloc)
213     Выходит из ближайшего цикла или switch — break;
215   Ветка IAllocationsProvider::EQueryRule::AafB
217     Объявляет — const double TimeA = Params.TimeA;
218     Объявляет — const double TimeB = Params.TimeB;
219     Перебор — for (const FAllocationItem* Alloc : Allocs)
221       Если (Alloc->StartTime >= TimeA && Alloc->EndTime <= TimeB)
223         Вызывает OutAllocs.Add(Alloc)
227     Выходит из ближайшего цикла или switch — break;
229   Ветка IAllocationsProvider::EQueryRule::aABf
231     Объявляет — const double TimeA = Params.TimeA;
232     Объявляет — const double TimeB = Params.TimeB;
233     Перебор — for (const FAllocationItem* Alloc : Allocs)
235       Если (Alloc->StartTime <= TimeA && Alloc->EndTime >= TimeB)
237         Вызывает OutAllocs.Add(Alloc)
241     Выходит из ближайшего цикла или switch — break;
243   Ветка IAllocationsProvider::EQueryRule::AaBCf
245     Объявляет — const double TimeA = Params.TimeA;
246     Объявляет — const double TimeB = Params.TimeB;
247     Объявляет — const double TimeC = Params.TimeC;
248     Перебор — for (const FAllocationItem* Alloc : Allocs)
250       Если (Alloc->StartTime >= TimeA && Alloc->StartTime <= TimeB && Alloc->EndTime >= TimeC)
252         Вызывает OutAllocs.Add(Alloc)
256     Выходит из ближайшего цикла или switch — break;
258   Ветка IAllocationsProvider::EQueryRule::AaBfC
260     Объявляет — const double TimeA = Params.TimeA;
261     Объявляет — const double TimeB = Params.TimeB;
262     Объявляет — const double TimeC = Params.TimeC;
263     Перебор — for (const FAllocationItem* Alloc : Allocs)
265       Если (Alloc->StartTime >= TimeA && Alloc->StartTime <= TimeB && Alloc->EndTime >= TimeB && Alloc->EndTime <= TimeC)
267         Вызывает OutAllocs.Add(Alloc)
271     Выходит из ближайшего цикла или switch — break;
273   Ветка IAllocationsProvider::EQueryRule::aABfC
275     Объявляет — const double TimeA = Params.TimeA;
276     Объявляет — const double TimeB = Params.TimeB;
277     Объявляет — const double TimeC = Params.TimeC;
278     Перебор — for (const FAllocationItem* Alloc : Allocs)
280       Если (Alloc->StartTime <= TimeA && Alloc->EndTime >= TimeB && Alloc->EndTime <= TimeC)
282         Вызывает OutAllocs.Add(Alloc)
286     Выходит из ближайшего цикла или switch — break;
288   Ветка IAllocationsProvider::EQueryRule::AaBCfD
290     Объявляет — const double TimeA = Params.TimeA;
291     Объявляет — const double TimeB = Params.TimeB;
292     Объявляет — const double TimeC = Params.TimeC;
293     Объявляет — const double TimeD = Params.TimeD;
294     Перебор — for (const FAllocationItem* Alloc : Allocs)
296       Если (Alloc->StartTime >= TimeA && Alloc->StartTime <= TimeB && Alloc->EndTime >= TimeC && Alloc->EndTime <= TimeD)
298         Вызывает OutAllocs.Add(Alloc)
302     Выходит из ближайшего цикла или switch — break;
304   Ветка IAllocationsProvider::EQueryRule::AoB
306     Объявляет — const double TimeA = Params.TimeA;
307     Объявляет — const double TimeB = Params.TimeB;
308     Перебор — for (const FAllocationItem* Alloc : Allocs)
310       Если ((Alloc->IsSwap() && Alloc->StartTime >= TimeA && Alloc->StartTime <= TimeB) || (!Alloc->IsSwap() && Alloc->StartTime <= TimeB && Alloc->EndTime >= TimeA))
313         Вызывает OutAllocs.Add(Alloc)
317     Выходит из ближайшего цикла или switch — break;
319   Ветка IAllocationsProvider::EQueryRule::AiB
321     Объявляет — const double TimeA = Params.TimeA;
322     Объявляет — const double TimeB = Params.TimeB;
323     Перебор — for (const FAllocationItem* Alloc : Allocs)
325       Если ((Alloc->IsSwap() && Alloc->EndTime >= TimeA && Alloc->EndTime <= TimeB) || (!Alloc->IsSwap() && Alloc->StartTime <= TimeB && Alloc->EndTime >= TimeA))
328         Вызывает OutAllocs.Add(Alloc)
332     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-987663"></a>

## TraceServices::FSbTree::FSbTree

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 341 · function

```
TraceServices::FSbTree::FSbTree(ILinearAllocator & InAllocator,uint32 InColumnShift)
```

AST · строки 341–353

```
342 Инициализирует — : Allocator(InAllocator) , ColumnShift(InColumnShift) , CurrentColumn(0)
347 Вызывает Cells.Add(nullptr)
349 Ветка препроцессора — #if USE_OFFSETTED_CELLS
351   Вызывает OffsettedCells.Add(nullptr)
```

<a id="sym-987664"></a>

## TraceServices::FSbTree::~FSbTree

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 357 · function

```
TraceServices::FSbTree::~FSbTree()
```

AST · строки 357–378

```
359 Перебор — for (const FSbTreeCell* CellPtr : Cells)
361   Если (CellPtr != nullptr)
363     Операция — delete CellPtr
366 Вызывает Cells.Reset()
368 Ветка препроцессора — #if USE_OFFSETTED_CELLS
369   Перебор — for (const FSbTreeCell* CellPtr : OffsettedCells)
371     Если (CellPtr != nullptr)
373       Операция — delete CellPtr
376   Вызывает OffsettedCells.Reset()
```

<a id="sym-987665"></a>

## TraceServices::FSbTree::SetTimeForEvent

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 382 · function

```
void TraceServices::FSbTree::SetTimeForEvent(uint32 EventIndex,double Time)
```

AST · строки 382–397

```
385 Если ((EventIndex & ((1 << ColumnShift) - 1)) == 0)
387   Если (static_cast<uint32>(ColumnStartTimes.Num()) == (EventIndex >> ColumnShift))
389     Вызывает ColumnStartTimes.Add(Time)
391   Иначе
393     Вызывает check(static_cast<uint32>(ColumnStartTimes.Num()) == (EventIndex >> ColumnShift) + 1)
394     Вызывает check(ColumnStartTimes.Last() == Time)
```

<a id="sym-987666"></a>

## TraceServices::FSbTree::AddAlloc

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 401 · function

```
void TraceServices::FSbTree::AddAlloc(const FAllocationItem * Alloc)
```

AST с фрагментами · строки 401–500

```
403 Вызывает check(Alloc != nullptr)
405 Вызывает check(Alloc->EndTime >= LastAllocEndTime)
406 Записывает в LastAllocEndTime значение Alloc->EndTime
408 Объявляет — uint32 StartColumn = Alloc->StartEventIndex >> ColumnShift;
409 Объявляет — uint32 EndColumn = Alloc->EndEventIndex >> ColumnShift;
411 Если (EndColumn > CurrentColumn)
413   Вызывает check(static_cast<uint32>(Cells.Num()) > (CurrentColumn << 1))
414   Вызывает check(static_cast<uint32>(ColumnStartTimes.Num()) == EndColumn + 1)
417   Объявляет — uint32 CellsToAdd = (EndColumn - CurrentColumn) << 1;
420   Вызывает Cells.AddDefaulted(CellsToAdd)
421   Ветка препроцессора — #if USE_OFFSETTED_CELLS
422     Вызывает OffsettedCells.AddDefaulted(CellsToAdd)
425   Записывает в CurrentColumn значение EndColumn
430 Ветка препроцессора — #if USE_OFFSETTED_CELLS
431   Объявляет — uint32 Depth;
432   Объявляет — uint32 CellIndex;
433   Объявляет — bool bUseOffsettedCells;
435   Объявляет — const uint32 DeltaColumns = EndColumn - StartColumn;
436   Если (DeltaColumns == 0)
438     Записывает в Depth значение 0
439     Записывает в CellIndex значение StartColumn << 1
440     Записывает в bUseOffsettedCells значение false
442   Иначе
444     Записывает в Depth значение 32 - FMath::CountLeadingZeros(DeltaColumns)
445     Объявляет — uint32 HalfCellWidth = (1 << Depth) >> 1;
455     Если ((StartColumn & HalfCellWidth) == (EndColumn & HalfCellWidth))
457       Операция — ++Depth
458       Обновляет HalfCellWidth операцией <<= с 1
461     Записывает в CellIndex значение FSbTreeUtils::GetCellAtDepth(StartColumn & ~HalfCellWidth, Depth)
462     Записывает в bUseOffsettedCells значение ((StartColumn & HalfCellWidth) != 0)
464   Ветка препроцессора — #else // USE_OFFSETTED_CELLS
465     Объявляет — const uint32 Depth = FSbTreeUtils::GetCommonDepth(StartColumn, EndColumn);
466     Объявляет — const uint32 CellIndex = FSbTreeUtils::GetCellAtDepth(StartColumn, Depth);
467     Объявляет — const bool bUseOffsettedCells = false;
470 Объявляет — FSbTreeCell* CellPtr;
472 Если (!bUseOffsettedCells)
474   Вызывает check(CellIndex < static_cast<uint32>(Cells.Num()))
475   Записывает в CellPtr значение Cells[CellIndex]
476   Если (CellPtr == nullptr)
479     Записывает в CellPtr значение new FSbTreeCell(Allocator)
480     Записывает в Cells[CellIndex] значение CellPtr
483 Ветка препроцессора — #if USE_OFFSETTED_CELLS
484   Операция — else { check((CellIndex & 1) != 0)
488   Вызывает check(CellIndex < static_cast<uint32>(OffsettedCells.Num()))
489   Записывает в CellPtr значение OffsettedCells[CellIndex]
490   Если (CellPtr == nullptr)
493     Записывает в CellPtr значение new FSbTreeCell(Allocator)
494     Записывает в OffsettedCells[CellIndex] значение CellPtr
496   Фрагмент с неоднозначным синтаксисом — }
499 Вызывает CellPtr->AddAlloc(Alloc)
```

<a id="sym-987667"></a>

## TraceServices::FSbTree::GetColumnsAtTime

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 504 · function

```
int32 TraceServices::FSbTree::GetColumnsAtTime(double Time,int32 * OutStartColumn,int32 * OutEndColumn) const
```

AST · строки 504–527

```
508 Объявляет — const int32 LowerBoundColumn = Algo::LowerBound(ColumnStartTimes, Time);
510 Если (OutStartColumn)
512   Записывает в *OutStartColumn значение LowerBoundColumn - 1
515 Если (OutEndColumn)
517   Объявляет — int32 Column = LowerBoundColumn - 1;
518   Объявляет — const int32 Last = ColumnStartTimes.Num() - 1;
519   Цикл с условием — while (Column < Last && ColumnStartTimes[Column + 1] == Time)
521     Операция — ++Column
523   Записывает в *OutEndColumn значение Column
526 Возвращает LowerBoundColumn
```

<a id="sym-987668"></a>

## TraceServices::FSbTree::Query

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 531 · function

```
void TraceServices::FSbTree::Query(TArray<const FSbTreeCell * > & OutCells,const IAllocationsProvider::FQueryParams & Params) const
```

AST · строки 531–675

```
533 Выбор ветви — switch (Params.Rule)
535   Ветка IAllocationsProvider::EQueryRule::aAf
537     Объявляет — int32 Column1, Column2;
538     Вызывает GetColumnsAtTime(Params.TimeA, &Column1, &Column2)
539     Вызывает IterateCells(OutCells, Column1, Column2)
541     Выходит из ближайшего цикла или switch — break;
543   Ветка IAllocationsProvider::EQueryRule::afA
545     Объявляет — int32 Column2;
546     Вызывает GetColumnsAtTime(Params.TimeA, nullptr, &Column2)
547     Вызывает IterateCells(OutCells, 0, Column2)
549     Выходит из ближайшего цикла или switch — break;
551   Ветка IAllocationsProvider::EQueryRule::Aaf
553     Объявляет — int32 Column1;
554     Вызывает GetColumnsAtTime(Params.TimeA, &Column1, nullptr)
555     Вызывает IterateCells(OutCells, Column1, CurrentColumn)
557     Выходит из ближайшего цикла или switch — break;
559   Ветка IAllocationsProvider::EQueryRule::aAfB
561     Объявляет — int32 Column1;
562     Вызывает GetColumnsAtTime(Params.TimeA, &Column1, nullptr)
563     Объявляет — int32 Column2;
564     Вызывает GetColumnsAtTime(Params.TimeB, nullptr, &Column2)
565     Вызывает IterateCells(OutCells, Column1, Column2)
567     Выходит из ближайшего цикла или switch — break;
569   Ветка IAllocationsProvider::EQueryRule::AaBf
571     Объявляет — int32 Column1;
572     Вызывает GetColumnsAtTime(Params.TimeB, &Column1, nullptr)
573     Вызывает IterateCells(OutCells, Column1, CurrentColumn)
575     Выходит из ближайшего цикла или switch — break;
577   Ветка IAllocationsProvider::EQueryRule::aAfaBf
579     Объявляет — int32 Column1;
580     Вызывает GetColumnsAtTime(Params.TimeA, &Column1, nullptr)
581     Вызывает IterateCells(OutCells, Column1, CurrentColumn)
583     Выходит из ближайшего цикла или switch — break;
585   Ветка IAllocationsProvider::EQueryRule::AfB
587     Объявляет — int32 Column1;
588     Вызывает GetColumnsAtTime(Params.TimeA, &Column1, nullptr)
589     Объявляет — int32 Column2;
590     Вызывает GetColumnsAtTime(Params.TimeB, nullptr, &Column2)
591     Вызывает IterateCells(OutCells, Column1, Column2)
593     Выходит из ближайшего цикла или switch — break;
595   Ветка IAllocationsProvider::EQueryRule::AaB
597     Объявляет — int32 Column1;
598     Вызывает GetColumnsAtTime(Params.TimeA, &Column1, nullptr)
599     Вызывает IterateCells(OutCells, Column1, CurrentColumn)
601     Выходит из ближайшего цикла или switch — break;
603   Ветка IAllocationsProvider::EQueryRule::AafB
605     Объявляет — int32 Column1;
606     Вызывает GetColumnsAtTime(Params.TimeA, &Column1, nullptr)
607     Объявляет — int32 Column2;
608     Вызывает GetColumnsAtTime(Params.TimeB, nullptr, &Column2)
609     Вызывает IterateCells(OutCells, Column1, Column2)
611     Выходит из ближайшего цикла или switch — break;
613   Ветка IAllocationsProvider::EQueryRule::aABf
615     Объявляет — int32 Column1;
616     Вызывает GetColumnsAtTime(Params.TimeB, &Column1, nullptr)
617     Вызывает IterateCells(OutCells, Column1, CurrentColumn)
619     Выходит из ближайшего цикла или switch — break;
621   Ветка IAllocationsProvider::EQueryRule::AaBCf
623     Объявляет — int32 Column1;
624     Вызывает GetColumnsAtTime(Params.TimeC, &Column1, nullptr)
625     Вызывает IterateCells(OutCells, Column1, CurrentColumn)
627     Выходит из ближайшего цикла или switch — break;
629   Ветка IAllocationsProvider::EQueryRule::AaBfC
631     Объявляет — int32 Column1;
632     Вызывает GetColumnsAtTime(Params.TimeB, &Column1, nullptr)
633     Объявляет — int32 Column2;
634     Вызывает GetColumnsAtTime(Params.TimeC, nullptr, &Column2)
635     Вызывает IterateCells(OutCells, Column1, Column2)
637     Выходит из ближайшего цикла или switch — break;
639   Ветка IAllocationsProvider::EQueryRule::aABfC
641     Объявляет — int32 Column1;
642     Вызывает GetColumnsAtTime(Params.TimeB, &Column1, nullptr)
643     Объявляет — int32 Column2;
644     Вызывает GetColumnsAtTime(Params.TimeC, nullptr, &Column2)
645     Вызывает IterateCells(OutCells, Column1, Column2)
647     Выходит из ближайшего цикла или switch — break;
649   Ветка IAllocationsProvider::EQueryRule::AaBCfD
651     Объявляет — int32 Column1;
652     Вызывает GetColumnsAtTime(Params.TimeC, &Column1, nullptr)
653     Объявляет — int32 Column2;
654     Вызывает GetColumnsAtTime(Params.TimeD, nullptr, &Column2)
655     Вызывает IterateCells(OutCells, Column1, Column2)
657     Выходит из ближайшего цикла или switch — break;
659   Ветка IAllocationsProvider::EQueryRule::AoB
661     Объявляет — int32 Column1;
662     Вызывает GetColumnsAtTime(Params.TimeB, nullptr, &Column1)
663     Вызывает IterateCells(OutCells, 0, Column1)
665     Выходит из ближайшего цикла или switch — break;
667   Ветка IAllocationsProvider::EQueryRule::AiB
669     Объявляет — int32 Column1;
670     Вызывает GetColumnsAtTime(Params.TimeB, nullptr, &Column1)
671     Вызывает IterateCells(OutCells, 0, Column1)
673     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-987669"></a>

## TraceServices::FSbTree::IterateCells

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 679 · function

```
void TraceServices::FSbTree::IterateCells(TArray<const FSbTreeCell * > & OutCells,int32 Column) const
```

AST · строки 679–725

```
681 Если (Column < 0 || Column > (int32)CurrentColumn)
684   Завершает вызов без значения
687 Объявляет — const uint32 LocalColumn = static_cast<uint32>(Column);
689 Объявляет — const uint32 MaxDepth = FSbTreeUtils::GetMaxDepth(CurrentColumn);
691 Объявляет — const uint32 NumCells = static_cast<uint32>(Cells.Num());
692 Цикл — for (uint32 Depth = 0; Depth <= MaxDepth; ++Depth)
694   Объявляет — const uint32 CellIndex = FSbTreeUtils::GetCellAtDepth(LocalColumn, Depth);
695   Если (CellIndex < NumCells)
697     Объявляет — const FSbTreeCell* CellPtr = Cells[CellIndex];
698     Если (CellPtr)
700       Вызывает OutCells.Add(CellPtr)
705 Ветка препроцессора — #if USE_OFFSETTED_CELLS
706   Объявляет — const uint32 NumOffsettedCells = static_cast<uint32>(OffsettedCells.Num());
707   Цикл — for (uint32 Depth = 1; Depth <= MaxDepth; ++Depth) // offsetted cells doesn't exist on Depth 0
709     Объявляет — const uint32 HalfCellWidth = (1 << Depth) >> 1;
710     Если (HalfCellWidth > LocalColumn)
712       Выходит из ближайшего цикла или switch — break;
714     Объявляет — const uint32 CellIndex = FSbTreeUtils::GetCellAtDepth(LocalColumn - HalfCellWidth, Depth);
715     Если (CellIndex < NumOffsettedCells)
717       Объявляет — const FSbTreeCell* CellPtr = OffsettedCells[CellIndex];
718       Если (CellPtr)
720         Вызывает OutCells.Add(CellPtr)
```

<a id="sym-987670"></a>

## TraceServices::FSbTree::IterateCells

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 729 · function

```
void TraceServices::FSbTree::IterateCells(TArray<const FSbTreeCell * > & OutCells,int32 StartColumn,int32 EndColumn) const
```

AST · строки 729–785

```
731 Если (StartColumn == EndColumn)
733   Вызывает IterateCells(OutCells, StartColumn)
734   Завершает вызов без значения
737 Если (EndColumn < 0 || StartColumn > (int32)CurrentColumn || StartColumn > EndColumn)
740   Завершает вызов без значения
743 Объявляет — const uint32 LocalStartColumn = (StartColumn < 0) ? 0 : static_cast<uint32>(StartColumn);
744 Объявляет — const uint32 LocalEndColumn = (static_cast<uint32>(EndColumn) > CurrentColumn) ? CurrentColumn : static_cast<uint32>(EndColumn);
745 Вызывает check(LocalStartColumn <= LocalEndColumn)
747 Объявляет — const uint32 MaxDepth = FSbTreeUtils::GetMaxDepth(CurrentColumn);
749 Объявляет — const uint32 NumCells = static_cast<uint32>(Cells.Num());
750 Цикл — for (uint32 Depth = 0; Depth <= MaxDepth; ++Depth)
752   Объявляет — const uint32 FirstCellIndex = FSbTreeUtils::GetCellAtDepth(LocalStartColumn, Depth);
753   Объявляет — const uint32 LastCellIndex = FMath::Min(FSbTreeUtils::GetCellAtDepth(LocalEndColumn, Depth) + 1, NumCells);
754   Объявляет — const uint32 CellIncrement = 1 << (Depth + 1);
755   Цикл — for (uint32 CellIndex = FirstCellIndex; CellIndex < LastCellIndex; CellIndex += CellIncrement)
757     Объявляет — const FSbTreeCell* CellPtr = Cells[CellIndex];
758     Если (CellPtr)
760       Вызывает OutCells.Add(CellPtr)
765 Ветка препроцессора — #if USE_OFFSETTED_CELLS
766   Объявляет — const uint32 NumOffsettedCells = static_cast<uint32>(OffsettedCells.Num());
767   Цикл — for (uint32 Depth = 1; Depth <= MaxDepth; ++Depth) // offsetted cells doesn't exist on Depth 0
769     Объявляет — const uint32 HalfCellWidth = (1 << Depth) >> 1;
770     Объявляет — const uint32 OffsettedStartColumn = (LocalStartColumn > HalfCellWidth) ? LocalStartColumn - HalfCellWidth : 0;
771     Объявляет — const uint32 FirstCellIndex = FSbTreeUtils::GetCellAtDepth(OffsettedStartColumn, Depth);
772     Объявляет — const uint32 OffsettedEndColumn = (LocalEndColumn > HalfCellWidth) ? LocalEndColumn - HalfCellWidth : 0;
773     Объявляет — const uint32 LastCellIndex = FMath::Min(FSbTreeUtils::GetCellAtDepth(OffsettedEndColumn, Depth) + 1, NumOffsettedCells);
774     Объявляет — const uint32 CellIncrement = 1 << (Depth + 1);
775     Цикл — for (uint32 CellIndex = FirstCellIndex; CellIndex < LastCellIndex; CellIndex += CellIncrement)
777       Объявляет — const FSbTreeCell* CellPtr = OffsettedCells[CellIndex];
778       Если (CellPtr)
780         Вызывает OutCells.Add(CellPtr)
```

<a id="sym-987671"></a>

## TraceServices::FSbTree::DebugPrint

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 789 · function

```
void TraceServices::FSbTree::DebugPrint() const
```

AST · строки 789–909

```
791 Объявляет — uint32 TotalColumns = CurrentColumn + 1;
792 Объявляет — uint32 MaxDepth = FSbTreeUtils::GetMaxDepth(TotalColumns);
794 Объявляет — uint32 TotalAllocs = 0;
795 Объявляет — uint32 LocalMaxAllocCountPerCell = 0;
797 Объявляет — uint32 NotEmptyCellCount = 0;
798 Объявляет — const uint32 CellCount = static_cast<uint32>(Cells.Num());
799 Цикл — for (uint32 CellIndex = 0; CellIndex < CellCount; ++CellIndex)
801   Объявляет — const FSbTreeCell* CellPtr = Cells[CellIndex];
802   Если (CellPtr != nullptr)
804     Операция — ++NotEmptyCellCount
805     Объявляет — const uint32 CellAllocCount = CellPtr->GetAllocCount();
806     Обновляет TotalAllocs операцией += с CellAllocCount
807     Если (CellAllocCount > LocalMaxAllocCountPerCell)
809       Записывает в LocalMaxAllocCountPerCell значение CellAllocCount
814 Объявляет — uint32 TotalCells = CellCount;
816 Ветка препроцессора — #if USE_OFFSETTED_CELLS
817   Объявляет — uint32 NotEmptyOffsettedCellCount = 0;
818   Объявляет — const uint32 OffsettedCellCount = static_cast<uint32>(OffsettedCells.Num());
819   Цикл — for (uint32 CellIndex = 0; CellIndex < OffsettedCellCount; ++CellIndex)
821     Объявляет — const FSbTreeCell* CellPtr = OffsettedCells[CellIndex];
822     Если (CellPtr != nullptr)
824       Операция — ++NotEmptyOffsettedCellCount
825       Объявляет — const uint32 CellAllocCount = CellPtr->GetAllocCount();
826       Обновляет TotalAllocs операцией += с CellAllocCount
827       Если (CellAllocCount > LocalMaxAllocCountPerCell)
829         Записывает в LocalMaxAllocCountPerCell значение CellAllocCount
834   Обновляет TotalCells операцией += с OffsettedCellCount
840 Объявляет — FString StringBuffer;
841 Операция — #define SbTreePrint(x) StringBuffer += TEXT(x)
842 Операция — #define SbTreePrintF(fmt, ...) StringBuffer.Appendf(TEXT(fmt), __VA_ARGS__)
844 Вызывает SbTreePrintF("Column Width:\t%u\n", (1 << ColumnShift))
845 Вызывает SbTreePrintF("Allocs:\t%u\n", TotalAllocs)
846 Вызывает SbTreePrintF("Columns:\t%u\n", TotalColumns)
847 Вызывает SbTreePrintF("Max Depth:\t%u\n", MaxDepth)
848 Вызывает SbTreePrintF("Cells:\t%u\n", TotalCells)
849 Вызывает SbTreePrintF("Max Alloc Count Per Cell:\t%u\n", LocalMaxAllocCountPerCell)
850 Вызывает SbTreePrintF("Not Empty Cells:\t%u\n", NotEmptyCellCount)
851 Ветка препроцессора — #if USE_OFFSETTED_CELLS
852   Вызывает SbTreePrintF("Not Empty Offsetted Cells:\t%u\n", NotEmptyOffsettedCellCount)
855 Вызывает SbTreePrint("\n")
857 Цикл — for (uint32 Depth = 0; Depth <= MaxDepth; ++Depth)
859   Ветка препроцессора — #if USE_OFFSETTED_CELLS
860     Вызывает SbTreePrintF("\t%u\t%u*", Depth, Depth)
861     Ветка препроцессора — #else // USE_OFFSETTED_CELLS
862       Вызывает SbTreePrintF("\t%u", Depth)
865 Вызывает SbTreePrint("\n")
867 Объявляет — TArray<uint32> PrevCellIndex;
868 Вызывает PrevCellIndex.AddDefaulted(MaxDepth + 1)
869 Записывает в PrevCellIndex[0] значение 1
871 Цикл — for (uint32 Column = 0; Column < TotalColumns; ++Column)
873   Вызывает SbTreePrintF("%u", Column)
875   Цикл — for (uint32 Depth = 0; Depth <= MaxDepth; ++Depth)
877     Объявляет — uint32 CellIndex = FSbTreeUtils::GetCellAtDepth(Column, Depth);
878     Если (CellIndex != PrevCellIndex[Depth])
880       Объявляет — const FSbTreeCell* CellPtr = (CellIndex < CellCount) ? Cells[CellIndex] : nullptr;
881       Объявляет — uint32 AllocCount = (CellPtr != nullptr) ? CellPtr->GetAllocCount() : 0;
883       Ветка препроцессора — #if USE_OFFSETTED_CELLS
884         Объявляет — const FSbTreeCell* OffsettedCellPtr = (CellIndex < OffsettedCellCount) ? OffsettedCells[CellIndex] : nullptr;
885         Объявляет — uint32 OffsettedAllocCount = (OffsettedCellPtr != nullptr) ? OffsettedCellPtr->GetAllocCount() : 0;
887         Вызывает SbTreePrintF("\t%u\t%u", AllocCount, OffsettedAllocCount)
888         Ветка препроцессора — #else // USE_OFFSETTED_CELLS
889           Вызывает SbTreePrintF("\t%u", AllocCount)
892       Записывает в PrevCellIndex[Depth] значение CellIndex
894     Иначе
896       Вызывает SbTreePrint("\t\t")
899   Вызывает SbTreePrint("\n")
902 Вызывает SbTreePrint("\n")
904 Объявляет — FString FilePath = TEXT("D:/work/sbif.tab");
905 Вызывает FFileHelper::SaveStringToFile(StringBuffer, *FilePath)
907 Операция — #undef SbTreePrint
908 Операция — #undef SbTreePrintF
```

<a id="sym-987672"></a>

## TraceServices::FSbTree::Validate

Source/Developer/TraceServices/Private/Model/SbTree.cpp, строка 913 · function

```
void TraceServices::FSbTree::Validate() const
```

AST · строки 913–967

```
915 Объявляет — const uint32 MaxDepth = FSbTreeUtils::GetMaxDepth(CurrentColumn);
917 Объявляет — const uint32 NumCells = static_cast<uint32>(Cells.Num());
918 Цикл — for (uint32 Depth = 0; Depth <= MaxDepth; ++Depth)
920   Объявляет — uint32 EventIndex = 0;
921   Объявляет — double Time = 0.0;
922   Объявляет — const uint32 CellIncrement = 1 << (Depth + 1);
923   Объявляет — uint32 CellIndex = FSbTreeUtils::GetCellAtDepth(0, Depth);
924   Цикл с условием — while (CellIndex < NumCells)
926     Объявляет — const FSbTreeCell* CellPtr = Cells[CellIndex];
927     Если (CellPtr)
929       Вызывает check(CellPtr->GetMaxEndEventIndex() > CellPtr->GetMinStartEventIndex())
930       Вызывает check(CellPtr->GetMinStartEventIndex() >= EventIndex)
931       Записывает в EventIndex значение CellPtr->GetMaxEndEventIndex() + 1
933       Вызывает check(CellPtr->GetMaxEndTime() >= CellPtr->GetMinStartTime())
934       Вызывает check(CellPtr->GetMinStartTime() >= Time)
935       Записывает в Time значение CellPtr->GetMinStartTime()
937     Обновляет CellIndex операцией += с CellIncrement
941 Ветка препроцессора — #if USE_OFFSETTED_CELLS
942   Объявляет — const uint32 NumOffsettedCells = static_cast<uint32>(OffsettedCells.Num());
943   Цикл — for (uint32 Depth = 0; Depth <= MaxDepth; ++Depth)
945     Объявляет — uint32 EventIndex = 0;
946     Объявляет — double Time = 0.0;
947     Объявляет — const uint32 CellIncrement = 1 << (Depth + 1);
948     Объявляет — uint32 CellIndex = FSbTreeUtils::GetCellAtDepth(0, Depth);
949     Цикл с условием — while (CellIndex < NumOffsettedCells)
951       Объявляет — const FSbTreeCell* CellPtr = OffsettedCells[CellIndex];
952       Если (CellPtr)
954         Вызывает check(CellPtr->GetMaxEndEventIndex() > CellPtr->GetMinStartEventIndex())
955         Вызывает check(CellPtr->GetMinStartEventIndex() >= EventIndex)
956         Записывает в EventIndex значение CellPtr->GetMaxEndEventIndex() + 1
958         Вызывает check(CellPtr->GetMaxEndTime() >= CellPtr->GetMinStartTime())
959         Вызывает check(CellPtr->GetMinStartTime() >= Time)
960         Записывает в Time значение CellPtr->GetMinStartTime()
962       Обновляет CellIndex операцией += с CellIncrement
965   Вызывает check(NumCells == NumOffsettedCells)
```

<a id="sym-987673"></a>

## TraceServices::FSbTreeUtils::GetMaxDepth

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 19 · prototype

```
uint32 TraceServices::FSbTreeUtils::GetMaxDepth(uint32 TotalColumns)
```

[Разбор связанной реализации](symbols-0988.md#sym-987655)

<a id="sym-987674"></a>

## TraceServices::FSbTreeUtils::GetCellAtDepth

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 20 · prototype

```
uint32 TraceServices::FSbTreeUtils::GetCellAtDepth(uint32 Column,uint32 Depth)
```

[Разбор связанной реализации](symbols-0988.md#sym-987656)

<a id="sym-987675"></a>

## TraceServices::FSbTreeUtils::GetCommonDepth

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 21 · prototype

```
uint32 TraceServices::FSbTreeUtils::GetCommonDepth(uint32 ColumnA,uint32 ColumnB)
```

[Разбор связанной реализации](symbols-0988.md#sym-987657)

<a id="sym-987676"></a>

## TraceServices::FSbTreeUtils::GetCellWidth

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 22 · prototype

```
uint32 TraceServices::FSbTreeUtils::GetCellWidth(uint32 CellIndex)
```

[Разбор связанной реализации](symbols-0988.md#sym-987658)

<a id="sym-987677"></a>

## TraceServices::FSbTreeCell::FSbTreeCell

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 30 · prototype

```
TraceServices::FSbTreeCell::FSbTreeCell(ILinearAllocator & InAllocator)
```

[Разбор связанной реализации](symbols-0988.md#sym-987659)

<a id="sym-987678"></a>

## TraceServices::FSbTreeCell::~FSbTreeCell

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 31 · prototype

```
TraceServices::FSbTreeCell::~FSbTreeCell()
```

[Разбор связанной реализации](symbols-0988.md#sym-987660)

<a id="sym-987679"></a>

## TraceServices::FSbTreeCell::GetAllocCount

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 33 · function

```
uint32 TraceServices::FSbTreeCell::GetAllocCount() const
```

Возвращает результат Allocs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Allocs.Num()
```

<a id="sym-987680"></a>

## TraceServices::FSbTreeCell::AddAlloc

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 35 · prototype

```
void TraceServices::FSbTreeCell::AddAlloc(const FAllocationItem * Alloc)
```

[Разбор связанной реализации](symbols-0988.md#sym-987661)

<a id="sym-987681"></a>

## TraceServices::FSbTreeCell::GetMinStartEventIndex

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 37 · function

```
uint32 TraceServices::FSbTreeCell::GetMinStartEventIndex() const
```

AST · строки 37–37

```
37 Возвращает MinStartEventIndex
```

<a id="sym-987682"></a>

## TraceServices::FSbTreeCell::GetMaxEndEventIndex

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 38 · function

```
uint32 TraceServices::FSbTreeCell::GetMaxEndEventIndex() const
```

AST · строки 38–38

```
38 Возвращает MaxEndEventIndex
```

<a id="sym-987683"></a>

## TraceServices::FSbTreeCell::GetMinStartTime

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 40 · function

```
double TraceServices::FSbTreeCell::GetMinStartTime() const
```

AST · строки 40–40

```
40 Возвращает MinStartTime
```

<a id="sym-987684"></a>

## TraceServices::FSbTreeCell::GetMaxEndTime

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 41 · function

```
double TraceServices::FSbTreeCell::GetMaxEndTime() const
```

AST · строки 41–41

```
41 Возвращает MaxEndTime
```

<a id="sym-987685"></a>

## TraceServices::FSbTreeCell::Query

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 43 · prototype

```
void TraceServices::FSbTreeCell::Query(TArray<const FAllocationItem * > & OutAllocs,const IAllocationsProvider::FQueryParams & Params) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987662)

<a id="sym-987686"></a>

## TraceServices::FSbTree::FSbTree

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 62 · prototype

```
TraceServices::FSbTree::FSbTree(ILinearAllocator & InAllocator,uint32 InColumnShift)
```

[Разбор связанной реализации](symbols-0988.md#sym-987663)

<a id="sym-987687"></a>

## TraceServices::FSbTree::~FSbTree

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 63 · prototype

```
TraceServices::FSbTree::~FSbTree()
```

[Разбор связанной реализации](symbols-0988.md#sym-987664)

<a id="sym-987688"></a>

## TraceServices::FSbTree::SetTimeForEvent

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 65 · prototype

```
void TraceServices::FSbTree::SetTimeForEvent(uint32 EventIndex,double Time)
```

[Разбор связанной реализации](symbols-0988.md#sym-987665)

<a id="sym-987689"></a>

## TraceServices::FSbTree::AddAlloc

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 67 · prototype

```
void TraceServices::FSbTree::AddAlloc(const FAllocationItem * Alloc)
```

[Разбор связанной реализации](symbols-0988.md#sym-987666)

<a id="sym-987690"></a>

## TraceServices::FSbTree::GetColumnWidth

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 69 · function

```
uint32 TraceServices::FSbTree::GetColumnWidth() const
```

AST · строки 69–69

```
69 Возвращает 1 << ColumnShift
```

<a id="sym-987691"></a>

## TraceServices::FSbTree::GetCurrentColumn

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 70 · function

```
uint32 TraceServices::FSbTree::GetCurrentColumn() const
```

AST · строки 70–70

```
70 Возвращает CurrentColumn
```

<a id="sym-987692"></a>

## TraceServices::FSbTree::Query

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 72 · prototype

```
void TraceServices::FSbTree::Query(TArray<const FSbTreeCell * > & OutCells,const IAllocationsProvider::FQueryParams & Params) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987668)

<a id="sym-987693"></a>

## TraceServices::FSbTree::IterateCells

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 74 · prototype

```
void TraceServices::FSbTree::IterateCells(TArray<const FSbTreeCell * > & OutCells,int32 Column) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987669)

<a id="sym-987694"></a>

## TraceServices::FSbTree::IterateCells

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 75 · prototype

```
void TraceServices::FSbTree::IterateCells(TArray<const FSbTreeCell * > & OutCells,int32 StartColumn,int32 EndColumn) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987670)

<a id="sym-987695"></a>

## TraceServices::FSbTree::DebugPrint

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 77 · prototype

```
void TraceServices::FSbTree::DebugPrint() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987671)

<a id="sym-987696"></a>

## TraceServices::FSbTree::Validate

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 78 · prototype

```
void TraceServices::FSbTree::Validate() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987672)

<a id="sym-987697"></a>

## TraceServices::FSbTree::GetColumnsAtTime

Source/Developer/TraceServices/Private/Model/SbTree.h, строка 81 · prototype

```
int32 TraceServices::FSbTree::GetColumnsAtTime(double Time,int32 * OutStartColumn,int32 * OutEndColumn) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987667)

<a id="sym-987698"></a>

## TraceServices::FScreenshotProvider::FScreenshotProvider

Source/Developer/TraceServices/Private/Model/ScreenshotProvider.cpp, строка 12 · function

```
TraceServices::FScreenshotProvider::FScreenshotProvider(IAnalysisSession & InSession)
```

AST · строки 12–15

```
13 Инициализирует — : Session(InSession)
14 Пустое тело функции.
```

<a id="sym-987699"></a>

## TraceServices::FScreenshotProvider::AddScreenshot

Source/Developer/TraceServices/Private/Model/ScreenshotProvider.cpp, строка 17 · function

```
TSharedPtr<FScreenshot> TraceServices::FScreenshotProvider::AddScreenshot(uint32 Id)
```

AST · строки 17–21

```
19 Объявляет — TSharedPtr<FScreenshot> NewScreenshot = Screenshots.Add(Id, MakeShared<FScreenshot>());
20 Возвращает NewScreenshot
```

<a id="sym-987700"></a>

## TraceServices::FScreenshotProvider::AddScreenshotChunk

Source/Developer/TraceServices/Private/Model/ScreenshotProvider.cpp, строка 23 · function

```
void TraceServices::FScreenshotProvider::AddScreenshotChunk(uint32 Id,uint32 ChunkNum,uint16 Size,const TArrayView<const uint8> & ChunkData)
```

AST · строки 23–38

```
25 Объявляет — TSharedPtr<FScreenshot> *ScreenshotPtr = Screenshots.Find(Id);
27 Если (ScreenshotPtr == nullptr)
29   Завершает вызов без значения
32 Объявляет — TSharedPtr<FScreenshot> Screenshot = *ScreenshotPtr;
34 Объявляет — constexpr uint32 ChunkSize = TNumericLimits<uint16>::Max();
35 Вызывает check(Screenshot->Data.Num() == ChunkNum * ChunkSize)
37 Вызывает Screenshot->Data.Append(ChunkData.GetData(), Size)
```

<a id="sym-987701"></a>

## TraceServices::FScreenshotProvider::GetScreenshot

Source/Developer/TraceServices/Private/Model/ScreenshotProvider.cpp, строка 40 · function

```
const TSharedPtr<const FScreenshot> TraceServices::FScreenshotProvider::GetScreenshot(uint32 Id) const
```

AST · строки 40–50

```
42 Объявляет — const TSharedPtr<FScreenshot>* ScreenshotPtr = Screenshots.Find(Id);
44 Если (ScreenshotPtr == nullptr)
46   Возвращает nullptr
49 Возвращает *ScreenshotPtr
```

<a id="sym-987702"></a>

## TraceServices::GetScreenshotProviderName

Source/Developer/TraceServices/Private/Model/ScreenshotProvider.cpp, строка 52 · function

```
FName TraceServices::GetScreenshotProviderName()
```

AST · строки 52–56

```
54 Объявляет — static const FName Name("ScreenshotProvider");
55 Возвращает Name
```

<a id="sym-987703"></a>

## TraceServices::ReadScreenshotProvider

Source/Developer/TraceServices/Private/Model/ScreenshotProvider.cpp, строка 58 · function

```
const IScreenshotProvider & TraceServices::ReadScreenshotProvider(const IAnalysisSession & Session)
```

Границы Ctags · строки 58–61

```
60 Возвращает *Session.ReadProvider<IScreenshotProvider>(GetScreenshotProviderName())
```

<a id="sym-987704"></a>

## TraceServices::FScreenshotProvider::FScreenshotProvider

Source/Developer/TraceServices/Private/Model/ScreenshotProviderPrivate.h, строка 15 · prototype

```
TraceServices::FScreenshotProvider::FScreenshotProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987698)

<a id="sym-987705"></a>

## TraceServices::FScreenshotProvider::~FScreenshotProvider

Source/Developer/TraceServices/Private/Model/ScreenshotProviderPrivate.h, строка 16 · prototype

```
TraceServices::FScreenshotProvider::~FScreenshotProvider()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987706"></a>

## TraceServices::FScreenshotProvider::AddScreenshot

Source/Developer/TraceServices/Private/Model/ScreenshotProviderPrivate.h, строка 18 · prototype

```
TSharedPtr<FScreenshot> TraceServices::FScreenshotProvider::AddScreenshot(uint32 Id)
```

[Разбор связанной реализации](symbols-0988.md#sym-987699)

<a id="sym-987707"></a>

## TraceServices::FScreenshotProvider::AddScreenshotChunk

Source/Developer/TraceServices/Private/Model/ScreenshotProviderPrivate.h, строка 19 · prototype

```
void TraceServices::FScreenshotProvider::AddScreenshotChunk(uint32 Id,uint32 ChunkNum,uint16 Size,const TArrayView<const uint8> & ChunkData)
```

[Разбор связанной реализации](symbols-0988.md#sym-987700)

<a id="sym-987708"></a>

## TraceServices::FScreenshotProvider::GetScreenshot

Source/Developer/TraceServices/Private/Model/ScreenshotProviderPrivate.h, строка 20 · prototype

```
const TSharedPtr<const FScreenshot> TraceServices::FScreenshotProvider::GetScreenshot(uint32 Id) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987701)

<a id="sym-987709"></a>

## TraceServices::FStackSamplesProvider::FStackSamplesProvider

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 19 · function

```
TraceServices::FStackSamplesProvider::FStackSamplesProvider(IAnalysisSession & InSession)
```

AST · строки 19–25

```
20 Инициализирует — : Session(InSession) , Threads(Session.GetLinearAllocator(), 256) , StackFrames(Session.GetLinearAllocator(), 4 << 10)
24 Вызывает SetSamplingInterval(1000)
```

<a id="sym-987710"></a>

## TraceServices::FStackSamplesProvider::~FStackSamplesProvider

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 27 · function

```
TraceServices::FStackSamplesProvider::~FStackSamplesProvider()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-987711"></a>

## TraceServices::FStackSamplesProvider::SetSamplingInterval

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 31 · function

```
void TraceServices::FStackSamplesProvider::SetSamplingInterval(uint32 Microseconds)
```

AST · строки 31–35

```
33 Записывает в SamplingIntervalUsec значение Microseconds
34 Записывает в MaxSampleDuration значение (double)Microseconds / 1000000.0
```

<a id="sym-987712"></a>

## TraceServices::FStackSamplesProvider::GetStackFrameCount

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 37 · function

```
uint32 TraceServices::FStackSamplesProvider::GetStackFrameCount() const
```

AST · строки 37–42

```
39 Вызывает ReadAccessCheck()
41 Возвращает static_cast<uint32>(StackFrames.Num())
```

<a id="sym-987713"></a>

## TraceServices::FStackSamplesProvider::EnumerateStackFrames

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 44 · function

```
void TraceServices::FStackSamplesProvider::EnumerateStackFrames(TFunctionRef<void (const FStackSampleFrame & Frame)> Callback) const
```

AST · строки 44–55

```
46 Вызывает ReadAccessCheck()
48 Объявляет — auto It = StackFrames.GetIterator();
49 Объявляет — const FStackSampleFrame* StackFrame = It.GetCurrentItem();
50 Цикл с условием — while (StackFrame)
52   Вызывает Callback(*StackFrame)
53   Записывает в StackFrame значение It.NextItem()
```

<a id="sym-987714"></a>

## TraceServices::FStackSamplesProvider::GetThreadCount

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 57 · function

```
uint32 TraceServices::FStackSamplesProvider::GetThreadCount() const
```

AST · строки 57–62

```
59 Вызывает ReadAccessCheck()
61 Возвращает static_cast<uint32>(Threads.Num())
```

<a id="sym-987715"></a>

## TraceServices::FStackSamplesProvider::EnumerateThreads

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 64 · function

```
void TraceServices::FStackSamplesProvider::EnumerateThreads(TFunctionRef<void (const FStackSampleThread & Thread)> Callback) const
```

AST · строки 64–75

```
66 Вызывает ReadAccessCheck()
68 Объявляет — auto It = Threads.GetIterator();
69 Объявляет — const FStackSamplesProviderThread* Thread = It.GetCurrentItem();
70 Цикл с условием — while (Thread)
72   Вызывает Callback(FStackSampleThread{ Thread->GetSystemThreadId(), Thread->GetName(), Thread->GetTimeline() })
73   Записывает в Thread значение It.NextItem()
```

<a id="sym-987716"></a>

## TraceServices::FStackSamplesProvider::GetTimelineCount

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 77 · function

```
uint32 TraceServices::FStackSamplesProvider::GetTimelineCount() const
```

AST · строки 77–82

```
79 Вызывает ReadAccessCheck()
81 Возвращает static_cast<uint32>(Timelines.Num())
```

<a id="sym-987717"></a>

## TraceServices::FStackSamplesProvider::EnumerateTimelines

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 84 · function

```
void TraceServices::FStackSamplesProvider::EnumerateTimelines(TFunctionRef<void (const FStackSampleTimeline & Timeline,const FStackSampleThread & Thread)> Callback) const
```

AST · строки 84–93

```
86 Вызывает ReadAccessCheck()
88 Перебор — for (const FStackSamplesProviderThread* Thread : Timelines)
90   Вызывает check(Thread->GetTimeline() != nullptr)
91   Вызывает Callback(*Thread->GetTimeline(), FStackSampleThread{ Thread->GetSystemThreadId(), Thread->GetName(), Thread->GetTimeline() })
```

<a id="sym-987718"></a>

## TraceServices::FStackSamplesProvider::GetTimeline

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 95 · function

```
const FStackSampleTimeline * TraceServices::FStackSamplesProvider::GetTimeline(uint32 SystemThreadId) const
```

AST · строки 95–106

```
97 Вызывает ReadAccessCheck()
99 Объявляет — FStackSamplesProviderThread*const* FoundThread = ThreadsBySystemId.Find(SystemThreadId);
100 Если (!FoundThread)
102   Возвращает nullptr
105 Возвращает (*FoundThread)->GetTimeline()
```

<a id="sym-987719"></a>

## TraceServices::FStackSamplesProvider::GetOrAddThread

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 108 · function

```
FStackSamplesProviderThread & TraceServices::FStackSamplesProvider::GetOrAddThread(uint32 SystemThreadId)
```

Границы Ctags · строки 108–119

```
110 Объявляет — FStackSamplesProviderThread** FoundThread = ThreadsBySystemId.Find(SystemThreadId);
111 Если (FoundThread)
113   Возвращает **FoundThread
116 Объявляет — FStackSamplesProviderThread& NewThread = Threads.EmplaceBack(FStackSamplesProviderThread{ SystemThreadId });
117 Вызывает ThreadsBySystemId.Add(SystemThreadId, &NewThread)
118 Возвращает NewThread
```

<a id="sym-987720"></a>

## TraceServices::FStackSamplesProvider::AddThreadName

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 121 · function

```
void TraceServices::FStackSamplesProvider::AddThreadName(uint32 SystemThreadId,uint32 SystemProcessId,FStringView Name)
```

AST · строки 121–127

```
123 Вызывает EditAccessCheck()
125 Объявляет — FStackSamplesProviderThread& Thread = GetOrAddThread(SystemThreadId);
126 Записывает в Thread.Name значение Session.StoreString(Name)
```

<a id="sym-987721"></a>

## TraceServices::FStackSamplesProvider::GetOrAddStackFrame

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 129 · function

```
FStackSampleFrame & TraceServices::FStackSamplesProvider::GetOrAddStackFrame(uint64 Address)
```

Границы Ctags · строки 129–155

```
131 Объявляет — FStackSampleFrame** FoundStackFrame = StackFramesByAddress.Find(Address);
132 Если (FoundStackFrame)
134   Возвращает **FoundStackFrame
137 Объявляет — FStackSampleFrame& NewStackFrame = StackFrames.EmplaceBack(FStackSampleFrame{ Address });
138 Вызывает StackFramesByAddress.Add(Address, &NewStackFrame)
140 Если (ModuleProvider)
144   Записывает в NewStackFrame.Symbol значение ModuleProvider->GetSymbol(Address)
146 Иначе
148   Объявляет — static const FResolvedSymbol NeverResolveSymbol(ESymbolQueryResult::NotLoaded, nullptr, nullptr, nullptr, 0, EResolvedSymbolFilterStatus::NotFiltered);
149   Записывает в NewStackFrame.Symbol значение &NeverResolveSymbol
152 Вызывает CreateTimer(NewStackFrame)
154 Возвращает NewStackFrame
```

<a id="sym-987722"></a>

## TraceServices::FStackSamplesProvider::AddStackSample

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 157 · function

```
void TraceServices::FStackSamplesProvider::AddStackSample(uint32 SystemThreadId,double Time,uint32 Count,const uint64 * Addresses)
```

AST · строки 157–245

```
159 Вызывает EditAccessCheck()
161 Если (!EditableTimingProfilerProvider)
163   Записывает в EditableTimingProfilerProvider значение EditTimingProfilerProvider(Session)
165 Если (!ModuleProvider)
167   Записывает в ModuleProvider значение const_cast<IModuleProvider*>(ReadModuleProvider(Session))
170 Объявляет — FStackSamplesProviderThread& Thread = GetOrAddThread(SystemThreadId);
171 Если (!Thread.Timeline.IsValid())
173   Записывает в Thread.Timeline значение MakeShared<FStackSamplesTimeline>(Session.GetLinearAllocator())
174   Вызывает Timelines.Add(&Thread)
177 Объявляет — TArray<uint64> Callstack;
178 Вызывает Callstack.Reserve(Count)
179 Цикл — for (int32 StackIndex = int32(Count) - 1; StackIndex >= 0; --StackIndex)
181   Вызывает Callstack.Add(Addresses[StackIndex])
184 Объявляет — const int32 LastSampleStackSize = Thread.LastSampleStack.Num();
185 Объявляет — const int32 NewSampleStackSize = Callstack.Num();
188 Если (!ensure(Time >= Thread.LastSampleTime))
190   Вызывает UE_LOGF(LogTraceServices, Warning, "[StackSampling] Time should increase monotonically (SysThreadId=0x%X, Time=%f < %f)!", SystemThreadId, Time, Thread.LastSampleTime)
191   Записывает в Time значение Thread.LastSampleTime
194 Объявляет — const double LastSampleEndTime = Thread.LastSampleTime + MaxSampleDuration/2;
195 Объявляет — const double CurrentSampleStartTime = FMath::Max(0.0, Time - MaxSampleDuration/2);
197 Объявляет — constexpr double Tolerance = 0.5;
199 Объявляет — int32 StartNewStackIndex = 0;
200 Если (CurrentSampleStartTime - MaxSampleDuration * Tolerance <= LastSampleEndTime)
202   Цикл — for (int32 StackIndex = 0; StackIndex < LastSampleStackSize; ++StackIndex)
204     Если ((StackIndex >= NewSampleStackSize) || (Callstack[StackIndex] != Thread.LastSampleStack[StackIndex]))
207       Выходит из ближайшего цикла или switch — break;
209     Записывает в StartNewStackIndex значение StackIndex + 1
213 Объявляет — const double MidTime = (Thread.LastSampleTime + Time) / 2.0;
214 Объявляет — const double EndTime = FMath::Min(LastSampleEndTime, MidTime);
215 Объявляет — const double StartTime = FMath::Max(CurrentSampleStartTime, MidTime);
217 Цикл — for (int32 StackIndex = StartNewStackIndex; StackIndex < LastSampleStackSize; ++StackIndex)
219   Вызывает Thread.Timeline->AppendEndEvent(EndTime)
221 Цикл — for (int32 StackIndex = StartNewStackIndex; StackIndex < NewSampleStackSize; ++StackIndex)
223   Объявляет — FStackSampleFrame& StackFrame = GetOrAddStackFrame(Callstack[StackIndex]);
224   Объявляет — FTimingProfilerEvent Event;
225   Записывает в Event.TimerIndex значение StackFrame.TimerId
226   Вызывает Thread.Timeline->AppendBeginEvent(StartTime, Event)
230 Если (StartNewStackIndex < LastSampleStackSize)
232   Вызывает Thread.LastSampleStack.RemoveAt(StartNewStackIndex, LastSampleStackSize - StartNewStackIndex, EAllowShrinking::No)
234 Цикл — for (int32 StackIndex = StartNewStackIndex; StackIndex < NewSampleStackSize; ++StackIndex)
236   Вызывает Thread.LastSampleStack.Push(Callstack[StackIndex])
239 Записывает в Thread.LastSampleTime значение Time
242 Записывает в MaxStackSize значение FMath::Max(MaxStackSize, NewSampleStackSize)
243 Обновляет TotalNumFrames операцией += с static_cast<uint32>(NewSampleStackSize)
244 Операция — TotalNumSamples++
```

<a id="sym-987723"></a>

## TraceServices::FStackSamplesProvider::CreateTimer

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 247 · function

```
void TraceServices::FStackSamplesProvider::CreateTimer(FStackSampleFrame & StackFrame)
```

AST · строки 247–262

```
249 Вызывает EndEdit()
252 Объявляет — FAnalysisSessionEditScope _(Session);
253 Записывает в StackFrame.TimerId значение EditableTimingProfilerProvider->AddTimer(ETimingProfilerTimerType::CpuSampling)
256 Если (!UpdateTimerName(StackFrame, true))
258   Вызывает PendingTimers.Add(&StackFrame)
261 Вызывает BeginEdit()
```

<a id="sym-987724"></a>

## TraceServices::FStackSamplesProvider::UpdateTimerName

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 264 · function

```
bool TraceServices::FStackSamplesProvider::UpdateTimerName(FStackSampleFrame & StackFrame,bool bFirstTime)
```

AST · строки 264–327

```
266 Объявляет — bool bIsPending = false;
268 Объявляет — FString TimerName;
269 Если (!StackFrame.Symbol)
271   Записывает в TimerName значение FString::Printf(TEXT("0x%llX"), StackFrame.Address)
273 Иначе
275   Выбор ветви — switch (StackFrame.Symbol->GetResult())
277     Ветка TraceServices::ESymbolQueryResult::Pending
278       Если (bFirstTime)
280         Записывает в TimerName значение FString::Printf(TEXT("0x%llX pending..."), StackFrame.Address)
282       Записывает в bIsPending значение true
283       Выходит из ближайшего цикла или switch — break;
285     Ветка TraceServices::ESymbolQueryResult::OK
286       Записывает в TimerName значение FString::Printf(TEXT("%s (%s / 0x%llX)"), StackFrame.Symbol->Name ? StackFrame.Symbol->Name : TEXT("N/A"), StackFrame.Symbol->Module ? StackFrame.Symbol->Module : TEXT("N/A"), StackFrame.Address)
291       Объявляет — FAnalysisSessionEditScope _(Session);
292       Вызывает EditableTimingProfilerProvider->SetTimerLocation(StackFrame.TimerId, StackFrame.Symbol->File, StackFrame.Symbol->Line)
294       Выходит из ближайшего цикла или switch — break;
296     Ветка TraceServices::ESymbolQueryResult::NotLoaded
297       Записывает в TimerName значение FString::Printf(TEXT("%s / 0x%llX NotLoaded"), StackFrame.Symbol->Module ? StackFrame.Symbol->Module : TEXT("N/A"), StackFrame.Address)
300       Выходит из ближайшего цикла или switch — break;
302     Ветка TraceServices::ESymbolQueryResult::Mismatch
303       Записывает в TimerName значение FString::Printf(TEXT("%s / 0x%llX Mismatch"), StackFrame.Symbol->Module ? StackFrame.Symbol->Module : TEXT("N/A"), StackFrame.Address)
306       Выходит из ближайшего цикла или switch — break;
308     Ветка TraceServices::ESymbolQueryResult::NotFound
309       Записывает в TimerName значение FString::Printf(TEXT("%s / 0x%llX NotFound"), StackFrame.Symbol->Module ? StackFrame.Symbol->Module : TEXT("N/A"), StackFrame.Address)
312       Выходит из ближайшего цикла или switch — break;
314     Ветка default
315       Записывает в TimerName значение FString::Printf(TEXT("0x%llX Invalid !!!"), StackFrame.Address)
316       Выходит из ближайшего цикла или switch — break;
320 Если (!bIsPending || bFirstTime)
322   Объявляет — FAnalysisSessionEditScope _(Session);
323   Вызывает EditableTimingProfilerProvider->SetTimerName(StackFrame.TimerId, TimerName)
326 Возвращает !bIsPending
```

<a id="sym-987725"></a>

## TraceServices::FStackSamplesProvider::UpdatePendingTimers

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 329 · function

```
bool TraceServices::FStackSamplesProvider::UpdatePendingTimers()
```

AST · строки 329–344

```
331 Цикл — for (int32 Index = 0; Index < PendingTimers.Num(); ++Index)
333   Объявляет — FStackSampleFrame& Frame = *PendingTimers[Index];
335   Если (UpdateTimerName(Frame, false))
337     Записывает в PendingTimers[Index] значение PendingTimers[PendingTimers.Num() - 1]
338     Вызывает PendingTimers.RemoveAt(PendingTimers.Num() - 1, EAllowShrinking::No)
339     Операция — --Index
343 Возвращает PendingTimers.Num() > 0
```

<a id="sym-987726"></a>

## TraceServices::FStackSamplesProvider::OnAnalysisEnd

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 346 · function

```
double TraceServices::FStackSamplesProvider::OnAnalysisEnd()
```

AST · строки 346–371

```
348 Вызывает EditAccessCheck()
350 Объявляет — double MaxEndTime = 0.0;
352 Перебор — for (FStackSamplesProviderThread* Thread : Timelines)
354   Вызывает check(Thread->Timeline)
356   Объявляет — const double LastSampleEndTime = Thread->LastSampleTime + MaxSampleDuration / 2;
357   Записывает в MaxEndTime значение FMath::Max(MaxEndTime, LastSampleEndTime)
359   Цикл — for (int32 Index = Thread->LastSampleStack.Num(); Index > 0; --Index)
361     Вызывает Thread->Timeline->AppendEndEvent(LastSampleEndTime)
363   Вызывает Thread->LastSampleStack.Reset()
366 Вызывает UE_LOGF(LogTraceServices, Log, "[StackSampling] max stack size: %d frames", MaxStackSize)
367 Вызывает UE_LOGF(LogTraceServices, Log, "[StackSampling] Analysis completed (%llu timers, %d timelines, %llu threads, %llu stack samples, %llu stack frames).", StackFrames.Num(), Timelines.Num(), Threads.Num(), TotalNumSamples, TotalNumFrames)
370 Возвращает MaxEndTime
```

<a id="sym-987727"></a>

## TraceServices::GetStackSamplesProviderName

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 373 · function

```
FName TraceServices::GetStackSamplesProviderName()
```

AST · строки 373–377

```
375 Объявляет — static const FName Name("StackSamplesProvider");
376 Возвращает Name
```

<a id="sym-987728"></a>

## TraceServices::ReadStackSamplesProvider

Source/Developer/TraceServices/Private/Model/StackSamples.cpp, строка 379 · function

```
const IStackSamplesProvider * TraceServices::ReadStackSamplesProvider(const IAnalysisSession & Session)
```

AST · строки 379–382

```
381 Возвращает Session.ReadProvider<IStackSamplesProvider>(GetStackSamplesProviderName())
```

<a id="sym-987729"></a>

## TraceServices::FStackSamplesProviderThread::FStackSamplesProviderThread

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 30 · function

```
TraceServices::FStackSamplesProviderThread::FStackSamplesProviderThread(uint32 InSystemThreadId)
```

AST · строки 30–33

```
31 Инициализирует — : SystemThreadId(InSystemThreadId)
32 Пустое тело функции.
```

<a id="sym-987730"></a>

## TraceServices::FStackSamplesProviderThread::~FStackSamplesProviderThread

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 34 · prototype

```
TraceServices::FStackSamplesProviderThread::~FStackSamplesProviderThread()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987731"></a>

## TraceServices::FStackSamplesProviderThread::GetSystemThreadId

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 36 · function

```
uint32 TraceServices::FStackSamplesProviderThread::GetSystemThreadId() const
```

AST · строки 36–36

```
36 Возвращает SystemThreadId
```

<a id="sym-987732"></a>

## TraceServices::FStackSamplesProviderThread::GetName

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 37 · function

```
const TCHAR * TraceServices::FStackSamplesProviderThread::GetName() const
```

AST · строки 37–37

```
37 Возвращает Name
```

<a id="sym-987733"></a>

## TraceServices::FStackSamplesProviderThread::GetTimeline

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 38 · function

```
FStackSamplesTimeline * TraceServices::FStackSamplesProviderThread::GetTimeline() const
```

Возвращает результат Timeline.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает Timeline.Get()
```

<a id="sym-987734"></a>

## TraceServices::FStackSamplesProvider::FStackSamplesProvider

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 53 · prototype

```
TraceServices::FStackSamplesProvider::FStackSamplesProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987709)

<a id="sym-987735"></a>

## TraceServices::FStackSamplesProvider::~FStackSamplesProvider

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 54 · prototype

```
TraceServices::FStackSamplesProvider::~FStackSamplesProvider()
```

[Разбор связанной реализации](symbols-0988.md#sym-987710)

<a id="sym-987736"></a>

## TraceServices::FStackSamplesProvider::BeginRead

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 59 · function

```
void TraceServices::FStackSamplesProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GStackSamplesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает Lock.BeginRead(GStackSamplesProviderLockState)
```

<a id="sym-987737"></a>

## TraceServices::FStackSamplesProvider::EndRead

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 60 · function

```
void TraceServices::FStackSamplesProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GStackSamplesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает Lock.EndRead(GStackSamplesProviderLockState)
```

<a id="sym-987738"></a>

## TraceServices::FStackSamplesProvider::ReadAccessCheck

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 61 · function

```
void TraceServices::FStackSamplesProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GStackSamplesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает Lock.ReadAccessCheck(GStackSamplesProviderLockState)
```

<a id="sym-987739"></a>

## TraceServices::FStackSamplesProvider::GetStackFrameCount

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 63 · prototype

```
uint32 TraceServices::FStackSamplesProvider::GetStackFrameCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987712)

<a id="sym-987740"></a>

## TraceServices::FStackSamplesProvider::EnumerateStackFrames

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 64 · prototype

```
void TraceServices::FStackSamplesProvider::EnumerateStackFrames(TFunctionRef<void (const FStackSampleFrame & Frame)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987713)

<a id="sym-987741"></a>

## TraceServices::FStackSamplesProvider::GetThreadCount

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 66 · prototype

```
uint32 TraceServices::FStackSamplesProvider::GetThreadCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987714)

<a id="sym-987742"></a>

## TraceServices::FStackSamplesProvider::EnumerateThreads

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 67 · prototype

```
void TraceServices::FStackSamplesProvider::EnumerateThreads(TFunctionRef<void (const FStackSampleThread & Thread)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987715)

<a id="sym-987743"></a>

## TraceServices::FStackSamplesProvider::GetTimelineCount

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 69 · prototype

```
uint32 TraceServices::FStackSamplesProvider::GetTimelineCount() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987716)

<a id="sym-987744"></a>

## TraceServices::FStackSamplesProvider::EnumerateTimelines

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 70 · prototype

```
void TraceServices::FStackSamplesProvider::EnumerateTimelines(TFunctionRef<void (const FStackSampleTimeline & Timeline,const FStackSampleThread & Thread)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987717)

<a id="sym-987745"></a>

## TraceServices::FStackSamplesProvider::GetTimeline

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 71 · prototype

```
const FStackSampleTimeline * TraceServices::FStackSamplesProvider::GetTimeline(uint32 SystemThreadId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987718)

<a id="sym-987746"></a>

## TraceServices::FStackSamplesProvider::BeginEdit

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 76 · function

```
void TraceServices::FStackSamplesProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GStackSamplesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 76–76

```
76 Вызывает Lock.BeginWrite(GStackSamplesProviderLockState)
```

<a id="sym-987747"></a>

## TraceServices::FStackSamplesProvider::EndEdit

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 77 · function

```
void TraceServices::FStackSamplesProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GStackSamplesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает Lock.EndWrite(GStackSamplesProviderLockState)
```

<a id="sym-987748"></a>

## TraceServices::FStackSamplesProvider::EditAccessCheck

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 78 · function

```
void TraceServices::FStackSamplesProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GStackSamplesProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает Lock.WriteAccessCheck(GStackSamplesProviderLockState)
```

<a id="sym-987749"></a>

## TraceServices::FStackSamplesProvider::SetSamplingInterval

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 80 · prototype

```
void TraceServices::FStackSamplesProvider::SetSamplingInterval(uint32 Microseconds)
```

[Разбор связанной реализации](symbols-0988.md#sym-987711)

<a id="sym-987750"></a>

## TraceServices::FStackSamplesProvider::AddThreadName

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 81 · prototype

```
void TraceServices::FStackSamplesProvider::AddThreadName(uint32 SystemThreadId,uint32 SystemProcessId,FStringView Name)
```

[Разбор связанной реализации](symbols-0988.md#sym-987720)

<a id="sym-987751"></a>

## TraceServices::FStackSamplesProvider::AddStackSample

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 82 · prototype

```
void TraceServices::FStackSamplesProvider::AddStackSample(uint32 SystemThreadId,double Time,uint32 Count,const uint64 * Addresses)
```

[Разбор связанной реализации](symbols-0988.md#sym-987722)

<a id="sym-987752"></a>

## TraceServices::FStackSamplesProvider::OnAnalysisEnd

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 83 · prototype

```
double TraceServices::FStackSamplesProvider::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0988.md#sym-987726)

<a id="sym-987753"></a>

## TraceServices::FStackSamplesProvider::UpdatePendingTimers

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 85 · prototype

```
bool TraceServices::FStackSamplesProvider::UpdatePendingTimers()
```

[Разбор связанной реализации](symbols-0988.md#sym-987725)

<a id="sym-987754"></a>

## TraceServices::FStackSamplesProvider::GetOrAddThread

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 90 · prototype

```
FStackSamplesProviderThread & TraceServices::FStackSamplesProvider::GetOrAddThread(uint32 SystemThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987719)

<a id="sym-987755"></a>

## TraceServices::FStackSamplesProvider::GetOrAddStackFrame

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 91 · prototype

```
FStackSampleFrame & TraceServices::FStackSamplesProvider::GetOrAddStackFrame(uint64 Address)
```

[Разбор связанной реализации](symbols-0988.md#sym-987721)

<a id="sym-987756"></a>

## TraceServices::FStackSamplesProvider::CreateTimer

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 92 · prototype

```
void TraceServices::FStackSamplesProvider::CreateTimer(FStackSampleFrame & StackFrame)
```

[Разбор связанной реализации](symbols-0988.md#sym-987723)

<a id="sym-987757"></a>

## TraceServices::FStackSamplesProvider::UpdateTimerName

Source/Developer/TraceServices/Private/Model/StackSamplesPrivate.h, строка 93 · prototype

```
bool TraceServices::FStackSamplesProvider::UpdateTimerName(FStackSampleFrame & StackFrame,bool bFirstTime)
```

[Разбор связанной реализации](symbols-0988.md#sym-987724)

<a id="sym-987758"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY(LogSymslib)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-987759"></a>

## TraceServices::__anon05800a8c0111::FAutoMappedFile::Load

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 66 · function

```
bool TraceServices::__anon05800a8c0111::FAutoMappedFile::Load(const TCHAR * FileName)
```

AST · строки 66–80

```
68 Объявляет — FOpenMappedResult Result = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx(FileName);
69 Если (Result.HasValue())
71   Записывает в Handle значение Result.StealValue()
72   Вызывает Region.Reset(Handle->MapRegion(0, Handle->GetFileSize()))
74 Иначе
76   Вызывает Handle.Reset()
77   Вызывает Region.Reset()
79 Возвращает Region.IsValid()
```

<a id="sym-987760"></a>

## TraceServices::__anon05800a8c0111::FAutoMappedFile::GetData

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 82 · function

```
SYMS_String8 TraceServices::__anon05800a8c0111::FAutoMappedFile::GetData() const
```

AST · строки 82–87

```
84 Возвращает Region.IsValid() ? syms_str8((SYMS_U8*)Region->GetMappedPtr(), Region->GetMappedSize()) : syms_str8(nullptr, 0)
```

<a id="sym-987761"></a>

## TraceServices::__anon05800a8c0111::FindBinaryFileInPath

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 90 · function

```
FString TraceServices::__anon05800a8c0111::FindBinaryFileInPath(const FString & File,const FString & SearchPath,const FString & Platform)
```

AST · строки 90–157

```
92 Объявляет — IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
99 Объявляет — FString NonStrippedFile = FPaths::SetExtension(File, TEXT("debug"));
100 Объявляет — FString Result = FPaths::Combine(SearchPath, NonStrippedFile);
101 Если (PlatformFile->FileExists(*Result))
103   Возвращает Result
107 Объявляет — FString FileName = FPaths::GetCleanFilename(File);
112 Если (!SearchPath.EndsWith(TEXT(".pdb")))
114   Если (PlatformFile->FileExists(*SearchPath))
116     Возвращает SearchPath
122 Объявляет — FString Result = FPaths::Combine(SearchPath, FileName);
123 Если (PlatformFile->FileExists(*Result))
125   Возвращает Result
132 Объявляет — FString Result = FPaths::Combine(FPaths::GetPath(SearchPath), FileName);
133 Если (PlatformFile->FileExists(*Result))
135   Возвращает Result
140 Если (FPaths::IsRelative(File))
142   Объявляет — FString Result = FPaths::Combine(SearchPath, File);
143   Если (PlatformFile->FileExists(*Result))
145     Возвращает Result
150 Если (PlatformFile->FileExists(*File))
152   Возвращает File
156 Возвращает FString()
```

<a id="sym-987762"></a>

## TraceServices::__anon05800a8c0111::FindSymbolFileInPath

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 159 · function

```
FString TraceServices::__anon05800a8c0111::FindSymbolFileInPath(const FString & File,const FString & SearchPath)
```

AST · строки 159–200

```
161 Объявляет — IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
162 Объявляет — FString SearchPathBase;
165 Если (PlatformFile->FileExists(*SearchPath))
168   Если (FPaths::GetCleanFilename(SearchPath) == FPaths::GetCleanFilename(File))
170     Возвращает SearchPath
174   Записывает в SearchPathBase значение FPaths::GetPath(SearchPath)
176 Иначе
178   Записывает в SearchPathBase значение SearchPath
182 Объявляет — FString FileName = FPaths::GetCleanFilename(File);
185 Объявляет — FString Result = FPaths::Combine(SearchPathBase, FileName);
186 Если (PlatformFile->FileExists(*Result))
188   Возвращает Result
192 Записывает в Result значение FPaths::Combine(SearchPathBase, File)
193 Если (PlatformFile->FileExists(*Result))
195   Возвращает Result
199 Возвращает FString()
```

<a id="sym-987763"></a>

## TraceServices::__anon05800a8c0111::FindFileInEngineFolder

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 203 · function

```
FString TraceServices::__anon05800a8c0111::FindFileInEngineFolder(const FString & FilePath,const FString & SearchPath,const FString & Platform,const FString & Project)
```

AST · строки 203–224

```
205 Объявляет — IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
207 Объявляет — FString File = FPaths::GetCleanFilename(FilePath);
210 Объявляет — FString Result = FPaths::Combine(SearchPath, TEXT("Engine"), TEXT("Binaries"), Platform, File);
211 Если (PlatformFile->FileExists(*Result))
213   Возвращает Result
217 Записывает в Result значение FPaths::Combine(SearchPath, Project, TEXT("Binaries"), Platform, File)
218 Если (PlatformFile->FileExists(*Result))
220   Возвращает Result
223 Возвращает FString()
```

<a id="sym-987764"></a>

## TraceServices::__anon05800a8c0111::FindWindowsSymbolFile

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 230 · function

```
FString TraceServices::__anon05800a8c0111::FindWindowsSymbolFile(const FString & GuidPath,const FString & SearchPath)
```

AST · строки 230–257

```
232 Объявляет — IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
234 Если (SearchPath.StartsWith(TEXT("srv*")) || SearchPath.StartsWith(TEXT("cache*")))
236   Объявляет — TArray<FString> Srv;
237   Вызывает SearchPath.RightChop(4).ParseIntoArray(Srv, TEXT("*"))
238   Перебор — for (const FString& Path : Srv)
240     Объявляет — FString FilePath = FPaths::Combine(Path, GuidPath);
241     Если (PlatformFile->FileExists(*FilePath))
243       Возвращает FilePath
247 Иначе
247   Если (SearchPath.Contains(TEXT("*")))
249     Объявляет — FString FilePath = FPaths::Combine(SearchPath, GuidPath);
250     Если (PlatformFile->FileExists(*FilePath))
252       Возвращает FilePath
256 Возвращает FString()
```

<a id="sym-987765"></a>

## TraceServices::__anon05800a8c0111::LoadBinary

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 259 · function

```
bool TraceServices::__anon05800a8c0111::LoadBinary(const TCHAR * ModuleFullName,SYMS_Arena * Arena,SYMS_ParseBundle & Bundle,TArray<FAutoMappedFile> & Files,const FString & SearchPath,const FString & Platform,const FString & AppName)
```

AST · строки 259–306

```
261 Объявляет — FString FilePath = ModuleFullName;
262 Объявляет — bool bFileFound = false;
265 Если (FilePath.EndsWith(TEXT("eboot.bin")) && !Platform.IsEmpty() && !AppName.IsEmpty())
267   Записывает в FilePath значение FPaths::Combine(FPaths::GetPath(FilePath), FString::Printf(TEXT("%s.self"), *AppName))
271 Объявляет — FString BinaryPath = FindBinaryFileInPath(FilePath, SearchPath, Platform);
272 Если (BinaryPath.IsEmpty() && !Platform.IsEmpty())
274   Записывает в BinaryPath значение FindFileInEngineFolder(FilePath, SearchPath, Platform, AppName)
276 Записывает в bFileFound значение !BinaryPath.IsEmpty()
278 Если (!bFileFound)
280   Вызывает UE_LOGF(LogSymslib, Verbose, "Binary file '%ls' not found", *FilePath)
281   Возвращает false
284 Объявляет — FAutoMappedFile& File = Files.AddDefaulted_GetRef();
285 Если (!File.Load(*BinaryPath))
287   Вызывает UE_LOGF(LogSymslib, Warning, "Failed to load binary file '%ls'", *BinaryPath)
288   Возвращает false
291 Объявляет — SYMS_FileAccel* Accel = syms_file_accel_from_data(Arena, File.GetData());
292 Объявляет — SYMS_BinAccel* BinAccel = syms_bin_accel_from_file(Arena, File.GetData(), Accel);
293 Если (!syms_accel_is_good(BinAccel))
295   Вызывает UE_LOGF(LogSymslib, Warning, "Cannot parse binary file '%ls'", *BinaryPath)
296   Возвращает false
300 Записывает в File.FilePath значение BinaryPath
302 Записывает в Bundle.bin_data значение File.GetData()
303 Записывает в Bundle.bin значение BinAccel
305 Возвращает true
```

<a id="sym-987766"></a>

## TraceServices::__anon05800a8c0111::LoadDebug

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 308 · function

```
bool TraceServices::__anon05800a8c0111::LoadDebug(SYMS_Arena * Arena,SYMS_ParseBundle & Bundle,TArray<FAutoMappedFile> & Files,const FString & SearchPath)
```

AST · строки 308–404

```
310 Если (syms_bin_is_dbg(Bundle.bin))
313   Записывает в Bundle.dbg значение syms_dbg_accel_from_bin(Arena, Files[0].GetData(), Bundle.bin)
314   Записывает в Bundle.dbg_data значение Bundle.bin_data
315   Вызывает UE_LOGF(LogSymslib, Verbose, "Binary file '%ls' has debug info built-in", *Files[0].FilePath)
316   Возвращает true
320 Объявляет — SYMS_ExtFileList List = syms_ext_file_list_from_bin(Arena, Files[0].GetData(), Bundle.bin);
321 Если (!List.first)
323   Вызывает UE_LOGF(LogSymslib, Warning, "Binary file '%ls' built without debug info", *Files[0].FilePath)
324   Возвращает false
326 Объявляет — SYMS_ExtFile ExtFile = List.first->ext_file;
329 Объявляет — FString FilePath = ANSI_TO_TCHAR(reinterpret_cast<char*>(ExtFile.file_name.str));
332 Объявляет — FString BinaryPath = FPaths::GetPath(Files[0].FilePath);
333 Объявляет — FString DebugPath = FindSymbolFileInPath(FilePath, BinaryPath);
335 Если (DebugPath.IsEmpty())
338   Записывает в DebugPath значение FindSymbolFileInPath(FilePath, SearchPath)
341 Если (DebugPath.IsEmpty())
344   Если (Bundle.bin->format == SYMS_FileFormat_PE && SearchPath.Contains(TEXT("*")))
346     Объявляет — SYMS_PeBinAccel* PeAccel = reinterpret_cast<SYMS_PeBinAccel*>(Bundle.bin);
348     Объявляет — SYMS_PeGuid* Guid = &PeAccel->dbg_guid;
349     Объявляет — SYMS_U32 Age = PeAccel->dbg_age;
351     Объявляет — FString FileName = FPaths::GetCleanFilename(FilePath);
352     Объявляет — FString GuidPath = FString::Printf(TEXT("%s/%08X%04X%04X%02X%02X%02X%02X%02X%02X%02X%02X%X/%s"), *FileName, Guid->data1, Guid->data2, Guid->data3, Guid->data4[0], Guid->data4[1], Guid->data4[2], Guid->data4[3], Guid->data4[4], Guid->data4[5], Guid->data4[6], Guid->data4[7], Age, *FileName);
359     Записывает в DebugPath значение FindWindowsSymbolFile(GuidPath, SearchPath)
363 Если (DebugPath.IsEmpty())
365   Вызывает UE_LOGF(LogSymslib, Verbose, "Debug symbols file '%ls' not found", *FilePath)
366   Возвращает false
369 Объявляет — FAutoMappedFile& File = Files.AddDefaulted_GetRef();
370 Если (!File.Load(*DebugPath))
372   Вызывает UE_LOGF(LogSymslib, Warning, "Failed to load debug symbols file '%ls'", *DebugPath)
373   Возвращает false
376 Объявляет — SYMS_FileAccel* Accel = syms_file_accel_from_data(Arena, File.GetData());
377 Объявляет — SYMS_DbgAccel* DbgAccel = syms_dbg_accel_from_file(Arena, File.GetData(), Accel);
378 Если (!syms_accel_is_good(DbgAccel))
382   Если (syms_file_is_bin(Accel))
384     Объявляет — SYMS_BinAccel* DbgBin = syms_bin_accel_from_file(Arena, File.GetData(), Accel);
385     Если (syms_accel_is_good(DbgBin) && syms_bin_is_dbg(DbgBin))
387       Записывает в DbgAccel значение syms_dbg_accel_from_bin(Arena, File.GetData(), DbgBin)
391   Если (!syms_accel_is_good(DbgAccel))
393     Вызывает UE_LOGF(LogSymslib, Warning, "Cannot parse debug symbols file '%ls'", *DebugPath)
394     Возвращает false
398 Записывает в File.FilePath значение DebugPath
400 Записывает в Bundle.dbg значение DbgAccel
401 Записывает в Bundle.dbg_data значение File.GetData()
403 Возвращает true
```

<a id="sym-987767"></a>

## TraceServices::__anon05800a8c0111::MatchImageId

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 406 · function

```
bool TraceServices::__anon05800a8c0111::MatchImageId(const TArray<uint8> & ImageId,SYMS_ParseBundle DataParsed)
```

AST · строки 406–484

```
408 Если (DataParsed.dbg->format == SYMS_FileFormat_PDB)
411   Операция — static_assert(sizeof(FGuid) == 16, "Expected 16 byte FGuid");
412   Вызывает check(ImageId.Num() == 20)
413   Объявляет — FGuid* ModuleGuid = (FGuid*)ImageId.GetData();
415   Объявляет — SYMS_ExtMatchKey MatchKey = syms_ext_match_key_from_dbg(DataParsed.dbg_data, DataParsed.dbg);
416   Объявляет — FGuid* PdbGuid = (FGuid*)MatchKey.v;
418   Если (*ModuleGuid != *PdbGuid)
421     Возвращает false
424 Иначе
424   Если (DataParsed.bin->format == SYMS_FileFormat_ELF)
427     Объявляет — SYMS_String8 FoundId = { 0, 0 };
429     Объявляет — SYMS_String8 Bin = DataParsed.bin_data;
430     Объявляет — SYMS_ElfSectionArray Sections = DataParsed.bin->elf_accel.sections;
431     Цикл — for (SYMS_U64 SectionIndex = 0; SectionIndex < Sections.count; SectionIndex += 1)
433       Объявляет — SYMS_U64 SectionOffset = Sections.v[SectionIndex].file_range.min;
434       Объявляет — SYMS_U64 SectionSize = Sections.v[SectionIndex].file_range.max - SectionOffset;
436       Если (syms_string_match(Sections.v[SectionIndex].name, syms_str8_lit(".note.gnu.build-id"), 0))
438         Если (SectionSize > 12)
440           Объявляет — SYMS_U32 NameSize = *(SYMS_U32*)&Bin.str[SectionOffset + 0];
441           Объявляет — SYMS_U32 DescSize = *(SYMS_U32*)&Bin.str[SectionOffset + 4];
442           Объявляет — SYMS_U32 Type = *(SYMS_U32*)&Bin.str[SectionOffset + 8];
444           Объявляет — const SYMS_U32 NT_GNU_BUILD_ID = 3;
446           Если (NameSize == 4 && DescSize >= 16 && Type == NT_GNU_BUILD_ID)
448             Объявляет — SYMS_U64 NameOffset = sizeof(NameSize) + sizeof(DescSize) + sizeof(Type);
449             Объявляет — SYMS_String8 NameStr = syms_str8(&Bin.str[SectionOffset + NameOffset], 4);
450             Если (NameSize <= SectionSize && syms_string_match(NameStr, syms_str8((SYMS_U8*)"GNU", 4), 0))
452               Объявляет — SYMS_U64 DescOffset = NameOffset + SYMS_AlignPow2(NameSize, 4);
453               Если (DescOffset + 16 <= SectionSize)
455                 Записывает в FoundId значение syms_str8(&Bin.str[SectionOffset + DescOffset], 16)
460         Выходит из ближайшего цикла или switch — break;
462       Иначе
462         Если (syms_hash_djb2(Sections.v[SectionIndex].name) == 0xaab84f54dfa67dee)
464           Если (SectionSize >= 16)
466             Записывает в FoundId значение syms_str8(&Bin.str[SectionOffset], 16)
468           Выходит из ближайшего цикла или switch — break;
472     Если (FoundId.size == 16 && FoundId.size == ImageId.Num())
474       Если (FMemory::Memcmp(ImageId.GetData(), FoundId.str, FoundId.size) != 0)
477         Возвращает false
483 Возвращает true
```

<a id="sym-987768"></a>

## TraceServices::FSymslibResolver::FSymslibResolver

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 490 · function

```
TraceServices::FSymslibResolver::FSymslibResolver(IAnalysisSession & InSession,IResolvedSymbolFilter & InSymbolFilter)
```

AST · строки 490–507

```
491 Инициализирует — : Modules(InSession.GetLinearAllocator(), 128) , CancelTasks(false) , Session(InSession) , SymbolFilter(InSymbolFilter)
504 Вызывает FSymbolHelper::GetSymbolSearchPaths(LogSymslib, ConfigSymbolSearchPaths)
506 Вызывает UpdateSessionInfo()
```

<a id="sym-987769"></a>

## TraceServices::FSymslibResolver::~FSymslibResolver

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 511 · function

```
TraceServices::FSymslibResolver::~FSymslibResolver()
```

AST · строки 511–524

```
513 Записывает в CancelTasks значение true
515 Если (CleanupTask)
517   Вызывает CleanupTask->Wait()
520 Если (ModuleReloadTask)
522   Вызывает ModuleReloadTask->Wait()
```

<a id="sym-987770"></a>

## TraceServices::FSymslibResolver::QueueModuleLoad

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 528 · function

```
void TraceServices::FSymslibResolver::QueueModuleLoad(const uint8 * ImageId,uint32 ImageIdSize,FModule * Module)
```

AST · строки 528–566

```
530 Вызывает check(Module != nullptr)
531 Вызывает ensure(GetModuleEntry(Module) == nullptr)
533 Объявляет — FWriteScopeLock _(ModulesLock);
535 Вызывает check(!CleanupTask)
538 Объявляет — FModuleEntry* Entry = &Modules.PushBack();
539 Записывает в Entry->Module значение Module
540 Записывает в Entry->ImageId значение TArrayView<const uint8>(ImageId, ImageIdSize)
543 Вызывает SortedModules.Add(Entry)
544 Вызывает Algo::Sort(SortedModules, [](const FModuleEntry* Lhs, const FModuleEntry* Rhs) { return Lhs->Module->Base < Rhs->Module->Base; })
546 Операция — ++ModulesDiscovered
549 Вызывает Module->Stats.Discovered.store(0u)
550 Вызывает Module->Stats.Resolved.store(0u)
551 Вызывает Module->Stats.Failed.store(0u)
552 Вызывает Module->Stats.Available.store(0u)
555 Вызывает Module->Status.store(EModuleStatus::Pending)
559 Операция — ++TasksInFlight
560 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [this, Entry] { LoadModuleTracked(Entry, FStringView()); --TasksInFlight; }, TStatId{}, nullptr, ENamedThreads::AnyBackgroundThreadNormalTask)
```

<a id="sym-987771"></a>

## TraceServices::FSymslibResolver::QueueModuleLoad::__anon05800a8c0202

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 544 · function

```
TraceServices::FSymslibResolver::QueueModuleLoad::__anon05800a8c0202(const FModuleEntry* Lhs, const FModuleEntry* Rhs)
```

Лямбда AST · строки 544–544

```
544 Захват лямбды — []
544 Возвращает Lhs->Module->Base < Rhs->Module->Base
```

<a id="sym-987772"></a>

## TraceServices::FSymslibResolver::QueueModuleLoad::__anon05800a8c0302

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 562 · function

```
TraceServices::FSymslibResolver::QueueModuleLoad::__anon05800a8c0302
```

Лямбда AST · строки 562–565

```
561 Захват лямбды — [this, Entry]
563 Вызывает LoadModuleTracked(Entry, FStringView())
564 Операция — --TasksInFlight
```

<a id="sym-987773"></a>

## TraceServices::FSymslibResolver::QueueModuleReload

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 570 · function

```
void TraceServices::FSymslibResolver::QueueModuleReload(FModule * Module,const TCHAR * Path,TFunction<void (SymbolArray &)> ResolveOnSuccess)
```

AST · строки 570–681

```
572 Вызывает check(Module != nullptr)
575 Объявляет — FModuleEntry* Entry = GetModuleEntry(Module);
576 Если (!Entry)
578   Завершает вызов без значения
580 Вызывает check(Entry->Module == Module)
583 Если (Module->Status == EModuleStatus::Loaded)
585   Завершает вызов без значения
589 Вызывает Module->Stats.Discovered.store(0u)
590 Вызывает Module->Stats.Resolved.store(0u)
591 Вызывает Module->Stats.Failed.store(0u)
592 Вызывает Module->Stats.Available.store(0u)
595 Объявляет — EModuleStatus PreviousStatus = Module->Status.exchange(EModuleStatus::Pending);
596 Если (PreviousStatus >= EModuleStatus::FailedStatusStart)
598   Операция — --ModulesFailed
601 Объявляет — FString PathStr(Path);
602 Вызывает FPaths::NormalizeDirectoryName(PathStr)
603 Объявляет — const TCHAR* OverrideSearchPath = Session.StoreString(PathStr);
606 Если (ModuleReloadTask && !ModuleReloadTask->IsComplete())
608   Вызывает ModuleReloadTask->Wait()
611 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([this, Entry, OverrideSearchPath, ResolveOnSuccess] { FScopeLock CleanupExclusive(&CleanupLock); LoadModuleTracked(Entry, OverrideSearchPath); if (Entry->Module->Status.load() == EModuleStatus::Loaded) { // If an additional search path was specified and successful, add to the permanent // list of search paths. { FWriteScopeLock _(CustomSymbolSearchPathsLock); // Get the base path if path points to a file IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile(); const FString Directory = PlatformFile->DirectoryExists(OverrideSearchPath) ? OverrideSearchPath : FPaths::GetPath(OverrideSearchPath); if (!Directory.IsEmpty()) { CustomSymbolSearchPaths.AddUnique(Directory); } } // Reset stats for reloaded module. // Note: If there are symbols pending to resolve (ex. busy spinning in ResolveSymbol()), the Stats.Discovered // might be already incremented (see ResolveSymbolTracked()). So, resetting the stats here might result // in slightly wrong stats where Discovered < Resolved + Failed. FModule::SymbolStats& ModuleStats = Entry->Module->Stats; ModuleStats.Discovered.store(0u); ModuleStats.Resolved.store(0u); ModuleStats.Failed.store(0u); // Ask the caller for a list of symbols that should be resolved, now that module is properly loaded and // resolve them immediately. { FSymbolStringAllocator StringAllocator(Session.GetLinearAllocator(), (64 << 10) / sizeof(TCHAR)); // using 64 KiB page size SymbolArray SymbolsToResolve; ResolveOnSuccess(SymbolsToResolve); for (TTuple<uint64, FResolvedSymbol*> Pair : SymbolsToResolve) { if (CancelTasks.load(std::memory_order_relaxed)) { break; } ResolveSymbolTracked(Pair.Get<0>(), *Pair.Get<1>(), StringAllocator); } uint64 BytesAllocated = StringAllocator.GetAllocatedSize(); uint64 BytesUsed = StringAllocator.GetUsedSize(); uint64 BytesWasted = BytesAllocated - BytesUsed; UE_LOGF(LogSymslib, VeryVerbose, "String allocator: %.02f KiB used (+ %.02f KiB wasted) in %d blocks", (double)BytesUsed / 1024.0, (double)BytesWasted / 1024.0, StringAllocator.GetNumAllocatedBlocks()); SymbolBytesAllocated.fetch_add(BytesAllocated); SymbolBytesWasted.fetch_add(BytesWasted); } // Finally if the cleanup task has already been dispatched, no other resolve request will come in and we // can safely release our resources. CleanupTask and a reload task cannot run at the same time due to CleanupLock. if (CleanupTask) { // Need to wait for tasks, since there could be queued symbol resolves for this module waiting // in the queue. WaitForTasks(); Algo::ForEach(Entry->Instance.Arenas, syms_arena_release); Entry->Instance.Arenas.Empty(); } } }, TStatId{}, nullptr, ENamedThreads::AnyBackgroundThreadNormalTask)
```

<a id="sym-987774"></a>

## TraceServices::FSymslibResolver::QueueModuleReload::__anon05800a8c0402

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 612 · function

```
TraceServices::FSymslibResolver::QueueModuleReload::__anon05800a8c0402
```

Лямбда AST · строки 612–680

```
611 Захват лямбды — [this, Entry, OverrideSearchPath, ResolveOnSuccess]
613 Объявляет — FScopeLock CleanupExclusive(&CleanupLock);
615 Вызывает LoadModuleTracked(Entry, OverrideSearchPath)
617 Если (Entry->Module->Status.load() == EModuleStatus::Loaded)
622   Объявляет — FWriteScopeLock _(CustomSymbolSearchPathsLock);
624   Объявляет — IPlatformFile* PlatformFile = &FPlatformFileManager::Get().GetPlatformFile();
625   Объявляет — const FString Directory = PlatformFile->DirectoryExists(OverrideSearchPath) ? OverrideSearchPath : FPaths::GetPath(OverrideSearchPath);
626   Если (!Directory.IsEmpty())
628     Вызывает CustomSymbolSearchPaths.AddUnique(Directory)
636   Объявляет — FModule::SymbolStats& ModuleStats = Entry->Module->Stats;
637   Вызывает ModuleStats.Discovered.store(0u)
638   Вызывает ModuleStats.Resolved.store(0u)
639   Вызывает ModuleStats.Failed.store(0u)
644   Объявляет — FSymbolStringAllocator StringAllocator(Session.GetLinearAllocator(), (64 << 10) / sizeof(TCHAR));
646   Объявляет — SymbolArray SymbolsToResolve;
647   Вызывает ResolveOnSuccess(SymbolsToResolve)
648   Перебор — for (TTuple<uint64, FResolvedSymbol*> Pair : SymbolsToResolve)
650     Если (CancelTasks.load(std::memory_order_relaxed))
652       Выходит из ближайшего цикла или switch — break;
654     Вызывает ResolveSymbolTracked(Pair.Get<0>(), *Pair.Get<1>(), StringAllocator)
657   Объявляет — uint64 BytesAllocated = StringAllocator.GetAllocatedSize();
658   Объявляет — uint64 BytesUsed = StringAllocator.GetUsedSize();
659   Объявляет — uint64 BytesWasted = BytesAllocated - BytesUsed;
660   Вызывает UE_LOGF(LogSymslib, VeryVerbose, "String allocator: %.02f KiB used (+ %.02f KiB wasted) in %d blocks", (double)BytesUsed / 1024.0, (double)BytesWasted / 1024.0, StringAllocator.GetNumAllocatedBlocks())
664   Вызывает SymbolBytesAllocated.fetch_add(BytesAllocated)
665   Вызывает SymbolBytesWasted.fetch_add(BytesWasted)
670   Если (CleanupTask)
674     Вызывает WaitForTasks()
676     Вызывает Algo::ForEach(Entry->Instance.Arenas, syms_arena_release)
677     Вызывает Entry->Instance.Arenas.Empty()
```

<a id="sym-987775"></a>

## TraceServices::FSymslibResolver::QueueSymbolResolve

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 685 · function

```
void TraceServices::FSymslibResolver::QueueSymbolResolve(uint64 Address,FResolvedSymbol * Symbol)
```

AST · строки 685–691

```
687 Объявляет — FScopeLock _(&SymbolsQueueLock);
688 Вызывает check(!CleanupTask)
689 Вызывает MaybeDispatchQueuedAddresses()
690 Вызывает ResolveQueue.Add(FQueuedAddress{ Address, Symbol })
```

<a id="sym-987776"></a>

## TraceServices::FSymslibResolver::OnAnalysisComplete

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 695 · function

```
void TraceServices::FSymslibResolver::OnAnalysisComplete()
```

AST · строки 695–724

```
699 Объявляет — FScopeLock _(&SymbolsQueueLock);
700 Вызывает DispatchQueuedAddresses()
703 Записывает в CleanupTask значение FFunctionGraphTask::CreateAndDispatchWhenReady([this] { FScopeLock CleanupExclusive(&CleanupLock); // Wait for outstanding batches to complete. WaitForTasks(); // Release memory used by syms library { FReadScopeLock _(ModulesLock); for (uint32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex) { FModuleEntry& Entry = Modules[ModuleIndex]; Algo::ForEach(Entry.Instance.Arenas, syms_arena_release); Entry.Instance.Arenas.Empty(); } } UE_LOGF(LogSymslib, Display, "Allocated %.02f MiB of strings (%.02f MiB wasted).", (double)SymbolBytesAllocated / (1024.0 * 1024.0), (double)SymbolBytesWasted / (1024.0 * 1024.0)); })
```

<a id="sym-987777"></a>

## TraceServices::FSymslibResolver::OnAnalysisComplete::__anon05800a8c0502

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 704 · function

```
TraceServices::FSymslibResolver::OnAnalysisComplete::__anon05800a8c0502
```

Лямбда AST · строки 704–723

```
703 Захват лямбды — [this]
705 Объявляет — FScopeLock CleanupExclusive(&CleanupLock);
708 Вызывает WaitForTasks()
712 Объявляет — FReadScopeLock _(ModulesLock);
713 Цикл — for (uint32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex)
715   Объявляет — FModuleEntry& Entry = Modules[ModuleIndex];
716   Вызывает Algo::ForEach(Entry.Instance.Arenas, syms_arena_release)
717   Вызывает Entry.Instance.Arenas.Empty()
721 Вызывает UE_LOGF(LogSymslib, Display, "Allocated %.02f MiB of strings (%.02f MiB wasted).", (double)SymbolBytesAllocated / (1024.0 * 1024.0), (double)SymbolBytesWasted / (1024.0 * 1024.0))
```

<a id="sym-987778"></a>

## TraceServices::FSymslibResolver::GetStats

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 728 · function

```
void TraceServices::FSymslibResolver::GetStats(IModuleProvider::FStats * OutStats) const
```

AST · строки 728–744

```
730 Объявляет — FReadScopeLock _(ModulesLock);
731 Вызывает FMemory::Memzero(*OutStats)
732 Цикл — for (uint32 ModuleIndex = 0; ModuleIndex < Modules.Num(); ++ModuleIndex)
734   Объявляет — const FModule::SymbolStats& ModuleStats = Modules[ModuleIndex].Module->Stats;
735   Обновляет OutStats->SymbolsDiscovered операцией += с ModuleStats.Discovered.load()
736   Обновляет OutStats->SymbolsCached операцией += с ModuleStats.Cached.load()
737   Обновляет OutStats->SymbolsResolved операцией += с ModuleStats.Resolved.load()
738   Обновляет OutStats->SymbolsFailed операцией += с ModuleStats.Failed.load()
740 Обновляет OutStats->SymbolsFailed операцией += с NoModuleSymbols
741 Записывает в OutStats->ModulesDiscovered значение ModulesDiscovered.load()
742 Записывает в OutStats->ModulesFailed значение ModulesFailed.load()
743 Записывает в OutStats->ModulesLoaded значение ModulesLoaded.load()
```

<a id="sym-987779"></a>

## TraceServices::FSymslibResolver::HasFinishedResolving

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 748 · function

```
bool TraceServices::FSymslibResolver::HasFinishedResolving() const
```

AST · строки 748–755

```
750 Если (CleanupTask)
752   Возвращает CleanupTask->IsComplete()
754 Возвращает false
```

<a id="sym-987780"></a>

## TraceServices::FSymslibResolver::EnumerateSymbolSearchPaths

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 759 · function

```
void TraceServices::FSymslibResolver::EnumerateSymbolSearchPaths(TFunctionRef<void (FStringView Path)> Callback) const
```

AST · строки 759–767

```
762 Объявляет — FReadScopeLock _(CustomSymbolSearchPathsLock);
763 Вызывает Algo::ForEach(CustomSymbolSearchPaths, Callback)
766 Вызывает Algo::ForEach(ConfigSymbolSearchPaths, Callback)
```

<a id="sym-987781"></a>

## TraceServices::FSymslibResolver::MaybeDispatchQueuedAddresses

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 774 · function

```
void TraceServices::FSymslibResolver::MaybeDispatchQueuedAddresses()
```

AST · строки 774–781

```
776 Объявляет — const bool bModulesInFlight = (ModulesDiscovered.load() - ModulesFailed.load() - ModulesLoaded.load()) > 0;
777 Если (!bModulesInFlight && (ResolveQueue.Num() >= QueuedAddressLength))
779   Вызывает DispatchQueuedAddresses()
```

<a id="sym-987782"></a>

## TraceServices::FSymslibResolver::DispatchQueuedAddresses

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 787 · function

```
void TraceServices::FSymslibResolver::DispatchQueuedAddresses()
```

AST · строки 787–810

```
789 Если (!ResolveQueue.IsEmpty())
791   Объявляет — TArray<FQueuedAddress> WorkingSet(ResolveQueue);
793   Объявляет — uint32 Stride = (WorkingSet.Num() - 1) / SymbolTasksInParallel + 1;
794   Объявляет — constexpr uint32 MinStride = 4;
795   Записывает в Stride значение FMath::Max(Stride, MinStride)
796   Объявляет — const uint32 ActualSymbolTasksInParallel = (WorkingSet.Num() + Stride - 1) / Stride;
797   Обновляет TasksInFlight операцией += с ActualSymbolTasksInParallel
800   Вызывает ParallelFor(ActualSymbolTasksInParallel, [this, &WorkingSet, Stride](uint32 Index) { const uint32 StartIndex = Index * Stride; const uint32 EndIndex = FMath::Min(StartIndex + Stride, (uint32)WorkingSet.Num()); TArrayView<FQueuedAddress> QueuedWork(&WorkingSet[StartIndex], EndIndex - StartIndex); ResolveSymbols(QueuedWork); --TasksInFlight; }, EParallelForFlags::BackgroundPriority)
808   Вызывает ResolveQueue.Reset()
```

<a id="sym-987783"></a>

## TraceServices::FSymslibResolver::DispatchQueuedAddresses::__anon05800a8c0602

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 800 · function

```
TraceServices::FSymslibResolver::DispatchQueuedAddresses::__anon05800a8c0602(uint32 Index)
```

Лямбда AST · строки 800–806

```
800 Захват лямбды — [this, &WorkingSet, Stride]
801 Объявляет — const uint32 StartIndex = Index * Stride;
802 Объявляет — const uint32 EndIndex = FMath::Min(StartIndex + Stride, (uint32)WorkingSet.Num());
803 Объявляет — TArrayView<FQueuedAddress> QueuedWork(&WorkingSet[StartIndex], EndIndex - StartIndex);
804 Вызывает ResolveSymbols(QueuedWork)
805 Операция — --TasksInFlight
```

<a id="sym-987784"></a>

## TraceServices::FSymslibResolver::ResolveSymbols

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 814 · function

```
void TraceServices::FSymslibResolver::ResolveSymbols(TArrayView<FQueuedAddress> & QueuedWork)
```

AST · строки 814–838

```
818 Объявляет — FSymbolStringAllocator StringAllocator(Session.GetLinearAllocator(), (64 << 10) / sizeof(TCHAR));
820 Перебор — for (const FQueuedAddress& ToResolve : QueuedWork)
822   Если (CancelTasks.load(std::memory_order_relaxed))
824     Выходит из ближайшего цикла или switch — break;
826   Вызывает ResolveSymbolTracked(ToResolve.Address, *ToResolve.Target, StringAllocator)
829 Объявляет — uint64 BytesAllocated = StringAllocator.GetAllocatedSize();
830 Объявляет — uint64 BytesUsed = StringAllocator.GetUsedSize();
831 Объявляет — uint64 BytesWasted = BytesAllocated - BytesUsed;
832 Вызывает UE_LOGF(LogSymslib, VeryVerbose, "String allocator: %.02f KiB used (+ %.02f KiB wasted) in %d blocks", (double)BytesUsed / 1024.0, (double)BytesWasted / 1024.0, StringAllocator.GetNumAllocatedBlocks())
836 Вызывает SymbolBytesAllocated.fetch_add(BytesAllocated)
837 Вызывает SymbolBytesWasted.fetch_add(BytesWasted)
```

<a id="sym-987785"></a>

## TraceServices::FSymslibResolver::GetModuleEntry

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 842 · function

```
FSymslibResolver::FModuleEntry * TraceServices::FSymslibResolver::GetModuleEntry(FModule * Module) const
```

AST · строки 842–853

```
844 Объявляет — FReadScopeLock _(ModulesLock);
845 Перебор — for (FModuleEntry* Entry : SortedModules)
847   Если (Entry->Module == Module)
849     Возвращает Entry
852 Возвращает nullptr
```

<a id="sym-987786"></a>

## TraceServices::FSymslibResolver::GetModuleForAddress

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 857 · function

```
FSymslibResolver::FModuleEntry * TraceServices::FSymslibResolver::GetModuleForAddress(uint64 Address) const
```

AST · строки 857–866

```
859 Объявляет — FReadScopeLock _(ModulesLock);
860 Объявляет — const int32 EntryIdx = Algo::LowerBoundBy(SortedModules, Address, [](const FModuleEntry* Entry) { return Entry->Module->Base; }) - 1;
861 Если (EntryIdx < 0 || EntryIdx >= SortedModules.Num())
863   Возвращает nullptr
865 Возвращает SortedModules[EntryIdx]
```

<a id="sym-987787"></a>

## TraceServices::FSymslibResolver::GetModuleForAddress::__anon05800a8c0702

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 860 · function

```
TraceServices::FSymslibResolver::GetModuleForAddress::__anon05800a8c0702(const FModuleEntry* Entry)
```

Лямбда AST · строки 860–860

```
860 Захват лямбды — []
860 Возвращает Entry->Module->Base
```

<a id="sym-987788"></a>

## TraceServices::FSymslibResolver::UpdateResolvedSymbol

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 870 · function

```
void TraceServices::FSymslibResolver::UpdateResolvedSymbol(FResolvedSymbol & Symbol,ESymbolQueryResult Result,const TCHAR * Module,const TCHAR * Name,const TCHAR * File,uint16 Line)
```

AST · строки 870–877

```
872 Записывает в Symbol.Module значение Module
873 Записывает в Symbol.Name значение Name
874 Записывает в Symbol.File значение File
875 Записывает в Symbol.Line значение Line
876 Вызывает Symbol.Result.store(Result, std::memory_order_release)
```

<a id="sym-987789"></a>

## TraceServices::FSymslibResolver::LoadModuleTracked

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 881 · function

```
void TraceServices::FSymslibResolver::LoadModuleTracked(FModuleEntry * Entry,FStringView OverrideSearchPath)
```

AST · строки 881–957

```
883 Объявляет — FModule* Module = Entry->Module;
886 Вызывает Module->Stats.Discovered.store(0u)
887 Вызывает Module->Stats.Resolved.store(0u)
888 Вызывает Module->Stats.Failed.store(0u)
889 Вызывает Module->Stats.Available.store(0u)
891 Вызывает Module->Status.store(EModuleStatus::Pending)
894 Объявляет — TArray<FString> SearchPaths;
895 Если (OverrideSearchPath.IsEmpty())
899   Объявляет — FReadScopeLock _(CustomSymbolSearchPathsLock);
900   Перебор — for (const FString& SearchPath : CustomSymbolSearchPaths)
902     Вызывает SearchPaths.AddUnique(SearchPath)
907   Объявляет — FString ModuleNamePath = FPaths::GetPath(Module->FullName);
908   Вызывает FPaths::NormalizeDirectoryName(ModuleNamePath)
909   Если (!ModuleNamePath.IsEmpty())
911     Вызывает SearchPaths.AddUnique(ModuleNamePath)
917   Перебор — for (const FString& SearchPath : ConfigSymbolSearchPaths)
919     Вызывает SearchPaths.AddUnique(SearchPath)
922 Иначе
924   Вызывает SearchPaths.Add(FString(OverrideSearchPath))
928 Объявляет — EModuleStatus Status = EModuleStatus::Failed;
929 Объявляет — TStringBuilder<128> StatusMessage;
930 Перебор — for (const FString& SearchPath : SearchPaths)
932   Если (CancelTasks.load())
934     Выходит из ближайшего цикла или switch — break;
936   Вызывает StatusMessage.Reset()
937   Записывает в Status значение LoadModule(Entry, SearchPath, StatusMessage)
938   Вызывает UE_LOGF(LogSymslib, Display, "%ls", StatusMessage.ToString())
939   Если (Status == EModuleStatus::Loaded)
941     Выходит из ближайшего цикла или switch — break;
945 Если (Status == EModuleStatus::Loaded)
947   Операция — ++ModulesLoaded
949 Иначе
951   Операция — ++ModulesFailed
955 Записывает в Module->StatusMessage значение Session.StoreString(StatusMessage.ToView())
956 Вызывает Module->Status.store(Status)
```

<a id="sym-987790"></a>

## TraceServices::FSymslibResolver::LoadModule

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 961 · function

```
EModuleStatus TraceServices::FSymslibResolver::LoadModule(FModuleEntry * Entry,FStringView SearchPathView,FStringBuilderBase & OutStatusMessage) const
```

AST · строки 961–1135

```
963 Объявляет — FModule::SymbolStats& ModuleStats = Entry->Module->Stats;
966 Записывает в ModuleStats.Available значение 0
968 Объявляет — const FString SearchPath(SearchPathView);
971 Объявляет — SYMS_Group* Group = syms_group_alloc();
974 Объявляет — TArray<FAutoMappedFile> Files;
977 Объявляет — SYMS_ParseBundle Bundle;
979 Если (Platform.IsEmpty())
981   Вызывает UpdateSessionInfo()
984 Если (!LoadBinary(Entry->Module->FullName, Group->arena, Bundle, Files, SearchPath, Platform, AppName))
986   Вызывает syms_group_release(Group)
987   Вызывает OutStatusMessage.Appendf(TEXT("Failed to load binary for '%s' in '%s'."), Entry->Module->Name, *SearchPath)
988   Возвращает EModuleStatus::Failed
991 Если (!LoadDebug(Group->arena, Bundle, Files, SearchPath))
993   Вызывает syms_group_release(Group)
994   Вызывает OutStatusMessage.Appendf(TEXT("Failed to load debug symbols for '%s' in '%s'."), Entry->Module->Name, *SearchPath)
995   Возвращает EModuleStatus::Failed
999 Если (!Entry->ImageId.IsEmpty() && !MatchImageId(Entry->ImageId, Bundle))
1001   Вызывает syms_group_release(Group)
1002   Операция — OutStatusMessage << TEXT("Symbols for '") << Entry->Module->Name << TEXT("' found in '") << SearchPath << TEXT("' does not match trace binary.")
1003   Возвращает EModuleStatus::VersionMismatch
1006 Объявляет — FSymsInstance* Instance = &Entry->Instance;
1009 Вызывает syms_set_lane(0)
1010 Вызывает syms_group_init(Group, &Bundle)
1013 Объявляет — SYMS_U64 UnitCount = syms_group_unit_count(Group);
1014 Вызывает Instance->Units.SetNum(static_cast<int32>(UnitCount))
1017 Объявляет — int32 WorkerThreadCount = FMath::Max(1, FTaskGraphInterface::Get().GetNumWorkerThreads());
1018 Вызывает Instance->Arenas.SetNum(WorkerThreadCount)
1022 Объявляет — uint32 LaneSlot = FPlatformTLS::AllocTlsSlot();
1024 Объявляет — std::atomic<uint32> LaneCount = 0;
1025 Вызывает syms_group_begin_multilane(Group, WorkerThreadCount)
1026 Вызывает ParallelFor(static_cast<int32>(UnitCount), [Instance, Group, LaneSlot, &LaneCount, &ModuleStats](int32 Index) { SYMS_Arena* Arena; uint32 LaneValue = uint32(reinterpret_cast<intptr_t>(FPlatformTLS::GetTlsValue(LaneSlot))); if (LaneValue == 0) { // first time we are on this thread LaneValue = ++LaneCount; FPlatformTLS::SetTlsValue(LaneSlot, reinterpret_cast<void*>(intptr_t(LaneValue))); // syms lane index is 0-based uint32 LaneIndex = LaneValue - 1; syms_set_lane(LaneIndex); Arena = Instance->Arenas[LaneIndex] = syms_arena_alloc(); } else { uint32 LaneIndex = LaneValue - 1; syms_set_lane(LaneIndex); Arena = Instance->Arenas[LaneIndex]; } SYMS_ArenaTemp Scratch = syms_get_scratch(0, 0); SYMS_UnitID UnitID = static_cast<SYMS_UnitID>(Index) + 1; // syms unit id's are 1-based FSymsUnit* Unit = &Instance->Units[Index]; SYMS_SpatialMap1D* ProcSpatialMap = syms_group_proc_map_from_uid(Group, UnitID); Unit->ProcMap = syms_spatial_map_1d_copy(Arena, ProcSpatialMap); SYMS_String8Array* FileTable = syms_group_file_table_from_uid_with_fallbacks(Group, UnitID); Unit->FileTable = syms_string_array_copy(Arena, 0, FileTable); SYMS_LineParseOut* LineParse = syms_group_line_parse_from_uid(Group, UnitID); Unit->LineTable = syms_line_table_with_indexes_from_parse(Arena, LineParse); SYMS_SpatialMap1D* LineSpatialMap = syms_group_line_sequence_map_from_uid(Group, UnitID); Unit->LineMap = syms_spatial_map_1d_copy(Arena, LineSpatialMap); SYMS_UnitAccel* UnitAccel = syms_group_unit_from_uid(Group, UnitID); SYMS_IDMap ProcIdMap = syms_id_map_alloc(Scratch.arena, 4093); SYMS_SymbolIDArray* ProcArray = syms_group_proc_sid_array_from_uid(Group, UnitID); SYMS_U64 ProcCount = ProcArray->count; FSymsSymbol* Symbols = syms_push_array(Arena, FSymsSymbol, ProcCount); for (SYMS_U64 ProcIndex = 0; ProcIndex < ProcCount; ProcIndex++) { SYMS_SymbolID SymbolID = ProcArray->ids[ProcIndex]; SYMS_String8 Name = syms_group_symbol_name_from_sid(Arena, Group, UnitAccel, SymbolID); Symbols[ProcIndex].Name = reinterpret_cast<char*>(Name.str); syms_id_map_insert(Scratch.arena, &ProcIdMap, SymbolID, &Symbols[ProcIndex]); } SYMS_SpatialMap1D* ProcMap = &Unit->ProcMap; for (SYMS_SpatialMap1DRange* Range = ProcMap->ranges, *EndRange = ProcMap->ranges + ProcMap->count; Range < EndRange; Range++) { void* SymbolPtr = syms_id_map_ptr_from_u64(&ProcIdMap, Range->val); Range->val = SYMS_U64(reinterpret_cast<intptr_t>(SymbolPtr)); } syms_release_scratch(Scratch); ModuleStats.Available += static_cast<uint32>(ProcCount); })
1094 Вызывает syms_group_end_multilane(Group)
1096 Вызывает FPlatformTLS::FreeTlsSlot(LaneSlot)
1099 Объявляет — SYMS_Arena* Arena = Instance->Arenas[0];
1100 Если (!Arena)
1102   Записывает в Arena значение Instance->Arenas[0] = syms_arena_alloc()
1107 Объявляет — SYMS_LinkNameRecArray StrippedInfo = syms_group_link_name_records(Group);
1109 Объявляет — FSymsSymbol* StrippedSymbols = syms_push_array(Arena, FSymsSymbol, StrippedInfo.count);
1110 Цикл — for (SYMS_U64 Index = 0; Index < StrippedInfo.count; Index++)
1112   Объявляет — SYMS_LinkNameRec* Info = &StrippedInfo.recs[Index];
1113   Объявляет — FSymsSymbol* StrippedSymbol = &StrippedSymbols[Index];
1115   Объявляет — SYMS_String8 Name = syms_push_string_copy(Arena, Info->name);
1116   Записывает в StrippedSymbol->Name значение reinterpret_cast<char*>(Name.str)
1119 Записывает в Instance->StrippedMap значение syms_spatial_map_1d_copy(Arena, syms_group_link_name_spatial_map(Group))
1120 Записывает в Instance->StrippedSymbols значение StrippedSymbols
1122 Обновляет ModuleStats.Available операцией += с (uint32)StrippedInfo.count
1125 Записывает в Instance->UnitMap значение syms_spatial_map_1d_copy(Arena, syms_group_unit_map(Group))
1126 Записывает в Instance->DefaultBase значение syms_group_default_vbase(Group)
1128 Вызывает syms_group_release(Group)
1129 Вызывает Instance->Arenas.RemoveAll([](SYMS_Arena* arena) { return arena == nullptr; })
1133 Вызывает OutStatusMessage.Append(*Files.Last().FilePath)
1134 Возвращает EModuleStatus::Loaded
```

<a id="sym-987791"></a>

## TraceServices::FSymslibResolver::LoadModule::__anon05800a8c0802

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 1027 · function

```
TraceServices::FSymslibResolver::LoadModule::__anon05800a8c0802(int32 Index)
```

Лямбда AST · строки 1027–1093

```
1026 Захват лямбды — [Instance, Group, LaneSlot, &LaneCount, &ModuleStats]
1028 Объявляет — SYMS_Arena* Arena;
1029 Объявляет — uint32 LaneValue = uint32(reinterpret_cast<intptr_t>(FPlatformTLS::GetTlsValue(LaneSlot)));
1030 Если (LaneValue == 0)
1033   Записывает в LaneValue значение ++LaneCount
1034   Вызывает FPlatformTLS::SetTlsValue(LaneSlot, reinterpret_cast<void*>(intptr_t(LaneValue)))
1037   Объявляет — uint32 LaneIndex = LaneValue - 1;
1038   Вызывает syms_set_lane(LaneIndex)
1039   Записывает в Arena значение Instance->Arenas[LaneIndex] = syms_arena_alloc()
1041 Иначе
1043   Объявляет — uint32 LaneIndex = LaneValue - 1;
1044   Вызывает syms_set_lane(LaneIndex)
1045   Записывает в Arena значение Instance->Arenas[LaneIndex]
1048 Объявляет — SYMS_ArenaTemp Scratch = syms_get_scratch(0, 0);
1050 Объявляет — SYMS_UnitID UnitID = static_cast<SYMS_UnitID>(Index) + 1;
1051 Объявляет — FSymsUnit* Unit = &Instance->Units[Index];
1053 Объявляет — SYMS_SpatialMap1D* ProcSpatialMap = syms_group_proc_map_from_uid(Group, UnitID);
1054 Записывает в Unit->ProcMap значение syms_spatial_map_1d_copy(Arena, ProcSpatialMap)
1056 Объявляет — SYMS_String8Array* FileTable = syms_group_file_table_from_uid_with_fallbacks(Group, UnitID);
1057 Записывает в Unit->FileTable значение syms_string_array_copy(Arena, 0, FileTable)
1059 Объявляет — SYMS_LineParseOut* LineParse = syms_group_line_parse_from_uid(Group, UnitID);
1060 Записывает в Unit->LineTable значение syms_line_table_with_indexes_from_parse(Arena, LineParse)
1062 Объявляет — SYMS_SpatialMap1D* LineSpatialMap = syms_group_line_sequence_map_from_uid(Group, UnitID);
1063 Записывает в Unit->LineMap значение syms_spatial_map_1d_copy(Arena, LineSpatialMap)
1065 Объявляет — SYMS_UnitAccel* UnitAccel = syms_group_unit_from_uid(Group, UnitID);
1067 Объявляет — SYMS_IDMap ProcIdMap = syms_id_map_alloc(Scratch.arena, 4093);
1069 Объявляет — SYMS_SymbolIDArray* ProcArray = syms_group_proc_sid_array_from_uid(Group, UnitID);
1070 Объявляет — SYMS_U64 ProcCount = ProcArray->count;
1072 Объявляет — FSymsSymbol* Symbols = syms_push_array(Arena, FSymsSymbol, ProcCount);
1073 Цикл — for (SYMS_U64 ProcIndex = 0; ProcIndex < ProcCount; ProcIndex++)
1075   Объявляет — SYMS_SymbolID SymbolID = ProcArray->ids[ProcIndex];
1077   Объявляет — SYMS_String8 Name = syms_group_symbol_name_from_sid(Arena, Group, UnitAccel, SymbolID);
1078   Записывает в Symbols[ProcIndex].Name значение reinterpret_cast<char*>(Name.str)
1080   Вызывает syms_id_map_insert(Scratch.arena, &ProcIdMap, SymbolID, &Symbols[ProcIndex])
1083 Объявляет — SYMS_SpatialMap1D* ProcMap = &Unit->ProcMap;
1084 Цикл — for (SYMS_SpatialMap1DRange* Range = ProcMap->ranges, *EndRange = ProcMap->ranges + ProcMap->count; Range < EndRange; Range++)
1086   Объявляет — void* SymbolPtr = syms_id_map_ptr_from_u64(&ProcIdMap, Range->val);
1087   Записывает в Range->val значение SYMS_U64(reinterpret_cast<intptr_t>(SymbolPtr))
1090 Вызывает syms_release_scratch(Scratch)
1092 Обновляет ModuleStats.Available операцией += с static_cast<uint32>(ProcCount)
```

<a id="sym-987792"></a>

## TraceServices::FSymslibResolver::LoadModule::__anon05800a8c0902

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 1129 · function

```
TraceServices::FSymslibResolver::LoadModule::__anon05800a8c0902(SYMS_Arena* arena)
```

Лямбда AST · строки 1129–1129

```
1129 Захват лямбды — []
1129 Возвращает arena == nullptr
```

<a id="sym-987793"></a>

## TraceServices::FSymslibResolver::ResolveSymbolTracked

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 1139 · function

```
void TraceServices::FSymslibResolver::ResolveSymbolTracked(uint64 Address,FResolvedSymbol & Target,FSymbolStringAllocator & StringAllocator)
```

AST · строки 1139–1173

```
1141 Объявляет — const ESymbolQueryResult PreviousResult = Target.Result.load();
1142 Если (PreviousResult == ESymbolQueryResult::OK)
1144   Операция — ++AlreadyResolvedSymbols
1145   Завершает вызов без значения
1148 Объявляет — FModuleEntry* Entry = GetModuleForAddress(Address);
1149 Если (!Entry)
1151   Вызывает UE_LOGF(LogSymslib, Warning, "No module mapped to address 0x%llX.", Address)
1152   Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::NotLoaded, GUnknownModuleTextSymsLib, GUnknownModuleTextSymsLib, GUnknownModuleTextSymsLib, 0)
1158   Вызывает SymbolFilter.Update(Target)
1159   Операция — ++NoModuleSymbols
1160   Завершает вызов без значения
1163 Объявляет — FModule::SymbolStats& ModuleStats = Entry->Module->Stats;
1164 Операция — ++ModuleStats.Discovered
1165 Если (!ResolveSymbol(Address, Target, StringAllocator, Entry))
1167   Операция — ++ModuleStats.Failed
1169 Иначе
1171   Операция — ++ModuleStats.Resolved
```

<a id="sym-987794"></a>

## TraceServices::UndecorateAndCopySymbolName

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 1178 · function

```
void TraceServices::UndecorateAndCopySymbolName(ANSICHAR * OutStr,const char * Name,uint32 MaxStringLength)
```

AST · строки 1178–1206

```
1181 Если (Name[0] == '?')
1185   Объявляет — constexpr DWORD Flags = UNDNAME_NO_MS_KEYWORDS | UNDNAME_NO_FUNCTION_RETURNS | UNDNAME_NO_ALLOCATION_MODEL | UNDNAME_NO_ALLOCATION_LANGUAGE | UNDNAME_NO_THISTYPE | UNDNAME_NO_ACCESS_SPECIFIERS | UNDNAME_NO_THROW_SIGNATURES | UNDNAME_NO_MEMBER_TYPE | UNDNAME_NO_RETURN_UDT_MODEL;
1198   Объявляет — static FCriticalSection Cs;
1199   Объявляет — FScopeLock Lock(&Cs);
1200   Объявляет — DWORD Length = UnDecorateSymbolName(Name, OutStr, MaxStringLength, Flags);
1202 Иначе
1204   Вызывает FCStringAnsi::Strncpy(OutStr, Name, MaxStringLength)
```

<a id="sym-987795"></a>

## TraceServices::FSymslibResolver::ResolveSymbol

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 1211 · function

```
bool TraceServices::FSymslibResolver::ResolveSymbol(uint64 Address,FResolvedSymbol & Target,FSymbolStringAllocator & StringAllocator,FModuleEntry * Entry) const
```

AST · строки 1211–1331

```
1213 Объявляет — EModuleStatus Status = Entry->Module->Status.load();
1214 Цикл с условием — while ((Status == EModuleStatus::Pending || Status == EModuleStatus::Discovered) && !CancelTasks.load())
1216   Вызывает FPlatformProcess::YieldThread()
1217   Записывает в Status значение Entry->Module->Status.load()
1220 Выбор ветви — switch (Status)
1222   Ветка EModuleStatus::Failed
1223     Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::NotLoaded, Entry->Module->Name, GUnknownModuleTextSymsLib, GUnknownModuleTextSymsLib, 0)
1229     Вызывает SymbolFilter.Update(Target)
1230     Возвращает false
1232   Ветка EModuleStatus::VersionMismatch
1233     Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::Mismatch, Entry->Module->Name, GUnknownModuleTextSymsLib, GUnknownModuleTextSymsLib, 0)
1239     Вызывает SymbolFilter.Update(Target)
1240     Возвращает false
1242   Ветка default
1243     Выходит из ближайшего цикла или switch — break;
1248 Объявляет — FSymsInstance* Instance = &Entry->Instance;
1249 Объявляет — SYMS_U64 VirtualOffset = Address + Instance->DefaultBase - Entry->Module->Base;
1251 Объявляет — FSymsSymbol* SymsSymbol = nullptr;
1253 Объявляет — constexpr uint32 MaxStringSize = 1024;
1254 Объявляет — const TCHAR* SourceFilePersistent = nullptr;
1255 Объявляет — uint32 SourceFileLine = 0;
1257 Объявляет — SYMS_UnitID UnitID = syms_spatial_map_1d_value_from_point(&Instance->UnitMap, VirtualOffset);
1258 Если (UnitID)
1260   Объявляет — FSymsUnit* Unit = &Instance->Units[static_cast<uint32>(UnitID) - 1];
1262   Объявляет — SYMS_U64 Value = syms_spatial_map_1d_value_from_point(&Unit->ProcMap, VirtualOffset);
1263   Если (Value)
1265     Записывает в SymsSymbol значение reinterpret_cast<FSymsSymbol*>(Value)
1267     Объявляет — SYMS_U64 SeqNumber = syms_spatial_map_1d_value_from_point(&Unit->LineMap, VirtualOffset);
1268     Если (SeqNumber)
1270       Объявляет — SYMS_Line Line = syms_line_from_sequence_voff(&Unit->LineTable, SeqNumber, VirtualOffset);
1271       Если (Line.src_coord.file_id)
1273         Объявляет — SYMS_String8 FileName = Unit->FileTable.strings[Line.src_coord.file_id - 1];
1275         Объявляет — ANSICHAR SourceFile[MaxStringSize];
1276         Вызывает FCStringAnsi::Strncpy(SourceFile, reinterpret_cast<char*>(FileName.str), MaxStringSize)
1277         Записывает в SourceFile[MaxStringSize - 1] значение 0
1278         Записывает в SourceFilePersistent значение StringAllocator.Store(ANSI_TO_TCHAR(SourceFile))
1280         Записывает в SourceFileLine значение Line.src_coord.line
1286 Если (SymsSymbol == nullptr)
1289   Объявляет — SYMS_U64 Value = syms_spatial_map_1d_value_from_point(&Instance->StrippedMap, VirtualOffset);
1290   Если (Value)
1292     Записывает в SymsSymbol значение &Instance->StrippedSymbols[Value - 1]
1295     Записывает в SourceFilePersistent значение StringAllocator.Store(Entry->Module->Name)
1300 Если (!SymsSymbol || !SourceFilePersistent || (SymsSymbol && SymsSymbol->Name[0] == 0))
1302   Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::NotFound, Entry->Module->Name, GUnknownModuleTextSymsLib, GUnknownModuleTextSymsLib, 0)
1308   Вызывает SymbolFilter.Update(Target)
1309   Возвращает false
1312 Объявляет — ANSICHAR SymbolName[MaxStringSize];
1313 Ветка препроцессора — #if USE_DBG_HELP_UNDECORATOR
1314   Вызывает UndecorateAndCopySymbolName(SymbolName, SymsSymbol->Name, MaxStringSize)
1315   Ветка препроцессора — #else
1316     Вызывает FCStringAnsi::Strncpy(SymbolName, SymsSymbol->Name, MaxStringSize)
1318 Записывает в SymbolName[MaxStringSize - 1] значение 0
1319 Объявляет — const TCHAR* SymbolNamePersistent = StringAllocator.Store(ANSI_TO_TCHAR(SymbolName));
1322 Вызывает UpdateResolvedSymbol(Target, ESymbolQueryResult::OK, Entry->Module->Name, SymbolNamePersistent, SourceFilePersistent, static_cast<uint16>(SourceFileLine))
1328 Вызывает SymbolFilter.Update(Target)
1330 Возвращает true
```

<a id="sym-987796"></a>

## TraceServices::FSymslibResolver::WaitForTasks

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 1335 · function

```
void TraceServices::FSymslibResolver::WaitForTasks()
```

AST · строки 1335–1344

```
1337 Объявляет — uint32 OutstandingTasks = TasksInFlight.load(std::memory_order_acquire);
1338 Тело цикла — do
1340   Записывает в OutstandingTasks значение TasksInFlight.load(std::memory_order_acquire)
1341   Вызывает FPlatformProcess::Sleep(0.0)
1338 Условие продолжения — (OutstandingTasks > 0)
```

<a id="sym-987797"></a>

## TraceServices::FSymslibResolver::UpdateSessionInfo

Source/Developer/TraceServices/Private/Model/SymslibResolver.cpp, строка 1348 · function

```
void TraceServices::FSymslibResolver::UpdateSessionInfo() const
```

AST · строки 1348–1361

```
1353 Объявляет — FAnalysisSessionReadScope _(Session);
1354 Объявляет — const IDiagnosticsProvider* DiagnosticsProvider = ReadDiagnosticsProvider(Session);
1355 Если (DiagnosticsProvider && DiagnosticsProvider->IsSessionInfoAvailable())
1357   Объявляет — const FSessionInfo Info = DiagnosticsProvider->GetSessionInfo();
1358   Записывает в Platform значение Info.Platform
1359   Записывает в AppName значение Info.AppName
```

<a id="sym-987798"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSymslib,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-987799"></a>

## TraceServices::FSymslibResolver::FSymslibResolver

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 38 · prototype

```
TraceServices::FSymslibResolver::FSymslibResolver(IAnalysisSession & InSession,IResolvedSymbolFilter & InSymbolFilter)
```

[Разбор связанной реализации](symbols-0988.md#sym-987768)

<a id="sym-987800"></a>

## TraceServices::FSymslibResolver::~FSymslibResolver

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 39 · prototype

```
TraceServices::FSymslibResolver::~FSymslibResolver()
```

[Разбор связанной реализации](symbols-0988.md#sym-987769)

<a id="sym-987801"></a>

## TraceServices::FSymslibResolver::QueueModuleLoad

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 41 · prototype

```
void TraceServices::FSymslibResolver::QueueModuleLoad(const uint8 * ImageId,uint32 ImageIdSize,FModule * Module)
```

[Разбор связанной реализации](symbols-0988.md#sym-987770)

<a id="sym-987802"></a>

## TraceServices::FSymslibResolver::QueueModuleReload

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 42 · prototype

```
void TraceServices::FSymslibResolver::QueueModuleReload(FModule * Module,const TCHAR * Path,TFunction<void (SymbolArray &)> ResolveOnSuccess)
```

[Разбор связанной реализации](symbols-0988.md#sym-987773)

<a id="sym-987803"></a>

## TraceServices::FSymslibResolver::QueueSymbolResolve

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 43 · prototype

```
void TraceServices::FSymslibResolver::QueueSymbolResolve(uint64 Address,FResolvedSymbol * Symbol)
```

[Разбор связанной реализации](symbols-0988.md#sym-987775)

<a id="sym-987804"></a>

## TraceServices::FSymslibResolver::OnAnalysisComplete

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 44 · prototype

```
void TraceServices::FSymslibResolver::OnAnalysisComplete()
```

[Разбор связанной реализации](symbols-0988.md#sym-987776)

<a id="sym-987805"></a>

## TraceServices::FSymslibResolver::GetStats

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 45 · prototype

```
void TraceServices::FSymslibResolver::GetStats(IModuleProvider::FStats * OutStats) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987778)

<a id="sym-987806"></a>

## TraceServices::FSymslibResolver::HasFinishedResolving

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 46 · prototype

```
bool TraceServices::FSymslibResolver::HasFinishedResolving() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987779)

<a id="sym-987807"></a>

## TraceServices::FSymslibResolver::EnumerateSymbolSearchPaths

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 47 · prototype

```
void TraceServices::FSymslibResolver::EnumerateSymbolSearchPaths(TFunctionRef<void (FStringView Path)> Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987780)

<a id="sym-987808"></a>

## TraceServices::FSymslibResolver::MaybeDispatchQueuedAddresses

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 96 · prototype

```
void TraceServices::FSymslibResolver::MaybeDispatchQueuedAddresses()
```

[Разбор связанной реализации](symbols-0988.md#sym-987781)

Комментарий исходника

```
Checks if there are no modules in flight and that the queue has reached
the threshold for dispatching. Note that is up to the caller to synchronize.
```

<a id="sym-987809"></a>

## TraceServices::FSymslibResolver::DispatchQueuedAddresses

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 100 · prototype

```
void TraceServices::FSymslibResolver::DispatchQueuedAddresses()
```

[Разбор связанной реализации](symbols-0988.md#sym-987782)

Комментарий исходника

```
Dispatches the currently queued addresses to be resolved. Note that is up to the caller to synchronize.
```

<a id="sym-987810"></a>

## TraceServices::FSymslibResolver::ResolveSymbols

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 101 · prototype

```
void TraceServices::FSymslibResolver::ResolveSymbols(TArrayView<FQueuedAddress> & QueuedWork)
```

[Разбор связанной реализации](symbols-0988.md#sym-987784)

<a id="sym-987811"></a>

## TraceServices::FSymslibResolver::GetModuleEntry

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 102 · prototype

```
FModuleEntry * TraceServices::FSymslibResolver::GetModuleEntry(FModule * Module) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987785)

<a id="sym-987812"></a>

## TraceServices::FSymslibResolver::GetModuleForAddress

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 103 · prototype

```
FModuleEntry * TraceServices::FSymslibResolver::GetModuleForAddress(uint64 Address) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987786)

<a id="sym-987813"></a>

## TraceServices::FSymslibResolver::UpdateResolvedSymbol

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 104 · prototype

```
void TraceServices::FSymslibResolver::UpdateResolvedSymbol(FResolvedSymbol & Symbol,ESymbolQueryResult Result,const TCHAR * Module,const TCHAR * Name,const TCHAR * File,uint16 Line)
```

[Разбор связанной реализации](symbols-0988.md#sym-987788)

<a id="sym-987814"></a>

## TraceServices::FSymslibResolver::LoadModuleTracked

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 105 · prototype

```
void TraceServices::FSymslibResolver::LoadModuleTracked(FModuleEntry * Entry,FStringView OverrideSearchPath)
```

[Разбор связанной реализации](symbols-0988.md#sym-987789)

<a id="sym-987815"></a>

## TraceServices::FSymslibResolver::LoadModule

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 106 · prototype

```
EModuleStatus TraceServices::FSymslibResolver::LoadModule(FModuleEntry * Entry,FStringView SearchPathView,FStringBuilderBase & OutStatusMessage) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987790)

<a id="sym-987816"></a>

## TraceServices::FSymslibResolver::ResolveSymbolTracked

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 107 · prototype

```
void TraceServices::FSymslibResolver::ResolveSymbolTracked(uint64 Address,FResolvedSymbol & Target,class FSymbolStringAllocator & StringAllocator)
```

[Разбор связанной реализации](symbols-0988.md#sym-987793)

<a id="sym-987817"></a>

## TraceServices::FSymslibResolver::ResolveSymbol

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 108 · prototype

```
bool TraceServices::FSymslibResolver::ResolveSymbol(uint64 Address,FResolvedSymbol & Target,FSymbolStringAllocator & StringAllocator,FModuleEntry * Entry) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987795)

<a id="sym-987818"></a>

## TraceServices::FSymslibResolver::WaitForTasks

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 109 · prototype

```
void TraceServices::FSymslibResolver::WaitForTasks()
```

[Разбор связанной реализации](symbols-0988.md#sym-987796)

<a id="sym-987819"></a>

## TraceServices::FSymslibResolver::UpdateSessionInfo

Source/Developer/TraceServices/Private/Model/SymslibResolver.h, строка 110 · prototype

```
void TraceServices::FSymslibResolver::UpdateSessionInfo() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987797)

<a id="sym-987820"></a>

## TraceServices::FTableImportTask::FTableImportTask

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 17 · function

```
TraceServices::FTableImportTask::FTableImportTask(const FString & InFilePath,FName InTableId,FTableImportService::TableImportCallback InCallback)
```

AST · строки 17–22

```
18 Инициализирует — : Callback(InCallback) , FilePath(InFilePath) , TableId(InTableId)
21 Пустое тело функции.
```

<a id="sym-987821"></a>

## TraceServices::FTableImportTask::~FTableImportTask

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 24 · function

```
TraceServices::FTableImportTask::~FTableImportTask()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-987822"></a>

## TraceServices::FTableImportTask::operator ()

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 28 · function

```
void TraceServices::FTableImportTask::operator ()()
```

AST · строки 28–46

```
30 Объявляет — ETableImportResult Result = ImportTable();
32 Объявляет — TSharedPtr<FTableImportCallbackParams> Params = MakeShared<FTableImportCallbackParams>();
33 Записывает в Params->TableId значение TableId
34 Записывает в Params->Result значение Result
35 Записывает в Params->Table значение Table
36 Записывает в Params->Messages значение Messages
38 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [Callback = this->Callback, Params]() { Callback(Params); }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-987823"></a>

## TraceServices::FTableImportTask::operator ()::__anon278ef8cd0102

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 40 · function

```
TraceServices::FTableImportTask::operator ()::__anon278ef8cd0102()
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [Callback = this->Callback, Params]
41 Вызывает Callback(Params)
```

<a id="sym-987824"></a>

## TraceServices::FTableImportTask::ImportTable

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 48 · function

```
ETableImportResult TraceServices::FTableImportTask::ImportTable()
```

AST · строки 48–92

```
50 Записывает в Table значение MakeShared<TImportTable<FImportTableRow>>()
52 Объявляет — TArray<FString> Lines;
53 Объявляет — bool Result = LoadFileToStringArray(FilePath, Lines);
55 Если (!Result)
57   Вызывает AddError(FText::Format(LOCTEXT("FailedToReadMsg", "Import failed because file {0} could not be read:"), FText::FromString(FilePath)))
58   Возвращает ETableImportResult::EFail
61 Если (Lines.Num() < 2)
63   Вызывает AddError(FText::Format(LOCTEXT("NotEnoughtLinesMsg", "Import failed because the files did not contain a minimum of 2 lines."), FText::FromString(FilePath)))
64   Возвращает ETableImportResult::EFail
67 Если (FilePath.EndsWith(TEXT(".csv")))
69   Записывает в Separator значение TEXT(",")
71 Иначе
71   Если (FilePath.EndsWith(TEXT(".tsv")))
73     Записывает в Separator значение TEXT("\t")
76 Если (!ParseHeader(Lines[0]))
78   Возвращает ETableImportResult::EFail
81 Если (!CreateLayout(Lines[1]))
83   Возвращает ETableImportResult::EFail
86 Если (!ParseData(Lines))
88   Возвращает ETableImportResult::EFail
91 Возвращает ETableImportResult::ESuccess
```

<a id="sym-987825"></a>

## TraceServices::FTableImportTask::ParseHeader

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 94 · function

```
bool TraceServices::FTableImportTask::ParseHeader(const FString & HeaderLine)
```

AST · строки 94–104

```
96 Вызывает HeaderLine.ParseIntoArray(ColumnNames, *Separator, false)
97 Если (ColumnNames.Num() == 0)
99   Вызывает AddError(FText::Format(LOCTEXT("NoColumnsMsg", "Import failed because the file did not contain any columns."), FText::FromString(FilePath)))
100   Возвращает false
103 Возвращает true
```

<a id="sym-987826"></a>

## TraceServices::FTableImportTask::CreateLayout

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 106 · function

```
bool TraceServices::FTableImportTask::CreateLayout(const FString & Line)
```

AST · строки 106–158

```
108 Объявляет — TArray<FString> Values;
109 Вызывает SplitLineIntoValues(Line, Values)
111 Если (Values.Num() != ColumnNames.Num())
113   Вызывает AddError(LOCTEXT("ValuesMismatchMsg1", "Import failed because the number of values on line 1 does not match the number of columns in the header line."))
114   Возвращает false
117 Объявляет — TTableLayout<FImportTableRow>& Layout = Table->EditLayout();
118 Цикл — for (int32 Index = 0; Index < Values.Num(); ++Index)
120   Объявляет — auto ProjectorFunc = [Index](const FImportTableRow& Row) { return Row.GetValue(Index); };
125   Если (ColumnNames[Index].IsEmpty())
127     Записывает в ColumnNames[Index] значение FString::Format(TEXT("Column {0}"), {Index})
130   Объявляет — const FString& Value = Values[Index];
131   Если (Value.IsEmpty())
134     Вызывает Layout.AddColumn<uint32>(*ColumnNames[Index], ProjectorFunc, TableColumnDisplayHint_Summable)
136   Иначе
136     Если (Value.Equals(TEXT("inf")) || Value.Equals(TEXT("-inf")) || Value.Equals(TEXT("infinity")) || Value.Equals(TEXT("-infinity")) || Value.Equals(TEXT("nan")))
138       Вызывает Layout.AddColumn<double>(*ColumnNames[Index], ProjectorFunc, TableColumnDisplayHint_Summable)
140     Иначе
140       Если (Value.IsNumeric())
142         Если (Value.Contains(TEXT(".")))
144           Вызывает Layout.AddColumn<double>(*ColumnNames[Index], ProjectorFunc, TableColumnDisplayHint_Summable)
146         Иначе
148           Вызывает Layout.AddColumn<uint32>(*ColumnNames[Index], ProjectorFunc, TableColumnDisplayHint_Summable)
151       Иначе
153         Вызывает Layout.AddColumn<const TCHAR*>(*ColumnNames[Index], ProjectorFunc)
157 Возвращает true
```

<a id="sym-987827"></a>

## TraceServices::FTableImportTask::CreateLayout::__anon278ef8cd0202

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 121 · function

```
TraceServices::FTableImportTask::CreateLayout::__anon278ef8cd0202(const FImportTableRow& Row)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [Index]
122 Возвращает Row.GetValue(Index)
```

<a id="sym-987828"></a>

## TraceServices::FTableImportTask::ParseData

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 160 · function

```
bool TraceServices::FTableImportTask::ParseData(TArray<FString> & Lines)
```

AST · строки 160–283

```
162 Объявляет — TTableLayout<FImportTableRow>& Layout = Table->EditLayout();
163 Объявляет — bool Restart = false;
165 Объявляет — TArray<bool> HasNonEmptyValues;
166 Вызывает HasNonEmptyValues.AddDefaulted(ColumnNames.Num())
168 Цикл — for (int32 LineIndex = 1; LineIndex < Lines.Num(); ++LineIndex)
170   Объявляет — TArray<FString> Values;
171   Вызывает SplitLineIntoValues(Lines[LineIndex], Values)
173   Если (Values.Num() != ColumnNames.Num())
175     Вызывает AddError(FText::Format(LOCTEXT("ValuesMismatchMsg2", "Import failed because the number of values on line {0} does not match the number of columns in the header line."), LineIndex + 1))
176     Возвращает false
179   Объявляет — FImportTableRow& NewRow = Table->AddRow();
180   Вызывает NewRow.SetNumValues(Values.Num())
181   Цикл — for (int32 ValueIndex = 0; ValueIndex < Values.Num(); ++ValueIndex)
183     Объявляет — ETableColumnType ColumnType = Layout.GetColumnType(ValueIndex);
184     Объявляет — const FString& Value = Values[ValueIndex];
185     Если (ColumnType == TableColumnType_CString)
187       Записывает в HasNonEmptyValues[ValueIndex] значение true
188       Объявляет — const TCHAR* StoredValue = Table->GetStringStore().Store(*Value);
189       Вызывает NewRow.SetValue(ValueIndex, StoredValue)
191     Иначе
191       Если (ColumnType == TableColumnType_Double)
193         Если (Value.IsEmpty())
195           Вызывает NewRow.SetValue(ValueIndex, 0.0f)
196           Переходит к следующей итерации — continue;
198         Иначе
198           Если (Value.IsNumeric())
200             Записывает в HasNonEmptyValues[ValueIndex] значение true
201             Вызывает NewRow.SetValue(ValueIndex, FCString::Atod(*Value))
202             Переходит к следующей итерации — continue;
204           Иначе
204             Если (Value.Equals(TEXT("inf")) || Value.Equals(TEXT("infinity")))
206               Записывает в HasNonEmptyValues[ValueIndex] значение true
207               Вызывает NewRow.SetValue(ValueIndex, std::numeric_limits<double>::infinity())
208               Переходит к следующей итерации — continue;
210             Иначе
210               Если (Value.Equals(TEXT("-inf")) || Value.Equals(TEXT("-infinity")))
212                 Записывает в HasNonEmptyValues[ValueIndex] значение true
213                 Вызывает NewRow.SetValue(ValueIndex, -std::numeric_limits<double>::infinity())
214                 Переходит к следующей итерации — continue;
216               Иначе
216                 Если (Value.Equals(TEXT("nan")))
218                   Записывает в HasNonEmptyValues[ValueIndex] значение true
219                   Вызывает NewRow.SetValue(ValueIndex, std::numeric_limits<double>::quiet_NaN())
220                   Переходит к следующей итерации — continue;
223         Вызывает Layout.SetColumnType(ValueIndex, TableColumnType_CString)
224         Записывает в Restart значение true
225         Выходит из ближайшего цикла или switch — break;
227       Иначе
227         Если (ColumnType == TableColumnType_Int)
229           Если (Value.IsEmpty())
231             Вызывает NewRow.SetValue(ValueIndex, 0)
232             Переходит к следующей итерации — continue;
234           Иначе
234             Если (!Value.IsNumeric())
236               Вызывает Layout.SetColumnType(ValueIndex, TableColumnType_CString)
237               Записывает в Restart значение true
238               Выходит из ближайшего цикла или switch — break;
240             Иначе
240               Если (Value.Contains(TEXT(".")))
242                 Вызывает Layout.SetColumnType(ValueIndex, TableColumnType_Double)
243                 Записывает в Restart значение true
244                 Выходит из ближайшего цикла или switch — break;
247           Записывает в HasNonEmptyValues[ValueIndex] значение true
248           Вызывает NewRow.SetValue(ValueIndex, FCString::Atoi64(*Value))
252   Если (Restart)
254     Объявляет — TSharedPtr<TImportTable<FImportTableRow >> NewTable = MakeShared<TImportTable<FImportTableRow>>();
255     Записывает в NewTable->EditLayout() значение Layout
256     Записывает в Table значение NewTable
257     Вызывает ParseData(Lines)
259     Возвращает true
264 Объявляет — const TCHAR* EmptyValue = Table->GetStringStore().Store(TEXT(""));
265 Цикл — for (int32 Index = 0; Index < HasNonEmptyValues.Num(); ++Index)
267   Если (HasNonEmptyValues[Index] == false)
269     Вызывает Layout.SetColumnType(Index, TableColumnType_CString)
270     Записывает в Restart значение true
274 Если (Restart)
276   Объявляет — TSharedPtr<TImportTable<FImportTableRow >> NewTable = MakeShared<TImportTable<FImportTableRow>>();
277   Записывает в NewTable->EditLayout() значение Layout
278   Записывает в Table значение NewTable
279   Вызывает ParseData(Lines)
282 Возвращает true
```

<a id="sym-987829"></a>

## TraceServices::FTableImportTask::SplitLineIntoValues

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 285 · function

```
void TraceServices::FTableImportTask::SplitLineIntoValues(const FString & InLine,TArray<FString> & OutValues)
```

AST · строки 285–307

```
288 Объявляет — int Start = 0;
289 Объявляет — bool IsInQuotes = false;
290 Объявляет — int Index;
291 Цикл — for (Index = 0; Index < InLine.Len(); ++Index)
293   Если (InLine[Index] == TEXT('"') && (Index == 0 || InLine[Index - 1] != TEXT('\\')))
295     Записывает в IsInQuotes значение !IsInQuotes
297   Иначе
297     Если (!IsInQuotes && InLine[Index] == Separator[0])
299       Объявляет — FString Value = InLine.Mid(Start, Index - Start).TrimQuotes();
300       Вызывает OutValues.Add(std::move(Value))
301       Записывает в Start значение Index + 1
305 Объявляет — FString Value = InLine.Mid(Start, Index - Start).TrimQuotes();
306 Вызывает OutValues.Add(std::move(Value))
```

<a id="sym-987830"></a>

## TraceServices::FTableImportTask::LoadFileToStringArray

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 309 · function

```
bool TraceServices::FTableImportTask::LoadFileToStringArray(const FString & InFilePath,TArray<FString> & Lines)
```

AST · строки 309–319

```
313 Объявляет — auto Visitor = [&Lines](FStringView Line) { Lines.Add(FString(Line)); };
318 Возвращает FFileHelper::LoadFileToStringWithLineVisitor(*FilePath, Visitor)
```

<a id="sym-987831"></a>

## TraceServices::FTableImportTask::LoadFileToStringArray::__anon278ef8cd0302

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 314 · function

```
TraceServices::FTableImportTask::LoadFileToStringArray::__anon278ef8cd0302(FStringView Line)
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — [&Lines]
315 Вызывает Lines.Add(FString(Line))
```

<a id="sym-987832"></a>

## TraceServices::FTableImportTask::AddError

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 321 · function

```
void TraceServices::FTableImportTask::AddError(const FText & Msg)
```

AST · строки 321–324

```
323 Вызывает Messages.Add(FTokenizedMessage::Create(EMessageSeverity::Error, Msg))
```

<a id="sym-987833"></a>

## TraceServices::FTableImportService::ImportTable

Source/Developer/TraceServices/Private/Model/TableImportTask.cpp, строка 326 · function

```
void TraceServices::FTableImportService::ImportTable(const FString & InPath,FName TableId,FTableImportService::TableImportCallback InCallback)
```

AST · строки 326–329

```
328 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, FTableImportTask(InPath, TableId, InCallback))
```

<a id="sym-987834"></a>

## TraceServices::FImportTableRow::GetValue

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 22 · function

```
FColumnValueContainer TraceServices::FImportTableRow::GetValue(uint64 ColumnIndex) const
```

AST · строки 22–25

```
24 Возвращает Values[static_cast<int32>(ColumnIndex)]
```

<a id="sym-987835"></a>

## TraceServices::FImportTableRow::SetValue

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 28 · function

```
void TraceServices::FImportTableRow::SetValue(uint64 ColumnIndex,T Value)
```

AST · строки 28–31

```
30 Записывает в Values[static_cast<int32>(ColumnIndex)] значение Value
```

<a id="sym-987836"></a>

## TraceServices::FImportTableRow::SetNumValues

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 33 · function

```
void TraceServices::FImportTableRow::SetNumValues(uint64 NumColumns)
```

AST · строки 33–36

```
35 Вызывает Values.AddUninitialized(static_cast<int32>(NumColumns))
```

<a id="sym-987837"></a>

## TraceServices::TImportTable::TImportTable

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 49 · function

```
TraceServices::TImportTable::TImportTable()
```

AST · строки 49–53

```
50 Инициализирует — : TTable<RowType, GImportTableAllocatorSlabSize>() , StringStore(TTable<RowType, GImportTableAllocatorSlabSize>::Allocator)
52 Пустое тело функции.
```

<a id="sym-987838"></a>

## TraceServices::TImportTable::~TImportTable

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 54 · prototype

```
TraceServices::TImportTable::~TImportTable()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987839"></a>

## TraceServices::TImportTable::GetStringStore

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 56 · function

```
FStringStore & TraceServices::TImportTable::GetStringStore()
```

Границы Ctags · строки 56–56

```
56 Возвращает StringStore
```

<a id="sym-987840"></a>

## TraceServices::FTableImportTask::FTableImportTask

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 65 · prototype

```
TraceServices::FTableImportTask::FTableImportTask(const FString & InFilePath,FName InTableId,FTableImportService::TableImportCallback InCallback)
```

[Разбор связанной реализации](symbols-0988.md#sym-987820)

<a id="sym-987841"></a>

## TraceServices::FTableImportTask::~FTableImportTask

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 66 · prototype

```
TraceServices::FTableImportTask::~FTableImportTask()
```

[Разбор связанной реализации](symbols-0988.md#sym-987821)

<a id="sym-987842"></a>

## TraceServices::FTableImportTask::operator ()

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 68 · prototype

```
void TraceServices::FTableImportTask::operator ()()
```

[Разбор связанной реализации](symbols-0988.md#sym-987822)

<a id="sym-987843"></a>

## TraceServices::FTableImportTask::ParseHeader

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 70 · prototype

```
bool TraceServices::FTableImportTask::ParseHeader(const FString & HeaderLine)
```

[Разбор связанной реализации](symbols-0988.md#sym-987825)

<a id="sym-987844"></a>

## TraceServices::FTableImportTask::CreateLayout

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 71 · prototype

```
bool TraceServices::FTableImportTask::CreateLayout(const FString & Line)
```

[Разбор связанной реализации](symbols-0988.md#sym-987826)

<a id="sym-987845"></a>

## TraceServices::FTableImportTask::ParseData

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 72 · prototype

```
bool TraceServices::FTableImportTask::ParseData(TArray<FString> & Lines)
```

[Разбор связанной реализации](symbols-0988.md#sym-987828)

<a id="sym-987846"></a>

## TraceServices::FTableImportTask::ImportTable

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 75 · prototype

```
ETableImportResult TraceServices::FTableImportTask::ImportTable()
```

[Разбор связанной реализации](symbols-0988.md#sym-987824)

<a id="sym-987847"></a>

## TraceServices::FTableImportTask::SplitLineIntoValues

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 77 · prototype

```
void TraceServices::FTableImportTask::SplitLineIntoValues(const FString & InLine,TArray<FString> & OutValues)
```

[Разбор связанной реализации](symbols-0988.md#sym-987829)

<a id="sym-987848"></a>

## TraceServices::FTableImportTask::LoadFileToStringArray

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 78 · prototype

```
bool TraceServices::FTableImportTask::LoadFileToStringArray(const FString & InFilePath,TArray<FString> & Lines)
```

[Разбор связанной реализации](symbols-0988.md#sym-987830)

<a id="sym-987849"></a>

## TraceServices::FTableImportTask::AddError

Source/Developer/TraceServices/Private/Model/TableImportTask.h, строка 80 · prototype

```
void TraceServices::FTableImportTask::AddError(const FText & Msg)
```

[Разбор связанной реализации](symbols-0988.md#sym-987832)

<a id="sym-987850"></a>

## TraceServices::FTableMergeTask::FTableMergeTask

Source/Developer/TraceServices/Private/Model/TableMergeTask.cpp, строка 14 · function

```
TraceServices::FTableMergeTask::FTableMergeTask(const TSharedPtr<IUntypedTable> & InTableA,const TSharedPtr<IUntypedTable> & InTableB,FTableMergeService::TableDiffCallback InCallback)
```

AST · строки 14–19

```
15 Инициализирует — : TableA(InTableA) , TableB(InTableB) , Callback(InCallback)
18 Пустое тело функции.
```

<a id="sym-987851"></a>

## TraceServices::FTableMergeTask::operator ()

Source/Developer/TraceServices/Private/Model/TableMergeTask.cpp, строка 21 · function

```
void TraceServices::FTableMergeTask::operator ()()
```

AST · строки 21–38

```
23 Объявляет — const ETableDiffResult Result = MergeTables();
25 Объявляет — TSharedPtr<FTableDiffCallbackParams> Params = MakeShared<FTableDiffCallbackParams>();
26 Записывает в Params->Result значение Result
27 Записывает в Params->Table значение TableC
28 Записывает в Params->Messages значение Messages
30 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady( [Callback = this->Callback, Params]() { Callback(Params); }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-987852"></a>

## TraceServices::FTableMergeTask::operator ()::__anon40ed41220102

Source/Developer/TraceServices/Private/Model/TableMergeTask.cpp, строка 32 · function

```
TraceServices::FTableMergeTask::operator ()::__anon40ed41220102()
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [Callback = this->Callback, Params]
33 Вызывает Callback(Params)
```

<a id="sym-987853"></a>

## TraceServices::FTableMergeTask::MergeTables

Source/Developer/TraceServices/Private/Model/TableMergeTask.cpp, строка 40 · function

```
TraceServices::ETableDiffResult TraceServices::FTableMergeTask::MergeTables()
```

AST · строки 40–64

```
42 Объявляет — const ITableLayout& LayoutA = TableA->GetLayout();
43 Объявляет — const ITableLayout& LayoutB = TableB->GetLayout();
45 Если (LayoutA.GetColumnCount() != LayoutB.GetColumnCount())
47   Вызывает AddError(LOCTEXT("IncompatibleLayoutColumnCount", "Layout incompatible: column count is different."))
48   Возвращает ETableDiffResult::EFail
51 Записывает в TableC значение MakeShared<TImportTable<FImportTableRow>>()
53 Если (!BuildCLayout(LayoutA, LayoutB, TableC->EditLayout()))
55   Возвращает ETableDiffResult::EFail
58 Объявляет — const TSharedPtr<IUntypedTableReader> TableReaderA = MakeShareable(TableA->CreateReader());
59 Объявляет — const TSharedPtr<IUntypedTableReader> TableReaderB = MakeShareable(TableB->CreateReader());
60 Вызывает FillResultUsing<FOnlyA, Sign::Positive>(*TableReaderA)
61 Вызывает FillResultUsing<FOnlyB, Sign::Negative>(*TableReaderB)
63 Возвращает ETableDiffResult::ESuccess
```

<a id="sym-987854"></a>

## TraceServices::FTableMergeTask::BuildCLayout

Source/Developer/TraceServices/Private/Model/TableMergeTask.cpp, строка 66 · function

```
bool TraceServices::FTableMergeTask::BuildCLayout(const ITableLayout & LayoutA,const ITableLayout & LayoutB,TTableLayout<FImportTableRow> & LayoutC)
```

AST · строки 66–195

```
68 Цикл — for (uint64 ColIndex = 0; ColIndex < LayoutA.GetColumnCount(); ++ColIndex)
70   Объявляет — const ETableColumnType ColumnType = LayoutA.GetColumnType(ColIndex);
71   Объявляет — const TCHAR* ColumnName = LayoutA.GetColumnName(ColIndex);
72   Объявляет — const uint32 Flags = LayoutA.GetColumnDisplayHintFlags(ColIndex);
74   Вызывает ensure(ColumnType == LayoutB.GetColumnType(ColIndex))
75   Вызывает ensure(FCString::Stricmp(ColumnName, LayoutB.GetColumnName(ColIndex)) == 0)
77   Объявляет — auto ProjectorFuncCreator = [&LayoutC] { return [ColIndex = LayoutC.GetColumnCount()](const FImportTableRow& Row) { return Row.GetValue(ColIndex); }; };
85   Объявляет — FString DiffColumnName = FString::Format(TEXT("{0} (A-B)"), {ColumnName});
86   Объявляет — FString AColumnName = FString::Format(TEXT("{0} (A)"), {ColumnName});
87   Объявляет — FString BColumnName = FString::Format(TEXT("{0} (B)"), {ColumnName});
89   Выбор ветви — switch (ColumnType)
91     Ветка TableColumnType_CString
92       Вызывает LayoutC.AddColumn<const TCHAR*>(ColumnName, ProjectorFuncCreator(), Flags)
93       Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FBoth>(ColIndex)
94       Выходит из ближайшего цикла или switch — break;
95     Ветка TableColumnType_Bool
97       Если ((Flags & TableColumnDisplayHint_Summable) != 0)
100         Вызывает LayoutC.AddColumn<bool>(*DiffColumnName, ProjectorFuncCreator(), Flags)
101         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FMerged>(ColIndex)
103         Вызывает LayoutC.AddColumn<bool>(*AColumnName, ProjectorFuncCreator(), Flags)
104         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FOnlyA>(ColIndex)
106         Вызывает LayoutC.AddColumn<bool>(*BColumnName, ProjectorFuncCreator(), Flags)
107         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FOnlyB>(ColIndex)
109       Иначе
111         Вызывает LayoutC.AddColumn<bool>(ColumnName, ProjectorFuncCreator(), Flags)
112         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FBoth>(ColIndex)
115       Выходит из ближайшего цикла или switch — break;
116     Ветка TableColumnType_Int
118       Если ((Flags & TableColumnDisplayHint_Summable) != 0)
121         Вызывает LayoutC.AddColumn<int64>(*DiffColumnName, ProjectorFuncCreator(), Flags)
122         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FMerged>(ColIndex)
124         Вызывает LayoutC.AddColumn<uint64>(*AColumnName, ProjectorFuncCreator(), Flags)
125         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FOnlyA>(ColIndex)
127         Вызывает LayoutC.AddColumn<uint64>(*BColumnName, ProjectorFuncCreator(), Flags)
128         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FOnlyB>(ColIndex)
130       Иначе
132         Вызывает AddError(FText::Format( LOCTEXT("LayoutInclompatibleIntNotSummmable", "Column {0} has int values but is not summable."), {FText::FromStringView(ColumnName)}))
135         Возвращает false
138       Выходит из ближайшего цикла или switch — break;
139     Ветка TableColumnType_Float
141       Если ((Flags & TableColumnDisplayHint_Summable) != 0)
144         Вызывает LayoutC.AddColumn<float>(*DiffColumnName, ProjectorFuncCreator(), Flags)
145         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FMerged>(ColIndex)
147         Вызывает LayoutC.AddColumn<float>(*AColumnName, ProjectorFuncCreator(), Flags)
148         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FOnlyA>(ColIndex)
150         Вызывает LayoutC.AddColumn<float>(*BColumnName, ProjectorFuncCreator(), Flags)
151         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FOnlyB>(ColIndex)
153       Иначе
155         Вызывает AddError(FText::Format( LOCTEXT("LayoutInclompatibleFloatNotSummmable", "Column {0} has float values but is not summable."), {FText::FromStringView(ColumnName)}))
158         Возвращает false
161       Выходит из ближайшего цикла или switch — break;
162     Ветка TableColumnType_Double
164       Если ((Flags & TableColumnDisplayHint_Summable) != 0)
167         Вызывает LayoutC.AddColumn<double>(*DiffColumnName, ProjectorFuncCreator(), Flags)
168         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FMerged>(ColIndex)
170         Вызывает LayoutC.AddColumn<double>(*AColumnName, ProjectorFuncCreator(), Flags)
171         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FOnlyA>(ColIndex)
173         Вызывает LayoutC.AddColumn<double>(*BColumnName, ProjectorFuncCreator(), Flags)
174         Вызывает ColumnsMap.AddDefaulted_GetRef().Emplace<FOnlyB>(ColIndex)
176       Иначе
178         Вызывает AddError(FText::Format( LOCTEXT("LayoutInclompatibleDoubleNotSummmable", "Column {0} has double values but is not summable."), {FText::FromStringView(ColumnName)}))
181         Возвращает false
184       Выходит из ближайшего цикла или switch — break;
185     Ветка TableColumnType_Invalid
186       Вызывает AddError(FText::Format( LOCTEXT("LayoutInclompatibleInvalidColumn", "Column {0} has invalid type."), {FText::FromStringView(ColumnName)}))
189       Возвращает false
190     Ветка default
190       Операция — ;
194 Возвращает true
```

<a id="sym-987855"></a>

## TraceServices::FTableMergeTask::BuildCLayout::__anon40ed41220202

Source/Developer/TraceServices/Private/Model/TableMergeTask.cpp, строка 78 · function

```
TraceServices::FTableMergeTask::BuildCLayout::__anon40ed41220202
```

Лямбда AST · строки 78–83

```
77 Захват лямбды — [&LayoutC]
79 Возвращает [ColIndex = LayoutC.GetColumnCount()](const FImportTableRow& Row) { return Row.GetValue(ColIndex); }
```

<a id="sym-987856"></a>

## TraceServices::FTableMergeTask::BuildCLayout::__anon40ed41220202::__anon40ed41220302

Source/Developer/TraceServices/Private/Model/TableMergeTask.cpp, строка 80 · function

```
TraceServices::FTableMergeTask::BuildCLayout::__anon40ed41220202::__anon40ed41220302(const FImportTableRow& Row)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [ColIndex = LayoutC.GetColumnCount()]
81 Возвращает Row.GetValue(ColIndex)
```

<a id="sym-987857"></a>

## TraceServices::FTableMergeTask::AddError

Source/Developer/TraceServices/Private/Model/TableMergeTask.cpp, строка 197 · function

```
void TraceServices::FTableMergeTask::AddError(const FText & Msg)
```

AST · строки 197–200

```
199 Вызывает Messages.Add(FTokenizedMessage::Create(EMessageSeverity::Error, Msg))
```

<a id="sym-987858"></a>

## TraceServices::FTableMergeService::MergeTables

Source/Developer/TraceServices/Private/Model/TableMergeTask.cpp, строка 202 · function

```
void TraceServices::FTableMergeService::MergeTables(const TSharedPtr<IUntypedTable> & TableA,const TSharedPtr<IUntypedTable> & TableB,TableDiffCallback InCallback)
```

AST · строки 202–205

```
204 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, FTableMergeTask(TableA, TableB, InCallback))
```

<a id="sym-987859"></a>

## TraceServices::FTableMergeTask::FTableMergeTask

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 17 · prototype

```
TraceServices::FTableMergeTask::FTableMergeTask(const TSharedPtr<IUntypedTable> & InTableA,const TSharedPtr<IUntypedTable> & InTableB,FTableMergeService::TableDiffCallback InCallback)
```

[Разбор связанной реализации](symbols-0988.md#sym-987850)

<a id="sym-987860"></a>

## TraceServices::FTableMergeTask::operator ()

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 19 · prototype

```
void TraceServices::FTableMergeTask::operator ()()
```

[Разбор связанной реализации](symbols-0988.md#sym-987851)

<a id="sym-987861"></a>

## TraceServices::FTableMergeTask::MergeTables

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 22 · prototype

```
ETableDiffResult TraceServices::FTableMergeTask::MergeTables()
```

[Разбор связанной реализации](symbols-0988.md#sym-987853)

<a id="sym-987862"></a>

## TraceServices::FTableMergeTask::FBoth::FBoth

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 24 · function

```
TraceServices::FTableMergeTask::FBoth::FBoth(uint64 Index)
```

AST · строки 24–24

```
24 Инициализирует — : ColIndex(Index)
24 Пустое тело функции.
```

<a id="sym-987863"></a>

## TraceServices::FTableMergeTask::FOnlyA::FOnlyA

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 25 · function

```
TraceServices::FTableMergeTask::FOnlyA::FOnlyA(uint64 Index)
```

AST · строки 25–25

```
25 Инициализирует — : ColIndex(Index)
25 Пустое тело функции.
```

<a id="sym-987864"></a>

## TraceServices::FTableMergeTask::FOnlyB::FOnlyB

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 26 · function

```
TraceServices::FTableMergeTask::FOnlyB::FOnlyB(uint64 Index)
```

AST · строки 26–26

```
26 Инициализирует — : ColIndex(Index)
26 Пустое тело функции.
```

<a id="sym-987865"></a>

## TraceServices::FTableMergeTask::FMerged::FMerged

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 27 · function

```
TraceServices::FTableMergeTask::FMerged::FMerged(uint64 Index)
```

AST · строки 27–27

```
27 Инициализирует — : ColIndex(Index)
27 Пустое тело функции.
```

<a id="sym-987866"></a>

## TraceServices::FTableMergeTask::BuildCLayout

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 30 · prototype

```
bool TraceServices::FTableMergeTask::BuildCLayout(const ITableLayout & LayoutA,const ITableLayout & LayoutB,TTableLayout<FImportTableRow> & LayoutC)
```

[Разбор связанной реализации](symbols-0988.md#sym-987854)

<a id="sym-987867"></a>

## TraceServices::FTableMergeTask::FillResultUsing

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 33 · prototype

```
void TraceServices::FTableMergeTask::FillResultUsing(IUntypedTableReader & SourceTableReader) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987869)

<a id="sym-987868"></a>

## TraceServices::FTableMergeTask::AddError

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 35 · prototype

```
void TraceServices::FTableMergeTask::AddError(const FText & Msg)
```

[Разбор связанной реализации](symbols-0988.md#sym-987857)

<a id="sym-987869"></a>

## TraceServices::FTableMergeTask::FillResultUsing

Source/Developer/TraceServices/Private/Model/TableMergeTask.h, строка 48 · function

```
void TraceServices::FTableMergeTask::FillResultUsing(IUntypedTableReader & SourceTableReader) const
```

AST · строки 48–124

```
50 Объявляет — const uint64 ColumnsMapCount = static_cast<uint64>(ColumnsMap.Num());
52 Цикл — for (SourceTableReader.SetRowIndex(0); SourceTableReader.IsValid(); SourceTableReader.NextRow())
54   Объявляет — FImportTableRow& Row = TableC->AddRow();
55   Вызывает Row.SetNumValues(ColumnsMapCount)
57   Цикл — for (uint64 DestIndex = 0; DestIndex < ColumnsMapCount; ++DestIndex)
59     Объявляет — const ETableColumnType ColumnType = TableC->GetLayout().GetColumnType(DestIndex);
61     Объявляет — uint64 SourceIndex;
62     Объявляет — int64 Multiplier = 1;
63     Если (const auto* Column = ColumnsMap[static_cast<int32>(DestIndex)].TryGet<FBoth>())
65       Записывает в SourceIndex значение Column->ColIndex
67     Иначе
67       Если (const auto* ColumnA = ColumnsMap[static_cast<int32>(DestIndex)].TryGet<Variant>())
69         Записывает в SourceIndex значение ColumnA->ColIndex
71       Иначе
71         Если (const auto* ColumnM = ColumnsMap[static_cast<int32>(DestIndex)].TryGet<FMerged>())
73           Записывает в SourceIndex значение ColumnM->ColIndex
74           Записывает в Multiplier значение Operation == Sign::Negative ? -1 : 1
76         Иначе
78           Выбор ветви — switch (ColumnType)
80             Ветка TableColumnType_Bool
81               Вызывает Row.SetValue(DestIndex, false)
82               Выходит из ближайшего цикла или switch — break;
83             Ветка TableColumnType_Int
84               Вызывает Row.SetValue(DestIndex, 0)
85               Выходит из ближайшего цикла или switch — break;
86             Ветка TableColumnType_Float
87               Вызывает Row.SetValue(DestIndex, 0.0f)
88               Выходит из ближайшего цикла или switch — break;
89             Ветка TableColumnType_Double
90               Вызывает Row.SetValue(DestIndex, 0.0)
91               Выходит из ближайшего цикла или switch — break;
92             Ветка TableColumnType_CString
93               Вызывает Row.SetValue(DestIndex, TEXT("<>"))
94               Выходит из ближайшего цикла или switch — break;
95             Ветка TableColumnType_Invalid
95               Выходит из ближайшего цикла или switch — break;
96             Ветка default
96               Выходит из ближайшего цикла или switch — break;
98           Переходит к следующей итерации — continue;
101     Выбор ветви — switch (ColumnType)
103       Ветка TableColumnType_Bool
104         Вызывает Row.SetValue(DestIndex, SourceTableReader.GetValueBool(SourceIndex))
105         Выходит из ближайшего цикла или switch — break;
106       Ветка TableColumnType_Int
107         Вызывает Row.SetValue(DestIndex, SourceTableReader.GetValueInt(SourceIndex) * Multiplier)
108         Выходит из ближайшего цикла или switch — break;
109       Ветка TableColumnType_Float
110         Вызывает Row.SetValue(DestIndex, SourceTableReader.GetValueFloat(SourceIndex) * (float)Multiplier)
111         Выходит из ближайшего цикла или switch — break;
112       Ветка TableColumnType_Double
113         Вызывает Row.SetValue(DestIndex, SourceTableReader.GetValueDouble(SourceIndex) * (double)Multiplier)
114         Выходит из ближайшего цикла или switch — break;
115       Ветка TableColumnType_CString
116         Вызывает Row.SetValue(DestIndex, TableC->GetStringStore().Store(SourceTableReader.GetValueCString(SourceIndex)))
117         Выходит из ближайшего цикла или switch — break;
118       Ветка TableColumnType_Invalid
118         Выходит из ближайшего цикла или switch — break;
119       Ветка default
119         Выходит из ближайшего цикла или switch — break;
123 Вызывает SourceTableReader.SetRowIndex(0)
```

<a id="sym-987870"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 15 · prototype

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0988.md#sym-987871) · [вариант 2](symbols-0988.md#sym-987872) · [вариант 3](symbols-0988.md#sym-987873) · [вариант 4](symbols-0988.md#sym-987874) · [вариант 5](symbols-0988.md#sym-987875) · [вариант 6](symbols-0988.md#sym-987876) · [вариант 7](symbols-0988.md#sym-987877) · [вариант 8](symbols-0988.md#sym-987878) · [вариант 9](symbols-0988.md#sym-987879) · [вариант 10](symbols-0988.md#sym-987880) · [вариант 11](symbols-0988.md#sym-987881) · [вариант 12](symbols-0988.md#sym-987882)

<a id="sym-987871"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 18 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 18–21

```
20 Возвращает TableColumnType_Bool
```

<a id="sym-987872"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 24 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 24–27

```
26 Возвращает TableColumnType_Int
```

<a id="sym-987873"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 30 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 30–33

```
32 Возвращает TableColumnType_Int
```

<a id="sym-987874"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 36 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 36–39

```
38 Возвращает TableColumnType_Int
```

<a id="sym-987875"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 42 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 42–45

```
44 Возвращает TableColumnType_Int
```

<a id="sym-987876"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 48 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 48–51

```
50 Возвращает TableColumnType_Int
```

<a id="sym-987877"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 54 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 54–57

```
56 Возвращает TableColumnType_Int
```

<a id="sym-987878"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 60 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 60–63

```
62 Возвращает TableColumnType_Int
```

<a id="sym-987879"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 66 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 66–69

```
68 Возвращает TableColumnType_Int
```

<a id="sym-987880"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 72 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 72–75

```
74 Возвращает TableColumnType_Float
```

<a id="sym-987881"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 78 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 78–81

```
80 Возвращает TableColumnType_Double
```

<a id="sym-987882"></a>

## TraceServices::GetColumnTypeFromNativeType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 84 · function

```
ETableColumnType TraceServices::GetColumnTypeFromNativeType()
```

AST · строки 84–87

```
86 Возвращает TableColumnType_CString
```

<a id="sym-987883"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 91 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(bool Value)
```

Выполняет присваивание BoolValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в BoolValue значение Value
```

<a id="sym-987884"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 96 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(int8 Value)
```

Выполняет присваивание IntValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в IntValue значение Value
```

<a id="sym-987885"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 101 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(uint8 Value)
```

Выполняет присваивание IntValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в IntValue значение Value
```

<a id="sym-987886"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 106 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(int32 Value)
```

Выполняет присваивание IntValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в IntValue значение Value
```

<a id="sym-987887"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 111 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(uint32 Value)
```

Выполняет присваивание IntValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в IntValue значение Value
```

<a id="sym-987888"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 116 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(int64 Value)
```

Выполняет присваивание IntValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в IntValue значение Value
```

<a id="sym-987889"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 121 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(uint64 Value)
```

AST · строки 121–124

```
123 Записывает в IntValue значение int64(Value)
```

<a id="sym-987890"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 126 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(float Value)
```

Выполняет присваивание FloatValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в FloatValue значение Value
```

<a id="sym-987891"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 131 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(double Value)
```

Выполняет присваивание DoubleValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–134

```
133 Записывает в DoubleValue значение Value
```

<a id="sym-987892"></a>

## TraceServices::FColumnValueContainer::FColumnValueContainer

Source/Developer/TraceServices/Private/Model/Tables.h, строка 136 · function

```
TraceServices::FColumnValueContainer::FColumnValueContainer(const TCHAR * Value)
```

Выполняет присваивание StringValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в StringValue значение Value
```

<a id="sym-987893"></a>

## TraceServices::TTableLayout::AddColumn

Source/Developer/TraceServices/Private/Model/Tables.h, строка 157 · function

```
TTableLayout<RowType> & TraceServices::TTableLayout::AddColumn(ColumnNativeType RowType::* MemberVariableColumn,const TCHAR * ColumnName,uint32 DisplayHintFlags=0)
```

Границы Ctags · строки 157–169

```
159 Вызывает Columns.Add({ ColumnName, GetColumnTypeFromNativeType<ColumnNativeType>(), DisplayHintFlags, [MemberVariableColumn](const RowType& Row) -> FColumnValueContainer { return FColumnValueContainer(Row.*MemberVariableColumn); } })
168 Возвращает *this
```

<a id="sym-987894"></a>

## TraceServices::TTableLayout::AddColumn::__anon826a08d70202

Source/Developer/TraceServices/Private/Model/Tables.h, строка 164 · function

```
FColumnValueContainer TraceServices::TTableLayout::AddColumn::__anon826a08d70202(const RowType& Row)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [MemberVariableColumn]
165 Возвращает FColumnValueContainer(Row.*MemberVariableColumn)
```

<a id="sym-987895"></a>

## TraceServices::TTableLayout::AddColumn

Source/Developer/TraceServices/Private/Model/Tables.h, строка 172 · function

```
TTableLayout<RowType> & TraceServices::TTableLayout::AddColumn(ColumnNativeType (RowType::* MemberFunctionColumn)()const,const TCHAR * ColumnName,uint32 DisplayHintFlags=0)
```

Границы Ctags · строки 172–184

```
174 Вызывает Columns.Add({ ColumnName, GetColumnTypeFromNativeType<ColumnNativeType>(), DisplayHintFlags, [MemberFunctionColumn](const RowType& Row) -> FColumnValueContainer { return FColumnValueContainer((Row.*MemberFunctionColumn)()); } })
183 Возвращает *this
```

<a id="sym-987896"></a>

## TraceServices::TTableLayout::AddColumn::__anon826a08d70302

Source/Developer/TraceServices/Private/Model/Tables.h, строка 179 · function

```
FColumnValueContainer TraceServices::TTableLayout::AddColumn::__anon826a08d70302(const RowType& Row)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [MemberFunctionColumn]
180 Возвращает FColumnValueContainer((Row.*MemberFunctionColumn)())
```

<a id="sym-987897"></a>

## TraceServices::TTableLayout::AddColumn

Source/Developer/TraceServices/Private/Model/Tables.h, строка 187 · function

```
TTableLayout<RowType> & TraceServices::TTableLayout::AddColumn(ColumnNativeType (* FunctionColumn)(const RowType &),const TCHAR * ColumnName,uint32 DisplayHintFlags=0)
```

Границы Ctags · строки 187–199

```
189 Вызывает Columns.Add({ ColumnName, GetColumnTypeFromNativeType<ColumnNativeType>(), DisplayHintFlags, [FunctionColumn](const RowType& Row) -> FColumnValueContainer { return FColumnValueContainer(FunctionColumn(Row)); } })
198 Возвращает *this
```

<a id="sym-987898"></a>

## TraceServices::TTableLayout::AddColumn::__anon826a08d70402

Source/Developer/TraceServices/Private/Model/Tables.h, строка 194 · function

```
FColumnValueContainer TraceServices::TTableLayout::AddColumn::__anon826a08d70402(const RowType& Row)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [FunctionColumn]
195 Возвращает FColumnValueContainer(FunctionColumn(Row))
```

<a id="sym-987899"></a>

## TraceServices::TTableLayout::AddColumn

Source/Developer/TraceServices/Private/Model/Tables.h, строка 202 · function

```
TTableLayout<RowType> & TraceServices::TTableLayout::AddColumn(const TCHAR * ColumnName,TFunction<FColumnValueContainer (const RowType &)> Projector,uint32 DisplayHintFlags=0)
```

Границы Ctags · строки 202–210

```
204 Вызывает Columns.Add({ ColumnName, GetColumnTypeFromNativeType<ColumnNativeType>(), DisplayHintFlags, Projector })
209 Возвращает *this
```

<a id="sym-987900"></a>

## TraceServices::TTableLayout::GetColumnCount

Source/Developer/TraceServices/Private/Model/Tables.h, строка 212 · function

```
uint64 TraceServices::TTableLayout::GetColumnCount() const
```

AST · строки 212–215

```
214 Возвращает static_cast<uint64>(Columns.Num())
```

<a id="sym-987901"></a>

## TraceServices::TTableLayout::GetColumnName

Source/Developer/TraceServices/Private/Model/Tables.h, строка 217 · function

```
const TCHAR * TraceServices::TTableLayout::GetColumnName(uint64 ColumnIndex) const
```

AST · строки 217–220

```
219 Возвращает *Columns[static_cast<int32>(ColumnIndex)].Name
```

<a id="sym-987902"></a>

## TraceServices::TTableLayout::GetColumnType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 222 · function

```
ETableColumnType TraceServices::TTableLayout::GetColumnType(uint64 ColumnIndex) const
```

AST · строки 222–225

```
224 Возвращает Columns[static_cast<int32>(ColumnIndex)].Type
```

<a id="sym-987903"></a>

## TraceServices::TTableLayout::SetColumnType

Source/Developer/TraceServices/Private/Model/Tables.h, строка 227 · function

```
void TraceServices::TTableLayout::SetColumnType(uint64 ColumnIndex,ETableColumnType ColumnType)
```

AST · строки 227–230

```
229 Записывает в Columns[static_cast<int32>(ColumnIndex)].Type значение ColumnType
```

<a id="sym-987904"></a>

## TraceServices::TTableLayout::GetColumnDisplayHintFlags

Source/Developer/TraceServices/Private/Model/Tables.h, строка 232 · function

```
uint32 TraceServices::TTableLayout::GetColumnDisplayHintFlags(uint64 ColumnIndex) const
```

AST · строки 232–235

```
234 Возвращает Columns[static_cast<int32>(ColumnIndex)].DisplayHintFlags
```

<a id="sym-987905"></a>

## TraceServices::TTableLayout::GetColumnValue

Source/Developer/TraceServices/Private/Model/Tables.h, строка 237 · function

```
FColumnValueContainer TraceServices::TTableLayout::GetColumnValue(const RowType & Row,uint64 ColumnIndex) const
```

AST · строки 237–240

```
239 Возвращает Columns[static_cast<int32>(ColumnIndex)].Projector(Row)
```

<a id="sym-987906"></a>

## TraceServices::TTableReader::TTableReader

Source/Developer/TraceServices/Private/Model/Tables.h, строка 259 · function

```
TraceServices::TTableReader::TTableReader(const TTableLayout<RowType> & InLayout,const TPagedArray<RowType> & InRows)
```

AST · строки 259–264

```
260 Инициализирует — : Layout(InLayout) , Iterator(InRows.GetIteratorFromItem(0))
263 Записывает в CurrentRow значение Iterator.GetCurrentItem()
```

<a id="sym-987907"></a>

## TraceServices::TTableReader::IsValid

Source/Developer/TraceServices/Private/Model/Tables.h, строка 266 · function

```
bool TraceServices::TTableReader::IsValid() const
```

Результат определяет оператор != для левого операнда CurrentRow и правого операнда nullptr.

AST · строки 266–269

```
268 Возвращает CurrentRow != nullptr
```

<a id="sym-987908"></a>

## TraceServices::TTableReader::NextRow

Source/Developer/TraceServices/Private/Model/Tables.h, строка 271 · function

```
void TraceServices::TTableReader::NextRow()
```

AST · строки 271–274

```
273 Записывает в CurrentRow значение Iterator.NextItem()
```

<a id="sym-987909"></a>

## TraceServices::TTableReader::SetRowIndex

Source/Developer/TraceServices/Private/Model/Tables.h, строка 276 · function

```
void TraceServices::TTableReader::SetRowIndex(uint64 RowIndex)
```

AST · строки 276–279

```
278 Записывает в CurrentRow значение Iterator.SetPosition(RowIndex)
```

<a id="sym-987910"></a>

## TraceServices::TTableReader::GetCurrentRow

Source/Developer/TraceServices/Private/Model/Tables.h, строка 281 · function

```
const RowType * TraceServices::TTableReader::GetCurrentRow() const
```

AST · строки 281–284

```
283 Возвращает CurrentRow
```

<a id="sym-987911"></a>

## TraceServices::TTableReader::GetValueBool

Source/Developer/TraceServices/Private/Model/Tables.h, строка 286 · function

```
bool TraceServices::TTableReader::GetValueBool(uint64 ColumnIndex) const
```

AST · строки 286–305

```
288 Если (!CurrentRow)
290   Возвращает false
292 Объявляет — ETableColumnType ColumnType = Layout.GetColumnType(ColumnIndex);
293 Выбор ветви — switch (ColumnType)
295   Ветка TableColumnType_Bool
296     Возвращает Layout.GetColumnValue(*CurrentRow, ColumnIndex).BoolValue
297   Ветка TableColumnType_Int
298     Возвращает static_cast<bool>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).IntValue)
299   Ветка TableColumnType_Float
300     Возвращает static_cast<bool>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).FloatValue)
301   Ветка TableColumnType_Double
302     Возвращает static_cast<bool>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).DoubleValue)
304 Возвращает false
```

<a id="sym-987912"></a>

## TraceServices::TTableReader::GetValueInt

Source/Developer/TraceServices/Private/Model/Tables.h, строка 307 · function

```
int64 TraceServices::TTableReader::GetValueInt(uint64 ColumnIndex) const
```

AST · строки 307–326

```
309 Если (!CurrentRow)
311   Возвращает 0
313 Объявляет — ETableColumnType ColumnType = Layout.GetColumnType(ColumnIndex);
314 Выбор ветви — switch (ColumnType)
316   Ветка TableColumnType_Bool
317     Возвращает static_cast<int64>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).BoolValue)
318   Ветка TableColumnType_Int
319     Возвращает Layout.GetColumnValue(*CurrentRow, ColumnIndex).IntValue
320   Ветка TableColumnType_Float
321     Возвращает static_cast<int64>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).FloatValue)
322   Ветка TableColumnType_Double
323     Возвращает static_cast<int64>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).DoubleValue)
325 Возвращает 0
```

<a id="sym-987913"></a>

## TraceServices::TTableReader::GetValueFloat

Source/Developer/TraceServices/Private/Model/Tables.h, строка 328 · function

```
float TraceServices::TTableReader::GetValueFloat(uint64 ColumnIndex) const
```

AST · строки 328–347

```
330 Если (!CurrentRow)
332   Возвращает 0.0
334 Объявляет — ETableColumnType ColumnType = Layout.GetColumnType(ColumnIndex);
335 Выбор ветви — switch (ColumnType)
337   Ветка TableColumnType_Bool
338     Возвращает static_cast<float>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).BoolValue)
339   Ветка TableColumnType_Int
340     Возвращает static_cast<float>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).IntValue)
341   Ветка TableColumnType_Float
342     Возвращает Layout.GetColumnValue(*CurrentRow, ColumnIndex).FloatValue
343   Ветка TableColumnType_Double
344     Возвращает static_cast<float>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).DoubleValue)
346 Возвращает 0.0
```

<a id="sym-987914"></a>

## TraceServices::TTableReader::GetValueDouble

Source/Developer/TraceServices/Private/Model/Tables.h, строка 349 · function

```
double TraceServices::TTableReader::GetValueDouble(uint64 ColumnIndex) const
```

AST · строки 349–368

```
351 Если (!CurrentRow)
353   Возвращает 0.0
355 Объявляет — ETableColumnType ColumnType = Layout.GetColumnType(ColumnIndex);
356 Выбор ветви — switch (ColumnType)
358   Ветка TableColumnType_Bool
359     Возвращает static_cast<double>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).BoolValue)
360   Ветка TableColumnType_Int
361     Возвращает static_cast<double>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).IntValue)
362   Ветка TableColumnType_Float
363     Возвращает static_cast<double>(Layout.GetColumnValue(*CurrentRow, ColumnIndex).FloatValue)
364   Ветка TableColumnType_Double
365     Возвращает Layout.GetColumnValue(*CurrentRow, ColumnIndex).DoubleValue
367 Возвращает 0.0
```

<a id="sym-987915"></a>

## TraceServices::TTableReader::GetValueCString

Source/Developer/TraceServices/Private/Model/Tables.h, строка 370 · function

```
const TCHAR * TraceServices::TTableReader::GetValueCString(uint64 ColumnIndex) const
```

AST · строки 370–383

```
372 Если (!CurrentRow)
374   Возвращает TEXT("")
376 Объявляет — ETableColumnType ColumnType = Layout.GetColumnType(ColumnIndex);
377 Если (ColumnType == TableColumnType_CString)
379   Объявляет — const TCHAR* CStringValue = Layout.GetColumnValue(*CurrentRow, ColumnIndex).StringValue;
380   Возвращает CStringValue ? CStringValue : TEXT("")
382 Возвращает TEXT("")
```

<a id="sym-987916"></a>

## TraceServices::TTableBase::TTableBase

Source/Developer/TraceServices/Private/Model/Tables.h, строка 396 · prototype

```
TraceServices::TTableBase::TTableBase()
```

Явное объявление · строки 396–396

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987917"></a>

## TraceServices::TTableBase::TTableBase

Source/Developer/TraceServices/Private/Model/Tables.h, строка 398 · function

```
TraceServices::TTableBase::TTableBase(TTableLayout<RowType> InLayout)
```

AST · строки 398–402

```
399 Инициализирует — : Layout(InLayout)
400 Пустое тело функции.
```

<a id="sym-987918"></a>

## TraceServices::TTableBase::~TTableBase

Source/Developer/TraceServices/Private/Model/Tables.h, строка 404 · prototype

```
TraceServices::TTableBase::~TTableBase()
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987919"></a>

## TraceServices::TTableBase::GetLayout

Source/Developer/TraceServices/Private/Model/Tables.h, строка 406 · function

```
const ITableLayout & TraceServices::TTableBase::GetLayout() const
```

Границы Ctags · строки 406–409

```
408 Возвращает Layout
```

<a id="sym-987920"></a>

## TraceServices::TTableBase::GetRowCount

Source/Developer/TraceServices/Private/Model/Tables.h, строка 411 · function

```
uint64 TraceServices::TTableBase::GetRowCount() const
```

AST · строки 411–414

```
413 Возвращает GetRows().Num()
```

<a id="sym-987921"></a>

## TraceServices::TTableBase::CreateReader

Source/Developer/TraceServices/Private/Model/Tables.h, строка 416 · function

```
ITableReader<RowType> * TraceServices::TTableBase::CreateReader() const
```

AST · строки 416–419

```
418 Возвращает new TTableReader<RowType>(Layout, GetRows())
```

<a id="sym-987922"></a>

## TraceServices::TTableBase::EditLayout

Source/Developer/TraceServices/Private/Model/Tables.h, строка 421 · function

```
TTableLayout<RowType> & TraceServices::TTableBase::EditLayout()
```

Границы Ctags · строки 421–424

```
423 Возвращает Layout
```

<a id="sym-987923"></a>

## TraceServices::TTableBase::GetRows

Source/Developer/TraceServices/Private/Model/Tables.h, строка 427 · prototype

```
const TPagedArray<RowType> & TraceServices::TTableBase::GetRows() const
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-987924"></a>

## TraceServices::TTableView::TTableView

Source/Developer/TraceServices/Private/Model/Tables.h, строка 437 · function

```
TraceServices::TTableView::TTableView(const TPagedArray<RowType> & InRows)
```

AST · строки 437–440

```
438 Инициализирует — : Rows(InRows)
439 Пустое тело функции.
```

<a id="sym-987925"></a>

## TraceServices::TTableView::GetRows

Source/Developer/TraceServices/Private/Model/Tables.h, строка 443 · function

```
const TPagedArray<RowType> & TraceServices::TTableView::GetRows() const
```

Границы Ctags · строки 443–446

```
445 Возвращает Rows
```

<a id="sym-987926"></a>

## TraceServices::TTable::TTable

Source/Developer/TraceServices/Private/Model/Tables.h, строка 456 · function

```
TraceServices::TTable::TTable()
```

AST · строки 456–461

```
457 Инициализирует — : Allocator(AllocatorSlabSize) , Rows(Allocator, 1024)
459 Пустое тело функции.
```

<a id="sym-987927"></a>

## TraceServices::TTable::TTable

Source/Developer/TraceServices/Private/Model/Tables.h, строка 463 · function

```
TraceServices::TTable::TTable(TTableLayout<RowType> Layout)
```

AST · строки 463–469

```
464 Инициализирует — : TTableBase<RowType>(Layout) , Allocator(AllocatorSlabSize) , Rows(Allocator, 1024)
467 Пустое тело функции.
```

<a id="sym-987928"></a>

## TraceServices::TTable::AddRow

Source/Developer/TraceServices/Private/Model/Tables.h, строка 471 · function

```
RowType & TraceServices::TTable::AddRow()
```

Возвращает результат Rows.PushBack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 471–474

```
473 Возвращает Rows.PushBack()
```

<a id="sym-987929"></a>

## TraceServices::TTable::GetRows

Source/Developer/TraceServices/Private/Model/Tables.h, строка 480 · function

```
const TPagedArray<RowType> & TraceServices::TTable::GetRows() const
```

Границы Ctags · строки 480–483

```
482 Возвращает Rows
```

<a id="sym-987930"></a>

## TraceServices::FTasksProvider::FTasksProvider

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 39 · function

```
TraceServices::FTasksProvider::FTasksProvider(IAnalysisSession & InSession)
```

AST · строки 39–82

```
40 Инициализирует — : Session(InSession) , EditableCounterProvider(EditCounterProvider(Session))
43 Ветка препроцессора — #if 0
47   Объявляет — FAnalysisSessionEditScope _(Session);
49   Объявляет — const int32 ValidThreadId = 42;
50   Объявляет — const int32 InvalidThreadId = 0;
51   Объявляет — const double InvalidTimestamp = 0;
53   Объявляет — TArray64<TaskTrace::FId>& Thread = ExecutionThreads.FindOrAdd(ValidThreadId);
55   Объявляет — auto MockTaskExecution = [this, Thread = &Thread](TaskTrace::FId TaskId, double StartedTimestamp, double FinishedTimestamp) -> FTaskInfo& { FTaskInfo& Task = GetOrCreateTask(TaskId); Task.Id = TaskId; Task.StartedTimestamp = StartedTimestamp; Task.FinishedTimestamp = FinishedTimestamp; Thread->Add(Task.Id); return Task; };
65   Объявляет — FTaskInfo& Task1 = MockTaskExecution(0, 5, 10);
66   Объявляет — FTaskInfo& Task2 = MockTaskExecution(1, 15, 20);
68   Вызывает check(GetTask(InvalidThreadId, InvalidTimestamp) == nullptr)
69   Вызывает check(GetTask(ValidThreadId, InvalidTimestamp) == nullptr)
70   Вызывает check(GetTask(ValidThreadId, 5) == &Task1)
71   Вызывает check(GetTask(ValidThreadId, 7) == &Task1)
72   Вызывает check(GetTask(ValidThreadId, 10) == nullptr)
73   Вызывает check(GetTask(ValidThreadId, 12) == nullptr)
74   Вызывает check(GetTask(ValidThreadId, 17) == &Task2)
75   Вызывает check(GetTask(ValidThreadId, 22) == nullptr)
78   Записывает в FirstTaskId значение TaskTrace::InvalidId
79   Вызывает ExecutionThreads.Empty()
80   Вызывает Tasks.Empty()
```

<a id="sym-987931"></a>

## TraceServices::FTasksProvider::CreateCounters

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 84 · function

```
void TraceServices::FTasksProvider::CreateCounters()
```

AST · строки 84–130

```
86 Вызывает check(bCountersCreated == false)
87 Объявляет — FAnalysisSessionEditScope _(Session);
89 Записывает в WaitingForPrerequisitesTasksCounter значение EditableCounterProvider.CreateEditableCounter()
90 Вызывает WaitingForPrerequisitesTasksCounter->SetName(TEXT("Tasks::WaitingForPrerequisitesTasks"))
91 Вызывает WaitingForPrerequisitesTasksCounter->SetDescription(TEXT("Tasks: the number of tasks waiting for prerequisites (blocked by dependency)"))
92 Вызывает WaitingForPrerequisitesTasksCounter->SetIsFloatingPoint(false)
94 Записывает в TaskLatencyCounter значение EditableCounterProvider.CreateEditableCounter()
95 Вызывает TaskLatencyCounter->SetName(TEXT("Tasks::TaskLatency"))
96 Вызывает TaskLatencyCounter->SetDescription(TEXT("Tasks: tasks latency - the time from scheduling to execution start"))
97 Вызывает TaskLatencyCounter->SetIsFloatingPoint(true)
99 Записывает в ScheduledTasksCounter значение EditableCounterProvider.CreateEditableCounter()
100 Вызывает ScheduledTasksCounter->SetName(TEXT("Tasks::ScheduledTasks"))
101 Вызывает ScheduledTasksCounter->SetDescription(TEXT("Tasks: number of scheduled tasks excluding named threads (the size of the queue)"))
102 Вызывает ScheduledTasksCounter->SetIsFloatingPoint(false)
104 Записывает в NamedThreadsScheduledTasksCounter значение EditableCounterProvider.CreateEditableCounter()
105 Вызывает NamedThreadsScheduledTasksCounter->SetName(TEXT("Tasks::NamedThreadsScheduledTasks"))
106 Вызывает NamedThreadsScheduledTasksCounter->SetDescription(TEXT("Tasks: number of scheduled tasks for named threads"))
107 Вызывает NamedThreadsScheduledTasksCounter->SetIsFloatingPoint(false)
109 Записывает в RunningTasksCounter значение EditableCounterProvider.CreateEditableCounter()
110 Вызывает RunningTasksCounter->SetName(TEXT("Tasks::RunningTasks"))
111 Вызывает RunningTasksCounter->SetDescription(TEXT("Tasks: level of parallelism - the number of tasks being executed"))
112 Вызывает RunningTasksCounter->SetIsFloatingPoint(false)
114 Записывает в ExecutionTimeCounter значение EditableCounterProvider.CreateEditableCounter()
115 Вызывает ExecutionTimeCounter->SetName(TEXT("Tasks::ExecutionTime"))
116 Вызывает ExecutionTimeCounter->SetDescription(TEXT("Tasks: execution time"))
117 Вызывает ExecutionTimeCounter->SetIsFloatingPoint(true)
119 Записывает в AliveTasksCounter значение EditableCounterProvider.CreateEditableCounter()
120 Вызывает AliveTasksCounter->SetName(TEXT("Tasks::AliveTasks"))
121 Вызывает AliveTasksCounter->SetDescription(TEXT("Tasks: the numbers of tasks alive (created but not destroyed)"))
122 Вызывает AliveTasksCounter->SetIsFloatingPoint(false)
124 Записывает в AliveTasksSizeCounter значение EditableCounterProvider.CreateEditableCounter()
125 Вызывает AliveTasksSizeCounter->SetName(TEXT("Tasks::AliveTasksSize"))
126 Вызывает AliveTasksSizeCounter->SetDescription(TEXT("Tasks: the total size of alive tasks (created but not destroyed)"))
127 Вызывает AliveTasksSizeCounter->SetIsFloatingPoint(false)
129 Записывает в bCountersCreated значение true
```

<a id="sym-987932"></a>

## TraceServices::FTasksProvider::Init

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 132 · function

```
void TraceServices::FTasksProvider::Init(uint32 InVersion)
```

AST · строки 132–140

```
134 Записывает в Version значение InVersion
136 Если (!bCountersCreated)
138   Вызывает CreateCounters()
```

<a id="sym-987933"></a>

## TraceServices::FTasksProvider::TaskCreated

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 142 · function

```
void TraceServices::FTasksProvider::TaskCreated(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId,uint64 TaskSize)
```

AST с фрагментами · строки 142–175

```
144 Вызывает UE_LOG(LogTraceServices, Verbose, TEXT("TaskCreated(TaskId: %" UINT64_FMT ", Timestamp %.6f)"), TaskId, Timestamp)
146 Вызывает InitTaskIdToIndexConversion(TaskId)
148 Объявляет — FTaskInfo* Task = TryGetOrCreateTask(TaskId);
149 Если (Task == nullptr)
151   Вызывает UE_LOG(LogTraceServices, Log, TEXT("TaskCreated(TaskId %" UINT64_FMT ", Timestamp %.6f) skipped"), TaskId, Timestamp)
152   Завершает вызов без значения
159 Объявляет — bool bDuplicateEvent = Task->CreatedTimestamp != FTaskInfo::InvalidTimestamp;
161 Записывает в Task->CreatedTimestamp значение Timestamp
162 Записывает в Task->CreatedThreadId значение ThreadId
163 Записывает в Task->TaskSize значение TaskSize
165 Если (!bDuplicateEvent)
167   Если (!bCountersCreated)
169     Вызывает CreateCounters()
172   Вызывает AliveTasksCounter->SetValue(Timestamp, ++AliveTasksNum)
173   Вызывает AliveTasksSizeCounter->SetValue(Timestamp, AliveTasksSize += TaskSize)
```

<a id="sym-987934"></a>

## TraceServices::FTasksProvider::TaskLaunched

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 177 · function

```
void TraceServices::FTasksProvider::TaskLaunched(TaskTrace::FId TaskId,const TCHAR * DebugName,bool bTracked,int32 ThreadToExecuteOn,double Timestamp,uint32 ThreadId,uint64 TaskSize)
```

AST с фрагментами · строки 177–212

```
179 Вызывает UE_LOG(LogTraceServices, Verbose, TEXT("TaskLaunched(TaskId: %" UINT64_FMT ", DebugName: %s, bTracked: %d, Timestamp %.6f)"), TaskId, DebugName, bTracked, Timestamp)
181 Вызывает InitTaskIdToIndexConversion(TaskId)
183 Объявляет — FTaskInfo* Task = TryGetOrCreateTask(TaskId);
184 Если (Task == nullptr)
186   Вызывает UE_LOG(LogTraceServices, Log, TEXT("TaskLaunched(TaskId %" UINT64_FMT ", DebugName %s, bTracked %d, Timestamp %.6f) skipped"), TaskId, DebugName, bTracked, Timestamp)
187   Завершает вызов без значения
190 Если (Task->CreatedTimestamp == FTaskInfo::InvalidTimestamp)
192   Вызывает TaskCreated(TaskId, Timestamp, ThreadId, TaskSize)
195 Объявляет — bool bDuplicateEvent = Task->LaunchedTimestamp != FTaskInfo::InvalidTimestamp;
197 Записывает в Task->DebugName значение DebugName
198 Записывает в Task->bTracked значение bTracked
199 Записывает в Task->ThreadToExecuteOn значение ThreadToExecuteOn
200 Записывает в Task->LaunchedTimestamp значение Timestamp
201 Записывает в Task->LaunchedThreadId значение ThreadId
203 Если (!bDuplicateEvent)
205   Если (!bCountersCreated)
207     Вызывает CreateCounters()
210   Вызывает WaitingForPrerequisitesTasksCounter->SetValue(Timestamp, ++WaitingForPrerequisitesTasksNum)
```

<a id="sym-987935"></a>

## TraceServices::FTasksProvider::TaskScheduled

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 214 · function

```
void TraceServices::FTasksProvider::TaskScheduled(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId)
```

AST с фрагментами · строки 214–247

```
216 Вызывает InitTaskIdToIndexConversion(TaskId)
218 Объявляет — FTaskInfo* Task = TryGetOrCreateTask(TaskId);
219 Если (Task == nullptr)
221   Вызывает UE_LOG(LogTraceServices, Log, TEXT("TaskScheduled(TaskId %" UINT64_FMT ", Timestamp %.6f) skipped"), TaskId, Timestamp)
222   Завершает вызов без значения
225 Объявляет — bool bDuplicateEvent = Task->ScheduledTimestamp != FTaskInfo::InvalidTimestamp;
227 Записывает в Task->ScheduledTimestamp значение Timestamp
228 Записывает в Task->ScheduledThreadId значение ThreadId
230 Если (!bDuplicateEvent)
232   Если (!bCountersCreated)
234     Вызывает CreateCounters()
237   Вызывает WaitingForPrerequisitesTasksCounter->SetValue(Timestamp, --WaitingForPrerequisitesTasksNum)
238   Если (IsNamedThread(Task->ThreadToExecuteOn))
240     Вызывает NamedThreadsScheduledTasksCounter->SetValue(Timestamp, ++ScheduledTasksNum)
242   Иначе
244     Вызывает ScheduledTasksCounter->SetValue(Timestamp, ++ScheduledTasksNum)
```

<a id="sym-987936"></a>

## TraceServices::FTasksProvider::SubsequentAdded

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 249 · function

```
void TraceServices::FTasksProvider::SubsequentAdded(TaskTrace::FId TaskId,TaskTrace::FId SubsequentId,double Timestamp,uint32 ThreadId)
```

AST с фрагментами · строки 249–283

```
251 Вызывает InitTaskIdToIndexConversion(TaskId)
255 Объявляет — FTaskInfo* Task = TryGetOrCreateTask(TaskId);
256 Если (Task == nullptr)
258   Вызывает UE_LOG(LogTraceServices, Log, TEXT("SubsequentAdded(TaskId %" UINT64_FMT ", SubsequentId %" UINT64_FMT ", Timestamp %.6f) skipped, task %" UINT64_FMT " doesn't exists"), TaskId, SubsequentId, Timestamp, TaskId)
259   Завершает вызов без значения
262 Объявляет — FTaskInfo* SubsequentTask = TryGetOrCreateTask(SubsequentId);
263 Если (SubsequentTask == nullptr)
265   Вызывает UE_LOG(LogTraceServices, Log, TEXT("SubsequentAdded(TaskId %" UINT64_FMT ", SubsequentId %" UINT64_FMT ", Timestamp %.6f) skipped, subsequent task %" UINT64_FMT " doesn't exists"), TaskId, SubsequentId, Timestamp, SubsequentId)
266   Завершает вызов без значения
271 Если (SubsequentTask->StartedTimestamp == FTaskInfo::InvalidTimestamp || SubsequentTask->StartedTimestamp >= Timestamp)
273   Вызывает AddRelative(TEXT("Subsequent"), TaskId, &FTaskInfo::Subsequents, SubsequentId, Timestamp, ThreadId)
275   Вызывает AddRelative(TEXT("Prerequisite"), SubsequentId, &FTaskInfo::Prerequisites, TaskId, Timestamp, ThreadId)
277 Иначе
279   Вызывает AddRelative(TEXT("Parent"), TaskId, &FTaskInfo::ParentTasks, SubsequentId, Timestamp, ThreadId)
281   Вызывает AddRelative(TEXT("Nested"), SubsequentId, &FTaskInfo::NestedTasks, TaskId, Timestamp, ThreadId)
```

<a id="sym-987937"></a>

## TraceServices::FTasksProvider::TaskStarted

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 285 · function

```
void TraceServices::FTasksProvider::TaskStarted(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId)
```

AST с фрагментами · строки 285–328

```
287 Вызывает InitTaskIdToIndexConversion(TaskId)
289 Объявляет — FTaskInfo* Task = TryGetOrCreateTask(TaskId);
290 Если (Task == nullptr)
292   Вызывает UE_LOG(LogTraceServices, Log, TEXT("TaskStarted(TaskId %" UINT64_FMT ", Timestamp %.6f) skipped"), TaskId, Timestamp)
293   Завершает вызов без значения
296 Если (Task->ScheduledTimestamp == FTaskInfo::InvalidTimestamp && Task->LaunchedTimestamp != FTaskInfo::InvalidTimestamp)
299   Вызывает TaskScheduled(TaskId, Timestamp, Task->LaunchedThreadId)
302 Объявляет — bool bDuplicateEvent = Task->StartedTimestamp != FTaskInfo::InvalidTimestamp;
304 Записывает в Task->StartedTimestamp значение Timestamp
305 Записывает в Task->StartedThreadId значение ThreadId
307 Вызывает ExecutionThreads.FindOrAdd(ThreadId).Add(TaskId)
309 Если (!bDuplicateEvent)
311   Если (!bCountersCreated)
313     Вызывает CreateCounters()
316   Если (IsNamedThread(Task->ThreadToExecuteOn))
318     Вызывает NamedThreadsScheduledTasksCounter->SetValue(Timestamp, --ScheduledTasksNum)
320   Иначе
322     Вызывает ScheduledTasksCounter->SetValue(Timestamp, --ScheduledTasksNum)
324   Вызывает RunningTasksCounter->SetValue(Timestamp, ++RunningTasksNum)
326   Вызывает TaskLatencyCounter->SetValue(Timestamp, Task->StartedTimestamp - Task->ScheduledTimestamp)
```

<a id="sym-987938"></a>

## TraceServices::FTasksProvider::TaskFinished

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 330 · function

```
void TraceServices::FTasksProvider::TaskFinished(TaskTrace::FId TaskId,double Timestamp)
```

AST с фрагментами · строки 330–361

```
332 Вызывает InitTaskIdToIndexConversion(TaskId)
334 Объявляет — FTaskInfo* Task = TryGetTask(TaskId);
335 Если (Task == nullptr)
337   Вызывает UE_LOG(LogTraceServices, Log, TEXT("TaskFinished(TaskId %" UINT64_FMT ", Timestamp %.6f) skipped"), TaskId, Timestamp)
338   Завершает вызов без значения
341 Если (Task->StartedTimestamp == FTaskInfo::InvalidTimestamp && Task->LaunchedTimestamp != FTaskInfo::InvalidTimestamp)
344   Вызывает TaskStarted(TaskId, Timestamp, Task->LaunchedThreadId)
347 Объявляет — bool bDuplicateEvent = Task->FinishedTimestamp != FTaskInfo::InvalidTimestamp;
349 Записывает в Task->FinishedTimestamp значение Timestamp
351 Если (!bDuplicateEvent)
353   Если (!bCountersCreated)
355     Вызывает CreateCounters()
358   Вызывает RunningTasksCounter->SetValue(Timestamp, --RunningTasksNum)
359   Вызывает ExecutionTimeCounter->SetValue(Timestamp, Task->FinishedTimestamp - Task->StartedTimestamp)
```

<a id="sym-987939"></a>

## TraceServices::FTasksProvider::TaskCompleted

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 363 · function

```
void TraceServices::FTasksProvider::TaskCompleted(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId)
```

AST с фрагментами · строки 363–384

```
365 Вызывает InitTaskIdToIndexConversion(TaskId)
369 Объявляет — FTaskInfo* Task = TryGetOrCreateTask(TaskId);
370 Если (Task == nullptr)
372   Вызывает UE_LOG(LogTraceServices, Log, TEXT("TaskCompleted(TaskId %" UINT64_FMT ", Timestamp %.6f) skipped"), TaskId, Timestamp)
373   Завершает вызов без значения
376 Если (Task->FinishedTimestamp == FTaskInfo::InvalidTimestamp && Task->LaunchedTimestamp != FTaskInfo::InvalidTimestamp)
379   Вызывает TaskFinished(TaskId, Timestamp)
382 Записывает в Task->CompletedTimestamp значение Timestamp
383 Записывает в Task->CompletedThreadId значение ThreadId
```

<a id="sym-987940"></a>

## TraceServices::FTasksProvider::TaskDestroyed

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 386 · function

```
void TraceServices::FTasksProvider::TaskDestroyed(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId)
```

AST с фрагментами · строки 386–418

```
388 Вызывает InitTaskIdToIndexConversion(TaskId)
390 Объявляет — FTaskInfo* Task = TryGetOrCreateTask(TaskId);
391 Если (Task == nullptr)
393   Вызывает UE_LOG(LogTraceServices, Log, TEXT("TaskDestroyed(TaskId %" UINT64_FMT ", Timestamp %.6f) skipped"), TaskId, Timestamp)
394   Завершает вызов без значения
397 Если (Task->CompletedTimestamp == FTaskInfo::InvalidTimestamp && Task->LaunchedTimestamp != FTaskInfo::InvalidTimestamp)
400   Вызывает TaskCompleted(TaskId, Timestamp, ThreadId)
403 Объявляет — bool bUpdateCounters = Task->LaunchedTimestamp != FTaskInfo::InvalidTimestamp;
405 Записывает в Task->DestroyedTimestamp значение Timestamp
406 Записывает в Task->DestroyedThreadId значение ThreadId
408 Если (bUpdateCounters)
410   Если (!bCountersCreated)
412     Вызывает CreateCounters()
415   Вызывает AliveTasksCounter->SetValue(Timestamp, --AliveTasksNum)
416   Вызывает AliveTasksSizeCounter->SetValue(Timestamp, AliveTasksSize -= Task->TaskSize)
```

<a id="sym-987941"></a>

## TraceServices::FTasksProvider::WaitingStarted

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 420 · function

```
void TraceServices::FTasksProvider::WaitingStarted(TArray<TaskTrace::FId> InTasks,double Timestamp,uint32 ThreadId)
```

AST · строки 420–427

```
422 Объявляет — FWaitingForTasks Waiting;
423 Записывает в Waiting.Tasks значение MoveTemp(InTasks)
424 Записывает в Waiting.StartedTimestamp значение Timestamp
426 Вызывает WaitingThreads.FindOrAdd(ThreadId).Add(MoveTemp(Waiting))
```

<a id="sym-987942"></a>

## TraceServices::FTasksProvider::WaitingFinished

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 429 · function

```
void TraceServices::FTasksProvider::WaitingFinished(double Timestamp,uint32 ThreadId)
```

AST · строки 429–439

```
431 Объявляет — TArray64<FWaitingForTasks>* Thread = WaitingThreads.Find(ThreadId);
432 Если (Thread == nullptr)
434   Вызывает UE_LOGF(LogTraceServices, Log, "WaitingFinished task event (Thread %d, Timestamp %.6f) skipped.", ThreadId, Timestamp)
435   Завершает вызов без значения
438 Записывает в Thread->Last().FinishedTimestamp значение Timestamp
```

<a id="sym-987943"></a>

## TraceServices::FTasksProvider::InitTaskIdToIndexConversion

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 441 · function

```
void TraceServices::FTasksProvider::InitTaskIdToIndexConversion(TaskTrace::FId InFirstTaskId)
```

AST · строки 441–448

```
443 Вызывает check(InFirstTaskId != TaskTrace::InvalidId)
444 Если (FirstTaskId == TaskTrace::InvalidId)
446   Записывает в FirstTaskId значение InFirstTaskId
```

<a id="sym-987944"></a>

## TraceServices::FTasksProvider::GetTaskIndex

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 450 · function

```
int64 TraceServices::FTasksProvider::GetTaskIndex(TaskTrace::FId TaskId) const
```

AST · строки 450–453

```
452 Возвращает (int64)TaskId - FirstTaskId
```

<a id="sym-987945"></a>

## TraceServices::FTasksProvider::TryGetTask

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 455 · function

```
const FTaskInfo * TraceServices::FTasksProvider::TryGetTask(TaskTrace::FId TaskId) const
```

AST · строки 455–460

```
457 Вызывает check(TaskId != TaskTrace::InvalidId)
458 Объявляет — int64 TaskIndex = GetTaskIndex(TaskId);
459 Возвращает Tasks.IsValidIndex(TaskIndex) ? &Tasks[TaskIndex] : nullptr
```

<a id="sym-987946"></a>

## TraceServices::FTasksProvider::TryGetTask

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 462 · function

```
FTaskInfo * TraceServices::FTasksProvider::TryGetTask(TaskTrace::FId TaskId)
```

AST · строки 462–465

```
464 Возвращает const_cast<FTaskInfo*>(const_cast<const FTasksProvider*>(this)->TryGetTask(TaskId))
```

<a id="sym-987947"></a>

## TraceServices::FTasksProvider::TryGetOrCreateTask

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 467 · function

```
FTaskInfo * TraceServices::FTasksProvider::TryGetOrCreateTask(TaskTrace::FId TaskId)
```

AST · строки 467–489

```
469 Объявляет — int64 TaskIndex = GetTaskIndex(TaskId);
473 Если (TaskIndex < 0)
475   Возвращает nullptr
478 Если (TaskIndex >= Tasks.Num())
480   Объявляет — int64 PrevNum = Tasks.Num();
481   Вызывает Tasks.AddDefaulted(TaskIndex - Tasks.Num() + 1)
482   Цикл — for (int64 Index = PrevNum; Index != Tasks.Num(); ++Index)
484     Записывает в Tasks[Index].Id значение Index + FirstTaskId
488 Возвращает &Tasks[TaskIndex]
```

<a id="sym-987948"></a>

## TraceServices::FTasksProvider::IsNamedThread

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 491 · function

```
bool TraceServices::FTasksProvider::IsNamedThread(int32 Thread)
```

AST · строки 491–494

```
493 Возвращает ENamedThreads::GetThreadIndex((ENamedThreads::Type)Thread) != ENamedThreads::AnyThread
```

<a id="sym-987949"></a>

## TraceServices::FTasksProvider::AddRelative

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 496 · function

```
void TraceServices::FTasksProvider::AddRelative(const TCHAR * RelationType,TaskTrace::FId TaskId,TArray<FTaskInfo::FRelationInfo> FTaskInfo::* RelationsPtr,TaskTrace::FId RelativeId,double Timestamp,uint32 ThreadId)
```

AST с фрагментами · строки 496–510

```
498 Вызывает UE_LOG(LogTraceServices, Verbose, TEXT("%s (%" UINT64_FMT ") added to TaskId: %" UINT64_FMT ", Timestamp %.6f)"), RelationType, RelativeId, TaskId, Timestamp)
500 Вызывает InitTaskIdToIndexConversion(TaskId)
502 Объявляет — FTaskInfo* Task = TryGetTask(TaskId);
503 Если (Task == nullptr)
505   Вызывает UE_LOG(LogTraceServices, Log, TEXT("Add%s(TaskId %" UINT64_FMT ", OtherId: %" UINT64_FMT ", Timestamp %.6f) skipped"), RelationType, TaskId, RelativeId, Timestamp)
506   Завершает вызов без значения
509 Вызывает (Task->*RelationsPtr).Emplace(RelativeId, Timestamp, ThreadId)
```

<a id="sym-987950"></a>

## TraceServices::FTasksProvider::TryGetTask

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 515 · function

```
const FTaskInfo * TraceServices::FTasksProvider::TryGetTask(uint32 ThreadId,double Timestamp) const
```

AST · строки 515–539

```
517 Объявляет — const TArray64<TaskTrace::FId>* Thread = ExecutionThreads.Find(ThreadId);
518 Если (Thread == nullptr)
520   Возвращает nullptr
523 Объявляет — int64 NextTaskIndex = Algo::LowerBound(*Thread, Timestamp, [this](TaskTrace::FId TaskId, double Timestamp) { const FTaskInfo* Task = TryGetTask(TaskId); return Task != nullptr && Task->StartedTimestamp <= Timestamp; } );
531 Если (NextTaskIndex == 0)
533   Возвращает nullptr
536 Объявляет — TaskTrace::FId TaskId = (*Thread)[NextTaskIndex - 1];
537 Объявляет — const FTaskInfo* Task = TryGetTask(TaskId);
538 Возвращает Task != nullptr && Task->FinishedTimestamp > Timestamp ? Task : nullptr
```

<a id="sym-987951"></a>

## TraceServices::FTasksProvider::TryGetTask::__anon1c51af600102

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 525 · function

```
TraceServices::FTasksProvider::TryGetTask::__anon1c51af600102(TaskTrace::FId TaskId, double Timestamp)
```

Лямбда AST · строки 525–528

```
524 Захват лямбды — [this]
526 Объявляет — const FTaskInfo* Task = TryGetTask(TaskId);
527 Возвращает Task != nullptr && Task->StartedTimestamp <= Timestamp
```

<a id="sym-987952"></a>

## TraceServices::FTasksProvider::TryGetWaiting

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 541 · function

```
const FWaitingForTasks * TraceServices::FTasksProvider::TryGetWaiting(const TCHAR * TimerName,uint32 ThreadId,double Timestamp) const
```

AST · строки 541–571

```
543 Если (FCString::Strcmp(TimerName, TEXT("WaitUntilTasksComplete")) != 0 && FCString::Strcmp(TimerName, TEXT("GameThreadWaitForTask")) != 0 && FCString::Strcmp(TimerName, TEXT("Tasks::Wait")) != 0 && FCString::Strcmp(TimerName, TEXT("Tasks::BusyWait")) != 0)
548   Возвращает nullptr
551 Объявляет — const TArray64<FWaitingForTasks>* Thread = WaitingThreads.Find(ThreadId);
552 Если (Thread == nullptr)
554   Возвращает nullptr
557 Объявляет — int64 NextWaitingIndex = Algo::LowerBound(*Thread, Timestamp, [this](const FWaitingForTasks& Waiting, double Timestamp) { return Waiting.StartedTimestamp <= Timestamp; } );
564 Если (NextWaitingIndex == 0)
566   Возвращает nullptr
569 Объявляет — const FWaitingForTasks& Waiting = (*Thread)[NextWaitingIndex - 1];
570 Возвращает Waiting.FinishedTimestamp > Timestamp || Waiting.FinishedTimestamp == FTaskInfo::InvalidTimestamp ? &Waiting : nullptr
```

<a id="sym-987953"></a>

## TraceServices::FTasksProvider::TryGetWaiting::__anon1c51af600202

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 559 · function

```
TraceServices::FTasksProvider::TryGetWaiting::__anon1c51af600202(const FWaitingForTasks& Waiting, double Timestamp)
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — [this]
560 Возвращает Waiting.StartedTimestamp <= Timestamp
```

<a id="sym-987954"></a>

## TraceServices::FTasksProvider::TryGetParallelForTasks

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 573 · function

```
TArray<TaskTrace::FId> TraceServices::FTasksProvider::TryGetParallelForTasks(const TCHAR * TimerName,uint32 ThreadId,double StartTime,double EndTime) const
```

AST · строки 573–594

```
575 Объявляет — TArray<TaskTrace::FId> Result;
577 Если (FCString::Strcmp(TimerName, TEXT("ParallelFor")) != 0)
579   Возвращает Result
582 Вызывает EnumerateTasks(StartTime, EndTime, ETaskEnumerationOption::Alive, [ThreadId, StartTime, EndTime, &Result] (const FTaskInfo& Task) { if (Task.LaunchedThreadId == ThreadId && Task.LaunchedTimestamp > StartTime && Task.FinishedTimestamp < EndTime) { Result.Add(Task.Id); } return ETaskEnumerationResult::Continue; } )
593 Возвращает Result
```

<a id="sym-987955"></a>

## TraceServices::FTasksProvider::TryGetParallelForTasks::__anon1c51af600302

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 584 · function

```
TraceServices::FTasksProvider::TryGetParallelForTasks::__anon1c51af600302(const FTaskInfo& Task)
```

Лямбда AST · строки 584–590

```
583 Захват лямбды — [ThreadId, StartTime, EndTime, &Result]
585 Если (Task.LaunchedThreadId == ThreadId && Task.LaunchedTimestamp > StartTime && Task.FinishedTimestamp < EndTime)
587   Вызывает Result.Add(Task.Id)
589 Возвращает ETaskEnumerationResult::Continue
```

<a id="sym-987956"></a>

## TraceServices::FTasksProvider::GetNumTasks

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 596 · function

```
int64 TraceServices::FTasksProvider::GetNumTasks() const
```

Возвращает результат Tasks.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 596–599

```
598 Возвращает Tasks.Num()
```

<a id="sym-987957"></a>

## TraceServices::FTasksProvider::EnumerateTasks

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 601 · function

```
void TraceServices::FTasksProvider::EnumerateTasks(double StartTime,double EndTime,ETaskEnumerationOption EnumerationOption,TaskCallback Callback) const
```

AST · строки 601–676

```
603 Операция — using FSelector = bool(*)(double, double, const FTaskInfo&);
604 Объявляет — FSelector Selectors[(uint32)ETaskEnumerationOption::Count] = { // Alive [](double StartTime, double EndTime, const FTaskInfo& Task) { // created before `StartTime` and destroyed after `EndTime` return (Task.CreatedTimestamp <= EndTime || Task.CreatedTimestamp == FTaskInfo::InvalidTimestamp) && (Task.DestroyedTimestamp >= StartTime || Task.DestroyedTimestamp == FTaskInfo::InvalidTimestamp); }, // Launched [](double StartTime, double EndTime, const FTaskInfo& Task) { // launched between `StartTime` and `EndTime` return Task.LaunchedTimestamp >= StartTime && Task.LaunchedTimestamp <= EndTime; }, // Active [](double StartTime, double EndTime, const FTaskInfo& Task) { // completed before `StartTime` and destroyed after `EndTime` return (Task.StartedTimestamp < EndTime && Task.StartedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.FinishedTimestamp > StartTime || Task.FinishedTimestamp == FTaskInfo::InvalidTimestamp); }, // WaitingForPrerequisites [](double StartTime, double EndTime, const FTaskInfo& Task) { // launched before `StartTime` and scheduled after `EndTime` return (Task.LaunchedTimestamp <= StartTime && Task.LaunchedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.ScheduledTimestamp >= EndTime || Task.ScheduledTimestamp == FTaskInfo::InvalidTimestamp); }, // Queued [](double StartTime, double EndTime, const FTaskInfo& Task) { // scheduled before `StartTime` and started execution after `EndTime` return (Task.ScheduledTimestamp <= StartTime && Task.ScheduledTimestamp != FTaskInfo::InvalidTimestamp) && (Task.StartedTimestamp >= EndTime || Task.StartedTimestamp == FTaskInfo::InvalidTimestamp); }, // Executing [](double StartTime, double EndTime, const FTaskInfo& Task) { // started execution before `StartTime` and finished after `EndTime` return (Task.StartedTimestamp <= StartTime && Task.StartedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.FinishedTimestamp >= EndTime || Task.FinishedTimestamp == FTaskInfo::InvalidTimestamp); }, // WaitingForNested [](double StartTime, double EndTime, const FTaskInfo& Task) { // finished execution before `StartTime` and completed after `EndTime` return (Task.FinishedTimestamp <= StartTime && Task.FinishedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.CompletedTimestamp >= EndTime || Task.CompletedTimestamp == FTaskInfo::InvalidTimestamp); }, // Completed [](double StartTime, double EndTime, const FTaskInfo& Task) { // completed before `StartTime` and destroyed after `EndTime` return (Task.CompletedTimestamp <= StartTime && Task.CompletedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.DestroyedTimestamp >= EndTime || Task.DestroyedTimestamp == FTaskInfo::InvalidTimestamp); }, };
655 Объявляет — auto Enumerate = [StartTime, EndTime, Callback = MoveTemp(Callback), this](auto Selector) { for (const TPair<uint32, TArray64<TaskTrace::FId>>& KeyValue : ExecutionThreads) { const TArray64<TaskTrace::FId>& TaskIds = KeyValue.Value; for (int64 i = 0; i != TaskIds.Num(); ++i) { const FTaskInfo* Task = TryGetTask(TaskIds[i]); check(Task); if (Task != nullptr && Selector(StartTime, EndTime, *Task)) { if (Callback(*Task) == ETaskEnumerationResult::Stop) { break; } } } } };
675 Вызывает Enumerate(Selectors[(uint32)EnumerationOption])
```

<a id="sym-987958"></a>

## TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600402

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 608 · function

```
TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600402()
```

Лямбда AST · строки 608–611

```
607 Захват лямбды — []
609 Возвращает (Task.CreatedTimestamp <= EndTime || Task.CreatedTimestamp == FTaskInfo::InvalidTimestamp) && (Task.DestroyedTimestamp >= StartTime || Task.DestroyedTimestamp == FTaskInfo::InvalidTimestamp)
```

<a id="sym-987959"></a>

## TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600502

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 614 · function

```
TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600502()
```

Лямбда AST · строки 614–616

```
613 Захват лямбды — []
615 Возвращает Task.LaunchedTimestamp >= StartTime && Task.LaunchedTimestamp <= EndTime
```

<a id="sym-987960"></a>

## TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600602

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 619 · function

```
TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600602()
```

Лямбда AST · строки 619–622

```
618 Захват лямбды — []
620 Возвращает (Task.StartedTimestamp < EndTime && Task.StartedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.FinishedTimestamp > StartTime || Task.FinishedTimestamp == FTaskInfo::InvalidTimestamp)
```

<a id="sym-987961"></a>

## TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600702

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 625 · function

```
TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600702()
```

Лямбда AST · строки 625–628

```
624 Захват лямбды — []
626 Возвращает (Task.LaunchedTimestamp <= StartTime && Task.LaunchedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.ScheduledTimestamp >= EndTime || Task.ScheduledTimestamp == FTaskInfo::InvalidTimestamp)
```

<a id="sym-987962"></a>

## TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600802

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 631 · function

```
TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600802()
```

Лямбда AST · строки 631–634

```
630 Захват лямбды — []
632 Возвращает (Task.ScheduledTimestamp <= StartTime && Task.ScheduledTimestamp != FTaskInfo::InvalidTimestamp) && (Task.StartedTimestamp >= EndTime || Task.StartedTimestamp == FTaskInfo::InvalidTimestamp)
```

<a id="sym-987963"></a>

## TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600902

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 637 · function

```
TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600902()
```

Лямбда AST · строки 637–640

```
636 Захват лямбды — []
638 Возвращает (Task.StartedTimestamp <= StartTime && Task.StartedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.FinishedTimestamp >= EndTime || Task.FinishedTimestamp == FTaskInfo::InvalidTimestamp)
```

<a id="sym-987964"></a>

## TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600a02

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 643 · function

```
TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600a02()
```

Лямбда AST · строки 643–646

```
642 Захват лямбды — []
644 Возвращает (Task.FinishedTimestamp <= StartTime && Task.FinishedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.CompletedTimestamp >= EndTime || Task.CompletedTimestamp == FTaskInfo::InvalidTimestamp)
```

<a id="sym-987965"></a>

## TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600b02

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 649 · function

```
TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600b02()
```

Лямбда AST · строки 649–652

```
648 Захват лямбды — []
650 Возвращает (Task.CompletedTimestamp <= StartTime && Task.CompletedTimestamp != FTaskInfo::InvalidTimestamp) && (Task.DestroyedTimestamp >= EndTime || Task.DestroyedTimestamp == FTaskInfo::InvalidTimestamp)
```

<a id="sym-987966"></a>

## TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600c02

Source/Developer/TraceServices/Private/Model/TasksProfiler.cpp, строка 656 · function

```
TraceServices::FTasksProvider::EnumerateTasks::__anon1c51af600c02(auto Selector)
```

Лямбда AST · строки 656–673

```
655 Захват лямбды — [StartTime, EndTime, Callback = MoveTemp(Callback), this]
657 Перебор — for (const TPair<uint32, TArray64<TaskTrace::FId>>& KeyValue : ExecutionThreads)
659   Объявляет — const TArray64<TaskTrace::FId>& TaskIds = KeyValue.Value;
660   Цикл — for (int64 i = 0; i != TaskIds.Num(); ++i)
662     Объявляет — const FTaskInfo* Task = TryGetTask(TaskIds[i]);
663     Вызывает check(Task)
664     Если (Task != nullptr && Selector(StartTime, EndTime, *Task))
666       Если (Callback(*Task) == ETaskEnumerationResult::Stop)
668         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-987967"></a>

## TraceServices::FTasksProvider::FTasksProvider

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 19 · prototype

```
TraceServices::FTasksProvider::FTasksProvider(IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0988.md#sym-987930)

<a id="sym-987968"></a>

## TraceServices::FTasksProvider::~FTasksProvider

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 20 · prototype

```
TraceServices::FTasksProvider::~FTasksProvider()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-987969"></a>

## TraceServices::FTasksProvider::Init

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 22 · prototype

```
void TraceServices::FTasksProvider::Init(uint32 Version)
```

[Разбор связанной реализации](symbols-0988.md#sym-987932)

<a id="sym-987970"></a>

## TraceServices::FTasksProvider::TaskCreated

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 25 · prototype

```
void TraceServices::FTasksProvider::TaskCreated(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId,uint64 TaskSize)
```

[Разбор связанной реализации](symbols-0988.md#sym-987933)

Комментарий исходника

```
traces consumption
```

<a id="sym-987971"></a>

## TraceServices::FTasksProvider::TaskLaunched

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 26 · prototype

```
void TraceServices::FTasksProvider::TaskLaunched(TaskTrace::FId TaskId,const TCHAR * DebugName,bool bTracked,int32 ThreadToExecuteOn,double Timestamp,uint32 ThreadId,uint64 TaskSize)
```

[Разбор связанной реализации](symbols-0988.md#sym-987934)

<a id="sym-987972"></a>

## TraceServices::FTasksProvider::TaskScheduled

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 27 · prototype

```
void TraceServices::FTasksProvider::TaskScheduled(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987935)

<a id="sym-987973"></a>

## TraceServices::FTasksProvider::SubsequentAdded

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 28 · prototype

```
void TraceServices::FTasksProvider::SubsequentAdded(TaskTrace::FId TaskId,TaskTrace::FId SubsequentId,double Timestamp,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987936)

<a id="sym-987974"></a>

## TraceServices::FTasksProvider::TaskStarted

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 29 · prototype

```
void TraceServices::FTasksProvider::TaskStarted(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987937)

<a id="sym-987975"></a>

## TraceServices::FTasksProvider::TaskFinished

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 30 · prototype

```
void TraceServices::FTasksProvider::TaskFinished(TaskTrace::FId TaskId,double Timestamp)
```

[Разбор связанной реализации](symbols-0988.md#sym-987938)

<a id="sym-987976"></a>

## TraceServices::FTasksProvider::TaskCompleted

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 31 · prototype

```
void TraceServices::FTasksProvider::TaskCompleted(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987939)

<a id="sym-987977"></a>

## TraceServices::FTasksProvider::TaskDestroyed

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 32 · prototype

```
void TraceServices::FTasksProvider::TaskDestroyed(TaskTrace::FId TaskId,double Timestamp,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987940)

<a id="sym-987978"></a>

## TraceServices::FTasksProvider::WaitingStarted

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 34 · prototype

```
void TraceServices::FTasksProvider::WaitingStarted(TArray<TaskTrace::FId> Tasks,double Timestamp,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987941)

<a id="sym-987979"></a>

## TraceServices::FTasksProvider::WaitingFinished

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 35 · prototype

```
void TraceServices::FTasksProvider::WaitingFinished(double Timestamp,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987942)

<a id="sym-987980"></a>

## TraceServices::FTasksProvider::TryGetTask

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 38 · prototype

```
const FTaskInfo * TraceServices::FTasksProvider::TryGetTask(uint32 ThreadId,double Timestamp) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987950)

Комментарий исходника

```
ITasksProvider impl
```

<a id="sym-987981"></a>

## TraceServices::FTasksProvider::TryGetTask

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 39 · prototype

```
const FTaskInfo * TraceServices::FTasksProvider::TryGetTask(TaskTrace::FId TaskId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987945)

<a id="sym-987982"></a>

## TraceServices::FTasksProvider::TryGetWaiting

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 40 · prototype

```
const FWaitingForTasks * TraceServices::FTasksProvider::TryGetWaiting(const TCHAR * TimerName,uint32 ThreadId,double Timestamp) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987952)

<a id="sym-987983"></a>

## TraceServices::FTasksProvider::TryGetParallelForTasks

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 41 · prototype

```
TArray<TaskTrace::FId> TraceServices::FTasksProvider::TryGetParallelForTasks(const TCHAR * TimerName,uint32 ThreadId,double StartTime,double EndTime) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987954)

<a id="sym-987984"></a>

## TraceServices::FTasksProvider::GetNumTasks

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 42 · prototype

```
int64 TraceServices::FTasksProvider::GetNumTasks() const
```

[Разбор связанной реализации](symbols-0988.md#sym-987956)

<a id="sym-987985"></a>

## TraceServices::FTasksProvider::EnumerateTasks

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 43 · prototype

```
void TraceServices::FTasksProvider::EnumerateTasks(double StartTime,double EndTime,ETaskEnumerationOption EnumerationOption,TaskCallback Callback) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987957)

<a id="sym-987986"></a>

## TraceServices::FTasksProvider::InitTaskIdToIndexConversion

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 47 · prototype

```
void TraceServices::FTasksProvider::InitTaskIdToIndexConversion(TaskTrace::FId FirstTaskId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987943)

Комментарий исходника

```
initializes conversion of task id to its index in the internal container, if it's not initialized already
```

<a id="sym-987987"></a>

## TraceServices::FTasksProvider::GetTaskIndex

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 50 · prototype

```
int64 TraceServices::FTasksProvider::GetTaskIndex(TaskTrace::FId TaskId) const
```

[Разбор связанной реализации](symbols-0988.md#sym-987944)

Комментарий исходника

```
translates `TaskId` to the index into `Tasks` array,
```

<a id="sym-987988"></a>

## TraceServices::FTasksProvider::TryGetTask

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 52 · prototype

```
FTaskInfo * TraceServices::FTasksProvider::TryGetTask(TaskTrace::FId TaskId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987946)

<a id="sym-987989"></a>

## TraceServices::FTasksProvider::TryGetOrCreateTask

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 54 · prototype

```
FTaskInfo * TraceServices::FTasksProvider::TryGetOrCreateTask(TaskTrace::FId TaskId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987947)

Комментарий исходника

```
default-constructs a task if required
```

<a id="sym-987990"></a>

## TraceServices::FTasksProvider::IsNamedThread

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 56 · prototype

```
bool TraceServices::FTasksProvider::IsNamedThread(int32 Thread)
```

[Разбор связанной реализации](symbols-0988.md#sym-987948)

<a id="sym-987991"></a>

## TraceServices::FTasksProvider::CreateCounters

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 58 · prototype

```
void TraceServices::FTasksProvider::CreateCounters()
```

[Разбор связанной реализации](symbols-0988.md#sym-987931)

<a id="sym-987992"></a>

## TraceServices::FTasksProvider::AddRelative

Source/Developer/TraceServices/Private/Model/TasksProfilerPrivate.h, строка 60 · prototype

```
void TraceServices::FTasksProvider::AddRelative(const TCHAR * RelativeType,TaskTrace::FId TaskId,TArray<FTaskInfo::FRelationInfo> FTaskInfo::* RelationsPtr,TaskTrace::FId RelativeId,double Timestamp,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0988.md#sym-987949)

<a id="sym-987993"></a>

## TraceServices::FThreadProvider::FThreadProvider

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 13 · function

```
TraceServices::FThreadProvider::FThreadProvider(IAnalysisSession & InSession)
```

AST · строки 13–16

```
14 Инициализирует — : Session(InSession)
15 Пустое тело функции.
```

<a id="sym-987994"></a>

## TraceServices::FThreadProvider::~FThreadProvider

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 18 · function

```
TraceServices::FThreadProvider::~FThreadProvider()
```

AST · строки 18–24

```
20 Перебор — for (FThreadInfoInternal* Thread : SortedThreads)
22   Операция — delete Thread
```

<a id="sym-987995"></a>

## TraceServices::FThreadProvider::AddGameThread

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 26 · function

```
void TraceServices::FThreadProvider::AddGameThread(uint32 Id)
```

AST · строки 26–30

```
28 Объявляет — const FString Name = FName(NAME_GameThread).GetPlainNameString();
29 Вызывает AddThread(Id, *Name, EThreadPriority(-2))
```

<a id="sym-987996"></a>

## TraceServices::FThreadProvider::AddThread

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 32 · function

```
void TraceServices::FThreadProvider::AddThread(uint32 Id,const TCHAR * Name,EThreadPriority Priority)
```

AST · строки 32–66

```
34 Вызывает Session.WriteAccessCheck()
36 Объявляет — FThreadInfoInternal* ThreadInfo;
37 Если (!ThreadMap.Contains(Id))
39   Записывает в ThreadInfo значение new FThreadInfoInternal()
40   Записывает в ThreadInfo->Id значение Id
41   Записывает в ThreadInfo->FallbackSortOrder значение SortedThreads.Num()
42   Вызывает SortedThreads.Add(ThreadInfo)
43   Вызывает ThreadMap.Add(Id, ThreadInfo)
45 Иначе
47   Записывает в ThreadInfo значение ThreadMap[Id]
49 Если (Name != nullptr)
51   Если (Name[0] != 0)
53     Записывает в ThreadInfo->Name значение Session.StoreString(Name)
56   Если (!FCString::Strcmp(Name, TEXT("RHIThread")))
58     Объявляет — const TCHAR* GroupName = Session.StoreString(TEXT("Render"));
59     Вызывает SetThreadGroup(Id, GroupName)
62   Записывает в ThreadInfo->PrioritySortOrder значение GetPrioritySortOrder(Priority)
64 Вызывает SortThreads()
65 Операция — ++ModCount
```

<a id="sym-987997"></a>

## TraceServices::FThreadProvider::SetThreadPriority

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 68 · function

```
void TraceServices::FThreadProvider::SetThreadPriority(uint32 Id,EThreadPriority Priority)
```

AST · строки 68–78

```
70 Вызывает Session.WriteAccessCheck()
72 Вызывает check(ThreadMap.Contains(Id))
73 Объявляет — FThreadInfoInternal* ThreadInfo = ThreadMap[Id];
74 Вызывает ensure(ThreadInfo->PrioritySortOrder != -2)
75 Записывает в ThreadInfo->PrioritySortOrder значение GetPrioritySortOrder(Priority)
76 Вызывает SortThreads()
77 Операция — ++ModCount
```

<a id="sym-987998"></a>

## TraceServices::FThreadProvider::SetThreadGroup

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 80 · function

```
void TraceServices::FThreadProvider::SetThreadGroup(uint32 Id,const TCHAR * GroupName)
```

AST · строки 80–90

```
82 Вызывает Session.WriteAccessCheck()
84 Вызывает check(ThreadMap.Contains(Id))
85 Объявляет — FThreadInfoInternal* ThreadInfo = ThreadMap[Id];
86 Записывает в ThreadInfo->GroupName значение GroupName
87 Записывает в ThreadInfo->GroupSortOrder значение GetGroupSortOrder(GroupName)
88 Вызывает SortThreads()
89 Операция — ++ModCount
```

<a id="sym-987999"></a>

## TraceServices::FThreadProvider::EnumerateThreads

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 92 · function

```
void TraceServices::FThreadProvider::EnumerateThreads(TFunctionRef<void (const FThreadInfo &)> Callback) const
```

AST · строки 92–104

```
94 Вызывает Session.ReadAccessCheck()
96 Перебор — for (const FThreadInfoInternal* Thread : SortedThreads)
98   Объявляет — FThreadInfo ThreadInfo;
99   Записывает в ThreadInfo.Id значение Thread->Id
100   Записывает в ThreadInfo.Name значение Thread->Name
101   Записывает в ThreadInfo.GroupName значение Thread->GroupName
102   Вызывает Callback(ThreadInfo)
```

<a id="sym-988000"></a>

## TraceServices::FThreadProvider::GetThreadName

Source/Developer/TraceServices/Private/Model/Threads.cpp, строка 106 · function

```
const TCHAR * TraceServices::FThreadProvider::GetThreadName(uint32 ThreadId) const
```

AST · строки 106–116

```
108 Вызывает Session.ReadAccessCheck()
110 Объявляет — const FThreadInfoInternal* const* FindIt = ThreadMap.Find(ThreadId);
111 Если (!FindIt)
113   Возвращает TEXT("")
115 Возвращает (*FindIt)->Name
```

