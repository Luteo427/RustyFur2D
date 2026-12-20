# Записи 2088001–2089000

[По модулям](README.md) · [Предыдущий том](symbols-2088.md) · [Следующий том](symbols-2090.md)

<a id="sym-2088001"></a>

## mi_atomic_addi64_relaxed

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 101 · function

```
int64_t mi_atomic_addi64_relaxed(volatile int64_t * p,int64_t add)
```

AST с фрагментами · строки 101–103

```
102 Возвращает mi_atomic(fetch_add_explicit)((_Atomic(int64_t)*)p, add, mi_memory_order(relaxed))
```

<a id="sym-2088002"></a>

## mi_atomic_maxi64_relaxed

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 104 · function

```
void mi_atomic_maxi64_relaxed(volatile int64_t * p,int64_t x)
```

AST с фрагментами · строки 104–107

```
105 Объявляет — int64_t current = mi_atomic_load_relaxed((_Atomic(int64_t)*)p);
106 Цикл с условием — while (current < x && !mi_atomic_cas_weak_release((_Atomic(int64_t)*)p, &current, x))
106 Операция — ;
```

<a id="sym-2088003"></a>

## mi_atomic_fetch_add_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 140 · function

```
uintptr_t mi_atomic_fetch_add_explicit(_Atomic (uintptr_t)* p,uintptr_t add,mi_memory_order mo)
```

Границы Ctags · строки 140–143

```
141 Операция — (void)(mo)
142 Возвращает (uintptr_t)MI_64(_InterlockedExchangeAdd)((volatile msc_intptr_t*)p, (msc_intptr_t)add)
```

<a id="sym-2088004"></a>

## mi_atomic_fetch_sub_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 144 · function

```
uintptr_t mi_atomic_fetch_sub_explicit(_Atomic (uintptr_t)* p,uintptr_t sub,mi_memory_order mo)
```

Границы Ctags · строки 144–147

```
145 Операция — (void)(mo)
146 Возвращает (uintptr_t)MI_64(_InterlockedExchangeAdd)((volatile msc_intptr_t*)p, -((msc_intptr_t)sub))
```

<a id="sym-2088005"></a>

## mi_atomic_fetch_and_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 148 · function

```
uintptr_t mi_atomic_fetch_and_explicit(_Atomic (uintptr_t)* p,uintptr_t x,mi_memory_order mo)
```

Границы Ctags · строки 148–151

```
149 Операция — (void)(mo)
150 Возвращает (uintptr_t)MI_64(_InterlockedAnd)((volatile msc_intptr_t*)p, (msc_intptr_t)x)
```

<a id="sym-2088006"></a>

## mi_atomic_fetch_or_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 152 · function

```
uintptr_t mi_atomic_fetch_or_explicit(_Atomic (uintptr_t)* p,uintptr_t x,mi_memory_order mo)
```

Границы Ctags · строки 152–155

```
153 Операция — (void)(mo)
154 Возвращает (uintptr_t)MI_64(_InterlockedOr)((volatile msc_intptr_t*)p, (msc_intptr_t)x)
```

<a id="sym-2088007"></a>

## mi_atomic_compare_exchange_strong_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 156 · function

```
bool mi_atomic_compare_exchange_strong_explicit(_Atomic (uintptr_t)* p,uintptr_t * expected,uintptr_t desired,mi_memory_order mo1,mi_memory_order mo2)
```

Границы Ctags · строки 156–166

```
157 Операция — (void)(mo1)
157 Операция — (void)(mo2)
158 Объявляет — uintptr_t read = (uintptr_t)MI_64(_InterlockedCompareExchange)((volatile msc_intptr_t*)p, (msc_intptr_t)desired, (msc_intptr_t)(*expected));
159 Если (read == *expected)
160   Возвращает true
162 Иначе
163   Записывает в *expected значение read
164   Возвращает false
```

<a id="sym-2088008"></a>

## mi_atomic_compare_exchange_weak_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 167 · function

```
bool mi_atomic_compare_exchange_weak_explicit(_Atomic (uintptr_t)* p,uintptr_t * expected,uintptr_t desired,mi_memory_order mo1,mi_memory_order mo2)
```

Возвращает результат mi_atomic_compare_exchange_strong_explicit с аргументами p, expected, desired, mo1, mo2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 167–169

```
168 Возвращает mi_atomic_compare_exchange_strong_explicit(p, expected, desired, mo1, mo2)
```

<a id="sym-2088009"></a>

## mi_atomic_exchange_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 170 · function

```
uintptr_t mi_atomic_exchange_explicit(_Atomic (uintptr_t)* p,uintptr_t exchange,mi_memory_order mo)
```

Границы Ctags · строки 170–173

```
171 Операция — (void)(mo)
172 Возвращает (uintptr_t)MI_64(_InterlockedExchange)((volatile msc_intptr_t*)p, (msc_intptr_t)exchange)
```

<a id="sym-2088010"></a>

## mi_atomic_thread_fence

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 174 · function

```
void mi_atomic_thread_fence(mi_memory_order mo)
```

AST с фрагментами · строки 174–178

```
175 Операция — (void)(mo)
176 Фрагмент с неоднозначным синтаксисом — _Atomic(uintptr_t) x =
176 Операция — 0
177 Вызывает mi_atomic_exchange_explicit(&x, 1, mo)
```

<a id="sym-2088011"></a>

## mi_atomic_load_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 179 · function

```
uintptr_t mi_atomic_load_explicit(_Atomic (uintptr_t)const * p,mi_memory_order mo)
```

Границы Ctags · строки 179–190

```
180 Операция — (void)(mo)
181 Ветка препроцессора — #if defined(_M_IX86) || defined(_M_X64)
182   Возвращает *p
183   Ветка препроцессора — #else
184     Объявляет — uintptr_t x = *p;
185     Если (mo > mi_memory_order_relaxed)
186       Цикл с условием — while (!mi_atomic_compare_exchange_weak_explicit(p, &x, x, mo, mi_memory_order_relaxed))
186       Операция — ;
188     Возвращает x
```

<a id="sym-2088012"></a>

## mi_atomic_store_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 191 · function

```
void mi_atomic_store_explicit(_Atomic (uintptr_t)* p,uintptr_t x,mi_memory_order mo)
```

Границы Ctags · строки 191–198

```
192 Операция — (void)(mo)
193 Ветка препроцессора — #if defined(_M_IX86) || defined(_M_X64)
194   Записывает в *p значение x
195   Ветка препроцессора — #else
196     Вызывает mi_atomic_exchange_explicit(p, x, mo)
```

<a id="sym-2088013"></a>

## mi_atomic_loadi64_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 199 · function

```
int64_t mi_atomic_loadi64_explicit(_Atomic (int64_t)* p,mi_memory_order mo)
```

Границы Ctags · строки 199–211

```
200 Операция — (void)(mo)
201 Ветка препроцессора — #if defined(_M_X64)
202   Возвращает *p
203   Ветка препроцессора — #else
204     Объявляет — int64_t old = *p;
205     Объявляет — int64_t x = old;
206     Цикл с условием — while ((old = InterlockedCompareExchange64(p, x, old)) != x)
207       Записывает в x значение old
209     Возвращает x
```

<a id="sym-2088014"></a>

## mi_atomic_storei64_explicit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 212 · function

```
void mi_atomic_storei64_explicit(_Atomic (int64_t)* p,int64_t x,mi_memory_order mo)
```

Границы Ctags · строки 212–219

```
213 Операция — (void)(mo)
214 Ветка препроцессора — #if defined(x_M_IX86) || defined(_M_X64)
215   Записывает в *p значение x
216   Ветка препроцессора — #else
217     Вызывает InterlockedExchange64(p, x)
```

<a id="sym-2088015"></a>

## mi_atomic_addi64_relaxed

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 222 · function

```
int64_t mi_atomic_addi64_relaxed(volatile _Atomic (int64_t)* p,int64_t add)
```

Границы Ctags · строки 222–234

```
223 Ветка препроцессора — #ifdef _WIN64
224   Возвращает (int64_t)mi_atomic_addi((int64_t*)p, add)
225   Ветка препроцессора — #else
226     Объявляет — int64_t current;
227     Объявляет — int64_t sum;
228     Тело цикла — do
229       Записывает в current значение *p
230       Записывает в sum значение current + add
228     Условие продолжения — (_InterlockedCompareExchange64(p, sum, current) != current)
232     Возвращает current
```

<a id="sym-2088016"></a>

## mi_atomic_maxi64_relaxed

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 235 · function

```
void mi_atomic_maxi64_relaxed(volatile _Atomic (int64_t)* p,int64_t x)
```

Границы Ctags · строки 235–240

```
236 Объявляет — int64_t current;
237 Тело цикла — do
238   Записывает в current значение *p
237 Условие продолжения — (current < x && _InterlockedCompareExchange64(p, x, current) != current)
```

<a id="sym-2088017"></a>

## mi_atomic_addi

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 263 · function

```
intptr_t mi_atomic_addi(_Atomic (intptr_t)* p,intptr_t add)
```

Границы Ctags с фрагментами · строки 263–265

```
264 Возвращает (intptr_t)mi_atomic_add_acq_rel((_Atomic(uintptr_t)*)p, (uintptr_t)add)
```

<a id="sym-2088018"></a>

## mi_atomic_subi

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 268 · function

```
intptr_t mi_atomic_subi(_Atomic (intptr_t)* p,intptr_t sub)
```

Границы Ctags · строки 268–270

```
269 Возвращает (intptr_t)mi_atomic_addi(p, -sub)
```

<a id="sym-2088019"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 275 · function

```
void mi_atomic_yield(void)
```

Передаёт управление std::this_thread::yield без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–277

```
276 Вызывает std::this_thread::yield()
```

<a id="sym-2088020"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 281 · function

```
void mi_atomic_yield(void)
```

Передаёт управление YieldProcessor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–283

```
282 Вызывает YieldProcessor()
```

<a id="sym-2088021"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 286 · function

```
void mi_atomic_yield(void)
```

Передаёт управление _mm_pause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 286–288

```
287 Вызывает _mm_pause()
```

<a id="sym-2088022"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 293 · function

```
void mi_atomic_yield(void)
```

AST · строки 293–295

```
294 Операция — __asm__ volatile ("pause" ::: "memory")
```

<a id="sym-2088023"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 297 · function

```
void mi_atomic_yield(void)
```

AST · строки 297–301

```
299 Операция — asm volatile("isb")
```

<a id="sym-2088024"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 303 · function

```
void mi_atomic_yield(void)
```

AST · строки 303–305

```
304 Операция — __asm__ volatile("yield" ::: "memory")
```

<a id="sym-2088025"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 307 · function

```
void mi_atomic_yield(void)
```

AST · строки 307–309

```
308 Операция — __asm__ __volatile__ ("or 27,27,27" ::: "memory")
```

<a id="sym-2088026"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 311 · function

```
void mi_atomic_yield(void)
```

AST · строки 311–313

```
312 Операция — asm volatile ("nop" ::: "memory")
```

<a id="sym-2088027"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 318 · function

```
void mi_atomic_yield(void)
```

Передаёт управление smt_pause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 318–320

```
319 Вызывает smt_pause()
```

<a id="sym-2088028"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 323 · function

```
void mi_atomic_yield(void)
```

Передаёт управление sched_yield без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 323–325

```
324 Вызывает sched_yield()
```

<a id="sym-2088029"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-atomic.h, строка 328 · function

```
void mi_atomic_yield(void)
```

Передаёт управление sleep с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 328–330

```
329 Вызывает sleep(0)
```

<a id="sym-2088030"></a>

## _mi_fputs

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 36 · prototype

```
void _mi_fputs(mi_output_fun * out,void * arg,const char * prefix,const char * message)
```

Комментарий исходника

```
"options.c"
```

<a id="sym-2088031"></a>

## _mi_fprintf

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 37 · prototype

```
void _mi_fprintf(mi_output_fun * out,void * arg,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088032"></a>

## _mi_warning_message

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 38 · prototype

```
void _mi_warning_message(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088033"></a>

## _mi_verbose_message

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 39 · prototype

```
void _mi_verbose_message(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088034"></a>

## _mi_trace_message

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 40 · prototype

```
void _mi_trace_message(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088035"></a>

## _mi_options_init

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 41 · prototype

```
void _mi_options_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088036"></a>

## _mi_error_message

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 42 · prototype

```
void _mi_error_message(int err,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 283](symbols-2089.md#sym-2088109) · [строка 647](symbols-2089.md#sym-2088157) · [строка 365](symbols-2089.md#sym-2088715) · [строка 673](symbols-2089.md#sym-2088759)

<a id="sym-2088037"></a>

## _mi_random_init

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 45 · prototype

```
void _mi_random_init(mi_random_ctx_t * ctx)
```

Комментарий исходника

```
random.c
```

<a id="sym-2088038"></a>

## _mi_random_split

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 46 · prototype

```
void _mi_random_split(mi_random_ctx_t * ctx,mi_random_ctx_t * new_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088039"></a>

## _mi_random_next

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 47 · prototype

```
uintptr_t _mi_random_next(mi_random_ctx_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088040"></a>

## _mi_heap_random_next

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 48 · prototype

```
uintptr_t _mi_heap_random_next(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088041"></a>

## _os_random_weak

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 49 · prototype

```
uintptr_t _os_random_weak(uintptr_t extra_seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088042"></a>

## _mi_random_shuffle

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 50 · prototype

```
uintptr_t _mi_random_shuffle(uintptr_t x)
```

[Разбор связанной реализации](symbols-2089.md#sym-2088170)

<a id="sym-2088043"></a>

## _mi_is_main_thread

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 55 · prototype

```
bool _mi_is_main_thread(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088044"></a>

## _mi_preloading

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 56 · prototype

```
bool _mi_preloading()
```

Реализация для этой записи пока не установлена.

<a id="sym-2088045"></a>

## _mi_os_page_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 59 · prototype

```
size_t _mi_os_page_size(void)
```

Комментарий исходника

```
os.c
```

<a id="sym-2088046"></a>

## _mi_os_init

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 60 · prototype

```
void _mi_os_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088047"></a>

## _mi_os_alloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 61 · prototype

```
void * _mi_os_alloc(size_t size,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088048"></a>

## _mi_os_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 62 · prototype

```
void _mi_os_free(void * p,size_t size,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088049"></a>

## _mi_os_protect

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 64 · prototype

```
bool _mi_os_protect(void * addr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088050"></a>

## _mi_os_unprotect

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 65 · prototype

```
bool _mi_os_unprotect(void * addr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088051"></a>

## _mi_os_commit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 66 · prototype

```
bool _mi_os_commit(void * addr,size_t size,bool * is_zero,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088052"></a>

## _mi_os_decommit

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 67 · prototype

```
bool _mi_os_decommit(void * p,size_t size,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088053"></a>

## _mi_os_reset

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 68 · prototype

```
bool _mi_os_reset(void * p,size_t size,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088054"></a>

## _mi_os_unreset

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 69 · prototype

```
bool _mi_os_unreset(void * p,size_t size,bool * is_zero,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088055"></a>

## _mi_os_good_alloc_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 70 · prototype

```
size_t _mi_os_good_alloc_size(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088056"></a>

## _mi_arena_alloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 73 · prototype

```
void * _mi_arena_alloc_aligned(size_t size,size_t alignment,bool * commit,bool * large,bool * is_pinned,bool * is_zero,size_t * memid,mi_os_tld_t * tld)
```

Комментарий исходника

```
arena.c
```

<a id="sym-2088057"></a>

## _mi_arena_alloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 74 · prototype

```
void * _mi_arena_alloc(size_t size,bool * commit,bool * large,bool * is_pinned,bool * is_zero,size_t * memid,mi_os_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088058"></a>

## _mi_arena_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 75 · prototype

```
void _mi_arena_free(void * p,size_t size,size_t memid,bool is_committed,mi_os_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088059"></a>

## _mi_segment_cache_pop

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 78 · prototype

```
void * _mi_segment_cache_pop(size_t size,mi_commit_mask_t * commit_mask,bool * large,bool * is_pinned,bool * is_zero,size_t * memid,mi_os_tld_t * tld)
```

Комментарий исходника

```
"segment-cache.c"
```

<a id="sym-2088060"></a>

## _mi_segment_cache_push

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 79 · prototype

```
bool _mi_segment_cache_push(void * start,size_t size,size_t memid,mi_commit_mask_t commit_mask,bool is_large,bool is_pinned,mi_os_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088061"></a>

## _mi_segment_map_allocated_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 80 · prototype

```
void _mi_segment_map_allocated_at(const mi_segment_t * segment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088062"></a>

## _mi_segment_map_freed_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 81 · prototype

```
void _mi_segment_map_freed_at(const mi_segment_t * segment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088063"></a>

## _mi_segment_page_alloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 84 · prototype

```
mi_page_t * _mi_segment_page_alloc(mi_heap_t * heap,size_t block_wsize,mi_segments_tld_t * tld,mi_os_tld_t * os_tld)
```

Комментарий исходника

```
"segment.c"
```

<a id="sym-2088064"></a>

## _mi_segment_page_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 85 · prototype

```
void _mi_segment_page_free(mi_page_t * page,bool force,mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088065"></a>

## _mi_segment_page_abandon

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 86 · prototype

```
void _mi_segment_page_abandon(mi_page_t * page,mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088066"></a>

## _mi_segment_try_reclaim_abandoned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 87 · prototype

```
bool _mi_segment_try_reclaim_abandoned(mi_heap_t * heap,bool try_all,mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088067"></a>

## _mi_segment_thread_collect

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 88 · prototype

```
void _mi_segment_thread_collect(mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088068"></a>

## _mi_segment_huge_page_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 89 · prototype

```
void _mi_segment_huge_page_free(mi_segment_t * segment,mi_page_t * page,mi_block_t * block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088069"></a>

## _mi_segment_page_start

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 91 · prototype

```
uint8_t * _mi_segment_page_start(const mi_segment_t * segment,const mi_page_t * page,size_t * page_size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 444](symbols-2089.md#sym-2088126) · [строка 461](symbols-2089.md#sym-2088128) · [строка 456](symbols-2089.md#sym-2088726)

<a id="sym-2088070"></a>

## _mi_abandoned_reclaim_all

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 92 · prototype

```
void _mi_abandoned_reclaim_all(mi_heap_t * heap,mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088071"></a>

## _mi_abandoned_await_readers

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 93 · prototype

```
void _mi_abandoned_await_readers(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088072"></a>

## _mi_malloc_generic

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 98 · prototype

```
void * _mi_malloc_generic(mi_heap_t * heap,size_t size)
```

Комментарий исходника

```
"page.c"
```

<a id="sym-2088073"></a>

## _mi_page_retire

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 100 · prototype

```
void _mi_page_retire(mi_page_t * page)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088074"></a>

## _mi_page_unfull

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 101 · prototype

```
void _mi_page_unfull(mi_page_t * page)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088075"></a>

## _mi_page_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 102 · prototype

```
void _mi_page_free(mi_page_t * page,mi_page_queue_t * pq,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088076"></a>

## _mi_page_abandon

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 103 · prototype

```
void _mi_page_abandon(mi_page_t * page,mi_page_queue_t * pq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088077"></a>

## _mi_heap_delayed_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 104 · prototype

```
void _mi_heap_delayed_free(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088078"></a>

## _mi_heap_collect_retired

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 105 · prototype

```
void _mi_heap_collect_retired(mi_heap_t * heap,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088079"></a>

## _mi_page_use_delayed_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 107 · prototype

```
void _mi_page_use_delayed_free(mi_page_t * page,mi_delayed_t delay,bool override_never)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088080"></a>

## _mi_page_queue_append

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 108 · prototype

```
size_t _mi_page_queue_append(mi_heap_t * heap,mi_page_queue_t * pq,mi_page_queue_t * append)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088081"></a>

## _mi_deferred_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 109 · prototype

```
void _mi_deferred_free(mi_heap_t * heap,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088082"></a>

## _mi_page_free_collect

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 111 · prototype

```
void _mi_page_free_collect(mi_page_t * page,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088083"></a>

## _mi_page_reclaim

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 112 · prototype

```
void _mi_page_reclaim(mi_heap_t * heap,mi_page_t * page)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088084"></a>

## _mi_bin_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 114 · prototype

```
size_t _mi_bin_size(uint8_t bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088085"></a>

## _mi_bin

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 115 · prototype

```
uint8_t _mi_bin(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088086"></a>

## _mi_heap_destroy_pages

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 118 · prototype

```
void _mi_heap_destroy_pages(mi_heap_t * heap)
```

Комментарий исходника

```
"heap.c"
```

<a id="sym-2088087"></a>

## _mi_heap_collect_abandon

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 119 · prototype

```
void _mi_heap_collect_abandon(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088088"></a>

## _mi_heap_set_default_direct

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 120 · prototype

```
void _mi_heap_set_default_direct(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088089"></a>

## _mi_stats_done

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 123 · prototype

```
void _mi_stats_done(mi_stats_t * stats)
```

Комментарий исходника

```
"stats.c"
```

<a id="sym-2088090"></a>

## _mi_clock_now

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 125 · prototype

```
mi_msecs_t _mi_clock_now(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088091"></a>

## _mi_clock_end

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 126 · prototype

```
mi_msecs_t _mi_clock_end(mi_msecs_t start)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088092"></a>

## _mi_clock_start

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 127 · prototype

```
mi_msecs_t _mi_clock_start(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088093"></a>

## _mi_page_malloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 130 · prototype

```
void * _mi_page_malloc(mi_heap_t * heap,mi_page_t * page,size_t size)
```

Комментарий исходника

```
"alloc.c"
```

<a id="sym-2088094"></a>

## _mi_heap_malloc_zero

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 131 · prototype

```
void * _mi_heap_malloc_zero(mi_heap_t * heap,size_t size,bool zero)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088095"></a>

## _mi_heap_realloc_zero

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 132 · prototype

```
void * _mi_heap_realloc_zero(mi_heap_t * heap,void * p,size_t newsize,bool zero)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088096"></a>

## _mi_page_ptr_unalign

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 133 · prototype

```
mi_block_t * _mi_page_ptr_unalign(const mi_segment_t * segment,const mi_page_t * page,const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088097"></a>

## _mi_free_delayed_block

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 134 · prototype

```
bool _mi_free_delayed_block(mi_block_t * block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088098"></a>

## _mi_block_zero_init

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 135 · prototype

```
void _mi_block_zero_init(const mi_page_t * page,void * p,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088099"></a>

## _mi_page_is_valid

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 138 · prototype

```
bool _mi_page_is_valid(mi_page_t * page)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088100"></a>

## _mi_is_power_of_two

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 203 · function

```
bool _mi_is_power_of_two(uintptr_t x)
```

AST · строки 203–205

```
204 Возвращает ((x & (x - 1)) == 0)
```

<a id="sym-2088101"></a>

## _mi_align_up

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 208 · function

```
uintptr_t _mi_align_up(uintptr_t sz,size_t alignment)
```

AST · строки 208–217

```
209 Вызывает mi_assert_internal(alignment != 0)
210 Объявляет — uintptr_t mask = alignment - 1;
211 Если ((alignment & mask) == 0)
212   Возвращает ((sz + mask) & ~mask)
214 Иначе
215   Возвращает (((sz + mask)/alignment)*alignment)
```

<a id="sym-2088102"></a>

## _mi_align_down

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 219 · function

```
uintptr_t _mi_align_down(uintptr_t sz,size_t alignment)
```

AST · строки 219–221

```
220 Возвращает (sz / alignment) * alignment
```

<a id="sym-2088103"></a>

## _mi_divide_up

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 224 · function

```
uintptr_t _mi_divide_up(uintptr_t size,size_t divider)
```

AST · строки 224–227

```
225 Вызывает mi_assert_internal(divider != 0)
226 Возвращает (divider == 0 ? size : ((size + divider - 1) / divider))
```

<a id="sym-2088104"></a>

## mi_mem_is_zero

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 230 · function

```
bool mi_mem_is_zero(void * p,size_t size)
```

AST · строки 230–235

```
231 Цикл — for (size_t i = 0; i < size; i++)
232   Если (((uint8_t*)p)[i] != 0)
232     Возвращает false
234 Возвращает true
```

<a id="sym-2088105"></a>

## _mi_wsize_from_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 240 · function

```
size_t _mi_wsize_from_size(size_t size)
```

AST · строки 240–243

```
241 Вызывает mi_assert_internal(size <= SIZE_MAX - sizeof(uintptr_t))
242 Возвращает (size + sizeof(uintptr_t) - 1) / sizeof(uintptr_t)
```

<a id="sym-2088106"></a>

## mi_malloc_satisfies_alignment

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 246 · function

```
bool mi_malloc_satisfies_alignment(size_t alignment,size_t size)
```

AST · строки 246–248

```
247 Возвращает (alignment == sizeof(void*) || (alignment == MI_MAX_ALIGN_SIZE && size > (MI_MAX_ALIGN_SIZE/2)))
```

<a id="sym-2088107"></a>

## mi_mul_overflow

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 258 · function

```
bool mi_mul_overflow(size_t count,size_t size,size_t * total)
```

AST · строки 258–266

```
259 Ветка препроцессора — #if (SIZE_MAX == UINT_MAX)
260   Возвращает __builtin_umul_overflow(count, size, total)
261   Ветка препроцессора — #elif (SIZE_MAX == ULONG_MAX)
262     Возвращает __builtin_umull_overflow(count, size, total)
263     Ветка препроцессора — #else
264       Возвращает __builtin_umulll_overflow(count, size, total)
```

<a id="sym-2088108"></a>

## mi_mul_overflow

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 268 · function

```
bool mi_mul_overflow(size_t count,size_t size,size_t * total)
```

AST · строки 268–273

```
269 Операция — #define MI_MUL_NO_OVERFLOW ((size_t)1 << (4*sizeof(size_t))) // sqrt(SIZE_MAX)
270 Записывает в *total значение count * size
271 Возвращает ((size >= MI_MUL_NO_OVERFLOW || count >= MI_MUL_NO_OVERFLOW) && size > 0 && (SIZE_MAX / size) < count)
```

<a id="sym-2088109"></a>

## mi_count_size_overflow

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 277 · function

```
bool mi_count_size_overflow(size_t count,size_t size,size_t * total)
```

AST · строки 277–288

```
278 Если (count==1)
279   Записывает в *total значение size
280   Возвращает false
282 Иначе
282   Если (mi_unlikely(mi_mul_overflow(count, size, total)))
283     Вызывает _mi_error_message(EOVERFLOW, "allocation request is too large (%zu * %zu bytes)\n", count, size)
284     Записывает в *total значение SIZE_MAX
285     Возвращает true
287   Иначе
287     Возвращает false
```

<a id="sym-2088110"></a>

## _mi_heap_main_get

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 307 · prototype

```
mi_heap_t * _mi_heap_main_get(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 357](symbols-2089.md#sym-2088113) · [строка 296](symbols-2089.md#sym-2088819) · [строка 314](symbols-2089.md#sym-2088821)

<a id="sym-2088111"></a>

## mi_tls_slot

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 325 · prototype

```
void * mi_tls_slot(size_t slot)
```

[Разбор связанной реализации](symbols-2089.md#sym-2088176)

<a id="sym-2088112"></a>

## mi_tls_pthread_heap_slot

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 328 · function

```
mi_heap_t ** mi_tls_pthread_heap_slot(void)
```

AST · строки 328–337

```
329 Объявляет — pthread_t self = pthread_self();
330 Ветка препроцессора — #if defined(__DragonFly__)
331   Если (self==NULL)
332     Объявляет — mi_heap_t* pheap_main = _mi_heap_main_get();
333     Возвращает &pheap_main
336 Возвращает (mi_heap_t**)((uint8_t*)self + MI_TLS_PTHREAD_SLOT_OFS)
```

<a id="sym-2088113"></a>

## mi_get_default_heap

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 345 · function

```
mi_heap_t * mi_get_default_heap(void)
```

AST · строки 345–361

```
346 Ветка препроцессора — #if defined(MI_TLS_SLOT)
347   Объявляет — mi_heap_t* heap = (mi_heap_t*)mi_tls_slot(MI_TLS_SLOT);
348   Возвращает (mi_unlikely(heap == NULL) ? (mi_heap_t*)&_mi_heap_empty : heap)
349   Ветка препроцессора — #elif defined(MI_TLS_PTHREAD_SLOT_OFS)
350     Объявляет — mi_heap_t* heap = *mi_tls_pthread_heap_slot();
351     Возвращает (mi_unlikely(heap == NULL) ? (mi_heap_t*)&_mi_heap_empty : heap)
352     Ветка препроцессора — #elif defined(MI_TLS_PTHREAD)
353       Объявляет — mi_heap_t* heap = (mi_unlikely(_mi_heap_default_key == (pthread_key_t)(-1)) ? _mi_heap_main_get() : (mi_heap_t*)pthread_getspecific(_mi_heap_default_key));
354       Возвращает (mi_unlikely(heap == NULL) ? (mi_heap_t*)&_mi_heap_empty : heap)
355       Ветка препроцессора — #else
356         Ветка препроцессора — #if defined(MI_TLS_RECURSE_GUARD)
357           Если (mi_unlikely(!_mi_process_is_initialized))
357             Возвращает _mi_heap_main_get()
359         Возвращает _mi_heap_default
```

<a id="sym-2088114"></a>

## mi_heap_is_default

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 363 · function

```
bool mi_heap_is_default(const mi_heap_t * heap)
```

AST · строки 363–365

```
364 Возвращает (heap == mi_get_default_heap())
```

<a id="sym-2088115"></a>

## mi_heap_is_backing

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 367 · function

```
bool mi_heap_is_backing(const mi_heap_t * heap)
```

AST · строки 367–369

```
368 Возвращает (heap->tld->heap_backing == heap)
```

<a id="sym-2088116"></a>

## mi_heap_is_initialized

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 371 · function

```
bool mi_heap_is_initialized(mi_heap_t * heap)
```

AST · строки 371–374

```
372 Вызывает mi_assert_internal(heap != NULL)
373 Возвращает (heap != &_mi_heap_empty)
```

<a id="sym-2088117"></a>

## _mi_ptr_cookie

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 376 · function

```
uintptr_t _mi_ptr_cookie(const void * p)
```

AST · строки 376–380

```
377 Объявляет — extern mi_heap_t _mi_heap_main;
378 Вызывает mi_assert_internal(_mi_heap_main.cookie != 0)
379 Возвращает ((uintptr_t)p ^ _mi_heap_main.cookie)
```

<a id="sym-2088118"></a>

## _mi_heap_get_free_small_page

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 386 · function

```
mi_page_t * _mi_heap_get_free_small_page(mi_heap_t * heap,size_t size)
```

AST · строки 386–391

```
387 Вызывает mi_assert_internal(size <= (MI_SMALL_SIZE_MAX + MI_PADDING_SIZE))
388 Объявляет — const size_t idx = _mi_wsize_from_size(size);
389 Вызывает mi_assert_internal(idx < MI_PAGES_DIRECT)
390 Возвращает heap->pages_free_direct[idx]
```

<a id="sym-2088119"></a>

## _mi_get_free_small_page

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 394 · function

```
mi_page_t * _mi_get_free_small_page(size_t size)
```

AST · строки 394–396

```
395 Возвращает _mi_heap_get_free_small_page(mi_get_default_heap(), size)
```

<a id="sym-2088120"></a>

## _mi_ptr_segment

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 399 · function

```
mi_segment_t * _mi_ptr_segment(const void * p)
```

AST · строки 399–402

```
401 Возвращает (mi_segment_t*)((uintptr_t)p & ~MI_SEGMENT_MASK)
```

<a id="sym-2088121"></a>

## mi_slice_to_page

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 404 · function

```
mi_page_t * mi_slice_to_page(mi_slice_t * s)
```

AST · строки 404–407

```
405 Вызывает mi_assert_internal(s->slice_offset== 0 && s->slice_count > 0)
406 Возвращает (mi_page_t*)(s)
```

<a id="sym-2088122"></a>

## mi_page_to_slice

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 409 · function

```
mi_slice_t * mi_page_to_slice(mi_page_t * p)
```

AST · строки 409–412

```
410 Вызывает mi_assert_internal(p->slice_offset== 0 && p->slice_count > 0)
411 Возвращает (mi_slice_t*)(p)
```

<a id="sym-2088123"></a>

## _mi_page_segment

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 415 · function

```
mi_segment_t * _mi_page_segment(const mi_page_t * page)
```

AST · строки 415–419

```
416 Объявляет — mi_segment_t* segment = _mi_ptr_segment(page);
417 Вызывает mi_assert_internal(segment == NULL || ((mi_slice_t*)page >= segment->slices && (mi_slice_t*)page < segment->slices + segment->slice_entries))
418 Возвращает segment
```

<a id="sym-2088124"></a>

## mi_slice_first

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 421 · function

```
mi_slice_t * mi_slice_first(const mi_slice_t * slice)
```

AST · строки 421–427

```
422 Объявляет — mi_slice_t* start = (mi_slice_t*)((uint8_t*)slice - slice->slice_offset);
423 Вызывает mi_assert_internal(start >= _mi_ptr_segment(slice)->slices)
424 Вызывает mi_assert_internal(start->slice_offset == 0)
425 Вызывает mi_assert_internal(start + start->slice_count > slice)
426 Возвращает start
```

<a id="sym-2088125"></a>

## _mi_segment_page_of

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 430 · function

```
mi_page_t * _mi_segment_page_of(const mi_segment_t * segment,const void * p)
```

AST · строки 430–440

```
431 Объявляет — ptrdiff_t diff = (uint8_t*)p - (uint8_t*)segment;
432 Вызывает mi_assert_internal(diff >= 0 && diff < (ptrdiff_t)MI_SEGMENT_SIZE)
433 Объявляет — uintptr_t idx = (uintptr_t)diff >> MI_SEGMENT_SLICE_SHIFT;
434 Вызывает mi_assert_internal(idx < segment->slice_entries)
435 Объявляет — mi_slice_t* slice0 = (mi_slice_t*)&segment->slices[idx];
436 Объявляет — mi_slice_t* slice = mi_slice_first(slice0);
437 Вызывает mi_assert_internal(slice->slice_offset == 0)
438 Вызывает mi_assert_internal(slice >= segment->slices && slice < segment->slices + segment->slice_entries)
439 Возвращает mi_slice_to_page(slice)
```

<a id="sym-2088126"></a>

## _mi_page_start

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 443 · function

```
uint8_t * _mi_page_start(const mi_segment_t * segment,const mi_page_t * page,size_t * page_size)
```

Возвращает результат _mi_segment_page_start с аргументами segment, page, page_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–445

```
444 Возвращает _mi_segment_page_start(segment, page, page_size)
```

<a id="sym-2088127"></a>

## _mi_ptr_page

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 448 · function

```
mi_page_t * _mi_ptr_page(void * p)
```

AST · строки 448–450

```
449 Возвращает _mi_segment_page_of(_mi_ptr_segment(p), p)
```

<a id="sym-2088128"></a>

## mi_page_block_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 453 · function

```
size_t mi_page_block_size(const mi_page_t * page)
```

AST · строки 453–464

```
454 Объявляет — const size_t bsize = page->xblock_size;
455 Вызывает mi_assert_internal(bsize > 0)
456 Если (mi_likely(bsize < MI_HUGE_BLOCK_SIZE))
457   Возвращает bsize
459 Иначе
460   Объявляет — size_t psize;
461   Вызывает _mi_segment_page_start(_mi_page_segment(page), page, &psize)
462   Возвращает psize
```

<a id="sym-2088129"></a>

## mi_page_usable_block_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 468 · function

```
size_t mi_page_usable_block_size(const mi_page_t * page)
```

AST · строки 468–470

```
469 Возвращает mi_page_block_size(page) - MI_PADDING_SIZE
```

<a id="sym-2088130"></a>

## mi_segment_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 473 · function

```
size_t mi_segment_size(mi_segment_t * segment)
```

AST · строки 473–475

```
474 Возвращает segment->segment_slices * MI_SEGMENT_SLICE_SIZE
```

<a id="sym-2088131"></a>

## mi_page_thread_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 478 · function

```
mi_block_t * mi_page_thread_free(const mi_page_t * page)
```

AST · строки 478–480

```
479 Возвращает (mi_block_t*)(mi_atomic_load_relaxed(&((mi_page_t*)page)->xthread_free) & ~3)
```

<a id="sym-2088132"></a>

## mi_page_thread_free_flag

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 482 · function

```
mi_delayed_t mi_page_thread_free_flag(const mi_page_t * page)
```

AST · строки 482–484

```
483 Возвращает (mi_delayed_t)(mi_atomic_load_relaxed(&((mi_page_t*)page)->xthread_free) & 3)
```

<a id="sym-2088133"></a>

## mi_page_heap

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 487 · function

```
mi_heap_t * mi_page_heap(const mi_page_t * page)
```

AST · строки 487–489

```
488 Возвращает (mi_heap_t*)(mi_atomic_load_relaxed(&((mi_page_t*)page)->xheap))
```

<a id="sym-2088134"></a>

## mi_page_set_heap

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 491 · function

```
void mi_page_set_heap(mi_page_t * page,mi_heap_t * heap)
```

AST · строки 491–494

```
492 Вызывает mi_assert_internal(mi_page_thread_free_flag(page) != MI_DELAYED_FREEING)
493 Вызывает mi_atomic_store_release(&page->xheap,(uintptr_t)heap)
```

<a id="sym-2088135"></a>

## mi_tf_block

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 497 · function

```
mi_block_t * mi_tf_block(mi_thread_free_t tf)
```

AST · строки 497–499

```
498 Возвращает (mi_block_t*)(tf & ~0x03)
```

<a id="sym-2088136"></a>

## mi_tf_delayed

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 500 · function

```
mi_delayed_t mi_tf_delayed(mi_thread_free_t tf)
```

AST · строки 500–502

```
501 Возвращает (mi_delayed_t)(tf & 0x03)
```

<a id="sym-2088137"></a>

## mi_tf_make

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 503 · function

```
mi_thread_free_t mi_tf_make(mi_block_t * block,mi_delayed_t delayed)
```

AST · строки 503–505

```
504 Возвращает (mi_thread_free_t)((uintptr_t)block | (uintptr_t)delayed)
```

<a id="sym-2088138"></a>

## mi_tf_set_delayed

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 506 · function

```
mi_thread_free_t mi_tf_set_delayed(mi_thread_free_t tf,mi_delayed_t delayed)
```

AST · строки 506–508

```
507 Возвращает mi_tf_make(mi_tf_block(tf),delayed)
```

<a id="sym-2088139"></a>

## mi_tf_set_block

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 509 · function

```
mi_thread_free_t mi_tf_set_block(mi_thread_free_t tf,mi_block_t * block)
```

AST · строки 509–511

```
510 Возвращает mi_tf_make(block, mi_tf_delayed(tf))
```

<a id="sym-2088140"></a>

## mi_page_all_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 515 · function

```
bool mi_page_all_free(const mi_page_t * page)
```

AST · строки 515–518

```
516 Вызывает mi_assert_internal(page != NULL)
517 Возвращает (page->used == 0)
```

<a id="sym-2088141"></a>

## mi_page_has_any_available

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 521 · function

```
bool mi_page_has_any_available(const mi_page_t * page)
```

AST · строки 521–524

```
522 Вызывает mi_assert_internal(page != NULL && page->reserved > 0)
523 Возвращает (page->used < page->reserved || (mi_page_thread_free(page) != NULL))
```

<a id="sym-2088142"></a>

## mi_page_immediate_available

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 527 · function

```
bool mi_page_immediate_available(const mi_page_t * page)
```

AST · строки 527–530

```
528 Вызывает mi_assert_internal(page != NULL)
529 Возвращает (page->free != NULL)
```

<a id="sym-2088143"></a>

## mi_page_mostly_used

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 533 · function

```
bool mi_page_mostly_used(const mi_page_t * page)
```

AST · строки 533–537

```
534 Если (page==NULL)
534   Возвращает true
535 Объявляет — uint16_t frac = page->reserved / 8U;
536 Возвращает (page->reserved - page->used <= frac)
```

<a id="sym-2088144"></a>

## mi_page_queue

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 539 · function

```
mi_page_queue_t * mi_page_queue(const mi_heap_t * heap,size_t size)
```

AST · строки 539–541

```
540 Возвращает &((mi_heap_t*)heap)->pages[_mi_bin(size)]
```

<a id="sym-2088145"></a>

## mi_page_is_in_full

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 548 · function

```
bool mi_page_is_in_full(const mi_page_t * page)
```

AST · строки 548–550

```
549 Возвращает page->flags.x.in_full
```

<a id="sym-2088146"></a>

## mi_page_set_in_full

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 552 · function

```
void mi_page_set_in_full(mi_page_t * page,bool in_full)
```

Выполняет присваивание page->flags.x.in_full из in_full. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 552–554

```
553 Записывает в page->flags.x.in_full значение in_full
```

<a id="sym-2088147"></a>

## mi_page_has_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 556 · function

```
bool mi_page_has_aligned(const mi_page_t * page)
```

AST · строки 556–558

```
557 Возвращает page->flags.x.has_aligned
```

<a id="sym-2088148"></a>

## mi_page_set_has_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 560 · function

```
void mi_page_set_has_aligned(mi_page_t * page,bool has_aligned)
```

Выполняет присваивание page->flags.x.has_aligned из has_aligned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–562

```
561 Записывает в page->flags.x.has_aligned значение has_aligned
```

<a id="sym-2088149"></a>

## mi_is_in_same_segment

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 590 · function

```
bool mi_is_in_same_segment(const void * p,const void * q)
```

AST · строки 590–592

```
591 Возвращает (_mi_ptr_segment(p) == _mi_ptr_segment(q))
```

<a id="sym-2088150"></a>

## mi_is_in_same_page

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 594 · function

```
bool mi_is_in_same_page(const void * p,const void * q)
```

AST · строки 594–602

```
595 Объявляет — mi_segment_t* segment = _mi_ptr_segment(p);
596 Если (_mi_ptr_segment(q) != segment)
596   Возвращает false
598 Объявляет — mi_page_t* page = _mi_segment_page_of(segment, p);
599 Объявляет — size_t psize;
600 Объявляет — uint8_t* start = _mi_segment_page_start(segment, page, &psize);
601 Возвращает (start <= (uint8_t*)q && (uint8_t*)q < start + psize)
```

<a id="sym-2088151"></a>

## mi_rotl

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 604 · function

```
uintptr_t mi_rotl(uintptr_t x,uintptr_t shift)
```

AST · строки 604–607

```
605 Обновляет shift операцией %= с MI_INTPTR_BITS
606 Возвращает (shift==0 ? x : ((x << shift) | (x >> (MI_INTPTR_BITS - shift))))
```

<a id="sym-2088152"></a>

## mi_rotr

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 608 · function

```
uintptr_t mi_rotr(uintptr_t x,uintptr_t shift)
```

AST · строки 608–611

```
609 Обновляет shift операцией %= с MI_INTPTR_BITS
610 Возвращает (shift==0 ? x : ((x >> shift) | (x << (MI_INTPTR_BITS - shift))))
```

<a id="sym-2088153"></a>

## mi_ptr_decode

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 613 · function

```
void * mi_ptr_decode(const void * null,const mi_encoded_t x,const uintptr_t * keys)
```

AST · строки 613–616

```
614 Объявляет — void* p = (void*)(mi_rotr(x - keys[0], keys[0]) ^ keys[1]);
615 Возвращает (mi_unlikely(p==null) ? NULL : p)
```

<a id="sym-2088154"></a>

## mi_ptr_encode

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 618 · function

```
mi_encoded_t mi_ptr_encode(const void * null,const void * p,const uintptr_t * keys)
```

AST · строки 618–621

```
619 Объявляет — uintptr_t x = (uintptr_t)(mi_unlikely(p==NULL) ? null : p);
620 Возвращает mi_rotl(x ^ keys[1], keys[0]) + keys[0]
```

<a id="sym-2088155"></a>

## mi_block_nextx

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 623 · function

```
mi_block_t * mi_block_nextx(const void * null,const mi_block_t * block,const uintptr_t * keys)
```

AST · строки 623–630

```
624 Ветка препроцессора — #ifdef MI_ENCODE_FREELIST
625   Возвращает (mi_block_t*)mi_ptr_decode(null, block->next, keys)
626   Ветка препроцессора — #else
627     Вызывает UNUSED(keys)
627     Вызывает UNUSED(null)
628     Возвращает (mi_block_t*)block->next
```

<a id="sym-2088156"></a>

## mi_block_set_nextx

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 632 · function

```
void mi_block_set_nextx(const void * null,mi_block_t * block,const mi_block_t * next,const uintptr_t * keys)
```

AST · строки 632–639

```
633 Ветка препроцессора — #ifdef MI_ENCODE_FREELIST
634   Записывает в block->next значение mi_ptr_encode(null, next, keys)
635   Ветка препроцессора — #else
636     Вызывает UNUSED(keys)
636     Вызывает UNUSED(null)
637     Записывает в block->next значение (mi_encoded_t)next
```

<a id="sym-2088157"></a>

## mi_block_next

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 641 · function

```
mi_block_t * mi_block_next(const mi_page_t * page,const mi_block_t * block)
```

AST · строки 641–655

```
642 Ветка препроцессора — #ifdef MI_ENCODE_FREELIST
643   Объявляет — mi_block_t* next = mi_block_nextx(page,block,page->keys);
646   Если (mi_unlikely(next!=NULL && !mi_is_in_same_page(block, next)))
647     Вызывает _mi_error_message(EFAULT, "corrupted free list entry of size %zub at %p: value 0x%zx\n", mi_page_block_size(page), block, (uintptr_t)next)
648     Записывает в next значение NULL
650   Возвращает next
651   Ветка препроцессора — #else
652     Вызывает UNUSED(page)
653     Возвращает mi_block_nextx(page,block,NULL)
```

<a id="sym-2088158"></a>

## mi_block_set_next

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 657 · function

```
void mi_block_set_next(const mi_page_t * page,mi_block_t * block,const mi_block_t * next)
```

AST · строки 657–664

```
658 Ветка препроцессора — #ifdef MI_ENCODE_FREELIST
659   Вызывает mi_block_set_nextx(page,block,next, page->keys)
660   Ветка препроцессора — #else
661     Вызывает UNUSED(page)
662     Вызывает mi_block_set_nextx(page,block,next,NULL)
```

<a id="sym-2088159"></a>

## mi_commit_mask_empty

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 673 · function

```
mi_commit_mask_t mi_commit_mask_empty(void)
```

AST · строки 673–675

```
674 Возвращает 0
```

<a id="sym-2088160"></a>

## mi_commit_mask_full

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 677 · function

```
mi_commit_mask_t mi_commit_mask_full(void)
```

AST · строки 677–679

```
678 Возвращает ~mi_commit_mask_empty()
```

<a id="sym-2088161"></a>

## mi_commit_mask_create

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 681 · function

```
mi_commit_mask_t mi_commit_mask_create(uintptr_t bitidx,uintptr_t bitcount)
```

AST · строки 681–694

```
682 Вызывает mi_assert_internal(bitidx < MI_COMMIT_MASK_BITS)
683 Вызывает mi_assert_internal((bitidx + bitcount) <= MI_COMMIT_MASK_BITS)
684 Если (bitcount == MI_COMMIT_MASK_BITS)
685   Вызывает mi_assert_internal(bitidx==0)
686   Возвращает mi_commit_mask_full()
688 Иначе
688   Если (bitcount == 0)
689     Возвращает mi_commit_mask_empty()
691   Иначе
692     Возвращает (((uintptr_t)1 << bitcount) - 1) << bitidx
```

<a id="sym-2088162"></a>

## mi_commit_mask_is_empty

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 696 · function

```
bool mi_commit_mask_is_empty(mi_commit_mask_t mask)
```

AST · строки 696–698

```
697 Возвращает (mask == 0)
```

<a id="sym-2088163"></a>

## mi_commit_mask_is_full

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 700 · function

```
bool mi_commit_mask_is_full(mi_commit_mask_t mask)
```

AST · строки 700–702

```
701 Возвращает ((~mask) == 0)
```

<a id="sym-2088164"></a>

## mi_commit_mask_all_set

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 704 · function

```
bool mi_commit_mask_all_set(mi_commit_mask_t commit,mi_commit_mask_t mask)
```

AST · строки 704–706

```
705 Возвращает ((commit & mask) == mask)
```

<a id="sym-2088165"></a>

## mi_commit_mask_any_set

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 708 · function

```
bool mi_commit_mask_any_set(mi_commit_mask_t commit,mi_commit_mask_t mask)
```

AST · строки 708–710

```
709 Возвращает ((commit & mask) != 0)
```

<a id="sym-2088166"></a>

## mi_commit_mask_intersect

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 712 · function

```
mi_decl_nodiscard mi_commit_mask_t mi_commit_mask_intersect(mi_commit_mask_t commit,mi_commit_mask_t mask)
```

AST · строки 712–714

```
713 Возвращает (commit & mask)
```

<a id="sym-2088167"></a>

## mi_commit_mask_clear

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 716 · function

```
void mi_commit_mask_clear(mi_commit_mask_t * commit,mi_commit_mask_t mask)
```

AST · строки 716–718

```
717 Записывает в *commit значение (*commit) & (~mask)
```

<a id="sym-2088168"></a>

## mi_commit_mask_set

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 720 · function

```
void mi_commit_mask_set(mi_commit_mask_t * commit,mi_commit_mask_t mask)
```

AST · строки 720–722

```
721 Записывает в *commit значение (*commit) | mask
```

<a id="sym-2088169"></a>

## mi_commit_mask_committed_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 724 · function

```
size_t mi_commit_mask_committed_size(mi_commit_mask_t mask,size_t total)
```

AST · строки 724–738

```
725 Если (mi_commit_mask_is_full(mask))
726   Возвращает total
728 Иначе
728   Если (mi_commit_mask_is_empty(mask))
729     Возвращает 0
731   Иначе
732     Объявляет — size_t count = 0;
733     Цикл — for (; mask != 0; mask >>= 1)
734       Если ((mask&1)!=0)
734         Операция — count++
736     Возвращает (total/MI_COMMIT_MASK_BITS)*count
```

<a id="sym-2088170"></a>

## _mi_random_shuffle

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 765 · function

```
uintptr_t _mi_random_shuffle(uintptr_t x)
```

AST · строки 765–783

```
766 Если (x==0)
766   Записывает в x значение 17
767 Ветка препроцессора — #if (MI_INTPTR_SIZE==8)
769   Обновляет x операцией ^= с x >> 30
770   Обновляет x операцией *= с 0xbf58476d1ce4e5b9UL
771   Обновляет x операцией ^= с x >> 27
772   Обновляет x операцией *= с 0x94d049bb133111ebUL
773   Обновляет x операцией ^= с x >> 31
774   Ветка препроцессора — #elif (MI_INTPTR_SIZE==4)
776     Обновляет x операцией ^= с x >> 16
777     Обновляет x операцией *= с 0x7feb352dUL
778     Обновляет x операцией ^= с x >> 15
779     Обновляет x операцией *= с 0x846ca68bUL
780     Обновляет x операцией ^= с x >> 16
782 Возвращает x
```

<a id="sym-2088171"></a>

## _mi_os_numa_node_get

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 789 · prototype

```
int _mi_os_numa_node_get(mi_os_tld_t * tld)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 795](symbols-2089.md#sym-2088173)

<a id="sym-2088172"></a>

## _mi_os_numa_node_count_get

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 790 · prototype

```
size_t _mi_os_numa_node_count_get(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 799](symbols-2089.md#sym-2088174)

<a id="sym-2088173"></a>

## _mi_os_numa_node

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 793 · function

```
int _mi_os_numa_node(mi_os_tld_t * tld)
```

AST · строки 793–796

```
794 Если (mi_likely(_mi_numa_node_count == 1))
794   Возвращает 0
795 Иначе
795   Возвращает _mi_os_numa_node_get(tld)
```

<a id="sym-2088174"></a>

## _mi_os_numa_node_count

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 797 · function

```
size_t _mi_os_numa_node_count(void)
```

AST · строки 797–800

```
798 Если (mi_likely(_mi_numa_node_count>0))
798   Возвращает _mi_numa_node_count
799 Иначе
799   Возвращает _mi_os_numa_node_count_get()
```

<a id="sym-2088175"></a>

## _mi_thread_id

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 810 · function

```
uintptr_t _mi_thread_id(void)
```

AST · строки 810–813

```
812 Возвращает (uintptr_t)NtCurrentTeb()
```

<a id="sym-2088176"></a>

## mi_tls_slot

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 819 · function

```
void * mi_tls_slot(size_t slot)
```

AST · строки 819–844

```
820 Объявляет — void* res;
821 Объявляет — const size_t ofs = (slot*sizeof(void*));
822 Ветка препроцессора — #if defined(__i386__)
823   Операция — __asm__("movl %%gs:%1, %0" : "=r" (res) : "m" (*((void**)ofs)) : )
824   Ветка препроцессора — #elif defined(__MACH__) && defined(__x86_64__)
825     Операция — __asm__("movq %%gs:%1, %0" : "=r" (res) : "m" (*((void**)ofs)) : )
826     Ветка препроцессора — #elif defined(__x86_64__) && (MI_INTPTR_SIZE==4)
827       Операция — __asm__("movl %%fs:%1, %0" : "=r" (res) : "m" (*((void**)ofs)) : )
828       Ветка препроцессора — #elif defined(__x86_64__)
829         Операция — __asm__("movq %%fs:%1, %0" : "=r" (res) : "m" (*((void**)ofs)) : )
830         Ветка препроцессора — #elif defined(__arm__)
831           Объявляет — void** tcb;
831           Вызывает UNUSED(ofs)
832           Операция — __asm__ volatile ("mrc p15, 0, %0, c13, c0, 3\nbic %0, %0, #3" : "=r" (tcb))
833           Записывает в res значение tcb[slot]
834           Ветка препроцессора — #elif defined(__aarch64__)
835             Объявляет — void** tcb;
835             Вызывает UNUSED(ofs)
836             Ветка препроцессора — #if defined(__APPLE__) // issue #343
837               Операция — __asm__ volatile ("mrs %0, tpidrro_el0" : "=r" (tcb))
838               Ветка препроцессора — #else
839                 Операция — __asm__ volatile ("mrs %0, tpidr_el0" : "=r" (tcb))
841             Записывает в res значение tcb[slot]
843 Возвращает res
```

<a id="sym-2088177"></a>

## mi_tls_slot_set

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 847 · function

```
void mi_tls_slot_set(size_t slot,void * value)
```

AST · строки 847–870

```
848 Объявляет — const size_t ofs = (slot*sizeof(void*));
849 Ветка препроцессора — #if defined(__i386__)
850   Операция — __asm__("movl %1,%%gs:%0" : "=m" (*((void**)ofs)) : "rn" (value) : )
851   Ветка препроцессора — #elif defined(__MACH__) && defined(__x86_64__)
852     Операция — __asm__("movq %1,%%gs:%0" : "=m" (*((void**)ofs)) : "rn" (value) : )
853     Ветка препроцессора — #elif defined(__x86_64__) && (MI_INTPTR_SIZE==4)
854       Операция — __asm__("movl %1,%%fs:%1" : "=m" (*((void**)ofs)) : "rn" (value) : )
855       Ветка препроцессора — #elif defined(__x86_64__)
856         Операция — __asm__("movq %1,%%fs:%1" : "=m" (*((void**)ofs)) : "rn" (value) : )
857         Ветка препроцессора — #elif defined(__arm__)
858           Объявляет — void** tcb;
858           Вызывает UNUSED(ofs)
859           Операция — __asm__ volatile ("mrc p15, 0, %0, c13, c0, 3\nbic %0, %0, #3" : "=r" (tcb))
860           Записывает в tcb[slot] значение value
861           Ветка препроцессора — #elif defined(__aarch64__)
862             Объявляет — void** tcb;
862             Вызывает UNUSED(ofs)
863             Ветка препроцессора — #if defined(__APPLE__) // issue #343
864               Операция — __asm__ volatile ("mrs %0, tpidrro_el0" : "=r" (tcb))
865               Ветка препроцессора — #else
866                 Операция — __asm__ volatile ("mrs %0, tpidr_el0" : "=r" (tcb))
868             Записывает в tcb[slot] значение value
```

<a id="sym-2088178"></a>

## _mi_thread_id

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 872 · function

```
uintptr_t _mi_thread_id(void)
```

AST · строки 872–875

```
874 Возвращает (uintptr_t)mi_tls_slot(0)
```

<a id="sym-2088179"></a>

## _mi_thread_id

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 878 · function

```
uintptr_t _mi_thread_id(void)
```

AST · строки 878–880

```
879 Возвращает (uintptr_t)&_mi_heap_default
```

<a id="sym-2088180"></a>

## mi_clz

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 891 · function

```
size_t mi_clz(uintptr_t x)
```

AST · строки 891–898

```
892 Если (x==0)
892   Возвращает MI_INTPTR_BITS
893 Ветка препроцессора — #if (INTPTR_MAX == LONG_MAX)
894   Возвращает __builtin_clzl(x)
895   Ветка препроцессора — #else
896     Возвращает __builtin_clzll(x)
```

<a id="sym-2088181"></a>

## mi_ctz

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 899 · function

```
size_t mi_ctz(uintptr_t x)
```

AST · строки 899–906

```
900 Если (x==0)
900   Возвращает MI_INTPTR_BITS
901 Ветка препроцессора — #if (INTPTR_MAX == LONG_MAX)
902   Возвращает __builtin_ctzl(x)
903   Ветка препроцессора — #else
904     Возвращает __builtin_ctzll(x)
```

<a id="sym-2088182"></a>

## mi_clz

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 912 · function

```
size_t mi_clz(uintptr_t x)
```

AST · строки 912–921

```
913 Если (x==0)
913   Возвращает MI_INTPTR_BITS
914 Объявляет — unsigned long idx;
915 Ветка препроцессора — #if (INTPTR_MAX == LONG_MAX)
916   Вызывает _BitScanReverse(&idx, x)
917   Ветка препроцессора — #else
918     Вызывает _BitScanReverse64(&idx, x)
920 Возвращает ((MI_INTPTR_BITS - 1) - idx)
```

<a id="sym-2088183"></a>

## mi_ctz

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 922 · function

```
size_t mi_ctz(uintptr_t x)
```

AST · строки 922–931

```
923 Если (x==0)
923   Возвращает MI_INTPTR_BITS
924 Объявляет — unsigned long idx;
925 Ветка препроцессора — #if (INTPTR_MAX == LONG_MAX)
926   Вызывает _BitScanForward(&idx, x)
927   Ветка препроцессора — #else
928     Вызывает _BitScanForward64(&idx, x)
930 Возвращает idx
```

<a id="sym-2088184"></a>

## mi_ctz32

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 934 · function

```
size_t mi_ctz32(uint32_t x)
```

AST · строки 934–942

```
936 Объявляет — static const unsigned char debruijn[32] = { 0, 1, 28, 2, 29, 14, 24, 3, 30, 22, 20, 15, 25, 17, 4, 8, 31, 27, 13, 23, 21, 19, 16, 7, 26, 12, 18, 6, 11, 5, 10, 9 };
940 Если (x==0)
940   Возвращает 32
941 Возвращает debruijn[((x & -(int32_t)x) * 0x077CB531UL) >> 27]
```

<a id="sym-2088185"></a>

## mi_clz32

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 943 · function

```
size_t mi_clz32(uint32_t x)
```

AST · строки 943–956

```
945 Объявляет — static const uint8_t debruijn[32] = { 31, 22, 30, 21, 18, 10, 29, 2, 20, 17, 15, 13, 9, 6, 28, 1, 23, 19, 11, 3, 16, 14, 7, 24, 12, 4, 8, 25, 5, 26, 27, 0 };
949 Если (x==0)
949   Возвращает 32
950 Обновляет x операцией |= с x >> 1
951 Обновляет x операцией |= с x >> 2
952 Обновляет x операцией |= с x >> 4
953 Обновляет x операцией |= с x >> 8
954 Обновляет x операцией |= с x >> 16
955 Возвращает debruijn[(uint32_t)(x * 0x07C4ACDDUL) >> 27]
```

<a id="sym-2088186"></a>

## mi_clz

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 958 · function

```
size_t mi_clz(uintptr_t x)
```

AST · строки 958–967

```
959 Если (x==0)
959   Возвращает MI_INTPTR_BITS
960 Ветка препроцессора — #if (MI_INTPTR_BITS <= 32)
961   Возвращает mi_clz32((uint32_t)x)
962   Ветка препроцессора — #else
963     Объявляет — size_t count = mi_clz32((uint32_t)(x >> 32));
964     Если (count < 32)
964       Возвращает count
965     Возвращает (32 + mi_clz32((uint32_t)x))
```

<a id="sym-2088187"></a>

## mi_ctz

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 968 · function

```
size_t mi_ctz(uintptr_t x)
```

AST · строки 968–977

```
969 Если (x==0)
969   Возвращает MI_INTPTR_BITS
970 Ветка препроцессора — #if (MI_INTPTR_BITS <= 32)
971   Возвращает mi_ctz32((uint32_t)x)
972   Ветка препроцессора — #else
973     Объявляет — size_t count = mi_ctz32((uint32_t)x);
974     Если (count < 32)
974       Возвращает count
975     Возвращает (32 + mi_ctz32((uint32_t)(x>>32)))
```

<a id="sym-2088188"></a>

## mi_bsr

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 982 · function

```
size_t mi_bsr(uintptr_t x)
```

AST · строки 982–984

```
983 Возвращает (x==0 ? MI_INTPTR_BITS : MI_INTPTR_BITS - 1 - mi_clz(x))
```

<a id="sym-2088189"></a>

## _mi_memcpy

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 999 · function

```
void _mi_memcpy(void * dst,const void * src,size_t n)
```

AST · строки 999–1006

```
1000 Если (_mi_cpu_has_fsrm)
1001   Вызывает __movsb((unsigned char*)dst, (const unsigned char*)src, n)
1003 Иначе
1004   Вызывает memcpy(dst, src, n)
```

<a id="sym-2088190"></a>

## _mi_memcpy

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 1009 · function

```
void _mi_memcpy(void * dst,const void * src,size_t n)
```

Передаёт управление memcpy с аргументами dst, src, n. Сам вызов записан как отдельная инструкция.

AST · строки 1009–1011

```
1010 Вызывает memcpy(dst, src, n)
```

<a id="sym-2088191"></a>

## _mi_memcpy_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 1025 · function

```
void _mi_memcpy_aligned(void * dst,const void * src,size_t n)
```

AST · строки 1025–1030

```
1026 Вызывает mi_assert_internal(((uintptr_t)dst % MI_INTPTR_SIZE == 0) && ((uintptr_t)src % MI_INTPTR_SIZE == 0))
1027 Объявляет — void* adst = __builtin_assume_aligned(dst, MI_INTPTR_SIZE);
1028 Объявляет — const void* asrc = __builtin_assume_aligned(src, MI_INTPTR_SIZE);
1029 Вызывает memcpy(adst, asrc, n)
```

<a id="sym-2088192"></a>

## _mi_memcpy_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-internal.h, строка 1033 · function

```
void _mi_memcpy_aligned(void * dst,const void * src,size_t n)
```

AST · строки 1033–1036

```
1034 Вызывает mi_assert_internal(((uintptr_t)dst % MI_INTPTR_SIZE == 0) && ((uintptr_t)src % MI_INTPTR_SIZE == 0))
1035 Вызывает _mi_memcpy(dst, src, n)
```

<a id="sym-2088193"></a>

## operator delete

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 25 · function

```
void operator delete(void * p)
```

Передаёт управление mi_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает mi_free(p)
```

<a id="sym-2088194"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 26 · function

```
void operator delete[](void * p)
```

Передаёт управление mi_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает mi_free(p)
```

<a id="sym-2088195"></a>

## operator new

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 28 · function

```
void * operator new(std::size_t n)
```

Возвращает результат mi_new с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает mi_new(n)
```

<a id="sym-2088196"></a>

## operator new[]

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 29 · function

```
void * operator new[](std::size_t n)
```

Возвращает результат mi_new с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает mi_new(n)
```

<a id="sym-2088197"></a>

## operator new

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 31 · function

```
void * operator new(std::size_t n,const std::nothrow_t & tag)
```

AST · строки 31–31

```
31 Операция — (void)(tag)
31 Возвращает mi_new_nothrow(n)
```

<a id="sym-2088198"></a>

## operator new[]

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 32 · function

```
void * operator new[](std::size_t n,const std::nothrow_t & tag)
```

AST · строки 32–32

```
32 Операция — (void)(tag)
32 Возвращает mi_new_nothrow(n)
```

<a id="sym-2088199"></a>

## operator delete

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 35 · function

```
void operator delete(void * p,std::size_t n)
```

Передаёт управление mi_free_size с аргументами p,n. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает mi_free_size(p,n)
```

<a id="sym-2088200"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 36 · function

```
void operator delete[](void * p,std::size_t n)
```

Передаёт управление mi_free_size с аргументами p,n. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает mi_free_size(p,n)
```

<a id="sym-2088201"></a>

## operator delete

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 40 · function

```
void operator delete(void * p,std::align_val_t al)
```

AST · строки 40–40

```
40 Вызывает mi_free_aligned(p, static_cast<size_t>(al))
```

<a id="sym-2088202"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 41 · function

```
void operator delete[](void * p,std::align_val_t al)
```

AST · строки 41–41

```
41 Вызывает mi_free_aligned(p, static_cast<size_t>(al))
```

<a id="sym-2088203"></a>

## operator delete

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 42 · function

```
void operator delete(void * p,std::size_t n,std::align_val_t al)
```

AST · строки 42–42

```
42 Вызывает mi_free_size_aligned(p, n, static_cast<size_t>(al))
```

<a id="sym-2088204"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 43 · function

```
void operator delete[](void * p,std::size_t n,std::align_val_t al)
```

AST · строки 43–43

```
43 Вызывает mi_free_size_aligned(p, n, static_cast<size_t>(al))
```

<a id="sym-2088205"></a>

## operator new

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 45 · function

```
void * operator new(std::size_t n,std::align_val_t al)
```

AST · строки 45–45

```
45 Возвращает mi_new_aligned(n, static_cast<size_t>(al))
```

<a id="sym-2088206"></a>

## operator new[]

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 46 · function

```
void * operator new[](std::size_t n,std::align_val_t al)
```

AST · строки 46–46

```
46 Возвращает mi_new_aligned(n, static_cast<size_t>(al))
```

<a id="sym-2088207"></a>

## operator new

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 47 · function

```
void * operator new(std::size_t n,std::align_val_t al,const std::nothrow_t &)
```

AST · строки 47–47

```
47 Возвращает mi_new_aligned_nothrow(n, static_cast<size_t>(al))
```

<a id="sym-2088208"></a>

## operator new[]

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-new-delete.h, строка 48 · function

```
void * operator new[](std::size_t n,std::align_val_t al,const std::nothrow_t &)
```

AST · строки 48–48

```
48 Возвращает mi_new_aligned_nothrow(n, static_cast<size_t>(al))
```

<a id="sym-2088209"></a>

## _mi_assert_fail

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-types.h, строка 399 · prototype

```
void _mi_assert_fail(const char * assertion,const char * fname,unsigned int line,const char * func)
```

Комментарий исходника

```
use our own assertion to print without memory allocation
```

<a id="sym-2088210"></a>

## _mi_stat_increase

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-types.h, строка 470 · prototype

```
void _mi_stat_increase(mi_stat_count_t * stat,size_t amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088211"></a>

## _mi_stat_decrease

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-types.h, строка 471 · prototype

```
void _mi_stat_decrease(mi_stat_count_t * stat,size_t amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088212"></a>

## _mi_stat_counter_increase

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc-types.h, строка 472 · prototype

```
void _mi_stat_counter_increase(mi_stat_counter_t * stat,size_t amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088213"></a>

## mi_malloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 105 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_malloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088214"></a>

## mi_calloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 106 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_calloc(size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088215"></a>

## mi_realloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 107 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_realloc(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088216"></a>

## mi_expand

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 108 · prototype

```
mi_decl_export void * mi_expand(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088217"></a>

## mi_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 110 · prototype

```
mi_decl_export void mi_free(void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 25](symbols-2089.md#sym-2088193) · [строка 26](symbols-2089.md#sym-2088194) · [строка 34](symbols-2089.md#sym-2088369) · [строка 35](symbols-2089.md#sym-2088370)

<a id="sym-2088218"></a>

## mi_strdup

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 111 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_strdup(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088219"></a>

## mi_strndup

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 112 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_strndup(const char * s,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088220"></a>

## mi_realpath

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 113 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_realpath(const char * fname,char * resolved_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088221"></a>

## mi_malloc_small

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 121 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_malloc_small(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088222"></a>

## mi_zalloc_small

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 122 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_zalloc_small(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088223"></a>

## mi_zalloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 123 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_zalloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088224"></a>

## mi_mallocn

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 125 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_mallocn(size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088225"></a>

## mi_reallocn

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 126 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_reallocn(void * p,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088226"></a>

## mi_reallocf

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 127 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_reallocf(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088227"></a>

## mi_usable_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 129 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_usable_size(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088228"></a>

## mi_good_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 130 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_good_size(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088229"></a>

## mi_register_deferred_free

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 138 · prototype

```
mi_decl_export void mi_register_deferred_free(mi_deferred_free_fun * deferred_free,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088230"></a>

## mi_register_output

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 141 · prototype

```
mi_decl_export void mi_register_output(mi_output_fun * out,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088231"></a>

## mi_register_error

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 144 · prototype

```
mi_decl_export void mi_register_error(mi_error_fun * fun,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088232"></a>

## mi_collect

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 146 · prototype

```
mi_decl_export void mi_collect(bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088233"></a>

## mi_version

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 147 · prototype

```
mi_decl_export int mi_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088234"></a>

## mi_stats_reset

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 148 · prototype

```
mi_decl_export void mi_stats_reset(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088235"></a>

## mi_stats_merge

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 149 · prototype

```
mi_decl_export void mi_stats_merge(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088236"></a>

## mi_stats_print

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 150 · prototype

```
mi_decl_export void mi_stats_print(void * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088237"></a>

## mi_stats_print_out

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 151 · prototype

```
mi_decl_export void mi_stats_print_out(mi_output_fun * out,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088238"></a>

## mi_process_init

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 153 · prototype

```
mi_decl_export void mi_process_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088239"></a>

## mi_thread_init

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 154 · prototype

```
mi_decl_export void mi_thread_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088240"></a>

## mi_thread_done

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 155 · prototype

```
mi_decl_export void mi_thread_done(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088241"></a>

## mi_thread_stats_print_out

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 156 · prototype

```
mi_decl_export void mi_thread_stats_print_out(mi_output_fun * out,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088242"></a>

## mi_process_info

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 158 · prototype

```
mi_decl_export void mi_process_info(size_t * elapsed_msecs,size_t * user_msecs,size_t * system_msecs,size_t * current_rss,size_t * peak_rss,size_t * current_commit,size_t * peak_commit,size_t * page_faults)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088243"></a>

## mi_malloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 168 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_malloc_aligned(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088244"></a>

## mi_malloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 169 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_malloc_aligned_at(size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088245"></a>

## mi_zalloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 170 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_zalloc_aligned(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088246"></a>

## mi_zalloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 171 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_zalloc_aligned_at(size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088247"></a>

## mi_calloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 172 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_calloc_aligned(size_t count,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088248"></a>

## mi_calloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 173 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_calloc_aligned_at(size_t count,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088249"></a>

## mi_realloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 174 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_realloc_aligned(void * p,size_t newsize,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088250"></a>

## mi_realloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 175 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_realloc_aligned_at(void * p,size_t newsize,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088251"></a>

## mi_heap_new

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 185 · prototype

```
mi_decl_nodiscard mi_decl_export mi_heap_t * mi_heap_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088252"></a>

## mi_heap_delete

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 186 · prototype

```
mi_decl_export void mi_heap_delete(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088253"></a>

## mi_heap_destroy

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 187 · prototype

```
mi_decl_export void mi_heap_destroy(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088254"></a>

## mi_heap_set_default

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 188 · prototype

```
mi_decl_export mi_heap_t * mi_heap_set_default(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088255"></a>

## mi_heap_get_default

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 189 · prototype

```
mi_decl_export mi_heap_t * mi_heap_get_default(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088256"></a>

## mi_heap_get_backing

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 190 · prototype

```
mi_decl_export mi_heap_t * mi_heap_get_backing(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088257"></a>

## mi_heap_collect

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 191 · prototype

```
mi_decl_export void mi_heap_collect(mi_heap_t * heap,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088258"></a>

## mi_heap_malloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 193 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_malloc(mi_heap_t * heap,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088259"></a>

## mi_heap_zalloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 194 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_zalloc(mi_heap_t * heap,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088260"></a>

## mi_heap_calloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 195 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_calloc(mi_heap_t * heap,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088261"></a>

## mi_heap_mallocn

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 196 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_mallocn(mi_heap_t * heap,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088262"></a>

## mi_heap_malloc_small

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 197 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_malloc_small(mi_heap_t * heap,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088263"></a>

## mi_heap_realloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 199 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_realloc(mi_heap_t * heap,void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088264"></a>

## mi_heap_reallocn

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 200 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_reallocn(mi_heap_t * heap,void * p,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088265"></a>

## mi_heap_reallocf

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 201 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_reallocf(mi_heap_t * heap,void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088266"></a>

## mi_heap_strdup

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 203 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_heap_strdup(mi_heap_t * heap,const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088267"></a>

## mi_heap_strndup

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 204 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_heap_strndup(mi_heap_t * heap,const char * s,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088268"></a>

## mi_heap_realpath

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 205 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_heap_realpath(mi_heap_t * heap,const char * fname,char * resolved_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088269"></a>

## mi_heap_malloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 207 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_malloc_aligned(mi_heap_t * heap,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088270"></a>

## mi_heap_malloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 208 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_malloc_aligned_at(mi_heap_t * heap,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088271"></a>

## mi_heap_zalloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 209 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_zalloc_aligned(mi_heap_t * heap,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088272"></a>

## mi_heap_zalloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 210 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_zalloc_aligned_at(mi_heap_t * heap,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088273"></a>

## mi_heap_calloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 211 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_calloc_aligned(mi_heap_t * heap,size_t count,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088274"></a>

## mi_heap_calloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 212 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_calloc_aligned_at(mi_heap_t * heap,size_t count,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088275"></a>

## mi_heap_realloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 213 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_realloc_aligned(mi_heap_t * heap,void * p,size_t newsize,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088276"></a>

## mi_heap_realloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 214 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_realloc_aligned_at(mi_heap_t * heap,void * p,size_t newsize,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088277"></a>

## mi_rezalloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 224 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_rezalloc(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088278"></a>

## mi_recalloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 225 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_recalloc(void * p,size_t newcount,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088279"></a>

## mi_rezalloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 227 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_rezalloc_aligned(void * p,size_t newsize,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088280"></a>

## mi_rezalloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 228 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_rezalloc_aligned_at(void * p,size_t newsize,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088281"></a>

## mi_recalloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 229 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_recalloc_aligned(void * p,size_t newcount,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088282"></a>

## mi_recalloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 230 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_recalloc_aligned_at(void * p,size_t newcount,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088283"></a>

## mi_heap_rezalloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 232 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_rezalloc(mi_heap_t * heap,void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088284"></a>

## mi_heap_recalloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 233 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_recalloc(mi_heap_t * heap,void * p,size_t newcount,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088285"></a>

## mi_heap_rezalloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 235 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_rezalloc_aligned(mi_heap_t * heap,void * p,size_t newsize,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088286"></a>

## mi_heap_rezalloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 236 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_rezalloc_aligned_at(mi_heap_t * heap,void * p,size_t newsize,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088287"></a>

## mi_heap_recalloc_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 237 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_recalloc_aligned(mi_heap_t * heap,void * p,size_t newcount,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088288"></a>

## mi_heap_recalloc_aligned_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 238 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_recalloc_aligned_at(mi_heap_t * heap,void * p,size_t newcount,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088289"></a>

## mi_heap_contains_block

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 245 · prototype

```
mi_decl_export bool mi_heap_contains_block(mi_heap_t * heap,const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088290"></a>

## mi_heap_check_owned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 246 · prototype

```
mi_decl_export bool mi_heap_check_owned(mi_heap_t * heap,const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088291"></a>

## mi_check_owned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 247 · prototype

```
mi_decl_export bool mi_check_owned(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088292"></a>

## mi_heap_visit_blocks

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 260 · prototype

```
mi_decl_export bool mi_heap_visit_blocks(const mi_heap_t * heap,bool visit_all_blocks,mi_block_visit_fun * visitor,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088293"></a>

## mi_is_in_heap_region

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 263 · prototype

```
mi_decl_nodiscard mi_decl_export bool mi_is_in_heap_region(const void * p)
```

Комментарий исходника

```
Experimental
```

<a id="sym-2088294"></a>

## mi_is_redirected

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 264 · prototype

```
mi_decl_nodiscard mi_decl_export bool mi_is_redirected(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088295"></a>

## mi_reserve_huge_os_pages_interleave

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 266 · prototype

```
mi_decl_export int mi_reserve_huge_os_pages_interleave(size_t pages,size_t numa_nodes,size_t timeout_msecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088296"></a>

## mi_reserve_huge_os_pages_at

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 267 · prototype

```
mi_decl_export int mi_reserve_huge_os_pages_at(size_t pages,int numa_node,size_t timeout_msecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088297"></a>

## mi_reserve_os_memory

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 269 · prototype

```
mi_decl_export int mi_reserve_os_memory(size_t size,bool commit,bool allow_large)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088298"></a>

## mi_manage_os_memory

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 270 · prototype

```
mi_decl_export bool mi_manage_os_memory(void * start,size_t size,bool is_committed,bool is_large,bool is_zero,int numa_node)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088299"></a>

## mi_debug_show_arenas

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 272 · prototype

```
mi_decl_export void mi_debug_show_arenas(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088300"></a>

## mi_reserve_huge_os_pages

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 275 · prototype

```
mi_decl_export int mi_reserve_huge_os_pages(size_t pages,double max_secs,size_t * pages_reserved)
```

Комментарий исходника

```
deprecated
```

<a id="sym-2088301"></a>

## mi_option_is_enabled

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 330 · prototype

```
mi_decl_nodiscard mi_decl_export bool mi_option_is_enabled(mi_option_t option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088302"></a>

## mi_option_enable

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 331 · prototype

```
mi_decl_export void mi_option_enable(mi_option_t option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088303"></a>

## mi_option_disable

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 332 · prototype

```
mi_decl_export void mi_option_disable(mi_option_t option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088304"></a>

## mi_option_set_enabled

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 333 · prototype

```
mi_decl_export void mi_option_set_enabled(mi_option_t option,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088305"></a>

## mi_option_set_enabled_default

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 334 · prototype

```
mi_decl_export void mi_option_set_enabled_default(mi_option_t option,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088306"></a>

## mi_option_get

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 336 · prototype

```
mi_decl_nodiscard mi_decl_export long mi_option_get(mi_option_t option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088307"></a>

## mi_option_set

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 337 · prototype

```
mi_decl_export void mi_option_set(mi_option_t option,long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088308"></a>

## mi_option_set_default

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 338 · prototype

```
mi_decl_export void mi_option_set_default(mi_option_t option,long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088309"></a>

## mi_ext_set_win32_allocators

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 367 · prototype

```
mi_decl_export void mi_ext_set_win32_allocators(const mi_ext_win32_allocators_t * allocators)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088310"></a>

## mi_cfree

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 379 · prototype

```
mi_decl_export void mi_cfree(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088311"></a>

## mi__expand

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 380 · prototype

```
mi_decl_export void * mi__expand(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088312"></a>

## mi_malloc_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 381 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_malloc_size(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088313"></a>

## mi_malloc_usable_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 382 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_malloc_usable_size(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088314"></a>

## mi_posix_memalign

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 384 · prototype

```
mi_decl_export int mi_posix_memalign(void ** p,size_t alignment,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088315"></a>

## mi_memalign

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 385 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_memalign(size_t alignment,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088316"></a>

## mi_valloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 386 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_valloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088317"></a>

## mi_pvalloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 387 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_pvalloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088318"></a>

## mi_aligned_alloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 388 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_aligned_alloc(size_t alignment,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088319"></a>

## mi_reallocarray

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 390 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_reallocarray(void * p,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088320"></a>

## mi_aligned_recalloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 391 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_aligned_recalloc(void * p,size_t newcount,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088321"></a>

## mi_aligned_offset_recalloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 392 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_aligned_offset_recalloc(void * p,size_t newcount,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088322"></a>

## mi_wcsdup

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 394 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict unsigned short * mi_wcsdup(const unsigned short * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088323"></a>

## mi_mbsdup

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 395 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict unsigned char * mi_mbsdup(const unsigned char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088324"></a>

## mi_dupenv_s

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 396 · prototype

```
mi_decl_export int mi_dupenv_s(char ** buf,size_t * size,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088325"></a>

## mi_wdupenv_s

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 397 · prototype

```
mi_decl_export int mi_wdupenv_s(unsigned short ** buf,size_t * size,const unsigned short * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088326"></a>

## mi_free_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 399 · prototype

```
mi_decl_export void mi_free_size(void * p,size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-2089.md#sym-2088199) · [строка 36](symbols-2089.md#sym-2088200) · [строка 47](symbols-2089.md#sym-2088377) · [строка 48](symbols-2089.md#sym-2088378)

<a id="sym-2088327"></a>

## mi_free_size_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 400 · prototype

```
mi_decl_export void mi_free_size_aligned(void * p,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-2089.md#sym-2088203) · [строка 43](symbols-2089.md#sym-2088204) · [строка 54](symbols-2089.md#sym-2088381) · [строка 55](symbols-2089.md#sym-2088382)

<a id="sym-2088328"></a>

## mi_free_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 401 · prototype

```
mi_decl_export void mi_free_aligned(void * p,size_t alignment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 40](symbols-2089.md#sym-2088201) · [строка 41](symbols-2089.md#sym-2088202) · [строка 52](symbols-2089.md#sym-2088379) · [строка 53](symbols-2089.md#sym-2088380)

<a id="sym-2088329"></a>

## mi_new

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 405 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new(size_t size)
```

Комментарий исходника

```
The `mi_new` wrappers implement C++ semantics on out-of-memory instead of directly returning `NULL`.
(and call `std::get_new_handler` and potentially raise a `std::bad_alloc` exception).
```

<a id="sym-2088330"></a>

## mi_new_aligned

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 406 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new_aligned(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 45](symbols-2089.md#sym-2088205) · [строка 46](symbols-2089.md#sym-2088206) · [строка 59](symbols-2089.md#sym-2088385) · [строка 60](symbols-2089.md#sym-2088386)

<a id="sym-2088331"></a>

## mi_new_nothrow

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 407 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new_nothrow(size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 31](symbols-2089.md#sym-2088197) · [строка 32](symbols-2089.md#sym-2088198) · [строка 43](symbols-2089.md#sym-2088375) · [строка 44](symbols-2089.md#sym-2088376)

<a id="sym-2088332"></a>

## mi_new_aligned_nothrow

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 408 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new_aligned_nothrow(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 47](symbols-2089.md#sym-2088207) · [строка 48](symbols-2089.md#sym-2088208) · [строка 61](symbols-2089.md#sym-2088387) · [строка 62](symbols-2089.md#sym-2088388)

<a id="sym-2088333"></a>

## mi_new_n

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 409 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new_n(size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088334"></a>

## mi_new_realloc

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 410 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_new_realloc(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088335"></a>

## mi_new_reallocn

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 411 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_new_reallocn(void * p,size_t newcount,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088336"></a>

## mi_stl_allocator::mi_stl_allocator

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 439 · prototype

```
mi_stl_allocator::mi_stl_allocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2088337"></a>

## mi_stl_allocator::mi_stl_allocator

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 440 · prototype

```
mi_stl_allocator::mi_stl_allocator(const mi_stl_allocator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088338"></a>

## mi_stl_allocator::mi_stl_allocator

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 441 · function

```
mi_stl_allocator::mi_stl_allocator(const mi_stl_allocator<U> &)
```

AST · строки 441–441

```
441 Пустое тело функции.
```

<a id="sym-2088339"></a>

## mi_stl_allocator::select_on_container_copy_construction

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 442 · function

```
mi_stl_allocator mi_stl_allocator::select_on_container_copy_construction() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 442–442

```
442 Возвращает *this
```

<a id="sym-2088340"></a>

## mi_stl_allocator::deallocate

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 443 · function

```
void mi_stl_allocator::deallocate(T * p,size_type)
```

Передаёт управление mi_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 443–443

```
443 Вызывает mi_free(p)
```

<a id="sym-2088341"></a>

## mi_stl_allocator::allocate

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 446 · function

```
mi_decl_nodiscard T * mi_stl_allocator::allocate(size_type count)
```

AST · строки 446–446

```
446 Возвращает static_cast<T*>(mi_new_n(count, sizeof(T)))
```

<a id="sym-2088342"></a>

## mi_stl_allocator::allocate

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 447 · function

```
mi_decl_nodiscard T * mi_stl_allocator::allocate(size_type count,const void *)
```

Возвращает результат allocate с аргументами count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–447

```
447 Возвращает allocate(count)
```

<a id="sym-2088343"></a>

## mi_stl_allocator::allocate

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 449 · function

```
mi_decl_nodiscard pointer mi_stl_allocator::allocate(size_type count,const void * =0)
```

AST · строки 449–449

```
449 Возвращает static_cast<pointer>(mi_new_n(count, sizeof(value_type)))
```

<a id="sym-2088344"></a>

## mi_stl_allocator::construct

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 457 · function

```
void mi_stl_allocator::construct(U * p,Args &&...args)
```

AST · строки 457–457

```
457 Операция — ::new(p) U(std::forward<Args>(args)...)
```

<a id="sym-2088345"></a>

## mi_stl_allocator::destroy

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 458 · function

```
void mi_stl_allocator::destroy(U * p)
```

Границы Ctags · строки 458–458

```
458 Вызывает p->~U()
```

<a id="sym-2088346"></a>

## mi_stl_allocator::construct

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 460 · function

```
void mi_stl_allocator::construct(pointer p,value_type const & val)
```

AST · строки 460–460

```
460 Операция — ::new(p) value_type(val)
```

<a id="sym-2088347"></a>

## mi_stl_allocator::destroy

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 461 · function

```
void mi_stl_allocator::destroy(pointer p)
```

AST · строки 461–461

```
461 Вызывает p->~value_type()
```

<a id="sym-2088348"></a>

## mi_stl_allocator::max_size

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 464 · function

```
size_type mi_stl_allocator::max_size() const
```

AST · строки 464–464

```
464 Возвращает (PTRDIFF_MAX/sizeof(value_type))
```

<a id="sym-2088349"></a>

## mi_stl_allocator::address

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 465 · function

```
pointer mi_stl_allocator::address(reference x) const
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 465–465

```
465 Возвращает &x
```

<a id="sym-2088350"></a>

## mi_stl_allocator::address

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 466 · function

```
const_pointer mi_stl_allocator::address(const_reference x) const
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 466–466

```
466 Возвращает &x
```

<a id="sym-2088351"></a>

## operator ==

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 469 · function

```
bool operator ==(const mi_stl_allocator<T1> &,const mi_stl_allocator<T2> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 469–469

```
469 Возвращает true
```

<a id="sym-2088352"></a>

## operator !=

Source/ThirdParty/mimalloc/2.0.0/include/mimalloc.h, строка 470 · function

```
bool operator !=(const mi_stl_allocator<T1> &,const mi_stl_allocator<T2> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 470–470

```
470 Возвращает false
```

<a id="sym-2088353"></a>

## mi_bitmap_index_create

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 38 · function

```
mi_bitmap_index_t mi_bitmap_index_create(size_t idx,size_t bitidx)
```

AST · строки 38–41

```
39 Вызывает mi_assert_internal(bitidx < MI_BITMAP_FIELD_BITS)
40 Возвращает (idx*MI_BITMAP_FIELD_BITS) + bitidx
```

<a id="sym-2088354"></a>

## mi_bitmap_index_create_from_bit

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 44 · function

```
mi_bitmap_index_t mi_bitmap_index_create_from_bit(size_t full_bitidx)
```

Возвращает результат mi_bitmap_index_create с аргументами full_bitidx / MI_BITMAP_FIELD_BITS, full_bitidx % MI_BITMAP_FIELD_BITS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает mi_bitmap_index_create(full_bitidx / MI_BITMAP_FIELD_BITS, full_bitidx % MI_BITMAP_FIELD_BITS)
```

<a id="sym-2088355"></a>

## mi_bitmap_index_field

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 49 · function

```
size_t mi_bitmap_index_field(mi_bitmap_index_t bitmap_idx)
```

AST · строки 49–51

```
50 Возвращает (bitmap_idx / MI_BITMAP_FIELD_BITS)
```

<a id="sym-2088356"></a>

## mi_bitmap_index_bit_in_field

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 54 · function

```
size_t mi_bitmap_index_bit_in_field(mi_bitmap_index_t bitmap_idx)
```

AST · строки 54–56

```
55 Возвращает (bitmap_idx % MI_BITMAP_FIELD_BITS)
```

<a id="sym-2088357"></a>

## mi_bitmap_index_bit

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 59 · function

```
size_t mi_bitmap_index_bit(mi_bitmap_index_t bitmap_idx)
```

AST · строки 59–61

```
60 Возвращает bitmap_idx
```

<a id="sym-2088358"></a>

## _mi_bitmap_try_find_claim_field

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 69 · prototype

```
bool _mi_bitmap_try_find_claim_field(mi_bitmap_t bitmap,size_t idx,const size_t count,mi_bitmap_index_t * bitmap_idx)
```

Комментарий исходника

```
Try to atomically claim a sequence of `count` bits in a single
field at `idx` in `bitmap`. Returns `true` on success.
```

<a id="sym-2088359"></a>

## _mi_bitmap_try_find_from_claim

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 73 · prototype

```
bool _mi_bitmap_try_find_from_claim(mi_bitmap_t bitmap,const size_t bitmap_fields,const size_t start_field_idx,const size_t count,mi_bitmap_index_t * bitmap_idx)
```

Комментарий исходника

```
Starts at idx, and wraps around to search in all `bitmap_fields` fields.
For now, `count` can be at most MI_BITMAP_FIELD_BITS and will never cross fields.
```

<a id="sym-2088360"></a>

## _mi_bitmap_unclaim

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 77 · prototype

```
bool _mi_bitmap_unclaim(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Комментарий исходника

```
Set `count` bits at `bitmap_idx` to 0 atomically
Returns `true` if all `count` bits were 1 previously.
```

<a id="sym-2088361"></a>

## _mi_bitmap_claim

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 81 · prototype

```
bool _mi_bitmap_claim(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx,bool * any_zero)
```

Комментарий исходника

```
Set `count` bits at `bitmap_idx` to 1 atomically
Returns `true` if all `count` bits were 0 previously. `any_zero` is `true` if there was at least one zero bit.
```

<a id="sym-2088362"></a>

## _mi_bitmap_is_claimed

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 83 · prototype

```
bool _mi_bitmap_is_claimed(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088363"></a>

## _mi_bitmap_is_any_claimed

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 84 · prototype

```
bool _mi_bitmap_is_any_claimed(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088364"></a>

## _mi_bitmap_try_find_from_claim_across

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 94 · prototype

```
bool _mi_bitmap_try_find_from_claim_across(mi_bitmap_t bitmap,const size_t bitmap_fields,const size_t start_field_idx,const size_t count,mi_bitmap_index_t * bitmap_idx)
```

Комментарий исходника

```
Find `count` bits of zeros and set them to 1 atomically; returns `true` on success.
Starts at idx, and wraps around to search in all `bitmap_fields` fields.
```

<a id="sym-2088365"></a>

## _mi_bitmap_unclaim_across

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 98 · prototype

```
bool _mi_bitmap_unclaim_across(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Комментарий исходника

```
Set `count` bits at `bitmap_idx` to 0 atomically
Returns `true` if all `count` bits were 1 previously.
```

<a id="sym-2088366"></a>

## _mi_bitmap_claim_across

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 102 · prototype

```
bool _mi_bitmap_claim_across(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx,bool * pany_zero)
```

Комментарий исходника

```
Set `count` bits at `bitmap_idx` to 1 atomically
Returns `true` if all `count` bits were 0 previously. `any_zero` is `true` if there was at least one zero bit.
```

<a id="sym-2088367"></a>

## _mi_bitmap_is_claimed_across

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 104 · prototype

```
bool _mi_bitmap_is_claimed_across(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088368"></a>

## _mi_bitmap_is_any_claimed_across

Source/ThirdParty/mimalloc/2.0.0/src/bitmap.h, строка 105 · prototype

```
bool _mi_bitmap_is_any_claimed_across(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088369"></a>

## operator delete

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 34 · function

```
void operator delete(void * p)
```

Передаёт управление mi_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает mi_free(p)
```

<a id="sym-2088370"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 35 · function

```
void operator delete[](void * p)
```

Передаёт управление mi_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает mi_free(p)
```

<a id="sym-2088371"></a>

## operator delete

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 37 · function

```
void operator delete(void * p,const std::nothrow_t &)
```

Передаёт управление mi_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает mi_free(p)
```

<a id="sym-2088372"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 38 · function

```
void operator delete[](void * p,const std::nothrow_t &)
```

Передаёт управление mi_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает mi_free(p)
```

<a id="sym-2088373"></a>

## mi_decl_new

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 40 · function

```
mi_decl_new(n)
```

Возвращает результат mi_new с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–40

```
40 Возвращает mi_new(n)
```

<a id="sym-2088374"></a>

## mi_decl_new

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 41 · function

```
mi_decl_new(n)
```

Возвращает результат mi_new с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает mi_new(n)
```

<a id="sym-2088375"></a>

## mi_decl_new_nothrow

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 43 · function

```
mi_decl_new_nothrow(n)
```

Границы Ctags · строки 43–43

```
43 Операция — (void)(tag)
43 Возвращает mi_new_nothrow(n)
```

<a id="sym-2088376"></a>

## mi_decl_new_nothrow

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 44 · function

```
mi_decl_new_nothrow(n)
```

Границы Ctags · строки 44–44

```
44 Операция — (void)(tag)
44 Возвращает mi_new_nothrow(n)
```

<a id="sym-2088377"></a>

## operator delete

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 47 · function

```
void operator delete(void * p,std::size_t n)
```

Передаёт управление mi_free_size с аргументами p,n. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает mi_free_size(p,n)
```

<a id="sym-2088378"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 48 · function

```
void operator delete[](void * p,std::size_t n)
```

Передаёт управление mi_free_size с аргументами p,n. Сам вызов записан как отдельная инструкция.

AST · строки 48–48

```
48 Вызывает mi_free_size(p,n)
```

<a id="sym-2088379"></a>

## operator delete

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 52 · function

```
void operator delete(void * p,std::align_val_t al)
```

AST · строки 52–52

```
52 Вызывает mi_free_aligned(p, static_cast<size_t>(al))
```

<a id="sym-2088380"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 53 · function

```
void operator delete[](void * p,std::align_val_t al)
```

AST · строки 53–53

```
53 Вызывает mi_free_aligned(p, static_cast<size_t>(al))
```

<a id="sym-2088381"></a>

## operator delete

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 54 · function

```
void operator delete(void * p,std::size_t n,std::align_val_t al)
```

AST · строки 54–54

```
54 Вызывает mi_free_size_aligned(p, n, static_cast<size_t>(al))
```

<a id="sym-2088382"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 55 · function

```
void operator delete[](void * p,std::size_t n,std::align_val_t al)
```

AST · строки 55–55

```
55 Вызывает mi_free_size_aligned(p, n, static_cast<size_t>(al))
```

<a id="sym-2088383"></a>

## operator delete

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 56 · function

```
void operator delete(void * p,std::align_val_t al,const std::nothrow_t &)
```

AST · строки 56–56

```
56 Вызывает mi_free_aligned(p, static_cast<size_t>(al))
```

<a id="sym-2088384"></a>

## operator delete[]

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 57 · function

```
void operator delete[](void * p,std::align_val_t al,const std::nothrow_t &)
```

AST · строки 57–57

```
57 Вызывает mi_free_aligned(p, static_cast<size_t>(al))
```

<a id="sym-2088385"></a>

## operator new

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 59 · function

```
void * operator new(std::size_t n,std::align_val_t al)
```

AST · строки 59–59

```
59 Возвращает mi_new_aligned(n, static_cast<size_t>(al))
```

<a id="sym-2088386"></a>

## operator new[]

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 60 · function

```
void * operator new[](std::size_t n,std::align_val_t al)
```

AST · строки 60–60

```
60 Возвращает mi_new_aligned(n, static_cast<size_t>(al))
```

<a id="sym-2088387"></a>

## operator new

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 61 · function

```
void * operator new(std::size_t n,std::align_val_t al,const std::nothrow_t &)
```

AST · строки 61–61

```
61 Возвращает mi_new_aligned_nothrow(n, static_cast<size_t>(al))
```

<a id="sym-2088388"></a>

## operator new[]

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc-new-delete.h, строка 62 · function

```
void * operator new[](std::size_t n,std::align_val_t al,const std::nothrow_t &)
```

AST · строки 62–62

```
62 Возвращает mi_new_aligned_nothrow(n, static_cast<size_t>(al))
```

<a id="sym-2088389"></a>

## mi_malloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 110 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_malloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088390"></a>

## mi_calloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 111 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_calloc(size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088391"></a>

## mi_realloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 112 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_realloc(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088392"></a>

## mi_expand

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 113 · prototype

```
mi_decl_export void * mi_expand(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088393"></a>

## mi_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 115 · prototype

```
mi_decl_export void mi_free(void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 25](symbols-2089.md#sym-2088193) · [строка 26](symbols-2089.md#sym-2088194) · [строка 34](symbols-2089.md#sym-2088369) · [строка 35](symbols-2089.md#sym-2088370)

<a id="sym-2088394"></a>

## mi_strdup

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 116 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_strdup(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088395"></a>

## mi_strndup

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 117 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_strndup(const char * s,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088396"></a>

## mi_realpath

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 118 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_realpath(const char * fname,char * resolved_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088397"></a>

## mi_malloc_small

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 126 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_malloc_small(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088398"></a>

## mi_zalloc_small

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 127 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_zalloc_small(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088399"></a>

## mi_zalloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 128 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_zalloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088400"></a>

## mi_mallocn

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 130 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_mallocn(size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088401"></a>

## mi_reallocn

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 131 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_reallocn(void * p,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088402"></a>

## mi_reallocf

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 132 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_reallocf(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088403"></a>

## mi_usable_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 134 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_usable_size(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088404"></a>

## mi_good_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 135 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_good_size(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088405"></a>

## mi_register_deferred_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 143 · prototype

```
mi_decl_export void mi_register_deferred_free(mi_deferred_free_fun * deferred_free,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088406"></a>

## mi_register_output

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 146 · prototype

```
mi_decl_export void mi_register_output(mi_output_fun * out,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088407"></a>

## mi_register_error

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 149 · prototype

```
mi_decl_export void mi_register_error(mi_error_fun * fun,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088408"></a>

## mi_collect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 151 · prototype

```
mi_decl_export void mi_collect(bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088409"></a>

## mi_version

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 152 · prototype

```
mi_decl_export int mi_version(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088410"></a>

## mi_stats_reset

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 153 · prototype

```
mi_decl_export void mi_stats_reset(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088411"></a>

## mi_stats_merge

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 154 · prototype

```
mi_decl_export void mi_stats_merge(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088412"></a>

## mi_stats_print

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 155 · prototype

```
mi_decl_export void mi_stats_print(void * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088413"></a>

## mi_stats_print_out

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 156 · prototype

```
mi_decl_export void mi_stats_print_out(mi_output_fun * out,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088414"></a>

## mi_process_init

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 158 · prototype

```
mi_decl_export void mi_process_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088415"></a>

## mi_thread_init

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 159 · prototype

```
mi_decl_export void mi_thread_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088416"></a>

## mi_thread_done

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 160 · prototype

```
mi_decl_export void mi_thread_done(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088417"></a>

## mi_thread_stats_print_out

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 161 · prototype

```
mi_decl_export void mi_thread_stats_print_out(mi_output_fun * out,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088418"></a>

## mi_process_info

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 163 · prototype

```
mi_decl_export void mi_process_info(size_t * elapsed_msecs,size_t * user_msecs,size_t * system_msecs,size_t * current_rss,size_t * peak_rss,size_t * current_commit,size_t * peak_commit,size_t * page_faults)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088419"></a>

## mi_malloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 173 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_malloc_aligned(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088420"></a>

## mi_malloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 174 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_malloc_aligned_at(size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088421"></a>

## mi_zalloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 175 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_zalloc_aligned(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088422"></a>

## mi_zalloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 176 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_zalloc_aligned_at(size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088423"></a>

## mi_calloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 177 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_calloc_aligned(size_t count,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088424"></a>

## mi_calloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 178 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_calloc_aligned_at(size_t count,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088425"></a>

## mi_realloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 179 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_realloc_aligned(void * p,size_t newsize,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088426"></a>

## mi_realloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 180 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_realloc_aligned_at(void * p,size_t newsize,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088427"></a>

## mi_heap_new

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 190 · prototype

```
mi_decl_nodiscard mi_decl_export mi_heap_t * mi_heap_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088428"></a>

## mi_heap_delete

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 191 · prototype

```
mi_decl_export void mi_heap_delete(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088429"></a>

## mi_heap_destroy

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 192 · prototype

```
mi_decl_export void mi_heap_destroy(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088430"></a>

## mi_heap_set_default

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 193 · prototype

```
mi_decl_export mi_heap_t * mi_heap_set_default(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088431"></a>

## mi_heap_get_default

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 194 · prototype

```
mi_decl_export mi_heap_t * mi_heap_get_default(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088432"></a>

## mi_heap_get_backing

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 195 · prototype

```
mi_decl_export mi_heap_t * mi_heap_get_backing(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088433"></a>

## mi_heap_collect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 196 · prototype

```
mi_decl_export void mi_heap_collect(mi_heap_t * heap,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088434"></a>

## mi_heap_malloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 198 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_malloc(mi_heap_t * heap,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088435"></a>

## mi_heap_zalloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 199 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_zalloc(mi_heap_t * heap,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088436"></a>

## mi_heap_calloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 200 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_calloc(mi_heap_t * heap,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088437"></a>

## mi_heap_mallocn

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 201 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_mallocn(mi_heap_t * heap,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088438"></a>

## mi_heap_malloc_small

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 202 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_malloc_small(mi_heap_t * heap,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088439"></a>

## mi_heap_realloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 204 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_realloc(mi_heap_t * heap,void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088440"></a>

## mi_heap_reallocn

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 205 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_reallocn(mi_heap_t * heap,void * p,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088441"></a>

## mi_heap_reallocf

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 206 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_reallocf(mi_heap_t * heap,void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088442"></a>

## mi_heap_strdup

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 208 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_heap_strdup(mi_heap_t * heap,const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088443"></a>

## mi_heap_strndup

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 209 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_heap_strndup(mi_heap_t * heap,const char * s,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088444"></a>

## mi_heap_realpath

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 210 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict char * mi_heap_realpath(mi_heap_t * heap,const char * fname,char * resolved_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088445"></a>

## mi_heap_malloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 212 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_malloc_aligned(mi_heap_t * heap,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088446"></a>

## mi_heap_malloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 213 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_malloc_aligned_at(mi_heap_t * heap,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088447"></a>

## mi_heap_zalloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 214 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_zalloc_aligned(mi_heap_t * heap,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088448"></a>

## mi_heap_zalloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 215 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_zalloc_aligned_at(mi_heap_t * heap,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088449"></a>

## mi_heap_calloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 216 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_calloc_aligned(mi_heap_t * heap,size_t count,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088450"></a>

## mi_heap_calloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 217 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_calloc_aligned_at(mi_heap_t * heap,size_t count,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088451"></a>

## mi_heap_realloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 218 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_realloc_aligned(mi_heap_t * heap,void * p,size_t newsize,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088452"></a>

## mi_heap_realloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 219 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_realloc_aligned_at(mi_heap_t * heap,void * p,size_t newsize,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088453"></a>

## mi_rezalloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 229 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_rezalloc(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088454"></a>

## mi_recalloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 230 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_recalloc(void * p,size_t newcount,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088455"></a>

## mi_rezalloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 232 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_rezalloc_aligned(void * p,size_t newsize,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088456"></a>

## mi_rezalloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 233 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_rezalloc_aligned_at(void * p,size_t newsize,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088457"></a>

## mi_recalloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 234 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_recalloc_aligned(void * p,size_t newcount,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088458"></a>

## mi_recalloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 235 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_recalloc_aligned_at(void * p,size_t newcount,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088459"></a>

## mi_heap_rezalloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 237 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_rezalloc(mi_heap_t * heap,void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088460"></a>

## mi_heap_recalloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 238 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_recalloc(mi_heap_t * heap,void * p,size_t newcount,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088461"></a>

## mi_heap_rezalloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 240 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_rezalloc_aligned(mi_heap_t * heap,void * p,size_t newsize,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088462"></a>

## mi_heap_rezalloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 241 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_rezalloc_aligned_at(mi_heap_t * heap,void * p,size_t newsize,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088463"></a>

## mi_heap_recalloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 242 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_recalloc_aligned(mi_heap_t * heap,void * p,size_t newcount,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088464"></a>

## mi_heap_recalloc_aligned_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 243 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_heap_recalloc_aligned_at(mi_heap_t * heap,void * p,size_t newcount,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088465"></a>

## mi_heap_contains_block

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 250 · prototype

```
mi_decl_export bool mi_heap_contains_block(mi_heap_t * heap,const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088466"></a>

## mi_heap_check_owned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 251 · prototype

```
mi_decl_export bool mi_heap_check_owned(mi_heap_t * heap,const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088467"></a>

## mi_check_owned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 252 · prototype

```
mi_decl_export bool mi_check_owned(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088468"></a>

## mi_heap_visit_blocks

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 266 · prototype

```
mi_decl_export bool mi_heap_visit_blocks(const mi_heap_t * heap,bool visit_all_blocks,mi_block_visit_fun * visitor,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088469"></a>

## mi_is_in_heap_region

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 269 · prototype

```
mi_decl_nodiscard mi_decl_export bool mi_is_in_heap_region(const void * p)
```

Комментарий исходника

```
Experimental
```

<a id="sym-2088470"></a>

## mi_is_redirected

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 270 · prototype

```
mi_decl_nodiscard mi_decl_export bool mi_is_redirected(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088471"></a>

## mi_reserve_huge_os_pages_interleave

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 272 · prototype

```
mi_decl_export int mi_reserve_huge_os_pages_interleave(size_t pages,size_t numa_nodes,size_t timeout_msecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088472"></a>

## mi_reserve_huge_os_pages_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 273 · prototype

```
mi_decl_export int mi_reserve_huge_os_pages_at(size_t pages,int numa_node,size_t timeout_msecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088473"></a>

## mi_reserve_os_memory

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 275 · prototype

```
mi_decl_export int mi_reserve_os_memory(size_t size,bool commit,bool allow_large)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088474"></a>

## mi_manage_os_memory

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 276 · prototype

```
mi_decl_export bool mi_manage_os_memory(void * start,size_t size,bool is_committed,bool is_large,bool is_zero,int numa_node)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088475"></a>

## mi_debug_show_arenas

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 278 · prototype

```
mi_decl_export void mi_debug_show_arenas(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088476"></a>

## mi_arena_area

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 282 · prototype

```
mi_decl_export void * mi_arena_area(mi_arena_id_t arena_id,size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088477"></a>

## mi_reserve_huge_os_pages_at_ex

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 283 · prototype

```
mi_decl_export int mi_reserve_huge_os_pages_at_ex(size_t pages,int numa_node,size_t timeout_msecs,bool exclusive,mi_arena_id_t * arena_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088478"></a>

## mi_reserve_os_memory_ex

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 284 · prototype

```
mi_decl_export int mi_reserve_os_memory_ex(size_t size,bool commit,bool allow_large,bool exclusive,mi_arena_id_t * arena_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088479"></a>

## mi_manage_os_memory_ex

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 285 · prototype

```
mi_decl_export bool mi_manage_os_memory_ex(void * start,size_t size,bool is_committed,bool is_large,bool is_zero,int numa_node,bool exclusive,mi_arena_id_t * arena_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088480"></a>

## mi_heap_new_in_arena

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 289 · prototype

```
mi_decl_nodiscard mi_decl_export mi_heap_t * mi_heap_new_in_arena(mi_arena_id_t arena_id)
```

Комментарий исходника

```
Create a heap that only allocates in the specified arena
```

<a id="sym-2088481"></a>

## mi_reserve_huge_os_pages

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 293 · prototype

```
mi_decl_export int mi_reserve_huge_os_pages(size_t pages,double max_secs,size_t * pages_reserved)
```

Комментарий исходника

```
deprecated
```

<a id="sym-2088482"></a>

## mi_option_is_enabled

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 358 · prototype

```
mi_decl_nodiscard mi_decl_export bool mi_option_is_enabled(mi_option_t option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088483"></a>

## mi_option_enable

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 359 · prototype

```
mi_decl_export void mi_option_enable(mi_option_t option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088484"></a>

## mi_option_disable

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 360 · prototype

```
mi_decl_export void mi_option_disable(mi_option_t option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088485"></a>

## mi_option_set_enabled

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 361 · prototype

```
mi_decl_export void mi_option_set_enabled(mi_option_t option,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088486"></a>

## mi_option_set_enabled_default

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 362 · prototype

```
mi_decl_export void mi_option_set_enabled_default(mi_option_t option,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088487"></a>

## mi_option_get

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 364 · prototype

```
mi_decl_nodiscard mi_decl_export long mi_option_get(mi_option_t option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088488"></a>

## mi_option_get_clamp

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 365 · prototype

```
mi_decl_nodiscard mi_decl_export long mi_option_get_clamp(mi_option_t option,long min,long max)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088489"></a>

## mi_option_get_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 366 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_option_get_size(mi_option_t option)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088490"></a>

## mi_option_set

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 367 · prototype

```
mi_decl_export void mi_option_set(mi_option_t option,long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088491"></a>

## mi_option_set_default

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 368 · prototype

```
mi_decl_export void mi_option_set_default(mi_option_t option,long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088492"></a>

## mi_ext_set_os_tracking

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 396 · prototype

```
mi_decl_export void mi_ext_set_os_tracking(const mi_ext_os_tracking_t * tracking)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088493"></a>

## mi_cfree

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 406 · prototype

```
mi_decl_export void mi_cfree(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088494"></a>

## mi__expand

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 407 · prototype

```
mi_decl_export void * mi__expand(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088495"></a>

## mi_malloc_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 408 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_malloc_size(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088496"></a>

## mi_malloc_good_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 409 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_malloc_good_size(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088497"></a>

## mi_malloc_usable_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 410 · prototype

```
mi_decl_nodiscard mi_decl_export size_t mi_malloc_usable_size(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088498"></a>

## mi_posix_memalign

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 412 · prototype

```
mi_decl_export int mi_posix_memalign(void ** p,size_t alignment,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088499"></a>

## mi_memalign

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 413 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_memalign(size_t alignment,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088500"></a>

## mi_valloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 414 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_valloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088501"></a>

## mi_pvalloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 415 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_pvalloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088502"></a>

## mi_aligned_alloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 416 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_aligned_alloc(size_t alignment,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088503"></a>

## mi_reallocarray

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 418 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_reallocarray(void * p,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088504"></a>

## mi_reallocarr

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 419 · prototype

```
mi_decl_nodiscard mi_decl_export int mi_reallocarr(void * p,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088505"></a>

## mi_aligned_recalloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 420 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_aligned_recalloc(void * p,size_t newcount,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088506"></a>

## mi_aligned_offset_recalloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 421 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_aligned_offset_recalloc(void * p,size_t newcount,size_t size,size_t alignment,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088507"></a>

## mi_wcsdup

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 423 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict unsigned short * mi_wcsdup(const unsigned short * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088508"></a>

## mi_mbsdup

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 424 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict unsigned char * mi_mbsdup(const unsigned char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088509"></a>

## mi_dupenv_s

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 425 · prototype

```
mi_decl_export int mi_dupenv_s(char ** buf,size_t * size,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088510"></a>

## mi_wdupenv_s

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 426 · prototype

```
mi_decl_export int mi_wdupenv_s(unsigned short ** buf,size_t * size,const unsigned short * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088511"></a>

## mi_free_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 428 · prototype

```
mi_decl_export void mi_free_size(void * p,size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-2089.md#sym-2088199) · [строка 36](symbols-2089.md#sym-2088200) · [строка 47](symbols-2089.md#sym-2088377) · [строка 48](symbols-2089.md#sym-2088378)

<a id="sym-2088512"></a>

## mi_free_size_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 429 · prototype

```
mi_decl_export void mi_free_size_aligned(void * p,size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-2089.md#sym-2088203) · [строка 43](symbols-2089.md#sym-2088204) · [строка 54](symbols-2089.md#sym-2088381) · [строка 55](symbols-2089.md#sym-2088382)

<a id="sym-2088513"></a>

## mi_free_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 430 · prototype

```
mi_decl_export void mi_free_aligned(void * p,size_t alignment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 40](symbols-2089.md#sym-2088201) · [строка 41](symbols-2089.md#sym-2088202) · [строка 52](symbols-2089.md#sym-2088379) · [строка 53](symbols-2089.md#sym-2088380)

<a id="sym-2088514"></a>

## mi_new

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 434 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new(size_t size)
```

Комментарий исходника

```
The `mi_new` wrappers implement C++ semantics on out-of-memory instead of directly returning `NULL`.
(and call `std::get_new_handler` and potentially raise a `std::bad_alloc` exception).
```

<a id="sym-2088515"></a>

## mi_new_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 435 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new_aligned(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 45](symbols-2089.md#sym-2088205) · [строка 46](symbols-2089.md#sym-2088206) · [строка 59](symbols-2089.md#sym-2088385) · [строка 60](symbols-2089.md#sym-2088386)

<a id="sym-2088516"></a>

## mi_new_nothrow

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 436 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new_nothrow(size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 31](symbols-2089.md#sym-2088197) · [строка 32](symbols-2089.md#sym-2088198) · [строка 43](symbols-2089.md#sym-2088375) · [строка 44](symbols-2089.md#sym-2088376)

<a id="sym-2088517"></a>

## mi_new_aligned_nothrow

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 437 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new_aligned_nothrow(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 47](symbols-2089.md#sym-2088207) · [строка 48](symbols-2089.md#sym-2088208) · [строка 61](symbols-2089.md#sym-2088387) · [строка 62](symbols-2089.md#sym-2088388)

<a id="sym-2088518"></a>

## mi_new_n

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 438 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_new_n(size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088519"></a>

## mi_new_realloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 439 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_new_realloc(void * p,size_t newsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088520"></a>

## mi_new_reallocn

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 440 · prototype

```
mi_decl_nodiscard mi_decl_export void * mi_new_reallocn(void * p,size_t newcount,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088521"></a>

## mi_heap_alloc_new

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 442 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_alloc_new(mi_heap_t * heap,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088522"></a>

## mi_heap_alloc_new_n

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 443 · prototype

```
mi_decl_nodiscard mi_decl_export mi_decl_restrict void * mi_heap_alloc_new_n(mi_heap_t * heap,size_t count,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088523"></a>

## _mi_stl_allocator_common::construct

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 475 · function

```
void _mi_stl_allocator_common::construct(U * p,Args &&...args)
```

AST · строки 475–475

```
475 Операция — ::new(p) U(std::forward<Args>(args)...)
```

<a id="sym-2088524"></a>

## _mi_stl_allocator_common::destroy

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 476 · function

```
void _mi_stl_allocator_common::destroy(U * p)
```

Границы Ctags · строки 476–476

```
476 Вызывает p->~U()
```

<a id="sym-2088525"></a>

## _mi_stl_allocator_common::construct

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 478 · function

```
void _mi_stl_allocator_common::construct(pointer p,value_type const & val)
```

AST · строки 478–478

```
478 Операция — ::new(p) value_type(val)
```

<a id="sym-2088526"></a>

## _mi_stl_allocator_common::destroy

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 479 · function

```
void _mi_stl_allocator_common::destroy(pointer p)
```

AST · строки 479–479

```
479 Вызывает p->~value_type()
```

<a id="sym-2088527"></a>

## _mi_stl_allocator_common::max_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 482 · function

```
size_type _mi_stl_allocator_common::max_size() const
```

AST · строки 482–482

```
482 Возвращает (PTRDIFF_MAX/sizeof(value_type))
```

<a id="sym-2088528"></a>

## _mi_stl_allocator_common::address

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 483 · function

```
pointer _mi_stl_allocator_common::address(reference x) const
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 483–483

```
483 Возвращает &x
```

<a id="sym-2088529"></a>

## _mi_stl_allocator_common::address

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 484 · function

```
const_pointer _mi_stl_allocator_common::address(const_reference x) const
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 484–484

```
484 Возвращает &x
```

<a id="sym-2088530"></a>

## mi_stl_allocator::mi_stl_allocator

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 493 · prototype

```
mi_stl_allocator::mi_stl_allocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2088531"></a>

## mi_stl_allocator::mi_stl_allocator

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 494 · prototype

```
mi_stl_allocator::mi_stl_allocator(const mi_stl_allocator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088532"></a>

## mi_stl_allocator::mi_stl_allocator

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 495 · function

```
mi_stl_allocator::mi_stl_allocator(const mi_stl_allocator<U> &)
```

AST · строки 495–495

```
495 Пустое тело функции.
```

<a id="sym-2088533"></a>

## mi_stl_allocator::select_on_container_copy_construction

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 496 · function

```
mi_stl_allocator mi_stl_allocator::select_on_container_copy_construction() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 496–496

```
496 Возвращает *this
```

<a id="sym-2088534"></a>

## mi_stl_allocator::deallocate

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 497 · function

```
void mi_stl_allocator::deallocate(T * p,size_type)
```

Передаёт управление mi_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 497–497

```
497 Вызывает mi_free(p)
```

<a id="sym-2088535"></a>

## mi_stl_allocator::allocate

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 500 · function

```
mi_decl_nodiscard T * mi_stl_allocator::allocate(size_type count)
```

AST · строки 500–500

```
500 Возвращает static_cast<T*>(mi_new_n(count, sizeof(T)))
```

<a id="sym-2088536"></a>

## mi_stl_allocator::allocate

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 501 · function

```
mi_decl_nodiscard T * mi_stl_allocator::allocate(size_type count,const void *)
```

Возвращает результат allocate с аргументами count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает allocate(count)
```

<a id="sym-2088537"></a>

## mi_stl_allocator::allocate

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 503 · function

```
mi_decl_nodiscard pointer mi_stl_allocator::allocate(size_type count,const void * =0)
```

AST · строки 503–503

```
503 Возвращает static_cast<pointer>(mi_new_n(count, sizeof(value_type)))
```

<a id="sym-2088538"></a>

## operator ==

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 511 · function

```
bool operator ==(const mi_stl_allocator<T1> &,const mi_stl_allocator<T2> &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 511–511

```
511 Возвращает true
```

<a id="sym-2088539"></a>

## operator !=

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 512 · function

```
bool operator !=(const mi_stl_allocator<T1> &,const mi_stl_allocator<T2> &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 512–512

```
512 Возвращает false
```

<a id="sym-2088540"></a>

## _mi_heap_stl_allocator_common::_mi_heap_stl_allocator_common

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 526 · function

```
_mi_heap_stl_allocator_common::_mi_heap_stl_allocator_common(mi_heap_t * hp)
```

AST · строки 526–526

```
526 Инициализирует — : heap(hp)
526 Пустое тело функции.
```

<a id="sym-2088541"></a>

## _mi_heap_stl_allocator_common::allocate

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 529 · function

```
mi_decl_nodiscard T * _mi_heap_stl_allocator_common::allocate(size_type count)
```

AST · строки 529–529

```
529 Возвращает static_cast<T*>(mi_heap_alloc_new_n(this->heap.get(), count, sizeof(T)))
```

<a id="sym-2088542"></a>

## _mi_heap_stl_allocator_common::allocate

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 530 · function

```
mi_decl_nodiscard T * _mi_heap_stl_allocator_common::allocate(size_type count,const void *)
```

Возвращает результат allocate с аргументами count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–530

```
530 Возвращает allocate(count)
```

<a id="sym-2088543"></a>

## _mi_heap_stl_allocator_common::allocate

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 532 · function

```
mi_decl_nodiscard pointer _mi_heap_stl_allocator_common::allocate(size_type count,const void * =0)
```

AST · строки 532–532

```
532 Возвращает static_cast<pointer>(mi_heap_alloc_new_n(this->heap.get(), count, sizeof(value_type)))
```

<a id="sym-2088544"></a>

## _mi_heap_stl_allocator_common::collect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 539 · function

```
void _mi_heap_stl_allocator_common::collect(bool force)
```

AST · строки 539–539

```
539 Вызывает mi_heap_collect(this->heap.get(), force)
```

<a id="sym-2088545"></a>

## _mi_heap_stl_allocator_common::is_equal

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 540 · function

```
bool _mi_heap_stl_allocator_common::is_equal(const _mi_heap_stl_allocator_common<U,_mi_destroy> & x) const
```

AST · строки 540–540

```
540 Возвращает (this->heap == x.heap)
```

<a id="sym-2088546"></a>

## _mi_heap_stl_allocator_common::_mi_heap_stl_allocator_common

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 546 · function

```
_mi_heap_stl_allocator_common::_mi_heap_stl_allocator_common()
```

AST · строки 546–549

```
547 Объявляет — mi_heap_t* hp = mi_heap_new();
548 Вызывает this->heap.reset(hp, (_mi_destroy ? &heap_destroy : &heap_delete))
```

<a id="sym-2088547"></a>

## _mi_heap_stl_allocator_common::_mi_heap_stl_allocator_common

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 550 · function

```
_mi_heap_stl_allocator_common::_mi_heap_stl_allocator_common(const _mi_heap_stl_allocator_common & x)
```

AST · строки 550–550

```
550 Инициализирует — : heap(x.heap)
550 Пустое тело функции.
```

<a id="sym-2088548"></a>

## _mi_heap_stl_allocator_common::_mi_heap_stl_allocator_common

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 551 · function

```
_mi_heap_stl_allocator_common::_mi_heap_stl_allocator_common(const _mi_heap_stl_allocator_common<U,_mi_destroy> & x)
```

AST · строки 551–551

```
551 Инициализирует — : heap(x.heap)
551 Пустое тело функции.
```

<a id="sym-2088549"></a>

## _mi_heap_stl_allocator_common::heap_delete

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 554 · function

```
void _mi_heap_stl_allocator_common::heap_delete(mi_heap_t * hp)
```

AST · строки 554–554

```
554 Если (hp != NULL)
554   Вызывает mi_heap_delete(hp)
```

<a id="sym-2088550"></a>

## _mi_heap_stl_allocator_common::heap_destroy

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 555 · function

```
void _mi_heap_stl_allocator_common::heap_destroy(mi_heap_t * hp)
```

AST · строки 555–555

```
555 Если (hp != NULL)
555   Вызывает mi_heap_destroy(hp)
```

<a id="sym-2088551"></a>

## mi_heap_stl_allocator::mi_heap_stl_allocator

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 561 · function

```
mi_heap_stl_allocator::mi_heap_stl_allocator()
```

AST · строки 561–561

```
561 Инициализирует — : _mi_heap_stl_allocator_common<T, false>()
561 Пустое тело функции.
```

<a id="sym-2088552"></a>

## mi_heap_stl_allocator::mi_heap_stl_allocator

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 562 · function

```
mi_heap_stl_allocator::mi_heap_stl_allocator(mi_heap_t * hp)
```

AST · строки 562–562

```
562 Инициализирует — : _mi_heap_stl_allocator_common<T, false>(hp)
562 Пустое тело функции.
```

<a id="sym-2088553"></a>

## mi_heap_stl_allocator::mi_heap_stl_allocator

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 563 · function

```
mi_heap_stl_allocator::mi_heap_stl_allocator(const mi_heap_stl_allocator<U> & x)
```

AST · строки 563–563

```
563 Инициализирует — : _mi_heap_stl_allocator_common<T, false>(x)
563 Пустое тело функции.
```

<a id="sym-2088554"></a>

## mi_heap_stl_allocator::select_on_container_copy_construction

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 565 · function

```
mi_heap_stl_allocator mi_heap_stl_allocator::select_on_container_copy_construction() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 565–565

```
565 Возвращает *this
```

<a id="sym-2088555"></a>

## mi_heap_stl_allocator::deallocate

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 566 · function

```
void mi_heap_stl_allocator::deallocate(T * p,size_type)
```

Передаёт управление mi_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 566–566

```
566 Вызывает mi_free(p)
```

<a id="sym-2088556"></a>

## operator ==

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 570 · function

```
bool operator ==(const mi_heap_stl_allocator<T1> & x,const mi_heap_stl_allocator<T2> & y)
```

AST · строки 570–570

```
570 Возвращает (x.is_equal(y))
```

<a id="sym-2088557"></a>

## operator !=

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 571 · function

```
bool operator !=(const mi_heap_stl_allocator<T1> & x,const mi_heap_stl_allocator<T2> & y)
```

AST · строки 571–571

```
571 Возвращает (!x.is_equal(y))
```

<a id="sym-2088558"></a>

## mi_heap_destroy_stl_allocator::mi_heap_destroy_stl_allocator

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 578 · function

```
mi_heap_destroy_stl_allocator::mi_heap_destroy_stl_allocator()
```

AST · строки 578–578

```
578 Инициализирует — : _mi_heap_stl_allocator_common<T, true>()
578 Пустое тело функции.
```

<a id="sym-2088559"></a>

## mi_heap_destroy_stl_allocator::mi_heap_destroy_stl_allocator

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 579 · function

```
mi_heap_destroy_stl_allocator::mi_heap_destroy_stl_allocator(mi_heap_t * hp)
```

AST · строки 579–579

```
579 Инициализирует — : _mi_heap_stl_allocator_common<T, true>(hp)
579 Пустое тело функции.
```

<a id="sym-2088560"></a>

## mi_heap_destroy_stl_allocator::mi_heap_destroy_stl_allocator

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 580 · function

```
mi_heap_destroy_stl_allocator::mi_heap_destroy_stl_allocator(const mi_heap_destroy_stl_allocator<U> & x)
```

AST · строки 580–580

```
580 Инициализирует — : _mi_heap_stl_allocator_common<T, true>(x)
580 Пустое тело функции.
```

<a id="sym-2088561"></a>

## mi_heap_destroy_stl_allocator::select_on_container_copy_construction

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 582 · function

```
mi_heap_destroy_stl_allocator mi_heap_destroy_stl_allocator::select_on_container_copy_construction() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 582–582

```
582 Возвращает *this
```

<a id="sym-2088562"></a>

## mi_heap_destroy_stl_allocator::deallocate

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 583 · function

```
void mi_heap_destroy_stl_allocator::deallocate(T *,size_type)
```

AST · строки 583–583

```
583 Пустое тело функции.
```

<a id="sym-2088563"></a>

## operator ==

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 587 · function

```
bool operator ==(const mi_heap_destroy_stl_allocator<T1> & x,const mi_heap_destroy_stl_allocator<T2> & y)
```

AST · строки 587–587

```
587 Возвращает (x.is_equal(y))
```

<a id="sym-2088564"></a>

## operator !=

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc.h, строка 588 · function

```
bool operator !=(const mi_heap_destroy_stl_allocator<T1> & x,const mi_heap_destroy_stl_allocator<T2> & y)
```

AST · строки 588–588

```
588 Возвращает (!x.is_equal(y))
```

<a id="sym-2088565"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 79 · prototype

```
void mi_atomic_yield(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088566"></a>

## mi_atomic_addi

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 80 · prototype

```
intptr_t mi_atomic_addi(_Atomic (intptr_t)* p,intptr_t add)
```

[Разбор связанной реализации](symbols-2089.md#sym-2088586)

<a id="sym-2088567"></a>

## mi_atomic_subi

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 81 · prototype

```
intptr_t mi_atomic_subi(_Atomic (intptr_t)* p,intptr_t sub)
```

[Разбор связанной реализации](symbols-2089.md#sym-2088587)

<a id="sym-2088568"></a>

## mi_atomic_addi64_relaxed

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 111 · function

```
int64_t mi_atomic_addi64_relaxed(volatile int64_t * p,int64_t add)
```

AST с фрагментами · строки 111–113

```
112 Возвращает mi_atomic(fetch_add_explicit)((_Atomic(int64_t)*)p, add, mi_memory_order(relaxed))
```

<a id="sym-2088569"></a>

## mi_atomic_maxi64_relaxed

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 114 · function

```
void mi_atomic_maxi64_relaxed(volatile int64_t * p,int64_t x)
```

AST с фрагментами · строки 114–117

```
115 Объявляет — int64_t current = mi_atomic_load_relaxed((_Atomic(int64_t)*)p);
116 Цикл с условием — while (current < x && !mi_atomic_cas_weak_release((_Atomic(int64_t)*)p, &current, x))
116 Операция — ;
```

<a id="sym-2088570"></a>

## mi_atomic_fetch_add_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 152 · function

```
uintptr_t mi_atomic_fetch_add_explicit(_Atomic (uintptr_t)* p,uintptr_t add,mi_memory_order mo)
```

Границы Ctags · строки 152–155

```
153 Операция — (void)(mo)
154 Возвращает (uintptr_t)MI_64(_InterlockedExchangeAdd)((volatile msc_intptr_t*)p, (msc_intptr_t)add)
```

<a id="sym-2088571"></a>

## mi_atomic_fetch_sub_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 156 · function

```
uintptr_t mi_atomic_fetch_sub_explicit(_Atomic (uintptr_t)* p,uintptr_t sub,mi_memory_order mo)
```

Границы Ctags · строки 156–159

```
157 Операция — (void)(mo)
158 Возвращает (uintptr_t)MI_64(_InterlockedExchangeAdd)((volatile msc_intptr_t*)p, -((msc_intptr_t)sub))
```

<a id="sym-2088572"></a>

## mi_atomic_fetch_and_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 160 · function

```
uintptr_t mi_atomic_fetch_and_explicit(_Atomic (uintptr_t)* p,uintptr_t x,mi_memory_order mo)
```

Границы Ctags · строки 160–163

```
161 Операция — (void)(mo)
162 Возвращает (uintptr_t)MI_64(_InterlockedAnd)((volatile msc_intptr_t*)p, (msc_intptr_t)x)
```

<a id="sym-2088573"></a>

## mi_atomic_fetch_or_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 164 · function

```
uintptr_t mi_atomic_fetch_or_explicit(_Atomic (uintptr_t)* p,uintptr_t x,mi_memory_order mo)
```

Границы Ctags · строки 164–167

```
165 Операция — (void)(mo)
166 Возвращает (uintptr_t)MI_64(_InterlockedOr)((volatile msc_intptr_t*)p, (msc_intptr_t)x)
```

<a id="sym-2088574"></a>

## mi_atomic_compare_exchange_strong_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 168 · function

```
bool mi_atomic_compare_exchange_strong_explicit(_Atomic (uintptr_t)* p,uintptr_t * expected,uintptr_t desired,mi_memory_order mo1,mi_memory_order mo2)
```

Границы Ctags · строки 168–178

```
169 Операция — (void)(mo1)
169 Операция — (void)(mo2)
170 Объявляет — uintptr_t read = (uintptr_t)MI_64(_InterlockedCompareExchange)((volatile msc_intptr_t*)p, (msc_intptr_t)desired, (msc_intptr_t)(*expected));
171 Если (read == *expected)
172   Возвращает true
174 Иначе
175   Записывает в *expected значение read
176   Возвращает false
```

<a id="sym-2088575"></a>

## mi_atomic_compare_exchange_weak_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 179 · function

```
bool mi_atomic_compare_exchange_weak_explicit(_Atomic (uintptr_t)* p,uintptr_t * expected,uintptr_t desired,mi_memory_order mo1,mi_memory_order mo2)
```

Возвращает результат mi_atomic_compare_exchange_strong_explicit с аргументами p, expected, desired, mo1, mo2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 179–181

```
180 Возвращает mi_atomic_compare_exchange_strong_explicit(p, expected, desired, mo1, mo2)
```

<a id="sym-2088576"></a>

## mi_atomic_exchange_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 182 · function

```
uintptr_t mi_atomic_exchange_explicit(_Atomic (uintptr_t)* p,uintptr_t exchange,mi_memory_order mo)
```

Границы Ctags · строки 182–185

```
183 Операция — (void)(mo)
184 Возвращает (uintptr_t)MI_64(_InterlockedExchange)((volatile msc_intptr_t*)p, (msc_intptr_t)exchange)
```

<a id="sym-2088577"></a>

## mi_atomic_thread_fence

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 186 · function

```
void mi_atomic_thread_fence(mi_memory_order mo)
```

AST с фрагментами · строки 186–190

```
187 Операция — (void)(mo)
188 Фрагмент с неоднозначным синтаксисом — _Atomic(uintptr_t) x =
188 Операция — 0
189 Вызывает mi_atomic_exchange_explicit(&x, 1, mo)
```

<a id="sym-2088578"></a>

## mi_atomic_load_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 191 · function

```
uintptr_t mi_atomic_load_explicit(_Atomic (uintptr_t)const * p,mi_memory_order mo)
```

Границы Ctags · строки 191–202

```
192 Операция — (void)(mo)
193 Ветка препроцессора — #if defined(_M_IX86) || defined(_M_X64)
194   Возвращает *p
195   Ветка препроцессора — #else
196     Объявляет — uintptr_t x = *p;
197     Если (mo > mi_memory_order_relaxed)
198       Цикл с условием — while (!mi_atomic_compare_exchange_weak_explicit(p, &x, x, mo, mi_memory_order_relaxed))
198       Операция — ;
200     Возвращает x
```

<a id="sym-2088579"></a>

## mi_atomic_store_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 203 · function

```
void mi_atomic_store_explicit(_Atomic (uintptr_t)* p,uintptr_t x,mi_memory_order mo)
```

Границы Ctags · строки 203–210

```
204 Операция — (void)(mo)
205 Ветка препроцессора — #if defined(_M_IX86) || defined(_M_X64)
206   Записывает в *p значение x
207   Ветка препроцессора — #else
208     Вызывает mi_atomic_exchange_explicit(p, x, mo)
```

<a id="sym-2088580"></a>

## mi_atomic_loadi64_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 211 · function

```
int64_t mi_atomic_loadi64_explicit(_Atomic (int64_t)* p,mi_memory_order mo)
```

Границы Ctags · строки 211–223

```
212 Операция — (void)(mo)
213 Ветка препроцессора — #if defined(_M_X64)
214   Возвращает *p
215   Ветка препроцессора — #else
216     Объявляет — int64_t old = *p;
217     Объявляет — int64_t x = old;
218     Цикл с условием — while ((old = InterlockedCompareExchange64(p, x, old)) != x)
219       Записывает в x значение old
221     Возвращает x
```

<a id="sym-2088581"></a>

## mi_atomic_storei64_explicit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 224 · function

```
void mi_atomic_storei64_explicit(_Atomic (int64_t)* p,int64_t x,mi_memory_order mo)
```

Границы Ctags · строки 224–231

```
225 Операция — (void)(mo)
226 Ветка препроцессора — #if defined(x_M_IX86) || defined(_M_X64)
227   Записывает в *p значение x
228   Ветка препроцессора — #else
229     Вызывает InterlockedExchange64(p, x)
```

<a id="sym-2088582"></a>

## mi_atomic_addi64_relaxed

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 234 · function

```
int64_t mi_atomic_addi64_relaxed(volatile _Atomic (int64_t)* p,int64_t add)
```

Границы Ctags · строки 234–246

```
235 Ветка препроцессора — #ifdef _WIN64
236   Возвращает (int64_t)mi_atomic_addi((int64_t*)p, add)
237   Ветка препроцессора — #else
238     Объявляет — int64_t current;
239     Объявляет — int64_t sum;
240     Тело цикла — do
241       Записывает в current значение *p
242       Записывает в sum значение current + add
240     Условие продолжения — (_InterlockedCompareExchange64(p, sum, current) != current)
244     Возвращает current
```

<a id="sym-2088583"></a>

## mi_atomic_maxi64_relaxed

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 247 · function

```
void mi_atomic_maxi64_relaxed(volatile _Atomic (int64_t)* p,int64_t x)
```

Границы Ctags · строки 247–252

```
248 Объявляет — int64_t current;
249 Тело цикла — do
250   Записывает в current значение *p
249 Условие продолжения — (current < x && _InterlockedCompareExchange64(p, x, current) != current)
```

<a id="sym-2088584"></a>

## mi_atomic_addi64_acq_rel

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 254 · function

```
void mi_atomic_addi64_acq_rel(volatile _Atomic (int64_t *)p,int64_t i)
```

Передаёт управление mi_atomic_addi64_relaxed с аргументами p, i. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 254–256

```
255 Вызывает mi_atomic_addi64_relaxed(p, i)
```

<a id="sym-2088585"></a>

## mi_atomic_casi64_strong_acq_rel

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 258 · function

```
bool mi_atomic_casi64_strong_acq_rel(volatile _Atomic (int64_t *)p,int64_t * exp,int64_t des)
```

Границы Ctags · строки 258–267

```
259 Объявляет — int64_t read = _InterlockedCompareExchange64(p, des, *exp);
260 Если (read == *exp)
261   Возвращает true
263 Иначе
264   Записывает в *exp значение read
265   Возвращает false
```

<a id="sym-2088586"></a>

## mi_atomic_addi

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 290 · function

```
intptr_t mi_atomic_addi(_Atomic (intptr_t)* p,intptr_t add)
```

Границы Ctags с фрагментами · строки 290–292

```
291 Возвращает (intptr_t)mi_atomic_add_acq_rel((_Atomic(uintptr_t)*)p, (uintptr_t)add)
```

<a id="sym-2088587"></a>

## mi_atomic_subi

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 295 · function

```
intptr_t mi_atomic_subi(_Atomic (intptr_t)* p,intptr_t sub)
```

Границы Ctags · строки 295–297

```
296 Возвращает (intptr_t)mi_atomic_addi(p, -sub)
```

<a id="sym-2088588"></a>

## mi_atomic_once

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 302 · function

```
bool mi_atomic_once(mi_atomic_once_t * once)
```

AST · строки 302–306

```
303 Если (mi_atomic_load_relaxed(once) != 0)
303   Возвращает false
304 Объявляет — uintptr_t expected = 0;
305 Возвращает mi_atomic_cas_strong_acq_rel(once, &expected, (uintptr_t)1)
```

<a id="sym-2088589"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 322 · function

```
void mi_atomic_yield(void)
```

Передаёт управление std::this_thread::yield без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–324

```
323 Вызывает std::this_thread::yield()
```

<a id="sym-2088590"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 328 · function

```
void mi_atomic_yield(void)
```

Передаёт управление YieldProcessor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 328–330

```
329 Вызывает YieldProcessor()
```

<a id="sym-2088591"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 333 · function

```
void mi_atomic_yield(void)
```

Передаёт управление _mm_pause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 333–335

```
334 Вызывает _mm_pause()
```

<a id="sym-2088592"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 340 · function

```
void mi_atomic_yield(void)
```

AST · строки 340–342

```
341 Операция — __asm__ volatile ("pause" ::: "memory")
```

<a id="sym-2088593"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 344 · function

```
void mi_atomic_yield(void)
```

AST · строки 344–346

```
345 Операция — __asm__ volatile("isb")
```

<a id="sym-2088594"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 348 · function

```
void mi_atomic_yield(void)
```

AST · строки 348–350

```
349 Операция — __asm__ volatile("yield" ::: "memory")
```

<a id="sym-2088595"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 353 · function

```
void mi_atomic_yield(void)
```

AST · строки 353–355

```
354 Операция — __asm__ volatile ("or r27,r27,r27" ::: "memory")
```

<a id="sym-2088596"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 357 · function

```
void mi_atomic_yield(void)
```

AST · строки 357–359

```
358 Операция — __asm__ __volatile__ ("or 27,27,27" ::: "memory")
```

<a id="sym-2088597"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 362 · function

```
void mi_atomic_yield(void)
```

AST · строки 362–364

```
363 Операция — __asm__ volatile ("nop" ::: "memory")
```

<a id="sym-2088598"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 369 · function

```
void mi_atomic_yield(void)
```

Передаёт управление smt_pause без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 369–371

```
370 Вызывает smt_pause()
```

<a id="sym-2088599"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 374 · function

```
void mi_atomic_yield(void)
```

Передаёт управление sched_yield без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 374–376

```
375 Вызывает sched_yield()
```

<a id="sym-2088600"></a>

## mi_atomic_yield

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/atomic.h, строка 379 · function

```
void mi_atomic_yield(void)
```

Передаёт управление sleep с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 379–381

```
380 Вызывает sleep(0)
```

<a id="sym-2088601"></a>

## _mi_fputs

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 60 · prototype

```
void _mi_fputs(mi_output_fun * out,void * arg,const char * prefix,const char * message)
```

Комментарий исходника

```
"options.c"
```

<a id="sym-2088602"></a>

## _mi_fprintf

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 61 · prototype

```
void _mi_fprintf(mi_output_fun * out,void * arg,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088603"></a>

## _mi_warning_message

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 62 · prototype

```
void _mi_warning_message(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088604"></a>

## _mi_verbose_message

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 63 · prototype

```
void _mi_verbose_message(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088605"></a>

## _mi_trace_message

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 64 · prototype

```
void _mi_trace_message(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088606"></a>

## _mi_options_init

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 65 · prototype

```
void _mi_options_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088607"></a>

## _mi_error_message

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 66 · prototype

```
void _mi_error_message(int err,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 283](symbols-2089.md#sym-2088109) · [строка 647](symbols-2089.md#sym-2088157) · [строка 365](symbols-2089.md#sym-2088715) · [строка 673](symbols-2089.md#sym-2088759)

<a id="sym-2088608"></a>

## _mi_random_init

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 69 · prototype

```
void _mi_random_init(mi_random_ctx_t * ctx)
```

Комментарий исходника

```
random.c
```

<a id="sym-2088609"></a>

## _mi_random_init_weak

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 70 · prototype

```
void _mi_random_init_weak(mi_random_ctx_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088610"></a>

## _mi_random_reinit_if_weak

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 71 · prototype

```
void _mi_random_reinit_if_weak(mi_random_ctx_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088611"></a>

## _mi_random_split

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 72 · prototype

```
void _mi_random_split(mi_random_ctx_t * ctx,mi_random_ctx_t * new_ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088612"></a>

## _mi_random_next

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 73 · prototype

```
uintptr_t _mi_random_next(mi_random_ctx_t * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088613"></a>

## _mi_heap_random_next

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 74 · prototype

```
uintptr_t _mi_heap_random_next(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088614"></a>

## _mi_os_random_weak

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 75 · prototype

```
uintptr_t _mi_os_random_weak(uintptr_t extra_seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088615"></a>

## _mi_random_shuffle

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 76 · prototype

```
uintptr_t _mi_random_shuffle(uintptr_t x)
```

[Разбор связанной реализации](symbols-2089.md#sym-2088770)

<a id="sym-2088616"></a>

## _mi_is_main_thread

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 81 · prototype

```
bool _mi_is_main_thread(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088617"></a>

## _mi_current_thread_count

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 82 · prototype

```
size_t _mi_current_thread_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088618"></a>

## _mi_preloading

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 83 · prototype

```
bool _mi_preloading(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088619"></a>

## _mi_thread_id

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 84 · prototype

```
mi_threadid_t _mi_thread_id(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088620"></a>

## _mi_heap_main_get

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 85 · prototype

```
mi_heap_t * _mi_heap_main_get(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 357](symbols-2089.md#sym-2088113) · [строка 296](symbols-2089.md#sym-2088819) · [строка 314](symbols-2089.md#sym-2088821)

<a id="sym-2088621"></a>

## _mi_thread_done

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 86 · prototype

```
void _mi_thread_done(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088622"></a>

## _mi_thread_data_collect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 87 · prototype

```
void _mi_thread_data_collect(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088623"></a>

## _mi_os_init

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 90 · prototype

```
void _mi_os_init(void)
```

Комментарий исходника

```
os.c
```

<a id="sym-2088624"></a>

## _mi_os_alloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 91 · prototype

```
void * _mi_os_alloc(size_t size,mi_memid_t * memid,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088625"></a>

## _mi_os_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 92 · prototype

```
void _mi_os_free(void * p,size_t size,mi_memid_t memid,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088626"></a>

## _mi_os_free_ex

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 93 · prototype

```
void _mi_os_free_ex(void * p,size_t size,bool still_committed,mi_memid_t memid,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088627"></a>

## _mi_os_page_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 95 · prototype

```
size_t _mi_os_page_size(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088628"></a>

## _mi_os_good_alloc_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 96 · prototype

```
size_t _mi_os_good_alloc_size(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088629"></a>

## _mi_os_has_overcommit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 97 · prototype

```
bool _mi_os_has_overcommit(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088630"></a>

## _mi_os_has_virtual_reserve

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 98 · prototype

```
bool _mi_os_has_virtual_reserve(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088631"></a>

## _mi_os_purge

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 100 · prototype

```
bool _mi_os_purge(void * p,size_t size,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088632"></a>

## _mi_os_reset

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 101 · prototype

```
bool _mi_os_reset(void * addr,size_t size,mi_stats_t * tld_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088633"></a>

## _mi_os_commit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 102 · prototype

```
bool _mi_os_commit(void * p,size_t size,bool * is_zero,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088634"></a>

## _mi_os_decommit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 103 · prototype

```
bool _mi_os_decommit(void * addr,size_t size,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088635"></a>

## _mi_os_protect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 104 · prototype

```
bool _mi_os_protect(void * addr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088636"></a>

## _mi_os_unprotect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 105 · prototype

```
bool _mi_os_unprotect(void * addr,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088637"></a>

## _mi_os_purge

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 106 · prototype

```
bool _mi_os_purge(void * p,size_t size,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088638"></a>

## _mi_os_purge_ex

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 107 · prototype

```
bool _mi_os_purge_ex(void * p,size_t size,bool allow_reset,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088639"></a>

## _mi_os_alloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 109 · prototype

```
void * _mi_os_alloc_aligned(size_t size,size_t alignment,bool commit,bool allow_large,mi_memid_t * memid,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088640"></a>

## _mi_os_alloc_aligned_at_offset

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 110 · prototype

```
void * _mi_os_alloc_aligned_at_offset(size_t size,size_t alignment,size_t align_offset,bool commit,bool allow_large,mi_memid_t * memid,mi_stats_t * tld_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088641"></a>

## _mi_os_get_aligned_hint

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 112 · prototype

```
void * _mi_os_get_aligned_hint(size_t try_alignment,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088642"></a>

## _mi_os_use_large_page

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 113 · prototype

```
bool _mi_os_use_large_page(size_t size,size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088643"></a>

## _mi_os_large_page_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 114 · prototype

```
size_t _mi_os_large_page_size(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088644"></a>

## _mi_os_alloc_huge_os_pages

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 116 · prototype

```
void * _mi_os_alloc_huge_os_pages(size_t pages,int numa_node,mi_msecs_t max_secs,size_t * pages_reserved,size_t * psize,mi_memid_t * memid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088645"></a>

## _mi_arena_id_none

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 119 · prototype

```
mi_arena_id_t _mi_arena_id_none(void)
```

Комментарий исходника

```
arena.c
```

<a id="sym-2088646"></a>

## _mi_arena_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 120 · prototype

```
void _mi_arena_free(void * p,size_t size,size_t still_committed_size,mi_memid_t memid,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088647"></a>

## _mi_arena_alloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 121 · prototype

```
void * _mi_arena_alloc(size_t size,bool commit,bool allow_large,mi_arena_id_t req_arena_id,mi_memid_t * memid,mi_os_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088648"></a>

## _mi_arena_alloc_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 122 · prototype

```
void * _mi_arena_alloc_aligned(size_t size,size_t alignment,size_t align_offset,bool commit,bool allow_large,mi_arena_id_t req_arena_id,mi_memid_t * memid,mi_os_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088649"></a>

## _mi_arena_memid_is_suitable

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 123 · prototype

```
bool _mi_arena_memid_is_suitable(mi_memid_t memid,mi_arena_id_t request_arena_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088650"></a>

## _mi_arena_contains

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 124 · prototype

```
bool _mi_arena_contains(const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088651"></a>

## _mi_arena_collect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 125 · prototype

```
void _mi_arena_collect(bool force_purge,mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088652"></a>

## _mi_arena_unsafe_destroy_all

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 126 · prototype

```
void _mi_arena_unsafe_destroy_all(mi_stats_t * stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088653"></a>

## _mi_segment_map_allocated_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 129 · prototype

```
void _mi_segment_map_allocated_at(const mi_segment_t * segment)
```

Комментарий исходника

```
"segment-map.c"
```

<a id="sym-2088654"></a>

## _mi_segment_map_freed_at

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 130 · prototype

```
void _mi_segment_map_freed_at(const mi_segment_t * segment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088655"></a>

## _mi_segment_page_alloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 133 · prototype

```
mi_page_t * _mi_segment_page_alloc(mi_heap_t * heap,size_t block_size,size_t page_alignment,mi_segments_tld_t * tld,mi_os_tld_t * os_tld)
```

Комментарий исходника

```
"segment.c"
```

<a id="sym-2088656"></a>

## _mi_segment_page_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 134 · prototype

```
void _mi_segment_page_free(mi_page_t * page,bool force,mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088657"></a>

## _mi_segment_page_abandon

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 135 · prototype

```
void _mi_segment_page_abandon(mi_page_t * page,mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088658"></a>

## _mi_segment_try_reclaim_abandoned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 136 · prototype

```
bool _mi_segment_try_reclaim_abandoned(mi_heap_t * heap,bool try_all,mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088659"></a>

## _mi_segment_thread_collect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 137 · prototype

```
void _mi_segment_thread_collect(mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088660"></a>

## _mi_segment_huge_page_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 140 · prototype

```
void _mi_segment_huge_page_free(mi_segment_t * segment,mi_page_t * page,mi_block_t * block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088661"></a>

## _mi_segment_huge_page_reset

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 142 · prototype

```
void _mi_segment_huge_page_reset(mi_segment_t * segment,mi_page_t * page,mi_block_t * block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088662"></a>

## _mi_segment_page_start

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 145 · prototype

```
uint8_t * _mi_segment_page_start(const mi_segment_t * segment,const mi_page_t * page,size_t * page_size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 444](symbols-2089.md#sym-2088126) · [строка 461](symbols-2089.md#sym-2088128) · [строка 456](symbols-2089.md#sym-2088726)

<a id="sym-2088663"></a>

## _mi_abandoned_reclaim_all

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 146 · prototype

```
void _mi_abandoned_reclaim_all(mi_heap_t * heap,mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088664"></a>

## _mi_abandoned_await_readers

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 147 · prototype

```
void _mi_abandoned_await_readers(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088665"></a>

## _mi_abandoned_collect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 148 · prototype

```
void _mi_abandoned_collect(mi_heap_t * heap,bool force,mi_segments_tld_t * tld)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088666"></a>

## _mi_malloc_generic

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 151 · prototype

```
void * _mi_malloc_generic(mi_heap_t * heap,size_t size,bool zero,size_t huge_alignment)
```

Комментарий исходника

```
"page.c"
```

<a id="sym-2088667"></a>

## _mi_page_retire

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 153 · prototype

```
void _mi_page_retire(mi_page_t * page)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088668"></a>

## _mi_page_unfull

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 154 · prototype

```
void _mi_page_unfull(mi_page_t * page)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088669"></a>

## _mi_page_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 155 · prototype

```
void _mi_page_free(mi_page_t * page,mi_page_queue_t * pq,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088670"></a>

## _mi_page_abandon

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 156 · prototype

```
void _mi_page_abandon(mi_page_t * page,mi_page_queue_t * pq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088671"></a>

## _mi_heap_delayed_free_all

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 157 · prototype

```
void _mi_heap_delayed_free_all(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088672"></a>

## _mi_heap_delayed_free_partial

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 158 · prototype

```
bool _mi_heap_delayed_free_partial(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088673"></a>

## _mi_heap_collect_retired

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 159 · prototype

```
void _mi_heap_collect_retired(mi_heap_t * heap,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088674"></a>

## _mi_page_use_delayed_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 161 · prototype

```
void _mi_page_use_delayed_free(mi_page_t * page,mi_delayed_t delay,bool override_never)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088675"></a>

## _mi_page_try_use_delayed_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 162 · prototype

```
bool _mi_page_try_use_delayed_free(mi_page_t * page,mi_delayed_t delay,bool override_never)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088676"></a>

## _mi_page_queue_append

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 163 · prototype

```
size_t _mi_page_queue_append(mi_heap_t * heap,mi_page_queue_t * pq,mi_page_queue_t * append)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088677"></a>

## _mi_deferred_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 164 · prototype

```
void _mi_deferred_free(mi_heap_t * heap,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088678"></a>

## _mi_page_free_collect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 166 · prototype

```
void _mi_page_free_collect(mi_page_t * page,bool force)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088679"></a>

## _mi_page_reclaim

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 167 · prototype

```
void _mi_page_reclaim(mi_heap_t * heap,mi_page_t * page)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088680"></a>

## _mi_bin_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 169 · prototype

```
size_t _mi_bin_size(uint8_t bin)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088681"></a>

## _mi_bin

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 170 · prototype

```
uint8_t _mi_bin(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088682"></a>

## _mi_heap_destroy_pages

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 173 · prototype

```
void _mi_heap_destroy_pages(mi_heap_t * heap)
```

Комментарий исходника

```
"heap.c"
```

<a id="sym-2088683"></a>

## _mi_heap_collect_abandon

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 174 · prototype

```
void _mi_heap_collect_abandon(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088684"></a>

## _mi_heap_set_default_direct

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 175 · prototype

```
void _mi_heap_set_default_direct(mi_heap_t * heap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088685"></a>

## _mi_heap_memid_is_suitable

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 176 · prototype

```
bool _mi_heap_memid_is_suitable(mi_heap_t * heap,mi_memid_t memid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088686"></a>

## _mi_heap_unsafe_destroy_all

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 177 · prototype

```
void _mi_heap_unsafe_destroy_all(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088687"></a>

## _mi_stats_done

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 180 · prototype

```
void _mi_stats_done(mi_stats_t * stats)
```

Комментарий исходника

```
"stats.c"
```

<a id="sym-2088688"></a>

## _mi_clock_now

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 181 · prototype

```
mi_msecs_t _mi_clock_now(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088689"></a>

## _mi_clock_end

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 182 · prototype

```
mi_msecs_t _mi_clock_end(mi_msecs_t start)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088690"></a>

## _mi_clock_start

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 183 · prototype

```
mi_msecs_t _mi_clock_start(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088691"></a>

## _mi_page_malloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 186 · prototype

```
void * _mi_page_malloc(mi_heap_t * heap,mi_page_t * page,size_t size,bool zero)
```

Комментарий исходника

```
"alloc.c"
```

<a id="sym-2088692"></a>

## _mi_heap_malloc_zero

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 187 · prototype

```
void * _mi_heap_malloc_zero(mi_heap_t * heap,size_t size,bool zero)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088693"></a>

## _mi_heap_malloc_zero_ex

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 188 · prototype

```
void * _mi_heap_malloc_zero_ex(mi_heap_t * heap,size_t size,bool zero,size_t huge_alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088694"></a>

## _mi_heap_realloc_zero

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 189 · prototype

```
void * _mi_heap_realloc_zero(mi_heap_t * heap,void * p,size_t newsize,bool zero)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088695"></a>

## _mi_page_ptr_unalign

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 190 · prototype

```
mi_block_t * _mi_page_ptr_unalign(const mi_segment_t * segment,const mi_page_t * page,const void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088696"></a>

## _mi_free_delayed_block

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 191 · prototype

```
bool _mi_free_delayed_block(mi_block_t * block)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088697"></a>

## _mi_free_generic

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 192 · prototype

```
void _mi_free_generic(const mi_segment_t * segment,mi_page_t * page,bool is_local,void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088698"></a>

## _mi_padding_shrink

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 193 · prototype

```
void _mi_padding_shrink(const mi_page_t * page,const mi_block_t * block,const size_t min_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088699"></a>

## _mi_toupper

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 196 · prototype

```
char _mi_toupper(char c)
```

Комментарий исходника

```
option.c, c primitives
```

<a id="sym-2088700"></a>

## _mi_strnicmp

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 197 · prototype

```
int _mi_strnicmp(const char * s,const char * t,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088701"></a>

## _mi_strlcpy

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 198 · prototype

```
void _mi_strlcpy(char * dest,const char * src,size_t dest_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088702"></a>

## _mi_strlcat

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 199 · prototype

```
void _mi_strlcat(char * dest,const char * src,size_t dest_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088703"></a>

## _mi_strlen

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 200 · prototype

```
size_t _mi_strlen(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088704"></a>

## _mi_strnlen

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 201 · prototype

```
size_t _mi_strnlen(const char * s,size_t max_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088705"></a>

## _mi_page_is_valid

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 205 · prototype

```
bool _mi_page_is_valid(mi_page_t * page)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088706"></a>

## _mi_is_power_of_two

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 277 · function

```
bool _mi_is_power_of_two(uintptr_t x)
```

AST · строки 277–279

```
278 Возвращает ((x & (x - 1)) == 0)
```

<a id="sym-2088707"></a>

## _mi_is_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 282 · function

```
bool _mi_is_aligned(void * p,size_t alignment)
```

AST · строки 282–285

```
283 Вызывает mi_assert_internal(alignment != 0)
284 Возвращает (((uintptr_t)p % alignment) == 0)
```

<a id="sym-2088708"></a>

## _mi_align_up

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 288 · function

```
uintptr_t _mi_align_up(uintptr_t sz,size_t alignment)
```

AST · строки 288–297

```
289 Вызывает mi_assert_internal(alignment != 0)
290 Объявляет — uintptr_t mask = alignment - 1;
291 Если ((alignment & mask) == 0)
292   Возвращает ((sz + mask) & ~mask)
294 Иначе
295   Возвращает (((sz + mask)/alignment)*alignment)
```

<a id="sym-2088709"></a>

## _mi_align_down

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 300 · function

```
uintptr_t _mi_align_down(uintptr_t sz,size_t alignment)
```

AST · строки 300–309

```
301 Вызывает mi_assert_internal(alignment != 0)
302 Объявляет — uintptr_t mask = alignment - 1;
303 Если ((alignment & mask) == 0)
304   Возвращает (sz & ~mask)
306 Иначе
307   Возвращает ((sz / alignment) * alignment)
```

<a id="sym-2088710"></a>

## _mi_divide_up

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 312 · function

```
uintptr_t _mi_divide_up(uintptr_t size,size_t divider)
```

AST · строки 312–315

```
313 Вызывает mi_assert_internal(divider != 0)
314 Возвращает (divider == 0 ? size : ((size + divider - 1) / divider))
```

<a id="sym-2088711"></a>

## mi_mem_is_zero

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 318 · function

```
bool mi_mem_is_zero(const void * p,size_t size)
```

AST · строки 318–323

```
319 Цикл — for (size_t i = 0; i < size; i++)
320   Если (((uint8_t*)p)[i] != 0)
320     Возвращает false
322 Возвращает true
```

<a id="sym-2088712"></a>

## _mi_wsize_from_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 328 · function

```
size_t _mi_wsize_from_size(size_t size)
```

AST · строки 328–331

```
329 Вызывает mi_assert_internal(size <= SIZE_MAX - sizeof(uintptr_t))
330 Возвращает (size + sizeof(uintptr_t) - 1) / sizeof(uintptr_t)
```

<a id="sym-2088713"></a>

## mi_mul_overflow

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 339 · function

```
bool mi_mul_overflow(size_t count,size_t size,size_t * total)
```

AST · строки 339–347

```
340 Ветка препроцессора — #if (SIZE_MAX == ULONG_MAX)
341   Возвращает __builtin_umull_overflow(count, size, (unsigned long *)total)
342   Ветка препроцессора — #elif (SIZE_MAX == UINT_MAX)
343     Возвращает __builtin_umul_overflow(count, size, (unsigned int *)total)
344     Ветка препроцессора — #else
345       Возвращает __builtin_umulll_overflow(count, size, (unsigned long long *)total)
```

<a id="sym-2088714"></a>

## mi_mul_overflow

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 349 · function

```
bool mi_mul_overflow(size_t count,size_t size,size_t * total)
```

AST · строки 349–354

```
350 Операция — #define MI_MUL_NO_OVERFLOW ((size_t)1 << (4*sizeof(size_t))) // sqrt(SIZE_MAX)
351 Записывает в *total значение count * size
353 Возвращает ((size >= MI_MUL_NO_OVERFLOW || count >= MI_MUL_NO_OVERFLOW) && size > 0 && (SIZE_MAX / size) < count)
```

<a id="sym-2088715"></a>

## mi_count_size_overflow

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 358 · function

```
bool mi_count_size_overflow(size_t count,size_t size,size_t * total)
```

AST с фрагментами · строки 358–371

```
359 Если (count==1)
360   Записывает в *total значение size
361   Возвращает false
363 Иначе
363   Фрагмент с неоднозначным синтаксисом — if mi_unlikely(mi_mul_overflow(count, size, total))
364   Ветка препроцессора — #if MI_DEBUG > 0
365     Вызывает _mi_error_message(EOVERFLOW, "allocation request is too large (%zu * %zu bytes)\n", count, size)
367   Записывает в *total значение SIZE_MAX
368   Возвращает true
370 Объявляет — else return false;
```

<a id="sym-2088716"></a>

## mi_heap_is_backing

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 380 · function

```
bool mi_heap_is_backing(const mi_heap_t * heap)
```

AST · строки 380–382

```
381 Возвращает (heap->tld->heap_backing == heap)
```

<a id="sym-2088717"></a>

## mi_heap_is_initialized

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 384 · function

```
bool mi_heap_is_initialized(mi_heap_t * heap)
```

AST · строки 384–387

```
385 Вызывает mi_assert_internal(heap != NULL)
386 Возвращает (heap != &_mi_heap_empty)
```

<a id="sym-2088718"></a>

## _mi_ptr_cookie

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 389 · function

```
uintptr_t _mi_ptr_cookie(const void * p)
```

AST · строки 389–393

```
390 Объявляет — extern mi_heap_t _mi_heap_main;
391 Вызывает mi_assert_internal(_mi_heap_main.cookie != 0)
392 Возвращает ((uintptr_t)p ^ _mi_heap_main.cookie)
```

<a id="sym-2088719"></a>

## _mi_heap_get_free_small_page

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 399 · function

```
mi_page_t * _mi_heap_get_free_small_page(mi_heap_t * heap,size_t size)
```

AST · строки 399–404

```
400 Вызывает mi_assert_internal(size <= (MI_SMALL_SIZE_MAX + MI_PADDING_SIZE))
401 Объявляет — const size_t idx = _mi_wsize_from_size(size);
402 Вызывает mi_assert_internal(idx < MI_PAGES_DIRECT)
403 Возвращает heap->pages_free_direct[idx]
```

<a id="sym-2088720"></a>

## _mi_ptr_segment

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 410 · function

```
mi_segment_t * _mi_ptr_segment(const void * p)
```

AST · строки 410–413

```
411 Вызывает mi_assert_internal(p != NULL)
412 Возвращает (mi_segment_t*)(((uintptr_t)p - 1) & ~MI_SEGMENT_MASK)
```

<a id="sym-2088721"></a>

## mi_slice_to_page

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 415 · function

```
mi_page_t * mi_slice_to_page(mi_slice_t * s)
```

AST · строки 415–418

```
416 Вызывает mi_assert_internal(s->slice_offset== 0 && s->slice_count > 0)
417 Возвращает (mi_page_t*)(s)
```

<a id="sym-2088722"></a>

## mi_page_to_slice

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 420 · function

```
mi_slice_t * mi_page_to_slice(mi_page_t * p)
```

AST · строки 420–423

```
421 Вызывает mi_assert_internal(p->slice_offset== 0 && p->slice_count > 0)
422 Возвращает (mi_slice_t*)(p)
```

<a id="sym-2088723"></a>

## _mi_page_segment

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 426 · function

```
mi_segment_t * _mi_page_segment(const mi_page_t * page)
```

AST · строки 426–430

```
427 Объявляет — mi_segment_t* segment = _mi_ptr_segment(page);
428 Вызывает mi_assert_internal(segment == NULL || ((mi_slice_t*)page >= segment->slices && (mi_slice_t*)page < segment->slices + segment->slice_entries))
429 Возвращает segment
```

<a id="sym-2088724"></a>

## mi_slice_first

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 432 · function

```
mi_slice_t * mi_slice_first(const mi_slice_t * slice)
```

AST · строки 432–438

```
433 Объявляет — mi_slice_t* start = (mi_slice_t*)((uint8_t*)slice - slice->slice_offset);
434 Вызывает mi_assert_internal(start >= _mi_ptr_segment(slice)->slices)
435 Вызывает mi_assert_internal(start->slice_offset == 0)
436 Вызывает mi_assert_internal(start + start->slice_count > slice)
437 Возвращает start
```

<a id="sym-2088725"></a>

## _mi_segment_page_of

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 441 · function

```
mi_page_t * _mi_segment_page_of(const mi_segment_t * segment,const void * p)
```

AST · строки 441–452

```
442 Вызывает mi_assert_internal(p > (void*)segment)
443 Объявляет — ptrdiff_t diff = (uint8_t*)p - (uint8_t*)segment;
444 Вызывает mi_assert_internal(diff > 0 && diff <= (ptrdiff_t)MI_SEGMENT_SIZE)
445 Объявляет — size_t idx = (size_t)diff >> MI_SEGMENT_SLICE_SHIFT;
446 Вызывает mi_assert_internal(idx <= segment->slice_entries)
447 Объявляет — mi_slice_t* slice0 = (mi_slice_t*)&segment->slices[idx];
448 Объявляет — mi_slice_t* slice = mi_slice_first(slice0);
449 Вызывает mi_assert_internal(slice->slice_offset == 0)
450 Вызывает mi_assert_internal(slice >= segment->slices && slice < segment->slices + segment->slice_entries)
451 Возвращает mi_slice_to_page(slice)
```

<a id="sym-2088726"></a>

## _mi_page_start

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 455 · function

```
uint8_t * _mi_page_start(const mi_segment_t * segment,const mi_page_t * page,size_t * page_size)
```

Возвращает результат _mi_segment_page_start с аргументами segment, page, page_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–457

```
456 Возвращает _mi_segment_page_start(segment, page, page_size)
```

<a id="sym-2088727"></a>

## _mi_ptr_page

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 460 · function

```
mi_page_t * _mi_ptr_page(void * p)
```

AST · строки 460–462

```
461 Возвращает _mi_segment_page_of(_mi_ptr_segment(p), p)
```

<a id="sym-2088728"></a>

## mi_page_block_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 465 · function

```
size_t mi_page_block_size(const mi_page_t * page)
```

AST с фрагментами · строки 465–476

```
466 Объявляет — const size_t bsize = page->xblock_size;
467 Вызывает mi_assert_internal(bsize > 0)
468 Фрагмент с неоднозначным синтаксисом — if mi_likely(bsize < MI_HUGE_BLOCK_SIZE) {
469 Возвращает bsize
```

<a id="sym-2088729"></a>

## mi_page_is_huge

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 478 · function

```
bool mi_page_is_huge(const mi_page_t * page)
```

AST · строки 478–480

```
479 Возвращает (_mi_page_segment(page)->kind == MI_SEGMENT_HUGE)
```

<a id="sym-2088730"></a>

## mi_page_usable_block_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 484 · function

```
size_t mi_page_usable_block_size(const mi_page_t * page)
```

AST · строки 484–486

```
485 Возвращает mi_page_block_size(page) - MI_PADDING_SIZE
```

<a id="sym-2088731"></a>

## mi_segment_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 489 · function

```
size_t mi_segment_size(mi_segment_t * segment)
```

AST · строки 489–491

```
490 Возвращает segment->segment_slices * MI_SEGMENT_SLICE_SIZE
```

<a id="sym-2088732"></a>

## mi_segment_end

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 493 · function

```
uint8_t * mi_segment_end(mi_segment_t * segment)
```

AST · строки 493–495

```
494 Возвращает (uint8_t*)segment + mi_segment_size(segment)
```

<a id="sym-2088733"></a>

## mi_page_thread_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 498 · function

```
mi_block_t * mi_page_thread_free(const mi_page_t * page)
```

AST · строки 498–500

```
499 Возвращает (mi_block_t*)(mi_atomic_load_relaxed(&((mi_page_t*)page)->xthread_free) & ~3)
```

<a id="sym-2088734"></a>

## mi_page_thread_free_flag

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 502 · function

```
mi_delayed_t mi_page_thread_free_flag(const mi_page_t * page)
```

AST · строки 502–504

```
503 Возвращает (mi_delayed_t)(mi_atomic_load_relaxed(&((mi_page_t*)page)->xthread_free) & 3)
```

<a id="sym-2088735"></a>

## mi_page_heap

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 507 · function

```
mi_heap_t * mi_page_heap(const mi_page_t * page)
```

AST · строки 507–509

```
508 Возвращает (mi_heap_t*)(mi_atomic_load_relaxed(&((mi_page_t*)page)->xheap))
```

<a id="sym-2088736"></a>

## mi_page_set_heap

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 511 · function

```
void mi_page_set_heap(mi_page_t * page,mi_heap_t * heap)
```

AST · строки 511–514

```
512 Вызывает mi_assert_internal(mi_page_thread_free_flag(page) != MI_DELAYED_FREEING)
513 Вызывает mi_atomic_store_release(&page->xheap,(uintptr_t)heap)
```

<a id="sym-2088737"></a>

## mi_tf_block

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 517 · function

```
mi_block_t * mi_tf_block(mi_thread_free_t tf)
```

AST · строки 517–519

```
518 Возвращает (mi_block_t*)(tf & ~0x03)
```

<a id="sym-2088738"></a>

## mi_tf_delayed

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 520 · function

```
mi_delayed_t mi_tf_delayed(mi_thread_free_t tf)
```

AST · строки 520–522

```
521 Возвращает (mi_delayed_t)(tf & 0x03)
```

<a id="sym-2088739"></a>

## mi_tf_make

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 523 · function

```
mi_thread_free_t mi_tf_make(mi_block_t * block,mi_delayed_t delayed)
```

AST · строки 523–525

```
524 Возвращает (mi_thread_free_t)((uintptr_t)block | (uintptr_t)delayed)
```

<a id="sym-2088740"></a>

## mi_tf_set_delayed

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 526 · function

```
mi_thread_free_t mi_tf_set_delayed(mi_thread_free_t tf,mi_delayed_t delayed)
```

AST · строки 526–528

```
527 Возвращает mi_tf_make(mi_tf_block(tf),delayed)
```

<a id="sym-2088741"></a>

## mi_tf_set_block

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 529 · function

```
mi_thread_free_t mi_tf_set_block(mi_thread_free_t tf,mi_block_t * block)
```

AST · строки 529–531

```
530 Возвращает mi_tf_make(block, mi_tf_delayed(tf))
```

<a id="sym-2088742"></a>

## mi_page_all_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 535 · function

```
bool mi_page_all_free(const mi_page_t * page)
```

AST · строки 535–538

```
536 Вызывает mi_assert_internal(page != NULL)
537 Возвращает (page->used == 0)
```

<a id="sym-2088743"></a>

## mi_page_has_any_available

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 541 · function

```
bool mi_page_has_any_available(const mi_page_t * page)
```

AST · строки 541–544

```
542 Вызывает mi_assert_internal(page != NULL && page->reserved > 0)
543 Возвращает (page->used < page->reserved || (mi_page_thread_free(page) != NULL))
```

<a id="sym-2088744"></a>

## mi_page_immediate_available

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 547 · function

```
bool mi_page_immediate_available(const mi_page_t * page)
```

AST · строки 547–550

```
548 Вызывает mi_assert_internal(page != NULL)
549 Возвращает (page->free != NULL)
```

<a id="sym-2088745"></a>

## mi_page_mostly_used

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 553 · function

```
bool mi_page_mostly_used(const mi_page_t * page)
```

AST · строки 553–557

```
554 Если (page==NULL)
554   Возвращает true
555 Объявляет — uint16_t frac = page->reserved / 8U;
556 Возвращает (page->reserved - page->used <= frac)
```

<a id="sym-2088746"></a>

## mi_page_queue

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 559 · function

```
mi_page_queue_t * mi_page_queue(const mi_heap_t * heap,size_t size)
```

AST · строки 559–561

```
560 Возвращает &((mi_heap_t*)heap)->pages[_mi_bin(size)]
```

<a id="sym-2088747"></a>

## mi_page_is_in_full

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 568 · function

```
bool mi_page_is_in_full(const mi_page_t * page)
```

AST · строки 568–570

```
569 Возвращает page->flags.x.in_full
```

<a id="sym-2088748"></a>

## mi_page_set_in_full

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 572 · function

```
void mi_page_set_in_full(mi_page_t * page,bool in_full)
```

Выполняет присваивание page->flags.x.in_full из in_full. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 572–574

```
573 Записывает в page->flags.x.in_full значение in_full
```

<a id="sym-2088749"></a>

## mi_page_has_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 576 · function

```
bool mi_page_has_aligned(const mi_page_t * page)
```

AST · строки 576–578

```
577 Возвращает page->flags.x.has_aligned
```

<a id="sym-2088750"></a>

## mi_page_set_has_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 580 · function

```
void mi_page_set_has_aligned(mi_page_t * page,bool has_aligned)
```

Выполняет присваивание page->flags.x.has_aligned из has_aligned. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 580–582

```
581 Записывает в page->flags.x.has_aligned значение has_aligned
```

<a id="sym-2088751"></a>

## mi_is_in_same_segment

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 610 · function

```
bool mi_is_in_same_segment(const void * p,const void * q)
```

AST · строки 610–612

```
611 Возвращает (_mi_ptr_segment(p) == _mi_ptr_segment(q))
```

<a id="sym-2088752"></a>

## mi_is_in_same_page

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 614 · function

```
bool mi_is_in_same_page(const void * p,const void * q)
```

AST · строки 614–622

```
615 Объявляет — mi_segment_t* segment = _mi_ptr_segment(p);
616 Если (_mi_ptr_segment(q) != segment)
616   Возвращает false
618 Объявляет — mi_page_t* page = _mi_segment_page_of(segment, p);
619 Объявляет — size_t psize;
620 Объявляет — uint8_t* start = _mi_segment_page_start(segment, page, &psize);
621 Возвращает (start <= (uint8_t*)q && (uint8_t*)q < start + psize)
```

<a id="sym-2088753"></a>

## mi_rotl

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 624 · function

```
uintptr_t mi_rotl(uintptr_t x,uintptr_t shift)
```

AST · строки 624–627

```
625 Обновляет shift операцией %= с MI_INTPTR_BITS
626 Возвращает (shift==0 ? x : ((x << shift) | (x >> (MI_INTPTR_BITS - shift))))
```

<a id="sym-2088754"></a>

## mi_rotr

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 628 · function

```
uintptr_t mi_rotr(uintptr_t x,uintptr_t shift)
```

AST · строки 628–631

```
629 Обновляет shift операцией %= с MI_INTPTR_BITS
630 Возвращает (shift==0 ? x : ((x >> shift) | (x << (MI_INTPTR_BITS - shift))))
```

<a id="sym-2088755"></a>

## mi_ptr_decode

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 633 · function

```
void * mi_ptr_decode(const void * null,const mi_encoded_t x,const uintptr_t * keys)
```

AST · строки 633–636

```
634 Объявляет — void* p = (void*)(mi_rotr(x - keys[0], keys[0]) ^ keys[1]);
635 Возвращает (p==null ? NULL : p)
```

<a id="sym-2088756"></a>

## mi_ptr_encode

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 638 · function

```
mi_encoded_t mi_ptr_encode(const void * null,const void * p,const uintptr_t * keys)
```

AST · строки 638–641

```
639 Объявляет — uintptr_t x = (uintptr_t)(p==NULL ? null : p);
640 Возвращает mi_rotl(x ^ keys[1], keys[0]) + keys[0]
```

<a id="sym-2088757"></a>

## mi_block_nextx

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 643 · function

```
mi_block_t * mi_block_nextx(const void * null,const mi_block_t * block,const uintptr_t * keys)
```

AST · строки 643–654

```
644 Вызывает mi_track_mem_defined(block,sizeof(mi_block_t))
645 Объявляет — mi_block_t* next;
646 Ветка препроцессора — #ifdef MI_ENCODE_FREELIST
647   Записывает в next значение (mi_block_t*)mi_ptr_decode(null, block->next, keys)
648   Ветка препроцессора — #else
649     Вызывает MI_UNUSED(keys)
649     Вызывает MI_UNUSED(null)
650     Записывает в next значение (mi_block_t*)block->next
652 Вызывает mi_track_mem_noaccess(block,sizeof(mi_block_t))
653 Возвращает next
```

<a id="sym-2088758"></a>

## mi_block_set_nextx

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 656 · function

```
void mi_block_set_nextx(const void * null,mi_block_t * block,const mi_block_t * next,const uintptr_t * keys)
```

AST · строки 656–665

```
657 Вызывает mi_track_mem_undefined(block,sizeof(mi_block_t))
658 Ветка препроцессора — #ifdef MI_ENCODE_FREELIST
659   Записывает в block->next значение mi_ptr_encode(null, next, keys)
660   Ветка препроцессора — #else
661     Вызывает MI_UNUSED(keys)
661     Вызывает MI_UNUSED(null)
662     Записывает в block->next значение (mi_encoded_t)next
664 Вызывает mi_track_mem_noaccess(block,sizeof(mi_block_t))
```

<a id="sym-2088759"></a>

## mi_block_next

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 667 · function

```
mi_block_t * mi_block_next(const mi_page_t * page,const mi_block_t * block)
```

AST с фрагментами · строки 667–681

```
668 Ветка препроцессора — #ifdef MI_ENCODE_FREELIST
669   Объявляет — mi_block_t* next = mi_block_nextx(page,block,page->keys);
672   Фрагмент с неоднозначным синтаксисом — if mi_unlikely(next!=NULL && !mi_is_in_same_page(block, next)) {
673   Вызывает _mi_error_message(EFAULT, "corrupted free list entry of size %zub at %p: value 0x%zx\n", mi_page_block_size(page), block, (uintptr_t)next)
674   Записывает в next значение NULL
675   Фрагмент с неоднозначным синтаксисом — }
676   Возвращает next
677   Ветка препроцессора — #else
678     Вызывает MI_UNUSED(page)
679     Возвращает mi_block_nextx(page,block,NULL)
```

<a id="sym-2088760"></a>

## mi_block_set_next

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 683 · function

```
void mi_block_set_next(const mi_page_t * page,mi_block_t * block,const mi_block_t * next)
```

AST · строки 683–690

```
684 Ветка препроцессора — #ifdef MI_ENCODE_FREELIST
685   Вызывает mi_block_set_nextx(page,block,next, page->keys)
686   Ветка препроцессора — #else
687     Вызывает MI_UNUSED(page)
688     Вызывает mi_block_set_nextx(page,block,next,NULL)
```

<a id="sym-2088761"></a>

## mi_commit_mask_create_empty

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 697 · function

```
void mi_commit_mask_create_empty(mi_commit_mask_t * cm)
```

AST · строки 697–701

```
698 Цикл — for (size_t i = 0; i < MI_COMMIT_MASK_FIELD_COUNT; i++)
699   Записывает в cm->mask[i] значение 0
```

<a id="sym-2088762"></a>

## mi_commit_mask_create_full

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 703 · function

```
void mi_commit_mask_create_full(mi_commit_mask_t * cm)
```

AST · строки 703–707

```
704 Цикл — for (size_t i = 0; i < MI_COMMIT_MASK_FIELD_COUNT; i++)
705   Записывает в cm->mask[i] значение ~((size_t)0)
```

<a id="sym-2088763"></a>

## mi_commit_mask_is_empty

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 709 · function

```
bool mi_commit_mask_is_empty(const mi_commit_mask_t * cm)
```

AST · строки 709–714

```
710 Цикл — for (size_t i = 0; i < MI_COMMIT_MASK_FIELD_COUNT; i++)
711   Если (cm->mask[i] != 0)
711     Возвращает false
713 Возвращает true
```

<a id="sym-2088764"></a>

## mi_commit_mask_is_full

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 716 · function

```
bool mi_commit_mask_is_full(const mi_commit_mask_t * cm)
```

AST · строки 716–721

```
717 Цикл — for (size_t i = 0; i < MI_COMMIT_MASK_FIELD_COUNT; i++)
718   Если (cm->mask[i] != ~((size_t)0))
718     Возвращает false
720 Возвращает true
```

<a id="sym-2088765"></a>

## _mi_commit_mask_committed_size

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 724 · prototype

```
size_t _mi_commit_mask_committed_size(const mi_commit_mask_t * cm,size_t total)
```

Комментарий исходника

```
defined in `segment.c`:
```

<a id="sym-2088766"></a>

## _mi_commit_mask_next_run

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 725 · prototype

```
size_t _mi_commit_mask_next_run(const mi_commit_mask_t * cm,size_t * idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088767"></a>

## _mi_memid_create

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 741 · function

```
mi_memid_t _mi_memid_create(mi_memkind_t memkind)
```

AST · строки 741–746

```
742 Объявляет — mi_memid_t memid;
743 Вызывает _mi_memzero_var(memid)
744 Записывает в memid.memkind значение memkind
745 Возвращает memid
```

<a id="sym-2088768"></a>

## _mi_memid_none

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 748 · function

```
mi_memid_t _mi_memid_none(void)
```

Возвращает результат _mi_memid_create с аргументами MI_MEM_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–750

```
749 Возвращает _mi_memid_create(MI_MEM_NONE)
```

<a id="sym-2088769"></a>

## _mi_memid_create_os

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 752 · function

```
mi_memid_t _mi_memid_create_os(bool committed,bool is_zero,bool is_large)
```

AST · строки 752–758

```
753 Объявляет — mi_memid_t memid = _mi_memid_create(MI_MEM_OS);
754 Записывает в memid.initially_committed значение committed
755 Записывает в memid.initially_zero значение is_zero
756 Записывает в memid.is_pinned значение is_large
757 Возвращает memid
```

<a id="sym-2088770"></a>

## _mi_random_shuffle

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 765 · function

```
uintptr_t _mi_random_shuffle(uintptr_t x)
```

AST · строки 765–783

```
766 Если (x==0)
766   Записывает в x значение 17
767 Ветка препроцессора — #if (MI_INTPTR_SIZE==8)
769   Обновляет x операцией ^= с x >> 30
770   Обновляет x операцией *= с 0xbf58476d1ce4e5b9UL
771   Обновляет x операцией ^= с x >> 27
772   Обновляет x операцией *= с 0x94d049bb133111ebUL
773   Обновляет x операцией ^= с x >> 31
774   Ветка препроцессора — #elif (MI_INTPTR_SIZE==4)
776     Обновляет x операцией ^= с x >> 16
777     Обновляет x операцией *= с 0x7feb352dUL
778     Обновляет x операцией ^= с x >> 15
779     Обновляет x операцией *= с 0x846ca68bUL
780     Обновляет x операцией ^= с x >> 16
782 Возвращает x
```

<a id="sym-2088771"></a>

## _mi_os_numa_node_get

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 789 · prototype

```
int _mi_os_numa_node_get(mi_os_tld_t * tld)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 795](symbols-2089.md#sym-2088173)

<a id="sym-2088772"></a>

## _mi_os_numa_node_count_get

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 790 · prototype

```
size_t _mi_os_numa_node_count_get(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 799](symbols-2089.md#sym-2088174)

<a id="sym-2088773"></a>

## _mi_os_numa_node

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 793 · function

```
int _mi_os_numa_node(mi_os_tld_t * tld)
```

AST с фрагментами · строки 793–796

```
794 Фрагмент с неоднозначным синтаксисом — if mi_likely(mi_atomic_load_relaxed(&_mi_numa_node_count) == 1)
794 Возвращает 0
795 Объявляет — else return _mi_os_numa_node_get(tld);
```

<a id="sym-2088774"></a>

## _mi_os_numa_node_count

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 797 · function

```
size_t _mi_os_numa_node_count(void)
```

AST с фрагментами · строки 797–801

```
798 Объявляет — const size_t count = mi_atomic_load_relaxed(&_mi_numa_node_count);
799 Фрагмент с неоднозначным синтаксисом — if mi_likely(count > 0) {
799 Возвращает count
```

<a id="sym-2088775"></a>

## mi_clz

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 813 · function

```
size_t mi_clz(uintptr_t x)
```

AST · строки 813–820

```
814 Если (x==0)
814   Возвращает MI_INTPTR_BITS
815 Ветка препроцессора — #if (INTPTR_MAX == LONG_MAX)
816   Возвращает __builtin_clzl(x)
817   Ветка препроцессора — #else
818     Возвращает __builtin_clzll(x)
```

<a id="sym-2088776"></a>

## mi_ctz

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 821 · function

```
size_t mi_ctz(uintptr_t x)
```

AST · строки 821–828

```
822 Если (x==0)
822   Возвращает MI_INTPTR_BITS
823 Ветка препроцессора — #if (INTPTR_MAX == LONG_MAX)
824   Возвращает __builtin_ctzl(x)
825   Ветка препроцессора — #else
826     Возвращает __builtin_ctzll(x)
```

<a id="sym-2088777"></a>

## mi_clz

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 835 · function

```
size_t mi_clz(uintptr_t x)
```

AST · строки 835–844

```
836 Если (x==0)
836   Возвращает MI_INTPTR_BITS
837 Объявляет — unsigned long idx;
838 Ветка препроцессора — #if (INTPTR_MAX == LONG_MAX)
839   Вызывает _BitScanReverse(&idx, x)
840   Ветка препроцессора — #else
841     Вызывает _BitScanReverse64(&idx, x)
843 Возвращает ((MI_INTPTR_BITS - 1) - idx)
```

<a id="sym-2088778"></a>

## mi_ctz

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 845 · function

```
size_t mi_ctz(uintptr_t x)
```

AST · строки 845–854

```
846 Если (x==0)
846   Возвращает MI_INTPTR_BITS
847 Объявляет — unsigned long idx;
848 Ветка препроцессора — #if (INTPTR_MAX == LONG_MAX)
849   Вызывает _BitScanForward(&idx, x)
850   Ветка препроцессора — #else
851     Вызывает _BitScanForward64(&idx, x)
853 Возвращает idx
```

<a id="sym-2088779"></a>

## mi_ctz32

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 857 · function

```
size_t mi_ctz32(uint32_t x)
```

AST · строки 857–865

```
859 Объявляет — static const unsigned char debruijn[32] = { 0, 1, 28, 2, 29, 14, 24, 3, 30, 22, 20, 15, 25, 17, 4, 8, 31, 27, 13, 23, 21, 19, 16, 7, 26, 12, 18, 6, 11, 5, 10, 9 };
863 Если (x==0)
863   Возвращает 32
864 Возвращает debruijn[((x & -(int32_t)x) * 0x077CB531UL) >> 27]
```

<a id="sym-2088780"></a>

## mi_clz32

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 866 · function

```
size_t mi_clz32(uint32_t x)
```

AST · строки 866–879

```
868 Объявляет — static const uint8_t debruijn[32] = { 31, 22, 30, 21, 18, 10, 29, 2, 20, 17, 15, 13, 9, 6, 28, 1, 23, 19, 11, 3, 16, 14, 7, 24, 12, 4, 8, 25, 5, 26, 27, 0 };
872 Если (x==0)
872   Возвращает 32
873 Обновляет x операцией |= с x >> 1
874 Обновляет x операцией |= с x >> 2
875 Обновляет x операцией |= с x >> 4
876 Обновляет x операцией |= с x >> 8
877 Обновляет x операцией |= с x >> 16
878 Возвращает debruijn[(uint32_t)(x * 0x07C4ACDDUL) >> 27]
```

<a id="sym-2088781"></a>

## mi_clz

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 881 · function

```
size_t mi_clz(uintptr_t x)
```

AST · строки 881–890

```
882 Если (x==0)
882   Возвращает MI_INTPTR_BITS
883 Ветка препроцессора — #if (MI_INTPTR_BITS <= 32)
884   Возвращает mi_clz32((uint32_t)x)
885   Ветка препроцессора — #else
886     Объявляет — size_t count = mi_clz32((uint32_t)(x >> 32));
887     Если (count < 32)
887       Возвращает count
888     Возвращает (32 + mi_clz32((uint32_t)x))
```

<a id="sym-2088782"></a>

## mi_ctz

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 891 · function

```
size_t mi_ctz(uintptr_t x)
```

AST · строки 891–900

```
892 Если (x==0)
892   Возвращает MI_INTPTR_BITS
893 Ветка препроцессора — #if (MI_INTPTR_BITS <= 32)
894   Возвращает mi_ctz32((uint32_t)x)
895   Ветка препроцессора — #else
896     Объявляет — size_t count = mi_ctz32((uint32_t)x);
897     Если (count < 32)
897       Возвращает count
898     Возвращает (32 + mi_ctz32((uint32_t)(x>>32)))
```

<a id="sym-2088783"></a>

## mi_bsr

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 905 · function

```
size_t mi_bsr(uintptr_t x)
```

AST · строки 905–907

```
906 Возвращает (x==0 ? MI_INTPTR_BITS : MI_INTPTR_BITS - 1 - mi_clz(x))
```

<a id="sym-2088784"></a>

## _mi_memcpy

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 921 · function

```
void _mi_memcpy(void * dst,const void * src,size_t n)
```

AST · строки 921–928

```
922 Если (_mi_cpu_has_fsrm)
923   Вызывает __movsb((unsigned char*)dst, (const unsigned char*)src, n)
925 Иначе
926   Вызывает memcpy(dst, src, n)
```

<a id="sym-2088785"></a>

## _mi_memzero

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 929 · function

```
void _mi_memzero(void * dst,size_t n)
```

AST · строки 929–936

```
930 Если (_mi_cpu_has_fsrm)
931   Вызывает __stosb((unsigned char*)dst, 0, n)
933 Иначе
934   Вызывает memset(dst, 0, n)
```

<a id="sym-2088786"></a>

## _mi_memcpy

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 938 · function

```
void _mi_memcpy(void * dst,const void * src,size_t n)
```

Передаёт управление memcpy с аргументами dst, src, n. Сам вызов записан как отдельная инструкция.

AST · строки 938–940

```
939 Вызывает memcpy(dst, src, n)
```

<a id="sym-2088787"></a>

## _mi_memzero

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 941 · function

```
void _mi_memzero(void * dst,size_t n)
```

Передаёт управление memset с аргументами dst, 0, n. Сам вызов записан как отдельная инструкция.

AST · строки 941–943

```
942 Вызывает memset(dst, 0, n)
```

<a id="sym-2088788"></a>

## _mi_memcpy_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 953 · function

```
void _mi_memcpy_aligned(void * dst,const void * src,size_t n)
```

AST · строки 953–958

```
954 Вызывает mi_assert_internal(((uintptr_t)dst % MI_INTPTR_SIZE == 0) && ((uintptr_t)src % MI_INTPTR_SIZE == 0))
955 Объявляет — void* adst = __builtin_assume_aligned(dst, MI_INTPTR_SIZE);
956 Объявляет — const void* asrc = __builtin_assume_aligned(src, MI_INTPTR_SIZE);
957 Вызывает _mi_memcpy(adst, asrc, n)
```

<a id="sym-2088789"></a>

## _mi_memzero_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 960 · function

```
void _mi_memzero_aligned(void * dst,size_t n)
```

AST · строки 960–964

```
961 Вызывает mi_assert_internal((uintptr_t)dst % MI_INTPTR_SIZE == 0)
962 Объявляет — void* adst = __builtin_assume_aligned(dst, MI_INTPTR_SIZE);
963 Вызывает _mi_memzero(adst, n)
```

<a id="sym-2088790"></a>

## _mi_memcpy_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 967 · function

```
void _mi_memcpy_aligned(void * dst,const void * src,size_t n)
```

AST · строки 967–970

```
968 Вызывает mi_assert_internal(((uintptr_t)dst % MI_INTPTR_SIZE == 0) && ((uintptr_t)src % MI_INTPTR_SIZE == 0))
969 Вызывает _mi_memcpy(dst, src, n)
```

<a id="sym-2088791"></a>

## _mi_memzero_aligned

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/internal.h, строка 972 · function

```
void _mi_memzero_aligned(void * dst,size_t n)
```

AST · строки 972–975

```
973 Вызывает mi_assert_internal((uintptr_t)dst % MI_INTPTR_SIZE == 0)
974 Вызывает _mi_memzero(dst, n)
```

<a id="sym-2088792"></a>

## _mi_prim_mem_init

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 34 · prototype

```
void _mi_prim_mem_init(mi_os_mem_config_t * config)
```

Комментарий исходника

```
Initialize
```

<a id="sym-2088793"></a>

## _mi_prim_free

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 37 · prototype

```
int _mi_prim_free(void * addr,size_t size)
```

Комментарий исходника

```
Free OS memory
```

<a id="sym-2088794"></a>

## _mi_prim_alloc

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 46 · prototype

```
int _mi_prim_alloc(size_t size,size_t try_alignment,bool commit,bool allow_large,bool * is_large,bool * is_zero,void ** addr)
```

Комментарий исходника

```
Allocate OS memory. Return NULL on error.
The `try_alignment` is just a hint and the returned pointer does not have to be aligned.
If `commit` is false, the virtual memory range only needs to be reserved (with no access)
which will later be committed explicitly using `_mi_prim_commit`.
`is_zero` is set to true if the memory was zero initialized (as on most OS's)
pre: !commit => !allow_large
try_alignment >= _mi_os_page_size() and a power of 2
```

<a id="sym-2088795"></a>

## _mi_prim_commit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 51 · prototype

```
int _mi_prim_commit(void * addr,size_t size,bool * is_zero)
```

Комментарий исходника

```
Commit memory. Returns error code or 0 on success.
For example, on Linux this would make the memory PROT_READ|PROT_WRITE.
`is_zero` is set to true if the memory was zero initialized (e.g. on Windows)
```

<a id="sym-2088796"></a>

## _mi_prim_decommit

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 57 · prototype

```
int _mi_prim_decommit(void * addr,size_t size,bool * needs_recommit)
```

Комментарий исходника

```
Decommit memory. Returns error code or 0 on success. The `needs_recommit` result is true
if the memory would need to be re-committed. For example, on Windows this is always true,
but on Linux we could use MADV_DONTNEED to decommit which does not need a recommit.
pre: needs_recommit != NULL
```

<a id="sym-2088797"></a>

## _mi_prim_reset

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 61 · prototype

```
int _mi_prim_reset(void * addr,size_t size)
```

Комментарий исходника

```
Reset memory. The range keeps being accessible but the content might be reset.
Returns error code or 0 on success.
```

<a id="sym-2088798"></a>

## _mi_prim_protect

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 64 · prototype

```
int _mi_prim_protect(void * addr,size_t size,bool protect)
```

Комментарий исходника

```
Protect memory. Returns error code or 0 on success.
```

<a id="sym-2088799"></a>

## _mi_prim_alloc_huge_os_pages

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 70 · prototype

```
int _mi_prim_alloc_huge_os_pages(void * hint_addr,size_t size,int numa_node,bool * is_zero,void ** addr)
```

Комментарий исходника

```
Allocate huge (1GiB) pages possibly associated with a NUMA node.
`is_zero` is set to true if the memory was zero initialized (as on most OS's)
pre: size > 0  and a multiple of 1GiB.
numa_node is either negative (don't care), or a numa node number.
```

<a id="sym-2088800"></a>

## _mi_prim_numa_node

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 73 · prototype

```
size_t _mi_prim_numa_node(void)
```

Комментарий исходника

```
Return the current NUMA node
```

<a id="sym-2088801"></a>

## _mi_prim_numa_node_count

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 76 · prototype

```
size_t _mi_prim_numa_node_count(void)
```

Комментарий исходника

```
Return the number of logical NUMA nodes
```

<a id="sym-2088802"></a>

## _mi_prim_clock_now

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 79 · prototype

```
mi_msecs_t _mi_prim_clock_now(void)
```

Комментарий исходника

```
Clock ticks
```

<a id="sym-2088803"></a>

## _mi_prim_process_info

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 93 · prototype

```
void _mi_prim_process_info(mi_process_info_t * pinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088804"></a>

## _mi_prim_out_stderr

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 97 · prototype

```
void _mi_prim_out_stderr(const char * msg)
```

Комментарий исходника

```
Default stderr output. (only for warnings etc. with verbose enabled)
msg != NULL && _mi_strlen(msg) > 0
```

<a id="sym-2088805"></a>

## _mi_prim_getenv

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 101 · prototype

```
bool _mi_prim_getenv(const char * name,char * result,size_t result_size)
```

Комментарий исходника

```
Get an environment variable. (only for options)
name != NULL, result != NULL, result_size >= 64
```

<a id="sym-2088806"></a>

## _mi_prim_random_buf

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 106 · prototype

```
bool _mi_prim_random_buf(void * buf,size_t buf_len)
```

Комментарий исходника

```
Fill a buffer with strong randomness; return `false` on error or if
there is no strong randomization available.
```

<a id="sym-2088807"></a>

## _mi_prim_thread_init_auto_done

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 109 · prototype

```
void _mi_prim_thread_init_auto_done(void)
```

Комментарий исходника

```
Called on the first thread start, and should ensure `_mi_thread_done` is called on thread termination.
```

<a id="sym-2088808"></a>

## _mi_prim_thread_done_auto_done

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 112 · prototype

```
void _mi_prim_thread_done_auto_done(void)
```

Комментарий исходника

```
Called on process exit and may take action to clean up resources associated with the thread auto done.
```

<a id="sym-2088809"></a>

## _mi_prim_thread_associate_default_heap

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 115 · prototype

```
void _mi_prim_thread_associate_default_heap(mi_heap_t * heap)
```

Комментарий исходника

```
Called when the default heap for a thread changes
```

<a id="sym-2088810"></a>

## _mi_prim_thread_id

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 132 · prototype

```
mi_threadid_t _mi_prim_thread_id(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088811"></a>

## _mi_prim_thread_id

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 138 · function

```
mi_threadid_t _mi_prim_thread_id(void)
```

AST · строки 138–141

```
140 Возвращает (uintptr_t)NtCurrentTeb()
```

<a id="sym-2088812"></a>

## mi_prim_tls_slot

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 155 · function

```
void * mi_prim_tls_slot(size_t slot)
```

AST · строки 155–180

```
156 Объявляет — void* res;
157 Объявляет — const size_t ofs = (slot*sizeof(void*));
158 Ветка препроцессора — #if defined(__i386__)
159   Операция — __asm__("movl %%gs:%1, %0" : "=r" (res) : "m" (*((void**)ofs)) : )
160   Ветка препроцессора — #elif defined(__APPLE__) && defined(__x86_64__)
161     Операция — __asm__("movq %%gs:%1, %0" : "=r" (res) : "m" (*((void**)ofs)) : )
162     Ветка препроцессора — #elif defined(__x86_64__) && (MI_INTPTR_SIZE==4)
163       Операция — __asm__("movl %%fs:%1, %0" : "=r" (res) : "m" (*((void**)ofs)) : )
164       Ветка препроцессора — #elif defined(__x86_64__)
165         Операция — __asm__("movq %%fs:%1, %0" : "=r" (res) : "m" (*((void**)ofs)) : )
166         Ветка препроцессора — #elif defined(__arm__)
167           Объявляет — void** tcb;
167           Вызывает MI_UNUSED(ofs)
168           Операция — __asm__ volatile ("mrc p15, 0, %0, c13, c0, 3\nbic %0, %0, #3" : "=r" (tcb))
169           Записывает в res значение tcb[slot]
170           Ветка препроцессора — #elif defined(__aarch64__)
171             Объявляет — void** tcb;
171             Вызывает MI_UNUSED(ofs)
172             Ветка препроцессора — #if defined(__APPLE__) // M1, issue #343
173               Операция — __asm__ volatile ("mrs %0, tpidrro_el0\nbic %0, %0, #7" : "=r" (tcb))
174               Ветка препроцессора — #else
175                 Операция — __asm__ volatile ("mrs %0, tpidr_el0" : "=r" (tcb))
177             Записывает в res значение tcb[slot]
179 Возвращает res
```

<a id="sym-2088813"></a>

## mi_prim_tls_slot_set

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 183 · function

```
void mi_prim_tls_slot_set(size_t slot,void * value)
```

AST · строки 183–206

```
184 Объявляет — const size_t ofs = (slot*sizeof(void*));
185 Ветка препроцессора — #if defined(__i386__)
186   Операция — __asm__("movl %1,%%gs:%0" : "=m" (*((void**)ofs)) : "rn" (value) : )
187   Ветка препроцессора — #elif defined(__APPLE__) && defined(__x86_64__)
188     Операция — __asm__("movq %1,%%gs:%0" : "=m" (*((void**)ofs)) : "rn" (value) : )
189     Ветка препроцессора — #elif defined(__x86_64__) && (MI_INTPTR_SIZE==4)
190       Операция — __asm__("movl %1,%%fs:%0" : "=m" (*((void**)ofs)) : "rn" (value) : )
191       Ветка препроцессора — #elif defined(__x86_64__)
192         Операция — __asm__("movq %1,%%fs:%0" : "=m" (*((void**)ofs)) : "rn" (value) : )
193         Ветка препроцессора — #elif defined(__arm__)
194           Объявляет — void** tcb;
194           Вызывает MI_UNUSED(ofs)
195           Операция — __asm__ volatile ("mrc p15, 0, %0, c13, c0, 3\nbic %0, %0, #3" : "=r" (tcb))
196           Записывает в tcb[slot] значение value
197           Ветка препроцессора — #elif defined(__aarch64__)
198             Объявляет — void** tcb;
198             Вызывает MI_UNUSED(ofs)
199             Ветка препроцессора — #if defined(__APPLE__) // M1, issue #343
200               Операция — __asm__ volatile ("mrs %0, tpidrro_el0\nbic %0, %0, #7" : "=r" (tcb))
201               Ветка препроцессора — #else
202                 Операция — __asm__ volatile ("mrs %0, tpidr_el0" : "=r" (tcb))
204             Записывает в tcb[slot] значение value
```

<a id="sym-2088814"></a>

## _mi_prim_thread_id

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 208 · function

```
mi_threadid_t _mi_prim_thread_id(void)
```

AST · строки 208–219

```
209 Ветка препроцессора — #if defined(__BIONIC__)
212   Возвращает (uintptr_t)mi_prim_tls_slot(1)
213   Ветка препроцессора — #else
217     Возвращает (uintptr_t)mi_prim_tls_slot(0)
```

<a id="sym-2088815"></a>

## _mi_prim_thread_id

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 224 · function

```
mi_threadid_t _mi_prim_thread_id(void)
```

AST · строки 224–226

```
225 Возвращает (uintptr_t)&_mi_heap_default
```

<a id="sym-2088816"></a>

## mi_prim_get_default_heap

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 249 · prototype

```
mi_heap_t * mi_prim_get_default_heap(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088817"></a>

## mi_prim_get_default_heap

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 273 · function

```
mi_heap_t * mi_prim_get_default_heap(void)
```

AST с фрагментами · строки 273–282

```
274 Объявляет — mi_heap_t* heap = (mi_heap_t*)mi_prim_tls_slot(MI_TLS_SLOT);
275 Фрагмент с неоднозначным синтаксисом — if mi_unlikely(heap == NULL) {
276 Ветка препроцессора — #ifdef __GNUC__
277   Операция — __asm("")
279 Записывает в heap значение (mi_heap_t*)&_mi_heap_empty
```

<a id="sym-2088818"></a>

## mi_prim_tls_pthread_heap_slot

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 286 · function

```
mi_heap_t ** mi_prim_tls_pthread_heap_slot(void)
```

AST · строки 286–292

```
287 Объявляет — pthread_t self = pthread_self();
288 Ветка препроцессора — #if defined(__DragonFly__)
289   Если (self==NULL)
289     Возвращает NULL
291 Возвращает (mi_heap_t**)((uint8_t*)self + MI_TLS_PTHREAD_SLOT_OFS)
```

<a id="sym-2088819"></a>

## mi_prim_get_default_heap

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 294 · function

```
mi_heap_t * mi_prim_get_default_heap(void)
```

AST с фрагментами · строки 294–300

```
295 Объявляет — mi_heap_t** pheap = mi_prim_tls_pthread_heap_slot();
296 Фрагмент с неоднозначным синтаксисом — if mi_unlikely(pheap == NULL) return
296 Вызывает _mi_heap_main_get()
297 Объявляет — mi_heap_t* heap = *pheap;
298 Фрагмент с неоднозначным синтаксисом — if
298 Вызывает mi_unlikely(heap == NULL)
298 Возвращает (mi_heap_t*)&_mi_heap_empty
299 Возвращает heap
```

<a id="sym-2088820"></a>

## mi_prim_get_default_heap

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 305 · function

```
mi_heap_t * mi_prim_get_default_heap(void)
```

AST · строки 305–308

```
306 Объявляет — mi_heap_t* heap = (mi_unlikely(_mi_heap_default_key == (pthread_key_t)(-1)) ? _mi_heap_main_get() : (mi_heap_t*)pthread_getspecific(_mi_heap_default_key));
307 Возвращает (mi_unlikely(heap == NULL) ? (mi_heap_t*)&_mi_heap_empty : heap)
```

<a id="sym-2088821"></a>

## mi_prim_get_default_heap

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/prim.h, строка 312 · function

```
mi_heap_t * mi_prim_get_default_heap(void)
```

AST · строки 312–317

```
313 Ветка препроцессора — #if defined(MI_TLS_RECURSE_GUARD)
314   Если (mi_unlikely(!_mi_process_is_initialized))
314     Возвращает _mi_heap_main_get()
316 Возвращает _mi_heap_default
```

<a id="sym-2088822"></a>

## mi_memkind_is_os

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/types.h, строка 385 · function

```
bool mi_memkind_is_os(mi_memkind_t memkind)
```

AST · строки 385–387

```
386 Возвращает (memkind >= MI_MEM_OS && memkind <= MI_MEM_OS_REMAP)
```

<a id="sym-2088823"></a>

## _mi_assert_fail

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/types.h, строка 535 · prototype

```
void _mi_assert_fail(const char * assertion,const char * fname,unsigned int line,const char * func)
```

Комментарий исходника

```
use our own assertion to print without memory allocation
```

<a id="sym-2088824"></a>

## _mi_stat_increase

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/types.h, строка 609 · prototype

```
void _mi_stat_increase(mi_stat_count_t * stat,size_t amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088825"></a>

## _mi_stat_decrease

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/types.h, строка 610 · prototype

```
void _mi_stat_decrease(mi_stat_count_t * stat,size_t amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088826"></a>

## _mi_stat_counter_increase

Source/ThirdParty/mimalloc/2.1.2/include/mimalloc/types.h, строка 611 · prototype

```
void _mi_stat_counter_increase(mi_stat_counter_t * stat,size_t amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088827"></a>

## mi_bitmap_index_create

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 38 · function

```
mi_bitmap_index_t mi_bitmap_index_create(size_t idx,size_t bitidx)
```

AST · строки 38–41

```
39 Вызывает mi_assert_internal(bitidx < MI_BITMAP_FIELD_BITS)
40 Возвращает (idx*MI_BITMAP_FIELD_BITS) + bitidx
```

<a id="sym-2088828"></a>

## mi_bitmap_index_create_from_bit

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 44 · function

```
mi_bitmap_index_t mi_bitmap_index_create_from_bit(size_t full_bitidx)
```

Возвращает результат mi_bitmap_index_create с аргументами full_bitidx / MI_BITMAP_FIELD_BITS, full_bitidx % MI_BITMAP_FIELD_BITS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает mi_bitmap_index_create(full_bitidx / MI_BITMAP_FIELD_BITS, full_bitidx % MI_BITMAP_FIELD_BITS)
```

<a id="sym-2088829"></a>

## mi_bitmap_index_field

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 49 · function

```
size_t mi_bitmap_index_field(mi_bitmap_index_t bitmap_idx)
```

AST · строки 49–51

```
50 Возвращает (bitmap_idx / MI_BITMAP_FIELD_BITS)
```

<a id="sym-2088830"></a>

## mi_bitmap_index_bit_in_field

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 54 · function

```
size_t mi_bitmap_index_bit_in_field(mi_bitmap_index_t bitmap_idx)
```

AST · строки 54–56

```
55 Возвращает (bitmap_idx % MI_BITMAP_FIELD_BITS)
```

<a id="sym-2088831"></a>

## mi_bitmap_index_bit

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 59 · function

```
size_t mi_bitmap_index_bit(mi_bitmap_index_t bitmap_idx)
```

AST · строки 59–61

```
60 Возвращает bitmap_idx
```

<a id="sym-2088832"></a>

## _mi_bitmap_try_find_claim_field

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 69 · prototype

```
bool _mi_bitmap_try_find_claim_field(mi_bitmap_t bitmap,size_t idx,const size_t count,mi_bitmap_index_t * bitmap_idx)
```

Комментарий исходника

```
Try to atomically claim a sequence of `count` bits in a single
field at `idx` in `bitmap`. Returns `true` on success.
```

<a id="sym-2088833"></a>

## _mi_bitmap_try_find_from_claim

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 73 · prototype

```
bool _mi_bitmap_try_find_from_claim(mi_bitmap_t bitmap,const size_t bitmap_fields,const size_t start_field_idx,const size_t count,mi_bitmap_index_t * bitmap_idx)
```

Комментарий исходника

```
Starts at idx, and wraps around to search in all `bitmap_fields` fields.
For now, `count` can be at most MI_BITMAP_FIELD_BITS and will never cross fields.
```

<a id="sym-2088834"></a>

## _mi_bitmap_try_find_from_claim_pred

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 77 · prototype

```
bool _mi_bitmap_try_find_from_claim_pred(mi_bitmap_t bitmap,const size_t bitmap_fields,const size_t start_field_idx,const size_t count,mi_bitmap_pred_fun_t pred_fun,void * pred_arg,mi_bitmap_index_t * bitmap_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088835"></a>

## _mi_bitmap_unclaim

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 81 · prototype

```
bool _mi_bitmap_unclaim(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Комментарий исходника

```
Set `count` bits at `bitmap_idx` to 0 atomically
Returns `true` if all `count` bits were 1 previously.
```

<a id="sym-2088836"></a>

## _mi_bitmap_try_claim

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 85 · prototype

```
bool _mi_bitmap_try_claim(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Комментарий исходника

```
Try to set `count` bits at `bitmap_idx` from 0 to 1 atomically.
Returns `true` if successful when all previous `count` bits were 0.
```

<a id="sym-2088837"></a>

## _mi_bitmap_claim

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 89 · prototype

```
bool _mi_bitmap_claim(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx,bool * any_zero)
```

Комментарий исходника

```
Set `count` bits at `bitmap_idx` to 1 atomically
Returns `true` if all `count` bits were 0 previously. `any_zero` is `true` if there was at least one zero bit.
```

<a id="sym-2088838"></a>

## _mi_bitmap_is_claimed

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 91 · prototype

```
bool _mi_bitmap_is_claimed(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088839"></a>

## _mi_bitmap_is_any_claimed

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 92 · prototype

```
bool _mi_bitmap_is_any_claimed(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088840"></a>

## _mi_bitmap_try_find_from_claim_across

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 102 · prototype

```
bool _mi_bitmap_try_find_from_claim_across(mi_bitmap_t bitmap,const size_t bitmap_fields,const size_t start_field_idx,const size_t count,mi_bitmap_index_t * bitmap_idx)
```

Комментарий исходника

```
Find `count` bits of zeros and set them to 1 atomically; returns `true` on success.
Starts at idx, and wraps around to search in all `bitmap_fields` fields.
```

<a id="sym-2088841"></a>

## _mi_bitmap_unclaim_across

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 106 · prototype

```
bool _mi_bitmap_unclaim_across(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Комментарий исходника

```
Set `count` bits at `bitmap_idx` to 0 atomically
Returns `true` if all `count` bits were 1 previously.
```

<a id="sym-2088842"></a>

## _mi_bitmap_claim_across

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 110 · prototype

```
bool _mi_bitmap_claim_across(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx,bool * pany_zero)
```

Комментарий исходника

```
Set `count` bits at `bitmap_idx` to 1 atomically
Returns `true` if all `count` bits were 0 previously. `any_zero` is `true` if there was at least one zero bit.
```

<a id="sym-2088843"></a>

## _mi_bitmap_is_claimed_across

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 112 · prototype

```
bool _mi_bitmap_is_claimed_across(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088844"></a>

## _mi_bitmap_is_any_claimed_across

Source/ThirdParty/mimalloc/2.1.2/src/bitmap.h, строка 113 · prototype

```
bool _mi_bitmap_is_any_claimed_across(mi_bitmap_t bitmap,size_t bitmap_fields,size_t count,mi_bitmap_index_t bitmap_idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-2088845"></a>

## McGenLevelKeywordEnabled

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 270 · function

```
BOOLEAN McGenLevelKeywordEnabled(_In_ PMCGEN_TRACE_CONTEXT EnableInfo,_In_ UCHAR Level,_In_ ULONGLONG Keyword)
```

AST · строки 270–298

```
283 Если ((Level <= EnableInfo->Level) || // This also covers the case of Level == 0. (EnableInfo->Level == 0))
290   Если ((Keyword == (ULONGLONG)0) || ((Keyword & EnableInfo->MatchAnyKeyword) && ((Keyword & EnableInfo->MatchAllKeyword) == EnableInfo->MatchAllKeyword)))
293     Возвращает TRUE
297 Возвращает FALSE
```

<a id="sym-2088846"></a>

## McGenEventEnabled

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 310 · function

```
BOOLEAN McGenEventEnabled(_In_ PMCGEN_TRACE_CONTEXT EnableInfo,_In_ PCEVENT_DESCRIPTOR EventDescriptor)
```

Возвращает результат McGenLevelKeywordEnabled с аргументами EnableInfo, EventDescriptor->Level, EventDescriptor->Keyword. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–316

```
315 Возвращает McGenLevelKeywordEnabled(EnableInfo, EventDescriptor->Level, EventDescriptor->Keyword)
```

<a id="sym-2088847"></a>

## McGenControlCallbackV2

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 326 · function

```
DECLSPEC_NOINLINE VOID __stdcall McGenControlCallbackV2(_In_ LPCGUID SourceId,_In_ ULONG ControlCode,_In_ UCHAR Level,_In_ ULONGLONG MatchAnyKeyword,_In_ ULONGLONG MatchAllKeyword,_In_opt_ PEVENT_FILTER_DESCRIPTOR FilterData,_Inout_opt_ PVOID CallbackContext)
```

AST · строки 326–426

```
367 Объявляет — PMCGEN_TRACE_CONTEXT Ctx = (PMCGEN_TRACE_CONTEXT)CallbackContext;
368 Объявляет — ULONG Ix;
369 Ветка препроцессора — #ifndef MCGEN_PRIVATE_ENABLE_CALLBACK_V2
370   Вызывает UNREFERENCED_PARAMETER(SourceId)
371   Вызывает UNREFERENCED_PARAMETER(FilterData)
374 Если (Ctx == NULL)
375   Завершает вызов без значения
378 Выбор ветви — switch (ControlCode)
380   Ветка EVENT_CONTROL_CODE_ENABLE_PROVIDER
381     Записывает в Ctx->Level значение Level
382     Записывает в Ctx->MatchAnyKeyword значение MatchAnyKeyword
383     Записывает в Ctx->MatchAllKeyword значение MatchAllKeyword
384     Записывает в Ctx->IsEnabled значение EVENT_CONTROL_CODE_ENABLE_PROVIDER
386     Цикл — for (Ix = 0; Ix < Ctx->EnableBitsCount; Ix += 1)
387       Если (McGenLevelKeywordEnabled(Ctx, Ctx->EnableLevel[Ix], Ctx->EnableKeyWords[Ix]) != FALSE)
388         Обновляет Ctx->EnableBitMask[Ix >> 5] операцией |= с (1 << (Ix % 32))
389       Иначе
390         Обновляет Ctx->EnableBitMask[Ix >> 5] операцией &= с ~(1 << (Ix % 32))
393     Выходит из ближайшего цикла или switch — break;
395   Ветка EVENT_CONTROL_CODE_DISABLE_PROVIDER
396     Записывает в Ctx->IsEnabled значение EVENT_CONTROL_CODE_DISABLE_PROVIDER
397     Записывает в Ctx->Level значение 0
398     Записывает в Ctx->MatchAnyKeyword значение 0
399     Записывает в Ctx->MatchAllKeyword значение 0
400     Если (Ctx->EnableBitsCount > 0)
401       Операция — #pragma warning(suppress: 26451) // Arithmetic overflow cannot occur, no matter the value of EnableBitCount
402       Вызывает RtlZeroMemory(Ctx->EnableBitMask, (((Ctx->EnableBitsCount - 1) / 32) + 1) * sizeof(ULONG))
404     Выходит из ближайшего цикла или switch — break;
406   Ветка default
407     Выходит из ближайшего цикла или switch — break;
410 Ветка препроцессора — #ifdef MCGEN_PRIVATE_ENABLE_CALLBACK_V2
414   Вызывает MCGEN_PRIVATE_ENABLE_CALLBACK_V2( SourceId, ControlCode, Level, MatchAnyKeyword, MatchAllKeyword, FilterData, CallbackContext )
425 Завершает вызов без значения
```

<a id="sym-2088848"></a>

## _mcgen_PASTE2

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 457 · prototype

```
meta:struct _mcgen_PASTE2(MCGEN_EVENTREGISTER_definition_must_be_an_unqualified_identifier_,MCGEN_EVENTREGISTER)
```

[Одноимённые определения макроса](macros.md#macro-2257)

Комментарий исходника

```
Trigger an error if MCGEN_EVENTREGISTER is not an unqualified (simple) identifier:
```

<a id="sym-2088849"></a>

## _mcgen_PASTE2

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 470 · prototype

```
meta:struct _mcgen_PASTE2(MCGEN_EVENTUNREGISTER_definition_must_be_an_unqualified_identifier_,MCGEN_EVENTUNREGISTER)
```

[Одноимённые определения макроса](macros.md#macro-2257)

Комментарий исходника

```
Trigger an error if MCGEN_EVENTUNREGISTER is not an unqualified (simple) identifier:
```

<a id="sym-2088850"></a>

## _mcgen_PASTE2

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 483 · prototype

```
meta:struct _mcgen_PASTE2(MCGEN_EVENTSETINFORMATION_definition_must_be_an_unqualified_identifier_,MCGEN_EVENTSETINFORMATION)
```

[Одноимённые определения макроса](macros.md#macro-2257)

Комментарий исходника

```
Trigger an error if MCGEN_EVENTSETINFORMATION is not an unqualified (simple) identifier:
```

<a id="sym-2088851"></a>

## _mcgen_PASTE2

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 496 · prototype

```
meta:struct _mcgen_PASTE2(MCGEN_EVENTWRITETRANSFER_definition_must_be_an_unqualified_identifier_,MCGEN_EVENTWRITETRANSFER)
```

[Одноимённые определения макроса](macros.md#macro-2257)

Комментарий исходника

```
Trigger an error if MCGEN_EVENTWRITETRANSFER is not an unqualified (simple) identifier:
```

<a id="sym-2088852"></a>

## UNREFERENCED_PARAMETER

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 526 · prototype

```
UNREFERENCED_PARAMETER(ActivityId)
```

[Одноимённые определения макроса](macros.md#macro-2004)

Комментарий исходника

```
Some customized MCGEN_EVENTWRITETRANSFER macros might ignore ActivityId.
```

<a id="sym-2088853"></a>

## McGenEventRegister

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 561 · function

```
DECLSPEC_NOINLINE ULONG __stdcall McGenEventRegister(_In_ LPCGUID ProviderId,_In_opt_ _mcgen_PENABLECALLBACK EnableCallback,_In_opt_ PVOID CallbackContext,_Inout_ PREGHANDLE RegHandle)
```

AST · строки 561–604

```
592 Объявляет — ULONG Error;
594 Если (*RegHandle != 0)
596   Записывает в Error значение 0
598 Иначе
600   Записывает в Error значение MCGEN_EVENTREGISTER(ProviderId, EnableCallback, CallbackContext, RegHandle)
603 Возвращает Error
```

<a id="sym-2088854"></a>

## McGenEventUnregister

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 613 · function

```
DECLSPEC_NOINLINE ULONG __stdcall McGenEventUnregister(_Inout_ PREGHANDLE RegHandle)
```

AST · строки 613–645

```
632 Объявляет — ULONG Error;
634 Если (*RegHandle == 0)
636   Записывает в Error значение 0
638 Иначе
640   Записывает в Error значение MCGEN_EVENTUNREGISTER(*RegHandle)
641   Записывает в *RegHandle значение (REGHANDLE)0
644 Возвращает Error
```

<a id="sym-2088855"></a>

## _mcgen_PASTE2

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 787 · function

```
ULONG __stdcall _mcgen_PASTE2(_mcgen_RegisterForContext_microsoft_windows_mimalloc_,MCGEN_EVENTREGISTER)
```

AST · строки 787–802

```
791 Вызывает RtlZeroMemory(pContext, sizeof(*pContext))
792 Записывает в pContext->Context.Logger значение (ULONG_PTR)ETW_MI_Provider_Traits
793 Записывает в pContext->Context.EnableBitsCount значение 1
794 Записывает в pContext->Context.EnableBitMask значение pContext->EnableBits
795 Записывает в pContext->Context.EnableKeyWords значение microsoft_windows_mimallocKeywords
796 Записывает в pContext->Context.EnableLevel значение microsoft_windows_mimallocLevels
797 Возвращает McGenEventRegister( pProviderId, McGenControlCallbackV2, &pContext->Context, &pContext->Context.RegistrationHandle)
```

<a id="sym-2088856"></a>

## _mcgen_CheckContextType_microsoft_windows_mimalloc

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 808 · function

```
_Ret_ McGenContext_microsoft_windows_mimalloc * _mcgen_CheckContextType_microsoft_windows_mimalloc(_In_ McGenContext_microsoft_windows_mimalloc * pContext)
```

AST · строки 808–811

```
810 Возвращает pContext
```

<a id="sym-2088857"></a>

## _mcgen_PASTE2

Source/ThirdParty/mimalloc/2.1.2/src/prim/windows/etw.h, строка 882 · function

```
ETW_INLINE ULONG _mcgen_PASTE2(McTemplateU0xx_,MCGEN_EVENTWRITETRANSFER)
```

AST · строки 882–898

```
889 Операция — #define McTemplateU0xx_ARGCOUNT 2
891 Объявляет — EVENT_DATA_DESCRIPTOR EventData[McTemplateU0xx_ARGCOUNT + 1];
893 Вызывает EventDataDescCreate(&EventData[1],&_Arg0, sizeof(const unsigned __int64) )
895 Вызывает EventDataDescCreate(&EventData[2],&_Arg1, sizeof(const unsigned __int64) )
897 Возвращает McGenEventWrite(Context, Descriptor, NULL, McTemplateU0xx_ARGCOUNT + 1, EventData)
```

<a id="sym-2088858"></a>

## nanoflann::pi_const

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 89 · function

```
T nanoflann::pi_const()
```

AST · строки 89–92

```
91 Возвращает static_cast<T>(3.14159265358979323846)
```

<a id="sym-2088859"></a>

## nanoflann::resize

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 124 · function

```
std::enable_if<has_resize<Container>::value,void>::type nanoflann::resize(Container & c,const size_t nElements)
```

Передаёт управление c.resize с аргументами nElements. Сам вызов записан как отдельная инструкция.

AST · строки 124–128

```
127 Вызывает c.resize(nElements)
```

<a id="sym-2088860"></a>

## nanoflann::resize

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 136 · function

```
std::enable_if<!has_resize<Container>::value,void>::type nanoflann::resize(Container & c,const size_t nElements)
```

AST · строки 136–140

```
138 Если (nElements != c.size())
139   Вызывает NANOFLANN_THROW_WRAPPER(std::logic_error("Try to change the size of a std::array."))
```

<a id="sym-2088861"></a>

## nanoflann::assign

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 146 · function

```
std::enable_if<has_assign<Container>::value,void>::type nanoflann::assign(Container & c,const size_t nElements,const T & value)
```

Передаёт управление c.assign с аргументами nElements, value. Сам вызов записан как отдельная инструкция.

AST · строки 146–150

```
149 Вызывает c.assign(nElements, value)
```

<a id="sym-2088862"></a>

## nanoflann::assign

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 157 · function

```
std::enable_if<!has_assign<Container>::value,void>::type nanoflann::assign(Container & c,const size_t nElements,const T & value)
```

AST · строки 157–160

```
159 Цикл — for (size_t i = 0; i < nElements; i++)
159   Записывает в c[i] значение value
```

<a id="sym-2088863"></a>

## nanoflann::KNNResultSet::KNNResultSet

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 181 · function

```
nanoflann::KNNResultSet::KNNResultSet(CountType capacity_)
```

AST · строки 181–184

```
182 Инициализирует — : indices(0), dists(0), capacity(capacity_), count(0)
183 Пустое тело функции.
```

<a id="sym-2088864"></a>

## nanoflann::KNNResultSet::init

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 186 · function

```
void nanoflann::KNNResultSet::init(IndexType * indices_,DistanceType * dists_)
```

AST · строки 186–193

```
188 Записывает в indices значение indices_
189 Записывает в dists значение dists_
190 Записывает в count значение 0
191 Если (capacity)
192   Записывает в dists[capacity - 1] значение (std::numeric_limits<DistanceType>::max)()
```

<a id="sym-2088865"></a>

## nanoflann::KNNResultSet::size

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 195 · function

```
CountType nanoflann::KNNResultSet::size() const
```

AST · строки 195–195

```
195 Возвращает count
```

<a id="sym-2088866"></a>

## nanoflann::KNNResultSet::full

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 197 · function

```
bool nanoflann::KNNResultSet::full() const
```

Результат определяет оператор == для левого операнда count и правого операнда capacity.

AST · строки 197–197

```
197 Возвращает count == capacity
```

<a id="sym-2088867"></a>

## nanoflann::KNNResultSet::addPoint

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 204 · function

```
bool nanoflann::KNNResultSet::addPoint(DistanceType dist,IndexType index)
```

AST с фрагментами · строки 204–237

```
206 Объявляет — CountType i;
207 Цикл — for (i = count; i > 0; --i)
209   Ветка препроцессора — #ifdef NANOFLANN_FIRST_MATCH // If defined and two points have the same
212     Если ((dists[i - 1] > dist) || ((dist == dists[i - 1]) && (indices[i - 1] > index)))
215       Операция — #else
216       Если (dists[i - 1] > dist)
218         Операция — #endif
219         Если (i < capacity)
221           Записывает в dists[i] значение dists[i - 1]
222           Записывает в indices[i] значение indices[i - 1]
225       Иначе
226         Выходит из ближайшего цикла или switch — break;
228     Если (i < capacity)
230       Записывает в dists[i] значение dist
231       Записывает в indices[i] значение index
233     Если (count < capacity)
233       Операция — count++
236     Возвращает true
```

<a id="sym-2088868"></a>

## nanoflann::KNNResultSet::worstDist

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 239 · function

```
DistanceType nanoflann::KNNResultSet::worstDist() const
```

AST · строки 239–239

```
239 Возвращает dists[capacity - 1]
```

<a id="sym-2088869"></a>

## nanoflann::IndexDist_Sorter::operator ()

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 247 · function

```
bool nanoflann::IndexDist_Sorter::operator ()(const PairType & p1,const PairType & p2) const
```

Результат определяет оператор < для левого операнда p1.second и правого операнда p2.second.

AST · строки 247–250

```
249 Возвращает p1.second < p2.second
```

<a id="sym-2088870"></a>

## nanoflann::RadiusResultSet::RadiusResultSet

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 268 · function

```
nanoflann::RadiusResultSet::RadiusResultSet(DistanceType radius_,std::vector<std::pair<IndexType,DistanceType>> & indices_dists)
```

AST · строки 268–274

```
271 Инициализирует — : radius(radius_), m_indices_dists(indices_dists)
273 Вызывает init()
```

<a id="sym-2088871"></a>

## nanoflann::RadiusResultSet::init

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 276 · function

```
void nanoflann::RadiusResultSet::init()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–276

```
276 Вызывает clear()
```

<a id="sym-2088872"></a>

## nanoflann::RadiusResultSet::clear

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 277 · function

```
void nanoflann::RadiusResultSet::clear()
```

Передаёт управление m_indices_dists.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 277–277

```
277 Вызывает m_indices_dists.clear()
```

<a id="sym-2088873"></a>

## nanoflann::RadiusResultSet::size

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 279 · function

```
size_t nanoflann::RadiusResultSet::size() const
```

Возвращает результат m_indices_dists.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает m_indices_dists.size()
```

<a id="sym-2088874"></a>

## nanoflann::RadiusResultSet::full

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 281 · function

```
bool nanoflann::RadiusResultSet::full() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–281

```
281 Возвращает true
```

<a id="sym-2088875"></a>

## nanoflann::RadiusResultSet::addPoint

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 288 · function

```
bool nanoflann::RadiusResultSet::addPoint(DistanceType dist,IndexType index)
```

AST · строки 288–293

```
290 Если (dist < radius)
291   Вызывает m_indices_dists.push_back(std::make_pair(index, dist))
292 Возвращает true
```

<a id="sym-2088876"></a>

## nanoflann::RadiusResultSet::worstDist

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 295 · function

```
DistanceType nanoflann::RadiusResultSet::worstDist() const
```

AST · строки 295–295

```
295 Возвращает radius
```

<a id="sym-2088877"></a>

## nanoflann::RadiusResultSet::worst_item

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 301 · function

```
std::pair<IndexType,DistanceType> nanoflann::RadiusResultSet::worst_item() const
```

AST · строки 301–312

```
303 Если (m_indices_dists.empty())
304   Вызывает NANOFLANN_THROW_WRAPPER(std::runtime_error( "Cannot invoke RadiusResultSet::worst_item() on " "an empty list of results."))
307 Операция — using DistIt = typename std::vector< std::pair<IndexType, DistanceType>>::const_iterator;
309 Объявляет — DistIt it = std::max_element( m_indices_dists.begin(), m_indices_dists.end(), IndexDist_Sorter());
311 Возвращает *it
```

<a id="sym-2088878"></a>

## nanoflann::save_value

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 320 · function

```
void nanoflann::save_value(std::ostream & stream,const T & value)
```

AST · строки 320–323

```
322 Вызывает stream.write(reinterpret_cast<const char*>(&value), sizeof(T))
```

<a id="sym-2088879"></a>

## nanoflann::save_value

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 326 · function

```
void nanoflann::save_value(std::ostream & stream,const std::vector<T> & value)
```

AST · строки 326–331

```
328 Объявляет — size_t size = value.size();
329 Вызывает stream.write(reinterpret_cast<const char*>(&size), sizeof(size_t))
330 Вызывает stream.write(reinterpret_cast<const char*>(value.data()), sizeof(T) * size)
```

<a id="sym-2088880"></a>

## nanoflann::load_value

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 334 · function

```
void nanoflann::load_value(std::istream & stream,T & value)
```

AST · строки 334–337

```
336 Вызывает stream.read(reinterpret_cast<char*>(&value), sizeof(T))
```

<a id="sym-2088881"></a>

## nanoflann::load_value

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 340 · function

```
void nanoflann::load_value(std::istream & stream,std::vector<T> & value)
```

AST · строки 340–346

```
342 Объявляет — size_t size;
343 Вызывает stream.read(reinterpret_cast<char*>(&size), sizeof(size_t))
344 Вызывает value.resize(size)
345 Вызывает stream.read(reinterpret_cast<char*>(value.data()), sizeof(T) * size)
```

<a id="sym-2088882"></a>

## nanoflann::L1_Adaptor::L1_Adaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 376 · function

```
nanoflann::L1_Adaptor::L1_Adaptor(const DataSource & _data_source)
```

AST · строки 376–376

```
376 Инициализирует — : data_source(_data_source)
376 Пустое тело функции.
```

<a id="sym-2088883"></a>

## nanoflann::L1_Adaptor::evalMetric

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 378 · function

```
DistanceType nanoflann::L1_Adaptor::evalMetric(const T * a,const AccessorType b_idx,size_t size,DistanceType worst_dist=-1) const
```

AST · строки 378–407

```
382 Объявляет — DistanceType result = DistanceType();
383 Объявляет — const T* last = a + size;
384 Объявляет — const T* lastgroup = last - 3;
385 Объявляет — size_t d = 0;
388 Цикл с условием — while (a < lastgroup)
390   Объявляет — const DistanceType diff0 = std::abs(a[0] - data_source.kdtree_get_pt(b_idx, d++));
392   Объявляет — const DistanceType diff1 = std::abs(a[1] - data_source.kdtree_get_pt(b_idx, d++));
394   Объявляет — const DistanceType diff2 = std::abs(a[2] - data_source.kdtree_get_pt(b_idx, d++));
396   Объявляет — const DistanceType diff3 = std::abs(a[3] - data_source.kdtree_get_pt(b_idx, d++));
398   Обновляет result операцией += с diff0 + diff1 + diff2 + diff3
399   Обновляет a операцией += с 4
400   Если ((worst_dist > 0) && (result > worst_dist))
400     Возвращает result
404 Цикл с условием — while (a < last)
405   Обновляет result операцией += с std::abs(*a++ - data_source.kdtree_get_pt(b_idx, d++))
406 Возвращает result
```

<a id="sym-2088884"></a>

## nanoflann::L1_Adaptor::accum_dist

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 410 · function

```
DistanceType nanoflann::L1_Adaptor::accum_dist(const U a,const V b,const size_t) const
```

Возвращает результат std::abs с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает std::abs(a - b)
```

<a id="sym-2088885"></a>

## nanoflann::L2_Adaptor::L2_Adaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 436 · function

```
nanoflann::L2_Adaptor::L2_Adaptor(const DataSource & _data_source)
```

AST · строки 436–436

```
436 Инициализирует — : data_source(_data_source)
436 Пустое тело функции.
```

<a id="sym-2088886"></a>

## nanoflann::L2_Adaptor::evalMetric

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 438 · function

```
DistanceType nanoflann::L2_Adaptor::evalMetric(const T * a,const AccessorType b_idx,size_t size,DistanceType worst_dist=-1) const
```

AST · строки 438–472

```
442 Объявляет — DistanceType result = DistanceType();
443 Объявляет — const T* last = a + size;
444 Объявляет — const T* lastgroup = last - 3;
445 Объявляет — size_t d = 0;
448 Цикл с условием — while (a < lastgroup)
450   Объявляет — const DistanceType diff0 = a[0] - data_source.kdtree_get_pt(b_idx, d++);
452   Объявляет — const DistanceType diff1 = a[1] - data_source.kdtree_get_pt(b_idx, d++);
454   Объявляет — const DistanceType diff2 = a[2] - data_source.kdtree_get_pt(b_idx, d++);
456   Объявляет — const DistanceType diff3 = a[3] - data_source.kdtree_get_pt(b_idx, d++);
458   Обновляет result операцией += с diff0 * diff0 + diff1 * diff1 + diff2 * diff2 + diff3 * diff3
460   Обновляет a операцией += с 4
461   Если ((worst_dist > 0) && (result > worst_dist))
461     Возвращает result
465 Цикл с условием — while (a < last)
467   Объявляет — const DistanceType diff0 = *a++ - data_source.kdtree_get_pt(b_idx, d++);
469   Обновляет result операцией += с diff0 * diff0
471 Возвращает result
```

<a id="sym-2088887"></a>

## nanoflann::L2_Adaptor::accum_dist

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 475 · function

```
DistanceType nanoflann::L2_Adaptor::accum_dist(const U a,const V b,const size_t) const
```

AST · строки 475–478

```
477 Возвращает (a - b) * (a - b)
```

<a id="sym-2088888"></a>

## nanoflann::L2_Simple_Adaptor::L2_Simple_Adaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 501 · function

```
nanoflann::L2_Simple_Adaptor::L2_Simple_Adaptor(const DataSource & _data_source)
```

AST · строки 501–504

```
502 Инициализирует — : data_source(_data_source)
503 Пустое тело функции.
```

<a id="sym-2088889"></a>

## nanoflann::L2_Simple_Adaptor::evalMetric

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 506 · function

```
DistanceType nanoflann::L2_Simple_Adaptor::evalMetric(const T * a,const AccessorType b_idx,size_t size) const
```

AST · строки 506–517

```
509 Объявляет — DistanceType result = DistanceType();
510 Цикл — for (size_t i = 0; i < size; ++i)
512   Объявляет — const DistanceType diff = a[i] - data_source.kdtree_get_pt(b_idx, i);
514   Обновляет result операцией += с diff * diff
516 Возвращает result
```

<a id="sym-2088890"></a>

## nanoflann::L2_Simple_Adaptor::accum_dist

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 520 · function

```
DistanceType nanoflann::L2_Simple_Adaptor::accum_dist(const U a,const V b,const size_t) const
```

AST · строки 520–523

```
522 Возвращает (a - b) * (a - b)
```

<a id="sym-2088891"></a>

## nanoflann::SO2_Adaptor::SO2_Adaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 546 · function

```
nanoflann::SO2_Adaptor::SO2_Adaptor(const DataSource & _data_source)
```

AST · строки 546–546

```
546 Инициализирует — : data_source(_data_source)
546 Пустое тело функции.
```

<a id="sym-2088892"></a>

## nanoflann::SO2_Adaptor::evalMetric

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 548 · function

```
DistanceType nanoflann::SO2_Adaptor::evalMetric(const T * a,const AccessorType b_idx,size_t size) const
```

AST · строки 548–553

```
551 Возвращает accum_dist( a[size - 1], data_source.kdtree_get_pt(b_idx, size - 1), size - 1)
```

<a id="sym-2088893"></a>

## nanoflann::SO2_Adaptor::accum_dist

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 558 · function

```
DistanceType nanoflann::SO2_Adaptor::accum_dist(const U a,const V b,const size_t) const
```

AST · строки 558–568

```
560 Объявляет — DistanceType result = DistanceType();
561 Объявляет — DistanceType PI = pi_const<DistanceType>();
562 Записывает в result значение b - a
563 Если (result > PI)
564   Обновляет result операцией -= с 2 * PI
565 Иначе
565   Если (result < -PI)
566     Обновляет result операцией += с 2 * PI
567 Возвращает result
```

<a id="sym-2088894"></a>

## nanoflann::SO3_Adaptor::SO3_Adaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 592 · function

```
nanoflann::SO3_Adaptor::SO3_Adaptor(const DataSource & _data_source)
```

AST · строки 592–595

```
593 Инициализирует — : distance_L2_Simple(_data_source)
594 Пустое тело функции.
```

<a id="sym-2088895"></a>

## nanoflann::SO3_Adaptor::evalMetric

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 597 · function

```
DistanceType nanoflann::SO3_Adaptor::evalMetric(const T * a,const AccessorType b_idx,size_t size) const
```

Возвращает результат distance_L2_Simple.evalMetric с аргументами a, b_idx, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–601

```
600 Возвращает distance_L2_Simple.evalMetric(a, b_idx, size)
```

<a id="sym-2088896"></a>

## nanoflann::SO3_Adaptor::accum_dist

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 604 · function

```
DistanceType nanoflann::SO3_Adaptor::accum_dist(const U a,const V b,const size_t idx) const
```

Возвращает результат distance_L2_Simple.accum_dist с аргументами a, b, idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает distance_L2_Simple.accum_dist(a, b, idx)
```

<a id="sym-2088897"></a>

## nanoflann::KDTreeSingleIndexAdaptorParams::KDTreeSingleIndexAdaptorParams

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 664 · function

```
nanoflann::KDTreeSingleIndexAdaptorParams::KDTreeSingleIndexAdaptorParams(size_t _leaf_max_size=10)
```

AST · строки 664–667

```
665 Инициализирует — : leaf_max_size(_leaf_max_size)
666 Пустое тело функции.
```

<a id="sym-2088898"></a>

## nanoflann::SearchParams::SearchParams

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 677 · function

```
nanoflann::SearchParams::SearchParams(int checks_IGNORED_=32,float eps_=0,bool sorted_=true)
```

AST · строки 677–680

```
678 Инициализирует — : checks(checks_IGNORED_), eps(eps_), sorted(sorted_)
679 Пустое тело функции.
```

<a id="sym-2088899"></a>

## nanoflann::allocate

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 701 · function

```
T * nanoflann::allocate(size_t count=1)
```

AST · строки 701–705

```
703 Объявляет — T* mem = static_cast<T*>(::malloc(sizeof(T) * count));
704 Возвращает mem
```

<a id="sym-2088900"></a>

## nanoflann::PooledAllocator::internal_init

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 741 · function

```
void nanoflann::PooledAllocator::internal_init()
```

AST · строки 741–747

```
743 Записывает в remaining значение 0
744 Записывает в base значение nullptr
745 Записывает в usedMemory значение 0
746 Записывает в wastedMemory значение 0
```

<a id="sym-2088901"></a>

## nanoflann::PooledAllocator::PooledAllocator

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 756 · function

```
nanoflann::PooledAllocator::PooledAllocator()
```

Передаёт управление internal_init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 756–756

```
756 Вызывает internal_init()
```

<a id="sym-2088902"></a>

## nanoflann::PooledAllocator::~PooledAllocator

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 761 · function

```
nanoflann::PooledAllocator::~PooledAllocator()
```

Передаёт управление free_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 761–761

```
761 Вызывает free_all()
```

<a id="sym-2088903"></a>

## nanoflann::PooledAllocator::free_all

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 764 · function

```
void nanoflann::PooledAllocator::free_all()
```

AST · строки 764–774

```
766 Цикл с условием — while (base != nullptr)
768   Объявляет — void* prev = *(static_cast<void**>(base));
770   Вызывает ::free(base)
771   Записывает в base значение prev
773 Вызывает internal_init()
```

<a id="sym-2088904"></a>

## nanoflann::PooledAllocator::malloc

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 780 · function

```
void * nanoflann::PooledAllocator::malloc(const size_t req_size)
```

AST · строки 780–827

```
786 Объявляет — const Size size = (req_size + (WORDSIZE - 1)) & ~(WORDSIZE - 1);
791 Если (size > remaining)
793   Обновляет wastedMemory операцией += с remaining
796   Объявляет — const Size blocksize = (size + sizeof(void*) + (WORDSIZE - 1) > BLOCKSIZE) ? size + sizeof(void*) + (WORDSIZE - 1) : BLOCKSIZE;
802   Объявляет — void* m = ::malloc(blocksize);
803   Если (!m)
805     Вызывает fprintf(stderr, "Failed to allocate memory.\n")
806     Вызывает NANOFLANN_THROW_WRAPPER(std::bad_alloc())
810   Записывает в static_cast<void**>(m)[0] значение base
811   Записывает в base значение m
813   Объявляет — Size shift = 0;
817   Записывает в remaining значение blocksize - sizeof(void*) - shift
818   Записывает в loc значение (static_cast<char*>(m) + sizeof(void*) + shift)
820 Объявляет — void* rloc = loc;
821 Записывает в loc значение static_cast<char*>(loc) + size
822 Обновляет remaining операцией -= с size
824 Обновляет usedMemory операцией += с size
826 Возвращает rloc
```

<a id="sym-2088905"></a>

## nanoflann::PooledAllocator::allocate

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 837 · function

```
T * nanoflann::PooledAllocator::allocate(const size_t count=1)
```

AST · строки 837–841

```
839 Объявляет — T* mem = static_cast<T*>(this->malloc(sizeof(T) * count));
840 Возвращает mem
```

<a id="sym-2088906"></a>

## nanoflann::KDTreeBaseClass::freeIndex

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 885 · function

```
void nanoflann::KDTreeBaseClass::freeIndex(Derived & obj)
```

AST · строки 885–890

```
887 Вызывает obj.pool.free_all()
888 Записывает в obj.root_node значение nullptr
889 Записывает в obj.m_size_at_index_build значение 0
```

<a id="sym-2088907"></a>

## nanoflann::KDTreeBaseClass::size

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 967 · function

```
Size nanoflann::KDTreeBaseClass::size(const Derived & obj) const
```

AST · строки 967–967

```
967 Возвращает obj.m_size
```

<a id="sym-2088908"></a>

## nanoflann::KDTreeBaseClass::veclen

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 970 · function

```
Size nanoflann::KDTreeBaseClass::veclen(const Derived & obj)
```

AST · строки 970–970

```
970 Возвращает DIM > 0 ? DIM : obj.dim
```

<a id="sym-2088909"></a>

## nanoflann::KDTreeBaseClass::dataset_get

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 973 · function

```
ElementType nanoflann::KDTreeBaseClass::dataset_get(const Derived & obj,AccessorType element,Dimension component) const
```

Возвращает результат obj.dataset.kdtree_get_pt с аргументами element, component. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–977

```
976 Возвращает obj.dataset.kdtree_get_pt(element, component)
```

<a id="sym-2088910"></a>

## nanoflann::KDTreeBaseClass::usedMemory

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 983 · function

```
Size nanoflann::KDTreeBaseClass::usedMemory(Derived & obj)
```

AST · строки 983–988

```
985 Возвращает obj.pool.usedMemory + obj.pool.wastedMemory + obj.dataset.kdtree_get_point_count() * sizeof(AccessorType)
```

<a id="sym-2088911"></a>

## nanoflann::KDTreeBaseClass::computeMinMax

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 990 · function

```
void nanoflann::KDTreeBaseClass::computeMinMax(const Derived & obj,Offset ind,Size count,Dimension element,ElementType & min_elem,ElementType & max_elem)
```

AST · строки 990–1002

```
994 Записывает в min_elem значение dataset_get(obj, vAcc[ind], element)
995 Записывает в max_elem значение min_elem
996 Цикл — for (Offset i = 1; i < count; ++i)
998   Объявляет — ElementType val = dataset_get(obj, vAcc[ind + i], element);
999   Если (val < min_elem)
999     Записывает в min_elem значение val
1000   Если (val > max_elem)
1000     Записывает в max_elem значение val
```

<a id="sym-2088912"></a>

## nanoflann::KDTreeBaseClass::divideTree

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1011 · function

```
NodePtr nanoflann::KDTreeBaseClass::divideTree(Derived & obj,const Offset left,const Offset right,BoundingBox & bbox)
```

AST · строки 1011–1068

```
1014 Объявляет — NodePtr node = obj.pool.template allocate<Node>();
1017 Если ((right - left) <= static_cast<Offset>(obj.m_leaf_max_size))
1019   Записывает в node->child1 значение node->child2 = nullptr
1020   Записывает в node->node_type.lr.left значение left
1021   Записывает в node->node_type.lr.right значение right
1024   Цикл — for (Dimension i = 0; i < (DIM > 0 ? DIM : obj.dim); ++i)
1026     Записывает в bbox[i].low значение dataset_get(obj, obj.vAcc[left], i)
1027     Записывает в bbox[i].high значение dataset_get(obj, obj.vAcc[left], i)
1029   Цикл — for (Offset k = left + 1; k < right; ++k)
1031     Цикл — for (Dimension i = 0; i < (DIM > 0 ? DIM : obj.dim); ++i)
1033       Если (bbox[i].low > dataset_get(obj, obj.vAcc[k], i))
1034         Записывает в bbox[i].low значение dataset_get(obj, obj.vAcc[k], i)
1035       Если (bbox[i].high < dataset_get(obj, obj.vAcc[k], i))
1036         Записывает в bbox[i].high значение dataset_get(obj, obj.vAcc[k], i)
1040 Иначе
1042   Объявляет — Offset idx;
1043   Объявляет — Dimension cutfeat;
1044   Объявляет — DistanceType cutval;
1045   Вызывает middleSplit_(obj, left, right - left, idx, cutfeat, cutval, bbox)
1047   Записывает в node->node_type.sub.divfeat значение cutfeat
1049   Объявляет — BoundingBox left_bbox(bbox);
1050   Записывает в left_bbox[cutfeat].high значение cutval
1051   Записывает в node->child1 значение divideTree(obj, left, left + idx, left_bbox)
1053   Объявляет — BoundingBox right_bbox(bbox);
1054   Записывает в right_bbox[cutfeat].low значение cutval
1055   Записывает в node->child2 значение divideTree(obj, left + idx, right, right_bbox)
1057   Записывает в node->node_type.sub.divlow значение left_bbox[cutfeat].high
1058   Записывает в node->node_type.sub.divhigh значение right_bbox[cutfeat].low
1060   Цикл — for (Dimension i = 0; i < (DIM > 0 ? DIM : obj.dim); ++i)
1062     Записывает в bbox[i].low значение std::min(left_bbox[i].low, right_bbox[i].low)
1063     Записывает в bbox[i].high значение std::max(left_bbox[i].high, right_bbox[i].high)
1067 Возвращает node
```

<a id="sym-2088913"></a>

## nanoflann::KDTreeBaseClass::middleSplit_

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1070 · function

```
void nanoflann::KDTreeBaseClass::middleSplit_(Derived & obj,Offset ind,Size count,Offset & index,Dimension & cutfeat,DistanceType & cutval,const BoundingBox & bbox)
```

AST · строки 1070–1119

```
1074 Объявляет — const auto EPS = static_cast<DistanceType>(0.00001);
1075 Объявляет — ElementType max_span = bbox[0].high - bbox[0].low;
1076 Цикл — for (Dimension i = 1; i < (DIM > 0 ? DIM : obj.dim); ++i)
1078   Объявляет — ElementType span = bbox[i].high - bbox[i].low;
1079   Если (span > max_span)
1079     Записывает в max_span значение span
1081 Объявляет — ElementType max_spread = -1;
1082 Записывает в cutfeat значение 0
1083 Цикл — for (Dimension i = 0; i < (DIM > 0 ? DIM : obj.dim); ++i)
1085   Объявляет — ElementType span = bbox[i].high - bbox[i].low;
1086   Если (span > (1 - EPS) * max_span)
1088     Объявляет — ElementType min_elem, max_elem;
1089     Вызывает computeMinMax(obj, ind, count, i, min_elem, max_elem)
1090     Объявляет — ElementType spread = max_elem - min_elem;
1091     Если (spread > max_spread)
1093       Записывает в cutfeat значение i
1094       Записывает в max_spread значение spread
1099 Объявляет — DistanceType split_val = (bbox[cutfeat].low + bbox[cutfeat].high) / 2;
1100 Объявляет — ElementType min_elem, max_elem;
1101 Вызывает computeMinMax(obj, ind, count, cutfeat, min_elem, max_elem)
1103 Если (split_val < min_elem)
1104   Записывает в cutval значение min_elem
1105 Иначе
1105   Если (split_val > max_elem)
1106     Записывает в cutval значение max_elem
1107   Иначе
1108     Записывает в cutval значение split_val
1110 Объявляет — Offset lim1, lim2;
1111 Вызывает planeSplit(obj, ind, count, cutfeat, cutval, lim1, lim2)
1113 Если (lim1 > count / 2)
1114   Записывает в index значение lim1
1115 Иначе
1115   Если (lim2 < count / 2)
1116     Записывает в index значение lim2
1117   Иначе
1118     Записывает в index значение count / 2
```

<a id="sym-2088914"></a>

## nanoflann::KDTreeBaseClass::planeSplit

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1130 · function

```
void nanoflann::KDTreeBaseClass::planeSplit(Derived & obj,Offset ind,const Size count,Dimension cutfeat,DistanceType & cutval,Offset & lim1,Offset & lim2)
```

AST · строки 1130–1171

```
1135 Объявляет — Offset left = 0;
1136 Объявляет — Offset right = count - 1;
1137 Цикл — for (;;)
1139   Цикл с условием — while (left <= right && dataset_get(obj, vAcc[ind + left], cutfeat) < cutval)
1141     Операция — ++left
1142   Цикл с условием — while (right && left <= right && dataset_get(obj, vAcc[ind + right], cutfeat) >= cutval)
1144     Операция — --right
1145   Если (left > right || !right)
1146     Выходит из ближайшего цикла или switch — break;
1147   Вызывает std::swap(vAcc[ind + left], vAcc[ind + right])
1148   Операция — ++left
1149   Операция — --right
1154 Записывает в lim1 значение left
1155 Записывает в right значение count - 1
1156 Цикл — for (;;)
1158   Цикл с условием — while (left <= right && dataset_get(obj, vAcc[ind + left], cutfeat) <= cutval)
1160     Операция — ++left
1161   Цикл с условием — while (right && left <= right && dataset_get(obj, vAcc[ind + right], cutfeat) > cutval)
1163     Операция — --right
1164   Если (left > right || !right)
1165     Выходит из ближайшего цикла или switch — break;
1166   Вызывает std::swap(vAcc[ind + left], vAcc[ind + right])
1167   Операция — ++left
1168   Операция — --right
1170 Записывает в lim2 значение left
```

<a id="sym-2088915"></a>

## nanoflann::KDTreeBaseClass::computeInitialDistances

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1173 · function

```
DistanceType nanoflann::KDTreeBaseClass::computeInitialDistances(const Derived & obj,const ElementType * vec,distance_vector_t & dists) const
```

AST · строки 1173–1196

```
1177 Вызывает assert(vec)
1178 Объявляет — DistanceType distsq = DistanceType();
1180 Цикл — for (Dimension i = 0; i < (DIM > 0 ? DIM : obj.dim); ++i)
1182   Если (vec[i] < obj.root_bbox[i].low)
1184     Записывает в dists[i] значение obj.distance.accum_dist(vec[i], obj.root_bbox[i].low, i)
1186     Обновляет distsq операцией += с dists[i]
1188   Если (vec[i] > obj.root_bbox[i].high)
1190     Записывает в dists[i] значение obj.distance.accum_dist(vec[i], obj.root_bbox[i].high, i)
1192     Обновляет distsq операцией += с dists[i]
1195 Возвращает distsq
```

<a id="sym-2088916"></a>

## nanoflann::KDTreeBaseClass::save_tree

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1198 · function

```
void nanoflann::KDTreeBaseClass::save_tree(Derived & obj,std::ostream & stream,NodePtr tree)
```

AST · строки 1198–1203

```
1200 Вызывает save_value(stream, *tree)
1201 Если (tree->child1 != nullptr)
1201   Вызывает save_tree(obj, stream, tree->child1)
1202 Если (tree->child2 != nullptr)
1202   Вызывает save_tree(obj, stream, tree->child2)
```

<a id="sym-2088917"></a>

## nanoflann::KDTreeBaseClass::load_tree

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1205 · function

```
void nanoflann::KDTreeBaseClass::load_tree(Derived & obj,std::istream & stream,NodePtr & tree)
```

AST · строки 1205–1211

```
1207 Записывает в tree значение obj.pool.template allocate<Node>()
1208 Вызывает load_value(stream, *tree)
1209 Если (tree->child1 != nullptr)
1209   Вызывает load_tree(obj, stream, tree->child1)
1210 Если (tree->child2 != nullptr)
1210   Вызывает load_tree(obj, stream, tree->child2)
```

<a id="sym-2088918"></a>

## nanoflann::KDTreeBaseClass::saveIndex_

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1218 · function

```
void nanoflann::KDTreeBaseClass::saveIndex_(Derived & obj,std::ostream & stream)
```

AST · строки 1218–1226

```
1220 Вызывает save_value(stream, obj.m_size)
1221 Вызывает save_value(stream, obj.dim)
1222 Вызывает save_value(stream, obj.root_bbox)
1223 Вызывает save_value(stream, obj.m_leaf_max_size)
1224 Вызывает save_value(stream, obj.vAcc)
1225 Вызывает save_tree(obj, stream, obj.root_node)
```

<a id="sym-2088919"></a>

## nanoflann::KDTreeBaseClass::loadIndex_

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1233 · function

```
void nanoflann::KDTreeBaseClass::loadIndex_(Derived & obj,std::istream & stream)
```

AST · строки 1233–1241

```
1235 Вызывает load_value(stream, obj.m_size)
1236 Вызывает load_value(stream, obj.dim)
1237 Вызывает load_value(stream, obj.root_bbox)
1238 Вызывает load_value(stream, obj.m_leaf_max_size)
1239 Вызывает load_value(stream, obj.vAcc)
1240 Вызывает load_tree(obj, stream, obj.root_node)
```

<a id="sym-2088920"></a>

## nanoflann::KDTreeSingleIndexAdaptor::KDTreeSingleIndexAdaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1294 · prototype

```
nanoflann::KDTreeSingleIndexAdaptor::KDTreeSingleIndexAdaptor(const KDTreeSingleIndexAdaptor<Distance,DatasetAdaptor,DIM,AccessorType> &)
```

Явное объявление · строки 1294–1294

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2088921"></a>

## nanoflann::KDTreeSingleIndexAdaptor::KDTreeSingleIndexAdaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1352 · function

```
nanoflann::KDTreeSingleIndexAdaptor::KDTreeSingleIndexAdaptor(const Dimension dimensionality,const DatasetAdaptor & inputData,const KDTreeSingleIndexAdaptorParams & params={},Args &&...args)
```

AST · строки 1352–1367

```
1355 Инициализирует — : dataset(inputData), index_params(params), distance(inputData, std::forward<Args>(args)...)
1359 Записывает в BaseClassRef::root_node значение nullptr
1360 Записывает в BaseClassRef::m_size значение dataset.kdtree_get_point_count()
1361 Записывает в BaseClassRef::m_size_at_index_build значение BaseClassRef::m_size
1362 Записывает в BaseClassRef::dim значение dimensionality
1363 Если (DIM > 0)
1363   Записывает в BaseClassRef::dim значение DIM
1364 Записывает в BaseClassRef::m_leaf_max_size значение params.leaf_max_size
1366 Вызывает buildIndex()
```

<a id="sym-2088922"></a>

## nanoflann::KDTreeSingleIndexAdaptor::buildIndex

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1372 · function

```
void nanoflann::KDTreeSingleIndexAdaptor::buildIndex()
```

AST · строки 1372–1384

```
1374 Записывает в BaseClassRef::m_size значение dataset.kdtree_get_point_count()
1375 Записывает в BaseClassRef::m_size_at_index_build значение BaseClassRef::m_size
1376 Вызывает init_vind()
1377 Вызывает this->freeIndex(*this)
1378 Записывает в BaseClassRef::m_size_at_index_build значение BaseClassRef::m_size
1379 Если (BaseClassRef::m_size == 0)
1379   Завершает вызов без значения
1380 Вызывает computeBoundingBox(BaseClassRef::root_bbox)
1381 Записывает в BaseClassRef::root_node значение this->divideTree( *this, 0, BaseClassRef::m_size, BaseClassRef::root_bbox)
```

<a id="sym-2088923"></a>

## nanoflann::KDTreeSingleIndexAdaptor::findNeighbors

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1403 · function

```
bool nanoflann::KDTreeSingleIndexAdaptor::findNeighbors(RESULTSET & result,const ElementType * vec,const SearchParams & searchParams) const
```

AST · строки 1403–1427

```
1407 Вызывает assert(vec)
1408 Если (this->size(*this) == 0)
1408   Возвращает false
1409 Если (!BaseClassRef::root_node)
1410   Вызывает NANOFLANN_THROW_WRAPPER(std::runtime_error( "[nanoflann] findNeighbors() called before building the " "index."))
1413 Объявляет — float epsError = 1 + searchParams.eps;
1415 Объявляет — distance_vector_t dists;
1417 Объявляет — auto zero = static_cast<decltype(result.worstDist())>(0);
1418 Вызывает assign( dists, (DIM > 0 ? DIM : BaseClassRef::dim), zero)
1421 Объявляет — DistanceType distsq = this->computeInitialDistances(*this, vec, dists);
1422 Вызывает searchLevel( result, vec, BaseClassRef::root_node, distsq, dists, epsError)
1426 Возвращает result.full()
```

<a id="sym-2088924"></a>

## nanoflann::KDTreeSingleIndexAdaptor::knnSearch

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1438 · function

```
Size nanoflann::KDTreeSingleIndexAdaptor::knnSearch(const ElementType * query_point,const Size num_closest,AccessorType * out_indices,DistanceType * out_distances_sq,const int=10) const
```

AST · строки 1438–1448

```
1443 Объявляет — nanoflann::KNNResultSet<DistanceType, AccessorType> resultSet( num_closest);
1445 Вызывает resultSet.init(out_indices, out_distances_sq)
1446 Вызывает this->findNeighbors(resultSet, query_point, nanoflann::SearchParams())
1447 Возвращает resultSet.size()
```

<a id="sym-2088925"></a>

## nanoflann::KDTreeSingleIndexAdaptor::radiusSearch

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1466 · function

```
Size nanoflann::KDTreeSingleIndexAdaptor::radiusSearch(const ElementType * query_point,const DistanceType & radius,std::vector<std::pair<AccessorType,DistanceType>> & IndicesDists,const SearchParams & searchParams) const
```

AST · строки 1466–1479

```
1471 Объявляет — RadiusResultSet<DistanceType, AccessorType> resultSet( radius, IndicesDists);
1473 Объявляет — const Size nFound = radiusSearchCustomCallback(query_point, resultSet, searchParams);
1475 Если (searchParams.sorted)
1476   Вызывает std::sort( IndicesDists.begin(), IndicesDists.end(), IndexDist_Sorter())
1478 Возвращает nFound
```

<a id="sym-2088926"></a>

## nanoflann::KDTreeSingleIndexAdaptor::radiusSearchCustomCallback

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1487 · function

```
Size nanoflann::KDTreeSingleIndexAdaptor::radiusSearchCustomCallback(const ElementType * query_point,SEARCH_CALLBACK & resultSet,const SearchParams & searchParams=SearchParams ()) const
```

AST · строки 1487–1493

```
1491 Вызывает this->findNeighbors(resultSet, query_point, searchParams)
1492 Возвращает resultSet.size()
```

<a id="sym-2088927"></a>

## nanoflann::KDTreeSingleIndexAdaptor::init_vind

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1500 · function

```
void nanoflann::KDTreeSingleIndexAdaptor::init_vind()
```

AST · строки 1500–1508

```
1503 Записывает в BaseClassRef::m_size значение dataset.kdtree_get_point_count()
1504 Если (BaseClassRef::vAcc.size() != BaseClassRef::m_size)
1505   Вызывает BaseClassRef::vAcc.resize(BaseClassRef::m_size)
1506 Цикл — for (Size i = 0; i < BaseClassRef::m_size; i++)
1507   Записывает в BaseClassRef::vAcc[i] значение i
```

<a id="sym-2088928"></a>

## nanoflann::KDTreeSingleIndexAdaptor::computeBoundingBox

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1510 · function

```
void nanoflann::KDTreeSingleIndexAdaptor::computeBoundingBox(BoundingBox & bbox)
```

AST · строки 1510–1545

```
1512 Вызывает resize(bbox, (DIM > 0 ? DIM : BaseClassRef::dim))
1513 Если (dataset.kdtree_get_bbox(bbox))
1517 Иначе
1519   Объявляет — const Size N = dataset.kdtree_get_point_count();
1520   Если (!N)
1521     Вызывает NANOFLANN_THROW_WRAPPER(std::runtime_error( "[nanoflann] computeBoundingBox() called but " "no data points found."))
1524   Цикл — for (Dimension i = 0; i < (DIM > 0 ? DIM : BaseClassRef::dim); ++i)
1526     Записывает в bbox[i].low значение bbox[i].high = this->dataset_get(*this, BaseClassRef::vAcc[0], i)
1529   Цикл — for (Offset k = 1; k < N; ++k)
1531     Цикл — for (Dimension i = 0; i < (DIM > 0 ? DIM : BaseClassRef::dim); ++i)
1534       Если (this->dataset_get(*this, BaseClassRef::vAcc[k], i) < bbox[i].low)
1536         Записывает в bbox[i].low значение this->dataset_get(*this, BaseClassRef::vAcc[k], i)
1538       Если (this->dataset_get(*this, BaseClassRef::vAcc[k], i) > bbox[i].high)
1540         Записывает в bbox[i].high значение this->dataset_get(*this, BaseClassRef::vAcc[k], i)
```

<a id="sym-2088929"></a>

## nanoflann::KDTreeSingleIndexAdaptor::searchLevel

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1554 · function

```
bool nanoflann::KDTreeSingleIndexAdaptor::searchLevel(RESULTSET & result_set,const ElementType * vec,const NodePtr node,DistanceType mindistsq,distance_vector_t & dists,const float epsError) const
```

AST · строки 1554–1633

```
1560 Если ((node->child1 == nullptr) && (node->child2 == nullptr))
1564   Объявляет — DistanceType worst_dist = result_set.worstDist();
1565   Цикл — for (Offset i = node->node_type.lr.left; i < node->node_type.lr.right; ++i)
1568     Объявляет — const AccessorType accessor = BaseClassRef::vAcc[i];
1570     Объявляет — DistanceType dist = distance.evalMetric( vec, accessor, (DIM > 0 ? DIM : BaseClassRef::dim));
1572     Если (dist < worst_dist)
1574       Если (!result_set.addPoint(dist, BaseClassRef::vAcc[i]))
1578         Возвращает false
1582   Возвращает true
1586 Объявляет — Dimension idx = node->node_type.sub.divfeat;
1587 Объявляет — ElementType val = vec[idx];
1588 Объявляет — DistanceType diff1 = val - node->node_type.sub.divlow;
1589 Объявляет — DistanceType diff2 = val - node->node_type.sub.divhigh;
1591 Объявляет — NodePtr bestChild;
1592 Объявляет — NodePtr otherChild;
1593 Объявляет — DistanceType cut_dist;
1594 Если ((diff1 + diff2) < 0)
1596   Записывает в bestChild значение node->child1
1597   Записывает в otherChild значение node->child2
1598   Записывает в cut_dist значение distance.accum_dist(val, node->node_type.sub.divhigh, idx)
1601 Иначе
1603   Записывает в bestChild значение node->child2
1604   Записывает в otherChild значение node->child1
1605   Записывает в cut_dist значение distance.accum_dist(val, node->node_type.sub.divlow, idx)
1610 Если (!searchLevel( result_set, vec, bestChild, mindistsq, dists, epsError))
1615   Возвращает false
1618 Объявляет — DistanceType dst = dists[idx];
1619 Записывает в mindistsq значение mindistsq + cut_dist - dst
1620 Записывает в dists[idx] значение cut_dist
1621 Если (mindistsq * epsError <= result_set.worstDist())
1623   Если (!searchLevel( result_set, vec, otherChild, mindistsq, dists, epsError))
1628     Возвращает false
1631 Записывает в dists[idx] значение dst
1632 Возвращает true
```

<a id="sym-2088930"></a>

## nanoflann::KDTreeSingleIndexAdaptor::saveIndex

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1641 · function

```
void nanoflann::KDTreeSingleIndexAdaptor::saveIndex(std::ostream & stream)
```

Передаёт управление this->saveIndex_ с аргументами *this, stream. Сам вызов записан как отдельная инструкция.

AST · строки 1641–1641

```
1641 Вызывает this->saveIndex_(*this, stream)
```

<a id="sym-2088931"></a>

## nanoflann::KDTreeSingleIndexAdaptor::loadIndex

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1648 · function

```
void nanoflann::KDTreeSingleIndexAdaptor::loadIndex(std::istream & stream)
```

Передаёт управление this->loadIndex_ с аргументами *this, stream. Сам вызов записан как отдельная инструкция.

AST · строки 1648–1648

```
1648 Вызывает this->loadIndex_(*this, stream)
```

<a id="sym-2088932"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::KDTreeSingleIndexDynamicAdaptor_

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1747 · function

```
nanoflann::KDTreeSingleIndexDynamicAdaptor_::KDTreeSingleIndexDynamicAdaptor_(const Dimension dimensionality,const DatasetAdaptor & inputData,std::vector<int> & treeIndex_,const KDTreeSingleIndexAdaptorParams & params=KDTreeSingleIndexAdaptorParams ())
```

AST · строки 1747–1763

```
1752 Инициализирует — : dataset(inputData), index_params(params), treeIndex(treeIndex_), distance(inputData)
1757 Записывает в BaseClassRef::root_node значение nullptr
1758 Записывает в BaseClassRef::m_size значение 0
1759 Записывает в BaseClassRef::m_size_at_index_build значение 0
1760 Записывает в BaseClassRef::dim значение dimensionality
1761 Если (DIM > 0)
1761   Записывает в BaseClassRef::dim значение DIM
1762 Записывает в BaseClassRef::m_leaf_max_size значение params.leaf_max_size
```

<a id="sym-2088933"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::KDTreeSingleIndexDynamicAdaptor_

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1766 · prototype

```
nanoflann::KDTreeSingleIndexDynamicAdaptor_::KDTreeSingleIndexDynamicAdaptor_(const KDTreeSingleIndexDynamicAdaptor_ & rhs)
```

Явное объявление · строки 1766–1766

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2088934"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::operator =

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1770 · function

```
KDTreeSingleIndexDynamicAdaptor_ nanoflann::KDTreeSingleIndexDynamicAdaptor_::operator =(const KDTreeSingleIndexDynamicAdaptor_ & rhs)
```

AST · строки 1770–1787

```
1773 Объявляет — KDTreeSingleIndexDynamicAdaptor_ tmp(rhs);
1774 Вызывает std::swap(BaseClassRef::vAcc, tmp.BaseClassRef::vAcc)
1775 Вызывает std::swap( BaseClassRef::m_leaf_max_size, tmp.BaseClassRef::m_leaf_max_size)
1777 Вызывает std::swap(index_params, tmp.index_params)
1778 Вызывает std::swap(treeIndex, tmp.treeIndex)
1779 Вызывает std::swap(BaseClassRef::m_size, tmp.BaseClassRef::m_size)
1780 Вызывает std::swap( BaseClassRef::m_size_at_index_build, tmp.BaseClassRef::m_size_at_index_build)
1783 Вызывает std::swap(BaseClassRef::root_node, tmp.BaseClassRef::root_node)
1784 Вызывает std::swap(BaseClassRef::root_bbox, tmp.BaseClassRef::root_bbox)
1785 Вызывает std::swap(BaseClassRef::pool, tmp.BaseClassRef::pool)
1786 Возвращает *this
```

<a id="sym-2088935"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::buildIndex

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1792 · function

```
void nanoflann::KDTreeSingleIndexDynamicAdaptor_::buildIndex()
```

AST · строки 1792–1802

```
1794 Записывает в BaseClassRef::m_size значение BaseClassRef::vAcc.size()
1795 Вызывает this->freeIndex(*this)
1796 Записывает в BaseClassRef::m_size_at_index_build значение BaseClassRef::m_size
1797 Если (BaseClassRef::m_size == 0)
1797   Завершает вызов без значения
1798 Вызывает computeBoundingBox(BaseClassRef::root_bbox)
1799 Записывает в BaseClassRef::root_node значение this->divideTree( *this, 0, BaseClassRef::m_size, BaseClassRef::root_bbox)
```

<a id="sym-2088936"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::findNeighbors

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1821 · function

```
bool nanoflann::KDTreeSingleIndexDynamicAdaptor_::findNeighbors(RESULTSET & result,const ElementType * vec,const SearchParams & searchParams) const
```

AST · строки 1821–1842

```
1825 Вызывает assert(vec)
1826 Если (this->size(*this) == 0)
1826   Возвращает false
1827 Если (!BaseClassRef::root_node)
1827   Возвращает false
1828 Объявляет — float epsError = 1 + searchParams.eps;
1831 Объявляет — distance_vector_t dists;
1833 Вызывает assign( dists, (DIM > 0 ? DIM : BaseClassRef::dim), static_cast<typename distance_vector_t::value_type>(0))
1836 Объявляет — DistanceType distsq = this->computeInitialDistances(*this, vec, dists);
1837 Вызывает searchLevel( result, vec, BaseClassRef::root_node, distsq, dists, epsError)
1841 Возвращает result.full()
```

<a id="sym-2088937"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::knnSearch

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1853 · function

```
Size nanoflann::KDTreeSingleIndexDynamicAdaptor_::knnSearch(const ElementType * query_point,const Size num_closest,AccessorType * out_indices,DistanceType * out_distances_sq,const int=10) const
```

AST · строки 1853–1863

```
1858 Объявляет — nanoflann::KNNResultSet<DistanceType, AccessorType> resultSet( num_closest);
1860 Вызывает resultSet.init(out_indices, out_distances_sq)
1861 Вызывает this->findNeighbors(resultSet, query_point, nanoflann::SearchParams())
1862 Возвращает resultSet.size()
```

<a id="sym-2088938"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::radiusSearch

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1881 · function

```
Size nanoflann::KDTreeSingleIndexDynamicAdaptor_::radiusSearch(const ElementType * query_point,const DistanceType & radius,std::vector<std::pair<AccessorType,DistanceType>> & IndicesDists,const SearchParams & searchParams) const
```

AST · строки 1881–1894

```
1886 Объявляет — RadiusResultSet<DistanceType, AccessorType> resultSet( radius, IndicesDists);
1888 Объявляет — const size_t nFound = radiusSearchCustomCallback(query_point, resultSet, searchParams);
1890 Если (searchParams.sorted)
1891   Вызывает std::sort( IndicesDists.begin(), IndicesDists.end(), IndexDist_Sorter())
1893 Возвращает nFound
```

<a id="sym-2088939"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::radiusSearchCustomCallback

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1902 · function

```
Size nanoflann::KDTreeSingleIndexDynamicAdaptor_::radiusSearchCustomCallback(const ElementType * query_point,SEARCH_CALLBACK & resultSet,const SearchParams & searchParams=SearchParams ()) const
```

AST · строки 1902–1908

```
1906 Вызывает this->findNeighbors(resultSet, query_point, searchParams)
1907 Возвращает resultSet.size()
```

<a id="sym-2088940"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::computeBoundingBox

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1913 · function

```
void nanoflann::KDTreeSingleIndexDynamicAdaptor_::computeBoundingBox(BoundingBox & bbox)
```

AST · строки 1913–1949

```
1915 Вызывает resize(bbox, (DIM > 0 ? DIM : BaseClassRef::dim))
1917 Если (dataset.kdtree_get_bbox(bbox))
1921 Иначе
1923   Объявляет — const Size N = BaseClassRef::m_size;
1924   Если (!N)
1925     Вызывает NANOFLANN_THROW_WRAPPER(std::runtime_error( "[nanoflann] computeBoundingBox() called but " "no data points found."))
1928   Цикл — for (Dimension i = 0; i < (DIM > 0 ? DIM : BaseClassRef::dim); ++i)
1930     Записывает в bbox[i].low значение bbox[i].high = this->dataset_get(*this, BaseClassRef::vAcc[0], i)
1933   Цикл — for (Offset k = 1; k < N; ++k)
1935     Цикл — for (Dimension i = 0; i < (DIM > 0 ? DIM : BaseClassRef::dim); ++i)
1938       Если (this->dataset_get(*this, BaseClassRef::vAcc[k], i) < bbox[i].low)
1940         Записывает в bbox[i].low значение this->dataset_get(*this, BaseClassRef::vAcc[k], i)
1942       Если (this->dataset_get(*this, BaseClassRef::vAcc[k], i) > bbox[i].high)
1944         Записывает в bbox[i].high значение this->dataset_get(*this, BaseClassRef::vAcc[k], i)
```

<a id="sym-2088941"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::searchLevel

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 1956 · function

```
void nanoflann::KDTreeSingleIndexDynamicAdaptor_::searchLevel(RESULTSET & result_set,const ElementType * vec,const NodePtr node,DistanceType mindistsq,distance_vector_t & dists,const float epsError) const
```

AST · строки 1956–2027

```
1962 Если ((node->child1 == nullptr) && (node->child2 == nullptr))
1966   Объявляет — DistanceType worst_dist = result_set.worstDist();
1967   Цикл — for (Offset i = node->node_type.lr.left; i < node->node_type.lr.right; ++i)
1970     Объявляет — const AccessorType index = BaseClassRef::vAcc[i];
1972     Если (treeIndex[index] == -1)
1972       Переходит к следующей итерации — continue;
1973     Объявляет — DistanceType dist = distance.evalMetric( vec, index, (DIM > 0 ? DIM : BaseClassRef::dim));
1975     Если (dist < worst_dist)
1977       Если (!result_set.addPoint( static_cast<typename RESULTSET::DistanceType>(dist), static_cast<typename RESULTSET::IndexType>( BaseClassRef::vAcc[i])))
1984         Завершает вызов без значения
1988   Завершает вызов без значения
1992 Объявляет — Dimension idx = node->node_type.sub.divfeat;
1993 Объявляет — ElementType val = vec[idx];
1994 Объявляет — DistanceType diff1 = val - node->node_type.sub.divlow;
1995 Объявляет — DistanceType diff2 = val - node->node_type.sub.divhigh;
1997 Объявляет — NodePtr bestChild;
1998 Объявляет — NodePtr otherChild;
1999 Объявляет — DistanceType cut_dist;
2000 Если ((diff1 + diff2) < 0)
2002   Записывает в bestChild значение node->child1
2003   Записывает в otherChild значение node->child2
2004   Записывает в cut_dist значение distance.accum_dist(val, node->node_type.sub.divhigh, idx)
2007 Иначе
2009   Записывает в bestChild значение node->child2
2010   Записывает в otherChild значение node->child1
2011   Записывает в cut_dist значение distance.accum_dist(val, node->node_type.sub.divlow, idx)
2016 Вызывает searchLevel(result_set, vec, bestChild, mindistsq, dists, epsError)
2018 Объявляет — DistanceType dst = dists[idx];
2019 Записывает в mindistsq значение mindistsq + cut_dist - dst
2020 Записывает в dists[idx] значение cut_dist
2021 Если (mindistsq * epsError <= result_set.worstDist())
2023   Вызывает searchLevel( result_set, vec, otherChild, mindistsq, dists, epsError)
2026 Записывает в dists[idx] значение dst
```

<a id="sym-2088942"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::saveIndex

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2035 · function

```
void nanoflann::KDTreeSingleIndexDynamicAdaptor_::saveIndex(std::ostream & stream)
```

Передаёт управление this->saveIndex_ с аргументами *this, stream. Сам вызов записан как отдельная инструкция.

AST · строки 2035–2035

```
2035 Вызывает this->saveIndex_(*this, stream)
```

<a id="sym-2088943"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor_::loadIndex

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2042 · function

```
void nanoflann::KDTreeSingleIndexDynamicAdaptor_::loadIndex(std::istream & stream)
```

Передаёт управление this->loadIndex_ с аргументами *this, stream. Сам вызов записан как отдельная инструкция.

AST · строки 2042–2042

```
2042 Вызывает this->loadIndex_(*this, stream)
```

<a id="sym-2088944"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor::getAllIndices

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2101 · function

```
const std::vector<index_container_t> & nanoflann::KDTreeSingleIndexDynamicAdaptor::getAllIndices() const
```

Границы Ctags · строки 2101–2104

```
2103 Возвращает index
```

<a id="sym-2088945"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor::First0Bit

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2108 · function

```
int nanoflann::KDTreeSingleIndexDynamicAdaptor::First0Bit(AccessorType num)
```

AST · строки 2108–2117

```
2110 Объявляет — int pos = 0;
2111 Цикл с условием — while (num & 1)
2113   Записывает в num значение num >> 1
2114   Операция — pos++
2116 Возвращает pos
```

<a id="sym-2088946"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor::init

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2120 · function

```
void nanoflann::KDTreeSingleIndexDynamicAdaptor::init()
```

AST · строки 2120–2128

```
2122 Операция — using my_kd_tree_t = KDTreeSingleIndexDynamicAdaptor_<Distance, DatasetAdaptor, DIM>;
2124 Объявляет — std::vector<my_kd_tree_t> index_( treeCount, my_kd_tree_t(dim /*dim*/, dataset, treeIndex, index_params));
2127 Записывает в index значение index_
```

<a id="sym-2088947"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor::KDTreeSingleIndexDynamicAdaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2147 · function

```
nanoflann::KDTreeSingleIndexDynamicAdaptor::KDTreeSingleIndexDynamicAdaptor(const int dimensionality,const DatasetAdaptor & inputData,const KDTreeSingleIndexAdaptorParams & params=KDTreeSingleIndexAdaptorParams (),const size_t maximumPointCount=1000000000U)
```

AST · строки 2147–2163

```
2152 Инициализирует — : dataset(inputData), index_params(params), distance(inputData)
2154 Записывает в treeCount значение static_cast<size_t>(std::log2(maximumPointCount))
2155 Записывает в pointCount значение 0U
2156 Записывает в dim значение dimensionality
2157 Вызывает treeIndex.clear()
2158 Если (DIM > 0)
2158   Записывает в dim значение DIM
2159 Записывает в m_leaf_max_size значение params.leaf_max_size
2160 Вызывает init()
2161 Объявляет — const size_t num_initial_points = dataset.kdtree_get_point_count();
2162 Если (num_initial_points > 0)
2162   Вызывает addPoints(0, num_initial_points - 1)
```

<a id="sym-2088948"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor::KDTreeSingleIndexDynamicAdaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2166 · prototype

```
nanoflann::KDTreeSingleIndexDynamicAdaptor::KDTreeSingleIndexDynamicAdaptor(const KDTreeSingleIndexDynamicAdaptor<Distance,DatasetAdaptor,DIM,AccessorType> &)
```

Явное объявление · строки 2166–2166

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2088949"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor::addPoints

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2171 · function

```
void nanoflann::KDTreeSingleIndexDynamicAdaptor::addPoints(AccessorType start,AccessorType end)
```

AST · строки 2171–2195

```
2173 Объявляет — Size count = end - start + 1;
2174 Вызывает treeIndex.resize(treeIndex.size() + count)
2175 Цикл — for (AccessorType idx = start; idx <= end; idx++)
2177   Объявляет — int pos = First0Bit(pointCount);
2178   Вызывает index[pos].vAcc.clear()
2179   Записывает в treeIndex[pointCount] значение pos
2180   Цикл — for (int i = 0; i < pos; i++)
2182     Цикл — for (int j = 0; j < static_cast<int>(index[i].vAcc.size()); j++)
2184       Вызывает index[pos].vAcc.push_back(index[i].vAcc[j])
2185       Если (treeIndex[index[i].vAcc[j]] != -1)
2186         Записывает в treeIndex[index[i].vAcc[j]] значение pos
2188     Вызывает index[i].vAcc.clear()
2189     Вызывает index[i].freeIndex(index[i])
2191   Вызывает index[pos].vAcc.push_back(idx)
2192   Вызывает index[pos].buildIndex()
2193   Операция — pointCount++
```

<a id="sym-2088950"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor::removePoint

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2198 · function

```
void nanoflann::KDTreeSingleIndexDynamicAdaptor::removePoint(size_t idx)
```

AST · строки 2198–2202

```
2200 Если (idx >= pointCount)
2200   Завершает вызов без значения
2201 Записывает в treeIndex[idx] значение -1
```

<a id="sym-2088951"></a>

## nanoflann::KDTreeSingleIndexDynamicAdaptor::findNeighbors

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2218 · function

```
bool nanoflann::KDTreeSingleIndexDynamicAdaptor::findNeighbors(RESULTSET & result,const ElementType * vec,const SearchParams & searchParams) const
```

AST · строки 2218–2225

```
2222 Цикл — for (size_t i = 0; i < treeCount; i++)
2223   Вызывает index[i].findNeighbors(result, &vec[0], searchParams)
2224 Возвращает result.full()
```

<a id="sym-2088952"></a>

## nanoflann::KDTreeEigenMatrixAdaptor::KDTreeEigenMatrixAdaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2279 · function

```
nanoflann::KDTreeEigenMatrixAdaptor::KDTreeEigenMatrixAdaptor(const Dimension dimensionality,const std::reference_wrapper<const MatrixType> & mat,const int leaf_max_size=10)
```

AST · строки 2279–2298

```
2283 Инициализирует — : m_data_matrix(mat)
2285 Объявляет — const auto dims = row_major ? mat.get().cols() : mat.get().rows();
2286 Если (static_cast<Dimension>(dims) != dimensionality)
2287   Вызывает NANOFLANN_THROW_WRAPPER(std::runtime_error( "Error: 'dimensionality' must match column count in data " "matrix"))
2290 Если (DIM > 0 && static_cast<int32_t>(dims) != DIM)
2291   Вызывает NANOFLANN_THROW_WRAPPER(std::runtime_error( "Data set dimensionality does not match the 'DIM' template " "argument"))
2294 Записывает в index значение new index_t( dims, *this /* adaptor */, nanoflann::KDTreeSingleIndexAdaptorParams(leaf_max_size))
2297 Вызывает index->buildIndex()
```

<a id="sym-2088953"></a>

## nanoflann::KDTreeEigenMatrixAdaptor::KDTreeEigenMatrixAdaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2302 · prototype

```
nanoflann::KDTreeEigenMatrixAdaptor::KDTreeEigenMatrixAdaptor(const self_t &)
```

Явное объявление · строки 2302–2302

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2088954"></a>

## nanoflann::KDTreeEigenMatrixAdaptor::~KDTreeEigenMatrixAdaptor

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2304 · function

```
nanoflann::KDTreeEigenMatrixAdaptor::~KDTreeEigenMatrixAdaptor()
```

AST · строки 2304–2304

```
2304 Операция — delete index
```

<a id="sym-2088955"></a>

## nanoflann::KDTreeEigenMatrixAdaptor::query

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2314 · function

```
void nanoflann::KDTreeEigenMatrixAdaptor::query(const num_t * query_point,const Size num_closest,IndexType * out_indices,num_t * out_distances_sq,const int=10) const
```

AST · строки 2314–2322

```
2319 Объявляет — nanoflann::KNNResultSet<num_t, IndexType> resultSet(num_closest);
2320 Вызывает resultSet.init(out_indices, out_distances_sq)
2321 Вызывает index->findNeighbors(resultSet, query_point, nanoflann::SearchParams())
```

<a id="sym-2088956"></a>

## nanoflann::KDTreeEigenMatrixAdaptor::derived

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2327 · function

```
const self_t & nanoflann::KDTreeEigenMatrixAdaptor::derived() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2327–2327

```
2327 Возвращает *this
```

<a id="sym-2088957"></a>

## nanoflann::KDTreeEigenMatrixAdaptor::derived

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2328 · function

```
self_t & nanoflann::KDTreeEigenMatrixAdaptor::derived()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 2328–2328

```
2328 Возвращает *this
```

<a id="sym-2088958"></a>

## nanoflann::KDTreeEigenMatrixAdaptor::kdtree_get_point_count

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2331 · function

```
Size nanoflann::KDTreeEigenMatrixAdaptor::kdtree_get_point_count() const
```

AST · строки 2331–2337

```
2333 Если (row_major)
2334   Возвращает m_data_matrix.get().rows()
2335 Иначе
2336   Возвращает m_data_matrix.get().cols()
```

<a id="sym-2088959"></a>

## nanoflann::KDTreeEigenMatrixAdaptor::kdtree_get_pt

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2340 · function

```
num_t nanoflann::KDTreeEigenMatrixAdaptor::kdtree_get_pt(const IndexType idx,size_t dim) const
```

AST · строки 2340–2346

```
2342 Если (row_major)
2343   Возвращает m_data_matrix.get().coeff(idx, IndexType(dim))
2344 Иначе
2345   Возвращает m_data_matrix.get().coeff(IndexType(dim), idx)
```

<a id="sym-2088960"></a>

## nanoflann::KDTreeEigenMatrixAdaptor::kdtree_get_bbox

Source/ThirdParty/nanoflann/1.4.2/include/nanoflann/nanoflann.hpp, строка 2354 · function

```
bool nanoflann::KDTreeEigenMatrixAdaptor::kdtree_get_bbox(BBOX &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2354–2357

```
2356 Возвращает false
```

<a id="sym-2088961"></a>

## nsvgParseFromFile

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 183 · prototype

```
NSVG_EXPORT NSVGimage * nsvgParseFromFile(const char * filename,const char * units,float dpi)
```

Комментарий исходника

```
Parses SVG file from a file, returns SVG image as paths.
```

<a id="sym-2088962"></a>

## nsvgParse

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 187 · prototype

```
NSVG_EXPORT NSVGimage * nsvgParse(char * input,const char * units,float dpi)
```

Комментарий исходника

```
Parses SVG file from a null terminated string, returns SVG image as paths.
Important note: changes the string.
```

<a id="sym-2088963"></a>

## nsvgDuplicatePath

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 190 · prototype

```
NSVG_EXPORT NSVGpath * nsvgDuplicatePath(NSVGpath * p)
```

Комментарий исходника

```
Duplicates a path.
```

<a id="sym-2088964"></a>

## nsvgDelete

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 193 · prototype

```
NSVG_EXPORT void nsvgDelete(NSVGimage * image)
```

Комментарий исходника

```
Deletes an image.
```

<a id="sym-2088965"></a>

## nsvgParseTransform

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 196 · prototype

```
NSVG_EXPORT void nsvgParseTransform(float * xform,const char * str)
```

Комментарий исходника

```
Parses the provided string as a transform, and outputs its elements to a float array
```

<a id="sym-2088966"></a>

## nsvg__isspace

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 249 · function

```
int nsvg__isspace(char c)
```

AST · строки 249–252

```
251 Возвращает strchr(" \t\n\v\f\r", c) != 0
```

<a id="sym-2088967"></a>

## nsvg__isdigit

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 254 · function

```
int nsvg__isdigit(char c)
```

AST · строки 254–257

```
256 Возвращает c >= '0' && c <= '9'
```

<a id="sym-2088968"></a>

## nsvg__isnum

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 259 · function

```
int nsvg__isnum(char c)
```

AST · строки 259–262

```
261 Возвращает strchr("0123456789+-.eE", c) != 0
```

<a id="sym-2088969"></a>

## nsvg__minf

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 264 · function

```
NSVG_INLINE float nsvg__minf(float a,float b)
```

AST · строки 264–264

```
264 Возвращает a < b ? a : b
```

<a id="sym-2088970"></a>

## nsvg__maxf

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 265 · function

```
NSVG_INLINE float nsvg__maxf(float a,float b)
```

AST · строки 265–265

```
265 Возвращает a > b ? a : b
```

<a id="sym-2088971"></a>

## nsvg__parseContent

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 385 · function

```
void nsvg__parseContent(char * s,void (* contentCb)(NSVGparser * p,const char * s),NSVGparser * p)
```

AST · строки 385–395

```
390 Цикл с условием — while (*s && nsvg__isspace(*s))
390   Операция — s++
391 Если (!*s)
391   Завершает вызов без значения
393 Если (contentCb)
394   Вызывает (*contentCb)(p, s)
```

<a id="sym-2088972"></a>

## nsvg__parseElement

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 397 · function

```
void nsvg__parseElement(char * s,void (* startelCb)(NSVGparser * p,const char * el,const char ** attr),void (* endelCb)(NSVGparser * p,const char * el),NSVGparser * p)
```

AST · строки 397–472

```
402 Объявляет — const char* attr[NSVG_XML_MAX_ATTRIBS];
403 Объявляет — int nattr = 0;
404 Объявляет — char* tagname;
405 Объявляет — int start = 0;
406 Объявляет — int end = 0;
407 Объявляет — char quote;
410 Цикл с условием — while (*s && nsvg__isspace(*s))
410   Операция — s++
413 Если (*s == '/')
414   Операция — s++
415   Записывает в end значение 1
417 Иначе
418   Записывает в start значение 1
422 Если (!*s || *s == '?' || *s == '!')
423   Завершает вызов без значения
426 Записывает в tagname значение s
427 Цикл с условием — while (*s && !nsvg__isspace(*s))
427   Операция — s++
428 Если (*s)
428   Записывает в *s++ значение '\0'
431 Цикл с условием — while (!end && *s && nattr < NSVG_XML_MAX_ATTRIBS - 3)
432   Объявляет — char* name = NULL;
433   Объявляет — char* value = NULL;
436   Цикл с условием — while (*s && nsvg__isspace(*s))
436     Операция — s++
437   Если (!*s)
437     Выходит из ближайшего цикла или switch — break;
438   Если (*s == '/')
439     Записывает в end значение 1
440     Выходит из ближайшего цикла или switch — break;
442   Записывает в name значение s
444   Цикл с условием — while (*s && !nsvg__isspace(*s) && *s != '=')
444     Операция — s++
445   Если (*s)
445     Записывает в *s++ значение '\0'
447   Цикл с условием — while (*s && *s != '\"' && *s != '\'')
447     Операция — s++
448   Если (!*s)
448     Выходит из ближайшего цикла или switch — break;
449   Записывает в quote значение *s
450   Операция — s++
452   Записывает в value значение s
453   Цикл с условием — while (*s && *s != quote)
453     Операция — s++
454   Если (*s)
454     Записывает в *s++ значение '\0'
457   Если (name && value)
458     Записывает в attr[nattr++] значение name
459     Записывает в attr[nattr++] значение value
464 Записывает в attr[nattr++] значение 0
465 Записывает в attr[nattr++] значение 0
468 Если (start && startelCb)
469   Вызывает (*startelCb)(p, tagname, attr)
470 Если (end && endelCb)
471   Вызывает (*endelCb)(p, tagname)
```

<a id="sym-2088973"></a>

## nsvg__parseDefs

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 474 · function

```
int nsvg__parseDefs(char * input,void (* startelCb)(NSVGparser * p,const char * el,const char ** attr),void (* endelCb)(NSVGparser * p,const char * el),void (* contentCb)(NSVGparser * p,const char * s),NSVGparser * p)
```

AST · строки 474–519

```
480 Объявляет — char* defsTag = strstr(input, "<defs");
481 Если (defsTag)
483   Объявляет — char* defsBuf = (char*)malloc(strlen(defsTag)+1);
484   Если (defsBuf)
486     Вызывает strcpy(defsBuf, defsTag)
488     Объявляет — char* s = defsBuf;
489     Объявляет — char* mark = s;
490     Объявляет — int state = NSVG_XML_CONTENT;
491     Цикл с условием — while (p->parsedDefs == false)
493       Если (*s == '<' && state == NSVG_XML_CONTENT)
496         Записывает в *s++ значение '\0'
497         Вызывает nsvg__parseContent(mark, contentCb, p)
498         Записывает в mark значение s
499         Записывает в state значение NSVG_XML_TAG
501       Иначе
501         Если (*s == '>' && state == NSVG_XML_TAG)
504           Записывает в *s++ значение '\0'
505           Вызывает nsvg__parseElement(mark, startelCb, endelCb, p)
506           Записывает в mark значение s
507           Записывает в state значение NSVG_XML_CONTENT
509         Иначе
511           Операция — s++
515     Вызывает free(defsBuf)
518 Возвращает 1
```

<a id="sym-2088974"></a>

## nsvg__parseXML

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 521 · function

```
int nsvg__parseXML(char * input,void (* startelCb)(NSVGparser * p,const char * el,const char ** attr),void (* endelCb)(NSVGparser * p,const char * el),void (* contentCb)(NSVGparser * p,const char * s),NSVGparser * p)
```

AST · строки 521–556

```
530 Вызывает nsvg__parseDefs(input, startelCb, endelCb, contentCb, p)
532 Объявляет — char* s = input;
533 Объявляет — char* mark = s;
534 Объявляет — int state = NSVG_XML_CONTENT;
535 Цикл с условием — while (*s)
536   Если (*s == '<' && state == NSVG_XML_CONTENT)
538     Записывает в *s++ значение '\0'
539     Вызывает nsvg__parseContent(mark, contentCb, p)
540     Записывает в mark значение s
541     Записывает в state значение NSVG_XML_TAG
543   Иначе
543     Если (*s == '>' && state == NSVG_XML_TAG)
545       Записывает в *s++ значение '\0'
546       Вызывает nsvg__parseElement(mark, startelCb, endelCb, p)
547       Записывает в mark значение s
548       Записывает в state значение NSVG_XML_CONTENT
550     Иначе
551       Операция — s++
555 Возвращает 1
```

<a id="sym-2088975"></a>

## nsvg__xformIdentity

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 559 · function

```
void nsvg__xformIdentity(float * t)
```

AST · строки 559–564

```
561 Записывает в t[0] значение 1.0f
561 Записывает в t[1] значение 0.0f
562 Записывает в t[2] значение 0.0f
562 Записывает в t[3] значение 1.0f
563 Записывает в t[4] значение 0.0f
563 Записывает в t[5] значение 0.0f
```

<a id="sym-2088976"></a>

## nsvg__xformSetTranslation

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 566 · function

```
void nsvg__xformSetTranslation(float * t,float tx,float ty)
```

AST · строки 566–571

```
568 Записывает в t[0] значение 1.0f
568 Записывает в t[1] значение 0.0f
569 Записывает в t[2] значение 0.0f
569 Записывает в t[3] значение 1.0f
570 Записывает в t[4] значение tx
570 Записывает в t[5] значение ty
```

<a id="sym-2088977"></a>

## nsvg__xformSetScale

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 573 · function

```
void nsvg__xformSetScale(float * t,float sx,float sy)
```

AST · строки 573–578

```
575 Записывает в t[0] значение sx
575 Записывает в t[1] значение 0.0f
576 Записывает в t[2] значение 0.0f
576 Записывает в t[3] значение sy
577 Записывает в t[4] значение 0.0f
577 Записывает в t[5] значение 0.0f
```

<a id="sym-2088978"></a>

## nsvg__xformSetSkewX

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 580 · function

```
void nsvg__xformSetSkewX(float * t,float a)
```

AST · строки 580–585

```
582 Записывает в t[0] значение 1.0f
582 Записывает в t[1] значение 0.0f
583 Записывает в t[2] значение tanf(a)
583 Записывает в t[3] значение 1.0f
584 Записывает в t[4] значение 0.0f
584 Записывает в t[5] значение 0.0f
```

<a id="sym-2088979"></a>

## nsvg__xformSetSkewY

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 587 · function

```
void nsvg__xformSetSkewY(float * t,float a)
```

AST · строки 587–592

```
589 Записывает в t[0] значение 1.0f
589 Записывает в t[1] значение tanf(a)
590 Записывает в t[2] значение 0.0f
590 Записывает в t[3] значение 1.0f
591 Записывает в t[4] значение 0.0f
591 Записывает в t[5] значение 0.0f
```

<a id="sym-2088980"></a>

## nsvg__xformSetRotation

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 594 · function

```
void nsvg__xformSetRotation(float * t,float a)
```

AST · строки 594–600

```
596 Объявляет — float cs = cosf(a), sn = sinf(a);
597 Записывает в t[0] значение cs
597 Записывает в t[1] значение sn
598 Записывает в t[2] значение -sn
598 Записывает в t[3] значение cs
599 Записывает в t[4] значение 0.0f
599 Записывает в t[5] значение 0.0f
```

<a id="sym-2088981"></a>

## nsvg__xformMultiply

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 602 · function

```
void nsvg__xformMultiply(float * t,float * s)
```

AST · строки 602–613

```
604 Объявляет — float t0 = t[0] * s[0] + t[1] * s[2];
605 Объявляет — float t2 = t[2] * s[0] + t[3] * s[2];
606 Объявляет — float t4 = t[4] * s[0] + t[5] * s[2] + s[4];
607 Записывает в t[1] значение t[0] * s[1] + t[1] * s[3]
608 Записывает в t[3] значение t[2] * s[1] + t[3] * s[3]
609 Записывает в t[5] значение t[4] * s[1] + t[5] * s[3] + s[5]
610 Записывает в t[0] значение t0
611 Записывает в t[2] значение t2
612 Записывает в t[4] значение t4
```

<a id="sym-2088982"></a>

## nsvg__xformInverse

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 615 · function

```
void nsvg__xformInverse(float * inv,float * t)
```

AST · строки 615–629

```
617 Объявляет — double invdet, det = (double)t[0] * t[3] - (double)t[2] * t[1];
618 Если (det > -1e-6 && det < 1e-6)
619   Вызывает nsvg__xformIdentity(t)
620   Завершает вызов без значения
622 Записывает в invdet значение 1.0 / det
623 Записывает в inv[0] значение (float)(t[3] * invdet)
624 Записывает в inv[2] значение (float)(-t[2] * invdet)
625 Записывает в inv[4] значение (float)(((double)t[2] * t[5] - (double)t[3] * t[4]) * invdet)
626 Записывает в inv[1] значение (float)(-t[1] * invdet)
627 Записывает в inv[3] значение (float)(t[0] * invdet)
628 Записывает в inv[5] значение (float)(((double)t[1] * t[4] - (double)t[0] * t[5]) * invdet)
```

<a id="sym-2088983"></a>

## nsvg__xformPremultiply

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 631 · function

```
void nsvg__xformPremultiply(float * t,float * s)
```

AST · строки 631–637

```
633 Объявляет — float s2[6];
634 Вызывает memcpy(s2, s, sizeof(float) * 6)
635 Вызывает nsvg__xformMultiply(s2, t)
636 Вызывает memcpy(t, s2, sizeof(float) * 6)
```

<a id="sym-2088984"></a>

## nsvg__xformPoint

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 639 · function

```
void nsvg__xformPoint(float * dx,float * dy,float x,float y,float * t)
```

AST · строки 639–643

```
641 Записывает в *dx значение x * t[0] + y * t[2] + t[4]
642 Записывает в *dy значение x * t[1] + y * t[3] + t[5]
```

<a id="sym-2088985"></a>

## nsvg__xformVec

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 645 · function

```
void nsvg__xformVec(float * dx,float * dy,float x,float y,float * t)
```

AST · строки 645–649

```
647 Записывает в *dx значение x * t[0] + y * t[2]
648 Записывает в *dy значение x * t[1] + y * t[3]
```

<a id="sym-2088986"></a>

## nsvg__ptInBounds

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 653 · function

```
int nsvg__ptInBounds(float * pt,float * bounds)
```

AST · строки 653–656

```
655 Возвращает pt[0] >= bounds[0] && pt[0] <= bounds[2] && pt[1] >= bounds[1] && pt[1] <= bounds[3]
```

<a id="sym-2088987"></a>

## nsvg__evalBezier

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 659 · function

```
double nsvg__evalBezier(double t,double p0,double p1,double p2,double p3)
```

AST · строки 659–663

```
661 Объявляет — double it = 1.0 - t;
662 Возвращает it * it * it * p0 + 3.0 * it * it * t * p1 + 3.0 * it * t * t * p2 + t * t * t * p3
```

<a id="sym-2088988"></a>

## nsvg__curveBounds

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 665 · function

```
void nsvg__curveBounds(float * bounds,float * curve)
```

AST · строки 665–715

```
667 Объявляет — int i, j, count;
668 Объявляет — double roots[2], a, b, c, b2ac, t, v;
669 Объявляет — float* v0 = &curve[0];
670 Объявляет — float* v1 = &curve[2];
671 Объявляет — float* v2 = &curve[4];
672 Объявляет — float* v3 = &curve[6];
675 Записывает в bounds[0] значение nsvg__minf(v0[0], v3[0])
676 Записывает в bounds[1] значение nsvg__minf(v0[1], v3[1])
677 Записывает в bounds[2] значение nsvg__maxf(v0[0], v3[0])
678 Записывает в bounds[3] значение nsvg__maxf(v0[1], v3[1])
682 Если (nsvg__ptInBounds(v1, bounds) && nsvg__ptInBounds(v2, bounds))
683   Завершает вызов без значения
686 Цикл — for (i = 0; i < 2; i++)
687   Записывает в a значение -3.0 * v0[i] + 9.0 * v1[i] - 9.0 * v2[i] + 3.0 * v3[i]
688   Записывает в b значение 6.0 * v0[i] - 12.0 * v1[i] + 6.0 * v2[i]
689   Записывает в c значение 3.0 * v1[i] - 3.0 * v0[i]
690   Записывает в count значение 0
691   Если (fabs(a) < NSVG_EPSILON)
692     Если (fabs(b) > NSVG_EPSILON)
693       Записывает в t значение -c / b
694       Если (t > NSVG_EPSILON && t < 1.0 - NSVG_EPSILON)
695         Записывает в roots[count++] значение t
698   Иначе
699     Записывает в b2ac значение b * b - 4.0 * c * a
700     Если (b2ac > NSVG_EPSILON)
701       Записывает в t значение (-b + sqrt(b2ac)) / (2.0 * a)
702       Если (t > NSVG_EPSILON && t < 1.0 - NSVG_EPSILON)
703         Записывает в roots[count++] значение t
704       Записывает в t значение (-b - sqrt(b2ac)) / (2.0 * a)
705       Если (t > NSVG_EPSILON && t < 1.0 - NSVG_EPSILON)
706         Записывает в roots[count++] значение t
709   Цикл — for (j = 0; j < count; j++)
710     Записывает в v значение nsvg__evalBezier(roots[j], v0[i], v1[i], v2[i], v3[i])
711     Записывает в bounds[0 + i] значение nsvg__minf(bounds[0 + i], (float)v)
712     Записывает в bounds[2 + i] значение nsvg__maxf(bounds[2 + i], (float)v)
```

<a id="sym-2088989"></a>

## nsvg__createParser

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 717 · function

```
NSVGparser * nsvg__createParser()
```

AST · строки 717–753

```
719 Объявляет — NSVGparser* p;
720 Записывает в p значение (NSVGparser*)malloc(sizeof(NSVGparser))
721 Если (p == NULL)
721   Переходит к метке — goto error;
722 Вызывает memset(p, 0, sizeof(NSVGparser))
724 Записывает в p->image значение (NSVGimage*)malloc(sizeof(NSVGimage))
725 Если (p->image == NULL)
725   Переходит к метке — goto error;
726 Вызывает memset(p->image, 0, sizeof(NSVGimage))
729 Вызывает nsvg__xformIdentity(p->attr[0].xform)
730 Вызывает memset(p->attr[0].id, 0, sizeof p->attr[0].id)
731 Записывает в p->attr[0].fillColor значение NSVG_RGB(0, 0, 0)
732 Записывает в p->attr[0].strokeColor значение NSVG_RGB(0, 0, 0)
733 Записывает в p->attr[0].opacity значение 1
734 Записывает в p->attr[0].fillOpacity значение 1
735 Записывает в p->attr[0].strokeOpacity значение 1
736 Записывает в p->attr[0].stopOpacity значение 1
737 Записывает в p->attr[0].strokeWidth значение 1
738 Записывает в p->attr[0].strokeLineJoin значение NSVG_JOIN_MITER
739 Записывает в p->attr[0].strokeLineCap значение NSVG_CAP_BUTT
740 Записывает в p->attr[0].miterLimit значение 4
741 Записывает в p->attr[0].fillRule значение NSVG_FILLRULE_NONZERO
742 Записывает в p->attr[0].hasFill значение 1
743 Записывает в p->attr[0].visible значение 1
745 Возвращает p
747 Операция — error: if (p) { if (p->image) free(p->image); free(p); }
752 Возвращает NULL
```

<a id="sym-2088990"></a>

## nsvg__deleteStyles

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 754 · function

```
void nsvg__deleteStyles(NSVGstyles * style)
```

AST · строки 754–764

```
755 Цикл с условием — while (style)
756   Объявляет — NSVGstyles* next = style->next;
757   Если (style->name != NULL)
758     Вызывает free(style->name)
759   Если (style->description != NULL)
760     Вызывает free(style->description)
761   Вызывает free(style)
762   Записывает в style значение next
```

<a id="sym-2088991"></a>

## nsvg__deletePaths

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 766 · function

```
void nsvg__deletePaths(NSVGpath * path)
```

AST · строки 766–775

```
768 Цикл с условием — while (path)
769   Объявляет — NSVGpath* next = path->next;
770   Если (path->pts != NULL)
771     Вызывает free(path->pts)
772   Вызывает free(path)
773   Записывает в path значение next
```

<a id="sym-2088992"></a>

## nsvg__deletePaint

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 777 · function

```
void nsvg__deletePaint(NSVGpaint * paint)
```

AST · строки 777–781

```
779 Если (paint->type == NSVG_PAINT_LINEAR_GRADIENT || paint->type == NSVG_PAINT_RADIAL_GRADIENT)
780   Вызывает free(paint->gradient)
```

<a id="sym-2088993"></a>

## nsvg__deleteGradientData

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 783 · function

```
void nsvg__deleteGradientData(NSVGgradientData * grad)
```

AST · строки 783–792

```
785 Объявляет — NSVGgradientData* next = NULL;
786 Цикл с условием — while (grad != NULL)
787   Записывает в next значение grad->next
788   Вызывает free(grad->stops)
789   Вызывает free(grad)
790   Записывает в grad значение next
```

<a id="sym-2088994"></a>

## nsvg__deleteParser

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 794 · function

```
void nsvg__deleteParser(NSVGparser * p)
```

AST · строки 794–804

```
796 Если (p != NULL)
797   Вызывает nsvg__deleteStyles(p->styles)
798   Вызывает nsvg__deletePaths(p->plist)
799   Вызывает nsvg__deleteGradientData(p->gradients)
800   Вызывает nsvgDelete(p->image)
801   Вызывает free(p->pts)
802   Вызывает free(p)
```

<a id="sym-2088995"></a>

## nsvg__resetPath

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 806 · function

```
void nsvg__resetPath(NSVGparser * p)
```

Выполняет присваивание p->npts из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 806–809

```
808 Записывает в p->npts значение 0
```

<a id="sym-2088996"></a>

## nsvg__addPoint

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 811 · function

```
void nsvg__addPoint(NSVGparser * p,float x,float y)
```

AST · строки 811–821

```
813 Если (p->npts + 1 > p->cpts)
814   Записывает в p->cpts значение p->cpts ? p->cpts * 2 : 8
815   Записывает в p->pts значение (float*)realloc(p->pts, p->cpts * 2 * sizeof(float))
816   Если (!p->pts)
816     Завершает вызов без значения
818 Записывает в p->pts[p->npts * 2 + 0] значение x
819 Записывает в p->pts[p->npts * 2 + 1] значение y
820 Операция — p->npts++
```

<a id="sym-2088997"></a>

## nsvg__moveTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 823 · function

```
void nsvg__moveTo(NSVGparser * p,float x,float y)
```

AST · строки 823–832

```
825 Если (p->npts > 0)
826   Записывает в p->pts[(p->npts - 1) * 2 + 0] значение x
827   Записывает в p->pts[(p->npts - 1) * 2 + 1] значение y
829 Иначе
830   Вызывает nsvg__addPoint(p, x, y)
```

<a id="sym-2088998"></a>

## nsvg__lineTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 834 · function

```
void nsvg__lineTo(NSVGparser * p,float x,float y)
```

AST · строки 834–846

```
836 Объявляет — float px, py, dx, dy;
837 Если (p->npts > 0)
838   Записывает в px значение p->pts[(p->npts - 1) * 2 + 0]
839   Записывает в py значение p->pts[(p->npts - 1) * 2 + 1]
840   Записывает в dx значение x - px
841   Записывает в dy значение y - py
842   Вызывает nsvg__addPoint(p, px + dx / 3.0f, py + dy / 3.0f)
843   Вызывает nsvg__addPoint(p, x - dx / 3.0f, y - dy / 3.0f)
844   Вызывает nsvg__addPoint(p, x, y)
```

<a id="sym-2088999"></a>

## nsvg__cubicBezTo

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 848 · function

```
void nsvg__cubicBezTo(NSVGparser * p,float cpx1,float cpy1,float cpx2,float cpy2,float x,float y)
```

AST · строки 848–853

```
850 Вызывает nsvg__addPoint(p, cpx1, cpy1)
851 Вызывает nsvg__addPoint(p, cpx2, cpy2)
852 Вызывает nsvg__addPoint(p, x, y)
```

<a id="sym-2089000"></a>

## nsvg__getAttr

Source/ThirdParty/nanosvg/src/nanosvg.h, строка 855 · function

```
NSVGattrib * nsvg__getAttr(NSVGparser * p)
```

AST · строки 855–858

```
857 Возвращает &p->attr[p->attrHead]
```

