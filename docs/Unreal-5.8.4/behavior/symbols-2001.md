# Записи 2000001–2001000

[По модулям](README.md) · [Предыдущий том](symbols-2000.md) · [Следующий том](symbols-2002.md)

<a id="sym-2000001"></a>

## base::trace_event::ProcessMemoryDump::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 94 · prototype

```
ProcessMemoryDump & base::trace_event::ProcessMemoryDump::operator =(const ProcessMemoryDump &)
```

Явное объявление · строки 94–94

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000002"></a>

## base::trace_event::ProcessMemoryDump::~ProcessMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 96 · prototype

```
base::trace_event::ProcessMemoryDump::~ProcessMemoryDump()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000003"></a>

## base::trace_event::ProcessMemoryDump::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 98 · prototype

```
ProcessMemoryDump & base::trace_event::ProcessMemoryDump::operator =(ProcessMemoryDump &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000004"></a>

## base::trace_event::ProcessMemoryDump::CreateAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 112 · prototype

```
MemoryAllocatorDump * base::trace_event::ProcessMemoryDump::CreateAllocatorDump(const std::string & absolute_name)
```

Комментарий исходника

```
Creates a new MemoryAllocatorDump with the given name and returns the
empty object back to the caller.
Arguments:
absolute_name: a name that uniquely identifies allocator dumps produced
by this provider. It is possible to specify nesting by using a
path-like string (e.g., v8/isolate1/heap1, v8/isolate1/heap2).
Leading or trailing slashes are not allowed.
guid: an optional identifier, unique among all processes within the
scope of a global dump. This is only relevant when using
AddOwnershipEdge() to express memory sharing. If omitted,
it will be automatically generated.
ProcessMemoryDump handles the memory ownership of its MemoryAllocatorDumps.
```

<a id="sym-2000005"></a>

## base::trace_event::ProcessMemoryDump::CreateAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 113 · prototype

```
MemoryAllocatorDump * base::trace_event::ProcessMemoryDump::CreateAllocatorDump(const std::string & absolute_name,const MemoryAllocatorDumpGuid & guid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000006"></a>

## base::trace_event::ProcessMemoryDump::GetAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 118 · prototype

```
MemoryAllocatorDump * base::trace_event::ProcessMemoryDump::GetAllocatorDump(const std::string & absolute_name) const
```

Комментарий исходника

```
Looks up a MemoryAllocatorDump given its allocator and heap names, or
nullptr if not found.
```

<a id="sym-2000007"></a>

## base::trace_event::ProcessMemoryDump::GetOrCreateAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 127 · prototype

```
MemoryAllocatorDump * base::trace_event::ProcessMemoryDump::GetOrCreateAllocatorDump(const std::string & absolute_name)
```

Комментарий исходника

```
Do NOT use this method. All dump providers should use
CreateAllocatorDump(). Tries to create a new MemoryAllocatorDump only if it
doesn't already exist. Creating multiple dumps with same name using
GetOrCreateAllocatorDump() would override the existing scalars in MAD and
cause misreporting. This method is used only in rare cases multiple
components create allocator dumps with same name and only one of them adds
size.
```

<a id="sym-2000008"></a>

## base::trace_event::ProcessMemoryDump::CreateSharedGlobalAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 134 · prototype

```
MemoryAllocatorDump * base::trace_event::ProcessMemoryDump::CreateSharedGlobalAllocatorDump(const MemoryAllocatorDumpGuid & guid)
```

Комментарий исходника

```
Creates a shared MemoryAllocatorDump, to express cross-process sharing.
Shared allocator dumps are allowed to have duplicate guids within the
global scope, in order to reference the same dump from multiple processes.
See the design doc goo.gl/keU6Bf for reference usage patterns.
```

<a id="sym-2000009"></a>

## base::trace_event::ProcessMemoryDump::CreateWeakSharedGlobalAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 143 · prototype

```
MemoryAllocatorDump * base::trace_event::ProcessMemoryDump::CreateWeakSharedGlobalAllocatorDump(const MemoryAllocatorDumpGuid & guid)
```

Комментарий исходника

```
Creates a shared MemoryAllocatorDump as CreateSharedGlobalAllocatorDump,
but with a WEAK flag. A weak dump will be discarded unless a non-weak dump
is created using CreateSharedGlobalAllocatorDump by at least one process.
The WEAK flag does not apply if a non-weak dump with the same GUID already
exists or is created later. All owners and children of the discarded dump
will also be discarded transitively.
```

<a id="sym-2000010"></a>

## base::trace_event::ProcessMemoryDump::GetSharedGlobalAllocatorDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 147 · prototype

```
MemoryAllocatorDump * base::trace_event::ProcessMemoryDump::GetSharedGlobalAllocatorDump(const MemoryAllocatorDumpGuid & guid) const
```

Комментарий исходника

```
Looks up a shared MemoryAllocatorDump given its guid.
```

<a id="sym-2000011"></a>

## base::trace_event::ProcessMemoryDump::allocator_dumps

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 151 · function

```
const AllocatorDumpsMap & base::trace_event::ProcessMemoryDump::allocator_dumps() const
```

Границы Ctags · строки 151–151

```
151 Возвращает allocator_dumps_
```

<a id="sym-2000012"></a>

## base::trace_event::ProcessMemoryDump::mutable_allocator_dumps_for_serialization

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 153 · function

```
AllocatorDumpsMap * base::trace_event::ProcessMemoryDump::mutable_allocator_dumps_for_serialization() const
```

AST · строки 153–157

```
156 Возвращает const_cast<AllocatorDumpsMap*>(&allocator_dumps_)
```

<a id="sym-2000013"></a>

## base::trace_event::ProcessMemoryDump::SetAllocatorDumpsForSerialization

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 158 · prototype

```
void base::trace_event::ProcessMemoryDump::SetAllocatorDumpsForSerialization(std::vector<std::unique_ptr<MemoryAllocatorDump>>)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000014"></a>

## base::trace_event::ProcessMemoryDump::GetAllEdgesForSerialization

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 162 · prototype

```
std::vector<MemoryAllocatorDumpEdge> base::trace_event::ProcessMemoryDump::GetAllEdgesForSerialization() const
```

Комментарий исходника

```
Only for mojo serialization.
```

<a id="sym-2000015"></a>

## base::trace_event::ProcessMemoryDump::SetAllEdgesForSerialization

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 163 · prototype

```
void base::trace_event::ProcessMemoryDump::SetAllEdgesForSerialization(const std::vector<MemoryAllocatorDumpEdge> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000016"></a>

## base::trace_event::ProcessMemoryDump::DumpHeapUsage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 166 · prototype

```
void base::trace_event::ProcessMemoryDump::DumpHeapUsage(const std::unordered_map<base::trace_event::AllocationContext,base::trace_event::AllocationMetrics> & metrics_by_context,base::trace_event::TraceEventMemoryOverhead & overhead,const char * allocator_name)
```

Комментарий исходника

```
Dumps heap usage with |allocator_name|.
```

<a id="sym-2000017"></a>

## base::trace_event::ProcessMemoryDump::AddOwnershipEdge

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 180 · prototype

```
void base::trace_event::ProcessMemoryDump::AddOwnershipEdge(const MemoryAllocatorDumpGuid & source,const MemoryAllocatorDumpGuid & target,int importance)
```

Комментарий исходника

```
Adds an ownership relationship between two MemoryAllocatorDump(s) with the
semantics: |source| owns |target|, and has the effect of attributing
the memory usage of |target| to |source|. |importance| is optional and
relevant only for the cases of co-ownership, where it acts as a z-index:
the owner with the highest importance will be attributed |target|'s memory.
If an edge is present, its importance will not be updated unless
|importance| is larger.
```

<a id="sym-2000018"></a>

## base::trace_event::ProcessMemoryDump::AddOwnershipEdge

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 183 · prototype

```
void base::trace_event::ProcessMemoryDump::AddOwnershipEdge(const MemoryAllocatorDumpGuid & source,const MemoryAllocatorDumpGuid & target)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000019"></a>

## base::trace_event::ProcessMemoryDump::AddOverridableOwnershipEdge

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 189 · prototype

```
void base::trace_event::ProcessMemoryDump::AddOverridableOwnershipEdge(const MemoryAllocatorDumpGuid & source,const MemoryAllocatorDumpGuid & target,int importance)
```

Комментарий исходника

```
Adds edges that can be overriden by a later or earlier call to
AddOwnershipEdge() with the same source and target with a different
|importance| value.
```

<a id="sym-2000020"></a>

## base::trace_event::ProcessMemoryDump::CreateSharedMemoryOwnershipEdge

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 204 · prototype

```
void base::trace_event::ProcessMemoryDump::CreateSharedMemoryOwnershipEdge(const MemoryAllocatorDumpGuid & client_local_dump_guid,const UnguessableToken & shared_memory_guid,int importance)
```

Комментарий исходника

```
Creates ownership edges for shared memory. Handles the case of cross
process sharing and importance of ownership for the case with and without
the shared memory dump provider. This handles both shared memory from both
legacy base::SharedMemory as well as current base::SharedMemoryMapping. The
weak version creates a weak global dump.
|client_local_dump_guid| The guid of the local dump created by the client
of base::SharedMemory.
|shared_memory_guid| The ID of the shared memory that is assigned globally,
used to create global dump edges in the new model.
|importance| Importance of the global dump edges to say if the current
process owns the memory segment.
```

<a id="sym-2000021"></a>

## base::trace_event::ProcessMemoryDump::CreateWeakSharedMemoryOwnershipEdge

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 208 · prototype

```
void base::trace_event::ProcessMemoryDump::CreateWeakSharedMemoryOwnershipEdge(const MemoryAllocatorDumpGuid & client_local_dump_guid,const UnguessableToken & shared_memory_guid,int importance)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000022"></a>

## base::trace_event::ProcessMemoryDump::allocator_dumps_edges

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 213 · function

```
const AllocatorDumpEdgesMap & base::trace_event::ProcessMemoryDump::allocator_dumps_edges() const
```

Границы Ctags · строки 213–215

```
214 Возвращает allocator_dumps_edges_
```

<a id="sym-2000023"></a>

## base::trace_event::ProcessMemoryDump::AddSuballocation

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 222 · prototype

```
void base::trace_event::ProcessMemoryDump::AddSuballocation(const MemoryAllocatorDumpGuid & source,const std::string & target_node_name)
```

Комментарий исходника

```
Utility method to add a suballocation relationship with the following
semantics: |source| is suballocated from |target_node_name|.
This creates a child node of |target_node_name| and adds an ownership edge
between |source| and the new child node. As a result, the UI will not
account the memory of |source| in the target node.
```

<a id="sym-2000024"></a>

## base::trace_event::ProcessMemoryDump::Clear

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 227 · prototype

```
void base::trace_event::ProcessMemoryDump::Clear()
```

Комментарий исходника

```
Removes all the MemoryAllocatorDump(s) contained in this instance. This
ProcessMemoryDump can be safely reused as if it was new once this returns.
```

<a id="sym-2000025"></a>

## base::trace_event::ProcessMemoryDump::TakeAllDumpsFrom

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 235 · prototype

```
void base::trace_event::ProcessMemoryDump::TakeAllDumpsFrom(ProcessMemoryDump * other)
```

Комментарий исходника

```
Merges all MemoryAllocatorDump(s) contained in |other| inside this
ProcessMemoryDump, transferring their ownership to this instance.
|other| will be an empty ProcessMemoryDump after this method returns.
This is to allow dump providers to pre-populate ProcessMemoryDump instances
and later move their contents into the ProcessMemoryDump passed as argument
of the MemoryDumpProvider::OnMemoryDump(ProcessMemoryDump*) callback.
```

<a id="sym-2000026"></a>

## base::trace_event::ProcessMemoryDump::SerializeAllocatorDumpsInto

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 239 · prototype

```
void base::trace_event::ProcessMemoryDump::SerializeAllocatorDumpsInto(TracedValue * value) const
```

Комментарий исходника

```
Populate the traced value with information about the memory allocator
dumps.
```

<a id="sym-2000027"></a>

## base::trace_event::ProcessMemoryDump::SerializeAllocatorDumpsInto

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 241 · prototype

```
void base::trace_event::ProcessMemoryDump::SerializeAllocatorDumpsInto(perfetto::protos::pbzero::MemoryTrackerSnapshot * memory_snapshot,const base::ProcessId pid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000028"></a>

## base::trace_event::ProcessMemoryDump::dump_args

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 245 · function

```
const MemoryDumpArgs & base::trace_event::ProcessMemoryDump::dump_args() const
```

Границы Ctags · строки 245–245

```
245 Возвращает dump_args_
```

<a id="sym-2000029"></a>

## base::trace_event::ProcessMemoryDump::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 248 · prototype

```
base::trace_event::ProcessMemoryDump::FRIEND_TEST_ALL_PREFIXES(ProcessMemoryDumpTest,BackgroundModeTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000030"></a>

## base::trace_event::ProcessMemoryDump::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 249 · prototype

```
base::trace_event::ProcessMemoryDump::FRIEND_TEST_ALL_PREFIXES(ProcessMemoryDumpTest,SharedMemoryOwnershipTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000031"></a>

## base::trace_event::ProcessMemoryDump::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 250 · prototype

```
base::trace_event::ProcessMemoryDump::FRIEND_TEST_ALL_PREFIXES(ProcessMemoryDumpTest,GuidsTest)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000032"></a>

## base::trace_event::ProcessMemoryDump::AddAllocatorDumpInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 252 · prototype

```
MemoryAllocatorDump * base::trace_event::ProcessMemoryDump::AddAllocatorDumpInternal(std::unique_ptr<MemoryAllocatorDump> mad)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000033"></a>

## base::trace_event::ProcessMemoryDump::process_token

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 258 · function

```
const UnguessableToken & base::trace_event::ProcessMemoryDump::process_token() const
```

Границы Ctags · строки 258–258

```
258 Возвращает process_token_
```

<a id="sym-2000034"></a>

## base::trace_event::ProcessMemoryDump::set_process_token_for_testing

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 259 · function

```
void base::trace_event::ProcessMemoryDump::set_process_token_for_testing(UnguessableToken token)
```

Выполняет присваивание process_token_ из token. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–261

```
260 Записывает в process_token_ значение token
```

<a id="sym-2000035"></a>

## base::trace_event::ProcessMemoryDump::GetDumpId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 266 · prototype

```
MemoryAllocatorDumpGuid base::trace_event::ProcessMemoryDump::GetDumpId(const std::string & absolute_name)
```

Комментарий исходника

```
Returns the Guid of the dump for the given |absolute_name| for
for the given process' token. |process_token| is used to disambiguate GUIDs
derived from the same name under different processes.
```

<a id="sym-2000036"></a>

## base::trace_event::ProcessMemoryDump::CreateSharedMemoryOwnershipEdgeInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 268 · prototype

```
void base::trace_event::ProcessMemoryDump::CreateSharedMemoryOwnershipEdgeInternal(const MemoryAllocatorDumpGuid & client_local_dump_guid,const UnguessableToken & shared_memory_guid,int importance,bool is_weak)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000037"></a>

## base::trace_event::ProcessMemoryDump::GetBlackHoleMad

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/process_memory_dump.h, строка 274 · prototype

```
MemoryAllocatorDump * base::trace_event::ProcessMemoryDump::GetBlackHoleMad(const std::string & absolute_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000038"></a>

## base::trace_event::ConvertableToTraceFormat::ConvertableToTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 149 · prototype

```
base::trace_event::ConvertableToTraceFormat::ConvertableToTraceFormat()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000039"></a>

## base::trace_event::ConvertableToTraceFormat::ConvertableToTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 150 · prototype

```
base::trace_event::ConvertableToTraceFormat::ConvertableToTraceFormat(const ConvertableToTraceFormat &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000040"></a>

## base::trace_event::ConvertableToTraceFormat::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 151 · prototype

```
ConvertableToTraceFormat & base::trace_event::ConvertableToTraceFormat::operator =(const ConvertableToTraceFormat &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000041"></a>

## base::trace_event::ConvertableToTraceFormat::~ConvertableToTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 153 · prototype

```
base::trace_event::ConvertableToTraceFormat::~ConvertableToTraceFormat()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000042"></a>

## base::trace_event::ConvertableToTraceFormat::~ConvertableToTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 155 · prototype

```
base::trace_event::ConvertableToTraceFormat::~ConvertableToTraceFormat()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000043"></a>

## base::trace_event::ConvertableToTraceFormat::AppendAsTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 162 · prototype

```
void base::trace_event::ConvertableToTraceFormat::AppendAsTraceFormat(std::string * out) const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000044"></a>

## base::trace_event::ConvertableToTraceFormat::ProtoAppender::~ProtoAppender

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 170 · prototype

```
base::trace_event::ConvertableToTraceFormat::ProtoAppender::~ProtoAppender()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000045"></a>

## base::trace_event::ConvertableToTraceFormat::ProtoAppender::AddBuffer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 172 · prototype

```
void base::trace_event::ConvertableToTraceFormat::ProtoAppender::AddBuffer(uint8_t * begin,uint8_t * end)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000046"></a>

## base::trace_event::ConvertableToTraceFormat::ProtoAppender::Finalize

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 175 · prototype

```
size_t base::trace_event::ConvertableToTraceFormat::ProtoAppender::Finalize(uint32_t field_id)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000047"></a>

## base::trace_event::ConvertableToTraceFormat::AppendToProto

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 177 · prototype

```
bool base::trace_event::ConvertableToTraceFormat::AppendToProto(ProtoAppender * appender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000048"></a>

## base::trace_event::ConvertableToTraceFormat::EstimateTraceMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 179 · prototype

```
void base::trace_event::ConvertableToTraceFormat::EstimateTraceMemoryOverhead(TraceEventMemoryOverhead * overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000049"></a>

## base::trace_event::ConvertableToTraceFormat::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 183 · prototype

```
void base::trace_event::ConvertableToTraceFormat::Add(perfetto::protos::pbzero::DebugAnnotation *) const
```

Комментарий исходника

```
DebugAnnotation implementation.
```

<a id="sym-2000050"></a>

## base::trace_event::TraceValue::Make

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 244 · function

```
TraceValue base::trace_event::TraceValue::Make(T && value)
```

AST · строки 244–248

```
245 Объявляет — TraceValue ret;
246 Вызывает ret.Init(std::forward<T>(value))
247 Возвращает ret
```

<a id="sym-2000051"></a>

## base::trace_event::TraceValue::AppendAsJSON

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 252 · prototype

```
void base::trace_event::TraceValue::AppendAsJSON(unsigned char type,std::string * out) const
```

Комментарий исходника

```
Output current value as a JSON string. |type| must be a valid
TRACE_VALUE_TYPE_XXX value.
```

<a id="sym-2000052"></a>

## base::trace_event::TraceValue::AppendAsString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 257 · prototype

```
void base::trace_event::TraceValue::AppendAsString(unsigned char type,std::string * out) const
```

Комментарий исходника

```
Output current value as a string. If the output string is to be used
in a JSON format use AppendAsJSON instead. |type| must be valid
TRACE_VALUE_TYPE_XXX value.
```

<a id="sym-2000053"></a>

## base::trace_event::TraceValue::Append

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 260 · prototype

```
void base::trace_event::TraceValue::Append(unsigned char type,bool as_json,std::string * out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000054"></a>

## base::trace_event::TraceValue::HasHelperSupport::check_support

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 317 · prototype

```
Yes & base::trace_event::TraceValue::HasHelperSupport::check_support(decltype(TraceValue::Helper<typename InnerType<V>::type>::kType,int ()) )
```

Реализация для этой записи пока не установлена.

<a id="sym-2000055"></a>

## base::trace_event::TraceValue::HasHelperSupport::check_support

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 321 · prototype

```
No & base::trace_event::TraceValue::HasHelperSupport::check_support(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000056"></a>

## base::trace_event::TraceValue::Init

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 377 · function

```
std::enable_if<HasHelperSupport<typename InnerType<T>::type>::value>::type base::trace_event::TraceValue::Init(T && value)
```

AST · строки 377–380

```
378 Операция — using ValueType = typename InnerType<T>::type;
379 Вызывает Helper<ValueType>::SetValue(this, std::forward<T>(value))
```

<a id="sym-2000057"></a>

## base::trace_event::TraceValue::Init

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 387 · function

```
base::trace_event::TraceValue::Init(T && value)
```

AST · строки 387–393

```
388 Записывает в as_proto значение new protozero::HeapBuffered< perfetto::protos::pbzero::DebugAnnotation>()
390 Вызывает perfetto::WriteIntoTracedValue( perfetto::internal::CreateTracedValueFromProto(as_proto->get()), std::forward<T>(value))
```

<a id="sym-2000058"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 404 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,T value)
```

AST · строки 404–406

```
405 Записывает в v->as_uint значение static_cast<unsigned long long>(value)
```

<a id="sym-2000059"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 414 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,T value)
```

Выполняет присваивание v->as_double из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 414–414

```
414 Записывает в v->as_double значение value
```

<a id="sym-2000060"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 421 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,bool value)
```

Выполняет присваивание v->as_bool из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 421–421

```
421 Записывает в v->as_bool значение value
```

<a id="sym-2000061"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 428 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,const void * value)
```

Выполняет присваивание v->as_pointer из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 428–430

```
429 Записывает в v->as_pointer значение value
```

<a id="sym-2000062"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 436 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,void * value)
```

Выполняет присваивание v->as_pointer из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 436–438

```
437 Записывает в v->as_pointer значение value
```

<a id="sym-2000063"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 445 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,const char * value)
```

Выполняет присваивание v->as_string из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 445–447

```
446 Записывает в v->as_string значение value
```

<a id="sym-2000064"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 454 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,const std::string & value)
```

AST · строки 454–456

```
455 Записывает в v->as_string значение value.c_str()
```

<a id="sym-2000065"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 470 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,std::unique_ptr<CONVERTABLE_TYPE> value)
```

AST · строки 470–473

```
472 Записывает в v->as_convertable значение value.release()
```

<a id="sym-2000066"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 485 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,const T & value)
```

AST · строки 485–487

```
486 Записывает в v->as_int значение value.ToInternalValue()
```

<a id="sym-2000067"></a>

## base::trace_event::TraceStringWithCopy::TraceStringWithCopy

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 502 · function

```
base::trace_event::TraceStringWithCopy::TraceStringWithCopy(const char * str)
```

AST · строки 502–502

```
502 Инициализирует — : str_(str)
502 Пустое тело функции.
```

<a id="sym-2000068"></a>

## base::trace_event::TraceStringWithCopy::str

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 503 · function

```
const char * base::trace_event::TraceStringWithCopy::str() const
```

AST · строки 503–503

```
503 Возвращает str_
```

<a id="sym-2000069"></a>

## base::trace_event::TraceValue::Helper::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 512 · function

```
void base::trace_event::TraceValue::Helper::SetValue(TraceValue * v,const TraceStringWithCopy & value)
```

AST · строки 512–514

```
513 Записывает в v->as_string значение value.str()
```

<a id="sym-2000070"></a>

## base::trace_event::StringStorage::StringStorage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 527 · prototype

```
base::trace_event::StringStorage::StringStorage()
```

Явное объявление · строки 527–527

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000071"></a>

## base::trace_event::StringStorage::StringStorage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 529 · function

```
base::trace_event::StringStorage::StringStorage(size_t alloc_size)
```

Передаёт управление Reset с аргументами alloc_size. Сам вызов записан как отдельная инструкция.

AST · строки 529–529

```
529 Вызывает Reset(alloc_size)
```

<a id="sym-2000072"></a>

## base::trace_event::StringStorage::~StringStorage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 531 · function

```
base::trace_event::StringStorage::~StringStorage()
```

AST · строки 531–534

```
532 Если (data_)
533   Вызывает ::free(data_)
```

<a id="sym-2000073"></a>

## base::trace_event::StringStorage::StringStorage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 536 · function

```
base::trace_event::StringStorage::StringStorage(StringStorage && other)
```

AST · строки 536–538

```
536 Инициализирует — : data_(other.data_)
537 Записывает в other.data_ значение nullptr
```

<a id="sym-2000074"></a>

## base::trace_event::StringStorage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 540 · function

```
StringStorage & base::trace_event::StringStorage::operator =(StringStorage && other)
```

Границы Ctags · строки 540–548

```
541 Если (this != &other)
542   Если (data_)
543     Вызывает ::free(data_)
544   Записывает в data_ значение other.data_
545   Записывает в other.data_ значение nullptr
547 Возвращает *this
```

<a id="sym-2000075"></a>

## base::trace_event::StringStorage::Reset

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 553 · prototype

```
void base::trace_event::StringStorage::Reset(size_t alloc_size=0)
```

Комментарий исходника

```
Reset storage area to new allocation size. Existing content might not
be preserved. If |alloc_size| is 0, this will free the storage area
as well.
```

<a id="sym-2000076"></a>

## base::trace_event::StringStorage::size

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 556 · function

```
size_t base::trace_event::StringStorage::size() const
```

Выбирает возвращаемое выражение по условию data_. При истинном условии вычисляется data_->size, при ложном — 0u.

AST · строки 556–556

```
556 Возвращает data_ ? data_->size : 0u
```

<a id="sym-2000077"></a>

## base::trace_event::StringStorage::data

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 557 · function

```
const char * base::trace_event::StringStorage::data() const
```

Выбирает возвращаемое выражение по условию data_. При истинном условии вычисляется data_->chars, при ложном — nullptr.

AST · строки 557–557

```
557 Возвращает data_ ? data_->chars : nullptr
```

<a id="sym-2000078"></a>

## base::trace_event::StringStorage::data

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 558 · function

```
char * base::trace_event::StringStorage::data()
```

Выбирает возвращаемое выражение по условию data_. При истинном условии вычисляется data_->chars, при ложном — nullptr.

AST · строки 558–558

```
558 Возвращает data_ ? data_->chars : nullptr
```

<a id="sym-2000079"></a>

## base::trace_event::StringStorage::begin

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 560 · function

```
const char * base::trace_event::StringStorage::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–560

```
560 Возвращает data()
```

<a id="sym-2000080"></a>

## base::trace_event::StringStorage::end

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 561 · function

```
const char * base::trace_event::StringStorage::end() const
```

AST · строки 561–561

```
561 Возвращает data() + size()
```

<a id="sym-2000081"></a>

## base::trace_event::StringStorage::begin

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 562 · function

```
char * base::trace_event::StringStorage::begin()
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–562

```
562 Возвращает data()
```

<a id="sym-2000082"></a>

## base::trace_event::StringStorage::end

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 563 · function

```
char * base::trace_event::StringStorage::end()
```

AST · строки 563–563

```
563 Возвращает data() + size()
```

<a id="sym-2000083"></a>

## base::trace_event::StringStorage::empty

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 566 · function

```
bool base::trace_event::StringStorage::empty() const
```

AST · строки 566–566

```
566 Возвращает size() == 0
```

<a id="sym-2000084"></a>

## base::trace_event::StringStorage::Contains

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 570 · function

```
bool base::trace_event::StringStorage::Contains(const void * ptr) const
```

AST · строки 570–573

```
571 Объявляет — const char* char_ptr = static_cast<const char*>(ptr);
572 Возвращает (char_ptr >= begin() && char_ptr < end())
```

<a id="sym-2000085"></a>

## base::trace_event::StringStorage::Contains

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 577 · prototype

```
bool base::trace_event::StringStorage::Contains(const TraceArguments & args) const
```

Комментарий исходника

```
Returns true if all string pointers in |args| are contained in this
storage area.
```

<a id="sym-2000086"></a>

## base::trace_event::StringStorage::EstimateTraceMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 581 · function

```
size_t base::trace_event::StringStorage::EstimateTraceMemoryOverhead() const
```

AST · строки 581–583

```
582 Возвращает data_ ? sizeof(size_t) + data_->size : 0u
```

<a id="sym-2000087"></a>

## base::trace_event::TraceArguments::TraceArguments

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 627 · function

```
base::trace_event::TraceArguments::TraceArguments()
```

AST · строки 627–627

```
627 Инициализирует — : size_(0)
627 Пустое тело функции.
```

<a id="sym-2000088"></a>

## base::trace_event::TraceArguments::TraceArguments

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 631 · function

```
base::trace_event::TraceArguments::TraceArguments(const char * arg1_name,T && arg1_value)
```

AST · строки 631–635

```
631 Инициализирует — : size_(1)
632 Записывает в types_[0] значение TraceValue::TypeFor<T>::value
633 Записывает в names_[0] значение arg1_name
634 Вызывает values_[0].Init(std::forward<T>(arg1_value))
```

<a id="sym-2000089"></a>

## base::trace_event::TraceArguments::TraceArguments

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 642 · function

```
base::trace_event::TraceArguments::TraceArguments(const char * arg1_name,T1 && arg1_value,const char * arg2_name,T2 && arg2_value)
```

AST · строки 642–653

```
646 Инициализирует — : size_(2)
647 Записывает в types_[0] значение TraceValue::TypeFor<T1>::value
648 Записывает в types_[1] значение TraceValue::TypeFor<T2>::value
649 Записывает в names_[0] значение arg1_name
650 Записывает в names_[1] значение arg2_name
651 Вызывает values_[0].Init(std::forward<T1>(arg1_value))
652 Вызывает values_[1].Init(std::forward<T2>(arg2_value))
```

<a id="sym-2000090"></a>

## base::trace_event::TraceArguments::TraceArguments

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 657 · prototype

```
base::trace_event::TraceArguments::TraceArguments(int num_args,const char * const * arg_names,const unsigned char * arg_types,const unsigned long long * arg_values)
```

Комментарий исходника

```
Constructor used to convert a legacy set of arguments when there
are no convertable values at all.
```

<a id="sym-2000091"></a>

## base::trace_event::TraceArguments::TraceArguments

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 665 · function

```
base::trace_event::TraceArguments::TraceArguments(int num_args,const char * const * arg_names,const unsigned char * arg_types,const unsigned long long * arg_values,CONVERTABLE_TYPE * arg_convertables)
```

AST · строки 665–684

```
670 Объявляет — static int max_args = static_cast<int>(kMaxSize);
671 Если (num_args > max_args)
672   Записывает в num_args значение max_args
673 Записывает в size_ значение static_cast<unsigned char>(num_args)
674 Цикл — for (size_t n = 0; n < size_; ++n)
675   Записывает в types_[n] значение arg_types[n]
676   Записывает в names_[n] значение arg_names[n]
677   Если (arg_types[n] == TRACE_VALUE_TYPE_CONVERTABLE)
678     Вызывает values_[n].Init( std::forward<CONVERTABLE_TYPE>(std::move(arg_convertables[n])))
680   Иначе
681     Записывает в values_[n].as_uint значение arg_values[n]
```

<a id="sym-2000092"></a>

## base::trace_event::TraceArguments::~TraceArguments

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 687 · function

```
base::trace_event::TraceArguments::~TraceArguments()
```

AST · строки 687–694

```
688 Цикл — for (size_t n = 0; n < size_; ++n)
689   Если (types_[n] == TRACE_VALUE_TYPE_CONVERTABLE)
690     Операция — delete values_[n].as_convertable
691   Если (types_[n] == TRACE_VALUE_TYPE_PROTO)
692     Операция — delete values_[n].as_proto
```

<a id="sym-2000093"></a>

## base::trace_event::TraceArguments::TraceArguments

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 697 · prototype

```
base::trace_event::TraceArguments::TraceArguments(const TraceArguments &)
```

Явное объявление · строки 697–697

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000094"></a>

## base::trace_event::TraceArguments::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 698 · prototype

```
TraceArguments & base::trace_event::TraceArguments::operator =(const TraceArguments &)
```

Явное объявление · строки 698–698

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000095"></a>

## base::trace_event::TraceArguments::TraceArguments

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 701 · function

```
base::trace_event::TraceArguments::TraceArguments(TraceArguments && other)
```

AST · строки 701–706

```
702 Вызывает ::memcpy(this, &other, sizeof(*this))
705 Записывает в other.size_ значение 0
```

<a id="sym-2000096"></a>

## base::trace_event::TraceArguments::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 708 · prototype

```
TraceArguments & base::trace_event::TraceArguments::operator =(TraceArguments &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000097"></a>

## base::trace_event::TraceArguments::size

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 711 · function

```
size_t base::trace_event::TraceArguments::size() const
```

AST · строки 711–711

```
711 Возвращает size_
```

<a id="sym-2000098"></a>

## base::trace_event::TraceArguments::types

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 712 · function

```
const unsigned char * base::trace_event::TraceArguments::types() const
```

AST · строки 712–712

```
712 Возвращает types_
```

<a id="sym-2000099"></a>

## base::trace_event::TraceArguments::names

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 713 · function

```
const char * const * base::trace_event::TraceArguments::names() const
```

AST · строки 713–713

```
713 Возвращает names_
```

<a id="sym-2000100"></a>

## base::trace_event::TraceArguments::values

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 714 · function

```
const TraceValue * base::trace_event::TraceArguments::values() const
```

AST · строки 714–714

```
714 Возвращает values_
```

<a id="sym-2000101"></a>

## base::trace_event::TraceArguments::Reset

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 717 · prototype

```
void base::trace_event::TraceArguments::Reset()
```

Комментарий исходника

```
Reset to empty arguments list.
```

<a id="sym-2000102"></a>

## base::trace_event::TraceArguments::CopyStringsTo

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 725 · prototype

```
void base::trace_event::TraceArguments::CopyStringsTo(StringStorage * storage,bool copy_all_strings,const char ** extra_string1,const char ** extra_string2)
```

Комментарий исходника

```
Use |storage| to copy all copyable strings.
If |copy_all_strings| is false, then only the TRACE_VALUE_TYPE_COPY_STRING
values will be copied into storage. If it is true, then argument names are
also copied to storage, as well as the strings pointed to by
|*extra_string1| and |*extra_string2|.
NOTE: If there are no strings to copy, |*storage| is left untouched.
```

<a id="sym-2000103"></a>

## base::trace_event::TraceArguments::AppendDebugString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_arguments.h, строка 731 · prototype

```
void base::trace_event::TraceArguments::AppendDebugString(std::string * out)
```

Комментарий исходника

```
Append debug string representation to |*out|.
```

<a id="sym-2000104"></a>

## base::trace_event::TraceBufferChunk::TraceBufferChunk

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 23 · prototype

```
base::trace_event::TraceBufferChunk::TraceBufferChunk(uint32_t seq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000105"></a>

## base::trace_event::TraceBufferChunk::~TraceBufferChunk

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 24 · prototype

```
base::trace_event::TraceBufferChunk::~TraceBufferChunk()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000106"></a>

## base::trace_event::TraceBufferChunk::Reset

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 26 · prototype

```
void base::trace_event::TraceBufferChunk::Reset(uint32_t new_seq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000107"></a>

## base::trace_event::TraceBufferChunk::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 27 · prototype

```
TraceEvent * base::trace_event::TraceBufferChunk::AddTraceEvent(size_t * event_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000108"></a>

## base::trace_event::TraceBufferChunk::IsFull

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 28 · function

```
bool base::trace_event::TraceBufferChunk::IsFull() const
```

Результат определяет оператор == для левого операнда next_free_ и правого операнда kTraceBufferChunkSize.

AST · строки 28–28

```
28 Возвращает next_free_ == kTraceBufferChunkSize
```

<a id="sym-2000109"></a>

## base::trace_event::TraceBufferChunk::seq

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 30 · function

```
uint32_t base::trace_event::TraceBufferChunk::seq() const
```

AST · строки 30–30

```
30 Возвращает seq_
```

<a id="sym-2000110"></a>

## base::trace_event::TraceBufferChunk::capacity

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 31 · function

```
size_t base::trace_event::TraceBufferChunk::capacity() const
```

AST · строки 31–31

```
31 Возвращает kTraceBufferChunkSize
```

<a id="sym-2000111"></a>

## base::trace_event::TraceBufferChunk::size

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 32 · function

```
size_t base::trace_event::TraceBufferChunk::size() const
```

AST · строки 32–32

```
32 Возвращает next_free_
```

<a id="sym-2000112"></a>

## base::trace_event::TraceBufferChunk::GetEventAt

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 34 · function

```
TraceEvent * base::trace_event::TraceBufferChunk::GetEventAt(size_t index)
```

AST · строки 34–37

```
35 Вызывает DCHECK(index < size())
36 Возвращает &chunk_[index]
```

<a id="sym-2000113"></a>

## base::trace_event::TraceBufferChunk::GetEventAt

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 38 · function

```
const TraceEvent * base::trace_event::TraceBufferChunk::GetEventAt(size_t index) const
```

AST · строки 38–41

```
39 Вызывает DCHECK(index < size())
40 Возвращает &chunk_[index]
```

<a id="sym-2000114"></a>

## base::trace_event::TraceBufferChunk::EstimateTraceMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 43 · prototype

```
void base::trace_event::TraceBufferChunk::EstimateTraceMemoryOverhead(TraceEventMemoryOverhead * overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000115"></a>

## base::trace_event::TraceBuffer::~TraceBuffer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 61 · prototype

```
base::trace_event::TraceBuffer::~TraceBuffer()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000116"></a>

## base::trace_event::TraceBuffer::GetChunk

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 63 · prototype

```
std::unique_ptr<TraceBufferChunk> base::trace_event::TraceBuffer::GetChunk(size_t * index)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000117"></a>

## base::trace_event::TraceBuffer::ReturnChunk

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 64 · prototype

```
void base::trace_event::TraceBuffer::ReturnChunk(size_t index,std::unique_ptr<TraceBufferChunk> chunk)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000118"></a>

## base::trace_event::TraceBuffer::IsFull

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 67 · prototype

```
bool base::trace_event::TraceBuffer::IsFull() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000119"></a>

## base::trace_event::TraceBuffer::Size

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 68 · prototype

```
size_t base::trace_event::TraceBuffer::Size() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000120"></a>

## base::trace_event::TraceBuffer::Capacity

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 69 · prototype

```
size_t base::trace_event::TraceBuffer::Capacity() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000121"></a>

## base::trace_event::TraceBuffer::GetEventByHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 70 · prototype

```
TraceEvent * base::trace_event::TraceBuffer::GetEventByHandle(TraceEventHandle handle)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000122"></a>

## base::trace_event::TraceBuffer::NextChunk

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 73 · prototype

```
const TraceBufferChunk * base::trace_event::TraceBuffer::NextChunk()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000123"></a>

## base::trace_event::TraceBuffer::EstimateTraceMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 78 · prototype

```
void base::trace_event::TraceBuffer::EstimateTraceMemoryOverhead(TraceEventMemoryOverhead * overhead)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000124"></a>

## base::trace_event::TraceBuffer::CreateTraceBufferRingBuffer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 81 · prototype

```
TraceBuffer * base::trace_event::TraceBuffer::CreateTraceBufferRingBuffer(size_t max_chunks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000125"></a>

## base::trace_event::TraceBuffer::CreateTraceBufferVectorOfSize

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 82 · prototype

```
TraceBuffer * base::trace_event::TraceBuffer::CreateTraceBufferVectorOfSize(size_t max_chunks)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000126"></a>

## base::trace_event::TraceResultBuffer::SimpleOutput::GetCallback

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 95 · prototype

```
OutputCallback base::trace_event::TraceResultBuffer::SimpleOutput::GetCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000127"></a>

## base::trace_event::TraceResultBuffer::SimpleOutput::Append

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 96 · prototype

```
void base::trace_event::TraceResultBuffer::SimpleOutput::Append(const std::string & json_string)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000128"></a>

## base::trace_event::TraceResultBuffer::TraceResultBuffer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 103 · prototype

```
base::trace_event::TraceResultBuffer::TraceResultBuffer()
```

Вхождение вызова · строки 103–103

```
103 В теле другой функции вызывается TraceResultBuffer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000129"></a>

## base::trace_event::TraceResultBuffer::~TraceResultBuffer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 104 · prototype

```
base::trace_event::TraceResultBuffer::~TraceResultBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000130"></a>

## base::trace_event::TraceResultBuffer::SetOutputCallback

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 110 · prototype

```
void base::trace_event::TraceResultBuffer::SetOutputCallback(OutputCallback json_chunk_callback)
```

Комментарий исходника

```
Set callback. The callback will be called during Start with the initial
JSON output and during AddFragment and Finish with following JSON output
chunks. The callback target must live past the last calls to
TraceResultBuffer::Start/AddFragment/Finish.
```

<a id="sym-2000131"></a>

## base::trace_event::TraceResultBuffer::Start

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 114 · prototype

```
void base::trace_event::TraceResultBuffer::Start()
```

Комментарий исходника

```
Start JSON output. This resets all internal state, so you can reuse
the TraceResultBuffer by calling Start.
```

<a id="sym-2000132"></a>

## base::trace_event::TraceResultBuffer::AddFragment

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 117 · prototype

```
void base::trace_event::TraceResultBuffer::AddFragment(const std::string & trace_fragment)
```

Комментарий исходника

```
Call AddFragment 0 or more times to add trace fragments from TraceLog.
```

<a id="sym-2000133"></a>

## base::trace_event::TraceResultBuffer::Finish

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_buffer.h, строка 121 · prototype

```
void base::trace_event::TraceResultBuffer::Finish()
```

Комментарий исходника

```
When all fragments have been added, call Finish to complete the JSON
formatted output.
```

<a id="sym-2000134"></a>

## base::trace_event::TraceCategory::FromStatePtr

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 34 · function

```
const TraceCategory * base::trace_event::TraceCategory::FromStatePtr(const uint8_t * state_ptr)
```

AST · строки 34–39

```
35 Операция — static_assert( offsetof(TraceCategory, state_) == 0, "|state_| must be the first field of the TraceCategory class.");
38 Возвращает reinterpret_cast<const TraceCategory*>(state_ptr)
```

<a id="sym-2000135"></a>

## base::trace_event::TraceCategory::is_valid

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 41 · function

```
bool base::trace_event::TraceCategory::is_valid() const
```

Результат определяет оператор != для левого операнда name_ и правого операнда nullptr.

AST · строки 41–41

```
41 Возвращает name_ != nullptr
```

<a id="sym-2000136"></a>

## base::trace_event::TraceCategory::set_name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 42 · function

```
void base::trace_event::TraceCategory::set_name(const char * name)
```

Выполняет присваивание name_ из name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в name_ значение name
```

<a id="sym-2000137"></a>

## base::trace_event::TraceCategory::name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 43 · function

```
const char * base::trace_event::TraceCategory::name() const
```

AST · строки 43–46

```
44 Вызывает DCHECK(is_valid())
45 Возвращает name_
```

<a id="sym-2000138"></a>

## base::trace_event::TraceCategory::state_ptr

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 52 · function

```
const uint8_t * base::trace_event::TraceCategory::state_ptr() const
```

AST · строки 52–54

```
53 Возвращает const_cast<const uint8_t*>(&state_)
```

<a id="sym-2000139"></a>

## base::trace_event::TraceCategory::state

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 56 · function

```
uint8_t base::trace_event::TraceCategory::state() const
```

AST · строки 56–58

```
57 Возвращает *const_cast<volatile const uint8_t*>(&state_)
```

<a id="sym-2000140"></a>

## base::trace_event::TraceCategory::is_enabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 60 · function

```
bool base::trace_event::TraceCategory::is_enabled() const
```

AST · строки 60–60

```
60 Возвращает state() != 0
```

<a id="sym-2000141"></a>

## base::trace_event::TraceCategory::set_state

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 62 · function

```
void base::trace_event::TraceCategory::set_state(uint8_t state)
```

AST · строки 62–64

```
63 Записывает в *const_cast<volatile uint8_t*>(&state_) значение state
```

<a id="sym-2000142"></a>

## base::trace_event::TraceCategory::clear_state_flag

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 66 · function

```
void base::trace_event::TraceCategory::clear_state_flag(StateFlags flag)
```

AST · строки 66–66

```
66 Вызывает set_state(state() & (~flag))
```

<a id="sym-2000143"></a>

## base::trace_event::TraceCategory::set_state_flag

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 67 · function

```
void base::trace_event::TraceCategory::set_state_flag(StateFlags flag)
```

AST · строки 67–67

```
67 Вызывает set_state(state() | flag)
```

<a id="sym-2000144"></a>

## base::trace_event::TraceCategory::enabled_filters

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 69 · function

```
uint32_t base::trace_event::TraceCategory::enabled_filters() const
```

AST · строки 69–71

```
70 Возвращает *const_cast<volatile const uint32_t*>(&enabled_filters_)
```

<a id="sym-2000145"></a>

## base::trace_event::TraceCategory::is_filter_enabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 73 · function

```
bool base::trace_event::TraceCategory::is_filter_enabled(size_t index) const
```

AST · строки 73–76

```
74 Вызывает DCHECK(index < sizeof(enabled_filters_) * 8)
75 Возвращает (enabled_filters() & (1 << index)) != 0
```

<a id="sym-2000146"></a>

## base::trace_event::TraceCategory::set_enabled_filters

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 78 · function

```
void base::trace_event::TraceCategory::set_enabled_filters(uint32_t enabled_filters)
```

AST · строки 78–80

```
79 Записывает в *const_cast<volatile uint32_t*>(&enabled_filters_) значение enabled_filters
```

<a id="sym-2000147"></a>

## base::trace_event::TraceCategory::reset_for_testing

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_category.h, строка 82 · function

```
void base::trace_event::TraceCategory::reset_for_testing()
```

AST · строки 82–85

```
83 Вызывает set_state(0)
84 Вызывает set_enabled_filters(0)
```

<a id="sym-2000148"></a>

## base::trace_event::TraceConfig::MemoryDumpConfig::MemoryDumpConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 53 · prototype

```
base::trace_event::TraceConfig::MemoryDumpConfig::MemoryDumpConfig()
```

Вхождение вызова · строки 53–53

```
53 В теле другой функции вызывается MemoryDumpConfig(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000149"></a>

## base::trace_event::TraceConfig::MemoryDumpConfig::MemoryDumpConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 54 · prototype

```
base::trace_event::TraceConfig::MemoryDumpConfig::MemoryDumpConfig(const MemoryDumpConfig & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000150"></a>

## base::trace_event::TraceConfig::MemoryDumpConfig::~MemoryDumpConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 55 · prototype

```
base::trace_event::TraceConfig::MemoryDumpConfig::~MemoryDumpConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000151"></a>

## base::trace_event::TraceConfig::MemoryDumpConfig::HeapProfiler::HeapProfiler

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 69 · prototype

```
base::trace_event::TraceConfig::MemoryDumpConfig::HeapProfiler::HeapProfiler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000152"></a>

## base::trace_event::TraceConfig::MemoryDumpConfig::HeapProfiler::Clear

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 72 · prototype

```
void base::trace_event::TraceConfig::MemoryDumpConfig::HeapProfiler::Clear()
```

Комментарий исходника

```
Reset the options to default.
```

<a id="sym-2000153"></a>

## base::trace_event::TraceConfig::MemoryDumpConfig::Clear

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 78 · prototype

```
void base::trace_event::TraceConfig::MemoryDumpConfig::Clear()
```

Комментарий исходника

```
Reset the values in the config.
```

<a id="sym-2000154"></a>

## base::trace_event::TraceConfig::MemoryDumpConfig::Merge

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 80 · prototype

```
void base::trace_event::TraceConfig::MemoryDumpConfig::Merge(const MemoryDumpConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000155"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::ProcessFilterConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 93 · prototype

```
base::trace_event::TraceConfig::ProcessFilterConfig::ProcessFilterConfig()
```

Вхождение вызова · строки 93–93

```
93 В теле другой функции вызывается ProcessFilterConfig(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000156"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::ProcessFilterConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 94 · prototype

```
base::trace_event::TraceConfig::ProcessFilterConfig::ProcessFilterConfig(const std::unordered_set<base::ProcessId> & included_process_ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000157"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::ProcessFilterConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 96 · prototype

```
base::trace_event::TraceConfig::ProcessFilterConfig::ProcessFilterConfig(const ProcessFilterConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000158"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::~ProcessFilterConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 97 · prototype

```
base::trace_event::TraceConfig::ProcessFilterConfig::~ProcessFilterConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000159"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::empty

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 99 · function

```
bool base::trace_event::TraceConfig::ProcessFilterConfig::empty() const
```

Возвращает результат included_process_ids_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает included_process_ids_.empty()
```

<a id="sym-2000160"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::Clear

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 101 · prototype

```
void base::trace_event::TraceConfig::ProcessFilterConfig::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000161"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::Merge

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 102 · prototype

```
void base::trace_event::TraceConfig::ProcessFilterConfig::Merge(const ProcessFilterConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000162"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::InitializeFromConfigDict

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 104 · prototype

```
void base::trace_event::TraceConfig::ProcessFilterConfig::InitializeFromConfigDict(const Value &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000163"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::ToDict

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 105 · prototype

```
void base::trace_event::TraceConfig::ProcessFilterConfig::ToDict(Value::Dict & dict) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000164"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 107 · prototype

```
bool base::trace_event::TraceConfig::ProcessFilterConfig::IsEnabled(base::ProcessId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000165"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::included_process_ids

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 108 · function

```
const std::unordered_set<base::ProcessId> & base::trace_event::TraceConfig::ProcessFilterConfig::included_process_ids() const
```

Границы Ctags · строки 108–110

```
109 Возвращает included_process_ids_
```

<a id="sym-2000166"></a>

## base::trace_event::TraceConfig::ProcessFilterConfig::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 112 · function

```
bool base::trace_event::TraceConfig::ProcessFilterConfig::operator ==(const ProcessFilterConfig & other) const
```

Результат определяет оператор == для левого операнда included_process_ids_ и правого операнда other.included_process_ids_.

AST · строки 112–114

```
113 Возвращает included_process_ids_ == other.included_process_ids_
```

<a id="sym-2000167"></a>

## base::trace_event::TraceConfig::EventFilterConfig::EventFilterConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 122 · prototype

```
base::trace_event::TraceConfig::EventFilterConfig::EventFilterConfig(const std::string & predicate_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000168"></a>

## base::trace_event::TraceConfig::EventFilterConfig::EventFilterConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 123 · prototype

```
base::trace_event::TraceConfig::EventFilterConfig::EventFilterConfig(const EventFilterConfig & tc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000169"></a>

## base::trace_event::TraceConfig::EventFilterConfig::~EventFilterConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 125 · prototype

```
base::trace_event::TraceConfig::EventFilterConfig::~EventFilterConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000170"></a>

## base::trace_event::TraceConfig::EventFilterConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 127 · prototype

```
EventFilterConfig & base::trace_event::TraceConfig::EventFilterConfig::operator =(const EventFilterConfig & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000171"></a>

## base::trace_event::TraceConfig::EventFilterConfig::InitializeFromConfigDict

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 129 · prototype

```
void base::trace_event::TraceConfig::EventFilterConfig::InitializeFromConfigDict(const Value & event_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000172"></a>

## base::trace_event::TraceConfig::EventFilterConfig::SetCategoryFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 131 · prototype

```
void base::trace_event::TraceConfig::EventFilterConfig::SetCategoryFilter(const TraceConfigCategoryFilter & category_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000173"></a>

## base::trace_event::TraceConfig::EventFilterConfig::ToDict

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 133 · prototype

```
void base::trace_event::TraceConfig::EventFilterConfig::ToDict(Value::Dict & filter_dict) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000174"></a>

## base::trace_event::TraceConfig::EventFilterConfig::GetArgAsSet

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 135 · prototype

```
bool base::trace_event::TraceConfig::EventFilterConfig::GetArgAsSet(const char * key,std::unordered_set<std::string> *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000175"></a>

## base::trace_event::TraceConfig::EventFilterConfig::IsCategoryGroupEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 137 · prototype

```
bool base::trace_event::TraceConfig::EventFilterConfig::IsCategoryGroupEnabled(const StringPiece & category_group_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000176"></a>

## base::trace_event::TraceConfig::EventFilterConfig::predicate_name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 139 · function

```
const std::string & base::trace_event::TraceConfig::EventFilterConfig::predicate_name() const
```

Границы Ctags · строки 139–139

```
139 Возвращает predicate_name_
```

<a id="sym-2000177"></a>

## base::trace_event::TraceConfig::EventFilterConfig::filter_args

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 140 · function

```
const Value & base::trace_event::TraceConfig::EventFilterConfig::filter_args() const
```

Границы Ctags · строки 140–140

```
140 Возвращает args_
```

<a id="sym-2000178"></a>

## base::trace_event::TraceConfig::EventFilterConfig::category_filter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 141 · function

```
const TraceConfigCategoryFilter & base::trace_event::TraceConfig::EventFilterConfig::category_filter() const
```

Границы Ctags · строки 141–143

```
142 Возвращает category_filter_
```

<a id="sym-2000179"></a>

## base::trace_event::TraceConfig::TraceRecordModeToStr

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 152 · prototype

```
std::string base::trace_event::TraceConfig::TraceRecordModeToStr(TraceRecordMode record_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000180"></a>

## base::trace_event::TraceConfig::TraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 154 · prototype

```
base::trace_event::TraceConfig::TraceConfig()
```

Вхождение вызова · строки 154–154

```
154 В теле другой функции вызывается TraceConfig(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000181"></a>

## base::trace_event::TraceConfig::TraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 188 · prototype

```
base::trace_event::TraceConfig::TraceConfig(StringPiece category_filter_string,StringPiece trace_options_string)
```

Комментарий исходника

```
Create TraceConfig object from category filter and trace options strings.

|category_filter_string| is a comma-delimited list of category wildcards.
A category can have an optional '-' prefix to make it an excluded category.
All the same rules apply above, so for example, having both included and
excluded categories in the same list would not be supported.

|trace_options_string| is a comma-delimited list of trace options.
Possible options are: "record-until-full", "record-continuously",
"record-as-much-as-possible", "trace-to-console", "enable-systrace" and
"enable-argument-filter".
The first 4 options are trace recoding modes and hence
mutually exclusive. If more than one trace recording modes appear in the
options_string, the last one takes precedence. If none of the trace
recording mode is specified, recording mode is RECORD_UNTIL_FULL.

The trace option will first be reset to the default option
(record_mode set to RECORD_UNTIL_FULL, enable_systrace and
enable_argument_filter set to false) before options parsed from
|trace_options_string| are applied on it. If |trace_options_string| is
invalid, the final state of trace options is undefined.

Example: TraceConfig("test_MyTest*", "record-until-full");
Example: TraceConfig("test_MyTest*,test_OtherStuff",
"record-continuously");
Example: TraceConfig("-excluded_category1,-excluded_category2",
"record-until-full, trace-to-console");
would set ECHO_TO_CONSOLE as the recording mode.
Example: TraceConfig("-*,webkit", "");
would disable everything but webkit; and use default options.
Example: TraceConfig("-webkit", "");
would enable everything but webkit; and use default options.
```

<a id="sym-2000182"></a>

## base::trace_event::TraceConfig::TraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 191 · prototype

```
base::trace_event::TraceConfig::TraceConfig(StringPiece category_filter_string,TraceRecordMode record_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000183"></a>

## base::trace_event::TraceConfig::TraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 219 · prototype

```
base::trace_event::TraceConfig::TraceConfig(StringPiece config_string)
```

Комментарий исходника

```
Create TraceConfig object from the trace config string.

|config_string| is a dictionary formatted as a JSON string, containing both
category filters and trace options.

Example:
{
"record_mode": "record-continuously",
"enable_systrace": true,
"enable_argument_filter": true,
"included_categories": ["included",
"inc_pattern*",
"disabled-by-default-memory-infra"],
"excluded_categories": ["excluded", "exc_pattern*"],
"memory_dump_config": {
"triggers": [
{
"mode": "detailed",
"periodic_interval_ms": 2000
}
]
}
}

Note: memory_dump_config can be specified only if
disabled-by-default-memory-infra category is enabled.
```

<a id="sym-2000184"></a>

## base::trace_event::TraceConfig::TraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 223 · prototype

```
base::trace_event::TraceConfig::TraceConfig(const Value & config)
```

Комментарий исходника

```
Functionally identical to the above, but takes a parsed dictionary as input
instead of its JSON serialization.
```

<a id="sym-2000185"></a>

## base::trace_event::TraceConfig::TraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 225 · prototype

```
base::trace_event::TraceConfig::TraceConfig(const TraceConfig & tc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000186"></a>

## base::trace_event::TraceConfig::~TraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 227 · prototype

```
base::trace_event::TraceConfig::~TraceConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000187"></a>

## base::trace_event::TraceConfig::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 229 · prototype

```
TraceConfig & base::trace_event::TraceConfig::operator =(const TraceConfig & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000188"></a>

## base::trace_event::TraceConfig::GetTraceRecordMode

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 231 · function

```
TraceRecordMode base::trace_event::TraceConfig::GetTraceRecordMode() const
```

AST · строки 231–231

```
231 Возвращает record_mode_
```

<a id="sym-2000189"></a>

## base::trace_event::TraceConfig::GetTraceBufferSizeInEvents

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 232 · function

```
size_t base::trace_event::TraceConfig::GetTraceBufferSizeInEvents() const
```

AST · строки 232–234

```
233 Возвращает trace_buffer_size_in_events_
```

<a id="sym-2000190"></a>

## base::trace_event::TraceConfig::GetTraceBufferSizeInKb

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 235 · function

```
size_t base::trace_event::TraceConfig::GetTraceBufferSizeInKb() const
```

AST · строки 235–235

```
235 Возвращает trace_buffer_size_in_kb_
```

<a id="sym-2000191"></a>

## base::trace_event::TraceConfig::IsSystraceEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 236 · function

```
bool base::trace_event::TraceConfig::IsSystraceEnabled() const
```

AST · строки 236–236

```
236 Возвращает enable_systrace_
```

<a id="sym-2000192"></a>

## base::trace_event::TraceConfig::IsArgumentFilterEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 237 · function

```
bool base::trace_event::TraceConfig::IsArgumentFilterEnabled() const
```

AST · строки 237–237

```
237 Возвращает enable_argument_filter_
```

<a id="sym-2000193"></a>

## base::trace_event::TraceConfig::SetTraceRecordMode

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 239 · function

```
void base::trace_event::TraceConfig::SetTraceRecordMode(TraceRecordMode mode)
```

Выполняет присваивание record_mode_ из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–239

```
239 Записывает в record_mode_ значение mode
```

<a id="sym-2000194"></a>

## base::trace_event::TraceConfig::SetTraceBufferSizeInEvents

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 240 · function

```
void base::trace_event::TraceConfig::SetTraceBufferSizeInEvents(size_t size)
```

Выполняет присваивание trace_buffer_size_in_events_ из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–242

```
241 Записывает в trace_buffer_size_in_events_ значение size
```

<a id="sym-2000195"></a>

## base::trace_event::TraceConfig::SetTraceBufferSizeInKb

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 243 · function

```
void base::trace_event::TraceConfig::SetTraceBufferSizeInKb(size_t size)
```

Выполняет присваивание trace_buffer_size_in_kb_ из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–243

```
243 Записывает в trace_buffer_size_in_kb_ значение size
```

<a id="sym-2000196"></a>

## base::trace_event::TraceConfig::EnableSystrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 244 · function

```
void base::trace_event::TraceConfig::EnableSystrace()
```

Выполняет присваивание enable_systrace_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 244–244

```
244 Записывает в enable_systrace_ значение true
```

<a id="sym-2000197"></a>

## base::trace_event::TraceConfig::EnableSystraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 245 · prototype

```
void base::trace_event::TraceConfig::EnableSystraceEvent(const std::string & systrace_event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000198"></a>

## base::trace_event::TraceConfig::EnableArgumentFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 246 · function

```
void base::trace_event::TraceConfig::EnableArgumentFilter()
```

Выполняет присваивание enable_argument_filter_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–246

```
246 Записывает в enable_argument_filter_ значение true
```

<a id="sym-2000199"></a>

## base::trace_event::TraceConfig::EnableHistogram

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 247 · prototype

```
void base::trace_event::TraceConfig::EnableHistogram(const std::string & histogram_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000200"></a>

## base::trace_event::TraceConfig::ToString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 251 · prototype

```
std::string base::trace_event::TraceConfig::ToString() const
```

Комментарий исходника

```
Writes the string representation of the TraceConfig. The string is JSON
formatted.
```

<a id="sym-2000201"></a>

## base::trace_event::TraceConfig::AsConvertableToTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 254 · prototype

```
std::unique_ptr<ConvertableToTraceFormat> base::trace_event::TraceConfig::AsConvertableToTraceFormat() const
```

Комментарий исходника

```
Returns a copy of the TraceConfig wrapped in a ConvertableToTraceFormat
```

<a id="sym-2000202"></a>

## base::trace_event::TraceConfig::ToCategoryFilterString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 257 · prototype

```
std::string base::trace_event::TraceConfig::ToCategoryFilterString() const
```

Комментарий исходника

```
Write the string representation of the CategoryFilter part.
```

<a id="sym-2000203"></a>

## base::trace_event::TraceConfig::ToTraceOptionsString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 262 · prototype

```
std::string base::trace_event::TraceConfig::ToTraceOptionsString() const
```

Комментарий исходника

```
Write the string representation of the trace options part (record mode,
systrace, argument filtering). Does not include category filters, event
filters, or memory dump configs.
```

<a id="sym-2000204"></a>

## base::trace_event::TraceConfig::ToPerfettoTrackEventConfigRaw

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 267 · prototype

```
std::string base::trace_event::TraceConfig::ToPerfettoTrackEventConfigRaw(bool privacy_filtering_enabled) const
```

Комментарий исходника

```
Write the serialized perfetto::TrackEventConfig corresponding to this
TraceConfig.
```

<a id="sym-2000205"></a>

## base::trace_event::TraceConfig::IsCategoryGroupEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 274 · prototype

```
bool base::trace_event::TraceConfig::IsCategoryGroupEnabled(const StringPiece & category_group_name) const
```

Комментарий исходника

```
Returns true if at least one category in the list is enabled by this
trace config. This is used to determine if the category filters are
enabled in the TRACE_* macros.
```

<a id="sym-2000206"></a>

## base::trace_event::TraceConfig::Merge

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 277 · prototype

```
void base::trace_event::TraceConfig::Merge(const TraceConfig & config)
```

Комментарий исходника

```
Merges config with the current TraceConfig
```

<a id="sym-2000207"></a>

## base::trace_event::TraceConfig::Clear

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 279 · prototype

```
void base::trace_event::TraceConfig::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000208"></a>

## base::trace_event::TraceConfig::ResetMemoryDumpConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 282 · prototype

```
void base::trace_event::TraceConfig::ResetMemoryDumpConfig(const MemoryDumpConfig & memory_dump_config)
```

Комментарий исходника

```
Clears and resets the memory dump config.
```

<a id="sym-2000209"></a>

## base::trace_event::TraceConfig::category_filter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 284 · function

```
const TraceConfigCategoryFilter & base::trace_event::TraceConfig::category_filter() const
```

Границы Ctags · строки 284–286

```
285 Возвращает category_filter_
```

<a id="sym-2000210"></a>

## base::trace_event::TraceConfig::memory_dump_config

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 288 · function

```
const MemoryDumpConfig & base::trace_event::TraceConfig::memory_dump_config() const
```

Границы Ctags · строки 288–290

```
289 Возвращает memory_dump_config_
```

<a id="sym-2000211"></a>

## base::trace_event::TraceConfig::process_filter_config

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 292 · function

```
const ProcessFilterConfig & base::trace_event::TraceConfig::process_filter_config() const
```

Границы Ctags · строки 292–294

```
293 Возвращает process_filter_config_
```

<a id="sym-2000212"></a>

## base::trace_event::TraceConfig::SetProcessFilterConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 295 · prototype

```
void base::trace_event::TraceConfig::SetProcessFilterConfig(const ProcessFilterConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000213"></a>

## base::trace_event::TraceConfig::event_filters

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 297 · function

```
const EventFilters & base::trace_event::TraceConfig::event_filters() const
```

Границы Ctags · строки 297–297

```
297 Возвращает event_filters_
```

<a id="sym-2000214"></a>

## base::trace_event::TraceConfig::SetEventFilters

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 298 · function

```
void base::trace_event::TraceConfig::SetEventFilters(const EventFilters & filter_configs)
```

Выполняет присваивание event_filters_ из filter_configs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–300

```
299 Записывает в event_filters_ значение filter_configs
```

<a id="sym-2000215"></a>

## base::trace_event::TraceConfig::IsEventPackageNameFilterEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 303 · function

```
bool base::trace_event::TraceConfig::IsEventPackageNameFilterEnabled() const
```

AST · строки 303–305

```
304 Возвращает enable_event_package_name_filter_
```

<a id="sym-2000216"></a>

## base::trace_event::TraceConfig::SetEventPackageNameFilterEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 308 · function

```
void base::trace_event::TraceConfig::SetEventPackageNameFilterEnabled(bool enabled)
```

Выполняет присваивание enable_event_package_name_filter_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–310

```
309 Записывает в enable_event_package_name_filter_ значение enabled
```

<a id="sym-2000217"></a>

## base::trace_event::TraceConfig::systrace_events

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 312 · function

```
const std::unordered_set<std::string> & base::trace_event::TraceConfig::systrace_events() const
```

Границы Ctags · строки 312–314

```
313 Возвращает systrace_events_
```

<a id="sym-2000218"></a>

## base::trace_event::TraceConfig::histogram_names

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 316 · function

```
const std::unordered_set<std::string> & base::trace_event::TraceConfig::histogram_names() const
```

Границы Ctags · строки 316–318

```
317 Возвращает histogram_names_
```

<a id="sym-2000219"></a>

## base::trace_event::TraceConfig::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 321 · prototype

```
base::trace_event::TraceConfig::FRIEND_TEST_ALL_PREFIXES(TraceConfigTest,TraceConfigFromValidLegacyFormat)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000220"></a>

## base::trace_event::TraceConfig::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 322 · prototype

```
base::trace_event::TraceConfig::FRIEND_TEST_ALL_PREFIXES(TraceConfigTest,TraceConfigFromInvalidLegacyStrings)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000221"></a>

## base::trace_event::TraceConfig::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 324 · prototype

```
base::trace_event::TraceConfig::FRIEND_TEST_ALL_PREFIXES(TraceConfigTest,SystraceEventsSerialization)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000222"></a>

## base::trace_event::TraceConfig::InitializeDefault

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 329 · prototype

```
void base::trace_event::TraceConfig::InitializeDefault()
```

Комментарий исходника

```
The default trace config, used when none is provided.
Allows all non-disabled-by-default categories through, except if they end
in the suffix 'Debug' or 'Test'.
```

<a id="sym-2000223"></a>

## base::trace_event::TraceConfig::InitializeFromConfigDict

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 332 · prototype

```
void base::trace_event::TraceConfig::InitializeFromConfigDict(const Value & dict)
```

Комментарий исходника

```
Initialize from a config dictionary.
```

<a id="sym-2000224"></a>

## base::trace_event::TraceConfig::InitializeFromConfigString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 335 · prototype

```
void base::trace_event::TraceConfig::InitializeFromConfigString(StringPiece config_string)
```

Комментарий исходника

```
Initialize from a config string.
```

<a id="sym-2000225"></a>

## base::trace_event::TraceConfig::InitializeFromStrings

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 338 · prototype

```
void base::trace_event::TraceConfig::InitializeFromStrings(StringPiece category_filter_string,StringPiece trace_options_string)
```

Комментарий исходника

```
Initialize from category filter and trace options strings
```

<a id="sym-2000226"></a>

## base::trace_event::TraceConfig::SetMemoryDumpConfigFromConfigDict

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 341 · prototype

```
void base::trace_event::TraceConfig::SetMemoryDumpConfigFromConfigDict(const Value & memory_dump_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000227"></a>

## base::trace_event::TraceConfig::SetDefaultMemoryDumpConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 342 · prototype

```
void base::trace_event::TraceConfig::SetDefaultMemoryDumpConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000228"></a>

## base::trace_event::TraceConfig::SetHistogramNamesFromConfigList

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 344 · prototype

```
void base::trace_event::TraceConfig::SetHistogramNamesFromConfigList(const Value & histogram_names)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000229"></a>

## base::trace_event::TraceConfig::SetEventFiltersFromConfigList

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 345 · prototype

```
void base::trace_event::TraceConfig::SetEventFiltersFromConfigList(const Value & event_filters)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000230"></a>

## base::trace_event::TraceConfig::ToValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config.h, строка 346 · prototype

```
Value base::trace_event::TraceConfig::ToValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000231"></a>

## base::trace_event::TraceConfigCategoryFilter::TraceConfigCategoryFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 23 · prototype

```
base::trace_event::TraceConfigCategoryFilter::TraceConfigCategoryFilter()
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается TraceConfigCategoryFilter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000232"></a>

## base::trace_event::TraceConfigCategoryFilter::TraceConfigCategoryFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 24 · prototype

```
base::trace_event::TraceConfigCategoryFilter::TraceConfigCategoryFilter(const TraceConfigCategoryFilter & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000233"></a>

## base::trace_event::TraceConfigCategoryFilter::~TraceConfigCategoryFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 25 · prototype

```
base::trace_event::TraceConfigCategoryFilter::~TraceConfigCategoryFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000234"></a>

## base::trace_event::TraceConfigCategoryFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 27 · prototype

```
TraceConfigCategoryFilter & base::trace_event::TraceConfigCategoryFilter::operator =(const TraceConfigCategoryFilter & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000235"></a>

## base::trace_event::TraceConfigCategoryFilter::InitializeFromString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 31 · prototype

```
void base::trace_event::TraceConfigCategoryFilter::InitializeFromString(const StringPiece & category_filter_string)
```

Комментарий исходника

```
Initializes from category filter string. See TraceConfig constructor for
description of how to write category filter string.
```

<a id="sym-2000236"></a>

## base::trace_event::TraceConfigCategoryFilter::InitializeFromConfigDict

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 34 · prototype

```
void base::trace_event::TraceConfigCategoryFilter::InitializeFromConfigDict(const Value & dict)
```

Комментарий исходника

```
Initializes TraceConfigCategoryFilter object from the config dictionary.
```

<a id="sym-2000237"></a>

## base::trace_event::TraceConfigCategoryFilter::Merge

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 37 · prototype

```
void base::trace_event::TraceConfigCategoryFilter::Merge(const TraceConfigCategoryFilter & config)
```

Комментарий исходника

```
Merges this with category filter config.
```

<a id="sym-2000238"></a>

## base::trace_event::TraceConfigCategoryFilter::Clear

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 38 · prototype

```
void base::trace_event::TraceConfigCategoryFilter::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000239"></a>

## base::trace_event::TraceConfigCategoryFilter::IsCategoryGroupEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 43 · prototype

```
bool base::trace_event::TraceConfigCategoryFilter::IsCategoryGroupEnabled(const StringPiece & category_group_name) const
```

Комментарий исходника

```
Returns true if at least one category in the list is enabled by this
trace config. This is used to determine if the category filters are
enabled in the TRACE_* macros.
```

<a id="sym-2000240"></a>

## base::trace_event::TraceConfigCategoryFilter::IsCategoryEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 49 · prototype

```
bool base::trace_event::TraceConfigCategoryFilter::IsCategoryEnabled(const StringPiece & category_name) const
```

Комментарий исходника

```
Returns true if the category is enabled according to this trace config.
This tells whether a category is enabled from the TraceConfig's
perspective. Please refer to IsCategoryGroupEnabled() to determine if a
category is enabled from the tracing runtime's perspective.
```

<a id="sym-2000241"></a>

## base::trace_event::TraceConfigCategoryFilter::ToDict

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 51 · prototype

```
void base::trace_event::TraceConfigCategoryFilter::ToDict(Value::Dict & dict) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000242"></a>

## base::trace_event::TraceConfigCategoryFilter::ToFilterString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 53 · prototype

```
std::string base::trace_event::TraceConfigCategoryFilter::ToFilterString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000243"></a>

## base::trace_event::TraceConfigCategoryFilter::IsCategoryNameAllowed

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 56 · prototype

```
bool base::trace_event::TraceConfigCategoryFilter::IsCategoryNameAllowed(StringPiece str)
```

Комментарий исходника

```
Returns true if category name is a valid string.
```

<a id="sym-2000244"></a>

## base::trace_event::TraceConfigCategoryFilter::included_categories

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 58 · function

```
const StringList & base::trace_event::TraceConfigCategoryFilter::included_categories() const
```

Границы Ctags · строки 58–58

```
58 Возвращает included_categories_
```

<a id="sym-2000245"></a>

## base::trace_event::TraceConfigCategoryFilter::excluded_categories

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 59 · function

```
const StringList & base::trace_event::TraceConfigCategoryFilter::excluded_categories() const
```

Границы Ctags · строки 59–59

```
59 Возвращает excluded_categories_
```

<a id="sym-2000246"></a>

## base::trace_event::TraceConfigCategoryFilter::disabled_categories

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 60 · function

```
const StringList & base::trace_event::TraceConfigCategoryFilter::disabled_categories() const
```

Границы Ctags · строки 60–60

```
60 Возвращает disabled_categories_
```

<a id="sym-2000247"></a>

## base::trace_event::TraceConfigCategoryFilter::SetCategoriesFromIncludedList

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 63 · prototype

```
void base::trace_event::TraceConfigCategoryFilter::SetCategoriesFromIncludedList(const Value & included_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000248"></a>

## base::trace_event::TraceConfigCategoryFilter::SetCategoriesFromExcludedList

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 64 · prototype

```
void base::trace_event::TraceConfigCategoryFilter::SetCategoriesFromExcludedList(const Value & excluded_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000249"></a>

## base::trace_event::TraceConfigCategoryFilter::AddCategoriesToDict

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 66 · prototype

```
void base::trace_event::TraceConfigCategoryFilter::AddCategoriesToDict(const StringList & categories,const char * param,Value::Dict & dict) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000250"></a>

## base::trace_event::TraceConfigCategoryFilter::WriteCategoryFilterString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_category_filter.h, строка 70 · prototype

```
void base::trace_event::TraceConfigCategoryFilter::WriteCategoryFilterString(const StringList & values,std::string * out,bool included) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000251"></a>

## base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_LegacyPeriodicTriggers

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_memory_test_util.h, строка 16 · function

```
std::string base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_LegacyPeriodicTriggers(int light_period,int heavy_period)
```

Возвращает результат StringPrintf с аргументами  "{" "\"enable_argument_filter\":false," "\"enable_package_name_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"memory_dump_config\":{" "\"allowed_dump_modes\":[\"background\",\"light\",\"detailed\"]," "\"heap_profiler_options\":{" "\"breakdown_threshold_bytes\":2048" "}," "\"triggers\":[" "{" "\"mode\":\"light\"," "\"periodic_interval_ms\":%d" "}," "{" "\"mode\":\"detailed\"," "\"periodic_interval_ms\":%d" "}" "]" "}," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory, light_period, heavy_period. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–48

```
18 Возвращает StringPrintf( "{" "\"enable_argument_filter\":false," "\"enable_package_name_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"memory_dump_config\":{" "\"allowed_dump_modes\":[\"background\",\"light\",\"detailed\"]," "\"heap_profiler_options\":{" "\"breakdown_threshold_bytes\":2048" "}," "\"triggers\":[" "{" "\"mode\":\"light\"," "\"periodic_interval_ms\":%d" "}," "{" "\"mode\":\"detailed\"," "\"periodic_interval_ms\":%d" "}" "]" "}," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory, light_period, heavy_period)
```

<a id="sym-2000252"></a>

## base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_PeriodicTriggers

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_memory_test_util.h, строка 50 · function

```
std::string base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_PeriodicTriggers(int light_period,int heavy_period)
```

Возвращает результат StringPrintf с аргументами  "{" "\"enable_argument_filter\":false," "\"enable_package_name_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"memory_dump_config\":{" "\"allowed_dump_modes\":[\"background\",\"light\",\"detailed\"]," "\"heap_profiler_options\":{" "\"breakdown_threshold_bytes\":2048" "}," "\"triggers\":[" "{" "\"min_time_between_dumps_ms\":%d," "\"mode\":\"light\"," "\"type\":\"periodic_interval\"" "}," "{" "\"min_time_between_dumps_ms\":%d," "\"mode\":\"detailed\"," "\"type\":\"periodic_interval\"" "}" "]" "}," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory, light_period, heavy_period. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–84

```
52 Возвращает StringPrintf( "{" "\"enable_argument_filter\":false," "\"enable_package_name_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"memory_dump_config\":{" "\"allowed_dump_modes\":[\"background\",\"light\",\"detailed\"]," "\"heap_profiler_options\":{" "\"breakdown_threshold_bytes\":2048" "}," "\"triggers\":[" "{" "\"min_time_between_dumps_ms\":%d," "\"mode\":\"light\"," "\"type\":\"periodic_interval\"" "}," "{" "\"min_time_between_dumps_ms\":%d," "\"mode\":\"detailed\"," "\"type\":\"periodic_interval\"" "}" "]" "}," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory, light_period, heavy_period)
```

<a id="sym-2000253"></a>

## base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_EmptyTriggers

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_memory_test_util.h, строка 86 · function

```
std::string base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_EmptyTriggers()
```

Возвращает результат StringPrintf с аргументами  "{" "\"enable_argument_filter\":false," "\"enable_package_name_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"memory_dump_config\":{" "\"allowed_dump_modes\":[\"background\",\"light\",\"detailed\"]," "\"triggers\":[" "]" "}," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–106

```
87 Возвращает StringPrintf( "{" "\"enable_argument_filter\":false," "\"enable_package_name_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"memory_dump_config\":{" "\"allowed_dump_modes\":[\"background\",\"light\",\"detailed\"]," "\"triggers\":[" "]" "}," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory)
```

<a id="sym-2000254"></a>

## base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_NoTriggers

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_memory_test_util.h, строка 108 · function

```
std::string base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_NoTriggers()
```

Возвращает результат StringPrintf с аргументами  "{" "\"enable_argument_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–122

```
109 Возвращает StringPrintf( "{" "\"enable_argument_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory)
```

<a id="sym-2000255"></a>

## base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_BackgroundTrigger

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_config_memory_test_util.h, строка 124 · function

```
std::string base::trace_event::TraceConfigMemoryTestUtil::GetTraceConfig_BackgroundTrigger(int period_ms)
```

Возвращает результат StringPrintf с аргументами  "{" "\"enable_argument_filter\":false," "\"enable_package_name_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"memory_dump_config\":{" "\"allowed_dump_modes\":[\"background\"]," "\"triggers\":[" "{" "\"min_time_between_dumps_ms\":%d," "\"mode\":\"background\"," "\"type\":\"periodic_interval\"" "}" "]" "}," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory, period_ms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–149

```
125 Возвращает StringPrintf( "{" "\"enable_argument_filter\":false," "\"enable_package_name_filter\":false," "\"enable_systrace\":false," "\"excluded_categories\":[" "\"*\"" "]," "\"included_categories\":[" "\"%s\"" "]," "\"memory_dump_config\":{" "\"allowed_dump_modes\":[\"background\"]," "\"triggers\":[" "{" "\"min_time_between_dumps_ms\":%d," "\"mode\":\"background\"," "\"type\":\"periodic_interval\"" "}" "]" "}," "\"record_mode\":\"record-until-full\"" "}", MemoryDumpManager::kTraceCategory, period_ms)
```

<a id="sym-2000256"></a>

## base::trace_event::internal::OstreamValueToString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 24 · function

```
std::string base::trace_event::internal::OstreamValueToString(const ValueType & value)
```

AST · строки 24–28

```
25 Объявляет — std::stringstream ss;
26 Операция — ss << value
27 Возвращает ss.str()
```

<a id="sym-2000257"></a>

## base::trace_event::internal::base::NumberToString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 39 · function

```
decltype(,std::string ()) ValueToStringHelper (base::internal::priority_tag<5>,const ValueType & value,std::string) base::trace_event::internal::base::NumberToString(std::declval<const ValueType> ())
```

Возвращает результат base::NumberToString с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–44

```
43 Возвращает base::NumberToString(value)
```

<a id="sym-2000258"></a>

## base::trace_event::internal::ValueToStringHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 50 · function

```
decltype(std::string (std::declval<const ValueType> ().ToString ())) base::trace_event::internal::ValueToStringHelper(base::internal::priority_tag<4>,const ValueType & value,std::string)
```

Возвращает результат value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–54

```
53 Возвращает value.ToString()
```

<a id="sym-2000259"></a>

## base::trace_event::internal::ValueToStringHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 61 · function

```
decltype(std::declval<std::ostream> ().operator<<(std::declval<const ValueType> ()),std::string ()) base::trace_event::internal::ValueToStringHelper(base::internal::priority_tag<3>,const ValueType & value,std::string)
```

Возвращает результат OstreamValueToString с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–65

```
64 Возвращает OstreamValueToString(value)
```

<a id="sym-2000260"></a>

## base::trace_event::internal::ValueToStringHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 72 · function

```
decltype(operator<<(std::declval<std::ostream &> (),std::declval<const ValueType &> ()),std::string ()) base::trace_event::internal::ValueToStringHelper(base::internal::priority_tag<2>,const ValueType & value,std::string)
```

Возвращает результат OstreamValueToString с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–76

```
75 Возвращает OstreamValueToString(value)
```

<a id="sym-2000261"></a>

## base::trace_event::internal::ValueToStringHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 82 · function

```
decltype(std::string (std::declval<const ValueType> ().data ())) base::trace_event::internal::ValueToStringHelper(base::internal::priority_tag<1>,const ValueType & value,std::string)
```

Возвращает результат value.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–86

```
85 Возвращает value.data()
```

<a id="sym-2000262"></a>

## base::trace_event::internal::ValueToStringHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 91 · function

```
std::string base::trace_event::internal::ValueToStringHelper(base::internal::priority_tag<0>,const ValueType &,std::string fallback_value)
```

AST · строки 91–95

```
94 Возвращает fallback_value
```

<a id="sym-2000263"></a>

## base::trace_event::internal::SetTracedValueArgHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 107 · function

```
std::enable_if<std::is_same<T,bool>::value>::type base::trace_event::internal::SetTracedValueArgHelper(base::internal::priority_tag<6>,TracedValue * traced_value,const char * name,const T & value)
```

Передаёт управление traced_value->SetBoolean с аргументами name, value. Сам вызов записан как отдельная инструкция.

AST · строки 107–112

```
111 Вызывает traced_value->SetBoolean(name, value)
```

<a id="sym-2000264"></a>

## base::trace_event::internal::SetTracedValueArgHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 119 · function

```
std::enable_if<std::is_integral<T>::value>::type base::trace_event::internal::SetTracedValueArgHelper(base::internal::priority_tag<5>,TracedValue * traced_value,const char * name,const T & value)
```

AST · строки 119–130

```
124 Если (sizeof(int) < sizeof(value))
126   Вызывает traced_value->SetString(name, base::NumberToString(value))
127 Иначе
128   Вызывает traced_value->SetInteger(name, value)
```

<a id="sym-2000265"></a>

## base::trace_event::internal::SetTracedValueArgHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 135 · function

```
std::enable_if<std::is_floating_point<T>::value>::type base::trace_event::internal::SetTracedValueArgHelper(base::internal::priority_tag<4>,TracedValue * traced_value,const char * name,const T & value)
```

AST · строки 135–140

```
139 Вызывает traced_value->SetDouble(name, static_cast<double>(value))
```

<a id="sym-2000266"></a>

## base::trace_event::internal::SetTracedValueArgHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 145 · function

```
std::enable_if<std::is_same<T,void * >::value>::type base::trace_event::internal::SetTracedValueArgHelper(base::internal::priority_tag<3>,TracedValue * traced_value,const char * name,const T & value)
```

Передаёт управление traced_value->SetPointer с аргументами name, value. Сам вызов записан как отдельная инструкция.

AST · строки 145–150

```
149 Вызывает traced_value->SetPointer(name, value)
```

<a id="sym-2000267"></a>

## base::trace_event::internal::SetTracedValueArgHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 155 · function

```
std::enable_if<std::is_same<T,const char * >::value>::type base::trace_event::internal::SetTracedValueArgHelper(base::internal::priority_tag<2>,TracedValue * traced_value,const char * name,const T & value)
```

Передаёт управление traced_value->SetString с аргументами name, value. Сам вызов записан как отдельная инструкция.

AST · строки 155–160

```
159 Вызывает traced_value->SetString(name, value)
```

<a id="sym-2000268"></a>

## base::trace_event::internal::base::StringPiece

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 165 · function

```
decltype(,void ()) SetTracedValueArgHelper (base::internal::priority_tag<1>,TracedValue * traced_value,const char * name,const T & value) base::trace_event::internal::base::StringPiece(std::declval<const T> ())
```

Передаёт управление traced_value->SetString с аргументами name, value. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 165–171

```
170 Вызывает traced_value->SetString(name, value)
```

<a id="sym-2000269"></a>

## base::trace_event::internal::SetTracedValueArgHelper

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 175 · function

```
void base::trace_event::internal::SetTracedValueArgHelper(base::internal::priority_tag<0>,TracedValue * traced_value,const char * name,const T &)
```

Передаёт управление traced_value->SetString с аргументами name, "<value>". Сам вызов записан как отдельная инструкция.

AST · строки 175–182

```
181 Вызывает traced_value->SetString(name, "<value>")
```

<a id="sym-2000270"></a>

## base::trace_event::ValueToString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 188 · function

```
std::string base::trace_event::ValueToString(const ValueType & value,std::string fallback_value="<value>")
```

AST · строки 188–192

```
190 Возвращает internal::ValueToStringHelper(base::internal::priority_tag<5>(), value, std::move(fallback_value))
```

<a id="sym-2000271"></a>

## base::trace_event::SetTracedValueArg

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 203 · function

```
void base::trace_event::SetTracedValueArg(TracedValue * traced_value,const char * name,const ValueType & value)
```

AST · строки 203–208

```
206 Вызывает internal::SetTracedValueArgHelper(base::internal::priority_tag<6>(), traced_value, name, value)
```

<a id="sym-2000272"></a>

## base::trace_event::SetTracedValueArg

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 213 · function

```
void base::trace_event::SetTracedValueArg(TracedValue * traced_value,const char * name)
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-2000273"></a>

## base::trace_event::SetTracedValueArg

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_conversion_helper.h, строка 222 · function

```
void base::trace_event::SetTracedValueArg(TracedValue * traced_value,const char * name,const ValueType & value,const ValueTypes &...args)
```

AST · строки 222–229

```
226 Вызывает SetTracedValueArg(traced_value, name, value)
228 Вызывает SetTracedValueArg(traced_value, name, args...)
```

<a id="sym-2000274"></a>

## trace_event_internal::TraceID::LocalId::LocalId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 407 · function

```
trace_event_internal::TraceID::LocalId::LocalId(const void * raw_id)
```

AST · строки 407–408

```
408 Инициализирует — : raw_id_(static_cast<uint64_t>(reinterpret_cast<uintptr_t>(raw_id)))
408 Пустое тело функции.
```

<a id="sym-2000275"></a>

## trace_event_internal::TraceID::LocalId::LocalId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 409 · function

```
trace_event_internal::TraceID::LocalId::LocalId(uint64_t raw_id)
```

AST · строки 409–409

```
409 Инициализирует — : raw_id_(raw_id)
409 Пустое тело функции.
```

<a id="sym-2000276"></a>

## trace_event_internal::TraceID::LocalId::raw_id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 410 · function

```
uint64_t trace_event_internal::TraceID::LocalId::raw_id() const
```

AST · строки 410–410

```
410 Возвращает raw_id_
```

<a id="sym-2000277"></a>

## trace_event_internal::TraceID::GlobalId::GlobalId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 419 · function

```
trace_event_internal::TraceID::GlobalId::GlobalId(uint64_t raw_id)
```

AST · строки 419–419

```
419 Инициализирует — : raw_id_(raw_id)
419 Пустое тело функции.
```

<a id="sym-2000278"></a>

## trace_event_internal::TraceID::GlobalId::raw_id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 420 · function

```
uint64_t trace_event_internal::TraceID::GlobalId::raw_id() const
```

AST · строки 420–420

```
420 Возвращает raw_id_
```

<a id="sym-2000279"></a>

## trace_event_internal::TraceID::WithScope::WithScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 428 · function

```
trace_event_internal::TraceID::WithScope::WithScope(const char * scope,uint64_t raw_id)
```

AST · строки 428–429

```
429 Инициализирует — : scope_(scope), raw_id_(raw_id)
429 Пустое тело функции.
```

<a id="sym-2000280"></a>

## trace_event_internal::TraceID::WithScope::WithScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 430 · function

```
trace_event_internal::TraceID::WithScope::WithScope(const char * scope,LocalId local_id)
```

AST · строки 430–433

```
431 Инициализирует — : scope_(scope), raw_id_(local_id.raw_id())
432 Записывает в id_flags_ значение TRACE_EVENT_FLAG_HAS_LOCAL_ID
```

<a id="sym-2000281"></a>

## trace_event_internal::TraceID::WithScope::WithScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 434 · function

```
trace_event_internal::TraceID::WithScope::WithScope(const char * scope,GlobalId global_id)
```

AST · строки 434–437

```
435 Инициализирует — : scope_(scope), raw_id_(global_id.raw_id())
436 Записывает в id_flags_ значение TRACE_EVENT_FLAG_HAS_GLOBAL_ID
```

<a id="sym-2000282"></a>

## trace_event_internal::TraceID::WithScope::raw_id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 438 · function

```
uint64_t trace_event_internal::TraceID::WithScope::raw_id() const
```

AST · строки 438–438

```
438 Возвращает raw_id_
```

<a id="sym-2000283"></a>

## trace_event_internal::TraceID::WithScope::scope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 439 · function

```
const char * trace_event_internal::TraceID::WithScope::scope() const
```

AST · строки 439–439

```
439 Возвращает scope_
```

<a id="sym-2000284"></a>

## trace_event_internal::TraceID::WithScope::id_flags

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 440 · function

```
unsigned int trace_event_internal::TraceID::WithScope::id_flags() const
```

AST · строки 440–440

```
440 Возвращает id_flags_
```

<a id="sym-2000285"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 448 · function

```
trace_event_internal::TraceID::TraceID(const void * raw_id)
```

AST · строки 448–451

```
449 Инициализирует — : raw_id_(static_cast<uint64_t>(reinterpret_cast<uintptr_t>(raw_id)))
450 Записывает в id_flags_ значение TRACE_EVENT_FLAG_HAS_LOCAL_ID
```

<a id="sym-2000286"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 452 · function

```
trace_event_internal::TraceID::TraceID(unsigned long long raw_id)
```

AST · строки 452–453

```
453 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
453 Пустое тело функции.
```

<a id="sym-2000287"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 454 · function

```
trace_event_internal::TraceID::TraceID(unsigned long raw_id)
```

AST · строки 454–455

```
455 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
455 Пустое тело функции.
```

<a id="sym-2000288"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 456 · function

```
trace_event_internal::TraceID::TraceID(unsigned int raw_id)
```

AST · строки 456–457

```
457 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
457 Пустое тело функции.
```

<a id="sym-2000289"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 458 · function

```
trace_event_internal::TraceID::TraceID(unsigned short raw_id)
```

AST · строки 458–459

```
459 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
459 Пустое тело функции.
```

<a id="sym-2000290"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 460 · function

```
trace_event_internal::TraceID::TraceID(unsigned char raw_id)
```

AST · строки 460–461

```
461 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
461 Пустое тело функции.
```

<a id="sym-2000291"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 462 · function

```
trace_event_internal::TraceID::TraceID(long long raw_id)
```

AST · строки 462–462

```
462 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
462 Пустое тело функции.
```

<a id="sym-2000292"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 463 · function

```
trace_event_internal::TraceID::TraceID(long raw_id)
```

AST · строки 463–463

```
463 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
463 Пустое тело функции.
```

<a id="sym-2000293"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 464 · function

```
trace_event_internal::TraceID::TraceID(int raw_id)
```

AST · строки 464–464

```
464 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
464 Пустое тело функции.
```

<a id="sym-2000294"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 465 · function

```
trace_event_internal::TraceID::TraceID(short raw_id)
```

AST · строки 465–465

```
465 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
465 Пустое тело функции.
```

<a id="sym-2000295"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 466 · function

```
trace_event_internal::TraceID::TraceID(signed char raw_id)
```

AST · строки 466–467

```
467 Инициализирует — : raw_id_(static_cast<uint64_t>(raw_id))
467 Пустое тело функции.
```

<a id="sym-2000296"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 468 · function

```
trace_event_internal::TraceID::TraceID(LocalId raw_id)
```

AST · строки 468–470

```
468 Инициализирует — : raw_id_(raw_id.raw_id())
469 Записывает в id_flags_ значение TRACE_EVENT_FLAG_HAS_LOCAL_ID
```

<a id="sym-2000297"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 471 · function

```
trace_event_internal::TraceID::TraceID(GlobalId raw_id)
```

AST · строки 471–473

```
471 Инициализирует — : raw_id_(raw_id.raw_id())
472 Записывает в id_flags_ значение TRACE_EVENT_FLAG_HAS_GLOBAL_ID
```

<a id="sym-2000298"></a>

## trace_event_internal::TraceID::TraceID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 474 · function

```
trace_event_internal::TraceID::TraceID(WithScope scoped_id)
```

AST · строки 474–477

```
475 Инициализирует — : scope_(scoped_id.scope()), raw_id_(scoped_id.raw_id()), id_flags_(scoped_id.id_flags())
477 Пустое тело функции.
```

<a id="sym-2000299"></a>

## trace_event_internal::TraceID::raw_id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 479 · function

```
uint64_t trace_event_internal::TraceID::raw_id() const
```

AST · строки 479–479

```
479 Возвращает raw_id_
```

<a id="sym-2000300"></a>

## trace_event_internal::TraceID::scope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 480 · function

```
const char * trace_event_internal::TraceID::scope() const
```

AST · строки 480–480

```
480 Возвращает scope_
```

<a id="sym-2000301"></a>

## trace_event_internal::TraceID::id_flags

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 481 · function

```
unsigned int trace_event_internal::TraceID::id_flags() const
```

AST · строки 481–481

```
481 Возвращает id_flags_
```

<a id="sym-2000302"></a>

## trace_event_internal::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 495 · prototype

```
base::trace_event::TraceEventHandle BASE_EXPORT trace_event_internal::AddTraceEvent(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,base::trace_event::TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000303"></a>

## trace_event_internal::AddTraceEventWithBindId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 504 · prototype

```
base::trace_event::TraceEventHandle BASE_EXPORT trace_event_internal::AddTraceEventWithBindId(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,uint64_t bind_id,base::trace_event::TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000304"></a>

## trace_event_internal::AddTraceEventWithProcessId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 514 · prototype

```
base::trace_event::TraceEventHandle BASE_EXPORT trace_event_internal::AddTraceEventWithProcessId(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,base::ProcessId process_id,base::trace_event::TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000305"></a>

## trace_event_internal::AddTraceEventWithThreadIdAndTimestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 524 · prototype

```
base::trace_event::TraceEventHandle BASE_EXPORT trace_event_internal::AddTraceEventWithThreadIdAndTimestamp(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,base::PlatformThreadId thread_id,const base::TimeTicks & timestamp,base::trace_event::TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 656](symbols-2001.md#sym-2000315) · [строка 673](symbols-2001.md#sym-2000316) · [строка 692](symbols-2001.md#sym-2000317)

<a id="sym-2000306"></a>

## trace_event_internal::AddTraceEventWithThreadIdAndTimestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 536 · prototype

```
base::trace_event::TraceEventHandle BASE_EXPORT trace_event_internal::AddTraceEventWithThreadIdAndTimestamp(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,uint64_t bind_id,base::PlatformThreadId thread_id,const base::TimeTicks & timestamp,base::trace_event::TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 656](symbols-2001.md#sym-2000315) · [строка 673](symbols-2001.md#sym-2000316) · [строка 692](symbols-2001.md#sym-2000317)

<a id="sym-2000307"></a>

## trace_event_internal::AddTraceEventWithThreadIdAndTimestamps

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 549 · prototype

```
base::trace_event::TraceEventHandle BASE_EXPORT trace_event_internal::AddTraceEventWithThreadIdAndTimestamps(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,base::PlatformThreadId thread_id,const base::TimeTicks & timestamp,const base::ThreadTicks & thread_timestamp,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000308"></a>

## trace_event_internal::AddMetadataEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 560 · prototype

```
void BASE_EXPORT trace_event_internal::AddMetadataEvent(const unsigned char * category_group_enabled,const char * name,base::trace_event::TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000309"></a>

## trace_event_internal::GetNumTracesRecorded

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 565 · prototype

```
int BASE_EXPORT trace_event_internal::GetNumTracesRecorded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000310"></a>

## trace_event_internal::UpdateTraceEventDuration

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 568 · prototype

```
void BASE_EXPORT trace_event_internal::UpdateTraceEventDuration(const unsigned char * category_group_enabled,const char * name,base::trace_event::TraceEventHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000311"></a>

## trace_event_internal::UpdateTraceEventDurationExplicit

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 573 · prototype

```
void BASE_EXPORT trace_event_internal::UpdateTraceEventDurationExplicit(const unsigned char * category_group_enabled,const char * name,base::trace_event::TraceEventHandle handle,base::PlatformThreadId thread_id,bool explicit_timestamps,const base::TimeTicks & now,const base::ThreadTicks & thread_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000312"></a>

## trace_event_internal::AddTraceEventWithThreadIdAndTimestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 589 · function

```
base::trace_event::TraceEventHandle trace_event_internal::AddTraceEventWithThreadIdAndTimestamp(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,base::PlatformThreadId thread_id,const base::TimeTicks & timestamp,unsigned int flags,uint64_t bind_id,const char * arg1_name,ARG1_TYPE && arg1_val)
```

AST · строки 589–606

```
601 Объявляет — base::trace_event::TraceArguments args(arg1_name, std::forward<ARG1_TYPE>(arg1_val));
603 Возвращает TRACE_EVENT_API_ADD_TRACE_EVENT_WITH_THREAD_ID_AND_TIMESTAMP( phase, category_group_enabled, name, scope, id, bind_id, thread_id, timestamp, &args, flags)
```

<a id="sym-2000313"></a>

## trace_event_internal::AddTraceEventWithThreadIdAndTimestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 610 · function

```
base::trace_event::TraceEventHandle trace_event_internal::AddTraceEventWithThreadIdAndTimestamp(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,base::PlatformThreadId thread_id,const base::TimeTicks & timestamp,unsigned int flags,uint64_t bind_id,const char * arg1_name,ARG1_TYPE && arg1_val,const char * arg2_name,ARG2_TYPE && arg2_val)
```

AST · строки 610–630

```
624 Объявляет — base::trace_event::TraceArguments args( arg1_name, std::forward<ARG1_TYPE>(arg1_val), arg2_name, std::forward<ARG2_TYPE>(arg2_val));
627 Возвращает TRACE_EVENT_API_ADD_TRACE_EVENT_WITH_THREAD_ID_AND_TIMESTAMP( phase, category_group_enabled, name, scope, id, bind_id, thread_id, timestamp, &args, flags)
```

<a id="sym-2000314"></a>

## trace_event_internal::AddTraceEventWithThreadIdAndTimestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 633 · function

```
base::trace_event::TraceEventHandle trace_event_internal::AddTraceEventWithThreadIdAndTimestamp(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,base::PlatformThreadId thread_id,const base::TimeTicks & timestamp,unsigned int flags,uint64_t bind_id)
```

Возвращает результат TRACE_EVENT_API_ADD_TRACE_EVENT_WITH_THREAD_ID_AND_TIMESTAMP с аргументами  phase, category_group_enabled, name, scope, id, bind_id, thread_id, timestamp, nullptr, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–646

```
643 Возвращает TRACE_EVENT_API_ADD_TRACE_EVENT_WITH_THREAD_ID_AND_TIMESTAMP( phase, category_group_enabled, name, scope, id, bind_id, thread_id, timestamp, nullptr, flags)
```

<a id="sym-2000315"></a>

## trace_event_internal::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 648 · function

```
base::trace_event::TraceEventHandle trace_event_internal::AddTraceEvent(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,unsigned int flags,uint64_t bind_id)
```

AST · строки 648–660

```
656 Возвращает AddTraceEventWithThreadIdAndTimestamp( phase, category_group_enabled, name, scope, id, TRACE_EVENT_API_CURRENT_THREAD_ID, TRACE_TIME_TICKS_NOW(), flags, bind_id)
```

<a id="sym-2000316"></a>

## trace_event_internal::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 663 · function

```
base::trace_event::TraceEventHandle trace_event_internal::AddTraceEvent(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,unsigned int flags,uint64_t bind_id,const char * arg1_name,ARG1_TYPE && arg1_val)
```

AST · строки 663–677

```
673 Возвращает AddTraceEventWithThreadIdAndTimestamp( phase, category_group_enabled, name, scope, id, TRACE_EVENT_API_CURRENT_THREAD_ID, TRACE_TIME_TICKS_NOW(), flags, bind_id, arg1_name, std::forward<ARG1_TYPE>(arg1_val))
```

<a id="sym-2000317"></a>

## trace_event_internal::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 680 · function

```
base::trace_event::TraceEventHandle trace_event_internal::AddTraceEvent(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,unsigned int flags,uint64_t bind_id,const char * arg1_name,ARG1_TYPE && arg1_val,const char * arg2_name,ARG2_TYPE && arg2_val)
```

AST · строки 680–697

```
692 Возвращает AddTraceEventWithThreadIdAndTimestamp( phase, category_group_enabled, name, scope, id, TRACE_EVENT_API_CURRENT_THREAD_ID, TRACE_TIME_TICKS_NOW(), flags, bind_id, arg1_name, std::forward<ARG1_TYPE>(arg1_val), arg2_name, std::forward<ARG2_TYPE>(arg2_val))
```

<a id="sym-2000318"></a>

## trace_event_internal::AddMetadataEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 700 · function

```
void trace_event_internal::AddMetadataEvent(const unsigned char * category_group_enabled,const char * event_name,const char * arg_name,ARG1_TYPE && arg_val)
```

AST · строки 700–708

```
704 Объявляет — base::trace_event::TraceArguments args(arg_name, std::forward<ARG1_TYPE>(arg_val));
706 Вызывает trace_event_internal::AddMetadataEvent(category_group_enabled, event_name, &args, TRACE_EVENT_FLAG_NONE)
```

<a id="sym-2000319"></a>

## trace_event_internal::ScopedTracer::ScopedTracer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 715 · prototype

```
trace_event_internal::ScopedTracer::ScopedTracer()
```

Явное объявление · строки 715–715

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000320"></a>

## trace_event_internal::ScopedTracer::~ScopedTracer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 717 · function

```
trace_event_internal::ScopedTracer::~ScopedTracer()
```

AST · строки 717–722

```
718 Если (category_group_enabled_ && *category_group_enabled_)
719   Вызывает TRACE_EVENT_API_UPDATE_TRACE_EVENT_DURATION(category_group_enabled_, name_, event_handle_)
```

<a id="sym-2000321"></a>

## trace_event_internal::ScopedTracer::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 724 · function

```
void trace_event_internal::ScopedTracer::Initialize(const unsigned char * category_group_enabled,const char * name,base::trace_event::TraceEventHandle event_handle)
```

AST · строки 724–730

```
727 Записывает в category_group_enabled_ значение category_group_enabled
728 Записывает в name_ значение name
729 Записывает в event_handle_ значение event_handle
```

<a id="sym-2000322"></a>

## trace_event_internal::ScopedTraceBinaryEfficient::ScopedTraceBinaryEfficient

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 744 · prototype

```
trace_event_internal::ScopedTraceBinaryEfficient::ScopedTraceBinaryEfficient(const char * category_group,const char * name)
```

Вхождение вызова · строки 744–744

```
744 В теле другой функции вызывается ScopedTraceBinaryEfficient(const char* category_group, const char* name). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000323"></a>

## trace_event_internal::ScopedTraceBinaryEfficient::~ScopedTraceBinaryEfficient

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 745 · prototype

```
trace_event_internal::ScopedTraceBinaryEfficient::~ScopedTraceBinaryEfficient()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000324"></a>

## base::trace_event::TraceScopedTrackableObject::TraceScopedTrackableObject

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 772 · function

```
base::trace_event::TraceScopedTrackableObject::TraceScopedTrackableObject(const char * name,IDType id)
```

AST · строки 772–775

```
773 Инициализирует — : name_(name), id_(id)
774 Вызывает TRACE_EVENT_OBJECT_CREATED_WITH_ID(category, name_, id_)
```

<a id="sym-2000325"></a>

## base::trace_event::TraceScopedTrackableObject::TraceScopedTrackableObject

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 776 · prototype

```
base::trace_event::TraceScopedTrackableObject::TraceScopedTrackableObject(const TraceScopedTrackableObject &)
```

Явное объявление · строки 776–776

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000326"></a>

## base::trace_event::TraceScopedTrackableObject::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 777 · prototype

```
TraceScopedTrackableObject & base::trace_event::TraceScopedTrackableObject::operator =(const TraceScopedTrackableObject &)
```

Явное объявление · строки 777–777

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000327"></a>

## base::trace_event::TraceScopedTrackableObject::snapshot

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 780 · function

```
void base::trace_event::TraceScopedTrackableObject::snapshot(ArgType snapshot)
```

Передаёт управление TRACE_EVENT_OBJECT_SNAPSHOT_WITH_ID с аргументами category, name_, id_, snapshot. Сам вызов записан как отдельная инструкция.

AST · строки 780–782

```
781 Вызывает TRACE_EVENT_OBJECT_SNAPSHOT_WITH_ID(category, name_, id_, snapshot)
```

<a id="sym-2000328"></a>

## base::trace_event::TraceScopedTrackableObject::~TraceScopedTrackableObject

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event.h, строка 784 · function

```
base::trace_event::TraceScopedTrackableObject::~TraceScopedTrackableObject()
```

Передаёт управление TRACE_EVENT_OBJECT_DELETED_WITH_ID с аргументами category, name_, id_. Сам вызов записан как отдельная инструкция.

AST · строки 784–786

```
785 Вызывает TRACE_EVENT_OBJECT_DELETED_WITH_ID(category, name_, id_)
```

<a id="sym-2000329"></a>

## base::trace_event::TraceEventETWExport::TraceEventETWExport

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 29 · prototype

```
base::trace_event::TraceEventETWExport::TraceEventETWExport(const TraceEventETWExport &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000330"></a>

## base::trace_event::TraceEventETWExport::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 30 · prototype

```
TraceEventETWExport & base::trace_event::TraceEventETWExport::operator =(const TraceEventETWExport &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000331"></a>

## base::trace_event::TraceEventETWExport::~TraceEventETWExport

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 31 · prototype

```
base::trace_event::TraceEventETWExport::~TraceEventETWExport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000332"></a>

## base::trace_event::TraceEventETWExport::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 35 · prototype

```
TraceEventETWExport * base::trace_event::TraceEventETWExport::GetInstance()
```

Комментарий исходника

```
Retrieves the singleton.
Note that this may return NULL post-AtExit processing.
```

<a id="sym-2000333"></a>

## base::trace_event::TraceEventETWExport::GetInstanceIfExists

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 41 · prototype

```
TraceEventETWExport * base::trace_event::TraceEventETWExport::GetInstanceIfExists()
```

Комментарий исходника

```
Retrieves the singleton iff it was previously instantiated by a
GetInstance() call. Avoids creating the instance only to check that it
wasn't disabled. Note that, like GetInstance(), this may also return NULL
post-AtExit processing.
```

<a id="sym-2000334"></a>

## base::trace_event::TraceEventETWExport::EnableETWExport

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 45 · prototype

```
void base::trace_event::TraceEventETWExport::EnableETWExport()
```

Комментарий исходника

```
Enables exporting of events to ETW. If tracing is disabled for the Chrome
provider, AddEvent and AddCustomEvent will simply return when called.
```

<a id="sym-2000335"></a>

## base::trace_event::TraceEventETWExport::AddEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 49 · prototype

```
void base::trace_event::TraceEventETWExport::AddEvent(char phase,const unsigned char * category_group_enabled,const char * name,unsigned long long id,const TraceArguments * args)
```

Комментарий исходника

```
Exports an event to ETW. This is mainly used in
TraceLog::AddTraceEventWithThreadIdAndTimestamp to export internal events.
```

<a id="sym-2000336"></a>

## base::trace_event::TraceEventETWExport::AddCompleteEndEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 56 · prototype

```
void base::trace_event::TraceEventETWExport::AddCompleteEndEvent(const unsigned char * category_group_enabled,const char * name)
```

Комментарий исходника

```
Exports an ETW event that marks the end of a complete event.
```

<a id="sym-2000337"></a>

## base::trace_event::TraceEventETWExport::IsCategoryGroupEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 60 · prototype

```
bool base::trace_event::TraceEventETWExport::IsCategoryGroupEnabled(StringPiece category_group_name)
```

Комментарий исходника

```
Returns true if any category in the group is enabled.
```

<a id="sym-2000338"></a>

## base::trace_event::TraceEventETWExport::OnETWEnableUpdate

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 64 · prototype

```
void base::trace_event::TraceEventETWExport::OnETWEnableUpdate()
```

Комментарий исходника

```
Called from the ETW EnableCallback when the state of the provider or
keywords has changed.
```

<a id="sym-2000339"></a>

## base::trace_event::TraceEventETWExport::TraceEventETWExport

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 69 · prototype

```
base::trace_event::TraceEventETWExport::TraceEventETWExport()
```

Вхождение вызова · строки 69–69

```
69 В теле другой функции вызывается TraceEventETWExport(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000340"></a>

## base::trace_event::TraceEventETWExport::UpdateEnabledCategories

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 73 · prototype

```
bool base::trace_event::TraceEventETWExport::UpdateEnabledCategories()
```

Комментарий исходника

```
Updates the list of enabled categories by consulting the ETW keyword.
Returns true if there was a change, false otherwise.
```

<a id="sym-2000341"></a>

## base::trace_event::TraceEventETWExport::CategoryGroupToKeyword

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 75 · prototype

```
uint64_t base::trace_event::TraceEventETWExport::CategoryGroupToKeyword(const uint8_t * category_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000342"></a>

## base::trace_event::TraceEventETWExport::IsCategoryEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_etw_export_win.h, строка 78 · prototype

```
bool base::trace_event::TraceEventETWExport::IsCategoryEnabled(StringPiece category_name) const
```

Комментарий исходника

```
Returns true if the category is enabled.
```

<a id="sym-2000343"></a>

## base::trace_event::TraceEventFilter::TraceEventFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter.h, строка 29 · prototype

```
base::trace_event::TraceEventFilter::TraceEventFilter()
```

Вхождение вызова · строки 29–29

```
29 В теле другой функции вызывается TraceEventFilter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000344"></a>

## base::trace_event::TraceEventFilter::TraceEventFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter.h, строка 31 · prototype

```
base::trace_event::TraceEventFilter::TraceEventFilter(const TraceEventFilter &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000345"></a>

## base::trace_event::TraceEventFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter.h, строка 32 · prototype

```
TraceEventFilter & base::trace_event::TraceEventFilter::operator =(const TraceEventFilter &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000346"></a>

## base::trace_event::TraceEventFilter::~TraceEventFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter.h, строка 34 · prototype

```
base::trace_event::TraceEventFilter::~TraceEventFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000347"></a>

## base::trace_event::TraceEventFilter::FilterTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter.h, строка 39 · prototype

```
bool base::trace_event::TraceEventFilter::FilterTraceEvent(const TraceEvent & trace_event) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000348"></a>

## base::trace_event::TraceEventFilter::EndEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter.h, строка 42 · prototype

```
void base::trace_event::TraceEventFilter::EndEvent(const char * category_name,const char * event_name) const
```

Комментарий исходника

```
Notifies the end of a duration event when the RAII macro goes out of scope.
```

<a id="sym-2000349"></a>

## base::trace_event::TestEventFilter::HitsCounter::HitsCounter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 19 · prototype

```
base::trace_event::TestEventFilter::HitsCounter::HitsCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000350"></a>

## base::trace_event::TestEventFilter::HitsCounter::~HitsCounter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 20 · prototype

```
base::trace_event::TestEventFilter::HitsCounter::~HitsCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000351"></a>

## base::trace_event::TestEventFilter::HitsCounter::Reset

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 21 · prototype

```
void base::trace_event::TestEventFilter::HitsCounter::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000352"></a>

## base::trace_event::TestEventFilter::Factory

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 29 · prototype

```
std::unique_ptr<TraceEventFilter> base::trace_event::TestEventFilter::Factory(const std::string & predicate_name)
```

Комментарий исходника

```
Factory method for TraceLog::SetFilterFactoryForTesting().
```

<a id="sym-2000353"></a>

## base::trace_event::TestEventFilter::TestEventFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 32 · prototype

```
base::trace_event::TestEventFilter::TestEventFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000354"></a>

## base::trace_event::TestEventFilter::TestEventFilter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 33 · prototype

```
base::trace_event::TestEventFilter::TestEventFilter(const TestEventFilter &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000355"></a>

## base::trace_event::TestEventFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 34 · prototype

```
TestEventFilter & base::trace_event::TestEventFilter::operator =(const TestEventFilter &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000356"></a>

## base::trace_event::TestEventFilter::FilterTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 38 · prototype

```
bool base::trace_event::TestEventFilter::FilterTraceEvent(const TraceEvent & trace_event) const
```

Комментарий исходника

```
TraceEventFilter implementation.
```

<a id="sym-2000357"></a>

## base::trace_event::TestEventFilter::EndEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 39 · prototype

```
void base::trace_event::TestEventFilter::EndEvent(const char * category_name,const char * name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000358"></a>

## base::trace_event::TestEventFilter::set_filter_return_value

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_filter_test_utils.h, строка 41 · function

```
void base::trace_event::TestEventFilter::set_filter_return_value(bool value)
```

Выполняет присваивание filter_return_value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–43

```
42 Записывает в filter_return_value_ значение value
```

<a id="sym-2000359"></a>

## base::trace_event::TraceEvent::TraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 53 · prototype

```
base::trace_event::TraceEvent::TraceEvent()
```

Вхождение вызова · строки 53–53

```
53 В теле другой функции вызывается TraceEvent(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000360"></a>

## base::trace_event::TraceEvent::TraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 55 · prototype

```
base::trace_event::TraceEvent::TraceEvent(PlatformThreadId thread_id,TimeTicks timestamp,ThreadTicks thread_timestamp,char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,unsigned long long id,unsigned long long bind_id,TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000361"></a>

## base::trace_event::TraceEvent::TraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 67 · prototype

```
base::trace_event::TraceEvent::TraceEvent(const TraceEvent &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000362"></a>

## base::trace_event::TraceEvent::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 68 · prototype

```
TraceEvent & base::trace_event::TraceEvent::operator =(const TraceEvent &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000363"></a>

## base::trace_event::TraceEvent::~TraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 69 · prototype

```
base::trace_event::TraceEvent::~TraceEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000364"></a>

## base::trace_event::TraceEvent::TraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 72 · prototype

```
base::trace_event::TraceEvent::TraceEvent(TraceEvent &&)
```

Комментарий исходника

```
Allow move operations.
```

<a id="sym-2000365"></a>

## base::trace_event::TraceEvent::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 73 · prototype

```
TraceEvent & base::trace_event::TraceEvent::operator =(TraceEvent &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000366"></a>

## base::trace_event::TraceEvent::Reset

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 76 · prototype

```
void base::trace_event::TraceEvent::Reset()
```

Комментарий исходника

```
Reset instance to empty state.
```

<a id="sym-2000367"></a>

## base::trace_event::TraceEvent::Reset

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 85 · prototype

```
void base::trace_event::TraceEvent::Reset(PlatformThreadId thread_id,TimeTicks timestamp,ThreadTicks thread_timestamp,char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,unsigned long long id,unsigned long long bind_id,TraceArguments * args,unsigned int flags)
```

Комментарий исходника

```
Reset instance to new state. This is equivalent but slightly more
efficient than doing a move assignment, since it avoids creating
temporary copies. I.e. compare these two statements:

event = TraceEvent(thread_id, ....);  // Create and destroy temporary.
event.Reset(thread_id, ...);  // Direct re-initialization.
```

<a id="sym-2000368"></a>

## base::trace_event::TraceEvent::UpdateDuration

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 97 · prototype

```
void base::trace_event::TraceEvent::UpdateDuration(const TimeTicks & now,const ThreadTicks & thread_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000369"></a>

## base::trace_event::TraceEvent::EstimateTraceMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 99 · prototype

```
void base::trace_event::TraceEvent::EstimateTraceMemoryOverhead(TraceEventMemoryOverhead * overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000370"></a>

## base::trace_event::TraceEvent::AppendAsJSON

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 102 · prototype

```
void base::trace_event::TraceEvent::AppendAsJSON(std::string * out,const ArgumentFilterPredicate & argument_filter_predicate) const
```

Комментарий исходника

```
Serialize event data to JSON
```

<a id="sym-2000371"></a>

## base::trace_event::TraceEvent::AppendPrettyPrinted

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 105 · prototype

```
void base::trace_event::TraceEvent::AppendPrettyPrinted(std::ostringstream * out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000372"></a>

## base::trace_event::TraceEvent::timestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 107 · function

```
TimeTicks base::trace_event::TraceEvent::timestamp() const
```

AST · строки 107–107

```
107 Возвращает timestamp_
```

<a id="sym-2000373"></a>

## base::trace_event::TraceEvent::thread_timestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 108 · function

```
ThreadTicks base::trace_event::TraceEvent::thread_timestamp() const
```

AST · строки 108–108

```
108 Возвращает thread_timestamp_
```

<a id="sym-2000374"></a>

## base::trace_event::TraceEvent::phase

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 109 · function

```
char base::trace_event::TraceEvent::phase() const
```

AST · строки 109–109

```
109 Возвращает phase_
```

<a id="sym-2000375"></a>

## base::trace_event::TraceEvent::thread_id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 110 · function

```
PlatformThreadId base::trace_event::TraceEvent::thread_id() const
```

AST · строки 110–110

```
110 Возвращает thread_id_
```

<a id="sym-2000376"></a>

## base::trace_event::TraceEvent::process_id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 111 · function

```
ProcessId base::trace_event::TraceEvent::process_id() const
```

AST · строки 111–111

```
111 Возвращает process_id_
```

<a id="sym-2000377"></a>

## base::trace_event::TraceEvent::duration

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 112 · function

```
TimeDelta base::trace_event::TraceEvent::duration() const
```

AST · строки 112–112

```
112 Возвращает duration_
```

<a id="sym-2000378"></a>

## base::trace_event::TraceEvent::thread_duration

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 113 · function

```
TimeDelta base::trace_event::TraceEvent::thread_duration() const
```

AST · строки 113–113

```
113 Возвращает thread_duration_
```

<a id="sym-2000379"></a>

## base::trace_event::TraceEvent::scope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 114 · function

```
const char * base::trace_event::TraceEvent::scope() const
```

AST · строки 114–114

```
114 Возвращает scope_
```

<a id="sym-2000380"></a>

## base::trace_event::TraceEvent::id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 115 · function

```
unsigned long long base::trace_event::TraceEvent::id() const
```

AST · строки 115–115

```
115 Возвращает id_
```

<a id="sym-2000381"></a>

## base::trace_event::TraceEvent::flags

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 116 · function

```
unsigned int base::trace_event::TraceEvent::flags() const
```

AST · строки 116–116

```
116 Возвращает flags_
```

<a id="sym-2000382"></a>

## base::trace_event::TraceEvent::bind_id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 117 · function

```
unsigned long long base::trace_event::TraceEvent::bind_id() const
```

AST · строки 117–117

```
117 Возвращает bind_id_
```

<a id="sym-2000383"></a>

## base::trace_event::TraceEvent::parameter_copy_storage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 120 · function

```
const StringStorage & base::trace_event::TraceEvent::parameter_copy_storage() const
```

Границы Ctags · строки 120–122

```
121 Возвращает parameter_copy_storage_
```

<a id="sym-2000384"></a>

## base::trace_event::TraceEvent::category_group_enabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 124 · function

```
const unsigned char * base::trace_event::TraceEvent::category_group_enabled() const
```

AST · строки 124–126

```
125 Возвращает category_group_enabled_
```

<a id="sym-2000385"></a>

## base::trace_event::TraceEvent::name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 128 · function

```
const char * base::trace_event::TraceEvent::name() const
```

AST · строки 128–128

```
128 Возвращает name_
```

<a id="sym-2000386"></a>

## base::trace_event::TraceEvent::arg_size

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 130 · function

```
size_t base::trace_event::TraceEvent::arg_size() const
```

Возвращает результат args_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает args_.size()
```

<a id="sym-2000387"></a>

## base::trace_event::TraceEvent::arg_type

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 131 · function

```
unsigned char base::trace_event::TraceEvent::arg_type(size_t index) const
```

AST · строки 131–131

```
131 Возвращает args_.types()[index]
```

<a id="sym-2000388"></a>

## base::trace_event::TraceEvent::arg_name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 132 · function

```
const char * base::trace_event::TraceEvent::arg_name(size_t index) const
```

AST · строки 132–132

```
132 Возвращает args_.names()[index]
```

<a id="sym-2000389"></a>

## base::trace_event::TraceEvent::arg_value

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 133 · function

```
const TraceValue & base::trace_event::TraceEvent::arg_value(size_t index) const
```

Границы Ctags · строки 133–135

```
134 Возвращает args_.values()[index]
```

<a id="sym-2000390"></a>

## base::trace_event::TraceEvent::arg_convertible_value

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 137 · function

```
ConvertableToTraceFormat * base::trace_event::TraceEvent::arg_convertible_value(size_t index)
```

AST · строки 137–141

```
138 Возвращает (arg_type(index) == TRACE_VALUE_TYPE_CONVERTABLE) ? arg_value(index).as_convertable : nullptr
```

<a id="sym-2000391"></a>

## base::trace_event::TraceEvent::SendToATrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 144 · prototype

```
void base::trace_event::TraceEvent::SendToATrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000392"></a>

## base::trace_event::TraceEvent::InitArgs

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_impl.h, строка 148 · prototype

```
void base::trace_event::TraceEvent::InitArgs(TraceArguments * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000393"></a>

## base::trace_event::TraceEventMemoryOverhead::TraceEventMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 45 · prototype

```
base::trace_event::TraceEventMemoryOverhead::TraceEventMemoryOverhead()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000394"></a>

## base::trace_event::TraceEventMemoryOverhead::TraceEventMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 46 · prototype

```
base::trace_event::TraceEventMemoryOverhead::TraceEventMemoryOverhead(const TraceEventMemoryOverhead &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000395"></a>

## base::trace_event::TraceEventMemoryOverhead::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 47 · prototype

```
TraceEventMemoryOverhead & base::trace_event::TraceEventMemoryOverhead::operator =(const TraceEventMemoryOverhead &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000396"></a>

## base::trace_event::TraceEventMemoryOverhead::~TraceEventMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 48 · prototype

```
base::trace_event::TraceEventMemoryOverhead::~TraceEventMemoryOverhead()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000397"></a>

## base::trace_event::TraceEventMemoryOverhead::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 52 · prototype

```
void base::trace_event::TraceEventMemoryOverhead::Add(ObjectType object_type,size_t allocated_size_in_bytes,size_t resident_size_in_bytes)
```

Комментарий исходника

```
Use this method to account the overhead of an object for which an estimate
is known for both the allocated and resident memory.
```

<a id="sym-2000398"></a>

## base::trace_event::TraceEventMemoryOverhead::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 58 · prototype

```
void base::trace_event::TraceEventMemoryOverhead::Add(ObjectType object_type,size_t allocated_size_in_bytes)
```

Комментарий исходника

```
Similar to Add() above, but assumes that
|resident_size_in_bytes| == |allocated_size_in_bytes|.
```

<a id="sym-2000399"></a>

## base::trace_event::TraceEventMemoryOverhead::AddString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 61 · prototype

```
void base::trace_event::TraceEventMemoryOverhead::AddString(const std::string & str)
```

Комментарий исходника

```
Specialized profiling functions for commonly used object types.
```

<a id="sym-2000400"></a>

## base::trace_event::TraceEventMemoryOverhead::AddValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 62 · prototype

```
void base::trace_event::TraceEventMemoryOverhead::AddValue(const Value & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000401"></a>

## base::trace_event::TraceEventMemoryOverhead::AddRefCountedString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 63 · prototype

```
void base::trace_event::TraceEventMemoryOverhead::AddRefCountedString(const RefCountedString & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000402"></a>

## base::trace_event::TraceEventMemoryOverhead::AddSelf

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 67 · prototype

```
void base::trace_event::TraceEventMemoryOverhead::AddSelf()
```

Комментарий исходника

```
Call this after all the Add* methods above to account the memory used by
this TraceEventMemoryOverhead instance itself.
```

<a id="sym-2000403"></a>

## base::trace_event::TraceEventMemoryOverhead::GetCount

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 70 · prototype

```
size_t base::trace_event::TraceEventMemoryOverhead::GetCount(ObjectType object_type) const
```

Комментарий исходника

```
Retrieves the count, that is, the count of Add*(|object_type|, ...) calls.
```

<a id="sym-2000404"></a>

## base::trace_event::TraceEventMemoryOverhead::Update

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 73 · prototype

```
void base::trace_event::TraceEventMemoryOverhead::Update(const TraceEventMemoryOverhead & other)
```

Комментарий исходника

```
Adds up and merges all the values from |other| to this instance.
```

<a id="sym-2000405"></a>

## base::trace_event::TraceEventMemoryOverhead::DumpInto

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 75 · prototype

```
void base::trace_event::TraceEventMemoryOverhead::DumpInto(const char * base_name,ProcessMemoryDump * pmd) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000406"></a>

## base::trace_event::TraceEventMemoryOverhead::AddInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_memory_overhead.h, строка 85 · prototype

```
void base::trace_event::TraceEventMemoryOverhead::AddInternal(ObjectType object_type,size_t count,size_t allocated_size_in_bytes,size_t resident_size_in_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000407"></a>

## trace_event_internal::Ignore

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 30 · function

```
void trace_event_internal::Ignore(Args &&...args)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-2000408"></a>

## trace_event_internal::IgnoredValue::IgnoredValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 34 · function

```
trace_event_internal::IgnoredValue::IgnoredValue(Args &&...args)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2000409"></a>

## base::trace_event::ConvertableToTraceFormat::ConvertableToTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 84 · prototype

```
base::trace_event::ConvertableToTraceFormat::ConvertableToTraceFormat()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000410"></a>

## base::trace_event::ConvertableToTraceFormat::ConvertableToTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 85 · prototype

```
base::trace_event::ConvertableToTraceFormat::ConvertableToTraceFormat(const ConvertableToTraceFormat &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000411"></a>

## base::trace_event::ConvertableToTraceFormat::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 86 · prototype

```
ConvertableToTraceFormat & base::trace_event::ConvertableToTraceFormat::operator =(const ConvertableToTraceFormat &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000412"></a>

## base::trace_event::ConvertableToTraceFormat::~ConvertableToTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 87 · prototype

```
base::trace_event::ConvertableToTraceFormat::~ConvertableToTraceFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000413"></a>

## base::trace_event::ConvertableToTraceFormat::AppendAsTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 93 · prototype

```
void base::trace_event::ConvertableToTraceFormat::AppendAsTraceFormat(std::string * out) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000414"></a>

## base::trace_event::TracedValue::TracedValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 98 · function

```
base::trace_event::TracedValue::TracedValue(size_t capacity=0)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-2000415"></a>

## base::trace_event::TracedValue::EndDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 100 · function

```
void base::trace_event::TracedValue::EndDictionary()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-2000416"></a>

## base::trace_event::TracedValue::EndArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 101 · function

```
void base::trace_event::TracedValue::EndArray()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-2000417"></a>

## base::trace_event::TracedValue::SetInteger

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 103 · function

```
void base::trace_event::TracedValue::SetInteger(const char * name,int value)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-2000418"></a>

## base::trace_event::TracedValue::SetDouble

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 104 · function

```
void base::trace_event::TracedValue::SetDouble(const char * name,double value)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-2000419"></a>

## base::trace_event::TracedValue::SetBoolean

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 105 · function

```
void base::trace_event::TracedValue::SetBoolean(const char * name,bool value)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-2000420"></a>

## base::trace_event::TracedValue::SetString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 106 · function

```
void base::trace_event::TracedValue::SetString(const char * name,base::StringPiece value)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-2000421"></a>

## base::trace_event::TracedValue::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 107 · function

```
void base::trace_event::TracedValue::SetValue(const char * name,TracedValue * value)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-2000422"></a>

## base::trace_event::TracedValue::BeginDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 108 · function

```
void base::trace_event::TracedValue::BeginDictionary(const char * name)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-2000423"></a>

## base::trace_event::TracedValue::BeginArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 109 · function

```
void base::trace_event::TracedValue::BeginArray(const char * name)
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-2000424"></a>

## base::trace_event::TracedValue::SetIntegerWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 111 · function

```
void base::trace_event::TracedValue::SetIntegerWithCopiedName(base::StringPiece name,int value)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-2000425"></a>

## base::trace_event::TracedValue::SetDoubleWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 112 · function

```
void base::trace_event::TracedValue::SetDoubleWithCopiedName(base::StringPiece name,double value)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-2000426"></a>

## base::trace_event::TracedValue::SetBooleanWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 113 · function

```
void base::trace_event::TracedValue::SetBooleanWithCopiedName(base::StringPiece name,bool value)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-2000427"></a>

## base::trace_event::TracedValue::SetStringWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 114 · function

```
void base::trace_event::TracedValue::SetStringWithCopiedName(base::StringPiece name,base::StringPiece value)
```

AST · строки 114–115

```
115 Пустое тело функции.
```

<a id="sym-2000428"></a>

## base::trace_event::TracedValue::SetValueWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 116 · function

```
void base::trace_event::TracedValue::SetValueWithCopiedName(base::StringPiece name,TracedValue * value)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-2000429"></a>

## base::trace_event::TracedValue::BeginDictionaryWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 117 · function

```
void base::trace_event::TracedValue::BeginDictionaryWithCopiedName(base::StringPiece name)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-2000430"></a>

## base::trace_event::TracedValue::BeginArrayWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 118 · function

```
void base::trace_event::TracedValue::BeginArrayWithCopiedName(base::StringPiece name)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-2000431"></a>

## base::trace_event::TracedValue::AppendInteger

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 120 · function

```
void base::trace_event::TracedValue::AppendInteger(int)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-2000432"></a>

## base::trace_event::TracedValue::AppendDouble

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 121 · function

```
void base::trace_event::TracedValue::AppendDouble(double)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-2000433"></a>

## base::trace_event::TracedValue::AppendBoolean

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 122 · function

```
void base::trace_event::TracedValue::AppendBoolean(bool)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-2000434"></a>

## base::trace_event::TracedValue::AppendString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 123 · function

```
void base::trace_event::TracedValue::AppendString(base::StringPiece)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-2000435"></a>

## base::trace_event::TracedValue::BeginArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 124 · function

```
void base::trace_event::TracedValue::BeginArray()
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-2000436"></a>

## base::trace_event::TracedValue::BeginDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 125 · function

```
void base::trace_event::TracedValue::BeginDictionary()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-2000437"></a>

## base::trace_event::TracedValue::AppendAsTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 127 · prototype

```
void base::trace_event::TracedValue::AppendAsTraceFormat(std::string * out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000438"></a>

## base::trace_event::TracedValueJSON::TracedValueJSON

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 132 · function

```
base::trace_event::TracedValueJSON::TracedValueJSON(size_t capacity=0)
```

AST · строки 132–132

```
132 Инициализирует — : TracedValue(capacity)
132 Пустое тело функции.
```

<a id="sym-2000439"></a>

## base::trace_event::TracedValueJSON::ToBaseValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 134 · function

```
std::unique_ptr<base::Value> base::trace_event::TracedValueJSON::ToBaseValue() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 134–134

```
134 Возвращает nullptr
```

<a id="sym-2000440"></a>

## base::trace_event::TracedValueJSON::ToJSON

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 135 · function

```
std::string base::trace_event::TracedValueJSON::ToJSON() const
```

AST · строки 135–135

```
135 Возвращает ""
```

<a id="sym-2000441"></a>

## base::trace_event::TracedValueJSON::ToFormattedJSON

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 136 · function

```
std::string base::trace_event::TracedValueJSON::ToFormattedJSON() const
```

AST · строки 136–136

```
136 Возвращает ""
```

<a id="sym-2000442"></a>

## base::trace_event::MemoryDumpProvider::MemoryDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 144 · prototype

```
base::trace_event::MemoryDumpProvider::MemoryDumpProvider(const MemoryDumpProvider &)
```

Явное объявление · строки 144–144

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000443"></a>

## base::trace_event::MemoryDumpProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 145 · prototype

```
MemoryDumpProvider & base::trace_event::MemoryDumpProvider::operator =(const MemoryDumpProvider &)
```

Явное объявление · строки 145–145

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000444"></a>

## base::trace_event::MemoryDumpProvider::~MemoryDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 146 · prototype

```
base::trace_event::MemoryDumpProvider::~MemoryDumpProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000445"></a>

## base::trace_event::MemoryDumpProvider::OnMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 148 · prototype

```
bool base::trace_event::MemoryDumpProvider::OnMemoryDump(const MemoryDumpArgs & args,ProcessMemoryDump * pmd)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000446"></a>

## base::trace_event::MemoryDumpProvider::MemoryDumpProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 152 · prototype

```
base::trace_event::MemoryDumpProvider::MemoryDumpProvider()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000447"></a>

## perfetto::StaticString::StaticString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 175 · function

```
perfetto::StaticString::StaticString(T)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-2000448"></a>

## perfetto::DynamicString::DynamicString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 181 · function

```
perfetto::DynamicString::DynamicString(T)
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-2000449"></a>

## perfetto::TracedValue::WriteInt64

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 186 · function

```
void perfetto::TracedValue::WriteInt64(int64_t)
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-2000450"></a>

## perfetto::TracedValue::WriteUInt64

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 187 · function

```
void perfetto::TracedValue::WriteUInt64(uint64_t)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-2000451"></a>

## perfetto::TracedValue::WriteDouble

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 188 · function

```
void perfetto::TracedValue::WriteDouble(double)
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-2000452"></a>

## perfetto::TracedValue::WriteBoolean

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 189 · function

```
void perfetto::TracedValue::WriteBoolean(bool)
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-2000453"></a>

## perfetto::TracedValue::WriteString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 190 · function

```
void perfetto::TracedValue::WriteString(const char *)
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-2000454"></a>

## perfetto::TracedValue::WriteString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 191 · function

```
void perfetto::TracedValue::WriteString(const char *,size_t)
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-2000455"></a>

## perfetto::TracedValue::WriteString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 192 · function

```
void perfetto::TracedValue::WriteString(const std::string &)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-2000456"></a>

## perfetto::TracedValue::WritePointer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 193 · function

```
void perfetto::TracedValue::WritePointer(const void *)
```

AST · строки 193–193

```
193 Пустое тело функции.
```

<a id="sym-2000457"></a>

## perfetto::TracedValue::WriteDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 195 · prototype

```
TracedDictionary perfetto::TracedValue::WriteDictionary()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000458"></a>

## perfetto::TracedValue::WriteArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 196 · prototype

```
TracedArray perfetto::TracedValue::WriteArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000459"></a>

## perfetto::TracedDictionary::AddItem

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 201 · function

```
TracedValue perfetto::TracedDictionary::AddItem(StaticString)
```

Возвращает результат TracedValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает TracedValue()
```

<a id="sym-2000460"></a>

## perfetto::TracedDictionary::AddItem

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 202 · function

```
TracedValue perfetto::TracedDictionary::AddItem(DynamicString)
```

Возвращает результат TracedValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает TracedValue()
```

<a id="sym-2000461"></a>

## perfetto::TracedDictionary::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 205 · function

```
void perfetto::TracedDictionary::Add(StaticString,T &&)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-2000462"></a>

## perfetto::TracedDictionary::Add

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 207 · function

```
void perfetto::TracedDictionary::Add(DynamicString,T &&)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-2000463"></a>

## perfetto::TracedDictionary::AddDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 209 · prototype

```
TracedDictionary perfetto::TracedDictionary::AddDictionary(StaticString)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000464"></a>

## perfetto::TracedDictionary::AddDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 210 · prototype

```
TracedDictionary perfetto::TracedDictionary::AddDictionary(DynamicString)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000465"></a>

## perfetto::TracedDictionary::AddArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 211 · prototype

```
TracedArray perfetto::TracedDictionary::AddArray(StaticString)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000466"></a>

## perfetto::TracedDictionary::AddArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 212 · prototype

```
TracedArray perfetto::TracedDictionary::AddArray(DynamicString)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000467"></a>

## perfetto::TracedArray::AppendItem

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 217 · function

```
TracedValue perfetto::TracedArray::AppendItem()
```

Возвращает результат TracedValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает TracedValue()
```

<a id="sym-2000468"></a>

## perfetto::TracedArray::Append

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 220 · function

```
void perfetto::TracedArray::Append(T &&)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-2000469"></a>

## perfetto::TracedArray::AppendDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 222 · prototype

```
TracedDictionary perfetto::TracedArray::AppendDictionary()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000470"></a>

## perfetto::TracedArray::AppendArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 223 · prototype

```
TracedArray perfetto::TracedArray::AppendArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000471"></a>

## perfetto::WriteIntoTracedValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 227 · function

```
void perfetto::WriteIntoTracedValue(TracedValue,T &&)
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-2000472"></a>

## perfetto::protos::pbzero::SequenceManagerTask::QueueName_Name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_event_stub.h, строка 237 · function

```
const char * perfetto::protos::pbzero::SequenceManagerTask::QueueName_Name(QueueName value)
```

AST · строки 237–250

```
238 Выбор ветви — switch (value)
239   Ветка QueueName::UNKNOWN_TQ
240     Возвращает "UNKNOWN_TQ"
241   Ветка QueueName::DEFAULT_TQ
242     Возвращает "DEFAULT_TQ"
243   Ветка QueueName::TASK_ENVIRONMENT_DEFAULT_TQ
244     Возвращает "TASK_ENVIRONMENT_DEFAULT_TQ"
245   Ветка QueueName::TEST2_TQ
246     Возвращает "TEST2_TQ"
247   Ветка QueueName::TEST_TQ
248     Возвращает "TEST_TQ"
```

<a id="sym-2000473"></a>

## base::trace_event::GetNextGlobalTraceId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_id_helper.h, строка 20 · prototype

```
BASE_EXPORT uint64_t base::trace_event::GetNextGlobalTraceId()
```

Комментарий исходника

```
Returns an globally-unique id which can be used as a flow id or async event
id. This is fast (powered by an memory-order-relaxed atomic int), so use this
function instead of implementing your own counter and hashing it with a
random value. However, consider using TRACE_ID_LOCAL(this) to avoid storing
additional data if possible.
```

<a id="sym-2000474"></a>

## base::trace_event::TraceLogStatus::TraceLogStatus

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 58 · prototype

```
base::trace_event::TraceLogStatus::TraceLogStatus()
```

Вхождение вызова · строки 58–58

```
58 В теле другой функции вызывается TraceLogStatus(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000475"></a>

## base::trace_event::TraceLogStatus::~TraceLogStatus

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 59 · prototype

```
base::trace_event::TraceLogStatus::~TraceLogStatus()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000476"></a>

## base::trace_event::TraceLog::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 80 · prototype

```
TraceLog * base::trace_event::TraceLog::GetInstance()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 38](symbols-2000.md#sym-1999639) · [строка 45](symbols-2000.md#sym-1999642)

<a id="sym-2000477"></a>

## base::trace_event::TraceLog::TraceLog

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 82 · prototype

```
base::trace_event::TraceLog::TraceLog(const TraceLog &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000478"></a>

## base::trace_event::TraceLog::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 83 · prototype

```
TraceLog & base::trace_event::TraceLog::operator =(const TraceLog &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000479"></a>

## base::trace_event::TraceLog::GetCurrentTraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 86 · prototype

```
TraceConfig base::trace_event::TraceLog::GetCurrentTraceConfig() const
```

Комментарий исходника

```
Retrieves a copy (for thread-safety) of the current TraceConfig.
```

<a id="sym-2000480"></a>

## base::trace_event::TraceLog::InitializeThreadLocalEventBufferIfSupported

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 90 · prototype

```
void base::trace_event::TraceLog::InitializeThreadLocalEventBufferIfSupported()
```

Комментарий исходника

```
Initializes the thread-local event buffer, if not already initialized and
if the current thread supports that (has a message loop).
```

<a id="sym-2000481"></a>

## base::trace_event::TraceLog::SetEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 100 · prototype

```
void base::trace_event::TraceLog::SetEnabled(const TraceConfig & trace_config,uint8_t modes_to_enable)
```

Комментарий исходника

```
See TraceConfig comments for details on how to control which categories
will be traced. SetDisabled must be called distinctly for each mode that is
enabled. If tracing has already been enabled for recording, category filter
(enabled and disabled categories) will be merged into the current category
filter. Enabling RECORDING_MODE does not enable filters. Trace event
filters will be used only if FILTERING_MODE is set on |modes_to_enable|.
Conversely to RECORDING_MODE, FILTERING_MODE doesn't support upgrading,
i.e. filters can only be enabled if not previously enabled.
```

<a id="sym-2000482"></a>

## base::trace_event::TraceLog::SetEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 106 · prototype

```
void base::trace_event::TraceLog::SetEnabled(const TraceConfig & trace_config,const perfetto::TraceConfig & perfetto_config)
```

Комментарий исходника

```
Enable tracing using a customized Perfetto trace config. This allows, for
example, enabling additional data sources and enabling protobuf output
instead of the legacy JSON trace format.
```

<a id="sym-2000483"></a>

## base::trace_event::TraceLog::SetDisabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 115 · prototype

```
void base::trace_event::TraceLog::SetDisabled()
```

Комментарий исходника

```
Disables tracing for all categories for the specified |modes_to_disable|
only. Only RECORDING_MODE is taken as default |modes_to_disable|.
```

<a id="sym-2000484"></a>

## base::trace_event::TraceLog::SetDisabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 116 · prototype

```
void base::trace_event::TraceLog::SetDisabled(uint8_t modes_to_disable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000485"></a>

## base::trace_event::TraceLog::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 120 · function

```
bool base::trace_event::TraceLog::IsEnabled()
```

AST · строки 120–134

```
121 Ветка препроцессора — #if BUILDFLAG(USE_PERFETTO_CLIENT_LIBRARY)
128   Объявляет — AutoLock lock(track_event_lock_);
129   Возвращает track_event_enabled_
130   Ветка препроцессора — #else // !BUILDFLAG(USE_PERFETTO_CLIENT_LIBRARY)
131     Объявляет — AutoLock lock(lock_);
132     Возвращает enabled_modes_ & RECORDING_MODE
```

<a id="sym-2000486"></a>

## base::trace_event::TraceLog::enabled_modes

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 137 · function

```
uint8_t base::trace_event::TraceLog::enabled_modes()
```

AST · строки 137–137

```
137 Возвращает enabled_modes_
```

<a id="sym-2000487"></a>

## base::trace_event::TraceLog::GetNumTracesRecorded

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 144 · prototype

```
int base::trace_event::TraceLog::GetNumTracesRecorded()
```

Комментарий исходника

```
The number of times we have begun recording traces. If tracing is off,
returns -1. If tracing is on, then it returns the number of times we have
recorded a trace. By watching for this number to increment, you can
passively discover when a new trace has begun. This is then used to
implement the TRACE_EVENT_IS_NEW_TRACE() primitive.
```

<a id="sym-2000488"></a>

## base::trace_event::TraceLog::StartATrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 147 · prototype

```
void base::trace_event::TraceLog::StartATrace(const std::string & category_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000489"></a>

## base::trace_event::TraceLog::StopATrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 148 · prototype

```
void base::trace_event::TraceLog::StopATrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000490"></a>

## base::trace_event::TraceLog::AddClockSyncMetadataEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 149 · prototype

```
void base::trace_event::TraceLog::AddClockSyncMetadataEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000491"></a>

## base::trace_event::TraceLog::SetupATraceStartupTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 150 · prototype

```
void base::trace_event::TraceLog::SetupATraceStartupTrace(const std::string & category_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000492"></a>

## base::trace_event::TraceLog::TakeATraceStartupConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 151 · prototype

```
absl::optional<TraceConfig> base::trace_event::TraceLog::TakeATraceStartupConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000493"></a>

## base::trace_event::TraceLog::EnabledStateObserver::~EnabledStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 159 · prototype

```
base::trace_event::TraceLog::EnabledStateObserver::~EnabledStateObserver()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000494"></a>

## base::trace_event::TraceLog::EnabledStateObserver::OnTraceLogEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 163 · prototype

```
void base::trace_event::TraceLog::EnabledStateObserver::OnTraceLogEnabled()
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000495"></a>

## base::trace_event::TraceLog::EnabledStateObserver::OnTraceLogDisabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 167 · prototype

```
void base::trace_event::TraceLog::EnabledStateObserver::OnTraceLogDisabled()
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000496"></a>

## base::trace_event::TraceLog::AddEnabledStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 170 · prototype

```
void base::trace_event::TraceLog::AddEnabledStateObserver(EnabledStateObserver * listener)
```

Комментарий исходника

```
Adds an observer. Cannot be called from within the observer callback.
```

<a id="sym-2000497"></a>

## base::trace_event::TraceLog::RemoveEnabledStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 172 · prototype

```
void base::trace_event::TraceLog::RemoveEnabledStateObserver(EnabledStateObserver * listener)
```

Комментарий исходника

```
Removes an observer. Cannot be called from within the observer callback.
```

<a id="sym-2000498"></a>

## base::trace_event::TraceLog::AddOwnedEnabledStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 176 · prototype

```
void base::trace_event::TraceLog::AddOwnedEnabledStateObserver(std::unique_ptr<EnabledStateObserver> listener)
```

Комментарий исходника

```
Adds an observer that is owned by TraceLog. This is useful for agents that
implement tracing feature that needs to stay alive as long as TraceLog
does.
```

<a id="sym-2000499"></a>

## base::trace_event::TraceLog::HasEnabledStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 178 · prototype

```
bool base::trace_event::TraceLog::HasEnabledStateObserver(EnabledStateObserver * listener) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000500"></a>

## base::trace_event::TraceLog::AsyncEnabledStateObserver::~AsyncEnabledStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 187 · prototype

```
base::trace_event::TraceLog::AsyncEnabledStateObserver::~AsyncEnabledStateObserver()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000501"></a>

## base::trace_event::TraceLog::AsyncEnabledStateObserver::OnTraceLogEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 191 · prototype

```
void base::trace_event::TraceLog::AsyncEnabledStateObserver::OnTraceLogEnabled()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000502"></a>

## base::trace_event::TraceLog::AsyncEnabledStateObserver::OnTraceLogDisabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 195 · prototype

```
void base::trace_event::TraceLog::AsyncEnabledStateObserver::OnTraceLogDisabled()
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000503"></a>

## base::trace_event::TraceLog::AddAsyncEnabledStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 201 · prototype

```
void base::trace_event::TraceLog::AddAsyncEnabledStateObserver(WeakPtr<AsyncEnabledStateObserver> listener)
```

Комментарий исходника

```
TODO(oysteine): This API originally needed to use WeakPtrs as the observer
list was copied under the global trace lock, but iterated over outside of
that lock so that observers could add tracing. The list is now protected by
its own lock, so this can be changed to a raw ptr.
```

<a id="sym-2000504"></a>

## base::trace_event::TraceLog::RemoveAsyncEnabledStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 203 · prototype

```
void base::trace_event::TraceLog::RemoveAsyncEnabledStateObserver(AsyncEnabledStateObserver * listener)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000505"></a>

## base::trace_event::TraceLog::HasAsyncEnabledStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 204 · prototype

```
bool base::trace_event::TraceLog::HasAsyncEnabledStateObserver(AsyncEnabledStateObserver * listener) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000506"></a>

## base::trace_event::TraceLog::IncrementalStateObserver::~IncrementalStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 210 · prototype

```
base::trace_event::TraceLog::IncrementalStateObserver::~IncrementalStateObserver()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000507"></a>

## base::trace_event::TraceLog::IncrementalStateObserver::OnIncrementalStateCleared

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 214 · prototype

```
void base::trace_event::TraceLog::IncrementalStateObserver::OnIncrementalStateCleared()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000508"></a>

## base::trace_event::TraceLog::AddIncrementalStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 217 · prototype

```
void base::trace_event::TraceLog::AddIncrementalStateObserver(IncrementalStateObserver * listener)
```

Комментарий исходника

```
Adds an observer. Cannot be called from within the observer callback.
```

<a id="sym-2000509"></a>

## base::trace_event::TraceLog::RemoveIncrementalStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 219 · prototype

```
void base::trace_event::TraceLog::RemoveIncrementalStateObserver(IncrementalStateObserver * listener)
```

Комментарий исходника

```
Removes an observer. Cannot be called from within the observer callback.
```

<a id="sym-2000510"></a>

## base::trace_event::TraceLog::GetStatus

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 221 · prototype

```
TraceLogStatus base::trace_event::TraceLog::GetStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000511"></a>

## base::trace_event::TraceLog::BufferIsFull

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 222 · prototype

```
bool base::trace_event::TraceLog::BufferIsFull() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000512"></a>

## base::trace_event::TraceLog::EstimateTraceMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 226 · prototype

```
void base::trace_event::TraceLog::EstimateTraceMemoryOverhead(TraceEventMemoryOverhead * overhead)
```

Комментарий исходника

```
Computes an estimate of the size of the TraceLog including all the retained
objects.
```

<a id="sym-2000513"></a>

## base::trace_event::TraceLog::SetArgumentFilterPredicate

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 228 · prototype

```
void base::trace_event::TraceLog::SetArgumentFilterPredicate(const ArgumentFilterPredicate & argument_filter_predicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000514"></a>

## base::trace_event::TraceLog::GetArgumentFilterPredicate

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 230 · prototype

```
ArgumentFilterPredicate base::trace_event::TraceLog::GetArgumentFilterPredicate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000515"></a>

## base::trace_event::TraceLog::SetMetadataFilterPredicate

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 232 · prototype

```
void base::trace_event::TraceLog::SetMetadataFilterPredicate(const MetadataFilterPredicate & metadata_filter_predicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000516"></a>

## base::trace_event::TraceLog::GetMetadataFilterPredicate

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 234 · prototype

```
MetadataFilterPredicate base::trace_event::TraceLog::GetMetadataFilterPredicate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000517"></a>

## base::trace_event::TraceLog::SetRecordHostAppPackageName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 236 · prototype

```
void base::trace_event::TraceLog::SetRecordHostAppPackageName(bool record_host_app_package_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000518"></a>

## base::trace_event::TraceLog::ShouldRecordHostAppPackageName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 237 · prototype

```
bool base::trace_event::TraceLog::ShouldRecordHostAppPackageName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000519"></a>

## base::trace_event::TraceLog::Flush

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 252 · prototype

```
void base::trace_event::TraceLog::Flush(const OutputCallback & cb,bool use_worker_thread=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000520"></a>

## base::trace_event::TraceLog::CancelTracing

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 255 · prototype

```
void base::trace_event::TraceLog::CancelTracing(const OutputCallback & cb)
```

Комментарий исходника

```
Cancels tracing and discards collected data.
```

<a id="sym-2000521"></a>

## base::trace_event::TraceLog::SetAddTraceEventOverrides

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 272 · prototype

```
void base::trace_event::TraceLog::SetAddTraceEventOverrides(const AddTraceEventOverrideFunction & add_event_override,const OnFlushFunction & on_flush_callback,const UpdateDurationFunction & update_duration_callback)
```

Комментарий исходника

```
The callbacks will be called up until the point where the flush is
finished, i.e. must be callable until OutputCallback is called with
has_more_events==false.
```

<a id="sym-2000522"></a>

## base::trace_event::TraceLog::GetCategoryGroupEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 280 · prototype

```
const unsigned char * base::trace_event::TraceLog::GetCategoryGroupEnabled(const char * name)
```

Комментарий исходника

```
Called by TRACE_EVENT* macros, don't call this directly.
The name parameter is a category group for example:
TRACE_EVENT0("renderer,webkit", "WebViewImpl::HandleInputEvent")
```

<a id="sym-2000523"></a>

## base::trace_event::TraceLog::GetCategoryGroupName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 281 · prototype

```
const char * base::trace_event::TraceLog::GetCategoryGroupName(const unsigned char * category_group_enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000524"></a>

## base::trace_event::TraceLog::GetBuiltinCategoryEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 283 · function

```
const unsigned char * base::trace_event::TraceLog::GetBuiltinCategoryEnabled(const char * name)
```

AST · строки 283–290

```
285 Объявляет — TraceCategory* builtin_category = CategoryRegistry::GetBuiltinCategoryByName(name);
287 Если (builtin_category)
288   Возвращает builtin_category->state_ptr()
289 Возвращает nullptr
```

<a id="sym-2000525"></a>

## base::trace_event::TraceLog::ShouldAddAfterUpdatingState

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 295 · prototype

```
bool base::trace_event::TraceLog::ShouldAddAfterUpdatingState(char phase,const unsigned char * category_group_enabled,const char * name,uint64_t id,PlatformThreadId thread_id,TraceArguments * args)
```

Комментарий исходника

```
Called by TRACE_EVENT* macros, don't call this directly.
If |copy| is set, |name|, |arg_name1| and |arg_name2| will be deep copied
into the event; see "Memory scoping note" and TRACE_EVENT_COPY_XXX above.
```

<a id="sym-2000526"></a>

## base::trace_event::TraceLog::AddTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 301 · prototype

```
TraceEventHandle base::trace_event::TraceLog::AddTraceEvent(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000527"></a>

## base::trace_event::TraceLog::AddTraceEventWithBindId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 308 · prototype

```
TraceEventHandle base::trace_event::TraceLog::AddTraceEventWithBindId(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,uint64_t bind_id,TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000528"></a>

## base::trace_event::TraceLog::AddTraceEventWithProcessId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 317 · prototype

```
TraceEventHandle base::trace_event::TraceLog::AddTraceEventWithProcessId(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,ProcessId process_id,TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000529"></a>

## base::trace_event::TraceLog::AddTraceEventWithThreadIdAndTimestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 326 · prototype

```
TraceEventHandle base::trace_event::TraceLog::AddTraceEventWithThreadIdAndTimestamp(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,PlatformThreadId thread_id,const TimeTicks & timestamp,TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000530"></a>

## base::trace_event::TraceLog::AddTraceEventWithThreadIdAndTimestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 336 · prototype

```
TraceEventHandle base::trace_event::TraceLog::AddTraceEventWithThreadIdAndTimestamp(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,uint64_t bind_id,PlatformThreadId thread_id,const TimeTicks & timestamp,TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000531"></a>

## base::trace_event::TraceLog::AddTraceEventWithThreadIdAndTimestamps

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 347 · prototype

```
TraceEventHandle base::trace_event::TraceLog::AddTraceEventWithThreadIdAndTimestamps(char phase,const unsigned char * category_group_enabled,const char * name,const char * scope,uint64_t id,uint64_t bind_id,PlatformThreadId thread_id,const TimeTicks & timestamp,const ThreadTicks & thread_timestamp,TraceArguments * args,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000532"></a>

## base::trace_event::TraceLog::AddMetadataEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 361 · prototype

```
void base::trace_event::TraceLog::AddMetadataEvent(const unsigned char * category_group_enabled,const char * name,TraceArguments * args,unsigned int flags)
```

Комментарий исходника

```
Adds a metadata event that will be written when the trace log is flushed.
```

<a id="sym-2000533"></a>

## base::trace_event::TraceLog::UpdateTraceEventDuration

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 366 · prototype

```
void base::trace_event::TraceLog::UpdateTraceEventDuration(const unsigned char * category_group_enabled,const char * name,TraceEventHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000534"></a>

## base::trace_event::TraceLog::UpdateTraceEventDurationExplicit

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 370 · prototype

```
void base::trace_event::TraceLog::UpdateTraceEventDurationExplicit(const unsigned char * category_group_enabled,const char * name,TraceEventHandle handle,PlatformThreadId thread_id,bool explicit_timestamps,const TimeTicks & now,const ThreadTicks & thread_now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000535"></a>

## base::trace_event::TraceLog::EndFilteredEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 379 · prototype

```
void base::trace_event::TraceLog::EndFilteredEvent(const unsigned char * category_group_enabled,const char * name,TraceEventHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000536"></a>

## base::trace_event::TraceLog::process_id

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 383 · function

```
ProcessId base::trace_event::TraceLog::process_id() const
```

AST · строки 383–383

```
383 Возвращает process_id_
```

<a id="sym-2000537"></a>

## base::trace_event::TraceLog::process_name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 384 · function

```
std::string base::trace_event::TraceLog::process_name() const
```

AST · строки 384–387

```
385 Объявляет — AutoLock lock(lock_);
386 Возвращает process_name_
```

<a id="sym-2000538"></a>

## base::trace_event::TraceLog::process_labels

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 389 · function

```
std::unordered_map<int,std::string> base::trace_event::TraceLog::process_labels() const
```

AST · строки 389–392

```
390 Объявляет — AutoLock lock(lock_);
391 Возвращает process_labels_
```

<a id="sym-2000539"></a>

## base::trace_event::TraceLog::MangleEventId

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 394 · prototype

```
uint64_t base::trace_event::TraceLog::MangleEventId(uint64_t id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000540"></a>

## base::trace_event::TraceLog::SetFilterFactoryForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 401 · function

```
void base::trace_event::TraceLog::SetFilterFactoryForTesting(FilterFactoryForTesting factory)
```

Выполняет присваивание filter_factory_for_testing_ из factory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 401–403

```
402 Записывает в filter_factory_for_testing_ значение factory
```

<a id="sym-2000541"></a>

## base::trace_event::TraceLog::ResetForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 406 · prototype

```
void base::trace_event::TraceLog::ResetForTesting()
```

Комментарий исходника

```
Allows clearing up our singleton instance.
```

<a id="sym-2000542"></a>

## base::trace_event::TraceLog::GetEventByHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 409 · prototype

```
TraceEvent * base::trace_event::TraceLog::GetEventByHandle(TraceEventHandle handle)
```

Комментарий исходника

```
Allow tests to inspect TraceEvents.
```

<a id="sym-2000543"></a>

## base::trace_event::TraceLog::SetProcessID

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 411 · prototype

```
void base::trace_event::TraceLog::SetProcessID(ProcessId process_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000544"></a>

## base::trace_event::TraceLog::SetProcessSortIndex

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 416 · prototype

```
void base::trace_event::TraceLog::SetProcessSortIndex(int sort_index)
```

Комментарий исходника

```
Process sort indices, if set, override the order of a process will appear
relative to other processes in the trace viewer. Processes are sorted first
on their sort index, ascending, then by their name, and then tid.
```

<a id="sym-2000545"></a>

## base::trace_event::TraceLog::set_process_name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 419 · prototype

```
void base::trace_event::TraceLog::set_process_name(const std::string & process_name)
```

Комментарий исходника

```
Sets the name of the process.
```

<a id="sym-2000546"></a>

## base::trace_event::TraceLog::IsProcessNameEmpty

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 421 · function

```
bool base::trace_event::TraceLog::IsProcessNameEmpty() const
```

AST · строки 421–424

```
422 Объявляет — AutoLock lock(lock_);
423 Возвращает process_name_.empty()
```

<a id="sym-2000547"></a>

## base::trace_event::TraceLog::UpdateProcessLabel

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 428 · prototype

```
void base::trace_event::TraceLog::UpdateProcessLabel(int label_id,const std::string & current_label)
```

Комментарий исходника

```
Processes can have labels in addition to their names. Use labels, for
instance, to list out the web page titles that a process is handling.
```

<a id="sym-2000548"></a>

## base::trace_event::TraceLog::RemoveProcessLabel

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 429 · prototype

```
void base::trace_event::TraceLog::RemoveProcessLabel(int label_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000549"></a>

## base::trace_event::TraceLog::SetThreadSortIndex

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 434 · prototype

```
void base::trace_event::TraceLog::SetThreadSortIndex(PlatformThreadId thread_id,int sort_index)
```

Комментарий исходника

```
Thread sort indices, if set, override the order of a thread will appear
within its process in the trace viewer. Threads are sorted first on their
sort index, ascending, then by their name, and then tid.
```

<a id="sym-2000550"></a>

## base::trace_event::TraceLog::SetTimeOffset

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 439 · prototype

```
void base::trace_event::TraceLog::SetTimeOffset(TimeDelta offset)
```

Комментарий исходника

```
Allow setting an offset between the current TimeTicks time and the time
that should be reported.
```

<a id="sym-2000551"></a>

## base::trace_event::TraceLog::GetObserverCountForTest

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 442 · prototype

```
size_t base::trace_event::TraceLog::GetObserverCountForTest() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000552"></a>

## base::trace_event::TraceLog::SetCurrentThreadBlocksMessageLoop

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 447 · prototype

```
void base::trace_event::TraceLog::SetCurrentThreadBlocksMessageLoop()
```

Комментарий исходника

```
Call this method if the current thread may block the message loop to
prevent the thread from using the thread-local buffer because the thread
may not handle the flush request in time causing lost of unflushed events.
```

<a id="sym-2000553"></a>

## base::trace_event::TraceLog::UpdateETWCategoryGroupEnabledFlags

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 453 · prototype

```
void base::trace_event::TraceLog::UpdateETWCategoryGroupEnabledFlags()
```

Комментарий исходника

```
This function is called by the ETW exporting module whenever the ETW
keyword (flags) changes. This keyword indicates which categories should be
exported, so whenever it changes, we adjust accordingly.
```

<a id="sym-2000554"></a>

## base::trace_event::TraceLog::SetTraceBufferForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 457 · prototype

```
void base::trace_event::TraceLog::SetTraceBufferForTesting(std::unique_ptr<TraceBuffer> trace_buffer)
```

Комментарий исходника

```
Replaces |logged_events_| with a new TraceBuffer for testing.
```

<a id="sym-2000555"></a>

## base::trace_event::TraceLog::GetCurrentTrackEventDataSourceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 460 · prototype

```
perfetto::DataSourceConfig base::trace_event::TraceLog::GetCurrentTrackEventDataSourceConfig() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000556"></a>

## base::trace_event::TraceLog::InitializePerfettoIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 461 · prototype

```
void base::trace_event::TraceLog::InitializePerfettoIfNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000557"></a>

## base::trace_event::TraceLog::SetEnabledImpl

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 462 · prototype

```
void base::trace_event::TraceLog::SetEnabledImpl(const TraceConfig & trace_config,const perfetto::TraceConfig & perfetto_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000558"></a>

## base::trace_event::TraceLog::OnSetup

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 466 · prototype

```
void base::trace_event::TraceLog::OnSetup(const perfetto::DataSourceBase::SetupArgs &)
```

Комментарий исходника

```
perfetto::TrackEventSessionObserver implementation.
```

<a id="sym-2000559"></a>

## base::trace_event::TraceLog::OnStart

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 467 · prototype

```
void base::trace_event::TraceLog::OnStart(const perfetto::DataSourceBase::StartArgs &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000560"></a>

## base::trace_event::TraceLog::OnStop

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 468 · prototype

```
void base::trace_event::TraceLog::OnStop(const perfetto::DataSourceBase::StopArgs &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000561"></a>

## base::trace_event::TraceLog::OnIncrementalStateCleared

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 472 · prototype

```
void base::trace_event::TraceLog::OnIncrementalStateCleared()
```

Комментарий исходника

```
Called by the perfetto backend just after incremental state was cleared.
```

<a id="sym-2000562"></a>

## base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 477 · prototype

```
base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES(TraceEventTestFixture,TraceBufferRingBufferGetReturnChunk)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000563"></a>

## base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 479 · prototype

```
base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES(TraceEventTestFixture,TraceBufferRingBufferHalfIteration)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000564"></a>

## base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 481 · prototype

```
base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES(TraceEventTestFixture,TraceBufferRingBufferFullIteration)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000565"></a>

## base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 483 · prototype

```
base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES(TraceEventTestFixture,TraceBufferVectorReportFull)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000566"></a>

## base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 484 · prototype

```
base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES(TraceEventTestFixture,ConvertTraceConfigToInternalOptions)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000567"></a>

## base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 486 · prototype

```
base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES(TraceEventTestFixture,TraceRecordAsMuchAsPossibleMode)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000568"></a>

## base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 488 · prototype

```
base::trace_event::TraceLog::FRIEND_TEST_ALL_PREFIXES(TraceEventTestFixture,ConfigTraceBufferLimit)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-2000569"></a>

## base::trace_event::TraceLog::OnMemoryDump

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 493 · prototype

```
bool base::trace_event::TraceLog::OnMemoryDump(const MemoryDumpArgs & args,ProcessMemoryDump * pmd)
```

Комментарий исходника

```
MemoryDumpProvider implementation.
```

<a id="sym-2000570"></a>

## base::trace_event::TraceLog::UpdateCategoryRegistry

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 501 · prototype

```
void base::trace_event::TraceLog::UpdateCategoryRegistry()
```

Комментарий исходника

```
Enable/disable each category group based on the current mode_,
category_filter_ and event_filters_enabled_.
Enable the category group in the recording mode if category_filter_ matches
the category group, is not null. Enable category for filtering if any
filter in event_filters_enabled_ enables it.
```

<a id="sym-2000571"></a>

## base::trace_event::TraceLog::UpdateCategoryState

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 502 · prototype

```
void base::trace_event::TraceLog::UpdateCategoryState(TraceCategory * category)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000572"></a>

## base::trace_event::TraceLog::CreateFiltersForTraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 504 · prototype

```
void base::trace_event::TraceLog::CreateFiltersForTraceConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000573"></a>

## base::trace_event::TraceLog::GetInternalOptionsFromTraceConfig

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 506 · prototype

```
InternalTraceOptions base::trace_event::TraceLog::GetInternalOptionsFromTraceConfig(const TraceConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000574"></a>

## base::trace_event::TraceLog::TraceLog

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 513 · prototype

```
base::trace_event::TraceLog::TraceLog(int generation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000575"></a>

## base::trace_event::TraceLog::AddMetadataEventsWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 515 · prototype

```
void base::trace_event::TraceLog::AddMetadataEventsWhileLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000576"></a>

## base::trace_event::TraceLog::AddMetadataEventWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 517 · prototype

```
void base::trace_event::TraceLog::AddMetadataEventWhileLocked(PlatformThreadId thread_id,const char * metadata_name,const char * arg_name,const T & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000577"></a>

## base::trace_event::TraceLog::trace_options

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 523 · function

```
InternalTraceOptions base::trace_event::TraceLog::trace_options() const
```

Возвращает результат trace_options_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–525

```
524 Возвращает trace_options_.load(std::memory_order_relaxed)
```

<a id="sym-2000578"></a>

## base::trace_event::TraceLog::trace_buffer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 527 · function

```
TraceBuffer * base::trace_event::TraceLog::trace_buffer() const
```

Возвращает результат logged_events_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает logged_events_.get()
```

<a id="sym-2000579"></a>

## base::trace_event::TraceLog::CreateTraceBuffer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 528 · prototype

```
TraceBuffer * base::trace_event::TraceLog::CreateTraceBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000580"></a>

## base::trace_event::TraceLog::EventToConsoleMessage

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 530 · prototype

```
std::string base::trace_event::TraceLog::EventToConsoleMessage(char phase,const TimeTicks & timestamp,TraceEvent * trace_event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000581"></a>

## base::trace_event::TraceLog::AddEventToThreadSharedChunkWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 534 · prototype

```
TraceEvent * base::trace_event::TraceLog::AddEventToThreadSharedChunkWhileLocked(TraceEventHandle * handle,bool check_buffer_is_full)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000582"></a>

## base::trace_event::TraceLog::CheckIfBufferIsFullWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 537 · prototype

```
void base::trace_event::TraceLog::CheckIfBufferIsFullWhileLocked()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000583"></a>

## base::trace_event::TraceLog::SetDisabledWhileLocked

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 538 · prototype

```
void base::trace_event::TraceLog::SetDisabledWhileLocked(uint8_t modes)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000584"></a>

## base::trace_event::TraceLog::GetEventByHandleInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 540 · prototype

```
TraceEvent * base::trace_event::TraceLog::GetEventByHandleInternal(TraceEventHandle handle,OptionalAutoLock * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000585"></a>

## base::trace_event::TraceLog::FlushInternal

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 543 · prototype

```
void base::trace_event::TraceLog::FlushInternal(const OutputCallback & cb,bool use_worker_thread,bool discard_events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000586"></a>

## base::trace_event::TraceLog::GetOrCreatePerfettoPlatform

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 548 · prototype

```
tracing::PerfettoPlatform * base::trace_event::TraceLog::GetOrCreatePerfettoPlatform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000587"></a>

## base::trace_event::TraceLog::OnTraceData

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 549 · prototype

```
void base::trace_event::TraceLog::OnTraceData(const char * data,size_t size,bool has_more)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000588"></a>

## base::trace_event::TraceLog::FlushCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 554 · prototype

```
void base::trace_event::TraceLog::FlushCurrentThread(int generation,bool discard_events)
```

Комментарий исходника

```
|generation| is used in the following callbacks to check if the callback
is called for the flush of the current |logged_events_|.
```

<a id="sym-2000589"></a>

## base::trace_event::TraceLog::ConvertTraceEventsToTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 556 · prototype

```
void base::trace_event::TraceLog::ConvertTraceEventsToTraceFormat(std::unique_ptr<TraceBuffer> logged_events,const TraceLog::OutputCallback & flush_output_callback,const ArgumentFilterPredicate & argument_filter_predicate)
```

Комментарий исходника

```
Usually it runs on a different thread.
```

<a id="sym-2000590"></a>

## base::trace_event::TraceLog::FinishFlush

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 560 · prototype

```
void base::trace_event::TraceLog::FinishFlush(int generation,bool discard_events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000591"></a>

## base::trace_event::TraceLog::OnFlushTimeout

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 561 · prototype

```
void base::trace_event::TraceLog::OnFlushTimeout(int generation,bool discard_events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000592"></a>

## base::trace_event::TraceLog::generation

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 563 · function

```
int base::trace_event::TraceLog::generation() const
```

Возвращает результат generation_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–565

```
564 Возвращает generation_.load(std::memory_order_relaxed)
```

<a id="sym-2000593"></a>

## base::trace_event::TraceLog::CheckGeneration

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 566 · function

```
bool base::trace_event::TraceLog::CheckGeneration(int generation) const
```

AST · строки 566–568

```
567 Возвращает generation == this->generation()
```

<a id="sym-2000594"></a>

## base::trace_event::TraceLog::UseNextTraceBuffer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 569 · prototype

```
void base::trace_event::TraceLog::UseNextTraceBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000595"></a>

## base::trace_event::TraceLog::OffsetNow

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 571 · function

```
TimeTicks base::trace_event::TraceLog::OffsetNow() const
```

AST · строки 571–574

```
573 Возвращает OffsetTimestamp(base::subtle::TimeTicksNowIgnoringOverride())
```

<a id="sym-2000596"></a>

## base::trace_event::TraceLog::OffsetTimestamp

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 575 · function

```
TimeTicks base::trace_event::TraceLog::OffsetTimestamp(const TimeTicks & timestamp) const
```

AST · строки 575–577

```
576 Возвращает timestamp - time_offset_
```

<a id="sym-2000597"></a>

## base::trace_event::TraceLog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 601 · prototype

```
std::vector<EnabledStateObserver * > enabled_state_observers_ base::trace_event::TraceLog::GUARDED_BY(observers_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2000598"></a>

## base::trace_event::TraceLog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 603 · prototype

```
std::map<AsyncEnabledStateObserver *,RegisteredAsyncObserver> async_observers_ base::trace_event::TraceLog::GUARDED_BY(observers_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2000599"></a>

## base::trace_event::TraceLog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 607 · prototype

```
std::vector<std::unique_ptr<EnabledStateObserver>> owned_enabled_state_observer_copy_ base::trace_event::TraceLog::GUARDED_BY(observers_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2000600"></a>

## base::trace_event::TraceLog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 609 · prototype

```
std::vector<IncrementalStateObserver * > incremental_state_observers_ base::trace_event::TraceLog::GUARDED_BY(observers_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2000601"></a>

## base::trace_event::TraceLog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 616 · prototype

```
std::unordered_map<PlatformThreadId,std::string> thread_names_ base::trace_event::TraceLog::GUARDED_BY(thread_info_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2000602"></a>

## base::trace_event::TraceLog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 620 · prototype

```
std::unordered_map<PlatformThreadId,base::stack<TimeTicks>> thread_event_start_times_ base::trace_event::TraceLog::GUARDED_BY(thread_info_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2000603"></a>

## base::trace_event::TraceLog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 622 · prototype

```
std::unordered_map<std::string,size_t> thread_colors_ base::trace_event::TraceLog::GUARDED_BY(thread_info_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2000604"></a>

## base::trace_event::TraceLog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 668 · prototype

```
perfetto::DataSourceConfig track_event_config_ base::trace_event::TraceLog::GUARDED_BY(track_event_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2000605"></a>

## base::trace_event::TraceLog::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_log.h, строка 669 · prototype

```
bool track_event_enabled_ base::trace_event::TraceLog::GUARDED_BY(track_event_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2000606"></a>

## TlmProvider::TlmProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 117 · prototype

```
TlmProvider::TlmProvider()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000607"></a>

## TlmProvider::TlmProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 123 · prototype

```
TlmProvider::TlmProvider(const char * provider_name,const GUID & provider_guid,PENABLECALLBACK enable_callback=nullptr,void * enable_callback_context=nullptr)
```

Комментарий исходника

```
Initializes a provider and attempts to register it.
If there is an error, provider will be left unregistered.
Note that WriteEvent and Unregister operations on an unregistered
provider are safe no-ops.
```

<a id="sym-2000608"></a>

## TlmProvider::~TlmProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 129 · prototype

```
TlmProvider::~TlmProvider()
```

Комментарий исходника

```
If provider is registered, unregisters provider.
```

<a id="sym-2000609"></a>

## TlmProvider::TlmProvider

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 132 · prototype

```
TlmProvider::TlmProvider(const TlmProvider &)
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000610"></a>

## TlmProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 133 · prototype

```
TlmProvider & TlmProvider::operator =(const TlmProvider &)
```

Явное объявление · строки 133–133

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000611"></a>

## TlmProvider::Unregister

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 139 · prototype

```
void TlmProvider::Unregister()
```

Комментарий исходника

```
Unregisters this provider.
Calling Unregister on an unregistered provider is a safe no-op.
Not thread safe - caller must ensure serialization between calls to
Register() and calls to Unregister().
```

<a id="sym-2000612"></a>

## TlmProvider::Register

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 148 · prototype

```
ULONG TlmProvider::Register(const char * provider_name,const GUID & provider_guid,PENABLECALLBACK enable_callback=nullptr,void * enable_callback_context=nullptr)
```

Комментарий исходника

```
Registers this provider. Returns Win32 error code or 0 for success.
Error code is primarily for debugging and should generally be ignored
in production (failure to register means Unregister and WriteEvent are
safe no-ops.)
Calling Register on an already-registered provider is a fatal error.
Not thread safe - caller must ensure serialization between calls to
Register() and calls to Unregister().
```

<a id="sym-2000613"></a>

## TlmProvider::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 156 · prototype

```
bool TlmProvider::IsEnabled() const
```

Комментарий исходника

```
Returns true if any active trace listeners are interested in any events
from this provider.
Equivalent to IsEnabled(0, 0).
```

<a id="sym-2000614"></a>

## TlmProvider::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 161 · prototype

```
bool TlmProvider::IsEnabled(uint8_t level) const
```

Комментарий исходника

```
Returns true if any active trace listeners are interested in events
from this provider with the specified level.
Equivalent to IsEnabled(level, 0).
```

<a id="sym-2000615"></a>

## TlmProvider::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 165 · prototype

```
bool TlmProvider::IsEnabled(uint8_t level,uint64_t keyword) const
```

Комментарий исходника

```
Returns true if any active trace listeners are interested in events
from this provider with the specified level and keyword.
```

<a id="sym-2000616"></a>

## TlmProvider::IsEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 170 · prototype

```
bool TlmProvider::IsEnabled(const EVENT_DESCRIPTOR & event_descriptor) const
```

Комментарий исходника

```
Returns true if any active trace listeners are interested in events
from this provider with the specified level and keyword.
Equivalent to IsEnabled(event_descriptor.level, event_descriptor.keyword).
```

<a id="sym-2000617"></a>

## TlmProvider::WriteEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 176 · function

```
ULONG TlmProvider::WriteEvent(const char * event_name,const EVENT_DESCRIPTOR & event_descriptor,const FieldTys &...event_fields) const
```

AST · строки 176–209

```
179 Если (!IsEnabled(event_descriptor))
181   Возвращает 0
184 Объявляет — char metadata[kMaxEventMetadataSize];
185 Объявляет — uint16_t metadata_index;
186 Записывает в metadata_index значение EventBegin(metadata, event_name)
188 Объявляет — char dummy[sizeof...(FieldTys) == 0 ? 1 : sizeof...(FieldTys)] = { EventAddField(metadata, &metadata_index, event_fields.in_type_, event_fields.out_type_, event_fields.Name())...};
191 Вызывает DCHECK(dummy)
195 Объявляет — constexpr uint8_t kDescriptorsCount = 2 + DataDescCountSum<FieldTys...>::value;
197 Объявляет — EVENT_DATA_DESCRIPTOR descriptors[kDescriptorsCount];
198 Объявляет — uint8_t descriptors_index = 2;
200 Объявляет — char dummy[sizeof...(FieldTys) == 0 ? 1 : sizeof...(FieldTys)] = { EventDescriptorFill(descriptors, &descriptors_index, event_fields)...};
203 Вызывает DCHECK(dummy)
207 Возвращает EventEnd(metadata, metadata_index, descriptors, descriptors_index, event_descriptor)
```

<a id="sym-2000618"></a>

## TlmProvider::EventDescriptorFill

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 239 · function

```
char TlmProvider::EventDescriptorFill(EVENT_DATA_DESCRIPTOR * descriptors,uint8_t * pdescriptors_index,const FieldTy & event_field)
```

AST · строки 239–245

```
242 Вызывает event_field.FillEventDescriptor(&descriptors[*pdescriptors_index])
243 Обновляет *pdescriptors_index операцией += с FieldTy::data_desc_count_
244 Возвращает 0
```

<a id="sym-2000619"></a>

## TlmProvider::StaticEnableCallback

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 248 · prototype

```
void __stdcall TlmProvider::StaticEnableCallback(const GUID * source_id,ULONG is_enabled,UCHAR level,ULONGLONG match_any_keyword,ULONGLONG match_all_keyword,PEVENT_FILTER_DESCRIPTOR FilterData,PVOID callback_context)
```

Комментарий исходника

```
This is called from the OS, so use the required call type.
```

<a id="sym-2000620"></a>

## TlmProvider::EventBegin

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 258 · prototype

```
uint16_t TlmProvider::EventBegin(char * metadata,const char * event_name) const
```

Комментарий исходника

```
Returns initial value of metadata_index.
```

<a id="sym-2000621"></a>

## TlmProvider::EventAddField

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 260 · prototype

```
char TlmProvider::EventAddField(char * metadata,uint16_t * metadata_index,uint8_t in_type,uint8_t out_type,const char * field_name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000622"></a>

## TlmProvider::EventEnd

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 267 · prototype

```
ULONG TlmProvider::EventEnd(char * metadata,uint16_t metadata_index,EVENT_DATA_DESCRIPTOR * descriptors,uint32_t descriptors_index,const EVENT_DESCRIPTOR & event_descriptor) const
```

Комментарий исходника

```
Returns Win32 error code, or 0 for success.
```

<a id="sym-2000623"></a>

## TlmProvider::KeywordEnabled

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 273 · prototype

```
bool TlmProvider::KeywordEnabled(uint64_t keyword) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000624"></a>

## TlmProvider::AppendNameToMetadata

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 275 · prototype

```
uint16_t TlmProvider::AppendNameToMetadata(char * metadata,uint16_t metadata_size,uint16_t metadata_index,const char * name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000625"></a>

## TlmFieldBase::Name

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 296 · function

```
const char * TlmFieldBase::Name() const
```

AST · строки 296–296

```
296 Возвращает name_
```

<a id="sym-2000626"></a>

## TlmFieldBase::TlmFieldBase

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 299 · function

```
TlmFieldBase::TlmFieldBase(const char * name)
```

AST · строки 299–299

```
299 Инициализирует — : name_(name)
299 Пустое тело функции.
```

<a id="sym-2000627"></a>

## TlmMbcsStringField::TlmMbcsStringField

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 319 · prototype

```
TlmMbcsStringField::TlmMbcsStringField(const char * name,const char * value)
```

Комментарий исходника

```
name is a utf-8 nul-terminated string.
value is MBCS nul-terminated string (assumed to be in system's default code
page).
```

<a id="sym-2000628"></a>

## TlmMbcsStringField::Value

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 321 · prototype

```
const char * TlmMbcsStringField::Value() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000629"></a>

## TlmMbcsStringField::FillEventDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 323 · prototype

```
void TlmMbcsStringField::FillEventDescriptor(EVENT_DATA_DESCRIPTOR * descriptors) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000630"></a>

## TlmUtf8StringField::TlmUtf8StringField

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 336 · prototype

```
TlmUtf8StringField::TlmUtf8StringField(const char * name,const char * value)
```

Комментарий исходника

```
name and value are utf-8 nul-terminated strings.
```

<a id="sym-2000631"></a>

## TlmUtf8StringField::Value

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 338 · prototype

```
const char * TlmUtf8StringField::Value() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000632"></a>

## TlmUtf8StringField::FillEventDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 340 · prototype

```
void TlmUtf8StringField::FillEventDescriptor(EVENT_DATA_DESCRIPTOR * descriptors) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000633"></a>

## TlmEventDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/trace_logging_minimal_win.h, строка 347 · function

```
EVENT_DESCRIPTOR TlmEventDescriptor(uint8_t level,uint64_t keyword)
```

AST · строки 347–392

```
349 Возвращает { // Id // TraceLogging generally uses the event's Name instead of Id+Version,
      // so Id is normally set to 0 for TraceLogging events.
      0,

      // Version
      // TraceLogging generally uses the event's Name instead of Id+Version, // so Version is normally set to 0 for TraceLogging events. 0, // Channel (WINEVENT_CHANNEL_*) // Setting Channel = 11 allows TraceLogging events to be decoded // correctly even if they were collected on older operating systems. // If a TraceLogging event sets channel to a value other than 11, the // event will only decode correctly if it was collected on an // operating system that has built-in TraceLogging support, i.e. // Windows 7sp1 + patch, Windows 8.1 + patch, or Windows 10+. 11, // = WINEVENT_CHANNEL_TRACELOGGING // Level (WINEVENT_LEVEL_*) // 0=always, 1=fatal, 2=error, 3=warning, 4=info, 5=verbose. // Levels higher than 5 are for user-defined debug levels. level, // Opcode (WINEVENT_OPCODE_*) // Set Opcode for special semantics such as starting/ending an // activity. 0, // = WINEVENT_OPCODE_INFO // Task // Set Task for user-defined semantics. 0, // = WINEVENT_TASK_NONE // Keyword // A keyword is a 64-bit value used for filtering events. Each bit of // the keyword indicates whether the event belongs to a particular // category of events. The top 16 bits of keyword have // Microsoft-defined semantics and should be set to 0. The low 48 bits // of keyword have user-defined semantics. All events should use a // nonzero keyword to support effective event filtering (events with // keyword set to 0 always pass keyword filtering). keyword}
```

<a id="sym-2000634"></a>

## base::trace_event::TracedValue::TracedValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 31 · prototype

```
base::trace_event::TracedValue::TracedValue(size_t capacity=0)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000414)

Комментарий исходника

```
TODO(oysteine): |capacity| is not used in any production code. Consider
removing it.
```

<a id="sym-2000635"></a>

## base::trace_event::TracedValue::TracedValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 32 · prototype

```
base::trace_event::TracedValue::TracedValue(const TracedValue &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000636"></a>

## base::trace_event::TracedValue::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 33 · prototype

```
TracedValue & base::trace_event::TracedValue::operator =(const TracedValue &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000637"></a>

## base::trace_event::TracedValue::EndDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 36 · prototype

```
void base::trace_event::TracedValue::EndDictionary()
```

[Разбор связанной реализации](symbols-2001.md#sym-2000415)

<a id="sym-2000638"></a>

## base::trace_event::TracedValue::EndArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 37 · prototype

```
void base::trace_event::TracedValue::EndArray()
```

[Разбор связанной реализации](symbols-2001.md#sym-2000416)

<a id="sym-2000639"></a>

## base::trace_event::TracedValue::SetInteger

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 40 · prototype

```
void base::trace_event::TracedValue::SetInteger(const char * name,int value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000417)

Комментарий исходника

```
These methods assume that |name| is a long lived "quoted" string.
```

<a id="sym-2000640"></a>

## base::trace_event::TracedValue::SetDouble

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 41 · prototype

```
void base::trace_event::TracedValue::SetDouble(const char * name,double value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000418)

<a id="sym-2000641"></a>

## base::trace_event::TracedValue::SetBoolean

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 42 · prototype

```
void base::trace_event::TracedValue::SetBoolean(const char * name,bool value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000419)

<a id="sym-2000642"></a>

## base::trace_event::TracedValue::SetString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 43 · prototype

```
void base::trace_event::TracedValue::SetString(const char * name,base::StringPiece value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000420)

<a id="sym-2000643"></a>

## base::trace_event::TracedValue::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 44 · prototype

```
void base::trace_event::TracedValue::SetValue(const char * name,TracedValue * value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000421)

<a id="sym-2000644"></a>

## base::trace_event::TracedValue::SetPointer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 45 · prototype

```
void base::trace_event::TracedValue::SetPointer(const char * name,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000645"></a>

## base::trace_event::TracedValue::BeginDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 46 · prototype

```
void base::trace_event::TracedValue::BeginDictionary(const char * name)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000422)

<a id="sym-2000646"></a>

## base::trace_event::TracedValue::BeginArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 47 · prototype

```
void base::trace_event::TracedValue::BeginArray(const char * name)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000423)

<a id="sym-2000647"></a>

## base::trace_event::TracedValue::SetIntegerWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 50 · prototype

```
void base::trace_event::TracedValue::SetIntegerWithCopiedName(base::StringPiece name,int value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000424)

Комментарий исходника

```
These, instead, can be safely passed a temporary string.
```

<a id="sym-2000648"></a>

## base::trace_event::TracedValue::SetDoubleWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 51 · prototype

```
void base::trace_event::TracedValue::SetDoubleWithCopiedName(base::StringPiece name,double value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000425)

<a id="sym-2000649"></a>

## base::trace_event::TracedValue::SetBooleanWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 52 · prototype

```
void base::trace_event::TracedValue::SetBooleanWithCopiedName(base::StringPiece name,bool value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000426)

<a id="sym-2000650"></a>

## base::trace_event::TracedValue::SetStringWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 53 · prototype

```
void base::trace_event::TracedValue::SetStringWithCopiedName(base::StringPiece name,base::StringPiece value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000427)

<a id="sym-2000651"></a>

## base::trace_event::TracedValue::SetValueWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 54 · prototype

```
void base::trace_event::TracedValue::SetValueWithCopiedName(base::StringPiece name,TracedValue * value)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000428)

<a id="sym-2000652"></a>

## base::trace_event::TracedValue::SetPointerWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 55 · prototype

```
void base::trace_event::TracedValue::SetPointerWithCopiedName(base::StringPiece name,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000653"></a>

## base::trace_event::TracedValue::BeginDictionaryWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 56 · prototype

```
void base::trace_event::TracedValue::BeginDictionaryWithCopiedName(base::StringPiece name)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000429)

<a id="sym-2000654"></a>

## base::trace_event::TracedValue::BeginArrayWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 57 · prototype

```
void base::trace_event::TracedValue::BeginArrayWithCopiedName(base::StringPiece name)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000430)

<a id="sym-2000655"></a>

## base::trace_event::TracedValue::AppendInteger

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 59 · prototype

```
void base::trace_event::TracedValue::AppendInteger(int)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000431)

<a id="sym-2000656"></a>

## base::trace_event::TracedValue::AppendDouble

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 60 · prototype

```
void base::trace_event::TracedValue::AppendDouble(double)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000432)

<a id="sym-2000657"></a>

## base::trace_event::TracedValue::AppendBoolean

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 61 · prototype

```
void base::trace_event::TracedValue::AppendBoolean(bool)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000433)

<a id="sym-2000658"></a>

## base::trace_event::TracedValue::AppendString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 62 · prototype

```
void base::trace_event::TracedValue::AppendString(base::StringPiece)
```

[Разбор связанной реализации](symbols-2001.md#sym-2000434)

<a id="sym-2000659"></a>

## base::trace_event::TracedValue::AppendPointer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 63 · prototype

```
void base::trace_event::TracedValue::AppendPointer(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000660"></a>

## base::trace_event::TracedValue::BeginArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 64 · prototype

```
void base::trace_event::TracedValue::BeginArray()
```

[Разбор связанной реализации](symbols-2001.md#sym-2000435)

<a id="sym-2000661"></a>

## base::trace_event::TracedValue::BeginDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 65 · prototype

```
void base::trace_event::TracedValue::BeginDictionary()
```

[Разбор связанной реализации](symbols-2001.md#sym-2000436)

<a id="sym-2000662"></a>

## base::trace_event::TracedValue::AppendAsTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 68 · prototype

```
void base::trace_event::TracedValue::AppendAsTraceFormat(std::string * out) const
```

Комментарий исходника

```
ConvertableToTraceFormat implementation.
```

<a id="sym-2000663"></a>

## base::trace_event::TracedValue::AppendToProto

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 69 · prototype

```
bool base::trace_event::TracedValue::AppendToProto(ProtoAppender * appender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000664"></a>

## base::trace_event::TracedValue::EstimateTraceMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 71 · prototype

```
void base::trace_event::TracedValue::EstimateTraceMemoryOverhead(TraceEventMemoryOverhead * overhead)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000665"></a>

## base::trace_event::TracedValue::ArrayScope::ArrayScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 95 · prototype

```
base::trace_event::TracedValue::ArrayScope::ArrayScope(const ArrayScope &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000666"></a>

## base::trace_event::TracedValue::ArrayScope::ArrayScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 96 · prototype

```
base::trace_event::TracedValue::ArrayScope::ArrayScope(ArrayScope &&)
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000667"></a>

## base::trace_event::TracedValue::ArrayScope::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 97 · prototype

```
ArrayScope & base::trace_event::TracedValue::ArrayScope::operator =(const ArrayScope &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000668"></a>

## base::trace_event::TracedValue::ArrayScope::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 98 · prototype

```
ArrayScope & base::trace_event::TracedValue::ArrayScope::operator =(ArrayScope &&)
```

Явное объявление · строки 98–98

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2000669"></a>

## base::trace_event::TracedValue::ArrayScope::~ArrayScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 99 · prototype

```
base::trace_event::TracedValue::ArrayScope::~ArrayScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000670"></a>

## base::trace_event::TracedValue::ArrayScope::ArrayScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 102 · prototype

```
base::trace_event::TracedValue::ArrayScope::ArrayScope(TracedValue * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000671"></a>

## base::trace_event::TracedValue::AppendArrayScoped

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 111 · prototype

```
ArrayScope base::trace_event::TracedValue::AppendArrayScoped()
```

Комментарий исходника

```
Call |BeginArray| or |BeginArrayWithCopiedName| with no / the same
parameter and return an |ArrayScope| holding |this|.
```

<a id="sym-2000672"></a>

## base::trace_event::TracedValue::BeginArrayScoped

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 112 · prototype

```
ArrayScope base::trace_event::TracedValue::BeginArrayScoped(const char * name)
```

Комментарий исходника

```
Call |BeginArray| or |BeginArrayWithCopiedName| with no / the same
parameter and return an |ArrayScope| holding |this|.
```

<a id="sym-2000673"></a>

## base::trace_event::TracedValue::BeginArrayScopedWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 113 · prototype

```
ArrayScope base::trace_event::TracedValue::BeginArrayScopedWithCopiedName(base::StringPiece name)
```

Комментарий исходника

```
Call |BeginArray| or |BeginArrayWithCopiedName| with no / the same
parameter and return an |ArrayScope| holding |this|.
```

<a id="sym-2000674"></a>

## base::trace_event::TracedValue::DictionaryScope::DictionaryScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 138 · prototype

```
base::trace_event::TracedValue::DictionaryScope::DictionaryScope(const DictionaryScope &)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000675"></a>

## base::trace_event::TracedValue::DictionaryScope::DictionaryScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 139 · prototype

```
base::trace_event::TracedValue::DictionaryScope::DictionaryScope(DictionaryScope &&)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000676"></a>

## base::trace_event::TracedValue::DictionaryScope::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 140 · prototype

```
DictionaryScope & base::trace_event::TracedValue::DictionaryScope::operator =(const DictionaryScope &)
```

Явное объявление · строки 140–140

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000677"></a>

## base::trace_event::TracedValue::DictionaryScope::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 141 · prototype

```
DictionaryScope & base::trace_event::TracedValue::DictionaryScope::operator =(DictionaryScope &&)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2000678"></a>

## base::trace_event::TracedValue::DictionaryScope::~DictionaryScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 142 · prototype

```
base::trace_event::TracedValue::DictionaryScope::~DictionaryScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000679"></a>

## base::trace_event::TracedValue::DictionaryScope::DictionaryScope

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 145 · prototype

```
base::trace_event::TracedValue::DictionaryScope::DictionaryScope(TracedValue * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000680"></a>

## base::trace_event::TracedValue::AppendDictionaryScoped

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 154 · prototype

```
DictionaryScope base::trace_event::TracedValue::AppendDictionaryScoped()
```

Комментарий исходника

```
Call |BeginDictionary| or |BeginDictionaryWithCopiedName| with no / the
same parameter and return a |DictionaryScope| holding |this|.
```

<a id="sym-2000681"></a>

## base::trace_event::TracedValue::BeginDictionaryScoped

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 155 · prototype

```
DictionaryScope base::trace_event::TracedValue::BeginDictionaryScoped(const char * name)
```

Комментарий исходника

```
Call |BeginDictionary| or |BeginDictionaryWithCopiedName| with no / the
same parameter and return a |DictionaryScope| holding |this|.
```

<a id="sym-2000682"></a>

## base::trace_event::TracedValue::BeginDictionaryScopedWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 156 · prototype

```
DictionaryScope base::trace_event::TracedValue::BeginDictionaryScopedWithCopiedName(base::StringPiece name)
```

Комментарий исходника

```
Call |BeginDictionary| or |BeginDictionaryWithCopiedName| with no / the
same parameter and return a |DictionaryScope| holding |this|.
```

<a id="sym-2000683"></a>

## base::trace_event::TracedValue::Build

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 187 · prototype

```
std::unique_ptr<TracedValue> base::trace_event::TracedValue::Build(const std::initializer_list<DictionaryItem> items)
```

Комментарий исходника

```
Helper to enable easier initialization of |TracedValue|. This is intended
for quick local debugging as there is overhead of creating
|std::initializer_list| of name-value objects (in the case of containers
the value is also a |std::initializer_list|). Generally the helper types
|TracedValue::Dictionary|, |TracedValue::Array|,
|TracedValue::DictionaryItem|, |TracedValue::ArrayItem| must be valid as
well as their internals (e.g., |base::StringPiece| data should be valid
when |TracedValue::Build| is called; |TracedValue::Array| or
|TracedValue::Dictionary| holds a |std::initializer_list| whose underlying
array needs to be valid when calling |TracedValue::Build|).

Example:
auto value = TracedValue::Build({
{"int_var_name", 42},
{"double_var_name", 3.14},
{"string_var_name", "hello world"},
{"empty_array", TracedValue::Array({})},
{"dictionary", TracedValue::Dictionary({
{"my_ptr", static_cast<void*>(my_ptr)},
{"nested_array", TracedValue::Array({1, false, 0.5})},
})},
});
```

<a id="sym-2000684"></a>

## base::trace_event::TracedValue::Array::Array

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 202 · prototype

```
base::trace_event::TracedValue::Array::Array(const std::initializer_list<ArrayItem> items)
```

Комментарий исходника

```
This constructor expects that the initializer_list is valid when
|TracedValue::Build| is called.
```

<a id="sym-2000685"></a>

## base::trace_event::TracedValue::Array::Array

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 203 · prototype

```
base::trace_event::TracedValue::Array::Array(Array &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000686"></a>

## base::trace_event::TracedValue::Array::WriteToValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 204 · prototype

```
void base::trace_event::TracedValue::Array::WriteToValue(TracedValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000687"></a>

## base::trace_event::TracedValue::Dictionary::Dictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 215 · prototype

```
base::trace_event::TracedValue::Dictionary::Dictionary(const std::initializer_list<DictionaryItem> items)
```

Комментарий исходника

```
This constructor expects that the initializer_list is valid when
|TracedValue::Build| is called.
```

<a id="sym-2000688"></a>

## base::trace_event::TracedValue::Dictionary::Dictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 216 · prototype

```
base::trace_event::TracedValue::Dictionary::Dictionary(Dictionary &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000689"></a>

## base::trace_event::TracedValue::Dictionary::WriteToValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 217 · prototype

```
void base::trace_event::TracedValue::Dictionary::WriteToValue(TracedValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000690"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 232 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(int value)
```

Комментарий исходника

```
Implicit constructors allow constructing |DictionaryItem| without having
to write |{"name", TracedValue::ValueHolder(1)}|.
```

<a id="sym-2000691"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 233 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000692"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 234 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000693"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 235 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000694"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 239 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(base::StringPiece value)
```

Комментарий исходника

```
StringPiece's backing storage / const char* pointer needs to remain valid
until TracedValue::Build is called.
NOLINTNEXTLINE(google-explicit-constructor)
```

<a id="sym-2000695"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 254 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(std::string value)
```

Комментарий исходника

```
Create a copy to avoid holding a reference to a non-existing string:

Example:
TracedValue::Build({{"my_string", std::string("std::string value")}});
Explanation:
1. std::string temporary is passed to the constructor of |ValueHolder|.
2. |ValueHolder| is passed to the constructor of |DictionaryItem|.
3. |Build| iterates initializer_list of |DictionaryItems|.

If the original |ValueHolder| kept just a reference to the string (or
a |base::StringPiece|) then |Build| is undefined behaviour, as it is
passing a reference to an out-of-scope temporary to
|TracedValue::SetString|.
NOLINTNEXTLINE(google-explicit-constructor)
```

<a id="sym-2000696"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 258 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(const char * value)
```

Комментарий исходника

```
Define an explicit overload for const char* to resolve the ambiguity
between the base::StringPiece, void*, and bool constructors for string
literals.
```

<a id="sym-2000697"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 259 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(Array & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000698"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 260 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(Dictionary & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000699"></a>

## base::trace_event::TracedValue::ValueHolder::ValueHolder

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 261 · prototype

```
base::trace_event::TracedValue::ValueHolder::ValueHolder(ValueHolder &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000700"></a>

## base::trace_event::TracedValue::ValueHolder::WriteToValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 264 · prototype

```
void base::trace_event::TracedValue::ValueHolder::WriteToValue(TracedValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000701"></a>

## base::trace_event::TracedValue::ValueHolder::WriteToValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 265 · prototype

```
void base::trace_event::TracedValue::ValueHolder::WriteToValue(const char * name,TracedValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000702"></a>

## base::trace_event::TracedValue::ValueHolder::KeptValue::KeptValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 282 · function

```
base::trace_event::TracedValue::ValueHolder::KeptValue::KeptValue()
```

AST · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-2000703"></a>

## base::trace_event::TracedValue::ValueHolder::KeptValue::~KeptValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 283 · function

```
base::trace_event::TracedValue::ValueHolder::KeptValue::~KeptValue()
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-2000704"></a>

## base::trace_event::TracedValue::ArrayItem::ArrayItem

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 310 · function

```
base::trace_event::TracedValue::ArrayItem::ArrayItem(T value)
```

AST · строки 310–310

```
310 Инициализирует — : ValueHolder(value)
310 Пустое тело функции.
```

<a id="sym-2000705"></a>

## base::trace_event::TracedValue::ArrayItem::WriteToValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 312 · prototype

```
void base::trace_event::TracedValue::ArrayItem::WriteToValue(TracedValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000706"></a>

## base::trace_event::TracedValue::DictionaryItem::DictionaryItem

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 322 · function

```
base::trace_event::TracedValue::DictionaryItem::DictionaryItem(const char * name,T value)
```

AST · строки 322–323

```
323 Инициализирует — : ValueHolder(value), name_(name)
323 Пустое тело функции.
```

<a id="sym-2000707"></a>

## base::trace_event::TracedValue::DictionaryItem::WriteToValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 325 · prototype

```
void base::trace_event::TracedValue::DictionaryItem::WriteToValue(TracedValue * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000708"></a>

## base::trace_event::TracedValue::Writer::~Writer

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 338 · prototype

```
base::trace_event::TracedValue::Writer::~Writer()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000709"></a>

## base::trace_event::TracedValue::Writer::BeginArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 340 · prototype

```
void base::trace_event::TracedValue::Writer::BeginArray()
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000710"></a>

## base::trace_event::TracedValue::Writer::BeginDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 341 · prototype

```
void base::trace_event::TracedValue::Writer::BeginDictionary()
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000711"></a>

## base::trace_event::TracedValue::Writer::EndDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 342 · prototype

```
void base::trace_event::TracedValue::Writer::EndDictionary()
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000712"></a>

## base::trace_event::TracedValue::Writer::EndArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 343 · prototype

```
void base::trace_event::TracedValue::Writer::EndArray()
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000713"></a>

## base::trace_event::TracedValue::Writer::SetInteger

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 346 · prototype

```
void base::trace_event::TracedValue::Writer::SetInteger(const char * name,int value)
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000714"></a>

## base::trace_event::TracedValue::Writer::SetDouble

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 347 · prototype

```
void base::trace_event::TracedValue::Writer::SetDouble(const char * name,double value)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000715"></a>

## base::trace_event::TracedValue::Writer::SetBoolean

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 348 · prototype

```
void base::trace_event::TracedValue::Writer::SetBoolean(const char * name,bool value)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000716"></a>

## base::trace_event::TracedValue::Writer::SetString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 349 · prototype

```
void base::trace_event::TracedValue::Writer::SetString(const char * name,base::StringPiece value)
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000717"></a>

## base::trace_event::TracedValue::Writer::SetValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 350 · prototype

```
void base::trace_event::TracedValue::Writer::SetValue(const char * name,Writer * value)
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000718"></a>

## base::trace_event::TracedValue::Writer::BeginDictionary

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 351 · prototype

```
void base::trace_event::TracedValue::Writer::BeginDictionary(const char * name)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000719"></a>

## base::trace_event::TracedValue::Writer::BeginArray

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 352 · prototype

```
void base::trace_event::TracedValue::Writer::BeginArray(const char * name)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000720"></a>

## base::trace_event::TracedValue::Writer::SetIntegerWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 355 · prototype

```
void base::trace_event::TracedValue::Writer::SetIntegerWithCopiedName(base::StringPiece name,int value)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000721"></a>

## base::trace_event::TracedValue::Writer::SetDoubleWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 357 · prototype

```
void base::trace_event::TracedValue::Writer::SetDoubleWithCopiedName(base::StringPiece name,double value)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000722"></a>

## base::trace_event::TracedValue::Writer::SetBooleanWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 359 · prototype

```
void base::trace_event::TracedValue::Writer::SetBooleanWithCopiedName(base::StringPiece name,bool value)
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000723"></a>

## base::trace_event::TracedValue::Writer::SetStringWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 361 · prototype

```
void base::trace_event::TracedValue::Writer::SetStringWithCopiedName(base::StringPiece name,base::StringPiece value)
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000724"></a>

## base::trace_event::TracedValue::Writer::SetValueWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 363 · prototype

```
void base::trace_event::TracedValue::Writer::SetValueWithCopiedName(base::StringPiece name,Writer * value)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000725"></a>

## base::trace_event::TracedValue::Writer::BeginDictionaryWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 365 · prototype

```
void base::trace_event::TracedValue::Writer::BeginDictionaryWithCopiedName(base::StringPiece name)
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000726"></a>

## base::trace_event::TracedValue::Writer::BeginArrayWithCopiedName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 366 · prototype

```
void base::trace_event::TracedValue::Writer::BeginArrayWithCopiedName(base::StringPiece name)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000727"></a>

## base::trace_event::TracedValue::Writer::AppendInteger

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 368 · prototype

```
void base::trace_event::TracedValue::Writer::AppendInteger(int)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000728"></a>

## base::trace_event::TracedValue::Writer::AppendDouble

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 369 · prototype

```
void base::trace_event::TracedValue::Writer::AppendDouble(double)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000729"></a>

## base::trace_event::TracedValue::Writer::AppendBoolean

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 370 · prototype

```
void base::trace_event::TracedValue::Writer::AppendBoolean(bool)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000730"></a>

## base::trace_event::TracedValue::Writer::AppendString

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 371 · prototype

```
void base::trace_event::TracedValue::Writer::AppendString(base::StringPiece)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000731"></a>

## base::trace_event::TracedValue::Writer::AppendAsTraceFormat

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 373 · prototype

```
void base::trace_event::TracedValue::Writer::AppendAsTraceFormat(std::string * out) const
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000732"></a>

## base::trace_event::TracedValue::Writer::AppendToProto

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 375 · prototype

```
bool base::trace_event::TracedValue::Writer::AppendToProto(ProtoAppender * appender)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000733"></a>

## base::trace_event::TracedValue::Writer::EstimateTraceMemoryOverhead

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 377 · prototype

```
void base::trace_event::TracedValue::Writer::EstimateTraceMemoryOverhead(TraceEventMemoryOverhead * overhead)
```

Явное объявление · строки 377–377

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000734"></a>

## base::trace_event::TracedValue::Writer::IsPickleWriter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 380 · prototype

```
bool base::trace_event::TracedValue::Writer::IsPickleWriter() const
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000735"></a>

## base::trace_event::TracedValue::Writer::IsProtoWriter

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 381 · prototype

```
bool base::trace_event::TracedValue::Writer::IsProtoWriter() const
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000736"></a>

## base::trace_event::TracedValue::SetWriterFactoryCallback

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 385 · prototype

```
void base::trace_event::TracedValue::SetWriterFactoryCallback(WriterFactoryCallback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000737"></a>

## base::trace_event::TracedValue::TracedValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 388 · prototype

```
base::trace_event::TracedValue::TracedValue(size_t capacity,bool forced_json)
```

Вхождение вызова · строки 388–388

```
388 В теле другой функции вызывается TracedValue(size_t capacity, bool forced_json). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2000738"></a>

## base::trace_event::TracedValue::ToBaseValue

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 390 · prototype

```
std::unique_ptr<base::Value> base::trace_event::TracedValue::ToBaseValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000739"></a>

## base::trace_event::TracedValueJSON::TracedValueJSON

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 415 · function

```
base::trace_event::TracedValueJSON::TracedValueJSON(size_t capacity=0)
```

AST · строки 415–416

```
416 Инициализирует — : TracedValue(capacity, /*forced_josn*/ true)
416 Пустое тело функции.
```

<a id="sym-2000740"></a>

## base::trace_event::TracedValueJSON::ToJSON

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 422 · prototype

```
std::string base::trace_event::TracedValueJSON::ToJSON() const
```

[Разбор связанной реализации](symbols-2001.md#sym-2000440)

Комментарий исходника

```
Converts the value into a JSON string without formatting. Suitable for
printing a simple value or printing a value in a single line context.
```

<a id="sym-2000741"></a>

## base::trace_event::TracedValueJSON::ToFormattedJSON

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value.h, строка 426 · prototype

```
std::string base::trace_event::TracedValueJSON::ToFormattedJSON() const
```

[Разбор связанной реализации](symbols-2001.md#sym-2000441)

Комментарий исходника

```
Converts the value into a formatted JSON string, with indentation, spaces
and new lines for better human readability of complex values.
```

<a id="sym-2000742"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 31 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const scoped_refptr<T> & value)
```

AST · строки 31–38

```
33 Если (!value)
34   Вызывает std::move(context).WritePointer(nullptr)
35   Завершает вызов без значения
37 Вызывает perfetto::WriteIntoTracedValue(std::move(context), *value)
```

<a id="sym-2000743"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 41 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedProto<MessageType> context,const scoped_refptr<T> & value)
```

AST · строки 41–48

```
43 Если (value)
45   Завершает вызов без значения
47 Вызывает perfetto::WriteIntoTracedProto(std::move(context), *value)
```

<a id="sym-2000744"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 55 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const::base::WeakPtr<T> & value)
```

AST · строки 55–62

```
57 Если (!value)
58   Вызывает std::move(context).WritePointer(nullptr)
59   Завершает вызов без значения
61 Вызывает perfetto::WriteIntoTracedValue(std::move(context), *value)
```

<a id="sym-2000745"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 73 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const::absl::optional<T> & value)
```

AST · строки 73–80

```
75 Если (!value)
76   Вызывает std::move(context).WritePointer(nullptr)
77   Завершает вызов без значения
79 Вызывает perfetto::WriteIntoTracedValue(std::move(context), *value)
```

<a id="sym-2000746"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 82 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,::absl::optional<T> & value)
```

AST · строки 82–89

```
84 Если (!value)
85   Вызывает std::move(context).WritePointer(nullptr)
86   Завершает вызов без значения
88 Вызывает perfetto::WriteIntoTracedValue(std::move(context), *value)
```

<a id="sym-2000747"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 97 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const::base::TimeDelta & value)
```

AST · строки 97–100

```
99 Вызывает std::move(context).WriteInt64(value.InMicroseconds())
```

<a id="sym-2000748"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 105 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const::base::TimeTicks & value)
```

AST · строки 105–108

```
107 Вызывает perfetto::WriteIntoTracedValue(std::move(context), value.since_origin())
```

<a id="sym-2000749"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 113 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const::base::Time & value)
```

AST · строки 113–116

```
115 Вызывает perfetto::WriteIntoTracedValue(std::move(context), value.since_origin())
```

<a id="sym-2000750"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 124 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const::base::UnguessableToken & value)
```

AST · строки 124–127

```
126 Возвращает std::move(context).WriteString(value.ToString())
```

<a id="sym-2000751"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 133 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const std::u16string & value)
```

AST · строки 133–136

```
135 Возвращает std::move(context).WriteString(::base::UTF16ToUTF8(value))
```

<a id="sym-2000752"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 141 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const char16_t value[N])
```

AST · строки 141–145

```
143 Возвращает std::move(context).WriteString( ::base::UTF16ToUTF8(::base::StringPiece16(value)))
```

<a id="sym-2000753"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 150 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const char16_t * value)
```

AST · строки 150–154

```
152 Возвращает std::move(context).WriteString( ::base::UTF16ToUTF8(::base::StringPiece16(value)))
```

<a id="sym-2000754"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 160 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const std::wstring & value)
```

AST · строки 160–163

```
162 Возвращает std::move(context).WriteString(::base::WideToUTF8(value))
```

<a id="sym-2000755"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 168 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const wchar_t value[N])
```

AST · строки 168–172

```
170 Возвращает std::move(context).WriteString( ::base::WideToUTF8(::base::WStringPiece(value)))
```

<a id="sym-2000756"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 177 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,const wchar_t * value)
```

AST · строки 177–181

```
179 Возвращает std::move(context).WriteString( ::base::WideToUTF8(::base::WStringPiece(value)))
```

<a id="sym-2000757"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 187 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,::base::StringPiece value)
```

AST · строки 187–190

```
189 Возвращает std::move(context).WriteString(value.data(), value.length())
```

<a id="sym-2000758"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 195 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,::base::StringPiece16 value)
```

AST · строки 195–198

```
197 Возвращает std::move(context).WriteString(::base::UTF16ToUTF8(value))
```

<a id="sym-2000759"></a>

## perfetto::TraceFormatTraits::WriteIntoTrace

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/traced_value_support.h, строка 203 · function

```
void perfetto::TraceFormatTraits::WriteIntoTrace(perfetto::TracedValue context,::base::WStringPiece value)
```

AST · строки 203–206

```
205 Возвращает std::move(context).WriteString(::base::WideToUTF8(value))
```

<a id="sym-2000760"></a>

## base::trace_event::TracingAgent::~TracingAgent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/tracing_agent.h, строка 41 · prototype

```
base::trace_event::TracingAgent::~TracingAgent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000761"></a>

## base::trace_event::TracingAgent::GetTracingAgentName

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/tracing_agent.h, строка 45 · prototype

```
std::string base::trace_event::TracingAgent::GetTracingAgentName()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000762"></a>

## base::trace_event::TracingAgent::GetTraceEventLabel

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/tracing_agent.h, строка 54 · prototype

```
std::string base::trace_event::TracingAgent::GetTraceEventLabel()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000763"></a>

## base::trace_event::TracingAgent::StartAgentTracing

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/tracing_agent.h, строка 57 · prototype

```
void base::trace_event::TracingAgent::StartAgentTracing(const TraceConfig & trace_config,StartAgentTracingCallback callback)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000764"></a>

## base::trace_event::TracingAgent::StopAgentTracing

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/tracing_agent.h, строка 62 · prototype

```
void base::trace_event::TracingAgent::StopAgentTracing(StopAgentTracingCallback callback)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000765"></a>

## base::trace_event::TracingAgent::SupportsExplicitClockSync

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/tracing_agent.h, строка 65 · prototype

```
bool base::trace_event::TracingAgent::SupportsExplicitClockSync()
```

Комментарий исходника

```
Checks if the tracing agent supports explicit clock synchronization.
```

<a id="sym-2000766"></a>

## base::trace_event::TracingAgent::RecordClockSyncMarker

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/tracing_agent.h, строка 88 · prototype

```
void base::trace_event::TracingAgent::RecordClockSyncMarker(const std::string & sync_id,RecordClockSyncMarkerCallback callback)
```

Комментарий исходника

```
Records a clock sync marker issued by another tracing agent. This is only
used if the tracing agent supports explicit clock synchronization.

Two things need to be done:
1. The issuer asks the receiver to record the clock sync marker.
2. The issuer records how long the receiver takes to do the recording.

In Chrome, the receiver thread also runs in Chrome and it will talk to the
real receiver entity, e.g., power monitor or Android device system, via
different communication methods, e.g., through USB or file reading/writing.
The 2nd task measures that communication latency.

Having a reliable timing measurement for the 2nd task requires synchronous
function call without any cross-thread or cross-process activity. However,
tracing agents in Chrome run in their own threads. Therefore, the issuer
needs to dedicate the 2nd task to the receiver to take time measurements
in the receiver thread, and the receiver thread needs to pass them back to
the issuer in the callback.

The assumption is that the receiver thread knows the issuer's clock, which
is true in Chrome because all agent threads' clocks are Chrome clock.
```

<a id="sym-2000767"></a>

## base::trace_event::TrackEventHandle::CompletionListener::~CompletionListener

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 28 · prototype

```
base::trace_event::TrackEventHandle::CompletionListener::~CompletionListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000768"></a>

## base::trace_event::TrackEventHandle::CompletionListener::OnTrackEventCompleted

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 29 · prototype

```
void base::trace_event::TrackEventHandle::CompletionListener::OnTrackEventCompleted()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000769"></a>

## base::trace_event::TrackEventHandle::TrackEventHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 37 · prototype

```
base::trace_event::TrackEventHandle::TrackEventHandle(TrackEvent *,IncrementalState *,CompletionListener *,bool filter_debug_annotations)
```

Комментарий исходника

```
Creates a handle to |event| which notifies |listener| on the handle's
destruction, i.e. after the event lambda has emitted any typed arguments
into the event. Note that |listener| must outlive the TRACE_EVENT call,
i.e. cannot be destroyed until OnTrackEventCompleted() is called. Ownership
of both TrackEvent and the listener remains with the caller.
```

<a id="sym-2000770"></a>

## base::trace_event::TrackEventHandle::TrackEventHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 43 · prototype

```
base::trace_event::TrackEventHandle::TrackEventHandle()
```

Комментарий исходника

```
Creates an invalid handle.
```

<a id="sym-2000771"></a>

## base::trace_event::TrackEventHandle::~TrackEventHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 45 · prototype

```
base::trace_event::TrackEventHandle::~TrackEventHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000772"></a>

## base::trace_event::TrackEventHandle::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 47 · function

```
base::trace_event::TrackEventHandle::operator bool() const
```

Границы Ctags · строки 47–47

```
47 Возвращает event_
```

<a id="sym-2000773"></a>

## base::trace_event::TrackEventHandle::operator *

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 48 · function

```
TrackEvent & base::trace_event::TrackEventHandle::operator *() const
```

Границы Ctags · строки 48–48

```
48 Возвращает *event_
```

<a id="sym-2000774"></a>

## base::trace_event::TrackEventHandle::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 49 · function

```
TrackEvent * base::trace_event::TrackEventHandle::operator ->() const
```

AST · строки 49–49

```
49 Возвращает event_
```

<a id="sym-2000775"></a>

## base::trace_event::TrackEventHandle::get

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 50 · function

```
TrackEvent * base::trace_event::TrackEventHandle::get() const
```

AST · строки 50–50

```
50 Возвращает event_
```

<a id="sym-2000776"></a>

## base::trace_event::TrackEventHandle::incremental_state

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 52 · function

```
IncrementalState * base::trace_event::TrackEventHandle::incremental_state() const
```

AST · строки 52–52

```
52 Возвращает incremental_state_
```

<a id="sym-2000777"></a>

## base::trace_event::TrackEventHandle::ShouldFilterDebugAnnotations

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 54 · function

```
bool base::trace_event::TrackEventHandle::ShouldFilterDebugAnnotations() const
```

AST · строки 54–56

```
55 Возвращает filter_debug_annotations_
```

<a id="sym-2000778"></a>

## base::trace_event::TracePacketHandle::CompletionListener::~CompletionListener

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 74 · prototype

```
base::trace_event::TracePacketHandle::CompletionListener::~CompletionListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000779"></a>

## base::trace_event::TracePacketHandle::CompletionListener::OnTracePacketCompleted

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 75 · prototype

```
void base::trace_event::TracePacketHandle::CompletionListener::OnTracePacketCompleted()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2000780"></a>

## base::trace_event::TracePacketHandle::TracePacketHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 83 · prototype

```
base::trace_event::TracePacketHandle::TracePacketHandle(PerfettoPacketHandle,CompletionListener *)
```

Комментарий исходника

```
Creates a handle to |packet| which notifies |listener| on the handle's
destruction, i.e. after base has emitted all data into the packet. Note
that |listener| must outlive the TRACE_EVENT call, i.e. cannot be destroyed
until OnTracePacketCompleted() is called. Ownership of both TrackEvent and
the listener remains with the caller.
```

<a id="sym-2000781"></a>

## base::trace_event::TracePacketHandle::TracePacketHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 86 · prototype

```
base::trace_event::TracePacketHandle::TracePacketHandle()
```

Комментарий исходника

```
Creates an invalid handle.
```

<a id="sym-2000782"></a>

## base::trace_event::TracePacketHandle::~TracePacketHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 88 · prototype

```
base::trace_event::TracePacketHandle::~TracePacketHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000783"></a>

## base::trace_event::TracePacketHandle::TracePacketHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 91 · prototype

```
base::trace_event::TracePacketHandle::TracePacketHandle(TracePacketHandle &&)
```

Комментарий исходника

```
Move only.
```

<a id="sym-2000784"></a>

## base::trace_event::TracePacketHandle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 92 · prototype

```
TracePacketHandle & base::trace_event::TracePacketHandle::operator =(TracePacketHandle &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000785"></a>

## base::trace_event::TracePacketHandle::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 94 · function

```
base::trace_event::TracePacketHandle::operator bool() const
```

Границы Ctags · строки 94–94

```
94 Возвращает static_cast<bool>(packet_)
```

<a id="sym-2000786"></a>

## base::trace_event::TracePacketHandle::operator *

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 95 · function

```
TracePacket & base::trace_event::TracePacketHandle::operator *() const
```

Границы Ctags · строки 95–95

```
95 Возвращает *packet_
```

<a id="sym-2000787"></a>

## base::trace_event::TracePacketHandle::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 96 · function

```
TracePacket * base::trace_event::TracePacketHandle::operator ->() const
```

Возвращает результат packet_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает packet_.get()
```

<a id="sym-2000788"></a>

## base::trace_event::TracePacketHandle::get

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 97 · function

```
TracePacket * base::trace_event::TracePacketHandle::get() const
```

Возвращает результат packet_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает packet_.get()
```

<a id="sym-2000789"></a>

## base::trace_event::TracePacketHandle::TakePerfettoHandle

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 99 · function

```
PerfettoPacketHandle base::trace_event::TracePacketHandle::TakePerfettoHandle()
```

Возвращает результат std::move с аргументами packet_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает std::move(packet_)
```

<a id="sym-2000790"></a>

## base::trace_event::EnableTypedTraceEvents

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 113 · prototype

```
BASE_EXPORT void base::trace_event::EnableTypedTraceEvents(PrepareTrackEventFunction typed_event_callback,PrepareTracePacketFunction trace_packet_callback,EmitEmptyTracePacketFunction empty_packet_callback)
```

Комментарий исходника

```
Embedder should call this (only once) to set the callback invoked when a
typed event should be emitted. The callback functions may be executed on any
thread.
```

<a id="sym-2000791"></a>

## base::trace_event::ResetTypedTraceEventsForTesting

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_embedder_support.h, строка 118 · prototype

```
BASE_EXPORT void base::trace_event::ResetTypedTraceEventsForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000792"></a>

## trace_event_internal::CreateTrackEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 94 · prototype

```
base::trace_event::TrackEventHandle BASE_EXPORT trace_event_internal::CreateTrackEvent(char phase,const unsigned char * category_group_enabled,perfetto::StaticString name,base::TimeTicks timestamp,uint64_t track_uuid,bool explicit_track)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000793"></a>

## trace_event_internal::CreateTracePacket

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 101 · prototype

```
base::trace_event::TracePacketHandle BASE_EXPORT trace_event_internal::CreateTracePacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000794"></a>

## trace_event_internal::AddEmptyPacket

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 103 · prototype

```
void BASE_EXPORT trace_event_internal::AddEmptyPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000795"></a>

## trace_event_internal::ShouldEmitTrackDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 105 · prototype

```
bool BASE_EXPORT trace_event_internal::ShouldEmitTrackDescriptor(uint64_t track_uuid,base::trace_event::TrackEventHandle::IncrementalState * incr_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000796"></a>

## trace_event_internal::WriteTrackDescriptor

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 110 · function

```
void trace_event_internal::WriteTrackDescriptor(const TrackType & track)
```

AST · строки 110–116

```
111 Объявляет — base::trace_event::TracePacketHandle packet = CreateTracePacket();
112 Если (!packet)
113   Завершает вызов без значения
114 Вызывает perfetto::internal::TrackRegistry::Get()->SerializeTrack( track, packet.TakePerfettoHandle())
```

<a id="sym-2000797"></a>

## trace_event_internal::AddTypedTraceEventImpl

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 119 · function

```
void trace_event_internal::AddTypedTraceEventImpl(char phase,const unsigned char * category_group_enabled,perfetto::StaticString name,const perfetto::Track & track,base::TimeTicks timestamp,Args &&...args)
```

AST · строки 119–149

```
125 Объявляет — bool emit_track_descriptor = false;
127 Объявляет — bool explicit_track = &track != &kDefaultTrack;
128 Объявляет — base::trace_event::TrackEventHandle track_event = CreateTrackEvent(phase, category_group_enabled, name, timestamp, track.uuid, explicit_track);
131 Если (!track_event)
132   Завершает вызов без значения
134 Если (explicit_track)
135   Вызывает track_event->set_track_uuid(track.uuid)
136   Записывает в emit_track_descriptor значение ShouldEmitTrackDescriptor( track.uuid, track_event.incremental_state())
140 Вызывает perfetto::internal::WriteTrackEventArgs( perfetto::EventContext(track_event.get(), track_event.incremental_state(), track_event.ShouldFilterDebugAnnotations()), std::forward<Args>(args)...)
147 Если (emit_track_descriptor)
148   Вызывает WriteTrackDescriptor(track)
```

<a id="sym-2000798"></a>

## trace_event_internal::AddTypedTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 155 · function

```
void trace_event_internal::AddTypedTraceEvent(char phase,const unsigned char * category_group_enabled,perfetto::StaticString name,TrackType && track,base::TimeTicks timestamp,Args &&...args)
```

AST · строки 155–164

```
161 Вызывает AddTypedTraceEventImpl(phase, category_group_enabled, name, std::forward<TrackType>(track), timestamp, std::forward<Args>(args)...)
```

<a id="sym-2000799"></a>

## trace_event_internal::AddTypedTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 170 · function

```
void trace_event_internal::AddTypedTraceEvent(char phase,const unsigned char * category_group_enabled,perfetto::StaticString name,TrackType && track,Args &&...args)
```

AST · строки 170–178

```
175 Вызывает AddTypedTraceEventImpl(phase, category_group_enabled, name, std::forward<TrackType>(track), base::TimeTicks(), std::forward<Args>(args)...)
```

<a id="sym-2000800"></a>

## trace_event_internal::AddTypedTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 181 · function

```
void trace_event_internal::AddTypedTraceEvent(char phase,const unsigned char * category_group_enabled,perfetto::StaticString name,base::TimeTicks timestamp,Args &&...args)
```

AST · строки 181–188

```
186 Вызывает AddTypedTraceEventImpl(phase, category_group_enabled, name, kDefaultTrack, timestamp, std::forward<Args>(args)...)
```

<a id="sym-2000801"></a>

## trace_event_internal::AddTypedTraceEvent

Source/ThirdParty/WebRTC/5414/Include/base/trace_event/typed_macros_internal.h, строка 191 · function

```
void trace_event_internal::AddTypedTraceEvent(char phase,const unsigned char * category_group_enabled,perfetto::StaticString name,Args &&...args)
```

AST · строки 191–197

```
195 Вызывает AddTypedTraceEventImpl(phase, category_group_enabled, name, kDefaultTrack, base::TimeTicks(), std::forward<Args>(args)...)
```

<a id="sym-2000802"></a>

## base::tracing::PerfettoPlatform::PerfettoPlatform

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_platform.h, строка 32 · prototype

```
base::tracing::PerfettoPlatform::PerfettoPlatform(TaskRunnerType=TaskRunnerType::kThreadPool)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000803"></a>

## base::tracing::PerfettoPlatform::task_runner

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_platform.h, строка 35 · prototype

```
SequencedTaskRunner * base::tracing::PerfettoPlatform::task_runner() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2000804"></a>

## base::tracing::PerfettoPlatform::did_start_task_runner

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_platform.h, строка 36 · function

```
bool base::tracing::PerfettoPlatform::did_start_task_runner() const
```

AST · строки 36–36

```
36 Возвращает did_start_task_runner_
```

<a id="sym-2000805"></a>

## base::tracing::PerfettoPlatform::StartTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_platform.h, строка 37 · prototype

```
void base::tracing::PerfettoPlatform::StartTaskRunner(scoped_refptr<SequencedTaskRunner>)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000806"></a>

## base::tracing::PerfettoPlatform::GetOrCreateThreadLocalObject

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_platform.h, строка 40 · prototype

```
ThreadLocalObject * base::tracing::PerfettoPlatform::GetOrCreateThreadLocalObject()
```

Комментарий исходника

```
perfetto::Platform implementation:
```

<a id="sym-2000807"></a>

## base::tracing::PerfettoPlatform::CreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_platform.h, строка 41 · prototype

```
std::unique_ptr<perfetto::base::TaskRunner> base::tracing::PerfettoPlatform::CreateTaskRunner(const CreateTaskRunnerArgs &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000808"></a>

## base::tracing::PerfettoPlatform::GetCurrentProcessName

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_platform.h, строка 43 · prototype

```
std::string base::tracing::PerfettoPlatform::GetCurrentProcessName()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000809"></a>

## base::tracing::PerfettoTaskRunner::PerfettoTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 30 · prototype

```
base::tracing::PerfettoTaskRunner::PerfettoTaskRunner(scoped_refptr<base::SequencedTaskRunner> task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000810"></a>

## base::tracing::PerfettoTaskRunner::PerfettoTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 33 · prototype

```
base::tracing::PerfettoTaskRunner::PerfettoTaskRunner(const PerfettoTaskRunner &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000811"></a>

## base::tracing::PerfettoTaskRunner::operator =

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 34 · prototype

```
void base::tracing::PerfettoTaskRunner::operator =(const PerfettoTaskRunner &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000812"></a>

## base::tracing::PerfettoTaskRunner::PostTask

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 38 · prototype

```
void base::tracing::PerfettoTaskRunner::PostTask(std::function<void ()> task)
```

Комментарий исходника

```
perfetto::base::TaskRunner implementation. Only called by
the Perfetto implementation itself.
```

<a id="sym-2000813"></a>

## base::tracing::PerfettoTaskRunner::PostDelayedTask

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 39 · prototype

```
void base::tracing::PerfettoTaskRunner::PostDelayedTask(std::function<void ()> task,uint32_t delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000814"></a>

## base::tracing::PerfettoTaskRunner::RunsTasksOnCurrentThread

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 44 · prototype

```
bool base::tracing::PerfettoTaskRunner::RunsTasksOnCurrentThread() const
```

Комментарий исходника

```
This in Chrome would more correctly be called "RunsTasksInCurrentSequence".
Perfetto calls this to determine wheather CommitData requests should be
flushed synchronously. RunsTasksInCurrentSequence is sufficient for that
use case.
```

<a id="sym-2000815"></a>

## base::tracing::PerfettoTaskRunner::SetTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 46 · prototype

```
void base::tracing::PerfettoTaskRunner::SetTaskRunner(scoped_refptr<base::SequencedTaskRunner> task_runner)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000816"></a>

## base::tracing::PerfettoTaskRunner::GetOrCreateTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 47 · prototype

```
scoped_refptr<base::SequencedTaskRunner> base::tracing::PerfettoTaskRunner::GetOrCreateTaskRunner()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000817"></a>

## base::tracing::PerfettoTaskRunner::HasTaskRunner

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 48 · function

```
bool base::tracing::PerfettoTaskRunner::HasTaskRunner() const
```

AST · строки 48–48

```
48 Возвращает !!task_runner_
```

<a id="sym-2000818"></a>

## base::tracing::PerfettoTaskRunner::AddFileDescriptorWatch

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 51 · prototype

```
void base::tracing::PerfettoTaskRunner::AddFileDescriptorWatch(perfetto::base::PlatformHandle,std::function<void ()>)
```

Комментарий исходника

```
These are only used on Android when talking to the system Perfetto service.
```

<a id="sym-2000819"></a>

## base::tracing::PerfettoTaskRunner::RemoveFileDescriptorWatch

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 53 · prototype

```
void base::tracing::PerfettoTaskRunner::RemoveFileDescriptorWatch(perfetto::base::PlatformHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000820"></a>

## base::tracing::PerfettoTaskRunner::ResetTaskRunnerForTesting

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 57 · prototype

```
void base::tracing::PerfettoTaskRunner::ResetTaskRunnerForTesting(scoped_refptr<base::SequencedTaskRunner> task_runner)
```

Комментарий исходника

```
Tests will shut down all task runners in between runs, so we need
to re-create any static instances on each SetUp();
```

<a id="sym-2000821"></a>

## base::tracing::PerfettoTaskRunner::OnDeferredTasksDrainTimer

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 61 · prototype

```
void base::tracing::PerfettoTaskRunner::OnDeferredTasksDrainTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000822"></a>

## base::tracing::PerfettoTaskRunner::FDControllerAndCallback::FDControllerAndCallback

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 76 · prototype

```
base::tracing::PerfettoTaskRunner::FDControllerAndCallback::FDControllerAndCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000823"></a>

## base::tracing::PerfettoTaskRunner::FDControllerAndCallback::~FDControllerAndCallback

Source/ThirdParty/WebRTC/5414/Include/base/tracing/perfetto_task_runner.h, строка 77 · prototype

```
base::tracing::PerfettoTaskRunner::FDControllerAndCallback::~FDControllerAndCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-2000824"></a>

## base::tracing::TraceBootTicksNow

Source/ThirdParty/WebRTC/5414/Include/base/tracing/trace_time.h, строка 30 · prototype

```
int64_t base::tracing::TraceBootTicksNow()
```

Комментарий исходника

```
Returns CLOCK_BOOTTIME on systems that support it, otherwise falls back to
TRACE_TIME_TICKS_NOW().
```

<a id="sym-2000825"></a>

## base::tracing::GetThreadIsInTraceEventTLS

Source/ThirdParty/WebRTC/5414/Include/base/tracing/tracing_tls.h, строка 19 · prototype

```
BASE_EXPORT ThreadLocalBoolean * base::tracing::GetThreadIsInTraceEventTLS()
```

Комментарий исходника

```
Returns a thread-local flag that records whether the calling thread is
running trace event related code. This is used to avoid writing trace events
re-entrantly.
```

<a id="sym-2000826"></a>

## base::tracing::AutoThreadLocalBoolean::AutoThreadLocalBoolean

Source/ThirdParty/WebRTC/5414/Include/base/tracing/tracing_tls.h, строка 25 · function

```
base::tracing::AutoThreadLocalBoolean::AutoThreadLocalBoolean(ThreadLocalBoolean * thread_local_boolean)
```

AST · строки 25–29

```
26 Инициализирует — : thread_local_boolean_(thread_local_boolean)
27 Вызывает DCHECK(!thread_local_boolean_->Get())
28 Вызывает thread_local_boolean_->Set(true)
```

<a id="sym-2000827"></a>

## base::tracing::AutoThreadLocalBoolean::~AutoThreadLocalBoolean

Source/ThirdParty/WebRTC/5414/Include/base/tracing/tracing_tls.h, строка 30 · function

```
base::tracing::AutoThreadLocalBoolean::~AutoThreadLocalBoolean()
```

Передаёт управление thread_local_boolean_->Set с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает thread_local_boolean_->Set(false)
```

<a id="sym-2000828"></a>

## base::tracing::AutoThreadLocalBoolean::AutoThreadLocalBoolean

Source/ThirdParty/WebRTC/5414/Include/base/tracing/tracing_tls.h, строка 31 · prototype

```
base::tracing::AutoThreadLocalBoolean::AutoThreadLocalBoolean(const AutoThreadLocalBoolean &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2000829"></a>

## base::tracing::AutoThreadLocalBoolean::operator =

Source/ThirdParty/WebRTC/5414/Include/base/tracing/tracing_tls.h, строка 32 · prototype

```
AutoThreadLocalBoolean & base::tracing::AutoThreadLocalBoolean::operator =(const AutoThreadLocalBoolean &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2000830"></a>

## base::trait_helpers::Exclude::Filter

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 78 · function

```
EmptyTrait base::trait_helpers::Exclude::Filter(T t)
```

Возвращает результат EmptyTrait без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает EmptyTrait()
```

<a id="sym-2000831"></a>

## base::trait_helpers::Exclude::Filter

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 85 · function

```
T base::trait_helpers::Exclude::Filter(T t)
```

AST · строки 85–87

```
86 Возвращает t
```

<a id="sym-2000832"></a>

## base::trait_helpers::GetTraitFromArg

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 119 · function

```
TraitFilterType base::trait_helpers::GetTraitFromArg(CallFirstTag,ArgType arg)
```

Возвращает результат TraitFilterType с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–121

```
120 Возвращает TraitFilterType(arg)
```

<a id="sym-2000833"></a>

## base::trait_helpers::GetTraitFromArg

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 124 · function

```
InvalidTrait base::trait_helpers::GetTraitFromArg(CallSecondTag,ArgType arg)
```

Возвращает результат InvalidTrait без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает InvalidTrait()
```

<a id="sym-2000834"></a>

## base::trait_helpers::GetTraitFromArgListImpl

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 136 · function

```
TraitFilterType base::trait_helpers::GetTraitFromArgListImpl(CallFirstTag,ArgTypes...args)
```

AST · строки 136–140

```
138 Возвращает std::get<TraitFilterType>(std::make_tuple( GetTraitFromArg<TraitFilterType>(CallFirstTag(), args)...))
```

<a id="sym-2000835"></a>

## base::trait_helpers::GetTraitFromArgListImpl

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 143 · function

```
TraitFilterType base::trait_helpers::GetTraitFromArgListImpl(CallSecondTag,ArgTypes...args)
```

AST · строки 143–148

```
145 Операция — static_assert(std::is_constructible<TraitFilterType>::value, "The traits bag is missing a required trait.");
147 Возвращает TraitFilterType()
```

<a id="sym-2000836"></a>

## base::trait_helpers::GetTraitFromArgList

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 155 · function

```
TraitFilterType::ValueType base::trait_helpers::GetTraitFromArgList(ArgTypes...args)
```

AST · строки 155–162

```
157 Операция — static_assert( count({std::is_constructible<TraitFilterType, ArgTypes>::value...}, true) <= 1, "The traits bag contains multiple traits of the same type.");
161 Возвращает GetTraitFromArgListImpl<TraitFilterType>(CallFirstTag(), args...)
```

<a id="sym-2000837"></a>

## base::trait_helpers::BasicTraitFilter::BasicTraitFilter

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 169 · function

```
base::trait_helpers::BasicTraitFilter::BasicTraitFilter(ValueType v)
```

AST · строки 169–169

```
169 Инициализирует — : value(v)
169 Пустое тело функции.
```

<a id="sym-2000838"></a>

## base::trait_helpers::BasicTraitFilter::operator ValueType

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 171 · function

```
base::trait_helpers::BasicTraitFilter::operator ValueType() const
```

Границы Ctags · строки 171–171

```
171 Возвращает value
```

<a id="sym-2000839"></a>

## base::trait_helpers::EnumTraitFilter::EnumTraitFilter

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 178 · function

```
base::trait_helpers::EnumTraitFilter::EnumTraitFilter()
```

AST · строки 178–178

```
178 Инициализирует — : BasicTraitFilter<ArgType>(DefaultValue)
178 Пустое тело функции.
```

<a id="sym-2000840"></a>

## base::trait_helpers::EnumTraitFilter::EnumTraitFilter

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 179 · function

```
base::trait_helpers::EnumTraitFilter::EnumTraitFilter(ArgType arg)
```

AST · строки 179–179

```
179 Инициализирует — : BasicTraitFilter<ArgType>(arg)
179 Пустое тело функции.
```

<a id="sym-2000841"></a>

## base::trait_helpers::OptionalEnumTraitFilter::OptionalEnumTraitFilter

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 185 · function

```
base::trait_helpers::OptionalEnumTraitFilter::OptionalEnumTraitFilter()
```

AST · строки 185–186

```
186 Инициализирует — : BasicTraitFilter<ArgType, absl::optional<ArgType>>(absl::nullopt)
186 Пустое тело функции.
```

<a id="sym-2000842"></a>

## base::trait_helpers::OptionalEnumTraitFilter::OptionalEnumTraitFilter

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 187 · function

```
base::trait_helpers::OptionalEnumTraitFilter::OptionalEnumTraitFilter(ArgType arg)
```

AST · строки 187–188

```
188 Инициализирует — : BasicTraitFilter<ArgType, absl::optional<ArgType>>(arg)
188 Пустое тело функции.
```

<a id="sym-2000843"></a>

## base::trait_helpers::RequiredEnumTraitFilter::RequiredEnumTraitFilter

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 195 · function

```
base::trait_helpers::RequiredEnumTraitFilter::RequiredEnumTraitFilter(ArgType arg)
```

AST · строки 195–196

```
196 Инициализирует — : BasicTraitFilter<ArgType>(arg)
196 Пустое тело функции.
```

<a id="sym-2000844"></a>

## base::trait_helpers::GetEnum

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 226 · function

```
Enum base::trait_helpers::GetEnum(Args...args)
```

AST · строки 226–228

```
227 Возвращает GetTraitFromArgList<RequiredEnumTraitFilter<Enum>>(args...)
```

<a id="sym-2000845"></a>

## base::trait_helpers::GetEnum

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 232 · function

```
Enum base::trait_helpers::GetEnum(Args...args)
```

AST · строки 232–234

```
233 Возвращает GetTraitFromArgList<EnumTraitFilter<Enum, DefaultValue>>(args...)
```

<a id="sym-2000846"></a>

## base::trait_helpers::GetOptionalEnum

Source/ThirdParty/WebRTC/5414/Include/base/traits_bag.h, строка 239 · function

```
absl::optional<Enum> base::trait_helpers::GetOptionalEnum(Args...args)
```

AST · строки 239–241

```
240 Возвращает GetTraitFromArgList<OptionalEnumTraitFilter<Enum>>(args...)
```

<a id="sym-2000847"></a>

## base::DispatchToMethodImpl

Source/ThirdParty/WebRTC/5414/Include/base/tuple.h, строка 48 · function

```
void base::DispatchToMethodImpl(const ObjT & obj,Method method,Tuple && args,std::index_sequence<Ns...>)
```

AST с фрагментами · строки 48–53

```
52 Вызывает (obj->*method)(std::get<Ns>(std::forward<Tuple>(args))...)
```

<a id="sym-2000848"></a>

## base::DispatchToMethod

Source/ThirdParty/WebRTC/5414/Include/base/tuple.h, строка 56 · function

```
void base::DispatchToMethod(const ObjT & obj,Method method,Tuple && args)
```

AST · строки 56–62

```
59 Объявляет — constexpr size_t size = std::tuple_size<std::decay_t<Tuple>>::value;
60 Вызывает DispatchToMethodImpl(obj, method, std::forward<Tuple>(args), std::make_index_sequence<size>())
```

<a id="sym-2000849"></a>

## base::DispatchToFunctionImpl

Source/ThirdParty/WebRTC/5414/Include/base/tuple.h, строка 67 · function

```
void base::DispatchToFunctionImpl(Function function,Tuple && args,std::index_sequence<Ns...>)
```

AST · строки 67–71

```
70 Вызывает (*function)(std::get<Ns>(std::forward<Tuple>(args))...)
```

<a id="sym-2000850"></a>

## base::DispatchToFunction

Source/ThirdParty/WebRTC/5414/Include/base/tuple.h, строка 74 · function

```
void base::DispatchToFunction(Function function,Tuple && args)
```

AST · строки 74–78

```
75 Объявляет — constexpr size_t size = std::tuple_size<std::decay_t<Tuple>>::value;
76 Вызывает DispatchToFunctionImpl(function, std::forward<Tuple>(args), std::make_index_sequence<size>())
```

<a id="sym-2000851"></a>

## base::DispatchToMethodImpl

Source/ThirdParty/WebRTC/5414/Include/base/tuple.h, строка 88 · function

```
void base::DispatchToMethodImpl(const ObjT & obj,Method method,InTuple && in,OutTuple * out,std::index_sequence<InNs...>,std::index_sequence<OutNs...>)
```

AST с фрагментами · строки 88–96

```
94 Вызывает (obj->*method)(std::get<InNs>(std::forward<InTuple>(in))..., &std::get<OutNs>(*out)...)
```

<a id="sym-2000852"></a>

## base::DispatchToMethod

Source/ThirdParty/WebRTC/5414/Include/base/tuple.h, строка 99 · function

```
void base::DispatchToMethod(const ObjT & obj,Method method,InTuple && in,OutTuple * out)
```

AST · строки 99–108

```
103 Объявляет — constexpr size_t in_size = std::tuple_size<std::decay_t<InTuple>>::value;
104 Объявляет — constexpr size_t out_size = std::tuple_size<OutTuple>::value;
105 Вызывает DispatchToMethodImpl(obj, method, std::forward<InTuple>(in), out, std::make_index_sequence<in_size>(), std::make_index_sequence<out_size>())
```

<a id="sym-2000853"></a>

## base::to_underlying

Source/ThirdParty/WebRTC/5414/Include/base/types/cxx23_to_underlying.h, строка 19 · function

```
>> std::underlying_type_t<EnumT> base::to_underlying(EnumT e)
```

AST · строки 19–21

```
20 Возвращает static_cast<std::underlying_type_t<EnumT>>(e)
```

<a id="sym-2000854"></a>

## base::ok::ok

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 122 · function

```
base::ok::ok(U && val)
```

AST · строки 122–122

```
122 Инициализирует — : value_(std::forward<U>(val))
122 Пустое тело функции.
```

<a id="sym-2000855"></a>

## base::ok::ok

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 125 · function

```
base::ok::ok(absl::in_place_t,Args &&...args)
```

AST · строки 125–126

```
126 Инициализирует — : value_(std::forward<Args>(args)...)
126 Пустое тело функции.
```

<a id="sym-2000856"></a>

## base::ok::ok

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 129 · function

```
base::ok::ok(absl::in_place_t,std::initializer_list<U> il,Args &&...args)
```

AST · строки 129–132

```
132 Инициализирует — : value_(il, std::forward<Args>(args)...)
132 Пустое тело функции.
```

<a id="sym-2000857"></a>

## base::ok::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 134 · function

```
T & base::ok::value()
```

Границы Ctags · строки 134–134

```
134 Возвращает value_
```

<a id="sym-2000858"></a>

## base::ok::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 135 · function

```
const T & base::ok::value() const
```

Границы Ctags · строки 135–135

```
135 Возвращает value_
```

<a id="sym-2000859"></a>

## base::ok::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 136 · function

```
T && base::ok::value()
```

Границы Ctags · строки 136–136

```
136 Возвращает std::move(value())
```

<a id="sym-2000860"></a>

## base::ok::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 137 · function

```
const T && base::ok::value() const
```

Границы Ctags · строки 137–137

```
137 Возвращает std::move(value())
```

<a id="sym-2000861"></a>

## base::ok::swap

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 139 · function

```
void base::ok::swap(ok & other)
```

AST · строки 139–142

```
140 Объявляет — using std::swap;
141 Вызывает swap(value(), other.value())
```

<a id="sym-2000862"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 144 · function

```
void base::swap(ok & x,ok & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 144–144

```
144 Вызывает x.swap(y)
```

<a id="sym-2000863"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 151 · function

```
bool base::operator ==(const ok<T> & lhs,const ok<U> & rhs)
```

AST · строки 151–153

```
152 Возвращает lhs.value() == rhs.value()
```

<a id="sym-2000864"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 156 · function

```
bool base::operator !=(const ok<T> & lhs,const ok<U> & rhs)
```

AST · строки 156–158

```
157 Возвращает !(lhs == rhs)
```

<a id="sym-2000865"></a>

## base::ok

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 161 · prototype

```
base::ok(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000866"></a>

## base::unexpected::unexpected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 171 · function

```
base::unexpected::unexpected(Err && err)
```

AST · строки 171–172

```
172 Инициализирует — : error_(std::forward<Err>(err))
172 Пустое тело функции.
```

<a id="sym-2000867"></a>

## base::unexpected::unexpected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 175 · function

```
base::unexpected::unexpected(absl::in_place_t,Args &&...args)
```

AST · строки 175–176

```
176 Инициализирует — : error_(std::forward<Args>(args)...)
176 Пустое тело функции.
```

<a id="sym-2000868"></a>

## base::unexpected::unexpected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 179 · function

```
base::unexpected::unexpected(absl::in_place_t,std::initializer_list<U> il,Args &&...args)
```

AST · строки 179–182

```
182 Инициализирует — : error_(il, std::forward<Args>(args)...)
182 Пустое тело функции.
```

<a id="sym-2000869"></a>

## base::unexpected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 185 · function

```
E & base::unexpected::error()
```

Границы Ctags · строки 185–185

```
185 Возвращает error_
```

<a id="sym-2000870"></a>

## base::unexpected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 186 · function

```
const E & base::unexpected::error() const
```

Границы Ctags · строки 186–186

```
186 Возвращает error_
```

<a id="sym-2000871"></a>

## base::unexpected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 187 · function

```
E && base::unexpected::error()
```

Границы Ctags · строки 187–187

```
187 Возвращает std::move(error())
```

<a id="sym-2000872"></a>

## base::unexpected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 188 · function

```
const E && base::unexpected::error() const
```

Границы Ctags · строки 188–188

```
188 Возвращает std::move(error())
```

<a id="sym-2000873"></a>

## base::unexpected::swap

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 191 · function

```
void base::unexpected::swap(unexpected & other)
```

AST · строки 191–194

```
192 Объявляет — using std::swap;
193 Вызывает swap(error(), other.error())
```

<a id="sym-2000874"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 196 · function

```
void base::swap(unexpected & x,unexpected & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 196–198

```
197 Вызывает x.swap(y)
```

<a id="sym-2000875"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 206 · function

```
bool base::operator ==(const unexpected<E> & lhs,const unexpected<G> & rhs)
```

AST · строки 206–209

```
208 Возвращает lhs.error() == rhs.error()
```

<a id="sym-2000876"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 212 · function

```
bool base::operator !=(const unexpected<E> & lhs,const unexpected<G> & rhs)
```

AST · строки 212–215

```
214 Возвращает !(lhs == rhs)
```

<a id="sym-2000877"></a>

## base::unexpected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 218 · prototype

```
base::unexpected(E)
```

Реализация для этой записи пока не установлена.

<a id="sym-2000878"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 241 · prototype

```
base::expected::expected()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000879"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 249 · function

```
base::expected::expected(const expected<U,G> & rhs)
```

AST · строки 249–250

```
250 Инициализирует — : impl_(rhs.impl_)
250 Пустое тело функции.
```

<a id="sym-2000880"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 256 · function

```
base::expected::expected(const expected<U,G> & rhs)
```

AST · строки 256–257

```
257 Инициализирует — : impl_(rhs.impl_)
257 Пустое тело функции.
```

<a id="sym-2000881"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 262 · function

```
base::expected::expected(expected<U,G> && rhs)
```

AST · строки 262–263

```
263 Инициализирует — : impl_(std::move(rhs.impl_))
263 Пустое тело функции.
```

<a id="sym-2000882"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 269 · function

```
base::expected::expected(expected<U,G> && rhs)
```

AST · строки 269–270

```
270 Инициализирует — : impl_(std::move(rhs.impl_))
270 Пустое тело функции.
```

<a id="sym-2000883"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 277 · function

```
base::expected::expected(U && v)
```

AST · строки 277–278

```
278 Инициализирует — : impl_(kValTag, std::forward<U>(v))
278 Пустое тело функции.
```

<a id="sym-2000884"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 283 · function

```
base::expected::expected(U && v)
```

AST · строки 283–284

```
284 Инициализирует — : impl_(kValTag, std::forward<U>(v))
284 Пустое тело функции.
```

<a id="sym-2000885"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 287 · function

```
base::expected::expected(const ok<U> & o)
```

AST · строки 287–288

```
288 Инициализирует — : impl_(kValTag, o.value())
288 Пустое тело функции.
```

<a id="sym-2000886"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 292 · function

```
base::expected::expected(const ok<U> & o)
```

AST · строки 292–293

```
293 Инициализирует — : impl_(kValTag, o.value())
293 Пустое тело функции.
```

<a id="sym-2000887"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 296 · function

```
base::expected::expected(ok<U> && o)
```

AST · строки 296–297

```
297 Инициализирует — : impl_(kValTag, std::move(o.value()))
297 Пустое тело функции.
```

<a id="sym-2000888"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 301 · function

```
base::expected::expected(ok<U> && o)
```

AST · строки 301–302

```
302 Инициализирует — : impl_(kValTag, std::move(o.value()))
302 Пустое тело функции.
```

<a id="sym-2000889"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 305 · function

```
base::expected::expected(const unexpected<G> & e)
```

AST · строки 305–306

```
306 Инициализирует — : impl_(kErrTag, e.error())
306 Пустое тело функции.
```

<a id="sym-2000890"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 310 · function

```
base::expected::expected(const unexpected<G> & e)
```

AST · строки 310–311

```
311 Инициализирует — : impl_(kErrTag, e.error())
311 Пустое тело функции.
```

<a id="sym-2000891"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 314 · function

```
base::expected::expected(unexpected<G> && e)
```

AST · строки 314–315

```
315 Инициализирует — : impl_(kErrTag, std::move(e.error()))
315 Пустое тело функции.
```

<a id="sym-2000892"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 319 · function

```
base::expected::expected(unexpected<G> && e)
```

AST · строки 319–320

```
320 Инициализирует — : impl_(kErrTag, std::move(e.error()))
320 Пустое тело функции.
```

<a id="sym-2000893"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 323 · function

```
base::expected::expected(absl::in_place_t,Args &&...args)
```

AST · строки 323–324

```
324 Инициализирует — : impl_(kValTag, std::forward<Args>(args)...)
324 Пустое тело функции.
```

<a id="sym-2000894"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 327 · function

```
base::expected::expected(absl::in_place_t,std::initializer_list<U> il,Args &&...args)
```

AST · строки 327–330

```
330 Инициализирует — : impl_(kValTag, il, std::forward<Args>(args)...)
330 Пустое тело функции.
```

<a id="sym-2000895"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 333 · function

```
base::expected::expected(unexpect_t,Args &&...args)
```

AST · строки 333–334

```
334 Инициализирует — : impl_(kErrTag, std::forward<Args>(args)...)
334 Пустое тело функции.
```

<a id="sym-2000896"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 337 · function

```
base::expected::expected(unexpect_t,std::initializer_list<U> il,Args &&...args)
```

AST · строки 337–340

```
340 Инициализирует — : impl_(kErrTag, il, std::forward<Args>(args)...)
340 Пустое тело функции.
```

<a id="sym-2000897"></a>

## base::expected::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 344 · function

```
expected & base::expected::operator =(U && v)
```

Границы Ctags · строки 344–347

```
345 Вызывает emplace(std::forward<U>(v))
346 Возвращает *this
```

<a id="sym-2000898"></a>

## base::expected::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 350 · function

```
expected & base::expected::operator =(const ok<U> & o)
```

Границы Ctags · строки 350–353

```
351 Вызывает emplace(o.value())
352 Возвращает *this
```

<a id="sym-2000899"></a>

## base::expected::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 356 · function

```
expected & base::expected::operator =(ok<U> && o)
```

Границы Ctags · строки 356–359

```
357 Вызывает emplace(std::move(o.value()))
358 Возвращает *this
```

<a id="sym-2000900"></a>

## base::expected::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 362 · function

```
expected & base::expected::operator =(const unexpected<G> & e)
```

Границы Ctags · строки 362–365

```
363 Вызывает impl_.emplace_error(e.error())
364 Возвращает *this
```

<a id="sym-2000901"></a>

## base::expected::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 368 · function

```
expected & base::expected::operator =(unexpected<G> && e)
```

Границы Ctags · строки 368–371

```
369 Вызывает impl_.emplace_error(std::move(e.error()))
370 Возвращает *this
```

<a id="sym-2000902"></a>

## base::expected::emplace

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 374 · function

```
T & base::expected::emplace(Args &&...args)
```

Границы Ctags · строки 374–376

```
375 Возвращает impl_.emplace_value(std::forward<Args>(args)...)
```

<a id="sym-2000903"></a>

## base::expected::emplace

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 379 · function

```
T & base::expected::emplace(std::initializer_list<U> il,Args &&...args)
```

Границы Ctags · строки 379–381

```
380 Возвращает impl_.emplace_value(il, std::forward<Args>(args)...)
```

<a id="sym-2000904"></a>

## base::expected::swap

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 384 · function

```
void base::expected::swap(expected & rhs)
```

Передаёт управление impl_.swap с аргументами rhs.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 384–384

```
384 Вызывает impl_.swap(rhs.impl_)
```

<a id="sym-2000905"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 385 · function

```
void base::swap(expected & x,expected & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 385–385

```
385 Вызывает x.swap(y)
```

<a id="sym-2000906"></a>

## base::expected::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 388 · function

```
T * base::expected::operator ->()
```

AST · строки 388–388

```
388 Возвращает std::addressof(value())
```

<a id="sym-2000907"></a>

## base::expected::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 389 · function

```
const T * base::expected::operator ->() const
```

AST · строки 389–391

```
390 Возвращает std::addressof(value())
```

<a id="sym-2000908"></a>

## base::expected::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 393 · function

```
T & base::expected::operator *()
```

Возвращает результат value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 393–393

```
393 Возвращает value()
```

<a id="sym-2000909"></a>

## base::expected::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 394 · function

```
const T & base::expected::operator *() const
```

Возвращает результат value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 394–394

```
394 Возвращает value()
```

<a id="sym-2000910"></a>

## base::expected::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 395 · function

```
T && base::expected::operator *()
```

Границы Ctags · строки 395–395

```
395 Возвращает std::move(value())
```

<a id="sym-2000911"></a>

## base::expected::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 396 · function

```
const T && base::expected::operator *() const
```

Границы Ctags · строки 396–398

```
397 Возвращает std::move(value())
```

<a id="sym-2000912"></a>

## base::expected::has_value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 403 · function

```
bool base::expected::has_value() const
```

Возвращает результат impl_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает impl_.has_value()
```

<a id="sym-2000913"></a>

## base::expected::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 405 · function

```
T & base::expected::value()
```

Возвращает результат impl_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 405–405

```
405 Возвращает impl_.value()
```

<a id="sym-2000914"></a>

## base::expected::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 406 · function

```
const T & base::expected::value() const
```

Возвращает результат impl_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 406–406

```
406 Возвращает impl_.value()
```

<a id="sym-2000915"></a>

## base::expected::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 407 · function

```
T && base::expected::value()
```

Границы Ctags · строки 407–407

```
407 Возвращает std::move(value())
```

<a id="sym-2000916"></a>

## base::expected::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 408 · function

```
const T && base::expected::value() const
```

Границы Ctags · строки 408–408

```
408 Возвращает std::move(value())
```

<a id="sym-2000917"></a>

## base::expected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 410 · function

```
E & base::expected::error()
```

Возвращает результат impl_.error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 410–410

```
410 Возвращает impl_.error()
```

<a id="sym-2000918"></a>

## base::expected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 411 · function

```
const E & base::expected::error() const
```

Возвращает результат impl_.error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 411–411

```
411 Возвращает impl_.error()
```

<a id="sym-2000919"></a>

## base::expected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 412 · function

```
E && base::expected::error()
```

Границы Ctags · строки 412–412

```
412 Возвращает std::move(error())
```

<a id="sym-2000920"></a>

## base::expected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 413 · function

```
const E && base::expected::error() const
```

Границы Ctags · строки 413–413

```
413 Возвращает std::move(error())
```

<a id="sym-2000921"></a>

## base::expected::value_or

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 416 · function

```
T base::expected::value_or(U && v) const
```

AST · строки 416–422

```
417 Операция — static_assert(std::is_copy_constructible_v<T>, "expected<T, E>::value_or: T must be copy constructible");
419 Операция — static_assert(std::is_convertible_v<U&&, T>, "expected<T, E>::value_or: U must be convertible to T");
421 Возвращает has_value() ? value() : static_cast<T>(std::forward<U>(v))
```

<a id="sym-2000922"></a>

## base::expected::value_or

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 425 · function

```
T base::expected::value_or(U && v)
```

AST · строки 425–432

```
426 Операция — static_assert(std::is_move_constructible_v<T>, "expected<T, E>::value_or: T must be move constructible");
428 Операция — static_assert(std::is_convertible_v<U&&, T>, "expected<T, E>::value_or: U must be convertible to T");
430 Возвращает has_value() ? std::move(value()) : static_cast<T>(std::forward<U>(v))
```

<a id="sym-2000923"></a>

## base::expected::error_or

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 435 · function

```
E base::expected::error_or(G && e) const
```

AST · строки 435–441

```
436 Операция — static_assert(std::is_copy_constructible_v<E>, "expected<T, E>::error_or: E must be copy constructible");
438 Операция — static_assert(std::is_convertible_v<G&&, E>, "expected<T, E>::error_or: G must be convertible to E");
440 Возвращает has_value() ? static_cast<E>(std::forward<G>(e)) : error()
```

<a id="sym-2000924"></a>

## base::expected::error_or

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 444 · function

```
E base::expected::error_or(G && e)
```

AST · строки 444–451

```
445 Операция — static_assert(std::is_move_constructible_v<E>, "expected<T, E>::error_or: E must be move constructible");
447 Операция — static_assert(std::is_convertible_v<G&&, E>, "expected<T, E>::error_or: G must be convertible to E");
449 Возвращает has_value() ? static_cast<E>(std::forward<G>(e)) : std::move(error())
```

<a id="sym-2000925"></a>

## base::expected::and_then

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 473 · function

```
auto base::expected::and_then(F && f)
```

AST · строки 473–475

```
474 Возвращает internal::AndThen(*this, std::forward<F>(f))
```

<a id="sym-2000926"></a>

## base::expected::and_then

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 480 · function

```
auto base::expected::and_then(F && f) const
```

AST · строки 480–482

```
481 Возвращает internal::AndThen(*this, std::forward<F>(f))
```

<a id="sym-2000927"></a>

## base::expected::and_then

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 487 · function

```
auto base::expected::and_then(F && f)
```

AST · строки 487–489

```
488 Возвращает internal::AndThen(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000928"></a>

## base::expected::and_then

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 494 · function

```
auto base::expected::and_then(F && f) const
```

AST · строки 494–496

```
495 Возвращает internal::AndThen(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000929"></a>

## base::expected::or_else

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 513 · function

```
auto base::expected::or_else(F && f)
```

AST · строки 513–515

```
514 Возвращает internal::OrElse(*this, std::forward<F>(f))
```

<a id="sym-2000930"></a>

## base::expected::or_else

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 520 · function

```
auto base::expected::or_else(F && f) const
```

AST · строки 520–522

```
521 Возвращает internal::OrElse(*this, std::forward<F>(f))
```

<a id="sym-2000931"></a>

## base::expected::or_else

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 527 · function

```
auto base::expected::or_else(F && f)
```

AST · строки 527–529

```
528 Возвращает internal::OrElse(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000932"></a>

## base::expected::or_else

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 534 · function

```
auto base::expected::or_else(F && f) const
```

AST · строки 534–536

```
535 Возвращает internal::OrElse(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000933"></a>

## base::expected::transform

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 541 · function

```
auto base::expected::transform(F && f)
```

AST · строки 541–543

```
542 Возвращает internal::Transform(*this, std::forward<F>(f))
```

<a id="sym-2000934"></a>

## base::expected::transform

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 562 · function

```
auto base::expected::transform(F && f) const
```

AST · строки 562–564

```
563 Возвращает internal::Transform(*this, std::forward<F>(f))
```

<a id="sym-2000935"></a>

## base::expected::transform

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 569 · function

```
auto base::expected::transform(F && f)
```

AST · строки 569–571

```
570 Возвращает internal::Transform(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000936"></a>

## base::expected::transform

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 576 · function

```
auto base::expected::transform(F && f) const
```

AST · строки 576–578

```
577 Возвращает internal::Transform(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000937"></a>

## base::expected::transform_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 597 · function

```
auto base::expected::transform_error(F && f)
```

AST · строки 597–599

```
598 Возвращает internal::TransformError(*this, std::forward<F>(f))
```

<a id="sym-2000938"></a>

## base::expected::transform_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 604 · function

```
auto base::expected::transform_error(F && f) const
```

AST · строки 604–606

```
605 Возвращает internal::TransformError(*this, std::forward<F>(f))
```

<a id="sym-2000939"></a>

## base::expected::transform_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 611 · function

```
auto base::expected::transform_error(F && f)
```

AST · строки 611–613

```
612 Возвращает internal::TransformError(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000940"></a>

## base::expected::transform_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 618 · function

```
auto base::expected::transform_error(F && f) const
```

AST · строки 618–620

```
619 Возвращает internal::TransformError(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000941"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 650 · prototype

```
base::expected::expected()
```

Явное объявление · строки 650–650

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000942"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 657 · function

```
base::expected::expected(const expected<U,G> & rhs)
```

AST · строки 657–658

```
658 Инициализирует — : impl_(rhs.impl_)
658 Пустое тело функции.
```

<a id="sym-2000943"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 664 · function

```
base::expected::expected(const expected<U,G> & rhs)
```

AST · строки 664–665

```
665 Инициализирует — : impl_(rhs.impl_)
665 Пустое тело функции.
```

<a id="sym-2000944"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 670 · function

```
base::expected::expected(expected<U,G> && rhs)
```

AST · строки 670–671

```
671 Инициализирует — : impl_(std::move(rhs.impl_))
671 Пустое тело функции.
```

<a id="sym-2000945"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 677 · function

```
base::expected::expected(expected<U,G> && rhs)
```

AST · строки 677–678

```
678 Инициализирует — : impl_(std::move(rhs.impl_))
678 Пустое тело функции.
```

<a id="sym-2000946"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 681 · function

```
base::expected::expected(const unexpected<G> & e)
```

AST · строки 681–682

```
682 Инициализирует — : impl_(kErrTag, e.error())
682 Пустое тело функции.
```

<a id="sym-2000947"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 686 · function

```
base::expected::expected(const unexpected<G> & e)
```

AST · строки 686–687

```
687 Инициализирует — : impl_(kErrTag, e.error())
687 Пустое тело функции.
```

<a id="sym-2000948"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 690 · function

```
base::expected::expected(unexpected<G> && e)
```

AST · строки 690–691

```
691 Инициализирует — : impl_(kErrTag, std::move(e.error()))
691 Пустое тело функции.
```

<a id="sym-2000949"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 695 · function

```
base::expected::expected(unexpected<G> && e)
```

AST · строки 695–696

```
696 Инициализирует — : impl_(kErrTag, std::move(e.error()))
696 Пустое тело функции.
```

<a id="sym-2000950"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 698 · function

```
base::expected::expected(absl::in_place_t)
```

AST · строки 698–698

```
698 Пустое тело функции.
```

<a id="sym-2000951"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 701 · function

```
base::expected::expected(unexpect_t,Args &&...args)
```

AST · строки 701–702

```
702 Инициализирует — : impl_(kErrTag, std::forward<Args>(args)...)
702 Пустое тело функции.
```

<a id="sym-2000952"></a>

## base::expected::expected

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 705 · function

```
base::expected::expected(unexpect_t,std::initializer_list<U> il,Args &&...args)
```

AST · строки 705–708

```
708 Инициализирует — : impl_(kErrTag, il, std::forward<Args>(args)...)
708 Пустое тело функции.
```

<a id="sym-2000953"></a>

## base::expected::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 712 · function

```
expected & base::expected::operator =(const unexpected<G> & e)
```

Границы Ctags · строки 712–715

```
713 Вызывает impl_.emplace_error(e.error())
714 Возвращает *this
```

<a id="sym-2000954"></a>

## base::expected::operator =

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 718 · function

```
expected & base::expected::operator =(unexpected<G> && e)
```

Границы Ctags · строки 718–721

```
719 Вызывает impl_.emplace_error(std::move(e.error()))
720 Возвращает *this
```

<a id="sym-2000955"></a>

## base::expected::emplace

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 723 · function

```
void base::expected::emplace()
```

Передаёт управление impl_.emplace_value без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 723–723

```
723 Вызывает impl_.emplace_value()
```

<a id="sym-2000956"></a>

## base::expected::swap

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 726 · function

```
void base::expected::swap(expected & rhs)
```

Передаёт управление impl_.swap с аргументами rhs.impl_. Сам вызов записан как отдельная инструкция.

AST · строки 726–726

```
726 Вызывает impl_.swap(rhs.impl_)
```

<a id="sym-2000957"></a>

## base::swap

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 727 · function

```
void base::swap(expected & x,expected & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 727–727

```
727 Вызывает x.swap(y)
```

<a id="sym-2000958"></a>

## base::expected::has_value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 732 · function

```
bool base::expected::has_value() const
```

Возвращает результат impl_.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–732

```
732 Возвращает impl_.has_value()
```

<a id="sym-2000959"></a>

## base::expected::operator *

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 734 · function

```
void base::expected::operator *() const
```

AST · строки 734–734

```
734 Вызывает CHECK(has_value())
```

<a id="sym-2000960"></a>

## base::expected::value

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 735 · function

```
void base::expected::value() const
```

AST · строки 735–735

```
735 Вызывает CHECK(has_value())
```

<a id="sym-2000961"></a>

## base::expected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 737 · function

```
E & base::expected::error()
```

Возвращает результат impl_.error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 737–737

```
737 Возвращает impl_.error()
```

<a id="sym-2000962"></a>

## base::expected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 738 · function

```
const E & base::expected::error() const
```

Возвращает результат impl_.error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 738–738

```
738 Возвращает impl_.error()
```

<a id="sym-2000963"></a>

## base::expected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 739 · function

```
E && base::expected::error()
```

Границы Ctags · строки 739–739

```
739 Возвращает std::move(error())
```

<a id="sym-2000964"></a>

## base::expected::error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 740 · function

```
const E && base::expected::error() const
```

Границы Ctags · строки 740–740

```
740 Возвращает std::move(error())
```

<a id="sym-2000965"></a>

## base::expected::error_or

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 743 · function

```
E base::expected::error_or(G && e) const
```

AST · строки 743–749

```
744 Операция — static_assert(std::is_copy_constructible_v<E>, "expected<T, E>::error_or: E must be copy constructible");
746 Операция — static_assert(std::is_convertible_v<G&&, E>, "expected<T, E>::error_or: G must be convertible to E");
748 Возвращает has_value() ? static_cast<E>(std::forward<G>(e)) : error()
```

<a id="sym-2000966"></a>

## base::expected::error_or

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 752 · function

```
E base::expected::error_or(G && e)
```

AST · строки 752–759

```
753 Операция — static_assert(std::is_move_constructible_v<E>, "expected<T, E>::error_or: E must be move constructible");
755 Операция — static_assert(std::is_convertible_v<G&&, E>, "expected<T, E>::error_or: G must be convertible to E");
757 Возвращает has_value() ? static_cast<E>(std::forward<G>(e)) : std::move(error())
```

<a id="sym-2000967"></a>

## base::expected::and_then

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 783 · function

```
auto base::expected::and_then(F && f)
```

AST · строки 783–785

```
784 Возвращает internal::AndThen(*this, std::forward<F>(f))
```

<a id="sym-2000968"></a>

## base::expected::and_then

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 790 · function

```
auto base::expected::and_then(F && f) const
```

AST · строки 790–792

```
791 Возвращает internal::AndThen(*this, std::forward<F>(f))
```

<a id="sym-2000969"></a>

## base::expected::and_then

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 797 · function

```
auto base::expected::and_then(F && f)
```

AST · строки 797–799

```
798 Возвращает internal::AndThen(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000970"></a>

## base::expected::and_then

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 804 · function

```
auto base::expected::and_then(F && f) const
```

AST · строки 804–806

```
805 Возвращает internal::AndThen(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000971"></a>

## base::expected::or_else

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 820 · function

```
auto base::expected::or_else(F && f)
```

AST · строки 820–822

```
821 Возвращает internal::OrElse(*this, std::forward<F>(f))
```

<a id="sym-2000972"></a>

## base::expected::or_else

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 825 · function

```
auto base::expected::or_else(F && f) const
```

AST · строки 825–827

```
826 Возвращает internal::OrElse(*this, std::forward<F>(f))
```

<a id="sym-2000973"></a>

## base::expected::or_else

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 830 · function

```
auto base::expected::or_else(F && f)
```

AST · строки 830–832

```
831 Возвращает internal::OrElse(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000974"></a>

## base::expected::or_else

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 835 · function

```
auto base::expected::or_else(F && f) const
```

AST · строки 835–837

```
836 Возвращает internal::OrElse(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000975"></a>

## base::expected::transform

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 856 · function

```
auto base::expected::transform(F && f)
```

AST · строки 856–858

```
857 Возвращает internal::Transform(*this, std::forward<F>(f))
```

<a id="sym-2000976"></a>

## base::expected::transform

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 863 · function

```
auto base::expected::transform(F && f) const
```

AST · строки 863–865

```
864 Возвращает internal::Transform(*this, std::forward<F>(f))
```

<a id="sym-2000977"></a>

## base::expected::transform

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 870 · function

```
auto base::expected::transform(F && f)
```

AST · строки 870–872

```
871 Возвращает internal::Transform(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000978"></a>

## base::expected::transform

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 877 · function

```
auto base::expected::transform(F && f) const
```

AST · строки 877–879

```
878 Возвращает internal::Transform(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000979"></a>

## base::expected::transform_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 896 · function

```
auto base::expected::transform_error(F && f)
```

AST · строки 896–898

```
897 Возвращает internal::TransformError(*this, std::forward<F>(f))
```

<a id="sym-2000980"></a>

## base::expected::transform_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 901 · function

```
auto base::expected::transform_error(F && f) const
```

AST · строки 901–903

```
902 Возвращает internal::TransformError(*this, std::forward<F>(f))
```

<a id="sym-2000981"></a>

## base::expected::transform_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 906 · function

```
auto base::expected::transform_error(F && f)
```

AST · строки 906–908

```
907 Возвращает internal::TransformError(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000982"></a>

## base::expected::transform_error

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 911 · function

```
auto base::expected::transform_error(F && f) const
```

AST · строки 911–913

```
912 Возвращает internal::TransformError(std::move(*this), std::forward<F>(f))
```

<a id="sym-2000983"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 926 · function

```
bool base::operator ==(const expected<T,E,IsVoid> & x,const expected<U,G,IsVoid> & y)
```

AST · строки 926–939

```
928 Объявляет — auto equal_values = [](const auto& x, const auto& y) { // Values for expected void types always compare equal. if constexpr (IsVoid) { return true; } else { return x.value() == y.value(); } };
937 Возвращает x.has_value() == y.has_value() && (x.has_value() ? equal_values(x, y) : x.error() == y.error())
```

<a id="sym-2000984"></a>

## base::operator ==::__anon15d9825b0102

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 928 · function

```
base::operator ==::__anon15d9825b0102(const auto& x, const auto& y)
```

Лямбда AST · строки 928–935

```
928 Захват лямбды — []
930 Если (IsVoid)
931   Возвращает true
932 Иначе
933   Возвращает x.value() == y.value()
```

<a id="sym-2000985"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 942 · function

```
bool base::operator ==(const expected<T,E> & x,const U & v)
```

AST · строки 942–944

```
943 Возвращает x.has_value() && x.value() == v
```

<a id="sym-2000986"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 947 · function

```
bool base::operator ==(const U & v,const expected<T,E> & x)
```

Результат определяет оператор == для левого операнда x и правого операнда v.

AST · строки 947–949

```
948 Возвращает x == v
```

<a id="sym-2000987"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 952 · function

```
bool base::operator ==(const expected<T,E> & x,const ok<U> & o)
```

AST · строки 952–954

```
953 Возвращает x.has_value() && x.value() == o.value()
```

<a id="sym-2000988"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 957 · function

```
bool base::operator ==(const ok<U> & o,const expected<T,E> & x)
```

Результат определяет оператор == для левого операнда x и правого операнда o.

AST · строки 957–959

```
958 Возвращает x == o
```

<a id="sym-2000989"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 962 · function

```
bool base::operator ==(const expected<T,E> & x,const unexpected<G> & e)
```

AST · строки 962–965

```
964 Возвращает !x.has_value() && x.error() == e.error()
```

<a id="sym-2000990"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 968 · function

```
bool base::operator ==(const unexpected<G> & e,const expected<T,E> & x)
```

Результат определяет оператор == для левого операнда x и правого операнда e.

AST · строки 968–971

```
970 Возвращает x == e
```

<a id="sym-2000991"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 974 · function

```
bool base::operator !=(const expected<T,E,IsVoid> & x,const expected<U,G,IsVoid> & y)
```

AST · строки 974–977

```
976 Возвращает !(x == y)
```

<a id="sym-2000992"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 980 · function

```
bool base::operator !=(const expected<T,E> & x,const U & v)
```

AST · строки 980–982

```
981 Возвращает !(x == v)
```

<a id="sym-2000993"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 985 · function

```
bool base::operator !=(const U & v,const expected<T,E> & x)
```

AST · строки 985–987

```
986 Возвращает !(v == x)
```

<a id="sym-2000994"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 990 · function

```
bool base::operator !=(const expected<T,E> & x,const ok<U> & o)
```

AST · строки 990–992

```
991 Возвращает !(x == o)
```

<a id="sym-2000995"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 995 · function

```
bool base::operator !=(const ok<U> & o,const expected<T,E> & x)
```

AST · строки 995–997

```
996 Возвращает !(o == x)
```

<a id="sym-2000996"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 1000 · function

```
bool base::operator !=(const expected<T,E> & x,const unexpected<G> & e)
```

AST · строки 1000–1003

```
1002 Возвращает !(x == e)
```

<a id="sym-2000997"></a>

## base::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/types/expected.h, строка 1006 · function

```
bool base::operator !=(const unexpected<G> & e,const expected<T,E> & x)
```

AST · строки 1006–1009

```
1008 Возвращает !(e == x)
```

<a id="sym-2000998"></a>

## base::unexpect_t::unexpect_t

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 28 · prototype

```
base::unexpect_t::unexpect_t()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2000999"></a>

## base::internal::ExpectedImpl::ExpectedImpl

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 225 · function

```
base::internal::ExpectedImpl::ExpectedImpl()
```

AST · строки 225–225

```
225 Инициализирует — : data_(kValTag)
225 Пустое тело функции.
```

<a id="sym-2001000"></a>

## base::internal::ExpectedImpl::ExpectedImpl

Source/ThirdParty/WebRTC/5414/Include/base/types/expected_internal.h, строка 226 · function

```
base::internal::ExpectedImpl::ExpectedImpl(const ExpectedImpl & rhs)
```

AST · строки 226–228

```
226 Инициализирует — : data_(rhs.data_)
227 Вызывает CHECK(!rhs.is_moved_from())
```

