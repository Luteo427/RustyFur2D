# Записи 1835001–1836000

[По модулям](README.md) · [Предыдущий том](symbols-1835.md) · [Следующий том](symbols-1837.md)

<a id="sym-1835001"></a>

## __itt_model_lock_acquire

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1253 · prototype

```
__itt_model_lock_acquire(void * lock)
```

[Одноимённые определения макроса](macros.md#macro-2180)

Комментарий исходника

```
@brief ANNOTATE_LOCK_ACQUIRE/ANNOTATE_LOCK_RELEASE support

lock_acquire/release model a potential lock for both lockset and
performance modeling.  Each unique address is modeled as a separate
lock, with invalid addresses being valid lock IDs.  Specifically:
no storage is accessed by the API at the specified address - it is only
used for lock identification.  Lock acquires may be self-nested and are
unlocked by a corresponding number of releases.
(These closely correspond to __itt_sync_acquired/__itt_sync_releasing,
but may not have identical semantics.)
```

<a id="sym-1835002"></a>

## __itt_model_lock_acquire_2

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1254 · prototype

```
void ITTAPI __itt_model_lock_acquire_2(void * lock)
```

[Одноимённые определения макроса](macros.md#macro-2181)

<a id="sym-1835003"></a>

## __itt_model_lock_release

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1255 · prototype

```
void ITTAPI __itt_model_lock_release(void * lock)
```

[Одноимённые определения макроса](macros.md#macro-2182)

<a id="sym-1835004"></a>

## __itt_model_lock_release_2

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1256 · prototype

```
void ITTAPI __itt_model_lock_release_2(void * lock)
```

[Одноимённые определения макроса](macros.md#macro-2183)

<a id="sym-1835005"></a>

## __itt_model_record_allocation

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1298 · prototype

```
__itt_model_record_allocation(void * addr,size_t size)
```

[Одноимённые определения макроса](macros.md#macro-2185)

Комментарий исходника

```
@brief ANNOTATE_RECORD_ALLOCATION/ANNOTATE_RECORD_DEALLOCATION support

record_allocation/deallocation describe user-defined memory allocator
behavior, which may be required for correctness modeling to understand
when storage is not expected to be actually reused across threads.
```

<a id="sym-1835006"></a>

## __itt_model_record_deallocation

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1299 · prototype

```
void ITTAPI __itt_model_record_deallocation(void * addr)
```

[Одноимённые определения макроса](macros.md#macro-2186)

<a id="sym-1835007"></a>

## __itt_model_induction_uses

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1327 · prototype

```
__itt_model_induction_uses(void * addr,size_t size)
```

[Одноимённые определения макроса](macros.md#macro-2177)

Комментарий исходника

```
@brief ANNOTATE_INDUCTION_USES support

Note particular storage is inductive through the end of the current site
```

<a id="sym-1835008"></a>

## __itt_model_reduction_uses

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1350 · prototype

```
ITT_STUBV (ITTAPI,void,model_induction_uses,(void * addr,size_t size))void ITTAPI __itt_model_reduction_uses(void * addr,size_t size)
```

[Одноимённые определения макроса](macros.md#macro-2187)

Комментарий исходника

```
@brief ANNOTATE_REDUCTION_USES support

Note particular storage is used for reduction through the end
of the current site
```

<a id="sym-1835009"></a>

## __itt_model_observe_uses

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1373 · prototype

```
ITT_STUBV (ITTAPI,void,model_reduction_uses,(void * addr,size_t size))void ITTAPI __itt_model_observe_uses(void * addr,size_t size)
```

[Одноимённые определения макроса](macros.md#macro-2184)

Комментарий исходника

```
@brief ANNOTATE_OBSERVE_USES support

Have correctness modeling record observations about uses of storage
through the end of the current site
```

<a id="sym-1835010"></a>

## __itt_model_clear_uses

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1396 · prototype

```
ITT_STUBV (ITTAPI,void,model_observe_uses,(void * addr,size_t size))void ITTAPI __itt_model_clear_uses(void * addr)
```

[Одноимённые определения макроса](macros.md#macro-2174)

Комментарий исходника

```
@brief ANNOTATE_CLEAR_USES support

Clear the special handling of a piece of storage related to induction,
reduction or observe_uses
```

<a id="sym-1835011"></a>

## __itt_model_disable_push

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1434 · prototype

```
ITT_STUBV (ITTAPI,void,model_clear_uses,(void * addr))void ITTAPI __itt_model_disable_push(__itt_model_disable x)
```

[Одноимённые определения макроса](macros.md#macro-2176)

Комментарий исходника

```
@brief ANNOTATE_DISABLE_*_PUSH/ANNOTATE_DISABLE_*_POP support

disable_push/disable_pop push and pop disabling based on a parameter.
Disabling observations stops processing of memory references during
correctness modeling, and all annotations that occur in the disabled
region.  This allows description of code that is expected to be handled
specially during conversion to parallelism or that is not recognized
by tools (e.g. some kinds of synchronization operations.)
This mechanism causes all annotations in the disabled region, other
than disable_push and disable_pop, to be ignored.  (For example, this
might validly be used to disable an entire parallel site and the contained
tasks and locking in it for data collection purposes.)
The disable for collection is a more expensive operation, but reduces
collector overhead significantly.  This applies to BOTH correctness data
collection and performance data collection.  For example, a site
containing a task might only enable data collection for the first 10
iterations.  Both performance and correctness data should reflect this,
and the program should run as close to full speed as possible when
collection is disabled.
```

<a id="sym-1835012"></a>

## __itt_model_disable_pop

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1435 · prototype

```
void ITTAPI __itt_model_disable_pop(void)
```

[Одноимённые определения макроса](macros.md#macro-2175)

<a id="sym-1835013"></a>

## __itt_model_aggregate_task

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1436 · prototype

```
void ITTAPI __itt_model_aggregate_task(size_t x)
```

[Одноимённые определения макроса](macros.md#macro-2173)

<a id="sym-1835014"></a>

## __itt_heap_function_createA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1480 · prototype

```
__itt_heap_function ITTAPI __itt_heap_function_createA(const char * name,const char * domain)
```

[Одноимённые определения макроса](macros.md#macro-2138)

<a id="sym-1835015"></a>

## __itt_heap_function_createW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1481 · prototype

```
__itt_heap_function ITTAPI __itt_heap_function_createW(const wchar_t * name,const wchar_t * domain)
```

[Одноимённые определения макроса](macros.md#macro-2139)

<a id="sym-1835016"></a>

## __itt_heap_function_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1490 · prototype

```
__itt_heap_function ITTAPI __itt_heap_function_create(const char * name,const char * domain)
```

[Одноимённые определения макроса](macros.md#macro-2137)

<a id="sym-1835017"></a>

## __itt_heap_allocate_begin

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1535 · prototype

```
__itt_heap_allocate_begin(__itt_heap_function h,size_t size,int initialized)
```

[Одноимённые определения макроса](macros.md#macro-2133)

Комментарий исходника

```
@brief Record an allocation begin occurrence.
```

<a id="sym-1835018"></a>

## __itt_heap_allocate_end

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1555 · prototype

```
ITT_STUBV (ITTAPI,void,heap_allocate_begin,(__itt_heap_function h,size_t size,int initialized))void ITTAPI __itt_heap_allocate_end(__itt_heap_function h,void ** addr,size_t size,int initialized)
```

[Одноимённые определения макроса](macros.md#macro-2134)

Комментарий исходника

```
@brief Record an allocation end occurrence.
```

<a id="sym-1835019"></a>

## __itt_heap_free_begin

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1575 · prototype

```
ITT_STUBV (ITTAPI,void,heap_allocate_end,(__itt_heap_function h,void ** addr,size_t size,int initialized))void ITTAPI __itt_heap_free_begin(__itt_heap_function h,void * addr)
```

[Одноимённые определения макроса](macros.md#macro-2135)

Комментарий исходника

```
@brief Record a free begin occurrence.
```

<a id="sym-1835020"></a>

## __itt_heap_free_end

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1595 · prototype

```
ITT_STUBV (ITTAPI,void,heap_free_begin,(__itt_heap_function h,void * addr))void ITTAPI __itt_heap_free_end(__itt_heap_function h,void * addr)
```

[Одноимённые определения макроса](macros.md#macro-2136)

Комментарий исходника

```
@brief Record a free end occurrence.
```

<a id="sym-1835021"></a>

## __itt_heap_reallocate_begin

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1615 · prototype

```
ITT_STUBV (ITTAPI,void,heap_free_end,(__itt_heap_function h,void * addr))void ITTAPI __itt_heap_reallocate_begin(__itt_heap_function h,void * addr,size_t new_size,int initialized)
```

[Одноимённые определения макроса](macros.md#macro-2142)

Комментарий исходника

```
@brief Record a reallocation begin occurrence.
```

<a id="sym-1835022"></a>

## __itt_heap_reallocate_end

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1635 · prototype

```
ITT_STUBV (ITTAPI,void,heap_reallocate_begin,(__itt_heap_function h,void * addr,size_t new_size,int initialized))void ITTAPI __itt_heap_reallocate_end(__itt_heap_function h,void * addr,void ** new_addr,size_t new_size,int initialized)
```

[Одноимённые определения макроса](macros.md#macro-2143)

Комментарий исходника

```
@brief Record a reallocation end occurrence.
```

<a id="sym-1835023"></a>

## __itt_heap_internal_access_begin

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1653 · prototype

```
ITT_STUBV (ITTAPI,void,heap_reallocate_end,(__itt_heap_function h,void * addr,void ** new_addr,size_t new_size,int initialized))void ITTAPI __itt_heap_internal_access_begin(void)
```

[Одноимённые определения макроса](macros.md#macro-2140)

Комментарий исходника

```
@brief internal access begin
```

<a id="sym-1835024"></a>

## __itt_heap_internal_access_end

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1671 · prototype

```
ITT_STUBV (ITTAPI,void,heap_internal_access_begin,(void))void ITTAPI __itt_heap_internal_access_end(void)
```

[Одноимённые определения макроса](macros.md#macro-2141)

Комментарий исходника

```
@brief internal access end
```

<a id="sym-1835025"></a>

## __itt_heap_record_memory_growth_begin

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1689 · prototype

```
ITT_STUBV (ITTAPI,void,heap_internal_access_end,(void))void ITTAPI __itt_heap_record_memory_growth_begin(void)
```

[Одноимённые определения макроса](macros.md#macro-2145)

Комментарий исходника

```
@brief record memory growth begin
```

<a id="sym-1835026"></a>

## __itt_heap_record_memory_growth_end

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1707 · prototype

```
ITT_STUBV (ITTAPI,void,heap_record_memory_growth_begin,(void))void ITTAPI __itt_heap_record_memory_growth_end(void)
```

[Одноимённые определения макроса](macros.md#macro-2146)

Комментарий исходника

```
@brief record memory growth end
```

<a id="sym-1835027"></a>

## __itt_heap_reset_detection

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1741 · prototype

```
ITT_STUBV (ITTAPI,void,heap_record_memory_growth_end,(void))void ITTAPI __itt_heap_reset_detection(unsigned int reset_mask)
```

[Одноимённые определения макроса](macros.md#macro-2147)

Комментарий исходника

```
@brief heap reset detection
```

<a id="sym-1835028"></a>

## __itt_heap_record

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1759 · prototype

```
ITT_STUBV (ITTAPI,void,heap_reset_detection,(unsigned int reset_mask))void ITTAPI __itt_heap_record(unsigned int record_mask)
```

[Одноимённые определения макроса](macros.md#macro-2144)

Комментарий исходника

```
@brief report
```

<a id="sym-1835029"></a>

## __itt_domain_createA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1818 · prototype

```
__itt_domain * ITTAPI __itt_domain_createA(const char * name)
```

[Одноимённые определения макроса](macros.md#macro-2117)

<a id="sym-1835030"></a>

## __itt_domain_createW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1819 · prototype

```
__itt_domain * ITTAPI __itt_domain_createW(const wchar_t * name)
```

[Одноимённые определения макроса](macros.md#macro-2118)

<a id="sym-1835031"></a>

## __itt_domain_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1828 · prototype

```
__itt_domain * ITTAPI __itt_domain_create(const char * name)
```

[Одноимённые определения макроса](macros.md#macro-2116)

<a id="sym-1835032"></a>

## __itt_id_make

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1902 · prototype

```
ITT_INLINE __itt_id ITTAPI __itt_id_make(void * addr,unsigned long long extra)
```

[Разбор связанной реализации](symbols-1836.md#sym-1835033)

<a id="sym-1835033"></a>

## __itt_id_make

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1903 · function

```
ITT_INLINE __itt_id ITTAPI __itt_id_make(void * addr,unsigned long long extra)
```

AST · строки 1903–1910

```
1905 Объявляет — __itt_id id = __itt_null;
1906 Записывает в id.d1 значение (unsigned long long)((uintptr_t)addr)
1907 Записывает в id.d2 значение (unsigned long long)extra
1908 Записывает в id.d3 значение (unsigned long long)0
1909 Возвращает id
```

<a id="sym-1835034"></a>

## __itt_id_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1924 · prototype

```
void ITTAPI __itt_id_create(const __itt_domain * domain,__itt_id id)
```

[Одноимённые определения макроса](macros.md#macro-2152)

Комментарий исходника

```
@ingroup ids
@brief Create an instance of identifier.
This establishes the beginning of the lifetime of an instance of
the given ID in the trace. Once this lifetime starts, the ID
can be used to tag named entity instances in calls such as
__itt_task_begin, and to specify relationships among
identified named entity instances, using the \ref relations APIs.
Instance IDs are not domain specific!
@param[in] domain The domain controlling the execution of this call.
@param[in] id The ID to create.
```

<a id="sym-1835035"></a>

## __itt_id_destroy

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 1951 · prototype

```
ITT_STUBV (ITTAPI,void,id_create,(const __itt_domain * domain,__itt_id id))void ITTAPI __itt_id_destroy(const __itt_domain * domain,__itt_id id)
```

[Одноимённые определения макроса](macros.md#macro-2154)

Комментарий исходника

```
@ingroup ids
@brief Destroy an instance of identifier.
This ends the lifetime of the current instance of the given ID value in the trace.
Any relationships that are established after this lifetime ends are invalid.
This call must be performed before the given ID value can be reused for a different
named entity instance.
@param[in] domain The domain controlling the execution of this call.
@param[in] id The ID to destroy.
```

<a id="sym-1835036"></a>

## __itt_string_handle_createA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2007 · prototype

```
__itt_string_handle * ITTAPI __itt_string_handle_createA(const char * name)
```

[Одноимённые определения макроса](macros.md#macro-2224)

<a id="sym-1835037"></a>

## __itt_string_handle_createW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2008 · prototype

```
__itt_string_handle * ITTAPI __itt_string_handle_createW(const wchar_t * name)
```

[Одноимённые определения макроса](macros.md#macro-2225)

<a id="sym-1835038"></a>

## __itt_string_handle_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2017 · prototype

```
__itt_string_handle * ITTAPI __itt_string_handle_create(const char * name)
```

[Одноимённые определения макроса](macros.md#macro-2223)

<a id="sym-1835039"></a>

## __itt_get_timestamp

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2075 · prototype

```
__itt_timestamp ITTAPI __itt_get_timestamp(void)
```

[Одноимённые определения макроса](macros.md#macro-2132)

Комментарий исходника

```
@ingroup timestamps
@brief Return timestamp corresponding to the current moment.
This returns the timestamp in the format that is the most relevant for the current
host or platform (RDTSC, QPC, and others). You can use the "<" operator to
compare __itt_timestamp values.
```

<a id="sym-1835040"></a>

## __itt_region_begin

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2112 · prototype

```
ITT_STUB (ITTAPI,__itt_timestamp,get_timestamp,(void))void ITTAPI __itt_region_begin(const __itt_domain * domain,__itt_id id,__itt_id parentid,__itt_string_handle * name)
```

[Одноимённые определения макроса](macros.md#macro-2210)

Комментарий исходника

```
@ingroup regions
@brief Begin of region instance.
Successive calls to __itt_region_begin with the same ID are ignored
until a call to __itt_region_end with the same ID
@param[in] domain The domain for this region instance
@param[in] id The instance ID for this region instance. Must not be __itt_null
@param[in] parentid The instance ID for the parent of this region instance, or __itt_null
@param[in] name The name of this region
```

<a id="sym-1835041"></a>

## __itt_region_end

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2123 · prototype

```
void ITTAPI __itt_region_end(const __itt_domain * domain,__itt_id id)
```

[Одноимённые определения макроса](macros.md#macro-2211)

Комментарий исходника

```
@ingroup regions
@brief End of region instance.
The first call to __itt_region_end with a given ID ends the
region. Successive calls with the same ID are ignored, as are
calls that do not have a matching __itt_region_begin call.
@param[in] domain The domain for this region instance
@param[in] id The instance ID for this region instance
```

<a id="sym-1835042"></a>

## __itt_frame_begin_v3

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2165 · prototype

```
__itt_frame_begin_v3(const __itt_domain * domain,__itt_id * id)
```

[Одноимённые определения макроса](macros.md#macro-2125)

Комментарий исходника

```
@ingroup frames
@brief Begin a frame instance.
Successive calls to __itt_frame_begin with the
same ID are ignored until a call to __itt_frame_end with the same ID.
@param[in] domain The domain for this frame instance
@param[in] id The instance ID for this frame instance or NULL
```

<a id="sym-1835043"></a>

## __itt_frame_end_v3

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2176 · prototype

```
void ITTAPI __itt_frame_end_v3(const __itt_domain * domain,__itt_id * id)
```

[Одноимённые определения макроса](macros.md#macro-2126)

Комментарий исходника

```
@ingroup frames
@brief End a frame instance.
The first call to __itt_frame_end with a given ID
ends the frame. Successive calls with the same ID are ignored, as are
calls that do not have a matching __itt_frame_begin call.
@param[in] domain The domain for this frame instance
@param[in] id The instance ID for this frame instance or NULL for current
```

<a id="sym-1835044"></a>

## __itt_frame_submit_v3

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2191 · prototype

```
void ITTAPI __itt_frame_submit_v3(const __itt_domain * domain,__itt_id * id,__itt_timestamp begin,__itt_timestamp end)
```

[Одноимённые определения макроса](macros.md#macro-2127)

Комментарий исходника

```
@ingroup frames
@brief Submits a frame instance.
Successive calls to __itt_frame_begin or __itt_frame_submit with the
same ID are ignored until a call to __itt_frame_end or __itt_frame_submit
with the same ID.
Passing special __itt_timestamp_none value as "end" argument means
take the current timestamp as the end timestamp.
@param[in] domain The domain for this frame instance
@param[in] id The instance ID for this frame instance or NULL
@param[in] begin Timestamp of the beginning of the frame
@param[in] end Timestamp of the end of the frame
```

<a id="sym-1835045"></a>

## __itt_task_group

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2238 · prototype

```
__itt_task_group(const __itt_domain * domain,__itt_id id,__itt_id parentid,__itt_string_handle * name)
```

[Одноимённые определения макроса](macros.md#macro-2249)

Комментарий исходника

```
@ingroup task_groups
@brief Denotes a task_group instance.
Successive calls to __itt_task_group with the same ID are ignored.
@param[in] domain The domain for this task_group instance
@param[in] id The instance ID for this task_group instance. Must not be __itt_null.
@param[in] parentid The instance ID for the parent of this task_group instance, or __itt_null.
@param[in] name The name of this task_group
```

<a id="sym-1835046"></a>

## __itt_task_begin

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2284 · prototype

```
ITT_STUBV (ITTAPI,void,task_group,(const __itt_domain * domain,__itt_id id,__itt_id parentid,__itt_string_handle * name))void ITTAPI __itt_task_begin(const __itt_domain * domain,__itt_id taskid,__itt_id parentid,__itt_string_handle * name)
```

[Одноимённые определения макроса](macros.md#macro-2239)

Комментарий исходника

```
@ingroup tasks
@brief Begin a task instance.
@param[in] domain The domain for this task
@param[in] taskid The instance ID for this task instance, or __itt_null
@param[in] parentid The parent instance to which this task instance belongs, or __itt_null
@param[in] name The name of this task
```

<a id="sym-1835047"></a>

## __itt_task_begin_fn

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2294 · prototype

```
void ITTAPI __itt_task_begin_fn(const __itt_domain * domain,__itt_id taskid,__itt_id parentid,void * fn)
```

[Одноимённые определения макроса](macros.md#macro-2241)

Комментарий исходника

```
@ingroup tasks
@brief Begin a task instance.
@param[in] domain The domain for this task
@param[in] taskid The identifier for this task instance (may be 0)
@param[in] parentid The parent of this task (may be 0)
@param[in] fn The pointer to the function you are tracing
```

<a id="sym-1835048"></a>

## __itt_task_end

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2301 · prototype

```
void ITTAPI __itt_task_end(const __itt_domain * domain)
```

[Одноимённые определения макроса](macros.md#macro-2245)

Комментарий исходника

```
@ingroup tasks
@brief End the current task instance.
@param[in] domain The domain for this task
```

<a id="sym-1835049"></a>

## __itt_task_begin_overlapped

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2311 · prototype

```
void ITTAPI __itt_task_begin_overlapped(const __itt_domain * domain,__itt_id taskid,__itt_id parentid,__itt_string_handle * name)
```

[Одноимённые определения макроса](macros.md#macro-2243)

Комментарий исходника

```
@ingroup tasks
@brief Begin an overlapped task instance.
@param[in] domain The domain for this task.
@param[in] taskid The identifier for this task instance, *cannot* be __itt_null.
@param[in] parentid The parent of this task, or __itt_null.
@param[in] name The name of this task.
```

<a id="sym-1835050"></a>

## __itt_task_end_overlapped

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2319 · prototype

```
void ITTAPI __itt_task_end_overlapped(const __itt_domain * domain,__itt_id taskid)
```

[Одноимённые определения макроса](macros.md#macro-2247)

Комментарий исходника

```
@ingroup tasks
@brief End an overlapped task instance.
@param[in] domain The domain for this task
@param[in] taskid Explicit ID of finished task
```

<a id="sym-1835051"></a>

## __itt_marker

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2400 · prototype

```
void ITTAPI __itt_marker(const __itt_domain * domain,__itt_id id,__itt_string_handle * name,__itt_scope scope)
```

[Одноимённые определения макроса](macros.md#macro-2165)

Комментарий исходника

```
@ingroup markers
@brief Create a marker instance
@param[in] domain The domain for this marker
@param[in] id The instance ID for this marker or __itt_null
@param[in] name The name for this marker
@param[in] scope The scope for this marker
```

<a id="sym-1835052"></a>

## __itt_metadata_add

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2458 · prototype

```
void ITTAPI __itt_metadata_add(const __itt_domain * domain,__itt_id id,__itt_string_handle * key,__itt_metadata_type type,size_t count,void * data)
```

[Одноимённые определения макроса](macros.md#macro-2167)

Комментарий исходника

```
@ingroup parameters
@brief Add metadata to an instance of a named entity.
@param[in] domain The domain controlling the call
@param[in] id The identifier of the instance to which the metadata is to be added, or __itt_null to add to the current task
@param[in] key The name of the metadata
@param[in] type The type of the metadata
@param[in] count The number of elements of the given type. If count == 0, no metadata will be added.
@param[in] data The metadata itself
```

<a id="sym-1835053"></a>

## __itt_metadata_str_addA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2485 · prototype

```
ITT_STUBV (ITTAPI,void,metadata_add,(const __itt_domain * domain,__itt_id id,__itt_string_handle * key,__itt_metadata_type type,size_t count,void * data))void ITTAPI __itt_metadata_str_addA(const __itt_domain * domain,__itt_id id,__itt_string_handle * key,const char * data,size_t length)
```

[Одноимённые определения макроса](macros.md#macro-2169)

<a id="sym-1835054"></a>

## __itt_metadata_str_addW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2486 · prototype

```
void ITTAPI __itt_metadata_str_addW(const __itt_domain * domain,__itt_id id,__itt_string_handle * key,const wchar_t * data,size_t length)
```

[Одноимённые определения макроса](macros.md#macro-2170)

<a id="sym-1835055"></a>

## __itt_metadata_add_with_scope

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2550 · prototype

```
__itt_metadata_add_with_scope(const __itt_domain * domain,__itt_scope scope,__itt_string_handle * key,__itt_metadata_type type,size_t count,void * data)
```

[Одноимённые определения макроса](macros.md#macro-2168)

Комментарий исходника

```
@ingroup parameters
@brief Add metadata to an instance of a named entity.
@param[in] domain The domain controlling the call
@param[in] scope The scope of the instance to which the metadata is to be added

@param[in] id The identifier of the instance to which the metadata is to be added, or __itt_null to add to the current task

@param[in] key The name of the metadata
@param[in] type The type of the metadata
@param[in] count The number of elements of the given type. If count == 0, no metadata will be added.
@param[in] data The metadata itself
```

<a id="sym-1835056"></a>

## __itt_metadata_str_add_with_scopeA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2580 · prototype

```
ITT_STUBV (ITTAPI,void,metadata_add_with_scope,(const __itt_domain * domain,__itt_scope scope,__itt_string_handle * key,__itt_metadata_type type,size_t count,void * data))void ITTAPI __itt_metadata_str_add_with_scopeA(const __itt_domain * domain,__itt_scope scope,__itt_string_handle * key,const char * data,size_t length)
```

[Одноимённые определения макроса](macros.md#macro-2171)

<a id="sym-1835057"></a>

## __itt_metadata_str_add_with_scopeW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2581 · prototype

```
void ITTAPI __itt_metadata_str_add_with_scopeW(const __itt_domain * domain,__itt_scope scope,__itt_string_handle * key,const wchar_t * data,size_t length)
```

[Одноимённые определения макроса](macros.md#macro-2172)

<a id="sym-1835058"></a>

## __itt_relation_add_to_current

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2671 · prototype

```
void ITTAPI __itt_relation_add_to_current(const __itt_domain * domain,__itt_relation relation,__itt_id tail)
```

[Одноимённые определения макроса](macros.md#macro-2214)

Комментарий исходника

```
@ingroup relations
@brief Add a relation to the current task instance.
The current task instance is the head of the relation.
@param[in] domain The domain controlling this call
@param[in] relation The kind of relation
@param[in] tail The ID for the tail of the relation
```

<a id="sym-1835059"></a>

## __itt_relation_add

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2681 · prototype

```
void ITTAPI __itt_relation_add(const __itt_domain * domain,__itt_id head,__itt_relation relation,__itt_id tail)
```

[Одноимённые определения макроса](macros.md#macro-2212)

Комментарий исходника

```
@ingroup relations
@brief Add a relation between two instance identifiers.
@param[in] domain The domain controlling this call
@param[in] head The ID for the head of the relation
@param[in] relation The kind of relation
@param[in] tail The ID for the tail of the relation
```

<a id="sym-1835060"></a>

## __itt_clock_domain_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2750 · prototype

```
__itt_clock_domain * ITTAPI __itt_clock_domain_create(__itt_get_clock_info_fn fn,void * fn_data)
```

[Одноимённые определения макроса](macros.md#macro-2097)

Комментарий исходника

```
@ingroup clockdomains
@brief Create a clock domain.
Certain applications require the capability to trace their application using
a clock domain different than the CPU, for instance the instrumentation of events
that occur on a GPU.
Because the set of domains is expected to be static over the application's execution time,
there is no mechanism to destroy a domain.
Any domain can be accessed by any thread in the process, regardless of which thread created
the domain. This call is thread-safe.
@param[in] fn A pointer to a callback function which retrieves alternative CPU timestamps
@param[in] fn_data Argument for a callback function; may be NULL
```

<a id="sym-1835061"></a>

## __itt_clock_domain_reset

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2771 · prototype

```
ITT_STUB (ITTAPI,__itt_clock_domain *,clock_domain_create,(__itt_get_clock_info_fn fn,void * fn_data))void ITTAPI __itt_clock_domain_reset(void)
```

[Одноимённые определения макроса](macros.md#macro-2098)

Комментарий исходника

```
@ingroup clockdomains
@brief Recalculate clock domains frequencies and clock base timestamps.
```

<a id="sym-1835062"></a>

## __itt_id_create_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2799 · prototype

```
ITT_STUBV (ITTAPI,void,clock_domain_reset,(void))void ITTAPI __itt_id_create_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_id id)
```

[Одноимённые определения макроса](macros.md#macro-2153)

Комментарий исходника

```
@ingroup clockdomain
@brief Create an instance of identifier. This establishes the beginning of the lifetime of
an instance of the given ID in the trace. Once this lifetime starts, the ID can be used to
tag named entity instances in calls such as __itt_task_begin, and to specify relationships among
identified named entity instances, using the \ref relations APIs.
@param[in] domain The domain controlling the execution of this call.
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
@param[in] id The ID to create.
```

<a id="sym-1835063"></a>

## __itt_id_destroy_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2812 · prototype

```
void ITTAPI __itt_id_destroy_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_id id)
```

[Одноимённые определения макроса](macros.md#macro-2155)

Комментарий исходника

```
@ingroup clockdomain
@brief Destroy an instance of identifier. This ends the lifetime of the current instance of the
given ID value in the trace. Any relationships that are established after this lifetime ends are
invalid. This call must be performed before the given ID value can be reused for a different
named entity instance.
@param[in] domain The domain controlling the execution of this call.
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
@param[in] id The ID to destroy.
```

<a id="sym-1835064"></a>

## __itt_task_begin_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2845 · prototype

```
__itt_task_begin_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_id taskid,__itt_id parentid,__itt_string_handle * name)
```

[Одноимённые определения макроса](macros.md#macro-2240)

Комментарий исходника

```
@ingroup clockdomain
@brief Begin a task instance.
@param[in] domain The domain for this task
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
@param[in] taskid The instance ID for this task instance, or __itt_null
@param[in] parentid The parent instance to which this task instance belongs, or __itt_null
@param[in] name The name of this task
```

<a id="sym-1835065"></a>

## __itt_task_begin_fn_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2857 · prototype

```
void ITTAPI __itt_task_begin_fn_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_id taskid,__itt_id parentid,void * fn)
```

[Одноимённые определения макроса](macros.md#macro-2242)

Комментарий исходника

```
@ingroup clockdomain
@brief Begin a task instance.
@param[in] domain The domain for this task
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
@param[in] taskid The identifier for this task instance, or __itt_null
@param[in] parentid The parent of this task, or __itt_null
@param[in] fn The pointer to the function you are tracing
```

<a id="sym-1835066"></a>

## __itt_task_end_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2866 · prototype

```
void ITTAPI __itt_task_end_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp)
```

[Одноимённые определения макроса](macros.md#macro-2246)

Комментарий исходника

```
@ingroup clockdomain
@brief End the current task instance.
@param[in] domain The domain for this task
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
```

<a id="sym-1835067"></a>

## __itt_counter_createA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2922 · prototype

```
__itt_counter ITTAPI __itt_counter_createA(const char * name,const char * domain)
```

[Одноимённые определения макроса](macros.md#macro-2100)

<a id="sym-1835068"></a>

## __itt_counter_createW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2923 · prototype

```
__itt_counter ITTAPI __itt_counter_createW(const wchar_t * name,const wchar_t * domain)
```

[Одноимённые определения макроса](macros.md#macro-2101)

<a id="sym-1835069"></a>

## __itt_counter_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2932 · prototype

```
__itt_counter ITTAPI __itt_counter_create(const char * name,const char * domain)
```

[Одноимённые определения макроса](macros.md#macro-2099)

<a id="sym-1835070"></a>

## __itt_counter_inc

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2978 · prototype

```
__itt_counter_inc(__itt_counter id)
```

[Одноимённые определения макроса](macros.md#macro-2109)

Комментарий исходника

```
@brief Increment the unsigned 64 bits integer counter value

Calling this function to non-unsigned 64 bits integer counters has no effect
```

<a id="sym-1835071"></a>

## __itt_counter_inc_delta

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 2998 · prototype

```
ITT_STUBV (ITTAPI,void,counter_inc,(__itt_counter id))void ITTAPI __itt_counter_inc_delta(__itt_counter id,unsigned long long value)
```

[Одноимённые определения макроса](macros.md#macro-2110)

Комментарий исходника

```
@brief Increment the unsigned 64 bits integer counter value with x

Calling this function to non-unsigned 64 bits integer counters has no effect
```

<a id="sym-1835072"></a>

## __itt_counter_dec

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3019 · prototype

```
ITT_STUBV (ITTAPI,void,counter_inc_delta,(__itt_counter id,unsigned long long value))void ITTAPI __itt_counter_dec(__itt_counter id)
```

[Одноимённые определения макроса](macros.md#macro-2104)

Комментарий исходника

```
@brief Decrement the unsigned 64 bits integer counter value

Calling this function to non-unsigned 64 bits integer counters has no effect
```

<a id="sym-1835073"></a>

## __itt_counter_dec_delta

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3039 · prototype

```
ITT_STUBV (ITTAPI,void,counter_dec,(__itt_counter id))void ITTAPI __itt_counter_dec_delta(__itt_counter id,unsigned long long value)
```

[Одноимённые определения макроса](macros.md#macro-2105)

Комментарий исходника

```
@brief Decrement the unsigned 64 bits integer counter value with x

Calling this function to non-unsigned 64 bits integer counters has no effect
```

<a id="sym-1835074"></a>

## __itt_counter_inc_v3

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3064 · prototype

```
ITT_STUBV (ITTAPI,void,counter_dec_delta,(__itt_counter id,unsigned long long value))void ITTAPI __itt_counter_inc_v3(const __itt_domain * domain,__itt_string_handle * name)
```

[Одноимённые определения макроса](macros.md#macro-2112)

Комментарий исходника

```
@ingroup counters
@brief Increment a counter by one.
The first call with a given name creates a counter by that name and sets its
value to zero. Successive calls increment the counter value.
@param[in] domain The domain controlling the call. Counter names are not domain specific.
           The domain argument is used only to enable or disable the API calls.
@param[in] name The name of the counter
```

<a id="sym-1835075"></a>

## __itt_counter_inc_delta_v3

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3074 · prototype

```
void ITTAPI __itt_counter_inc_delta_v3(const __itt_domain * domain,__itt_string_handle * name,unsigned long long delta)
```

[Одноимённые определения макроса](macros.md#macro-2111)

Комментарий исходника

```
@ingroup counters
@brief Increment a counter by the value specified in delta.
@param[in] domain The domain controlling the call. Counter names are not domain specific.
           The domain argument is used only to enable or disable the API calls.
@param[in] name The name of the counter
@param[in] delta The amount by which to increment the counter
```

<a id="sym-1835076"></a>

## __itt_counter_dec_v3

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3106 · prototype

```
__itt_counter_dec_v3(const __itt_domain * domain,__itt_string_handle * name)
```

[Одноимённые определения макроса](macros.md#macro-2107)

Комментарий исходника

```
@ingroup counters
@brief Decrement a counter by one.
The first call with a given name creates a counter by that name and sets its
value to zero. Successive calls decrement the counter value.
@param[in] domain The domain controlling the call. Counter names are not domain specific.
           The domain argument is used only to enable or disable the API calls.
@param[in] name The name of the counter
```

<a id="sym-1835077"></a>

## __itt_counter_dec_delta_v3

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3116 · prototype

```
void ITTAPI __itt_counter_dec_delta_v3(const __itt_domain * domain,__itt_string_handle * name,unsigned long long delta)
```

[Одноимённые определения макроса](macros.md#macro-2106)

Комментарий исходника

```
@ingroup counters
@brief Decrement a counter by the value specified in delta.
@param[in] domain The domain controlling the call. Counter names are not domain specific.
           The domain argument is used only to enable or disable the API calls.
@param[in] name The name of the counter
@param[in] delta The amount by which to decrement the counter
```

<a id="sym-1835078"></a>

## __itt_counter_set_value

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3144 · prototype

```
__itt_counter_set_value(__itt_counter id,void * value_ptr)
```

[Одноимённые определения макроса](macros.md#macro-2113)

Комментарий исходника

```
@brief Set the counter value
```

<a id="sym-1835079"></a>

## __itt_counter_set_value_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3163 · prototype

```
ITT_STUBV (ITTAPI,void,counter_set_value,(__itt_counter id,void * value_ptr))void ITTAPI __itt_counter_set_value_ex(__itt_counter id,__itt_clock_domain * clock_domain,unsigned long long timestamp,void * value_ptr)
```

[Одноимённые определения макроса](macros.md#macro-2114)

Комментарий исходника

```
@brief Set the counter value
```

<a id="sym-1835080"></a>

## __itt_counter_create_typedA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3188 · prototype

```
__itt_counter_create_typedA(const char * name,const char * domain,__itt_metadata_type type)
```

[Одноимённые определения макроса](macros.md#macro-2102)

<a id="sym-1835081"></a>

## __itt_counter_create_typedW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3189 · prototype

```
__itt_counter ITTAPI __itt_counter_create_typedW(const wchar_t * name,const wchar_t * domain,__itt_metadata_type type)
```

[Одноимённые определения макроса](macros.md#macro-2103)

<a id="sym-1835082"></a>

## __itt_counter_destroy

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3243 · prototype

```
__itt_counter_destroy(__itt_counter id)
```

[Одноимённые определения макроса](macros.md#macro-2108)

Комментарий исходника

```
@brief Destroy the counter identified by the pointer previously returned by __itt_counter_create() or
__itt_counter_create_typed()
```

<a id="sym-1835083"></a>

## __itt_marker_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3270 · prototype

```
ITT_STUBV (ITTAPI,void,counter_destroy,(__itt_counter id))void ITTAPI __itt_marker_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_id id,__itt_string_handle * name,__itt_scope scope)
```

[Одноимённые определения макроса](macros.md#macro-2166)

Комментарий исходника

```
@ingroup markers
@brief Create a marker instance.
@param[in] domain The domain for this marker
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
@param[in] id The instance ID for this marker, or __itt_null
@param[in] name The name for this marker
@param[in] scope The scope for this marker
```

<a id="sym-1835084"></a>

## __itt_relation_add_to_current_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3297 · prototype

```
ITT_STUBV (ITTAPI,void,marker_ex,(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_id id,__itt_string_handle * name,__itt_scope scope))void ITTAPI __itt_relation_add_to_current_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_relation relation,__itt_id tail)
```

[Одноимённые определения макроса](macros.md#macro-2215)

Комментарий исходника

```
@ingroup clockdomain
@brief Add a relation to the current task instance.
The current task instance is the head of the relation.
@param[in] domain The domain controlling this call
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
@param[in] relation The kind of relation
@param[in] tail The ID for the tail of the relation
```

<a id="sym-1835085"></a>

## __itt_relation_add_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3309 · prototype

```
void ITTAPI __itt_relation_add_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_id head,__itt_relation relation,__itt_id tail)
```

[Одноимённые определения макроса](macros.md#macro-2213)

Комментарий исходника

```
@ingroup clockdomain
@brief Add a relation between two instance identifiers.
@param[in] domain The domain controlling this call
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
@param[in] head The ID for the head of the relation
@param[in] relation The kind of relation
@param[in] tail The ID for the tail of the relation
```

<a id="sym-1835086"></a>

## __itt_track_group_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3386 · prototype

```
__itt_track_group * ITTAPI __itt_track_group_create(__itt_string_handle * name,__itt_track_group_type track_group_type)
```

[Одноимённые определения макроса](macros.md#macro-2255)

Комментарий исходника

```
@brief Create logical track group.
```

<a id="sym-1835087"></a>

## __itt_track_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3406 · prototype

```
__itt_track_create(__itt_track_group * track_group,__itt_string_handle * name,__itt_track_type track_type)
```

[Одноимённые определения макроса](macros.md#macro-2254)

Комментарий исходника

```
@brief Create logical track.
```

<a id="sym-1835088"></a>

## __itt_set_track

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3426 · prototype

```
ITT_STUB (ITTAPI,__itt_track *,track_create,(__itt_track_group * track_group,__itt_string_handle * name,__itt_track_type track_type))void ITTAPI __itt_set_track(__itt_track * track)
```

[Одноимённые определения макроса](macros.md#macro-2218)

Комментарий исходника

```
@brief Set the logical track.
```

<a id="sym-1835089"></a>

## __itt_event_createA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3460 · prototype

```
__itt_event LIBITTAPI __itt_event_createA(const char * name,int namelen)
```

[Одноимённые определения макроса](macros.md#macro-2121)

<a id="sym-1835090"></a>

## __itt_event_createW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3461 · prototype

```
__itt_event LIBITTAPI __itt_event_createW(const wchar_t * name,int namelen)
```

[Одноимённые определения макроса](macros.md#macro-2122)

<a id="sym-1835091"></a>

## __itt_event_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3470 · prototype

```
__itt_event LIBITTAPI __itt_event_create(const char * name,int namelen)
```

[Одноимённые определения макроса](macros.md#macro-2120)

<a id="sym-1835092"></a>

## __itt_event_start

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3516 · prototype

```
__itt_event_start(__itt_event event)
```

[Одноимённые определения макроса](macros.md#macro-2124)

Комментарий исходника

```
@brief Record an event occurrence.
@return __itt_err upon failure (invalid event id/user event feature not enabled)
```

<a id="sym-1835093"></a>

## __itt_event_end

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3538 · prototype

```
ITT_STUB (LIBITTAPI,int,event_start,(__itt_event event))int LIBITTAPI __itt_event_end(__itt_event event)
```

[Одноимённые определения макроса](macros.md#macro-2123)

Комментарий исходника

```
@brief Record an event end occurrence.
@note It is optional if events do not have durations.
@return __itt_err upon failure (invalid event id/user event feature not enabled)
```

<a id="sym-1835094"></a>

## __itt_av_saveA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3598 · prototype

```
int ITTAPI __itt_av_saveA(void * data,int rank,const int * dimensions,int type,const char * filePath,int columnOrder)
```

[Одноимённые определения макроса](macros.md#macro-2095)

<a id="sym-1835095"></a>

## __itt_av_saveW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3599 · prototype

```
int ITTAPI __itt_av_saveW(void * data,int rank,const int * dimensions,int type,const wchar_t * filePath,int columnOrder)
```

[Одноимённые определения макроса](macros.md#macro-2096)

<a id="sym-1835096"></a>

## __itt_av_save

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3608 · prototype

```
int ITTAPI __itt_av_save(void * data,int rank,const int * dimensions,int type,const char * filePath,int columnOrder)
```

[Одноимённые определения макроса](macros.md#macro-2094)

<a id="sym-1835097"></a>

## __itt_enable_attach

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3650 · prototype

```
__itt_enable_attach(void)
```

[Одноимённые определения макроса](macros.md#macro-2119)

<a id="sym-1835098"></a>

## __itt_module_loadA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3682 · prototype

```
ITT_STUBV (ITTAPI,void,enable_attach,(void))void ITTAPI __itt_module_loadA(void * start_addr,void * end_addr,const char * path)
```

[Одноимённые определения макроса](macros.md#macro-2200)

<a id="sym-1835099"></a>

## __itt_module_loadW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3683 · prototype

```
void ITTAPI __itt_module_loadW(void * start_addr,void * end_addr,const wchar_t * path)
```

[Одноимённые определения макроса](macros.md#macro-2201)

<a id="sym-1835100"></a>

## __itt_module_unload

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3740 · prototype

```
__itt_module_unload(void * addr)
```

[Одноимённые определения макроса](macros.md#macro-2203)

Комментарий исходника

```
@brief Report module unload
This API is used to report necessary information in case of bypassing default system loader.
Notification should be done just before the module is unloaded from process memory.
@param[in] addr - base address of loaded module
```

<a id="sym-1835101"></a>

## __itt_module_load_with_sections

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3865 · prototype

```
void ITTAPI __itt_module_load_with_sections(__itt_module_object * module_obj)
```

[Одноимённые определения макроса](macros.md#macro-2202)

Комментарий исходника

```
@brief Load module content and its loaded(relocated) sections.
This API is useful to save a module, or specify its location on the system and report information about loaded sections.
The target module is saved on the system if module buffer content and size are available.
If module buffer content and size are unavailable, the module name contains the path to the existing binary module.
@param[in] module_obj - provides module and section information, along with unique module identifiers (name,module ID)
which bind the binary module to particular sections.
```

<a id="sym-1835102"></a>

## __itt_module_unload_with_sections

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3888 · prototype

```
ITT_STUBV (ITTAPI,void,module_load_with_sections,(__itt_module_object * module_obj))void ITTAPI __itt_module_unload_with_sections(__itt_module_object * module_obj)
```

[Одноимённые определения макроса](macros.md#macro-2204)

Комментарий исходника

```
@brief Unload a module and its loaded(relocated) sections.
This API notifies that the module and its sections were unloaded.
@param[in] module_obj - provides module and sections information, along with unique module identifiers (name,module ID)
which bind the binary module to particular sections.
```

<a id="sym-1835103"></a>

## __itt_histogram_createA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3935 · prototype

```
__itt_histogram * ITTAPI __itt_histogram_createA(const __itt_domain * domain,const char * name,__itt_metadata_type x_type,__itt_metadata_type y_type)
```

[Одноимённые определения макроса](macros.md#macro-2149)

<a id="sym-1835104"></a>

## __itt_histogram_createW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3936 · prototype

```
__itt_histogram * ITTAPI __itt_histogram_createW(const __itt_domain * domain,const wchar_t * name,__itt_metadata_type x_type,__itt_metadata_type y_type)
```

[Одноимённые определения макроса](macros.md#macro-2150)

<a id="sym-1835105"></a>

## __itt_histogram_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3945 · prototype

```
__itt_histogram * ITTAPI __itt_histogram_create(const __itt_domain * domain,const char * name,__itt_metadata_type x_type,__itt_metadata_type y_type)
```

[Одноимённые определения макроса](macros.md#macro-2148)

<a id="sym-1835106"></a>

## __itt_histogram_submit

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 3994 · prototype

```
__itt_histogram_submit(__itt_histogram * hist,size_t length,void * x_data,void * y_data)
```

[Одноимённые определения макроса](macros.md#macro-2151)

Комментарий исходника

```
@brief Submit statistics for a histogram instance.
@param[in] hist    Pointer to the histogram instance to which the histogram statistic is to be dumped.
@param[in] length  The number of elements in dumped axis data array.
@param[in] x_data  The X axis dumped data itself (may be NULL to calculate batch statistics).
@param[in] y_data  The Y axis dumped data itself.
```

<a id="sym-1835107"></a>

## __itt_get_collection_state

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4014 · prototype

```
__itt_get_collection_state(void)
```

Комментарий исходника

```
@brief function allows to obtain the current collection state at the moment
@return collection state as a enum __itt_collection_state
```

<a id="sym-1835108"></a>

## __itt_release_resources

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4021 · prototype

```
void __itt_release_resources(void)
```

Комментарий исходника

```
@brief function releases resources allocated by ITT API static part
this API should be called from the library destructor
@return void
```

<a id="sym-1835109"></a>

## __itt_task_begin_overlapped_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4049 · prototype

```
void ITTAPI __itt_task_begin_overlapped_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_id taskid,__itt_id parentid,__itt_string_handle * name)
```

[Одноимённые определения макроса](macros.md#macro-2244)

Комментарий исходника

```
@ingroup clockdomain
@brief Begin an overlapped task instance.
@param[in] domain The domain for this task
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
@param[in] taskid The identifier for this task instance, *cannot* be __itt_null.
@param[in] parentid The parent of this task, or __itt_null.
@param[in] name The name of this task.
```

<a id="sym-1835110"></a>

## __itt_task_end_overlapped_ex

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4059 · prototype

```
void ITTAPI __itt_task_end_overlapped_ex(const __itt_domain * domain,__itt_clock_domain * clock_domain,unsigned long long timestamp,__itt_id taskid)
```

[Одноимённые определения макроса](macros.md#macro-2248)

Комментарий исходника

```
@ingroup clockdomain
@brief End an overlapped task instance.
@param[in] domain The domain for this task
@param[in] clock_domain The clock domain controlling the execution of this call.
@param[in] timestamp The user defined timestamp.
@param[in] taskid Explicit ID of finished task
```

<a id="sym-1835111"></a>

## __itt_mark_createA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4101 · prototype

```
__itt_mark_type ITTAPI __itt_mark_createA(const char * name)
```

[Одноимённые определения макроса](macros.md#macro-2159)

<a id="sym-1835112"></a>

## __itt_mark_createW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4102 · prototype

```
__itt_mark_type ITTAPI __itt_mark_createW(const wchar_t * name)
```

[Одноимённые определения макроса](macros.md#macro-2160)

<a id="sym-1835113"></a>

## __itt_mark_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4111 · prototype

```
__itt_mark_type ITTAPI __itt_mark_create(const char * name)
```

[Одноимённые определения макроса](macros.md#macro-2158)

<a id="sym-1835114"></a>

## __itt_markA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4166 · prototype

```
__itt_markA(__itt_mark_type mt,const char * parameter)
```

[Одноимённые определения макроса](macros.md#macro-2156)

<a id="sym-1835115"></a>

## __itt_markW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4167 · prototype

```
int ITTAPI __itt_markW(__itt_mark_type mt,const wchar_t * parameter)
```

[Одноимённые определения макроса](macros.md#macro-2157)

<a id="sym-1835116"></a>

## __itt_mark_globalA

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4224 · prototype

```
__itt_mark_globalA(__itt_mark_type mt,const char * parameter)
```

[Одноимённые определения макроса](macros.md#macro-2161)

<a id="sym-1835117"></a>

## __itt_mark_globalW

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4225 · prototype

```
int ITTAPI __itt_mark_globalW(__itt_mark_type mt,const wchar_t * parameter)
```

[Одноимённые определения макроса](macros.md#macro-2162)

<a id="sym-1835118"></a>

## __itt_mark_off

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4291 · prototype

```
__itt_mark_off(__itt_mark_type mt)
```

[Одноимённые определения макроса](macros.md#macro-2164)

Комментарий исходника

```
@brief Creates an "end" point for "continuous" mark with specified name.

- Returns zero value in case of success, non-zero value otherwise.
  Also returns non-zero value when preceding "begin" point for the
  mark with the same name failed to be created or not created.
- The mark of "continuous" type is placed to collection results in
  case of success. It appears in overtime view(s) as a special tick
  sign (different from "discrete" mark) together with line from
  corresponding "begin" mark to "end" mark.
@note Continuous marks can overlap and be nested inside each other.
Discrete mark can be nested inside marked region
@param[in] mt - mark, created by __itt_mark_create(const char* name) function
@return Returns zero value in case of success, non-zero value otherwise.
```

<a id="sym-1835119"></a>

## __itt_mark_global_off

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4312 · prototype

```
ITT_STUB (ITTAPI,int,mark_off,(__itt_mark_type mt))int ITTAPI __itt_mark_global_off(__itt_mark_type mt)
```

[Одноимённые определения макроса](macros.md#macro-2163)

Комментарий исходника

```
@brief Use this if necessary to create an "end" point for mark of process
@see int __itt_mark_off(__itt_mark_type mt);
```

<a id="sym-1835120"></a>

## __itt_stack_caller_create

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4353 · prototype

```
__itt_caller ITTAPI __itt_stack_caller_create(void)
```

[Одноимённые определения макроса](macros.md#macro-2221)

Комментарий исходника

```
@brief Create the stitch point e.g. a point in call stack where other stacks should be stitched to.
The function returns a unique identifier which is used to match the cut points with corresponding stitch points.
```

<a id="sym-1835121"></a>

## __itt_stack_caller_destroy

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4373 · prototype

```
ITT_STUB (ITTAPI,__itt_caller,stack_caller_create,(void))void ITTAPI __itt_stack_caller_destroy(__itt_caller id)
```

[Одноимённые определения макроса](macros.md#macro-2222)

Комментарий исходника

```
@brief Destroy the information about stitch point identified by the pointer previously returned by __itt_stack_caller_create()
```

<a id="sym-1835122"></a>

## __itt_stack_callee_enter

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4394 · prototype

```
ITT_STUBV (ITTAPI,void,stack_caller_destroy,(__itt_caller id))void ITTAPI __itt_stack_callee_enter(__itt_caller id)
```

[Одноимённые определения макроса](macros.md#macro-2219)

Комментарий исходника

```
@brief Sets the cut point. Stack from each event which occurs after this call will be cut
at the same stack level the function was called and stitched to the corresponding stitch point.
```

<a id="sym-1835123"></a>

## __itt_stack_callee_leave

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4414 · prototype

```
ITT_STUBV (ITTAPI,void,stack_callee_enter,(__itt_caller id))void ITTAPI __itt_stack_callee_leave(__itt_caller id)
```

[Одноимённые определения макроса](macros.md#macro-2220)

Комментарий исходника

```
@brief This function eliminates the cut point which was set by latest __itt_stack_callee_enter().
```

<a id="sym-1835124"></a>

## __itt_set_error_handler

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4456 · prototype

```
__itt_error_handler_t * __itt_set_error_handler(__itt_error_handler_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835125"></a>

## __itt_api_version

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4458 · prototype

```
const char * ITTAPI __itt_api_version(void)
```

[Одноимённые определения макроса](macros.md#macro-2093)

<a id="sym-1835126"></a>

## __itt_error_handler

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4465 · prototype

```
void __itt_error_handler(__itt_error_code code,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835127"></a>

## ITTNOTIFY_NAME

Source/ThirdParty/Intel/VTune/VTune-2023/include/ittnotify.h, строка 4466 · prototype

```
const int ITTNOTIFY_NAME(err)
```

[Одноимённые определения макроса](macros.md#macro-708)

<a id="sym-1835128"></a>

## zelTracerCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_api.h, строка 91 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCreate(const zel_tracer_desc_t * desc,zel_tracer_handle_t * phTracer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835129"></a>

## zelTracerDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_api.h, строка 115 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDestroy(zel_tracer_handle_t hTracer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835130"></a>

## zelTracerSetPrologues

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_api.h, строка 140 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerSetPrologues(zel_tracer_handle_t hTracer,zel_core_callbacks_t * pCoreCbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835131"></a>

## zelTracerSetEpilogues

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_api.h, строка 166 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerSetEpilogues(zel_tracer_handle_t hTracer,zel_core_callbacks_t * pCoreCbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835132"></a>

## zelTracerSetEnabled

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_api.h, строка 185 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerSetEnabled(zel_tracer_handle_t hTracer,ze_bool_t enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835133"></a>

## zelGetTracerApiProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_ddi.h, строка 80 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zelGetTracerApiProcAddrTable(ze_api_version_t version,zel_tracer_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835134"></a>

## zelTracerInitRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2000 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerInitRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnInitCb_t pfnInitCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835135"></a>

## zelTracerDriverGetRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2008 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDriverGetRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDriverGetCb_t pfnGetCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835136"></a>

## zelTracerInitDriversRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2016 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerInitDriversRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnInitDriversCb_t pfnInitDriversCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835137"></a>

## zelTracerDriverGetApiVersionRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2024 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDriverGetApiVersionRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDriverGetApiVersionCb_t pfnGetApiVersionCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835138"></a>

## zelTracerDriverGetPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2032 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDriverGetPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDriverGetPropertiesCb_t pfnGetPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835139"></a>

## zelTracerDriverGetIpcPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2040 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDriverGetIpcPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDriverGetIpcPropertiesCb_t pfnGetIpcPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835140"></a>

## zelTracerDriverGetExtensionPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2048 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDriverGetExtensionPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDriverGetExtensionPropertiesCb_t pfnGetExtensionPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835141"></a>

## zelTracerDriverGetExtensionFunctionAddressRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2056 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDriverGetExtensionFunctionAddressRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDriverGetExtensionFunctionAddressCb_t pfnGetExtensionFunctionAddressCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835142"></a>

## zelTracerDriverGetLastErrorDescriptionRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2064 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDriverGetLastErrorDescriptionRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDriverGetLastErrorDescriptionCb_t pfnGetLastErrorDescriptionCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835143"></a>

## zelTracerDeviceGetRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2072 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetCb_t pfnGetCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835144"></a>

## zelTracerDeviceGetRootDeviceRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2080 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetRootDeviceRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetRootDeviceCb_t pfnGetRootDeviceCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835145"></a>

## zelTracerDeviceGetSubDevicesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2088 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetSubDevicesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetSubDevicesCb_t pfnGetSubDevicesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835146"></a>

## zelTracerDeviceGetPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2096 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetPropertiesCb_t pfnGetPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835147"></a>

## zelTracerDeviceGetComputePropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2104 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetComputePropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetComputePropertiesCb_t pfnGetComputePropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835148"></a>

## zelTracerDeviceGetModulePropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2112 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetModulePropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetModulePropertiesCb_t pfnGetModulePropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835149"></a>

## zelTracerDeviceGetCommandQueueGroupPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2120 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetCommandQueueGroupPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetCommandQueueGroupPropertiesCb_t pfnGetCommandQueueGroupPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835150"></a>

## zelTracerDeviceGetMemoryPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2128 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetMemoryPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetMemoryPropertiesCb_t pfnGetMemoryPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835151"></a>

## zelTracerDeviceGetMemoryAccessPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2136 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetMemoryAccessPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetMemoryAccessPropertiesCb_t pfnGetMemoryAccessPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835152"></a>

## zelTracerDeviceGetCachePropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2144 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetCachePropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetCachePropertiesCb_t pfnGetCachePropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835153"></a>

## zelTracerDeviceGetImagePropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2152 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetImagePropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetImagePropertiesCb_t pfnGetImagePropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835154"></a>

## zelTracerDeviceGetExternalMemoryPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2160 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetExternalMemoryPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetExternalMemoryPropertiesCb_t pfnGetExternalMemoryPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835155"></a>

## zelTracerDeviceGetP2PPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2168 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetP2PPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetP2PPropertiesCb_t pfnGetP2PPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835156"></a>

## zelTracerDeviceCanAccessPeerRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2176 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceCanAccessPeerRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceCanAccessPeerCb_t pfnCanAccessPeerCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835157"></a>

## zelTracerDeviceGetStatusRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2184 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetStatusRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetStatusCb_t pfnGetStatusCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835158"></a>

## zelTracerDeviceGetGlobalTimestampsRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2192 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetGlobalTimestampsRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetGlobalTimestampsCb_t pfnGetGlobalTimestampsCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835159"></a>

## zelTracerContextCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2200 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerContextCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnContextCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835160"></a>

## zelTracerContextCreateExRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2208 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerContextCreateExRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnContextCreateExCb_t pfnCreateExCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835161"></a>

## zelTracerContextDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2216 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerContextDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnContextDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835162"></a>

## zelTracerContextGetStatusRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2224 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerContextGetStatusRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnContextGetStatusCb_t pfnGetStatusCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835163"></a>

## zelTracerCommandQueueCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2232 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandQueueCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandQueueCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835164"></a>

## zelTracerCommandQueueDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2240 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandQueueDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandQueueDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835165"></a>

## zelTracerCommandQueueExecuteCommandListsRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2248 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandQueueExecuteCommandListsRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandQueueExecuteCommandListsCb_t pfnExecuteCommandListsCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835166"></a>

## zelTracerCommandQueueSynchronizeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2256 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandQueueSynchronizeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandQueueSynchronizeCb_t pfnSynchronizeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835167"></a>

## zelTracerCommandQueueGetOrdinalRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2264 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandQueueGetOrdinalRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandQueueGetOrdinalCb_t pfnGetOrdinalCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835168"></a>

## zelTracerCommandQueueGetIndexRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2272 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandQueueGetIndexRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandQueueGetIndexCb_t pfnGetIndexCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835169"></a>

## zelTracerCommandListCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2280 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835170"></a>

## zelTracerCommandListCreateImmediateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2288 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListCreateImmediateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListCreateImmediateCb_t pfnCreateImmediateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835171"></a>

## zelTracerCommandListDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2296 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835172"></a>

## zelTracerCommandListCloseRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2304 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListCloseRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListCloseCb_t pfnCloseCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835173"></a>

## zelTracerCommandListResetRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2312 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListResetRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListResetCb_t pfnResetCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835174"></a>

## zelTracerCommandListAppendWriteGlobalTimestampRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2320 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendWriteGlobalTimestampRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendWriteGlobalTimestampCb_t pfnAppendWriteGlobalTimestampCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835175"></a>

## zelTracerCommandListHostSynchronizeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2328 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListHostSynchronizeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListHostSynchronizeCb_t pfnHostSynchronizeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835176"></a>

## zelTracerCommandListGetDeviceHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2336 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListGetDeviceHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListGetDeviceHandleCb_t pfnGetDeviceHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835177"></a>

## zelTracerCommandListGetContextHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2344 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListGetContextHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListGetContextHandleCb_t pfnGetContextHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835178"></a>

## zelTracerCommandListGetOrdinalRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2352 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListGetOrdinalRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListGetOrdinalCb_t pfnGetOrdinalCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835179"></a>

## zelTracerCommandListImmediateGetIndexRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2360 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListImmediateGetIndexRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListImmediateGetIndexCb_t pfnImmediateGetIndexCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835180"></a>

## zelTracerCommandListIsImmediateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2368 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListIsImmediateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListIsImmediateCb_t pfnIsImmediateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835181"></a>

## zelTracerCommandListAppendBarrierRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2376 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendBarrierRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendBarrierCb_t pfnAppendBarrierCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835182"></a>

## zelTracerCommandListAppendMemoryRangesBarrierRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2384 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendMemoryRangesBarrierRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendMemoryRangesBarrierCb_t pfnAppendMemoryRangesBarrierCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835183"></a>

## zelTracerContextSystemBarrierRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2392 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerContextSystemBarrierRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnContextSystemBarrierCb_t pfnSystemBarrierCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835184"></a>

## zelTracerCommandListAppendMemoryCopyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2400 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendMemoryCopyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendMemoryCopyCb_t pfnAppendMemoryCopyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835185"></a>

## zelTracerCommandListAppendMemoryFillRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2408 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendMemoryFillRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendMemoryFillCb_t pfnAppendMemoryFillCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835186"></a>

## zelTracerCommandListAppendMemoryCopyRegionRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2416 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendMemoryCopyRegionRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendMemoryCopyRegionCb_t pfnAppendMemoryCopyRegionCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835187"></a>

## zelTracerCommandListAppendMemoryCopyFromContextRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2424 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendMemoryCopyFromContextRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendMemoryCopyFromContextCb_t pfnAppendMemoryCopyFromContextCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835188"></a>

## zelTracerCommandListAppendImageCopyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2432 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendImageCopyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendImageCopyCb_t pfnAppendImageCopyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835189"></a>

## zelTracerCommandListAppendImageCopyRegionRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2440 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendImageCopyRegionRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendImageCopyRegionCb_t pfnAppendImageCopyRegionCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835190"></a>

## zelTracerCommandListAppendImageCopyToMemoryRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2448 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendImageCopyToMemoryRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendImageCopyToMemoryCb_t pfnAppendImageCopyToMemoryCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835191"></a>

## zelTracerCommandListAppendImageCopyFromMemoryRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2456 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendImageCopyFromMemoryRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendImageCopyFromMemoryCb_t pfnAppendImageCopyFromMemoryCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835192"></a>

## zelTracerCommandListAppendMemoryPrefetchRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2464 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendMemoryPrefetchRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendMemoryPrefetchCb_t pfnAppendMemoryPrefetchCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835193"></a>

## zelTracerCommandListAppendMemAdviseRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2472 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendMemAdviseRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendMemAdviseCb_t pfnAppendMemAdviseCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835194"></a>

## zelTracerEventPoolCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2480 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventPoolCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventPoolCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835195"></a>

## zelTracerEventPoolDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2488 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventPoolDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventPoolDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835196"></a>

## zelTracerEventCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2496 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835197"></a>

## zelTracerEventDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2504 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835198"></a>

## zelTracerEventPoolGetIpcHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2512 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventPoolGetIpcHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventPoolGetIpcHandleCb_t pfnGetIpcHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835199"></a>

## zelTracerEventPoolPutIpcHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2520 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventPoolPutIpcHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventPoolPutIpcHandleCb_t pfnPutIpcHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835200"></a>

## zelTracerEventPoolOpenIpcHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2528 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventPoolOpenIpcHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventPoolOpenIpcHandleCb_t pfnOpenIpcHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835201"></a>

## zelTracerEventPoolCloseIpcHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2536 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventPoolCloseIpcHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventPoolCloseIpcHandleCb_t pfnCloseIpcHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835202"></a>

## zelTracerCommandListAppendSignalEventRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2544 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendSignalEventRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendSignalEventCb_t pfnAppendSignalEventCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835203"></a>

## zelTracerCommandListAppendWaitOnEventsRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2552 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendWaitOnEventsRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendWaitOnEventsCb_t pfnAppendWaitOnEventsCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835204"></a>

## zelTracerEventHostSignalRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2560 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventHostSignalRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventHostSignalCb_t pfnHostSignalCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835205"></a>

## zelTracerEventHostSynchronizeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2568 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventHostSynchronizeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventHostSynchronizeCb_t pfnHostSynchronizeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835206"></a>

## zelTracerEventQueryStatusRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2576 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventQueryStatusRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventQueryStatusCb_t pfnQueryStatusCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835207"></a>

## zelTracerCommandListAppendEventResetRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2584 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendEventResetRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendEventResetCb_t pfnAppendEventResetCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835208"></a>

## zelTracerEventHostResetRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2592 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventHostResetRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventHostResetCb_t pfnHostResetCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835209"></a>

## zelTracerEventQueryKernelTimestampRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2600 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventQueryKernelTimestampRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventQueryKernelTimestampCb_t pfnQueryKernelTimestampCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835210"></a>

## zelTracerCommandListAppendQueryKernelTimestampsRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2608 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendQueryKernelTimestampsRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendQueryKernelTimestampsCb_t pfnAppendQueryKernelTimestampsCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835211"></a>

## zelTracerEventGetEventPoolRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2616 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventGetEventPoolRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventGetEventPoolCb_t pfnGetEventPoolCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835212"></a>

## zelTracerEventGetSignalScopeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2624 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventGetSignalScopeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventGetSignalScopeCb_t pfnGetSignalScopeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835213"></a>

## zelTracerEventGetWaitScopeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2632 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventGetWaitScopeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventGetWaitScopeCb_t pfnGetWaitScopeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835214"></a>

## zelTracerEventPoolGetContextHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2640 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventPoolGetContextHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventPoolGetContextHandleCb_t pfnGetContextHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835215"></a>

## zelTracerEventPoolGetFlagsRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2648 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventPoolGetFlagsRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventPoolGetFlagsCb_t pfnGetFlagsCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835216"></a>

## zelTracerFenceCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2656 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFenceCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFenceCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835217"></a>

## zelTracerFenceDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2664 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFenceDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFenceDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835218"></a>

## zelTracerFenceHostSynchronizeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2672 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFenceHostSynchronizeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFenceHostSynchronizeCb_t pfnHostSynchronizeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835219"></a>

## zelTracerFenceQueryStatusRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2680 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFenceQueryStatusRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFenceQueryStatusCb_t pfnQueryStatusCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835220"></a>

## zelTracerFenceResetRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2688 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFenceResetRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFenceResetCb_t pfnResetCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835221"></a>

## zelTracerImageGetPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2696 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerImageGetPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnImageGetPropertiesCb_t pfnGetPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835222"></a>

## zelTracerImageCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2704 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerImageCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnImageCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835223"></a>

## zelTracerImageDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2712 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerImageDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnImageDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835224"></a>

## zelTracerMemAllocSharedRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2720 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemAllocSharedRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemAllocSharedCb_t pfnAllocSharedCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835225"></a>

## zelTracerMemAllocDeviceRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2728 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemAllocDeviceRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemAllocDeviceCb_t pfnAllocDeviceCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835226"></a>

## zelTracerMemAllocHostRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2736 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemAllocHostRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemAllocHostCb_t pfnAllocHostCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835227"></a>

## zelTracerMemFreeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2744 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemFreeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemFreeCb_t pfnFreeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835228"></a>

## zelTracerMemGetAllocPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2752 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemGetAllocPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemGetAllocPropertiesCb_t pfnGetAllocPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835229"></a>

## zelTracerMemGetAddressRangeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2760 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemGetAddressRangeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemGetAddressRangeCb_t pfnGetAddressRangeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835230"></a>

## zelTracerMemGetIpcHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2768 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemGetIpcHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemGetIpcHandleCb_t pfnGetIpcHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835231"></a>

## zelTracerMemGetIpcHandleFromFileDescriptorExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2776 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemGetIpcHandleFromFileDescriptorExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemGetIpcHandleFromFileDescriptorExpCb_t pfnGetIpcHandleFromFileDescriptorExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835232"></a>

## zelTracerMemGetFileDescriptorFromIpcHandleExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2784 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemGetFileDescriptorFromIpcHandleExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemGetFileDescriptorFromIpcHandleExpCb_t pfnGetFileDescriptorFromIpcHandleExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835233"></a>

## zelTracerMemPutIpcHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2792 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemPutIpcHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemPutIpcHandleCb_t pfnPutIpcHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835234"></a>

## zelTracerMemOpenIpcHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2800 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemOpenIpcHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemOpenIpcHandleCb_t pfnOpenIpcHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835235"></a>

## zelTracerMemCloseIpcHandleRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2808 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemCloseIpcHandleRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemCloseIpcHandleCb_t pfnCloseIpcHandleCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835236"></a>

## zelTracerMemSetAtomicAccessAttributeExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2816 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemSetAtomicAccessAttributeExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemSetAtomicAccessAttributeExpCb_t pfnSetAtomicAccessAttributeExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835237"></a>

## zelTracerMemGetAtomicAccessAttributeExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2824 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemGetAtomicAccessAttributeExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemGetAtomicAccessAttributeExpCb_t pfnGetAtomicAccessAttributeExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835238"></a>

## zelTracerModuleCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2832 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835239"></a>

## zelTracerModuleDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2840 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835240"></a>

## zelTracerModuleDynamicLinkRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2848 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleDynamicLinkRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleDynamicLinkCb_t pfnDynamicLinkCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835241"></a>

## zelTracerModuleBuildLogDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2856 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleBuildLogDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleBuildLogDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835242"></a>

## zelTracerModuleBuildLogGetStringRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2864 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleBuildLogGetStringRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleBuildLogGetStringCb_t pfnGetStringCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835243"></a>

## zelTracerModuleGetNativeBinaryRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2872 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleGetNativeBinaryRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleGetNativeBinaryCb_t pfnGetNativeBinaryCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835244"></a>

## zelTracerModuleGetGlobalPointerRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2880 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleGetGlobalPointerRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleGetGlobalPointerCb_t pfnGetGlobalPointerCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835245"></a>

## zelTracerModuleGetKernelNamesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2888 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleGetKernelNamesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleGetKernelNamesCb_t pfnGetKernelNamesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835246"></a>

## zelTracerModuleGetPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2896 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleGetPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleGetPropertiesCb_t pfnGetPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835247"></a>

## zelTracerKernelCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2904 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835248"></a>

## zelTracerKernelDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2912 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835249"></a>

## zelTracerModuleGetFunctionPointerRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2920 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleGetFunctionPointerRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleGetFunctionPointerCb_t pfnGetFunctionPointerCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835250"></a>

## zelTracerKernelSetGroupSizeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2928 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelSetGroupSizeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelSetGroupSizeCb_t pfnSetGroupSizeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835251"></a>

## zelTracerKernelSuggestGroupSizeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2936 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelSuggestGroupSizeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelSuggestGroupSizeCb_t pfnSuggestGroupSizeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835252"></a>

## zelTracerKernelSuggestMaxCooperativeGroupCountRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2944 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelSuggestMaxCooperativeGroupCountRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelSuggestMaxCooperativeGroupCountCb_t pfnSuggestMaxCooperativeGroupCountCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835253"></a>

## zelTracerKernelSetArgumentValueRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2952 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelSetArgumentValueRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelSetArgumentValueCb_t pfnSetArgumentValueCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835254"></a>

## zelTracerKernelSetIndirectAccessRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2960 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelSetIndirectAccessRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelSetIndirectAccessCb_t pfnSetIndirectAccessCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835255"></a>

## zelTracerKernelGetIndirectAccessRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2968 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelGetIndirectAccessRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelGetIndirectAccessCb_t pfnGetIndirectAccessCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835256"></a>

## zelTracerKernelGetSourceAttributesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2976 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelGetSourceAttributesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelGetSourceAttributesCb_t pfnGetSourceAttributesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835257"></a>

## zelTracerKernelSetCacheConfigRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2984 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelSetCacheConfigRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelSetCacheConfigCb_t pfnSetCacheConfigCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835258"></a>

## zelTracerKernelGetPropertiesRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 2992 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelGetPropertiesRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelGetPropertiesCb_t pfnGetPropertiesCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835259"></a>

## zelTracerKernelGetNameRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3000 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelGetNameRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelGetNameCb_t pfnGetNameCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835260"></a>

## zelTracerCommandListAppendLaunchKernelRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3008 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendLaunchKernelRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendLaunchKernelCb_t pfnAppendLaunchKernelCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835261"></a>

## zelTracerCommandListAppendLaunchCooperativeKernelRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3016 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendLaunchCooperativeKernelRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendLaunchCooperativeKernelCb_t pfnAppendLaunchCooperativeKernelCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835262"></a>

## zelTracerCommandListAppendLaunchKernelIndirectRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3024 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendLaunchKernelIndirectRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendLaunchKernelIndirectCb_t pfnAppendLaunchKernelIndirectCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835263"></a>

## zelTracerCommandListAppendLaunchMultipleKernelsIndirectRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3032 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendLaunchMultipleKernelsIndirectRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendLaunchMultipleKernelsIndirectCb_t pfnAppendLaunchMultipleKernelsIndirectCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835264"></a>

## zelTracerContextMakeMemoryResidentRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3040 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerContextMakeMemoryResidentRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnContextMakeMemoryResidentCb_t pfnMakeMemoryResidentCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835265"></a>

## zelTracerContextEvictMemoryRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3048 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerContextEvictMemoryRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnContextEvictMemoryCb_t pfnEvictMemoryCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835266"></a>

## zelTracerContextMakeImageResidentRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3056 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerContextMakeImageResidentRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnContextMakeImageResidentCb_t pfnMakeImageResidentCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835267"></a>

## zelTracerContextEvictImageRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3064 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerContextEvictImageRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnContextEvictImageCb_t pfnEvictImageCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835268"></a>

## zelTracerSamplerCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3072 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerSamplerCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnSamplerCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835269"></a>

## zelTracerSamplerDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3080 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerSamplerDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnSamplerDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835270"></a>

## zelTracerVirtualMemReserveRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3088 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerVirtualMemReserveRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnVirtualMemReserveCb_t pfnReserveCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835271"></a>

## zelTracerVirtualMemFreeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3096 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerVirtualMemFreeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnVirtualMemFreeCb_t pfnFreeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835272"></a>

## zelTracerVirtualMemQueryPageSizeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3104 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerVirtualMemQueryPageSizeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnVirtualMemQueryPageSizeCb_t pfnQueryPageSizeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835273"></a>

## zelTracerPhysicalMemCreateRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3112 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerPhysicalMemCreateRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnPhysicalMemCreateCb_t pfnCreateCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835274"></a>

## zelTracerPhysicalMemDestroyRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3120 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerPhysicalMemDestroyRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnPhysicalMemDestroyCb_t pfnDestroyCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835275"></a>

## zelTracerVirtualMemMapRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3128 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerVirtualMemMapRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnVirtualMemMapCb_t pfnMapCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835276"></a>

## zelTracerVirtualMemUnmapRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3136 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerVirtualMemUnmapRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnVirtualMemUnmapCb_t pfnUnmapCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835277"></a>

## zelTracerVirtualMemSetAccessAttributeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3144 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerVirtualMemSetAccessAttributeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnVirtualMemSetAccessAttributeCb_t pfnSetAccessAttributeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835278"></a>

## zelTracerVirtualMemGetAccessAttributeRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3152 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerVirtualMemGetAccessAttributeRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnVirtualMemGetAccessAttributeCb_t pfnGetAccessAttributeCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835279"></a>

## zelTracerKernelSetGlobalOffsetExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3160 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelSetGlobalOffsetExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelSetGlobalOffsetExpCb_t pfnSetGlobalOffsetExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835280"></a>

## zelTracerKernelGetBinaryExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3168 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelGetBinaryExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelGetBinaryExpCb_t pfnGetBinaryExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835281"></a>

## zelTracerDeviceImportExternalSemaphoreExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3176 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceImportExternalSemaphoreExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceImportExternalSemaphoreExtCb_t pfnImportExternalSemaphoreExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835282"></a>

## zelTracerDeviceReleaseExternalSemaphoreExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3184 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceReleaseExternalSemaphoreExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceReleaseExternalSemaphoreExtCb_t pfnReleaseExternalSemaphoreExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835283"></a>

## zelTracerCommandListAppendSignalExternalSemaphoreExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3192 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendSignalExternalSemaphoreExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendSignalExternalSemaphoreExtCb_t pfnAppendSignalExternalSemaphoreExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835284"></a>

## zelTracerCommandListAppendWaitExternalSemaphoreExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3200 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendWaitExternalSemaphoreExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendWaitExternalSemaphoreExtCb_t pfnAppendWaitExternalSemaphoreExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835285"></a>

## zelTracerDeviceReserveCacheExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3208 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceReserveCacheExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceReserveCacheExtCb_t pfnReserveCacheExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835286"></a>

## zelTracerDeviceSetCacheAdviceExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3216 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceSetCacheAdviceExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceSetCacheAdviceExtCb_t pfnSetCacheAdviceExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835287"></a>

## zelTracerEventQueryTimestampsExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3224 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventQueryTimestampsExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventQueryTimestampsExpCb_t pfnQueryTimestampsExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835288"></a>

## zelTracerImageGetMemoryPropertiesExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3232 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerImageGetMemoryPropertiesExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnImageGetMemoryPropertiesExpCb_t pfnGetMemoryPropertiesExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835289"></a>

## zelTracerImageViewCreateExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3240 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerImageViewCreateExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnImageViewCreateExtCb_t pfnViewCreateExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835290"></a>

## zelTracerImageViewCreateExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3248 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerImageViewCreateExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnImageViewCreateExpCb_t pfnViewCreateExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835291"></a>

## zelTracerKernelSchedulingHintExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3256 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerKernelSchedulingHintExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnKernelSchedulingHintExpCb_t pfnSchedulingHintExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835292"></a>

## zelTracerDevicePciGetPropertiesExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3264 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDevicePciGetPropertiesExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDevicePciGetPropertiesExtCb_t pfnPciGetPropertiesExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835293"></a>

## zelTracerCommandListAppendImageCopyToMemoryExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3272 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendImageCopyToMemoryExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendImageCopyToMemoryExtCb_t pfnAppendImageCopyToMemoryExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835294"></a>

## zelTracerCommandListAppendImageCopyFromMemoryExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3280 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListAppendImageCopyFromMemoryExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListAppendImageCopyFromMemoryExtCb_t pfnAppendImageCopyFromMemoryExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835295"></a>

## zelTracerImageGetAllocPropertiesExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3288 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerImageGetAllocPropertiesExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnImageGetAllocPropertiesExtCb_t pfnGetAllocPropertiesExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835296"></a>

## zelTracerModuleInspectLinkageExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3296 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerModuleInspectLinkageExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnModuleInspectLinkageExtCb_t pfnInspectLinkageExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835297"></a>

## zelTracerMemFreeExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3304 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemFreeExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemFreeExtCb_t pfnFreeExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835298"></a>

## zelTracerFabricVertexGetExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3312 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFabricVertexGetExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFabricVertexGetExpCb_t pfnGetExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835299"></a>

## zelTracerFabricVertexGetSubVerticesExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3320 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFabricVertexGetSubVerticesExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFabricVertexGetSubVerticesExpCb_t pfnGetSubVerticesExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835300"></a>

## zelTracerFabricVertexGetPropertiesExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3328 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFabricVertexGetPropertiesExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFabricVertexGetPropertiesExpCb_t pfnGetPropertiesExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835301"></a>

## zelTracerFabricVertexGetDeviceExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3336 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFabricVertexGetDeviceExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFabricVertexGetDeviceExpCb_t pfnGetDeviceExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835302"></a>

## zelTracerDeviceGetFabricVertexExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3344 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDeviceGetFabricVertexExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDeviceGetFabricVertexExpCb_t pfnGetFabricVertexExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835303"></a>

## zelTracerFabricEdgeGetExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3352 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFabricEdgeGetExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFabricEdgeGetExpCb_t pfnGetExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835304"></a>

## zelTracerFabricEdgeGetVerticesExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3360 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFabricEdgeGetVerticesExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFabricEdgeGetVerticesExpCb_t pfnGetVerticesExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835305"></a>

## zelTracerFabricEdgeGetPropertiesExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3368 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerFabricEdgeGetPropertiesExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnFabricEdgeGetPropertiesExpCb_t pfnGetPropertiesExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835306"></a>

## zelTracerEventQueryKernelTimestampsExtRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3376 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerEventQueryKernelTimestampsExtRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnEventQueryKernelTimestampsExtCb_t pfnQueryKernelTimestampsExtCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835307"></a>

## zelTracerRTASBuilderCreateExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3384 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerRTASBuilderCreateExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnRTASBuilderCreateExpCb_t pfnCreateExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835308"></a>

## zelTracerRTASBuilderGetBuildPropertiesExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3392 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerRTASBuilderGetBuildPropertiesExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnRTASBuilderGetBuildPropertiesExpCb_t pfnGetBuildPropertiesExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835309"></a>

## zelTracerDriverRTASFormatCompatibilityCheckExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3400 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerDriverRTASFormatCompatibilityCheckExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnDriverRTASFormatCompatibilityCheckExpCb_t pfnRTASFormatCompatibilityCheckExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835310"></a>

## zelTracerRTASBuilderBuildExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3408 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerRTASBuilderBuildExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnRTASBuilderBuildExpCb_t pfnBuildExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835311"></a>

## zelTracerRTASBuilderDestroyExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3416 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerRTASBuilderDestroyExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnRTASBuilderDestroyExpCb_t pfnDestroyExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835312"></a>

## zelTracerRTASParallelOperationCreateExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3424 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerRTASParallelOperationCreateExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnRTASParallelOperationCreateExpCb_t pfnCreateExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835313"></a>

## zelTracerRTASParallelOperationGetPropertiesExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3432 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerRTASParallelOperationGetPropertiesExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnRTASParallelOperationGetPropertiesExpCb_t pfnGetPropertiesExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835314"></a>

## zelTracerRTASParallelOperationJoinExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3440 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerRTASParallelOperationJoinExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnRTASParallelOperationJoinExpCb_t pfnJoinExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835315"></a>

## zelTracerRTASParallelOperationDestroyExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3448 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerRTASParallelOperationDestroyExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnRTASParallelOperationDestroyExpCb_t pfnDestroyExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835316"></a>

## zelTracerMemGetPitchFor2dImageRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3456 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerMemGetPitchFor2dImageRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnMemGetPitchFor2dImageCb_t pfnGetPitchFor2dImageCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835317"></a>

## zelTracerImageGetDeviceOffsetExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3464 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerImageGetDeviceOffsetExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnImageGetDeviceOffsetExpCb_t pfnGetDeviceOffsetExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835318"></a>

## zelTracerCommandListCreateCloneExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3472 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListCreateCloneExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListCreateCloneExpCb_t pfnCreateCloneExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835319"></a>

## zelTracerCommandListImmediateAppendCommandListsExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3480 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListImmediateAppendCommandListsExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListImmediateAppendCommandListsExpCb_t pfnImmediateAppendCommandListsExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835320"></a>

## zelTracerCommandListGetNextCommandIdExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3488 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListGetNextCommandIdExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListGetNextCommandIdExpCb_t pfnGetNextCommandIdExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835321"></a>

## zelTracerCommandListGetNextCommandIdWithKernelsExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3496 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListGetNextCommandIdWithKernelsExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListGetNextCommandIdWithKernelsExpCb_t pfnGetNextCommandIdWithKernelsExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835322"></a>

## zelTracerCommandListUpdateMutableCommandsExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3504 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListUpdateMutableCommandsExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListUpdateMutableCommandsExpCb_t pfnUpdateMutableCommandsExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835323"></a>

## zelTracerCommandListUpdateMutableCommandSignalEventExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3512 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListUpdateMutableCommandSignalEventExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListUpdateMutableCommandSignalEventExpCb_t pfnUpdateMutableCommandSignalEventExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835324"></a>

## zelTracerCommandListUpdateMutableCommandWaitEventsExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3520 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListUpdateMutableCommandWaitEventsExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListUpdateMutableCommandWaitEventsExpCb_t pfnUpdateMutableCommandWaitEventsExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835325"></a>

## zelTracerCommandListUpdateMutableCommandKernelsExpRegisterCallback

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3528 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerCommandListUpdateMutableCommandKernelsExpRegisterCallback(zel_tracer_handle_t hTracer,zel_tracer_reg_t callback_type,ze_pfnCommandListUpdateMutableCommandKernelsExpCb_t pfnUpdateMutableCommandKernelsExpCb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835326"></a>

## zelTracerResetAllCallbacks

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/layers/zel_tracing_register_cb.h, строка 3536 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelTracerResetAllCallbacks(zel_tracer_handle_t hTracer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835327"></a>

## zelLoaderGetVersions

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/loader/ze_loader.h, строка 38 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelLoaderGetVersions(size_t * num_elems,zel_component_version_t * versions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835328"></a>

## zelLoaderTranslateHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/loader/ze_loader.h, строка 62 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zelLoaderTranslateHandle(zel_handle_type_t handleType,void * handleIn,void ** handleOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835329"></a>

## zelSetDriverTeardown

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/loader/ze_loader.h, строка 71 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zelSetDriverTeardown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1835330"></a>

## zelSetDelayLoaderContextTeardown

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/loader/ze_loader.h, строка 77 · prototype

```
ZE_DLLEXPORT void ZE_APICALL zelSetDelayLoaderContextTeardown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1835331"></a>

## zelLoaderContextTeardown

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/loader/ze_loader.h, строка 83 · prototype

```
ZE_DLLEXPORT void ZE_APICALL zelLoaderContextTeardown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1835332"></a>

## zelEnableTracingLayer

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/loader/ze_loader.h, строка 89 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zelEnableTracingLayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1835333"></a>

## zelCheckIsLoaderInTearDown

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/loader/ze_loader.h, строка 95 · prototype

```
ZE_DLLEXPORT bool ZE_APICALL zelCheckIsLoaderInTearDown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1835334"></a>

## zelDisableTracingLayer

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/loader/ze_loader.h, строка 101 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zelDisableTracingLayer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1835335"></a>

## zeInit

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1024 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeInit(ze_init_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835336"></a>

## zeDriverGet

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1058 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDriverGet(uint32_t * pCount,ze_driver_handle_t * phDrivers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835337"></a>

## zeInitDrivers

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1155 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeInitDrivers(uint32_t * pCount,ze_driver_handle_t * phDrivers,ze_init_driver_type_desc_t * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835338"></a>

## zeDriverGetApiVersion

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1218 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDriverGetApiVersion(ze_driver_handle_t hDriver,ze_api_version_t * version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835339"></a>

## zeDriverGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1273 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDriverGetProperties(ze_driver_handle_t hDriver,ze_driver_properties_t * pDriverProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835340"></a>

## zeDriverGetIpcProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1320 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDriverGetIpcProperties(ze_driver_handle_t hDriver,ze_driver_ipc_properties_t * pIpcProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835341"></a>

## zeDriverGetExtensionProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1362 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDriverGetExtensionProperties(ze_driver_handle_t hDriver,uint32_t * pCount,ze_driver_extension_properties_t * pExtensionProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835342"></a>

## zeDriverGetExtensionFunctionAddress

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1396 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDriverGetExtensionFunctionAddress(ze_driver_handle_t hDriver,const char * name,void ** ppFunctionAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835343"></a>

## zeDriverGetLastErrorDescription

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1426 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDriverGetLastErrorDescription(ze_driver_handle_t hDriver,const char ** ppString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835344"></a>

## zeDeviceGet

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1462 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGet(ze_driver_handle_t hDriver,uint32_t * pCount,ze_device_handle_t * phDevices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835345"></a>

## zeDeviceGetRootDevice

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1500 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetRootDevice(ze_device_handle_t hDevice,ze_device_handle_t * phRootDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835346"></a>

## zeDeviceGetSubDevices

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1533 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetSubDevices(ze_device_handle_t hDevice,uint32_t * pCount,ze_device_handle_t * phSubdevices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835347"></a>

## zeDeviceGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1668 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetProperties(ze_device_handle_t hDevice,ze_device_properties_t * pDeviceProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835348"></a>

## zeDeviceGetComputeProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1723 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetComputeProperties(ze_device_handle_t hDevice,ze_device_compute_properties_t * pComputeProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835349"></a>

## zeDeviceGetModuleProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1822 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetModuleProperties(ze_device_handle_t hDevice,ze_device_module_properties_t * pModuleProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835350"></a>

## zeDeviceGetCommandQueueGroupProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1885 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetCommandQueueGroupProperties(ze_device_handle_t hDevice,uint32_t * pCount,ze_command_queue_group_properties_t * pCommandQueueGroupProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835351"></a>

## zeDeviceGetMemoryProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 1955 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetMemoryProperties(ze_device_handle_t hDevice,uint32_t * pCount,ze_device_memory_properties_t * pMemProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835352"></a>

## zeDeviceGetMemoryAccessProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2029 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetMemoryAccessProperties(ze_device_handle_t hDevice,ze_device_memory_access_properties_t * pMemAccessProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835353"></a>

## zeDeviceGetCacheProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2079 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetCacheProperties(ze_device_handle_t hDevice,uint32_t * pCount,ze_device_cache_properties_t * pCacheProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835354"></a>

## zeDeviceGetImageProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2139 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetImageProperties(ze_device_handle_t hDevice,ze_device_image_properties_t * pImageProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835355"></a>

## zeDeviceGetExternalMemoryProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2176 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetExternalMemoryProperties(ze_device_handle_t hDevice,ze_device_external_memory_properties_t * pExternalMemoryProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835356"></a>

## zeDeviceGetP2PProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2225 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetP2PProperties(ze_device_handle_t hDevice,ze_device_handle_t hPeerDevice,ze_device_p2p_properties_t * pP2PProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835357"></a>

## zeDeviceCanAccessPeer

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2264 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceCanAccessPeer(ze_device_handle_t hDevice,ze_device_handle_t hPeerDevice,ze_bool_t * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835358"></a>

## zeDeviceGetStatus

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2293 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetStatus(ze_device_handle_t hDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835359"></a>

## zeDeviceGetGlobalTimestamps

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2319 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetGlobalTimestamps(ze_device_handle_t hDevice,uint64_t * hostTimestamp,uint64_t * deviceTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835360"></a>

## zeContextCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2380 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeContextCreate(ze_driver_handle_t hDriver,const ze_context_desc_t * desc,ze_context_handle_t * phContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835361"></a>

## zeContextCreateEx

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2411 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeContextCreateEx(ze_driver_handle_t hDriver,const ze_context_desc_t * desc,uint32_t numDevices,ze_device_handle_t * phDevices,ze_context_handle_t * phContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835362"></a>

## zeContextDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2449 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeContextDestroy(ze_context_handle_t hContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835363"></a>

## zeContextGetStatus

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2474 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeContextGetStatus(ze_context_handle_t hContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835364"></a>

## zeCommandQueueCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2583 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandQueueCreate(ze_context_handle_t hContext,ze_device_handle_t hDevice,const ze_command_queue_desc_t * desc,ze_command_queue_handle_t * phCommandQueue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835365"></a>

## zeCommandQueueDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2618 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandQueueDestroy(ze_command_queue_handle_t hCommandQueue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835366"></a>

## zeCommandQueueExecuteCommandLists

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2663 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandQueueExecuteCommandLists(ze_command_queue_handle_t hCommandQueue,uint32_t numCommandLists,ze_command_list_handle_t * phCommandLists,ze_fence_handle_t hFence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835367"></a>

## zeCommandQueueSynchronize

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2689 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandQueueSynchronize(ze_command_queue_handle_t hCommandQueue,uint64_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835368"></a>

## zeCommandQueueGetOrdinal

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2718 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandQueueGetOrdinal(ze_command_queue_handle_t hCommandQueue,uint32_t * pOrdinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835369"></a>

## zeCommandQueueGetIndex

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2741 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandQueueGetIndex(ze_command_queue_handle_t hCommandQueue,uint32_t * pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835370"></a>

## zeCommandListCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2830 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListCreate(ze_context_handle_t hContext,ze_device_handle_t hDevice,const ze_command_list_desc_t * desc,ze_command_list_handle_t * phCommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835371"></a>

## zeCommandListCreateImmediate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2872 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListCreateImmediate(ze_context_handle_t hContext,ze_device_handle_t hDevice,const ze_command_queue_desc_t * altdesc,ze_command_list_handle_t * phCommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835372"></a>

## zeCommandListDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2901 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListDestroy(ze_command_list_handle_t hCommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835373"></a>

## zeCommandListClose

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2922 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListClose(ze_command_list_handle_t hCommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835374"></a>

## zeCommandListReset

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2946 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListReset(ze_command_list_handle_t hCommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835375"></a>

## zeCommandListAppendWriteGlobalTimestamp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 2983 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendWriteGlobalTimestamp(ze_command_list_handle_t hCommandList,uint64_t * dstptr,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835376"></a>

## zeCommandListHostSynchronize

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3021 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListHostSynchronize(ze_command_list_handle_t hCommandList,uint64_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835377"></a>

## zeCommandListGetDeviceHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3050 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListGetDeviceHandle(ze_command_list_handle_t hCommandList,ze_device_handle_t * phDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835378"></a>

## zeCommandListGetContextHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3073 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListGetContextHandle(ze_command_list_handle_t hCommandList,ze_context_handle_t * phContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835379"></a>

## zeCommandListGetOrdinal

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3097 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListGetOrdinal(ze_command_list_handle_t hCommandList,uint32_t * pOrdinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835380"></a>

## zeCommandListImmediateGetIndex

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3125 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListImmediateGetIndex(ze_command_list_handle_t hCommandListImmediate,uint32_t * pIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835381"></a>

## zeCommandListIsImmediate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3149 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListIsImmediate(ze_command_list_handle_t hCommandList,ze_bool_t * pIsImmediate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835382"></a>

## zeCommandListAppendBarrier

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3196 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendBarrier(ze_command_list_handle_t hCommandList,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835383"></a>

## zeCommandListAppendMemoryRangesBarrier

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3236 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendMemoryRangesBarrier(ze_command_list_handle_t hCommandList,uint32_t numRanges,const size_t * pRangeSizes,const void ** pRanges,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835384"></a>

## zeContextSystemBarrier

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3271 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeContextSystemBarrier(ze_context_handle_t hContext,ze_device_handle_t hDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835385"></a>

## zeCommandListAppendMemoryCopy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3322 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendMemoryCopy(ze_command_list_handle_t hCommandList,void * dstptr,const void * srcptr,size_t size,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835386"></a>

## zeCommandListAppendMemoryFill

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3376 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendMemoryFill(ze_command_list_handle_t hCommandList,void * ptr,const void * pattern,size_t pattern_size,size_t size,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835387"></a>

## zeCommandListAppendMemoryCopyRegion

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3442 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendMemoryCopyRegion(ze_command_list_handle_t hCommandList,void * dstptr,const ze_copy_region_t * dstRegion,uint32_t dstPitch,uint32_t dstSlicePitch,const void * srcptr,const ze_copy_region_t * srcRegion,uint32_t srcPitch,uint32_t srcSlicePitch,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835388"></a>

## zeCommandListAppendMemoryCopyFromContext

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3497 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendMemoryCopyFromContext(ze_command_list_handle_t hCommandList,void * dstptr,ze_context_handle_t hContextSrc,const void * srcptr,size_t size,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835389"></a>

## zeCommandListAppendImageCopy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3542 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendImageCopy(ze_command_list_handle_t hCommandList,ze_image_handle_t hDstImage,ze_image_handle_t hSrcImage,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835390"></a>

## zeCommandListAppendImageCopyRegion

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3599 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendImageCopyRegion(ze_command_list_handle_t hCommandList,ze_image_handle_t hDstImage,ze_image_handle_t hSrcImage,const ze_image_region_t * pDstRegion,const ze_image_region_t * pSrcRegion,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835391"></a>

## zeCommandListAppendImageCopyToMemory

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3650 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendImageCopyToMemory(ze_command_list_handle_t hCommandList,void * dstptr,ze_image_handle_t hSrcImage,const ze_image_region_t * pSrcRegion,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835392"></a>

## zeCommandListAppendImageCopyFromMemory

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3700 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendImageCopyFromMemory(ze_command_list_handle_t hCommandList,ze_image_handle_t hDstImage,const void * srcptr,const ze_image_region_t * pDstRegion,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835393"></a>

## zeCommandListAppendMemoryPrefetch

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3752 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendMemoryPrefetch(ze_command_list_handle_t hCommandList,const void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835394"></a>

## zeCommandListAppendMemAdvise

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3815 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendMemAdvise(ze_command_list_handle_t hCommandList,ze_device_handle_t hDevice,const void * ptr,size_t size,ze_memory_advice_t advice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835395"></a>

## zeEventPoolCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3886 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventPoolCreate(ze_context_handle_t hContext,const ze_event_pool_desc_t * desc,uint32_t numDevices,ze_device_handle_t * phDevices,ze_event_pool_handle_t * phEventPool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835396"></a>

## zeEventPoolDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3922 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventPoolDestroy(ze_event_pool_handle_t hEventPool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835397"></a>

## zeEventCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 3995 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventCreate(ze_event_pool_handle_t hEventPool,const ze_event_desc_t * desc,ze_event_handle_t * phEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835398"></a>

## zeEventDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4028 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventDestroy(ze_event_handle_t hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835399"></a>

## zeEventPoolGetIpcHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4052 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventPoolGetIpcHandle(ze_event_pool_handle_t hEventPool,ze_ipc_event_pool_handle_t * phIpc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835400"></a>

## zeEventPoolPutIpcHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4082 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventPoolPutIpcHandle(ze_context_handle_t hContext,ze_ipc_event_pool_handle_t hIpc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835401"></a>

## zeEventPoolOpenIpcHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4122 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventPoolOpenIpcHandle(ze_context_handle_t hContext,ze_ipc_event_pool_handle_t hIpc,ze_event_pool_handle_t * phEventPool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835402"></a>

## zeEventPoolCloseIpcHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4147 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventPoolCloseIpcHandle(ze_event_pool_handle_t hEventPool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835403"></a>

## zeCommandListAppendSignalEvent

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4184 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendSignalEvent(ze_command_list_handle_t hCommandList,ze_event_handle_t hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835404"></a>

## zeCommandListAppendWaitOnEvents

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4213 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendWaitOnEvents(ze_command_list_handle_t hCommandList,uint32_t numEvents,ze_event_handle_t * phEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835405"></a>

## zeEventHostSignal

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4246 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventHostSignal(ze_event_handle_t hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835406"></a>

## zeEventHostSynchronize

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4273 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventHostSynchronize(ze_event_handle_t hEvent,uint64_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835407"></a>

## zeEventQueryStatus

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4308 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventQueryStatus(ze_event_handle_t hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835408"></a>

## zeCommandListAppendEventReset

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4340 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendEventReset(ze_command_list_handle_t hCommandList,ze_event_handle_t hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835409"></a>

## zeEventHostReset

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4366 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventHostReset(ze_event_handle_t hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835410"></a>

## zeEventQueryKernelTimestamp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4421 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventQueryKernelTimestamp(ze_event_handle_t hEvent,ze_kernel_timestamp_result_t * dstptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835411"></a>

## zeCommandListAppendQueryKernelTimestamps

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4462 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendQueryKernelTimestamps(ze_command_list_handle_t hCommandList,uint32_t numEvents,ze_event_handle_t * phEvents,void * dstptr,const size_t * pOffsets,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835412"></a>

## zeEventGetEventPool

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4496 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventGetEventPool(ze_event_handle_t hEvent,ze_event_pool_handle_t * phEventPool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835413"></a>

## zeEventGetSignalScope

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4519 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventGetSignalScope(ze_event_handle_t hEvent,ze_event_scope_flags_t * pSignalScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835414"></a>

## zeEventGetWaitScope

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4544 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventGetWaitScope(ze_event_handle_t hEvent,ze_event_scope_flags_t * pWaitScope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835415"></a>

## zeEventPoolGetContextHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4569 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventPoolGetContextHandle(ze_event_pool_handle_t hEventPool,ze_context_handle_t * phContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835416"></a>

## zeEventPoolGetFlags

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4592 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventPoolGetFlags(ze_event_pool_handle_t hEventPool,ze_event_pool_flags_t * pFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835417"></a>

## zeFenceCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4656 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFenceCreate(ze_command_queue_handle_t hCommandQueue,const ze_fence_desc_t * desc,ze_fence_handle_t * phFence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835418"></a>

## zeFenceDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4688 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFenceDestroy(ze_fence_handle_t hFence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835419"></a>

## zeFenceHostSynchronize

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4715 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFenceHostSynchronize(ze_fence_handle_t hFence,uint64_t timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835420"></a>

## zeFenceQueryStatus

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4749 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFenceQueryStatus(ze_fence_handle_t hFence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835421"></a>

## zeFenceReset

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4773 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFenceReset(ze_fence_handle_t hFence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835422"></a>

## zeImageGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 4990 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeImageGetProperties(ze_device_handle_t hDevice,const ze_image_desc_t * desc,ze_image_properties_t * pImageProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835423"></a>

## zeImageCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5026 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeImageCreate(ze_context_handle_t hContext,ze_device_handle_t hDevice,const ze_image_desc_t * desc,ze_image_handle_t * phImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835424"></a>

## zeImageDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5055 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeImageDestroy(ze_image_handle_t hImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835425"></a>

## zeMemAllocShared

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5162 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemAllocShared(ze_context_handle_t hContext,const ze_device_mem_alloc_desc_t * device_desc,const ze_host_mem_alloc_desc_t * host_desc,size_t size,size_t alignment,ze_device_handle_t hDevice,void ** pptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835426"></a>

## zeMemAllocDevice

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5206 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemAllocDevice(ze_context_handle_t hContext,const ze_device_mem_alloc_desc_t * device_desc,size_t size,size_t alignment,ze_device_handle_t hDevice,void ** pptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835427"></a>

## zeMemAllocHost

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5250 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemAllocHost(ze_context_handle_t hContext,const ze_host_mem_alloc_desc_t * host_desc,size_t size,size_t alignment,void ** pptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835428"></a>

## zeMemFree

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5284 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemFree(ze_context_handle_t hContext,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835429"></a>

## zeMemGetAllocProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5337 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemGetAllocProperties(ze_context_handle_t hContext,const void * ptr,ze_memory_allocation_properties_t * pMemAllocProperties,ze_device_handle_t * phDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835430"></a>

## zeMemGetAddressRange

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5361 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemGetAddressRange(ze_context_handle_t hContext,const void * ptr,void ** pBase,size_t * pSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835431"></a>

## zeMemGetIpcHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5392 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemGetIpcHandle(ze_context_handle_t hContext,const void * ptr,ze_ipc_mem_handle_t * pIpcHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835432"></a>

## zeMemGetIpcHandleFromFileDescriptorExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5420 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemGetIpcHandleFromFileDescriptorExp(ze_context_handle_t hContext,uint64_t handle,ze_ipc_mem_handle_t * pIpcHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835433"></a>

## zeMemGetFileDescriptorFromIpcHandleExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5446 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemGetFileDescriptorFromIpcHandleExp(ze_context_handle_t hContext,ze_ipc_mem_handle_t ipcHandle,uint64_t * pHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835434"></a>

## zeMemPutIpcHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5477 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemPutIpcHandle(ze_context_handle_t hContext,ze_ipc_mem_handle_t handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835435"></a>

## zeMemOpenIpcHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5521 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemOpenIpcHandle(ze_context_handle_t hContext,ze_device_handle_t hDevice,ze_ipc_mem_handle_t handle,ze_ipc_memory_flags_t flags,void ** pptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835436"></a>

## zeMemCloseIpcHandle

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5551 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemCloseIpcHandle(ze_context_handle_t hContext,const void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835437"></a>

## zeMemSetAtomicAccessAttributeExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5731 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemSetAtomicAccessAttributeExp(ze_context_handle_t hContext,ze_device_handle_t hDevice,const void * ptr,size_t size,ze_memory_atomic_attr_exp_flags_t attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835438"></a>

## zeMemGetAtomicAccessAttributeExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5762 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemGetAtomicAccessAttributeExp(ze_context_handle_t hContext,ze_device_handle_t hDevice,const void * ptr,size_t size,ze_memory_atomic_attr_exp_flags_t * pAttr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835439"></a>

## zeModuleCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5871 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleCreate(ze_context_handle_t hContext,ze_device_handle_t hDevice,const ze_module_desc_t * desc,ze_module_handle_t * phModule,ze_module_build_log_handle_t * phBuildLog)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835440"></a>

## zeModuleDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5903 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleDestroy(ze_module_handle_t hModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835441"></a>

## zeModuleDynamicLink

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5950 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleDynamicLink(uint32_t numModules,ze_module_handle_t * phModules,ze_module_build_log_handle_t * phLinkLog)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835442"></a>

## zeModuleBuildLogDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 5979 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleBuildLogDestroy(ze_module_build_log_handle_t hModuleBuildLog)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835443"></a>

## zeModuleBuildLogGetString

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6003 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleBuildLogGetString(ze_module_build_log_handle_t hModuleBuildLog,size_t * pSize,char * pBuildLog)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835444"></a>

## zeModuleGetNativeBinary

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6035 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleGetNativeBinary(ze_module_handle_t hModule,size_t * pSize,uint8_t * pModuleNativeBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835445"></a>

## zeModuleGetGlobalPointer

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6064 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleGetGlobalPointer(ze_module_handle_t hModule,const char * pGlobalName,size_t * pSize,void ** pptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835446"></a>

## zeModuleGetKernelNames

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6089 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleGetKernelNames(ze_module_handle_t hModule,uint32_t * pCount,const char ** pNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835447"></a>

## zeModuleGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6141 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleGetProperties(ze_module_handle_t hModule,ze_module_properties_t * pModuleProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835448"></a>

## zeKernelCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6198 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelCreate(ze_module_handle_t hModule,const ze_kernel_desc_t * desc,ze_kernel_handle_t * phKernel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835449"></a>

## zeKernelDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6226 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelDestroy(ze_kernel_handle_t hKernel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835450"></a>

## zeModuleGetFunctionPointer

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6255 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleGetFunctionPointer(ze_module_handle_t hModule,const char * pFunctionName,void ** pfnFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835451"></a>

## zeKernelSetGroupSize

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6281 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelSetGroupSize(ze_kernel_handle_t hKernel,uint32_t groupSizeX,uint32_t groupSizeY,uint32_t groupSizeZ)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835452"></a>

## zeKernelSuggestGroupSize

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6312 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelSuggestGroupSize(ze_kernel_handle_t hKernel,uint32_t globalSizeX,uint32_t globalSizeY,uint32_t globalSizeZ,uint32_t * groupSizeX,uint32_t * groupSizeY,uint32_t * groupSizeZ)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835453"></a>

## zeKernelSuggestMaxCooperativeGroupCount

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6340 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelSuggestMaxCooperativeGroupCount(ze_kernel_handle_t hKernel,uint32_t * totalGroupCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835454"></a>

## zeKernelSetArgumentValue

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6366 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelSetArgumentValue(ze_kernel_handle_t hKernel,uint32_t argIndex,size_t argSize,const void * pArgValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835455"></a>

## zeKernelSetIndirectAccess

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6408 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelSetIndirectAccess(ze_kernel_handle_t hKernel,ze_kernel_indirect_access_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835456"></a>

## zeKernelGetIndirectAccess

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6432 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelGetIndirectAccess(ze_kernel_handle_t hKernel,ze_kernel_indirect_access_flags_t * pFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835457"></a>

## zeKernelGetSourceAttributes

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6457 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelGetSourceAttributes(ze_kernel_handle_t hKernel,uint32_t * pSize,char ** pString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835458"></a>

## zeKernelSetCacheConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6503 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelSetCacheConfig(ze_kernel_handle_t hKernel,ze_cache_config_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835459"></a>

## zeKernelGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6591 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelGetProperties(ze_kernel_handle_t hKernel,ze_kernel_properties_t * pKernelProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835460"></a>

## zeKernelGetName

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6617 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelGetName(ze_kernel_handle_t hKernel,size_t * pSize,char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835461"></a>

## zeCommandListAppendLaunchKernel

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6663 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendLaunchKernel(ze_command_list_handle_t hCommandList,ze_kernel_handle_t hKernel,const ze_group_count_t * pLaunchFuncArgs,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835462"></a>

## zeCommandListAppendLaunchCooperativeKernel

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6707 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendLaunchCooperativeKernel(ze_command_list_handle_t hCommandList,ze_kernel_handle_t hKernel,const ze_group_count_t * pLaunchFuncArgs,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835463"></a>

## zeCommandListAppendLaunchKernelIndirect

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6752 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendLaunchKernelIndirect(ze_command_list_handle_t hCommandList,ze_kernel_handle_t hKernel,const ze_group_count_t * pLaunchArgumentsBuffer,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835464"></a>

## zeCommandListAppendLaunchMultipleKernelsIndirect

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6801 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendLaunchMultipleKernelsIndirect(ze_command_list_handle_t hCommandList,uint32_t numKernels,ze_kernel_handle_t * phKernels,const uint32_t * pCountBuffer,const ze_group_count_t * pLaunchArgumentsBuffer,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835465"></a>

## zeContextMakeMemoryResident

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 6978 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeContextMakeMemoryResident(ze_context_handle_t hContext,ze_device_handle_t hDevice,void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835466"></a>

## zeContextEvictMemory

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7008 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeContextEvictMemory(ze_context_handle_t hContext,ze_device_handle_t hDevice,void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835467"></a>

## zeContextMakeImageResident

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7035 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeContextMakeImageResident(ze_context_handle_t hContext,ze_device_handle_t hDevice,ze_image_handle_t hImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835468"></a>

## zeContextEvictImage

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7063 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeContextEvictImage(ze_context_handle_t hContext,ze_device_handle_t hDevice,ze_image_handle_t hImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835469"></a>

## zeSamplerCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7140 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeSamplerCreate(ze_context_handle_t hContext,ze_device_handle_t hDevice,const ze_sampler_desc_t * desc,ze_sampler_handle_t * phSampler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835470"></a>

## zeSamplerDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7169 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeSamplerDestroy(ze_sampler_handle_t hSampler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835471"></a>

## zeVirtualMemReserve

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7220 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeVirtualMemReserve(ze_context_handle_t hContext,const void * pStart,size_t size,void ** pptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835472"></a>

## zeVirtualMemFree

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7252 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeVirtualMemFree(ze_context_handle_t hContext,const void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835473"></a>

## zeVirtualMemQueryPageSize

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7280 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeVirtualMemQueryPageSize(ze_context_handle_t hContext,ze_device_handle_t hDevice,size_t size,size_t * pagesize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835474"></a>

## zePhysicalMemCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7343 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zePhysicalMemCreate(ze_context_handle_t hContext,ze_device_handle_t hDevice,ze_physical_mem_desc_t * desc,ze_physical_mem_handle_t * phPhysicalMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835475"></a>

## zePhysicalMemDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7372 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zePhysicalMemDestroy(ze_context_handle_t hContext,ze_physical_mem_handle_t hPhysicalMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835476"></a>

## zeVirtualMemMap

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7410 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeVirtualMemMap(ze_context_handle_t hContext,const void * ptr,size_t size,ze_physical_mem_handle_t hPhysicalMemory,size_t offset,ze_memory_access_attribute_t access)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835477"></a>

## zeVirtualMemUnmap

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7448 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeVirtualMemUnmap(ze_context_handle_t hContext,const void * ptr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835478"></a>

## zeVirtualMemSetAccessAttribute

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7480 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeVirtualMemSetAccessAttribute(ze_context_handle_t hContext,const void * ptr,size_t size,ze_memory_access_attribute_t access)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835479"></a>

## zeVirtualMemGetAccessAttribute

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7516 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeVirtualMemGetAccessAttribute(ze_context_handle_t hContext,const void * ptr,size_t size,ze_memory_access_attribute_t * access,size_t * outSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835480"></a>

## zeKernelSetGlobalOffsetExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7625 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelSetGlobalOffsetExp(ze_kernel_handle_t hKernel,uint32_t offsetX,uint32_t offsetY,uint32_t offsetZ)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835481"></a>

## zeKernelGetBinaryExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7730 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelGetBinaryExp(ze_kernel_handle_t hKernel,size_t * pSize,uint8_t * pKernelBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835482"></a>

## zeDeviceImportExternalSemaphoreExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7918 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceImportExternalSemaphoreExt(ze_device_handle_t hDevice,const ze_external_semaphore_ext_desc_t * desc,ze_external_semaphore_ext_handle_t * phSemaphore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835483"></a>

## zeDeviceReleaseExternalSemaphoreExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7944 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceReleaseExternalSemaphoreExt(ze_external_semaphore_ext_handle_t hSemaphore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835484"></a>

## zeCommandListAppendSignalExternalSemaphoreExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 7977 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendSignalExternalSemaphoreExt(ze_command_list_handle_t hCommandList,uint32_t numSemaphores,ze_external_semaphore_ext_handle_t * phSemaphores,ze_external_semaphore_signal_params_ext_t * signalParams,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835485"></a>

## zeCommandListAppendWaitExternalSemaphoreExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8019 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendWaitExternalSemaphoreExt(ze_command_list_handle_t hCommandList,uint32_t numSemaphores,ze_external_semaphore_ext_handle_t * phSemaphores,ze_external_semaphore_wait_params_ext_t * waitParams,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835486"></a>

## zeDeviceReserveCacheExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8109 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceReserveCacheExt(ze_device_handle_t hDevice,size_t cacheLevel,size_t cacheReservationSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835487"></a>

## zeDeviceSetCacheAdviceExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8138 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceSetCacheAdviceExt(ze_device_handle_t hDevice,void * ptr,size_t regionSize,ze_cache_ext_region_t cacheRegion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835488"></a>

## zeEventQueryTimestampsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8199 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventQueryTimestampsExp(ze_event_handle_t hEvent,ze_device_handle_t hDevice,uint32_t * pCount,ze_kernel_timestamp_result_t * pTimestamps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835489"></a>

## zeImageGetMemoryPropertiesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8272 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeImageGetMemoryPropertiesExp(ze_image_handle_t hImage,ze_image_memory_properties_exp_t * pMemoryProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835490"></a>

## zeImageViewCreateExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8338 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeImageViewCreateExt(ze_context_handle_t hContext,ze_device_handle_t hDevice,const ze_image_desc_t * desc,ze_image_handle_t hImage,ze_image_handle_t * phImageView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835491"></a>

## zeImageViewCreateExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8403 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeImageViewCreateExp(ze_context_handle_t hContext,ze_device_handle_t hDevice,const ze_image_desc_t * desc,ze_image_handle_t hImage,ze_image_handle_t * phImageView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835492"></a>

## zeKernelSchedulingHintExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8566 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeKernelSchedulingHintExp(ze_kernel_handle_t hKernel,ze_scheduling_hint_exp_desc_t * pHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835493"></a>

## zeDevicePciGetPropertiesExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8791 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDevicePciGetPropertiesExt(ze_device_handle_t hDevice,ze_pci_ext_properties_t * pPciProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835494"></a>

## zeCommandListAppendImageCopyToMemoryExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8906 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendImageCopyToMemoryExt(ze_command_list_handle_t hCommandList,void * dstptr,ze_image_handle_t hSrcImage,const ze_image_region_t * pSrcRegion,uint32_t destRowPitch,uint32_t destSlicePitch,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835495"></a>

## zeCommandListAppendImageCopyFromMemoryExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 8970 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListAppendImageCopyFromMemoryExt(ze_command_list_handle_t hCommandList,ze_image_handle_t hDstImage,const void * srcptr,const ze_image_region_t * pDstRegion,uint32_t srcRowPitch,uint32_t srcSlicePitch,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835496"></a>

## zeImageGetAllocPropertiesExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9039 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeImageGetAllocPropertiesExt(ze_context_handle_t hContext,ze_image_handle_t hImage,ze_image_allocation_ext_properties_t * pImageAllocProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835497"></a>

## zeModuleInspectLinkageExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9119 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeModuleInspectLinkageExt(ze_linkage_inspection_ext_desc_t * pInspectDesc,uint32_t numModules,ze_module_handle_t * phModules,ze_module_build_log_handle_t * phLog)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835498"></a>

## zeMemFreeExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9272 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemFreeExt(ze_context_handle_t hContext,const ze_memory_free_ext_desc_t * pMemFreeDesc,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835499"></a>

## zeFabricVertexGetExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9512 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFabricVertexGetExp(ze_driver_handle_t hDriver,uint32_t * pCount,ze_fabric_vertex_handle_t * phVertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835500"></a>

## zeFabricVertexGetSubVerticesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9547 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFabricVertexGetSubVerticesExp(ze_fabric_vertex_handle_t hVertex,uint32_t * pCount,ze_fabric_vertex_handle_t * phSubvertices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835501"></a>

## zeFabricVertexGetPropertiesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9578 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFabricVertexGetPropertiesExp(ze_fabric_vertex_handle_t hVertex,ze_fabric_vertex_exp_properties_t * pVertexProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835502"></a>

## zeFabricVertexGetDeviceExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9605 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFabricVertexGetDeviceExp(ze_fabric_vertex_handle_t hVertex,ze_device_handle_t * phDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835503"></a>

## zeDeviceGetFabricVertexExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9630 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDeviceGetFabricVertexExp(ze_device_handle_t hDevice,ze_fabric_vertex_handle_t * phVertex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835504"></a>

## zeFabricEdgeGetExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9656 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFabricEdgeGetExp(ze_fabric_vertex_handle_t hVertexA,ze_fabric_vertex_handle_t hVertexB,uint32_t * pCount,ze_fabric_edge_handle_t * phEdges)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835505"></a>

## zeFabricEdgeGetVerticesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9691 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFabricEdgeGetVerticesExp(ze_fabric_edge_handle_t hEdge,ze_fabric_vertex_handle_t * phVertexA,ze_fabric_vertex_handle_t * phVertexB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835506"></a>

## zeFabricEdgeGetPropertiesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 9715 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeFabricEdgeGetPropertiesExp(ze_fabric_edge_handle_t hEdge,ze_fabric_edge_exp_properties_t * pEdgeProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835507"></a>

## zeEventQueryKernelTimestampsExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10076 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeEventQueryKernelTimestampsExt(ze_event_handle_t hEvent,ze_device_handle_t hDevice,uint32_t * pCount,ze_event_query_kernel_timestamps_results_ext_properties_t * pResults)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835508"></a>

## zeRTASBuilderCreateExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10702 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeRTASBuilderCreateExp(ze_driver_handle_t hDriver,const ze_rtas_builder_exp_desc_t * pDescriptor,ze_rtas_builder_exp_handle_t * phBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835509"></a>

## zeRTASBuilderGetBuildPropertiesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10731 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeRTASBuilderGetBuildPropertiesExp(ze_rtas_builder_exp_handle_t hBuilder,const ze_rtas_builder_build_op_exp_desc_t * pBuildOpDescriptor,ze_rtas_builder_exp_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835510"></a>

## zeDriverRTASFormatCompatibilityCheckExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10760 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeDriverRTASFormatCompatibilityCheckExp(ze_driver_handle_t hDriver,ze_rtas_format_exp_t rtasFormatA,ze_rtas_format_exp_t rtasFormatB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835511"></a>

## zeRTASBuilderBuildExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10839 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeRTASBuilderBuildExp(ze_rtas_builder_exp_handle_t hBuilder,const ze_rtas_builder_build_op_exp_desc_t * pBuildOpDescriptor,void * pScratchBuffer,size_t scratchBufferSizeBytes,void * pRtasBuffer,size_t rtasBufferSizeBytes,ze_rtas_parallel_operation_exp_handle_t hParallelOperation,void * pBuildUserPtr,ze_rtas_aabb_exp_t * pBounds,size_t * pRtasBufferSizeBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835512"></a>

## zeRTASBuilderDestroyExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10875 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeRTASBuilderDestroyExp(ze_rtas_builder_exp_handle_t hBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835513"></a>

## zeRTASParallelOperationCreateExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10900 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeRTASParallelOperationCreateExp(ze_driver_handle_t hDriver,ze_rtas_parallel_operation_exp_handle_t * phParallelOperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835514"></a>

## zeRTASParallelOperationGetPropertiesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10929 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeRTASParallelOperationGetPropertiesExp(ze_rtas_parallel_operation_exp_handle_t hParallelOperation,ze_rtas_parallel_operation_exp_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835515"></a>

## zeRTASParallelOperationJoinExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10950 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeRTASParallelOperationJoinExp(ze_rtas_parallel_operation_exp_handle_t hParallelOperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835516"></a>

## zeRTASParallelOperationDestroyExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 10975 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeRTASParallelOperationDestroyExp(ze_rtas_parallel_operation_exp_handle_t hParallelOperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835517"></a>

## zeMemGetPitchFor2dImage

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11137 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeMemGetPitchFor2dImage(ze_context_handle_t hContext,ze_device_handle_t hDevice,size_t imageWidth,size_t imageHeight,unsigned int elementSizeInBytes,size_t * rowPitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835518"></a>

## zeImageGetDeviceOffsetExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11167 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeImageGetDeviceOffsetExp(ze_image_handle_t hImage,uint64_t * pDeviceOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835519"></a>

## zeCommandListCreateCloneExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11224 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListCreateCloneExp(ze_command_list_handle_t hCommandList,ze_command_list_handle_t * phClonedCommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835520"></a>

## zeCommandListImmediateAppendCommandListsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11275 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListImmediateAppendCommandListsExp(ze_command_list_handle_t hCommandListImmediate,uint32_t numCommandLists,ze_command_list_handle_t * phCommandLists,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835521"></a>

## zeCommandListGetNextCommandIdExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11483 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListGetNextCommandIdExp(ze_command_list_handle_t hCommandList,const ze_mutable_command_id_exp_desc_t * desc,uint64_t * pCommandId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835522"></a>

## zeCommandListGetNextCommandIdWithKernelsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11516 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListGetNextCommandIdWithKernelsExp(ze_command_list_handle_t hCommandList,const ze_mutable_command_id_exp_desc_t * desc,uint32_t numKernels,ze_kernel_handle_t * phKernels,uint64_t * pCommandId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835523"></a>

## zeCommandListUpdateMutableCommandsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11552 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListUpdateMutableCommandsExp(ze_command_list_handle_t hCommandList,const ze_mutable_commands_exp_desc_t * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835524"></a>

## zeCommandListUpdateMutableCommandSignalEventExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11583 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListUpdateMutableCommandSignalEventExp(ze_command_list_handle_t hCommandList,uint64_t commandId,ze_event_handle_t hSignalEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835525"></a>

## zeCommandListUpdateMutableCommandWaitEventsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11621 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListUpdateMutableCommandWaitEventsExp(ze_command_list_handle_t hCommandList,uint64_t commandId,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835526"></a>

## zeCommandListUpdateMutableCommandKernelsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_api.h, строка 11659 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zeCommandListUpdateMutableCommandKernelsExp(ze_command_list_handle_t hCommandList,uint32_t numKernels,uint64_t * pCommandId,ze_kernel_handle_t * phKernels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835527"></a>

## zeGetRTASBuilderExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 79 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetRTASBuilderExpProcAddrTable(ze_api_version_t version,ze_rtas_builder_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835528"></a>

## zeGetRTASParallelOperationExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 137 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetRTASParallelOperationExpProcAddrTable(ze_api_version_t version,ze_rtas_parallel_operation_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835529"></a>

## zeGetGlobalProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 181 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetGlobalProcAddrTable(ze_api_version_t version,ze_global_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835530"></a>

## zeGetDriverProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 267 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetDriverProcAddrTable(ze_api_version_t version,ze_driver_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835531"></a>

## zeGetDriverExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 304 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetDriverExpProcAddrTable(ze_api_version_t version,ze_driver_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835532"></a>

## zeGetDeviceProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 510 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetDeviceProcAddrTable(ze_api_version_t version,ze_device_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835533"></a>

## zeGetDeviceExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 546 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetDeviceExpProcAddrTable(ze_api_version_t version,ze_device_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835534"></a>

## zeGetContextProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 654 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetContextProcAddrTable(ze_api_version_t version,ze_context_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835535"></a>

## zeGetCommandQueueProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 733 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetCommandQueueProcAddrTable(ze_api_version_t version,ze_command_queue_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835536"></a>

## zeGetCommandListProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1160 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetCommandListProcAddrTable(ze_api_version_t version,ze_command_list_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835537"></a>

## zeGetCommandListExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1265 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetCommandListExpProcAddrTable(ze_api_version_t version,ze_command_list_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835538"></a>

## zeGetImageProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1339 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetImageProcAddrTable(ze_api_version_t version,ze_image_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835539"></a>

## zeGetImageExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1394 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetImageExpProcAddrTable(ze_api_version_t version,ze_image_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835540"></a>

## zeGetMemProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1543 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetMemProcAddrTable(ze_api_version_t version,ze_mem_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835541"></a>

## zeGetMemExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1611 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetMemExpProcAddrTable(ze_api_version_t version,ze_mem_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835542"></a>

## zeGetFenceProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1677 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetFenceProcAddrTable(ze_api_version_t version,ze_fence_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835543"></a>

## zeGetEventPoolProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1771 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetEventPoolProcAddrTable(ze_api_version_t version,ze_event_pool_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835544"></a>

## zeGetEventProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1886 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetEventProcAddrTable(ze_api_version_t version,ze_event_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835545"></a>

## zeGetEventExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 1924 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetEventExpProcAddrTable(ze_api_version_t version,ze_event_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835546"></a>

## zeGetModuleProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 2034 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetModuleProcAddrTable(ze_api_version_t version,ze_module_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835547"></a>

## zeGetModuleBuildLogProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 2078 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetModuleBuildLogProcAddrTable(ze_api_version_t version,ze_module_build_log_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835548"></a>

## zeGetKernelProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 2213 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetKernelProcAddrTable(ze_api_version_t version,ze_kernel_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835549"></a>

## zeGetKernelExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 2268 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetKernelExpProcAddrTable(ze_api_version_t version,ze_kernel_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835550"></a>

## zeGetSamplerProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 2313 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetSamplerProcAddrTable(ze_api_version_t version,ze_sampler_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835551"></a>

## zeGetPhysicalMemProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 2359 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetPhysicalMemProcAddrTable(ze_api_version_t version,ze_physical_mem_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835552"></a>

## zeGetVirtualMemProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 2458 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetVirtualMemProcAddrTable(ze_api_version_t version,ze_virtual_mem_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835553"></a>

## zeGetFabricVertexExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 2520 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetFabricVertexExpProcAddrTable(ze_api_version_t version,ze_fabric_vertex_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835554"></a>

## zeGetFabricEdgeExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/ze_ddi.h, строка 2575 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zeGetFabricEdgeExpProcAddrTable(ze_api_version_t version,ze_fabric_edge_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835555"></a>

## zesInit

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 619 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesInit(zes_init_flags_t flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835556"></a>

## zesDriverGet

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 645 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDriverGet(uint32_t * pCount,zes_driver_handle_t * phDrivers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835557"></a>

## zesDriverGetExtensionProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 690 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDriverGetExtensionProperties(zes_driver_handle_t hDriver,uint32_t * pCount,zes_driver_extension_properties_t * pExtensionProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835558"></a>

## zesDriverGetExtensionFunctionAddress

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 724 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDriverGetExtensionFunctionAddress(zes_driver_handle_t hDriver,const char * name,void ** ppFunctionAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835559"></a>

## zesDeviceGet

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 760 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceGet(zes_driver_handle_t hDriver,uint32_t * pCount,zes_device_handle_t * phDevices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835560"></a>

## zesDeviceGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 960 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceGetProperties(zes_device_handle_t hDevice,zes_device_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835561"></a>

## zesDeviceGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 984 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceGetState(zes_device_handle_t hDevice,zes_device_state_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835562"></a>

## zesDeviceReset

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1018 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceReset(zes_device_handle_t hDevice,ze_bool_t force)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835563"></a>

## zesDeviceResetExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1055 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceResetExt(zes_device_handle_t hDevice,zes_reset_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835564"></a>

## zesDeviceProcessesGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1108 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceProcessesGetState(zes_device_handle_t hDevice,uint32_t * pCount,zes_process_state_t * pProcesses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835565"></a>

## zesDevicePciGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1317 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDevicePciGetProperties(zes_device_handle_t hDevice,zes_pci_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835566"></a>

## zesDevicePciGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1340 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDevicePciGetState(zes_device_handle_t hDevice,zes_pci_state_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835567"></a>

## zesDevicePciGetBars

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1363 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDevicePciGetBars(zes_device_handle_t hDevice,uint32_t * pCount,zes_pci_bar_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835568"></a>

## zesDevicePciGetStats

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1396 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDevicePciGetStats(zes_device_handle_t hDevice,zes_pci_stats_t * pStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835569"></a>

## zesDeviceSetOverclockWaiver

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1608 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceSetOverclockWaiver(zes_device_handle_t hDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835570"></a>

## zesDeviceGetOverclockDomains

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1632 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceGetOverclockDomains(zes_device_handle_t hDevice,uint32_t * pOverclockDomains)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835571"></a>

## zesDeviceGetOverclockControls

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1662 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceGetOverclockControls(zes_device_handle_t hDevice,zes_overclock_domain_t domainType,uint32_t * pAvailableControls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835572"></a>

## zesDeviceResetOverclockSettings

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1689 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceResetOverclockSettings(zes_device_handle_t hDevice,ze_bool_t onShippedState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835573"></a>

## zesDeviceReadOverclockState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1719 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceReadOverclockState(zes_device_handle_t hDevice,zes_overclock_mode_t * pOverclockMode,ze_bool_t * pWaiverSetting,ze_bool_t * pOverclockState,zes_pending_action_t * pPendingAction,ze_bool_t * pPendingReset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835574"></a>

## zesDeviceEnumOverclockDomains

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1747 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumOverclockDomains(zes_device_handle_t hDevice,uint32_t * pCount,zes_overclock_handle_t * phDomainHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835575"></a>

## zesOverclockGetDomainProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1782 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesOverclockGetDomainProperties(zes_overclock_handle_t hDomainHandle,zes_overclock_properties_t * pDomainProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835576"></a>

## zesOverclockGetDomainVFProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1807 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesOverclockGetDomainVFProperties(zes_overclock_handle_t hDomainHandle,zes_vf_property_t * pVFProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835577"></a>

## zesOverclockGetDomainControlProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1834 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesOverclockGetDomainControlProperties(zes_overclock_handle_t hDomainHandle,zes_overclock_control_t DomainControl,zes_control_property_t * pControlProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835578"></a>

## zesOverclockGetControlCurrentValue

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1862 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesOverclockGetControlCurrentValue(zes_overclock_handle_t hDomainHandle,zes_overclock_control_t DomainControl,double * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835579"></a>

## zesOverclockGetControlPendingValue

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1890 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesOverclockGetControlPendingValue(zes_overclock_handle_t hDomainHandle,zes_overclock_control_t DomainControl,double * pValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835580"></a>

## zesOverclockSetControlUserValue

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1919 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesOverclockSetControlUserValue(zes_overclock_handle_t hDomainHandle,zes_overclock_control_t DomainControl,double pValue,zes_pending_action_t * pPendingAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835581"></a>

## zesOverclockGetControlState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1950 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesOverclockGetControlState(zes_overclock_handle_t hDomainHandle,zes_overclock_control_t DomainControl,zes_control_state_t * pControlState,zes_pending_action_t * pPendingAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835582"></a>

## zesOverclockGetVFPointValues

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 1981 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesOverclockGetVFPointValues(zes_overclock_handle_t hDomainHandle,zes_vf_type_t VFType,zes_vf_array_type_t VFArrayType,uint32_t PointIndex,uint32_t * PointValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835583"></a>

## zesOverclockSetVFPointValues

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2010 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesOverclockSetVFPointValues(zes_overclock_handle_t hDomainHandle,zes_vf_type_t VFType,uint32_t PointIndex,uint32_t PointValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835584"></a>

## zesDeviceEnumDiagnosticTestSuites

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2094 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumDiagnosticTestSuites(zes_device_handle_t hDevice,uint32_t * pCount,zes_diag_handle_t * phDiagnostics)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835585"></a>

## zesDiagnosticsGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2127 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDiagnosticsGetProperties(zes_diag_handle_t hDiagnostics,zes_diag_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835586"></a>

## zesDiagnosticsGetTests

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2155 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDiagnosticsGetTests(zes_diag_handle_t hDiagnostics,uint32_t * pCount,zes_diag_test_t * pTests)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835587"></a>

## zesDiagnosticsRunTests

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2197 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDiagnosticsRunTests(zes_diag_handle_t hDiagnostics,uint32_t startIndex,uint32_t endIndex,zes_diag_result_t * pResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835588"></a>

## zesDeviceEccAvailable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2278 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEccAvailable(zes_device_handle_t hDevice,ze_bool_t * pAvailable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835589"></a>

## zesDeviceEccConfigurable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2301 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEccConfigurable(zes_device_handle_t hDevice,ze_bool_t * pConfigurable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835590"></a>

## zesDeviceGetEccState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2324 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceGetEccState(zes_device_handle_t hDevice,zes_device_ecc_properties_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835591"></a>

## zesDeviceSetEccState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2354 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceSetEccState(zes_device_handle_t hDevice,const zes_device_ecc_desc_t * newState,zes_device_ecc_properties_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835592"></a>

## zesDeviceEnumEngineGroups

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2473 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumEngineGroups(zes_device_handle_t hDevice,uint32_t * pCount,zes_engine_handle_t * phEngine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835593"></a>

## zesEngineGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2506 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesEngineGetProperties(zes_engine_handle_t hEngine,zes_engine_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835594"></a>

## zesEngineGetActivity

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2531 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesEngineGetActivity(zes_engine_handle_t hEngine,zes_engine_stats_t * pStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835595"></a>

## zesDeviceEventRegister

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2599 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEventRegister(zes_device_handle_t hDevice,zes_event_type_flags_t events)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835596"></a>

## zesDriverEventListen

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2628 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDriverEventListen(ze_driver_handle_t hDriver,uint32_t timeout,uint32_t count,zes_device_handle_t * phDevices,uint32_t * pNumDeviceEvents,zes_event_type_flags_t * pEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835597"></a>

## zesDriverEventListenEx

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2673 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDriverEventListenEx(ze_driver_handle_t hDriver,uint64_t timeout,uint32_t count,zes_device_handle_t * phDevices,uint32_t * pNumDeviceEvents,zes_event_type_flags_t * pEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835598"></a>

## zesDeviceEnumFabricPorts

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2910 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumFabricPorts(zes_device_handle_t hDevice,uint32_t * pCount,zes_fabric_port_handle_t * phPort)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835599"></a>

## zesFabricPortGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2943 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFabricPortGetProperties(zes_fabric_port_handle_t hPort,zes_fabric_port_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835600"></a>

## zesFabricPortGetLinkType

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2966 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFabricPortGetLinkType(zes_fabric_port_handle_t hPort,zes_fabric_link_type_t * pLinkType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835601"></a>

## zesFabricPortGetConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 2990 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFabricPortGetConfig(zes_fabric_port_handle_t hPort,zes_fabric_port_config_t * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835602"></a>

## zesFabricPortSetConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3015 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFabricPortSetConfig(zes_fabric_port_handle_t hPort,const zes_fabric_port_config_t * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835603"></a>

## zesFabricPortGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3039 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFabricPortGetState(zes_fabric_port_handle_t hPort,zes_fabric_port_state_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835604"></a>

## zesFabricPortGetThroughput

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3064 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFabricPortGetThroughput(zes_fabric_port_handle_t hPort,zes_fabric_port_throughput_t * pThroughput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835605"></a>

## zesFabricPortGetFabricErrorCounters

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3092 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFabricPortGetFabricErrorCounters(zes_fabric_port_handle_t hPort,zes_fabric_port_error_counters_t * pErrors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835606"></a>

## zesFabricPortGetMultiPortThroughput

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3116 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFabricPortGetMultiPortThroughput(zes_device_handle_t hDevice,uint32_t numPorts,zes_fabric_port_handle_t * phPort,zes_fabric_port_throughput_t ** pThroughput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835607"></a>

## zesDeviceEnumFans

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3247 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumFans(zes_device_handle_t hDevice,uint32_t * pCount,zes_fan_handle_t * phFan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835608"></a>

## zesFanGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3280 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFanGetProperties(zes_fan_handle_t hFan,zes_fan_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835609"></a>

## zesFanGetConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3304 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFanGetConfig(zes_fan_handle_t hFan,zes_fan_config_t * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835610"></a>

## zesFanSetDefaultMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3328 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFanSetDefaultMode(zes_fan_handle_t hFan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835611"></a>

## zesFanSetFixedSpeedMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3355 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFanSetFixedSpeedMode(zes_fan_handle_t hFan,const zes_fan_speed_t * speed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835612"></a>

## zesFanSetSpeedTableMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3385 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFanSetSpeedTableMode(zes_fan_handle_t hFan,const zes_fan_speed_table_t * speedTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835613"></a>

## zesFanGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3412 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFanGetState(zes_fan_handle_t hFan,zes_fan_speed_units_t units,int32_t * pSpeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835614"></a>

## zesDeviceEnumFirmwares

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3464 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumFirmwares(zes_device_handle_t hDevice,uint32_t * pCount,zes_firmware_handle_t * phFirmware)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835615"></a>

## zesFirmwareGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3497 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFirmwareGetProperties(zes_firmware_handle_t hFirmware,zes_firmware_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835616"></a>

## zesFirmwareFlash

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3527 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFirmwareFlash(zes_firmware_handle_t hFirmware,void * pImage,uint32_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835617"></a>

## zesFirmwareGetFlashProgress

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3551 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFirmwareGetFlashProgress(zes_firmware_handle_t hFirmware,uint32_t * pCompletionPercent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835618"></a>

## zesFirmwareGetConsoleLogs

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3577 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFirmwareGetConsoleLogs(zes_firmware_handle_t hFirmware,size_t * pSize,char * pFirmwareLog)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835619"></a>

## zesDeviceEnumFrequencyDomains

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3804 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumFrequencyDomains(zes_device_handle_t hDevice,uint32_t * pCount,zes_freq_handle_t * phFrequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835620"></a>

## zesFrequencyGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3837 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyGetProperties(zes_freq_handle_t hFrequency,zes_freq_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835621"></a>

## zesFrequencyGetAvailableClocks

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3863 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyGetAvailableClocks(zes_freq_handle_t hFrequency,uint32_t * pCount,double * phFrequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835622"></a>

## zesFrequencyGetRange

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3894 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyGetRange(zes_freq_handle_t hFrequency,zes_freq_range_t * pLimits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835623"></a>

## zesFrequencySetRange

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3923 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencySetRange(zes_freq_handle_t hFrequency,const zes_freq_range_t * pLimits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835624"></a>

## zesFrequencyGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3948 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyGetState(zes_freq_handle_t hFrequency,zes_freq_state_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835625"></a>

## zesFrequencyGetThrottleTime

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3971 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyGetThrottleTime(zes_freq_handle_t hFrequency,zes_freq_throttle_time_t * pThrottleTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835626"></a>

## zesFrequencyOcGetCapabilities

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 3996 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcGetCapabilities(zes_freq_handle_t hFrequency,zes_oc_capabilities_t * pOcCapabilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835627"></a>

## zesFrequencyOcGetFrequencyTarget

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4029 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcGetFrequencyTarget(zes_freq_handle_t hFrequency,double * pCurrentOcFrequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835628"></a>

## zesFrequencyOcSetFrequencyTarget

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4063 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcSetFrequencyTarget(zes_freq_handle_t hFrequency,double CurrentOcFrequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835629"></a>

## zesFrequencyOcGetVoltageTarget

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4099 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcGetVoltageTarget(zes_freq_handle_t hFrequency,double * pCurrentVoltageTarget,double * pCurrentVoltageOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835630"></a>

## zesFrequencyOcSetVoltageTarget

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4134 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcSetVoltageTarget(zes_freq_handle_t hFrequency,double CurrentVoltageTarget,double CurrentVoltageOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835631"></a>

## zesFrequencyOcSetMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4171 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcSetMode(zes_freq_handle_t hFrequency,zes_oc_mode_t CurrentOcMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835632"></a>

## zesFrequencyOcGetMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4203 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcGetMode(zes_freq_handle_t hFrequency,zes_oc_mode_t * pCurrentOcMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835633"></a>

## zesFrequencyOcGetIccMax

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4230 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcGetIccMax(zes_freq_handle_t hFrequency,double * pOcIccMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835634"></a>

## zesFrequencyOcSetIccMax

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4263 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcSetIccMax(zes_freq_handle_t hFrequency,double ocIccMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835635"></a>

## zesFrequencyOcGetTjMax

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4289 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcGetTjMax(zes_freq_handle_t hFrequency,double * pOcTjMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835636"></a>

## zesFrequencyOcSetTjMax

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4322 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFrequencyOcSetTjMax(zes_freq_handle_t hFrequency,double ocTjMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835637"></a>

## zesDeviceEnumLeds

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4393 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumLeds(zes_device_handle_t hDevice,uint32_t * pCount,zes_led_handle_t * phLed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835638"></a>

## zesLedGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4426 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesLedGetProperties(zes_led_handle_t hLed,zes_led_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835639"></a>

## zesLedGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4449 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesLedGetState(zes_led_handle_t hLed,zes_led_state_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835640"></a>

## zesLedSetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4472 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesLedSetState(zes_led_handle_t hLed,ze_bool_t enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835641"></a>

## zesLedSetColor

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4499 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesLedSetColor(zes_led_handle_t hLed,const zes_led_color_t * pColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835642"></a>

## zesDeviceEnumMemoryModules

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4663 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumMemoryModules(zes_device_handle_t hDevice,uint32_t * pCount,zes_mem_handle_t * phMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835643"></a>

## zesMemoryGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4696 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesMemoryGetProperties(zes_mem_handle_t hMemory,zes_mem_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835644"></a>

## zesMemoryGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4719 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesMemoryGetState(zes_mem_handle_t hMemory,zes_mem_state_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835645"></a>

## zesMemoryGetBandwidth

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4744 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesMemoryGetBandwidth(zes_mem_handle_t hMemory,zes_mem_bandwidth_t * pBandwidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835646"></a>

## zesDeviceEnumPerformanceFactorDomains

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4792 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumPerformanceFactorDomains(zes_device_handle_t hDevice,uint32_t * pCount,zes_perf_handle_t * phPerf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835647"></a>

## zesPerformanceFactorGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4825 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPerformanceFactorGetProperties(zes_perf_handle_t hPerf,zes_perf_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835648"></a>

## zesPerformanceFactorGetConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4849 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPerformanceFactorGetConfig(zes_perf_handle_t hPerf,double * pFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835649"></a>

## zesPerformanceFactorSetConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 4876 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPerformanceFactorSetConfig(zes_perf_handle_t hPerf,double factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835650"></a>

## zesDeviceEnumPowerDomains

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5077 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumPowerDomains(zes_device_handle_t hDevice,uint32_t * pCount,zes_pwr_handle_t * phPower)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835651"></a>

## zesDeviceGetCardPowerDomain

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5113 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceGetCardPowerDomain(zes_device_handle_t hDevice,zes_pwr_handle_t * phPower)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835652"></a>

## zesPowerGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5136 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPowerGetProperties(zes_pwr_handle_t hPower,zes_power_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835653"></a>

## zesPowerGetEnergyCounter

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5159 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPowerGetEnergyCounter(zes_pwr_handle_t hPower,zes_power_energy_counter_t * pEnergy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835654"></a>

## zesPowerGetLimits

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5182 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPowerGetLimits(zes_pwr_handle_t hPower,zes_power_sustained_limit_t * pSustained,zes_power_burst_limit_t * pBurst,zes_power_peak_limit_t * pPeak)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835655"></a>

## zesPowerSetLimits

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5213 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPowerSetLimits(zes_pwr_handle_t hPower,const zes_power_sustained_limit_t * pSustained,const zes_power_burst_limit_t * pBurst,const zes_power_peak_limit_t * pPeak)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835656"></a>

## zesPowerGetEnergyThreshold

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5245 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPowerGetEnergyThreshold(zes_pwr_handle_t hPower,zes_energy_threshold_t * pThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835657"></a>

## zesPowerSetEnergyThreshold

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5287 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPowerSetEnergyThreshold(zes_pwr_handle_t hPower,double threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835658"></a>

## zesDeviceEnumPsus

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5363 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumPsus(zes_device_handle_t hDevice,uint32_t * pCount,zes_psu_handle_t * phPsu)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835659"></a>

## zesPsuGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5396 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPsuGetProperties(zes_psu_handle_t hPsu,zes_psu_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835660"></a>

## zesPsuGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5419 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPsuGetState(zes_psu_handle_t hPsu,zes_psu_state_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835661"></a>

## zesDeviceEnumRasErrorSets

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5548 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumRasErrorSets(zes_device_handle_t hDevice,uint32_t * pCount,zes_ras_handle_t * phRas)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835662"></a>

## zesRasGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5583 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesRasGetProperties(zes_ras_handle_t hRas,zes_ras_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835663"></a>

## zesRasGetConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5615 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesRasGetConfig(zes_ras_handle_t hRas,zes_ras_config_t * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835664"></a>

## zesRasSetConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5654 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesRasSetConfig(zes_ras_handle_t hRas,const zes_ras_config_t * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835665"></a>

## zesRasGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5682 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesRasGetState(zes_ras_handle_t hRas,ze_bool_t clear,zes_ras_state_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835666"></a>

## zesDeviceEnumSchedulers

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5799 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumSchedulers(zes_device_handle_t hDevice,uint32_t * pCount,zes_sched_handle_t * phScheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835667"></a>

## zesSchedulerGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5832 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesSchedulerGetProperties(zes_sched_handle_t hScheduler,zes_sched_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835668"></a>

## zesSchedulerGetCurrentMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5857 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesSchedulerGetCurrentMode(zes_sched_handle_t hScheduler,zes_sched_mode_t * pMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835669"></a>

## zesSchedulerGetTimeoutModeProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5882 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesSchedulerGetTimeoutModeProperties(zes_sched_handle_t hScheduler,ze_bool_t getDefaults,zes_sched_timeout_properties_t * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835670"></a>

## zesSchedulerGetTimesliceModeProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5909 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesSchedulerGetTimesliceModeProperties(zes_sched_handle_t hScheduler,ze_bool_t getDefaults,zes_sched_timeslice_properties_t * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835671"></a>

## zesSchedulerSetTimeoutMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5944 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesSchedulerSetTimeoutMode(zes_sched_handle_t hScheduler,zes_sched_timeout_properties_t * pProperties,ze_bool_t * pNeedReload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835672"></a>

## zesSchedulerSetTimesliceMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 5978 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesSchedulerSetTimesliceMode(zes_sched_handle_t hScheduler,zes_sched_timeslice_properties_t * pProperties,ze_bool_t * pNeedReload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835673"></a>

## zesSchedulerSetExclusiveMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6011 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesSchedulerSetExclusiveMode(zes_sched_handle_t hScheduler,ze_bool_t * pNeedReload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835674"></a>

## zesSchedulerSetComputeUnitDebugMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6045 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesSchedulerSetComputeUnitDebugMode(zes_sched_handle_t hScheduler,ze_bool_t * pNeedReload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835675"></a>

## zesDeviceEnumStandbyDomains

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6110 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumStandbyDomains(zes_device_handle_t hDevice,uint32_t * pCount,zes_standby_handle_t * phStandby)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835676"></a>

## zesStandbyGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6143 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesStandbyGetProperties(zes_standby_handle_t hStandby,zes_standby_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835677"></a>

## zesStandbyGetMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6166 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesStandbyGetMode(zes_standby_handle_t hStandby,zes_standby_promo_mode_t * pMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835678"></a>

## zesStandbySetMode

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6191 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesStandbySetMode(zes_standby_handle_t hStandby,zes_standby_promo_mode_t mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835679"></a>

## zesDeviceEnumTemperatureSensors

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6291 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumTemperatureSensors(zes_device_handle_t hDevice,uint32_t * pCount,zes_temp_handle_t * phTemperature)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835680"></a>

## zesTemperatureGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6324 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesTemperatureGetProperties(zes_temp_handle_t hTemperature,zes_temp_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835681"></a>

## zesTemperatureGetConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6353 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesTemperatureGetConfig(zes_temp_handle_t hTemperature,zes_temp_config_t * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835682"></a>

## zesTemperatureSetConfig

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6399 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesTemperatureSetConfig(zes_temp_handle_t hTemperature,const zes_temp_config_t * pConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835683"></a>

## zesTemperatureGetState

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6422 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesTemperatureGetState(zes_temp_handle_t hTemperature,double * pTemperature)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835684"></a>

## zesPowerGetLimitsExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6519 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPowerGetLimitsExt(zes_pwr_handle_t hPower,uint32_t * pCount,zes_power_limit_ext_desc_t * pSustained)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835685"></a>

## zesPowerSetLimitsExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6562 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesPowerSetLimitsExt(zes_pwr_handle_t hPower,uint32_t * pCount,zes_power_limit_ext_desc_t * pSustained)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835686"></a>

## zesEngineGetActivityExt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6634 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesEngineGetActivityExt(zes_engine_handle_t hEngine,uint32_t * pCount,zes_engine_stats_t * pStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835687"></a>

## zesRasGetStateExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6727 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesRasGetStateExp(zes_ras_handle_t hRas,uint32_t * pCount,zes_ras_state_exp_t * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835688"></a>

## zesRasClearStateExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6765 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesRasClearStateExp(zes_ras_handle_t hRas,zes_ras_error_category_exp_t category)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835689"></a>

## zesFirmwareGetSecurityVersionExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6937 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFirmwareGetSecurityVersionExp(zes_firmware_handle_t hFirmware,char * pVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835690"></a>

## zesFirmwareSetSecurityVersionExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 6959 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesFirmwareSetSecurityVersionExp(zes_firmware_handle_t hFirmware)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835691"></a>

## zesDeviceGetSubDevicePropertiesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7016 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceGetSubDevicePropertiesExp(zes_device_handle_t hDevice,uint32_t * pCount,zes_subdevice_exp_properties_t * pSubdeviceProps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835692"></a>

## zesDriverGetDeviceByUuidExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7050 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDriverGetDeviceByUuidExp(zes_driver_handle_t hDriver,zes_uuid_t uuid,zes_device_handle_t * phDevice,ze_bool_t * onSubdevice,uint32_t * subdeviceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835693"></a>

## zesDeviceEnumActiveVFExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7227 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumActiveVFExp(zes_device_handle_t hDevice,uint32_t * pCount,zes_vf_handle_t * phVFhandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835694"></a>

## zesVFManagementGetVFPropertiesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7262 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesVFManagementGetVFPropertiesExp(zes_vf_handle_t hVFhandle,zes_vf_exp_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835695"></a>

## zesVFManagementGetVFMemoryUtilizationExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7288 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesVFManagementGetVFMemoryUtilizationExp(zes_vf_handle_t hVFhandle,uint32_t * pCount,zes_vf_util_mem_exp_t * pMemUtil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835696"></a>

## zesVFManagementGetVFEngineUtilizationExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7326 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesVFManagementGetVFEngineUtilizationExp(zes_vf_handle_t hVFhandle,uint32_t * pCount,zes_vf_util_engine_exp_t * pEngineUtil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835697"></a>

## zesVFManagementSetVFTelemetryModeExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7363 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesVFManagementSetVFTelemetryModeExp(zes_vf_handle_t hVFhandle,zes_vf_info_util_exp_flags_t flags,ze_bool_t enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835698"></a>

## zesVFManagementSetVFTelemetrySamplingIntervalExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7390 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesVFManagementSetVFTelemetrySamplingIntervalExp(zes_vf_handle_t hVFhandle,zes_vf_info_util_exp_flags_t flag,uint64_t samplingInterval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835699"></a>

## zesDeviceEnumEnabledVFExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7415 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesDeviceEnumEnabledVFExp(zes_device_handle_t hDevice,uint32_t * pCount,zes_vf_handle_t * phVFhandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835700"></a>

## zesVFManagementGetVFCapabilitiesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7450 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesVFManagementGetVFCapabilitiesExp(zes_vf_handle_t hVFhandle,zes_vf_exp_capabilities_t * pCapability)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835701"></a>

## zesVFManagementGetVFMemoryUtilizationExp2

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7475 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesVFManagementGetVFMemoryUtilizationExp2(zes_vf_handle_t hVFhandle,uint32_t * pCount,zes_vf_util_mem_exp2_t * pMemUtil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835702"></a>

## zesVFManagementGetVFEngineUtilizationExp2

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7510 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesVFManagementGetVFEngineUtilizationExp2(zes_vf_handle_t hVFhandle,uint32_t * pCount,zes_vf_util_engine_exp2_t * pEngineUtil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835703"></a>

## zesVFManagementGetVFCapabilitiesExp2

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_api.h, строка 7543 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zesVFManagementGetVFCapabilitiesExp2(zes_vf_handle_t hVFhandle,zes_vf_exp2_capabilities_t * pCapability)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835704"></a>

## zesGetGlobalProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 45 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetGlobalProcAddrTable(ze_api_version_t version,zes_global_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835705"></a>

## zesGetDeviceProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 393 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetDeviceProcAddrTable(ze_api_version_t version,zes_device_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835706"></a>

## zesGetDeviceExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 448 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetDeviceExpProcAddrTable(ze_api_version_t version,zes_device_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835707"></a>

## zesGetDriverProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 526 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetDriverProcAddrTable(ze_api_version_t version,zes_driver_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835708"></a>

## zesGetDriverExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 565 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetDriverExpProcAddrTable(ze_api_version_t version,zes_driver_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835709"></a>

## zesGetOverclockProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 677 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetOverclockProcAddrTable(ze_api_version_t version,zes_overclock_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835710"></a>

## zesGetSchedulerProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 773 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetSchedulerProcAddrTable(ze_api_version_t version,zes_scheduler_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835711"></a>

## zesGetPerformanceFactorProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 825 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetPerformanceFactorProcAddrTable(ze_api_version_t version,zes_performance_factor_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835712"></a>

## zesGetPowerProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 923 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetPowerProcAddrTable(ze_api_version_t version,zes_power_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835713"></a>

## zesGetFrequencyProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1090 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetFrequencyProcAddrTable(ze_api_version_t version,zes_frequency_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835714"></a>

## zesGetEngineProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1143 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetEngineProcAddrTable(ze_api_version_t version,zes_engine_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835715"></a>

## zesGetStandbyProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1195 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetStandbyProcAddrTable(ze_api_version_t version,zes_standby_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835716"></a>

## zesGetFirmwareProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1257 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetFirmwareProcAddrTable(ze_api_version_t version,zes_firmware_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835717"></a>

## zesGetFirmwareExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1300 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetFirmwareExpProcAddrTable(ze_api_version_t version,zes_firmware_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835718"></a>

## zesGetMemoryProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1352 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetMemoryProcAddrTable(ze_api_version_t version,zes_memory_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835719"></a>

## zesGetFabricPortProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1446 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetFabricPortProcAddrTable(ze_api_version_t version,zes_fabric_port_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835720"></a>

## zesGetTemperatureProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1506 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetTemperatureProcAddrTable(ze_api_version_t version,zes_temperature_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835721"></a>

## zesGetPsuProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1550 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetPsuProcAddrTable(ze_api_version_t version,zes_psu_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835722"></a>

## zesGetFanProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1626 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetFanProcAddrTable(ze_api_version_t version,zes_fan_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835723"></a>

## zesGetLedProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1686 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetLedProcAddrTable(ze_api_version_t version,zes_led_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835724"></a>

## zesGetRasProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1747 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetRasProcAddrTable(ze_api_version_t version,zes_ras_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835725"></a>

## zesGetRasExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1792 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetRasExpProcAddrTable(ze_api_version_t version,zes_ras_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835726"></a>

## zesGetDiagnosticsProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1847 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetDiagnosticsProcAddrTable(ze_api_version_t version,zes_diagnostics_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835727"></a>

## zesGetVFManagementExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zes_ddi.h, строка 1953 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zesGetVFManagementExpProcAddrTable(ze_api_version_t version,zes_vf_management_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835728"></a>

## zetModuleGetDebugInfo

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 366 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetModuleGetDebugInfo(zet_module_handle_t hModule,zet_module_debug_info_format_t format,size_t * pSize,uint8_t * pDebugInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835729"></a>

## zetDeviceGetDebugProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 416 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDeviceGetDebugProperties(zet_device_handle_t hDevice,zet_device_debug_properties_t * pDebugProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835730"></a>

## zetDebugAttach

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 454 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugAttach(zet_device_handle_t hDevice,const zet_debug_config_t * config,zet_debug_session_handle_t * phDebug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835731"></a>

## zetDebugDetach

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 472 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugDetach(zet_debug_session_handle_t hDebug)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835732"></a>

## zetDebugReadEvent

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 603 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugReadEvent(zet_debug_session_handle_t hDebug,uint64_t timeout,zet_debug_event_t * event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835733"></a>

## zetDebugAcknowledgeEvent

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 629 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugAcknowledgeEvent(zet_debug_session_handle_t hDebug,const zet_debug_event_t * event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835734"></a>

## zetDebugInterrupt

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 648 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugInterrupt(zet_debug_session_handle_t hDebug,ze_device_thread_t thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835735"></a>

## zetDebugResume

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 667 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugResume(zet_debug_session_handle_t hDebug,ze_device_thread_t thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835736"></a>

## zetDebugReadMemory

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 719 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugReadMemory(zet_debug_session_handle_t hDebug,ze_device_thread_t thread,const zet_debug_memory_space_desc_t * desc,size_t size,void * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835737"></a>

## zetDebugWriteMemory

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 751 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugWriteMemory(zet_debug_session_handle_t hDebug,ze_device_thread_t thread,const zet_debug_memory_space_desc_t * desc,size_t size,const void * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835738"></a>

## zetDebugGetRegisterSetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 802 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugGetRegisterSetProperties(zet_device_handle_t hDevice,uint32_t * pCount,zet_debug_regset_properties_t * pRegisterSetProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835739"></a>

## zetDebugGetThreadRegisterSetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 834 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugGetThreadRegisterSetProperties(zet_debug_session_handle_t hDebug,ze_device_thread_t thread,uint32_t * pCount,zet_debug_regset_properties_t * pRegisterSetProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835740"></a>

## zetDebugReadRegisters

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 863 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugReadRegisters(zet_debug_session_handle_t hDebug,ze_device_thread_t thread,uint32_t type,uint32_t start,uint32_t count,void * pRegisterValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835741"></a>

## zetDebugWriteRegisters

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 890 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDebugWriteRegisters(zet_debug_session_handle_t hDebug,ze_device_thread_t thread,uint32_t type,uint32_t start,uint32_t count,void * pRegisterValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835742"></a>

## zetMetricGroupGet

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 927 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupGet(zet_device_handle_t hDevice,uint32_t * pCount,zet_metric_group_handle_t * phMetricGroups)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835743"></a>

## zetMetricGroupGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 998 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupGetProperties(zet_metric_group_handle_t hMetricGroup,zet_metric_group_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835744"></a>

## zetMetricGroupCalculateMetricValues

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1059 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupCalculateMetricValues(zet_metric_group_handle_t hMetricGroup,zet_metric_group_calculation_type_t type,size_t rawDataSize,const uint8_t * pRawData,uint32_t * pMetricValueCount,zet_typed_value_t * pMetricValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835745"></a>

## zetMetricGet

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1092 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGet(zet_metric_group_handle_t hMetricGroup,uint32_t * pCount,zet_metric_handle_t * phMetrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835746"></a>

## zetMetricGetProperties

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1162 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGetProperties(zet_metric_handle_t hMetric,zet_metric_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835747"></a>

## zetContextActivateMetricGroups

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1196 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetContextActivateMetricGroups(zet_context_handle_t hContext,zet_device_handle_t hDevice,uint32_t count,zet_metric_group_handle_t * phMetricGroups)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835748"></a>

## zetMetricStreamerOpen

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1253 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricStreamerOpen(zet_context_handle_t hContext,zet_device_handle_t hDevice,zet_metric_group_handle_t hMetricGroup,zet_metric_streamer_desc_t * desc,ze_event_handle_t hNotificationEvent,zet_metric_streamer_handle_t * phMetricStreamer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835749"></a>

## zetCommandListAppendMetricStreamerMarker

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1285 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetCommandListAppendMetricStreamerMarker(zet_command_list_handle_t hCommandList,zet_metric_streamer_handle_t hMetricStreamer,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835750"></a>

## zetMetricStreamerClose

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1307 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricStreamerClose(zet_metric_streamer_handle_t hMetricStreamer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835751"></a>

## zetMetricStreamerReadData

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1330 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricStreamerReadData(zet_metric_streamer_handle_t hMetricStreamer,uint32_t maxReportCount,size_t * pRawDataSize,uint8_t * pRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835752"></a>

## zetMetricQueryPoolCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1390 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricQueryPoolCreate(zet_context_handle_t hContext,zet_device_handle_t hDevice,zet_metric_group_handle_t hMetricGroup,const zet_metric_query_pool_desc_t * desc,zet_metric_query_pool_handle_t * phMetricQueryPool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835753"></a>

## zetMetricQueryPoolDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1420 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricQueryPoolDestroy(zet_metric_query_pool_handle_t hMetricQueryPool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835754"></a>

## zetMetricQueryCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1442 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricQueryCreate(zet_metric_query_pool_handle_t hMetricQueryPool,uint32_t index,zet_metric_query_handle_t * phMetricQuery)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835755"></a>

## zetMetricQueryDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1468 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricQueryDestroy(zet_metric_query_handle_t hMetricQuery)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835756"></a>

## zetMetricQueryReset

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1490 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricQueryReset(zet_metric_query_handle_t hMetricQuery)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835757"></a>

## zetCommandListAppendMetricQueryBegin

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1517 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetCommandListAppendMetricQueryBegin(zet_command_list_handle_t hCommandList,zet_metric_query_handle_t hMetricQuery)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835758"></a>

## zetCommandListAppendMetricQueryEnd

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1556 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetCommandListAppendMetricQueryEnd(zet_command_list_handle_t hCommandList,zet_metric_query_handle_t hMetricQuery,ze_event_handle_t hSignalEvent,uint32_t numWaitEvents,ze_event_handle_t * phWaitEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835759"></a>

## zetCommandListAppendMetricMemoryBarrier

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1580 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetCommandListAppendMetricMemoryBarrier(zet_command_list_handle_t hCommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835760"></a>

## zetMetricQueryGetData

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1601 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricQueryGetData(zet_metric_query_handle_t hMetricQuery,size_t * pRawDataSize,uint8_t * pRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835761"></a>

## zetKernelGetProfileInfo

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1700 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetKernelGetProfileInfo(zet_kernel_handle_t hKernel,zet_profile_properties_t * pProfileProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835762"></a>

## zetTracerExpCreate

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1766 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetTracerExpCreate(zet_context_handle_t hContext,const zet_tracer_exp_desc_t * desc,zet_tracer_exp_handle_t * phTracer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835763"></a>

## zetTracerExpDestroy

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1793 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetTracerExpDestroy(zet_tracer_exp_handle_t hTracer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835764"></a>

## zetTracerExpSetPrologues

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1820 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetTracerExpSetPrologues(zet_tracer_exp_handle_t hTracer,zet_core_callbacks_t * pCoreCbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835765"></a>

## zetTracerExpSetEpilogues

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1848 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetTracerExpSetEpilogues(zet_tracer_exp_handle_t hTracer,zet_core_callbacks_t * pCoreCbs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835766"></a>

## zetTracerExpSetEnabled

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1869 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetTracerExpSetEnabled(zet_tracer_exp_handle_t hTracer,ze_bool_t enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835767"></a>

## zetDeviceGetConcurrentMetricGroupsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 1914 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDeviceGetConcurrentMetricGroupsExp(zet_device_handle_t hDevice,uint32_t metricGroupCount,zet_metric_group_handle_t * phMetricGroups,uint32_t * pMetricGroupsCountPerConcurrentGroup,uint32_t * pConcurrentGroupCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835768"></a>

## zetMetricTracerCreateExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2019 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricTracerCreateExp(zet_context_handle_t hContext,zet_device_handle_t hDevice,uint32_t metricGroupCount,zet_metric_group_handle_t * phMetricGroups,zet_metric_tracer_exp_desc_t * desc,ze_event_handle_t hNotificationEvent,zet_metric_tracer_exp_handle_t * phMetricTracer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835769"></a>

## zetMetricTracerDestroyExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2048 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricTracerDestroyExp(zet_metric_tracer_exp_handle_t hMetricTracer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835770"></a>

## zetMetricTracerEnableExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2071 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricTracerEnableExp(zet_metric_tracer_exp_handle_t hMetricTracer,ze_bool_t synchronous)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835771"></a>

## zetMetricTracerDisableExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2099 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricTracerDisableExp(zet_metric_tracer_exp_handle_t hMetricTracer,ze_bool_t synchronous)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835772"></a>

## zetMetricTracerReadDataExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2133 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricTracerReadDataExp(zet_metric_tracer_exp_handle_t hMetricTracer,size_t * pRawDataSize,uint8_t * pRawData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835773"></a>

## zetMetricDecoderCreateExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2160 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricDecoderCreateExp(zet_metric_tracer_exp_handle_t hMetricTracer,zet_metric_decoder_exp_handle_t * phMetricDecoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835774"></a>

## zetMetricDecoderDestroyExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2177 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricDecoderDestroyExp(zet_metric_decoder_exp_handle_t phMetricDecoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835775"></a>

## zetMetricDecoderGetDecodableMetricsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2204 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricDecoderGetDecodableMetricsExp(zet_metric_decoder_exp_handle_t hMetricDecoder,uint32_t * pCount,zet_metric_handle_t * phMetrics)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835776"></a>

## zetMetricTracerDecodeExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2236 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricTracerDecodeExp(zet_metric_decoder_exp_handle_t phMetricDecoder,size_t * pRawDataSize,uint8_t * pRawData,uint32_t metricsCount,zet_metric_handle_t * phMetrics,uint32_t * pSetCount,uint32_t * pMetricEntriesCountPerSet,uint32_t * pMetricEntriesCount,zet_metric_entry_exp_t * pMetricEntries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835777"></a>

## zetMetricGroupCalculateMultipleMetricValuesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2379 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupCalculateMultipleMetricValuesExp(zet_metric_group_handle_t hMetricGroup,zet_metric_group_calculation_type_t type,size_t rawDataSize,const uint8_t * pRawData,uint32_t * pSetCount,uint32_t * pTotalMetricValueCount,uint32_t * pMetricCounts,zet_typed_value_t * pMetricValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835778"></a>

## zetMetricGroupGetGlobalTimestampsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2467 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupGetGlobalTimestampsExp(zet_metric_group_handle_t hMetricGroup,ze_bool_t synchronizedWithHost,uint64_t * globalTimestamp,uint64_t * metricTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835779"></a>

## zetMetricGroupGetExportDataExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2544 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupGetExportDataExp(zet_metric_group_handle_t hMetricGroup,const uint8_t * pRawData,size_t rawDataSize,size_t * pExportDataSize,uint8_t * pExportData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835780"></a>

## zetMetricGroupCalculateMetricExportDataExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2585 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupCalculateMetricExportDataExp(ze_driver_handle_t hDriver,zet_metric_group_calculation_type_t type,size_t exportDataSize,const uint8_t * pExportData,zet_metric_calculate_exp_desc_t * pCalculateDescriptor,uint32_t * pSetCount,uint32_t * pTotalMetricValueCount,uint32_t * pMetricCounts,zet_typed_value_t * pMetricValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835781"></a>

## zetMetricProgrammableGetExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2835 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricProgrammableGetExp(zet_device_handle_t hDevice,uint32_t * pCount,zet_metric_programmable_exp_handle_t * phMetricProgrammables)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835782"></a>

## zetMetricProgrammableGetPropertiesExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2865 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricProgrammableGetPropertiesExp(zet_metric_programmable_exp_handle_t hMetricProgrammable,zet_metric_programmable_exp_properties_t * pProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835783"></a>

## zetMetricProgrammableGetParamInfoExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2889 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricProgrammableGetParamInfoExp(zet_metric_programmable_exp_handle_t hMetricProgrammable,uint32_t * pParameterCount,zet_metric_programmable_param_info_exp_t * pParameterInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835784"></a>

## zetMetricProgrammableGetParamValueInfoExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2921 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricProgrammableGetParamValueInfoExp(zet_metric_programmable_exp_handle_t hMetricProgrammable,uint32_t parameterOrdinal,uint32_t * pValueInfoCount,zet_metric_programmable_param_value_info_exp_t * pValueInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835785"></a>

## zetMetricCreateFromProgrammableExp2

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 2963 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricCreateFromProgrammableExp2(zet_metric_programmable_exp_handle_t hMetricProgrammable,uint32_t parameterCount,zet_metric_programmable_param_value_exp_t * pParameterValues,const char * pName,const char * pDescription,uint32_t * pMetricHandleCount,zet_metric_handle_t * phMetricHandles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835786"></a>

## zetMetricCreateFromProgrammableExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 3005 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricCreateFromProgrammableExp(zet_metric_programmable_exp_handle_t hMetricProgrammable,zet_metric_programmable_param_value_exp_t * pParameterValues,uint32_t parameterCount,const char * pName,const char * pDescription,uint32_t * pMetricHandleCount,zet_metric_handle_t * phMetricHandles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835787"></a>

## zetDeviceCreateMetricGroupsFromMetricsExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 3049 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetDeviceCreateMetricGroupsFromMetricsExp(zet_device_handle_t hDevice,uint32_t metricCount,zet_metric_handle_t * phMetrics,const char * pMetricGroupNamePrefix,const char * pDescription,uint32_t * pMetricGroupCount,zet_metric_group_handle_t * phMetricGroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835788"></a>

## zetMetricGroupCreateExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 3094 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupCreateExp(zet_device_handle_t hDevice,const char * pName,const char * pDescription,zet_metric_group_sampling_type_flags_t samplingType,zet_metric_group_handle_t * phMetricGroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835789"></a>

## zetMetricGroupAddMetricExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 3134 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupAddMetricExp(zet_metric_group_handle_t hMetricGroup,zet_metric_handle_t hMetric,size_t * pErrorStringSize,char * pErrorString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835790"></a>

## zetMetricGroupRemoveMetricExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 3168 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupRemoveMetricExp(zet_metric_group_handle_t hMetricGroup,zet_metric_handle_t hMetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835791"></a>

## zetMetricGroupCloseExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 3205 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupCloseExp(zet_metric_group_handle_t hMetricGroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835792"></a>

## zetMetricGroupDestroyExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 3233 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricGroupDestroyExp(zet_metric_group_handle_t hMetricGroup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835793"></a>

## zetMetricDestroyExp

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_api.h, строка 3257 · prototype

```
ZE_APIEXPORT ze_result_t ZE_APICALL zetMetricDestroyExp(zet_metric_handle_t hMetric)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835794"></a>

## zetGetMetricProgrammableExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 74 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricProgrammableExpProcAddrTable(ze_api_version_t version,zet_metric_programmable_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835795"></a>

## zetGetMetricTracerExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 162 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricTracerExpProcAddrTable(ze_api_version_t version,zet_metric_tracer_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835796"></a>

## zetGetMetricDecoderExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 214 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricDecoderExpProcAddrTable(ze_api_version_t version,zet_metric_decoder_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835797"></a>

## zetGetDeviceProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 250 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetDeviceProcAddrTable(ze_api_version_t version,zet_device_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835798"></a>

## zetGetDeviceExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 302 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetDeviceExpProcAddrTable(ze_api_version_t version,zet_device_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835799"></a>

## zetGetContextProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 340 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetContextProcAddrTable(ze_api_version_t version,zet_context_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835800"></a>

## zetGetCommandListProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 403 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetCommandListProcAddrTable(ze_api_version_t version,zet_command_list_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835801"></a>

## zetGetModuleProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 441 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetModuleProcAddrTable(ze_api_version_t version,zet_module_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835802"></a>

## zetGetKernelProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 477 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetKernelProcAddrTable(ze_api_version_t version,zet_kernel_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835803"></a>

## zetGetMetricProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 522 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricProcAddrTable(ze_api_version_t version,zet_metric_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835804"></a>

## zetGetMetricExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 583 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricExpProcAddrTable(ze_api_version_t version,zet_metric_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835805"></a>

## zetGetMetricGroupProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 640 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricGroupProcAddrTable(ze_api_version_t version,zet_metric_group_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835806"></a>

## zetGetMetricGroupExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 761 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricGroupExpProcAddrTable(ze_api_version_t version,zet_metric_group_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835807"></a>

## zetGetMetricStreamerProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 818 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricStreamerProcAddrTable(ze_api_version_t version,zet_metric_streamer_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835808"></a>

## zetGetMetricQueryPoolProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 864 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricQueryPoolProcAddrTable(ze_api_version_t version,zet_metric_query_pool_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835809"></a>

## zetGetMetricQueryProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 924 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetMetricQueryProcAddrTable(ze_api_version_t version,zet_metric_query_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835810"></a>

## zetGetTracerExpProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 992 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetTracerExpProcAddrTable(ze_api_version_t version,zet_tracer_exp_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835811"></a>

## zetGetDebugProcAddrTable

Source/ThirdParty/Intel/oneAPILevelZero/1.21.9/include/zet_ddi.h, строка 1134 · prototype

```
ZE_DLLEXPORT ze_result_t ZE_APICALL zetGetDebugProcAddrTable(ze_api_version_t version,zet_debug_dditable_t * pDdiTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835812"></a>

## kiss_fft_alloc

Source/ThirdParty/Kiss_FFT/kiss_fft129/kiss_fft.h, строка 84 · prototype

```
kiss_fft_cfg kiss_fft_alloc(int nfft,int inverse_fft,void * mem,size_t * lenmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835813"></a>

## kiss_fft

Source/ThirdParty/Kiss_FFT/kiss_fft129/kiss_fft.h, строка 96 · prototype

```
void kiss_fft(kiss_fft_cfg cfg,const kiss_fft_cpx * fin,kiss_fft_cpx * fout)
```

Комментарий исходника

```
kiss_fft(cfg,in_out_buf)

Perform an FFT on a complex input buffer.
for a forward FFT,
fin should be  f[0] , f[1] , ... ,f[nfft-1]
fout will be   F[0] , F[1] , ... ,F[nfft-1]
Note that each element is complex and can be accessed like
f[k].r and f[k].i
```

<a id="sym-1835814"></a>

## kiss_fft_stride

Source/ThirdParty/Kiss_FFT/kiss_fft129/kiss_fft.h, строка 101 · prototype

```
void kiss_fft_stride(kiss_fft_cfg cfg,const kiss_fft_cpx * fin,kiss_fft_cpx * fout,int fin_stride)
```

Комментарий исходника

```
A more generic version of the above function. It reads its input from every Nth sample.
```

<a id="sym-1835815"></a>

## kiss_fft_cleanup

Source/ThirdParty/Kiss_FFT/kiss_fft129/kiss_fft.h, строка 111 · prototype

```
void kiss_fft_cleanup(void)
```

Комментарий исходника

```
Cleans up some memory that gets managed internally. Not necessary to call, but it might clean up 
your compiler output to call this before you exit.
```

<a id="sym-1835816"></a>

## kiss_fft_next_fast_size

Source/ThirdParty/Kiss_FFT/kiss_fft129/kiss_fft.h, строка 117 · prototype

```
int kiss_fft_next_fast_size(int n)
```

Комментарий исходника

```
Returns the smallest integer k, such that k>=n and k has only "fast" factors (2,3,5)
```

<a id="sym-1835817"></a>

## kfc_fft

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kfc.h, строка 35 · prototype

```
void kfc_fft(int nfft,const kiss_fft_cpx * fin,kiss_fft_cpx * fout)
```

Комментарий исходника

```
forward complex FFT
```

<a id="sym-1835818"></a>

## kfc_ifft

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kfc.h, строка 37 · prototype

```
void kfc_ifft(int nfft,const kiss_fft_cpx * fin,kiss_fft_cpx * fout)
```

Комментарий исходника

```
reverse complex FFT
```

<a id="sym-1835819"></a>

## kfc_cleanup

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kfc.h, строка 40 · prototype

```
void kfc_cleanup(void)
```

Комментарий исходника

```
free all cached objects
```

<a id="sym-1835820"></a>

## kiss_fftnd_alloc

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kiss_fftnd.h, строка 12 · prototype

```
kiss_fftnd_cfg kiss_fftnd_alloc(const int * dims,int ndims,int inverse_fft,void * mem,size_t * lenmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835821"></a>

## kiss_fftnd

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kiss_fftnd.h, строка 13 · prototype

```
void kiss_fftnd(kiss_fftnd_cfg cfg,const kiss_fft_cpx * fin,kiss_fft_cpx * fout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835822"></a>

## kiss_fftndr_alloc

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kiss_fftndr.h, строка 15 · prototype

```
kiss_fftndr_cfg kiss_fftndr_alloc(const int * dims,int ndims,int inverse_fft,void * mem,size_t * lenmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835823"></a>

## kiss_fftndr

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kiss_fftndr.h, строка 23 · prototype

```
void kiss_fftndr(kiss_fftndr_cfg cfg,const kiss_fft_scalar * timedata,kiss_fft_cpx * freqdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835824"></a>

## kiss_fftndri

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kiss_fftndr.h, строка 32 · prototype

```
void kiss_fftndri(kiss_fftndr_cfg cfg,const kiss_fft_cpx * freqdata,kiss_fft_scalar * timedata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835825"></a>

## kiss_fftr_alloc

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kiss_fftr.h, строка 21 · prototype

```
kiss_fftr_cfg kiss_fftr_alloc(int nfft,int inverse_fft,void * mem,size_t * lenmem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835826"></a>

## kiss_fftr

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kiss_fftr.h, строка 29 · prototype

```
void kiss_fftr(kiss_fftr_cfg cfg,const kiss_fft_scalar * timedata,kiss_fft_cpx * freqdata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835827"></a>

## kiss_fftri

Source/ThirdParty/Kiss_FFT/kiss_fft129/tools/kiss_fftr.h, строка 35 · prototype

```
void kiss_fftri(kiss_fftr_cfg cfg,const kiss_fft_cpx * freqdata,kiss_fft_scalar * timedata)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835828"></a>

## _TIFFGetFields

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 262 · prototype

```
const TIFFFieldArray * _TIFFGetFields(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835829"></a>

## _TIFFGetExifFields

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 263 · prototype

```
const TIFFFieldArray * _TIFFGetExifFields(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835830"></a>

## _TIFFGetGpsFields

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 264 · prototype

```
const TIFFFieldArray * _TIFFGetGpsFields(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835831"></a>

## _TIFFSetupFields

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 265 · prototype

```
void _TIFFSetupFields(TIFF * tif,const TIFFFieldArray * infoarray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835832"></a>

## _TIFFPrintFieldInfo

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 266 · prototype

```
void _TIFFPrintFieldInfo(TIFF *,FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835833"></a>

## _TIFFFillStriles

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 268 · prototype

```
int _TIFFFillStriles(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835834"></a>

## _TIFFMergeFields

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 299 · prototype

```
int _TIFFMergeFields(TIFF *,const TIFFField[],uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835835"></a>

## _TIFFFindOrRegisterField

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 300 · prototype

```
const TIFFField * _TIFFFindOrRegisterField(TIFF *,uint32,TIFFDataType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835836"></a>

## _TIFFCreateAnonField

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 301 · prototype

```
TIFFField * _TIFFCreateAnonField(TIFF *,uint32,TIFFDataType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835837"></a>

## _TIFFCheckFieldIsValidForCodec

Source/ThirdParty/LibTiff/Source/tif_dir.h, строка 302 · prototype

```
int _TIFFCheckFieldIsValidForCodec(TIFF * tif,ttag_t tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835838"></a>

## _TIFFFax3fillruns

Source/ThirdParty/LibTiff/Source/tif_fax3.h, строка 61 · prototype

```
void _TIFFFax3fillruns(unsigned char *,uint32 *,uint32 *,uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835839"></a>

## TIFFPredictorInit

Source/ThirdParty/LibTiff/Source/tif_predict.h, строка 67 · prototype

```
int TIFFPredictorInit(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835840"></a>

## TIFFPredictorCleanup

Source/ThirdParty/LibTiff/Source/tif_predict.h, строка 68 · prototype

```
int TIFFPredictorCleanup(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835841"></a>

## DECLARE_HANDLE

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 99 · prototype

```
DECLARE_HANDLE(thandle_t)
```

[Одноимённые определения макроса](macros.md#macro-320)

<a id="sym-1835842"></a>

## TIFFGetVersion

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 283 · prototype

```
const char * TIFFGetVersion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835843"></a>

## TIFFFindCODEC

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 285 · prototype

```
const TIFFCodec * TIFFFindCODEC(uint16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835844"></a>

## TIFFRegisterCODEC

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 286 · prototype

```
TIFFCodec * TIFFRegisterCODEC(uint16,const char *,TIFFInitMethod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835845"></a>

## TIFFUnRegisterCODEC

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 287 · prototype

```
void TIFFUnRegisterCODEC(TIFFCodec *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835846"></a>

## TIFFIsCODECConfigured

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 288 · prototype

```
int TIFFIsCODECConfigured(uint16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835847"></a>

## TIFFGetConfiguredCODECs

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 289 · prototype

```
TIFFCodec * TIFFGetConfiguredCODECs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835848"></a>

## _TIFFmalloc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 295 · prototype

```
void * _TIFFmalloc(tmsize_t s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835849"></a>

## _TIFFcalloc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 296 · prototype

```
void * _TIFFcalloc(tmsize_t nmemb,tmsize_t siz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835850"></a>

## _TIFFrealloc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 297 · prototype

```
void * _TIFFrealloc(void * p,tmsize_t s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835851"></a>

## _TIFFmemset

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 298 · prototype

```
void _TIFFmemset(void * p,int v,tmsize_t c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835852"></a>

## _TIFFmemcpy

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 299 · prototype

```
void _TIFFmemcpy(void * d,const void * s,tmsize_t c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835853"></a>

## _TIFFmemcmp

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 300 · prototype

```
int _TIFFmemcmp(const void * p1,const void * p2,tmsize_t c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835854"></a>

## _TIFFfree

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 301 · prototype

```
void _TIFFfree(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835855"></a>

## TIFFGetTagListCount

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 306 · prototype

```
int TIFFGetTagListCount(TIFF *)
```

Комментарий исходника

```
* Stuff, related to tag handling and creating custom tags.
```

<a id="sym-1835856"></a>

## TIFFGetTagListEntry

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 307 · prototype

```
uint32 TIFFGetTagListEntry(TIFF *,int tag_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835857"></a>

## TIFFFindField

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 319 · prototype

```
const TIFFField * TIFFFindField(TIFF *,uint32,TIFFDataType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835858"></a>

## TIFFFieldWithTag

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 320 · prototype

```
const TIFFField * TIFFFieldWithTag(TIFF *,uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835859"></a>

## TIFFFieldWithName

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 321 · prototype

```
const TIFFField * TIFFFieldWithName(TIFF *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835860"></a>

## TIFFFieldTag

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 323 · prototype

```
uint32 TIFFFieldTag(const TIFFField *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835861"></a>

## TIFFFieldName

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 324 · prototype

```
const char * TIFFFieldName(const TIFFField *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835862"></a>

## TIFFFieldDataType

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 325 · prototype

```
TIFFDataType TIFFFieldDataType(const TIFFField *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835863"></a>

## TIFFFieldPassCount

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 326 · prototype

```
int TIFFFieldPassCount(const TIFFField *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835864"></a>

## TIFFFieldReadCount

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 327 · prototype

```
int TIFFFieldReadCount(const TIFFField *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835865"></a>

## TIFFFieldWriteCount

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 328 · prototype

```
int TIFFFieldWriteCount(const TIFFField *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835866"></a>

## TIFFAccessTagMethods

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 340 · prototype

```
TIFFTagMethods * TIFFAccessTagMethods(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835867"></a>

## TIFFGetClientInfo

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 341 · prototype

```
void * TIFFGetClientInfo(TIFF *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835868"></a>

## TIFFSetClientInfo

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 342 · prototype

```
void TIFFSetClientInfo(TIFF *,void *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835869"></a>

## TIFFCleanup

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 344 · prototype

```
void TIFFCleanup(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835870"></a>

## TIFFClose

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 345 · prototype

```
void TIFFClose(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835871"></a>

## TIFFFlush

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 346 · prototype

```
int TIFFFlush(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835872"></a>

## TIFFFlushData

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 347 · prototype

```
int TIFFFlushData(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835873"></a>

## TIFFGetField

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 348 · prototype

```
int TIFFGetField(TIFF * tif,uint32 tag,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835874"></a>

## TIFFVGetField

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 349 · prototype

```
int TIFFVGetField(TIFF * tif,uint32 tag,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835875"></a>

## TIFFGetFieldDefaulted

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 350 · prototype

```
int TIFFGetFieldDefaulted(TIFF * tif,uint32 tag,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835876"></a>

## TIFFVGetFieldDefaulted

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 351 · prototype

```
int TIFFVGetFieldDefaulted(TIFF * tif,uint32 tag,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835877"></a>

## TIFFReadDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 352 · prototype

```
int TIFFReadDirectory(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835878"></a>

## TIFFReadCustomDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 353 · prototype

```
int TIFFReadCustomDirectory(TIFF * tif,toff_t diroff,const TIFFFieldArray * infoarray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835879"></a>

## TIFFReadEXIFDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 354 · prototype

```
int TIFFReadEXIFDirectory(TIFF * tif,toff_t diroff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835880"></a>

## TIFFReadGPSDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 355 · prototype

```
int TIFFReadGPSDirectory(TIFF * tif,toff_t diroff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835881"></a>

## TIFFScanlineSize64

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 356 · prototype

```
uint64 TIFFScanlineSize64(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835882"></a>

## TIFFScanlineSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 357 · prototype

```
tmsize_t TIFFScanlineSize(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835883"></a>

## TIFFRasterScanlineSize64

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 358 · prototype

```
uint64 TIFFRasterScanlineSize64(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835884"></a>

## TIFFRasterScanlineSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 359 · prototype

```
tmsize_t TIFFRasterScanlineSize(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835885"></a>

## TIFFStripSize64

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 360 · prototype

```
uint64 TIFFStripSize64(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835886"></a>

## TIFFStripSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 361 · prototype

```
tmsize_t TIFFStripSize(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835887"></a>

## TIFFRawStripSize64

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 362 · prototype

```
uint64 TIFFRawStripSize64(TIFF * tif,uint32 strip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835888"></a>

## TIFFRawStripSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 363 · prototype

```
tmsize_t TIFFRawStripSize(TIFF * tif,uint32 strip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835889"></a>

## TIFFVStripSize64

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 364 · prototype

```
uint64 TIFFVStripSize64(TIFF * tif,uint32 nrows)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835890"></a>

## TIFFVStripSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 365 · prototype

```
tmsize_t TIFFVStripSize(TIFF * tif,uint32 nrows)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835891"></a>

## TIFFTileRowSize64

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 366 · prototype

```
uint64 TIFFTileRowSize64(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835892"></a>

## TIFFTileRowSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 367 · prototype

```
tmsize_t TIFFTileRowSize(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835893"></a>

## TIFFTileSize64

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 368 · prototype

```
uint64 TIFFTileSize64(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835894"></a>

## TIFFTileSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 369 · prototype

```
tmsize_t TIFFTileSize(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835895"></a>

## TIFFVTileSize64

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 370 · prototype

```
uint64 TIFFVTileSize64(TIFF * tif,uint32 nrows)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835896"></a>

## TIFFVTileSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 371 · prototype

```
tmsize_t TIFFVTileSize(TIFF * tif,uint32 nrows)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835897"></a>

## TIFFDefaultStripSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 372 · prototype

```
uint32 TIFFDefaultStripSize(TIFF * tif,uint32 request)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835898"></a>

## TIFFDefaultTileSize

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 373 · prototype

```
void TIFFDefaultTileSize(TIFF *,uint32 *,uint32 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835899"></a>

## TIFFFileno

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 374 · prototype

```
int TIFFFileno(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835900"></a>

## TIFFSetFileno

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 375 · prototype

```
int TIFFSetFileno(TIFF *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835901"></a>

## TIFFClientdata

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 376 · prototype

```
thandle_t TIFFClientdata(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835902"></a>

## TIFFSetClientdata

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 377 · prototype

```
thandle_t TIFFSetClientdata(TIFF *,thandle_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835903"></a>

## TIFFGetMode

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 378 · prototype

```
int TIFFGetMode(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835904"></a>

## TIFFSetMode

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 379 · prototype

```
int TIFFSetMode(TIFF *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835905"></a>

## TIFFIsTiled

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 380 · prototype

```
int TIFFIsTiled(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835906"></a>

## TIFFIsByteSwapped

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 381 · prototype

```
int TIFFIsByteSwapped(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835907"></a>

## TIFFIsUpSampled

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 382 · prototype

```
int TIFFIsUpSampled(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835908"></a>

## TIFFIsMSB2LSB

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 383 · prototype

```
int TIFFIsMSB2LSB(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835909"></a>

## TIFFIsBigEndian

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 384 · prototype

```
int TIFFIsBigEndian(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835910"></a>

## TIFFGetReadProc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 385 · prototype

```
TIFFReadWriteProc TIFFGetReadProc(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835911"></a>

## TIFFGetWriteProc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 386 · prototype

```
TIFFReadWriteProc TIFFGetWriteProc(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835912"></a>

## TIFFGetSeekProc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 387 · prototype

```
TIFFSeekProc TIFFGetSeekProc(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835913"></a>

## TIFFGetCloseProc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 388 · prototype

```
TIFFCloseProc TIFFGetCloseProc(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835914"></a>

## TIFFGetSizeProc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 389 · prototype

```
TIFFSizeProc TIFFGetSizeProc(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835915"></a>

## TIFFGetMapFileProc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 390 · prototype

```
TIFFMapFileProc TIFFGetMapFileProc(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835916"></a>

## TIFFGetUnmapFileProc

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 391 · prototype

```
TIFFUnmapFileProc TIFFGetUnmapFileProc(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835917"></a>

## TIFFCurrentRow

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 392 · prototype

```
uint32 TIFFCurrentRow(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835918"></a>

## TIFFCurrentDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 393 · prototype

```
uint16 TIFFCurrentDirectory(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835919"></a>

## TIFFNumberOfDirectories

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 394 · prototype

```
uint16 TIFFNumberOfDirectories(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835920"></a>

## TIFFCurrentDirOffset

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 395 · prototype

```
uint64 TIFFCurrentDirOffset(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835921"></a>

## TIFFCurrentStrip

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 396 · prototype

```
uint32 TIFFCurrentStrip(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835922"></a>

## TIFFCurrentTile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 397 · prototype

```
uint32 TIFFCurrentTile(TIFF * tif)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835923"></a>

## TIFFReadBufferSetup

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 398 · prototype

```
int TIFFReadBufferSetup(TIFF * tif,void * bp,tmsize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835924"></a>

## TIFFWriteBufferSetup

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 399 · prototype

```
int TIFFWriteBufferSetup(TIFF * tif,void * bp,tmsize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835925"></a>

## TIFFSetupStrips

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 400 · prototype

```
int TIFFSetupStrips(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835926"></a>

## TIFFWriteCheck

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 401 · prototype

```
int TIFFWriteCheck(TIFF *,int,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835927"></a>

## TIFFFreeDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 402 · prototype

```
void TIFFFreeDirectory(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835928"></a>

## TIFFCreateDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 403 · prototype

```
int TIFFCreateDirectory(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835929"></a>

## TIFFCreateCustomDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 404 · prototype

```
int TIFFCreateCustomDirectory(TIFF *,const TIFFFieldArray *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835930"></a>

## TIFFCreateEXIFDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 405 · prototype

```
int TIFFCreateEXIFDirectory(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835931"></a>

## TIFFCreateGPSDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 406 · prototype

```
int TIFFCreateGPSDirectory(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835932"></a>

## TIFFLastDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 407 · prototype

```
int TIFFLastDirectory(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835933"></a>

## TIFFSetDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 408 · prototype

```
int TIFFSetDirectory(TIFF *,uint16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835934"></a>

## TIFFSetSubDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 409 · prototype

```
int TIFFSetSubDirectory(TIFF *,uint64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835935"></a>

## TIFFUnlinkDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 410 · prototype

```
int TIFFUnlinkDirectory(TIFF *,uint16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835936"></a>

## TIFFSetField

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 411 · prototype

```
int TIFFSetField(TIFF *,uint32,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835937"></a>

## TIFFVSetField

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 412 · prototype

```
int TIFFVSetField(TIFF *,uint32,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835938"></a>

## TIFFUnsetField

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 413 · prototype

```
int TIFFUnsetField(TIFF *,uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835939"></a>

## TIFFWriteDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 414 · prototype

```
int TIFFWriteDirectory(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835940"></a>

## TIFFWriteCustomDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 415 · prototype

```
int TIFFWriteCustomDirectory(TIFF *,uint64 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835941"></a>

## TIFFCheckpointDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 416 · prototype

```
int TIFFCheckpointDirectory(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835942"></a>

## TIFFRewriteDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 417 · prototype

```
int TIFFRewriteDirectory(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835943"></a>

## TIFFDeferStrileArrayWriting

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 418 · prototype

```
int TIFFDeferStrileArrayWriting(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835944"></a>

## TIFFForceStrileArrayWriting

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 419 · prototype

```
int TIFFForceStrileArrayWriting(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835945"></a>

## TIFFPrintDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 422 · prototype

```
void TIFFPrintDirectory(TIFF *,FILE *,long=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835946"></a>

## TIFFReadScanline

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 423 · prototype

```
int TIFFReadScanline(TIFF * tif,void * buf,uint32 row,uint16 sample=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835947"></a>

## TIFFWriteScanline

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 424 · prototype

```
int TIFFWriteScanline(TIFF * tif,void * buf,uint32 row,uint16 sample=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835948"></a>

## TIFFReadRGBAImage

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 425 · prototype

```
int TIFFReadRGBAImage(TIFF *,uint32,uint32,uint32 *,int=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835949"></a>

## TIFFReadRGBAImageOriented

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 426 · prototype

```
int TIFFReadRGBAImageOriented(TIFF *,uint32,uint32,uint32 *,int=ORIENTATION_BOTLEFT,int=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835950"></a>

## TIFFPrintDirectory

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 429 · prototype

```
void TIFFPrintDirectory(TIFF *,FILE *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835951"></a>

## TIFFReadScanline

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 430 · prototype

```
int TIFFReadScanline(TIFF * tif,void * buf,uint32 row,uint16 sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835952"></a>

## TIFFWriteScanline

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 431 · prototype

```
int TIFFWriteScanline(TIFF * tif,void * buf,uint32 row,uint16 sample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835953"></a>

## TIFFReadRGBAImage

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 432 · prototype

```
int TIFFReadRGBAImage(TIFF *,uint32,uint32,uint32 *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835954"></a>

## TIFFReadRGBAImageOriented

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 433 · prototype

```
int TIFFReadRGBAImageOriented(TIFF *,uint32,uint32,uint32 *,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835955"></a>

## TIFFReadRGBAStrip

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 436 · prototype

```
int TIFFReadRGBAStrip(TIFF *,uint32,uint32 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835956"></a>

## TIFFReadRGBATile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 437 · prototype

```
int TIFFReadRGBATile(TIFF *,uint32,uint32,uint32 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835957"></a>

## TIFFReadRGBAStripExt

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 438 · prototype

```
int TIFFReadRGBAStripExt(TIFF *,uint32,uint32 *,int stop_on_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835958"></a>

## TIFFReadRGBATileExt

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 439 · prototype

```
int TIFFReadRGBATileExt(TIFF *,uint32,uint32,uint32 *,int stop_on_error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835959"></a>

## TIFFRGBAImageOK

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 440 · prototype

```
int TIFFRGBAImageOK(TIFF *,char[1024])
```

Реализация для этой записи пока не установлена.

<a id="sym-1835960"></a>

## TIFFRGBAImageBegin

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 441 · prototype

```
int TIFFRGBAImageBegin(TIFFRGBAImage *,TIFF *,int,char[1024])
```

Реализация для этой записи пока не установлена.

<a id="sym-1835961"></a>

## TIFFRGBAImageGet

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 442 · prototype

```
int TIFFRGBAImageGet(TIFFRGBAImage *,uint32 *,uint32,uint32)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835962"></a>

## TIFFRGBAImageEnd

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 443 · prototype

```
void TIFFRGBAImageEnd(TIFFRGBAImage *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835963"></a>

## TIFFOpen

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 444 · prototype

```
TIFF * TIFFOpen(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835964"></a>

## TIFFOpenW

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 446 · prototype

```
TIFF * TIFFOpenW(const wchar_t *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835965"></a>

## TIFFFdOpen

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 448 · prototype

```
TIFF * TIFFFdOpen(int,const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835966"></a>

## TIFFClientOpen

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 449 · prototype

```
TIFF * TIFFClientOpen(const char *,const char *,thandle_t,TIFFReadWriteProc,TIFFReadWriteProc,TIFFSeekProc,TIFFCloseProc,TIFFSizeProc,TIFFMapFileProc,TIFFUnmapFileProc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835967"></a>

## TIFFFileName

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 455 · prototype

```
const char * TIFFFileName(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835968"></a>

## TIFFSetFileName

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 456 · prototype

```
const char * TIFFSetFileName(TIFF *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835969"></a>

## TIFFError

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 457 · prototype

```
void TIFFError(const char *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835970"></a>

## TIFFErrorExt

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 458 · prototype

```
void TIFFErrorExt(thandle_t,const char *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835971"></a>

## TIFFWarning

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 459 · prototype

```
void TIFFWarning(const char *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835972"></a>

## TIFFWarningExt

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 460 · prototype

```
void TIFFWarningExt(thandle_t,const char *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835973"></a>

## TIFFSetErrorHandler

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 461 · prototype

```
TIFFErrorHandler TIFFSetErrorHandler(TIFFErrorHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835974"></a>

## TIFFSetErrorHandlerExt

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 462 · prototype

```
TIFFErrorHandlerExt TIFFSetErrorHandlerExt(TIFFErrorHandlerExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835975"></a>

## TIFFSetWarningHandler

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 463 · prototype

```
TIFFErrorHandler TIFFSetWarningHandler(TIFFErrorHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835976"></a>

## TIFFSetWarningHandlerExt

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 464 · prototype

```
TIFFErrorHandlerExt TIFFSetWarningHandlerExt(TIFFErrorHandlerExt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835977"></a>

## TIFFSetTagExtender

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 465 · prototype

```
TIFFExtendProc TIFFSetTagExtender(TIFFExtendProc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835978"></a>

## TIFFComputeTile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 466 · prototype

```
uint32 TIFFComputeTile(TIFF * tif,uint32 x,uint32 y,uint32 z,uint16 s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835979"></a>

## TIFFCheckTile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 467 · prototype

```
int TIFFCheckTile(TIFF * tif,uint32 x,uint32 y,uint32 z,uint16 s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835980"></a>

## TIFFNumberOfTiles

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 468 · prototype

```
uint32 TIFFNumberOfTiles(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835981"></a>

## TIFFReadTile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 469 · prototype

```
tmsize_t TIFFReadTile(TIFF * tif,void * buf,uint32 x,uint32 y,uint32 z,uint16 s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835982"></a>

## TIFFWriteTile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 470 · prototype

```
tmsize_t TIFFWriteTile(TIFF * tif,void * buf,uint32 x,uint32 y,uint32 z,uint16 s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835983"></a>

## TIFFComputeStrip

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 471 · prototype

```
uint32 TIFFComputeStrip(TIFF *,uint32,uint16)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835984"></a>

## TIFFNumberOfStrips

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 472 · prototype

```
uint32 TIFFNumberOfStrips(TIFF *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835985"></a>

## TIFFReadEncodedStrip

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 473 · prototype

```
tmsize_t TIFFReadEncodedStrip(TIFF * tif,uint32 strip,void * buf,tmsize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835986"></a>

## TIFFReadRawStrip

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 474 · prototype

```
tmsize_t TIFFReadRawStrip(TIFF * tif,uint32 strip,void * buf,tmsize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835987"></a>

## TIFFReadEncodedTile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 475 · prototype

```
tmsize_t TIFFReadEncodedTile(TIFF * tif,uint32 tile,void * buf,tmsize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835988"></a>

## TIFFReadRawTile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 476 · prototype

```
tmsize_t TIFFReadRawTile(TIFF * tif,uint32 tile,void * buf,tmsize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835989"></a>

## TIFFReadFromUserBuffer

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 477 · prototype

```
int TIFFReadFromUserBuffer(TIFF * tif,uint32 strile,void * inbuf,tmsize_t insize,void * outbuf,tmsize_t outsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835990"></a>

## TIFFWriteEncodedStrip

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 480 · prototype

```
tmsize_t TIFFWriteEncodedStrip(TIFF * tif,uint32 strip,void * data,tmsize_t cc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835991"></a>

## TIFFWriteRawStrip

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 481 · prototype

```
tmsize_t TIFFWriteRawStrip(TIFF * tif,uint32 strip,void * data,tmsize_t cc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835992"></a>

## TIFFWriteEncodedTile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 482 · prototype

```
tmsize_t TIFFWriteEncodedTile(TIFF * tif,uint32 tile,void * data,tmsize_t cc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835993"></a>

## TIFFWriteRawTile

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 483 · prototype

```
tmsize_t TIFFWriteRawTile(TIFF * tif,uint32 tile,void * data,tmsize_t cc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835994"></a>

## TIFFDataWidth

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 484 · prototype

```
int TIFFDataWidth(TIFFDataType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835995"></a>

## TIFFSetWriteOffset

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 485 · prototype

```
void TIFFSetWriteOffset(TIFF * tif,toff_t off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835996"></a>

## TIFFSwabShort

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 486 · prototype

```
void TIFFSwabShort(uint16 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835997"></a>

## TIFFSwabLong

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 487 · prototype

```
void TIFFSwabLong(uint32 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835998"></a>

## TIFFSwabLong8

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 488 · prototype

```
void TIFFSwabLong8(uint64 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1835999"></a>

## TIFFSwabFloat

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 489 · prototype

```
void TIFFSwabFloat(float *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1836000"></a>

## TIFFSwabDouble

Source/ThirdParty/LibTiff/Source/tiffio.h, строка 490 · prototype

```
void TIFFSwabDouble(double *)
```

Реализация для этой записи пока не установлена.

