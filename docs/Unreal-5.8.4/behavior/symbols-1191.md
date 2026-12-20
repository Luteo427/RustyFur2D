# Записи 1190001–1191000

[По модулям](README.md) · [Предыдущий том](symbols-1190.md) · [Следующий том](symbols-1192.md)

<a id="sym-1190001"></a>

## FramePro::FrameProTLS::SendScopeColourPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2800 · prototype

```
void FramePro::FrameProTLS::SendScopeColourPacket(StringId name,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190344)

<a id="sym-1190002"></a>

## FramePro::FrameProTLS::SendCustomStatGraphPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2802 · prototype

```
void FramePro::FrameProTLS::SendCustomStatGraphPacket(StringId name,StringId graph)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190345)

<a id="sym-1190003"></a>

## FramePro::FrameProTLS::SendCustomStatUnitPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2804 · prototype

```
void FramePro::FrameProTLS::SendCustomStatUnitPacket(StringId name,StringId unit)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190346)

<a id="sym-1190004"></a>

## FramePro::FrameProTLS::SendCustomStatColourPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2806 · prototype

```
void FramePro::FrameProTLS::SendCustomStatColourPacket(StringId name,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190347)

<a id="sym-1190005"></a>

## FramePro::FrameProTLS::StartHiResTimer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2808 · function

```
FRAMEPRO_FORCE_INLINE void FramePro::FrameProTLS::StartHiResTimer(const char * p_name)
```

AST · строки 2808–2863

```
2810 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
2812 Ветка препроцессора — #if FRAMEPRO_ALLOW_UNPARENTED_HIRES_SCOPES
2813   Если (!m_ScopeDepth)
2814     Завершает вызов без значения
2815   Ветка препроцессора — #else
2816     Вызывает FRAMEPRO_ASSERT(m_ScopeDepth)
2820 Объявляет — int count = m_HiResTimers.GetCount();
2821 Объявляет — HiResTimer* p_timer = NULL;
2822 Объявляет — int i;
2823 Цикл — for (i = 0; i<count; ++i)
2825   Объявляет — HiResTimer* p_timer_tier = &m_HiResTimers[i];
2826   Если (p_timer_tier->mp_Name == p_name)
2828     Записывает в p_timer значение p_timer_tier
2829     Выходит из ближайшего цикла или switch — break;
2834 Если (!p_timer)
2836   Если (!m_HiResTimers.GetCount())
2838     Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_FirstHiresTimerTime)
2841   Объявляет — HiResTimer hires_timer;
2842   Записывает в hires_timer.mp_Name значение p_name
2843   Записывает в hires_timer.m_Duration значение 0
2844   Записывает в hires_timer.m_Count значение 0
2845   Вызывает m_HiResTimers.Add(hires_timer)
2849 Объявляет — int current_index = m_ActiveHiResTimerIndex;
2850 Записывает в m_ActiveHiResTimerIndex значение i
2853 Объявляет — int64 now;
2854 Вызывает FRAMEPRO_GET_CLOCK_COUNT(now)
2857 Если (current_index != -1)
2858   Обновляет m_HiResTimers[current_index].m_Duration операцией += с now - m_HiResTimerStartTime
2859 Вызывает m_PausedHiResTimerStack.Add(current_index)
2862 Записывает в m_HiResTimerStartTime значение now
```

<a id="sym-1190006"></a>

## FramePro::FrameProTLS::StopHiResTimer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2865 · function

```
FRAMEPRO_FORCE_INLINE void FramePro::FrameProTLS::StopHiResTimer()
```

AST · строки 2865–2890

```
2867 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
2869 Ветка препроцессора — #if FRAMEPRO_ALLOW_UNPARENTED_HIRES_SCOPES
2870   Если (!m_ScopeDepth)
2871     Завершает вызов без значения
2872   Ветка препроцессора — #else
2873     Вызывает FRAMEPRO_ASSERT(m_ScopeDepth)
2877 Объявляет — int64 now;
2878 Вызывает FRAMEPRO_GET_CLOCK_COUNT(now)
2881 Объявляет — HiResTimer& timer = m_HiResTimers[m_ActiveHiResTimerIndex];
2884 Обновляет timer.m_Duration операцией += с now - m_HiResTimerStartTime
2885 Операция — ++timer.m_Count
2888 Записывает в m_ActiveHiResTimerIndex значение m_PausedHiResTimerStack.RemoveLast()
2889 Записывает в m_HiResTimerStartTime значение now
```

<a id="sym-1190007"></a>

## FramePro::FrameProTLS::HasHiResTimers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2892 · function

```
FRAMEPRO_FORCE_INLINE bool FramePro::FrameProTLS::HasHiResTimers() const
```

AST · строки 2892–2895

```
2894 Возвращает m_HiResTimers.GetCount() != 0
```

<a id="sym-1190008"></a>

## FramePro::FrameProTLS::SubmitHiResTimers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2897 · function

```
FRAMEPRO_FORCE_INLINE void FramePro::FrameProTLS::SubmitHiResTimers(int64 start_time,int64 end_time)
```

AST · строки 2897–2903

```
2899 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
2901 Если (m_HiResTimers.GetCount() != 0)
2902   Вызывает SendHiResTimersScope(start_time, end_time)
```

<a id="sym-1190009"></a>

## FramePro::FrameProTLS::SendHiResTimersScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2905 · prototype

```
FRAMEPRO_NO_INLINE void FramePro::FrameProTLS::SendHiResTimersScope(int64 start_time,int64 end_time)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2902](symbols-1191.md#sym-1190008)

<a id="sym-1190010"></a>

## FramePro::FrameProTLS::GetScopeMinTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2908 · function

```
int64 FramePro::FrameProTLS::GetScopeMinTime() const
```

AST · строки 2908–2908

```
2908 Возвращает m_ScopeMinTime
```

<a id="sym-1190011"></a>

## FramePro::FrameProTLS::GetWaitEventMinTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2912 · function

```
int64 FramePro::FrameProTLS::GetWaitEventMinTime() const
```

AST · строки 2912–2912

```
2912 Возвращает m_WaitEventMinTime
```

<a id="sym-1190012"></a>

## FramePro::FrameProTLS::SetCustomTimeSpanStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2915 · prototype

```
void FramePro::FrameProTLS::SetCustomTimeSpanStat(StringId name,int64 value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190361)

<a id="sym-1190013"></a>

## FramePro::FrameProTLS::SetCustomTimeSpanStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2917 · prototype

```
void FramePro::FrameProTLS::SetCustomTimeSpanStat(StringId name,double value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190362)

<a id="sym-1190014"></a>

## FramePro::FrameProTLS::SetCustomTimeSpanStatW

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2919 · prototype

```
void FramePro::FrameProTLS::SetCustomTimeSpanStatW(StringId name,int64 value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190363)

<a id="sym-1190015"></a>

## FramePro::FrameProTLS::SetCustomTimeSpanStatW

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2921 · prototype

```
void FramePro::FrameProTLS::SetCustomTimeSpanStatW(StringId name,double value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190364)

<a id="sym-1190016"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2923 · prototype

```
void FramePro::FrameProTLS::SetCustomStatInfo(const char * p_name,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190367)

<a id="sym-1190017"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2925 · prototype

```
void FramePro::FrameProTLS::SetCustomStatInfo(const wchar_t * p_name,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190368)

<a id="sym-1190018"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2927 · prototype

```
void FramePro::FrameProTLS::SetCustomStatInfo(StringId name,const char * p_graph,const char * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190369)

<a id="sym-1190019"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2929 · prototype

```
void FramePro::FrameProTLS::SetCustomStatInfo(StringId name,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190370)

<a id="sym-1190020"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2931 · prototype

```
void FramePro::FrameProTLS::SetCustomStatInfo(StringId name,StringId graph,StringId unit,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190371)

<a id="sym-1190021"></a>

## FramePro::FrameProTLS::GetAndClearCurrentCallstackId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2933 · prototype

```
int FramePro::FrameProTLS::GetAndClearCurrentCallstackId(int64 start_time,int64 end_time)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190373)

<a id="sym-1190022"></a>

## FramePro::FrameProTLS::SetCurrentCallstackId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2935 · prototype

```
void FramePro::FrameProTLS::SetCurrentCallstackId(int id)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190374)

<a id="sym-1190023"></a>

## FramePro::FrameProTLS::IncScopeDepth

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2938 · function

```
void FramePro::FrameProTLS::IncScopeDepth()
```

AST · строки 2938–2938

```
2938 Операция — ++m_ScopeDepth
```

<a id="sym-1190024"></a>

## FramePro::FrameProTLS::DecScopeDepth

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2939 · function

```
void FramePro::FrameProTLS::DecScopeDepth()
```

AST · строки 2939–2939

```
2939 Операция — --m_ScopeDepth
2939 Вызывает FRAMEPRO_ASSERT(m_ScopeDepth >= 0)
```

<a id="sym-1190025"></a>

## FramePro::FrameProTLS::ShouldSendCallstacks

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2943 · function

```
bool FramePro::FrameProTLS::ShouldSendCallstacks() const
```

AST · строки 2943–2943

```
2943 Возвращает m_SendCallstacks
```

<a id="sym-1190026"></a>

## FramePro::FrameProTLS::SetSendCallstacks

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2945 · function

```
void FramePro::FrameProTLS::SetSendCallstacks(bool b)
```

Выполняет присваивание m_SendCallstacks из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2945–2945

```
2945 Записывает в m_SendCallstacks значение b
```

<a id="sym-1190027"></a>

## FramePro::FrameProTLS::GetCallstack

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2947 · prototype

```
CallstackResult FramePro::FrameProTLS::GetCallstack()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190372)

<a id="sym-1190028"></a>

## FramePro::FrameProTLS::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2951 · prototype

```
void FramePro::FrameProTLS::Clear()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190324)

<a id="sym-1190029"></a>

## FramePro::FrameProTLS::SendString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2953 · prototype

```
void FramePro::FrameProTLS::SendString(StringId string_id,const char * p_str,PacketType::Enum packet_type)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190340)

<a id="sym-1190030"></a>

## FramePro::FrameProTLS::SendString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2955 · prototype

```
void FramePro::FrameProTLS::SendString(StringId string_id,const wchar_t * p_str,PacketType::Enum packet_type)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190341)

<a id="sym-1190031"></a>

## FramePro::FrameProTLS::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2957 · prototype

```
void FramePro::FrameProTLS::SendSessionInfo(const void * p_data,int size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190339)

<a id="sym-1190032"></a>

## FramePro::FrameProTLS::UpdateStringMemorySize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2959 · prototype

```
void FramePro::FrameProTLS::UpdateStringMemorySize()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190325)

<a id="sym-1190033"></a>

## FramePro::FrameProTLS::FlushCurrentSendBuffer_no_lock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2961 · prototype

```
FRAMEPRO_NO_INLINE void FramePro::FrameProTLS::FlushCurrentSendBuffer_no_lock()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2737](symbols-1190.md#sym-1189976) · [строка 7108](symbols-1191.md#sym-1190331)

<a id="sym-1190034"></a>

## FramePro::FrameProTLS::AllocateCurrentSendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2963 · prototype

```
bool FramePro::FrameProTLS::AllocateCurrentSendBuffer()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190327)

<a id="sym-1190035"></a>

## FramePro::FrameProTLS::FreeCurrentSendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2965 · prototype

```
void FramePro::FrameProTLS::FreeCurrentSendBuffer()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190328)

<a id="sym-1190036"></a>

## FramePro::FrameProTLS::AllocateSendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2967 · prototype

```
SendBuffer * FramePro::FrameProTLS::AllocateSendBuffer()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190353)

<a id="sym-1190037"></a>

## FramePro::FrameProTLS::UpdateSendStringsImmediatelyFlag

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2969 · function

```
void FramePro::FrameProTLS::UpdateSendStringsImmediatelyFlag()
```

AST · строки 2969–2969

```
2969 Записывает в m_SendStringsImmediately значение m_RecordingToFile || !m_Interactive
```

<a id="sym-1190038"></a>

## FramePro::FrameProTLS::AddStringLiteral

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2971 · function

```
bool FramePro::FrameProTLS::AddStringLiteral(const void * p_string)
```

AST · строки 2971–2976

```
2973 Объявляет — bool added = m_LiteralStringSet.Add(p_string);
2974 Записывает в m_LiteralStringSetMemorySize значение m_LiteralStringSet.GetMemorySize()
2975 Возвращает added
```

<a id="sym-1190039"></a>

## FramePro::FrameProTLS::GetConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2978 · prototype

```
ConditionalParentScope * FramePro::FrameProTLS::GetConditionalParentScope(const char * p_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190355)

<a id="sym-1190040"></a>

## FramePro::FrameProTLS::CreateConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2980 · prototype

```
ConditionalParentScope * FramePro::FrameProTLS::CreateConditionalParentScope(const char * p_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190356)

<a id="sym-1190041"></a>

## FramePro::FrameProTLS::FlushConditionalChildSendBuffers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2982 · prototype

```
void FramePro::FrameProTLS::FlushConditionalChildSendBuffers()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190359)

<a id="sym-1190042"></a>

## FramePro::FrameProTLS::PushHiResTimerList

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2984 · prototype

```
void FramePro::FrameProTLS::PushHiResTimerList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1190043"></a>

## FramePro::FrameProTLS::PopHiResTimerList

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2986 · prototype

```
void FramePro::FrameProTLS::PopHiResTimerList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1190044"></a>

## FramePro::FrameProTLS::SendHiResTimerList

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2988 · prototype

```
void FramePro::FrameProTLS::SendHiResTimerList(HiResTimerList * p_hires_timers,int64 current_time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1190045"></a>

## FramePro::FrameProTLS::SendRootHiResTimerList

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2990 · prototype

```
void FramePro::FrameProTLS::SendRootHiResTimerList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1190046"></a>

## FramePro::FrameProTLS::HaveSentCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2992 · prototype

```
bool FramePro::FrameProTLS::HaveSentCustomStatInfo(StringId name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190365)

<a id="sym-1190047"></a>

## FramePro::FrameProTLS::SetHaveSentCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2994 · prototype

```
void FramePro::FrameProTLS::SetHaveSentCustomStatInfo(StringId name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190366)

<a id="sym-1190048"></a>

## FramePro::FrameProTLS::IsOnTLSThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 2997 · function

```
bool FramePro::FrameProTLS::IsOnTLSThread() const
```

AST · строки 2997–2997

```
2997 Возвращает Platform::GetCurrentThreadId() == m_ThreadId
```

<a id="sym-1190049"></a>

## FramePro::FrameProTLS::DeleteListItems

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3000 · function

```
void FramePro::FrameProTLS::DeleteListItems(List<T> & list)
```

AST · строки 3000–3007

```
3002 Цикл с условием — while (!list.IsEmpty())
3004   Объявляет — T* p_item = list.RemoveHead();
3005   Вызывает Delete(mp_Allocator, p_item)
```

<a id="sym-1190050"></a>

## FramePro::Event::Event

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3115 · function

```
FramePro::Event::Event(bool initial_state,bool auto_reset)
```

AST · строки 3115–3118

```
3117 Вызывает Platform::CreateEventX(m_OSEventMem, sizeof(m_OSEventMem), initial_state, auto_reset)
```

<a id="sym-1190051"></a>

## FramePro::Event::~Event

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3121 · function

```
FramePro::Event::~Event()
```

Передаёт управление Platform::DestroyEvent с аргументами m_OSEventMem. Сам вызов записан как отдельная инструкция.

AST · строки 3121–3124

```
3123 Вызывает Platform::DestroyEvent(m_OSEventMem)
```

<a id="sym-1190052"></a>

## FramePro::Event::Set

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3127 · function

```
void FramePro::Event::Set() const
```

Передаёт управление Platform::SetEvent с аргументами m_OSEventMem. Сам вызов записан как отдельная инструкция.

AST · строки 3127–3130

```
3129 Вызывает Platform::SetEvent(m_OSEventMem)
```

<a id="sym-1190053"></a>

## FramePro::Event::Reset

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3133 · function

```
void FramePro::Event::Reset()
```

Передаёт управление Platform::ResetEvent с аргументами m_OSEventMem. Сам вызов записан как отдельная инструкция.

AST · строки 3133–3136

```
3135 Вызывает Platform::ResetEvent(m_OSEventMem)
```

<a id="sym-1190054"></a>

## FramePro::Event::Wait

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3139 · function

```
int FramePro::Event::Wait(int timeout=-1) const
```

Возвращает результат Platform::WaitEvent с аргументами m_OSEventMem, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3139–3142

```
3141 Возвращает Platform::WaitEvent(m_OSEventMem, timeout)
```

<a id="sym-1190055"></a>

## FramePro::Thread::Thread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3165 · prototype

```
FramePro::Thread::Thread()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190398)

<a id="sym-1190056"></a>

## FramePro::Thread::~Thread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3167 · prototype

```
FramePro::Thread::~Thread()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190399)

<a id="sym-1190057"></a>

## FramePro::Thread::CreateThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3169 · prototype

```
bool FramePro::Thread::CreateThread(ThreadMain p_thread_main,void * p_param,Allocator * p_allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1190058"></a>

## FramePro::Thread::IsAlive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3171 · function

```
bool FramePro::Thread::IsAlive() const
```

AST · строки 3171–3171

```
3171 Возвращает m_Alive
```

<a id="sym-1190059"></a>

## FramePro::Thread::SetPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3173 · prototype

```
void FramePro::Thread::SetPriority(int priority)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190402)

<a id="sym-1190060"></a>

## FramePro::Thread::SetAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3175 · prototype

```
void FramePro::Thread::SetAffinity(int affinity)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190403)

<a id="sym-1190061"></a>

## FramePro::Thread::WaitForThreadToTerminate

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3177 · prototype

```
void FramePro::Thread::WaitForThreadToTerminate(int timeout)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190404)

<a id="sym-1190062"></a>

## FramePro::Thread::ThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3180 · prototype

```
int FramePro::Thread::ThreadMain(void * p_context)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190401)

<a id="sym-1190063"></a>

## FramePro::File::File

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3216 · function

```
FramePro::File::File()
```

AST · строки 3216–3219

```
3217 Инициализирует — : m_Opened(false)
3218 Пустое тело функции.
```

<a id="sym-1190064"></a>

## FramePro::File::SetAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3222 · function

```
void FramePro::File::SetAllocator(Allocator * p_allocator)
```

Передаёт управление m_Filename.SetAllocator с аргументами p_allocator. Сам вызов записан как отдельная инструкция.

AST · строки 3222–3225

```
3224 Вызывает m_Filename.SetAllocator(p_allocator)
```

<a id="sym-1190065"></a>

## FramePro::File::OpenForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3228 · function

```
bool FramePro::File::OpenForRead(const char * p_filename)
```

AST · строки 3228–3234

```
3230 Вызывает FRAMEPRO_ASSERT(!m_Opened)
3231 Записывает в m_Filename значение p_filename
3232 Записывает в m_Opened значение Platform::OpenFileForRead(m_OSFile, m_OSFileMaxSize, p_filename)
3233 Возвращает m_Opened
```

<a id="sym-1190066"></a>

## FramePro::File::OpenForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3237 · function

```
bool FramePro::File::OpenForRead(const wchar_t * p_filename)
```

AST · строки 3237–3243

```
3239 Вызывает FRAMEPRO_ASSERT(!m_Opened)
3240 Записывает в m_Filename значение p_filename
3241 Записывает в m_Opened значение Platform::OpenFileForRead(m_OSFile, m_OSFileMaxSize, p_filename)
3242 Возвращает m_Opened
```

<a id="sym-1190067"></a>

## FramePro::File::OpenForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3246 · function

```
bool FramePro::File::OpenForWrite(const char * p_filename)
```

AST · строки 3246–3252

```
3248 Вызывает FRAMEPRO_ASSERT(!m_Opened)
3249 Записывает в m_Filename значение p_filename
3250 Записывает в m_Opened значение Platform::OpenFileForWrite(m_OSFile, m_OSFileMaxSize, p_filename)
3251 Возвращает m_Opened
```

<a id="sym-1190068"></a>

## FramePro::File::OpenForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3255 · function

```
bool FramePro::File::OpenForWrite(const wchar_t * p_filename)
```

AST · строки 3255–3261

```
3257 Вызывает FRAMEPRO_ASSERT(!m_Opened)
3258 Записывает в m_Filename значение p_filename
3259 Записывает в m_Opened значение Platform::OpenFileForWrite(m_OSFile, m_OSFileMaxSize, p_filename)
3260 Возвращает m_Opened
```

<a id="sym-1190069"></a>

## FramePro::File::Close

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3264 · function

```
void FramePro::File::Close()
```

AST · строки 3264–3270

```
3266 Вызывает FRAMEPRO_ASSERT(m_Opened)
3267 Вызывает m_Filename.Clear()
3268 Вызывает Platform::CloseFile(m_OSFile)
3269 Записывает в m_Opened значение false
```

<a id="sym-1190070"></a>

## FramePro::File::Read

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3273 · function

```
void FramePro::File::Read(void * p_data,size_t size)
```

AST · строки 3273–3277

```
3275 Вызывает FRAMEPRO_ASSERT(m_Opened)
3276 Вызывает Platform::ReadFromFile(m_OSFile, p_data, size)
```

<a id="sym-1190071"></a>

## FramePro::File::Write

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3280 · function

```
void FramePro::File::Write(const void * p_data,size_t size)
```

AST · строки 3280–3284

```
3282 Вызывает FRAMEPRO_ASSERT(m_Opened)
3283 Вызывает Platform::WriteToFile(m_OSFile, p_data, size)
```

<a id="sym-1190072"></a>

## FramePro::File::IsOpened

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3287 · function

```
bool FramePro::File::IsOpened() const
```

AST · строки 3287–3290

```
3289 Возвращает m_Opened
```

<a id="sym-1190073"></a>

## FramePro::File::GetSize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3293 · function

```
size_t FramePro::File::GetSize() const
```

AST · строки 3293–3297

```
3295 Вызывает FRAMEPRO_ASSERT(m_Opened)
3296 Возвращает Platform::GetFileSize(m_OSFile)
```

<a id="sym-1190074"></a>

## FramePro::File::GetFilename

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3300 · function

```
const DynamicWString & FramePro::File::GetFilename() const
```

Границы Ctags · строки 3300–3303

```
3302 Возвращает m_Filename
```

<a id="sym-1190075"></a>

## FramePro::FrameProSession::FrameProSession

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3336 · prototype

```
FramePro::FrameProSession::FrameProSession()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190247)

<a id="sym-1190076"></a>

## FramePro::FrameProSession::~FrameProSession

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3338 · prototype

```
FramePro::FrameProSession::~FrameProSession()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190248)

<a id="sym-1190077"></a>

## FramePro::FrameProSession::BlockSockets

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3340 · prototype

```
void FramePro::FrameProSession::BlockSockets()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190283)

<a id="sym-1190078"></a>

## FramePro::FrameProSession::UnblockSockets

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3342 · prototype

```
void FramePro::FrameProSession::UnblockSockets()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190284)

<a id="sym-1190079"></a>

## FramePro::FrameProSession::FrameStart

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3344 · prototype

```
void FramePro::FrameProSession::FrameStart()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190287)

<a id="sym-1190080"></a>

## FramePro::FrameProSession::Shutdown

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3346 · prototype

```
void FramePro::FrameProSession::Shutdown()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190285)

<a id="sym-1190081"></a>

## FramePro::FrameProSession::GetClockFrequency

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3348 · prototype

```
int64 FramePro::FrameProSession::GetClockFrequency()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190286)

<a id="sym-1190082"></a>

## FramePro::FrameProSession::AddFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3350 · prototype

```
bool FramePro::FrameProSession::AddFrameProTLS(FrameProTLS * p_framepro_tls)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190289)

<a id="sym-1190083"></a>

## FramePro::FrameProSession::RemoveFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3352 · prototype

```
void FramePro::FrameProSession::RemoveFrameProTLS(FrameProTLS * p_framepro_tls)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190290)

<a id="sym-1190084"></a>

## FramePro::FrameProSession::SetPort

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3354 · prototype

```
void FramePro::FrameProSession::SetPort(int port)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190249)

<a id="sym-1190085"></a>

## FramePro::FrameProSession::SetAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3356 · prototype

```
void FramePro::FrameProSession::SetAllocator(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190250)

<a id="sym-1190086"></a>

## FramePro::FrameProSession::GetAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3358 · function

```
Allocator * FramePro::FrameProSession::GetAllocator()
```

AST · строки 3358–3364

```
3360 Если (!m_Allocator.HasAllocator())
3361   Вызывает CreateDefaultAllocator()
3363 Возвращает &m_Allocator
```

<a id="sym-1190087"></a>

## FramePro::FrameProSession::SetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3366 · prototype

```
void FramePro::FrameProSession::SetThreadName(const char * p_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190291)

<a id="sym-1190088"></a>

## FramePro::FrameProSession::SetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3368 · prototype

```
void FramePro::FrameProSession::SetThreadName(int thread_id,const char * p_name)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190292)

<a id="sym-1190089"></a>

## FramePro::FrameProSession::StartRecording

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3370 · prototype

```
void FramePro::FrameProSession::StartRecording(const char * p_filename,bool context_switches,bool callstacks,int64 max_file_size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190298)

<a id="sym-1190090"></a>

## FramePro::FrameProSession::StartRecording

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3372 · prototype

```
void FramePro::FrameProSession::StartRecording(const wchar_t * p_filename,bool context_switches,bool callstacks,int64 max_file_size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190299)

<a id="sym-1190091"></a>

## FramePro::FrameProSession::StopRecording

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3374 · prototype

```
void FramePro::FrameProSession::StopRecording()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190300)

<a id="sym-1190092"></a>

## FramePro::FrameProSession::RegisterConnectionChangedCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3376 · prototype

```
void FramePro::FrameProSession::RegisterConnectionChangedCallback(ConnectionChangedCallback p_callback,void * p_context)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190295)

<a id="sym-1190093"></a>

## FramePro::FrameProSession::UnregisterConnectionChangedCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3378 · prototype

```
void FramePro::FrameProSession::UnregisterConnectionChangedCallback(ConnectionChangedCallback p_callback)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190296)

<a id="sym-1190094"></a>

## FramePro::FrameProSession::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3380 · prototype

```
void FramePro::FrameProSession::SetThreadPriority(int priority)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190302)

<a id="sym-1190095"></a>

## FramePro::FrameProSession::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3382 · prototype

```
void FramePro::FrameProSession::SetThreadAffinity(int affinity)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190303)

<a id="sym-1190096"></a>

## FramePro::FrameProSession::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3384 · prototype

```
void FramePro::FrameProSession::SendSessionInfo(const char * p_name,const char * p_value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190280)

<a id="sym-1190097"></a>

## FramePro::FrameProSession::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3386 · prototype

```
void FramePro::FrameProSession::SendSessionInfo(const wchar_t * p_name,const wchar_t * p_value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190281)

<a id="sym-1190098"></a>

## FramePro::FrameProSession::AddCustomStatTimer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3388 · prototype

```
void FramePro::FrameProSession::AddCustomStatTimer(CustomStatTimer * p_timer)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190304)

<a id="sym-1190099"></a>

## FramePro::FrameProSession::CallConditionalParentScopeCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3390 · prototype

```
bool FramePro::FrameProSession::CallConditionalParentScopeCallback(ConditionalParentScopeCallback p_callback,const char * p_name,int64 start_time,int64 end_time)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190307)

<a id="sym-1190100"></a>

## FramePro::FrameProSession::SetConditionalScopeMinTimeInMicroseconds

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3392 · prototype

```
void FramePro::FrameProSession::SetConditionalScopeMinTimeInMicroseconds(int64 value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190308)

<a id="sym-1190101"></a>

## FramePro::FrameProSession::SetScopeColour

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3394 · prototype

```
void FramePro::FrameProSession::SetScopeColour(StringId name,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190309)

<a id="sym-1190102"></a>

## FramePro::FrameProSession::SetCustomStatGraph

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3396 · prototype

```
void FramePro::FrameProSession::SetCustomStatGraph(StringId name,StringId graph)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190311)

<a id="sym-1190103"></a>

## FramePro::FrameProSession::SetCustomStatUnit

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3398 · prototype

```
void FramePro::FrameProSession::SetCustomStatUnit(StringId name,StringId unit)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190312)

<a id="sym-1190104"></a>

## FramePro::FrameProSession::SetCustomStatColour

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3400 · prototype

```
void FramePro::FrameProSession::SetCustomStatColour(StringId name,uint colour)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190313)

<a id="sym-1190105"></a>

## FramePro::FrameProSession::SendScopeCallstack

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3402 · prototype

```
void FramePro::FrameProSession::SendScopeCallstack()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190314)

<a id="sym-1190106"></a>

## FramePro::FrameProSession::Initialise

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3405 · prototype

```
void FramePro::FrameProSession::Initialise(FrameProTLS * p_framepro_tls)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190270)

<a id="sym-1190107"></a>

## FramePro::FrameProSession::StopRecording_NoLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3407 · prototype

```
void FramePro::FrameProSession::StopRecording_NoLock()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190301)

<a id="sym-1190108"></a>

## FramePro::FrameProSession::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3409 · prototype

```
void FramePro::FrameProSession::SendSessionInfo(StringId name,StringId value)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190282)

<a id="sym-1190109"></a>

## FramePro::FrameProSession::CreateDefaultAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3411 · prototype

```
void FramePro::FrameProSession::CreateDefaultAllocator()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190252)

<a id="sym-1190110"></a>

## FramePro::FrameProSession::SetAllocatorInternal

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3413 · prototype

```
void FramePro::FrameProSession::SetAllocatorInternal(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190251)

<a id="sym-1190111"></a>

## FramePro::FrameProSession::InitialiseConnection

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3415 · prototype

```
bool FramePro::FrameProSession::InitialiseConnection(FrameProTLS * p_framepro_tls)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190269)

<a id="sym-1190112"></a>

## FramePro::FrameProSession::CalculateTimerFrequency

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3417 · prototype

```
FRAMEPRO_FORCE_INLINE void FramePro::FrameProSession::CalculateTimerFrequency()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5116](symbols-1191.md#sym-1190247)

<a id="sym-1190113"></a>

## FramePro::FrameProSession::SetConnected

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3419 · prototype

```
void FramePro::FrameProSession::SetConnected(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1190114"></a>

## FramePro::FrameProSession::Send

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3421 · prototype

```
bool FramePro::FrameProSession::Send(const void * p_data,int size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190273)

<a id="sym-1190115"></a>

## FramePro::FrameProSession::SendFrameBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3423 · prototype

```
void FramePro::FrameProSession::SendFrameBuffer()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190274)

<a id="sym-1190116"></a>

## FramePro::FrameProSession::StaticSendThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3425 · prototype

```
int FramePro::FrameProSession::StaticSendThreadMain(void *)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190254)

<a id="sym-1190117"></a>

## FramePro::FrameProSession::SendThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3427 · prototype

```
int FramePro::FrameProSession::SendThreadMain()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190255)

<a id="sym-1190118"></a>

## FramePro::FrameProSession::Disconnect

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3429 · prototype

```
void FramePro::FrameProSession::Disconnect(bool wait_for_threads_to_exit=true)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190276)

<a id="sym-1190119"></a>

## FramePro::FrameProSession::Disconnect_NoLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3431 · prototype

```
void FramePro::FrameProSession::Disconnect_NoLock(bool wait_for_threads_to_exit=true)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190277)

<a id="sym-1190120"></a>

## FramePro::FrameProSession::SendRecordedDataAndDisconnect

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3433 · prototype

```
void FramePro::FrameProSession::SendRecordedDataAndDisconnect()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190275)

<a id="sym-1190121"></a>

## FramePro::FrameProSession::SendHeartbeatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3435 · prototype

```
void FramePro::FrameProSession::SendHeartbeatInfo(FrameProTLS * p_framepro_tls)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190278)

<a id="sym-1190122"></a>

## FramePro::FrameProSession::SendImmediate

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3437 · prototype

```
void FramePro::FrameProSession::SendImmediate(void * p_data,int size,FrameProTLS * p_framepro_tls)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190279)

<a id="sym-1190123"></a>

## FramePro::FrameProSession::HasSetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3439 · prototype

```
bool FramePro::FrameProSession::HasSetThreadName(int thread_id) const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190293)

<a id="sym-1190124"></a>

## FramePro::FrameProSession::OnConnectionChanged

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3441 · prototype

```
void FramePro::FrameProSession::OnConnectionChanged(bool connected,const DynamicWString & filename) const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190297)

<a id="sym-1190125"></a>

## FramePro::FrameProSession::GetConnectionChangedCallbackIndex

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3443 · prototype

```
int FramePro::FrameProSession::GetConnectionChangedCallbackIndex(ConnectionChangedCallback p_callback)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190294)

<a id="sym-1190126"></a>

## FramePro::FrameProSession::GetMemoryUsage

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3445 · prototype

```
size_t FramePro::FrameProSession::GetMemoryUsage() const
```

[Разбор связанной реализации](symbols-1191.md#sym-1190288)

<a id="sym-1190127"></a>

## FramePro::FrameProSession::CreateSendThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3447 · prototype

```
void FramePro::FrameProSession::CreateSendThread()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190265)

<a id="sym-1190128"></a>

## FramePro::FrameProSession::ContextSwitchCallback_Static

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3449 · prototype

```
void FramePro::FrameProSession::ContextSwitchCallback_Static(const ContextSwitch & context_switch,void * p_param)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190267)

<a id="sym-1190129"></a>

## FramePro::FrameProSession::ContextSwitchCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3451 · prototype

```
void FramePro::FrameProSession::ContextSwitchCallback(const ContextSwitch & context_switch)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190268)

<a id="sym-1190130"></a>

## FramePro::FrameProSession::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3453 · prototype

```
void FramePro::FrameProSession::StartRecordingContextSitches()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190263)

<a id="sym-1190131"></a>

## FramePro::FrameProSession::FlushCustomStatTimers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3455 · prototype

```
void FramePro::FrameProSession::FlushCustomStatTimers(FrameProTLS * p_framepro_tls)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190305)

<a id="sym-1190132"></a>

## FramePro::FrameProSession::ClearCustomStatTimers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3457 · prototype

```
void FramePro::FrameProSession::ClearCustomStatTimers()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190306)

<a id="sym-1190133"></a>

## FramePro::FrameProSession::SendExtraModuleInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3459 · prototype

```
void FramePro::FrameProSession::SendExtraModuleInfo(int64 ModuleBase,FrameProTLS * p_framepro_tls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1190134"></a>

## FramePro::FrameProSession::InitialiseFileCache

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3462 · prototype

```
bool FramePro::FrameProSession::InitialiseFileCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1190135"></a>

## FramePro::FrameProSession::StaticConnectThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3464 · prototype

```
int FramePro::FrameProSession::StaticConnectThreadMain(void *)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190256)

<a id="sym-1190136"></a>

## FramePro::FrameProSession::ConnectThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3466 · prototype

```
int FramePro::FrameProSession::ConnectThreadMain()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190257)

<a id="sym-1190137"></a>

## FramePro::FrameProSession::StaticReceiveThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3468 · prototype

```
int FramePro::FrameProSession::StaticReceiveThreadMain(void *)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190258)

<a id="sym-1190138"></a>

## FramePro::FrameProSession::OnReceiveThreadExit

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3470 · prototype

```
int FramePro::FrameProSession::OnReceiveThreadExit()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190264)

<a id="sym-1190139"></a>

## FramePro::FrameProSession::ReceiveThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3472 · prototype

```
int FramePro::FrameProSession::ReceiveThreadMain()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190260)

<a id="sym-1190140"></a>

## FramePro::FrameProSession::OpenListenSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3474 · prototype

```
void FramePro::FrameProSession::OpenListenSocket()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190271)

<a id="sym-1190141"></a>

## FramePro::FrameProSession::StartConnectThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3476 · prototype

```
void FramePro::FrameProSession::StartConnectThread()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190272)

<a id="sym-1190142"></a>

## FramePro::FrameProSession::CreateReceiveThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3478 · prototype

```
void FramePro::FrameProSession::CreateReceiveThread()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190266)

<a id="sym-1190143"></a>

## FramePro::FrameProSession::SendOnMainThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3481 · prototype

```
void FramePro::FrameProSession::SendOnMainThread(void * p_src,int size)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190259)

<a id="sym-1190144"></a>

## FramePro::FrameProSession::SendOnMainThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3484 · function

```
void FramePro::FrameProSession::SendOnMainThread(T & packet)
```

AST · строки 3484–3487

```
3486 Вызывает SendOnMainThread(&packet, sizeof(packet))
```

<a id="sym-1190145"></a>

## FramePro::FrameProSession::SetCallstacksEnabled

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3490 · prototype

```
void FramePro::FrameProSession::SetCallstacksEnabled(bool enabled)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190261)

<a id="sym-1190146"></a>

## FramePro::FrameProSession::SendModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3492 · prototype

```
void FramePro::FrameProSession::SendModules()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190262)

<a id="sym-1190147"></a>

## FramePro::FrameProSession::SendScopeColours

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3495 · prototype

```
void FramePro::FrameProSession::SendScopeColours()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190310)

<a id="sym-1190148"></a>

## FramePro::FrameProSession::SendCustomStatGraphs

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3497 · prototype

```
void FramePro::FrameProSession::SendCustomStatGraphs()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190315)

<a id="sym-1190149"></a>

## FramePro::FrameProSession::SendCustomStatUnits

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3499 · prototype

```
void FramePro::FrameProSession::SendCustomStatUnits()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190316)

<a id="sym-1190150"></a>

## FramePro::FrameProSession::SendCustomStatColours

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3501 · prototype

```
void FramePro::FrameProSession::SendCustomStatColours()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190317)

<a id="sym-1190151"></a>

## FramePro::GetFrameProSession

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3633 · function

```
FrameProSession & FramePro::GetFrameProSession()
```

Границы Ctags · строки 3633–3637

```
3635 Объявляет — static FrameProSession session;
3636 Возвращает session
```

<a id="sym-1190152"></a>

## FramePro::GetFrameProTLSSlot

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3641 · function

```
uint FramePro::GetFrameProTLSSlot()
```

AST · строки 3641–3645

```
3643 Объявляет — static uint slot = Platform::AllocateTLSSlot();
3644 Возвращает slot
```

<a id="sym-1190153"></a>

## FramePro::CreateFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3649 · function

```
FRAMEPRO_NO_INLINE FrameProTLS * FramePro::CreateFrameProTLS()
```

Границы Ctags · строки 3649–3674

```
3651 Объявляет — FrameProSession& framepro_session = GetFrameProSession();
3653 Объявляет — Allocator* p_allocator = framepro_session.GetAllocator();
3655 Объявляет — FrameProTLS* p_framepro_tls = (FrameProTLS*)p_allocator->Alloc(sizeof(FrameProTLS));
3657 Если (!p_framepro_tls)
3658   Возвращает nullptr
3660 Операция — new (p_framepro_tls)FrameProTLS(p_allocator, framepro_session.GetClockFrequency())
3662 Если (!framepro_session.AddFrameProTLS(p_framepro_tls))
3663   Возвращает NULL
3665 Ветка препроцессора — #if FRAMEPRO_USE_TLS_SLOTS
3666   Объявляет — int slot = GetFrameProTLSSlot();
3667   Ветка препроцессора — #else
3668     Объявляет — int slot = 0;
3671 Вызывает Platform::SetTLSValue(slot, p_framepro_tls)
3673 Возвращает p_framepro_tls
```

<a id="sym-1190154"></a>

## FramePro::DestroyFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3677 · function

```
FRAMEPRO_NO_INLINE void FramePro::DestroyFrameProTLS(FrameProTLS * p_framepro_tls)
```

AST · строки 3677–3686

```
3679 Объявляет — FrameProSession& framepro_session = GetFrameProSession();
3681 Вызывает framepro_session.RemoveFrameProTLS(p_framepro_tls)
3683 Вызывает p_framepro_tls->~FrameProTLS()
3685 Вызывает framepro_session.GetAllocator()->Free(p_framepro_tls)
```

<a id="sym-1190155"></a>

## FramePro::SendWaitEventPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3689 · function

```
void FramePro::SendWaitEventPacket(int64 event_id,int64 time,int core,PacketType::Enum packet_type)
```

AST · строки 3689–3711

```
3695 Если (!g_Connected)
3696   Завершает вызов без значения
3698 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
3699 Если (!p_framepro_tls)
3700   Завершает вызов без значения
3702 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
3704 Объявляет — WaitEventPacket* p_packet = p_framepro_tls->AllocateSpaceInBuffer<WaitEventPacket>();
3706 Записывает в p_packet->m_PacketType значение packet_type
3707 Записывает в p_packet->m_Thread значение p_framepro_tls->GetThreadId()
3708 Записывает в p_packet->m_Core значение core
3709 Записывает в p_packet->m_EventId значение event_id
3710 Записывает в p_packet->m_Time значение time
```

<a id="sym-1190156"></a>

## FramePro::SetAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3715 · function

```
void FramePro::SetAllocator(Allocator * p_allocator)
```

AST · строки 3715–3718

```
3717 Вызывает GetFrameProSession().SetAllocator(p_allocator)
```

<a id="sym-1190157"></a>

## FramePro::DebugBreak

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3721 · function

```
void FramePro::DebugBreak()
```

Передаёт управление Platform::DebugBreak без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3721–3724

```
3723 Вызывает Platform::DebugBreak()
```

<a id="sym-1190158"></a>

## FramePro::Shutdown

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3727 · function

```
void FramePro::Shutdown()
```

AST · строки 3727–3730

```
3729 Вызывает GetFrameProSession().Shutdown()
```

<a id="sym-1190159"></a>

## FramePro::FrameStart

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3733 · function

```
void FramePro::FrameStart()
```

AST · строки 3733–3736

```
3735 Вызывает GetFrameProSession().FrameStart()
```

<a id="sym-1190160"></a>

## FramePro::RegisterConnectionChangedCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3739 · function

```
void FramePro::RegisterConnectionChangedCallback(ConnectionChangedCallback p_callback,void * p_context)
```

AST · строки 3739–3742

```
3741 Вызывает GetFrameProSession().RegisterConnectionChangedCallback(p_callback, p_context)
```

<a id="sym-1190161"></a>

## FramePro::UnregisterConnectionChangedcallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3745 · function

```
void FramePro::UnregisterConnectionChangedcallback(ConnectionChangedCallback p_callback)
```

AST · строки 3745–3748

```
3747 Вызывает GetFrameProSession().UnregisterConnectionChangedCallback(p_callback)
```

<a id="sym-1190162"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3751 · function

```
void FramePro::AddTimeSpan(const char * p_name_and_source_info,int64 start_time,int64 end_time)
```

AST с фрагментами · строки 3751–3827

```
3753 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
3754 Если (!p_framepro_tls)
3755   Завершает вызов без значения
3757 Ветка препроцессора — #ifdef FRAMEPRO_SCOPE_MIN_TIME
3758   Если (end_time - start_time < p_framepro_tls->GetScopeMinTime())
3759     Завершает вызов без значения
3762 Вызывает p_framepro_tls->SubmitHiResTimers(start_time, end_time)
3765 Если (p_framepro_tls->SendStringsImmediately())
3766   Вызывает p_framepro_tls->SendString(p_name_and_source_info, PacketType::NameAndSourceInfoPacket)
3768 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
3769   Объявляет — int current_callstack_id = p_framepro_tls->GetAndClearCurrentCallstackId(start_time, end_time);
3771   Если (current_callstack_id != -1 || p_framepro_tls->ShouldSendCallstacks())
3773     Объявляет — CallstackResult callstack_result;
3775     Если (current_callstack_id == -1)
3777       Записывает в callstack_result значение p_framepro_tls->GetCallstack()
3778       Записывает в current_callstack_id значение callstack_result.mp_Callstack->m_ID
3780     Иначе
3782       Вызывает p_framepro_tls->SetCurrentCallstackId(-1)
3785     Объявляет — int send_size = sizeof(TimeSpanPacket) + sizeof(TimeSpanCallstackPacket);
3786     Если (callstack_result.m_IsNew)
3787       Обновляет send_size операцией += с callstack_result.mp_Callstack->m_Size * sizeof(uint64)
3790     Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
3792     Объявляет — TimeSpanPacket* p_packet = (TimeSpanPacket*)p_framepro_tls->AllocateSpaceInBuffer(send_size);
3794     Записывает в p_packet->m_PacketType_AndCore значение PacketType::TimeSpanWithCallstack | (FramePro::Platform::GetCore() << 16)
3795     Записывает в p_packet->m_ThreadId значение p_framepro_tls->GetThreadId()
3796     Записывает в p_packet->m_NameAndSourceInfo значение (StringId)p_name_and_source_info
3797     Записывает в p_packet->m_StartTime значение start_time
3798     Записывает в p_packet->m_EndTime значение end_time
3800     Объявляет — TimeSpanCallstackPacket* p_callstack_packet = (TimeSpanCallstackPacket*)(p_packet + 1);
3801     Записывает в p_callstack_packet->m_CallstackId значение current_callstack_id
3802     Записывает в p_callstack_packet->m_CallstackSize значение 0
3804     Если (callstack_result.m_IsNew)
3806       Записывает в p_callstack_packet->m_CallstackSize значение callstack_result.mp_Callstack->m_Size
3807       Вызывает memcpy( (char*)(p_callstack_packet + 1), callstack_result.mp_Callstack->mp_Stack, callstack_result.mp_Callstack->m_Size * sizeof(uint64))
3814   Фрагмент с неоднозначным синтаксисом — else
3817 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
3819 Объявляет — TimeSpanPacket* p_packet = p_framepro_tls->AllocateSpaceInBuffer<TimeSpanPacket>();
3821 Записывает в p_packet->m_PacketType_AndCore значение PacketType::TimeSpan | (FramePro::Platform::GetCore() << 16)
3822 Записывает в p_packet->m_ThreadId значение p_framepro_tls->GetThreadId()
3823 Записывает в p_packet->m_NameAndSourceInfo значение (StringId)p_name_and_source_info
3824 Записывает в p_packet->m_StartTime значение start_time
3825 Записывает в p_packet->m_EndTime значение end_time
```

<a id="sym-1190163"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3830 · function

```
void FramePro::AddTimeSpan(const wchar_t * p_name_and_source_info,int64 start_time,int64 end_time)
```

AST с фрагментами · строки 3830–3908

```
3832 Вызывает FRAMEPRO_ASSERT(start_time <= end_time)
3834 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
3835 Если (!p_framepro_tls)
3836   Завершает вызов без значения
3838 Вызывает p_framepro_tls->SubmitHiResTimers(start_time, end_time)
3840 Ветка препроцессора — #ifdef FRAMEPRO_SCOPE_MIN_TIME
3841   Если (end_time - start_time < p_framepro_tls->GetScopeMinTime())
3842     Завершает вызов без значения
3846 Если (p_framepro_tls->SendStringsImmediately())
3847   Вызывает p_framepro_tls->SendString(p_name_and_source_info, PacketType::NameAndSourceInfoPacketW)
3849 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
3850   Объявляет — int current_callstack_id = p_framepro_tls->GetAndClearCurrentCallstackId(start_time, end_time);
3852   Если (current_callstack_id != -1 || p_framepro_tls->ShouldSendCallstacks())
3854     Объявляет — CallstackResult callstack_result;
3856     Если (current_callstack_id == -1)
3858       Записывает в callstack_result значение p_framepro_tls->GetCallstack()
3859       Записывает в current_callstack_id значение callstack_result.mp_Callstack->m_ID
3861     Иначе
3863       Вызывает p_framepro_tls->SetCurrentCallstackId(-1)
3866     Объявляет — int send_size = sizeof(TimeSpanPacket) + sizeof(TimeSpanCallstackPacket);
3867     Если (callstack_result.m_IsNew)
3868       Обновляет send_size операцией += с callstack_result.mp_Callstack->m_Size * sizeof(uint64)
3871     Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
3873     Объявляет — TimeSpanPacket* p_packet = (TimeSpanPacket*)p_framepro_tls->AllocateSpaceInBuffer(send_size);
3875     Записывает в p_packet->m_PacketType_AndCore значение PacketType::TimeSpanWWithCallstack | (FramePro::Platform::GetCore() << 16)
3876     Записывает в p_packet->m_ThreadId значение p_framepro_tls->GetThreadId()
3877     Записывает в p_packet->m_NameAndSourceInfo значение (StringId)p_name_and_source_info
3878     Записывает в p_packet->m_StartTime значение start_time
3879     Записывает в p_packet->m_EndTime значение end_time
3881     Объявляет — TimeSpanCallstackPacket* p_callstack_packet = (TimeSpanCallstackPacket*)(p_packet + 1);
3882     Записывает в p_callstack_packet->m_CallstackId значение current_callstack_id
3883     Записывает в p_callstack_packet->m_CallstackSize значение 0
3885     Если (callstack_result.m_IsNew)
3887       Записывает в p_callstack_packet->m_CallstackSize значение callstack_result.mp_Callstack->m_Size
3888       Вызывает memcpy( (char*)(p_callstack_packet + 1), callstack_result.mp_Callstack->mp_Stack, callstack_result.mp_Callstack->m_Size * sizeof(uint64))
3895   Фрагмент с неоднозначным синтаксисом — else
3898 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
3900 Объявляет — TimeSpanPacket* p_packet = p_framepro_tls->AllocateSpaceInBuffer<TimeSpanPacket>();
3902 Записывает в p_packet->m_PacketType_AndCore значение PacketType::TimeSpanW | (FramePro::Platform::GetCore() << 16)
3903 Записывает в p_packet->m_ThreadId значение p_framepro_tls->GetThreadId()
3904 Записывает в p_packet->m_NameAndSourceInfo значение (StringId)p_name_and_source_info
3905 Записывает в p_packet->m_StartTime значение start_time
3906 Записывает в p_packet->m_EndTime значение end_time
```

<a id="sym-1190164"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3912 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FramePro::AddTimeSpan(StringId name,const char * p_source_info,int64 start_time,int64 end_time)
```

AST с фрагментами · строки 3912–3992

```
3914 Вызывает FRAMEPRO_ASSERT(start_time <= end_time)
3916 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
3917 Если (!p_framepro_tls)
3918   Завершает вызов без значения
3920 Вызывает p_framepro_tls->SubmitHiResTimers(start_time, end_time)
3922 Ветка препроцессора — #ifdef FRAMEPRO_SCOPE_MIN_TIME
3923   Если (end_time - start_time < p_framepro_tls->GetScopeMinTime())
3924     Завершает вызов без значения
3928 Если (p_framepro_tls->SendStringsImmediately())
3929   Вызывает p_framepro_tls->SendString(p_source_info, PacketType::SourceInfoPacket)
3931 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
3932   Объявляет — int current_callstack_id = p_framepro_tls->GetAndClearCurrentCallstackId(start_time, end_time);
3934   Если (current_callstack_id != -1 || p_framepro_tls->ShouldSendCallstacks())
3936     Объявляет — CallstackResult callstack_result;
3938     Если (current_callstack_id == -1)
3940       Записывает в callstack_result значение p_framepro_tls->GetCallstack()
3941       Записывает в current_callstack_id значение callstack_result.mp_Callstack->m_ID
3943     Иначе
3945       Вызывает p_framepro_tls->SetCurrentCallstackId(-1)
3948     Объявляет — int send_size = sizeof(NamedTimeSpanPacket) + sizeof(TimeSpanCallstackPacket);
3949     Если (callstack_result.m_IsNew)
3950       Обновляет send_size операцией += с callstack_result.mp_Callstack->m_Size * sizeof(uint64)
3953     Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
3955     Объявляет — NamedTimeSpanPacket* p_packet = (NamedTimeSpanPacket*)p_framepro_tls->AllocateSpaceInBuffer(send_size);
3957     Записывает в p_packet->m_PacketType_AndCore значение PacketType::NamedTimeSpanWithCallstack | (FramePro::Platform::GetCore() << 16)
3958     Записывает в p_packet->m_ThreadId значение p_framepro_tls->GetThreadId()
3959     Записывает в p_packet->m_Name значение name
3960     Записывает в p_packet->m_SourceInfo значение (StringId)p_source_info
3961     Записывает в p_packet->m_StartTime значение start_time
3962     Записывает в p_packet->m_EndTime значение end_time
3964     Объявляет — TimeSpanCallstackPacket* p_callstack_packet = (TimeSpanCallstackPacket*)(p_packet + 1);
3965     Записывает в p_callstack_packet->m_CallstackId значение current_callstack_id
3966     Записывает в p_callstack_packet->m_CallstackSize значение 0
3968     Если (callstack_result.m_IsNew)
3970       Записывает в p_callstack_packet->m_CallstackSize значение callstack_result.mp_Callstack->m_Size
3971       Вызывает memcpy( (char*)(p_callstack_packet + 1), callstack_result.mp_Callstack->mp_Stack, callstack_result.mp_Callstack->m_Size * sizeof(uint64))
3978   Фрагмент с неоднозначным синтаксисом — else
3981 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
3983 Объявляет — NamedTimeSpanPacket* p_packet = p_framepro_tls->AllocateSpaceInBuffer<NamedTimeSpanPacket>();
3985 Записывает в p_packet->m_PacketType_AndCore значение PacketType::NamedTimeSpan | (FramePro::Platform::GetCore() << 16)
3986 Записывает в p_packet->m_ThreadId значение p_framepro_tls->GetThreadId()
3987 Записывает в p_packet->m_Name значение name
3988 Записывает в p_packet->m_SourceInfo значение (StringId)p_source_info
3989 Записывает в p_packet->m_StartTime значение start_time
3990 Записывает в p_packet->m_EndTime значение end_time
```

<a id="sym-1190165"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 3995 · function

```
void FramePro::AddTimeSpan(StringId name,const char * p_source_info,int64 start_time,int64 end_time,int thread_id,int core)
```

AST с фрагментами · строки 3995–4075

```
3997 Вызывает FRAMEPRO_ASSERT(start_time <= end_time)
3999 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4000 Если (!p_framepro_tls)
4001   Завершает вызов без значения
4003 Вызывает p_framepro_tls->SubmitHiResTimers(start_time, end_time)
4005 Ветка препроцессора — #ifdef FRAMEPRO_SCOPE_MIN_TIME
4006   Если (end_time - start_time < p_framepro_tls->GetScopeMinTime())
4007     Завершает вызов без значения
4011 Если (p_framepro_tls->SendStringsImmediately())
4012   Вызывает p_framepro_tls->SendString(p_source_info, PacketType::SourceInfoPacket)
4014 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
4015   Объявляет — int current_callstack_id = p_framepro_tls->GetAndClearCurrentCallstackId(start_time, end_time);
4017   Если (current_callstack_id != -1 || p_framepro_tls->ShouldSendCallstacks())
4019     Объявляет — CallstackResult callstack_result;
4021     Если (current_callstack_id == -1)
4023       Записывает в callstack_result значение p_framepro_tls->GetCallstack()
4024       Записывает в current_callstack_id значение callstack_result.mp_Callstack->m_ID
4026     Иначе
4028       Вызывает p_framepro_tls->SetCurrentCallstackId(-1)
4031     Объявляет — int send_size = sizeof(NamedTimeSpanPacket) + sizeof(TimeSpanCallstackPacket);
4032     Если (callstack_result.m_IsNew)
4033       Обновляет send_size операцией += с callstack_result.mp_Callstack->m_Size * sizeof(uint64)
4036     Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4038     Объявляет — NamedTimeSpanPacket* p_packet = (NamedTimeSpanPacket*)p_framepro_tls->AllocateSpaceInBuffer(send_size);
4040     Записывает в p_packet->m_PacketType_AndCore значение PacketType::NamedTimeSpanWithCallstack | (core << 16)
4041     Записывает в p_packet->m_ThreadId значение thread_id
4042     Записывает в p_packet->m_Name значение name
4043     Записывает в p_packet->m_SourceInfo значение (StringId)p_source_info
4044     Записывает в p_packet->m_StartTime значение start_time
4045     Записывает в p_packet->m_EndTime значение end_time
4047     Объявляет — TimeSpanCallstackPacket* p_callstack_packet = (TimeSpanCallstackPacket*)(p_packet + 1);
4048     Записывает в p_callstack_packet->m_CallstackId значение current_callstack_id
4049     Записывает в p_callstack_packet->m_CallstackSize значение 0
4051     Если (callstack_result.m_IsNew)
4053       Записывает в p_callstack_packet->m_CallstackSize значение callstack_result.mp_Callstack->m_Size
4054       Вызывает memcpy( (char*)(p_callstack_packet + 1), callstack_result.mp_Callstack->mp_Stack, callstack_result.mp_Callstack->m_Size * sizeof(uint64))
4061   Фрагмент с неоднозначным синтаксисом — else
4064 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4066 Объявляет — NamedTimeSpanPacket* p_packet = p_framepro_tls->AllocateSpaceInBuffer<NamedTimeSpanPacket>();
4068 Записывает в p_packet->m_PacketType_AndCore значение PacketType::NamedTimeSpan | (core << 16)
4069 Записывает в p_packet->m_ThreadId значение thread_id
4070 Записывает в p_packet->m_Name значение name
4071 Записывает в p_packet->m_SourceInfo значение (StringId)p_source_info
4072 Записывает в p_packet->m_StartTime значение start_time
4073 Записывает в p_packet->m_EndTime значение end_time
```

<a id="sym-1190166"></a>

## FramePro::AddTimeSpan

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4079 · function

```
void FramePro::AddTimeSpan(const char * p_name,const char * p_source_info,int64 start_time,int64 end_time)
```

AST с фрагментами · строки 4079–4160

```
4081 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4082 Если (!p_framepro_tls)
4083   Завершает вызов без значения
4085 Вызывает p_framepro_tls->SubmitHiResTimers(start_time, end_time)
4087 Ветка препроцессора — #ifdef FRAMEPRO_SCOPE_MIN_TIME
4088   Если (end_time - start_time < p_framepro_tls->GetScopeMinTime())
4089     Завершает вызов без значения
4093 Если (p_framepro_tls->SendStringsImmediately())
4095   Вызывает p_framepro_tls->SendString(p_name, PacketType::StringLiteralTimerNamePacket)
4096   Вызывает p_framepro_tls->SendString(p_source_info, PacketType::SourceInfoPacket)
4099 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
4100   Объявляет — int current_callstack_id = p_framepro_tls->GetAndClearCurrentCallstackId(start_time, end_time);
4102   Если (current_callstack_id != -1 || p_framepro_tls->ShouldSendCallstacks())
4104     Объявляет — CallstackResult callstack_result;
4106     Если (current_callstack_id == -1)
4108       Записывает в callstack_result значение p_framepro_tls->GetCallstack()
4109       Записывает в current_callstack_id значение callstack_result.mp_Callstack->m_ID
4111     Иначе
4113       Вызывает p_framepro_tls->SetCurrentCallstackId(-1)
4116     Объявляет — int send_size = sizeof(NamedTimeSpanPacket) + sizeof(TimeSpanCallstackPacket);
4117     Если (callstack_result.m_IsNew)
4118       Обновляет send_size операцией += с callstack_result.mp_Callstack->m_Size * sizeof(uint64)
4121     Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4123     Объявляет — NamedTimeSpanPacket* p_packet = (NamedTimeSpanPacket*)p_framepro_tls->AllocateSpaceInBuffer(send_size);
4125     Записывает в p_packet->m_PacketType_AndCore значение PacketType::StringLiteralNamedTimeSpanWithCallstack | (FramePro::Platform::GetCore() << 16)
4126     Записывает в p_packet->m_ThreadId значение p_framepro_tls->GetThreadId()
4127     Записывает в p_packet->m_Name значение (StringId)p_name
4128     Записывает в p_packet->m_SourceInfo значение (StringId)p_source_info
4129     Записывает в p_packet->m_StartTime значение start_time
4130     Записывает в p_packet->m_EndTime значение end_time
4132     Объявляет — TimeSpanCallstackPacket* p_callstack_packet = (TimeSpanCallstackPacket*)(p_packet + 1);
4133     Записывает в p_callstack_packet->m_CallstackId значение current_callstack_id
4134     Записывает в p_callstack_packet->m_CallstackSize значение 0
4136     Если (callstack_result.m_IsNew)
4138       Записывает в p_callstack_packet->m_CallstackSize значение callstack_result.mp_Callstack->m_Size
4139       Вызывает memcpy( (char*)(p_callstack_packet + 1), callstack_result.mp_Callstack->mp_Stack, callstack_result.mp_Callstack->m_Size * sizeof(uint64))
4146   Фрагмент с неоднозначным синтаксисом — else
4149 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4151 Объявляет — NamedTimeSpanPacket* p_packet = p_framepro_tls->AllocateSpaceInBuffer<NamedTimeSpanPacket>();
4153 Записывает в p_packet->m_PacketType_AndCore значение PacketType::StringLiteralNamedTimeSpan | (FramePro::Platform::GetCore() << 16)
4154 Записывает в p_packet->m_ThreadId значение p_framepro_tls->GetThreadId()
4155 Записывает в p_packet->m_Name значение (StringId)p_name
4156 Записывает в p_packet->m_SourceInfo значение (StringId)p_source_info
4157 Записывает в p_packet->m_StartTime значение start_time
4158 Записывает в p_packet->m_EndTime значение end_time
```

<a id="sym-1190167"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4163 · function

```
void FramePro::AddCustomStat(const char * p_name,int value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4163–4166

```
4165 Вызывает AddCustomStat(p_name, (int64)value, p_graph, p_unit, colour)
```

<a id="sym-1190168"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4169 · function

```
void FramePro::AddCustomStat(const char * p_name,int64 value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4169–4192

```
4171 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4172 Если (!p_framepro_tls)
4173   Завершает вызов без значения
4176 Если (p_framepro_tls->SendStringsImmediately())
4177   Вызывает p_framepro_tls->SendString(p_name, PacketType::StringPacket)
4179 Вызывает p_framepro_tls->SetCustomStatInfo(p_name, p_graph, p_unit, colour)
4181 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4183 Объявляет — CustomStatPacketInt64* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketInt64>();
4185 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Int64;
4187 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacket | (value_type << 16)
4188 Записывает в p_packet->m_Count значение 1
4189 Записывает в p_packet->m_Name значение (StringId)p_name
4190 Записывает в p_packet->m_Value значение value
4191 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190169"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4195 · function

```
void FramePro::AddCustomStat(const char * p_name,float value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4195–4198

```
4197 Вызывает AddCustomStat(p_name, (double)value, p_graph, p_unit, colour)
```

<a id="sym-1190170"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4201 · function

```
void FramePro::AddCustomStat(const char * p_name,double value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4201–4224

```
4203 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4204 Если (!p_framepro_tls)
4205   Завершает вызов без значения
4208 Если (p_framepro_tls->SendStringsImmediately())
4209   Вызывает p_framepro_tls->SendString(p_name, PacketType::StringPacket)
4211 Вызывает p_framepro_tls->SetCustomStatInfo(p_name, p_graph, p_unit, colour)
4213 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4215 Объявляет — CustomStatPacketDouble* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketDouble>();
4217 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Double;
4219 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacket | (value_type << 16)
4220 Записывает в p_packet->m_Count значение 1
4221 Записывает в p_packet->m_Name значение (StringId)p_name
4222 Записывает в p_packet->m_Value значение value
4223 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190171"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4227 · function

```
void FramePro::AddCustomStat(const wchar_t * p_name,int value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4227–4230

```
4229 Вызывает AddCustomStat(p_name, (int64)value, p_graph, p_unit, colour)
```

<a id="sym-1190172"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4233 · function

```
void FramePro::AddCustomStat(const wchar_t * p_name,int64 value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4233–4256

```
4235 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4236 Если (!p_framepro_tls)
4237   Завершает вызов без значения
4240 Если (p_framepro_tls->SendStringsImmediately())
4241   Вызывает p_framepro_tls->SendString(p_name, PacketType::WStringPacket)
4243 Вызывает p_framepro_tls->SetCustomStatInfo(p_name, p_graph, p_unit, colour)
4245 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4247 Объявляет — CustomStatPacketInt64* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketInt64>();
4249 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Int64;
4251 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacketW | (value_type << 16)
4252 Записывает в p_packet->m_Count значение 1
4253 Записывает в p_packet->m_Name значение (StringId)p_name
4254 Записывает в p_packet->m_Value значение value
4255 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190173"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4259 · function

```
void FramePro::AddCustomStat(const wchar_t * p_name,float value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4259–4262

```
4261 Вызывает AddCustomStat(p_name, (double)value, p_graph, p_unit, colour)
```

<a id="sym-1190174"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4265 · function

```
void FramePro::AddCustomStat(const wchar_t * p_name,double value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4265–4288

```
4267 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4268 Если (!p_framepro_tls)
4269   Завершает вызов без значения
4272 Если (p_framepro_tls->SendStringsImmediately())
4273   Вызывает p_framepro_tls->SendString(p_name, PacketType::StringPacket)
4275 Вызывает p_framepro_tls->SetCustomStatInfo(p_name, p_graph, p_unit, colour)
4277 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4279 Объявляет — CustomStatPacketDouble* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketDouble>();
4281 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Double;
4283 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacketW | (value_type << 16)
4284 Записывает в p_packet->m_Count значение 1
4285 Записывает в p_packet->m_Name значение (StringId)p_name
4286 Записывает в p_packet->m_Value значение value
4287 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190175"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4291 · function

```
void FramePro::AddCustomStat(StringId name,int value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4291–4294

```
4293 Вызывает AddCustomStat(name, (int64)value, p_graph, p_unit, colour)
```

<a id="sym-1190176"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4297 · function

```
void FramePro::AddCustomStat(StringId name,int64 value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4297–4316

```
4299 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4300 Если (!p_framepro_tls)
4301   Завершает вызов без значения
4303 Вызывает p_framepro_tls->SetCustomStatInfo(name, p_graph, p_unit, colour)
4305 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4307 Объявляет — CustomStatPacketInt64* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketInt64>();
4309 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Int64;
4311 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacket | (value_type << 16)
4312 Записывает в p_packet->m_Count значение 1
4313 Записывает в p_packet->m_Name значение name
4314 Записывает в p_packet->m_Value значение value
4315 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190177"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4319 · function

```
void FramePro::AddCustomStat(StringId name,float value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4319–4322

```
4321 Вызывает AddCustomStat(name, (double)value, p_graph, p_unit, colour)
```

<a id="sym-1190178"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4325 · function

```
void FramePro::AddCustomStat(StringId name,double value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4325–4344

```
4327 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4328 Если (!p_framepro_tls)
4329   Завершает вызов без значения
4331 Вызывает p_framepro_tls->SetCustomStatInfo(name, p_graph, p_unit, colour)
4333 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4335 Объявляет — CustomStatPacketDouble* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketDouble>();
4337 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Double;
4339 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacket | (value_type << 16)
4340 Записывает в p_packet->m_Count значение 1
4341 Записывает в p_packet->m_Name значение name
4342 Записывает в p_packet->m_Value значение value
4343 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190179"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4347 · function

```
void FramePro::AddCustomStat(StringId name,int value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4347–4350

```
4349 Вызывает AddCustomStat(name, (int64)value, p_graph, p_unit, colour)
```

<a id="sym-1190180"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4353 · function

```
void FramePro::AddCustomStat(StringId name,int64 value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4353–4372

```
4355 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4356 Если (!p_framepro_tls)
4357   Завершает вызов без значения
4359 Вызывает p_framepro_tls->SetCustomStatInfo(name, p_graph, p_unit, colour)
4361 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4363 Объявляет — CustomStatPacketInt64* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketInt64>();
4365 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Int64;
4367 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacket | (value_type << 16)
4368 Записывает в p_packet->m_Count значение 1
4369 Записывает в p_packet->m_Name значение name
4370 Записывает в p_packet->m_Value значение value
4371 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190181"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4375 · function

```
void FramePro::AddCustomStat(StringId name,float value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4375–4378

```
4377 Вызывает AddCustomStat(name, (double)value, p_graph, p_unit, colour)
```

<a id="sym-1190182"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4381 · function

```
void FramePro::AddCustomStat(StringId name,double value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4381–4400

```
4383 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4384 Если (!p_framepro_tls)
4385   Завершает вызов без значения
4387 Вызывает p_framepro_tls->SetCustomStatInfo(name, p_graph, p_unit, colour)
4389 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4391 Объявляет — CustomStatPacketDouble* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketDouble>();
4393 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Double;
4395 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacket | (value_type << 16)
4396 Записывает в p_packet->m_Count значение 1
4397 Записывает в p_packet->m_Name значение name
4398 Записывает в p_packet->m_Value значение value
4399 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190183"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4403 · function

```
void FramePro::AddCustomStat(StringId name,int value,StringId graph,StringId unit,uint colour)
```

AST · строки 4403–4406

```
4405 Вызывает AddCustomStat(name, (int64)value, graph, unit, colour)
```

<a id="sym-1190184"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4409 · function

```
void FramePro::AddCustomStat(StringId name,int64 value,StringId graph,StringId unit,uint colour)
```

AST · строки 4409–4428

```
4411 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4412 Если (!p_framepro_tls)
4413   Завершает вызов без значения
4415 Вызывает p_framepro_tls->SetCustomStatInfo(name, graph, unit, colour)
4417 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4419 Объявляет — CustomStatPacketInt64* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketInt64>();
4421 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Int64;
4423 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacket | (value_type << 16)
4424 Записывает в p_packet->m_Count значение 1
4425 Записывает в p_packet->m_Name значение name
4426 Записывает в p_packet->m_Value значение value
4427 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190185"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4431 · function

```
void FramePro::AddCustomStat(StringId name,float value,StringId graph,StringId unit,uint colour)
```

AST · строки 4431–4434

```
4433 Вызывает AddCustomStat(name, (double)value, graph, unit, colour)
```

<a id="sym-1190186"></a>

## FramePro::AddCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4437 · function

```
void FramePro::AddCustomStat(StringId name,double value,StringId graph,StringId unit,uint colour)
```

AST · строки 4437–4456

```
4439 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4440 Если (!p_framepro_tls)
4441   Завершает вызов без значения
4443 Вызывает p_framepro_tls->SetCustomStatInfo(name, graph, unit, colour)
4445 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
4447 Объявляет — CustomStatPacketDouble* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketDouble>();
4449 Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Double;
4451 Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacket | (value_type << 16)
4452 Записывает в p_packet->m_Count значение 1
4453 Записывает в p_packet->m_Name значение name
4454 Записывает в p_packet->m_Value значение value
4455 Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190187"></a>

## FramePro::SetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4459 · function

```
void FramePro::SetThreadName(const char * p_name)
```

AST · строки 4459–4462

```
4461 Вызывает GetFrameProSession().SetThreadName(p_name)
```

<a id="sym-1190188"></a>

## FramePro::SetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4465 · function

```
void FramePro::SetThreadName(int thread_id,const char * p_name)
```

AST · строки 4465–4468

```
4467 Вызывает GetFrameProSession().SetThreadName(thread_id, p_name)
```

<a id="sym-1190189"></a>

## FramePro::SetThreadOrder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4471 · function

```
void FramePro::SetThreadOrder(StringId thread_name)
```

AST · строки 4471–4476

```
4473 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4474 Если (p_framepro_tls)
4475   Вызывает p_framepro_tls->SetThreadOrder(thread_name)
```

<a id="sym-1190190"></a>

## FramePro::RegisterString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4479 · function

```
FramePro::StringId FramePro::RegisterString(const char * p_str)
```

AST · строки 4479–4483

```
4481 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4482 Возвращает p_framepro_tls ? p_framepro_tls->RegisterString(p_str) : 0
```

<a id="sym-1190191"></a>

## FramePro::RegisterString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4486 · function

```
FramePro::StringId FramePro::RegisterString(const wchar_t * p_str)
```

AST · строки 4486–4490

```
4488 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4489 Возвращает p_framepro_tls ? p_framepro_tls->RegisterString(p_str) : 0
```

<a id="sym-1190192"></a>

## FramePro::StartRecording

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4493 · function

```
void FramePro::StartRecording(const char * p_filename,bool context_switches,bool callstacks,int64 max_file_size)
```

AST · строки 4493–4496

```
4495 Вызывает GetFrameProSession().StartRecording(p_filename, context_switches, callstacks, max_file_size)
```

<a id="sym-1190193"></a>

## FramePro::StartRecording

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4499 · function

```
void FramePro::StartRecording(const wchar_t * p_filename,bool context_switches,bool callstacks,int64 max_file_size)
```

AST · строки 4499–4502

```
4501 Вызывает GetFrameProSession().StartRecording(p_filename, context_switches, callstacks, max_file_size)
```

<a id="sym-1190194"></a>

## FramePro::StopRecording

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4505 · function

```
void FramePro::StopRecording()
```

AST · строки 4505–4508

```
4507 Вызывает GetFrameProSession().StopRecording()
```

<a id="sym-1190195"></a>

## FramePro::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4511 · function

```
void FramePro::SetThreadPriority(int priority)
```

AST · строки 4511–4514

```
4513 Вызывает GetFrameProSession().SetThreadPriority(priority)
```

<a id="sym-1190196"></a>

## FramePro::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4517 · function

```
void FramePro::SetThreadAffinity(int affinity)
```

AST · строки 4517–4520

```
4519 Вызывает GetFrameProSession().SetThreadAffinity(affinity)
```

<a id="sym-1190197"></a>

## FramePro::BlockSockets

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4523 · function

```
void FramePro::BlockSockets()
```

AST · строки 4523–4526

```
4525 Вызывает GetFrameProSession().BlockSockets()
```

<a id="sym-1190198"></a>

## FramePro::UnblockSockets

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4529 · function

```
void FramePro::UnblockSockets()
```

AST · строки 4529–4532

```
4531 Вызывает GetFrameProSession().UnblockSockets()
```

<a id="sym-1190199"></a>

## FramePro::SetPort

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4535 · function

```
void FramePro::SetPort(int port)
```

AST · строки 4535–4538

```
4537 Вызывает GetFrameProSession().SetPort(port)
```

<a id="sym-1190200"></a>

## FramePro::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4541 · function

```
void FramePro::SendSessionInfo(const char * p_name,const char * p_value)
```

AST · строки 4541–4544

```
4543 Вызывает GetFrameProSession().SendSessionInfo(p_name, p_value)
```

<a id="sym-1190201"></a>

## FramePro::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4547 · function

```
void FramePro::SendSessionInfo(const wchar_t * p_name,const wchar_t * p_value)
```

AST · строки 4547–4550

```
4549 Вызывает GetFrameProSession().SendSessionInfo(p_name, p_value)
```

<a id="sym-1190202"></a>

## FramePro::AddCustomStatTimer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4553 · function

```
void FramePro::AddCustomStatTimer(CustomStatTimer * p_timer)
```

AST · строки 4553–4556

```
4555 Вызывает GetFrameProSession().AddCustomStatTimer(p_timer)
```

<a id="sym-1190203"></a>

## FramePro::CleanupThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4559 · function

```
void FramePro::CleanupThread()
```

AST · строки 4559–4571

```
4561 Объявляет — FrameProTLS* p_framepro_tls = TryGetFrameProTLS();
4563 Если (p_framepro_tls)
4565   Вызывает p_framepro_tls->FlushCurrentSendBuffer()
4567   Вызывает p_framepro_tls->Shutdown()
4569   Вызывает ClearFrameProTLS()
```

<a id="sym-1190204"></a>

## FramePro::PushConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4574 · function

```
void FramePro::PushConditionalParentScope(const char * p_name,int64 pre_duration,int64 post_duration)
```

AST · строки 4574–4579

```
4576 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4577 Если (p_framepro_tls)
4578   Вызывает p_framepro_tls->PushConditionalParentScope(p_name, pre_duration, post_duration)
```

<a id="sym-1190205"></a>

## FramePro::PopConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4582 · function

```
void FramePro::PopConditionalParentScope(bool add_children)
```

AST · строки 4582–4587

```
4584 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4585 Если (p_framepro_tls)
4586   Вызывает p_framepro_tls->PopConditionalParentScope(add_children)
```

<a id="sym-1190206"></a>

## FramePro::CallConditionalParentScopeCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4590 · function

```
bool FramePro::CallConditionalParentScopeCallback(ConditionalParentScopeCallback p_callback,const char * p_name,int64 start_time,int64 end_time)
```

AST · строки 4590–4593

```
4592 Возвращает GetFrameProSession().CallConditionalParentScopeCallback(p_callback, p_name, start_time, end_time)
```

<a id="sym-1190207"></a>

## FramePro::StartHiResTimer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4596 · function

```
void FramePro::StartHiResTimer(const char * p_name)
```

AST · строки 4596–4601

```
4598 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4599 Если (p_framepro_tls)
4600   Вызывает p_framepro_tls->StartHiResTimer(p_name)
```

<a id="sym-1190208"></a>

## FramePro::StopHiResTimer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4604 · function

```
void FramePro::StopHiResTimer()
```

AST · строки 4604–4609

```
4606 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4607 Если (p_framepro_tls)
4608   Вызывает p_framepro_tls->StopHiResTimer()
```

<a id="sym-1190209"></a>

## FramePro::Log

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4612 · function

```
void FramePro::Log(const char * p_message)
```

AST · строки 4612–4620

```
4614 Если (g_Connected)
4616   Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4617   Если (p_framepro_tls)
4618     Вызывает p_framepro_tls->SendLogPacket(p_message)
```

<a id="sym-1190210"></a>

## FramePro::AddEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4623 · function

```
void FramePro::AddEvent(const char * p_name,uint colour)
```

AST · строки 4623–4631

```
4625 Если (g_Connected)
4627   Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4628   Если (p_framepro_tls)
4629     Вызывает p_framepro_tls->SendEventPacket(p_name, colour)
```

<a id="sym-1190211"></a>

## FramePro::AddWaitEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4634 · function

```
void FramePro::AddWaitEvent(int64 event_id,int64 start_time,int start_core,int64 end_time,int end_core)
```

AST · строки 4634–4651

```
4641 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4642 Если (!p_framepro_tls)
4643   Завершает вызов без значения
4645 Ветка препроцессора — #ifdef FRAMEPRO_SCOPE_MIN_TIME
4646   Если (end_time - start_time < p_framepro_tls->GetWaitEventMinTime())
4647     Завершает вызов без значения
4649 Вызывает SendWaitEventPacket(event_id, start_time, start_core, PacketType::StartWaitEventPacket)
4650 Вызывает SendWaitEventPacket(event_id, end_time, end_core, PacketType::StopWaitEventPacket)
```

<a id="sym-1190212"></a>

## FramePro::TriggerWaitEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4654 · function

```
void FramePro::TriggerWaitEvent(int64 event_id)
```

AST · строки 4654–4663

```
4656 Если (!g_Connected)
4657   Завершает вызов без значения
4659 Объявляет — int64 time;
4660 Вызывает FRAMEPRO_GET_CLOCK_COUNT(time)
4662 Вызывает SendWaitEventPacket(event_id, time, Platform::GetCore(), PacketType::TriggerWaitEventPacket)
```

<a id="sym-1190213"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4666 · function

```
void FramePro::SetScopeCustomStat(const char * p_name,int64 value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4666–4678

```
4668 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4669 Если (!p_framepro_tls)
4670   Завершает вызов без значения
4672 Если (p_framepro_tls->SendStringsImmediately())
4673   Вызывает p_framepro_tls->SendString(p_name, PacketType::StringPacket)
4675 Вызывает p_framepro_tls->SetCustomTimeSpanStat((StringId)p_name, value)
4677 Вызывает AddCustomStat(p_name, value, p_graph, p_unit, colour)
```

<a id="sym-1190214"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4681 · function

```
void FramePro::SetScopeCustomStat(const wchar_t * p_name,int64 value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4681–4693

```
4683 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4684 Если (!p_framepro_tls)
4685   Завершает вызов без значения
4687 Если (p_framepro_tls->SendStringsImmediately())
4688   Вызывает p_framepro_tls->SendString(p_name, PacketType::WStringPacket)
4690 Вызывает p_framepro_tls->SetCustomTimeSpanStatW((StringId)p_name, value)
4692 Вызывает AddCustomStat(p_name, value, p_graph, p_unit, colour)
```

<a id="sym-1190215"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4696 · function

```
void FramePro::SetScopeCustomStat(StringId name,int64 value,StringId graph,StringId unit,uint colour)
```

AST · строки 4696–4706

```
4698 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4699 Если (!p_framepro_tls)
4700   Завершает вызов без значения
4703 Вызывает p_framepro_tls->SetCustomTimeSpanStat(name, value)
4705 Вызывает AddCustomStat(name, value, graph, unit, colour)
```

<a id="sym-1190216"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4709 · function

```
void FramePro::SetScopeCustomStat(const char * p_name,int value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4709–4712

```
4711 Вызывает SetScopeCustomStat(p_name, (int64)value, p_graph, p_unit, colour)
```

<a id="sym-1190217"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4715 · function

```
void FramePro::SetScopeCustomStat(const wchar_t * p_name,int value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4715–4718

```
4717 Вызывает SetScopeCustomStat(p_name, (int64)value, p_graph, p_unit, colour)
```

<a id="sym-1190218"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4721 · function

```
void FramePro::SetScopeCustomStat(StringId name,int value,StringId graph,StringId unit,uint colour)
```

AST · строки 4721–4724

```
4723 Вызывает SetScopeCustomStat(name, (int64)value, graph, unit, colour)
```

<a id="sym-1190219"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4727 · function

```
void FramePro::SetScopeCustomStat(const char * p_name,float value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4727–4730

```
4729 Вызывает SetScopeCustomStat(p_name, (double)value, p_graph, p_unit, colour)
```

<a id="sym-1190220"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4733 · function

```
void FramePro::SetScopeCustomStat(const wchar_t * p_name,float value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4733–4736

```
4735 Вызывает SetScopeCustomStat(p_name, (double)value, p_graph, p_unit, colour)
```

<a id="sym-1190221"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4739 · function

```
void FramePro::SetScopeCustomStat(StringId name,float value,StringId graph,StringId unit,uint colour)
```

AST · строки 4739–4742

```
4741 Вызывает SetScopeCustomStat(name, (double)value, graph, unit, colour)
```

<a id="sym-1190222"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4745 · function

```
void FramePro::SetScopeCustomStat(const char * p_name,double value,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 4745–4757

```
4747 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4748 Если (!p_framepro_tls)
4749   Завершает вызов без значения
4751 Если (p_framepro_tls->SendStringsImmediately())
4752   Вызывает p_framepro_tls->SendString(p_name, PacketType::StringPacket)
4754 Вызывает p_framepro_tls->SetCustomTimeSpanStat((StringId)p_name, value)
4756 Вызывает AddCustomStat(p_name, value, p_graph, p_unit, colour)
```

<a id="sym-1190223"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4760 · function

```
void FramePro::SetScopeCustomStat(const wchar_t * p_name,double value,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 4760–4772

```
4762 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4763 Если (!p_framepro_tls)
4764   Завершает вызов без значения
4766 Если (p_framepro_tls->SendStringsImmediately())
4767   Вызывает p_framepro_tls->SendString(p_name, PacketType::StringPacket)
4769 Вызывает p_framepro_tls->SetCustomTimeSpanStat((StringId)p_name, value)
4771 Вызывает AddCustomStat(p_name, value, p_graph, p_unit, colour)
```

<a id="sym-1190224"></a>

## FramePro::SetScopeCustomStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4775 · function

```
void FramePro::SetScopeCustomStat(StringId name,double value,StringId graph,StringId unit,uint colour)
```

AST · строки 4775–4784

```
4777 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4778 Если (!p_framepro_tls)
4779   Завершает вызов без значения
4781 Вызывает p_framepro_tls->SetCustomTimeSpanStat(name, value)
4783 Вызывает AddCustomStat(name, value, graph, unit, colour)
```

<a id="sym-1190225"></a>

## FramePro::SetConditionalScopeMinTimeInMicroseconds

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4787 · function

```
void FramePro::SetConditionalScopeMinTimeInMicroseconds(int64 value)
```

AST · строки 4787–4790

```
4789 Вызывает GetFrameProSession().SetConditionalScopeMinTimeInMicroseconds(value)
```

<a id="sym-1190226"></a>

## FramePro::SetScopeColour

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4793 · function

```
void FramePro::SetScopeColour(StringId name,uint colour)
```

AST · строки 4793–4796

```
4795 Вызывает GetFrameProSession().SetScopeColour(name, colour)
```

<a id="sym-1190227"></a>

## FramePro::SetCustomStatGraph

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4799 · function

```
void FramePro::SetCustomStatGraph(StringId name,StringId graph)
```

AST · строки 4799–4802

```
4801 Вызывает GetFrameProSession().SetCustomStatGraph(name, graph)
```

<a id="sym-1190228"></a>

## FramePro::SetCustomStatUnit

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4805 · function

```
void FramePro::SetCustomStatUnit(StringId name,StringId unit)
```

AST · строки 4805–4808

```
4807 Вызывает GetFrameProSession().SetCustomStatUnit(name, unit)
```

<a id="sym-1190229"></a>

## FramePro::SetCustomStatColour

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4811 · function

```
void FramePro::SetCustomStatColour(StringId name,uint colour)
```

AST · строки 4811–4814

```
4813 Вызывает GetFrameProSession().SetCustomStatColour(name, colour)
```

<a id="sym-1190230"></a>

## FramePro::SendScopeCallstack

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4817 · function

```
void FramePro::SendScopeCallstack()
```

AST · строки 4817–4820

```
4819 Вызывает GetFrameProSession().SendScopeCallstack()
```

<a id="sym-1190231"></a>

## FramePro::GetCore

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4823 · function

```
int FramePro::GetCore()
```

Возвращает результат Platform::GetCore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4823–4826

```
4825 Возвращает Platform::GetCore()
```

<a id="sym-1190232"></a>

## FramePro::StartScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4830 · function

```
void FramePro::StartScope()
```

AST · строки 4830–4835

```
4832 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4833 Если (p_framepro_tls)
4834   Вызывает p_framepro_tls->IncScopeDepth()
```

<a id="sym-1190233"></a>

## FramePro::StopScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4840 · function

```
void FramePro::StopScope()
```

AST · строки 4840–4845

```
4842 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
4843 Если (p_framepro_tls)
4844   Вызывает p_framepro_tls->DecScopeDepth()
```

<a id="sym-1190234"></a>

## FramePro::StacksMatch

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4864 · function

```
bool FramePro::StacksMatch(FramePro::Callstack * p_callstack,uint64 * p_stack,int stack_size,unsigned int hash)
```

AST · строки 4864–4877

```
4866 Если (p_callstack->m_Size != stack_size)
4867   Возвращает false
4869 Если (p_callstack->m_Hash != hash)
4870   Возвращает false
4872 Цикл — for(int i=0; i<stack_size; ++i)
4873   Если (p_callstack->mp_Stack[i] != p_stack[i])
4874     Возвращает false
4876 Возвращает true
```

<a id="sym-1190235"></a>

## FramePro::CallstackSet::CallstackSet

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4880 · function

```
FramePro::CallstackSet::CallstackSet(Allocator * p_allocator)
```

AST · строки 4880–4890

```
4881 Инициализирует — : mp_Data((Callstack**)p_allocator->Alloc(g_CallstackSetInitialCapacity*sizeof(Callstack*))), m_CapacityMask(g_CallstackSetInitialCapacity-1), m_Count(0), m_Capacity(g_CallstackSetInitialCapacity), mp_Allocator(p_allocator), m_BlockAllocator(p_allocator)
4888 Если (mp_Data)
4889   Вызывает memset(mp_Data, 0, g_CallstackSetInitialCapacity*sizeof(Callstack*))
```

<a id="sym-1190236"></a>

## FramePro::CallstackSet::~CallstackSet

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4893 · function

```
FramePro::CallstackSet::~CallstackSet()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4893–4896

```
4895 Вызывает Clear()
```

<a id="sym-1190237"></a>

## FramePro::CallstackSet::Grow

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4899 · function

```
void FramePro::CallstackSet::Grow()
```

AST · строки 4899–4926

```
4901 Объявляет — int old_capacity = m_Capacity;
4902 Объявляет — Callstack** p_old_data = mp_Data;
4905 Обновляет m_Capacity операцией *= с 2
4906 Записывает в m_CapacityMask значение m_Capacity - 1
4907 Объявляет — int size = m_Capacity * sizeof(Callstack*);
4909 Записывает в mp_Data значение (Callstack**)mp_Allocator->Alloc(size)
4910 Если (!mp_Data)
4911   Завершает вызов без значения
4913 Вызывает memset(mp_Data, 0, size)
4916 Записывает в m_Count значение 0
4917 Цикл — for(int i=0; i<old_capacity; ++i)
4919   Объявляет — Callstack* p_callstack = p_old_data[i];
4920   Если (p_callstack)
4921     Вызывает Add(p_callstack)
4925 Вызывает mp_Allocator->Free(p_old_data)
```

<a id="sym-1190238"></a>

## FramePro::CallstackSet::Get

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4929 · function

```
FramePro::Callstack * FramePro::CallstackSet::Get(uint64 * p_stack,int stack_size,unsigned int hash)
```

AST · строки 4929–4940

```
4931 Если (!mp_Data)
4932   Возвращает NULL
4934 Объявляет — int index = hash & m_CapacityMask;
4936 Цикл с условием — while(mp_Data[index] && !StacksMatch(mp_Data[index], p_stack, stack_size, hash))
4937   Записывает в index значение (index + 1) & m_CapacityMask
4939 Возвращает mp_Data[index]
```

<a id="sym-1190239"></a>

## FramePro::CallstackSet::Add

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4943 · function

```
FramePro::Callstack * FramePro::CallstackSet::Add(uint64 * p_stack,int stack_size,unsigned int hash)
```

AST · строки 4943–4960

```
4946 Если (m_Count > m_Capacity/4)
4947   Вызывает Grow()
4950 Объявляет — Callstack* p_callstack = (Callstack*)m_BlockAllocator.Alloc(sizeof(Callstack));
4951 Записывает в p_callstack->m_ID значение m_NextUniqueId++
4952 Записывает в p_callstack->m_Size значение stack_size
4953 Записывает в p_callstack->mp_Stack значение (uint64*)m_BlockAllocator.Alloc(stack_size*sizeof(uint64))
4954 Записывает в p_callstack->m_Hash значение hash
4955 Вызывает memcpy(p_callstack->mp_Stack, p_stack, stack_size*sizeof(uint64))
4957 Вызывает Add(p_callstack)
4959 Возвращает p_callstack
```

<a id="sym-1190240"></a>

## FramePro::CallstackSet::Add

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4963 · function

```
void FramePro::CallstackSet::Add(Callstack * p_callstack)
```

AST · строки 4963–4976

```
4965 Если (!mp_Data)
4966   Завершает вызов без значения
4969 Объявляет — int index = p_callstack->m_Hash & m_CapacityMask;
4970 Цикл с условием — while(mp_Data[index])
4971   Записывает в index значение (index + 1) & m_CapacityMask
4973 Записывает в mp_Data[index] значение p_callstack
4975 Операция — ++m_Count
```

<a id="sym-1190241"></a>

## FramePro::CallstackSet::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 4979 · function

```
void FramePro::CallstackSet::Clear()
```

AST · строки 4979–5001

```
4981 Вызывает m_BlockAllocator.Clear()
4983 Вызывает mp_Allocator->Free(mp_Data)
4985 Объявляет — size_t size = g_CallstackSetInitialCapacity*sizeof(Callstack*);
4987 Записывает в mp_Data значение (Callstack**)mp_Allocator->Alloc((int)size)
4989 Если (mp_Data)
4991   Вызывает memset(mp_Data, 0, size)
4992   Записывает в m_CapacityMask значение g_CallstackSetInitialCapacity - 1
4993   Записывает в m_Capacity значение g_CallstackSetInitialCapacity
4995 Иначе
4997   Записывает в m_Capacity значение 0
5000 Записывает в m_Count значение 0
```

<a id="sym-1190242"></a>

## FramePro::SPrintf

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5017 · function

```
void FramePro::SPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,...)
```

AST · строки 5017–5025

```
5019 Объявляет — va_list args;
5020 Вызывает va_start(args, p_format)
5022 Вызывает Platform::VSPrintf(p_buffer, buffer_size, p_format, args)
5024 Вызывает va_end(args)
```

<a id="sym-1190243"></a>

## FramePro::DebugWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5028 · function

```
void FramePro::DebugWrite(const char * p_str,...)
```

AST · строки 5028–5039

```
5030 Объявляет — va_list args;
5031 Вызывает va_start(args, p_str)
5033 Объявляет — static char temp_string[1024];
5034 Вызывает Platform::VSPrintf(temp_string, sizeof(temp_string), p_str, args)
5036 Вызывает Platform::DebugWrite(temp_string)
5038 Вызывает va_end(args)
```

<a id="sym-1190244"></a>

## FramePro::DefaultAllocator::Alloc

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5061 · function

```
void * FramePro::DefaultAllocator::Alloc(size_t size)
```

AST · строки 5061–5061

```
5061 Возвращает new char[size]
```

<a id="sym-1190245"></a>

## FramePro::DefaultAllocator::Free

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5062 · function

```
void FramePro::DefaultAllocator::Free(void * p)
```

AST с фрагментами · строки 5062–5062

```
5062 Операция — delete[] (char*)p
```

<a id="sym-1190246"></a>

## FramePro::GetDateString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5066 · function

```
void FramePro::GetDateString(char * p_date,size_t len)
```

AST · строки 5066–5075

```
5068 Объявляет — time_t rawtime;
5069 Вызывает time(&rawtime)
5071 Объявляет — tm timeinfo;
5072 Вызывает Platform::GetLocalTime(&timeinfo, &rawtime)
5074 Вызывает strftime(p_date, len, "%d-%m-%Y %I:%M:%S", &timeinfo)
```

<a id="sym-1190247"></a>

## FramePro::FrameProSession::FrameProSession

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5078 · function

```
FramePro::FrameProSession::FrameProSession()
```

AST · строки 5078–5117

```
5079 Инициализирует — : mp_CreatedAllocator(NULL), m_Initialised(false), m_InitialiseConnectionNextFrame(false), m_StartContextSwitchRecording(false), #if FRAMEPRO_ENABLE_CALLSTACKS m_StartRecordingCallstacks(false), #endif m_ClockFrequency(0), m_MainThreadId(-1), m_SendThreadStarted(false, true), m_SendReady(false, true), m_SendComplete(false, false), m_ReceiveThreadTerminatedEvent(false, false), m_Interactive(true), m_NonInteractiveRecordingFileSize(0), m_LastSessionInfoSendTime(0), m_RecordingFileSize(0), m_MaxRecordingFileSize(0), m_ThreadPrioritySet(false), m_ThreadPriority(0), m_ThreadAffinitySet(false), m_ThreadAffinity(0), m_SendThreadExit(false), m_SendThreadFinished(false, true), m_SocketsBlocked(FRAMEPRO_SOCKETS_BLOCKED_BY_DEFAULT), m_MainThreadSendBufferIndex(0), m_CustomStatTimers(NULL), mp_ContextSwitchRecorder(NULL) #if FRAMEPRO_ENABLE_CALLSTACKS ,m_SendModules(false)
5111 Записывает в mp_Inst значение this
5113 Вызывает FRAMEPRO_ASSERT(sizeof(m_Port) >= strlen(FRAMEPRO_PORT) + 1)
5114 Вызывает memcpy(m_Port, FRAMEPRO_PORT, strlen(FRAMEPRO_PORT) + 1)
5116 Вызывает CalculateTimerFrequency()
```

<a id="sym-1190248"></a>

## FramePro::FrameProSession::~FrameProSession

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5120 · function

```
FramePro::FrameProSession::~FrameProSession()
```

AST · строки 5120–5170

```
5122 Вызывает Disconnect(true)
5125 Вызывает m_ListenSocket.Disconnect()
5126 Вызывает m_ConnectThread.WaitForThreadToTerminate(10 * 1000)
5128 Вызывает m_NamedThreads.Clear()
5130 Вызывает Platform::DestroyContextSwitchRecorder(mp_ContextSwitchRecorder, GetAllocator())
5133 Вызывает m_ProcessIds.Clear()
5134 Вызывает m_ProcessIds.SetAllocator(NULL)
5137 Объявляет — CriticalSectionScope tls_lock(m_MainThreadSendBufferLock);
5138 Перебор — for (Buffer& buffer : m_MainThreadSendBuffer)
5140   Вызывает buffer.ClearAndFree()
5141   Вызывает buffer.SetAllocator(NULL)
5145 Вызывает m_StringRequestPackets.Clear()
5146 Вызывает m_StringRequestPackets.SetAllocator(NULL)
5148 Вызывает m_ModulePackets.Clear()
5149 Вызывает m_ModulePackets.SetAllocator(NULL)
5151 Вызывает m_ScopeColours.Clear()
5152 Вызывает m_ScopeColours.SetAllocator(NULL)
5154 Вызывает m_CustomStatGraphs.Clear()
5155 Вызывает m_CustomStatGraphs.SetAllocator(NULL)
5157 Вызывает m_CustomStatUnits.Clear()
5158 Вызывает m_CustomStatUnits.SetAllocator(NULL)
5160 Вызывает m_CustomStatColours.Clear()
5161 Вызывает m_CustomStatColours.SetAllocator(NULL)
5163 Вызывает m_NamedThreads.Clear()
5164 Вызывает m_NamedThreads.SetAllocator(NULL)
5166 Вызывает m_Connectionchangedcallbacks.Clear()
5167 Вызывает m_Connectionchangedcallbacks.SetAllocator(NULL)
5169 Операция — delete mp_CreatedAllocator
```

<a id="sym-1190249"></a>

## FramePro::FrameProSession::SetPort

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5173 · function

```
void FramePro::FrameProSession::SetPort(int port)
```

AST · строки 5173–5176

```
5175 Вызывает Platform::ToString(port, m_Port, sizeof(m_Port))
```

<a id="sym-1190250"></a>

## FramePro::FrameProSession::SetAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5179 · function

```
void FramePro::FrameProSession::SetAllocator(Allocator * p_allocator)
```

AST · строки 5179–5185

```
5181 Если (m_Allocator.HasAllocator())
5182   Вызывает FramePro::DebugBreak()
5184 Вызывает SetAllocatorInternal(p_allocator)
```

<a id="sym-1190251"></a>

## FramePro::FrameProSession::SetAllocatorInternal

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5188 · function

```
void FramePro::FrameProSession::SetAllocatorInternal(Allocator * p_allocator)
```

AST · строки 5188–5197

```
5190 Вызывает FRAMEPRO_ASSERT(!m_Allocator.HasAllocator())
5191 Вызывает FRAMEPRO_ASSERT(p_allocator)
5193 Вызывает m_Allocator.SetAllocator(p_allocator)
5195 Вызывает m_NonInteractiveRecordingFile.SetAllocator(p_allocator)
5196 Вызывает m_RecordingFile.SetAllocator(p_allocator)
```

<a id="sym-1190252"></a>

## FramePro::FrameProSession::CreateDefaultAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5200 · function

```
void FramePro::FrameProSession::CreateDefaultAllocator()
```

AST · строки 5200–5209

```
5202 Объявляет — CriticalSectionScope lock(m_CriticalSection);
5204 Если (!m_Allocator.HasAllocator())
5206   Записывает в mp_CreatedAllocator значение new DefaultAllocator()
5207   Вызывает SetAllocatorInternal(mp_CreatedAllocator)
```

<a id="sym-1190253"></a>

## FramePro::FrameProSession::CalculateTimerFrequency

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5212 · function

```
void FramePro::FrameProSession::CalculateTimerFrequency()
```

AST · строки 5212–5215

```
5214 Записывает в m_ClockFrequency значение Platform::GetTimerFrequency()
```

<a id="sym-1190254"></a>

## FramePro::FrameProSession::StaticSendThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5218 · function

```
int FramePro::FrameProSession::StaticSendThreadMain(void * p_arg)
```

AST · строки 5218–5229

```
5220 Объявляет — FrameProSession* p_this = (FrameProSession*)p_arg;
5221 Объявляет — int ret = p_this->SendThreadMain();
5223 Ветка препроцессора — #if !FRAMEPRO_PLATFORM_UE4
5224   Вызывает DestroyFrameProTLS(GetFrameProTLS())
5225   Вызывает ClearFrameProTLS()
5228 Возвращает ret
```

<a id="sym-1190255"></a>

## FramePro::FrameProSession::SendThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5232 · function

```
int FramePro::FrameProSession::SendThreadMain()
```

AST · строки 5232–5267

```
5234 Вызывает SetThreadName("FramePro Send Thread")
5236 Вызывает m_SendThreadStarted.Set()
5238 Вызывает m_SendReady.Wait()
5240 Цикл с условием — while(!m_SendThreadExit)
5242   Объявляет — int64 start_time;
5243   Вызывает FRAMEPRO_GET_CLOCK_COUNT(start_time)
5246   Вызывает FRAMEPRO_NAMED_SCOPE("FramePro Send")
5247   Вызывает SendFrameBuffer()
5250   Объявляет — int64 end_time;
5251   Вызывает FRAMEPRO_GET_CLOCK_COUNT(end_time)
5253   Вызывает m_SendComplete.Set()
5255   Объявляет — int sleep_time = FRAMEPRO_MAX_SEND_DELAY - (int)((end_time - start_time) * 1000 / m_ClockFrequency);
5256   Если (sleep_time > 0)
5257     Вызывает m_SendReady.Wait(sleep_time)
5260 Вызывает SendFrameBuffer()
5262 Вызывает m_SendComplete.Set()
5264 Вызывает m_SendThreadFinished.Set()
5266 Возвращает 0
```

<a id="sym-1190256"></a>

## FramePro::FrameProSession::StaticConnectThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5271 · function

```
int FramePro::FrameProSession::StaticConnectThreadMain(void * p_arg)
```

AST · строки 5271–5286

```
5273 Объявляет — FrameProSession* p_this = (FrameProSession*)p_arg;
5274 Объявляет — int ret = p_this->ConnectThreadMain();
5276 Ветка препроцессора — #if !FRAMEPRO_PLATFORM_UE4
5277   Объявляет — FrameProTLS* p_framepro_tls = TryGetFrameProTLS();
5278   Если (p_framepro_tls)
5280     Вызывает DestroyFrameProTLS(p_framepro_tls)
5281     Вызывает ClearFrameProTLS()
5285 Возвращает ret
```

<a id="sym-1190257"></a>

## FramePro::FrameProSession::ConnectThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5291 · function

```
int FramePro::FrameProSession::ConnectThreadMain()
```

AST · строки 5291–5311

```
5293 Если (m_SocketsBlocked)
5294   Возвращает 0
5297 Объявляет — CriticalSectionScope lock(m_CriticalSection);
5298 Если (m_RecordingFile.IsOpened())
5300   Вызывает m_ListenSocket.Disconnect()
5301   Возвращает 0
5305 Объявляет — bool accepted = m_ListenSocket.Accept(m_ClientSocket);
5307 Если (accepted)
5308   Записывает в m_InitialiseConnectionNextFrame значение true
5310 Возвращает 0
```

<a id="sym-1190258"></a>

## FramePro::FrameProSession::StaticReceiveThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5316 · function

```
int FramePro::FrameProSession::StaticReceiveThreadMain(void * p_arg)
```

AST · строки 5316–5331

```
5318 Объявляет — FrameProSession* p_this = (FrameProSession*)p_arg;
5319 Объявляет — int ret = p_this->ReceiveThreadMain();
5321 Ветка препроцессора — #if !FRAMEPRO_PLATFORM_UE4
5322   Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
5323   Если (p_framepro_tls)
5325     Вызывает DestroyFrameProTLS(p_framepro_tls)
5326     Вызывает ClearFrameProTLS()
5330 Возвращает ret
```

<a id="sym-1190259"></a>

## FramePro::FrameProSession::SendOnMainThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5335 · function

```
void FramePro::FrameProSession::SendOnMainThread(void * p_src,int size)
```

AST · строки 5335–5342

```
5337 Объявляет — CriticalSectionScope tls_lock(m_MainThreadSendBufferLock);
5339 Объявляет — void* p_dst = m_MainThreadSendBuffer[m_MainThreadSendBufferIndex].Allocate(size);
5340 Если (p_dst)
5341   Вызывает memcpy(p_dst, p_src, size)
```

<a id="sym-1190260"></a>

## FramePro::FrameProSession::ReceiveThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5346 · function

```
int FramePro::FrameProSession::ReceiveThreadMain()
```

AST · строки 5346–5447

```
5348 Цикл с условием — while(g_Connected)
5350   Объявляет — int packet_type;
5352   Если (m_ClientSocket.Receive(&packet_type, sizeof(packet_type)) != sizeof(packet_type))
5354     Вызывает m_ReceiveThreadTerminatedEvent.Set()
5355     Возвращает OnReceiveThreadExit()
5358   Объявляет — int padding = 0;
5359   Если (m_ClientSocket.Receive(&padding, sizeof(padding)) != sizeof(padding))
5361     Вызывает m_ReceiveThreadTerminatedEvent.Set()
5362     Возвращает OnReceiveThreadExit()
5365   Выбор ветви — switch(packet_type)
5367     Ветка PacketType::RequestStringLiteralPacket
5369       Объявляет — RequestStringLiteralPacket packet;
5370       Если (m_ClientSocket.Receive(&packet, sizeof(packet)) != sizeof(packet))
5372         Вызывает m_ReceiveThreadTerminatedEvent.Set()
5373         Возвращает OnReceiveThreadExit()
5377       Объявляет — CriticalSectionScope tls_lock(m_StringRequestPacketsLock);
5378       Вызывает m_StringRequestPackets.Add(packet)
5380       Выходит из ближайшего цикла или switch — break;
5382     Ветка PacketType::SetConditionalScopeMinTimePacket
5384       Объявляет — SetConditionalScopeMinTimePacket packet;
5385       Если (m_ClientSocket.Receive(&packet, sizeof(packet)) != sizeof(packet))
5387         Вызывает m_ReceiveThreadTerminatedEvent.Set()
5388         Возвращает OnReceiveThreadExit()
5391       Записывает в g_ConditionalScopeMinTime значение packet.m_MinTime
5392       Выходит из ближайшего цикла или switch — break;
5394     Ветка PacketType::ConnectResponsePacket
5396       Объявляет — ConnectResponsePacket packet;
5397       Если (m_ClientSocket.Receive(&packet, sizeof(packet)) != sizeof(packet))
5399         Вызывает m_ReceiveThreadTerminatedEvent.Set()
5400         Возвращает OnReceiveThreadExit()
5404       Объявляет — CriticalSectionScope lock(m_SendFrameBufferCriticalSection);
5406       Если (!packet.m_Interactive)
5408         Объявляет — bool opened = m_NonInteractiveRecordingFile.OpenForWrite(g_NonInteractiveRecordingFilePath);
5409         Вызывает FRAMEPRO_ASSERT(opened)
5410         Вызывает FRAMEPRO_UNREFERENCED(opened)
5413       Записывает в m_Interactive значение packet.m_Interactive ? 1 : 0
5416       Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
5417       Цикл — for(FrameProTLS* p_iter=m_FrameProTLSList.GetHead(); p_iter!=NULL; p_iter=p_iter->GetNext())
5418         Вызывает p_iter->SetInteractive(m_Interactive)
5422       Если (packet.m_RecordContextSwitches)
5423         Вызывает StartRecordingContextSitches()
5425       Выходит из ближайшего цикла или switch — break;
5427     Ветка PacketType::RequestRecordedDataPacket
5429       Вызывает SendRecordedDataAndDisconnect()
5430       Выходит из ближайшего цикла или switch — break;
5432     Ветка PacketType::SetCallstackRecordingEnabledPacket
5434       Объявляет — SetCallstackRecordingEnabledPacket packet;
5435       Если (m_ClientSocket.Receive(&packet, sizeof(packet)) == sizeof(packet))
5437         Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
5438           Вызывает SetCallstacksEnabled(packet.m_Enabled != 0)
5441       Выходит из ближайшего цикла или switch — break;
5445 Вызывает m_ReceiveThreadTerminatedEvent.Set()
5446 Возвращает 0
```

<a id="sym-1190261"></a>

## FramePro::FrameProSession::SetCallstacksEnabled

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5452 · function

```
void FramePro::FrameProSession::SetCallstacksEnabled(bool enabled)
```

AST · строки 5452–5462

```
5454 Если (enabled)
5455   Вызывает SendModules()
5458 Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
5459 Цикл — for (FrameProTLS* p_tls = m_FrameProTLSList.GetHead(); p_tls != NULL; p_tls = p_tls->GetNext())
5460   Вызывает p_tls->SetSendCallstacks(enabled)
```

<a id="sym-1190262"></a>

## FramePro::FrameProSession::SendModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5467 · function

```
void FramePro::FrameProSession::SendModules()
```

AST · строки 5467–5485

```
5470 Если (!m_SendModules)
5472   Вызывает Platform::EnumerateModules(m_ModulePackets, GetAllocator())
5475   Цикл — for (int i = 0; i < m_ModulePackets.GetCount(); ++i)
5477     Объявляет — ModulePacket* p_module_packet = m_ModulePackets[i];
5478     Вызывает SendImmediate(p_module_packet, sizeof(ModulePacket), GetFrameProTLS())
5479     Вызывает m_Allocator.Free(p_module_packet)
5481   Вызывает m_ModulePackets.Clear()
5483   Записывает в m_SendModules значение true
```

<a id="sym-1190263"></a>

## FramePro::FrameProSession::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5489 · function

```
void FramePro::FrameProSession::StartRecordingContextSitches()
```

AST · строки 5489–5515

```
5491 Объявляет — DynamicString error(GetAllocator());
5493 Если (!mp_ContextSwitchRecorder)
5494   Записывает в mp_ContextSwitchRecorder значение Platform::CreateContextSwitchRecorder(GetAllocator())
5496 Если (!mp_ContextSwitchRecorder)
5497   Завершает вызов без значения
5499 Объявляет — bool started = Platform::StartRecordingContextSitches(mp_ContextSwitchRecorder, ContextSwitchCallback_Static, this, error, GetAllocator());
5501 Если (!started)
5503   Вызывает Platform::DestroyContextSwitchRecorder(mp_ContextSwitchRecorder, GetAllocator())
5504   Записывает в mp_ContextSwitchRecorder значение NULL
5508 Объявляет — ContextSwitchRecordingStartedPacket response_packet;
5509 Записывает в response_packet.m_PacketType значение PacketType::ContextSwitchRecordingStartedPacket
5510 Записывает в response_packet.m_StartedSucessfully значение started
5512 Вызывает error.CopyTo(response_packet.m_Error, sizeof(response_packet.m_Error))
5514 Вызывает SendOnMainThread(response_packet)
```

<a id="sym-1190264"></a>

## FramePro::FrameProSession::OnReceiveThreadExit

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5519 · function

```
int FramePro::FrameProSession::OnReceiveThreadExit()
```

AST · строки 5519–5523

```
5521 Вызывает Disconnect()
5522 Возвращает 0
```

<a id="sym-1190265"></a>

## FramePro::FrameProSession::CreateSendThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5527 · function

```
void FramePro::FrameProSession::CreateSendThread()
```

AST · строки 5527–5543

```
5529 Вызывает m_CriticalSection.Leave()
5531 Если (!m_SendThread.CreateThread(StaticSendThreadMain, this, GetAllocator()))
5532   Завершает вызов без значения
5534 Если (m_ThreadPrioritySet)
5535   Вызывает m_SendThread.SetPriority(m_ThreadPriority)
5537 Если (m_ThreadAffinitySet)
5538   Вызывает m_SendThread.SetAffinity(m_ThreadAffinity)
5540 Вызывает m_SendThreadStarted.Wait()
5542 Вызывает m_CriticalSection.Enter()
```

<a id="sym-1190266"></a>

## FramePro::FrameProSession::CreateReceiveThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5547 · function

```
void FramePro::FrameProSession::CreateReceiveThread()
```

AST · строки 5547–5559

```
5549 Вызывает m_ReceiveThreadTerminatedEvent.Reset()
5551 Если (!m_ReceiveThread.CreateThread(StaticReceiveThreadMain, this, GetAllocator()))
5552   Завершает вызов без значения
5554 Если (m_ThreadPrioritySet)
5555   Вызывает m_ReceiveThread.SetPriority(m_ThreadPriority)
5557 Если (m_ThreadAffinitySet)
5558   Вызывает m_ReceiveThread.SetAffinity(m_ThreadAffinity)
```

<a id="sym-1190267"></a>

## FramePro::FrameProSession::ContextSwitchCallback_Static

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5563 · function

```
void FramePro::FrameProSession::ContextSwitchCallback_Static(const ContextSwitch & context_switch,void * p_param)
```

AST · строки 5563–5567

```
5565 Объявляет — FrameProSession* p_this = (FrameProSession*)p_param;
5566 Вызывает p_this->ContextSwitchCallback(context_switch)
```

<a id="sym-1190268"></a>

## FramePro::FrameProSession::ContextSwitchCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5570 · function

```
void FramePro::FrameProSession::ContextSwitchCallback(const ContextSwitch & context_switch)
```

AST · строки 5570–5605

```
5572 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
5575 Если (!m_ProcessIds.Contains(context_switch.m_ProcessId))
5577   Вызывает m_ProcessIds.SetAllocator(GetAllocator())
5579   Если (!m_ProcessIds.Add(context_switch.m_ProcessId))
5580     Завершает вызов без значения
5582   Объявляет — const int max_process_name_length = 260;
5583   Объявляет — char process_name[max_process_name_length];
5584   Если (Platform::GetProcessName(context_switch.m_ProcessId, process_name, max_process_name_length))
5586     Объявляет — StringId name_id = RegisterString(process_name);
5587     Вызывает p_framepro_tls->SendSessionInfoPacket(ProcessNamePacket(context_switch.m_ProcessId, name_id))
5591 Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
5594 Объявляет — ContextSwitchPacket* p_packet = p_framepro_tls->AllocateSpaceInBuffer<ContextSwitchPacket>();
5596 Записывает в p_packet->m_PacketType значение PacketType::ContextSwitchPacket
5597 Записывает в p_packet->m_ProcessId значение context_switch.m_ProcessId
5598 Записывает в p_packet->m_CPUId значение context_switch.m_CPUId
5599 Записывает в p_packet->m_Timestamp значение context_switch.m_Timestamp
5600 Записывает в p_packet->m_OldThreadId значение context_switch.m_OldThreadId
5601 Записывает в p_packet->m_NewThreadId значение context_switch.m_NewThreadId
5602 Записывает в p_packet->m_OldThreadState значение context_switch.m_OldThreadState
5603 Записывает в p_packet->m_OldThreadWaitReason значение context_switch.m_OldThreadWaitReason
5604 Записывает в p_packet->m_Padding значение 0
```

<a id="sym-1190269"></a>

## FramePro::FrameProSession::InitialiseConnection

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5608 · function

```
bool FramePro::FrameProSession::InitialiseConnection(FrameProTLS * p_framepro_tls)
```

AST · строки 5608–5716

```
5611 Вызывает m_SendComplete.Reset()
5612 Вызывает m_SendReady.Reset()
5613 Вызывает CreateSendThread()
5616 Объявляет — bool recording_to_file = m_RecordingFile.IsOpened();
5618 Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
5619 Цикл — for (FrameProTLS* p_tls = m_FrameProTLSList.GetHead(); p_tls != NULL; p_tls = p_tls->GetNext())
5621   Если (!p_tls->OnConnected(recording_to_file))
5622     Возвращает false
5626 Вызывает p_framepro_tls->SendConnectPacket(m_ClockFrequency, Platform::GetCurrentProcessId(), Platform::GetPlatformEnum())
5628 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
5629   Записывает в m_SendModules значение false
5632 Вызывает m_SendReady.Set()
5633 Вызывает m_CriticalSection.Leave()
5634 Вызывает m_SendComplete.Wait()
5635 Вызывает m_CriticalSection.Enter()
5636 Вызывает m_SendComplete.Reset()
5639 Вызывает m_TLSListCriticalSection.Enter()
5642 Цикл — for(FrameProTLS* p_tls = m_FrameProTLSList.GetHead(); p_tls!=NULL; p_tls=p_tls->GetNext())
5644   Если (!p_tls->OnConnected(recording_to_file))
5645     Возвращает false
5647   Вызывает p_tls->LockSessionInfoBuffer()
5651 Цикл — for(FrameProTLS* p_tls = m_FrameProTLSList.GetHead(); p_tls!=NULL; p_tls=p_tls->GetNext())
5652   Вызывает p_tls->SendSessionInfoBuffer()
5655 Объявляет — int64 frame_start_time;
5656 Вызывает FRAMEPRO_GET_CLOCK_COUNT(frame_start_time)
5657 Объявляет — FrameStartPacket frame_start_packet(frame_start_time, 0);
5658 Вызывает SendOnMainThread(frame_start_packet)
5660 Если (g_ConditionalScopeMinTime == UINT_MAX)
5661   Записывает в g_ConditionalScopeMinTime значение (unsigned int)((((int64)FRAMEPRO_DEFAULT_COND_SCOPE_MIN_TIME) * m_ClockFrequency) / 1000000LL)
5664 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
5665 Записывает в g_Connected значение true
5667 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
5669   Если (!m_RecordingFile.IsOpened())
5670     Вызывает CreateReceiveThread()
5674 Цикл — for(FrameProTLS* p_tls = m_FrameProTLSList.GetHead(); p_tls!=NULL; p_tls=p_tls->GetNext())
5675   Вызывает p_tls->UnlockSessionInfoBuffer()
5677 Вызывает m_TLSListCriticalSection.Leave()
5680 Если (m_StartContextSwitchRecording)
5682   Вызывает StartRecordingContextSitches()
5683   Записывает в m_StartContextSwitchRecording значение false
5686 Вызывает ClearCustomStatTimers()
5688 Цикл — for (CustomStatTimer* p_custom_stat_timer = m_CustomStatTimers; p_custom_stat_timer; p_custom_stat_timer = p_custom_stat_timer->GetNext())
5689   Вызывает SetCustomStatUnit(FramePro::RegisterString(p_custom_stat_timer->GetName()), FramePro::RegisterString("cycles"))
5691 Вызывает SendScopeColours()
5692 Вызывает SendCustomStatGraphs()
5693 Вызывает SendCustomStatUnits()
5694 Вызывает SendCustomStatColours()
5696 Вызывает OnConnectionChanged(true, m_RecordingFile.GetFilename())
5699 Вызывает m_CriticalSection.Leave()
5700 Объявляет — StringId date_name = RegisterString("Date");
5701 Объявляет — char date_str[64];
5702 Вызывает GetDateString(date_str, sizeof(date_str))
5703 Объявляет — StringId date_value = RegisterString(date_str);
5704 Вызывает p_framepro_tls->SendPacket(SessionInfoPacket(date_name, date_value))
5705 Вызывает m_CriticalSection.Enter()
5707 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
5708   Объявляет — bool enable_callstacks = m_StartRecordingCallstacks;
5709   Записывает в m_StartRecordingCallstacks значение false
5710   Вызывает m_CriticalSection.Leave()
5711   Вызывает SetCallstacksEnabled(enable_callstacks)
5712   Вызывает m_CriticalSection.Enter()
5715 Возвращает true
```

<a id="sym-1190270"></a>

## FramePro::FrameProSession::Initialise

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5719 · function

```
void FramePro::FrameProSession::Initialise(FrameProTLS * p_framepro_tls)
```

AST · строки 5719–5749

```
5721 Если (m_Initialised)
5722   Завершает вызов без значения
5724 Если (!HasSetThreadName(p_framepro_tls->GetThreadId()))
5725   Вызывает p_framepro_tls->SetThreadName(p_framepro_tls->GetThreadId(), "Main Thread")
5728 Объявляет — CriticalSectionScope tls_lock(m_MainThreadSendBufferLock);
5729 Перебор — for(Buffer& buffer : m_MainThreadSendBuffer)
5730   Вызывает buffer.SetAllocator(GetAllocator())
5734 Объявляет — CriticalSectionScope tls_lock(m_StringRequestPacketsLock);
5735 Вызывает m_StringRequestPackets.SetAllocator(GetAllocator())
5738 Вызывает m_ModulePackets.SetAllocator(GetAllocator())
5739 Вызывает m_ScopeColours.SetAllocator(GetAllocator())
5740 Вызывает m_CustomStatGraphs.SetAllocator(GetAllocator())
5741 Вызывает m_CustomStatUnits.SetAllocator(GetAllocator())
5742 Вызывает m_CustomStatColours.SetAllocator(GetAllocator())
5744 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
5745   Вызывает OpenListenSocket()
5746   Вызывает StartConnectThread()
5748 Записывает в m_Initialised значение true
```

<a id="sym-1190271"></a>

## FramePro::FrameProSession::OpenListenSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5753 · function

```
void FramePro::FrameProSession::OpenListenSocket()
```

AST · строки 5753–5770

```
5755 Если (m_SocketsBlocked)
5756   Завершает вызов без значения
5758 Объявляет — bool bind_result = m_ListenSocket.Bind(m_Port);
5760 Если (!bind_result)
5762   Вызывает DebugWrite("FramePro ERROR: Failed to bind port. This usually means that another process is already running with FramePro enabled.\n")
5763   Завершает вызов без значения
5766 Если (!m_ListenSocket.StartListening())
5768   Вызывает DebugWrite("FramePro ERROR: Failed to start listening on socket\n")
```

<a id="sym-1190272"></a>

## FramePro::FrameProSession::StartConnectThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5775 · function

```
void FramePro::FrameProSession::StartConnectThread()
```

AST · строки 5775–5778

```
5777 Вызывает m_ConnectThread.CreateThread(StaticConnectThreadMain, this, GetAllocator())
```

<a id="sym-1190273"></a>

## FramePro::FrameProSession::Send

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5782 · function

```
bool FramePro::FrameProSession::Send(const void * p_data,int size)
```

AST · строки 5782–5818

```
5784 Если (m_RecordingFile.IsOpened())
5786   Объявляет — CriticalSectionScope lock(m_CriticalSection);
5787   Вызывает m_RecordingFile.Write(p_data, size)
5788   Обновляет m_RecordingFileSize операцией += с size
5790 Иначе
5792   Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
5793     Если (m_Interactive)
5795       Ветка препроцессора — #if FRAMEPRO_DEBUG_TCP
5796         Объявляет — static File file;
5797         Если (!file.IsOpened())
5799           Объявляет — bool opened = file.OpenForWrite("framepro_network_data.framepro_recording");
5800           Вызывает FRAMEPRO_ASSERT(opened)
5801           Вызывает FRAMEPRO_UNREFERENCED(opened)
5803         Вызывает file.Write(p_data, size)
5806       Если (!m_ClientSocket.Send(p_data, size))
5807         Возвращает false
5809     Иначе
5811       Вызывает m_NonInteractiveRecordingFile.Write(p_data, size)
5812       Обновляет m_NonInteractiveRecordingFileSize операцией += с size
5817 Возвращает true
```

<a id="sym-1190274"></a>

## FramePro::FrameProSession::SendFrameBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5821 · function

```
void FramePro::FrameProSession::SendFrameBuffer()
```

AST · строки 5821–5884

```
5823 Объявляет — CriticalSectionScope lock(m_SendFrameBufferCriticalSection);
5825 Объявляет — List<SendBuffer> send_buffer_list;
5828 Объявляет — Buffer* p_main_thread_send_buffer = nullptr;
5830 Объявляет — CriticalSectionScope tls_lock(m_MainThreadSendBufferLock);
5831 Записывает в p_main_thread_send_buffer значение m_MainThreadSendBuffer + m_MainThreadSendBufferIndex
5832 Записывает в m_MainThreadSendBufferIndex значение 1 - m_MainThreadSendBufferIndex
5833 Вызывает m_MainThreadSendBuffer[m_MainThreadSendBufferIndex].Clear()
5836 Вызывает Send(p_main_thread_send_buffer->GetBuffer(), p_main_thread_send_buffer->GetSize())
5837 Вызывает p_main_thread_send_buffer->Clear()
5841 Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
5842 Цикл — for(FrameProTLS* p_framepro_tls = m_FrameProTLSList.GetHead(); p_framepro_tls!=NULL; p_framepro_tls=p_framepro_tls->GetNext())
5843   Вызывает p_framepro_tls->CollectSendBuffers(send_buffer_list)
5847 Цикл — for(SendBuffer* p_send_buffer = send_buffer_list.GetHead(); p_send_buffer; p_send_buffer = p_send_buffer->GetNext())
5849   Если (!Send(p_send_buffer->GetBuffer(), p_send_buffer->GetSize()))
5850     Выходит из ближайшего цикла или switch — break;
5854 Объявляет — SendBuffer* p_iter = send_buffer_list.GetHead();
5855 Цикл с условием — while(p_iter)
5857   Объявляет — SendBuffer* p_next = p_iter->GetNext();
5859   Вызывает p_iter->SetNext(NULL)
5860   Вызывает p_iter->ClearSize()
5862   Вызывает p_iter->GetOwner()->AddEmptySendBuffer(p_iter)
5864   Записывает в p_iter значение p_next
5868 Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
5869 Объявляет — FrameProTLS* p_framepro_tls = m_FrameProTLSList.GetHead();
5870 Цикл с условием — while(p_framepro_tls)
5872   Объявляет — FrameProTLS* p_next = p_framepro_tls->GetNext();
5874   Если (p_framepro_tls->ShuttingDown())
5876     Вызывает m_TLSListCriticalSection.Leave()
5877     Вызывает DestroyFrameProTLS(p_framepro_tls)
5878     Вызывает m_TLSListCriticalSection.Enter()
5881   Записывает в p_framepro_tls значение p_next
```

<a id="sym-1190275"></a>

## FramePro::FrameProSession::SendRecordedDataAndDisconnect

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5887 · function

```
void FramePro::FrameProSession::SendRecordedDataAndDisconnect()
```

AST · строки 5887–5930

```
5889 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
5890   Объявляет — CriticalSectionScope lock(m_SendFrameBufferCriticalSection);
5891   Объявляет — CriticalSectionScope lock2(m_CriticalSection);
5893   Вызывает FRAMEPRO_ASSERT(!m_Interactive)
5895   Записывает в g_Connected значение false
5897   Вызывает m_NonInteractiveRecordingFile.Close()
5899   Объявляет — char folder[FRAMEPRO_MAX_PATH];
5900   Вызывает Platform::GetRecordingFolder(folder, sizeof(folder))
5901   Объявляет — char path[FRAMEPRO_MAX_PATH];
5902   Вызывает SPrintf(path, sizeof(path), "%s%s", folder, g_NonInteractiveRecordingFilePath)
5904   Объявляет — File read_file;
5906   Объявляет — bool opened = read_file.OpenForRead(path);
5907   Вызывает FRAMEPRO_ASSERT(opened)
5908   Вызывает FRAMEPRO_UNREFERENCED(opened)
5910   Объявляет — size_t bytes_to_read = read_file.GetSize();
5912   Объявляет — const int block_size = 64*1024;
5914   Объявляет — char* p_read_buffer = (char*)m_Allocator.Alloc(block_size);
5915   Если (!p_read_buffer)
5916     Завершает вызов без значения
5918   Цикл с условием — while(bytes_to_read)
5920     Объявляет — size_t size_to_read = block_size < bytes_to_read ? block_size : bytes_to_read;
5921     Вызывает read_file.Read(p_read_buffer, size_to_read)
5922     Вызывает m_ClientSocket.Send(p_read_buffer, size_to_read)
5923     Обновляет bytes_to_read операцией -= с size_to_read
5925   Вызывает read_file.Close()
5926   Вызывает m_Allocator.Free(p_read_buffer)
5928   Вызывает Disconnect_NoLock()
```

<a id="sym-1190276"></a>

## FramePro::FrameProSession::Disconnect

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5933 · function

```
void FramePro::FrameProSession::Disconnect(bool wait_for_threads_to_exit)
```

AST · строки 5933–5938

```
5935 Объявляет — CriticalSectionScope lock(m_CriticalSection);
5936 Если (g_Connected)
5937   Вызывает Disconnect_NoLock(wait_for_threads_to_exit)
```

<a id="sym-1190277"></a>

## FramePro::FrameProSession::Disconnect_NoLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 5941 · function

```
void FramePro::FrameProSession::Disconnect_NoLock(bool wait_for_threads_to_exit)
```

AST · строки 5941–5997

```
5943 Если (mp_ContextSwitchRecorder)
5944   Вызывает Platform::StopRecordingContextSitches(mp_ContextSwitchRecorder)
5946 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
5947   Вызывает m_ClientSocket.Disconnect()
5949 Записывает в g_Connected значение false
5951 Если (wait_for_threads_to_exit)
5954   Если (m_SendThread.IsAlive())
5956     Записывает в m_SendThreadExit значение true
5957     Вызывает m_SendReady.Set()
5958     Вызывает m_CriticalSection.Leave()
5959     Вызывает m_SendThreadFinished.Wait()
5960     Вызывает m_CriticalSection.Enter()
5961     Записывает в m_SendThreadExit значение false
5965   Если (m_ReceiveThread.IsAlive())
5967     Вызывает m_CriticalSection.Leave()
5968     Вызывает m_ReceiveThreadTerminatedEvent.Wait(10 * 1000)
5969     Вызывает m_CriticalSection.Enter()
5974 Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
5975 Цикл — for(FrameProTLS* p_framepro_tls = m_FrameProTLSList.GetHead(); p_framepro_tls!=NULL; p_framepro_tls=p_framepro_tls->GetNext())
5976   Вызывает p_framepro_tls->OnDisconnected()
5979 Записывает в g_ConditionalScopeMinTime значение UINT_MAX
5981 Записывает в m_InitialiseConnectionNextFrame значение false
5983 Объявляет — DynamicWString recording_filename;
5984 Вызывает recording_filename.SetAllocator(&m_Allocator)
5986 Если (m_RecordingFile.IsOpened())
5988   Записывает в recording_filename значение m_RecordingFile.GetFilename().c_str()
5989   Вызывает m_RecordingFile.Close()
5992 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
5994   Вызывает StartConnectThread()
5996 Вызывает OnConnectionChanged(false, recording_filename)
```

<a id="sym-1190278"></a>

## FramePro::FrameProSession::SendHeartbeatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6000 · function

```
void FramePro::FrameProSession::SendHeartbeatInfo(FrameProTLS * p_framepro_tls)
```

AST · строки 6000–6034

```
6002 Объявляет — int64 now;
6003 Вызывает FRAMEPRO_GET_CLOCK_COUNT(now)
6005 Если (now - m_LastSessionInfoSendTime > m_ClockFrequency && g_Connected)
6007   Записывает в m_LastSessionInfoSendTime значение now
6010   Объявляет — int thread_id = p_framepro_tls->GetThreadId();
6011   Если (m_MainThreadId != thread_id)
6013     Вызывает p_framepro_tls->SetMainThread(thread_id)
6014     Записывает в m_MainThreadId значение thread_id
6018   Объявляет — SessionStatsPacket session_stats_packet;
6021   Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
6022   Цикл — for(FrameProTLS* p_framepro_tls_iter = m_FrameProTLSList.GetHead(); p_framepro_tls_iter!=NULL; p_framepro_tls_iter=p_framepro_tls_iter->GetNext())
6024     Обновляет session_stats_packet.m_SendBufferSize операцией += с p_framepro_tls_iter->GetSendBufferMemorySize()
6025     Обновляет session_stats_packet.m_StringMemorySize операцией += с p_framepro_tls_iter->GetStringMemorySize()
6026     Обновляет session_stats_packet.m_MiscMemorySize операцией += с sizeof(FrameProTLS)
6030   Записывает в session_stats_packet.m_RecordingFileSize значение m_NonInteractiveRecordingFileSize
6032   Вызывает SendImmediate(&session_stats_packet, sizeof(session_stats_packet), p_framepro_tls)
```

<a id="sym-1190279"></a>

## FramePro::FrameProSession::SendImmediate

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6038 · function

```
void FramePro::FrameProSession::SendImmediate(void * p_data,int size,FrameProTLS * p_framepro_tls)
```

AST · строки 6038–6053

```
6040 Если (m_RecordingFile.IsOpened())
6042   Вызывает p_framepro_tls->Send(p_data, size)
6044 Иначе
6046   Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
6047     Если (m_Interactive)
6048       Вызывает p_framepro_tls->Send(p_data, size)
6049     Иначе
6050       Вызывает m_ClientSocket.Send(p_data, size)
```

<a id="sym-1190280"></a>

## FramePro::FrameProSession::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6056 · function

```
void FramePro::FrameProSession::SendSessionInfo(const char * p_name,const char * p_value)
```

AST · строки 6056–6062

```
6058 Объявляет — StringId name = RegisterString(p_name);
6059 Объявляет — StringId value = RegisterString(p_value);
6061 Вызывает SendSessionInfo(name, value)
```

<a id="sym-1190281"></a>

## FramePro::FrameProSession::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6065 · function

```
void FramePro::FrameProSession::SendSessionInfo(const wchar_t * p_name,const wchar_t * p_value)
```

AST · строки 6065–6071

```
6067 Объявляет — StringId name = RegisterString(p_name);
6068 Объявляет — StringId value = RegisterString(p_value);
6070 Вызывает SendSessionInfo(name, value)
```

<a id="sym-1190282"></a>

## FramePro::FrameProSession::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6074 · function

```
void FramePro::FrameProSession::SendSessionInfo(StringId name,StringId value)
```

AST · строки 6074–6084

```
6077 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6079 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6081 Вызывает Initialise(p_framepro_tls)
6083 Вызывает p_framepro_tls->SendSessionInfoPacket(SessionInfoPacket(name, value))
```

<a id="sym-1190283"></a>

## FramePro::FrameProSession::BlockSockets

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6087 · function

```
void FramePro::FrameProSession::BlockSockets()
```

AST · строки 6087–6098

```
6089 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6091 Если (!m_SocketsBlocked)
6093   Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
6094     Вызывает m_ListenSocket.Disconnect()
6096   Записывает в m_SocketsBlocked значение true
```

<a id="sym-1190284"></a>

## FramePro::FrameProSession::UnblockSockets

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6101 · function

```
void FramePro::FrameProSession::UnblockSockets()
```

AST · строки 6101–6117

```
6103 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6105 Если (m_SocketsBlocked)
6107   Записывает в m_SocketsBlocked значение false
6109   Если (m_Initialised)
6111     Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
6112       Вызывает OpenListenSocket()
6113       Вызывает StartConnectThread()
```

<a id="sym-1190285"></a>

## FramePro::FrameProSession::Shutdown

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6120 · function

```
void FramePro::FrameProSession::Shutdown()
```

AST · строки 6120–6134

```
6122 Вызывает m_TLSListCriticalSection.Enter()
6124 Цикл с условием — while (!m_FrameProTLSList.IsEmpty())
6126   Объявляет — FrameProTLS* p_framepro_tls = m_FrameProTLSList.GetHead();
6128   Вызывает m_TLSListCriticalSection.Leave()
6129   Вызывает DestroyFrameProTLS(p_framepro_tls)
6130   Вызывает m_TLSListCriticalSection.Enter()
6133 Вызывает m_TLSListCriticalSection.Leave()
```

<a id="sym-1190286"></a>

## FramePro::FrameProSession::GetClockFrequency

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6137 · function

```
int64 FramePro::FrameProSession::GetClockFrequency()
```

AST · строки 6137–6140

```
6139 Возвращает m_ClockFrequency
```

<a id="sym-1190287"></a>

## FramePro::FrameProSession::FrameStart

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6143 · function

```
void FramePro::FrameProSession::FrameStart()
```

AST · строки 6143–6250

```
6145 Вызывает FRAMEPRO_NAMED_SCOPE("FramePro Start Frame")
6148 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6150 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6152 Вызывает Initialise(p_framepro_tls)
6155 Если (m_InitialiseConnectionNextFrame)
6157   Если (!InitialiseConnection(p_framepro_tls))
6159     Вызывает Disconnect_NoLock(false)
6160     Завершает вызов без значения
6163   Записывает в m_InitialiseConnectionNextFrame значение false
6168 Объявляет — CriticalSectionScope tls_lock(m_StringRequestPacketsLock);
6169 Объявляет — int count = m_StringRequestPackets.GetCount();
6170 Если (count)
6172   Цикл — for(int i=0; i<count; ++i)
6174     Объявляет — const RequestStringLiteralPacket& packet = m_StringRequestPackets[i];
6175     Вызывает p_framepro_tls->SendStringLiteral((StringLiteralType::Enum)packet.m_StringLiteralType, packet.m_StringId)
6177   Вызывает m_StringRequestPackets.Clear()
6181 Если (g_Connected)
6183   Вызывает Platform::FlushContextSwitches(mp_ContextSwitchRecorder)
6185   Объявляет — int64 wait_start_time;
6186   Вызывает FRAMEPRO_GET_CLOCK_COUNT(wait_start_time)
6188   Вызывает FlushCustomStatTimers(p_framepro_tls)
6191   Вызывает FRAMEPRO_NAMED_SCOPE("FramePro Wait For Send")
6193   Если (GetMemoryUsage() > FRAMEPRO_MAX_MEMORY)
6196     Вызывает m_CriticalSection.Leave()
6198     Вызывает m_SendReady.Set()
6200     Вызывает m_SendComplete.Wait()
6202     Вызывает m_CriticalSection.Enter()
6206   Объявляет — int64 wait_end_time;
6207   Вызывает FRAMEPRO_GET_CLOCK_COUNT(wait_end_time)
6208   Объявляет — int64 wait_for_send_complete_time = wait_end_time - wait_start_time;
6210   Вызывает m_SendComplete.Reset()
6213   Объявляет — bool error = false;
6215   Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
6216   Цикл — for (FrameProTLS* p_iter = m_FrameProTLSList.GetHead(); p_iter != NULL; p_iter = p_iter->GetNext())
6218     Если (!p_iter->OnFrameStart())
6220       Записывает в error значение true
6221       Выходит из ближайшего цикла или switch — break;
6226   Если (error)
6228     Вызывает Disconnect_NoLock(false)
6229     Завершает вызов без значения
6233   Вызывает SendHeartbeatInfo(p_framepro_tls)
6235   Объявляет — int64 frame_start_time;
6236   Вызывает FRAMEPRO_GET_CLOCK_COUNT(frame_start_time)
6237   Объявляет — FrameStartPacket frame_start_packet(frame_start_time, wait_for_send_complete_time);
6238   Вызывает SendOnMainThread(frame_start_packet)
6242 Ветка препроцессора — #if LIMIT_RECORDING_FILE_SIZE
6243   Если (m_MaxRecordingFileSize && m_RecordingFile.IsOpened() && m_RecordingFileSize > m_MaxRecordingFileSize)
6247     Вызывает StopRecording_NoLock()
```

<a id="sym-1190288"></a>

## FramePro::FrameProSession::GetMemoryUsage

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6253 · function

```
size_t FramePro::FrameProSession::GetMemoryUsage() const
```

AST · строки 6253–6266

```
6255 Объявляет — size_t memory = 0;
6257 Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
6258 Цикл — for(const FrameProTLS* p_framepro_tls_iter = m_FrameProTLSList.GetHead(); p_framepro_tls_iter!=NULL; p_framepro_tls_iter=p_framepro_tls_iter->GetNext())
6260   Обновляет memory операцией += с p_framepro_tls_iter->GetSendBufferMemorySize()
6261   Обновляет memory операцией += с p_framepro_tls_iter->GetStringMemorySize()
6262   Обновляет memory операцией += с sizeof(FrameProTLS)
6265 Возвращает memory
```

<a id="sym-1190289"></a>

## FramePro::FrameProSession::AddFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6269 · function

```
bool FramePro::FrameProSession::AddFrameProTLS(FrameProTLS * p_framepro_tls)
```

AST · строки 6269–6285

```
6271 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6274 Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
6275 Вызывает m_FrameProTLSList.AddTail(p_framepro_tls)
6278 Если (g_Connected)
6280   Если (!p_framepro_tls->OnConnected(m_RecordingFile.IsOpened()))
6281     Возвращает false
6284 Возвращает true
```

<a id="sym-1190290"></a>

## FramePro::FrameProSession::RemoveFrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6288 · function

```
void FramePro::FrameProSession::RemoveFrameProTLS(FrameProTLS * p_framepro_tls)
```

AST · строки 6288–6296

```
6290 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6293 Объявляет — CriticalSectionScope tls_lock(m_TLSListCriticalSection);
6294 Вызывает m_FrameProTLSList.Remove(p_framepro_tls)
```

<a id="sym-1190291"></a>

## FramePro::FrameProSession::SetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6299 · function

```
void FramePro::FrameProSession::SetThreadName(const char * p_name)
```

AST · строки 6299–6313

```
6301 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6303 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6305 Вызывает m_NamedThreads.SetAllocator(GetAllocator())
6307 Объявляет — int thread_id = p_framepro_tls->GetThreadId();
6309 Если (!m_NamedThreads.Contains(thread_id))
6310   Вызывает m_NamedThreads.Add(thread_id)
6312 Вызывает p_framepro_tls->SetThreadName(thread_id, p_name)
```

<a id="sym-1190292"></a>

## FramePro::FrameProSession::SetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6316 · function

```
void FramePro::FrameProSession::SetThreadName(int thread_id,const char * p_name)
```

AST · строки 6316–6328

```
6318 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6320 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6322 Вызывает m_NamedThreads.SetAllocator(GetAllocator())
6324 Если (!m_NamedThreads.Contains(thread_id))
6325   Вызывает m_NamedThreads.Add(thread_id)
6327 Вызывает p_framepro_tls->SetThreadName(thread_id, p_name)
```

<a id="sym-1190293"></a>

## FramePro::FrameProSession::HasSetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6331 · function

```
bool FramePro::FrameProSession::HasSetThreadName(int thread_id) const
```

Возвращает результат m_NamedThreads.Contains с аргументами thread_id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6331–6334

```
6333 Возвращает m_NamedThreads.Contains(thread_id)
```

<a id="sym-1190294"></a>

## FramePro::FrameProSession::GetConnectionChangedCallbackIndex

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6337 · function

```
int FramePro::FrameProSession::GetConnectionChangedCallbackIndex(ConnectionChangedCallback p_callback)
```

AST · строки 6337–6346

```
6339 Цикл — for(int i=0; i<m_Connectionchangedcallbacks.GetCount(); ++i)
6341   Если (m_Connectionchangedcallbacks[i].mp_Callback == p_callback)
6342     Возвращает i
6345 Возвращает -1
```

<a id="sym-1190295"></a>

## FramePro::FrameProSession::RegisterConnectionChangedCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6349 · function

```
void FramePro::FrameProSession::RegisterConnectionChangedCallback(ConnectionChangedCallback p_callback,void * p_context)
```

AST · строки 6349–6367

```
6351 Объявляет — CriticalSectionScope lock(m_ConnectionChangedCriticalSection);
6354 Если (g_Connected)
6355   Вызывает p_callback(true, m_RecordingFile.GetFilename().c_str(), p_context)
6357 Если (GetConnectionChangedCallbackIndex(p_callback) == -1)
6359   Объявляет — ConnectionChangedcallbackInfo data;
6360   Записывает в data.mp_Callback значение p_callback
6361   Записывает в data.mp_Context значение p_context
6363   Вызывает m_Connectionchangedcallbacks.SetAllocator(GetAllocator())
6365   Вызывает m_Connectionchangedcallbacks.Add(data)
```

<a id="sym-1190296"></a>

## FramePro::FrameProSession::UnregisterConnectionChangedCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6370 · function

```
void FramePro::FrameProSession::UnregisterConnectionChangedCallback(ConnectionChangedCallback p_callback)
```

AST · строки 6370–6377

```
6372 Объявляет — CriticalSectionScope lock(m_ConnectionChangedCriticalSection);
6374 Объявляет — int index = GetConnectionChangedCallbackIndex(p_callback);
6375 Если (index != -1)
6376   Вызывает m_Connectionchangedcallbacks.RemoveAt(index)
```

<a id="sym-1190297"></a>

## FramePro::FrameProSession::OnConnectionChanged

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6380 · function

```
void FramePro::FrameProSession::OnConnectionChanged(bool connected,const DynamicWString & filename) const
```

AST · строки 6380–6389

```
6382 Объявляет — CriticalSectionScope lock(m_ConnectionChangedCriticalSection);
6384 Цикл — for(int i=0; i<m_Connectionchangedcallbacks.GetCount(); ++i)
6386   Объявляет — const ConnectionChangedcallbackInfo& data = m_Connectionchangedcallbacks[i];
6387   Вызывает data.mp_Callback(connected, filename.c_str(), data.mp_Context)
```

<a id="sym-1190298"></a>

## FramePro::FrameProSession::StartRecording

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6392 · function

```
void FramePro::FrameProSession::StartRecording(const char * p_filename,bool context_switches,bool callstacks,int64 max_file_size)
```

AST · строки 6392–6431

```
6394 Вызывает Disconnect(true)
6396 Вызывает CreateDefaultAllocator()
6398 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6400 Если (m_RecordingFile.IsOpened())
6401   Вызывает StopRecording()
6403 Объявляет — bool opened_recording_file = m_RecordingFile.OpenForWrite(p_filename);
6405 Если (opened_recording_file)
6407   Объявляет — const char* p_id = "framepro_recording";
6408   Вызывает m_RecordingFile.Write(p_id, strlen(p_id))
6410   Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
6411     Вызывает m_ListenSocket.Disconnect()
6414   Записывает в m_StartContextSwitchRecording значение context_switches
6416   Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
6417     Записывает в m_StartRecordingCallstacks значение callstacks
6418     Ветка препроцессора — #else
6419       Вызывает FRAMEPRO_ASSERT(!callstacks)
6422   Записывает в m_InitialiseConnectionNextFrame значение true
6424   Записывает в m_RecordingFileSize значение 0
6425   Записывает в m_MaxRecordingFileSize значение max_file_size
6427 Иначе
6429   Вызывает Platform::DebugWrite("FramePro ERROR: Failed to open recording file!")
```

<a id="sym-1190299"></a>

## FramePro::FrameProSession::StartRecording

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6434 · function

```
void FramePro::FrameProSession::StartRecording(const wchar_t * p_filename,bool context_switches,bool callstacks,int64 max_file_size)
```

AST · строки 6434–6467

```
6436 Вызывает Disconnect(true)
6438 Вызывает CreateDefaultAllocator()
6440 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6442 Если (m_RecordingFile.IsOpened())
6443   Вызывает StopRecording()
6445 Объявляет — bool opened_recording_file = m_RecordingFile.OpenForWrite(p_filename);
6446 Вызывает FRAMEPRO_ASSERT(opened_recording_file)
6448 Если (opened_recording_file)
6450   Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
6451     Вызывает m_ListenSocket.Disconnect()
6454   Записывает в m_StartContextSwitchRecording значение context_switches
6456   Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
6457     Записывает в m_StartRecordingCallstacks значение callstacks
6458     Ветка препроцессора — #else
6459       Вызывает FRAMEPRO_ASSERT(!callstacks)
6462   Записывает в m_InitialiseConnectionNextFrame значение true
6464   Записывает в m_RecordingFileSize значение 0
6465   Записывает в m_MaxRecordingFileSize значение max_file_size
```

<a id="sym-1190300"></a>

## FramePro::FrameProSession::StopRecording

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6470 · function

```
void FramePro::FrameProSession::StopRecording()
```

AST · строки 6470–6475

```
6472 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6474 Вызывает StopRecording_NoLock()
```

<a id="sym-1190301"></a>

## FramePro::FrameProSession::StopRecording_NoLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6478 · function

```
void FramePro::FrameProSession::StopRecording_NoLock()
```

AST · строки 6478–6488

```
6480 Если (m_RecordingFile.IsOpened())
6482   Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
6483     Вызывает OpenListenSocket()
6486   Вызывает Disconnect_NoLock()
```

<a id="sym-1190302"></a>

## FramePro::FrameProSession::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6491 · function

```
void FramePro::FrameProSession::SetThreadPriority(int priority)
```

AST · строки 6491–6501

```
6493 Записывает в m_ThreadPriority значение priority
6494 Записывает в m_ThreadPrioritySet значение true
6496 Если (m_SendThread.IsAlive())
6497   Вызывает m_SendThread.SetPriority(priority)
6499 Если (m_ReceiveThread.IsAlive())
6500   Вызывает m_ReceiveThread.SetPriority(priority)
```

<a id="sym-1190303"></a>

## FramePro::FrameProSession::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6504 · function

```
void FramePro::FrameProSession::SetThreadAffinity(int affinity)
```

AST · строки 6504–6514

```
6506 Записывает в m_ThreadAffinity значение affinity
6507 Записывает в m_ThreadAffinitySet значение true
6509 Если (m_SendThread.IsAlive())
6510   Вызывает m_SendThread.SetAffinity(affinity)
6512 Если (m_ReceiveThread.IsAlive())
6513   Вызывает m_ReceiveThread.SetAffinity(affinity)
```

<a id="sym-1190304"></a>

## FramePro::FrameProSession::AddCustomStatTimer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6517 · function

```
void FramePro::FrameProSession::AddCustomStatTimer(CustomStatTimer * p_timer)
```

AST · строки 6517–6528

```
6520 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6522 Вызывает p_timer->SetNext(m_CustomStatTimers)
6523 Записывает в m_CustomStatTimers значение p_timer
6526 Если (g_Connected)
6527   Вызывает SetCustomStatUnit(FramePro::RegisterString(p_timer->GetName()), FramePro::RegisterString("cycles"))
```

<a id="sym-1190305"></a>

## FramePro::FrameProSession::FlushCustomStatTimers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6531 · function

```
void FramePro::FrameProSession::FlushCustomStatTimers(FrameProTLS * p_framepro_tls)
```

AST · строки 6531–6555

```
6533 Цикл — for(CustomStatTimer* p_timer = m_CustomStatTimers; p_timer != NULL; p_timer = p_timer->GetNext())
6535   Объявляет — uint64 value;
6536   Объявляет — uint count;
6537   Вызывает p_timer->GetAndClear(value, count)
6540   Если (p_framepro_tls->SendStringsImmediately())
6541     Вызывает p_framepro_tls->SendString(p_timer->GetName(), PacketType::StringPacket)
6543   Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
6545   Объявляет — CustomStatPacketInt64* p_packet = p_framepro_tls->AllocateSpaceInBuffer<CustomStatPacketInt64>();
6547   Объявляет — CustomStatValueType::Enum value_type = CustomStatValueType::Int64;
6549   Записывает в p_packet->m_PacketTypeAndValueType значение PacketType::CustomStatPacket | (value_type << 16)
6550   Записывает в p_packet->m_Count значение count
6551   Записывает в p_packet->m_Name значение (StringId)p_timer->GetName()
6552   Записывает в p_packet->m_Value значение value
6553   Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_packet->m_Time)
```

<a id="sym-1190306"></a>

## FramePro::FrameProSession::ClearCustomStatTimers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6558 · function

```
void FramePro::FrameProSession::ClearCustomStatTimers()
```

AST · строки 6558–6566

```
6560 Цикл — for (CustomStatTimer* p_timer = m_CustomStatTimers; p_timer != NULL; p_timer = p_timer->GetNext())
6562   Объявляет — uint64 value;
6563   Объявляет — uint count;
6564   Вызывает p_timer->GetAndClear(value, count)
```

<a id="sym-1190307"></a>

## FramePro::FrameProSession::CallConditionalParentScopeCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6569 · function

```
bool FramePro::FrameProSession::CallConditionalParentScopeCallback(ConditionalParentScopeCallback p_callback,const char * p_name,int64 start_time,int64 end_time)
```

Возвращает результат p_callback с аргументами p_name, start_time, end_time, m_ClockFrequency. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6569–6572

```
6571 Возвращает p_callback(p_name, start_time, end_time, m_ClockFrequency)
```

<a id="sym-1190308"></a>

## FramePro::FrameProSession::SetConditionalScopeMinTimeInMicroseconds

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6575 · function

```
void FramePro::FrameProSession::SetConditionalScopeMinTimeInMicroseconds(int64 value)
```

AST · строки 6575–6578

```
6577 Записывает в g_ConditionalScopeMinTime значение (int)((value * m_ClockFrequency) / 1000000LL)
```

<a id="sym-1190309"></a>

## FramePro::FrameProSession::SetScopeColour

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6581 · function

```
void FramePro::FrameProSession::SetScopeColour(StringId name,uint colour)
```

AST · строки 6581–6610

```
6583 Объявляет — CriticalSectionScope lock(m_ScopeColoursLock);
6585 Объявляет — bool updated_existing = false;
6586 Объявляет — int count = m_ScopeColours.GetCount();
6587 Цикл — for (int i = 0; i < count; ++i)
6589   Если (m_ScopeColours[i].m_Name == name)
6591     Если (m_ScopeColours[i].m_Colour == colour)
6592       Завершает вызов без значения
6594     Записывает в m_ScopeColours[i].m_Colour значение colour
6595     Записывает в updated_existing значение true
6596     Выходит из ближайшего цикла или switch — break;
6600 Если (!updated_existing)
6602   Объявляет — ScopeColour scope_colour;
6603   Записывает в scope_colour.m_Name значение name
6604   Записывает в scope_colour.m_Colour значение colour
6605   Вызывает m_ScopeColours.Add(scope_colour)
6608 Если (g_Connected)
6609   Вызывает GetFrameProTLS()->SendScopeColourPacket(name, colour)
```

<a id="sym-1190310"></a>

## FramePro::FrameProSession::SendScopeColours

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6613 · function

```
void FramePro::FrameProSession::SendScopeColours()
```

AST · строки 6613–6624

```
6615 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6617 Объявляет — CriticalSectionScope lock(m_ScopeColoursLock);
6619 Вызывает FRAMEPRO_ASSERT(g_Connected)
6621 Объявляет — int count = m_ScopeColours.GetCount();
6622 Цикл — for (int i = 0; i < count; ++i)
6623   Вызывает p_framepro_tls->SendScopeColourPacket(m_ScopeColours[i].m_Name, m_ScopeColours[i].m_Colour)
```

<a id="sym-1190311"></a>

## FramePro::FrameProSession::SetCustomStatGraph

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6627 · function

```
void FramePro::FrameProSession::SetCustomStatGraph(StringId name,StringId graph)
```

AST · строки 6627–6658

```
6630 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6632 Объявляет — CriticalSectionScope lock(m_CustomStatInfoLock);
6634 Вызывает Initialise(p_framepro_tls)
6636 Объявляет — bool updated_existing = false;
6637 Объявляет — int count = m_CustomStatGraphs.GetCount();
6638 Цикл — for (int i = 0; i < count; ++i)
6640   Если (m_CustomStatGraphs[i].m_Name == name)
6642     Записывает в m_CustomStatGraphs[i].m_Value значение graph
6643     Записывает в updated_existing значение true
6644     Выходит из ближайшего цикла или switch — break;
6648 Если (!updated_existing)
6650   Объявляет — CustomStatInfo custom_stat_info;
6651   Записывает в custom_stat_info.m_Name значение name
6652   Записывает в custom_stat_info.m_Value значение graph
6653   Вызывает m_CustomStatGraphs.Add(custom_stat_info)
6656 Если (g_Connected)
6657   Вызывает GetFrameProTLS()->SendCustomStatGraphPacket(name, graph)
```

<a id="sym-1190312"></a>

## FramePro::FrameProSession::SetCustomStatUnit

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6661 · function

```
void FramePro::FrameProSession::SetCustomStatUnit(StringId name,StringId unit)
```

AST · строки 6661–6692

```
6664 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6666 Объявляет — CriticalSectionScope lock(m_CustomStatInfoLock);
6668 Вызывает Initialise(p_framepro_tls)
6670 Объявляет — bool updated_existing = false;
6671 Объявляет — int count = m_CustomStatUnits.GetCount();
6672 Цикл — for (int i = 0; i < count; ++i)
6674   Если (m_CustomStatUnits[i].m_Name == name)
6676     Записывает в m_CustomStatUnits[i].m_Value значение unit
6677     Записывает в updated_existing значение true
6678     Выходит из ближайшего цикла или switch — break;
6682 Если (!updated_existing)
6684   Объявляет — CustomStatInfo custom_stat_info;
6685   Записывает в custom_stat_info.m_Name значение name
6686   Записывает в custom_stat_info.m_Value значение unit
6687   Вызывает m_CustomStatUnits.Add(custom_stat_info)
6690 Если (g_Connected)
6691   Вызывает GetFrameProTLS()->SendCustomStatUnitPacket(name, unit)
```

<a id="sym-1190313"></a>

## FramePro::FrameProSession::SetCustomStatColour

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6695 · function

```
void FramePro::FrameProSession::SetCustomStatColour(StringId name,uint colour)
```

AST · строки 6695–6726

```
6698 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6700 Объявляет — CriticalSectionScope lock(m_CustomStatInfoLock);
6702 Вызывает Initialise(p_framepro_tls)
6704 Объявляет — bool updated_existing = false;
6705 Объявляет — int count = m_CustomStatColours.GetCount();
6706 Цикл — for (int i = 0; i < count; ++i)
6708   Если (m_CustomStatColours[i].m_Name == name)
6710     Записывает в m_CustomStatColours[i].m_Colour значение colour
6711     Записывает в updated_existing значение true
6712     Выходит из ближайшего цикла или switch — break;
6716 Если (!updated_existing)
6718   Объявляет — ScopeColour custom_stat_colour;
6719   Записывает в custom_stat_colour.m_Name значение name
6720   Записывает в custom_stat_colour.m_Colour значение colour
6721   Вызывает m_CustomStatColours.Add(custom_stat_colour)
6724 Если (g_Connected)
6725   Вызывает GetFrameProTLS()->SendCustomStatColourPacket(name, colour)
```

<a id="sym-1190314"></a>

## FramePro::FrameProSession::SendScopeCallstack

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6729 · function

```
void FramePro::FrameProSession::SendScopeCallstack()
```

AST · строки 6729–6766

```
6731 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
6732   Если (!g_Connected)
6733     Завершает вызов без значения
6735   Вызывает SendModules()
6737   Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6739   Объявляет — CallstackResult callstack_result = p_framepro_tls->GetCallstack();
6741   Вызывает p_framepro_tls->SetCurrentCallstackId(callstack_result.mp_Callstack->m_ID)
6743   Объявляет — int send_size = sizeof(CallstackPacket);
6744   Если (callstack_result.m_IsNew)
6745     Обновляет send_size операцией += с callstack_result.mp_Callstack->m_Size * sizeof(uint64)
6748   Объявляет — CriticalSectionScope lock(p_framepro_tls->GetCurrentSendBufferCriticalSection());
6750   Объявляет — CallstackPacket* p_packet = (CallstackPacket*)p_framepro_tls->AllocateSpaceInBuffer(send_size);
6752   Записывает в p_packet->m_PacketType значение PacketType::CallstackPacket
6753   Записывает в p_packet->m_CallstackId значение callstack_result.mp_Callstack->m_ID
6754   Записывает в p_packet->m_CallstackSize значение 0
6756   Если (callstack_result.m_IsNew)
6758     Записывает в p_packet->m_CallstackSize значение callstack_result.mp_Callstack->m_Size
6759     Вызывает memcpy( (char*)(p_packet + 1), callstack_result.mp_Callstack->mp_Stack, callstack_result.mp_Callstack->m_Size * sizeof(uint64))
```

<a id="sym-1190315"></a>

## FramePro::FrameProSession::SendCustomStatGraphs

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6769 · function

```
void FramePro::FrameProSession::SendCustomStatGraphs()
```

AST · строки 6769–6780

```
6771 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6773 Объявляет — CriticalSectionScope lock(m_CustomStatInfoLock);
6775 Вызывает FRAMEPRO_ASSERT(g_Connected)
6777 Объявляет — int count = m_CustomStatGraphs.GetCount();
6778 Цикл — for (int i = 0; i < count; ++i)
6779   Вызывает p_framepro_tls->SendCustomStatGraphPacket(m_CustomStatGraphs[i].m_Name, m_CustomStatGraphs[i].m_Value)
```

<a id="sym-1190316"></a>

## FramePro::FrameProSession::SendCustomStatUnits

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6783 · function

```
void FramePro::FrameProSession::SendCustomStatUnits()
```

AST · строки 6783–6794

```
6785 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6787 Объявляет — CriticalSectionScope lock(m_CustomStatInfoLock);
6789 Вызывает FRAMEPRO_ASSERT(g_Connected)
6791 Объявляет — int count = m_CustomStatUnits.GetCount();
6792 Цикл — for (int i = 0; i < count; ++i)
6793   Вызывает p_framepro_tls->SendCustomStatUnitPacket(m_CustomStatUnits[i].m_Name, m_CustomStatUnits[i].m_Value)
```

<a id="sym-1190317"></a>

## FramePro::FrameProSession::SendCustomStatColours

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6797 · function

```
void FramePro::FrameProSession::SendCustomStatColours()
```

AST · строки 6797–6808

```
6799 Объявляет — FrameProTLS* p_framepro_tls = GetFrameProTLS();
6801 Объявляет — CriticalSectionScope lock(m_CustomStatInfoLock);
6803 Вызывает FRAMEPRO_ASSERT(g_Connected)
6805 Объявляет — int count = m_CustomStatColours.GetCount();
6806 Цикл — for (int i = 0; i < count; ++i)
6807   Вызывает p_framepro_tls->SendCustomStatColourPacket(m_CustomStatColours[i].m_Name, m_CustomStatColours[i].m_Colour)
```

<a id="sym-1190318"></a>

## FramePro::StackTrace::StackTrace

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6824 · function

```
FramePro::StackTrace::StackTrace(Allocator * p_allocator)
```

AST · строки 6824–6830

```
6825 Инициализирует — : m_StackCount(0), m_StackHash(0), m_CallstackSet(p_allocator)
6829 Вызывает memset(m_Stack, 0, sizeof(m_Stack))
```

<a id="sym-1190319"></a>

## FramePro::StackTrace::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6833 · function

```
void FramePro::StackTrace::Clear()
```

Передаёт управление m_CallstackSet.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6833–6836

```
6835 Вызывает m_CallstackSet.Clear()
```

<a id="sym-1190320"></a>

## FramePro::StackTrace::Capture

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6839 · function

```
CallstackResult FramePro::StackTrace::Capture()
```

AST · строки 6839–6862

```
6841 Объявляет — CallstackResult result;
6843 Записывает в result.m_IsNew значение false
6845 Вызывает memset(m_Stack, 0, sizeof(m_Stack))
6847 Если (!Platform::GetStackTrace(m_Stack, m_StackCount, m_StackHash))
6849   Записывает в result.mp_Callstack значение NULL
6850   Возвращает result
6853 Записывает в result.mp_Callstack значение m_CallstackSet.Get((uint64*)m_Stack, m_StackCount, m_StackHash)
6855 Если (!result.mp_Callstack)
6857   Записывает в result.mp_Callstack значение m_CallstackSet.Add((uint64*)m_Stack, m_StackCount, m_StackHash)
6858   Записывает в result.m_IsNew значение true
6861 Возвращает result
```

<a id="sym-1190321"></a>

## FramePro::FrameProTLS::FrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6889 · function

```
FramePro::FrameProTLS::FrameProTLS(Allocator * p_allocator,int64 clock_frequency)
```

AST · строки 6889–6940

```
6890 Инициализирует — : m_Interactive(true), m_RecordingToFile(false), m_SendStringsImmediately(false), mp_CurrentSendBuffer(NULL), m_CurrentSendBufferSize(0), m_ThreadId(Platform::GetCurrentThreadId()), m_FirstHiresTimerTime(0), m_HiResTimerStartTime(0), m_ActiveHiResTimerIndex(-1), mp_Next(NULL), mp_Allocator(p_allocator), m_LiteralStringSet(p_allocator), m_LiteralStringSetMemorySize(0), m_StringHashMap(p_allocator), m_WStringHashMap(p_allocator), m_SessionInfoBuffer(p_allocator), m_SessionInfoBufferMemorySize(0), m_Connected(false), m_StringAllocator(p_allocator), m_SendBufferMemorySize(0), m_StringMemorySize(0), m_ClockFrequency(clock_frequency), m_ShuttingDown(false), mp_CurrentConditionalParentScope(NULL), m_CurrentCallstackId(-1), m_CurrentCallstackIdTime(0) #if FRAMEPRO_ENABLE_CALLSTACKS ,m_StackTrace(p_allocator) ,m_SendCallstacks(false) #endif #if FRAMEPRO_DEBUG || FRAMEPRO_ALLOW_UNPARENTED_HIRES_SCOPES ,m_ScopeDepth(0)
6924 Вызывает UpdateSendStringsImmediatelyFlag()
6926 Вызывает m_InitialisedCustomStats.SetAllocator(p_allocator)
6928 Вызывает memset(m_FalseSharingSpacerBuffer, g_FrameProTLSBufferMarker, sizeof(m_FalseSharingSpacerBuffer))
6930 Вызывает m_HiResTimers.SetAllocator(p_allocator)
6931 Вызывает m_PausedHiResTimerStack.SetAllocator(p_allocator)
6933 Ветка препроцессора — #ifdef FRAMEPRO_SCOPE_MIN_TIME
6934   Записывает в m_ScopeMinTime значение FramePro_Max(1LL, (FRAMEPRO_SCOPE_MIN_TIME * m_ClockFrequency) / 1000000000LL)
6937 Ветка препроцессора — #ifdef FRAMEPRO_WAIT_EVENT_MIN_TIME
6938   Записывает в m_WaitEventMinTime значение FramePro_Max(1LL, (FRAMEPRO_WAIT_EVENT_MIN_TIME * m_ClockFrequency) / 1000000000LL)
```

<a id="sym-1190322"></a>

## FramePro::FrameProTLS::~FrameProTLS

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6943 · function

```
FramePro::FrameProTLS::~FrameProTLS()
```

AST · строки 6943–6951

```
6946 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6947 Вызывает Clear()
6950 Вызывает FreeCurrentSendBuffer()
```

<a id="sym-1190323"></a>

## FramePro::FrameProTLS::OnDisconnected

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6955 · function

```
void FramePro::FrameProTLS::OnDisconnected()
```

AST · строки 6955–6963

```
6957 Объявляет — CriticalSectionScope lock(m_CriticalSection);
6959 Записывает в m_Connected значение false
6960 Вызывает SetInteractive(true)
6962 Вызывает Clear()
```

<a id="sym-1190324"></a>

## FramePro::FrameProTLS::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 6966 · function

```
void FramePro::FrameProTLS::Clear()
```

AST · строки 6966–7001

```
6968 Вызывает FRAMEPRO_ASSERT(m_CriticalSection.Locked())
6970 Вызывает DeleteListItems(m_SendBufferList)
6971 Вызывает DeleteListItems(m_SendBufferFreeList)
6973 Записывает в m_SendBufferMemorySize значение 0
6976 Объявляет — CriticalSectionScope frame_swap_lock(m_CurrentSendBufferCriticalSection);
6977 Записывает в m_CurrentSendBufferSize значение 0
6981 Объявляет — CriticalSectionScope cond_lock(m_ConditionalParentScopeListCritSec);
6982 Объявляет — ConditionalParentScope* p_scope = m_ConditionalParentScopeList.GetHead();
6983 Цикл с условием — while (p_scope)
6985   Объявляет — ConditionalParentScope* p_next = p_scope->GetNext();
6986   Вызывает DeleteListItems(p_scope->m_ChildSendBuffers)
6987   Вызывает Delete(mp_Allocator, p_scope)
6988   Записывает в p_scope значение p_next
6990 Вызывает m_ConditionalParentScopeList.Clear()
6993 Вызывает m_InitialisedCustomStats.Clear()
6995 Вызывает UpdateStringMemorySize()
6997 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
6998   Вызывает m_StackTrace.Clear()
```

<a id="sym-1190325"></a>

## FramePro::FrameProTLS::UpdateStringMemorySize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7004 · function

```
void FramePro::FrameProTLS::UpdateStringMemorySize()
```

AST · строки 7004–7010

```
7006 Записывает в m_StringMemorySize значение m_StringAllocator.GetMemorySize() + m_StringHashMap.GetMemorySize() + m_WStringHashMap.GetMemorySize()
```

<a id="sym-1190326"></a>

## FramePro::FrameProTLS::OnConnected

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7014 · function

```
bool FramePro::FrameProTLS::OnConnected(bool recording_to_file)
```

AST · строки 7014–7035

```
7016 Объявляет — CriticalSectionScope lock(m_CriticalSection);
7018 Если (!m_Connected)
7020   Вызывает Clear()
7022   Записывает в m_Connected значение true
7024   Записывает в m_RecordingToFile значение recording_to_file
7025   Вызывает UpdateSendStringsImmediatelyFlag()
7028   Объявляет — CriticalSectionScope lock2(m_CurrentSendBufferCriticalSection);
7029   Если (!AllocateCurrentSendBuffer())
7030     Возвращает false
7034 Возвращает true
```

<a id="sym-1190327"></a>

## FramePro::FrameProTLS::AllocateCurrentSendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7038 · function

```
bool FramePro::FrameProTLS::AllocateCurrentSendBuffer()
```

AST · строки 7038–7054

```
7040 Вызывает FRAMEPRO_ASSERT(m_CriticalSection.Locked())
7041 Вызывает FRAMEPRO_ASSERT(m_CurrentSendBufferCriticalSection.Locked())
7042 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread() || !g_Connected)
7044 Если (!mp_CurrentSendBuffer)
7046   Записывает в mp_CurrentSendBuffer значение mp_Allocator->Alloc(m_SendBufferCapacity)
7047   Если (!mp_CurrentSendBuffer)
7048     Возвращает false
7050   Записывает в m_SendBufferMemorySize значение m_SendBufferMemorySize + m_SendBufferCapacity
7053 Возвращает true
```

<a id="sym-1190328"></a>

## FramePro::FrameProTLS::FreeCurrentSendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7057 · function

```
void FramePro::FrameProTLS::FreeCurrentSendBuffer()
```

AST · строки 7057–7067

```
7059 Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7061 Если (mp_CurrentSendBuffer)
7063   Вызывает mp_Allocator->Free(mp_CurrentSendBuffer)
7064   Записывает в mp_CurrentSendBuffer значение NULL
7065   Записывает в m_CurrentSendBufferSize значение 0
```

<a id="sym-1190329"></a>

## FramePro::FrameProTLS::SendSessionInfoBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7071 · function

```
void FramePro::FrameProTLS::SendSessionInfoBuffer()
```

AST · строки 7071–7075

```
7074 Вызывает Send(m_SessionInfoBuffer.GetBuffer(), m_SessionInfoBuffer.GetSize())
```

<a id="sym-1190330"></a>

## FramePro::FrameProTLS::SendConnectPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7078 · function

```
void FramePro::FrameProTLS::SendConnectPacket(int64 clock_frequency,int process_id,Platform::Enum platform)
```

AST · строки 7078–7082

```
7080 Вызывает SendPacket(ConnectPacket(clock_frequency, process_id, platform))
7081 Вызывает FlushCurrentSendBuffer()
```

<a id="sym-1190331"></a>

## FramePro::FrameProTLS::Send

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7085 · function

```
void FramePro::FrameProTLS::Send(const void * p_data,int size)
```

AST · строки 7085–7142

```
7087 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread() || !g_Connected)
7090 Если (size <= m_SendBufferCapacity)
7092   Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7094   Объявляет — void* p_dest = AllocateSpaceInBuffer(size);
7095   Вызывает memcpy(p_dest, p_data, size)
7097 Иначе
7099   Объявляет — List<SendBuffer> send_buffer_list;
7102   Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7104   Объявляет — int available_space = m_SendBufferCapacity - m_CurrentSendBufferSize;
7106   Если (!available_space)
7108     Вызывает FlushCurrentSendBuffer_no_lock()
7109     Записывает в available_space значение m_SendBufferCapacity
7112   Объявляет — int bytes_to_send = size;
7113   Объявляет — const void* p_src = p_data;
7114   Цикл с условием — while (bytes_to_send)
7117     Объявляет — int send_size = FramePro_Min(bytes_to_send, available_space);
7118     Объявляет — void* p_dest = (char*)mp_CurrentSendBuffer + m_CurrentSendBufferSize;
7119     Вызывает memcpy(p_dest, p_src, send_size)
7120     Обновляет m_CurrentSendBufferSize операцией += с send_size
7121     Обновляет bytes_to_send операцией -= с send_size
7122     Записывает в p_src значение (char*)p_src + send_size
7125     Объявляет — SendBuffer* p_send_buffer = AllocateSendBuffer();
7126     Если (!p_send_buffer)
7127       Завершает вызов без значения
7129     Вызывает p_send_buffer->Swap(mp_CurrentSendBuffer, m_CurrentSendBufferSize, m_SendBufferCapacity)
7130     Вызывает FRAMEPRO_ASSERT(mp_CurrentSendBuffer)
7131     Записывает в available_space значение m_SendBufferCapacity
7133     Вызывает send_buffer_list.AddTail(p_send_buffer)
7138   Объявляет — CriticalSectionScope lock(m_CriticalSection);
7139   Вызывает m_SendBufferList.MoveAppend(send_buffer_list)
```

<a id="sym-1190332"></a>

## FramePro::FrameProTLS::OnFrameStart

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7145 · function

```
bool FramePro::FrameProTLS::OnFrameStart()
```

AST · строки 7145–7157

```
7147 Вызывает UpdateStringMemorySize()
7149 Записывает в m_SessionInfoBufferMemorySize значение m_SessionInfoBuffer.GetMemorySize()
7151 Если (!FlushCurrentSendBuffer())
7152   Возвращает false
7154 Вызывает FlushConditionalChildSendBuffers()
7156 Возвращает true
```

<a id="sym-1190333"></a>

## FramePro::FrameProTLS::AddEmptySendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7160 · function

```
void FramePro::FrameProTLS::AddEmptySendBuffer(SendBuffer * p_send_buffer)
```

AST · строки 7160–7180

```
7162 Объявляет — CriticalSectionScope lock(m_CriticalSection);
7164 Вызывает FRAMEPRO_ASSERT(p_send_buffer->GetOwner() == this)
7167 Если (m_SendBufferFreeList.IsEmpty())
7169   Вызывает m_SendBufferFreeList.AddHead(p_send_buffer)
7171 Иначе
7173   Вызывает FRAMEPRO_ASSERT(m_SendBufferMemorySize >= (size_t)p_send_buffer->GetCapacity())
7174   Записывает в m_SendBufferMemorySize значение m_SendBufferMemorySize - p_send_buffer->GetCapacity()
7176   Вызывает p_send_buffer->ClearBuffer()
7178   Вызывает m_SendBufferFreeList.AddTail(p_send_buffer)
```

<a id="sym-1190334"></a>

## FramePro::FrameProTLS::SetThreadName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7183 · function

```
void FramePro::FrameProTLS::SetThreadName(int thread_id,const char * p_name)
```

AST · строки 7183–7188

```
7185 Объявляет — StringId name_id = RegisterString(p_name);
7187 Вызывает SendSessionInfoPacket(ThreadNamePacket(thread_id, name_id))
```

<a id="sym-1190335"></a>

## FramePro::FrameProTLS::SetThreadOrder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7191 · function

```
void FramePro::FrameProTLS::SetThreadOrder(StringId thread_name)
```

AST · строки 7191–7194

```
7193 Вызывает SendSessionInfoPacket(ThreadOrderPacket(thread_name))
```

<a id="sym-1190336"></a>

## FramePro::FrameProTLS::SetMainThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7197 · function

```
void FramePro::FrameProTLS::SetMainThread(int main_thread_id)
```

AST · строки 7197–7200

```
7199 Вызывает SendSessionInfoPacket(MainThreadPacket(main_thread_id))
```

<a id="sym-1190337"></a>

## FramePro::FrameProTLS::RegisterString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7204 · function

```
UE_AUTORTFM_ALWAYS_OPEN StringId FramePro::FrameProTLS::RegisterString(const char * p_str)
```

AST · строки 7204–7224

```
7206 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7208 Объявляет — String str(p_str);
7210 Объявляет — StringId string_id = 0;
7211 Если (!m_StringHashMap.TryGetValue(str, string_id))
7213   Записывает в string_id значение ++m_StringCount
7214   Вызывает str.TakeCopy(m_StringAllocator)
7215   Если (!m_StringHashMap.Add(str, string_id))
7216     Возвращает 0
7218   Вызывает SendString(string_id, p_str, PacketType::StringPacket)
7220   Вызывает UpdateStringMemorySize()
7223 Возвращает string_id
```

<a id="sym-1190338"></a>

## FramePro::FrameProTLS::RegisterString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7228 · function

```
UE_AUTORTFM_ALWAYS_OPEN StringId FramePro::FrameProTLS::RegisterString(const wchar_t * p_str)
```

AST · строки 7228–7248

```
7230 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7232 Объявляет — WString str(p_str);
7234 Объявляет — StringId string_id = 0;
7235 Если (!m_WStringHashMap.TryGetValue(str, string_id))
7237   Записывает в string_id значение ++m_StringCount
7238   Вызывает str.TakeCopy(m_StringAllocator)
7239   Если (!m_WStringHashMap.Add(str, string_id))
7240     Возвращает 0
7242   Вызывает SendString(string_id, p_str, PacketType::WStringPacket)
7244   Вызывает UpdateStringMemorySize()
7247 Возвращает string_id
```

<a id="sym-1190339"></a>

## FramePro::FrameProTLS::SendSessionInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7251 · function

```
void FramePro::FrameProTLS::SendSessionInfo(const void * p_data,int size)
```

AST · строки 7251–7264

```
7255 Объявляет — CriticalSectionScope lock(m_SessionInfoBufferLock);
7256 Объявляет — void* p_dest = m_SessionInfoBuffer.Allocate(size);
7257 Если (!p_dest)
7258   Завершает вызов без значения
7259 Вызывает memcpy(p_dest, p_data, size)
7262 Если (m_Connected)
7263   Вызывает Send(p_data, size)
```

<a id="sym-1190340"></a>

## FramePro::FrameProTLS::SendString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7267 · function

```
void FramePro::FrameProTLS::SendString(StringId string_id,const char * p_str,PacketType::Enum packet_type)
```

AST · строки 7267–7293

```
7269 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7271 Объявляет — int string_len = (int)strlen(p_str);
7272 Вызывает FRAMEPRO_ASSERT(string_len <= INT_MAX)
7274 Объявляет — int aligned_string_len = AlignUpPow2(string_len, 4);
7275 Объявляет — int size_to_allocate = sizeof(StringPacket) + aligned_string_len;
7277 Объявляет — StringPacket* p_packet = NULL;
7279 Объявляет — CriticalSectionScope lock(m_SessionInfoBufferLock);
7281 Записывает в p_packet значение (StringPacket*)(m_SessionInfoBuffer.Allocate(size_to_allocate))
7282 Если (!p_packet)
7283   Завершает вызов без значения
7285 Записывает в p_packet->m_PacketType значение packet_type
7286 Записывает в p_packet->m_Length значение (int)string_len
7287 Записывает в p_packet->m_StringId значение string_id
7288 Вызывает memcpy(p_packet + 1, p_str, string_len)
7291 Если (m_Connected)
7292   Вызывает Send(p_packet, size_to_allocate)
```

<a id="sym-1190341"></a>

## FramePro::FrameProTLS::SendString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7296 · function

```
void FramePro::FrameProTLS::SendString(StringId string_id,const wchar_t * p_str,PacketType::Enum packet_type)
```

AST · строки 7296–7357

```
7298 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7300 Объявляет — int string_len = (int)wcslen(p_str);
7301 Вызывает FRAMEPRO_ASSERT(string_len <= INT_MAX)
7303 Объявляет — StringPacket* p_packet = NULL;
7304 Объявляет — int size_to_allocate = 0;
7306 Если (sizeof(wchar_t) == 2)
7308   Объявляет — int string_size = string_len * sizeof(wchar_t);
7309   Объявляет — int aligned_string_size = AlignUpPow2(string_size, 4);
7310   Записывает в size_to_allocate значение sizeof(StringPacket) + aligned_string_size
7313   Объявляет — CriticalSectionScope lock(m_SessionInfoBufferLock);
7315   Записывает в p_packet значение (StringPacket*)(m_SessionInfoBuffer.Allocate(size_to_allocate))
7316   Если (!p_packet)
7317     Завершает вызов без значения
7319   Записывает в p_packet->m_PacketType значение packet_type
7320   Записывает в p_packet->m_Length значение (int)string_len
7321   Записывает в p_packet->m_StringId значение string_id
7322   Вызывает memcpy(p_packet + 1, p_str, string_size)
7325 Иначе
7327   Вызывает FRAMEPRO_ASSERT(sizeof(wchar_t) == 4)
7328   Объявляет — int string_size = string_len * 2;
7329   Объявляет — int aligned_string_size = AlignUpPow2(string_size, 4);
7330   Записывает в size_to_allocate значение sizeof(StringPacket) + aligned_string_size
7333   Объявляет — CriticalSectionScope lock(m_SessionInfoBufferLock);
7335   Записывает в p_packet значение (StringPacket*)(m_SessionInfoBuffer.Allocate(size_to_allocate))
7336   Если (!p_packet)
7337     Завершает вызов без значения
7339   Записывает в p_packet->m_PacketType значение packet_type
7340   Записывает в p_packet->m_Length значение (int)string_len
7341   Записывает в p_packet->m_StringId значение string_id
7344   Объявляет — char* p_dest = (char*)(p_packet + 1);
7345   Объявляет — char* p_source = (char*)p_str;
7346   Цикл — for (int i = 0; i < string_len; ++i)
7348     Записывает в *p_dest++ значение *p_source++
7349     Записывает в *p_dest++ значение *p_source++
7350     Обновляет p_source операцией += с 2
7355 Если (m_Connected)
7356   Вызывает Send(p_packet, size_to_allocate)
```

<a id="sym-1190342"></a>

## FramePro::FrameProTLS::SendLogPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7360 · function

```
void FramePro::FrameProTLS::SendLogPacket(const char * p_message)
```

AST · строки 7360–7383

```
7362 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7363 Вызывает FRAMEPRO_ASSERT(m_Connected)
7365 Объявляет — int string_len = (int)strlen(p_message);
7366 Вызывает FRAMEPRO_ASSERT(string_len <= INT_MAX)
7368 Объявляет — int aligned_string_len = AlignUpPow2(string_len, 4);
7369 Объявляет — int size_to_allocate = sizeof(LogPacket) + aligned_string_len;
7371 Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7373 Объявляет — LogPacket* p_packet = (LogPacket*)AllocateSpaceInBuffer(size_to_allocate);
7375 Объявляет — int64 time;
7376 Вызывает FRAMEPRO_GET_CLOCK_COUNT(time)
7378 Записывает в p_packet->m_PacketType значение PacketType::LogPacket
7379 Записывает в p_packet->m_Time значение time
7381 Записывает в p_packet->m_Length значение (int)string_len
7382 Вызывает memcpy(p_packet + 1, p_message, string_len)
```

<a id="sym-1190343"></a>

## FramePro::FrameProTLS::SendEventPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7386 · function

```
void FramePro::FrameProTLS::SendEventPacket(const char * p_name,uint colour)
```

AST · строки 7386–7406

```
7388 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7389 Вызывает FRAMEPRO_ASSERT(m_Connected)
7391 Объявляет — int64 timestamp = 0;
7392 Вызывает FRAMEPRO_GET_CLOCK_COUNT(timestamp)
7395 Если (m_SendStringsImmediately)
7396   Вызывает SendString(p_name, PacketType::StringPacket)
7398 Объявляет — EventPacket packet;
7400 Записывает в packet.m_PacketType значение PacketType::EventPacket
7401 Записывает в packet.m_Colour значение colour
7402 Записывает в packet.m_Name значение (StringId)p_name
7403 Записывает в packet.m_Time значение timestamp
7405 Вызывает SendPacket(packet)
```

<a id="sym-1190344"></a>

## FramePro::FrameProTLS::SendScopeColourPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7409 · function

```
void FramePro::FrameProTLS::SendScopeColourPacket(StringId name,uint colour)
```

AST · строки 7409–7421

```
7411 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7412 Вызывает FRAMEPRO_ASSERT(m_Connected)
7414 Объявляет — ScopeColourPacket packet;
7416 Записывает в packet.m_PacketType значение PacketType::ScopeColourPacket
7417 Записывает в packet.m_Colour значение colour
7418 Записывает в packet.m_Name значение name
7420 Вызывает SendPacket(packet)
```

<a id="sym-1190345"></a>

## FramePro::FrameProTLS::SendCustomStatGraphPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7424 · function

```
void FramePro::FrameProTLS::SendCustomStatGraphPacket(StringId name,StringId graph)
```

AST · строки 7424–7436

```
7426 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7427 Вызывает FRAMEPRO_ASSERT(m_Connected)
7429 Объявляет — CustomStatInfoPacket packet;
7431 Записывает в packet.m_PacketType значение PacketType::CustomStatGraphPacket
7432 Записывает в packet.m_Name значение name
7433 Записывает в packet.m_Value значение graph
7435 Вызывает SendPacket(packet)
```

<a id="sym-1190346"></a>

## FramePro::FrameProTLS::SendCustomStatUnitPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7439 · function

```
void FramePro::FrameProTLS::SendCustomStatUnitPacket(StringId name,StringId unit)
```

AST · строки 7439–7451

```
7441 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7442 Вызывает FRAMEPRO_ASSERT(m_Connected)
7444 Объявляет — CustomStatInfoPacket packet;
7446 Записывает в packet.m_PacketType значение PacketType::CustomStatUnitPacket
7447 Записывает в packet.m_Name значение name
7448 Записывает в packet.m_Value значение unit
7450 Вызывает SendPacket(packet)
```

<a id="sym-1190347"></a>

## FramePro::FrameProTLS::SendCustomStatColourPacket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7454 · function

```
void FramePro::FrameProTLS::SendCustomStatColourPacket(StringId name,uint colour)
```

AST · строки 7454–7466

```
7456 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7457 Вызывает FRAMEPRO_ASSERT(m_Connected)
7459 Объявляет — CustomStatColourPacket packet;
7461 Записывает в packet.m_PacketType значение PacketType::CustomStatColourPacket
7462 Записывает в packet.m_Colour значение colour
7463 Записывает в packet.m_Name значение name
7465 Вызывает SendPacket(packet)
```

<a id="sym-1190348"></a>

## FramePro::FrameProTLS::SendString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7469 · function

```
void FramePro::FrameProTLS::SendString(const char * p_string,PacketType::Enum packet_type)
```

AST · строки 7469–7475

```
7471 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7473 Если (AddStringLiteral(p_string))
7474   Вызывает SendString((StringId)p_string, p_string, packet_type)
```

<a id="sym-1190349"></a>

## FramePro::FrameProTLS::SendString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7478 · function

```
void FramePro::FrameProTLS::SendString(const wchar_t * p_string,PacketType::Enum packet_type)
```

AST · строки 7478–7484

```
7480 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7482 Если (AddStringLiteral(p_string))
7483   Вызывает SendString((StringId)p_string, p_string, packet_type)
```

<a id="sym-1190350"></a>

## FramePro::FrameProTLS::SendStringLiteral

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7487 · function

```
void FramePro::FrameProTLS::SendStringLiteral(StringLiteralType::Enum string_literal_type,StringId string_id)
```

AST · строки 7487–7519

```
7489 Выбор ветви — switch(string_literal_type)
7491   Ветка StringLiteralType::NameAndSourceInfo
7492     Вызывает SendString(string_id, (const char*)string_id, PacketType::NameAndSourceInfoPacket)
7493     Выходит из ближайшего цикла или switch — break;
7495   Ветка StringLiteralType::NameAndSourceInfoW
7496     Вызывает SendString(string_id, (const wchar_t*)string_id, PacketType::NameAndSourceInfoPacketW)
7497     Выходит из ближайшего цикла или switch — break;
7499   Ветка StringLiteralType::SourceInfo
7500     Вызывает SendString(string_id, (const char*)string_id, PacketType::SourceInfoPacket)
7501     Выходит из ближайшего цикла или switch — break;
7503   Ветка StringLiteralType::GeneralString
7504     Вызывает SendString(string_id, (const char*)string_id, PacketType::StringPacket)
7505     Выходит из ближайшего цикла или switch — break;
7507   Ветка StringLiteralType::GeneralStringW
7508     Вызывает SendString(string_id, (const wchar_t*)string_id, PacketType::WStringPacket)
7509     Выходит из ближайшего цикла или switch — break;
7511   Ветка StringLiteralType::StringLiteralTimerName
7512     Вызывает SendString(string_id, (const char*)string_id, PacketType::StringLiteralTimerNamePacket)
7513     Выходит из ближайшего цикла или switch — break;
7515   Ветка default
7516     Вызывает FramePro::DebugBreak()
7517     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1190351"></a>

## FramePro::FrameProTLS::FlushCurrentSendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7522 · function

```
bool FramePro::FrameProTLS::FlushCurrentSendBuffer()
```

AST · строки 7522–7548

```
7524 Объявляет — SendBuffer* p_send_buffer = AllocateSendBuffer();
7525 Если (!p_send_buffer)
7526   Возвращает false
7529 Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7530 Вызывает p_send_buffer->Swap(mp_CurrentSendBuffer, m_CurrentSendBufferSize, m_SendBufferCapacity)
7532 Вызывает FRAMEPRO_ASSERT(mp_CurrentSendBuffer)
7533 Вызывает FRAMEPRO_ASSERT(!m_CurrentSendBufferSize)
7536 Если (mp_CurrentConditionalParentScope)
7538   Объявляет — CriticalSectionScope lock(m_ConditionalParentScopeListCritSec);
7539   Вызывает mp_CurrentConditionalParentScope->m_ChildSendBuffers.AddTail(p_send_buffer)
7541 Иначе
7543   Объявляет — CriticalSectionScope lock(m_CriticalSection);
7544   Вызывает m_SendBufferList.AddTail(p_send_buffer)
7547 Возвращает true
```

<a id="sym-1190352"></a>

## FramePro::FrameProTLS::FlushCurrentSendBuffer_no_lock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7551 · function

```
void FramePro::FrameProTLS::FlushCurrentSendBuffer_no_lock()
```

AST · строки 7551–7590

```
7553 Вызывает FRAMEPRO_ASSERT(m_CurrentSendBufferCriticalSection.Locked())
7554 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread() || !g_Connected)
7556 Объявляет — SendBuffer* p_send_buffer = AllocateSendBuffer();
7557 Если (!p_send_buffer)
7558   Завершает вызов без значения
7560 Вызывает p_send_buffer->Swap(mp_CurrentSendBuffer, m_CurrentSendBufferSize, m_SendBufferCapacity)
7562 Вызывает FRAMEPRO_ASSERT(mp_CurrentSendBuffer)
7563 Вызывает FRAMEPRO_ASSERT(!m_CurrentSendBufferSize)
7565 Если (mp_CurrentConditionalParentScope)
7567   Объявляет — SendBuffer* p_new_parent_send_buffer = AllocateSendBuffer();
7568   Если (!p_new_parent_send_buffer)
7569     Завершает вызов без значения
7573   Объявляет — CriticalSectionScope lock(m_ConditionalParentScopeListCritSec);
7574   Вызывает mp_CurrentConditionalParentScope->m_ChildSendBuffers.AddTail(p_send_buffer)
7576   Вызывает p_new_parent_send_buffer->Swap(mp_CurrentConditionalParentScope->mp_SendBuffer)
7581   Объявляет — CriticalSectionScope lock(m_CriticalSection);
7582   Вызывает m_SendBufferList.AddTail(p_new_parent_send_buffer)
7585 Иначе
7587   Объявляет — CriticalSectionScope lock(m_CriticalSection);
7588   Вызывает m_SendBufferList.AddTail(p_send_buffer)
```

<a id="sym-1190353"></a>

## FramePro::FrameProTLS::AllocateSendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7593 · function

```
SendBuffer * FramePro::FrameProTLS::AllocateSendBuffer()
```

AST · строки 7593–7626

```
7595 Объявляет — CriticalSectionScope lock(m_CriticalSection);
7597 Объявляет — SendBuffer* p_send_buffer = NULL;
7599 Если (!m_SendBufferFreeList.IsEmpty())
7601   Записывает в p_send_buffer значение m_SendBufferFreeList.RemoveHead()
7603 Иначе
7605   Записывает в p_send_buffer значение New<SendBuffer>(mp_Allocator, mp_Allocator, m_SendBufferCapacity, this)
7606   Если (!p_send_buffer)
7607     Возвращает NULL
7609   Записывает в m_SendBufferMemorySize значение m_SendBufferMemorySize + m_SendBufferCapacity + sizeof(SendBuffer)
7612 Вызывает FRAMEPRO_ASSERT(!p_send_buffer->GetSize())
7613 Вызывает FRAMEPRO_ASSERT(!p_send_buffer->GetNext())
7615 Если (!p_send_buffer->GetBuffer())
7617   Если (!p_send_buffer->AllocateBuffer(m_SendBufferCapacity))
7618     Возвращает NULL
7620   Записывает в m_SendBufferMemorySize значение m_SendBufferMemorySize + m_SendBufferCapacity
7623 Вызывает p_send_buffer->SetCreationTime()
7625 Возвращает p_send_buffer
```

<a id="sym-1190354"></a>

## FramePro::FrameProTLS::CollectSendBuffers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7629 · function

```
void FramePro::FrameProTLS::CollectSendBuffers(List<SendBuffer> & list)
```

AST · строки 7629–7634

```
7631 Объявляет — CriticalSectionScope lock(m_CriticalSection);
7633 Вызывает list.MoveAppend(m_SendBufferList)
```

<a id="sym-1190355"></a>

## FramePro::FrameProTLS::GetConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7637 · function

```
ConditionalParentScope * FramePro::FrameProTLS::GetConditionalParentScope(const char * p_name)
```

AST · строки 7637–7651

```
7639 Вызывает FRAMEPRO_ASSERT(m_ConditionalParentScopeListCritSec.Locked())
7641 Объявляет — ConditionalParentScope* p_scope = m_ConditionalParentScopeList.GetHead();
7642 Цикл с условием — while (p_scope)
7644   Если (p_scope->mp_Name == p_name)
7645     Возвращает p_scope
7647   Записывает в p_scope значение p_scope->GetNext()
7650 Возвращает NULL
```

<a id="sym-1190356"></a>

## FramePro::FrameProTLS::CreateConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7654 · function

```
ConditionalParentScope * FramePro::FrameProTLS::CreateConditionalParentScope(const char * p_name)
```

AST · строки 7654–7665

```
7656 Вызывает FRAMEPRO_ASSERT(m_ConditionalParentScopeListCritSec.Locked())
7658 Объявляет — ConditionalParentScope* p_scope = New<ConditionalParentScope>(mp_Allocator, p_name);
7659 Если (!p_scope)
7660   Возвращает NULL
7662 Вызывает m_ConditionalParentScopeList.AddTail(p_scope)
7664 Возвращает p_scope
```

<a id="sym-1190357"></a>

## FramePro::FrameProTLS::PushConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7668 · function

```
void FramePro::FrameProTLS::PushConditionalParentScope(const char * p_name,int64 pre_duration,int64 post_duration)
```

AST · строки 7668–7696

```
7670 Объявляет — CriticalSectionScope lock(m_ConditionalParentScopeListCritSec);
7672 Вызывает FRAMEPRO_ASSERT(!mp_CurrentConditionalParentScope)
7674 Объявляет — ConditionalParentScope* p_scope = GetConditionalParentScope(p_name);
7675 Если (!p_scope)
7677   Записывает в p_scope значение CreateConditionalParentScope(p_name)
7678   Если (!p_scope)
7679     Завершает вызов без значения
7682 Вызывает FRAMEPRO_ASSERT(!p_scope->mp_SendBuffer)
7683 Записывает в p_scope->mp_SendBuffer значение AllocateSendBuffer()
7684 Если (!p_scope->mp_SendBuffer)
7685   Завершает вызов без значения
7687 Записывает в p_scope->m_PreDuration значение pre_duration
7688 Записывает в p_scope->m_PostDuration значение post_duration
7691 Объявляет — CriticalSectionScope send_buffer_lock(m_CurrentSendBufferCriticalSection);
7692 Вызывает p_scope->mp_SendBuffer->Swap(mp_CurrentSendBuffer, m_CurrentSendBufferSize, m_SendBufferCapacity)
7695 Записывает в mp_CurrentConditionalParentScope значение p_scope
```

<a id="sym-1190358"></a>

## FramePro::FrameProTLS::PopConditionalParentScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7699 · function

```
void FramePro::FrameProTLS::PopConditionalParentScope(bool add_children)
```

AST · строки 7699–7733

```
7701 Объявляет — CriticalSectionScope lock(m_ConditionalParentScopeListCritSec);
7703 Объявляет — ConditionalParentScope* p_scope = mp_CurrentConditionalParentScope;
7704 Записывает в mp_CurrentConditionalParentScope значение NULL
7706 Вызывает FRAMEPRO_ASSERT(p_scope)
7710 Объявляет — CriticalSectionScope send_buffer_lock(m_CurrentSendBufferCriticalSection);
7711 Вызывает p_scope->mp_SendBuffer->Swap(mp_CurrentSendBuffer, m_CurrentSendBufferSize, m_SendBufferCapacity)
7714 Вызывает p_scope->m_ChildSendBuffers.AddTail(p_scope->mp_SendBuffer)
7715 Записывает в p_scope->mp_SendBuffer значение NULL
7717 Если (add_children)
7719   Вызывает FRAMEPRO_GET_CLOCK_COUNT(p_scope->m_LastPopConditionalChildrenTime)
7722 Объявляет — int64 now;
7723 Вызывает FRAMEPRO_GET_CLOCK_COUNT(now)
7724 Объявляет — bool in_post_duration = now - p_scope->m_LastPopConditionalChildrenTime < (p_scope->m_PostDuration * m_ClockFrequency) / 1000000;
7726 Если (add_children || in_post_duration)
7729   Объявляет — CriticalSectionScope send_lock(m_CriticalSection);
7730   Вызывает m_SendBufferList.MoveAppend(p_scope->m_ChildSendBuffers)
```

<a id="sym-1190359"></a>

## FramePro::FrameProTLS::FlushConditionalChildSendBuffers

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7736 · function

```
void FramePro::FrameProTLS::FlushConditionalChildSendBuffers()
```

AST · строки 7736–7760

```
7738 Объявляет — CriticalSectionScope lock(m_ConditionalParentScopeListCritSec);
7740 Объявляет — int64 now;
7741 Вызывает FRAMEPRO_GET_CLOCK_COUNT(now)
7743 Объявляет — ConditionalParentScope* p_scope = m_ConditionalParentScopeList.GetHead();
7744 Цикл с условием — while (p_scope)
7746   Объявляет — int64 max_duration = (p_scope->m_PreDuration * m_ClockFrequency) / 1000000;
7749   Объявляет — SendBuffer* p_send_buffer = p_scope->m_ChildSendBuffers.GetHead();
7750   Цикл с условием — while(p_send_buffer && now - p_send_buffer->GetCreationTime() > max_duration)
7752     Вызывает p_scope->m_ChildSendBuffers.RemoveHead()
7753     Вызывает p_send_buffer->ClearSize()
7754     Вызывает AddEmptySendBuffer(p_send_buffer)
7755     Записывает в p_send_buffer значение p_scope->m_ChildSendBuffers.GetHead()
7758   Записывает в p_scope значение p_scope->GetNext()
```

<a id="sym-1190360"></a>

## FramePro::FrameProTLS::SendHiResTimersScope

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7765 · function

```
void FramePro::FrameProTLS::SendHiResTimersScope(int64 start_time,int64 end_time)
```

AST · строки 7765–7804

```
7767 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7769 Вызывает FRAMEPRO_ASSERT(m_FirstHiresTimerTime < end_time)
7771 Если (m_FirstHiresTimerTime < start_time)
7772   Завершает вызов без значения
7774 Объявляет — int count = m_HiResTimers.GetCount();
7775 Вызывает FRAMEPRO_ASSERT(count)
7777 Объявляет — int size_to_send = sizeof(HiResTimerScopePacket) + count * sizeof(HiResTimerScopePacket::HiResTimer);
7780 Если (m_SendStringsImmediately)
7782   Цикл — for(int i=0; i<count; ++i)
7783     Вызывает SendString(m_HiResTimers[i].mp_Name, PacketType::StringLiteralTimerNamePacket)
7787 Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7789 Объявляет — HiResTimerScopePacket* p_packet = (HiResTimerScopePacket*)AllocateSpaceInBuffer(size_to_send);
7790 Записывает в p_packet->m_PacketType значение PacketType::HiResTimerScopePacket
7791 Записывает в p_packet->m_StartTime значение start_time
7792 Записывает в p_packet->m_EndTime значение end_time
7793 Записывает в p_packet->m_Count значение count
7794 Записывает в p_packet->m_ThreadId значение m_ThreadId
7795 Записывает в p_packet->m_Padding значение 0
7797 Объявляет — HiResTimerScopePacket::HiResTimer* p_send_hires_timer = (HiResTimerScopePacket::HiResTimer*)(p_packet + 1);
7798 Вызывает memcpy(p_send_hires_timer, &m_HiResTimers[0], count * sizeof(HiResTimer))
7801 Вызывает m_HiResTimers.ClearNoFree()
7803 Записывает в m_FirstHiresTimerTime значение 0
```

<a id="sym-1190361"></a>

## FramePro::FrameProTLS::SetCustomTimeSpanStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7807 · function

```
void FramePro::FrameProTLS::SetCustomTimeSpanStat(StringId name,int64 value)
```

AST · строки 7807–7828

```
7809 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7811 Объявляет — int64 time;
7812 Вызывает FRAMEPRO_GET_CLOCK_COUNT(time)
7815 Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7817 Объявляет — TimeSpanCustomStatPacket* p_packet = (TimeSpanCustomStatPacket*)AllocateSpaceInBuffer(sizeof(TimeSpanCustomStatPacket));
7818 Записывает в p_packet->m_PacketType значение PacketType::TimeSpanCustomStatPacket
7819 Записывает в p_packet->m_ThreadId значение m_ThreadId
7820 Записывает в p_packet->m_ValueType значение CustomStatValueType::Int64
7821 Записывает в p_packet->m_Name значение name
7822 Записывает в p_packet->m_ValueInt64 значение value
7823 Записывает в p_packet->m_ValueDouble значение 0.0
7824 Записывает в p_packet->m_Time значение time
7827 Вызывает m_HiResTimers.ClearNoFree()
```

<a id="sym-1190362"></a>

## FramePro::FrameProTLS::SetCustomTimeSpanStat

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7831 · function

```
void FramePro::FrameProTLS::SetCustomTimeSpanStat(StringId name,double value)
```

AST · строки 7831–7852

```
7833 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7835 Объявляет — int64 time;
7836 Вызывает FRAMEPRO_GET_CLOCK_COUNT(time)
7839 Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7841 Объявляет — TimeSpanCustomStatPacket* p_packet = (TimeSpanCustomStatPacket*)AllocateSpaceInBuffer(sizeof(TimeSpanCustomStatPacket));
7842 Записывает в p_packet->m_PacketType значение PacketType::TimeSpanCustomStatPacket
7843 Записывает в p_packet->m_ThreadId значение m_ThreadId
7844 Записывает в p_packet->m_ValueType значение CustomStatValueType::Double
7845 Записывает в p_packet->m_Name значение name
7846 Записывает в p_packet->m_ValueInt64 значение 0
7847 Записывает в p_packet->m_ValueDouble значение value
7848 Записывает в p_packet->m_Time значение time
7851 Вызывает m_HiResTimers.ClearNoFree()
```

<a id="sym-1190363"></a>

## FramePro::FrameProTLS::SetCustomTimeSpanStatW

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7855 · function

```
void FramePro::FrameProTLS::SetCustomTimeSpanStatW(StringId name,int64 value)
```

AST · строки 7855–7876

```
7857 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7859 Объявляет — int64 time;
7860 Вызывает FRAMEPRO_GET_CLOCK_COUNT(time)
7863 Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7865 Объявляет — TimeSpanCustomStatPacket* p_packet = (TimeSpanCustomStatPacket*)AllocateSpaceInBuffer(sizeof(TimeSpanCustomStatPacket));
7866 Записывает в p_packet->m_PacketType значение PacketType::TimeSpanCustomStatPacketW
7867 Записывает в p_packet->m_ThreadId значение m_ThreadId
7868 Записывает в p_packet->m_ValueType значение CustomStatValueType::Int64
7869 Записывает в p_packet->m_Name значение name
7870 Записывает в p_packet->m_ValueInt64 значение value
7871 Записывает в p_packet->m_ValueDouble значение 0.0
7872 Записывает в p_packet->m_Time значение time
7875 Вызывает m_HiResTimers.ClearNoFree()
```

<a id="sym-1190364"></a>

## FramePro::FrameProTLS::SetCustomTimeSpanStatW

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7879 · function

```
void FramePro::FrameProTLS::SetCustomTimeSpanStatW(StringId name,double value)
```

AST · строки 7879–7900

```
7881 Вызывает FRAMEPRO_ASSERT(IsOnTLSThread())
7883 Объявляет — int64 time;
7884 Вызывает FRAMEPRO_GET_CLOCK_COUNT(time)
7887 Объявляет — CriticalSectionScope lock(m_CurrentSendBufferCriticalSection);
7889 Объявляет — TimeSpanCustomStatPacket* p_packet = (TimeSpanCustomStatPacket*)AllocateSpaceInBuffer(sizeof(TimeSpanCustomStatPacket));
7890 Записывает в p_packet->m_PacketType значение PacketType::TimeSpanCustomStatPacketW
7891 Записывает в p_packet->m_ThreadId значение m_ThreadId
7892 Записывает в p_packet->m_ValueType значение CustomStatValueType::Double
7893 Записывает в p_packet->m_Name значение name
7894 Записывает в p_packet->m_ValueInt64 значение 0
7895 Записывает в p_packet->m_ValueDouble значение value
7896 Записывает в p_packet->m_Time значение time
7899 Вызывает m_HiResTimers.ClearNoFree()
```

<a id="sym-1190365"></a>

## FramePro::FrameProTLS::HaveSentCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7903 · function

```
bool FramePro::FrameProTLS::HaveSentCustomStatInfo(StringId name)
```

AST · строки 7903–7907

```
7905 Объявляет — int name_index = (int)name;
7906 Возвращает name_index < m_InitialisedCustomStats.GetCount() && m_InitialisedCustomStats[name_index]
```

<a id="sym-1190366"></a>

## FramePro::FrameProTLS::SetHaveSentCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7910 · function

```
void FramePro::FrameProTLS::SetHaveSentCustomStatInfo(StringId name)
```

AST · строки 7910–7925

```
7912 Объявляет — int name_index = (int)name;
7914 Объявляет — int old_count = m_InitialisedCustomStats.GetCount();
7915 Если (old_count <= name_index)
7917   Объявляет — int new_count = name_index + 1;
7919   Если (!m_InitialisedCustomStats.Resize(new_count))
7920     Завершает вызов без значения
7922   Вызывает memset(&m_InitialisedCustomStats[old_count], 0, (new_count - old_count) * sizeof(bool))
7924 Записывает в m_InitialisedCustomStats[name_index] значение true
```

<a id="sym-1190367"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7928 · function

```
void FramePro::FrameProTLS::SetCustomStatInfo(const char * p_name,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 7928–7942

```
7930 Объявляет — StringId name = RegisterString(p_name);
7932 Если (!HaveSentCustomStatInfo(name))
7934   Вызывает SendCustomStatGraphPacket(name, RegisterString(p_graph))
7935   Вызывает SendCustomStatUnitPacket(name, RegisterString(p_unit))
7937   Если (colour)
7938     Вызывает SendCustomStatColourPacket(name, colour)
7940   Вызывает SetHaveSentCustomStatInfo(name)
```

<a id="sym-1190368"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7945 · function

```
void FramePro::FrameProTLS::SetCustomStatInfo(const wchar_t * p_name,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 7945–7959

```
7947 Объявляет — StringId name = RegisterString(p_name);
7949 Если (!HaveSentCustomStatInfo(name))
7951   Вызывает SendCustomStatGraphPacket(name, RegisterString(p_graph))
7952   Вызывает SendCustomStatUnitPacket(name, RegisterString(p_unit))
7954   Если (colour)
7955     Вызывает SendCustomStatColourPacket(name, colour)
7957   Вызывает SetHaveSentCustomStatInfo(name)
```

<a id="sym-1190369"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7962 · function

```
void FramePro::FrameProTLS::SetCustomStatInfo(StringId name,const char * p_graph,const char * p_unit,uint colour)
```

AST · строки 7962–7974

```
7964 Если (!HaveSentCustomStatInfo(name))
7966   Вызывает SendCustomStatGraphPacket(name, RegisterString(p_graph))
7967   Вызывает SendCustomStatUnitPacket(name, RegisterString(p_unit))
7969   Если (colour)
7970     Вызывает SendCustomStatColourPacket(name, colour)
7972   Вызывает SetHaveSentCustomStatInfo(name)
```

<a id="sym-1190370"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7977 · function

```
void FramePro::FrameProTLS::SetCustomStatInfo(StringId name,const wchar_t * p_graph,const wchar_t * p_unit,uint colour)
```

AST · строки 7977–7989

```
7979 Если (!HaveSentCustomStatInfo(name))
7981   Вызывает SendCustomStatGraphPacket(name, RegisterString(p_graph))
7982   Вызывает SendCustomStatUnitPacket(name, RegisterString(p_unit))
7984   Если (colour)
7985     Вызывает SendCustomStatColourPacket(name, colour)
7987   Вызывает SetHaveSentCustomStatInfo(name)
```

<a id="sym-1190371"></a>

## FramePro::FrameProTLS::SetCustomStatInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 7992 · function

```
void FramePro::FrameProTLS::SetCustomStatInfo(StringId name,StringId graph,StringId unit,uint colour)
```

AST · строки 7992–8004

```
7994 Если (!HaveSentCustomStatInfo(name))
7996   Вызывает SendCustomStatGraphPacket(name, graph)
7997   Вызывает SendCustomStatUnitPacket(name, unit)
7999   Если (colour)
8000     Вызывает SendCustomStatColourPacket(name, colour)
8002   Вызывает SetHaveSentCustomStatInfo(name)
```

<a id="sym-1190372"></a>

## FramePro::FrameProTLS::GetCallstack

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8008 · function

```
CallstackResult FramePro::FrameProTLS::GetCallstack()
```

Возвращает результат m_StackTrace.Capture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8008–8011

```
8010 Возвращает m_StackTrace.Capture()
```

<a id="sym-1190373"></a>

## FramePro::FrameProTLS::GetAndClearCurrentCallstackId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8015 · function

```
int FramePro::FrameProTLS::GetAndClearCurrentCallstackId(int64 start_time,int64 end_time)
```

AST · строки 8015–8031

```
8017 Если (m_CurrentCallstackId == -1)
8018   Возвращает -1
8020 Объявляет — int64 callstack_time = m_CurrentCallstackIdTime;
8022 Если (callstack_time >= start_time && callstack_time < end_time)
8024   Объявляет — int callstack_id = m_CurrentCallstackId;
8025   Записывает в m_CurrentCallstackIdTime значение 0
8026   Записывает в m_CurrentCallstackId значение -1
8027   Возвращает callstack_id
8030 Возвращает -1
```

<a id="sym-1190374"></a>

## FramePro::FrameProTLS::SetCurrentCallstackId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8034 · function

```
void FramePro::FrameProTLS::SetCurrentCallstackId(int id)
```

AST · строки 8034–8038

```
8036 Записывает в m_CurrentCallstackId значение id
8037 Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_CurrentCallstackIdTime)
```

<a id="sym-1190375"></a>

## FramePro::IncrementingBlockAllocator::IncrementingBlockAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8056 · function

```
FramePro::IncrementingBlockAllocator::IncrementingBlockAllocator(Allocator * p_allocator)
```

AST · строки 8056–8062

```
8057 Инициализирует — : mp_Allocator(p_allocator), mp_BlockList(NULL), m_CurrentBlockSize(m_MemoryBlockSize), m_MemorySize(0)
8061 Пустое тело функции.
```

<a id="sym-1190376"></a>

## FramePro::IncrementingBlockAllocator::~IncrementingBlockAllocator

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8065 · function

```
FramePro::IncrementingBlockAllocator::~IncrementingBlockAllocator()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8065–8068

```
8067 Вызывает Clear()
```

<a id="sym-1190377"></a>

## FramePro::IncrementingBlockAllocator::Clear

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8071 · function

```
void FramePro::IncrementingBlockAllocator::Clear()
```

AST · строки 8071–8084

```
8073 Объявляет — Block* p_block = mp_BlockList;
8074 Цикл с условием — while(p_block)
8076   Объявляет — Block* p_next = p_block->mp_Next;
8077   Вызывает mp_Allocator->Free(p_block)
8078   Записывает в p_block значение p_next
8081 Записывает в mp_BlockList значение NULL
8082 Записывает в m_CurrentBlockSize значение m_MemoryBlockSize
8083 Записывает в m_MemorySize значение 0
```

<a id="sym-1190378"></a>

## FramePro::IncrementingBlockAllocator::Alloc

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8087 · function

```
void * FramePro::IncrementingBlockAllocator::Alloc(size_t size)
```

AST · строки 8087–8098

```
8089 Если (m_CurrentBlockSize + size > m_MemoryBlockSize)
8091   Если (!AllocateBlock())
8092     Возвращает NULL
8095 Объявляет — void* p_mem = mp_BlockList->m_Memory + m_CurrentBlockSize;
8096 Обновляет m_CurrentBlockSize операцией += с size
8097 Возвращает p_mem
```

<a id="sym-1190379"></a>

## FramePro::IncrementingBlockAllocator::AllocateBlock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8101 · function

```
bool FramePro::IncrementingBlockAllocator::AllocateBlock()
```

AST · строки 8101–8114

```
8103 Объявляет — Block* p_block = (Block*)mp_Allocator->Alloc(sizeof(Block));
8104 Если (!p_block)
8105   Возвращает false
8107 Записывает в p_block->mp_Next значение mp_BlockList
8108 Записывает в mp_BlockList значение p_block
8109 Записывает в m_CurrentBlockSize значение 0
8111 Обновляет m_MemorySize операцией += с m_BlockSize
8113 Возвращает true
```

<a id="sym-1190380"></a>

## FramePro::PointerSet::PointerSet

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8130 · function

```
FramePro::PointerSet::PointerSet(Allocator * p_allocator)
```

AST · строки 8130–8139

```
8131 Инициализирует — : mp_Data((const void**)p_allocator->Alloc(g_InitialCapacity*sizeof(const void*))), m_CapacityMask(g_InitialCapacity-1), m_Count(0), m_Capacity(g_InitialCapacity), mp_Allocator(p_allocator)
8137 Если (mp_Data)
8138   Вызывает memset(mp_Data, 0, g_InitialCapacity*sizeof(const void*))
```

<a id="sym-1190381"></a>

## FramePro::PointerSet::~PointerSet

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8142 · function

```
FramePro::PointerSet::~PointerSet()
```

Передаёт управление mp_Allocator->Free с аргументами mp_Data. Сам вызов записан как отдельная инструкция.

AST · строки 8142–8145

```
8144 Вызывает mp_Allocator->Free(mp_Data)
```

<a id="sym-1190382"></a>

## FramePro::PointerSet::Grow

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8148 · function

```
bool FramePro::PointerSet::Grow()
```

AST · строки 8148–8181

```
8150 Объявляет — int old_capacity = m_Capacity;
8151 Объявляет — const void** p_old_data = mp_Data;
8154 Записывает в m_Capacity значение m_Capacity ? 2*m_Capacity : 32
8155 Вызывает FRAMEPRO_ASSERT(m_Capacity < (int)(INT_MAX/sizeof(void*)))
8157 Записывает в m_CapacityMask значение m_Capacity - 1
8158 Объявляет — size_t alloc_size = m_Capacity * sizeof(const void*);
8159 Записывает в mp_Data значение (const void**)mp_Allocator->Alloc(alloc_size)
8160 Если (!mp_Data)
8161   Возвращает false
8163 Объявляет — int size = m_Capacity * sizeof(void*);
8164 Вызывает memset(mp_Data, 0, size)
8167 Записывает в m_Count значение 0
8168 Цикл — for(int i=0; i<old_capacity; ++i)
8170   Объявляет — const void* p = p_old_data[i];
8171   Если (p)
8172     Вызывает Add(p)
8176 Вызывает mp_Allocator->Free(p_old_data)
8178 Обновляет alloc_size операцией -= с old_capacity * sizeof(const void*)
8180 Возвращает true
```

<a id="sym-1190383"></a>

## FramePro::PointerSet::AddInternal

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8185 · function

```
bool FramePro::PointerSet::AddInternal(const void * p,int64 hash,int index)
```

AST · строки 8185–8209

```
8187 Если (m_Count >= m_Capacity/4)
8189   Если (!Grow())
8190     Возвращает false
8192   Записывает в index значение hash & m_CapacityMask
8195 Объявляет — const void* p_existing = mp_Data[index];
8196 Цикл с условием — while(p_existing)
8198   Если (p_existing == p)
8199     Возвращает false
8200   Записывает в index значение (index + 1) & m_CapacityMask
8201   Записывает в p_existing значение mp_Data[index]
8204 Записывает в mp_Data[index] значение p
8206 Операция — ++m_Count
8208 Возвращает true
```

<a id="sym-1190384"></a>

## FramePro::SendBuffer::SendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8222 · function

```
FramePro::SendBuffer::SendBuffer(Allocator * p_allocator,int capacity,FrameProTLS * p_owner)
```

AST · строки 8222–8234

```
8223 Инициализирует — : mp_Buffer(NULL), m_Size(0), m_Capacity(0), mp_Next(NULL), mp_Allocator(p_allocator), mp_Owner(p_owner), m_CreationTime(0)
8231 Вызывает SetCreationTime()
8233 Вызывает AllocateBuffer(capacity)
```

<a id="sym-1190385"></a>

## FramePro::SendBuffer::~SendBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8237 · function

```
FramePro::SendBuffer::~SendBuffer()
```

Передаёт управление ClearBuffer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8237–8240

```
8239 Вызывает ClearBuffer()
```

<a id="sym-1190386"></a>

## FramePro::SendBuffer::AllocateBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8243 · function

```
bool FramePro::SendBuffer::AllocateBuffer(int capacity)
```

AST · строки 8243–8254

```
8245 Вызывает FRAMEPRO_ASSERT(!mp_Buffer)
8247 Записывает в mp_Buffer значение mp_Allocator->Alloc(capacity)
8248 Если (!mp_Buffer)
8249   Возвращает false
8251 Записывает в m_Capacity значение capacity
8253 Возвращает true
```

<a id="sym-1190387"></a>

## FramePro::SendBuffer::ClearBuffer

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8257 · function

```
void FramePro::SendBuffer::ClearBuffer()
```

AST · строки 8257–8267

```
8259 Если (mp_Buffer)
8261   Вызывает mp_Allocator->Free(mp_Buffer)
8262   Записывает в mp_Buffer значение NULL
8265 Записывает в m_Size значение 0
8266 Записывает в m_Capacity значение 0
```

<a id="sym-1190388"></a>

## FramePro::SendBuffer::SetCreationTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8270 · function

```
void FramePro::SendBuffer::SetCreationTime()
```

Передаёт управление FRAMEPRO_GET_CLOCK_COUNT с аргументами m_CreationTime. Сам вызов записан как отдельная инструкция.

AST · строки 8270–8273

```
8272 Вызывает FRAMEPRO_GET_CLOCK_COUNT(m_CreationTime)
```

<a id="sym-1190389"></a>

## FramePro::Socket::Socket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8289 · function

```
FramePro::Socket::Socket()
```

AST · строки 8289–8293

```
8290 Инициализирует — : m_Listening(false)
8292 Вызывает Platform::CreateSocket(m_OSSocketMem, sizeof(m_OSSocketMem))
```

<a id="sym-1190390"></a>

## FramePro::Socket::~Socket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8296 · function

```
FramePro::Socket::~Socket()
```

Передаёт управление Platform::UninitialiseSocketSystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8296–8299

```
8298 Вызывает Platform::UninitialiseSocketSystem()
```

<a id="sym-1190391"></a>

## FramePro::Socket::Disconnect

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8302 · function

```
void FramePro::Socket::Disconnect()
```

Передаёт управление Platform::DisconnectSocket с аргументами m_OSSocketMem, m_Listening. Сам вызов записан как отдельная инструкция.

AST · строки 8302–8305

```
8304 Вызывает Platform::DisconnectSocket(m_OSSocketMem, m_Listening)
```

<a id="sym-1190392"></a>

## FramePro::Socket::StartListening

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8308 · function

```
bool FramePro::Socket::StartListening()
```

AST · строки 8308–8321

```
8310 Вызывает FRAMEPRO_ASSERT(IsValid())
8312 Если (!Platform::StartSocketListening(m_OSSocketMem))
8314   Вызывает Platform::HandleSocketError()
8315   Возвращает false
8318 Записывает в m_Listening значение true
8320 Возвращает true
```

<a id="sym-1190393"></a>

## FramePro::Socket::Bind

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8324 · function

```
bool FramePro::Socket::Bind(const char * p_port)
```

AST · строки 8324–8332

```
8326 Вызывает FRAMEPRO_ASSERT(!IsValid())
8328 Если (!Platform::InitialiseSocketSystem())
8329   Возвращает false
8331 Возвращает Platform::BindSocket(m_OSSocketMem, p_port)
```

<a id="sym-1190394"></a>

## FramePro::Socket::Accept

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8335 · function

```
bool FramePro::Socket::Accept(Socket & client_socket)
```

AST · строки 8335–8339

```
8337 Вызывает FRAMEPRO_ASSERT(!client_socket.IsValid())
8338 Возвращает Platform::AcceptSocket(m_OSSocketMem, client_socket.m_OSSocketMem)
```

<a id="sym-1190395"></a>

## FramePro::Socket::Send

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8342 · function

```
bool FramePro::Socket::Send(const void * p_buffer,size_t size)
```

AST · строки 8342–8361

```
8344 Вызывает FRAMEPRO_ASSERT(size >= 0 && size <= INT_MAX)
8346 Объявляет — int bytes_to_send = (int)size;
8347 Цикл с условием — while(bytes_to_send != 0)
8349   Объявляет — int bytes_sent = 0;
8350   Если (!Platform::SocketSend(m_OSSocketMem, p_buffer, bytes_to_send, bytes_sent))
8352     Вызывает Platform::HandleSocketError()
8353     Вызывает Disconnect()
8354     Возвращает false
8356   Записывает в p_buffer значение (char*)p_buffer + bytes_sent
8357   Обновляет bytes_to_send операцией -= с bytes_sent
8360 Возвращает true
```

<a id="sym-1190396"></a>

## FramePro::Socket::Receive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8364 · function

```
int FramePro::Socket::Receive(void * p_buffer,int size)
```

AST · строки 8364–8394

```
8366 Объявляет — int total_bytes_received = 0;
8368 Цикл с условием — while(size)
8370   Объявляет — int bytes_received = 0;
8371   Объявляет — bool result = Platform::SocketReceive(m_OSSocketMem, (char*)p_buffer, size, bytes_received);
8373   Если (!result)
8375     Вызывает Platform::HandleSocketError()
8376     Вызывает Disconnect()
8377     Возвращает total_bytes_received
8379   Иначе
8379     Если (bytes_received == 0)
8381       Вызывает Disconnect()
8382       Возвращает bytes_received
8385   Обновляет total_bytes_received операцией += с bytes_received
8387   Обновляет size операцией -= с bytes_received
8388   Вызывает FRAMEPRO_ASSERT(size >= 0)
8390   Записывает в p_buffer значение (char*)p_buffer + bytes_received
8393 Возвращает total_bytes_received
```

<a id="sym-1190397"></a>

## FramePro::Socket::IsValid

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8397 · function

```
bool FramePro::Socket::IsValid() const
```

Возвращает результат Platform::IsSocketValid с аргументами m_OSSocketMem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8397–8400

```
8399 Возвращает Platform::IsSocketValid(m_OSSocketMem)
```

<a id="sym-1190398"></a>

## FramePro::Thread::Thread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8416 · function

```
FramePro::Thread::Thread()
```

AST · строки 8416–8421

```
8417 Инициализирует — : m_Created(false), m_Alive(false), m_ThreadTerminatedEvent(false, false)
8420 Пустое тело функции.
```

<a id="sym-1190399"></a>

## FramePro::Thread::~Thread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8424 · function

```
FramePro::Thread::~Thread()
```

AST · строки 8424–8428

```
8426 Если (m_Created)
8427   Вызывает Platform::DestroyThread(m_OSThread)
```

<a id="sym-1190400"></a>

## FramePro::Thread::CreateThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8431 · function

```
bool FramePro::Thread::CreateThread(FramePro::ThreadMain p_thread_main,void * p_param,Allocator * p_allocator)
```

AST · строки 8431–8443

```
8433 Если (m_Created)
8434   Вызывает Platform::DestroyThread(m_OSThread)
8436 Записывает в mp_ThreadMain значение p_thread_main
8437 Записывает в mp_Param значение p_param
8439 Если (Platform::CreateThread(m_OSThread, sizeof(m_OSThread), ThreadMain, this, p_allocator))
8440   Записывает в m_Created значение true
8442 Возвращает m_Created
```

<a id="sym-1190401"></a>

## FramePro::Thread::ThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8446 · function

```
int FramePro::Thread::ThreadMain(void * p_context)
```

AST · строки 8446–8454

```
8448 Объявляет — Thread* p_thread = (Thread*)p_context;
8449 Записывает в p_thread->m_Alive значение true
8450 Объявляет — unsigned long ret = (unsigned long)p_thread->mp_ThreadMain(p_thread->mp_Param);
8451 Записывает в p_thread->m_Alive значение false
8452 Вызывает p_thread->m_ThreadTerminatedEvent.Set()
8453 Возвращает ret
```

<a id="sym-1190402"></a>

## FramePro::Thread::SetPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8457 · function

```
void FramePro::Thread::SetPriority(int priority)
```

Передаёт управление Platform::SetThreadPriority с аргументами m_OSThread, priority. Сам вызов записан как отдельная инструкция.

AST · строки 8457–8460

```
8459 Вызывает Platform::SetThreadPriority(m_OSThread, priority)
```

<a id="sym-1190403"></a>

## FramePro::Thread::SetAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8463 · function

```
void FramePro::Thread::SetAffinity(int affinity)
```

Передаёт управление Platform::SetThreadAffinity с аргументами m_OSThread, affinity. Сам вызов записан как отдельная инструкция.

AST · строки 8463–8466

```
8465 Вызывает Platform::SetThreadAffinity(m_OSThread, affinity)
```

<a id="sym-1190404"></a>

## FramePro::Thread::WaitForThreadToTerminate

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8469 · function

```
void FramePro::Thread::WaitForThreadToTerminate(int timeout)
```

AST · строки 8469–8473

```
8471 Если (m_Created)
8472   Вызывает m_ThreadTerminatedEvent.Wait(timeout)
```

<a id="sym-1190405"></a>

## FramePro::EnumModulesLinux::EnumerateModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8494 · prototype

```
void FramePro::EnumModulesLinux::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190409)

<a id="sym-1190406"></a>

## FramePro::BaseAddressLookupFunction

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8529 · function

```
void FramePro::BaseAddressLookupFunction()
```

AST · строки 8529–8531

```
8530 Пустое тело функции.
```

<a id="sym-1190407"></a>

## FramePro::EnumerateLoadedModulesCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8544 · function

```
void FramePro::EnumerateLoadedModulesCallback(int64 module_base,const char * p_module_name,bool use_lookup_function_for_base_address,ModuleCallbackContext * p_context)
```

AST · строки 8544–8572

```
8550 Объявляет — ModulePacket* p_module_packet = (ModulePacket*)p_context->mp_Allocator->Alloc(sizeof(ModulePacket));
8551 Если (!p_module_packet)
8552   Завершает вызов без значения
8554 Вызывает memset(p_module_packet, 0, sizeof(ModulePacket))
8555 Записывает в p_module_packet->m_PacketType значение PacketType::ModulePacket
8557 Записывает в p_module_packet->m_ModuleBase значение module_base
8559 Объявляет — size_t module_name_length = strlen(p_module_name) + 1;
8560 Вызывает FRAMEPRO_ASSERT(sizeof(p_module_packet->m_ModuleName) >= module_name_length)
8561 Вызывает memcpy(p_module_packet->m_ModuleName, p_module_name, module_name_length)
8563 Объявляет — const char* p_last_slash = strrchr(p_module_name, '/');
8564 Записывает в p_last_slash значение p_last_slash ? p_last_slash + 1 : p_module_name
8565 Объявляет — char filename[FRAMEPRO_MAX_PATH];
8566 Вызывает sprintf(filename, "%s.sym_txt", p_last_slash)
8567 Вызывает memcpy(p_module_packet->m_SymbolFilename, filename, strlen(filename) + 1)
8569 Записывает в p_module_packet->m_UseLookupFunctionForBaseAddress значение use_lookup_function_for_base_address ? 1 : 0
8571 Вызывает p_context->mp_ModulePackets->Add(p_module_packet)
```

<a id="sym-1190408"></a>

## FramePro::EnumerateLoadedModulesCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8575 · function

```
int FramePro::EnumerateLoadedModulesCallback(struct dl_phdr_info * info,size_t size,void * data)
```

AST · строки 8575–8619

```
8577 Объявляет — ModuleCallbackContext* p_context = (ModuleCallbackContext*)data;
8579 Объявляет — int64 module_base = 0;
8580 Цикл — for (int j = 0; j < info->dlpi_phnum; j++)
8582   Если (info->dlpi_phdr[j].p_type == PT_LOAD)
8584     Записывает в module_base значение info->dlpi_addr + info->dlpi_phdr[j].p_vaddr
8585     Выходит из ближайшего цикла или switch — break;
8589 Объявляет — static bool first = true;
8590 Если (first)
8592   Записывает в first значение false
8594   Записывает в module_base значение (int64)BaseAddressLookupFunction
8597   Объявляет — char arg1[20];
8598   Объявляет — char char_filename[FRAMEPRO_MAX_PATH];
8599   Вызывает sprintf(arg1, "/proc/%d/exe", getpid())
8600   Вызывает memset(char_filename, 0, FRAMEPRO_MAX_PATH)
8601   Вызывает readlink(arg1, char_filename, FRAMEPRO_MAX_PATH - 1)
8603   Вызывает EnumerateLoadedModulesCallback( module_base, char_filename, true, p_context)
8609 Иначе
8611   Вызывает EnumerateLoadedModulesCallback( module_base, info->dlpi_name, false, p_context)
8618 Возвращает 0
```

<a id="sym-1190409"></a>

## FramePro::EnumModulesLinux::EnumerateModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8623 · function

```
void FramePro::EnumModulesLinux::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

AST · строки 8623–8671

```
8626 Ветка препроцессора — #if FRAMEPRO_ENUMERATE_ALL_MODULES
8627   Объявляет — ModuleCallbackContext* p_context = (ModuleCallbackContext*)p_allocator->Alloc(sizeof(ModuleCallbackContext));
8628   Если (!p_context)
8629     Завершает вызов без значения
8631   Записывает в p_context->mp_ModulePackets значение &module_packets
8632   Записывает в p_context->mp_Allocator значение p_allocator
8634   Вызывает dl_iterate_phdr(EnumerateLoadedModulesCallback, p_context)
8636   Вызывает Delete(p_allocator, p_context)
8639 Если (!module_packets.GetCount())
8644   Объявляет — ModulePacket* p_module_packet = (ModulePacket*)p_allocator->Alloc(sizeof(ModulePacket));
8645   Если (!p_module_packet)
8646     Завершает вызов без значения
8648   Вызывает memset(p_module_packet, 0, sizeof(ModulePacket))
8650   Записывает в p_module_packet->m_PacketType значение PacketType::ModulePacket
8651   Записывает в p_module_packet->m_UseLookupFunctionForBaseAddress значение 0
8653   Записывает в p_module_packet->m_UseLookupFunctionForBaseAddress значение 1
8655   Записывает в p_module_packet->m_ModuleBase значение (int64)BaseAddressLookupFunction
8658   Объявляет — char arg1[20];
8659   Вызывает sprintf(arg1, "/proc/%d/exe", getpid())
8660   Вызывает memset(p_module_packet->m_ModuleName, 0, FRAMEPRO_MAX_PATH)
8661   Вызывает readlink(arg1, p_module_packet->m_ModuleName, FRAMEPRO_MAX_PATH - 1)
8663   Объявляет — const char* p_last_slash = strrchr(p_module_packet->m_ModuleName, '/');
8664   Записывает в p_last_slash значение p_last_slash ? p_last_slash + 1 : p_module_packet->m_ModuleName
8665   Объявляет — char filename[FRAMEPRO_MAX_PATH];
8666   Вызывает sprintf(filename, "%s.sym_txt", p_last_slash)
8667   Вызывает memcpy(p_module_packet->m_SymbolFilename, filename, strlen(filename) + 1)
8669   Вызывает module_packets.Add(p_module_packet)
```

<a id="sym-1190410"></a>

## FramePro::EnumModulesWindows::EnumerateModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8698 · prototype

```
void FramePro::EnumModulesWindows::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190414)

<a id="sym-1190411"></a>

## FramePro::GetExtraModuleInfo

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8778 · function

```
void FramePro::GetExtraModuleInfo(int64 ModuleBase,ModulePacket * p_module_packet)
```

AST · строки 8778–8824

```
8780 Объявляет — IMAGE_DOS_HEADER* p_dos_header = (IMAGE_DOS_HEADER*)ModuleBase;
8781 Объявляет — IMAGE_NT_HEADERS* p_nt_header = (IMAGE_NT_HEADERS*)((char*)ModuleBase + p_dos_header->e_lfanew);
8782 Объявляет — IMAGE_OPTIONAL_HEADER& optional_header = p_nt_header->OptionalHeader;
8783 Объявляет — IMAGE_DATA_DIRECTORY& image_data_directory = optional_header.DataDirectory[IMAGE_DIRECTORY_ENTRY_DEBUG];
8784 Объявляет — IMAGE_DEBUG_DIRECTORY* p_debug_info_array = (IMAGE_DEBUG_DIRECTORY*)(ModuleBase + image_data_directory.VirtualAddress);
8785 Объявляет — int count = image_data_directory.Size / sizeof(IMAGE_DEBUG_DIRECTORY);
8786 Цикл — for(int i=0; i<count; ++i)
8788   Если (p_debug_info_array[i].Type == IMAGE_DEBUG_TYPE_CODEVIEW)
8790     Объявляет — char* p_cv_data = (char*)(ModuleBase + p_debug_info_array[i].AddressOfRawData);
8791     Если (strncmp(p_cv_data, "RSDS", 4) == 0)
8793       Объявляет — CV_INFO_PDB70* p_cv_info = (CV_INFO_PDB70*)p_cv_data;
8795       Записывает в p_module_packet->m_PacketType значение PacketType::ModulePacket
8796       Записывает в p_module_packet->m_Age значение p_cv_info->Age
8798       Операция — static_assert(sizeof(p_module_packet->m_Sig) == sizeof(p_cv_info->Signature), "sig size wrong");
8799       Вызывает memcpy(p_module_packet->m_Sig, &p_cv_info->Signature, sizeof(p_cv_info->Signature))
8801       Вызывает FRAMEPRO_ASSERT(strlen(p_cv_info->PdbFileName) < sizeof(p_module_packet->m_SymbolFilename))
8802       Вызывает memcpy(p_module_packet->m_SymbolFilename, p_cv_info->PdbFileName, strlen(p_cv_info->PdbFileName) + 1)
8804       Завершает вызов без значения
8806     Иначе
8806       Если (strncmp(p_cv_data, "NB10", 4) == 0)
8808         Объявляет — CV_INFO_PDB20* p_cv_info = (CV_INFO_PDB20*)p_cv_data;
8810         Записывает в p_module_packet->m_PacketType значение PacketType::ModulePacket
8811         Записывает в p_module_packet->m_Age значение p_cv_info->Age
8813         Вызывает memset(p_module_packet->m_Sig, 0, sizeof(p_module_packet->m_Sig))
8814         Операция — static_assert(sizeof(p_cv_info->Signature) <= sizeof(p_module_packet->m_Sig), "sig size wrong");
8815         Вызывает memcpy(p_module_packet->m_Sig, &p_cv_info->Signature, sizeof(p_cv_info->Signature))
8817         Вызывает FRAMEPRO_ASSERT(sizeof(p_module_packet->m_SymbolFilename) >= strlen(p_cv_info->PdbFileName) + 1)
8818         Вызывает memcpy(p_module_packet->m_SymbolFilename, p_cv_info->PdbFileName, strlen(p_cv_info->PdbFileName) + 1)
8820         Завершает вызов без значения
```

<a id="sym-1190412"></a>

## FramePro::EnumerateLoadedModulesCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8827 · function

```
void FramePro::EnumerateLoadedModulesCallback(int64 module_base,const char * p_module_name,bool use_lookup_function_for_base_address,ModuleCallbackContext * p_context)
```

AST · строки 8827–8852

```
8833 Объявляет — ModulePacket* p_module_packet = (ModulePacket*)p_context->mp_Allocator->Alloc(sizeof(ModulePacket));
8834 Если (!p_module_packet)
8835   Завершает вызов без значения
8837 Вызывает memset(p_module_packet, 0, sizeof(ModulePacket))
8838 Записывает в p_module_packet->m_PacketType значение PacketType::ModulePacket
8840 Записывает в p_module_packet->m_ModuleBase значение module_base
8842 Объявляет — size_t module_name_length = strlen(p_module_name) + 1;
8843 Вызывает FRAMEPRO_ASSERT(sizeof(p_module_packet->m_ModuleName) >= module_name_length)
8844 Вызывает memcpy(p_module_packet->m_ModuleName, p_module_name, module_name_length)
8846 Записывает в p_module_packet->m_UseLookupFunctionForBaseAddress значение use_lookup_function_for_base_address ? 1 : 0
8848 Вызывает GetExtraModuleInfo(module_base, p_module_packet)
8850 Если (!p_context->mp_ModulePackets->Add(p_module_packet))
8851   Завершает вызов без значения
```

<a id="sym-1190413"></a>

## FramePro::EnumerateLoadedModulesCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8856 · function

```
BOOL CALLBACK FramePro::EnumerateLoadedModulesCallback(__in PCSTR ModuleName,__in DWORD64 ModuleBase,__in ULONG,__in_opt PVOID UserContext)
```

AST · строки 8856–8866

```
8861 Объявляет — ModuleCallbackContext* p_context = (ModuleCallbackContext*)UserContext;
8863 Вызывает EnumerateLoadedModulesCallback(ModuleBase, ModuleName, false, p_context)
8865 Возвращает true
```

<a id="sym-1190414"></a>

## FramePro::EnumModulesWindows::EnumerateModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 8870 · function

```
void FramePro::EnumModulesWindows::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

AST · строки 8870–8919

```
8873 Ветка препроцессора — #if FRAMEPRO_ENUMERATE_ALL_MODULES
8874   Объявляет — ModuleCallbackContext* p_context = (ModuleCallbackContext*)p_allocator->Alloc(sizeof(ModuleCallbackContext));
8875   Если (!p_context)
8876     Завершает вызов без значения
8878   Записывает в p_context->mp_ModulePackets значение &module_packets
8879   Записывает в p_context->mp_Allocator значение p_allocator
8881   Вызывает EnumerateLoadedModules64(GetCurrentProcess(), EnumerateLoadedModulesCallback, p_context)
8883   Вызывает Delete(p_allocator, p_context)
8886 Если (!module_packets.GetCount())
8891   Объявляет — ModulePacket* p_module_packet = (ModulePacket*)p_allocator->Alloc(sizeof(ModulePacket));
8892   Если (!p_module_packet)
8893     Завершает вызов без значения
8895   Вызывает memset(p_module_packet, 0, sizeof(ModulePacket))
8897   Записывает в p_module_packet->m_PacketType значение PacketType::ModulePacket
8898   Записывает в p_module_packet->m_UseLookupFunctionForBaseAddress значение 0
8900   Объявляет — static int module = 0;
8901   Объявляет — HMODULE module_handle = 0;
8902   Вызывает GetModuleHandleEx(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, (LPCTSTR)&module, &module_handle)
8904   Записывает в p_module_packet->m_ModuleBase значение (int64)module_handle
8906   Объявляет — FRAMEPRO_TCHAR tchar_filename[FRAMEPRO_MAX_PATH] = { 0 };
8907   Вызывает GetModuleFileName(NULL, tchar_filename, FRAMEPRO_MAX_PATH)
8909   Ветка препроцессора — #ifdef UNICODE
8910     Объявляет — size_t chars_converted = 0;
8911     Вызывает wcstombs_s(&chars_converted, p_module_packet->m_ModuleName, tchar_filename, FRAMEPRO_MAX_PATH)
8912     Ветка препроцессора — #else
8913       Вызывает strcpy_s(p_module_packet->m_ModuleName, tchar_filename)
8916   Если (!module_packets.Add(p_module_packet))
8917     Завершает вызов без значения
```

<a id="sym-1190415"></a>

## FramePro::GenericPlatform::DebugWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9002 · function

```
void FramePro::GenericPlatform::DebugWrite(const char * p_string)
```

Передаёт управление OutputDebugStringA с аргументами p_string. Сам вызов записан как отдельная инструкция.

AST · строки 9002–9005

```
9004 Вызывает OutputDebugStringA(p_string)
```

<a id="sym-1190416"></a>

## FramePro::GenericPlatform::GetOSLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9008 · function

```
SRWLOCK & FramePro::GenericPlatform::GetOSLock(void * p_os_lock_mem)
```

Границы Ctags · строки 9008–9011

```
9010 Возвращает *(SRWLOCK*)p_os_lock_mem
```

<a id="sym-1190417"></a>

## FramePro::GenericPlatform::CreateLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9014 · function

```
void FramePro::GenericPlatform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

AST · строки 9014–9019

```
9016 Вызывает FRAMEPRO_ASSERT(os_lock_mem_size >= sizeof(SRWLOCK))
9017 Вызывает FRAMEPRO_UNREFERENCED(os_lock_mem_size)
9018 Вызывает InitializeSRWLock(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1190418"></a>

## FramePro::GenericPlatform::DestroyLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9022 · function

```
void FramePro::GenericPlatform::DestroyLock(void *)
```

AST · строки 9022–9025

```
9023 Пустое тело функции.
```

<a id="sym-1190419"></a>

## FramePro::GenericPlatform::TakeLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9028 · function

```
void FramePro::GenericPlatform::TakeLock(void * p_os_lock_mem)
```

AST · строки 9028–9031

```
9030 Вызывает AcquireSRWLockExclusive(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1190420"></a>

## FramePro::GenericPlatform::ReleaseLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9034 · function

```
void FramePro::GenericPlatform::ReleaseLock(void * p_os_lock_mem)
```

AST · строки 9034–9037

```
9036 Вызывает ReleaseSRWLockExclusive(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1190421"></a>

## FramePro::GenericPlatform::GetLocalTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9040 · function

```
void FramePro::GenericPlatform::GetLocalTime(tm * p_tm,const time_t * p_time)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

Передаёт управление localtime_s с аргументами p_tm, p_time. Сам вызов записан как отдельная инструкция.

AST · строки 9040–9043

```
9042 Вызывает localtime_s(p_tm, p_time)
```

<a id="sym-1190422"></a>

## FramePro::GenericPlatform::GetCurrentProcessId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9046 · function

```
int FramePro::GenericPlatform::GetCurrentProcessId()
```

AST · строки 9046–9049

```
9048 Возвращает ::GetCurrentProcessId()
```

<a id="sym-1190423"></a>

## FramePro::GenericPlatform::VSPrintf

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9052 · function

```
void FramePro::GenericPlatform::VSPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,va_list arg_list)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

Передаёт управление vsprintf_s с аргументами p_buffer, buffer_size, p_format, arg_list. Сам вызов записан как отдельная инструкция.

AST · строки 9052–9055

```
9054 Вызывает vsprintf_s(p_buffer, buffer_size, p_format, arg_list)
```

<a id="sym-1190424"></a>

## FramePro::GenericPlatform::ToString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9058 · function

```
void FramePro::GenericPlatform::ToString(int value,char * p_dest,int dest_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

Передаёт управление _itoa_s с аргументами value, p_dest, dest_size, 10. Сам вызов записан как отдельная инструкция.

AST · строки 9058–9061

```
9060 Вызывает _itoa_s(value, p_dest, dest_size, 10)
```

<a id="sym-1190425"></a>

## FramePro::GenericPlatform::GetOSEventHandle

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9064 · function

```
HANDLE & FramePro::GenericPlatform::GetOSEventHandle(void * p_os_event_mem)
```

Границы Ctags · строки 9064–9067

```
9066 Возвращает *(HANDLE*)p_os_event_mem
```

<a id="sym-1190426"></a>

## FramePro::GenericPlatform::CreateEventX

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9070 · function

```
void FramePro::GenericPlatform::CreateEventX(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

AST · строки 9070–9076

```
9072 Вызывает FRAMEPRO_ASSERT(os_event_mem_size >= sizeof(HANDLE))
9073 Вызывает FRAMEPRO_UNREFERENCED(os_event_mem_size)
9074 Записывает в GetOSEventHandle(p_os_event_mem) значение ::CreateEvent(NULL, !auto_reset, initial_state, NULL)
```

<a id="sym-1190427"></a>

## FramePro::GenericPlatform::DestroyEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9079 · function

```
void FramePro::GenericPlatform::DestroyEvent(void * p_os_event_mem)
```

AST · строки 9079–9082

```
9081 Вызывает CloseHandle(GetOSEventHandle(p_os_event_mem))
```

<a id="sym-1190428"></a>

## FramePro::GenericPlatform::SetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9085 · function

```
void FramePro::GenericPlatform::SetEvent(void * p_os_event_mem)
```

AST · строки 9085–9088

```
9087 Вызывает ::SetEvent(GetOSEventHandle(p_os_event_mem))
```

<a id="sym-1190429"></a>

## FramePro::GenericPlatform::ResetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9091 · function

```
void FramePro::GenericPlatform::ResetEvent(void * p_os_event_mem)
```

AST · строки 9091–9094

```
9093 Вызывает ::ResetEvent(GetOSEventHandle(p_os_event_mem))
```

<a id="sym-1190430"></a>

## FramePro::GenericPlatform::WaitEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9097 · function

```
int FramePro::GenericPlatform::WaitEvent(void * p_os_event_mem,int timeout)
```

AST · строки 9097–9100

```
9099 Возвращает WaitForSingleObject(GetOSEventHandle(p_os_event_mem), timeout) == 0/*WAIT_OBJECT_0*/
```

<a id="sym-1190431"></a>

## FramePro::GenericPlatform::HandleSocketError

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9108 · function

```
void FramePro::GenericPlatform::HandleSocketError()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9108–9137

```
9110 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED && !FRAMEPRO_PLATFORM_XBOXONE
9111   Если (WSAGetLastError() == WSAEADDRINUSE)
9113     Вызывает Platform::DebugWrite("FramePro: Network connection conflict. Please make sure that other FramePro enabled applications are shut down, or change the port in the the FramePro lib and FramePro settings.\n")
9114     Завершает вызов без значения
9117   Объявляет — int buffer_size = 1024;
9118   Объявляет — FRAMEPRO_TCHAR* p_buffer = (FRAMEPRO_TCHAR*)HeapAlloc(GetProcessHeap(), 0, buffer_size * sizeof(FRAMEPRO_TCHAR));
9119   Если (p_buffer)
9121     Вызывает memset(p_buffer, 0, buffer_size * sizeof(FRAMEPRO_TCHAR))
9123     Вызывает FormatMessage( FORMAT_MESSAGE_FROM_SYSTEM, NULL, WSAGetLastError(), 0, p_buffer, buffer_size, NULL)
9132     Вызывает FramePro::DebugWrite("FramePro Network Error: %ws\n", p_buffer)
9134     Вызывает HeapFree(GetProcessHeap(), 0, p_buffer)
```

<a id="sym-1190432"></a>

## FramePro::GenericPlatform::InitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9140 · function

```
bool FramePro::GenericPlatform::InitialiseSocketSystem()
```

AST · строки 9140–9160

```
9142 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9143   Если (g_WinSockInitialiseCount == 0)
9146     Объявляет — WSADATA wsaData;
9147     Если (WSAStartup(MAKEWORD(2, 2), &wsaData) != 0)
9149       Вызывает HandleSocketError()
9150       Возвращает false
9154   Операция — ++g_WinSockInitialiseCount
9156   Возвращает true
9157   Ветка препроцессора — #else
9158     Возвращает false
```

<a id="sym-1190433"></a>

## FramePro::GenericPlatform::UninitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9163 · function

```
void FramePro::GenericPlatform::UninitialiseSocketSystem()
```

AST · строки 9163–9174

```
9165 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9166   Операция — --g_WinSockInitialiseCount
9168   Если (g_WinSockInitialiseCount == 0)
9170     Если (WSACleanup() == SOCKET_ERROR)
9171       Вызывает HandleSocketError()
```

<a id="sym-1190434"></a>

## FramePro::GenericPlatform::GetOSSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9178 · function

```
SOCKET & FramePro::GenericPlatform::GetOSSocket(void * p_os_socket_mem)
```

Границы Ctags · строки 9178–9181

```
9180 Возвращает *(SOCKET*)p_os_socket_mem
```

<a id="sym-1190435"></a>

## FramePro::GenericPlatform::GetOSSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9186 · function

```
const SOCKET & FramePro::GenericPlatform::GetOSSocket(const void * p_os_socket_mem)
```

Границы Ctags · строки 9186–9189

```
9188 Возвращает *(const SOCKET*)p_os_socket_mem
```

<a id="sym-1190436"></a>

## FramePro::GenericPlatform::CreateSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9193 · function

```
void FramePro::GenericPlatform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9193–9204

```
9195 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9196   Вызывает FRAMEPRO_ASSERT(os_socket_mem_size >= sizeof(SOCKET))
9197   Вызывает FRAMEPRO_UNREFERENCED(os_socket_mem_size)
9198   Операция — new (p_os_socket_mem)SOCKET()
9199   Записывает в GetOSSocket(p_os_socket_mem) значение INVALID_SOCKET
9200   Ветка препроцессора — #else
9201     Вызывает FRAMEPRO_UNREFERENCED(p_os_socket_mem)
9202     Вызывает FRAMEPRO_UNREFERENCED(os_socket_mem_size)
```

<a id="sym-1190437"></a>

## FramePro::GenericPlatform::DestroySocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9207 · function

```
void FramePro::GenericPlatform::DestroySocket(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9207–9216

```
9209 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9210   Объявляет — SOCKET& socket = GetOSSocket(p_os_socket_mem);
9211   Вызывает socket.~SOCKET()
9212   Записывает в socket значение INVALID_SOCKET
9213   Ветка препроцессора — #else
9214     Вызывает FRAMEPRO_UNREFERENCED(p_os_socket_mem)
```

<a id="sym-1190438"></a>

## FramePro::GenericPlatform::DisconnectSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9219 · function

```
void FramePro::GenericPlatform::DisconnectSocket(void * p_os_socket_mem,bool stop_listening)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9219–9243

```
9221 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9222   Объявляет — SOCKET& socket = GetOSSocket(p_os_socket_mem);
9224   Если (socket != INVALID_SOCKET)
9226     Если (!stop_listening && shutdown(socket, SD_BOTH) == SOCKET_ERROR)
9227       Вызывает HandleSocketError()
9230     Объявляет — unsigned int buffer = 0;
9231     Объявляет — size_t ret = 0;
9232     Тело цикла — do
9232       Записывает в ret значение recv(socket, (char*)&buffer, sizeof(buffer), 0)
9232     Условие продолжения — (ret != 0 && ret != (size_t)SOCKET_ERROR)
9234     Если (closesocket(socket) == SOCKET_ERROR)
9235       Вызывает HandleSocketError()
9237     Записывает в socket значение INVALID_SOCKET
9239   Ветка препроцессора — #else
9240     Вызывает FRAMEPRO_UNREFERENCED(p_os_socket_mem)
9241     Вызывает FRAMEPRO_UNREFERENCED(stop_listening)
```

<a id="sym-1190439"></a>

## FramePro::GenericPlatform::StartSocketListening

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9246 · function

```
bool FramePro::GenericPlatform::StartSocketListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9246–9254

```
9248 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9249   Возвращает listen(GetOSSocket(p_os_socket_mem), 16) != SOCKET_ERROR
9250   Ветка препроцессора — #else
9251     Вызывает FRAMEPRO_UNREFERENCED(p_os_socket_mem)
9252     Возвращает false
```

<a id="sym-1190440"></a>

## FramePro::GenericPlatform::BindSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9257 · function

```
bool FramePro::GenericPlatform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9257–9308

```
9259 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9261   Объявляет — addrinfo info;
9262   Вызывает ZeroMemory(&info, sizeof(info))
9263   Записывает в info.ai_family значение AF_INET
9264   Записывает в info.ai_socktype значение SOCK_STREAM
9265   Записывает в info.ai_protocol значение IPPROTO_TCP
9266   Записывает в info.ai_flags значение AI_PASSIVE
9269   Объявляет — addrinfo* p_result_info;
9270   Объявляет — int result = getaddrinfo(NULL, p_port, &info, &p_result_info);
9271   Если (result != 0)
9273     Вызывает HandleSocketError()
9274     Возвращает false
9277   Объявляет — SOCKET& socket = GetOSSocket(p_os_socket_mem);
9279   Записывает в socket значение ::socket( p_result_info->ai_family, p_result_info->ai_socktype, p_result_info->ai_protocol)
9284   Если (socket == INVALID_SOCKET)
9286     Вызывает freeaddrinfo(p_result_info)
9287     Вызывает HandleSocketError()
9288     Возвращает false
9292   Записывает в result значение ::bind(socket, p_result_info->ai_addr, (int)p_result_info->ai_addrlen)
9293   Вызывает freeaddrinfo(p_result_info)
9295   Если (result == SOCKET_ERROR)
9297     Вызывает HandleSocketError()
9298     Вызывает DisconnectSocket(p_os_socket_mem, true)
9299     Возвращает false
9302   Возвращает true
9303   Ветка препроцессора — #else
9304     Вызывает FRAMEPRO_UNREFERENCED(p_os_socket_mem)
9305     Вызывает FRAMEPRO_UNREFERENCED(p_port)
9306     Возвращает false
```

<a id="sym-1190441"></a>

## FramePro::GenericPlatform::AcceptSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9311 · function

```
bool FramePro::GenericPlatform::AcceptSocket(void * p_source_os_socket_mem,void * p_target_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9311–9328

```
9313 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9314   Объявляет — SOCKET& source_socket = GetOSSocket(p_source_os_socket_mem);
9315   Объявляет — SOCKET& target_socket = GetOSSocket(p_target_os_socket_mem);
9317   Записывает в target_socket значение accept(source_socket, NULL, NULL)
9319   Если (target_socket == INVALID_SOCKET)
9320     Вызывает HandleSocketError()
9322   Возвращает target_socket != INVALID_SOCKET
9323   Ветка препроцессора — #else
9324     Вызывает FRAMEPRO_UNREFERENCED(p_source_os_socket_mem)
9325     Вызывает FRAMEPRO_UNREFERENCED(p_target_os_socket_mem)
9326     Возвращает false
```

<a id="sym-1190442"></a>

## FramePro::GenericPlatform::SocketSend

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9331 · function

```
bool FramePro::GenericPlatform::SocketSend(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_sent)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9331–9344

```
9333 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9334   Объявляет — SOCKET& socket = GetOSSocket(p_os_socket_mem);
9335   Записывает в bytes_sent значение (int)send(socket, (char*)p_buffer, size, 0)
9336   Возвращает bytes_sent != SOCKET_ERROR
9337   Ветка препроцессора — #else
9338     Вызывает FRAMEPRO_UNREFERENCED(p_os_socket_mem)
9339     Вызывает FRAMEPRO_UNREFERENCED(p_buffer)
9340     Вызывает FRAMEPRO_UNREFERENCED(size)
9341     Вызывает FRAMEPRO_UNREFERENCED(bytes_sent)
9342     Возвращает false
```

<a id="sym-1190443"></a>

## FramePro::GenericPlatform::SocketReceive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9347 · function

```
bool FramePro::GenericPlatform::SocketReceive(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_received)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9347–9360

```
9349 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9350   Объявляет — SOCKET& socket = GetOSSocket(p_os_socket_mem);
9351   Записывает в bytes_received значение (int)recv(socket, (char*)p_buffer, size, 0)
9352   Возвращает bytes_received != SOCKET_ERROR
9353   Ветка препроцессора — #else
9354     Вызывает FRAMEPRO_UNREFERENCED(p_os_socket_mem)
9355     Вызывает FRAMEPRO_UNREFERENCED(p_buffer)
9356     Вызывает FRAMEPRO_UNREFERENCED(size)
9357     Вызывает FRAMEPRO_UNREFERENCED(bytes_received)
9358     Возвращает false
```

<a id="sym-1190444"></a>

## FramePro::GenericPlatform::IsSocketValid

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9363 · function

```
bool FramePro::GenericPlatform::IsSocketValid(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM
```

AST · строки 9363–9372

```
9365 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9366   Объявляет — const SOCKET& socket = GetOSSocket(p_os_socket_mem);
9367   Возвращает socket != INVALID_SOCKET
9368   Ветка препроцессора — #else
9369     Вызывает FRAMEPRO_UNREFERENCED(p_os_socket_mem)
9370     Возвращает false
```

<a id="sym-1190445"></a>

## FramePro::GenericPlatform::GetOSThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9375 · function

```
HANDLE & FramePro::GenericPlatform::GetOSThread(void * p_os_thread_mem)
```

Границы Ctags · строки 9375–9378

```
9377 Возвращает *(HANDLE*)p_os_thread_mem
```

<a id="sym-1190446"></a>

## FramePro::GenericPlatform::PlatformThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9389 · function

```
unsigned long WINAPI FramePro::GenericPlatform::PlatformThreadMain(void * p_param)
```

AST · строки 9389–9398

```
9391 Объявляет — ThreadContext* p_context = (ThreadContext*)p_param;
9393 Объявляет — int result = p_context->mp_ThreadMain(p_context->mp_Context);
9395 Вызывает Delete(p_context->mp_Allocator, p_context)
9397 Возвращает result
```

<a id="sym-1190447"></a>

## FramePro::GenericPlatform::CreateThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9401 · function

```
bool FramePro::GenericPlatform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size,ThreadMain p_thread_main,void * p_context,Allocator * p_allocator)
```

AST · строки 9401–9422

```
9408 Вызывает FRAMEPRO_ASSERT(os_thread_mem_size >= sizeof(HANDLE))
9409 Вызывает FRAMEPRO_UNREFERENCED(os_thread_mem_size)
9411 Объявляет — ThreadContext* p_thread_context = New<ThreadContext>(p_allocator);
9412 Если (!p_thread_context)
9413   Возвращает false
9415 Записывает в p_thread_context->mp_ThreadMain значение p_thread_main
9416 Записывает в p_thread_context->mp_Context значение p_context
9417 Записывает в p_thread_context->mp_Allocator значение p_allocator
9419 Записывает в GetOSThread(p_os_thread_mem) значение ::CreateThread(NULL, 0, PlatformThreadMain, p_thread_context, 0, NULL)
9421 Возвращает true
```

<a id="sym-1190448"></a>

## FramePro::GenericPlatform::DestroyThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9425 · function

```
void FramePro::GenericPlatform::DestroyThread(void * p_os_thread_mem)
```

AST · строки 9425–9428

```
9427 Вложенное определение — GetOSThread(p_os_thread_mem) = 0;
```

<a id="sym-1190449"></a>

## FramePro::GenericPlatform::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9431 · function

```
void FramePro::GenericPlatform::SetThreadPriority(void * p_os_thread_mem,int priority)
```

AST · строки 9431–9435

```
9433 Объявляет — HANDLE& handle = GetOSThread(p_os_thread_mem);
9434 Вызывает ::SetThreadPriority(handle, priority)
```

<a id="sym-1190450"></a>

## FramePro::GenericPlatform::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9438 · function

```
void FramePro::GenericPlatform::SetThreadAffinity(void * p_os_thread_mem,int priority)
```

AST · строки 9438–9442

```
9440 Объявляет — HANDLE& handle = GetOSThread(p_os_thread_mem);
9441 Вызывает SetThreadAffinityMask(handle, priority)
```

<a id="sym-1190451"></a>

## FramePro::GenericPlatform::CreateContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9445 · function

```
void * FramePro::GenericPlatform::CreateContextSwitchRecorder(Allocator * p_allocator)
```

AST · строки 9445–9453

```
9447 Ветка препроцессора — #if FRAMEPRO_PLATFORM_WIN
9448   Возвращает EventTraceWin32::Create(p_allocator)
9449   Ветка препроцессора — #else
9450     Вызывает FRAMEPRO_UNREFERENCED(p_allocator)
9451     Возвращает NULL
```

<a id="sym-1190452"></a>

## FramePro::GenericPlatform::DestroyContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9456 · function

```
void FramePro::GenericPlatform::DestroyContextSwitchRecorder(void * p_context_switch_recorder,Allocator * p_allocator)
```

AST · строки 9456–9464

```
9458 Ветка препроцессора — #if FRAMEPRO_PLATFORM_WIN
9459   Вызывает EventTraceWin32::Destroy(p_context_switch_recorder, p_allocator)
9460   Ветка препроцессора — #else
9461     Вызывает FRAMEPRO_UNREFERENCED(p_context_switch_recorder)
9462     Вызывает FRAMEPRO_UNREFERENCED(p_allocator)
```

<a id="sym-1190453"></a>

## FramePro::GenericPlatform::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9467 · function

```
bool FramePro::GenericPlatform::StartRecordingContextSitches(void * p_context_switch_recorder,Platform::ContextSwitchCallbackFunction p_callback,void * p_context,DynamicString & error)
```

AST · строки 9467–9485

```
9473 Ветка препроцессора — #if FRAMEPRO_PLATFORM_WIN
9474   Возвращает EventTraceWin32::Start( p_context_switch_recorder, p_callback, p_context, error)
9479   Ветка препроцессора — #else
9480     Вызывает FRAMEPRO_UNREFERENCED(p_context_switch_recorder)
9481     Вызывает FRAMEPRO_UNREFERENCED(p_context)
9482     Вызывает FRAMEPRO_UNREFERENCED(error)
9483     Возвращает false
```

<a id="sym-1190454"></a>

## FramePro::GenericPlatform::StopRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9488 · function

```
void FramePro::GenericPlatform::StopRecordingContextSitches(void * p_context_switch_recorder)
```

AST · строки 9488–9495

```
9490 Ветка препроцессора — #if FRAMEPRO_PLATFORM_WIN
9491   Вызывает EventTraceWin32::Stop(p_context_switch_recorder)
9492   Ветка препроцессора — #else
9493     Вызывает FRAMEPRO_UNREFERENCED(p_context_switch_recorder)
```

<a id="sym-1190455"></a>

## FramePro::GenericPlatform::FlushContextSwitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9498 · function

```
void FramePro::GenericPlatform::FlushContextSwitches(void * p_context_switch_recorder)
```

AST · строки 9498–9505

```
9500 Ветка препроцессора — #if FRAMEPRO_PLATFORM_WIN
9501   Вызывает EventTraceWin32::Flush(p_context_switch_recorder)
9502   Ветка препроцессора — #else
9503     Вызывает FRAMEPRO_UNREFERENCED(p_context_switch_recorder)
```

<a id="sym-1190456"></a>

## FramePro::GenericPlatform::DebugWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9534 · function

```
void FramePro::GenericPlatform::DebugWrite(const char * p_string)
```

Передаёт управление printf с аргументами "%s", p_string. Сам вызов записан как отдельная инструкция.

AST · строки 9534–9537

```
9536 Вызывает printf("%s", p_string)
```

<a id="sym-1190457"></a>

## FramePro::GenericPlatform::GetOSLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9540 · function

```
pthread_mutex_t & FramePro::GenericPlatform::GetOSLock(void * p_os_lock_mem)
```

Границы Ctags · строки 9540–9543

```
9542 Возвращает *(pthread_mutex_t*)p_os_lock_mem
```

<a id="sym-1190458"></a>

## FramePro::GenericPlatform::CreateLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9546 · function

```
void FramePro::GenericPlatform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

AST · строки 9546–9554

```
9548 Вызывает FRAMEPRO_ASSERT((size_t)os_lock_mem_size >= sizeof(pthread_mutex_t))
9550 Объявляет — pthread_mutexattr_t attr;
9551 Вызывает pthread_mutexattr_init(&attr)
9552 Вызывает pthread_mutexattr_settype(&attr, PTHREAD_MUTEX_RECURSIVE)
9553 Вызывает pthread_mutex_init(&GetOSLock(p_os_lock_mem), &attr)
```

<a id="sym-1190459"></a>

## FramePro::GenericPlatform::DestroyLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9557 · function

```
void FramePro::GenericPlatform::DestroyLock(void * p_os_lock_mem)
```

AST · строки 9557–9560

```
9559 Вызывает pthread_mutex_destroy(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1190460"></a>

## FramePro::GenericPlatform::TakeLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9563 · function

```
void FramePro::GenericPlatform::TakeLock(void * p_os_lock_mem)
```

AST · строки 9563–9566

```
9565 Вызывает pthread_mutex_lock(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1190461"></a>

## FramePro::GenericPlatform::ReleaseLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9569 · function

```
void FramePro::GenericPlatform::ReleaseLock(void * p_os_lock_mem)
```

AST · строки 9569–9572

```
9571 Вызывает pthread_mutex_unlock(&GetOSLock(p_os_lock_mem))
```

<a id="sym-1190462"></a>

## FramePro::GenericPlatform::GetLocalTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9575 · function

```
void FramePro::GenericPlatform::GetLocalTime(tm * p_tm,const time_t * p_time)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9575–9579

```
9577 Объявляет — tm* p_local_tm = localtime(p_time);
9578 Записывает в *p_tm значение *p_local_tm
```

<a id="sym-1190463"></a>

## FramePro::GenericPlatform::GetCurrentProcessId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9582 · function

```
int FramePro::GenericPlatform::GetCurrentProcessId()
```

Возвращает результат getpid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9582–9585

```
9584 Возвращает getpid()
```

<a id="sym-1190464"></a>

## FramePro::GenericPlatform::VSPrintf

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9588 · function

```
void FramePro::GenericPlatform::VSPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,va_list arg_list)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

Передаёт управление vsnprintf с аргументами p_buffer, buffer_size, p_format, arg_list. Сам вызов записан как отдельная инструкция.

AST · строки 9588–9591

```
9590 Вызывает vsnprintf(p_buffer, buffer_size, p_format, arg_list)
```

<a id="sym-1190465"></a>

## FramePro::GenericPlatform::ToString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9594 · function

```
void FramePro::GenericPlatform::ToString(int value,char * p_dest,int dest_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

Передаёт управление snprintf с аргументами p_dest, dest_size, "%d", value. Сам вызов записан как отдельная инструкция.

AST · строки 9594–9597

```
9596 Вызывает snprintf(p_dest, dest_size, "%d", value)
```

<a id="sym-1190466"></a>

## FramePro::GenericPlatform::GetProcessName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9600 · function

```
bool FramePro::GenericPlatform::GetProcessName(int,char *,int)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9600–9603

```
9602 Возвращает false
```

<a id="sym-1190467"></a>

## FramePro::GenericPlatform::GetOSEventHandle

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9615 · function

```
LinuxEvent & FramePro::GenericPlatform::GetOSEventHandle(void * p_os_event_mem)
```

Границы Ctags · строки 9615–9618

```
9617 Возвращает *(LinuxEvent*)p_os_event_mem
```

<a id="sym-1190468"></a>

## FramePro::GenericPlatform::SetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9621 · function

```
void FramePro::GenericPlatform::SetEvent(void * p_os_event_mem)
```

AST · строки 9621–9628

```
9623 Объявляет — LinuxEvent& linux_event = GetOSEventHandle(p_os_event_mem);
9624 Вызывает pthread_mutex_lock(&linux_event.m_Mutex)
9625 Записывает в linux_event.m_Signalled значение true
9626 Вызывает pthread_mutex_unlock(&linux_event.m_Mutex)
9627 Вызывает pthread_cond_signal(&linux_event.m_Cond)
```

<a id="sym-1190469"></a>

## FramePro::GenericPlatform::CreateEventX

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9631 · function

```
void FramePro::GenericPlatform::CreateEventX(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

AST · строки 9631–9645

```
9633 Вызывает FRAMEPRO_ASSERT((size_t)os_event_mem_size >= sizeof(LinuxEvent))
9634 Операция — new (p_os_event_mem)LinuxEvent()
9636 Объявляет — LinuxEvent& linux_event = GetOSEventHandle(p_os_event_mem);
9638 Вызывает pthread_cond_init(&linux_event.m_Cond, NULL)
9639 Вызывает pthread_mutex_init(&linux_event.m_Mutex, NULL)
9640 Записывает в linux_event.m_Signalled значение false
9641 Записывает в linux_event.m_AutoReset значение auto_reset
9643 Если (initial_state)
9644   Вызывает SetEvent(p_os_event_mem)
```

<a id="sym-1190470"></a>

## FramePro::GenericPlatform::DestroyEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9648 · function

```
void FramePro::GenericPlatform::DestroyEvent(void * p_os_event_mem)
```

AST · строки 9648–9654

```
9650 Объявляет — LinuxEvent& linux_event = GetOSEventHandle(p_os_event_mem);
9651 Вызывает pthread_mutex_destroy(&linux_event.m_Mutex)
9652 Вызывает pthread_cond_destroy(&linux_event.m_Cond)
9653 Вызывает linux_event.~LinuxEvent()
```

<a id="sym-1190471"></a>

## FramePro::GenericPlatform::ResetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9657 · function

```
void FramePro::GenericPlatform::ResetEvent(void * p_os_event_mem)
```

AST · строки 9657–9663

```
9659 Объявляет — LinuxEvent& linux_event = GetOSEventHandle(p_os_event_mem);
9660 Вызывает pthread_mutex_lock(&linux_event.m_Mutex)
9661 Записывает в linux_event.m_Signalled значение false
9662 Вызывает pthread_mutex_unlock(&linux_event.m_Mutex)
```

<a id="sym-1190472"></a>

## FramePro::GenericPlatform::WaitEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9666 · function

```
int FramePro::GenericPlatform::WaitEvent(void * p_os_event_mem,int timeout)
```

AST · строки 9666–9723

```
9668 Объявляет — LinuxEvent& linux_event = GetOSEventHandle(p_os_event_mem);
9670 Вызывает pthread_mutex_lock(&linux_event.m_Mutex)
9672 Если (linux_event.m_Signalled)
9674   Если (linux_event.m_AutoReset)
9675     Записывает в linux_event.m_Signalled значение false
9676   Вызывает pthread_mutex_unlock(&linux_event.m_Mutex)
9677   Возвращает true
9680 Если (timeout == -1)
9682   Цикл с условием — while (!linux_event.m_Signalled)
9683     Вызывает pthread_cond_wait(&linux_event.m_Cond, &linux_event.m_Mutex)
9685   Если (linux_event.m_AutoReset)
9686     Записывает в linux_event.m_Signalled значение false
9688   Вызывает pthread_mutex_unlock(&linux_event.m_Mutex)
9690   Возвращает true
9692 Иначе
9694   Объявляет — timeval curr;
9695   Вызывает gettimeofday(&curr, NULL)
9697   Объявляет — timespec time;
9698   Записывает в time.tv_sec значение curr.tv_sec + timeout / 1000
9699   Записывает в time.tv_nsec значение (curr.tv_usec * 1000) + ((timeout % 1000) * 1000000)
9701   Обновляет time.tv_sec операцией += с time.tv_nsec / 1000000000L
9702   Записывает в time.tv_nsec значение time.tv_nsec % 1000000000L
9704   Объявляет — int ret = 0;
9705   Тело цикла — do
9707     Записывает в ret значение pthread_cond_timedwait(&linux_event.m_Cond, &linux_event.m_Mutex, &time)
9705   Условие продолжения — (!linux_event.m_Signalled && ret != ETIMEDOUT)
9711   Если (linux_event.m_Signalled)
9713     Если (linux_event.m_AutoReset)
9714       Записывает в linux_event.m_Signalled значение false
9716     Вызывает pthread_mutex_unlock(&linux_event.m_Mutex)
9717     Возвращает true
9720   Вызывает pthread_mutex_unlock(&linux_event.m_Mutex)
9721   Возвращает false
```

<a id="sym-1190473"></a>

## FramePro::GenericPlatform::GetOSSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9727 · function

```
int & FramePro::GenericPlatform::GetOSSocket(void * p_os_socket_mem)
```

Границы Ctags · строки 9727–9730

```
9729 Возвращает *(int*)p_os_socket_mem
```

<a id="sym-1190474"></a>

## FramePro::GenericPlatform::GetOSSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9735 · function

```
const int & FramePro::GenericPlatform::GetOSSocket(const void * p_os_socket_mem)
```

Границы Ctags · строки 9735–9738

```
9737 Возвращает *(int*)p_os_socket_mem
```

<a id="sym-1190475"></a>

## FramePro::GenericPlatform::CreateSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9748 · function

```
void FramePro::GenericPlatform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9748–9754

```
9750 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9751   Вызывает FRAMEPRO_ASSERT((size_t)os_socket_mem_size >= sizeof(int))
9752   Записывает в GetOSSocket(p_os_socket_mem) значение g_InvalidSocketId
```

<a id="sym-1190476"></a>

## FramePro::GenericPlatform::DestroySocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9757 · function

```
void FramePro::GenericPlatform::DestroySocket(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9757–9762

```
9759 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9760   Записывает в GetOSSocket(p_os_socket_mem) значение g_InvalidSocketId
```

<a id="sym-1190477"></a>

## FramePro::GenericPlatform::InitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9765 · function

```
bool FramePro::GenericPlatform::InitialiseSocketSystem()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 9765–9768

```
9767 Возвращает true
```

<a id="sym-1190478"></a>

## FramePro::GenericPlatform::UninitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9771 · function

```
void FramePro::GenericPlatform::UninitialiseSocketSystem()
```

AST · строки 9771–9774

```
9772 Пустое тело функции.
```

<a id="sym-1190479"></a>

## FramePro::GenericPlatform::HandleSocketError

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9777 · function

```
void FramePro::GenericPlatform::HandleSocketError()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

Передаёт управление DebugWrite с аргументами "Socket Error". Сам вызов записан как отдельная инструкция.

AST · строки 9777–9780

```
9779 Вызывает DebugWrite("Socket Error")
```

<a id="sym-1190480"></a>

## FramePro::GenericPlatform::DisconnectSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9783 · function

```
void FramePro::GenericPlatform::DisconnectSocket(void * p_os_socket_mem,bool stop_listening)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9783–9803

```
9785 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9786   Объявляет — int& socket = GetOSSocket(p_os_socket_mem);
9788   Если (socket != g_InvalidSocketId)
9790     Если (shutdown(socket, SHUT_RDWR) == g_SocketErrorId)
9791       Вызывает HandleSocketError()
9794     Объявляет — unsigned int buffer = 0;
9795     Объявляет — size_t ret = 0;
9796     Тело цикла — do
9796       Записывает в ret значение recv(socket, (char*)&buffer, sizeof(buffer), 0)
9796     Условие продолжения — (ret != 0 && ret != (size_t)g_SocketErrorId)
9798     Вызывает close(socket)
9800     Записывает в socket значение g_InvalidSocketId
```

<a id="sym-1190481"></a>

## FramePro::GenericPlatform::StartSocketListening

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9806 · function

```
bool FramePro::GenericPlatform::StartSocketListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9806–9813

```
9808 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9809   Возвращает listen(GetOSSocket(p_os_socket_mem), 16) != g_SocketErrorId
9810   Ветка препроцессора — #else
9811     Возвращает false
```

<a id="sym-1190482"></a>

## FramePro::GenericPlatform::BindSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9816 · function

```
bool FramePro::GenericPlatform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9816–9852

```
9818 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9819   Объявляет — int& socket = GetOSSocket(p_os_socket_mem);
9821   Записывает в socket значение ::socket( AF_INET, SOCK_STREAM, IPPROTO_TCP)
9826   Если (socket == g_InvalidSocketId)
9828     Вызывает HandleSocketError()
9829     Возвращает false
9834   Объявляет — sockaddr_in sa;
9835   Записывает в sa.sin_family значение AF_INET
9836   Записывает в sa.sin_addr.s_addr значение INADDR_ANY
9837   Объявляет — int iport = atoi(p_port);
9838   Записывает в sa.sin_port значение htons(iport)
9839   Объявляет — int result = ::bind(socket, (const sockaddr*)(&sa), sizeof(sockaddr_in));
9841   Если (result == g_SocketErrorId)
9843     Вызывает HandleSocketError()
9844     Вызывает DisconnectSocket(p_os_socket_mem, true)
9845     Возвращает false
9848   Возвращает true
9849   Ветка препроцессора — #else
9850     Возвращает false
```

<a id="sym-1190483"></a>

## FramePro::GenericPlatform::AcceptSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9855 · function

```
bool FramePro::GenericPlatform::AcceptSocket(void * p_source_os_socket_mem,void * p_target_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9855–9866

```
9857 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9858   Объявляет — int& source_socket = GetOSSocket(p_source_os_socket_mem);
9859   Объявляет — int& target_socket = GetOSSocket(p_target_os_socket_mem);
9861   Записывает в target_socket значение accept(source_socket, NULL, NULL)
9862   Возвращает target_socket != g_InvalidSocketId
9863   Ветка препроцессора — #else
9864     Возвращает false
```

<a id="sym-1190484"></a>

## FramePro::GenericPlatform::SocketSend

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9869 · function

```
bool FramePro::GenericPlatform::SocketSend(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_sent)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9869–9883

```
9871 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9872   Объявляет — int& socket = GetOSSocket(p_os_socket_mem);
9873   Ветка препроцессора — #if FRAMEPRO_PLATFORM_LINUX || FRAMEPRO_PLATFORM_ANDROID
9874     Объявляет — int flags = MSG_NOSIGNAL;
9875     Ветка препроцессора — #else
9876       Объявляет — int flags = 0;
9878   Записывает в bytes_sent значение (int)send(socket, (char*)p_buffer, size, flags)
9879   Возвращает bytes_sent != g_SocketErrorId
9880   Ветка препроцессора — #else
9881     Возвращает false
```

<a id="sym-1190485"></a>

## FramePro::GenericPlatform::SocketReceive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9886 · function

```
bool FramePro::GenericPlatform::SocketReceive(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_received)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9886–9895

```
9888 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9889   Объявляет — int& socket = GetOSSocket(p_os_socket_mem);
9890   Записывает в bytes_received значение (int)recv(socket, (char*)p_buffer, size, 0)
9891   Возвращает bytes_received != g_SocketErrorId
9892   Ветка препроцессора — #else
9893     Возвращает false
```

<a id="sym-1190486"></a>

## FramePro::GenericPlatform::IsSocketValid

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9898 · function

```
bool FramePro::GenericPlatform::IsSocketValid(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_WIN_BASED_PLATFORM → #elif FRAMEPRO_LINUX_BASED_PLATFORM
```

AST · строки 9898–9906

```
9900 Ветка препроцессора — #if FRAMEPRO_SOCKETS_ENABLED
9901   Объявляет — const int& socket = GetOSSocket(p_os_socket_mem);
9902   Возвращает socket != g_InvalidSocketId
9903   Ветка препроцессора — #else
9904     Возвращает false
```

<a id="sym-1190487"></a>

## FramePro::GenericPlatform::PlatformThreadMain

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9917 · function

```
void * FramePro::GenericPlatform::PlatformThreadMain(void * p_param)
```

AST · строки 9917–9926

```
9919 Объявляет — ThreadContext* p_context = (ThreadContext*)p_param;
9921 Вызывает p_context->mp_ThreadMain(p_context->mp_Context)
9923 Вызывает Delete(p_context->mp_Allocator, p_context)
9925 Возвращает NULL
```

<a id="sym-1190488"></a>

## FramePro::GenericPlatform::GetOSThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9929 · function

```
pthread_t & FramePro::GenericPlatform::GetOSThread(void * p_os_thread_mem)
```

Границы Ctags · строки 9929–9932

```
9931 Возвращает *(pthread_t*)p_os_thread_mem
```

<a id="sym-1190489"></a>

## FramePro::GenericPlatform::CreateThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9935 · function

```
bool FramePro::GenericPlatform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size,ThreadMain p_thread_main,void * p_context,Allocator * p_allocator)
```

AST · строки 9935–9957

```
9942 Вызывает FRAMEPRO_ASSERT((size_t)os_thread_mem_size >= sizeof(pthread_t))
9944 Объявляет — ThreadContext* p_thread_context = New<ThreadContext>(p_allocator);
9945 Если (!p_thread_context)
9946   Возвращает false
9948 Записывает в p_thread_context->mp_ThreadMain значение p_thread_main
9949 Записывает в p_thread_context->mp_Context значение p_context
9950 Записывает в p_thread_context->mp_Allocator значение p_allocator
9952 Вызывает pthread_create(&GetOSThread(p_os_thread_mem), NULL, PlatformThreadMain, p_thread_context)
9954 Вызывает Platform::SetThreadAffinity(p_os_thread_mem, 0xffffffff)
9956 Возвращает true
```

<a id="sym-1190490"></a>

## FramePro::GenericPlatform::DestroyThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9960 · function

```
void FramePro::GenericPlatform::DestroyThread(void *)
```

AST · строки 9960–9963

```
9961 Пустое тело функции.
```

<a id="sym-1190491"></a>

## FramePro::GenericPlatform::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9966 · function

```
void FramePro::GenericPlatform::SetThreadPriority(void *,int)
```

AST · строки 9966–9969

```
9967 Пустое тело функции.
```

<a id="sym-1190492"></a>

## FramePro::GenericPlatform::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9972 · function

```
void FramePro::GenericPlatform::SetThreadAffinity(void *,int)
```

AST · строки 9972–9975

```
9973 Пустое тело функции.
```

<a id="sym-1190493"></a>

## FramePro::GenericPlatform::CreateContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9978 · function

```
void * FramePro::GenericPlatform::CreateContextSwitchRecorder(Allocator *)
```

AST · строки 9978–9982

```
9981 Возвращает NULL
```

<a id="sym-1190494"></a>

## FramePro::GenericPlatform::DestroyContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9985 · function

```
void FramePro::GenericPlatform::DestroyContextSwitchRecorder(void *,Allocator *)
```

AST · строки 9985–9988

```
9986 Пустое тело функции.
```

<a id="sym-1190495"></a>

## FramePro::GenericPlatform::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9991 · function

```
bool FramePro::GenericPlatform::StartRecordingContextSitches(void *,Platform::ContextSwitchCallbackFunction,void *,DynamicString &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 9991–9995

```
9994 Возвращает false
```

<a id="sym-1190496"></a>

## FramePro::GenericPlatform::StopRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 9998 · function

```
void FramePro::GenericPlatform::StopRecordingContextSitches(void *)
```

AST · строки 9998–10001

```
9999 Пустое тело функции.
```

<a id="sym-1190497"></a>

## FramePro::GenericPlatform::FlushContextSwitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10004 · function

```
void FramePro::GenericPlatform::FlushContextSwitches(void *)
```

AST · строки 10004–10007

```
10005 Пустое тело функции.
```

<a id="sym-1190498"></a>

## FramePro_QueryPerformanceCounter

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10044 · function

```
__int64 FramePro_QueryPerformanceCounter()
```

AST · строки 10044–10049

```
10046 Объявляет — __int64 time;
10047 Вызывает ::QueryPerformanceCounter((LARGE_INTEGER*)&time)
10048 Возвращает time
```

<a id="sym-1190499"></a>

## FramePro::Platform::GetTimerFrequency

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10055 · function

```
int64 FramePro::Platform::GetTimerFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10055–10060

```
10057 Объявляет — int64 frequency = 0;
10058 Вызывает QueryPerformanceFrequency((LARGE_INTEGER*)&frequency)
10059 Возвращает frequency
```

<a id="sym-1190500"></a>

## FramePro::Platform::DebugBreak

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10063 · function

```
void FramePro::Platform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10063–10066

```
10065 Вызывает ::DebugBreak()
```

<a id="sym-1190501"></a>

## FramePro::Platform::GetCore

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10069 · function

```
int FramePro::Platform::GetCore()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GetCurrentProcessorNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10069–10072

```
10071 Возвращает GetCurrentProcessorNumber()
```

<a id="sym-1190502"></a>

## FramePro::Platform::GetPlatformEnum

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10075 · function

```
Platform::Enum FramePro::Platform::GetPlatformEnum()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10075–10078

```
10077 Возвращает Platform::Windows
```

<a id="sym-1190503"></a>

## FramePro::Platform::CreateContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10081 · function

```
void * FramePro::Platform::CreateContextSwitchRecorder(Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::CreateContextSwitchRecorder с аргументами p_allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10081–10084

```
10083 Возвращает GenericPlatform::CreateContextSwitchRecorder(p_allocator)
```

<a id="sym-1190504"></a>

## FramePro::Platform::DestroyContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10087 · function

```
void FramePro::Platform::DestroyContextSwitchRecorder(void * p_context_switch_recorder,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::DestroyContextSwitchRecorder с аргументами p_context_switch_recorder, p_allocator. Сам вызов записан как отдельная инструкция.

AST · строки 10087–10090

```
10089 Вызывает GenericPlatform::DestroyContextSwitchRecorder(p_context_switch_recorder, p_allocator)
```

<a id="sym-1190505"></a>

## FramePro::Platform::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10093 · function

```
bool FramePro::Platform::StartRecordingContextSitches(void * p_context_switch_recorder,ContextSwitchCallbackFunction p_callback,void * p_context,DynamicString & error,Allocator *)
```

Возвращает результат GenericPlatform::StartRecordingContextSitches с аргументами  p_context_switch_recorder, p_callback, p_context, error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10093–10105

```
10100 Возвращает GenericPlatform::StartRecordingContextSitches( p_context_switch_recorder, p_callback, p_context, error)
```

<a id="sym-1190506"></a>

## FramePro::Platform::StopRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10108 · function

```
void FramePro::Platform::StopRecordingContextSitches(void * p_context_switch_recorder)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::StopRecordingContextSitches с аргументами p_context_switch_recorder. Сам вызов записан как отдельная инструкция.

AST · строки 10108–10111

```
10110 Вызывает GenericPlatform::StopRecordingContextSitches(p_context_switch_recorder)
```

<a id="sym-1190507"></a>

## FramePro::Platform::FlushContextSwitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10114 · function

```
void FramePro::Platform::FlushContextSwitches(void * p_context_switch_recorder)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::FlushContextSwitches с аргументами p_context_switch_recorder. Сам вызов записан как отдельная инструкция.

AST · строки 10114–10117

```
10116 Вызывает GenericPlatform::FlushContextSwitches(p_context_switch_recorder)
```

<a id="sym-1190508"></a>

## FramePro::Platform::EnumerateModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10120 · function

```
void FramePro::Platform::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10120–10128

```
10122 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
10123   Вызывает EnumModulesWindows::EnumerateModules(module_packets, p_allocator)
10124   Ветка препроцессора — #else
10125     Вызывает FRAMEPRO_UNREFERENCED(module_packets)
10126     Вызывает FRAMEPRO_UNREFERENCED(p_allocator)
```

<a id="sym-1190509"></a>

## FramePro::Platform::GetStackTrace

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10131 · function

```
bool FramePro::Platform::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10131–10182

```
10133 Ветка препроцессора — #if FRAMEPRO_USE_STACKWALK64
10136   Объявляет — CONTEXT context;
10137   Вызывает memset(&context, 0, sizeof(context))
10138   Вызывает RtlCaptureContext(&context)
10141   Объявляет — STACKFRAME64 stack_frame;
10142   Вызывает memset(&stack_frame, 0, sizeof(stack_frame))
10143   Записывает в stack_frame.AddrPC.Mode значение AddrModeFlat
10144   Записывает в stack_frame.AddrFrame.Mode значение AddrModeFlat
10145   Записывает в stack_frame.AddrStack.Mode значение AddrModeFlat
10146   Объявляет — DWORD machine = IMAGE_FILE_MACHINE_IA64;
10147   Записывает в stack_frame.AddrPC.Offset значение context.Rip
10148   Записывает в stack_frame.AddrFrame.Offset значение context.Rsp
10149   Записывает в stack_frame.AddrStack.Offset значение context.Rbp
10150   Объявляет — HANDLE thread = GetCurrentThread();
10152   Объявляет — static HANDLE process = GetCurrentProcess();
10154   Записывает в stack_size значение 0
10155   Цикл с условием — while (StackWalk64( machine, process, thread, &stack_frame, &context, NULL, SymFunctionTableAccess64, SymGetModuleBase64, NULL) && stack_size < FRAMEPRO_STACK_TRACE_SIZE)
10166     Объявляет — void* p = (void*)(stack_frame.AddrPC.Offset);
10167     Записывает в stack[stack_size++] значение p
10169   Записывает в hash значение GetHash(stack, stack_size)
10170   Ветка препроцессора — #elif FRAMEPRO_USE_RTLVIRTUALUNWIND
10171     Вызывает FramePro::VirtualUnwindStackWalk(stack, FRAMEPRO_STACK_TRACE_SIZE)
10172     Записывает в hash значение GetHashAndStackSize(stack, stack_size)
10173     Ветка препроцессора — #elif FRAMEPRO_USE_RTLCAPTURESTACKBACKTRACE
10174       Записывает в stack_size значение ::RtlCaptureStackBackTrace(1, FRAMEPRO_STACK_TRACE_SIZE-1, stack, (PDWORD)&hash)
10175       Ветка препроцессора — #else
10176         Вызывает CaptureStackBackTrace(0, FRAMEPRO_STACK_TRACE_SIZE, stack, (PDWORD)&hash)
10177         Цикл — for (stack_size = 0; stack_size<FRAMEPRO_STACK_TRACE_SIZE; ++stack_size)
10178           Если (!stack[stack_size])
10179             Выходит из ближайшего цикла или switch — break;
10181 Возвращает true
```

<a id="sym-1190510"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10185 · function

```
FILE * & FramePro::GetOSFile(void * p_os_file_mem)
```

Границы Ctags · строки 10185–10188

```
10187 Возвращает *(FILE**)p_os_file_mem
```

<a id="sym-1190511"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10191 · function

```
FILE * FramePro::GetOSFile(const void * p_os_file_mem)
```

AST · строки 10191–10194

```
10193 Возвращает *(FILE**)p_os_file_mem
```

<a id="sym-1190512"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10197 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10197–10203

```
10199 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FILE*))
10200 Вызывает FRAMEPRO_UNREFERENCED(os_file_mem_size)
10201 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10202 Возвращает fopen_s(&p_file, p_filename, "rb") == 0
```

<a id="sym-1190513"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10206 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10206–10212

```
10208 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FILE*))
10209 Вызывает FRAMEPRO_UNREFERENCED(os_file_mem_size)
10210 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10211 Возвращает _wfopen_s(&p_file, p_filename, L"rb") == 0
```

<a id="sym-1190514"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10215 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10215–10221

```
10217 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FILE*))
10218 Вызывает FRAMEPRO_UNREFERENCED(os_file_mem_size)
10219 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10220 Возвращает fopen_s(&p_file, p_filename, "wb") == 0
```

<a id="sym-1190515"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10224 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10224–10230

```
10226 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FILE*))
10227 Вызывает FRAMEPRO_UNREFERENCED(os_file_mem_size)
10228 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10229 Возвращает _wfopen_s(&p_file, p_filename, L"wb") == 0
```

<a id="sym-1190516"></a>

## FramePro::Platform::CloseFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10233 · function

```
void FramePro::Platform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10233–10238

```
10235 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10236 Вызывает fclose(p_file)
10237 Записывает в p_file значение NULL
```

<a id="sym-1190517"></a>

## FramePro::Platform::ReadFromFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10241 · function

```
void FramePro::Platform::ReadFromFile(void * p_os_file_mem,void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10241–10245

```
10243 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
10244 Вызывает fread(p_data, size, 1, p_file)
```

<a id="sym-1190518"></a>

## FramePro::Platform::WriteToFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10248 · function

```
void FramePro::Platform::WriteToFile(void * p_os_file_mem,const void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10248–10252

```
10250 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
10251 Вызывает fwrite(p_data, size, 1, p_file)
```

<a id="sym-1190519"></a>

## FramePro::Platform::GetFileSize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10255 · function

```
int FramePro::Platform::GetFileSize(const void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10255–10263

```
10257 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
10258 Объявляет — int pos = ftell(p_file);
10259 Вызывает fseek(p_file, 0, SEEK_END)
10260 Объявляет — int size = ftell(p_file);
10261 Вызывает fseek(p_file, pos, SEEK_SET)
10262 Возвращает size
```

<a id="sym-1190520"></a>

## FramePro::Platform::DebugWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10266 · function

```
void FramePro::Platform::DebugWrite(const char * p_string)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::DebugWrite с аргументами p_string. Сам вызов записан как отдельная инструкция.

AST · строки 10266–10269

```
10268 Вызывает GenericPlatform::DebugWrite(p_string)
```

<a id="sym-1190521"></a>

## FramePro::Platform::CreateLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10272 · function

```
void FramePro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::CreateLock с аргументами p_os_lock_mem, os_lock_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 10272–10275

```
10274 Вызывает GenericPlatform::CreateLock(p_os_lock_mem, os_lock_mem_size)
```

<a id="sym-1190522"></a>

## FramePro::Platform::DestroyLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10278 · function

```
void FramePro::Platform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::DestroyLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10278–10281

```
10280 Вызывает GenericPlatform::DestroyLock(p_os_lock_mem)
```

<a id="sym-1190523"></a>

## FramePro::Platform::TakeLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10284 · function

```
void FramePro::Platform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::TakeLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10284–10287

```
10286 Вызывает GenericPlatform::TakeLock(p_os_lock_mem)
```

<a id="sym-1190524"></a>

## FramePro::Platform::ReleaseLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10290 · function

```
void FramePro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::ReleaseLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10290–10293

```
10292 Вызывает GenericPlatform::ReleaseLock(p_os_lock_mem)
```

<a id="sym-1190525"></a>

## FramePro::Platform::GetLocalTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10296 · function

```
void FramePro::Platform::GetLocalTime(tm * p_tm,const time_t * p_time)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::GetLocalTime с аргументами p_tm, p_time. Сам вызов записан как отдельная инструкция.

AST · строки 10296–10299

```
10298 Вызывает GenericPlatform::GetLocalTime(p_tm, p_time)
```

<a id="sym-1190526"></a>

## FramePro::Platform::GetCurrentProcessId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10302 · function

```
int FramePro::Platform::GetCurrentProcessId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::GetCurrentProcessId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10302–10305

```
10304 Возвращает GenericPlatform::GetCurrentProcessId()
```

<a id="sym-1190527"></a>

## FramePro::Platform::VSPrintf

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10308 · function

```
void FramePro::Platform::VSPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,va_list arg_list)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::VSPrintf с аргументами p_buffer, buffer_size, p_format, arg_list. Сам вызов записан как отдельная инструкция.

AST · строки 10308–10311

```
10310 Вызывает GenericPlatform::VSPrintf(p_buffer, buffer_size, p_format, arg_list)
```

<a id="sym-1190528"></a>

## FramePro::Platform::ToString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10314 · function

```
void FramePro::Platform::ToString(int value,char * p_dest,int dest_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::ToString с аргументами value, p_dest, dest_size. Сам вызов записан как отдельная инструкция.

AST · строки 10314–10317

```
10316 Вызывает GenericPlatform::ToString(value, p_dest, dest_size)
```

<a id="sym-1190529"></a>

## FramePro::Platform::GetCurrentThreadId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10320 · function

```
int FramePro::Platform::GetCurrentThreadId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10320–10323

```
10322 Возвращает ::GetCurrentThreadId()
```

<a id="sym-1190530"></a>

## FramePro::Platform::GetProcessName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10326 · function

```
bool FramePro::Platform::GetProcessName(int process_id,char * p_name,int max_name_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10326–10349

```
10328 Объявляет — HANDLE process = OpenProcess(PROCESS_ALL_ACCESS, true, process_id);
10329 Если (process)
10331   Объявляет — unsigned long result = GetProcessImageFileNameA(process, p_name, max_name_length);
10332   Вызывает CloseHandle(process)
10334   Если (result)
10336     Объявляет — int total_length = (int)strlen(p_name);
10337     Объявляет — char* p_filename = strrchr(p_name, '\\');
10338     Если (p_filename && p_filename[1])
10340       Операция — ++p_filename
10341       Вызывает memmove(p_name, p_filename, p_name + total_length + 1 - p_filename)
10344     Возвращает true
10348 Возвращает false
```

<a id="sym-1190531"></a>

## FramePro::Platform::CreateEventX

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10352 · function

```
void FramePro::Platform::CreateEventX(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::CreateEventX с аргументами p_os_event_mem, os_event_mem_size, initial_state, auto_reset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10352–10355

```
10354 Возвращает GenericPlatform::CreateEventX(p_os_event_mem, os_event_mem_size, initial_state, auto_reset)
```

<a id="sym-1190532"></a>

## FramePro::Platform::DestroyEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10358 · function

```
void FramePro::Platform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::DestroyEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10358–10361

```
10360 Вызывает GenericPlatform::DestroyEvent(p_os_event_mem)
```

<a id="sym-1190533"></a>

## FramePro::Platform::SetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10364 · function

```
void FramePro::Platform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::SetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10364–10367

```
10366 Вызывает GenericPlatform::SetEvent(p_os_event_mem)
```

<a id="sym-1190534"></a>

## FramePro::Platform::ResetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10370 · function

```
void FramePro::Platform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::ResetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10370–10373

```
10372 Вызывает GenericPlatform::ResetEvent(p_os_event_mem)
```

<a id="sym-1190535"></a>

## FramePro::Platform::WaitEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10376 · function

```
int FramePro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::WaitEvent с аргументами p_os_event_mem, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10376–10379

```
10378 Возвращает GenericPlatform::WaitEvent(p_os_event_mem, timeout)
```

<a id="sym-1190536"></a>

## FramePro::Platform::InitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10382 · function

```
bool FramePro::Platform::InitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::InitialiseSocketSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10382–10385

```
10384 Возвращает GenericPlatform::InitialiseSocketSystem()
```

<a id="sym-1190537"></a>

## FramePro::Platform::UninitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10388 · function

```
void FramePro::Platform::UninitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::UninitialiseSocketSystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10388–10391

```
10390 Вызывает GenericPlatform::UninitialiseSocketSystem()
```

<a id="sym-1190538"></a>

## FramePro::Platform::CreateSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10394 · function

```
void FramePro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::CreateSocket с аргументами p_os_socket_mem, os_socket_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 10394–10397

```
10396 Вызывает GenericPlatform::CreateSocket(p_os_socket_mem, os_socket_mem_size)
```

<a id="sym-1190539"></a>

## FramePro::Platform::DestroySocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10400 · function

```
void FramePro::Platform::DestroySocket(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::DestroySocket с аргументами p_os_socket_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10400–10403

```
10402 Вызывает GenericPlatform::DestroySocket(p_os_socket_mem)
```

<a id="sym-1190540"></a>

## FramePro::Platform::DisconnectSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10406 · function

```
void FramePro::Platform::DisconnectSocket(void * p_os_socket_mem,bool stop_listening)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::DisconnectSocket с аргументами p_os_socket_mem, stop_listening. Сам вызов записан как отдельная инструкция.

AST · строки 10406–10409

```
10408 Вызывает GenericPlatform::DisconnectSocket(p_os_socket_mem, stop_listening)
```

<a id="sym-1190541"></a>

## FramePro::Platform::StartSocketListening

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10412 · function

```
bool FramePro::Platform::StartSocketListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::StartSocketListening с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10412–10415

```
10414 Возвращает GenericPlatform::StartSocketListening(p_os_socket_mem)
```

<a id="sym-1190542"></a>

## FramePro::Platform::BindSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10418 · function

```
bool FramePro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::BindSocket с аргументами p_os_socket_mem, p_port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10418–10421

```
10420 Возвращает GenericPlatform::BindSocket(p_os_socket_mem, p_port)
```

<a id="sym-1190543"></a>

## FramePro::Platform::AcceptSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10424 · function

```
bool FramePro::Platform::AcceptSocket(void * p_source_os_socket_mem,void * p_target_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::AcceptSocket с аргументами p_source_os_socket_mem, p_target_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10424–10427

```
10426 Возвращает GenericPlatform::AcceptSocket(p_source_os_socket_mem, p_target_os_socket_mem)
```

<a id="sym-1190544"></a>

## FramePro::Platform::SocketSend

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10430 · function

```
bool FramePro::Platform::SocketSend(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_sent)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::SocketSend с аргументами p_os_socket_mem, p_buffer, size, bytes_sent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10430–10433

```
10432 Возвращает GenericPlatform::SocketSend(p_os_socket_mem, p_buffer, size, bytes_sent)
```

<a id="sym-1190545"></a>

## FramePro::Platform::SocketReceive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10436 · function

```
bool FramePro::Platform::SocketReceive(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_received)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::SocketReceive с аргументами p_os_socket_mem, p_buffer, size, bytes_received. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10436–10439

```
10438 Возвращает GenericPlatform::SocketReceive(p_os_socket_mem, p_buffer, size, bytes_received)
```

<a id="sym-1190546"></a>

## FramePro::Platform::IsSocketValid

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10442 · function

```
bool FramePro::Platform::IsSocketValid(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::IsSocketValid с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10442–10445

```
10444 Возвращает GenericPlatform::IsSocketValid(p_os_socket_mem)
```

<a id="sym-1190547"></a>

## FramePro::Platform::HandleSocketError

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10448 · function

```
void FramePro::Platform::HandleSocketError()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::HandleSocketError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10448–10451

```
10450 Вызывает GenericPlatform::HandleSocketError()
```

<a id="sym-1190548"></a>

## FramePro::Platform::CreateThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10454 · function

```
bool FramePro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size,ThreadMain p_thread_main,void * p_context,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Возвращает результат GenericPlatform::CreateThread с аргументами  p_os_thread_mem, os_thread_mem_size, p_thread_main, p_context, p_allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10454–10467

```
10461 Возвращает GenericPlatform::CreateThread( p_os_thread_mem, os_thread_mem_size, p_thread_main, p_context, p_allocator)
```

<a id="sym-1190549"></a>

## FramePro::Platform::DestroyThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10470 · function

```
void FramePro::Platform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::DestroyThread с аргументами p_os_thread_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10470–10473

```
10472 Вызывает GenericPlatform::DestroyThread(p_os_thread_mem)
```

<a id="sym-1190550"></a>

## FramePro::Platform::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10476 · function

```
void FramePro::Platform::SetThreadPriority(void * p_os_thread_mem,int priority)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::SetThreadPriority с аргументами p_os_thread_mem, priority. Сам вызов записан как отдельная инструкция.

AST · строки 10476–10479

```
10478 Вызывает GenericPlatform::SetThreadPriority(p_os_thread_mem, priority)
```

<a id="sym-1190551"></a>

## FramePro::Platform::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10482 · function

```
void FramePro::Platform::SetThreadAffinity(void * p_os_thread_mem,int priority)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

Передаёт управление GenericPlatform::SetThreadAffinity с аргументами p_os_thread_mem, priority. Сам вызов записан как отдельная инструкция.

AST · строки 10482–10485

```
10484 Вызывает GenericPlatform::SetThreadAffinity(p_os_thread_mem, priority)
```

<a id="sym-1190552"></a>

## FramePro::Platform::AllocateTLSSlot

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10495 · function

```
uint FramePro::Platform::AllocateTLSSlot()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10495–10498

```
10497 Возвращает 0
```

<a id="sym-1190553"></a>

## FramePro::Platform::GetTLSValue

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10501 · function

```
void * FramePro::Platform::GetTLSValue(uint)
```

AST · строки 10501–10504

```
10503 Возвращает gp_FrameProTLS
```

<a id="sym-1190554"></a>

## FramePro::Platform::SetTLSValue

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10507 · function

```
void FramePro::Platform::SetTLSValue(uint,void * p_value)
```

Выполняет присваивание gp_FrameProTLS из p_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10507–10510

```
10509 Записывает в gp_FrameProTLS значение p_value
```

<a id="sym-1190555"></a>

## FramePro::Platform::GetRecordingFolder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10513 · function

```
void FramePro::Platform::GetRecordingFolder(char * p_path,int max_path_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN
```

AST · строки 10513–10518

```
10515 Вызывает FRAMEPRO_ASSERT(max_path_length)
10516 Вызывает FRAMEPRO_UNREFERENCED(max_path_length)
10517 Записывает в *p_path значение '\0'
```

<a id="sym-1190556"></a>

## FramePro_QueryPerformanceCounter

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10537 · function

```
__int64 FramePro_QueryPerformanceCounter()
```

AST · строки 10537–10542

```
10539 Объявляет — __int64 time;
10540 Вызывает ::QueryPerformanceCounter((LARGE_INTEGER*)&time)
10541 Возвращает time
```

<a id="sym-1190557"></a>

## FramePro::Platform::GetTimerFrequency

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10548 · function

```
int64 FramePro::Platform::GetTimerFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10548–10553

```
10550 Объявляет — int64 frequency = 0;
10551 Вызывает QueryPerformanceFrequency((LARGE_INTEGER*)&frequency)
10552 Возвращает frequency
```

<a id="sym-1190558"></a>

## FramePro::Platform::DebugBreak

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10556 · function

```
void FramePro::Platform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10556–10559

```
10558 Вызывает ::DebugBreak()
```

<a id="sym-1190559"></a>

## FramePro::Platform::GetCore

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10562 · function

```
int FramePro::Platform::GetCore()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10562–10567

```
10564 Объявляет — int cpu_info[4];
10565 Вызывает __cpuid(cpu_info, 1)
10566 Возвращает (cpu_info[1] >> 24) & 0xff
```

<a id="sym-1190560"></a>

## FramePro::Platform::GetPlatformEnum

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10570 · function

```
Platform::Enum FramePro::Platform::GetPlatformEnum()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10570–10573

```
10572 Возвращает Platform::Windows_UWP
```

<a id="sym-1190561"></a>

## FramePro::Platform::CreateContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10576 · function

```
void * FramePro::Platform::CreateContextSwitchRecorder(Allocator *)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10576–10579

```
10578 Возвращает NULL
```

<a id="sym-1190562"></a>

## FramePro::Platform::DestroyContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10582 · function

```
void FramePro::Platform::DestroyContextSwitchRecorder(void *,Allocator *)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10582–10584

```
10583 Пустое тело функции.
```

<a id="sym-1190563"></a>

## FramePro::Platform::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10587 · function

```
bool FramePro::Platform::StartRecordingContextSitches(void *,ContextSwitchCallbackFunction,void *,DynamicString &,Allocator *)
```

AST · строки 10587–10596

```
10594 Вызывает FramePro::DebugWrite("FramePro Warning: Failed to start recording context switches. Context switches may not be supported for this platform\n")
10595 Возвращает false
```

<a id="sym-1190564"></a>

## FramePro::Platform::StopRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10599 · function

```
void FramePro::Platform::StopRecordingContextSitches(void *)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10599–10601

```
10600 Пустое тело функции.
```

<a id="sym-1190565"></a>

## FramePro::Platform::FlushContextSwitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10604 · function

```
void FramePro::Platform::FlushContextSwitches(void *)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10604–10606

```
10605 Пустое тело функции.
```

<a id="sym-1190566"></a>

## FramePro::Platform::EnumerateModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10609 · function

```
void FramePro::Platform::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10609–10614

```
10611 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
10612   Вызывает EnumModulesWindows::EnumerateModules(module_packets, p_allocator)
```

<a id="sym-1190567"></a>

## FramePro::Platform::GetStackTrace

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10617 · function

```
bool FramePro::Platform::GetStackTrace(void **,int &,unsigned int &)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 10617–10620

```
10619 Возвращает false
```

<a id="sym-1190568"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10623 · function

```
FILE * & FramePro::GetOSFile(void * p_os_file_mem)
```

Границы Ctags · строки 10623–10626

```
10625 Возвращает *(FILE**)p_os_file_mem
```

<a id="sym-1190569"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10629 · function

```
FILE * FramePro::GetOSFile(const void * p_os_file_mem)
```

AST · строки 10629–10632

```
10631 Возвращает *(FILE**)p_os_file_mem
```

<a id="sym-1190570"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10635 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10635–10640

```
10637 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FILE*))
10638 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10639 Возвращает fopen_s(&p_file, p_filename, "rb") == 0
```

<a id="sym-1190571"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10643 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10643–10648

```
10645 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FILE*))
10646 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10647 Возвращает _wfopen_s(&p_file, p_filename, L"rb") == 0
```

<a id="sym-1190572"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10651 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10651–10656

```
10653 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FILE*))
10654 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10655 Возвращает fopen_s(&p_file, p_filename, "wb") == 0
```

<a id="sym-1190573"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10659 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10659–10664

```
10661 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FILE*))
10662 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10663 Возвращает _wfopen_s(&p_file, p_filename, L"wb") == 0
```

<a id="sym-1190574"></a>

## FramePro::Platform::CloseFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10667 · function

```
void FramePro::Platform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10667–10672

```
10669 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
10670 Вызывает fclose(p_file)
10671 Записывает в p_file значение NULL
```

<a id="sym-1190575"></a>

## FramePro::Platform::ReadFromFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10675 · function

```
void FramePro::Platform::ReadFromFile(void * p_os_file_mem,void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10675–10679

```
10677 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
10678 Вызывает fread(p_data, size, 1, p_file)
```

<a id="sym-1190576"></a>

## FramePro::Platform::WriteToFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10682 · function

```
void FramePro::Platform::WriteToFile(void * p_os_file_mem,const void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10682–10686

```
10684 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
10685 Вызывает fwrite(p_data, size, 1, p_file)
```

<a id="sym-1190577"></a>

## FramePro::Platform::GetFileSize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10689 · function

```
int FramePro::Platform::GetFileSize(const void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10689–10697

```
10691 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
10692 Объявляет — int pos = ftell(p_file);
10693 Вызывает fseek(p_file, 0, SEEK_END)
10694 Объявляет — int size = ftell(p_file);
10695 Вызывает fseek(p_file, pos, SEEK_SET)
10696 Возвращает size
```

<a id="sym-1190578"></a>

## FramePro::Platform::DebugWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10700 · function

```
void FramePro::Platform::DebugWrite(const char * p_string)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::DebugWrite с аргументами p_string. Сам вызов записан как отдельная инструкция.

AST · строки 10700–10703

```
10702 Вызывает GenericPlatform::DebugWrite(p_string)
```

<a id="sym-1190579"></a>

## FramePro::Platform::CreateLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10706 · function

```
void FramePro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::CreateLock с аргументами p_os_lock_mem, os_lock_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 10706–10709

```
10708 Вызывает GenericPlatform::CreateLock(p_os_lock_mem, os_lock_mem_size)
```

<a id="sym-1190580"></a>

## FramePro::Platform::DestroyLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10712 · function

```
void FramePro::Platform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::DestroyLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10712–10715

```
10714 Вызывает GenericPlatform::DestroyLock(p_os_lock_mem)
```

<a id="sym-1190581"></a>

## FramePro::Platform::TakeLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10718 · function

```
void FramePro::Platform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::TakeLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10718–10721

```
10720 Вызывает GenericPlatform::TakeLock(p_os_lock_mem)
```

<a id="sym-1190582"></a>

## FramePro::Platform::ReleaseLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10724 · function

```
void FramePro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::ReleaseLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10724–10727

```
10726 Вызывает GenericPlatform::ReleaseLock(p_os_lock_mem)
```

<a id="sym-1190583"></a>

## FramePro::Platform::GetLocalTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10730 · function

```
void FramePro::Platform::GetLocalTime(tm * p_tm,const time_t * p_time)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::GetLocalTime с аргументами p_tm, p_time. Сам вызов записан как отдельная инструкция.

AST · строки 10730–10733

```
10732 Вызывает GenericPlatform::GetLocalTime(p_tm, p_time)
```

<a id="sym-1190584"></a>

## FramePro::Platform::GetCurrentProcessId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10736 · function

```
int FramePro::Platform::GetCurrentProcessId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::GetCurrentProcessId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10736–10739

```
10738 Возвращает GenericPlatform::GetCurrentProcessId()
```

<a id="sym-1190585"></a>

## FramePro::Platform::VSPrintf

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10742 · function

```
void FramePro::Platform::VSPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,va_list arg_list)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::VSPrintf с аргументами p_buffer, buffer_size, p_format, arg_list. Сам вызов записан как отдельная инструкция.

AST · строки 10742–10745

```
10744 Вызывает GenericPlatform::VSPrintf(p_buffer, buffer_size, p_format, arg_list)
```

<a id="sym-1190586"></a>

## FramePro::Platform::ToString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10748 · function

```
void FramePro::Platform::ToString(int value,char * p_dest,int dest_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::ToString с аргументами value, p_dest, dest_size. Сам вызов записан как отдельная инструкция.

AST · строки 10748–10751

```
10750 Вызывает GenericPlatform::ToString(value, p_dest, dest_size)
```

<a id="sym-1190587"></a>

## FramePro::Platform::GetCurrentThreadId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10754 · function

```
int FramePro::Platform::GetCurrentThreadId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10754–10757

```
10756 Возвращает ::GetCurrentThreadId()
```

<a id="sym-1190588"></a>

## FramePro::Platform::GetProcessName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10760 · function

```
bool FramePro::Platform::GetProcessName(int process_id,char * p_name,int max_name_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10760–10783

```
10762 Объявляет — HANDLE process = OpenProcess(PROCESS_ALL_ACCESS, true, process_id);
10763 Если (process)
10765   Объявляет — unsigned long result = GetProcessImageFileNameA(process, p_name, max_name_length);
10766   Вызывает CloseHandle(process)
10768   Если (result)
10770     Объявляет — int total_length = (int)strlen(p_name);
10771     Объявляет — char* p_filename = strrchr(p_name, '\\');
10772     Если (p_filename && p_filename[1])
10774       Операция — ++p_filename
10775       Вызывает memmove(p_name, p_filename, p_name + total_length + 1 - p_filename)
10778     Возвращает true
10782 Возвращает false
```

<a id="sym-1190589"></a>

## FramePro::Platform::CreateEventX

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10786 · function

```
void FramePro::Platform::CreateEventX(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::CreateEventX с аргументами p_os_event_mem, os_event_mem_size, initial_state, auto_reset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10786–10789

```
10788 Возвращает GenericPlatform::CreateEventX(p_os_event_mem, os_event_mem_size, initial_state, auto_reset)
```

<a id="sym-1190590"></a>

## FramePro::Platform::DestroyEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10792 · function

```
void FramePro::Platform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::DestroyEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10792–10795

```
10794 Вызывает GenericPlatform::DestroyEvent(p_os_event_mem)
```

<a id="sym-1190591"></a>

## FramePro::Platform::SetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10798 · function

```
void FramePro::Platform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::SetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10798–10801

```
10800 Вызывает GenericPlatform::SetEvent(p_os_event_mem)
```

<a id="sym-1190592"></a>

## FramePro::Platform::ResetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10804 · function

```
void FramePro::Platform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::ResetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10804–10807

```
10806 Вызывает GenericPlatform::ResetEvent(p_os_event_mem)
```

<a id="sym-1190593"></a>

## FramePro::Platform::WaitEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10810 · function

```
int FramePro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::WaitEvent с аргументами p_os_event_mem, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10810–10813

```
10812 Возвращает GenericPlatform::WaitEvent(p_os_event_mem, timeout)
```

<a id="sym-1190594"></a>

## FramePro::Platform::InitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10816 · function

```
bool FramePro::Platform::InitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::InitialiseSocketSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10816–10819

```
10818 Возвращает GenericPlatform::InitialiseSocketSystem()
```

<a id="sym-1190595"></a>

## FramePro::Platform::UninitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10822 · function

```
void FramePro::Platform::UninitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::UninitialiseSocketSystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10822–10825

```
10824 Вызывает GenericPlatform::UninitialiseSocketSystem()
```

<a id="sym-1190596"></a>

## FramePro::Platform::CreateSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10828 · function

```
void FramePro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::CreateSocket с аргументами p_os_socket_mem, os_socket_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 10828–10831

```
10830 Вызывает GenericPlatform::CreateSocket(p_os_socket_mem, os_socket_mem_size)
```

<a id="sym-1190597"></a>

## FramePro::Platform::DestroySocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10834 · function

```
void FramePro::Platform::DestroySocket(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::DestroySocket с аргументами p_os_socket_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10834–10837

```
10836 Вызывает GenericPlatform::DestroySocket(p_os_socket_mem)
```

<a id="sym-1190598"></a>

## FramePro::Platform::DisconnectSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10840 · function

```
void FramePro::Platform::DisconnectSocket(void * p_os_socket_mem,bool stop_listening)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::DisconnectSocket с аргументами p_os_socket_mem, stop_listening. Сам вызов записан как отдельная инструкция.

AST · строки 10840–10843

```
10842 Вызывает GenericPlatform::DisconnectSocket(p_os_socket_mem, stop_listening)
```

<a id="sym-1190599"></a>

## FramePro::Platform::StartSocketListening

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10846 · function

```
bool FramePro::Platform::StartSocketListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::StartSocketListening с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10846–10849

```
10848 Возвращает GenericPlatform::StartSocketListening(p_os_socket_mem)
```

<a id="sym-1190600"></a>

## FramePro::Platform::BindSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10852 · function

```
bool FramePro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::BindSocket с аргументами p_os_socket_mem, p_port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10852–10855

```
10854 Возвращает GenericPlatform::BindSocket(p_os_socket_mem, p_port)
```

<a id="sym-1190601"></a>

## FramePro::Platform::AcceptSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10858 · function

```
bool FramePro::Platform::AcceptSocket(void * p_source_os_socket_mem,void * p_target_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::AcceptSocket с аргументами p_source_os_socket_mem, p_target_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10858–10861

```
10860 Возвращает GenericPlatform::AcceptSocket(p_source_os_socket_mem, p_target_os_socket_mem)
```

<a id="sym-1190602"></a>

## FramePro::Platform::SocketSend

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10864 · function

```
bool FramePro::Platform::SocketSend(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_sent)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::SocketSend с аргументами p_os_socket_mem, p_buffer, size, bytes_sent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10864–10867

```
10866 Возвращает GenericPlatform::SocketSend(p_os_socket_mem, p_buffer, size, bytes_sent)
```

<a id="sym-1190603"></a>

## FramePro::Platform::SocketReceive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10870 · function

```
bool FramePro::Platform::SocketReceive(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_received)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::SocketReceive с аргументами p_os_socket_mem, p_buffer, size, bytes_received. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10870–10873

```
10872 Возвращает GenericPlatform::SocketReceive(p_os_socket_mem, p_buffer, size, bytes_received)
```

<a id="sym-1190604"></a>

## FramePro::Platform::IsSocketValid

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10876 · function

```
bool FramePro::Platform::IsSocketValid(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::IsSocketValid с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10876–10879

```
10878 Возвращает GenericPlatform::IsSocketValid(p_os_socket_mem)
```

<a id="sym-1190605"></a>

## FramePro::Platform::HandleSocketError

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10882 · function

```
void FramePro::Platform::HandleSocketError()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::HandleSocketError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10882–10885

```
10884 Вызывает GenericPlatform::HandleSocketError()
```

<a id="sym-1190606"></a>

## FramePro::Platform::CreateThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10888 · function

```
bool FramePro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size,ThreadMain p_thread_main,void * p_context,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Возвращает результат GenericPlatform::CreateThread с аргументами  p_os_thread_mem, os_thread_mem_size, p_thread_main, p_context, p_allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10888–10901

```
10895 Возвращает GenericPlatform::CreateThread( p_os_thread_mem, os_thread_mem_size, p_thread_main, p_context, p_allocator)
```

<a id="sym-1190607"></a>

## FramePro::Platform::DestroyThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10904 · function

```
void FramePro::Platform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::DestroyThread с аргументами p_os_thread_mem. Сам вызов записан как отдельная инструкция.

AST · строки 10904–10907

```
10906 Вызывает GenericPlatform::DestroyThread(p_os_thread_mem)
```

<a id="sym-1190608"></a>

## FramePro::Platform::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10910 · function

```
void FramePro::Platform::SetThreadPriority(void * p_os_thread_mem,int priority)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::SetThreadPriority с аргументами p_os_thread_mem, priority. Сам вызов записан как отдельная инструкция.

AST · строки 10910–10913

```
10912 Вызывает GenericPlatform::SetThreadPriority(p_os_thread_mem, priority)
```

<a id="sym-1190609"></a>

## FramePro::Platform::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10916 · function

```
void FramePro::Platform::SetThreadAffinity(void * p_os_thread_mem,int priority)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

Передаёт управление GenericPlatform::SetThreadAffinity с аргументами p_os_thread_mem, priority. Сам вызов записан как отдельная инструкция.

AST · строки 10916–10919

```
10918 Вызывает GenericPlatform::SetThreadAffinity(p_os_thread_mem, priority)
```

<a id="sym-1190610"></a>

## FramePro::Platform::AllocateTLSSlot

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10929 · function

```
uint FramePro::Platform::AllocateTLSSlot()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10929–10932

```
10931 Возвращает 0
```

<a id="sym-1190611"></a>

## FramePro::Platform::GetTLSValue

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10935 · function

```
void * FramePro::Platform::GetTLSValue(uint)
```

AST · строки 10935–10938

```
10937 Возвращает gp_FrameProTLS
```

<a id="sym-1190612"></a>

## FramePro::Platform::SetTLSValue

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10941 · function

```
void FramePro::Platform::SetTLSValue(uint,void * p_value)
```

Выполняет присваивание gp_FrameProTLS из p_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10941–10944

```
10943 Записывает в gp_FrameProTLS значение p_value
```

<a id="sym-1190613"></a>

## FramePro::Platform::GetRecordingFolder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10947 · function

```
void FramePro::Platform::GetRecordingFolder(char * p_path,int max_path_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP
```

AST · строки 10947–10951

```
10949 Вызывает FRAMEPRO_ASSERT(max_path_length)
10950 Записывает в *p_path значение '\0'
```

<a id="sym-1190614"></a>

## FramePro::UnwindCallback

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10977 · function

```
_Unwind_Reason_Code FramePro::UnwindCallback(struct _Unwind_Context * p_context,void * p_arg)
```

AST · строки 10977–10989

```
10979 Объявляет — BacktraceState* p_state = static_cast<BacktraceState*>(p_arg);
10980 Объявляет — uintptr_t p_instr_ptr = _Unwind_GetIP(p_context);
10981 Если (p_instr_ptr)
10983   Если (p_state->mp_Current == p_state->mp_End)
10984     Возвращает _URC_END_OF_STACK
10985   Иначе
10986     Записывает в *p_state->mp_Current++ значение reinterpret_cast<void*>(p_instr_ptr)
10988 Возвращает _URC_NO_REASON
```

<a id="sym-1190615"></a>

## FramePro::backtrace

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 10992 · function

```
size_t FramePro::backtrace(void ** p_buffer,size_t buffer_size)
```

AST · строки 10992–10998

```
10994 Объявляет — BacktraceState state = {p_buffer, p_buffer + buffer_size};
10995 Вызывает _Unwind_Backtrace(UnwindCallback, &state)
10997 Возвращает state.mp_Current - p_buffer
```

<a id="sym-1190616"></a>

## FramePro::Platform::GetTimerFrequency

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11001 · function

```
int64 FramePro::Platform::GetTimerFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11001–11004

```
11003 Возвращает 1000000000
```

<a id="sym-1190617"></a>

## FramePro::Platform::DebugBreak

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11007 · function

```
void FramePro::Platform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление raise с аргументами SIGTRAP. Сам вызов записан как отдельная инструкция.

AST · строки 11007–11010

```
11009 Вызывает raise(SIGTRAP)
```

<a id="sym-1190618"></a>

## FramePro::Platform::GetCore

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11013 · function

```
int FramePro::Platform::GetCore()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат sched_getcpu без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11013–11016

```
11015 Возвращает sched_getcpu()
```

<a id="sym-1190619"></a>

## FramePro::Platform::GetPlatformEnum

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11019 · function

```
Platform::Enum FramePro::Platform::GetPlatformEnum()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11019–11022

```
11021 Возвращает Platform::Android
```

<a id="sym-1190620"></a>

## FramePro::Platform::EnumerateModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11025 · function

```
void FramePro::Platform::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление EnumModulesLinux::EnumerateModules с аргументами module_packets, p_allocator. Сам вызов записан как отдельная инструкция.

AST · строки 11025–11028

```
11027 Вызывает EnumModulesLinux::EnumerateModules(module_packets, p_allocator)
```

<a id="sym-1190621"></a>

## FramePro::Platform::GetStackTrace

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11031 · function

```
bool FramePro::Platform::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11031–11036

```
11033 Записывает в stack_size значение backtrace(stack, FRAMEPRO_STACK_TRACE_SIZE)
11034 Записывает в hash значение GetHashAndStackSize(stack, stack_size)
11035 Возвращает true
```

<a id="sym-1190622"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11039 · function

```
FILE * & FramePro::GetOSFile(void * p_os_file_mem)
```

Границы Ctags · строки 11039–11042

```
11041 Возвращает *(FILE**)p_os_file_mem
```

<a id="sym-1190623"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11045 · function

```
FILE * FramePro::GetOSFile(const void * p_os_file_mem)
```

AST · строки 11045–11048

```
11047 Возвращает *(FILE**)p_os_file_mem
```

<a id="sym-1190624"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11051 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11051–11057

```
11053 Вызывает FRAMEPRO_ASSERT((size_t)os_file_mem_size > sizeof(FILE*))
11054 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11055 Записывает в p_file значение fopen(p_filename, "rb")
11056 Возвращает p_file != NULL
```

<a id="sym-1190625"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11060 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11060–11068

```
11062 Вызывает FRAMEPRO_ASSERT((size_t)os_file_mem_size > sizeof(FILE*))
11063 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11064 Объявляет — char ansi_filename[FRAMEPRO_MAX_PATH];
11065 Вызывает wcstombs(ansi_filename, p_filename, FRAMEPRO_MAX_PATH)
11066 Записывает в p_file значение fopen(ansi_filename, "rb")
11067 Возвращает p_file != 0
```

<a id="sym-1190626"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11071 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11071–11077

```
11073 Вызывает FRAMEPRO_ASSERT((size_t)os_file_mem_size > sizeof(FILE*))
11074 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11075 Записывает в p_file значение fopen(p_filename, "wb")
11076 Возвращает p_file != NULL
```

<a id="sym-1190627"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11080 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11080–11088

```
11082 Вызывает FRAMEPRO_ASSERT((size_t)os_file_mem_size > sizeof(FILE*))
11083 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11084 Объявляет — char ansi_filename[FRAMEPRO_MAX_PATH];
11085 Вызывает wcstombs(ansi_filename, p_filename, FRAMEPRO_MAX_PATH)
11086 Записывает в p_file значение fopen(ansi_filename, "wb")
11087 Возвращает p_file != NULL
```

<a id="sym-1190628"></a>

## FramePro::Platform::CloseFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11091 · function

```
void FramePro::Platform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11091–11096

```
11093 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11094 Вызывает fclose(p_file)
11095 Записывает в p_file значение NULL
```

<a id="sym-1190629"></a>

## FramePro::Platform::ReadFromFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11099 · function

```
void FramePro::Platform::ReadFromFile(void * p_os_file_mem,void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11099–11103

```
11101 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
11102 Вызывает fread(p_data, size, 1, p_file)
```

<a id="sym-1190630"></a>

## FramePro::Platform::WriteToFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11106 · function

```
void FramePro::Platform::WriteToFile(void * p_os_file_mem,const void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11106–11110

```
11108 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
11109 Вызывает fwrite(p_data, size, 1, p_file)
```

<a id="sym-1190631"></a>

## FramePro::Platform::GetFileSize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11113 · function

```
int FramePro::Platform::GetFileSize(const void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11113–11121

```
11115 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
11116 Объявляет — int pos = ftell(p_file);
11117 Вызывает fseek(p_file, 0, SEEK_END)
11118 Объявляет — int size = ftell(p_file);
11119 Вызывает fseek(p_file, pos, SEEK_SET)
11120 Возвращает size
```

<a id="sym-1190632"></a>

## FramePro::Platform::DebugWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11124 · function

```
void FramePro::Platform::DebugWrite(const char * p_string)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::DebugWrite с аргументами p_string. Сам вызов записан как отдельная инструкция.

AST · строки 11124–11127

```
11126 Вызывает GenericPlatform::DebugWrite(p_string)
```

<a id="sym-1190633"></a>

## FramePro::Platform::CreateLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11130 · function

```
void FramePro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::CreateLock с аргументами p_os_lock_mem, os_lock_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 11130–11133

```
11132 Вызывает GenericPlatform::CreateLock(p_os_lock_mem, os_lock_mem_size)
```

<a id="sym-1190634"></a>

## FramePro::Platform::DestroyLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11136 · function

```
void FramePro::Platform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::DestroyLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11136–11139

```
11138 Вызывает GenericPlatform::DestroyLock(p_os_lock_mem)
```

<a id="sym-1190635"></a>

## FramePro::Platform::TakeLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11142 · function

```
void FramePro::Platform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::TakeLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11142–11145

```
11144 Вызывает GenericPlatform::TakeLock(p_os_lock_mem)
```

<a id="sym-1190636"></a>

## FramePro::Platform::ReleaseLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11148 · function

```
void FramePro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::ReleaseLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11148–11151

```
11150 Вызывает GenericPlatform::ReleaseLock(p_os_lock_mem)
```

<a id="sym-1190637"></a>

## FramePro::Platform::GetLocalTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11154 · function

```
void FramePro::Platform::GetLocalTime(tm * p_tm,const time_t * p_time)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::GetLocalTime с аргументами p_tm, p_time. Сам вызов записан как отдельная инструкция.

AST · строки 11154–11157

```
11156 Вызывает GenericPlatform::GetLocalTime(p_tm, p_time)
```

<a id="sym-1190638"></a>

## FramePro::Platform::GetCurrentProcessId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11160 · function

```
int FramePro::Platform::GetCurrentProcessId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::GetCurrentProcessId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11160–11163

```
11162 Возвращает GenericPlatform::GetCurrentProcessId()
```

<a id="sym-1190639"></a>

## FramePro::Platform::VSPrintf

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11166 · function

```
void FramePro::Platform::VSPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,va_list arg_list)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::VSPrintf с аргументами p_buffer, buffer_size, p_format, arg_list. Сам вызов записан как отдельная инструкция.

AST · строки 11166–11169

```
11168 Вызывает GenericPlatform::VSPrintf(p_buffer, buffer_size, p_format, arg_list)
```

<a id="sym-1190640"></a>

## FramePro::Platform::ToString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11172 · function

```
void FramePro::Platform::ToString(int value,char * p_dest,int dest_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::ToString с аргументами value, p_dest, dest_size. Сам вызов записан как отдельная инструкция.

AST · строки 11172–11175

```
11174 Вызывает GenericPlatform::ToString(value, p_dest, dest_size)
```

<a id="sym-1190641"></a>

## FramePro::Platform::GetCurrentThreadId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11178 · function

```
int FramePro::Platform::GetCurrentThreadId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат gettid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11178–11181

```
11180 Возвращает gettid()
```

<a id="sym-1190642"></a>

## FramePro::Platform::GetProcessName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11184 · function

```
bool FramePro::Platform::GetProcessName(int process_id,char * p_name,int max_name_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::GetProcessName с аргументами process_id, p_name, max_name_length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11184–11187

```
11186 Возвращает GenericPlatform::GetProcessName(process_id, p_name, max_name_length)
```

<a id="sym-1190643"></a>

## FramePro::Platform::CreateEventX

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11190 · function

```
void FramePro::Platform::CreateEventX(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::CreateEventX с аргументами p_os_event_mem, os_event_mem_size, initial_state, auto_reset. Сам вызов записан как отдельная инструкция.

AST · строки 11190–11193

```
11192 Вызывает GenericPlatform::CreateEventX(p_os_event_mem, os_event_mem_size, initial_state, auto_reset)
```

<a id="sym-1190644"></a>

## FramePro::Platform::DestroyEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11196 · function

```
void FramePro::Platform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::DestroyEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11196–11199

```
11198 Вызывает GenericPlatform::DestroyEvent(p_os_event_mem)
```

<a id="sym-1190645"></a>

## FramePro::Platform::SetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11202 · function

```
void FramePro::Platform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::SetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11202–11205

```
11204 Вызывает GenericPlatform::SetEvent(p_os_event_mem)
```

<a id="sym-1190646"></a>

## FramePro::Platform::ResetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11208 · function

```
void FramePro::Platform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::ResetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11208–11211

```
11210 Вызывает GenericPlatform::ResetEvent(p_os_event_mem)
```

<a id="sym-1190647"></a>

## FramePro::Platform::WaitEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11214 · function

```
int FramePro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::WaitEvent с аргументами p_os_event_mem, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11214–11217

```
11216 Возвращает GenericPlatform::WaitEvent(p_os_event_mem, timeout)
```

<a id="sym-1190648"></a>

## FramePro::Platform::CreateSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11220 · function

```
void FramePro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::CreateSocket с аргументами p_os_socket_mem, os_socket_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 11220–11223

```
11222 Вызывает GenericPlatform::CreateSocket(p_os_socket_mem, os_socket_mem_size)
```

<a id="sym-1190649"></a>

## FramePro::Platform::DestroySocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11226 · function

```
void FramePro::Platform::DestroySocket(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::DestroySocket с аргументами p_os_socket_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11226–11229

```
11228 Вызывает GenericPlatform::DestroySocket(p_os_socket_mem)
```

<a id="sym-1190650"></a>

## FramePro::Platform::InitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11232 · function

```
bool FramePro::Platform::InitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::InitialiseSocketSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11232–11235

```
11234 Возвращает GenericPlatform::InitialiseSocketSystem()
```

<a id="sym-1190651"></a>

## FramePro::Platform::UninitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11238 · function

```
void FramePro::Platform::UninitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::UninitialiseSocketSystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11238–11241

```
11240 Вызывает GenericPlatform::UninitialiseSocketSystem()
```

<a id="sym-1190652"></a>

## FramePro::Platform::DisconnectSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11244 · function

```
void FramePro::Platform::DisconnectSocket(void * p_os_socket_mem,bool stop_listening)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::DisconnectSocket с аргументами p_os_socket_mem, stop_listening. Сам вызов записан как отдельная инструкция.

AST · строки 11244–11247

```
11246 Вызывает GenericPlatform::DisconnectSocket(p_os_socket_mem, stop_listening)
```

<a id="sym-1190653"></a>

## FramePro::Platform::StartSocketListening

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11250 · function

```
bool FramePro::Platform::StartSocketListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::StartSocketListening с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11250–11253

```
11252 Возвращает GenericPlatform::StartSocketListening(p_os_socket_mem)
```

<a id="sym-1190654"></a>

## FramePro::Platform::BindSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11256 · function

```
bool FramePro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::BindSocket с аргументами p_os_socket_mem, p_port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11256–11259

```
11258 Возвращает GenericPlatform::BindSocket(p_os_socket_mem, p_port)
```

<a id="sym-1190655"></a>

## FramePro::Platform::AcceptSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11262 · function

```
bool FramePro::Platform::AcceptSocket(void * p_source_os_socket_mem,void * p_target_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::AcceptSocket с аргументами p_source_os_socket_mem, p_target_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11262–11265

```
11264 Возвращает GenericPlatform::AcceptSocket(p_source_os_socket_mem, p_target_os_socket_mem)
```

<a id="sym-1190656"></a>

## FramePro::Platform::SocketSend

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11268 · function

```
bool FramePro::Platform::SocketSend(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_sent)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::SocketSend с аргументами p_os_socket_mem, p_buffer, size, bytes_sent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11268–11271

```
11270 Возвращает GenericPlatform::SocketSend(p_os_socket_mem, p_buffer, size, bytes_sent)
```

<a id="sym-1190657"></a>

## FramePro::Platform::SocketReceive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11274 · function

```
bool FramePro::Platform::SocketReceive(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_received)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::SocketReceive с аргументами p_os_socket_mem, p_buffer, size, bytes_received. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11274–11277

```
11276 Возвращает GenericPlatform::SocketReceive(p_os_socket_mem, p_buffer, size, bytes_received)
```

<a id="sym-1190658"></a>

## FramePro::Platform::IsSocketValid

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11280 · function

```
bool FramePro::Platform::IsSocketValid(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::IsSocketValid с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11280–11283

```
11282 Возвращает GenericPlatform::IsSocketValid(p_os_socket_mem)
```

<a id="sym-1190659"></a>

## FramePro::Platform::HandleSocketError

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11286 · function

```
void FramePro::Platform::HandleSocketError()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::HandleSocketError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11286–11289

```
11288 Вызывает GenericPlatform::HandleSocketError()
```

<a id="sym-1190660"></a>

## FramePro::Platform::CreateThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11292 · function

```
bool FramePro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size,ThreadMain p_thread_main,void * p_context,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::CreateThread с аргументами  p_os_thread_mem, os_thread_mem_size, p_thread_main, p_context, p_allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11292–11305

```
11299 Возвращает GenericPlatform::CreateThread( p_os_thread_mem, os_thread_mem_size, p_thread_main, p_context, p_allocator)
```

<a id="sym-1190661"></a>

## FramePro::Platform::DestroyThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11308 · function

```
void FramePro::Platform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::DestroyThread с аргументами p_os_thread_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11308–11311

```
11310 Вызывает GenericPlatform::DestroyThread(p_os_thread_mem)
```

<a id="sym-1190662"></a>

## FramePro::Platform::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11314 · function

```
void FramePro::Platform::SetThreadPriority(void * p_os_thread_mem,int priority)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::SetThreadPriority с аргументами p_os_thread_mem, priority. Сам вызов записан как отдельная инструкция.

AST · строки 11314–11317

```
11316 Вызывает GenericPlatform::SetThreadPriority(p_os_thread_mem, priority)
```

<a id="sym-1190663"></a>

## FramePro::Platform::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11320 · function

```
void FramePro::Platform::SetThreadAffinity(void * p_os_thread_mem,int affinity)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::SetThreadAffinity с аргументами p_os_thread_mem, affinity. Сам вызов записан как отдельная инструкция.

AST · строки 11320–11323

```
11322 Вызывает GenericPlatform::SetThreadAffinity(p_os_thread_mem, affinity)
```

<a id="sym-1190664"></a>

## FramePro::Platform::AllocateTLSSlot

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11333 · function

```
uint FramePro::Platform::AllocateTLSSlot()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11333–11336

```
11335 Возвращает 0
```

<a id="sym-1190665"></a>

## FramePro::Platform::GetTLSValue

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11339 · function

```
void * FramePro::Platform::GetTLSValue(uint)
```

AST · строки 11339–11342

```
11341 Возвращает gp_FrameProTLS
```

<a id="sym-1190666"></a>

## FramePro::Platform::SetTLSValue

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11345 · function

```
void FramePro::Platform::SetTLSValue(uint,void * p_value)
```

Выполняет присваивание gp_FrameProTLS из p_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11345–11348

```
11347 Записывает в gp_FrameProTLS значение p_value
```

<a id="sym-1190667"></a>

## FramePro::Platform::GetRecordingFolder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11351 · function

```
void FramePro::Platform::GetRecordingFolder(char * p_path,int max_path_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

AST · строки 11351–11355

```
11353 Вызывает FRAMEPRO_ASSERT(max_path_length)
11354 Записывает в *p_path значение '\0'
```

<a id="sym-1190668"></a>

## FramePro::Platform::CreateContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11358 · function

```
void * FramePro::Platform::CreateContextSwitchRecorder(Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Возвращает результат GenericPlatform::CreateContextSwitchRecorder с аргументами p_allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11358–11361

```
11360 Возвращает GenericPlatform::CreateContextSwitchRecorder(p_allocator)
```

<a id="sym-1190669"></a>

## FramePro::Platform::DestroyContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11364 · function

```
void FramePro::Platform::DestroyContextSwitchRecorder(void * p_context_switch_recorder,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::DestroyContextSwitchRecorder с аргументами p_context_switch_recorder, p_allocator. Сам вызов записан как отдельная инструкция.

AST · строки 11364–11367

```
11366 Вызывает GenericPlatform::DestroyContextSwitchRecorder(p_context_switch_recorder, p_allocator)
```

<a id="sym-1190670"></a>

## FramePro::Platform::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11370 · function

```
bool FramePro::Platform::StartRecordingContextSitches(void * p_context_switch_recorder,ContextSwitchCallbackFunction p_callback,void * p_context,DynamicString & error,Allocator *)
```

Возвращает результат GenericPlatform::StartRecordingContextSitches с аргументами  p_context_switch_recorder, p_callback, p_context, error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11370–11382

```
11377 Возвращает GenericPlatform::StartRecordingContextSitches( p_context_switch_recorder, p_callback, p_context, error)
```

<a id="sym-1190671"></a>

## FramePro::Platform::StopRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11385 · function

```
void FramePro::Platform::StopRecordingContextSitches(void * p_context_switch_recorder)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::StopRecordingContextSitches с аргументами p_context_switch_recorder. Сам вызов записан как отдельная инструкция.

AST · строки 11385–11388

```
11387 Вызывает GenericPlatform::StopRecordingContextSitches(p_context_switch_recorder)
```

<a id="sym-1190672"></a>

## FramePro::Platform::FlushContextSwitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11391 · function

```
void FramePro::Platform::FlushContextSwitches(void * p_context_switch_recorder)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID
```

Передаёт управление GenericPlatform::FlushContextSwitches с аргументами p_context_switch_recorder. Сам вызов записан как отдельная инструкция.

AST · строки 11391–11394

```
11393 Вызывает GenericPlatform::FlushContextSwitches(p_context_switch_recorder)
```

<a id="sym-1190673"></a>

## FramePro::Platform::GetTimerFrequency

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11413 · function

```
int64 FramePro::Platform::GetTimerFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11413–11416

```
11415 Возвращает 1000000000
```

<a id="sym-1190674"></a>

## FramePro::Platform::DebugBreak

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11419 · function

```
void FramePro::Platform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление raise с аргументами SIGTRAP. Сам вызов записан как отдельная инструкция.

AST · строки 11419–11422

```
11421 Вызывает raise(SIGTRAP)
```

<a id="sym-1190675"></a>

## FramePro::Platform::GetCore

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11425 · function

```
int FramePro::Platform::GetCore()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат sched_getcpu без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11425–11428

```
11427 Возвращает sched_getcpu()
```

<a id="sym-1190676"></a>

## FramePro::Platform::GetPlatformEnum

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11431 · function

```
Platform::Enum FramePro::Platform::GetPlatformEnum()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11431–11434

```
11433 Возвращает Platform::Linux
```

<a id="sym-1190677"></a>

## FramePro::Platform::EnumerateModules

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11437 · function

```
void FramePro::Platform::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление EnumModulesLinux::EnumerateModules с аргументами module_packets, p_allocator. Сам вызов записан как отдельная инструкция.

AST · строки 11437–11440

```
11439 Вызывает EnumModulesLinux::EnumerateModules(module_packets, p_allocator)
```

<a id="sym-1190678"></a>

## FramePro::Platform::GetStackTrace

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11443 · function

```
bool FramePro::Platform::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11443–11448

```
11445 Записывает в stack_size значение backtrace(stack, FRAMEPRO_STACK_TRACE_SIZE)
11446 Записывает в hash значение GetHashAndStackSize(stack, stack_size)
11447 Возвращает true
```

<a id="sym-1190679"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11451 · function

```
FILE * & FramePro::GetOSFile(void * p_os_file_mem)
```

Границы Ctags · строки 11451–11454

```
11453 Возвращает *(FILE**)p_os_file_mem
```

<a id="sym-1190680"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11457 · function

```
FILE * FramePro::GetOSFile(const void * p_os_file_mem)
```

AST · строки 11457–11460

```
11459 Возвращает *(FILE**)p_os_file_mem
```

<a id="sym-1190681"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11463 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11463–11469

```
11465 Вызывает FRAMEPRO_ASSERT((size_t)os_file_mem_size > sizeof(FILE*))
11466 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11467 Записывает в p_file значение fopen(p_filename, "rb")
11468 Возвращает p_file != NULL
```

<a id="sym-1190682"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11472 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11472–11480

```
11474 Вызывает FRAMEPRO_ASSERT((size_t)os_file_mem_size > sizeof(FILE*))
11475 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11476 Объявляет — char ansi_filename[FRAMEPRO_MAX_PATH];
11477 Вызывает wcstombs(ansi_filename, p_filename, FRAMEPRO_MAX_PATH)
11478 Записывает в p_file значение fopen(ansi_filename, "rb")
11479 Возвращает p_file != 0
```

<a id="sym-1190683"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11483 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11483–11489

```
11485 Вызывает FRAMEPRO_ASSERT((size_t)os_file_mem_size > sizeof(FILE*))
11486 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11487 Записывает в p_file значение fopen(p_filename, "wb")
11488 Возвращает p_file != NULL
```

<a id="sym-1190684"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11492 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11492–11500

```
11494 Вызывает FRAMEPRO_ASSERT((size_t)os_file_mem_size > sizeof(FILE*))
11495 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11496 Объявляет — char ansi_filename[FRAMEPRO_MAX_PATH];
11497 Вызывает wcstombs(ansi_filename, p_filename, FRAMEPRO_MAX_PATH)
11498 Записывает в p_file значение fopen(ansi_filename, "wb")
11499 Возвращает p_file != NULL
```

<a id="sym-1190685"></a>

## FramePro::Platform::CloseFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11503 · function

```
void FramePro::Platform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11503–11508

```
11505 Объявляет — FILE*& p_file = GetOSFile(p_os_file_mem);
11506 Вызывает fclose(p_file)
11507 Записывает в p_file значение NULL
```

<a id="sym-1190686"></a>

## FramePro::Platform::ReadFromFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11511 · function

```
void FramePro::Platform::ReadFromFile(void * p_os_file_mem,void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11511–11515

```
11513 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
11514 Вызывает fread(p_data, size, 1, p_file)
```

<a id="sym-1190687"></a>

## FramePro::Platform::WriteToFile

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11518 · function

```
void FramePro::Platform::WriteToFile(void * p_os_file_mem,const void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11518–11522

```
11520 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
11521 Вызывает fwrite(p_data, size, 1, p_file)
```

<a id="sym-1190688"></a>

## FramePro::Platform::GetFileSize

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11525 · function

```
int FramePro::Platform::GetFileSize(const void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11525–11533

```
11527 Объявляет — FILE* p_file = GetOSFile(p_os_file_mem);
11528 Объявляет — int pos = ftell(p_file);
11529 Вызывает fseek(p_file, 0, SEEK_END)
11530 Объявляет — int size = ftell(p_file);
11531 Вызывает fseek(p_file, pos, SEEK_SET)
11532 Возвращает size
```

<a id="sym-1190689"></a>

## FramePro::Platform::DebugWrite

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11536 · function

```
void FramePro::Platform::DebugWrite(const char * p_string)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::DebugWrite с аргументами p_string. Сам вызов записан как отдельная инструкция.

AST · строки 11536–11539

```
11538 Вызывает GenericPlatform::DebugWrite(p_string)
```

<a id="sym-1190690"></a>

## FramePro::Platform::CreateLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11542 · function

```
void FramePro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::CreateLock с аргументами p_os_lock_mem, os_lock_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 11542–11545

```
11544 Вызывает GenericPlatform::CreateLock(p_os_lock_mem, os_lock_mem_size)
```

<a id="sym-1190691"></a>

## FramePro::Platform::DestroyLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11548 · function

```
void FramePro::Platform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::DestroyLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11548–11551

```
11550 Вызывает GenericPlatform::DestroyLock(p_os_lock_mem)
```

<a id="sym-1190692"></a>

## FramePro::Platform::TakeLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11554 · function

```
void FramePro::Platform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::TakeLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11554–11557

```
11556 Вызывает GenericPlatform::TakeLock(p_os_lock_mem)
```

<a id="sym-1190693"></a>

## FramePro::Platform::ReleaseLock

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11560 · function

```
void FramePro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::ReleaseLock с аргументами p_os_lock_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11560–11563

```
11562 Вызывает GenericPlatform::ReleaseLock(p_os_lock_mem)
```

<a id="sym-1190694"></a>

## FramePro::Platform::GetLocalTime

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11566 · function

```
void FramePro::Platform::GetLocalTime(tm * p_tm,const time_t * p_time)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::GetLocalTime с аргументами p_tm, p_time. Сам вызов записан как отдельная инструкция.

AST · строки 11566–11569

```
11568 Вызывает GenericPlatform::GetLocalTime(p_tm, p_time)
```

<a id="sym-1190695"></a>

## FramePro::Platform::GetCurrentProcessId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11572 · function

```
int FramePro::Platform::GetCurrentProcessId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::GetCurrentProcessId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11572–11575

```
11574 Возвращает GenericPlatform::GetCurrentProcessId()
```

<a id="sym-1190696"></a>

## FramePro::Platform::VSPrintf

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11578 · function

```
void FramePro::Platform::VSPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,va_list arg_list)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::VSPrintf с аргументами p_buffer, buffer_size, p_format, arg_list. Сам вызов записан как отдельная инструкция.

AST · строки 11578–11581

```
11580 Вызывает GenericPlatform::VSPrintf(p_buffer, buffer_size, p_format, arg_list)
```

<a id="sym-1190697"></a>

## FramePro::Platform::ToString

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11584 · function

```
void FramePro::Platform::ToString(int value,char * p_dest,int dest_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::ToString с аргументами value, p_dest, dest_size. Сам вызов записан как отдельная инструкция.

AST · строки 11584–11587

```
11586 Вызывает GenericPlatform::ToString(value, p_dest, dest_size)
```

<a id="sym-1190698"></a>

## FramePro::Platform::GetCurrentThreadId

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11590 · function

```
int FramePro::Platform::GetCurrentThreadId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат syscall с аргументами SYS_gettid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11590–11593

```
11592 Возвращает syscall(SYS_gettid)
```

<a id="sym-1190699"></a>

## FramePro::Platform::GetProcessName

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11596 · function

```
bool FramePro::Platform::GetProcessName(int process_id,char * p_name,int max_name_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::GetProcessName с аргументами process_id, p_name, max_name_length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11596–11599

```
11598 Возвращает GenericPlatform::GetProcessName(process_id, p_name, max_name_length)
```

<a id="sym-1190700"></a>

## FramePro::Platform::CreateEventX

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11602 · function

```
void FramePro::Platform::CreateEventX(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::CreateEventX с аргументами p_os_event_mem, os_event_mem_size, initial_state, auto_reset. Сам вызов записан как отдельная инструкция.

AST · строки 11602–11605

```
11604 Вызывает GenericPlatform::CreateEventX(p_os_event_mem, os_event_mem_size, initial_state, auto_reset)
```

<a id="sym-1190701"></a>

## FramePro::Platform::DestroyEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11608 · function

```
void FramePro::Platform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::DestroyEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11608–11611

```
11610 Вызывает GenericPlatform::DestroyEvent(p_os_event_mem)
```

<a id="sym-1190702"></a>

## FramePro::Platform::SetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11614 · function

```
void FramePro::Platform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::SetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11614–11617

```
11616 Вызывает GenericPlatform::SetEvent(p_os_event_mem)
```

<a id="sym-1190703"></a>

## FramePro::Platform::ResetEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11620 · function

```
void FramePro::Platform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::ResetEvent с аргументами p_os_event_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11620–11623

```
11622 Вызывает GenericPlatform::ResetEvent(p_os_event_mem)
```

<a id="sym-1190704"></a>

## FramePro::Platform::WaitEvent

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11626 · function

```
int FramePro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::WaitEvent с аргументами p_os_event_mem, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11626–11629

```
11628 Возвращает GenericPlatform::WaitEvent(p_os_event_mem, timeout)
```

<a id="sym-1190705"></a>

## FramePro::Platform::CreateSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11632 · function

```
void FramePro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::CreateSocket с аргументами p_os_socket_mem, os_socket_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 11632–11635

```
11634 Вызывает GenericPlatform::CreateSocket(p_os_socket_mem, os_socket_mem_size)
```

<a id="sym-1190706"></a>

## FramePro::Platform::DestroySocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11638 · function

```
void FramePro::Platform::DestroySocket(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::DestroySocket с аргументами p_os_socket_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11638–11641

```
11640 Вызывает GenericPlatform::DestroySocket(p_os_socket_mem)
```

<a id="sym-1190707"></a>

## FramePro::Platform::InitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11644 · function

```
bool FramePro::Platform::InitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::InitialiseSocketSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11644–11647

```
11646 Возвращает GenericPlatform::InitialiseSocketSystem()
```

<a id="sym-1190708"></a>

## FramePro::Platform::UninitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11650 · function

```
void FramePro::Platform::UninitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::UninitialiseSocketSystem без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11650–11653

```
11652 Вызывает GenericPlatform::UninitialiseSocketSystem()
```

<a id="sym-1190709"></a>

## FramePro::Platform::DisconnectSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11656 · function

```
void FramePro::Platform::DisconnectSocket(void * p_os_socket_mem,bool stop_listening)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::DisconnectSocket с аргументами p_os_socket_mem, stop_listening. Сам вызов записан как отдельная инструкция.

AST · строки 11656–11659

```
11658 Вызывает GenericPlatform::DisconnectSocket(p_os_socket_mem, stop_listening)
```

<a id="sym-1190710"></a>

## FramePro::Platform::StartSocketListening

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11662 · function

```
bool FramePro::Platform::StartSocketListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::StartSocketListening с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11662–11665

```
11664 Возвращает GenericPlatform::StartSocketListening(p_os_socket_mem)
```

<a id="sym-1190711"></a>

## FramePro::Platform::BindSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11668 · function

```
bool FramePro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::BindSocket с аргументами p_os_socket_mem, p_port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11668–11671

```
11670 Возвращает GenericPlatform::BindSocket(p_os_socket_mem, p_port)
```

<a id="sym-1190712"></a>

## FramePro::Platform::AcceptSocket

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11674 · function

```
bool FramePro::Platform::AcceptSocket(void * p_source_os_socket_mem,void * p_target_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::AcceptSocket с аргументами p_source_os_socket_mem, p_target_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11674–11677

```
11676 Возвращает GenericPlatform::AcceptSocket(p_source_os_socket_mem, p_target_os_socket_mem)
```

<a id="sym-1190713"></a>

## FramePro::Platform::SocketSend

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11680 · function

```
bool FramePro::Platform::SocketSend(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_sent)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::SocketSend с аргументами p_os_socket_mem, p_buffer, size, bytes_sent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11680–11683

```
11682 Возвращает GenericPlatform::SocketSend(p_os_socket_mem, p_buffer, size, bytes_sent)
```

<a id="sym-1190714"></a>

## FramePro::Platform::SocketReceive

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11686 · function

```
bool FramePro::Platform::SocketReceive(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_received)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::SocketReceive с аргументами p_os_socket_mem, p_buffer, size, bytes_received. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11686–11689

```
11688 Возвращает GenericPlatform::SocketReceive(p_os_socket_mem, p_buffer, size, bytes_received)
```

<a id="sym-1190715"></a>

## FramePro::Platform::IsSocketValid

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11692 · function

```
bool FramePro::Platform::IsSocketValid(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::IsSocketValid с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11692–11695

```
11694 Возвращает GenericPlatform::IsSocketValid(p_os_socket_mem)
```

<a id="sym-1190716"></a>

## FramePro::Platform::HandleSocketError

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11698 · function

```
void FramePro::Platform::HandleSocketError()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::HandleSocketError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11698–11701

```
11700 Вызывает GenericPlatform::HandleSocketError()
```

<a id="sym-1190717"></a>

## FramePro::Platform::CreateThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11704 · function

```
bool FramePro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size,ThreadMain p_thread_main,void * p_context,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::CreateThread с аргументами  p_os_thread_mem, os_thread_mem_size, p_thread_main, p_context, p_allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11704–11717

```
11711 Возвращает GenericPlatform::CreateThread( p_os_thread_mem, os_thread_mem_size, p_thread_main, p_context, p_allocator)
```

<a id="sym-1190718"></a>

## FramePro::Platform::DestroyThread

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11720 · function

```
void FramePro::Platform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::DestroyThread с аргументами p_os_thread_mem. Сам вызов записан как отдельная инструкция.

AST · строки 11720–11723

```
11722 Вызывает GenericPlatform::DestroyThread(p_os_thread_mem)
```

<a id="sym-1190719"></a>

## FramePro::Platform::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11726 · function

```
void FramePro::Platform::SetThreadPriority(void * p_os_thread_mem,int priority)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::SetThreadPriority с аргументами p_os_thread_mem, priority. Сам вызов записан как отдельная инструкция.

AST · строки 11726–11729

```
11728 Вызывает GenericPlatform::SetThreadPriority(p_os_thread_mem, priority)
```

<a id="sym-1190720"></a>

## FramePro::Platform::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11732 · function

```
void FramePro::Platform::SetThreadAffinity(void * p_os_thread_mem,int affinity)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::SetThreadAffinity с аргументами p_os_thread_mem, affinity. Сам вызов записан как отдельная инструкция.

AST · строки 11732–11735

```
11734 Вызывает GenericPlatform::SetThreadAffinity(p_os_thread_mem, affinity)
```

<a id="sym-1190721"></a>

## FramePro::Platform::AllocateTLSSlot

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11745 · function

```
uint FramePro::Platform::AllocateTLSSlot()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11745–11748

```
11747 Возвращает 0
```

<a id="sym-1190722"></a>

## FramePro::Platform::GetTLSValue

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11751 · function

```
void * FramePro::Platform::GetTLSValue(uint)
```

AST · строки 11751–11754

```
11753 Возвращает gp_FrameProTLS
```

<a id="sym-1190723"></a>

## FramePro::Platform::SetTLSValue

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11757 · function

```
void FramePro::Platform::SetTLSValue(uint,void * p_value)
```

Выполняет присваивание gp_FrameProTLS из p_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11757–11760

```
11759 Записывает в gp_FrameProTLS значение p_value
```

<a id="sym-1190724"></a>

## FramePro::Platform::GetRecordingFolder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11763 · function

```
void FramePro::Platform::GetRecordingFolder(char * p_path,int max_path_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

AST · строки 11763–11767

```
11765 Вызывает FRAMEPRO_ASSERT(max_path_length)
11766 Записывает в *p_path значение '\0'
```

<a id="sym-1190725"></a>

## FramePro::Platform::CreateContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11770 · function

```
void * FramePro::Platform::CreateContextSwitchRecorder(Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Возвращает результат GenericPlatform::CreateContextSwitchRecorder с аргументами p_allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11770–11773

```
11772 Возвращает GenericPlatform::CreateContextSwitchRecorder(p_allocator)
```

<a id="sym-1190726"></a>

## FramePro::Platform::DestroyContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11776 · function

```
void FramePro::Platform::DestroyContextSwitchRecorder(void * p_context_switch_recorder,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::DestroyContextSwitchRecorder с аргументами p_context_switch_recorder, p_allocator. Сам вызов записан как отдельная инструкция.

AST · строки 11776–11779

```
11778 Вызывает GenericPlatform::DestroyContextSwitchRecorder(p_context_switch_recorder, p_allocator)
```

<a id="sym-1190727"></a>

## FramePro::Platform::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11782 · function

```
bool FramePro::Platform::StartRecordingContextSitches(void * p_context_switch_recorder,ContextSwitchCallbackFunction p_callback,void * p_context,DynamicString & error,Allocator *)
```

Возвращает результат GenericPlatform::StartRecordingContextSitches с аргументами  p_context_switch_recorder, p_callback, p_context, error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11782–11794

```
11789 Возвращает GenericPlatform::StartRecordingContextSitches( p_context_switch_recorder, p_callback, p_context, error)
```

<a id="sym-1190728"></a>

## FramePro::Platform::StopRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11797 · function

```
void FramePro::Platform::StopRecordingContextSitches(void * p_context_switch_recorder)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::StopRecordingContextSitches с аргументами p_context_switch_recorder. Сам вызов записан как отдельная инструкция.

AST · строки 11797–11800

```
11799 Вызывает GenericPlatform::StopRecordingContextSitches(p_context_switch_recorder)
```

<a id="sym-1190729"></a>

## FramePro::Platform::FlushContextSwitches

Source/Runtime/Core/Private/FramePro/FramePro.cpp, строка 11803 · function

```
void FramePro::Platform::FlushContextSwitches(void * p_context_switch_recorder)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED
#if FRAMEPRO_PLATFORM_UE4 → #elif FRAMEPRO_PLATFORM_WIN → #elif FRAMEPRO_PLATFORM_UWP → #elif FRAMEPRO_PLATFORM_ANDROID → #elif FRAMEPRO_PLATFORM_LINUX
```

Передаёт управление GenericPlatform::FlushContextSwitches с аргументами p_context_switch_recorder. Сам вызов записан как отдельная инструкция.

AST · строки 11803–11806

```
11805 Вызывает GenericPlatform::FlushContextSwitches(p_context_switch_recorder)
```

<a id="sym-1190730"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFramePro,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1190731"></a>

## FFrameProProfilerScope::FFrameProProfilerScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 44 · function

```
FFrameProProfilerScope::FFrameProProfilerScope()
```

AST · строки 44–47

```
45 Инициализирует — : StartTime(0) , StatStringId(0)
47 Пустое тело функции.
```

<a id="sym-1190732"></a>

## FFrameProProfilerScope::BeginScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 49 · function

```
void FFrameProProfilerScope::BeginScope()
```

Передаёт управление FRAMEPRO_GET_CLOCK_COUNT с аргументами StartTime. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает FRAMEPRO_GET_CLOCK_COUNT(StartTime)
```

<a id="sym-1190733"></a>

## FFrameProProfilerScope::BeginScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 54 · function

```
void FFrameProProfilerScope::BeginScope(const ANSICHAR * Text)
```

AST · строки 54–58

```
56 Записывает в StatStringId значение FramePro::RegisterString(Text)
57 Вызывает FRAMEPRO_GET_CLOCK_COUNT(StartTime)
```

<a id="sym-1190734"></a>

## FFrameProProfilerScope::BeginScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 60 · function

```
void FFrameProProfilerScope::BeginScope(const TCHAR * Text)
```

AST · строки 60–65

```
63 Записывает в StatStringId значение FramePro::RegisterString(TCHAR_TO_WCHAR(Text))
64 Вызывает FRAMEPRO_GET_CLOCK_COUNT(StartTime)
```

<a id="sym-1190735"></a>

## FFrameProProfilerScope::EndScopeImpl

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 68 · function

```
void FFrameProProfilerScope::EndScopeImpl(int64 EndTime)
```

AST · строки 68–79

```
70 Объявляет — int64 Duration = EndTime - StartTime;
71 Если (Duration < 0)
73   Вызывает UE_LOGF(LogFramePro, Warning, "Invalid duration scope! Start:%lld End:%lld", StartTime, EndTime)
75 Иначе
75   Если (FramePro::IsConnected() && (Duration > FramePro::GetConditionalScopeMinTime()))
77     Вызывает FramePro::AddTimeSpan(StatStringId, "none", StartTime, EndTime)
```

<a id="sym-1190736"></a>

## FFrameProProfilerScope::EndScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 82 · function

```
void FFrameProProfilerScope::EndScope()
```

AST · строки 82–94

```
84 Объявляет — int64 EndTime;
85 Вызывает FRAMEPRO_GET_CLOCK_COUNT(EndTime)
87 Если (StartTime == 0)
89   Вызывает UE_LOGF(LogFramePro, Warning, "EndScope called before BeginScope!")
90   Завершает вызов без значения
93 Вызывает EndScopeImpl(EndTime)
```

<a id="sym-1190737"></a>

## FFrameProProfilerScope::EndScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 97 · function

```
void FFrameProProfilerScope::EndScope(const ANSICHAR * Override)
```

AST · строки 97–105

```
99 Объявляет — int64 EndTime;
100 Вызывает FRAMEPRO_GET_CLOCK_COUNT(EndTime)
102 Записывает в StatStringId значение FramePro::RegisterString(Override)
104 Вызывает EndScopeImpl(EndTime)
```

<a id="sym-1190738"></a>

## FFrameProProfilerScope::EndScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 108 · function

```
void FFrameProProfilerScope::EndScope(const TCHAR * Override)
```

AST · строки 108–116

```
110 Объявляет — int64 EndTime;
111 Вызывает FRAMEPRO_GET_CLOCK_COUNT(EndTime)
113 Записывает в StatStringId значение FramePro::RegisterString(TCHAR_TO_WCHAR(Override))
115 Вызывает EndScopeImpl(EndTime)
```

<a id="sym-1190739"></a>

## FrameProAllocator::Get

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 124 · function

```
FrameProAllocator & FrameProAllocator::Get()
```

Границы Ctags · строки 124–128

```
126 Объявляет — static FrameProAllocator Instance;
127 Возвращает Instance
```

<a id="sym-1190740"></a>

## FrameProAllocator::GetBaseMalloc

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 130 · function

```
FMalloc * FrameProAllocator::GetBaseMalloc()
```

Применяет унарный оператор & к BaseMalloc и возвращает результат.

AST · строки 130–130

```
130 Возвращает &BaseMalloc
```

<a id="sym-1190741"></a>

## FrameProAllocator::Alloc

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 132 · function

```
void * FrameProAllocator::Alloc(size_t size)
```

AST с фрагментами · строки 132–149

```
134 Объявляет — void* Ptr = nullptr;
135 Операция — UE_AUTORTFM_OPEN { Ptr = BaseMalloc.Malloc(size, DEFAULT_ALIGNMENT); }
141 Вызывает UE_AUTORTFM_ONABORT(=, this)
145 Вызывает this->Free(Ptr)
146 Операция — ;
148 Возвращает Ptr
```

<a id="sym-1190742"></a>

## FrameProAllocator::Free

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 150 · function

```
void FrameProAllocator::Free(void * p)
```

AST с фрагментами · строки 150–156

```
152 Вызывает UE_AUTORTFM_ONCOMMIT(=, this)
154 Вызывает BaseMalloc.Free(p)
155 Операция — ;
```

<a id="sym-1190743"></a>

## FrameProMalloc::Malloc

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 166 · function

```
void * FrameProMalloc::Malloc(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

AST с фрагментами · строки 166–183

```
168 Объявляет — void* Ptr = nullptr;
169 Операция — UE_AUTORTFM_OPEN { Ptr = FrameProAllocator::Get().GetBaseMalloc()->Malloc(Count, Alignment); }
175 Вложенное определение — UE_AUTORTFM_ONABORT(Ptr)
180 Операция — ;
182 Возвращает Ptr
```

<a id="sym-1190744"></a>

## FrameProMalloc::Realloc

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 185 · function

```
void * FrameProMalloc::Realloc(void * Original,SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

AST с фрагментами · строки 185–215

```
187 Объявляет — FMalloc* BaseMalloc = FrameProAllocator::Get().GetBaseMalloc();
190 Если (AutoRTFM::IsClosed())
192   Объявляет — void* Ptr = FrameProMalloc::Malloc(Count, Alignment);
193   Если (!Ptr)
195     Возвращает nullptr
198   Если (Original)
200     Объявляет — SIZE_T OriginalCount = 0;
201     Операция — UE_AUTORTFM_OPEN { BaseMalloc->GetAllocationSize(Original, OriginalCount); }
206     Объявляет — SIZE_T CopyCount = FGenericPlatformMath::Min(Count, OriginalCount);
207     Вызывает FMemory::Memcpy(Ptr, Original, CopyCount)
208     Вызывает FrameProMalloc::Free(Original)
211   Возвращает Ptr
214 Возвращает BaseMalloc->Realloc(Original, Count, Alignment)
```

<a id="sym-1190745"></a>

## FrameProMalloc::Free

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 217 · function

```
void FrameProMalloc::Free(void * Original)
```

AST · строки 217–223

```
219 Вложенное определение — UE_AUTORTFM_ONCOMMIT(Original)
222 Операция — ;
```

<a id="sym-1190746"></a>

## FFrameProProfilerContext::FFrameProProfilerContext

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 231 · function

```
FFrameProProfilerContext::FFrameProProfilerContext()
```

AST · строки 231–239

```
232 Инициализирует — : TThreadSingleton<FFrameProProfilerContext>()
234 Объявляет — const FString& ThreadName = FThreadManager::GetThreadName(ThreadId);
235 Если (ThreadName.Len())
237   Вызывает FramePro::SetThreadName(TCHAR_TO_ANSI(*ThreadName))
```

<a id="sym-1190747"></a>

## FFrameProProfilerContext::PushScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 246 · function

```
void FFrameProProfilerContext::PushScope()
```

AST · строки 246–250

```
248 Вызывает ProfilerScopes.AddDefaulted()
249 Вызывает ProfilerScopes.Last().BeginScope()
```

<a id="sym-1190748"></a>

## FFrameProProfilerContext::PushScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 252 · function

```
void FFrameProProfilerContext::PushScope(const ANSICHAR * Text)
```

AST · строки 252–256

```
254 Вызывает ProfilerScopes.AddDefaulted()
255 Вызывает ProfilerScopes.Last().BeginScope(Text)
```

<a id="sym-1190749"></a>

## FFrameProProfilerContext::PushScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 258 · function

```
void FFrameProProfilerContext::PushScope(const TCHAR * Text)
```

AST · строки 258–262

```
260 Вызывает ProfilerScopes.AddDefaulted()
261 Вызывает ProfilerScopes.Last().BeginScope(Text)
```

<a id="sym-1190750"></a>

## FFrameProProfilerContext::PopScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 264 · function

```
void FFrameProProfilerContext::PopScope()
```

AST · строки 264–271

```
266 Если (ProfilerScopes.Num() > 0)
268   Вызывает ProfilerScopes.Last().EndScope()
269   Вызывает ProfilerScopes.RemoveAt(ProfilerScopes.Num() - 1)
```

<a id="sym-1190751"></a>

## FFrameProProfilerContext::PopScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 273 · function

```
void FFrameProProfilerContext::PopScope(const ANSICHAR * Override)
```

AST · строки 273–280

```
275 Если (ProfilerScopes.Num() > 0)
277   Вызывает ProfilerScopes.Last().EndScope(Override)
278   Вызывает ProfilerScopes.RemoveAt(ProfilerScopes.Num() - 1)
```

<a id="sym-1190752"></a>

## FFrameProProfilerContext::PopScope

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 282 · function

```
void FFrameProProfilerContext::PopScope(const TCHAR * Override)
```

AST · строки 282–289

```
284 Если (ProfilerScopes.Num() > 0)
286   Вызывает ProfilerScopes.Last().EndScope(Override)
287   Вызывает ProfilerScopes.RemoveAt(ProfilerScopes.Num() - 1)
```

<a id="sym-1190753"></a>

## SendCPUStats

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 292 · function

```
void SendCPUStats()
```

AST · строки 292–332

```
294 Вызывает FRAMEPRO_NAMED_SCOPE("FramePro_SendCPUStats")
296 Ветка препроцессора — #if PLATFORM_ANDROID
298   Объявляет — int32 NumCores = FMath::Min(FAndroidMisc::NumberOfCores(), 8);
299   Цикл — for (int32 CoreIdx = 0; CoreIdx < NumCores; CoreIdx++)
301     Объявляет — float Freq = (float)FAndroidMisc::GetCoreFrequency(CoreIdx, FAndroidMisc::ECoreFrequencyProperty::CurrentFrequency) / 1000000.f;
303     Выбор ветви — switch (CoreIdx)
305       Ветка 0
306         Вызывает FRAMEPRO_CUSTOM_STAT("Core0Frequency", Freq, "CPUFreq", "GHz", FRAMEPRO_COLOUR(255,255,255) )
307         Выходит из ближайшего цикла или switch — break;
308       Ветка 1
309         Вызывает FRAMEPRO_CUSTOM_STAT("Core1Frequency", Freq, "CPUFreq", "GHz", FRAMEPRO_COLOUR(255,255,255))
310         Выходит из ближайшего цикла или switch — break;
311       Ветка 2
312         Вызывает FRAMEPRO_CUSTOM_STAT("Core2Frequency", Freq, "CPUFreq", "GHz", FRAMEPRO_COLOUR(255,255,255))
313         Выходит из ближайшего цикла или switch — break;
314       Ветка 3
315         Вызывает FRAMEPRO_CUSTOM_STAT("Core3Frequency", Freq, "CPUFreq", "GHz", FRAMEPRO_COLOUR(255,255,255))
316         Выходит из ближайшего цикла или switch — break;
317       Ветка 4
318         Вызывает FRAMEPRO_CUSTOM_STAT("Core4Frequency", Freq, "CPUFreq", "GHz", FRAMEPRO_COLOUR(255,255,255))
319         Выходит из ближайшего цикла или switch — break;
320       Ветка 5
321         Вызывает FRAMEPRO_CUSTOM_STAT("Core5Frequency", Freq, "CPUFreq", "GHz", FRAMEPRO_COLOUR(255,255,255))
322         Выходит из ближайшего цикла или switch — break;
323       Ветка 6
324         Вызывает FRAMEPRO_CUSTOM_STAT("Core6Frequency", Freq, "CPUFreq", "GHz", FRAMEPRO_COLOUR(255,255,255))
325         Выходит из ближайшего цикла или switch — break;
326       Ветка 7
327         Вызывает FRAMEPRO_CUSTOM_STAT("Core7Frequency", Freq, "CPUFreq", "GHz", FRAMEPRO_COLOUR(255,255,255))
328         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1190754"></a>

## FFrameProProfiler::Initialize

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 342 · function

```
void FFrameProProfiler::Initialize()
```

AST · строки 342–345

```
344 Вызывает FRAMEPRO_SET_ALLOCATOR(&FrameProAllocator::Get())
```

<a id="sym-1190755"></a>

## FFrameProProfiler::TearDown

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 347 · function

```
void FFrameProProfiler::TearDown()
```

AST · строки 347–351

```
349 Записывает в GFrameProEnabled значение false
350 Вызывает FRAMEPRO_SHUTDOWN()
```

<a id="sym-1190756"></a>

## FFrameProProfiler::IsThreadContextReady

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 353 · function

```
bool FFrameProProfiler::IsThreadContextReady()
```

AST · строки 353–356

```
355 Возвращает FFrameProProfilerContext::TryGet() != nullptr
```

<a id="sym-1190757"></a>

## FFrameProProfiler::FrameStart

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 358 · function

```
void FFrameProProfiler::FrameStart()
```

AST · строки 358–402

```
360 Объявляет — static bool bFirstFrame = true;
361 Если (bFirstFrame && GFrameProEnabled)
363   Вызывает UE_LOGF(LogFramePro, Log, "FramePro Support Available")
365   Вызывает FramePro::SendSessionInfo(WTEXT(""), TCHAR_TO_WCHAR(*FString::Printf(TEXT("%d"), FEngineVersion::Current().GetChangelist())))
367   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("GameThread"))
368   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("RenderThread"))
369   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("RenderThread 1"))
370   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("RenderThread 2"))
371   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("RenderThread 3"))
372   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("RenderThread 4"))
373   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("RenderThread 5"))
374   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("RenderThread 6"))
375   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("RenderThread 7"))
376   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("RHIThread"))
377   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("TaskGraphThreadNP 0"))
378   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("TaskGraphThreadNP 1"))
379   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("TaskGraphThreadNP 2"))
380   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("TaskGraphThreadNP 3"))
381   Вызывает FRAMEPRO_THREAD_ORDER(WTEXT("AudioThread"))
383   Записывает в bFirstFrame значение false
386 Если (GFrameProEnabled)
388   Вызывает FramePro::FrameStart()
390   Объявляет — static uint64 LastCollectionTime = FPlatformTime::Cycles64();
391   Объявляет — uint64 CurrentTime = FPlatformTime::Cycles64();
392   Если (GFrameProCPUStatsUpdateRate > 0.0f)
394     Объявляет — bool bUpdateStats = ((FPlatformTime::ToSeconds64(CurrentTime - LastCollectionTime) >= GFrameProCPUStatsUpdateRate));
395     Если (bUpdateStats)
397       Записывает в LastCollectionTime значение CurrentTime
398       Вызывает SendCPUStats()
```

<a id="sym-1190758"></a>

## FFrameProProfiler::PushEvent

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 404 · function

```
void FFrameProProfiler::PushEvent()
```

AST · строки 404–410

```
406 Если (GFrameProEnabled)
408   Вызывает FFrameProProfilerContext::Get().PushScope()
```

<a id="sym-1190759"></a>

## FFrameProProfiler::PushEvent

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 412 · function

```
void FFrameProProfiler::PushEvent(const ANSICHAR * Text)
```

AST · строки 412–418

```
414 Если (GFrameProEnabled)
416   Вызывает FFrameProProfilerContext::Get().PushScope(Text)
```

<a id="sym-1190760"></a>

## FFrameProProfiler::PushEvent

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 420 · function

```
void FFrameProProfiler::PushEvent(const TCHAR * Text)
```

AST · строки 420–426

```
422 Если (GFrameProEnabled)
424   Вызывает FFrameProProfilerContext::Get().PushScope(Text)
```

<a id="sym-1190761"></a>

## FFrameProProfiler::PopEvent

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 428 · function

```
void FFrameProProfiler::PopEvent()
```

AST · строки 428–434

```
430 Если (GFrameProEnabled)
432   Вызывает FFrameProProfilerContext::Get().PopScope()
```

<a id="sym-1190762"></a>

## FFrameProProfiler::PopEvent

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 436 · function

```
void FFrameProProfiler::PopEvent(const TCHAR * Override)
```

AST · строки 436–442

```
438 Если (GFrameProEnabled)
440   Вызывает FFrameProProfilerContext::Get().PopScope(Override)
```

<a id="sym-1190763"></a>

## FFrameProProfiler::PopEvent

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 444 · function

```
void FFrameProProfiler::PopEvent(const ANSICHAR * Override)
```

AST · строки 444–450

```
446 Если (GFrameProEnabled)
448   Вызывает FFrameProProfilerContext::Get().PopScope(Override)
```

<a id="sym-1190764"></a>

## FFrameProProfiler::StartFrameProRecordingFromCommand

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 460 · function

```
void FFrameProProfiler::StartFrameProRecordingFromCommand(const TArray<FString> & Args)
```

AST · строки 460–476

```
462 Объявляет — FString FilenameRoot = FString::Printf(TEXT("ProfilePid%d"), FPlatformProcess::GetCurrentProcessId());
463 Если (Args.Num() > 0 && Args[0].Len() > 0)
465   Записывает в FilenameRoot значение Args[0]
468 Объявляет — bool bAppendDateTime = true;
469 Если (Args.Num() > 1)
472   Вызывает LexTryParseString(bAppendDateTime, *Args[1])
475 Вызывает StartFrameProRecording(FilenameRoot, ScopeMinTimeMicroseconds, bAppendDateTime)
```

<a id="sym-1190765"></a>

## FFrameProProfiler::StartFrameProRecording

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 478 · function

```
FString FFrameProProfiler::StartFrameProRecording(const FString & FilenameRoot,int32 MinScopeTime,bool bAppendDateTime)
```

AST · строки 478–514

```
480 Если (GFrameProIsRecording)
482   Вызывает StopFrameProRecording()
485 Объявляет — FString RelPathName = FPaths::ProfilingDir() + TEXT("FramePro/");
486 Объявляет — bool bSuccess = IFileManager::Get().MakeDirectory(*RelPathName, true);
488 Объявляет — FString Filename;
489 Если (bAppendDateTime)
491   Записывает в Filename значение FString::Printf(TEXT("%s(%s).framepro_recording"), *FilenameRoot, *FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S")))
493 Иначе
495   Записывает в Filename значение FilenameRoot
497 Объявляет — FString OutputFilename = RelPathName + Filename;
499 Вызывает UE_LOGF(LogFramePro, Log, "--- Start Recording To File: %ls", *OutputFilename)
501 Вызывает FramePro::StartRecording(OutputFilename, FParse::Param(FCommandLine::Get(), TEXT("FrameproEnableContextSwitches")), 100 * 1024 * 1024)
502 Вызывает FramePro::SetConditionalScopeMinTimeInMicroseconds(MinScopeTime)
505 Записывает в GFrameProEnabled значение true
508 Операция — ++GCycleStatsShouldEmitNamedEvents
511 Записывает в GFrameProIsRecording значение true
513 Возвращает OutputFilename
```

<a id="sym-1190766"></a>

## FFrameProProfiler::StopFrameProRecording

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 522 · function

```
void FFrameProProfiler::StopFrameProRecording()
```

AST · строки 522–539

```
524 Если (!GFrameProIsRecording)
526   Завершает вызов без значения
529 Вызывает FramePro::StopRecording()
532 Записывает в GCycleStatsShouldEmitNamedEvents значение FMath::Max(0, GCycleStatsShouldEmitNamedEvents - 1)
535 Записывает в GFrameProIsRecording значение false
538 Вызывает UE_LOGF(LogFramePro, Log, "--- Stop Recording")
```

<a id="sym-1190767"></a>

## FFrameProProfiler::IsFrameProRecording

Source/Runtime/Core/Private/FramePro/FrameProProfiler.cpp, строка 547 · function

```
bool FFrameProProfiler::IsFrameProRecording()
```

AST · строки 547–550

```
549 Возвращает GFrameProIsRecording
```

<a id="sym-1190768"></a>

## FramePro::BaseAddressLookupFunction

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 95 · prototype

```
void FramePro::BaseAddressLookupFunction()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190406)

<a id="sym-1190769"></a>

## FramePro::GenericPlatform::GetLocalTime

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 101 · prototype

```
void FramePro::GenericPlatform::GetLocalTime(tm * p_tm,const time_t * p_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190421) · [вариант 2](symbols-1191.md#sym-1190462)

<a id="sym-1190770"></a>

## FramePro::GenericPlatform::VSPrintf

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 102 · prototype

```
void FramePro::GenericPlatform::VSPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,va_list arg_list)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190423) · [вариант 2](symbols-1191.md#sym-1190464)

<a id="sym-1190771"></a>

## FramePro::GenericPlatform::ToString

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 103 · prototype

```
void FramePro::GenericPlatform::ToString(int value,char * p_dest,int)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190424) · [вариант 2](symbols-1191.md#sym-1190465)

<a id="sym-1190772"></a>

## FramePro::GenericPlatform::GetProcessName

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 104 · prototype

```
bool FramePro::GenericPlatform::GetProcessName(int,char *,int)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190466)

<a id="sym-1190773"></a>

## FramePro::GenericPlatform::CreateSocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 105 · prototype

```
void FramePro::GenericPlatform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190436) · [вариант 2](symbols-1191.md#sym-1190475)

<a id="sym-1190774"></a>

## FramePro::GenericPlatform::DestroySocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 106 · prototype

```
void FramePro::GenericPlatform::DestroySocket(void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190437) · [вариант 2](symbols-1191.md#sym-1190476)

<a id="sym-1190775"></a>

## FramePro::GenericPlatform::HandleSocketError

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 107 · prototype

```
void FramePro::GenericPlatform::HandleSocketError()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190431) · [вариант 2](symbols-1191.md#sym-1190479)

Употребления имени в той же области · [строка 9149](symbols-1191.md#sym-1190432) · [строка 9171](symbols-1191.md#sym-1190433) · [строка 9227](symbols-1191.md#sym-1190438) · [строка 9273](symbols-1191.md#sym-1190440)

<a id="sym-1190776"></a>

## FramePro::GenericPlatform::DisconnectSocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 108 · prototype

```
void FramePro::GenericPlatform::DisconnectSocket(void * p_os_socket_mem,bool stop_listening)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190438) · [вариант 2](symbols-1191.md#sym-1190480)

Употребления имени в той же области · [строка 9298](symbols-1191.md#sym-1190440) · [строка 9844](symbols-1191.md#sym-1190482)

<a id="sym-1190777"></a>

## FramePro::GenericPlatform::StartSocketListening

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 109 · prototype

```
bool FramePro::GenericPlatform::StartSocketListening(void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190439) · [вариант 2](symbols-1191.md#sym-1190481)

<a id="sym-1190778"></a>

## FramePro::GenericPlatform::BindSocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 110 · prototype

```
bool FramePro::GenericPlatform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190440) · [вариант 2](symbols-1191.md#sym-1190482)

<a id="sym-1190779"></a>

## FramePro::GenericPlatform::AcceptSocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 111 · prototype

```
bool FramePro::GenericPlatform::AcceptSocket(void * p_source_os_socket_mem,void * p_target_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190441) · [вариант 2](symbols-1191.md#sym-1190483)

<a id="sym-1190780"></a>

## FramePro::GenericPlatform::SocketSend

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 112 · prototype

```
bool FramePro::GenericPlatform::SocketSend(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_sent)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190442) · [вариант 2](symbols-1191.md#sym-1190484)

<a id="sym-1190781"></a>

## FramePro::GenericPlatform::SocketReceive

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 113 · prototype

```
bool FramePro::GenericPlatform::SocketReceive(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_received)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190443) · [вариант 2](symbols-1191.md#sym-1190485)

<a id="sym-1190782"></a>

## FramePro::GenericPlatform::IsSocketValid

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 114 · prototype

```
bool FramePro::GenericPlatform::IsSocketValid(const void * p_os_socket_mem)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1191.md#sym-1190444) · [вариант 2](symbols-1191.md#sym-1190486)

<a id="sym-1190783"></a>

## FramePro::GenericPlatform::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 115 · prototype

```
void FramePro::GenericPlatform::SetThreadAffinity(void *,int)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190492)

<a id="sym-1190784"></a>

## FramePro::GenericPlatform::CreateContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 116 · prototype

```
void * FramePro::GenericPlatform::CreateContextSwitchRecorder(Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190451)

<a id="sym-1190785"></a>

## FramePro::GenericPlatform::DestroyContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 117 · prototype

```
void FramePro::GenericPlatform::DestroyContextSwitchRecorder(void * p_context_switch_recorder,Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190452)

<a id="sym-1190786"></a>

## FramePro::GenericPlatform::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 118 · prototype

```
bool FramePro::GenericPlatform::StartRecordingContextSitches(void * p_context_switch_recorder,Platform::ContextSwitchCallbackFunction p_callback,void * p_context,DynamicString & error)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190453)

<a id="sym-1190787"></a>

## FramePro::GenericPlatform::StopRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 119 · prototype

```
void FramePro::GenericPlatform::StopRecordingContextSitches(void * p_context_switch_recorder)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190454)

<a id="sym-1190788"></a>

## FramePro::GenericPlatform::FlushContextSwitches

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 120 · prototype

```
void FramePro::GenericPlatform::FlushContextSwitches(void * p_context_switch_recorder)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190455)

<a id="sym-1190789"></a>

## FramePro::EnumModulesWindows::EnumerateModules

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 127 · prototype

```
void FramePro::EnumModulesWindows::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190414)

<a id="sym-1190790"></a>

## FramePro::Platform::GetTimerFrequency

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 132 · function

```
int64 FramePro::Platform::GetTimerFrequency()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 132–135

```
134 Возвращает (int64)(1.0 / FPlatformTime::GetSecondsPerCycle64())
```

<a id="sym-1190791"></a>

## FramePro::Platform::DebugBreak

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 138 · function

```
void FramePro::Platform::DebugBreak()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление UE_DEBUG_BREAK без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1190792"></a>

## FramePro::Platform::GetCore

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 144 · function

```
int FramePro::Platform::GetCore()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат FPlatformProcess::GetCurrentCoreNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FPlatformProcess::GetCurrentCoreNumber()
```

<a id="sym-1190793"></a>

## FramePro::Platform::GetPlatformEnum

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 150 · function

```
Platform::Enum FramePro::Platform::GetPlatformEnum()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 150–173

```
153 Ветка препроцессора — #if defined(FRAMEPRO_UNREAL_PLATFORM)
154   Возвращает FRAMEPRO_UNREAL_PLATFORM
156   Ветка препроцессора — #elif PLATFORM_WINDOWS
157     Возвращает Platform::Windows
158     Ветка препроцессора — #elif PLATFORM_LINUX
159       Возвращает Platform::Linux
160       Ветка препроцессора — #elif PLATFORM_UNIX
161         Возвращает Platform::Linux
162         Ветка препроцессора — #elif PLATFORM_ANDROID
163           Возвращает Platform::Android
164           Ветка препроцессора — #elif PLATFORM_MAC
165             Возвращает Platform::Mac
166             Ветка препроцессора — #elif PLATFORM_IOS
167               Возвращает Platform::iOS
168               Ветка препроцессора — #else
170                 Операция — #error unknown platform or FRAMEPRO_UNREAL_PLATFORM not defined
```

<a id="sym-1190794"></a>

## FramePro::Platform::CreateContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 176 · function

```
void * FramePro::Platform::CreateContextSwitchRecorder(Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат GenericPlatform::CreateContextSwitchRecorder с аргументами p_allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает GenericPlatform::CreateContextSwitchRecorder(p_allocator)
```

<a id="sym-1190795"></a>

## FramePro::Platform::DestroyContextSwitchRecorder

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 182 · function

```
void FramePro::Platform::DestroyContextSwitchRecorder(void * p_context_switch_recorder,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::DestroyContextSwitchRecorder с аргументами p_context_switch_recorder, p_allocator. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает GenericPlatform::DestroyContextSwitchRecorder(p_context_switch_recorder, p_allocator)
```

<a id="sym-1190796"></a>

## FramePro::Platform::StartRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 188 · function

```
bool FramePro::Platform::StartRecordingContextSitches(void * p_context_switch_recorder,ContextSwitchCallbackFunction p_callback,void * p_context,DynamicString & error,Allocator * p_allocator)
```

AST · строки 188–202

```
195 Вызывает FRAMEPRO_UNREFERENCED(p_allocator)
197 Возвращает GenericPlatform::StartRecordingContextSitches( p_context_switch_recorder, p_callback, p_context, error)
```

<a id="sym-1190797"></a>

## FramePro::Platform::StopRecordingContextSitches

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 205 · function

```
void FramePro::Platform::StopRecordingContextSitches(void * p_context_switch_recorder)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::StopRecordingContextSitches с аргументами p_context_switch_recorder. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает GenericPlatform::StopRecordingContextSitches(p_context_switch_recorder)
```

<a id="sym-1190798"></a>

## FramePro::Platform::FlushContextSwitches

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 211 · function

```
void FramePro::Platform::FlushContextSwitches(void * p_context_switch_recorder)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::FlushContextSwitches с аргументами p_context_switch_recorder. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает GenericPlatform::FlushContextSwitches(p_context_switch_recorder)
```

<a id="sym-1190799"></a>

## FramePro::FRAMEPRO_ENUM_MODULES_PLATFORM::EnumerateModules

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 218 · prototype

```
void FramePro::FRAMEPRO_ENUM_MODULES_PLATFORM::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1190800"></a>

## FramePro::EnumModulesLinux::EnumerateModules

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 223 · prototype

```
void FramePro::EnumModulesLinux::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

[Разбор связанной реализации](symbols-1191.md#sym-1190409)

<a id="sym-1190801"></a>

## FramePro::Platform::EnumerateModules

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 227 · function

```
void FramePro::Platform::EnumerateModules(Array<ModulePacket * > & module_packets,Allocator * p_allocator)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 227–251

```
229 Ветка препроцессора — #if FRAMEPRO_ENABLE_CALLSTACKS
230   Ветка препроцессора — #if FRAMEPRO_WIN_BASED_PLATFORM
231     Вызывает EnumModulesWindows::EnumerateModules(module_packets, p_allocator)
232     Ветка препроцессора — #elif PLATFORM_LINUX
233       Вызывает EnumModulesLinux::EnumerateModules(module_packets, p_allocator)
234       Ветка препроцессора — #elif defined(FRAMEPRO_ENUM_MODULES_PLATFORM)
235         Вызывает FRAMEPRO_ENUM_MODULES_PLATFORM::EnumerateModules(module_packets, p_allocator)
236         Ветка препроцессора — #else
237           Объявляет — ModulePacket* p_module_packet = (ModulePacket*)p_allocator->Alloc(sizeof(ModulePacket));
238           Если (!p_module_packet)
239             Завершает вызов без значения
241           Вызывает memset(p_module_packet, 0, sizeof(ModulePacket))
243           Записывает в p_module_packet->m_PacketType значение PacketType::ModulePacket
244           Записывает в p_module_packet->m_UseLookupFunctionForBaseAddress значение 1
245           Записывает в p_module_packet->m_ModuleBase значение (int64)BaseAddressLookupFunction
246           Вызывает FCStringAnsi::Strncpy( p_module_packet->m_SymbolFilename, TCHAR_TO_ANSI(FPlatformProcess::ExecutableName(false)), FRAMEPRO_MAX_INLINE_STRING_LENGTH-1 )
248           Вызывает module_packets.Add(p_module_packet)
```

<a id="sym-1190802"></a>

## FramePro::Platform::GetStackTrace

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 254 · function

```
bool FramePro::Platform::GetStackTrace(void ** stack,int & stack_size,unsigned int & hash)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 254–261

```
256 Вызывает FPlatformStackWalk::CaptureStackBackTrace((uint64*)stack, FRAMEPRO_STACK_TRACE_SIZE - 1)
258 Записывает в hash значение GetHashAndStackSize(stack, stack_size)
260 Возвращает true
```

<a id="sym-1190803"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 264 · function

```
FArchive * & FramePro::GetOSFile(void * p_os_file_mem)
```

Границы Ctags · строки 264–267

```
266 Возвращает *(FArchive**)p_os_file_mem
```

<a id="sym-1190804"></a>

## FramePro::GetOSFile

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 270 · function

```
FArchive * FramePro::GetOSFile(const void * p_os_file_mem)
```

AST · строки 270–273

```
272 Возвращает *(FArchive**)p_os_file_mem
```

<a id="sym-1190805"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 276 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 276–285

```
278 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FArchive*))
280 Объявляет — FArchive* p_archive = IFileManager::Get().CreateFileReader(ANSI_TO_TCHAR(p_filename));
282 Записывает в GetOSFile(p_os_file_mem) значение p_archive
284 Возвращает p_archive != NULL
```

<a id="sym-1190806"></a>

## FramePro::Platform::OpenFileForRead

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 288 · function

```
bool FramePro::Platform::OpenFileForRead(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 288–297

```
290 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FArchive*))
292 Объявляет — FArchive* p_archive = IFileManager::Get().CreateFileReader(WCHAR_TO_TCHAR(p_filename));
294 Записывает в GetOSFile(p_os_file_mem) значение p_archive
296 Возвращает p_archive != NULL
```

<a id="sym-1190807"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 300 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const char * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 300–313

```
302 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FArchive*))
304 Ветка препроцессора — #if ALLOW_DEBUG_FILES
305   Объявляет — FArchive* p_archive = IFileManager::Get().CreateDebugFileWriter(ANSI_TO_TCHAR(p_filename));
306   Ветка препроцессора — #else
307     Объявляет — FArchive* p_archive = IFileManager::Get().CreateFileWriter(ANSI_TO_TCHAR(p_filename));
310 Записывает в GetOSFile(p_os_file_mem) значение p_archive
312 Возвращает p_archive != NULL
```

<a id="sym-1190808"></a>

## FramePro::Platform::OpenFileForWrite

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 316 · function

```
bool FramePro::Platform::OpenFileForWrite(void * p_os_file_mem,int os_file_mem_size,const wchar_t * p_filename)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 316–329

```
318 Вызывает FRAMEPRO_ASSERT(os_file_mem_size > sizeof(FArchive*))
320 Ветка препроцессора — #if ALLOW_DEBUG_FILES
321   Объявляет — FArchive* p_archive = IFileManager::Get().CreateDebugFileWriter(WCHAR_TO_TCHAR(p_filename));
322   Ветка препроцессора — #else
323     Объявляет — FArchive* p_archive = IFileManager::Get().CreateFileWriter(WCHAR_TO_TCHAR(p_filename));
326 Записывает в GetOSFile(p_os_file_mem) значение p_archive
328 Возвращает p_archive != NULL
```

<a id="sym-1190809"></a>

## FramePro::Platform::CloseFile

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 332 · function

```
void FramePro::Platform::CloseFile(void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 332–337

```
334 Объявляет — FArchive* p_archive = GetOSFile(p_os_file_mem);
335 Вызывает p_archive->Close()
336 Операция — delete p_archive
```

<a id="sym-1190810"></a>

## FramePro::Platform::ReadFromFile

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 340 · function

```
void FramePro::Platform::ReadFromFile(void * p_os_file_mem,void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 340–343

```
342 Вызывает GetOSFile(p_os_file_mem)->Serialize((uint8*)p_data, size)
```

<a id="sym-1190811"></a>

## FramePro::Platform::WriteToFile

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 346 · function

```
void FramePro::Platform::WriteToFile(void * p_os_file_mem,const void * p_data,size_t size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 346–349

```
348 Вызывает GetOSFile(p_os_file_mem)->Serialize((uint8*)p_data, size)
```

<a id="sym-1190812"></a>

## FramePro::Platform::GetFileSize

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 352 · function

```
int FramePro::Platform::GetFileSize(const void * p_os_file_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 352–355

```
354 Возвращает (int)GetOSFile(p_os_file_mem)->TotalSize()
```

<a id="sym-1190813"></a>

## FramePro::Platform::DebugWrite

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 358 · function

```
void FramePro::Platform::DebugWrite(const char * p_string)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 358–361

```
360 Вызывает FGenericPlatformMisc::LowLevelOutputDebugString(ANSI_TO_TCHAR(p_string))
```

<a id="sym-1190814"></a>

## FramePro::GetOSLock

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 364 · function

```
FCriticalSection & FramePro::GetOSLock(void * p_os_lock_mem)
```

Границы Ctags · строки 364–367

```
366 Возвращает *(FCriticalSection*)p_os_lock_mem
```

<a id="sym-1190815"></a>

## FramePro::Platform::CreateLock

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 370 · function

```
void FramePro::Platform::CreateLock(void * p_os_lock_mem,int os_lock_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 370–374

```
372 Вызывает FRAMEPRO_ASSERT(os_lock_mem_size >= sizeof(FCriticalSection))
373 Операция — new (p_os_lock_mem)FCriticalSection()
```

<a id="sym-1190816"></a>

## FramePro::Platform::DestroyLock

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 377 · function

```
void FramePro::Platform::DestroyLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 377–380

```
379 Вызывает GetOSLock(p_os_lock_mem).~FCriticalSection()
```

<a id="sym-1190817"></a>

## FramePro::Platform::TakeLock

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 383 · function

```
void FramePro::Platform::TakeLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 383–386

```
385 Вызывает GetOSLock(p_os_lock_mem).Lock()
```

<a id="sym-1190818"></a>

## FramePro::Platform::ReleaseLock

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 389 · function

```
void FramePro::Platform::ReleaseLock(void * p_os_lock_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 389–392

```
391 Вызывает GetOSLock(p_os_lock_mem).Unlock()
```

<a id="sym-1190819"></a>

## FramePro::Platform::GetLocalTime

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 395 · function

```
void FramePro::Platform::GetLocalTime(tm * p_tm,const time_t * p_time)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::GetLocalTime с аргументами p_tm, p_time. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает GenericPlatform::GetLocalTime(p_tm, p_time)
```

<a id="sym-1190820"></a>

## FramePro::Platform::GetCurrentProcessId

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 401 · function

```
int FramePro::Platform::GetCurrentProcessId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат FPlatformProcess::GetCurrentProcessId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает FPlatformProcess::GetCurrentProcessId()
```

<a id="sym-1190821"></a>

## FramePro::Platform::VSPrintf

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 407 · function

```
void FramePro::Platform::VSPrintf(char * p_buffer,size_t const buffer_size,const char * p_format,va_list arg_list)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::VSPrintf с аргументами p_buffer, buffer_size, p_format, arg_list. Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает GenericPlatform::VSPrintf(p_buffer, buffer_size, p_format, arg_list)
```

<a id="sym-1190822"></a>

## FramePro::Platform::ToString

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 413 · function

```
void FramePro::Platform::ToString(int value,char * p_dest,int dest_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::ToString с аргументами value, p_dest, dest_size. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает GenericPlatform::ToString(value, p_dest, dest_size)
```

<a id="sym-1190823"></a>

## FramePro::Platform::GetCurrentThreadId

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 419 · function

```
int FramePro::Platform::GetCurrentThreadId()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат FPlatformTLS::GetCurrentThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1190824"></a>

## FramePro::Platform::GetProcessName

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 425 · function

```
bool FramePro::Platform::GetProcessName(int process_id,char * p_name,int max_name_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 425–448

```
428 Ветка препроцессора — #if PLATFORM_DESKTOP
429   Объявляет — FString ProcessNameOrPath = FPlatformProcess::GetApplicationName((uint32)process_id);
430   Ветка препроцессора — #else
431     Объявляет — FString ProcessNameOrPath = FPlatformProcess::ExecutableName();
433 Если (ProcessNameOrPath.IsEmpty())
435   Возвращает false
438 Объявляет — FString ProcessName = FPaths::GetCleanFilename(ProcessNameOrPath);
439 Объявляет — const auto p_process_name = StringCast<ANSICHAR>(*ProcessName);
441 Объявляет — size_t length = strlen(p_process_name.Get());
442 Объявляет — size_t max_length = max_name_length - 1;
444 Объявляет — int copy_length = length < max_length ? length : max_length;
445 Вызывает FCStringAnsi::Strncpy(p_name, p_process_name.Get(), copy_length)
447 Возвращает true
```

<a id="sym-1190825"></a>

## FramePro::GetOSEvent

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 451 · function

```
FEvent * & FramePro::GetOSEvent(void * p_os_event_mem)
```

Границы Ctags · строки 451–454

```
453 Возвращает *(FEvent**)p_os_event_mem
```

<a id="sym-1190826"></a>

## FramePro::Platform::CreateEventX

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 457 · function

```
void FramePro::Platform::CreateEventX(void * p_os_event_mem,int os_event_mem_size,bool initial_state,bool auto_reset)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST с фрагментами · строки 457–485

```
460 Объявляет — FEvent* p_event;
461 Если (FPlatformProcess::SupportsMultithreading())
463   Записывает в p_event значение FPlatformProcess::GetSynchEventFromPool(!auto_reset)
465 Иначе
467   Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
468   Ветка препроцессора — #if PLATFORM_WINDOWS
469     Записывает в p_event значение new FEventWin()
470     Вызывает p_event->Create(!auto_reset)
471     Ветка препроцессора — #elif PLATFORM_USE_PTHREADS
472       Записывает в p_event значение new FPThreadEvent()
473       Вызывает p_event->Create(!auto_reset)
474       Ветка препроцессора — #else
475         Вызывает checkf(false, TEXT("unsupported platform for -nothreading"))
476         Завершает вызов без значения
478   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
481 Записывает в GetOSEvent(p_os_event_mem) значение p_event
483 Если (initial_state)
484   Вызывает SetEvent(p_os_event_mem)
```

<a id="sym-1190827"></a>

## FramePro::Platform::DestroyEvent

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 488 · function

```
void FramePro::Platform::DestroyEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 488–502

```
490 Объявляет — FEvent* p_event = GetOSEvent(p_os_event_mem);
492 Если (FPlatformProcess::SupportsMultithreading())
494   Вызывает FPlatformProcess::ReturnSynchEventToPool(p_event)
496 Иначе
498   Операция — delete p_event
501 Записывает в GetOSEvent(p_os_event_mem) значение nullptr
```

<a id="sym-1190828"></a>

## FramePro::Platform::SetEvent

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 505 · function

```
void FramePro::Platform::SetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 505–508

```
507 Вызывает GetOSEvent(p_os_event_mem)->Trigger()
```

<a id="sym-1190829"></a>

## FramePro::Platform::ResetEvent

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 511 · function

```
void FramePro::Platform::ResetEvent(void * p_os_event_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 511–514

```
513 Вызывает GetOSEvent(p_os_event_mem)->Reset()
```

<a id="sym-1190830"></a>

## FramePro::Platform::WaitEvent

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 517 · function

```
int FramePro::Platform::WaitEvent(void * p_os_event_mem,int timeout)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 517–521

```
519 Объявляет — FEvent* p_event = GetOSEvent(p_os_event_mem);
520 Возвращает (timeout==-1) ? p_event->Wait(MAX_uint32, !FramePro::IsConnected()) : p_event->Wait(timeout, !FramePro::IsConnected())
```

<a id="sym-1190831"></a>

## FramePro::Platform::InitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 524 · function

```
bool FramePro::Platform::InitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 524–528

```
527 Возвращает true
```

<a id="sym-1190832"></a>

## FramePro::Platform::UninitialiseSocketSystem

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 531 · function

```
void FramePro::Platform::UninitialiseSocketSystem()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 531–534

```
532 Пустое тело функции.
```

<a id="sym-1190833"></a>

## FramePro::Platform::CreateSocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 537 · function

```
void FramePro::Platform::CreateSocket(void * p_os_socket_mem,int os_socket_mem_size)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::CreateSocket с аргументами p_os_socket_mem, os_socket_mem_size. Сам вызов записан как отдельная инструкция.

AST · строки 537–540

```
539 Вызывает GenericPlatform::CreateSocket(p_os_socket_mem, os_socket_mem_size)
```

<a id="sym-1190834"></a>

## FramePro::Platform::DestroySocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 543 · function

```
void FramePro::Platform::DestroySocket(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::DestroySocket с аргументами p_os_socket_mem. Сам вызов записан как отдельная инструкция.

AST · строки 543–546

```
545 Вызывает GenericPlatform::DestroySocket(p_os_socket_mem)
```

<a id="sym-1190835"></a>

## FramePro::Platform::DisconnectSocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 549 · function

```
void FramePro::Platform::DisconnectSocket(void * p_os_socket_mem,bool stop_listening)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::DisconnectSocket с аргументами p_os_socket_mem, stop_listening. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает GenericPlatform::DisconnectSocket(p_os_socket_mem, stop_listening)
```

<a id="sym-1190836"></a>

## FramePro::Platform::StartSocketListening

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 555 · function

```
bool FramePro::Platform::StartSocketListening(void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат GenericPlatform::StartSocketListening с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает GenericPlatform::StartSocketListening(p_os_socket_mem)
```

<a id="sym-1190837"></a>

## FramePro::Platform::BindSocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 561 · function

```
bool FramePro::Platform::BindSocket(void * p_os_socket_mem,const char * p_port)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат GenericPlatform::BindSocket с аргументами p_os_socket_mem, p_port. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает GenericPlatform::BindSocket(p_os_socket_mem, p_port)
```

<a id="sym-1190838"></a>

## FramePro::Platform::AcceptSocket

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 567 · function

```
bool FramePro::Platform::AcceptSocket(void * p_source_os_socket_mem,void * p_target_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат GenericPlatform::AcceptSocket с аргументами p_source_os_socket_mem, p_target_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–570

```
569 Возвращает GenericPlatform::AcceptSocket(p_source_os_socket_mem, p_target_os_socket_mem)
```

<a id="sym-1190839"></a>

## FramePro::Platform::SocketSend

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 573 · function

```
bool FramePro::Platform::SocketSend(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_sent)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат GenericPlatform::SocketSend с аргументами p_os_socket_mem, p_buffer, size, bytes_sent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает GenericPlatform::SocketSend(p_os_socket_mem, p_buffer, size, bytes_sent)
```

<a id="sym-1190840"></a>

## FramePro::Platform::SocketReceive

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 579 · function

```
bool FramePro::Platform::SocketReceive(void * p_os_socket_mem,const void * p_buffer,int size,int & bytes_received)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат GenericPlatform::SocketReceive с аргументами p_os_socket_mem, p_buffer, size, bytes_received. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает GenericPlatform::SocketReceive(p_os_socket_mem, p_buffer, size, bytes_received)
```

<a id="sym-1190841"></a>

## FramePro::Platform::IsSocketValid

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 585 · function

```
bool FramePro::Platform::IsSocketValid(const void * p_os_socket_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат GenericPlatform::IsSocketValid с аргументами p_os_socket_mem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает GenericPlatform::IsSocketValid(p_os_socket_mem)
```

<a id="sym-1190842"></a>

## FramePro::Platform::HandleSocketError

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 591 · function

```
void FramePro::Platform::HandleSocketError()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::HandleSocketError без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 591–594

```
593 Вызывает GenericPlatform::HandleSocketError()
```

<a id="sym-1190843"></a>

## FramePro::UE4Thread::UE4Thread

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 600 · function

```
FramePro::UE4Thread::UE4Thread(FramePro::ThreadMain p_thread_main,void * p_context)
```

AST · строки 600–622

```
601 Инициализирует — : mp_ThreadMain(p_thread_main), mp_Context(p_context)
605 Если (FPlatformProcess::SupportsMultithreading())
607   Записывает в m_Runnable значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("FramePro")))
609 Иначе
611   Ветка препроцессора — #if PLATFORM_WINDOWS
612     Вызывает CreateThread(NULL, 0, (LPTHREAD_START_ROUTINE)mp_ThreadMain, mp_Context, 0, NULL)
613     Ветка препроцессора — #elif PLATFORM_USE_PTHREADS
614       Операция — typedef void* (*PthreadEntryPoint)(void* arg);
615       Объявляет — pthread_t thread_id;
616       Вызывает pthread_create(&thread_id, nullptr, (PthreadEntryPoint)mp_ThreadMain, mp_Context)
617       Ветка препроцессора — #else
618         Вызывает checkf(false, TEXT("unsupported platform for -nothreading"))
```

<a id="sym-1190844"></a>

## FramePro::UE4Thread::Run

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 624 · function

```
uint32 FramePro::UE4Thread::Run()
```

Возвращает результат mp_ThreadMain с аргументами mp_Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает mp_ThreadMain(mp_Context)
```

<a id="sym-1190845"></a>

## FramePro::UE4Thread::SetPriority

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 629 · function

```
void FramePro::UE4Thread::SetPriority(int priority)
```

AST · строки 629–632

```
631 Вызывает m_Runnable->SetThreadPriority((EThreadPriority)priority)
```

<a id="sym-1190846"></a>

## FramePro::GetOSThread

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 642 · function

```
UE4Thread * & FramePro::GetOSThread(void * p_os_thread_mem)
```

Границы Ctags · строки 642–645

```
644 Возвращает *(UE4Thread**)p_os_thread_mem
```

<a id="sym-1190847"></a>

## FramePro::Platform::CreateThread

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 648 · function

```
bool FramePro::Platform::CreateThread(void * p_os_thread_mem,int os_thread_mem_size,ThreadMain p_thread_main,void * p_context,Allocator *)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 648–660

```
655 Вызывает FRAMEPRO_ASSERT(os_thread_mem_size >= sizeof(UE4Thread*))
657 Записывает в GetOSThread(p_os_thread_mem) значение new UE4Thread(p_thread_main, p_context)
659 Возвращает true
```

<a id="sym-1190848"></a>

## FramePro::Platform::DestroyThread

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 663 · function

```
void FramePro::Platform::DestroyThread(void * p_os_thread_mem)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 663–666

```
665 Операция — delete GetOSThread(p_os_thread_mem)
```

<a id="sym-1190849"></a>

## FramePro::Platform::SetThreadPriority

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 669 · function

```
void FramePro::Platform::SetThreadPriority(void * p_os_thread_mem,int priority)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 669–672

```
671 Вызывает GetOSThread(p_os_thread_mem)->SetPriority(priority)
```

<a id="sym-1190850"></a>

## FramePro::Platform::SetThreadAffinity

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 680 · function

```
void FramePro::Platform::SetThreadAffinity(void * p_os_thread_mem,int priority)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Передаёт управление GenericPlatform::SetThreadAffinity с аргументами p_os_thread_mem, priority. Сам вызов записан как отдельная инструкция.

AST · строки 680–683

```
682 Вызывает GenericPlatform::SetThreadAffinity(p_os_thread_mem, priority)
```

<a id="sym-1190851"></a>

## FramePro::Platform::AllocateTLSSlot

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 686 · function

```
uint FramePro::Platform::AllocateTLSSlot()
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

Возвращает результат FPlatformTLS::AllocTlsSlot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает FPlatformTLS::AllocTlsSlot()
```

<a id="sym-1190852"></a>

## FramePro::Platform::GetTLSValue

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 692 · function

```
void * FramePro::Platform::GetTLSValue(uint slot)
```

Возвращает результат FPlatformTLS::GetTlsValue с аргументами slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает FPlatformTLS::GetTlsValue(slot)
```

<a id="sym-1190853"></a>

## FramePro::Platform::SetTLSValue

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 698 · function

```
void FramePro::Platform::SetTLSValue(uint slot,void * p_value)
```

Передаёт управление FPlatformTLS::SetTlsValue с аргументами slot, p_value. Сам вызов записан как отдельная инструкция.

AST · строки 698–701

```
700 Вызывает FPlatformTLS::SetTlsValue(slot, p_value)
```

<a id="sym-1190854"></a>

## FramePro::Platform::GetRecordingFolder

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 704 · function

```
void FramePro::Platform::GetRecordingFolder(char * p_path,int max_path_length)
```

Внешние ветви препроцессора по исходному тексту

```
#if FRAMEPRO_ENABLED && FRAMEPRO_PLATFORM_UE4
```

AST · строки 704–711

```
706 Объявляет — FString path = FPaths::ProfilingDir() + TEXT("FramePro/");
707 Объявляет — const auto p_ansi_path = StringCast<ANSICHAR>(*path);
708 Объявляет — int length = strlen(p_ansi_path.Get()) + 1;
709 Вызывает FRAMEPRO_ASSERT(length <= max_path_length)
710 Вызывает memcpy(p_path, p_ansi_path.Get(), length)
```

<a id="sym-1190855"></a>

## FramePro::StartRecording

Source/Runtime/Core/Private/FramePro/FrameProUE4.cpp, строка 714 · function

```
void FramePro::StartRecording(const FString & filename,bool context_switches,int64 max_file_size)
```

AST · строки 714–717

```
716 Вызывает StartRecording(TCHAR_TO_WCHAR(*filename), context_switches, false, max_file_size)
```

<a id="sym-1190856"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformChunkInstall.cpp, строка 6 · function

```
DEFINE_LOG_CATEGORY(LogChunkInstaller)
```

Границы Ctags · строки 6–15

```
11 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [OnInitComplete = MoveTemp(OnInitComplete)]() { OnInitComplete(true); })
```

<a id="sym-1190857"></a>

## DEFINE_LOG_CATEGORY::__anon7d371e6e0102

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformChunkInstall.cpp, строка 12 · function

```
DEFINE_LOG_CATEGORY::__anon7d371e6e0102()
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [OnInitComplete = MoveTemp(OnInitComplete)]
13 Вызывает OnInitComplete(true)
```

<a id="sym-1190858"></a>

## FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformChunkInstall.cpp, строка 18 · function

```
void FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks(const FName NamedChunk,EChunkLocation::Type Location,bool bHasSucceeded) const
```

AST · строки 18–21

```
20 Вызывает DoNamedChunkCompleteCallbacks( MakeArrayView(&NamedChunk,1), Location, bHasSucceeded )
```

<a id="sym-1190859"></a>

## FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformChunkInstall.cpp, строка 24 · function

```
void FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks(const TArrayView<const FName> & NamedChunks,EChunkLocation::Type Location,bool bHasSucceeded) const
```

AST · строки 24–51

```
26 Если (NamedChunks.Num() == 0)
28   Завершает вызов без значения
32 Объявляет — TArray<FName> CachedNamedChunks(NamedChunks);
33 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, NamedChunks = MoveTemp(CachedNamedChunks), Location, bHasSucceeded]() { bool bIsInstalled = (Location == EChunkLocation::LocalFast) || (Location == EChunkLocation::LocalSlow); for (const FName& NamedChunk : NamedChunks) { if (NamedChunkCompleteDelegate.IsBound()) { FNamedChunkCompleteCallbackParam Param; Param.NamedChunk = NamedChunk; Param.Location = Location; Param.bIsInstalled = bIsInstalled; Param.bHasSucceeded = bHasSucceeded; NamedChunkCompleteDelegate.Broadcast(Param); } } })
```

<a id="sym-1190860"></a>

## FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks::__anon7d371e6e0202

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformChunkInstall.cpp, строка 34 · function

```
FGenericPlatformChunkInstall::DoNamedChunkCompleteCallbacks::__anon7d371e6e0202()
```

Лямбда AST · строки 34–50

```
33 Захват лямбды — [this, NamedChunks = MoveTemp(CachedNamedChunks), Location, bHasSucceeded]
35 Объявляет — bool bIsInstalled = (Location == EChunkLocation::LocalFast) || (Location == EChunkLocation::LocalSlow);
37 Перебор — for (const FName& NamedChunk : NamedChunks)
39   Если (NamedChunkCompleteDelegate.IsBound())
41     Объявляет — FNamedChunkCompleteCallbackParam Param;
42     Записывает в Param.NamedChunk значение NamedChunk
43     Записывает в Param.Location значение Location
44     Записывает в Param.bIsInstalled значение bIsInstalled
45     Записывает в Param.bHasSucceeded значение bHasSucceeded
47     Вызывает NamedChunkCompleteDelegate.Broadcast(Param)
```

<a id="sym-1190861"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 51 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCrashContext,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1190862"></a>

## FCrashBacklogOutputDevice::FCrashBacklogOutputDevice

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 84 · function

```
FCrashBacklogOutputDevice::FCrashBacklogOutputDevice(FArchive * InArchive)
```

AST · строки 84–88

```
85 Инициализирует — : LogAr(InArchive)
87 Вызывает check(InArchive)
```

<a id="sym-1190863"></a>

## FCrashBacklogOutputDevice::Flush

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 91 · function

```
void FCrashBacklogOutputDevice::Flush()
```

Передаёт управление LogAr->Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает LogAr->Flush()
```

<a id="sym-1190864"></a>

## FCrashBacklogOutputDevice::Serialize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 96 · function

```
void FCrashBacklogOutputDevice::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

Передаёт управление Serialize с аргументами Data, Verbosity, Category, -1.0. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает Serialize(Data, Verbosity, Category, -1.0)
```

<a id="sym-1190865"></a>

## FCrashBacklogOutputDevice::Serialize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 101 · function

```
void FCrashBacklogOutputDevice::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

AST · строки 101–107

```
103 Если (Verbosity != ELogVerbosity::SetColor)
105   Вызывает FOutputDeviceHelper::FormatCastAndSerializeLine(*LogAr, Data, Verbosity, Category, Time, bSuppressEventTag, bAutoEmitLineTerminator)
```

<a id="sym-1190866"></a>

## FXmlEscapedString::FXmlEscapedString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 121 · function

```
FXmlEscapedString::FXmlEscapedString(FStringView Str)
```

Передаёт управление FGenericCrashContext::AppendEscapedXMLString с аргументами *this, Str. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает FGenericCrashContext::AppendEscapedXMLString(*this, Str)
```

<a id="sym-1190867"></a>

## NeedsEscape

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 127 · function

```
bool NeedsEscape(FStringView Str)
```

AST · строки 127–143

```
129 Перебор — for (TCHAR C : Str)
131   Выбор ветви — switch (C)
133     Ветка TCHAR('&')
134     Ветка TCHAR('"')
135     Ветка TCHAR('\'')
136     Ветка TCHAR('<')
137     Ветка TCHAR('>')
138     Ветка TCHAR('\r')
139       Возвращает true
142 Возвращает false
```

<a id="sym-1190868"></a>

## AttendedStatusToString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 145 · function

```
const TCHAR * AttendedStatusToString(const EUnattendedStatus Status)
```

AST · строки 145–155

```
147 Выбор ветви — switch(Status)
149   Ветка EUnattendedStatus::Attended
149     Возвращает TEXT("Attended")
150   Ветка EUnattendedStatus::Unattended
150     Возвращает TEXT("Unattended")
151   Ветка EUnattendedStatus::Unknown
152   Ветка default
153     Возвращает TEXT("Unknown")
```

<a id="sym-1190869"></a>

## FGPUBreadcrumbCrashData::FSerializer::Sanitize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 158 · function

```
FString FGPUBreadcrumbCrashData::FSerializer::Sanitize(FString const & Name)
```

Границы Ctags · строки 158–161

```
160 Возвращает Name.Replace(TEXT("{"), TEXT("(")).Replace(TEXT("}"), TEXT(")"))
```

<a id="sym-1190870"></a>

## FGPUBreadcrumbCrashData::FSerializer::SanitizeForHash

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 164 · function

```
FString FGPUBreadcrumbCrashData::FSerializer::SanitizeForHash(FString const & Name)
```

Границы Ctags · строки 164–176

```
166 Объявляет — FString SanitizedName;
167 Вызывает SanitizedName.Reserve(Name.Len())
168 Перебор — for (TCHAR Char : Name)
170   Если (!FChar::IsDigit(Char))
172     Вызывает SanitizedName.AppendChar(Char)
175 Возвращает SanitizedName
```

<a id="sym-1190871"></a>

## FGPUBreadcrumbCrashData::FSerializer::BeginNode

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 178 · function

```
void FGPUBreadcrumbCrashData::FSerializer::BeginNode(FString const & Name,EState State)
```

Границы Ctags · строки 178–207

```
182 Объявляет — FString HashName = SanitizeForHash(Name);
183 Вызывает FullHash.UpdateWithString(*HashName, HashName.Len())
184 Если (State == EState::Active)
186   Вызывает ActiveHash.UpdateWithString(*HashName, HashName.Len())
190 Если (ChildStack.Num() > 0)
192   Если (ChildStack.Top())
195     Вызывает String.Append(TEXT(","))
197   Иначе
200     Вызывает String.Append(TEXT(",{"))
201     Записывает в ChildStack.Top() значение true
205 Обновляет String операцией += с FString::Printf(TEXT("{{%s},%c"), *Sanitize(Name), StateChars[int32(State)])
206 Вызывает ChildStack.Push(false)
```

<a id="sym-1190872"></a>

## FGPUBreadcrumbCrashData::FSerializer::EndNode

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 209 · function

```
void FGPUBreadcrumbCrashData::FSerializer::EndNode()
```

Границы Ctags · строки 209–222

```
211 Вызывает check(ChildStack.Num() > 0)
212 Если (ChildStack.Pop())
215   Вызывает String.Append(TEXT("}}"))
217 Иначе
220   Вызывает String.AppendChar(TEXT('}'))
```

<a id="sym-1190873"></a>

## FGPUBreadcrumbCrashData::FSerializer::GetResult

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 224 · function

```
FGPUBreadcrumbCrashData::FQueueData FGPUBreadcrumbCrashData::FSerializer::GetResult()
```

Границы Ctags · строки 224–235

```
226 Вызывает check(ChildStack.Num() == 0)
228 Объявляет — FGPUBreadcrumbCrashData::FQueueData Result{};
230 Записывает в Result.BreadcrumbString значение MoveTemp(String)
231 Записывает в Result.FullHash значение FullHash.Finalize()
232 Записывает в Result.ActiveHash значение ActiveHash.Finalize()
234 Возвращает Result
```

<a id="sym-1190874"></a>

## GPUBreadcrumbsFromSharedContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 237 · function

```
FGPUBreadcrumbCrashData GPUBreadcrumbsFromSharedContext(const FGPUBreadcrumbsSharedContext & Context)
```

AST · строки 237–254

```
239 Объявляет — FGPUBreadcrumbCrashData DstData(Context.SourceName, Context.Version);
241 Цикл — for (uint32 QueueIdx = 0; QueueIdx < Context.NumQueues; ++QueueIdx)
243   Объявляет — const FGPUBreadcrumbsSharedContext::FQueueData& SrcQueue = Context.Queues[QueueIdx];
245   Объявляет — FGPUBreadcrumbCrashData::FQueueData DstQueue;
246   Вызывает DstQueue.ActiveHash.FromString(SrcQueue.ActiveHash)
247   Вызывает DstQueue.FullHash.FromString(SrcQueue.FullHash)
248   Записывает в DstQueue.BreadcrumbString значение SrcQueue.Breadcrumbs
250   Вызывает DstData.Queues.Emplace(SrcQueue.QueueName, MoveTemp(DstQueue))
253 Возвращает DstData
```

<a id="sym-1190875"></a>

## GPUBreadcrumbsToSharedContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 256 · function

```
void GPUBreadcrumbsToSharedContext(const FGPUBreadcrumbCrashData & GPUBreadcrumbs,FGPUBreadcrumbsSharedContext & OutSharedContext)
```

AST · строки 256–284

```
258 Вызывает FCString::Strncpy(OutSharedContext.Version, *GPUBreadcrumbs.Version, CR_MAX_GENERIC_FIELD_CHARS)
259 Вызывает FCString::Strncpy(OutSharedContext.SourceName, *GPUBreadcrumbs.SourceName, CR_MAX_GENERIC_FIELD_CHARS)
261 Записывает в OutSharedContext.NumQueues значение 0
262 Перебор — for (const TPair<FString, FGPUBreadcrumbCrashData::FQueueData>& SrcData : GPUBreadcrumbs.Queues)
264   Объявляет — const FGPUBreadcrumbCrashData::FQueueData& SrcBreadcrumbs = SrcData.Value;
267   Если (SrcBreadcrumbs.BreadcrumbString.IsEmpty() || SrcBreadcrumbs.BreadcrumbString.Len() >= CR_MAX_GPU_BREADCRUMBS_STRING_CHARS)
269     Переходит к следующей итерации — continue;
272   Объявляет — FGPUBreadcrumbsSharedContext::FQueueData& DstQueue = OutSharedContext.Queues[OutSharedContext.NumQueues];
273   Вызывает FCString::Strncpy(DstQueue.QueueName, *SrcData.Key, CR_MAX_GENERIC_FIELD_CHARS)
274   Вызывает FCString::Strncpy(DstQueue.FullHash, *SrcBreadcrumbs.FullHash.ToString(), CR_MAX_GENERIC_FIELD_CHARS)
275   Вызывает FCString::Strncpy(DstQueue.ActiveHash, *SrcBreadcrumbs.ActiveHash.ToString(), CR_MAX_GENERIC_FIELD_CHARS)
276   Вызывает FCString::Strncpy(DstQueue.Breadcrumbs, *SrcBreadcrumbs.BreadcrumbString, CR_MAX_GPU_BREADCRUMBS_STRING_CHARS)
278   Операция — OutSharedContext.NumQueues++
279   Если (OutSharedContext.NumQueues >= CR_MAX_GPU_BREADCRUMBS_QUEUES)
281     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1190876"></a>

## NCached::Set

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 383 · function

```
void NCached::Set(CharType (& Dest)[CharCount],const CharType * pSrc)
```

AST · строки 383–386

```
385 Вызывает TCString<CharType>::Strncpy(Dest, pSrc, CharCount)
```

<a id="sym-1190877"></a>

## FGenericCrashContext::GenerateNewCrashGuidBase

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 390 · function

```
FString FGenericCrashContext::GenerateNewCrashGuidBase()
```

AST · строки 390–398

```
392 Объявляет — const FGuid Guid = FGuid::NewGuid();
393 Объявляет — const FString IniPlatformName(FPlatformProperties::IniPlatformName());
394 Объявляет — const FString GuidRoot = FString::Printf(TEXT("%s%s-%s"), CrashGUIDRootPrefix, *IniPlatformName, *Guid.ToString(EGuidFormats::Digits));
395 Вызывает NCached::Set(NCached::Session.CrashGUIDRoot, *GuidRoot)
397 Возвращает GuidRoot
```

<a id="sym-1190878"></a>

## FGenericCrashContext::Initialize

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 400 · function

```
void FGenericCrashContext::Initialize()
```

AST с фрагментами · строки 400–600

```
402 Ветка препроцессора — #if !NOINITCRASHREPORTER
403   Записывает в NCached::Session.bIsInternalBuild значение FEngineBuildSettings::IsInternalBuild()
404   Записывает в NCached::Session.bIsPerforceBuild значение FEngineBuildSettings::IsPerforceBuild()
405   Записывает в NCached::Session.bWithDebugInfo значение FApp::GetIsWithDebugInfo()
406   Записывает в NCached::Session.bIsSourceDistribution значение FEngineBuildSettings::IsSourceDistribution()
407   Записывает в NCached::Session.ProcessId значение FPlatformProcess::GetCurrentProcessId()
409   Вызывает NCached::Set(NCached::Session.EngineVersion, *FEngineVersion::Current().ToString())
410   Вызывает NCached::Set(NCached::Session.EngineCompatibleVersion, *FEngineVersion::Current().ToString())
411   Вызывает NCached::Set(NCached::Session.BuildVersion, FApp::GetBuildVersion())
412   Вызывает NCached::Set(NCached::Session.GameName, *FString::Printf(TEXT("UE-%s"), FApp::GetProjectName()))
413   Вызывает NCached::Set(NCached::Session.GameSessionID, TEXT(""))
414   Вызывает NCached::Set(NCached::Session.GameStateName, TEXT(""))
415   Вызывает NCached::Set(NCached::Session.UserActivityHint, TEXT(""))
416   Вызывает NCached::Set(NCached::Session.BuildConfigurationName, LexToString(FApp::GetBuildConfiguration()))
417   Вызывает NCached::Set(NCached::Session.ExecutableName, FPlatformProcess::ExecutableName())
418   Вызывает NCached::Set(NCached::Session.BaseDir, FPlatformProcess::BaseDir())
419   Вызывает NCached::Set(NCached::Session.RootDir, FPlatformMisc::RootDir())
420   Вызывает NCached::Set(NCached::Session.EpicAccountId, *FPlatformMisc::GetEpicAccountId())
421   Вызывает NCached::Set(NCached::Session.LoginIdStr, *FPlatformMisc::GetLoginId())
424   Ветка препроцессора — #ifdef UE_SYMBOLS_VERSION
425     Объявляет — FString Symbols = FString(UE_SYMBOLS_VERSION);
426     Ветка препроцессора — #else
427       Объявляет — FString Symbols = FString::Printf(TEXT("%s"), FApp::GetBuildVersion());
429   Записывает в Symbols значение FString::Printf(TEXT("%s-%s-%s"), *Symbols, FPlatformMisc::GetUBTPlatform(), NCached::Session.BuildConfigurationName).Replace(TEXT("+"), TEXT("*"))
430   Ветка препроцессора — #ifdef UE_BUILD_FLAVOR
431     Объявляет — const FString BuildFlavor(UE_BUILD_FLAVOR);
432     Записывает в Symbols значение FString::Printf(TEXT("%s-%s"), *Symbols, *BuildFlavor)
433     Ветка препроцессора — #else
434       Объявляет — const FString BuildFlavor;
436   Вызывает NCached::Set(NCached::Session.SymbolsLabel, *Symbols)
437   Если (Symbols.Len() >= UE_ARRAY_COUNT(NCached::Session.SymbolsLabel))
439     Вызывает UE_LOG(LogInit, Error, TEXT("Symbols label too long (%d) for field size(%" SIZE_T_FMT "), truncated. This may cause problems with crash report symbolication."), Symbols.Len(), UE_ARRAY_COUNT(NCached::Session.SymbolsLabel))
443   Объявляет — FString OsVersion, OsSubVersion;
444   Вызывает FPlatformMisc::GetOSVersions(OsVersion, OsSubVersion)
445   Вызывает NCached::Set(NCached::Session.OsVersion, *OsVersion)
446   Вызывает NCached::Set(NCached::Session.OsSubVersion, *OsSubVersion)
448   Записывает в NCached::Session.NumberOfCores значение FPlatformMisc::NumberOfCores()
449   Записывает в NCached::Session.NumberOfCoresIncludingHyperthreads значение FPlatformMisc::NumberOfCoresIncludingHyperthreads()
451   Вызывает NCached::Set(NCached::Session.CPUVendor, *FPlatformMisc::GetCPUVendor())
452   Вызывает NCached::Set(NCached::Session.CPUBrand, *FPlatformMisc::GetCPUBrand())
453   Записывает в NCached::Session.CPUModelID значение FPlatformMisc::GetCPUModelID()
454   Записывает в NCached::Session.CPUMicrocodeRevision значение FPlatformMisc::GetCPUMicrocodeRevision()
456   Вызывает NCached::Set(NCached::Session.PrimaryGPUBrand, *FPlatformMisc::GetPrimaryGPUBrand())
457   Вызывает NCached::Set(NCached::Session.UserName, FPlatformProcess::UserName())
458   Вызывает NCached::Set(NCached::Session.DefaultLocale, *FPlatformMisc::GetDefaultLocale())
460   Вызывает NCached::Set(NCached::Session.PlatformName, ANSI_TO_TCHAR(FPlatformProperties::PlatformName()))
461   Вызывает NCached::Set(NCached::Session.PlatformNameIni, ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()))
462   Вызывает NCached::Set(NCached::Session.AttendedStatus, AttendedStatusToString(EUnattendedStatus::Unknown))
465   Если (FCommandLine::IsInitialized())
467     Записывает в NCached::Session.bIsUERelease значение FApp::IsEngineInstalled()
468     Вызывает NCached::Set(NCached::Session.CommandLine, (FCommandLine::IsInitialized() ? FCommandLine::GetOriginalForLogging() : TEXT("")))
469     Вызывает NCached::Set(NCached::Session.EngineMode, FGenericPlatformMisc::GetEngineMode())
470     Вызывает NCached::Set(NCached::Session.EngineModeEx, FGenericCrashContext::EngineModeExUnknown)
472     Вызывает NCached::Set(NCached::UserSettings.LogFilePath, *FPlatformOutputDevices::GetAbsoluteLogFilename())
475     Вызывает FParse::Value(FCommandLine::Get(), TEXT("EPICAPP="), NCached::Session.DeploymentName, CR_MAX_GENERIC_FIELD_CHARS, true)
478     Записывает в NCached::Session.CrashDumpMode значение (int32)ECrashDumpMode::Default
479     Если (FPlatformMisc::SupportsFullCrashDumps() && FCommandLine::IsInitialized())
481       Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
482       Если (FParse::Param(CmdLine, TEXT("fullcrashdumpalways")))
484         Записывает в NCached::Session.CrashDumpMode значение (int32)ECrashDumpMode::FullDumpAlways
486       Иначе
486         Если (FParse::Param(CmdLine, TEXT("fullcrashdump")))
488           Записывает в NCached::Session.CrashDumpMode значение (int32)ECrashDumpMode::FullDump
492     Объявляет — const bool IsUnattended = FApp::IsUnattended();
494     Записывает в NCached::UserSettings.bNoDialog значение IsUnattended|| IsRunningDedicatedServer()
495     Вызывает NCached::Set(NCached::Session.AttendedStatus, AttendedStatusToString(IsUnattended ? EUnattendedStatus::Unattended : EUnattendedStatus::Attended))
499   Объявляет — const FString GuidRoot = GenerateNewCrashGuidBase();
500   Вызывает UE_LOGF(LogInit, Log, "Session CrashGUID >====================================================\n         Session CrashGUID >   %ls\n         Session CrashGUID >====================================================", *GuidRoot)
501   Если (FInternationalization::IsAvailable())
503     Объявляет — FInternationalization& Internationalization = FInternationalization::Get();
504     Записывает в NCached::Session.LanguageLCID значение Internationalization.GetCurrentCulture()->GetLCID()
506     Вызывает Internationalization.OnCultureChanged().AddLambda([]() { NCached::Session.LanguageLCID = FInternationalization::Get().GetCurrentCulture()->GetLCID(); })
513   Объявляет — const float PollingInterval = 1.0f;
514   Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( []( float DeltaTime ) { QUICK_SCOPE_CYCLE_COUNTER(STAT_NCachedCrashContextProperties_LambdaTicker); NCached::Session.SecondsSinceStart = int32(FPlatformTime::Seconds() - GStartTime); return true; } ), PollingInterval )
522   Вызывает FCoreDelegates::UserActivityStringChanged.AddLambda([](const FString& InUserActivity) { NCached::Set(NCached::Session.UserActivityHint, *InUserActivity); })
527   Вызывает FCoreDelegates::GameSessionIDChanged.AddLambda([](const FString& InGameSessionID) { NCached::Set(NCached::Session.GameSessionID, *InGameSessionID); })
532   Вызывает FCoreDelegates::GameStateClassChanged.AddLambda([](const FString& InGameStateName) { NCached::Set(NCached::Session.GameStateName, *InGameStateName); })
537   Вызывает FCoreDelegates::CrashOverrideParamsChanged.AddLambda([](const FCrashOverrideParameters& InParams) { if (InParams.bSetGameNameSuffix) { NCached::Set(NCached::Session.GameName, *(FString("UE-") + FApp::GetProjectName() + InParams.GameNameSuffix)); } if (InParams.SendUnattendedBugReports.IsSet()) { NCached::UserSettings.bSendUnattendedBugReports = InParams.SendUnattendedBugReports.GetValue(); } if (InParams.SendUsageData.IsSet()) { NCached::UserSettings.bSendUsageData = InParams.SendUsageData.GetValue(); } SerializeTempCrashContextToFile(); })
554   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([] { // IsEditor global have been properly initialized here. NCached::Set(NCached::Session.EngineMode, FGenericPlatformMisc::GetEngineMode()); })
560   Вызывает FCoreDelegates::IsVanillaProductChanged.AddLambda([](bool bIsVanilla) { NCached::Set(NCached::Session.EngineModeEx, bIsVanilla ? FGenericCrashContext::EngineModeExVanilla : FGenericCrashContext::EngineModeExDirty); })
565   Вызывает FCoreDelegates::TSConfigReadyForUse().AddStatic(FGenericCrashContext::InitializeFromConfig)
567   Вызывает FCoreDelegates::OnPostFork.AddLambda([](EForkProcessRole Role) { if (Role == EForkProcessRole::Child) { UE_LOGF(LogCrashContext, VeryVerbose, "Updating forked child Session ProcessID: %u -> %u", NCached::Session.ProcessId, FPlatformProcess::GetCurrentProcessId()); NCached::Session.ProcessId = FPlatformProcess::GetCurrentProcessId(); // Generate a new unique CrashGuidBase for this child const FString GuidRoot = GenerateNewCrashGuidBase(); UE_LOGF(LogInit, Log, "Session CrashGUID >====================================================\n                                       Session CrashGUID >   %ls\n                                       Session CrashGUID >====================================================", *GuidRoot); SerializeTempCrashContextToFile(); } })
582   Вызывает SetEngineData(TEXT("BuildFlavor"), BuildFlavor)
585   Если (const TCHAR* BuildURL = FApp::GetBuildURL())
587     Вызывает SetEngineData(TEXT("BuildURL"), BuildURL)
589   Если (const TCHAR* ExecutingJobURL = FApp::GetExecutingJobURL())
591     Вызывает SetEngineData(TEXT("ExecutingJobURL"), ExecutingJobURL)
594   Вызывает SerializeTempCrashContextToFile()
596   Вызывает CleanupPlatformSpecificFiles()
598   Записывает в bIsInitialized значение true
```

<a id="sym-1190879"></a>

## FGenericCrashContext::Initialize::__anon24e5b9f40102

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 507 · function

```
FGenericCrashContext::Initialize::__anon24e5b9f40102()
```

Лямбда AST · строки 507–509

```
506 Захват лямбды — []
508 Записывает в NCached::Session.LanguageLCID значение FInternationalization::Get().GetCurrentCulture()->GetLCID()
```

<a id="sym-1190880"></a>

## FGenericCrashContext::Initialize::__anon24e5b9f40202

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 515 · function

```
FGenericCrashContext::Initialize::__anon24e5b9f40202( float DeltaTime )
```

Лямбда AST · строки 515–520

```
514 Захват лямбды — []
516 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_NCachedCrashContextProperties_LambdaTicker)
518 Записывает в NCached::Session.SecondsSinceStart значение int32(FPlatformTime::Seconds() - GStartTime)
519 Возвращает true
```

<a id="sym-1190881"></a>

## FGenericCrashContext::Initialize::__anon24e5b9f40302

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 523 · function

```
FGenericCrashContext::Initialize::__anon24e5b9f40302(const FString& InUserActivity)
```

Лямбда AST · строки 523–525

```
522 Захват лямбды — []
524 Вызывает NCached::Set(NCached::Session.UserActivityHint, *InUserActivity)
```

<a id="sym-1190882"></a>

## FGenericCrashContext::Initialize::__anon24e5b9f40402

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 528 · function

```
FGenericCrashContext::Initialize::__anon24e5b9f40402(const FString& InGameSessionID)
```

Лямбда AST · строки 528–530

```
527 Захват лямбды — []
529 Вызывает NCached::Set(NCached::Session.GameSessionID, *InGameSessionID)
```

<a id="sym-1190883"></a>

## FGenericCrashContext::Initialize::__anon24e5b9f40502

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 533 · function

```
FGenericCrashContext::Initialize::__anon24e5b9f40502(const FString& InGameStateName)
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — []
534 Вызывает NCached::Set(NCached::Session.GameStateName, *InGameStateName)
```

<a id="sym-1190884"></a>

## FGenericCrashContext::Initialize::__anon24e5b9f40602

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 538 · function

```
FGenericCrashContext::Initialize::__anon24e5b9f40602(const FCrashOverrideParameters& InParams)
```

Лямбда AST · строки 538–552

```
537 Захват лямбды — []
539 Если (InParams.bSetGameNameSuffix)
541   Вызывает NCached::Set(NCached::Session.GameName, *(FString("UE-") + FApp::GetProjectName() + InParams.GameNameSuffix))
543 Если (InParams.SendUnattendedBugReports.IsSet())
545   Записывает в NCached::UserSettings.bSendUnattendedBugReports значение InParams.SendUnattendedBugReports.GetValue()
547 Если (InParams.SendUsageData.IsSet())
549   Записывает в NCached::UserSettings.bSendUsageData значение InParams.SendUsageData.GetValue()
551 Вызывает SerializeTempCrashContextToFile()
```

<a id="sym-1190885"></a>

## FGenericCrashContext::Initialize::__anon24e5b9f40702

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 555 · function

```
FGenericCrashContext::Initialize::__anon24e5b9f40702
```

Лямбда AST · строки 555–558

```
554 Захват лямбды — []
557 Вызывает NCached::Set(NCached::Session.EngineMode, FGenericPlatformMisc::GetEngineMode())
```

<a id="sym-1190886"></a>

## FGenericCrashContext::Initialize::__anon24e5b9f40802

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 561 · function

```
FGenericCrashContext::Initialize::__anon24e5b9f40802(bool bIsVanilla)
```

Лямбда AST · строки 561–563

```
560 Захват лямбды — []
562 Вызывает NCached::Set(NCached::Session.EngineModeEx, bIsVanilla ? FGenericCrashContext::EngineModeExVanilla : FGenericCrashContext::EngineModeExDirty)
```

<a id="sym-1190887"></a>

## FGenericCrashContext::Initialize::__anon24e5b9f40902

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 568 · function

```
FGenericCrashContext::Initialize::__anon24e5b9f40902(EForkProcessRole Role)
```

Лямбда AST · строки 568–580

```
567 Захват лямбды — []
569 Если (Role == EForkProcessRole::Child)
571   Вызывает UE_LOGF(LogCrashContext, VeryVerbose, "Updating forked child Session ProcessID: %u -> %u", NCached::Session.ProcessId, FPlatformProcess::GetCurrentProcessId())
573   Записывает в NCached::Session.ProcessId значение FPlatformProcess::GetCurrentProcessId()
576   Объявляет — const FString GuidRoot = GenerateNewCrashGuidBase();
577   Вызывает UE_LOGF(LogInit, Log, "Session CrashGUID >====================================================\n                                       Session CrashGUID >   %ls\n                                       Session CrashGUID >====================================================", *GuidRoot)
578   Вызывает SerializeTempCrashContextToFile()
```

<a id="sym-1190888"></a>

## FGenericCrashContext::InitializeFromContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 608 · function

```
void FGenericCrashContext::InitializeFromContext(const FSessionContext & Session,const TCHAR * EnabledPluginsStr,const TCHAR * EngineDataStr,const TCHAR * GameDataStr,const TCHAR * FilePathData,const FGPUBreadcrumbsSharedContext * GPUBreadcrumbs)
```

AST · строки 608–677

```
610 Объявляет — static const TCHAR* TokenDelim[] = { CR_PAIR_DELIM, CR_PAIR_EQ };
613 Вызывает FMemory::Memcpy(NCached::Session, Session)
616 Если (EnabledPluginsStr)
618   Объявляет — TArray<FString> Tokens;
619   Вызывает FString(EnabledPluginsStr).ParseIntoArray(Tokens, TokenDelim, 2, true)
621   Перебор — for (FString& Token : Tokens)
623     Если (Token.StartsWith(TEXT("{")) && Token.EndsWith(TEXT("}")))
625       Вызывает NCached::EnabledPluginsList.Add(Token)
631 Если (EngineDataStr)
633   Объявляет — TArray<FString> Tokens;
634   Вызывает FString(EngineDataStr).ParseIntoArray(Tokens, TokenDelim, 2, true)
635   Объявляет — int32 i = 0;
636   Цикл с условием — while ((i + 1) < Tokens.Num())
638     Объявляет — const FString& Key = Tokens[i++];
639     Объявляет — const FString& Value = Tokens[i++];
640     Вызывает NCached::EngineData.Add(Key, Value)
645 Если (GameDataStr)
647   Объявляет — TArray<FString> Tokens;
648   Вызывает FString(GameDataStr).ParseIntoArray(Tokens, TokenDelim, 2, true)
649   Объявляет — int32 i = 0;
650   Цикл с условием — while ((i + 1) < Tokens.Num())
652     Объявляет — const FString& Key = Tokens[i++];
653     Объявляет — const FString& Value = Tokens[i++];
654     Вызывает NCached::GameData.Add(Key, Value)
658 Если (FilePathData)
660   Объявляет — TArray<FString> Tokens;
661   Вызывает FString(FilePathData).ParseIntoArray(Tokens, TokenDelim, 2, true)
663   Перебор — for (FString& Token : Tokens)
665     Вызывает NCached::FilePaths.Add(Token)
669 Если (GPUBreadcrumbs && GPUBreadcrumbs->NumQueues > 0)
671   Вызывает SetGPUBreadcrumbs(GPUBreadcrumbsFromSharedContext(*GPUBreadcrumbs))
674 Вызывает SerializeTempCrashContextToFile()
676 Записывает в bIsInitialized значение true
```

<a id="sym-1190889"></a>

## FGenericCrashContext::GetCachedSessionContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 679 · function

```
const FSessionContext & FGenericCrashContext::GetCachedSessionContext()
```

Границы Ctags · строки 679–682

```
681 Возвращает NCached::Session
```

<a id="sym-1190890"></a>

## FGenericCrashContext::GetGameName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 684 · function

```
FString FGenericCrashContext::GetGameName()
```

AST · строки 684–687

```
686 Возвращает FString::Printf(TEXT("UE-%s"), FApp::GetProjectName())
```

<a id="sym-1190891"></a>

## FGenericCrashContext::CopySharedCrashContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 690 · function

```
void FGenericCrashContext::CopySharedCrashContext(FSharedCrashContext & Dst)
```

AST · строки 690–747

```
693 Вызывает FMemory::Memcpy(Dst.SessionContext, NCached::Session)
694 Вызывает FMemory::Memcpy(Dst.UserSettings, NCached::UserSettings)
696 Объявляет — TStringBuilder<0> DynamicDataBuilder;
697 Вызывает DynamicDataBuilder.Reserve(CR_MAX_DYNAMIC_BUFFER_CHARS)
699 Записывает в Dst.EnabledPluginsOffset значение (uint32)DynamicDataBuilder.Len()
700 Ветка препроцессора — #if UE_CRASH_REPORTER_WITH_LOADED_PLUGINS
701   Записывает в Dst.EnabledPluginsNum значение NCached::EnabledPluginsList.Num()
702   Перебор — for (const FString& Plugin : NCached::EnabledPluginsList)
704     Вызывает DynamicDataBuilder.Append(Plugin)
705     Вызывает DynamicDataBuilder.Append(CR_PAIR_DELIM)
707   Ветка препроцессора — #else
708     Записывает в Dst.EnabledPluginsNum значение 0
711 Записывает в Dst.EngineDataOffset значение (uint32)DynamicDataBuilder.Len()
712 Записывает в Dst.EngineDataNum значение NCached::EngineData.Num()
713 Перебор — for (const TPair<FString, FString>& Pair : NCached::EngineData)
715   Вызывает DynamicDataBuilder.Append(Pair.Key)
716   Вызывает DynamicDataBuilder.Append(CR_PAIR_EQ)
717   Вызывает DynamicDataBuilder.Append(Pair.Value)
718   Вызывает DynamicDataBuilder.Append(CR_PAIR_DELIM)
721 Записывает в Dst.GameDataOffset значение (uint32)DynamicDataBuilder.Len()
722 Записывает в Dst.GameDataNum значение NCached::GameData.Num()
723 Перебор — for (const TPair<FString, FString>& Pair : NCached::GameData)
725   Вызывает DynamicDataBuilder.Append(Pair.Key)
726   Вызывает DynamicDataBuilder.Append(CR_PAIR_EQ)
727   Вызывает DynamicDataBuilder.Append(Pair.Value)
728   Вызывает DynamicDataBuilder.Append(CR_PAIR_DELIM)
731 Записывает в Dst.FilePathsOffset значение (uint32)DynamicDataBuilder.Len()
732 Записывает в Dst.FilePathsNum значение NCached::FilePaths.Num()
733 Перебор — for (const FString& FilePath : NCached::FilePaths)
735   Вызывает DynamicDataBuilder.Append(FilePath)
736   Вызывает DynamicDataBuilder.Append(CR_PAIR_DELIM)
739 Вызывает FCString::Strncpy(Dst.DynamicData, DynamicDataBuilder.ToString(), CR_MAX_DYNAMIC_BUFFER_CHARS - 1)
740 Записывает в Dst.DynamicData[CR_MAX_DYNAMIC_BUFFER_CHARS - 1] значение 0
743 Если (NCached::GPUBreadcrumbs.IsSet())
745   Вызывает GPUBreadcrumbsToSharedContext(*NCached::GPUBreadcrumbs, Dst.GPUBreadcrumbs)
```

<a id="sym-1190892"></a>

## FGenericCrashContext::SetMemoryStats

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 749 · function

```
void FGenericCrashContext::SetMemoryStats(const FPlatformMemoryStats & InMemoryStats)
```

AST · строки 749–759

```
751 Записывает в NCached::Session.MemoryStats значение InMemoryStats
754 Записывает в NCached::Session.bIsOOM значение FPlatformMemory::bIsOOM
755 Записывает в NCached::Session.OOMAllocationSize значение FPlatformMemory::OOMAllocationSize
756 Записывает в NCached::Session.OOMAllocationAlignment значение FPlatformMemory::OOMAllocationAlignment
758 Вызывает SerializeTempCrashContextToFile()
```

<a id="sym-1190893"></a>

## FGenericCrashContext::InitializeFromConfig

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 761 · function

```
void FGenericCrashContext::InitializeFromConfig()
```

AST · строки 761–824

```
763 Ветка препроцессора — #if !NOINITCRASHREPORTER
764   Вызывает PurgeOldCrashConfig()
766   Объявляет — const bool bForceGetSection = false;
767   Объявляет — FConfigFile CrashConfigFile;
769   Если (const FConfigSection* CRCConfigSection = GConfig->GetSection(ConfigSectionName, bForceGetSection, GEngineIni))
774     Объявляет — FConfigSection CRCConfigSectionCopy(*CRCConfigSection);
775     Вызывает CrashConfigFile.Add(ConfigSectionName, CRCConfigSectionCopy)
777     Записывает в CrashConfigFile.Dirty значение true
780   Ветка препроцессора — #if WITH_EDITOR
781     Если (const FConfigSection* CRCEConfigSection = GConfig->GetSection(ConfigSectionName, bForceGetSection, GEditorIni))
783       Цикл — for (FConfigSection::TConstIterator ConfigValueIt(*CRCEConfigSection); ConfigValueIt; ++ConfigValueIt)
785         Вызывает CrashConfigFile.SetInSection(ConfigSectionName, ConfigValueIt.Key(), ConfigValueIt.Value().GetValue())
788       Записывает в CrashConfigFile.Dirty значение true
792   Если (CrashConfigFile.Dirty)
794     Вызывает CrashConfigFile.Write(FString(GetCrashConfigFilePath()))
798   Вызывает UpdateLocalizedStrings()
800   Ветка препроцессора — #if WITH_EDITOR
802     Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.CrashReportsPrivacySettings"), TEXT("bSendUnattendedBugReports"), NCached::UserSettings.bSendUnattendedBugReports, GEditorSettingsIni)
803     Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.AnalyticsPrivacySettings"), TEXT("bSendUsageData"), NCached::UserSettings.bSendUsageData, GEditorSettingsIni)
804     Ветка препроцессора — #elif CRASH_REPORTER_WITH_ANALYTICS
805       Записывает в NCached::UserSettings.bSendUnattendedBugReports значение true
806       Записывает в NCached::UserSettings.bSendUsageData значение true
812   Объявляет — FString MarkerFilePath = FPaths::Combine(FPlatformProcess::ApplicationSettingsDir(), TEXT("NotAllowedUnattendedBugReports"));
813   Если (!NCached::UserSettings.bSendUnattendedBugReports)
815     Объявляет — TUniquePtr<IFileHandle> File(FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*MarkerFilePath));
819   Вызывает FTextLocalizationManager::Get().OnTextRevisionChangedEvent.AddStatic(&UpdateLocalizedStrings)
821   Вызывает SerializeTempCrashContextToFile()
```

<a id="sym-1190894"></a>

## FGenericCrashContext::UpdateLocalizedStrings

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 826 · function

```
void FGenericCrashContext::UpdateLocalizedStrings()
```

AST · строки 826–836

```
828 Ветка препроцессора — #if !NOINITCRASHREPORTER
830   Объявляет — FText CrashReportClientRichText;
831   Если (GConfig->GetText(TEXT("CrashContextProperties"), TEXT("CrashReportClientRichText"), CrashReportClientRichText, GEngineIni))
833     Вызывает NCached::Set(NCached::Session.CrashReportClientRichText, *CrashReportClientRichText.ToString())
```

<a id="sym-1190895"></a>

## FGenericCrashContext::SetAnticheatProvider

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 838 · function

```
void FGenericCrashContext::SetAnticheatProvider(const FString & AnticheatProvider)
```

AST · строки 838–843

```
840 Вызывает NCached::Set(NCached::Session.AnticheatProvider, *AnticheatProvider)
842 Вызывает SerializeTempCrashContextToFile()
```

<a id="sym-1190896"></a>

## FGenericCrashContext::OnThreadStuck

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 845 · function

```
void FGenericCrashContext::OnThreadStuck(uint32 ThreadId)
```

AST · строки 845–854

```
847 Если (!NCached::Session.bIsStuck || NCached::Session.StuckThreadId != ThreadId)
849   Записывает в NCached::Session.bIsStuck значение true
850   Записывает в NCached::Session.StuckThreadId значение ThreadId
852   Вызывает SerializeTempCrashContextToFile()
```

<a id="sym-1190897"></a>

## FGenericCrashContext::OnThreadUnstuck

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 856 · function

```
void FGenericCrashContext::OnThreadUnstuck(uint32 ThreadId)
```

AST · строки 856–865

```
858 Если (NCached::Session.bIsStuck)
860   Записывает в NCached::Session.bIsStuck значение false
861   Записывает в NCached::Session.StuckThreadId значение 0
863   Вызывает SerializeTempCrashContextToFile()
```

<a id="sym-1190898"></a>

## FGenericCrashContext::FGenericCrashContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 867 · function

```
FGenericCrashContext::FGenericCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

AST · строки 867–875

```
868 Инициализирует — : Type(InType) , CrashedThreadId(~uint32(0)) , ErrorMessage(InErrorMessage) , NumMinidumpFramesToIgnore(0)
873 Вызывает CommonBuffer.Reserve( 128 * 1024 )
874 Записывает в CrashContextIndex значение StaticCrashContextIndex++
```

<a id="sym-1190899"></a>

## FGenericCrashContext::GetTempSessionContextFilePath

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 877 · function

```
FString FGenericCrashContext::GetTempSessionContextFilePath(uint64 ProcessID)
```

AST с фрагментами · строки 877–880

```
879 Возвращает FPlatformProcess::UserTempDir() / FString::Printf(TEXT("UECrashContext-%" UINT64_FMT ".xml"), ProcessID)
```

<a id="sym-1190900"></a>

## FGenericCrashContext::CleanupTempSessionContextFiles

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 882 · function

```
void FGenericCrashContext::CleanupTempSessionContextFiles(const FTimespan & ExpirationAge)
```

AST · строки 882–930

```
884 Объявляет — const FString BasePathname = FPlatformProcess::UserTempDir() / FString::Printf(TEXT("UECrashContext-"));
885 Вызывает IFileManager::Get().IterateDirectory(FPlatformProcess::UserTempDir(), [&BasePathname, &ExpirationAge](const TCHAR* Pathname, bool bIsDirectory) -> bool { if (bIsDirectory) { return true; // Looking for files, continue. } FStringView PathnameView(Pathname); if (PathnameView.EndsWith(TEXT(".xml")) && PathnameView.StartsWith(BasePathname)) { if (IFileManager::Get().GetFileAgeSeconds(Pathname) > ExpirationAge.GetTotalSeconds()) { // Extract the process ID from the pathname view. static_assert(sizeof(decltype(FPlatformProcess::GetCurrentProcessId())) == 4, "The code below assumes the process ID is 4 bytes"); constexpr uint32 MaxPidStrLen = 10; // std::numeric_limit<uint32>::max() is 4294967295 -> 10 characters. TCHAR PidStr[MaxPidStrLen + 1]; // +1 for null terminator. int32 CharIndex = 0; PathnameView.FindLastChar(TEXT('-'), CharIndex); PathnameView.RemovePrefix(CharIndex + 1); // Remove everything up to the last '-'. PathnameView.FindLastChar(TEXT('.'), CharIndex); PathnameView.RemoveSuffix(PathnameView.Len() - CharIndex); // Remove the trailing '.xml' if (PathnameView.Len() <= MaxPidStrLen) { // Put back what we expect to be the PID into a null terminated string. PathnameView.CopyString(PidStr, PathnameView.Len()); PidStr[PathnameView.Len()] = TEXT('\0'); // Converts the PID string, validating it only contained digits. TCHAR* End = nullptr; int64 ProcessId = FCString::Strtoi64(PidStr, &End, 10); if (End == PidStr + PathnameView.Len()) { // Ensure the process that created this context file is not running anymore before deleting it. if (!FPlatformProcess::IsApplicationRunning(static_cast<uint32>(ProcessId))) { IFileManager::Get().Delete(Pathname); } } } } } return true; // Iterate to next file. })
```

<a id="sym-1190901"></a>

## FGenericCrashContext::CleanupTempSessionContextFiles::__anon24e5b9f40a02

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 886 · function

```
bool FGenericCrashContext::CleanupTempSessionContextFiles::__anon24e5b9f40a02(const TCHAR* Pathname, bool bIsDirectory)
```

Лямбда AST · строки 886–929

```
885 Захват лямбды — [&BasePathname, &ExpirationAge]
887 Если (bIsDirectory)
889   Возвращает true
892 Объявляет — FStringView PathnameView(Pathname);
893 Если (PathnameView.EndsWith(TEXT(".xml")) && PathnameView.StartsWith(BasePathname))
895   Если (IFileManager::Get().GetFileAgeSeconds(Pathname) > ExpirationAge.GetTotalSeconds())
898     Операция — static_assert(sizeof(decltype(FPlatformProcess::GetCurrentProcessId())) == 4, "The code below assumes the process ID is 4 bytes");
899     Объявляет — constexpr uint32 MaxPidStrLen = 10;
900     Объявляет — TCHAR PidStr[MaxPidStrLen + 1];
901     Объявляет — int32 CharIndex = 0;
902     Вызывает PathnameView.FindLastChar(TEXT('-'), CharIndex)
903     Вызывает PathnameView.RemovePrefix(CharIndex + 1)
904     Вызывает PathnameView.FindLastChar(TEXT('.'), CharIndex)
905     Вызывает PathnameView.RemoveSuffix(PathnameView.Len() - CharIndex)
907     Если (PathnameView.Len() <= MaxPidStrLen)
910       Вызывает PathnameView.CopyString(PidStr, PathnameView.Len())
911       Записывает в PidStr[PathnameView.Len()] значение TEXT('\0')
914       Объявляет — TCHAR* End = nullptr;
915       Объявляет — int64 ProcessId = FCString::Strtoi64(PidStr, &End, 10);
916       Если (End == PidStr + PathnameView.Len())
919         Если (!FPlatformProcess::IsApplicationRunning(static_cast<uint32>(ProcessId)))
921           Вызывает IFileManager::Get().Delete(Pathname)
928 Возвращает true
```

<a id="sym-1190902"></a>

## FGenericCrashContext::GetOutOfProcessCrashReporterExitCode

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 932 · function

```
TOptional<int32> FGenericCrashContext::GetOutOfProcessCrashReporterExitCode()
```

AST · строки 932–941

```
934 Объявляет — TOptional<int32> ExitCode;
935 Объявляет — int64 ExitCodeData = FPlatformAtomics::AtomicRead(&OutOfProcessCrashReporterExitCode);
936 Если (ExitCodeData & 0xFFFFFFFF00000000)
938   Вызывает ExitCode.Emplace(static_cast<int32>(ExitCodeData))
940 Возвращает ExitCode
```

<a id="sym-1190903"></a>

## FGenericCrashContext::SetOutOfProcessCrashReporterExitCode

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 943 · function

```
void FGenericCrashContext::SetOutOfProcessCrashReporterExitCode(int32 ExitCode)
```

AST · строки 943–947

```
945 Объявляет — int64 ExitCodeData = (1ll << 32) | ExitCode;
946 Вызывает FPlatformAtomics::AtomicStore(&OutOfProcessCrashReporterExitCode, ExitCodeData)
```

<a id="sym-1190904"></a>

## FGenericCrashContext::SerializeTempCrashContextToFile

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 949 · function

```
void FGenericCrashContext::SerializeTempCrashContextToFile()
```

AST · строки 949–984

```
951 Если (!IsOutOfProcessCrashReporter())
953   Завершает вызов без значения
956 Объявляет — FString SessionBuffer;
957 Вызывает SessionBuffer.Reserve(32 * 1024)
959 Вызывает AddHeader(SessionBuffer)
961 Вызывает SerializeSessionContext(SessionBuffer)
962 Вызывает SerializeUserSettings(SessionBuffer)
965 Вызывает BeginSection(SessionBuffer, EngineDataTag)
966 Перебор — for (const TPair<FString, FString>& Pair : NCached::EngineData)
968   Вызывает AddCrashPropertyInternal(SessionBuffer, *Pair.Key, *Pair.Value)
970 Вызывает EndSection(SessionBuffer, EngineDataTag)
973 Вызывает BeginSection(SessionBuffer, GameDataTag)
974 Перебор — for (const TPair<FString, FString>& Pair : NCached::GameData)
976   Вызывает AddCrashPropertyInternal(SessionBuffer, *Pair.Key, *Pair.Value)
978 Вызывает EndSection(SessionBuffer, GameDataTag)
980 Вызывает AddFooter(SessionBuffer)
982 Объявляет — const FString SessionFilePath = GetTempSessionContextFilePath(NCached::Session.ProcessId);
983 Вызывает FFileHelper::SaveStringToFile(SessionBuffer, *SessionFilePath)
```

<a id="sym-1190905"></a>

## FGenericCrashContext::SerializeSessionContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 988 · function

```
void FGenericCrashContext::SerializeSessionContext(FString & Buffer)
```

AST · строки 988–1095

```
990 Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::ProcessIdTag, NCached::Session.ProcessId)
991 Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::SecondsSinceStartTag, NCached::Session.SecondsSinceStart)
993 Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::IsInternalBuildTag, NCached::Session.bIsInternalBuild)
994 Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::IsPerforceBuildTag, NCached::Session.bIsPerforceBuild)
995 Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::IsWithDebugInfoTag, NCached::Session.bWithDebugInfo)
996 Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::IsSourceDistributionTag, NCached::Session.bIsSourceDistribution)
998 Если (FCString::Strlen(NCached::Session.GameName) > 0)
1000   Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::GameNameTag, NCached::Session.GameName)
1002 Иначе
1004   Объявляет — const TCHAR* ProjectName = FApp::GetProjectName();
1005   Если (ProjectName != nullptr && ProjectName[0] != 0)
1007     Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::GameNameTag, *FString::Printf(TEXT("UE-%s"), ProjectName))
1009   Иначе
1011     Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::GameNameTag, TEXT(""))
1014 Вызывает AddCrashPropertyInternal(Buffer, TEXT("ExecutableName"), NCached::Session.ExecutableName)
1015 Вызывает AddCrashPropertyInternal(Buffer, TEXT("BuildConfiguration"), NCached::Session.BuildConfigurationName)
1016 Вызывает AddCrashPropertyInternal(Buffer, TEXT("GameSessionID"), NCached::Session.GameSessionID)
1018 Вызывает AddCrashPropertyInternal(Buffer, TEXT("PlatformName"), NCached::Session.PlatformName)
1019 Вызывает AddCrashPropertyInternal(Buffer, TEXT("PlatformFullName"), NCached::Session.PlatformName)
1020 Вызывает AddCrashPropertyInternal(Buffer, TEXT("PlatformNameIni"), NCached::Session.PlatformNameIni)
1021 Вызывает AddCrashPropertyInternal(Buffer, TEXT("EngineMode"), NCached::Session.EngineMode)
1022 Вызывает AddCrashPropertyInternal(Buffer, TEXT("EngineModeEx"), NCached::Session.EngineModeEx)
1024 Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::DeploymentNameTag, NCached::Session.DeploymentName)
1026 Вызывает AddCrashPropertyInternal(Buffer, TEXT("EngineVersion"), NCached::Session.EngineVersion)
1027 Вызывает AddCrashPropertyInternal(Buffer, TEXT("EngineCompatibleVersion"), NCached::Session.EngineCompatibleVersion)
1028 Вызывает AddCrashPropertyInternal(Buffer, TEXT("CommandLine"), NCached::Session.CommandLine)
1029 Вызывает AddCrashPropertyInternal(Buffer, TEXT("LanguageLCID"), NCached::Session.LanguageLCID)
1030 Вызывает AddCrashPropertyInternal(Buffer, TEXT("AppDefaultLocale"), NCached::Session.DefaultLocale)
1031 Вызывает AddCrashPropertyInternal(Buffer, BuildVersionTag, NCached::Session.BuildVersion)
1032 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Symbols"), NCached::Session.SymbolsLabel)
1033 Вызывает AddCrashPropertyInternal(Buffer, TEXT("IsUERelease"), NCached::Session.bIsUERelease)
1036 Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::IsRequestingExitTag, NCached::Session.bIsExitRequested)
1040 Объявляет — const bool bSendUserName = NCached::Session.bIsInternalBuild;
1041 Объявляет — FString SanitizedUserName = FString(NCached::Session.UserName).Replace(TEXT("."), TEXT(""));
1042 Вызывает AddCrashPropertyInternal(Buffer, TEXT("UserName"), bSendUserName ? *SanitizedUserName : TEXT(""))
1044 Вызывает AddCrashPropertyInternal(Buffer, TEXT("BaseDir"), NCached::Session.BaseDir)
1045 Вызывает AddCrashPropertyInternal(Buffer, TEXT("RootDir"), NCached::Session.RootDir)
1046 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MachineId"), *FString(NCached::Session.LoginIdStr).ToUpper())
1047 Вызывает AddCrashPropertyInternal(Buffer, TEXT("LoginId"), NCached::Session.LoginIdStr)
1048 Вызывает AddCrashPropertyInternal(Buffer, TEXT("EpicAccountId"), NCached::Session.EpicAccountId)
1050 Вызывает AddCrashPropertyInternal(Buffer, TEXT("SourceContext"), TEXT(""))
1051 Вызывает AddCrashPropertyInternal(Buffer, TEXT("UserDescription"), TEXT(""))
1052 Вызывает AddCrashPropertyInternal(Buffer, TEXT("UserActivityHint"), NCached::Session.UserActivityHint)
1053 Вызывает AddCrashPropertyInternal(Buffer, TEXT("CrashDumpMode"), NCached::Session.CrashDumpMode)
1054 Вызывает AddCrashPropertyInternal(Buffer, TEXT("GameStateName"), NCached::Session.GameStateName)
1057 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.NumberOfCores"), NCached::Session.NumberOfCores)
1058 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.NumberOfCoresIncludingHyperthreads"), NCached::Session.NumberOfCoresIncludingHyperthreads)
1059 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.Is64bitOperatingSystem"), 1)
1061 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.CPUVendor"), NCached::Session.CPUVendor)
1062 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.CPUBrand"), NCached::Session.CPUBrand)
1063 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.CPUModelID"), NCached::Session.CPUModelID)
1064 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.CPUMicrocodeRevision"), NCached::Session.CPUMicrocodeRevision)
1065 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.PrimaryGPUBrand"), NCached::Session.PrimaryGPUBrand)
1066 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.OSVersionMajor"), NCached::Session.OsVersion)
1067 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.OSVersionMinor"), NCached::Session.OsSubVersion)
1068 Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.AnticheatProvider"), NCached::Session.AnticheatProvider)
1069 Если (NCached::Session.bIsStuck)
1071   Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.IsStuck"), NCached::Session.bIsStuck)
1072   Вызывает AddCrashPropertyInternal(Buffer, TEXT("Misc.StuckThreadId"), NCached::Session.StuckThreadId)
1078 Объявляет — const FPlatformMemoryConstants& MemConstants = FPlatformMemory::GetConstants();
1080 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.TotalPhysical"), (uint64) MemConstants.TotalPhysical)
1081 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.TotalVirtual"), (uint64) MemConstants.TotalVirtual)
1082 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.PageSize"), (uint64) MemConstants.PageSize)
1083 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.TotalPhysicalGB"), MemConstants.TotalPhysicalGB)
1086 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.AvailablePhysical"), (uint64) NCached::Session.MemoryStats.AvailablePhysical)
1087 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.AvailableVirtual"), (uint64) NCached::Session.MemoryStats.AvailableVirtual)
1088 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.UsedPhysical"), (uint64) NCached::Session.MemoryStats.UsedPhysical)
1089 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.PeakUsedPhysical"), (uint64) NCached::Session.MemoryStats.PeakUsedPhysical)
1090 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.UsedVirtual"), (uint64) NCached::Session.MemoryStats.UsedVirtual)
1091 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.PeakUsedVirtual"), (uint64) NCached::Session.MemoryStats.PeakUsedVirtual)
1092 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.bIsOOM"), (int) NCached::Session.bIsOOM)
1093 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.OOMAllocationSize"), NCached::Session.OOMAllocationSize)
1094 Вызывает AddCrashPropertyInternal(Buffer, TEXT("MemoryStats.OOMAllocationAlignment"), NCached::Session.OOMAllocationAlignment)
```

<a id="sym-1190906"></a>

## FGenericCrashContext::SerializeUserSettings

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1097 · function

```
void FGenericCrashContext::SerializeUserSettings(FString & Buffer)
```

AST · строки 1097–1103

```
1099 Вызывает AddCrashPropertyInternal(Buffer, TEXT("NoDialog"), NCached::UserSettings.bNoDialog)
1100 Вызывает AddCrashPropertyInternal(Buffer, TEXT("SendUnattendedBugReports"), NCached::UserSettings.bSendUnattendedBugReports)
1101 Вызывает AddCrashPropertyInternal(Buffer, TEXT("SendUsageData"), NCached::UserSettings.bSendUsageData)
1102 Вызывает AddCrashPropertyInternal(Buffer, FGenericCrashContext::LogFilePathTag, FPlatformOutputDevices::GetAbsoluteLogFilename())
```

<a id="sym-1190907"></a>

## FGenericCrashContext::SerializeContentToBuffer

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1107 · function

```
void FGenericCrashContext::SerializeContentToBuffer() const
```

AST · строки 1107–1206

```
1111 Вызывает CommonBuffer.Reset()
1113 Объявляет — TCHAR CrashGUID[CrashGUIDLength];
1114 Вызывает GetUniqueCrashName(CrashGUID, CrashGUIDLength)
1118 Вызывает AddHeader(CommonBuffer)
1120 Вызывает BeginSection( CommonBuffer, RuntimePropertiesTag )
1121 Вызывает AddCrashProperty( CrashVersionTag, (int32)ECrashDescVersions::VER_3_CrashContext )
1122 Вызывает AddCrashProperty( ExecutionGuidTag, *ExecutionGuid.ToString() )
1123 Вызывает AddCrashProperty( CrashGuidTag, (const TCHAR*)CrashGUID)
1125 Вызывает AddCrashProperty( IsEnsureTag, (Type == ECrashContextType::Ensure) )
1126 Вызывает AddCrashProperty( IsStallTag, (Type == ECrashContextType::Stall) )
1127 Вызывает AddCrashProperty( IsAssertTag, (Type == ECrashContextType::Assert) )
1128 Вызывает AddCrashProperty( CrashTypeTag, GetCrashTypeString(Type) )
1129 Вызывает AddCrashProperty( ErrorMessageTag, ErrorMessage )
1130 Вызывает AddCrashProperty( CrashReporterMessageTag, NCached::Session.CrashReportClientRichText )
1131 Вызывает AddCrashProperty( AttendedStatusTag, NCached::Session.AttendedStatus)
1133 Вызывает SerializeSessionContext(CommonBuffer)
1136 Вызывает AddCrashProperty( TEXT( "NumMinidumpFramesToIgnore"), NumMinidumpFramesToIgnore )
1139 Обновляет CommonBuffer операцией += с TEXT("<CallStack>")
1140 Обновляет CommonBuffer операцией += с GetCallstackProperty()
1141 Обновляет CommonBuffer операцией += с TEXT("</CallStack>")
1142 Обновляет CommonBuffer операцией += с LINE_TERMINATOR
1146 Вызывает AddPortableCallStack()
1147 Вызывает AddPortableCallStackHash()
1149 Вызывает AddGPUBreadcrumbs()
1152 Объявляет — FString AllThreadStacks;
1153 Если (GetPlatformAllThreadContextsString(AllThreadStacks))
1155   Обновляет CommonBuffer операцией += с TEXT("<Threads>")
1156   Обновляет CommonBuffer операцией += с AllThreadStacks
1157   Обновляет CommonBuffer операцией += с TEXT("</Threads>")
1158   Обновляет CommonBuffer операцией += с LINE_TERMINATOR
1162 Вызывает EndSection( CommonBuffer, RuntimePropertiesTag )
1165 Вызывает BeginSection( CommonBuffer, PlatformPropertiesTag )
1166 Вызывает AddPlatformSpecificProperties()
1168 Вызывает AddCrashProperty(TEXT("PlatformCallbackResult"), NCached::Session.CrashTrigger)
1170 Вызывает AddCrashProperty(TEXT("CrashTrigger"), NCached::Session.CrashTrigger)
1171 Вызывает EndSection( CommonBuffer, PlatformPropertiesTag )
1174 Вызывает BeginSection( CommonBuffer, EngineDataTag )
1175 Перебор — for (const TPair<FString, FString>& Pair : NCached::EngineData)
1177   Вызывает AddCrashProperty( *Pair.Key, *Pair.Value)
1179 Вызывает EndSection( CommonBuffer, EngineDataTag )
1182 Вызывает BeginSection( CommonBuffer, GameDataTag )
1183 Перебор — for (const TPair<FString, FString>& Pair : NCached::GameData)
1185   Вызывает AddCrashProperty( *Pair.Key, *Pair.Value)
1187 Вызывает EndSection( CommonBuffer, GameDataTag )
1191 Ветка препроцессора — #if PLATFORM_DESKTOP
1192   Если (NCached::EnabledPluginsList.Num() > 0)
1194     Вызывает BeginSection(CommonBuffer, EnabledPluginsTag)
1196     Перебор — for (const FString& Str : NCached::EnabledPluginsList)
1198       Вызывает AddCrashProperty(TEXT("Plugin"), *Str)
1201     Вызывает EndSection(CommonBuffer, EnabledPluginsTag)
1205 Вызывает AddFooter(CommonBuffer)
```

<a id="sym-1190908"></a>

## FGenericCrashContext::GetCallstackProperty

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1208 · function

```
const TCHAR * FGenericCrashContext::GetCallstackProperty() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1211

```
1210 Возвращает TEXT("")
```

<a id="sym-1190909"></a>

## FGenericCrashContext::SetEngineExit

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1213 · function

```
void FGenericCrashContext::SetEngineExit(bool bIsExiting)
```

AST · строки 1213–1216

```
1215 Записывает в NCached::Session.bIsExitRequested значение IsEngineExitRequested()
```

<a id="sym-1190910"></a>

## FGenericCrashContext::SetNumMinidumpFramesToIgnore

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1218 · function

```
void FGenericCrashContext::SetNumMinidumpFramesToIgnore(int InNumMinidumpFramesToIgnore)
```

Выполняет присваивание NumMinidumpFramesToIgnore из InNumMinidumpFramesToIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1218–1221

```
1220 Записывает в NumMinidumpFramesToIgnore значение InNumMinidumpFramesToIgnore
```

<a id="sym-1190911"></a>

## FGenericCrashContext::SetDeploymentName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1223 · function

```
void FGenericCrashContext::SetDeploymentName(const FString & EpicApp)
```

Передаёт управление NCached::Set с аргументами NCached::Session.DeploymentName, *EpicApp. Сам вызов записан как отдельная инструкция.

AST · строки 1223–1226

```
1225 Вызывает NCached::Set(NCached::Session.DeploymentName, *EpicApp)
```

<a id="sym-1190912"></a>

## FGenericCrashContext::GetDeploymentName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1228 · function

```
const TCHAR * FGenericCrashContext::GetDeploymentName()
```

AST · строки 1228–1231

```
1230 Возвращает NCached::Session.DeploymentName
```

<a id="sym-1190913"></a>

## FGenericCrashContext::SetCrashTrigger

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1233 · function

```
void FGenericCrashContext::SetCrashTrigger(ECrashTrigger Type)
```

AST · строки 1233–1236

```
1235 Записывает в NCached::Session.CrashTrigger значение (int32)Type
```

<a id="sym-1190914"></a>

## FGenericCrashContext::GetCrashTrigger

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1238 · function

```
ECrashTrigger FGenericCrashContext::GetCrashTrigger()
```

AST · строки 1238–1241

```
1240 Возвращает (ECrashTrigger)NCached::Session.CrashTrigger
```

<a id="sym-1190915"></a>

## FGenericCrashContext::GetUniqueCrashName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1243 · function

```
void FGenericCrashContext::GetUniqueCrashName(TCHAR * GUIDBuffer,int32 BufferSize) const
```

AST · строки 1243–1246

```
1245 Вызывает FCString::Snprintf(GUIDBuffer, BufferSize, TEXT("%s_%04i"), NCached::Session.CrashGUIDRoot, CrashContextIndex)
```

<a id="sym-1190916"></a>

## FGenericCrashContext::IsFullCrashDump

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1248 · function

```
const bool FGenericCrashContext::IsFullCrashDump() const
```

AST · строки 1248–1259

```
1250 Если (FGenericCrashContext::IsTypeContinuable(Type))
1252   Возвращает (NCached::Session.CrashDumpMode == (int32)ECrashDumpMode::FullDumpAlways)
1254 Иначе
1256   Возвращает (NCached::Session.CrashDumpMode == (int32)ECrashDumpMode::FullDump) || (NCached::Session.CrashDumpMode == (int32)ECrashDumpMode::FullDumpAlways)
```

<a id="sym-1190917"></a>

## FGenericCrashContext::SerializeAsXML

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1261 · function

```
void FGenericCrashContext::SerializeAsXML(const TCHAR * Filename) const
```

AST · строки 1261–1266

```
1263 Вызывает SerializeContentToBuffer()
1265 Вызывает FFileHelper::SaveStringToFile( CommonBuffer, Filename, FFileHelper::EEncodingOptions::AutoDetect )
```

<a id="sym-1190918"></a>

## FGenericCrashContext::AddCrashPropertyInternal

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1268 · function

```
void FGenericCrashContext::AddCrashPropertyInternal(FString & Buffer,FStringView PropertyName,FStringView PropertyValue)
```

AST с фрагментами · строки 1268–1275

```
1270 Вызывает Buffer.Appendf(TEXT("<%.*s>%s</%.*s>" LINE_TERMINATOR_ANSI), PropertyName.Len(), PropertyName.GetData(), *FXmlEscapedString(PropertyValue), PropertyName.Len(), PropertyName.GetData() )
```

<a id="sym-1190919"></a>

## FGenericCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1277 · function

```
void FGenericCrashContext::AddPlatformSpecificProperties() const
```

AST · строки 1277–1281

```
1278 Пустое тело функции.
```

<a id="sym-1190920"></a>

## FGenericCrashContext::ShouldIncludeInPortableCallStackHash

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1283 · function

```
bool FGenericCrashContext::ShouldIncludeInPortableCallStackHash(const FCrashStackFrame & Frame) const
```

AST · строки 1283–1294

```
1286 Объявляет — static const TCHAR* ExeName = FPlatformProcess::ExecutableName();
1289 Объявляет — const TCHAR* UEEditorName = TEXT("UnrealEditor");
1293 Возвращает Frame.ModuleName == ExeName || Frame.ModuleName.Contains(UEEditorName)
```

<a id="sym-1190921"></a>

## FGenericCrashContext::AddPortableCallStackHash

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1296 · function

```
void FGenericCrashContext::AddPortableCallStackHash() const
```

AST · строки 1296–1324

```
1298 Если (CallStack.Num() == 0)
1300   Вызывает AddCrashProperty(TEXT("PCallStackHash"), TEXT(""))
1301   Завершает вызов без значения
1304 Объявляет — FSHA1 Sha;
1305 Объявляет — FSHAHash Hash;
1307 Цикл — for (TArray<FCrashStackFrame>::TConstIterator It(CallStack); It; ++It)
1309   Если (ShouldIncludeInPortableCallStackHash(*It))
1311     Вызывает Sha.Update(reinterpret_cast<const uint8*>(&It->Offset), sizeof(It->Offset))
1315 Вызывает Sha.Final()
1316 Вызывает Sha.GetHash(Hash.Hash)
1318 Объявляет — FString EscapedPortableHash;
1321 Вызывает AppendEscapedXMLString(EscapedPortableHash, *Hash.ToString())
1323 Вызывает AddCrashProperty(TEXT("PCallStackHash"), *EscapedPortableHash)
```

<a id="sym-1190922"></a>

## FGenericCrashContext::AppendPortableCallstack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1326 · function

```
void FGenericCrashContext::AppendPortableCallstack(FString & OutBuffer,TConstArrayView<FCrashStackFrame> StackFrames)
```

AST с фрагментами · строки 1326–1341

```
1328 Обновляет OutBuffer операцией += с LINE_TERMINATOR
1331 Объявляет — int32 MaxModuleLength = 0;
1332 Перебор — for (const FCrashStackFrame& Frame : StackFrames)
1334   Записывает в MaxModuleLength значение FMath::Max(MaxModuleLength, FXmlEscapedString(Frame.ModuleName).Len())
1337 Перебор — for (const FCrashStackFrame& Frame : StackFrames)
1339   Вызывает OutBuffer.Appendf(TEXT("%-*s 0x%016llx + %-16llx" LINE_TERMINATOR_ANSI), MaxModuleLength + 1, *FXmlEscapedString(Frame.ModuleName), Frame.BaseAddress, Frame.Offset)
```

<a id="sym-1190923"></a>

## FGenericCrashContext::AddPortableCallStack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1343 · function

```
void FGenericCrashContext::AddPortableCallStack() const
```

AST · строки 1343–1354

```
1345 Если (CallStack.Num() == 0)
1347   Вызывает AddCrashProperty(PortableCallStackTag, TEXT(""))
1348   Завершает вызов без значения
1351 Вызывает BeginSection(CommonBuffer, PortableCallStackTag)
1352 Вызывает AppendPortableCallstack(CommonBuffer, CallStack)
1353 Вызывает EndSection(CommonBuffer, PortableCallStackTag)
```

<a id="sym-1190924"></a>

## FGenericCrashContext::AddGPUBreadcrumbs

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1356 · function

```
void FGenericCrashContext::AddGPUBreadcrumbs() const
```

AST · строки 1356–1383

```
1358 Если (!NCached::GPUBreadcrumbs.IsSet())
1360   Завершает вызов без значения
1363 Вызывает BeginSection(CommonBuffer, TEXT("GPUBreadcrumbs"))
1368 Вызывает AddCrashProperty(TEXT("FormatVersion"), NCached::GPUBreadcrumbs->Version)
1369 Вызывает AddCrashProperty(TEXT("Source"), NCached::GPUBreadcrumbs->SourceName)
1371 Перебор — for (auto& [Queue, Breadcrumbs] : NCached::GPUBreadcrumbs->Queues)
1373   Вызывает BeginSection(CommonBuffer, TEXT("Queue"))
1375   Вызывает AddCrashProperty(TEXT("Name"), Queue)
1376   Вызывает AddCrashProperty(TEXT("FullHash"), Breadcrumbs.FullHash.ToString())
1377   Вызывает AddCrashProperty(TEXT("ActiveHash"), Breadcrumbs.ActiveHash.ToString())
1378   Вызывает AddCrashProperty(TEXT("Breadcrumbs"), Breadcrumbs.BreadcrumbString)
1380   Вызывает EndSection(CommonBuffer, TEXT("Queue"))
1382 Вызывает EndSection(CommonBuffer, TEXT("GPUBreadcrumbs"))
```

<a id="sym-1190925"></a>

## FGenericCrashContext::AddHeader

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1385 · function

```
void FGenericCrashContext::AddHeader(FString & Buffer)
```

AST с фрагментами · строки 1385–1389

```
1387 Обновляет Buffer операцией += с TEXT("<?xml version=\"1.0\" encoding=\"UTF-8\"?>" LINE_TERMINATOR_ANSI)
1388 Вызывает BeginSection(Buffer, TEXT("FGenericCrashContext") )
```

<a id="sym-1190926"></a>

## FGenericCrashContext::AddFooter

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1391 · function

```
void FGenericCrashContext::AddFooter(FString & Buffer)
```

AST · строки 1391–1394

```
1393 Вызывает EndSection(Buffer, TEXT( "FGenericCrashContext" ))
```

<a id="sym-1190927"></a>

## FGenericCrashContext::BeginSection

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1396 · function

```
void FGenericCrashContext::BeginSection(FString & Buffer,const TCHAR * SectionName)
```

AST с фрагментами · строки 1396–1399

```
1398 Вызывает Buffer.Appendf(TEXT("<%s>" LINE_TERMINATOR_ANSI), SectionName)
```

<a id="sym-1190928"></a>

## FGenericCrashContext::EndSection

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1401 · function

```
void FGenericCrashContext::EndSection(FString & Buffer,const TCHAR * SectionName)
```

AST с фрагментами · строки 1401–1404

```
1403 Вызывает Buffer.Appendf(TEXT("</%s>" LINE_TERMINATOR_ANSI), SectionName)
```

<a id="sym-1190929"></a>

## FGenericCrashContext::AddSection

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1406 · function

```
void FGenericCrashContext::AddSection(FString & Buffer,const TCHAR * SectionName,const FString & SectionContent)
```

AST · строки 1406–1411

```
1408 Вызывает BeginSection(Buffer, SectionName)
1409 Вызывает Buffer.Appendf(TEXT("%s"), *FXmlEscapedString(SectionContent))
1410 Вызывает EndSection(Buffer, SectionName)
```

<a id="sym-1190930"></a>

## AppendEscapedXMLString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1414 · function

```
void AppendEscapedXMLString(DEST & OutBuffer,FStringView Text)
```

AST · строки 1414–1446

```
1416 Если (Text.IsEmpty())
1418   Завершает вызов без значения
1421 Перебор — for (TCHAR C : Text)
1423   Выбор ветви — switch (C)
1425     Ветка TCHAR('&')
1426       Обновляет OutBuffer операцией += с TEXT("&amp;")
1427       Выходит из ближайшего цикла или switch — break;
1428     Ветка TCHAR('"')
1429       Обновляет OutBuffer операцией += с TEXT("&quot;")
1430       Выходит из ближайшего цикла или switch — break;
1431     Ветка TCHAR('\'')
1432       Обновляет OutBuffer операцией += с TEXT("&apos;")
1433       Выходит из ближайшего цикла или switch — break;
1434     Ветка TCHAR('<')
1435       Обновляет OutBuffer операцией += с TEXT("&lt;")
1436       Выходит из ближайшего цикла или switch — break;
1437     Ветка TCHAR('>')
1438       Обновляет OutBuffer операцией += с TEXT("&gt;")
1439       Выходит из ближайшего цикла или switch — break;
1440     Ветка TCHAR('\r')
1441       Выходит из ближайшего цикла или switch — break;
1442     Ветка default
1443       Обновляет OutBuffer операцией += с C
1444   Операция — ;
```

<a id="sym-1190931"></a>

## FGenericCrashContext::AppendEscapedXMLString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1448 · function

```
void FGenericCrashContext::AppendEscapedXMLString(FString & OutBuffer,FStringView Text)
```

AST · строки 1448–1451

```
1450 Вызывает ::AppendEscapedXMLString(OutBuffer, Text)
```

<a id="sym-1190932"></a>

## FGenericCrashContext::AppendEscapedXMLString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1453 · function

```
void FGenericCrashContext::AppendEscapedXMLString(FStringBuilderBase & OutBuffer,FStringView Text)
```

AST · строки 1453–1456

```
1455 Вызывает ::AppendEscapedXMLString(OutBuffer, Text)
```

<a id="sym-1190933"></a>

## FGenericCrashContext::UnescapeXMLString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1458 · function

```
FString FGenericCrashContext::UnescapeXMLString(const FString & Text)
```

AST · строки 1458–1466

```
1460 Возвращает Text .Replace(TEXT("&amp;"), TEXT("&")) .Replace(TEXT("&quot;"), TEXT("\"")) .Replace(TEXT("&apos;"), TEXT("'")) .Replace(TEXT("&lt;"), TEXT("<")) .Replace(TEXT("&gt;"), TEXT(">"))
```

<a id="sym-1190934"></a>

## FGenericCrashContext::GetCrashGameName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1468 · function

```
FString FGenericCrashContext::GetCrashGameName()
```

Возвращает результат FString с аргументами NCached::Session.GameName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1468–1471

```
1470 Возвращает FString(NCached::Session.GameName)
```

<a id="sym-1190935"></a>

## FGenericCrashContext::GetCrashTypeString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1473 · function

```
const TCHAR * FGenericCrashContext::GetCrashTypeString(ECrashContextType Type)
```

AST · строки 1473–1496

```
1475 Выбор ветви — switch (Type)
1477   Ветка ECrashContextType::Hang
1478     Возвращает CrashTypeHang
1479   Ветка ECrashContextType::GPUCrash
1480     Возвращает CrashTypeGPU
1481   Ветка ECrashContextType::Ensure
1482     Возвращает CrashTypeEnsure
1483   Ветка ECrashContextType::Stall
1484     Возвращает CrashTypeStall
1485   Ветка ECrashContextType::Assert
1486     Возвращает CrashTypeAssert
1487   Ветка ECrashContextType::AbnormalShutdown
1488     Возвращает CrashTypeAbnormalShutdown
1489   Ветка ECrashContextType::OutOfMemory
1490     Возвращает CrashTypeOutOfMemory
1491   Ветка ECrashContextType::VerseRuntimeError
1492     Возвращает CrashTypeVerseRuntimeError
1493   Ветка default
1494     Возвращает CrashTypeCrash
```

<a id="sym-1190936"></a>

## FGenericCrashContext::GetCrashConfigFilePath

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1498 · function

```
const TCHAR * FGenericCrashContext::GetCrashConfigFilePath()
```

AST · строки 1498–1507

```
1500 Если (FCString::Strlen(NCached::Session.CrashConfigFilePath) == 0)
1502   Объявляет — FString CrashConfigFilePath = FPaths::Combine(GetCrashConfigFolder(), NCached::Session.CrashGUIDRoot, FGenericCrashContext::CrashConfigFileNameW);
1503   Записывает в CrashConfigFilePath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*CrashConfigFilePath)
1504   Вызывает NCached::Set(NCached::Session.CrashConfigFilePath, *CrashConfigFilePath)
1506 Возвращает NCached::Session.CrashConfigFilePath
```

<a id="sym-1190937"></a>

## FGenericCrashContext::GetCrashConfigFolder

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1509 · function

```
const TCHAR * FGenericCrashContext::GetCrashConfigFolder()
```

AST · строки 1509–1517

```
1511 Объявляет — static FString CrashConfigFolder;
1512 Если (CrashConfigFolder.IsEmpty())
1514   Записывает в CrashConfigFolder значение FPaths::Combine(*FPaths::GeneratedConfigDir(), TEXT("CrashReportClient"))
1516 Возвращает *CrashConfigFolder
```

<a id="sym-1190938"></a>

## FGenericCrashContext::PurgeOldCrashConfig

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1519 · function

```
void FGenericCrashContext::PurgeOldCrashConfig()
```

AST · строки 1519–1542

```
1521 Объявляет — int32 PurgeDays = 2;
1522 Вызывает GConfig->GetInt(ConfigSectionName, CrashConfigPurgeDays, PurgeDays, GEngineIni)
1524 Если (PurgeDays > 0)
1526   Объявляет — IFileManager& FileManager = IFileManager::Get();
1529   Объявляет — TArray<FString> Directories;
1530   Вызывает FileManager.FindFiles(Directories, *(FPaths::Combine(GetCrashConfigFolder(), CrashGUIDRootPrefix) + TEXT("*")), false, true)
1532   Перебор — for (const FString& Dir : Directories)
1534     Объявляет — const FString CrashConfigDirectory = FPaths::Combine(GetCrashConfigFolder(), *Dir);
1535     Объявляет — const FDateTime DirectoryAccessTime = FileManager.GetTimeStamp(*CrashConfigDirectory);
1536     Если (FDateTime::Now() - DirectoryAccessTime > FTimespan::FromDays(PurgeDays))
1538       Вызывает FileManager.DeleteDirectory(*CrashConfigDirectory, false, true)
```

<a id="sym-1190939"></a>

## FGenericCrashContext::SetEpicAccountId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1544 · function

```
void FGenericCrashContext::SetEpicAccountId(const FString & EpicAccountId)
```

Передаёт управление NCached::Set с аргументами NCached::Session.EpicAccountId, *EpicAccountId. Сам вызов записан как отдельная инструкция.

AST · строки 1544–1547

```
1546 Вызывает NCached::Set(NCached::Session.EpicAccountId, *EpicAccountId)
```

<a id="sym-1190940"></a>

## FGenericCrashContext::ResetEngineData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1549 · function

```
void FGenericCrashContext::ResetEngineData()
```

AST · строки 1549–1553

```
1551 Вызывает NCached::EngineData.Reset()
1552 Вызывает OnEngineDataReset.Broadcast()
```

<a id="sym-1190941"></a>

## FGenericCrashContext::SetEngineData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1555 · function

```
void FGenericCrashContext::SetEngineData(const FString & Key,const FString & Value)
```

AST · строки 1555–1583

```
1557 Если (Value.Len() == 0)
1560   Вызывает UE_SUPPRESS(LogCrashContext, VeryVerbose, { if (NCached::EngineData.Find(Key)) { UE_LOGF(LogCrashContext, VeryVerbose, "FGenericCrashContext::SetEngineData(%ls, <RemoveKey>)", *Key); } })
1567   Вызывает NCached::EngineData.Remove(Key)
1569 Иначе
1571   Объявляет — FString& OldVal = NCached::EngineData.FindOrAdd(Key);
1572   Вызывает UE_SUPPRESS(LogCrashContext, VeryVerbose, { if (OldVal != Value) { UE_LOGF(LogCrashContext, VeryVerbose, "FGenericCrashContext::SetEngineData(%ls, %ls)", *Key, *Value); } })
1579   Записывает в OldVal значение Value
1582 Вызывает OnEngineDataSet.Broadcast(Key, Value)
```

<a id="sym-1190942"></a>

## FGenericCrashContext::SetGPUBreadcrumbs

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1585 · function

```
void FGenericCrashContext::SetGPUBreadcrumbs(FGPUBreadcrumbCrashData && Data)
```

AST · строки 1585–1592

```
1588 Если (!NCached::GPUBreadcrumbs.IsSet() || NCached::GPUBreadcrumbs->SourceName != TEXT("RHI") || Data.SourceName == TEXT("RHI"))
1590   Вызывает NCached::GPUBreadcrumbs.Emplace(MoveTemp(Data))
```

<a id="sym-1190943"></a>

## FGenericCrashContext::GetEngineData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1594 · function

```
const TMap<FString,FString> & FGenericCrashContext::GetEngineData()
```

Границы Ctags · строки 1594–1597

```
1596 Возвращает NCached::EngineData
```

<a id="sym-1190944"></a>

## FGenericCrashContext::GetEngineData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1600 · function

```
const FString * FGenericCrashContext::GetEngineData(const FString & Key)
```

Возвращает результат NCached::EngineData.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1600–1603

```
1602 Возвращает NCached::EngineData.Find(Key)
```

<a id="sym-1190945"></a>

## FGenericCrashContext::ResetGameData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1605 · function

```
void FGenericCrashContext::ResetGameData()
```

AST · строки 1605–1609

```
1607 Вызывает NCached::GameData.Reset()
1608 Вызывает OnGameDataReset.Broadcast()
```

<a id="sym-1190946"></a>

## FGenericCrashContext::SetGameData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1611 · function

```
void FGenericCrashContext::SetGameData(const FString & Key,const FString & Value)
```

AST · строки 1611–1639

```
1613 Если (Value.Len() == 0)
1616   Вызывает UE_SUPPRESS(LogCrashContext, VeryVerbose, { if (NCached::GameData.Find(Key)) { UE_LOGF(LogCrashContext, VeryVerbose, "FGenericCrashContext::SetGameData(%ls, <RemoveKey>)", *Key); } })
1623   Вызывает NCached::GameData.Remove(Key)
1625 Иначе
1627   Объявляет — FString& OldVal = NCached::GameData.FindOrAdd(Key);
1628   Вызывает UE_SUPPRESS(LogCrashContext, VeryVerbose, { if (OldVal != Value) { UE_LOGF(LogCrashContext, VeryVerbose, "FGenericCrashContext::SetGameData(%ls, %ls)", *Key, *Value); } })
1635   Записывает в OldVal значение Value
1638 Вызывает OnGameDataSet.Broadcast(Key, Value)
```

<a id="sym-1190947"></a>

## FGenericCrashContext::GetGameData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1641 · function

```
const TMap<FString,FString> & FGenericCrashContext::GetGameData()
```

Границы Ctags · строки 1641–1644

```
1643 Возвращает NCached::GameData
```

<a id="sym-1190948"></a>

## FGenericCrashContext::GetGameData

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1647 · function

```
const FString * FGenericCrashContext::GetGameData(const FString & Key)
```

Возвращает результат NCached::GameData.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1647–1650

```
1649 Возвращает NCached::GameData.Find(Key)
```

<a id="sym-1190949"></a>

## FGenericCrashContext::AddPlugin

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1652 · function

```
void FGenericCrashContext::AddPlugin(const FString & PluginDesc)
```

Передаёт управление NCached::EnabledPluginsList.Add с аргументами PluginDesc. Сам вызов записан как отдельная инструкция.

AST · строки 1652–1655

```
1654 Вызывает NCached::EnabledPluginsList.Add(PluginDesc)
```

<a id="sym-1190950"></a>

## FGenericCrashContext::AddFile

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1657 · function

```
void FGenericCrashContext::AddFile(const FString & AbsoluteSourcePath)
```

AST · строки 1657–1661

```
1659 Объявляет — FScopeLock Lock(&NCached::CriticalSection);
1660 Вызывает NCached::FilePaths.Add(AbsoluteSourcePath)
```

<a id="sym-1190951"></a>

## FGenericCrashContext::DumpLog

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1663 · function

```
FString FGenericCrashContext::DumpLog(const FString & CrashFolderAbsolute)
```

AST · строки 1663–1706

```
1666 Объявляет — const FString LogSrcAbsolute = FPlatformOutputDevices::GetAbsoluteLogFilename();
1667 Объявляет — FString LogFilename = FPaths::GetCleanFilename(LogSrcAbsolute);
1668 Объявляет — const FString LogDstAbsolute = FPaths::Combine(*CrashFolderAbsolute, *LogFilename);
1671 Ветка препроцессора — #if !NO_LOGGING
1672   Объявляет — bool bMemoryOnly = FPlatformOutputDevices::GetLog()->IsMemoryOnly();
1673   Объявляет — bool bBacklogEnabled = FOutputDeviceRedirector::Get()->HasBacklogForCrash();
1675   Если (bMemoryOnly || bBacklogEnabled)
1677     Объявляет — TUniquePtr<FArchive> LogFile(IFileManager::Get().CreateFileWriter(*LogDstAbsolute, FILEWRITE_AllowRead));
1678     Если (LogFile)
1680       Если (bMemoryOnly)
1682         Вызывает FPlatformOutputDevices::GetLog()->Dump(*LogFile)
1684       Иначе
1686         Объявляет — FCrashBacklogOutputDevice Wrapper(LogFile.Get());
1687         Вызывает Wrapper.SetSuppressEventTag(!GCrashContextFormatEarlyCrashLog)
1688         Объявляет — TGuardValue GuardPrintLogTimes(GPrintLogTimes, ELogTimes::SinceGStartTime);
1689         Вызывает GLog->SerializeBacklogForCrash(&Wrapper)
1692       Вызывает LogFile->Flush()
1695   Иначе
1697     Объявляет — const bool bReplace = true;
1698     Объявляет — const bool bEvenIfReadOnly = false;
1699     Объявляет — const bool bAttributes = false;
1700     Объявляет — FCopyProgress* const CopyProgress = nullptr;
1701     Вызывает static_cast<void>(IFileManager::Get().Copy(*LogDstAbsolute, *LogSrcAbsolute, bReplace, bEvenIfReadOnly, bAttributes, CopyProgress, FILEREAD_AllowWrite, FILEWRITE_AllowRead))
1705 Возвращает LogDstAbsolute
```

<a id="sym-1190952"></a>

## FGenericCrashContext::CapturePortableCallStack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1708 · function

```
void FGenericCrashContext::CapturePortableCallStack(void * ErrorProgramCounter,void * Context)
```

AST · строки 1708–1735

```
1711 Объявляет — static const int StackTraceMaxDepth = 100;
1712 Объявляет — uint64 StackTrace[StackTraceMaxDepth];
1713 Вызывает FMemory::Memzero(StackTrace)
1714 Объявляет — int32 StackTraceDepth = FPlatformStackWalk::CaptureStackBackTrace(StackTrace, StackTraceMaxDepth, Context);
1716 Объявляет — const uint64* StackTraceCursor = StackTrace;
1717 Если (ErrorProgramCounter != nullptr)
1719   Цикл — for (int32 i = 0; i < StackTraceDepth; ++i)
1721     Если (StackTrace[i] != uint64(ErrorProgramCounter))
1723       Переходит к следующей итерации — continue;
1726     Вызывает SetNumMinidumpFramesToIgnore(i)
1727     Записывает в StackTraceCursor значение StackTrace + i
1728     Обновляет StackTraceDepth операцией -= с i
1729     Выходит из ближайшего цикла или switch — break;
1734 Вызывает SetPortableCallStack(StackTraceCursor, StackTraceDepth)
```

<a id="sym-1190953"></a>

## FGenericCrashContext::CaptureThreadPortableCallStack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1737 · function

```
void FGenericCrashContext::CaptureThreadPortableCallStack(const uint64 ThreadId,void * Context)
```

AST · строки 1737–1747

```
1740 Объявляет — static const int StackTraceMaxDepth = 100;
1741 Объявляет — uint64 StackTrace[StackTraceMaxDepth];
1742 Вызывает FMemory::Memzero(StackTrace)
1743 Объявляет — int32 StackTraceDepth = FPlatformStackWalk::CaptureThreadStackBackTrace(ThreadId, StackTrace, StackTraceMaxDepth, Context);
1746 Вызывает SetPortableCallStack(StackTrace, StackTraceDepth)
```

<a id="sym-1190954"></a>

## FGenericCrashContext::SetPortableCallStack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1749 · function

```
void FGenericCrashContext::SetPortableCallStack(const uint64 * StackFrames,int32 NumStackFrames)
```

Передаёт управление GetPortableCallStack с аргументами StackFrames, NumStackFrames, CallStack. Сам вызов записан как отдельная инструкция.

AST · строки 1749–1752

```
1751 Вызывает GetPortableCallStack(StackFrames, NumStackFrames, CallStack)
```

<a id="sym-1190955"></a>

## FGenericCrashContext::GetPortableCallStack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1754 · function

```
void FGenericCrashContext::GetPortableCallStack(const uint64 * StackFrames,int32 NumStackFrames,TArray<FCrashStackFrame> & OutCallStack) const
```

AST · строки 1754–1792

```
1757 Объявляет — uint32 NumModules = (uint32)FPlatformStackWalk::GetProcessModuleCount();
1759 Объявляет — TArray<FStackWalkModuleInfo> Modules;
1760 Вызывает Modules.AddUninitialized(NumModules)
1762 Записывает в NumModules значение FPlatformStackWalk::GetProcessModuleSignatures(Modules.GetData(), NumModules)
1763 Вызывает Modules.SetNum(NumModules)
1766 Вызывает OutCallStack.Reset(NumStackFrames)
1767 Цикл — for(int32 Idx = 0; Idx < NumStackFrames; Idx++)
1769   Объявляет — const uint64 StackFrame = StackFrames[Idx];
1772   Объявляет — const FStackWalkModuleInfo* FoundModule = nullptr;
1773   Перебор — for(const FStackWalkModuleInfo& Module : Modules)
1775     Если (StackFrame >= Module.BaseOfImage && StackFrame < Module.BaseOfImage + Module.ImageSize)
1777       Записывает в FoundModule значение &Module
1778       Выходит из ближайшего цикла или switch — break;
1783   Если (FoundModule == nullptr)
1785     Вызывает OutCallStack.Add(FCrashStackFrame(TEXT("Unknown"), 0, StackFrame))
1787   Иначе
1789     Вызывает OutCallStack.Add(FCrashStackFrame(FPaths::GetBaseFilename(FoundModule->ImageName), FoundModule->BaseOfImage, StackFrame - FoundModule->BaseOfImage))
```

<a id="sym-1190956"></a>

## FGenericCrashContext::AddPortableThreadCallStacks

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1794 · function

```
void FGenericCrashContext::AddPortableThreadCallStacks(TConstArrayView<FThreadCallStack> Threads)
```

AST · строки 1794–1800

```
1796 Перебор — for (const FThreadCallStack& Thread : Threads)
1798   Вызывает AddPortableThreadCallStack(Thread.ThreadId, Thread.ThreadName, Thread.StackFrames.GetData(), Thread.StackFrames.Num())
```

<a id="sym-1190957"></a>

## FGenericCrashContext::AddPortableThreadCallStack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1802 · function

```
void FGenericCrashContext::AddPortableThreadCallStack(uint32 ThreadId,const TCHAR * ThreadName,const uint64 * StackFrames,int32 NumStackFrames)
```

AST · строки 1802–1805

```
1803 Пустое тело функции.
```

<a id="sym-1190958"></a>

## FGenericCrashContext::CaptureModules

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1807 · function

```
void FGenericCrashContext::CaptureModules()
```

AST · строки 1807–1811

```
1809 Вызывает ModulesInfo.Reset()
1810 Вызывает GetModules(ModulesInfo)
```

<a id="sym-1190959"></a>

## FGenericCrashContext::GetModules

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1813 · function

```
void FGenericCrashContext::GetModules(TArray<FStackWalkModuleInfo> & OutModules) const
```

AST · строки 1813–1823

```
1815 Объявляет — int32 Count = FPlatformStackWalk::GetProcessModuleCount();
1816 Если (Count > 0)
1818   Вызывает OutModules.Reset()
1819   Вызывает OutModules.AddZeroed(Count)
1820   Записывает в Count значение FPlatformStackWalk::GetProcessModuleSignatures(OutModules.GetData(), Count)
1821   Вызывает OutModules.SetNum(Count)
```

<a id="sym-1190960"></a>

## FGenericCrashContext::GenerateFiles

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1825 · function

```
void FGenericCrashContext::GenerateFiles(const TCHAR * OutputDirectory)
```

AST · строки 1825–1832

```
1827 Если (CVarTraceSnapshotOnCrash.GetValueOnAnyThread())
1829   Объявляет — FString SnapshotPath = FPaths::Combine(OutputDirectory, TEXT("Snapshot.utrace"));
1830   Вызывает FTraceAuxiliary::WriteSnapshot(*SnapshotPath, CVarTraceSnapshotOnCrashTailSize.GetValueOnAnyThread())
```

<a id="sym-1190961"></a>

## FGenericCrashContext::CopyPlatformSpecificFiles

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1834 · function

```
void FGenericCrashContext::CopyPlatformSpecificFiles(const TCHAR * OutputDirectory,void * Context)
```

AST · строки 1834–1862

```
1837 Объявляет — const TCHAR* CrashConfigSrcPath = GetCrashConfigFilePath();
1841 Объявляет — IPlatformFile* PhysicalFile = FPlatformFileManager::Get().FindPlatformFile(IPlatformFile::GetPhysicalTypeName());
1842 Если (PhysicalFile != nullptr && PhysicalFile->FileExists(CrashConfigSrcPath))
1844   Объявляет — FString CrashConfigFilename = FPaths::GetCleanFilename(CrashConfigSrcPath);
1845   Объявляет — const FString CrashConfigDstAbsolute = FPaths::Combine(OutputDirectory, *CrashConfigFilename);
1846   Вызывает PhysicalFile->CopyFile(*CrashConfigDstAbsolute, CrashConfigSrcPath)
1849 Перебор — for (const FString& AbsoluteSource : NCached::FilePaths)
1851   Если (IFileManager::Get().FileExists(*AbsoluteSource))
1853     Объявляет — const FString AbsoluteDest = FPaths::Combine(OutputDirectory, FPaths::GetCleanFilename(AbsoluteSource));
1856     Если (!IFileManager::Get().Move(*AbsoluteDest, *AbsoluteSource))
1858       Вызывает UE_LOGF(LogCrashContext, Error, "Error moving crash context file '%ls' to '%ls'", *AbsoluteSource, *AbsoluteDest)
```

<a id="sym-1190962"></a>

## FAdditionalCrashContextStack::GetThreadContextProvider

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1868 · function

```
FAdditionalCrashContextStack & FAdditionalCrashContextStack::GetThreadContextProvider()
```

Границы Ctags · строки 1868–1872

```
1870 Объявляет — static thread_local FAdditionalCrashContextStack ThreadContextProvider;
1871 Возвращает ThreadContextProvider
```

<a id="sym-1190963"></a>

## FAdditionalCrashContextStack::PushProvider

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1874 · function

```
void FAdditionalCrashContextStack::PushProvider(struct FScopedAdditionalCrashContextProvider * Provider)
```

AST · строки 1874–1877

```
1876 Вызывает GetThreadContextProvider().PushProviderInternal(Provider)
```

<a id="sym-1190964"></a>

## FAdditionalCrashContextStack::PopProvider

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1879 · function

```
void FAdditionalCrashContextStack::PopProvider()
```

AST · строки 1879–1882

```
1881 Вызывает GetThreadContextProvider().PopProviderInternal()
```

<a id="sym-1190965"></a>

## GetAdditionalProviderLock

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1884 · function

```
FCriticalSection * GetAdditionalProviderLock()
```

AST · строки 1884–1891

```
1887 Объявляет — static TSharedPtr<FCriticalSection, ESPMode::ThreadSafe> GAdditionalProviderLock = MakeShared<FCriticalSection, ESPMode::ThreadSafe>();
1888 Объявляет — thread_local TSharedPtr<FCriticalSection, ESPMode::ThreadSafe> GAdditionalProviderLockLocal = GAdditionalProviderLock;
1890 Возвращает GAdditionalProviderLockLocal.Get()
```

<a id="sym-1190966"></a>

## FAdditionalCrashContextStack::FAdditionalCrashContextStack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1893 · function

```
FAdditionalCrashContextStack::FAdditionalCrashContextStack()
```

AST · строки 1893–1904

```
1894 Инициализирует — : Next(nullptr)
1897 Объявляет — FScopeLock _(GetAdditionalProviderLock());
1898 Объявляет — FAdditionalCrashContextStack** Current = &GProviderHead;
1899 Цикл с условием — while(*Current != nullptr)
1901   Записывает в Current значение &((*Current)->Next)
1903 Записывает в *Current значение this
```

<a id="sym-1190967"></a>

## FAdditionalCrashContextStack::~FAdditionalCrashContextStack

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1906 · function

```
FAdditionalCrashContextStack::~FAdditionalCrashContextStack()
```

AST · строки 1906–1917

```
1910 Объявляет — FScopeLock _(GetAdditionalProviderLock());
1911 Объявляет — FAdditionalCrashContextStack** Current = &GProviderHead;
1912 Цикл с условием — while (*Current != this)
1914   Записывает в Current значение &((*Current)->Next)
1916 Записывает в *Current значение this->Next
```

<a id="sym-1190968"></a>

## FAdditionalCrashContextStack::ExecuteProviders

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1919 · function

```
void FAdditionalCrashContextStack::ExecuteProviders(FCrashContextExtendedWriter & Writer)
```

AST · строки 1919–1938

```
1923 Объявляет — FCriticalSection* AdditionalProviderLock = GetAdditionalProviderLock();
1924 Если (AdditionalProviderLock->TryLock())
1926   Объявляет — FAdditionalCrashContextStack* Provider = GProviderHead;
1927   Цикл с условием — while (Provider)
1929     Цикл — for (uint32 i = 0; i < Provider->StackIndex; i++)
1931       Объявляет — const FScopedAdditionalCrashContextProvider* Callback = Provider->Stack[i];
1932       Вызывает Callback->Execute(Writer)
1934     Записывает в Provider значение Provider->Next
1936   Вызывает AdditionalProviderLock->Unlock()
```

<a id="sym-1190969"></a>

## FCrashContextExtendedWriterImpl::FCrashContextExtendedWriterImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1942 · function

```
FCrashContextExtendedWriterImpl::FCrashContextExtendedWriterImpl(const TCHAR * InOutputDirectory)
```

AST · строки 1942–1945

```
1943 Инициализирует — : OutputDirectory(InOutputDirectory)
1944 Пустое тело функции.
```

<a id="sym-1190970"></a>

## FCrashContextExtendedWriterImpl::OutputBuffer

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1947 · function

```
void FCrashContextExtendedWriterImpl::OutputBuffer(const TCHAR * Identifier,const uint8 * Data,uint32 DataSize,const TCHAR * Extension)
```

AST · строки 1947–1957

```
1949 Объявляет — TCHAR Filename[1024] = { 0 };
1950 Вызывает FCString::Snprintf(Filename, 1024, TEXT("%s/%s.%s"), OutputDirectory, Identifier, Extension)
1951 Объявляет — TUniquePtr<IFileHandle> File(IPlatformFile::GetPlatformPhysical().OpenWrite(Filename));
1952 Если (File)
1954   Вызывает File->Write(Data, DataSize)
1955   Вызывает File->Flush()
```

<a id="sym-1190971"></a>

## FCrashContextExtendedWriterImpl::AddBuffer

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1959 · function

```
void FCrashContextExtendedWriterImpl::AddBuffer(const TCHAR * Identifier,const uint8 * Data,uint32 DataSize)
```

AST · строки 1959–1967

```
1961 Если (Identifier == nullptr || Data == nullptr || DataSize == 0)
1963   Завершает вызов без значения
1966 Вызывает OutputBuffer(Identifier, Data, DataSize, TEXT("bin"))
```

<a id="sym-1190972"></a>

## FCrashContextExtendedWriterImpl::AddString

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1969 · function

```
void FCrashContextExtendedWriterImpl::AddString(const TCHAR * Identifier,const TCHAR * DataStr)
```

AST · строки 1969–1980

```
1971 Если (Identifier == nullptr || DataStr == nullptr)
1973   Завершает вызов без значения
1976 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Additional Crash Context (Key=\"%s\", Value=\"%s\")"), Identifier, DataStr)
1978 Объявляет — FTCHARToUTF8 Converter(DataStr);
1979 Вызывает OutputBuffer(Identifier, (uint8*)Converter.Get(), Converter.Length(), TEXT("txt"))
```

<a id="sym-1190973"></a>

## FCrashContextExtendedWriterImpl::MoveFile

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 1983 · function

```
bool FCrashContextExtendedWriterImpl::MoveFile(const TCHAR * FromFilePath)
```

AST · строки 1983–2007

```
1985 Объявляет — TCHAR DestFilePath[1024] = { 0 };
1986 Объявляет — bool bFileMoved = false;
1987 Объявляет — FString ToFileName = *FPaths::GetCleanFilename(FromFilePath);
1988 Объявляет — int32 DestPathLength = FCString::Snprintf(DestFilePath, UE_ARRAY_COUNT(DestFilePath), TEXT("%s/%s"), OutputDirectory, *ToFileName);
1989 Если (DestPathLength>0 && DestPathLength < UE_ARRAY_COUNT(DestFilePath))
1991   Объявляет — IPlatformFile& PlatformFile = IPlatformFile::GetPlatformPhysical();
1992   Записывает в bFileMoved значение PlatformFile.MoveFile(DestFilePath, FromFilePath)
1993   Если (!bFileMoved)
1995     Записывает в bFileMoved значение PlatformFile.CopyFile(DestFilePath, FromFilePath)
1996     Если (bFileMoved)
1998       Вызывает PlatformFile.DeleteFile(FromFilePath)
2000     Иначе
2002       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Crash Context FileMove failed. (%s , %s)"), FromFilePath, DestFilePath)
2006 Возвращает bFileMoved
```

<a id="sym-1190974"></a>

## FGenericCrashContext::DumpAdditionalContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 2015 · function

```
void FGenericCrashContext::DumpAdditionalContext(const TCHAR * CrashFolderAbsolute)
```

AST · строки 2015–2019

```
2017 Объявляет — FAdditionalCrashContextParams Params;
2018 Вызывает DumpAdditionalContext(CrashFolderAbsolute, Params)
```

<a id="sym-1190975"></a>

## FGenericCrashContext::DumpAdditionalContext

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 2021 · function

```
void FGenericCrashContext::DumpAdditionalContext(const TCHAR * CrashFolderAbsolute,const FAdditionalCrashContextParams & Params)
```

AST · строки 2021–2032

```
2023 Ветка препроцессора — #if WITH_ADDITIONAL_CRASH_CONTEXTS
2024   Объявляет — FCrashContextExtendedWriterImpl Writer(CrashFolderAbsolute);
2025   Если (!UE::IsGCLocked())
2027     Вызывает AdditionalCrashContextDelegate.Broadcast(Writer)
2028     Вызывает AdditionalCrashContextDelegateEx.Broadcast(Writer, Params)
2030   Вызывает FAdditionalCrashContextStack::ExecuteProviders(Writer)
```

<a id="sym-1190976"></a>

## FGenericCrashContext::CreateCrashReportDirectory

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 2037 · function

```
bool FGenericCrashContext::CreateCrashReportDirectory(const TCHAR * CrashGUIDRoot,int32 CrashIndex,FString & OutCrashDirectoryAbsolute)
```

AST · строки 2037–2054

```
2040 Объявляет — TCHAR CrashGUID[FGenericCrashContext::CrashGUIDLength];
2041 Вызывает FCString::Snprintf(CrashGUID, FGenericCrashContext::CrashGUIDLength, TEXT("%s_%04i"), CrashGUIDRoot, CrashIndex)
2046 Если (!FCommandLine::IsInitialized())
2048   Возвращает false
2051 Объявляет — FString CrashFolder = FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Crashes"), CrashGUID);
2052 Записывает в OutCrashDirectoryAbsolute значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*CrashFolder)
2053 Возвращает IFileManager::Get().MakeDirectory(*OutCrashDirectoryAbsolute, true)
```

<a id="sym-1190977"></a>

## RecoveryService::GetRecoveryServerName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 2056 · function

```
FString RecoveryService::GetRecoveryServerName()
```

AST · строки 2056–2061

```
2059 Объявляет — static FGuid RecoverySessionGuid = FGuid::NewGuid();
2060 Возвращает RecoverySessionGuid.ToString()
```

<a id="sym-1190978"></a>

## RecoveryService::MakeSessionName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 2063 · function

```
FString RecoveryService::MakeSessionName()
```

AST · строки 2063–2068

```
2066 Объявляет — static TAtomic<int32> SessionNum(0);
2067 Возвращает FString::Printf(TEXT("%s_%d_%s_%s"), *RecoveryService::GetRecoveryServerName(), SessionNum++, *FDateTime::UtcNow().ToString(), FApp::GetProjectName())
```

<a id="sym-1190979"></a>

## RecoveryService::TokenizeSessionName

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformCrashContext.cpp, строка 2070 · function

```
bool RecoveryService::TokenizeSessionName(const FString & SessionName,FString * OutServerName,int32 * SeqNum,FString * ProjName,FDateTime * DateTime)
```

AST · строки 2070–2102

```
2077 Объявляет — FRegexPattern Pattern(TEXT(R"((^[A-Z0-9]+)_([0-9])+_([0-9\.-]+)_(.+))"));
2078 Объявляет — FRegexMatcher Matcher(Pattern, SessionName);
2080 Если (!Matcher.FindNext())
2082   Возвращает false
2084 Если (OutServerName)
2086   Записывает в *OutServerName значение Matcher.GetCaptureGroup(1)
2088 Если (SeqNum)
2090   Вызывает LexFromString(*SeqNum, *Matcher.GetCaptureGroup(2))
2092 Если (ProjName)
2094   Записывает в *ProjName значение Matcher.GetCaptureGroup(4)
2096 Если (DateTime)
2098   Возвращает FDateTime::Parse(Matcher.GetCaptureGroup(3), *DateTime)
2101 Возвращает true
```

<a id="sym-1190980"></a>

## FGenericReadRequestWorker::FGenericReadRequestWorker

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 29 · function

```
FGenericReadRequestWorker::FGenericReadRequestWorker(FGenericBaseRequest * InReadRequest)
```

AST · строки 29–32

```
30 Инициализирует — : ReadRequest(*InReadRequest)
31 Пустое тело функции.
```

<a id="sym-1190981"></a>

## FGenericReadRequestWorker::DoWork

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 33 · prototype

```
void FGenericReadRequestWorker::DoWork()
```

[Разбор связанной реализации](symbols-1191.md#sym-1190999)

<a id="sym-1190982"></a>

## FGenericReadRequestWorker::GetStatId

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 34 · function

```
TStatId FGenericReadRequestWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FGenericReadRequestWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FGenericReadRequestWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1190983"></a>

## FGenericBaseRequest::FGenericBaseRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 47 · function

```
FGenericBaseRequest::FGenericBaseRequest(IPlatformFile * InLowerLevel,const TCHAR * InFilename,FAsyncFileCallBack * CompleteCallback,bool bInSizeRequest,uint8 * UserSuppliedMemory=nullptr)
```

AST · строки 47–53

```
48 Инициализирует — : IAsyncReadRequest(CompleteCallback, bInSizeRequest, UserSuppliedMemory) , Task(nullptr) , LowerLevel(InLowerLevel) , Filename(InFilename)
52 Пустое тело функции.
```

<a id="sym-1190984"></a>

## FGenericBaseRequest::Start

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 55 · function

```
void FGenericBaseRequest::Start()
```

AST · строки 55–66

```
57 Если (FPlatformProcess::SupportsMultithreading())
59   Вызывает Task->StartBackgroundTask(GIOThreadPool)
61 Иначе
63   Вызывает Task->StartSynchronousTask()
64   Вызывает WaitCompletionImpl(0.0f)
```

<a id="sym-1190985"></a>

## FGenericBaseRequest::~FGenericBaseRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 68 · function

```
FGenericBaseRequest::~FGenericBaseRequest()
```

AST · строки 68–75

```
70 Если (Task)
72   Вызывает Task->EnsureCompletion()
73   Операция — delete Task
```

<a id="sym-1190986"></a>

## FGenericBaseRequest::PerformRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 77 · prototype

```
void FGenericBaseRequest::PerformRequest()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1190987"></a>

## FGenericBaseRequest::WaitCompletionImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 79 · function

```
void FGenericBaseRequest::WaitCompletionImpl(float TimeLimitSeconds)
```

AST · строки 79–100

```
81 Если (Task)
83   Объявляет — bool bResult;
84   Если (TimeLimitSeconds <= 0.0f)
86     Вызывает Task->EnsureCompletion()
87     Записывает в bResult значение true
89   Иначе
91     Записывает в bResult значение Task->WaitCompletionWithTimeout(TimeLimitSeconds)
93   Если (bResult)
95     Вызывает check(bCompleteAndCallbackCalled)
96     Операция — delete Task
97     Записывает в Task значение nullptr
```

<a id="sym-1190988"></a>

## FGenericBaseRequest::EnsureCompletion

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 102 · function

```
void FGenericBaseRequest::EnsureCompletion()
```

AST · строки 102–110

```
104 Если (Task)
106   Вызывает Task->EnsureCompletion()
107   Операция — delete Task
108   Записывает в Task значение nullptr
```

<a id="sym-1190989"></a>

## FGenericBaseRequest::CancelImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 112 · function

```
void FGenericBaseRequest::CancelImpl()
```

AST · строки 112–123

```
114 Если (Task)
116   Если (Task->Cancel())
118     Операция — delete Task
119     Записывает в Task значение nullptr
120     Вызывает SetComplete()
```

<a id="sym-1190990"></a>

## FGenericSizeRequest::FGenericSizeRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 129 · function

```
FGenericSizeRequest::FGenericSizeRequest(IPlatformFile * InLowerLevel,const TCHAR * InFilename,FAsyncFileCallBack * CompleteCallback)
```

AST · строки 129–134

```
130 Инициализирует — : FGenericBaseRequest(InLowerLevel, InFilename, CompleteCallback, true)
132 Записывает в Task значение new FAsyncTask<FGenericReadRequestWorker>(this)
133 Вызывает Start()
```

<a id="sym-1190991"></a>

## FGenericSizeRequest::PerformRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 135 · function

```
void FGenericSizeRequest::PerformRequest()
```

AST · строки 135–143

```
137 Если (!bCanceled)
139   Вызывает check(LowerLevel && Filename)
140   Записывает в Size значение LowerLevel->FileSize(Filename)
142 Вызывает SetComplete()
```

<a id="sym-1190992"></a>

## FGenericSizeRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 146 · function

```
void FGenericSizeRequest::ReleaseMemoryOwnershipImpl()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-1190993"></a>

## FGenericReadRequest::FGenericReadRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 158 · function

```
FGenericReadRequest::FGenericReadRequest(FGenericAsyncReadFileHandle * InOwner,IPlatformFile * InLowerLevel,const TCHAR * InFilename,FAsyncFileCallBack * CompleteCallback,uint8 * UserSuppliedMemory,int64 InOffset,int64 InBytesToRead,EAsyncIOPriorityAndFlags InPriorityAndFlags)
```

AST · строки 158–175

```
159 Инициализирует — : FGenericBaseRequest(InLowerLevel, InFilename, CompleteCallback, false, UserSuppliedMemory) , Owner(InOwner) , Offset(InOffset) , BytesToRead(InBytesToRead) , PriorityAndFlags(InPriorityAndFlags)
165 Вызывает check(Offset >= 0 && BytesToRead > 0)
166 Если (CheckForPrecache())
168   Вызывает SetComplete()
170 Иначе
172   Записывает в Task значение new FAsyncTask<FGenericReadRequestWorker>(this)
173   Вызывает Start()
```

<a id="sym-1190994"></a>

## FGenericReadRequest::~FGenericReadRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 176 · prototype

```
FGenericReadRequest::~FGenericReadRequest()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191009)

<a id="sym-1190995"></a>

## FGenericReadRequest::CheckForPrecache

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 177 · prototype

```
bool FGenericReadRequest::CheckForPrecache()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191011)

<a id="sym-1190996"></a>

## FGenericReadRequest::PerformRequest

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 178 · prototype

```
void FGenericReadRequest::PerformRequest()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191010)

<a id="sym-1190997"></a>

## FGenericReadRequest::GetContainedSubblock

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 179 · function

```
uint8 * FGenericReadRequest::GetContainedSubblock(uint8 * UserSuppliedMemory,int64 InOffset,int64 InBytesToRead)
```

AST · строки 179–194

```
181 Если (InOffset >= Offset && InOffset + InBytesToRead <= Offset + BytesToRead && this->PollCompletion() && Memory)
184   Вызывает check(Memory)
185   Если (!UserSuppliedMemory)
187     Записывает в UserSuppliedMemory значение (uint8*)FMemory::Malloc(InBytesToRead)
188     Вызывает INC_MEMORY_STAT_BY(STAT_AsyncFileMemory, InBytesToRead)
190   Вызывает FMemory::Memcpy(UserSuppliedMemory, Memory + InOffset - Offset, InBytesToRead)
191   Возвращает UserSuppliedMemory
193 Возвращает nullptr
```

<a id="sym-1190998"></a>

## FGenericReadRequest::ReleaseMemoryOwnershipImpl

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 197 · function

```
void FGenericReadRequest::ReleaseMemoryOwnershipImpl()
```

Передаёт управление DEC_MEMORY_STAT_BY с аргументами STAT_AsyncFileMemory, BytesToRead. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает DEC_MEMORY_STAT_BY(STAT_AsyncFileMemory, BytesToRead)
```

<a id="sym-1190999"></a>

## FGenericReadRequestWorker::DoWork

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 203 · function

```
void FGenericReadRequestWorker::DoWork()
```

Передаёт управление ReadRequest.PerformRequest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает ReadRequest.PerformRequest()
```

<a id="sym-1191000"></a>

## FGenericAsyncReadFileHandle::FGenericAsyncReadFileHandle

Source/Runtime/Core/Private/GenericPlatform/GenericPlatformFile.cpp, строка 248 · function

```
FGenericAsyncReadFileHandle::FGenericAsyncReadFileHandle(IPlatformFile * InLowerLevel,const TCHAR * InFilename,bool bInAllowWrite)
```

AST · строки 248–265

```
249 Инициализирует — : LowerLevel(InLowerLevel) , Filename(InFilename) , bOpenFailed(false) , bDisableHandleCaching(!!DISABLE_HANDLE_CACHING) , bAllowWrite(bInAllowWrite)
255 Ветка препроцессора — #if !WITH_EDITOR
256   Если (GCacheHandleForPakFilesOnly && !Filename.EndsWith(TEXT(".pak")))
258     Записывает в bDisableHandleCaching значение true
261 Цикл — for (int32 Index = 0; Index < MAX_CACHED_SYNC_FILE_HANDLES_PER_GENERIC_ASYNC_FILE_HANDLE; Index++)
263   Записывает в HandleCache[Index] значение nullptr
```

