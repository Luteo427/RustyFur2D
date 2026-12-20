# Записи 983001–984000

[По модулям](README.md) · [Предыдущий том](symbols-0983.md) · [Следующий том](symbols-0985.md)

<a id="sym-983001"></a>

## FAllAggregatedTimingEventFilter::FAllAggregatedTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 181 · function

```
FAllAggregatedTimingEventFilter::FAllAggregatedTimingEventFilter()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-983002"></a>

## FAllAggregatedTimingEventFilter::~FAllAggregatedTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 182 · prototype

```
FAllAggregatedTimingEventFilter::~FAllAggregatedTimingEventFilter()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983003"></a>

## FAllAggregatedTimingEventFilter::FilterTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 187 · function

```
bool FAllAggregatedTimingEventFilter::FilterTrack(const FBaseTimingTrack & InTrack) const
```

AST · строки 187–197

```
189 Перебор — for (TSharedPtr<ITimingEventFilter> Filter : Children)
191   Если (!FilterTrack(InTrack))
193     Возвращает false
196 Возвращает true
```

<a id="sym-983004"></a>

## FAllAggregatedTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 199 · function

```
bool FAllAggregatedTimingEventFilter::FilterEvent(const ITimingEvent & InEvent) const
```

AST · строки 199–209

```
201 Перебор — for (TSharedPtr<ITimingEventFilter> Filter : Children)
203   Если (FilterEvent(InEvent))
205     Возвращает false
208 Возвращает true
```

<a id="sym-983005"></a>

## FAllAggregatedTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 211 · function

```
bool FAllAggregatedTimingEventFilter::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

AST · строки 211–221

```
213 Перебор — for (TSharedPtr<ITimingEventFilter> Filter : Children)
215   Если (!FilterEvent(InEventStartTime, InEventEndTime, InEventDepth, InEventName, InEventType, InEventColor))
217     Возвращает false
220 Возвращает true
```

<a id="sym-983006"></a>

## FAnyAggregatedTimingEventFilter::FAnyAggregatedTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 233 · function

```
FAnyAggregatedTimingEventFilter::FAnyAggregatedTimingEventFilter()
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-983007"></a>

## FAnyAggregatedTimingEventFilter::~FAnyAggregatedTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 234 · prototype

```
FAnyAggregatedTimingEventFilter::~FAnyAggregatedTimingEventFilter()
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983008"></a>

## FAnyAggregatedTimingEventFilter::FilterTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 239 · function

```
bool FAnyAggregatedTimingEventFilter::FilterTrack(const FBaseTimingTrack & InTrack) const
```

AST · строки 239–249

```
241 Перебор — for (TSharedPtr<ITimingEventFilter> Filter : Children)
243   Если (FilterTrack(InTrack))
245     Возвращает true
248 Возвращает false
```

<a id="sym-983009"></a>

## FAnyAggregatedTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 251 · function

```
bool FAnyAggregatedTimingEventFilter::FilterEvent(const ITimingEvent & InEvent) const
```

AST · строки 251–261

```
253 Перебор — for (TSharedPtr<ITimingEventFilter> Filter : Children)
255   Если (FilterEvent(InEvent))
257     Возвращает true
260 Возвращает false
```

<a id="sym-983010"></a>

## FAnyAggregatedTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 263 · function

```
bool FAnyAggregatedTimingEventFilter::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

AST · строки 263–273

```
265 Перебор — for (TSharedPtr<ITimingEventFilter> Filter : Children)
267   Если (FilterEvent(InEventStartTime, InEventEndTime, InEventDepth, InEventName, InEventType, InEventColor))
269     Возвращает true
272 Возвращает false
```

<a id="sym-983011"></a>

## FTimingEventFilter::FTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 285 · function

```
FTimingEventFilter::FTimingEventFilter()
```

AST · строки 285–291

```
286 Инициализирует — : bFilterByTrackTypeName(false) , TrackTypeName(NAME_None) , bFilterByTrackInstance(false) , TrackInstance(nullptr) , ChangeNumber(0)
291 Пустое тело функции.
```

<a id="sym-983012"></a>

## FTimingEventFilter::~FTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 293 · prototype

```
FTimingEventFilter::~FTimingEventFilter()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983013"></a>

## FTimingEventFilter::FTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 295 · prototype

```
FTimingEventFilter::FTimingEventFilter(const FTimingEventFilter &)
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983014"></a>

## FTimingEventFilter::operator =

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 296 · prototype

```
FTimingEventFilter & FTimingEventFilter::operator =(const FTimingEventFilter &)
```

Явное объявление · строки 296–296

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-983015"></a>

## FTimingEventFilter::FTimingEventFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 298 · prototype

```
FTimingEventFilter::FTimingEventFilter(FTimingEventFilter &&)
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983016"></a>

## FTimingEventFilter::operator =

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 299 · prototype

```
FTimingEventFilter & FTimingEventFilter::operator =(FTimingEventFilter &&)
```

Явное объявление · строки 299–299

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-983017"></a>

## FTimingEventFilter::FilterTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 304 · prototype

```
UE_API bool FTimingEventFilter::FilterTrack(const FBaseTimingTrack & InTrack) const
```

Реализация для этой записи пока не установлена.

<a id="sym-983018"></a>

## FTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 305 · function

```
bool FTimingEventFilter::FilterEvent(const ITimingEvent & InEvent) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 305–305

```
305 Возвращает true
```

<a id="sym-983019"></a>

## FTimingEventFilter::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 306 · function

```
bool FTimingEventFilter::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 306–306

```
306 Возвращает true
```

<a id="sym-983020"></a>

## FTimingEventFilter::GetChangeNumber

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 307 · function

```
uint32 FTimingEventFilter::GetChangeNumber() const
```

AST · строки 307–307

```
307 Возвращает ChangeNumber
```

<a id="sym-983021"></a>

## FTimingEventFilter::IsFilteringByTrackTypeName

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 311 · function

```
bool FTimingEventFilter::IsFilteringByTrackTypeName() const
```

AST · строки 311–311

```
311 Возвращает bFilterByTrackTypeName
```

<a id="sym-983022"></a>

## FTimingEventFilter::GetTrackTypeName

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 312 · function

```
const FName & FTimingEventFilter::GetTrackTypeName() const
```

Границы Ctags · строки 312–312

```
312 Возвращает TrackTypeName
```

<a id="sym-983023"></a>

## FTimingEventFilter::SetFilterByTrackTypeName

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 313 · function

```
void FTimingEventFilter::SetFilterByTrackTypeName(bool bInFilterByTrackTypeName)
```

AST · строки 313–313

```
313 Если (bFilterByTrackTypeName != bInFilterByTrackTypeName)
313   Записывает в bFilterByTrackTypeName значение bInFilterByTrackTypeName
313   Операция — ChangeNumber++
```

<a id="sym-983024"></a>

## FTimingEventFilter::SetTrackTypeName

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 314 · function

```
void FTimingEventFilter::SetTrackTypeName(const FName InTrackTypeName)
```

AST · строки 314–314

```
314 Если (TrackTypeName != InTrackTypeName)
314   Записывает в TrackTypeName значение InTrackTypeName
314   Операция — ChangeNumber++
```

<a id="sym-983025"></a>

## FTimingEventFilter::IsFilteringByTrackInstance

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 316 · function

```
bool FTimingEventFilter::IsFilteringByTrackInstance() const
```

AST · строки 316–316

```
316 Возвращает bFilterByTrackInstance
```

<a id="sym-983026"></a>

## FTimingEventFilter::GetTrackInstance

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 317 · function

```
TSharedPtr<FBaseTimingTrack> FTimingEventFilter::GetTrackInstance() const
```

AST · строки 317–317

```
317 Возвращает TrackInstance
```

<a id="sym-983027"></a>

## FTimingEventFilter::SetFilterByTrackInstance

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 318 · function

```
void FTimingEventFilter::SetFilterByTrackInstance(bool bInFilterByTrackInstance)
```

AST · строки 318–318

```
318 Если (bFilterByTrackInstance != bInFilterByTrackInstance)
318   Записывает в bFilterByTrackInstance значение bInFilterByTrackInstance
318   Операция — ChangeNumber++
```

<a id="sym-983028"></a>

## FTimingEventFilter::SetTrackInstance

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 319 · function

```
void FTimingEventFilter::SetTrackInstance(TSharedPtr<FBaseTimingTrack> InTrackInstance)
```

AST · строки 319–319

```
319 Если (TrackInstance != InTrackInstance)
319   Записывает в TrackInstance значение InTrackInstance
319   Операция — ChangeNumber++
```

<a id="sym-983029"></a>

## FTimingEventFilterByMinDuration::FTimingEventFilterByMinDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 340 · function

```
FTimingEventFilterByMinDuration::FTimingEventFilterByMinDuration(double InMinDuration)
```

AST · строки 340–340

```
340 Инициализирует — : MinDuration(InMinDuration)
340 Пустое тело функции.
```

<a id="sym-983030"></a>

## FTimingEventFilterByMinDuration::~FTimingEventFilterByMinDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 341 · prototype

```
FTimingEventFilterByMinDuration::~FTimingEventFilterByMinDuration()
```

Явное объявление · строки 341–341

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983031"></a>

## FTimingEventFilterByMinDuration::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 346 · function

```
bool FTimingEventFilterByMinDuration::FilterEvent(const ITimingEvent & InEvent) const
```

AST · строки 346–349

```
348 Возвращает InEvent.GetDuration() >= MinDuration
```

<a id="sym-983032"></a>

## FTimingEventFilterByMinDuration::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 351 · function

```
bool FTimingEventFilterByMinDuration::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

AST · строки 351–354

```
353 Возвращает InEventEndTime - InEventStartTime >= MinDuration
```

<a id="sym-983033"></a>

## FTimingEventFilterByMinDuration::GetMinDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 358 · function

```
double FTimingEventFilterByMinDuration::GetMinDuration() const
```

AST · строки 358–358

```
358 Возвращает MinDuration
```

<a id="sym-983034"></a>

## FTimingEventFilterByMinDuration::SetMinDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 359 · function

```
void FTimingEventFilterByMinDuration::SetMinDuration(double InMinDuration)
```

AST · строки 359–359

```
359 Если (MinDuration != InMinDuration)
359   Записывает в MinDuration значение InMinDuration
359   Операция — ChangeNumber++
```

<a id="sym-983035"></a>

## FTimingEventFilterByMaxDuration::FTimingEventFilterByMaxDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 372 · function

```
FTimingEventFilterByMaxDuration::FTimingEventFilterByMaxDuration(double InMaxDuration)
```

AST · строки 372–372

```
372 Инициализирует — : MaxDuration(InMaxDuration)
372 Пустое тело функции.
```

<a id="sym-983036"></a>

## FTimingEventFilterByMaxDuration::~FTimingEventFilterByMaxDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 373 · prototype

```
FTimingEventFilterByMaxDuration::~FTimingEventFilterByMaxDuration()
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983037"></a>

## FTimingEventFilterByMaxDuration::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 378 · function

```
bool FTimingEventFilterByMaxDuration::FilterEvent(const ITimingEvent & InEvent) const
```

AST · строки 378–381

```
380 Возвращает InEvent.GetDuration() <= MaxDuration
```

<a id="sym-983038"></a>

## FTimingEventFilterByMaxDuration::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 383 · function

```
bool FTimingEventFilterByMaxDuration::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

AST · строки 383–386

```
385 Возвращает InEventEndTime - InEventStartTime <= MaxDuration
```

<a id="sym-983039"></a>

## FTimingEventFilterByMaxDuration::GetMaxDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 390 · function

```
double FTimingEventFilterByMaxDuration::GetMaxDuration() const
```

AST · строки 390–390

```
390 Возвращает MaxDuration
```

<a id="sym-983040"></a>

## FTimingEventFilterByMaxDuration::SetMaxDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 391 · function

```
void FTimingEventFilterByMaxDuration::SetMaxDuration(double InMaxDuration)
```

AST · строки 391–391

```
391 Если (MaxDuration != InMaxDuration)
391   Записывает в MaxDuration значение InMaxDuration
391   Операция — ChangeNumber++
```

<a id="sym-983041"></a>

## FTimingEventFilterByEventType::FTimingEventFilterByEventType

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 404 · function

```
FTimingEventFilterByEventType::FTimingEventFilterByEventType(uint64 InEventType)
```

AST · строки 404–404

```
404 Инициализирует — : EventType(InEventType)
404 Пустое тело функции.
```

<a id="sym-983042"></a>

## FTimingEventFilterByEventType::~FTimingEventFilterByEventType

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 405 · prototype

```
FTimingEventFilterByEventType::~FTimingEventFilterByEventType()
```

Явное объявление · строки 405–405

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983043"></a>

## FTimingEventFilterByEventType::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 410 · function

```
bool FTimingEventFilterByEventType::FilterEvent(const ITimingEvent & InEvent) const
```

AST · строки 410–418

```
412 Если (InEvent.Is<FTimingEvent>())
414   Объявляет — const FTimingEvent& Event = InEvent.As<FTimingEvent>();
415   Возвращает Event.GetType() == EventType
417 Возвращает false
```

<a id="sym-983044"></a>

## FTimingEventFilterByEventType::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 420 · function

```
bool FTimingEventFilterByEventType::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

Результат определяет оператор == для левого операнда InEventType и правого операнда EventType.

AST · строки 420–423

```
422 Возвращает InEventType == EventType
```

<a id="sym-983045"></a>

## FTimingEventFilterByEventType::GetEventType

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 427 · function

```
uint64 FTimingEventFilterByEventType::GetEventType() const
```

AST · строки 427–427

```
427 Возвращает EventType
```

<a id="sym-983046"></a>

## FTimingEventFilterByEventType::SetEventType

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 428 · function

```
void FTimingEventFilterByEventType::SetEventType(uint64 InEventType)
```

AST · строки 428–428

```
428 Если (EventType != InEventType)
428   Записывает в EventType значение InEventType
428   Операция — ChangeNumber++
```

<a id="sym-983047"></a>

## FTimingEventFilterByFrameIndex::FTimingEventFilterByFrameIndex

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 441 · function

```
FTimingEventFilterByFrameIndex::FTimingEventFilterByFrameIndex(uint64 InFrameIndex)
```

AST · строки 441–441

```
441 Инициализирует — : FrameIndex(InFrameIndex)
441 Пустое тело функции.
```

<a id="sym-983048"></a>

## FTimingEventFilterByFrameIndex::~FTimingEventFilterByFrameIndex

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 442 · prototype

```
FTimingEventFilterByFrameIndex::~FTimingEventFilterByFrameIndex()
```

Явное объявление · строки 442–442

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983049"></a>

## FTimingEventFilterByFrameIndex::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 447 · function

```
bool FTimingEventFilterByFrameIndex::FilterEvent(const ITimingEvent & InEvent) const
```

AST · строки 447–455

```
449 Если (InEvent.Is<FTimingEvent>())
451   Объявляет — const FTimingEvent& Event = InEvent.As<FTimingEvent>();
452   Возвращает Event.GetType() == FrameIndex
454 Возвращает false
```

<a id="sym-983050"></a>

## FTimingEventFilterByFrameIndex::FilterEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 457 · function

```
bool FTimingEventFilterByFrameIndex::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InFrameIndex=0,uint32 InEventColor=0) const
```

Результат определяет оператор == для левого операнда InFrameIndex и правого операнда FrameIndex.

AST · строки 457–460

```
459 Возвращает InFrameIndex == FrameIndex
```

<a id="sym-983051"></a>

## FTimingEventFilterByFrameIndex::GetFrameIndex

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 464 · function

```
uint64 FTimingEventFilterByFrameIndex::GetFrameIndex() const
```

AST · строки 464–464

```
464 Возвращает FrameIndex
```

<a id="sym-983052"></a>

## FTimingEventFilterByFrameIndex::SetFrameIndex

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEvent.h, строка 465 · function

```
void FTimingEventFilterByFrameIndex::SetFrameIndex(uint64 InFrameIndex)
```

AST · строки 465–465

```
465 Если (FrameIndex != InFrameIndex)
465   Записывает в FrameIndex значение InFrameIndex
465   Операция — ChangeNumber++
```

<a id="sym-983053"></a>

## ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 27 · prototype

```
ENUM_CLASS_FLAGS(ETimingEventSearchFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-983054"></a>

## FTimingEventSearchHandle::IsValid

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 33 · function

```
bool FTimingEventSearchHandle::IsValid() const
```

AST · строки 33–33

```
33 Возвращает Id != uint64(-1)
```

<a id="sym-983055"></a>

## FTimingEventSearchHandle::Reset

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 34 · function

```
void FTimingEventSearchHandle::Reset()
```

AST · строки 34–34

```
34 Записывает в Id значение uint64(-1)
```

<a id="sym-983056"></a>

## FTimingEventSearchHandle::operator ==

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 35 · function

```
bool FTimingEventSearchHandle::operator ==(const FTimingEventSearchHandle & InOther) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InOther.Id.

AST · строки 35–38

```
37 Возвращает Id == InOther.Id
```

<a id="sym-983057"></a>

## FTimingEventSearchHandle::GenerateHandle

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 40 · function

```
FTimingEventSearchHandle FTimingEventSearchHandle::GenerateHandle()
```

AST · строки 40–47

```
42 Объявляет — static uint64 GlobalId = 0;
44 Объявляет — FTimingEventSearchHandle ReturnValue;
45 Записывает в ReturnValue.Id значение GlobalId++
46 Возвращает ReturnValue
```

<a id="sym-983058"></a>

## FTimingEventSearchParameters::FTimingEventSearchParameters

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 73 · function

```
FTimingEventSearchParameters::FTimingEventSearchParameters(double InStartTime,double InEndTime,ETimingEventSearchFlags Flags,EventFilterPredicate InEventFilter=NoFilter,EventMatchedPredicate InEventMatched=NoMatch)
```

AST · строки 73–80

```
74 Инициализирует — : EventFilter(InEventFilter) , EventMatched(InEventMatched) , SearchHandle(nullptr) , StartTime(InStartTime) , EndTime(InEndTime) , Flags(Flags)
80 Пустое тело функции.
```

<a id="sym-983059"></a>

## FTimingEventSearchParameters::NoFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 84 · function

```
bool FTimingEventSearchParameters::NoFilter(double,double,uint32)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-983060"></a>

## FTimingEventSearchParameters::NoMatch

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 85 · function

```
void FTimingEventSearchParameters::NoMatch(double,double,uint32)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-983061"></a>

## TTimingEventSearchCache::TTimingEventSearchCache

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 117 · function

```
TTimingEventSearchCache::TTimingEventSearchCache()
```

AST · строки 117–119

```
118 Инициализирует — : WriteIndex(0)
119 Пустое тело функции.
```

<a id="sym-983062"></a>

## TTimingEventSearchCache::Write

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 123 · function

```
FTimingEventSearchHandle TTimingEventSearchCache::Write(double InStartTime,double InEndTime,uint32 InDepth,const PayloadType & InPayload)
```

AST · строки 123–136

```
125 Объявляет — TPair<FTimingEventSearchHandle, FResultData>& WritePair = CachedValues[WriteIndex];
127 Записывает в WritePair.Key значение FTimingEventSearchHandle::GenerateHandle()
128 Записывает в WritePair.Value.Payload значение InPayload
129 Записывает в WritePair.Value.StartTime значение InStartTime
130 Записывает в WritePair.Value.EndTime значение InEndTime
131 Записывает в WritePair.Value.Depth значение InDepth
133 Записывает в WriteIndex значение (WriteIndex + 1) % Size
135 Возвращает WritePair.Key
```

<a id="sym-983063"></a>

## TTimingEventSearchCache::Read

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 140 · function

```
bool TTimingEventSearchCache::Read(const FTimingEventSearchHandle & InHandle,double & OutStartTime,double & OutEndTime,uint32 & OutDepth,PayloadType & OutPayload)
```

AST · строки 140–164

```
142 Операция — static_assert(Size > 1, "TTimingEventSearchCache only works with caches that have multiple values");
144 Если (InHandle.IsValid())
147   Цикл — for (int32 ReadIndex = (WriteIndex + (Size - 1)) % Size, ReadCount = 0; ReadCount < Size; ReadCount++, ReadIndex = (ReadIndex + 1) % Size)
149     Вызывает check(ReadIndex >= 0 && ReadIndex < Size)
151     Объявляет — const TPair<FTimingEventSearchHandle, FResultData>& CachedPair = CachedValues[ReadIndex];
152     Если (InHandle == CachedPair.Key)
154       Записывает в OutStartTime значение CachedPair.Value.StartTime
155       Записывает в OutEndTime значение CachedPair.Value.EndTime
156       Записывает в OutDepth значение CachedPair.Value.Depth
157       Записывает в OutPayload значение CachedPair.Value.Payload
158       Возвращает true
163 Возвращает false
```

<a id="sym-983064"></a>

## TTimingEventSearchCache::Reset

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 167 · function

```
void TTimingEventSearchCache::Reset()
```

AST · строки 167–173

```
169 Перебор — for (TPair<FTimingEventSearchHandle, FResultData>& CachedPair : CachedValues)
171   Вызывает CachedPair.Key.Reset()
```

<a id="sym-983065"></a>

## TTimingEventSearch::FContext::FContext

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 240 · function

```
TTimingEventSearch::FContext::FContext(const FTimingEventSearchParameters & InParameters,PayloadFilterPredicate InPayloadFilterPredicate,PayloadMatchedPredicate InPayloadMatchedPredicate)
```

AST · строки 240–250

```
241 Инициализирует — : Parameters(InParameters) , PayloadMatched(InPayloadMatchedPredicate) , PayloadFilter(InPayloadFilterPredicate) , FoundStartTime(-1.0) , FoundEndTime(-1.0) , FoundDepth(0) , bFound(false) , bContinueSearching(true)
249 Пустое тело функции.
```

<a id="sym-983066"></a>

## TTimingEventSearch::FContext::Check

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 253 · function

```
void TTimingEventSearch::FContext::Check(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const PayloadType & InEvent)
```

AST · строки 253–268

```
255 Если (bContinueSearching && Parameters.EventFilter(InEventStartTime, InEventEndTime, InEventDepth) && PayloadFilter(InEventStartTime, InEventEndTime, InEventDepth, InEvent))
257   Вызывает Parameters.EventMatched(InEventStartTime, InEventEndTime, InEventDepth)
258   Вызывает PayloadMatched(InEventStartTime, InEventEndTime, InEventDepth, InEvent)
260   Записывает в FoundPayload значение InEvent
261   Записывает в FoundDepth значение InEventDepth
262   Записывает в FoundStartTime значение InEventStartTime
263   Записывает в FoundEndTime значение InEventEndTime
265   Записывает в bFound значение true
266   Записывает в bContinueSearching значение (Parameters.Flags & ETimingEventSearchFlags::StopAtFirstMatch) == ETimingEventSearchFlags::None
```

<a id="sym-983067"></a>

## TTimingEventSearch::FContext::GetParameters

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 271 · function

```
const FTimingEventSearchParameters & TTimingEventSearch::FContext::GetParameters() const
```

Границы Ctags · строки 271–271

```
271 Возвращает Parameters
```

<a id="sym-983068"></a>

## TTimingEventSearch::FContext::GetPayloadFound

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 274 · function

```
const PayloadType & TTimingEventSearch::FContext::GetPayloadFound() const
```

Границы Ctags · строки 274–274

```
274 Возвращает FoundPayload
```

<a id="sym-983069"></a>

## TTimingEventSearch::FContext::GetStartTimeFound

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 275 · function

```
double TTimingEventSearch::FContext::GetStartTimeFound() const
```

AST · строки 275–275

```
275 Возвращает FoundStartTime
```

<a id="sym-983070"></a>

## TTimingEventSearch::FContext::GetEndTimeFound

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 276 · function

```
double TTimingEventSearch::FContext::GetEndTimeFound() const
```

AST · строки 276–276

```
276 Возвращает FoundEndTime
```

<a id="sym-983071"></a>

## TTimingEventSearch::FContext::GetDepthFound

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 277 · function

```
uint32 TTimingEventSearch::FContext::GetDepthFound() const
```

AST · строки 277–277

```
277 Возвращает FoundDepth
```

<a id="sym-983072"></a>

## TTimingEventSearch::FContext::IsMatchFound

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 278 · function

```
bool TTimingEventSearch::FContext::IsMatchFound() const
```

AST · строки 278–278

```
278 Возвращает bFound
```

<a id="sym-983073"></a>

## TTimingEventSearch::FContext::ShouldContinueSearching

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 279 · function

```
bool TTimingEventSearch::FContext::ShouldContinueSearching() const
```

AST · строки 279–279

```
279 Возвращает bContinueSearching
```

<a id="sym-983074"></a>

## TTimingEventSearch::FContext::AbortSearch

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 282 · function

```
void TTimingEventSearch::FContext::AbortSearch()
```

Выполняет присваивание bContinueSearching из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–282

```
282 Записывает в bContinueSearching значение false
```

<a id="sym-983075"></a>

## TTimingEventSearch::NoFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 315 · function

```
bool TTimingEventSearch::NoFilter(double,double,uint32,const PayloadType &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 315–315

```
315 Возвращает true
```

<a id="sym-983076"></a>

## TTimingEventSearch::NoMatch

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 316 · function

```
void TTimingEventSearch::NoMatch(double,double,uint32,const PayloadType &)
```

AST · строки 316–316

```
316 Пустое тело функции.
```

<a id="sym-983077"></a>

## TTimingEventSearch::Search

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 319 · function

```
bool TTimingEventSearch::Search(const FTimingEventSearchParameters & InParameters,SearchPredicate InSearchPredicate,FoundPredicate InFoundPredicate)
```

Возвращает результат Search с аргументами InParameters, InSearchPredicate, NoFilter, InFoundPredicate, NoMatch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает Search(InParameters, InSearchPredicate, NoFilter, InFoundPredicate, NoMatch)
```

<a id="sym-983078"></a>

## TTimingEventSearch::Search

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 325 · function

```
bool TTimingEventSearch::Search(const FTimingEventSearchParameters & InParameters,SearchPredicate InSearchPredicate,FoundPredicate InFoundPredicate,TTimingEventSearchCache<PayloadType> & InCache)
```

Возвращает результат Search с аргументами InParameters, InSearchPredicate, NoFilter, InFoundPredicate, NoMatch, &InCache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает Search(InParameters, InSearchPredicate, NoFilter, InFoundPredicate, NoMatch, &InCache)
```

<a id="sym-983079"></a>

## TTimingEventSearch::Search

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventSearch.h, строка 331 · function

```
bool TTimingEventSearch::Search(const FTimingEventSearchParameters & InParameters,SearchPredicate InSearchPredicate,PayloadFilterPredicate InFilterPredicate,FoundPredicate InFoundPredicate,PayloadMatchedPredicate InPayloadMatchedPredicate,TTimingEventSearchCache<PayloadType> * InCache=nullptr)
```

AST · строки 331–363

```
333 Если (InCache != nullptr && InParameters.SearchHandle != nullptr)
335   Объявляет — double StartTime;
336   Объявляет — double EndTime;
337   Объявляет — uint32 Depth;
338   Объявляет — PayloadType Payload;
339   Если (InCache->Read(*InParameters.SearchHandle, StartTime, EndTime, Depth, Payload))
341     Вызывает InParameters.EventMatched(StartTime, EndTime, Depth)
342     Вызывает InPayloadMatchedPredicate(StartTime, EndTime, Depth, Payload)
343     Вызывает InFoundPredicate(StartTime, EndTime, Depth, Payload)
344     Возвращает true
348 Объявляет — FContext Context(InParameters, InFilterPredicate, InPayloadMatchedPredicate);
350 Вызывает InSearchPredicate(Context)
352 Если (Context.IsMatchFound())
354   Вызывает InFoundPredicate(Context.GetStartTimeFound(), Context.GetEndTimeFound(), Context.GetDepthFound(), Context.GetPayloadFound())
356   Если (InCache != nullptr && InParameters.SearchHandle != nullptr)
358     Записывает в *InParameters.SearchHandle значение InCache->Write(Context.GetStartTimeFound(), Context.GetEndTimeFound(), Context.GetDepthFound(), Context.GetPayloadFound())
362 Возвращает Context.IsMatchFound()
```

<a id="sym-983080"></a>

## ITimingEventsTrackDrawStateBuilder::~ITimingEventsTrackDrawStateBuilder

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 25 · prototype

```
ITimingEventsTrackDrawStateBuilder::~ITimingEventsTrackDrawStateBuilder()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983081"></a>

## ITimingEventsTrackDrawStateBuilder::AddEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 27 · prototype

```
void ITimingEventsTrackDrawStateBuilder::AddEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983082"></a>

## ITimingEventsTrackDrawStateBuilder::AddEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 28 · prototype

```
void ITimingEventsTrackDrawStateBuilder::AddEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,uint32 InEventColor,GetEventNameCallback InGetEventNameCallback)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983083"></a>

## FTimingEventsTrack::FTimingEventsTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 38 · prototype

```
UE_API FTimingEventsTrack::FTimingEventsTrack()
```

[Разбор связанной реализации](symbols-0982.md#sym-981206)

<a id="sym-983084"></a>

## FTimingEventsTrack::FTimingEventsTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 39 · prototype

```
UE_API FTimingEventsTrack::FTimingEventsTrack(const FString & InTrackName)
```

[Разбор связанной реализации](symbols-0982.md#sym-981207)

<a id="sym-983085"></a>

## FTimingEventsTrack::~FTimingEventsTrack

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 40 · prototype

```
UE_API FTimingEventsTrack::~FTimingEventsTrack()
```

[Разбор связанной реализации](symbols-0982.md#sym-981208)

<a id="sym-983086"></a>

## FTimingEventsTrack::Reset

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 45 · prototype

```
UE_API void FTimingEventsTrack::Reset()
```

[Разбор связанной реализации](symbols-0982.md#sym-981209)

<a id="sym-983087"></a>

## FTimingEventsTrack::PreUpdate

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 47 · prototype

```
UE_API void FTimingEventsTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0982.md#sym-981210)

<a id="sym-983088"></a>

## FTimingEventsTrack::PostUpdate

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 48 · prototype

```
UE_API void FTimingEventsTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0982.md#sym-981212)

<a id="sym-983089"></a>

## FTimingEventsTrack::Draw

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 50 · prototype

```
UE_API void FTimingEventsTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981213)

<a id="sym-983090"></a>

## FTimingEventsTrack::PostDraw

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 51 · prototype

```
UE_API void FTimingEventsTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981214)

<a id="sym-983091"></a>

## FTimingEventsTrack::DrawEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 52 · prototype

```
UE_API void FTimingEventsTrack::DrawEvent(const ITimingTrackDrawContext & Context,const ITimingEvent & InTimingEvent,EDrawEventMode InDrawMode) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981220)

<a id="sym-983092"></a>

## FTimingEventsTrack::GetEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 54 · prototype

```
UE_API const TSharedPtr<const ITimingEvent> FTimingEventsTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981221)

<a id="sym-983093"></a>

## FTimingEventsTrack::GetFilterByEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 56 · prototype

```
UE_API TSharedPtr<ITimingEventFilter> FTimingEventsTrack::GetFilterByEvent(const TSharedPtr<const ITimingEvent> InTimingEvent) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981224)

<a id="sym-983094"></a>

## FTimingEventsTrack::BuildDrawState

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 60 · prototype

```
void FTimingEventsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983095"></a>

## FTimingEventsTrack::BuildFilteredDrawState

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 61 · function

```
void FTimingEventsTrack::BuildFilteredDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-983096"></a>

## FTimingEventsTrack::GetNumLanes

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 64 · function

```
int32 FTimingEventsTrack::GetNumLanes() const
```

AST · строки 64–64

```
64 Возвращает NumLanes
```

<a id="sym-983097"></a>

## FTimingEventsTrack::SetNumLanes

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 65 · function

```
void FTimingEventsTrack::SetNumLanes(int32 InNumLanes)
```

Выполняет присваивание NumLanes из InNumLanes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в NumLanes значение InNumLanes
```

<a id="sym-983098"></a>

## FTimingEventsTrack::GetDrawState

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 67 · function

```
const struct FTimingEventsTrackDrawState & FTimingEventsTrack::GetDrawState() const
```

Границы Ctags · строки 67–67

```
67 Возвращает *DrawState
```

<a id="sym-983099"></a>

## FTimingEventsTrack::GetFilteredDrawState

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 68 · function

```
const struct FTimingEventsTrackDrawState & FTimingEventsTrack::GetFilteredDrawState() const
```

Границы Ctags · строки 68–68

```
68 Возвращает *FilteredDrawState
```

<a id="sym-983100"></a>

## FTimingEventsTrack::GetFilteredDrawStateOpacity

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 70 · function

```
float FTimingEventsTrack::GetFilteredDrawStateOpacity() const
```

AST · строки 70–70

```
70 Возвращает FilteredDrawStateInfo.Opacity
```

<a id="sym-983101"></a>

## FTimingEventsTrack::UpdateFilteredDrawStateOpacity

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 71 · function

```
bool FTimingEventsTrack::UpdateFilteredDrawStateOpacity() const
```

AST · строки 71–82

```
73 Если (FilteredDrawStateInfo.Opacity == 1.0f)
75   Возвращает true
77 Иначе
79   Записывает в FilteredDrawStateInfo.Opacity значение FMath::Min(1.0f, FilteredDrawStateInfo.Opacity + 0.05f)
80   Возвращает false
```

<a id="sym-983102"></a>

## FTimingEventsTrack::UpdateTrackHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 84 · prototype

```
UE_API void FTimingEventsTrack::UpdateTrackHeight(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0982.md#sym-981211)

<a id="sym-983103"></a>

## FTimingEventsTrack::DrawEvents

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 86 · prototype

```
UE_API void FTimingEventsTrack::DrawEvents(const ITimingTrackDrawContext & Context,const float OffsetY=1.0f) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981215)

<a id="sym-983104"></a>

## FTimingEventsTrack::DrawHeader

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 87 · prototype

```
UE_API void FTimingEventsTrack::DrawHeader(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981219)

<a id="sym-983105"></a>

## FTimingEventsTrack::DrawMarkers

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 89 · prototype

```
UE_API void FTimingEventsTrack::DrawMarkers(const ITimingTrackDrawContext & Context,float LineY,float LineH) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981216)

<a id="sym-983106"></a>

## FTimingEventsTrack::DrawSelectedEventInfo

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 91 · prototype

```
UE_API void FTimingEventsTrack::DrawSelectedEventInfo(const FString & InText,const FTimingTrackViewport & Viewport,const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * WhiteBrush,const FSlateFontInfo & Font) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981225)

<a id="sym-983107"></a>

## FTimingEventsTrack::DrawSelectedEventInfoEx

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 92 · prototype

```
UE_API void FTimingEventsTrack::DrawSelectedEventInfoEx(const FString & InText,const FString & InLeftText,const FString & InTopText,const FTimingTrackViewport & Viewport,const UE::Insights::FDrawContext & DrawContext,const FSlateBrush * WhiteBrush,const FSlateFontInfo & Font) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981226)

<a id="sym-983108"></a>

## FTimingEventsTrack::GetHeaderBackgroundLayerId

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 94 · prototype

```
UE_API int32 FTimingEventsTrack::GetHeaderBackgroundLayerId(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981217)

<a id="sym-983109"></a>

## FTimingEventsTrack::GetHeaderTextLayerId

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 95 · prototype

```
UE_API int32 FTimingEventsTrack::GetHeaderTextLayerId(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981218)

<a id="sym-983110"></a>

## FTimingEventsTrack::GetEvent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 97 · prototype

```
UE_API const TSharedPtr<const ITimingEvent> FTimingEventsTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981222)

<a id="sym-983111"></a>

## FTimingEventsTrack::HasCustomFilter

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 99 · function

```
bool FTimingEventsTrack::HasCustomFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-983112"></a>

## FTimingEventsTrack::GetMaxDepth

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingEventsTrack.h, строка 102 · function

```
int32 FTimingEventsTrack::GetMaxDepth() const
```

AST · строки 102–102

```
102 Возвращает -1
```

<a id="sym-983113"></a>

## ENUM_CLASS_FLAGS

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 59 · prototype

```
ENUM_CLASS_FLAGS(ETimingTrackViewportDirtyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-983114"></a>

## FTimingTrackViewport::FTimingTrackViewport

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 66 · function

```
FTimingTrackViewport::FTimingTrackViewport()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает Reset()
```

<a id="sym-983115"></a>

## FTimingTrackViewport::Reset

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 71 · function

```
void FTimingTrackViewport::Reset()
```

AST · строки 71–94

```
73 Записывает в Width значение 0.0f
74 Записывает в Height значение 0.0f
76 Записывает в MinValidTime значение 0.0
77 Записывает в MaxValidTime значение 0.0
79 Записывает в StartTime значение 0.0
80 Записывает в EndTime значение 0.0
82 Записывает в MinScaleX значение (5 * 20) / 3600.0
83 Записывает в MaxScaleX значение 1.0E10
84 Записывает в ScaleX значение (5 * 20) / 5.0
86 Записывает в PosY значение 0.0f
87 Записывает в TopOffset значение 0.0f
88 Записывает в BottomOffset значение 0.0f
89 Записывает в ScrollHeight значение 1.0f
90 Записывает в ScrollPosY значение 0.0f
91 Вызывает Layout.ForceNormalMode()
93 Записывает в DirtyFlags значение ETimingTrackViewportDirtyFlags::All
```

<a id="sym-983116"></a>

## FTimingTrackViewport::GetWidth

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 97 · function

```
float FTimingTrackViewport::GetWidth() const
```

AST · строки 97–97

```
97 Возвращает Width
```

<a id="sym-983117"></a>

## FTimingTrackViewport::GetHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 100 · function

```
float FTimingTrackViewport::GetHeight() const
```

AST · строки 100–100

```
100 Возвращает Height
```

<a id="sym-983118"></a>

## FTimingTrackViewport::UpdateSize

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 102 · prototype

```
UE_API bool FTimingTrackViewport::UpdateSize(const float InWidth,const float InHeight)
```

[Разбор связанной реализации](symbols-0982.md#sym-981227)

<a id="sym-983119"></a>

## FTimingTrackViewport::GetMinValidTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 105 · function

```
double FTimingTrackViewport::GetMinValidTime() const
```

AST · строки 105–105

```
105 Возвращает MinValidTime
```

<a id="sym-983120"></a>

## FTimingTrackViewport::GetMaxValidTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 107 · function

```
double FTimingTrackViewport::GetMaxValidTime() const
```

AST · строки 107–107

```
107 Возвращает MaxValidTime
```

<a id="sym-983121"></a>

## FTimingTrackViewport::SetMaxValidTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 108 · function

```
void FTimingTrackViewport::SetMaxValidTime(const double InMaxValidTime)
```

Выполняет присваивание MaxValidTime из InMaxValidTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в MaxValidTime значение InMaxValidTime
```

<a id="sym-983122"></a>

## FTimingTrackViewport::GetStartTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 113 · function

```
double FTimingTrackViewport::GetStartTime() const
```

AST · строки 113–113

```
113 Возвращает StartTime
```

<a id="sym-983123"></a>

## FTimingTrackViewport::GetEndTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 118 · function

```
double FTimingTrackViewport::GetEndTime() const
```

AST · строки 118–118

```
118 Возвращает EndTime
```

<a id="sym-983124"></a>

## FTimingTrackViewport::GetDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 119 · function

```
double FTimingTrackViewport::GetDuration() const
```

AST · строки 119–119

```
119 Возвращает EndTime - StartTime
```

<a id="sym-983125"></a>

## FTimingTrackViewport::GetMinScaleX

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 121 · function

```
double FTimingTrackViewport::GetMinScaleX() const
```

AST · строки 121–121

```
121 Возвращает MinScaleX
```

<a id="sym-983126"></a>

## FTimingTrackViewport::GetMaxScaleX

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 122 · function

```
double FTimingTrackViewport::GetMaxScaleX() const
```

AST · строки 122–122

```
122 Возвращает MaxScaleX
```

<a id="sym-983127"></a>

## FTimingTrackViewport::GetScaleX

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 125 · function

```
double FTimingTrackViewport::GetScaleX() const
```

AST · строки 125–125

```
125 Возвращает ScaleX
```

<a id="sym-983128"></a>

## FTimingTrackViewport::TimeToSlateUnits

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 130 · function

```
float FTimingTrackViewport::TimeToSlateUnits(const double Time) const
```

AST · строки 130–133

```
132 Возвращает static_cast<float>((Time - StartTime) * ScaleX)
```

<a id="sym-983129"></a>

## FTimingTrackViewport::TimeToSlateUnitsRounded

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 135 · function

```
float FTimingTrackViewport::TimeToSlateUnitsRounded(const double Time) const
```

AST · строки 135–138

```
137 Возвращает static_cast<float>(FMath::RoundToDouble((Time - StartTime) * ScaleX))
```

<a id="sym-983130"></a>

## FTimingTrackViewport::GetViewportDXForDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 140 · function

```
float FTimingTrackViewport::GetViewportDXForDuration(const double DT) const
```

AST · строки 140–143

```
142 Возвращает static_cast<float>(DT * ScaleX)
```

<a id="sym-983131"></a>

## FTimingTrackViewport::GetDurationForViewportDX

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 145 · function

```
double FTimingTrackViewport::GetDurationForViewportDX(const float DX) const
```

AST · строки 145–148

```
147 Возвращает static_cast<double>(DX) / ScaleX
```

<a id="sym-983132"></a>

## FTimingTrackViewport::SlateUnitsToTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 150 · function

```
double FTimingTrackViewport::SlateUnitsToTime(const float X) const
```

AST · строки 150–153

```
152 Возвращает StartTime + static_cast<double>(X) / ScaleX
```

<a id="sym-983133"></a>

## FTimingTrackViewport::AlignTimeToPixel

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 155 · function

```
double FTimingTrackViewport::AlignTimeToPixel(const double InTime,const double InScaleX) const
```

AST · строки 155–158

```
157 Возвращает FMath::RoundToDouble(InTime * InScaleX) / InScaleX
```

<a id="sym-983134"></a>

## FTimingTrackViewport::AlignTimeToPixel

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 160 · function

```
double FTimingTrackViewport::AlignTimeToPixel(const double Time) const
```

Возвращает результат AlignTimeToPixel с аргументами Time, ScaleX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает AlignTimeToPixel(Time, ScaleX)
```

<a id="sym-983135"></a>

## FTimingTrackViewport::RestrictEndTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 165 · prototype

```
UE_API double FTimingTrackViewport::RestrictEndTime(const double InEndTime) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981234)

<a id="sym-983136"></a>

## FTimingTrackViewport::RestrictDuration

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 166 · prototype

```
UE_API double FTimingTrackViewport::RestrictDuration(const double InStartTime,const double InEndTime) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981235)

<a id="sym-983137"></a>

## FTimingTrackViewport::ScrollAtTime

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 171 · prototype

```
UE_API bool FTimingTrackViewport::ScrollAtTime(const double Time)
```

[Разбор связанной реализации](symbols-0982.md#sym-981228)

<a id="sym-983138"></a>

## FTimingTrackViewport::CenterOnTimeInterval

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 172 · prototype

```
UE_API bool FTimingTrackViewport::CenterOnTimeInterval(const double Time,const double Duration)
```

[Разбор связанной реализации](symbols-0982.md#sym-981229)

<a id="sym-983139"></a>

## FTimingTrackViewport::GetHorizontalScrollLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 174 · prototype

```
UE_API void FTimingTrackViewport::GetHorizontalScrollLimits(double & OutMinT,double & OutMaxT)
```

[Разбор связанной реализации](symbols-0982.md#sym-981236)

<a id="sym-983140"></a>

## FTimingTrackViewport::EnforceHorizontalScrollLimits

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 175 · prototype

```
UE_API bool FTimingTrackViewport::EnforceHorizontalScrollLimits(const double U)
```

[Разбор связанной реализации](symbols-0982.md#sym-981237)

<a id="sym-983141"></a>

## FTimingTrackViewport::ZoomOnTimeInterval

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 180 · prototype

```
UE_API bool FTimingTrackViewport::ZoomOnTimeInterval(const double Time,const double Duration)
```

[Разбор связанной реализации](symbols-0982.md#sym-981230)

<a id="sym-983142"></a>

## FTimingTrackViewport::RelativeZoomWithFixedX

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 181 · prototype

```
UE_API bool FTimingTrackViewport::RelativeZoomWithFixedX(const float Delta,const float X)
```

[Разбор связанной реализации](symbols-0982.md#sym-981231)

<a id="sym-983143"></a>

## FTimingTrackViewport::ZoomWithFixedX

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 182 · prototype

```
UE_API bool FTimingTrackViewport::ZoomWithFixedX(const double NewScaleX,const float X)
```

[Разбор связанной реализации](symbols-0982.md#sym-981232)

<a id="sym-983144"></a>

## FTimingTrackViewport::SetScaleX

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 183 · prototype

```
UE_API bool FTimingTrackViewport::SetScaleX(const double NewScaleX)
```

[Разбор связанной реализации](symbols-0982.md#sym-981233)

<a id="sym-983145"></a>

## FTimingTrackViewport::GetPosY

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 189 · function

```
float FTimingTrackViewport::GetPosY() const
```

AST · строки 189–189

```
189 Возвращает PosY
```

<a id="sym-983146"></a>

## FTimingTrackViewport::SetPosY

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 190 · function

```
void FTimingTrackViewport::SetPosY(float InPosY)
```

Выполняет присваивание PosY из InPosY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в PosY значение InPosY
```

<a id="sym-983147"></a>

## FTimingTrackViewport::GetTopOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 193 · function

```
float FTimingTrackViewport::GetTopOffset() const
```

AST · строки 193–193

```
193 Возвращает TopOffset
```

<a id="sym-983148"></a>

## FTimingTrackViewport::SetTopOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 194 · function

```
void FTimingTrackViewport::SetTopOffset(float InTopOffset)
```

Выполняет присваивание TopOffset из InTopOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–194

```
194 Записывает в TopOffset значение InTopOffset
```

<a id="sym-983149"></a>

## FTimingTrackViewport::GetBottomOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 197 · function

```
float FTimingTrackViewport::GetBottomOffset() const
```

AST · строки 197–197

```
197 Возвращает BottomOffset
```

<a id="sym-983150"></a>

## FTimingTrackViewport::SetBottomOffset

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 198 · function

```
void FTimingTrackViewport::SetBottomOffset(float InBottomOffset)
```

Выполняет присваивание BottomOffset из InBottomOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–198

```
198 Записывает в BottomOffset значение InBottomOffset
```

<a id="sym-983151"></a>

## FTimingTrackViewport::GetScrollableAreaHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 200 · function

```
float FTimingTrackViewport::GetScrollableAreaHeight() const
```

AST · строки 200–200

```
200 Возвращает Height - TopOffset - BottomOffset
```

<a id="sym-983152"></a>

## FTimingTrackViewport::GetScrollHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 203 · function

```
float FTimingTrackViewport::GetScrollHeight() const
```

AST · строки 203–203

```
203 Возвращает ScrollHeight
```

<a id="sym-983153"></a>

## FTimingTrackViewport::SetScrollHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 204 · function

```
void FTimingTrackViewport::SetScrollHeight(const float InScrollHeight)
```

Выполняет присваивание ScrollHeight из InScrollHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–204

```
204 Записывает в ScrollHeight значение InScrollHeight
```

<a id="sym-983154"></a>

## FTimingTrackViewport::GetScrollPosY

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 207 · function

```
float FTimingTrackViewport::GetScrollPosY() const
```

AST · строки 207–207

```
207 Возвращает ScrollPosY
```

<a id="sym-983155"></a>

## FTimingTrackViewport::SetScrollPosY

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 208 · function

```
void FTimingTrackViewport::SetScrollPosY(const float InScrollPosY)
```

Выполняет присваивание ScrollPosY из InScrollPosY. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–208

```
208 Записывает в ScrollPosY значение InScrollPosY
```

<a id="sym-983156"></a>

## FTimingTrackViewport::GetViewportY

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 210 · function

```
float FTimingTrackViewport::GetViewportY(const float Y) const
```

AST · строки 210–210

```
210 Возвращает PosY + TopOffset + Y - ScrollPosY
```

<a id="sym-983157"></a>

## FTimingTrackViewport::GetLayout

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 212 · function

```
const FTimingViewLayout & FTimingTrackViewport::GetLayout() const
```

Границы Ctags · строки 212–212

```
212 Возвращает Layout
```

<a id="sym-983158"></a>

## FTimingTrackViewport::UpdateLayout

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 213 · prototype

```
UE_API void FTimingTrackViewport::UpdateLayout()
```

[Разбор связанной реализации](symbols-0982.md#sym-981238)

<a id="sym-983159"></a>

## FTimingTrackViewport::IsLayoutCompactModeEnabled

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 215 · function

```
bool FTimingTrackViewport::IsLayoutCompactModeEnabled() const
```

AST · строки 215–215

```
215 Возвращает Layout.bIsCompactMode
```

<a id="sym-983160"></a>

## FTimingTrackViewport::SwitchLayoutCompactMode

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 217 · function

```
void FTimingTrackViewport::SwitchLayoutCompactMode()
```

AST · строки 217–221

```
219 Записывает в Layout.bIsCompactMode значение !Layout.bIsCompactMode
220 Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::VLayoutChanged)
```

<a id="sym-983161"></a>

## FTimingTrackViewport::ToggleLayoutMinTrackHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 223 · function

```
void FTimingTrackViewport::ToggleLayoutMinTrackHeight()
```

AST · строки 223–236

```
225 Если (Layout.TargetMinTimelineH == 0.0f)
227   Записывает в Layout.TargetMinTimelineH значение FTimingViewLayout::RealMinTimelineH
229 Иначе
231   Записывает в Layout.TargetMinTimelineH значение 0.0f
234 Записывает в Layout.MinTimelineH значение Layout.TargetMinTimelineH
235 Вызывает AddDirtyFlags(ETimingTrackViewportDirtyFlags::VLayoutChanged)
```

<a id="sym-983162"></a>

## FTimingTrackViewport::OnUserScrolled

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 240 · prototype

```
UE_API bool FTimingTrackViewport::OnUserScrolled(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

[Разбор связанной реализации](symbols-0982.md#sym-981239)

<a id="sym-983163"></a>

## FTimingTrackViewport::UpdateScrollBar

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 241 · prototype

```
UE_API void FTimingTrackViewport::UpdateScrollBar(TSharedPtr<SScrollBar> ScrollBar) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981240)

<a id="sym-983164"></a>

## FTimingTrackViewport::OnUserScrolledY

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 243 · prototype

```
UE_API bool FTimingTrackViewport::OnUserScrolledY(TSharedPtr<SScrollBar> ScrollBar,float ScrollOffset)
```

[Разбор связанной реализации](symbols-0982.md#sym-981241)

<a id="sym-983165"></a>

## FTimingTrackViewport::UpdateScrollBarY

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 244 · prototype

```
UE_API void FTimingTrackViewport::UpdateScrollBarY(TSharedPtr<SScrollBar> ScrollBar) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981242)

<a id="sym-983166"></a>

## FTimingTrackViewport::GetDirtyFlags

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 248 · function

```
ETimingTrackViewportDirtyFlags FTimingTrackViewport::GetDirtyFlags() const
```

AST · строки 248–248

```
248 Возвращает DirtyFlags
```

<a id="sym-983167"></a>

## FTimingTrackViewport::IsDirty

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 249 · function

```
bool FTimingTrackViewport::IsDirty() const
```

Результат определяет оператор != для левого операнда DirtyFlags и правого операнда ETimingTrackViewportDirtyFlags::None.

AST · строки 249–249

```
249 Возвращает DirtyFlags != ETimingTrackViewportDirtyFlags::None
```

<a id="sym-983168"></a>

## FTimingTrackViewport::IsDirty

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 250 · function

```
bool FTimingTrackViewport::IsDirty(ETimingTrackViewportDirtyFlags InDirtyFlags) const
```

Возвращает результат EnumHasAnyFlags с аргументами DirtyFlags, InDirtyFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает EnumHasAnyFlags(DirtyFlags, InDirtyFlags)
```

<a id="sym-983169"></a>

## FTimingTrackViewport::IsHorizontalViewportDirty

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 251 · function

```
bool FTimingTrackViewport::IsHorizontalViewportDirty() const
```

Возвращает результат EnumHasAnyFlags с аргументами DirtyFlags, ETimingTrackViewportDirtyFlags::AllHorizontal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает EnumHasAnyFlags(DirtyFlags, ETimingTrackViewportDirtyFlags::AllHorizontal)
```

<a id="sym-983170"></a>

## FTimingTrackViewport::IsVerticalViewportDirty

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 252 · function

```
bool FTimingTrackViewport::IsVerticalViewportDirty() const
```

Возвращает результат EnumHasAnyFlags с аргументами DirtyFlags, ETimingTrackViewportDirtyFlags::AllVertical. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает EnumHasAnyFlags(DirtyFlags, ETimingTrackViewportDirtyFlags::AllVertical)
```

<a id="sym-983171"></a>

## FTimingTrackViewport::AddDirtyFlags

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 253 · function

```
void FTimingTrackViewport::AddDirtyFlags(ETimingTrackViewportDirtyFlags InFlags)
```

AST · строки 253–253

```
253 Обновляет DirtyFlags операцией |= с InFlags
```

<a id="sym-983172"></a>

## FTimingTrackViewport::ResetDirtyFlags

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingTrackViewport.h, строка 254 · function

```
void FTimingTrackViewport::ResetDirtyFlags()
```

Выполняет присваивание DirtyFlags из ETimingTrackViewportDirtyFlags::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–254

```
254 Записывает в DirtyFlags значение ETimingTrackViewportDirtyFlags::None
```

<a id="sym-983173"></a>

## FTimingViewLayout::GetLaneY

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingViewLayout.h, строка 41 · function

```
float FTimingViewLayout::GetLaneY(int32 Depth) const
```

AST · строки 41–45

```
44 Возвращает 1.0f + TimelineDY + (EventDY + EventH) * (float)Depth
```

<a id="sym-983174"></a>

## FTimingViewLayout::GetChildLaneY

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingViewLayout.h, строка 49 · function

```
float FTimingViewLayout::GetChildLaneY(int32 Depth) const
```

AST · строки 49–52

```
51 Возвращает (EventDY + EventH) * (float)Depth
```

<a id="sym-983175"></a>

## FTimingViewLayout::ComputeTrackHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingViewLayout.h, строка 63 · function

```
float FTimingViewLayout::ComputeTrackHeight(int32 NumLanes) const
```

AST · строки 63–81

```
65 Если (NumLanes <= 0)
67   Возвращает MinTimelineH
69 Иначе
72   Объявляет — float TrackHeight = 1.0f + TimelineDY + (EventH + EventDY) * (float)NumLanes - EventDY + TimelineDY;
74   Если (TrackHeight < FTimingViewLayout::RealMinTimelineH)
76     Возвращает FTimingViewLayout::RealMinTimelineH
79   Возвращает TrackHeight
```

<a id="sym-983176"></a>

## FTimingViewLayout::ComputeChildTrackHeight

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingViewLayout.h, строка 83 · function

```
float FTimingViewLayout::ComputeChildTrackHeight(int32 NumLanes) const
```

AST · строки 83–93

```
85 Если (NumLanes <= 0)
87   Возвращает MinTimelineH
89 Иначе
91   Возвращает (EventH + EventDY) * (float)NumLanes - EventDY
```

<a id="sym-983177"></a>

## FTimingViewLayout::ForceNormalMode

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingViewLayout.h, строка 95 · prototype

```
UE_API void FTimingViewLayout::ForceNormalMode()
```

[Разбор связанной реализации](symbols-0982.md#sym-981329)

<a id="sym-983178"></a>

## FTimingViewLayout::ForceCompactMode

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingViewLayout.h, строка 96 · prototype

```
UE_API void FTimingViewLayout::ForceCompactMode()
```

[Разбор связанной реализации](symbols-0982.md#sym-981330)

<a id="sym-983179"></a>

## FTimingViewLayout::Update

Source/Developer/TraceInsights/Public/Insights/ViewModels/TimingViewLayout.h, строка 97 · prototype

```
UE_API bool FTimingViewLayout::Update()
```

[Разбор связанной реализации](symbols-0982.md#sym-981331)

<a id="sym-983180"></a>

## FTooltipDrawState::FTooltipDrawState

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 58 · prototype

```
UE_API FTooltipDrawState::FTooltipDrawState()
```

[Разбор связанной реализации](symbols-0982.md#sym-981332)

<a id="sym-983181"></a>

## FTooltipDrawState::~FTooltipDrawState

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 59 · prototype

```
UE_API FTooltipDrawState::~FTooltipDrawState()
```

[Разбор связанной реализации](symbols-0982.md#sym-981333)

<a id="sym-983182"></a>

## FTooltipDrawState::Reset

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 61 · prototype

```
UE_API void FTooltipDrawState::Reset()
```

[Разбор связанной реализации](symbols-0982.md#sym-981334)

<a id="sym-983183"></a>

## FTooltipDrawState::ResetContent

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 63 · prototype

```
UE_API void FTooltipDrawState::ResetContent()
```

[Разбор связанной реализации](symbols-0982.md#sym-981335)

<a id="sym-983184"></a>

## FTooltipDrawState::AddTitle

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 64 · prototype

```
UE_API void FTooltipDrawState::AddTitle(FStringView Title)
```

[Разбор связанной реализации](symbols-0982.md#sym-981336)

<a id="sym-983185"></a>

## FTooltipDrawState::AddTitle

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 65 · prototype

```
UE_API void FTooltipDrawState::AddTitle(FStringView Title,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0982.md#sym-981337)

<a id="sym-983186"></a>

## FTooltipDrawState::AddNameValueTextLine

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 66 · prototype

```
UE_API void FTooltipDrawState::AddNameValueTextLine(FStringView Name,FStringView Value)
```

[Разбор связанной реализации](symbols-0982.md#sym-981338)

<a id="sym-983187"></a>

## FTooltipDrawState::AddTextLine

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 67 · prototype

```
UE_API void FTooltipDrawState::AddTextLine(FStringView Text,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0982.md#sym-981339)

<a id="sym-983188"></a>

## FTooltipDrawState::AddTextLine

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 68 · prototype

```
UE_API void FTooltipDrawState::AddTextLine(const float X,const float Y,FStringView Text,const FLinearColor & Color)
```

[Разбор связанной реализации](symbols-0982.md#sym-981340)

<a id="sym-983189"></a>

## FTooltipDrawState::UpdateLayout

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 69 · prototype

```
UE_API void FTooltipDrawState::UpdateLayout()
```

[Разбор связанной реализации](symbols-0982.md#sym-981341)

<a id="sym-983190"></a>

## FTooltipDrawState::GetBackgroundColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 71 · function

```
const FLinearColor & FTooltipDrawState::GetBackgroundColor() const
```

Границы Ctags · строки 71–71

```
71 Возвращает BackgroundColor
```

<a id="sym-983191"></a>

## FTooltipDrawState::SetBackgroundColor

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 72 · function

```
void FTooltipDrawState::SetBackgroundColor(const FLinearColor & InBackgroundColor)
```

Выполняет присваивание BackgroundColor из InBackgroundColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в BackgroundColor значение InBackgroundColor
```

<a id="sym-983192"></a>

## FTooltipDrawState::GetOpacity

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 74 · function

```
float FTooltipDrawState::GetOpacity() const
```

AST · строки 74–74

```
74 Возвращает Opacity
```

<a id="sym-983193"></a>

## FTooltipDrawState::SetOpacity

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 75 · function

```
void FTooltipDrawState::SetOpacity(const float InOpacity)
```

Выполняет присваивание Opacity из InOpacity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в Opacity значение InOpacity
```

<a id="sym-983194"></a>

## FTooltipDrawState::GetDesiredOpacity

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 77 · function

```
float FTooltipDrawState::GetDesiredOpacity() const
```

AST · строки 77–77

```
77 Возвращает DesiredOpacity
```

<a id="sym-983195"></a>

## FTooltipDrawState::SetDesiredOpacity

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 78 · function

```
void FTooltipDrawState::SetDesiredOpacity(const float InDesiredOpacity)
```

Выполняет присваивание DesiredOpacity из InDesiredOpacity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в DesiredOpacity значение InDesiredOpacity
```

<a id="sym-983196"></a>

## FTooltipDrawState::GetSize

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 80 · function

```
const FVector2D & FTooltipDrawState::GetSize() const
```

Границы Ctags · строки 80–80

```
80 Возвращает Size
```

<a id="sym-983197"></a>

## FTooltipDrawState::GetDesiredSize

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 81 · function

```
const FVector2D & FTooltipDrawState::GetDesiredSize() const
```

Границы Ctags · строки 81–81

```
81 Возвращает DesiredSize
```

<a id="sym-983198"></a>

## FTooltipDrawState::Update

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 83 · prototype

```
UE_API void FTooltipDrawState::Update()
```

[Разбор связанной реализации](symbols-0982.md#sym-981342)

<a id="sym-983199"></a>

## FTooltipDrawState::GetPosition

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 85 · function

```
const FVector2D & FTooltipDrawState::GetPosition() const
```

Границы Ctags · строки 85–85

```
85 Возвращает Position
```

<a id="sym-983200"></a>

## FTooltipDrawState::SetPosition

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 86 · prototype

```
UE_API void FTooltipDrawState::SetPosition(const FVector2D & MousePosition,const float MinX,const float MaxX,const float MinY,const float MaxY)
```

[Разбор связанной реализации](symbols-0982.md#sym-981343)

<a id="sym-983201"></a>

## FTooltipDrawState::SetPosition

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 87 · function

```
void FTooltipDrawState::SetPosition(const float PosX,const float PosY)
```

AST · строки 87–87

```
87 Записывает в Position.X значение PosX
87 Записывает в Position.Y значение PosY
```

<a id="sym-983202"></a>

## FTooltipDrawState::Draw

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 89 · prototype

```
UE_API void FTooltipDrawState::Draw(const UE::Insights::FDrawContext & DrawContext) const
```

[Разбор связанной реализации](symbols-0982.md#sym-981344)

<a id="sym-983203"></a>

## FTooltipDrawState::SetFontScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 91 · function

```
void FTooltipDrawState::SetFontScale(float InFontScale)
```

Выполняет присваивание FontScale из InFontScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–91

```
91 Записывает в FontScale значение InFontScale
```

<a id="sym-983204"></a>

## FTooltipDrawState::GetFontScale

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 92 · function

```
float FTooltipDrawState::GetFontScale() const
```

AST · строки 92–92

```
92 Возвращает FontScale
```

<a id="sym-983205"></a>

## FTooltipDrawState::SetImage

Source/Developer/TraceInsights/Public/Insights/ViewModels/TooltipDrawState.h, строка 94 · function

```
void FTooltipDrawState::SetImage(TSharedPtr<FSlateBrush> InImageBrush)
```

Выполняет присваивание ImageBrush из InImageBrush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в ImageBrush значение InImageBrush
```

<a id="sym-983206"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerMemoryView::IObjectProfilerMemoryView

Source/Developer/TraceInsights/Public/Insights/Widgets/IObjectProfilerMemoryView.h, строка 23 · function

```
UE::Insights::ObjectProfiler::IObjectProfilerMemoryView::IObjectProfilerMemoryView()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-983207"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerMemoryView::~IObjectProfilerMemoryView

Source/Developer/TraceInsights/Public/Insights/Widgets/IObjectProfilerMemoryView.h, строка 26 · function

```
UE::Insights::ObjectProfiler::IObjectProfilerMemoryView::~IObjectProfilerMemoryView()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-983208"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerMemoryView::GetWidget

Source/Developer/TraceInsights/Public/Insights/Widgets/IObjectProfilerMemoryView.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::Insights::ObjectProfiler::IObjectProfilerMemoryView::GetWidget()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983209"></a>

## UE::Insights::ObjectProfiler::IObjectProfilerMemoryView::SetAssetInfoProvider

Source/Developer/TraceInsights/Public/Insights/Widgets/IObjectProfilerMemoryView.h, строка 30 · prototype

```
void UE::Insights::ObjectProfiler::IObjectProfilerMemoryView::SetAssetInfoProvider(TSharedPtr<IAssetInfoProvider> InAssetInfoProvider)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983210"></a>

## Insights::SMajorTabWindow::SMajorTabWindow

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 35 · prototype

```
UE_API Insights::SMajorTabWindow::SMajorTabWindow(const FName & InMajorTabId)
```

[Разбор связанной реализации](symbols-0982.md#sym-981564)

Комментарий исходника

```
Default constructor.
```

<a id="sym-983211"></a>

## Insights::SMajorTabWindow::~SMajorTabWindow

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 38 · prototype

```
UE_API Insights::SMajorTabWindow::~SMajorTabWindow()
```

[Разбор связанной реализации](symbols-0982.md#sym-981565)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-983212"></a>

## Insights::SMajorTabWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 40 · function

```
Insights::SMajorTabWindow::SLATE_BEGIN_ARGS(SMajorTabWindow)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-983213"></a>

## Insights::SMajorTabWindow::SLATE_END_ARGS

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 41 · function

```
Insights::SMajorTabWindow::SLATE_END_ARGS() const
```

Границы Ctags · строки 41–43

```
43 Возвращает MajorTabId
```

<a id="sym-983214"></a>

## Insights::SMajorTabWindow::GetTabManager

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 44 · function

```
TSharedPtr<FTabManager> Insights::SMajorTabWindow::GetTabManager() const
```

AST · строки 44–44

```
44 Возвращает TabManager
```

<a id="sym-983215"></a>

## Insights::SMajorTabWindow::GetWorkspaceMenuGroup

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 45 · function

```
TSharedPtr<FWorkspaceItem> Insights::SMajorTabWindow::GetWorkspaceMenuGroup() const
```

AST · строки 45–45

```
45 Возвращает WorkspaceMenuGroup
```

<a id="sym-983216"></a>

## Insights::SMajorTabWindow::GetCommandList

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 46 · function

```
const TSharedPtr<FUICommandList> Insights::SMajorTabWindow::GetCommandList() const
```

AST · строки 46–46

```
46 Возвращает CommandList
```

<a id="sym-983217"></a>

## Insights::SMajorTabWindow::Reset

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 48 · prototype

```
UE_API void Insights::SMajorTabWindow::Reset()
```

[Разбор связанной реализации](symbols-0982.md#sym-981567)

<a id="sym-983218"></a>

## Insights::SMajorTabWindow::Construct

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 51 · prototype

```
UE_API void Insights::SMajorTabWindow::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> & ConstructUnderMajorTab,const TSharedPtr<SWindow> & ConstructUnderWindow)
```

Комментарий исходника

```
Constructs this widget.
```

<a id="sym-983219"></a>

## Insights::SMajorTabWindow::ShowTab

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 53 · prototype

```
UE_API void Insights::SMajorTabWindow::ShowTab(const FName & TabId)
```

[Разбор связанной реализации](symbols-0982.md#sym-981568)

<a id="sym-983220"></a>

## Insights::SMajorTabWindow::HideTab

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 54 · prototype

```
UE_API void Insights::SMajorTabWindow::HideTab(const FName & TabId)
```

[Разбор связанной реализации](symbols-0982.md#sym-981569)

<a id="sym-983221"></a>

## Insights::SMajorTabWindow::ShowHideTab

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 55 · function

```
void Insights::SMajorTabWindow::ShowHideTab(const FName & TabId,bool bShow)
```

AST · строки 55–55

```
55 Операция — bShow ? ShowTab(TabId) : HideTab(TabId)
```

<a id="sym-983222"></a>

## Insights::SMajorTabWindow::CloseAllOpenTabs

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 56 · prototype

```
UE_API void Insights::SMajorTabWindow::CloseAllOpenTabs()
```

[Разбор связанной реализации](symbols-0982.md#sym-981572)

<a id="sym-983223"></a>

## Insights::SMajorTabWindow::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 62 · prototype

```
Insights::SMajorTabWindow::DECLARE_MULTICAST_DELEGATE(FWindowClosedEvent)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FWindowClosedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-983224"></a>

## Insights::SMajorTabWindow::GetWindowClosedEvent

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 63 · function

```
FWindowClosedEvent & Insights::SMajorTabWindow::GetWindowClosedEvent()
```

Границы Ctags · строки 63–63

```
63 Возвращает WindowClosedEvent
```

<a id="sym-983225"></a>

## Insights::SMajorTabWindow::GetAnalyticsEventName

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 69 · prototype

```
UE_API const TCHAR * Insights::SMajorTabWindow::GetAnalyticsEventName() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981566)

<a id="sym-983226"></a>

## Insights::SMajorTabWindow::CreateWorkspaceMenuGroup

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 70 · prototype

```
UE_API TSharedRef<FWorkspaceItem> Insights::SMajorTabWindow::CreateWorkspaceMenuGroup()
```

[Разбор связанной реализации](symbols-0982.md#sym-981573)

<a id="sym-983227"></a>

## Insights::SMajorTabWindow::RegisterTabSpawners

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 71 · prototype

```
UE_API void Insights::SMajorTabWindow::RegisterTabSpawners()
```

[Разбор связанной реализации](symbols-0982.md#sym-981574)

<a id="sym-983228"></a>

## Insights::SMajorTabWindow::CreateDefaultTabLayout

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 72 · prototype

```
UE_API TSharedRef<FTabManager::FLayout> Insights::SMajorTabWindow::CreateDefaultTabLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-983229"></a>

## Insights::SMajorTabWindow::CreateToolbar

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 73 · prototype

```
UE_API TSharedRef<SWidget> Insights::SMajorTabWindow::CreateToolbar(TSharedPtr<FExtender> Extender)
```

Реализация для этой записи пока не установлена.

<a id="sym-983230"></a>

## Insights::SMajorTabWindow::SetCommandList

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 75 · function

```
void Insights::SMajorTabWindow::SetCommandList(const TSharedPtr<FUICommandList> InCommandList)
```

Выполняет присваивание CommandList из InCommandList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в CommandList значение InCommandList
```

<a id="sym-983231"></a>

## Insights::SMajorTabWindow::AddOpenTab

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 77 · prototype

```
UE_API void Insights::SMajorTabWindow::AddOpenTab(const TSharedRef<SDockTab> & DockTab)
```

[Разбор связанной реализации](symbols-0982.md#sym-981570)

<a id="sym-983232"></a>

## Insights::SMajorTabWindow::RemoveOpenTab

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 78 · prototype

```
UE_API void Insights::SMajorTabWindow::RemoveOpenTab(const TSharedRef<SDockTab> & DockTab)
```

[Разбор связанной реализации](symbols-0982.md#sym-981571)

<a id="sym-983233"></a>

## Insights::SMajorTabWindow::FillMenu

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 87 · prototype

```
UE_API void Insights::SMajorTabWindow::FillMenu(FMenuBuilder & MenuBuilder,const TSharedPtr<FTabManager> TabManager)
```

[Разбор связанной реализации](symbols-0982.md#sym-981581)

Комментарий исходника

```
Fill the main menu with menu items.

@param MenuBuilder The multi-box builder that should be filled with content for this pull-down menu.
@param TabManager A Tab Manager from which to populate tab spawner menu items.
```

<a id="sym-983234"></a>

## Insights::SMajorTabWindow::IsValidSession

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 90 · prototype

```
UE_API bool Insights::SMajorTabWindow::IsValidSession() const
```

[Разбор связанной реализации](symbols-0982.md#sym-981582)

Комментарий исходника

```
Returns true if the current analysis session is valid.
```

<a id="sym-983235"></a>

## Insights::SMajorTabWindow::UpdateActiveDuration

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 93 · prototype

```
UE_API EActiveTimerReturnType Insights::SMajorTabWindow::UpdateActiveDuration(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0982.md#sym-981583)

Комментарий исходника

```
Updates the amount of time the window has been active.
```

<a id="sym-983236"></a>

## Insights::SMajorTabWindow::OnMouseEnter

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 101 · prototype

```
UE_API void Insights::SMajorTabWindow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981584)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has entered it. This event is NOT bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
```

<a id="sym-983237"></a>

## Insights::SMajorTabWindow::OnMouseLeave

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 108 · prototype

```
UE_API void Insights::SMajorTabWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981585)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has left it. This event is NOT bubbled.

@param MouseEvent Information about the input event
```

<a id="sym-983238"></a>

## Insights::SMajorTabWindow::OnKeyDown

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 118 · prototype

```
UE_API FReply Insights::SMajorTabWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981586)

Комментарий исходника

```
Called after a key is pressed when this widget has focus

@param MyGeometry The Geometry of the widget receiving the event
@param  InKeyEvent  Key event

@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-983239"></a>

## Insights::SMajorTabWindow::OnDrop

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 128 · prototype

```
UE_API FReply Insights::SMajorTabWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981588)

Комментарий исходника

```
Called when the user is dropping something onto a widget; terminates drag and drop.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-983240"></a>

## Insights::SMajorTabWindow::OnDragOver

Source/Developer/TraceInsights/Public/Insights/Widgets/SMajorTabWindow.h, строка 138 · prototype

```
UE_API FReply Insights::SMajorTabWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0982.md#sym-981587)

Комментарий исходника

```
Called during drag and drop when the the mouse is being dragged over a widget.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-983241"></a>

## UE::Insights::FAvailabilityCheck::Tick

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/AvailabilityCheck.cpp, строка 12 · function

```
bool UE::Insights::FAvailabilityCheck::Tick()
```

AST · строки 12–29

```
14 Если (NextTimestamp != (uint64)-1)
16   Объявляет — const uint64 Time = FPlatformTime::Cycles64();
17   Если (Time > NextTimestamp)
20     Записывает в WaitTime значение FMath::Min(WaitTime + 0.1, 3.0)
21     Объявляет — const uint64 WaitTimeCycles64 = static_cast<uint64>(WaitTime / FPlatformTime::GetSecondsPerCycle64());
22     Записывает в NextTimestamp значение Time + WaitTimeCycles64
24     Возвращает true
28 Возвращает false
```

<a id="sym-983242"></a>

## UE::Insights::FAvailabilityCheck::Disable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/AvailabilityCheck.cpp, строка 33 · function

```
void UE::Insights::FAvailabilityCheck::Disable()
```

AST · строки 33–37

```
35 Записывает в WaitTime значение 0.0
36 Записывает в NextTimestamp значение (uint64)-1
```

<a id="sym-983243"></a>

## UE::Insights::FAvailabilityCheck::Enable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/AvailabilityCheck.cpp, строка 41 · function

```
void UE::Insights::FAvailabilityCheck::Enable(double InWaitTime)
```

AST · строки 41–46

```
43 Записывает в WaitTime значение InWaitTime
44 Объявляет — const uint64 WaitTimeCycles64 = static_cast<uint64>(WaitTime / FPlatformTime::GetSecondsPerCycle64());
45 Записывает в NextTimestamp значение FPlatformTime::Cycles64() + WaitTimeCycles64
```

<a id="sym-983244"></a>

## UE::Insights::FInsightsCoreStyle::Get

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/InsightsCoreStyle.cpp, строка 25 · function

```
const ISlateStyle & UE::Insights::FInsightsCoreStyle::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает *StyleInstance
```

<a id="sym-983245"></a>

## UE::Insights::FInsightsCoreStyle::Initialize

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/InsightsCoreStyle.cpp, строка 32 · function

```
void UE::Insights::FInsightsCoreStyle::Initialize()
```

AST · строки 32–48

```
34 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/Style"))
37 Ветка препроцессора — #if WITH_EDITOR
38   Вызывает check(FStarshipCoreStyle::IsInitialized())
39   Ветка препроцессора — #else
40     Вызывает FSlateApplication::InitializeCoreStyle()
43 Если (!StyleInstance.IsValid())
45   Записывает в StyleInstance значение Create()
46   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-983246"></a>

## UE::Insights::FInsightsCoreStyle::Create

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/InsightsCoreStyle.cpp, строка 52 · function

```
TSharedRef<FInsightsCoreStyle::FStyle> UE::Insights::FInsightsCoreStyle::Create()
```

AST · строки 52–57

```
54 Объявляет — TSharedRef<class FInsightsCoreStyle::FStyle> NewStyle = MakeShareable(new FInsightsCoreStyle::FStyle(FInsightsCoreStyle::GetStyleSetName()));
55 Вызывает NewStyle->Initialize()
56 Возвращает NewStyle
```

<a id="sym-983247"></a>

## UE::Insights::FInsightsCoreStyle::Shutdown

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/InsightsCoreStyle.cpp, строка 61 · function

```
void UE::Insights::FInsightsCoreStyle::Shutdown()
```

AST · строки 61–66

```
63 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
64 Вызывает ensure(StyleInstance.IsUnique())
65 Вызывает StyleInstance.Reset()
```

<a id="sym-983248"></a>

## UE::Insights::FInsightsCoreStyle::GetStyleSetName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/InsightsCoreStyle.cpp, строка 70 · function

```
FName UE::Insights::FInsightsCoreStyle::GetStyleSetName()
```

AST · строки 70–74

```
72 Объявляет — static FName StyleSetName(TEXT("InsightsCoreStyle"));
73 Возвращает StyleSetName
```

<a id="sym-983249"></a>

## UE::Insights::FInsightsCoreStyle::FStyle::FStyle

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/InsightsCoreStyle.cpp, строка 80 · function

```
UE::Insights::FInsightsCoreStyle::FStyle::FStyle(const FName & InStyleSetName)
```

Границы Ctags · строки 80–83

```
82 Пустое тело функции.
```

<a id="sym-983250"></a>

## UE::Insights::FInsightsCoreStyle::FStyle::SyncParentStyles

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/InsightsCoreStyle.cpp, строка 87 · function

```
void UE::Insights::FInsightsCoreStyle::FStyle::SyncParentStyles()
```

Границы Ctags · строки 87–98

```
89 Объявляет — const ISlateStyle* ParentStyle = GetParentStyle();
91 Записывает в NormalText значение ParentStyle->GetWidgetStyle<FTextBlockStyle>("NormalText")
92 Записывает в Button значение ParentStyle->GetWidgetStyle<FButtonStyle>("Button")
94 Записывает в SelectorColor значение ParentStyle->GetSlateColor("SelectorColor")
95 Записывает в SelectionColor значение ParentStyle->GetSlateColor("SelectionColor")
96 Записывает в SelectionColor_Inactive значение ParentStyle->GetSlateColor("SelectionColor_Inactive")
97 Записывает в SelectionColor_Pressed значение ParentStyle->GetSlateColor("SelectionColor_Pressed")
```

<a id="sym-983251"></a>

## UE::Insights::FInsightsCoreStyle::FStyle::Initialize

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/InsightsCoreStyle.cpp, строка 108 · function

```
void UE::Insights::FInsightsCoreStyle::FStyle::Initialize()
```

Границы Ctags · строки 108–350

```
110 Вызывает SetParentStyleName("CoreStyle")
113 Вызывает SyncParentStyles()
115 Вызывает Set("Mono.9", DEFAULT_FONT("Mono", 9))
116 Вызывает Set("Mono.10", DEFAULT_FONT("Mono", 10))
118 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate/Starship/Insights"))
119 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
121 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
122 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
123 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
128 Вызывает Set("DarkGreenBrush", new FSlateColorBrush(FLinearColor(0.0f, 0.25f, 0.0f, 1.0f)))
133 Вызывает Set("SingleBorder", new FSlateBorderBrush(NAME_None, FMargin(1.0f)))
134 Вызывает Set("DoubleBorder", new FSlateBorderBrush(NAME_None, FMargin(2.0f)))
136 Вызывает Set("EventBorder", new FSlateBorderBrush(NAME_None, FMargin(1.0f)))
137 Вызывает Set("HoveredEventBorder", new FSlateBorderBrush(NAME_None, FMargin(2.0f)))
138 Вызывает Set("SelectedEventBorder", new FSlateBorderBrush(NAME_None, FMargin(2.0f)))
143 Вызывает Set("RoundedBackground", new FSlateRoundedBoxBrush(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f), Icon16x16))
145 Вызывает Set("Border.TB", new CORE_BOX_BRUSH("Icons/Profiler/Profiler_Border_TB_16x", FMargin(4.0f / 16.0f)))
146 Вызывает Set("Border.L", new CORE_BOX_BRUSH("Icons/Profiler/Profiler_Border_L_16x", FMargin(4.0f / 16.0f)))
147 Вызывает Set("Border.R", new CORE_BOX_BRUSH("Icons/Profiler/Profiler_Border_R_16x", FMargin(4.0f / 16.0f)))
155 Вызывает Set("Graph.Point", new EDITOR_IMAGE_BRUSH("Old/Graph/ExecutionBubble", Icon16x16))
159 Вызывает Set("Icons.Debug", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/bug", Icon16x16))
160 Вызывает Set("Icons.Debug.ToolBar", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/bug", Icon20x20))
162 Вызывает Set("Icons.FolderExplore", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/ContentBrowser", Icon16x16))
166 Вызывает Set("Icons.ResetToDefault", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_ResetToDefault_32x", Icon16x16))
167 Вызывает Set("Icons.DiffersFromDefault", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/ResetToDefault", Icon16x16))
169 Вызывает Set("Icons.TestAutomation", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/TestAutomation", Icon16x16))
170 Вызывает Set("Icons.Test", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Test", Icon16x16))
172 Вызывает Set("Icons.Rename", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Rename", Icon16x16))
175 Вызывает Set("Icons.Find", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/TraceDataFiltering", Icon16x16))
179 Вызывает Set("Icons.TableTreeView", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon16x16))
180 Вызывает Set("Icons.TableTreeView.ToolBar", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Spreadsheet", Icon20x20))
182 Вызывает Set("Icons.ImportTable", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Import", Icon16x16))
184 Вызывает Set("Icons.Filter.ToolBar", new CORE_IMAGE_BRUSH_SVG("Starship/Common/filter", Icon20x20))
186 Вызывает Set("Icons.FilterAddGroup", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/WorldOutliner", Icon16x16))
187 Вызывает Set("Icons.ClassicFilter", new IMAGE_BRUSH_SVG("Filter", Icon16x16))
188 Вызывает Set("Icons.ClassicFilterConfig", new IMAGE_BRUSH_SVG("FilterConfig", Icon16x16))
190 Вызывает Set("Icons.SortBy", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_SortBy_32x", Icon16x16))
194 Вызывает Set("Icons.ViewColumn", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_ViewColumn_32x", Icon16x16))
195 Вызывает Set("Icons.ResetColumn", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_ResetColumn_32x", Icon16x16))
197 Вызывает Set("Icons.ExpandAll", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_ExpandAll_32x", Icon16x16))
198 Вызывает Set("Icons.CollapseAll", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_CollapseAll_32x", Icon16x16))
199 Вызывает Set("Icons.ExpandSelection", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_ExpandSelection_32x", Icon16x16))
200 Вызывает Set("Icons.CollapseSelection", new CORE_IMAGE_BRUSH("Icons/Profiler/profiler_CollapseSelection_32x", Icon16x16))
204 Вызывает Set("TreeTable.RowBackground", new EDITOR_IMAGE_BRUSH("Old/White", Icon16x16, FLinearColor(1.0f, 1.0f, 1.0f, 0.25f)))
205 Вызывает Set("TreeViewBanner.WarningIcon", new CORE_IMAGE_BRUSH_SVG("Starship/Common/alert-circle", Icon20x20, FStyleColors::Warning))
210 Вызывает Set("Icons.Hint.TreeItem", new IMAGE_BRUSH_SVG("InfoTag_12", Icon12x12))
211 Вызывает Set("Icons.Group.TreeItem", new CORE_IMAGE_BRUSH_SVG("Starship/Common/folder-closed", Icon12x12))
212 Вызывает Set("Icons.Leaf.TreeItem", new CORE_IMAGE_BRUSH_SVG("Starship/Common/bullet-point", Icon12x12))
213 Вызывает Set("Icons.Asset.TreeItem", new CORE_IMAGE_BRUSH_SVG("Starship/Common/box-perspective", Icon12x12))
214 Вызывает Set("Icons.Package.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/ProjectPackage", Icon12x12))
215 Вызывает Set("Icons.Plugin.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Plugins", Icon12x12))
216 Вызывает Set("Icons.Dependencies.TreeItem", new EDITOR_IMAGE_BRUSH_SVG("Starship/Common/Blueprint", Icon12x12))
220 Вызывает Set("TreeTable.TooltipBold", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 8)) .SetColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)) .SetShadowOffset(FVector2D(1.0f, 1.0f)) .SetShadowColorAndOpacity(FLinearColor(0.0f, 0.0f, 0.0f, 0.8f)) )
227 Вызывает Set("TreeTable.Tooltip", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 8)) .SetColorAndOpacity(FLinearColor::White) .SetShadowOffset(FVector2D(1.0f, 1.0f)) .SetShadowColorAndOpacity(FLinearColor(0.0f, 0.0f, 0.0f, 0.8f)) )
234 Вызывает Set("TreeTable.NameText", FTextBlockStyle(NormalText) .SetColorAndOpacity(FLinearColor::White) )
238 Вызывает Set("TreeTable.NormalText", FTextBlockStyle(NormalText) .SetColorAndOpacity(FLinearColor::White) )
247 Объявляет — const FEditableTextBoxStyle& NormalEditableTextBoxStyle = FAppStyle::GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox");
248 Объявляет — const FEditableTextBoxStyle EditableTextBoxStyle = FEditableTextBoxStyle(NormalEditableTextBoxStyle) .SetPadding(FMargin(6.0f, 4.0f, 6.0f, 4.0f));
250 Вызывает Set("NormalEditableTextBox", EditableTextBoxStyle)
252 Объявляет — const FSearchBoxStyle& NormalSearchBoxStyle = FAppStyle::GetWidgetStyle<FSearchBoxStyle>("SearchBox");
253 Объявляет — FSearchBoxStyle SearchBoxStyle = FSearchBoxStyle(NormalSearchBoxStyle);
254 Вызывает SearchBoxStyle.TextBoxStyle.SetPadding(FMargin(6.0f, 4.0f, 6.0f, 4.0f))
255 Вызывает Set("SearchBox", SearchBoxStyle)
260 Объявляет — FToolBarStyle PrimaryToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
262 Вызывает Set("PrimaryToolbar", PrimaryToolbarStyle)
264 Вызывает Set("PrimaryToolbar.MinUniformToolbarSize", 40.0f)
265 Вызывает Set("PrimaryToolbar.MaxUniformToolbarSize", 40.0f)
270 Объявляет — FToolBarStyle LegacyExtendersToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
271 Записывает в LegacyExtendersToolbarStyle.BackgroundPadding значение FMargin(0.0f)
272 Вызывает Set("LegacyExtendersToolbarStyle", LegacyExtendersToolbarStyle)
277 Объявляет — FToolBarStyle SecondaryToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
279 Вызывает SecondaryToolbarStyle.SetBackgroundPadding( FMargin(4.0f, 4.0f))
280 Вызывает SecondaryToolbarStyle.SetBlockPadding( FMargin(2.0f, 0.0f))
281 Вызывает SecondaryToolbarStyle.SetButtonPadding( FMargin(0.0f, 0.0f))
282 Вызывает SecondaryToolbarStyle.SetCheckBoxPadding( FMargin(2.0f, 0.0f))
283 Вызывает SecondaryToolbarStyle.SetComboButtonPadding( FMargin(0.0f, 0.0f))
284 Вызывает SecondaryToolbarStyle.SetIndentedBlockPadding( FMargin(2.0f, 0.0f))
285 Вызывает SecondaryToolbarStyle.SetLabelPadding( FMargin(2.0f, 0.0f))
286 Вызывает SecondaryToolbarStyle.SetSeparatorPadding( FMargin(2.0f, -3.0f))
288 Вызывает SecondaryToolbarStyle.ToggleButton.SetPadding( FMargin(0.0f, 0.0f))
290 Вызывает SecondaryToolbarStyle.ButtonStyle.SetNormalPadding( FMargin(6.0f, 2.0f, 4.0f, 2.0f))
291 Вызывает SecondaryToolbarStyle.ButtonStyle.SetPressedPadding(FMargin(6.0f, 2.0f, 4.0f, 2.0f))
293 Вызывает SecondaryToolbarStyle.WrapButtonStyle.SetWrapButtonPadding(FMargin(0.0f, -2.0f, 0.0f, -2.0f))
297 Вызывает Set("SecondaryToolbar", SecondaryToolbarStyle)
299 Вызывает Set("SecondaryToolbar.MinUniformToolbarSize", 32.0f)
300 Вызывает Set("SecondaryToolbar.MaxUniformToolbarSize", 32.0f)
305 Объявляет — FToolBarStyle SecondaryToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
307 Вызывает SecondaryToolbarStyle.SetBackgroundPadding( FMargin(4.0f, 2.0f))
308 Вызывает SecondaryToolbarStyle.SetBlockPadding( FMargin(2.0f, 2.0f))
309 Вызывает SecondaryToolbarStyle.SetButtonPadding( FMargin(0.0f, 2.0f))
310 Вызывает SecondaryToolbarStyle.SetCheckBoxPadding( FMargin(2.0f, 2.0f))
311 Вызывает SecondaryToolbarStyle.SetComboButtonPadding( FMargin(0.0f, 2.0f))
312 Вызывает SecondaryToolbarStyle.SetIndentedBlockPadding( FMargin(2.0f, 2.0f))
313 Вызывает SecondaryToolbarStyle.SetLabelPadding( FMargin(2.0f, 2.0f))
314 Вызывает SecondaryToolbarStyle.SetSeparatorPadding( FMargin(2.0f, -1.0f))
316 Вызывает SecondaryToolbarStyle.ToggleButton.SetPadding( FMargin(0.0f, 0.0f))
318 Вызывает SecondaryToolbarStyle.ButtonStyle.SetNormalPadding( FMargin(3.0f, 0.0f, -1.0f, 0.0f))
319 Вызывает SecondaryToolbarStyle.ButtonStyle.SetPressedPadding(FMargin(3.0f, 0.0f, -1.0f, 0.0f))
323 Вызывает Set("SecondaryToolbar2", SecondaryToolbarStyle)
325 Вызывает Set("SecondaryToolbar2.MinUniformToolbarSize", 32.0f)
326 Вызывает Set("SecondaryToolbar2.MaxUniformToolbarSize", 32.0f)
331 Объявляет — FTextBlockStyle InheritedFromNativeTextStyle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10));
334 Вызывает Set("Common.InheritedFromNativeTextStyle", InheritedFromNativeTextStyle)
337 Объявляет — FButtonStyle EditNativeHyperlinkButton = FButtonStyle() .SetNormal(EDITOR_BORDER_BRUSH("Old/HyperlinkDotted", FMargin(0, 0, 0, 3 / 16.0f))) .SetPressed(FSlateNoResource()) .SetHovered(EDITOR_BORDER_BRUSH("Old/HyperlinkUnderline", FMargin(0, 0, 0, 3 / 16.0f)));
341 Объявляет — FHyperlinkStyle EditNativeHyperlinkStyle = FHyperlinkStyle() .SetUnderlineStyle(EditNativeHyperlinkButton) .SetTextStyle(InheritedFromNativeTextStyle) .SetPadding(FMargin(0.0f));
346 Вызывает Set("Common.GotoNativeCodeHyperlink", EditNativeHyperlinkStyle)
```

<a id="sym-983252"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/Log.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogInsights)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-983253"></a>

## LLM_DEFINE_TAG

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/Log.cpp, строка 7 · prototype

```
LLM_DEFINE_TAG(Insights)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-983254"></a>

## UE::Insights::FMessageDialogUtils::ShowChoiceDialog

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/MessageDialogUtils.cpp, строка 16 · function

```
EDialogResponse UE::Insights::FMessageDialogUtils::ShowChoiceDialog(const FText & Title,const FText & Content)
```

AST · строки 16–40

```
18 Если (!FDialogCommands::IsRegistered())
20   Вызывает FDialogCommands::Register()
22 Объявляет — TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(Title) .Content() [ SNew(STextBlock) .Text(Content) ] .Buttons({ SCustomDialog::FButton(LOCTEXT("OK", "OK")), SCustomDialog::FButton(LOCTEXT("Cancel", "Cancel")) });
33 Объявляет — const int32 ButtonPressed = Dialog->ShowModal();
34 Если (ButtonPressed == 0)
36   Возвращает EDialogResponse::OK
39 Возвращает EDialogResponse::Cancel
```

<a id="sym-983255"></a>

## UE::Insights::FMiscUtils::OpenUnrealInsights

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/MiscUtils.cpp, строка 20 · function

```
bool UE::Insights::FMiscUtils::OpenUnrealInsights(const TCHAR * InCmdLine)
```

AST · строки 20–48

```
22 Если (InCmdLine == nullptr)
24   Записывает в InCmdLine значение TEXT("")
27 Объявляет — const TCHAR* ExecutablePath = FPlatformProcess::ExecutablePath();
29 Объявляет — constexpr bool bLaunchDetached = true;
30 Объявляет — constexpr bool bLaunchHidden = false;
31 Объявляет — constexpr bool bLaunchReallyHidden = false;
33 Объявляет — uint32 ProcessID = 0;
34 Объявляет — const int32 PriorityModifier = 0;
35 Объявляет — const TCHAR* OptionalWorkingDirectory = nullptr;
37 Объявляет — void* PipeWriteChild = nullptr;
38 Объявляет — void* PipeReadChild = nullptr;
40 Объявляет — FProcHandle Handle = FPlatformProcess::CreateProc(ExecutablePath, InCmdLine, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, &ProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild);
41 Если (Handle.IsValid())
43   Вызывает FPlatformProcess::CloseProc(Handle)
44   Возвращает true
47 Возвращает false
```

<a id="sym-983256"></a>

## UE::Insights::FVersionWidget::GetWidgetText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/MiscUtils.cpp, строка 52 · function

```
FText UE::Insights::FVersionWidget::GetWidgetText() const
```

AST · строки 52–85

```
54 Выбор ветви — switch (DisplayMode)
56   Ветка EDisplayMode::Version
57     Возвращает FText::FromString(UNREAL_INSIGHTS_VERSION_STRING_EX)
59   Ветка EDisplayMode::VersionAndMem
61     Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
62     Объявляет — FNumberFormattingOptions Options;
63     Записывает в Options.MinimumFractionalDigits значение 2
64     Записывает в Options.MaximumFractionalDigits значение 2
65     Возвращает FText::Format(LOCTEXT("UnrealInsightsVersionFmt1", "Mem: {0}     {1}"), FText::AsMemory(Stats.UsedPhysical, &Options), FText::FromString(UNREAL_INSIGHTS_VERSION_STRING_EX))
70   Ветка EDisplayMode::VersionAndDetailedMem
72     Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
73     Объявляет — FNumberFormattingOptions Options;
74     Записывает в Options.MinimumFractionalDigits значение 3
75     Записывает в Options.MaximumFractionalDigits значение 3
76     Возвращает FText::Format(LOCTEXT("UnrealInsightsVersionTextFmt2", "Used Physical: {0}     Used Virtual: {1}     {2}"), FText::AsMemory(Stats.UsedPhysical, &Options), FText::AsMemory(Stats.UsedVirtual, &Options), FText::FromString(UNREAL_INSIGHTS_VERSION_STRING_EX))
82   Ветка default
83     Возвращает FText::GetEmpty()
```

<a id="sym-983257"></a>

## UE::Insights::FVersionWidget::GetColor

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/MiscUtils.cpp, строка 89 · function

```
FSlateColor UE::Insights::FVersionWidget::GetColor() const
```

AST · строки 89–101

```
91 Выбор ветви — switch (DisplayMode)
93   Ветка EDisplayMode::VersionAndMem
94   Ветка EDisplayMode::VersionAndDetailedMem
95     Возвращает FSlateColor(FLinearColor(1.0f, 0.15f, 0.15f, 1.0f))
97   Ветка EDisplayMode::Version
98   Ветка default
99     Возвращает FSlateColor(FLinearColor(0.15f, 0.15f, 0.15f, 1.0f))
```

<a id="sym-983258"></a>

## UE::Insights::FVersionWidget::OnDoubleClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/MiscUtils.cpp, строка 105 · function

```
FReply UE::Insights::FVersionWidget::OnDoubleClicked(const FGeometry &,const FPointerEvent &)
```

AST · строки 105–109

```
107 Вызывает NextDisplayMode()
108 Возвращает FReply::Handled()
```

<a id="sym-983259"></a>

## UE::Insights::FVersionWidget::CreateWidget

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/MiscUtils.cpp, строка 113 · function

```
TSharedRef<SWidget> UE::Insights::FVersionWidget::CreateWidget()
```

AST · строки 113–119

```
115 Возвращает SNew(STextBlock) .Text(this, &FVersionWidget::GetWidgetText) .ColorAndOpacity(this, &FVersionWidget::GetColor) .OnDoubleClicked(this, &FVersionWidget::OnDoubleClicked)
```

<a id="sym-983260"></a>

## UE::Insights::FormatTimeValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 17 · function

```
FString UE::Insights::FormatTimeValue(const double Duration,const int32 NumDigits)
```

AST · строки 17–41

```
19 Если (std::isnan(Duration))
21   Возвращает TEXT("NaN")
24 Если (NumDigits <= 0)
26   Возвращает FString::Printf(TEXT("%.0f"), Duration)
29 Объявляет — FString Str = FString::Printf(TEXT("%.*f"), NumDigits, Duration);
31 Объявляет — int32 Index = Str.Len() - 1;
32 Цикл с условием — while (Index > 0 && Str[Index] == '0')
32   Операция — --Index
33 Цикл с условием — while (Index > 0 && Str[Index] == '.')
33   Операция — --Index
34 Операция — ++Index
35 Если (Index < Str.Len())
37   Вызывает Str.LeftInline(Index, EAllowShrinking::No)
40 Возвращает Str
```

<a id="sym-983261"></a>

## UE::Insights::FormatTimeAuto

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 45 · function

```
FString UE::Insights::FormatTimeAuto(const double InDuration,const int32 NumDigits)
```

AST · строки 45–210

```
49 Объявляет — double Duration = InDuration;
51 Если (std::isnan(Duration))
53   Возвращает TEXT("NaN")
56 Если (Duration == 0.0)
58   Возвращает TEXT("0")
61 Объявляет — TStringBuilder<64> StrBuilder;
63 Если (Duration < 0.0)
65   Записывает в Duration значение -Duration
66   Вызывает StrBuilder.AppendChar(TEXT('-'))
69 Если (Duration == DBL_MAX || Duration == std::numeric_limits<double>::infinity())
71   Вызывает StrBuilder.AppendChar(TEXT('∞'))
73 Иначе
73   Если (Duration < FTimeValue::Picosecond)
76     Возвращает TEXT("~0")
78   Иначе
78     Если (Duration < FTimeValue::Nanosecond)
81       Если (Duration >= 999.5 * FTimeValue::Picosecond)
83         Вызывает StrBuilder.Append(TEXT("1 ns"))
85       Иначе
87         Объявляет — const double Picoseconds = Duration * 1000000000000.0 + 0.5;
88         Объявляет — const int32 IntPicoseconds = static_cast<int32>(Picoseconds);
89         Вызывает ensure(IntPicoseconds <= 999)
96         Вызывает StrBuilder.Appendf(TEXT("%d ps"), IntPicoseconds)
100     Иначе
100       Если (Duration < FTimeValue::Microsecond)
103         Если (Duration >= 999.5 * FTimeValue::Nanosecond)
105           Вызывает StrBuilder.Append(TEXT("1 µs"))
107         Иначе
109           Объявляет — const double Nanoseconds = Duration * 1000000000.0 + 0.5;
110           Объявляет — const int32 IntNanoseconds = static_cast<int32>(Nanoseconds);
111           Вызывает ensure(IntNanoseconds <= 999)
118           Вызывает StrBuilder.Appendf(TEXT("%d ns"), IntNanoseconds)
122       Иначе
122         Если (Duration < FTimeValue::Millisecond)
125           Объявляет — const double Microseconds = Duration * 1000000.0;
126           Если (Microseconds >= 999.95)
128             Вызывает StrBuilder.Append(TEXT("1 ms"))
130           Иначе
132             Вызывает StrBuilder.Append(FormatTimeValue(Microseconds, NumDigits))
133             Вызывает StrBuilder.Append(TEXT(" µs"))
136         Иначе
136           Если (Duration < FTimeValue::Second)
139             Объявляет — const double Milliseconds = Duration * 1000.0;
140             Если (Milliseconds >= 999.95)
142               Вызывает StrBuilder.Append(TEXT("1s"))
144             Иначе
146               Вызывает StrBuilder.Append(FormatTimeValue(Milliseconds, NumDigits))
147               Вызывает StrBuilder.Append(TEXT(" ms"))
150           Иначе
150             Если (Duration < FTimeValue::Minute)
153               Если (Duration >= 59.95)
155                 Вызывает StrBuilder.Append(TEXT("1m"))
157               Иначе
159                 Вызывает StrBuilder.Append(FormatTimeValue(Duration, NumDigits))
160                 Вызывает StrBuilder.AppendChar(TEXT('s'))
163             Иначе
163               Если (Duration < FTimeValue::Hour)
166                 Объявляет — const double Minutes = FMath::FloorToDouble(Duration / FTimeValue::Minute);
167                 Вызывает StrBuilder.Appendf(TEXT("%dm"), static_cast<int32>(Minutes))
168                 Обновляет Duration операцией -= с Minutes * FTimeValue::Minute
169                 Если (NumDigits <= 1)
171                   Объявляет — const double Seconds = FMath::FloorToDouble(Duration / FTimeValue::Second);
172                   Если (Seconds > 0.5)
174                     Вызывает StrBuilder.Appendf(TEXT(" %ds"), static_cast<int32>(Seconds))
177                 Иначе
179                   Вызывает StrBuilder.AppendChar(TEXT(' '))
180                   Вызывает StrBuilder.Append(FormatTimeValue(Duration, NumDigits - 1))
181                   Вызывает StrBuilder.AppendChar(TEXT('s'))
184               Иначе
184                 Если (Duration < FTimeValue::Day)
187                   Объявляет — const double Hours = FMath::FloorToDouble(Duration / FTimeValue::Hour);
188                   Вызывает StrBuilder.Appendf(TEXT("%dh"), static_cast<int32>(Hours))
189                   Обновляет Duration операцией -= с Hours * FTimeValue::Hour
190                   Объявляет — const double Minutes = FMath::FloorToDouble(Duration / FTimeValue::Minute);
191                   Если (Minutes > 0.5)
193                     Вызывает StrBuilder.Appendf(TEXT(" %dm"), static_cast<int32>(Minutes))
196                 Иначе
199                   Объявляет — const double Days = FMath::FloorToDouble(Duration / FTimeValue::Day);
200                   Вызывает StrBuilder.Appendf(TEXT("%dd"), static_cast<int32>(Days))
201                   Обновляет Duration операцией -= с Days * FTimeValue::Day
202                   Объявляет — const double Hours = FMath::FloorToDouble(Duration / FTimeValue::Hour);
203                   Если (Hours > 0.5)
205                     Вызывает StrBuilder.Appendf(TEXT(" %dh"), static_cast<int32>(Hours))
209 Возвращает FString(StrBuilder)
```

<a id="sym-983262"></a>

## UE::Insights::FormatTimeMs

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 214 · function

```
FString UE::Insights::FormatTimeMs(const double InDuration,const int32 NumDigits,bool bAddTimeUnit)
```

AST · строки 214–264

```
216 Если (std::isnan(InDuration))
218   Возвращает TEXT("NaN")
221 Если (FMath::IsNearlyZero(InDuration, FTimeValue::Picosecond))
223   Возвращает TEXT("0")
226 Объявляет — double Duration = InDuration;
227 Объявляет — TStringBuilder<64> StrBuilder;
229 Если (Duration < 0.0)
231   Записывает в Duration значение -Duration
232   Вызывает StrBuilder.AppendChar(TEXT('-'))
235 Если (Duration == DBL_MAX || Duration == std::numeric_limits<double>::infinity())
237   Вызывает StrBuilder.AppendChar(TEXT('∞'))
239 Иначе
241   Если (NumDigits <= 0)
243     Вызывает StrBuilder.Appendf(TEXT("%.0f"), Duration * 1000.0)
245   Иначе
247     Ветка препроцессора — #if !PLATFORM_USE_GENERIC_STRING_IMPLEMENTATION
248       Вызывает StrBuilder.Appendf(TEXT("%.*f"), NumDigits, Duration * 1000.0)
249       Ветка препроцессора — #else
251         Объявляет — TCHAR FormatString[32];
252         Вызывает FCString::Snprintf(FormatString, sizeof(FormatString), TEXT("%%.%df"), NumDigits)
253         Вызывает StrBuilder.Appendf(FormatString, Duration * 1000.0)
257   Если (bAddTimeUnit)
259     Вызывает StrBuilder.Append(TEXT(" ms"))
263 Возвращает FString(StrBuilder)
```

<a id="sym-983263"></a>

## UE::Insights::FormatTime

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 268 · function

```
FString UE::Insights::FormatTime(const double InTime,const double Precision)
```

AST · строки 268–429

```
270 Если (std::isnan(InTime))
272   Возвращает TEXT("NaN")
275 Если (FMath::IsNearlyZero(InTime, FMath::Max(FTimeValue::Picosecond, Precision / 10.0f)))
277   Возвращает TEXT("0")
280 Объявляет — double Time = InTime;
281 Объявляет — TStringBuilder<64> StrBuilder;
283 Если (Time < 0.0)
285   Записывает в Time значение -Time
286   Вызывает StrBuilder.AppendChar(TEXT('-'))
289 Если (Time == DBL_MAX || Time == std::numeric_limits<double>::infinity())
291   Вызывает StrBuilder.AppendChar(TEXT('∞'))
292   Возвращает FString(StrBuilder)
295 Объявляет — bool bIsSpaceNeeded = false;
297 Объявляет — int32 Days = static_cast<int32>(Time / FTimeValue::Day);
298 Если (Days > 0)
300   Вызывает StrBuilder.Appendf(TEXT("%dd"), Days)
301   Записывает в bIsSpaceNeeded значение true
302   Обновляет Time операцией -= с static_cast<double>(Days) * FTimeValue::Day
305 Если (Precision >= FTimeValue::Day)
307   Если (!bIsSpaceNeeded)
309     Возвращает TEXT("~0")
311   Возвращает FString(StrBuilder)
314 Объявляет — int32 Hours = static_cast<int32>(Time / FTimeValue::Hour);
315 Если (Hours > 0)
317   Если (bIsSpaceNeeded)
319     Вызывает StrBuilder.AppendChar(TEXT(' '))
321   Вызывает StrBuilder.Appendf(TEXT("%dh"), Hours)
322   Записывает в bIsSpaceNeeded значение true
323   Обновляет Time операцией -= с static_cast<double>(Hours) * FTimeValue::Hour
326 Если (Precision >= FTimeValue::Hour)
328   Если (!bIsSpaceNeeded)
330     Возвращает TEXT("~0")
332   Возвращает FString(StrBuilder)
335 Объявляет — int32 Minutes = static_cast<int32>(Time / FTimeValue::Minute);
336 Если (Minutes > 0)
338   Если (bIsSpaceNeeded)
340     Вызывает StrBuilder.AppendChar(TEXT(' '))
342   Вызывает StrBuilder.Appendf(TEXT("%dm"), Minutes)
343   Записывает в bIsSpaceNeeded значение true
344   Обновляет Time операцией -= с static_cast<double>(Minutes) * FTimeValue::Minute
347 Если (Precision >= FTimeValue::Minute)
349   Если (!bIsSpaceNeeded)
351     Возвращает TEXT("~0")
353   Возвращает FString(StrBuilder)
362 Объявляет — static const double DigitThresholds[] = { FTimeValue::Second, // 0 digits FTimeValue::Millisecond * 100, // 1 digit FTimeValue::Millisecond * 10, // 2 digits FTimeValue::Millisecond, // 3 digits FTimeValue::Microsecond * 100, // 4 digits FTimeValue::Microsecond * 10, // 5 digits FTimeValue::Microsecond, // 6 digits FTimeValue::Nanosecond * 100, // 7 digits FTimeValue::Nanosecond * 10, // 8 digits FTimeValue::Nanosecond, // 9 digits FTimeValue::Picosecond * 100, // 10 digits FTimeValue::Picosecond * 10, // 11 digits FTimeValue::Picosecond, // 12 digits 0 // 13 digits };
379 Объявляет — int32 Digits = 0;
380 Цикл с условием — while (Precision < DigitThresholds[Digits])
382   Операция — Digits++
385 Если (Digits == 0)
387   Объявляет — int32 Seconds = static_cast<int32>(Time / FTimeValue::Second + 0.5);
388   Если (Seconds > 0)
390     Если (bIsSpaceNeeded)
392       Вызывает StrBuilder.AppendChar(TEXT(' '))
394     Вызывает StrBuilder.Appendf(TEXT("%ds"), Seconds)
396   Иначе
396     Если (!bIsSpaceNeeded)
398       Возвращает TEXT("~0")
412 Иначе
414   Если (bIsSpaceNeeded)
416     Вызывает StrBuilder.AppendChar(TEXT(' '))
418   Ветка препроцессора — #if !PLATFORM_USE_GENERIC_STRING_IMPLEMENTATION
419     Вызывает StrBuilder.Appendf(TEXT("%.*fs"), Digits, Time)
420     Ветка препроцессора — #else
422       Объявляет — TCHAR FormatString[32];
423       Вызывает FCString::Snprintf(FormatString, sizeof(FormatString), TEXT("%%.%dfs"), Digits)
424       Вызывает StrBuilder.Appendf(FormatString, Time)
428 Возвращает FString(StrBuilder)
```

<a id="sym-983264"></a>

## UE::Insights::FormatTimeHMS

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 433 · function

```
FString UE::Insights::FormatTimeHMS(const double Time,const double Precision)
```

Возвращает результат FormatTime с аргументами Time, Precision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–437

```
436 Возвращает FormatTime(Time, Precision)
```

<a id="sym-983265"></a>

## UE::Insights::SplitTime

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 441 · function

```
void UE::Insights::SplitTime(const double InTime,FTimeSplit & OutTimeSplit)
```

AST · строки 441–548

```
443 Объявляет — double Time = InTime;
445 Записывает в OutTimeSplit.bIsZero значение false
446 Записывает в OutTimeSplit.bIsNegative значение false
447 Записывает в OutTimeSplit.bIsInfinite значение false
448 Записывает в OutTimeSplit.bIsNaN значение false
450 Если (std::isnan(InTime))
452   Записывает в OutTimeSplit.bIsNaN значение true
453   Завершает вызов без значения
456 Если (FMath::IsNearlyZero(Time, FTimeValue::Picosecond))
458   Записывает в OutTimeSplit.bIsZero значение true
459   Цикл — for (int32 Index = 0; Index < 8; ++Index)
461     Записывает в OutTimeSplit.Units[Index] значение 0
463   Завершает вызов без значения
466 Если (Time < 0.0)
468   Записывает в Time значение -Time
469   Записывает в OutTimeSplit.bIsNegative значение true
472 Если (Time == DBL_MAX || Time == std::numeric_limits<double>::infinity())
474   Записывает в OutTimeSplit.bIsInfinite значение true
475   Цикл — for (int32 Index = 0; Index < 8; ++Index)
477     Записывает в OutTimeSplit.Units[Index] значение 0
479   Завершает вызов без значения
482 Объявляет — bool bIsZero = true;
484 Объявляет — const double Days = FMath::FloorToDouble(Time / FTimeValue::Day);
485 Записывает в OutTimeSplit.Days значение static_cast<int32>(Days)
486 Если (OutTimeSplit.Days > 0)
488   Обновляет Time операцией -= с Days * FTimeValue::Day
489   Записывает в bIsZero значение false
492 Объявляет — const double Hours = FMath::FloorToDouble(Time / FTimeValue::Hour);
493 Записывает в OutTimeSplit.Hours значение static_cast<int32>(Hours)
494 Если (OutTimeSplit.Hours > 0)
496   Обновляет Time операцией -= с Hours * FTimeValue::Hour
499 Объявляет — const double Minutes = FMath::FloorToDouble(Time / FTimeValue::Minute);
500 Записывает в OutTimeSplit.Minutes значение static_cast<int32>(Minutes)
501 Если (OutTimeSplit.Minutes > 0)
503   Обновляет Time операцией -= с Minutes * FTimeValue::Minute
504   Записывает в bIsZero значение false
507 Объявляет — const double Seconds = FMath::FloorToDouble(Time / FTimeValue::Second);
508 Записывает в OutTimeSplit.Seconds значение static_cast<int32>(Seconds)
509 Если (OutTimeSplit.Seconds > 0)
511   Обновляет Time операцией -= с Seconds * FTimeValue::Second
512   Записывает в bIsZero значение false
515 Объявляет — const double Milliseconds = FMath::FloorToDouble(Time / FTimeValue::Millisecond);
516 Записывает в OutTimeSplit.Milliseconds значение static_cast<int32>(Milliseconds)
517 Если (OutTimeSplit.Milliseconds > 0)
519   Обновляет Time операцией -= с Milliseconds * FTimeValue::Millisecond
520   Записывает в bIsZero значение false
523 Объявляет — const double Microseconds = FMath::FloorToDouble(Time / FTimeValue::Microsecond);
524 Записывает в OutTimeSplit.Microseconds значение static_cast<int32>(Microseconds)
525 Если (OutTimeSplit.Microseconds > 0)
527   Обновляет Time операцией -= с Microseconds * FTimeValue::Microsecond
528   Записывает в bIsZero значение false
531 Объявляет — const double Nanoseconds = FMath::FloorToDouble(Time / FTimeValue::Nanosecond);
532 Записывает в OutTimeSplit.Nanoseconds значение static_cast<int32>(Nanoseconds)
533 Если (OutTimeSplit.Nanoseconds > 0)
535   Обновляет Time операцией -= с Nanoseconds * FTimeValue::Nanosecond
536   Записывает в bIsZero значение false
539 Объявляет — const double Picoseconds = FMath::FloorToDouble(Time / FTimeValue::Picosecond);
540 Записывает в OutTimeSplit.Picoseconds значение static_cast<int32>(Picoseconds)
541 Если (OutTimeSplit.Picoseconds > 0)
543   Обновляет Time операцией -= с Picoseconds * FTimeValue::Picosecond
544   Записывает в bIsZero значение false
547 Записывает в OutTimeSplit.bIsZero значение bIsZero
```

<a id="sym-983266"></a>

## UE::Insights::FormatTimeSplit

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 552 · function

```
FString UE::Insights::FormatTimeSplit(const FTimeSplit & InTimeSplit,const double Precision)
```

AST · строки 552–723

```
554 Если (InTimeSplit.bIsNaN)
556   Возвращает TEXT("NaN")
559 Если (InTimeSplit.bIsZero)
561   Возвращает TEXT("0")
564 Если (InTimeSplit.bIsInfinite)
566   Возвращает InTimeSplit.bIsNegative ? TEXT("-∞") : TEXT("∞")
569 Объявляет — TStringBuilder<64> StrBuilder;
571 Если (InTimeSplit.bIsNegative)
573   Вызывает StrBuilder.AppendChar(TEXT('-'))
576 Объявляет — bool bIsSpaceNeeded = false;
578 Если (InTimeSplit.Days > 0)
580   Вызывает StrBuilder.Appendf(TEXT("%dd"), InTimeSplit.Days)
581   Записывает в bIsSpaceNeeded значение true
584 Если (Precision >= FTimeValue::Day)
586   Если (!bIsSpaceNeeded)
588     Возвращает TEXT("~0")
590   Возвращает FString(StrBuilder)
593 Если (InTimeSplit.Hours > 0)
595   Если (bIsSpaceNeeded)
597     Вызывает StrBuilder.AppendChar(TEXT(' '))
599   Вызывает StrBuilder.Appendf(TEXT("%dh"), InTimeSplit.Hours)
600   Записывает в bIsSpaceNeeded значение true
603 Если (Precision >= FTimeValue::Hour)
605   Если (!bIsSpaceNeeded)
607     Возвращает TEXT("~0")
609   Возвращает FString(StrBuilder)
612 Если (InTimeSplit.Minutes > 0)
614   Если (bIsSpaceNeeded)
616     Вызывает StrBuilder.AppendChar(TEXT(' '))
618   Вызывает StrBuilder.Appendf(TEXT("%dm"), InTimeSplit.Minutes)
619   Записывает в bIsSpaceNeeded значение true
622 Если (Precision >= FTimeValue::Minute)
624   Если (!bIsSpaceNeeded)
626     Возвращает TEXT("~0")
628   Возвращает FString(StrBuilder)
631 Если (InTimeSplit.Seconds > 0)
633   Если (bIsSpaceNeeded)
635     Вызывает StrBuilder.AppendChar(TEXT(' '))
637   Вызывает StrBuilder.Appendf(TEXT("%ds"), InTimeSplit.Seconds)
638   Записывает в bIsSpaceNeeded значение true
641 Если (Precision >= FTimeValue::Second)
643   Если (!bIsSpaceNeeded)
645     Возвращает TEXT("~0")
647   Возвращает FString(StrBuilder)
650 Если (InTimeSplit.Milliseconds > 0)
652   Если (bIsSpaceNeeded)
654     Вызывает StrBuilder.AppendChar(TEXT(' '))
656   Вызывает StrBuilder.Appendf(TEXT("%dms"), InTimeSplit.Milliseconds)
657   Записывает в bIsSpaceNeeded значение true
660 Если (Precision >= FTimeValue::Millisecond)
662   Если (!bIsSpaceNeeded)
664     Возвращает TEXT("~0")
666   Возвращает FString(StrBuilder)
669 Если (InTimeSplit.Microseconds > 0)
671   Если (bIsSpaceNeeded)
673     Вызывает StrBuilder.AppendChar(TEXT(' '))
675   Вызывает StrBuilder.Appendf(TEXT("%dµs"), InTimeSplit.Microseconds)
676   Записывает в bIsSpaceNeeded значение true
679 Если (Precision >= FTimeValue::Microsecond)
681   Если (!bIsSpaceNeeded)
683     Возвращает TEXT("~0")
685   Возвращает FString(StrBuilder)
688 Если (InTimeSplit.Nanoseconds > 0)
690   Если (bIsSpaceNeeded)
692     Вызывает StrBuilder.AppendChar(TEXT(' '))
694   Вызывает StrBuilder.Appendf(TEXT("%dns"), InTimeSplit.Nanoseconds)
695   Записывает в bIsSpaceNeeded значение true
698 Если (Precision >= FTimeValue::Nanosecond)
700   Если (!bIsSpaceNeeded)
702     Возвращает TEXT("~0")
704   Возвращает FString(StrBuilder)
707 Если (InTimeSplit.Picoseconds > 0)
709   Если (bIsSpaceNeeded)
711     Вызывает StrBuilder.AppendChar(TEXT(' '))
713   Вызывает StrBuilder.Appendf(TEXT("%dps"), InTimeSplit.Picoseconds)
714   Записывает в bIsSpaceNeeded значение true
717 Если (!bIsSpaceNeeded)
719   Возвращает TEXT("~0")
722 Возвращает FString(StrBuilder)
```

<a id="sym-983267"></a>

## UE::Insights::FormatTimeSplit

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 727 · function

```
FString UE::Insights::FormatTimeSplit(const double Time,const double Precision)
```

AST · строки 727–732

```
729 Объявляет — FTimeSplit TimeSplit;
730 Вызывает SplitTime(Time, TimeSplit)
731 Возвращает FormatTimeSplit(TimeSplit, Precision)
```

<a id="sym-983268"></a>

## UE::Insights::TestTimeFormatting

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 736 · function

```
void UE::Insights::TestTimeFormatting()
```

AST · строки 736–750

```
738 Объявляет — double T1 = 1 * FTimeValue::Day + 2 * FTimeValue::Hour + 3 * FTimeValue::Minute + 4.567890123456789;
739 Объявляет — FString S1 = FormatTime(T1, FTimeValue::Day);
741 Объявляет — FString S2 = FormatTime(T1, FTimeValue::Hour);
743 Объявляет — FString S3 = FormatTime(T1, FTimeValue::Minute);
745 Цикл — for (double P = 10.0; P >= FTimeValue::Picosecond; P /= 10.0)
747   Объявляет — FString SP = FormatTime(T1, P);
```

<a id="sym-983269"></a>

## UE::Insights::TestTimeAutoFormatting

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 754 · function

```
void UE::Insights::TestTimeAutoFormatting()
```

AST · строки 754–822

```
756 Объявляет — static bool Once = false;
757 Если (Once)
757   Завершает вызов без значения
758 Записывает в Once значение true
760 Операция — struct FTestTimeAutoData { double T; const TCHAR* Msg; }
766 Объявляет — static const FTestTimeAutoData Data[] = { { FTimeValue::Minute, TEXT("1m") }, { FTimeValue::Second * 59.99, TEXT("59.99s") }, { FTimeValue::Second * 59.95, TEXT("59.95s") }, { 0, TEXT("[threshold 1m / 59.9s]") }, { FTimeValue::Second * 59.94, TEXT("59.94s") }, { FTimeValue::Second * 59.9, TEXT("59.9s") }, { FTimeValue::Second * 10, TEXT("10s") }, { FTimeValue::Second, TEXT("1s") }, { FTimeValue::Millisecond * 999.99, TEXT("999.99ms") }, { FTimeValue::Millisecond * 999.95, TEXT("999.95ms") }, { 0, TEXT("[threshold 1s / 999.9 ms]") }, { FTimeValue::Millisecond * 999.94, TEXT("999.94ms") }, { FTimeValue::Millisecond * 999.9, TEXT("999.9ms") }, { FTimeValue::Millisecond * 999, TEXT("999ms") }, { FTimeValue::Millisecond * 100, TEXT("100ms") }, { FTimeValue::Millisecond * 10, TEXT("10ms") }, { FTimeValue::Millisecond * 1.55, TEXT("1.55ms") }, { FTimeValue::Millisecond * 1.5, TEXT("1.5ms") }, { FTimeValue::Millisecond * 1.05, TEXT("1.05ms") }, { FTimeValue::Millisecond, TEXT("1ms") }, { FTimeValue::Microsecond * 999.99, TEXT("999.99µs") }, { FTimeValue::Microsecond * 999.95, TEXT("999.95µs") }, { 0, TEXT("[threshold 1 ms / 999.9 µs]") }, { FTimeValue::Microsecond * 999.94, TEXT("999.94µs") }, { FTimeValue::Microsecond * 999.9, TEXT("999.9µs") }, { FTimeValue::Microsecond * 999, TEXT("999µs") }, { FTimeValue::Microsecond * 100, TEXT("100µs") }, { FTimeValue::Microsecond * 10, TEXT("10µs") }, { FTimeValue::Microsecond, TEXT("1µs") }, { FTimeValue::Nanosecond * 999.9, TEXT("999.9ns") }, { FTimeValue::Nanosecond * 999.5, TEXT("999.5ns") }, { 0, TEXT("[threshold 1 µs / 999 ns]") }, { FTimeValue::Nanosecond * 999.4, TEXT("999.4ns") }, { FTimeValue::Nanosecond * 999, TEXT("999ns") }, { FTimeValue::Nanosecond * 100, TEXT("100ns") }, { FTimeValue::Nanosecond * 10, TEXT("10ns") }, { FTimeValue::Nanosecond, TEXT("1ns") }, { FTimeValue::Picosecond * 999.9, TEXT("999.9ps") }, { FTimeValue::Picosecond * 999.5, TEXT("999.5ps") }, { 0, TEXT("[threshold 1 ns / 999 ps]") }, { FTimeValue::Picosecond * 999.4, TEXT("999.4ps") }, { FTimeValue::Picosecond * 999, TEXT("999ps") }, { FTimeValue::Picosecond * 100, TEXT("100ps") }, { FTimeValue::Picosecond * 10, TEXT("10ps") }, { FTimeValue::Picosecond, TEXT("1ps") }, { FTimeValue::Picosecond * 0.1, TEXT("0.1ps") }, };
815 Объявляет — const int32 DataCount = sizeof(Data) / sizeof(FTestTimeAutoData);
817 Цикл — for (int32 Index = 0; Index < DataCount; ++Index)
819   Объявляет — FString Str = FormatTimeAuto(Data[Index].T);
```

<a id="sym-983270"></a>

## UE::Insights::GetNumDigits

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 826 · function

```
int32 UE::Insights::GetNumDigits(const double Precision)
```

AST · строки 826–832

```
829 Объявляет — float Log10 = -FMath::LogX(10.0f, static_cast<float>(Precision));
830 Объявляет — int32 D = (Log10 > 0) ? FMath::CeilToInt(Log10) : 0;
831 Возвращает D
```

<a id="sym-983271"></a>

## UE::Insights::GetNumDigitsOptDisabled

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 835 · function

```
UE_DISABLE_OPTIMIZATION_SHIP int32 UE::Insights::GetNumDigitsOptDisabled(const double Precision)
```

AST · строки 835–841

```
838 Объявляет — float Log10 = -FMath::LogX(10.0f, static_cast<float>(Precision));
839 Объявляет — int32 D = (Log10 > 0) ? FMath::CeilToInt(Log10) : 0;
840 Возвращает D
```

<a id="sym-983272"></a>

## UE::Insights::TestOptimizationIssue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Common/TimeUtils.cpp, строка 845 · function

```
UE_ENABLE_OPTIMIZATION_SHIP UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::TestOptimizationIssue()
```

AST · строки 845–853

```
847 Объявляет — constexpr double Ns = 0.000000001;
848 Объявляет — int32 D1 = GetNumDigits(Ns);
849 Объявляет — int32 D2 = GetNumDigitsOptDisabled(Ns);
851 Вызывает ensure(D1 == 9)
852 Вызывает ensure(D1 == D2)
```

<a id="sym-983273"></a>

## UE::Insights::FFilterConfigurator::FFilterConfigurator

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfigurator.cpp, строка 12 · function

```
UE::Insights::FFilterConfigurator::FFilterConfigurator()
```

AST · строки 12–17

```
14 Записывает в RootNode значение MakeShared<FFilterConfiguratorNode>(true)
15 Записывает в AvailableFilters значение MakeShared<TArray<TSharedPtr<FFilter>>>()
16 Вызывает RootNode->SetAvailableFilters(AvailableFilters)
```

<a id="sym-983274"></a>

## UE::Insights::FFilterConfigurator::~FFilterConfigurator

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfigurator.cpp, строка 21 · function

```
UE::Insights::FFilterConfigurator::~FFilterConfigurator()
```

Передаёт управление OnDestroyedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает OnDestroyedEvent.Broadcast()
```

<a id="sym-983275"></a>

## UE::Insights::FFilterConfigurator::FFilterConfigurator

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfigurator.cpp, строка 28 · function

```
UE::Insights::FFilterConfigurator::FFilterConfigurator(const FFilterConfigurator & Other)
```

AST · строки 28–31

```
30 Записывает в *this значение Other
```

<a id="sym-983276"></a>

## UE::Insights::FFilterConfigurator::operator =

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfigurator.cpp, строка 35 · function

```
FFilterConfigurator & UE::Insights::FFilterConfigurator::operator =(const FFilterConfigurator & Other)
```

Границы Ctags · строки 35–53

```
37 Если (*this == Other)
39   Возвращает *this
42 Записывает в RootNode значение FFilterConfiguratorNode::DeepCopy(*Other.RootNode)
44 Записывает в AvailableFilters значение Other.AvailableFilters
45 Записывает в OnDestroyedEvent значение Other.OnDestroyedEvent
47 Вызывает ComputeUsedKeys()
48 Вызывает RootNode->ProcessFilter()
50 Вызывает OnChangesCommittedEvent.Broadcast()
52 Возвращает *this
```

<a id="sym-983277"></a>

## UE::Insights::FFilterConfigurator::operator ==

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfigurator.cpp, строка 57 · function

```
bool UE::Insights::FFilterConfigurator::operator ==(const FFilterConfigurator & Other) const
```

AST · строки 57–67

```
59 Объявляет — bool bIsEqual = AvailableFilters.Get() == Other.AvailableFilters.Get();
60 Обновляет bIsEqual операцией &= с RootNode.IsValid() == Other.RootNode.IsValid()
61 Если (RootNode.IsValid() && Other.RootNode.IsValid())
63   Обновляет bIsEqual операцией &= с *RootNode == *Other.RootNode
66 Возвращает bIsEqual
```

<a id="sym-983278"></a>

## UE::Insights::FFilterConfigurator::ApplyFilters

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfigurator.cpp, строка 71 · function

```
bool UE::Insights::FFilterConfigurator::ApplyFilters(const FBaseFilterContext & Context) const
```

Возвращает результат RootNode->ApplyFilters с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает RootNode->ApplyFilters(Context)
```

<a id="sym-983279"></a>

## UE::Insights::FFilterConfigurator::IsKeyUsed

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfigurator.cpp, строка 78 · function

```
bool UE::Insights::FFilterConfigurator::IsKeyUsed(int32 Key) const
```

Возвращает результат KeysUsed.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает KeysUsed.Contains(Key)
```

<a id="sym-983280"></a>

## UE::Insights::FFilterConfigurator::ComputeUsedKeys

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfigurator.cpp, строка 85 · function

```
void UE::Insights::FFilterConfigurator::ComputeUsedKeys()
```

AST · строки 85–89

```
87 Вызывает KeysUsed.Reset()
88 Вызывает RootNode->GetUsedKeys(KeysUsed)
```

<a id="sym-983281"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 14 · function

```
UE::Insights::INSIGHTS_IMPLEMENT_RTTI(FFilterConfiguratorNode)
```

Границы Ctags · строки 14–27

```
21 Если (bInIsGroup)
23   Записывает в SelectedFilterGroupOperator значение GetFilterGroupOperators()[0]
26 Записывает в AvailableFilterOperators значение MakeShared<TArray<TSharedPtr<IFilterOperator>>>()
```

<a id="sym-983282"></a>

## UE::Insights::FFilterConfiguratorNode::DeepCopy

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 31 · function

```
TSharedRef<FFilterConfiguratorNode> UE::Insights::FFilterConfiguratorNode::DeepCopy(const FFilterConfiguratorNode & InSourceNode)
```

AST · строки 31–61

```
33 Объявляет — TSharedRef<FFilterConfiguratorNode> NodeCopyPtr = MakeShared<FFilterConfiguratorNode>(InSourceNode.IsGroup());
34 Объявляет — FFilterConfiguratorNode& NodeCopy = *NodeCopyPtr;
36 Записывает в NodeCopy.AvailableFilters значение InSourceNode.AvailableFilters
37 Записывает в NodeCopy.AvailableFilterOperators значение InSourceNode.AvailableFilterOperators
38 Записывает в NodeCopy.SelectedFilter значение InSourceNode.SelectedFilter
39 Записывает в NodeCopy.SelectedFilterGroupOperator значение InSourceNode.SelectedFilterGroupOperator
40 Записывает в NodeCopy.TextBoxValue значение InSourceNode.TextBoxValue
42 Вызывает NodeCopy.SetExpansion(InSourceNode.IsExpanded())
44 Если (InSourceNode.IsGroup())
46   Вызывает check(NodeCopy.IsGroup())
47   Вызывает NodeCopy.ClearChildren(InSourceNode.GetChildrenCount())
48   Перебор — for (FBaseTreeNodePtr Child : InSourceNode.GetChildren())
50     Вызывает check(Child.IsValid() && Child->Is<FFilterConfiguratorNode>())
51     Объявляет — TSharedPtr<FFilterConfiguratorNode> ChildCopy = FFilterConfiguratorNode::DeepCopy(Child->As<FFilterConfiguratorNode>());
52     Вызывает NodeCopy.AddChildAndSetParent(ChildCopy)
55 Иначе
57   Записывает в NodeCopy.FilterState значение InSourceNode.FilterState->DeepCopy()
60 Возвращает NodeCopyPtr
```

<a id="sym-983283"></a>

## UE::Insights::FFilterConfiguratorNode::operator ==

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 65 · function

```
bool UE::Insights::FFilterConfiguratorNode::operator ==(const FFilterConfiguratorNode & Other) const
```

AST · строки 65–100

```
67 Объявляет — bool bIsEqual = true;
69 Если (!IsGroup())
71   Вызывает check(FilterState.IsValid())
72   Вызывает check(Other.FilterState.IsValid())
74   Если (FilterState->GetTypeName() == Other.FilterState->GetTypeName())
76     Обновляет bIsEqual операцией &= с FilterState->Equals(*Other.FilterState)
78   Иначе
80     Возвращает false
84 Обновляет bIsEqual операцией &= с AvailableFilters.Get() == Other.AvailableFilters.Get()
85 Обновляет bIsEqual операцией &= с SelectedFilter.Get() == Other.SelectedFilter.Get()
86 Обновляет bIsEqual операцией &= с SelectedFilterGroupOperator.Get() == Other.SelectedFilterGroupOperator.Get()
87 Обновляет bIsEqual операцией &= с TextBoxValue == Other.TextBoxValue
88 Обновляет bIsEqual операцией &= с GetChildrenCount() == Other.GetChildrenCount()
90 Если (bIsEqual)
92   Объявляет — const int32 Count = GetChildrenCount();
93   Цикл — for (int32 Index = 0; Index < Count; ++Index)
95     Обновляет bIsEqual операцией &= с *StaticCastSharedPtr<FFilterConfiguratorNode>(GetChildren()[Index]) == *StaticCastSharedPtr<FFilterConfiguratorNode>(Other.GetChildren()[Index])
99 Возвращает bIsEqual
```

<a id="sym-983284"></a>

## UE::Insights::FFilterConfiguratorNode::GetFilterGroupOperators

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 104 · function

```
const TArray<TSharedPtr<FFilterGroupOperator>> & UE::Insights::FFilterConfiguratorNode::GetFilterGroupOperators() const
```

Границы Ctags · строки 104–107

```
106 Возвращает FFilterService::Get()->GetFilterGroupOperators()
```

<a id="sym-983285"></a>

## UE::Insights::FFilterConfiguratorNode::SetAvailableFilters

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 111 · function

```
void UE::Insights::FFilterConfiguratorNode::SetAvailableFilters(TSharedPtr<TArray<TSharedPtr<FFilter>>> InAvailableFilters)
```

AST · строки 111–119

```
113 Записывает в AvailableFilters значение InAvailableFilters
115 Если (AvailableFilters.IsValid() && AvailableFilters->Num() > 0)
117   Вызывает SetSelectedFilter(AvailableFilters->GetData()[0])
```

<a id="sym-983286"></a>

## UE::Insights::FFilterConfiguratorNode::SetSelectedFilter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 123 · function

```
void UE::Insights::FFilterConfiguratorNode::SetSelectedFilter(TSharedPtr<FFilter> InSelectedFilter)
```

AST · строки 123–147

```
125 Если (SelectedFilter.Get() == InSelectedFilter.Get())
127   Завершает вызов без значения
130 Вызывает TextBoxValue.Empty()
131 Записывает в SelectedFilter значение InSelectedFilter
132 Вызывает check(SelectedFilter.IsValid())
134 Записывает в FilterState значение SelectedFilter->BuildFilterState()
136 Если (SelectedFilter->GetSupportedOperators()->Num() > 0)
138   Вызывает SetSelectedFilterOperator(SelectedFilter->GetSupportedOperators()->GetData()[0])
140   Вызывает AvailableFilterOperators->Empty()
141   Объявляет — SupportedOperatorsArrayConstPtr AvailableOperators = InSelectedFilter->GetSupportedOperators();
142   Перебор — for (auto& FilterOperator : *AvailableOperators)
144     Вызывает AvailableFilterOperators->Add(FilterOperator)
```

<a id="sym-983287"></a>

## UE::Insights::FFilterConfiguratorNode::ProcessFilter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 151 · function

```
void UE::Insights::FFilterConfiguratorNode::ProcessFilter()
```

AST · строки 151–170

```
153 Если (IsGroup())
155   Объявляет — TArray<FBaseTreeNodePtr>& ChildArray = GetChildrenMutable();
156   Перебор — for (FBaseTreeNodePtr& Child : ChildArray)
158     Объявляет — FFilterConfiguratorNodePtr CastedChild = StaticCastSharedPtr<FFilterConfiguratorNode>(Child);
159     Вызывает CastedChild->ProcessFilter()
162 Иначе
164   Если (FilterState.IsValid())
166     Вызывает FilterState->SetFilterValue(TextBoxValue)
167     Вызывает FilterState->Update()
```

<a id="sym-983288"></a>

## UE::Insights::FFilterConfiguratorNode::GetUsedKeys

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 174 · function

```
void UE::Insights::FFilterConfiguratorNode::GetUsedKeys(TSet<int32> & KeysUsed) const
```

AST · строки 174–188

```
176 Если (IsGroup())
178   Объявляет — auto& ChildrenArr = GetChildren();
179   Цикл — for (int Index = 0; Index < ChildrenArr.Num(); ++Index)
181     Вызывает ((FFilterConfiguratorNode*)ChildrenArr[Index].Get())->GetUsedKeys(KeysUsed)
184 Иначе
186   Вызывает KeysUsed.Add(SelectedFilter->GetKey())
```

<a id="sym-983289"></a>

## UE::Insights::FFilterConfiguratorNode::ApplyFilters

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 192 · function

```
bool UE::Insights::FFilterConfiguratorNode::ApplyFilters(const FBaseFilterContext & Context) const
```

AST · строки 192–226

```
194 Если (IsGroup())
196   Выбор ветви — switch (SelectedFilterGroupOperator->GetType())
198     Ветка EFilterGroupOperator::And
200       Объявляет — bool Ret = true;
201       Объявляет — auto& ChildrenArr = GetChildren();
202       Цикл — for (int Index = 0; Index < ChildrenArr.Num() && Ret; ++Index)
204         Обновляет Ret операцией &= с ((FFilterConfiguratorNode*)ChildrenArr[Index].Get())->ApplyFilters(Context)
206       Возвращает Ret
208     Ветка EFilterGroupOperator::Or
210       Объявляет — bool Ret = false;
211       Объявляет — auto& ChildrenArr = GetChildren();
212       Цикл — for (int Index = 0; Index < ChildrenArr.Num() && !Ret; ++Index)
214         Обновляет Ret операцией |= с ((FFilterConfiguratorNode*)ChildrenArr[Index].Get())->ApplyFilters(Context)
216       Возвращает Ret
218     Ветка default
219       Возвращает false
222 Иначе
224   Возвращает FilterState->ApplyFilter(Context)
```

<a id="sym-983290"></a>

## UE::Insights::FFilterConfiguratorNode::Update

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 230 · function

```
void UE::Insights::FFilterConfiguratorNode::Update()
```

AST · строки 230–248

```
232 Если (IsGroup())
234   Объявляет — TArray<FBaseTreeNodePtr>& ChildArray = GetChildrenMutable();
235   Перебор — for (FBaseTreeNodePtr& Child : ChildArray)
237     Объявляет — FFilterConfiguratorNodePtr CastedChild = StaticCastSharedPtr<FFilterConfiguratorNode>(Child);
238     Вызывает CastedChild->Update()
241 Иначе
243   Если (FilterState.IsValid())
245     Вызывает FilterState->Update()
```

<a id="sym-983291"></a>

## UE::Insights::FFilterConfiguratorNode::SetTextBoxValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 252 · function

```
void UE::Insights::FFilterConfiguratorNode::SetTextBoxValue(const FString & InValue)
```

Выполняет присваивание TextBoxValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–255

```
254 Записывает в TextBoxValue значение InValue
```

<a id="sym-983292"></a>

## UE::Insights::FFilterConfiguratorNode::SetSelectedFilterOperator

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 259 · function

```
void UE::Insights::FFilterConfiguratorNode::SetSelectedFilterOperator(TSharedPtr<IFilterOperator> InSelectedFilterOperator)
```

AST · строки 259–265

```
261 Если (FilterState.IsValid())
263   Вызывает FilterState->SetSelectedOperator(InSelectedFilterOperator)
```

<a id="sym-983293"></a>

## UE::Insights::FFilterConfiguratorNode::GetSelectedFilterOperator

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.cpp, строка 269 · function

```
TSharedPtr<const IFilterOperator> UE::Insights::FFilterConfiguratorNode::GetSelectedFilterOperator() const
```

AST · строки 269–277

```
271 Если (FilterState.IsValid())
273   Возвращает FilterState->GetSelectedOperator()
276 Возвращает nullptr
```

<a id="sym-983294"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 21 · function

```
FFilterState UE::Insights::INSIGHTS_IMPLEMENT_RTTI(FFilter)
```

Границы Ctags · строки 21–55

```
30 Записывает в DoubleOperators значение MakeShared<TArray<TSharedPtr<IFilterOperator>>>()
31 Вызывает DoubleOperators->Add(MakeShared<FFilterOperator<double>>(EFilterOperator::Eq, TEXT("="), std::equal_to<>()))
32 Вызывает DoubleOperators->Add(MakeShared<FFilterOperator<double>>(EFilterOperator::NotEq, TEXT("!="), std::not_equal_to<>()))
33 Вызывает DoubleOperators->Add(MakeShared<FFilterOperator<double>>(EFilterOperator::Lt, TEXT("<"), std::less<>{}))
34 Вызывает DoubleOperators->Add(MakeShared<FFilterOperator<double>>(EFilterOperator::Lte, TEXT("\u2264"), std::less_equal<>()))
35 Вызывает DoubleOperators->Add(MakeShared<FFilterOperator<double>>(EFilterOperator::Gt, TEXT(">"), std::greater<>()))
36 Вызывает DoubleOperators->Add(MakeShared<FFilterOperator<double>>(EFilterOperator::Gte, TEXT("\u2265"), std::greater_equal<>()))
38 Записывает в IntegerOperators значение MakeShared<TArray<TSharedPtr<IFilterOperator>>>()
39 Вызывает IntegerOperators->Add(MakeShared<FFilterOperator<int64>>(EFilterOperator::Eq, TEXT("="), std::equal_to<>()))
40 Вызывает IntegerOperators->Add(MakeShared<FFilterOperator<int64>>(EFilterOperator::NotEq, TEXT("!="), std::not_equal_to<>()))
41 Вызывает IntegerOperators->Add(MakeShared<FFilterOperator<int64>>(EFilterOperator::Lt, TEXT("<"), std::less<>{}))
42 Вызывает IntegerOperators->Add(MakeShared<FFilterOperator<int64>>(EFilterOperator::Lte, TEXT("\u2264"), std::less_equal<>()))
43 Вызывает IntegerOperators->Add(MakeShared<FFilterOperator<int64>>(EFilterOperator::Eq, TEXT("="), std::equal_to<>()))
44 Вызывает IntegerOperators->Add(MakeShared<FFilterOperator<int64>>(EFilterOperator::Gt, TEXT(">"), std::greater<>()))
45 Вызывает IntegerOperators->Add(MakeShared<FFilterOperator<int64>>(EFilterOperator::Gte, TEXT("\u2265"), std::greater_equal<>()))
47 Записывает в StringOperators значение MakeShared<TArray<TSharedPtr<IFilterOperator>>>()
48 Вызывает StringOperators->Add(MakeShared<FFilterOperator<FStringView>>(EFilterOperator::Eq, TEXT("IS"), [](FStringView lhs, FStringView rhs) { return lhs.Equals(rhs, ESearchCase::IgnoreCase); }))
49 Вызывает StringOperators->Add(MakeShared<FFilterOperator<FStringView>>(EFilterOperator::NotEq, TEXT("IS NOT"), [](FStringView lhs, FStringView rhs) { return !lhs.Equals(rhs, ESearchCase::IgnoreCase); }))
50 Вызывает StringOperators->Add(MakeShared<FFilterOperator<FStringView>>(EFilterOperator::Contains, TEXT("CONTAINS"), [](FStringView lhs, FStringView rhs) { return lhs.Contains(rhs, ESearchCase::IgnoreCase); }))
51 Вызывает StringOperators->Add(MakeShared<FFilterOperator<FStringView>>(EFilterOperator::NotContains, TEXT("NOT CONTAINS"), [](FStringView lhs, FStringView rhs) { return !lhs.Contains(rhs, ESearchCase::IgnoreCase); }))
53 Вызывает FilterGroupOperators.Add(MakeShared<FFilterGroupOperator>(EFilterGroupOperator::And, LOCTEXT("AllOf", "All Of (AND)"), LOCTEXT("AllOfDesc", "All of the children must be true for the group to return true. Equivalent to an AND operation.")))
54 Вызывает FilterGroupOperators.Add(MakeShared<FFilterGroupOperator>(EFilterGroupOperator::Or, LOCTEXT("AnyOf", "Any Of (OR)"), LOCTEXT("AnyOfDesc", "Any of the children must be true for the group to return true. Equivalent to an OR operation.")))
```

<a id="sym-983295"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_RTTI::__anon43e96ac20102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 48 · function

```
UE::Insights::INSIGHTS_IMPLEMENT_RTTI::__anon43e96ac20102(FStringView lhs, FStringView rhs)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает lhs.Equals(rhs, ESearchCase::IgnoreCase)
```

<a id="sym-983296"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_RTTI::__anon43e96ac20202

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 49 · function

```
UE::Insights::INSIGHTS_IMPLEMENT_RTTI::__anon43e96ac20202(FStringView lhs, FStringView rhs)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Возвращает !lhs.Equals(rhs, ESearchCase::IgnoreCase)
```

<a id="sym-983297"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_RTTI::__anon43e96ac20302

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 50 · function

```
UE::Insights::INSIGHTS_IMPLEMENT_RTTI::__anon43e96ac20302(FStringView lhs, FStringView rhs)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает lhs.Contains(rhs, ESearchCase::IgnoreCase)
```

<a id="sym-983298"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_RTTI::__anon43e96ac20402

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 51 · function

```
UE::Insights::INSIGHTS_IMPLEMENT_RTTI::__anon43e96ac20402(FStringView lhs, FStringView rhs)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает !lhs.Contains(rhs, ESearchCase::IgnoreCase)
```

<a id="sym-983299"></a>

## UE::Insights::FFilterStorage::~FFilterStorage

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 59 · function

```
UE::Insights::FFilterStorage::~FFilterStorage()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-983300"></a>

## UE::Insights::FFilterService::Initialize

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 73 · function

```
void UE::Insights::FFilterService::Initialize()
```

AST · строки 73–77

```
75 Вызывает check(!Instance.IsValid())
76 Записывает в Instance значение MakeShared<FFilterService>()
```

<a id="sym-983301"></a>

## UE::Insights::FFilterService::Shutdown

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 81 · function

```
void UE::Insights::FFilterService::Shutdown()
```

Выполняет присваивание Instance из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в Instance значение nullptr
```

<a id="sym-983302"></a>

## UE::Insights::FFilterService::FFilterService

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 88 · function

```
UE::Insights::FFilterService::FFilterService()
```

Передаёт управление RegisterTabSpawner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает RegisterTabSpawner()
```

<a id="sym-983303"></a>

## UE::Insights::FFilterService::~FFilterService

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 95 · function

```
UE::Insights::FFilterService::~FFilterService()
```

Передаёт управление UnregisterTabSpawner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает UnregisterTabSpawner()
```

<a id="sym-983304"></a>

## UE::Insights::FFilterService::CreateFilterConfiguratorWidget

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 102 · function

```
TSharedPtr<SWidget> UE::Insights::FFilterService::CreateFilterConfiguratorWidget(TSharedPtr<FFilterConfigurator> FilterConfiguratorViewModel,TWeakPtr<SWidget> ParentWidget)
```

AST · строки 102–113

```
104 Вызывает SAssignNew(PendingWidget, SAdvancedFilter, FilterConfiguratorViewModel)
105 Записывает в PendingParentWidget значение ParentWidget
107 Если (FGlobalTabmanager::Get()->HasTabSpawner(FilterConfiguratorTabId))
109   Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FilterConfiguratorTabId)
112 Возвращает PendingWidget
```

<a id="sym-983305"></a>

## UE::Insights::FFilterService::SpawnTab

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 117 · function

```
TSharedRef<SDockTab> UE::Insights::FFilterService::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 117–142

```
119 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
122 Объявляет — TSharedPtr<SWidget> ParentWidget = PendingParentWidget.Pin();
123 Объявляет — const TSharedPtr<SWindow>& OwnerWindow = Args.GetOwnerWindow();
124 Если (OwnerWindow.IsValid() && ParentWidget.IsValid() && OwnerWindow != FSlateApplication::Get().FindWidgetWindow(ParentWidget.ToSharedRef()))
126   Объявляет — TSharedPtr<SWindow> TopmostAncestor = OwnerWindow->GetTopmostAncestor();
127   Если (TopmostAncestor != OwnerWindow)
129     Объявляет — const FVector2D DPIProbePoint = TopmostAncestor->GetPositionInScreen() + FVector2D(10.0, 10.0);
130     Объявляет — const float LocalDPIScaleFactor = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(static_cast<float>(DPIProbePoint.X), static_cast<float>(DPIProbePoint.Y));
131     Вызывает OwnerWindow->Resize(FVector2D(600 * LocalDPIScaleFactor, 400 * LocalDPIScaleFactor))
135 Вызывает check(PendingWidget.IsValid())
136 Вызывает DockTab->SetContent(PendingWidget.ToSharedRef())
137 Вызывает PendingWidget->SetParentTab(DockTab)
139 Записывает в PendingWidget значение nullptr
140 Записывает в PendingParentWidget значение nullptr
141 Возвращает DockTab
```

<a id="sym-983306"></a>

## UE::Insights::FFilterService::RegisterTabSpawner

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 146 · function

```
void UE::Insights::FFilterService::RegisterTabSpawner()
```

AST · строки 146–153

```
148 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FilterConfiguratorTabId, FOnSpawnTab::CreateRaw(this, &FFilterService::SpawnTab)) .SetDisplayName(LOCTEXT("FilterConfiguratorTabTitle", "Filter Configurator")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.ClassicFilterConfig"));
```

<a id="sym-983307"></a>

## UE::Insights::FFilterService::UnregisterTabSpawner

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 157 · function

```
void UE::Insights::FFilterService::UnregisterTabSpawner()
```

AST · строки 157–160

```
159 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FilterConfiguratorTabId)
```

<a id="sym-983308"></a>

## UE::Insights::FFilterState::SetFilterValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 166 · function

```
void UE::Insights::FFilterState::SetFilterValue(FString InTextValue)
```

AST · строки 166–226

```
168 Если (InTextValue.IsEmpty())
170   Записывает в FilterValue значение FFilterContext::ContextData()
173 Выбор ветви — switch (Filter->GetDataType())
175   Ветка EFilterDataType::Double
177     Если (Filter->GetConverter().IsValid())
179       Объявляет — double Value = 0.0;
180       Объявляет — FText Errors;
181       Объявляет — bool Result = Filter->GetConverter()->Convert(InTextValue, Value, Errors);
182       Вызывает FilterValue.Set<double>(Result ? Value : 0.0)
184     Иначе
186       Вызывает FilterValue.Set<double>(FCString::Atod(*InTextValue))
188     Выходит из ближайшего цикла или switch — break;
190   Ветка EFilterDataType::Int64
192     Если (Filter->GetConverter().IsValid())
194       Объявляет — int64 Value = 0;
195       Объявляет — FText Errors;
196       Объявляет — bool Result = Filter->GetConverter()->Convert(InTextValue, Value, Errors);
197       Вызывает FilterValue.Set<int64>(Result ? Value : 0)
199     Иначе
201       Если (InTextValue.Contains(TEXT("x")))
203         Вызывает FilterValue.Set<int64>((int64)FParse::HexNumber64(*InTextValue))
205       Иначе
207         Вызывает FilterValue.Set<int64>(FCString::Atoi64(*InTextValue))
210     Выходит из ближайшего цикла или switch — break;
212   Ветка EFilterDataType::String
214     Вызывает FilterValue.Set<FString>(InTextValue)
215     Выходит из ближайшего цикла или switch — break;
217   Ветка EFilterDataType::StringInt64Pair
219     Вызывает checkf(Filter->GetConverter().IsValid(), TEXT("StringToInt64Pair filters must have a converter set"))
220     Объявляет — int64 Value = 0;
221     Объявляет — FText Errors;
222     Объявляет — bool Result = Filter->GetConverter()->Convert(InTextValue, Value, Errors);
223     Вызывает FilterValue.Set<int64>(Result ? Value : -1)
```

<a id="sym-983309"></a>

## UE::Insights::FFilterState::ApplyFilter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 230 · function

```
bool UE::Insights::FFilterState::ApplyFilter(const FBaseFilterContext & Context) const
```

AST · строки 230–269

```
232 Если (!Context.HasData(Filter->GetKey()))
235   Возвращает Context.GetDefaultReturnValue()
238 Объявляет — bool Ret = true;
240 Выбор ветви — switch (Filter->GetDataType())
242   Ветка EFilterDataType::Double
244     Объявляет — FFilterOperator<double>* Operator = (FFilterOperator<double>*) SelectedOperator.Get();
245     Объявляет — double Value = Context.GetDataAsDouble(Filter->GetKey());
246     Записывает в Ret значение Operator->Apply(Value, FilterValue.Get<double>())
247     Выходит из ближайшего цикла или switch — break;
249   Ветка EFilterDataType::Int64
250   Ветка EFilterDataType::StringInt64Pair
252     Объявляет — FFilterOperator<int64>* Operator = (FFilterOperator<int64>*) SelectedOperator.Get();
253     Объявляет — int64 Value = Context.GetDataAsInt64(Filter->GetKey());
254     Записывает в Ret значение Operator->Apply(Value, FilterValue.Get<int64>())
255     Выходит из ближайшего цикла или switch — break;
257   Ветка EFilterDataType::String
259     Объявляет — FFilterOperator<FStringView>* Operator = (FFilterOperator<FStringView>*) SelectedOperator.Get();
260     Объявляет — const FString& Value = Context.GetDataAsString(Filter->GetKey());
261     Записывает в Ret значение Operator->Apply(Value, FilterValue.Get<FString>())
262     Выходит из ближайшего цикла или switch — break;
264   Ветка default
265     Выходит из ближайшего цикла или switch — break;
268 Возвращает Ret
```

<a id="sym-983310"></a>

## UE::Insights::FFilterState::Equals

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 273 · function

```
bool UE::Insights::FFilterState::Equals(const FFilterState & Other) const
```

AST · строки 273–276

```
275 Возвращает SelectedOperator == Other.GetSelectedOperator()
```

<a id="sym-983311"></a>

## UE::Insights::FFilterState::DeepCopy

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 280 · function

```
TSharedRef<FFilterState> UE::Insights::FFilterState::DeepCopy() const
```

AST · строки 280–283

```
282 Возвращает MakeShared<FFilterState>(*this)
```

<a id="sym-983312"></a>

## UE::Insights::FFilterWithSuggestionsValueConverter::GetTooltipText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 289 · function

```
FText UE::Insights::FFilterWithSuggestionsValueConverter::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "FilterWithSuggestionsValueConverterTooltip", "Enter the value to search for. This field has auto-complete. Start typing or press the arrow down or arrow up key to see options.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает LOCTEXT("FilterWithSuggestionsValueConverterTooltip", "Enter the value to search for. This field has auto-complete. Start typing or press the arrow down or arrow up key to see options.")
```

<a id="sym-983313"></a>

## UE::Insights::FFilterWithSuggestionsValueConverter::GetHintText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/Filters.cpp, строка 296 · function

```
FText UE::Insights::FFilterWithSuggestionsValueConverter::GetHintText() const
```

Возвращает результат LOCTEXT с аргументами "FilterWithSuggestionsValueConverterHint", "Start typing or press arrow down or up to see options.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает LOCTEXT("FilterWithSuggestionsValueConverterHint", "Start typing or press arrow down or up to see options.")
```

<a id="sym-983314"></a>

## UE::Insights::FTimeFilterValueConverter::Convert

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/TimeFilterValueConverter.cpp, строка 15 · function

```
bool UE::Insights::FTimeFilterValueConverter::Convert(const FString & Input,double & Output,FText & OutError) const
```

AST · строки 15–85

```
17 Объявляет — FString TrimmedInput = Input.TrimStartAndEnd();
18 Объявляет — int Index = 0;
19 Цикл — for (; Index < TrimmedInput.Len(); ++Index)
21   Объявляет — TCHAR Character = TrimmedInput[Index];
22   Если (!TChar<TCHAR>::IsDigit(Character) && !(Character == '.'))
24     Выходит из ближайшего цикла или switch — break;
28 Объявляет — FString Value = TrimmedInput.Left(Index);
29 Если (!Value.IsNumeric())
31   Записывает в OutError значение LOCTEXT("InvalidValue", "Invalid value!")
33 Записывает в Output значение FCString::Atod(*Value)
35 Объявляет — FString Unit = TrimmedInput.RightChop(Index);
36 Вызывает Unit.TrimStartAndEndInline()
37 Если (Unit.Len() == 0)
40   Записывает в Unit значение TEXT("s")
43 Если (Unit.Compare(TEXT("ps"), ESearchCase::IgnoreCase) == 0)
45   Обновляет Output операцией *= с 1.e-12f
46   Возвращает true
48 Иначе
48   Если (Unit.Compare(TEXT("ns"), ESearchCase::IgnoreCase) == 0)
50     Обновляет Output операцией *= с 1.e-9f
51     Возвращает true
53   Иначе
53     Если (Unit.Compare(TEXT("µs"), ESearchCase::IgnoreCase) == 0 || Unit.Compare(TEXT("us"), ESearchCase::IgnoreCase) == 0)
55       Обновляет Output операцией *= с 1.e-6f
56       Возвращает true
58     Иначе
58       Если (Unit.Compare(TEXT("ms"), ESearchCase::IgnoreCase) == 0)
60         Обновляет Output операцией *= с 1.e-3f
61         Возвращает true
63       Иначе
63         Если (Unit.Compare(TEXT("s"), ESearchCase::IgnoreCase) == 0)
65           Возвращает true
67         Иначе
67           Если (Unit.Compare(TEXT("m"), ESearchCase::IgnoreCase) == 0)
69             Обновляет Output операцией *= с 60
70             Возвращает true
72           Иначе
72             Если (Unit.Compare(TEXT("h"), ESearchCase::IgnoreCase) == 0)
74               Обновляет Output операцией *= с 60 * 60
75               Возвращает true
77             Иначе
77               Если (Unit.Compare(TEXT("d"), ESearchCase::IgnoreCase) == 0)
79                 Обновляет Output операцией *= с 60 * 60 * 24
80                 Возвращает true
83 Записывает в OutError значение LOCTEXT("InvalidUnit", "Invalid unit! Can be one of: ps,ns,µs/us,ms,s,m,d.")
84 Возвращает false
```

<a id="sym-983315"></a>

## UE::Insights::FTimeFilterValueConverter::GetTooltipText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/TimeFilterValueConverter.cpp, строка 89 · function

```
FText UE::Insights::FTimeFilterValueConverter::GetTooltipText() const
```

AST · строки 89–92

```
91 Возвращает LOCTEXT("FTimeFilterValueConverterTooltip", "Enter a time value as a floating point number followed by an optional unit (ps,ns,µs/us,ms,s,m,d).\nThe default unit is \"s\" (seconds).")
```

<a id="sym-983316"></a>

## UE::Insights::FTimeFilterValueConverter::GetHintText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/ViewModels/TimeFilterValueConverter.cpp, строка 96 · function

```
FText UE::Insights::FTimeFilterValueConverter::GetHintText() const
```

AST · строки 96–100

```
99 Возвращает FText::FromString(TEXT("1.5s"))
```

<a id="sym-983317"></a>

## UE::Insights::SAdvancedFilter::SAdvancedFilter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SAdvancedFilter.cpp, строка 28 · function

```
UE::Insights::SAdvancedFilter::SAdvancedFilter()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-983318"></a>

## UE::Insights::SAdvancedFilter::~SAdvancedFilter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SAdvancedFilter.cpp, строка 34 · function

```
UE::Insights::SAdvancedFilter::~SAdvancedFilter()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-983319"></a>

## UE::Insights::SAdvancedFilter::InitCommandList

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SAdvancedFilter.cpp, строка 40 · function

```
void UE::Insights::SAdvancedFilter::InitCommandList()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-983320"></a>

## UE::Insights::SAdvancedFilter::Construct

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SAdvancedFilter.cpp, строка 48 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SAdvancedFilter::Construct(const FArguments & InArgs,TSharedPtr<FFilterConfigurator> InFilterConfiguratorViewModel)
```

AST · строки 48–121

```
50 Записывает в FilterConfiguratorViewModel значение MakeShared<FFilterConfigurator>(*InFilterConfiguratorViewModel)
52 Операция — ChildSlot [ SNew(SVerticalBox) // Tree view + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(FilterConfigurator, SFilterConfigurator, FilterConfiguratorViewModel) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 4.0f, 4.0f, 4.0f) .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Bottom) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .Text(LOCTEXT("OK", "OK")) .ToolTipText(LOCTEXT("OKDesc", "Apply the changes to the filters.")) .OnClicked(this, &SAdvancedFilter::OK_OnClicked) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .ToolTipText(LOCTEXT("CancelDesc", "Cancel the changes to the filter.")) .OnClicked(this, &SAdvancedFilter::Cancel_OnClicked) ] ] ]
99 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
100 Операция — ColumnArgs .ColumnId(TEXT("Filter")) .DefaultLabel(LOCTEXT("FilterColumnHeader", "Filter")) .HAlignHeader(HAlign_Fill) .VAlignHeader(VAlign_Fill) .HeaderContentPadding(FMargin(2.0f)) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .HeaderContent() [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FilterColumnHeader", "Filter")) ] ]
119 Записывает в OnViewModelDestroyedHandle значение InFilterConfiguratorViewModel->GetOnDestroyedEvent().AddSP(this, &SAdvancedFilter::RequestClose)
120 Записывает в OriginalFilterConfiguratorViewModel значение InFilterConfiguratorViewModel
```

<a id="sym-983321"></a>

## UE::Insights::SAdvancedFilter::OK_OnClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SAdvancedFilter.cpp, строка 127 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::Insights::SAdvancedFilter::OK_OnClicked()
```

AST · строки 127–138

```
129 Объявляет — TSharedPtr<FFilterConfigurator> OriginalFilterVM = OriginalFilterConfiguratorViewModel.Pin();
130 Если (OriginalFilterVM.IsValid())
132   Записывает в *OriginalFilterVM значение *FilterConfiguratorViewModel
135 Вызывает RequestClose()
137 Возвращает FReply::Handled()
```

<a id="sym-983322"></a>

## UE::Insights::SAdvancedFilter::Cancel_OnClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SAdvancedFilter.cpp, строка 142 · function

```
FReply UE::Insights::SAdvancedFilter::Cancel_OnClicked()
```

AST · строки 142–147

```
144 Вызывает RequestClose()
146 Возвращает FReply::Handled()
```

<a id="sym-983323"></a>

## UE::Insights::SAdvancedFilter::RequestClose

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SAdvancedFilter.cpp, строка 151 · function

```
void UE::Insights::SAdvancedFilter::RequestClose()
```

AST · строки 151–165

```
153 Объявляет — TSharedPtr<SDockTab> ParentTabSharedPtr = ParentTab.Pin();
154 Если (ParentTabSharedPtr.IsValid())
156   Вызывает ParentTabSharedPtr->RequestCloseTab()
157   Вызывает ParentTabSharedPtr.Reset()
160 Объявляет — TSharedPtr<FFilterConfigurator> OriginalFilterVM = OriginalFilterConfiguratorViewModel.Pin();
161 Если (OriginalFilterVM.IsValid())
163   Вызывает OriginalFilterVM->GetOnDestroyedEvent().Remove(OnViewModelDestroyedHandle)
```

<a id="sym-983324"></a>

## UE::Insights::SFilterConfigurator::SFilterConfigurator

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfigurator.cpp, строка 28 · function

```
UE::Insights::SFilterConfigurator::SFilterConfigurator()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-983325"></a>

## UE::Insights::SFilterConfigurator::~SFilterConfigurator

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfigurator.cpp, строка 34 · function

```
UE::Insights::SFilterConfigurator::~SFilterConfigurator()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-983326"></a>

## UE::Insights::SFilterConfigurator::InitCommandList

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfigurator.cpp, строка 40 · function

```
void UE::Insights::SFilterConfigurator::InitCommandList()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-983327"></a>

## UE::Insights::SFilterConfigurator::Construct

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfigurator.cpp, строка 48 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SFilterConfigurator::Construct(const FArguments & InArgs,TSharedPtr<FFilterConfigurator> InFilterConfiguratorViewModel)
```

AST · строки 48–104

```
50 Операция — ChildSlot [ SNew(SVerticalBox) // Tree view + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .HAlign(HAlign_Fill) .Padding(0.0f) [ SAssignNew(TreeView, STreeView<FFilterConfiguratorNodePtr>) .SelectionMode(ESelectionMode::None) .TreeItemsSource(&GroupNodes) .OnGetChildren(this, &SFilterConfigurator::TreeView_OnGetChildren) .OnGenerateRow(this, &SFilterConfigurator::TreeView_OnGenerateRow) .HeaderRow ( SAssignNew(TreeViewHeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] ] ]
77 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
78 Операция — ColumnArgs .ColumnId(TEXT("Filter")) .DefaultLabel(LOCTEXT("FilterColumnHeader", "Filter")) .HAlignHeader(HAlign_Fill) .VAlignHeader(VAlign_Fill) .HeaderContentPadding(FMargin(2.0f)) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .HeaderContent() [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FilterColumnHeader", "Filter")) ] ]
97 Вызывает TreeViewHeaderRow->InsertColumn(ColumnArgs, 0)
99 Записывает в FilterConfiguratorViewModel значение InFilterConfiguratorViewModel
101 Вызывает GroupNodes.Add(FilterConfiguratorViewModel->GetRootNode())
103 Вызывает SetInitialExpansionRec(FilterConfiguratorViewModel->GetRootNode(), true)
```

<a id="sym-983328"></a>

## UE::Insights::SFilterConfigurator::TreeView_OnGetChildren

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfigurator.cpp, строка 110 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SFilterConfigurator::TreeView_OnGetChildren(FFilterConfiguratorNodePtr InParent,TArray<FFilterConfiguratorNodePtr> & OutChildren)
```

AST · строки 110–118

```
112 Объявляет — const TArray<FBaseTreeNodePtr>& Children = InParent->GetChildren();
113 Вызывает OutChildren.Reset(Children.Num())
114 Перебор — for (const FBaseTreeNodePtr& Child : Children)
116   Вызывает OutChildren.Add(StaticCastSharedPtr<FFilterConfiguratorNode, FBaseTreeNode>(Child))
```

<a id="sym-983329"></a>

## UE::Insights::SFilterConfigurator::TreeView_OnGenerateRow

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfigurator.cpp, строка 122 · function

```
TSharedRef<ITableRow> UE::Insights::SFilterConfigurator::TreeView_OnGenerateRow(FFilterConfiguratorNodePtr TreeNode,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 122–129

```
124 Объявляет — TSharedRef<ITableRow> TableRow = SNew(SFilterConfiguratorRow, OwnerTable) .FilterConfiguratorNodePtr(TreeNode);
128 Возвращает TableRow
```

<a id="sym-983330"></a>

## UE::Insights::SFilterConfigurator::SetInitialExpansionRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfigurator.cpp, строка 133 · function

```
void UE::Insights::SFilterConfigurator::SetInitialExpansionRec(const FFilterConfiguratorNodePtr & Node,bool Value)
```

AST · строки 133–140

```
135 Вызывает TreeView->SetItemExpansion(Node, Value)
136 Перебор — for (const FBaseTreeNodePtr& Child : Node->GetChildren())
138   Вызывает SetInitialExpansionRec(StaticCastSharedPtr<FFilterConfiguratorNode, FBaseTreeNode>(Child), Value)
```

<a id="sym-983331"></a>

## UE::Insights::SFilterConfiguratorRow::Construct

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 30 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SFilterConfiguratorRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 30–34

```
32 Записывает в FilterConfiguratorNodePtr значение InArgs._FilterConfiguratorNodePtr
33 Вызывает SMultiColumnTableRow<FFilterConfiguratorNodePtr>::Construct(SMultiColumnTableRow<FFilterConfiguratorNodePtr>::FArguments(), InOwnerTableView)
```

<a id="sym-983332"></a>

## UE::Insights::SFilterConfiguratorRow::GenerateWidgetForColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 38 · function

```
TSharedRef<SWidget> UE::Insights::SFilterConfiguratorRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 38–290

```
40 Объявляет — TSharedRef<SHorizontalBox> LeftBox = SNew(SHorizontalBox);
41 Объявляет — TSharedRef<SHorizontalBox> RightBox = SNew(SHorizontalBox);
43 Если (!FilterConfiguratorNodePtr->IsGroup())
45   Операция — LeftBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(FMargin(0.0f)) [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) ]
55   Объявляет — TSharedPtr<FFilterState> FilterState = FilterConfiguratorNodePtr->GetSelectedFilterState();
56   Вызывает check(FilterState.IsValid())
59   Операция — LeftBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0.0f, 2.0f)) [ SAssignNew(FilterTypeComboBox, SComboBox<TSharedPtr<FFilter>>) .OptionsSource(GetAvailableFilters()) .OnSelectionChanged(this, &SFilterConfiguratorRow::AvailableFilters_OnSelectionChanged) .OnGenerateWidget(this, &SFilterConfiguratorRow::AvailableFilters_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SFilterConfiguratorRow::AvailableFilters_GetSelectionText) ] ]
75   Если (!FilterState->HasCustomUI())
78     Операция — LeftBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SAssignNew(FilterOperatorComboBox, SComboBox<TSharedPtr<IFilterOperator>>) .OptionsSource(GetAvailableFilterOperators()) .OnSelectionChanged(this, &SFilterConfiguratorRow::AvailableFilterOperators_OnSelectionChanged) .OnGenerateWidget(this, &SFilterConfiguratorRow::AvailableFilterOperators_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SFilterConfiguratorRow::AvailableFilterOperators_GetSelectionText) ] ]
95     Если (FilterConfiguratorNodePtr->GetSelectedFilter()->Is<FFilterWithSuggestions>())
97       Записывает в SuggestionTextBoxValue значение FilterConfiguratorNodePtr->GetTextBoxValue()
99       Операция — LeftBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SSuggestionTextBox) .MinDesiredWidth(300.0f) .ForegroundColor(FSlateColor::UseForeground()) .OnTextCommitted(this, &SFilterConfiguratorRow::SuggestionTextBox_OnValueCommitted) .OnTextChanged(this, &SFilterConfiguratorRow::SuggestionTextBox_OnValueChanged) .Text(this, &SFilterConfiguratorRow::SuggestionTextBox_GetValue) .ToolTipText(this, &SFilterConfiguratorRow::GetTextBoxTooltipText) .HintText(this, &SFilterConfiguratorRow::GetTextBoxHintText) .OnShowingSuggestions(FOnShowingSuggestions::CreateSP(this, &SFilterConfiguratorRow::SuggestionTextBox_GetSuggestions)) .OnShowingHistory(FOnShowingHistory::CreateSP(this, &SFilterConfiguratorRow::SuggestionTextBox_GetHistory)) ]
117     Иначе
119       Операция — LeftBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1.0) .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SEditableTextBox) .MinDesiredWidth(50.0f) .OnTextCommitted(this, &SFilterConfiguratorRow::OnTextBoxValueCommitted) .Text(this, &SFilterConfiguratorRow::GetTextBoxValue) .ToolTipText(this, &SFilterConfiguratorRow::GetTextBoxTooltipText) .HintText(this, &SFilterConfiguratorRow::GetTextBoxHintText) .OnVerifyTextChanged(this, &SFilterConfiguratorRow::TextBox_OnVerifyTextChanged) ]
136   Иначе
138     Вызывает FilterState->AddCustomUI(LeftBox)
141   Операция — RightBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .ToolTipText(LOCTEXT("DeleteFilterTooptip", "Delete Filter")) .OnClicked(this, &SFilterConfiguratorRow::DeleteFilter_OnClicked) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ]
157 Иначе
159   Операция — LeftBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(FMargin(0.0f)) [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) ]
169   Операция — LeftBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0.0f, 2.0f)) [ SAssignNew(FilterGroupOperatorComboBox, SComboBox<TSharedPtr<FFilterGroupOperator>>) .OptionsSource(GetFilterGroupOperators()) .OnSelectionChanged(this, &SFilterConfiguratorRow::FilterGroupOperators_OnSelectionChanged) .OnGenerateWidget(this, &SFilterConfiguratorRow::FilterGroupOperators_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &SFilterConfiguratorRow::FilterGroupOperators_GetSelectionText) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] ]
186   Операция — RightBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .ToolTipText(LOCTEXT("AddFilterDesc", "Add a filter node as a child to this group node.")) .OnClicked(this, &SFilterConfiguratorRow::AddFilter_OnClicked) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Margin(FMargin(2.0, 0.0f, 0.0f, 0.0f)) .Text(LOCTEXT("AddFilter", "Add Filter")) ] ] ]
218   Операция — RightBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .ToolTipText(LOCTEXT("AddGroupDesc", "Add a group node as a child to this group node.")) .OnClicked(this, &SFilterConfiguratorRow::AddGroup_OnClicked) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FInsightsCoreStyle::GetBrush("Icons.FilterAddGroup")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Margin(FMargin(2.0, 0.0f, 0.0f, 0.0f)) .Text(LOCTEXT("AddGroup", "Add Group")) ] ] ]
251   Объявляет — EVisibility DeleteVisibility = FilterConfiguratorNodePtr->GetParent().IsValid() ? EVisibility::Visible : EVisibility::Hidden;
252   Операция — RightBox->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(FMargin(2.0f, 0.0f)) [ SNew(SButton) .ToolTipText(LOCTEXT("DeleteGroupTooptip", "Delete Group")) .OnClicked(this, &SFilterConfiguratorRow::DeleteGroup_OnClicked) .HAlign(HAlign_Right) .Visibility(DeleteVisibility) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ]
271 Объявляет — TSharedRef<SHorizontalBox> GeneratedWidget = SNew(SHorizontalBox);
273 Операция — GeneratedWidget->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ LeftBox ]
281 Операция — GeneratedWidget->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .FillWidth(1.0f) [ RightBox ]
289 Возвращает GeneratedWidget
```

<a id="sym-983333"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilters_OnGenerateWidget

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 294 · function

```
TSharedRef<SWidget> UE::Insights::SFilterConfiguratorRow::AvailableFilters_OnGenerateWidget(TSharedPtr<FFilter> InFilter)
```

AST · строки 294–306

```
296 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox);
297 Операция — Widget->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(InFilter->GetName()) .Margin(2.0f) ]
305 Возвращает Widget
```

<a id="sym-983334"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_OnGenerateWidget

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 310 · function

```
TSharedRef<SWidget> UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_OnGenerateWidget(TSharedPtr<IFilterOperator> InFilterOperator)
```

AST · строки 310–322

```
312 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox);
313 Операция — Widget->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(InFilterOperator->GetName())) .Margin(2.0f) ]
321 Возвращает Widget
```

<a id="sym-983335"></a>

## UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_OnGenerateWidget

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 326 · function

```
TSharedRef<SWidget> UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_OnGenerateWidget(TSharedPtr<FFilterGroupOperator> InFilterGroupOperator)
```

AST · строки 326–339

```
328 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox);
329 Вызывает Widget->SetToolTipText(InFilterGroupOperator->GetDesc())
330 Операция — Widget->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(InFilterGroupOperator->GetName()) .Margin(2.0f) ]
338 Возвращает Widget
```

<a id="sym-983336"></a>

## UE::Insights::SFilterConfiguratorRow::GetAvailableFilters

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 345 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION const TArray<TSharedPtr<FFilter>> * UE::Insights::SFilterConfiguratorRow::GetAvailableFilters()
```

AST · строки 345–348

```
347 Возвращает FilterConfiguratorNodePtr->GetAvailableFilters().Get()
```

<a id="sym-983337"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilters_OnSelectionChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 352 · function

```
void UE::Insights::SFilterConfiguratorRow::AvailableFilters_OnSelectionChanged(TSharedPtr<FFilter> InFilter,ESelectInfo::Type SelectInfo)
```

AST · строки 352–360

```
354 Вызывает FilterConfiguratorNodePtr->SetSelectedFilter(InFilter)
356 Объявляет — TSharedPtr<STreeView<FFilterConfiguratorNodePtr>> OwnerTable = StaticCastSharedPtr<STreeView<FFilterConfiguratorNodePtr>>(OwnerTablePtr.Pin());
357 Вызывает ensure(OwnerTable.IsValid())
358 Вызывает ClearCellCache()
359 Вызывает GenerateColumns(OwnerTable->GetHeaderRow().ToSharedRef())
```

<a id="sym-983338"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilters_GetSelectionText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 364 · function

```
FText UE::Insights::SFilterConfiguratorRow::AvailableFilters_GetSelectionText() const
```

AST · строки 364–367

```
366 Возвращает FilterConfiguratorNodePtr->GetSelectedFilter()->GetName()
```

<a id="sym-983339"></a>

## UE::Insights::SFilterConfiguratorRow::GetAvailableFilterOperators

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 371 · function

```
const TArray<TSharedPtr<IFilterOperator>> * UE::Insights::SFilterConfiguratorRow::GetAvailableFilterOperators()
```

AST · строки 371–374

```
373 Возвращает FilterConfiguratorNodePtr->GetAvailableFilterOperators().Get()
```

<a id="sym-983340"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_OnSelectionChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 378 · function

```
void UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_OnSelectionChanged(TSharedPtr<IFilterOperator> InFilter,ESelectInfo::Type SelectInfo)
```

Передаёт управление FilterConfiguratorNodePtr->SetSelectedFilterOperator с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает FilterConfiguratorNodePtr->SetSelectedFilterOperator(InFilter)
```

<a id="sym-983341"></a>

## UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_GetSelectionText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 385 · function

```
FText UE::Insights::SFilterConfiguratorRow::AvailableFilterOperators_GetSelectionText() const
```

AST · строки 385–388

```
387 Возвращает FText::FromString(FilterConfiguratorNodePtr->GetSelectedFilterOperator()->GetName())
```

<a id="sym-983342"></a>

## UE::Insights::SFilterConfiguratorRow::GetFilterGroupOperators

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 392 · function

```
const TArray<TSharedPtr<FFilterGroupOperator>> * UE::Insights::SFilterConfiguratorRow::GetFilterGroupOperators()
```

AST · строки 392–395

```
394 Возвращает &FilterConfiguratorNodePtr->GetFilterGroupOperators()
```

<a id="sym-983343"></a>

## UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_OnSelectionChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 399 · function

```
void UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_OnSelectionChanged(TSharedPtr<FFilterGroupOperator> InFilterGroupOperator,ESelectInfo::Type SelectInfo)
```

Передаёт управление FilterConfiguratorNodePtr->SetSelectedFilterGroupOperator с аргументами InFilterGroupOperator. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает FilterConfiguratorNodePtr->SetSelectedFilterGroupOperator(InFilterGroupOperator)
```

<a id="sym-983344"></a>

## UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_GetSelectionText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 406 · function

```
FText UE::Insights::SFilterConfiguratorRow::FilterGroupOperators_GetSelectionText() const
```

AST · строки 406–409

```
408 Возвращает FilterConfiguratorNodePtr->GetSelectedFilterGroupOperator()->GetName()
```

<a id="sym-983345"></a>

## UE::Insights::SFilterConfiguratorRow::AddFilter_OnClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 413 · function

```
FReply UE::Insights::SFilterConfiguratorRow::AddFilter_OnClicked()
```

AST · строки 413–424

```
415 Объявляет — FFilterConfiguratorNodePtr ChildNode = MakeShared<FFilterConfiguratorNode>(false);
416 Вызывает ChildNode->SetAvailableFilters(FilterConfiguratorNodePtr->GetAvailableFilters())
418 Вызывает FilterConfiguratorNodePtr->AddChildAndSetParent(ChildNode)
419 Вызывает FilterConfiguratorNodePtr->SetExpansion(true)
420 Вызывает OwnerTablePtr.Pin()->Private_SetItemExpansion(FilterConfiguratorNodePtr, true)
422 Вызывает StaticCastSharedPtr<STreeView<FFilterConfiguratorNodePtr>>(OwnerTablePtr.Pin())->RequestTreeRefresh()
423 Возвращает FReply::Handled()
```

<a id="sym-983346"></a>

## UE::Insights::SFilterConfiguratorRow::DeleteFilter_OnClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 428 · function

```
FReply UE::Insights::SFilterConfiguratorRow::DeleteFilter_OnClicked()
```

AST · строки 428–434

```
430 Вызывает FilterConfiguratorNodePtr->RemoveFromParent()
432 Вызывает StaticCastSharedPtr<STreeView<FFilterConfiguratorNodePtr>>(OwnerTablePtr.Pin())->RequestTreeRefresh()
433 Возвращает FReply::Handled()
```

<a id="sym-983347"></a>

## UE::Insights::SFilterConfiguratorRow::AddGroup_OnClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 438 · function

```
FReply UE::Insights::SFilterConfiguratorRow::AddGroup_OnClicked()
```

AST · строки 438–450

```
440 Объявляет — FFilterConfiguratorNodePtr ChildNode = MakeShared<FFilterConfiguratorNode>(true);
441 Вызывает ChildNode->SetAvailableFilters(FilterConfiguratorNodePtr->GetAvailableFilters())
442 Вызывает ChildNode->SetExpansion(true)
444 Вызывает FilterConfiguratorNodePtr->AddChildAndSetParent(ChildNode)
445 Вызывает FilterConfiguratorNodePtr->SetExpansion(true)
446 Вызывает OwnerTablePtr.Pin()->Private_SetItemExpansion(FilterConfiguratorNodePtr, true)
448 Вызывает StaticCastSharedPtr<STreeView<FFilterConfiguratorNodePtr>>(OwnerTablePtr.Pin())->RequestTreeRefresh()
449 Возвращает FReply::Handled()
```

<a id="sym-983348"></a>

## UE::Insights::SFilterConfiguratorRow::DeleteGroup_OnClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 454 · function

```
FReply UE::Insights::SFilterConfiguratorRow::DeleteGroup_OnClicked()
```

AST · строки 454–460

```
456 Вызывает FilterConfiguratorNodePtr->RemoveFromParent()
458 Вызывает StaticCastSharedPtr<STreeView<FFilterConfiguratorNodePtr>>(OwnerTablePtr.Pin())->RequestTreeRefresh()
459 Возвращает FReply::Handled()
```

<a id="sym-983349"></a>

## UE::Insights::SFilterConfiguratorRow::GetTextBoxValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 464 · function

```
FText UE::Insights::SFilterConfiguratorRow::GetTextBoxValue() const
```

AST · строки 464–467

```
466 Возвращает FText::FromString(FilterConfiguratorNodePtr->GetTextBoxValue())
```

<a id="sym-983350"></a>

## UE::Insights::SFilterConfiguratorRow::OnTextBoxValueCommitted

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 471 · function

```
void UE::Insights::SFilterConfiguratorRow::OnTextBoxValueCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 471–474

```
473 Вызывает FilterConfiguratorNodePtr->SetTextBoxValue(InNewText.ToString())
```

<a id="sym-983351"></a>

## UE::Insights::SFilterConfiguratorRow::GetTextBoxTooltipText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 478 · function

```
FText UE::Insights::SFilterConfiguratorRow::GetTextBoxTooltipText() const
```

AST · строки 478–487

```
480 Объявляет — const TSharedPtr<IFilterValueConverter>& Converter = FilterConfiguratorNodePtr->GetSelectedFilter()->GetConverter();
481 Если (Converter.IsValid())
483   Возвращает Converter->GetTooltipText()
486 Возвращает FText()
```

<a id="sym-983352"></a>

## UE::Insights::SFilterConfiguratorRow::GetTextBoxHintText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 491 · function

```
FText UE::Insights::SFilterConfiguratorRow::GetTextBoxHintText() const
```

AST · строки 491–500

```
493 Объявляет — const TSharedPtr<IFilterValueConverter>& Converter = FilterConfiguratorNodePtr->GetSelectedFilter()->GetConverter();
494 Если (Converter.IsValid())
496   Возвращает Converter->GetHintText()
499 Возвращает FText()
```

<a id="sym-983353"></a>

## UE::Insights::SFilterConfiguratorRow::TextBox_OnVerifyTextChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 504 · function

```
bool UE::Insights::SFilterConfiguratorRow::TextBox_OnVerifyTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 504–522

```
506 Объявляет — const TSharedPtr<IFilterValueConverter>& Converter = FilterConfiguratorNodePtr->GetSelectedFilter()->GetConverter();
507 Если (Converter.IsValid())
509   Если (FilterConfiguratorNodePtr->GetSelectedFilter()->GetDataType() == EFilterDataType::Int64)
511     Объявляет — int64 Value;
512     Возвращает Converter->Convert(InText.ToString(), Value, OutErrorMessage)
514   Иначе
514     Если (FilterConfiguratorNodePtr->GetSelectedFilter()->GetDataType() == EFilterDataType::Double)
516       Объявляет — double Value;
517       Возвращает Converter->Convert(InText.ToString(), Value, OutErrorMessage)
521 Возвращает true
```

<a id="sym-983354"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetSuggestions

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 526 · function

```
void UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetSuggestions(const FString & Text,TArray<FString> & Suggestions)
```

AST · строки 526–535

```
528 Объявляет — TSharedPtr<FFilter> Filter = FilterConfiguratorNodePtr->GetSelectedFilter();
530 Если (Filter->Is<FFilterWithSuggestions>())
532   Объявляет — TSharedPtr<FFilterWithSuggestions> FilterWithSuggestions = StaticCastSharedPtr<FFilterWithSuggestions>(Filter);
533   Вызывает FilterWithSuggestions->GetSuggestions(Text, Suggestions)
```

<a id="sym-983355"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetHistory

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 539 · function

```
void UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetHistory(TArray<FString> & Suggestions)
```

AST · строки 539–543

```
542 Вызывает SuggestionTextBox_GetSuggestions(FString(), Suggestions)
```

<a id="sym-983356"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_OnValueChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 547 · function

```
void UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_OnValueChanged(const FText & InNewText)
```

AST · строки 547–550

```
549 Записывает в SuggestionTextBoxValue значение InNewText.ToString()
```

<a id="sym-983357"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 554 · function

```
FText UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_GetValue() const
```

Возвращает результат FText::FromString с аргументами SuggestionTextBoxValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает FText::FromString(SuggestionTextBoxValue)
```

<a id="sym-983358"></a>

## UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_OnValueCommitted

Source/Developer/TraceInsightsCore/Private/InsightsCore/Filter/Widgets/SFilterConfiguratorRow.cpp, строка 561 · function

```
void UE::Insights::SFilterConfiguratorRow::SuggestionTextBox_OnValueCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 561–564

```
563 Вызывает FilterConfiguratorNodePtr->SetTextBoxValue(InNewText.ToString())
```

<a id="sym-983359"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/BaseTreeNode.cpp, строка 16 · prototype

```
UE::Insights::INSIGHTS_IMPLEMENT_RTTI(FBaseTreeNode)
```

[Одноимённые определения макроса](macros.md#macro-691)

<a id="sym-983360"></a>

## UE::Insights::FBaseTreeNode::GetDisplayName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/BaseTreeNode.cpp, строка 22 · function

```
const FText UE::Insights::FBaseTreeNode::GetDisplayName() const
```

Возвращает результат FText::FromName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FText::FromName(Name)
```

<a id="sym-983361"></a>

## UE::Insights::FBaseTreeNode::GetExtraDisplayName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/BaseTreeNode.cpp, строка 29 · function

```
const FText UE::Insights::FBaseTreeNode::GetExtraDisplayName() const
```

AST · строки 29–47

```
31 Если (IsGroup())
33   Объявляет — const int32 NumChildren = GetChildrenCount();
34   Объявляет — const int32 NumFilteredChildren = GetFilteredChildrenCount();
36   Если (NumFilteredChildren == NumChildren)
38     Возвращает FText::Format(LOCTEXT("TreeNodeGroup_ExtraText_Fmt1", "({0})"), FText::AsNumber(NumChildren))
40   Иначе
42     Возвращает FText::Format(LOCTEXT("TreeNodeGroup_ExtraText_Fmt2", "({0} / {1})"), FText::AsNumber(NumFilteredChildren), FText::AsNumber(NumChildren))
46 Возвращает FText::GetEmpty()
```

<a id="sym-983362"></a>

## UE::Insights::FBaseTreeNode::HasExtraDisplayName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/BaseTreeNode.cpp, строка 51 · function

```
bool UE::Insights::FBaseTreeNode::HasExtraDisplayName() const
```

Возвращает результат IsGroup без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает IsGroup()
```

<a id="sym-983363"></a>

## UE::Insights::FBaseTreeNode::GetDefaultIcon

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/BaseTreeNode.cpp, строка 58 · function

```
const FSlateBrush * UE::Insights::FBaseTreeNode::GetDefaultIcon(bool bIsGroupNode)
```

AST · строки 58–68

```
60 Если (bIsGroupNode)
62   Возвращает FInsightsCoreStyle::GetBrush("Icons.Group.TreeItem")
64 Иначе
66   Возвращает FInsightsCoreStyle::GetBrush("Icons.Leaf.TreeItem")
```

<a id="sym-983364"></a>

## UE::Insights::FBaseTreeNode::GetDefaultIconColor

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/BaseTreeNode.cpp, строка 72 · function

```
FLinearColor UE::Insights::FBaseTreeNode::GetDefaultIconColor(bool bIsGroupNode)
```

AST · строки 72–84

```
74 Если (bIsGroupNode)
77   Возвращает FLinearColor(1.0f, 0.7f, 0.3f, 1.0f)
79 Иначе
82   Возвращает FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-983365"></a>

## UE::Insights::FBaseTreeNode::GetDefaultColor

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/BaseTreeNode.cpp, строка 88 · function

```
FLinearColor UE::Insights::FBaseTreeNode::GetDefaultColor(bool bIsGroupNode)
```

AST · строки 88–100

```
90 Если (bIsGroupNode)
93   Возвращает FLinearColor(1.0f, 0.7f, 0.3f, 1.0f)
95 Иначе
98   Возвращает FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-983366"></a>

## UE::Insights::FBaseTreeNode::SortChildren

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/BaseTreeNode.cpp, строка 104 · function

```
void UE::Insights::FBaseTreeNode::SortChildren(const ITableCellValueSorter & Sorter,ESortMode SortMode)
```

Передаёт управление Sorter.Sort с аргументами GroupData->Children, SortMode. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Sorter.Sort(GroupData->Children, SortMode)
```

<a id="sym-983367"></a>

## UE::Insights::FBaseTreeNode::SortFilteredChildren

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/BaseTreeNode.cpp, строка 111 · function

```
void UE::Insights::FBaseTreeNode::SortFilteredChildren(const ITableCellValueSorter & Sorter,ESortMode SortMode)
```

Передаёт управление Sorter.Sort с аргументами *GroupData->FilteredChildrenPtr, SortMode. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает Sorter.Sort(*GroupData->FilteredChildrenPtr, SortMode)
```

<a id="sym-983368"></a>

## UE::Insights::FTable::FTable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 21 · function

```
UE::Insights::FTable::FTable()
```

AST · строки 21–27

```
22 Инициализирует — : DisplayName() , Description() , Columns() , ColumnIdToPtrMapping()
26 Пустое тело функции.
```

<a id="sym-983369"></a>

## UE::Insights::FTable::~FTable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 31 · function

```
UE::Insights::FTable::~FTable()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Reset()
```

<a id="sym-983370"></a>

## UE::Insights::FTable::Reset

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 38 · function

```
void UE::Insights::FTable::Reset()
```

AST · строки 38–42

```
40 Вызывает Columns.Reset()
41 Вызывает ColumnIdToPtrMapping.Reset()
```

<a id="sym-983371"></a>

## UE::Insights::FTable::GetColumnPositionIndex

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 46 · function

```
int32 UE::Insights::FTable::GetColumnPositionIndex(const FName & ColumnId) const
```

AST · строки 46–49

```
48 Возвращает Columns.IndexOfByPredicate([&ColumnId](const TSharedRef<FTableColumn>& ColumnRef) -> bool { return ColumnRef->GetId() == ColumnId; })
```

<a id="sym-983372"></a>

## UE::Insights::FTable::GetColumnPositionIndex::__anon6d3e4cb30102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 48 · function

```
bool UE::Insights::FTable::GetColumnPositionIndex::__anon6d3e4cb30102(const TSharedRef<FTableColumn>& ColumnRef)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [&ColumnId]
48 Возвращает ColumnRef->GetId() == ColumnId
```

<a id="sym-983373"></a>

## UE::Insights::FTable::SetColumns

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 53 · function

```
void UE::Insights::FTable::SetColumns(const TArray<TSharedRef<FTableColumn>> & InColumns)
```

AST · строки 53–61

```
55 Вызывает Columns.Reset(InColumns.Num())
56 Вызывает ColumnIdToPtrMapping.Reset()
57 Перебор — for (TSharedRef<FTableColumn> ColumnRef : InColumns)
59   Вызывает AddColumn(ColumnRef)
```

<a id="sym-983374"></a>

## UE::Insights::FTable::AddColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 65 · function

```
void UE::Insights::FTable::AddColumn(TSharedRef<FTableColumn> ColumnRef)
```

AST · строки 65–70

```
67 Вызывает ColumnRef->SetParentTable(SharedThis(this))
68 Вызывает Columns.Add(ColumnRef)
69 Вызывает ColumnIdToPtrMapping.Add(ColumnRef->GetId(), ColumnRef)
```

<a id="sym-983375"></a>

## UE::Insights::FTable::GetHierarchyColumnId

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 74 · function

```
const FName UE::Insights::FTable::GetHierarchyColumnId()
```

AST · строки 74–78

```
76 Объявляет — static const FName HierarchyColumnId(TEXT("_Hierarchy"));
77 Возвращает HierarchyColumnId
```

<a id="sym-983376"></a>

## UE::Insights::FTable::AddHierarchyColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 82 · function

```
void UE::Insights::FTable::AddHierarchyColumn(int32 ColumnIndex,const TCHAR * ColumnName)
```

AST · строки 82–113

```
84 Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(GetHierarchyColumnId());
85 Объявляет — FTableColumn& Column = *ColumnRef;
87 Вызывает Column.SetIndex(ColumnIndex)
89 Объявляет — const FString ColumnNameStr = ColumnName ? FString::Printf(TEXT("Hierarchy (%s)"), ColumnName) : TEXT("Hierarchy");
90 Объявляет — const FText ColumnNameText = FText::FromString(ColumnNameStr);
92 Вызывает Column.SetShortName(ColumnNameText)
93 Вызывает Column.SetTitleName(ColumnNameText)
96 Вызывает Column.SetFlags(ETableColumnFlags::ShouldBeVisible | ETableColumnFlags::CanBeFiltered | ETableColumnFlags::IsHierarchy)
98 Вызывает Column.SetHorizontalAlignment(HAlign_Left)
99 Вызывает Column.SetInitialWidth(90.0f)
101 Вызывает Column.SetDataType(ETableCellDataType::CString)
103 Объявляет — TSharedRef<ITableCellValueGetter> Getter = MakeShared<FDisplayNameValueGetter>();
104 Вызывает Column.SetValueGetter(Getter)
106 Объявляет — TSharedRef<ITableCellValueFormatter> Formatter = MakeShared<FTextValueFormatter>();
107 Вызывает Column.SetValueFormatter(Formatter)
109 Объявляет — TSharedRef<ITableCellValueSorter> Sorter = MakeShared<FSorterByName>(ColumnRef);
110 Вызывает Column.SetValueSorter(Sorter)
112 Вызывает AddColumn(ColumnRef)
```

<a id="sym-983377"></a>

## UE::Insights::FTable::GetVisibleColumns

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 117 · function

```
void UE::Insights::FTable::GetVisibleColumns(TArray<TSharedRef<FTableColumn>> & InArray) const
```

AST · строки 117–126

```
119 Перебор — for (const TSharedRef<FTableColumn>& Column : Columns)
121   Если (Column->IsVisible())
123     Вызывает InArray.Add(Column)
```

<a id="sym-983378"></a>

## UE::Insights::FTable::GetVisibleColumnsData

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/Table.cpp, строка 130 · function

```
void UE::Insights::FTable::GetVisibleColumnsData(const TArray<FBaseTreeNodePtr> & InNodes,const FName & LogListingName,TCHAR Separator,bool bIncludeHeaders,FString & OutData) const
```

AST · строки 130–211

```
132 Объявляет — constexpr TCHAR LineEnd = TEXT('\n');
133 Объявляет — constexpr TCHAR QuotationMarkBegin = TEXT('\"');
134 Объявляет — constexpr TCHAR QuotationMarkEnd = TEXT('\"');
136 Объявляет — TArray<TSharedRef<FTableColumn>> VisibleColumns;
137 Вызывает GetVisibleColumns(VisibleColumns)
140 Если (bIncludeHeaders)
142   Объявляет — bool bIsFirstColumn = true;
143   Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : VisibleColumns)
145     Если (bIsFirstColumn)
147       Записывает в bIsFirstColumn значение false
149     Иначе
151       Обновляет OutData операцией += с Separator
153     Объявляет — FString Value = ColumnRef->GetShortName().ToString().ReplaceCharWithEscapedChar();
154     Объявляет — int32 CharIndex;
155     Если (Value.FindChar(Separator, CharIndex))
157       Обновляет OutData операцией += с QuotationMarkBegin
158       Обновляет OutData операцией += с Value
159       Обновляет OutData операцией += с QuotationMarkEnd
161     Иначе
163       Обновляет OutData операцией += с Value
166   Обновляет OutData операцией += с LineEnd
169 Объявляет — constexpr int32 MaxRows = 100000;
170 Объявляет — int32 NumItems = InNodes.Num();
171 Если (NumItems > MaxRows)
173   Записывает в NumItems значение MaxRows
175   Объявляет — FMessageLog ReportMessageLog((LogListingName != NAME_None) ? LogListingName : TEXT("Other"));
176   Вызывает ReportMessageLog.Warning(FText::Format(LOCTEXT("TooManyRows", "Too many rows selected. Only the first {0} will be copied."), NumItems))
177   Вызывает ReportMessageLog.Notify()
181 Цикл — for (int Index = 0; Index < NumItems; Index++)
183   Объявляет — const FBaseTreeNodePtr& Node = InNodes[Index];
185   Объявляет — bool bIsFirstColumn = true;
186   Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : VisibleColumns)
188     Если (bIsFirstColumn)
190       Записывает в bIsFirstColumn значение false
192     Иначе
194       Обновляет OutData операцией += с Separator
196     Объявляет — FString Value = ColumnRef->GetValueAsSerializableString(*Node).ReplaceCharWithEscapedChar();
197     Объявляет — int32 CharIndex;
198     Если (Value.FindChar(Separator, CharIndex))
200       Обновляет OutData операцией += с QuotationMarkBegin
201       Обновляет OutData операцией += с Value
202       Обновляет OutData операцией += с QuotationMarkEnd
204     Иначе
206       Обновляет OutData операцией += с Value
209   Обновляет OutData операцией += с LineEnd
```

<a id="sym-983379"></a>

## UE::Insights::FTableCellValueFormatter::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 23 · function

```
FText UE::Insights::FTableCellValueFormatter::FormatValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 23–26

```
25 Возвращает FormatValue(Column.GetValue(Node))
```

<a id="sym-983380"></a>

## UE::Insights::FTableCellValueFormatter::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 30 · function

```
FText UE::Insights::FTableCellValueFormatter::FormatValueForTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 30–33

```
32 Возвращает FormatValueForTooltip(Column.GetValue(Node))
```

<a id="sym-983381"></a>

## UE::Insights::FTableCellValueFormatter::FormatValueForGrouping

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 37 · function

```
FText UE::Insights::FTableCellValueFormatter::FormatValueForGrouping(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 37–40

```
39 Возвращает FormatValueForTooltip(Column.GetValue(Node))
```

<a id="sym-983382"></a>

## UE::Insights::FTableCellValueFormatter::CopyValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 44 · function

```
FText UE::Insights::FTableCellValueFormatter::CopyValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Возвращает результат FormatValue с аргументами Column, Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FormatValue(Column, Node)
```

<a id="sym-983383"></a>

## UE::Insights::FTableCellValueFormatter::CopyTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 51 · function

```
FText UE::Insights::FTableCellValueFormatter::CopyTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

Возвращает результат FormatValueForTooltip с аргументами Column, Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FormatValueForTooltip(Column, Node)
```

<a id="sym-983384"></a>

## UE::Insights::FTableCellValueFormatter::GetCustomTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 58 · function

```
TSharedPtr<IToolTip> UE::Insights::FTableCellValueFormatter::GetCustomTooltip(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 58–91

```
60 Если (Column.IsDynamic())
62   Возвращает SNew(SToolTip) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FTableCellValueFormatter::GetTooltipVisibility))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text_Lambda([this, &Column, &Node] { return FormatValueForTooltip(Column.GetValueGetter()->GetValue(Column, Node)); }) ] ]
76 Иначе
78   Возвращает SNew(SToolTip) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&FTableCellValueFormatter::GetTooltipVisibility))) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(FormatValueForTooltip(Column.GetValueGetter()->GetValue(Column, Node))) ] ]
```

<a id="sym-983385"></a>

## UE::Insights::FTableCellValueFormatter::GetCustomTooltip::__anondbd6ccc40102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 72 · function

```
UE::Insights::FTableCellValueFormatter::GetCustomTooltip::__anondbd6ccc40102
```

Лямбда AST · строки 72–72

```
71 Захват лямбды — [this, &Column, &Node]
72 Возвращает FormatValueForTooltip(Column.GetValueGetter()->GetValue(Column, Node))
```

<a id="sym-983386"></a>

## UE::Insights::FTableCellValueFormatter::GetTooltipVisibility

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 95 · function

```
EVisibility UE::Insights::FTableCellValueFormatter::GetTooltipVisibility()
```

AST · строки 95–98

```
97 Возвращает FSlateApplication::Get().AnyMenusVisible() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-983387"></a>

## UE::Insights::FBoolValueFormatterAsTrueFalse::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 102 · function

```
FText UE::Insights::FBoolValueFormatterAsTrueFalse::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 102–109

```
104 Если (InValue.IsSet())
106   Возвращает FText::FromString(InValue.GetValue().Bool ? TEXT("True") : TEXT("False"))
108 Возвращает FText::GetEmpty()
```

<a id="sym-983388"></a>

## UE::Insights::FBoolValueFormatterAsOnOff::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 113 · function

```
FText UE::Insights::FBoolValueFormatterAsOnOff::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 113–120

```
115 Если (InValue.IsSet())
117   Возвращает FText::FromString(InValue.GetValue().Bool ? TEXT("On") : TEXT("Off"))
119 Возвращает FText::GetEmpty()
```

<a id="sym-983389"></a>

## UE::Insights::FInt64ValueFormatterAsUInt32InfiniteNumber::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 124 · function

```
FText UE::Insights::FInt64ValueFormatterAsUInt32InfiniteNumber::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 124–136

```
126 Если (InValue.IsSet())
128   Объявляет — const int64 Value = InValue.GetValue().Int64;
129   Если (Value == int64(uint32(~0)))
131     Возвращает LOCTEXT("AsUInt32InfiniteNumber_Inf", "∞")
133   Возвращает FText::AsNumber(Value)
135 Возвращает FText::GetEmpty()
```

<a id="sym-983390"></a>

## UE::Insights::FInt64ValueFormatterAsUInt32InfiniteNumber::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 140 · function

```
FText UE::Insights::FInt64ValueFormatterAsUInt32InfiniteNumber::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 140–152

```
142 Если (InValue.IsSet())
144   Объявляет — const int64 Value = InValue.GetValue().Int64;
145   Если (Value == int64(uint32(~0)))
147     Возвращает FText::Format(LOCTEXT("AsUInt32InfiniteNumber_Inf_Fmt", "{0} (∞)"), FText::AsNumber(Value))
149   Возвращает FText::AsNumber(Value)
151 Возвращает FText::GetEmpty()
```

<a id="sym-983391"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 156 · function

```
FText UE::Insights::FInt64ValueFormatterAsMemory::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 156–175

```
158 Если (InValue.IsSet())
160   Объявляет — const int64 Value = InValue.GetValue().Int64;
161   Если (Value > 0)
163     Возвращает FText::AsMemory(Value, &FormattingOptions)
165   Иначе
165     Если (Value == 0)
167       Возвращает LOCTEXT("AsMemory_ZeroValue", "0")
169     Иначе
171       Возвращает FText::Format(LOCTEXT("AsMemory_NegativeValue_Fmt1", "-{0}"), FText::AsMemory(-Value, &FormattingOptions))
174 Возвращает FText::GetEmpty()
```

<a id="sym-983392"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 179 · function

```
FText UE::Insights::FInt64ValueFormatterAsMemory::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 179–182

```
181 Возвращает InValue.IsSet() ? FormatForTooltip(InValue.GetValue().Int64) : FText::GetEmpty()
```

<a id="sym-983393"></a>

## UE::Insights::FInt64ValueFormatterAsMemory::FormatForTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 186 · function

```
FText UE::Insights::FInt64ValueFormatterAsMemory::FormatForTooltip(int64 Value)
```

AST · строки 186–234

```
188 Если (Value > 0)
190   Если (Value < 1024)
192     Если (Value == 1)
194       Возвращает LOCTEXT("AsMemory_Tooltip_1byte", "1 byte")
196     Иначе
198       Возвращает FText::Format(LOCTEXT("AsMemory_PositiveValue_TooltipFmt1", "{0} bytes"), FText::AsNumber(Value))
201   Иначе
203     Объявляет — FNumberFormattingOptions FormattingOptions;
204     Записывает в FormattingOptions.MaximumFractionalDigits значение 2
205     Возвращает FText::Format(LOCTEXT("AsMemory_PositiveValue_TooltipFmt2", "{0} bytes ({1})"), FText::AsNumber(Value), FText::AsMemory(Value, &FormattingOptions))
209 Если (Value == 0)
211   Возвращает LOCTEXT("AsMemory_ZeroValue", "0")
216 Если (-Value < 1024)
218   Если (Value == -1)
220     Возвращает LOCTEXT("AsMemory_Tooltip_minus1byte", "-1 byte")
222   Иначе
224     Возвращает FText::Format(LOCTEXT("AsMemory_NegativeValue_TooltipFmt1", "-{0} bytes"), FText::AsNumber(-Value))
227 Иначе
229   Объявляет — FNumberFormattingOptions FormattingOptions;
230   Записывает в FormattingOptions.MaximumFractionalDigits значение 2
231   Возвращает FText::Format(LOCTEXT("AsMemory_NegativeValue_TooltipFmt2", "-{0} bytes (-{1})"), FText::AsNumber(-Value), FText::AsMemory(-Value, &FormattingOptions))
```

<a id="sym-983394"></a>

## UE::Insights::FFloatValueFormatterAsNumber::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 238 · function

```
FText UE::Insights::FFloatValueFormatterAsNumber::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 238–257

```
240 Если (InValue.IsSet())
242   Объявляет — const float Value = InValue.GetValue().Float;
243   Если (std::isnan(Value))
245     Возвращает FText::FromString(TEXT("NaN"))
247   Иначе
247     Если (Value == 0.0f)
249       Возвращает FText::FromString(TEXT("0"))
251     Иначе
253       Возвращает FText::FromString(FString::Printf(TEXT("%f"), Value))
256 Возвращает FText::GetEmpty()
```

<a id="sym-983395"></a>

## UE::Insights::FFloatValueFormatterAsTimeAuto::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 261 · function

```
FText UE::Insights::FFloatValueFormatterAsTimeAuto::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 261–269

```
263 Если (InValue.IsSet())
265   Объявляет — const float Value = InValue.GetValue().Float;
266   Возвращает FText::FromString(FormatTimeAuto(static_cast<double>(Value)))
268 Возвращает FText::GetEmpty()
```

<a id="sym-983396"></a>

## UE::Insights::FFloatValueFormatterAsTimeAuto::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 273 · function

```
FText UE::Insights::FFloatValueFormatterAsTimeAuto::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 273–288

```
275 Если (InValue.IsSet())
277   Объявляет — const float Value = InValue.GetValue().Float;
278   Если (Value == 0.0f)
280     Возвращает FText::FromString(TEXT("0"))
282   Иначе
284     Возвращает FText::FromString(FString::Printf(TEXT("%f (%s)"), Value, *FormatTimeAuto(static_cast<double>(Value))))
287 Возвращает FText::GetEmpty()
```

<a id="sym-983397"></a>

## UE::Insights::FDoubleValueFormatterAsNumber::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 292 · function

```
FText UE::Insights::FDoubleValueFormatterAsNumber::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 292–311

```
294 Если (InValue.IsSet())
296   Объявляет — const double Value = InValue.GetValue().Double;
297   Если (std::isnan(Value))
299     Возвращает FText::FromString(TEXT("NaN"))
301   Иначе
301     Если (Value == 0.0)
303       Возвращает FText::FromString(TEXT("0"))
305     Иначе
307       Возвращает FText::FromString(FString::Printf(TEXT("%f"), Value))
310 Возвращает FText::GetEmpty()
```

<a id="sym-983398"></a>

## UE::Insights::FDoubleValueFormatterAsCustomNumber::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 315 · function

```
FText UE::Insights::FDoubleValueFormatterAsCustomNumber::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 315–334

```
317 Если (InValue.IsSet())
319   Объявляет — const double Value = InValue.GetValue().Double;
320   Если (std::isnan(Value))
322     Возвращает FText::FromString(TEXT("NaN"))
324   Иначе
324     Если (Value == 0.0)
326       Возвращает FText::FromString(TEXT("0"))
328     Иначе
330       Возвращает FText::AsNumber(Value, &FormattingOptions)
333 Возвращает FText::GetEmpty()
```

<a id="sym-983399"></a>

## UE::Insights::FDoubleValueFormatterAsPercent::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 338 · function

```
FText UE::Insights::FDoubleValueFormatterAsPercent::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 338–361

```
340 Если (InValue.IsSet())
342   Объявляет — const double Value = InValue.GetValue().Double;
343   Если (std::isnan(Value))
345     Возвращает FText::FromString(TEXT("NaN"))
347   Иначе
347     Если (Value == 0.0)
349       Возвращает FText::FromString(TEXT("0%"))
351     Иначе
351       Если (Value == 1.0)
353         Возвращает FText::FromString(TEXT("100%"))
355       Иначе
357         Возвращает FText::AsPercent(Value, &FormattingOptions)
360 Возвращает FText::GetEmpty()
```

<a id="sym-983400"></a>

## UE::Insights::FDoubleValueFormatterAsTimeAuto::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 365 · function

```
FText UE::Insights::FDoubleValueFormatterAsTimeAuto::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 365–373

```
367 Если (InValue.IsSet())
369   Объявляет — const double Value = InValue.GetValue().Double;
370   Возвращает FText::FromString(FormatTimeAuto(Value))
372 Возвращает FText::GetEmpty()
```

<a id="sym-983401"></a>

## UE::Insights::FDoubleValueFormatterAsTimeAuto::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 377 · function

```
FText UE::Insights::FDoubleValueFormatterAsTimeAuto::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 377–392

```
379 Если (InValue.IsSet())
381   Объявляет — const double Value = InValue.GetValue().Double;
382   Если (Value == 0.0)
384     Возвращает FText::FromString(TEXT("0"))
386   Иначе
388     Возвращает FText::FromString(FString::Printf(TEXT("%f (%s)"), Value, *FormatTimeAuto(Value)))
391 Возвращает FText::GetEmpty()
```

<a id="sym-983402"></a>

## UE::Insights::FDoubleValueFormatterAsTimeMs::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 396 · function

```
FText UE::Insights::FDoubleValueFormatterAsTimeMs::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 396–404

```
398 Если (InValue.IsSet())
400   Объявляет — const double Value = InValue.GetValue().Double;
401   Возвращает FText::FromString(FormatTimeMs(Value))
403 Возвращает FText::GetEmpty()
```

<a id="sym-983403"></a>

## UE::Insights::FDoubleValueFormatterAsTimeMs::FormatValueForTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 408 · function

```
FText UE::Insights::FDoubleValueFormatterAsTimeMs::FormatValueForTooltip(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 408–423

```
410 Если (InValue.IsSet())
412   Объявляет — const double Value = InValue.GetValue().Double;
413   Если (Value == 0.0)
415     Возвращает FText::FromString(TEXT("0"))
417   Иначе
419     Возвращает FText::FromString(FString::Printf(TEXT("%f (%s)"), Value, *FormatTimeMs(Value)))
422 Возвращает FText::GetEmpty()
```

<a id="sym-983404"></a>

## UE::Insights::FCStringValueFormatterAsText::FormatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueFormatter.cpp, строка 427 · function

```
FText UE::Insights::FCStringValueFormatterAsText::FormatValue(const TOptional<FTableCellValue> & InValue) const
```

AST · строки 427–438

```
429 Если (InValue.IsSet())
431   Объявляет — const TCHAR* Value = InValue.GetValue().CString;
432   Если (Value)
434     Возвращает FText::FromString(Value)
437 Возвращает FText::GetEmpty()
```

<a id="sym-983405"></a>

## UE::Insights::FNameValueGetter::GetValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueGetter.cpp, строка 14 · function

```
const TOptional<FTableCellValue> UE::Insights::FNameValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 14–17

```
16 Возвращает TOptional<FTableCellValue>(FTableCellValue(Node.GetDisplayName()))
```

<a id="sym-983406"></a>

## UE::Insights::FDisplayNameValueGetter::GetValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueGetter.cpp, строка 21 · function

```
const TOptional<FTableCellValue> UE::Insights::FDisplayNameValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 21–24

```
23 Возвращает TOptional<FTableCellValue>(FTableCellValue(Node.GetDisplayName()))
```

<a id="sym-983407"></a>

## UE::Insights::FTableCellValueSorter::FTableCellValueSorter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 32 · function

```
UE::Insights::FTableCellValueSorter::FTableCellValueSorter(const FName InName,const FText & InShortName,const FText & InTitleName,const FText & InDescription,TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 32–43

```
33 Инициализирует — : Name(InName) , ShortName(InShortName) , TitleName(InTitleName) , Description(InDescription) , ColumnRef(InColumnRef) , AscendingIcon(nullptr) , DescendingIcon(nullptr) , AscendingCompareDelegate(nullptr) , DescendingCompareDelegate(nullptr)
42 Пустое тело функции.
```

<a id="sym-983408"></a>

## UE::Insights::FTableCellValueSorter::Sort

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 47 · function

```
void UE::Insights::FTableCellValueSorter::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST · строки 47–63

```
49 Если (SortMode == ESortMode::Ascending)
51   Если (AscendingCompareDelegate)
53     Вызывает NodesToSort.Sort(AscendingCompareDelegate)
56 Иначе
58   Если (DescendingCompareDelegate)
60     Вызывает NodesToSort.Sort(DescendingCompareDelegate)
```

<a id="sym-983409"></a>

## UE::Insights::FTableCellValueSorter::CancelSort

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 67 · function

```
bool UE::Insights::FTableCellValueSorter::CancelSort() const
```

AST · строки 67–74

```
69 Ветка препроцессора — #if PLATFORM_EXCEPTIONS_DISABLED
70   Возвращает true
71   Ветка препроцессора — #else
72     Выбрасывает исключение — throw "Cancelling sort";
```

<a id="sym-983410"></a>

## UE::Insights::FTableCellValueSorter::ShouldCancelSort

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 78 · function

```
bool UE::Insights::FTableCellValueSorter::ShouldCancelSort() const
```

AST · строки 78–81

```
80 Возвращает this->AsyncOperationProgress && this->AsyncOperationProgress->ShouldCancelAsyncOp()
```

<a id="sym-983411"></a>

## UE::Insights::FBaseTableColumnSorter::FBaseTableColumnSorter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 87 · function

```
UE::Insights::FBaseTableColumnSorter::FBaseTableColumnSorter(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 87–95

```
88 Инициализирует — : FTableCellValueSorter( InColumnRef->GetId(), FText::Format(LOCTEXT("Sorter_ColumnValue_Name", "By {0}"), InColumnRef->GetShortName()), FText::Format(LOCTEXT("Sorter_ColumnValue_Title", "Sort By {0}"), InColumnRef->GetTitleName()), FText::Format(LOCTEXT("Sorter_ColumnValue_Desc", "Sort by {0}."), InColumnRef->GetShortName()), InColumnRef)
94 Пустое тело функции.
```

<a id="sym-983412"></a>

## UE::Insights::FSorterByName::FSorterByName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 101 · function

```
UE::Insights::FSorterByName::FSorterByName(TSharedRef<FTableColumn> InColumnRef)
```

AST с фрагментами · строки 101–124

```
102 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByName")), LOCTEXT("Sorter_ByName_Name", "By Name"), LOCTEXT("Sorter_ByName_Title", "Sort By Name"), LOCTEXT("Sorter_ByName_Desc", "Sort alphabetically by name."), InColumnRef)
109 Записывает в AscendingCompareDelegate значение [this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) // Sort by name (ascending). return A->GetDisplayName().CompareTo(B->GetDisplayName()) < 0; }
117 Записывает в DescendingCompareDelegate значение [this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) // Sort by name (descending). return B->GetDisplayName().CompareTo(A->GetDisplayName()) < 0; }
```

<a id="sym-983413"></a>

## UE::Insights::FSorterByName::FSorterByName::__anoncdd3f6cf0102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 110 · function

```
bool UE::Insights::FSorterByName::FSorterByName::__anoncdd3f6cf0102(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 110–115

```
109 Захват лямбды — [this]
111 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A, B)
114 Возвращает A->GetDisplayName().CompareTo(B->GetDisplayName()) < 0
```

<a id="sym-983414"></a>

## UE::Insights::FSorterByName::FSorterByName::__anoncdd3f6cf0202

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 118 · function

```
bool UE::Insights::FSorterByName::FSorterByName::__anoncdd3f6cf0202(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 118–123

```
117 Захват лямбды — [this]
119 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A, B)
122 Возвращает B->GetDisplayName().CompareTo(A->GetDisplayName()) < 0
```

<a id="sym-983415"></a>

## UE::Insights::FSorterByTypeName::FSorterByTypeName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 130 · function

```
UE::Insights::FSorterByTypeName::FSorterByTypeName(TSharedRef<FTableColumn> InColumnRef)
```

AST с фрагментами · строки 130–173

```
131 Инициализирует — : FTableCellValueSorter( FName(TEXT("ByTypeName")), LOCTEXT("Sorter_ByTypeName_Name", "By Type Name"), LOCTEXT("Sorter_ByTypeName_Title", "Sort By Type Name"), LOCTEXT("Sorter_ByTypeName_Desc", "Sort by type name."), InColumnRef)
138 Записывает в AscendingCompareDelegate значение [this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const FName& TypeA = A->GetTypeName(); const FName& TypeB = B->GetTypeName(); if (TypeA == TypeB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by type name (ascending). return TypeA.FastLess(TypeB); // TypeA < TypeB; } }
156 Записывает в DescendingCompareDelegate значение [this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const FName& TypeA = A->GetTypeName(); const FName& TypeB = B->GetTypeName(); if (TypeA == TypeB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by type name (descending). return TypeB.FastLess(TypeA); // TypeA > TypeB; } }
```

<a id="sym-983416"></a>

## UE::Insights::FSorterByTypeName::FSorterByTypeName::__anoncdd3f6cf0302

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 139 · function

```
bool UE::Insights::FSorterByTypeName::FSorterByTypeName::__anoncdd3f6cf0302(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 139–154

```
138 Захват лямбды — [this]
140 Фрагмент с неоднозначным синтаксисом — INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const
142 Объявляет — FName& TypeA = A->GetTypeName();
143 Объявляет — const FName& TypeB = B->GetTypeName();
145 Если (TypeA == TypeB)
147   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
149 Иначе
152   Возвращает TypeA.FastLess(TypeB)
```

<a id="sym-983417"></a>

## UE::Insights::FSorterByTypeName::FSorterByTypeName::__anoncdd3f6cf0402

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 157 · function

```
bool UE::Insights::FSorterByTypeName::FSorterByTypeName::__anoncdd3f6cf0402(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 157–172

```
156 Захват лямбды — [this]
158 Фрагмент с неоднозначным синтаксисом — INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const
160 Объявляет — FName& TypeA = A->GetTypeName();
161 Объявляет — const FName& TypeB = B->GetTypeName();
163 Если (TypeA == TypeB)
165   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
167 Иначе
170   Возвращает TypeB.FastLess(TypeA)
```

<a id="sym-983418"></a>

## UE::Insights::FSorterByBoolValue::FSorterByBoolValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 179 · function

```
UE::Insights::FSorterByBoolValue::FSorterByBoolValue(TSharedRef<FTableColumn> InColumnRef)
```

AST с фрагментами · строки 179–225

```
180 Инициализирует — : FBaseTableColumnSorter(InColumnRef)
182 Вызывает ensure(InColumnRef->GetDataType() == ETableCellDataType::Bool)
184 Записывает в AscendingCompareDelegate значение [&Column = *InColumnRef, this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const TOptional<FTableCellValue> OptionalValueA = Column.GetValue(*A); const TOptional<FTableCellValue> OptionalValueB = Column.GetValue(*B); const bool ValueA = OptionalValueA.IsSet() ? OptionalValueA.GetValue().Bool : false; const bool ValueB = OptionalValueB.IsSet() ? OptionalValueB.GetValue().Bool : false; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by value (ascending). return ValueA < ValueB; } }
205 Записывает в DescendingCompareDelegate значение [&Column = *InColumnRef, this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const TOptional<FTableCellValue> OptionalValueA = Column.GetValue(*A); const TOptional<FTableCellValue> OptionalValueB = Column.GetValue(*B); const bool ValueA = OptionalValueA.IsSet() ? OptionalValueA.GetValue().Bool : false; const bool ValueB = OptionalValueB.IsSet() ? OptionalValueB.GetValue().Bool : false; if (ValueA == ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by value (descending). return ValueB < ValueA; } }
```

<a id="sym-983419"></a>

## UE::Insights::FSorterByBoolValue::FSorterByBoolValue::__anoncdd3f6cf0502

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 185 · function

```
bool UE::Insights::FSorterByBoolValue::FSorterByBoolValue::__anoncdd3f6cf0502(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 185–203

```
184 Захват лямбды — [&Column = *InColumnRef, this]
186 Фрагмент с неоднозначным синтаксисом — INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const
188 Объявляет — TOptional<FTableCellValue> OptionalValueA = Column.GetValue(*A);
189 Объявляет — const TOptional<FTableCellValue> OptionalValueB = Column.GetValue(*B);
191 Объявляет — const bool ValueA = OptionalValueA.IsSet() ? OptionalValueA.GetValue().Bool : false;
192 Объявляет — const bool ValueB = OptionalValueB.IsSet() ? OptionalValueB.GetValue().Bool : false;
194 Если (ValueA == ValueB)
196   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
198 Иначе
201   Возвращает ValueA < ValueB
```

<a id="sym-983420"></a>

## UE::Insights::FSorterByBoolValue::FSorterByBoolValue::__anoncdd3f6cf0602

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 206 · function

```
bool UE::Insights::FSorterByBoolValue::FSorterByBoolValue::__anoncdd3f6cf0602(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 206–224

```
205 Захват лямбды — [&Column = *InColumnRef, this]
207 Фрагмент с неоднозначным синтаксисом — INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const
209 Объявляет — TOptional<FTableCellValue> OptionalValueA = Column.GetValue(*A);
210 Объявляет — const TOptional<FTableCellValue> OptionalValueB = Column.GetValue(*B);
212 Объявляет — const bool ValueA = OptionalValueA.IsSet() ? OptionalValueA.GetValue().Bool : false;
213 Объявляет — const bool ValueB = OptionalValueB.IsSet() ? OptionalValueB.GetValue().Bool : false;
215 Если (ValueA == ValueB)
217   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
219 Иначе
222   Возвращает ValueB < ValueA
```

<a id="sym-983421"></a>

## UE::Insights::FSorterByInt64Value::FSorterByInt64Value

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 231 · function

```
UE::Insights::FSorterByInt64Value::FSorterByInt64Value(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 231–235

```
232 Инициализирует — : FBaseTableColumnSorter(InColumnRef)
234 Вызывает ensure(InColumnRef->GetDataType() == ETableCellDataType::Int64)
```

<a id="sym-983422"></a>

## UE::Insights::FSorterByInt64Value::Sort

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 239 · function

```
void UE::Insights::FSorterByInt64Value::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 239–309

```
244 Объявляет — const FTableColumn& Column = *ColumnRef;
246 Объявляет — const int32 NumElements = NodesToSort.Num();
248 Операция — struct FSortElement { const FBaseTreeNodePtr NodePtr; int64 Value; }
253 Объявляет — TArray<FSortElement> ElementsToSort;
256 Вызывает ElementsToSort.Reset(NumElements)
257 Перебор — for (const FBaseTreeNodePtr& NodePtr : NodesToSort)
259   Если (ShouldCancelSort())
261     Завершает вызов без значения
264   Объявляет — const TOptional<FTableCellValue> OptionalValue = Column.GetValue(*NodePtr);
265   Объявляет — const int64 Value = OptionalValue.IsSet() ? OptionalValue.GetValue().Int64 : 0;
266   Вызывает ElementsToSort.Add({ NodePtr, Value })
268 Вызывает ensure(ElementsToSort.Num() == NumElements)
270 Если (SortMode == ESortMode::Ascending)
272   Вызывает ElementsToSort.Sort([this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.Value == B.Value) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } else { // Sort by value (ascending). return A.Value < B.Value; } })
287 Иначе
289   Вызывает ElementsToSort.Sort([this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.Value == B.Value) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } else { // Sort by value (descending). return B.Value < A.Value; } })
305 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
307   Записывает в NodesToSort[Index] значение ElementsToSort[Index].NodePtr
```

<a id="sym-983423"></a>

## UE::Insights::FSorterByInt64Value::Sort::__anoncdd3f6cf0702

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 273 · function

```
bool UE::Insights::FSorterByInt64Value::Sort::__anoncdd3f6cf0702(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 273–285

```
272 Захват лямбды — [this]
274 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
276 Если (A.Value == B.Value)
278   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
280 Иначе
283   Возвращает A.Value < B.Value
```

<a id="sym-983424"></a>

## UE::Insights::FSorterByInt64Value::Sort::__anoncdd3f6cf0802

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 290 · function

```
bool UE::Insights::FSorterByInt64Value::Sort::__anoncdd3f6cf0802(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 290–302

```
289 Захват лямбды — [this]
291 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
293 Если (A.Value == B.Value)
295   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
297 Иначе
300   Возвращает B.Value < A.Value
```

<a id="sym-983425"></a>

## UE::Insights::FSorterByFloatValue::FSorterByFloatValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 315 · function

```
UE::Insights::FSorterByFloatValue::FSorterByFloatValue(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 315–319

```
316 Инициализирует — : FBaseTableColumnSorter(InColumnRef)
318 Вызывает ensure(InColumnRef->GetDataType() == ETableCellDataType::Float)
```

<a id="sym-983426"></a>

## UE::Insights::FSorterByFloatValue::Sort

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 323 · function

```
void UE::Insights::FSorterByFloatValue::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 323–393

```
328 Объявляет — const FTableColumn& Column = *ColumnRef;
330 Объявляет — const int32 NumElements = NodesToSort.Num();
332 Операция — struct FSortElement { const FBaseTreeNodePtr NodePtr; float Value; }
337 Объявляет — TArray<FSortElement> ElementsToSort;
340 Вызывает ElementsToSort.Reset(NumElements)
341 Перебор — for (const FBaseTreeNodePtr& NodePtr : NodesToSort)
343   Если (ShouldCancelSort())
345     Завершает вызов без значения
348   Объявляет — const TOptional<FTableCellValue> OptionalValue = Column.GetValue(*NodePtr);
349   Объявляет — const float Value = OptionalValue.IsSet() ? OptionalValue.GetValue().Float : 0.0f;
350   Вызывает ElementsToSort.Add({ NodePtr, Value })
352 Вызывает ensure(ElementsToSort.Num() == NumElements)
354 Если (SortMode == ESortMode::Ascending)
356   Вызывает ElementsToSort.Sort([this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.Value == B.Value) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } else { // Sort by value (ascending). return A.Value < B.Value; } })
371 Иначе
373   Вызывает ElementsToSort.Sort([this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.Value == B.Value) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } else { // Sort by value (descending). return B.Value < A.Value; } })
389 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
391   Записывает в NodesToSort[Index] значение ElementsToSort[Index].NodePtr
```

<a id="sym-983427"></a>

## UE::Insights::FSorterByFloatValue::Sort::__anoncdd3f6cf0902

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 357 · function

```
bool UE::Insights::FSorterByFloatValue::Sort::__anoncdd3f6cf0902(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 357–369

```
356 Захват лямбды — [this]
358 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
360 Если (A.Value == B.Value)
362   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
364 Иначе
367   Возвращает A.Value < B.Value
```

<a id="sym-983428"></a>

## UE::Insights::FSorterByFloatValue::Sort::__anoncdd3f6cf0a02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 374 · function

```
bool UE::Insights::FSorterByFloatValue::Sort::__anoncdd3f6cf0a02(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 374–386

```
373 Захват лямбды — [this]
375 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
377 Если (A.Value == B.Value)
379   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
381 Иначе
384   Возвращает B.Value < A.Value
```

<a id="sym-983429"></a>

## UE::Insights::FSorterByDoubleValue::FSorterByDoubleValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 399 · function

```
UE::Insights::FSorterByDoubleValue::FSorterByDoubleValue(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 399–403

```
400 Инициализирует — : FBaseTableColumnSorter(InColumnRef)
402 Вызывает ensure(InColumnRef->GetDataType() == ETableCellDataType::Double)
```

<a id="sym-983430"></a>

## UE::Insights::FSorterByDoubleValue::Sort

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 407 · function

```
void UE::Insights::FSorterByDoubleValue::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 407–477

```
412 Объявляет — const FTableColumn& Column = *ColumnRef;
414 Объявляет — const int32 NumElements = NodesToSort.Num();
416 Операция — struct FSortElement { const FBaseTreeNodePtr NodePtr; double Value; }
421 Объявляет — TArray<FSortElement> ElementsToSort;
424 Вызывает ElementsToSort.Reset(NumElements)
425 Перебор — for (const FBaseTreeNodePtr& NodePtr : NodesToSort)
427   Если (ShouldCancelSort())
429     Завершает вызов без значения
432   Объявляет — const TOptional<FTableCellValue> OptionalValue = Column.GetValue(*NodePtr);
433   Объявляет — const double Value = OptionalValue.IsSet() ? OptionalValue.GetValue().Double : 0.0;
434   Вызывает ElementsToSort.Add({ NodePtr, Value })
436 Вызывает ensure(ElementsToSort.Num() == NumElements)
438 Если (SortMode == ESortMode::Ascending)
440   Вызывает ElementsToSort.Sort([this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.Value == B.Value) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } else { // Sort by value (ascending). return A.Value < B.Value; } })
455 Иначе
457   Вызывает ElementsToSort.Sort([this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.Value == B.Value) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } else { // Sort by value (descending). return B.Value < A.Value; } })
473 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
475   Записывает в NodesToSort[Index] значение ElementsToSort[Index].NodePtr
```

<a id="sym-983431"></a>

## UE::Insights::FSorterByDoubleValue::Sort::__anoncdd3f6cf0b02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 441 · function

```
bool UE::Insights::FSorterByDoubleValue::Sort::__anoncdd3f6cf0b02(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 441–453

```
440 Захват лямбды — [this]
442 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
444 Если (A.Value == B.Value)
446   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
448 Иначе
451   Возвращает A.Value < B.Value
```

<a id="sym-983432"></a>

## UE::Insights::FSorterByDoubleValue::Sort::__anoncdd3f6cf0c02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 458 · function

```
bool UE::Insights::FSorterByDoubleValue::Sort::__anoncdd3f6cf0c02(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 458–470

```
457 Захват лямбды — [this]
459 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
461 Если (A.Value == B.Value)
463   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
465 Иначе
468   Возвращает B.Value < A.Value
```

<a id="sym-983433"></a>

## UE::Insights::FSorterByCStringValue::FSorterByCStringValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 483 · function

```
UE::Insights::FSorterByCStringValue::FSorterByCStringValue(TSharedRef<FTableColumn> InColumnRef)
```

AST с фрагментами · строки 483–551

```
484 Инициализирует — : FBaseTableColumnSorter(InColumnRef)
486 Вызывает ensure(InColumnRef->GetDataType() == ETableCellDataType::CString)
488 Записывает в AscendingCompareDelegate значение [&Column = *InColumnRef, this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const TOptional<FTableCellValue> OptionalValueA = Column.GetValue(*A); const TOptional<FTableCellValue> OptionalValueB = Column.GetValue(*B); const TCHAR* ValueA = OptionalValueA.IsSet() ? OptionalValueA.GetValue().CString : nullptr; const TCHAR* ValueB = OptionalValueB.IsSet() ? OptionalValueB.GetValue().CString : nullptr; // If any value is nullptr if (!ValueA || !ValueB) { if (!ValueA && !ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } return ValueA < ValueB; } const int32 Compare = FCString::Stricmp(ValueA, ValueB); if (Compare == 0) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by value (ascending). return Compare < 0; } }
520 Записывает в DescendingCompareDelegate значение [&Column = *InColumnRef, this](const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const TOptional<FTableCellValue> OptionalValueA = Column.GetValue(*A); const TOptional<FTableCellValue> OptionalValueB = Column.GetValue(*B); const TCHAR* ValueA = OptionalValueA.IsSet() ? OptionalValueA.GetValue().CString : nullptr; const TCHAR* ValueB = OptionalValueB.IsSet() ? OptionalValueB.GetValue().CString : nullptr; // If any value is nullptr if (!ValueA || !ValueB) { if (!ValueA && !ValueB) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } return ValueA > ValueB; } const int32 Compare = FCString::Stricmp(ValueA, ValueB); if (Compare == 0) { INSIGHTS_DEFAULT_SORTING_NODES(A, B) } else { // Sort by value (descending). return Compare > 0; } }
```

<a id="sym-983434"></a>

## UE::Insights::FSorterByCStringValue::FSorterByCStringValue::__anoncdd3f6cf0d02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 489 · function

```
bool UE::Insights::FSorterByCStringValue::FSorterByCStringValue::__anoncdd3f6cf0d02(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 489–518

```
488 Захват лямбды — [&Column = *InColumnRef, this]
490 Фрагмент с неоднозначным синтаксисом — INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const
492 Объявляет — TOptional<FTableCellValue> OptionalValueA = Column.GetValue(*A);
493 Объявляет — const TOptional<FTableCellValue> OptionalValueB = Column.GetValue(*B);
495 Объявляет — const TCHAR* ValueA = OptionalValueA.IsSet() ? OptionalValueA.GetValue().CString : nullptr;
496 Объявляет — const TCHAR* ValueB = OptionalValueB.IsSet() ? OptionalValueB.GetValue().CString : nullptr;
499 Если (!ValueA || !ValueB)
501   Если (!ValueA && !ValueB)
503     Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
505   Возвращает ValueA < ValueB
508 Объявляет — const int32 Compare = FCString::Stricmp(ValueA, ValueB);
509 Если (Compare == 0)
511   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
513 Иначе
516   Возвращает Compare < 0
```

<a id="sym-983435"></a>

## UE::Insights::FSorterByCStringValue::FSorterByCStringValue::__anoncdd3f6cf0e02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 521 · function

```
bool UE::Insights::FSorterByCStringValue::FSorterByCStringValue::__anoncdd3f6cf0e02(const FBaseTreeNodePtr& A, const FBaseTreeNodePtr& B)
```

Лямбда AST с фрагментами · строки 521–550

```
520 Захват лямбды — [&Column = *InColumnRef, this]
522 Фрагмент с неоднозначным синтаксисом — INSIGHTS_DEFAULT_PRESORTING_NODES(A, B) const
524 Объявляет — TOptional<FTableCellValue> OptionalValueA = Column.GetValue(*A);
525 Объявляет — const TOptional<FTableCellValue> OptionalValueB = Column.GetValue(*B);
527 Объявляет — const TCHAR* ValueA = OptionalValueA.IsSet() ? OptionalValueA.GetValue().CString : nullptr;
528 Объявляет — const TCHAR* ValueB = OptionalValueB.IsSet() ? OptionalValueB.GetValue().CString : nullptr;
531 Если (!ValueA || !ValueB)
533   Если (!ValueA && !ValueB)
535     Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
537   Возвращает ValueA > ValueB
540 Объявляет — const int32 Compare = FCString::Stricmp(ValueA, ValueB);
541 Если (Compare == 0)
543   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A, B)
545 Иначе
548   Возвращает Compare > 0
```

<a id="sym-983436"></a>

## UE::Insights::FSorterByTextValue::FSorterByTextValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 557 · function

```
UE::Insights::FSorterByTextValue::FSorterByTextValue(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 557–561

```
558 Инициализирует — : FBaseTableColumnSorter(InColumnRef)
560 Вызывает ensure(InColumnRef->GetDataType() == ETableCellDataType::Text)
```

<a id="sym-983437"></a>

## UE::Insights::FSorterByTextValue::Sort

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 565 · function

```
void UE::Insights::FSorterByTextValue::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 565–663

```
570 Объявляет — const FTableColumn& Column = *ColumnRef;
572 Объявляет — const int32 NumElements = NodesToSort.Num();
574 Операция — struct FSortElement { const FBaseTreeNodePtr NodePtr; FSetElementId ValueId; }
579 Объявляет — TArray<FSortElement> ElementsToSort;
581 Объявляет — TSet<FString> UniqueValues;
584 Вызывает ElementsToSort.Reset(NumElements)
585 Перебор — for (const FBaseTreeNodePtr& NodePtr : NodesToSort)
587   Если (ShouldCancelSort())
589     Завершает вызов без значения
592   Объявляет — FSetElementId ValueId;
593   Объявляет — TOptional<FTableCellValue> Value = Column.GetValue(*NodePtr);
594   Если (Value.IsSet())
596     Записывает в ValueId значение UniqueValues.Add(Value.GetValue().GetText().ToString())
598   Вызывает ElementsToSort.Add({ NodePtr, ValueId })
600 Вызывает ensure(ElementsToSort.Num() == NumElements)
602 Если (SortMode == ESortMode::Ascending)
604   Вызывает ElementsToSort.Sort([&UniqueValues, this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.ValueId == B.ValueId) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } if (!A.ValueId.IsValidId()) { return true; } if (!B.ValueId.IsValidId()) { return false; } const FString& ValueA = UniqueValues[A.ValueId]; const FString& ValueB = UniqueValues[B.ValueId]; // Sort by value (ascending). return ValueA.Compare(ValueB, ESearchCase::IgnoreCase) <= 0; })
630 Иначе
632   Вызывает ElementsToSort.Sort([&UniqueValues, this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.ValueId == B.ValueId) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } if (!A.ValueId.IsValidId()) { return true; } if (!B.ValueId.IsValidId()) { return false; } const FString& ValueA = UniqueValues[A.ValueId]; const FString& ValueB = UniqueValues[B.ValueId]; // Sort by value (descending). return ValueA.Compare(ValueB, ESearchCase::IgnoreCase) >= 0; })
659 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
661   Записывает в NodesToSort[Index] значение ElementsToSort[Index].NodePtr
```

<a id="sym-983438"></a>

## UE::Insights::FSorterByTextValue::Sort::__anoncdd3f6cf0f02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 605 · function

```
bool UE::Insights::FSorterByTextValue::Sort::__anoncdd3f6cf0f02(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 605–628

```
604 Захват лямбды — [&UniqueValues, this]
606 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
608 Если (A.ValueId == B.ValueId)
610   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
613 Если (!A.ValueId.IsValidId())
615   Возвращает true
618 Если (!B.ValueId.IsValidId())
620   Возвращает false
623 Объявляет — const FString& ValueA = UniqueValues[A.ValueId];
624 Объявляет — const FString& ValueB = UniqueValues[B.ValueId];
627 Возвращает ValueA.Compare(ValueB, ESearchCase::IgnoreCase) <= 0
```

<a id="sym-983439"></a>

## UE::Insights::FSorterByTextValue::Sort::__anoncdd3f6cf1002

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 633 · function

```
bool UE::Insights::FSorterByTextValue::Sort::__anoncdd3f6cf1002(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 633–656

```
632 Захват лямбды — [&UniqueValues, this]
634 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
636 Если (A.ValueId == B.ValueId)
638   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
641 Если (!A.ValueId.IsValidId())
643   Возвращает true
646 Если (!B.ValueId.IsValidId())
648   Возвращает false
651 Объявляет — const FString& ValueA = UniqueValues[A.ValueId];
652 Объявляет — const FString& ValueB = UniqueValues[B.ValueId];
655 Возвращает ValueA.Compare(ValueB, ESearchCase::IgnoreCase) >= 0
```

<a id="sym-983440"></a>

## UE::Insights::FSorterByTextValueWithId::FSorterByTextValueWithId

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 669 · function

```
UE::Insights::FSorterByTextValueWithId::FSorterByTextValueWithId(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 669–673

```
670 Инициализирует — : FBaseTableColumnSorter(InColumnRef)
672 Вызывает ensure(InColumnRef->GetDataType() == ETableCellDataType::Text)
```

<a id="sym-983441"></a>

## UE::Insights::FSorterByTextValueWithId::Sort

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 677 · function

```
void UE::Insights::FSorterByTextValueWithId::Sort(TArray<FBaseTreeNodePtr> & NodesToSort,ESortMode SortMode) const
```

AST с фрагментами · строки 677–787

```
682 Объявляет — const FTableColumn& Column = *ColumnRef;
684 Объявляет — const int32 NumElements = NodesToSort.Num();
686 Операция — struct FSortElement { const FBaseTreeNodePtr NodePtr; int32 ValueIndex; }
691 Объявляет — TArray<FSortElement> ElementsToSort;
693 Объявляет — TArray<FString> UniqueValues;
694 Объявляет — TMap<uint64, int32> UniqueValuesMap;
697 Вызывает ElementsToSort.Reset(NumElements)
698 Перебор — for (const FBaseTreeNodePtr& NodePtr : NodesToSort)
700   Если (ShouldCancelSort())
702     Завершает вызов без значения
705   Объявляет — int32 ValueIndex = -1;
706   Объявляет — uint64 ValueId = Column.GetValueId(*NodePtr);
707   Объявляет — const int32* IndexPtr = UniqueValuesMap.Find(ValueId);
708   Если (IndexPtr)
710     Записывает в ValueIndex значение *IndexPtr
712   Иначе
714     Объявляет — TOptional<FTableCellValue> Value = Column.GetValue(*NodePtr);
715     Если (Value.IsSet())
717       Записывает в ValueIndex значение UniqueValues.Num()
718       Вызывает UniqueValues.Add(Value.GetValue().GetText().ToString())
720     Вызывает UniqueValuesMap.Add(ValueId, ValueIndex)
722   Вызывает ElementsToSort.Add({ NodePtr, ValueIndex })
724 Вызывает ensure(ElementsToSort.Num() == NumElements)
726 Если (SortMode == ESortMode::Ascending)
728   Вызывает ElementsToSort.Sort([&UniqueValues, this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.ValueIndex == B.ValueIndex) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } if (A.ValueIndex < 0) { return true; } if (B.ValueIndex < 0) { return false; } const FString& ValueA = UniqueValues[A.ValueIndex]; const FString& ValueB = UniqueValues[B.ValueIndex]; // Sort by value (ascending). return ValueA.Compare(ValueB, ESearchCase::IgnoreCase) <= 0; })
754 Иначе
756   Вызывает ElementsToSort.Sort([&UniqueValues, this](const FSortElement& A, const FSortElement& B) -> bool { INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr) if (A.ValueIndex == B.ValueIndex) { INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr) } if (A.ValueIndex < 0) { return true; } if (B.ValueIndex < 0) { return false; } const FString& ValueA = UniqueValues[A.ValueIndex]; const FString& ValueB = UniqueValues[B.ValueIndex]; // Sort by value (descending). return ValueA.Compare(ValueB, ESearchCase::IgnoreCase) >= 0; })
783 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
785   Записывает в NodesToSort[Index] значение ElementsToSort[Index].NodePtr
```

<a id="sym-983442"></a>

## UE::Insights::FSorterByTextValueWithId::Sort::__anoncdd3f6cf1102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 729 · function

```
bool UE::Insights::FSorterByTextValueWithId::Sort::__anoncdd3f6cf1102(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 729–752

```
728 Захват лямбды — [&UniqueValues, this]
730 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
732 Если (A.ValueIndex == B.ValueIndex)
734   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
737 Если (A.ValueIndex < 0)
739   Возвращает true
742 Если (B.ValueIndex < 0)
744   Возвращает false
747 Объявляет — const FString& ValueA = UniqueValues[A.ValueIndex];
748 Объявляет — const FString& ValueB = UniqueValues[B.ValueIndex];
751 Возвращает ValueA.Compare(ValueB, ESearchCase::IgnoreCase) <= 0
```

<a id="sym-983443"></a>

## UE::Insights::FSorterByTextValueWithId::Sort::__anoncdd3f6cf1202

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableCellValueSorter.cpp, строка 757 · function

```
bool UE::Insights::FSorterByTextValueWithId::Sort::__anoncdd3f6cf1202(const FSortElement& A, const FSortElement& B)
```

Лямбда AST с фрагментами · строки 757–780

```
756 Захват лямбды — [&UniqueValues, this]
758 Вызывает INSIGHTS_DEFAULT_PRESORTING_NODES(A.NodePtr, B.NodePtr)
760 Если (A.ValueIndex == B.ValueIndex)
762   Вызывает INSIGHTS_DEFAULT_SORTING_NODES(A.NodePtr, B.NodePtr)
765 Если (A.ValueIndex < 0)
767   Возвращает true
770 Если (B.ValueIndex < 0)
772   Возвращает false
775 Объявляет — const FString& ValueA = UniqueValues[A.ValueIndex];
776 Объявляет — const FString& ValueB = UniqueValues[B.ValueIndex];
779 Возвращает ValueA.Compare(ValueB, ESearchCase::IgnoreCase) >= 0
```

<a id="sym-983444"></a>

## UE::Insights::FTableColumn::GetDefaultValueGetter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 19 · function

```
TSharedRef<ITableCellValueGetter> UE::Insights::FTableColumn::GetDefaultValueGetter()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FTableCellValueGetter>()
```

<a id="sym-983445"></a>

## UE::Insights::FTableColumn::GetValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 26 · function

```
const TOptional<FTableCellValue> UE::Insights::FTableColumn::GetValue(const FBaseTreeNode & InNode) const
```

Возвращает результат ValueGetter->GetValue с аргументами *this, InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает ValueGetter->GetValue(*this, InNode)
```

<a id="sym-983446"></a>

## UE::Insights::FTableColumn::GetValueId

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 33 · function

```
uint64 UE::Insights::FTableColumn::GetValueId(const FBaseTreeNode & InNode) const
```

Возвращает результат ValueGetter->GetValueId с аргументами *this, InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает ValueGetter->GetValueId(*this, InNode)
```

<a id="sym-983447"></a>

## UE::Insights::FTableColumn::GetDefaultValueFormatter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 40 · function

```
TSharedRef<ITableCellValueFormatter> UE::Insights::FTableColumn::GetDefaultValueFormatter()
```

AST · строки 40–43

```
42 Возвращает MakeShared<FTableCellValueFormatter>()
```

<a id="sym-983448"></a>

## UE::Insights::FTableColumn::GetValueAsText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 47 · function

```
FText UE::Insights::FTableColumn::GetValueAsText(const FBaseTreeNode & InNode) const
```

Возвращает результат ValueFormatter->FormatValue с аргументами *this, InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ValueFormatter->FormatValue(*this, InNode)
```

<a id="sym-983449"></a>

## UE::Insights::FTableColumn::GetValueAsTooltipText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 54 · function

```
FText UE::Insights::FTableColumn::GetValueAsTooltipText(const FBaseTreeNode & InNode) const
```

Возвращает результат ValueFormatter->FormatValueForTooltip с аргументами *this, InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает ValueFormatter->FormatValueForTooltip(*this, InNode)
```

<a id="sym-983450"></a>

## UE::Insights::FTableColumn::GetValueAsGroupingText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 61 · function

```
FText UE::Insights::FTableColumn::GetValueAsGroupingText(const FBaseTreeNode & InNode) const
```

Возвращает результат ValueFormatter->FormatValueForGrouping с аргументами *this, InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ValueFormatter->FormatValueForGrouping(*this, InNode)
```

<a id="sym-983451"></a>

## UE::Insights::FTableColumn::CopyValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 68 · function

```
FText UE::Insights::FTableColumn::CopyValue(const FBaseTreeNode & InNode) const
```

Возвращает результат ValueFormatter->CopyValue с аргументами *this, InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает ValueFormatter->CopyValue(*this, InNode)
```

<a id="sym-983452"></a>

## UE::Insights::FTableColumn::CopyTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 75 · function

```
FText UE::Insights::FTableColumn::CopyTooltip(const FBaseTreeNode & InNode) const
```

Возвращает результат ValueFormatter->CopyTooltip с аргументами *this, InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает ValueFormatter->CopyTooltip(*this, InNode)
```

<a id="sym-983453"></a>

## UE::Insights::TrimEndingZero

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 82 · function

```
void UE::Insights::TrimEndingZero(FString & Str)
```

AST · строки 82–103

```
84 Объявляет — const TCHAR* Start = *Str;
85 Объявляет — const TCHAR* End = Start + Str.Len();
86 Объявляет — const TCHAR* Data = End;
87 Цикл с условием — while (Data != Start)
89   Операция — --Data
90   Если (*Data != TEXT('0'))
92     Выходит из ближайшего цикла или switch — break;
95 Если (Data != End)
97   Если (*Data == TEXT('.'))
99     Операция — --Data
101   Вызывает Str.LeftInline(static_cast<int32>(Data - Start + 1))
```

<a id="sym-983454"></a>

## UE::Insights::FTableColumn::GetValueAsSerializableString

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableColumn.cpp, строка 105 · function

```
FString UE::Insights::FTableColumn::GetValueAsSerializableString(const FBaseTreeNode & InNode) const
```

AST · строки 105–177

```
107 Объявляет — const TOptional<FTableCellValue> Value = GetValue(InNode);
108 Если (!Value.IsSet())
110   Возвращает FString()
112 Выбор ветви — switch (Value->DataType)
114   Ветка ETableCellDataType::Double
116     Объявляет — const double DblValue = Value->AsDouble();
117     Если (DblValue == 0.0)
119       Возвращает FString("0")
121     Иначе
121       Если (DblValue == +DBL_MAX || DblValue == +std::numeric_limits<double>::infinity())
123         Возвращает FString("+inf")
125       Иначе
125         Если (DblValue == -DBL_MAX || DblValue == -std::numeric_limits<double>::infinity())
127           Возвращает FString("-inf")
129         Иначе
129           Если (std::isnan(DblValue))
131             Возвращает FString("nan")
133           Иначе
135             Объявляет — FString Str = FString::Printf(TEXT("%.9f"), DblValue);
136             Вызывает TrimEndingZero(Str)
137             Возвращает Str
140   Ветка ETableCellDataType::Float
142     Объявляет — const float FltValue = Value->AsFloat();
143     Если (FltValue == 0.0f)
145       Возвращает FString("0")
147     Иначе
147       Если (FltValue == +FLT_MAX || FltValue == +std::numeric_limits<float>::infinity())
149         Возвращает FString("+inf")
151       Иначе
151         Если (FltValue == -FLT_MAX || FltValue == -std::numeric_limits<float>::infinity())
153           Возвращает FString("-inf")
155         Иначе
155           Если (std::isnan(FltValue))
157             Возвращает FString("nan")
159           Иначе
161             Объявляет — FString Str = FString::Printf(TEXT("%.6f"), FltValue);
162             Вызывает TrimEndingZero(Str)
163             Возвращает Str
166   Ветка ETableCellDataType::Int64
167     Возвращает FString::Printf(TEXT("%lli"), Value->AsInt64())
168   Ветка ETableCellDataType::Bool
169     Возвращает Value->AsBool() ? FString("true") : FString("false")
170   Ветка ETableCellDataType::CString
171     Возвращает Value->AsString()
172   Ветка ETableCellDataType::Text
173     Возвращает Value->AsText().ToString()
174   Ветка default
175     Возвращает GetValueAsText(InNode).ToString()
```

<a id="sym-983455"></a>

## UE::Insights::FTableImporter::FTableImporter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 32 · function

```
UE::Insights::FTableImporter::FTableImporter(FName InLogListingName)
```

AST · строки 32–35

```
33 Инициализирует — : LogListingName(InLogListingName)
34 Пустое тело функции.
```

<a id="sym-983456"></a>

## UE::Insights::FTableImporter::~FTableImporter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 39 · function

```
UE::Insights::FTableImporter::~FTableImporter()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-983457"></a>

## UE::Insights::FTableImporter::StartImportProcess

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 45 · function

```
void UE::Insights::FTableImporter::StartImportProcess()
```

AST · строки 45–80

```
47 Объявляет — TArray<FString> Filenames;
48 Объявляет — bool bDialogResult = false;
50 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
51 Если (DesktopPlatform)
53   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
54   Объявляет — const FString DefaultFile = TEXT("");
55   Записывает в bDialogResult значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ImportTableTitle", "Import Table").ToString(), DefaultPath, DefaultFile, TEXT("Comma-Separated Values (*.csv)|*.csv|Tab-Separated Values (*.tsv)|*.tsv"), EFileDialogFlags::None, Filenames )
66 Если (!bDialogResult)
68   Завершает вызов без значения
71 Если (Filenames.Num() != 1)
73   Объявляет — FMessageLog ReportMessageLog(LogListingName);
74   Вызывает ReportMessageLog.Error(LOCTEXT("NotSingleFile", "A single file can be imported at a time!"))
75   Вызывает ReportMessageLog.Notify()
76   Завершает вызов без значения
79 Вызывает ImportFile(Filenames[0])
```

<a id="sym-983458"></a>

## UE::Insights::FTableImporter::ImportFile

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 84 · function

```
void UE::Insights::FTableImporter::ImportFile(const FString & Filename)
```

AST · строки 84–96

```
86 Объявляет — using namespace TraceServices;
88 Объявляет — FName TableId = GetTableID(Filename);
89 Вызывает DisplayImportTable(TableId)
91 Вызывает FTableImportService::ImportTable(Filename, TableId, [this](TSharedPtr<FTableImportCallbackParams> Params) { this->TableImportServiceCallback(Params); })
```

<a id="sym-983459"></a>

## UE::Insights::FTableImporter::ImportFile::__anon2511fe850102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 93 · function

```
UE::Insights::FTableImporter::ImportFile::__anon2511fe850102(TSharedPtr<FTableImportCallbackParams> Params)
```

Лямбда AST · строки 93–95

```
93 Захват лямбды — [this]
94 Вызывает this->TableImportServiceCallback(Params)
```

<a id="sym-983460"></a>

## UE::Insights::FTableImporter::StartDiffProcess

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 100 · function

```
void UE::Insights::FTableImporter::StartDiffProcess()
```

AST · строки 100–155

```
102 Объявляет — TArray<FString> Filenames;
103 Объявляет — bool bDialogResult = false;
105 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
106 Если (DesktopPlatform)
108   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
109   Объявляет — const FString DefaultFile = TEXT("");
110   Записывает в bDialogResult значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("DiffTableTitle", "Choose Tables").ToString(), DefaultPath, DefaultFile, TEXT("Comma-Separated Values (*.csv)|*.csv|Tab-Separated Values (*.tsv)|*.tsv"), EFileDialogFlags::Multiple, Filenames )
121 Если (!bDialogResult)
123   Завершает вызов без значения
126 Если (DesktopPlatform && Filenames.Num() < 2)
128   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
129   Объявляет — const FString DefaultFile = TEXT("");
130   Записывает в bDialogResult значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("DiffTableBTitle", "Choose Table B").ToString(), DefaultPath, DefaultFile, TEXT("Comma-Separated Values (*.csv)|*.csv|Tab-Separated Values (*.tsv)|*.tsv"), EFileDialogFlags::None, Filenames )
141 Если (!bDialogResult)
143   Завершает вызов без значения
146 Если (Filenames.Num() != 2)
148   Объявляет — FMessageLog ReportMessageLog(LogListingName);
149   Вызывает ReportMessageLog.Error(LOCTEXT("NotEnoughFilesSelected", "Exactly 2 files are required to be chosen!"))
150   Вызывает ReportMessageLog.Notify()
151   Завершает вызов без значения
154 Вызывает DiffFiles(Filenames[0], Filenames[1])
```

<a id="sym-983461"></a>

## UE::Insights::FTableImporter::DiffFiles

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 159 · function

```
void UE::Insights::FTableImporter::DiffFiles(const FString & FilenameA,const FString & FilenameB)
```

AST · строки 159–209

```
161 Объявляет — using namespace TraceServices;
163 Объявляет — FName TableViewID = GetTableID(FilenameA+TEXT(",")+FilenameB);
164 Вызывает DisplayDiffTable(TableViewID)
166 Вызывает FTableImportService::ImportTable(FilenameA, TableViewID, [this, Name = FilenameA](TSharedPtr<FTableImportCallbackParams> Params) { ensure(Params.IsValid()); if (const FOpenTableTabData* TableViewPtr = OpenTablesMap.Find(Params->TableId)) { TSharedPtr<SUntypedDiffTableTreeView> TableView = StaticCastSharedPtr<SUntypedDiffTableTreeView>(TableViewPtr->TableTreeView); if (Params->Result == TraceServices::ETableImportResult::ESuccess) { TableView->UpdateSourceTableA(Name, Params->Table); } else { FMessageLog ReportMessageLog(LogListingName); ReportMessageLog.AddMessages(Params->Messages); ReportMessageLog.Notify(); } } })
188 Вызывает FTableImportService::ImportTable(FilenameB, TableViewID, [this, Name = FilenameB](TSharedPtr<FTableImportCallbackParams> Params) { ensure(Params.IsValid()); if (const FOpenTableTabData* TableViewPtr = OpenTablesMap.Find(Params->TableId)) { TSharedPtr<SUntypedDiffTableTreeView> TableView = StaticCastSharedPtr<SUntypedDiffTableTreeView>(TableViewPtr->TableTreeView); if (Params->Result == TraceServices::ETableImportResult::ESuccess) { TableView->UpdateSourceTableB(Name, Params->Table); } else { FMessageLog ReportMessageLog(LogListingName); ReportMessageLog.AddMessages(Params->Messages); ReportMessageLog.Notify(); } } })
```

<a id="sym-983462"></a>

## UE::Insights::FTableImporter::DiffFiles::__anon2511fe850202

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 168 · function

```
UE::Insights::FTableImporter::DiffFiles::__anon2511fe850202(TSharedPtr<FTableImportCallbackParams> Params)
```

Лямбда AST · строки 168–186

```
167 Захват лямбды — [this, Name = FilenameA]
169 Вызывает ensure(Params.IsValid())
171 Если (const FOpenTableTabData* TableViewPtr = OpenTablesMap.Find(Params->TableId))
173   Объявляет — TSharedPtr<SUntypedDiffTableTreeView> TableView = StaticCastSharedPtr<SUntypedDiffTableTreeView>(TableViewPtr->TableTreeView);
175   Если (Params->Result == TraceServices::ETableImportResult::ESuccess)
177     Вызывает TableView->UpdateSourceTableA(Name, Params->Table)
179   Иначе
181     Объявляет — FMessageLog ReportMessageLog(LogListingName);
182     Вызывает ReportMessageLog.AddMessages(Params->Messages)
183     Вызывает ReportMessageLog.Notify()
```

<a id="sym-983463"></a>

## UE::Insights::FTableImporter::DiffFiles::__anon2511fe850302

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 190 · function

```
UE::Insights::FTableImporter::DiffFiles::__anon2511fe850302(TSharedPtr<FTableImportCallbackParams> Params)
```

Лямбда AST · строки 190–208

```
189 Захват лямбды — [this, Name = FilenameB]
191 Вызывает ensure(Params.IsValid())
193 Если (const FOpenTableTabData* TableViewPtr = OpenTablesMap.Find(Params->TableId))
195   Объявляет — TSharedPtr<SUntypedDiffTableTreeView> TableView = StaticCastSharedPtr<SUntypedDiffTableTreeView>(TableViewPtr->TableTreeView);
197   Если (Params->Result == TraceServices::ETableImportResult::ESuccess)
199     Вызывает TableView->UpdateSourceTableB(Name, Params->Table)
201   Иначе
203     Объявляет — FMessageLog ReportMessageLog(LogListingName);
204     Вызывает ReportMessageLog.AddMessages(Params->Messages)
205     Вызывает ReportMessageLog.Notify()
```

<a id="sym-983464"></a>

## UE::Insights::FTableImporter::DisplayImportTable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 213 · function

```
void UE::Insights::FTableImporter::DisplayImportTable(FName TableViewID)
```

AST · строки 213–235

```
215 Объявляет — FText ImportTableTreeViewTabDisplayName;
216 Объявляет — FString FileName = FPaths::GetCleanFilename(TableViewID.GetPlainNameString());
217 Если (TableViewID.GetNumber())
219   Записывает в ImportTableTreeViewTabDisplayName значение FText::Format(LOCTEXT("TableImportTool.ImportTableTreeViewTabDisplayName", "{0}({1})"), FText::FromString(FileName), FText::AsNumber(TableViewID.GetNumber()))
223 Иначе
225   Записывает в ImportTableTreeViewTabDisplayName значение FText::FromString(FileName)
228 Объявляет — FString TooltipText = FPaths::ConvertRelativePathToFull(TableViewID.GetPlainNameString());
229 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TableViewID, FOnSpawnTab::CreateSP(this, &FTableImporter::SpawnTab_TableImportTreeView, TableViewID, ImportTableTreeViewTabDisplayName)) .SetDisplayName(ImportTableTreeViewTabDisplayName) .SetTooltipText(FText::FromString(TooltipText)) .SetIcon(FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.TableTreeView"))
234 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TableViewID)
```

<a id="sym-983465"></a>

## UE::Insights::FTableImporter::DisplayDiffTable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 239 · function

```
void UE::Insights::FTableImporter::DisplayDiffTable(FName TableViewID)
```

AST · строки 239–275

```
241 Объявляет — FText ImportTableTreeViewTabDisplayName;
242 Объявляет — TArray<FString> Filenames;
243 Вызывает ensure(TableViewID.GetPlainNameString().ParseIntoArray(Filenames, TEXT(",")) == 2)
245 Объявляет — const FText FilenameA = FText::FromString(FPaths::GetCleanFilename(Filenames[0]));
246 Объявляет — const FText FilenameB = FText::FromString(FPaths::GetCleanFilename(Filenames[1]));
248 Если (TableViewID.GetNumber())
250   Записывает в ImportTableTreeViewTabDisplayName значение FText::Format( LOCTEXT("TableImportTool.DiffTablesNumericTreeViewTabDisplayName", "{0} vs {1} ({2})"), FilenameA, FilenameB, FText::AsNumber(TableViewID.GetNumber()))
256 Иначе
258   Записывает в ImportTableTreeViewTabDisplayName значение FText::Format( LOCTEXT("TableImportTool.DiffTablesTableTreeViewTabDisplayName", "{0} vs {1}"), FilenameA, FilenameB)
263 Объявляет — const FText ImportTableTreeViewTabTooltipText = FText::Format( LOCTEXT("TableImportTool.DiffTablesTableTreeViewTabTooltip", "{0} vs {1}"), FilenameA, FilenameB);
268 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TableViewID, FOnSpawnTab::CreateSP(this, &FTableImporter::SpawnTab_TableDiffTreeView, TableViewID, ImportTableTreeViewTabDisplayName)) .SetDisplayName(ImportTableTreeViewTabDisplayName) .SetTooltipText(ImportTableTreeViewTabTooltipText) .SetIcon(FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.TableTreeView"))
274 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TableViewID)
```

<a id="sym-983466"></a>

## UE::Insights::FTableImporter::TableImportServiceCallback

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 279 · function

```
void UE::Insights::FTableImporter::TableImportServiceCallback(TSharedPtr<TraceServices::FTableImportCallbackParams> Params)
```

AST · строки 279–300

```
281 Вызывает ensure(Params.IsValid())
283 Объявляет — const FOpenTableTabData* TableViewPtr = OpenTablesMap.Find(Params->TableId);
284 Если (TableViewPtr)
286   Объявляет — TSharedPtr<SUntypedTableTreeView> TableView = TableViewPtr->TableTreeView;
287   Вызывает TableView->ClearCurrentOperationNameOverride()
289   Если (Params->Result == TraceServices::ETableImportResult::ESuccess)
291     Вызывает TableView->UpdateSourceTable(Params->Table)
293   Иначе
295     Объявляет — FMessageLog ReportMessageLog(LogListingName);
296     Вызывает ReportMessageLog.AddMessages(Params->Messages)
297     Вызывает ReportMessageLog.Notify()
```

<a id="sym-983467"></a>

## UE::Insights::FTableImporter::SpawnTab_TableImportTreeView

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 305 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::FTableImporter::SpawnTab_TableImportTreeView(const FSpawnTabArgs & Args,FName TableViewID,FText InDisplayName)
```

AST · строки 305–331

```
307 Объявляет — TSharedRef<FUntypedTable> UntypedTable = MakeShared<Insights::FUntypedTable>();
308 Вызывает UntypedTable->Reset()
309 Вызывает UntypedTable->SetDisplayName(InDisplayName)
311 Объявляет — TSharedPtr<SUntypedTableTreeView> TableTreeView;
313 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(TableTreeView, SUntypedTableTreeView, UntypedTable) .RunInAsyncMode(true) ];
321 Вызывает TableTreeView->SetCurrentOperationNameOverride(LOCTEXT("TableImportMessage", "Importing Data"))
323 Объявляет — FOpenTableTabData OpenTabData;
324 Записывает в OpenTabData.TableTreeView значение TableTreeView
325 Записывает в OpenTabData.Tab значение DockTab
327 Вызывает OpenTablesMap.Add(TableViewID, OpenTabData)
328 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP(this, &FTableImporter::OnTableImportTreeViewTabClosed))
330 Возвращает DockTab
```

<a id="sym-983468"></a>

## UE::Insights::FTableImporter::SpawnTab_TableDiffTreeView

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 337 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SDockTab> UE::Insights::FTableImporter::SpawnTab_TableDiffTreeView(const FSpawnTabArgs & Args,FName TableViewID,FText InDisplayName)
```

AST · строки 337–363

```
339 Объявляет — TSharedRef<FUntypedTable> UntypedTable = MakeShared<Insights::FUntypedTable>();
340 Вызывает UntypedTable->Reset()
341 Вызывает UntypedTable->SetDisplayName(InDisplayName)
343 Объявляет — TSharedPtr<Insights::SUntypedDiffTableTreeView> TableTreeView;
345 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .ShouldAutosize(false) .TabRole(ETabRole::PanelTab) [ SAssignNew(TableTreeView, SUntypedDiffTableTreeView, UntypedTable) .RunInAsyncMode(true) ];
353 Вызывает TableTreeView->SetCurrentOperationNameOverride(LOCTEXT("TableImportMessage", "Importing Data"))
355 Объявляет — FOpenTableTabData OpenTabData;
356 Записывает в OpenTabData.TableTreeView значение TableTreeView
357 Записывает в OpenTabData.Tab значение DockTab
359 Вызывает OpenTablesMap.Add(TableViewID, OpenTabData)
360 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP(this, &FTableImporter::OnTableImportTreeViewTabClosed))
362 Возвращает DockTab
```

<a id="sym-983469"></a>

## UE::Insights::FTableImporter::OnTableImportTreeViewTabClosed

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 368 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::FTableImporter::OnTableImportTreeViewTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 368–380

```
370 Объявляет — TSharedRef<SUntypedTableTreeView> TableTreeView = StaticCastSharedRef<SUntypedTableTreeView>(TabBeingClosed->GetContent());
371 Объявляет — FOpenTableTabData OpenTabData;
372 Записывает в OpenTabData.TableTreeView значение TableTreeView
373 Записывает в OpenTabData.Tab значение TabBeingClosed
374 Объявляет — const FName* TableIdPtr = OpenTablesMap.FindKey(OpenTabData);
375 Вызывает check(TableIdPtr)
377 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(*TableIdPtr)
378 Вызывает TableTreeView->OnClose()
379 Вызывает OpenTablesMap.Remove(*TableIdPtr)
```

<a id="sym-983470"></a>

## UE::Insights::FTableImporter::GetTableID

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 384 · function

```
FName UE::Insights::FTableImporter::GetTableID(const FString & Path)
```

AST · строки 384–393

```
386 Объявляет — FName TableId(Path);
387 Цикл с условием — while (OpenTablesMap.Contains(TableId))
389   Вызывает TableId.SetNumber(TableId.GetNumber() + 1)
392 Возвращает TableId
```

<a id="sym-983471"></a>

## UE::Insights::FTableImporter::CloseAllOpenTabs

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableImporter.cpp, строка 397 · function

```
void UE::Insights::FTableImporter::CloseAllOpenTabs()
```

AST · строки 397–404

```
399 Цикл с условием — while (!OpenTablesMap.IsEmpty())
401   Объявляет — TSharedPtr<SDockTab> Tab = OpenTablesMap.CreateConstIterator().Value().Tab;
402   Вызывает Tab->RequestCloseTab()
```

<a id="sym-983472"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableTreeNode.cpp, строка 11 · function

```
FTableTreeNode UE::Insights::INSIGHTS_IMPLEMENT_RTTI(FCustomTableTreeNode)
```

Границы Ctags · строки 11–24

```
23 Пустое тело функции.
```

<a id="sym-983473"></a>

## UE::Insights::FTableTreeNode::FTableTreeNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableTreeNode.cpp, строка 26 · function

```
UE::Insights::FTableTreeNode::FTableTreeNode(const FName InGroupName,TWeakPtr<FTable> InParentTable)
```

AST · строки 26–31

```
27 Инициализирует — : FBaseTreeNode(InGroupName, true) , ParentTable(InParentTable) , RowId(FTableRowId::InvalidRowIndex)
30 Пустое тело функции.
```

<a id="sym-983474"></a>

## UE::Insights::FTableTreeNode::FTableTreeNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableTreeNode.cpp, строка 33 · function

```
UE::Insights::FTableTreeNode::FTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,int32 InRowIndex,bool IsGroup)
```

AST · строки 33–38

```
34 Инициализирует — : FBaseTreeNode(InName, IsGroup) , ParentTable(InParentTable) , RowId(InRowIndex)
37 Пустое тело функции.
```

<a id="sym-983475"></a>

## UE::Insights::FTableTreeNode::GetDisplayName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableTreeNode.cpp, строка 42 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FText UE::Insights::FTableTreeNode::GetDisplayName() const
```

AST с фрагментами · строки 42–54

```
44 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (GetName() != NAME_None)
47 Возвращает FText::FromName(GetName())
49 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return RowId.HasValidIndex() ? FText::FromString(FString::Printf(TEXT("row_%d"), RowId.RowIndex)) : LOCTEXT("TableTreeNode_InvalidRow", "invalid_row");
```

<a id="sym-983476"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableTreeNode.cpp, строка 62 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,int32 InRowIndex,const FSlateBrush * InIconBrush,FLinearColor InColor,bool IsGroup)
```

AST · строки 62–69

```
63 Инициализирует — : FTableTreeNode(InName, InParentTable, InRowIndex, IsGroup) , DisplayName(FText::FromName(InName)) , IconBrush(InIconBrush) , IconColor(InColor) , Color(InColor)
68 Пустое тело функции.
```

<a id="sym-983477"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableTreeNode.cpp, строка 71 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,int32 InRowIndex,const FSlateBrush * InIconBrush,FLinearColor InIconColor,FLinearColor InColor,bool IsGroup)
```

AST · строки 71–78

```
72 Инициализирует — : FTableTreeNode(InName, InParentTable, InRowIndex, IsGroup) , DisplayName(FText::FromName(InName)) , IconBrush(InIconBrush) , IconColor(InIconColor) , Color(InColor)
77 Пустое тело функции.
```

<a id="sym-983478"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableTreeNode.cpp, строка 80 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,FLinearColor InColor)
```

AST · строки 80–87

```
81 Инициализирует — : FTableTreeNode(InName, InParentTable) , DisplayName(FText::FromName(InName)) , IconBrush(FBaseTreeNode::GetDefaultIcon(true)) , IconColor(InColor) , Color(InColor)
86 Пустое тело функции.
```

<a id="sym-983479"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableTreeNode.cpp, строка 89 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,const FSlateBrush * InIconBrush,FLinearColor InColor)
```

AST · строки 89–96

```
90 Инициализирует — : FTableTreeNode(InName, InParentTable) , DisplayName(FText::FromName(InName)) , IconBrush(InIconBrush) , IconColor(InColor) , Color(InColor)
95 Пустое тело функции.
```

<a id="sym-983480"></a>

## UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TableTreeNode.cpp, строка 98 · function

```
UE::Insights::FCustomTableTreeNode::FCustomTableTreeNode(const FName InName,TWeakPtr<FTable> InParentTable,const FSlateBrush * InIconBrush,FLinearColor InIconColor,FLinearColor InColor)
```

AST · строки 98–105

```
99 Инициализирует — : FTableTreeNode(InName, InParentTable) , DisplayName(FText::FromName(InName)) , IconBrush(InIconBrush) , IconColor(InIconColor) , Color(InColor)
104 Пустое тело функции.
```

<a id="sym-983481"></a>

## UE::Insights::INSIGHTS_IMPLEMENT_RTTI

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 14 · function

```
ITreeNodeGrouping UE::Insights::INSIGHTS_IMPLEMENT_RTTI(FTreeNodeGrouping)
```

Границы Ctags · строки 14–28

```
27 Пустое тело функции.
```

<a id="sym-983482"></a>

## UE::Insights::FTreeNodeGrouping::FTreeNodeGrouping

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 32 · function

```
UE::Insights::FTreeNodeGrouping::FTreeNodeGrouping(const FText & InShortName,const FText & InTitleName,const FText & InDescription,const FSlateBrush * InIcon)
```

AST · строки 32–39

```
33 Инициализирует — : ShortName(InShortName) , TitleName(InTitleName) , Description(InDescription) , Icon(InIcon) , Color(FBaseTreeNode::GetDefaultColor(true))
38 Пустое тело функции.
```

<a id="sym-983483"></a>

## UE::Insights::FTreeNodeGrouping::GroupNodes

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 43 · function

```
void UE::Insights::FTreeNodeGrouping::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 43–88

```
45 Объявляет — TMap<FName, FTableTreeNodePtr> GroupMap;
47 Вызывает ParentGroup.ClearChildren()
49 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
51   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
53     Выходит из ближайшего цикла или switch — break;
56   Если (NodePtr->IsGroup())
58     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
59     Переходит к следующей итерации — continue;
62   Объявляет — FTableTreeNodePtr GroupPtr = nullptr;
64   Объявляет — FTreeNodeGroupInfo GroupInfo = GetGroupForNode(NodePtr);
65   Объявляет — FTableTreeNodePtr* GroupPtrPtr = GroupMap.Find(GroupInfo.GetName());
66   Если (!GroupPtrPtr)
68     Если (GroupInfo.IsCustom())
70       Объявляет — const FSlateBrush* GroupIcon = GroupInfo.GetIcon() != nullptr ? GroupInfo.GetIcon() : FBaseTreeNode::GetDefaultIcon(true);
71       Записывает в GroupPtr значение MakeShared<FCustomTableTreeNode>(InParentTable, GroupInfo.GetDisplayName(), GroupIcon, GroupInfo.GetIconColor(), GroupInfo.GetColor())
73     Иначе
75       Записывает в GroupPtr значение MakeShared<FCustomTableTreeNode>(InParentTable, GroupInfo.GetDisplayName())
77     Вызывает GroupPtr->SetExpansion(GroupInfo.IsExpanded())
78     Вызывает ParentGroup.AddChildAndSetParent(GroupPtr)
79     Вызывает GroupMap.Add(GroupInfo.GetName(), GroupPtr)
81   Иначе
83     Записывает в GroupPtr значение *GroupPtrPtr
86   Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
```

<a id="sym-983484"></a>

## UE::Insights::FTreeNodeGrouping::MakeDistinctColor

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 92 · function

```
FLinearColor UE::Insights::FTreeNodeGrouping::MakeDistinctColor(const FName & InName)
```

AST · строки 92–96

```
94 Объявляет — uint32 Seed = GetTypeHash(InName.ToString());
95 Возвращает FLinearColor(static_cast<float>(Seed % 3600) / 10.0f, 0.7f, 1.0f, 1.0f).HSVToLinearRGB()
```

<a id="sym-983485"></a>

## UE::Insights::FTreeNodeGroupingFlat::FTreeNodeGroupingFlat

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 102 · function

```
UE::Insights::FTreeNodeGroupingFlat::FTreeNodeGroupingFlat()
```

AST · строки 102–109

```
103 Инициализирует — : FTreeNodeGrouping( LOCTEXT("Grouping_Flat_ShortName", "All"), LOCTEXT("Grouping_Flat_TitleName", "Flat (All)"), LOCTEXT("Grouping_Flat_Desc", "Creates a single group. Includes all items."), nullptr)
108 Пустое тело функции.
```

<a id="sym-983486"></a>

## UE::Insights::FTreeNodeGroupingFlat::GroupNodes

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 113 · function

```
void UE::Insights::FTreeNodeGroupingFlat::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 113–133

```
115 Вызывает ParentGroup.ClearChildren(1)
117 Объявляет — auto GroupNode = MakeShared<FCustomTableTreeNode>(InParentTable, LOCTEXT("GroupName_All", "All"));
118 Вызывает GroupNode->SetIconColor(GetColor())
119 Вызывает GroupNode->SetColor(GetColor())
120 Вызывает GroupNode->SetExpansion(true)
121 Вызывает ParentGroup.AddChildAndSetParent(GroupNode)
123 Вызывает GroupNode->ClearChildren(Nodes.Num())
124 Перебор — for (FTableTreeNodePtr ChildNode : Nodes)
126   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
128     Выходит из ближайшего цикла или switch — break;
131   Вызывает GroupNode->AddChildAndSetParent(ChildNode)
```

<a id="sym-983487"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::FTreeNodeGroupingByUniqueValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 139 · function

```
UE::Insights::FTreeNodeGroupingByUniqueValue::FTreeNodeGroupingByUniqueValue(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 139–148

```
140 Инициализирует — : FTreeNodeGrouping( FText::Format(LOCTEXT("Grouping_ByUniqueValue_ShortNameFmt", "{0} (Unique)"), InColumnRef->GetTitleName()), FText::Format(LOCTEXT("Grouping_ByUniqueValue_TitleNameFmt", "Unique Values - {0}"), InColumnRef->GetTitleName()), LOCTEXT("Grouping_ByUniqueValue_Desc", "Creates a group for each unique value."), nullptr) , ColumnRef(InColumnRef)
147 Вызывает SetColor(FTreeNodeGrouping::MakeDistinctColor(InColumnRef->GetId()))
```

<a id="sym-983488"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::GetGroupForNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 152 · function

```
FTreeNodeGroupInfo UE::Insights::FTreeNodeGroupingByUniqueValue::GetGroupForNode(const FBaseTreeNodePtr InNode) const
```

AST · строки 152–164

```
154 Объявляет — FTableTreeNodePtr TableTreeNodePtr = StaticCastSharedPtr<FTableTreeNode>(InNode);
155 Объявляет — FText ValueAsText = ColumnRef->GetValueAsText(*TableTreeNodePtr);
157 Объявляет — FStringView GroupName(ValueAsText.ToString());
158 Если (GroupName.Len() >= NAME_SIZE)
160   Записывает в GroupName значение FStringView(GroupName.GetData(), NAME_SIZE - 1)
163 Возвращает FTreeNodeGroupInfo(FName(GroupName, 0), false, GetColor())
```

<a id="sym-983489"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::CreateGroupNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 168 · function

```
TSharedRef<FCustomTableTreeNode> UE::Insights::FTreeNodeGroupingByUniqueValue::CreateGroupNode(TWeakPtr<FTable> InParentTable,const FText & InDisplayName) const
```

AST · строки 168–179

```
170 Объявляет — auto GroupNode = MakeShared<FCustomTableTreeNode>(InParentTable, InDisplayName);
171 Если (GetIcon() != nullptr)
173   Вызывает GroupNode->SetIcon(GetIcon())
175 Вызывает GroupNode->SetIconColor(GetColor())
176 Вызывает GroupNode->SetColor(GetColor())
177 Вызывает GroupNode->SetExpansion(false)
178 Возвращает GroupNode
```

<a id="sym-983490"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValue::CreateUnsetGroupNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 183 · function

```
TSharedRef<FCustomTableTreeNode> UE::Insights::FTreeNodeGroupingByUniqueValue::CreateUnsetGroupNode(TWeakPtr<FTable> InParentTable) const
```

AST · строки 183–188

```
185 Объявляет — auto GroupNode = MakeShared<FCustomTableTreeNode>(InParentTable, LOCTEXT("GroupName_Unset", "<unset>"));
186 Вызывает GroupNode->SetExpansion(false)
187 Возвращает GroupNode
```

<a id="sym-983491"></a>

## UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 194 · function

```
bool UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue(const FTableCellValue & CellValue)
```

AST · строки 194–194

```
194 Возвращает CellValue.Bool
```

<a id="sym-983492"></a>

## UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 195 · function

```
int64 UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue(const FTableCellValue & CellValue)
```

AST · строки 195–195

```
195 Возвращает CellValue.Int64
```

<a id="sym-983493"></a>

## UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 196 · function

```
float UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue(const FTableCellValue & CellValue)
```

AST · строки 196–196

```
196 Возвращает CellValue.Float
```

<a id="sym-983494"></a>

## UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 197 · function

```
double UE::Insights::TTreeNodeGroupingByUniqueValue::GetValue(const FTableCellValue & CellValue)
```

AST · строки 197–197

```
197 Возвращает CellValue.Double
```

<a id="sym-983495"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValueCString::GetGroupName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 203 · function

```
FName UE::Insights::FTreeNodeGroupingByUniqueValueCString::GetGroupName(const TCHAR * Value)
```

AST · строки 203–211

```
205 Объявляет — FStringView StringView(Value);
206 Если (StringView.Len() >= NAME_SIZE)
208   Записывает в StringView значение FStringView(StringView.GetData(), NAME_SIZE - 1)
210 Возвращает FName(StringView, 0)
```

<a id="sym-983496"></a>

## UE::Insights::FTreeNodeGroupingByUniqueValueCString::GroupNodes

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 215 · function

```
void UE::Insights::FTreeNodeGroupingByUniqueValueCString::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 215–297

```
217 Объявляет — FTableTreeNodePtr UnsetGroupPtr = nullptr;
218 Объявляет — FTableTreeNodePtr EmptyGroupPtr = nullptr;
219 Объявляет — TMap<const TCHAR*, FTableTreeNodePtr, FDefaultSetAllocator, TStringPointerMapKeyFuncs_DEPRECATED<const TCHAR*, FTableTreeNodePtr>> GroupMap;
220 Объявляет — TMap<FName, FTableTreeNodePtr> GroupNameMap;
222 Вызывает ParentGroup.ClearChildren()
224 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
226   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
228     Выходит из ближайшего цикла или switch — break;
231   Если (NodePtr->IsGroup())
233     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
234     Переходит к следующей итерации — continue;
237   Объявляет — FTableTreeNodePtr GroupPtr = nullptr;
239   Объявляет — const FTableColumn& Column = *GetColumn();
240   Объявляет — const TOptional<FTableCellValue> CellValue = Column.GetValue(*NodePtr);
241   Если (CellValue.IsSet())
243     Объявляет — const TCHAR* Value = CellValue.GetValue().CString;
244     Если (Value != nullptr && Value[0] != TEXT('\0'))
246       Объявляет — FTableTreeNodePtr* GroupPtrPtr = GroupMap.Find(Value);
247       Если (!GroupPtrPtr)
249         Объявляет — const FName GroupName = GetGroupName(Value);
250         Записывает в GroupPtrPtr значение GroupNameMap.Find(GroupName)
251         Если (!GroupPtrPtr)
253           Объявляет — auto GroupNode = MakeShared<FCustomTableTreeNode>(InParentTable, FText::FromString(Value));
254           Вызывает GroupNode->SetIconColor(GetColor())
255           Вызывает GroupNode->SetColor(GetColor())
256           Вызывает GroupNode->SetExpansion(false)
258           Записывает в GroupPtr значение GroupNode
259           Вызывает ParentGroup.AddChildAndSetParent(GroupPtr)
260           Вызывает GroupNameMap.Add(GroupName, GroupPtr)
262         Иначе
264           Записывает в GroupPtr значение *GroupPtrPtr
266         Вызывает GroupMap.Add(Value, GroupPtr)
268       Иначе
270         Записывает в GroupPtr значение *GroupPtrPtr
273     Иначе
275       Если (!EmptyGroupPtr)
277         Записывает в EmptyGroupPtr значение MakeShared<FCustomTableTreeNode>(InParentTable, LOCTEXT("GroupName_NA", "N/A"))
278         Вызывает EmptyGroupPtr->SetExpansion(false)
279         Вызывает ParentGroup.AddChildAndSetParent(EmptyGroupPtr)
281       Записывает в GroupPtr значение EmptyGroupPtr
284   Иначе
286     Если (!UnsetGroupPtr)
288       Записывает в UnsetGroupPtr значение MakeShared<FCustomTableTreeNode>(InParentTable, LOCTEXT("GroupName_Unset", "<unset>"))
289       Вызывает UnsetGroupPtr->SetExpansion(false)
290       Вызывает ParentGroup.AddChildAndSetParent(UnsetGroupPtr)
292     Записывает в GroupPtr значение UnsetGroupPtr
295   Вызывает GroupPtr->AddChildAndSetParent(NodePtr)
```

<a id="sym-983497"></a>

## UE::Insights::FTreeNodeGroupingByNameFirstLetter::FTreeNodeGroupingByNameFirstLetter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 303 · function

```
UE::Insights::FTreeNodeGroupingByNameFirstLetter::FTreeNodeGroupingByNameFirstLetter()
```

AST · строки 303–310

```
304 Инициализирует — : FTreeNodeGrouping( LOCTEXT("Grouping_ByName_ShortName", "Name"), LOCTEXT("Grouping_ByName_TitleName", "Name (First Letter)"), LOCTEXT("Grouping_ByName_Desc", "Creates a group for each first letter of node names."), nullptr)
309 Пустое тело функции.
```

<a id="sym-983498"></a>

## UE::Insights::FTreeNodeGroupingByNameFirstLetter::GetGroupForNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 314 · function

```
FTreeNodeGroupInfo UE::Insights::FTreeNodeGroupingByNameFirstLetter::GetGroupForNode(const FBaseTreeNodePtr InNode) const
```

AST · строки 314–317

```
316 Возвращает { *InNode->GetDisplayName().ToString().Left(1), false }
```

<a id="sym-983499"></a>

## UE::Insights::FTreeNodeGroupingByType::FTreeNodeGroupingByType

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 323 · function

```
UE::Insights::FTreeNodeGroupingByType::FTreeNodeGroupingByType()
```

AST · строки 323–330

```
324 Инициализирует — : FTreeNodeGrouping( LOCTEXT("Grouping_ByTypeName_ShortName", "TypeName"), LOCTEXT("Grouping_ByTypeName_TitleName", "Type Name"), LOCTEXT("Grouping_ByTypeName_Desc", "Creates a group for each node type."), nullptr)
329 Пустое тело функции.
```

<a id="sym-983500"></a>

## UE::Insights::FTreeNodeGroupingByType::GetGroupForNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 334 · function

```
FTreeNodeGroupInfo UE::Insights::FTreeNodeGroupingByType::GetGroupForNode(const FBaseTreeNodePtr InNode) const
```

AST · строки 334–337

```
336 Возвращает { InNode->GetTypeName(), true }
```

<a id="sym-983501"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::FTreeNodeGroupingByPathBreakdown

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 343 · function

```
UE::Insights::FTreeNodeGroupingByPathBreakdown::FTreeNodeGroupingByPathBreakdown(TSharedRef<FTableColumn> InColumnRef)
```

AST · строки 343–352

```
344 Инициализирует — : FTreeNodeGrouping( FText::Format(LOCTEXT("Grouping_ByPathBreakdown_ShortNameFmt", "{0} (Path)"), InColumnRef->GetTitleName()), FText::Format(LOCTEXT("Grouping_ByPathBreakdown_TitleNameFmt", "Path Breakdown - {0}"), InColumnRef->GetTitleName()), LOCTEXT("Grouping_ByPathBreakdown_Desc", "Creates a tree hierarchy out of the path structure of string values."), nullptr) , ColumnRef(InColumnRef)
351 Вызывает SetColor(FTreeNodeGrouping::MakeDistinctColor(InColumnRef->GetId()))
```

<a id="sym-983502"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::GroupNodes

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 356 · function

```
void UE::Insights::FTreeNodeGroupingByPathBreakdown::GroupNodes(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,TWeakPtr<FTable> InParentTable,IAsyncOperationProgress & InAsyncOperationProgress) const
```

AST · строки 356–485

```
362 Вызывает ParentGroup.ClearChildren()
364 Операция — struct FDirectory { FDirectory() = delete; FDirectory(FName InName, FDirectory* InParent, FTableTreeNode* InNode) : Name(InName) , Parent(InParent) , Node(InNode) { } FName Name; FDirectory* Parent; FTableTreeNode* Node; TMap<FName, FDirectory*> ChildrenMap; // Directory Name -> FDirectory* }
380 Объявляет — TArray<FDirectory*> Directories;
382 Объявляет — static FName RootName(TEXT("~"));
383 Объявляет — FDirectory* Root = new FDirectory(RootName, nullptr, &ParentGroup);
384 Вызывает Directories.Add(Root)
386 Объявляет — FTableTreeNode* UnsetGroupPtr = nullptr;
387 Объявляет — TMap<FString, FDirectory*> FullNameGroupMap;
389 Перебор — for (FTableTreeNodePtr NodePtr : Nodes)
391   Если (InAsyncOperationProgress.ShouldCancelAsyncOp())
393     Выходит из ближайшего цикла или switch — break;
396   Если (NodePtr->IsGroup())
398     Вызывает ParentGroup.AddChildAndSetParent(NodePtr)
399     Переходит к следующей итерации — continue;
402   Объявляет — FString FullName;
403   Объявляет — const TOptional<FTableCellValue> OptionalValue = ColumnRef->GetValue(*NodePtr);
404   Если (OptionalValue.IsSet())
406     Записывает в FullName значение OptionalValue.GetValue().AsString()
409   Объявляет — FDirectory* Directory = Root;
411   Если (!FullName.IsEmpty())
413     Объявляет — FDirectory** FoundDir = FullNameGroupMap.Find(FullName);
414     Если (FoundDir)
416       Записывает в Directory значение *FoundDir
418     Иначе
420       Объявляет — const TCHAR* Start = *FullName;
421       Объявляет — const TCHAR* End = Start;
422       Цикл с условием — while (true)
424         Если (*End == TEXT('/') || *End == TEXT('\\') || *End == TEXT('\0'))
426           Объявляет — const FName DirName(int32(End - Start), Start, 0);
428           Записывает в FoundDir значение Directory->ChildrenMap.Find(DirName)
429           Если (FoundDir)
431             Записывает в Directory значение *FoundDir
433           Иначе
433             Если (!DirName.IsNone())
435               Объявляет — const FText GroupName = FText::FromName(DirName);
436               Объявляет — auto GroupNode = MakeShared<FCustomTableTreeNode>(InParentTable, GroupName);
437               Если (GetIcon() != nullptr)
439                 Вызывает GroupNode->SetIcon(GetIcon())
441               Вызывает GroupNode->SetIconColor(GetColor())
442               Вызывает GroupNode->SetColor(GetColor())
443               Вызывает GroupNode->SetExpansion(false)
444               Вызывает Directory->Node->AddChildAndSetParent(GroupNode)
445               Записывает в Directory значение new FDirectory(DirName, Directory, &GroupNode.Get())
446               Вызывает Directory->Parent->ChildrenMap.Add(DirName, Directory)
447               Вызывает Directories.Add(Directory)
450           Если (*End == TEXT('\0'))
452             Вызывает FullNameGroupMap.Add(FullName, Directory)
453             Выходит из ближайшего цикла или switch — break;
456           Записывает в Start значение End + 1
458         Операция — ++End
463   Если (Directory != Root)
465     Вызывает Directory->Node->AddChildAndSetParent(NodePtr)
467   Иначе
469     Если (!UnsetGroupPtr)
471       Объявляет — auto GroupNode = MakeShared<FCustomTableTreeNode>(InParentTable, LOCTEXT("GroupName_NA", "N/A"));
472       Вызывает GroupNode->SetExpansion(false)
473       Вызывает ParentGroup.AddChildAndSetParent(GroupNode)
474       Записывает в UnsetGroupPtr значение &GroupNode.Get()
476     Вызывает UnsetGroupPtr->AddChildAndSetParent(NodePtr)
481 Перебор — for (FDirectory* Dir : Directories)
483   Операция — delete Dir
```

<a id="sym-983503"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::GroupNodes::FDirectory::FDirectory

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 366 · prototype

```
UE::Insights::FTreeNodeGroupingByPathBreakdown::GroupNodes::FDirectory::FDirectory()
```

Явное объявление · строки 366–366

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-983504"></a>

## UE::Insights::FTreeNodeGroupingByPathBreakdown::GroupNodes::FDirectory::FDirectory

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/TreeNodeGrouping.cpp, строка 367 · function

```
UE::Insights::FTreeNodeGroupingByPathBreakdown::GroupNodes::FDirectory::FDirectory(FName InName,FDirectory * InParent,FTableTreeNode * InNode)
```

AST · строки 367–372

```
368 Инициализирует — : Name(InName) , Parent(InParent) , Node(InNode)
371 Пустое тело функции.
```

<a id="sym-983505"></a>

## UE::Insights::FUntypedTableTreeNodeValueGetter::FUntypedTableTreeNodeValueGetter

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/UntypedTable.cpp, строка 27 · function

```
UE::Insights::FUntypedTableTreeNodeValueGetter::FUntypedTableTreeNodeValueGetter(ETableCellDataType InDataType)
```

AST · строки 27–27

```
27 Инициализирует — : FTableCellValueGetter(), DataType(InDataType)
27 Пустое тело функции.
```

<a id="sym-983506"></a>

## UE::Insights::FUntypedTableTreeNodeValueGetter::GetValue

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/UntypedTable.cpp, строка 29 · function

```
const TOptional<FTableCellValue> UE::Insights::FUntypedTableTreeNodeValueGetter::GetValue(const FTableColumn & Column,const FBaseTreeNode & Node) const
```

AST · строки 29–70

```
31 Вызывает ensure(Node.Is<FTableTreeNode>())
32 Объявляет — const FTableTreeNode& TableTreeNode = static_cast<const FTableTreeNode&>(Node);
34 Если (!Node.IsGroup())
36   Объявляет — const TSharedPtr<FTable> TablePtr = Column.GetParentTable().Pin();
37   Объявляет — const TSharedPtr<FUntypedTable> UntypedTablePtr = StaticCastSharedPtr<FUntypedTable>(TablePtr);
38   Если (UntypedTablePtr.IsValid())
40     Объявляет — TSharedPtr<TraceServices::IUntypedTableReader> Reader = UntypedTablePtr->GetTableReader();
41     Если (Reader.IsValid() && TableTreeNode.GetRowId().HasValidIndex())
43       Вызывает Reader->SetRowIndex(TableTreeNode.GetRowId().RowIndex)
44       Объявляет — const int32 ColumnIndex = Column.GetIndex();
45       Выбор ветви — switch (DataType)
47         Ветка ETableCellDataType::Bool
47           Возвращает TOptional<FTableCellValue>(FTableCellValue(Reader->GetValueBool(ColumnIndex)))
48         Ветка ETableCellDataType::Int64
48           Возвращает TOptional<FTableCellValue>(FTableCellValue(Reader->GetValueInt(ColumnIndex)))
49         Ветка ETableCellDataType::Float
49           Возвращает TOptional<FTableCellValue>(FTableCellValue(Reader->GetValueFloat(ColumnIndex)))
50         Ветка ETableCellDataType::Double
50           Возвращает TOptional<FTableCellValue>(FTableCellValue(Reader->GetValueDouble(ColumnIndex)))
51         Ветка ETableCellDataType::CString
51           Возвращает TOptional<FTableCellValue>(FTableCellValue(Reader->GetValueCString(ColumnIndex)))
56 Иначе
58   Если (Column.GetAggregation() != ETableColumnAggregation::None)
60     Объявляет — const FTableCellValue* ValuePtr = TableTreeNode.FindAggregatedValue(Column.GetId());
61     Если (ValuePtr != nullptr)
63       Вызывает ensure(ValuePtr->DataType == DataType)
64       Возвращает TOptional<FTableCellValue>(*ValuePtr)
69 Возвращает TOptional<FTableCellValue>()
```

<a id="sym-983507"></a>

## UE::Insights::FUntypedTable::FUntypedTable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/UntypedTable.cpp, строка 80 · function

```
UE::Insights::FUntypedTable::FUntypedTable()
```

AST · строки 80–84

```
81 Инициализирует — : SourceTable() , TableReader()
83 Пустое тело функции.
```

<a id="sym-983508"></a>

## UE::Insights::FUntypedTable::~FUntypedTable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/UntypedTable.cpp, строка 88 · function

```
UE::Insights::FUntypedTable::~FUntypedTable()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Reset()
```

<a id="sym-983509"></a>

## UE::Insights::FUntypedTable::Reset

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/UntypedTable.cpp, строка 95 · function

```
void UE::Insights::FUntypedTable::Reset()
```

AST · строки 95–101

```
97 Вызывает SourceTable.Reset()
98 Вызывает TableReader.Reset()
100 Вызывает FTable::Reset()
```

<a id="sym-983510"></a>

## UE::Insights::AreTableLayoutsEqual

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/UntypedTable.cpp, строка 105 · function

```
bool UE::Insights::AreTableLayoutsEqual(const TraceServices::ITableLayout & TableLayoutA,const TraceServices::ITableLayout & TableLayoutB)
```

AST · строки 105–126

```
107 Если (TableLayoutA.GetColumnCount() != TableLayoutB.GetColumnCount())
109   Возвращает false
112 Объявляет — int32 ColumnCount = static_cast<int32>(TableLayoutA.GetColumnCount());
113 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < ColumnCount; ++ColumnIndex)
115   Если (TableLayoutA.GetColumnType(ColumnIndex) != TableLayoutB.GetColumnType(ColumnIndex))
117     Возвращает false
119   Если (FCString::Strcmp(TableLayoutA.GetColumnName(ColumnIndex), TableLayoutB.GetColumnName(ColumnIndex)) != 0)
121     Возвращает false
125 Возвращает true
```

<a id="sym-983511"></a>

## UE::Insights::FUntypedTable::UpdateSourceTable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/UntypedTable.cpp, строка 130 · function

```
bool UE::Insights::FUntypedTable::UpdateSourceTable(TSharedPtr<TraceServices::IUntypedTable> InSourceTable)
```

AST · строки 130–157

```
132 Объявляет — bool bTableLayoutChanged;
134 Если (InSourceTable.IsValid())
136   Записывает в bTableLayoutChanged значение !SourceTable.IsValid() || !AreTableLayoutsEqual(InSourceTable->GetLayout(), SourceTable->GetLayout())
137   Записывает в SourceTable значение InSourceTable
138   Записывает в TableReader значение MakeShareable(SourceTable->CreateReader())
140 Иначе
142   Записывает в bTableLayoutChanged значение SourceTable.IsValid()
143   Вызывает SourceTable.Reset()
144   Вызывает TableReader.Reset()
147 Если (bTableLayoutChanged)
149   Вызывает ResetColumns()
150   Если (SourceTable.IsValid())
152     Вызывает CreateColumns(SourceTable->GetLayout())
156 Возвращает bTableLayoutChanged
```

<a id="sym-983512"></a>

## UE::Insights::FUntypedTable::CreateColumns

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/ViewModels/UntypedTable.cpp, строка 161 · function

```
void UE::Insights::FUntypedTable::CreateColumns(const TraceServices::ITableLayout & TableLayout)
```

AST · строки 161–326

```
163 Вызывает ensure(GetColumnCount() == 0)
164 Объявляет — const int32 ColumnCount = static_cast<int32>(TableLayout.GetColumnCount());
169 Объявляет — int32 HierarchyColumnIndex = -1;
170 Объявляет — const TCHAR* HierarchyColumnName = nullptr;
184 Вызывает AddHierarchyColumn(HierarchyColumnIndex, HierarchyColumnName)
188 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < ColumnCount; ++ColumnIndex)
190   Объявляет — TraceServices::ETableColumnType ColumnType = TableLayout.GetColumnType(ColumnIndex);
191   Объявляет — uint32 ColumnDisplayHintFlags = TableLayout.GetColumnDisplayHintFlags(ColumnIndex);
192   Объявляет — const TCHAR* ColumnName = TableLayout.GetColumnName(ColumnIndex);
194   Объявляет — TSharedRef<FTableColumn> ColumnRef = MakeShared<FTableColumn>(FName(ColumnName));
195   Объявляет — FTableColumn& Column = *ColumnRef;
197   Объявляет — const FString ColumnNameStr(ColumnName);
198   Объявляет — const FText ColumnNameText = FText::FromString(ColumnNameStr);
200   Объявляет — ETableColumnFlags ColumnFlags = ETableColumnFlags::CanBeFiltered | ETableColumnFlags::CanBeHidden;
201   Если (ColumnIndex != HierarchyColumnIndex)
203     Обновляет ColumnFlags операцией |= с ETableColumnFlags::ShouldBeVisible
206   Объявляет — EHorizontalAlignment HorizontalAlignment = HAlign_Left;
207   Объявляет — float InitialColumnWidth = 60.0f;
209   Объявляет — ETableColumnAggregation Aggregation = ETableColumnAggregation::None;
211   Объявляет — TSharedPtr<ITableCellValueFormatter> FormatterPtr;
212   Объявляет — TSharedPtr<ITableCellValueSorter> SorterPtr;
213   Объявляет — EColumnSortMode::Type InitialSortMode = EColumnSortMode::Ascending;
215   Выбор ветви — switch (ColumnType)
217     Ветка TraceServices::TableColumnType_Bool
218       Вызывает Column.SetDataType(ETableCellDataType::Bool)
219       Записывает в HorizontalAlignment значение HAlign_Right
220       Записывает в InitialColumnWidth значение 40.0f
223       Записывает в FormatterPtr значение MakeShared<FBoolValueFormatterAsTrueFalse>()
224       Записывает в SorterPtr значение MakeShared<FSorterByBoolValue>(ColumnRef)
225       Записывает в InitialSortMode значение EColumnSortMode::Ascending
226       Выходит из ближайшего цикла или switch — break;
228     Ветка TraceServices::TableColumnType_Int
229       Вызывает Column.SetDataType(ETableCellDataType::Int64)
230       Если (ColumnDisplayHintFlags & TraceServices::TableColumnDisplayHint_Summable)
232         Записывает в Aggregation значение ETableColumnAggregation::Sum
234       Записывает в HorizontalAlignment значение HAlign_Right
235       Записывает в InitialColumnWidth значение 60.0f
236       Если (ColumnDisplayHintFlags & TraceServices::TableColumnDisplayHint_Memory)
238         Записывает в FormatterPtr значение MakeShared<FInt64ValueFormatterAsMemory>()
240       Иначе
242         Записывает в FormatterPtr значение MakeShared<FInt64ValueFormatterAsNumber>()
244       Записывает в SorterPtr значение MakeShared<FSorterByInt64Value>(ColumnRef)
245       Записывает в InitialSortMode значение EColumnSortMode::Descending
246       Выходит из ближайшего цикла или switch — break;
248     Ветка TraceServices::TableColumnType_Float
249       Вызывает Column.SetDataType(ETableCellDataType::Float)
250       Если (ColumnDisplayHintFlags & TraceServices::TableColumnDisplayHint_Summable)
252         Записывает в Aggregation значение ETableColumnAggregation::Sum
254       Записывает в HorizontalAlignment значение HAlign_Right
255       Записывает в InitialColumnWidth значение 60.0f
256       Если (ColumnDisplayHintFlags & TraceServices::TableColumnDisplayHint_Time)
258         Записывает в FormatterPtr значение MakeShared<FFloatValueFormatterAsTimeAuto>()
259         Записывает в InitialSortMode значение EColumnSortMode::Ascending
261       Иначе
263         Записывает в FormatterPtr значение MakeShared<FFloatValueFormatterAsNumber>()
264         Записывает в InitialSortMode значение EColumnSortMode::Descending
266       Записывает в SorterPtr значение MakeShared<FSorterByFloatValue>(ColumnRef)
267       Выходит из ближайшего цикла или switch — break;
269     Ветка TraceServices::TableColumnType_Double
270       Вызывает Column.SetDataType(ETableCellDataType::Double)
271       Если (ColumnDisplayHintFlags & TraceServices::TableColumnDisplayHint_Summable)
273         Записывает в Aggregation значение ETableColumnAggregation::Sum
275       Записывает в HorizontalAlignment значение HAlign_Right
276       Записывает в InitialColumnWidth значение 80.0f
277       Если (ColumnDisplayHintFlags & TraceServices::TableColumnDisplayHint_Time)
279         Записывает в FormatterPtr значение MakeShared<FDoubleValueFormatterAsTimeAuto>()
280         Записывает в InitialSortMode значение EColumnSortMode::Ascending
282       Иначе
284         Записывает в FormatterPtr значение MakeShared<FDoubleValueFormatterAsNumber>()
285         Записывает в InitialSortMode значение EColumnSortMode::Descending
287       Записывает в SorterPtr значение MakeShared<FSorterByDoubleValue>(ColumnRef)
288       Выходит из ближайшего цикла или switch — break;
290     Ветка TraceServices::TableColumnType_CString
291       Вызывает Column.SetDataType(ETableCellDataType::CString)
292       Записывает в HorizontalAlignment значение HAlign_Left
293       Записывает в InitialColumnWidth значение FMath::Max(120.0f, 6.0f * static_cast<float>(ColumnNameStr.Len()))
294       Записывает в FormatterPtr значение MakeShared<FCStringValueFormatterAsText>()
295       Записывает в SorterPtr значение MakeShared<FSorterByCStringValue>(ColumnRef)
296       Записывает в InitialSortMode значение EColumnSortMode::Ascending
297       Выходит из ближайшего цикла или switch — break;
300   Вызывает Column.SetIndex(ColumnIndex)
302   Вызывает Column.SetShortName(ColumnNameText)
303   Вызывает Column.SetTitleName(ColumnNameText)
307   Вызывает Column.SetFlags(ColumnFlags)
309   Вызывает Column.SetHorizontalAlignment(HorizontalAlignment)
310   Вызывает Column.SetInitialWidth(InitialColumnWidth)
312   Вызывает Column.SetAggregation(Aggregation)
314   Вызывает Column.SetValueGetter(MakeShared<FUntypedTableTreeNodeValueGetter>(Column.GetDataType()))
316   Если (FormatterPtr.IsValid())
318     Вызывает Column.SetValueFormatter(FormatterPtr.ToSharedRef())
321   Вызывает Column.SetValueSorter(SorterPtr)
322   Вызывает Column.SetInitialSortMode(InitialSortMode)
324   Вызывает AddColumn(ColumnRef)
```

<a id="sym-983513"></a>

## UE::Insights::SAsyncOperationStatus::Construct

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SAsyncOperationStatus.cpp, строка 21 · function

```
void UE::Insights::SAsyncOperationStatus::Construct(const FArguments & InArgs,TSharedRef<IAsyncOperationStatusProvider> InStatusProvider)
```

AST · строки 21–65

```
23 Записывает в StatusProvider значение InStatusProvider
25 Операция — ChildSlot [ SNew(SBox) .Visibility(this, &SAsyncOperationStatus::GetContentVisibility) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("PopupText.Background")) .BorderBackgroundColor(this, &SAsyncOperationStatus::GetBackgroundColorAndOpacity) .ToolTipText(this, &SAsyncOperationStatus::GetTooltipText) .Padding(FMargin(16.0f, 8.0f, 16.0f, 8.0f)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(this, &SAsyncOperationStatus::GetText) .ColorAndOpacity(this, &SAsyncOperationStatus::GetTextColorAndOpacity) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .MinDesiredWidth(16.0f) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(this, &SAsyncOperationStatus::GetAnimatedText) .ColorAndOpacity(this, &SAsyncOperationStatus::GetTextColorAndOpacity) ] ] ] ]
```

<a id="sym-983514"></a>

## UE::Insights::SAsyncOperationStatus::GetContentVisibility

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SAsyncOperationStatus.cpp, строка 69 · function

```
EVisibility UE::Insights::SAsyncOperationStatus::GetContentVisibility() const
```

AST · строки 69–78

```
71 Объявляет — TSharedPtr<IAsyncOperationStatusProvider> StatusProviderSharedPtr = StatusProvider.Pin();
72 Если (StatusProviderSharedPtr.IsValid())
74   Возвращает StatusProviderSharedPtr->IsRunning() ? EVisibility::Visible : EVisibility::Collapsed
77 Возвращает EVisibility::Collapsed
```

<a id="sym-983515"></a>

## UE::Insights::SAsyncOperationStatus::GetBackgroundColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SAsyncOperationStatus.cpp, строка 82 · function

```
FSlateColor UE::Insights::SAsyncOperationStatus::GetBackgroundColorAndOpacity() const
```

AST · строки 82–86

```
84 Объявляет — const float Opacity = ComputeOpacity();
85 Возвращает FSlateColor(FLinearColor(0.2f, 0.2f, 0.2f, Opacity))
```

<a id="sym-983516"></a>

## UE::Insights::SAsyncOperationStatus::GetTextColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SAsyncOperationStatus.cpp, строка 90 · function

```
FSlateColor UE::Insights::SAsyncOperationStatus::GetTextColorAndOpacity() const
```

AST · строки 90–94

```
92 Объявляет — const float Opacity = ComputeOpacity();
93 Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, Opacity))
```

<a id="sym-983517"></a>

## UE::Insights::SAsyncOperationStatus::ComputeOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SAsyncOperationStatus.cpp, строка 98 · function

```
float UE::Insights::SAsyncOperationStatus::ComputeOpacity() const
```

AST · строки 98–107

```
100 Объявляет — TSharedPtr<IAsyncOperationStatusProvider> StatusProviderSharedPtr = StatusProvider.Pin();
101 Объявляет — const double TotalDuration = StatusProviderSharedPtr.IsValid() ? StatusProviderSharedPtr->GetAllOperationsDuration() : 0;
102 Объявляет — constexpr double FadeInStartTime = 0.1;
103 Объявляет — constexpr double FadeInEndTime = 3.0;
104 Объявляет — constexpr double FadeInDuration = FadeInEndTime - FadeInStartTime;
105 Объявляет — const float Opacity = static_cast<float>(FMath::Clamp(TotalDuration - FadeInStartTime, 0.0, FadeInDuration) / FadeInDuration);
106 Возвращает Opacity
```

<a id="sym-983518"></a>

## UE::Insights::SAsyncOperationStatus::GetText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SAsyncOperationStatus.cpp, строка 111 · function

```
FText UE::Insights::SAsyncOperationStatus::GetText() const
```

AST · строки 111–124

```
113 Объявляет — TSharedPtr<IAsyncOperationStatusProvider> StatusProviderSharedPtr = StatusProvider.Pin();
114 Объявляет — FText OperationName = StatusProviderSharedPtr->GetCurrentOperationName();
116 Если (OperationName.IsEmpty())
118   Возвращает LOCTEXT("DefaultText", "Computing")
120 Иначе
122   Возвращает OperationName
```

<a id="sym-983519"></a>

## UE::Insights::SAsyncOperationStatus::GetAnimatedText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SAsyncOperationStatus.cpp, строка 128 · function

```
FText UE::Insights::SAsyncOperationStatus::GetAnimatedText() const
```

AST · строки 128–135

```
130 Объявляет — TSharedPtr<IAsyncOperationStatusProvider> StatusProviderSharedPtr = StatusProvider.Pin();
131 Объявляет — const double TotalDuration = StatusProviderSharedPtr.IsValid() ? StatusProviderSharedPtr->GetAllOperationsDuration() : 0;
132 Объявляет — const TCHAR* Anim[] = { TEXT(""), TEXT("."), TEXT(".."), TEXT("..."), };
133 Объявляет — int32 AnimIndex = static_cast<int32>(TotalDuration / 0.2) % UE_ARRAY_COUNT(Anim);
134 Возвращает FText::FromString(FString(Anim[AnimIndex]))
```

<a id="sym-983520"></a>

## UE::Insights::SAsyncOperationStatus::GetTooltipText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SAsyncOperationStatus.cpp, строка 139 · function

```
FText UE::Insights::SAsyncOperationStatus::GetTooltipText() const
```

AST · строки 139–166

```
141 Объявляет — TSharedPtr<IAsyncOperationStatusProvider> StatusProviderSharedPtr = StatusProvider.Pin();
142 Если (StatusProviderSharedPtr.IsValid())
144   Объявляет — const double TotalDuration = StatusProviderSharedPtr->GetAllOperationsDuration();
145   Объявляет — const uint32 OperationCount = StatusProviderSharedPtr->GetOperationCount();
146   Объявляет — FText CurrentOpName = StatusProviderSharedPtr->GetCurrentOperationName();
148   Если (OperationCount == 1)
150     Возвращает FText::Format(LOCTEXT("DefaultTooltip_Fmt2", "{0}...\nElapsed Time: {1}"), CurrentOpName, FText::FromString(FormatTime(TotalDuration, FTimeValue::Second)))
154   Иначе
156     Объявляет — const double Duration = StatusProviderSharedPtr->GetCurrentOperationDuration();
157     Возвращает FText::Format(LOCTEXT("DefaultTooltip_Fmt3", "{0}...\nElapsed Time: {1}\nElapsed Time (op {2}): {3}"), CurrentOpName, FText::FromString(FormatTime(TotalDuration, FTimeValue::Second)), FText::AsNumber(OperationCount), FText::FromString(FormatTime(Duration, FTimeValue::Second)))
165 Возвращает FText::FromString(TEXT(""))
```

<a id="sym-983521"></a>

## UE::Insights::FTableTreeViewCommands::FTableTreeViewCommands

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 45 · function

```
UE::Insights::FTableTreeViewCommands::FTableTreeViewCommands()
```

AST · строки 45–52

```
46 Инициализирует — : TCommands<FTableTreeViewCommands>( TEXT("TableTreeViewCommands"), NSLOCTEXT("Contexts", "TableTreeViewCommands", "Insights - Table Tree View"), NAME_None, FInsightsCoreStyle::GetStyleSetName())
51 Пустое тело функции.
```

<a id="sym-983522"></a>

## UE::Insights::FTableTreeViewCommands::~FTableTreeViewCommands

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 54 · function

```
UE::Insights::FTableTreeViewCommands::~FTableTreeViewCommands()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-983523"></a>

## UE::Insights::FTableTreeViewCommands::RegisterCommands

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 60 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void UE::Insights::FTableTreeViewCommands::RegisterCommands()
```

AST · строки 60–115

```
62 Вызывает UI_COMMAND(Command_CopyToClipboard, "Copy", "Copies the selected table rows to clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::C))
68 Вызывает UI_COMMAND(Command_CopyColumnToClipboard, "Copy Value", "Copies the value of the hovered cell to clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::C))
74 Вызывает UI_COMMAND(Command_CopyColumnTooltipToClipboard, "Copy Tooltip", "Copies the tooltip of the hovered cell to clipboard.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::C))
80 Вызывает UI_COMMAND(Command_ExpandSubtree, "Expand Subtree", "Expand the subtree that starts from the selected group node.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::None, EKeys::E))
86 Вызывает UI_COMMAND(Command_ExpandCriticalPath, "Expand Critical Path", "Expand the first group child node recursively until a leaf nodes in reached.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::None, EKeys::R))
92 Вызывает UI_COMMAND(Command_CollapseSubtree, "Collapse Subtree", "Collapse the subtree that starts from the selected group node.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::None, EKeys::C))
98 Вызывает UI_COMMAND(Command_ExportToFile, "Export Visible Tree to File...", "Exports the tree/table content to a file. It exports only the tree nodes currently expanded in the tree, including leaf nodes.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::E))
104 Вызывает UI_COMMAND(Command_ExportEntireTreeToFile, "Export Entire Tree (+ Leaf Nodes) to File...", "Exports the entire tree/table content to a file. It exports also the collapsed tree nodes, including the leaf nodes. Filtered out nodes are not exported.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift, EKeys::E))
110 Вызывает UI_COMMAND(Command_ExportEntireTreeToFileExceptLeaves, "Export Entire Tree (- Leaf Nodes) to File...", "Exports the entire tree/table content to a file, but not the leaf nodes. It exports the collapsed tree nodes. Filtered out nodes are not exported.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::E))
```

<a id="sym-983524"></a>

## UE::Insights::STableTreeView::STableTreeView

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 133 · function

```
UE::Insights::STableTreeView::STableTreeView()
```

AST · строки 133–140

```
134 Инициализирует — : Root(MakeShared<FCustomTableTreeNode>(Table, LOCTEXT("GroupName_Root", "Root"))) , FilteredNodesPtr(&TableRowNodes) , ColumnBeingSorted(GetDefaultColumnBeingSorted()) , ColumnSortMode(GetDefaultColumnSortMode())
139 Вызывает check(Root->IsGroup())
```

<a id="sym-983525"></a>

## UE::Insights::STableTreeView::~STableTreeView

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 144 · function

```
UE::Insights::STableTreeView::~STableTreeView()
```

AST · строки 144–161

```
146 Если (bRunInAsyncMode && !bIsCloseScheduled)
148   Вызывает UE_LOGF(LogInsights, Log, "TableTreeView running in async mode was closed but OnClose() was not called. Call OnClose() from the owner tab/window.")
152 Вызывает OnClose()
154 Если (CurrentAsyncOpFilterConfigurator)
156   Операция — delete CurrentAsyncOpFilterConfigurator
157   Записывает в CurrentAsyncOpFilterConfigurator значение nullptr
```

<a id="sym-983526"></a>

## UE::Insights::STableTreeView::SetCurrentGroupings

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 165 · function

```
void UE::Insights::STableTreeView::SetCurrentGroupings(TArray<TSharedPtr<FTreeNodeGrouping>> & InCurrentGroupings)
```

AST · строки 165–170

```
167 Вызывает PreChangeGroupings()
168 Записывает в CurrentGroupings значение InCurrentGroupings
169 Вызывает PostChangeGroupings()
```

<a id="sym-983527"></a>

## UE::Insights::STableTreeView::InitCommandList

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 174 · function

```
void UE::Insights::STableTreeView::InitCommandList()
```

AST · строки 174–214

```
176 Вызывает FTableTreeViewCommands::Register()
177 Записывает в CommandList значение MakeShared<FUICommandList>()
179 Вызывает CommandList->MapAction(FTableTreeViewCommands::Get().Command_CopyToClipboard, FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_CopySelectedToClipboard_Execute), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_CopySelectedToClipboard_CanExecute))
183 Вызывает CommandList->MapAction(FTableTreeViewCommands::Get().Command_CopyColumnToClipboard, FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_CopyColumnToClipboard_Execute), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_CopyColumnToClipboard_CanExecute))
187 Вызывает CommandList->MapAction(FTableTreeViewCommands::Get().Command_CopyColumnTooltipToClipboard, FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_Execute), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_CanExecute))
191 Вызывает CommandList->MapAction(FTableTreeViewCommands::Get().Command_ExpandSubtree, FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExpandSubtree_Execute), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExpandSubtree_CanExecute))
195 Вызывает CommandList->MapAction(FTableTreeViewCommands::Get().Command_ExpandCriticalPath, FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExpandCriticalPath_Execute), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExpandCriticalPath_CanExecute))
199 Вызывает CommandList->MapAction(FTableTreeViewCommands::Get().Command_CollapseSubtree, FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_CollapseSubtree_Execute), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_CollapseSubtree_CanExecute))
203 Вызывает CommandList->MapAction(FTableTreeViewCommands::Get().Command_ExportToFile, FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExportToFile_Execute, false, true), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExportToFile_CanExecute))
207 Вызывает CommandList->MapAction(FTableTreeViewCommands::Get().Command_ExportEntireTreeToFile, FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExportToFile_Execute, true, true), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExportToFile_CanExecute))
211 Вызывает CommandList->MapAction(FTableTreeViewCommands::Get().Command_ExportEntireTreeToFileExceptLeaves, FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExportToFile_Execute, true, false), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ExportToFile_CanExecute))
```

<a id="sym-983528"></a>

## UE::Insights::STableTreeView::Construct

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 218 · function

```
void UE::Insights::STableTreeView::Construct(const FArguments & InArgs,TSharedPtr<FTable> InTablePtr)
```

Передаёт управление ConstructWidget с аргументами InTablePtr. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает ConstructWidget(InTablePtr)
```

<a id="sym-983529"></a>

## UE::Insights::STableTreeView::ConstructWidget

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 226 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STableTreeView::ConstructWidget(TSharedPtr<FTable> InTablePtr)
```

AST · строки 226–341

```
228 Вызывает check(InTablePtr.IsValid())
229 Записывает в Table значение InTablePtr
231 Вызывает InitAvailableViewPresets()
233 Вызывает SAssignNew(ExternalScrollbar, SScrollBar) .AlwaysShowScrollbar(true)
236 Объявляет — auto WidgetContent = SNew(SVerticalBox);
238 Вызывает ConstructHeaderArea(WidgetContent)
241 Операция — WidgetContent->AddSlot() .FillHeight(1.0f) .Padding(0.0f, 6.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(TreeView, STreeView<FTableTreeNodePtr>) .ExternalScrollbar(ExternalScrollbar) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&FilteredGroupNodes) .OnGetChildren(this, &STableTreeView::TreeView_OnGetChildren) .OnGenerateRow(this, &STableTreeView::TreeView_OnGenerateRow) .OnSelectionChanged(this, &STableTreeView::TreeView_OnSelectionChanged) .OnExpansionChanged(this, &STableTreeView::TreeView_OnExpansionChanged) .OnMouseButtonDoubleClick(this, &STableTreeView::TreeView_OnMouseButtonDoubleClick) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &STableTreeView::TreeView_GetMenuContent)) .HeaderRow ( SAssignNew(TreeViewHeaderRow, SHeaderRow) .Visibility(EVisibility::Visible) ) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(16.0f) [ SAssignNew(AsyncOperationStatus, SAsyncOperationStatus, SharedThis(this)) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(0.0f, 30.0f, 0.0f, 0.0f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Visibility_Lambda([this]() -> EVisibility { return TreeViewBannerText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FInsightsCoreStyle::GetBrush("TreeViewBanner.WarningIcon")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(this, &STableTreeView::GetTreeViewBannerText) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f) [ SNew(SBox) .WidthOverride(FOptionalSize(13.0f)) [ ExternalScrollbar.ToSharedRef() ] ] ]
330 Вызывает ConstructFooterArea(WidgetContent)
332 Операция — ChildSlot [ WidgetContent ]
337 Вызывает InitNodeFiltering()
338 Вызывает InitHierarchyFiltering()
339 Вызывает InitializeAndShowHeaderColumns()
340 Вызывает InitCommandList()
```

<a id="sym-983530"></a>

## UE::Insights::STableTreeView::ConstructWidget::__anon6d96fe690102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 290 · function

```
EVisibility UE::Insights::STableTreeView::ConstructWidget::__anon6d96fe690102()
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [this]
291 Возвращает TreeViewBannerText.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-983531"></a>

## UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 347 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail()
```

AST · строки 347–411

```
349 Объявляет — TSharedRef<SWidget> Widget = SNew(SOverlay) + SOverlay::Slot() [ SNew(SComboButton) .HasDownArrow(false) .ToolTipText(LOCTEXT("GroupingsTooltip", "Groupings Hierarchy")) .OnGetMenuContent_Lambda([this]() -> TSharedRef<SWidget> { if (CurrentGroupings.Num() > 0) { return GetGroupingCrumbMenuContent(CurrentGroupings.Last()); } else { return SNew(SBox); } }) .OnComboBoxOpened_Lambda([this]() { if (CurrentGroupings.Num() > 0) { OnGroupingCrumbClicked(CurrentGroupings.Last()); } }) .ButtonContent() [ SNew(SBox) .HAlign(HAlign_Left) [ SAssignNew(GroupingBreadcrumbTrail, SBreadcrumbTrail<TSharedPtr<FTreeNodeGrouping>>) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .TextStyle(FAppStyle::Get(), "NormalText") .DelimiterImage(FAppStyle::Get().GetBrush("Icons.ChevronRight")) .ButtonContentPadding(FMargin(3.0f, 2.0f)) .GetCrumbButtonContent(this, &STableTreeView::GetGroupingCrumbButtonContent) .GetCrumbMenuContent(this, &STableTreeView::GetGroupingCrumbMenuContent) .OnCrumbClicked(this, &STableTreeView::OnGroupingCrumbClicked) .ToolTipText(LOCTEXT("GroupingCrumbTooltip", "Click a grouping to remove the additional groupings.\nClick a separator to add/insert a new grouping or to change the current groupings.")) ] ] ] + SOverlay::Slot() [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 6.0f, 0.0f)) .Visibility_Lambda([this]() ->EVisibility { return (CurrentGroupings.Num() == 1) ? EVisibility::HitTestInvisible : EVisibility::Collapsed; }) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) .Text(LOCTEXT("GroupingsHintText", "Click to add or edit groupings")) ] ];
409 Вызывает GroupingBreadcrumbTrail->ScrollToEnd()
410 Возвращает Widget
```

<a id="sym-983532"></a>

## UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail::__anon6d96fe690202

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 357 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail::__anon6d96fe690202()
```

Лямбда AST · строки 357–366

```
356 Захват лямбды — [this]
358 Если (CurrentGroupings.Num() > 0)
360   Возвращает GetGroupingCrumbMenuContent(CurrentGroupings.Last())
362 Иначе
364   Возвращает SNew(SBox)
```

<a id="sym-983533"></a>

## UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail::__anon6d96fe690302

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 368 · function

```
UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail::__anon6d96fe690302()
```

Лямбда AST · строки 368–373

```
367 Захват лямбды — [this]
369 Если (CurrentGroupings.Num() > 0)
371   Вызывает OnGroupingCrumbClicked(CurrentGroupings.Last())
```

<a id="sym-983534"></a>

## UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail::__anon6d96fe690402

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 399 · function

```
EVisibility UE::Insights::STableTreeView::ConstructHierarchyBreadcrumbTrail::__anon6d96fe690402()
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [this]
400 Возвращает (CurrentGroupings.Num() == 1) ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-983535"></a>

## UE::Insights::STableTreeView::ConstructFilterToolbar

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 417 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::STableTreeView::ConstructFilterToolbar()
```

AST · строки 417–437

```
419 Объявляет — TSharedPtr<SHorizontalBox> Box = SNew(SHorizontalBox);
421 Операция — Box->AddSlot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ ConstructSearchBox() ]
428 Операция — Box->AddSlot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ ConstructFilterConfiguratorButton() ]
436 Возвращает Box
```

<a id="sym-983536"></a>

## UE::Insights::STableTreeView::ConstructHeaderArea

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 443 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STableTreeView::ConstructHeaderArea(TSharedRef<SVerticalBox> InHostBox)
```

AST · строки 443–516

```
445 Объявляет — TSharedPtr<SWidget> FilterToolbarWidget = ConstructFilterToolbar();
446 Если (FilterToolbarWidget)
448   Операция — InHostBox->AddSlot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f) [ FilterToolbarWidget.ToSharedRef() ]
457 Объявляет — TSharedPtr<SWidget> HierarchyBreadcrumbTrailWidget = ConstructHierarchyBreadcrumbTrail();
458 Объявляет — TSharedPtr<SWidget> ToolbarWidget = ConstructToolbar();
459 Если (HierarchyBreadcrumbTrailWidget && ToolbarWidget)
461   Операция — InHostBox->AddSlot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ HierarchyBreadcrumbTrailWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ ToolbarWidget.ToSharedRef() ] ]
484 Иначе
484   Если (HierarchyBreadcrumbTrailWidget)
486     Операция — InHostBox->AddSlot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f) [ HierarchyBreadcrumbTrailWidget.ToSharedRef() ]
494   Иначе
494     Если (ToolbarWidget)
496       Операция — InHostBox->AddSlot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f) [ ToolbarWidget.ToSharedRef() ]
505 Объявляет — TSharedPtr<SWidget> ExtraToolbarWidget = ConstructExtraToolbar();
506 Если (ExtraToolbarWidget)
508   Операция — InHostBox->AddSlot() .VAlign(VAlign_Center) .AutoHeight() .Padding(2.0f) [ ExtraToolbarWidget.ToSharedRef() ]
```

<a id="sym-983537"></a>

## UE::Insights::STableTreeView::ConstructFooterArea

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 522 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STableTreeView::ConstructFooterArea(TSharedRef<SVerticalBox> InHostBox)
```

AST · строки 522–534

```
524 Объявляет — TSharedPtr<SWidget> FooterWidget = ConstructFooter();
525 Если (FooterWidget.IsValid())
527   Операция — InHostBox->AddSlot() .AutoHeight() .Padding(0.0f, 6.0f, 0.0f, 0.0f) [ FooterWidget.ToSharedRef() ]
```

<a id="sym-983538"></a>

## UE::Insights::STableTreeView::TreeView_GetMenuContent

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 539 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::STableTreeView::TreeView_GetMenuContent()
```

AST · строки 539–679

```
541 Вызывает FSlateApplication::Get().CloseToolTip()
543 Объявляет — TArray<FTableTreeNodePtr> SelectedNodes;
544 Объявляет — const int32 NumSelectedNodes = TreeView->GetSelectedItems(SelectedNodes);
545 Объявляет — FTableTreeNodePtr SelectedNode = NumSelectedNodes ? SelectedNodes[0] : nullptr;
547 Объявляет — FText SelectionStr;
548 Если (NumSelectedNodes == 0)
550   Записывает в SelectionStr значение LOCTEXT("NothingSelected", "Nothing selected")
552 Иначе
552   Если (NumSelectedNodes == 1)
554     Объявляет — FString ItemName = SelectedNode->GetDisplayName().ToString();
555     Объявляет — const int32 MaxStringLen = 64;
556     Если (ItemName.Len() > MaxStringLen)
558       Записывает в ItemName значение ItemName.Left(MaxStringLen) + TEXT("...")
560     Записывает в SelectionStr значение FText::FromString(ItemName)
562   Иначе
564     Записывает в SelectionStr значение FText::Format(LOCTEXT("MultipleSelection_Fmt", "{0} selected items"), FText::AsNumber(NumSelectedNodes))
567 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
568 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList.ToSharedRef());
570 Вызывает MenuBuilder.SetExtendersEnabled(true)
572 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
573 Вызывает MenuBuilder.PushExtender(Extender)
575 Вызывает ExtendMenu(Extender)
578 Вызывает MenuBuilder.BeginSection("Selection", LOCTEXT("ContextMenu_Section_Selection", "Selection"))
580 Операция — struct FLocal { static bool ReturnFalse() { return false; } }
588 Объявляет — FUIAction DummyUIAction;
589 Записывает в DummyUIAction.CanExecuteAction значение FCanExecuteAction::CreateStatic(&FLocal::ReturnFalse)
590 Вызывает MenuBuilder.AddMenuEntry ( SelectionStr, LOCTEXT("ContextMenu_Selection", "Currently selected items"), FSlateIcon(), DummyUIAction, NAME_None, EUserInterfaceActionType::Button )
600 Вызывает MenuBuilder.EndSection()
602 Вызывает MenuBuilder.BeginSection("Node", LOCTEXT("ContextMenu_Section_Node", "Node"))
604 Вызывает MenuBuilder.AddMenuEntry ( FTableTreeViewCommands::Get().Command_ExpandSubtree, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.ExpandSelection") )
613 Вызывает MenuBuilder.AddMenuEntry ( FTableTreeViewCommands::Get().Command_ExpandCriticalPath, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.ExpandSelection") )
622 Вызывает MenuBuilder.AddMenuEntry ( FTableTreeViewCommands::Get().Command_CollapseSubtree, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.CollapseSelection") )
632 Вызывает MenuBuilder.EndSection()
634 Вызывает MenuBuilder.BeginSection("Misc", LOCTEXT("ContextMenu_Section_Misc", "Miscellaneous"))
636 Вызывает MenuBuilder.AddMenuEntry ( FTableTreeViewCommands::Get().Command_CopyToClipboard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
645 Вызывает MenuBuilder.AddMenuEntry ( FTableTreeViewCommands::Get().Command_CopyColumnToClipboard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
654 Вызывает MenuBuilder.AddMenuEntry ( FTableTreeViewCommands::Get().Command_CopyColumnTooltipToClipboard, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy") )
663 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_Export_SubMenu", "Export"), LOCTEXT("ContextMenu_Export_SubMenu_Desc", "Exports to a file."), FNewMenuDelegate::CreateSP(this, &STableTreeView::TreeView_BuildExportMenu), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
672 Вызывает MenuBuilder.EndSection()
674 Вызывает ExtendMenu(MenuBuilder)
676 Вызывает MenuBuilder.PopExtender()
678 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-983539"></a>

## UE::Insights::STableTreeView::TreeView_GetMenuContent::FLocal::ReturnFalse

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 582 · function

```
bool UE::Insights::STableTreeView::TreeView_GetMenuContent::FLocal::ReturnFalse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 582–585

```
584 Возвращает false
```

<a id="sym-983540"></a>

## UE::Insights::STableTreeView::TreeView_BuildSortByMenu

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 683 · function

```
void UE::Insights::STableTreeView::TreeView_BuildSortByMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 683–748

```
685 Вызывает MenuBuilder.BeginSection("SortColumn", LOCTEXT("ContextMenu_Section_SortColumn", "Sort Column"))
688 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
690   Объявляет — const FTableColumn& Column = ColumnRef.Get();
691   Если (Column.IsVisible() && Column.CanBeSorted())
693     Объявляет — FUIAction Action_SortByColumn ( FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_SortByColumn_Execute, Column.GetId()), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_SortByColumn_CanExecute, Column.GetId()), FIsActionChecked::CreateSP(this, &STableTreeView::ContextMenu_SortByColumn_IsChecked, Column.GetId()) );
699     Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_SortByColumn, NAME_None, EUserInterfaceActionType::RadioButton )
711 Вызывает MenuBuilder.EndSection()
713 Вызывает MenuBuilder.BeginSection("SortMode", LOCTEXT("ContextMenu_Section_SortMode", "Sort Mode"))
715 Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_SortMode_Execute, EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &STableTreeView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Ascending) );
721 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortAscending", "Sort Ascending"), LOCTEXT("ContextMenu_SortAscending_Desc", "Sorts ascending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
731 Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_SortMode_Execute, EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_SortMode_CanExecute, EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &STableTreeView::ContextMenu_SortMode_IsChecked, EColumnSortMode::Descending) );
737 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_SortDescending", "Sort Descending"), LOCTEXT("ContextMenu_SortDescending_Desc", "Sorts descending."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
747 Вызывает MenuBuilder.EndSection()
```

<a id="sym-983541"></a>

## UE::Insights::STableTreeView::TreeView_BuildViewColumnMenu

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 752 · function

```
void UE::Insights::STableTreeView::TreeView_BuildViewColumnMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 752–778

```
754 Вызывает MenuBuilder.BeginSection("Columns", LOCTEXT("ContextMenu_Section_Columns", "Columns"))
756 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
758   Объявляет — const FTableColumn& Column = ColumnRef.Get();
760   Объявляет — FUIAction Action_ToggleColumn ( FExecuteAction::CreateSP(this, &STableTreeView::ToggleColumnVisibility, Column.GetId()), FCanExecuteAction::CreateSP(this, &STableTreeView::CanToggleColumnVisibility, Column.GetId()), FIsActionChecked::CreateSP(this, &STableTreeView::IsColumnVisible, Column.GetId()) );
766   Вызывает MenuBuilder.AddMenuEntry ( Column.GetTitleName(), Column.GetDescription(), FSlateIcon(), Action_ToggleColumn, NAME_None, EUserInterfaceActionType::ToggleButton )
777 Вызывает MenuBuilder.EndSection()
```

<a id="sym-983542"></a>

## UE::Insights::STableTreeView::TreeView_BuildExportMenu

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 782 · function

```
void UE::Insights::STableTreeView::TreeView_BuildExportMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 782–816

```
784 Вызывает MenuBuilder.SetSearchable(false)
786 Вызывает MenuBuilder.BeginSection("Export")
788 Вызывает MenuBuilder.AddMenuEntry ( FTableTreeViewCommands::Get().Command_ExportToFile, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
797 Вызывает MenuBuilder.AddMenuEntry ( FTableTreeViewCommands::Get().Command_ExportEntireTreeToFile, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
806 Вызывает MenuBuilder.AddMenuEntry ( FTableTreeViewCommands::Get().Command_ExportEntireTreeToFileExceptLeaves, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Save") )
815 Вызывает MenuBuilder.EndSection()
```

<a id="sym-983543"></a>

## UE::Insights::STableTreeView::InitializeAndShowHeaderColumns

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 820 · function

```
void UE::Insights::STableTreeView::InitializeAndShowHeaderColumns()
```

AST · строки 820–830

```
822 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
824   Объявляет — FTableColumn& Column = ColumnRef.Get();
825   Если (Column.ShouldBeVisible())
827     Вызывает ShowColumn(Column)
```

<a id="sym-983544"></a>

## UE::Insights::STableTreeView::RebuildColumns

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 834 · function

```
void UE::Insights::STableTreeView::RebuildColumns()
```

AST · строки 834–844

```
836 Вызывает TreeViewHeaderRow->ClearColumns()
837 Вызывает InitializeAndShowHeaderColumns()
839 Вызывает PreChangeGroupings()
840 Вызывает CreateGroupings()
841 Вызывает PostChangeGroupings()
843 Вызывает CreateSortings()
```

<a id="sym-983545"></a>

## UE::Insights::STableTreeView::GetColumnHeaderText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 848 · function

```
FText UE::Insights::STableTreeView::GetColumnHeaderText(const FName ColumnId) const
```

AST · строки 848–852

```
850 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
851 Возвращает Column.GetShortName()
```

<a id="sym-983546"></a>

## UE::Insights::STableTreeView::TreeViewHeaderRow_GenerateColumnMenu

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 856 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeView::TreeViewHeaderRow_GenerateColumnMenu(const FTableColumn & Column)
```

AST · строки 856–986

```
858 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
859 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
861 Вызывает MenuBuilder.BeginSection("Sorting", LOCTEXT("ContextMenu_Section_Sorting", "Sorting"))
863 Если (Column.CanBeSorted())
865   Объявляет — FUIAction Action_SortAscending ( FExecuteAction::CreateSP(this, &STableTreeView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Ascending), FCanExecuteAction::CreateSP(this, &STableTreeView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Ascending), FIsActionChecked::CreateSP(this, &STableTreeView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Ascending) );
871   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortAscending_Fmt", "Sort Ascending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortAscending_Desc_Fmt", "Sorts ascending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortUp"), Action_SortAscending, NAME_None, EUserInterfaceActionType::RadioButton )
881   Объявляет — FUIAction Action_SortDescending ( FExecuteAction::CreateSP(this, &STableTreeView::HeaderMenu_SortMode_Execute, Column.GetId(), EColumnSortMode::Descending), FCanExecuteAction::CreateSP(this, &STableTreeView::HeaderMenu_SortMode_CanExecute, Column.GetId(), EColumnSortMode::Descending), FIsActionChecked::CreateSP(this, &STableTreeView::HeaderMenu_SortMode_IsChecked, Column.GetId(), EColumnSortMode::Descending) );
887   Вызывает MenuBuilder.AddMenuEntry ( FText::Format(LOCTEXT("ContextMenu_SortDescending_Fmt", "Sort Descending (by {0})"), Column.GetTitleName()), FText::Format(LOCTEXT("ContextMenu_SortDescending_Desc_Fmt", "Sorts descending by {0}."), Column.GetTitleName()), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.SortDown"), Action_SortDescending, NAME_None, EUserInterfaceActionType::RadioButton )
898 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_SortBy_SubMenu", "Sort By"), LOCTEXT("ContextMenu_SortBy_SubMenu_Desc", "Sorts by a column."), FNewMenuDelegate::CreateSP(this, &STableTreeView::TreeView_BuildSortByMenu), false, FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.SortBy") )
907 Вызывает MenuBuilder.EndSection()
909 Вызывает MenuBuilder.BeginSection("ColumnVisibility", LOCTEXT("ContextMenu_Section_ColumnVisibility", "Column Visibility"))
911 Если (Column.CanBeHidden())
913   Объявляет — FUIAction Action_HideColumn ( FExecuteAction::CreateSP(this, &STableTreeView::HideColumn, Column.GetId()), FCanExecuteAction::CreateSP(this, &STableTreeView::CanHideColumn, Column.GetId()) );
918   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_HideColumn", "Hide"), LOCTEXT("ContextMenu_HideColumn_Desc", "Hides the selected column."), FSlateIcon(), Action_HideColumn, NAME_None, EUserInterfaceActionType::Button )
929 Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("ContextMenu_ViewColumn_SubMenu", "View Column"), LOCTEXT("ContextMenu_ViewColumn_SubMenu_Desc", "Hides or shows columns."), FNewMenuDelegate::CreateSP(this, &STableTreeView::TreeView_BuildViewColumnMenu), false, FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.ViewColumn") )
938 Объявляет — FUIAction Action_ShowAllColumns ( FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ShowAllColumns_Execute), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ShowAllColumns_CanExecute) );
943 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ShowAllColumns", "Show All Columns"), LOCTEXT("ContextMenu_ShowAllColumns_Desc", "Resets tree view to show all columns."), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ShowAllColumns, NAME_None, EUserInterfaceActionType::Button )
953 Объявляет — FUIAction Action_ResetColumns ( FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ResetColumns_Execute), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_ResetColumns_CanExecute) );
958 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_ResetColumns", "Reset Columns to Default"), LOCTEXT("ContextMenu_ResetColumns_Desc", "Resets columns to default."), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_ResetColumns, NAME_None, EUserInterfaceActionType::Button )
968 Объявляет — FUIAction Action_HideAllColumns ( FExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_HideAllColumns_Execute), FCanExecuteAction::CreateSP(this, &STableTreeView::ContextMenu_HideAllColumns_CanExecute) );
973 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ContextMenu_HideAllColumns", "Hide All Columns"), LOCTEXT("ContextMenu_HideAllColumns_Desc", "Resets tree view to hide all columns (except hierarchy)."), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.ResetColumn"), Action_HideAllColumns, NAME_None, EUserInterfaceActionType::Button )
983 Вызывает MenuBuilder.EndSection()
985 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-983547"></a>

## UE::Insights::STableTreeView::Tick

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 990 · function

```
void UE::Insights::STableTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 990–1014

```
992 Если (bRunInAsyncMode && bIsUpdateRunning && !bIsCloseScheduled)
994   Если (DispatchEvent.IsValid() && !DispatchEvent->IsComplete())
999     Если (!TreeView->IsPendingRefresh())
1001       Вызывает DispatchEvent->DispatchSubsequents()
1004   Иначе
1006     Вызывает check(InProgressAsyncOperationEvent.IsValid())
1007     Если (InProgressAsyncOperationEvent->IsComplete())
1009       Вызывает OnPostAsyncUpdate()
1010       Вызывает StartPendingAsyncOperations()
```

<a id="sym-983548"></a>

## UE::Insights::STableTreeView::UpdateTree

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1018 · function

```
void UE::Insights::STableTreeView::UpdateTree()
```

Передаёт управление OnNodeFilteringChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1018–1021

```
1020 Вызывает OnNodeFilteringChanged()
```

<a id="sym-983549"></a>

## UE::Insights::STableTreeView::InitNodeFiltering

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1027 · function

```
void UE::Insights::STableTreeView::InitNodeFiltering()
```

AST · строки 1027–1033

```
1028 Пустое тело функции.
```

<a id="sym-983550"></a>

## UE::Insights::STableTreeView::OnNodeFilteringChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1037 · function

```
void UE::Insights::STableTreeView::OnNodeFilteringChanged()
```

AST · строки 1037–1058

```
1039 Если (!bRunInAsyncMode)
1041   Вызывает ApplyNodeFiltering()
1042   Вызывает ApplyGrouping()
1043   Вызывает ApplySorting()
1044   Вызывает ApplyHierarchyFiltering()
1046 Иначе
1048   Вызывает AddPendingAsyncOperation(EAsyncOperationType::NodeFiltering)
1049   Если (!bIsUpdateRunning)
1051     Вызывает ScheduleNodeFilteringAsyncOperation()
1053   Иначе
1055     Вызывает CancelCurrentAsyncOp()
```

<a id="sym-983551"></a>

## UE::Insights::STableTreeView::ScheduleNodeFilteringAsyncOperationIfNeeded

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1062 · function

```
bool UE::Insights::STableTreeView::ScheduleNodeFilteringAsyncOperationIfNeeded()
```

AST · строки 1062–1075

```
1064 Если (HasPendingAsyncOperation(EAsyncOperationType::NodeFiltering) || HasInProgressAsyncOperation(EAsyncOperationType::NodeFiltering) || (FilterConfigurator.IsValid() && CurrentAsyncOpFilterConfigurator && *FilterConfigurator != *CurrentAsyncOpFilterConfigurator))
1070   Вызывает ScheduleNodeFilteringAsyncOperation()
1071   Возвращает true
1074 Возвращает false
```

<a id="sym-983552"></a>

## UE::Insights::STableTreeView::ScheduleNodeFilteringAsyncOperation

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1079 · function

```
void UE::Insights::STableTreeView::ScheduleNodeFilteringAsyncOperation()
```

AST · строки 1079–1089

```
1081 Вызывает OnPreAsyncUpdate()
1083 Вызывает ClearPendingAsyncOperation(EAsyncOperationType::NodeFiltering)
1085 Объявляет — FGraphEventRef CompletedEvent = StartNodeFilteringTask();
1086 Записывает в CompletedEvent значение StartGroupingTask(CompletedEvent)
1087 Записывает в CompletedEvent значение StartSortingTask(CompletedEvent)
1088 Записывает в InProgressAsyncOperationEvent значение StartHierarchyFilteringTask(CompletedEvent)
```

<a id="sym-983553"></a>

## UE::Insights::STableTreeView::StartNodeFilteringTask

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1093 · function

```
FGraphEventRef UE::Insights::STableTreeView::StartNodeFilteringTask(FGraphEventRef Prerequisite)
```

AST · строки 1093–1113

```
1095 Вызывает AddInProgressAsyncOperation(EAsyncOperationType::NodeFiltering)
1097 Если (FilterConfigurator.IsValid() && CurrentAsyncOpFilterConfigurator)
1099   Записывает в *CurrentAsyncOpFilterConfigurator значение *FilterConfigurator
1102 Объявляет — FGraphEventArray Prerequisites;
1103 Если (Prerequisite.IsValid())
1105   Вызывает Prerequisites.Add(Prerequisite)
1107 Иначе
1109   Вызывает Prerequisites.Add(DispatchEvent)
1112 Возвращает TGraphTask<FTableTreeViewNodeFilteringAsyncTask>::CreateTask(&Prerequisites).ConstructAndDispatchWhenReady(this)
```

<a id="sym-983554"></a>

## UE::Insights::STableTreeView::ApplyNodeFiltering

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1118 · function

```
void UE::Insights::STableTreeView::ApplyNodeFiltering()
```

AST · строки 1118–1164

```
1120 Объявляет — FStopwatch Stopwatch;
1121 Вызывает Stopwatch.Start()
1123 Объявляет — FFilterConfigurator* FilterConfiguratorToUse = bRunInAsyncMode ? CurrentAsyncOpFilterConfigurator : FilterConfigurator.Get();
1126 Вызывает FilteredNodes.Reset()
1127 Объявляет — const bool bHasValidFilterConfigurator = FilterConfiguratorToUse && !FilterConfiguratorToUse->IsEmpty();
1128 Объявляет — const bool bHasCustomNodeFilter = HasCustomNodeFilter();
1129 Если (bHasValidFilterConfigurator || bHasCustomNodeFilter)
1131   Перебор — for (const FTableTreeNodePtr& NodePtr : TableRowNodes)
1133     Если (AsyncOperationProgress.ShouldCancelAsyncOp())
1135       Выходит из ближайшего цикла или switch — break;
1137     Если ((!bHasValidFilterConfigurator || FilterNode(*FilterConfiguratorToUse, *NodePtr)) && (!bHasCustomNodeFilter || FilterNodeCustom(*NodePtr)))
1140       Вызывает FilteredNodes.Add(NodePtr)
1143   Если (FilteredNodes.Num() != TableRowNodes.Num())
1145     Записывает в FilteredNodesPtr значение &FilteredNodes
1147   Иначе
1149     Вызывает FilteredNodes.Reset()
1150     Записывает в FilteredNodesPtr значение &TableRowNodes
1153 Иначе
1155   Записывает в FilteredNodesPtr значение &TableRowNodes
1158 Вызывает Stopwatch.Stop()
1159 Объявляет — const double FilteringTime = Stopwatch.GetAccumulatedTime();
1160 Если (FilteringTime > 0.1)
1162   Вызывает UE_LOGF(LogInsights, Log, "[Tree - %ls] Node filtering completed in %.3fs.", *Table->GetDisplayName().ToString(), FilteringTime)
```

<a id="sym-983555"></a>

## UE::Insights::STableTreeView::FilterNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1168 · function

```
bool UE::Insights::STableTreeView::FilterNode(const FFilterConfigurator & InFilterConfigurator,const FTableTreeNode & InNode) const
```

AST · строки 1168–1172

```
1170 Вызывает UpdateFilterContext(InFilterConfigurator, InNode)
1171 Возвращает InFilterConfigurator.ApplyFilters(FilterContext)
```

<a id="sym-983556"></a>

## UE::Insights::STableTreeView::InitFilterConfigurator

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1176 · function

```
void UE::Insights::STableTreeView::InitFilterConfigurator(FFilterConfigurator & InOutFilterConfigurator)
```

AST · строки 1176–1236

```
1178 Перебор — for (const TSharedRef<FTableColumn>& Column : Table->GetColumns())
1180   Если (!Column->CanBeFiltered())
1182     Переходит к следующей итерации — continue;
1185   Выбор ветви — switch (Column->GetDataType())
1187     Ветка ETableCellDataType::Int64
1189       Объявляет — TSharedRef<FFilter> Filter = MakeShared<FFilter>( Column->GetIndex(), Column->GetTitleName(), Column->GetDescription(), EFilterDataType::Int64, Column->GetValueConverter(), FFilterService::Get()->GetIntegerOperators() );
1197       Вызывает InOutFilterConfigurator.Add(Filter)
1198       Вызывает FilterContext.AddFilterData<int64>(Column->GetIndex(), 0)
1199       Выходит из ближайшего цикла или switch — break;
1202     Ветка ETableCellDataType::Double
1204       Объявляет — TSharedRef<FFilter> Filter = MakeShared<FFilter>( Column->GetIndex(), Column->GetTitleName(), Column->GetDescription(), EFilterDataType::Double, Column->GetValueConverter(), FFilterService::Get()->GetDoubleOperators());
1211       Вызывает InOutFilterConfigurator.Add(Filter)
1212       Вызывает FilterContext.AddFilterData<double>(Column->GetIndex(), 0.0)
1213       Выходит из ближайшего цикла или switch — break;
1216     Ветка ETableCellDataType::CString
1217     Ветка ETableCellDataType::Text
1218     Ветка ETableCellDataType::Custom
1220       Если (!Column->IsHierarchy())
1222         Объявляет — TSharedRef<FFilter> Filter = MakeShared<FFilter>( Column->GetIndex(), Column->GetTitleName(), Column->GetDescription(), EFilterDataType::String, Column->GetValueConverter(), FFilterService::Get()->GetStringOperators());
1229         Вызывает InOutFilterConfigurator.Add(Filter)
1230         Вызывает FilterContext.AddFilterData<FString>(Column->GetIndex(), FString())
1232       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-983557"></a>

## UE::Insights::STableTreeView::UpdateFilterContext

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1240 · function

```
void UE::Insights::STableTreeView::UpdateFilterContext(const FFilterConfigurator & InFilterConfigurator,const FTableTreeNode & InNode) const
```

AST · строки 1240–1277

```
1242 Перебор — for (const TSharedRef<FTableColumn>& Column : Table->GetColumns())
1244   Если (!Column->CanBeFiltered() || !InFilterConfigurator.IsKeyUsed(Column->GetIndex()) || !Column->GetValue(InNode).IsSet())
1248     Переходит к следующей итерации — continue;
1251   Выбор ветви — switch (Column->GetDataType())
1253     Ветка ETableCellDataType::Int64
1255       Вызывает FilterContext.SetFilterData<int64>(Column->GetIndex(), Column->GetValue(InNode)->AsInt64())
1256       Выходит из ближайшего цикла или switch — break;
1259     Ветка ETableCellDataType::Double
1261       Вызывает FilterContext.SetFilterData<double>(Column->GetIndex(), Column->GetValue(InNode)->AsDouble())
1262       Выходит из ближайшего цикла или switch — break;
1265     Ветка ETableCellDataType::CString
1266     Ветка ETableCellDataType::Text
1267     Ветка ETableCellDataType::Custom
1269       Если (!Column->IsHierarchy())
1271         Вызывает FilterContext.SetFilterData<FString>(Column->GetIndex(), Column->GetValue(InNode)->AsString())
1273       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-983558"></a>

## UE::Insights::STableTreeView::ConstructFilterConfiguratorButton

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1282 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STableTreeView::ConstructFilterConfiguratorButton()
```

AST · строки 1282–1297

```
1284 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("FilterConfiguratorBtn_ToolTip", "Opens the filter configurator window.")) .IsEnabled_Lambda([this]() { return Table.IsValid() && Table->IsValid(); }) .OnClicked(this, &STableTreeView::FilterConfigurator_OnClicked) [ SNew(SImage) .Image(FInsightsCoreStyle::GetBrush("Icons.ClassicFilterConfig")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-983559"></a>

## UE::Insights::STableTreeView::ConstructFilterConfiguratorButton::__anon6d96fe690502

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1288 · function

```
UE::Insights::STableTreeView::ConstructFilterConfiguratorButton::__anon6d96fe690502()
```

Лямбда AST · строки 1288–1290

```
1287 Захват лямбды — [this]
1289 Возвращает Table.IsValid() && Table->IsValid()
```

<a id="sym-983560"></a>

## UE::Insights::STableTreeView::FilterConfigurator_OnClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1302 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::Insights::STableTreeView::FilterConfigurator_OnClicked()
```

AST · строки 1302–1315

```
1304 Если (!FilterConfigurator.IsValid())
1306   Записывает в FilterConfigurator значение MakeShared<FFilterConfigurator>()
1307   Вызывает InitFilterConfigurator(*FilterConfigurator)
1308   Записывает в OnFilterChangesCommittedHandle значение FilterConfigurator->GetOnChangesCommittedEvent().AddSP(this, &STableTreeView::OnNodeFilteringChanged)
1309   Записывает в CurrentAsyncOpFilterConfigurator значение new FFilterConfigurator(*FilterConfigurator)
1312 Вызывает FFilterService::Get()->CreateFilterConfiguratorWidget(FilterConfigurator, SharedThis(this))
1314 Возвращает FReply::Handled()
```

<a id="sym-983561"></a>

## UE::Insights::STableTreeView::InitHierarchyFiltering

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1321 · function

```
void UE::Insights::STableTreeView::InitHierarchyFiltering()
```

AST · строки 1321–1341

```
1324 Записывает в TextFilter значение MakeShared<FTableTreeNodeTextFilter>(FTableTreeNodeTextFilter::FItemToStringArray::CreateStatic(&STableTreeView::HandleItemToStringArray))
1326 Если (bRunInAsyncMode)
1329   Записывает в CurrentAsyncOpTextFilter значение MakeShared<FTableTreeNodeTextFilter>(FTableTreeNodeTextFilter::FItemToStringArray::CreateStatic(&STableTreeView::HandleItemToStringArray))
1332 Записывает в Filters значение MakeShared<FTableTreeNodeFilterCollection>()
1333 Если (bRunInAsyncMode)
1335   Вызывает Filters->Add(CurrentAsyncOpTextFilter)
1337 Иначе
1339   Вызывает Filters->Add(TextFilter)
```

<a id="sym-983562"></a>

## UE::Insights::STableTreeView::HandleItemToStringArray

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1345 · function

```
void UE::Insights::STableTreeView::HandleItemToStringArray(const FTableTreeNodePtr & FTableTreeNodePtr,TArray<FString> & OutSearchStrings)
```

AST · строки 1345–1348

```
1347 Вызывает OutSearchStrings.Add(FTableTreeNodePtr->GetDisplayName().ToString())
```

<a id="sym-983563"></a>

## UE::Insights::STableTreeView::OnHierarchyFilteringChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1352 · function

```
void UE::Insights::STableTreeView::OnHierarchyFilteringChanged()
```

AST · строки 1352–1370

```
1354 Если (!bRunInAsyncMode)
1356   Вызывает ApplyHierarchyFiltering()
1358 Иначе
1360   Вызывает AddPendingAsyncOperation(EAsyncOperationType::HierarchyFiltering)
1361   Если (!bIsUpdateRunning)
1363     Вызывает ScheduleHierarchyFilteringAsyncOperation()
1365   Иначе
1367     Вызывает CancelCurrentAsyncOp()
```

<a id="sym-983564"></a>

## UE::Insights::STableTreeView::ScheduleHierarchyFilteringAsyncOperationIfNeeded

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1374 · function

```
bool UE::Insights::STableTreeView::ScheduleHierarchyFilteringAsyncOperationIfNeeded()
```

AST · строки 1374–1385

```
1376 Если (HasPendingAsyncOperation(EAsyncOperationType::HierarchyFiltering) || HasInProgressAsyncOperation(EAsyncOperationType::HierarchyFiltering) || TextFilter->GetRawFilterText().CompareTo(CurrentAsyncOpTextFilter->GetRawFilterText()) != 0)
1380   Вызывает ScheduleHierarchyFilteringAsyncOperation()
1381   Возвращает true
1384 Возвращает false
```

<a id="sym-983565"></a>

## UE::Insights::STableTreeView::ScheduleHierarchyFilteringAsyncOperation

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1389 · function

```
void UE::Insights::STableTreeView::ScheduleHierarchyFilteringAsyncOperation()
```

AST · строки 1389–1396

```
1391 Вызывает OnPreAsyncUpdate()
1393 Вызывает ClearPendingAsyncOperation(EAsyncOperationType::HierarchyFiltering)
1395 Записывает в InProgressAsyncOperationEvent значение StartHierarchyFilteringTask()
```

<a id="sym-983566"></a>

## UE::Insights::STableTreeView::StartHierarchyFilteringTask

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1400 · function

```
FGraphEventRef UE::Insights::STableTreeView::StartHierarchyFilteringTask(FGraphEventRef Prerequisite)
```

AST · строки 1400–1417

```
1402 Вызывает AddInProgressAsyncOperation(EAsyncOperationType::HierarchyFiltering)
1404 Вызывает CurrentAsyncOpTextFilter->SetRawFilterText(TextFilter->GetRawFilterText())
1406 Объявляет — FGraphEventArray Prerequisites;
1407 Если (Prerequisite.IsValid())
1409   Вызывает Prerequisites.Add(Prerequisite)
1411 Иначе
1413   Вызывает Prerequisites.Add(DispatchEvent)
1416 Возвращает TGraphTask<FTableTreeViewHierarchyFilteringAsyncTask>::CreateTask(&Prerequisites).ConstructAndDispatchWhenReady(this)
```

<a id="sym-983567"></a>

## UE::Insights::STableTreeView::ApplyHierarchyFiltering

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1422 · function

```
void UE::Insights::STableTreeView::ApplyHierarchyFiltering()
```

AST · строки 1422–1465

```
1424 Объявляет — FStopwatch Stopwatch;
1425 Вызывает Stopwatch.Start()
1427 Объявляет — const bool bIsEmptyFilter = bRunInAsyncMode ? CurrentAsyncOpTextFilter->GetRawFilterText().IsEmpty() : TextFilter->GetRawFilterText().IsEmpty();
1428 Если (bIsEmptyFilter)
1430   Вызывает ApplyEmptyHierarchyFilteringRec(Root)
1432 Иначе
1434   Вызывает ApplyHierarchyFilteringRec(Root)
1438 Объявляет — const TArray<FBaseTreeNodePtr>& RootChildren = Root->GetFilteredChildren();
1439 Вызывает FilteredGroupNodes.Reset(RootChildren.Num())
1440 Перебор — for (const FBaseTreeNodePtr& ChildNodePtr : RootChildren)
1442   Если (ChildNodePtr->IsGroup())
1444     Вызывает FilteredGroupNodes.Add(StaticCastSharedPtr<FTableTreeNode>(ChildNodePtr))
1449 Если (!bRunInAsyncMode)
1451   Вызывает Root->SetExpansion(true)
1452   Вызывает ApplyNodeExpansion(Root)
1454   Вызывает TreeView->RequestTreeRefresh()
1457 Вызывает UpdateBannerText()
1459 Вызывает Stopwatch.Stop()
1460 Объявляет — const double FilteringTime = Stopwatch.GetAccumulatedTime();
1461 Если (FilteringTime > 0.1)
1463   Вызывает UE_LOGF(LogInsights, Log, "[Tree - %ls] Hierarchy filtering completed in %.3fs.", *Table->GetDisplayName().ToString(), FilteringTime)
```

<a id="sym-983568"></a>

## UE::Insights::STableTreeView::ApplyEmptyHierarchyFilteringRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1469 · function

```
void UE::Insights::STableTreeView::ApplyEmptyHierarchyFilteringRec(FTableTreeNodePtr NodePtr)
```

AST · строки 1469–1480

```
1471 Если (NodePtr->IsGroup())
1474   Вызывает MakeSubtreeVisible(NodePtr, true)
1476 Иначе
1478   Вызывает NodePtr->SetIsFiltered(false)
```

<a id="sym-983569"></a>

## UE::Insights::STableTreeView::ApplyHierarchyFilteringRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1484 · function

```
bool UE::Insights::STableTreeView::ApplyHierarchyFilteringRec(FTableTreeNodePtr NodePtr)
```

AST · строки 1484–1534

```
1486 Объявляет — bool bIsNodeVisible = Filters->PassesAllFilters(NodePtr);
1488 Если (NodePtr->IsGroup())
1491   Если (bIsNodeVisible)
1493     Вызывает MakeSubtreeVisible(NodePtr, false)
1494     Возвращает true
1497   Объявляет — const TArray<FBaseTreeNodePtr>& GroupChildren = NodePtr->GetChildren();
1499   Вызывает NodePtr->ClearFilteredChildren(0)
1501   Объявляет — int32 NumVisibleChildren = 0;
1502   Перебор — for (const FBaseTreeNodePtr& GroupChildNodePtr : GroupChildren)
1504     Если (AsyncOperationProgress.ShouldCancelAsyncOp())
1506       Выходит из ближайшего цикла или switch — break;
1510     Объявляет — const FTableTreeNodePtr& ChildNodePtr = StaticCastSharedPtr<FTableTreeNode>(GroupChildNodePtr);
1511     Если (ApplyHierarchyFilteringRec(ChildNodePtr))
1513       Вызывает NodePtr->AddFilteredChild(ChildNodePtr)
1514       Операция — NumVisibleChildren++
1518   Объявляет — const bool bIsGroupNodeVisible = bIsNodeVisible || NumVisibleChildren > 0;
1519   Если (bIsGroupNodeVisible)
1521     Вызывает NodePtr->SetExpansion(true)
1522     Если (!bRunInAsyncMode)
1524       Вызывает TreeView->SetItemExpansion(NodePtr, true)
1527   Возвращает bIsGroupNodeVisible
1529 Иначе
1531   Вызывает NodePtr->SetIsFiltered(!bIsNodeVisible)
1532   Возвращает bIsNodeVisible
```

<a id="sym-983570"></a>

## UE::Insights::STableTreeView::MakeSubtreeVisible

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1538 · function

```
bool UE::Insights::STableTreeView::MakeSubtreeVisible(FTableTreeNodePtr NodePtr,bool bFilterIsEmpty)
```

AST · строки 1538–1570

```
1540 Объявляет — bool bPassesNonEmptyFilter = !bFilterIsEmpty && Filters->PassesAllFilters(NodePtr);
1541 Если (NodePtr->IsGroup())
1543   Объявляет — const TArray<FBaseTreeNodePtr>& GroupChildren = NodePtr->GetChildren();
1545   Вызывает NodePtr->ClearFilteredChildren(bFilterIsEmpty ? GroupChildren.Num() : 0)
1547   Объявляет — bool bShouldExpand = NodePtr->IsExpanded();
1548   Перебор — for (const FBaseTreeNodePtr& GroupChildNodePtr : GroupChildren)
1550     Если (AsyncOperationProgress.ShouldCancelAsyncOp())
1552       Выходит из ближайшего цикла или switch — break;
1555     Объявляет — const FTableTreeNodePtr& ChildNodePtr = StaticCastSharedPtr<FTableTreeNode>(GroupChildNodePtr);
1556     Обновляет bShouldExpand операцией |= с MakeSubtreeVisible(ChildNodePtr, bFilterIsEmpty)
1557     Вызывает NodePtr->AddFilteredChild(ChildNodePtr)
1558     Вызывает NodePtr->SetExpansion(bShouldExpand)
1559     Если (!bRunInAsyncMode)
1561       Вызывает TreeView->SetItemExpansion(NodePtr, bShouldExpand)
1565   Возвращает bShouldExpand || bPassesNonEmptyFilter
1568 Вызывает NodePtr->SetIsFiltered(false)
1569 Возвращает bPassesNonEmptyFilter
```

<a id="sym-983571"></a>

## UE::Insights::STableTreeView::ConstructSearchBox

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1577 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STableTreeView::ConstructSearchBox()
```

AST · строки 1577–1585

```
1579 Вызывает SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchBox_Hint", "Search")) .ToolTipText(LOCTEXT("SearchBox_ToolTip", "Type here to search the tree hierarchy by item or group name.")) .OnTextChanged(this, &STableTreeView::SearchBox_OnTextChanged)
1584 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-983572"></a>

## UE::Insights::STableTreeView::SearchBox_OnTextChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1590 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STableTreeView::SearchBox_OnTextChanged(const FText & InFilterText)
```

AST · строки 1590–1595

```
1592 Вызывает TextFilter->SetRawFilterText(InFilterText)
1593 Вызывает SearchBox->SetError(TextFilter->GetFilterErrorText())
1594 Вызывает OnHierarchyFilteringChanged()
```

<a id="sym-983573"></a>

## UE::Insights::STableTreeView::TreeView_Refresh

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1601 · function

```
void UE::Insights::STableTreeView::TreeView_Refresh()
```

AST · строки 1601–1607

```
1603 Если (TreeView.IsValid())
1605   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-983574"></a>

## UE::Insights::STableTreeView::TreeView_OnSelectionChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1611 · function

```
void UE::Insights::STableTreeView::TreeView_OnSelectionChanged(FTableTreeNodePtr SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 1611–1613

```
1612 Пустое тело функции.
```

<a id="sym-983575"></a>

## UE::Insights::STableTreeView::TreeView_OnExpansionChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1617 · function

```
void UE::Insights::STableTreeView::TreeView_OnExpansionChanged(FTableTreeNodePtr TreeNode,bool bShouldBeExpanded)
```

AST · строки 1617–1627

```
1619 Если (TreeNode->IsExpanded() != bShouldBeExpanded)
1621   Вызывает TreeNode->SetExpansion(bShouldBeExpanded)
1622   Если (bShouldBeExpanded)
1624     Вызывает ApplyNodeExpansion(TreeNode)
```

<a id="sym-983576"></a>

## UE::Insights::STableTreeView::TreeView_OnGetChildren

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1631 · function

```
void UE::Insights::STableTreeView::TreeView_OnGetChildren(FTableTreeNodePtr InParent,TArray<FTableTreeNodePtr> & OutChildren)
```

AST · строки 1631–1694

```
1633 Если (InParent->OnLazyCreateChildren(SharedThis(this)))
1639   Объявляет — const FTreeNodeGrouping* AuthorGrouping = InParent->GetAuthorGrouping();
1640   Если (AuthorGrouping)
1642     Объявляет — TArray<TSharedPtr<FTreeNodeGrouping>> Groupings;
1644     Объявляет — bool bFound = false;
1645     Перебор — for (TSharedPtr<FTreeNodeGrouping> Grouping : CurrentGroupings)
1647       Если (bFound)
1649         Вызывает Groupings.Add(Grouping)
1651       Иначе
1653         Если (Grouping.Get() == AuthorGrouping)
1655           Записывает в bFound значение true
1660     Если (Groupings.Num() > 0)
1663       Объявляет — TArray<FTableTreeNodePtr> ChildNodes;
1664       Вызывает InParent->SwapChildrenFast(reinterpret_cast<TArray<FBaseTreeNodePtr>&>(ChildNodes))
1666       Вызывает GroupNodesRec(ChildNodes, *InParent, 0, Groupings)
1671   Вызывает UpdateAggregatedValuesRec(*InParent)
1672   Объявляет — FTableTreeNodePtr Node = StaticCastSharedPtr<FTableTreeNode>(InParent->GetParent());
1673   Цикл с условием — while (Node)
1675     Вызывает UpdateAggregatedValuesSingleNode(*Node)
1676     Записывает в Node значение StaticCastSharedPtr<FTableTreeNode>(Node->GetParent())
1680   Если (CurrentSorter.IsValid())
1682     Вызывает SortTreeNodesRec(*InParent, *CurrentSorter, ColumnSortMode)
1686   Вызывает InParent->ResetFilteredChildrenRec()
1689 Объявляет — const TArray<FBaseTreeNodePtr>& FilteredChildren = InParent->GetFilteredChildren();
1690 Перебор — for (const FBaseTreeNodePtr& NodePtr : FilteredChildren)
1692   Вызывает OutChildren.Add(StaticCastSharedPtr<FTableTreeNode>(NodePtr))
```

<a id="sym-983577"></a>

## UE::Insights::STableTreeView::TreeView_OnMouseButtonDoubleClick

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1698 · function

```
void UE::Insights::STableTreeView::TreeView_OnMouseButtonDoubleClick(FTableTreeNodePtr NodePtr)
```

AST · строки 1698–1705

```
1700 Если (NodePtr->IsGroup())
1702   Объявляет — const bool bIsGroupExpanded = TreeView->IsItemExpanded(NodePtr);
1703   Вызывает TreeView->SetItemExpansion(NodePtr, !bIsGroupExpanded)
```

<a id="sym-983578"></a>

## UE::Insights::STableTreeView::TreeView_OnGenerateRow

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1711 · function

```
TSharedRef<ITableRow> UE::Insights::STableTreeView::TreeView_OnGenerateRow(FTableTreeNodePtr NodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1711–1724

```
1713 Объявляет — TSharedRef<ITableRow> TableRow = SNew(STableTreeViewRow, OwnerTable) .OnShouldBeEnabled(this, &STableTreeView::TableRow_ShouldBeEnabled) .OnIsColumnVisible(this, &STableTreeView::IsColumnVisible) .OnSetHoveredCell(this, &STableTreeView::TableRow_SetHoveredCell) .OnGetColumnOutlineHAlignmentDelegate(this, &STableTreeView::TableRow_GetColumnOutlineHAlignment) .HighlightText(this, &STableTreeView::TableRow_GetHighlightText) .TablePtr(Table) .TableTreeNodePtr(NodePtr);
1723 Возвращает TableRow
```

<a id="sym-983579"></a>

## UE::Insights::STableTreeView::TableRow_ShouldBeEnabled

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1728 · function

```
bool UE::Insights::STableTreeView::TableRow_ShouldBeEnabled(FTableTreeNodePtr NodePtr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1728–1731

```
1730 Возвращает true
```

<a id="sym-983580"></a>

## UE::Insights::STableTreeView::TableRow_SetHoveredCell

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1735 · function

```
void UE::Insights::STableTreeView::TableRow_SetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FTableTreeNodePtr InNodePtr)
```

AST · строки 1735–1743

```
1737 Объявляет — const bool bIsAnyMenusVisible = FSlateApplication::Get().AnyMenusVisible();
1738 Если (!HasMouseCapture() && !bIsAnyMenusVisible)
1740   Записывает в HoveredColumnId значение InColumnPtr ? InColumnPtr->GetId() : FName()
1741   Записывает в HoveredNodePtr значение InNodePtr
```

<a id="sym-983581"></a>

## UE::Insights::STableTreeView::TableRow_GetColumnOutlineHAlignment

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1747 · function

```
EHorizontalAlignment UE::Insights::STableTreeView::TableRow_GetColumnOutlineHAlignment(const FName ColumnId) const
```

AST · строки 1747–1766

```
1749 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = TreeViewHeaderRow->GetColumns();
1752 Если (Columns.Num() == 0 || Columns[0].ColumnId == ColumnId)
1755   Возвращает HAlign_Left
1758 Иначе
1758   Если (Columns[Columns.Num() - 1].ColumnId == ColumnId)
1760     Возвращает HAlign_Right
1764 Возвращает HAlign_Center
```

<a id="sym-983582"></a>

## UE::Insights::STableTreeView::TableRow_GetHighlightText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1770 · function

```
FText UE::Insights::STableTreeView::TableRow_GetHighlightText() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1770–1773

```
1772 Возвращает SearchBox->GetText()
```

<a id="sym-983583"></a>

## UE::Insights::STableTreeView::OnGroupingChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1779 · function

```
void UE::Insights::STableTreeView::OnGroupingChanged()
```

AST · строки 1779–1799

```
1781 Если (!bRunInAsyncMode)
1783   Вызывает ApplyGrouping()
1784   Вызывает ApplySorting()
1785   Вызывает ApplyHierarchyFiltering()
1787 Иначе
1789   Вызывает AddPendingAsyncOperation(EAsyncOperationType::Grouping)
1790   Если (!bIsUpdateRunning)
1792     Вызывает ScheduleGroupingAsyncOperation()
1794   Иначе
1796     Вызывает CancelCurrentAsyncOp()
```

<a id="sym-983584"></a>

## UE::Insights::STableTreeView::ScheduleGroupingAsyncOperationIfNeeded

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1803 · function

```
bool UE::Insights::STableTreeView::ScheduleGroupingAsyncOperationIfNeeded()
```

AST · строки 1803–1834

```
1805 Объявляет — bool bIsGroupingNeeded = HasPendingAsyncOperation(EAsyncOperationType::Grouping) || HasInProgressAsyncOperation(EAsyncOperationType::Grouping);
1809 Если (!bIsGroupingNeeded && CurrentGroupings.Num() != CurrentAsyncOpGroupings.Num())
1812   Записывает в bIsGroupingNeeded значение true
1815 Если (!bIsGroupingNeeded)
1817   Цикл — for (int32 Index = 0; Index < CurrentGroupings.Num(); ++Index)
1819     Если (CurrentGroupings[Index] != CurrentAsyncOpGroupings[Index])
1821       Записывает в bIsGroupingNeeded значение true
1822       Выходит из ближайшего цикла или switch — break;
1827 Если (bIsGroupingNeeded)
1829   Вызывает ScheduleGroupingAsyncOperation()
1830   Возвращает true
1833 Возвращает false
```

<a id="sym-983585"></a>

## UE::Insights::STableTreeView::ScheduleGroupingAsyncOperation

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1838 · function

```
void UE::Insights::STableTreeView::ScheduleGroupingAsyncOperation()
```

AST · строки 1838–1847

```
1840 Вызывает OnPreAsyncUpdate()
1842 Вызывает ClearPendingAsyncOperation(EAsyncOperationType::Grouping)
1844 Объявляет — FGraphEventRef CompletedEvent = StartGroupingTask();
1845 Записывает в CompletedEvent значение StartSortingTask(CompletedEvent)
1846 Записывает в InProgressAsyncOperationEvent значение StartHierarchyFilteringTask(CompletedEvent)
```

<a id="sym-983586"></a>

## UE::Insights::STableTreeView::StartGroupingTask

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1851 · function

```
FGraphEventRef UE::Insights::STableTreeView::StartGroupingTask(FGraphEventRef Prerequisite)
```

AST · строки 1851–1868

```
1853 Вызывает AddInProgressAsyncOperation(EAsyncOperationType::Grouping)
1855 Записывает в CurrentAsyncOpGroupings значение CurrentGroupings
1857 Объявляет — FGraphEventArray Prerequisites;
1858 Если (Prerequisite.IsValid())
1860   Вызывает Prerequisites.Add(Prerequisite)
1862 Иначе
1864   Вызывает Prerequisites.Add(DispatchEvent)
1867 Возвращает TGraphTask<FTableTreeViewGroupingAsyncTask>::CreateTask(&Prerequisites).ConstructAndDispatchWhenReady(this, &CurrentAsyncOpGroupings)
```

<a id="sym-983587"></a>

## UE::Insights::STableTreeView::ApplyGrouping

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1872 · function

```
void UE::Insights::STableTreeView::ApplyGrouping()
```

Передаёт управление CreateGroups с аргументами CurrentGroupings. Сам вызов записан как отдельная инструкция.

AST · строки 1872–1875

```
1874 Вызывает CreateGroups(CurrentGroupings)
```

<a id="sym-983588"></a>

## UE::Insights::STableTreeView::CreateGroups

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1880 · function

```
void UE::Insights::STableTreeView::CreateGroups(const TArray<TSharedPtr<FTreeNodeGrouping>> & Groupings)
```

AST · строки 1880–1904

```
1882 Если (FilteredNodesPtr->Num() == 0)
1884   Вызывает Root->ClearChildren()
1885   Завершает вызов без значения
1888 Объявляет — FStopwatch Stopwatch;
1889 Вызывает Stopwatch.Start()
1891 Если (Groupings.Num() > 0)
1893   Вызывает GroupNodesRec(*FilteredNodesPtr, *Root, 0, Groupings)
1896 Вызывает Stopwatch.Stop()
1897 Объявляет — const double GroupingTime = Stopwatch.GetAccumulatedTime();
1898 Если (GroupingTime > 0.1)
1900   Вызывает UE_LOGF(LogInsights, Log, "[Tree - %ls] Grouping completed in %.3fs.", *Table->GetDisplayName().ToString(), GroupingTime)
1903 Вызывает UpdateAggregatedValuesRec(*Root)
```

<a id="sym-983589"></a>

## UE::Insights::STableTreeView::GroupNodesRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1908 · function

```
void UE::Insights::STableTreeView::GroupNodesRec(const TArray<FTableTreeNodePtr> & Nodes,FTableTreeNode & ParentGroup,int32 GroupingDepth,const TArray<TSharedPtr<FTreeNodeGrouping>> & Groupings)
```

AST · строки 1908–1983

```
1910 Если (AsyncOperationProgress.ShouldCancelAsyncOp())
1912   Завершает вызов без значения
1915 Если (!ensure(GroupingDepth < Groupings.Num()))
1917   Завершает вызов без значения
1920 Объявляет — TSet<FBaseTreeNode*> OldGroupNodes;
1923 Перебор — for (FBaseTreeNodePtr NodePtr : Nodes)
1925   Если (NodePtr->IsGroup() && NodePtr->Is<FTableTreeNode>())
1927     Вызывает OldGroupNodes.Add(NodePtr.Get())
1929     Объявляет — FTableTreeNode& Group = NodePtr->As<FTableTreeNode>();
1932     Объявляет — TArray<FTableTreeNodePtr> ChildNodes;
1933     Вызывает Group.SwapChildrenFast(reinterpret_cast<TArray<FBaseTreeNodePtr>&>(ChildNodes))
1935     Вызывает GroupNodesRec(ChildNodes, Group, GroupingDepth, Groupings)
1939 Вызывает ParentGroup.ClearChildren()
1942 Объявляет — FTreeNodeGrouping& Grouping = *Groupings[GroupingDepth];
1943 Вызывает Grouping.GroupNodes(Nodes, ParentGroup, Table, AsyncOperationProgress)
1945 Если (AsyncOperationProgress.ShouldCancelAsyncOp())
1947   Завершает вызов без значения
1950 Если (GroupingDepth < Groupings.Num() - 1)
1953   Перебор — for (FBaseTreeNodePtr GroupPtr : ParentGroup.GetChildren())
1955     Если (GroupPtr->IsGroup() && GroupPtr->Is<FTableTreeNode>())
1957       Если (!OldGroupNodes.Contains(GroupPtr.Get()))
1959         Объявляет — FTableTreeNode& Group = GroupPtr->As<FTableTreeNode>();
1962         Объявляет — TArray<FTableTreeNodePtr> ChildNodes;
1963         Вызывает Group.SwapChildrenFast(reinterpret_cast<TArray<FBaseTreeNodePtr>&>(ChildNodes))
1965         Вызывает GroupNodesRec(ChildNodes, Group, GroupingDepth + 1, Groupings)
1971 Если (!bRunInAsyncMode)
1974   Перебор — for (FBaseTreeNodePtr GroupPtr : ParentGroup.GetChildren())
1976     Если (GroupPtr->IsGroup() && GroupPtr->Is<FTableTreeNode>())
1978       Объявляет — FTableTreeNodePtr TableTreeGroupPtr = StaticCastSharedPtr<FTableTreeNode>(GroupPtr);
1979       Вызывает TreeView->SetItemExpansion(TableTreeGroupPtr, TableTreeGroupPtr->IsExpanded())
```

<a id="sym-983590"></a>

## UE::Insights::STableTreeView::CreateGroupings

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 1987 · function

```
void UE::Insights::STableTreeView::CreateGroupings()
```

AST · строки 1987–2000

```
1989 Вызывает AvailableGroupings.Reset()
1990 Вызывает CurrentGroupings.Reset()
1992 Вызывает InternalCreateGroupings()
1994 Если (CurrentGroupings.IsEmpty() && AvailableGroupings.Num() > 0)
1996   Вызывает CurrentGroupings.Add(AvailableGroupings[0])
1999 Вызывает RebuildGroupingCrumbs()
```

<a id="sym-983591"></a>

## UE::Insights::STableTreeView::InternalCreateGroupings

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2004 · function

```
void UE::Insights::STableTreeView::InternalCreateGroupings()
```

AST · строки 2004–2067

```
2006 Вызывает AvailableGroupings.Add(MakeShared<FTreeNodeGroupingFlat>())
2011 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
2013   Объявляет — const FTableColumn& Column = ColumnRef.Get();
2014   Если (!Column.IsHierarchy())
2016     Выбор ветви — switch (Column.GetDataType())
2018       Ветка ETableCellDataType::Bool
2019         Вызывает AvailableGroupings.Add(MakeShared<FTreeNodeGroupingByUniqueValueBool>(ColumnRef))
2020         Выходит из ближайшего цикла или switch — break;
2022       Ветка ETableCellDataType::Int64
2023         Вызывает AvailableGroupings.Add(MakeShared<FTreeNodeGroupingByUniqueValueInt64>(ColumnRef))
2024         Выходит из ближайшего цикла или switch — break;
2026       Ветка ETableCellDataType::Float
2027         Вызывает AvailableGroupings.Add(MakeShared<FTreeNodeGroupingByUniqueValueFloat>(ColumnRef))
2028         Выходит из ближайшего цикла или switch — break;
2030       Ветка ETableCellDataType::Double
2031         Вызывает AvailableGroupings.Add(MakeShared<FTreeNodeGroupingByUniqueValueDouble>(ColumnRef))
2032         Выходит из ближайшего цикла или switch — break;
2034       Ветка ETableCellDataType::CString
2035         Вызывает AvailableGroupings.Add(MakeShared<FTreeNodeGroupingByUniqueValueCString>(ColumnRef))
2036         Выходит из ближайшего цикла или switch — break;
2038       Ветка default
2039         Вызывает AvailableGroupings.Add(MakeShared<FTreeNodeGroupingByUniqueValue>(ColumnRef))
2045 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
2047   Объявляет — const FTableColumn& Column = ColumnRef.Get();
2048   Если (!Column.IsHierarchy())
2050     Выбор ветви — switch (Column.GetDataType())
2052       Ветка ETableCellDataType::Bool
2053       Ветка ETableCellDataType::Int64
2054       Ветка ETableCellDataType::Float
2055       Ветка ETableCellDataType::Double
2056         Выходит из ближайшего цикла или switch — break;
2058       Ветка ETableCellDataType::CString
2059         Вызывает AvailableGroupings.Add(MakeShared<FTreeNodeGroupingByPathBreakdown>(ColumnRef))
2060         Выходит из ближайшего цикла или switch — break;
2062       Ветка default
2063         Вызывает AvailableGroupings.Add(MakeShared<FTreeNodeGroupingByPathBreakdown>(ColumnRef))
```

<a id="sym-983592"></a>

## UE::Insights::STableTreeView::PreChangeGroupings

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2071 · function

```
void UE::Insights::STableTreeView::PreChangeGroupings()
```

AST · строки 2071–2079

```
2074 Перебор — for (const FName& ColumnId : GroupingHiddenColumns)
2076   Вызывает ShowColumn(ColumnId)
2078 Вызывает GroupingHiddenColumns.Reset()
```

<a id="sym-983593"></a>

## UE::Insights::STableTreeView::PostChangeGroupings

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2083 · function

```
void UE::Insights::STableTreeView::PostChangeGroupings()
```

AST · строки 2083–2177

```
2085 Объявляет — constexpr bool bAdjustHierarchyColumnWidth = false;
2086 Объявляет — constexpr bool bAdjustHierarchyColumnName = false;
2088 Объявляет — constexpr float HierarchyMinWidth = 60.0f;
2089 Объявляет — constexpr float HierarchyIndentation = 10.0f;
2090 Объявляет — constexpr float DefaultHierarchyColumnWidth = 90.0f;
2092 Объявляет — float HierarchyColumnWidth = DefaultHierarchyColumnWidth;
2093 Объявляет — FString GroupingStr;
2095 Объявляет — float GroupingDepth = 0;
2096 Перебор — for (TSharedPtr<FTreeNodeGrouping>& GroupingPtr : CurrentGroupings)
2098   Объявляет — const FName& ColumnId = GroupingPtr->GetColumnId();
2099   Если (ColumnId != NAME_None)
2101     Если (bAdjustHierarchyColumnWidth)
2104       Объявляет — const TIndirectArray<SHeaderRow::FColumn>& HeaderRowColumns = TreeViewHeaderRow->GetColumns();
2105       Перебор — for (const SHeaderRow::FColumn& CurrentColumn : HeaderRowColumns)
2107         Если (CurrentColumn.ColumnId == ColumnId)
2109           Объявляет — const float Width = HierarchyMinWidth + GroupingDepth + CurrentColumn.GetWidth();
2110           Если (Width > HierarchyColumnWidth)
2112             Записывает в HierarchyColumnWidth значение Width
2114           Выходит из ближайшего цикла или switch — break;
2120     Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
2121     Если (Column.IsVisible())
2123       Вызывает GroupingHiddenColumns.Add(ColumnId)
2124       Вызывает HideColumn(Column)
2128   Если (bAdjustHierarchyColumnName)
2131     Если (!GroupingStr.IsEmpty())
2133       Вызывает GroupingStr.Append(TEXT(" / "))
2135     Вызывает GroupingStr.Append(GroupingPtr->GetShortName().ToString())
2138   Обновляет GroupingDepth операцией += с HierarchyIndentation
2143 Если (TreeViewHeaderRow->GetColumns().Num() > 0)
2145   Если (bAdjustHierarchyColumnWidth)
2148     Объявляет — SHeaderRow::FColumn& HierarchyColumn = const_cast<SHeaderRow::FColumn&>(TreeViewHeaderRow->GetColumns()[0]);
2149     Вызывает HierarchyColumn.SetWidth(HierarchyColumnWidth)
2152   Если (bAdjustHierarchyColumnName)
2155     Объявляет — SHeaderRow::FColumn& HierarchyColumn = const_cast<SHeaderRow::FColumn&>(TreeViewHeaderRow->GetColumns()[0]);
2156     Объявляет — FTableColumn& HierarchyTableColumn = *Table->FindColumnChecked(HierarchyColumn.ColumnId);
2157     Если (!GroupingStr.IsEmpty())
2159       Объявляет — const FText HierarchyColumnName = FText::Format(LOCTEXT("HierarchyShortNameFmt", "Hierarchy ({0})"), FText::FromString(GroupingStr));
2160       Вызывает HierarchyTableColumn.SetShortName(HierarchyColumnName)
2162     Иначе
2164       Объявляет — const FText HierarchyColumnName(LOCTEXT("HierarchyShortName", "Hierarchy"));
2165       Вызывает HierarchyTableColumn.SetShortName(HierarchyColumnName)
2172 Вызывает TreeViewHeaderRow->RefreshColumns()
2174 Вызывает OnGroupingChanged()
2176 Вызывает RebuildGroupingCrumbs()
```

<a id="sym-983594"></a>

## UE::Insights::STableTreeView::RebuildGroupingCrumbs

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2181 · function

```
void UE::Insights::STableTreeView::RebuildGroupingCrumbs()
```

AST · строки 2181–2191

```
2183 Вызывает GroupingBreadcrumbTrail->ClearCrumbs()
2185 Перебор — for (const TSharedPtr<FTreeNodeGrouping>& Grouping : CurrentGroupings)
2187   Вызывает GroupingBreadcrumbTrail->PushCrumb(Grouping->GetShortName(), Grouping)
2190 Вызывает GroupingBreadcrumbTrail->ScrollToEnd()
```

<a id="sym-983595"></a>

## UE::Insights::STableTreeView::GetGroupingDepth

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2195 · function

```
int32 UE::Insights::STableTreeView::GetGroupingDepth(const TSharedPtr<FTreeNodeGrouping> & Grouping) const
```

AST · строки 2195–2205

```
2197 Цикл — for (int32 GroupingDepth = CurrentGroupings.Num() - 1; GroupingDepth >= 0; --GroupingDepth)
2199   Если (Grouping == CurrentGroupings[GroupingDepth])
2201     Возвращает GroupingDepth
2204 Возвращает -1
```

<a id="sym-983596"></a>

## UE::Insights::STableTreeView::OnGroupingCrumbClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2209 · function

```
void UE::Insights::STableTreeView::OnGroupingCrumbClicked(const TSharedPtr<FTreeNodeGrouping> & CrumbGrouping)
```

AST · строки 2209–2220

```
2211 Объявляет — const int32 CrumbGroupingDepth = GetGroupingDepth(CrumbGrouping);
2212 Если (CrumbGroupingDepth >= 0 && CrumbGroupingDepth < CurrentGroupings.Num() - 1)
2214   Вызывает PreChangeGroupings()
2216   Вызывает CurrentGroupings.RemoveAt(CrumbGroupingDepth + 1, CurrentGroupings.Num() - CrumbGroupingDepth - 1)
2218   Вызывает PostChangeGroupings()
```

<a id="sym-983597"></a>

## UE::Insights::STableTreeView::CreateGroupingMenuWidget

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2224 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeView::CreateGroupingMenuWidget(const FTreeNodeGrouping & Grouping) const
```

AST · строки 2224–2247

```
2226 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(3.0f, 0.0f, 8.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(Grouping.GetIcon() ? Grouping.GetIcon() : FBaseTreeNode::GetDefaultIcon(true)) .DesiredSizeOverride(FVector2D(12.0, 12.0)) .ColorAndOpacity(Grouping.GetColor()) ] + SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 12.0f, 0.0f)) .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Grouping.GetTitleName()) ]
```

<a id="sym-983598"></a>

## UE::Insights::STableTreeView::AddGroupingMenuEntries

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2251 · function

```
void UE::Insights::STableTreeView::AddGroupingMenuEntries(FMenuBuilder & MenuBuilder,EGroupingMenuType MenuType,const TSharedPtr<FTreeNodeGrouping> CrumbGrouping,TFunction<bool (const FTreeNodeGrouping &)> FilterFunc)
```

AST · строки 2251–2281

```
2253 Перебор — for (const TSharedPtr<FTreeNodeGrouping>& Grouping : AvailableGroupings)
2255   Если (!FilterFunc(*Grouping))
2257     Переходит к следующей итерации — continue;
2260   Объявляет — FUIAction Action;
2261   Если (MenuType == EGroupingMenuType::Change)
2263     Записывает в Action.ExecuteAction значение FExecuteAction::CreateSP(this, &STableTreeView::GroupingCrumbMenu_Change_Execute, CrumbGrouping, Grouping)
2264     Записывает в Action.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &STableTreeView::GroupingCrumbMenu_Change_CanExecute, CrumbGrouping, Grouping)
2266   Иначе
2268     Записывает в Action.ExecuteAction значение FExecuteAction::CreateSP(this, &STableTreeView::GroupingCrumbMenu_Add_Execute, Grouping, CrumbGrouping)
2269     Записывает в Action.CanExecuteAction значение FCanExecuteAction::CreateSP(this, &STableTreeView::GroupingCrumbMenu_Add_CanExecute, Grouping, CrumbGrouping)
2272   Вызывает MenuBuilder.AddMenuEntry ( Action, CreateGroupingMenuWidget(*Grouping), NAME_None, Grouping->GetDescription(), EUserInterfaceActionType::Button )
```

<a id="sym-983599"></a>

## UE::Insights::STableTreeView::BuildGroupingSubMenu

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2285 · function

```
void UE::Insights::STableTreeView::BuildGroupingSubMenu(FMenuBuilder & MenuBuilder,EGroupingMenuType MenuType,const TSharedPtr<FTreeNodeGrouping> CrumbGrouping)
```

AST · строки 2285–2353

```
2287 Объявляет — int32 NumUniqueValuesGroupings = 0;
2288 Объявляет — int32 NumPathBreakdownGroupings = 0;
2289 Перебор — for (const TSharedPtr<FTreeNodeGrouping>& Grouping : AvailableGroupings)
2291   Если (Grouping->Is<FTreeNodeGroupingByUniqueValue>())
2293     Операция — ++NumUniqueValuesGroupings
2295   Если (Grouping->Is<FTreeNodeGroupingByPathBreakdown>())
2297     Операция — ++NumPathBreakdownGroupings
2300 Объявляет — const bool bSubMenuForUniqueValuesGroupings = (NumUniqueValuesGroupings > 3);
2301 Объявляет — const bool bSubMenuForPathBreakdownGroupings = (NumPathBreakdownGroupings > 3);
2303 Вызывает MenuBuilder.BeginSection(MenuType == EGroupingMenuType::Change ? "ChangeGrouping" : "AddGrouping")
2305 Если (bSubMenuForUniqueValuesGroupings || bSubMenuForPathBreakdownGroupings)
2307   Объявляет — auto Filter = [bSubMenuForUniqueValuesGroupings, bSubMenuForPathBreakdownGroupings](const FTreeNodeGrouping& Grouping) { return (!(bSubMenuForUniqueValuesGroupings && Grouping.Is<FTreeNodeGroupingByUniqueValue>()) && !(bSubMenuForPathBreakdownGroupings && Grouping.Is<FTreeNodeGroupingByPathBreakdown>())); };
2312   Вызывает AddGroupingMenuEntries(MenuBuilder, MenuType, CrumbGrouping, Filter)
2314   Если (bSubMenuForUniqueValuesGroupings)
2316     Объявляет — TFunction<bool(const FTreeNodeGrouping&)> FilterByUniqueValue = [](const FTreeNodeGrouping& Grouping) { return Grouping.Is<FTreeNodeGroupingByUniqueValue>(); };
2320     Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("UniqueValuesGroupings", "Unique Values"), LOCTEXT("UniqueValuesGroupings_ToolTip", "Unique Values groupings"), FNewMenuDelegate::CreateSP(this, &STableTreeView::AddGroupingMenuEntries, MenuType, CrumbGrouping, FilterByUniqueValue), false, FSlateIcon() )
2330   Если (bSubMenuForPathBreakdownGroupings)
2332     Объявляет — TFunction<bool(const FTreeNodeGrouping&)> FilterByPathBreakdown = [](const FTreeNodeGrouping& Grouping) { return Grouping.Is<FTreeNodeGroupingByPathBreakdown>(); };
2336     Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("PathBreakdownGroupings", "Path Breakdown"), LOCTEXT("PathBreakdownGroupings_ToolTip", "Path Breakdown groupings"), FNewMenuDelegate::CreateSP(this, &STableTreeView::AddGroupingMenuEntries, MenuType, CrumbGrouping, FilterByPathBreakdown), false, FSlateIcon() )
2346 Иначе
2348   Объявляет — auto Filter = [](const FTreeNodeGrouping& Grouping) { return true; };
2349   Вызывает AddGroupingMenuEntries(MenuBuilder, MenuType, CrumbGrouping, Filter)
2352 Вызывает MenuBuilder.EndSection()
```

<a id="sym-983600"></a>

## UE::Insights::STableTreeView::BuildGroupingSubMenu::__anon6d96fe690602

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2308 · function

```
UE::Insights::STableTreeView::BuildGroupingSubMenu::__anon6d96fe690602(const FTreeNodeGrouping& Grouping)
```

Лямбда AST · строки 2308–2311

```
2307 Захват лямбды — [bSubMenuForUniqueValuesGroupings, bSubMenuForPathBreakdownGroupings]
2309 Возвращает (!(bSubMenuForUniqueValuesGroupings && Grouping.Is<FTreeNodeGroupingByUniqueValue>()) && !(bSubMenuForPathBreakdownGroupings && Grouping.Is<FTreeNodeGroupingByPathBreakdown>()))
```

<a id="sym-983601"></a>

## UE::Insights::STableTreeView::BuildGroupingSubMenu::__anon6d96fe690702

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2317 · function

```
UE::Insights::STableTreeView::BuildGroupingSubMenu::__anon6d96fe690702(const FTreeNodeGrouping& Grouping)
```

Лямбда AST · строки 2317–2319

```
2316 Захват лямбды — []
2318 Возвращает Grouping.Is<FTreeNodeGroupingByUniqueValue>()
```

<a id="sym-983602"></a>

## UE::Insights::STableTreeView::BuildGroupingSubMenu::__anon6d96fe690802

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2333 · function

```
UE::Insights::STableTreeView::BuildGroupingSubMenu::__anon6d96fe690802(const FTreeNodeGrouping& Grouping)
```

Лямбда AST · строки 2333–2335

```
2332 Захват лямбды — []
2334 Возвращает Grouping.Is<FTreeNodeGroupingByPathBreakdown>()
```

<a id="sym-983603"></a>

## UE::Insights::STableTreeView::BuildGroupingSubMenu::__anon6d96fe690902

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2348 · function

```
UE::Insights::STableTreeView::BuildGroupingSubMenu::__anon6d96fe690902(const FTreeNodeGrouping& Grouping)
```

Лямбда AST · строки 2348–2348

```
2348 Захват лямбды — []
2348 Возвращает true
```

<a id="sym-983604"></a>

## UE::Insights::STableTreeView::GetGroupingCrumbButtonContent

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2357 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeView::GetGroupingCrumbButtonContent(const TSharedPtr<FTreeNodeGrouping> & CrumbGrouping,const FTextBlockStyle * InTextStyle)
```

AST · строки 2357–2362

```
2359 Возвращает SNew(STextBlock) .Text(CrumbGrouping->GetShortName()) .ColorAndOpacity(CrumbGrouping->GetColor())
```

<a id="sym-983605"></a>

## UE::Insights::STableTreeView::GetGroupingCrumbMenuContent

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2366 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeView::GetGroupingCrumbMenuContent(const TSharedPtr<FTreeNodeGrouping> & CrumbGrouping)
```

AST · строки 2366–2487

```
2368 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
2369 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
2371 Объявляет — const int32 CrumbGroupingDepth = GetGroupingDepth(CrumbGrouping);
2373 Вызывает MenuBuilder.BeginSection("InsertOrAdd")
2375 Объявляет — const FText AddGroupingText = (CrumbGroupingDepth == CurrentGroupings.Num() - 1) ? // after last one LOCTEXT("GroupingMenu_Add_SubMenu", "Add Grouping...") : LOCTEXT("GroupingMenu_Insert_SubMenu", "Insert Grouping...");
2378 Вызывает MenuBuilder.AddSubMenu ( AddGroupingText, LOCTEXT("GroupingMenu_AddOrInsert_SubMenu_Desc", "Adds or inserts a new grouping."), FNewMenuDelegate::CreateSP(this, &STableTreeView::BuildGroupingSubMenu, EGroupingMenuType::Add, CrumbGrouping), false, FSlateIcon() )
2387 Вызывает MenuBuilder.EndSection()
2389 Объявляет — auto CanExecute = []() { return true; };
2394 Если (CrumbGroupingDepth >= 0)
2396   Вызывает MenuBuilder.BeginSection("CrumbGrouping", CrumbGrouping->GetTitleName())
2398   Вызывает MenuBuilder.AddSubMenu ( LOCTEXT("GroupingMenu_Change_SubMenu", "Change To..."), LOCTEXT("GroupingMenu_Change_SubMenu_Desc", "Changes the selected grouping."), FNewMenuDelegate::CreateSP(this, &STableTreeView::BuildGroupingSubMenu, EGroupingMenuType::Change, CrumbGrouping), false, FSlateIcon() )
2407   Если (CrumbGroupingDepth > 0)
2409     Объявляет — FUIAction Action_MoveLeft ( FExecuteAction::CreateSP(this, &STableTreeView::GroupingCrumbMenu_MoveLeft_Execute, CrumbGrouping), FCanExecuteAction::CreateLambda(CanExecute) );
2414     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("GroupingMenu_MoveLeft", "Move Left"), LOCTEXT("GroupingMenu_MoveLeft_Desc", "Moves the selected grouping to the left."), FSlateIcon(), Action_MoveLeft, NAME_None, EUserInterfaceActionType::Button )
2425   Если (CrumbGroupingDepth < CurrentGroupings.Num() - 1)
2427     Объявляет — FUIAction Action_MoveRight ( FExecuteAction::CreateSP(this, &STableTreeView::GroupingCrumbMenu_MoveRight_Execute, CrumbGrouping), FCanExecuteAction::CreateLambda(CanExecute) );
2432     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("GroupingMenu_MoveRight", "Move Right"), LOCTEXT("GroupingMenu_MoveRight_Desc", "Moves the selected grouping to the right."), FSlateIcon(), Action_MoveRight, NAME_None, EUserInterfaceActionType::Button )
2443   Если (CurrentGroupings.Num() > 1)
2445     Объявляет — FUIAction Action_Remove ( FExecuteAction::CreateSP(this, &STableTreeView::GroupingCrumbMenu_Remove_Execute, CrumbGrouping), FCanExecuteAction::CreateLambda(CanExecute) );
2450     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("GroupingMenu_Remove", "Remove"), LOCTEXT("GroupingMenu_Remove_Desc", "Removes the selected grouping."), FSlateIcon(), Action_Remove, NAME_None, EUserInterfaceActionType::Button )
2461   Вызывает MenuBuilder.EndSection()
2464 Если (CurrentGroupings.Num() > 1 || CurrentGroupings[0] != AvailableGroupings[0])
2466   Вызывает MenuBuilder.BeginSection("ResetGroupings")
2468   Объявляет — FUIAction Action_Reset ( FExecuteAction::CreateSP(this, &STableTreeView::GroupingCrumbMenu_Reset_Execute), FCanExecuteAction::CreateLambda(CanExecute) );
2473   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("GroupingMenu_Reset", "Reset"), LOCTEXT("GroupingMenu_Reset_Desc", "Resets groupings to default."), FSlateIcon(), Action_Reset, NAME_None, EUserInterfaceActionType::Button )
2483   Вызывает MenuBuilder.EndSection()
2486 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-983606"></a>

## UE::Insights::STableTreeView::GetGroupingCrumbMenuContent::__anon6d96fe690a02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2390 · function

```
UE::Insights::STableTreeView::GetGroupingCrumbMenuContent::__anon6d96fe690a02()
```

Лямбда AST · строки 2390–2392

```
2389 Захват лямбды — []
2391 Возвращает true
```

<a id="sym-983607"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Reset_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2491 · function

```
void UE::Insights::STableTreeView::GroupingCrumbMenu_Reset_Execute()
```

AST · строки 2491–2499

```
2493 Вызывает PreChangeGroupings()
2495 Вызывает CurrentGroupings.Reset()
2496 Вызывает CurrentGroupings.Add(AvailableGroupings[0])
2498 Вызывает PostChangeGroupings()
```

<a id="sym-983608"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Remove_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2503 · function

```
void UE::Insights::STableTreeView::GroupingCrumbMenu_Remove_Execute(const TSharedPtr<FTreeNodeGrouping> Grouping)
```

AST · строки 2503–2514

```
2505 Объявляет — const int32 GroupingDepth = GetGroupingDepth(Grouping);
2506 Если (GroupingDepth >= 0)
2508   Вызывает PreChangeGroupings()
2510   Вызывает CurrentGroupings.RemoveAt(GroupingDepth)
2512   Вызывает PostChangeGroupings()
```

<a id="sym-983609"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_MoveLeft_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2518 · function

```
void UE::Insights::STableTreeView::GroupingCrumbMenu_MoveLeft_Execute(const TSharedPtr<FTreeNodeGrouping> Grouping)
```

AST · строки 2518–2530

```
2520 Объявляет — const int32 GroupingDepth = GetGroupingDepth(Grouping);
2521 Если (GroupingDepth > 0)
2523   Вызывает PreChangeGroupings()
2525   Записывает в CurrentGroupings[GroupingDepth] значение CurrentGroupings[GroupingDepth - 1]
2526   Записывает в CurrentGroupings[GroupingDepth - 1] значение Grouping
2528   Вызывает PostChangeGroupings()
```

<a id="sym-983610"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_MoveRight_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2534 · function

```
void UE::Insights::STableTreeView::GroupingCrumbMenu_MoveRight_Execute(const TSharedPtr<FTreeNodeGrouping> Grouping)
```

AST · строки 2534–2546

```
2536 Объявляет — const int32 GroupingDepth = GetGroupingDepth(Grouping);
2537 Если (GroupingDepth < CurrentGroupings.Num() - 1)
2539   Вызывает PreChangeGroupings()
2541   Записывает в CurrentGroupings[GroupingDepth] значение CurrentGroupings[GroupingDepth + 1]
2542   Записывает в CurrentGroupings[GroupingDepth + 1] значение Grouping
2544   Вызывает PostChangeGroupings()
```

<a id="sym-983611"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Change_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2550 · function

```
void UE::Insights::STableTreeView::GroupingCrumbMenu_Change_Execute(const TSharedPtr<FTreeNodeGrouping> OldGrouping,const TSharedPtr<FTreeNodeGrouping> NewGrouping)
```

AST · строки 2550–2579

```
2552 Объявляет — const int32 OldGroupingDepth = GetGroupingDepth(OldGrouping);
2553 Если (OldGroupingDepth >= 0)
2555   Вызывает PreChangeGroupings()
2557   Объявляет — const int32 NewGroupingDepth = GetGroupingDepth(NewGrouping);
2559   Если (NewGroupingDepth >= 0 && NewGroupingDepth != OldGroupingDepth)
2561     Вызывает CurrentGroupings.RemoveAt(NewGroupingDepth)
2563     Если (NewGroupingDepth < OldGroupingDepth)
2565       Записывает в CurrentGroupings[OldGroupingDepth - 1] значение NewGrouping
2567     Иначе
2569       Записывает в CurrentGroupings[OldGroupingDepth] значение NewGrouping
2572   Иначе
2574     Записывает в CurrentGroupings[OldGroupingDepth] значение NewGrouping
2577   Вызывает PostChangeGroupings()
```

<a id="sym-983612"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Change_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2583 · function

```
bool UE::Insights::STableTreeView::GroupingCrumbMenu_Change_CanExecute(const TSharedPtr<FTreeNodeGrouping> OldGrouping,const TSharedPtr<FTreeNodeGrouping> NewGrouping) const
```

Результат определяет оператор != для левого операнда NewGrouping и правого операнда OldGrouping.

AST · строки 2583–2586

```
2585 Возвращает NewGrouping != OldGrouping
```

<a id="sym-983613"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Add_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2590 · function

```
void UE::Insights::STableTreeView::GroupingCrumbMenu_Add_Execute(const TSharedPtr<FTreeNodeGrouping> NewGrouping,const TSharedPtr<FTreeNodeGrouping> AfterGrouping)
```

AST · строки 2590–2626

```
2592 Вызывает PreChangeGroupings()
2594 Если (AfterGrouping.IsValid())
2596   Объявляет — const int32 AfterGroupingDepth = GetGroupingDepth(AfterGrouping);
2597   Вызывает ensure(AfterGroupingDepth >= 0)
2599   Объявляет — const int32 GroupingDepth = GetGroupingDepth(NewGrouping);
2601   Если (GroupingDepth >= 0)
2603     Вызывает CurrentGroupings.RemoveAt(GroupingDepth)
2605     Если (GroupingDepth <= AfterGroupingDepth)
2607       Вызывает CurrentGroupings.Insert(NewGrouping, AfterGroupingDepth)
2609     Иначе
2611       Вызывает CurrentGroupings.Insert(NewGrouping, AfterGroupingDepth + 1)
2614   Иначе
2616     Вызывает CurrentGroupings.Insert(NewGrouping, AfterGroupingDepth + 1)
2619 Иначе
2621   Вызывает CurrentGroupings.Remove(NewGrouping)
2622   Вызывает CurrentGroupings.Add(NewGrouping)
2625 Вызывает PostChangeGroupings()
```

<a id="sym-983614"></a>

## UE::Insights::STableTreeView::GroupingCrumbMenu_Add_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2630 · function

```
bool UE::Insights::STableTreeView::GroupingCrumbMenu_Add_CanExecute(const TSharedPtr<FTreeNodeGrouping> NewGrouping,const TSharedPtr<FTreeNodeGrouping> AfterGrouping) const
```

AST · строки 2630–2645

```
2632 Если (AfterGrouping.IsValid())
2634   Объявляет — const int32 AfterGroupingDepth = GetGroupingDepth(AfterGrouping);
2635   Вызывает ensure(AfterGroupingDepth >= 0)
2637   Объявляет — const int32 GroupingDepth = GetGroupingDepth(NewGrouping);
2639   Возвращает GroupingDepth < AfterGroupingDepth || GroupingDepth > AfterGroupingDepth + 1
2641 Иначе
2643   Возвращает NewGrouping != CurrentGroupings.Last()
```

<a id="sym-983615"></a>

## UE::Insights::STableTreeView::UpdateCStringSameValueAggregationSingleNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2651 · function

```
void UE::Insights::STableTreeView::UpdateCStringSameValueAggregationSingleNode(const FTableColumn & InColumn,FTableTreeNode & InOutGroupNode)
```

AST · строки 2651–2695

```
2653 Вызывает check(InOutGroupNode.IsGroup())
2655 Объявляет — const TCHAR* AggregatedValue = nullptr;
2658 Если (InOutGroupNode.GetChildrenCount() > 0)
2660   Объявляет — FBaseTreeNodePtr NodePtr = InOutGroupNode.GetChildren()[0];
2661   Объявляет — const TOptional<FTableCellValue> NodeValue = InColumn.GetValue(*NodePtr);
2662   Если (NodeValue.IsSet() && NodeValue.GetValue().DataType == ETableCellDataType::CString)
2665     Записывает в AggregatedValue значение NodeValue.GetValue().CString
2669 Если (AggregatedValue != nullptr)
2672   Перебор — for (FBaseTreeNodePtr NodePtr : InOutGroupNode.GetChildren())
2674     Объявляет — const TOptional<FTableCellValue> NodeValue = InColumn.GetValue(*NodePtr);
2675     Если (NodeValue.IsSet() && NodeValue.GetValue().DataType == ETableCellDataType::CString && AggregatedValue == NodeValue.GetValue().CString)
2679       Переходит к следующей итерации — continue;
2682     Записывает в AggregatedValue значение nullptr
2683     Выходит из ближайшего цикла или switch — break;
2687 Если (AggregatedValue != nullptr)
2689   Вызывает InOutGroupNode.SetAggregatedValue(InColumn.GetId(), FTableCellValue(AggregatedValue))
2691 Иначе
2693   Вызывает InOutGroupNode.ResetAggregatedValue(InColumn.GetId())
```

<a id="sym-983616"></a>

## UE::Insights::STableTreeView::UpdateCStringSameValueAggregationRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2699 · function

```
void UE::Insights::STableTreeView::UpdateCStringSameValueAggregationRec(const FTableColumn & InColumn,FTableTreeNode & InOutGroupNode)
```

AST · строки 2699–2714

```
2701 Вызывает check(InOutGroupNode.IsGroup())
2704 Перебор — for (FBaseTreeNodePtr NodePtr : InOutGroupNode.GetChildren())
2706   Если (NodePtr->IsGroup())
2708     Объявляет — FTableTreeNode& TableNode = *(FTableTreeNode*)NodePtr.Get();
2709     Вызывает STableTreeView::UpdateCStringSameValueAggregationRec(InColumn, TableNode)
2713 Вызывает STableTreeView::UpdateCStringSameValueAggregationSingleNode(InColumn, InOutGroupNode)
```

<a id="sym-983617"></a>

## UE::Insights::STableTreeView::UpdateAggregation

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2719 · function

```
void UE::Insights::STableTreeView::UpdateAggregation(const FTableColumn & InColumn,FTableTreeNode & InOutGroupNode,const T InitialAggregatedValue,TFunctionRef<T (T,const FTableCellValue &)> ValueGetterFunc)
```

AST · строки 2719–2745

```
2721 Объявляет — T AggregatedValue = InitialAggregatedValue;
2723 Перебор — for (FBaseTreeNodePtr NodePtr : InOutGroupNode.GetChildren())
2725   Если (NodePtr->IsGroup())
2727     Объявляет — FTableTreeNode& TableNode = *(FTableTreeNode*)NodePtr.Get();
2728     Если (bIsRercursive)
2730       Вызывает TableNode.ResetAggregatedValue(InColumn.GetId())
2731       Вызывает STableTreeView::UpdateAggregation<T, bSetInitialValue, true>(InColumn, TableNode, InitialAggregatedValue, ValueGetterFunc)
2734   Объявляет — const TOptional<FTableCellValue> NodeValue = InColumn.GetValue(*NodePtr);
2735   Если (NodeValue.IsSet())
2737     Записывает в AggregatedValue значение ValueGetterFunc(AggregatedValue, NodeValue.GetValue())
2741 Если (bSetInitialValue || AggregatedValue != InitialAggregatedValue)
2743   Вызывает InOutGroupNode.SetAggregatedValue(InColumn.GetId(), FTableCellValue(AggregatedValue))
```

<a id="sym-983618"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValues

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2750 · function

```
void UE::Insights::STableTreeView::UpdateAggregatedValues(TSharedPtr<FTable> InTable,FTableTreeNode & InOutGroupNode)
```

AST · строки 2750–2841

```
2752 Объявляет — FStopwatch Stopwatch;
2753 Вызывает Stopwatch.Start()
2755 Вызывает check(InOutGroupNode.IsGroup())
2757 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : InTable->GetColumns())
2759   Объявляет — FTableColumn& Column = ColumnRef.Get();
2760   Выбор ветви — switch (Column.GetAggregation())
2762     Ветка ETableColumnAggregation::Sum
2763       Если (Column.GetDataType() == ETableCellDataType::Float || Column.GetDataType() == ETableCellDataType::Double)
2765         Вызывает STableTreeView::UpdateAggregation<double, true, bIsRecursive>(Column, InOutGroupNode, 0.0, [](double InValue, const FTableCellValue& InTableCellValue) { return InValue + InTableCellValue.AsDouble(); })
2771       Иначе
2773         Вызывает STableTreeView::UpdateAggregation<int64, true, bIsRecursive>(Column, InOutGroupNode, (int64)0, [](int64 InValue, const FTableCellValue& InTableCellValue) { return InValue + InTableCellValue.AsInt64(); })
2779       Выходит из ближайшего цикла или switch — break;
2781     Ветка ETableColumnAggregation::Min
2782       Если (Column.GetDataType() == ETableCellDataType::Float || Column.GetDataType() == ETableCellDataType::Double)
2784         Вызывает STableTreeView::UpdateAggregation<double, false, bIsRecursive>(Column, InOutGroupNode, std::numeric_limits<double>::max(), [](double InValue, const FTableCellValue& InTableCellValue) { return FMath::Min(InValue, InTableCellValue.AsDouble()); })
2790       Иначе
2792         Вызывает STableTreeView::UpdateAggregation<int64, false, bIsRecursive>(Column, InOutGroupNode, std::numeric_limits<int64>::max(), [](int64 InValue, const FTableCellValue& InTableCellValue) { return FMath::Min(InValue, InTableCellValue.AsInt64()); })
2798       Выходит из ближайшего цикла или switch — break;
2800     Ветка ETableColumnAggregation::Max
2801       Если (Column.GetDataType() == ETableCellDataType::Float || Column.GetDataType() == ETableCellDataType::Double)
2803         Вызывает STableTreeView::UpdateAggregation<double, false, bIsRecursive>(Column, InOutGroupNode, std::numeric_limits<double>::lowest(), [](double InValue, const FTableCellValue& InTableCellValue) { return FMath::Max(InValue, InTableCellValue.AsDouble()); })
2809       Иначе
2811         Вызывает STableTreeView::UpdateAggregation<int64, false, bIsRecursive>(Column, InOutGroupNode, std::numeric_limits<int64>::min(), [](int64 InValue, const FTableCellValue& InTableCellValue) { return FMath::Max(InValue, InTableCellValue.AsInt64()); })
2817       Выходит из ближайшего цикла или switch — break;
2819     Ветка ETableColumnAggregation::SameValue
2820       Если (Column.GetDataType() == ETableCellDataType::CString)
2822         Если (bIsRecursive)
2824           Вызывает STableTreeView::UpdateCStringSameValueAggregationRec(Column, InOutGroupNode)
2826         Иначе
2828           Вызывает STableTreeView::UpdateCStringSameValueAggregationSingleNode(Column, InOutGroupNode)
2831       Выходит из ближайшего цикла или switch — break;
2835 Вызывает Stopwatch.Stop()
2836 Объявляет — const double AggregationTime = Stopwatch.GetAccumulatedTime();
2837 Если (AggregationTime > 0.1)
2839   Вызывает UE_LOGF(LogInsights, Log, "[Tree - %ls] Aggregation completed in %.3fs.", *InTable->GetDisplayName().ToString(), AggregationTime)
```

<a id="sym-983619"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690b02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2767 · function

```
UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690b02(double InValue, const FTableCellValue& InTableCellValue)
```

Лямбда AST · строки 2767–2769

```
2766 Захват лямбды — []
2768 Возвращает InValue + InTableCellValue.AsDouble()
```

<a id="sym-983620"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690c02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2775 · function

```
UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690c02(int64 InValue, const FTableCellValue& InTableCellValue)
```

Лямбда AST · строки 2775–2777

```
2774 Захват лямбды — []
2776 Возвращает InValue + InTableCellValue.AsInt64()
```

<a id="sym-983621"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690d02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2786 · function

```
UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690d02(double InValue, const FTableCellValue& InTableCellValue)
```

Лямбда AST · строки 2786–2788

```
2785 Захват лямбды — []
2787 Возвращает FMath::Min(InValue, InTableCellValue.AsDouble())
```

<a id="sym-983622"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690e02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2794 · function

```
UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690e02(int64 InValue, const FTableCellValue& InTableCellValue)
```

Лямбда AST · строки 2794–2796

```
2793 Захват лямбды — []
2795 Возвращает FMath::Min(InValue, InTableCellValue.AsInt64())
```

<a id="sym-983623"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690f02

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2805 · function

```
UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe690f02(double InValue, const FTableCellValue& InTableCellValue)
```

Лямбда AST · строки 2805–2807

```
2804 Захват лямбды — []
2806 Возвращает FMath::Max(InValue, InTableCellValue.AsDouble())
```

<a id="sym-983624"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe691002

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2813 · function

```
UE::Insights::STableTreeView::UpdateAggregatedValues::__anon6d96fe691002(int64 InValue, const FTableCellValue& InTableCellValue)
```

Лямбда AST · строки 2813–2815

```
2812 Захват лямбды — []
2814 Возвращает FMath::Max(InValue, InTableCellValue.AsInt64())
```

<a id="sym-983625"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValuesSingleNode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2845 · function

```
void UE::Insights::STableTreeView::UpdateAggregatedValuesSingleNode(FTableTreeNode & InOutGroupNode)
```

AST · строки 2845–2848

```
2847 Вызывает STableTreeView::UpdateAggregatedValues<false>(Table, InOutGroupNode)
```

<a id="sym-983626"></a>

## UE::Insights::STableTreeView::UpdateAggregatedValuesRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2852 · function

```
void UE::Insights::STableTreeView::UpdateAggregatedValuesRec(FTableTreeNode & InOutGroupNode)
```

AST · строки 2852–2860

```
2854 Если (AsyncOperationProgress.ShouldCancelAsyncOp())
2856   Завершает вызов без значения
2859 Вызывает STableTreeView::UpdateAggregatedValues<true>(Table, InOutGroupNode)
```

<a id="sym-983627"></a>

## UE::Insights::STableTreeView::GetDefaultColumnSortMode

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2866 · function

```
const EColumnSortMode::Type UE::Insights::STableTreeView::GetDefaultColumnSortMode()
```

AST · строки 2866–2869

```
2868 Возвращает EColumnSortMode::Descending
```

<a id="sym-983628"></a>

## UE::Insights::STableTreeView::GetDefaultColumnBeingSorted

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2873 · function

```
const FName UE::Insights::STableTreeView::GetDefaultColumnBeingSorted()
```

AST · строки 2873–2876

```
2875 Возвращает NAME_None
```

<a id="sym-983629"></a>

## UE::Insights::STableTreeView::CreateSortings

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2880 · function

```
void UE::Insights::STableTreeView::CreateSortings()
```

AST · строки 2880–2899

```
2882 Вызывает AvailableSorters.Reset()
2883 Записывает в CurrentSorter значение nullptr
2885 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
2887   Объявляет — const FTableColumn& Column = ColumnRef.Get();
2888   Если (Column.CanBeSorted())
2890     Объявляет — TSharedPtr<ITableCellValueSorter> SorterPtr = Column.GetValueSorter();
2891     Если (ensure(SorterPtr.IsValid()))
2893       Вызывает AvailableSorters.Add(SorterPtr)
2898 Вызывает UpdateCurrentSortingByColumn()
```

<a id="sym-983630"></a>

## UE::Insights::STableTreeView::UpdateCurrentSortingByColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2903 · function

```
void UE::Insights::STableTreeView::UpdateCurrentSortingByColumn()
```

AST · строки 2903–2907

```
2905 Объявляет — TSharedPtr<FTableColumn> ColumnPtr = Table->FindColumn(ColumnBeingSorted);
2906 Записывает в CurrentSorter значение ColumnPtr.IsValid() ? ColumnPtr->GetValueSorter() : nullptr
```

<a id="sym-983631"></a>

## UE::Insights::STableTreeView::OnSortingChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2911 · function

```
void UE::Insights::STableTreeView::OnSortingChanged()
```

AST · строки 2911–2930

```
2913 Если (!bRunInAsyncMode)
2915   Вызывает ApplySorting()
2916   Вызывает ApplyHierarchyFiltering()
2918 Иначе
2920   Вызывает AddPendingAsyncOperation(EAsyncOperationType::Sorting)
2921   Если (!bIsUpdateRunning)
2923     Вызывает ScheduleSortingAsyncOperation()
2925   Иначе
2927     Вызывает CancelCurrentAsyncOp()
```

<a id="sym-983632"></a>

## UE::Insights::STableTreeView::ScheduleSortingAsyncOperationIfNeeded

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2934 · function

```
bool UE::Insights::STableTreeView::ScheduleSortingAsyncOperationIfNeeded()
```

AST · строки 2934–2960

```
2936 Объявляет — bool bIsSortingNeeded = HasPendingAsyncOperation(EAsyncOperationType::Sorting) || HasInProgressAsyncOperation(EAsyncOperationType::Sorting);
2940 Если (!bIsSortingNeeded && CurrentSorter.Get() != CurrentAsyncOpSorter)
2943   Записывает в bIsSortingNeeded значение true
2946 Если (!bIsSortingNeeded && CurrentSorter.IsValid() && ColumnSortMode != CurrentAsyncOpColumnSortMode)
2950   Записывает в bIsSortingNeeded значение true
2953 Если (bIsSortingNeeded)
2955   Вызывает ScheduleSortingAsyncOperation()
2956   Возвращает true
2959 Возвращает false
```

<a id="sym-983633"></a>

## UE::Insights::STableTreeView::ScheduleSortingAsyncOperation

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2964 · function

```
void UE::Insights::STableTreeView::ScheduleSortingAsyncOperation()
```

AST · строки 2964–2972

```
2966 Вызывает OnPreAsyncUpdate()
2968 Вызывает ClearPendingAsyncOperation(EAsyncOperationType::Sorting)
2970 Объявляет — FGraphEventRef CompletedEvent = StartSortingTask();
2971 Записывает в InProgressAsyncOperationEvent значение StartHierarchyFilteringTask(CompletedEvent)
```

<a id="sym-983634"></a>

## UE::Insights::STableTreeView::StartSortingTask

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 2976 · function

```
FGraphEventRef UE::Insights::STableTreeView::StartSortingTask(FGraphEventRef Prerequisite)
```

AST · строки 2976–2999

```
2978 Если (!CurrentSorter.IsValid())
2980   Возвращает Prerequisite
2983 Вызывает AddInProgressAsyncOperation(EAsyncOperationType::Sorting)
2985 Записывает в CurrentAsyncOpSorter значение CurrentSorter.Get()
2986 Записывает в CurrentAsyncOpColumnSortMode значение ColumnSortMode
2988 Объявляет — FGraphEventArray Prerequisites;
2989 Если (Prerequisite.IsValid())
2991   Вызывает Prerequisites.Add(Prerequisite)
2993 Иначе
2995   Вызывает Prerequisites.Add(DispatchEvent)
2998 Возвращает TGraphTask<FTableTreeViewSortingAsyncTask>::CreateTask(&Prerequisites).ConstructAndDispatchWhenReady(this, CurrentAsyncOpSorter, CurrentAsyncOpColumnSortMode)
```

<a id="sym-983635"></a>

## UE::Insights::STableTreeView::ApplySorting

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3003 · function

```
void UE::Insights::STableTreeView::ApplySorting()
```

AST · строки 3003–3009

```
3005 Если (CurrentSorter.IsValid())
3007   Вызывает SortTreeNodes(CurrentSorter.Get(), ColumnSortMode)
```

<a id="sym-983636"></a>

## UE::Insights::STableTreeView::SortTreeNodes

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3014 · function

```
void UE::Insights::STableTreeView::SortTreeNodes(ITableCellValueSorter * InSorter,EColumnSortMode::Type InColumnSortMode)
```

AST с фрагментами · строки 3014–3041

```
3016 Объявляет — FStopwatch Stopwatch;
3017 Вызывает Stopwatch.Start()
3018 Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
3019   Фрагмент с неоднозначным синтаксисом — try
3022 Вызывает InSorter->SetAsyncOperationProgress(&AsyncOperationProgress)
3023 Вызывает SortTreeNodesRec(*Root, *InSorter, InColumnSortMode)
3025 Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
3026   Вложенное определение — catch (const char* Exception)
3035 Вызывает Stopwatch.Stop()
3036 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
3037 Если (TotalTime > 0.1)
3039   Вызывает UE_LOGF(LogInsights, Log, "[Tree - %ls] Sorting completed in %.3fs.", *Table->GetDisplayName().ToString(), TotalTime)
```

<a id="sym-983637"></a>

## UE::Insights::STableTreeView::SortTreeNodesRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3045 · function

```
void UE::Insights::STableTreeView::SortTreeNodesRec(FTableTreeNode & GroupNode,const ITableCellValueSorter & Sorter,EColumnSortMode::Type InColumnSortMode)
```

AST · строки 3045–3061

```
3047 Объявляет — const ESortMode SortMode = (InColumnSortMode == EColumnSortMode::Type::Descending) ? ESortMode::Descending : ESortMode::Ascending;
3048 Вызывает GroupNode.SortChildren(Sorter, SortMode)
3050 Перебор — for (FBaseTreeNodePtr ChildPtr : GroupNode.GetChildren())
3052   Если (AsyncOperationProgress.ShouldCancelAsyncOp())
3054     Выходит из ближайшего цикла или switch — break;
3056   Если (ChildPtr->IsGroup())
3058     Вызывает SortTreeNodesRec(*StaticCastSharedPtr<FTableTreeNode>(ChildPtr), Sorter, InColumnSortMode)
```

<a id="sym-983638"></a>

## UE::Insights::STableTreeView::GetSortModeForColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3065 · function

```
EColumnSortMode::Type UE::Insights::STableTreeView::GetSortModeForColumn(const FName ColumnId) const
```

AST · строки 3065–3073

```
3067 Если (ColumnBeingSorted != ColumnId)
3069   Возвращает EColumnSortMode::None
3072 Возвращает ColumnSortMode
```

<a id="sym-983639"></a>

## UE::Insights::STableTreeView::SetSortModeForColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3077 · function

```
void UE::Insights::STableTreeView::SetSortModeForColumn(const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 3077–3084

```
3079 Записывает в ColumnBeingSorted значение ColumnId
3080 Записывает в ColumnSortMode значение SortMode
3081 Вызывает UpdateCurrentSortingByColumn()
3083 Вызывает OnSortingChanged()
```

<a id="sym-983640"></a>

## UE::Insights::STableTreeView::OnSortModeChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3088 · function

```
void UE::Insights::STableTreeView::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type SortMode)
```

AST · строки 3088–3092

```
3090 Вызывает SetSortModeForColumn(ColumnId, SortMode)
3091 Вызывает TreeView_Refresh()
```

<a id="sym-983641"></a>

## UE::Insights::STableTreeView::HeaderMenu_SortMode_IsChecked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3098 · function

```
bool UE::Insights::STableTreeView::HeaderMenu_SortMode_IsChecked(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 3098–3101

```
3100 Возвращает ColumnBeingSorted == ColumnId && ColumnSortMode == InSortMode
```

<a id="sym-983642"></a>

## UE::Insights::STableTreeView::HeaderMenu_SortMode_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3105 · function

```
bool UE::Insights::STableTreeView::HeaderMenu_SortMode_CanExecute(const FName ColumnId,const EColumnSortMode::Type InSortMode) const
```

AST · строки 3105–3109

```
3107 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
3108 Возвращает Column.CanBeSorted()
```

<a id="sym-983643"></a>

## UE::Insights::STableTreeView::HeaderMenu_SortMode_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3113 · function

```
void UE::Insights::STableTreeView::HeaderMenu_SortMode_Execute(const FName ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 3113–3117

```
3115 Вызывает SetSortModeForColumn(ColumnId, InSortMode)
3116 Вызывает TreeView_Refresh()
```

<a id="sym-983644"></a>

## UE::Insights::STableTreeView::ContextMenu_SortMode_IsChecked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3123 · function

```
bool UE::Insights::STableTreeView::ContextMenu_SortMode_IsChecked(const EColumnSortMode::Type InSortMode)
```

Результат определяет оператор == для левого операнда ColumnSortMode и правого операнда InSortMode.

AST · строки 3123–3126

```
3125 Возвращает ColumnSortMode == InSortMode
```

<a id="sym-983645"></a>

## UE::Insights::STableTreeView::ContextMenu_SortMode_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3130 · function

```
bool UE::Insights::STableTreeView::ContextMenu_SortMode_CanExecute(const EColumnSortMode::Type InSortMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3130–3133

```
3132 Возвращает true
```

<a id="sym-983646"></a>

## UE::Insights::STableTreeView::ContextMenu_SortMode_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3137 · function

```
void UE::Insights::STableTreeView::ContextMenu_SortMode_Execute(const EColumnSortMode::Type InSortMode)
```

AST · строки 3137–3141

```
3139 Вызывает SetSortModeForColumn(ColumnBeingSorted, InSortMode)
3140 Вызывает TreeView_Refresh()
```

<a id="sym-983647"></a>

## UE::Insights::STableTreeView::ContextMenu_SortByColumn_IsChecked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3147 · function

```
bool UE::Insights::STableTreeView::ContextMenu_SortByColumn_IsChecked(const FName ColumnId)
```

Результат определяет оператор == для левого операнда ColumnId и правого операнда ColumnBeingSorted.

AST · строки 3147–3150

```
3149 Возвращает ColumnId == ColumnBeingSorted
```

<a id="sym-983648"></a>

## UE::Insights::STableTreeView::ContextMenu_SortByColumn_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3154 · function

```
bool UE::Insights::STableTreeView::ContextMenu_SortByColumn_CanExecute(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3154–3157

```
3156 Возвращает true
```

<a id="sym-983649"></a>

## UE::Insights::STableTreeView::ContextMenu_SortByColumn_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3161 · function

```
void UE::Insights::STableTreeView::ContextMenu_SortByColumn_Execute(const FName ColumnId)
```

AST · строки 3161–3165

```
3163 Вызывает SetSortModeForColumn(ColumnId, EColumnSortMode::Descending)
3164 Вызывает TreeView_Refresh()
```

<a id="sym-983650"></a>

## UE::Insights::STableTreeView::CanShowColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3171 · function

```
bool UE::Insights::STableTreeView::CanShowColumn(const FName ColumnId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3171–3174

```
3173 Возвращает true
```

<a id="sym-983651"></a>

## UE::Insights::STableTreeView::ShowColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3178 · function

```
void UE::Insights::STableTreeView::ShowColumn(const FName ColumnId)
```

AST · строки 3178–3182

```
3180 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
3181 Вызывает ShowColumn(Column)
```

<a id="sym-983652"></a>

## UE::Insights::STableTreeView::ShowColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3186 · function

```
void UE::Insights::STableTreeView::ShowColumn(FTableColumn & Column)
```

AST · строки 3186–3241

```
3188 Если (!Column.IsVisible())
3190   Вызывает Column.Show()
3192   Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
3193   Операция — ColumnArgs .ColumnId(Column.GetId()) .DefaultLabel(Column.GetShortName()) .ToolTip(STableTreeViewTooltip::GetColumnTooltip(Column)) .HAlignHeader(Column.GetHorizontalAlignment()) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) .InitialSortMode(Column.GetInitialSortMode()) .SortMode(this, &STableTreeView::GetSortModeForColumn, Column.GetId()) .FillWidth(Column.GetInitialWidth()) //.FixedWidth(Column.IsFixedWidth() ? Column.GetInitialWidth() : TOptional<float>()) .HeaderContent() [ SNew(SBox) .HeightOverride(24.0f) .Padding(FMargin(0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &STableTreeView::GetColumnHeaderText, Column.GetId()) ] ] .MenuContent() [ TreeViewHeaderRow_GenerateColumnMenu(Column) ]
3221   Если (Column.CanBeSorted())
3223     Вызывает ColumnArgs.OnSort(this, &STableTreeView::OnSortModeChanged)
3226   Объявляет — int32 ColumnIndex = 0;
3227   Объявляет — const int32 NewColumnPosition = Table->GetColumnPositionIndex(Column.GetId());
3228   Объявляет — const int32 NumColumns = TreeViewHeaderRow->GetColumns().Num();
3229   Цикл — for (; ColumnIndex < NumColumns; ColumnIndex++)
3231     Объявляет — const SHeaderRow::FColumn& CurrentColumn = TreeViewHeaderRow->GetColumns()[ColumnIndex];
3232     Объявляет — const int32 CurrentColumnPosition = Table->GetColumnPositionIndex(CurrentColumn.ColumnId);
3233     Если (NewColumnPosition < CurrentColumnPosition)
3235       Выходит из ближайшего цикла или switch — break;
3239   Вызывает TreeViewHeaderRow->InsertColumn(ColumnArgs, ColumnIndex)
```

<a id="sym-983653"></a>

## UE::Insights::STableTreeView::CanHideColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3247 · function

```
bool UE::Insights::STableTreeView::CanHideColumn(const FName ColumnId) const
```

AST · строки 3247–3256

```
3249 Если (bIsUpdateRunning)
3251   Возвращает false
3254 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
3255 Возвращает Column.CanBeHidden()
```

<a id="sym-983654"></a>

## UE::Insights::STableTreeView::HideColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3260 · function

```
void UE::Insights::STableTreeView::HideColumn(const FName ColumnId)
```

AST · строки 3260–3264

```
3262 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
3263 Вызывает HideColumn(Column)
```

<a id="sym-983655"></a>

## UE::Insights::STableTreeView::HideColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3268 · function

```
void UE::Insights::STableTreeView::HideColumn(FTableColumn & Column)
```

AST · строки 3268–3275

```
3270 Если (Column.IsVisible())
3272   Вызывает Column.Hide()
3273   Вызывает TreeViewHeaderRow->RemoveColumn(Column.GetId())
```

<a id="sym-983656"></a>

## UE::Insights::STableTreeView::IsColumnVisible

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3281 · function

```
bool UE::Insights::STableTreeView::IsColumnVisible(const FName ColumnId)
```

AST · строки 3281–3285

```
3283 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
3284 Возвращает Column.IsVisible()
```

<a id="sym-983657"></a>

## UE::Insights::STableTreeView::CanToggleColumnVisibility

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3289 · function

```
bool UE::Insights::STableTreeView::CanToggleColumnVisibility(const FName ColumnId) const
```

AST · строки 3289–3298

```
3291 Если (bIsUpdateRunning)
3293   Возвращает false
3296 Объявляет — const FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
3297 Возвращает !Column.IsVisible() || Column.CanBeHidden()
```

<a id="sym-983658"></a>

## UE::Insights::STableTreeView::ToggleColumnVisibility

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3302 · function

```
void UE::Insights::STableTreeView::ToggleColumnVisibility(const FName ColumnId)
```

AST · строки 3302–3313

```
3304 Объявляет — FTableColumn& Column = *Table->FindColumnChecked(ColumnId);
3305 Если (Column.IsVisible())
3307   Вызывает HideColumn(Column)
3309 Иначе
3311   Вызывает ShowColumn(Column)
```

<a id="sym-983659"></a>

## UE::Insights::STableTreeView::ContextMenu_ShowAllColumns_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3319 · function

```
bool UE::Insights::STableTreeView::ContextMenu_ShowAllColumns_CanExecute() const
```

AST · строки 3319–3327

```
3321 Если (bIsUpdateRunning)
3323   Возвращает false
3326 Возвращает true
```

<a id="sym-983660"></a>

## UE::Insights::STableTreeView::ContextMenu_ShowAllColumns_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3331 · function

```
void UE::Insights::STableTreeView::ContextMenu_ShowAllColumns_Execute()
```

AST · строки 3331–3345

```
3333 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
3334 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
3335 Вызывает UpdateCurrentSortingByColumn()
3337 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
3339   Объявляет — FTableColumn& Column = ColumnRef.Get();
3340   Если (!Column.IsVisible())
3342     Вызывает ShowColumn(Column)
```

<a id="sym-983661"></a>

## UE::Insights::STableTreeView::ContextMenu_ResetColumns_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3351 · function

```
bool UE::Insights::STableTreeView::ContextMenu_ResetColumns_CanExecute() const
```

AST · строки 3351–3359

```
3353 Если (bIsUpdateRunning)
3355   Возвращает false
3358 Возвращает true
```

<a id="sym-983662"></a>

## UE::Insights::STableTreeView::ContextMenu_ResetColumns_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3363 · function

```
void UE::Insights::STableTreeView::ContextMenu_ResetColumns_Execute()
```

AST · строки 3363–3381

```
3365 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
3366 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
3367 Вызывает UpdateCurrentSortingByColumn()
3369 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
3371   Объявляет — FTableColumn& Column = ColumnRef.Get();
3372   Если (Column.ShouldBeVisible() && !Column.IsVisible())
3374     Вызывает ShowColumn(Column)
3376   Иначе
3376     Если (!Column.ShouldBeVisible() && Column.IsVisible())
3378       Вызывает HideColumn(Column)
```

<a id="sym-983663"></a>

## UE::Insights::STableTreeView::ContextMenu_HideAllColumns_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3385 · function

```
bool UE::Insights::STableTreeView::ContextMenu_HideAllColumns_CanExecute() const
```

AST · строки 3385–3393

```
3387 Если (bIsUpdateRunning)
3389   Возвращает false
3392 Возвращает true
```

<a id="sym-983664"></a>

## UE::Insights::STableTreeView::ContextMenu_HideAllColumns_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3397 · function

```
void UE::Insights::STableTreeView::ContextMenu_HideAllColumns_Execute()
```

AST · строки 3397–3411

```
3399 Записывает в ColumnBeingSorted значение GetDefaultColumnBeingSorted()
3400 Записывает в ColumnSortMode значение GetDefaultColumnSortMode()
3401 Вызывает UpdateCurrentSortingByColumn()
3403 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
3405   Объявляет — FTableColumn& Column = ColumnRef.Get();
3406   Если (Column.IsVisible() && Column.CanBeHidden())
3408     Вызывает HideColumn(Column)
```

<a id="sym-983665"></a>

## UE::Insights::STableTreeView::Reset

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3415 · function

```
void UE::Insights::STableTreeView::Reset()
```

Передаёт управление RebuildTree с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 3415–3418

```
3417 Вызывает RebuildTree(true)
```

<a id="sym-983666"></a>

## UE::Insights::STableTreeView::RebuildTree

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3422 · function

```
void UE::Insights::STableTreeView::RebuildTree(bool bResync)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3422–3425

```
3424 Вызывает unimplemented()
```

<a id="sym-983667"></a>

## UE::Insights::STableTreeView::GetNodeByTableRowIndex

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3429 · function

```
FTableTreeNodePtr UE::Insights::STableTreeView::GetNodeByTableRowIndex(int32 RowIndex) const
```

AST · строки 3429–3432

```
3431 Возвращает (RowIndex >= 0 && RowIndex < TableRowNodes.Num()) ? TableRowNodes[RowIndex] : nullptr
```

<a id="sym-983668"></a>

## UE::Insights::STableTreeView::SelectNodeByTableRowIndex

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3436 · function

```
void UE::Insights::STableTreeView::SelectNodeByTableRowIndex(int32 RowIndex)
```

AST · строки 3436–3453

```
3438 Объявляет — FTableTreeNodePtr NodePtr = GetNodeByTableRowIndex(RowIndex);
3439 Если (NodePtr.IsValid())
3442   Объявляет — FBaseTreeNodePtr ParentNode = NodePtr->GetParent();
3443   Цикл с условием — while (ParentNode.IsValid())
3445     Вызывает TreeView->SetItemExpansion(StaticCastSharedPtr<FTableTreeNode>(ParentNode), true)
3446     Записывает в ParentNode значение ParentNode->GetParent()
3450   Вызывает TreeView->SetSelection(NodePtr)
3451   Вызывает TreeView->RequestScrollIntoView(NodePtr)
```

<a id="sym-983669"></a>

## UE::Insights::STableTreeView::OnPreAsyncUpdate

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3457 · function

```
void UE::Insights::STableTreeView::OnPreAsyncUpdate()
```

AST · строки 3457–3470

```
3459 Вызывает check(!bIsUpdateRunning)
3461 Вызывает ClearInProgressAsyncOperations()
3463 Вызывает AsyncUpdateStopwatch.Restart()
3464 Записывает в bIsUpdateRunning значение true
3466 Вызывает TreeView->SetTreeItemsSource(&DummyGroupNodes)
3467 Вызывает TreeView->RequestTreeRefresh()
3469 Записывает в DispatchEvent значение FGraphEvent::CreateGraphEvent()
```

<a id="sym-983670"></a>

## UE::Insights::STableTreeView::OnPostAsyncUpdate

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3474 · function

```
void UE::Insights::STableTreeView::OnPostAsyncUpdate()
```

AST · строки 3474–3499

```
3476 Вызывает check(bIsUpdateRunning)
3478 Записывает в bIsUpdateRunning значение false
3480 Если (!AsyncOperationProgress.ShouldCancelAsyncOp())
3482   Вызывает TreeView->SetTreeItemsSource(&FilteredGroupNodes)
3485   Вызывает SetExpandValueForChildGroups(Root.Get(), MaxNodesToAutoExpand, MaxDepthToAutoExpand, true)
3488   Вызывает TreeView->ClearExpandedItems()
3489   Вызывает Root->SetExpansion(true)
3490   Вызывает ApplyNodeExpansion(Root)
3492   Вызывает TreeView->RequestTreeRefresh()
3494   Вызывает ClearInProgressAsyncOperations()
3497 Вызывает AsyncOperationProgress.Reset()
3498 Вызывает AsyncUpdateStopwatch.Stop()
```

<a id="sym-983671"></a>

## UE::Insights::STableTreeView::CountNumNodesPerDepthRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3503 · function

```
void UE::Insights::STableTreeView::CountNumNodesPerDepthRec(FBaseTreeNode * InRoot,TArray<int32> & InOutNumNodesPerDepth,int32 InDepth,int32 InMaxDepth,int32 InMaxNodes) const
```

AST · строки 3503–3517

```
3505 Обновляет InOutNumNodesPerDepth[InDepth] операцией += с InRoot->GetChildrenCount()
3507 Если (InDepth < InMaxDepth && InOutNumNodesPerDepth[InDepth] < InMaxNodes)
3509   Перебор — for (const FBaseTreeNodePtr& Node : InRoot->GetChildren())
3511     Если (Node->IsGroup())
3513       Вызывает CountNumNodesPerDepthRec(Node.Get(), InOutNumNodesPerDepth, InDepth + 1, InMaxDepth, InMaxNodes)
```

<a id="sym-983672"></a>

## UE::Insights::STableTreeView::ApplyNodeExpansion

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3521 · function

```
void UE::Insights::STableTreeView::ApplyNodeExpansion(const FTableTreeNodePtr & InNode)
```

AST · строки 3521–3537

```
3523 Если (InNode->IsGroup())
3525   Объявляет — const bool bIsNodeExpanded = InNode->IsExpanded();
3527   Вызывает TreeView->SetItemExpansion(InNode, bIsNodeExpanded)
3529   Если (bIsNodeExpanded)
3531     Перебор — for (const FBaseTreeNodePtr& ChildNode : InNode->GetChildren())
3533       Вызывает ApplyNodeExpansion(StaticCastSharedPtr<FTableTreeNode>(ChildNode))
```

<a id="sym-983673"></a>

## UE::Insights::STableTreeView::SetExpandValueForChildGroups

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3541 · function

```
void UE::Insights::STableTreeView::SetExpandValueForChildGroups(FBaseTreeNode * InRoot,int32 InMaxNodesToExpand,int32 InMaxDepthToExpand,bool InValue)
```

AST · строки 3541–3570

```
3543 Если (!InRoot)
3545   Завершает вызов без значения
3548 Объявляет — TArray<int32> NumNodesPerDepth;
3549 Вызывает NumNodesPerDepth.AddDefaulted(InMaxDepthToExpand + 1)
3550 Вызывает CountNumNodesPerDepthRec(InRoot, NumNodesPerDepth, 0, InMaxDepthToExpand, InMaxNodesToExpand)
3552 Объявляет — int32 MaxDepth = 0;
3553 Цикл — for (int32 Depth = 0; Depth <= InMaxDepthToExpand; ++Depth)
3555   Если (Depth > 0)
3557     Обновляет NumNodesPerDepth[Depth] операцией += с NumNodesPerDepth[Depth - 1]
3559   Если (NumNodesPerDepth[Depth] > InMaxNodesToExpand)
3561     Выходит из ближайшего цикла или switch — break;
3563   Записывает в MaxDepth значение Depth
3566 Если (MaxDepth > 0)
3568   Вызывает SetExpandValueForChildGroupsRec(InRoot, 1, MaxDepth, InValue)
```

<a id="sym-983674"></a>

## UE::Insights::STableTreeView::SetExpandValueForChildGroupsRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3574 · function

```
void UE::Insights::STableTreeView::SetExpandValueForChildGroupsRec(FBaseTreeNode * InRoot,int32 InDepth,int32 InMaxDepth,bool InValue)
```

AST · строки 3574–3588

```
3576 Перебор — for (const FBaseTreeNodePtr& Node : InRoot->GetChildren())
3578   Если (Node->IsGroup())
3580     Вызывает Node->SetExpansion(InValue)
3582     Если (InDepth < InMaxDepth)
3584       Вызывает SetExpandValueForChildGroupsRec(Node.Get(), InDepth + 1, InMaxDepth, InValue)
```

<a id="sym-983675"></a>

## UE::Insights::STableTreeView::OnClose

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3592 · function

```
void UE::Insights::STableTreeView::OnClose()
```

AST · строки 3592–3607

```
3594 Если (bIsCloseScheduled)
3596   Завершает вызов без значения
3599 Записывает в bIsCloseScheduled значение true
3601 Если (bIsUpdateRunning)
3603   Вызывает CancelCurrentAsyncOp()
3604   Вызывает check(InProgressAsyncOperationEvent.IsValid())
3605   Вызывает InProgressAsyncOperationEvent->Wait(ENamedThreads::GameThread)
```

<a id="sym-983676"></a>

## UE::Insights::STableTreeView::GetCurrentOperationName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3611 · function

```
FText UE::Insights::STableTreeView::GetCurrentOperationName() const
```

Возвращает результат LOCTEXT с аргументами "CurrentOperationName", "Updating Tree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3611–3614

```
3613 Возвращает LOCTEXT("CurrentOperationName", "Updating Tree")
```

<a id="sym-983677"></a>

## UE::Insights::STableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3618 · function

```
double UE::Insights::STableTreeView::GetAllOperationsDuration()
```

AST · строки 3618–3622

```
3620 Вызывает AsyncUpdateStopwatch.Update()
3621 Возвращает AsyncUpdateStopwatch.GetAccumulatedTime()
```

<a id="sym-983678"></a>

## UE::Insights::STableTreeView::StartPendingAsyncOperations

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3626 · function

```
void UE::Insights::STableTreeView::StartPendingAsyncOperations()
```

AST · строки 3626–3647

```
3628 Если (ScheduleNodeFilteringAsyncOperationIfNeeded())
3630   Завершает вызов без значения
3633 Если (ScheduleGroupingAsyncOperationIfNeeded())
3635   Завершает вызов без значения
3638 Если (ScheduleSortingAsyncOperationIfNeeded())
3640   Завершает вызов без значения
3643 Если (ScheduleHierarchyFilteringAsyncOperationIfNeeded())
3645   Завершает вызов без значения
```

<a id="sym-983679"></a>

## UE::Insights::STableTreeView::CancelCurrentAsyncOp

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3651 · function

```
void UE::Insights::STableTreeView::CancelCurrentAsyncOp()
```

AST · строки 3651–3662

```
3653 Если (bIsUpdateRunning)
3655   Если (DispatchEvent.IsValid() && !DispatchEvent->IsComplete())
3657     Вызывает DispatchEvent->DispatchSubsequents()
3660   Вызывает AsyncOperationProgress.CancelCurrentAsyncOp()
```

<a id="sym-983680"></a>

## UE::Insights::STableTreeView::OnKeyDown

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3666 · function

```
FReply UE::Insights::STableTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 3666–3669

```
3668 Возвращает CommandList->ProcessCommandBindings(InKeyEvent) == true ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-983681"></a>

## UE::Insights::STableTreeView::ContextMenu_CopySelectedToClipboard_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3673 · function

```
bool UE::Insights::STableTreeView::ContextMenu_CopySelectedToClipboard_CanExecute() const
```

AST · строки 3673–3676

```
3675 Возвращает TreeView->GetNumItemsSelected() > 0
```

<a id="sym-983682"></a>

## UE::Insights::STableTreeView::ContextMenu_CopySelectedToClipboard_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3680 · function

```
void UE::Insights::STableTreeView::ContextMenu_CopySelectedToClipboard_Execute()
```

AST · строки 3680–3711

```
3682 Если (!Table->IsValid())
3684   Завершает вызов без значения
3687 Объявляет — TArray<FBaseTreeNodePtr> SelectedNodes;
3688 Перебор — for (FTableTreeNodePtr TimerPtr : TreeView->GetSelectedItems())
3690   Вызывает SelectedNodes.Add(TimerPtr)
3693 Если (SelectedNodes.Num() == 0)
3695   Завершает вызов без значения
3698 Объявляет — FString ClipboardText;
3700 Если (CurrentSorter.IsValid())
3702   Вызывает CurrentSorter->Sort(SelectedNodes, ColumnSortMode == EColumnSortMode::Ascending ? ESortMode::Ascending : ESortMode::Descending)
3705 Вызывает Table->GetVisibleColumnsData(SelectedNodes, GetLogListingName(), TEXT('\t'), true, ClipboardText)
3707 Если (ClipboardText.Len() > 0)
3709   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-983683"></a>

## UE::Insights::STableTreeView::ContextMenu_CopyColumnToClipboard_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3715 · function

```
bool UE::Insights::STableTreeView::ContextMenu_CopyColumnToClipboard_CanExecute() const
```

AST · строки 3715–3725

```
3717 Объявляет — const TSharedPtr<FTableColumn> HoveredColumnPtr = Table->FindColumn(HoveredColumnId);
3719 Если (HoveredColumnPtr.IsValid() && TreeView->GetNumItemsSelected() == 1)
3721   Возвращает true
3724 Возвращает false
```

<a id="sym-983684"></a>

## UE::Insights::STableTreeView::ContextMenu_CopyColumnToClipboard_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3729 · function

```
void UE::Insights::STableTreeView::ContextMenu_CopyColumnToClipboard_Execute()
```

AST · строки 3729–3741

```
3731 Если (TreeView->GetNumItemsSelected() > 0)
3733   Объявляет — FTableTreeNodePtr SelectedNode = TreeView->GetSelectedItems()[0];
3734   Объявляет — const TSharedPtr<FTableColumn> HoveredColumnPtr = Table->FindColumn(HoveredColumnId);
3735   Если (HoveredColumnPtr.IsValid())
3737     Объявляет — FString Text = HoveredColumnPtr->CopyValue(*SelectedNode).ToString();
3738     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Text)
```

<a id="sym-983685"></a>

## UE::Insights::STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3745 · function

```
bool UE::Insights::STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_CanExecute() const
```

AST · строки 3745–3755

```
3747 Объявляет — const TSharedPtr<FTableColumn> HoveredColumnPtr = Table->FindColumn(HoveredColumnId);
3749 Если (HoveredColumnPtr.IsValid() && TreeView->GetNumItemsSelected() == 1)
3751   Возвращает true
3754 Возвращает false
```

<a id="sym-983686"></a>

## UE::Insights::STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3759 · function

```
void UE::Insights::STableTreeView::ContextMenu_CopyColumnTooltipToClipboard_Execute()
```

AST · строки 3759–3771

```
3761 Если (TreeView->GetNumItemsSelected() > 0)
3763   Объявляет — FTableTreeNodePtr SelectedNode = TreeView->GetSelectedItems()[0];
3764   Объявляет — const TSharedPtr<FTableColumn> HoveredColumnPtr = Table->FindColumn(HoveredColumnId);
3765   Если (HoveredColumnPtr.IsValid())
3767     Объявляет — FString Text = HoveredColumnPtr->CopyTooltip(*SelectedNode).ToString();
3768     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Text)
```

<a id="sym-983687"></a>

## UE::Insights::STableTreeView::ContextMenu_ExpandSubtree_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3775 · function

```
bool UE::Insights::STableTreeView::ContextMenu_ExpandSubtree_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3775–3778

```
3777 Возвращает true
```

<a id="sym-983688"></a>

## UE::Insights::STableTreeView::ContextMenu_ExpandSubtree_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3782 · function

```
void UE::Insights::STableTreeView::ContextMenu_ExpandSubtree_Execute()
```

AST · строки 3782–3802

```
3784 Объявляет — TArray<FTableTreeNodePtr> SelectedNodes;
3785 Если (!TreeView->GetSelectedItems(SelectedNodes))
3787   Завершает вызов без значения
3790 Перебор — for (FTableTreeNodePtr& Node : SelectedNodes)
3792   Если (Node->IsGroup())
3794     Вызывает Node->SetExpansion(true)
3795     Вызывает SetExpandValueForChildGroups((FBaseTreeNode*)Node.Get(), MaxNodesToExpand, MaxDepthToExpand, true)
3799 Вызывает TreeView->ClearExpandedItems()
3800 Вызывает ApplyNodeExpansion(Root)
3801 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-983689"></a>

## UE::Insights::STableTreeView::ContextMenu_CollapseSubtree_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3806 · function

```
bool UE::Insights::STableTreeView::ContextMenu_CollapseSubtree_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3806–3809

```
3808 Возвращает true
```

<a id="sym-983690"></a>

## UE::Insights::STableTreeView::ContextMenu_CollapseSubtree_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3813 · function

```
void UE::Insights::STableTreeView::ContextMenu_CollapseSubtree_Execute()
```

AST · строки 3813–3833

```
3815 Объявляет — TArray<FTableTreeNodePtr> SelectedNodes;
3816 Если (!TreeView->GetSelectedItems(SelectedNodes))
3818   Завершает вызов без значения
3821 Перебор — for (FTableTreeNodePtr& Node : SelectedNodes)
3823   Если (Node->IsGroup())
3825     Вызывает Node->SetExpansion(false)
3826     Вызывает SetExpandValueForChildGroups((FBaseTreeNode*)Node.Get(), MaxNodesToExpand, MaxDepthToExpand, false)
3830 Вызывает TreeView->ClearExpandedItems()
3831 Вызывает ApplyNodeExpansion(Root)
3832 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-983691"></a>

## UE::Insights::STableTreeView::ContextMenu_ExpandCriticalPath_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3837 · function

```
bool UE::Insights::STableTreeView::ContextMenu_ExpandCriticalPath_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3837–3840

```
3839 Возвращает true
```

<a id="sym-983692"></a>

## UE::Insights::STableTreeView::ContextMenu_ExpandCriticalPath_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3844 · function

```
void UE::Insights::STableTreeView::ContextMenu_ExpandCriticalPath_Execute()
```

AST · строки 3844–3876

```
3846 Объявляет — TArray<FTableTreeNodePtr> SelectedNodes;
3847 Если (!TreeView->GetSelectedItems(SelectedNodes))
3849   Завершает вызов без значения
3852 Перебор — for (const FTableTreeNodePtr& Node : SelectedNodes)
3854   Объявляет — FTableTreeNodePtr CurrentNode = Node;
3855   Цикл с условием — while (CurrentNode->IsGroup())
3857     Вызывает check(CurrentNode.IsValid())
3858     Если (!TreeView->IsItemExpanded(CurrentNode))
3860       Вызывает CurrentNode->SetExpansion(true)
3861       Вызывает TreeView->SetItemExpansion(CurrentNode, true)
3864     Если (CurrentNode->GetFilteredChildren().Num() > 0)
3866       Записывает в CurrentNode значение StaticCastSharedPtr<FTableTreeNode>(CurrentNode->GetFilteredChildren()[0])
3868     Иначе
3870       Выходит из ближайшего цикла или switch — break;
3875 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-983693"></a>

## UE::Insights::STableTreeView::ContextMenu_ExportToFile_CanExecute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3880 · function

```
bool UE::Insights::STableTreeView::ContextMenu_ExportToFile_CanExecute() const
```

AST · строки 3880–3883

```
3882 Возвращает !FilteredGroupNodes.IsEmpty()
```

<a id="sym-983694"></a>

## UE::Insights::STableTreeView::ContextMenu_ExportToFile_Execute

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3887 · function

```
void UE::Insights::STableTreeView::ContextMenu_ExportToFile_Execute(bool bInExportCollapsed,bool InExportLeafs)
```

AST · строки 3887–3970

```
3889 Объявляет — FString DefaultFile = TEXT("Table");
3890 Если (Table.IsValid() && !Table->GetDisplayName().IsEmpty())
3892   Записывает в DefaultFile значение Table->GetDisplayName().ToString()
3893   Вызывает DefaultFile.RemoveSpacesInline()
3896 Объявляет — TArray<FString> SaveFilenames;
3897 Объявляет — bool bDialogResult = false;
3899 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
3900 Если (DesktopPlatform)
3902   Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
3903   Записывает в bDialogResult значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ExportFileTitle", "Export Table").ToString(), DefaultPath, DefaultFile, TEXT("Comma-Separated Values (*.csv)|*.csv|Tab-Separated Values (*.tsv)|*.tsv|Text Files (*.txt)|*.txt|All Files (*.*)|*.*"), EFileDialogFlags::None, SaveFilenames )
3914 Если (!bDialogResult || SaveFilenames.Num() == 0)
3916   Завершает вызов без значения
3919 Объявляет — FString& Path = SaveFilenames[0];
3920 Объявляет — TCHAR Separator = TEXT('\t');
3921 Если (Path.EndsWith(TEXT(".csv")))
3923   Записывает в Separator значение TEXT(',')
3926 Объявляет — IFileHandle* ExportFileHandle = FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*Path);
3928 Если (ExportFileHandle == nullptr)
3930   Объявляет — FMessageLog ReportMessageLog((LogListingName != NAME_None) ? LogListingName : TEXT("Other"));
3931   Вызывает ReportMessageLog.Error(LOCTEXT("FailedToOpenFile", "Export failed. Failed to open file for write."))
3932   Вызывает ReportMessageLog.Notify()
3933   Завершает вызов без значения
3936 Объявляет — FStopwatch Stopwatch;
3937 Вызывает Stopwatch.Start()
3939 Объявляет — UTF16CHAR BOM = UNICODE_BOM;
3940 Вызывает ExportFileHandle->Write((uint8*)&BOM, sizeof(UTF16CHAR))
3942 Объявляет — bool bIncludeHeaders = true;
3943 Объявляет — auto WriteToFile = [this, &Path, &bIncludeHeaders, ExportFileHandle, Separator](TArray<FBaseTreeNodePtr>& InNodes) { FString Text; this->GetTable()->GetVisibleColumnsData(InNodes, GetLogListingName(), Separator, bIncludeHeaders, Text); // Only write the headers once, at the top of the file bIncludeHeaders = false; // Note: This is a no-op on platforms that are using a 16-bit TCHAR FTCHARToUTF16 UTF16String(*Text, Text.Len()); ExportFileHandle->Write((const uint8*)UTF16String.Get(), UTF16String.Length() * sizeof(UTF16CHAR)); InNodes.Empty(InNodes.Num()); };
3957 Объявляет — TArray<FBaseTreeNodePtr> NodesBuffer;
3958 Вызывает ExportToFileRec(Root, NodesBuffer, bInExportCollapsed, InExportLeafs, WriteToFile)
3961 Вызывает WriteToFile(NodesBuffer)
3963 Вызывает ExportFileHandle->Flush()
3964 Операция — delete ExportFileHandle
3965 Записывает в ExportFileHandle значение nullptr
3967 Вызывает Stopwatch.Stop()
3968 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
3969 Вызывает UE_LOGF(LogInsights, Log, "Exported table to file in %.3fs.", TotalTime)
```

<a id="sym-983695"></a>

## UE::Insights::STableTreeView::ContextMenu_ExportToFile_Execute::__anon6d96fe691102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3944 · function

```
UE::Insights::STableTreeView::ContextMenu_ExportToFile_Execute::__anon6d96fe691102(TArray<FBaseTreeNodePtr>& InNodes)
```

Лямбда AST · строки 3944–3955

```
3943 Захват лямбды — [this, &Path, &bIncludeHeaders, ExportFileHandle, Separator]
3945 Объявляет — FString Text;
3946 Вызывает this->GetTable()->GetVisibleColumnsData(InNodes, GetLogListingName(), Separator, bIncludeHeaders, Text)
3948 Записывает в bIncludeHeaders значение false
3951 Объявляет — FTCHARToUTF16 UTF16String(*Text, Text.Len());
3952 Вызывает ExportFileHandle->Write((const uint8*)UTF16String.Get(), UTF16String.Length() * sizeof(UTF16CHAR))
3954 Вызывает InNodes.Empty(InNodes.Num())
```

<a id="sym-983696"></a>

## UE::Insights::STableTreeView::ExportToFileRec

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 3974 · function

```
void UE::Insights::STableTreeView::ExportToFileRec(const FBaseTreeNodePtr & InGroupNode,TArray<FBaseTreeNodePtr> & InNodes,bool bInExportCollapsed,bool InExportLeafs,WriteToFileCallback Callback)
```

AST · строки 3974–3996

```
3976 Объявляет — constexpr int MaxBufferSize = 10000;
3978 Перебор — for (const FBaseTreeNodePtr& Node : InGroupNode->GetFilteredChildren())
3980   Если (InNodes.Num() > MaxBufferSize)
3983     Вызывает Callback(InNodes)
3986   Если (Node->IsGroup() || InExportLeafs)
3988     Вызывает InNodes.Add(Node)
3991   Если (Node->IsGroup() && (bInExportCollapsed || TreeView->IsItemExpanded(StaticCastSharedPtr<FTableTreeNode>(Node))))
3993     Вызывает ExportToFileRec(Node, InNodes, bInExportCollapsed, InExportLeafs, Callback)
```

<a id="sym-983697"></a>

## UE::Insights::STableTreeView::UpdateBannerText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4000 · function

```
void UE::Insights::STableTreeView::UpdateBannerText()
```

AST · строки 4000–4022

```
4002 Записывает в TreeViewBannerText значение FText::GetEmpty()
4003 Если (TableRowNodes.Num() == 0)
4005   Записывает в TreeViewBannerText значение LOCTEXT("EmptyTable", "This table is empty.")
4007 Иначе
4007   Если (FilteredNodesPtr->Num() == 0)
4009     Записывает в TreeViewBannerText значение LOCTEXT("AllNodesFilteredOut", "All tree nodes are filtered out. Check the filter configurator.")
4011   Иначе
4011     Если (Root->GetFilteredChildrenCount() == 0)
4013       Если (TextFilter->GetRawFilterText().IsEmpty())
4015         Записывает в TreeViewBannerText значение LOCTEXT("TreeViewIsUpdating", "Tree view is updating. Please wait.")
4017       Иначе
4019         Записывает в TreeViewBannerText значение LOCTEXT("HierarchyFilteringZeroResults", "No tree node is matching the current text search.")
```

<a id="sym-983698"></a>

## UE::Insights::STableTreeView::GetSelectedViewPreset

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4026 · function

```
TSharedPtr<ITableTreeViewPreset> UE::Insights::STableTreeView::GetSelectedViewPreset() const
```

AST · строки 4026–4029

```
4028 Возвращает SelectedViewPreset
```

<a id="sym-983699"></a>

## UE::Insights::STableTreeView::SelectViewPreset

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4033 · function

```
void UE::Insights::STableTreeView::SelectViewPreset(TSharedPtr<ITableTreeViewPreset> InPreset)
```

AST · строки 4033–4039

```
4035 Если (PresetComboBox)
4037   Вызывает PresetComboBox->SetSelectedItem(InPreset)
```

<a id="sym-983700"></a>

## UE::Insights::STableTreeView::ApplyViewPreset

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4043 · function

```
void UE::Insights::STableTreeView::ApplyViewPreset(const ITableTreeViewPreset & InPreset)
```

AST · строки 4043–4058

```
4045 Записывает в ColumnBeingSorted значение InPreset.GetSortColumn()
4046 Записывает в ColumnSortMode значение InPreset.GetSortMode()
4047 Вызывает UpdateCurrentSortingByColumn()
4049 Вызывает PreChangeGroupings()
4050 Вызывает InPreset.SetCurrentGroupings(AvailableGroupings, CurrentGroupings)
4051 Вызывает PostChangeGroupings()
4053 Объявляет — TArray<FTableColumnConfig > ColumnConfigSet;
4054 Вызывает InPreset.GetColumnConfigSet(ColumnConfigSet)
4055 Вызывает ApplyColumnConfig(ColumnConfigSet)
4057 Вызывает InPreset.OnAppliedToView(*this)
```

<a id="sym-983701"></a>

## UE::Insights::STableTreeView::ApplyColumnConfig

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4062 · function

```
void UE::Insights::STableTreeView::ApplyColumnConfig(const TArrayView<FTableColumnConfig> & InColumnConfigSet)
```

AST · строки 4062–4084

```
4066 Перебор — for (const TSharedRef<FTableColumn>& ColumnRef : Table->GetColumns())
4068   Объявляет — FTableColumn& Column = ColumnRef.Get();
4069   Объявляет — const FName ColumnId = Column.GetId();
4070   Объявляет — const FTableColumnConfig* ConfigPtr = InColumnConfigSet.FindByPredicate([ColumnId](const FTableColumnConfig& Config) { return ColumnId == Config.ColumnId; });
4071   Если (ConfigPtr && ConfigPtr->bIsVisible)
4073     Вызывает ShowColumn(Column)
4074     Если (ConfigPtr->Width > 0.0f)
4076       Вызывает TreeViewHeaderRow->SetColumnWidth(ColumnId, ConfigPtr->Width)
4079   Иначе
4081     Вызывает HideColumn(Column)
```

<a id="sym-983702"></a>

## UE::Insights::STableTreeView::ApplyColumnConfig::__anon6d96fe691202

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4070 · function

```
UE::Insights::STableTreeView::ApplyColumnConfig::__anon6d96fe691202(const FTableColumnConfig& Config)
```

Лямбда AST · строки 4070–4070

```
4070 Захват лямбды — [ColumnId]
4070 Возвращает ColumnId == Config.ColumnId
```

<a id="sym-983703"></a>

## UE::Insights::STableTreeView::ViewPreset_OnSelectionChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4088 · function

```
void UE::Insights::STableTreeView::ViewPreset_OnSelectionChanged(TSharedPtr<ITableTreeViewPreset> InPreset,ESelectInfo::Type SelectInfo)
```

AST · строки 4088–4095

```
4090 Записывает в SelectedViewPreset значение InPreset
4091 Если (InPreset.IsValid())
4093   Вызывает ApplyViewPreset(*InPreset)
```

<a id="sym-983704"></a>

## UE::Insights::STableTreeView::ViewPreset_OnGenerateWidget

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4100 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STableTreeView::ViewPreset_OnGenerateWidget(TSharedRef<ITableTreeViewPreset> InPreset)
```

AST · строки 4100–4106

```
4102 Возвращает SNew(STextBlock) .Text(InPreset->GetName()) .ToolTipText(InPreset->GetToolTip()) .Margin(2.0f)
```

<a id="sym-983705"></a>

## UE::Insights::STableTreeView::ViewPreset_GetSelectedText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4111 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText UE::Insights::STableTreeView::ViewPreset_GetSelectedText() const
```

AST · строки 4111–4114

```
4113 Возвращает SelectedViewPreset ? SelectedViewPreset->GetName() : LOCTEXT("Custom_ToolTip", "Custom")
```

<a id="sym-983706"></a>

## UE::Insights::STableTreeView::ViewPreset_GetSelectedToolTipText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4118 · function

```
FText UE::Insights::STableTreeView::ViewPreset_GetSelectedToolTipText() const
```

AST · строки 4118–4121

```
4120 Возвращает SelectedViewPreset ? SelectedViewPreset->GetToolTip() : LOCTEXT("CustomPreset_ToolTip", "Custom Preset")
```

<a id="sym-983707"></a>

## UE::Insights::STableTreeView::ConstructViewPreset

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4126 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STableTreeView::ConstructViewPreset(TSharedPtr<SHorizontalBox> Box,float MinDesiredWidth)
```

AST · строки 4126–4155

```
4128 Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("View", "View:")) ]
4137 Операция — Box->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(MinDesiredWidth) [ SAssignNew(PresetComboBox, SComboBox<TSharedRef<ITableTreeViewPreset>>) .ToolTipText(this, &STableTreeView::ViewPreset_GetSelectedToolTipText) .OptionsSource(GetAvailableViewPresets()) .OnSelectionChanged(this, &STableTreeView::ViewPreset_OnSelectionChanged) .OnGenerateWidget(this, &STableTreeView::ViewPreset_OnGenerateWidget) [ SNew(STextBlock) .Text(this, &STableTreeView::ViewPreset_GetSelectedText) ] ] ]
```

<a id="sym-983708"></a>

## UE::Insights::STableTreeView::StopAllTableDataTasks

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4160 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STableTreeView::StopAllTableDataTasks(bool bWait)
```

AST · строки 4160–4178

```
4162 Вызывает DataTaskInfos.RemoveAllSwap([](TSharedPtr<FTableTaskInfo> Data) { return Data->Event->IsComplete(); })
4164 Цикл — for (int32 Index = 0; Index < DataTaskInfos.Num(); ++Index)
4166   Вызывает DataTaskInfos[Index]->CancellationToken->Cancel()
4169 Если (bWait)
4171   Цикл — for (int32 Index = 0; Index < DataTaskInfos.Num(); ++Index)
4173     Вызывает DataTaskInfos[Index]->Event->Wait()
4176   Вызывает DataTaskInfos.Empty()
```

<a id="sym-983709"></a>

## UE::Insights::STableTreeView::StopAllTableDataTasks::__anon6d96fe691302

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeView.cpp, строка 4162 · function

```
UE::Insights::STableTreeView::StopAllTableDataTasks::__anon6d96fe691302(TSharedPtr<FTableTaskInfo> Data)
```

Лямбда AST · строки 4162–4162

```
4162 Захват лямбды — []
4162 Возвращает Data->Event->IsComplete()
```

<a id="sym-983710"></a>

## UE::Insights::STableTreeViewCell::Construct

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 29 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STableTreeViewCell::Construct(const FArguments & InArgs,const TSharedRef<ITableRow> & InTableRow)
```

AST · строки 29–47

```
31 Записывает в WeakTableRow значение InTableRow.ToWeakPtr()
33 Записывает в TablePtr значение InArgs._TablePtr
34 Записывает в ColumnPtr значение InArgs._ColumnPtr
35 Записывает в TableTreeNodePtr значение InArgs._TableTreeNodePtr
37 Вызывает ensure(TablePtr.IsValid())
38 Вызывает ensure(ColumnPtr.IsValid())
39 Вызывает ensure(TableTreeNodePtr.IsValid())
41 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
43 Операция — ChildSlot [ GenerateWidgetForColumn(InArgs) ]
```

<a id="sym-983711"></a>

## UE::Insights::STableTreeViewCell::GenerateWidgetForColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 51 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeViewCell::GenerateWidgetForColumn(const FArguments & InArgs)
```

AST · строки 51–61

```
53 Если (InArgs._ColumnPtr.IsValid() && InArgs._ColumnPtr->IsHierarchy())
55   Возвращает GenerateWidgetForNameColumn(InArgs)
57 Иначе
59   Возвращает GenerateWidgetForTableColumn(InArgs)
```

<a id="sym-983712"></a>

## UE::Insights::STableTreeViewCell::GenerateWidgetForNameColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 65 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeViewCell::GenerateWidgetForNameColumn(const FArguments & InArgs)
```

AST · строки 65–128

```
67 Объявляет — TSharedPtr<IToolTip> RowToolTip;
68 Объявляет — TSharedPtr<ITableRow> TableRow = WeakTableRow.Pin();
69 Если (TableRow.IsValid())
71   Объявляет — TSharedPtr<STableTreeViewRow> Row = StaticCastSharedPtr<STableTreeViewRow, ITableRow>(TableRow);
72   Записывает в RowToolTip значение Row->GetRowToolTip()
75 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SExpanderArrow, TableRow) ] // Icon + tooltip + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &STableTreeViewCell::GetIcon) .ColorAndOpacity(this, &STableTreeViewCell::GetIconColorAndOpacity) .ToolTip(RowToolTip) ] // Name + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STableTreeViewCell::GetDisplayName) .HighlightText(InArgs._HighlightText) .TextStyle(FInsightsCoreStyle::Get(), TEXT("TreeTable.NameText")) .ColorAndOpacity(this, &STableTreeViewCell::GetDisplayNameColorAndOpacity) .ShadowColorAndOpacity(this, &STableTreeViewCell::GetShadowColorAndOpacity) ] // Name Suffix + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ SNew(STextBlock) .Visibility(this, &STableTreeViewCell::HasExtraDisplayName) .Text(this, &STableTreeViewCell::GetExtraDisplayName) .TextStyle(FInsightsCoreStyle::Get(), TEXT("TreeTable.NameText")) .ColorAndOpacity(this, &STableTreeViewCell::GetExtraDisplayNameColorAndOpacity) .ShadowColorAndOpacity(this, &STableTreeViewCell::GetShadowColorAndOpacity) ]
```

<a id="sym-983713"></a>

## UE::Insights::STableTreeViewCell::GetValueAsText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 132 · function

```
FText UE::Insights::STableTreeViewCell::GetValueAsText() const
```

Возвращает результат ColumnPtr->GetValueAsText с аргументами *TableTreeNodePtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает ColumnPtr->GetValueAsText(*TableTreeNodePtr)
```

<a id="sym-983714"></a>

## UE::Insights::STableTreeViewCell::GenerateWidgetForTableColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 139 · function

```
TSharedRef<SWidget> UE::Insights::STableTreeViewCell::GenerateWidgetForTableColumn(const FArguments & InArgs)
```

AST · строки 139–172

```
141 Объявляет — TSharedPtr<SWidget> CustomWidget = ColumnPtr->GetValueFormatter()->GenerateCustomWidget(*ColumnPtr, *TableTreeNodePtr);
142 Если (CustomWidget.IsValid())
144   Возвращает CustomWidget.ToSharedRef()
147 Объявляет — TSharedRef<STextBlock> TextBox = SNew(STextBlock) .TextStyle(FInsightsCoreStyle::Get(), TEXT("TreeTable.NormalText")) .ColorAndOpacity(this, &STableTreeViewCell::GetNormalTextColorAndOpacity) .ShadowColorAndOpacity(this, &STableTreeViewCell::GetShadowColorAndOpacity);
152 Если (ColumnPtr->IsDynamic())
154   Вызывает TextBox->SetText(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &STableTreeViewCell::GetValueAsText)))
156 Иначе
158   Объявляет — FText CellText = ColumnPtr->GetValueAsText(*TableTreeNodePtr);
159   Вызывает TextBox->SetText(CellText)
162 Объявляет — TSharedPtr<IToolTip> ColumnToolTip = ColumnPtr->GetValueFormatter()->GetCustomTooltip(*ColumnPtr, *TableTreeNodePtr);
164 Возвращает SNew(SBox) .ToolTip(ColumnToolTip) .HAlign(ColumnPtr->GetHorizontalAlignment()) .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) [ TextBox ]
```

<a id="sym-983715"></a>

## UE::Insights::STableTreeViewCell::IsSelected

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 178 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool UE::Insights::STableTreeViewCell::IsSelected() const
```

AST · строки 178–182

```
180 Объявляет — TSharedPtr<ITableRow> TableRow = WeakTableRow.Pin();
181 Возвращает TableRow.IsValid() && TableRow->IsItemSelected()
```

<a id="sym-983716"></a>

## UE::Insights::STableTreeViewCell::GetIconColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 186 · function

```
FSlateColor UE::Insights::STableTreeViewCell::GetIconColorAndOpacity() const
```

AST · строки 186–193

```
188 Объявляет — bool bIsHoveredOrSelected = IsHovered() || IsSelected();
190 Возвращает bIsHoveredOrSelected ? TableTreeNodePtr->GetIconColor() : TableTreeNodePtr->GetIconColor().CopyWithNewOpacity(0.8f)
```

<a id="sym-983717"></a>

## UE::Insights::STableTreeViewCell::GetDisplayNameColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 197 · function

```
FSlateColor UE::Insights::STableTreeViewCell::GetDisplayNameColorAndOpacity() const
```

AST · строки 197–213

```
199 Объявляет — bool bIsHoveredOrSelected = IsHovered() || IsSelected();
201 Если (TableTreeNodePtr->IsFiltered())
203   Возвращает bIsHoveredOrSelected ? TableTreeNodePtr->GetColor().CopyWithNewOpacity(0.5f) : TableTreeNodePtr->GetColor().CopyWithNewOpacity(0.4f)
207 Иначе
209   Возвращает bIsHoveredOrSelected ? TableTreeNodePtr->GetColor() : TableTreeNodePtr->GetColor().CopyWithNewOpacity(0.8f)
```

<a id="sym-983718"></a>

## UE::Insights::STableTreeViewCell::GetExtraDisplayNameColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 217 · function

```
FSlateColor UE::Insights::STableTreeViewCell::GetExtraDisplayNameColorAndOpacity() const
```

AST · строки 217–233

```
219 Объявляет — bool bIsHoveredOrSelected = IsHovered() || IsSelected();
221 Если (TableTreeNodePtr->IsFiltered())
223   Возвращает bIsHoveredOrSelected ? FLinearColor(0.3f, 0.3f, 0.3f, 0.5f) : FLinearColor(0.3f, 0.3f, 0.3f, 0.4f)
227 Иначе
229   Возвращает bIsHoveredOrSelected ? FLinearColor(0.3f, 0.3f, 0.3f, 1.0f) : FLinearColor(0.3f, 0.3f, 0.3f, 0.8f)
```

<a id="sym-983719"></a>

## UE::Insights::STableTreeViewCell::GetNormalTextColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 237 · function

```
FSlateColor UE::Insights::STableTreeViewCell::GetNormalTextColorAndOpacity() const
```

AST · строки 237–271

```
239 Объявляет — bool bIsHoveredOrSelected = IsHovered() || IsSelected();
241 Если (TableTreeNodePtr->IsGroup())
243   Если (TableTreeNodePtr->IsFiltered())
245     Возвращает bIsHoveredOrSelected ? FStyleColors::ForegroundHover.GetSpecifiedColor().CopyWithNewOpacity(0.4f) : FStyleColors::Foreground.GetSpecifiedColor().CopyWithNewOpacity(0.4f)
249   Иначе
251     Возвращает bIsHoveredOrSelected ? FStyleColors::ForegroundHover.GetSpecifiedColor().CopyWithNewOpacity(0.8f) : FStyleColors::Foreground.GetSpecifiedColor().CopyWithNewOpacity(0.8f)
256 Иначе
258   Если (TableTreeNodePtr->IsFiltered())
260     Возвращает bIsHoveredOrSelected ? FStyleColors::ForegroundHover.GetSpecifiedColor().CopyWithNewOpacity(0.5f) : FStyleColors::Foreground.GetSpecifiedColor().CopyWithNewOpacity(0.5f)
264   Иначе
266     Возвращает bIsHoveredOrSelected ? FStyleColors::ForegroundHover : FStyleColors::Foreground
```

<a id="sym-983720"></a>

## UE::Insights::STableTreeViewCell::GetShadowColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewCell.cpp, строка 275 · function

```
FLinearColor UE::Insights::STableTreeViewCell::GetShadowColorAndOpacity() const
```

AST · строки 275–282

```
277 Объявляет — const FLinearColor ShadowColor = TableTreeNodePtr->IsFiltered() ? FLinearColor(0.0f, 0.0f, 0.0f, 0.25f) : FLinearColor(0.0f, 0.0f, 0.0f, 0.5f);
281 Возвращает ShadowColor
```

<a id="sym-983721"></a>

## UE::Insights::STableTreeViewRow::Construct

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 23 · function

```
void UE::Insights::STableTreeViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 23–40

```
25 Записывает в OnShouldBeEnabled значение InArgs._OnShouldBeEnabled
26 Записывает в IsColumnVisibleDelegate значение InArgs._OnIsColumnVisible
27 Записывает в GetColumnOutlineHAlignmentDelegate значение InArgs._OnGetColumnOutlineHAlignmentDelegate
28 Записывает в SetHoveredCellDelegate значение InArgs._OnSetHoveredCell
30 Записывает в HighlightText значение InArgs._HighlightText
32 Записывает в TablePtr значение InArgs._TablePtr
33 Записывает в TableTreeNodePtr значение InArgs._TableTreeNodePtr
35 Записывает в RowToolTip значение MakeShared<STableTreeRowToolTip>(TableTreeNodePtr)
37 Вызывает SetEnabled(TAttribute<bool>(this, &STableTreeViewRow::HandleShouldBeEnabled))
39 Вызывает SMultiColumnTableRow<FTableTreeNodePtr>::Construct(SMultiColumnTableRow<FTableTreeNodePtr>::FArguments(), InOwnerTableView)
```

<a id="sym-983722"></a>

## UE::Insights::STableTreeViewRow::GenerateWidgetForColumn

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 45 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STableTreeViewRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 45–70

```
47 Возвращает SNew(SOverlay) .Visibility(EVisibility::SelfHitTestInvisible) + SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(FInsightsCoreStyle::GetBrush("TreeTable.RowBackground")) .ColorAndOpacity(this, &STableTreeViewRow::GetBackgroundColorAndOpacity) ] + SOverlay::Slot() .Padding(0.0f) [ SNew(SImage) .Image(this, &STableTreeViewRow::GetOutlineBrush, ColumnId) .ColorAndOpacity(this, &STableTreeViewRow::GetOutlineColorAndOpacity) ] + SOverlay::Slot() [ CreateCellWidget(ColumnId) ]
```

<a id="sym-983723"></a>

## UE::Insights::STableTreeViewRow::CreateCellWidget

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 76 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STableTreeViewRow::CreateCellWidget(FName ColumnId)
```

AST · строки 76–87

```
78 Объявляет — TSharedRef<FTableColumn> ColumnPtr = TablePtr->FindColumnChecked(ColumnId);
80 Возвращает SNew(STableTreeViewCell, SharedThis(this)) .Visibility(this, &STableTreeViewRow::IsColumnVisible, ColumnId) .TablePtr(TablePtr) .ColumnPtr(ColumnPtr.ToSharedPtr()) .TableTreeNodePtr(TableTreeNodePtr) .HighlightText(HighlightText) .OnSetHoveredCell(this, &STableTreeViewRow::OnSetHoveredCell)
```

<a id="sym-983724"></a>

## UE::Insights::STableTreeViewRow::OnDragDetected

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 92 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::Insights::STableTreeViewRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 92–95

```
94 Возвращает SMultiColumnTableRow<FTableTreeNodePtr>::OnDragDetected(MyGeometry, MouseEvent)
```

<a id="sym-983725"></a>

## UE::Insights::STableTreeViewRow::GetRowToolTip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 99 · function

```
TSharedRef<IToolTip> UE::Insights::STableTreeViewRow::GetRowToolTip() const
```

Возвращает результат RowToolTip.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает RowToolTip.ToSharedRef()
```

<a id="sym-983726"></a>

## UE::Insights::STableTreeViewRow::InvalidateContent

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 106 · function

```
void UE::Insights::STableTreeViewRow::InvalidateContent()
```

Передаёт управление RowToolTip->InvalidateWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает RowToolTip->InvalidateWidget()
```

<a id="sym-983727"></a>

## UE::Insights::STableTreeViewRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 113 · function

```
FSlateColor UE::Insights::STableTreeViewRow::GetBackgroundColorAndOpacity() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
```

<a id="sym-983728"></a>

## UE::Insights::STableTreeViewRow::GetBackgroundColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 120 · function

```
FSlateColor UE::Insights::STableTreeViewRow::GetBackgroundColorAndOpacity(double Time) const
```

AST · строки 120–127

```
122 Объявляет — const FLinearColor Color = Time > FTimeValue::Second ? FLinearColor(0.3f, 0.0f, 0.0f, 1.0f) : Time > FTimeValue::Millisecond ? FLinearColor(0.3f, 0.1f, 0.0f, 1.0f) : Time > FTimeValue::Microsecond ? FLinearColor(0.0f, 0.1f, 0.0f, 1.0f) : FLinearColor(0.0f, 0.0f, 0.0f, 1.0f);
126 Возвращает Color
```

<a id="sym-983729"></a>

## UE::Insights::STableTreeViewRow::GetOutlineColorAndOpacity

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 131 · function

```
FSlateColor UE::Insights::STableTreeViewRow::GetOutlineColorAndOpacity() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
```

<a id="sym-983730"></a>

## UE::Insights::STableTreeViewRow::GetOutlineBrush

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 138 · function

```
const FSlateBrush * UE::Insights::STableTreeViewRow::GetOutlineBrush(const FName ColumnId) const
```

AST · строки 138–146

```
140 Объявляет — EHorizontalAlignment HAlign = HAlign_Center;
141 Если (GetColumnOutlineHAlignmentDelegate.IsBound())
143   Записывает в HAlign значение GetColumnOutlineHAlignmentDelegate.Execute(ColumnId)
145 Возвращает FInsightsCoreStyle::GetOutlineBrush(HAlign)
```

<a id="sym-983731"></a>

## UE::Insights::STableTreeViewRow::HandleShouldBeEnabled

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 150 · function

```
bool UE::Insights::STableTreeViewRow::HandleShouldBeEnabled() const
```

AST · строки 150–161

```
152 Если (TableTreeNodePtr->IsGroup())
154   Возвращает true
156 Иначе
156   Если (OnShouldBeEnabled.IsBound())
158     Возвращает OnShouldBeEnabled.Execute(TableTreeNodePtr)
160 Возвращает false
```

<a id="sym-983732"></a>

## UE::Insights::STableTreeViewRow::IsColumnVisible

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 165 · function

```
EVisibility UE::Insights::STableTreeViewRow::IsColumnVisible(const FName ColumnId) const
```

AST · строки 165–173

```
167 Объявляет — EVisibility Result = EVisibility::Collapsed;
168 Если (IsColumnVisibleDelegate.IsBound())
170   Записывает в Result значение IsColumnVisibleDelegate.Execute(ColumnId) ? EVisibility::Visible : EVisibility::Collapsed
172 Возвращает Result
```

<a id="sym-983733"></a>

## UE::Insights::STableTreeViewRow::OnSetHoveredCell

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewRow.cpp, строка 177 · function

```
void UE::Insights::STableTreeViewRow::OnSetHoveredCell(TSharedPtr<FTable> InTablePtr,TSharedPtr<FTableColumn> InColumnPtr,FTableTreeNodePtr InTreeNodePtr)
```

Передаёт управление SetHoveredCellDelegate.ExecuteIfBound с аргументами InTablePtr, InColumnPtr, InTreeNodePtr. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает SetHoveredCellDelegate.ExecuteIfBound(InTablePtr, InColumnPtr, InTreeNodePtr)
```

<a id="sym-983734"></a>

## UE::Insights::GetTableTreeViewTooltipHeaderTextStyle

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewTooltip.cpp, строка 25 · function

```
const FTextBlockStyle * UE::Insights::GetTableTreeViewTooltipHeaderTextStyle()
```

AST · строки 25–28

```
27 Возвращает &FInsightsCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>(TEXT("TreeTable.TooltipBold"))
```

<a id="sym-983735"></a>

## UE::Insights::GetTableTreeViewTooltipNormalTextStyle

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewTooltip.cpp, строка 32 · function

```
const FTextBlockStyle * UE::Insights::GetTableTreeViewTooltipNormalTextStyle()
```

AST · строки 32–35

```
34 Возвращает &FInsightsCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>(TEXT("TreeTable.Tooltip"))
```

<a id="sym-983736"></a>

## UE::Insights::STableTreeViewTooltip::GetTableTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewTooltip.cpp, строка 41 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SToolTip> UE::Insights::STableTreeViewTooltip::GetTableTooltip(const FTable & Table)
```

AST · строки 41–68

```
43 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDisplayName()) .TextStyle(GetTableTreeViewTooltipHeaderTextStyle()) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Table.GetDescription()) .TextStyle(GetTableTreeViewTooltipNormalTextStyle()) ] ];
67 Возвращает ColumnTooltip
```

<a id="sym-983737"></a>

## UE::Insights::STableTreeViewTooltip::GetColumnTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewTooltip.cpp, строка 72 · function

```
TSharedPtr<SToolTip> UE::Insights::STableTreeViewTooltip::GetColumnTooltip(const FTableColumn & Column)
```

AST · строки 72–99

```
74 Объявляет — TSharedPtr<SToolTip> ColumnTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetTitleName()) .TextStyle(GetTableTreeViewTooltipHeaderTextStyle()) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Text(Column.GetDescription()) .TextStyle(GetTableTreeViewTooltipNormalTextStyle()) ] ];
98 Возвращает ColumnTooltip
```

<a id="sym-983738"></a>

## UE::Insights::STableTreeViewTooltip::GetRowTooltip

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewTooltip.cpp, строка 103 · function

```
TSharedPtr<SToolTip> UE::Insights::STableTreeViewTooltip::GetRowTooltip(const TSharedPtr<FTableTreeNode> TreeNodePtr)
```

AST · строки 103–254

```
105 Объявляет — TSharedPtr<SGridPanel> GridPanel;
106 Объявляет — TSharedPtr<SHorizontalBox> HBox;
108 Объявляет — const FText NodeTooltip = TreeNodePtr->GetTooltipText();
109 Объявляет — const EVisibility NodeTooltipVisibility = NodeTooltip.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible;
111 Объявляет — TSharedPtr<SToolTip> TableCellTooltip = SNew(SToolTip) [ SAssignNew(HBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SGridPanel) // Row: [RowIndex] + SGridPanel::Slot(0, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Id", "Row:")) .TextStyle(GetTableTreeViewTooltipHeaderTextStyle()) ] + SGridPanel::Slot(1, 0) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::AsNumber(TreeNodePtr->GetRowIndex())) .TextStyle(GetTableTreeViewTooltipNormalTextStyle()) ] // Item Type: [Type] + SGridPanel::Slot(0, 1) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Type", "Item Type:")) .TextStyle(GetTableTreeViewTooltipHeaderTextStyle()) ] + SGridPanel::Slot(1, 1) .Padding(2.0f) [ SNew(STextBlock) .Text(TreeNodePtr->IsGroup() ? LOCTEXT("TT_Type_Group", "Group Node") : LOCTEXT("TT_Type_TableRow", "Table Row")) .TextStyle(GetTableTreeViewTooltipNormalTextStyle()) ] // Name: [Name] + SGridPanel::Slot(0, 2) .Padding(2.0f) [ SNew(STextBlock) .Text(LOCTEXT("TT_Name", "Name:")) .TextStyle(GetTableTreeViewTooltipHeaderTextStyle()) ] + SGridPanel::Slot(1, 2) .Padding(2.0f) [ SNew(STextBlock) .WrapTextAt(512.0f) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .Text(TreeNodePtr->GetDisplayName()) .TextStyle(GetTableTreeViewTooltipNormalTextStyle()) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Visibility(NodeTooltipVisibility) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(STextBlock) .Visibility(NodeTooltipVisibility) .WrapTextAt(1024.0f) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .Text(NodeTooltip) .TextStyle(GetTableTreeViewTooltipNormalTextStyle()) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SAssignNew(GridPanel, SGridPanel) // Values for each table column are added here. ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] ] ];
235 Объявляет — TSharedPtr<FTable> Table = TreeNodePtr->GetParentTable().Pin();
236 Если (Table.IsValid())
238   Объявляет — int32 Row = 0;
239   Перебор — for (const TSharedRef<FTableColumn>& Column : Table->GetColumns())
241     Если (!Column->IsHierarchy())
243       Объявляет — const FText Value = Column->GetValueAsTooltipText(*TreeNodePtr);
244       Если (!Value.IsEmpty())
246         Объявляет — const FText Name = FText::Format(LOCTEXT("TooltipValueFormat", "{0}:"), Column->GetTitleName());
247         Вызывает AddGridRow(GridPanel, Row, Name, Value)
253 Возвращает TableCellTooltip
```

<a id="sym-983739"></a>

## UE::Insights::STableTreeViewTooltip::AddGridRow

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/STableTreeViewTooltip.cpp, строка 258 · function

```
void UE::Insights::STableTreeViewTooltip::AddGridRow(TSharedPtr<SGridPanel> Grid,int32 & Row,const FText & Name,const FText & Value)
```

AST · строки 258–277

```
260 Операция — Grid->AddSlot(0, Row) .Padding(2.0f) [ SNew(STextBlock) .Text(Name) .TextStyle(GetTableTreeViewTooltipHeaderTextStyle()) ]
268 Операция — Grid->AddSlot(1, Row) .Padding(2.0f) [ SNew(STextBlock) .Text(Value) .TextStyle(GetTableTreeViewTooltipNormalTextStyle()) ]
276 Операция — Row++
```

<a id="sym-983740"></a>

## UE::Insights::SUntypedDiffTableTreeView::UpdateSourceTableA

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.cpp, строка 18 · function

```
void UE::Insights::SUntypedDiffTableTreeView::UpdateSourceTableA(const FString & Name,TSharedPtr<TraceServices::IUntypedTable> SourceTable)
```

AST · строки 18–27

```
20 Записывает в TableNameA значение Name
21 Записывает в SourceTableA значение SourceTable
23 Если (SourceTableA.IsValid() && SourceTableB.IsValid())
25   Вызывает RequestMergeTables()
```

<a id="sym-983741"></a>

## UE::Insights::SUntypedDiffTableTreeView::UpdateSourceTableB

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.cpp, строка 31 · function

```
void UE::Insights::SUntypedDiffTableTreeView::UpdateSourceTableB(const FString & Name,TSharedPtr<TraceServices::IUntypedTable> SourceTable)
```

AST · строки 31–40

```
33 Записывает в TableNameB значение Name
34 Записывает в SourceTableB значение SourceTable
36 Если (SourceTableA.IsValid() && SourceTableB.IsValid())
38   Вызывает RequestMergeTables()
```

<a id="sym-983742"></a>

## UE::Insights::SUntypedDiffTableTreeView::SwapTables_OnClicked

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.cpp, строка 44 · function

```
FReply UE::Insights::SUntypedDiffTableTreeView::SwapTables_OnClicked()
```

AST · строки 44–55

```
46 Вызывает Swap(TableNameA, TableNameB)
47 Вызывает Swap(SourceTableA, SourceTableB)
49 Если (SourceTableA.IsValid() && SourceTableB.IsValid())
51   Вызывает RequestMergeTables()
54 Возвращает FReply::Handled()
```

<a id="sym-983743"></a>

## UE::Insights::SUntypedDiffTableTreeView::GetSwapButtonText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.cpp, строка 59 · function

```
FText UE::Insights::SUntypedDiffTableTreeView::GetSwapButtonText() const
```

AST · строки 59–64

```
61 Объявляет — const FText CleanA = FText::FromString(FPaths::GetCleanFilename(TableNameA));
62 Объявляет — const FText CleanB = FText::FromString(FPaths::GetCleanFilename(TableNameB));
63 Возвращает FText::Format(LOCTEXT("ToolBar_SwapButtonText", "SWAP (A: {0} - B: {1})"), CleanA, CleanB)
```

<a id="sym-983744"></a>

## UE::Insights::SUntypedDiffTableTreeView::ConstructToolbar

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.cpp, строка 69 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SWidget> UE::Insights::SUntypedDiffTableTreeView::ConstructToolbar()
```

AST · строки 69–82

```
71 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .ForegroundColor(FSlateColor::UseStyle()) .HAlign(HAlign_Center) .Text(this, &SUntypedDiffTableTreeView::GetSwapButtonText) .OnClicked(this, &SUntypedDiffTableTreeView::SwapTables_OnClicked) ]
```

<a id="sym-983745"></a>

## UE::Insights::SUntypedDiffTableTreeView::RequestMergeTables

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.cpp, строка 87 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SUntypedDiffTableTreeView::RequestMergeTables()
```

AST · строки 87–114

```
89 Вызывает SetCurrentOperationNameOverride(LOCTEXT("TableDiffMessage", "Merging Tables"))
92 Если (TreeView.IsValid())
94   Вызывает TreeView->SetTreeItemsSource(&DummyGroupNodes)
95   Вызывает TreeView->RequestTreeRefresh()
98 Вызывает TraceServices::FTableMergeService::MergeTables(SourceTableA, SourceTableB, [this](TSharedPtr<TraceServices::FTableDiffCallbackParams> Params) { ClearCurrentOperationNameOverride(); if (Params->Result == TraceServices::ETableDiffResult::ESuccess) { this->UpdateSourceTable(Params->Table); } else { FName LogListingName(TEXT("Insights")); FMessageLog ReportMessageLog(LogListingName); ReportMessageLog.AddMessages(Params->Messages); ReportMessageLog.Notify(); } })
```

<a id="sym-983746"></a>

## UE::Insights::SUntypedDiffTableTreeView::RequestMergeTables::__anon8bae4b6b0102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedDiffTableTreeView.cpp, строка 100 · function

```
UE::Insights::SUntypedDiffTableTreeView::RequestMergeTables::__anon8bae4b6b0102(TSharedPtr<TraceServices::FTableDiffCallbackParams> Params)
```

Лямбда AST · строки 100–113

```
99 Захват лямбды — [this]
101 Вызывает ClearCurrentOperationNameOverride()
102 Если (Params->Result == TraceServices::ETableDiffResult::ESuccess)
104   Вызывает this->UpdateSourceTable(Params->Table)
106 Иначе
108   Объявляет — FName LogListingName(TEXT("Insights"));
109   Объявляет — FMessageLog ReportMessageLog(LogListingName);
110   Вызывает ReportMessageLog.AddMessages(Params->Messages)
111   Вызывает ReportMessageLog.Notify()
```

<a id="sym-983747"></a>

## UE::Insights::SUntypedTableTreeView::SUntypedTableTreeView

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 20 · function

```
UE::Insights::SUntypedTableTreeView::SUntypedTableTreeView()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-983748"></a>

## UE::Insights::SUntypedTableTreeView::~SUntypedTableTreeView

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 26 · function

```
UE::Insights::SUntypedTableTreeView::~SUntypedTableTreeView()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-983749"></a>

## UE::Insights::SUntypedTableTreeView::Construct

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 32 · function

```
void UE::Insights::SUntypedTableTreeView::Construct(const FArguments & InArgs,TSharedPtr<FUntypedTable> InTablePtr)
```

AST · строки 32–36

```
34 Записывает в bRunInAsyncMode значение InArgs._RunInAsyncMode
35 Вызывает ConstructWidget(InTablePtr)
```

<a id="sym-983750"></a>

## UE::Insights::SUntypedTableTreeView::Reset

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 40 · function

```
void UE::Insights::SUntypedTableTreeView::Reset()
```

Передаёт управление STableTreeView::Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает STableTreeView::Reset()
```

<a id="sym-983751"></a>

## UE::Insights::SUntypedTableTreeView::UpdateSourceTable

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 47 · function

```
void UE::Insights::SUntypedTableTreeView::UpdateSourceTable(TSharedPtr<TraceServices::IUntypedTable> SourceTable)
```

AST · строки 47–58

```
50 Объявляет — TSharedPtr<FUntypedTable> UntypedTable = StaticCastSharedPtr<FUntypedTable>(Table);
52 Если (UntypedTable->UpdateSourceTable(SourceTable))
54   Вызывает RebuildColumns()
57 Вызывает RebuildTree(true)
```

<a id="sym-983752"></a>

## UE::Insights::SUntypedTableTreeView::RebuildTree

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 62 · function

```
void UE::Insights::SUntypedTableTreeView::RebuildTree(bool bResync)
```

AST · строки 62–136

```
64 Объявляет — FStopwatch Stopwatch;
65 Вызывает Stopwatch.Start()
67 Объявляет — FStopwatch SyncStopwatch;
68 Вызывает SyncStopwatch.Start()
70 Если (bResync)
72   Вызывает TableRowNodes.Empty()
75 Объявляет — const int32 PreviousNodeCount = TableRowNodes.Num();
78 Объявляет — TSharedPtr<FUntypedTable> UntypedTable = StaticCastSharedPtr<FUntypedTable>(Table);
80 Объявляет — TSharedPtr<TraceServices::IUntypedTable> SourceTable = UntypedTable->GetSourceTable();
81 Объявляет — TSharedPtr<TraceServices::IUntypedTableReader> TableReader = UntypedTable->GetTableReader();
83 Если (SourceTable.IsValid() && TableReader.IsValid())
85   Объявляет — const int32 TotalRowCount = static_cast<int32>(SourceTable->GetRowCount());
86   Если (TotalRowCount != TableRowNodes.Num())
88     Вызывает TableRowNodes.Empty(TotalRowCount)
89     Цикл — for (int32 RowIndex = 0; RowIndex < TotalRowCount; ++RowIndex)
91       Вызывает TableReader->SetRowIndex(RowIndex)
92       Объявляет — FTableTreeNodePtr NodePtr = MakeShared<FTableTreeNode>(Table, RowIndex);
93       Вызывает TableRowNodes.Add(NodePtr)
95     Вызывает ensure(TableRowNodes.Num() == TotalRowCount)
99 Вызывает SyncStopwatch.Stop()
101 Если (bResync || TableRowNodes.Num() != PreviousNodeCount)
104   Объявляет — TArray<FTableTreeNodePtr> SelectedItems;
105   Вызывает TreeView->GetSelectedItems(SelectedItems)
107   Вызывает UpdateTree()
109   Вызывает TreeView->RebuildList()
112   Если (SelectedItems.Num() > 0)
114     Вызывает TreeView->ClearSelection()
115     Перебор — for (FTableTreeNodePtr& NodePtr : SelectedItems)
117       Записывает в NodePtr значение GetNodeByTableRowIndex(NodePtr->GetRowIndex())
119     Вызывает SelectedItems.RemoveAll([](const FTableTreeNodePtr& NodePtr) { return !NodePtr.IsValid(); })
120     Если (SelectedItems.Num() > 0)
122       Вызывает TreeView->SetItemSelection(SelectedItems, true)
123       Вызывает TreeView->RequestScrollIntoView(SelectedItems.Last())
128 Вызывает Stopwatch.Stop()
129 Объявляет — const double TotalTime = Stopwatch.GetAccumulatedTime();
130 Если (TotalTime > 0.01)
132   Объявляет — const double SyncTime = SyncStopwatch.GetAccumulatedTime();
133   Вызывает UE_LOGF(LogInsights, Log, "[Table] Tree view rebuilt in %.4fs (sync: %.4fs + update: %.4fs) --> %d rows (%d added)", TotalTime, SyncTime, TotalTime - SyncTime, TableRowNodes.Num(), TableRowNodes.Num() - PreviousNodeCount)
```

<a id="sym-983753"></a>

## UE::Insights::SUntypedTableTreeView::RebuildTree::__anon19647d520102

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 119 · function

```
UE::Insights::SUntypedTableTreeView::RebuildTree::__anon19647d520102(const FTableTreeNodePtr& NodePtr)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — []
119 Возвращает !NodePtr.IsValid()
```

<a id="sym-983754"></a>

## UE::Insights::SUntypedTableTreeView::IsRunning

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 140 · function

```
bool UE::Insights::SUntypedTableTreeView::IsRunning() const
```

AST · строки 140–143

```
142 Возвращает !CurrentOperationNameOverride.IsEmpty() || STableTreeView::IsRunning()
```

<a id="sym-983755"></a>

## UE::Insights::SUntypedTableTreeView::GetAllOperationsDuration

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 147 · function

```
double UE::Insights::SUntypedTableTreeView::GetAllOperationsDuration()
```

AST · строки 147–156

```
149 Если (!CurrentOperationNameOverride.IsEmpty())
151   Вызывает CurrentOperationStopwatch.Update()
152   Возвращает CurrentOperationStopwatch.GetAccumulatedTime()
155 Возвращает STableTreeView::GetAllOperationsDuration()
```

<a id="sym-983756"></a>

## UE::Insights::SUntypedTableTreeView::GetCurrentOperationName

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 160 · function

```
FText UE::Insights::SUntypedTableTreeView::GetCurrentOperationName() const
```

AST · строки 160–168

```
162 Если (!CurrentOperationNameOverride.IsEmpty())
164   Возвращает CurrentOperationNameOverride
167 Возвращает STableTreeView::GetCurrentOperationName()
```

<a id="sym-983757"></a>

## UE::Insights::SUntypedTableTreeView::SetCurrentOperationNameOverride

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 172 · function

```
void UE::Insights::SUntypedTableTreeView::SetCurrentOperationNameOverride(const FText & InOperationName)
```

AST · строки 172–176

```
174 Вызывает CurrentOperationStopwatch.Start()
175 Записывает в CurrentOperationNameOverride значение InOperationName
```

<a id="sym-983758"></a>

## UE::Insights::SUntypedTableTreeView::ClearCurrentOperationNameOverride

Source/Developer/TraceInsightsCore/Private/InsightsCore/Table/Widgets/SUntypedTableTreeView.cpp, строка 180 · function

```
void UE::Insights::SUntypedTableTreeView::ClearCurrentOperationNameOverride()
```

AST · строки 180–186

```
182 Вызывает CurrentOperationStopwatch.Stop()
183 Вызывает CurrentOperationStopwatch.Reset()
185 Записывает в CurrentOperationNameOverride значение FText::GetEmpty()
```

<a id="sym-983759"></a>

## IMPLEMENT_MODULE

Source/Developer/TraceInsightsCore/Private/InsightsCore/TraceInsightsCoreModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FTraceInsightsCoreModule,TraceInsightsCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-983760"></a>

## FTraceInsightsCoreModule::StartupModule

Source/Developer/TraceInsightsCore/Private/InsightsCore/TraceInsightsCoreModule.cpp, строка 12 · function

```
void FTraceInsightsCoreModule::StartupModule()
```

AST · строки 12–16

```
14 Вызывает UE::Insights::FInsightsCoreStyle::Initialize()
15 Вызывает UE::Insights::FFilterService::Initialize()
```

<a id="sym-983761"></a>

## FTraceInsightsCoreModule::ShutdownModule

Source/Developer/TraceInsightsCore/Private/InsightsCore/TraceInsightsCoreModule.cpp, строка 18 · function

```
void FTraceInsightsCoreModule::ShutdownModule()
```

AST · строки 18–22

```
20 Вызывает UE::Insights::FFilterService::Shutdown()
21 Вызывает UE::Insights::FInsightsCoreStyle::Shutdown()
```

<a id="sym-983762"></a>

## FTraceInsightsCoreModule::~FTraceInsightsCoreModule

Source/Developer/TraceInsightsCore/Private/InsightsCore/TraceInsightsCoreModule.h, строка 10 · prototype

```
FTraceInsightsCoreModule::~FTraceInsightsCoreModule()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983763"></a>

## FTraceInsightsCoreModule::StartupModule

Source/Developer/TraceInsightsCore/Private/InsightsCore/TraceInsightsCoreModule.h, строка 12 · prototype

```
void FTraceInsightsCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0984.md#sym-983760)

<a id="sym-983764"></a>

## FTraceInsightsCoreModule::ShutdownModule

Source/Developer/TraceInsightsCore/Private/InsightsCore/TraceInsightsCoreModule.h, строка 13 · prototype

```
void FTraceInsightsCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0984.md#sym-983761)

<a id="sym-983765"></a>

## UE::Insights::FObservableSegmentArrayPointer::HandleArrayChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 20 · function

```
void UE::Insights::FObservableSegmentArrayPointer::HandleArrayChanged(typename::UE::Slate::Containers::TObservableArray<FObservableSegmentArrayPointer::SegmentType>::ObservableArrayChangedArgsType Args)
```

AST · строки 20–26

```
22 Если (TSharedPtr<WidgetType> GraphWidgetOwnerPin = GraphWidgetOwner.Pin())
24   Вызывает GraphWidgetOwnerPin->RequestGraphRefresh()
```

<a id="sym-983766"></a>

## UE::Insights::FSharedObservableSegmentArray::HandleArrayChanged

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 30 · function

```
void UE::Insights::FSharedObservableSegmentArray::HandleArrayChanged(typename::UE::Slate::Containers::TObservableArray<FSharedObservableSegmentArray::SegmentType>::ObservableArrayChangedArgsType Args)
```

AST · строки 30–36

```
32 Если (TSharedPtr<SSegmentedBarGraph> GraphWidgetOwnerPin = GraphWidgetOwner.Pin())
34   Вызывает GraphWidgetOwnerPin->RequestGraphRefresh()
```

<a id="sym-983767"></a>

## UE::Insights::SSegmentedBarGraph::SSegmentedBarGraph

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 42 · function

```
UE::Insights::SSegmentedBarGraph::SSegmentedBarGraph()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-983768"></a>

## UE::Insights::SSegmentedBarGraph::~SSegmentedBarGraph

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 48 · function

```
UE::Insights::SSegmentedBarGraph::~SSegmentedBarGraph()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-983769"></a>

## UE::Insights::SSegmentedBarGraph::Construct

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 55 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SSegmentedBarGraph::Construct(const FArguments & InArgs)
```

AST · строки 55–71

```
57 Вызывает this->SetSegmentsSource(InArgs.MakeSegmentsSource(this->SharedThis(this)))
59 Операция — ChildSlot [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FSlateColor(EStyleColor::Background)) [ SAssignNew(HorizontalBox, SHorizontalBox) ] ]
70 Вызывает RequestGraphRefresh()
```

<a id="sym-983770"></a>

## UE::Insights::SSegmentedBarGraph::RequestGraphRefresh

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 76 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SSegmentedBarGraph::RequestGraphRefresh()
```

AST · строки 76–90

```
78 Если (HorizontalBox.IsValid())
80   Вызывает HorizontalBox->ClearChildren()
82   Объявляет — TArrayView<const TSharedPtr<IBarGraphSegment>> Segments = GetSegments();
83   Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Segments.Num(); ++SegmentIndex)
85     Вызывает AddHorizontalSegment(HorizontalBox.ToSharedRef(), SegmentIndex)
88   Вызывает HorizontalBox->Invalidate(EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-983771"></a>

## UE::Insights::SSegmentedBarGraph::AddHorizontalSegment

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 95 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SSegmentedBarGraph::AddHorizontalSegment(TSharedRef<SHorizontalBox> Box,int32 SegmentIndex)
```

AST · строки 95–120

```
97 Операция — Box->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(1.0f, 1.0f)) .FillWidth(TAttribute<float>::CreateSP(this, &SSegmentedBarGraph::GetSegmentSize, SegmentIndex)) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SSegmentedBarGraph::GetSegmentColor, SegmentIndex) .ToolTipText(this, &SSegmentedBarGraph::GetSegmentToolTipText, SegmentIndex) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Margin(FMargin(2.0f, 0.0f)) .ColorAndOpacity(this, &SSegmentedBarGraph::GetSegmentTextColor, SegmentIndex) .Text(this, &SSegmentedBarGraph::GetSegmentText, SegmentIndex) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] ]
```

<a id="sym-983772"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentSize

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 125 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION float UE::Insights::SSegmentedBarGraph::GetSegmentSize(int32 SegmentIndex) const
```

AST · строки 125–133

```
127 Объявляет — TArrayView<const TSharedPtr<IBarGraphSegment>> Segments = GetSegments();
128 Если (SegmentIndex < 0 || SegmentIndex >= Segments.Num())
130   Возвращает 0
132 Возвращает static_cast<float>(Segments[SegmentIndex]->GetSize())
```

<a id="sym-983773"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 137 · function

```
FText UE::Insights::SSegmentedBarGraph::GetSegmentText(int32 SegmentIndex) const
```

AST · строки 137–145

```
139 Объявляет — TArrayView<const TSharedPtr<IBarGraphSegment>> Segments = GetSegments();
140 Если (SegmentIndex < 0 || SegmentIndex >= Segments.Num())
142   Возвращает FText::GetEmpty()
144 Возвращает Segments[SegmentIndex]->GetText()
```

<a id="sym-983774"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentToolTipText

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 149 · function

```
FText UE::Insights::SSegmentedBarGraph::GetSegmentToolTipText(int32 SegmentIndex) const
```

AST · строки 149–157

```
151 Объявляет — TArrayView<const TSharedPtr<IBarGraphSegment>> Segments = GetSegments();
152 Если (SegmentIndex < 0 || SegmentIndex >= Segments.Num())
154   Возвращает FText::GetEmpty()
156 Возвращает Segments[SegmentIndex]->GetToolTipText()
```

<a id="sym-983775"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentColor

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 161 · function

```
FSlateColor UE::Insights::SSegmentedBarGraph::GetSegmentColor(int32 SegmentIndex) const
```

AST · строки 161–170

```
163 Объявляет — TArrayView<const TSharedPtr<IBarGraphSegment>> Segments = GetSegments();
164 Если (SegmentIndex < 0 || SegmentIndex >= Segments.Num())
166   Объявляет — FLinearColor Color(0.75f, 0.75f, 0.75f, 1.0f);
167   Возвращает FSlateColor(Color)
169 Возвращает FSlateColor(Segments[SegmentIndex]->GetColor())
```

<a id="sym-983776"></a>

## UE::Insights::SSegmentedBarGraph::GetSegmentTextColor

Source/Developer/TraceInsightsCore/Private/InsightsCore/Widgets/SSegmentedBarGraph.cpp, строка 174 · function

```
FSlateColor UE::Insights::SSegmentedBarGraph::GetSegmentTextColor(int32 SegmentIndex) const
```

AST · строки 174–183

```
176 Объявляет — TArrayView<const TSharedPtr<IBarGraphSegment>> Segments = GetSegments();
177 Если (SegmentIndex < 0 || SegmentIndex >= Segments.Num())
179   Объявляет — FLinearColor Color(0.0f, 0.0f, 0.0f, 1.0f);
180   Возвращает FSlateColor(Color)
182 Возвращает FSlateColor(Segments[SegmentIndex]->GetTextColor())
```

<a id="sym-983777"></a>

## UE::Insights::IAsyncOperationProgress::CancelCurrentAsyncOp

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/AsyncOperationProgress.h, строка 15 · prototype

```
void UE::Insights::IAsyncOperationProgress::CancelCurrentAsyncOp()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983778"></a>

## UE::Insights::IAsyncOperationProgress::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/AsyncOperationProgress.h, строка 16 · prototype

```
void UE::Insights::IAsyncOperationProgress::Reset()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983779"></a>

## UE::Insights::IAsyncOperationProgress::ShouldCancelAsyncOp

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/AsyncOperationProgress.h, строка 17 · prototype

```
bool UE::Insights::IAsyncOperationProgress::ShouldCancelAsyncOp() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983780"></a>

## UE::Insights::FAsyncOperationProgress::CancelCurrentAsyncOp

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/AsyncOperationProgress.h, строка 23 · function

```
void UE::Insights::FAsyncOperationProgress::CancelCurrentAsyncOp()
```

Передаёт управление bCancelCurrentAsyncOp.store с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает bCancelCurrentAsyncOp.store(true)
```

<a id="sym-983781"></a>

## UE::Insights::FAsyncOperationProgress::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/AsyncOperationProgress.h, строка 24 · function

```
void UE::Insights::FAsyncOperationProgress::Reset()
```

Передаёт управление bCancelCurrentAsyncOp.store с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает bCancelCurrentAsyncOp.store(false)
```

<a id="sym-983782"></a>

## UE::Insights::FAsyncOperationProgress::ShouldCancelAsyncOp

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/AsyncOperationProgress.h, строка 25 · function

```
bool UE::Insights::FAsyncOperationProgress::ShouldCancelAsyncOp() const
```

Возвращает результат bCancelCurrentAsyncOp.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает bCancelCurrentAsyncOp.load()
```

<a id="sym-983783"></a>

## UE::Insights::FAvailabilityCheck::Tick

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/AvailabilityCheck.h, строка 19 · prototype

```
UE_API bool UE::Insights::FAvailabilityCheck::Tick()
```

[Разбор связанной реализации](symbols-0984.md#sym-983241)

Комментарий исходника

```
Returns true if managers are allowed to do (slow) availability check during this tick.
```

<a id="sym-983784"></a>

## UE::Insights::FAvailabilityCheck::Disable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/AvailabilityCheck.h, строка 22 · prototype

```
UE_API void UE::Insights::FAvailabilityCheck::Disable()
```

[Разбор связанной реализации](symbols-0984.md#sym-983242)

Комментарий исходника

```
Disables the "availability check" (i.e. Tick() calls will return false when disabled).
```

<a id="sym-983785"></a>

## UE::Insights::FAvailabilityCheck::Enable

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/AvailabilityCheck.h, строка 25 · prototype

```
UE_API void UE::Insights::FAvailabilityCheck::Enable(double InWaitTime)
```

[Разбор связанной реализации](symbols-0984.md#sym-983243)

Комментарий исходника

```
Enables the "availability check" with a specified initial delay.
```

<a id="sym-983786"></a>

## UE::Insights::TFixedCircularBuffer::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/FixedCircularBuffer.h, строка 17 · function

```
void UE::Insights::TFixedCircularBuffer::Reset()
```

AST · строки 17–21

```
19 Записывает в BufferStartOffset значение 0
20 Записывает в BufferLength значение 0
```

<a id="sym-983787"></a>

## UE::Insights::TFixedCircularBuffer::AddValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/FixedCircularBuffer.h, строка 23 · function

```
void UE::Insights::TFixedCircularBuffer::AddValue(const T Value)
```

AST · строки 23–35

```
25 Записывает в Buffer[BufferStartOffset] значение Value
26 Операция — BufferStartOffset++
27 Если (BufferStartOffset == Size)
29   Записывает в BufferStartOffset значение 0
31 Если (BufferLength < Size)
33   Операция — BufferLength++
```

<a id="sym-983788"></a>

## UE::Insights::TFixedCircularBuffer::GetValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/FixedCircularBuffer.h, строка 37 · function

```
const T UE::Insights::TFixedCircularBuffer::GetValue(const int32 RecentIndex) const
```

AST · строки 37–40

```
39 Возвращает Buffer[(BufferStartOffset + Size - RecentIndex - 1) % Size]
```

<a id="sym-983789"></a>

## UE::Insights::TFixedCircularBuffer::ComputeAverage

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/FixedCircularBuffer.h, строка 42 · function

```
const T UE::Insights::TFixedCircularBuffer::ComputeAverage() const
```

AST · строки 42–54

```
44 Если (BufferLength == 0)
46   Возвращает 0
48 Объявляет — T Total = 0;
49 Цикл — for (int32 RecentIndex = 0; RecentIndex < BufferLength; ++RecentIndex)
51   Обновляет Total операцией += с Buffer[(BufferStartOffset + Size - RecentIndex - 1) % Size]
53 Возвращает Total / BufferLength
```

<a id="sym-983790"></a>

## UE::Insights::IAsyncOperationStatusProvider::IsRunning

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/IAsyncOperationStatusProvider.h, строка 15 · prototype

```
bool UE::Insights::IAsyncOperationStatusProvider::IsRunning() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983791"></a>

## UE::Insights::IAsyncOperationStatusProvider::GetAllOperationsDuration

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/IAsyncOperationStatusProvider.h, строка 17 · prototype

```
double UE::Insights::IAsyncOperationStatusProvider::GetAllOperationsDuration()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983792"></a>

## UE::Insights::IAsyncOperationStatusProvider::GetCurrentOperationDuration

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/IAsyncOperationStatusProvider.h, строка 18 · prototype

```
double UE::Insights::IAsyncOperationStatusProvider::GetCurrentOperationDuration()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983793"></a>

## UE::Insights::IAsyncOperationStatusProvider::GetOperationCount

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/IAsyncOperationStatusProvider.h, строка 19 · prototype

```
uint32 UE::Insights::IAsyncOperationStatusProvider::GetOperationCount() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983794"></a>

## UE::Insights::IAsyncOperationStatusProvider::GetCurrentOperationName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/IAsyncOperationStatusProvider.h, строка 21 · prototype

```
FText UE::Insights::IAsyncOperationStatusProvider::GetCurrentOperationName() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983795"></a>

## UE::Insights::FInsightsCoreStyle::Initialize

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 24 · prototype

```
void UE::Insights::FInsightsCoreStyle::Initialize()
```

[Разбор связанной реализации](symbols-0984.md#sym-983245)

<a id="sym-983796"></a>

## UE::Insights::FInsightsCoreStyle::Shutdown

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 25 · prototype

```
void UE::Insights::FInsightsCoreStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0984.md#sym-983247)

<a id="sym-983797"></a>

## UE::Insights::FInsightsCoreStyle::GetStyleSetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 27 · prototype

```
FName UE::Insights::FInsightsCoreStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0984.md#sym-983248)

<a id="sym-983798"></a>

## UE::Insights::FInsightsCoreStyle::Get

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 28 · prototype

```
const ISlateStyle & UE::Insights::FInsightsCoreStyle::Get()
```

[Разбор связанной реализации](symbols-0984.md#sym-983244)

<a id="sym-983799"></a>

## UE::Insights::FInsightsCoreStyle::GetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 30 · function

```
const FLinearColor & UE::Insights::FInsightsCoreStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleInstance->GetColor с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–33

```
32 Возвращает StyleInstance->GetColor(PropertyName, Specifier)
```

<a id="sym-983800"></a>

## UE::Insights::FInsightsCoreStyle::GetBrush

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 35 · function

```
const FSlateBrush * UE::Insights::FInsightsCoreStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает StyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-983801"></a>

## UE::Insights::FInsightsCoreStyle::GetOutlineBrush

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 40 · function

```
const FSlateBrush * UE::Insights::FInsightsCoreStyle::GetOutlineBrush(EHorizontalAlignment HAlign)
```

AST · строки 40–54

```
42 Если (HAlign == HAlign_Left)
44   Возвращает StyleInstance->GetBrush("Border.L")
46 Иначе
46   Если (HAlign == HAlign_Right)
48     Возвращает StyleInstance->GetBrush("Border.R")
50   Иначе
52     Возвращает StyleInstance->GetBrush("Border.TB")
```

<a id="sym-983802"></a>

## UE::Insights::FInsightsCoreStyle::FStyle::FStyle

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 59 · prototype

```
UE_API UE::Insights::FInsightsCoreStyle::FStyle::FStyle(const FName & InStyleSetName)
```

[Разбор связанной реализации](symbols-0984.md#sym-983249)

<a id="sym-983803"></a>

## UE::Insights::FInsightsCoreStyle::FStyle::Initialize

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 61 · prototype

```
UE_API void UE::Insights::FInsightsCoreStyle::FStyle::Initialize()
```

[Разбор связанной реализации](symbols-0984.md#sym-983251)

<a id="sym-983804"></a>

## UE::Insights::FInsightsCoreStyle::FStyle::SyncParentStyles

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 63 · prototype

```
UE_API void UE::Insights::FInsightsCoreStyle::FStyle::SyncParentStyles()
```

[Разбор связанной реализации](symbols-0984.md#sym-983250)

<a id="sym-983805"></a>

## UE::Insights::FInsightsCoreStyle::Create

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/InsightsCoreStyle.h, строка 76 · prototype

```
TSharedRef<FInsightsCoreStyle::FStyle> UE::Insights::FInsightsCoreStyle::Create()
```

[Разбор связанной реализации](symbols-0984.md#sym-983246)

<a id="sym-983806"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Log.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInsights,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-983807"></a>

## UE::Insights::FMessageDialogUtils::ShowChoiceDialog

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MessageDialogUtils.h, строка 25 · prototype

```
UE_API EDialogResponse UE::Insights::FMessageDialogUtils::ShowChoiceDialog(const FText & Title,const FText & Content)
```

[Разбор связанной реализации](symbols-0984.md#sym-983254)

<a id="sym-983808"></a>

## UE::Insights::FMiscUtils::OpenUnrealInsights

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 28 · prototype

```
UE_API bool UE::Insights::FMiscUtils::OpenUnrealInsights(const TCHAR * InCmdLine=nullptr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983255)

Комментарий исходника

```
Starts a new Unreal Insights instance.
@param InCmdLine - The command line passed to the new UnrealInsights.exe process
@returns true if UnrealInsights process is created successfully.
```

<a id="sym-983809"></a>

## UE::Insights::FVersionWidget::FVersionWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 44 · function

```
UE::Insights::FVersionWidget::FVersionWidget()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-983810"></a>

## UE::Insights::FVersionWidget::~FVersionWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 45 · prototype

```
UE::Insights::FVersionWidget::~FVersionWidget()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983811"></a>

## UE::Insights::FVersionWidget::GetWidgetText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 47 · prototype

```
UE_API FText UE::Insights::FVersionWidget::GetWidgetText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983256)

<a id="sym-983812"></a>

## UE::Insights::FVersionWidget::GetColor

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 48 · prototype

```
UE_API FSlateColor UE::Insights::FVersionWidget::GetColor() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983257)

<a id="sym-983813"></a>

## UE::Insights::FVersionWidget::OnDoubleClicked

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 49 · prototype

```
UE_API FReply UE::Insights::FVersionWidget::OnDoubleClicked(const FGeometry &,const FPointerEvent &)
```

[Разбор связанной реализации](symbols-0984.md#sym-983258)

<a id="sym-983814"></a>

## UE::Insights::FVersionWidget::CreateWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 50 · prototype

```
UE_API TSharedRef<SWidget> UE::Insights::FVersionWidget::CreateWidget()
```

[Разбор связанной реализации](symbols-0984.md#sym-983259)

<a id="sym-983815"></a>

## UE::Insights::FVersionWidget::GetDisplayMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 52 · function

```
EDisplayMode UE::Insights::FVersionWidget::GetDisplayMode() const
```

AST · строки 52–55

```
54 Возвращает DisplayMode
```

<a id="sym-983816"></a>

## UE::Insights::FVersionWidget::SetDisplayMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 56 · function

```
void UE::Insights::FVersionWidget::SetDisplayMode(EDisplayMode InDisplayMode)
```

Выполняет присваивание DisplayMode из InDisplayMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в DisplayMode значение InDisplayMode
```

<a id="sym-983817"></a>

## UE::Insights::FVersionWidget::NextDisplayMode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/MiscUtils.h, строка 60 · function

```
void UE::Insights::FVersionWidget::NextDisplayMode()
```

AST · строки 60–63

```
62 Записывает в DisplayMode значение EDisplayMode((int32(DisplayMode) + 1) % int32(EDisplayMode::Count))
```

<a id="sym-983818"></a>

## UE::Insights::FDrawContext::FDrawContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 35 · function

```
UE::Insights::FDrawContext::FDrawContext(const FGeometry & InGeometry,const FSlateRect & InCullingRect,const FWidgetStyle & InWidgetStyle,const ESlateDrawEffect InDrawEffects,FSlateWindowElementList & InOutElementList,int32 & InOutLayerId)
```

AST · строки 35–49

```
42 Инициализирует — : Geometry(InGeometry) , CullingRect(InCullingRect) , WidgetStyle(InWidgetStyle) , DrawEffects(InDrawEffects) , ElementList(InOutElementList) , LayerId(InOutLayerId)
48 Пустое тело функции.
```

<a id="sym-983819"></a>

## UE::Insights::FDrawContext::FDrawContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 54 · prototype

```
UE::Insights::FDrawContext::FDrawContext(const FDrawContext &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-983820"></a>

## UE::Insights::FDrawContext::operator =

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 55 · prototype

```
FDrawContext & UE::Insights::FDrawContext::operator =(const FDrawContext &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-983821"></a>

## UE::Insights::FDrawContext::FDrawContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 60 · prototype

```
UE::Insights::FDrawContext::FDrawContext(FDrawContextOld &)
```

[Разбор связанной реализации](symbols-0984.md#sym-983841)

<a id="sym-983822"></a>

## UE::Insights::FDrawContext::operator =

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 61 · prototype

```
FDrawContext & UE::Insights::FDrawContext::operator =(FDrawContextOld &)
```

[Разбор связанной реализации](symbols-0984.md#sym-983842)

<a id="sym-983823"></a>

## UE::Insights::FDrawContext::operator FDrawContextOld&

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 62 · prototype

```
UE::Insights::FDrawContext::operator FDrawContextOld&()
```

[Разбор связанной реализации](symbols-0984.md#sym-983843)

<a id="sym-983824"></a>

## UE::Insights::FDrawContext::DrawBox

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 66 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UE::Insights::FDrawContext::DrawBox(const float X,const float Y,const float W,const float H,const FSlateBrush * Brush,const FLinearColor & Color) const
```

AST · строки 66–69

```
68 Вызывает FSlateDrawElement::MakeBox(ElementList, LayerId, MAKE_PAINT_GEOMETRY_RC(Geometry, X, Y, W, H), Brush, DrawEffects, Color)
```

<a id="sym-983825"></a>

## UE::Insights::FDrawContext::DrawBox

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 71 · function

```
void UE::Insights::FDrawContext::DrawBox(const int32 InLayer,const float X,const float Y,const float W,const float H,const FSlateBrush * Brush,const FLinearColor & Color) const
```

AST · строки 71–74

```
73 Вызывает FSlateDrawElement::MakeBox(ElementList, InLayer, MAKE_PAINT_GEOMETRY_RC(Geometry, X, Y, W, H), Brush, DrawEffects, Color)
```

<a id="sym-983826"></a>

## UE::Insights::FDrawContext::DrawRotatedBox

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 76 · function

```
void UE::Insights::FDrawContext::DrawRotatedBox(const float X,const float Y,const float W,const float H,const FSlateBrush * Brush,const FLinearColor & Color,float Angle,TOptional<FVector2D> RotationPoint) const
```

AST · строки 76–79

```
78 Вызывает FSlateDrawElement::MakeRotatedBox(ElementList, LayerId, MAKE_PAINT_GEOMETRY_RC(Geometry, X, Y, W, H), Brush, DrawEffects, Angle, RotationPoint, FSlateDrawElement::RelativeToElement, Color)
```

<a id="sym-983827"></a>

## UE::Insights::FDrawContext::DrawText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 81 · function

```
void UE::Insights::FDrawContext::DrawText(const float X,const float Y,const FString & Text,const FSlateFontInfo & Font,const FLinearColor & Color) const
```

AST · строки 81–84

```
83 Вызывает FSlateDrawElement::MakeText(ElementList, LayerId, MAKE_PAINT_GEOMETRY_PT(Geometry, X, Y), Text, Font, DrawEffects, Color)
```

<a id="sym-983828"></a>

## UE::Insights::FDrawContext::DrawText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 86 · function

```
void UE::Insights::FDrawContext::DrawText(const int32 InLayer,const float X,const float Y,const FString & Text,const FSlateFontInfo & Font,const FLinearColor & Color) const
```

AST · строки 86–89

```
88 Вызывает FSlateDrawElement::MakeText(ElementList, InLayer, MAKE_PAINT_GEOMETRY_PT(Geometry, X, Y), Text, Font, DrawEffects, Color)
```

<a id="sym-983829"></a>

## UE::Insights::FDrawContext::DrawText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 91 · function

```
void UE::Insights::FDrawContext::DrawText(const float X,const float Y,const FString & Text,const int32 StartIndex,const int32 EndIndex,const FSlateFontInfo & Font,const FLinearColor & Color) const
```

AST · строки 91–94

```
93 Вызывает FSlateDrawElement::MakeText(ElementList, LayerId, MAKE_PAINT_GEOMETRY_PT(Geometry, X, Y), Text, StartIndex, EndIndex, Font, DrawEffects, Color)
```

<a id="sym-983830"></a>

## UE::Insights::FDrawContext::DrawText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 96 · function

```
void UE::Insights::FDrawContext::DrawText(const int32 InLayer,const float X,const float Y,const FString & Text,const int32 StartIndex,const int32 EndIndex,const FSlateFontInfo & Font,const FLinearColor & Color) const
```

AST · строки 96–99

```
98 Вызывает FSlateDrawElement::MakeText(ElementList, InLayer, MAKE_PAINT_GEOMETRY_PT(Geometry, X, Y), Text, StartIndex, EndIndex, Font, DrawEffects, Color)
```

<a id="sym-983831"></a>

## UE::Insights::FDrawContext::DrawTextAligned

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 101 · function

```
void UE::Insights::FDrawContext::DrawTextAligned(EHorizontalAlignment HAlign,const float X,const float Y,const FString & Text,const FSlateFontInfo & Font,const FLinearColor & Color) const
```

AST · строки 101–119

```
103 Объявляет — float TextX = X;
104 Если (HAlign == HAlign_Right || HAlign == HAlign_Center)
106   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
107   Объявляет — const float FontScale = Geometry.Scale;
108   Объявляет — const float TextWidth = static_cast<float>(FontMeasureService->Measure(Text, Font, FontScale).X / FontScale);
109   Если (HAlign == HAlign_Right)
111     Обновляет TextX операцией -= с TextWidth
113   Иначе
115     Обновляет TextX операцией -= с TextWidth / 2
118 Вызывает FSlateDrawElement::MakeText(ElementList, LayerId, MAKE_PAINT_GEOMETRY_PT(Geometry, TextX, Y), Text, Font, DrawEffects, Color)
```

<a id="sym-983832"></a>

## UE::Insights::FDrawContext::DrawSpline

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 121 · function

```
void UE::Insights::FDrawContext::DrawSpline(uint32 InLayer,const float X,const float Y,const FVector2D & InStart,const FVector2D & InStartDir,const FVector2D & InEnd,const FVector2D & InEndDir,float InThickness=0.0f,const FLinearColor & InTint=FLinearColor::White) const
```

AST · строки 121–124

```
123 Вызывает FSlateDrawElement::MakeSpline(ElementList, InLayer, MAKE_PAINT_GEOMETRY_PT(Geometry, X, Y), InStart, InStartDir, InEnd, InEndDir, InThickness, DrawEffects, InTint)
```

<a id="sym-983833"></a>

## UE::Insights::FDrawContext::DrawLines

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 126 · function

```
void UE::Insights::FDrawContext::DrawLines(uint32 InLayer,const float X,const float Y,const TArray<FVector2D> & Points,const FLinearColor & InTint=FLinearColor::White,bool bAntialias=true,float Thickness=1.0f) const
```

AST · строки 126–129

```
128 Вызывает FSlateDrawElement::MakeLines(ElementList, InLayer, MAKE_PAINT_GEOMETRY_PT(Geometry, X, Y), Points, DrawEffects, InTint, bAntialias, Thickness)
```

<a id="sym-983834"></a>

## FDrawContext::FDrawContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 149 · function

```
FDrawContext::FDrawContext(const FGeometry & InGeometry,const FSlateRect & InCullingRect,const FWidgetStyle & InWidgetStyle,const ESlateDrawEffect InDrawEffects,FSlateWindowElementList & InOutElementList,int32 & InOutLayerId)
```

AST · строки 149–158

```
156 Инициализирует — : UE::Insights::FDrawContext(InGeometry, InCullingRect, InWidgetStyle, InDrawEffects, InOutElementList, InOutLayerId)
157 Пустое тело функции.
```

<a id="sym-983835"></a>

## FDrawContext::FDrawContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 163 · prototype

```
FDrawContext::FDrawContext(const FDrawContext &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-983836"></a>

## FDrawContext::operator =

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 164 · prototype

```
FDrawContext & FDrawContext::operator =(const FDrawContext &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-983837"></a>

## FDrawContext::FDrawContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 166 · function

```
FDrawContext::FDrawContext(UE::Insights::FDrawContext & Other)
```

AST · строки 166–169

```
167 Инициализирует — : UE::Insights::FDrawContext(Other.Geometry, Other.CullingRect, Other.WidgetStyle, Other.DrawEffects, Other.ElementList, Other.LayerId)
168 Пустое тело функции.
```

<a id="sym-983838"></a>

## FDrawContext::operator =

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 171 · function

```
FDrawContext & FDrawContext::operator =(UE::Insights::FDrawContext & Other)
```

Границы Ctags · строки 171–175

```
173 Операция — new (this) FDrawContext(Other.Geometry, Other.CullingRect, Other.WidgetStyle, Other.DrawEffects, Other.ElementList, Other.LayerId)
174 Возвращает *this
```

<a id="sym-983839"></a>

## FDrawContext::operator ()

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 177 · function

```
FDrawContext & FDrawContext::operator ()(UE::Insights::FDrawContext & Other)
```

Границы Ctags · строки 177–180

```
179 Возвращает *reinterpret_cast<FDrawContext*>(&Other)
```

<a id="sym-983840"></a>

## FDrawContext::DrawLines

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 182 · function

```
void FDrawContext::DrawLines(uint32 InLayer,const float X,const float Y,const TArray<FVector2D> & Points,ESlateDrawEffect InDrawEffects=ESlateDrawEffect::None,const FLinearColor & InTint=FLinearColor::White,bool bAntialias=true,float Thickness=1.0f) const
```

AST · строки 182–185

```
184 Вызывает FSlateDrawElement::MakeLines(ElementList, InLayer, MAKE_PAINT_GEOMETRY_PT(Geometry, X, Y), Points, InDrawEffects, InTint, bAntialias, Thickness)
```

<a id="sym-983841"></a>

## UE::Insights::FDrawContext::FDrawContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 192 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Insights::FDrawContext::FDrawContext(FDrawContextOld & Other)
```

AST · строки 192–195

```
193 Инициализирует — : FDrawContext(Other.Geometry, Other.CullingRect, Other.WidgetStyle, Other.DrawEffects, Other.ElementList, Other.LayerId)
194 Пустое тело функции.
```

<a id="sym-983842"></a>

## UE::Insights::FDrawContext::operator =

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 197 · function

```
FDrawContext & UE::Insights::FDrawContext::operator =(FDrawContextOld & Other)
```

Границы Ctags · строки 197–201

```
199 Операция — new (this) FDrawContext(Other.Geometry, Other.CullingRect, Other.WidgetStyle, Other.DrawEffects, Other.ElementList, Other.LayerId)
200 Возвращает *this
```

<a id="sym-983843"></a>

## UE::Insights::FDrawContext::operator FDrawContextOld&

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/PaintUtils.h, строка 203 · function

```
UE::Insights::FDrawContext::operator FDrawContextOld&()
```

Границы Ctags · строки 203–206

```
205 Возвращает *reinterpret_cast<FDrawContextOld*>(this)
```

<a id="sym-983844"></a>

## UE::Insights::FStopwatch::Start

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Stopwatch.h, строка 19 · function

```
void UE::Insights::FStopwatch::Start()
```

AST · строки 19–26

```
21 Если (!bIsStarted)
23   Записывает в bIsStarted значение true
24   Записывает в StartTime значение FPlatformTime::Cycles64()
```

<a id="sym-983845"></a>

## UE::Insights::FStopwatch::Stop

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Stopwatch.h, строка 28 · function

```
void UE::Insights::FStopwatch::Stop()
```

AST · строки 28–35

```
30 Если (bIsStarted)
32   Записывает в bIsStarted значение false
33   Обновляет AccumulatedTime операцией += с FPlatformTime::Cycles64() - StartTime
```

<a id="sym-983846"></a>

## UE::Insights::FStopwatch::Update

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Stopwatch.h, строка 37 · function

```
void UE::Insights::FStopwatch::Update()
```

AST · строки 37–45

```
39 Если (bIsStarted)
41   Объявляет — uint64 CrtTime = FPlatformTime::Cycles64();
42   Обновляет AccumulatedTime операцией += с CrtTime - StartTime
43   Записывает в StartTime значение CrtTime
```

<a id="sym-983847"></a>

## UE::Insights::FStopwatch::Restart

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Stopwatch.h, строка 47 · function

```
void UE::Insights::FStopwatch::Restart()
```

AST · строки 47–52

```
49 Записывает в AccumulatedTime значение 0
50 Записывает в bIsStarted значение true
51 Записывает в StartTime значение FPlatformTime::Cycles64()
```

<a id="sym-983848"></a>

## UE::Insights::FStopwatch::Reset

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Stopwatch.h, строка 54 · function

```
void UE::Insights::FStopwatch::Reset()
```

AST · строки 54–59

```
56 Записывает в AccumulatedTime значение 0
57 Записывает в StartTime значение 0
58 Записывает в bIsStarted значение false
```

<a id="sym-983849"></a>

## UE::Insights::FStopwatch::GetAccumulatedTime

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Stopwatch.h, строка 61 · function

```
double UE::Insights::FStopwatch::GetAccumulatedTime() const
```

Возвращает результат FStopwatch::Cycles64ToSeconds с аргументами AccumulatedTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FStopwatch::Cycles64ToSeconds(AccumulatedTime)
```

<a id="sym-983850"></a>

## UE::Insights::FStopwatch::GetAccumulatedTimeMs

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Stopwatch.h, строка 66 · function

```
uint64 UE::Insights::FStopwatch::GetAccumulatedTimeMs() const
```

Возвращает результат FStopwatch::Cycles64ToMilliseconds с аргументами AccumulatedTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FStopwatch::Cycles64ToMilliseconds(AccumulatedTime)
```

<a id="sym-983851"></a>

## UE::Insights::FStopwatch::Cycles64ToSeconds

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Stopwatch.h, строка 71 · function

```
double UE::Insights::FStopwatch::Cycles64ToSeconds(const uint64 Cycles64)
```

AST · строки 71–74

```
73 Возвращает static_cast<double>(Cycles64) * FPlatformTime::GetSecondsPerCycle64()
```

<a id="sym-983852"></a>

## UE::Insights::FStopwatch::Cycles64ToMilliseconds

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/Stopwatch.h, строка 76 · function

```
uint64 UE::Insights::FStopwatch::Cycles64ToMilliseconds(const uint64 Cycles64)
```

AST · строки 76–80

```
78 Объявляет — const double Milliseconds = FMath::RoundToDouble(static_cast<double>(Cycles64 * 1000) * FPlatformTime::GetSecondsPerCycle64());
79 Возвращает static_cast<uint64>(Milliseconds)
```

<a id="sym-983853"></a>

## UE::Insights::FormatTimeValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 68 · prototype

```
FString UE::Insights::FormatTimeValue(const double Duration,const int32 NumDigits=2)
```

[Разбор связанной реализации](symbols-0984.md#sym-983260)

<a id="sym-983854"></a>

## UE::Insights::FormatTimeAuto

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 69 · prototype

```
FString UE::Insights::FormatTimeAuto(const double Duration,const int32 NumDigits=2)
```

[Разбор связанной реализации](symbols-0984.md#sym-983261)

<a id="sym-983855"></a>

## UE::Insights::FormatTimeMs

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 70 · prototype

```
FString UE::Insights::FormatTimeMs(const double Duration,const int32 NumDigits=3,bool bAddTimeUnit=false)
```

[Разбор связанной реализации](symbols-0984.md#sym-983262)

<a id="sym-983856"></a>

## UE::Insights::FormatTime

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 71 · prototype

```
FString UE::Insights::FormatTime(const double Time,const double Precision=0.0)
```

[Разбор связанной реализации](symbols-0984.md#sym-983263)

<a id="sym-983857"></a>

## UE::Insights::FormatTimeHMS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 72 · prototype

```
FString UE::Insights::FormatTimeHMS(const double Time,const double Precision=0.0)
```

[Разбор связанной реализации](symbols-0984.md#sym-983264)

<a id="sym-983858"></a>

## UE::Insights::SplitTime

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 73 · prototype

```
void UE::Insights::SplitTime(const double Time,FTimeSplit & OutTimeSplit)
```

[Разбор связанной реализации](symbols-0984.md#sym-983265)

<a id="sym-983859"></a>

## UE::Insights::FormatTimeSplit

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 74 · prototype

```
FString UE::Insights::FormatTimeSplit(const FTimeSplit & TimeSplit,const double Precision=0.0)
```

[Разбор связанной реализации](symbols-0984.md#sym-983266)

<a id="sym-983860"></a>

## UE::Insights::FormatTimeSplit

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 75 · prototype

```
FString UE::Insights::FormatTimeSplit(const double Time,const double Precision=0.0)
```

[Разбор связанной реализации](symbols-0984.md#sym-983267)

<a id="sym-983861"></a>

## UE::Insights::TestTimeFormatting

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 77 · prototype

```
void UE::Insights::TestTimeFormatting()
```

[Разбор связанной реализации](symbols-0984.md#sym-983268)

<a id="sym-983862"></a>

## UE::Insights::TestTimeAutoFormatting

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 78 · prototype

```
void UE::Insights::TestTimeAutoFormatting()
```

[Разбор связанной реализации](symbols-0984.md#sym-983269)

<a id="sym-983863"></a>

## UE::Insights::TestOptimizationIssue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Common/TimeUtils.h, строка 79 · prototype

```
void UE::Insights::TestOptimizationIssue()
```

Реализация для этой записи пока не установлена.

<a id="sym-983864"></a>

## UE::Insights::FFilterConfigurator::FFilterConfigurator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 21 · prototype

```
UE_API UE::Insights::FFilterConfigurator::FFilterConfigurator()
```

[Разбор связанной реализации](symbols-0984.md#sym-983273)

<a id="sym-983865"></a>

## UE::Insights::FFilterConfigurator::FFilterConfigurator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 23 · prototype

```
UE_API UE::Insights::FFilterConfigurator::FFilterConfigurator(const FFilterConfigurator & Other)
```

[Разбор связанной реализации](symbols-0984.md#sym-983275)

<a id="sym-983866"></a>

## UE::Insights::FFilterConfigurator::operator =

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 24 · prototype

```
UE_API FFilterConfigurator & UE::Insights::FFilterConfigurator::operator =(const FFilterConfigurator & Other)
```

[Разбор связанной реализации](symbols-0984.md#sym-983276)

<a id="sym-983867"></a>

## UE::Insights::FFilterConfigurator::operator ==

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 26 · prototype

```
UE_API bool UE::Insights::FFilterConfigurator::operator ==(const FFilterConfigurator & Other) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983277)

<a id="sym-983868"></a>

## UE::Insights::FFilterConfigurator::operator !=

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 27 · function

```
bool UE::Insights::FFilterConfigurator::operator !=(const FFilterConfigurator & Other) const
```

AST · строки 27–27

```
27 Возвращает !(*this == Other)
```

<a id="sym-983869"></a>

## UE::Insights::FFilterConfigurator::~FFilterConfigurator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 29 · prototype

```
UE_API UE::Insights::FFilterConfigurator::~FFilterConfigurator()
```

[Разбор связанной реализации](symbols-0984.md#sym-983274)

<a id="sym-983870"></a>

## UE::Insights::FFilterConfigurator::IsEmpty

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 31 · function

```
bool UE::Insights::FFilterConfigurator::IsEmpty() const
```

AST · строки 31–31

```
31 Возвращает RootNode->GetChildrenCount() == 0
```

<a id="sym-983871"></a>

## UE::Insights::FFilterConfigurator::Update

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 34 · function

```
void UE::Insights::FFilterConfigurator::Update()
```

Передаёт управление RootNode->Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает RootNode->Update()
```

<a id="sym-983872"></a>

## UE::Insights::FFilterConfigurator::ApplyFilters

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 36 · prototype

```
UE_API bool UE::Insights::FFilterConfigurator::ApplyFilters(const FBaseFilterContext & Context) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983278)

<a id="sym-983873"></a>

## UE::Insights::FFilterConfigurator::IsKeyUsed

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 38 · prototype

```
UE_API bool UE::Insights::FFilterConfigurator::IsKeyUsed(int32 Key) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983279)

<a id="sym-983874"></a>

## UE::Insights::FFilterConfigurator::GetRootNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 40 · function

```
FFilterConfiguratorNodePtr UE::Insights::FFilterConfigurator::GetRootNode()
```

AST · строки 40–40

```
40 Возвращает RootNode
```

<a id="sym-983875"></a>

## UE::Insights::FFilterConfigurator::GetAvailableFilters

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 41 · function

```
TSharedPtr<TArray<TSharedPtr<FFilter>>> & UE::Insights::FFilterConfigurator::GetAvailableFilters()
```

Границы Ctags · строки 41–41

```
41 Возвращает AvailableFilters
```

<a id="sym-983876"></a>

## UE::Insights::FFilterConfigurator::Add

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 43 · function

```
void UE::Insights::FFilterConfigurator::Add(TSharedPtr<FFilter> InFilter)
```

Передаёт управление AvailableFilters->Add с аргументами InFilter. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает AvailableFilters->Add(InFilter)
```

<a id="sym-983877"></a>

## UE::Insights::FFilterConfigurator::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 50 · prototype

```
UE::Insights::FFilterConfigurator::DECLARE_MULTICAST_DELEGATE(FOnDestroyedEvent)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDestroyedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-983878"></a>

## UE::Insights::FFilterConfigurator::GetOnDestroyedEvent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 51 · function

```
FOnDestroyedEvent & UE::Insights::FFilterConfigurator::GetOnDestroyedEvent()
```

Границы Ctags · строки 51–51

```
51 Возвращает OnDestroyedEvent
```

<a id="sym-983879"></a>

## UE::Insights::FFilterConfigurator::DECLARE_MULTICAST_DELEGATE

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 61 · prototype

```
UE::Insights::FFilterConfigurator::DECLARE_MULTICAST_DELEGATE(FOnChangesCommittedEvent)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChangesCommittedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-983880"></a>

## UE::Insights::FFilterConfigurator::GetOnChangesCommittedEvent

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 62 · function

```
FOnChangesCommittedEvent & UE::Insights::FFilterConfigurator::GetOnChangesCommittedEvent()
```

Границы Ctags · строки 62–62

```
62 Возвращает OnChangesCommittedEvent
```

<a id="sym-983881"></a>

## UE::Insights::FFilterConfigurator::ComputeUsedKeys

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfigurator.h, строка 70 · prototype

```
UE_API void UE::Insights::FFilterConfigurator::ComputeUsedKeys()
```

[Разбор связанной реализации](symbols-0984.md#sym-983280)

<a id="sym-983882"></a>

## UE::Insights::FFilterConfiguratorNode::FFilterConfiguratorNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 39 · prototype

```
UE_API UE::Insights::FFilterConfiguratorNode::FFilterConfiguratorNode(bool bInIsGroup)
```

Комментарий исходника

```
Initialization constructor for the filter configurator node.
```

<a id="sym-983883"></a>

## UE::Insights::FFilterConfiguratorNode::FFilterConfiguratorNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 42 · function

```
UE_API UE::Insights::FFilterConfiguratorNode::FFilterConfiguratorNode(FName InName,bool bInIsGroup)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-983884"></a>

## UE::Insights::FFilterConfiguratorNode::DeepCopy

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 44 · prototype

```
UE_API TSharedRef<FFilterConfiguratorNode> UE::Insights::FFilterConfiguratorNode::DeepCopy(const FFilterConfiguratorNode & Node)
```

[Разбор связанной реализации](symbols-0984.md#sym-983282)

<a id="sym-983885"></a>

## UE::Insights::FFilterConfiguratorNode::operator ==

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 46 · prototype

```
UE_API bool UE::Insights::FFilterConfiguratorNode::operator ==(const FFilterConfiguratorNode & Other) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983283)

<a id="sym-983886"></a>

## UE::Insights::FFilterConfiguratorNode::~FFilterConfiguratorNode

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 48 · prototype

```
UE::Insights::FFilterConfiguratorNode::~FFilterConfiguratorNode()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983887"></a>

## UE::Insights::FFilterConfiguratorNode::SetAvailableFilters

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 50 · prototype

```
UE_API void UE::Insights::FFilterConfiguratorNode::SetAvailableFilters(TSharedPtr<TArray<TSharedPtr<FFilter>>> InAvailableFilters)
```

[Разбор связанной реализации](symbols-0984.md#sym-983285)

<a id="sym-983888"></a>

## UE::Insights::FFilterConfiguratorNode::GetAvailableFilters

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 51 · function

```
TSharedPtr<TArray<TSharedPtr<FFilter>>> UE::Insights::FFilterConfiguratorNode::GetAvailableFilters()
```

AST · строки 51–51

```
51 Возвращает AvailableFilters
```

<a id="sym-983889"></a>

## UE::Insights::FFilterConfiguratorNode::SetSelectedFilter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 53 · prototype

```
UE_API void UE::Insights::FFilterConfiguratorNode::SetSelectedFilter(TSharedPtr<FFilter> InSelectedFilter)
```

[Разбор связанной реализации](symbols-0984.md#sym-983286)

<a id="sym-983890"></a>

## UE::Insights::FFilterConfiguratorNode::GetSelectedFilter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 54 · function

```
TSharedPtr<FFilter> UE::Insights::FFilterConfiguratorNode::GetSelectedFilter() const
```

AST · строки 54–54

```
54 Возвращает SelectedFilter
```

<a id="sym-983891"></a>

## UE::Insights::FFilterConfiguratorNode::SetSelectedFilterOperator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 56 · prototype

```
UE_API void UE::Insights::FFilterConfiguratorNode::SetSelectedFilterOperator(TSharedPtr<IFilterOperator> InSelectedFilterOperator)
```

[Разбор связанной реализации](symbols-0984.md#sym-983292)

<a id="sym-983892"></a>

## UE::Insights::FFilterConfiguratorNode::GetSelectedFilterOperator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 57 · prototype

```
UE_API TSharedPtr<const IFilterOperator> UE::Insights::FFilterConfiguratorNode::GetSelectedFilterOperator() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983293)

<a id="sym-983893"></a>

## UE::Insights::FFilterConfiguratorNode::GetFilterGroupOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 59 · prototype

```
UE_API const TArray<TSharedPtr<FFilterGroupOperator>> & UE::Insights::FFilterConfiguratorNode::GetFilterGroupOperators() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983284)

<a id="sym-983894"></a>

## UE::Insights::FFilterConfiguratorNode::SetSelectedFilterGroupOperator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 60 · function

```
void UE::Insights::FFilterConfiguratorNode::SetSelectedFilterGroupOperator(TSharedPtr<FFilterGroupOperator> InSelectedFilterGroupOperator)
```

Выполняет присваивание SelectedFilterGroupOperator из InSelectedFilterGroupOperator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в SelectedFilterGroupOperator значение InSelectedFilterGroupOperator
```

<a id="sym-983895"></a>

## UE::Insights::FFilterConfiguratorNode::GetSelectedFilterGroupOperator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 61 · function

```
TSharedPtr<FFilterGroupOperator> UE::Insights::FFilterConfiguratorNode::GetSelectedFilterGroupOperator() const
```

AST · строки 61–61

```
61 Возвращает SelectedFilterGroupOperator
```

<a id="sym-983896"></a>

## UE::Insights::FFilterConfiguratorNode::GetAvailableFilterOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 63 · function

```
TSharedPtr<TArray<TSharedPtr<IFilterOperator>>> UE::Insights::FFilterConfiguratorNode::GetAvailableFilterOperators() const
```

AST · строки 63–63

```
63 Возвращает AvailableFilterOperators
```

<a id="sym-983897"></a>

## UE::Insights::FFilterConfiguratorNode::GetTextBoxValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 65 · function

```
const FString & UE::Insights::FFilterConfiguratorNode::GetTextBoxValue()
```

Границы Ctags · строки 65–65

```
65 Возвращает TextBoxValue
```

<a id="sym-983898"></a>

## UE::Insights::FFilterConfiguratorNode::SetTextBoxValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 66 · prototype

```
UE_API void UE::Insights::FFilterConfiguratorNode::SetTextBoxValue(const FString & InValue)
```

[Разбор связанной реализации](symbols-0984.md#sym-983291)

<a id="sym-983899"></a>

## UE::Insights::FFilterConfiguratorNode::ApplyFilters

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 68 · prototype

```
UE_API bool UE::Insights::FFilterConfiguratorNode::ApplyFilters(const FBaseFilterContext & Context) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983289)

<a id="sym-983900"></a>

## UE::Insights::FFilterConfiguratorNode::GetUsedKeys

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 70 · prototype

```
UE_API void UE::Insights::FFilterConfiguratorNode::GetUsedKeys(TSet<int32> & GetUsedKeys) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983288)

<a id="sym-983901"></a>

## UE::Insights::FFilterConfiguratorNode::ProcessFilter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 72 · prototype

```
UE_API void UE::Insights::FFilterConfiguratorNode::ProcessFilter()
```

[Разбор связанной реализации](symbols-0984.md#sym-983287)

<a id="sym-983902"></a>

## UE::Insights::FFilterConfiguratorNode::Update

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 74 · prototype

```
UE_API void UE::Insights::FFilterConfiguratorNode::Update()
```

[Разбор связанной реализации](symbols-0984.md#sym-983290)

<a id="sym-983903"></a>

## UE::Insights::FFilterConfiguratorNode::GetSelectedFilterState

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 76 · function

```
TSharedPtr<FFilterState> UE::Insights::FFilterConfiguratorNode::GetSelectedFilterState()
```

AST · строки 76–76

```
76 Возвращает FilterState
```

<a id="sym-983904"></a>

## UE::Insights::FFilterConfiguratorNode::operator =

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/FilterConfiguratorNode.h, строка 79 · prototype

```
UE_API FFilterConfiguratorNode & UE::Insights::FFilterConfiguratorNode::operator =(const FFilterConfiguratorNode & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-983905"></a>

## UE::Insights::IFilterOperator::GetKey

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 90 · prototype

```
EFilterOperator UE::Insights::IFilterOperator::GetKey() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983906"></a>

## UE::Insights::IFilterOperator::GetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 91 · prototype

```
FString UE::Insights::IFilterOperator::GetName() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983907"></a>

## UE::Insights::FFilterOperator::FFilterOperator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 103 · function

```
UE::Insights::FFilterOperator::FFilterOperator(EFilterOperator InKey,FString InName,FOperatorFunc InFunc)
```

AST · строки 103–108

```
104 Инициализирует — : Key(InKey) , Name(InName) , Func(InFunc)
107 Пустое тело функции.
```

<a id="sym-983908"></a>

## UE::Insights::FFilterOperator::~FFilterOperator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 110 · prototype

```
UE::Insights::FFilterOperator::~FFilterOperator()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983909"></a>

## UE::Insights::FFilterOperator::GetKey

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 112 · function

```
EFilterOperator UE::Insights::FFilterOperator::GetKey() const
```

AST · строки 112–112

```
112 Возвращает Key
```

<a id="sym-983910"></a>

## UE::Insights::FFilterOperator::GetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 113 · function

```
FString UE::Insights::FFilterOperator::GetName() const
```

AST · строки 113–113

```
113 Возвращает Name
```

<a id="sym-983911"></a>

## UE::Insights::FFilterOperator::Apply

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 115 · function

```
bool UE::Insights::FFilterOperator::Apply(T InValueA,T InValueB) const
```

Возвращает результат Func с аргументами InValueA, InValueB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Func(InValueA, InValueB)
```

<a id="sym-983912"></a>

## UE::Insights::FFilterGroupOperator::FFilterGroupOperator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 136 · function

```
UE::Insights::FFilterGroupOperator::FFilterGroupOperator(EFilterGroupOperator InType,FText InName,FText InDesc)
```

AST · строки 136–141

```
137 Инициализирует — : Type(InType) , Name(InName) , Desc(InDesc)
140 Пустое тело функции.
```

<a id="sym-983913"></a>

## UE::Insights::FFilterGroupOperator::GetType

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 143 · function

```
EFilterGroupOperator UE::Insights::FFilterGroupOperator::GetType() const
```

AST · строки 143–143

```
143 Возвращает Type
```

<a id="sym-983914"></a>

## UE::Insights::FFilterGroupOperator::GetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 144 · function

```
const FText & UE::Insights::FFilterGroupOperator::GetName() const
```

Границы Ctags · строки 144–144

```
144 Возвращает Name
```

<a id="sym-983915"></a>

## UE::Insights::FFilterGroupOperator::GetDesc

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 145 · function

```
const FText & UE::Insights::FFilterGroupOperator::GetDesc() const
```

Границы Ctags · строки 145–145

```
145 Возвращает Desc
```

<a id="sym-983916"></a>

## UE::Insights::IFilterValueConverter::Convert

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 158 · function

```
bool UE::Insights::IFilterValueConverter::Convert(const FString & Input,int64 & Output,FText & OutError) const
```

AST · строки 158–158

```
158 Вызывает unimplemented()
158 Возвращает false
```

<a id="sym-983917"></a>

## UE::Insights::IFilterValueConverter::Convert

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 159 · function

```
bool UE::Insights::IFilterValueConverter::Convert(const FString & Input,double & Output,FText & OutError) const
```

AST · строки 159–159

```
159 Вызывает unimplemented()
159 Возвращает false
```

<a id="sym-983918"></a>

## UE::Insights::IFilterValueConverter::GetTooltipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 160 · function

```
FText UE::Insights::IFilterValueConverter::GetTooltipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает FText()
```

<a id="sym-983919"></a>

## UE::Insights::IFilterValueConverter::GetHintText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 161 · function

```
FText UE::Insights::IFilterValueConverter::GetHintText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает FText()
```

<a id="sym-983920"></a>

## UE::Insights::FBaseFilterContext::FBaseFilterContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 169 · prototype

```
UE::Insights::FBaseFilterContext::FBaseFilterContext()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983921"></a>

## UE::Insights::FBaseFilterContext::~FBaseFilterContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 170 · prototype

```
UE::Insights::FBaseFilterContext::~FBaseFilterContext()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983922"></a>

## UE::Insights::FBaseFilterContext::GetDefaultReturnValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 172 · function

```
bool UE::Insights::FBaseFilterContext::GetDefaultReturnValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-983923"></a>

## UE::Insights::FBaseFilterContext::HasData

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 177 · prototype

```
bool UE::Insights::FBaseFilterContext::HasData(int32 Key) const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983924"></a>

## UE::Insights::FBaseFilterContext::GetDataType

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 178 · prototype

```
EFilterDataType UE::Insights::FBaseFilterContext::GetDataType(int32 Key) const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983925"></a>

## UE::Insights::FBaseFilterContext::GetDataAsInt64

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 184 · function

```
int64 UE::Insights::FBaseFilterContext::GetDataAsInt64(int32 Key) const
```

AST · строки 184–184

```
184 Возвращает 0
```

<a id="sym-983926"></a>

## UE::Insights::FBaseFilterContext::GetDataAsDouble

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 186 · function

```
double UE::Insights::FBaseFilterContext::GetDataAsDouble(int32 Key) const
```

AST · строки 186–186

```
186 Возвращает 0.0
```

<a id="sym-983927"></a>

## UE::Insights::FBaseFilterContext::GetDataAsStringView

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 187 · function

```
FStringView UE::Insights::FBaseFilterContext::GetDataAsStringView(int32 Key) const
```

Возвращает результат GetDataAsString с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает GetDataAsString(Key)
```

<a id="sym-983928"></a>

## UE::Insights::FBaseFilterContext::GetDataAsCString

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 190 · function

```
const TCHAR * UE::Insights::FBaseFilterContext::GetDataAsCString(int32 Key) const
```

AST · строки 190–190

```
190 Возвращает *GetDataAsString(Key)
```

<a id="sym-983929"></a>

## UE::Insights::FBaseFilterContext::GetDataAsString

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 193 · function

```
const FString & UE::Insights::FBaseFilterContext::GetDataAsString(int32 Key) const
```

Границы Ctags · строки 193–193

```
193 Возвращает EmptyString
```

<a id="sym-983930"></a>

## UE::Insights::FFilterContext::FFilterContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 213 · prototype

```
UE::Insights::FFilterContext::FFilterContext()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983931"></a>

## UE::Insights::FFilterContext::~FFilterContext

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 214 · prototype

```
UE::Insights::FFilterContext::~FFilterContext()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983932"></a>

## UE::Insights::FFilterContext::GetReturnValueForUnsetFilters

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 219 · function

```
bool UE::Insights::FFilterContext::GetReturnValueForUnsetFilters() const
```

AST · строки 219–219

```
219 Возвращает bDefaultReturnValue
```

<a id="sym-983933"></a>

## UE::Insights::FFilterContext::SetReturnValueForUnsetFilters

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 222 · function

```
void UE::Insights::FFilterContext::SetReturnValueForUnsetFilters(bool InValue)
```

Выполняет присваивание bDefaultReturnValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–222

```
222 Записывает в bDefaultReturnValue значение InValue
```

<a id="sym-983934"></a>

## UE::Insights::FFilterContext::GetDefaultReturnValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 224 · function

```
bool UE::Insights::FFilterContext::GetDefaultReturnValue() const
```

AST · строки 224–224

```
224 Возвращает bDefaultReturnValue
```

<a id="sym-983935"></a>

## UE::Insights::FFilterContext::HasFilterData

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 227 · function

```
bool UE::Insights::FFilterContext::HasFilterData(int32 Key) const
```

Возвращает результат DataMap.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает DataMap.Contains(Key)
```

<a id="sym-983936"></a>

## UE::Insights::FFilterContext::HasData

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 232 · function

```
bool UE::Insights::FFilterContext::HasData(int32 Key) const
```

Возвращает результат DataMap.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает DataMap.Contains(Key)
```

<a id="sym-983937"></a>

## UE::Insights::FFilterContext::GetDataType

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 237 · function

```
EFilterDataType UE::Insights::FFilterContext::GetDataType(int32 Key) const
```

AST · строки 237–256

```
239 Объявляет — const ContextData* Data = DataMap.Find(Key);
240 Если (Data)
242   Если (Data->IsType<int64>())
244     Возвращает EFilterDataType::Int64
246   Если (Data->IsType<double>())
248     Возвращает EFilterDataType::Double
250   Если (Data->IsType<FString>())
252     Возвращает EFilterDataType::String
255 Возвращает EFilterDataType::Void
```

<a id="sym-983938"></a>

## UE::Insights::FFilterContext::AddFilterData

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 261 · function

```
void UE::Insights::FFilterContext::AddFilterData(int32 Key,const T & InData)
```

AST · строки 261–266

```
263 Объявляет — ContextData VariantData;
264 Вызывает VariantData.Set<T>(InData)
265 Вызывает DataMap.Add(Key, VariantData)
```

<a id="sym-983939"></a>

## UE::Insights::FFilterContext::SetFilterData

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 269 · function

```
void UE::Insights::FFilterContext::SetFilterData(int32 Key,const T & InData)
```

AST · строки 269–272

```
271 Вызывает DataMap[Key].Set<T>(InData)
```

<a id="sym-983940"></a>

## UE::Insights::FFilterContext::GetFilterData

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 275 · function

```
void UE::Insights::FFilterContext::GetFilterData(int32 Key,T & OutData) const
```

AST · строки 275–280

```
277 Объявляет — const ContextData* Data = DataMap.Find(Key);
278 Вызывает check(Data && Data->IsType<T>())
279 Записывает в OutData значение Data->Get<T>()
```

<a id="sym-983941"></a>

## UE::Insights::FFilterContext::GetFilterDataAsString

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 283 · function

```
const FString & UE::Insights::FFilterContext::GetFilterDataAsString(int32 Key) const
```

Границы Ctags · строки 283–288

```
285 Объявляет — const ContextData* Data = DataMap.Find(Key);
286 Вызывает check(Data && Data->IsType<FString>())
287 Возвращает Data->Get<FString>()
```

<a id="sym-983942"></a>

## UE::Insights::FFilterContext::GetDataAsInt64

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 292 · function

```
int64 UE::Insights::FFilterContext::GetDataAsInt64(int32 Key) const
```

AST с фрагментами · строки 292–297

```
294 Объявляет — const ContextData* Data = DataMap.Find(Key);
295 Вызывает check(Data && Data->IsType<int64>())
296 Возвращает Data->Get<int64>()
```

<a id="sym-983943"></a>

## UE::Insights::FFilterContext::GetDataAsDouble

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 298 · function

```
double UE::Insights::FFilterContext::GetDataAsDouble(int32 Key) const
```

AST · строки 298–303

```
300 Объявляет — const ContextData* Data = DataMap.Find(Key);
301 Вызывает check(Data && Data->IsType<double>())
302 Возвращает Data->Get<double>()
```

<a id="sym-983944"></a>

## UE::Insights::FFilterContext::GetDataAsString

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 304 · function

```
const FString & UE::Insights::FFilterContext::GetDataAsString(int32 Key) const
```

Границы Ctags · строки 304–309

```
306 Объявляет — const ContextData* Data = DataMap.Find(Key);
307 Вызывает check(Data && Data->IsType<FString>())
308 Возвращает Data->Get<FString>()
```

<a id="sym-983945"></a>

## UE::Insights::FFilterState::FFilterState

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 332 · function

```
UE::Insights::FFilterState::FFilterState(TSharedRef<FFilter> InFilter)
```

AST · строки 332–335

```
333 Инициализирует — : Filter(InFilter)
334 Пустое тело функции.
```

<a id="sym-983946"></a>

## UE::Insights::FFilterState::~FFilterState

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 337 · prototype

```
UE::Insights::FFilterState::~FFilterState()
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983947"></a>

## UE::Insights::FFilterState::SetSelectedOperator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 339 · function

```
void UE::Insights::FFilterState::SetSelectedOperator(TSharedPtr<IFilterOperator> InOperator)
```

Выполняет присваивание SelectedOperator из InOperator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–339

```
339 Записывает в SelectedOperator значение InOperator
```

<a id="sym-983948"></a>

## UE::Insights::FFilterState::GetSelectedOperator

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 340 · function

```
TSharedPtr<const IFilterOperator> UE::Insights::FFilterState::GetSelectedOperator() const
```

AST · строки 340–340

```
340 Возвращает SelectedOperator
```

<a id="sym-983949"></a>

## UE::Insights::FFilterState::Update

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 342 · function

```
void UE::Insights::FFilterState::Update()
```

AST · строки 342–342

```
342 Пустое тело функции.
```

<a id="sym-983950"></a>

## UE::Insights::FFilterState::ApplyFilter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 344 · prototype

```
UE_API bool UE::Insights::FFilterState::ApplyFilter(const FBaseFilterContext & Context) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983309)

<a id="sym-983951"></a>

## UE::Insights::FFilterState::SetFilterValue

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 346 · prototype

```
UE_API void UE::Insights::FFilterState::SetFilterValue(FString InTextValue)
```

[Разбор связанной реализации](symbols-0984.md#sym-983308)

<a id="sym-983952"></a>

## UE::Insights::FFilterState::HasCustomUI

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 348 · function

```
bool UE::Insights::FFilterState::HasCustomUI() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 348–348

```
348 Возвращает false
```

<a id="sym-983953"></a>

## UE::Insights::FFilterState::AddCustomUI

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 349 · function

```
void UE::Insights::FFilterState::AddCustomUI(TSharedRef<SHorizontalBox> LeftBox)
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-983954"></a>

## UE::Insights::FFilterState::Equals

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 351 · prototype

```
UE_API bool UE::Insights::FFilterState::Equals(const FFilterState & Other) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983310)

<a id="sym-983955"></a>

## UE::Insights::FFilterState::DeepCopy

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 352 · prototype

```
UE_API TSharedRef<FFilterState> UE::Insights::FFilterState::DeepCopy() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983311)

<a id="sym-983956"></a>

## UE::Insights::FFilter::FFilter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 367 · function

```
UE::Insights::FFilter::FFilter(int32 InKey,FText InName,FText InDesc,EFilterDataType InDataType,TSharedPtr<IFilterValueConverter> InConverter,SupportedOperatorsArrayPtr InSupportedOperators)
```

AST · строки 367–375

```
368 Инициализирует — : Key(InKey) , Name(InName) , Desc(InDesc) , DataType(InDataType) , Converter(InConverter) , SupportedOperators(InSupportedOperators)
374 Пустое тело функции.
```

<a id="sym-983957"></a>

## UE::Insights::FFilter::~FFilter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 377 · prototype

```
UE::Insights::FFilter::~FFilter()
```

Явное объявление · строки 377–377

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983958"></a>

## UE::Insights::FFilter::GetKey

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 379 · function

```
int32 UE::Insights::FFilter::GetKey() const
```

AST · строки 379–379

```
379 Возвращает Key
```

<a id="sym-983959"></a>

## UE::Insights::FFilter::GetName

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 380 · function

```
const FText & UE::Insights::FFilter::GetName() const
```

Границы Ctags · строки 380–380

```
380 Возвращает Name
```

<a id="sym-983960"></a>

## UE::Insights::FFilter::GetDesc

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 381 · function

```
const FText & UE::Insights::FFilter::GetDesc() const
```

Границы Ctags · строки 381–381

```
381 Возвращает Desc
```

<a id="sym-983961"></a>

## UE::Insights::FFilter::GetDataType

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 382 · function

```
EFilterDataType UE::Insights::FFilter::GetDataType() const
```

AST · строки 382–382

```
382 Возвращает DataType
```

<a id="sym-983962"></a>

## UE::Insights::FFilter::GetConverter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 383 · function

```
const TSharedPtr<IFilterValueConverter> & UE::Insights::FFilter::GetConverter() const
```

Границы Ctags · строки 383–383

```
383 Возвращает Converter
```

<a id="sym-983963"></a>

## UE::Insights::FFilter::GetSupportedOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 384 · function

```
SupportedOperatorsArrayConstPtr UE::Insights::FFilter::GetSupportedOperators() const
```

AST · строки 384–384

```
384 Возвращает SupportedOperators
```

<a id="sym-983964"></a>

## UE::Insights::FFilter::BuildFilterState

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 386 · function

```
TSharedRef<FFilterState> UE::Insights::FFilter::BuildFilterState()
```

AST · строки 386–386

```
386 Возвращает MakeShared<FFilterState>(SharedThis(this))
```

<a id="sym-983965"></a>

## UE::Insights::FFilter::BuildFilterState

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 387 · function

```
TSharedRef<FFilterState> UE::Insights::FFilter::BuildFilterState(const FFilterState & Other)
```

AST · строки 387–387

```
387 Возвращает MakeShared<FFilterState>(Other)
```

<a id="sym-983966"></a>

## UE::Insights::FFilterWithSuggestionsValueConverter::Convert

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 403 · function

```
bool UE::Insights::FFilterWithSuggestionsValueConverter::Convert(const FString & Input,double & Output,FText & OutError) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 403–403

```
403 Возвращает true
```

<a id="sym-983967"></a>

## UE::Insights::FFilterWithSuggestionsValueConverter::GetTooltipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 404 · prototype

```
UE_API FText UE::Insights::FFilterWithSuggestionsValueConverter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983312)

<a id="sym-983968"></a>

## UE::Insights::FFilterWithSuggestionsValueConverter::GetHintText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 405 · prototype

```
UE_API FText UE::Insights::FFilterWithSuggestionsValueConverter::GetHintText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983313)

<a id="sym-983969"></a>

## UE::Insights::FFilterWithSuggestions::FFilterWithSuggestions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 418 · function

```
UE::Insights::FFilterWithSuggestions::FFilterWithSuggestions(int32 InKey,FText InName,FText InDesc,EFilterDataType InDataType,TSharedPtr<IFilterValueConverter> InConverter,SupportedOperatorsArrayPtr InSupportedOperators)
```

AST · строки 418–426

```
419 Инициализирует — : FFilter(InKey, InName, InDesc, InDataType, InConverter, InSupportedOperators)
421 Если (!InConverter.IsValid())
424   Записывает в Converter значение MakeShared<FFilterWithSuggestionsValueConverter>()
```

<a id="sym-983970"></a>

## UE::Insights::FFilterWithSuggestions::~FFilterWithSuggestions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 428 · prototype

```
UE::Insights::FFilterWithSuggestions::~FFilterWithSuggestions()
```

Явное объявление · строки 428–428

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-983971"></a>

## UE::Insights::FFilterWithSuggestions::GetCallback

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 430 · function

```
const FGetSuggestionsCallback & UE::Insights::FFilterWithSuggestions::GetCallback() const
```

Границы Ctags · строки 430–430

```
430 Возвращает Callback
```

<a id="sym-983972"></a>

## UE::Insights::FFilterWithSuggestions::SetCallback

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 431 · function

```
void UE::Insights::FFilterWithSuggestions::SetCallback(FGetSuggestionsCallback InCallback)
```

Выполняет присваивание Callback из InCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 431–431

```
431 Записывает в Callback значение InCallback
```

<a id="sym-983973"></a>

## UE::Insights::FFilterWithSuggestions::GetSuggestions

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 432 · function

```
void UE::Insights::FFilterWithSuggestions::GetSuggestions(const FString & Text,TArray<FString> & OutSuggestions)
```

Передаёт управление Callback с аргументами Text, OutSuggestions. Сам вызов записан как отдельная инструкция.

AST · строки 432–432

```
432 Вызывает Callback(Text, OutSuggestions)
```

<a id="sym-983974"></a>

## UE::Insights::FFilterStorage::FFilterStorage

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 443 · prototype

```
UE_API UE::Insights::FFilterStorage::FFilterStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-983975"></a>

## UE::Insights::FFilterStorage::~FFilterStorage

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 444 · prototype

```
UE_API UE::Insights::FFilterStorage::~FFilterStorage()
```

[Разбор связанной реализации](symbols-0984.md#sym-983299)

<a id="sym-983976"></a>

## UE::Insights::FFilterStorage::GetFilterGroupOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 446 · function

```
const TArray<TSharedPtr<FFilterGroupOperator>> & UE::Insights::FFilterStorage::GetFilterGroupOperators() const
```

Границы Ctags · строки 446–446

```
446 Возвращает FilterGroupOperators
```

<a id="sym-983977"></a>

## UE::Insights::FFilterStorage::GetDoubleOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 448 · function

```
TSharedPtr<TArray<TSharedPtr<IFilterOperator>>> UE::Insights::FFilterStorage::GetDoubleOperators() const
```

AST · строки 448–448

```
448 Возвращает DoubleOperators
```

<a id="sym-983978"></a>

## UE::Insights::FFilterStorage::GetIntegerOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 449 · function

```
TSharedPtr<TArray<TSharedPtr<IFilterOperator>>> UE::Insights::FFilterStorage::GetIntegerOperators() const
```

AST · строки 449–449

```
449 Возвращает IntegerOperators
```

<a id="sym-983979"></a>

## UE::Insights::FFilterStorage::GetStringOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 450 · function

```
TSharedPtr<TArray<TSharedPtr<IFilterOperator>>> UE::Insights::FFilterStorage::GetStringOperators() const
```

AST · строки 450–450

```
450 Возвращает StringOperators
```

<a id="sym-983980"></a>

## UE::Insights::FFilterService::FFilterService

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 465 · prototype

```
UE_API UE::Insights::FFilterService::FFilterService()
```

[Разбор связанной реализации](symbols-0984.md#sym-983302)

<a id="sym-983981"></a>

## UE::Insights::FFilterService::~FFilterService

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 466 · prototype

```
UE_API UE::Insights::FFilterService::~FFilterService()
```

[Разбор связанной реализации](symbols-0984.md#sym-983303)

<a id="sym-983982"></a>

## UE::Insights::FFilterService::Initialize

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 468 · prototype

```
UE_API void UE::Insights::FFilterService::Initialize()
```

[Разбор связанной реализации](symbols-0984.md#sym-983300)

<a id="sym-983983"></a>

## UE::Insights::FFilterService::Shutdown

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 469 · prototype

```
UE_API void UE::Insights::FFilterService::Shutdown()
```

[Разбор связанной реализации](symbols-0984.md#sym-983301)

<a id="sym-983984"></a>

## UE::Insights::FFilterService::Get

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 470 · function

```
TSharedPtr<FFilterService> UE::Insights::FFilterService::Get()
```

AST · строки 470–470

```
470 Возвращает Instance
```

<a id="sym-983985"></a>

## UE::Insights::FFilterService::RegisterTabSpawner

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 472 · prototype

```
UE_API void UE::Insights::FFilterService::RegisterTabSpawner()
```

[Разбор связанной реализации](symbols-0984.md#sym-983306)

<a id="sym-983986"></a>

## UE::Insights::FFilterService::UnregisterTabSpawner

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 473 · prototype

```
UE_API void UE::Insights::FFilterService::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-0984.md#sym-983307)

<a id="sym-983987"></a>

## UE::Insights::FFilterService::SpawnTab

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 474 · prototype

```
UE_API TSharedRef<SDockTab> UE::Insights::FFilterService::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0984.md#sym-983305)

<a id="sym-983988"></a>

## UE::Insights::FFilterService::GetFilterGroupOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 476 · function

```
const TArray<TSharedPtr<FFilterGroupOperator>> & UE::Insights::FFilterService::GetFilterGroupOperators() const
```

Возвращает результат FilterStorage.GetFilterGroupOperators без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 476–476

```
476 Возвращает FilterStorage.GetFilterGroupOperators()
```

<a id="sym-983989"></a>

## UE::Insights::FFilterService::GetDoubleOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 478 · function

```
TSharedPtr<TArray<TSharedPtr<IFilterOperator>>> UE::Insights::FFilterService::GetDoubleOperators() const
```

Возвращает результат FilterStorage.GetDoubleOperators без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает FilterStorage.GetDoubleOperators()
```

<a id="sym-983990"></a>

## UE::Insights::FFilterService::GetIntegerOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 479 · function

```
TSharedPtr<TArray<TSharedPtr<IFilterOperator>>> UE::Insights::FFilterService::GetIntegerOperators() const
```

Возвращает результат FilterStorage.GetIntegerOperators без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает FilterStorage.GetIntegerOperators()
```

<a id="sym-983991"></a>

## UE::Insights::FFilterService::GetStringOperators

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 480 · function

```
TSharedPtr<TArray<TSharedPtr<IFilterOperator>>> UE::Insights::FFilterService::GetStringOperators() const
```

Возвращает результат FilterStorage.GetStringOperators без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–480

```
480 Возвращает FilterStorage.GetStringOperators()
```

<a id="sym-983992"></a>

## UE::Insights::FFilterService::CreateFilterConfiguratorWidget

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/Filters.h, строка 482 · prototype

```
UE_API TSharedPtr<SWidget> UE::Insights::FFilterService::CreateFilterConfiguratorWidget(TSharedPtr<class FFilterConfigurator> FilterConfiguratorViewModel,TWeakPtr<SWidget> ParentWidget=nullptr)
```

[Разбор связанной реализации](symbols-0984.md#sym-983304)

<a id="sym-983993"></a>

## UE::Insights::IFilterExecutor::ApplyFilters

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/IFilterExecutor.h, строка 15 · prototype

```
bool UE::Insights::IFilterExecutor::ApplyFilters(const FBaseFilterContext & Context) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-983994"></a>

## UE::Insights::FTimeFilterValueConverter::Convert

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/TimeFilterValueConverter.h, строка 20 · prototype

```
UE_API bool UE::Insights::FTimeFilterValueConverter::Convert(const FString & Input,double & Output,FText & OutError) const
```

[Разбор связанной реализации](symbols-0984.md#sym-983314)

<a id="sym-983995"></a>

## UE::Insights::FTimeFilterValueConverter::GetTooltipText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/TimeFilterValueConverter.h, строка 21 · prototype

```
UE_API FText UE::Insights::FTimeFilterValueConverter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983315)

<a id="sym-983996"></a>

## UE::Insights::FTimeFilterValueConverter::GetHintText

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/ViewModels/TimeFilterValueConverter.h, строка 22 · prototype

```
UE_API FText UE::Insights::FTimeFilterValueConverter::GetHintText() const
```

[Разбор связанной реализации](symbols-0984.md#sym-983316)

<a id="sym-983997"></a>

## UE::Insights::SAdvancedFilter::SAdvancedFilter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 32 · prototype

```
UE_API UE::Insights::SAdvancedFilter::SAdvancedFilter()
```

[Разбор связанной реализации](symbols-0984.md#sym-983317)

Комментарий исходника

```
Default constructor.
```

<a id="sym-983998"></a>

## UE::Insights::SAdvancedFilter::~SAdvancedFilter

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 35 · prototype

```
UE_API UE::Insights::SAdvancedFilter::~SAdvancedFilter()
```

[Разбор связанной реализации](symbols-0984.md#sym-983318)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-983999"></a>

## UE::Insights::SAdvancedFilter::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 37 · function

```
UE::Insights::SAdvancedFilter::SLATE_BEGIN_ARGS(SAdvancedFilter)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-984000"></a>

## UE::Insights::SAdvancedFilter::SLATE_END_ARGS

Source/Developer/TraceInsightsCore/Public/InsightsCore/Filter/Widgets/SAdvancedFilter.h, строка 38 · prototype

```
UE::Insights::SAdvancedFilter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

