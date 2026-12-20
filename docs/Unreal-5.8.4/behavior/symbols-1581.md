# Записи 1580001–1581000

[По модулям](README.md) · [Предыдущий том](symbols-1580.md) · [Следующий том](symbols-1582.md)

<a id="sym-1580001"></a>

## UTimecodeCustomTimeStep::GetFixedFrameRate

Source/Runtime/TimeManagement/Public/TimecodeCustomTimeStep.h, строка 28 · function

```
FFrameRate UTimecodeCustomTimeStep::GetFixedFrameRate() const
```

AST · строки 28–28

```
28 Возвращает PreviousFrameRate
```

<a id="sym-1580002"></a>

## UTimecodeCustomTimeStep::InitializeFirstStep

Source/Runtime/TimeManagement/Public/TimecodeCustomTimeStep.h, строка 51 · prototype

```
bool UTimecodeCustomTimeStep::InitializeFirstStep(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579797)

<a id="sym-1580003"></a>

## UTimecodeCustomTimeStep::OnTimecodeProviderChanged

Source/Runtime/TimeManagement/Public/TimecodeCustomTimeStep.h, строка 53 · prototype

```
void UTimecodeCustomTimeStep::OnTimecodeProviderChanged()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579798)

<a id="sym-1580004"></a>

## FTimedDataInputCollection::Add

Source/Runtime/TimeManagement/Public/TimedDataInputCollection.h, строка 19 · function

```
void FTimedDataInputCollection::Add(ITimedDataInput * Input)
```

AST · строки 19–26

```
21 Если (Input && !Inputs.Contains(Input))
23   Вызывает Inputs.Add(Input)
24   Вызывает OnCollectionChanged().Broadcast()
```

<a id="sym-1580005"></a>

## FTimedDataInputCollection::Remove

Source/Runtime/TimeManagement/Public/TimedDataInputCollection.h, строка 29 · function

```
void FTimedDataInputCollection::Remove(ITimedDataInput * Input)
```

AST · строки 29–35

```
31 Если (Inputs.RemoveSingleSwap(Input) > 0)
33   Вызывает OnCollectionChanged().Broadcast()
```

<a id="sym-1580006"></a>

## FTimedDataInputCollection::GetInputs

Source/Runtime/TimeManagement/Public/TimedDataInputCollection.h, строка 38 · function

```
const TArray<ITimedDataInput * > & FTimedDataInputCollection::GetInputs() const
```

Границы Ctags · строки 38–41

```
40 Возвращает Inputs
```

<a id="sym-1580007"></a>

## FTimedDataInputCollection::Add

Source/Runtime/TimeManagement/Public/TimedDataInputCollection.h, строка 44 · function

```
void FTimedDataInputCollection::Add(ITimedDataInputChannel * Channel)
```

AST · строки 44–51

```
46 Если (Channel && !Channels.Contains(Channel))
48   Вызывает Channels.Add(Channel)
49   Вызывает OnCollectionChanged().Broadcast()
```

<a id="sym-1580008"></a>

## FTimedDataInputCollection::Remove

Source/Runtime/TimeManagement/Public/TimedDataInputCollection.h, строка 54 · function

```
void FTimedDataInputCollection::Remove(ITimedDataInputChannel * Input)
```

AST · строки 54–60

```
56 Если (Channels.RemoveSingleSwap(Input) > 0)
58   Вызывает OnCollectionChanged().Broadcast()
```

<a id="sym-1580009"></a>

## FTimedDataInputCollection::GetChannels

Source/Runtime/TimeManagement/Public/TimedDataInputCollection.h, строка 63 · function

```
const TArray<ITimedDataInputChannel * > & FTimedDataInputCollection::GetChannels() const
```

Границы Ctags · строки 63–66

```
65 Возвращает Channels
```

<a id="sym-1580010"></a>

## FTimedDataInputCollection::OnCollectionChanged

Source/Runtime/TimeManagement/Public/TimedDataInputCollection.h, строка 69 · function

```
FSimpleMulticastDelegate & FTimedDataInputCollection::OnCollectionChanged()
```

Границы Ctags · строки 69–72

```
71 Возвращает CollectionChanged
```

<a id="sym-1580011"></a>

## SFrameRateEntryBox::DECLARE_DELEGATE_OneParam

Source/Runtime/TimeManagement/Public/Widgets/SFrameRateEntryBox.h, строка 19 · prototype

```
SFrameRateEntryBox::DECLARE_DELEGATE_OneParam(FOnValueChanged,FFrameRate)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,FFrameRate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1580012"></a>

## SFrameRateEntryBox::SLATE_BEGIN_ARGS

Source/Runtime/TimeManagement/Public/Widgets/SFrameRateEntryBox.h, строка 21 · function

```
SFrameRateEntryBox::SLATE_BEGIN_ARGS(SFrameRateEntryBox)
```

AST · строки 21–23

```
22 Инициализирует — : _Style(&FCoreStyle::Get().GetWidgetStyle< FEditableTextBoxStyle >("NormalEditableTextBox"))
23 Пустое тело функции.
```

<a id="sym-1580013"></a>

## SFrameRateEntryBox::SLATE_ATTRIBUTE

Source/Runtime/TimeManagement/Public/Widgets/SFrameRateEntryBox.h, строка 26 · prototype

```
SFrameRateEntryBox::SLATE_ATTRIBUTE(FFrameRate,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Attribute used to retrieve the current value.
```

<a id="sym-1580014"></a>

## SFrameRateEntryBox::GetValueText

Source/Runtime/TimeManagement/Public/Widgets/SFrameRateEntryBox.h, строка 52 · prototype

```
FText SFrameRateEntryBox::GetValueText() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579800)

<a id="sym-1580015"></a>

## SFrameRateEntryBox::ValueTextComitted

Source/Runtime/TimeManagement/Public/Widgets/SFrameRateEntryBox.h, строка 54 · prototype

```
void SFrameRateEntryBox::ValueTextComitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579801)

<a id="sym-1580016"></a>

## SFrameRatePicker::DECLARE_DELEGATE_OneParam

Source/Runtime/TimeManagement/Public/Widgets/SFrameRatePicker.h, строка 21 · prototype

```
SFrameRatePicker::DECLARE_DELEGATE_OneParam(FOnValueChanged,FFrameRate)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,FFrameRate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1580017"></a>

## SFrameRatePicker::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/TimeManagement/Public/Widgets/SFrameRatePicker.h, строка 22 · prototype

```
SFrameRatePicker::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsPresetRecommended,FFrameRate)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsPresetRecommended,FFrameRate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1580018"></a>

## SFrameRatePicker::SLATE_BEGIN_ARGS

Source/Runtime/TimeManagement/Public/Widgets/SFrameRatePicker.h, строка 24 · function

```
SFrameRatePicker::SLATE_BEGIN_ARGS(SFrameRatePicker)
```

AST · строки 24–32

```
25 Инициализирует — : _ComboButtonStyle(&FCoreStyle::Get().GetWidgetStyle< FComboButtonStyle >("ComboButton")) , _ButtonStyle(nullptr) , _ForegroundColor(FSlateColor::UseForeground()) , _ContentPadding(FMargin(2.f, 0.f)) , _HasMultipleValues(false) , _PresetValues() , _Font()
32 Пустое тело функции.
```

<a id="sym-1580019"></a>

## SFrameRatePicker::SLATE_STYLE_ARGUMENT

Source/Runtime/TimeManagement/Public/Widgets/SFrameRatePicker.h, строка 35 · prototype

```
SFrameRatePicker::SLATE_STYLE_ARGUMENT(FComboButtonStyle,ComboButtonStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The visual style of the combo button
```

<a id="sym-1580020"></a>

## SFrameRatePicker::GetCurrentValue

Source/Runtime/TimeManagement/Public/Widgets/SFrameRatePicker.h, строка 83 · prototype

```
FFrameRate SFrameRatePicker::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579803)

Комментарий исходника

```
Access the current value of this picker
```

<a id="sym-1580021"></a>

## SFrameRatePicker::GetValueText

Source/Runtime/TimeManagement/Public/Widgets/SFrameRatePicker.h, строка 87 · prototype

```
FText SFrameRatePicker::GetValueText() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579804)

<a id="sym-1580022"></a>

## SFrameRatePicker::BuildMenu

Source/Runtime/TimeManagement/Public/Widgets/SFrameRatePicker.h, строка 89 · prototype

```
TSharedRef<SWidget> SFrameRatePicker::BuildMenu()
```

[Разбор связанной реализации](symbols-1580.md#sym-1579805)

<a id="sym-1580023"></a>

## SFrameRatePicker::PopulateNotRecommendedMenu

Source/Runtime/TimeManagement/Public/Widgets/SFrameRatePicker.h, строка 90 · prototype

```
void SFrameRatePicker::PopulateNotRecommendedMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579809)

<a id="sym-1580024"></a>

## SFrameRatePicker::SetValue

Source/Runtime/TimeManagement/Public/Widgets/SFrameRatePicker.h, строка 92 · prototype

```
void SFrameRatePicker::SetValue(FFrameRate InValue)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579812)

<a id="sym-1580025"></a>

## STimecode::SLATE_BEGIN_ARGS

Source/Runtime/TimeManagement/Public/Widgets/STimecode.h, строка 19 · function

```
STimecode::SLATE_BEGIN_ARGS(STimecode)
```

AST · строки 19–28

```
20 Инициализирует — : _TimecodeColor(FLinearColor::White) , _DisplayLabel(true) , _LabelColor(FLinearColor::Gray)
24 Объявляет — FSlateFontInfo NormalFontInfo = FCoreStyle::Get().GetFontStyle(TEXT("NormalText"));
25 Записывает в _LabelFont значение NormalFontInfo
26 Обновляет NormalFontInfo.Size операцией += с 16
27 Записывает в _TimecodeFont значение NormalFontInfo
```

<a id="sym-1580026"></a>

## STimecode::SLATE_ATTRIBUTE

Source/Runtime/TimeManagement/Public/Widgets/STimecode.h, строка 30 · prototype

```
STimecode::SLATE_ATTRIBUTE(FTimecode,Timecode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The timecode to display
```

<a id="sym-1580027"></a>

## STimecode::Construct

Source/Runtime/TimeManagement/Public/Widgets/STimecode.h, строка 52 · prototype

```
void STimecode::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1580.md#sym-1579814)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-1580028"></a>

## STimecode::OnPaint

Source/Runtime/TimeManagement/Public/Widgets/STimecode.h, строка 56 · prototype

```
int32 STimecode::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579815)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-1580029"></a>

## STimecode::ComputeDesiredSize

Source/Runtime/TimeManagement/Public/Widgets/STimecode.h, строка 57 · prototype

```
FVector2D STimecode::ComputeDesiredSize(float LayoutScale) const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579816)

<a id="sym-1580030"></a>

## STimecode::ComputeVolatility

Source/Runtime/TimeManagement/Public/Widgets/STimecode.h, строка 58 · prototype

```
bool STimecode::ComputeVolatility() const
```

[Разбор связанной реализации](symbols-1580.md#sym-1579817)

<a id="sym-1580031"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 17 · prototype

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580691)

<a id="sym-1580032"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 18 · prototype

```
void UE::Trace::Private::Writer_MemoryFree(void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580692)

<a id="sym-1580033"></a>

## UE::Trace::Private::LogStall

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 19 · prototype

```
void UE::Trace::Private::LogStall(uint64,uint64)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 254](symbols-1581.md#sym-1580039)

<a id="sym-1580034"></a>

## UE::Trace::Private::Writer_SetBlockPoolLimit

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 53 · function

```
void UE::Trace::Private::Writer_SetBlockPoolLimit(uint32 MaxSize)
```

Выполняет присваивание GPoolMaxSize из MaxSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–62

```
61 Записывает в GPoolMaxSize значение MaxSize
```

<a id="sym-1580035"></a>

## UE::Trace::Private::Writer_UnsetBlockPoolLimit

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 65 · function

```
void UE::Trace::Private::Writer_UnsetBlockPoolLimit()
```

AST · строки 65–68

```
67 Записывает в GPoolMaxSize значение ~0
```

<a id="sym-1580036"></a>

## UE::Trace::Private::Writer_AllocateBlockList

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 71 · function

```
FPoolBlockList UE::Trace::Private::Writer_AllocateBlockList(uint32 PageSize,uint32 & OutBlockCount)
```

AST · строки 71–115

```
74 Объявляет — uint8* PageBase = (uint8*)Writer_MemoryAllocate(PageSize, PLATFORM_CACHE_LINE_SIZE);
76 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
77   Вызывает AtomicAddRelaxed(&GTraceStatistics.BlockPoolAllocated, uint64(PageSize))
79 Вызывает AtomicAddRelaxed(&GPoolTotalAllocated, PageSize)
81 Объявляет — uint32 BufferSize = GPoolBlockSize;
82 Обновляет BufferSize операцией -= с sizeof(FWriteBuffer)
83 Обновляет BufferSize операцией -= с sizeof(uint32)
86 Объявляет — uint8* FirstBlock = PageBase + GPoolBlockSize - sizeof(FWriteBuffer);
87 Объявляет — uint8* Block = FirstBlock;
88 Объявляет — const uint32 BlockCount = PageSize / GPoolBlockSize;
89 Цикл — for (int i = 1, n = BlockCount; ; ++i)
91   Объявляет — auto* Buffer = (FWriteBuffer*)Block;
92   Записывает в Buffer->Size значение uint16(BufferSize)
93   Записывает в Buffer->CursorMaskInv значение 0
94   Если (i >= n)
96     Выходит из ближайшего цикла или switch — break;
99   Вызывает AtomicStoreRelaxed(&(Buffer->NextBuffer), (FWriteBuffer*)(Block + GPoolBlockSize))
100   Обновляет Block операцией += с GPoolBlockSize
103 Вызывает AtomicAddRelaxed(&GTraceStatistics.BlockPoolAllocatedBlocks, BlockCount)
104 Записывает в OutBlockCount значение BlockCount
107 Объявляет — FWriteBuffer* NextBuffer = (FWriteBuffer*)FirstBlock;
108 Обновляет NextBuffer->Size операцией -= с sizeof(FPoolPage)
109 Объявляет — FPoolPage* PageListNode = (FPoolPage*)PageBase;
110 Записывает в PageListNode->NextPage значение GPoolPageList
111 Записывает в PageListNode->AllocSize значение PageSize
112 Записывает в GPoolPageList значение PageListNode
114 Возвращает { NextBuffer, (FWriteBuffer*)Block }
```

<a id="sym-1580037"></a>

## UE::Trace::Private::Writer_GetPanicPool

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 118 · function

```
FWriteBuffer * UE::Trace::Private::Writer_GetPanicPool()
```

AST · строки 118–143

```
120 Объявляет — static FWriteBuffer* SPanicBuffer = []() { uint8 *Allocation = (uint8 *)Writer_MemoryAllocate( GPoolBlockSize, PLATFORM_CACHE_LINE_SIZE); #if TRACE_PRIVATE_STATISTICS AtomicAddRelaxed(&GTraceStatistics.BlockPoolAllocated, uint64(GPoolBlockSize)); #endif uint32 BufferSize = GPoolBlockSize - sizeof(FWriteBuffer); FWriteBuffer* PanicBuffer = (FWriteBuffer *)(Allocation + BufferSize); static_assert(GPoolBlockSize < UINT16_MAX); PanicBuffer->CursorMaskInv = 0; PanicBuffer->Size = uint16(BufferSize); PanicBuffer->NextBuffer = nullptr; PanicBuffer->NextThread = nullptr; PanicBuffer->SetCursor(Allocation); PanicBuffer->Reaped = Allocation; PanicBuffer->EtxOffset = 0 - int32(sizeof(FWriteBuffer)); // This mask will cause the cursor to stay at the start of // the buffer, without ever increasing PanicBuffer->CursorMaskInv = ~0; return PanicBuffer; }();
142 Возвращает SPanicBuffer
```

<a id="sym-1580038"></a>

## UE::Trace::Private::Writer_GetPanicPool::__anon69e402560102

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 121 · function

```
UE::Trace::Private::Writer_GetPanicPool::__anon69e402560102()
```

Лямбда AST · строки 121–141

```
120 Захват лямбды — []
122 Объявляет — uint8 *Allocation = (uint8 *)Writer_MemoryAllocate( GPoolBlockSize, PLATFORM_CACHE_LINE_SIZE);
124 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
125   Вызывает AtomicAddRelaxed(&GTraceStatistics.BlockPoolAllocated, uint64(GPoolBlockSize))
127 Объявляет — uint32 BufferSize = GPoolBlockSize - sizeof(FWriteBuffer);
128 Объявляет — FWriteBuffer* PanicBuffer = (FWriteBuffer *)(Allocation + BufferSize);
129 Операция — static_assert(GPoolBlockSize < UINT16_MAX);
130 Записывает в PanicBuffer->CursorMaskInv значение 0
131 Записывает в PanicBuffer->Size значение uint16(BufferSize)
132 Записывает в PanicBuffer->NextBuffer значение nullptr
133 Записывает в PanicBuffer->NextThread значение nullptr
134 Вызывает PanicBuffer->SetCursor(Allocation)
135 Записывает в PanicBuffer->Reaped значение Allocation
136 Записывает в PanicBuffer->EtxOffset значение 0 - int32(sizeof(FWriteBuffer))
139 Записывает в PanicBuffer->CursorMaskInv значение ~0
140 Возвращает PanicBuffer
```

<a id="sym-1580039"></a>

## UE::Trace::Private::Writer_AllocateBlockFromPool

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 146 · function

```
FWriteBuffer * UE::Trace::Private::Writer_AllocateBlockFromPool()
```

AST с фрагментами · строки 146–258

```
148 Объявляет — int32 ThrottleRestore = -1;
149 Операция — ON_SCOPE_EXIT { if (ThrottleRestore >= 0) { ThreadUnthrottle(ThrottleRestore); } }
156 Объявляет — auto ApplyThrottle = [&ThrottleRestore, Count=uint32(0)] () mutable { if (ThrottleRestore < 0 && Count++ > 0) { ThrottleRestore = ThreadThrottle(); } };
164 Объявляет — uint64 StallStart = 0;
165 Объявляет — FWriteBuffer* Ret;
166 Цикл с условием — while (true)
168   Вызывает ApplyThrottle()
171   Объявляет — FWriteBuffer* Owned = AtomicLoadRelaxed(&GPoolFreeList);
172   Если (Owned != nullptr)
174     Объявляет — FWriteBuffer* OwnedNext = AtomicLoadRelaxed(&(Owned->NextBuffer));
176     Если (!AtomicCompareExchangeAcquire(&GPoolFreeList, OwnedNext, Owned))
178       Вызывает PlatformYield()
179       Переходит к следующей итерации — continue;
184   Если (Owned != nullptr)
186     Вызывает AtomicSubRelaxed(&GTraceStatistics.BlockPoolFreeBlocks, 1u)
187     Записывает в Ret значение (FWriteBuffer*)Owned
188     Выходит из ближайшего цикла или switch — break;
194   Если ((AtomicLoadAcquire(&GPoolTotalAllocated) >= GPoolMaxSize))
196     Объявляет — const uint64 Ts = TimeGetRelativeTimestamp();
197     Записывает в StallStart значение StallStart ? StallStart : Ts
198     Объявляет — uint32 DurationMs = uint32(1000.f*(float(Ts - StallStart) / float(TimeGetFrequency())));
199     Если (DurationMs > GPoolLimitTimeoutMs)
204       Вызывает Panic()
205       Записывает в Ret значение Writer_GetPanicPool()
206       Выходит из ближайшего цикла или switch — break;
208     Переходит к следующей итерации — continue;
212   Объявляет — UPTRINT Futex = AtomicLoadRelaxed(&GPoolFutex);
213   Если (Futex || !AtomicCompareExchangeAcquire(&GPoolFutex, Futex + 1, Futex))
217     Вызывает ThreadSleep(0)
218     Переходит к следующей итерации — continue;
221   Объявляет — uint32 BlockCount = 0;
222   Объявляет — FPoolBlockList BlockList = Writer_AllocateBlockList(GPoolPageSize, BlockCount);
223   Записывает в Ret значение BlockList.Head
226   Цикл — for (auto* ListNode = BlockList.Tail;; PlatformYield())
228     Объявляет — FWriteBuffer* FreeListValue = AtomicLoadRelaxed(&GPoolFreeList);
229     Вызывает AtomicStoreRelaxed(&(ListNode->NextBuffer), FreeListValue)
231     Если (AtomicCompareExchangeRelease(&GPoolFreeList, Ret->NextBuffer, FreeListValue))
233       Вызывает AtomicAddRelaxed(&GTraceStatistics.BlockPoolFreeBlocks, BlockCount - 1)
235       Выходит из ближайшего цикла или switch — break;
240   Цикл — for (;; Private::PlatformYield())
242     Если (AtomicCompareExchangeRelease<UPTRINT>(&GPoolFutex, 0, 1))
244       Выходит из ближайшего цикла или switch — break;
248   Выходит из ближайшего цикла или switch — break;
251 Если (StallStart)
253   Объявляет — const uint64 StallEnd = TimeGetRelativeTimestamp();
254   Вызывает LogStall(StallStart, StallEnd)
257 Возвращает Ret
```

<a id="sym-1580040"></a>

## UE::Trace::Private::Writer_AllocateBlockFromPool::__anon69e402560202

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 156 · function

```
UE::Trace::Private::Writer_AllocateBlockFromPool::__anon69e402560202()
```

Лямбда AST · строки 156–161

```
156 Захват лямбды — [&ThrottleRestore, Count=uint32(0)]
157 Если (ThrottleRestore < 0 && Count++ > 0)
159   Записывает в ThrottleRestore значение ThreadThrottle()
```

<a id="sym-1580041"></a>

## UE::Trace::Private::Writer_FreeBlockListToPool

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 261 · function

```
void UE::Trace::Private::Writer_FreeBlockListToPool(FWriteBuffer * Head,FWriteBuffer * Tail)
```

AST · строки 261–273

```
263 Цикл — for (FWriteBuffer* ListNode = Tail;; PlatformYield())
265   Объявляет — FWriteBuffer* FreeListValue = AtomicLoadRelaxed(&GPoolFreeList);
266   Вызывает AtomicStoreRelaxed(&(ListNode->NextBuffer), FreeListValue)
268   Если (AtomicCompareExchangeRelease(&GPoolFreeList, Head, FreeListValue))
270     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1580042"></a>

## UE::Trace::Private::Writer_InitializePool

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 276 · function

```
void UE::Trace::Private::Writer_InitializePool()
```

AST · строки 276–280

```
278 Операция — static_assert(GPoolPageSize >= 0x10000, "Page growth must be >= 64KB");
279 Операция — static_assert(GPoolInitPageSize >= 0x10000, "Initial page size must be >= 64KB");
```

<a id="sym-1580043"></a>

## UE::Trace::Private::Writer_ShutdownPool

Source/Runtime/TraceLog/Private/Trace/BlockPool.cpp, строка 283 · function

```
void UE::Trace::Private::Writer_ShutdownPool()
```

AST · строки 283–297

```
287 Цикл — for (auto* Page = AtomicLoadRelaxed(&GPoolPageList); Page != nullptr;)
289   Объявляет — FPoolPage* NextPage = Page->NextPage;
290   Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
291     Вызывает AtomicSubRelease(&GTraceStatistics.BlockPoolAllocated, uint64(Page->AllocSize))
293   Вызывает AtomicSubRelease(&GPoolTotalAllocated, Page->AllocSize)
294   Вызывает Writer_MemoryFree(Page, Page->AllocSize)
295   Записывает в Page значение NextPage
```

<a id="sym-1580044"></a>

## UE::Trace::FTraceChannel::IsEnabled

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 22 · function

```
bool UE::Trace::FTraceChannel::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1580045"></a>

## UE::Trace::FTraceChannel::operator bool

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 23 · function

```
UE::Trace::FTraceChannel::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 23–23

```
23 Возвращает true
```

<a id="sym-1580046"></a>

## UE::Trace::UE_TRACE_EVENT_FIELD

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 33 · prototype

```
Trace,ChannelAnnounce,NoSync|Important UE::Trace::UE_TRACE_EVENT_FIELD(uint32,Id)
```

[Одноимённые определения макроса](macros.md#macro-1992)

<a id="sym-1580047"></a>

## UE::Trace::GetChannelHash

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 52 · function

```
uint32 UE::Trace::GetChannelHash(const ANSICHAR * Input,int32 Length)
```

AST · строки 52–68

```
56 Если (Length > 0 && (Input[Length - 1] | 0x20) == 's')
58   Операция — --Length
61 Объявляет — uint32 Result = 0x811c9dc5;
62 Цикл — for (; Length; ++Input, --Length)
64   Обновляет Result операцией ^= с *Input | 0x20
65   Обновляет Result операцией *= с 0x01000193
67 Возвращает Result
```

<a id="sym-1580048"></a>

## UE::Trace::GetChannelNameLength

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 71 · function

```
uint32 UE::Trace::GetChannelNameLength(const ANSICHAR * ChannelName)
```

AST · строки 71–84

```
74 Объявляет — size_t Len = uint32(strlen(ChannelName));
75 Если (Len > 7)
77   Если (strcmp(ChannelName + Len - 7, "Channel") == 0)
79     Обновляет Len операцией -= с 7
83 Возвращает uint32(Len)
```

<a id="sym-1580049"></a>

## UE::Trace::FChannel::Iter::~Iter

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 89 · function

```
UE::Trace::FChannel::Iter::~Iter()
```

Границы Ctags · строки 89–106

```
91 Если (Inner[2] == nullptr)
93   Завершает вызов без значения
96 Объявляет — using namespace Private;
97 Цикл — for (auto* Node = (FChannel*)Inner[2];; PlatformYield())
99   Объявляет — FChannel* OldHead = AtomicLoadRelaxed(&GHeadChannel);
100   Вызывает AtomicStoreRelaxed(&(Node->Next), OldHead)
101   Если (AtomicCompareExchangeRelaxed(&GHeadChannel, (FChannel*)Inner[1], OldHead))
103     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1580050"></a>

## UE::Trace::FChannel::Iter::GetNext

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 109 · function

```
const FChannel * UE::Trace::FChannel::Iter::GetNext()
```

Границы Ctags · строки 109–123

```
111 Объявляет — using namespace Private;
113 Объявляет — auto* Ret = (FChannel*)Inner[0];
114 Если (Ret != nullptr)
116   Записывает в Inner[0] значение AtomicLoadRelaxed(&Ret->Next)
117   Если (Inner[0] != nullptr)
119     Записывает в Inner[2] значение Inner[0]
122 Возвращает Ret
```

<a id="sym-1580051"></a>

## UE::Trace::FChannel::ReadNew

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 128 · function

```
FChannel::Iter UE::Trace::FChannel::ReadNew()
```

AST · строки 128–145

```
130 Объявляет — using namespace Private;
132 Объявляет — FChannel* List = AtomicLoadRelaxed(&GNewChannelList);
133 Если (List == nullptr)
135   Возвращает {}
138 Цикл с условием — while (!AtomicCompareExchangeAcquire(&GNewChannelList, (FChannel*)nullptr, List))
140   Вызывает PlatformYield()
141   Записывает в List значение AtomicLoadRelaxed(&GNewChannelList)
144 Возвращает { { List, List, List } }
```

<a id="sym-1580052"></a>

## UE::Trace::FChannel::Setup

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 148 · function

```
void UE::Trace::FChannel::Setup(const ANSICHAR * InChannelName,const InitArgs & InArgs)
```

AST · строки 148–174

```
150 Объявляет — using namespace Private;
152 Записывает в Name.Ptr значение InChannelName
153 Записывает в Name.Len значение GetChannelNameLength(Name.Ptr)
154 Записывает в Name.Hash значение GetChannelHash(Name.Ptr, Name.Len)
155 Записывает в Args значение InArgs
158 Цикл — for (;; PlatformYield())
160   Объявляет — FChannel* HeadChannel = AtomicLoadRelaxed(&GNewChannelList);
161   Вызывает AtomicStoreRelaxed(&Next, HeadChannel)
162   Если (AtomicCompareExchangeRelease(&GNewChannelList, this, Next))
164     Выходит из ближайшего цикла или switch — break;
170 Если (GChannelsInitialized)
172   Записывает в Enabled значение -1
```

<a id="sym-1580053"></a>

## UE::Trace::FChannel::Announce

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 177 · function

```
void UE::Trace::FChannel::Announce() const
```

AST · строки 177–186

```
179 Ветка препроцессора — #if TRACE_PRIVATE_FULL_ENABLED
180   Операция — UE_TRACE_LOG(Trace, ChannelAnnounce, TraceLogChannel, Name.Len * sizeof(ANSICHAR)) << ChannelAnnounce.Id(Name.Hash) << ChannelAnnounce.IsEnabled(IsEnabled()) << ChannelAnnounce.ReadOnly(Args.bReadOnly) << ChannelAnnounce.Name(Name.Ptr, Name.Len)
```

<a id="sym-1580054"></a>

## UE::Trace::FChannel::Initialize

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 189 · function

```
void UE::Trace::FChannel::Initialize()
```

AST · строки 189–198

```
196 Вызывает ToggleAllInternal(false, false)
197 Записывает в GChannelsInitialized значение true
```

<a id="sym-1580055"></a>

## UE::Trace::FChannel::ToggleAll

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 201 · function

```
void UE::Trace::FChannel::ToggleAll(bool bEnabled)
```

Передаёт управление ToggleAllInternal с аргументами bEnabled, true. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает ToggleAllInternal(bEnabled, true)
```

<a id="sym-1580056"></a>

## UE::Trace::FChannel::ToggleAllInternal

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 207 · function

```
void UE::Trace::FChannel::ToggleAllInternal(bool bEnabled,bool bIssueCallback)
```

AST · строки 207–223

```
209 Объявляет — using namespace Private;
211 Объявляет — FChannel* ChannelLists[] = { AtomicLoadAcquire(&GNewChannelList), AtomicLoadAcquire(&GHeadChannel), };
216 Перебор — for (FChannel* Channel : ChannelLists)
218   Цикл — for (; Channel != nullptr; Channel = AtomicLoadRelaxed(&Channel->Next))
220     Вызывает Channel->ToggleInternal(bEnabled, bIssueCallback)
```

<a id="sym-1580057"></a>

## UE::Trace::FChannel::PanicDisableAll

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 226 · function

```
void UE::Trace::FChannel::PanicDisableAll()
```

AST · строки 226–242

```
228 Объявляет — using namespace Private;
230 Объявляет — FChannel* ChannelLists[] = { AtomicLoadAcquire(&GNewChannelList), AtomicLoadAcquire(&GHeadChannel), };
235 Перебор — for (FChannel* Channel : ChannelLists)
237   Цикл — for (; Channel != nullptr; Channel = AtomicLoadRelaxed(&Channel->Next))
239     Вызывает AtomicStoreRelaxed(&Channel->Enabled, -1)
```

<a id="sym-1580058"></a>

## UE::Trace::FChannel::FindChannel

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 245 · function

```
FChannel * UE::Trace::FChannel::FindChannel(const ANSICHAR * ChannelName)
```

AST · строки 245–269

```
247 Объявляет — using namespace Private;
249 Объявляет — const uint32 ChannelNameLen = GetChannelNameLength(ChannelName);
250 Объявляет — const uint32 ChannelNameHash = GetChannelHash(ChannelName, ChannelNameLen);
252 Объявляет — FChannel* ChannelLists[] = { AtomicLoadAcquire(&GNewChannelList), AtomicLoadAcquire(&GHeadChannel), };
257 Перебор — for (FChannel* Channel : ChannelLists)
259   Цикл — for (; Channel != nullptr; Channel = AtomicLoadRelaxed(&Channel->Next))
261     Если (Channel->Name.Hash == ChannelNameHash)
263       Возвращает Channel
268 Возвращает nullptr
```

<a id="sym-1580059"></a>

## UE::Trace::FChannel::FindChannel

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 272 · function

```
FChannel * UE::Trace::FChannel::FindChannel(FChannelId ChannelId)
```

AST · строки 272–293

```
274 Объявляет — using namespace Private;
276 Объявляет — FChannel* ChannelLists[] = { AtomicLoadAcquire(&GNewChannelList), AtomicLoadAcquire(&GHeadChannel), };
281 Перебор — for (FChannel* Channel : ChannelLists)
283   Цикл — for (; Channel != nullptr; Channel = AtomicLoadRelaxed(&Channel->Next))
285     Если (Channel->Name.Hash == ChannelId)
287       Возвращает Channel
292 Возвращает nullptr
```

<a id="sym-1580060"></a>

## UE::Trace::FChannel::EnumerateChannels

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 296 · function

```
void UE::Trace::FChannel::EnumerateChannels(ChannelIterCallback Func,void * User)
```

AST · строки 296–322

```
298 Объявляет — using namespace Private;
299 Объявляет — FChannel* ChannelLists[] = { AtomicLoadAcquire(&GNewChannelList), AtomicLoadAcquire(&GHeadChannel), };
305 Объявляет — FChannelInfo Info;
306 Перебор — for (FChannel* Channel : ChannelLists)
308   Цикл — for (; Channel != nullptr; Channel = AtomicLoadRelaxed(&Channel->Next))
310     Записывает в Info.Name значение Channel->Name.Ptr
311     Записывает в Info.Desc значение Channel->Args.Desc
312     Записывает в Info.bIsEnabled значение Channel->IsEnabled()
313     Записывает в Info.bIsReadOnly значение Channel->Args.bReadOnly
314     Записывает в Info.Id значение Channel->Name.Hash
315     Объявляет — bool Result = Func(Info, User);
316     Если (!Result)
318       Завершает вызов без значения
```

<a id="sym-1580061"></a>

## UE::Trace::FChannel::Toggle

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 325 · function

```
bool UE::Trace::FChannel::Toggle(bool bEnabled,const TCHAR ** OutReason)
```

Возвращает результат ToggleInternal с аргументами bEnabled, true, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает ToggleInternal(bEnabled, true, OutReason)
```

<a id="sym-1580062"></a>

## UE::Trace::FChannel::ToggleInternal

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 331 · function

```
bool UE::Trace::FChannel::ToggleInternal(bool bEnabled,bool bIssueCallback,const TCHAR ** OutReason)
```

AST · строки 331–361

```
333 Объявляет — using namespace Private;
335 Объявляет — Private::FLock ScopedLock(&Lock);
336 Если (ScopedLock.TimedOut())
338   Объявляет — static const TCHAR* TimedOutError = TEXT("Timed out waiting for lock");
339   Если (OutReason)
341     Записывает в *OutReason значение TimedOutError
343   Возвращает IsEnabled()
346 Объявляет — bool bCanToggle = bIssueCallback ? OnToggle(bEnabled, OutReason) : true;
347 Если (bCanToggle)
349   Вызывает AtomicStoreRelaxed(&Enabled, bEnabled ? 1 : -1)
351   Ветка препроцессора — #if TRACE_PRIVATE_FULL_ENABLED
352     Операция — UE_TRACE_LOG(Trace, ChannelToggle, TraceLogChannel) << ChannelToggle.Id(Name.Hash) << ChannelToggle.IsEnabled(IsEnabled())
357   Вызывает OnToggled(bEnabled)
360 Возвращает IsEnabled()
```

<a id="sym-1580063"></a>

## UE::Trace::FChannel::Toggle

Source/Runtime/TraceLog/Private/Trace/Channel.cpp, строка 364 · function

```
bool UE::Trace::FChannel::Toggle(const ANSICHAR * ChannelName,bool bEnabled)
```

AST · строки 364–371

```
366 Если (FChannel* Channel = FChannel::FindChannel(ChannelName))
368   Возвращает Channel->ToggleInternal(bEnabled, true)
370 Возвращает false
```

<a id="sym-1580064"></a>

## UE::Trace::Private::GetEncodeMaxSize

Source/Runtime/TraceLog/Private/Trace/Codec.cpp, строка 32 · function

```
uint32 UE::Trace::Private::GetEncodeMaxSize(uint32 InputSize)
```

AST · строки 32–36

```
35 Возвращает LZ4_COMPRESSBOUND(InputSize) + WILDCOPYLENGTH
```

<a id="sym-1580065"></a>

## UE::Trace::Private::Encode

Source/Runtime/TraceLog/Private/Trace/Codec.cpp, строка 39 · function

```
int32 UE::Trace::Private::Encode(const void * Src,int32 SrcSize,void * Dest,int32 DestSize)
```

AST с фрагментами · строки 39–43

```
41 Объявляет — constexpr int Acceleration = 1;
42 Возвращает TRACE_PRIVATE_LZ4_NAMESPACE LZ4_compress_fast((const char*)Src, (char*)Dest, SrcSize, DestSize, Acceleration)
```

<a id="sym-1580066"></a>

## UE::Trace::Private::EncodeInstr

Source/Runtime/TraceLog/Private/Trace/Codec.cpp, строка 46 · function

```
int32 UE::Trace::Private::EncodeInstr(const void * Src,int32 SrcSize,void * Dest,int32 DestSize)
```

AST · строки 46–59

```
48 Ветка препроцессора — #if TRACE_PRIVATE_MINIMAL_ENABLED
49   Объявляет — FProfilerScope _(__func__);
51 Объявляет — int Result = Encode(Src, SrcSize, Dest, DestSize);
52 Ветка препроцессора — #if UE_TRACE_ENABLED
53   Если (!Result)
55     Вызывает UE_TRACE_MESSAGE_F(CompressionError, "LZ4 failed to compress %d bytes (dest %d bytes).", SrcSize, DestSize)
58 Возвращает Result
```

<a id="sym-1580067"></a>

## UE::Trace::Private::Decode

Source/Runtime/TraceLog/Private/Trace/Codec.cpp, строка 62 · function

```
int32 UE::Trace::Private::Decode(const void * Src,int32 SrcSize,void * Dest,int32 DestSize)
```

AST с фрагментами · строки 62–65

```
64 Возвращает TRACE_PRIVATE_LZ4_NAMESPACE LZ4_decompress_safe((const char*)Src, (char*)Dest, SrcSize, DestSize)
```

<a id="sym-1580068"></a>

## UE::Trace::Private::Writer_SendTo

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 21 · prototype

```
bool UE::Trace::Private::Writer_SendTo(const ANSICHAR *,uint32=0,uint32=0)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580730)

<a id="sym-1580069"></a>

## UE::Trace::Private::Writer_WriteTo

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 22 · prototype

```
bool UE::Trace::Private::Writer_WriteTo(const ANSICHAR *,uint32=0)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580731)

<a id="sym-1580070"></a>

## UE::Trace::Private::Writer_Stop

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 23 · prototype

```
bool UE::Trace::Private::Writer_Stop()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580745)

<a id="sym-1580071"></a>

## UE::Trace::Private::Writer_ControlHash

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 60 · function

```
uint32 UE::Trace::Private::Writer_ControlHash(const ANSICHAR * Word)
```

AST · строки 60–65

```
62 Объявляет — uint32 Hash = 5381;
63 Цикл — for (; *Word; (Hash = (Hash * 33) ^ *Word), ++Word)
63   Операция — ;
64 Возвращает Hash
```

<a id="sym-1580072"></a>

## UE::Trace::Private::Writer_ControlAddCommand

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 68 · function

```
bool UE::Trace::Private::Writer_ControlAddCommand(const ANSICHAR * Name,void * Param,void (* Thunk)(void *,uint32,ANSICHAR const * const *))
```

AST · строки 68–81

```
73 Если (GControlCommands.Count >= FControlCommands::Max)
75   Возвращает false
78 Объявляет — uint32 Index = GControlCommands.Count++;
79 Записывает в GControlCommands.Commands[Index] значение { Writer_ControlHash(Name), Param, Thunk }
80 Возвращает true
```

<a id="sym-1580073"></a>

## UE::Trace::Private::Writer_ControlDispatch

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 84 · function

```
bool UE::Trace::Private::Writer_ControlDispatch(uint32 ArgC,ANSICHAR const * const * ArgV)
```

AST · строки 84–106

```
86 Если (ArgC == 0)
88   Возвращает false
91 Объявляет — uint32 Hash = Writer_ControlHash(ArgV[0]);
92 Операция — --ArgC
93 Операция — ++ArgV
95 Цикл — for (int i = 0, n = GControlCommands.Count; i < n; ++i)
97   Объявляет — const auto& Command = GControlCommands.Commands[i];
98   Если (Command.Hash == Hash)
100     Вызывает Command.Thunk(Command.Param, ArgC, ArgV)
101     Возвращает true
105 Возвращает false
```

<a id="sym-1580074"></a>

## UE::Trace::Private::Writer_ControlListen

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 109 · function

```
bool UE::Trace::Private::Writer_ControlListen()
```

AST · строки 109–138

```
111 Записывает в GControlListen значение TcpSocketListen(GControlPort)
112 Если (!GControlListen)
114   Объявляет — uint32 Seed = uint32(TimeGetTimestamp());
115   Цикл — for (uint32 i = 0; i < 10 && !GControlListen; Seed *= 13, ++i)
117     Объявляет — uint16 Port((Seed & 0x1fff) + 0x8000);
118     Записывает в GControlListen значение TcpSocketListen(Port)
119     Если (GControlListen)
121       Записывает в GControlPort значение Port
122       Выходит из ближайшего цикла или switch — break;
127 Если (!GControlListen)
131   Записывает в GControlState значение EControlState::Failed
132   Возвращает false
135 Вызывает UE_TRACE_MESSAGE_F(Display, "Control listening on port %u", GControlPort)
136 Записывает в GControlState значение EControlState::Listening
137 Возвращает true
```

<a id="sym-1580075"></a>

## UE::Trace::Private::Writer_ControlAccept

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 141 · function

```
bool UE::Trace::Private::Writer_ControlAccept()
```

AST · строки 141–159

```
143 Объявляет — UPTRINT Socket;
144 Объявляет — int Return = TcpSocketAccept(GControlListen, Socket);
145 Если (Return <= 0)
147   Если (Return == -1)
149     Вызывает IoClose(GControlListen)
150     Записывает в GControlListen значение 0
151     Записывает в GControlState значение EControlState::Failed
153   Возвращает false
156 Записывает в GControlState значение EControlState::Accepted
157 Записывает в GControlSocket значение Socket
158 Возвращает true
```

<a id="sym-1580076"></a>

## UE::Trace::Private::Writer_ControlRecv

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 162 · function

```
void UE::Trace::Private::Writer_ControlRecv()
```

AST · строки 162–252

```
167 Объявляет — ANSICHAR Buffer[512];
168 Объявляет — ANSICHAR* __restrict Head = Buffer;
169 Цикл с условием — while (TcpSocketHasData(GControlSocket))
171   Объявляет — int32 ReadSize = int32(UPTRINT(Buffer + sizeof(Buffer) - Head));
172   Объявляет — int32 Recvd = IoRead(GControlSocket, Head, ReadSize);
173   Если (Recvd <= 0)
175     Вызывает IoClose(GControlSocket)
176     Записывает в GControlSocket значение 0
177     Записывает в GControlState значение EControlState::Listening
178     Выходит из ближайшего цикла или switch — break;
181   Обновляет Head операцией += с Recvd
183   Объявляет — enum EParseState { CrLfSkip, WhitespaceSkip, Word, } ParseState = EParseState::CrLfSkip;
190   Объявляет — uint32 ArgC = 0;
191   Объявляет — const ANSICHAR* ArgV[16];
193   Объявляет — const ANSICHAR* __restrict Spent = Buffer;
194   Цикл — for (ANSICHAR* __restrict Cursor = Buffer; Cursor < Head; ++Cursor)
196     Выбор ветви — switch (ParseState)
198       Ветка EParseState::CrLfSkip
199         Если (*Cursor == '\n' || *Cursor == '\r')
201           Переходит к следующей итерации — continue;
203         Записывает в ParseState значение EParseState::WhitespaceSkip
206       Ветка EParseState::WhitespaceSkip
207         Если (*Cursor == ' ' || *Cursor == '\0')
209           Переходит к следующей итерации — continue;
212         Если (ArgC < UE_ARRAY_COUNT(ArgV))
214           Записывает в ArgV[ArgC] значение Cursor
215           Операция — ++ArgC
218         Записывает в ParseState значение EParseState::Word
221       Ветка EParseState::Word
222         Если (*Cursor == ' ' || *Cursor == '\0')
224           Записывает в *Cursor значение '\0'
225           Записывает в ParseState значение EParseState::WhitespaceSkip
226           Переходит к следующей итерации — continue;
229         Если (*Cursor == '\r' || *Cursor == '\n')
231           Записывает в *Cursor значение '\0'
233           Вызывает Writer_ControlDispatch(ArgC, ArgV)
235           Записывает в ArgC значение 0
236           Записывает в Spent значение Cursor + 1
237           Записывает в ParseState значение EParseState::CrLfSkip
238           Переходит к следующей итерации — continue;
241         Выходит из ближайшего цикла или switch — break;
245   Объявляет — int32 UnspentSize = int32(UPTRINT(Head - Spent));
246   Если (UnspentSize)
248     Вызывает memmove(Buffer, Spent, UnspentSize)
250   Записывает в Head значение Buffer + UnspentSize
```

<a id="sym-1580077"></a>

## UE::Trace::Private::Writer_GetControlPort

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 255 · function

```
uint32 UE::Trace::Private::Writer_GetControlPort()
```

AST · строки 255–258

```
257 Возвращает GControlPort
```

<a id="sym-1580078"></a>

## UE::Trace::Private::Writer_UpdateControl

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 261 · function

```
void UE::Trace::Private::Writer_UpdateControl()
```

AST · строки 261–283

```
263 Выбор ветви — switch (GControlState)
265   Ветка EControlState::Closed
266     Если (!Writer_ControlListen())
268       Выходит из ближайшего цикла или switch — break;
272   Ветка EControlState::Listening
273     Если (!Writer_ControlAccept())
275       Выходит из ближайшего цикла или switch — break;
279   Ветка EControlState::Accepted
280     Вызывает Writer_ControlRecv()
281     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1580079"></a>

## UE::Trace::Private::Writer_InitializeControl

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 286 · function

```
void UE::Trace::Private::Writer_InitializeControl()
```

AST с фрагментами · строки 286–354

```
288 Вызывает Writer_ControlAddCommand("SendTo", nullptr, [] (void*, uint32 ArgC, ANSICHAR const* const* ArgV) { if (ArgC > 0) { const ANSICHAR* Host = ArgV[0]; uint32 Port = 0; uint32 Flags = 0; constexpr SIZE_T HostNameBufferSize = 256; ANSICHAR HostNameBuffer[HostNameBufferSize] = {}; const ANSICHAR* PortStr = FPlatformString::Strchr(Host, ':'); if (PortStr) { ++PortStr; SIZE_T MaxLen = SIZE_T(PTRINT(PortStr - Host)); if (MaxLen > HostNameBufferSize) { MaxLen = HostNameBufferSize; } PRAGMA_DISABLE_DEPRECATION_WARNINGS // We can't use FPlatformString::Strncpy because of circular module dependencies
					strncpy(HostNameBuffer, ArgV[0], MaxLen);
					HostNameBuffer[MaxLen - 1] = '\0'; PRAGMA_ENABLE_DEPRECATION_WARNINGS Host = HostNameBuffer; Port = uint32(FPlatformString::Atoi(PortStr)); } Writer_SendTo(Host, Flags, Port); } } )
322 Вызывает Writer_ControlAddCommand("Stop", nullptr, [] (void*, uint32 ArgC, ANSICHAR const* const* ArgV) { Writer_Stop(); } )
329 Вызывает Writer_ControlAddCommand("ToggleChannels", nullptr, [] (void*, uint32 ArgC, ANSICHAR const* const* ArgV) { if (ArgC < 2) { return; } const size_t BufferSize = 512; ANSICHAR Channels[BufferSize] = {}; ANSICHAR* Ctx; const bool bState = (ArgV[1][0] != '0'); PRAGMA_DISABLE_DEPRECATION_WARNINGS // We can't use FPlatformString::Strncpy because of circular module dependencies
			strncpy(Channels, ArgV[0], BufferSize);
			Channels[BufferSize - 1] = '\0'; PRAGMA_ENABLE_DEPRECATION_WARNINGS ANSICHAR* Channel = FCStringAnsi::Strtok(Channels, ",", &Ctx); while (Channel) { FChannel::Toggle(Channel, bState); Channel = FCStringAnsi::Strtok(nullptr, ",", &Ctx); } } )
```

<a id="sym-1580080"></a>

## UE::Trace::Private::Writer_InitializeControl::__anonf67141720302

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 290 · function

```
UE::Trace::Private::Writer_InitializeControl::__anonf67141720302(void*, uint32 ArgC, ANSICHAR const* const* ArgV)
```

Лямбда AST · строки 290–319

```
289 Захват лямбды — []
291 Если (ArgC > 0)
293   Объявляет — const ANSICHAR* Host = ArgV[0];
294   Объявляет — uint32 Port = 0;
295   Объявляет — uint32 Flags = 0;
297   Объявляет — constexpr SIZE_T HostNameBufferSize = 256;
298   Объявляет — ANSICHAR HostNameBuffer[HostNameBufferSize] = {};
299   Объявляет — const ANSICHAR* PortStr = FPlatformString::Strchr(Host, ':');
300   Если (PortStr)
302     Операция — ++PortStr
303     Объявляет — SIZE_T MaxLen = SIZE_T(PTRINT(PortStr - Host));
304     Если (MaxLen > HostNameBufferSize)
306       Записывает в MaxLen значение HostNameBufferSize
308     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // We can't use FPlatformString::Strncpy because of circular module dependencies strncpy(HostNameBuffer, ArgV[0], MaxLen);
311     Записывает в HostNameBuffer[MaxLen - 1] значение '\0'
312     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Host = HostNameBuffer;
314     Записывает в Port значение uint32(FPlatformString::Atoi(PortStr))
317   Вызывает Writer_SendTo(Host, Flags, Port)
```

<a id="sym-1580081"></a>

## UE::Trace::Private::Writer_InitializeControl::__anonf67141720402

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 324 · function

```
UE::Trace::Private::Writer_InitializeControl::__anonf67141720402(void*, uint32 ArgC, ANSICHAR const* const* ArgV)
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — []
325 Вызывает Writer_Stop()
```

<a id="sym-1580082"></a>

## UE::Trace::Private::Writer_InitializeControl::__anonf67141720502

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 331 · function

```
UE::Trace::Private::Writer_InitializeControl::__anonf67141720502(void*, uint32 ArgC, ANSICHAR const* const* ArgV)
```

Лямбда AST с фрагментами · строки 331–352

```
330 Захват лямбды — []
332 Если (ArgC < 2)
334   Завершает вызов без значения
337 Объявляет — const size_t BufferSize = 512;
338 Объявляет — ANSICHAR Channels[BufferSize] = {};
339 Объявляет — ANSICHAR* Ctx;
340 Объявляет — const bool bState = (ArgV[1][0] != '0');
341 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // We can't use FPlatformString::Strncpy because of circular module dependencies strncpy(Channels, ArgV[0], BufferSize);
344 Записывает в Channels[BufferSize - 1] значение '\0'
345 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ANSICHAR* Channel = FCStringAnsi::Strtok(Channels, ",", &Ctx);
347 Цикл с условием — while (Channel)
349   Вызывает FChannel::Toggle(Channel, bState)
350   Записывает в Channel значение FCStringAnsi::Strtok(nullptr, ",", &Ctx)
```

<a id="sym-1580083"></a>

## UE::Trace::Private::Writer_ShutdownControl

Source/Runtime/TraceLog/Private/Trace/Control.cpp, строка 357 · function

```
void UE::Trace::Private::Writer_ShutdownControl()
```

AST · строки 357–364

```
359 Если (GControlListen)
361   Вызывает IoClose(GControlListen)
362   Записывает в GControlListen значение 0
```

<a id="sym-1580084"></a>

## UE::Trace::Private::ThreadCreate

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 22 · function

```
UPTRINT UE::Trace::Private::ThreadCreate(const ANSICHAR * Name,void (* Entry)())
```

AST · строки 22–37

```
24 Объявляет — void* (*PthreadThunk)(void*) = [] (void* Param) -> void * { typedef void (*EntryType)(void); pthread_setname_np(pthread_self(), "Trace"); (EntryType(Param))(); return nullptr; };
31 Объявляет — pthread_t ThreadHandle;
32 Если (pthread_create(&ThreadHandle, nullptr, PthreadThunk, reinterpret_cast<void *>(Entry)) != 0)
34   Возвращает 0
36 Возвращает static_cast<UPTRINT>(ThreadHandle)
```

<a id="sym-1580085"></a>

## UE::Trace::Private::ThreadCreate::__anond200a2530102

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 24 · function

```
void * UE::Trace::Private::ThreadCreate::__anond200a2530102(void* Param)
```

Лямбда AST · строки 24–29

```
24 Захват лямбды — []
25 Операция — typedef void (*EntryType)(void);
26 Вызывает pthread_setname_np(pthread_self(), "Trace")
27 Вызывает (EntryType(Param))()
28 Возвращает nullptr
```

<a id="sym-1580086"></a>

## UE::Trace::Private::ThreadSleep

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 40 · function

```
void UE::Trace::Private::ThreadSleep(uint32 Milliseconds)
```

Передаёт управление usleep с аргументами Milliseconds * 1000U. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает usleep(Milliseconds * 1000U)
```

<a id="sym-1580087"></a>

## UE::Trace::Private::ThreadJoin

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 46 · function

```
void UE::Trace::Private::ThreadJoin(UPTRINT Handle)
```

AST · строки 46–49

```
48 Вызывает pthread_join(static_cast<pthread_t>(Handle), nullptr)
```

<a id="sym-1580088"></a>

## UE::Trace::Private::ThreadDestroy

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 52 · function

```
void UE::Trace::Private::ThreadDestroy(UPTRINT Handle)
```

AST · строки 52–55

```
53 Пустое тело функции.
```

<a id="sym-1580089"></a>

## UE::Trace::Private::TimeGetFrequency

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 60 · function

```
uint64 UE::Trace::Private::TimeGetFrequency()
```

AST · строки 60–63

```
62 Возвращает 1000000ull
```

<a id="sym-1580090"></a>

## UE::Trace::Private::TimeGetTimestamp

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 66 · function

```
uint64 UE::Trace::Private::TimeGetTimestamp()
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED && PLATFORM_ANDROID
```

AST · строки 66–72

```
69 Объявляет — struct timespec TimeSpec;
70 Вызывает clock_gettime(CLOCK_MONOTONIC, &TimeSpec)
71 Возвращает static_cast<uint64>(static_cast<uint64>(TimeSpec.tv_sec) * 1000000ULL + static_cast<uint64>(TimeSpec.tv_nsec) / 1000ULL)
```

<a id="sym-1580091"></a>

## UE::Trace::Private::TcpSocketNative

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 76 · function

```
int UE::Trace::Private::TcpSocketNative(UPTRINT Socket)
```

Возвращает результат int с аргументами Socket-1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает int(Socket-1)
```

<a id="sym-1580092"></a>

## UE::Trace::Private::TcpSocketSetNonBlockingInternal

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 82 · function

```
bool UE::Trace::Private::TcpSocketSetNonBlockingInternal(int Socket,bool bNonBlocking)
```

AST · строки 82–92

```
84 Объявляет — int Flags = fcntl(Socket, F_GETFL, 0);
85 Если (Flags == -1)
87   Возвращает false
90 Записывает в Flags значение bNonBlocking ? (Flags|O_NONBLOCK) : (Flags & ~O_NONBLOCK)
91 Возвращает fcntl(Socket, F_SETFL, Flags) >= 0
```

<a id="sym-1580093"></a>

## UE::Trace::Private::TcpSocketSetNonBlocking

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 95 · function

```
bool UE::Trace::Private::TcpSocketSetNonBlocking(UPTRINT Socket,bool bNonBlocking)
```

AST · строки 95–99

```
97 Объявляет — int Inner = TcpSocketNative(Socket);
98 Возвращает TcpSocketSetNonBlockingInternal(Inner, bNonBlocking)
```

<a id="sym-1580094"></a>

## UE::Trace::Private::TcpSocketConnect

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 102 · function

```
UPTRINT UE::Trace::Private::TcpSocketConnect(const ANSICHAR * Host,uint16 Port)
```

AST · строки 102–129

```
104 Объявляет — int Socket = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
105 Если (Socket < 0)
107   Возвращает 0
110 Объявляет — sockaddr_in SockAddr;
111 Записывает в SockAddr.sin_family значение AF_INET
112 Записывает в SockAddr.sin_addr.s_addr значение inet_addr(Host)
113 Записывает в SockAddr.sin_port значение htons(Port)
115 Объявляет — int Result = connect(Socket, (sockaddr*)&SockAddr, sizeof(SockAddr));
116 Если (Result < 0)
118   Вызывает close(Socket)
119   Возвращает 0
122 Если (!TcpSocketSetNonBlockingInternal(Socket, false))
124   Вызывает close(Socket)
125   Возвращает 0
128 Возвращает UPTRINT(Socket + 1)
```

<a id="sym-1580095"></a>

## UE::Trace::Private::TcpSocketListen

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 132 · function

```
UPTRINT UE::Trace::Private::TcpSocketListen(uint16 Port)
```

AST · строки 132–165

```
134 Объявляет — int Socket = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
135 Если (Socket < 0)
137   Возвращает 0
140 Объявляет — sockaddr_in SockAddr;
141 Записывает в SockAddr.sin_family значение AF_INET
142 Записывает в SockAddr.sin_addr.s_addr значение 0
143 Записывает в SockAddr.sin_port значение htons(Port)
144 Объявляет — int Result = bind(Socket, reinterpret_cast<sockaddr*>(&SockAddr), sizeof(SockAddr));
145 Если (Result < 0)
147   Вызывает close(Socket)
148   Возвращает 0
151 Записывает в Result значение listen(Socket, 1)
152 Если (Result < 0)
154   Вызывает close(Socket)
155   Возвращает 0
158 Если (!TcpSocketSetNonBlockingInternal(Socket, true))
160   Вызывает close(Socket)
161   Возвращает 0
164 Возвращает UPTRINT(Socket + 1)
```

<a id="sym-1580096"></a>

## UE::Trace::Private::TcpSocketAccept

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 168 · function

```
int32 UE::Trace::Private::TcpSocketAccept(UPTRINT Socket,UPTRINT & Out,bool bAsNonBlocking)
```

AST · строки 168–186

```
170 Объявляет — int Inner = TcpSocketNative(Socket);
172 Записывает в Inner значение accept(Inner, nullptr, nullptr)
173 Если (Inner < 0)
175   Возвращает (errno == EAGAIN || errno == EWOULDBLOCK) - 1
178 Если (!TcpSocketSetNonBlockingInternal(Inner, bAsNonBlocking))
180   Вызывает close(Inner)
181   Возвращает 0
184 Записывает в Out значение UPTRINT(Inner + 1)
185 Возвращает 1
```

<a id="sym-1580097"></a>

## UE::Trace::Private::TcpSocketHasData

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 189 · function

```
bool UE::Trace::Private::TcpSocketHasData(UPTRINT Socket)
```

AST · строки 189–197

```
191 Объявляет — int Inner = TcpSocketNative(Socket);
192 Объявляет — fd_set FdSet;
193 Вызывает FD_ZERO(&FdSet)
194 Вызывает FD_SET(Inner, &FdSet)
195 Объявляет — timeval TimeVal = {};
196 Возвращает (select(Inner + 1, &FdSet, nullptr, nullptr, &TimeVal) != 0)
```

<a id="sym-1580098"></a>

## UE::Trace::Private::TcpSocketPeerName

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 201 · function

```
bool UE::Trace::Private::TcpSocketPeerName(UPTRINT Socket,char * Name,uint32 NameSize)
```

AST · строки 201–217

```
203 Объявляет — int Inner = TcpSocketNative(Socket);
204 Объявляет — sockaddr_storage Addr;
205 Объявляет — socklen_t AddrLen = sizeof(Addr);
207 Вызывает getpeername(Inner, (sockaddr*) &Addr, &AddrLen)
208 Если (Addr.ss_family != AF_INET)
210   Возвращает false
213 Объявляет — sockaddr_in* Ip4Addr = (sockaddr_in*) &Addr;
214 Вызывает inet_ntop(AF_INET, &Ip4Addr->sin_addr, Name, NameSize)
216 Возвращает true
```

<a id="sym-1580099"></a>

## UE::Trace::Private::IoWrite

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 220 · function

```
bool UE::Trace::Private::IoWrite(UPTRINT Handle,const void * Data,uint32 Size)
```

AST · строки 220–224

```
222 Объявляет — int Inner = int(Handle) - 1;
223 Возвращает write(Inner, Data, Size) == Size
```

<a id="sym-1580100"></a>

## UE::Trace::Private::IoRead

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 227 · function

```
int32 UE::Trace::Private::IoRead(UPTRINT Handle,void * Data,uint32 Size)
```

AST · строки 227–231

```
229 Объявляет — int Inner = int(Handle) - 1;
230 Возвращает read(Inner, Data, Size)
```

<a id="sym-1580101"></a>

## UE::Trace::Private::IoClose

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 234 · function

```
void UE::Trace::Private::IoClose(UPTRINT Handle)
```

AST · строки 234–238

```
236 Объявляет — int Inner = int(Handle) - 1;
237 Вызывает close(Inner)
```

<a id="sym-1580102"></a>

## UE::Trace::Private::FileOpen

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 241 · function

```
UPTRINT UE::Trace::Private::FileOpen(const ANSICHAR * Path)
```

AST · строки 241–253

```
243 Объявляет — int Flags = O_CREAT|O_WRONLY|O_TRUNC;
244 Объявляет — int Mode = S_IRUSR|S_IWUSR|S_IRGRP|S_IWGRP|S_IROTH|S_IWOTH;
246 Объявляет — int Out = open(Path, Flags, Mode);
247 Если (Out < 0)
249   Возвращает 0
252 Возвращает UPTRINT(Out + 1)
```

<a id="sym-1580103"></a>

## UE::Trace::Private::GetLastErrorCode

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 256 · function

```
int32 UE::Trace::Private::GetLastErrorCode()
```

AST · строки 256–259

```
258 Возвращает errno
```

<a id="sym-1580104"></a>

## UE::Trace::Private::GetErrorMessage

Source/Runtime/TraceLog/Private/Trace/Detail/Android/AndroidTrace.cpp, строка 262 · function

```
bool UE::Trace::Private::GetErrorMessage(char * OutBuffer,uint32 BufferSize,int32 ErrorCode)
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED && PLATFORM_ANDROID
```

AST · строки 262–268

```
264 Объявляет — const char* ErrorMessage = strerror(ErrorCode);
265 Объявляет — const bool bResult = strncpy(OutBuffer, ErrorMessage, BufferSize) != 0;
266 Записывает в OutBuffer[BufferSize-1] значение 0
267 Возвращает bResult
```

<a id="sym-1580105"></a>

## UE::Trace::Private::ThreadCreate

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 28 · function

```
UPTRINT UE::Trace::Private::ThreadCreate(const ANSICHAR * Name,void (* Entry)())
```

AST · строки 28–42

```
30 Объявляет — void* (*PthreadThunk)(void*) = [] (void* Param) -> void * { typedef void (*EntryType)(void); (EntryType(Param))(); return nullptr; };
36 Объявляет — pthread_t ThreadHandle;
37 Если (pthread_create(&ThreadHandle, nullptr, PthreadThunk, reinterpret_cast<void *>(Entry)) != 0)
39   Возвращает 0
41 Возвращает reinterpret_cast<UPTRINT>(ThreadHandle)
```

<a id="sym-1580106"></a>

## UE::Trace::Private::ThreadCreate::__anondaabbc750102

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 30 · function

```
void * UE::Trace::Private::ThreadCreate::__anondaabbc750102(void* Param)
```

Лямбда AST · строки 30–34

```
30 Захват лямбды — []
31 Операция — typedef void (*EntryType)(void);
32 Вызывает (EntryType(Param))()
33 Возвращает nullptr
```

<a id="sym-1580107"></a>

## UE::Trace::Private::ThreadSleep

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 45 · function

```
void UE::Trace::Private::ThreadSleep(uint32 Milliseconds)
```

Передаёт управление usleep с аргументами Milliseconds * 1000U. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает usleep(Milliseconds * 1000U)
```

<a id="sym-1580108"></a>

## UE::Trace::Private::ThreadJoin

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 51 · function

```
void UE::Trace::Private::ThreadJoin(UPTRINT Handle)
```

AST · строки 51–54

```
53 Вызывает pthread_join(reinterpret_cast<pthread_t>(Handle), nullptr)
```

<a id="sym-1580109"></a>

## UE::Trace::Private::ThreadDestroy

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 57 · function

```
void UE::Trace::Private::ThreadDestroy(UPTRINT Handle)
```

AST · строки 57–60

```
58 Пустое тело функции.
```

<a id="sym-1580110"></a>

## UE::Trace::Private::TimeGetFrequency

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 65 · function

```
uint64 UE::Trace::Private::TimeGetFrequency()
```

AST · строки 65–70

```
67 Объявляет — mach_timebase_info_data_t Info;
68 Вызывает mach_timebase_info(&Info)
69 Возвращает (uint64(1 * 1000 * 1000 * 1000) * uint64(Info.denom)) / uint64(Info.numer)
```

<a id="sym-1580111"></a>

## UE::Trace::Private::TimeGetTimestamp

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 73 · function

```
uint64 UE::Trace::Private::TimeGetTimestamp()
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED && PLATFORM_APPLE
```

Возвращает результат mach_absolute_time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает mach_absolute_time()
```

<a id="sym-1580112"></a>

## UE::Trace::Private::TcpSocketNative

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 80 · function

```
int UE::Trace::Private::TcpSocketNative(UPTRINT Socket)
```

Возвращает результат int с аргументами Socket-1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает int(Socket-1)
```

<a id="sym-1580113"></a>

## UE::Trace::Private::TcpSocketSetNonBlockingInternal

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 86 · function

```
bool UE::Trace::Private::TcpSocketSetNonBlockingInternal(int Socket,bool bNonBlocking)
```

AST · строки 86–96

```
88 Объявляет — int Flags = fcntl(Socket, F_GETFL, 0);
89 Если (Flags == -1)
91   Возвращает false
94 Записывает в Flags значение bNonBlocking ? (Flags|O_NONBLOCK) : (Flags & ~O_NONBLOCK)
95 Возвращает fcntl(Socket, F_SETFL, Flags) >= 0
```

<a id="sym-1580114"></a>

## UE::Trace::Private::TcpSocketSetNonBlocking

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 99 · function

```
bool UE::Trace::Private::TcpSocketSetNonBlocking(UPTRINT Socket,bool bNonBlocking)
```

AST · строки 99–103

```
101 Объявляет — int Inner = TcpSocketNative(Socket);
102 Возвращает TcpSocketSetNonBlockingInternal(Inner, bNonBlocking)
```

<a id="sym-1580115"></a>

## UE::Trace::Private::TcpSocketConnect

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 106 · function

```
UPTRINT UE::Trace::Private::TcpSocketConnect(const ANSICHAR * Host,uint16 Port)
```

AST · строки 106–165

```
108 Ветка препроцессора — #if PLATFORM_MAC // We're only accepting named hosts on desktop platforms
109   Операция — struct FAddrInfoPtr { ~FAddrInfoPtr() { freeaddrinfo(Value); } addrinfo* operator -> () { return Value; } addrinfo** operator & () { return &Value; } addrinfo* Value; }
117   Объявляет — FAddrInfoPtr Info;
118   Объявляет — addrinfo Hints = {};
119   Записывает в Hints.ai_family значение AF_INET
120   Записывает в Hints.ai_socktype значение SOCK_STREAM
121   Записывает в Hints.ai_protocol значение IPPROTO_TCP
122   Если (getaddrinfo(Host, nullptr, &Hints, &Info))
124     Возвращает 0
127   Если (&Info == nullptr)
129     Возвращает 0
132   Объявляет — auto* SockAddr = (sockaddr_in*)Info->ai_addr;
133   Записывает в SockAddr->sin_port значение htons(Port)
134   Объявляет — int SockAddrSize = int(Info->ai_addrlen);
135   Ветка препроцессора — #else
136     Объявляет — sockaddr_in SockAddrIp;
137     Записывает в SockAddrIp.sin_family значение AF_INET
138     Записывает в SockAddrIp.sin_addr.s_addr значение inet_addr(Host)
139     Записывает в SockAddrIp.sin_port значение htons(Port)
141     Объявляет — auto* SockAddr = &SockAddrIp;
142     Объявляет — int SockAddrSize = sizeof(SockAddrIp);
145 Объявляет — int Socket = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
146 Если (Socket < 0)
148   Возвращает 0
151 Объявляет — int Result = connect(Socket, (sockaddr*)SockAddr, SockAddrSize);
152 Если (Result < 0)
154   Вызывает close(Socket)
155   Возвращает 0
158 Если (!TcpSocketSetNonBlockingInternal(Socket, false))
160   Вызывает close(Socket)
161   Возвращает 0
164 Возвращает UPTRINT(Socket + 1)
```

<a id="sym-1580116"></a>

## UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::~FAddrInfoPtr

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 111 · function

```
UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::~FAddrInfoPtr()
```

Передаёт управление freeaddrinfo с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает freeaddrinfo(Value)
```

<a id="sym-1580117"></a>

## UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator ->

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 112 · function

```
addrinfo * UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator ->()
```

AST · строки 112–112

```
112 Возвращает Value
```

<a id="sym-1580118"></a>

## UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator &

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 113 · function

```
addrinfo ** UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator &()
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 113–113

```
113 Возвращает &Value
```

<a id="sym-1580119"></a>

## UE::Trace::Private::TcpSocketListen

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 168 · function

```
UPTRINT UE::Trace::Private::TcpSocketListen(uint16 Port)
```

AST · строки 168–201

```
170 Объявляет — int Socket = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
171 Если (Socket < 0)
173   Возвращает 0
176 Объявляет — sockaddr_in SockAddr;
177 Записывает в SockAddr.sin_family значение AF_INET
178 Записывает в SockAddr.sin_addr.s_addr значение 0
179 Записывает в SockAddr.sin_port значение htons(Port)
180 Объявляет — int Result = bind(Socket, reinterpret_cast<sockaddr*>(&SockAddr), sizeof(SockAddr));
181 Если (Result < 0)
183   Вызывает close(Socket)
184   Возвращает 0
187 Записывает в Result значение listen(Socket, 1)
188 Если (Result < 0)
190   Вызывает close(Socket)
191   Возвращает 0
194 Если (!TcpSocketSetNonBlockingInternal(Socket, true))
196   Вызывает close(Socket)
197   Возвращает 0
200 Возвращает UPTRINT(Socket + 1)
```

<a id="sym-1580120"></a>

## UE::Trace::Private::TcpSocketAccept

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 204 · function

```
int32 UE::Trace::Private::TcpSocketAccept(UPTRINT Socket,UPTRINT & Out,bool bAsNonBlocking)
```

AST · строки 204–222

```
206 Объявляет — int Inner = TcpSocketNative(Socket);
208 Записывает в Inner значение accept(Inner, nullptr, nullptr)
209 Если (Inner < 0)
211   Возвращает (errno == EAGAIN || errno == EWOULDBLOCK) - 1
214 Если (!TcpSocketSetNonBlockingInternal(Inner, bAsNonBlocking))
216   Вызывает close(Inner)
217   Возвращает 0
220 Записывает в Out значение UPTRINT(Inner + 1)
221 Возвращает 1
```

<a id="sym-1580121"></a>

## UE::Trace::Private::TcpSocketHasData

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 225 · function

```
bool UE::Trace::Private::TcpSocketHasData(UPTRINT Socket)
```

AST · строки 225–234

```
227 Объявляет — int Inner = TcpSocketNative(Socket);
228 Объявляет — fd_set FdSet;
229 Вызывает FD_ZERO(&FdSet)
230 Вызывает FD_SET(Inner, &FdSet)
231 Объявляет — timeval TimeVal = {};
232 Объявляет — int result = select(Inner + 1, &FdSet, nullptr, nullptr, &TimeVal);
233 Возвращает ((result != 0) || ((result == -1) && (errno == ETIMEDOUT)))
```

<a id="sym-1580122"></a>

## UE::Trace::Private::TcpSocketPeerName

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 237 · function

```
bool UE::Trace::Private::TcpSocketPeerName(UPTRINT Socket,char * Name,uint32 NameSize)
```

AST · строки 237–253

```
239 Объявляет — int Inner = TcpSocketNative(Socket);
240 Объявляет — sockaddr_storage Addr;
241 Объявляет — socklen_t AddrLen = sizeof(Addr);
243 Вызывает getpeername(Inner, (sockaddr*) &Addr, &AddrLen)
244 Если (Addr.ss_family != AF_INET)
246   Возвращает false
249 Объявляет — sockaddr_in* Ip4Addr = (sockaddr_in*) &Addr;
250 Вызывает inet_ntop(AF_INET, &Ip4Addr->sin_addr, Name, NameSize)
252 Возвращает true
```

<a id="sym-1580123"></a>

## UE::Trace::Private::IoWrite

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 256 · function

```
bool UE::Trace::Private::IoWrite(UPTRINT Handle,const void * Data,uint32 Size)
```

AST · строки 256–260

```
258 Объявляет — int Inner = int(Handle - 1);
259 Возвращает (write(Inner, Data, Size) == Size)
```

<a id="sym-1580124"></a>

## UE::Trace::Private::IoRead

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 263 · function

```
int32 UE::Trace::Private::IoRead(UPTRINT Handle,void * Data,uint32 Size)
```

AST · строки 263–267

```
265 Объявляет — int Inner = int(Handle - 1);
266 Возвращает read(Inner, Data, Size)
```

<a id="sym-1580125"></a>

## UE::Trace::Private::IoClose

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 270 · function

```
void UE::Trace::Private::IoClose(UPTRINT Handle)
```

AST · строки 270–274

```
272 Объявляет — int Inner = int(Handle - 1);
273 Вызывает close(Inner)
```

<a id="sym-1580126"></a>

## UE::Trace::Private::FileOpen

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 277 · function

```
UPTRINT UE::Trace::Private::FileOpen(const ANSICHAR * Path)
```

AST · строки 277–288

```
279 Объявляет — int Flags = O_CREAT|O_WRONLY|O_TRUNC|O_SHLOCK;
280 Объявляет — int Mode = S_IRUSR|S_IWUSR|S_IRGRP|S_IWGRP|S_IROTH|S_IWOTH;
281 Объявляет — int Out = open(Path, Flags, Mode);
282 Если (Out < 0)
284   Возвращает 0
287 Возвращает UPTRINT(Out + 1)
```

<a id="sym-1580127"></a>

## UE::Trace::Private::GetLastErrorCode

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 291 · function

```
int32 UE::Trace::Private::GetLastErrorCode()
```

AST · строки 291–294

```
293 Возвращает errno
```

<a id="sym-1580128"></a>

## UE::Trace::Private::GetErrorMessage

Source/Runtime/TraceLog/Private/Trace/Detail/Apple/AppleTrace.cpp, строка 297 · function

```
bool UE::Trace::Private::GetErrorMessage(char * OutBuffer,uint32 BufferSize,int32 ErrorCode)
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED && PLATFORM_APPLE
```

AST · строки 297–303

```
299 Объявляет — const char* ErrorMessage = strerror(ErrorCode);
300 Объявляет — const bool bResult = strncpy(OutBuffer, ErrorMessage, BufferSize) != 0;
301 Записывает в OutBuffer[BufferSize-1] значение 0
302 Возвращает bResult
```

<a id="sym-1580129"></a>

## UE::Trace::Private::ThreadCreate

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 27 · function

```
UPTRINT UE::Trace::Private::ThreadCreate(const ANSICHAR * Name,void (* Entry)())
```

AST · строки 27–41

```
29 Объявляет — void* (*PthreadThunk)(void*) = [] (void* Param) -> void * { typedef void (*EntryType)(void); (EntryType(Param))(); return nullptr; };
35 Объявляет — pthread_t ThreadHandle;
36 Если (pthread_create(&ThreadHandle, nullptr, PthreadThunk, reinterpret_cast<void *>(Entry)) != 0)
38   Возвращает 0
40 Возвращает static_cast<UPTRINT>(ThreadHandle)
```

<a id="sym-1580130"></a>

## UE::Trace::Private::ThreadCreate::__anone0e7c3f90102

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 29 · function

```
void * UE::Trace::Private::ThreadCreate::__anone0e7c3f90102(void* Param)
```

Лямбда AST · строки 29–33

```
29 Захват лямбды — []
30 Операция — typedef void (*EntryType)(void);
31 Вызывает (EntryType(Param))()
32 Возвращает nullptr
```

<a id="sym-1580131"></a>

## UE::Trace::Private::ThreadSleep

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 44 · function

```
void UE::Trace::Private::ThreadSleep(uint32 Milliseconds)
```

Передаёт управление usleep с аргументами Milliseconds * 1000U. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает usleep(Milliseconds * 1000U)
```

<a id="sym-1580132"></a>

## UE::Trace::Private::ThreadJoin

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 50 · function

```
void UE::Trace::Private::ThreadJoin(UPTRINT Handle)
```

AST · строки 50–53

```
52 Вызывает pthread_join(static_cast<pthread_t>(Handle), nullptr)
```

<a id="sym-1580133"></a>

## UE::Trace::Private::ThreadDestroy

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 56 · function

```
void UE::Trace::Private::ThreadDestroy(UPTRINT Handle)
```

AST · строки 56–59

```
57 Пустое тело функции.
```

<a id="sym-1580134"></a>

## UE::Trace::Private::TimeGetFrequency

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 64 · function

```
uint64 UE::Trace::Private::TimeGetFrequency()
```

AST · строки 64–67

```
66 Возвращает 10000000ull
```

<a id="sym-1580135"></a>

## UE::Trace::Private::TimeGetTimestamp

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 70 · function

```
uint64 UE::Trace::Private::TimeGetTimestamp()
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED && PLATFORM_UNIX
```

AST · строки 70–76

```
73 Объявляет — struct timespec TimeSpec;
74 Вызывает clock_gettime(CLOCK_MONOTONIC, &TimeSpec)
75 Возвращает static_cast<uint64>(static_cast<uint64>(TimeSpec.tv_sec) * 10000000ULL + static_cast<uint64>(TimeSpec.tv_nsec) / 100ULL)
```

<a id="sym-1580136"></a>

## UE::Trace::Private::TcpSocketNative

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 79 · function

```
int UE::Trace::Private::TcpSocketNative(UPTRINT Socket)
```

Возвращает результат int с аргументами Socket-1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает int(Socket-1)
```

<a id="sym-1580137"></a>

## UE::Trace::Private::TcpSocketSetNonBlockingInternal

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 85 · function

```
bool UE::Trace::Private::TcpSocketSetNonBlockingInternal(int Socket,bool bNonBlocking)
```

AST · строки 85–95

```
87 Объявляет — int Flags = fcntl(Socket, F_GETFL, 0);
88 Если (Flags == -1)
90   Возвращает false
93 Записывает в Flags значение bNonBlocking ? (Flags|O_NONBLOCK) : (Flags & ~O_NONBLOCK)
94 Возвращает fcntl(Socket, F_SETFL, Flags) >= 0
```

<a id="sym-1580138"></a>

## UE::Trace::Private::TcpSocketSetNonBlocking

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 98 · function

```
bool UE::Trace::Private::TcpSocketSetNonBlocking(UPTRINT Socket,bool bNonBlocking)
```

AST · строки 98–102

```
100 Объявляет — int Inner = TcpSocketNative(Socket);
101 Возвращает TcpSocketSetNonBlockingInternal(Inner, bNonBlocking)
```

<a id="sym-1580139"></a>

## UE::Trace::Private::TcpSocketConnect

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 105 · function

```
UPTRINT UE::Trace::Private::TcpSocketConnect(const ANSICHAR * Host,uint16 Port)
```

AST · строки 105–160

```
107 Операция — struct FAddrInfoPtr { ~FAddrInfoPtr() { if (Value != nullptr) { freeaddrinfo(Value); } } addrinfo* operator -> () { return Value; } addrinfo** operator & () { return &Value; } addrinfo* Value; }
121 Объявляет — FAddrInfoPtr Info;
122 Объявляет — addrinfo Hints = {};
123 Записывает в Hints.ai_family значение AF_INET
124 Записывает в Hints.ai_socktype значение SOCK_STREAM
125 Записывает в Hints.ai_protocol значение IPPROTO_TCP
126 Если (getaddrinfo(Host, nullptr, &Hints, &Info))
128   Записывает в Info.Value значение nullptr
129   Возвращает 0
132 Если (&Info == nullptr)
134   Возвращает 0
137 Объявляет — auto* SockAddr = (sockaddr_in*)Info->ai_addr;
138 Записывает в SockAddr->sin_port значение htons(Port)
140 Объявляет — int Socket = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
141 Если (Socket < 0)
143   Возвращает 0
146 Объявляет — int Result = connect(Socket, Info->ai_addr, int(Info->ai_addrlen));
147 Если (Result < 0)
149   Вызывает close(Socket)
150   Возвращает 0
153 Если (!TcpSocketSetNonBlockingInternal(Socket, false))
155   Вызывает close(Socket)
156   Возвращает 0
159 Возвращает UPTRINT(Socket + 1)
```

<a id="sym-1580140"></a>

## UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::~FAddrInfoPtr

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 109 · function

```
UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::~FAddrInfoPtr()
```

AST · строки 109–115

```
111 Если (Value != nullptr)
113   Вызывает freeaddrinfo(Value)
```

<a id="sym-1580141"></a>

## UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator ->

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 116 · function

```
addrinfo * UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator ->()
```

AST · строки 116–116

```
116 Возвращает Value
```

<a id="sym-1580142"></a>

## UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator &

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 117 · function

```
addrinfo ** UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator &()
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 117–117

```
117 Возвращает &Value
```

<a id="sym-1580143"></a>

## UE::Trace::Private::TcpSocketListen

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 163 · function

```
UPTRINT UE::Trace::Private::TcpSocketListen(uint16 Port)
```

AST · строки 163–196

```
165 Объявляет — int Socket = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
166 Если (Socket < 0)
168   Возвращает 0
171 Объявляет — sockaddr_in SockAddr;
172 Записывает в SockAddr.sin_family значение AF_INET
173 Записывает в SockAddr.sin_addr.s_addr значение 0
174 Записывает в SockAddr.sin_port значение htons(Port)
175 Объявляет — int Result = bind(Socket, reinterpret_cast<sockaddr*>(&SockAddr), sizeof(SockAddr));
176 Если (Result < 0)
178   Вызывает close(Socket)
179   Возвращает 0
182 Записывает в Result значение listen(Socket, 1)
183 Если (Result < 0)
185   Вызывает close(Socket)
186   Возвращает 0
189 Если (!TcpSocketSetNonBlockingInternal(Socket, true))
191   Вызывает close(Socket)
192   Возвращает 0
195 Возвращает UPTRINT(Socket + 1)
```

<a id="sym-1580144"></a>

## UE::Trace::Private::TcpSocketAccept

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 199 · function

```
int32 UE::Trace::Private::TcpSocketAccept(UPTRINT Socket,UPTRINT & Out,bool bAsNonBlocking)
```

AST · строки 199–217

```
201 Объявляет — int Inner = TcpSocketNative(Socket);
203 Записывает в Inner значение accept(Inner, nullptr, nullptr)
204 Если (Inner < 0)
206   Возвращает (errno == EAGAIN || errno == EWOULDBLOCK) - 1
209 Если (!TcpSocketSetNonBlockingInternal(Inner, bAsNonBlocking))
211   Вызывает close(Inner)
212   Возвращает 0
215 Записывает в Out значение UPTRINT(Inner + 1)
216 Возвращает 1
```

<a id="sym-1580145"></a>

## UE::Trace::Private::TcpSocketHasData

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 220 · function

```
bool UE::Trace::Private::TcpSocketHasData(UPTRINT Socket)
```

AST · строки 220–228

```
222 Объявляет — int Inner = TcpSocketNative(Socket);
223 Объявляет — fd_set FdSet;
224 Вызывает FD_ZERO(&FdSet)
225 Вызывает FD_SET(Inner, &FdSet)
226 Объявляет — timeval TimeVal = {};
227 Возвращает (select(Inner + 1, &FdSet, nullptr, nullptr, &TimeVal) != 0)
```

<a id="sym-1580146"></a>

## UE::Trace::Private::TcpSocketPeerName

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 231 · function

```
bool UE::Trace::Private::TcpSocketPeerName(UPTRINT Socket,char * Name,uint32 NameSize)
```

AST · строки 231–246

```
233 Объявляет — sockaddr_storage Addr;
234 Объявляет — socklen_t AddrLen = sizeof(Addr);
236 Вызывает getpeername(int(Socket-1), (sockaddr*) &Addr, &AddrLen)
237 Если (Addr.ss_family != AF_INET)
239   Возвращает false
242 Объявляет — sockaddr_in* Ip4Addr = (sockaddr_in*) &Addr;
243 Вызывает inet_ntop(AF_INET, &Ip4Addr->sin_addr, Name, NameSize)
245 Возвращает true
```

<a id="sym-1580147"></a>

## UE::Trace::Private::IoWrite

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 249 · function

```
bool UE::Trace::Private::IoWrite(UPTRINT Handle,const void * Data,uint32 Size)
```

AST · строки 249–253

```
251 Объявляет — int Inner = int(Handle) - 1;
252 Возвращает write(Inner, Data, Size) == Size
```

<a id="sym-1580148"></a>

## UE::Trace::Private::IoRead

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 256 · function

```
int32 UE::Trace::Private::IoRead(UPTRINT Handle,void * Data,uint32 Size)
```

AST · строки 256–260

```
258 Объявляет — int Inner = int(Handle) - 1;
259 Возвращает read(Inner, Data, Size)
```

<a id="sym-1580149"></a>

## UE::Trace::Private::IoClose

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 263 · function

```
void UE::Trace::Private::IoClose(UPTRINT Handle)
```

AST · строки 263–267

```
265 Объявляет — int Inner = int(Handle) - 1;
266 Вызывает close(Inner)
```

<a id="sym-1580150"></a>

## UE::Trace::Private::FileOpen

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 272 · function

```
UPTRINT UE::Trace::Private::FileOpen(const ANSICHAR * Path)
```

AST · строки 272–284

```
274 Объявляет — int Flags = O_CREAT|O_WRONLY|O_TRUNC;
275 Объявляет — int Mode = S_IRUSR|S_IWUSR|S_IRGRP|S_IWGRP|S_IROTH|S_IWOTH;
277 Объявляет — int Out = open(Path, Flags, Mode);
278 Если (Out < 0)
280   Возвращает 0
283 Возвращает UPTRINT(Out + 1)
```

<a id="sym-1580151"></a>

## UE::Trace::Private::GetLastErrorCode

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 287 · function

```
int32 UE::Trace::Private::GetLastErrorCode()
```

AST · строки 287–290

```
289 Возвращает errno
```

<a id="sym-1580152"></a>

## UE::Trace::Private::GetErrorMessage

Source/Runtime/TraceLog/Private/Trace/Detail/Unix/UnixTrace.cpp, строка 293 · function

```
bool UE::Trace::Private::GetErrorMessage(char * OutBuffer,uint32 BufferSize,int32 ErrorCode)
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED && PLATFORM_UNIX
```

AST · строки 293–299

```
295 Объявляет — const char* ErrorMessage = std::strerror(ErrorCode);
296 Объявляет — const bool bResult = strncpy(OutBuffer, ErrorMessage, BufferSize) != 0;
297 Записывает в OutBuffer[BufferSize-1] значение 0
298 Возвращает bResult
```

<a id="sym-1580153"></a>

## UE::Trace::Private::FSetLastErrorScope::FSetLastErrorScope

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 23 · function

```
UE::Trace::Private::FSetLastErrorScope::FSetLastErrorScope(DWORD InError)
```

AST · строки 23–24

```
24 Инициализирует — : Error(InError)
24 Пустое тело функции.
```

<a id="sym-1580154"></a>

## UE::Trace::Private::FSetLastErrorScope::~FSetLastErrorScope

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 25 · function

```
UE::Trace::Private::FSetLastErrorScope::~FSetLastErrorScope()
```

Передаёт управление SetLastError с аргументами Error. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает SetLastError(Error)
```

<a id="sym-1580155"></a>

## UE::Trace::Private::ThreadCreate

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 35 · function

```
UPTRINT UE::Trace::Private::ThreadCreate(const ANSICHAR *,void (* Entry)())
```

AST с фрагментами · строки 35–46

```
37 Вложенное определение — DWORD (WINAPI *WinApiThunk)(void*) = [] (void* Param) -> DWORD
42 Операция — ;
44 Объявляет — HANDLE Handle = CreateThread(nullptr, 0, WinApiThunk, (void*)Entry, 0, nullptr);
45 Возвращает UPTRINT(Handle)
```

<a id="sym-1580156"></a>

## UE::Trace::Private::ThreadCreate::__anonb973d0e70102

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 38 · function

```
DWORD UE::Trace::Private::ThreadCreate::__anonb973d0e70102(void* Param)
```

Тело лямбды · строки 38–42

```
39 Операция — typedef void (*EntryType)(void);
40 Вызывает (EntryType(Param))()
41 Возвращает 0
```

<a id="sym-1580157"></a>

## UE::Trace::Private::ThreadSleep

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 49 · function

```
void UE::Trace::Private::ThreadSleep(uint32 Milliseconds)
```

Передаёт управление Sleep с аргументами Milliseconds. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Sleep(Milliseconds)
```

<a id="sym-1580158"></a>

## UE::Trace::Private::ThreadJoin

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 55 · function

```
void UE::Trace::Private::ThreadJoin(UPTRINT Handle)
```

AST · строки 55–58

```
57 Вызывает WaitForSingleObject(HANDLE(Handle), INFINITE)
```

<a id="sym-1580159"></a>

## UE::Trace::Private::ThreadDestroy

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 61 · function

```
void UE::Trace::Private::ThreadDestroy(UPTRINT Handle)
```

AST · строки 61–64

```
63 Вызывает CloseHandle(HANDLE(Handle))
```

<a id="sym-1580160"></a>

## UE::Trace::Private::TimeGetFrequency

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 69 · function

```
uint64 UE::Trace::Private::TimeGetFrequency()
```

AST · строки 69–74

```
71 Объявляет — LARGE_INTEGER Value;
72 Вызывает QueryPerformanceFrequency(&Value)
73 Возвращает Value.QuadPart
```

<a id="sym-1580161"></a>

## UE::Trace::Private::TimeGetTimestamp

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 77 · function

```
uint64 UE::Trace::Private::TimeGetTimestamp()
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED && PLATFORM_WINDOWS
```

AST · строки 77–82

```
79 Объявляет — LARGE_INTEGER Value;
80 Вызывает QueryPerformanceCounter(&Value)
81 Возвращает Value.QuadPart
```

<a id="sym-1580162"></a>

## UE::Trace::Private::TcpSocketInitialize

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 87 · function

```
void UE::Trace::Private::TcpSocketInitialize()
```

AST · строки 87–91

```
89 Объявляет — WSADATA WsaData;
90 Вызывает WSAStartup(MAKEWORD(2, 2), &WsaData)
```

<a id="sym-1580163"></a>

## UE::Trace::Private::TcpSocketNative

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 94 · function

```
int UE::Trace::Private::TcpSocketNative(UPTRINT Socket)
```

Возвращает результат int с аргументами Socket-1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает int(Socket-1)
```

<a id="sym-1580164"></a>

## UE::Trace::Private::TcpSocketSetNonBlockingInternal

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 100 · function

```
bool UE::Trace::Private::TcpSocketSetNonBlockingInternal(SOCKET Socket,bool bNonBlocking)
```

AST · строки 100–104

```
102 Объявляет — unsigned long NonBlockingMode = !!bNonBlocking;
103 Возвращает ioctlsocket(Socket, FIONBIO, &NonBlockingMode) != SOCKET_ERROR
```

<a id="sym-1580165"></a>

## UE::Trace::Private::TcpSocketSetNonBlocking

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 107 · function

```
bool UE::Trace::Private::TcpSocketSetNonBlocking(UPTRINT Socket,bool bNonBlocking)
```

AST · строки 107–111

```
109 Объявляет — SOCKET Inner = (SOCKET) TcpSocketNative(Socket);
110 Возвращает TcpSocketSetNonBlockingInternal(Inner, bNonBlocking)
```

<a id="sym-1580166"></a>

## UE::Trace::Private::TcpSocketConnect

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 114 · function

```
UPTRINT UE::Trace::Private::TcpSocketConnect(const ANSICHAR * Host,uint16 Port)
```

AST · строки 114–169

```
116 Вызывает TcpSocketInitialize()
118 Операция — struct FAddrInfoPtr { ~FAddrInfoPtr() { freeaddrinfo(Value); } addrinfo* operator -> () { return Value; } addrinfo** operator & () { return &Value; } addrinfo* Value; }
126 Объявляет — FAddrInfoPtr Info;
127 Объявляет — addrinfo Hints = {};
128 Записывает в Hints.ai_family значение AF_INET
129 Записывает в Hints.ai_socktype значение SOCK_STREAM
130 Записывает в Hints.ai_protocol значение IPPROTO_TCP
131 Если (getaddrinfo(Host, nullptr, &Hints, &Info))
133   Возвращает 0
136 Если (&Info == nullptr)
138   Возвращает 0
141 Объявляет — auto* SockAddr = (sockaddr_in*)Info->ai_addr;
142 Записывает в SockAddr->sin_port значение htons(Port)
147 Объявляет — SOCKET Socket = WSASocket(AF_INET, SOCK_STREAM, IPPROTO_TCP, nullptr, 0, WSA_FLAG_NO_HANDLE_INHERIT);
148 Если (Socket == INVALID_SOCKET)
150   Возвращает 0
153 Объявляет — int Result = connect(Socket, Info->ai_addr, int(Info->ai_addrlen));
154 Если (Result == SOCKET_ERROR)
156   Объявляет — FSetLastErrorScope _(GetLastError());
157   Вызывает closesocket(Socket)
158   Возвращает 0
161 Если (!TcpSocketSetNonBlockingInternal(Socket, 0))
163   Объявляет — FSetLastErrorScope _(GetLastError());
164   Вызывает closesocket(Socket)
165   Возвращает 0
168 Возвращает UPTRINT(Socket) + 1
```

<a id="sym-1580167"></a>

## UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::~FAddrInfoPtr

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 120 · function

```
UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::~FAddrInfoPtr()
```

Передаёт управление freeaddrinfo с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает freeaddrinfo(Value)
```

<a id="sym-1580168"></a>

## UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator ->

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 121 · function

```
addrinfo * UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator ->()
```

AST · строки 121–121

```
121 Возвращает Value
```

<a id="sym-1580169"></a>

## UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator &

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 122 · function

```
addrinfo ** UE::Trace::Private::TcpSocketConnect::FAddrInfoPtr::operator &()
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 122–122

```
122 Возвращает &Value
```

<a id="sym-1580170"></a>

## UE::Trace::Private::TcpSocketListen

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 172 · function

```
UPTRINT UE::Trace::Private::TcpSocketListen(uint16 Port)
```

AST · строки 172–211

```
174 Вызывает TcpSocketInitialize()
177 Объявляет — SOCKET Socket = WSASocket(AF_INET, SOCK_STREAM, IPPROTO_TCP, nullptr, 0, WSA_FLAG_NO_HANDLE_INHERIT);
178 Если (Socket == INVALID_SOCKET)
180   Возвращает 0
183 Объявляет — sockaddr_in SockAddr;
184 Записывает в SockAddr.sin_family значение AF_INET
185 Записывает в SockAddr.sin_addr.s_addr значение 0
186 Записывает в SockAddr.sin_port значение htons(Port)
187 Объявляет — int Result = bind(Socket, (SOCKADDR*)&SockAddr, sizeof(SockAddr));
188 Если (Result == INVALID_SOCKET)
190   Объявляет — FSetLastErrorScope _(GetLastError());
191   Вызывает closesocket(Socket)
192   Возвращает 0
195 Записывает в Result значение listen(Socket, 1)
196 Если (Result == INVALID_SOCKET)
198   Объявляет — FSetLastErrorScope _(GetLastError());
199   Вызывает closesocket(Socket)
200   Возвращает 0
203 Если (!TcpSocketSetNonBlockingInternal(Socket, 1))
205   Объявляет — FSetLastErrorScope _(GetLastError());
206   Вызывает closesocket(Socket)
207   Возвращает 0
210 Возвращает UPTRINT(Socket) + 1
```

<a id="sym-1580171"></a>

## UE::Trace::Private::TcpSocketAccept

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 214 · function

```
int32 UE::Trace::Private::TcpSocketAccept(UPTRINT Socket,UPTRINT & Out,bool bAsNonBlocking)
```

AST · строки 214–233

```
216 Объявляет — SOCKET Inner = (SOCKET) TcpSocketNative(Socket);
218 Записывает в Inner значение accept(Inner, nullptr, nullptr)
219 Если (Inner == INVALID_SOCKET)
221   Возвращает (WSAGetLastError() == WSAEWOULDBLOCK) - 1
224 Если (!TcpSocketSetNonBlockingInternal(Inner, bAsNonBlocking))
226   Объявляет — FSetLastErrorScope _(GetLastError());
227   Вызывает closesocket(Inner)
228   Возвращает 0
231 Записывает в Out значение UPTRINT(Inner) + 1
232 Возвращает 1
```

<a id="sym-1580172"></a>

## UE::Trace::Private::TcpSocketHasData

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 236 · function

```
bool UE::Trace::Private::TcpSocketHasData(UPTRINT Socket)
```

AST · строки 236–242

```
238 Объявляет — SOCKET Inner = (SOCKET) TcpSocketNative(Socket);
239 Объявляет — fd_set FdSet = { 1, { Inner }, };
240 Объявляет — TIMEVAL TimeVal = {};
241 Возвращает (select(0, &FdSet, nullptr, nullptr, &TimeVal) != 0)
```

<a id="sym-1580173"></a>

## UE::Trace::Private::TcpSocketPeerName

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 246 · function

```
bool UE::Trace::Private::TcpSocketPeerName(UPTRINT Socket,char * Name,uint32 NameSize)
```

AST · строки 246–261

```
248 Объявляет — sockaddr_storage Addr;
249 Объявляет — socklen_t AddrLen = sizeof(Addr);
251 Вызывает getpeername(int(Socket-1), (sockaddr*) &Addr, &AddrLen)
252 Если (Addr.ss_family != AF_INET)
254   Возвращает false
257 Объявляет — sockaddr_in* Ip4Addr = (sockaddr_in*) &Addr;
258 Вызывает inet_ntop(AF_INET, &Ip4Addr->sin_addr, Name, NameSize)
260 Возвращает true
```

<a id="sym-1580174"></a>

## UE::Trace::Private::IoWrite

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 264 · function

```
bool UE::Trace::Private::IoWrite(UPTRINT Handle,const void * Data,uint32 Size)
```

AST · строки 264–275

```
266 Объявляет — HANDLE Inner = HANDLE(Handle - 1);
268 Объявляет — DWORD BytesWritten = 0;
269 Если (!WriteFile(Inner, (const char*)Data, Size, &BytesWritten, nullptr))
271   Возвращает false
274 Возвращает (BytesWritten == Size)
```

<a id="sym-1580175"></a>

## UE::Trace::Private::IoRead

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 278 · function

```
int32 UE::Trace::Private::IoRead(UPTRINT Handle,void * Data,uint32 Size)
```

AST · строки 278–289

```
280 Объявляет — HANDLE Inner = HANDLE(Handle - 1);
282 Объявляет — DWORD BytesRead = 0;
283 Если (!ReadFile(Inner, (char*)Data, Size, &BytesRead, nullptr))
285   Возвращает -1
288 Возвращает BytesRead
```

<a id="sym-1580176"></a>

## UE::Trace::Private::IoClose

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 292 · function

```
void UE::Trace::Private::IoClose(UPTRINT Handle)
```

AST · строки 292–296

```
294 Объявляет — HANDLE Inner = HANDLE(Handle - 1);
295 Вызывает CloseHandle(Inner)
```

<a id="sym-1580177"></a>

## UE::Trace::Private::FileOpen

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 301 · function

```
UPTRINT UE::Trace::Private::FileOpen(const ANSICHAR * Path)
```

AST · строки 301–314

```
303 Объявляет — DWORD Access = GENERIC_WRITE;
304 Объявляет — DWORD Share = FILE_SHARE_READ;
305 Объявляет — DWORD Disposition = CREATE_ALWAYS;
306 Объявляет — DWORD Flags = FILE_ATTRIBUTE_NORMAL;
307 Объявляет — HANDLE Out = CreateFileA(Path, Access, Share, nullptr, Disposition, Flags, nullptr);
308 Если (Out == INVALID_HANDLE_VALUE)
310   Возвращает 0
313 Возвращает UPTRINT(Out) + 1
```

<a id="sym-1580178"></a>

## UE::Trace::Private::GetLastErrorCode

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 318 · function

```
int32 UE::Trace::Private::GetLastErrorCode()
```

AST · строки 318–321

```
320 Возвращает ::GetLastError()
```

<a id="sym-1580179"></a>

## UE::Trace::Private::GetErrorMessage

Source/Runtime/TraceLog/Private/Trace/Detail/Windows/WindowsTrace.cpp, строка 324 · function

```
bool UE::Trace::Private::GetErrorMessage(char * OutBuffer,uint32 BufferSize,int32 ErrorCode)
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED && PLATFORM_WINDOWS
```

AST · строки 324–327

```
326 Возвращает FormatMessageA(FORMAT_MESSAGE_FROM_SYSTEM, NULL, ErrorCode, 0, OutBuffer, BufferSize, NULL) != 0
```

<a id="sym-1580180"></a>

## UE::Trace::Private::Writer_InternalInitialize

Source/Runtime/TraceLog/Private/Trace/EventNode.cpp, строка 15 · prototype

```
void UE::Trace::Private::Writer_InternalInitialize()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580721)

<a id="sym-1580181"></a>

## UE::Trace::Private::FEventNode::FIter::GetNext

Source/Runtime/TraceLog/Private/Trace/EventNode.cpp, строка 23 · function

```
const FEventNode * UE::Trace::Private::FEventNode::FIter::GetNext()
```

Границы Ctags · строки 23–36

```
25 Объявляет — auto* Ret = (FEventNode*)Inner;
26 Если (Ret != nullptr)
28   Записывает в Inner значение Ret->Next
30   Если (Inner == nullptr)
32     Записывает в GEventListTail значение Ret
35 Возвращает Ret
```

<a id="sym-1580182"></a>

## UE::Trace::Private::FEventNode::Read

Source/Runtime/TraceLog/Private/Trace/EventNode.cpp, строка 39 · function

```
FEventNode::FIter UE::Trace::Private::FEventNode::Read()
```

AST · строки 39–54

```
42 Если (GEventListHead)
44   Возвращает { GEventListHead }
48 Если (GNewEventList)
50   Возвращает { GNewEventList }
53 Возвращает {}
```

<a id="sym-1580183"></a>

## UE::Trace::Private::FEventNode::ReadNew

Source/Runtime/TraceLog/Private/Trace/EventNode.cpp, строка 57 · function

```
FEventNode::FIter UE::Trace::Private::FEventNode::ReadNew()
```

AST · строки 57–75

```
59 Объявляет — FEventNode* EventList = AtomicExchangeAcquire(&GNewEventList, (FEventNode*)nullptr);
60 Если (EventList == nullptr)
62   Возвращает {}
65 Если (GEventListHead == nullptr)
67   Записывает в GEventListHead значение EventList
69 Иначе
71   Записывает в GEventListTail->Next значение EventList
74 Возвращает { EventList }
```

<a id="sym-1580184"></a>

## UE::Trace::Private::FEventNode::Initialize

Source/Runtime/TraceLog/Private/Trace/EventNode.cpp, строка 78 · function

```
uint32 UE::Trace::Private::FEventNode::Initialize(const FEventInfo * InInfo)
```

AST · строки 78–120

```
80 Если (Uid != 0)
82   Возвращает Uid
86 Вызывает Writer_InternalInitialize()
89 Объявляет — static uint32 volatile EventUidCounter;
90 Объявляет — uint32 NewUid = AtomicAddRelaxed(&EventUidCounter, 1u) + EKnownEventUids::User;
91 Если (NewUid >= uint32(EKnownEventUids::Max))
93   Возвращает Uid = EKnownEventUids::Invalid
97 Объявляет — uint32 UidFlags = 0;
98 Если (NewUid >= (1 << (8 - EKnownEventUids::_UidShift)))
100   Обновляет UidFlags операцией |= с EKnownEventUids::Flag_TwoByteUid
103 Обновляет NewUid операцией <<= с EKnownEventUids::_UidShift
104 Обновляет NewUid операцией |= с UidFlags
106 Записывает в Info значение InInfo
107 Записывает в Uid значение uint16(NewUid)
110 Цикл — for (;; PlatformYield())
112   Записывает в Next значение AtomicLoadRelaxed(&GNewEventList)
113   Если (AtomicCompareExchangeRelease(&GNewEventList, this, Next))
115     Выходит из ближайшего цикла или switch — break;
119 Возвращает Uid
```

<a id="sym-1580185"></a>

## UE::Trace::Private::FEventNode::Describe

Source/Runtime/TraceLog/Private/Trace/EventNode.cpp, строка 123 · function

```
void UE::Trace::Private::FEventNode::Describe() const
```

AST · строки 123–210

```
125 Объявляет — const FLiteralName& LoggerName = Info->LoggerName;
126 Объявляет — const FLiteralName& EventName = Info->EventName;
129 Объявляет — const uint32 DefinitionIdFieldIdx = Info->FieldCount - ((Info->Flags & FEventInfo::DefinitionBits) ? 1 : 0);
132 Объявляет — uint32 NamesSize = LoggerName.Length + EventName.Length;
133 Цикл — for (uint32 i = 0; i < Info->FieldCount; ++i)
135   Обновляет NamesSize операцией += с Info->Fields[i].NameSize
139 Объявляет — uint32 EventSize = sizeof(FNewEventEvent);
140 Обновляет EventSize операцией += с sizeof(FNewEventField) * Info->FieldCount
141 Обновляет EventSize операцией += с NamesSize
142 Записывает в EventSize значение (EventSize + 1) & ~1
144 Объявляет — FLogScope LogScope = FLogScope::EnterImpl<FEventInfo::Flag_NoSync>(0, EventSize + sizeof(uint16));
145 Объявляет — auto* Ptr = (uint16*)(LogScope.GetPointer());
146 Записывает в Ptr[-1] значение EKnownEventUids::NewEvent
147 Записывает в Ptr[ 0] значение uint16(EventSize)
150 Объявляет — auto& Event = *(FNewEventEvent*)(Ptr + 1);
151 Записывает в Event.EventUid значение uint16(Uid) >> EKnownEventUids::_UidShift
152 Записывает в Event.LoggerNameSize значение LoggerName.Length
153 Записывает в Event.EventNameSize значение EventName.Length
154 Записывает в Event.Flags значение 0
156 Объявляет — const uint32 Flags = Info->Flags;
157 Если (Flags & FEventInfo::Flag_Important)
157   Обновляет Event.Flags операцией |= с uint8(EEventFlags::Important)
158 Если (Flags & FEventInfo::Flag_MaybeHasAux)
158   Обновляет Event.Flags операцией |= с uint8(EEventFlags::MaybeHasAux)
159 Если (Flags & FEventInfo::Flag_NoSync)
159   Обновляет Event.Flags операцией |= с uint8(EEventFlags::NoSync)
160 Если (Flags & FEventInfo::DefinitionBits)
160   Обновляет Event.Flags операцией |= с uint8(EEventFlags::Definition)
163 Записывает в Event.FieldCount значение uint8(Info->FieldCount)
164 Цикл — for (uint32 i = 0; i < Info->FieldCount; ++i)
166   Объявляет — const FFieldDesc& Field = Info->Fields[i];
167   Объявляет — FNewEventField& Out = Event.Fields[i];
168   Если (i == DefinitionIdFieldIdx)
170     Записывает в Out.FieldType значение EFieldFamily::DefinitionId
171     Записывает в Out.DefinitionId.Offset значение Field.ValueOffset
172     Записывает в Out.DefinitionId.TypeInfo значение Field.TypeInfo
174   Иначе
174     Если (Field.Reference != 0)
176       Записывает в Out.FieldType значение EFieldFamily::Reference
178       Записывает в Out.Reference.Offset значение Field.ValueOffset
179       Записывает в Out.Reference.TypeInfo значение Field.TypeInfo
180       Записывает в Out.Reference.NameSize значение Field.NameSize
181       Записывает в Out.Reference.RefUid значение uint16(Field.Reference) >> EKnownEventUids::_UidShift
183     Иначе
185       Записывает в Out.FieldType значение EFieldFamily::Regular
186       Записывает в Out.Regular.Offset значение Field.ValueOffset
187       Записывает в Out.Regular.Size значение Field.ValueSize
188       Записывает в Out.Regular.TypeInfo значение Field.TypeInfo
189       Записывает в Out.Regular.NameSize значение Field.NameSize
194 Объявляет — uint8* Cursor = (uint8*)(Event.Fields + Info->FieldCount);
195 Объявляет — auto WriteName = [&Cursor] (const ANSICHAR* Data, uint32 Size) { memcpy(Cursor, Data, Size); Cursor += Size; };
201 Вызывает WriteName(LoggerName.Ptr, LoggerName.Length)
202 Вызывает WriteName(EventName.Ptr, EventName.Length)
203 Цикл — for (uint32 i = 0; i < Info->FieldCount; ++i)
205   Объявляет — const FFieldDesc& Field = Info->Fields[i];
206   Вызывает WriteName(Field.Name, Field.NameSize)
209 Вызывает LogScope.Commit()
```

<a id="sym-1580186"></a>

## UE::Trace::Private::FEventNode::Describe::__anon5e0cd1590102

Source/Runtime/TraceLog/Private/Trace/EventNode.cpp, строка 196 · function

```
UE::Trace::Private::FEventNode::Describe::__anon5e0cd1590102(const ANSICHAR* Data, uint32 Size)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [&Cursor]
197 Вызывает memcpy(Cursor, Data, Size)
198 Обновляет Cursor операцией += с Size
```

<a id="sym-1580187"></a>

## UE::Trace::Private::FEventNode::OnConnect

Source/Runtime/TraceLog/Private/Trace/EventNode.cpp, строка 213 · function

```
void UE::Trace::Private::FEventNode::OnConnect()
```

AST · строки 213–224

```
216 Если (GEventListHead == nullptr)
218   Завершает вызов без значения
221 Записывает в GEventListTail->Next значение AtomicExchangeAcquire(&GNewEventList, GEventListHead)
223 Записывает в GEventListHead значение GEventListTail = nullptr
```

<a id="sym-1580188"></a>

## UE::Trace::Private::Field_WriteAuxData

Source/Runtime/TraceLog/Private/Trace/Field.cpp, строка 15 · function

```
void UE::Trace::Private::Field_WriteAuxData(uint32 Index,int32 Size,CallbackType && Callback)
```

AST · строки 15–90

```
17 Операция — static_assert( // "1+" is so we've at least space to write one byte of payload sizeof(Private::FWriteBuffer::Overflow) >= 1 + sizeof(FAuxHeader) + sizeof(uint8 /*AuxDataTerminal*/), "FWriteBuffer::Overflow is not large enough" );
24 Если (Size == 0)
26   Завершает вызов без значения
29 Объявляет — FWriteBuffer* Buffer = Writer_GetBuffer();
35 Объявляет — bool bCommit = (Buffer->ReadCursor() == Buffer->Committed);
38 Объявляет — int32 Remaining = int32(ptrdiff_t((uint8*)Buffer - Buffer->ReadCursor()));
39 Объявляет — auto NextBuffer = [&Buffer, &Remaining, &bCommit] () { if (bCommit) { AtomicStoreRelease(&(uint8* volatile&)(Buffer->Committed), Buffer->ReadCursor()); } bCommit = true; Buffer = Writer_NextBuffer(Buffer); Remaining = int32(ptrdiff_t((uint8*)Buffer - Buffer->ReadCursor())); };
51 Если (Remaining <= 0)
53   Вызывает NextBuffer()
56 Цикл с условием — while (true)
60   Обновляет Remaining операцией += с sizeof(FWriteBuffer::Overflow)
61   Обновляет Remaining операцией -= с 1
62   Обновляет Remaining операцией -= с sizeof(FAuxHeader)
63   Объявляет — int32 SegmentSize = (Remaining < Size) ? Remaining : Size;
66   Объявляет — uint32 Pack = SegmentSize << FAuxHeader::SizeShift;
67   Обновляет Pack операцией |= с Index << FAuxHeader::FieldShift
68   Вызывает memcpy(Buffer->ReadCursor(), &Pack, sizeof(uint32))
69   Записывает в *Buffer->ReadCursor() значение uint8(EKnownEventUids::AuxData) << EKnownEventUids::_UidShift
70   Вызывает Buffer->MoveCursor(sizeof(FAuxHeader))
73   Вызывает Callback(Buffer->ReadCursor(), SegmentSize)
74   Вызывает Buffer->MoveCursor((uint16)SegmentSize)
77   Обновляет Size операцией -= с SegmentSize
78   Если (Size <= 0)
80     Выходит из ближайшего цикла или switch — break;
83   Вызывает NextBuffer()
86 Если (bCommit)
88   Вызывает AtomicStoreRelease(&(uint8* volatile&)(Buffer->Committed), Buffer->ReadCursor())
```

<a id="sym-1580189"></a>

## UE::Trace::Private::Field_WriteAuxData::__anonc4533a950102

Source/Runtime/TraceLog/Private/Trace/Field.cpp, строка 40 · function

```
UE::Trace::Private::Field_WriteAuxData::__anonc4533a950102()
```

Лямбда AST · строки 40–49

```
39 Захват лямбды — [&Buffer, &Remaining, &bCommit]
41 Если (bCommit)
43   Вызывает AtomicStoreRelease(&(uint8* volatile&)(Buffer->Committed), Buffer->ReadCursor())
45 Записывает в bCommit значение true
47 Записывает в Buffer значение Writer_NextBuffer(Buffer)
48 Записывает в Remaining значение int32(ptrdiff_t((uint8*)Buffer - Buffer->ReadCursor()))
```

<a id="sym-1580190"></a>

## UE::Trace::Private::Field_WriteAuxData

Source/Runtime/TraceLog/Private/Trace/Field.cpp, строка 93 · function

```
void UE::Trace::Private::Field_WriteAuxData(uint32 Index,const uint8 * Data,int32 Size)
```

AST · строки 93–101

```
95 Объявляет — auto MemcpyLambda = [&Data] (uint8* Cursor, int32 NumBytes) { memcpy(Cursor, Data, NumBytes); Data += NumBytes; };
100 Возвращает Field_WriteAuxData(Index, Size, MemcpyLambda)
```

<a id="sym-1580191"></a>

## UE::Trace::Private::Field_WriteAuxData::__anonc4533a950202

Source/Runtime/TraceLog/Private/Trace/Field.cpp, строка 96 · function

```
UE::Trace::Private::Field_WriteAuxData::__anonc4533a950202(uint8* Cursor, int32 NumBytes)
```

Лямбда AST · строки 96–99

```
95 Захват лямбды — [&Data]
97 Вызывает memcpy(Cursor, Data, NumBytes)
98 Обновляет Data операцией += с NumBytes
```

<a id="sym-1580192"></a>

## UE::Trace::Private::Field_WriteStringAnsi

Source/Runtime/TraceLog/Private/Trace/Field.cpp, строка 104 · function

```
void UE::Trace::Private::Field_WriteStringAnsi(uint32 Index,const WIDECHAR * String,int32 Length)
```

AST · строки 104–120

```
106 Объявляет — int32 Size = Length;
107 Обновляет Size операцией &= с (FAuxHeader::SizeLimit - 1)
109 Объявляет — auto WriteLambda = [&String] (uint8* Cursor, int32 NumBytes) { for (int32 i = 0; i < NumBytes; ++i) { *Cursor = uint8(*String & 0x7f); Cursor++; String++; } };
119 Возвращает Field_WriteAuxData(Index, Size, WriteLambda)
```

<a id="sym-1580193"></a>

## UE::Trace::Private::Field_WriteStringAnsi::__anonc4533a950302

Source/Runtime/TraceLog/Private/Trace/Field.cpp, строка 110 · function

```
UE::Trace::Private::Field_WriteStringAnsi::__anonc4533a950302(uint8* Cursor, int32 NumBytes)
```

Лямбда AST · строки 110–117

```
109 Захват лямбды — [&String]
111 Цикл — for (int32 i = 0; i < NumBytes; ++i)
113   Записывает в *Cursor значение uint8(*String & 0x7f)
114   Операция — Cursor++
115   Операция — String++
```

<a id="sym-1580194"></a>

## UE::Trace::Private::Field_WriteStringAnsi

Source/Runtime/TraceLog/Private/Trace/Field.cpp, строка 123 · function

```
void UE::Trace::Private::Field_WriteStringAnsi(uint32 Index,const ANSICHAR * String,int32 Length)
```

AST · строки 123–128

```
125 Объявляет — int32 Size = Length * sizeof(String[0]);
126 Обновляет Size операцией &= с (FAuxHeader::SizeLimit - 1)
127 Возвращает Field_WriteAuxData(Index, (const uint8*)String, Size)
```

<a id="sym-1580195"></a>

## UE::Trace::Private::Field_WriteStringWide

Source/Runtime/TraceLog/Private/Trace/Field.cpp, строка 131 · function

```
void UE::Trace::Private::Field_WriteStringWide(uint32 Index,const WIDECHAR * String,int32 Length)
```

AST · строки 131–136

```
133 Объявляет — int32 Size = Length * sizeof(String[0]);
134 Обновляет Size операцией &= с (FAuxHeader::SizeLimit - 1)
135 Возвращает Field_WriteAuxData(Index, (const uint8*)String, Size)
```

<a id="sym-1580196"></a>

## UE::Trace::Private::GetEncodeMaxSize

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 20 · prototype

```
uint32 UE::Trace::Private::GetEncodeMaxSize(uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580064)

<a id="sym-1580197"></a>

## UE::Trace::Private::EncodeInstr

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 21 · prototype

```
int32 UE::Trace::Private::EncodeInstr(const void *,int32,void *,int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580066)

<a id="sym-1580198"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 22 · prototype

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580691)

<a id="sym-1580199"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 23 · prototype

```
void UE::Trace::Private::Writer_MemoryFree(void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580692)

<a id="sym-1580200"></a>

## UE::Trace::Private::Writer_SendDataRaw

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 24 · prototype

```
void UE::Trace::Private::Writer_SendDataRaw(const void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580697)

<a id="sym-1580201"></a>

## UE::Trace::Private::Writer_SendData

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 25 · prototype

```
void UE::Trace::Private::Writer_SendData(uint32,uint8 * __restrict,uint32)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 131](symbols-1581.md#sym-1580204) · [строка 185](symbols-1581.md#sym-1580205) · [строка 253](symbols-1581.md#sym-1580496) · [строка 422](symbols-1581.md#sym-1580541)

<a id="sym-1580202"></a>

## UE::Trace::Private::Writer_CacheCreateBuffer

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 53 · function

```
FCacheBuffer * UE::Trace::Private::Writer_CacheCreateBuffer(uint32 Size)
```

AST · строки 53–65

```
55 Объявляет — const uint32 CacheBufferSize = sizeof(FCacheBuffer) + Size;
56 Объявляет — void* Block = Writer_MemoryAllocate(CacheBufferSize, alignof(FCacheBuffer));
57 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
58   Вызывает AtomicAddRelaxed(&GTraceStatistics.CacheAllocated, CacheBufferSize)
60 Объявляет — auto* Buffer = (FCacheBuffer*)Block;
61 Записывает в Buffer->Size значение Size
62 Записывает в Buffer->Remaining значение Buffer->Size
63 Записывает в Buffer->Next значение nullptr
64 Возвращает Buffer
```

<a id="sym-1580203"></a>

## UE::Trace::Private::Writer_CacheCommit

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 68 · function

```
void UE::Trace::Private::Writer_CacheCommit(const FCacheBuffer * Collector)
```

AST · строки 68–124

```
70 Объявляет — FProfilerScope _(__func__);
73 Объявляет — uint32 InputSize = uint32(Collector->Size - Collector->Remaining);
74 Объявляет — uint32 EncodeMaxSize = GetEncodeMaxSize(InputSize);
75 Если (EncodeMaxSize + sizeof(FTidPacketEncoded) > GCacheActiveBuffer->Remaining)
77   Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
78     Вызывает AtomicAddRelaxed(&GTraceStatistics.CacheWaste, GCacheActiveBuffer->Remaining)
82   Записывает в *(GCacheActiveBuffer->TailNext) значение GCacheActiveBuffer
83   Записывает в GCacheActiveBuffer->TailNext значение nullptr
86   Объявляет — FCacheBuffer* NewBuffer = Writer_CacheCreateBuffer(GCacheBufferSize);
87   Записывает в NewBuffer->TailNext значение &(GCacheActiveBuffer->Next)
88   Записывает в GCacheActiveBuffer значение NewBuffer
91 Объявляет — const uint32 ActiveBufferOffset = GCacheActiveBuffer->Size - GCacheActiveBuffer->Remaining;
92 Объявляет — uint32 PacketTotalSize = 0;
93 Объявляет — auto* Packet = (FTidPacketEncoded*)(GCacheActiveBuffer->Data + ActiveBufferOffset);
94 Объявляет — const int32 CompressedSize = EncodeInstr(Collector->Data, InputSize, Packet->Data, EncodeMaxSize);
95 Если (CompressedSize > 0)
97   Записывает в Packet->PacketSize значение uint16(CompressedSize + sizeof(FTidPacketEncoded))
98   Записывает в Packet->ThreadId значение FTidPacketBase::EncodedMarker | uint16(ETransportTid::Importants)
99   Записывает в Packet->DecodedSize значение uint16(InputSize)
101   Записывает в PacketTotalSize значение sizeof(FTidPacketEncoded) + CompressedSize
103 Иначе
108   Объявляет — auto* UncompressedPacket = (FTidPacket*)(GCacheActiveBuffer->Data + ActiveBufferOffset);
109   Записывает в UncompressedPacket->ThreadId значение uint16(ETransportTid::Importants)
110   Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
111     Обновляет Packet->ThreadId операцией |= с FTidPacketBase::Verification
113   Записывает в UncompressedPacket->PacketSize значение uint16(InputSize) + sizeof(FTidPacket)
114   Вызывает ::memcpy(UncompressedPacket->Data, Collector->Data, InputSize)
116   Записывает в PacketTotalSize значение sizeof(FTidPacket) + InputSize
119 Обновляет GCacheActiveBuffer->Remaining операцией -= с PacketTotalSize
121 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
122   Вызывает AtomicAddRelaxed(&GTraceStatistics.CacheUsed, PacketTotalSize)
```

<a id="sym-1580204"></a>

## UE::Trace::Private::Writer_CacheData

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 127 · function

```
void UE::Trace::Private::Writer_CacheData(uint8 * Data,uint32 Size)
```

AST · строки 127–160

```
129 Объявляет — FProfilerScope _(__func__);
131 Вызывает Writer_SendData(ETransportTid::Importants, Data, Size)
133 Если (GCacheCollector == nullptr)
135   Завершает вызов без значения
138 Цикл с условием — while (true)
140   Объявляет — uint32 StepSize = (Size < GCacheCollector->Remaining) ? Size : GCacheCollector->Remaining;
142   Объявляет — uint32 Used = GCacheCollector->Size - GCacheCollector->Remaining;
143   Вызывает memcpy(GCacheCollector->Data + Used, Data, StepSize)
145   Обновляет GCacheCollector->Remaining операцией -= с StepSize
146   Если (GCacheCollector->Remaining == 0)
148     Вызывает Writer_CacheCommit(GCacheCollector)
149     Записывает в GCacheCollector->Remaining значение GCacheCollector->Size
152   Обновляет Size операцией -= с StepSize
153   Если (Size == 0)
155     Выходит из ближайшего цикла или switch — break;
158   Обновляет Data операцией += с StepSize
```

<a id="sym-1580205"></a>

## UE::Trace::Private::Writer_CacheOnConnect

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 163 · function

```
void UE::Trace::Private::Writer_CacheOnConnect()
```

AST · строки 163–187

```
165 Объявляет — FProfilerScope _(__func__);
167 Если (GCacheCollector == nullptr)
169   Завершает вызов без значения
172 Цикл — for (FCacheBuffer* Buffer = GCacheHeadBuffer; Buffer != nullptr; Buffer = Buffer->Next)
174   Объявляет — uint32 Used = Buffer->Size - Buffer->Remaining;
175   Вызывает Writer_SendDataRaw(Buffer->Data, Used)
178 Если (uint32 Used = GCacheActiveBuffer->Size - GCacheActiveBuffer->Remaining)
180   Вызывает Writer_SendDataRaw(GCacheActiveBuffer->Data, Used)
183 Если (uint32 Used = GCacheCollector->Size - GCacheCollector->Remaining)
185   Вызывает Writer_SendData(ETransportTid::Importants, GCacheCollector->Data, Used)
```

<a id="sym-1580206"></a>

## UE::Trace::Private::Writer_InitializeCache

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 190 · function

```
void UE::Trace::Private::Writer_InitializeCache()
```

AST · строки 190–198

```
192 Записывает в GCacheCollector значение Writer_CacheCreateBuffer(GCacheCollectorSize)
194 Записывает в GCacheActiveBuffer значение Writer_CacheCreateBuffer(GCacheBufferSize)
195 Записывает в GCacheActiveBuffer->TailNext значение &GCacheHeadBuffer
197 Операция — static_assert(ETransport::Active == ETransport::TidPacketSync, "The important cache is transport aware");
```

<a id="sym-1580207"></a>

## UE::Trace::Private::Writer_ShutdownCache

Source/Runtime/TraceLog/Private/Trace/Important/Cache.cpp, строка 201 · function

```
void UE::Trace::Private::Writer_ShutdownCache()
```

AST · строки 201–222

```
203 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
204   Объявляет — uint32 TotalCacheToSubtract = 0;
206 Цикл — for (FCacheBuffer* Buffer = GCacheHeadBuffer; Buffer != nullptr;)
208   Объявляет — FCacheBuffer* Next = Buffer->Next;
209   Объявляет — const uint32 CacheBufferSize = Buffer->Size + sizeof(FCacheBuffer);
210   Вызывает Writer_MemoryFree(Buffer, CacheBufferSize)
211   Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
212     Обновляет TotalCacheToSubtract операцией += с CacheBufferSize
214   Записывает в Buffer значение Next
217 Вызывает Writer_MemoryFree(GCacheActiveBuffer, GCacheBufferSize)
218 Вызывает Writer_MemoryFree(GCacheCollector, GCacheCollectorSize)
219 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
220   Вызывает AtomicSubRelaxed(&GTraceStatistics.CacheAllocated, TotalCacheToSubtract + GCacheBufferSize + GCacheCollectorSize)
```

<a id="sym-1580208"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 19 · prototype

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580691)

<a id="sym-1580209"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 20 · prototype

```
void UE::Trace::Private::Writer_MemoryFree(void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580692)

<a id="sym-1580210"></a>

## UE::Trace::Private::Writer_CacheData

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 21 · prototype

```
void UE::Trace::Private::Writer_CacheData(uint8 *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580204)

<a id="sym-1580211"></a>

## UE::Trace::Private::Writer_CreateSharedBuffer

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 32 · function

```
FSharedBuffer * UE::Trace::Private::Writer_CreateSharedBuffer(uint32 SizeHint=0)
```

AST · строки 32–66

```
34 Объявляет — const uint32 OverheadSize = sizeof(FSharedBuffer) + sizeof(uint32);
36 Объявляет — uint32 BlockSize = GBlockSize;
37 Если (SizeHint + OverheadSize > GBlockSize)
39   Обновляет BlockSize операцией += с SizeHint + OverheadSize - GBlockSize
40   Обновляет BlockSize операцией += с GBlockSize - 1
41   Обновляет BlockSize операцией &= с ~(GBlockSize - 1)
46 Объявляет — constexpr uint32 MaxBufferSize = UINT16_MAX - sizeof(FTidPacket);
47 Если (BlockSize > MaxBufferSize + OverheadSize)
49   Записывает в BlockSize значение MaxBufferSize + OverheadSize
52 Объявляет — void* Block = Writer_MemoryAllocate(BlockSize, alignof(FSharedBuffer));
53 Объявляет — auto* Buffer = (FSharedBuffer*)(UPTRINT(Block) + BlockSize) - 1;
55 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
56   Вызывает AtomicAddRelaxed(&GTraceStatistics.SharedBufferAllocated, BlockSize)
59 Записывает в Buffer->Size значение uint32(UPTRINT(Buffer) - UPTRINT(Block))
60 Обновляет Buffer->Size операцией -= с sizeof(uint32)
61 Записывает в Buffer->Cursor значение (Buffer->Size << FSharedBuffer::CursorShift) | FSharedBuffer::RefInit
62 Записывает в Buffer->Next значение nullptr
63 Записывает в Buffer->Final значение 0
65 Возвращает Buffer
```

<a id="sym-1580212"></a>

## UE::Trace::Private::Writer_NextSharedBuffer

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 69 · function

```
FNextSharedBuffer UE::Trace::Private::Writer_NextSharedBuffer(FSharedBuffer * Buffer,int32 RegionStart,int32 NegSizeAndRef)
```

AST с фрагментами · строки 69–119

```
72 Объявляет — FSharedBuffer* NextBuffer;
73 Цикл с условием — while (true)
75   Объявляет — bool bBufferOwner = (RegionStart >= 0);
76   Если (LIKELY(bBufferOwner))
79     Объявляет — uint32 Size = -NegSizeAndRef >> FSharedBuffer::CursorShift;
80     Записывает в NextBuffer значение Writer_CreateSharedBuffer(Size)
81     Записывает в Buffer->Next значение NextBuffer
82     Записывает в Buffer->Final значение RegionStart >> FSharedBuffer::CursorShift
83     Вызывает AtomicStoreRelease(&GSharedBuffer, NextBuffer)
85   Иначе
87     Объявляет — int32 ThrottleRestore = ThreadThrottle();
88     Операция — ON_SCOPE_EXIT { ThreadUnthrottle(ThrottleRestore); }
91     Цикл — for (;; PlatformYield())
93       Записывает в NextBuffer значение AtomicLoadAcquire(&GSharedBuffer)
94       Если (NextBuffer != Buffer)
96         Выходит из ближайшего цикла или switch — break;
101   Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
102     Вызывает AtomicAddRelaxed(&GTraceStatistics.BytesEmitted, uint64(-Buffer->Cursor >> FSharedBuffer::CursorShift))
104   Вызывает AtomicAddRelease(&(Buffer->Cursor), int32(FSharedBuffer::RefBit))
109   Записывает в RegionStart значение AtomicAddRelaxed(&(NextBuffer->Cursor), NegSizeAndRef)
110   Если (LIKELY(RegionStart + NegSizeAndRef >= 0))
112     Выходит из ближайшего цикла или switch — break;
115   Записывает в Buffer значение NextBuffer
118 Возвращает { NextBuffer, RegionStart }
```

<a id="sym-1580213"></a>

## UE::Trace::Private::Writer_RetireSharedBufferImpl

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 122 · function

```
void UE::Trace::Private::Writer_RetireSharedBufferImpl()
```

AST · строки 122–144

```
125 Объявляет — uint8* Data = (uint8*)GTailBuffer - GTailBuffer->Size + GTailPreSent;
126 Если (auto SendSize = UPTRINT(GTailBuffer) - UPTRINT(Data) - GTailBuffer->Final)
128   Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
129     Вызывает AtomicAddRelaxed(&GTraceStatistics.BytesTraced, (uint64)SendSize)
132   Вызывает Writer_CacheData(Data, uint32(SendSize))
135 Объявляет — FSharedBuffer* Temp = GTailBuffer->Next;
136 Объявляет — const uint32 AllocSizeBytes = GTailBuffer->Size + sizeof(uint32) + sizeof(FSharedBuffer);
137 Объявляет — void* Block = (uint8*)GTailBuffer - GTailBuffer->Size - sizeof(uint32);
138 Вызывает Writer_MemoryFree(Block, AllocSizeBytes)
139 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
140   Вызывает AtomicSubRelease(&GTraceStatistics.SharedBufferAllocated, AllocSizeBytes)
142 Записывает в GTailBuffer значение Temp
143 Записывает в GTailPreSent значение 0
```

<a id="sym-1580214"></a>

## UE::Trace::Private::Writer_RetireSharedBuffer

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 147 · function

```
void UE::Trace::Private::Writer_RetireSharedBuffer()
```

AST · строки 147–160

```
150 Цикл — for (;; PlatformYield())
152   Объявляет — int32 TailCursor = AtomicLoadAcquire(&(GTailBuffer->Cursor));
153   Если (LIKELY(((TailCursor + 1) & FSharedBuffer::RefInit) == 0))
155     Выходит из ближайшего цикла или switch — break;
159 Вызывает Writer_RetireSharedBufferImpl()
```

<a id="sym-1580215"></a>

## UE::Trace::Private::Writer_UpdateSharedBuffers

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 163 · function

```
void UE::Trace::Private::Writer_UpdateSharedBuffers()
```

AST с фрагментами · строки 163–215

```
165 Объявляет — FProfilerScope _(__func__);
166 Объявляет — int32 ThrottleRestore = -1;
167 Операция — ON_SCOPE_EXIT { if (ThrottleRestore >= 0) { ThreadUnthrottle(ThrottleRestore); } }
174 Объявляет — auto ApplyThrottle = [&ThrottleRestore] () { if (ThrottleRestore < 0) { ThrottleRestore = ThreadThrottle(); } };
181 Объявляет — FSharedBuffer* HeadBuffer = AtomicLoadAcquire(&GSharedBuffer);
182 Цикл — for (;; PlatformYield())
184   Если (GTailBuffer != HeadBuffer)
186     Вызывает ApplyThrottle()
187     Вызывает Writer_RetireSharedBuffer()
188     Переходит к следующей итерации — continue;
191   Объявляет — int32 Cursor = AtomicLoadAcquire(&(HeadBuffer->Cursor));
192   Если ((Cursor + 1) & FSharedBuffer::RefInit)
194     Вызывает ApplyThrottle()
195     Переходит к следующей итерации — continue;
198   Записывает в Cursor значение Cursor >> FSharedBuffer::CursorShift
199   Если (Cursor < 0)
201     Вызывает Writer_RetireSharedBufferImpl()
202     Выходит из ближайшего цикла или switch — break;
205   Объявляет — uint32 PreSentBias = HeadBuffer->Size - GTailPreSent;
206   Если (uint32 Sendable = PreSentBias - Cursor)
208     Объявляет — uint8* Data = (uint8*)(UPTRINT(HeadBuffer) - PreSentBias);
209     Вызывает Writer_CacheData(Data, Sendable)
210     Обновляет GTailPreSent операцией += с Sendable
213   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1580216"></a>

## UE::Trace::Private::Writer_UpdateSharedBuffers::__anon107eaf6f0102

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 174 · function

```
UE::Trace::Private::Writer_UpdateSharedBuffers::__anon107eaf6f0102()
```

Лямбда AST · строки 174–179

```
174 Захват лямбды — [&ThrottleRestore]
175 Если (ThrottleRestore < 0)
177   Записывает в ThrottleRestore значение ThreadThrottle()
```

<a id="sym-1580217"></a>

## UE::Trace::Private::Writer_InitializeSharedBuffers

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 218 · function

```
void UE::Trace::Private::Writer_InitializeSharedBuffers()
```

AST · строки 218–226

```
220 Объявляет — FSharedBuffer* Buffer = Writer_CreateSharedBuffer();
222 Записывает в GTailBuffer значение Buffer
223 Записывает в GTailPreSent значение 0
225 Вызывает AtomicStoreRelease(&GSharedBuffer, Buffer)
```

<a id="sym-1580218"></a>

## UE::Trace::Private::Writer_ShutdownSharedBuffers

Source/Runtime/TraceLog/Private/Trace/Important/SharedBuffer.cpp, строка 229 · function

```
void UE::Trace::Private::Writer_ShutdownSharedBuffers()
```

AST · строки 229–231

```
230 Пустое тело функции.
```

<a id="sym-1580219"></a>

## LZ4_isLittleEndian

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 279 · function

```
unsigned LZ4_isLittleEndian(void)
```

AST · строки 279–283

```
281 Объявляет — const union { U32 u; BYTE c[4]; } one = { 1 };
282 Возвращает one.c[0]
```

<a id="sym-1580220"></a>

## LZ4_read16

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 289 · function

```
U16 LZ4_read16(const void * memPtr)
```

AST · строки 289–289

```
289 Возвращает *(const U16*) memPtr
```

<a id="sym-1580221"></a>

## LZ4_read32

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 290 · function

```
U32 LZ4_read32(const void * memPtr)
```

AST · строки 290–290

```
290 Возвращает *(const U32*) memPtr
```

<a id="sym-1580222"></a>

## LZ4_read_ARCH

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 291 · function

```
reg_t LZ4_read_ARCH(const void * memPtr)
```

AST · строки 291–291

```
291 Возвращает *(const reg_t*) memPtr
```

<a id="sym-1580223"></a>

## LZ4_write16

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 293 · function

```
void LZ4_write16(void * memPtr,U16 value)
```

AST · строки 293–293

```
293 Записывает в *(U16*)memPtr значение value
```

<a id="sym-1580224"></a>

## LZ4_write32

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 294 · function

```
void LZ4_write32(void * memPtr,U32 value)
```

AST · строки 294–294

```
294 Записывает в *(U32*)memPtr значение value
```

<a id="sym-1580225"></a>

## LZ4_read16

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 302 · function

```
U16 LZ4_read16(const void * ptr)
```

AST · строки 302–302

```
302 Возвращает ((const unalign*)ptr)->u16
```

<a id="sym-1580226"></a>

## LZ4_read32

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 303 · function

```
U32 LZ4_read32(const void * ptr)
```

AST · строки 303–303

```
303 Возвращает ((const unalign*)ptr)->u32
```

<a id="sym-1580227"></a>

## LZ4_read_ARCH

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 304 · function

```
reg_t LZ4_read_ARCH(const void * ptr)
```

AST · строки 304–304

```
304 Возвращает ((const unalign*)ptr)->uArch
```

<a id="sym-1580228"></a>

## LZ4_write16

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 306 · function

```
void LZ4_write16(void * memPtr,U16 value)
```

AST · строки 306–306

```
306 Записывает в ((unalign*)memPtr)->u16 значение value
```

<a id="sym-1580229"></a>

## LZ4_write32

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 307 · function

```
void LZ4_write32(void * memPtr,U32 value)
```

AST · строки 307–307

```
307 Записывает в ((unalign*)memPtr)->u32 значение value
```

<a id="sym-1580230"></a>

## LZ4_read16

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 311 · function

```
U16 LZ4_read16(const void * memPtr)
```

AST · строки 311–314

```
313 Объявляет — U16 val;
313 Вызывает memcpy(&val, memPtr, sizeof(val))
313 Возвращает val
```

<a id="sym-1580231"></a>

## LZ4_read32

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 316 · function

```
U32 LZ4_read32(const void * memPtr)
```

AST · строки 316–319

```
318 Объявляет — U32 val;
318 Вызывает memcpy(&val, memPtr, sizeof(val))
318 Возвращает val
```

<a id="sym-1580232"></a>

## LZ4_read_ARCH

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 321 · function

```
reg_t LZ4_read_ARCH(const void * memPtr)
```

AST · строки 321–324

```
323 Объявляет — reg_t val;
323 Вызывает memcpy(&val, memPtr, sizeof(val))
323 Возвращает val
```

<a id="sym-1580233"></a>

## LZ4_write16

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 326 · function

```
void LZ4_write16(void * memPtr,U16 value)
```

AST · строки 326–329

```
328 Вызывает memcpy(memPtr, &value, sizeof(value))
```

<a id="sym-1580234"></a>

## LZ4_write32

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 331 · function

```
void LZ4_write32(void * memPtr,U32 value)
```

AST · строки 331–334

```
333 Вызывает memcpy(memPtr, &value, sizeof(value))
```

<a id="sym-1580235"></a>

## LZ4_readLE16

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 339 · function

```
U16 LZ4_readLE16(const void * memPtr)
```

AST · строки 339–347

```
341 Если (LZ4_isLittleEndian())
342   Возвращает LZ4_read16(memPtr)
343 Иначе
344   Объявляет — const BYTE* p = (const BYTE*)memPtr;
345   Возвращает (U16)((U16)p[0] + (p[1]<<8))
```

<a id="sym-1580236"></a>

## LZ4_writeLE16

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 349 · function

```
void LZ4_writeLE16(void * memPtr,U16 value)
```

AST · строки 349–358

```
351 Если (LZ4_isLittleEndian())
352   Вызывает LZ4_write16(memPtr, value)
353 Иначе
354   Объявляет — BYTE* p = (BYTE*)memPtr;
355   Записывает в p[0] значение (BYTE) value
356   Записывает в p[1] значение (BYTE)(value>>8)
```

<a id="sym-1580237"></a>

## LZ4_wildCopy8

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 362 · function

```
LZ4_FORCE_O2_INLINE_GCC_PPC64LE void LZ4_wildCopy8(void * dstPtr,const void * srcPtr,void * dstEnd)
```

AST · строки 362–369

```
364 Объявляет — BYTE* d = (BYTE*)dstPtr;
365 Объявляет — const BYTE* s = (const BYTE*)srcPtr;
366 Объявляет — BYTE* const e = (BYTE*)dstEnd;
368 Тело цикла — do
368   Вызывает memcpy(d,s,8)
368   Обновляет d операцией += с 8
368   Обновляет s операцией += с 8
368 Условие продолжения — (d<e)
```

<a id="sym-1580238"></a>

## LZ4_memcpy_using_offset_base

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 391 · function

```
LZ4_FORCE_O2_INLINE_GCC_PPC64LE void LZ4_memcpy_using_offset_base(BYTE * dstPtr,const BYTE * srcPtr,BYTE * dstEnd,const size_t offset)
```

AST · строки 391–409

```
393 Если (offset < 8)
394   Записывает в dstPtr[0] значение srcPtr[0]
395   Записывает в dstPtr[1] значение srcPtr[1]
396   Записывает в dstPtr[2] значение srcPtr[2]
397   Записывает в dstPtr[3] значение srcPtr[3]
398   Обновляет srcPtr операцией += с inc32table[offset]
399   Вызывает memcpy(dstPtr+4, srcPtr, 4)
400   Обновляет srcPtr операцией -= с dec64table[offset]
401   Обновляет dstPtr операцией += с 8
402 Иначе
403   Вызывает memcpy(dstPtr, srcPtr, 8)
404   Обновляет dstPtr операцией += с 8
405   Обновляет srcPtr операцией += с 8
408 Вызывает LZ4_wildCopy8(dstPtr, srcPtr, dstEnd)
```

<a id="sym-1580239"></a>

## LZ4_wildCopy32

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 415 · function

```
LZ4_FORCE_O2_INLINE_GCC_PPC64LE void LZ4_wildCopy32(void * dstPtr,const void * srcPtr,void * dstEnd)
```

AST · строки 415–422

```
417 Объявляет — BYTE* d = (BYTE*)dstPtr;
418 Объявляет — const BYTE* s = (const BYTE*)srcPtr;
419 Объявляет — BYTE* const e = (BYTE*)dstEnd;
421 Тело цикла — do
421   Вызывает memcpy(d,s,16)
421   Вызывает memcpy(d+16,s+16,16)
421   Обновляет d операцией += с 32
421   Обновляет s операцией += с 32
421 Условие продолжения — (d<e)
```

<a id="sym-1580240"></a>

## LZ4_memcpy_using_offset

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 428 · function

```
LZ4_FORCE_O2_INLINE_GCC_PPC64LE void LZ4_memcpy_using_offset(BYTE * dstPtr,const BYTE * srcPtr,BYTE * dstEnd,const size_t offset)
```

AST · строки 428–459

```
430 Объявляет — BYTE v[8];
432 Вызывает assert(dstEnd >= dstPtr + MINMATCH)
433 Вызывает LZ4_write32(dstPtr, 0)
435 Выбор ветви — switch(offset)
436   Ветка 1
437     Вызывает memset(v, *srcPtr, 8)
438     Выходит из ближайшего цикла или switch — break;
439   Ветка 2
440     Вызывает memcpy(v, srcPtr, 2)
441     Вызывает memcpy(&v[2], srcPtr, 2)
442     Вызывает memcpy(&v[4], &v[0], 4)
443     Выходит из ближайшего цикла или switch — break;
444   Ветка 4
445     Вызывает memcpy(v, srcPtr, 4)
446     Вызывает memcpy(&v[4], srcPtr, 4)
447     Выходит из ближайшего цикла или switch — break;
448   Ветка default
449     Вызывает LZ4_memcpy_using_offset_base(dstPtr, srcPtr, dstEnd, offset)
450     Завершает вызов без значения
453 Вызывает memcpy(dstPtr, v, 8)
454 Обновляет dstPtr операцией += с 8
455 Цикл с условием — while (dstPtr < dstEnd)
456   Вызывает memcpy(dstPtr, v, 8)
457   Обновляет dstPtr операцией += с 8
```

<a id="sym-1580241"></a>

## LZ4_NbCommonBytes

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 466 · function

```
unsigned LZ4_NbCommonBytes(reg_t val)
```

AST · строки 466–535

```
468 Если (LZ4_isLittleEndian())
469   Если (sizeof(val)==8)
470     Ветка препроцессора — # if defined(_MSC_VER) && defined(_WIN64) && !defined(LZ4_FORCE_SW_BITCOUNT)
471       Объявляет — unsigned long r = 0;
472       Вызывает _BitScanForward64( &r, (U64)val )
473       Возвращает (int)(r>>3)
474       Ветка препроцессора — # elif (defined(__clang__) || (defined(__GNUC__) && (__GNUC__>=3))) && !defined(LZ4_FORCE_SW_BITCOUNT)
475         Возвращает (unsigned)__builtin_ctzll((U64)val) >> 3
476         Ветка препроцессора — # else
477           Объявляет — static const int DeBruijnBytePos[64] = { 0, 0, 0, 0, 0, 1, 1, 2, 0, 3, 1, 3, 1, 4, 2, 7, 0, 2, 3, 6, 1, 5, 3, 5, 1, 3, 4, 4, 2, 5, 6, 7, 7, 0, 1, 2, 3, 3, 4, 6, 2, 6, 5, 5, 3, 4, 5, 6, 7, 1, 2, 4, 6, 4, 4, 5, 7, 2, 6, 5, 7, 6, 7, 7 };
485           Возвращает DeBruijnBytePos[((U64)((val & -(long long)val) * 0x0218A392CDABBD3FULL)) >> 58]
487   Иначе
488     Ветка препроцессора — # if defined(_MSC_VER) && !defined(LZ4_FORCE_SW_BITCOUNT)
489       Объявляет — unsigned long r;
490       Вызывает _BitScanForward( &r, (U32)val )
491       Возвращает (int)(r>>3)
492       Ветка препроцессора — # elif (defined(__clang__) || (defined(__GNUC__) && (__GNUC__>=3))) && !defined(LZ4_FORCE_SW_BITCOUNT)
493         Возвращает (unsigned)__builtin_ctz((U32)val) >> 3
494         Ветка препроцессора — # else
495           Объявляет — static const int DeBruijnBytePos[32] = { 0, 0, 3, 0, 3, 1, 3, 0, 3, 2, 2, 1, 3, 2, 0, 1, 3, 3, 1, 2, 2, 2, 2, 0, 3, 1, 2, 0, 1, 0, 1, 1 };
499           Возвращает DeBruijnBytePos[((U32)((val & -(S32)val) * 0x077CB531U)) >> 27]
502 Иначе
503   Если (sizeof(val)==8)
504     Ветка препроцессора — # if defined(_MSC_VER) && defined(_WIN64) && !defined(LZ4_FORCE_SW_BITCOUNT)
505       Объявляет — unsigned long r = 0;
506       Вызывает _BitScanReverse64( &r, val )
507       Возвращает (unsigned)(r>>3)
508       Ветка препроцессора — # elif (defined(__clang__) || (defined(__GNUC__) && (__GNUC__>=3))) && !defined(LZ4_FORCE_SW_BITCOUNT)
509         Возвращает (unsigned)__builtin_clzll((U64)val) >> 3
510         Ветка препроцессора — # else
511           Объявляет — static const U32 by32 = sizeof(val)*4;
514           Объявляет — unsigned r;
515           Если (!(val>>by32))
515             Записывает в r значение 4
515           Иначе
515             Записывает в r значение 0
515             Обновляет val операцией >>= с by32
516           Если (!(val>>16))
516             Обновляет r операцией += с 2
516             Обновляет val операцией >>= с 8
516           Иначе
516             Обновляет val операцией >>= с 24
517           Обновляет r операцией += с (!val)
518           Возвращает r
520   Иначе
521     Ветка препроцессора — # if defined(_MSC_VER) && !defined(LZ4_FORCE_SW_BITCOUNT)
522       Объявляет — unsigned long r = 0;
523       Вызывает _BitScanReverse( &r, (unsigned long)val )
524       Возвращает (unsigned)(r>>3)
525       Ветка препроцессора — # elif (defined(__clang__) || (defined(__GNUC__) && (__GNUC__>=3))) && !defined(LZ4_FORCE_SW_BITCOUNT)
526         Возвращает (unsigned)__builtin_clz((U32)val) >> 3
527         Ветка препроцессора — # else
528           Объявляет — unsigned r;
529           Если (!(val>>16))
529             Записывает в r значение 2
529             Обновляет val операцией >>= с 8
529           Иначе
529             Записывает в r значение 0
529             Обновляет val операцией >>= с 24
530           Обновляет r операцией += с (!val)
531           Возвращает r
```

<a id="sym-1580242"></a>

## LZ4_count

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 539 · function

```
LZ4_FORCE_INLINE unsigned LZ4_count(const BYTE * pIn,const BYTE * pMatch,const BYTE * pInLimit)
```

AST · строки 539–562

```
541 Объявляет — const BYTE* const pStart = pIn;
543 Если (likely(pIn < pInLimit-(STEPSIZE-1)))
544   Объявляет — reg_t const diff = LZ4_read_ARCH(pMatch) ^ LZ4_read_ARCH(pIn);
545   Если (!diff)
546     Обновляет pIn операцией += с STEPSIZE
546     Обновляет pMatch операцией += с STEPSIZE
547   Иначе
548     Возвращает LZ4_NbCommonBytes(diff)
551 Цикл с условием — while (likely(pIn < pInLimit-(STEPSIZE-1)))
552   Объявляет — reg_t const diff = LZ4_read_ARCH(pMatch) ^ LZ4_read_ARCH(pIn);
553   Если (!diff)
553     Обновляет pIn операцией += с STEPSIZE
553     Обновляет pMatch операцией += с STEPSIZE
553     Переходит к следующей итерации — continue;
554   Обновляет pIn операцией += с LZ4_NbCommonBytes(diff)
555   Возвращает (unsigned)(pIn - pStart)
558 Если ((STEPSIZE==8) && (pIn<(pInLimit-3)) && (LZ4_read32(pMatch) == LZ4_read32(pIn)))
558   Обновляет pIn операцией += с 4
558   Обновляет pMatch операцией += с 4
559 Если ((pIn<(pInLimit-1)) && (LZ4_read16(pMatch) == LZ4_read16(pIn)))
559   Обновляет pIn операцией += с 2
559   Обновляет pMatch операцией += с 2
560 Если ((pIn<pInLimit) && (*pMatch == *pIn))
560   Операция — pIn++
561 Возвращает (unsigned)(pIn - pStart)
```

<a id="sym-1580243"></a>

## LZ4_versionNumber

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 608 · function

```
int LZ4_versionNumber(void)
```

AST · строки 608–608

```
608 Возвращает LZ4_VERSION_NUMBER
```

<a id="sym-1580244"></a>

## LZ4_versionString

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 609 · function

```
const char * LZ4_versionString(void)
```

AST · строки 609–609

```
609 Возвращает LZ4_VERSION_STRING
```

<a id="sym-1580245"></a>

## LZ4_compressBound

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 610 · function

```
int LZ4_compressBound(int isize)
```

Возвращает результат LZ4_COMPRESSBOUND с аргументами isize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–610

```
610 Возвращает LZ4_COMPRESSBOUND(isize)
```

<a id="sym-1580246"></a>

## LZ4_sizeofState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 611 · function

```
int LZ4_sizeofState()
```

AST · строки 611–611

```
611 Возвращает LZ4_STREAMSIZE
```

<a id="sym-1580247"></a>

## LZ4_hash5

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 650 · function

```
U32 LZ4_hash5(U64 sequence,tableType_t const tableType)
```

AST · строки 650–660

```
652 Объявляет — const U32 hashLog = (tableType == byU16) ? LZ4_HASHLOG+1 : LZ4_HASHLOG;
653 Если (LZ4_isLittleEndian())
654   Объявляет — const U64 prime5bytes = 889523592379ULL;
655   Возвращает (U32)(((sequence << 24) * prime5bytes) >> (64 - hashLog))
656 Иначе
657   Объявляет — const U64 prime8bytes = 11400714785074694791ULL;
658   Возвращает (U32)(((sequence >> 24) * prime8bytes) >> (64 - hashLog))
```

<a id="sym-1580248"></a>

## LZ4_hashPosition

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 662 · function

```
LZ4_FORCE_INLINE U32 LZ4_hashPosition(const void * const p,tableType_t const tableType)
```

AST · строки 662–666

```
664 Если ((sizeof(reg_t)==8) && (tableType != byU16))
664   Возвращает LZ4_hash5(LZ4_read_ARCH(p), tableType)
665 Возвращает LZ4_hash4(LZ4_read32(p), tableType)
```

<a id="sym-1580249"></a>

## LZ4_clearHash

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 668 · function

```
void LZ4_clearHash(U32 h,void * tableBase,tableType_t const tableType)
```

AST · строки 668–678

```
670 Выбор ветви — switch (tableType)
672   Ветка default
673   Ветка clearedTable
673     Вызывает assert(0)
673     Завершает вызов без значения
674   Ветка byPtr
674     Объявляет — const BYTE** hashTable = (const BYTE**)tableBase;
674     Записывает в hashTable[h] значение NULL
674     Завершает вызов без значения
675   Ветка byU32
675     Объявляет — U32* hashTable = (U32*) tableBase;
675     Записывает в hashTable[h] значение 0
675     Завершает вызов без значения
676   Ветка byU16
676     Объявляет — U16* hashTable = (U16*) tableBase;
676     Записывает в hashTable[h] значение 0
676     Завершает вызов без значения
```

<a id="sym-1580250"></a>

## LZ4_putIndexOnHash

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 680 · function

```
void LZ4_putIndexOnHash(U32 idx,U32 h,void * tableBase,tableType_t const tableType)
```

AST · строки 680–690

```
682 Выбор ветви — switch (tableType)
684   Ветка default
685   Ветка clearedTable
686   Ветка byPtr
686     Вызывает assert(0)
686     Завершает вызов без значения
687   Ветка byU32
687     Объявляет — U32* hashTable = (U32*) tableBase;
687     Записывает в hashTable[h] значение idx
687     Завершает вызов без значения
688   Ветка byU16
688     Объявляет — U16* hashTable = (U16*) tableBase;
688     Вызывает assert(idx < 65536)
688     Записывает в hashTable[h] значение (U16)idx
688     Завершает вызов без значения
```

<a id="sym-1580251"></a>

## LZ4_putPositionOnHash

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 692 · function

```
void LZ4_putPositionOnHash(const BYTE * p,U32 h,void * tableBase,tableType_t const tableType,const BYTE * srcBase)
```

AST · строки 692–703

```
696 Выбор ветви — switch (tableType)
698   Ветка clearedTable
698     Вызывает assert(0)
698     Завершает вызов без значения
699   Ветка byPtr
699     Объявляет — const BYTE** hashTable = (const BYTE**)tableBase;
699     Записывает в hashTable[h] значение p
699     Завершает вызов без значения
700   Ветка byU32
700     Объявляет — U32* hashTable = (U32*) tableBase;
700     Записывает в hashTable[h] значение (U32)(p-srcBase)
700     Завершает вызов без значения
701   Ветка byU16
701     Объявляет — U16* hashTable = (U16*) tableBase;
701     Записывает в hashTable[h] значение (U16)(p-srcBase)
701     Завершает вызов без значения
```

<a id="sym-1580252"></a>

## LZ4_putPosition

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 705 · function

```
LZ4_FORCE_INLINE void LZ4_putPosition(const BYTE * p,void * tableBase,tableType_t tableType,const BYTE * srcBase)
```

AST · строки 705–709

```
707 Объявляет — U32 const h = LZ4_hashPosition(p, tableType);
708 Вызывает LZ4_putPositionOnHash(p, h, tableBase, tableType, srcBase)
```

<a id="sym-1580253"></a>

## LZ4_getIndexOnHash

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 717 · function

```
U32 LZ4_getIndexOnHash(U32 h,const void * tableBase,tableType_t tableType)
```

AST · строки 717–731

```
719 Вызывает LZ4_STATIC_ASSERT(LZ4_MEMORY_USAGE > 2)
720 Если (tableType == byU32)
721   Объявляет — const U32* const hashTable = (const U32*) tableBase;
722   Вызывает assert(h < (1U << (LZ4_MEMORY_USAGE-2)))
723   Возвращает hashTable[h]
725 Если (tableType == byU16)
726   Объявляет — const U16* const hashTable = (const U16*) tableBase;
727   Вызывает assert(h < (1U << (LZ4_MEMORY_USAGE-1)))
728   Возвращает hashTable[h]
730 Вызывает assert(0)
730 Возвращает 0
```

<a id="sym-1580254"></a>

## LZ4_getPositionOnHash

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 733 · function

```
const BYTE * LZ4_getPositionOnHash(U32 h,const void * tableBase,tableType_t tableType,const BYTE * srcBase)
```

AST · строки 733–738

```
735 Если (tableType == byPtr)
735   Объявляет — const BYTE* const* hashTable = (const BYTE* const*) tableBase;
735   Возвращает hashTable[h]
736 Если (tableType == byU32)
736   Объявляет — const U32* const hashTable = (const U32*) tableBase;
736   Возвращает hashTable[h] + srcBase
737 Объявляет — const U16* const hashTable = (const U16*) tableBase;
737 Возвращает hashTable[h] + srcBase
```

<a id="sym-1580255"></a>

## LZ4_getPosition

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 741 · function

```
LZ4_FORCE_INLINE const BYTE * LZ4_getPosition(const BYTE * p,const void * tableBase,tableType_t tableType,const BYTE * srcBase)
```

AST · строки 741–747

```
745 Объявляет — U32 const h = LZ4_hashPosition(p, tableType);
746 Возвращает LZ4_getPositionOnHash(h, tableBase, tableType, srcBase)
```

<a id="sym-1580256"></a>

## LZ4_prepareTable

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 750 · function

```
LZ4_FORCE_INLINE void LZ4_prepareTable(LZ4_stream_t_internal * const cctx,const int inputSize,const tableType_t tableType)
```

AST с фрагментами · строки 750–796

```
756 Если (cctx->dirty)
757   Вызывает DEBUGLOG(5, "LZ4_prepareTable: Full reset for %p", cctx)
758   Вызывает MEM_INIT(cctx, 0, sizeof(LZ4_stream_t_internal))
759   Завершает вызов без значения
766 Если (cctx->tableType != clearedTable)
767   Вызывает assert(inputSize >= 0)
768   Если (cctx->tableType != tableType || ((tableType == byU16) && cctx->currentOffset + (unsigned)inputSize >= 0xFFFFU) || ((tableType == byU32) && cctx->currentOffset > 1 GB) || tableType == byPtr || inputSize >= 4 KB)
774     Вызывает DEBUGLOG(4, "LZ4_prepareTable: Resetting table in %p", cctx)
775     Вызывает MEM_INIT(cctx->hashTable, 0, LZ4_HASHTABLESIZE)
776     Записывает в cctx->currentOffset значение 0
777     Записывает в cctx->tableType значение clearedTable
778   Иначе
779     Вызывает DEBUGLOG(4, "LZ4_prepareTable: Re-use hash table (no reset)")
787 Если (cctx->currentOffset != 0 && tableType == byU32)
788   Вызывает DEBUGLOG(5, "LZ4_prepareTable: adding 64KB to currentOffset")
789   Обновляет cctx->currentOffset операцией += с 64
793 Записывает в cctx->dictCtx значение NULL
794 Записывает в cctx->dictionary значение NULL
795 Записывает в cctx->dictSize значение 0
```

<a id="sym-1580257"></a>

## LZ4_compress_generic

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 800 · function

```
LZ4_FORCE_INLINE int LZ4_compress_generic(LZ4_stream_t_internal * const cctx,const char * const source,char * const dest,const int inputSize,int * inputConsumed,const int maxOutputSize,const limitedOutput_directive outputDirective,const tableType_t tableType,const dict_directive dictDirective,const dictIssue_directive dictIssue,const int acceleration)
```

AST с фрагментами · строки 800–1188

```
813 Объявляет — int result;
814 Объявляет — const BYTE* ip = (const BYTE*) source;
816 Объявляет — U32 const startIndex = cctx->currentOffset;
817 Объявляет — const BYTE* base = (const BYTE*) source - startIndex;
818 Объявляет — const BYTE* lowLimit;
820 Объявляет — const LZ4_stream_t_internal* dictCtx = (const LZ4_stream_t_internal*) cctx->dictCtx;
821 Объявляет — const BYTE* const dictionary = dictDirective == usingDictCtx ? dictCtx->dictionary : cctx->dictionary;
823 Объявляет — const U32 dictSize = dictDirective == usingDictCtx ? dictCtx->dictSize : cctx->dictSize;
825 Объявляет — const U32 dictDelta = (dictDirective == usingDictCtx) ? startIndex - dictCtx->currentOffset : 0;
827 Объявляет — int const maybe_extMem = (dictDirective == usingExtDict) || (dictDirective == usingDictCtx);
828 Объявляет — U32 const prefixIdxLimit = startIndex - dictSize;
829 Объявляет — const BYTE* const dictEnd = dictionary + dictSize;
830 Объявляет — const BYTE* anchor = (const BYTE*) source;
831 Объявляет — const BYTE* const iend = ip + inputSize;
832 Объявляет — const BYTE* const mflimitPlusOne = iend - MFLIMIT + 1;
833 Объявляет — const BYTE* const matchlimit = iend - LASTLITERALS;
837 Объявляет — const BYTE* dictBase = (dictDirective == usingDictCtx) ? dictionary + dictSize - dictCtx->currentOffset : dictionary + dictSize - startIndex;
841 Объявляет — BYTE* op = (BYTE*) dest;
842 Объявляет — BYTE* const olimit = op + maxOutputSize;
844 Объявляет — U32 offset = 0;
845 Объявляет — U32 forwardH;
847 Вызывает DEBUGLOG(5, "LZ4_compress_generic: srcSize=%i, tableType=%u", inputSize, tableType)
850 Если (outputDirective == fillOutput && maxOutputSize < 1)
850   Возвращает 0
851 Если ((U32)inputSize > (U32)LZ4_MAX_INPUT_SIZE)
851   Возвращает 0
852 Если ((tableType == byU16) && (inputSize>=LZ4_64Klimit))
852   Возвращает 0
853 Если (tableType==byPtr)
853   Вызывает assert(dictDirective==noDict)
854 Вызывает assert(acceleration >= 1)
856 Записывает в lowLimit значение (const BYTE*)source - (dictDirective == withPrefix64k ? dictSize : 0)
859 Если (dictDirective == usingDictCtx)
862   Записывает в cctx->dictCtx значение NULL
863   Записывает в cctx->dictSize значение (U32)inputSize
864 Иначе
865   Обновляет cctx->dictSize операцией += с (U32)inputSize
867 Обновляет cctx->currentOffset операцией += с (U32)inputSize
868 Записывает в cctx->tableType значение (U16)tableType
870 Если (inputSize<LZ4_minLength)
870   Переходит к метке — goto _last_literals;
873 Вызывает LZ4_putPosition(ip, cctx->hashTable, tableType, base)
874 Операция — ip++
874 Записывает в forwardH значение LZ4_hashPosition(ip, tableType)
877 Цикл — for ( ; ; )
878   Объявляет — const BYTE* match;
879   Объявляет — BYTE* token;
880   Объявляет — const BYTE* filledIp;
883   Если (tableType == byPtr)
884     Объявляет — const BYTE* forwardIp = ip;
885     Объявляет — int step = 1;
886     Объявляет — int searchMatchNb = acceleration << LZ4_skipTrigger;
887     Тело цикла — do
888       Объявляет — U32 const h = forwardH;
889       Записывает в ip значение forwardIp
890       Обновляет forwardIp операцией += с step
891       Записывает в step значение (searchMatchNb++ >> LZ4_skipTrigger)
893       Если (unlikely(forwardIp > mflimitPlusOne))
893         Переходит к метке — goto _last_literals;
894       Вызывает assert(ip < mflimitPlusOne)
896       Записывает в match значение LZ4_getPositionOnHash(h, cctx->hashTable, tableType, base)
897       Записывает в forwardH значение LZ4_hashPosition(forwardIp, tableType)
898       Вызывает LZ4_putPositionOnHash(ip, h, cctx->hashTable, tableType, base)
887     Условие продолжения — ( (match+LZ4_DISTANCE_MAX < ip) || (LZ4_read32(match) != LZ4_read32(ip)) )
903   Иначе
905     Объявляет — const BYTE* forwardIp = ip;
906     Объявляет — int step = 1;
907     Объявляет — int searchMatchNb = acceleration << LZ4_skipTrigger;
908     Тело цикла — do
909       Объявляет — U32 const h = forwardH;
910       Объявляет — U32 const current = (U32)(forwardIp - base);
911       Объявляет — U32 matchIndex = LZ4_getIndexOnHash(h, cctx->hashTable, tableType);
912       Вызывает assert(matchIndex <= current)
913       Вызывает assert(forwardIp - base < (ptrdiff_t)(2 GB - 1))
914       Записывает в ip значение forwardIp
915       Обновляет forwardIp операцией += с step
916       Записывает в step значение (searchMatchNb++ >> LZ4_skipTrigger)
918       Если (unlikely(forwardIp > mflimitPlusOne))
918         Переходит к метке — goto _last_literals;
919       Вызывает assert(ip < mflimitPlusOne)
921       Если (dictDirective == usingDictCtx)
922         Если (matchIndex < startIndex)
924           Вызывает assert(tableType == byU32)
925           Записывает в matchIndex значение LZ4_getIndexOnHash(h, dictCtx->hashTable, byU32)
926           Записывает в match значение dictBase + matchIndex
927           Обновляет matchIndex операцией += с dictDelta
928           Записывает в lowLimit значение dictionary
929         Иначе
930           Записывает в match значение base + matchIndex
931           Записывает в lowLimit значение (const BYTE*)source
933       Иначе
933         Если (dictDirective==usingExtDict)
934           Если (matchIndex < startIndex)
935             Вызывает DEBUGLOG(7, "extDict candidate: matchIndex=%5u  <  startIndex=%5u", matchIndex, startIndex)
936             Вызывает assert(startIndex - matchIndex >= MINMATCH)
937             Записывает в match значение dictBase + matchIndex
938             Записывает в lowLimit значение dictionary
939           Иначе
940             Записывает в match значение base + matchIndex
941             Записывает в lowLimit значение (const BYTE*)source
943         Иначе
944           Записывает в match значение base + matchIndex
946       Записывает в forwardH значение LZ4_hashPosition(forwardIp, tableType)
947       Вызывает LZ4_putIndexOnHash(current, h, cctx->hashTable, tableType)
949       Вызывает DEBUGLOG(7, "candidate at pos=%u  (offset=%u \n", matchIndex, current - matchIndex)
950       Если ((dictIssue == dictSmall) && (matchIndex < prefixIdxLimit))
950         Переходит к следующей итерации — continue;
951       Вызывает assert(matchIndex < current)
952       Если ( ((tableType != byU16) || (LZ4_DISTANCE_MAX < LZ4_DISTANCE_ABSOLUTE_MAX)) && (matchIndex+LZ4_DISTANCE_MAX < current))
954         Переходит к следующей итерации — continue;
956       Вызывает assert((current - matchIndex) <= LZ4_DISTANCE_MAX)
958       Если (LZ4_read32(match) == LZ4_read32(ip))
959         Если (maybe_extMem)
959           Записывает в offset значение current - matchIndex
960         Выходит из ближайшего цикла или switch — break;
908     Условие продолжения — (1)
967   Записывает в filledIp значение ip
968   Цикл с условием — while (((ip>anchor) & (match > lowLimit)) && (unlikely(ip[-1]==match[-1])))
968     Операция — ip--
968     Операция — match--
971   Объявляет — unsigned const litLength = (unsigned)(ip - anchor);
972   Записывает в token значение op++
973   Если ((outputDirective == limitedOutput) && /* Check output buffer overflow */ (unlikely(op + litLength + (2 + 1 + LASTLITERALS) + (litLength/255) > olimit)) )
975     Возвращает 0
977   Если ((outputDirective == fillOutput) && (unlikely(op + (litLength+240)/255 /* litlen */ + litLength /* literals */ + 2 /* offset */ + 1 /* token */ + MFLIMIT - MINMATCH /* min last literals so last match is <= end - MFLIMIT */ > olimit)))
979     Операция — op--
980     Переходит к метке — goto _last_literals;
982   Если (litLength >= RUN_MASK)
983     Объявляет — int len = (int)(litLength - RUN_MASK);
984     Записывает в *token значение (RUN_MASK<<ML_BITS)
985     Цикл — for(; len >= 255 ; len-=255)
985       Записывает в *op++ значение 255
986     Записывает в *op++ значение (BYTE)len
988   Иначе
988     Записывает в *token значение (BYTE)(litLength<<ML_BITS)
991   Вызывает LZ4_wildCopy8(op, anchor, op+litLength)
992   Обновляет op операцией += с litLength
993   Вызывает DEBUGLOG(6, "seq.start:%i, literals=%u, match.start:%i", (int)(anchor-(const BYTE*)source), litLength, (int)(ip-(const BYTE*)source))
997   Операция — _next_match: /* at this stage, the following variables must be correctly set : * - ip : at start of LZ operation * - match : at start of previous pattern occurence; can be within current prefix, or within extDict * - offset : if maybe_ext_memSegment==1 (constant) * - lowLimit : must be == dictionary to mean "match is within extDict"; must be == source otherwise * - token and *token : position to write 4-bits for match length; higher 4-bits for literal length supposed already written */ if ((outputDirective == fillOutput) && (op + 2 /* offset */ + 1 /* token */ + MFLIMIT - MINMATCH /* min last literals so last match is <= end - MFLIMIT */ > olimit)) { /* the match was too close to the end, rewind and go to last literals */ op = token; goto _last_literals; }
1014   Если (maybe_extMem)
1015     Вызывает DEBUGLOG(6, "             with offset=%u  (ext if > %i)", offset, (int)(ip - (const BYTE*)source))
1016     Вызывает assert(offset <= LZ4_DISTANCE_MAX && offset > 0)
1017     Вызывает LZ4_writeLE16(op, (U16)offset)
1017     Обновляет op операцией += с 2
1018   Иначе
1019     Вызывает DEBUGLOG(6, "             with offset=%u  (same segment)", (U32)(ip - match))
1020     Вызывает assert(ip-match <= LZ4_DISTANCE_MAX)
1021     Вызывает LZ4_writeLE16(op, (U16)(ip - match))
1021     Обновляет op операцией += с 2
1025   Объявляет — unsigned matchCode;
1027   Если ( (dictDirective==usingExtDict || dictDirective==usingDictCtx) && (lowLimit==dictionary) /* match within extDict */ )
1029     Объявляет — const BYTE* limit = ip + (dictEnd-match);
1030     Вызывает assert(dictEnd > match)
1031     Если (limit > matchlimit)
1031       Записывает в limit значение matchlimit
1032     Записывает в matchCode значение LZ4_count(ip+MINMATCH, match+MINMATCH, limit)
1033     Обновляет ip операцией += с (size_t)matchCode + MINMATCH
1034     Если (ip==limit)
1035       Объявляет — unsigned const more = LZ4_count(limit, (const BYTE*)source, matchlimit);
1036       Обновляет matchCode операцией += с more
1037       Обновляет ip операцией += с more
1039     Вызывает DEBUGLOG(6, "             with matchLength=%u starting in extDict", matchCode+MINMATCH)
1040   Иначе
1041     Записывает в matchCode значение LZ4_count(ip+MINMATCH, match+MINMATCH, matchlimit)
1042     Обновляет ip операцией += с (size_t)matchCode + MINMATCH
1043     Вызывает DEBUGLOG(6, "             with matchLength=%u", matchCode+MINMATCH)
1046   Если ((outputDirective) && /* Check output buffer overflow */ (unlikely(op + (1 + LASTLITERALS) + (matchCode+240)/255 > olimit)) )
1048     Если (outputDirective == fillOutput)
1050       Объявляет — U32 newMatchCode = 15 /* in token */ - 1 /* to avoid needing a zero byte */ + ((U32)(olimit - op) - 1 - LASTLITERALS) * 255;
1051       Обновляет ip операцией -= с matchCode - newMatchCode
1052       Вызывает assert(newMatchCode < matchCode)
1053       Записывает в matchCode значение newMatchCode
1054       Если (unlikely(ip <= filledIp))
1060         Объявляет — const BYTE* ptr;
1061         Вызывает DEBUGLOG(5, "Clearing %u positions", (U32)(filledIp - ip))
1062         Цикл — for (ptr = ip; ptr <= filledIp; ++ptr)
1063           Объявляет — U32 const h = LZ4_hashPosition(ptr, tableType);
1064           Вызывает LZ4_clearHash(h, cctx->hashTable, tableType)
1067     Иначе
1068       Вызывает assert(outputDirective == limitedOutput)
1069       Возвращает 0
1072   Если (matchCode >= ML_MASK)
1073     Обновляет *token операцией += с ML_MASK
1074     Обновляет matchCode операцией -= с ML_MASK
1075     Вызывает LZ4_write32(op, 0xFFFFFFFF)
1076     Цикл с условием — while (matchCode >= 4*255)
1077       Обновляет op операцией += с 4
1078       Вызывает LZ4_write32(op, 0xFFFFFFFF)
1079       Обновляет matchCode операцией -= с 4*255
1081     Обновляет op операцией += с matchCode / 255
1082     Записывает в *op++ значение (BYTE)(matchCode % 255)
1083   Иначе
1084     Обновляет *token операцией += с (BYTE)(matchCode)
1087   Вызывает assert(!(outputDirective == fillOutput && op + 1 + LASTLITERALS > olimit))
1089   Записывает в anchor значение ip
1092   Если (ip >= mflimitPlusOne)
1092     Выходит из ближайшего цикла или switch — break;
1095   Вызывает LZ4_putPosition(ip-2, cctx->hashTable, tableType, base)
1098   Если (tableType == byPtr)
1100     Записывает в match значение LZ4_getPosition(ip, cctx->hashTable, tableType, base)
1101     Вызывает LZ4_putPosition(ip, cctx->hashTable, tableType, base)
1102     Если ( (match+LZ4_DISTANCE_MAX >= ip) && (LZ4_read32(match) == LZ4_read32(ip)) )
1104       Записывает в token значение op++
1104       Записывает в *token значение 0
1104       Переходит к метке — goto _next_match;
1106   Иначе
1108     Объявляет — U32 const h = LZ4_hashPosition(ip, tableType);
1109     Объявляет — U32 const current = (U32)(ip-base);
1110     Объявляет — U32 matchIndex = LZ4_getIndexOnHash(h, cctx->hashTable, tableType);
1111     Вызывает assert(matchIndex < current)
1112     Если (dictDirective == usingDictCtx)
1113       Если (matchIndex < startIndex)
1115         Записывает в matchIndex значение LZ4_getIndexOnHash(h, dictCtx->hashTable, byU32)
1116         Записывает в match значение dictBase + matchIndex
1117         Записывает в lowLimit значение dictionary
1118         Обновляет matchIndex операцией += с dictDelta
1119       Иначе
1120         Записывает в match значение base + matchIndex
1121         Записывает в lowLimit значение (const BYTE*)source
1123     Иначе
1123       Если (dictDirective==usingExtDict)
1124         Если (matchIndex < startIndex)
1125           Записывает в match значение dictBase + matchIndex
1126           Записывает в lowLimit значение dictionary
1127         Иначе
1128           Записывает в match значение base + matchIndex
1129           Записывает в lowLimit значение (const BYTE*)source
1131       Иначе
1132         Записывает в match значение base + matchIndex
1134     Вызывает LZ4_putIndexOnHash(current, h, cctx->hashTable, tableType)
1135     Вызывает assert(matchIndex < current)
1136     Если ( ((dictIssue==dictSmall) ? (matchIndex >= prefixIdxLimit) : 1) && (((tableType==byU16) && (LZ4_DISTANCE_MAX == LZ4_DISTANCE_ABSOLUTE_MAX)) ? 1 : (matchIndex+LZ4_DISTANCE_MAX >= current)) && (LZ4_read32(match) == LZ4_read32(ip)) )
1139       Записывает в token значение op++
1140       Записывает в *token значение 0
1141       Если (maybe_extMem)
1141         Записывает в offset значение current - matchIndex
1142       Вызывает DEBUGLOG(6, "seq.start:%i, literals=%u, match.start:%i", (int)(anchor-(const BYTE*)source), 0, (int)(ip-(const BYTE*)source))
1144       Переходит к метке — goto _next_match;
1149   Записывает в forwardH значение LZ4_hashPosition(++ip, tableType)
1153 Операция — _last_literals: /* Encode Last Literals */ { size_t lastRun = (size_t)(iend - anchor); if ( (outputDirective) && /* Check output buffer overflow */ (op + lastRun + 1 + ((lastRun+255-RUN_MASK)/255) > olimit)) { if (outputDirective == fillOutput) { /* adapt lastRun to fill 'dst' */ assert(olimit >= op); lastRun = (size_t)(olimit-op) - 1; lastRun -= (lastRun+240)/255; } else { assert(outputDirective == limitedOutput); return 0; /* cannot compress within `dst` budget. Stored indexes in hash table are nonetheless fine */ } } if (lastRun >= RUN_MASK) { size_t accumulator = lastRun - RUN_MASK; *op++ = RUN_MASK << ML_BITS; for(; accumulator >= 255 ; accumulator-=255) *op++ = 255; *op++ = (BYTE) accumulator; } else { *op++ = (BYTE)(lastRun<<ML_BITS); } memcpy(op, anchor, lastRun); ip = anchor + lastRun; op += lastRun; }
1181 Если (outputDirective == fillOutput)
1182   Записывает в *inputConsumed значение (int) (((const char*)ip)-source)
1184 Вызывает DEBUGLOG(5, "LZ4_compress_generic: compressed %i bytes into %i bytes", inputSize, (int)(((char*)op) - dest))
1185 Записывает в result значение (int)(((char*)op) - dest)
1186 Вызывает assert(result > 0)
1187 Возвращает result
```

<a id="sym-1580258"></a>

## LZ4_compress_fast_extState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1191 · function

```
int LZ4_compress_fast_extState(void * state,const char * source,char * dest,int inputSize,int maxOutputSize,int acceleration)
```

AST · строки 1191–1211

```
1193 Объявляет — LZ4_stream_t_internal* const ctx = & LZ4_initStream(state, sizeof(LZ4_stream_t)) -> internal_donotuse;
1194 Вызывает assert(ctx != NULL)
1195 Если (acceleration < 1)
1195   Записывает в acceleration значение ACCELERATION_DEFAULT
1196 Если (maxOutputSize >= LZ4_compressBound(inputSize))
1197   Если (inputSize < LZ4_64Klimit)
1198     Возвращает LZ4_compress_generic(ctx, source, dest, inputSize, NULL, 0, notLimited, byU16, noDict, noDictIssue, acceleration)
1199   Иначе
1200     Объявляет — const tableType_t tableType = ((sizeof(void*)==4) && ((uptrval)source > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1201     Возвращает LZ4_compress_generic(ctx, source, dest, inputSize, NULL, 0, notLimited, tableType, noDict, noDictIssue, acceleration)
1203 Иначе
1204   Если (inputSize < LZ4_64Klimit)
1205     Возвращает LZ4_compress_generic(ctx, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, byU16, noDict, noDictIssue, acceleration)
1206   Иначе
1207     Объявляет — const tableType_t tableType = ((sizeof(void*)==4) && ((uptrval)source > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1208     Возвращает LZ4_compress_generic(ctx, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, noDict, noDictIssue, acceleration)
```

<a id="sym-1580259"></a>

## LZ4_compress_fast_extState_fastReset

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1222 · function

```
int LZ4_compress_fast_extState_fastReset(void * state,const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

AST · строки 1222–1256

```
1224 Объявляет — LZ4_stream_t_internal* ctx = &((LZ4_stream_t*)state)->internal_donotuse;
1225 Если (acceleration < 1)
1225   Записывает в acceleration значение ACCELERATION_DEFAULT
1227 Если (dstCapacity >= LZ4_compressBound(srcSize))
1228   Если (srcSize < LZ4_64Klimit)
1229     Объявляет — const tableType_t tableType = byU16;
1230     Вызывает LZ4_prepareTable(ctx, srcSize, tableType)
1231     Если (ctx->currentOffset)
1232       Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, 0, notLimited, tableType, noDict, dictSmall, acceleration)
1233     Иначе
1234       Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, 0, notLimited, tableType, noDict, noDictIssue, acceleration)
1236   Иначе
1237     Объявляет — const tableType_t tableType = ((sizeof(void*)==4) && ((uptrval)src > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1238     Вызывает LZ4_prepareTable(ctx, srcSize, tableType)
1239     Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, 0, notLimited, tableType, noDict, noDictIssue, acceleration)
1241 Иначе
1242   Если (srcSize < LZ4_64Klimit)
1243     Объявляет — const tableType_t tableType = byU16;
1244     Вызывает LZ4_prepareTable(ctx, srcSize, tableType)
1245     Если (ctx->currentOffset)
1246       Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, dstCapacity, limitedOutput, tableType, noDict, dictSmall, acceleration)
1247     Иначе
1248       Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, dstCapacity, limitedOutput, tableType, noDict, noDictIssue, acceleration)
1250   Иначе
1251     Объявляет — const tableType_t tableType = ((sizeof(void*)==4) && ((uptrval)src > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1252     Вызывает LZ4_prepareTable(ctx, srcSize, tableType)
1253     Возвращает LZ4_compress_generic(ctx, src, dst, srcSize, NULL, dstCapacity, limitedOutput, tableType, noDict, noDictIssue, acceleration)
```

<a id="sym-1580260"></a>

## LZ4_compress_fast

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1259 · function

```
int LZ4_compress_fast(const char * source,char * dest,int inputSize,int maxOutputSize,int acceleration)
```

AST · строки 1259–1275

```
1261 Объявляет — int result;
1262 Ветка препроцессора — #if (LZ4_HEAPMODE)
1263   Объявляет — LZ4_stream_t* ctxPtr = ALLOC(sizeof(LZ4_stream_t));
1264   Если (ctxPtr == NULL)
1264     Возвращает 0
1265   Ветка препроцессора — #else
1266     Объявляет — LZ4_stream_t ctx;
1267     Объявляет — LZ4_stream_t* const ctxPtr = &ctx;
1269 Записывает в result значение LZ4_compress_fast_extState(ctxPtr, source, dest, inputSize, maxOutputSize, acceleration)
1271 Ветка препроцессора — #if (LZ4_HEAPMODE)
1272   Вызывает FREEMEM(ctxPtr)
1274 Возвращает result
```

<a id="sym-1580261"></a>

## LZ4_compress_default

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1278 · function

```
int LZ4_compress_default(const char * src,char * dst,int srcSize,int maxOutputSize)
```

Возвращает результат LZ4_compress_fast с аргументами src, dst, srcSize, maxOutputSize, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1278–1281

```
1280 Возвращает LZ4_compress_fast(src, dst, srcSize, maxOutputSize, 1)
```

<a id="sym-1580262"></a>

## LZ4_compress_fast_force

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1286 · function

```
int LZ4_compress_fast_force(const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

AST · строки 1286–1297

```
1288 Объявляет — LZ4_stream_t ctx;
1289 Вызывает LZ4_initStream(&ctx, sizeof(ctx))
1291 Если (srcSize < LZ4_64Klimit)
1292   Возвращает LZ4_compress_generic(&ctx.internal_donotuse, src, dst, srcSize, NULL, dstCapacity, limitedOutput, byU16, noDict, noDictIssue, acceleration)
1293 Иначе
1294   Объявляет — tableType_t const addrMode = (sizeof(void*) > 4) ? byU32 : byPtr;
1295   Возвращает LZ4_compress_generic(&ctx.internal_donotuse, src, dst, srcSize, NULL, dstCapacity, limitedOutput, addrMode, noDict, noDictIssue, acceleration)
```

<a id="sym-1580263"></a>

## LZ4_compress_destSize_extState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1303 · function

```
int LZ4_compress_destSize_extState(LZ4_stream_t * state,const char * src,char * dst,int * srcSizePtr,int targetDstSize)
```

AST · строки 1303–1317

```
1305 Объявляет — void* const s = LZ4_initStream(state, sizeof (*state));
1306 Вызывает assert(s != NULL)
1306 Операция — (void)s
1308 Если (targetDstSize >= LZ4_compressBound(*srcSizePtr))
1309   Возвращает LZ4_compress_fast_extState(state, src, dst, *srcSizePtr, targetDstSize, 1)
1310 Иначе
1311   Если (*srcSizePtr < LZ4_64Klimit)
1312     Возвращает LZ4_compress_generic(&state->internal_donotuse, src, dst, *srcSizePtr, srcSizePtr, targetDstSize, fillOutput, byU16, noDict, noDictIssue, 1)
1313   Иначе
1314     Объявляет — tableType_t const addrMode = ((sizeof(void*)==4) && ((uptrval)src > LZ4_DISTANCE_MAX)) ? byPtr : byU32;
1315     Возвращает LZ4_compress_generic(&state->internal_donotuse, src, dst, *srcSizePtr, srcSizePtr, targetDstSize, fillOutput, addrMode, noDict, noDictIssue, 1)
```

<a id="sym-1580264"></a>

## LZ4_compress_destSize

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1320 · function

```
int LZ4_compress_destSize(const char * src,char * dst,int * srcSizePtr,int targetDstSize)
```

AST · строки 1320–1336

```
1322 Ветка препроцессора — #if (LZ4_HEAPMODE)
1323   Объявляет — LZ4_stream_t* ctx = (LZ4_stream_t*)ALLOC(sizeof(LZ4_stream_t));
1324   Если (ctx == NULL)
1324     Возвращает 0
1325   Ветка препроцессора — #else
1326     Объявляет — LZ4_stream_t ctxBody;
1327     Объявляет — LZ4_stream_t* ctx = &ctxBody;
1330 Объявляет — int result = LZ4_compress_destSize_extState(ctx, src, dst, srcSizePtr, targetDstSize);
1332 Ветка препроцессора — #if (LZ4_HEAPMODE)
1333   Вызывает FREEMEM(ctx)
1335 Возвращает result
```

<a id="sym-1580265"></a>

## LZ4_createStream

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1344 · function

```
LZ4_stream_t * LZ4_createStream(void)
```

AST · строки 1344–1352

```
1346 Объявляет — LZ4_stream_t* const lz4s = (LZ4_stream_t*)ALLOC(sizeof(LZ4_stream_t));
1347 Вызывает LZ4_STATIC_ASSERT(LZ4_STREAMSIZE >= sizeof(LZ4_stream_t_internal))
1348 Вызывает DEBUGLOG(4, "LZ4_createStream %p", lz4s)
1349 Если (lz4s == NULL)
1349   Возвращает NULL
1350 Вызывает LZ4_initStream(lz4s, sizeof(*lz4s))
1351 Возвращает lz4s
```

<a id="sym-1580266"></a>

## LZ4_stream_t_alignment

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1357 · function

```
size_t LZ4_stream_t_alignment(void)
```

AST · строки 1357–1361

```
1359 Объявляет — struct { char c; LZ4_stream_t t; } t_a;
1360 Возвращает sizeof(t_a) - sizeof(t_a.t)
```

<a id="sym-1580267"></a>

## LZ4_initStream

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1364 · function

```
LZ4_stream_t * LZ4_initStream(void * buffer,size_t size)
```

AST · строки 1364–1376

```
1366 Вызывает DEBUGLOG(5, "LZ4_initStream")
1367 Если (buffer == NULL)
1367   Возвращает NULL
1368 Если (size < sizeof(LZ4_stream_t))
1368   Возвращает NULL
1369 Ветка препроцессора — #ifndef _MSC_VER /* for some reason, Visual fails the aligment test on 32-bit x86 :
1372   Если (((size_t)buffer) & (LZ4_stream_t_alignment() - 1))
1372     Возвращает NULL
1374 Вызывает MEM_INIT(buffer, 0, sizeof(LZ4_stream_t))
1375 Возвращает (LZ4_stream_t*)buffer
```

<a id="sym-1580268"></a>

## LZ4_resetStream

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1380 · function

```
void LZ4_resetStream(LZ4_stream_t * LZ4_stream)
```

AST · строки 1380–1384

```
1382 Вызывает DEBUGLOG(5, "LZ4_resetStream (ctx:%p)", LZ4_stream)
1383 Вызывает MEM_INIT(LZ4_stream, 0, sizeof(LZ4_stream_t))
```

<a id="sym-1580269"></a>

## LZ4_resetStream_fast

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1386 · function

```
void LZ4_resetStream_fast(LZ4_stream_t * ctx)
```

AST · строки 1386–1388

```
1387 Вызывает LZ4_prepareTable(&(ctx->internal_donotuse), 0, byU32)
```

<a id="sym-1580270"></a>

## LZ4_freeStream

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1390 · function

```
int LZ4_freeStream(LZ4_stream_t * LZ4_stream)
```

AST · строки 1390–1396

```
1392 Если (!LZ4_stream)
1392   Возвращает 0
1393 Вызывает DEBUGLOG(5, "LZ4_freeStream %p", LZ4_stream)
1394 Вызывает FREEMEM(LZ4_stream)
1395 Возвращает (0)
```

<a id="sym-1580271"></a>

## LZ4_loadDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1400 · function

```
int LZ4_loadDict(LZ4_stream_t * LZ4_dict,const char * dictionary,int dictSize)
```

AST с фрагментами · строки 1400–1440

```
1402 Объявляет — LZ4_stream_t_internal* dict = &LZ4_dict->internal_donotuse;
1403 Объявляет — const tableType_t tableType = byU32;
1404 Объявляет — const BYTE* p = (const BYTE*)dictionary;
1405 Объявляет — const BYTE* const dictEnd = p + dictSize;
1406 Объявляет — const BYTE* base;
1408 Вызывает DEBUGLOG(4, "LZ4_loadDict (%i bytes from %p into %p)", dictSize, dictionary, LZ4_dict)
1414 Вызывает LZ4_resetStream(LZ4_dict)
1422 Обновляет dict->currentOffset операцией += с 64
1424 Если (dictSize < (int)HASH_UNIT)
1425   Возвращает 0
1428 Если ((dictEnd - p) > 64 KB)
1428   Записывает в p значение dictEnd - 64
1429 Записывает в base значение dictEnd - dict->currentOffset
1430 Записывает в dict->dictionary значение p
1431 Записывает в dict->dictSize значение (U32)(dictEnd - p)
1432 Записывает в dict->tableType значение tableType
1434 Цикл с условием — while (p <= dictEnd-HASH_UNIT)
1435   Вызывает LZ4_putPosition(p, dict->hashTable, tableType, base)
1436   Обновляет p операцией += с 3
1439 Возвращает (int)dict->dictSize
```

<a id="sym-1580272"></a>

## LZ4_attach_dictionary

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1442 · function

```
void LZ4_attach_dictionary(LZ4_stream_t * workingStream,const LZ4_stream_t * dictionaryStream)
```

AST с фрагментами · строки 1442–1473

```
1443 Объявляет — const LZ4_stream_t_internal* dictCtx = dictionaryStream == NULL ? NULL : &(dictionaryStream->internal_donotuse);
1446 Вызывает DEBUGLOG(4, "LZ4_attach_dictionary (%p, %p, size %u)", workingStream, dictionaryStream, dictCtx != NULL ? dictCtx->dictSize : 0)
1454 Вызывает LZ4_resetStream_fast(workingStream)
1456 Если (dictCtx != NULL)
1462   Если (workingStream->internal_donotuse.currentOffset == 0)
1463     Записывает в workingStream->internal_donotuse.currentOffset значение 64
1468   Если (dictCtx->dictSize == 0)
1469     Записывает в dictCtx значение NULL
1472 Записывает в workingStream->internal_donotuse.dictCtx значение dictCtx
```

<a id="sym-1580273"></a>

## LZ4_renormDictT

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1476 · function

```
void LZ4_renormDictT(LZ4_stream_t_internal * LZ4_dict,int nextSize)
```

AST с фрагментами · строки 1476–1493

```
1478 Вызывает assert(nextSize >= 0)
1479 Если (LZ4_dict->currentOffset + (unsigned)nextSize > 0x80000000)
1481   Объявляет — U32 const delta = LZ4_dict->currentOffset - 64 KB;
1482   Объявляет — const BYTE* dictEnd = LZ4_dict->dictionary + LZ4_dict->dictSize;
1483   Объявляет — int i;
1484   Вызывает DEBUGLOG(4, "LZ4_renormDictT")
1485   Цикл — for (i=0; i<LZ4_HASH_SIZE_U32; i++)
1486     Если (LZ4_dict->hashTable[i] < delta)
1486       Записывает в LZ4_dict->hashTable[i] значение 0
1487     Иначе
1487       Обновляет LZ4_dict->hashTable[i] операцией -= с delta
1489   Записывает в LZ4_dict->currentOffset значение 64
1490   Если (LZ4_dict->dictSize > 64 KB)
1490     Записывает в LZ4_dict->dictSize значение 64
1491   Записывает в LZ4_dict->dictionary значение dictEnd - LZ4_dict->dictSize
```

<a id="sym-1580274"></a>

## LZ4_compress_fast_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1496 · function

```
int LZ4_compress_fast_continue(LZ4_stream_t * LZ4_stream,const char * source,char * dest,int inputSize,int maxOutputSize,int acceleration)
```

AST с фрагментами · строки 1496–1568

```
1501 Объявляет — const tableType_t tableType = byU32;
1502 Объявляет — LZ4_stream_t_internal* streamPtr = &LZ4_stream->internal_donotuse;
1503 Объявляет — const BYTE* dictEnd = streamPtr->dictionary + streamPtr->dictSize;
1505 Вызывает DEBUGLOG(5, "LZ4_compress_fast_continue (inputSize=%i)", inputSize)
1507 Если (streamPtr->dirty)
1507   Возвращает 0
1508 Вызывает LZ4_renormDictT(streamPtr, inputSize)
1509 Если (acceleration < 1)
1509   Записывает в acceleration значение ACCELERATION_DEFAULT
1512 Если ( (streamPtr->dictSize-1 < 4-1) /* intentional underflow */ && (dictEnd != (const BYTE*)source) )
1514   Вызывает DEBUGLOG(5, "LZ4_compress_fast_continue: dictSize(%u) at addr:%p is too small", streamPtr->dictSize, streamPtr->dictionary)
1515   Записывает в streamPtr->dictSize значение 0
1516   Записывает в streamPtr->dictionary значение (const BYTE*)source
1517   Записывает в dictEnd значение (const BYTE*)source
1521 Объявляет — const BYTE* sourceEnd = (const BYTE*) source + inputSize;
1522 Если ((sourceEnd > streamPtr->dictionary) && (sourceEnd < dictEnd))
1523   Записывает в streamPtr->dictSize значение (U32)(dictEnd - sourceEnd)
1524   Если (streamPtr->dictSize > 64 KB)
1524     Записывает в streamPtr->dictSize значение 64
1525   Если (streamPtr->dictSize < 4)
1525     Записывает в streamPtr->dictSize значение 0
1526   Записывает в streamPtr->dictionary значение dictEnd - streamPtr->dictSize
1531 Если (dictEnd == (const BYTE*)source)
1532   Если ((streamPtr->dictSize < 64 KB) && (streamPtr->dictSize < streamPtr->currentOffset))
1533     Возвращает LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, withPrefix64k, dictSmall, acceleration)
1534   Иначе
1535     Возвращает LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, withPrefix64k, noDictIssue, acceleration)
1539 Объявляет — int result;
1540 Если (streamPtr->dictCtx)
1547   Если (inputSize > 4 KB)
1552     Вызывает memcpy(streamPtr, streamPtr->dictCtx, sizeof(LZ4_stream_t))
1553     Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, usingExtDict, noDictIssue, acceleration)
1554   Иначе
1555     Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, usingDictCtx, noDictIssue, acceleration)
1557 Иначе
1558   Если ((streamPtr->dictSize < 64 KB) && (streamPtr->dictSize < streamPtr->currentOffset))
1559     Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, usingExtDict, dictSmall, acceleration)
1560   Иначе
1561     Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, inputSize, NULL, maxOutputSize, limitedOutput, tableType, usingExtDict, noDictIssue, acceleration)
1564 Записывает в streamPtr->dictionary значение (const BYTE*)source
1565 Записывает в streamPtr->dictSize значение (U32)inputSize
1566 Возвращает result
```

<a id="sym-1580275"></a>

## LZ4_compress_forceExtDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1572 · function

```
int LZ4_compress_forceExtDict(LZ4_stream_t * LZ4_dict,const char * source,char * dest,int srcSize)
```

AST с фрагментами · строки 1572–1589

```
1574 Объявляет — LZ4_stream_t_internal* streamPtr = &LZ4_dict->internal_donotuse;
1575 Объявляет — int result;
1577 Вызывает LZ4_renormDictT(streamPtr, srcSize)
1579 Если ((streamPtr->dictSize < 64 KB) && (streamPtr->dictSize < streamPtr->currentOffset))
1580   Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, srcSize, NULL, 0, notLimited, byU32, usingExtDict, dictSmall, 1)
1581 Иначе
1582   Записывает в result значение LZ4_compress_generic(streamPtr, source, dest, srcSize, NULL, 0, notLimited, byU32, usingExtDict, noDictIssue, 1)
1585 Записывает в streamPtr->dictionary значение (const BYTE*)source
1586 Записывает в streamPtr->dictSize значение (U32)srcSize
1588 Возвращает result
```

<a id="sym-1580276"></a>

## LZ4_saveDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1599 · function

```
int LZ4_saveDict(LZ4_stream_t * LZ4_dict,char * safeBuffer,int dictSize)
```

AST с фрагментами · строки 1599–1613

```
1601 Объявляет — LZ4_stream_t_internal* const dict = &LZ4_dict->internal_donotuse;
1602 Объявляет — const BYTE* const previousDictEnd = dict->dictionary + dict->dictSize;
1604 Если ((U32)dictSize > 64 KB)
1604   Записывает в dictSize значение 64
1605 Если ((U32)dictSize > dict->dictSize)
1605   Записывает в dictSize значение (int)dict->dictSize
1607 Вызывает memmove(safeBuffer, previousDictEnd - dictSize, dictSize)
1609 Записывает в dict->dictionary значение (const BYTE*)safeBuffer
1610 Записывает в dict->dictSize значение (U32)dictSize
1612 Возвращает dictSize
```

<a id="sym-1580277"></a>

## read_variable_length

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1639 · function

```
LZ4_FORCE_INLINE unsigned read_variable_length(const BYTE ** ip,const BYTE * lencheck,int loop_check,int initial_check,variable_length_error * error)
```

AST · строки 1639–1658

```
1641 Объявляет — unsigned length = 0;
1642 Объявляет — unsigned s;
1643 Если (initial_check && unlikely((*ip) >= lencheck))
1644   Записывает в *error значение initial_error
1645   Возвращает length
1647 Тело цикла — do
1648   Записывает в s значение **ip
1649   Операция — (*ip)++
1650   Обновляет length операцией += с s
1651   Если (loop_check && unlikely((*ip) >= lencheck))
1652     Записывает в *error значение loop_error
1653     Возвращает length
1647 Условие продолжения — (s==255)
1657 Возвращает length
```

<a id="sym-1580278"></a>

## LZ4_decompress_generic

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 1667 · function

```
LZ4_FORCE_INLINE int LZ4_decompress_generic(const char * const src,char * const dst,int srcSize,int outputSize,endCondition_directive endOnInput,earlyEnd_directive partialDecoding,dict_directive dict,const BYTE * const lowPrefix,const BYTE * const dictStart,const size_t dictSize)
```

AST с фрагментами · строки 1667–2093

```
1681 Если (src == NULL)
1681   Возвращает -1
1683 Объявляет — const BYTE* ip = (const BYTE*) src;
1684 Объявляет — const BYTE* const iend = ip + srcSize;
1686 Объявляет — BYTE* op = (BYTE*) dst;
1687 Объявляет — BYTE* const oend = op + outputSize;
1688 Объявляет — BYTE* cpy;
1690 Объявляет — const BYTE* const dictEnd = (dictStart == NULL) ? NULL : dictStart + dictSize;
1692 Объявляет — const int safeDecode = (endOnInput==endOnInputSize);
1693 Объявляет — const int checkOffset = ((safeDecode) && (dictSize < (int)(64 KB)));
1697 Объявляет — const BYTE* const shortiend = iend - (endOnInput ? 14 : 8) /*maxLL*/ - 2 /*offset*/;
1698 Объявляет — const BYTE* const shortoend = oend - (endOnInput ? 14 : 8) /*maxLL*/ - 18 /*maxML*/;
1700 Объявляет — const BYTE* match;
1701 Объявляет — size_t offset;
1702 Объявляет — unsigned token;
1703 Объявляет — size_t length;
1706 Вызывает DEBUGLOG(5, "LZ4_decompress_generic (srcSize:%i, dstSize:%i)", srcSize, outputSize)
1709 Вызывает assert(lowPrefix <= op)
1710 Если ((endOnInput) && (unlikely(outputSize==0)))
1712   Если (partialDecoding)
1712     Возвращает 0
1713   Возвращает ((srcSize==1) && (*ip==0)) ? 0 : -1
1715 Если ((!endOnInput) && (unlikely(outputSize==0)))
1715   Возвращает (*ip==0 ? 1 : -1)
1716 Если ((endOnInput) && unlikely(srcSize==0))
1716   Возвращает -1
1719 Ветка препроцессора — #if LZ4_FAST_DEC_LOOP
1720   Если ((oend - op) < FASTLOOP_SAFE_DISTANCE)
1721     Вызывает DEBUGLOG(6, "skip fast decode loop")
1722     Переходит к метке — goto safe_decode;
1726   Цикл с условием — while (1)
1728     Вызывает assert(oend - op >= FASTLOOP_SAFE_DISTANCE)
1729     Если (endOnInput)
1729       Вызывает assert(ip < iend)
1730     Записывает в token значение *ip++
1731     Записывает в length значение token >> ML_BITS
1733     Вызывает assert(!endOnInput || ip <= iend)
1736     Если (length == RUN_MASK)
1738       Объявляет — variable_length_error error = length_ok;
1740       Обновляет length операцией += с read_variable_length(&ip, iend-RUN_MASK, endOnInput, endOnInput, &error)
1741       Если (error == initial_error)
1741         Переходит к метке — goto _output_error;
1742       Если ((safeDecode) && unlikely((uptrval)(op)+length<(uptrval)(op)))
1742         Переходит к метке — goto _output_error;
1743       Если ((safeDecode) && unlikely((uptrval)(ip)+length<(uptrval)(ip)))
1743         Переходит к метке — goto _output_error;
1746       Записывает в cpy значение op+length
1747       Вызывает LZ4_STATIC_ASSERT(MFLIMIT >= WILDCOPYLENGTH)
1748       Если (endOnInput)
1749         Если ((cpy>oend-32) || (ip+length>iend-32))
1749           Переходит к метке — goto safe_literal_copy;
1750         Вызывает LZ4_wildCopy32(op, ip, cpy)
1751       Иначе
1752         Если (cpy>oend-8)
1752           Переходит к метке — goto safe_literal_copy;
1753         Вызывает LZ4_wildCopy8(op, ip, cpy)
1756       Обновляет ip операцией += с length
1756       Записывает в op значение cpy
1757     Иначе
1758       Записывает в cpy значение op+length
1759       Если (endOnInput)
1760         Вызывает DEBUGLOG(7, "copy %u bytes in a 16-bytes stripe", (unsigned)length)
1762         Если (ip > iend-(16 + 1/*max lit + offset + nextToken*/))
1762           Переходит к метке — goto safe_literal_copy;
1764         Вызывает memcpy(op, ip, 16)
1765       Иначе
1768         Вызывает memcpy(op, ip, 8)
1769         Если (length > 8)
1769           Вызывает memcpy(op+8, ip+8, 8)
1771       Обновляет ip операцией += с length
1771       Записывает в op значение cpy
1775     Записывает в offset значение LZ4_readLE16(ip)
1775     Обновляет ip операцией += с 2
1776     Записывает в match значение op - offset
1777     Вызывает assert(match <= op)
1780     Записывает в length значение token & ML_MASK
1782     Если (length == ML_MASK)
1784       Объявляет — variable_length_error error = length_ok;
1786       Если ((checkOffset) && (unlikely(match + dictSize < lowPrefix)))
1786         Переходит к метке — goto _output_error;
1787       Обновляет length операцией += с read_variable_length(&ip, iend - LASTLITERALS + 1, endOnInput, 0, &error)
1789       Если (error != length_ok)
1789         Переходит к метке — goto _output_error;
1791       Если ((safeDecode) && unlikely((uptrval)(op)+length<(uptrval)op))
1791         Переходит к метке — goto _output_error;
1792       Обновляет length операцией += с MINMATCH
1793       Если (op + length >= oend - FASTLOOP_SAFE_DISTANCE)
1794         Переходит к метке — goto safe_match_copy;
1796     Иначе
1797       Обновляет length операцией += с MINMATCH
1798       Если (op + length >= oend - FASTLOOP_SAFE_DISTANCE)
1799         Переходит к метке — goto safe_match_copy;
1803       Если ((dict == withPrefix64k) || (match >= lowPrefix))
1804         Если (offset >= 8)
1805           Вызывает assert(match >= lowPrefix)
1806           Вызывает assert(match <= op)
1807           Вызывает assert(op + 18 <= oend)
1809           Вызывает memcpy(op, match, 8)
1810           Вызывает memcpy(op+8, match+8, 8)
1811           Вызывает memcpy(op+16, match+16, 2)
1812           Обновляет op операцией += с length
1813           Переходит к следующей итерации — continue;
1816     Если ((checkOffset) && (unlikely(match + dictSize < lowPrefix)))
1816       Переходит к метке — goto _output_error;
1818     Если ((dict==usingExtDict) && (match < lowPrefix))
1819       Если (unlikely(op+length > oend-LASTLITERALS))
1820         Если (partialDecoding)
1821           Записывает в length значение MIN(length, (size_t)(oend-op))
1822         Иначе
1823           Переходит к метке — goto _output_error;
1826       Если (length <= (size_t)(lowPrefix-match))
1828         Вызывает memmove(op, dictEnd - (lowPrefix-match), length)
1829         Обновляет op операцией += с length
1830       Иначе
1832         Объявляет — size_t const copySize = (size_t)(lowPrefix - match);
1833         Объявляет — size_t const restSize = length - copySize;
1834         Вызывает memcpy(op, dictEnd - copySize, copySize)
1835         Обновляет op операцией += с copySize
1836         Если (restSize > (size_t)(op - lowPrefix))
1837           Объявляет — BYTE* const endOfMatch = op + restSize;
1838           Объявляет — const BYTE* copyFrom = lowPrefix;
1839           Цикл с условием — while (op < endOfMatch)
1839             Записывает в *op++ значение *copyFrom++
1840         Иначе
1841           Вызывает memcpy(op, lowPrefix, restSize)
1842           Обновляет op операцией += с restSize
1844       Переходит к следующей итерации — continue;
1848     Записывает в cpy значение op + length
1850     Вызывает assert((op <= oend) && (oend-op >= 32))
1851     Если (unlikely(offset<16))
1852       Вызывает LZ4_memcpy_using_offset(op, match, cpy, offset)
1853     Иначе
1854       Вызывает LZ4_wildCopy32(op, match, cpy)
1857     Записывает в op значение cpy
1859   Операция — safe_decode:
1863 Цикл с условием — while (1)
1864   Записывает в token значение *ip++
1865   Записывает в length значение token >> ML_BITS
1867   Вызывает assert(!endOnInput || ip <= iend)
1878   Если ( (endOnInput ? length != RUN_MASK : length <= 8) /* strictly "less than" on input, to re-enter the loop with at least one byte */ && likely((endOnInput ? ip < shortiend : 1) & (op <= shortoend)) )
1882     Вызывает memcpy(op, ip, endOnInput ? 16 : 8)
1883     Обновляет op операцией += с length
1883     Обновляет ip операцией += с length
1887     Записывает в length значение token & ML_MASK
1888     Записывает в offset значение LZ4_readLE16(ip)
1888     Обновляет ip операцией += с 2
1889     Записывает в match значение op - offset
1890     Вызывает assert(match <= op)
1893     Если ( (length != ML_MASK) && (offset >= 8) && (dict==withPrefix64k || match >= lowPrefix) )
1897       Вызывает memcpy(op + 0, match + 0, 8)
1898       Вызывает memcpy(op + 8, match + 8, 8)
1899       Вызывает memcpy(op +16, match +16, 2)
1900       Обновляет op операцией += с length + MINMATCH
1902       Переходит к следующей итерации — continue;
1907     Переходит к метке — goto _copy_match;
1911   Если (length == RUN_MASK)
1913     Объявляет — variable_length_error error = length_ok;
1915     Обновляет length операцией += с read_variable_length(&ip, iend-RUN_MASK, endOnInput, endOnInput, &error)
1916     Если (error == initial_error)
1916       Переходит к метке — goto _output_error;
1917     Если ((safeDecode) && unlikely((uptrval)(op)+length<(uptrval)(op)))
1917       Переходит к метке — goto _output_error;
1918     Если ((safeDecode) && unlikely((uptrval)(ip)+length<(uptrval)(ip)))
1918       Переходит к метке — goto _output_error;
1922   Записывает в cpy значение op+length
1923   Фрагмент с неоднозначным синтаксисом — #if LZ4_FAST_DEC_LOOP safe_literal_copy: #endif LZ4_STATIC_ASSERT(MFLIMIT >= WILDCOPYLENGTH); if ( ((endOnInput) && ((cpy>oend-MFLIMIT) || (ip+length>iend-(2+1+LASTLITERALS))) ) || ((!endOnInput) && (cpy>oend-WILDCOPYLENGTH)) ) { /* We've either hit the input parsing restriction or the output parsing restriction.
                 * If we've hit the input parsing condition then this must be the last sequence. * If we've hit the output parsing condition then we are either using partialDecoding
                 * or we've hit the output parsing condition. */ if (partialDecoding) { /* Since we are partial decoding we may be in this block because of the output parsing * restriction, which is not valid since the output buffer is allowed to be undersized. */ assert(endOnInput); /* If we're in this block because of the input parsing condition, then we must be on the
                     * last sequence (or invalid), so we must check that we exactly consume the input.
                     */
                    if ((ip+length>iend-(2+1+LASTLITERALS)) && (ip+length != iend)) { goto _output_error; }
                    assert(ip+length <= iend);
                    /* We are finishing in the middle of a literals segment.
                     * Break after the copy.
                     */
                    if (cpy > oend) {
                        cpy = oend;
                        assert(op<=oend);
                        length = (size_t)(oend-op);
                    }
                    assert(ip+length <= iend);
                } else {
                    /* We must be on the last sequence because of the parsing limitations so check
                     * that we exactly regenerate the original size (must be exact when !endOnInput).
                     */
                    if ((!endOnInput) && (cpy != oend)) { goto _output_error; }
                     /* We must be on the last sequence (or invalid) because of the parsing limitations
                      * so check that we exactly consume the input and don't overrun the output buffer. */ if ((endOnInput) && ((ip+length != iend) || (cpy > oend))) { goto _output_error; } } memmove(op, ip, length); /* supports overlapping memory regions, which only matters for in-place decompression scenarios */ ip += length; op += length; /* Necessarily EOF when !partialDecoding. When partialDecoding * it is EOF if we've either filled the output buffer or hit
                 * the input parsing restriction.
                 */
                if (!partialDecoding || (cpy == oend) || (ip == iend)) {
                    break;
                }
            } else {
                LZ4_wildCopy8(op, ip, cpy);   /* may overwrite up to WILDCOPYLENGTH beyond cpy */
                ip += length; op = cpy;
            }

            /* get offset */
            offset = LZ4_readLE16(ip); ip+=2;
            match = op - offset;

            /* get matchlength */
            length = token & ML_MASK;

    _copy_match:
            if (length == ML_MASK) {
// BEGIN EPIC MOD : The 'ok' identifier collides with symbols in the MacOS SDK
              variable_length_error error = length_ok;
// END EPIC MOD
              length += read_variable_length(&ip, iend - LASTLITERALS + 1, endOnInput, 0, &error);
// BEGIN EPIC MOD : The 'ok' identifier collides with symbols in the MacOS SDK
              if (error != length_ok) goto _output_error;
// END EPIC MOD
                if ((safeDecode) && unlikely((uptrval)(op)+length<(uptrval)op)) goto _output_error;   /* overflow detection */
            }
            length += MINMATCH;

#if LZ4_FAST_DEC_LOOP
        safe_match_copy:
#endif
            if ((checkOffset) && (unlikely(match + dictSize < lowPrefix))) goto _output_error;   /* Error : offset outside buffers */
            /* match starting within external dictionary */
            if ((dict==usingExtDict) && (match < lowPrefix)) {
                if (unlikely(op+length > oend-LASTLITERALS)) {
                    if (partialDecoding) length = MIN(length, (size_t)(oend-op));
                    else goto _output_error;   /* doesn't respect parsing restriction */ } if (length <= (size_t)(lowPrefix-match)) { /* match fits entirely within external dictionary : just copy */ memmove(op, dictEnd - (lowPrefix-match), length); op += length; } else { /* match stretches into both external dictionary and current block */ size_t const copySize = (size_t)(lowPrefix - match); size_t const restSize = length - copySize; memcpy(op, dictEnd - copySize, copySize); op += copySize; if (restSize > (size_t)(op - lowPrefix)) { /* overlap copy */ BYTE* const endOfMatch = op + restSize; const BYTE* copyFrom = lowPrefix; while (op < endOfMatch) *op++ = *copyFrom++; } else { memcpy(op, lowPrefix, restSize); op += restSize; } } continue; } assert(match >= lowPrefix); /* copy match within block */ cpy = op + length; /* partialDecoding : may end anywhere within the block */ assert(op<=oend); if (partialDecoding && (cpy > oend-MATCH_SAFEGUARD_DISTANCE)) { size_t const mlen = MIN(length, (size_t)(oend-op)); const BYTE* const matchEnd = match + mlen; BYTE* const copyEnd = op + mlen; if (matchEnd > op) { /* overlap copy */ while (op < copyEnd) { *op++ = *match++; } } else { memcpy(op, match, mlen); } op = copyEnd; if (op == oend) { break; } continue; } if (unlikely(offset<8)) { LZ4_write32(op, 0); /* silence msan warning when offset==0 */ op[0] = match[0]; op[1] = match[1]; op[2] = match[2]; op[3] = match[3]; match += inc32table[offset]; memcpy(op+4, match, 4); match -= dec64table[offset]; } else { memcpy(op, match, 8); match += 8; } op += 8; if (unlikely(cpy > oend-MATCH_SAFEGUARD_DISTANCE)) { BYTE* const oCopyLimit = oend - (WILDCOPYLENGTH-1); if (cpy > oend-LASTLITERALS) { goto _output_error; } /* Error : last LASTLITERALS bytes must be literals (uncompressed) */ if (op < oCopyLimit) { LZ4_wildCopy8(op, match, oCopyLimit); match += oCopyLimit - op; op = oCopyLimit; } while (op < cpy) { *op++ = *match++; } } else { memcpy(op, match, 8); if (length > 16) { LZ4_wildCopy8(op+8, match+8, cpy); } } op = cpy; /* wildcopy correction */ } /* end of decoding */ if (endOnInput) { return (int) (((char*)op)-dst); /* Nb of output bytes decoded */ } else { return (int) (((const char*)ip)-src); /* Nb of input bytes read */ } /* Overflow error detected */ _output_error: return (int) (-(((const char*)ip)-src))-1;
```

<a id="sym-1580279"></a>

## LZ4_decompress_safe

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2099 · function

```
LZ4_FORCE_O2_GCC_PPC64LE int LZ4_decompress_safe(const char * source,char * dest,int compressedSize,int maxDecompressedSize)
```

AST · строки 2099–2104

```
2101 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxDecompressedSize, endOnInputSize, decode_full_block, noDict, (BYTE*)dest, NULL, 0)
```

<a id="sym-1580280"></a>

## LZ4_decompress_safe_partial

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2107 · function

```
LZ4_FORCE_O2_GCC_PPC64LE int LZ4_decompress_safe_partial(const char * src,char * dst,int compressedSize,int targetOutputSize,int dstCapacity)
```

AST · строки 2107–2113

```
2109 Записывает в dstCapacity значение MIN(targetOutputSize, dstCapacity)
2110 Возвращает LZ4_decompress_generic(src, dst, compressedSize, dstCapacity, endOnInputSize, partial_decode, noDict, (BYTE*)dst, NULL, 0)
```

<a id="sym-1580281"></a>

## LZ4_decompress_fast

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2116 · function

```
LZ4_FORCE_O2_GCC_PPC64LE int LZ4_decompress_fast(const char * source,char * dest,int originalSize)
```

AST с фрагментами · строки 2116–2121

```
2118 Возвращает LZ4_decompress_generic(source, dest, 0, originalSize, endOnOutputSize, decode_full_block, withPrefix64k, (BYTE*)dest - 64 KB, NULL, 0)
```

<a id="sym-1580282"></a>

## LZ4_decompress_safe_withPrefix64k

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2126 · function

```
LZ4_FORCE_O2_GCC_PPC64LE int LZ4_decompress_safe_withPrefix64k(const char * source,char * dest,int compressedSize,int maxOutputSize)
```

AST с фрагментами · строки 2126–2131

```
2128 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxOutputSize, endOnInputSize, decode_full_block, withPrefix64k, (BYTE*)dest - 64 KB, NULL, 0)
```

<a id="sym-1580283"></a>

## LZ4_decompress_fast_withPrefix64k

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2134 · function

```
int LZ4_decompress_fast_withPrefix64k(const char * source,char * dest,int originalSize)
```

Возвращает результат LZ4_decompress_fast с аргументами source, dest, originalSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2134–2139

```
2138 Возвращает LZ4_decompress_fast(source, dest, originalSize)
```

<a id="sym-1580284"></a>

## LZ4_decompress_safe_withSmallPrefix

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2142 · function

```
LZ4_FORCE_O2_GCC_PPC64LE int LZ4_decompress_safe_withSmallPrefix(const char * source,char * dest,int compressedSize,int maxOutputSize,size_t prefixSize)
```

AST · строки 2142–2148

```
2145 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxOutputSize, endOnInputSize, decode_full_block, noDict, (BYTE*)dest-prefixSize, NULL, 0)
```

<a id="sym-1580285"></a>

## LZ4_decompress_safe_forceExtDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2151 · function

```
LZ4_FORCE_O2_GCC_PPC64LE int LZ4_decompress_safe_forceExtDict(const char * source,char * dest,int compressedSize,int maxOutputSize,const void * dictStart,size_t dictSize)
```

AST · строки 2151–2158

```
2155 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxOutputSize, endOnInputSize, decode_full_block, usingExtDict, (BYTE*)dest, (const BYTE*)dictStart, dictSize)
```

<a id="sym-1580286"></a>

## LZ4_decompress_fast_extDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2161 · function

```
LZ4_FORCE_O2_GCC_PPC64LE int LZ4_decompress_fast_extDict(const char * source,char * dest,int originalSize,const void * dictStart,size_t dictSize)
```

AST · строки 2161–2167

```
2164 Возвращает LZ4_decompress_generic(source, dest, 0, originalSize, endOnOutputSize, decode_full_block, usingExtDict, (BYTE*)dest, (const BYTE*)dictStart, dictSize)
```

<a id="sym-1580287"></a>

## LZ4_decompress_safe_doubleDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2174 · function

```
LZ4_FORCE_INLINE int LZ4_decompress_safe_doubleDict(const char * source,char * dest,int compressedSize,int maxOutputSize,size_t prefixSize,const void * dictStart,size_t dictSize)
```

AST · строки 2174–2180

```
2177 Возвращает LZ4_decompress_generic(source, dest, compressedSize, maxOutputSize, endOnInputSize, decode_full_block, usingExtDict, (BYTE*)dest-prefixSize, (const BYTE*)dictStart, dictSize)
```

<a id="sym-1580288"></a>

## LZ4_decompress_fast_doubleDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2183 · function

```
LZ4_FORCE_INLINE int LZ4_decompress_fast_doubleDict(const char * source,char * dest,int originalSize,size_t prefixSize,const void * dictStart,size_t dictSize)
```

AST · строки 2183–2189

```
2186 Возвращает LZ4_decompress_generic(source, dest, 0, originalSize, endOnOutputSize, decode_full_block, usingExtDict, (BYTE*)dest-prefixSize, (const BYTE*)dictStart, dictSize)
```

<a id="sym-1580289"></a>

## LZ4_createStreamDecode

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2193 · function

```
LZ4_streamDecode_t * LZ4_createStreamDecode(void)
```

AST · строки 2193–2198

```
2195 Объявляет — LZ4_streamDecode_t* lz4s = (LZ4_streamDecode_t*) ALLOC_AND_ZERO(sizeof(LZ4_streamDecode_t));
2196 Вызывает LZ4_STATIC_ASSERT(LZ4_STREAMDECODESIZE >= sizeof(LZ4_streamDecode_t_internal))
2197 Возвращает lz4s
```

<a id="sym-1580290"></a>

## LZ4_freeStreamDecode

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2200 · function

```
int LZ4_freeStreamDecode(LZ4_streamDecode_t * LZ4_stream)
```

AST · строки 2200–2205

```
2202 Если (LZ4_stream == NULL)
2202   Возвращает 0
2203 Вызывает FREEMEM(LZ4_stream)
2204 Возвращает 0
```

<a id="sym-1580291"></a>

## LZ4_setStreamDecode

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2213 · function

```
int LZ4_setStreamDecode(LZ4_streamDecode_t * LZ4_streamDecode,const char * dictionary,int dictSize)
```

AST · строки 2213–2221

```
2215 Объявляет — LZ4_streamDecode_t_internal* lz4sd = &LZ4_streamDecode->internal_donotuse;
2216 Записывает в lz4sd->prefixSize значение (size_t) dictSize
2217 Записывает в lz4sd->prefixEnd значение (const BYTE*) dictionary + dictSize
2218 Записывает в lz4sd->externalDict значение NULL
2219 Записывает в lz4sd->extDictSize значение 0
2220 Возвращает 1
```

<a id="sym-1580292"></a>

## LZ4_decoderRingBufferSize

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2234 · function

```
int LZ4_decoderRingBufferSize(int maxBlockSize)
```

AST · строки 2234–2240

```
2236 Если (maxBlockSize < 0)
2236   Возвращает 0
2237 Если (maxBlockSize > LZ4_MAX_INPUT_SIZE)
2237   Возвращает 0
2238 Если (maxBlockSize < 16)
2238   Записывает в maxBlockSize значение 16
2239 Возвращает LZ4_DECODER_RING_BUFFER_SIZE(maxBlockSize)
```

<a id="sym-1580293"></a>

## LZ4_decompress_safe_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2250 · function

```
LZ4_FORCE_O2_GCC_PPC64LE int LZ4_decompress_safe_continue(LZ4_streamDecode_t * LZ4_streamDecode,const char * source,char * dest,int compressedSize,int maxOutputSize)
```

AST с фрагментами · строки 2250–2287

```
2252 Объявляет — LZ4_streamDecode_t_internal* lz4sd = &LZ4_streamDecode->internal_donotuse;
2253 Объявляет — int result;
2255 Если (lz4sd->prefixSize == 0)
2257   Вызывает assert(lz4sd->extDictSize == 0)
2258   Записывает в result значение LZ4_decompress_safe(source, dest, compressedSize, maxOutputSize)
2259   Если (result <= 0)
2259     Возвращает result
2260   Записывает в lz4sd->prefixSize значение (size_t)result
2261   Записывает в lz4sd->prefixEnd значение (BYTE*)dest + result
2262 Иначе
2262   Если (lz4sd->prefixEnd == (BYTE*)dest)
2264     Если (lz4sd->prefixSize >= 64 KB - 1)
2265       Записывает в result значение LZ4_decompress_safe_withPrefix64k(source, dest, compressedSize, maxOutputSize)
2266     Иначе
2266       Если (lz4sd->extDictSize == 0)
2267         Записывает в result значение LZ4_decompress_safe_withSmallPrefix(source, dest, compressedSize, maxOutputSize, lz4sd->prefixSize)
2269       Иначе
2270         Записывает в result значение LZ4_decompress_safe_doubleDict(source, dest, compressedSize, maxOutputSize, lz4sd->prefixSize, lz4sd->externalDict, lz4sd->extDictSize)
2272     Если (result <= 0)
2272       Возвращает result
2273     Обновляет lz4sd->prefixSize операцией += с (size_t)result
2274     Обновляет lz4sd->prefixEnd операцией += с result
2275   Иначе
2277     Записывает в lz4sd->extDictSize значение lz4sd->prefixSize
2278     Записывает в lz4sd->externalDict значение lz4sd->prefixEnd - lz4sd->extDictSize
2279     Записывает в result значение LZ4_decompress_safe_forceExtDict(source, dest, compressedSize, maxOutputSize, lz4sd->externalDict, lz4sd->extDictSize)
2281     Если (result <= 0)
2281       Возвращает result
2282     Записывает в lz4sd->prefixSize значение (size_t)result
2283     Записывает в lz4sd->prefixEnd значение (BYTE*)dest + result
2286 Возвращает result
```

<a id="sym-1580294"></a>

## LZ4_decompress_fast_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2290 · function

```
LZ4_FORCE_O2_GCC_PPC64LE int LZ4_decompress_fast_continue(LZ4_streamDecode_t * LZ4_streamDecode,const char * source,char * dest,int originalSize)
```

AST с фрагментами · строки 2290–2322

```
2292 Объявляет — LZ4_streamDecode_t_internal* lz4sd = &LZ4_streamDecode->internal_donotuse;
2293 Объявляет — int result;
2294 Вызывает assert(originalSize >= 0)
2296 Если (lz4sd->prefixSize == 0)
2297   Вызывает assert(lz4sd->extDictSize == 0)
2298   Записывает в result значение LZ4_decompress_fast(source, dest, originalSize)
2299   Если (result <= 0)
2299     Возвращает result
2300   Записывает в lz4sd->prefixSize значение (size_t)originalSize
2301   Записывает в lz4sd->prefixEnd значение (BYTE*)dest + originalSize
2302 Иначе
2302   Если (lz4sd->prefixEnd == (BYTE*)dest)
2303     Если (lz4sd->prefixSize >= 64 KB - 1 || lz4sd->extDictSize == 0)
2304       Записывает в result значение LZ4_decompress_fast(source, dest, originalSize)
2305     Иначе
2306       Записывает в result значение LZ4_decompress_fast_doubleDict(source, dest, originalSize, lz4sd->prefixSize, lz4sd->externalDict, lz4sd->extDictSize)
2308     Если (result <= 0)
2308       Возвращает result
2309     Обновляет lz4sd->prefixSize операцией += с (size_t)originalSize
2310     Обновляет lz4sd->prefixEnd операцией += с originalSize
2311   Иначе
2312     Записывает в lz4sd->extDictSize значение lz4sd->prefixSize
2313     Записывает в lz4sd->externalDict значение lz4sd->prefixEnd - lz4sd->extDictSize
2314     Записывает в result значение LZ4_decompress_fast_extDict(source, dest, originalSize, lz4sd->externalDict, lz4sd->extDictSize)
2316     Если (result <= 0)
2316       Возвращает result
2317     Записывает в lz4sd->prefixSize значение (size_t)originalSize
2318     Записывает в lz4sd->prefixEnd значение (BYTE*)dest + originalSize
2321 Возвращает result
```

<a id="sym-1580295"></a>

## LZ4_decompress_safe_usingDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2332 · function

```
int LZ4_decompress_safe_usingDict(const char * source,char * dest,int compressedSize,int maxOutputSize,const char * dictStart,int dictSize)
```

AST с фрагментами · строки 2332–2345

```
2334 Если (dictSize==0)
2335   Возвращает LZ4_decompress_safe(source, dest, compressedSize, maxOutputSize)
2336 Если (dictStart+dictSize == dest)
2337   Если (dictSize >= 64 KB - 1)
2338     Возвращает LZ4_decompress_safe_withPrefix64k(source, dest, compressedSize, maxOutputSize)
2340   Вызывает assert(dictSize >= 0)
2341   Возвращает LZ4_decompress_safe_withSmallPrefix(source, dest, compressedSize, maxOutputSize, (size_t)dictSize)
2343 Вызывает assert(dictSize >= 0)
2344 Возвращает LZ4_decompress_safe_forceExtDict(source, dest, compressedSize, maxOutputSize, dictStart, (size_t)dictSize)
```

<a id="sym-1580296"></a>

## LZ4_decompress_fast_usingDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2347 · function

```
int LZ4_decompress_fast_usingDict(const char * source,char * dest,int originalSize,const char * dictStart,int dictSize)
```

AST · строки 2347–2353

```
2349 Если (dictSize==0 || dictStart+dictSize == dest)
2350   Возвращает LZ4_decompress_fast(source, dest, originalSize)
2351 Вызывает assert(dictSize >= 0)
2352 Возвращает LZ4_decompress_fast_extDict(source, dest, originalSize, dictStart, (size_t)dictSize)
```

<a id="sym-1580297"></a>

## LZ4_compress_limitedOutput

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2360 · function

```
int LZ4_compress_limitedOutput(const char * source,char * dest,int inputSize,int maxOutputSize)
```

Возвращает результат LZ4_compress_default с аргументами source, dest, inputSize, maxOutputSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2360–2363

```
2362 Возвращает LZ4_compress_default(source, dest, inputSize, maxOutputSize)
```

<a id="sym-1580298"></a>

## LZ4_compress

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2364 · function

```
int LZ4_compress(const char * src,char * dest,int srcSize)
```

AST · строки 2364–2367

```
2366 Возвращает LZ4_compress_default(src, dest, srcSize, LZ4_compressBound(srcSize))
```

<a id="sym-1580299"></a>

## LZ4_compress_limitedOutput_withState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2368 · function

```
int LZ4_compress_limitedOutput_withState(void * state,const char * src,char * dst,int srcSize,int dstSize)
```

Возвращает результат LZ4_compress_fast_extState с аргументами state, src, dst, srcSize, dstSize, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2368–2371

```
2370 Возвращает LZ4_compress_fast_extState(state, src, dst, srcSize, dstSize, 1)
```

<a id="sym-1580300"></a>

## LZ4_compress_withState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2372 · function

```
int LZ4_compress_withState(void * state,const char * src,char * dst,int srcSize)
```

AST · строки 2372–2375

```
2374 Возвращает LZ4_compress_fast_extState(state, src, dst, srcSize, LZ4_compressBound(srcSize), 1)
```

<a id="sym-1580301"></a>

## LZ4_compress_limitedOutput_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2376 · function

```
int LZ4_compress_limitedOutput_continue(LZ4_stream_t * LZ4_stream,const char * src,char * dst,int srcSize,int dstCapacity)
```

Возвращает результат LZ4_compress_fast_continue с аргументами LZ4_stream, src, dst, srcSize, dstCapacity, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2376–2379

```
2378 Возвращает LZ4_compress_fast_continue(LZ4_stream, src, dst, srcSize, dstCapacity, 1)
```

<a id="sym-1580302"></a>

## LZ4_compress_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2380 · function

```
int LZ4_compress_continue(LZ4_stream_t * LZ4_stream,const char * source,char * dest,int inputSize)
```

AST · строки 2380–2383

```
2382 Возвращает LZ4_compress_fast_continue(LZ4_stream, source, dest, inputSize, LZ4_compressBound(inputSize), 1)
```

<a id="sym-1580303"></a>

## LZ4_uncompress

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2391 · function

```
int LZ4_uncompress(const char * source,char * dest,int outputSize)
```

Возвращает результат LZ4_decompress_fast с аргументами source, dest, outputSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2391–2394

```
2393 Возвращает LZ4_decompress_fast(source, dest, outputSize)
```

<a id="sym-1580304"></a>

## LZ4_uncompress_unknownOutputSize

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2395 · function

```
int LZ4_uncompress_unknownOutputSize(const char * source,char * dest,int isize,int maxOutputSize)
```

Возвращает результат LZ4_decompress_safe с аргументами source, dest, isize, maxOutputSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2395–2398

```
2397 Возвращает LZ4_decompress_safe(source, dest, isize, maxOutputSize)
```

<a id="sym-1580305"></a>

## LZ4_sizeofStreamState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2402 · function

```
int LZ4_sizeofStreamState()
```

AST · строки 2402–2402

```
2402 Возвращает LZ4_STREAMSIZE
```

<a id="sym-1580306"></a>

## LZ4_resetStreamState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2404 · function

```
int LZ4_resetStreamState(void * state,char * inputBuffer)
```

AST · строки 2404–2409

```
2406 Операция — (void)inputBuffer
2407 Вызывает LZ4_resetStream((LZ4_stream_t*)state)
2408 Возвращает 0
```

<a id="sym-1580307"></a>

## LZ4_create

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2411 · function

```
void * LZ4_create(char * inputBuffer)
```

AST · строки 2411–2415

```
2413 Операция — (void)inputBuffer
2414 Возвращает LZ4_createStream()
```

<a id="sym-1580308"></a>

## LZ4_slideInputBuffer

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.c.inl, строка 2417 · function

```
char * LZ4_slideInputBuffer(void * state)
```

AST · строки 2417–2421

```
2420 Возвращает (char *)(uptrval)((LZ4_stream_t*)state)->internal_donotuse.dictionary
```

<a id="sym-1580309"></a>

## LZ4_versionNumber

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 127 · prototype

```
LZ4_BEGIN_NAMESPACE LZ4LIB_API int LZ4_versionNumber(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580310"></a>

## LZ4_versionString

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 128 · prototype

```
LZ4LIB_API const char * LZ4_versionString(void)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580244)

<a id="sym-1580311"></a>

## LZ4_compress_default

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 163 · prototype

```
LZ4LIB_API int LZ4_compress_default(const char * src,char * dst,int srcSize,int dstCapacity)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580261)

Комментарий исходника

```
! LZ4_compress_default() :
 Compresses 'srcSize' bytes from buffer 'src'
 into already allocated 'dst' buffer of size 'dstCapacity'.
 Compression is guaranteed to succeed if 'dstCapacity' >= LZ4_compressBound(srcSize).
 It also runs faster, so it's a recommended setting.
 If the function cannot compress 'src' into a more limited 'dst' budget,
 compression stops *immediately*, and the function result is zero.
 In which case, 'dst' content is undefined (invalid).
     srcSize : max supported value is LZ4_MAX_INPUT_SIZE.
     dstCapacity : size of buffer 'dst' (which must be already allocated)
    @return  : the number of bytes written into buffer 'dst' (necessarily <= dstCapacity)
               or 0 if compression fails
Note : This function is protected against buffer overflow scenarios (never writes outside 'dst' buffer, nor read outside 'source' buffer).
```

<a id="sym-1580312"></a>

## LZ4_decompress_safe

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 179 · prototype

```
LZ4LIB_API int LZ4_decompress_safe(const char * src,char * dst,int compressedSize,int dstCapacity)
```

Комментарий исходника

```
! LZ4_decompress_safe() :
 compressedSize : is the exact complete size of the compressed block.
 dstCapacity : is the size of destination buffer (which must be already allocated), presumed an upper bound of decompressed size.
@return : the number of bytes decompressed into destination buffer (necessarily <= dstCapacity)
          If destination buffer is not large enough, decoding will stop and output an error code (negative value).
          If the source stream is detected malformed, the function will stop decoding and return a negative result.
Note 1 : This function is protected against malicious data packets :
         it will never writes outside 'dst' buffer, nor read outside 'source' buffer,
         even if the compressed block is maliciously modified to order the decoder to do these actions.
         In such case, the decoder stops immediately, and considers the compressed block malformed.
Note 2 : compressedSize and dstCapacity must be provided to the function, the compressed block does not contain them.
         The implementation is free to send / store / derive this information in whichever way is most beneficial.
         If there is a need for a different format which bundles together both compressed data and its metadata, consider looking at lz4frame.h instead.
```

<a id="sym-1580313"></a>

## LZ4_compressBound

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 197 · prototype

```
LZ4LIB_API int LZ4_compressBound(int inputSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580245)

Комментарий исходника

```
! LZ4_compressBound() :
Provides the maximum size that LZ4 compression may output in a "worst case" scenario (input data not compressible)
This function is primarily useful for memory allocation purposes (destination buffer size).
Macro LZ4_COMPRESSBOUND() is also provided for compilation-time evaluation (stack memory allocation for example).
Note that LZ4_compress_default() compresses faster when dstCapacity is >= LZ4_compressBound(srcSize)
inputSize  : max supported value is LZ4_MAX_INPUT_SIZE
return : maximum output size in a "worst case" scenario
or 0, if input size is incorrect (too large or negative)
```

<a id="sym-1580314"></a>

## LZ4_compress_fast

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 206 · prototype

```
LZ4LIB_API int LZ4_compress_fast(const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580260)

Комментарий исходника

```
! LZ4_compress_fast() :
Same as LZ4_compress_default(), but allows selection of "acceleration" factor.
The larger the acceleration value, the faster the algorithm, but also the lesser the compression.
It's a trade-off. It can be fine tuned, with each successive value providing roughly +~3% to speed.
An acceleration value of "1" is the same as regular LZ4_compress_default()
Values <= 0 will be replaced by ACCELERATION_DEFAULT (currently == 1, see lz4.c).
```

<a id="sym-1580315"></a>

## LZ4_sizeofState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 215 · prototype

```
LZ4LIB_API int LZ4_sizeofState(void)
```

Комментарий исходника

```
! LZ4_compress_fast_extState() :
 Same as LZ4_compress_fast(), using an externally allocated memory space for its state.
 Use LZ4_sizeofState() to know how much memory must be allocated,
 and allocate it on 8-bytes boundaries (using `malloc()` typically).
 Then, provide this buffer as `void* state` to compression function.
```

<a id="sym-1580316"></a>

## LZ4_compress_fast_extState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 216 · prototype

```
LZ4LIB_API int LZ4_compress_fast_extState(void * state,const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580258)

<a id="sym-1580317"></a>

## LZ4_compress_destSize

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 231 · prototype

```
LZ4LIB_API int LZ4_compress_destSize(const char * src,char * dst,int * srcSizePtr,int targetDstSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580264)

Комментарий исходника

```
! LZ4_compress_destSize() :
 Reverse the logic : compresses as much data as possible from 'src' buffer
 into already allocated buffer 'dst', of size >= 'targetDestSize'.
 This function either compresses the entire 'src' content into 'dst' if it's large enough,
 or fill 'dst' buffer completely with as much data as possible from 'src'.
 note: acceleration parameter is fixed to "default".

*srcSizePtr : will be modified to indicate how many bytes where read from 'src' to fill 'dst'.
              New value is necessarily <= input value.
@return : Nb bytes written into 'dst' (necessarily <= targetDestSize)
          or 0 if compression fails.
```

<a id="sym-1580318"></a>

## LZ4_decompress_safe_partial

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 258 · prototype

```
LZ4LIB_API int LZ4_decompress_safe_partial(const char * src,char * dst,int srcSize,int targetOutputSize,int dstCapacity)
```

Комментарий исходника

```
! LZ4_decompress_safe_partial() :
 Decompress an LZ4 compressed block, of size 'srcSize' at position 'src',
 into destination buffer 'dst' of size 'dstCapacity'.
 Up to 'targetOutputSize' bytes will be decoded.
 The function stops decoding on reaching this objective,
 which can boost performance when only the beginning of a block is required.

@return : the number of bytes decoded in `dst` (necessarily <= dstCapacity)
          If source stream is detected malformed, function returns a negative result.

 Note : @return can be < targetOutputSize, if compressed block contains less data.

 Note 2 : this function features 2 parameters, targetOutputSize and dstCapacity,
          and expects targetOutputSize <= dstCapacity.
          It effectively stops decoding on reaching targetOutputSize,
          so dstCapacity is kind of redundant.
          This is because in a previous version of this function,
          decoding operation would not "break" a sequence in the middle.
          As a consequence, there was no guarantee that decoding would stop at exactly targetOutputSize,
          it could write more bytes, though only up to dstCapacity.
          Some "margin" used to be required for this operation to work properly.
          This is no longer necessary.
          The function nonetheless keeps its signature, in an effort to not break API.
```

<a id="sym-1580319"></a>

## LZ4_createStream

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 266 · prototype

```
LZ4LIB_API LZ4_stream_t * LZ4_createStream(void)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580265)

<a id="sym-1580320"></a>

## LZ4_freeStream

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 267 · prototype

```
LZ4LIB_API int LZ4_freeStream(LZ4_stream_t * streamPtr)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580270)

<a id="sym-1580321"></a>

## LZ4_resetStream_fast

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 291 · prototype

```
LZ4LIB_API void LZ4_resetStream_fast(LZ4_stream_t * streamPtr)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580269)

Комментарий исходника

```
! LZ4_resetStream_fast() : v1.9.0+
 Use this to prepare an LZ4_stream_t for a new chain of dependent blocks
 (e.g., LZ4_compress_fast_continue()).

 An LZ4_stream_t must be initialized once before usage.
 This is automatically done when created by LZ4_createStream().
 However, should the LZ4_stream_t be simply declared on stack (for example),
 it's necessary to initialize it first, using LZ4_initStream().

 After init, start any new stream with LZ4_resetStream_fast().
 A same LZ4_stream_t can be re-used multiple times consecutively
 and compress multiple streams,
 provided that it starts each new stream with LZ4_resetStream_fast().

 LZ4_resetStream_fast() is much faster than LZ4_initStream(),
 but is not compatible with memory regions containing garbage data.

 Note: it's only useful to call LZ4_resetStream_fast()
       in the context of streaming compression.
       The *extState* functions perform their own resets.
       Invoking LZ4_resetStream_fast() before is redundant, and even counterproductive.
```

<a id="sym-1580322"></a>

## LZ4_loadDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 304 · prototype

```
LZ4LIB_API int LZ4_loadDict(LZ4_stream_t * streamPtr,const char * dictionary,int dictSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580271)

Комментарий исходника

```
! LZ4_loadDict() :
 Use this function to reference a static dictionary into LZ4_stream_t.
 The dictionary must remain available during compression.
 LZ4_loadDict() triggers a reset, so any previous data will be forgotten.
 The same dictionary will have to be loaded on decompression side for successful decoding.
 Dictionary are useful for better compression of small data (KB range).
 While LZ4 accept any input as dictionary,
 results are generally better when using Zstandard's Dictionary Builder.
 Loading a size of 0 is allowed, and is the same as reset.
@return : loaded dictionary size, in bytes (necessarily <= 64 KB)
```

<a id="sym-1580323"></a>

## LZ4_compress_fast_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 329 · prototype

```
LZ4LIB_API int LZ4_compress_fast_continue(LZ4_stream_t * streamPtr,const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580274)

Комментарий исходника

```
! LZ4_compress_fast_continue() :
 Compress 'src' content using data from previously compressed blocks, for better compression ratio.
'dst' buffer must be already allocated.
 If dstCapacity >= LZ4_compressBound(srcSize), compression is guaranteed to succeed, and runs faster.

@return : size of compressed block
          or 0 if there is an error (typically, cannot fit into 'dst').

 Note 1 : Each invocation to LZ4_compress_fast_continue() generates a new block.
          Each block has precise boundaries.
          Each block must be decompressed separately, calling LZ4_decompress_*() with relevant metadata.
          It's not possible to append blocks together and expect a single invocation of LZ4_decompress_*() to decompress them together.

 Note 2 : The previous 64KB of source data is __assumed__ to remain present, unmodified, at same address in memory !

 Note 3 : When input is structured as a double-buffer, each buffer can have any size, including < 64 KB.
          Make sure that buffers are separated, by at least one byte.
          This construction ensures that each block only depends on previous block.

 Note 4 : If input buffer is a ring-buffer, it can have any size, including < 64 KB.

 Note 5 : After an error, the stream status is undefined (invalid), it can only be reset or freed.
```

<a id="sym-1580324"></a>

## LZ4_saveDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 338 · prototype

```
LZ4LIB_API int LZ4_saveDict(LZ4_stream_t * streamPtr,char * safeBuffer,int maxDictSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580276)

Комментарий исходника

```
! LZ4_saveDict() :
 If last 64KB data cannot be guaranteed to remain available at its current memory location,
 save it into a safer place (char* safeBuffer).
 This is schematically equivalent to a memcpy() followed by LZ4_loadDict(),
 but is much faster, because LZ4_saveDict() doesn't need to rebuild tables.
@return : saved dictionary size in bytes (necessarily <= maxDictSize), or 0 if error.
```

<a id="sym-1580325"></a>

## LZ4_createStreamDecode

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 351 · prototype

```
LZ4LIB_API LZ4_streamDecode_t * LZ4_createStreamDecode(void)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580289)

Комментарий исходника

```
! LZ4_createStreamDecode() and LZ4_freeStreamDecode() :
 creation / destruction of streaming decompression tracking context.
 A tracking context can be re-used multiple times.
```

<a id="sym-1580326"></a>

## LZ4_freeStreamDecode

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 352 · prototype

```
LZ4LIB_API int LZ4_freeStreamDecode(LZ4_streamDecode_t * LZ4_stream)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580290)

<a id="sym-1580327"></a>

## LZ4_setStreamDecode

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 361 · prototype

```
LZ4LIB_API int LZ4_setStreamDecode(LZ4_streamDecode_t * LZ4_streamDecode,const char * dictionary,int dictSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580291)

Комментарий исходника

```
! LZ4_setStreamDecode() :
 An LZ4_streamDecode_t context can be allocated once and re-used multiple times.
 Use this function to start decompression of a new stream of blocks.
 A dictionary can optionally be set. Use NULL or size 0 for a reset order.
 Dictionary is presumed stable : it must remain accessible and unmodified during next decompression.
@return : 1 if OK, 0 if error
```

<a id="sym-1580328"></a>

## LZ4_decoderRingBufferSize

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 374 · prototype

```
LZ4LIB_API int LZ4_decoderRingBufferSize(int maxBlockSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580292)

Комментарий исходника

```
! LZ4_decoderRingBufferSize() : v1.8.2+
 Note : in a ring buffer scenario (optional),
 blocks are presumed decompressed next to each other
 up to the moment there is not enough remaining space for next block (remainingSize < maxBlockSize),
 at which stage it resumes from beginning of ring buffer.
 When setting such a ring buffer for streaming decompression,
 provides the minimum size of this ring buffer
 to be compatible with any source respecting maxBlockSize condition.
@return : minimum ring buffer size,
          or 0 if there is an error (invalid maxBlockSize).
```

<a id="sym-1580329"></a>

## LZ4_decompress_safe_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 402 · prototype

```
LZ4LIB_API int LZ4_decompress_safe_continue(LZ4_streamDecode_t * LZ4_streamDecode,const char * src,char * dst,int srcSize,int dstCapacity)
```

Комментарий исходника

```
! LZ4_decompress_*_continue() :
 These decoding functions allow decompression of consecutive blocks in "streaming" mode.
 A block is an unsplittable entity, it must be presented entirely to a decompression function.
 Decompression functions only accepts one block at a time.
 The last 64KB of previously decoded data *must* remain available and unmodified at the memory position where they were decoded.
 If less than 64KB of data has been decoded, all the data must be present.

 Special : if decompression side sets a ring buffer, it must respect one of the following conditions :
 - Decompression buffer size is _at least_ LZ4_decoderRingBufferSize(maxBlockSize).
   maxBlockSize is the maximum size of any single block. It can have any value > 16 bytes.
   In which case, encoding and decoding buffers do not need to be synchronized.
   Actually, data can be produced by any source compliant with LZ4 format specification, and respecting maxBlockSize.
 - Synchronized mode :
   Decompression buffer size is _exactly_ the same as compression buffer size,
   and follows exactly same update rule (block boundaries at same positions),
   and decoding function is provided with exact decompressed size of each block (exception for last block of the stream),
   _then_ decoding & encoding ring buffer can have any size, including small ones ( < 64 KB).
 - Decompression buffer is larger than encoding buffer, by a minimum of maxBlockSize more bytes.
   In which case, encoding and decoding buffers do not need to be synchronized,
   and encoding ring buffer can have any size, including small ones ( < 64 KB).

 Whenever these conditions are not possible,
 save the last 64KB of decoded data into a safe buffer where it can't be modified during decompression,
 then indicate where this data is saved using LZ4_setStreamDecode(), before decompressing next block.
```

<a id="sym-1580330"></a>

## LZ4_decompress_safe_usingDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 413 · prototype

```
LZ4LIB_API int LZ4_decompress_safe_usingDict(const char * src,char * dst,int srcSize,int dstCapcity,const char * dictStart,int dictSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580295)

Комментарий исходника

```
! LZ4_decompress_*_usingDict() :
 These decoding functions work the same as
 a combination of LZ4_setStreamDecode() followed by LZ4_decompress_*_continue()
 They are stand-alone, and don't need an LZ4_streamDecode_t structure.
 Dictionary is presumed stable : it must remain accessible and unmodified during decompression.
 Performance tip : Decompression speed can be substantially increased
                   when dst == dictStart + dictSize.
```

<a id="sym-1580331"></a>

## LZ4_compress_fast_extState_fastReset

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 468 · prototype

```
LZ4_END_NAMESPACE LZ4_BEGIN_NAMESPACE LZ4LIB_STATIC_API int LZ4_compress_fast_extState_fastReset(void * state,const char * src,char * dst,int srcSize,int dstCapacity,int acceleration)
```

Комментарий исходника

```
! LZ4_compress_fast_extState_fastReset() :
 A variant of LZ4_compress_fast_extState().

 Using this variant avoids an expensive initialization step.
 It is only safe to call if the state buffer is known to be correctly initialized already
 (see above comment on LZ4_resetStream_fast() for a definition of "correctly initialized").
 From a high level, the difference is that
 this function initializes the provided state with a call to something like LZ4_resetStream_fast()
 while LZ4_compress_fast_extState() starts with a call to LZ4_resetStream().
```

<a id="sym-1580332"></a>

## LZ4_attach_dictionary

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 496 · prototype

```
LZ4LIB_STATIC_API void LZ4_attach_dictionary(LZ4_stream_t * workingStream,const LZ4_stream_t * dictionaryStream)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580272)

Комментарий исходника

```
! LZ4_attach_dictionary() :
 This is an experimental API that allows
 efficient use of a static dictionary many times.

 Rather than re-loading the dictionary buffer into a working context before
 each compression, or copying a pre-loaded dictionary's LZ4_stream_t into a
 working LZ4_stream_t, this function introduces a no-copy setup mechanism,
 in which the working stream references the dictionary stream in-place.

 Several assumptions are made about the state of the dictionary stream.
 Currently, only streams which have been prepared by LZ4_loadDict() should
 be expected to work.

 Alternatively, the provided dictionaryStream may be NULL,
 in which case any existing dictionary stream is unset.

 If a dictionary is provided, it replaces any pre-existing stream history.
 The dictionary contents are the only history that can be referenced and
 logically immediately precede the data compressed in the first subsequent
 compression call.

 The dictionary will only remain attached to the working stream through the
 first compression call, at the end of which it is cleared. The dictionary
 stream (and source buffer) must remain in-place / accessible / unchanged
 through the completion of the first compression call on the stream.
```

<a id="sym-1580333"></a>

## LZ4_initStream

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 656 · prototype

```
LZ4LIB_API LZ4_stream_t * LZ4_initStream(void * buffer,size_t size)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580267)

Комментарий исходника

```
! LZ4_initStream() : v1.9.0+
 An LZ4_stream_t structure must be initialized at least once.
 This is automatically done when invoking LZ4_createStream(),
 but it's not when the structure is simply declared on stack (for example).

 Use LZ4_initStream() to properly initialize a newly declared LZ4_stream_t.
 It can also initialize any arbitrary buffer of sufficient size,
 and will @return a pointer of proper type upon initialization.

 Note : initialization fails if size and alignment conditions are not respected.
        In which case, the function will @return NULL.
 Note2: An LZ4_stream_t structure guarantees correct alignment and size.
 Note3: Before v1.9.0, use LZ4_resetStream() instead
```

<a id="sym-1580334"></a>

## LZ4_compress

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 709 · prototype

```
LZ4_compress(const char * src,char * dest,int srcSize)
```

Комментарий исходника

```
Obsolete compression functions
```

<a id="sym-1580335"></a>

## LZ4_compress_limitedOutput

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 710 · prototype

```
LZ4_compress_limitedOutput(const char * src,char * dest,int srcSize,int maxOutputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580336"></a>

## LZ4_compress_withState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 711 · prototype

```
LZ4_compress_withState(void * state,const char * source,char * dest,int inputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580337"></a>

## LZ4_compress_limitedOutput_withState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 712 · prototype

```
LZ4_compress_limitedOutput_withState(void * state,const char * source,char * dest,int inputSize,int maxOutputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580338"></a>

## LZ4_compress_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 713 · prototype

```
LZ4_compress_continue(LZ4_stream_t * LZ4_streamPtr,const char * source,char * dest,int inputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580339"></a>

## LZ4_compress_limitedOutput_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 714 · prototype

```
LZ4_compress_limitedOutput_continue(LZ4_stream_t * LZ4_streamPtr,const char * source,char * dest,int inputSize,int maxOutputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580340"></a>

## LZ4_uncompress

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 717 · prototype

```
LZ4_uncompress(const char * source,char * dest,int outputSize)
```

Комментарий исходника

```
Obsolete decompression functions
```

<a id="sym-1580341"></a>

## LZ4_uncompress_unknownOutputSize

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 718 · prototype

```
LZ4_uncompress_unknownOutputSize(const char * source,char * dest,int isize,int maxOutputSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580342"></a>

## LZ4_create

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 729 · prototype

```
LZ4_create(char * inputBuffer)
```

Комментарий исходника

```
Obsolete streaming functions; degraded functionality; do not use!

In order to perform streaming compression, these functions depended on data
that is no longer tracked in the state. They have been preserved as well as
possible: using them will still produce a correct output. However, they don't
actually retain any history between compression calls. The compression ratio
achieved will therefore be no better than compressing each chunk
independently.
```

<a id="sym-1580343"></a>

## LZ4_sizeofStreamState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 730 · prototype

```
LZ4_sizeofStreamState(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580344"></a>

## LZ4_resetStreamState

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 731 · prototype

```
LZ4_resetStreamState(void * state,char * inputBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580345"></a>

## LZ4_slideInputBuffer

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 732 · prototype

```
LZ4_slideInputBuffer(void * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580346"></a>

## LZ4_decompress_safe_withPrefix64k

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 735 · prototype

```
LZ4_decompress_safe_withPrefix64k(const char * src,char * dst,int compressedSize,int maxDstSize)
```

Комментарий исходника

```
Obsolete streaming decoding functions
```

<a id="sym-1580347"></a>

## LZ4_decompress_fast_withPrefix64k

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 736 · prototype

```
LZ4_decompress_fast_withPrefix64k(const char * src,char * dst,int originalSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580348"></a>

## LZ4_decompress_fast

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 767 · prototype

```
LZ4_decompress_fast(const char * src,char * dst,int originalSize)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2138](symbols-1581.md#sym-1580283) · [строка 2350](symbols-1581.md#sym-1580296) · [строка 2393](symbols-1581.md#sym-1580303)

<a id="sym-1580349"></a>

## LZ4_decompress_fast_continue

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 769 · prototype

```
LZ4_decompress_fast_continue(LZ4_streamDecode_t * LZ4_streamDecode,const char * src,char * dst,int originalSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580350"></a>

## LZ4_decompress_fast_usingDict

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 771 · prototype

```
LZ4_decompress_fast_usingDict(const char * src,char * dst,int originalSize,const char * dictStart,int dictSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580351"></a>

## LZ4_resetStream

Source/Runtime/TraceLog/Private/Trace/LZ4/lz4.h, строка 779 · prototype

```
LZ4LIB_API void LZ4_resetStream(LZ4_stream_t * streamPtr)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580268)

Комментарий исходника

```
! LZ4_resetStream() :
 An LZ4_stream_t structure must be initialized at least once.
 This is done with LZ4_initStream(), or LZ4_resetStream().
 Consider switching to LZ4_initStream(),
 invoking LZ4_resetStream() will trigger deprecation warnings in the future.
```

<a id="sym-1580352"></a>

## UE::Trace::Private::FLock::FLock

Source/Runtime/TraceLog/Private/Trace/Lock.h, строка 17 · function

```
UE::Trace::Private::FLock::FLock(volatile uint8 * InLock)
```

AST · строки 17–32

```
18 Инициализирует — : Lock(InLock)
20 Записывает в CyclesPerSecond значение TimeGetFrequency()
21 Записывает в StartSeconds значение GetTime()
23 Цикл с условием — while (!AtomicCompareExchangeAcquire(Lock, uint8(1u), uint8(0u)))
25   Вызывает ThreadSleep(0)
27   Если (TimedOut())
29     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1580353"></a>

## UE::Trace::Private::FLock::~FLock

Source/Runtime/TraceLog/Private/Trace/Lock.h, строка 34 · function

```
UE::Trace::Private::FLock::~FLock()
```

AST · строки 34–37

```
36 Вызывает AtomicExchangeRelease(Lock, uint8(0u))
```

<a id="sym-1580354"></a>

## UE::Trace::Private::FLock::GetTime

Source/Runtime/TraceLog/Private/Trace/Lock.h, строка 39 · function

```
double UE::Trace::Private::FLock::GetTime()
```

AST · строки 39–42

```
41 Возвращает static_cast<double>(TimeGetTimestamp()) / static_cast<double>(CyclesPerSecond)
```

<a id="sym-1580355"></a>

## UE::Trace::Private::FLock::TimedOut

Source/Runtime/TraceLog/Private/Trace/Lock.h, строка 44 · function

```
bool UE::Trace::Private::FLock::TimedOut()
```

AST · строки 44–48

```
46 Объявляет — const double WaitTime = GetTime() - StartSeconds;
47 Возвращает WaitTime > MaxWaitSeconds
```

<a id="sym-1580356"></a>

## UE::Trace::Private::Message_SetCallback

Source/Runtime/TraceLog/Private/Trace/Message.cpp, строка 17 · function

```
void UE::Trace::Private::Message_SetCallback(OnMessageFunc * Callback)
```

Выполняет присваивание GMessageFunc из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в GMessageFunc значение Callback
```

<a id="sym-1580357"></a>

## UE::Trace::Private::Message_Send

Source/Runtime/TraceLog/Private/Trace/Message.cpp, строка 23 · function

```
void UE::Trace::Private::Message_Send(EMessageType Type,const char * TypeStr,const char * Description)
```

AST · строки 23–32

```
25 Если (!GMessageFunc)
27   Завершает вызов без значения
30 Объявляет — FMessageEvent Message { Type, TypeStr, Description };
31 Вызывает GMessageFunc(Message)
```

<a id="sym-1580358"></a>

## UE::Trace::Private::GetErrorMessage

Source/Runtime/TraceLog/Private/Trace/Message.h, строка 15 · prototype

```
bool UE::Trace::Private::GetErrorMessage(char * OutBuffer,uint32 BufferSize,int32 ErrorCode)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1581.md#sym-1580104) · [вариант 2](symbols-1581.md#sym-1580128) · [вариант 3](symbols-1581.md#sym-1580152) · [вариант 4](symbols-1581.md#sym-1580179)

<a id="sym-1580359"></a>

## UE::Trace::Private::Message_SetCallback

Source/Runtime/TraceLog/Private/Trace/Message.h, строка 59 · prototype

```
void UE::Trace::Private::Message_SetCallback(UE::Trace::OnMessageFunc * Callback)
```

Комментарий исходника

```
Initialize messages. Saves the provided callback if specified.
```

<a id="sym-1580360"></a>

## UE::Trace::Private::Message_Send

Source/Runtime/TraceLog/Private/Trace/Message.h, строка 65 · prototype

```
void UE::Trace::Private::Message_Send(EMessageType Type,const char * TypeStr,const char * Description=nullptr)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580357)

Комментарий исходника

```
Sends a message to the registered callback. Description string is not
expected to outlive the function call.
```

<a id="sym-1580361"></a>

## UE::Trace::Private::ThreadCreate

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 15 · prototype

```
UPTRINT UE::Trace::Private::ThreadCreate(const ANSICHAR * Name,void (* Entry)())
```

[Разбор связанной реализации](symbols-1581.md#sym-1580105)

<a id="sym-1580362"></a>

## UE::Trace::Private::ThreadSleep

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 16 · prototype

```
void UE::Trace::Private::ThreadSleep(uint32 Milliseconds)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580107)

<a id="sym-1580363"></a>

## UE::Trace::Private::ThreadJoin

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 17 · prototype

```
void UE::Trace::Private::ThreadJoin(UPTRINT Handle)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580108)

<a id="sym-1580364"></a>

## UE::Trace::Private::ThreadDestroy

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 18 · prototype

```
void UE::Trace::Private::ThreadDestroy(UPTRINT Handle)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580109)

<a id="sym-1580365"></a>

## UE::Trace::Private::TimeGetFrequency

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 21 · prototype

```
uint64 UE::Trace::Private::TimeGetFrequency()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580110)

<a id="sym-1580366"></a>

## UE::Trace::Private::TimeGetTimestamp

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 26 · prototype

```
uint64 UE::Trace::Private::TimeGetTimestamp()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580111)

Комментарий исходника

```
Gets the absolute timestamp of the system.
@return Absolute timestamp
```

<a id="sym-1580367"></a>

## UE::Trace::Private::TimeGetRelativeTimestamp

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 32 · prototype

```
uint64 UE::Trace::Private::TimeGetRelativeTimestamp()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580688)

Комментарий исходника

```
Gets the timestamp (relative to base). If called
before Trace initialization value will be zero.
@return Timestamp relative base time stamp
```

<a id="sym-1580368"></a>

## UE::Trace::Private::TcpSocketConnect

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 35 · prototype

```
UPTRINT UE::Trace::Private::TcpSocketConnect(const ANSICHAR * Host,uint16 Port)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580115)

<a id="sym-1580369"></a>

## UE::Trace::Private::TcpSocketListen

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 36 · prototype

```
UPTRINT UE::Trace::Private::TcpSocketListen(uint16 Port)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580119)

<a id="sym-1580370"></a>

## UE::Trace::Private::TcpSocketAccept

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 37 · prototype

```
int32 UE::Trace::Private::TcpSocketAccept(UPTRINT Socket,UPTRINT & Out,bool bAsNonBlocking=false)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580120)

<a id="sym-1580371"></a>

## UE::Trace::Private::TcpSocketHasData

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 38 · prototype

```
bool UE::Trace::Private::TcpSocketHasData(UPTRINT Socket)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580121)

<a id="sym-1580372"></a>

## UE::Trace::Private::TcpSocketNative

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 39 · prototype

```
int UE::Trace::Private::TcpSocketNative(UPTRINT Socket)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580112)

<a id="sym-1580373"></a>

## UE::Trace::Private::TcpSocketPeerName

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 40 · prototype

```
bool UE::Trace::Private::TcpSocketPeerName(UPTRINT Socket,char * Name,uint32 NameSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580122)

<a id="sym-1580374"></a>

## UE::Trace::Private::TcpSocketSetNonBlocking

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 41 · prototype

```
bool UE::Trace::Private::TcpSocketSetNonBlocking(UPTRINT Socket,bool bNonBlocking)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580114)

<a id="sym-1580375"></a>

## UE::Trace::Private::IoRead

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 44 · prototype

```
int32 UE::Trace::Private::IoRead(UPTRINT Handle,void * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580124)

<a id="sym-1580376"></a>

## UE::Trace::Private::IoWrite

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 45 · prototype

```
bool UE::Trace::Private::IoWrite(UPTRINT Handle,const void * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580123)

<a id="sym-1580377"></a>

## UE::Trace::Private::IoClose

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 46 · prototype

```
void UE::Trace::Private::IoClose(UPTRINT Handle)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580125)

<a id="sym-1580378"></a>

## UE::Trace::Private::FileOpen

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 49 · prototype

```
UPTRINT UE::Trace::Private::FileOpen(const ANSICHAR * Path)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580126)

<a id="sym-1580379"></a>

## UE::Trace::Private::GetLastErrorCode

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 52 · prototype

```
int32 UE::Trace::Private::GetLastErrorCode()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580127)

<a id="sym-1580380"></a>

## UE::Trace::Private::GetErrorMessage

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 53 · prototype

```
bool UE::Trace::Private::GetErrorMessage(char * OutBuffer,uint32 BufferSize,int32 ErrorCode)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580128)

<a id="sym-1580381"></a>

## UE::Trace::Private::FProfilerScope::FProfilerScope

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 81 · function

```
UE::Trace::Private::FProfilerScope::FProfilerScope(const ANSICHAR * Label)
```

AST · строки 81–81

```
81 Если (OnScopeBegin)
81   Вызывает OnScopeBegin(Label)
```

<a id="sym-1580382"></a>

## UE::Trace::Private::FProfilerScope::~FProfilerScope

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 82 · function

```
UE::Trace::Private::FProfilerScope::~FProfilerScope()
```

AST · строки 82–82

```
82 Если (OnScopeEnd)
82   Вызывает OnScopeEnd()
```

<a id="sym-1580383"></a>

## UE::Trace::Private::FProfilerScope::FProfilerScope

Source/Runtime/TraceLog/Private/Trace/Platform.h, строка 84 · function

```
UE::Trace::Private::FProfilerScope::FProfilerScope(const ANSICHAR * Label)
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1580384"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 15 · prototype

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580691)

<a id="sym-1580385"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 16 · prototype

```
void UE::Trace::Private::Writer_MemoryFree(void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580692)

<a id="sym-1580386"></a>

## UE::Trace::Private::GeneratePrivateKey

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 19 · function

```
bool UE::Trace::Private::GeneratePrivateKey(EVP_PKEY * PrivateKey)
```

AST · строки 19–79

```
21 Если (!PrivateKey)
23   Возвращает false
26 Операция — struct FScopedBigNum { FScopedBigNum() { BigNumPtr = BN_new(); } ~FScopedBigNum() { if (BigNumPtr) { BN_free(BigNumPtr); } } BIGNUM* BigNumPtr = nullptr; }
44 Объявляет — RSA* Rsa = RSA_new();
45 Если (!Rsa)
47   Возвращает false
50 Объявляет — FScopedBigNum ScopedBigNum;
52 Если (!ScopedBigNum.BigNumPtr)
54   Вызывает RSA_free(Rsa)
55   Возвращает false
58 Если (!BN_set_word(ScopedBigNum.BigNumPtr, RSA_F4))
60   Вызывает RSA_free(Rsa)
61   Возвращает false
64 Объявляет — constexpr int32 Bits = 2048;
66 Если (!RSA_generate_key_ex(Rsa, Bits, ScopedBigNum.BigNumPtr, nullptr))
68   Вызывает RSA_free(Rsa)
69   Возвращает false
72 Если (!EVP_PKEY_assign_RSA(PrivateKey, Rsa))
74   Вызывает RSA_free(Rsa)
75   Возвращает false
78 Возвращает true
```

<a id="sym-1580387"></a>

## UE::Trace::Private::GeneratePrivateKey::FScopedBigNum::FScopedBigNum

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 28 · function

```
UE::Trace::Private::GeneratePrivateKey::FScopedBigNum::FScopedBigNum()
```

AST · строки 28–31

```
30 Записывает в BigNumPtr значение BN_new()
```

<a id="sym-1580388"></a>

## UE::Trace::Private::GeneratePrivateKey::FScopedBigNum::~FScopedBigNum

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 33 · function

```
UE::Trace::Private::GeneratePrivateKey::FScopedBigNum::~FScopedBigNum()
```

AST · строки 33–39

```
35 Если (BigNumPtr)
37   Вызывает BN_free(BigNumPtr)
```

<a id="sym-1580389"></a>

## UE::Trace::Private::AddSubjectNameEntryToCertificate

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 82 · function

```
void UE::Trace::Private::AddSubjectNameEntryToCertificate(X509_NAME * SubjectName,const char * FiledType,const char * Value)
```

AST · строки 82–99

```
84 Если (SubjectName)
86   Объявляет — constexpr int32 Len = -1;
87   Объявляет — constexpr int32 Loc = -1;
88   Объявляет — constexpr int32 Set = 0;
89   Вызывает X509_NAME_add_entry_by_txt( SubjectName, reinterpret_cast<const char*>(FiledType), MBSTRING_UTF8, reinterpret_cast<const unsigned char*>(Value), Len, Loc, Set )
```

<a id="sym-1580390"></a>

## UE::Trace::Private::GenerateCertificate

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 102 · function

```
bool UE::Trace::Private::GenerateCertificate(EVP_PKEY * PrivateKey,X509 * x509,const FCertificateOptions & InCertOptions)
```

AST · строки 102–173

```
104 Если (!PrivateKey)
106   Возвращает false
109 Если (!x509)
111   Возвращает false
114 Объявляет — uint32 SerialNumber;
115 Если (RAND_bytes(reinterpret_cast<unsigned char*>(&SerialNumber), sizeof(SerialNumber)) != 1)
117   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to generate serial number.", __func__)
118   Возвращает false
121 Записывает в SerialNumber значение SerialNumber ? SerialNumber : 1
123 Если (!ASN1_INTEGER_set(X509_get_serialNumber(x509), SerialNumber))
125   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to generate assign number.", __func__)
126   Возвращает false
132 Объявляет — constexpr long CertificateVersion3 = 2;
133 Если (!X509_set_version(x509, CertificateVersion3))
135   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to set the certificate version.", __func__)
136   Возвращает false
140 Вызывает X509_gmtime_adj(X509_get_notBefore(x509), 0)
141 Вызывает X509_gmtime_adj(X509_get_notAfter(x509), InCertOptions.DurationInSeconds)
144 Если (!X509_set_pubkey(x509, PrivateKey))
146   Возвращает false
149 Объявляет — X509_NAME* SubjectName = X509_get_subject_name(x509);
150 Если (!SubjectName)
152   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to get subject name.", __func__)
153   Возвращает false
156 Вызывает AddSubjectNameEntryToCertificate(SubjectName, "C", InCertOptions.Country)
157 Вызывает AddSubjectNameEntryToCertificate(SubjectName, "O", InCertOptions.Organization)
158 Вызывает AddSubjectNameEntryToCertificate(SubjectName, "CN", InCertOptions.CommonName)
160 Если (!X509_set_issuer_name(x509, SubjectName))
162   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to set issuer name.", __func__)
163   Возвращает false
166 Если (!X509_sign(x509, PrivateKey, EVP_sha256()))
168   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to sign generated certificate.", __func__)
169   Возвращает false
172 Возвращает true
```

<a id="sym-1580391"></a>

## UE::Trace::Private::X509ToDER

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 176 · function

```
bool UE::Trace::Private::X509ToDER(X509 * x509,uint8 ** OutEncoded,int32 & OutEncodedSize)
```

AST · строки 176–204

```
178 Если (!x509 || !OutEncoded)
180   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to encode x509 certificate. No ptr provided", __func__)
181   Возвращает false
184 Объявляет — const int32 ExpectedLength = i2d_X509(x509, nullptr);
185 Если (ExpectedLength < 0)
187   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to encode x509 certificate. Invalid estimated length", __func__)
188   Возвращает false
191 Объявляет — uint8* EncodedCertAlloc = (uint8*) Writer_MemoryAllocate(ExpectedLength, sizeof(void*));
192 Объявляет — uint8* EncodedCert = EncodedCertAlloc;
193 Объявляет — int32 FinalLength = i2d_X509(x509, &EncodedCert);
194 Если (FinalLength != ExpectedLength)
196   Вызывает Writer_MemoryFree(EncodedCertAlloc, ExpectedLength)
197   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to encode x509 certificate. Encode function returned an unexpected length | Expected [%d] | Result [%d]", __func__, ExpectedLength, FinalLength)
198   Возвращает false
201 Записывает в *OutEncoded значение EncodedCertAlloc
202 Записывает в OutEncodedSize значение FinalLength
203 Возвращает true
```

<a id="sym-1580392"></a>

## UE::Trace::Private::DERToX509

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 207 · function

```
bool UE::Trace::Private::DERToX509(const uint8 * EncodedCert,size_t EncodedSize,X509 ** OutCert)
```

AST · строки 207–225

```
209 Если (!EncodedCert || !EncodedSize || !OutCert)
211   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to decode x509 certificate. Invalid argument", __func__)
212   Возвращает false
215 Объявляет — X509* DecodedCert = d2i_X509(nullptr, &EncodedCert, EncodedSize);
217 Если (!DecodedCert)
219   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to decode encode x509 certificate.", __func__)
220   Возвращает false
223 Записывает в *OutCert значение DecodedCert
224 Возвращает true
```

<a id="sym-1580393"></a>

## UE::Trace::Private::CreateSelfSignedCert

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.cpp, строка 228 · function

```
bool UE::Trace::Private::CreateSelfSignedCert(const FCertificateOptions & InCertOptions,X509 ** OutCert,EVP_PKEY ** OutPrivateKey)
```

AST · строки 228–255

```
230 Если (!OutCert || !OutPrivateKey)
232   Возвращает false
234 Объявляет — EVP_PKEY* PrivateKey = EVP_PKEY_new();
235 Если (!GeneratePrivateKey(PrivateKey))
237   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to generate private key.", __func__)
238   Вызывает EVP_PKEY_free(PrivateKey)
239   Возвращает false
242 Объявляет — X509* x509 = X509_new();
243 Если (!GenerateCertificate(PrivateKey, x509, InCertOptions))
245   Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "[%s] Failed to generate certificate.", __func__)
247   Вызывает EVP_PKEY_free(PrivateKey)
248   Вызывает X509_free(x509)
249   Возвращает false
252 Записывает в *OutCert значение x509
253 Записывает в *OutPrivateKey значение PrivateKey
254 Возвращает true
```

<a id="sym-1580394"></a>

## UE::Trace::Private::GeneratePrivateKey

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.h, строка 24 · prototype

```
bool UE::Trace::Private::GeneratePrivateKey(EVP_PKEY * PrivateKey)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580386)

Комментарий исходника

```
Generate a 2048-bit RSA key.

@param PrivateKey The private key struct
```

<a id="sym-1580395"></a>

## UE::Trace::Private::GenerateCertificate

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.h, строка 45 · prototype

```
bool UE::Trace::Private::GenerateCertificate(EVP_PKEY * PrivateKey,X509 * x509,const FCertificateOptions & InCertOptions)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580390)

Комментарий исходника

```
Generate self-signed x509 certificate.

@param PrivateKey The private key struct
@param x509 The certificate struct
@return True if successful, false otherwise
```

<a id="sym-1580396"></a>

## UE::Trace::Private::X509ToDER

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.h, строка 54 · prototype

```
bool UE::Trace::Private::X509ToDER(X509 * x509,uint8 ** OutEncoded,int32 & OutEncodedSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580391)

Комментарий исходника

```
Encodes the provided certificate in DER format
@param x509 Certificate to Encode
@param OutEncoded A DER encode SSL Certificate
@param OutEncodedSize Size of the certificate
@return True if successful, false otherwise
```

<a id="sym-1580397"></a>

## UE::Trace::Private::DERToX509

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.h, строка 63 · prototype

```
bool UE::Trace::Private::DERToX509(const uint8 * EncodedCert,size_t EncodedSize,X509 ** OutCert)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580392)

Комментарий исходника

```
Decodes a DER formatted buffer into a x509 certificate instance
@param EncodedCert buffer containing the certificate encoded data
@param EncodedSize size of the byffer
@param OutCert A pointer to the generated X509 certificate instance
@return True if successful, false otherwise
```

<a id="sym-1580398"></a>

## UE::Trace::Private::CreateSelfSignedCert

Source/Runtime/TraceLog/Private/Trace/Secure/CertUtils.h, строка 72 · prototype

```
bool UE::Trace::Private::CreateSelfSignedCert(const FCertificateOptions & InCertOptions,X509 ** OutCert,EVP_PKEY ** OutPrivateKey)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580393)

Комментарий исходника

```
Creates a self signed certificate based on input options.
@param InCertOptions Options used to create the certificate
@param OutCert Generated certificate
@param OutPrivateKey Generated private key
@return True if successful, false otherwise
```

<a id="sym-1580399"></a>

## UE::Trace::Private::Writer_InternalInitialize

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 27 · prototype

```
void UE::Trace::Private::Writer_InternalInitialize()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580721)

<a id="sym-1580400"></a>

## UE::Trace::Private::Writer_SetPendingHandle

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 28 · prototype

```
bool UE::Trace::Private::Writer_SetPendingHandle(UPTRINT,IoWriteFunc,IoCloseFunc,IoUpdateFunc,IoIsReadyFunc)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580728)

<a id="sym-1580401"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 29 · prototype

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580691)

<a id="sym-1580402"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 30 · prototype

```
void UE::Trace::Private::Writer_MemoryFree(void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580692)

<a id="sym-1580403"></a>

## UE::Trace::Private::Writer_PackSendFlags

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 31 · prototype

```
UPTRINT UE::Trace::Private::Writer_PackSendFlags(UPTRINT,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580727)

<a id="sym-1580404"></a>

## UE::Trace::Private::FSSLContext::FSSLContext

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 75 · function

```
UE::Trace::Private::FSSLContext::FSSLContext()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1580405"></a>

## UE::Trace::Private::FSSLContext::~FSSLContext

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 76 · function

```
UE::Trace::Private::FSSLContext::~FSSLContext()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1580406"></a>

## UE::Trace::Private::FSSLContext::Initialize

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 77 · prototype

```
bool UE::Trace::Private::FSSLContext::Initialize(const FSecureTraceSettings & Options)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580425)

<a id="sym-1580407"></a>

## UE::Trace::Private::FSSLContext::Teardown

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 78 · prototype

```
void UE::Trace::Private::FSSLContext::Teardown()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580424)

<a id="sym-1580408"></a>

## UE::Trace::Private::FSSLContext::IsNonBlocking

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 79 · function

```
bool UE::Trace::Private::FSSLContext::IsNonBlocking() const
```

AST · строки 79–79

```
79 Возвращает bNonBlocking
```

<a id="sym-1580409"></a>

## UE::Trace::Private::FSSLContext::InitCertificates

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 89 · prototype

```
bool UE::Trace::Private::FSSLContext::InitCertificates(const FSecureTraceSettings & Options)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580427)

<a id="sym-1580410"></a>

## UE::Trace::Private::FSSLContext::InitPSK

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 90 · prototype

```
bool UE::Trace::Private::FSSLContext::InitPSK(const FSecureTraceSettings & Options)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580426)

<a id="sym-1580411"></a>

## UE::Trace::Private::FSSLContext::EnableDebugHooks

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 91 · prototype

```
void UE::Trace::Private::FSSLContext::EnableDebugHooks()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580428)

<a id="sym-1580412"></a>

## UE::Trace::Private::FSSLContext::DebugDumpDER

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 92 · prototype

```
void UE::Trace::Private::FSSLContext::DebugDumpDER(const char * Filename)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580431)

<a id="sym-1580413"></a>

## UE::Trace::Private::FSSLConnection::FSSLConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 103 · prototype

```
UE::Trace::Private::FSSLConnection::FSSLConnection(const FSSLContext & InContext,const FSecureTraceOptions & Options)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580432)

<a id="sym-1580414"></a>

## UE::Trace::Private::FSSLConnection::FSSLConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 104 · prototype

```
UE::Trace::Private::FSSLConnection::FSSLConnection()
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1580415"></a>

## UE::Trace::Private::FSSLConnection::FSSLConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 105 · prototype

```
UE::Trace::Private::FSSLConnection::FSSLConnection(FSSLConnection &)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1580416"></a>

## UE::Trace::Private::FSSLConnection::~FSSLConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 106 · prototype

```
UE::Trace::Private::FSSLConnection::~FSSLConnection()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580433)

<a id="sym-1580417"></a>

## UE::Trace::Private::FSSLConnection::Write

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 108 · prototype

```
bool UE::Trace::Private::FSSLConnection::Write(const void * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580436)

<a id="sym-1580418"></a>

## UE::Trace::Private::FSSLConnection::Close

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 109 · prototype

```
void UE::Trace::Private::FSSLConnection::Close()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580437)

<a id="sym-1580419"></a>

## UE::Trace::Private::FSSLConnection::Update

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 110 · prototype

```
bool UE::Trace::Private::FSSLConnection::Update()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580435)

<a id="sym-1580420"></a>

## UE::Trace::Private::FSSLConnection::IsOpen

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 111 · prototype

```
bool UE::Trace::Private::FSSLConnection::IsOpen() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580438)

<a id="sym-1580421"></a>

## UE::Trace::Private::FSSLConnection::Listen

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 112 · prototype

```
bool UE::Trace::Private::FSSLConnection::Listen(uint16 Port)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580434)

<a id="sym-1580422"></a>

## UE::Trace::Private::FSSLConnection::OnPSK

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 113 · prototype

```
uint32 UE::Trace::Private::FSSLConnection::OnPSK(SSL * SSL,const char * Identity,unsigned char * PSK,unsigned int MaxPSKLen)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580440)

<a id="sym-1580423"></a>

## UE::Trace::Private::FSSLConnection::CheckForTimeout

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 134 · prototype

```
bool UE::Trace::Private::FSSLConnection::CheckForTimeout(const char * Reason)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580439)

<a id="sym-1580424"></a>

## UE::Trace::Private::FSSLContext::Teardown

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 156 · function

```
void UE::Trace::Private::FSSLContext::Teardown()
```

AST · строки 156–171

```
158 Вызывает Writer_MemoryFree(CertificateDER, CertificateDERSize)
159 Если (CertificateX509)
161   Вызывает X509_free(CertificateX509)
163 Если (PrivateKey)
165   Вызывает EVP_PKEY_free(PrivateKey)
167 Если (Context)
169   Вызывает SSL_CTX_free(Context)
```

<a id="sym-1580425"></a>

## UE::Trace::Private::FSSLContext::Initialize

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 173 · function

```
bool UE::Trace::Private::FSSLContext::Initialize(const FSecureTraceSettings & Options)
```

AST · строки 173–218

```
175 Записывает в Mode значение Options.Mode
176 Записывает в Port значение Options.Port
179 Объявляет — uint64 OpenSSLOptions = OPENSSL_INIT_NO_ATEXIT;
180 Вызывает OPENSSL_init_ssl(OpenSSLOptions, nullptr)
183 Объявляет — auto* Method = TLSv1_2_server_method();
184 Записывает в Context значение SSL_CTX_new(Method)
186 Если (!Context)
188   Вызывает UE_TRACE_OPENSSL_ERROR("Failed to create SSL context")
189   Возвращает false
192 Вызывает EnableDebugHooks()
197 Вызывает SSL_CTX_set_min_proto_version(Context, TLS1_2_VERSION)
198 Вызывает SSL_CTX_set_max_proto_version(Context, TLS1_2_VERSION)
199 Вызывает SSL_CTX_set_options(Context, SSL_OP_NO_TLSv1_3)
202 Если (Options.Mode == ESecureTraceMode::SelfSigned || Options.Mode == ESecureTraceMode::CertificateFile)
204   Если (!InitCertificates(Options))
206     Возвращает false
209 Иначе
211   Если (!InitPSK(Options))
213     Возвращает false
217 Возвращает true
```

<a id="sym-1580426"></a>

## UE::Trace::Private::FSSLContext::InitPSK

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 221 · function

```
bool UE::Trace::Private::FSSLContext::InitPSK(const FSecureTraceSettings & Options)
```

AST · строки 221–244

```
223 Вызывает SSL_CTX_set_options(Context, SSL_OP_CIPHER_SERVER_PREFERENCE)
224 Вызывает SSL_CTX_set_psk_server_callback(Context, &FSSLConnection::OnPSK)
226 Объявляет — static const char* CipherList = "ECDHE-PSK-CHACHA20-POLY1305";
228 Если (!SSL_CTX_set_cipher_list(Context, CipherList))
230   Вызывает UE_TRACE_OPENSSL_ERROR("Failed to set cipher suites")
231   Возвращает false
234 Объявляет — static const char* GroupLists = "P-384:P-256";
236 Если (!SSL_CTX_set1_groups_list(Context, GroupLists))
238   Вызывает UE_TRACE_OPENSSL_ERROR("Failed to set group list")
239   Возвращает false
243 Возвращает true
```

<a id="sym-1580427"></a>

## UE::Trace::Private::FSSLContext::InitCertificates

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 246 · function

```
bool UE::Trace::Private::FSSLContext::InitCertificates(const FSecureTraceSettings & Options)
```

AST · строки 246–304

```
249 Если (Options.Mode == ESecureTraceMode::SelfSigned)
252   Объявляет — FCertificateOptions CertCreationOptions;
253   Если (!CreateSelfSignedCert(CertCreationOptions, &CertificateX509, &PrivateKey))
255     Возвращает false
258   Если (!SSL_CTX_use_certificate(Context, CertificateX509))
260     Вызывает UE_TRACE_OPENSSL_ERROR("Failed to load SSL certificate.")
261     Возвращает false
264   Если (!SSL_CTX_use_PrivateKey(Context, PrivateKey))
266     Вызывает UE_TRACE_OPENSSL_ERROR("Failed to load private key.")
267     Возвращает false
270   Если (!X509ToDER(CertificateX509, &CertificateDER, CertificateDERSize))
272     Вызывает UE_TRACE_OPENSSL_ERROR("Failed to decode certificate")
273     Возвращает false
279 Иначе
279   Если (Options.Mode == ESecureTraceMode::CertificateFile)
281     Если (!SSL_CTX_use_certificate_file(Context, Options.CertificatePath, SSL_FILETYPE_PEM))
284       Вызывает UE_TRACE_OPENSSL_ERROR("Failed to load SSL certificate from file.")
285       Возвращает false
288     Если (!SSL_CTX_use_PrivateKey_file(Context, Options.PrivateKeyPath, SSL_FILETYPE_PEM))
291       Вызывает UE_TRACE_OPENSSL_ERROR("Failed to load private key from file.")
292       Возвращает false
297 Если (!SSL_CTX_check_private_key(Context))
299   Вызывает UE_TRACE_OPENSSL_ERROR("Could not verify private key")
300   Возвращает false
303 Возвращает true
```

<a id="sym-1580428"></a>

## UE::Trace::Private::FSSLContext::EnableDebugHooks

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 306 · function

```
void UE::Trace::Private::FSSLContext::EnableDebugHooks()
```

AST · строки 306–401

```
308 Ветка препроцессора — #if TRACE_PRIVATE_SSL_DEBUG_LOGGING
309   Вызывает SSL_load_error_strings()
310   Вызывает ERR_load_BIO_strings()
311   Вызывает OpenSSL_add_all_algorithms()
313   Вызывает SSL_CTX_set_info_callback( Context, [](const SSL *Ssl, int Type, int Value) { const char *Direction = (Type & SSL_CB_READ) ? "READ" : "WRITE"; // Check if the current state is Server processing Client Hello (after read) OSSL_HANDSHAKE_STATE State = SSL_get_state(Ssl); if (State == TLS_ST_SR_CLNT_HELLO) { // Check if the Client Hello has been read (e.g., state > SSL_ST_BEFORE) if (SSL_get_current_cipher(Ssl) == NULL) // Before a cipher is chosen { // --- Log Client's Offered Ciphers --- STACK_OF(SSL_CIPHER) *ciphers = SSL_get_client_ciphers(Ssl); // Check if the stack is available (only available after Client Hello is processed) if (ciphers != NULL && (Type & SSL_CB_EXIT)) { UE_TRACE_MESSAGE(VeryVerbose, "[TLS_INFO]|CLIENT_OFFERS|Ciphers offered by client:"); for (int i = 0; i < sk_SSL_CIPHER_num(ciphers); i++) { const SSL_CIPHER *cipher = sk_SSL_CIPHER_value(ciphers, i); // Print the long name of the offered cipher UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|OFFERED_CIPHER|%d: %s", i + 1, SSL_CIPHER_get_name(cipher)); } } } } // --- State and Handshake Events --- if (Type & (SSL_CB_LOOP | SSL_CB_EXIT)) { // Log the state transition const char* StateStr = SSL_state_string_long(Ssl); // The message is constructed to include the state string. UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[STATE_CHANGE]|State[%s]|Result[%s]", Direction, (StateStr ? StateStr : "N/A"), (Type & SSL_CB_EXIT) ? "EXIT" : "LOOP"); return; } switch (Type) { case SSL_CB_HANDSHAKE_START: // Log the start of the handshake UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[HANDSHAKE_START]|Protocol[%s]", Direction, SSL_get_version(Ssl) // Protocol version used for the Client/Server Hello ); break; case SSL_CB_HANDSHAKE_DONE: UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[HANDSHAKE_DONE]|Protocol[%s]|Cipher[%s]", Direction, SSL_get_version(Ssl), SSL_get_cipher_name(Ssl) // The negotiated cipher ); break; case SSL_CB_ALERT: { // Log a received or sent alert const char* TypeStr = SSL_alert_type_string_long(Value); const char* DescStr = SSL_alert_desc_string_long(Value); // Log the alert with both the name and the raw code UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[ALERT]|Type[%s]|Desc[%s] (Code: %d)", Direction, (TypeStr ? TypeStr : "N/A"), (DescStr ? DescStr : "N/A"), Value); break; } default: // Log any other unhandled event type UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[UNKNOWN]|Type[%d]|Value[%d]", Direction, Type, Value); break; } })
392   Вызывает SSL_CTX_set_msg_callback(Context, [](int write_p, int version, int content_type, const void *buf, size_t len, SSL *ssl, void *arg) { UE_TRACE_MESSAGE_F(VeryVerbose, "TLS Traffic [%s]|Type [%d]|Length [%zu]", write_p ? "In" : "Out", content_type, len ); })
```

<a id="sym-1580429"></a>

## UE::Trace::Private::FSSLContext::EnableDebugHooks::__anon63634c6e0102

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 316 · function

```
UE::Trace::Private::FSSLContext::EnableDebugHooks::__anon63634c6e0102(const SSL *Ssl, int Type, int Value)
```

Лямбда AST · строки 316–390

```
315 Захват лямбды — []
317 Объявляет — const char *Direction = (Type & SSL_CB_READ) ? "READ" : "WRITE";
320 Объявляет — OSSL_HANDSHAKE_STATE State = SSL_get_state(Ssl);
321 Если (State == TLS_ST_SR_CLNT_HELLO)
324   Если (SSL_get_current_cipher(Ssl) == NULL)
327     Операция — STACK_OF(SSL_CIPHER) *ciphers = SSL_get_client_ciphers(Ssl)
330     Если (ciphers != NULL && (Type & SSL_CB_EXIT))
332       Вызывает UE_TRACE_MESSAGE(VeryVerbose, "[TLS_INFO]|CLIENT_OFFERS|Ciphers offered by client:")
334       Цикл — for (int i = 0; i < sk_SSL_CIPHER_num(ciphers); i++)
336         Объявляет — const SSL_CIPHER *cipher = sk_SSL_CIPHER_value(ciphers, i);
339         Вызывает UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|OFFERED_CIPHER|%d: %s", i + 1, SSL_CIPHER_get_name(cipher))
347 Если (Type & (SSL_CB_LOOP | SSL_CB_EXIT))
350   Объявляет — const char* StateStr = SSL_state_string_long(Ssl);
352   Вызывает UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[STATE_CHANGE]|State[%s]|Result[%s]", Direction, (StateStr ? StateStr : "N/A"), (Type & SSL_CB_EXIT) ? "EXIT" : "LOOP")
354   Завершает вызов без значения
357 Выбор ветви — switch (Type)
359   Ветка SSL_CB_HANDSHAKE_START
361     Вызывает UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[HANDSHAKE_START]|Protocol[%s]", Direction, SSL_get_version(Ssl) // Protocol version used for the Client/Server Hello )
364     Выходит из ближайшего цикла или switch — break;
366   Ветка SSL_CB_HANDSHAKE_DONE
367     Вызывает UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[HANDSHAKE_DONE]|Protocol[%s]|Cipher[%s]", Direction, SSL_get_version(Ssl), SSL_get_cipher_name(Ssl) // The negotiated cipher )
371     Выходит из ближайшего цикла или switch — break;
373   Ветка SSL_CB_ALERT
376     Объявляет — const char* TypeStr = SSL_alert_type_string_long(Value);
377     Объявляет — const char* DescStr = SSL_alert_desc_string_long(Value);
380     Вызывает UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[ALERT]|Type[%s]|Desc[%s] (Code: %d)", Direction, (TypeStr ? TypeStr : "N/A"), (DescStr ? DescStr : "N/A"), Value)
382     Выходит из ближайшего цикла или switch — break;
385   Ветка default
387     Вызывает UE_TRACE_MESSAGE_F(VeryVerbose, "[TLS_INFO]|Dir[%s]|Event[UNKNOWN]|Type[%d]|Value[%d]", Direction, Type, Value)
388     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1580430"></a>

## UE::Trace::Private::FSSLContext::EnableDebugHooks::__anon63634c6e0202

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 392 · function

```
UE::Trace::Private::FSSLContext::EnableDebugHooks::__anon63634c6e0202(int write_p, int version, int content_type, const void *buf, size_t len, SSL *ssl, void *arg)
```

Лямбда AST · строки 392–399

```
392 Захват лямбды — []
393 Вызывает UE_TRACE_MESSAGE_F(VeryVerbose, "TLS Traffic [%s]|Type [%d]|Length [%zu]", write_p ? "In" : "Out", content_type, len )
```

<a id="sym-1580431"></a>

## UE::Trace::Private::FSSLContext::DebugDumpDER

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 403 · function

```
void UE::Trace::Private::FSSLContext::DebugDumpDER(const char * Filename)
```

AST · строки 403–419

```
405 Объявляет — auto FileHandle = FileOpen(Filename);
406 Если (FileHandle)
408   Объявляет — const bool bSuccess = IoWrite(FileHandle, CertificateDER, CertificateDERSize);
409   Если (!bSuccess)
411     Вызывает UE_TRACE_MESSAGE_F(SecureSocketError, "Failed to dump server certificate to '%s'.", Filename)
413   Иначе
415     Вызывает UE_TRACE_MESSAGE_F(Verbose, "Successfully dumped certificate to %s (%d bytes)", Filename, CertificateDERSize)
417   Вызывает IoClose(FileHandle)
```

<a id="sym-1580432"></a>

## UE::Trace::Private::FSSLConnection::FSSLConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 423 · function

```
UE::Trace::Private::FSSLConnection::FSSLConnection(const FSSLContext & InContext,const FSecureTraceOptions & Options)
```

AST · строки 423–461

```
424 Инициализирует — : AuthRecvBuffer(nullptr) , AuthToken(nullptr) , Identity(nullptr) , AuthRead(0) , Context(InContext) , Ssl(nullptr) , Bio(nullptr) , State(EState::Closed) , WaitStartCycles(0) , TimeoutMs(Options.TimeoutMs) , ListenHandle(0) , SocketHandle(0)
437 Объявляет — const bool bAdditionalAuthentication = Options.AuthorizationTokenSize > 0 && InContext.Mode != ESecureTraceMode::PreSharedKeys;
438 Записывает в Mode значение (EMode) ( Send | (Options.bCanReceive ? Receive : 0u) | (bAdditionalAuthentication ? Authenticated : 0u) | (InContext.IsNonBlocking() ? NonBlocking : 0u) )
445 Записывает в AuthSize значение Options.AuthorizationTokenSize
446 Записывает в AuthToken значение Options.AuthorizationToken
448 Если (Mode & Authenticated)
450   Записывает в AuthRecvBuffer значение (uint8*) Writer_MemoryAllocate(AuthSize, 8)
453 Объявляет — const uint32 IdentityLen = Options.Identity ? (strlen(Options.Identity) + 1) : 0;
454 Записывает в IdentitySize значение IdentityLen * sizeof(char)
455 Если (IdentitySize)
457   Записывает в Identity значение (char*) Writer_MemoryAllocate(IdentitySize, 8)
458   Вызывает strncpy(Identity, Options.Identity, IdentityLen)
459   Записывает в Identity[IdentityLen-1] значение '\0'
```

<a id="sym-1580433"></a>

## UE::Trace::Private::FSSLConnection::~FSSLConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 463 · function

```
UE::Trace::Private::FSSLConnection::~FSSLConnection()
```

AST · строки 463–485

```
465 Если (Ssl)
467   Вызывает SSL_free(Ssl)
469 Если (AuthRecvBuffer)
471   Вызывает Writer_MemoryFree(AuthRecvBuffer, AuthSize)
473 Если (Identity)
475   Вызывает Writer_MemoryFree(Identity, IdentitySize)
477 Если (ListenHandle)
479   Вызывает IoClose(ListenHandle)
481 Если (SocketHandle)
483   Вызывает IoClose(SocketHandle)
```

<a id="sym-1580434"></a>

## UE::Trace::Private::FSSLConnection::Listen

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 487 · function

```
bool UE::Trace::Private::FSSLConnection::Listen(uint16 ListenPort)
```

AST · строки 487–498

```
489 Записывает в ListenHandle значение TcpSocketListen(ListenPort)
490 Если (!ListenHandle)
492   Вызывает UE_TRACE_ERROR_IDENT_F("Failed to create listen socket on port %u", this, ListenPort)
493   Возвращает false
495 Вызывает UE_TRACE_LOG_IDENT_F(Log, "Started listening on port %u.", this, ListenPort)
496 Вызывает AtomicStoreRelaxed(&State, EState::Listening)
497 Возвращает true
```

<a id="sym-1580435"></a>

## UE::Trace::Private::FSSLConnection::Update

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 500 · function

```
bool UE::Trace::Private::FSSLConnection::Update()
```

AST · строки 500–675

```
502 Выбор ветви — switch(State)
504   Ветка EState::Error
505     Возвращает false
507   Ветка EState::Listening
509     Объявляет — UPTRINT AcceptedHandle;
510     Объявляет — int Return = TcpSocketAccept(ListenHandle, AcceptedHandle, true);
511     Если (Return <= 0)
513       Если (Return == -1)
515         Вызывает UE_TRACE_ERROR_IDENT("Failed to accept connection.", this)
516         Вызывает AtomicStoreRelaxed(&State, EState::Error)
517         Возвращает false
520       Если (CheckForTimeout("Timeout waiting for connection."))
522         Возвращает false
525       Возвращает true
529     Объявляет — char AcceptingIp[256];
530     Объявляет — const bool bCouldResolveName = TcpSocketPeerName(AcceptedHandle, AcceptingIp, sizeof(AcceptingIp));
531     Вызывает UE_TRACE_LOG_IDENT_F(Log, "Accepting connection from %s.", this, bCouldResolveName ? AcceptingIp : "unknown")
533     Записывает в SocketHandle значение AcceptedHandle
536     Записывает в Ssl значение SSL_new(Context.Context)
537     Записывает в Bio значение BIO_new_socket(TcpSocketNative(SocketHandle), 0)
539     Если (!Ssl || !Bio)
541       Вызывает UE_TRACE_OPENSSL_ERROR_IDENT("Failed to create SSL/buffered io for connection", this)
542       Вызывает AtomicStoreRelaxed(&State, EState::Error)
543       Вызывает SSL_free(Ssl)
544       Записывает в Ssl значение nullptr
545       Вызывает BIO_free(Bio)
546       Записывает в Bio значение nullptr
547       Вызывает Close()
548       Возвращает false
551     Вызывает BIO_set_nbio(Bio, 1)
552     Вызывает SSL_set_bio(Ssl, Bio, Bio)
554     Если (Context.Mode == ESecureTraceMode::PreSharedKeys)
556       Вызывает SSL_set_app_data(Ssl, this)
560     Вызывает IoClose(ListenHandle)
561     Записывает в ListenHandle значение 0
564     Записывает в WaitStartCycles значение 0
566     Вызывает AtomicStoreRelaxed(&State, EState::Handshake)
568     Выходит из ближайшего цикла или switch — break;
570   Ветка EState::Handshake
572     Объявляет — const int Result = SSL_accept(Ssl);
573     Если (Result <= 0)
575       Объявляет — int SSLError = SSL_get_error(Ssl, Result);
576       Если (SSLError == SSL_ERROR_WANT_READ || SSLError == SSL_ERROR_WANT_WRITE)
578         Если (CheckForTimeout("Timeout waiting for handshake"))
580           Возвращает false
582         Возвращает true
584       Вызывает UE_TRACE_OPENSSL_ERROR_IDENT("Failed SSL handshake", this)
585       Вызывает AtomicStoreRelaxed(&State, EState::Error)
586       Вызывает Close()
587       Возвращает false
590     Записывает в WaitStartCycles значение 0
592     Вызывает UE_TRACE_LOG_IDENT(Verbose, "SSL handshake completeted.", this)
593     Если ((Mode & Authenticated) != 0)
595       Вызывает AtomicStoreRelaxed(&State, EState::Authenticating)
597     Иначе
599       Вызывает AtomicStoreRelaxed(&State, EState::Open)
602     Выходит из ближайшего цикла или switch — break;
604   Ветка EState::Authenticating
606     Объявляет — const int BytesRead = SSL_read(Ssl, AuthRecvBuffer + AuthRead, AuthSize - AuthRead);
607     Если (BytesRead < 0)
609       Объявляет — const int SslError = SSL_get_error(Ssl, BytesRead);
610       Если (SslError == SSL_ERROR_WANT_READ || SslError == SSL_ERROR_WANT_WRITE)
612         Если (CheckForTimeout("Timeout waiting for authentication"))
614           Возвращает false
616         Возвращает true
618       Вызывает UE_TRACE_OPENSSL_ERROR_IDENT("Transfer error", this)
619       Вызывает AtomicStoreRelaxed(&State, EState::Error)
620       Вызывает Close()
621       Возвращает false
623     Иначе
623       Если (BytesRead == 0)
625         Вызывает UE_TRACE_LOG_IDENT(Log, "Connection closed by peer", this)
626         Вызывает AtomicStoreRelaxed(&State, EState::Closed)
627         Вызывает Close()
628         Возвращает false
630     Обновляет AuthRead операцией += с BytesRead
631     Если (AuthRead == AuthSize)
633       Если (memcmp(AuthRecvBuffer, AuthToken, AuthSize) == 0)
635         Вызывает UE_TRACE_LOG_IDENT(Log, "Authorisation token accepted.", this)
636         Вызывает AtomicStoreRelaxed(&State, EState::Open)
640         Если (SSL_pending(Ssl))
642           Вызывает UE_TRACE_ERROR_IDENT("Unexpected pending data in connection", this)
643           Возвращает false
646         Если (!TcpSocketSetNonBlocking(SocketHandle, false))
648           Вызывает UE_TRACE_ERROR_IDENT("Failed to reset non-blocking mode on socket", this)
649           Возвращает false
654         Объявляет — int BioRes = BIO_set_nbio(Bio, 0);
655         Если (BioRes != 1 && ERR_peek_error() != 0)
657           Вызывает UE_TRACE_OPENSSL_ERROR_IDENT("Failed to disable non-blocking mode on bio", this)
658           Возвращает false
661         Возвращает true
663       Иначе
665         Вызывает UE_TRACE_ERROR_IDENT("Authorisation token rejected.", this)
666         Вызывает Close()
667         Возвращает false
671     Выходит из ближайшего цикла или switch — break;
674 Возвращает true
```

<a id="sym-1580436"></a>

## UE::Trace::Private::FSSLConnection::Write

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 677 · function

```
bool UE::Trace::Private::FSSLConnection::Write(const void * Data,uint32 Size)
```

AST · строки 677–690

```
679 Если (!IsOpen())
681   Возвращает false
684 Объявляет — const int BytesWritten = SSL_write(Ssl, Data, Size);
685 Если (BytesWritten != Size)
687   Вызывает UE_TRACE_OPENSSL_ERROR_IDENT("Write error", this)
689 Возвращает BytesWritten == Size
```

<a id="sym-1580437"></a>

## UE::Trace::Private::FSSLConnection::Close

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 692 · function

```
void UE::Trace::Private::FSSLConnection::Close()
```

AST · строки 692–701

```
694 Объявляет — EState Previous = AtomicExchangeRelease(&State, EState::Closed);
695 Если (Previous != EState::Closed)
697   Вызывает UE_TRACE_LOG_IDENT(Log, "Connection closed", this)
698   Вызывает IoClose(SocketHandle)
699   Записывает в SocketHandle значение 0
```

<a id="sym-1580438"></a>

## UE::Trace::Private::FSSLConnection::IsOpen

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 703 · function

```
bool UE::Trace::Private::FSSLConnection::IsOpen() const
```

AST · строки 703–706

```
705 Возвращает AtomicLoadRelaxed<uint8>((uint8*)&State) == EState::Open
```

<a id="sym-1580439"></a>

## UE::Trace::Private::FSSLConnection::CheckForTimeout

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 708 · function

```
bool UE::Trace::Private::FSSLConnection::CheckForTimeout(const char * Reason)
```

AST · строки 708–724

```
710 Если (!TimeoutMs)
712   Возвращает false
714 Объявляет — const uint64 Ts = TimeGetRelativeTimestamp();
715 Записывает в WaitStartCycles значение WaitStartCycles ? WaitStartCycles : Ts
716 Объявляет — uint32 WaitedMs = uint32(1000.f*(float(Ts - WaitStartCycles) / float(TimeGetFrequency())));
717 Если (WaitedMs > TimeoutMs)
719   Вызывает UE_TRACE_ERROR_IDENT_F(" %s", this, Reason)
720   Вызывает AtomicStoreRelaxed(&State, EState::Error)
721   Возвращает true
723 Возвращает false
```

<a id="sym-1580440"></a>

## UE::Trace::Private::FSSLConnection::OnPSK

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 726 · function

```
uint32 UE::Trace::Private::FSSLConnection::OnPSK(SSL * Ssl,const char * Identity,unsigned char * PSK,unsigned int MaxPSKLen)
```

AST · строки 726–757

```
728 Объявляет — FSSLConnection* Self = (FSSLConnection*)SSL_get_app_data(Ssl);
729 Если (!Self)
731   Вызывает UE_TRACE_MESSAGE(SecureSocketError, "Unable to get app data.")
732   Возвращает 0
735 Если (MaxPSKLen < Self->AuthSize)
737   Вызывает UE_TRACE_OPENSSL_ERROR_IDENT("Target PSK buffer too small.", Self)
738   Возвращает 0
741 Если (!Identity)
743   Вызывает UE_TRACE_ERROR_IDENT("Peer must provide identity.", Self)
744   Возвращает 0
747 Если (strcmp(Identity, Self->Identity) != 0)
749   Вызывает UE_TRACE_ERROR_IDENT_F("Unknown identity '%s'", Self, Identity)
750   Возвращает 0
754 Вызывает memcpy(PSK, Self->AuthToken, Self->AuthSize)
756 Возвращает Self->AuthSize
```

<a id="sym-1580441"></a>

## UE::Trace::Private::FSecure::Initialize

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 764 · prototype

```
bool UE::Trace::Private::FSecure::Initialize(const FSecureTraceSettings & Settings)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580447)

<a id="sym-1580442"></a>

## UE::Trace::Private::FSecure::IsInitialized

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 765 · prototype

```
bool UE::Trace::Private::FSecure::IsInitialized()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580449)

<a id="sym-1580443"></a>

## UE::Trace::Private::FSecure::GetSelfSignedCert

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 766 · prototype

```
bool UE::Trace::Private::FSecure::GetSelfSignedCert(uint8 ** OutPtr,uint32 * OutSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580450)

<a id="sym-1580444"></a>

## UE::Trace::Private::FSecure::Teardown

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 767 · prototype

```
void UE::Trace::Private::FSecure::Teardown()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580451)

<a id="sym-1580445"></a>

## UE::Trace::Private::FSecure::CreateConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 768 · prototype

```
FSSLConnection * UE::Trace::Private::FSecure::CreateConnection(const FSecureTraceOptions & Options)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580452)

<a id="sym-1580446"></a>

## UE::Trace::Private::FSecure::RemoveConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 769 · prototype

```
void UE::Trace::Private::FSecure::RemoveConnection(FSSLConnection * Connection)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580453)

<a id="sym-1580447"></a>

## UE::Trace::Private::FSecure::Initialize

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 777 · function

```
bool UE::Trace::Private::FSecure::Initialize(const FSecureTraceSettings & Settings)
```

AST · строки 777–792

```
779 Объявляет — static bool bInitializedInternal = [&Settings]() -> bool { bool bSuccess = SSLContext.Initialize(Settings); if (!bSuccess) { UE_TRACE_MESSAGE(SecureInitError, "Failed to initialize secure connections"); } else { bIsInitialized = true; } return true; }();
791 Возвращает bIsInitialized
```

<a id="sym-1580448"></a>

## UE::Trace::Private::FSecure::Initialize::__anon63634c6e0302

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 779 · function

```
bool UE::Trace::Private::FSecure::Initialize::__anon63634c6e0302()
```

Лямбда AST · строки 779–790

```
779 Захват лямбды — [&Settings]
780 Объявляет — bool bSuccess = SSLContext.Initialize(Settings);
781 Если (!bSuccess)
783   Вызывает UE_TRACE_MESSAGE(SecureInitError, "Failed to initialize secure connections")
785 Иначе
787   Записывает в bIsInitialized значение true
789 Возвращает true
```

<a id="sym-1580449"></a>

## UE::Trace::Private::FSecure::IsInitialized

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 794 · function

```
bool UE::Trace::Private::FSecure::IsInitialized()
```

AST · строки 794–797

```
796 Возвращает bIsInitialized
```

<a id="sym-1580450"></a>

## UE::Trace::Private::FSecure::GetSelfSignedCert

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 799 · function

```
bool UE::Trace::Private::FSecure::GetSelfSignedCert(uint8 ** OutPtr,uint32 * OutSize)
```

AST · строки 799–808

```
801 Если (SSLContext.CertificateDER)
803   Записывает в *OutPtr значение SSLContext.CertificateDER
804   Записывает в *OutSize значение SSLContext.CertificateDERSize
805   Возвращает true
807 Возвращает false
```

<a id="sym-1580451"></a>

## UE::Trace::Private::FSecure::Teardown

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 810 · function

```
void UE::Trace::Private::FSecure::Teardown()
```

AST · строки 810–820

```
812 Если (SSLConnection)
814   Вызывает SSLConnection->Close()
815   Вызывает SSLConnection->~FSSLConnection()
816   Вызывает Writer_MemoryFree(SSLConnection, sizeof(FSSLConnection))
817   Записывает в SSLConnection значение nullptr
819 Вызывает SSLContext.Teardown()
```

<a id="sym-1580452"></a>

## UE::Trace::Private::FSecure::CreateConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 822 · function

```
FSSLConnection * UE::Trace::Private::FSecure::CreateConnection(const FSecureTraceOptions & Options)
```

AST · строки 822–852

```
824 Если (SSLConnection)
826   Вызывает UE_TRACE_MESSAGE(ConnectError, "A secure connection already exists")
827   Возвращает nullptr
830 Если (SSLContext.Mode == ESecureTraceMode::PreSharedKeys && (Options.AuthorizationTokenSize == 0 || Options.AuthorizationToken == nullptr))
833   Вызывает UE_TRACE_MESSAGE(ConnectError, "An authorization token must be provided in PreSharedKeys mode")
834   Возвращает nullptr
837 Если (SSLContext.Mode == ESecureTraceMode::PreSharedKeys && Options.Identity == nullptr)
839   Вызывает UE_TRACE_MESSAGE(ConnectError, "An identity must be provided in PreSharedKeys mode")
840   Возвращает nullptr
844 Записывает в SSLConnection значение (FSSLConnection*) Writer_MemoryAllocate(sizeof(FSSLConnection), alignof(FSSLConnection))
845 Записывает в SSLConnection значение new(SSLConnection) FSSLConnection(SSLContext, Options)
846 Если (!SSLConnection->Listen(SSLContext.Port))
848   Вызывает RemoveConnection(SSLConnection)
849   Возвращает nullptr
851 Возвращает SSLConnection
```

<a id="sym-1580453"></a>

## UE::Trace::Private::FSecure::RemoveConnection

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 854 · function

```
void UE::Trace::Private::FSecure::RemoveConnection(FSSLConnection * Connection)
```

AST · строки 854–863

```
856 Если (SSLConnection)
858   Вызывает SSLConnection->Close()
859   Вызывает SSLConnection->~FSSLConnection()
860   Вызывает Writer_MemoryFree(SSLConnection, sizeof(FSSLConnection))
861   Записывает в SSLConnection значение nullptr
```

<a id="sym-1580454"></a>

## UE::Trace::Private::SecureWrite

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 870 · function

```
bool UE::Trace::Private::SecureWrite(UPTRINT Handle,const void * Data,uint32 Size)
```

AST · строки 870–878

```
872 Если (!Handle)
874   Возвращает false
876 Объявляет — FSSLConnection* Connection = (FSSLConnection*) Handle;
877 Возвращает Connection->Write(Data, Size)
```

<a id="sym-1580455"></a>

## UE::Trace::Private::SecureClose

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 881 · function

```
void UE::Trace::Private::SecureClose(UPTRINT Handle)
```

AST · строки 881–890

```
883 Если (!Handle)
885   Завершает вызов без значения
887 Объявляет — FSSLConnection* Connection = (FSSLConnection*) Handle;
888 Вызывает Connection->Close()
889 Вызывает FSecure::RemoveConnection(Connection)
```

<a id="sym-1580456"></a>

## UE::Trace::Private::SecureUpdate

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 893 · function

```
bool UE::Trace::Private::SecureUpdate(UPTRINT Handle)
```

AST · строки 893–902

```
895 Если (!Handle)
897   Вызывает UE_TRACE_MESSAGE(SecureInitError, "No handle, closing connection")
898   Возвращает false
900 Объявляет — FSSLConnection* Connection = (FSSLConnection*) Handle;
901 Возвращает Connection->Update()
```

<a id="sym-1580457"></a>

## UE::Trace::Private::SecureIsReady

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 905 · function

```
bool UE::Trace::Private::SecureIsReady(UPTRINT Handle)
```

AST · строки 905–913

```
907 Если (!Handle)
909   Возвращает false
911 Объявляет — FSSLConnection* Connection = (FSSLConnection*) Handle;
912 Возвращает Connection->IsOpen()
```

<a id="sym-1580458"></a>

## UE::Trace::Private::Writer_SecureInit

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 915 · function

```
bool UE::Trace::Private::Writer_SecureInit(const FSecureTraceSettings & Settings)
```

AST · строки 915–925

```
918 Если (Settings.Mode == ESecureTraceMode::CertificateFile && (!Settings.CertificatePath || !Settings.PrivateKeyPath))
920   Вызывает UE_TRACE_MESSAGE(SecureInitError, "CertificatePath and PrivateKeyPath needs to be set when using CertificateFile mode.")
921   Возвращает false
924 Возвращает FSecure::Initialize(Settings)
```

<a id="sym-1580459"></a>

## UE::Trace::Private::Writer_SecureIsInit

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 928 · function

```
bool UE::Trace::Private::Writer_SecureIsInit()
```

Возвращает результат FSecure::IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает FSecure::IsInitialized()
```

<a id="sym-1580460"></a>

## UE::Trace::Private::Writer_SecureGetSelfSignedCert

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 933 · function

```
bool UE::Trace::Private::Writer_SecureGetSelfSignedCert(uint8 ** OutPtr,uint32 * OutSize)
```

Возвращает результат FSecure::GetSelfSignedCert с аргументами OutPtr, OutSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–936

```
935 Возвращает FSecure::GetSelfSignedCert(OutPtr, OutSize)
```

<a id="sym-1580461"></a>

## UE::Trace::Private::Writer_SecureSendTo

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 939 · function

```
bool UE::Trace::Private::Writer_SecureSendTo(const FSecureTraceOptions & Options,uint16 Flags)
```

AST · строки 939–963

```
941 Если (!FSecure::IsInitialized())
943   Вызывает UE_TRACE_MESSAGE(ConnectError, "Secure connection has not been initialized, failed to create connection.")
944   Возвращает false
946 Объявляет — FSSLConnection* NewConnection = FSecure::CreateConnection(Options);
947 Если (!NewConnection)
949   Вызывает UE_TRACE_MESSAGE(ConnectError, "Failed to create secure connection.")
950   Возвращает false
953 Объявляет — UPTRINT DataHandle = (UPTRINT) NewConnection;
954 Записывает в DataHandle значение Writer_PackSendFlags(DataHandle, Flags)
956 Возвращает Writer_SetPendingHandle( DataHandle, SecureWrite, SecureClose, SecureUpdate, SecureIsReady )
```

<a id="sym-1580462"></a>

## UE::Trace::SecureIsInitialized

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 968 · function

```
bool UE::Trace::SecureIsInitialized()
```

Возвращает результат Private::Writer_SecureIsInit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–971

```
970 Возвращает Private::Writer_SecureIsInit()
```

<a id="sym-1580463"></a>

## UE::Trace::SecureInitialize

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 974 · function

```
bool UE::Trace::SecureInitialize(const FSecureTraceSettings & Settings)
```

Возвращает результат Private::Writer_SecureInit с аргументами Settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–977

```
976 Возвращает Private::Writer_SecureInit(Settings)
```

<a id="sym-1580464"></a>

## UE::Trace::SecureGetSelfSignedCertificate

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 979 · function

```
bool UE::Trace::SecureGetSelfSignedCertificate(uint8 ** OutPtr,uint32 * OutSize)
```

Возвращает результат Private::Writer_SecureGetSelfSignedCert с аргументами OutPtr, OutSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–982

```
981 Возвращает Private::Writer_SecureGetSelfSignedCert(OutPtr, OutSize)
```

<a id="sym-1580465"></a>

## UE::Trace::SecureSendTo

Source/Runtime/TraceLog/Private/Trace/Secure/Secure.cpp, строка 985 · function

```
bool UE::Trace::SecureSendTo(const FSecureTraceOptions & Options,uint16 Flags)
```

Возвращает результат Private::Writer_SecureSendTo с аргументами Options, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–988

```
987 Возвращает Private::Writer_SecureSendTo(Options, Flags)
```

<a id="sym-1580466"></a>

## UE::Trace::Private::GetEncodeMaxSize

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 24 · prototype

```
uint32 UE::Trace::Private::GetEncodeMaxSize(uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580064)

<a id="sym-1580467"></a>

## UE::Trace::Private::EncodeInstr

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 25 · prototype

```
int32 UE::Trace::Private::EncodeInstr(const void *,int32,void *,int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580066)

<a id="sym-1580468"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 26 · prototype

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580691)

<a id="sym-1580469"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 27 · prototype

```
void UE::Trace::Private::Writer_MemoryFree(void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580692)

<a id="sym-1580470"></a>

## UE::Trace::Private::Writer_SendData

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 28 · prototype

```
void UE::Trace::Private::Writer_SendData(uint32,uint8 * __restrict,uint32)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 131](symbols-1581.md#sym-1580204) · [строка 185](symbols-1581.md#sym-1580205) · [строка 253](symbols-1581.md#sym-1580496) · [строка 422](symbols-1581.md#sym-1580541)

<a id="sym-1580471"></a>

## UE::Trace::Private::Writer_SendDataRaw

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 29 · prototype

```
void UE::Trace::Private::Writer_SendDataRaw(const void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580697)

<a id="sym-1580472"></a>

## UE::Trace::Private::FPacketRing::Initialize

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 48 · prototype

```
void UE::Trace::Private::FPacketRing::Initialize(uint32 InSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580484)

<a id="sym-1580473"></a>

## UE::Trace::Private::FPacketRing::Shutdown

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 49 · prototype

```
void UE::Trace::Private::FPacketRing::Shutdown()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580485)

<a id="sym-1580474"></a>

## UE::Trace::Private::FPacketRing::Reset

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 50 · prototype

```
void UE::Trace::Private::FPacketRing::Reset()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580486)

<a id="sym-1580475"></a>

## UE::Trace::Private::FPacketRing::GetSize

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 51 · prototype

```
uint32 UE::Trace::Private::FPacketRing::GetSize() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580487)

<a id="sym-1580476"></a>

## UE::Trace::Private::FPacketRing::IsActive

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 52 · prototype

```
bool UE::Trace::Private::FPacketRing::IsActive() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580488)

<a id="sym-1580477"></a>

## UE::Trace::Private::FPacketRing::GetBackPackets

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 53 · prototype

```
FRange UE::Trace::Private::FPacketRing::GetBackPackets() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580489)

<a id="sym-1580478"></a>

## UE::Trace::Private::FPacketRing::GetFrontPackets

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 54 · prototype

```
FRange UE::Trace::Private::FPacketRing::GetFrontPackets() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580490)

<a id="sym-1580479"></a>

## UE::Trace::Private::FPacketRing::IterateRanges

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 56 · prototype

```
void UE::Trace::Private::FPacketRing::IterateRanges(CallbackType && Callback,uint32 MaxSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580491)

<a id="sym-1580480"></a>

## UE::Trace::Private::FPacketRing::Append

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 58 · prototype

```
PacketType * UE::Trace::Private::FPacketRing::Append(uint32 InSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580492)

<a id="sym-1580481"></a>

## UE::Trace::Private::FPacketRing::BackUp

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 60 · prototype

```
void UE::Trace::Private::FPacketRing::BackUp(uint32 InSize)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1581.md#sym-1580493) · [вариант 2](symbols-1581.md#sym-1580494)

<a id="sym-1580482"></a>

## UE::Trace::Private::FPacketRing::BackUp

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 61 · prototype

```
void UE::Trace::Private::FPacketRing::BackUp(uint32 InSize)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1581.md#sym-1580493) · [вариант 2](symbols-1581.md#sym-1580494)

<a id="sym-1580483"></a>

## UE::Trace::Private::FPacketRing::AppendImpl

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 64 · prototype

```
FTidPacketBase * UE::Trace::Private::FPacketRing::AppendImpl(uint32 InSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580495)

<a id="sym-1580484"></a>

## UE::Trace::Private::FPacketRing::Initialize

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 77 · function

```
void UE::Trace::Private::FPacketRing::Initialize(uint32 InSize)
```

AST · строки 77–85

```
79 Записывает в Data значение (uint8*)Writer_MemoryAllocate(InSize, 16)
80 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
81   Вызывает AtomicAddRelaxed(&GTraceStatistics.FixedBufferAllocated, uint32(InSize))
83 Записывает в Size значение InSize
84 Вызывает Reset()
```

<a id="sym-1580485"></a>

## UE::Trace::Private::FPacketRing::Shutdown

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 88 · function

```
void UE::Trace::Private::FPacketRing::Shutdown()
```

AST · строки 88–95

```
90 Вызывает Writer_MemoryFree(Data, Size)
91 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
92   Вызывает AtomicSubRelaxed(&GTraceStatistics.FixedBufferAllocated, uint32(Size))
94 Записывает в Data значение nullptr
```

<a id="sym-1580486"></a>

## UE::Trace::Private::FPacketRing::Reset

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 98 · function

```
void UE::Trace::Private::FPacketRing::Reset()
```

AST · строки 98–102

```
100 Записывает в Cursor значение 0
101 Записывает в Left значение Right = Size
```

<a id="sym-1580487"></a>

## UE::Trace::Private::FPacketRing::GetSize

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 105 · function

```
uint32 UE::Trace::Private::FPacketRing::GetSize() const
```

AST · строки 105–108

```
107 Возвращает Size
```

<a id="sym-1580488"></a>

## UE::Trace::Private::FPacketRing::IsActive

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 111 · function

```
bool UE::Trace::Private::FPacketRing::IsActive() const
```

Результат определяет оператор != для левого операнда Data и правого операнда nullptr.

AST · строки 111–114

```
113 Возвращает Data != nullptr
```

<a id="sym-1580489"></a>

## UE::Trace::Private::FPacketRing::GetBackPackets

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 117 · function

```
FPacketRing::FRange UE::Trace::Private::FPacketRing::GetBackPackets() const
```

AST · строки 117–120

```
119 Возвращает { Data + Left, Right - Left }
```

<a id="sym-1580490"></a>

## UE::Trace::Private::FPacketRing::GetFrontPackets

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 123 · function

```
FPacketRing::FRange UE::Trace::Private::FPacketRing::GetFrontPackets() const
```

AST · строки 123–126

```
125 Возвращает { Data, Cursor }
```

<a id="sym-1580491"></a>

## UE::Trace::Private::FPacketRing::IterateRanges

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 130 · function

```
void UE::Trace::Private::FPacketRing::IterateRanges(CallbackType && Callback,uint32 MaxSize)
```

AST · строки 130–162

```
132 Объявляет — FPacketRing::FRange Ranges[] = { GetBackPackets(), GetFrontPackets() };
134 Объявляет — int32 BytesToSkip = 0;
135 Если (MaxSize != 0 && MaxSize < INT32_MAX)
137   Объявляет — const uint32 TotalSize = Ranges[0].Size + Ranges[1].Size;
138   Объявляет — const uint32 TotalBytesToSkip = MaxSize > TotalSize ? 0 : TotalSize - MaxSize;
139   Записывает в BytesToSkip значение TotalBytesToSkip
142 Перебор — for (const auto& Range : Ranges)
144   Если (Range.Size == 0)
146     Переходит к следующей итерации — continue;
148   Объявляет — uint32 RangeSkipped = 0;
149   Объявляет — uint8* RangeOffset = (uint8*) Range.Data;
150   Цикл с условием — while (BytesToSkip > 0 && RangeOffset < ((uint8*)Range.Data + Range.Size))
153     Объявляет — FTidPacketBase* Packet = (FTidPacketBase*) RangeOffset;
154     Обновляет BytesToSkip операцией -= с Packet->PacketSize
155     Обновляет RangeSkipped операцией += с Packet->PacketSize
156     Записывает в RangeOffset значение RangeOffset + Packet->PacketSize
159   Объявляет — FPacketRing::FRange RangeView = {RangeOffset, Range.Size - RangeSkipped};
160   Вызывает Callback(RangeView)
```

<a id="sym-1580492"></a>

## UE::Trace::Private::FPacketRing::Append

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 166 · function

```
PacketType * UE::Trace::Private::FPacketRing::Append(uint32 InSize)
```

AST · строки 166–170

```
168 Объявляет — FTidPacketBase* Ptr = AppendImpl(InSize + sizeof(PacketType));
169 Возвращает static_cast<PacketType*>(Ptr)
```

<a id="sym-1580493"></a>

## UE::Trace::Private::FPacketRing::BackUp

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 174 · function

```
void UE::Trace::Private::FPacketRing::BackUp(uint32 InSize)
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED
```

AST · строки 174–177

```
176 Обновляет Cursor операцией -= с (InSize + sizeof(PacketType))
```

<a id="sym-1580494"></a>

## UE::Trace::Private::FPacketRing::BackUp

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 180 · function

```
void UE::Trace::Private::FPacketRing::BackUp(uint32 InSize)
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED
```

AST · строки 180–183

```
182 Обновляет Cursor операцией -= с InSize
```

<a id="sym-1580495"></a>

## UE::Trace::Private::FPacketRing::AppendImpl

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 186 · function

```
FTidPacketBase * UE::Trace::Private::FPacketRing::AppendImpl(uint32 InSize)
```

AST · строки 186–235

```
193 Если (UNLIKELY(InSize > Size))
195   Вызывает Reset()
196   Возвращает nullptr
199 Объявляет — uint32 NextCursor = Cursor + InSize;
202 Если (UNLIKELY(NextCursor > Size))
204   Записывает в Left значение 0
205   Записывает в Right значение Cursor
206   Записывает в Cursor значение 0
207   Записывает в NextCursor значение InSize
211 Цикл с условием — while (true)
214   Если (LIKELY(Left >= NextCursor))
216     Выходит из ближайшего цикла или switch — break;
220   Если (UNLIKELY(Left >= Right))
222     Выходит из ближайшего цикла или switch — break;
225   Объявляет — const auto* TidPacket = (const FTidPacketBase*)(Data + Left);
226   Обновляет Left операцией += с TidPacket->PacketSize
230 Объявляет — auto* TidPacket = (FTidPacketBase*)(Data + Cursor);
231 Записывает в TidPacket->PacketSize значение uint16(InSize)
233 Записывает в Cursor значение NextCursor
234 Возвращает TidPacket
```

<a id="sym-1580496"></a>

## UE::Trace::Private::Writer_TailAppend

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 243 · function

```
void UE::Trace::Private::Writer_TailAppend(uint32 ThreadId,uint8 * __restrict Data,uint32 Size)
```

AST · строки 243–313

```
245 Объявляет — FProfilerScope _(__func__);
248 Обновляет ThreadId операцией &= с FTidPacketBase::ThreadIdMask
251 Если (!GPacketRing.IsActive())
253   Возвращает Writer_SendData(ThreadId, Data, Size)
258 Если (Size > 384)
260   Объявляет — uint32 EncodeMaxSize = GetEncodeMaxSize(Size);
261   Объявляет — FTidPacketEncoded* Packet = GPacketRing.Append<FTidPacketEncoded>(EncodeMaxSize);
262   Если (Packet == nullptr)
265     Возвращает Writer_SendData(ThreadId, Data, Size)
267   Записывает в Packet->ThreadId значение uint16(ThreadId)
268   Обновляет Packet->ThreadId операцией |= с FTidPacketBase::EncodedMarker
269   Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
270     Обновляет Packet->ThreadId операцией |= с FTidPacketBase::Verification
272   Записывает в Packet->DecodedSize значение uint16(Size)
274   Объявляет — int32 EncodedSize = EncodeInstr(Data, Size, Packet->Data, EncodeMaxSize);
275   Если (EncodedSize > 0)
278     Объявляет — uint32 BackUp = EncodeMaxSize - EncodedSize;
279     Вызывает GPacketRing.BackUp(BackUp)
280     Обновляет Packet->PacketSize операцией -= с uint16(BackUp)
282     Вызывает Writer_SendDataRaw(Packet, Packet->PacketSize)
283     Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
284       Объявляет — const uint64 Serial = GPacketSerial++;
285       Вызывает Writer_SendDataRaw(&Serial, sizeof(uint64))
287     Завершает вызов без значения
289   Иначе
292     Вызывает GPacketRing.BackUp<FTidPacketEncoded>(EncodeMaxSize)
296 Объявляет — FTidPacket* Packet = GPacketRing.Append<FTidPacket>(Size);
297 Если (Packet == nullptr)
300   Возвращает Writer_SendData(ThreadId, Data, Size)
302 Записывает в Packet->ThreadId значение uint16(ThreadId)
303 Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
304   Обновляет Packet->ThreadId операцией |= с FTidPacketBase::Verification
306 Вызывает ::memcpy(Packet->Data, Data, Size)
308 Вызывает Writer_SendDataRaw(Packet, Packet->PacketSize)
309 Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
310   Объявляет — const uint64 Serial = GPacketSerial++;
311   Вызывает Writer_SendDataRaw(&Serial, sizeof(uint64))
```

<a id="sym-1580497"></a>

## UE::Trace::Private::Writer_TailOnConnect

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 316 · function

```
void UE::Trace::Private::Writer_TailOnConnect(uint32 MaxBytes)
```

AST · строки 316–330

```
318 Объявляет — FProfilerScope _(__func__);
321 Если (!GPacketRing.IsActive())
323   Завершает вызов без значения
326 Вызывает GPacketRing.IterateRanges([] (const FPacketRing::FRange& Range) { Writer_SendDataRaw(Range.Data, Range.Size); }, MaxBytes)
```

<a id="sym-1580498"></a>

## UE::Trace::Private::Writer_TailOnConnect::__anon0f11b0fb0102

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 327 · function

```
UE::Trace::Private::Writer_TailOnConnect::__anon0f11b0fb0102(const FPacketRing::FRange& Range)
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — []
328 Вызывает Writer_SendDataRaw(Range.Data, Range.Size)
```

<a id="sym-1580499"></a>

## UE::Trace::Private::Writer_InitializeTail

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 333 · function

```
void UE::Trace::Private::Writer_InitializeTail(int32 BufferSize)
```

AST · строки 333–355

```
335 Ветка препроцессора — #if defined(STRESS_PACKET_RING)
336   Объявляет — static void StressRingPacket();
337   Вызывает StressRingPacket()
340 Если (BufferSize <= 0)
342   Завершает вызов без значения
347 Объявляет — uint32 Rounding = (1 << 10) - 1;
348 Записывает в BufferSize значение (BufferSize + Rounding) & ~Rounding
349 Если (BufferSize < (128 << 10))
351   Записывает в BufferSize значение 128 << 10
354 Вызывает GPacketRing.Initialize(BufferSize)
```

<a id="sym-1580500"></a>

## UE::Trace::Private::Writer_IsTailing

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 358 · function

```
bool UE::Trace::Private::Writer_IsTailing()
```

Возвращает результат GPacketRing.IsActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает GPacketRing.IsActive()
```

<a id="sym-1580501"></a>

## UE::Trace::Private::Writer_ShutdownTail

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 364 · function

```
void UE::Trace::Private::Writer_ShutdownTail()
```

Передаёт управление GPacketRing.Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает GPacketRing.Shutdown()
```

<a id="sym-1580502"></a>

## UE::Trace::Private::StressRingPacket

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 373 · function

```
void UE::Trace::Private::StressRingPacket()
```

AST · строки 373–399

```
375 Объявляет — FPacketRing Ring;
376 Вызывает Ring.Initialize(300)
378 Объявляет — uint32 Bits = 0x0493'0493;
379 Цикл — for (int32 i = 0; i < 1024; ++i)
381   Объявляет — FTidPacket* Packet = Ring.Append<FTidPacket>((Bits & 0x1f) + 6);
382   Записывает в Packet->ThreadId значение i
384   Вызывает Ring.IterateRanges([] (const FPacketRing::FRange&) { /* nop */ })
389   Записывает в Bits значение (Bits ^ 0xa93a'93a9) * 0x0493
392 Цикл — for (int32 i = 7; i < 448; i += 67)
394   Если (auto* Packet = Ring.Append<FTidPacket>(i))
396     Записывает в Packet->ThreadId значение 0
```

<a id="sym-1580503"></a>

## UE::Trace::Private::StressRingPacket::__anon0f11b0fb0202

Source/Runtime/TraceLog/Private/Trace/Tail.cpp, строка 385 · function

```
UE::Trace::Private::StressRingPacket::__anon0f11b0fb0202(const FPacketRing::FRange&)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — []
385 Пустое тело функции.
```

<a id="sym-1580504"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 13 · prototype

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580691)

<a id="sym-1580505"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 14 · prototype

```
void UE::Trace::Private::Writer_MemoryFree(void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580692)

<a id="sym-1580506"></a>

## UE::Trace::Private::RegistryAllocateBlock

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 27 · function

```
FThreadRegistryBlock * UE::Trace::Private::RegistryAllocateBlock()
```

AST · строки 27–37

```
29 Объявляет — FThreadRegistryBlock* Block = (FThreadRegistryBlock*)Writer_MemoryAllocate(BlockAllocSize, 16);
30 Записывает в Block->Size значение BlockAllocSize - sizeof(FThreadRegistryBlock)
31 Записывает в Block->Allocated значение 0
32 Записывает в Block->Next значение nullptr
33 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
34   Вызывает AtomicAddRelaxed(&GTraceStatistics.ThreadRegistryAllocated, uint32(BlockAllocSize))
36 Возвращает Block
```

<a id="sym-1580507"></a>

## UE::Trace::Private::RegistryAllocate

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 41 · function

```
T * UE::Trace::Private::RegistryAllocate()
```

AST · строки 41–82

```
43 Объявляет — constexpr uint32 Size = sizeof(T);
44 Операция — static_assert(Size % 8 == 0);
46 Объявляет — FThreadRegistryBlock* Block;
47 Цикл с условием — while (true)
49   Записывает в Block значение (FThreadRegistryBlock*)AtomicLoadAcquire(&GRegistryBlockHead)
50   Если (Block)
53     Объявляет — uint32 Allocated = AtomicLoadRelaxed(&Block->Allocated);
54     Объявляет — const uint32 Free = Block->Size - Allocated;
55     Если (Free >= Size)
57       Объявляет — uint32 NewAllocated = Allocated + Size;
58       Если (AtomicCompareExchangeRelease(&Block->Allocated, NewAllocated, Allocated))
60         Возвращает (T*) &Block->Data[Allocated]
62       Переходит к следующей итерации — continue;
67   Если (!AtomicCompareExchangeAcquire(&GRegistryAllocLock, uint8(1u), uint8(0u)))
69     Вызывает ThreadSleep(0)
70     Переходит к следующей итерации — continue;
74   Если (AtomicLoadAcquire(&GRegistryBlockHead) == Block)
76     Объявляет — volatile FThreadRegistryBlock* NewBlock = RegistryAllocateBlock();
77     Записывает в NewBlock->Next значение AtomicLoadRelaxed(&GRegistryBlockHead)
78     Вызывает AtomicStoreRelease(&GRegistryBlockHead, NewBlock)
80   Вызывает AtomicStoreRelease(&GRegistryAllocLock, uint8(0u))
```

<a id="sym-1580508"></a>

## UE::Trace::Private::CreateThreadGroup

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 85 · function

```
FThreadGroupNode * UE::Trace::Private::CreateThreadGroup(const ANSICHAR * Name)
```

AST · строки 85–101

```
87 Объявляет — FThreadGroupNode* Group = RegistryAllocate<FThreadGroupNode>();
88 Записывает в Group->Next значение nullptr
89 Записывает в Group->ThreadInfoHead значение nullptr
91 Если (Name != nullptr)
93   Вызывает memcpy(Group->GroupName, Name, strlen(Name) + 1)
95 Иначе
97   Записывает в Group->GroupName[0] значение '\0'
100 Возвращает Group
```

<a id="sym-1580509"></a>

## UE::Trace::Private::CreateThreadInfo

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 104 · function

```
FThreadInfoNode * UE::Trace::Private::CreateThreadInfo(const ANSICHAR * Name,uint32 ThreadId,uint32 SystemId,int32 SortHint)
```

AST · строки 104–114

```
106 Объявляет — FThreadInfoNode* Thread = RegistryAllocate<FThreadInfoNode>();
107 Записывает в Thread->Next значение nullptr
108 Записывает в Thread->ThreadId значение ThreadId
109 Записывает в Thread->SystemId значение SystemId
110 Записывает в Thread->SortHint значение SortHint
111 Вызывает memcpy(Thread->Name, Name, strlen(Name) + 1)
113 Возвращает Thread
```

<a id="sym-1580510"></a>

## UE::Trace::Private::Writer_AddThreadGroupBegin

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 117 · function

```
bool UE::Trace::Private::Writer_AddThreadGroupBegin(const ANSICHAR * Name)
```

AST · строки 117–153

```
119 Объявляет — volatile FThreadGroupNode* CurrentGroup = AtomicLoadAcquire(&GCurrentGroup);
120 Если (CurrentGroup != nullptr && !strcmp((const ANSICHAR*)CurrentGroup->GroupName, Name))
124   Возвращает false
127 Объявляет — volatile FThreadGroupNode* NewGroup = CreateThreadGroup(Name);
128 Цикл с условием — while (true)
130   Объявляет — volatile FThreadGroupNode* CurrentTail = AtomicLoadAcquire(&GGroupsTail);
131   Если (CurrentTail == nullptr)
134     Если (AtomicCompareExchangeRelease(&GGroupsHead, NewGroup, (volatile FThreadGroupNode*)nullptr))
136       Вызывает AtomicStoreRelease(&GGroupsTail, NewGroup)
137       Выходит из ближайшего цикла или switch — break;
140   Иначе
142     Если (AtomicCompareExchangeRelease(&CurrentTail->Next, NewGroup, (volatile FThreadGroupNode*)nullptr))
144       Вызывает AtomicStoreRelease(&GGroupsTail, NewGroup)
145       Выходит из ближайшего цикла или switch — break;
151 Вызывает AtomicStoreRelease(&GCurrentGroup, NewGroup)
152 Возвращает true
```

<a id="sym-1580511"></a>

## UE::Trace::Private::Writer_AddThreadGroupEnd

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 156 · function

```
void UE::Trace::Private::Writer_AddThreadGroupEnd()
```

AST · строки 156–159

```
158 Вызывает AtomicStoreRelease(&GCurrentGroup, (volatile FThreadGroupNode*)nullptr)
```

<a id="sym-1580512"></a>

## UE::Trace::Private::Writer_AddThreadInfo

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 162 · function

```
const ANSICHAR * UE::Trace::Private::Writer_AddThreadInfo(uint32 ThreadId,uint32 SystemId,int32 SortHint,const ANSICHAR * Name)
```

AST · строки 162–201

```
164 Объявляет — volatile FThreadInfoNode* NewThread = CreateThreadInfo(Name, ThreadId, SystemId, SortHint);
166 Объявляет — volatile FThreadGroupNode* CurrentGroup = AtomicLoadAcquire(&GCurrentGroup);
167 Если (CurrentGroup == nullptr)
170   Цикл с условием — while (true)
172     Объявляет — volatile FThreadInfoNode* CurrentTail = AtomicLoadAcquire(&GUngroupedThreadsTail);
173     Если (CurrentTail == nullptr)
176       Если (AtomicCompareExchangeRelease(&GUngroupedThreadsHead, NewThread, (volatile FThreadInfoNode*)nullptr))
178         Вызывает AtomicStoreRelease(&GUngroupedThreadsTail, NewThread)
179         Возвращает nullptr
182     Иначе
184       Если (AtomicCompareExchangeRelease(&CurrentTail->Next, NewThread, (volatile FThreadInfoNode*)nullptr))
186         Вызывает AtomicStoreRelease(&GUngroupedThreadsTail, NewThread)
187         Возвращает nullptr
193 Объявляет — volatile FThreadInfoNode* CurrentThread;
194 Тело цикла — do
196   Записывает в CurrentThread значение AtomicLoadRelaxed(&CurrentGroup->ThreadInfoHead)
197   Вызывает AtomicStoreRelaxed(&NewThread->Next, CurrentThread)
194 Условие продолжения — (!AtomicCompareExchangeRelease(&CurrentGroup->ThreadInfoHead, NewThread, CurrentThread))
200 Возвращает (const ANSICHAR*)CurrentGroup->GroupName
```

<a id="sym-1580513"></a>

## UE::Trace::Private::Writer_EnumerateThreadGroups

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 204 · function

```
void UE::Trace::Private::Writer_EnumerateThreadGroups(FThreadGroupCallback Callback)
```

AST · строки 204–210

```
206 Цикл — for (volatile FThreadGroupNode* Group = AtomicLoadAcquire(&GGroupsHead); Group != nullptr; Group = AtomicLoadRelaxed(&Group->Next))
208   Вызывает Callback(Group)
```

<a id="sym-1580514"></a>

## UE::Trace::Private::Writer_EnumerateUngroupedThreads

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 213 · function

```
void UE::Trace::Private::Writer_EnumerateUngroupedThreads(FThreadInfoCallback Callback)
```

AST · строки 213–219

```
215 Цикл — for (volatile FThreadInfoNode* UngroupedThread = AtomicLoadAcquire(&GUngroupedThreadsHead); UngroupedThread != nullptr; UngroupedThread = AtomicLoadRelaxed(&UngroupedThread->Next))
217   Вызывает Callback(UngroupedThread)
```

<a id="sym-1580515"></a>

## UE::Trace::Private::Writer_GetCurrentGroup

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.cpp, строка 222 · function

```
FThreadGroupNode * UE::Trace::Private::Writer_GetCurrentGroup()
```

AST · строки 222–225

```
224 Возвращает (FThreadGroupNode*)AtomicLoadAcquire(&GCurrentGroup)
```

<a id="sym-1580516"></a>

## UE::Trace::Private::Writer_AddThreadGroupBegin

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.h, строка 54 · prototype

```
bool UE::Trace::Private::Writer_AddThreadGroupBegin(const ANSICHAR * Name)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580510)

Комментарий исходника

```
Closes the current thread group and appends a new group to a linked list of groups.

@param Name ANSI string name of the group (max 95 chars + null terminator).
```

<a id="sym-1580517"></a>

## UE::Trace::Private::Writer_AddThreadGroupEnd

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.h, строка 58 · prototype

```
void UE::Trace::Private::Writer_AddThreadGroupEnd()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580511)

Комментарий исходника

```
Closes the current thread group.
```

<a id="sym-1580518"></a>

## UE::Trace::Private::Writer_AddThreadInfo

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.h, строка 67 · prototype

```
const ANSICHAR * UE::Trace::Private::Writer_AddThreadInfo(uint32 ThreadId,uint32 SystemId,int32 SortHint,const ANSICHAR * Name)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580512)

Комментарий исходника

```
Adds thread information to the current thread group.

@param ThreadId Trace thread identifier.
@param SystemId Operating system thread ID.
@param SortHint Hint for sorting threads in analysis (-1 for default).
@param Name ANSI string name of the thread (max 95 chars + null terminator).
```

<a id="sym-1580519"></a>

## UE::Trace::Private::Writer_EnumerateThreadGroups

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.h, строка 73 · prototype

```
void UE::Trace::Private::Writer_EnumerateThreadGroups(FThreadGroupCallback Callback)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580513)

Комментарий исходника

```
Enumerates over the linked list of thread groups.

@param Callback Pointer to the thread group node.
```

<a id="sym-1580520"></a>

## UE::Trace::Private::Writer_EnumerateUngroupedThreads

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.h, строка 79 · prototype

```
void UE::Trace::Private::Writer_EnumerateUngroupedThreads(FThreadInfoCallback Callback)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580514)

Комментарий исходника

```
Enumerates over the linked list of ungrouped threads.

@param Callback Pointer to the thread node.
```

<a id="sym-1580521"></a>

## UE::Trace::Private::Writer_GetCurrentGroup

Source/Runtime/TraceLog/Private/Trace/ThreadRegistry.h, строка 83 · prototype

```
FThreadGroupNode * UE::Trace::Private::Writer_GetCurrentGroup()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580515)

Комментарий исходника

```
@returns the currently focused thread group
```

<a id="sym-1580522"></a>

## UE::Trace::Private::Writer_TailAppend

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 21 · prototype

```
void UE::Trace::Private::Writer_TailAppend(uint32,uint8 * __restrict,uint32)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 214](symbols-1581.md#sym-1580536)

<a id="sym-1580523"></a>

## UE::Trace::Private::Writer_AllocateBlockFromPool

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 22 · prototype

```
FWriteBuffer * UE::Trace::Private::Writer_AllocateBlockFromPool()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580039)

<a id="sym-1580524"></a>

## UE::Trace::Private::Writer_GetThreadId

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 23 · prototype

```
uint32 UE::Trace::Private::Writer_GetThreadId()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1581.md#sym-1580684) · [вариант 2](symbols-1581.md#sym-1580686)

<a id="sym-1580525"></a>

## UE::Trace::Private::Writer_FreeBlockListToPool

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 24 · prototype

```
void UE::Trace::Private::Writer_FreeBlockListToPool(FWriteBuffer *,FWriteBuffer *)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580041)

<a id="sym-1580526"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 25 · prototype

```
void UE::Trace::Private::Writer_MemoryFree(void * Address,uint32 Size)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580692)

<a id="sym-1580527"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 26 · prototype

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580691)

<a id="sym-1580528"></a>

## UE::Trace::Private::Writer_SendData

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 27 · prototype

```
void UE::Trace::Private::Writer_SendData(uint32,uint8 * __restrict,uint32)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 131](symbols-1581.md#sym-1580204) · [строка 185](symbols-1581.md#sym-1580205) · [строка 253](symbols-1581.md#sym-1580496) · [строка 422](symbols-1581.md#sym-1580541)

<a id="sym-1580529"></a>

## UE::Trace::Private::Writer_NextBuffer

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 28 · prototype

```
FWriteBuffer * UE::Trace::Private::Writer_NextBuffer(FWriteBuffer * CurrentBuffer)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580534)

<a id="sym-1580530"></a>

## UE::Trace::Private::Writer_GetBuffer

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 58 · function

```
FWriteBuffer * UE::Trace::Private::Writer_GetBuffer()
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED
#if !IS_MONOLITHIC
```

Границы Ctags · строки 58–63

```
62 Возвращает GTlsState.WriteBuffer
```

<a id="sym-1580531"></a>

## UE::Trace::Private::Writer_OnConnectActivate

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 67 · function

```
bool UE::Trace::Private::Writer_OnConnectActivate(FTlsState & OutPrevState)
```

AST · строки 67–78

```
69 Объявляет — FWriteBuffer* OnConnectBuffer = FOnConnectRedirectScope::GetBuffer();
70 Если (OnConnectBuffer == nullptr)
72   Возвращает false
74 Записывает в OutPrevState значение GTlsState
75 Записывает в GTlsState.WriteBuffer значение OnConnectBuffer
76 Записывает в GTlsState.NextBufferFn значение &FOnConnectRedirectScope::NextBuffer
77 Возвращает true
```

<a id="sym-1580532"></a>

## UE::Trace::Private::Writer_OnConnectDeactivate

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 81 · function

```
void UE::Trace::Private::Writer_OnConnectDeactivate(const FTlsState & PrevState)
```

Выполняет присваивание GTlsState из PrevState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в GTlsState значение PrevState
```

<a id="sym-1580533"></a>

## UE::Trace::Private::Writer_NextBufferInternal

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 87 · function

```
FWriteBuffer * UE::Trace::Private::Writer_NextBufferInternal(FWriteBuffer * CurrentBuffer)
```

AST · строки 87–163

```
93 Объявляет — TBoundedRedirectScope<2048> TraceData;
95 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
96   Если (CurrentBuffer->ThreadId == decltype(TraceData)::ActiveRedirection)
102     Вызывает UE_TRACE_MESSAGE(WriterError, "Redirect buffer full, trace will be corrupt!")
103     Вызывает PLATFORM_BREAK()
107 Объявляет — FWriteBuffer* NextBuffer = Writer_AllocateBlockFromPool();
108 Вызывает NextBuffer->SetCursor((uint8*)NextBuffer - NextBuffer->Size)
109 Записывает в NextBuffer->Reaped значение NextBuffer->ReadCursor()
110 Записывает в NextBuffer->EtxOffset значение 0 - int32(sizeof(FWriteBuffer))
111 Вызывает AtomicStoreRelaxed(&(NextBuffer->NextBuffer), (FWriteBuffer*)nullptr)
114 Если (uint32 RedirectSize = TraceData.GetSize())
116   Вызывает memcpy(NextBuffer->ReadCursor(), TraceData.GetData(), RedirectSize)
117   Вызывает NextBuffer->MoveCursor((uint16)RedirectSize)
120 Вызывает TraceData.Abandon()
122 Записывает в GTlsState.WriteBuffer значение NextBuffer
124 Записывает в NextBuffer->Committed значение NextBuffer->ReadCursor()
126 Если (CurrentBuffer == &GNullWriteBuffer)
128   Записывает в NextBuffer->ThreadId значение uint16(Writer_GetThreadId())
129   Записывает в NextBuffer->PrevTimestamp значение TimeGetTimestamp()
131   Операция — UE_TRACE_MINIMAL_LOG($Trace, ThreadTiming, TraceLogChannel) << ThreadTiming.BaseTimestamp(NextBuffer->PrevTimestamp - GStartCycle)
135   Цикл — for (;; PlatformYield())
137     Записывает в NextBuffer->NextThread значение AtomicLoadRelaxed(&GNewThreadList)
138     Если (AtomicCompareExchangeRelease(&GNewThreadList, NextBuffer, NextBuffer->NextThread))
140       Выходит из ближайшего цикла или switch — break;
144 Иначе
146   Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
149     Объявляет — const uint64 Used = CurrentBuffer->ReadCursor() - ((uint8*)CurrentBuffer - CurrentBuffer->Size);
150     Вызывает AtomicAddRelaxed(&GTraceStatistics.BytesEmitted, Used)
153   Записывает в NextBuffer->ThreadId значение CurrentBuffer->ThreadId
154   Записывает в NextBuffer->PrevTimestamp значение CurrentBuffer->PrevTimestamp
155   Вызывает AtomicStoreRelease(&(CurrentBuffer->NextBuffer), NextBuffer)
158   Объявляет — int32 EtxOffset = int32(PTRINT((uint8*)(CurrentBuffer) - CurrentBuffer->ReadCursor()));
159   Вызывает AtomicStoreRelease(&(CurrentBuffer->EtxOffset), EtxOffset)
162 Возвращает NextBuffer
```

<a id="sym-1580534"></a>

## UE::Trace::Private::Writer_NextBuffer

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 166 · function

```
FWriteBuffer * UE::Trace::Private::Writer_NextBuffer(FWriteBuffer * CurrentBuffer)
```

Границы Ctags · строки 166–175

```
170 Если (GTlsState.NextBufferFn)
172   Возвращает GTlsState.NextBufferFn(CurrentBuffer)
174 Возвращает Writer_NextBufferInternal(CurrentBuffer)
```

<a id="sym-1580535"></a>

## UE::Trace::Private::Writer_ReallocateThreadBufferArray

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 178 · function

```
void UE::Trace::Private::Writer_ReallocateThreadBufferArray(uint32 NewArrayCapacity)
```

AST · строки 178–200

```
180 Объявляет — FProfilerScope _(__func__);
182 Объявляет — uint32 NewSize = NewArrayCapacity * sizeof(FThreadBuffer);
183 Объявляет — FThreadBuffer* NewArray = static_cast<FThreadBuffer*>(Writer_MemoryAllocate(NewSize, 16));
184 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
185   Вызывает AtomicAddRelaxed(&GTraceStatistics.FixedBufferAllocated, NewSize)
188 Если (GThreadBufferArrayCapacity > 0)
190   Объявляет — const uint32 OldSize = GThreadBufferArrayCapacity * sizeof(FThreadBuffer);
191   Вызывает memcpy(NewArray, GThreadBufferArray, OldSize)
192   Вызывает Writer_MemoryFree(GThreadBufferArray, OldSize)
193   Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
194     Вызывает AtomicSubRelaxed(&GTraceStatistics.FixedBufferAllocated, OldSize)
198 Записывает в GThreadBufferArray значение NewArray
199 Записывает в GThreadBufferArrayCapacity значение NewArrayCapacity
```

<a id="sym-1580536"></a>

## UE::Trace::Private::Writer_DrainBuffer

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 203 · function

```
bool UE::Trace::Private::Writer_DrainBuffer(uint32 ThreadId,FWriteBuffer * Buffer)
```

AST · строки 203–221

```
205 Объявляет — uint8* Committed = AtomicLoadAcquire((uint8**)&Buffer->Committed);
208 Если (uint32 SizeToReap = uint32(Committed - Buffer->Reaped))
210   Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
211     Вызывает FPlatformAtomics::AtomicStore_Relaxed((int64*)&GTraceStatistics.BytesTraced, FPlatformAtomics::AtomicRead_Relaxed((int64*)&GTraceStatistics.BytesTraced) + SizeToReap)
214   Вызывает Writer_TailAppend(ThreadId, Buffer->Reaped, SizeToReap)
215   Записывает в Buffer->Reaped значение Committed
219 Объявляет — int32 EtxOffset = AtomicLoadAcquire(&Buffer->EtxOffset);
220 Возвращает ((uint8*)Buffer - EtxOffset) > Committed
```

<a id="sym-1580537"></a>

## UE::Trace::Private::Writer_DrainBuffers

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 224 · function

```
void UE::Trace::Private::Writer_DrainBuffers()
```

AST · строки 224–334

```
226 Объявляет — FProfilerScope _(__func__);
228 Операция — struct FRetireList { FWriteBuffer* __restrict Head = nullptr; FWriteBuffer* __restrict Tail = nullptr; void Insert(FWriteBuffer* __restrict Buffer) { AtomicStoreRelaxed(&(Buffer->NextBuffer), Head); Head = Buffer; Tail = (Tail != nullptr) ? Tail : Head; } }
242 Объявляет — FWriteBuffer* __restrict NewThreadList = AtomicExchangeAcquire(&GNewThreadList, (FWriteBuffer*)nullptr);
246 Объявляет — FWriteBuffer* __restrict NewThreadCursor = NewThreadList;
247 Записывает в NewThreadList значение nullptr
248 Цикл с условием — while (NewThreadCursor != nullptr)
250   Объявляет — FWriteBuffer* __restrict NextThread = NewThreadCursor->NextThread;
252   Записывает в NewThreadCursor->NextThread значение NewThreadList
253   Записывает в NewThreadList значение NewThreadCursor
255   Записывает в NewThreadCursor значение NextThread
258 Объявляет — FRetireList RetireList;
259 Объявляет — uint32 RetiredCount = 0;
261 Объявляет — FWriteBuffer* __restrict ActiveThreadList = GActiveThreadList;
262 Записывает в GActiveThreadList значение nullptr
268 Объявляет — uint32 ThreadCount = 0;
269 Перебор — for (FWriteBuffer* __restrict Buffer : { ActiveThreadList, NewThreadList })
272   Цикл — for (FWriteBuffer* __restrict NextThread; Buffer != nullptr; Buffer = NextThread)
274     Записывает в NextThread значение Buffer->NextThread
276     Если (ThreadCount >= GThreadBufferArrayCapacity)
278       Объявляет — uint32 NewArrayCapacity = (GThreadBufferArrayCapacity == 0) ? 256 : GThreadBufferArrayCapacity << 1;
279       Вызывает Writer_ReallocateThreadBufferArray(NewArrayCapacity)
283     Объявляет — uint32 NumBuffers = 1;
284     Цикл — for (FWriteBuffer* __restrict CrtBuffer = Buffer; CrtBuffer != nullptr; ++NumBuffers)
286       Записывает в CrtBuffer значение AtomicLoadAcquire(&(CrtBuffer->NextBuffer))
288     Записывает в GThreadBufferArray[ThreadCount].FirstBuffer значение Buffer
289     Записывает в GThreadBufferArray[ThreadCount].DrainBufferLimit значение NumBuffers
290     Операция — ++ThreadCount
295 Цикл — for (uint32 ThreadIndex = 0; ThreadIndex < ThreadCount; ++ThreadIndex)
297   Объявляет — FWriteBuffer* __restrict Buffer = GThreadBufferArray[ThreadIndex].FirstBuffer;
298   Объявляет — uint32 ThreadId = Buffer->ThreadId;
299   Объявляет — uint32 DrainBufferLimit = GThreadBufferArray[ThreadIndex].DrainBufferLimit;
302   Цикл — for (FWriteBuffer* __restrict NextBuffer; Buffer != nullptr; Buffer = NextBuffer)
304     Если (--DrainBufferLimit == 0)
307       Выходит из ближайшего цикла или switch — break;
310     Если (Writer_DrainBuffer(ThreadId, Buffer))
312       Выходит из ближайшего цикла или switch — break;
316     Записывает в NextBuffer значение AtomicLoadAcquire(&(Buffer->NextBuffer))
317     Вызывает RetireList.Insert(Buffer)
318     Операция — ++RetiredCount
321   Если (Buffer != nullptr)
323     Записывает в Buffer->NextThread значение GActiveThreadList
324     Записывает в GActiveThreadList значение Buffer
329 Если (RetireList.Head != nullptr)
331   Вызывает Writer_FreeBlockListToPool(RetireList.Head, RetireList.Tail)
332   Вызывает AtomicAddRelaxed(&GTraceStatistics.BlockPoolFreeBlocks, RetiredCount)
```

<a id="sym-1580538"></a>

## UE::Trace::Private::Writer_DrainBuffers::FRetireList::Insert

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 233 · function

```
void UE::Trace::Private::Writer_DrainBuffers::FRetireList::Insert(FWriteBuffer * __restrict Buffer)
```

AST · строки 233–238

```
235 Вызывает AtomicStoreRelaxed(&(Buffer->NextBuffer), Head)
236 Записывает в Head значение Buffer
237 Записывает в Tail значение (Tail != nullptr) ? Tail : Head
```

<a id="sym-1580539"></a>

## UE::Trace::Private::Writer_DrainLocalBuffers

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 337 · function

```
void UE::Trace::Private::Writer_DrainLocalBuffers()
```

AST · строки 337–406

```
339 Если (GTlsState.WriteBuffer == &GNullWriteBuffer)
341   Завершает вызов без значения
344 Объявляет — const uint32 LocalThreadId = GTlsState.WriteBuffer->ThreadId;
346 Операция — struct FRetireList { FWriteBuffer* __restrict Head = nullptr; FWriteBuffer* __restrict Tail = nullptr; void Insert(FWriteBuffer* __restrict Buffer) { AtomicStoreRelaxed(&(Buffer->NextBuffer), Head); Head = Buffer; Tail = (Tail != nullptr) ? Tail : Head; } }
359 Объявляет — FRetireList RetireList;
360 Объявляет — uint32 RetiredCount = 0;
362 Объявляет — FWriteBuffer* __restrict ActiveThreadList = GActiveThreadList;
363 Записывает в GActiveThreadList значение nullptr
366 Объявляет — FWriteBuffer* __restrict Buffer = ActiveThreadList;
367 Объявляет — FWriteBuffer* __restrict NextThread;
370 Цикл — for (; Buffer != nullptr; Buffer = NextThread)
372   Записывает в NextThread значение Buffer->NextThread
373   Объявляет — uint32 ThreadId = Buffer->ThreadId;
375   Если (ThreadId == LocalThreadId)
378     Цикл — for (FWriteBuffer* __restrict NextBuffer; Buffer != nullptr; Buffer = NextBuffer)
380       Если (Writer_DrainBuffer(ThreadId, Buffer))
382         Выходит из ближайшего цикла или switch — break;
386       Записывает в NextBuffer значение AtomicLoadAcquire(&(Buffer->NextBuffer))
387       Вызывает RetireList.Insert(Buffer)
388       Операция — ++RetiredCount
392   Если (Buffer != nullptr)
394     Записывает в Buffer->NextThread значение GActiveThreadList
395     Записывает в GActiveThreadList значение Buffer
401 Если (RetireList.Head != nullptr)
403   Вызывает Writer_FreeBlockListToPool(RetireList.Head, RetireList.Tail)
404   Вызывает AtomicAddRelaxed(&GTraceStatistics.BlockPoolFreeBlocks, RetiredCount)
```

<a id="sym-1580540"></a>

## UE::Trace::Private::Writer_DrainLocalBuffers::FRetireList::Insert

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 351 · function

```
void UE::Trace::Private::Writer_DrainLocalBuffers::FRetireList::Insert(FWriteBuffer * __restrict Buffer)
```

AST · строки 351–356

```
353 Вызывает AtomicStoreRelaxed(&(Buffer->NextBuffer), Head)
354 Записывает в Head значение Buffer
355 Записывает в Tail значение (Tail != nullptr) ? Tail : Head
```

<a id="sym-1580541"></a>

## UE::Trace::Private::Writer_DrainBufferList

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 409 · function

```
void UE::Trace::Private::Writer_DrainBufferList(uint32 ThreadId,FWriteBuffer * List)
```

AST · строки 409–426

```
411 Объявляет — FWriteBuffer* Buffer = List;
412 Тело цикла — do
413   Объявляет — uint8 *Committed = AtomicLoadAcquire((uint8 **)&Buffer->Committed);
416   Если (uint32 SizeToReap = uint32(Committed - Buffer->Reaped))
418     Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
419       Вызывает AtomicAddRelaxed(&GTraceStatistics.BytesTraced, uint64(SizeToReap))
422     Вызывает Writer_SendData(ThreadId, Buffer->Reaped, SizeToReap)
423     Записывает в Buffer->Reaped значение Committed
412 Условие продолжения — ((Buffer = Buffer->NextBuffer))
```

<a id="sym-1580542"></a>

## UE::Trace::Private::Writer_EndThreadBuffer

Source/Runtime/TraceLog/Private/Trace/TlsBuffer.cpp, строка 429 · function

```
void UE::Trace::Private::Writer_EndThreadBuffer()
```

AST · строки 429–439

```
431 Если (GTlsState.WriteBuffer == &GNullWriteBuffer)
433   Завершает вызов без значения
436 Объявляет — const PTRINT CurrentCursor = (PTRINT)GTlsState.WriteBuffer->ReadCursor();
437 Объявляет — int32 EtxOffset = int32(PTRINT((uint8*)GTlsState.WriteBuffer - CurrentCursor));
438 Вызывает AtomicStoreRelease(&(GTlsState.WriteBuffer->EtxOffset), EtxOffset)
```

<a id="sym-1580543"></a>

## UE::Trace::FThreadEventsRegistrator::FThreadEventsRegistrator

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 37 · function

```
UE::Trace::FThreadEventsRegistrator::FThreadEventsRegistrator()
```

AST · строки 37–42

```
39 Вызывает F$TraceThreadInfoFields::GetUid()
40 Вызывает F$TraceThreadGroupBeginFields::GetUid()
41 Вызывает F$TraceThreadGroupEndFields::GetUid()
```

<a id="sym-1580544"></a>

## UE::Trace::Private::Message_SetCallback

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 52 · prototype

```
void UE::Trace::Private::Message_SetCallback(OnMessageFunc * Callback)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580356)

<a id="sym-1580545"></a>

## UE::Trace::Private::Writer_SetUpdateCallback

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 53 · prototype

```
void UE::Trace::Private::Writer_SetUpdateCallback(OnUpdateFunc * Callback)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580713)

<a id="sym-1580546"></a>

## UE::Trace::Private::Writer_MemorySetHooks

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 54 · prototype

```
void UE::Trace::Private::Writer_MemorySetHooks(AllocFunc,FreeFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580547"></a>

## UE::Trace::Private::Writer_Initialize

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 55 · prototype

```
void UE::Trace::Private::Writer_Initialize(const FInitializeDesc &)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580724)

<a id="sym-1580548"></a>

## UE::Trace::Private::Writer_WorkerCreate

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 56 · prototype

```
void UE::Trace::Private::Writer_WorkerCreate()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580717)

<a id="sym-1580549"></a>

## UE::Trace::Private::Writer_UnsetBlockPoolLimit

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 57 · prototype

```
void UE::Trace::Private::Writer_UnsetBlockPoolLimit()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580035)

<a id="sym-1580550"></a>

## UE::Trace::Private::Writer_Shutdown

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 58 · prototype

```
void UE::Trace::Private::Writer_Shutdown()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580725)

<a id="sym-1580551"></a>

## UE::Trace::Private::Writer_Update

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 59 · prototype

```
void UE::Trace::Private::Writer_Update()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580726)

<a id="sym-1580552"></a>

## UE::Trace::Private::Writer_SendTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 60 · prototype

```
bool UE::Trace::Private::Writer_SendTo(const ANSICHAR *,uint32,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580730)

<a id="sym-1580553"></a>

## UE::Trace::Private::Writer_WriteTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 61 · prototype

```
bool UE::Trace::Private::Writer_WriteTo(const ANSICHAR *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580731)

<a id="sym-1580554"></a>

## UE::Trace::Private::Writer_RelayTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 62 · prototype

```
bool UE::Trace::Private::Writer_RelayTo(UPTRINT,IoWriteFunc,IoCloseFunc,uint16)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580732)

<a id="sym-1580555"></a>

## UE::Trace::Private::Writer_WriteSnapshotTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 63 · prototype

```
bool UE::Trace::Private::Writer_WriteSnapshotTo(const ANSICHAR *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580741)

<a id="sym-1580556"></a>

## UE::Trace::Private::Writer_SendSnapshotTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 64 · prototype

```
bool UE::Trace::Private::Writer_SendSnapshotTo(const ANSICHAR *,uint32,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580742)

<a id="sym-1580557"></a>

## UE::Trace::Private::Writer_IsTracing

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 65 · prototype

```
bool UE::Trace::Private::Writer_IsTracing()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580743)

<a id="sym-1580558"></a>

## UE::Trace::Private::Writer_IsTracingTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 66 · prototype

```
bool UE::Trace::Private::Writer_IsTracingTo(uint32 (& OutSessionGuid)[4],uint32 (& OutTraceGuid)[4])
```

[Разбор связанной реализации](symbols-1581.md#sym-1580744)

<a id="sym-1580559"></a>

## UE::Trace::Private::Writer_IsTailing

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 67 · prototype

```
bool UE::Trace::Private::Writer_IsTailing()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580500)

<a id="sym-1580560"></a>

## UE::Trace::Private::Writer_Stop

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 68 · prototype

```
bool UE::Trace::Private::Writer_Stop()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580745)

<a id="sym-1580561"></a>

## UE::Trace::Private::Writer_GetThreadId

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 69 · prototype

```
uint32 UE::Trace::Private::Writer_GetThreadId()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1581.md#sym-1580684) · [вариант 2](symbols-1581.md#sym-1580686)

<a id="sym-1580562"></a>

## UE::Trace::Private::Writer_Panic

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 70 · prototype

```
void UE::Trace::Private::Writer_Panic()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580746)

<a id="sym-1580563"></a>

## UE::Trace::Private::UE_TRACE_MINIMAL_EVENT_BEGIN

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 74 · function

```
UE::Trace::Private::UE_TRACE_MINIMAL_EVENT_BEGIN($Trace,TraceStall)
```

Границы Ctags · строки 74–84

```
81 Операция — UE_TRACE_MINIMAL_LOG($Trace, TraceStall, true) << TraceStall.StartCycle(Start) << TraceStall.EndCycle(End)
```

<a id="sym-1580564"></a>

## UE::Trace::Private::Writer_LogThreadInfo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 86 · function

```
void UE::Trace::Private::Writer_LogThreadInfo(uint32 ThreadId,uint32 SystemId,int32 SortHint,const ANSICHAR * Name,uint32 NameLen)
```

AST · строки 86–93

```
88 Операция — UE_TRACE_MINIMAL_LOG($Trace, ThreadInfo, TraceLogChannel) << ThreadInfo.ThreadId(ThreadId) << ThreadInfo.SystemId(SystemId) << ThreadInfo.SortHint(SortHint) << ThreadInfo.Name(Name, NameLen)
```

<a id="sym-1580565"></a>

## UE::Trace::Private::Writer_LogThreadGroupBegin

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 95 · function

```
void UE::Trace::Private::Writer_LogThreadGroupBegin(const ANSICHAR * GroupName,uint32 NameLen)
```

AST · строки 95–99

```
97 Операция — UE_TRACE_MINIMAL_LOG($Trace, ThreadGroupBegin, TraceLogChannel) << ThreadGroupBegin.Name(GroupName, NameLen)
```

<a id="sym-1580566"></a>

## UE::Trace::Private::Writer_LogThreadGroupEnd

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 101 · function

```
void UE::Trace::Private::Writer_LogThreadGroupEnd()
```

Передаёт управление UE_TRACE_MINIMAL_LOG с аргументами $Trace, ThreadGroupEnd, TraceLogChannel. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает UE_TRACE_MINIMAL_LOG($Trace, ThreadGroupEnd, TraceLogChannel)
```

<a id="sym-1580567"></a>

## UE::Trace::ToAnsiCheap

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 112 · function

```
uint32 UE::Trace::ToAnsiCheap(ANSICHAR (& Dest)[DestSize],const SRC_TYPE * Src)
```

AST · строки 112–125

```
114 Объявляет — const SRC_TYPE* Cursor = Src;
115 Перебор — for (ANSICHAR& Out : Dest)
117   Записывает в Out значение ANSICHAR(*Cursor++ & 0x7f)
118   Если (Out == '\0')
120     Выходит из ближайшего цикла или switch — break;
123 Записывает в Dest[DestSize - 1] значение '\0'
124 Возвращает uint32(UPTRINT(Cursor - Src))
```

<a id="sym-1580568"></a>

## UE::Trace::SetMemoryHooks

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 128 · function

```
void UE::Trace::SetMemoryHooks(AllocFunc Alloc,FreeFunc Free)
```

Передаёт управление Private::Writer_MemorySetHooks с аргументами Alloc, Free. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает Private::Writer_MemorySetHooks(Alloc, Free)
```

<a id="sym-1580569"></a>

## UE::Trace::SetMessageCallback

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 134 · function

```
void UE::Trace::SetMessageCallback(OnMessageFunc * MessageFunc)
```

Передаёт управление Private::Message_SetCallback с аргументами MessageFunc. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает Private::Message_SetCallback(MessageFunc)
```

<a id="sym-1580570"></a>

## UE::Trace::SetUpdateCallback

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 140 · function

```
void UE::Trace::SetUpdateCallback(OnUpdateFunc * UpdateFunc)
```

Передаёт управление Private::Writer_SetUpdateCallback с аргументами UpdateFunc. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает Private::Writer_SetUpdateCallback(UpdateFunc)
```

<a id="sym-1580571"></a>

## UE::Trace::Initialize

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 146 · function

```
void UE::Trace::Initialize(const FInitializeDesc & Desc)
```

AST · строки 146–150

```
148 Вызывает Private::Writer_Initialize(Desc)
149 Вызывает FChannel::Initialize()
```

<a id="sym-1580572"></a>

## UE::Trace::Exit

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 153 · function

```
void UE::Trace::Exit()
```

Передаёт управление Private::Writer_UnsetBlockPoolLimit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает Private::Writer_UnsetBlockPoolLimit()
```

<a id="sym-1580573"></a>

## UE::Trace::Shutdown

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 159 · function

```
void UE::Trace::Shutdown()
```

Передаёт управление Private::Writer_Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает Private::Writer_Shutdown()
```

<a id="sym-1580574"></a>

## UE::Trace::Panic

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 165 · function

```
void UE::Trace::Panic()
```

AST · строки 165–172

```
167 Объявляет — static bool bHasPanicked = []() { FChannel::PanicDisableAll(); Private::Writer_Panic(); return true; }();
```

<a id="sym-1580575"></a>

## UE::Trace::Panic::__anon289c9c600102

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 167 · function

```
UE::Trace::Panic::__anon289c9c600102()
```

Лямбда AST · строки 167–171

```
167 Захват лямбды — []
168 Вызывает FChannel::PanicDisableAll()
169 Вызывает Private::Writer_Panic()
170 Возвращает true
```

<a id="sym-1580576"></a>

## UE::Trace::Update

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 175 · function

```
void UE::Trace::Update()
```

Передаёт управление Private::Writer_Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает Private::Writer_Update()
```

<a id="sym-1580577"></a>

## UE::Trace::GetStatistics

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 181 · function

```
void UE::Trace::GetStatistics(FStatistics & Out)
```

AST · строки 181–196

```
183 Записывает в Out.BytesSent значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.BytesSent)
184 Записывает в Out.BytesTraced значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.BytesTraced)
185 Записывает в Out.BytesEmitted значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.BytesEmitted)
186 Записывает в Out.MemoryUsed значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.MemoryUsed)
187 Записывает в Out.BlockPoolAllocated значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.BlockPoolAllocated)
188 Записывает в Out.BlockPoolFreeBlocks значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.BlockPoolFreeBlocks)
189 Записывает в Out.BlockPoolAllocatedBlocks значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.BlockPoolAllocatedBlocks)
190 Записывает в Out.SharedBufferAllocated значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.SharedBufferAllocated)
191 Записывает в Out.FixedBufferAllocated значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.FixedBufferAllocated)
192 Записывает в Out.CacheAllocated значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.CacheAllocated)
193 Записывает в Out.CacheUsed значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.CacheUsed)
194 Записывает в Out.CacheWaste значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.CacheWaste)
195 Записывает в Out.ThreadRegistryAllocated значение Private::AtomicLoadRelaxed(&Private::GTraceStatistics.ThreadRegistryAllocated)
```

<a id="sym-1580578"></a>

## UE::Trace::SendTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 199 · function

```
bool UE::Trace::SendTo(const TCHAR * InHost,uint32 Port,uint16 Flags)
```

AST · строки 199–204

```
201 Объявляет — char Host[256];
202 Вызывает ToAnsiCheap(Host, InHost)
203 Возвращает Private::Writer_SendTo(Host, Flags, Port)
```

<a id="sym-1580579"></a>

## UE::Trace::WriteTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 207 · function

```
bool UE::Trace::WriteTo(const TCHAR * InPath,uint16 Flags)
```

AST · строки 207–212

```
209 Объявляет — char Path[512];
210 Вызывает ToAnsiCheap(Path, InPath)
211 Возвращает Private::Writer_WriteTo(Path, Flags)
```

<a id="sym-1580580"></a>

## UE::Trace::RelayTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 215 · function

```
bool UE::Trace::RelayTo(UPTRINT InHandle,IoWriteFunc WriteFunc,IoCloseFunc CloseFunc,uint16 Flags)
```

Возвращает результат Private::Writer_RelayTo с аргументами InHandle, WriteFunc, CloseFunc, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает Private::Writer_RelayTo(InHandle, WriteFunc, CloseFunc, Flags)
```

<a id="sym-1580581"></a>

## UE::Trace::WriteSnapshotTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 221 · function

```
bool UE::Trace::WriteSnapshotTo(const TCHAR * InPath,uint32 MaxTailSize)
```

AST · строки 221–226

```
223 Объявляет — char Path[512];
224 Вызывает ToAnsiCheap(Path, InPath)
225 Возвращает Private::Writer_WriteSnapshotTo(Path, MaxTailSize)
```

<a id="sym-1580582"></a>

## UE::Trace::SendSnapshotTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 229 · function

```
bool UE::Trace::SendSnapshotTo(const TCHAR * InHost,uint32 InPort,uint32 MaxTailSize)
```

AST · строки 229–234

```
231 Объявляет — char Host[512];
232 Вызывает ToAnsiCheap(Host, InHost)
233 Возвращает Private::Writer_SendSnapshotTo(Host, InPort, MaxTailSize)
```

<a id="sym-1580583"></a>

## UE::Trace::IsTracing

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 237 · function

```
bool UE::Trace::IsTracing()
```

Возвращает результат Private::Writer_IsTracing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает Private::Writer_IsTracing()
```

<a id="sym-1580584"></a>

## UE::Trace::IsTracingTo

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 243 · function

```
bool UE::Trace::IsTracingTo(uint32 (& OutSessionGuid)[4],uint32 (& OutTraceGuid)[4])
```

Возвращает результат Private::Writer_IsTracingTo с аргументами OutSessionGuid, OutTraceGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает Private::Writer_IsTracingTo(OutSessionGuid, OutTraceGuid)
```

<a id="sym-1580585"></a>

## UE::Trace::IsTailing

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 249 · function

```
bool UE::Trace::IsTailing()
```

Возвращает результат Private::Writer_IsTailing без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает Private::Writer_IsTailing()
```

<a id="sym-1580586"></a>

## UE::Trace::Stop

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 255 · function

```
bool UE::Trace::Stop()
```

Возвращает результат Private::Writer_Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает Private::Writer_Stop()
```

<a id="sym-1580587"></a>

## UE::Trace::IsChannel

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 261 · function

```
bool UE::Trace::IsChannel(const TCHAR * ChannelName)
```

AST · строки 261–266

```
263 Объявляет — ANSICHAR ChannelNameA[64];
264 Вызывает ToAnsiCheap(ChannelNameA, ChannelName)
265 Возвращает FChannel::FindChannel(ChannelNameA) != nullptr
```

<a id="sym-1580588"></a>

## UE::Trace::ToggleChannel

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 269 · function

```
bool UE::Trace::ToggleChannel(const TCHAR * ChannelName,bool bEnabled)
```

AST · строки 269–274

```
271 Объявляет — ANSICHAR ChannelNameA[64];
272 Вызывает ToAnsiCheap(ChannelNameA, ChannelName)
273 Возвращает FChannel::Toggle(ChannelNameA, bEnabled)
```

<a id="sym-1580589"></a>

## UE::Trace::EnumerateChannels

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 277 · function

```
void UE::Trace::EnumerateChannels(ChannelIterFunc IterFunc,void * User)
```

AST · строки 277–295

```
279 Операция — struct FCallbackDataWrapper { ChannelIterFunc* Func; void* User; }
285 Объявляет — FCallbackDataWrapper Wrapper;
286 Записывает в Wrapper.Func значение IterFunc
287 Записывает в Wrapper.User значение User
289 Вызывает FChannel::EnumerateChannels([](const FChannelInfo& Info, void* User) { FCallbackDataWrapper* Wrapper = (FCallbackDataWrapper*)User; (*Wrapper).Func(Info.Name, Info.bIsEnabled, (*Wrapper).User); return true; }, &Wrapper)
```

<a id="sym-1580590"></a>

## UE::Trace::EnumerateChannels::__anon289c9c600202

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 290 · function

```
UE::Trace::EnumerateChannels::__anon289c9c600202(const FChannelInfo& Info, void* User)
```

Лямбда AST · строки 290–294

```
289 Захват лямбды — []
291 Объявляет — FCallbackDataWrapper* Wrapper = (FCallbackDataWrapper*)User;
292 Вызывает (*Wrapper).Func(Info.Name, Info.bIsEnabled, (*Wrapper).User)
293 Возвращает true
```

<a id="sym-1580591"></a>

## UE::Trace::EnumerateChannels

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 298 · function

```
void UE::Trace::EnumerateChannels(ChannelIterCallback IterFunc,void * User)
```

Передаёт управление FChannel::EnumerateChannels с аргументами IterFunc, User. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает FChannel::EnumerateChannels(IterFunc, User)
```

<a id="sym-1580592"></a>

## UE::Trace::StartWorkerThread

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 304 · function

```
void UE::Trace::StartWorkerThread()
```

Передаёт управление Private::Writer_WorkerCreate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает Private::Writer_WorkerCreate()
```

<a id="sym-1580593"></a>

## UE::Trace::FindChannel

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 310 · function

```
FChannel * UE::Trace::FindChannel(const TCHAR * ChannelName)
```

AST · строки 310–315

```
312 Объявляет — ANSICHAR ChannelNameA[64];
313 Вызывает ToAnsiCheap(ChannelNameA, ChannelName)
314 Возвращает FChannel::FindChannel(ChannelNameA)
```

<a id="sym-1580594"></a>

## UE::Trace::FindChannel

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 318 · function

```
FChannel * UE::Trace::FindChannel(FChannelId ChannelId)
```

Возвращает результат FChannel::FindChannel с аргументами ChannelId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает FChannel::FindChannel(ChannelId)
```

<a id="sym-1580595"></a>

## UE::Trace::ThreadRegister

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 324 · function

```
void UE::Trace::ThreadRegister(const TCHAR * Name,uint32 SystemId,int32 SortHint)
```

AST · строки 324–349

```
326 Объявляет — using namespace Private;
327 Объявляет — FProfilerScope _(__func__);
329 Объявляет — ANSICHAR NameA[96];
331 Объявляет — uint32 ThreadId = Writer_GetThreadId();
332 Объявляет — uint32 NameLen = ToAnsiCheap(NameA, Name);
334 Объявляет — const ANSICHAR* GroupName = Writer_AddThreadInfo(ThreadId, SystemId, SortHint, NameA);
335 Если (Writer_IsTracing())
337   Если (GroupName)
340     Вызывает Writer_LogThreadGroupBegin(GroupName, (uint32)strlen(GroupName) + 1)
341     Вызывает Writer_LogThreadInfo(ThreadId, SystemId, SortHint, NameA, NameLen)
342     Вызывает Writer_LogThreadGroupEnd()
344   Иначе
346     Вызывает Writer_LogThreadInfo(ThreadId, SystemId, SortHint, NameA, NameLen)
```

<a id="sym-1580596"></a>

## UE::Trace::ThreadGroupBegin

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 352 · function

```
void UE::Trace::ThreadGroupBegin(const TCHAR * Name)
```

AST · строки 352–360

```
354 Объявляет — using namespace Private;
355 Объявляет — FProfilerScope _(__func__);
357 Объявляет — ANSICHAR NameA[96];
358 Вызывает ToAnsiCheap(NameA, Name)
359 Вызывает Writer_AddThreadGroupBegin(NameA)
```

<a id="sym-1580597"></a>

## UE::Trace::ThreadGroupEnd

Source/Runtime/TraceLog/Private/Trace/Trace.cpp, строка 363 · function

```
void UE::Trace::ThreadGroupEnd()
```

AST · строки 363–369

```
365 Объявляет — using namespace Private;
366 Объявляет — FProfilerScope _(__func__);
368 Вызывает Writer_AddThreadGroupEnd()
```

<a id="sym-1580598"></a>

## UE::Trace::Private::FOnConnectRedirectScope::NextBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.cpp, строка 15 · function

```
FWriteBuffer * UE::Trace::Private::FOnConnectRedirectScope::NextBuffer(FWriteBuffer * CurrentBuffer)
```

AST · строки 15–19

```
17 Записывает в Tail значение TWriteBufferQueue<OnConnectBufferSize>::NextBuffer(CurrentBuffer)
18 Возвращает Tail
```

<a id="sym-1580599"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 20 · prototype

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580691)

<a id="sym-1580600"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 21 · prototype

```
void UE::Trace::Private::Writer_MemoryFree(void *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580692)

<a id="sym-1580601"></a>

## UE::Trace::Private::TWriteBufferQueue::TWriteBufferQueue

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 35 · prototype

```
UE::Trace::Private::TWriteBufferQueue::TWriteBufferQueue()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580606)

<a id="sym-1580602"></a>

## UE::Trace::Private::TWriteBufferQueue::~TWriteBufferQueue

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 36 · prototype

```
UE::Trace::Private::TWriteBufferQueue::~TWriteBufferQueue()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580607)

<a id="sym-1580603"></a>

## UE::Trace::Private::TWriteBufferQueue::AllocBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 37 · prototype

```
FWriteBuffer * UE::Trace::Private::TWriteBufferQueue::AllocBuffer()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580608)

<a id="sym-1580604"></a>

## UE::Trace::Private::TWriteBufferQueue::FreeBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 38 · prototype

```
FWriteBuffer * UE::Trace::Private::TWriteBufferQueue::FreeBuffer(FWriteBuffer *)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580609)

<a id="sym-1580605"></a>

## UE::Trace::Private::TWriteBufferQueue::NextBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 39 · prototype

```
FWriteBuffer * UE::Trace::Private::TWriteBufferQueue::NextBuffer(FWriteBuffer *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580606"></a>

## UE::Trace::Private::TWriteBufferQueue::TWriteBufferQueue

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 46 · function

```
UE::Trace::Private::TWriteBufferQueue::TWriteBufferQueue()
```

AST · строки 46–49

```
48 Записывает в Head значение AllocBuffer()
```

<a id="sym-1580607"></a>

## UE::Trace::Private::TWriteBufferQueue::~TWriteBufferQueue

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 53 · function

```
UE::Trace::Private::TWriteBufferQueue::~TWriteBufferQueue()
```

AST · строки 53–60

```
55 Объявляет — FWriteBuffer* NextBuffer = Head;
56 Цикл с условием — while (NextBuffer)
58   Записывает в NextBuffer значение FreeBuffer(NextBuffer)
```

<a id="sym-1580608"></a>

## UE::Trace::Private::TWriteBufferQueue::AllocBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 64 · function

```
FWriteBuffer * UE::Trace::Private::TWriteBufferQueue::AllocBuffer()
```

AST · строки 64–89

```
66 Объявляет — constexpr uint16 UsableBufferSize = BufferSize - sizeof(FWriteBuffer);
67 Операция — static_assert(PLATFORM_CACHE_LINE_SIZE % alignof(FWriteBuffer) == 0);
68 Операция — static_assert(UsableBufferSize % alignof(FWriteBuffer) == 0);
69 Операция — static_assert(UsableBufferSize <= UINT16_MAX);
70 Операция — static_assert(BufferSize % PLATFORM_CACHE_LINE_SIZE == 0);
72 Объявляет — uint8* AllocBase = (uint8*) Writer_MemoryAllocate(BufferSize, PLATFORM_CACHE_LINE_SIZE);
74 Объявляет — FWriteBuffer* NextBuffer = (FWriteBuffer*)(AllocBase + UsableBufferSize);
75 Записывает в NextBuffer->Size значение UsableBufferSize
76 Записывает в NextBuffer->CursorMaskInv значение 0
79 Объявляет — uint8* DataStart = AllocBase + sizeof(FTidPacketBase);
80 Вызывает NextBuffer->SetCursor(DataStart)
81 Записывает в NextBuffer->Committed значение DataStart
82 Записывает в NextBuffer->Reaped значение DataStart
84 Записывает в NextBuffer->EtxOffset значение 0 - int32(sizeof(FWriteBuffer))
85 Записывает в NextBuffer->ThreadId значение 0
86 Записывает в NextBuffer->NextBuffer значение nullptr
88 Возвращает NextBuffer
```

<a id="sym-1580609"></a>

## UE::Trace::Private::TWriteBufferQueue::FreeBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 93 · function

```
FWriteBuffer * UE::Trace::Private::TWriteBufferQueue::FreeBuffer(FWriteBuffer * Buffer)
```

AST · строки 93–102

```
95 Объявляет — FWriteBuffer* NextBuffer = Buffer->NextBuffer;
96 Объявляет — const uint32 AllocSize = sizeof(FWriteBuffer) + Buffer->Size;
97 Объявляет — uint8* AllocBase = ((uint8*)Buffer) - Buffer->Size;
99 Вызывает Writer_MemoryFree(AllocBase, AllocSize)
101 Возвращает NextBuffer
```

<a id="sym-1580610"></a>

## UE::Trace::Private::TWriteBufferQueue::NextBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 106 · function

```
FWriteBuffer * UE::Trace::Private::TWriteBufferQueue::NextBuffer(FWriteBuffer * __restrict PrevBuffer)
```

AST · строки 106–112

```
108 Объявляет — FWriteBuffer* NextBuffer = AllocBuffer();
109 Записывает в PrevBuffer->NextBuffer значение NextBuffer
110 Записывает в GTlsState.WriteBuffer значение NextBuffer
111 Возвращает NextBuffer
```

<a id="sym-1580611"></a>

## UE::Trace::Private::TRedirectScope::TRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 127 · prototype

```
UE::Trace::Private::TRedirectScope::TRedirectScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580616)

<a id="sym-1580612"></a>

## UE::Trace::Private::TRedirectScope::~TRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 128 · prototype

```
UE::Trace::Private::TRedirectScope::~TRedirectScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580617)

<a id="sym-1580613"></a>

## UE::Trace::Private::TRedirectScope::Finish

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 130 · prototype

```
FWriteBuffer * UE::Trace::Private::TRedirectScope::Finish()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580620)

<a id="sym-1580614"></a>

## UE::Trace::Private::TRedirectScope::NextBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 131 · prototype

```
FWriteBuffer * UE::Trace::Private::TRedirectScope::NextBuffer(FWriteBuffer * CurrentBuffer)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580619)

<a id="sym-1580615"></a>

## UE::Trace::Private::TRedirectScope::ResetThreadLocalState

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 134 · prototype

```
void UE::Trace::Private::TRedirectScope::ResetThreadLocalState()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580618)

<a id="sym-1580616"></a>

## UE::Trace::Private::TRedirectScope::TRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 141 · function

```
UE::Trace::Private::TRedirectScope::TRedirectScope()
```

AST · строки 141–147

```
143 Записывает в this->Head->ThreadId значение ActiveGrowingRedirection
144 Записывает в Prev значение GTlsState
145 Записывает в GTlsState.WriteBuffer значение this->Head
146 Записывает в GTlsState.NextBufferFn значение &TRedirectScope::NextBuffer
```

<a id="sym-1580617"></a>

## UE::Trace::Private::TRedirectScope::~TRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 151 · function

```
UE::Trace::Private::TRedirectScope::~TRedirectScope()
```

Передаёт управление ResetThreadLocalState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает ResetThreadLocalState()
```

<a id="sym-1580618"></a>

## UE::Trace::Private::TRedirectScope::ResetThreadLocalState

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 158 · function

```
void UE::Trace::Private::TRedirectScope::ResetThreadLocalState()
```

AST · строки 158–165

```
160 Если (Prev.WriteBuffer != nullptr)
162   Записывает в GTlsState значение Prev
163   Записывает в Prev значение {nullptr, nullptr}
```

<a id="sym-1580619"></a>

## UE::Trace::Private::TRedirectScope::NextBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 169 · function

```
FWriteBuffer * UE::Trace::Private::TRedirectScope::NextBuffer(FWriteBuffer * CurrentBuffer)
```

AST · строки 169–174

```
171 Объявляет — FWriteBuffer* NextBuffer = TWriteBufferQueue<BufferSize>::NextBuffer(CurrentBuffer);
172 Записывает в NextBuffer->ThreadId значение ActiveGrowingRedirection
173 Возвращает NextBuffer
```

<a id="sym-1580620"></a>

## UE::Trace::Private::TRedirectScope::Finish

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 178 · function

```
FWriteBuffer * UE::Trace::Private::TRedirectScope::Finish()
```

AST · строки 178–184

```
180 Объявляет — FWriteBuffer* FirstBuffer = this->Head;
181 Записывает в this->Head значение nullptr
182 Вызывает ResetThreadLocalState()
183 Возвращает FirstBuffer
```

<a id="sym-1580621"></a>

## UE::Trace::Private::TBoundedRedirectScope::TBoundedRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 198 · prototype

```
UE::Trace::Private::TBoundedRedirectScope::TBoundedRedirectScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580629)

<a id="sym-1580622"></a>

## UE::Trace::Private::TBoundedRedirectScope::~TBoundedRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 199 · prototype

```
UE::Trace::Private::TBoundedRedirectScope::~TBoundedRedirectScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580630)

<a id="sym-1580623"></a>

## UE::Trace::Private::TBoundedRedirectScope::Close

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 200 · prototype

```
void UE::Trace::Private::TBoundedRedirectScope::Close()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580631)

<a id="sym-1580624"></a>

## UE::Trace::Private::TBoundedRedirectScope::Abandon

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 201 · prototype

```
void UE::Trace::Private::TBoundedRedirectScope::Abandon()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580632)

<a id="sym-1580625"></a>

## UE::Trace::Private::TBoundedRedirectScope::GetData

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 202 · prototype

```
uint8 * UE::Trace::Private::TBoundedRedirectScope::GetData()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580633)

<a id="sym-1580626"></a>

## UE::Trace::Private::TBoundedRedirectScope::GetSize

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 203 · prototype

```
uint32 UE::Trace::Private::TBoundedRedirectScope::GetSize() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580634)

<a id="sym-1580627"></a>

## UE::Trace::Private::TBoundedRedirectScope::GetCapacity

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 204 · prototype

```
uint32 UE::Trace::Private::TBoundedRedirectScope::GetCapacity() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580635)

<a id="sym-1580628"></a>

## UE::Trace::Private::TBoundedRedirectScope::Reset

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 205 · prototype

```
void UE::Trace::Private::TBoundedRedirectScope::Reset()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580636)

<a id="sym-1580629"></a>

## UE::Trace::Private::TBoundedRedirectScope::TBoundedRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 215 · function

```
UE::Trace::Private::TBoundedRedirectScope::TBoundedRedirectScope()
```

AST · строки 215–225

```
217 Вызывает Reset()
218 Записывает в Prev значение GTlsState
219 Записывает в GTlsState.WriteBuffer значение &Buffer
220 Записывает в GTlsState.NextBufferFn значение nullptr
221 Записывает в Buffer.Size значение uint16(BufferSize)
224 Записывает в Buffer.ThreadId значение ActiveRedirection
```

<a id="sym-1580630"></a>

## UE::Trace::Private::TBoundedRedirectScope::~TBoundedRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 229 · function

```
UE::Trace::Private::TBoundedRedirectScope::~TBoundedRedirectScope()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает Close()
```

<a id="sym-1580631"></a>

## UE::Trace::Private::TBoundedRedirectScope::Close

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 236 · function

```
void UE::Trace::Private::TBoundedRedirectScope::Close()
```

AST · строки 236–244

```
238 Если (Buffer.ThreadId == ActiveRedirection)
240   Записывает в Buffer.ThreadId значение 0
241   Записывает в GTlsState значение Prev
242   Записывает в Prev значение {nullptr, nullptr}
```

<a id="sym-1580632"></a>

## UE::Trace::Private::TBoundedRedirectScope::Abandon

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 248 · function

```
void UE::Trace::Private::TBoundedRedirectScope::Abandon()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает Close()
```

<a id="sym-1580633"></a>

## UE::Trace::Private::TBoundedRedirectScope::GetData

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 255 · function

```
uint8 * UE::Trace::Private::TBoundedRedirectScope::GetData()
```

AST · строки 255–258

```
257 Возвращает Buffer.Reaped
```

<a id="sym-1580634"></a>

## UE::Trace::Private::TBoundedRedirectScope::GetSize

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 262 · function

```
uint32 UE::Trace::Private::TBoundedRedirectScope::GetSize() const
```

Возвращает результат uint32 с аргументами Buffer.Committed - Buffer.Reaped. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает uint32(Buffer.Committed - Buffer.Reaped)
```

<a id="sym-1580635"></a>

## UE::Trace::Private::TBoundedRedirectScope::GetCapacity

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 269 · function

```
uint32 UE::Trace::Private::TBoundedRedirectScope::GetCapacity() const
```

AST · строки 269–272

```
271 Возвращает BufferSize
```

<a id="sym-1580636"></a>

## UE::Trace::Private::TBoundedRedirectScope::Reset

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 276 · function

```
void UE::Trace::Private::TBoundedRedirectScope::Reset()
```

AST · строки 276–282

```
278 Записывает в Buffer.CursorMaskInv значение 0
279 Вызывает Buffer.SetCursor(Data + sizeof(uint32))
280 Записывает в Buffer.Committed значение Buffer.ReadCursor()
281 Записывает в Buffer.Reaped значение Buffer.ReadCursor()
```

<a id="sym-1580637"></a>

## UE::Trace::Private::FOnConnectRedirectScope::FOnConnectRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 298 · prototype

```
UE::Trace::Private::FOnConnectRedirectScope::FOnConnectRedirectScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580641)

<a id="sym-1580638"></a>

## UE::Trace::Private::FOnConnectRedirectScope::~FOnConnectRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 299 · prototype

```
UE::Trace::Private::FOnConnectRedirectScope::~FOnConnectRedirectScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580642)

<a id="sym-1580639"></a>

## UE::Trace::Private::FOnConnectRedirectScope::GetBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 300 · prototype

```
FWriteBuffer * UE::Trace::Private::FOnConnectRedirectScope::GetBuffer()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580643)

<a id="sym-1580640"></a>

## UE::Trace::Private::FOnConnectRedirectScope::NextBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 301 · prototype

```
FWriteBuffer * UE::Trace::Private::FOnConnectRedirectScope::NextBuffer(FWriteBuffer * CurrentBuffer)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580598)

<a id="sym-1580641"></a>

## UE::Trace::Private::FOnConnectRedirectScope::FOnConnectRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 308 · function

```
UE::Trace::Private::FOnConnectRedirectScope::FOnConnectRedirectScope()
```

Выполняет присваивание Tail из Head. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–311

```
310 Записывает в Tail значение Head
```

<a id="sym-1580642"></a>

## UE::Trace::Private::FOnConnectRedirectScope::~FOnConnectRedirectScope

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 314 · function

```
UE::Trace::Private::FOnConnectRedirectScope::~FOnConnectRedirectScope()
```

Выполняет присваивание Tail из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 314–317

```
316 Записывает в Tail значение nullptr
```

<a id="sym-1580643"></a>

## UE::Trace::Private::FOnConnectRedirectScope::GetBuffer

Source/Runtime/TraceLog/Private/Trace/WriteBufferRedirect.h, строка 320 · function

```
FWriteBuffer * UE::Trace::Private::FOnConnectRedirectScope::GetBuffer()
```

AST · строки 320–323

```
322 Возвращает Tail
```

<a id="sym-1580644"></a>

## UE::Trace::Private::EncodeInstr

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 42 · prototype

```
int32 UE::Trace::Private::EncodeInstr(const void *,int32,void *,int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580066)

<a id="sym-1580645"></a>

## UE::Trace::Private::Encode

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 43 · prototype

```
int32 UE::Trace::Private::Encode(const void *,int32,void *,int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580065)

<a id="sym-1580646"></a>

## UE::Trace::Private::Writer_SetUpdateCallback

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 44 · prototype

```
void UE::Trace::Private::Writer_SetUpdateCallback(OnUpdateFunc * Callback)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580713)

<a id="sym-1580647"></a>

## UE::Trace::Private::Writer_SendData

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 45 · prototype

```
void UE::Trace::Private::Writer_SendData(uint32,uint8 * __restrict,uint32)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 131](symbols-1581.md#sym-1580204) · [строка 185](symbols-1581.md#sym-1580205) · [строка 253](symbols-1581.md#sym-1580496) · [строка 422](symbols-1581.md#sym-1580541)

<a id="sym-1580648"></a>

## UE::Trace::Private::Writer_InitializeTail

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 46 · prototype

```
void UE::Trace::Private::Writer_InitializeTail(int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580499)

<a id="sym-1580649"></a>

## UE::Trace::Private::Writer_ShutdownTail

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 47 · prototype

```
void UE::Trace::Private::Writer_ShutdownTail()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580501)

<a id="sym-1580650"></a>

## UE::Trace::Private::Writer_TailOnConnect

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 48 · prototype

```
void UE::Trace::Private::Writer_TailOnConnect(uint32 MaxSize=0)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580497)

<a id="sym-1580651"></a>

## UE::Trace::Private::Writer_InitializeSharedBuffers

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 50 · prototype

```
void UE::Trace::Private::Writer_InitializeSharedBuffers()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580217)

<a id="sym-1580652"></a>

## UE::Trace::Private::Writer_ShutdownSharedBuffers

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 51 · prototype

```
void UE::Trace::Private::Writer_ShutdownSharedBuffers()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580218)

<a id="sym-1580653"></a>

## UE::Trace::Private::Writer_UpdateSharedBuffers

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 52 · prototype

```
void UE::Trace::Private::Writer_UpdateSharedBuffers()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580215)

<a id="sym-1580654"></a>

## UE::Trace::Private::Writer_InitializeCache

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 53 · prototype

```
void UE::Trace::Private::Writer_InitializeCache()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580206)

<a id="sym-1580655"></a>

## UE::Trace::Private::Writer_ShutdownCache

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 54 · prototype

```
void UE::Trace::Private::Writer_ShutdownCache()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580207)

<a id="sym-1580656"></a>

## UE::Trace::Private::Writer_CacheOnConnect

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 55 · prototype

```
void UE::Trace::Private::Writer_CacheOnConnect()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580205)

<a id="sym-1580657"></a>

## UE::Trace::Private::Writer_CallbackOnConnect

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 57 · prototype

```
void UE::Trace::Private::Writer_CallbackOnConnect()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580712)

<a id="sym-1580658"></a>

## UE::Trace::Private::Writer_InitializePool

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 58 · prototype

```
void UE::Trace::Private::Writer_InitializePool()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580042)

<a id="sym-1580659"></a>

## UE::Trace::Private::Writer_ShutdownPool

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 59 · prototype

```
void UE::Trace::Private::Writer_ShutdownPool()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580043)

<a id="sym-1580660"></a>

## UE::Trace::Private::Writer_DrainBuffers

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 60 · prototype

```
void UE::Trace::Private::Writer_DrainBuffers()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580537)

<a id="sym-1580661"></a>

## UE::Trace::Private::Writer_DrainLocalBuffers

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 61 · prototype

```
void UE::Trace::Private::Writer_DrainLocalBuffers()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580539)

<a id="sym-1580662"></a>

## UE::Trace::Private::Writer_DrainBufferList

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 62 · prototype

```
void UE::Trace::Private::Writer_DrainBufferList(uint32,FWriteBuffer *)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580541)

<a id="sym-1580663"></a>

## UE::Trace::Private::Writer_EndThreadBuffer

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 63 · prototype

```
void UE::Trace::Private::Writer_EndThreadBuffer()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580542)

<a id="sym-1580664"></a>

## UE::Trace::Private::Writer_GetControlPort

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 64 · prototype

```
uint32 UE::Trace::Private::Writer_GetControlPort()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580077)

<a id="sym-1580665"></a>

## UE::Trace::Private::Writer_UpdateControl

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 65 · prototype

```
void UE::Trace::Private::Writer_UpdateControl()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580078)

<a id="sym-1580666"></a>

## UE::Trace::Private::Writer_InitializeControl

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 66 · prototype

```
void UE::Trace::Private::Writer_InitializeControl()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580079)

<a id="sym-1580667"></a>

## UE::Trace::Private::Writer_ShutdownControl

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 67 · prototype

```
void UE::Trace::Private::Writer_ShutdownControl()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580083)

<a id="sym-1580668"></a>

## UE::Trace::Private::Writer_IsTailing

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 68 · prototype

```
bool UE::Trace::Private::Writer_IsTailing()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580500)

<a id="sym-1580669"></a>

## UE::Trace::Private::Writer_SessionPrologue

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 69 · prototype

```
bool UE::Trace::Private::Writer_SessionPrologue()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580711)

<a id="sym-1580670"></a>

## UE::Trace::Private::Writer_FreeBlockListToPool

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 70 · prototype

```
void UE::Trace::Private::Writer_FreeBlockListToPool(FWriteBuffer *,FWriteBuffer *)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580041)

<a id="sym-1580671"></a>

## UE::Trace::Private::Writer_SetBlockPoolLimit

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 71 · prototype

```
void UE::Trace::Private::Writer_SetBlockPoolLimit(uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580034)

<a id="sym-1580672"></a>

## UE::Trace::Private::Writer_UnsetBlockPoolLimit

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 72 · prototype

```
void UE::Trace::Private::Writer_UnsetBlockPoolLimit()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580035)

<a id="sym-1580673"></a>

## UE::Trace::Private::Writer_ClearPendingHandle

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 73 · prototype

```
void UE::Trace::Private::Writer_ClearPendingHandle()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580729)

<a id="sym-1580674"></a>

## UE::Trace::Private::Writer_Close

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 74 · prototype

```
void UE::Trace::Private::Writer_Close()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580708)

<a id="sym-1580675"></a>

## UE::Trace::Private::Writer_CloseNoFlush

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 75 · prototype

```
void UE::Trace::Private::Writer_CloseNoFlush()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580709)

<a id="sym-1580676"></a>

## UE::Trace::Private::Writer_LogThreadGroupBegin

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 78 · prototype

```
void UE::Trace::Private::Writer_LogThreadGroupBegin(const ANSICHAR *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580565)

<a id="sym-1580677"></a>

## UE::Trace::Private::Writer_LogThreadGroupEnd

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 79 · prototype

```
void UE::Trace::Private::Writer_LogThreadGroupEnd()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580566)

<a id="sym-1580678"></a>

## UE::Trace::Private::Writer_LogThreadInfo

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 80 · prototype

```
void UE::Trace::Private::Writer_LogThreadInfo(uint32,uint32,int32,const ANSICHAR *,uint32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580564)

<a id="sym-1580679"></a>

## UE::Trace::Private::UE_TRACE_MINIMAL_EVENT_BEGIN

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 89 · prototype

```
UE::Trace::Private::UE_TRACE_MINIMAL_EVENT_BEGIN($Trace,NewTrace,NoSync)
```

[Одноимённые определения макроса](macros.md#macro-1994)

<a id="sym-1580680"></a>

## UE::Trace::Private::FWriteTlsContext::~FWriteTlsContext

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 157 · prototype

```
UE::Trace::Private::FWriteTlsContext::~FWriteTlsContext()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580682)

<a id="sym-1580681"></a>

## UE::Trace::Private::FWriteTlsContext::GetThreadId

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 158 · prototype

```
uint32 UE::Trace::Private::FWriteTlsContext::GetThreadId()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580683)

<a id="sym-1580682"></a>

## UE::Trace::Private::FWriteTlsContext::~FWriteTlsContext

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 165 · function

```
UE::Trace::Private::FWriteTlsContext::~FWriteTlsContext()
```

AST · строки 165–171

```
167 Если (AtomicLoadRelaxed(&GInitialized))
169   Вызывает Writer_EndThreadBuffer()
```

<a id="sym-1580683"></a>

## UE::Trace::Private::FWriteTlsContext::GetThreadId

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 174 · function

```
uint32 UE::Trace::Private::FWriteTlsContext::GetThreadId()
```

AST · строки 174–184

```
176 Если (ThreadId)
178   Возвращает ThreadId
181 Объявляет — static uint32 volatile Counter;
182 Записывает в ThreadId значение AtomicAddRelaxed(&Counter, 1u) + ETransportTid::Bias
183 Возвращает ThreadId
```

<a id="sym-1580684"></a>

## UE::Trace::Private::Writer_GetThreadId

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 190 · function

```
uint32 UE::Trace::Private::Writer_GetThreadId()
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED
#if UE_TRACE_USE_TLS_CONTEXT_OBJECT
```

Возвращает результат GTlsContext.GetThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает GTlsContext.GetThreadId()
```

<a id="sym-1580685"></a>

## UE::Trace::Private::ThreadOnThreadExit

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 198 · prototype

```
void UE::Trace::Private::ThreadOnThreadExit(void (*)())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 209](symbols-1581.md#sym-1580686)

<a id="sym-1580686"></a>

## UE::Trace::Private::Writer_GetThreadId

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 201 · function

```
uint32 UE::Trace::Private::Writer_GetThreadId()
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED
#if UE_TRACE_USE_TLS_CONTEXT_OBJECT → #else // UE_TRACE_USE_TLS_CONTEXT_OBJECT
```

AST · строки 201–214

```
203 Объявляет — static thread_local uint32 ThreadId;
204 Если (ThreadId)
206   Возвращает ThreadId
209 Вызывает ThreadOnThreadExit([] () { Writer_EndThreadBuffer(); })
211 Объявляет — static uint32 volatile Counter;
212 Записывает в ThreadId значение AtomicAddRelaxed(&Counter, 1u) + ETransportTid::Bias
213 Возвращает ThreadId
```

<a id="sym-1580687"></a>

## UE::Trace::Private::Writer_GetThreadId::__anoncbadc6ee0102

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 209 · function

```
UE::Trace::Private::Writer_GetThreadId::__anoncbadc6ee0102()
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — []
209 Вызывает Writer_EndThreadBuffer()
```

<a id="sym-1580688"></a>

## UE::Trace::Private::TimeGetRelativeTimestamp

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 219 · function

```
uint64 UE::Trace::Private::TimeGetRelativeTimestamp()
```

AST · строки 219–222

```
221 Возвращает GStartCycle ? TimeGetTimestamp() - GStartCycle : 0
```

<a id="sym-1580689"></a>

## UE::Trace::Private::Writer_CreateGuid

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 225 · function

```
void UE::Trace::Private::Writer_CreateGuid(FTraceGuid * OutGuid)
```

AST · строки 225–252

```
230 Объявляет — static uint64 State = TimeGetTimestamp();
234 Объявляет — constexpr uint64 C = 0x369DEA0F31A53F85;
235 Объявляет — constexpr uint64 I = 1ull;
237 Объявляет — const uint64 TopBits = State * C + I;
238 Объявляет — const uint64 BottomBits = TopBits * C + I;
239 Записывает в State значение BottomBits
241 Записывает в *(uint64*)&OutGuid->Bits[0] значение TopBits
242 Записывает в *(uint64*)&OutGuid->Bits[2] значение BottomBits
244 Объявляет — constexpr uint8 Version = 0x40;
245 Объявляет — constexpr uint8 VersionMask = 0xf0;
246 Объявляет — constexpr uint8 Variant = 0x80;
247 Объявляет — constexpr uint8 VariantMask = 0xc0;
249 Объявляет — uint8* Octets = (uint8*)OutGuid;
250 Записывает в Octets[6] значение Version | (~VersionMask & Octets[6])
251 Записывает в Octets[8] значение Variant | (~VariantMask & Octets[8])
```

<a id="sym-1580690"></a>

## UE::Trace::Private::Writer_MemorySetHooks

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 264 · function

```
void UE::Trace::Private::Writer_MemorySetHooks(decltype(AllocHook) Alloc,decltype(FreeHook) Free)
```

AST · строки 264–268

```
266 Записывает в AllocHook значение Alloc
267 Записывает в FreeHook значение Free
```

<a id="sym-1580691"></a>

## UE::Trace::Private::Writer_MemoryAllocate

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 271 · function

```
void * UE::Trace::Private::Writer_MemoryAllocate(SIZE_T Size,uint32 Alignment)
```

AST · строки 271–324

```
273 Объявляет — void* Ret = nullptr;
275 Ветка препроцессора — #if TRACE_PRIVATE_STOMP
276   Объявляет — static uint8* Base;
277   Если (Base == nullptr)
279     Записывает в Base значение (uint8*)VirtualAlloc(0, 1ull << 40, MEM_RESERVE, PAGE_READWRITE)
282   Объявляет — static SIZE_T PageSize = 4096;
283   Обновляет Base операцией += с PageSize
284   Объявляет — uint8* NextBase = Base + ((PageSize - 1 + Size) & ~(PageSize - 1));
285   Вызывает VirtualAlloc(Base, SIZE_T(NextBase - Base), MEM_COMMIT, PAGE_READWRITE)
286   Ветка препроцессора — #if TRACE_PRIVATE_STOMP == 1
287     Записывает в Ret значение NextBase - Size
288     Ветка препроцессора — #elif TRACE_PRIVATE_STOMP == 2
289       Записывает в Ret значение Base
291   Записывает в Base значение NextBase
292   Ветка препроцессора — #else // TRACE_PRIVATE_STOMP
294     Если (AllocHook != nullptr)
296       Записывает в Ret значение AllocHook(Size, Alignment)
298     Иначе
300       Ветка препроцессора — #if defined(_MSC_VER)
301         Записывает в Ret значение _aligned_malloc(Size, Alignment)
302         Ветка препроцессора — #elif (defined(__ANDROID_API__) && __ANDROID_API__ < 28) || defined(__APPLE__)
303           Объявляет — int Result = posix_memalign(&Ret, Alignment, Size);
304           Если (Result != 0)
306             Вызывает UE_TRACE_MESSAGE_F(OOMFatal, "Failed to allocate %llu bytes with alignment %u: %d", uint64(Size), Alignment, Result)
308           Ветка препроцессора — #else
309             Записывает в Ret значение aligned_alloc(Alignment, Size)
314 Если (Ret == nullptr)
316   Вызывает UE_TRACE_MESSAGE_F(OOMFatal, "OOM allocating %llu bytes", uint64(Size))
319 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
320   Вызывает AtomicAddRelaxed(&GTraceStatistics.MemoryUsed, uint64(Size))
323 Возвращает Ret
```

<a id="sym-1580692"></a>

## UE::Trace::Private::Writer_MemoryFree

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 327 · function

```
void UE::Trace::Private::Writer_MemoryFree(void * Address,uint32 Size)
```

AST · строки 327–360

```
329 Ветка препроцессора — #if TRACE_PRIVATE_STOMP
330   Если (Address == nullptr)
332     Завершает вызов без значения
335   Записывает в *(uint8*)Address значение 0xfe
337   Объявляет — MEMORY_BASIC_INFORMATION MemInfo;
338   Вызывает VirtualQuery(Address, &MemInfo, sizeof(MemInfo))
340   Объявляет — DWORD Unused;
341   Вызывает VirtualProtect(MemInfo.BaseAddress, MemInfo.RegionSize, PAGE_READONLY, &Unused)
342   Ветка препроцессора — #else // TRACE_PRIVATE_STOMP
343     Если (FreeHook != nullptr)
345       Вызывает FreeHook(Address, Size)
347     Иначе
349       Ветка препроцессора — #if defined(_MSC_VER)
350         Вызывает _aligned_free(Address)
351         Ветка препроцессора — #else
352           Вызывает free(Address)
357 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
358   Вызывает AtomicAddRelaxed(&GTraceStatistics.MemoryUsed, uint64(-int64(Size)))
```

<a id="sym-1580693"></a>

## UE::Trace::Private::Writer_FlushSendBuffer

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 373 · function

```
bool UE::Trace::Private::Writer_FlushSendBuffer()
```

AST · строки 373–386

```
375 Если ( GDataHandle && GSendBufferCursor > GSendBuffer )
377   Если (!GWriterState.Write(GDataHandle, GSendBuffer, GSendBufferCursor - GSendBuffer))
379     Вызывает UE_TRACE_ERRORMESSAGE(WriteError, GetLastErrorCode())
380     Вызывает Writer_CloseNoFlush()
381     Возвращает false
383   Записывает в GSendBufferCursor значение GSendBuffer
385 Возвращает true
```

<a id="sym-1580694"></a>

## UE::Trace::Private::Writer_FlushSendBuffer

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 388 · function

```
bool UE::Trace::Private::Writer_FlushSendBuffer()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 388–388

```
388 Возвращает true
```

<a id="sym-1580695"></a>

## UE::Trace::Private::Writer_SendDataImplNoInstr

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 392 · function

```
void UE::Trace::Private::Writer_SendDataImplNoInstr(const void * Data,uint32 Size)
```

AST · строки 392–429

```
394 Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
395   Вызывает FPlatformAtomics::AtomicStore_Relaxed((int64*)&GTraceStatistics.BytesSent, FPlatformAtomics::AtomicRead_Relaxed((int64*)&GTraceStatistics.BytesSent) + Size)
398 Ветка препроцессора — #if TRACE_PRIVATE_BUFFER_SEND
400   Если (GSendBufferCursor + Size > GSendBuffer + GSendBufferSize)
402     Если (!Writer_FlushSendBuffer())
404       Завершает вызов без значения
409   Если (Size > GSendBufferSize)
411     Если (!GWriterState.Write(GDataHandle, Data, Size))
413       Вызывает Writer_CloseNoFlush()
417   Иначе
419     Вызывает memcpy(GSendBufferCursor, Data, Size)
420     Обновляет GSendBufferCursor операцией += с Size
422   Ветка препроцессора — #else
423     Если (!GWriterState.Write(GDataHandle, Data, Size))
425       Вызывает UE_TRACE_ERRORMESSAGE(WriteError, GetLastErrorCode())
426       Вызывает Writer_CloseNoFlush()
```

<a id="sym-1580696"></a>

## UE::Trace::Private::Writer_SendDataImpl

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 432 · function

```
void UE::Trace::Private::Writer_SendDataImpl(const void * Data,uint32 Size)
```

AST · строки 432–436

```
434 Объявляет — FProfilerScope _(__func__);
435 Вызывает Writer_SendDataImplNoInstr(Data, Size)
```

<a id="sym-1580697"></a>

## UE::Trace::Private::Writer_SendDataRaw

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 439 · function

```
void UE::Trace::Private::Writer_SendDataRaw(const void * Data,uint32 Size)
```

AST · строки 439–448

```
441 Если (!GDataHandle)
443   Завершает вызов без значения
446 Объявляет — FProfilerScope _(__func__);
447 Вызывает Writer_SendDataImplNoInstr(Data, Size)
```

<a id="sym-1580698"></a>

## UE::Trace::Private::Writer_SendDataNoInstr

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 451 · function

```
void UE::Trace::Private::Writer_SendDataNoInstr(uint32 ThreadId,uint8 * __restrict Data,uint32 Size)
```

AST · строки 451–518

```
453 Операция — static_assert(ETransport::Active == ETransport::TidPacketSync, "Active should be set to what the compiled code uses. It is used to track places that assume transport packet format");
455 Если (!GDataHandle)
457   Завершает вызов без значения
460 Объявляет — constexpr uint32 MaxEncodedBuffer = UE_TRACE_BLOCK_SIZE;
461 Объявляет — constexpr uint32 EncodingOverhead = 64;
465 Если (Size > 384 && Size <= MaxEncodedBuffer)
470   Объявляет — TTidPacketEncoded<MaxEncodedBuffer + EncodingOverhead> Packet;
472   Записывает в Packet.DecodedSize значение uint16(Size)
473   Записывает в Packet.PacketSize значение uint16(Encode(Data, Packet.DecodedSize, Packet.Data, sizeof(Packet.Data)))
475   Если (Packet.PacketSize > 0 && Packet.PacketSize < (Packet.DecodedSize + EncodingOverhead))
478     Записывает в Packet.ThreadId значение FTidPacketBase::EncodedMarker
479     Обновляет Packet.ThreadId операцией |= с uint16(ThreadId & FTidPacketBase::ThreadIdMask)
480     Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
481       Обновляет Packet.ThreadId операцией |= с FTidPacketBase::Verification
483     Обновляет Packet.PacketSize операцией += с sizeof(FTidPacketEncoded)
485     Вызывает Writer_SendDataImplNoInstr(&Packet, Packet.PacketSize)
487     Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
488       Объявляет — const uint64 Serial = GPacketSerial++;
489       Вызывает Writer_SendDataImplNoInstr(&Serial, sizeof(uint64))
491     Завершает вызов без значения
493   Иначе
502 Обновляет Data операцией -= с sizeof(FTidPacket)
503 Обновляет Size операцией += с sizeof(FTidPacket)
504 Объявляет — auto* Packet = (FTidPacket*)Data;
505 Записывает в Packet->ThreadId значение uint16(ThreadId & FTidPacketBase::ThreadIdMask)
506 Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
507   Обновляет Packet->ThreadId операцией |= с FTidPacketBase::Verification
509 Записывает в Packet->PacketSize значение uint16(Size)
511 Вызывает Writer_SendDataImplNoInstr(Data, Size)
513 Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
514   Объявляет — const uint64 Serial = GPacketSerial++;
515   Вызывает Writer_SendDataImplNoInstr(&Serial, sizeof(uint64))
```

<a id="sym-1580699"></a>

## UE::Trace::Private::Writer_SendData

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 521 · function

```
void UE::Trace::Private::Writer_SendData(uint32 ThreadId,uint8 * __restrict Data,uint32 Size)
```

AST · строки 521–590

```
523 Если (!GDataHandle)
525   Завершает вызов без значения
528 Объявляет — FProfilerScope _(__func__);
530 Объявляет — constexpr uint32 MaxEncodedBuffer = UE_TRACE_BLOCK_SIZE;
531 Объявляет — constexpr uint32 EncodingOverhead = 64;
536 Если (Size > 384 && Size <= MaxEncodedBuffer)
541   Объявляет — TTidPacketEncoded<MaxEncodedBuffer + EncodingOverhead> Packet;
543   Записывает в Packet.DecodedSize значение uint16(Size)
544   Записывает в Packet.PacketSize значение uint16(EncodeInstr(Data, Packet.DecodedSize, Packet.Data, sizeof(Packet.Data)))
546   Если (Packet.PacketSize > 0 && Packet.PacketSize < (Packet.DecodedSize + EncodingOverhead))
549     Записывает в Packet.ThreadId значение uint16(ThreadId & FTidPacketBase::ThreadIdMask)
550     Обновляет Packet.ThreadId операцией |= с FTidPacketBase::EncodedMarker
551     Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
552       Обновляет Packet.ThreadId операцией |= с FTidPacketBase::Verification
554     Обновляет Packet.PacketSize операцией += с sizeof(FTidPacketEncoded)
556     Вызывает Writer_SendDataImpl(&Packet, Packet.PacketSize)
557     Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
558       Объявляет — const uint64 Serial = GPacketSerial++;
559       Вызывает Writer_SendDataImpl(&Serial, sizeof(uint64))
561     Завершает вызов без значения
563   Иначе
574 Обновляет Data операцией -= с sizeof(FTidPacket)
575 Обновляет Size операцией += с sizeof(FTidPacket)
576 Объявляет — auto* Packet = (FTidPacket*)Data;
577 Записывает в Packet->ThreadId значение uint16(ThreadId & FTidPacketBase::ThreadIdMask)
578 Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
579   Обновляет Packet->ThreadId операцией |= с FTidPacketBase::Verification
581 Записывает в Packet->PacketSize значение uint16(Size)
583 Вызывает Writer_SendDataImpl(Data, Size)
585 Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
586   Объявляет — const uint64 Serial = GPacketSerial++;
587   Вызывает Writer_SendDataImpl(&Serial, sizeof(uint64))
```

<a id="sym-1580700"></a>

## UE::Trace::Private::Writer_DescribeEvents

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 592 · function

```
void UE::Trace::Private::Writer_DescribeEvents(FEventNode::FIter Iter)
```

AST · строки 592–635

```
594 Объявляет — FProfilerScope _(__func__);
599 Объявляет — TBoundedRedirectScope<4096> TraceData;
602 Объявляет — constexpr uint32 MaxEventDescBytes = 1024;
604 Цикл с условием — while (const FEventNode* Event = Iter.GetNext())
606   Вызывает Event->Describe()
609   Объявляет — uint32 RedirectSize = TraceData.GetSize();
610   Если (RedirectSize >= (TraceData.GetCapacity() - MaxEventDescBytes))
612     Вызывает Writer_SendDataNoInstr(ETransportTid::Events, TraceData.GetData(), RedirectSize)
613     Если (TraceData.GetSize() != RedirectSize)
618       Вызывает UE_TRACE_MESSAGE(WriterError, "Events emitted while describing events; trace will be corrupt!")
620     Вызывает TraceData.Reset()
624 Если (uint32 RedirectSize = TraceData.GetSize())
626   Вызывает Writer_SendDataNoInstr(ETransportTid::Events, TraceData.GetData(), RedirectSize)
627   Если (TraceData.GetSize() != RedirectSize)
632     Вызывает UE_TRACE_MESSAGE(WriterError, "Events emitted while describing events; trace will be corrupt!")
```

<a id="sym-1580701"></a>

## UE::Trace::Private::Writer_AnnounceChannels

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 638 · function

```
void UE::Trace::Private::Writer_AnnounceChannels()
```

AST · строки 638–646

```
640 Объявляет — FProfilerScope _(__func__);
641 Объявляет — FChannel::Iter Iter = FChannel::ReadNew();
642 Цикл с условием — while (const FChannel* Channel = Iter.GetNext())
644   Вызывает Channel->Announce()
```

<a id="sym-1580702"></a>

## UE::Trace::Private::Writer_DescribeAnnounce

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 649 · function

```
void UE::Trace::Private::Writer_DescribeAnnounce()
```

AST · строки 649–658

```
651 Если (!GDataHandle)
653   Завершает вызов без значения
656 Вызывает Writer_AnnounceChannels()
657 Вызывает Writer_DescribeEvents(FEventNode::ReadNew())
```

<a id="sym-1580703"></a>

## UE::Trace::Private::EmitThreadGroups

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 661 · function

```
void UE::Trace::Private::EmitThreadGroups(volatile FThreadGroupNode * Group)
```

AST · строки 661–678

```
664 Вызывает Writer_LogThreadGroupBegin((const ANSICHAR*)Group->GroupName, (uint32)strlen((const ANSICHAR*)Group->GroupName) + 1)
667 Цикл — for (volatile FThreadInfoNode* Thread = AtomicLoadRelaxed(&Group->ThreadInfoHead); Thread != nullptr; Thread = AtomicLoadRelaxed(&Thread->Next))
669   Вызывает Writer_LogThreadInfo(Thread->ThreadId, Thread->SystemId, Thread->SortHint, (const ANSICHAR*)Thread->Name, (uint32)strlen((const ANSICHAR*)Thread->Name) + 1)
673 Объявляет — volatile FThreadGroupNode* CurrentGroup = Writer_GetCurrentGroup();
674 Если (Group != CurrentGroup)
676   Вызывает Writer_LogThreadGroupEnd()
```

<a id="sym-1580704"></a>

## UE::Trace::Private::EmitUngroupedThreads

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 681 · function

```
void UE::Trace::Private::EmitUngroupedThreads(volatile FThreadInfoNode * Thread)
```

AST · строки 681–684

```
683 Вызывает Writer_LogThreadInfo(Thread->ThreadId, Thread->SystemId, Thread->SortHint, (const ANSICHAR*)Thread->Name, (uint32)strlen((const ANSICHAR*)Thread->Name) + 1)
```

<a id="sym-1580705"></a>

## UE::Trace::Private::Writer_EnumerateThreadEventsOnConnect

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 687 · function

```
void UE::Trace::Private::Writer_EnumerateThreadEventsOnConnect()
```

AST · строки 687–694

```
689 Объявляет — FProfilerScope _(__func__);
692 Вызывает Writer_EnumerateUngroupedThreads(&EmitUngroupedThreads)
693 Вызывает Writer_EnumerateThreadGroups(&EmitThreadGroups)
```

<a id="sym-1580706"></a>

## UE::Trace::Private::Writer_TraceStats

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 707 · function

```
void UE::Trace::Private::Writer_TraceStats(const FStatistics & InStats)
```

AST · строки 707–758

```
709 Ветка препроцессора — #if UE_TRACE_EMIT_STATISTICS
710   Объявляет — static uint64 LastMemoryStatsCycle = 0;
711   Объявляет — static uint64 LastSent = InStats.BytesSent;
712   Объявляет — static uint64 LastTraced = InStats.BytesTraced;
713   Объявляет — static uint64 LastEmitted = InStats.BytesEmitted;
717   Если (GDataHandle)
719     Объявляет — const uint64 CurrentTimeCycle = TimeGetRelativeTimestamp();
720     Объявляет — const float BlockPoolFreeFraction = InStats.BlockPoolAllocatedBlocks ? float(InStats.BlockPoolFreeBlocks) / float(InStats.BlockPoolAllocatedBlocks) : 1.0f;
722     Объявляет — const float BlockPoolUsage = 1.0f - BlockPoolFreeFraction;
723     Объявляет — const uint32 DeltaEmitted = uint32(InStats.BytesEmitted - LastEmitted);
724     Объявляет — uint32 DeltaSent = uint32(InStats.BytesSent - LastSent);
725     Если (InStats.BytesSent < LastSent)
728       Записывает в DeltaSent значение uint32(InStats.BytesSent)
732     Операция — UE_TRACE_MINIMAL_LOG($Trace, BandwidthStats, TraceLogChannel) << BandwidthStats.Cycle(CurrentTimeCycle) << BandwidthStats.DeltaBytesSent(DeltaSent) << BandwidthStats.DeltaBytesEmitted(DeltaEmitted)
738     Объявляет — const float MemoryStatDeltaSeconds = float(CurrentTimeCycle - LastMemoryStatsCycle) / float(TimeGetFrequency());
739     Если (MemoryStatDeltaSeconds > GMemoryStatsFrequencySeconds)
741       Операция — UE_TRACE_MINIMAL_LOG($Trace, MemoryStats, TraceLogChannel) << MemoryStats.Cycle(CurrentTimeCycle) << MemoryStats.MemoryUsed(InStats.MemoryUsed) << MemoryStats.BlockPoolAllocated(InStats.BlockPoolAllocated) << MemoryStats.FixedBufferAllocated(InStats.FixedBufferAllocated) << MemoryStats.CacheAllocated(InStats.CacheAllocated) << MemoryStats.SharedAllocated(InStats.SharedBufferAllocated) << MemoryStats.BlockPoolUsage(BlockPoolUsage)
750       Записывает в LastMemoryStatsCycle значение CurrentTimeCycle
754   Записывает в LastSent значение InStats.BytesSent
755   Записывает в LastTraced значение InStats.BytesTraced
756   Записывает в LastEmitted значение InStats.BytesEmitted
```

<a id="sym-1580707"></a>

## UE::Trace::Private::Writer_SendSync

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 761 · function

```
void UE::Trace::Private::Writer_SendSync()
```

AST · строки 761–781

```
763 Если (GSyncPacketCountdown <= 0 || !GDataHandle)
765   Завершает вызов без значения
777 Объявляет — FTidPacketBase SyncPacket = { sizeof(SyncPacket), ETransportTid::Sync };
778 Вызывает Writer_SendDataImpl(&SyncPacket, sizeof(SyncPacket))
780 Операция — --GSyncPacketCountdown
```

<a id="sym-1580708"></a>

## UE::Trace::Private::Writer_Close

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 784 · function

```
void UE::Trace::Private::Writer_Close()
```

AST · строки 784–788

```
786 Вызывает Writer_FlushSendBuffer()
787 Вызывает Writer_CloseNoFlush()
```

<a id="sym-1580709"></a>

## UE::Trace::Private::Writer_CloseNoFlush

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 791 · function

```
void UE::Trace::Private::Writer_CloseNoFlush()
```

AST · строки 791–802

```
793 Если (GDataHandle)
795   Вызывает GWriterState.Close(GDataHandle)
796   Если (GOnClose)
798     Вызывает GOnClose()
801 Записывает в GDataHandle значение 0
```

<a id="sym-1580710"></a>

## UE::Trace::Private::Writer_UpdateConnection

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 805 · function

```
bool UE::Trace::Private::Writer_UpdateConnection()
```

AST · строки 805–914

```
807 Объявляет — UPTRINT PendingDataHandle = AtomicLoadRelaxed(&GPendingDataHandle);
810 Если (GDataHandle && GWriterState.Update != nullptr)
812   Если (!GWriterState.Update(GDataHandle))
814     Вызывает Writer_CloseNoFlush()
818 Если (!PendingDataHandle)
820   Возвращает false
823 Объявляет — FProfilerScope _(__func__);
827 Объявляет — FWriterState PendingWriterState = GPendingWriterState;
831 Объявляет — static int32 CloseInertia = 0;
832 Если (PendingDataHandle == ~UPTRINT(0))
834   Если (CloseInertia <= 0)
835     Записывает в CloseInertia значение 2
837   Операция — --CloseInertia
838   Если (CloseInertia <= 0)
840     Вызывает Writer_Close()
841     Вызывает AtomicStoreRelaxed(&GPendingDataHandle, UPTRINT(0))
844   Возвращает true
848 Объявляет — uint32 SendFlags = uint32(PendingDataHandle >> 48ull);
849 Обновляет PendingDataHandle операцией &= с 0x0000'ffff'ffff'ffffull
852 Если (GDataHandle)
854   Вызывает PendingWriterState.Close(PendingDataHandle)
855   Вызывает Writer_ClearPendingHandle()
856   Возвращает false
860 Если (PendingWriterState.Update != nullptr)
862   Если (!PendingWriterState.Update(PendingDataHandle))
864     Вызывает PendingWriterState.Close(PendingDataHandle)
865     Вызывает Writer_ClearPendingHandle()
866     Возвращает false
870 Если (PendingWriterState.IsReady != nullptr && !PendingWriterState.IsReady(PendingDataHandle))
872   Возвращает false
876 Вызывает Writer_ClearPendingHandle()
879 Вызывает Writer_CreateGuid(&GTraceGuid)
881 Записывает в GWriterState значение PendingWriterState
882 Вызывает AtomicStoreRelease(&GDataHandle, PendingDataHandle)
883 Если (!Writer_SessionPrologue())
885   Возвращает false
889 Записывает в GTraceStatistics.BytesSent значение 0
892 Вызывает FEventNode::OnConnect()
893 Вызывает Writer_DescribeEvents(FEventNode::ReadNew())
896 Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_IMPORTANTS
897   Вызывает Writer_CacheOnConnect()
902 Вызывает Writer_CallbackOnConnect()
905 Если ((SendFlags & FSendFlags::ExcludeTail) == 0)
907   Вызывает Writer_TailOnConnect()
911 Записывает в GSyncPacketCountdown значение GNumSyncPackets
913 Возвращает true
```

<a id="sym-1580711"></a>

## UE::Trace::Private::Writer_SessionPrologue

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 917 · function

```
bool UE::Trace::Private::Writer_SessionPrologue()
```

AST · строки 917–1008

```
919 Если (!GDataHandle)
921   Возвращает false
924 Ветка препроцессора — #if TRACE_PRIVATE_BUFFER_SEND
925   Если (!GSendBuffer)
927     Записывает в GSendBuffer значение static_cast<uint8*>(Writer_MemoryAllocate(GSendBufferSize, 16))
928     Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
929       Вызывает AtomicAddRelaxed(&GTraceStatistics.FixedBufferAllocated, uint32(GSendBufferSize))
932   Записывает в GSendBufferCursor значение GSendBuffer
936 Операция — struct FHandshake { uint32 Magic = '2' | ('C' << 8) | ('R' << 16) | ('T' << 24); uint16 MetadataSize = uint16(MetadataSizeSum); uint16 MetadataField0 = uint16(sizeof(ControlPort) | (ControlPortFieldId << 8)); uint16 ControlPort = uint16(Writer_GetControlPort()); uint16 MetadataField1 = uint16(sizeof(FTraceGuid) | (SessionGuidFieldId << 8)); uint8 SessionGuid[16]; // Avoid padding uint16 MetadataField2 = uint16(sizeof(FTraceGuid) | (TraceGuidFieldId << 8)); uint8 TraceGuid[16]; // Avoid padding enum { MetadataSizeSum = 2 + 2 + 2 + 16 + 2 + 16, Size = MetadataSizeSum + 4 + 2, ControlPortFieldId = 0, SessionGuidFieldId = 1, TraceGuidFieldId = 2, }; }
955 Объявляет — FHandshake Handshake;
956 Вызывает memcpy(&Handshake.SessionGuid, &GSessionGuid, sizeof(FTraceGuid))
957 Вызывает memcpy(&Handshake.TraceGuid, &GTraceGuid, sizeof(FTraceGuid))
958 Объявляет — bool bOk = GWriterState.Write(GDataHandle, &Handshake, FHandshake::Size);
961 Объявляет — const struct { uint8 TransportVersion = ETransport::TidPacketSync; uint8 ProtocolVersion = EProtocol::Id; } TransportHeader;
965 Обновляет bOk операцией &= с GWriterState.Write(GDataHandle, &TransportHeader, sizeof(TransportHeader))
968 Если (bOk)
970   Объявляет — TBoundedRedirectScope<64> NewTraceBuffer;
971   Операция — UE_TRACE_MINIMAL_LOG($Trace, NewTrace, TraceLogChannel) << NewTrace.StartCycle(GStartCycle) << NewTrace.CycleFrequency(TimeGetFrequency()) << NewTrace.Endian(uint16(0x524d)) << NewTrace.PointerSize(uint8(sizeof(void*))) << NewTrace.StartDateTime(GStartDateTime)
978   Если (uint32 Size = NewTraceBuffer.GetSize())
980     Объявляет — uint8* Data = NewTraceBuffer.GetData();
982     Обновляет Data операцией -= с sizeof(FTidPacket)
983     Обновляет Size операцией += с sizeof(FTidPacket)
984     Объявляет — FTidPacket* Packet = (FTidPacket*)Data;
985     Записывает в Packet->ThreadId значение uint16(Writer_GetThreadId() & FTidPacketBase::ThreadIdMask)
986     Записывает в Packet->PacketSize значение uint16(Size)
989     Обновляет bOk операцией &= с GWriterState.Write(GDataHandle, Data, Size)
990     Ветка препроцессора — #if UE_TRACE_PACKET_VERIFICATION
991       Если (bOk)
993         Объявляет — const uint64 Serial = GPacketSerial++;
994         Обновляет bOk операцией &= с GWriterState.Write(GDataHandle, &Serial, sizeof(uint64))
1000 Если (!bOk)
1002   Вызывает UE_TRACE_ERRORMESSAGE(WriteError, GetLastErrorCode())
1003   Вызывает Writer_CloseNoFlush()
1004   Возвращает false
1007 Возвращает true
```

<a id="sym-1580712"></a>

## UE::Trace::Private::Writer_CallbackOnConnect

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1011 · function

```
void UE::Trace::Private::Writer_CallbackOnConnect()
```

AST · строки 1011–1031

```
1013 Если (!GOnConnection)
1015   Завершает вызов без значения
1020 Объявляет — FOnConnectRedirectScope OnConnectEvents;
1024 Вызывает GOnConnection()
1027 Вызывает Writer_EnumerateThreadEventsOnConnect()
1030 Вызывает Writer_DrainBufferList(ETransportTid::PseudoImportants, OnConnectEvents.Head)
```

<a id="sym-1580713"></a>

## UE::Trace::Private::Writer_SetUpdateCallback

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1040 · function

```
void UE::Trace::Private::Writer_SetUpdateCallback(OnUpdateFunc * Callback)
```

Передаёт управление AtomicStoreRelaxed с аргументами &GOnUpdate, Callback. Сам вызов записан как отдельная инструкция.

AST · строки 1040–1043

```
1042 Вызывает AtomicStoreRelaxed(&GOnUpdate, Callback)
```

<a id="sym-1580714"></a>

## UE::Trace::Private::Writer_WorkerUpdateInternal

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1046 · function

```
void UE::Trace::Private::Writer_WorkerUpdateInternal()
```

AST · строки 1046–1072

```
1048 Объявляет — FProfilerScope _(__func__);
1050 Вызывает Writer_UpdateControl()
1051 Вызывает Writer_UpdateConnection()
1052 Вызывает Writer_DescribeAnnounce()
1053 Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_IMPORTANTS
1054   Вызывает Writer_UpdateSharedBuffers()
1056 Вызывает Writer_DrainBuffers()
1057 Вызывает Writer_TraceStats(GTraceStatistics)
1058 Вызывает Writer_SendSync()
1060 Ветка препроцессора — #if TRACE_PRIVATE_BUFFER_SEND
1061   Объявляет — const uint32 FlushSendBufferCadenceMask = 8-1;
1062   Если ((++GUpdateCounter & FlushSendBufferCadenceMask) == 0 && GDataHandle != 0)
1064     Вызывает Writer_FlushSendBuffer()
1068 Если (OnUpdateFunc* OnUpdate = AtomicLoadRelaxed(&GOnUpdate))
1070   Вызывает OnUpdate()
```

<a id="sym-1580715"></a>

## UE::Trace::Private::Writer_WorkerUpdate

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1075 · function

```
void UE::Trace::Private::Writer_WorkerUpdate()
```

AST · строки 1075–1085

```
1077 Если (!AtomicCompareExchangeAcquire(&GUpdateInProgress, 1u, 0u))
1079   Завершает вызов без значения
1082 Вызывает Writer_WorkerUpdateInternal()
1084 Вызывает AtomicExchangeRelease(&GUpdateInProgress, 0u)
```

<a id="sym-1580716"></a>

## UE::Trace::Private::Writer_WorkerThread

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1088 · function

```
void UE::Trace::Private::Writer_WorkerThread()
```

AST · строки 1088–1119

```
1090 Вызывает ThreadRegister(TEXT("Trace"), 0, INT_MAX)
1093 Цикл с условием — while (!AtomicCompareExchangeAcquire(&GUpdateInProgress, 1u, 0u))
1094   Если (AtomicLoadRelaxed(&GWorkerThreadQuit))
1096     Завершает вызов без значения
1101 Вызывает Writer_SetBlockPoolLimit(GBlockPoolMaxSize)
1103 Вызывает AtomicExchangeRelease(&GUpdateInProgress, 0u)
1105 Объявляет — const double TicksToMS = 1000.0 / (double)TimeGetFrequency();
1107 Цикл с условием — while (!AtomicLoadRelaxed(&GWorkerThreadQuit))
1109   Объявляет — uint64 StartTime = TimeGetTimestamp();
1110   Вызывает Writer_WorkerUpdate()
1111   Объявляет — uint64 EndTime = TimeGetTimestamp();
1112   Объявляет — uint32 DurationMS = uint32(double(EndTime - StartTime) * TicksToMS);
1114   Вызывает ThreadSleep(DurationMS < GSleepTimeInMS ? GSleepTimeInMS - DurationMS : 0)
1118 Вызывает Writer_UnsetBlockPoolLimit()
```

<a id="sym-1580717"></a>

## UE::Trace::Private::Writer_WorkerCreate

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1122 · function

```
void UE::Trace::Private::Writer_WorkerCreate()
```

AST · строки 1122–1130

```
1124 Если (GWorkerThread || AtomicLoadRelaxed(&GWorkerThreadQuit))
1126   Завершает вызов без значения
1129 Записывает в GWorkerThread значение ThreadCreate("TraceWorker", Writer_WorkerThread)
```

<a id="sym-1580718"></a>

## UE::Trace::Private::Writer_WorkerJoin

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1133 · function

```
void UE::Trace::Private::Writer_WorkerJoin()
```

AST · строки 1133–1148

```
1135 Если (!GWorkerThread)
1137   Завершает вызов без значения
1140 Вызывает AtomicStoreRelaxed(&GWorkerThreadQuit, true)
1142 Вызывает ThreadJoin(GWorkerThread)
1143 Вызывает ThreadDestroy(GWorkerThread)
1145 Вызывает Writer_WorkerUpdate()
1147 Записывает в GWorkerThread значение 0
```

<a id="sym-1580719"></a>

## UE::Trace::Private::Writer_InternalInitializeImpl

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1153 · function

```
void UE::Trace::Private::Writer_InternalInitializeImpl()
```

AST · строки 1153–1172

```
1155 Если (AtomicLoadRelaxed(&GInitialized))
1157   Завершает вызов без значения
1160 Записывает в GStartDateTime значение std::chrono::duration_cast<std::chrono::duration<double>> (std::chrono::system_clock::now().time_since_epoch()).count()
1163 Записывает в GStartCycle значение TimeGetTimestamp()
1165 Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_IMPORTANTS
1166   Вызывает Writer_InitializeSharedBuffers()
1168 Вызывает Writer_InitializePool()
1169 Вызывает Writer_InitializeControl()
1171 Вызывает AtomicStoreRelaxed(&GInitialized, true)
```

<a id="sym-1580720"></a>

## UE::Trace::Private::Writer_InternalShutdown

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1175 · function

```
void UE::Trace::Private::Writer_InternalShutdown()
```

AST · строки 1175–1206

```
1177 Если (!AtomicLoadRelaxed(&GInitialized))
1179   Завершает вызов без значения
1182 Вызывает Writer_WorkerJoin()
1183 Вызывает Writer_Close()
1185 Вызывает Writer_ShutdownControl()
1186 Вызывает Writer_ShutdownPool()
1187 Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_IMPORTANTS
1188   Вызывает Writer_ShutdownSharedBuffers()
1189   Вызывает Writer_ShutdownCache()
1191 Вызывает Writer_ShutdownTail()
1193 Ветка препроцессора — #if TRACE_PRIVATE_BUFFER_SEND
1194   Если (GSendBuffer)
1196     Вызывает Writer_MemoryFree(GSendBuffer, GSendBufferSize)
1197     Ветка препроцессора — #if TRACE_PRIVATE_STATISTICS
1198       Вызывает AtomicSubRelaxed(&GTraceStatistics.FixedBufferAllocated, uint32(GSendBufferSize))
1200     Записывает в GSendBuffer значение nullptr
1201     Записывает в GSendBufferCursor значение nullptr
1205 Вызывает AtomicStoreRelaxed(&GInitialized, false)
```

<a id="sym-1580721"></a>

## UE::Trace::Private::Writer_InternalInitialize

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1209 · function

```
void UE::Trace::Private::Writer_InternalInitialize()
```

AST · строки 1209–1234

```
1211 Объявляет — using namespace Private;
1213 Если (AtomicLoadRelaxed(&GInitialized))
1215   Завершает вызов без значения
1218 Объявляет — static struct FInitializer { FInitializer() { Writer_InternalInitializeImpl(); } ~FInitializer() { /* We'll not shut anything down here so we can hopefully capture * any subsequent events. However, we will shutdown the worker * thread and leave it for something else to call update() (mem * tracing at time of writing). Windows will have already done * this implicitly in ExitProcess() anyway. */ Writer_WorkerJoin(); } } Initializer;
```

<a id="sym-1580722"></a>

## UE::Trace::Private::Writer_InternalInitialize::FInitializer::FInitializer

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1220 · function

```
UE::Trace::Private::Writer_InternalInitialize::FInitializer::FInitializer()
```

Передаёт управление Writer_InternalInitializeImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1220–1223

```
1222 Вызывает Writer_InternalInitializeImpl()
```

<a id="sym-1580723"></a>

## UE::Trace::Private::Writer_InternalInitialize::FInitializer::~FInitializer

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1224 · function

```
UE::Trace::Private::Writer_InternalInitialize::FInitializer::~FInitializer()
```

Передаёт управление Writer_WorkerJoin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1224–1232

```
1231 Вызывает Writer_WorkerJoin()
```

<a id="sym-1580724"></a>

## UE::Trace::Private::Writer_Initialize

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1237 · function

```
void UE::Trace::Private::Writer_Initialize(const FInitializeDesc & Desc)
```

AST · строки 1237–1282

```
1240 Записывает в FProfilerScope::OnScopeBegin значение Desc.OnScopeBeginFunc
1241 Записывает в FProfilerScope::OnScopeEnd значение Desc.OnScopeEndFunc
1243 Объявляет — FProfilerScope _(__func__);
1244 Записывает в GBlockPoolMaxSize значение Desc.BlockPoolMaxSize
1246 Вызывает Writer_InitializeTail(Desc.TailSizeBytes)
1248 Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_IMPORTANTS
1249   Если (Desc.bUseImportantCache)
1251     Вызывает Writer_InitializeCache()
1255 Если (Desc.ThreadSleepTimeInMS != 0)
1257   Записывает в GSleepTimeInMS значение Desc.ThreadSleepTimeInMS
1260 Если (Desc.bUseWorkerThread)
1262   Вызывает Writer_WorkerCreate()
1266 Если (!Desc.SessionGuid[0] & !Desc.SessionGuid[1] & !Desc.SessionGuid[2] & !Desc.SessionGuid[3])
1268   Вызывает Writer_CreateGuid(&GSessionGuid)
1270 Иначе
1272   Вызывает memcpy(&GSessionGuid, &Desc.SessionGuid, sizeof(FTraceGuid))
1276 Записывает в GOnConnection значение Desc.OnConnectionFunc
1277 Вызывает AtomicStoreRelaxed(&GOnUpdate, Desc.OnUpdateFunc)
1278 Записывает в GOnClose значение Desc.OnCloseFunc
1281 Вызывает AtomicStoreRelease(&GUpdateInProgress, uint32(0))
```

<a id="sym-1580725"></a>

## UE::Trace::Private::Writer_Shutdown

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1285 · function

```
void UE::Trace::Private::Writer_Shutdown()
```

Передаёт управление Writer_InternalShutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1285–1288

```
1287 Вызывает Writer_InternalShutdown()
```

<a id="sym-1580726"></a>

## UE::Trace::Private::Writer_Update

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1291 · function

```
void UE::Trace::Private::Writer_Update()
```

AST · строки 1291–1297

```
1293 Если (!GWorkerThread)
1295   Вызывает Writer_WorkerUpdate()
```

<a id="sym-1580727"></a>

## UE::Trace::Private::Writer_PackSendFlags

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1300 · function

```
UPTRINT UE::Trace::Private::Writer_PackSendFlags(UPTRINT DataHandle,uint32 Flags)
```

AST · строки 1300–1316

```
1309 Если (DataHandle & 0xffff'0000'0000'0000ull)
1311   Вызывает GWriterState.Close(DataHandle)
1312   Возвращает 0
1315 Возвращает DataHandle | (UPTRINT(Flags) << 48ull)
```

<a id="sym-1580728"></a>

## UE::Trace::Private::Writer_SetPendingHandle

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1319 · function

```
bool UE::Trace::Private::Writer_SetPendingHandle(UPTRINT NewHandle,IoWriteFunc Write,IoCloseFunc Close,IoUpdateFunc Update=nullptr,IoIsReadyFunc IsReady=nullptr)
```

AST · строки 1319–1332

```
1321 Объявляет — FLock Lock(&GPendingWriterLock);
1322 Если (AtomicLoadAcquire(&GPendingDataHandle))
1325   Возвращает false
1329 Записывает в GPendingWriterState значение {Write, Close, Update, IsReady}
1330 Вызывает AtomicStoreRelease(&GPendingDataHandle, NewHandle)
1331 Возвращает true
```

<a id="sym-1580729"></a>

## UE::Trace::Private::Writer_ClearPendingHandle

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1335 · function

```
void UE::Trace::Private::Writer_ClearPendingHandle()
```

AST · строки 1335–1340

```
1337 Объявляет — FLock Lock(&GPendingWriterLock);
1338 Записывает в GPendingWriterState значение {nullptr, nullptr, nullptr, nullptr}
1339 Вызывает AtomicStoreRelease(&GPendingDataHandle, UPTRINT(0))
```

<a id="sym-1580730"></a>

## UE::Trace::Private::Writer_SendTo

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1343 · function

```
bool UE::Trace::Private::Writer_SendTo(const ANSICHAR * Host,uint32 Flags,uint32 Port)
```

AST · строки 1343–1372

```
1345 Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_TCP
1346   Если (AtomicLoadRelaxed(&GPendingDataHandle))
1348     Возвращает false
1351   Вызывает Writer_InternalInitialize()
1353   Записывает в Port значение Port ? Port : 1981
1354   Объявляет — UPTRINT DataHandle = TcpSocketConnect(Host, uint16(Port));
1355   Если (!DataHandle)
1357     Вызывает UE_TRACE_ERRORMESSAGE_F(ConnectError, GetLastErrorCode(), "Connecting to host (%s:%u)", Host, Port)
1358     Возвращает false
1361   Записывает в DataHandle значение Writer_PackSendFlags(DataHandle, Flags)
1362   Если (!DataHandle)
1364     Вызывает UE_TRACE_MESSAGE(ConnectError, "Handle was unexpectedly using MSB flags.")
1365     Возвращает false
1368   Возвращает Writer_SetPendingHandle(DataHandle, &IoWrite, &IoClose)
1369   Ветка препроцессора — #else
1370     Возвращает false
```

<a id="sym-1580731"></a>

## UE::Trace::Private::Writer_WriteTo

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1375 · function

```
bool UE::Trace::Private::Writer_WriteTo(const ANSICHAR * Path,uint32 Flags)
```

AST · строки 1375–1402

```
1377 Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_FILE
1378   Если (AtomicLoadRelaxed(&GPendingDataHandle))
1380     Возвращает false
1383   Вызывает Writer_InternalInitialize()
1385   Объявляет — UPTRINT DataHandle = FileOpen(Path);
1386   Если (!DataHandle)
1388     Вызывает UE_TRACE_ERRORMESSAGE_F(FileOpenError, GetLastErrorCode(), "Opening file (%s)", Path)
1389     Возвращает false
1392   Записывает в DataHandle значение Writer_PackSendFlags(DataHandle, Flags)
1393   Если (!DataHandle)
1395     Возвращает false
1398   Возвращает Writer_SetPendingHandle(DataHandle, &IoWrite, &IoClose)
1399   Ветка препроцессора — #else
1400     Возвращает false
```

<a id="sym-1580732"></a>

## UE::Trace::Private::Writer_RelayTo

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1405 · function

```
bool UE::Trace::Private::Writer_RelayTo(UPTRINT InHandle,IoWriteFunc WriteFunc,IoCloseFunc CloseFunc,uint16 Flags)
```

AST · строки 1405–1422

```
1407 Если (AtomicLoadRelaxed(&GPendingDataHandle))
1409   Возвращает false
1412 Вызывает Writer_InternalInitialize()
1414 Объявляет — UPTRINT DataHandle = InHandle;
1415 Записывает в DataHandle значение Writer_PackSendFlags(DataHandle, Flags)
1416 Если (!DataHandle)
1418   Возвращает false
1421 Возвращает Writer_SetPendingHandle(DataHandle, WriteFunc, CloseFunc)
```

<a id="sym-1580733"></a>

## UE::Trace::Private::WorkerUpdateLock::WorkerUpdateLock

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1427 · function

```
UE::Trace::Private::WorkerUpdateLock::WorkerUpdateLock()
```

AST · строки 1427–1441

```
1429 Записывает в CyclesPerSecond значение TimeGetFrequency()
1430 Записывает в StartSeconds значение GetTime()
1432 Цикл с условием — while (!AtomicCompareExchangeAcquire(&GUpdateInProgress, 1u, 0u))
1434   Вызывает ThreadSleep(0)
1436   Если (TimedOut())
1438     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1580734"></a>

## UE::Trace::Private::WorkerUpdateLock::~WorkerUpdateLock

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1443 · function

```
UE::Trace::Private::WorkerUpdateLock::~WorkerUpdateLock()
```

Передаёт управление AtomicExchangeRelease с аргументами &GUpdateInProgress, 0u. Сам вызов записан как отдельная инструкция.

AST · строки 1443–1446

```
1445 Вызывает AtomicExchangeRelease(&GUpdateInProgress, 0u)
```

<a id="sym-1580735"></a>

## UE::Trace::Private::WorkerUpdateLock::GetTime

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1448 · function

```
double UE::Trace::Private::WorkerUpdateLock::GetTime()
```

AST · строки 1448–1451

```
1450 Возвращает static_cast<double>(TimeGetTimestamp()) / static_cast<double>(CyclesPerSecond)
```

<a id="sym-1580736"></a>

## UE::Trace::Private::WorkerUpdateLock::TimedOut

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1453 · function

```
bool UE::Trace::Private::WorkerUpdateLock::TimedOut()
```

AST · строки 1453–1457

```
1455 Объявляет — const double WaitTime = GetTime() - StartSeconds;
1456 Возвращает WaitTime > MaxWaitSeconds
```

<a id="sym-1580737"></a>

## UE::Trace::Private::TStashGlobal::TStashGlobal

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1468 · function

```
UE::Trace::Private::TStashGlobal::TStashGlobal(Type & Global)
```

AST · строки 1468–1473

```
1469 Инициализирует — : Variable(Global) , Stashed(Global)
1472 Записывает в Variable значение {}
```

<a id="sym-1580738"></a>

## UE::Trace::Private::TStashGlobal::TStashGlobal

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1475 · function

```
UE::Trace::Private::TStashGlobal::TStashGlobal(Type & Global,const Type & Value)
```

AST · строки 1475–1480

```
1476 Инициализирует — : Variable(Global) , Stashed(Global)
1479 Записывает в Variable значение Value
```

<a id="sym-1580739"></a>

## UE::Trace::Private::TStashGlobal::~TStashGlobal

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1482 · function

```
UE::Trace::Private::TStashGlobal::~TStashGlobal()
```

Выполняет присваивание Variable из Stashed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1482–1485

```
1484 Записывает в Variable значение Stashed
```

<a id="sym-1580740"></a>

## UE::Trace::Private::Writer_WriteSnapshot

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1513 · function

```
bool UE::Trace::Private::Writer_WriteSnapshot(const FSnapshotTarget & Target)
```

AST · строки 1513–1620

```
1515 Если (!Writer_IsTailing())
1517   Возвращает false
1520 Объявляет — WorkerUpdateLock UpdateLock;
1524 Если (UpdateLock.TimedOut())
1526   Возвращает false
1542 Вызывает Writer_WorkerUpdateInternal()
1546 Вызывает Writer_FlushSendBuffer()
1549 Объявляет — const bool bExistingDataHandle = GDataHandle != 0;
1551 Объявляет — TStashGlobal DataHandle(GDataHandle);
1552 Объявляет — TStashGlobal StateWrite(GWriterState.Write);
1553 Объявляет — TStashGlobal StateClose(GWriterState.Close);
1554 Объявляет — TStashGlobal StateUpdate(GWriterState.Update);
1555 Объявляет — TStashGlobal StateIsReady(GWriterState.IsReady);
1556 Объявляет — TStashGlobal SyncPacketCountdown(GSyncPacketCountdown, GNumSyncPackets);
1557 Объявляет — TStashGlobal TraceStatistics(GTraceStatistics);
1559 Записывает в GWriterState значение { &IoWrite, &IoClose, nullptr, nullptr }
1561 Если (Target.Type == FSnapshotTarget::EType::FileTarget)
1563   Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_FILE
1565     Записывает в GDataHandle значение FileOpen(Target.File.Path)
1568 Иначе
1570   Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_TCP
1572     Объявляет — const uint32 Port = Target.Host.Port ? Target.Host.Port : 1981;
1573     Записывает в GDataHandle значение TcpSocketConnect(Target.Host.Host, uint16(Port))
1574     Если (!GDataHandle)
1576       Возвращает false
1578     Записывает в GDataHandle значение Writer_PackSendFlags(GDataHandle, 0)
1583 Если (!GDataHandle || !Writer_SessionPrologue())
1585   Вызывает UE_TRACE_ERRORMESSAGE(FileOpenError, GetLastErrorCode())
1586   Если (bExistingDataHandle)
1588     Вызывает UE_TRACE_MESSAGE(Display, "Creating a snapshot during ongoing trace " "is known to fail on some combinations of platforms and hardware.")
1591   Возвращает false
1595 Вызывает Writer_DescribeEvents(FEventNode::Read())
1598 Ветка препроцессора — #if TRACE_PRIVATE_ALLOW_IMPORTANTS
1599   Вызывает Writer_CacheOnConnect()
1604 Вызывает Writer_CallbackOnConnect()
1607 Вызывает Writer_TailOnConnect(Target.MaxTailSize)
1610 Записывает в GSyncPacketCountdown значение GNumSyncPackets
1611 Цикл с условием — while (GSyncPacketCountdown > 0)
1613   Вызывает Writer_SendSync()
1616 Вызывает Writer_Close()
1619 Возвращает true
```

<a id="sym-1580741"></a>

## UE::Trace::Private::Writer_WriteSnapshotTo

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1623 · function

```
bool UE::Trace::Private::Writer_WriteSnapshotTo(const ANSICHAR * Path,uint32 MaxTailSize)
```

AST · строки 1623–1630

```
1625 Объявляет — FSnapshotTarget Target;
1626 Записывает в Target.Type значение FSnapshotTarget::EType::FileTarget
1627 Записывает в Target.MaxTailSize значение MaxTailSize
1628 Записывает в Target.File.Path значение Path
1629 Возвращает Writer_WriteSnapshot(Target)
```

<a id="sym-1580742"></a>

## UE::Trace::Private::Writer_SendSnapshotTo

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1633 · function

```
bool UE::Trace::Private::Writer_SendSnapshotTo(const ANSICHAR * Host,uint32 Port,uint32 MaxTailSize)
```

AST · строки 1633–1641

```
1635 Объявляет — FSnapshotTarget Target;
1636 Записывает в Target.Type значение FSnapshotTarget::EType::HostTarget
1637 Записывает в Target.MaxTailSize значение MaxTailSize
1638 Записывает в Target.Host.Host значение Host
1639 Записывает в Target.Host.Port значение Port
1640 Возвращает Writer_WriteSnapshot(Target)
```

<a id="sym-1580743"></a>

## UE::Trace::Private::Writer_IsTracing

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1644 · function

```
bool UE::Trace::Private::Writer_IsTracing()
```

AST · строки 1644–1647

```
1646 Возвращает AtomicLoadRelaxed(&GDataHandle) != 0 || AtomicLoadRelaxed(&GPendingDataHandle) != 0
```

<a id="sym-1580744"></a>

## UE::Trace::Private::Writer_IsTracingTo

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1650 · function

```
bool UE::Trace::Private::Writer_IsTracingTo(uint32 (& OutSessionGuid)[4],uint32 (& OutTraceGuid)[4])
```

AST · строки 1650–1659

```
1652 Если (Writer_IsTracing())
1654   Вызывает memcpy(&OutSessionGuid, &GSessionGuid, sizeof(OutSessionGuid))
1655   Вызывает memcpy(&OutTraceGuid, &GTraceGuid, sizeof(OutTraceGuid))
1656   Возвращает true
1658 Возвращает false
```

<a id="sym-1580745"></a>

## UE::Trace::Private::Writer_Stop

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1662 · function

```
bool UE::Trace::Private::Writer_Stop()
```

AST · строки 1662–1671

```
1664 Если (GPendingDataHandle || !GDataHandle)
1666   Возвращает false
1669 Вызывает AtomicStoreRelaxed(&GPendingDataHandle, ~UPTRINT(0))
1670 Возвращает true
```

<a id="sym-1580746"></a>

## UE::Trace::Private::Writer_Panic

Source/Runtime/TraceLog/Private/Trace/Writer.cpp, строка 1674 · function

```
void UE::Trace::Private::Writer_Panic()
```

AST · строки 1674–1686

```
1676 Вызывает AtomicStoreRelease(&GWorkerThreadQuit, true)
1677 Если (GWorkerThread && GWorkerThread != Writer_GetThreadId())
1679   Вызывает ThreadDestroy(GWorkerThread)
1683 Вызывает AtomicStoreRelease(&GUpdateInProgress, 1u)
1684 Записывает в GWorkerThread значение 0
1685 Вызывает UE_TRACE_MESSAGE(PanicError, "Trace has encountered a catastrophic failure. Tracing will be unavailable for the rest of the process lifetime.")
```

<a id="sym-1580747"></a>

## UE::Trace::Private::AtomicLoadRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 21 · prototype

```
Type UE::Trace::Private::AtomicLoadRelaxed(Type volatile * Source)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580764)

<a id="sym-1580748"></a>

## UE::Trace::Private::AtomicLoadAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 22 · prototype

```
Type UE::Trace::Private::AtomicLoadAcquire(Type volatile * Source)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580765)

<a id="sym-1580749"></a>

## UE::Trace::Private::AtomicStoreRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 23 · prototype

```
void UE::Trace::Private::AtomicStoreRelaxed(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580766)

<a id="sym-1580750"></a>

## UE::Trace::Private::AtomicStoreRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 24 · prototype

```
void UE::Trace::Private::AtomicStoreRelease(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580767)

<a id="sym-1580751"></a>

## UE::Trace::Private::AtomicExchangeAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 25 · prototype

```
Type UE::Trace::Private::AtomicExchangeAcquire(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580768)

<a id="sym-1580752"></a>

## UE::Trace::Private::AtomicExchangeRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 26 · prototype

```
Type UE::Trace::Private::AtomicExchangeRelease(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580769)

<a id="sym-1580753"></a>

## UE::Trace::Private::AtomicCompareExchangeRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 27 · prototype

```
bool UE::Trace::Private::AtomicCompareExchangeRelaxed(Type volatile * Target,Type New,Type Expected)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580770)

<a id="sym-1580754"></a>

## UE::Trace::Private::AtomicCompareExchangeAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 28 · prototype

```
bool UE::Trace::Private::AtomicCompareExchangeAcquire(Type volatile * Target,Type New,Type Expected)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580771)

<a id="sym-1580755"></a>

## UE::Trace::Private::AtomicCompareExchangeRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 29 · prototype

```
bool UE::Trace::Private::AtomicCompareExchangeRelease(Type volatile * Target,Type New,Type Expected)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580772)

<a id="sym-1580756"></a>

## UE::Trace::Private::AtomicAddRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 30 · prototype

```
Type UE::Trace::Private::AtomicAddRelaxed(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580773)

<a id="sym-1580757"></a>

## UE::Trace::Private::AtomicAddRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 31 · prototype

```
Type UE::Trace::Private::AtomicAddRelease(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580775)

<a id="sym-1580758"></a>

## UE::Trace::Private::AtomicAddAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 32 · prototype

```
Type UE::Trace::Private::AtomicAddAcquire(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580774)

<a id="sym-1580759"></a>

## UE::Trace::Private::AtomicSubRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 33 · prototype

```
Type UE::Trace::Private::AtomicSubRelaxed(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580776)

<a id="sym-1580760"></a>

## UE::Trace::Private::AtomicSubRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 34 · prototype

```
Type UE::Trace::Private::AtomicSubRelease(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580778)

<a id="sym-1580761"></a>

## UE::Trace::Private::AtomicSubAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 35 · prototype

```
Type UE::Trace::Private::AtomicSubAcquire(Type volatile * Target,Type Value)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580777)

<a id="sym-1580762"></a>

## UE::Trace::Private::PlatformYield

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 36 · prototype

```
void UE::Trace::Private::PlatformYield()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580763)

<a id="sym-1580763"></a>

## UE::Trace::Private::PlatformYield

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 39 · function

```
void UE::Trace::Private::PlatformYield()
```

AST · строки 39–55

```
41 Ветка препроцессора — #if TRACE_PRIVATE_THREAD_YIELD
42   Объявляет — extern void ThreadYield();
43   Вызывает ThreadYield()
44   Ветка препроцессора — #elif PLATFORM_USE_SSE2_FOR_THREAD_YIELD
45     Вызывает _mm_pause()
46     Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
47       Ветка препроцессора — # if defined(_MSC_VER) && !defined(__clang__) // MSVC
48         Вызывает __yield()
49         Ветка препроцессора — # else
50           Вызывает __builtin_arm_yield()
52       Ветка препроцессора — #else
53         Операция — #error Unsupported architecture!
```

<a id="sym-1580764"></a>

## UE::Trace::Private::AtomicLoadRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 59 · function

```
Type UE::Trace::Private::AtomicLoadRelaxed(Type volatile * Source)
```

AST · строки 59–63

```
61 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Source;
62 Возвращает T->load(std::memory_order_relaxed)
```

<a id="sym-1580765"></a>

## UE::Trace::Private::AtomicLoadAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 67 · function

```
Type UE::Trace::Private::AtomicLoadAcquire(Type volatile * Source)
```

AST · строки 67–71

```
69 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Source;
70 Возвращает T->load(std::memory_order_acquire)
```

<a id="sym-1580766"></a>

## UE::Trace::Private::AtomicStoreRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 75 · function

```
void UE::Trace::Private::AtomicStoreRelaxed(Type volatile * Target,Type Value)
```

AST · строки 75–79

```
77 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
78 Вызывает T->store(Value, std::memory_order_relaxed)
```

<a id="sym-1580767"></a>

## UE::Trace::Private::AtomicStoreRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 83 · function

```
void UE::Trace::Private::AtomicStoreRelease(Type volatile * Target,Type Value)
```

AST · строки 83–87

```
85 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
86 Вызывает T->store(Value, std::memory_order_release)
```

<a id="sym-1580768"></a>

## UE::Trace::Private::AtomicExchangeAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 91 · function

```
Type UE::Trace::Private::AtomicExchangeAcquire(Type volatile * Target,Type Value)
```

AST · строки 91–95

```
93 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
94 Возвращает T->exchange(Value, std::memory_order_acquire)
```

<a id="sym-1580769"></a>

## UE::Trace::Private::AtomicExchangeRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 99 · function

```
Type UE::Trace::Private::AtomicExchangeRelease(Type volatile * Target,Type Value)
```

AST · строки 99–103

```
101 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
102 Возвращает T->exchange(Value, std::memory_order_release)
```

<a id="sym-1580770"></a>

## UE::Trace::Private::AtomicCompareExchangeRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 107 · function

```
bool UE::Trace::Private::AtomicCompareExchangeRelaxed(Type volatile * Target,Type New,Type Expected)
```

AST · строки 107–111

```
109 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
110 Возвращает T->compare_exchange_weak(Expected, New, std::memory_order_relaxed)
```

<a id="sym-1580771"></a>

## UE::Trace::Private::AtomicCompareExchangeAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 115 · function

```
bool UE::Trace::Private::AtomicCompareExchangeAcquire(Type volatile * Target,Type New,Type Expected)
```

AST · строки 115–119

```
117 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
118 Возвращает T->compare_exchange_weak(Expected, New, std::memory_order_acquire)
```

<a id="sym-1580772"></a>

## UE::Trace::Private::AtomicCompareExchangeRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 123 · function

```
bool UE::Trace::Private::AtomicCompareExchangeRelease(Type volatile * Target,Type New,Type Expected)
```

AST · строки 123–127

```
125 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
126 Возвращает T->compare_exchange_weak(Expected, New, std::memory_order_release)
```

<a id="sym-1580773"></a>

## UE::Trace::Private::AtomicAddRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 131 · function

```
Type UE::Trace::Private::AtomicAddRelaxed(Type volatile * Target,Type Value)
```

AST · строки 131–135

```
133 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
134 Возвращает T->fetch_add(Value, std::memory_order_relaxed)
```

<a id="sym-1580774"></a>

## UE::Trace::Private::AtomicAddAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 139 · function

```
Type UE::Trace::Private::AtomicAddAcquire(Type volatile * Target,Type Value)
```

AST · строки 139–143

```
141 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
142 Возвращает T->fetch_add(Value, std::memory_order_acquire)
```

<a id="sym-1580775"></a>

## UE::Trace::Private::AtomicAddRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 147 · function

```
Type UE::Trace::Private::AtomicAddRelease(Type volatile * Target,Type Value)
```

AST · строки 147–151

```
149 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
150 Возвращает T->fetch_add(Value, std::memory_order_release)
```

<a id="sym-1580776"></a>

## UE::Trace::Private::AtomicSubRelaxed

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 155 · function

```
Type UE::Trace::Private::AtomicSubRelaxed(Type volatile * Target,Type Value)
```

AST · строки 155–159

```
157 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
158 Возвращает T->fetch_sub(Value, std::memory_order_relaxed)
```

<a id="sym-1580777"></a>

## UE::Trace::Private::AtomicSubAcquire

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 163 · function

```
Type UE::Trace::Private::AtomicSubAcquire(Type volatile * Target,Type Value)
```

AST · строки 163–167

```
165 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
166 Возвращает T->fetch_sub(Value, std::memory_order_acquire)
```

<a id="sym-1580778"></a>

## UE::Trace::Private::AtomicSubRelease

Source/Runtime/TraceLog/Public/Trace/Detail/Atomic.h, строка 171 · function

```
Type UE::Trace::Private::AtomicSubRelease(Type volatile * Target,Type Value)
```

AST · строки 171–175

```
173 Объявляет — std::atomic<Type>* T = (std::atomic<Type>*) Target;
174 Возвращает T->fetch_sub(Value, std::memory_order_release)
```

<a id="sym-1580779"></a>

## UE::Trace::FChannel::Iter::~Iter

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 37 · prototype

```
UE::Trace::FChannel::Iter::~Iter()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580049)

<a id="sym-1580780"></a>

## UE::Trace::FChannel::Iter::GetNext

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 38 · prototype

```
const FChannel * UE::Trace::FChannel::Iter::GetNext()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580050)

<a id="sym-1580781"></a>

## UE::Trace::FChannel::Setup

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 57 · prototype

```
void UE::Trace::FChannel::Setup(const ANSICHAR * InChannelName,const InitArgs & Args)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580052)

Комментарий исходника

```
Initializes a channel. Used by channel macros, do no use directly.
```

<a id="sym-1580782"></a>

## UE::Trace::FChannel::OnToggle

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 66 · function

```
bool UE::Trace::FChannel::OnToggle(bool bNewState,const TCHAR ** OutReason)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-1580783"></a>

## UE::Trace::FChannel::OnToggled

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 74 · function

```
void UE::Trace::FChannel::OnToggled(bool bNewState)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1580784"></a>

## UE::Trace::FChannel::Toggle

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 84 · prototype

```
bool UE::Trace::FChannel::Toggle(bool bEnabled,const TCHAR ** OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580061)

Комментарий исходника

```
Toggles the channel state (on/off). If the channel could not be toggled an optional
deny reason can be accessed.

@param bEnabled Requested state
@param OutReason Optional string pointer. Will contain deny reason on failure.
@return New channel state
```

<a id="sym-1580785"></a>

## UE::Trace::FChannel::Initialize

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 86 · prototype

```
void UE::Trace::FChannel::Initialize()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580054)

<a id="sym-1580786"></a>

## UE::Trace::FChannel::ReadNew

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 87 · prototype

```
Iter UE::Trace::FChannel::ReadNew()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580051)

<a id="sym-1580787"></a>

## UE::Trace::FChannel::Announce

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 88 · prototype

```
void UE::Trace::FChannel::Announce() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580053)

<a id="sym-1580788"></a>

## UE::Trace::FChannel::Toggle

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 89 · prototype

```
bool UE::Trace::FChannel::Toggle(const ANSICHAR * ChannelName,bool bEnabled)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580063)

<a id="sym-1580789"></a>

## UE::Trace::FChannel::ToggleAll

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 90 · prototype

```
void UE::Trace::FChannel::ToggleAll(bool bEnabled)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580055)

<a id="sym-1580790"></a>

## UE::Trace::FChannel::PanicDisableAll

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 91 · prototype

```
void UE::Trace::FChannel::PanicDisableAll()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580057)

<a id="sym-1580791"></a>

## UE::Trace::FChannel::FindChannel

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 92 · prototype

```
FChannel * UE::Trace::FChannel::FindChannel(const ANSICHAR * ChannelName)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580058)

<a id="sym-1580792"></a>

## UE::Trace::FChannel::FindChannel

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 93 · prototype

```
FChannel * UE::Trace::FChannel::FindChannel(FChannelId ChannelId)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580059)

<a id="sym-1580793"></a>

## UE::Trace::FChannel::EnumerateChannels

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 94 · prototype

```
void UE::Trace::FChannel::EnumerateChannels(ChannelIterCallback Func,void * User)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580060)

<a id="sym-1580794"></a>

## UE::Trace::FChannel::IsEnabled

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 95 · prototype

```
bool UE::Trace::FChannel::IsEnabled() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580802)

<a id="sym-1580795"></a>

## UE::Trace::FChannel::IsReadOnly

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 96 · function

```
bool UE::Trace::FChannel::IsReadOnly() const
```

AST · строки 96–96

```
96 Возвращает Args.bReadOnly
```

<a id="sym-1580796"></a>

## UE::Trace::FChannel::GetName

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 97 · prototype

```
uint32 UE::Trace::FChannel::GetName(const ANSICHAR ** OutName) const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580801)

<a id="sym-1580797"></a>

## UE::Trace::FChannel::operator bool

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 98 · prototype

```
UE::Trace::FChannel::operator bool() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580803)

<a id="sym-1580798"></a>

## UE::Trace::FChannel::operator |

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 99 · prototype

```
bool UE::Trace::FChannel::operator |(const FChannel & Rhs) const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580804)

<a id="sym-1580799"></a>

## UE::Trace::FChannel::ToggleInternal

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 102 · prototype

```
bool UE::Trace::FChannel::ToggleInternal(bool bEnabled,bool bIssueCallback,const TCHAR ** OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580062)

<a id="sym-1580800"></a>

## UE::Trace::FChannel::ToggleAllInternal

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 103 · prototype

```
void UE::Trace::FChannel::ToggleAllInternal(bool bEnabled,bool bIssueCallback)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580056)

<a id="sym-1580801"></a>

## UE::Trace::FChannel::GetName

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.h, строка 117 · function

```
uint32 UE::Trace::FChannel::GetName(const ANSICHAR ** OutName) const
```

AST · строки 117–125

```
119 Если (OutName != nullptr)
121   Записывает в *OutName значение Name.Ptr
122   Возвращает Name.Len
124 Возвращает 0
```

<a id="sym-1580802"></a>

## UE::Trace::FChannel::IsEnabled

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.inl, строка 16 · function

```
bool UE::Trace::FChannel::IsEnabled() const
```

AST · строки 16–19

```
18 Возвращает Private::AtomicLoadRelaxed((volatile int32*) &Enabled) >= 0
```

<a id="sym-1580803"></a>

## UE::Trace::FChannel::operator bool

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.inl, строка 22 · function

```
UE::Trace::FChannel::operator bool() const
```

Возвращает результат IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–25

```
24 Возвращает IsEnabled()
```

<a id="sym-1580804"></a>

## UE::Trace::FChannel::operator |

Source/Runtime/TraceLog/Public/Trace/Detail/Channel.inl, строка 28 · function

```
bool UE::Trace::FChannel::operator |(const FChannel & Rhs) const
```

AST · строки 28–31

```
30 Возвращает IsEnabled() && Rhs.IsEnabled()
```

<a id="sym-1580805"></a>

## UE::Trace::Private::FEventNode::FIter::GetNext

Source/Runtime/TraceLog/Public/Trace/Detail/EventNode.h, строка 47 · prototype

```
const FEventNode * UE::Trace::Private::FEventNode::FIter::GetNext()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580181)

<a id="sym-1580806"></a>

## UE::Trace::Private::FEventNode::Read

Source/Runtime/TraceLog/Public/Trace/Detail/EventNode.h, строка 51 · prototype

```
FIter UE::Trace::Private::FEventNode::Read()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580182)

<a id="sym-1580807"></a>

## UE::Trace::Private::FEventNode::ReadNew

Source/Runtime/TraceLog/Public/Trace/Detail/EventNode.h, строка 52 · prototype

```
FIter UE::Trace::Private::FEventNode::ReadNew()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580183)

<a id="sym-1580808"></a>

## UE::Trace::Private::FEventNode::OnConnect

Source/Runtime/TraceLog/Public/Trace/Detail/EventNode.h, строка 53 · prototype

```
void UE::Trace::Private::FEventNode::OnConnect()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580187)

<a id="sym-1580809"></a>

## UE::Trace::Private::FEventNode::Initialize

Source/Runtime/TraceLog/Public/Trace/Detail/EventNode.h, строка 54 · prototype

```
uint32 UE::Trace::Private::FEventNode::Initialize(const FEventInfo * InInfo)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580184)

<a id="sym-1580810"></a>

## UE::Trace::Private::FEventNode::Describe

Source/Runtime/TraceLog/Public/Trace/Detail/EventNode.h, строка 55 · prototype

```
void UE::Trace::Private::FEventNode::Describe() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580185)

<a id="sym-1580811"></a>

## UE::Trace::Private::FEventNode::GetUid

Source/Runtime/TraceLog/Public/Trace/Detail/EventNode.h, строка 56 · function

```
uint32 UE::Trace::Private::FEventNode::GetUid() const
```

AST · строки 56–56

```
56 Возвращает Uid
```

<a id="sym-1580812"></a>

## UE::Trace::Private::Field_WriteAuxData

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 27 · prototype

```
UE_TRACE_API void UE::Trace::Private::Field_WriteAuxData(uint32,const uint8 *,int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580190)

<a id="sym-1580813"></a>

## UE::Trace::Private::Field_WriteStringAnsi

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 28 · prototype

```
UE_TRACE_API void UE::Trace::Private::Field_WriteStringAnsi(uint32,const ANSICHAR *,int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580194)

<a id="sym-1580814"></a>

## UE::Trace::Private::Field_WriteStringAnsi

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 29 · prototype

```
UE_TRACE_API void UE::Trace::Private::Field_WriteStringAnsi(uint32,const WIDECHAR *,int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580192)

<a id="sym-1580815"></a>

## UE::Trace::Private::Field_WriteStringWide

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 30 · prototype

```
UE_TRACE_API void UE::Trace::Private::Field_WriteStringWide(uint32,const WIDECHAR *,int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580195)

<a id="sym-1580816"></a>

## UE::Trace::FLiteralName::FLiteralName

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 86 · function

```
UE::Trace::FLiteralName::FLiteralName(const ANSICHAR (& Name)[Size])
```

AST · строки 86–91

```
87 Инициализирует — : Ptr(Name) , Length(Size - 1)
90 Операция — static_assert(Size < 256, "Field name is too large");
```

<a id="sym-1580817"></a>

## UE::Trace::FFieldDesc::FFieldDesc

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 100 · function

```
UE::Trace::FFieldDesc::FFieldDesc(const FLiteralName & Name,uint8 Type,uint16 Offset,uint16 Size,uint32 ReferencedUid=0)
```

AST · строки 100–108

```
101 Инициализирует — : Name(Name.Ptr) , ValueOffset(Offset) , ValueSize(Size) , NameSize(Name.Length) , TypeInfo(Type) , Reference(ReferencedUid)
107 Пустое тело функции.
```

<a id="sym-1580818"></a>

## UE::Trace::TField::TRACE_PRIVATE_FIELD

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 161 · prototype

```
UE::Trace::TField::TRACE_PRIVATE_FIELD(InIndex,InOffset,Type[Count])
```

[Одноимённые определения макроса](macros.md#macro-1880)

<a id="sym-1580819"></a>

## UE::Trace::TField::TRACE_PRIVATE_FIELD

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 183 · prototype

```
UE::Trace::TField::TRACE_PRIVATE_FIELD(InIndex,InOffset,DefinitionType)
```

[Одноимённые определения макроса](macros.md#macro-1880)

<a id="sym-1580820"></a>

## UE::Trace::TField::TField

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 185 · function

```
UE::Trace::TField::TField(const FLiteralName & Name,uint32 ReferencedUid)
```

AST · строки 185–188

```
186 Инициализирует — : FieldDesc(Name, Tid, Offset, Size, ReferencedUid)
187 Пустое тело функции.
```

<a id="sym-1580821"></a>

## UE::Trace::TField::TRACE_PRIVATE_FIELD

Source/Runtime/TraceLog/Public/Trace/Detail/Field.h, строка 195 · prototype

```
UE::Trace::TField::TRACE_PRIVATE_FIELD(InIndex,InOffset,Type)
```

[Одноимённые определения макроса](macros.md#macro-1880)

<a id="sym-1580822"></a>

## UE::Trace::Private::FImportantLogScope::Enter

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.h, строка 18 · prototype

```
FImportantLogScope UE::Trace::Private::FImportantLogScope::Enter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1580823"></a>

## UE::Trace::Private::FImportantLogScope::Enter

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.h, строка 20 · prototype

```
FImportantLogScope UE::Trace::Private::FImportantLogScope::Enter(uint32 ArrayDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580824"></a>

## UE::Trace::Private::FImportantLogScope::operator +=

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.h, строка 21 · prototype

```
void UE::Trace::Private::FImportantLogScope::operator +=(const FImportantLogScope &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1580825"></a>

## UE::Trace::Private::FImportantLogScope::operator <<

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.h, строка 22 · function

```
const FImportantLogScope & UE::Trace::Private::FImportantLogScope::operator <<(bool) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 22–22

```
22 Возвращает *this
```

<a id="sym-1580826"></a>

## UE::Trace::Private::FImportantLogScope::operator bool

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.h, строка 23 · function

```
UE::Trace::Private::FImportantLogScope::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 23–23

```
23 Возвращает true
```

<a id="sym-1580827"></a>

## UE::Trace::Private::FImportantLogScope::EnterImpl

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.h, строка 29 · prototype

```
FImportantLogScope UE::Trace::Private::FImportantLogScope::EnterImpl(uint32 Uid,uint32 Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 52](symbols-1581.md#sym-1580830)

<a id="sym-1580828"></a>

## UE::Trace::Private::Writer_NextSharedBuffer

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 22 · prototype

```
FNextSharedBuffer UE::Trace::Private::Writer_NextSharedBuffer(FSharedBuffer *,int32,int32)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580212)

<a id="sym-1580829"></a>

## UE::Trace::Private::FImportantLogScope::Enter

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 28 · function

```
UE_AUTORTFM_ALWAYS_OPEN FORCENOINLINE FImportantLogScope UE::Trace::Private::FImportantLogScope::Enter(uint32 ArrayDataSize)
```

AST · строки 28–42

```
30 Операция — static_assert(!!(uint32(T::EventFlags) & uint32(FEventInfo::Flag_MaybeHasAux)), "Only important trace events with array-type fields need a size parameter to UE_TRACE_LOG()");
32 Обновляет ArrayDataSize операцией += с sizeof(FAuxHeader) * T::EventProps_Meta::NumAuxFields
33 Обновляет ArrayDataSize операцией += с 1
35 Объявляет — uint32 Size = T::GetSize();
36 Объявляет — uint32 Uid = T::GetUid() >> EKnownEventUids::_UidShift;
37 Объявляет — FImportantLogScope Ret = EnterImpl(Uid, Size + ArrayDataSize);
39 Обновляет Ret.AuxCursor операцией += с Size
40 Записывает в Ret.Ptr[Ret.AuxCursor] значение uint8(EKnownEventUids::AuxDataTerminal)
41 Возвращает Ret
```

<a id="sym-1580830"></a>

## UE::Trace::Private::FImportantLogScope::Enter

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 46 · function

```
UE_AUTORTFM_ALWAYS_OPEN FImportantLogScope UE::Trace::Private::FImportantLogScope::Enter()
```

Границы Ctags · строки 46–53

```
48 Операция — static_assert(!(uint32(T::EventFlags) & uint32(FEventInfo::Flag_MaybeHasAux)), "Important trace events with array-type fields must be traced with UE_TRACE_LOG(Logger, Event, Channel, ArrayDataSize)");
50 Объявляет — uint32 Size = T::GetSize();
51 Объявляет — uint32 Uid = T::GetUid() >> EKnownEventUids::_UidShift;
52 Возвращает EnterImpl(Uid, Size)
```

<a id="sym-1580831"></a>

## UE::Trace::Private::FImportantLogScope::EnterImpl

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 56 · function

```
UE_AUTORTFM_ALWAYS_OPEN FImportantLogScope UE::Trace::Private::FImportantLogScope::EnterImpl(uint32 Uid,uint32 Size)
```

Границы Ctags · строки 56–86

```
58 Объявляет — FSharedBuffer* Buffer = AtomicLoadAcquire(&GSharedBuffer);
60 Объявляет — int32 AllocSize = Size;
61 Обновляет AllocSize операцией += с sizeof(FImportantEventHeader)
64 Объявляет — int32 NegSizeAndRef = 0 - ((AllocSize << FSharedBuffer::CursorShift) | FSharedBuffer::RefBit);
65 Объявляет — int32 RegionStart = AtomicAddRelaxed(&(Buffer->Cursor), NegSizeAndRef);
67 Если (UNLIKELY(RegionStart + NegSizeAndRef < 0))
69   Объявляет — FNextSharedBuffer Next = Writer_NextSharedBuffer(Buffer, RegionStart, NegSizeAndRef);
70   Записывает в Buffer значение Next.Buffer
71   Записывает в RegionStart значение Next.RegionStart
74 Объявляет — int32 Bias = (RegionStart >> FSharedBuffer::CursorShift);
75 Объявляет — uint8* Out = (uint8*)Buffer - Bias;
78 Объявляет — uint16 Values16[] = { uint16(Uid), uint16(Size) };
79 Вызывает memcpy(Out, Values16, sizeof(Values16))
81 Объявляет — FImportantLogScope Ret;
82 Записывает в Ret.Ptr значение Out + sizeof(FImportantEventHeader)
83 Записывает в Ret.BufferOffset значение int32(PTRINT(Buffer) - PTRINT(Ret.Ptr))
84 Записывает в Ret.AuxCursor значение 0
85 Возвращает Ret
```

<a id="sym-1580832"></a>

## UE::Trace::Private::FImportantLogScope::operator +=

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 89 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FImportantLogScope::operator +=(const FImportantLogScope & Other) const
```

AST · строки 89–93

```
91 Объявляет — auto* Buffer = (FSharedBuffer*)(Ptr + BufferOffset);
92 Вызывает AtomicAddRelease(&(Buffer->Cursor), int32(FSharedBuffer::RefBit))
```

<a id="sym-1580833"></a>

## UE::Trace::Private::FImportantLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 100 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FImportantLogScope::FFieldSet::Impl(FImportantLogScope * Scope,const Type & Value)
```

AST · строки 100–104

```
102 Объявляет — uint8* Dest = (uint8*)(Scope->Ptr) + FieldMeta::Offset;
103 Вызывает ::memcpy(Dest, &Value, sizeof(Type))
```

<a id="sym-1580834"></a>

## UE::Trace::Private::FImportantLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 112 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FImportantLogScope::FFieldSet::Impl(FImportantLogScope * Scope,Type const * Data,int32 Num)
```

AST · строки 112–127

```
114 Объявляет — uint32 Size = Num * sizeof(Type);
116 Объявляет — uint32 Pack = Size << FAuxHeader::SizeShift;
117 Обновляет Pack операцией |= с (FieldMeta::Index & int32(EIndexPack::NumFieldsMask)) << FAuxHeader::FieldShift
119 Объявляет — uint8* Out = Scope->Ptr + Scope->AuxCursor;
120 Вызывает memcpy(Out, &Pack, sizeof(Pack))
121 Записывает в Out[0] значение uint8(EKnownEventUids::AuxData)
123 Вызывает memcpy(Out + sizeof(FAuxHeader), Data, Size)
125 Обновляет Scope->AuxCursor операцией += с sizeof(FAuxHeader) + Size
126 Записывает в Scope->Ptr[Scope->AuxCursor] значение uint8(EKnownEventUids::AuxDataTerminal)
```

<a id="sym-1580835"></a>

## UE::Trace::Private::FImportantLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 135 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FImportantLogScope::FFieldSet::Impl(FImportantLogScope * Scope,const ANSICHAR * String,int32 Length=-1)
```

AST · строки 135–153

```
137 Если (Length < 0)
139   Записывает в Length значение int32(strlen(String))
142 Объявляет — uint32 Pack = Length << FAuxHeader::SizeShift;
143 Обновляет Pack операцией |= с (FieldMeta::Index & int32(EIndexPack::NumFieldsMask)) << FAuxHeader::FieldShift
145 Объявляет — uint8* Out = Scope->Ptr + Scope->AuxCursor;
146 Вызывает memcpy(Out, &Pack, sizeof(Pack))
147 Записывает в Out[0] значение uint8(EKnownEventUids::AuxData)
149 Вызывает memcpy(Out + sizeof(FAuxHeader), String, Length)
151 Обновляет Scope->AuxCursor операцией += с sizeof(FAuxHeader) + Length
152 Записывает в Scope->Ptr[Scope->AuxCursor] значение uint8(EKnownEventUids::AuxDataTerminal)
```

<a id="sym-1580836"></a>

## UE::Trace::Private::FImportantLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 156 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FImportantLogScope::FFieldSet::Impl(FImportantLogScope * Scope,const WIDECHAR * String,int32 Length=-1)
```

AST · строки 156–181

```
158 Если (Length < 0)
160   Записывает в Length значение 0
161   Цикл — for (const WIDECHAR* c = String; *c; ++c, ++Length)
161     Операция — ;
164 Объявляет — uint32 Pack = Length << FAuxHeader::SizeShift;
165 Обновляет Pack операцией |= с (FieldMeta::Index & int32(EIndexPack::NumFieldsMask)) << FAuxHeader::FieldShift
167 Объявляет — uint8* Out = Scope->Ptr + Scope->AuxCursor;
168 Вызывает memcpy(Out, &Pack, sizeof(Pack))
169 Записывает в Out[0] значение uint8(EKnownEventUids::AuxData)
171 Обновляет Out операцией += с sizeof(FAuxHeader)
172 Цикл — for (int32 i = 0; i < Length; ++i)
174   Записывает в *Out значение int8(*String)
175   Операция — ++Out
176   Операция — ++String
179 Обновляет Scope->AuxCursor операцией += с sizeof(FAuxHeader) + Length
180 Записывает в Scope->Ptr[Scope->AuxCursor] значение uint8(EKnownEventUids::AuxDataTerminal)
```

<a id="sym-1580837"></a>

## UE::Trace::Private::FImportantLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 189 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FImportantLogScope::FFieldSet::Impl(FImportantLogScope * Scope,const WIDECHAR * String,int32 Length=-1)
```

AST · строки 189–210

```
191 Если (Length < 0)
193   Записывает в Length значение 0
194   Цикл — for (const WIDECHAR* c = String; *c; ++c, ++Length)
194     Операция — ;
197 Объявляет — uint32 Size = Length * sizeof(WIDECHAR);
199 Объявляет — uint32 Pack = Size << FAuxHeader::SizeShift;
200 Обновляет Pack операцией |= с (FieldMeta::Index & int32(EIndexPack::NumFieldsMask)) << FAuxHeader::FieldShift
202 Объявляет — uint8* Out = Scope->Ptr + Scope->AuxCursor;
203 Вызывает memcpy(Out, &Pack, sizeof(Pack))
204 Записывает в Out[0] значение uint8(EKnownEventUids::AuxData)
206 Вызывает memcpy(Out + sizeof(FAuxHeader), String, Size)
208 Обновляет Scope->AuxCursor операцией += с sizeof(FAuxHeader) + Size
209 Записывает в Scope->Ptr[Scope->AuxCursor] значение uint8(EKnownEventUids::AuxDataTerminal)
```

<a id="sym-1580838"></a>

## UE::Trace::Private::FImportantLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/Important/ImportantLogScope.inl, строка 218 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FImportantLogScope::FFieldSet::Impl(FImportantLogScope * Scope,const TEventRef<DefinitionType> & Reference)
```

AST · строки 218–221

```
220 Вызывает FFieldSet<FieldMeta, DefinitionType>::Impl(Scope, Reference.Id)
```

<a id="sym-1580839"></a>

## UE::Trace::Private::FLogScope::Enter

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 25 · prototype

```
auto UE::Trace::Private::FLogScope::Enter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1580840"></a>

## UE::Trace::Private::FLogScope::ScopedEnter

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 27 · prototype

```
auto UE::Trace::Private::FLogScope::ScopedEnter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1580841"></a>

## UE::Trace::Private::FLogScope::ScopedStampedEnter

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 29 · prototype

```
auto UE::Trace::Private::FLogScope::ScopedStampedEnter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1580842"></a>

## UE::Trace::Private::FLogScope::GetPointer

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 30 · function

```
void * UE::Trace::Private::FLogScope::GetPointer() const
```

AST · строки 30–30

```
30 Возвращает Ptr
```

<a id="sym-1580843"></a>

## UE::Trace::Private::FLogScope::operator <<

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 31 · function

```
const FLogScope & UE::Trace::Private::FLogScope::operator <<(bool) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 31–31

```
31 Возвращает *this
```

<a id="sym-1580844"></a>

## UE::Trace::Private::FLogScope::operator bool

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 32 · function

```
UE::Trace::Private::FLogScope::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 32–32

```
32 Возвращает true
```

<a id="sym-1580845"></a>

## UE::Trace::Private::FLogScope::Commit

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 38 · prototype

```
void UE::Trace::Private::FLogScope::Commit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1580846"></a>

## UE::Trace::Private::FLogScope::Commit

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 39 · prototype

```
void UE::Trace::Private::FLogScope::Commit(FWriteBuffer * __restrict LatestBuffer) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1580847"></a>

## UE::Trace::Private::FLogScope::EnterImpl

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 43 · prototype

```
auto UE::Trace::Private::FLogScope::EnterImpl(uint32 Uid,uint32 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580848"></a>

## UE::Trace::Private::FLogScope::EnterPrelude

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 44 · prototype

```
void UE::Trace::Private::FLogScope::EnterPrelude(uint32 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580849"></a>

## UE::Trace::Private::FLogScope::Enter

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 45 · prototype

```
void UE::Trace::Private::FLogScope::Enter(uint32 Uid,uint32 Size,bool bSetSerial=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580850"></a>

## UE::Trace::Private::FLogScope::EnterNoSync

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 46 · prototype

```
void UE::Trace::Private::FLogScope::EnterNoSync(uint32 Uid,uint32 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1580851"></a>

## UE::Trace::Private::TLogScope::operator +=

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 57 · prototype

```
void UE::Trace::Private::TLogScope::operator +=(const FLogScope &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1580852"></a>

## UE::Trace::Private::TOnConnectLogScope::TOnConnectLogScope

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 66 · prototype

```
UE::Trace::Private::TOnConnectLogScope::TOnConnectLogScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580890)

<a id="sym-1580853"></a>

## UE::Trace::Private::TOnConnectLogScope::TOnConnectLogScope

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 67 · function

```
UE::Trace::Private::TOnConnectLogScope::TOnConnectLogScope(TOnConnectLogScope && Other)
```

AST · строки 67–71

```
68 Инициализирует — : TLogScope<bMaybeHasAux>(std::move(Other)) , PrevState(Other.PrevState) , bActive(Other.bActive)
71 Записывает в Other.bActive значение false
```

<a id="sym-1580854"></a>

## UE::Trace::Private::TOnConnectLogScope::~TOnConnectLogScope

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 72 · prototype

```
UE::Trace::Private::TOnConnectLogScope::~TOnConnectLogScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580891)

<a id="sym-1580855"></a>

## UE::Trace::Private::FScopedLogScope::~FScopedLogScope

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 84 · prototype

```
UE::Trace::Private::FScopedLogScope::~FScopedLogScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580870)

<a id="sym-1580856"></a>

## UE::Trace::Private::FScopedLogScope::SetActive

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 85 · prototype

```
void UE::Trace::Private::FScopedLogScope::SetActive()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580871)

<a id="sym-1580857"></a>

## UE::Trace::Private::FScopedLogScope::Deinit

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 89 · prototype

```
void UE::Trace::Private::FScopedLogScope::Deinit()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580868)

<a id="sym-1580858"></a>

## UE::Trace::Private::FScopedStampedLogScope::~FScopedStampedLogScope

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 96 · prototype

```
UE::Trace::Private::FScopedStampedLogScope::~FScopedStampedLogScope()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580876)

<a id="sym-1580859"></a>

## UE::Trace::Private::FScopedStampedLogScope::SetActive

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 97 · prototype

```
void UE::Trace::Private::FScopedStampedLogScope::SetActive()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580877)

<a id="sym-1580860"></a>

## UE::Trace::Private::FScopedStampedLogScope::Deinit

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.h, строка 101 · prototype

```
void UE::Trace::Private::FScopedStampedLogScope::Deinit()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580874)

<a id="sym-1580861"></a>

## UE::Trace::Private::FLogScope::Commit

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 27 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::Commit() const
```

AST · строки 27–30

```
29 Вызывает AtomicStoreRelease((uint8**) &(Buffer->Committed), Buffer->ReadCursor())
```

<a id="sym-1580862"></a>

## UE::Trace::Private::FLogScope::Commit

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 34 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::Commit(FWriteBuffer * __restrict LatestBuffer) const
```

AST · строки 34–42

```
36 Если (LatestBuffer != Buffer)
38   Вызывает AtomicStoreRelease((uint8**) &(LatestBuffer->Committed), LatestBuffer->ReadCursor())
41 Вызывает Commit()
```

<a id="sym-1580863"></a>

## UE::Trace::Private::FLogScope::EnterImpl

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 47 · function

```
UE_AUTORTFM_ALWAYS_OPEN auto UE::Trace::Private::FLogScope::EnterImpl(uint32 Uid,uint32 Size)
```

AST · строки 47–84

```
49 Объявляет — constexpr bool bMaybeHasAux = (Flags & FEventInfo::Flag_MaybeHasAux) != 0;
51 Если ((Flags & FEventInfo::Flag_MaybeImportant) != 0)
56   Объявляет — TOnConnectLogScope<bMaybeHasAux> Ret;
57   Если ((Flags & FEventInfo::Flag_NoSync) != 0)
59     Вызывает Ret.EnterNoSync(Uid, Size)
61   Иначе
66     Объявляет — const bool bSetSerial = Ret.bActive ? false : true;
67     Вызывает Ret.Enter(Uid, Size, bSetSerial)
69   Возвращает Ret
71 Иначе
73   Объявляет — TLogScope<bMaybeHasAux> Ret;
74   Если ((Flags & FEventInfo::Flag_NoSync) != 0)
76     Вызывает Ret.EnterNoSync(Uid, Size)
78   Иначе
80     Вызывает Ret.Enter(Uid, Size)
82   Возвращает Ret
```

<a id="sym-1580864"></a>

## UE::Trace::Private::FLogScope::EnterPrelude

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 89 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::EnterPrelude(uint32 Size)
```

AST · строки 89–111

```
91 Объявляет — uint32 AllocSize = sizeof(HeaderType) + Size;
93 Записывает в Buffer значение Writer_GetBuffer()
94 Если (UNLIKELY(Buffer->ReadCursor() + AllocSize > (uint8*)Buffer))
96   Записывает в Buffer значение Writer_NextBuffer(Buffer)
99 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
100   Если (AllocSize >= Buffer->Size)
105     Вызывает PLATFORM_BREAK()
109 Записывает в Ptr значение Buffer->ReadCursor() + sizeof(HeaderType)
110 Вызывает Buffer->MoveCursor((uint16)AllocSize)
```

<a id="sym-1580865"></a>

## UE::Trace::Private::FLogScope::Enter

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 115 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::Enter(uint32 Uid,uint32 Size,bool bSetSerial)
```

AST · строки 115–125

```
117 Вызывает EnterPrelude<FEventHeaderSync>(Size)
119 Объявляет — uint16 Uid16 = uint16(Uid) | int32(EKnownEventUids::Flag_TwoByteUid);
120 Объявляет — uint32 Serial = bSetSerial ? uint32(AtomicAddRelaxed(&GLogSerial, 1u)) : 0u;
123 Вызывает memcpy(Ptr - 3, &Serial, sizeof(Serial))
124 Вызывает memcpy(Ptr - 5, &Uid16, sizeof(Uid16))
```

<a id="sym-1580866"></a>

## UE::Trace::Private::FLogScope::EnterNoSync

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 129 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::EnterNoSync(uint32 Uid,uint32 Size)
```

AST · строки 129–138

```
131 Вызывает EnterPrelude<FEventHeader>(Size)
133 Объявляет — uint16 Uid16 = uint16(Uid) | int32(EKnownEventUids::Flag_TwoByteUid);
136 Объявляет — auto* Header = (uint16*)(Ptr);
137 Вызывает memcpy(Header - 1, &Uid16, sizeof(Uid16))
```

<a id="sym-1580867"></a>

## UE::Trace::Private::TLogScope::operator +=

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 143 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::TLogScope::operator +=(const FLogScope &) const
```

AST · строки 143–157

```
145 Если (bMaybeHasAux)
147   Объявляет — FWriteBuffer* LatestBuffer = Writer_GetBuffer();
148   Записывает в *LatestBuffer->ReadCursor() значение uint8(EKnownEventUids::AuxDataTerminal << EKnownEventUids::_UidShift)
149   Вызывает LatestBuffer->MoveCursor(1u)
151   Вызывает Commit(LatestBuffer)
153 Иначе
155   Вызывает Commit()
```

<a id="sym-1580868"></a>

## UE::Trace::Private::FScopedLogScope::Deinit

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 160 · function

```
void UE::Trace::Private::FScopedLogScope::Deinit()
```

AST · строки 160–189

```
162 Если (!bActive)
164   Завершает вызов без значения
167 Если (AutoRTFM::IsClosed())
172   Вызывает AutoRTFM::PopOnAbortHandler(this)
173   Вызывает AutoRTFM::Open([this] { this->Deinit(); })
174   Завершает вызов без значения
177 Объявляет — uint8 LeaveUid = uint8(EKnownEventUids::LeaveScope << EKnownEventUids::_UidShift);
179 Объявляет — FWriteBuffer* Buffer = Writer_GetBuffer();
180 Если (UNLIKELY(int32((uint8*)Buffer - Buffer->ReadCursor()) < int32(sizeof(LeaveUid))))
182   Записывает в Buffer значение Writer_NextBuffer(Buffer)
185 Записывает в *Buffer->ReadCursor() значение LeaveUid
186 Вызывает Buffer->MoveCursor(sizeof(LeaveUid))
188 Вызывает AtomicStoreRelease((uint8**) &(Buffer->Committed), Buffer->ReadCursor())
```

<a id="sym-1580869"></a>

## UE::Trace::Private::FScopedLogScope::Deinit::__anon3da43c530102

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 173 · function

```
UE::Trace::Private::FScopedLogScope::Deinit::__anon3da43c530102
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [this]
173 Вызывает this->Deinit()
```

<a id="sym-1580870"></a>

## UE::Trace::Private::FScopedLogScope::~FScopedLogScope

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 192 · function

```
UE::Trace::Private::FScopedLogScope::~FScopedLogScope()
```

Передаёт управление Deinit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает Deinit()
```

<a id="sym-1580871"></a>

## UE::Trace::Private::FScopedLogScope::SetActive

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 198 · function

```
void UE::Trace::Private::FScopedLogScope::SetActive()
```

AST · строки 198–217

```
200 Если (bActive)
203   Завершает вызов без значения
206 Если (AutoRTFM::IsClosed())
211   Вызывает AutoRTFM::PushOnAbortHandler(this, [this] { this->Deinit(); })
212   Вызывает AutoRTFM::Open([this] { this->SetActive(); })
213   Завершает вызов без значения
216 Записывает в bActive значение true
```

<a id="sym-1580872"></a>

## UE::Trace::Private::FScopedLogScope::SetActive::__anon3da43c530202

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 211 · function

```
UE::Trace::Private::FScopedLogScope::SetActive::__anon3da43c530202
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [this]
211 Вызывает this->Deinit()
```

<a id="sym-1580873"></a>

## UE::Trace::Private::FScopedLogScope::SetActive::__anon3da43c530302

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 212 · function

```
UE::Trace::Private::FScopedLogScope::SetActive::__anon3da43c530302
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — [this]
212 Вызывает this->SetActive()
```

<a id="sym-1580874"></a>

## UE::Trace::Private::FScopedStampedLogScope::Deinit

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 220 · function

```
void UE::Trace::Private::FScopedStampedLogScope::Deinit()
```

AST · строки 220–251

```
222 Если (!bActive)
224   Завершает вызов без значения
227 Если (AutoRTFM::IsClosed())
232   Вызывает AutoRTFM::PopOnAbortHandler(this)
233   Вызывает AutoRTFM::Open([this] { this->Deinit(); })
234   Завершает вызов без значения
237 Объявляет — uint64 Stamp = TimeGetTimestamp() - GStartCycle;
239 Объявляет — FWriteBuffer* Buffer = Writer_GetBuffer();
240 Если (UNLIKELY(int32((uint8*)Buffer - Buffer->ReadCursor()) < int32(sizeof(Stamp))))
242   Записывает в Buffer значение Writer_NextBuffer(Buffer)
245 Обновляет Stamp операцией <<= с 8
246 Обновляет Stamp операцией += с uint8(EKnownEventUids::LeaveScope_TB) << EKnownEventUids::_UidShift
247 Вызывает memcpy(Buffer->ReadCursor(), &Stamp, sizeof(Stamp))
248 Вызывает Buffer->MoveCursor(sizeof(Stamp))
250 Вызывает AtomicStoreRelease((uint8**) &(Buffer->Committed), Buffer->ReadCursor())
```

<a id="sym-1580875"></a>

## UE::Trace::Private::FScopedStampedLogScope::Deinit::__anon3da43c530402

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 233 · function

```
UE::Trace::Private::FScopedStampedLogScope::Deinit::__anon3da43c530402
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — [this]
233 Вызывает this->Deinit()
```

<a id="sym-1580876"></a>

## UE::Trace::Private::FScopedStampedLogScope::~FScopedStampedLogScope

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 254 · function

```
UE::Trace::Private::FScopedStampedLogScope::~FScopedStampedLogScope()
```

Передаёт управление Deinit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает Deinit()
```

<a id="sym-1580877"></a>

## UE::Trace::Private::FScopedStampedLogScope::SetActive

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 260 · function

```
void UE::Trace::Private::FScopedStampedLogScope::SetActive()
```

AST · строки 260–279

```
262 Если (bActive)
265   Завершает вызов без значения
268 Если (AutoRTFM::IsClosed())
273   Вызывает AutoRTFM::PushOnAbortHandler(this, [this] { this->Deinit(); })
274   Вызывает AutoRTFM::Open([this] { this->SetActive(); })
275   Завершает вызов без значения
278 Записывает в bActive значение true
```

<a id="sym-1580878"></a>

## UE::Trace::Private::FScopedStampedLogScope::SetActive::__anon3da43c530502

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 273 · function

```
UE::Trace::Private::FScopedStampedLogScope::SetActive::__anon3da43c530502
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [this]
273 Вызывает this->Deinit()
```

<a id="sym-1580879"></a>

## UE::Trace::Private::FScopedStampedLogScope::SetActive::__anon3da43c530602

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 274 · function

```
UE::Trace::Private::FScopedStampedLogScope::SetActive::__anon3da43c530602
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [this]
274 Вызывает this->SetActive()
```

<a id="sym-1580880"></a>

## UE::Trace::Private::FLogScope::Enter

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 284 · function

```
UE_AUTORTFM_ALWAYS_OPEN FORCENOINLINE auto UE::Trace::Private::FLogScope::Enter()
```

AST · строки 284–289

```
286 Объявляет — uint32 Size = EventType::GetSize();
287 Объявляет — uint32 Uid = EventType::GetUid();
288 Возвращает EnterImpl<EventType::EventFlags>(Uid, Size)
```

<a id="sym-1580881"></a>

## UE::Trace::Private::FLogScope::ScopedEnter

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 294 · function

```
UE_AUTORTFM_ALWAYS_OPEN FORCENOINLINE auto UE::Trace::Private::FLogScope::ScopedEnter()
```

AST · строки 294–312

```
296 Объявляет — uint8 EnterUid = uint8(EKnownEventUids::EnterScope << EKnownEventUids::_UidShift);
298 Объявляет — FWriteBuffer* Buffer = Writer_GetBuffer();
299 Объявляет — constexpr int32 EventHeaderSize = (EventType::EventFlags & FEventInfo::Flag_NoSync) != 0 ? sizeof(FEventHeader) : sizeof(FEventHeaderSync);
300 Объявляет — constexpr int32 RequiredSize = sizeof(EnterUid) + EventHeaderSize + EventType::GetSize();
301 Если (UNLIKELY(int32((uint8*)Buffer - Buffer->ReadCursor()) < RequiredSize))
303   Записывает в Buffer значение Writer_NextBuffer(Buffer)
306 Записывает в *Buffer->ReadCursor() значение EnterUid
307 Вызывает Buffer->MoveCursor(sizeof(EnterUid))
309 Вызывает AtomicStoreRelease((uint8**) &(Buffer->Committed), Buffer->ReadCursor())
311 Возвращает Enter<EventType>()
```

<a id="sym-1580882"></a>

## UE::Trace::Private::FLogScope::ScopedStampedEnter

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 317 · function

```
UE_AUTORTFM_ALWAYS_OPEN FORCENOINLINE auto UE::Trace::Private::FLogScope::ScopedStampedEnter()
```

AST · строки 317–338

```
319 Объявляет — uint64 Stamp;
321 Объявляет — FWriteBuffer* Buffer = Writer_GetBuffer();
322 Объявляет — constexpr int32 EventHeaderSize = (EventType::EventFlags & FEventInfo::Flag_NoSync) != 0 ? sizeof(FEventHeader) : sizeof(FEventHeaderSync);
323 Объявляет — constexpr int32 RequiredSize = sizeof(Stamp) + EventHeaderSize + EventType::GetSize();
324 Если (UNLIKELY(int32((uint8*)Buffer - Buffer->ReadCursor()) < RequiredSize))
326   Записывает в Buffer значение Writer_NextBuffer(Buffer)
329 Записывает в Stamp значение TimeGetTimestamp() - GStartCycle
330 Обновляет Stamp операцией <<= с 8
331 Обновляет Stamp операцией += с uint8(EKnownEventUids::EnterScope_TB) << EKnownEventUids::_UidShift
332 Вызывает memcpy(Buffer->ReadCursor(), &Stamp, sizeof(Stamp))
333 Вызывает Buffer->MoveCursor(sizeof(Stamp))
335 Вызывает AtomicStoreRelease((uint8**) &(Buffer->Committed), Buffer->ReadCursor())
337 Возвращает Enter<EventType>()
```

<a id="sym-1580883"></a>

## UE::Trace::Private::FLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 347 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::FFieldSet::Impl(FLogScope * Scope,const Type & Value)
```

AST · строки 347–351

```
349 Объявляет — uint8* Dest = (uint8*)(Scope->Ptr) + FieldMeta::Offset;
350 Вызывает ::memcpy(Dest, &Value, sizeof(Type))
```

<a id="sym-1580884"></a>

## UE::Trace::Private::FLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 359 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::FFieldSet::Impl(FLogScope *,Type const * Data,int32 Num)
```

AST · строки 359–364

```
361 Объявляет — static const uint32 Index = FieldMeta::Index & int32(EIndexPack::NumFieldsMask);
362 Объявляет — int32 Size = (Num * sizeof(Type)) & (FAuxHeader::SizeLimit - 1) & ~(sizeof(Type) - 1);
363 Вызывает Field_WriteAuxData(Index, (const uint8*)Data, Size)
```

<a id="sym-1580885"></a>

## UE::Trace::Private::FLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 372 · prototype

```
void UE::Trace::Private::FLogScope::FFieldSet::Impl(FLogScope *,Type const * Data,int32 Num=-1)
```

Явное объявление · строки 372–372

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1580886"></a>

## UE::Trace::Private::FLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 381 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::FFieldSet::Impl(FLogScope *,const ANSICHAR * String,int32 Length=-1)
```

AST · строки 381–390

```
383 Если (Length < 0)
385   Записывает в Length значение int32(strlen(String))
388 Объявляет — static const uint32 Index = FieldMeta::Index & int32(EIndexPack::NumFieldsMask);
389 Вызывает Field_WriteStringAnsi(Index, String, Length)
```

<a id="sym-1580887"></a>

## UE::Trace::Private::FLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 393 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::FFieldSet::Impl(FLogScope *,const WIDECHAR * String,int32 Length=-1)
```

AST · строки 393–403

```
395 Если (Length < 0)
397   Записывает в Length значение 0
398   Цикл — for (const WIDECHAR* c = String; *c; ++c, ++Length)
398     Операция — ;
401 Объявляет — static const uint32 Index = FieldMeta::Index & int32(EIndexPack::NumFieldsMask);
402 Вызывает Field_WriteStringAnsi(Index, String, Length)
```

<a id="sym-1580888"></a>

## UE::Trace::Private::FLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 411 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::FFieldSet::Impl(FLogScope *,const WIDECHAR * String,int32 Length=-1)
```

AST · строки 411–421

```
413 Если (Length < 0)
415   Записывает в Length значение 0
416   Цикл — for (const WIDECHAR* c = String; *c; ++c, ++Length)
416     Операция — ;
419 Объявляет — static const uint32 Index = FieldMeta::Index & int32(EIndexPack::NumFieldsMask);
420 Вызывает Field_WriteStringWide(Index, String, Length)
```

<a id="sym-1580889"></a>

## UE::Trace::Private::FLogScope::FFieldSet::Impl

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 429 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Trace::Private::FLogScope::FFieldSet::Impl(FLogScope * Scope,const TEventRef<DefinitionType> & Reference)
```

AST · строки 429–432

```
431 Вызывает FFieldSet<FieldMeta, DefinitionType>::Impl(Scope, Reference.Id)
```

<a id="sym-1580890"></a>

## UE::Trace::Private::TOnConnectLogScope::TOnConnectLogScope

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 437 · function

```
UE::Trace::Private::TOnConnectLogScope::TOnConnectLogScope()
```

AST · строки 437–440

```
439 Записывает в bActive значение Writer_OnConnectActivate(PrevState)
```

<a id="sym-1580891"></a>

## UE::Trace::Private::TOnConnectLogScope::~TOnConnectLogScope

Source/Runtime/TraceLog/Public/Trace/Detail/LogScope.inl, строка 444 · function

```
UE::Trace::Private::TOnConnectLogScope::~TOnConnectLogScope()
```

AST · строки 444–450

```
446 Если (bActive)
448   Вызывает Writer_OnConnectDeactivate(PrevState)
```

<a id="sym-1580892"></a>

## UE::Trace::Private::FWriteBuffer::MoveCursor

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 20 · prototype

```
void UE::Trace::Private::FWriteBuffer::MoveCursor(uint16 Bytes)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580895)

<a id="sym-1580893"></a>

## UE::Trace::Private::FWriteBuffer::SetCursor

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 21 · prototype

```
void UE::Trace::Private::FWriteBuffer::SetCursor(uint8 * Ptr)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580896)

<a id="sym-1580894"></a>

## UE::Trace::Private::FWriteBuffer::ReadCursor

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 22 · prototype

```
uint8 * UE::Trace::Private::FWriteBuffer::ReadCursor() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580897)

<a id="sym-1580895"></a>

## UE::Trace::Private::FWriteBuffer::MoveCursor

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 38 · function

```
void UE::Trace::Private::FWriteBuffer::MoveCursor(uint16 Bytes)
```

AST · строки 38–41

```
40 Обновляет Cursor операцией += с (Bytes & ~CursorMaskInv)
```

<a id="sym-1580896"></a>

## UE::Trace::Private::FWriteBuffer::SetCursor

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 44 · function

```
void UE::Trace::Private::FWriteBuffer::SetCursor(uint8 * Ptr)
```

AST · строки 44–51

```
46 Если (CursorMaskInv != 0)
48   Завершает вызов без значения
50 Записывает в Cursor значение Ptr
```

<a id="sym-1580897"></a>

## UE::Trace::Private::FWriteBuffer::ReadCursor

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 54 · function

```
uint8 * UE::Trace::Private::FWriteBuffer::ReadCursor() const
```

AST · строки 54–57

```
56 Возвращает Cursor
```

<a id="sym-1580898"></a>

## UE::Trace::Private::TimeGetTimestamp

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 68 · prototype

```
uint64 UE::Trace::Private::TimeGetTimestamp()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1581.md#sym-1580090) · [вариант 2](symbols-1581.md#sym-1580111) · [вариант 3](symbols-1581.md#sym-1580135) · [вариант 4](symbols-1581.md#sym-1580161)

<a id="sym-1580899"></a>

## UE::Trace::Private::Writer_NextBuffer

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 69 · prototype

```
FWriteBuffer * UE::Trace::Private::Writer_NextBuffer(FWriteBuffer *)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580534)

<a id="sym-1580900"></a>

## UE::Trace::Private::Writer_GetBuffer

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 70 · prototype

```
FWriteBuffer * UE::Trace::Private::Writer_GetBuffer()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1581.md#sym-1580530) · [вариант 2](symbols-1581.md#sym-1580903)

<a id="sym-1580901"></a>

## UE::Trace::Private::Writer_OnConnectActivate

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 71 · prototype

```
bool UE::Trace::Private::Writer_OnConnectActivate(FTlsState & OutPrevState)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580531)

<a id="sym-1580902"></a>

## UE::Trace::Private::Writer_OnConnectDeactivate

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 72 · prototype

```
void UE::Trace::Private::Writer_OnConnectDeactivate(const FTlsState & PrevState)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580532)

<a id="sym-1580903"></a>

## UE::Trace::Private::Writer_GetBuffer

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 77 · function

```
FWriteBuffer * UE::Trace::Private::Writer_GetBuffer()
```

Внешние ветви препроцессора по исходному тексту

```
#if TRACE_PRIVATE_MINIMAL_ENABLED
#if IS_MONOLITHIC
```

AST · строки 77–80

```
79 Возвращает GTlsState.WriteBuffer
```

<a id="sym-1580904"></a>

## UE::Trace::Private::Writer_GetTimestamp

Source/Runtime/TraceLog/Public/Trace/Detail/Writer.inl, строка 84 · function

```
uint64 UE::Trace::Private::Writer_GetTimestamp(FWriteBuffer * Buffer)
```

AST · строки 84–89

```
86 Объявляет — uint64 Ret = TimeGetTimestamp() - Buffer->PrevTimestamp;
87 Обновляет Buffer->PrevTimestamp операцией += с Ret
88 Возвращает Ret
```

<a id="sym-1580905"></a>

## UE::Trace::TEventRef::TEventRef

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 61 · function

```
UE::Trace::TEventRef::TEventRef(IdType InId,uint32 InTypeId)
```

AST · строки 61–65

```
62 Инициализирует — : Id(InId) , RefTypeId(InTypeId)
64 Пустое тело функции.
```

<a id="sym-1580906"></a>

## UE::Trace::TEventRef::GetHash

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 70 · function

```
uint64 UE::Trace::TEventRef::GetHash() const
```

AST · строки 70–80

```
72 Если (std::is_same_v<IdType, uint64>)
74   Возвращает (uint64(RefTypeId) << 32) ^ Id
76 Иначе
78   Возвращает (uint64(RefTypeId) << 32) | Id
```

<a id="sym-1580907"></a>

## UE::Trace::TEventRef::TEventRef

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 83 · prototype

```
UE::Trace::TEventRef::TEventRef()
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1580908"></a>

## UE::Trace::MakeEventRef

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 92 · function

```
TEventRef<IdType> UE::Trace::MakeEventRef(IdType InId,uint32 InTypeId)
```

AST · строки 92–95

```
94 Возвращает TEventRef<IdType>(InId, InTypeId)
```

<a id="sym-1580909"></a>

## UE::Trace::SetMemoryHooks

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 267 · prototype

```
UE_TRACE_API void UE::Trace::SetMemoryHooks(AllocFunc Alloc,FreeFunc Free)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580568)

Комментарий исходника

```
Set optional allocation and free methods to use. If not set TraceLog will fall back to
default platform allocation methods.
@param Alloc Callback for allocations
@param Free Callback for free
```

<a id="sym-1580910"></a>

## UE::Trace::SetMessageCallback

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 273 · prototype

```
UE_TRACE_API void UE::Trace::SetMessageCallback(OnMessageFunc * MessageFunc)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580569)

Комментарий исходника

```
Set optional callback to use for critical messages. See \ref OnMessageFunc for details.
@param MessageFunc Function to call for critical messages
```

<a id="sym-1580911"></a>

## UE::Trace::SetUpdateCallback

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 279 · prototype

```
UE_TRACE_API void UE::Trace::SetUpdateCallback(OnUpdateFunc * UpdateFunc)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580570)

Комментарий исходника

```
Set optional on update callbacks. If set issued after every update and once after initialization.
@param UpdateFunc Function to call after every update
```

<a id="sym-1580912"></a>

## UE::Trace::Initialize

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 285 · prototype

```
UE_TRACE_API void UE::Trace::Initialize(const FInitializeDesc & Desc)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580571)

Комментарий исходника

```
Initialize TraceLog library.
@param Desc Initialization options
```

<a id="sym-1580913"></a>

## UE::Trace::StartWorkerThread

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 290 · prototype

```
UE_TRACE_API void UE::Trace::StartWorkerThread()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580592)

Комментарий исходника

```
Manually start worker thread if library is initialized without worker thread.
```

<a id="sym-1580914"></a>

## UE::Trace::Exit

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 296 · prototype

```
UE_TRACE_API void UE::Trace::Exit()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580572)

Комментарий исходника

```
Call when application is exiting. Notifies TraceLog that the worker thread can 
disappear at any time and clears block pool limits. Tracing is still possible.
```

<a id="sym-1580915"></a>

## UE::Trace::Shutdown

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 302 · prototype

```
UE_TRACE_API void UE::Trace::Shutdown()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580573)

Комментарий исходника

```
Shuts down the library completely and frees resources. After this tracing will 
not be possible.
```

<a id="sym-1580916"></a>

## UE::Trace::Panic

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 308 · prototype

```
UE_TRACE_API void UE::Trace::Panic()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580574)

Комментарий исходника

```
Puts TraceLog in a critical failure stats. Disables all tracing by muting all channels.
Tracing will be totally disabled for the remainder of the process lifetime.
```

<a id="sym-1580917"></a>

## UE::Trace::Update

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 314 · prototype

```
UE_TRACE_API void UE::Trace::Update()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580576)

Комментарий исходника

```
Manually update TraceLog if no worker thread is running. Only one thread (including the 
worker thread) is able to enter the update method at any point.
```

<a id="sym-1580918"></a>

## UE::Trace::GetStatistics

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 320 · prototype

```
UE_TRACE_API void UE::Trace::GetStatistics(FStatistics & Out)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580577)

Комментарий исходника

```
Fetches tracked telemetry from the library.
@param Out Pointer to struct where telemetry values will be written to.
```

<a id="sym-1580919"></a>

## UE::Trace::SendTo

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 330 · prototype

```
UE_TRACE_API bool UE::Trace::SendTo(const TCHAR * Host,uint32 Port=0,uint16 Flags=FSendFlags::None)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580578)

Комментарий исходника

```
Setup TraceLog to output to remote host using a socket connection, to take effect next update. 
Will fail if another pending output has been queued or the host is unreachable.
@param Host Target hostname or ip
@param Port Target port
@param Flags Options for the connection
@return True on successful connection to host, false otherwise
```

<a id="sym-1580920"></a>

## UE::Trace::WriteTo

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 339 · prototype

```
UE_TRACE_API bool UE::Trace::WriteTo(const TCHAR * Path,uint16 Flags=FSendFlags::None)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580579)

Комментарий исходника

```
Setup TraceLog to output to a new or existing file, to take effect next update. Will fail if another pending 
output has been queued or if the file location is not writeable.
@param Path Target path
@param Flags Options for the connection
@return True if the file could be opened or created correctly, false otherwise
```

<a id="sym-1580921"></a>

## UE::Trace::RelayTo

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 349 · prototype

```
UE_TRACE_API bool UE::Trace::RelayTo(UPTRINT InHandle,IoWriteFunc WriteFunc,IoCloseFunc CloseFunc,uint16 Flags=FSendFlags::None)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580580)

Комментарий исходника

```
Setup TraceLog to output to user defined callback, to take effect next update. Will fail if another pending
output has been queued.
@param WriteFunc Function to call when writing data
@param CloseFunc Function to call when output is closed
@param Flags Options for the connection
@return True if successful, false otherwise
```

<a id="sym-1580922"></a>

## UE::Trace::WriteSnapshotTo

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 356 · prototype

```
UE_TRACE_API bool UE::Trace::WriteSnapshotTo(const TCHAR * Path,uint32 MaxTailSize=0)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580581)

Комментарий исходника

```
Immediately write contents of tail buffers and important events to a new or existing file.
@param Path Target path
@param MaxTailSize Maximum size of tail buffer to write. Zero indicates no limit.
```

<a id="sym-1580923"></a>

## UE::Trace::SendSnapshotTo

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 364 · prototype

```
UE_TRACE_API bool UE::Trace::SendSnapshotTo(const TCHAR * Host,uint32 Port,uint32 MaxTailSize=0)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580582)

Комментарий исходника

```
Immediately write contents of tail buffers and important events to a remote host.
@param Host Target hostname or ip
@param Port Target port
@param MaxTailSize Maximum size of tail buffer to write. Zero indicates no limit.
```

<a id="sym-1580924"></a>

## UE::Trace::IsTracing

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 371 · prototype

```
UE_TRACE_API bool UE::Trace::IsTracing()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580583)

Комментарий исходника

```
Checks if TraceLog currently has an output. Note that trace events can still be recorded
and saved in tail buffers regardless if an output is active.
@return True if an output is active, false if not
```

<a id="sym-1580925"></a>

## UE::Trace::IsTracingTo

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 380 · prototype

```
UE_TRACE_API bool UE::Trace::IsTracingTo(uint32 (& OutSessionGuid)[4],uint32 (& OutTraceGuid)[4])
```

[Разбор связанной реализации](symbols-1581.md#sym-1580584)

Комментарий исходника

```
Checks if TraceLog currently has an output and return session and trace GUIDs of active trace stream. 
Note that trace events can still be recorded and saved in tail buffers regardless if an output is active.
@param OutSessionGuid If output is active current session GUID will be written, otherwise it will be unchanged
@param OutTraceGuid If output is active current trace GUID will be written, otherwise it will be unchanged
@return True if an output is active, false if not
```

<a id="sym-1580926"></a>

## UE::Trace::IsTailing

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 387 · prototype

```
UE_TRACE_API bool UE::Trace::IsTailing()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580585)

Комментарий исходника

```
Checks if TraceLog is currently using the Tail Buffer, which means that trace events are being cached in memory and
could be dumped into a file at any time.
@return True if the TailBuffer is active, false if not
```

<a id="sym-1580927"></a>

## UE::Trace::Stop

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 394 · prototype

```
UE_TRACE_API bool UE::Trace::Stop()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580586)

Комментарий исходника

```
Stops current output if any is active.This will fail there is no active output or if there is already a queued
output to be started.
@return True if any output was stopped, false if no output was active or there is a queued output to be started.
```

<a id="sym-1580928"></a>

## UE::Trace::IsChannel

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 401 · prototype

```
UE_TRACE_API bool UE::Trace::IsChannel(const TCHAR * ChannelName)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580587)

Комментарий исходника

```
Checks if a string is valid channel name.
@param ChannelName String to check
@return True if there is a registered channel object with the same name.
```

<a id="sym-1580929"></a>

## UE::Trace::ToggleChannel

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 409 · prototype

```
UE_TRACE_API bool UE::Trace::ToggleChannel(const TCHAR * ChannelName,bool bEnabled)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580588)

Комментарий исходника

```
Toggles channel to control output of events.
@param ChannelName Name of channel to control
@param bEnabled Set if channel should be enabled or disabled
@return Final channel state. If the channel name was not found return false.
```

<a id="sym-1580930"></a>

## UE::Trace::EnumerateChannels

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 416 · prototype

```
UE_TRACE_API void UE::Trace::EnumerateChannels(ChannelIterFunc IterFunc,void * User)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580589)

Комментарий исходника

```
Enumerates registered channels.
@param IterFunc Function to call for each channel
@param User Optional pointer to user data to pass to callback
```

<a id="sym-1580931"></a>

## UE::Trace::EnumerateChannels

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 423 · prototype

```
UE_TRACE_API void UE::Trace::EnumerateChannels(ChannelIterCallback IterFunc,void * User)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580591)

Комментарий исходника

```
Enumerates registered channels.
@param IterFunc Function to call for each channel
@param User Optional pointer to user data to pass to callback
```

<a id="sym-1580932"></a>

## UE::Trace::ThreadRegister

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 431 · prototype

```
UE_TRACE_API void UE::Trace::ThreadRegister(const TCHAR * Name,uint32 SystemId,int32 SortHint)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580595)

Комментарий исходника

```
Register a new thread in Trace. This is a requirement before tracing anything from the thread.
@param Name Display name of thread
@param SystemId Platform specific thread id
@param SortHint Suggestion on how to order thread in presentation
```

<a id="sym-1580933"></a>

## UE::Trace::ThreadGroupBegin

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 438 · prototype

```
UE_TRACE_API void UE::Trace::ThreadGroupBegin(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580596)

Комментарий исходника

```
Define a group of threads with similar use. Any thread created within this call and /ref ThreadGroupEnd
will be grouped together.
@param Name Display name of group
```

<a id="sym-1580934"></a>

## UE::Trace::ThreadGroupEnd

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 443 · prototype

```
UE_TRACE_API void UE::Trace::ThreadGroupEnd()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580597)

Комментарий исходника

```
End a group of threads with similar use. See /ref ThreadGroupBegin.
```

<a id="sym-1580935"></a>

## UE::Trace::FindChannel

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 450 · prototype

```
UE_TRACE_API FChannel * UE::Trace::FindChannel(const TCHAR * ChannelName)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580593)

Комментарий исходника

```
Attempts to find the corresponding channel object given a channel name.
@param ChannelName Name to search for
@return Pointer to channel object, or null if no channel matching the name have been registered
```

<a id="sym-1580936"></a>

## UE::Trace::FindChannel

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 457 · prototype

```
UE_TRACE_API FChannel * UE::Trace::FindChannel(FChannelId ChannelId)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580594)

Комментарий исходника

```
Attempts to find the corresponding channel object given a channel id.
@param ChannelId Id to search for
@return Pointer to channel object, or null if no channel with matching id have been registered
```

<a id="sym-1580937"></a>

## UE::Trace::SecureInitialize

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 505 · prototype

```
UE_TRACE_API bool UE::Trace::SecureInitialize(const FSecureTraceSettings & Settings)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580463)

Комментарий исходника

```
Initialize secure connection component. This must happen exactly once before
it's possible to call \ref SecureSendTo.
@param Settings Settings to use for secure connections
```

<a id="sym-1580938"></a>

## UE::Trace::SecureIsInitialized

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 511 · prototype

```
UE_TRACE_API bool UE::Trace::SecureIsInitialized()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580462)

Комментарий исходника

```
Checks if secure connection component has been initialized.
@return true if \ref SecureInitialize has already been called.
```

<a id="sym-1580939"></a>

## UE::Trace::SecureGetSelfSignedCertificate

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 519 · prototype

```
UE_TRACE_API bool UE::Trace::SecureGetSelfSignedCertificate(uint8 ** OutPtr,uint32 * OutSize)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580464)

Комментарий исходника

```
Retrieve the public certificate (DER format) when using a self-signed certificate.
@param OutPtr If successful, the pointer to the certificate data. The pointer is valid for the remiander of the process lifetime.
@param OutSize If successful, certificate size in bytes.
@return True if initialized with self-signed certificate, and the certificate was successfully generated.
```

<a id="sym-1580940"></a>

## UE::Trace::SecureSendTo

Source/Runtime/TraceLog/Public/Trace/Trace.h, строка 563 · prototype

```
UE_TRACE_API bool UE::Trace::SecureSendTo(const FSecureTraceOptions & Options,uint16 Flags=FSendFlags::None)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580465)

Комментарий исходника

```
Setup output to a secure socket connection. This requires the receiver to connect to the tracing machine on the
specified listening port. Additionally certificates to use and optional authorization tokens can be specified for
the connection.
@param Options Configuration options for the connection
@param Flags Options for the connection
```

<a id="sym-1580941"></a>

## UE::Editor::DataStorage::FValueTag::GetName

Source/Runtime/TypedElementFramework/Private/DataStorage/CommonTypes.cpp, строка 11 · function

```
const FName & UE::Editor::DataStorage::FValueTag::GetName() const
```

Границы Ctags · строки 11–14

```
13 Возвращает Name
```

<a id="sym-1580942"></a>

## UE::Editor::DataStorage::FValueTag::FValueTag

Source/Runtime/TypedElementFramework/Private/DataStorage/CommonTypes.cpp, строка 16 · function

```
UE::Editor::DataStorage::FValueTag::FValueTag(const FName & InTypeName)
```

AST · строки 16–18

```
17 Инициализирует — : Name(InTypeName)
18 Пустое тело функции.
```

<a id="sym-1580943"></a>

## UE::Editor::DataStorage::GetTypeHash

Source/Runtime/TypedElementFramework/Private/DataStorage/CommonTypes.cpp, строка 20 · function

```
uint32 UE::Editor::DataStorage::GetTypeHash(const FValueTag & InName)
```

Возвращает результат GetTypeHash с аргументами InName.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GetTypeHash(InName.Name)
```

<a id="sym-1580944"></a>

## UE::Editor::DataStorage::GetTypeHash

Source/Runtime/TypedElementFramework/Private/DataStorage/CommonTypes.cpp, строка 25 · function

```
uint32 UE::Editor::DataStorage::GetTypeHash(const FDynamicColumnDescription & Descriptor)
```

AST · строки 25–28

```
27 Возвращает HashCombineFast(PointerHash(Descriptor.TemplateType), GetTypeHash(Descriptor.Identifier))
```

<a id="sym-1580945"></a>

## UE::Editor::DataStorage::OnEditorDataStorageFeaturesEnabled

Source/Runtime/TypedElementFramework/Private/DataStorage/Features.cpp, строка 11 · function

```
FSimpleMulticastDelegate & UE::Editor::DataStorage::OnEditorDataStorageFeaturesEnabled()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FSimpleMulticastDelegate OnTedsFeaturesEnabled;
14 Возвращает OnTedsFeaturesEnabled
```

<a id="sym-1580946"></a>

## UE::Editor::DataStorage::AreEditorDataStorageFeaturesEnabled

Source/Runtime/TypedElementFramework/Private/DataStorage/Features.cpp, строка 17 · function

```
bool UE::Editor::DataStorage::AreEditorDataStorageFeaturesEnabled()
```

AST · строки 17–22

```
19 Возвращает IModularFeatures::Get().IsModularFeatureAvailable(StorageFeatureName) && IModularFeatures::Get().IsModularFeatureAvailable(CompatibilityFeatureName) && IModularFeatures::Get().IsModularFeatureAvailable(UiFeatureName)
```

<a id="sym-1580947"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 9 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(FEmptyVariantState)
```

AST · строки 9–9

```
9 Возвращает 0
```

<a id="sym-1580948"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 10 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const void * Value)
```

AST · строки 10–10

```
10 Возвращает reinterpret_cast<uint64>(Value)
```

<a id="sym-1580949"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 11 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const UObject * Value)
```

AST · строки 11–11

```
11 Возвращает reinterpret_cast<uint64>(Value)
```

<a id="sym-1580950"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 12 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(int64 Value)
```

AST · строки 12–12

```
12 Возвращает static_cast<uint64>(Value)
```

<a id="sym-1580951"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 13 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(uint64 Value)
```

AST · строки 13–13

```
13 Возвращает static_cast<uint64>(Value)
```

<a id="sym-1580952"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 14 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(float Value)
```

AST · строки 14–14

```
14 Возвращает static_cast<uint64>(Value)
```

<a id="sym-1580953"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 15 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(double Value)
```

AST · строки 15–15

```
15 Возвращает static_cast<uint64>(Value)
```

<a id="sym-1580954"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 16 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const FString & Value)
```

AST · строки 16–19

```
18 Возвращает CityHash64(reinterpret_cast<const char*>(*Value), Value.Len() * sizeof(**Value))
```

<a id="sym-1580955"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 20 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const FStringView & Value)
```

AST · строки 20–23

```
22 Возвращает CityHash64(reinterpret_cast<const char*>(Value.GetData()), static_cast<uint32>(Value.NumBytes()))
```

<a id="sym-1580956"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 24 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const FName & Value)
```

Возвращает результат Value.ToUnstableInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает Value.ToUnstableInt()
```

<a id="sym-1580957"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 25 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const FName * Value)
```

Возвращает результат Value->ToUnstableInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает Value->ToUnstableInt()
```

<a id="sym-1580958"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 26 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const FSoftObjectPath * Value)
```

AST · строки 26–33

```
28 Объявляет — FTopLevelAssetPath TopLevelAssetPath = Value->GetAssetPath();
29 Объявляет — uint64 Hash = TopLevelAssetPath.GetPackageName().ToUnstableInt();
30 Записывает в Hash значение CityHash128to64({ Hash, TopLevelAssetPath.GetAssetName().ToUnstableInt() })
31 Объявляет — const FString& SubPath = Value->GetSubPathString();
32 Возвращает CityHash64WithSeed(reinterpret_cast<const char*>(*SubPath), SubPath.Len() * sizeof(**SubPath), Hash)
```

<a id="sym-1580959"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 34 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const TUniquePtr<FSoftObjectPath> & Value)
```

AST · строки 34–34

```
34 Возвращает operator()(Value.Get())
```

<a id="sym-1580960"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 35 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const FKeyIssue & Value)
```

AST · строки 35–38

```
37 Возвращает operator()(Value.Description)
```

<a id="sym-1580961"></a>

## UE::Editor::DataStorage::FHasher::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 39 · function

```
uint64 UE::Editor::DataStorage::FHasher::operator ()(const FKeyIssueView & Value)
```

AST · строки 39–42

```
41 Возвращает operator()(Value.Description)
```

<a id="sym-1580962"></a>

## UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 48 · function

```
FMapKeyView::KeyViewType UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()(const T & Value)
```

AST · строки 48–51

```
50 Возвращает FMapKeyView::KeyViewType(TInPlaceType<T>(), Value)
```

<a id="sym-1580963"></a>

## UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 53 · function

```
FMapKeyView::KeyViewType UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()(const FKeyIssue & Value)
```

AST · строки 53–56

```
55 Возвращает FMapKeyView::KeyViewType(TInPlaceType<FKeyIssueView>(), Value)
```

<a id="sym-1580964"></a>

## UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 58 · function

```
FMapKeyView::KeyViewType UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()(const FString & Value)
```

AST · строки 58–61

```
60 Возвращает FMapKeyView::KeyViewType(TInPlaceType<FStringView>(), Value)
```

<a id="sym-1580965"></a>

## UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 63 · function

```
FMapKeyView::KeyViewType UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()(const FName & Value)
```

AST · строки 63–66

```
65 Возвращает FMapKeyView::KeyViewType(TInPlaceType<const FName*>(), &Value)
```

<a id="sym-1580966"></a>

## UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 68 · function

```
FMapKeyView::KeyViewType UE::Editor::DataStorage::FKeyToKeyViewConverter::operator ()(const TUniquePtr<FSoftObjectPath> & Value)
```

AST · строки 68–71

```
70 Возвращает FMapKeyView::KeyViewType(TInPlaceType<const FSoftObjectPath*>(), Value.Get())
```

<a id="sym-1580967"></a>

## UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 76 · function

```
FMapKey UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()(const FEmptyVariantState & Value)
```

Возвращает результат FMapKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FMapKey()
```

<a id="sym-1580968"></a>

## UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 82 · function

```
FMapKey UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()(const T & Value)
```

Возвращает результат FMapKey с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FMapKey(Value)
```

<a id="sym-1580969"></a>

## UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 87 · function

```
FMapKey UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()(const FKeyIssueView & Value)
```

AST · строки 87–90

```
89 Возвращает FMapKey(FKeyIssue(Value.Description))
```

<a id="sym-1580970"></a>

## UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 92 · function

```
FMapKey UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()(const FStringView & Value)
```

AST · строки 92–95

```
94 Возвращает FMapKey(FString(Value))
```

<a id="sym-1580971"></a>

## UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 97 · function

```
FMapKey UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()(const FName * Value)
```

Возвращает результат FMapKey с аргументами *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает FMapKey(*Value)
```

<a id="sym-1580972"></a>

## UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 102 · function

```
FMapKey UE::Editor::DataStorage::FKeyViewToKeyConverter::operator ()(const FSoftObjectPath * Value)
```

Возвращает результат FMapKey с аргументами *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FMapKey(*Value)
```

<a id="sym-1580973"></a>

## UE::Editor::DataStorage::FKeyMove::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 110 · function

```
FMapKey::KeyType UE::Editor::DataStorage::FKeyMove::operator ()(FEmptyVariantState &)
```

AST · строки 110–113

```
112 Возвращает FMapKey::KeyType(TInPlaceType<FEmptyVariantState>())
```

<a id="sym-1580974"></a>

## UE::Editor::DataStorage::FKeyMove::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 116 · function

```
FMapKey::KeyType UE::Editor::DataStorage::FKeyMove::operator ()(T && Other)
```

AST · строки 116–119

```
118 Возвращает FMapKey::KeyType(TInPlaceType<T>(), Forward<T>(Other))
```

<a id="sym-1580975"></a>

## UE::Editor::DataStorage::FKeyCopy::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 124 · function

```
FMapKey::KeyType UE::Editor::DataStorage::FKeyCopy::operator ()(const FEmptyVariantState &)
```

AST · строки 124–127

```
126 Возвращает FMapKey::KeyType(TInPlaceType<FEmptyVariantState>())
```

<a id="sym-1580976"></a>

## UE::Editor::DataStorage::FKeyCopy::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 130 · function

```
FMapKey::KeyType UE::Editor::DataStorage::FKeyCopy::operator ()(const T & Other)
```

AST · строки 130–133

```
132 Возвращает FMapKey::KeyType(TInPlaceType<T>(), Other)
```

<a id="sym-1580977"></a>

## UE::Editor::DataStorage::FKeyCopy::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 135 · function

```
FMapKey::KeyType UE::Editor::DataStorage::FKeyCopy::operator ()(const TUniquePtr<FSoftObjectPath> & Other)
```

AST · строки 135–138

```
137 Возвращает FMapKey::KeyType(TInPlaceType<TUniquePtr<FSoftObjectPath>>(), MakeUnique<FSoftObjectPath>(*Other))
```

<a id="sym-1580978"></a>

## UE::Editor::DataStorage::FKeyComparer::FKeyComparer

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 144 · function

```
UE::Editor::DataStorage::FKeyComparer::FKeyComparer(const FMapKey::KeyType & Key)
```

AST · строки 144–144

```
144 Инициализирует — : Key(Key)
144 Пустое тело функции.
```

<a id="sym-1580979"></a>

## UE::Editor::DataStorage::FKeyComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 146 · function

```
bool UE::Editor::DataStorage::FKeyComparer::operator ()(FEmptyVariantState)
```

AST · строки 146–149

```
148 Возвращает Key.IsType<FEmptyVariantState>()
```

<a id="sym-1580980"></a>

## UE::Editor::DataStorage::FKeyComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 152 · function

```
bool UE::Editor::DataStorage::FKeyComparer::operator ()(const T & Other)
```

AST · строки 152–156

```
154 Объявляет — const auto* Local = Key.TryGet<T>();
155 Возвращает Local ? *Local == Other : false
```

<a id="sym-1580981"></a>

## UE::Editor::DataStorage::FKeyComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 158 · function

```
bool UE::Editor::DataStorage::FKeyComparer::operator ()(const TUniquePtr<FSoftObjectPath> & Other)
```

AST · строки 158–168

```
160 Если (const TUniquePtr<FSoftObjectPath>* Local = Key.TryGet<TUniquePtr<FSoftObjectPath>>())
162   Если (Local->IsValid() && Other.IsValid())
164     Возвращает *(Local->Get()) == *Other
167 Возвращает false
```

<a id="sym-1580982"></a>

## UE::Editor::DataStorage::FKeyViewComparer::FKeyViewComparer

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 174 · function

```
UE::Editor::DataStorage::FKeyViewComparer::FKeyViewComparer(const FMapKeyView::KeyViewType & Key)
```

AST · строки 174–174

```
174 Инициализирует — : Key(Key)
174 Пустое тело функции.
```

<a id="sym-1580983"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 176 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(FEmptyVariantState)
```

AST · строки 176–179

```
178 Возвращает Key.IsType<FEmptyVariantState>()
```

<a id="sym-1580984"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 182 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(const T & Other)
```

AST · строки 182–186

```
184 Объявляет — const T* Local = Key.TryGet<T>();
185 Возвращает Local ? *Local == Other : false
```

<a id="sym-1580985"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 188 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(const FKeyIssue & Other)
```

AST · строки 188–192

```
190 Объявляет — const FKeyIssueView* Local = Key.TryGet<FKeyIssueView>();
191 Возвращает Local ? *Local == Other : false
```

<a id="sym-1580986"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 194 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(const FKeyIssueView & Other)
```

AST · строки 194–198

```
196 Объявляет — const FKeyIssueView* Local = Key.TryGet<FKeyIssueView>();
197 Возвращает Local ? *Local == Other : false
```

<a id="sym-1580987"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 200 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(const FString & Other)
```

AST · строки 200–204

```
202 Объявляет — const FStringView* Local = Key.TryGet<FStringView>();
203 Возвращает Local ? *Local == Other : false
```

<a id="sym-1580988"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 206 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(const FStringView & Other)
```

AST · строки 206–210

```
208 Объявляет — const FStringView* Local = Key.TryGet<FStringView>();
209 Возвращает Local ? *Local == Other : false
```

<a id="sym-1580989"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 212 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(const FName & Other)
```

AST · строки 212–216

```
214 Объявляет — const FName* const* Local = Key.TryGet<const FName*>();
215 Возвращает Local ? **Local == Other : false
```

<a id="sym-1580990"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 218 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(const FName * Other)
```

AST · строки 218–222

```
220 Объявляет — const FName* const* Local = Key.TryGet<const FName*>();
221 Возвращает Local ? **Local == *Other : false
```

<a id="sym-1580991"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 224 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(const TUniquePtr<FSoftObjectPath> & Other)
```

AST · строки 224–232

```
226 Если (Other.IsValid())
228   Объявляет — const FSoftObjectPath* const* Local = Key.TryGet<const FSoftObjectPath*>();
229   Возвращает Local ? **Local == *Other : false
231 Возвращает false
```

<a id="sym-1580992"></a>

## UE::Editor::DataStorage::FKeyViewComparer::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 234 · function

```
bool UE::Editor::DataStorage::FKeyViewComparer::operator ()(const FSoftObjectPath * Other)
```

AST · строки 234–238

```
236 Объявляет — const FSoftObjectPath* const* Local = Key.TryGet<const FSoftObjectPath*>();
237 Возвращает Local ? **Local == *Other : false
```

<a id="sym-1580993"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 243 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(FEmptyVariantState)
```

Возвращает результат TEXT с аргументами "Empty". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает TEXT("Empty")
```

<a id="sym-1580994"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 244 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const FKeyIssue & Value)
```

AST · строки 244–244

```
244 Возвращает FString::Printf(TEXT("Issue: '%s'"), *Value.Description)
```

<a id="sym-1580995"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 245 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const FKeyIssueView & Value)
```

AST · строки 245–250

```
247 Возвращает Value.Description.IsEmpty() ? FString(TEXT("Issue: <no description>")) : FString::Printf(TEXT("Issue: '%.*s'"), Value.Description.Len(), Value.Description.GetData())
```

<a id="sym-1580996"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 251 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const void * Value)
```

AST · строки 251–251

```
251 Возвращает FString::Printf(TEXT("Pointer(0x%p)"), Value)
```

<a id="sym-1580997"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 252 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const UObject * Value)
```

AST · строки 252–252

```
252 Возвращает FString::Printf(TEXT("UObject(0x%p)"), Value)
```

<a id="sym-1580998"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 253 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(int64 Value)
```

AST · строки 253–253

```
253 Возвращает FString::Printf(TEXT("%lld"), Value)
```

<a id="sym-1580999"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 254 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(uint64 Value)
```

AST · строки 254–254

```
254 Возвращает FString::Printf(TEXT("%llu"), Value)
```

<a id="sym-1581000"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 255 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(float Value)
```

AST · строки 255–255

```
255 Возвращает FString::SanitizeFloat(Value)
255 Операция — ;
```

