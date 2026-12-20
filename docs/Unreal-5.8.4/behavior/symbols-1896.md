# Записи 1895001–1896000

[По модулям](README.md) · [Предыдущий том](symbols-1895.md) · [Следующий том](symbols-1897.md)

<a id="sym-1895001"></a>

## upb_strtable_setentryvalue

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 83 · prototype

```
void upb_strtable_setentryvalue(upb_strtable * t,intptr_t iter,upb_value v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895002"></a>

## str_tabent

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 123 · function

```
UPB_INLINE const upb_tabent * str_tabent(const upb_strtable_iter * i)
```

AST · строки 123–125

```
124 Возвращает &i->t->t.entries[i->index]
```

<a id="sym-1895003"></a>

## upb_strtable_begin

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 127 · prototype

```
void upb_strtable_begin(upb_strtable_iter * i,const upb_strtable * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895004"></a>

## upb_strtable_next

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 128 · prototype

```
void upb_strtable_next(upb_strtable_iter * i)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 102](symbols-1896.md#sym-1895274)

<a id="sym-1895005"></a>

## upb_strtable_done

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 129 · prototype

```
bool upb_strtable_done(const upb_strtable_iter * i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895006"></a>

## upb_strtable_iter_key

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 130 · prototype

```
upb_StringView upb_strtable_iter_key(const upb_strtable_iter * i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895007"></a>

## upb_strtable_iter_value

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 131 · prototype

```
upb_value upb_strtable_iter_value(const upb_strtable_iter * i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895008"></a>

## upb_strtable_iter_setdone

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 132 · prototype

```
void upb_strtable_iter_setdone(upb_strtable_iter * i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895009"></a>

## upb_strtable_iter_isequal

Source/ThirdParty/Protobuf/30.0/include/upb/hash/str_table.h, строка 133 · prototype

```
bool upb_strtable_iter_isequal(const upb_strtable_iter * i1,const upb_strtable_iter * i2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895010"></a>

## upb_JsonDecodeDetectingNonconformance

Source/ThirdParty/Protobuf/30.0/include/upb/json/decode.h, строка 32 · prototype

```
UPB_API int upb_JsonDecodeDetectingNonconformance(const char * buf,size_t size,upb_Message * msg,const upb_MessageDef * m,const upb_DefPool * symtab,int options,upb_Arena * arena,upb_Status * status)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-1896.md#sym-1895011)

<a id="sym-1895011"></a>

## upb_JsonDecode

Source/ThirdParty/Protobuf/30.0/include/upb/json/decode.h, строка 39 · function

```
UPB_API_INLINE bool upb_JsonDecode(const char * buf,size_t size,upb_Message * msg,const upb_MessageDef * m,const upb_DefPool * symtab,int options,upb_Arena * arena,upb_Status * status)
```

AST · строки 39–46

```
43 Возвращает upb_JsonDecodeDetectingNonconformance(buf, size, msg, m, symtab, options, arena, status) == kUpb_JsonDecodeResult_Ok
```

<a id="sym-1895012"></a>

## upb_JsonEncode

Source/ThirdParty/Protobuf/30.0/include/upb/json/encode.h, строка 40 · prototype

```
UPB_API size_t upb_JsonEncode(const upb_Message * msg,const upb_MessageDef * m,const upb_DefPool * ext_pool,int options,char * buf,size_t size,upb_Status * status)
```

Комментарий исходника

```
Encodes the given |msg| to JSON format.  The message's reflection is given in
|m|.  The DefPool in |ext_pool| is used to find extensions (if NULL,
extensions will not be printed).

Output is placed in the given buffer, and always NULL-terminated.  The output
size (excluding NULL) is returned.  This means that a return value >= |size|
implies that the output was truncated.  (These are the same semantics as
snprintf()).
```

<a id="sym-1895013"></a>

## upb_BufToUint64

Source/ThirdParty/Protobuf/30.0/include/upb/lex/atoi.h, строка 25 · prototype

```
const char * upb_BufToUint64(const char * ptr,const char * end,uint64_t * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895014"></a>

## upb_BufToInt64

Source/ThirdParty/Protobuf/30.0/include/upb/lex/atoi.h, строка 26 · prototype

```
const char * upb_BufToInt64(const char * ptr,const char * end,int64_t * val,bool * is_neg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895015"></a>

## _upb_EncodeRoundTripDouble

Source/ThirdParty/Protobuf/30.0/include/upb/lex/round_trip.h, строка 26 · prototype

```
void _upb_EncodeRoundTripDouble(double val,char * buf,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895016"></a>

## _upb_EncodeRoundTripFloat

Source/ThirdParty/Protobuf/30.0/include/upb/lex/round_trip.h, строка 27 · prototype

```
void _upb_EncodeRoundTripFloat(float val,char * buf,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895017"></a>

## _upb_NoLocaleStrtod

Source/ThirdParty/Protobuf/30.0/include/upb/lex/strtod.h, строка 18 · prototype

```
double _upb_NoLocaleStrtod(const char * str,char ** endptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895018"></a>

## upb_Unicode_IsHigh

Source/ThirdParty/Protobuf/30.0/include/upb/lex/unicode.h, строка 21 · function

```
UPB_INLINE bool upb_Unicode_IsHigh(uint32_t cp)
```

AST · строки 21–23

```
22 Возвращает (cp >= 0xd800 && cp <= 0xdbff)
```

<a id="sym-1895019"></a>

## upb_Unicode_IsLow

Source/ThirdParty/Protobuf/30.0/include/upb/lex/unicode.h, строка 26 · function

```
UPB_INLINE bool upb_Unicode_IsLow(uint32_t cp)
```

AST · строки 26–28

```
27 Возвращает (cp >= 0xdc00 && cp <= 0xdfff)
```

<a id="sym-1895020"></a>

## upb_Unicode_ToHigh

Source/ThirdParty/Protobuf/30.0/include/upb/lex/unicode.h, строка 32 · function

```
UPB_INLINE uint16_t upb_Unicode_ToHigh(uint32_t cp)
```

AST · строки 32–34

```
33 Возвращает (cp >> 10) + 0xd7c0
```

<a id="sym-1895021"></a>

## upb_Unicode_ToLow

Source/ThirdParty/Protobuf/30.0/include/upb/lex/unicode.h, строка 38 · function

```
UPB_INLINE uint16_t upb_Unicode_ToLow(uint32_t cp)
```

AST · строки 38–40

```
39 Возвращает (cp & 0x3ff) | 0xdc00
```

<a id="sym-1895022"></a>

## upb_Unicode_FromPair

Source/ThirdParty/Protobuf/30.0/include/upb/lex/unicode.h, строка 44 · function

```
UPB_INLINE uint32_t upb_Unicode_FromPair(uint32_t high,uint32_t low)
```

AST · строки 44–46

```
45 Возвращает ((high & 0x3ff) << 10) + (low & 0x3ff) + 0x10000
```

<a id="sym-1895023"></a>

## upb_Unicode_ToUTF8

Source/ThirdParty/Protobuf/30.0/include/upb/lex/unicode.h, строка 51 · prototype

```
int upb_Unicode_ToUTF8(uint32_t cp,char * out)
```

Комментарий исходника

```
Outputs a codepoint as UTF8.
Returns the number of bytes written (1-4 on success, 0 on error).
Does not sanity-check the input. Specifically does not check for surrogates.
```

<a id="sym-1895024"></a>

## upb_malloc

Source/ThirdParty/Protobuf/30.0/include/upb/mem/alloc.h, строка 37 · function

```
UPB_INLINE void * upb_malloc(upb_alloc * alloc,size_t size)
```

AST · строки 37–40

```
38 Вызывает UPB_ASSERT(alloc)
39 Возвращает alloc->func(alloc, NULL, 0, size)
```

<a id="sym-1895025"></a>

## upb_realloc

Source/ThirdParty/Protobuf/30.0/include/upb/mem/alloc.h, строка 42 · function

```
UPB_INLINE void * upb_realloc(upb_alloc * alloc,void * ptr,size_t oldsize,size_t size)
```

AST · строки 42–46

```
44 Вызывает UPB_ASSERT(alloc)
45 Возвращает alloc->func(alloc, ptr, oldsize, size)
```

<a id="sym-1895026"></a>

## upb_free

Source/ThirdParty/Protobuf/30.0/include/upb/mem/alloc.h, строка 48 · function

```
UPB_INLINE void upb_free(upb_alloc * alloc,void * ptr)
```

AST · строки 48–51

```
49 Вызывает UPB_ASSERT(alloc)
50 Вызывает alloc->func(alloc, ptr, 0, 0)
```

<a id="sym-1895027"></a>

## upb_free_sized

Source/ThirdParty/Protobuf/30.0/include/upb/mem/alloc.h, строка 53 · function

```
UPB_INLINE void upb_free_sized(upb_alloc * alloc,void * ptr,size_t size)
```

AST · строки 53–56

```
54 Вызывает UPB_ASSERT(alloc)
55 Вызывает alloc->func(alloc, ptr, size, 0)
```

<a id="sym-1895028"></a>

## upb_gmalloc

Source/ThirdParty/Protobuf/30.0/include/upb/mem/alloc.h, строка 67 · function

```
UPB_INLINE void * upb_gmalloc(size_t size)
```

Возвращает результат upb_malloc с аргументами &upb_alloc_global, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–69

```
68 Возвращает upb_malloc(&upb_alloc_global, size)
```

<a id="sym-1895029"></a>

## upb_grealloc

Source/ThirdParty/Protobuf/30.0/include/upb/mem/alloc.h, строка 71 · function

```
UPB_INLINE void * upb_grealloc(void * ptr,size_t oldsize,size_t size)
```

Возвращает результат upb_realloc с аргументами &upb_alloc_global, ptr, oldsize, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает upb_realloc(&upb_alloc_global, ptr, oldsize, size)
```

<a id="sym-1895030"></a>

## upb_gfree

Source/ThirdParty/Protobuf/30.0/include/upb/mem/alloc.h, строка 75 · function

```
UPB_INLINE void upb_gfree(void * ptr)
```

Передаёт управление upb_free с аргументами &upb_alloc_global, ptr. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает upb_free(&upb_alloc_global, ptr)
```

<a id="sym-1895031"></a>

## upb_Arena_Init

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 49 · prototype

```
UPB_API upb_Arena * upb_Arena_Init(void * mem,size_t n,upb_alloc * alloc)
```

Комментарий исходника

```
Creates an arena from the given initial block (if any -- mem may be NULL). If
an initial block is specified, the arena's lifetime cannot be extended by
|upb_Arena_IncRefFor| or |upb_Arena_Fuse|. Additional blocks will be
allocated from |alloc|. If |alloc| is NULL, this is a fixed-size arena and
cannot grow. If an initial block is specified, |n| is its length; if there is
no initial block, |n| is a hint of the size that should be allocated for the
first block of the arena, such that `upb_Arena_Malloc(hint)` will not require
another call to |alloc|.
```

<a id="sym-1895032"></a>

## upb_Arena_Free

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 51 · prototype

```
UPB_API void upb_Arena_Free(upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895033"></a>

## upb_Arena_SetAllocCleanup

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 55 · prototype

```
UPB_API void upb_Arena_SetAllocCleanup(upb_Arena * a,upb_AllocCleanupFunc * func)
```

Комментарий исходника

```
Sets the cleanup function for the upb_alloc used by the arena. Only one
cleanup function can be set, which will be called after all blocks are
freed.
```

<a id="sym-1895034"></a>

## upb_Arena_Fuse

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 62 · prototype

```
UPB_API bool upb_Arena_Fuse(const upb_Arena * a,const upb_Arena * b)
```

Комментарий исходника

```
Fuses the lifetime of two arenas, such that no arenas that have been
transitively fused together will be freed until all of them have reached a
zero refcount. This operation is safe to use concurrently from multiple
threads.
```

<a id="sym-1895035"></a>

## upb_Arena_IsFused

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 65 · prototype

```
UPB_API bool upb_Arena_IsFused(const upb_Arena * a,const upb_Arena * b)
```

Комментарий исходника

```
This operation is safe to use concurrently from multiple threads.
```

<a id="sym-1895036"></a>

## upb_Arena_GetUpbAlloc

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 68 · prototype

```
UPB_API upb_alloc * upb_Arena_GetUpbAlloc(upb_Arena * a)
```

Комментарий исходника

```
Returns the upb_alloc used by the arena.
```

<a id="sym-1895037"></a>

## upb_Arena_IncRefFor

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 71 · prototype

```
bool upb_Arena_IncRefFor(const upb_Arena * a,const void * owner)
```

Комментарий исходника

```
This operation is safe to use concurrently from multiple threads.
```

<a id="sym-1895038"></a>

## upb_Arena_DecRefFor

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 73 · prototype

```
void upb_Arena_DecRefFor(const upb_Arena * a,const void * owner)
```

Комментарий исходника

```
This operation is safe to use concurrently from multiple threads.
```

<a id="sym-1895039"></a>

## upb_Arena_SpaceAllocated

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 76 · prototype

```
uintptr_t upb_Arena_SpaceAllocated(const upb_Arena * a,size_t * fused_count)
```

Комментарий исходника

```
This operation is safe to use concurrently from multiple threads.
```

<a id="sym-1895040"></a>

## upb_Arena_DebugRefCount

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 78 · prototype

```
uint32_t upb_Arena_DebugRefCount(const upb_Arena * a)
```

Комментарий исходника

```
This operation is safe to use concurrently from multiple threads.
```

<a id="sym-1895041"></a>

## upb_Arena_New

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 80 · function

```
UPB_API_INLINE upb_Arena * upb_Arena_New(void)
```

Возвращает результат upb_Arena_Init с аргументами NULL, 0, &upb_alloc_global. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает upb_Arena_Init(NULL, 0, &upb_alloc_global)
```

<a id="sym-1895042"></a>

## upb_Arena_NewSized

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 84 · function

```
UPB_API_INLINE upb_Arena * upb_Arena_NewSized(size_t size_hint)
```

Возвращает результат upb_Arena_Init с аргументами NULL, size_hint, &upb_alloc_global. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает upb_Arena_Init(NULL, size_hint, &upb_alloc_global)
```

<a id="sym-1895043"></a>

## upb_Arena_Malloc

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 88 · prototype

```
UPB_API_INLINE void * upb_Arena_Malloc(struct upb_Arena * a,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895044"></a>

## upb_Arena_Realloc

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 90 · prototype

```
UPB_API_INLINE void * upb_Arena_Realloc(upb_Arena * a,void * ptr,size_t oldsize,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895045"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 93 · prototype

```
const size_t UPB_PRIVATE(kUpbDefaultMaxBlockSize)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

<a id="sym-1895046"></a>

## upb_Arena_SetMaxBlockSize

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 104 · prototype

```
void upb_Arena_SetMaxBlockSize(size_t max)
```

Комментарий исходника

```
Sets the maximum block size for all arenas. This is a global configuration
setting that will affect all existing and future arenas. If
upb_Arena_Malloc() is called with a size larger than this, we will exceed
this size and allocate a larger block.

This API is meant for experimentation only. It will likely be removed in
the future.
This operation is safe to use concurrently from multiple threads.
```

<a id="sym-1895047"></a>

## upb_Arena_ShrinkLast

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 110 · prototype

```
UPB_API_INLINE void upb_Arena_ShrinkLast(upb_Arena * a,void * ptr,size_t oldsize,size_t size)
```

Комментарий исходника

```
Shrinks the last alloc from arena.
REQUIRES: (ptr, oldsize) was the last malloc/realloc from this arena.
We could also add a upb_Arena_TryShrinkLast() which is simply a no-op if
this was not the last alloc.
```

<a id="sym-1895048"></a>

## upb_Arena_SetTraceHandler

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.h, строка 114 · prototype

```
void upb_Arena_SetTraceHandler(void (* initArenaTraceHandler)(const upb_Arena *,size_t size),void (* fuseArenaTraceHandler)(const upb_Arena *,const upb_Arena *),void (* freeArenaTraceHandler)(const upb_Arena *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1895049"></a>

## upb::Arena::Arena

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.hpp, строка 24 · function

```
upb::Arena::Arena()
```

AST · строки 24–24

```
24 Инициализирует — : ptr_(upb_Arena_New(), upb_Arena_Free)
24 Пустое тело функции.
```

<a id="sym-1895050"></a>

## upb::Arena::Arena

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.hpp, строка 25 · function

```
upb::Arena::Arena(char * initial_block,size_t size)
```

AST · строки 25–27

```
26 Инициализирует — : ptr_(upb_Arena_Init(initial_block, size, &upb_alloc_global), upb_Arena_Free)
27 Пустое тело функции.
```

<a id="sym-1895051"></a>

## upb::Arena::Arena

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.hpp, строка 28 · function

```
upb::Arena::Arena(size_t size)
```

AST · строки 28–29

```
29 Инициализирует — : ptr_(upb_Arena_NewSized(size), upb_Arena_Free)
29 Пустое тело функции.
```

<a id="sym-1895052"></a>

## upb::Arena::ptr

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.hpp, строка 31 · function

```
upb_Arena * upb::Arena::ptr() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает ptr_.get()
```

<a id="sym-1895053"></a>

## upb::Arena::Fuse

Source/ThirdParty/Protobuf/30.0/include/upb/mem/arena.hpp, строка 37 · function

```
bool upb::Arena::Fuse(Arena & other)
```

AST · строки 37–37

```
37 Возвращает upb_Arena_Fuse(ptr(), other.ptr())
```

<a id="sym-1895054"></a>

## upb_Arena::UPB_ONLYBITS

Source/ThirdParty/Protobuf/30.0/include/upb/mem/internal/arena.h, строка 28 · prototype

```
char * upb_Arena::UPB_ONLYBITS(ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895055"></a>

## upb_Arena::UPB_ONLYBITS

Source/ThirdParty/Protobuf/30.0/include/upb/mem/internal/arena.h, строка 29 · prototype

```
char * upb_Arena::UPB_ONLYBITS(end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895056"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mem/internal/arena.h, строка 38 · prototype

```
void UPB_PRIVATE(_upb_Arena_SwapIn)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

<a id="sym-1895057"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mem/internal/arena.h, строка 40 · prototype

```
void UPB_PRIVATE(_upb_Arena_SwapOut)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

<a id="sym-1895058"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mem/internal/arena.h, строка 43 · function

```
UPB_INLINE size_t UPB_PRIVATE(_upb_ArenaHas)
```

AST · строки 43–45

```
44 Возвращает (size_t)(a->UPB_ONLYBITS(end) - a->UPB_ONLYBITS(ptr))
```

<a id="sym-1895059"></a>

## upb_Arena_Malloc

Source/ThirdParty/Protobuf/30.0/include/upb/mem/internal/arena.h, строка 47 · function

```
UPB_API_INLINE void * upb_Arena_Malloc(struct upb_Arena * a,size_t size)
```

AST · строки 47–66

```
48 Вызывает UPB_TSAN_CHECK_WRITE(a->UPB_ONLYBITS(ptr))
49 Объявляет — void* UPB_PRIVATE(_upb_Arena_SlowMalloc)(struct upb_Arena * a, size_t size);
51 Записывает в size значение UPB_ALIGN_MALLOC(size)
52 Объявляет — const size_t span = size + UPB_ASAN_GUARD_SIZE;
53 Если (UPB_UNLIKELY(UPB_PRIVATE(_upb_ArenaHas)(a) < span))
54   Возвращает UPB_PRIVATE(_upb_Arena_SlowMalloc)(a, span)
58 Объявляет — void* ret = a->UPB_ONLYBITS(ptr);
59 Вызывает UPB_ASSERT(UPB_ALIGN_MALLOC((uintptr_t)ret) == (uintptr_t)ret)
60 Вызывает UPB_ASSERT(UPB_ALIGN_MALLOC(size) == size)
61 Вызывает UPB_UNPOISON_MEMORY_REGION(ret, size)
63 Обновляет a->UPB_ONLYBITS(ptr) операцией += с span
65 Возвращает ret
```

<a id="sym-1895060"></a>

## upb_Arena_Realloc

Source/ThirdParty/Protobuf/30.0/include/upb/mem/internal/arena.h, строка 68 · function

```
UPB_API_INLINE void * upb_Arena_Realloc(struct upb_Arena * a,void * ptr,size_t oldsize,size_t size)
```

AST · строки 68–93

```
70 Вызывает UPB_TSAN_CHECK_WRITE(a->UPB_ONLYBITS(ptr))
71 Записывает в oldsize значение UPB_ALIGN_MALLOC(oldsize)
72 Записывает в size значение UPB_ALIGN_MALLOC(size)
73 Объявляет — bool is_most_recent_alloc = (uintptr_t)ptr + oldsize == (uintptr_t)a->UPB_ONLYBITS(ptr);
76 Если (is_most_recent_alloc)
77   Объявляет — ptrdiff_t diff = size - oldsize;
78   Если ((ptrdiff_t)UPB_PRIVATE(_upb_ArenaHas)(a) >= diff)
79     Обновляет a->UPB_ONLYBITS(ptr) операцией += с diff
80     Возвращает ptr
82 Иначе
82   Если (size <= oldsize)
83     Возвращает ptr
86 Объявляет — void* ret = upb_Arena_Malloc(a, size);
88 Если (ret && oldsize > 0)
89   Вызывает memcpy(ret, ptr, UPB_MIN(oldsize, size))
92 Возвращает ret
```

<a id="sym-1895061"></a>

## upb_Arena_ShrinkLast

Source/ThirdParty/Protobuf/30.0/include/upb/mem/internal/arena.h, строка 95 · function

```
UPB_API_INLINE void upb_Arena_ShrinkLast(struct upb_Arena * a,void * ptr,size_t oldsize,size_t size)
```

AST · строки 95–105

```
97 Вызывает UPB_TSAN_CHECK_WRITE(a->UPB_ONLYBITS(ptr))
98 Записывает в oldsize значение UPB_ALIGN_MALLOC(oldsize)
99 Записывает в size значение UPB_ALIGN_MALLOC(size)
101 Вызывает UPB_ASSERT((char*)ptr + oldsize == a->UPB_ONLYBITS(ptr) - UPB_ASAN_GUARD_SIZE)
103 Вызывает UPB_ASSERT(size <= oldsize)
104 Записывает в a->UPB_ONLYBITS(ptr) значение (char*)ptr + size
```

<a id="sym-1895062"></a>

## upb_Message_Clear

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 38 · prototype

```
UPB_API_INLINE void upb_Message_Clear(upb_Message * msg,const upb_MiniTable * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895063"></a>

## upb_Message_ClearBaseField

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 40 · prototype

```
UPB_API_INLINE void upb_Message_ClearBaseField(upb_Message * msg,const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 237](symbols-1888.md#sym-1887150) · [строка 342](symbols-1888.md#sym-1887162) · [строка 358](symbols-1888.md#sym-1887165) · [строка 374](symbols-1888.md#sym-1887168)

<a id="sym-1895064"></a>

## upb_Message_ClearExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 43 · prototype

```
UPB_API_INLINE void upb_Message_ClearExtension(upb_Message * msg,const upb_MiniTableExtension * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895065"></a>

## upb_Message_ClearOneof

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 46 · prototype

```
UPB_API_INLINE void upb_Message_ClearOneof(upb_Message * msg,const upb_MiniTable * m,const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895066"></a>

## upb_Message_HasBaseField

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 50 · prototype

```
UPB_API_INLINE bool upb_Message_HasBaseField(const upb_Message * msg,const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 354](symbols-1888.md#sym-1887164) · [строка 370](symbols-1888.md#sym-1887167) · [строка 559](symbols-1888.md#sym-1887190) · [строка 576](symbols-1888.md#sym-1887193)

<a id="sym-1895067"></a>

## upb_Message_HasExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 53 · prototype

```
UPB_API_INLINE bool upb_Message_HasExtension(const upb_Message * msg,const upb_MiniTableExtension * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895068"></a>

## upb_Message_GetField

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 57 · prototype

```
UPB_API_INLINE upb_MessageValue upb_Message_GetField(const upb_Message * msg,const upb_MiniTableField * f,upb_MessageValue default_val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 368](symbols-1896.md#sym-1895183) · [строка 380](symbols-1896.md#sym-1895184) · [строка 392](symbols-1896.md#sym-1895185) · [строка 405](symbols-1896.md#sym-1895186)

<a id="sym-1895069"></a>

## upb_Message_GetTaggedMessagePtr

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 60 · prototype

```
UPB_API_INLINE upb_TaggedMessagePtr upb_Message_GetTaggedMessagePtr(const upb_Message * msg,const upb_MiniTableField * field,upb_Message * default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895070"></a>

## upb_Message_GetArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 64 · prototype

```
UPB_API_INLINE const upb_Array * upb_Message_GetArray(const upb_Message * msg,const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895071"></a>

## upb_Message_GetBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 67 · prototype

```
UPB_API_INLINE bool upb_Message_GetBool(const upb_Message * msg,const upb_MiniTableField * f,bool default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895072"></a>

## upb_Message_GetDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 71 · prototype

```
UPB_API_INLINE double upb_Message_GetDouble(const upb_Message * msg,const upb_MiniTableField * field,double default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895073"></a>

## upb_Message_GetFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 75 · prototype

```
UPB_API_INLINE float upb_Message_GetFloat(const upb_Message * msg,const upb_MiniTableField * f,float default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895074"></a>

## upb_Message_GetInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 79 · prototype

```
UPB_API_INLINE int32_t upb_Message_GetInt32(const upb_Message * msg,const upb_MiniTableField * f,int32_t default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895075"></a>

## upb_Message_GetInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 83 · prototype

```
UPB_API_INLINE int64_t upb_Message_GetInt64(const upb_Message * msg,const upb_MiniTableField * f,int64_t default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895076"></a>

## upb_Message_GetMap

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 87 · prototype

```
UPB_API_INLINE const upb_Map * upb_Message_GetMap(const upb_Message * msg,const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895077"></a>

## upb_Message_GetMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 90 · prototype

```
UPB_API_INLINE const upb_Message * upb_Message_GetMessage(const upb_Message * msg,const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895078"></a>

## upb_Message_GetMutableArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 93 · prototype

```
UPB_API_INLINE upb_Array * upb_Message_GetMutableArray(upb_Message * msg,const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895079"></a>

## upb_Message_GetMutableMap

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 96 · prototype

```
UPB_API_INLINE upb_Map * upb_Message_GetMutableMap(upb_Message * msg,const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895080"></a>

## upb_Message_GetMutableMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 99 · prototype

```
UPB_API_INLINE upb_Message * upb_Message_GetMutableMessage(upb_Message * msg,const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895081"></a>

## upb_Message_GetOrCreateMutableArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 102 · prototype

```
UPB_API_INLINE upb_Array * upb_Message_GetOrCreateMutableArray(upb_Message * msg,const upb_MiniTableField * f,upb_Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895082"></a>

## upb_Message_GetOrCreateMutableMap

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 105 · prototype

```
UPB_API_INLINE upb_Map * upb_Message_GetOrCreateMutableMap(upb_Message * msg,const upb_MiniTable * map_entry_mini_table,const upb_MiniTableField * f,upb_Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895083"></a>

## upb_Message_GetOrCreateMutableMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 109 · prototype

```
UPB_API_INLINE upb_Message * upb_Message_GetOrCreateMutableMessage(upb_Message * msg,const upb_MiniTable * mini_table,const upb_MiniTableField * f,upb_Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895084"></a>

## upb_Message_GetString

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 114 · prototype

```
UPB_API_INLINE upb_StringView upb_Message_GetString(const upb_Message * msg,const upb_MiniTableField * field,upb_StringView default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895085"></a>

## upb_Message_GetUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 117 · prototype

```
UPB_API_INLINE uint32_t upb_Message_GetUInt32(const upb_Message * msg,const upb_MiniTableField * f,uint32_t default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895086"></a>

## upb_Message_GetUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 121 · prototype

```
UPB_API_INLINE uint64_t upb_Message_GetUInt64(const upb_Message * msg,const upb_MiniTableField * f,uint64_t default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895087"></a>

## upb_Message_SetClosedEnum

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 125 · prototype

```
UPB_API_INLINE void upb_Message_SetClosedEnum(upb_Message * msg,const upb_MiniTable * msg_mini_table,const upb_MiniTableField * f,int32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895088"></a>

## upb_Message_SetBaseField

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 131 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseField(upb_Message * msg,const upb_MiniTableField * f,const void * val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 677](symbols-1888.md#sym-1887208) · [строка 681](symbols-1888.md#sym-1887209) · [строка 842](symbols-1888.md#sym-1887225) · [строка 855](symbols-1888.md#sym-1887227)

<a id="sym-1895089"></a>

## upb_Message_SetBaseFieldBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 135 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseFieldBool(struct upb_Message * msg,const upb_MiniTableField * f,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895090"></a>

## upb_Message_SetBaseFieldDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 139 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseFieldDouble(struct upb_Message * msg,const upb_MiniTableField * f,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895091"></a>

## upb_Message_SetBaseFieldFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 143 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseFieldFloat(struct upb_Message * msg,const upb_MiniTableField * f,float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895092"></a>

## upb_Message_SetBaseFieldInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 147 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseFieldInt32(struct upb_Message * msg,const upb_MiniTableField * f,int32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895093"></a>

## upb_Message_SetBaseFieldInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 151 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseFieldInt64(struct upb_Message * msg,const upb_MiniTableField * f,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895094"></a>

## upb_Message_SetBaseFieldMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 155 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseFieldMessage(struct upb_Message * msg,const upb_MiniTableField * f,upb_Message * value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 818](symbols-1896.md#sym-1895226)

<a id="sym-1895095"></a>

## upb_Message_SetBaseFieldString

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 159 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseFieldString(struct upb_Message * msg,const upb_MiniTableField * f,upb_StringView value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895096"></a>

## upb_Message_SetBaseFieldUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 163 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseFieldUInt32(struct upb_Message * msg,const upb_MiniTableField * f,uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895097"></a>

## upb_Message_SetBaseFieldUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 167 · prototype

```
UPB_API_INLINE void upb_Message_SetBaseFieldUInt64(struct upb_Message * msg,const upb_MiniTableField * f,uint64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895098"></a>

## upb_Message_GetExtensionBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 172 · prototype

```
UPB_API_INLINE bool upb_Message_GetExtensionBool(const upb_Message * msg,const upb_MiniTableExtension * f,bool default_val)
```

Комментарий исходника

```
Extension Getters ///////////////////////////////////////////////////////////
```

<a id="sym-1895099"></a>

## upb_Message_GetExtensionDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 175 · prototype

```
UPB_API_INLINE double upb_Message_GetExtensionDouble(const upb_Message * msg,const upb_MiniTableExtension * f,double default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895100"></a>

## upb_Message_GetExtensionFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 179 · prototype

```
UPB_API_INLINE float upb_Message_GetExtensionFloat(const upb_Message * msg,const upb_MiniTableExtension * f,float default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895101"></a>

## upb_Message_GetExtensionInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 182 · prototype

```
UPB_API_INLINE int32_t upb_Message_GetExtensionInt32(const upb_Message * msg,const upb_MiniTableExtension * f,int32_t default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895102"></a>

## upb_Message_GetExtensionInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 186 · prototype

```
UPB_API_INLINE int64_t upb_Message_GetExtensionInt64(const upb_Message * msg,const upb_MiniTableExtension * f,int64_t default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895103"></a>

## upb_Message_GetExtensionUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 190 · prototype

```
UPB_API_INLINE uint32_t upb_Message_GetExtensionUInt32(const upb_Message * msg,const upb_MiniTableExtension * f,uint32_t default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895104"></a>

## upb_Message_GetExtensionUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 194 · prototype

```
UPB_API_INLINE uint64_t upb_Message_GetExtensionUInt64(const upb_Message * msg,const upb_MiniTableExtension * f,uint64_t default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895105"></a>

## upb_Message_GetExtensionString

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 198 · prototype

```
UPB_API_INLINE upb_StringView upb_Message_GetExtensionString(const upb_Message * msg,const upb_MiniTableExtension * f,upb_StringView default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895106"></a>

## upb_Message_GetExtensionMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 202 · prototype

```
UPB_API_INLINE upb_Message * upb_Message_GetExtensionMessage(const upb_Message * msg,const upb_MiniTableExtension * f,struct upb_Message * default_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895107"></a>

## upb_Message_GetExtensionArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 206 · prototype

```
UPB_API_INLINE const upb_Array * upb_Message_GetExtensionArray(const upb_Message * msg,const upb_MiniTableExtension * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895108"></a>

## upb_Message_GetExtensionMutableArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 209 · prototype

```
UPB_API_INLINE upb_Array * upb_Message_GetExtensionMutableArray(upb_Message * msg,const upb_MiniTableExtension * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895109"></a>

## upb_Message_SetExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 214 · prototype

```
UPB_API_INLINE bool upb_Message_SetExtension(upb_Message * msg,const upb_MiniTableExtension * e,const void * value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 344](symbols-1896.md#sym-1895181) · [строка 697](symbols-1896.md#sym-1895213) · [строка 706](symbols-1896.md#sym-1895214) · [строка 715](symbols-1896.md#sym-1895215)

<a id="sym-1895110"></a>

## upb_Message_SetExtensionBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 218 · prototype

```
UPB_API_INLINE bool upb_Message_SetExtensionBool(struct upb_Message * msg,const upb_MiniTableExtension * e,bool value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895111"></a>

## upb_Message_SetExtensionDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 222 · prototype

```
UPB_API_INLINE bool upb_Message_SetExtensionDouble(struct upb_Message * msg,const upb_MiniTableExtension * e,double value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895112"></a>

## upb_Message_SetExtensionFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 226 · prototype

```
UPB_API_INLINE bool upb_Message_SetExtensionFloat(struct upb_Message * msg,const upb_MiniTableExtension * e,float value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895113"></a>

## upb_Message_SetExtensionInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 230 · prototype

```
UPB_API_INLINE bool upb_Message_SetExtensionInt32(struct upb_Message * msg,const upb_MiniTableExtension * e,int32_t value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895114"></a>

## upb_Message_SetExtensionInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 234 · prototype

```
UPB_API_INLINE bool upb_Message_SetExtensionInt64(struct upb_Message * msg,const upb_MiniTableExtension * e,int64_t value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895115"></a>

## upb_Message_SetExtensionString

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 238 · prototype

```
UPB_API_INLINE bool upb_Message_SetExtensionString(struct upb_Message * msg,const upb_MiniTableExtension * e,upb_StringView value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895116"></a>

## upb_Message_SetExtensionUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 242 · prototype

```
UPB_API_INLINE bool upb_Message_SetExtensionUInt32(struct upb_Message * msg,const upb_MiniTableExtension * e,uint32_t value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895117"></a>

## upb_Message_SetExtensionUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 246 · prototype

```
UPB_API_INLINE bool upb_Message_SetExtensionUInt64(struct upb_Message * msg,const upb_MiniTableExtension * e,uint64_t value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895118"></a>

## upb_Message_SetBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 252 · prototype

```
UPB_API_INLINE bool upb_Message_SetBool(upb_Message * msg,const upb_MiniTableField * f,bool value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895119"></a>

## upb_Message_SetDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 256 · prototype

```
UPB_API_INLINE bool upb_Message_SetDouble(upb_Message * msg,const upb_MiniTableField * f,double value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895120"></a>

## upb_Message_SetFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 260 · prototype

```
UPB_API_INLINE bool upb_Message_SetFloat(upb_Message * msg,const upb_MiniTableField * f,float value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895121"></a>

## upb_Message_SetInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 264 · prototype

```
UPB_API_INLINE bool upb_Message_SetInt32(upb_Message * msg,const upb_MiniTableField * f,int32_t value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895122"></a>

## upb_Message_SetInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 268 · prototype

```
UPB_API_INLINE bool upb_Message_SetInt64(upb_Message * msg,const upb_MiniTableField * f,int64_t value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895123"></a>

## upb_Message_SetMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 274 · prototype

```
UPB_API_INLINE void upb_Message_SetMessage(upb_Message * msg,const upb_MiniTableField * f,upb_Message * value)
```

Комментарий исходника

```
Unlike the other similarly-named setters, this function can only be
called on base fields. Prefer upb_Message_SetBaseFieldMessage().
```

<a id="sym-1895124"></a>

## upb_Message_SetString

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 278 · prototype

```
UPB_API_INLINE bool upb_Message_SetString(upb_Message * msg,const upb_MiniTableField * f,upb_StringView value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895125"></a>

## upb_Message_SetUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 282 · prototype

```
UPB_API_INLINE bool upb_Message_SetUInt32(upb_Message * msg,const upb_MiniTableField * f,uint32_t value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895126"></a>

## upb_Message_SetUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 286 · prototype

```
UPB_API_INLINE bool upb_Message_SetUInt64(upb_Message * msg,const upb_MiniTableField * f,uint64_t value,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895127"></a>

## upb_Message_ResizeArrayUninitialized

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 292 · prototype

```
UPB_API_INLINE void * upb_Message_ResizeArrayUninitialized(upb_Message * msg,const upb_MiniTableField * f,size_t size,upb_Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895128"></a>

## upb_Message_WhichOneofFieldNumber

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 296 · prototype

```
UPB_API_INLINE uint32_t upb_Message_WhichOneofFieldNumber(const upb_Message * message,const upb_MiniTableField * oneof_field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895129"></a>

## upb_Message_WhichOneof

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 301 · prototype

```
UPB_API_INLINE const upb_MiniTableField * upb_Message_WhichOneof(const upb_Message * msg,const upb_MiniTable * m,const upb_MiniTableField * f)
```

Комментарий исходника

```
For a field `f` which is in a oneof, return the field of that
oneof that is actually set (or NULL if none).
```

<a id="sym-1895130"></a>

## upb_Message_SetMapEntry

Source/ThirdParty/Protobuf/30.0/include/upb/message/accessors.h, строка 306 · prototype

```
bool upb_Message_SetMapEntry(upb_Map * map,const upb_MiniTable * mini_table,const upb_MiniTableField * field,upb_Message * map_entry_message,upb_Arena * arena)
```

Комментарий исходника

```
Updates a map entry given an entry message.
```

<a id="sym-1895131"></a>

## upb_Array_New

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 30 · prototype

```
UPB_API upb_Array * upb_Array_New(upb_Arena * a,upb_CType type)
```

Комментарий исходника

```
Creates a new array on the given arena that holds elements of this type.
```

<a id="sym-1895132"></a>

## upb_Array_Size

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 33 · prototype

```
UPB_API_INLINE size_t upb_Array_Size(const upb_Array * arr)
```

Комментарий исходника

```
Returns the number of elements in the array.
```

<a id="sym-1895133"></a>

## upb_Array_Get

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 36 · prototype

```
UPB_API upb_MessageValue upb_Array_Get(const upb_Array * arr,size_t i)
```

Комментарий исходника

```
Returns the given element, which must be within the array's current size.
```

<a id="sym-1895134"></a>

## upb_Array_GetMutable

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 40 · prototype

```
UPB_API upb_MutableMessageValue upb_Array_GetMutable(upb_Array * arr,size_t i)
```

Комментарий исходника

```
Returns a mutating pointer to the given element, which must be within the
array's current size.
```

<a id="sym-1895135"></a>

## upb_Array_Set

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 43 · prototype

```
UPB_API void upb_Array_Set(upb_Array * arr,size_t i,upb_MessageValue val)
```

Комментарий исходника

```
Sets the given element, which must be within the array's current size.
```

<a id="sym-1895136"></a>

## upb_Array_Append

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 46 · prototype

```
UPB_API bool upb_Array_Append(upb_Array * array,upb_MessageValue val,upb_Arena * arena)
```

Комментарий исходника

```
Appends an element to the array. Returns false on allocation failure.
```

<a id="sym-1895137"></a>

## upb_Array_Move

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 51 · prototype

```
UPB_API void upb_Array_Move(upb_Array * array,size_t dst_idx,size_t src_idx,size_t count)
```

Комментарий исходника

```
Moves elements within the array using memmove().
Like memmove(), the source and destination elements may be overlapping.
```

<a id="sym-1895138"></a>

## upb_Array_Insert

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 58 · prototype

```
UPB_API bool upb_Array_Insert(upb_Array * array,size_t i,size_t count,upb_Arena * arena)
```

Комментарий исходника

```
Inserts one or more empty elements into the array.
Existing elements are shifted right.
The new elements have undefined state and must be set with `upb_Array_Set()`.
REQUIRES: `i <= upb_Array_Size(arr)`
```

<a id="sym-1895139"></a>

## upb_Array_Delete

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 64 · prototype

```
UPB_API void upb_Array_Delete(upb_Array * array,size_t i,size_t count)
```

Комментарий исходника

```
Deletes one or more elements from the array.
Existing elements are shifted left.
REQUIRES: `i + count <= upb_Array_Size(arr)`
```

<a id="sym-1895140"></a>

## upb_Array_Reserve

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 67 · prototype

```
UPB_API_INLINE bool upb_Array_Reserve(struct upb_Array * array,size_t size,upb_Arena * arena)
```

Комментарий исходника

```
Reserves |size| elements of storage for the array.
```

<a id="sym-1895141"></a>

## upb_Array_Resize

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 72 · prototype

```
UPB_API bool upb_Array_Resize(upb_Array * array,size_t size,upb_Arena * arena)
```

Комментарий исходника

```
Changes the size of a vector. New elements are initialized to NULL/0.
Returns false on allocation failure.
```

<a id="sym-1895142"></a>

## upb_Array_DataPtr

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 75 · prototype

```
UPB_API_INLINE const void * upb_Array_DataPtr(const upb_Array * arr)
```

Комментарий исходника

```
Returns pointer to array data.
```

<a id="sym-1895143"></a>

## upb_Array_MutableDataPtr

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 78 · prototype

```
UPB_API_INLINE void * upb_Array_MutableDataPtr(upb_Array * arr)
```

Комментарий исходника

```
Returns mutable pointer to array data.
```

<a id="sym-1895144"></a>

## upb_Array_Freeze

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 83 · prototype

```
UPB_API void upb_Array_Freeze(upb_Array * arr,const upb_MiniTable * m)
```

Комментарий исходника

```
Mark an array and all of its descendents as frozen/immutable.
If the array elements are messages then |m| must point to the minitable for
those messages. Otherwise |m| must be NULL.
```

<a id="sym-1895145"></a>

## upb_Array_IsFrozen

Source/ThirdParty/Protobuf/30.0/include/upb/message/array.h, строка 86 · prototype

```
UPB_API_INLINE bool upb_Array_IsFrozen(const upb_Array * arr)
```

Комментарий исходника

```
Returns whether an array has been frozen.
```

<a id="sym-1895146"></a>

## upb_Message_IsEmpty

Source/ThirdParty/Protobuf/30.0/include/upb/message/compare.h, строка 34 · prototype

```
UPB_API bool upb_Message_IsEmpty(const upb_Message * msg,const upb_MiniTable * m)
```

Комментарий исходника

```
Returns true if no known fields or extensions are set in the message.
```

<a id="sym-1895147"></a>

## upb_Message_IsEqual

Source/ThirdParty/Protobuf/30.0/include/upb/message/compare.h, строка 37 · prototype

```
UPB_API bool upb_Message_IsEqual(const upb_Message * msg1,const upb_Message * msg2,const upb_MiniTable * m,int options)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 67](symbols-1896.md#sym-1895148)

<a id="sym-1895148"></a>

## upb_MessageValue_IsEqual

Source/ThirdParty/Protobuf/30.0/include/upb/message/compare.h, строка 42 · function

```
UPB_API_INLINE bool upb_MessageValue_IsEqual(upb_MessageValue val1,upb_MessageValue val2,upb_CType ctype,const upb_MiniTable * m,int options)
```

AST · строки 42–73

```
47 Выбор ветви — switch (ctype)
48   Ветка kUpb_CType_Bool
49     Возвращает val1.bool_val == val2.bool_val
51   Ветка kUpb_CType_Float
52   Ветка kUpb_CType_Int32
53   Ветка kUpb_CType_UInt32
54   Ветка kUpb_CType_Enum
55     Возвращает val1.int32_val == val2.int32_val
57   Ветка kUpb_CType_Double
58   Ветка kUpb_CType_Int64
59   Ветка kUpb_CType_UInt64
60     Возвращает val1.int64_val == val2.int64_val
62   Ветка kUpb_CType_String
63   Ветка kUpb_CType_Bytes
64     Возвращает upb_StringView_IsEqual(val1.str_val, val2.str_val)
66   Ветка kUpb_CType_Message
67     Возвращает upb_Message_IsEqual(val1.msg_val, val2.msg_val, m, options)
69   Ветка default
70     Вызывает UPB_UNREACHABLE()
71     Возвращает false
```

<a id="sym-1895149"></a>

## upb_Message_NextExtensionReverse

Source/ThirdParty/Protobuf/30.0/include/upb/message/compat.h, строка 29 · prototype

```
bool upb_Message_NextExtensionReverse(const upb_Message * msg,const upb_MiniTableExtension ** result,uintptr_t * iter)
```

Комментарий исходника

```
Same as upb_Message_NextExtension but iterates in reverse wire order
```

<a id="sym-1895150"></a>

## upb_Message_FindExtensionByNumber

Source/ThirdParty/Protobuf/30.0/include/upb/message/compat.h, строка 33 · prototype

```
const upb_MiniTableExtension * upb_Message_FindExtensionByNumber(const upb_Message * msg,uint32_t field_number)
```

Комментарий исходника

```
Returns the minitable with the given field number, or NULL on failure.
```

<a id="sym-1895151"></a>

## upb_Message_DeepClone

Source/ThirdParty/Protobuf/30.0/include/upb/message/copy.h, строка 25 · prototype

```
upb_Message * upb_Message_DeepClone(const upb_Message * msg,const upb_MiniTable * m,upb_Arena * arena)
```

Комментарий исходника

```
Deep clones a message using the provided target arena.
```

<a id="sym-1895152"></a>

## upb_Message_ShallowClone

Source/ThirdParty/Protobuf/30.0/include/upb/message/copy.h, строка 29 · prototype

```
upb_Message * upb_Message_ShallowClone(const upb_Message * msg,const upb_MiniTable * m,upb_Arena * arena)
```

Комментарий исходника

```
Shallow clones a message using the provided target arena.
```

<a id="sym-1895153"></a>

## upb_Array_DeepClone

Source/ThirdParty/Protobuf/30.0/include/upb/message/copy.h, строка 33 · prototype

```
upb_Array * upb_Array_DeepClone(const upb_Array * array,upb_CType value_type,const upb_MiniTable * sub,upb_Arena * arena)
```

Комментарий исходника

```
Deep clones array contents.
```

<a id="sym-1895154"></a>

## upb_Map_DeepClone

Source/ThirdParty/Protobuf/30.0/include/upb/message/copy.h, строка 37 · prototype

```
upb_Map * upb_Map_DeepClone(const upb_Map * map,upb_CType key_type,upb_CType value_type,const upb_MiniTable * map_entry_table,upb_Arena * arena)
```

Комментарий исходника

```
Deep clones map contents.
```

<a id="sym-1895155"></a>

## upb_Message_DeepCopy

Source/ThirdParty/Protobuf/30.0/include/upb/message/copy.h, строка 43 · prototype

```
bool upb_Message_DeepCopy(upb_Message * dst,const upb_Message * src,const upb_MiniTable * m,upb_Arena * arena)
```

Комментарий исходника

```
Deep copies the message from src to dst.
```

<a id="sym-1895156"></a>

## upb_Message_ShallowCopy

Source/ThirdParty/Protobuf/30.0/include/upb/message/copy.h, строка 47 · prototype

```
void upb_Message_ShallowCopy(upb_Message * dst,const upb_Message * src,const upb_MiniTable * m)
```

Комментарий исходника

```
Shallow copies the message from src to dst.
```

<a id="sym-1895157"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 61 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_Message_GetHasbit)
```

AST с фрагментами · строки 61–67

```
63 Объявляет — const size_t offset = UPB_PRIVATE(_upb_MiniTableField_HasbitOffset)(f);
64 Объявляет — const char mask = UPB_PRIVATE(_upb_MiniTableField_HasbitMask)(f);
66 Возвращает (*UPB_PTR_AT(msg, offset, const char) & mask) != 0
```

<a id="sym-1895158"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 69 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Message_SetHasbit)
```

AST с фрагментами · строки 69–75

```
71 Объявляет — const size_t offset = UPB_PRIVATE(_upb_MiniTableField_HasbitOffset)(f);
72 Объявляет — const char mask = UPB_PRIVATE(_upb_MiniTableField_HasbitMask)(f);
74 Фрагмент с неоднозначным синтаксисом — (*UPB_PTR_AT(msg, offset, char)) |=
74 Операция — mask
```

<a id="sym-1895159"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 77 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Message_ClearHasbit)
```

AST с фрагментами · строки 77–83

```
79 Объявляет — const size_t offset = UPB_PRIVATE(_upb_MiniTableField_HasbitOffset)(f);
80 Объявляет — const char mask = UPB_PRIVATE(_upb_MiniTableField_HasbitMask)(f);
82 Фрагмент с неоднозначным синтаксисом — (*UPB_PTR_AT(msg, offset, char)) &=
82 Операция — ~mask
```

<a id="sym-1895160"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 87 · function

```
UPB_INLINE uint32_t * UPB_PRIVATE(_upb_Message_OneofCasePtr)
```

AST с фрагментами · строки 87–91

```
89 Возвращает UPB_PTR_AT(msg, UPB_PRIVATE(_upb_MiniTableField_OneofOffset)(f), uint32_t)
```

<a id="sym-1895161"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 93 · function

```
UPB_INLINE uint32_t UPB_PRIVATE(_upb_Message_GetOneofCase)
```

AST · строки 93–99

```
95 Объявляет — const uint32_t* ptr = UPB_PRIVATE(_upb_Message_OneofCasePtr)((struct upb_Message*)msg, f);
98 Возвращает *ptr
```

<a id="sym-1895162"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 101 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Message_SetOneofCase)
```

AST · строки 101–106

```
103 Объявляет — uint32_t* ptr = UPB_PRIVATE(_upb_Message_OneofCasePtr)(msg, f);
105 Записывает в *ptr значение upb_MiniTableField_Number(f)
```

<a id="sym-1895163"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 110 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_Message_ClearOneofCase)
```

AST · строки 110–117

```
112 Объявляет — uint32_t* ptr = UPB_PRIVATE(_upb_Message_OneofCasePtr)(msg, f);
114 Если (*ptr != upb_MiniTableField_Number(f))
114   Возвращает false
115 Записывает в *ptr значение 0
116 Возвращает true
```

<a id="sym-1895164"></a>

## upb_Message_WhichOneofFieldNumber

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 119 · function

```
UPB_API_INLINE uint32_t upb_Message_WhichOneofFieldNumber(const struct upb_Message * message,const upb_MiniTableField * oneof_field)
```

AST · строки 119–123

```
121 Вызывает UPB_ASSUME(upb_MiniTableField_IsInOneof(oneof_field))
122 Возвращает UPB_PRIVATE(_upb_Message_GetOneofCase)(message, oneof_field)
```

<a id="sym-1895165"></a>

## upb_Message_WhichOneof

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 125 · function

```
UPB_API_INLINE const upb_MiniTableField * upb_Message_WhichOneof(const struct upb_Message * msg,const upb_MiniTable * m,const upb_MiniTableField * f)
```

Границы Ctags · строки 125–134

```
128 Объявляет — uint32_t field_number = upb_Message_WhichOneofFieldNumber(msg, f);
129 Если (field_number == 0)
131   Возвращает NULL
133 Возвращает upb_MiniTable_FindFieldByNumber(m, field_number)
```

<a id="sym-1895166"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 139 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_Message_IsInitializedShallow)
```

AST · строки 139–145

```
141 Объявляет — uint64_t bits;
142 Вызывает memcpy(&bits, msg + 1, sizeof(bits))
143 Записывает в bits значение upb_BigEndian64(bits)
144 Возвращает (UPB_PRIVATE(_upb_MiniTable_RequiredMask)(m) & ~bits) == 0
```

<a id="sym-1895167"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 147 · function

```
UPB_INLINE void * UPB_PRIVATE(_upb_Message_MutableDataPtr)
```

AST · строки 147–150

```
149 Возвращает (char*)msg + f->UPB_ONLYBITS(offset)
```

<a id="sym-1895168"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 152 · function

```
UPB_INLINE const void * UPB_PRIVATE(_upb_Message_DataPtr)
```

AST · строки 152–155

```
154 Возвращает (const char*)msg + f->UPB_ONLYBITS(offset)
```

<a id="sym-1895169"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 157 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Message_SetPresence)
```

AST · строки 157–164

```
159 Если (UPB_PRIVATE(_upb_MiniTableField_HasHasbit)(f))
160   Вызывает UPB_PRIVATE(_upb_Message_SetHasbit)(msg, f)
161 Иначе
161   Если (upb_MiniTableField_IsInOneof(f))
162     Вызывает UPB_PRIVATE(_upb_Message_SetOneofCase)(msg, f)
```

<a id="sym-1895170"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 166 · function

```
UPB_INLINE_IF_NOT_GCC void UPB_PRIVATE(_upb_MiniTableField_DataCopy)
```

AST · строки 166–184

```
168 Выбор ветви — switch (UPB_PRIVATE(_upb_MiniTableField_GetRep)(f))
169   Ветка kUpb_FieldRep_1Byte
170     Вызывает memcpy(to, from, 1)
171     Завершает вызов без значения
172   Ветка kUpb_FieldRep_4Byte
173     Вызывает memcpy(to, from, 4)
174     Завершает вызов без значения
175   Ветка kUpb_FieldRep_8Byte
176     Вызывает memcpy(to, from, 8)
177     Завершает вызов без значения
178   Ветка kUpb_FieldRep_StringView
179     Вызывает memcpy(to, from, sizeof(upb_StringView))
180     Завершает вызов без значения
183 Вызывает UPB_UNREACHABLE()
```

<a id="sym-1895171"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 186 · function

```
UPB_INLINE_IF_NOT_GCC bool UPB_PRIVATE(_upb_MiniTableField_DataEquals)
```

AST · строки 186–202

```
188 Выбор ветви — switch (UPB_PRIVATE(_upb_MiniTableField_GetRep)(f))
189   Ветка kUpb_FieldRep_1Byte
190     Возвращает memcmp(a, b, 1) == 0
191   Ветка kUpb_FieldRep_4Byte
192     Возвращает memcmp(a, b, 4) == 0
193   Ветка kUpb_FieldRep_8Byte
194     Возвращает memcmp(a, b, 8) == 0
195   Ветка kUpb_FieldRep_StringView
196     Объявляет — const upb_StringView sa = *(const upb_StringView*)a;
197     Объявляет — const upb_StringView sb = *(const upb_StringView*)b;
198     Возвращает upb_StringView_IsEqual(sa, sb)
201 Вызывает UPB_UNREACHABLE()
```

<a id="sym-1895172"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 204 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_MiniTableField_DataClear)
```

AST · строки 204–208

```
206 Объявляет — const char zero[16] = {0};
207 Вызывает UPB_PRIVATE(_upb_MiniTableField_DataCopy)(f, val, zero)
```

<a id="sym-1895173"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 210 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_MiniTableField_DataIsZero)
```

AST · строки 210–214

```
212 Объявляет — const char zero[16] = {0};
213 Возвращает UPB_PRIVATE(_upb_MiniTableField_DataEquals)(f, val, zero)
```

<a id="sym-1895174"></a>

## upb_Message_HasBaseField

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 248 · function

```
UPB_API_INLINE bool upb_Message_HasBaseField(const struct upb_Message * msg,const upb_MiniTableField * field)
```

AST · строки 248–258

```
250 Вызывает UPB_ASSERT(upb_MiniTableField_HasPresence(field))
251 Вызывает UPB_ASSUME(!upb_MiniTableField_IsExtension(field))
252 Если (upb_MiniTableField_IsInOneof(field))
253   Возвращает UPB_PRIVATE(_upb_Message_GetOneofCase)(msg, field) == upb_MiniTableField_Number(field)
255 Иначе
256   Возвращает UPB_PRIVATE(_upb_Message_GetHasbit)(msg, field)
```

<a id="sym-1895175"></a>

## upb_Message_HasExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 260 · function

```
UPB_API_INLINE bool upb_Message_HasExtension(const struct upb_Message * msg,const upb_MiniTableExtension * e)
```

AST · строки 260–264

```
262 Вызывает UPB_ASSERT(upb_MiniTableField_HasPresence(&e->UPB_PRIVATE(field)))
263 Возвращает UPB_PRIVATE(_upb_Message_Getext)(msg, e) != NULL
```

<a id="sym-1895176"></a>

## _upb_Message_GetNonExtensionField

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 266 · function

```
UPB_FORCEINLINE void _upb_Message_GetNonExtensionField(const struct upb_Message * msg,const upb_MiniTableField * field,const void * default_val,void * val)
```

AST · строки 266–278

```
269 Вызывает UPB_ASSUME(!upb_MiniTableField_IsExtension(field))
270 Если ((upb_MiniTableField_IsInOneof(field) || !UPB_PRIVATE(_upb_MiniTableField_DataIsZero)(field, default_val)) && !upb_Message_HasBaseField(msg, field))
273   Вызывает UPB_PRIVATE(_upb_MiniTableField_DataCopy)(field, val, default_val)
274   Завершает вызов без значения
276 Вызывает UPB_PRIVATE(_upb_MiniTableField_DataCopy) (field, val, UPB_PRIVATE(_upb_Message_DataPtr)(msg, field))
```

<a id="sym-1895177"></a>

## _upb_Message_GetExtensionField

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 280 · function

```
UPB_INLINE void _upb_Message_GetExtensionField(const struct upb_Message * msg,const upb_MiniTableExtension * mt_ext,const void * default_val,void * val)
```

AST · строки 280–292

```
283 Объявляет — const upb_Extension* ext = UPB_PRIVATE(_upb_Message_Getext)(msg, mt_ext);
284 Объявляет — const upb_MiniTableField* f = &mt_ext->UPB_PRIVATE(field);
285 Вызывает UPB_ASSUME(upb_MiniTableField_IsExtension(f))
287 Если (ext)
288   Вызывает UPB_PRIVATE(_upb_MiniTableField_DataCopy)(f, val, &ext->data)
289 Иначе
290   Вызывает UPB_PRIVATE(_upb_MiniTableField_DataCopy)(f, val, default_val)
```

<a id="sym-1895178"></a>

## upb_Message_GetField

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 299 · function

```
UPB_API_INLINE upb_MessageValue upb_Message_GetField(const struct upb_Message * msg,const upb_MiniTableField * field,upb_MessageValue default_val)
```

AST · строки 299–310

```
302 Объявляет — upb_MessageValue ret;
303 Если (upb_MiniTableField_IsExtension(field))
304   Вызывает _upb_Message_GetExtensionField(msg, (upb_MiniTableExtension*)field, &default_val, &ret)
306 Иначе
307   Вызывает _upb_Message_GetNonExtensionField(msg, field, &default_val, &ret)
309 Возвращает ret
```

<a id="sym-1895179"></a>

## upb_Message_SetBaseField

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 312 · function

```
UPB_API_INLINE void upb_Message_SetBaseField(struct upb_Message * msg,const upb_MiniTableField * f,const void * val)
```

AST · строки 312–320

```
315 Вызывает UPB_ASSERT(!upb_Message_IsFrozen(msg))
316 Вызывает UPB_ASSUME(!upb_MiniTableField_IsExtension(f))
317 Вызывает UPB_PRIVATE(_upb_Message_SetPresence)(msg, f)
318 Вызывает UPB_PRIVATE(_upb_MiniTableField_DataCopy) (f, UPB_PRIVATE(_upb_Message_MutableDataPtr)(msg, f), val)
```

<a id="sym-1895180"></a>

## upb_Message_SetExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 322 · function

```
UPB_API_INLINE bool upb_Message_SetExtension(struct upb_Message * msg,const upb_MiniTableExtension * e,const void * val,upb_Arena * a)
```

AST · строки 322–333

```
325 Вызывает UPB_ASSERT(!upb_Message_IsFrozen(msg))
326 Вызывает UPB_ASSERT(a)
327 Объявляет — upb_Extension* ext = UPB_PRIVATE(_upb_Message_GetOrCreateExtension)(msg, e, a);
329 Если (!ext)
329   Возвращает false
330 Вызывает UPB_PRIVATE(_upb_MiniTableField_DataCopy) (&e->UPB_PRIVATE(field), &ext->data, val)
332 Возвращает true
```

<a id="sym-1895181"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 338 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_Message_SetField)
```

AST · строки 338–349

```
342 Если (upb_MiniTableField_IsExtension(f))
343   Объявляет — const upb_MiniTableExtension* ext = (const upb_MiniTableExtension*)f;
344   Возвращает upb_Message_SetExtension(msg, ext, &val, a)
345 Иначе
346   Вызывает upb_Message_SetBaseField(msg, f, &val)
347   Возвращает true
```

<a id="sym-1895182"></a>

## upb_Message_GetArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 351 · function

```
UPB_API_INLINE const upb_Array * upb_Message_GetArray(const struct upb_Message * msg,const upb_MiniTableField * f)
```

AST · строки 351–358

```
353 Вызывает UPB_PRIVATE(_upb_MiniTableField_CheckIsArray)(f)
354 Объявляет — upb_Array* ret;
355 Объявляет — const upb_Array* default_val = NULL;
356 Вызывает _upb_Message_GetNonExtensionField(msg, f, &default_val, &ret)
357 Возвращает ret
```

<a id="sym-1895183"></a>

## upb_Message_GetBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 360 · function

```
UPB_API_INLINE bool upb_Message_GetBool(const struct upb_Message * msg,const upb_MiniTableField * f,bool default_val)
```

AST · строки 360–369

```
363 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Bool)
364 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
365 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_1Byte)
366 Объявляет — upb_MessageValue def;
367 Записывает в def.bool_val значение default_val
368 Возвращает upb_Message_GetField(msg, f, def).bool_val
```

<a id="sym-1895184"></a>

## upb_Message_GetDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 371 · function

```
UPB_API_INLINE double upb_Message_GetDouble(const struct upb_Message * msg,const upb_MiniTableField * f,double default_val)
```

AST · строки 371–381

```
374 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Double)
375 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
376 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_8Byte)
378 Объявляет — upb_MessageValue def;
379 Записывает в def.double_val значение default_val
380 Возвращает upb_Message_GetField(msg, f, def).double_val
```

<a id="sym-1895185"></a>

## upb_Message_GetFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 383 · function

```
UPB_API_INLINE float upb_Message_GetFloat(const struct upb_Message * msg,const upb_MiniTableField * f,float default_val)
```

AST · строки 383–393

```
386 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Float)
387 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
388 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_4Byte)
390 Объявляет — upb_MessageValue def;
391 Записывает в def.float_val значение default_val
392 Возвращает upb_Message_GetField(msg, f, def).float_val
```

<a id="sym-1895186"></a>

## upb_Message_GetInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 395 · function

```
UPB_API_INLINE int32_t upb_Message_GetInt32(const struct upb_Message * msg,const upb_MiniTableField * f,int32_t default_val)
```

AST · строки 395–406

```
398 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Int32 || upb_MiniTableField_CType(f) == kUpb_CType_Enum)
400 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
401 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_4Byte)
403 Объявляет — upb_MessageValue def;
404 Записывает в def.int32_val значение default_val
405 Возвращает upb_Message_GetField(msg, f, def).int32_val
```

<a id="sym-1895187"></a>

## upb_Message_GetInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 408 · function

```
UPB_API_INLINE int64_t upb_Message_GetInt64(const struct upb_Message * msg,const upb_MiniTableField * f,int64_t default_val)
```

AST · строки 408–418

```
411 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Int64)
412 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
413 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_8Byte)
415 Объявляет — upb_MessageValue def;
416 Записывает в def.int64_val значение default_val
417 Возвращает upb_Message_GetField(msg, f, def).int64_val
```

<a id="sym-1895188"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 420 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Message_AssertMapIsUntagged)
```

AST · строки 420–430

```
422 Вызывает UPB_UNUSED(msg)
423 Вызывает UPB_PRIVATE(_upb_MiniTableField_CheckIsMap)(field)
424 Ветка препроцессора — #ifndef NDEBUG
425   Объявляет — uintptr_t default_val = 0;
426   Объявляет — uintptr_t tagged;
427   Вызывает _upb_Message_GetNonExtensionField(msg, field, &default_val, &tagged)
428   Вызывает UPB_ASSERT(!upb_TaggedMessagePtr_IsEmpty(tagged))
```

<a id="sym-1895189"></a>

## upb_Message_GetMap

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 432 · function

```
UPB_API_INLINE const struct upb_Map * upb_Message_GetMap(const struct upb_Message * msg,const upb_MiniTableField * f)
```

AST · строки 432–440

```
434 Вызывает UPB_PRIVATE(_upb_MiniTableField_CheckIsMap)(f)
435 Вызывает UPB_PRIVATE(_upb_Message_AssertMapIsUntagged)(msg, f)
436 Объявляет — struct upb_Map* ret;
437 Объявляет — const struct upb_Map* default_val = NULL;
438 Вызывает _upb_Message_GetNonExtensionField(msg, f, &default_val, &ret)
439 Возвращает ret
```

<a id="sym-1895190"></a>

## upb_Message_GetTaggedMessagePtr

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 442 · function

```
UPB_API_INLINE uintptr_t upb_Message_GetTaggedMessagePtr(const struct upb_Message * msg,const upb_MiniTableField * f,struct upb_Message * default_val)
```

AST · строки 442–452

```
445 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Message)
446 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte))
448 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
449 Объявляет — uintptr_t tagged;
450 Вызывает _upb_Message_GetNonExtensionField(msg, f, &default_val, &tagged)
451 Возвращает tagged
```

<a id="sym-1895191"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 457 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Message_SetTaggedMessagePtr)
```

AST · строки 457–465

```
460 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Message)
461 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte))
463 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
464 Вызывает upb_Message_SetBaseField(msg, f, &sub_message)
```

<a id="sym-1895192"></a>

## upb_Message_GetMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 467 · function

```
UPB_API_INLINE const struct upb_Message * upb_Message_GetMessage(const struct upb_Message * msg,const upb_MiniTableField * f)
```

AST · строки 467–471

```
469 Объявляет — uintptr_t tagged = upb_Message_GetTaggedMessagePtr(msg, f, NULL);
470 Возвращает upb_TaggedMessagePtr_GetNonEmptyMessage(tagged)
```

<a id="sym-1895193"></a>

## upb_Message_GetMutableArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 473 · function

```
UPB_API_INLINE upb_Array * upb_Message_GetMutableArray(struct upb_Message * msg,const upb_MiniTableField * f)
```

AST · строки 473–477

```
475 Вызывает UPB_PRIVATE(_upb_MiniTableField_CheckIsArray)(f)
476 Возвращает (upb_Array*)upb_Message_GetArray(msg, f)
```

<a id="sym-1895194"></a>

## upb_Message_GetMutableMap

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 479 · function

```
UPB_API_INLINE struct upb_Map * upb_Message_GetMutableMap(struct upb_Message * msg,const upb_MiniTableField * f)
```

AST · строки 479–482

```
481 Возвращает (struct upb_Map*)upb_Message_GetMap(msg, f)
```

<a id="sym-1895195"></a>

## upb_Message_GetMutableMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 484 · function

```
UPB_API_INLINE struct upb_Message * upb_Message_GetMutableMessage(struct upb_Message * msg,const upb_MiniTableField * f)
```

AST · строки 484–487

```
486 Возвращает (struct upb_Message*)upb_Message_GetMessage(msg, f)
```

<a id="sym-1895196"></a>

## upb_Message_GetOrCreateMutableArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 489 · function

```
UPB_API_INLINE upb_Array * upb_Message_GetOrCreateMutableArray(struct upb_Message * msg,const upb_MiniTableField * f,upb_Arena * arena)
```

AST · строки 489–504

```
491 Вызывает UPB_ASSERT(arena)
492 Вызывает UPB_PRIVATE(_upb_MiniTableField_CheckIsArray)(f)
493 Объявляет — upb_Array* array = upb_Message_GetMutableArray(msg, f);
494 Если (!array)
495   Записывает в array значение UPB_PRIVATE(_upb_Array_New)( arena, 4, UPB_PRIVATE(_upb_MiniTableField_ElemSizeLg2)(f))
498   Вызывает UPB_PRIVATE(_upb_MiniTableField_CheckIsArray)(f)
499   Объявляет — upb_MessageValue val;
500   Записывает в val.array_val значение array
501   Вызывает UPB_PRIVATE(_upb_Message_SetField)(msg, f, val, arena)
503 Возвращает array
```

<a id="sym-1895197"></a>

## _upb_Message_GetOrCreateMutableMap

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 506 · function

```
UPB_INLINE struct upb_Map * _upb_Message_GetOrCreateMutableMap(struct upb_Message * msg,const upb_MiniTableField * field,size_t key_size,size_t val_size,upb_Arena * arena)
```

AST · строки 506–521

```
509 Вызывает UPB_PRIVATE(_upb_MiniTableField_CheckIsMap)(field)
510 Вызывает UPB_PRIVATE(_upb_Message_AssertMapIsUntagged)(msg, field)
511 Объявляет — struct upb_Map* map = NULL;
512 Объявляет — struct upb_Map* default_map_value = NULL;
513 Вызывает _upb_Message_GetNonExtensionField(msg, field, &default_map_value, &map)
514 Если (!map)
515   Записывает в map значение _upb_Map_New(arena, key_size, val_size)
517   Вызывает UPB_PRIVATE(_upb_MiniTableField_CheckIsMap)(field)
518   Вызывает upb_Message_SetBaseField(msg, field, &map)
520 Возвращает map
```

<a id="sym-1895198"></a>

## upb_Message_GetOrCreateMutableMap

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 523 · function

```
UPB_API_INLINE struct upb_Map * upb_Message_GetOrCreateMutableMap(struct upb_Message * msg,const upb_MiniTable * map_entry_mini_table,const upb_MiniTableField * f,upb_Arena * arena)
```

AST · строки 523–535

```
526 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Message)
527 Объявляет — const upb_MiniTableField* map_entry_key_field = &map_entry_mini_table->UPB_ONLYBITS(fields)[0];
529 Объявляет — const upb_MiniTableField* map_entry_value_field = &map_entry_mini_table->UPB_ONLYBITS(fields)[1];
531 Возвращает _upb_Message_GetOrCreateMutableMap( msg, f, _upb_Map_CTypeSize(upb_MiniTableField_CType(map_entry_key_field)), _upb_Map_CTypeSize(upb_MiniTableField_CType(map_entry_value_field)), arena)
```

<a id="sym-1895199"></a>

## upb_Message_GetOrCreateMutableMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 537 · function

```
UPB_API_INLINE struct upb_Message * upb_Message_GetOrCreateMutableMessage(struct upb_Message * msg,const upb_MiniTable * mini_table,const upb_MiniTableField * f,upb_Arena * arena)
```

AST с фрагментами · строки 537–555

```
540 Вызывает UPB_ASSERT(arena)
541 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Message)
542 Вызывает UPB_ASSUME(!upb_MiniTableField_IsExtension(f))
543 Объявляет — struct upb_Message* sub_message = *UPB_PTR_AT(msg, f->UPB_ONLYBITS(offset), struct upb_Message*);
545 Если (!sub_message)
546   Объявляет — const upb_MiniTable* sub_mini_table = upb_MiniTable_SubMessage(mini_table, f);
548   Вызывает UPB_ASSERT(sub_mini_table)
549   Записывает в sub_message значение _upb_Message_New(sub_mini_table, arena)
550   Записывает в *UPB_PTR_AT(msg, f->UPB_ONLYBITS(offset), struct upb_Message*) значение sub_message
552   Вызывает UPB_PRIVATE(_upb_Message_SetPresence)(msg, f)
554 Возвращает sub_message
```

<a id="sym-1895200"></a>

## upb_Message_GetString

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 558 · function

```
UPB_API_INLINE upb_StringView upb_Message_GetString(const struct upb_Message * msg,const upb_MiniTableField * f,upb_StringView default_val)
```

AST · строки 558–568

```
560 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_String || upb_MiniTableField_CType(f) == kUpb_CType_Bytes)
562 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_StringView)
565 Объявляет — upb_MessageValue def;
566 Записывает в def.str_val значение default_val
567 Возвращает upb_Message_GetField(msg, f, def).str_val
```

<a id="sym-1895201"></a>

## upb_Message_GetUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 570 · function

```
UPB_API_INLINE uint32_t upb_Message_GetUInt32(const struct upb_Message * msg,const upb_MiniTableField * f,uint32_t default_val)
```

AST · строки 570–580

```
573 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_UInt32)
574 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
575 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_4Byte)
577 Объявляет — upb_MessageValue def;
578 Записывает в def.uint32_val значение default_val
579 Возвращает upb_Message_GetField(msg, f, def).uint32_val
```

<a id="sym-1895202"></a>

## upb_Message_GetUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 582 · function

```
UPB_API_INLINE uint64_t upb_Message_GetUInt64(const struct upb_Message * msg,const upb_MiniTableField * f,uint64_t default_val)
```

AST · строки 582–592

```
585 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_UInt64)
586 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
587 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_8Byte)
589 Объявляет — upb_MessageValue def;
590 Записывает в def.uint64_val значение default_val
591 Возвращает upb_Message_GetField(msg, f, def).uint64_val
```

<a id="sym-1895203"></a>

## upb_Message_SetBaseFieldBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 596 · function

```
UPB_API_INLINE void upb_Message_SetBaseFieldBool(struct upb_Message * msg,const upb_MiniTableField * f,bool value)
```

AST · строки 596–603

```
599 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Bool)
600 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
601 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_1Byte)
602 Вызывает upb_Message_SetBaseField(msg, f, &value)
```

<a id="sym-1895204"></a>

## upb_Message_SetBaseFieldDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 605 · function

```
UPB_API_INLINE void upb_Message_SetBaseFieldDouble(struct upb_Message * msg,const upb_MiniTableField * f,double value)
```

AST · строки 605–612

```
608 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Double)
609 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
610 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_8Byte)
611 Вызывает upb_Message_SetBaseField(msg, f, &value)
```

<a id="sym-1895205"></a>

## upb_Message_SetBaseFieldFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 614 · function

```
UPB_API_INLINE void upb_Message_SetBaseFieldFloat(struct upb_Message * msg,const upb_MiniTableField * f,float value)
```

AST · строки 614–621

```
617 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Float)
618 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
619 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_4Byte)
620 Вызывает upb_Message_SetBaseField(msg, f, &value)
```

<a id="sym-1895206"></a>

## upb_Message_SetBaseFieldInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 623 · function

```
UPB_API_INLINE void upb_Message_SetBaseFieldInt32(struct upb_Message * msg,const upb_MiniTableField * f,int32_t value)
```

AST · строки 623–631

```
626 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Int32 || upb_MiniTableField_CType(f) == kUpb_CType_Enum)
628 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
629 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_4Byte)
630 Вызывает upb_Message_SetBaseField(msg, f, &value)
```

<a id="sym-1895207"></a>

## upb_Message_SetBaseFieldInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 633 · function

```
UPB_API_INLINE void upb_Message_SetBaseFieldInt64(struct upb_Message * msg,const upb_MiniTableField * f,int64_t value)
```

AST · строки 633–640

```
636 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Int64)
637 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
638 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_8Byte)
639 Вызывает upb_Message_SetBaseField(msg, f, &value)
```

<a id="sym-1895208"></a>

## upb_Message_SetBaseFieldMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 642 · function

```
UPB_API_INLINE void upb_Message_SetBaseFieldMessage(struct upb_Message * msg,const upb_MiniTableField * f,struct upb_Message * value)
```

AST · строки 642–647

```
645 Вызывает UPB_PRIVATE(_upb_Message_SetTaggedMessagePtr) (msg, f, UPB_PRIVATE(_upb_TaggedMessagePtr_Pack)(value, false))
```

<a id="sym-1895209"></a>

## upb_Message_SetBaseFieldString

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 649 · function

```
UPB_API_INLINE void upb_Message_SetBaseFieldString(struct upb_Message * msg,const upb_MiniTableField * f,upb_StringView value)
```

AST · строки 649–658

```
652 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_String || upb_MiniTableField_CType(f) == kUpb_CType_Bytes)
654 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
655 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_StringView)
657 Вызывает upb_Message_SetBaseField(msg, f, &value)
```

<a id="sym-1895210"></a>

## upb_Message_SetBaseFieldUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 660 · function

```
UPB_API_INLINE void upb_Message_SetBaseFieldUInt32(struct upb_Message * msg,const upb_MiniTableField * f,uint32_t value)
```

AST · строки 660–667

```
663 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_UInt32)
664 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
665 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_4Byte)
666 Вызывает upb_Message_SetBaseField(msg, f, &value)
```

<a id="sym-1895211"></a>

## upb_Message_SetBaseFieldUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 669 · function

```
UPB_API_INLINE void upb_Message_SetBaseFieldUInt64(struct upb_Message * msg,const upb_MiniTableField * f,uint64_t value)
```

AST · строки 669–676

```
672 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_UInt64)
673 Вызывает UPB_ASSUME(upb_MiniTableField_IsScalar(f))
674 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_8Byte)
675 Вызывает upb_Message_SetBaseField(msg, f, &value)
```

<a id="sym-1895212"></a>

## upb_Message_SetClosedEnum

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 678 · function

```
UPB_API_INLINE void upb_Message_SetClosedEnum(struct upb_Message * msg,const upb_MiniTable * m,const upb_MiniTableField * f,int32_t value)
```

AST · строки 678–687

```
682 Вызывает UPB_ASSERT(upb_MiniTableField_IsClosedEnum(f))
683 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_4Byte)
684 Вызывает UPB_ASSERT( upb_MiniTableEnum_CheckValue(upb_MiniTable_GetSubEnumTable(m, f), value))
686 Вызывает upb_Message_SetBaseField(msg, f, &value)
```

<a id="sym-1895213"></a>

## upb_Message_SetExtensionBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 691 · function

```
UPB_API_INLINE bool upb_Message_SetExtensionBool(struct upb_Message * msg,const upb_MiniTableExtension * e,bool value,upb_Arena * a)
```

AST · строки 691–698

```
694 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Bool)
695 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_1Byte)
697 Возвращает upb_Message_SetExtension(msg, e, &value, a)
```

<a id="sym-1895214"></a>

## upb_Message_SetExtensionDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 700 · function

```
UPB_API_INLINE bool upb_Message_SetExtensionDouble(struct upb_Message * msg,const upb_MiniTableExtension * e,double value,upb_Arena * a)
```

AST · строки 700–707

```
703 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Double)
704 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_8Byte)
706 Возвращает upb_Message_SetExtension(msg, e, &value, a)
```

<a id="sym-1895215"></a>

## upb_Message_SetExtensionFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 709 · function

```
UPB_API_INLINE bool upb_Message_SetExtensionFloat(struct upb_Message * msg,const upb_MiniTableExtension * e,float value,upb_Arena * a)
```

AST · строки 709–716

```
712 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Float)
713 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_4Byte)
715 Возвращает upb_Message_SetExtension(msg, e, &value, a)
```

<a id="sym-1895216"></a>

## upb_Message_SetExtensionInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 718 · function

```
UPB_API_INLINE bool upb_Message_SetExtensionInt32(struct upb_Message * msg,const upb_MiniTableExtension * e,int32_t value,upb_Arena * a)
```

AST · строки 718–726

```
721 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Int32 || upb_MiniTableExtension_CType(e) == kUpb_CType_Enum)
723 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_4Byte)
725 Возвращает upb_Message_SetExtension(msg, e, &value, a)
```

<a id="sym-1895217"></a>

## upb_Message_SetExtensionInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 728 · function

```
UPB_API_INLINE bool upb_Message_SetExtensionInt64(struct upb_Message * msg,const upb_MiniTableExtension * e,int64_t value,upb_Arena * a)
```

AST · строки 728–735

```
731 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Int64)
732 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_8Byte)
734 Возвращает upb_Message_SetExtension(msg, e, &value, a)
```

<a id="sym-1895218"></a>

## upb_Message_SetExtensionString

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 737 · function

```
UPB_API_INLINE bool upb_Message_SetExtensionString(struct upb_Message * msg,const upb_MiniTableExtension * e,upb_StringView value,upb_Arena * a)
```

AST · строки 737–745

```
740 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_String || upb_MiniTableExtension_CType(e) == kUpb_CType_Bytes)
742 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_StringView)
744 Возвращает upb_Message_SetExtension(msg, e, &value, a)
```

<a id="sym-1895219"></a>

## upb_Message_SetExtensionUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 747 · function

```
UPB_API_INLINE bool upb_Message_SetExtensionUInt32(struct upb_Message * msg,const upb_MiniTableExtension * e,uint32_t value,upb_Arena * a)
```

AST · строки 747–754

```
750 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_UInt32)
751 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_4Byte)
753 Возвращает upb_Message_SetExtension(msg, e, &value, a)
```

<a id="sym-1895220"></a>

## upb_Message_SetExtensionUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 756 · function

```
UPB_API_INLINE bool upb_Message_SetExtensionUInt64(struct upb_Message * msg,const upb_MiniTableExtension * e,uint64_t value,upb_Arena * a)
```

AST · строки 756–763

```
759 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_UInt64)
760 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_8Byte)
762 Возвращает upb_Message_SetExtension(msg, e, &value, a)
```

<a id="sym-1895221"></a>

## upb_Message_SetBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 767 · function

```
UPB_API_INLINE bool upb_Message_SetBool(struct upb_Message * msg,const upb_MiniTableField * f,bool value,upb_Arena * a)
```

AST · строки 767–774

```
770 Возвращает upb_MiniTableField_IsExtension(f) ? upb_Message_SetExtensionBool( msg, (const upb_MiniTableExtension*)f, value, a) : (upb_Message_SetBaseFieldBool(msg, f, value), true)
```

<a id="sym-1895222"></a>

## upb_Message_SetDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 776 · function

```
UPB_API_INLINE bool upb_Message_SetDouble(struct upb_Message * msg,const upb_MiniTableField * f,double value,upb_Arena * a)
```

AST · строки 776–783

```
779 Возвращает upb_MiniTableField_IsExtension(f) ? upb_Message_SetExtensionDouble( msg, (const upb_MiniTableExtension*)f, value, a) : (upb_Message_SetBaseFieldDouble(msg, f, value), true)
```

<a id="sym-1895223"></a>

## upb_Message_SetFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 785 · function

```
UPB_API_INLINE bool upb_Message_SetFloat(struct upb_Message * msg,const upb_MiniTableField * f,float value,upb_Arena * a)
```

AST · строки 785–792

```
788 Возвращает upb_MiniTableField_IsExtension(f) ? upb_Message_SetExtensionFloat( msg, (const upb_MiniTableExtension*)f, value, a) : (upb_Message_SetBaseFieldFloat(msg, f, value), true)
```

<a id="sym-1895224"></a>

## upb_Message_SetInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 794 · function

```
UPB_API_INLINE bool upb_Message_SetInt32(struct upb_Message * msg,const upb_MiniTableField * f,int32_t value,upb_Arena * a)
```

AST · строки 794–801

```
797 Возвращает upb_MiniTableField_IsExtension(f) ? upb_Message_SetExtensionInt32( msg, (const upb_MiniTableExtension*)f, value, a) : (upb_Message_SetBaseFieldInt32(msg, f, value), true)
```

<a id="sym-1895225"></a>

## upb_Message_SetInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 803 · function

```
UPB_API_INLINE bool upb_Message_SetInt64(struct upb_Message * msg,const upb_MiniTableField * f,int64_t value,upb_Arena * a)
```

AST · строки 803–810

```
806 Возвращает upb_MiniTableField_IsExtension(f) ? upb_Message_SetExtensionInt64( msg, (const upb_MiniTableExtension*)f, value, a) : (upb_Message_SetBaseFieldInt64(msg, f, value), true)
```

<a id="sym-1895226"></a>

## upb_Message_SetMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 814 · function

```
UPB_API_INLINE void upb_Message_SetMessage(struct upb_Message * msg,const upb_MiniTableField * f,struct upb_Message * value)
```

AST · строки 814–819

```
817 Вызывает UPB_ASSERT(!upb_MiniTableField_IsExtension(f))
818 Вызывает upb_Message_SetBaseFieldMessage(msg, f, value)
```

<a id="sym-1895227"></a>

## upb_Message_SetString

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 825 · function

```
UPB_API_INLINE bool upb_Message_SetString(struct upb_Message * msg,const upb_MiniTableField * f,upb_StringView value,upb_Arena * a)
```

AST · строки 825–832

```
828 Возвращает upb_MiniTableField_IsExtension(f) ? upb_Message_SetExtensionString( msg, (const upb_MiniTableExtension*)f, value, a) : (upb_Message_SetBaseFieldString(msg, f, value), true)
```

<a id="sym-1895228"></a>

## upb_Message_SetUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 834 · function

```
UPB_API_INLINE bool upb_Message_SetUInt32(struct upb_Message * msg,const upb_MiniTableField * f,uint32_t value,upb_Arena * a)
```

AST · строки 834–841

```
837 Возвращает upb_MiniTableField_IsExtension(f) ? upb_Message_SetExtensionUInt32( msg, (const upb_MiniTableExtension*)f, value, a) : (upb_Message_SetBaseFieldUInt32(msg, f, value), true)
```

<a id="sym-1895229"></a>

## upb_Message_SetUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 843 · function

```
UPB_API_INLINE bool upb_Message_SetUInt64(struct upb_Message * msg,const upb_MiniTableField * f,uint64_t value,upb_Arena * a)
```

AST · строки 843–850

```
846 Возвращает upb_MiniTableField_IsExtension(f) ? upb_Message_SetExtensionUInt64( msg, (const upb_MiniTableExtension*)f, value, a) : (upb_Message_SetBaseFieldUInt64(msg, f, value), true)
```

<a id="sym-1895230"></a>

## upb_Message_Clear

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 852 · function

```
UPB_API_INLINE void upb_Message_Clear(struct upb_Message * msg,const upb_MiniTable * m)
```

AST · строки 852–861

```
854 Вызывает UPB_ASSERT(!upb_Message_IsFrozen(msg))
855 Объявляет — upb_Message_Internal* in = UPB_PRIVATE(_upb_Message_GetInternal)(msg);
856 Вызывает memset(msg, 0, m->UPB_PRIVATE(size))
857 Если (in)
859   Записывает в in->size значение 0
```

<a id="sym-1895231"></a>

## upb_Message_ClearBaseField

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 863 · function

```
UPB_API_INLINE void upb_Message_ClearBaseField(struct upb_Message * msg,const upb_MiniTableField * f)
```

AST · строки 863–876

```
865 Вызывает UPB_ASSERT(!upb_Message_IsFrozen(msg))
866 Если (UPB_PRIVATE(_upb_MiniTableField_HasHasbit)(f))
867   Вызывает UPB_PRIVATE(_upb_Message_ClearHasbit)(msg, f)
868 Иначе
868   Если (upb_MiniTableField_IsInOneof(f))
869     Объявляет — uint32_t* ptr = UPB_PRIVATE(_upb_Message_OneofCasePtr)(msg, f);
870     Если (*ptr != upb_MiniTableField_Number(f))
870       Завершает вызов без значения
871     Записывает в *ptr значение 0
873 Объявляет — const char zeros[16] = {0};
874 Вызывает UPB_PRIVATE(_upb_MiniTableField_DataCopy) (f, UPB_PRIVATE(_upb_Message_MutableDataPtr)(msg, f), zeros)
```

<a id="sym-1895232"></a>

## upb_Message_ClearExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 878 · function

```
UPB_API_INLINE void upb_Message_ClearExtension(struct upb_Message * msg,const upb_MiniTableExtension * e)
```

AST · строки 878–893

```
880 Вызывает UPB_ASSERT(!upb_Message_IsFrozen(msg))
881 Объявляет — upb_Message_Internal* in = UPB_PRIVATE(_upb_Message_GetInternal)(msg);
882 Если (!in)
882   Завершает вызов без значения
883 Цикл — for (size_t i = 0; i < in->size; i++)
884   Объявляет — upb_TaggedAuxPtr tagged_ptr = in->aux_data[i];
885   Если (upb_TaggedAuxPtr_IsExtension(tagged_ptr))
886     Объявляет — const upb_Extension* ext = upb_TaggedAuxPtr_Extension(tagged_ptr);
887     Если (ext->ext == e)
888       Записывает в in->aux_data[i] значение upb_TaggedAuxPtr_Null()
889       Завершает вызов без значения
```

<a id="sym-1895233"></a>

## upb_Message_ClearOneof

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 895 · function

```
UPB_API_INLINE void upb_Message_ClearOneof(struct upb_Message * msg,const upb_MiniTable * m,const upb_MiniTableField * f)
```

AST · строки 895–908

```
898 Вызывает UPB_ASSERT(!upb_Message_IsFrozen(msg))
899 Объявляет — uint32_t field_number = upb_Message_WhichOneofFieldNumber(msg, f);
900 Если (field_number == 0)
902   Завершает вызов без значения
905 Объявляет — const upb_MiniTableField* field = upb_MiniTable_FindFieldByNumber(m, field_number);
907 Вызывает upb_Message_ClearBaseField(msg, field)
```

<a id="sym-1895234"></a>

## upb_Message_ResizeArrayUninitialized

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 910 · function

```
UPB_API_INLINE void * upb_Message_ResizeArrayUninitialized(struct upb_Message * msg,const upb_MiniTableField * f,size_t size,upb_Arena * arena)
```

AST · строки 910–919

```
913 Вызывает UPB_PRIVATE(_upb_MiniTableField_CheckIsArray)(f)
914 Объявляет — upb_Array* arr = upb_Message_GetOrCreateMutableArray(msg, f, arena);
915 Если (!arr || !UPB_PRIVATE(_upb_Array_ResizeUninitialized)(arr, size, arena))
916   Возвращает NULL
918 Возвращает upb_Array_MutableDataPtr(arr)
```

<a id="sym-1895235"></a>

## upb_Message_GetExtensionBool

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 921 · function

```
UPB_API_INLINE bool upb_Message_GetExtensionBool(const struct upb_Message * msg,const upb_MiniTableExtension * e,bool default_val)
```

AST · строки 921–930

```
924 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Bool)
925 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_1Byte)
927 Объявляет — bool ret;
928 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
929 Возвращает ret
```

<a id="sym-1895236"></a>

## upb_Message_GetExtensionDouble

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 932 · function

```
UPB_API_INLINE double upb_Message_GetExtensionDouble(const struct upb_Message * msg,const upb_MiniTableExtension * e,double default_val)
```

AST · строки 932–941

```
935 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Double)
936 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_8Byte)
938 Объявляет — double ret;
939 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
940 Возвращает ret
```

<a id="sym-1895237"></a>

## upb_Message_GetExtensionFloat

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 943 · function

```
UPB_API_INLINE float upb_Message_GetExtensionFloat(const struct upb_Message * msg,const upb_MiniTableExtension * e,float default_val)
```

AST · строки 943–952

```
946 Объявляет — float ret;
947 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Float)
948 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_4Byte)
950 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
951 Возвращает ret
```

<a id="sym-1895238"></a>

## upb_Message_GetExtensionInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 954 · function

```
UPB_API_INLINE int32_t upb_Message_GetExtensionInt32(const struct upb_Message * msg,const upb_MiniTableExtension * e,int32_t default_val)
```

AST · строки 954–964

```
957 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Int32 || upb_MiniTableExtension_CType(e) == kUpb_CType_Enum)
959 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_4Byte)
961 Объявляет — int32_t ret;
962 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
963 Возвращает ret
```

<a id="sym-1895239"></a>

## upb_Message_GetExtensionInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 966 · function

```
UPB_API_INLINE int64_t upb_Message_GetExtensionInt64(const struct upb_Message * msg,const upb_MiniTableExtension * e,int64_t default_val)
```

AST · строки 966–975

```
969 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Int64)
970 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_8Byte)
972 Объявляет — int64_t ret;
973 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
974 Возвращает ret
```

<a id="sym-1895240"></a>

## upb_Message_GetExtensionUInt32

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 977 · function

```
UPB_API_INLINE uint32_t upb_Message_GetExtensionUInt32(const struct upb_Message * msg,const upb_MiniTableExtension * e,uint32_t default_val)
```

AST · строки 977–986

```
980 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_UInt32)
981 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_4Byte)
983 Объявляет — uint32_t ret;
984 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
985 Возвращает ret
```

<a id="sym-1895241"></a>

## upb_Message_GetExtensionUInt64

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 988 · function

```
UPB_API_INLINE uint64_t upb_Message_GetExtensionUInt64(const struct upb_Message * msg,const upb_MiniTableExtension * e,uint64_t default_val)
```

AST · строки 988–997

```
991 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_UInt64)
992 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_8Byte)
994 Объявляет — uint64_t ret;
995 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
996 Возвращает ret
```

<a id="sym-1895242"></a>

## upb_Message_GetExtensionString

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 999 · function

```
UPB_API_INLINE upb_StringView upb_Message_GetExtensionString(const struct upb_Message * msg,const upb_MiniTableExtension * e,upb_StringView default_val)
```

AST · строки 999–1009

```
1002 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_String || upb_MiniTableExtension_CType(e) == kUpb_CType_Bytes)
1004 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == kUpb_FieldRep_StringView)
1006 Объявляет — upb_StringView ret;
1007 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
1008 Возвращает ret
```

<a id="sym-1895243"></a>

## upb_Message_GetExtensionMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 1011 · function

```
UPB_API_INLINE struct upb_Message * upb_Message_GetExtensionMessage(const struct upb_Message * msg,const upb_MiniTableExtension * e,struct upb_Message * default_val)
```

AST · строки 1011–1020

```
1014 Вызывает UPB_ASSUME(upb_MiniTableExtension_CType(e) == kUpb_CType_Message)
1015 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableExtension_GetRep)(e) == UPB_SIZE(kUpb_FieldRep_4Byte, kUpb_FieldRep_8Byte))
1017 Объявляет — struct upb_Message* ret;
1018 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
1019 Возвращает ret
```

<a id="sym-1895244"></a>

## upb_Message_GetExtensionArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 1023 · function

```
UPB_API_INLINE const upb_Array * upb_Message_GetExtensionArray(const struct upb_Message * msg,const upb_MiniTableExtension * e)
```

AST · строки 1023–1033

```
1025 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(&e->UPB_PRIVATE(field)) == kUpb_FieldRep_NativePointer)
1027 Вызывает UPB_ASSUME(upb_MiniTableField_IsArray(&e->UPB_PRIVATE(field)))
1028 Вызывает UPB_ASSUME(e->UPB_PRIVATE(field).presence == 0)
1029 Объявляет — upb_Array* ret;
1030 Объявляет — const upb_Array* default_val = NULL;
1031 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
1032 Возвращает ret
```

<a id="sym-1895245"></a>

## upb_Message_GetExtensionMutableArray

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/accessors.h, строка 1035 · function

```
UPB_API_INLINE upb_Array * upb_Message_GetExtensionMutableArray(struct upb_Message * msg,const upb_MiniTableExtension * e)
```

AST · строки 1035–1046

```
1037 Вызывает UPB_ASSERT(!upb_Message_IsFrozen(msg))
1038 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(&e->UPB_PRIVATE(field)) == kUpb_FieldRep_NativePointer)
1040 Вызывает UPB_ASSUME(upb_MiniTableField_IsArray(&e->UPB_PRIVATE(field)))
1041 Вызывает UPB_ASSUME(e->UPB_PRIVATE(field).presence == 0)
1042 Объявляет — upb_Array* ret;
1043 Объявляет — upb_Array* default_val = NULL;
1044 Вызывает _upb_Message_GetExtensionField(msg, e, &default_val, &ret)
1045 Возвращает ret
```

<a id="sym-1895246"></a>

## upb_Array::UPB_ONLYBITS

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 38 · prototype

```
uintptr_t upb_Array::UPB_ONLYBITS(data)
```

Комментарий исходника

```
This is a tagged pointer. Bits #0 and #1 encode the elem size as follows:
0 maps to elem size 1
1 maps to elem size 4
2 maps to elem size 8
3 maps to elem size 16

Bit #2 contains the frozen/immutable flag.
```

<a id="sym-1895247"></a>

## upb_Array::UPB_ONLYBITS

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 40 · prototype

```
size_t upb_Array::UPB_ONLYBITS(size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895248"></a>

## upb_Array::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 41 · prototype

```
size_t upb_Array::UPB_PRIVATE(capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895249"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 44 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Array_ShallowFreeze)
```

AST · строки 44–46

```
45 Обновляет arr->UPB_ONLYBITS(data) операцией |= с _UPB_ARRAY_MASK_IMM
```

<a id="sym-1895250"></a>

## upb_Array_IsFrozen

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 48 · function

```
UPB_API_INLINE bool upb_Array_IsFrozen(const struct upb_Array * arr)
```

AST · строки 48–50

```
49 Возвращает (arr->UPB_ONLYBITS(data) & _UPB_ARRAY_MASK_IMM) != 0
```

<a id="sym-1895251"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 52 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Array_SetTaggedPtr)
```

AST · строки 52–58

```
54 Вызывает UPB_ASSERT(lg2 != 1)
55 Вызывает UPB_ASSERT(lg2 <= 4)
56 Объявляет — const size_t bits = lg2 - (lg2 != 0);
57 Записывает в array->UPB_ONLYBITS(data) значение (uintptr_t)data | bits
```

<a id="sym-1895252"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 61 · function

```
UPB_INLINE size_t UPB_PRIVATE(_upb_Array_ElemSizeLg2)
```

AST · строки 61–65

```
62 Объявляет — const size_t bits = array->UPB_ONLYBITS(data) & _UPB_ARRAY_MASK_LG2;
63 Объявляет — const size_t lg2 = bits + (bits != 0);
64 Возвращает lg2
```

<a id="sym-1895253"></a>

## upb_Array_DataPtr

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 67 · function

```
UPB_API_INLINE const void * upb_Array_DataPtr(const struct upb_Array * array)
```

AST · строки 67–70

```
68 Вызывает UPB_PRIVATE(_upb_Array_ElemSizeLg2)(array)
69 Возвращает (void*)(array->UPB_ONLYBITS(data) & ~(uintptr_t)_UPB_ARRAY_MASK_ALL)
```

<a id="sym-1895254"></a>

## upb_Array_MutableDataPtr

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 72 · function

```
UPB_API_INLINE void * upb_Array_MutableDataPtr(struct upb_Array * array)
```

AST · строки 72–74

```
73 Возвращает (void*)upb_Array_DataPtr(array)
```

<a id="sym-1895255"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 76 · function

```
UPB_INLINE struct upb_Array * UPB_PRIVATE(_upb_Array_New)
```

AST · строки 76–91

```
79 Вызывает UPB_ASSERT(elem_size_lg2 != 1)
80 Вызывает UPB_ASSERT(elem_size_lg2 <= 4)
81 Объявляет — const size_t array_size = UPB_ALIGN_UP(sizeof(struct upb_Array), UPB_MALLOC_ALIGN);
83 Объявляет — const size_t bytes = array_size + (init_capacity << elem_size_lg2);
84 Объявляет — struct upb_Array* array = (struct upb_Array*)upb_Arena_Malloc(arena, bytes);
85 Если (!array)
85   Возвращает NULL
86 Объявляет — UPB_PRIVATE(_upb_Array_SetTaggedPtr) (array, UPB_PTR_AT(array, array_size, void), elem_size_lg2);
88 Записывает в array->UPB_ONLYBITS(size) значение 0
89 Записывает в array->UPB_PRIVATE(capacity) значение init_capacity
90 Возвращает array
```

<a id="sym-1895256"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 94 · prototype

```
bool UPB_PRIVATE(_upb_Array_Realloc)
```

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

Комментарий исходника

```
Resizes the capacity of the array to be at least min_size.
```

<a id="sym-1895257"></a>

## upb_Array_Reserve

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 97 · function

```
UPB_API_INLINE bool upb_Array_Reserve(struct upb_Array * array,size_t size,upb_Arena * arena)
```

AST · строки 97–103

```
99 Вызывает UPB_ASSERT(!upb_Array_IsFrozen(array))
100 Если (array->UPB_PRIVATE(capacity) < size)
101   Возвращает UPB_PRIVATE(_upb_Array_Realloc)(array, size, arena)
102 Возвращает true
```

<a id="sym-1895258"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 106 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_Array_ResizeUninitialized)
```

AST · строки 106–114

```
108 Вызывает UPB_ASSERT(!upb_Array_IsFrozen(array))
109 Вызывает UPB_ASSERT(size <= array->UPB_ONLYBITS(size) || arena)
111 Если (!upb_Array_Reserve(array, size, arena))
111   Возвращает false
112 Записывает в array->UPB_ONLYBITS(size) значение size
113 Возвращает true
```

<a id="sym-1895259"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 119 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Array_Set)
```

AST · строки 119–127

```
122 Вызывает UPB_ASSERT(!upb_Array_IsFrozen(array))
123 Вызывает UPB_ASSERT(i < array->UPB_ONLYBITS(size))
124 Вызывает UPB_ASSERT(elem_size == 1U << UPB_PRIVATE(_upb_Array_ElemSizeLg2)(array))
125 Объявляет — char* arr_data = (char*)upb_Array_MutableDataPtr(array);
126 Вызывает memcpy(arr_data + (i * elem_size), data, elem_size)
```

<a id="sym-1895260"></a>

## upb_Array_Size

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/array.h, строка 129 · function

```
UPB_API_INLINE size_t upb_Array_Size(const struct upb_Array * arr)
```

Возвращает результат arr->UPB_ONLYBITS с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает arr->UPB_ONLYBITS(size)
```

<a id="sym-1895261"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/compare_unknown.h, строка 40 · prototype

```
upb_UnknownCompareResult UPB_PRIVATE(_upb_Message_UnknownFieldsAreEqual)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

<a id="sym-1895262"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/extension.h, строка 44 · prototype

```
upb_Extension * UPB_PRIVATE(_upb_Message_GetOrCreateExtension)
```

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

Комментарий исходника

```
Adds the given extension data to the given message.
|ext| is copied into the message instance.
This logically replaces any previously-added extension with this number.
```

<a id="sym-1895263"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/extension.h, строка 50 · prototype

```
const upb_Extension * UPB_PRIVATE(_upb_Message_Getext)
```

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

Комментарий исходника

```
Returns an extension for a message with a given mini table,
or NULL if no extension exists with this mini table.
```

<a id="sym-1895264"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/extension.h, строка 53 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_Extension_IsEmpty)
```

AST · строки 53–64

```
54 Выбор ветви — switch ( UPB_PRIVATE(_upb_MiniTableField_Mode)(&ext->ext->UPB_PRIVATE(field)))
56   Ветка kUpb_FieldMode_Scalar
57     Возвращает false
58   Ветка kUpb_FieldMode_Array
59     Возвращает upb_Array_Size(ext->data.array_val) == 0
60   Ветка kUpb_FieldMode_Map
61     Возвращает _upb_Map_Size(ext->data.map_val) == 0
63 Вызывает UPB_UNREACHABLE()
```

<a id="sym-1895265"></a>

## upb_Message_ReplaceUnknownWithExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/extension.h, строка 67 · prototype

```
void upb_Message_ReplaceUnknownWithExtension(struct upb_Message * msg,uintptr_t iter,const upb_Extension * ext)
```

Комментарий исходника

```
Replaces the unknown field at iter with the provided extension.
```

<a id="sym-1895266"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/iterator.h, строка 23 · prototype

```
bool UPB_PRIVATE(_upb_Message_NextBaseField)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

<a id="sym-1895267"></a>

## upb_Map::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 35 · prototype

```
bool upb_Map::UPB_PRIVATE(is_frozen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895268"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 44 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Map_ShallowFreeze)
```

AST · строки 44–46

```
45 Записывает в map->UPB_PRIVATE(is_frozen) значение true
```

<a id="sym-1895269"></a>

## upb_Map_IsFrozen

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 48 · function

```
UPB_API_INLINE bool upb_Map_IsFrozen(const struct upb_Map * map)
```

Возвращает результат map->UPB_PRIVATE с аргументами is_frozen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает map->UPB_PRIVATE(is_frozen)
```

<a id="sym-1895270"></a>

## _upb_map_tokey

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 60 · function

```
UPB_INLINE upb_StringView _upb_map_tokey(const void * key,size_t size)
```

AST · строки 60–66

```
61 Если (size == UPB_MAPTYPE_STRING)
62   Возвращает *(upb_StringView*)key
63 Иначе
64   Возвращает upb_StringView_FromDataAndSize((const char*)key, size)
```

<a id="sym-1895271"></a>

## _upb_map_fromkey

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 68 · function

```
UPB_INLINE void _upb_map_fromkey(upb_StringView key,void * out,size_t size)
```

AST · строки 68–74

```
69 Если (size == UPB_MAPTYPE_STRING)
70   Вызывает memcpy(out, &key, sizeof(key))
71 Иначе
72   Вызывает memcpy(out, key.data, size)
```

<a id="sym-1895272"></a>

## _upb_map_tovalue

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 76 · function

```
UPB_INLINE bool _upb_map_tovalue(const void * val,size_t size,upb_value * msgval,upb_Arena * a)
```

AST · строки 76–87

```
78 Если (size == UPB_MAPTYPE_STRING)
79   Объявляет — upb_StringView* strp = (upb_StringView*)upb_Arena_Malloc(a, sizeof(*strp));
80   Если (!strp)
80     Возвращает false
81   Записывает в *strp значение *(upb_StringView*)val
82   Записывает в *msgval значение upb_value_ptr(strp)
83 Иначе
84   Вызывает memcpy(msgval, val, size)
86 Возвращает true
```

<a id="sym-1895273"></a>

## _upb_map_fromvalue

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 89 · function

```
UPB_INLINE void _upb_map_fromvalue(upb_value val,void * out,size_t size)
```

AST · строки 89–96

```
90 Если (size == UPB_MAPTYPE_STRING)
91   Объявляет — const upb_StringView* strp = (const upb_StringView*)upb_value_getptr(val);
92   Вызывает memcpy(out, strp, sizeof(upb_StringView))
93 Иначе
94   Вызывает memcpy(out, &val, size)
```

<a id="sym-1895274"></a>

## _upb_map_next

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 98 · function

```
UPB_INLINE bool _upb_map_next(const struct upb_Map * map,size_t * iter)
```

AST · строки 98–105

```
99 Объявляет — upb_strtable_iter it;
100 Записывает в it.t значение &map->table
101 Записывает в it.index значение *iter
102 Вызывает upb_strtable_next(&it)
103 Записывает в *iter значение it.index
104 Возвращает !upb_strtable_done(&it)
```

<a id="sym-1895275"></a>

## _upb_Map_Clear

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 107 · function

```
UPB_INLINE void _upb_Map_Clear(struct upb_Map * map)
```

AST · строки 107–111

```
108 Вызывает UPB_ASSERT(!upb_Map_IsFrozen(map))
110 Вызывает upb_strtable_clear(&map->table)
```

<a id="sym-1895276"></a>

## _upb_Map_Delete

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 113 · function

```
UPB_INLINE bool _upb_Map_Delete(struct upb_Map * map,const void * key,size_t key_size,upb_value * val)
```

AST · строки 113–119

```
115 Вызывает UPB_ASSERT(!upb_Map_IsFrozen(map))
117 Объявляет — upb_StringView k = _upb_map_tokey(key, key_size);
118 Возвращает upb_strtable_remove2(&map->table, k.data, k.size, val)
```

<a id="sym-1895277"></a>

## _upb_Map_Get

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 121 · function

```
UPB_INLINE bool _upb_Map_Get(const struct upb_Map * map,const void * key,size_t key_size,void * val,size_t val_size)
```

AST · строки 121–130

```
123 Объявляет — upb_value tabval;
124 Объявляет — upb_StringView k = _upb_map_tokey(key, key_size);
125 Объявляет — bool ret = upb_strtable_lookup2(&map->table, k.data, k.size, &tabval);
126 Если (ret && val)
127   Вызывает _upb_map_fromvalue(tabval, val, val_size)
129 Возвращает ret
```

<a id="sym-1895278"></a>

## _upb_Map_Insert

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 132 · function

```
UPB_INLINE upb_MapInsertStatus _upb_Map_Insert(struct upb_Map * map,const void * key,size_t key_size,void * val,size_t val_size,upb_Arena * a)
```

AST · строки 132–152

```
136 Вызывает UPB_ASSERT(!upb_Map_IsFrozen(map))
138 Объявляет — upb_StringView strkey = _upb_map_tokey(key, key_size);
139 Объявляет — upb_value tabval = {0};
140 Если (!_upb_map_tovalue(val, val_size, &tabval, a))
141   Возвращает kUpb_MapInsertStatus_OutOfMemory
145 Объявляет — bool removed = upb_strtable_remove2(&map->table, strkey.data, strkey.size, NULL);
147 Если (!upb_strtable_insert(&map->table, strkey.data, strkey.size, tabval, a))
148   Возвращает kUpb_MapInsertStatus_OutOfMemory
150 Возвращает removed ? kUpb_MapInsertStatus_Replaced : kUpb_MapInsertStatus_Inserted
```

<a id="sym-1895279"></a>

## _upb_Map_Size

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 154 · function

```
UPB_INLINE size_t _upb_Map_Size(const struct upb_Map * map)
```

AST · строки 154–156

```
155 Возвращает map->table.t.count
```

<a id="sym-1895280"></a>

## _upb_Map_CTypeSize

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 161 · function

```
UPB_INLINE size_t _upb_Map_CTypeSize(upb_CType ctype)
```

Возвращает результат индексирования _upb_Map_CTypeSizeTable значением ctype. Проверка допустимости индекса внутри оператора [] зависит от типа _upb_Map_CTypeSizeTable.

AST · строки 161–163

```
162 Возвращает _upb_Map_CTypeSizeTable[ctype]
```

<a id="sym-1895281"></a>

## _upb_Map_New

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map.h, строка 166 · prototype

```
struct:upb_Map * _upb_Map_New(upb_Arena * a,size_t key_size,size_t value_size)
```

Комментарий исходника

```
Creates a new map on the given arena with this key/value type.
```

<a id="sym-1895282"></a>

## _upb_mapsorter_init

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map_sorter.h, строка 46 · function

```
UPB_INLINE void _upb_mapsorter_init(_upb_mapsorter * s)
```

AST · строки 46–50

```
47 Записывает в s->entries значение NULL
48 Записывает в s->size значение 0
49 Записывает в s->cap значение 0
```

<a id="sym-1895283"></a>

## _upb_mapsorter_destroy

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map_sorter.h, строка 52 · function

```
UPB_INLINE void _upb_mapsorter_destroy(_upb_mapsorter * s)
```

AST · строки 52–54

```
53 Если (s->entries)
53   Вызывает upb_gfree(s->entries)
```

<a id="sym-1895284"></a>

## _upb_sortedmap_next

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map_sorter.h, строка 56 · function

```
UPB_INLINE bool _upb_sortedmap_next(_upb_mapsorter * s,const struct upb_Map * map,_upb_sortedmap * sorted,upb_MapEntry * ent)
```

AST · строки 56–66

```
59 Если (sorted->pos == sorted->end)
59   Возвращает false
60 Объявляет — const upb_tabent* tabent = (const upb_tabent*)s->entries[sorted->pos++];
61 Объявляет — upb_StringView key = upb_tabstrview(tabent->key);
62 Вызывает _upb_map_fromkey(key, &ent->k, map->key_size)
63 Объявляет — upb_value val = {tabent->val.val};
64 Вызывает _upb_map_fromvalue(val, &ent->v, map->val_size)
65 Возвращает true
```

<a id="sym-1895285"></a>

## _upb_sortedmap_nextext

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map_sorter.h, строка 68 · function

```
UPB_INLINE bool _upb_sortedmap_nextext(_upb_mapsorter * s,_upb_sortedmap * sorted,const upb_Extension ** ext)
```

AST · строки 68–74

```
71 Если (sorted->pos == sorted->end)
71   Возвращает false
72 Записывает в *ext значение (const upb_Extension*)s->entries[sorted->pos++]
73 Возвращает true
```

<a id="sym-1895286"></a>

## _upb_mapsorter_popmap

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map_sorter.h, строка 76 · function

```
UPB_INLINE void _upb_mapsorter_popmap(_upb_mapsorter * s,_upb_sortedmap * sorted)
```

Выполняет присваивание s->size из sorted->start. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в s->size значение sorted->start
```

<a id="sym-1895287"></a>

## _upb_mapsorter_pushmap

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map_sorter.h, строка 81 · prototype

```
bool _upb_mapsorter_pushmap(_upb_mapsorter * s,upb_FieldType key_type,const struct upb_Map * map,_upb_sortedmap * sorted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895288"></a>

## _upb_mapsorter_pushexts

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/map_sorter.h, строка 84 · prototype

```
bool _upb_mapsorter_pushexts(_upb_mapsorter * s,const upb_Message_Internal * in,_upb_sortedmap * sorted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895289"></a>

## upb_TaggedAuxPtr_IsNull

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 47 · function

```
UPB_INLINE bool upb_TaggedAuxPtr_IsNull(upb_TaggedAuxPtr ptr)
```

Результат определяет оператор == для левого операнда ptr.ptr и правого операнда 0.

AST · строки 47–49

```
48 Возвращает ptr.ptr == 0
```

<a id="sym-1895290"></a>

## upb_TaggedAuxPtr_IsExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 51 · function

```
UPB_INLINE bool upb_TaggedAuxPtr_IsExtension(upb_TaggedAuxPtr ptr)
```

AST · строки 51–53

```
52 Возвращает ptr.ptr & 1
```

<a id="sym-1895291"></a>

## upb_TaggedAuxPtr_IsUnknown

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 55 · function

```
UPB_INLINE bool upb_TaggedAuxPtr_IsUnknown(upb_TaggedAuxPtr ptr)
```

AST · строки 55–57

```
56 Возвращает (ptr.ptr != 0) && ((ptr.ptr & 1) == 0)
```

<a id="sym-1895292"></a>

## upb_TaggedAuxPtr_Extension

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 59 · function

```
UPB_INLINE upb_Extension * upb_TaggedAuxPtr_Extension(upb_TaggedAuxPtr ptr)
```

Границы Ctags · строки 59–62

```
60 Вызывает UPB_ASSERT(upb_TaggedAuxPtr_IsExtension(ptr))
61 Возвращает (upb_Extension*)(ptr.ptr & ~1ULL)
```

<a id="sym-1895293"></a>

## upb_TaggedAuxPtr_UnknownData

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 64 · function

```
UPB_INLINE upb_StringView * upb_TaggedAuxPtr_UnknownData(upb_TaggedAuxPtr ptr)
```

Границы Ctags · строки 64–67

```
65 Вызывает UPB_ASSERT(!upb_TaggedAuxPtr_IsExtension(ptr))
66 Возвращает (upb_StringView*)(ptr.ptr)
```

<a id="sym-1895294"></a>

## upb_TaggedAuxPtr_Null

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 69 · function

```
UPB_INLINE upb_TaggedAuxPtr upb_TaggedAuxPtr_Null(void)
```

AST · строки 69–73

```
70 Объявляет — upb_TaggedAuxPtr ptr;
71 Записывает в ptr.ptr значение 0
72 Возвращает ptr
```

<a id="sym-1895295"></a>

## upb_TaggedAuxPtr_MakeExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 76 · function

```
UPB_INLINE upb_TaggedAuxPtr upb_TaggedAuxPtr_MakeExtension(const upb_Extension * e)
```

AST · строки 76–80

```
77 Объявляет — upb_TaggedAuxPtr ptr;
78 Записывает в ptr.ptr значение (uintptr_t)e | 1
79 Возвращает ptr
```

<a id="sym-1895296"></a>

## upb_TaggedAuxPtr_MakeUnknownData

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 83 · function

```
UPB_INLINE upb_TaggedAuxPtr upb_TaggedAuxPtr_MakeUnknownData(const upb_StringView * sv)
```

AST · строки 83–87

```
84 Объявляет — upb_TaggedAuxPtr ptr;
85 Записывает в ptr.ptr значение (uintptr_t)sv
86 Возвращает ptr
```

<a id="sym-1895297"></a>

## upb_Message_LogNewMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 98 · prototype

```
UPB_API void upb_Message_LogNewMessage(const upb_MiniTable * m,const upb_Arena * arena)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 108](symbols-1896.md#sym-1895299)

<a id="sym-1895298"></a>

## upb_Message_SetNewMessageTraceHandler

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 100 · prototype

```
UPB_API void upb_Message_SetNewMessageTraceHandler(void (* handler)(const upb_MiniTable *,const upb_Arena *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1895299"></a>

## _upb_Message_New

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 105 · function

```
UPB_INLINE struct upb_Message * _upb_Message_New(const upb_MiniTable * m,upb_Arena * a)
```

AST · строки 105–116

```
107 Ветка препроцессора — #ifdef UPB_TRACING_ENABLED
108   Вызывает upb_Message_LogNewMessage(m, a)
111 Объявляет — const int size = m->UPB_PRIVATE(size);
112 Объявляет — struct upb_Message* msg = (struct upb_Message*)upb_Arena_Malloc(a, size);
113 Если (UPB_UNLIKELY(!msg))
113   Возвращает NULL
114 Вызывает memset(msg, 0, size)
115 Возвращает msg
```

<a id="sym-1895300"></a>

## _upb_Message_DiscardUnknown_shallow

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 119 · prototype

```
void _upb_Message_DiscardUnknown_shallow(struct upb_Message * msg)
```

Комментарий исходника

```
Discards the unknown fields for this message only.
```

<a id="sym-1895301"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 125 · prototype

```
bool UPB_PRIVATE(_upb_Message_AddUnknown)
```

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

Комментарий исходника

```
Adds unknown data (serialized protobuf data) to the given message. The data
must represent one or more complete and well formed proto fields.
If alias is set, will keep a view to the provided data; otherwise a copy is
made.
```

<a id="sym-1895302"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 133 · prototype

```
bool UPB_PRIVATE(_upb_Message_AddUnknownV)
```

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

Комментарий исходника

```
Adds unknown data (serialized protobuf data) to the given message.
The data is copied into the message instance. Data when concatenated together
must represent one or more complete and well formed proto fields, but the
individual spans may point only to partial fields.
```

<a id="sym-1895303"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 139 · prototype

```
bool UPB_PRIVATE(_upb_Message_ReserveSlot)
```

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

Комментарий исходника

```
Ensures at least one slot is available in the aux_data of this message.
Returns false if a reallocation is needed to satisfy the request, and fails.
```

<a id="sym-1895304"></a>

## upb_Message_NextUnknown

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 145 · function

```
UPB_INLINE bool upb_Message_NextUnknown(const struct upb_Message * msg,upb_StringView * data,uintptr_t * iter)
```

AST · строки 145–163

```
147 Объявляет — const upb_Message_Internal* in = UPB_PRIVATE(_upb_Message_GetInternal)(msg);
148 Объявляет — size_t i = *iter;
149 Если (in)
150   Цикл с условием — while (i < in->size)
151     Объявляет — upb_TaggedAuxPtr tagged_ptr = in->aux_data[i++];
152     Если (upb_TaggedAuxPtr_IsUnknown(tagged_ptr))
153       Записывает в *data значение *upb_TaggedAuxPtr_UnknownData(tagged_ptr)
154       Записывает в *iter значение i
155       Возвращает true
159 Записывает в data->size значение 0
160 Записывает в data->data значение NULL
161 Записывает в *iter значение i
162 Возвращает false
```

<a id="sym-1895305"></a>

## upb_Message_HasUnknown

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 165 · function

```
UPB_INLINE bool upb_Message_HasUnknown(const struct upb_Message * msg)
```

AST · строки 165–169

```
166 Объявляет — upb_StringView data;
167 Объявляет — uintptr_t iter = kUpb_Message_UnknownBegin;
168 Возвращает upb_Message_NextUnknown(msg, &data, &iter)
```

<a id="sym-1895306"></a>

## upb_Message_NextExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 171 · function

```
UPB_INLINE bool upb_Message_NextExtension(const struct upb_Message * msg,const upb_MiniTableExtension ** out_e,upb_MessageValue * out_v,uintptr_t * iter)
```

AST · строки 171–196

```
175 Объявляет — const upb_Message_Internal* in = UPB_PRIVATE(_upb_Message_GetInternal)(msg);
176 Объявляет — uintptr_t i = *iter;
177 Если (in)
178   Цикл с условием — while (i < in->size)
179     Объявляет — upb_TaggedAuxPtr tagged_ptr = in->aux_data[i++];
180     Если (upb_TaggedAuxPtr_IsExtension(tagged_ptr))
181       Объявляет — const upb_Extension* ext = upb_TaggedAuxPtr_Extension(tagged_ptr);
184       Если (UPB_PRIVATE(_upb_Extension_IsEmpty)(ext))
184         Переходит к следующей итерации — continue;
186       Записывает в *out_e значение ext->ext
187       Записывает в *out_v значение ext->data
188       Записывает в *iter значение i
189       Возвращает true
193 Записывает в *iter значение i
195 Возвращает false
```

<a id="sym-1895307"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/message.h, строка 198 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_Message_NextExtensionReverse)
```

AST · строки 198–223

```
201 Объявляет — upb_Message_Internal* in = UPB_PRIVATE(_upb_Message_GetInternal)(msg);
202 Если (!in)
202   Возвращает false
203 Объявляет — uintptr_t i = *iter;
204 Объявляет — uint32_t size = in->size;
205 Цикл с условием — while (i < size)
206   Объявляет — upb_TaggedAuxPtr tagged_ptr = in->aux_data[size - 1 - i];
207   Операция — i++
208   Если (!upb_TaggedAuxPtr_IsExtension(tagged_ptr))
209     Переходит к следующей итерации — continue;
211   Объявляет — const upb_Extension* ext = upb_TaggedAuxPtr_Extension(tagged_ptr);
214   Если (UPB_PRIVATE(_upb_Extension_IsEmpty)(ext))
214     Переходит к следующей итерации — continue;
216   Записывает в *out_e значение ext->ext
217   Записывает в *out_v значение ext->data
218   Записывает в *iter значение i
219   Возвращает true
221 Записывает в *iter значение i
222 Возвращает false
```

<a id="sym-1895308"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/tagged_ptr.h, строка 24 · function

```
UPB_INLINE uintptr_t UPB_PRIVATE(_upb_TaggedMessagePtr_Pack)
```

AST · строки 24–27

```
25 Вызывает UPB_ASSERT(((uintptr_t)ptr & 1) == 0)
26 Возвращает (uintptr_t)ptr | (empty ? 1 : 0)
```

<a id="sym-1895309"></a>

## upb_TaggedMessagePtr_IsEmpty

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/tagged_ptr.h, строка 29 · function

```
UPB_API_INLINE bool upb_TaggedMessagePtr_IsEmpty(uintptr_t ptr)
```

AST · строки 29–31

```
30 Возвращает ptr & 1
```

<a id="sym-1895310"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/tagged_ptr.h, строка 33 · function

```
UPB_INLINE struct upb_Message * UPB_PRIVATE(_upb_TaggedMessagePtr_GetMessage)
```

AST · строки 33–36

```
35 Возвращает (struct upb_Message*)(ptr & ~(uintptr_t)1)
```

<a id="sym-1895311"></a>

## upb_TaggedMessagePtr_GetNonEmptyMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/tagged_ptr.h, строка 38 · function

```
UPB_API_INLINE struct upb_Message * upb_TaggedMessagePtr_GetNonEmptyMessage(uintptr_t ptr)
```

AST · строки 38–42

```
40 Вызывает UPB_ASSERT(!upb_TaggedMessagePtr_IsEmpty(ptr))
41 Возвращает UPB_PRIVATE(_upb_TaggedMessagePtr_GetMessage)(ptr)
```

<a id="sym-1895312"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/tagged_ptr.h, строка 44 · function

```
UPB_INLINE struct upb_Message * UPB_PRIVATE(_upb_TaggedMessagePtr_GetEmptyMessage)
```

AST · строки 44–48

```
46 Вызывает UPB_ASSERT(upb_TaggedMessagePtr_IsEmpty(ptr))
47 Возвращает UPB_PRIVATE(_upb_TaggedMessagePtr_GetMessage)(ptr)
```

<a id="sym-1895313"></a>

## upb_Message::__anon665303e3010a::UPB_OPAQUE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/types.h, строка 20 · prototype

```
uintptr_t upb_Message::__anon665303e3010a::UPB_OPAQUE(internal)
```

[Одноимённые определения макроса](macros.md#macro-2005)

<a id="sym-1895314"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/types.h, строка 29 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Message_ShallowFreeze)
```

AST · строки 29–32

```
31 Обновляет msg->UPB_OPAQUE(internal) операцией |= с 1ULL
```

<a id="sym-1895315"></a>

## upb_Message_IsFrozen

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/types.h, строка 34 · function

```
UPB_API_INLINE bool upb_Message_IsFrozen(const struct upb_Message * msg)
```

AST · строки 34–36

```
35 Возвращает (msg->UPB_OPAQUE(internal) & 1ULL) != 0
```

<a id="sym-1895316"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/types.h, строка 38 · function

```
UPB_INLINE struct upb_Message_Internal * UPB_PRIVATE(_upb_Message_GetInternal)
```

AST · строки 38–42

```
40 Объявляет — const uintptr_t tmp = msg->UPB_OPAQUE(internal) & ~1ULL;
41 Возвращает (struct upb_Message_Internal*)tmp
```

<a id="sym-1895317"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/internal/types.h, строка 44 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_Message_SetInternal)
```

AST · строки 44–48

```
46 Вызывает UPB_ASSERT(!upb_Message_IsFrozen(msg))
47 Записывает в msg->UPB_OPAQUE(internal) значение (uintptr_t)internal
```

<a id="sym-1895318"></a>

## upb_Map_New

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 30 · prototype

```
UPB_API upb_Map * upb_Map_New(upb_Arena * a,upb_CType key_type,upb_CType value_type)
```

Комментарий исходника

```
Creates a new map on the given arena with the given key/value size.
```

<a id="sym-1895319"></a>

## upb_Map_Size

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 34 · prototype

```
UPB_API size_t upb_Map_Size(const upb_Map * map)
```

Комментарий исходника

```
Returns the number of entries in the map.
```

<a id="sym-1895320"></a>

## upb_Map_Get

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 39 · prototype

```
UPB_API bool upb_Map_Get(const upb_Map * map,upb_MessageValue key,upb_MessageValue * val)
```

Комментарий исходника

```
Stores a value for the given key into |*val| (or the zero value if the key is
not present). Returns whether the key was present. The |val| pointer may be
NULL, in which case the function tests whether the given key is present.
```

<a id="sym-1895321"></a>

## upb_Map_Clear

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 43 · prototype

```
UPB_API void upb_Map_Clear(upb_Map * map)
```

Комментарий исходника

```
Removes all entries in the map.
```

<a id="sym-1895322"></a>

## upb_Map_Insert

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 48 · prototype

```
UPB_API upb_MapInsertStatus upb_Map_Insert(upb_Map * map,upb_MessageValue key,upb_MessageValue val,upb_Arena * arena)
```

Комментарий исходника

```
Sets the given key to the given value, returning whether the key was inserted
or replaced. If the key was inserted, then any existing iterators will be
invalidated.
```

<a id="sym-1895323"></a>

## upb_Map_Set

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 55 · function

```
UPB_API_INLINE bool upb_Map_Set(upb_Map * map,upb_MessageValue key,upb_MessageValue val,upb_Arena * arena)
```

AST · строки 55–59

```
57 Возвращает upb_Map_Insert(map, key, val, arena) != kUpb_MapInsertStatus_OutOfMemory
```

<a id="sym-1895324"></a>

## upb_Map_Delete

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 63 · prototype

```
UPB_API bool upb_Map_Delete(upb_Map * map,upb_MessageValue key,upb_MessageValue * val)
```

Комментарий исходника

```
Deletes this key from the table. Returns true if the key was present.
If present and |val| is non-NULL, stores the deleted value.
```

<a id="sym-1895325"></a>

## upb_Map_Next

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 78 · prototype

```
UPB_API bool upb_Map_Next(const upb_Map * map,upb_MessageValue * key,upb_MessageValue * val,size_t * iter)
```

Комментарий исходника

```
Advances to the next entry. Returns false if no more entries are present.
Otherwise returns true and populates both *key and *value.
```

<a id="sym-1895326"></a>

## upb_Map_SetEntryValue

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 83 · prototype

```
UPB_API void upb_Map_SetEntryValue(upb_Map * map,size_t iter,upb_MessageValue val)
```

Комментарий исходника

```
Sets the value for the entry pointed to by iter.
WARNING: this does not currently work for string values!
```

<a id="sym-1895327"></a>

## upb_MapIterator_Next

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 98 · prototype

```
UPB_API bool upb_MapIterator_Next(const upb_Map * map,size_t * iter)
```

Комментарий исходника

```
Advances to the next entry. Returns false if no more entries are present.
```

<a id="sym-1895328"></a>

## upb_MapIterator_Done

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 103 · prototype

```
UPB_API bool upb_MapIterator_Done(const upb_Map * map,size_t iter)
```

Комментарий исходника

```
Returns true if the iterator still points to a valid entry, or false if the
iterator is past the last element. It is an error to call this function with
kUpb_Map_Begin (you must call next() at least once first).
```

<a id="sym-1895329"></a>

## upb_MapIterator_Key

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 106 · prototype

```
UPB_API upb_MessageValue upb_MapIterator_Key(const upb_Map * map,size_t iter)
```

Комментарий исходника

```
Returns the key and value for this entry of the map.
```

<a id="sym-1895330"></a>

## upb_MapIterator_Value

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 107 · prototype

```
UPB_API upb_MessageValue upb_MapIterator_Value(const upb_Map * map,size_t iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895331"></a>

## upb_Map_Freeze

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 112 · prototype

```
UPB_API void upb_Map_Freeze(upb_Map * map,const upb_MiniTable * m)
```

Комментарий исходника

```
Mark a map and all of its descendents as frozen/immutable.
If the map values are messages then |m| must point to the minitable for
those messages. Otherwise |m| must be NULL.
```

<a id="sym-1895332"></a>

## upb_Map_IsFrozen

Source/ThirdParty/Protobuf/30.0/include/upb/message/map.h, строка 115 · prototype

```
UPB_API_INLINE bool upb_Map_IsFrozen(const upb_Map * map)
```

Комментарий исходника

```
Returns whether a map has been frozen.
```

<a id="sym-1895333"></a>

## _upb_msg_map_key

Source/ThirdParty/Protobuf/30.0/include/upb/message/map_gencode_util.h, строка 24 · function

```
UPB_INLINE void _upb_msg_map_key(const void * msg,void * key,size_t size)
```

AST · строки 24–31

```
25 Объявляет — const upb_tabent* ent = (const upb_tabent*)msg;
26 Объявляет — uint32_t u32len;
27 Объявляет — upb_StringView k;
28 Записывает в k.data значение upb_tabstr(ent->key, &u32len)
29 Записывает в k.size значение u32len
30 Вызывает _upb_map_fromkey(k, key, size)
```

<a id="sym-1895334"></a>

## _upb_msg_map_value

Source/ThirdParty/Protobuf/30.0/include/upb/message/map_gencode_util.h, строка 33 · function

```
UPB_INLINE void _upb_msg_map_value(const void * msg,void * val,size_t size)
```

AST · строки 33–37

```
34 Объявляет — const upb_tabent* ent = (const upb_tabent*)msg;
35 Объявляет — upb_value v = {ent->val.val};
36 Вызывает _upb_map_fromvalue(v, val, size)
```

<a id="sym-1895335"></a>

## _upb_msg_map_set_value

Source/ThirdParty/Protobuf/30.0/include/upb/message/map_gencode_util.h, строка 39 · function

```
UPB_INLINE void _upb_msg_map_set_value(void * msg,const void * val,size_t size)
```

AST · строки 39–50

```
41 Объявляет — upb_tabent* ent = (upb_tabent*)msg;
44 Если (size == UPB_MAPTYPE_STRING)
45   Объявляет — upb_StringView* strp = (upb_StringView*)(uintptr_t)ent->val.val;
46   Вызывает memcpy(strp, val, sizeof(*strp))
47 Иначе
48   Вызывает memcpy(&ent->val.val, val, size)
```

<a id="sym-1895336"></a>

## upb_Message_MergeFrom

Source/ThirdParty/Protobuf/30.0/include/upb/message/merge.h, строка 16 · prototype

```
UPB_API bool upb_Message_MergeFrom(upb_Message * dst,const upb_Message * src,const upb_MiniTable * mt,const upb_ExtensionRegistry * extreg,upb_Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895337"></a>

## upb_Message_New

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 37 · prototype

```
UPB_API upb_Message * upb_Message_New(const upb_MiniTable * m,upb_Arena * arena)
```

Комментарий исходника

```
Creates a new message with the given mini_table on the given arena.
```

<a id="sym-1895338"></a>

## upb_Message_NextUnknown

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 53 · prototype

```
UPB_INLINE bool upb_Message_NextUnknown(const upb_Message * msg,upb_StringView * data,uintptr_t * iter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 168](symbols-1896.md#sym-1895305)

<a id="sym-1895339"></a>

## upb_Message_HasUnknown

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 56 · prototype

```
UPB_INLINE bool upb_Message_HasUnknown(const upb_Message * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895340"></a>

## upb_Message_GetUnknown

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 59 · prototype

```
const char * upb_Message_GetUnknown(const upb_Message * msg,size_t * len)
```

Комментарий исходника

```
Returns a reference to the message's unknown data.
```

<a id="sym-1895341"></a>

## upb_Message_DeleteUnknown

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 82 · prototype

```
bool upb_Message_DeleteUnknown(upb_Message * msg,upb_StringView * data,uintptr_t * iter)
```

Комментарий исходника

```
Removes a segment of unknown data from the message, advancing to the next
segment.  Returns false if the removed segment was at the end of the last
chunk.

This must be done while iterating:

uintptr_t iter = kUpb_Message_UnknownBegin;
upb_StringView data;
// Iterate chunks
while (upb_Message_NextUnknown(msg, &data, &iter)) {
// Iterate within a chunk, deleting ranges
while (ShouldDeleteSubSegment(&data)) {
// Data now points to the region to be deleted
if (!upb_Message_DeleteUnknown(msg, &data, &iter)) return;
// If DeleteUnknown returned true, then data now points to the
// remaining unknown fields after the region that was just deleted.
}
}

The range given in `data` must be contained inside the most recently
returned region.
```

<a id="sym-1895342"></a>

## upb_Message_ExtensionCount

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 86 · prototype

```
size_t upb_Message_ExtensionCount(const upb_Message * msg)
```

Комментарий исходника

```
Returns the number of extensions present in this message.
```

<a id="sym-1895343"></a>

## upb_Message_NextExtension

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 89 · prototype

```
UPB_INLINE bool upb_Message_NextExtension(const upb_Message * msg,const upb_MiniTableExtension ** out_e,upb_MessageValue * out_v,uintptr_t * iter)
```

Комментарий исходника

```
Iterates extensions in wire order
```

<a id="sym-1895344"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 95 · prototype

```
UPB_INLINE bool UPB_PRIVATE(_upb_Message_NextExtensionReverse)
```

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

Комментарий исходника

```
Iterates extensions in reverse wire order
```

<a id="sym-1895345"></a>

## upb_Message_Freeze

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 100 · prototype

```
UPB_API void upb_Message_Freeze(upb_Message * msg,const upb_MiniTable * m)
```

Комментарий исходника

```
Mark a message and all of its descendents as frozen/immutable.
```

<a id="sym-1895346"></a>

## upb_Message_IsFrozen

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 103 · prototype

```
UPB_API_INLINE bool upb_Message_IsFrozen(const upb_Message * msg)
```

Комментарий исходника

```
Returns whether a message has been frozen.
```

<a id="sym-1895347"></a>

## upb_Message_LogNewMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 106 · prototype

```
UPB_API void upb_Message_LogNewMessage(const upb_MiniTable * m,const upb_Arena * arena)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 108](symbols-1896.md#sym-1895299)

<a id="sym-1895348"></a>

## upb_Message_SetNewMessageTraceHandler

Source/ThirdParty/Protobuf/30.0/include/upb/message/message.h, строка 109 · prototype

```
UPB_API void upb_Message_SetNewMessageTraceHandler(void (* handler)(const upb_MiniTable * m,const upb_Arena * arena))
```

Реализация для этой записи пока не установлена.

<a id="sym-1895349"></a>

## upb_TaggedMessagePtr_IsEmpty

Source/ThirdParty/Protobuf/30.0/include/upb/message/tagged_ptr.h, строка 37 · prototype

```
UPB_API_INLINE bool upb_TaggedMessagePtr_IsEmpty(upb_TaggedMessagePtr ptr)
```

Комментарий исходника

```
Users who enable unlinked sub-messages must use this to test whether a
message is empty before accessing it. If a message is empty, it must be
first promoted using the interfaces in message/promote.h.
```

<a id="sym-1895350"></a>

## upb_TaggedMessagePtr_GetNonEmptyMessage

Source/ThirdParty/Protobuf/30.0/include/upb/message/tagged_ptr.h, строка 39 · prototype

```
UPB_API_INLINE upb_Message * upb_TaggedMessagePtr_GetNonEmptyMessage(upb_TaggedMessagePtr ptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 470](symbols-1896.md#sym-1895192)

<a id="sym-1895351"></a>

## __anon224c3fdf010a::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/message/value.h, строка 52 · prototype

```
struct:upb_Message __anon224c3fdf010a::UPB_PRIVATE(ext_msg_val)
```

Комментарий исходника

```
For an extension field, we are essentially treating ext->data (a
upb_MessageValue) as if it were a message with one field that lives at
offset 0. This works because upb_MessageValue is precisely one value that
can hold any type of data. Recall that an extension can be of any type
(scalar, repeated, or message). For a message extension, that will be a
single upb_Message* at offset 0 of the upb_MessageValue.
```

<a id="sym-1895352"></a>

## upb_MessageValue_Zero

Source/ThirdParty/Protobuf/30.0/include/upb/message/value.h, строка 55 · function

```
UPB_API_INLINE upb_MessageValue upb_MessageValue_Zero(void)
```

AST · строки 55–59

```
56 Объявляет — upb_MessageValue zero;
57 Вызывает memset(&zero, 0, sizeof(zero))
58 Возвращает zero
```

<a id="sym-1895353"></a>

## upb_MutableMessageValue_Zero

Source/ThirdParty/Protobuf/30.0/include/upb/message/value.h, строка 67 · function

```
UPB_API_INLINE upb_MutableMessageValue upb_MutableMessageValue_Zero(void)
```

AST · строки 67–71

```
68 Объявляет — upb_MutableMessageValue zero;
69 Вызывает memset(&zero, 0, sizeof(zero))
70 Возвращает zero
```

<a id="sym-1895354"></a>

## upb_MiniTableEnum_Build

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/build_enum.h, строка 24 · prototype

```
UPB_API upb_MiniTableEnum * upb_MiniTableEnum_Build(const char * data,size_t len,upb_Arena * arena,upb_Status * status)
```

Комментарий исходника

```
Builds a upb_MiniTableEnum from an enum mini descriptor.
The mini descriptor must be for an enum, not a message.
```

<a id="sym-1895355"></a>

## _upb_MiniTable_Build

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/decode.h, строка 41 · prototype

```
upb_MiniTable * _upb_MiniTable_Build(const char * data,size_t len,upb_MiniTablePlatform platform,upb_Arena * arena,upb_Status * status)
```

Комментарий исходника

```
Builds a mini table from the data encoded in the buffer [data, len]. If any
errors occur, returns NULL and sets a status message. In the success case,
the caller must call upb_MiniTable_SetSub*() for all message or proto2 enum
fields to link the table to the appropriate sub-tables.
```

<a id="sym-1895356"></a>

## upb_MiniTable_Build

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/decode.h, строка 45 · function

```
UPB_API_INLINE upb_MiniTable * upb_MiniTable_Build(const char * data,size_t len,upb_Arena * arena,upb_Status * status)
```

Возвращает результат _upb_MiniTable_Build с аргументами data, len, kUpb_MiniTablePlatform_Native, arena, status. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–50

```
48 Возвращает _upb_MiniTable_Build(data, len, kUpb_MiniTablePlatform_Native, arena, status)
```

<a id="sym-1895357"></a>

## _upb_MiniTableExtension_Init

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/decode.h, строка 55 · prototype

```
const char * _upb_MiniTableExtension_Init(const char * data,size_t len,upb_MiniTableExtension * ext,const upb_MiniTable * extendee,upb_MiniTableSub sub,upb_MiniTablePlatform platform,upb_Status * status)
```

Комментарий исходника

```
Initializes a MiniTableExtension buffer that has already been allocated.
This is needed by upb_FileDef and upb_MessageDef, which allocate all of the
extensions together in a single contiguous array.
```

<a id="sym-1895358"></a>

## upb_MiniTableExtension_Init

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/decode.h, строка 62 · function

```
UPB_API_INLINE const char * upb_MiniTableExtension_Init(const char * data,size_t len,upb_MiniTableExtension * ext,const upb_MiniTable * extendee,upb_MiniTableSub sub,upb_Status * status)
```

Возвращает результат _upb_MiniTableExtension_Init с аргументами data, len, ext, extendee, sub, kUpb_MiniTablePlatform_Native, status. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–67

```
65 Возвращает _upb_MiniTableExtension_Init(data, len, ext, extendee, sub, kUpb_MiniTablePlatform_Native, status)
```

<a id="sym-1895359"></a>

## _upb_MiniTableExtension_Build

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/decode.h, строка 69 · prototype

```
UPB_API upb_MiniTableExtension * _upb_MiniTableExtension_Build(const char * data,size_t len,const upb_MiniTable * extendee,upb_MiniTableSub sub,upb_MiniTablePlatform platform,upb_Arena * arena,upb_Status * status)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-1896.md#sym-1895360) · [строка 86](symbols-1896.md#sym-1895361) · [строка 94](symbols-1896.md#sym-1895362)

<a id="sym-1895360"></a>

## upb_MiniTableExtension_Build

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/decode.h, строка 74 · function

```
UPB_API_INLINE upb_MiniTableExtension * upb_MiniTableExtension_Build(const char * data,size_t len,const upb_MiniTable * extendee,upb_Arena * arena,upb_Status * status)
```

Границы Ctags · строки 74–80

```
77 Объявляет — upb_MiniTableSub sub = upb_MiniTableSub_FromMessage(NULL);
78 Возвращает _upb_MiniTableExtension_Build( data, len, extendee, sub, kUpb_MiniTablePlatform_Native, arena, status)
```

<a id="sym-1895361"></a>

## upb_MiniTableExtension_BuildMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/decode.h, строка 82 · function

```
UPB_API_INLINE upb_MiniTableExtension * upb_MiniTableExtension_BuildMessage(const char * data,size_t len,const upb_MiniTable * extendee,upb_MiniTable * submsg,upb_Arena * arena,upb_Status * status)
```

Границы Ctags · строки 82–88

```
85 Объявляет — upb_MiniTableSub sub = upb_MiniTableSub_FromMessage(submsg);
86 Возвращает _upb_MiniTableExtension_Build( data, len, extendee, sub, kUpb_MiniTablePlatform_Native, arena, status)
```

<a id="sym-1895362"></a>

## upb_MiniTableExtension_BuildEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/decode.h, строка 90 · function

```
UPB_API_INLINE upb_MiniTableExtension * upb_MiniTableExtension_BuildEnum(const char * data,size_t len,const upb_MiniTable * extendee,upb_MiniTableEnum * subenum,upb_Arena * arena,upb_Status * status)
```

Границы Ctags · строки 90–96

```
93 Объявляет — upb_MiniTableSub sub = upb_MiniTableSub_FromEnum(subenum);
94 Возвращает _upb_MiniTableExtension_Build( data, len, extendee, sub, kUpb_MiniTablePlatform_Native, arena, status)
```

<a id="sym-1895363"></a>

## upb_MiniTable_BuildWithBuf

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/decode.h, строка 105 · prototype

```
upb_MiniTable * upb_MiniTable_BuildWithBuf(const char * data,size_t len,upb_MiniTablePlatform platform,upb_Arena * arena,void ** buf,size_t * buf_size,upb_Status * status)
```

Комментарий исходника

```
Like upb_MiniTable_Build(), but the user provides a buffer of layout data so
it can be reused from call to call, avoiding repeated
upb_grealloc()/upb_gfree().

The caller owns `*buf` both before and after the call, and must upb_gfree()
it when it is no longer in use.  The function will upb_grealloc() `*buf` as
necessary, updating `*size` accordingly.
```

<a id="sym-1895364"></a>

## _upb_ToBase92

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/base92.h, строка 22 · function

```
UPB_INLINE char _upb_ToBase92(int8_t ch)
```

AST · строки 22–26

```
23 Объявляет — extern const char _kUpb_ToBase92[];
24 Вызывает UPB_ASSERT(0 <= ch && ch < 92)
25 Возвращает _kUpb_ToBase92[ch]
```

<a id="sym-1895365"></a>

## _upb_FromBase92

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/base92.h, строка 28 · function

```
UPB_INLINE char _upb_FromBase92(uint8_t ch)
```

AST · строки 28–32

```
29 Объявляет — extern const int8_t _kUpb_FromBase92[];
30 Если (' ' > ch || ch > '~')
30   Возвращает -1
31 Возвращает _kUpb_FromBase92[ch - ' ']
```

<a id="sym-1895366"></a>

## _upb_Base92_DecodeVarint

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/base92.h, строка 34 · function

```
UPB_INLINE const char * _upb_Base92_DecodeVarint(const char * ptr,const char * end,char first_ch,uint8_t min,uint8_t max,uint32_t * out_val)
```

AST · строки 34–55

```
38 Объявляет — uint32_t val = 0;
39 Объявляет — uint32_t shift = 0;
40 Объявляет — const int bits_per_char = upb_Log2Ceiling(_upb_FromBase92(max) - _upb_FromBase92(min));
42 Объявляет — char ch = first_ch;
43 Цикл с условием — while (1)
44   Объявляет — uint32_t bits = _upb_FromBase92(ch) - _upb_FromBase92(min);
45   Обновляет val операцией |= с bits << shift
46   Если (ptr == end || *ptr < min || max < *ptr)
47     Записывает в *out_val значение val
48     Вызывает UPB_ASSUME(ptr != NULL)
49     Возвращает ptr
51   Записывает в ch значение *ptr++
52   Обновляет shift операцией += с bits_per_char
53   Если (shift >= 32)
53     Возвращает NULL
```

<a id="sym-1895367"></a>

## upb_MdDecoder_ErrorJmp

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/decoder.h, строка 26 · function

```
upb_MdDecoder_ErrorJmp(upb_MdDecoder * d,const char * fmt,...)
```

AST · строки 26–36

```
28 Если (d->status)
29   Объявляет — va_list argp;
30   Вызывает upb_Status_SetErrorMessage(d->status, "Error building mini table: ")
31   Вызывает va_start(argp, fmt)
32   Вызывает upb_Status_VAppendErrorFormat(d->status, fmt, argp)
33   Вызывает va_end(argp)
35 Вызывает UPB_LONGJMP(d->err, 1)
```

<a id="sym-1895368"></a>

## upb_MdDecoder_CheckOutOfMemory

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/decoder.h, строка 38 · function

```
UPB_INLINE void upb_MdDecoder_CheckOutOfMemory(upb_MdDecoder * d,const void * ptr)
```

AST · строки 38–41

```
40 Если (!ptr)
40   Вызывает upb_MdDecoder_ErrorJmp(d, "Out of memory")
```

<a id="sym-1895369"></a>

## upb_MdDecoder_DecodeBase92Varint

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/decoder.h, строка 43 · function

```
UPB_INLINE const char * upb_MdDecoder_DecodeBase92Varint(upb_MdDecoder * d,const char * ptr,char first_ch,uint8_t min,uint8_t max,uint32_t * out_val)
```

AST · строки 43–49

```
46 Записывает в ptr значение _upb_Base92_DecodeVarint(ptr, d->end, first_ch, min, max, out_val)
47 Если (!ptr)
47   Вызывает upb_MdDecoder_ErrorJmp(d, "Overlong varint")
48 Возвращает ptr
```

<a id="sym-1895370"></a>

## upb_MtDataEncoder_StartMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 56 · prototype

```
char * upb_MtDataEncoder_StartMessage(upb_MtDataEncoder * e,char * ptr,uint64_t msg_mod)
```

Комментарий исходника

```
Encodes field/oneof information for a given message.  The sequence of calls
should look like:

upb_MtDataEncoder e;
char buf[256];
char* ptr = buf;
e.end = ptr + sizeof(buf);
unit64_t msg_mod = ...; // bitwise & of kUpb_MessageModifiers or zero
ptr = upb_MtDataEncoder_StartMessage(&e, ptr, msg_mod);
// Fields *must* be in field number order.
ptr = upb_MtDataEncoder_PutField(&e, ptr, ...);
ptr = upb_MtDataEncoder_PutField(&e, ptr, ...);
ptr = upb_MtDataEncoder_PutField(&e, ptr, ...);

// If oneofs are present.  Oneofs must be encoded after regular fields.
ptr = upb_MiniTable_StartOneof(&e, ptr)
ptr = upb_MiniTable_PutOneofField(&e, ptr, ...);
ptr = upb_MiniTable_PutOneofField(&e, ptr, ...);

ptr = upb_MiniTable_StartOneof(&e, ptr);
ptr = upb_MiniTable_PutOneofField(&e, ptr, ...);
ptr = upb_MiniTable_PutOneofField(&e, ptr, ...);

Oneofs must be encoded after all regular fields.
```

<a id="sym-1895371"></a>

## upb_MtDataEncoder_PutField

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 58 · prototype

```
char * upb_MtDataEncoder_PutField(upb_MtDataEncoder * e,char * ptr,upb_FieldType type,uint32_t field_num,uint64_t field_mod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895372"></a>

## upb_MtDataEncoder_StartOneof

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 61 · prototype

```
char * upb_MtDataEncoder_StartOneof(upb_MtDataEncoder * e,char * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895373"></a>

## upb_MtDataEncoder_PutOneofField

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 62 · prototype

```
char * upb_MtDataEncoder_PutOneofField(upb_MtDataEncoder * e,char * ptr,uint32_t field_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895374"></a>

## upb_MtDataEncoder_StartEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 67 · prototype

```
char * upb_MtDataEncoder_StartEnum(upb_MtDataEncoder * e,char * ptr)
```

Комментарий исходника

```
Encodes the set of values for a given enum. The values must be given in
order (after casting to uint32_t), and repeats are not allowed.
```

<a id="sym-1895375"></a>

## upb_MtDataEncoder_PutEnumValue

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 68 · prototype

```
char * upb_MtDataEncoder_PutEnumValue(upb_MtDataEncoder * e,char * ptr,uint32_t val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895376"></a>

## upb_MtDataEncoder_EndEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 70 · prototype

```
char * upb_MtDataEncoder_EndEnum(upb_MtDataEncoder * e,char * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895377"></a>

## upb_MtDataEncoder_EncodeExtension

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 73 · prototype

```
char * upb_MtDataEncoder_EncodeExtension(upb_MtDataEncoder * e,char * ptr,upb_FieldType type,uint32_t field_num,uint64_t field_mod)
```

Комментарий исходника

```
Encodes an entire mini descriptor for an extension.
```

<a id="sym-1895378"></a>

## upb_MtDataEncoder_EncodeMap

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 78 · prototype

```
char * upb_MtDataEncoder_EncodeMap(upb_MtDataEncoder * e,char * ptr,upb_FieldType key_type,upb_FieldType value_type,uint64_t key_mod,uint64_t value_mod)
```

Комментарий исходника

```
Encodes an entire mini descriptor for a map.
```

<a id="sym-1895379"></a>

## upb_MtDataEncoder_EncodeMessageSet

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.h, строка 84 · prototype

```
char * upb_MtDataEncoder_EncodeMessageSet(upb_MtDataEncoder * e,char * ptr)
```

Комментарий исходника

```
Encodes an entire mini descriptor for a message set.
```

<a id="sym-1895380"></a>

## upb::MtDataEncoder::MtDataEncoder

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 20 · function

```
upb::MtDataEncoder::MtDataEncoder()
```

AST · строки 20–20

```
20 Инициализирует — : appender_(&encoder_)
20 Пустое тело функции.
```

<a id="sym-1895381"></a>

## upb::MtDataEncoder::StartMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 22 · function

```
bool upb::MtDataEncoder::StartMessage(uint64_t msg_mod)
```

AST · строки 22–26

```
23 Возвращает appender_([this, msg_mod](char* buf) { return upb_MtDataEncoder_StartMessage(&encoder_, buf, msg_mod); })
```

<a id="sym-1895382"></a>

## upb::MtDataEncoder::StartMessage::__anon335fd9020102

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 23 · function

```
upb::MtDataEncoder::StartMessage::__anon335fd9020102(char* buf)
```

Лямбда AST · строки 23–25

```
23 Захват лямбды — [this, msg_mod]
24 Возвращает upb_MtDataEncoder_StartMessage(&encoder_, buf, msg_mod)
```

<a id="sym-1895383"></a>

## upb::MtDataEncoder::PutField

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 28 · function

```
bool upb::MtDataEncoder::PutField(upb_FieldType type,uint32_t field_num,uint64_t field_mod)
```

AST · строки 28–33

```
29 Возвращает appender_([this, type, field_num, field_mod](char* buf) { return upb_MtDataEncoder_PutField(&encoder_, buf, type, field_num, field_mod); })
```

<a id="sym-1895384"></a>

## upb::MtDataEncoder::PutField::__anon335fd9020202

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 29 · function

```
upb::MtDataEncoder::PutField::__anon335fd9020202(char* buf)
```

Лямбда AST · строки 29–32

```
29 Захват лямбды — [this, type, field_num, field_mod]
30 Возвращает upb_MtDataEncoder_PutField(&encoder_, buf, type, field_num, field_mod)
```

<a id="sym-1895385"></a>

## upb::MtDataEncoder::StartOneof

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 35 · function

```
bool upb::MtDataEncoder::StartOneof()
```

AST · строки 35–39

```
36 Возвращает appender_([this](char* buf) { return upb_MtDataEncoder_StartOneof(&encoder_, buf); })
```

<a id="sym-1895386"></a>

## upb::MtDataEncoder::StartOneof::__anon335fd9020302

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 36 · function

```
upb::MtDataEncoder::StartOneof::__anon335fd9020302(char* buf)
```

Лямбда AST · строки 36–38

```
36 Захват лямбды — [this]
37 Возвращает upb_MtDataEncoder_StartOneof(&encoder_, buf)
```

<a id="sym-1895387"></a>

## upb::MtDataEncoder::PutOneofField

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 41 · function

```
bool upb::MtDataEncoder::PutOneofField(uint32_t field_num)
```

AST · строки 41–45

```
42 Возвращает appender_([this, field_num](char* buf) { return upb_MtDataEncoder_PutOneofField(&encoder_, buf, field_num); })
```

<a id="sym-1895388"></a>

## upb::MtDataEncoder::PutOneofField::__anon335fd9020402

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 42 · function

```
upb::MtDataEncoder::PutOneofField::__anon335fd9020402(char* buf)
```

Лямбда AST · строки 42–44

```
42 Захват лямбды — [this, field_num]
43 Возвращает upb_MtDataEncoder_PutOneofField(&encoder_, buf, field_num)
```

<a id="sym-1895389"></a>

## upb::MtDataEncoder::StartEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 47 · function

```
bool upb::MtDataEncoder::StartEnum()
```

AST · строки 47–51

```
48 Возвращает appender_([this](char* buf) { return upb_MtDataEncoder_StartEnum(&encoder_, buf); })
```

<a id="sym-1895390"></a>

## upb::MtDataEncoder::StartEnum::__anon335fd9020502

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 48 · function

```
upb::MtDataEncoder::StartEnum::__anon335fd9020502(char* buf)
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — [this]
49 Возвращает upb_MtDataEncoder_StartEnum(&encoder_, buf)
```

<a id="sym-1895391"></a>

## upb::MtDataEncoder::PutEnumValue

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 53 · function

```
bool upb::MtDataEncoder::PutEnumValue(uint32_t enum_value)
```

AST · строки 53–57

```
54 Возвращает appender_([this, enum_value](char* buf) { return upb_MtDataEncoder_PutEnumValue(&encoder_, buf, enum_value); })
```

<a id="sym-1895392"></a>

## upb::MtDataEncoder::PutEnumValue::__anon335fd9020602

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 54 · function

```
upb::MtDataEncoder::PutEnumValue::__anon335fd9020602(char* buf)
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — [this, enum_value]
55 Возвращает upb_MtDataEncoder_PutEnumValue(&encoder_, buf, enum_value)
```

<a id="sym-1895393"></a>

## upb::MtDataEncoder::EndEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 59 · function

```
bool upb::MtDataEncoder::EndEnum()
```

AST · строки 59–63

```
60 Возвращает appender_([this](char* buf) { return upb_MtDataEncoder_EndEnum(&encoder_, buf); })
```

<a id="sym-1895394"></a>

## upb::MtDataEncoder::EndEnum::__anon335fd9020702

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 60 · function

```
upb::MtDataEncoder::EndEnum::__anon335fd9020702(char* buf)
```

Лямбда AST · строки 60–62

```
60 Захват лямбды — [this]
61 Возвращает upb_MtDataEncoder_EndEnum(&encoder_, buf)
```

<a id="sym-1895395"></a>

## upb::MtDataEncoder::EncodeExtension

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 65 · function

```
bool upb::MtDataEncoder::EncodeExtension(upb_FieldType type,uint32_t field_num,uint64_t field_mod)
```

AST · строки 65–71

```
67 Возвращает appender_([this, type, field_num, field_mod](char* buf) { return upb_MtDataEncoder_EncodeExtension(&encoder_, buf, type, field_num, field_mod); })
```

<a id="sym-1895396"></a>

## upb::MtDataEncoder::EncodeExtension::__anon335fd9020802

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 67 · function

```
upb::MtDataEncoder::EncodeExtension::__anon335fd9020802(char* buf)
```

Лямбда AST · строки 67–70

```
67 Захват лямбды — [this, type, field_num, field_mod]
68 Возвращает upb_MtDataEncoder_EncodeExtension(&encoder_, buf, type, field_num, field_mod)
```

<a id="sym-1895397"></a>

## upb::MtDataEncoder::EncodeMap

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 73 · function

```
bool upb::MtDataEncoder::EncodeMap(upb_FieldType key_type,upb_FieldType val_type,uint64_t key_mod,uint64_t val_mod)
```

AST · строки 73–79

```
75 Возвращает appender_([this, key_type, val_type, key_mod, val_mod](char* buf) { return upb_MtDataEncoder_EncodeMap(&encoder_, buf, key_type, val_type, key_mod, val_mod); })
```

<a id="sym-1895398"></a>

## upb::MtDataEncoder::EncodeMap::__anon335fd9020902

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 75 · function

```
upb::MtDataEncoder::EncodeMap::__anon335fd9020902(char* buf)
```

Лямбда AST · строки 75–78

```
75 Захват лямбды — [this, key_type, val_type, key_mod, val_mod]
76 Возвращает upb_MtDataEncoder_EncodeMap(&encoder_, buf, key_type, val_type, key_mod, val_mod)
```

<a id="sym-1895399"></a>

## upb::MtDataEncoder::EncodeMessageSet

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 81 · function

```
bool upb::MtDataEncoder::EncodeMessageSet()
```

AST · строки 81–85

```
82 Возвращает appender_([this](char* buf) { return upb_MtDataEncoder_EncodeMessageSet(&encoder_, buf); })
```

<a id="sym-1895400"></a>

## upb::MtDataEncoder::EncodeMessageSet::__anon335fd9020a02

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 82 · function

```
upb::MtDataEncoder::EncodeMessageSet::__anon335fd9020a02(char* buf)
```

Лямбда AST · строки 82–84

```
82 Захват лямбды — [this]
83 Возвращает upb_MtDataEncoder_EncodeMessageSet(&encoder_, buf)
```

<a id="sym-1895401"></a>

## upb::MtDataEncoder::data

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 87 · function

```
const std::string & upb::MtDataEncoder::data() const
```

Возвращает результат appender_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–87

```
87 Возвращает appender_.data()
```

<a id="sym-1895402"></a>

## upb::MtDataEncoder::StringAppender::StringAppender

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 92 · function

```
upb::MtDataEncoder::StringAppender::StringAppender(upb_MtDataEncoder * e)
```

AST · строки 92–92

```
92 Записывает в e->end значение buf_ + sizeof(buf_)
```

<a id="sym-1895403"></a>

## upb::MtDataEncoder::StringAppender::operator ()

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 95 · function

```
bool upb::MtDataEncoder::StringAppender::operator ()(T && func)
```

AST · строки 95–103

```
96 Объявляет — char* end = func(buf_);
97 Если (!end)
97   Возвращает false
100 Вызывает str_.reserve(upb_RoundUpToPowerOfTwo(str_.size() + (end - buf_)))
101 Вызывает str_.append(buf_, end - buf_)
102 Возвращает true
```

<a id="sym-1895404"></a>

## upb::MtDataEncoder::StringAppender::data

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/internal/encode.hpp, строка 105 · function

```
const std::string & upb::MtDataEncoder::StringAppender::data() const
```

Границы Ctags · строки 105–105

```
105 Возвращает str_
```

<a id="sym-1895405"></a>

## upb_MiniTable_SetSubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/link.h, строка 40 · prototype

```
UPB_API bool upb_MiniTable_SetSubMessage(upb_MiniTable * table,upb_MiniTableField * field,const upb_MiniTable * sub)
```

Комментарий исходника

```
Links a sub-message field to a MiniTable for that sub-message. If a
sub-message field is not linked, it will be treated as an unknown field
during parsing, and setting the field will not be allowed. It is possible
to link the message field later, at which point it will no longer be treated
as unknown. However there is no synchronization for this operation, which
means parallel mutation requires external synchronization.
Returns success/failure.
```

<a id="sym-1895406"></a>

## upb_MiniTable_SetSubEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/link.h, строка 47 · prototype

```
UPB_API bool upb_MiniTable_SetSubEnum(upb_MiniTable * table,upb_MiniTableField * field,const upb_MiniTableEnum * sub)
```

Комментарий исходника

```
Links an enum field to a MiniTable for that enum.
All enum fields must be linked prior to parsing.
Returns success/failure.
```

<a id="sym-1895407"></a>

## upb_MiniTable_GetSubList

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/link.h, строка 62 · prototype

```
UPB_API uint32_t upb_MiniTable_GetSubList(const upb_MiniTable * mt,const upb_MiniTableField ** subs)
```

Комментарий исходника

```
Returns a list of fields that require linking at runtime, to connect the
MiniTable to its sub-messages and sub-enums.  The list of fields will be
written to the `subs` array, which must have been allocated by the caller
and must be large enough to hold a list of all fields in the message.

The order of the fields returned by this function is significant: it matches
the order expected by upb_MiniTable_Link() below.

The return value packs the sub-message count and sub-enum count into a single
integer like so:
return (msg_count << 16) | enum_count;
```

<a id="sym-1895408"></a>

## upb_MiniTable_Link

Source/ThirdParty/Protobuf/30.0/include/upb/mini_descriptor/link.h, строка 72 · prototype

```
UPB_API bool upb_MiniTable_Link(upb_MiniTable * mt,const upb_MiniTable ** sub_tables,size_t sub_table_count,const upb_MiniTableEnum ** sub_enums,size_t sub_enum_count)
```

Комментарий исходника

```
Links a message to its sub-messages and sub-enums.  The caller must pass
arrays of sub-tables and sub-enums, in the same length and order as is
returned by upb_MiniTable_GetSubList() above.  However, individual elements
of the sub_tables may be NULL if those sub-messages were tree shaken.

Returns false if either array is too short, or if any of the tables fails
to link.
```

<a id="sym-1895409"></a>

## upb_MiniTableEnum_CheckValue

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/enum.h, строка 25 · prototype

```
UPB_API_INLINE bool upb_MiniTableEnum_CheckValue(const upb_MiniTableEnum * e,uint32_t val)
```

Комментарий исходника

```
Validates enum value against range defined by enum mini table.
```

<a id="sym-1895410"></a>

## upb_MiniTableExtension_CType

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/extension.h, строка 27 · prototype

```
UPB_API_INLINE upb_CType upb_MiniTableExtension_CType(const upb_MiniTableExtension * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895411"></a>

## upb_MiniTableExtension_Number

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/extension.h, строка 30 · prototype

```
UPB_API_INLINE uint32_t upb_MiniTableExtension_Number(const upb_MiniTableExtension * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895412"></a>

## upb_MiniTableExtension_GetSubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/extension.h, строка 32 · prototype

```
UPB_API_INLINE const upb_MiniTable * upb_MiniTableExtension_GetSubMessage(const upb_MiniTableExtension * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895413"></a>

## upb_MiniTableExtension_SetSubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/extension.h, строка 35 · prototype

```
UPB_API_INLINE void upb_MiniTableExtension_SetSubMessage(upb_MiniTableExtension * e,const upb_MiniTable * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895414"></a>

## upb_ExtensionRegistry_New

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/extension_registry.h, строка 69 · prototype

```
UPB_API upb_ExtensionRegistry * upb_ExtensionRegistry_New(upb_Arena * arena)
```

Комментарий исходника

```
Creates a upb_ExtensionRegistry in the given arena.
The arena must outlive any use of the extreg.
```

<a id="sym-1895415"></a>

## upb_ExtensionRegistry_Add

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/extension_registry.h, строка 71 · prototype

```
UPB_API upb_ExtensionRegistryStatus upb_ExtensionRegistry_Add(upb_ExtensionRegistry * r,const upb_MiniTableExtension * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895416"></a>

## upb_ExtensionRegistry_AddArray

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/extension_registry.h, строка 78 · prototype

```
upb_ExtensionRegistryStatus upb_ExtensionRegistry_AddArray(upb_ExtensionRegistry * r,const upb_MiniTableExtension ** e,size_t count)
```

Комментарий исходника

```
Adds the given extension info for the array |e| of size |count| into the
registry. If there are any errors, the entire array is backed out.
The extensions must outlive the registry.
Possible errors include OOM or an extension number that already exists.
```

<a id="sym-1895417"></a>

## upb_ExtensionRegistry_AddAllLinkedExtensions

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/extension_registry.h, строка 93 · prototype

```
UPB_API bool upb_ExtensionRegistry_AddAllLinkedExtensions(upb_ExtensionRegistry * r)
```

Комментарий исходника

```
Adds all extensions linked into the binary into the registry.  The set of
linked extensions is assembled by the linker using linker arrays.  This
will likely not work properly if the extensions are split across multiple
shared libraries.

Returns true if all extensions were added successfully, false on out of
memory or if any extensions were already present.

This API is currently not available on MSVC (though it *is* available on
Windows using clang-cl).
```

<a id="sym-1895418"></a>

## upb_ExtensionRegistry_Lookup

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/extension_registry.h, строка 100 · prototype

```
UPB_API const upb_MiniTableExtension * upb_ExtensionRegistry_Lookup(const upb_ExtensionRegistry * r,const upb_MiniTable * t,uint32_t num)
```

Комментарий исходника

```
Looks up the extension (if any) defined for message type |t| and field
number |num|. Returns the extension if found, otherwise NULL.
```

<a id="sym-1895419"></a>

## upb_MiniTableField_CType

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 25 · prototype

```
UPB_API_INLINE upb_CType upb_MiniTableField_CType(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1896.md#sym-1895444)

<a id="sym-1895420"></a>

## upb_MiniTableField_HasPresence

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 27 · prototype

```
UPB_API_INLINE bool upb_MiniTableField_HasPresence(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895421"></a>

## upb_MiniTableField_IsArray

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 29 · prototype

```
UPB_API_INLINE bool upb_MiniTableField_IsArray(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895422"></a>

## upb_MiniTableField_IsClosedEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 31 · prototype

```
UPB_API_INLINE bool upb_MiniTableField_IsClosedEnum(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895423"></a>

## upb_MiniTableField_IsExtension

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 34 · prototype

```
UPB_API_INLINE bool upb_MiniTableField_IsExtension(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 770](symbols-1896.md#sym-1895221) · [строка 779](symbols-1896.md#sym-1895222) · [строка 788](symbols-1896.md#sym-1895223) · [строка 797](symbols-1896.md#sym-1895224)

<a id="sym-1895424"></a>

## upb_MiniTableField_IsInOneof

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 36 · prototype

```
UPB_API_INLINE bool upb_MiniTableField_IsInOneof(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895425"></a>

## upb_MiniTableField_IsMap

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 38 · prototype

```
UPB_API_INLINE bool upb_MiniTableField_IsMap(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895426"></a>

## upb_MiniTableField_IsPacked

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 40 · prototype

```
UPB_API_INLINE bool upb_MiniTableField_IsPacked(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895427"></a>

## upb_MiniTableField_IsScalar

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 42 · prototype

```
UPB_API_INLINE bool upb_MiniTableField_IsScalar(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 171](symbols-1896.md#sym-1895470)

<a id="sym-1895428"></a>

## upb_MiniTableField_IsSubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 44 · prototype

```
UPB_API_INLINE bool upb_MiniTableField_IsSubMessage(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895429"></a>

## upb_MiniTableField_Number

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 47 · prototype

```
UPB_API_INLINE uint32_t upb_MiniTableField_Number(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895430"></a>

## upb_MiniTableField_Type

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/field.h, строка 50 · prototype

```
UPB_API_INLINE upb_FieldType upb_MiniTableField_Type(const upb_MiniTableField * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895431"></a>

## upb_MiniTableFile_Enum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/file.h, строка 25 · prototype

```
UPB_API_INLINE const upb_MiniTableEnum * upb_MiniTableFile_Enum(const upb_MiniTableFile * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895432"></a>

## upb_MiniTableFile_EnumCount

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/file.h, строка 28 · prototype

```
UPB_API_INLINE int upb_MiniTableFile_EnumCount(const upb_MiniTableFile * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895433"></a>

## upb_MiniTableFile_Extension

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/file.h, строка 30 · prototype

```
UPB_API_INLINE const upb_MiniTableExtension * upb_MiniTableFile_Extension(const upb_MiniTableFile * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895434"></a>

## upb_MiniTableFile_ExtensionCount

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/file.h, строка 33 · prototype

```
UPB_API_INLINE int upb_MiniTableFile_ExtensionCount(const upb_MiniTableFile * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895435"></a>

## upb_MiniTableFile_Message

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/file.h, строка 35 · prototype

```
UPB_API_INLINE const upb_MiniTable * upb_MiniTableFile_Message(const upb_MiniTableFile * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895436"></a>

## upb_MiniTableFile_MessageCount

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/file.h, строка 38 · prototype

```
UPB_API_INLINE int upb_MiniTableFile_MessageCount(const upb_MiniTableFile * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895437"></a>

## upb_MiniTableEnum::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/enum.h, строка 17 · prototype

```
uint32_t upb_MiniTableEnum::UPB_PRIVATE(mask_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895438"></a>

## upb_MiniTableEnum::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/enum.h, строка 18 · prototype

```
uint32_t upb_MiniTableEnum::UPB_PRIVATE(value_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895439"></a>

## upb_MiniTableEnum::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/enum.h, строка 19 · prototype

```
uint32_t upb_MiniTableEnum::UPB_PRIVATE(data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895440"></a>

## upb_MiniTableEnum_CheckValue

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/enum.h, строка 26 · function

```
UPB_API_INLINE bool upb_MiniTableEnum_CheckValue(const struct upb_MiniTableEnum * e,uint32_t val)
```

AST · строки 26–49

```
28 Если (UPB_LIKELY(val < 64))
29   Объявляет — const uint64_t mask = e->UPB_PRIVATE(data)[0] | ((uint64_t)e->UPB_PRIVATE(data)[1] << 32);
31   Объявляет — const uint64_t bit = 1ULL << val;
32   Возвращает (mask & bit) != 0
34 Если (UPB_LIKELY(val < e->UPB_PRIVATE(mask_limit)))
35   Объявляет — const uint32_t mask = e->UPB_PRIVATE(data)[val / 32];
36   Объявляет — const uint32_t bit = 1ULL << (val % 32);
37   Возвращает (mask & bit) != 0
41 Объявляет — const uint32_t* start = &e->UPB_PRIVATE(data)[e->UPB_PRIVATE(mask_limit) / 32];
43 Объявляет — const uint32_t* limit = &e->UPB_PRIVATE( data)[e->UPB_PRIVATE(mask_limit) / 32 + e->UPB_PRIVATE(value_count)];
45 Цикл — for (const uint32_t* p = start; p < limit; p++)
46   Если (*p == val)
46     Возвращает true
48 Возвращает false
```

<a id="sym-1895441"></a>

## upb_MiniTableExtension::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/extension.h, строка 23 · prototype

```
struct:upb_MiniTableField upb_MiniTableExtension::UPB_PRIVATE(field)
```

Комментарий исходника

```
Do not move this field. We need to be able to alias pointers.
```

<a id="sym-1895442"></a>

## upb_MiniTableExtension::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/extension.h, строка 25 · prototype

```
const struct upb_MiniTable * upb_MiniTableExtension::UPB_PRIVATE(extendee)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895443"></a>

## upb_MiniTableExtension::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/extension.h, строка 26 · prototype

```
union:upb_MiniTableSub upb_MiniTableExtension::UPB_PRIVATE(sub)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895444"></a>

## upb_MiniTableExtension_CType

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/extension.h, строка 34 · function

```
UPB_API_INLINE upb_CType upb_MiniTableExtension_CType(const struct upb_MiniTableExtension * e)
```

AST · строки 34–36

```
35 Возвращает upb_MiniTableField_CType(&e->UPB_PRIVATE(field))
```

<a id="sym-1895445"></a>

## upb_MiniTableExtension_Number

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/extension.h, строка 39 · function

```
UPB_API_INLINE uint32_t upb_MiniTableExtension_Number(const struct upb_MiniTableExtension * e)
```

AST · строки 39–41

```
40 Возвращает e->UPB_PRIVATE(field).UPB_ONLYBITS(number)
```

<a id="sym-1895446"></a>

## upb_MiniTableExtension_GetSubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/extension.h, строка 43 · function

```
UPB_API_INLINE const struct upb_MiniTable * upb_MiniTableExtension_GetSubMessage(const struct upb_MiniTableExtension * e)
```

AST · строки 43–49

```
45 Если (upb_MiniTableExtension_CType(e) != kUpb_CType_Message)
46   Возвращает NULL
48 Возвращает upb_MiniTableSub_Message(e->UPB_PRIVATE(sub))
```

<a id="sym-1895447"></a>

## upb_MiniTableExtension_SetSubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/extension.h, строка 51 · function

```
UPB_API_INLINE void upb_MiniTableExtension_SetSubMessage(struct upb_MiniTableExtension * e,const struct upb_MiniTable * m)
```

AST · строки 51–54

```
53 Записывает в e->UPB_PRIVATE(sub).UPB_PRIVATE(submsg) значение m
```

<a id="sym-1895448"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/extension.h, строка 56 · function

```
UPB_INLINE upb_FieldRep UPB_PRIVATE(_upb_MiniTableExtension_GetRep)
```

AST · строки 56–59

```
58 Возвращает UPB_PRIVATE(_upb_MiniTableField_GetRep)(&e->UPB_PRIVATE(field))
```

<a id="sym-1895449"></a>

## upb_MiniTableField::UPB_ONLYBITS

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 22 · prototype

```
uint32_t upb_MiniTableField::UPB_ONLYBITS(number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895450"></a>

## upb_MiniTableField::UPB_ONLYBITS

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 23 · prototype

```
uint16_t upb_MiniTableField::UPB_ONLYBITS(offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895451"></a>

## upb_MiniTableField::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 28 · prototype

```
uint16_t upb_MiniTableField::UPB_PRIVATE(submsg_index)
```

Комментарий исходника

```
Indexes into `upb_MiniTable.subs`
Will be set to `kUpb_NoSub` if `descriptortype` != MESSAGE/GROUP/ENUM
```

<a id="sym-1895452"></a>

## upb_MiniTableField::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 30 · prototype

```
uint8_t upb_MiniTableField::UPB_PRIVATE(descriptortype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895453"></a>

## upb_MiniTableField::UPB_ONLYBITS

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 33 · prototype

```
uint8_t upb_MiniTableField::UPB_ONLYBITS(mode)
```

Комментарий исходника

```
upb_FieldMode | upb_LabelFlags | (upb_FieldRep << kUpb_FieldRep_Shift)
```

<a id="sym-1895454"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 78 · function

```
UPB_INLINE upb_FieldMode UPB_PRIVATE(_upb_MiniTableField_Mode)
```

AST · строки 78–80

```
79 Возвращает (upb_FieldMode)(f->UPB_ONLYBITS(mode) & kUpb_FieldMode_Mask)
```

<a id="sym-1895455"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 83 · function

```
UPB_INLINE upb_FieldRep UPB_PRIVATE(_upb_MiniTableField_GetRep)
```

AST · строки 83–85

```
84 Возвращает (upb_FieldRep)(f->UPB_ONLYBITS(mode) >> kUpb_FieldRep_Shift)
```

<a id="sym-1895456"></a>

## upb_MiniTableField_IsArray

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 87 · function

```
UPB_API_INLINE bool upb_MiniTableField_IsArray(const struct upb_MiniTableField * f)
```

AST · строки 87–90

```
89 Возвращает UPB_PRIVATE(_upb_MiniTableField_Mode)(f) == kUpb_FieldMode_Array
```

<a id="sym-1895457"></a>

## upb_MiniTableField_IsMap

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 92 · function

```
UPB_API_INLINE bool upb_MiniTableField_IsMap(const struct upb_MiniTableField * f)
```

AST · строки 92–95

```
94 Возвращает UPB_PRIVATE(_upb_MiniTableField_Mode)(f) == kUpb_FieldMode_Map
```

<a id="sym-1895458"></a>

## upb_MiniTableField_IsScalar

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 97 · function

```
UPB_API_INLINE bool upb_MiniTableField_IsScalar(const struct upb_MiniTableField * f)
```

AST · строки 97–100

```
99 Возвращает UPB_PRIVATE(_upb_MiniTableField_Mode)(f) == kUpb_FieldMode_Scalar
```

<a id="sym-1895459"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 102 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_MiniTableField_IsAlternate)
```

AST · строки 102–105

```
104 Возвращает (f->UPB_ONLYBITS(mode) & kUpb_LabelFlags_IsAlternate) != 0
```

<a id="sym-1895460"></a>

## upb_MiniTableField_IsExtension

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 107 · function

```
UPB_API_INLINE bool upb_MiniTableField_IsExtension(const struct upb_MiniTableField * f)
```

AST · строки 107–110

```
109 Возвращает (f->UPB_ONLYBITS(mode) & kUpb_LabelFlags_IsExtension) != 0
```

<a id="sym-1895461"></a>

## upb_MiniTableField_IsPacked

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 112 · function

```
UPB_API_INLINE bool upb_MiniTableField_IsPacked(const struct upb_MiniTableField * f)
```

AST · строки 112–115

```
114 Возвращает (f->UPB_ONLYBITS(mode) & kUpb_LabelFlags_IsPacked) != 0
```

<a id="sym-1895462"></a>

## upb_MiniTableField_Type

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 118 · function

```
UPB_API_INLINE upb_FieldType upb_MiniTableField_Type(const struct upb_MiniTableField * f)
```

AST · строки 118–126

```
119 Объявляет — const upb_FieldType type = (upb_FieldType)f->UPB_PRIVATE(descriptortype);
120 Если (UPB_PRIVATE(_upb_MiniTableField_IsAlternate)(f))
121   Если (type == kUpb_FieldType_Int32)
121     Возвращает kUpb_FieldType_Enum
122   Если (type == kUpb_FieldType_Bytes)
122     Возвращает kUpb_FieldType_String
123   Вызывает UPB_ASSERT(false)
125 Возвращает type
```

<a id="sym-1895463"></a>

## upb_MiniTableField_CType

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 129 · function

```
UPB_API_INLINE upb_CType upb_MiniTableField_CType(const struct upb_MiniTableField * f)
```

AST · строки 129–131

```
130 Возвращает upb_FieldType_CType(upb_MiniTableField_Type(f))
```

<a id="sym-1895464"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 133 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_MiniTableField_HasHasbit)
```

Результат определяет оператор > для левого операнда f->presence и правого операнда 0.

AST · строки 133–136

```
135 Возвращает f->presence > 0
```

<a id="sym-1895465"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 138 · function

```
UPB_INLINE char UPB_PRIVATE(_upb_MiniTableField_HasbitMask)
```

AST · строки 138–143

```
140 Вызывает UPB_ASSERT(UPB_PRIVATE(_upb_MiniTableField_HasHasbit)(f))
141 Объявляет — const size_t index = f->presence;
142 Возвращает 1 << (index % 8)
```

<a id="sym-1895466"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 145 · function

```
UPB_INLINE size_t UPB_PRIVATE(_upb_MiniTableField_HasbitOffset)
```

AST · строки 145–150

```
147 Вызывает UPB_ASSERT(UPB_PRIVATE(_upb_MiniTableField_HasHasbit)(f))
148 Объявляет — const size_t index = f->presence;
149 Возвращает index / 8
```

<a id="sym-1895467"></a>

## upb_MiniTableField_IsClosedEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 152 · function

```
UPB_API_INLINE bool upb_MiniTableField_IsClosedEnum(const struct upb_MiniTableField * f)
```

AST · строки 152–155

```
154 Возвращает f->UPB_PRIVATE(descriptortype) == kUpb_FieldType_Enum
```

<a id="sym-1895468"></a>

## upb_MiniTableField_IsInOneof

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 157 · function

```
UPB_API_INLINE bool upb_MiniTableField_IsInOneof(const struct upb_MiniTableField * f)
```

Результат определяет оператор < для левого операнда f->presence и правого операнда 0.

AST · строки 157–160

```
159 Возвращает f->presence < 0
```

<a id="sym-1895469"></a>

## upb_MiniTableField_IsSubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 162 · function

```
UPB_API_INLINE bool upb_MiniTableField_IsSubMessage(const struct upb_MiniTableField * f)
```

AST · строки 162–166

```
164 Возвращает f->UPB_PRIVATE(descriptortype) == kUpb_FieldType_Message || f->UPB_PRIVATE(descriptortype) == kUpb_FieldType_Group
```

<a id="sym-1895470"></a>

## upb_MiniTableField_HasPresence

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 168 · function

```
UPB_API_INLINE bool upb_MiniTableField_HasPresence(const struct upb_MiniTableField * f)
```

AST · строки 168–175

```
170 Если (upb_MiniTableField_IsExtension(f))
171   Возвращает upb_MiniTableField_IsScalar(f)
172 Иначе
173   Возвращает f->presence != 0
```

<a id="sym-1895471"></a>

## upb_MiniTableField_Number

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 178 · function

```
UPB_API_INLINE uint32_t upb_MiniTableField_Number(const struct upb_MiniTableField * f)
```

Возвращает результат f->UPB_ONLYBITS с аргументами number. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает f->UPB_ONLYBITS(number)
```

<a id="sym-1895472"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 183 · function

```
UPB_INLINE uint16_t UPB_PRIVATE(_upb_MiniTableField_Offset)
```

Возвращает результат f->UPB_ONLYBITS с аргументами offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает f->UPB_ONLYBITS(offset)
```

<a id="sym-1895473"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 187 · function

```
UPB_INLINE size_t UPB_PRIVATE(_upb_MiniTableField_OneofOffset)
```

AST · строки 187–191

```
189 Вызывает UPB_ASSERT(upb_MiniTableField_IsInOneof(f))
190 Возвращает ~(ptrdiff_t)f->presence
```

<a id="sym-1895474"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 193 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_MiniTableField_CheckIsArray)
```

AST · строки 193–199

```
195 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_NativePointer)
197 Вызывает UPB_ASSUME(upb_MiniTableField_IsArray(f))
198 Вызывает UPB_ASSUME(f->presence == 0)
```

<a id="sym-1895475"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 201 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_MiniTableField_CheckIsMap)
```

AST · строки 201–207

```
203 Вызывает UPB_ASSUME(UPB_PRIVATE(_upb_MiniTableField_GetRep)(f) == kUpb_FieldRep_NativePointer)
205 Вызывает UPB_ASSUME(upb_MiniTableField_IsMap(f))
206 Вызывает UPB_ASSUME(f->presence == 0)
```

<a id="sym-1895476"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/field.h, строка 209 · function

```
UPB_INLINE size_t UPB_PRIVATE(_upb_MiniTableField_ElemSizeLg2)
```

AST · строки 209–213

```
211 Объявляет — const upb_FieldType field_type = upb_MiniTableField_Type(f);
212 Возвращает UPB_PRIVATE(_upb_FieldType_SizeLg2)(field_type)
```

<a id="sym-1895477"></a>

## upb_MiniTableFile::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 15 · prototype

```
const struct upb_MiniTable ** upb_MiniTableFile::UPB_PRIVATE(msgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895478"></a>

## upb_MiniTableFile::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 16 · prototype

```
const struct upb_MiniTableEnum ** upb_MiniTableFile::UPB_PRIVATE(enums)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895479"></a>

## upb_MiniTableFile::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 17 · prototype

```
const struct upb_MiniTableExtension ** upb_MiniTableFile::UPB_PRIVATE(exts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895480"></a>

## upb_MiniTableFile::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 18 · prototype

```
int upb_MiniTableFile::UPB_PRIVATE(msg_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895481"></a>

## upb_MiniTableFile::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 19 · prototype

```
int upb_MiniTableFile::UPB_PRIVATE(enum_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895482"></a>

## upb_MiniTableFile::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 20 · prototype

```
int upb_MiniTableFile::UPB_PRIVATE(ext_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895483"></a>

## upb_MiniTableFile_EnumCount

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 27 · function

```
UPB_API_INLINE int upb_MiniTableFile_EnumCount(const struct upb_MiniTableFile * f)
```

Возвращает результат f->UPB_PRIVATE с аргументами enum_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает f->UPB_PRIVATE(enum_count)
```

<a id="sym-1895484"></a>

## upb_MiniTableFile_ExtensionCount

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 32 · function

```
UPB_API_INLINE int upb_MiniTableFile_ExtensionCount(const struct upb_MiniTableFile * f)
```

Возвращает результат f->UPB_PRIVATE с аргументами ext_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает f->UPB_PRIVATE(ext_count)
```

<a id="sym-1895485"></a>

## upb_MiniTableFile_MessageCount

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 37 · function

```
UPB_API_INLINE int upb_MiniTableFile_MessageCount(const struct upb_MiniTableFile * f)
```

Возвращает результат f->UPB_PRIVATE с аргументами msg_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает f->UPB_PRIVATE(msg_count)
```

<a id="sym-1895486"></a>

## upb_MiniTableFile_Enum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 42 · function

```
UPB_API_INLINE const struct upb_MiniTableEnum * upb_MiniTableFile_Enum(const struct upb_MiniTableFile * f,int i)
```

AST · строки 42–46

```
44 Вызывает UPB_ASSERT(i < f->UPB_PRIVATE(enum_count))
45 Возвращает f->UPB_PRIVATE(enums)[i]
```

<a id="sym-1895487"></a>

## upb_MiniTableFile_Extension

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 48 · function

```
UPB_API_INLINE const struct upb_MiniTableExtension * upb_MiniTableFile_Extension(const struct upb_MiniTableFile * f,int i)
```

AST · строки 48–52

```
50 Вызывает UPB_ASSERT(i < f->UPB_PRIVATE(ext_count))
51 Возвращает f->UPB_PRIVATE(exts)[i]
```

<a id="sym-1895488"></a>

## upb_MiniTableFile_Message

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/file.h, строка 54 · function

```
UPB_API_INLINE const struct upb_MiniTable * upb_MiniTableFile_Message(const struct upb_MiniTableFile * f,int i)
```

AST · строки 54–58

```
56 Вызывает UPB_ASSERT(i < f->UPB_PRIVATE(msg_count))
57 Возвращает f->UPB_PRIVATE(msgs)[i]
```

<a id="sym-1895489"></a>

## upb_MiniTable::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 49 · prototype

```
const upb_MiniTableSubInternal * upb_MiniTable::UPB_PRIVATE(subs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895490"></a>

## upb_MiniTable::UPB_ONLYBITS

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 50 · prototype

```
const struct upb_MiniTableField * upb_MiniTable::UPB_ONLYBITS(fields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895491"></a>

## upb_MiniTable::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 54 · prototype

```
uint16_t upb_MiniTable::UPB_PRIVATE(size)
```

Комментарий исходника

```
Must be aligned to sizeof(void*). Doesn't include internal members like
unknown fields, extension dict, pointer to msglayout, etc.
```

<a id="sym-1895492"></a>

## upb_MiniTable::UPB_ONLYBITS

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 56 · prototype

```
uint16_t upb_MiniTable::UPB_ONLYBITS(field_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895493"></a>

## upb_MiniTable::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 58 · prototype

```
uint8_t upb_MiniTable::UPB_PRIVATE(ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895494"></a>

## upb_MiniTable::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 59 · prototype

```
uint8_t upb_MiniTable::UPB_PRIVATE(dense_below)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895495"></a>

## upb_MiniTable::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 60 · prototype

```
uint8_t upb_MiniTable::UPB_PRIVATE(table_mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895496"></a>

## upb_MiniTable::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 61 · prototype

```
uint8_t upb_MiniTable::UPB_PRIVATE(required_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895497"></a>

## upb_MiniTable::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 64 · prototype

```
const char * upb_MiniTable::UPB_PRIVATE(full_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895498"></a>

## upb_MiniTable::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 71 · prototype

```
_upb_FastTable_Entry upb_MiniTable::UPB_PRIVATE(fasttable)
```

Комментарий исходника

```
To statically initialize the tables of variable length, we need a flexible
array member, and we need to compile in gnu99 mode (constant initialization
of flexible array members is a GNU extension, not in C99 unfortunately.
```

<a id="sym-1895499"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 80 · function

```
UPB_INLINE const struct upb_MiniTable * UPB_PRIVATE(_upb_MiniTable_StrongReference)
```

AST · строки 80–89

```
82 Ветка препроцессора — #if defined(__GNUC__)
83   Операция — __asm__("" : : "r"(mt))
84   Ветка препроцессора — #else
85     Объявляет — const struct upb_MiniTable* volatile unused = mt;
86     Операция — (void)&unused
88 Возвращает mt
```

<a id="sym-1895500"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 91 · function

```
UPB_INLINE const struct upb_MiniTable * UPB_PRIVATE(_upb_MiniTable_Empty)
```

AST · строки 91–95

```
92 Объявляет — extern const struct upb_MiniTable UPB_PRIVATE(_kUpb_MiniTable_Empty);
94 Возвращает &UPB_PRIVATE(_kUpb_MiniTable_Empty)
```

<a id="sym-1895501"></a>

## upb_MiniTable_FieldCount

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 97 · function

```
UPB_API_INLINE int upb_MiniTable_FieldCount(const struct upb_MiniTable * m)
```

Возвращает результат m->UPB_ONLYBITS с аргументами field_count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–99

```
98 Возвращает m->UPB_ONLYBITS(field_count)
```

<a id="sym-1895502"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 101 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_MiniTable_IsEmpty)
```

AST · строки 101–106

```
103 Объявляет — extern const struct upb_MiniTable UPB_PRIVATE(_kUpb_MiniTable_Empty);
105 Возвращает m == &UPB_PRIVATE(_kUpb_MiniTable_Empty)
```

<a id="sym-1895503"></a>

## upb_MiniTable_GetFieldByIndex

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 108 · function

```
UPB_API_INLINE const struct upb_MiniTableField * upb_MiniTable_GetFieldByIndex(const struct upb_MiniTable * m,uint32_t i)
```

AST · строки 108–111

```
110 Возвращает &m->UPB_ONLYBITS(fields)[i]
```

<a id="sym-1895504"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 113 · function

```
UPB_INLINE const struct upb_MiniTable * UPB_PRIVATE(_upb_MiniTable_GetSubTableByIndex)
```

AST · строки 113–117

```
116 Возвращает *m->UPB_PRIVATE(subs)[i].UPB_PRIVATE(submsg)
```

<a id="sym-1895505"></a>

## upb_MiniTable_SubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 119 · function

```
UPB_API_INLINE const struct upb_MiniTable * upb_MiniTable_SubMessage(const struct upb_MiniTable * m,const struct upb_MiniTableField * f)
```

AST · строки 119–126

```
121 Если (upb_MiniTableField_CType(f) != kUpb_CType_Message)
122   Возвращает NULL
124 Возвращает UPB_PRIVATE(_upb_MiniTable_GetSubTableByIndex)( m, f->UPB_PRIVATE(submsg_index))
```

<a id="sym-1895506"></a>

## upb_MiniTable_GetSubMessageTable

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 128 · function

```
UPB_API_INLINE const struct upb_MiniTable * upb_MiniTable_GetSubMessageTable(const struct upb_MiniTable * m,const struct upb_MiniTableField * f)
```

AST · строки 128–134

```
130 Вызывает UPB_ASSUME(upb_MiniTableField_CType(f) == kUpb_CType_Message)
131 Объявляет — const struct upb_MiniTable* ret = upb_MiniTable_SubMessage(m, f);
132 Вызывает UPB_ASSUME(ret)
133 Возвращает UPB_PRIVATE(_upb_MiniTable_IsEmpty)(ret) ? NULL : ret
```

<a id="sym-1895507"></a>

## upb_MiniTable_FieldIsLinked

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 136 · function

```
UPB_API_INLINE bool upb_MiniTable_FieldIsLinked(const struct upb_MiniTable * m,const struct upb_MiniTableField * f)
```

AST · строки 136–139

```
138 Возвращает upb_MiniTable_GetSubMessageTable(m, f) != NULL
```

<a id="sym-1895508"></a>

## upb_MiniTable_MapEntrySubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 141 · function

```
UPB_API_INLINE const struct upb_MiniTable * upb_MiniTable_MapEntrySubMessage(const struct upb_MiniTable * m,const struct upb_MiniTableField * f)
```

AST · строки 141–146

```
143 Вызывает UPB_ASSERT(upb_MiniTable_FieldIsLinked(m, f))
144 Вызывает UPB_ASSERT(upb_MiniTableField_IsMap(f))
145 Возвращает upb_MiniTable_SubMessage(m, f)
```

<a id="sym-1895509"></a>

## upb_MiniTable_GetSubEnumTable

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 148 · function

```
UPB_API_INLINE const struct upb_MiniTableEnum * upb_MiniTable_GetSubEnumTable(const struct upb_MiniTable * m,const struct upb_MiniTableField * f)
```

AST · строки 148–153

```
150 Вызывает UPB_ASSERT(upb_MiniTableField_CType(f) == kUpb_CType_Enum)
151 Возвращает m->UPB_PRIVATE(subs)[f->UPB_PRIVATE(submsg_index)].UPB_PRIVATE( subenum)
```

<a id="sym-1895510"></a>

## upb_MiniTable_MapKey

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 155 · function

```
UPB_API_INLINE const struct upb_MiniTableField * upb_MiniTable_MapKey(const struct upb_MiniTable * m)
```

AST · строки 155–161

```
157 Вызывает UPB_ASSERT(upb_MiniTable_FieldCount(m) == 2)
158 Объявляет — const struct upb_MiniTableField* f = upb_MiniTable_GetFieldByIndex(m, 0);
159 Вызывает UPB_ASSERT(upb_MiniTableField_Number(f) == 1)
160 Возвращает f
```

<a id="sym-1895511"></a>

## upb_MiniTable_MapValue

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 163 · function

```
UPB_API_INLINE const struct upb_MiniTableField * upb_MiniTable_MapValue(const struct upb_MiniTable * m)
```

AST · строки 163–169

```
165 Вызывает UPB_ASSERT(upb_MiniTable_FieldCount(m) == 2)
166 Объявляет — const struct upb_MiniTableField* f = upb_MiniTable_GetFieldByIndex(m, 1);
167 Вызывает UPB_ASSERT(upb_MiniTableField_Number(f) == 2)
168 Возвращает f
```

<a id="sym-1895512"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 177 · function

```
UPB_INLINE uint64_t UPB_PRIVATE(_upb_MiniTable_RequiredMask)
```

AST · строки 177–181

```
178 Объявляет — int n = m->UPB_PRIVATE(required_count);
179 Вызывает UPB_ASSERT(0 < n && n <= 64)
180 Возвращает (1ULL << n) - 1
```

<a id="sym-1895513"></a>

## upb_MiniTable_FullName

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 184 · function

```
UPB_INLINE const char * upb_MiniTable_FullName(const struct upb_MiniTable * mini_table)
```

Возвращает результат mini_table->UPB_PRIVATE с аргументами full_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает mini_table->UPB_PRIVATE(full_name)
```

<a id="sym-1895514"></a>

## upb_MiniTable_SetFullName

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/message.h, строка 191 · function

```
UPB_INLINE void upb_MiniTable_SetFullName(struct upb_MiniTable * mini_table,const char * full_name)
```

AST · строки 191–194

```
193 Записывает в mini_table->UPB_PRIVATE(full_name) значение full_name
```

<a id="sym-1895515"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/size_log2.h, строка 25 · function

```
UPB_INLINE int UPB_PRIVATE(_upb_CType_SizeLg2)
```

AST · строки 25–42

```
26 Объявляет — static const int8_t size[] = { 0, // kUpb_CType_Bool 2, // kUpb_CType_Float 2, // kUpb_CType_Int32 2, // kUpb_CType_UInt32 2, // kUpb_CType_Enum UPB_SIZE(2, 3), // kUpb_CType_Message 3, // kUpb_CType_Double 3, // kUpb_CType_Int64 3, // kUpb_CType_UInt64 UPB_SIZE(3, 4), // kUpb_CType_String UPB_SIZE(3, 4), // kUpb_CType_Bytes };
41 Возвращает size[c_type - 1]
```

<a id="sym-1895516"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/size_log2.h, строка 45 · function

```
UPB_INLINE int UPB_PRIVATE(_upb_FieldType_SizeLg2)
```

AST · строки 45–69

```
46 Объявляет — static const int8_t size[] = { 3, // kUpb_FieldType_Double 2, // kUpb_FieldType_Float 3, // kUpb_FieldType_Int64 3, // kUpb_FieldType_UInt64 2, // kUpb_FieldType_Int32 3, // kUpb_FieldType_Fixed64 2, // kUpb_FieldType_Fixed32 0, // kUpb_FieldType_Bool UPB_SIZE(3, 4), // kUpb_FieldType_String UPB_SIZE(2, 3), // kUpb_FieldType_Group UPB_SIZE(2, 3), // kUpb_FieldType_Message UPB_SIZE(3, 4), // kUpb_FieldType_Bytes 2, // kUpb_FieldType_UInt32 2, // kUpb_FieldType_Enum 2, // kUpb_FieldType_SFixed32 3, // kUpb_FieldType_SFixed64 2, // kUpb_FieldType_SInt32 3, // kUpb_FieldType_SInt64 };
68 Возвращает size[field_type - 1]
```

<a id="sym-1895517"></a>

## __anon5d36bba7010a::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/sub.h, строка 15 · prototype

```
const struct upb_MiniTable * const * __anon5d36bba7010a::UPB_PRIVATE(submsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895518"></a>

## __anon5d36bba7010a::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/sub.h, строка 16 · prototype

```
const struct upb_MiniTableEnum * __anon5d36bba7010a::UPB_PRIVATE(subenum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895519"></a>

## upb_MiniTableSub::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/sub.h, строка 20 · prototype

```
const struct upb_MiniTable * upb_MiniTableSub::UPB_PRIVATE(submsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895520"></a>

## upb_MiniTableSub::UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/sub.h, строка 21 · prototype

```
const struct upb_MiniTableEnum * upb_MiniTableSub::UPB_PRIVATE(subenum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895521"></a>

## upb_MiniTableSub_FromEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/sub.h, строка 28 · function

```
UPB_API_INLINE union upb_MiniTableSub upb_MiniTableSub_FromEnum(const struct upb_MiniTableEnum * subenum)
```

AST · строки 28–33

```
30 Объявляет — union upb_MiniTableSub out;
31 Записывает в out.UPB_PRIVATE(subenum) значение subenum
32 Возвращает out
```

<a id="sym-1895522"></a>

## upb_MiniTableSub_FromMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/sub.h, строка 35 · function

```
UPB_API_INLINE union upb_MiniTableSub upb_MiniTableSub_FromMessage(const struct upb_MiniTable * submsg)
```

AST · строки 35–40

```
37 Объявляет — union upb_MiniTableSub out;
38 Записывает в out.UPB_PRIVATE(submsg) значение submsg
39 Возвращает out
```

<a id="sym-1895523"></a>

## upb_MiniTableSub_Enum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/sub.h, строка 42 · function

```
UPB_API_INLINE const struct upb_MiniTableEnum * upb_MiniTableSub_Enum(const union upb_MiniTableSub sub)
```

Возвращает результат sub.UPB_PRIVATE с аргументами subenum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает sub.UPB_PRIVATE(subenum)
```

<a id="sym-1895524"></a>

## upb_MiniTableSub_Message

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/internal/sub.h, строка 47 · function

```
UPB_API_INLINE const struct upb_MiniTable * upb_MiniTableSub_Message(const union upb_MiniTableSub sub)
```

Возвращает результат sub.UPB_PRIVATE с аргументами submsg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает sub.UPB_PRIVATE(submsg)
```

<a id="sym-1895525"></a>

## upb_MiniTable_FindFieldByNumber

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 24 · prototype

```
UPB_API const upb_MiniTableField * upb_MiniTable_FindFieldByNumber(const upb_MiniTable * m,uint32_t number)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 133](symbols-1896.md#sym-1895165)

<a id="sym-1895526"></a>

## upb_MiniTable_GetFieldByIndex

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 27 · prototype

```
UPB_API_INLINE const upb_MiniTableField * upb_MiniTable_GetFieldByIndex(const upb_MiniTable * m,uint32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895527"></a>

## upb_MiniTable_FieldCount

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 30 · prototype

```
UPB_API_INLINE int upb_MiniTable_FieldCount(const upb_MiniTable * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895528"></a>

## upb_MiniTable_GetSubMessageTable

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 34 · prototype

```
UPB_API_INLINE const upb_MiniTable * upb_MiniTable_GetSubMessageTable(const upb_MiniTable * m,const upb_MiniTableField * f)
```

Комментарий исходника

```
DEPRECATED: use upb_MiniTable_SubMessage() instead
Returns the MiniTable for a message field, NULL if the field is unlinked.
```

<a id="sym-1895529"></a>

## upb_MiniTable_SubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 44 · prototype

```
UPB_API_INLINE const upb_MiniTable * upb_MiniTable_SubMessage(const upb_MiniTable * m,const upb_MiniTableField * f)
```

Комментарий исходника

```
Returns the MiniTable for a message field if it is a submessage, otherwise
returns NULL.

WARNING: if dynamic tree shaking is in use, the return value may be the
"empty", zero-field placeholder message instead of the real message type.
If the message is later linked, this function will begin returning the real
message type.
```

<a id="sym-1895530"></a>

## upb_MiniTable_MapEntrySubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 48 · prototype

```
UPB_API_INLINE const upb_MiniTable * upb_MiniTable_MapEntrySubMessage(const upb_MiniTable * m,const upb_MiniTableField * f)
```

Комментарий исходника

```
Returns the MiniTable for a map field.  The given field must refer to a map.
```

<a id="sym-1895531"></a>

## upb_MiniTable_GetSubEnumTable

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 52 · prototype

```
UPB_API_INLINE const upb_MiniTableEnum * upb_MiniTable_GetSubEnumTable(const upb_MiniTable * m,const upb_MiniTableField * f)
```

Комментарий исходника

```
Returns the MiniTableEnum for a message field, NULL if the field is unlinked.
```

<a id="sym-1895532"></a>

## upb_MiniTable_MapKey

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 56 · prototype

```
UPB_API_INLINE const upb_MiniTableField * upb_MiniTable_MapKey(const upb_MiniTable * m)
```

Комментарий исходника

```
Returns the MiniTableField for the key of a map.
```

<a id="sym-1895533"></a>

## upb_MiniTable_MapValue

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 60 · prototype

```
UPB_API_INLINE const upb_MiniTableField * upb_MiniTable_MapValue(const upb_MiniTable * m)
```

Комментарий исходника

```
Returns the MiniTableField for the value of a map.
```

<a id="sym-1895534"></a>

## upb_MiniTable_FieldIsLinked

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 65 · prototype

```
UPB_API_INLINE bool upb_MiniTable_FieldIsLinked(const upb_MiniTable * m,const upb_MiniTableField * f)
```

Комментарий исходника

```
Returns true if this MiniTable field is linked to a MiniTable for the
sub-message.
```

<a id="sym-1895535"></a>

## upb_MiniTable_GetOneof

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 78 · prototype

```
const upb_MiniTableField * upb_MiniTable_GetOneof(const upb_MiniTable * m,const upb_MiniTableField * f)
```

Комментарий исходника

```
If this field is in a oneof, returns the first field in the oneof.

Otherwise returns NULL.

Usage:
const upb_MiniTableField* field = upb_MiniTable_GetOneof(m, f);
do {
..
} while (upb_MiniTable_NextOneofField(m, &field);
```

<a id="sym-1895536"></a>

## upb_MiniTable_NextOneofField

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/message.h, строка 86 · prototype

```
bool upb_MiniTable_NextOneofField(const upb_MiniTable * m,const upb_MiniTableField ** f)
```

Комментарий исходника

```
Iterates to the next field in the oneof. If this is the last field in the
oneof, returns false. The ordering of fields in the oneof is not
guaranteed.
REQUIRES: |f| is the field initialized by upb_MiniTable_GetOneof and updated
by prior upb_MiniTable_NextOneofField calls.
```

<a id="sym-1895537"></a>

## upb_MiniTableSub_FromEnum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/sub.h, строка 27 · prototype

```
UPB_API_INLINE upb_MiniTableSub upb_MiniTableSub_FromEnum(const upb_MiniTableEnum * subenum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895538"></a>

## upb_MiniTableSub_FromMessage

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/sub.h, строка 30 · prototype

```
UPB_API_INLINE upb_MiniTableSub upb_MiniTableSub_FromMessage(const upb_MiniTable * submsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895539"></a>

## upb_MiniTableSub_Enum

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/sub.h, строка 34 · prototype

```
UPB_API_INLINE const upb_MiniTableEnum * upb_MiniTableSub_Enum(upb_MiniTableSub sub)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895540"></a>

## upb_MiniTableSub_Message

Source/ThirdParty/Protobuf/30.0/include/upb/mini_table/sub.h, строка 37 · prototype

```
UPB_API_INLINE const upb_MiniTable * upb_MiniTableSub_Message(upb_MiniTableSub sub)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 48](symbols-1896.md#sym-1895446)

<a id="sym-1895541"></a>

## upb_Atomic_LoadMsc

Source/ThirdParty/Protobuf/30.0/include/upb/port/atomic.h, строка 50 · function

```
uintptr_t upb_Atomic_LoadMsc(uint64_t volatile * addr)
```

Возвращает результат _InterlockedCompareExchange64 с аргументами addr, 0xDEADC0DEBAADF00D, 0xDEADC0DEBAADF00D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–55

```
53 Возвращает _InterlockedCompareExchange64(addr, 0xDEADC0DEBAADF00D, 0xDEADC0DEBAADF00D)
```

<a id="sym-1895542"></a>

## upb_Atomic_CompareExchangeMscP

Source/ThirdParty/Protobuf/30.0/include/upb/port/atomic.h, строка 82 · function

```
bool upb_Atomic_CompareExchangeMscP(uint64_t volatile * addr,uint64_t * expected,uint64_t desired)
```

AST · строки 82–93

```
85 Объявляет — uint64_t expect_val = *expected;
86 Объявляет — uint64_t actual_val = _InterlockedCompareExchange64(addr, desired, expect_val);
88 Если (expect_val != actual_val)
89   Записывает в *expected значение actual_val
90   Возвращает false
92 Возвращает true
```

<a id="sym-1895543"></a>

## upb_Atomic_LoadMsc

Source/ThirdParty/Protobuf/30.0/include/upb/port/atomic.h, строка 111 · function

```
uintptr_t upb_Atomic_LoadMsc(uint32_t volatile * addr)
```

Возвращает результат _InterlockedCompareExchange с аргументами addr, 0xDEADC0DE, 0xDEADC0DE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–115

```
114 Возвращает _InterlockedCompareExchange(addr, 0xDEADC0DE, 0xDEADC0DE)
```

<a id="sym-1895544"></a>

## upb_Atomic_CompareExchangeMscP

Source/ThirdParty/Protobuf/30.0/include/upb/port/atomic.h, строка 140 · function

```
bool upb_Atomic_CompareExchangeMscP(uint32_t volatile * addr,uint32_t * expected,uint32_t desired)
```

AST · строки 140–150

```
143 Объявляет — uint32_t expect_val = *expected;
144 Объявляет — uint32_t actual_val = _InterlockedCompareExchange(addr, desired, expect_val);
145 Если (expect_val != actual_val)
146   Записывает в *expected значение actual_val
147   Возвращает false
149 Возвращает true
```

<a id="sym-1895545"></a>

## _upb_NonAtomic_Exchange

Source/ThirdParty/Protobuf/30.0/include/upb/port/atomic.h, строка 176 · function

```
UPB_INLINE void * _upb_NonAtomic_Exchange(void * addr,void * value)
```

AST · строки 176–181

```
177 Объявляет — void* old;
178 Вызывает memcpy(&old, addr, sizeof(value))
179 Вызывает memcpy(addr, &value, sizeof(value))
180 Возвращает old
```

<a id="sym-1895546"></a>

## _upb_NonAtomic_CompareExchangeStrongP

Source/ThirdParty/Protobuf/30.0/include/upb/port/atomic.h, строка 186 · function

```
UPB_INLINE bool _upb_NonAtomic_CompareExchangeStrongP(void * addr,void * expected,void * desired)
```

AST · строки 186–196

```
189 Если (memcmp(addr, expected, sizeof(desired)) == 0)
190   Вызывает memcpy(addr, &desired, sizeof(desired))
191   Возвращает true
192 Иначе
193   Вызывает memcpy(expected, addr, sizeof(desired))
194   Возвращает false
```

<a id="sym-1895547"></a>

## _upb_vsnprintf

Source/ThirdParty/Protobuf/30.0/include/upb/port/vsnprintf_compat.h, строка 14 · function

```
UPB_INLINE int _upb_vsnprintf(char * buf,size_t size,const char * fmt,va_list ap)
```

AST · строки 14–26

```
16 Ветка препроцессора — #if defined(__MINGW64__) || defined(__MINGW32__) || defined(_MSC_VER)
19   Объявляет — int n = -1;
20   Если (size != 0)
20     Записывает в n значение _vsnprintf_s(buf, size, _TRUNCATE, fmt, ap)
21   Если (n == -1)
21     Записывает в n значение _vscprintf(fmt, ap)
22   Возвращает n
23   Ветка препроцессора — #else
24     Возвращает vsnprintf(buf, size, fmt, ap)
```

<a id="sym-1895548"></a>

## upb::FieldDefPtr::FieldDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 48 · function

```
upb::FieldDefPtr::FieldDefPtr()
```

AST · строки 48–48

```
48 Инициализирует — : ptr_(nullptr)
48 Пустое тело функции.
```

<a id="sym-1895549"></a>

## upb::FieldDefPtr::FieldDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 49 · function

```
upb::FieldDefPtr::FieldDefPtr(const upb_FieldDef * ptr)
```

AST · строки 49–49

```
49 Инициализирует — : ptr_(ptr)
49 Пустое тело функции.
```

<a id="sym-1895550"></a>

## upb::FieldDefPtr::ptr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 51 · function

```
const upb_FieldDef * upb::FieldDefPtr::ptr() const
```

AST · строки 51–51

```
51 Возвращает ptr_
```

<a id="sym-1895551"></a>

## upb::FieldDefPtr::file

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 57 · prototype

```
FileDefPtr upb::FieldDefPtr::file() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895707)

<a id="sym-1895552"></a>

## upb::FieldDefPtr::full_name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 58 · function

```
const char * upb::FieldDefPtr::full_name() const
```

Возвращает результат upb_FieldDef_FullName с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает upb_FieldDef_FullName(ptr_)
```

<a id="sym-1895553"></a>

## upb::FieldDefPtr::mini_table

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 60 · function

```
const upb_MiniTableField * upb::FieldDefPtr::mini_table() const
```

Возвращает результат upb_FieldDef_MiniTable с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает upb_FieldDef_MiniTable(ptr_)
```

<a id="sym-1895554"></a>

## upb::FieldDefPtr::MiniDescriptorEncode

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 64 · function

```
std::string upb::FieldDefPtr::MiniDescriptorEncode() const
```

AST · строки 64–69

```
65 Объявляет — upb::Arena arena;
66 Объявляет — upb_StringView md;
67 Вызывает upb_FieldDef_MiniDescriptorEncode(ptr_, arena.ptr(), &md)
68 Возвращает std::string(md.data, md.size)
```

<a id="sym-1895555"></a>

## upb::FieldDefPtr::UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 71 · function

```
const upb::FieldDefPtr::UPB_DESC(FieldOptions)
```

Возвращает результат upb_FieldDef_Options с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–73

```
72 Возвращает upb_FieldDef_Options(ptr_)
```

<a id="sym-1895556"></a>

## upb::FieldDefPtr::type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 75 · function

```
Type upb::FieldDefPtr::type() const
```

Возвращает результат upb_FieldDef_Type с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает upb_FieldDef_Type(ptr_)
```

<a id="sym-1895557"></a>

## upb::FieldDefPtr::ctype

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 76 · function

```
CType upb::FieldDefPtr::ctype() const
```

Возвращает результат upb_FieldDef_CType с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает upb_FieldDef_CType(ptr_)
```

<a id="sym-1895558"></a>

## upb::FieldDefPtr::label

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 77 · function

```
Label upb::FieldDefPtr::label() const
```

Возвращает результат upb_FieldDef_Label с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает upb_FieldDef_Label(ptr_)
```

<a id="sym-1895559"></a>

## upb::FieldDefPtr::name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 78 · function

```
const char * upb::FieldDefPtr::name() const
```

Возвращает результат upb_FieldDef_Name с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает upb_FieldDef_Name(ptr_)
```

<a id="sym-1895560"></a>

## upb::FieldDefPtr::json_name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 79 · function

```
const char * upb::FieldDefPtr::json_name() const
```

Возвращает результат upb_FieldDef_JsonName с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает upb_FieldDef_JsonName(ptr_)
```

<a id="sym-1895561"></a>

## upb::FieldDefPtr::number

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 80 · function

```
uint32_t upb::FieldDefPtr::number() const
```

Возвращает результат upb_FieldDef_Number с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает upb_FieldDef_Number(ptr_)
```

<a id="sym-1895562"></a>

## upb::FieldDefPtr::is_extension

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 81 · function

```
bool upb::FieldDefPtr::is_extension() const
```

Возвращает результат upb_FieldDef_IsExtension с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает upb_FieldDef_IsExtension(ptr_)
```

<a id="sym-1895563"></a>

## upb::FieldDefPtr::is_required

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 82 · function

```
bool upb::FieldDefPtr::is_required() const
```

Возвращает результат upb_FieldDef_IsRequired с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает upb_FieldDef_IsRequired(ptr_)
```

<a id="sym-1895564"></a>

## upb::FieldDefPtr::has_presence

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 83 · function

```
bool upb::FieldDefPtr::has_presence() const
```

Возвращает результат upb_FieldDef_HasPresence с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает upb_FieldDef_HasPresence(ptr_)
```

<a id="sym-1895565"></a>

## upb::FieldDefPtr::packed

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 90 · function

```
bool upb::FieldDefPtr::packed() const
```

Возвращает результат upb_FieldDef_IsPacked с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает upb_FieldDef_IsPacked(ptr_)
```

<a id="sym-1895566"></a>

## upb::FieldDefPtr::index

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 98 · function

```
uint32_t upb::FieldDefPtr::index() const
```

Возвращает результат upb_FieldDef_Index с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает upb_FieldDef_Index(ptr_)
```

<a id="sym-1895567"></a>

## upb::FieldDefPtr::layout_index

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 103 · function

```
uint32_t upb::FieldDefPtr::layout_index() const
```

Возвращает результат upb_FieldDef_LayoutIndex с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает upb_FieldDef_LayoutIndex(ptr_)
```

<a id="sym-1895568"></a>

## upb::FieldDefPtr::containing_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 107 · prototype

```
MessageDefPtr upb::FieldDefPtr::containing_type() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895713)

Комментарий исходника

```
The MessageDef to which this field belongs (for extensions, the extended
message).
```

<a id="sym-1895569"></a>

## upb::FieldDefPtr::extension_scope

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 111 · prototype

```
MessageDefPtr upb::FieldDefPtr::extension_scope() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895714)

Комментарий исходника

```
For extensions, the message the extension is declared inside, or NULL if
none.
```

<a id="sym-1895570"></a>

## upb::FieldDefPtr::containing_oneof

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 115 · prototype

```
OneofDefPtr upb::FieldDefPtr::containing_oneof() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895716)

Комментарий исходника

```
The OneofDef to which this field belongs, or NULL if this field is not part
of a oneof.
```

<a id="sym-1895571"></a>

## upb::FieldDefPtr::real_containing_oneof

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 116 · prototype

```
OneofDefPtr upb::FieldDefPtr::real_containing_oneof() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895717)

<a id="sym-1895572"></a>

## upb::FieldDefPtr::IsEnum

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 119 · function

```
bool upb::FieldDefPtr::IsEnum() const
```

Возвращает результат upb_FieldDef_IsEnum с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает upb_FieldDef_IsEnum(ptr_)
```

<a id="sym-1895573"></a>

## upb::FieldDefPtr::IsSubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 120 · function

```
bool upb::FieldDefPtr::IsSubMessage() const
```

Возвращает результат upb_FieldDef_IsSubMessage с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает upb_FieldDef_IsSubMessage(ptr_)
```

<a id="sym-1895574"></a>

## upb::FieldDefPtr::IsString

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 121 · function

```
bool upb::FieldDefPtr::IsString() const
```

Возвращает результат upb_FieldDef_IsString с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает upb_FieldDef_IsString(ptr_)
```

<a id="sym-1895575"></a>

## upb::FieldDefPtr::IsSequence

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 122 · function

```
bool upb::FieldDefPtr::IsSequence() const
```

Возвращает результат upb_FieldDef_IsRepeated с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает upb_FieldDef_IsRepeated(ptr_)
```

<a id="sym-1895576"></a>

## upb::FieldDefPtr::IsPrimitive

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 123 · function

```
bool upb::FieldDefPtr::IsPrimitive() const
```

Возвращает результат upb_FieldDef_IsPrimitive с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает upb_FieldDef_IsPrimitive(ptr_)
```

<a id="sym-1895577"></a>

## upb::FieldDefPtr::IsMap

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 124 · function

```
bool upb::FieldDefPtr::IsMap() const
```

Возвращает результат upb_FieldDef_IsMap с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает upb_FieldDef_IsMap(ptr_)
```

<a id="sym-1895578"></a>

## upb::FieldDefPtr::default_value

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 126 · function

```
MessageValue upb::FieldDefPtr::default_value() const
```

Возвращает результат upb_FieldDef_Default с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает upb_FieldDef_Default(ptr_)
```

<a id="sym-1895579"></a>

## upb::FieldDefPtr::enum_subdef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 131 · prototype

```
EnumDefPtr upb::FieldDefPtr::enum_subdef() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895718)

Комментарий исходника

```
Returns the enum or submessage def for this field, if any.  The field's
type must match (ie. you may only call enum_subdef() for fields where
type() == kUpb_CType_Enum).
```

<a id="sym-1895580"></a>

## upb::FieldDefPtr::message_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 132 · prototype

```
MessageDefPtr upb::FieldDefPtr::message_type() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895712)

<a id="sym-1895581"></a>

## upb::FieldDefPtr::operator bool

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 134 · function

```
upb::FieldDefPtr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 134–134

```
134 Возвращает ptr_ != nullptr
```

<a id="sym-1895582"></a>

## upb::operator ==

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 136 · function

```
bool upb::operator ==(FieldDefPtr lhs,FieldDefPtr rhs)
```

Результат определяет оператор == для левого операнда lhs.ptr_ и правого операнда rhs.ptr_.

AST · строки 136–138

```
137 Возвращает lhs.ptr_ == rhs.ptr_
```

<a id="sym-1895583"></a>

## upb::operator !=

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 140 · function

```
bool upb::operator !=(FieldDefPtr lhs,FieldDefPtr rhs)
```

AST · строки 140–142

```
141 Возвращает !(lhs == rhs)
```

<a id="sym-1895584"></a>

## upb::OneofDefPtr::OneofDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 151 · function

```
upb::OneofDefPtr::OneofDefPtr()
```

AST · строки 151–151

```
151 Инициализирует — : ptr_(nullptr)
151 Пустое тело функции.
```

<a id="sym-1895585"></a>

## upb::OneofDefPtr::OneofDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 152 · function

```
upb::OneofDefPtr::OneofDefPtr(const upb_OneofDef * ptr)
```

AST · строки 152–152

```
152 Инициализирует — : ptr_(ptr)
152 Пустое тело функции.
```

<a id="sym-1895586"></a>

## upb::OneofDefPtr::ptr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 154 · function

```
const upb_OneofDef * upb::OneofDefPtr::ptr() const
```

AST · строки 154–154

```
154 Возвращает ptr_
```

<a id="sym-1895587"></a>

## upb::OneofDefPtr::operator bool

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 155 · function

```
upb::OneofDefPtr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 155–155

```
155 Возвращает ptr_ != nullptr
```

<a id="sym-1895588"></a>

## upb::OneofDefPtr::UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 157 · function

```
const upb::OneofDefPtr::UPB_DESC(OneofOptions)
```

Возвращает результат upb_OneofDef_Options с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 157–159

```
158 Возвращает upb_OneofDef_Options(ptr_)
```

<a id="sym-1895589"></a>

## upb::OneofDefPtr::containing_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 162 · prototype

```
MessageDefPtr upb::OneofDefPtr::containing_type() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895715)

Комментарий исходника

```
Returns the MessageDef that contains this OneofDef.
```

<a id="sym-1895590"></a>

## upb::OneofDefPtr::name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 165 · function

```
const char * upb::OneofDefPtr::name() const
```

Возвращает результат upb_OneofDef_Name с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает upb_OneofDef_Name(ptr_)
```

<a id="sym-1895591"></a>

## upb::OneofDefPtr::full_name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 166 · function

```
const char * upb::OneofDefPtr::full_name() const
```

Возвращает результат upb_OneofDef_FullName с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает upb_OneofDef_FullName(ptr_)
```

<a id="sym-1895592"></a>

## upb::OneofDefPtr::field_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 169 · function

```
int upb::OneofDefPtr::field_count() const
```

Возвращает результат upb_OneofDef_FieldCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает upb_OneofDef_FieldCount(ptr_)
```

<a id="sym-1895593"></a>

## upb::OneofDefPtr::field

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 170 · function

```
FieldDefPtr upb::OneofDefPtr::field(int i) const
```

AST · строки 170–172

```
171 Возвращает FieldDefPtr(upb_OneofDef_Field(ptr_, i))
```

<a id="sym-1895594"></a>

## upb::OneofDefPtr::FindFieldByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 175 · function

```
FieldDefPtr upb::OneofDefPtr::FindFieldByName(const char * name,size_t len) const
```

AST · строки 175–177

```
176 Возвращает FieldDefPtr(upb_OneofDef_LookupNameWithSize(ptr_, name, len))
```

<a id="sym-1895595"></a>

## upb::OneofDefPtr::FindFieldByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 178 · function

```
FieldDefPtr upb::OneofDefPtr::FindFieldByName(const char * name) const
```

AST · строки 178–180

```
179 Возвращает FieldDefPtr(upb_OneofDef_LookupName(ptr_, name))
```

<a id="sym-1895596"></a>

## upb::OneofDefPtr::FindFieldByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 183 · function

```
FieldDefPtr upb::OneofDefPtr::FindFieldByName(const T & str) const
```

AST · строки 183–185

```
184 Возвращает FindFieldByName(str.c_str(), str.size())
```

<a id="sym-1895597"></a>

## upb::OneofDefPtr::FindFieldByNumber

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 188 · function

```
FieldDefPtr upb::OneofDefPtr::FindFieldByNumber(uint32_t num) const
```

AST · строки 188–190

```
189 Возвращает FieldDefPtr(upb_OneofDef_LookupNumber(ptr_, num))
```

<a id="sym-1895598"></a>

## upb::MessageDefPtr::MessageDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 199 · function

```
upb::MessageDefPtr::MessageDefPtr()
```

AST · строки 199–199

```
199 Инициализирует — : ptr_(nullptr)
199 Пустое тело функции.
```

<a id="sym-1895599"></a>

## upb::MessageDefPtr::MessageDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 200 · function

```
upb::MessageDefPtr::MessageDefPtr(const upb_MessageDef * ptr)
```

AST · строки 200–200

```
200 Инициализирует — : ptr_(ptr)
200 Пустое тело функции.
```

<a id="sym-1895600"></a>

## upb::MessageDefPtr::UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 202 · function

```
const upb::MessageDefPtr::UPB_DESC(MessageOptions)
```

Возвращает результат upb_MessageDef_Options с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 202–204

```
203 Возвращает upb_MessageDef_Options(ptr_)
```

<a id="sym-1895601"></a>

## upb::MessageDefPtr::MiniDescriptorEncode

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 206 · function

```
std::string upb::MessageDefPtr::MiniDescriptorEncode() const
```

AST · строки 206–211

```
207 Объявляет — upb::Arena arena;
208 Объявляет — upb_StringView md;
209 Вызывает upb_MessageDef_MiniDescriptorEncode(ptr_, arena.ptr(), &md)
210 Возвращает std::string(md.data, md.size)
```

<a id="sym-1895602"></a>

## upb::MessageDefPtr::ptr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 213 · function

```
const upb_MessageDef * upb::MessageDefPtr::ptr() const
```

AST · строки 213–213

```
213 Возвращает ptr_
```

<a id="sym-1895603"></a>

## upb::MessageDefPtr::file

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 215 · prototype

```
FileDefPtr upb::MessageDefPtr::file() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895708)

<a id="sym-1895604"></a>

## upb::MessageDefPtr::full_name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 217 · function

```
const char * upb::MessageDefPtr::full_name() const
```

Возвращает результат upb_MessageDef_FullName с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает upb_MessageDef_FullName(ptr_)
```

<a id="sym-1895605"></a>

## upb::MessageDefPtr::name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 218 · function

```
const char * upb::MessageDefPtr::name() const
```

Возвращает результат upb_MessageDef_Name с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает upb_MessageDef_Name(ptr_)
```

<a id="sym-1895606"></a>

## upb::MessageDefPtr::containing_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 221 · prototype

```
MessageDefPtr upb::MessageDefPtr::containing_type() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895709)

Комментарий исходника

```
Returns the MessageDef that contains this MessageDef (or null).
```

<a id="sym-1895607"></a>

## upb::MessageDefPtr::mini_table

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 223 · function

```
const upb_MiniTable * upb::MessageDefPtr::mini_table() const
```

Возвращает результат upb_MessageDef_MiniTable с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает upb_MessageDef_MiniTable(ptr_)
```

<a id="sym-1895608"></a>

## upb::MessageDefPtr::field_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 228 · function

```
int upb::MessageDefPtr::field_count() const
```

Возвращает результат upb_MessageDef_FieldCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает upb_MessageDef_FieldCount(ptr_)
```

<a id="sym-1895609"></a>

## upb::MessageDefPtr::field

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 229 · function

```
FieldDefPtr upb::MessageDefPtr::field(int i) const
```

AST · строки 229–231

```
230 Возвращает FieldDefPtr(upb_MessageDef_Field(ptr_, i))
```

<a id="sym-1895610"></a>

## upb::MessageDefPtr::oneof_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 234 · function

```
int upb::MessageDefPtr::oneof_count() const
```

Возвращает результат upb_MessageDef_OneofCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает upb_MessageDef_OneofCount(ptr_)
```

<a id="sym-1895611"></a>

## upb::MessageDefPtr::real_oneof_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 235 · function

```
int upb::MessageDefPtr::real_oneof_count() const
```

Возвращает результат upb_MessageDef_RealOneofCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает upb_MessageDef_RealOneofCount(ptr_)
```

<a id="sym-1895612"></a>

## upb::MessageDefPtr::oneof

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 236 · function

```
OneofDefPtr upb::MessageDefPtr::oneof(int i) const
```

AST · строки 236–238

```
237 Возвращает OneofDefPtr(upb_MessageDef_Oneof(ptr_, i))
```

<a id="sym-1895613"></a>

## upb::MessageDefPtr::enum_type_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 240 · function

```
int upb::MessageDefPtr::enum_type_count() const
```

Возвращает результат upb_MessageDef_NestedEnumCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает upb_MessageDef_NestedEnumCount(ptr_)
```

<a id="sym-1895614"></a>

## upb::MessageDefPtr::enum_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 241 · prototype

```
EnumDefPtr upb::MessageDefPtr::enum_type(int i) const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895711)

<a id="sym-1895615"></a>

## upb::MessageDefPtr::nested_message_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 243 · function

```
int upb::MessageDefPtr::nested_message_count() const
```

Возвращает результат upb_MessageDef_NestedMessageCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–245

```
244 Возвращает upb_MessageDef_NestedMessageCount(ptr_)
```

<a id="sym-1895616"></a>

## upb::MessageDefPtr::nested_message

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 246 · function

```
MessageDefPtr upb::MessageDefPtr::nested_message(int i) const
```

AST · строки 246–248

```
247 Возвращает MessageDefPtr(upb_MessageDef_NestedMessage(ptr_, i))
```

<a id="sym-1895617"></a>

## upb::MessageDefPtr::nested_extension_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 250 · function

```
int upb::MessageDefPtr::nested_extension_count() const
```

Возвращает результат upb_MessageDef_NestedExtensionCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–252

```
251 Возвращает upb_MessageDef_NestedExtensionCount(ptr_)
```

<a id="sym-1895618"></a>

## upb::MessageDefPtr::nested_extension

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 253 · function

```
FieldDefPtr upb::MessageDefPtr::nested_extension(int i) const
```

AST · строки 253–255

```
254 Возвращает FieldDefPtr(upb_MessageDef_NestedExtension(ptr_, i))
```

<a id="sym-1895619"></a>

## upb::MessageDefPtr::extension_range_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 257 · function

```
int upb::MessageDefPtr::extension_range_count() const
```

Возвращает результат upb_MessageDef_ExtensionRangeCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–259

```
258 Возвращает upb_MessageDef_ExtensionRangeCount(ptr_)
```

<a id="sym-1895620"></a>

## upb::MessageDefPtr::syntax

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 261 · function

```
upb_Syntax upb::MessageDefPtr::syntax() const
```

Возвращает результат upb_MessageDef_Syntax с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает upb_MessageDef_Syntax(ptr_)
```

<a id="sym-1895621"></a>

## upb::MessageDefPtr::FindFieldByNumber

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 264 · function

```
FieldDefPtr upb::MessageDefPtr::FindFieldByNumber(uint32_t number) const
```

AST · строки 264–266

```
265 Возвращает FieldDefPtr(upb_MessageDef_FindFieldByNumber(ptr_, number))
```

<a id="sym-1895622"></a>

## upb::MessageDefPtr::FindFieldByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 267 · function

```
FieldDefPtr upb::MessageDefPtr::FindFieldByName(const char * name,size_t len) const
```

AST · строки 267–269

```
268 Возвращает FieldDefPtr(upb_MessageDef_FindFieldByNameWithSize(ptr_, name, len))
```

<a id="sym-1895623"></a>

## upb::MessageDefPtr::FindFieldByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 270 · function

```
FieldDefPtr upb::MessageDefPtr::FindFieldByName(const char * name) const
```

AST · строки 270–272

```
271 Возвращает FieldDefPtr(upb_MessageDef_FindFieldByName(ptr_, name))
```

<a id="sym-1895624"></a>

## upb::MessageDefPtr::FindFieldByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 275 · function

```
FieldDefPtr upb::MessageDefPtr::FindFieldByName(const T & str) const
```

AST · строки 275–277

```
276 Возвращает FindFieldByName(str.c_str(), str.size())
```

<a id="sym-1895625"></a>

## upb::MessageDefPtr::FindOneofByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 279 · function

```
OneofDefPtr upb::MessageDefPtr::FindOneofByName(const char * name,size_t len) const
```

AST · строки 279–281

```
280 Возвращает OneofDefPtr(upb_MessageDef_FindOneofByNameWithSize(ptr_, name, len))
```

<a id="sym-1895626"></a>

## upb::MessageDefPtr::FindOneofByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 283 · function

```
OneofDefPtr upb::MessageDefPtr::FindOneofByName(const char * name) const
```

AST · строки 283–285

```
284 Возвращает OneofDefPtr(upb_MessageDef_FindOneofByName(ptr_, name))
```

<a id="sym-1895627"></a>

## upb::MessageDefPtr::FindOneofByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 288 · function

```
OneofDefPtr upb::MessageDefPtr::FindOneofByName(const T & str) const
```

AST · строки 288–290

```
289 Возвращает FindOneofByName(str.c_str(), str.size())
```

<a id="sym-1895628"></a>

## upb::MessageDefPtr::mapentry

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 293 · function

```
bool upb::MessageDefPtr::mapentry() const
```

Возвращает результат upb_MessageDef_IsMapEntry с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает upb_MessageDef_IsMapEntry(ptr_)
```

<a id="sym-1895629"></a>

## upb::MessageDefPtr::map_key

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 295 · function

```
FieldDefPtr upb::MessageDefPtr::map_key() const
```

AST · строки 295–298

```
296 Если (!mapentry())
296   Возвращает FieldDefPtr()
297 Возвращает FieldDefPtr(upb_MessageDef_Field(ptr_, 0))
```

<a id="sym-1895630"></a>

## upb::MessageDefPtr::map_value

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 300 · function

```
FieldDefPtr upb::MessageDefPtr::map_value() const
```

AST · строки 300–303

```
301 Если (!mapentry())
301   Возвращает FieldDefPtr()
302 Возвращает FieldDefPtr(upb_MessageDef_Field(ptr_, 1))
```

<a id="sym-1895631"></a>

## upb::MessageDefPtr::wellknowntype

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 307 · function

```
upb_WellKnown upb::MessageDefPtr::wellknowntype() const
```

Возвращает результат upb_MessageDef_WellKnownType с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–309

```
308 Возвращает upb_MessageDef_WellKnownType(ptr_)
```

<a id="sym-1895632"></a>

## upb::MessageDefPtr::operator bool

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 311 · function

```
upb::MessageDefPtr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 311–311

```
311 Возвращает ptr_ != nullptr
```

<a id="sym-1895633"></a>

## upb::operator ==

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 313 · function

```
bool upb::operator ==(MessageDefPtr lhs,MessageDefPtr rhs)
```

Результат определяет оператор == для левого операнда lhs.ptr_ и правого операнда rhs.ptr_.

AST · строки 313–315

```
314 Возвращает lhs.ptr_ == rhs.ptr_
```

<a id="sym-1895634"></a>

## upb::operator !=

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 317 · function

```
bool upb::operator !=(MessageDefPtr lhs,MessageDefPtr rhs)
```

AST · строки 317–319

```
318 Возвращает !(lhs == rhs)
```

<a id="sym-1895635"></a>

## upb::MessageDefPtr::FieldIter::FieldIter

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 324 · function

```
upb::MessageDefPtr::FieldIter::FieldIter(const upb_MessageDef * m,int i)
```

AST · строки 324–324

```
324 Инициализирует — : m_(m), i_(i)
324 Пустое тело функции.
```

<a id="sym-1895636"></a>

## upb::MessageDefPtr::FieldIter::operator ++

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 325 · function

```
void upb::MessageDefPtr::FieldIter::operator ++()
```

AST · строки 325–325

```
325 Операция — i_++
```

<a id="sym-1895637"></a>

## upb::MessageDefPtr::FieldIter::operator *

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 327 · function

```
FieldDefPtr upb::MessageDefPtr::FieldIter::operator *()
```

AST · строки 327–329

```
328 Возвращает FieldDefPtr(upb_MessageDef_Field(m_, i_))
```

<a id="sym-1895638"></a>

## upb::MessageDefPtr::operator ==

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 331 · function

```
bool upb::MessageDefPtr::operator ==(FieldIter lhs,FieldIter rhs)
```

Результат определяет оператор == для левого операнда lhs.i_ и правого операнда rhs.i_.

AST · строки 331–333

```
332 Возвращает lhs.i_ == rhs.i_
```

<a id="sym-1895639"></a>

## upb::MessageDefPtr::operator !=

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 335 · function

```
bool upb::MessageDefPtr::operator !=(FieldIter lhs,FieldIter rhs)
```

AST · строки 335–337

```
336 Возвращает !(lhs == rhs)
```

<a id="sym-1895640"></a>

## upb::MessageDefPtr::FieldAccessor::FieldAccessor

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 346 · function

```
upb::MessageDefPtr::FieldAccessor::FieldAccessor(const upb_MessageDef * md)
```

AST · строки 346–346

```
346 Инициализирует — : md_(md)
346 Пустое тело функции.
```

<a id="sym-1895641"></a>

## upb::MessageDefPtr::FieldAccessor::begin

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 347 · function

```
FieldIter upb::MessageDefPtr::FieldAccessor::begin()
```

Возвращает результат FieldIter с аргументами md_, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает FieldIter(md_, 0)
```

<a id="sym-1895642"></a>

## upb::MessageDefPtr::FieldAccessor::end

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 348 · function

```
FieldIter upb::MessageDefPtr::FieldAccessor::end()
```

AST · строки 348–348

```
348 Возвращает FieldIter(md_, upb_MessageDef_FieldCount(md_))
```

<a id="sym-1895643"></a>

## upb::MessageDefPtr::OneofIter::OneofIter

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 356 · function

```
upb::MessageDefPtr::OneofIter::OneofIter(const upb_MessageDef * m,int i)
```

AST · строки 356–356

```
356 Инициализирует — : m_(m), i_(i)
356 Пустое тело функции.
```

<a id="sym-1895644"></a>

## upb::MessageDefPtr::OneofIter::operator ++

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 357 · function

```
void upb::MessageDefPtr::OneofIter::operator ++()
```

AST · строки 357–357

```
357 Операция — i_++
```

<a id="sym-1895645"></a>

## upb::MessageDefPtr::OneofIter::operator *

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 359 · function

```
OneofDefPtr upb::MessageDefPtr::OneofIter::operator *()
```

AST · строки 359–361

```
360 Возвращает OneofDefPtr(upb_MessageDef_Oneof(m_, i_))
```

<a id="sym-1895646"></a>

## upb::MessageDefPtr::operator ==

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 363 · function

```
bool upb::MessageDefPtr::operator ==(OneofIter lhs,OneofIter rhs)
```

Результат определяет оператор == для левого операнда lhs.i_ и правого операнда rhs.i_.

AST · строки 363–365

```
364 Возвращает lhs.i_ == rhs.i_
```

<a id="sym-1895647"></a>

## upb::MessageDefPtr::operator !=

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 367 · function

```
bool upb::MessageDefPtr::operator !=(OneofIter lhs,OneofIter rhs)
```

AST · строки 367–369

```
368 Возвращает !(lhs == rhs)
```

<a id="sym-1895648"></a>

## upb::MessageDefPtr::OneofAccessor::OneofAccessor

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 378 · function

```
upb::MessageDefPtr::OneofAccessor::OneofAccessor(const upb_MessageDef * md)
```

AST · строки 378–378

```
378 Инициализирует — : md_(md)
378 Пустое тело функции.
```

<a id="sym-1895649"></a>

## upb::MessageDefPtr::OneofAccessor::begin

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 379 · function

```
OneofIter upb::MessageDefPtr::OneofAccessor::begin()
```

Возвращает результат OneofIter с аргументами md_, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает OneofIter(md_, 0)
```

<a id="sym-1895650"></a>

## upb::MessageDefPtr::OneofAccessor::end

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 380 · function

```
OneofIter upb::MessageDefPtr::OneofAccessor::end()
```

AST · строки 380–380

```
380 Возвращает OneofIter(md_, upb_MessageDef_OneofCount(md_))
```

<a id="sym-1895651"></a>

## upb::MessageDefPtr::fields

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 387 · function

```
FieldAccessor upb::MessageDefPtr::fields() const
```

AST · строки 387–387

```
387 Возвращает FieldAccessor(ptr())
```

<a id="sym-1895652"></a>

## upb::MessageDefPtr::oneofs

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 388 · function

```
OneofAccessor upb::MessageDefPtr::oneofs() const
```

AST · строки 388–388

```
388 Возвращает OneofAccessor(ptr())
```

<a id="sym-1895653"></a>

## upb::EnumValDefPtr::EnumValDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 396 · function

```
upb::EnumValDefPtr::EnumValDefPtr()
```

AST · строки 396–396

```
396 Инициализирует — : ptr_(nullptr)
396 Пустое тело функции.
```

<a id="sym-1895654"></a>

## upb::EnumValDefPtr::EnumValDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 397 · function

```
upb::EnumValDefPtr::EnumValDefPtr(const upb_EnumValueDef * ptr)
```

AST · строки 397–397

```
397 Инициализирует — : ptr_(ptr)
397 Пустое тело функции.
```

<a id="sym-1895655"></a>

## upb::EnumValDefPtr::UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 399 · function

```
const upb::EnumValDefPtr::UPB_DESC(EnumValueOptions)
```

Возвращает результат upb_EnumValueDef_Options с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 399–401

```
400 Возвращает upb_EnumValueDef_Options(ptr_)
```

<a id="sym-1895656"></a>

## upb::EnumValDefPtr::number

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 403 · function

```
int32_t upb::EnumValDefPtr::number() const
```

Возвращает результат upb_EnumValueDef_Number с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает upb_EnumValueDef_Number(ptr_)
```

<a id="sym-1895657"></a>

## upb::EnumValDefPtr::full_name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 404 · function

```
const char * upb::EnumValDefPtr::full_name() const
```

Возвращает результат upb_EnumValueDef_FullName с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–404

```
404 Возвращает upb_EnumValueDef_FullName(ptr_)
```

<a id="sym-1895658"></a>

## upb::EnumValDefPtr::name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 405 · function

```
const char * upb::EnumValDefPtr::name() const
```

Возвращает результат upb_EnumValueDef_Name с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–405

```
405 Возвращает upb_EnumValueDef_Name(ptr_)
```

<a id="sym-1895659"></a>

## upb::EnumDefPtr::EnumDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 413 · function

```
upb::EnumDefPtr::EnumDefPtr()
```

AST · строки 413–413

```
413 Инициализирует — : ptr_(nullptr)
413 Пустое тело функции.
```

<a id="sym-1895660"></a>

## upb::EnumDefPtr::EnumDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 414 · function

```
upb::EnumDefPtr::EnumDefPtr(const upb_EnumDef * ptr)
```

AST · строки 414–414

```
414 Инициализирует — : ptr_(ptr)
414 Пустое тело функции.
```

<a id="sym-1895661"></a>

## upb::EnumDefPtr::UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 416 · function

```
const upb::EnumDefPtr::UPB_DESC(EnumOptions)
```

Возвращает результат upb_EnumDef_Options с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 416–418

```
417 Возвращает upb_EnumDef_Options(ptr_)
```

<a id="sym-1895662"></a>

## upb::EnumDefPtr::mini_table

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 420 · function

```
const upb_MiniTableEnum * upb::EnumDefPtr::mini_table() const
```

Возвращает результат _upb_EnumDef_MiniTable с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–422

```
421 Возвращает _upb_EnumDef_MiniTable(ptr_)
```

<a id="sym-1895663"></a>

## upb::EnumDefPtr::MiniDescriptorEncode

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 424 · function

```
std::string upb::EnumDefPtr::MiniDescriptorEncode() const
```

AST · строки 424–429

```
425 Объявляет — upb::Arena arena;
426 Объявляет — upb_StringView md;
427 Вызывает upb_EnumDef_MiniDescriptorEncode(ptr_, arena.ptr(), &md)
428 Возвращает std::string(md.data, md.size)
```

<a id="sym-1895664"></a>

## upb::EnumDefPtr::ptr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 431 · function

```
const upb_EnumDef * upb::EnumDefPtr::ptr() const
```

AST · строки 431–431

```
431 Возвращает ptr_
```

<a id="sym-1895665"></a>

## upb::EnumDefPtr::operator bool

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 432 · function

```
upb::EnumDefPtr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 432–432

```
432 Возвращает ptr_ != nullptr
```

<a id="sym-1895666"></a>

## upb::EnumDefPtr::file

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 434 · prototype

```
FileDefPtr upb::EnumDefPtr::file() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895706)

<a id="sym-1895667"></a>

## upb::EnumDefPtr::full_name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 435 · function

```
const char * upb::EnumDefPtr::full_name() const
```

Возвращает результат upb_EnumDef_FullName с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–435

```
435 Возвращает upb_EnumDef_FullName(ptr_)
```

<a id="sym-1895668"></a>

## upb::EnumDefPtr::name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 436 · function

```
const char * upb::EnumDefPtr::name() const
```

Возвращает результат upb_EnumDef_Name с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает upb_EnumDef_Name(ptr_)
```

<a id="sym-1895669"></a>

## upb::EnumDefPtr::is_closed

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 437 · function

```
bool upb::EnumDefPtr::is_closed() const
```

Возвращает результат upb_EnumDef_IsClosed с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–437

```
437 Возвращает upb_EnumDef_IsClosed(ptr_)
```

<a id="sym-1895670"></a>

## upb::EnumDefPtr::containing_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 440 · prototype

```
MessageDefPtr upb::EnumDefPtr::containing_type() const
```

[Разбор связанной реализации](symbols-1896.md#sym-1895710)

Комментарий исходника

```
Returns the MessageDef that contains this EnumDef (or null).
```

<a id="sym-1895671"></a>

## upb::EnumDefPtr::default_value

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 446 · function

```
int32_t upb::EnumDefPtr::default_value() const
```

Возвращает результат upb_EnumDef_Default с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–446

```
446 Возвращает upb_EnumDef_Default(ptr_)
```

<a id="sym-1895672"></a>

## upb::EnumDefPtr::value_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 451 · function

```
int upb::EnumDefPtr::value_count() const
```

Возвращает результат upb_EnumDef_ValueCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает upb_EnumDef_ValueCount(ptr_)
```

<a id="sym-1895673"></a>

## upb::EnumDefPtr::value

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 452 · function

```
EnumValDefPtr upb::EnumDefPtr::value(int i) const
```

AST · строки 452–454

```
453 Возвращает EnumValDefPtr(upb_EnumDef_Value(ptr_, i))
```

<a id="sym-1895674"></a>

## upb::EnumDefPtr::FindValueByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 457 · function

```
EnumValDefPtr upb::EnumDefPtr::FindValueByName(const char * name) const
```

AST · строки 457–459

```
458 Возвращает EnumValDefPtr(upb_EnumDef_FindValueByName(ptr_, name))
```

<a id="sym-1895675"></a>

## upb::EnumDefPtr::FindValueByNumber

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 464 · function

```
EnumValDefPtr upb::EnumDefPtr::FindValueByNumber(int32_t num) const
```

AST · строки 464–466

```
465 Возвращает EnumValDefPtr(upb_EnumDef_FindValueByNumber(ptr_, num))
```

<a id="sym-1895676"></a>

## upb::FileDefPtr::FileDefPtr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 478 · function

```
upb::FileDefPtr::FileDefPtr(const upb_FileDef * ptr)
```

AST · строки 478–478

```
478 Инициализирует — : ptr_(ptr)
478 Пустое тело функции.
```

<a id="sym-1895677"></a>

## upb::FileDefPtr::UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 480 · function

```
const upb::FileDefPtr::UPB_DESC(FileOptions)
```

Возвращает результат upb_FileDef_Options с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 480–482

```
481 Возвращает upb_FileDef_Options(ptr_)
```

<a id="sym-1895678"></a>

## upb::FileDefPtr::ptr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 484 · function

```
const upb_FileDef * upb::FileDefPtr::ptr() const
```

AST · строки 484–484

```
484 Возвращает ptr_
```

<a id="sym-1895679"></a>

## upb::FileDefPtr::name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 487 · function

```
const char * upb::FileDefPtr::name() const
```

Возвращает результат upb_FileDef_Name с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает upb_FileDef_Name(ptr_)
```

<a id="sym-1895680"></a>

## upb::FileDefPtr::package

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 490 · function

```
const char * upb::FileDefPtr::package() const
```

Возвращает результат upb_FileDef_Package с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает upb_FileDef_Package(ptr_)
```

<a id="sym-1895681"></a>

## upb::FileDefPtr::syntax

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 493 · function

```
upb_Syntax upb::FileDefPtr::syntax() const
```

Возвращает результат upb_FileDef_Syntax с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–493

```
493 Возвращает upb_FileDef_Syntax(ptr_)
```

<a id="sym-1895682"></a>

## upb::FileDefPtr::dependency_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 497 · function

```
int upb::FileDefPtr::dependency_count() const
```

Возвращает результат upb_FileDef_DependencyCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–497

```
497 Возвращает upb_FileDef_DependencyCount(ptr_)
```

<a id="sym-1895683"></a>

## upb::FileDefPtr::dependency

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 498 · function

```
FileDefPtr upb::FileDefPtr::dependency(int index) const
```

AST · строки 498–500

```
499 Возвращает FileDefPtr(upb_FileDef_Dependency(ptr_, index))
```

<a id="sym-1895684"></a>

## upb::FileDefPtr::public_dependency_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 502 · function

```
int upb::FileDefPtr::public_dependency_count() const
```

Возвращает результат upb_FileDef_PublicDependencyCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–504

```
503 Возвращает upb_FileDef_PublicDependencyCount(ptr_)
```

<a id="sym-1895685"></a>

## upb::FileDefPtr::public_dependency

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 505 · function

```
FileDefPtr upb::FileDefPtr::public_dependency(int index) const
```

AST · строки 505–507

```
506 Возвращает FileDefPtr(upb_FileDef_PublicDependency(ptr_, index))
```

<a id="sym-1895686"></a>

## upb::FileDefPtr::toplevel_enum_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 509 · function

```
int upb::FileDefPtr::toplevel_enum_count() const
```

Возвращает результат upb_FileDef_TopLevelEnumCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–511

```
510 Возвращает upb_FileDef_TopLevelEnumCount(ptr_)
```

<a id="sym-1895687"></a>

## upb::FileDefPtr::toplevel_enum

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 512 · function

```
EnumDefPtr upb::FileDefPtr::toplevel_enum(int index) const
```

AST · строки 512–514

```
513 Возвращает EnumDefPtr(upb_FileDef_TopLevelEnum(ptr_, index))
```

<a id="sym-1895688"></a>

## upb::FileDefPtr::toplevel_message_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 516 · function

```
int upb::FileDefPtr::toplevel_message_count() const
```

Возвращает результат upb_FileDef_TopLevelMessageCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–518

```
517 Возвращает upb_FileDef_TopLevelMessageCount(ptr_)
```

<a id="sym-1895689"></a>

## upb::FileDefPtr::toplevel_message

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 519 · function

```
MessageDefPtr upb::FileDefPtr::toplevel_message(int index) const
```

AST · строки 519–521

```
520 Возвращает MessageDefPtr(upb_FileDef_TopLevelMessage(ptr_, index))
```

<a id="sym-1895690"></a>

## upb::FileDefPtr::toplevel_extension_count

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 523 · function

```
int upb::FileDefPtr::toplevel_extension_count() const
```

Возвращает результат upb_FileDef_TopLevelExtensionCount с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–525

```
524 Возвращает upb_FileDef_TopLevelExtensionCount(ptr_)
```

<a id="sym-1895691"></a>

## upb::FileDefPtr::toplevel_extension

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 526 · function

```
FieldDefPtr upb::FileDefPtr::toplevel_extension(int index) const
```

AST · строки 526–528

```
527 Возвращает FieldDefPtr(upb_FileDef_TopLevelExtension(ptr_, index))
```

<a id="sym-1895692"></a>

## upb::FileDefPtr::resolves

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 530 · function

```
bool upb::FileDefPtr::resolves(const char * path) const
```

Возвращает результат upb_FileDef_Resolves с аргументами ptr_, path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–532

```
531 Возвращает upb_FileDef_Resolves(ptr_, path)
```

<a id="sym-1895693"></a>

## upb::FileDefPtr::operator bool

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 534 · function

```
upb::FileDefPtr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда nullptr.

Границы Ctags · строки 534–534

```
534 Возвращает ptr_ != nullptr
```

<a id="sym-1895694"></a>

## upb::operator ==

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 536 · function

```
bool upb::operator ==(FileDefPtr lhs,FileDefPtr rhs)
```

Результат определяет оператор == для левого операнда lhs.ptr_ и правого операнда rhs.ptr_.

AST · строки 536–538

```
537 Возвращает lhs.ptr_ == rhs.ptr_
```

<a id="sym-1895695"></a>

## upb::operator !=

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 540 · function

```
bool upb::operator !=(FileDefPtr lhs,FileDefPtr rhs)
```

AST · строки 540–542

```
541 Возвращает !(lhs == rhs)
```

<a id="sym-1895696"></a>

## upb::DefPool::DefPool

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 551 · function

```
upb::DefPool::DefPool()
```

AST · строки 551–551

```
551 Инициализирует — : ptr_(upb_DefPool_New(), upb_DefPool_Free)
551 Пустое тело функции.
```

<a id="sym-1895697"></a>

## upb::DefPool::DefPool

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 552 · function

```
upb::DefPool::DefPool(upb_DefPool * s)
```

AST · строки 552–552

```
552 Инициализирует — : ptr_(s, upb_DefPool_Free)
552 Пустое тело функции.
```

<a id="sym-1895698"></a>

## upb::DefPool::ptr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 554 · function

```
const upb_DefPool * upb::DefPool::ptr() const
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–554

```
554 Возвращает ptr_.get()
```

<a id="sym-1895699"></a>

## upb::DefPool::ptr

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 555 · function

```
upb_DefPool * upb::DefPool::ptr()
```

Возвращает результат ptr_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–555

```
555 Возвращает ptr_.get()
```

<a id="sym-1895700"></a>

## upb::DefPool::FindMessageByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 559 · function

```
MessageDefPtr upb::DefPool::FindMessageByName(const char * sym) const
```

AST · строки 559–561

```
560 Возвращает MessageDefPtr(upb_DefPool_FindMessageByName(ptr_.get(), sym))
```

<a id="sym-1895701"></a>

## upb::DefPool::FindEnumByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 563 · function

```
EnumDefPtr upb::DefPool::FindEnumByName(const char * sym) const
```

AST · строки 563–565

```
564 Возвращает EnumDefPtr(upb_DefPool_FindEnumByName(ptr_.get(), sym))
```

<a id="sym-1895702"></a>

## upb::DefPool::FindFileByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 567 · function

```
FileDefPtr upb::DefPool::FindFileByName(const char * name) const
```

AST · строки 567–569

```
568 Возвращает FileDefPtr(upb_DefPool_FindFileByName(ptr_.get(), name))
```

<a id="sym-1895703"></a>

## upb::DefPool::FindExtensionByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 571 · function

```
FieldDefPtr upb::DefPool::FindExtensionByName(const char * name) const
```

AST · строки 571–573

```
572 Возвращает FieldDefPtr(upb_DefPool_FindExtensionByName(ptr_.get(), name))
```

<a id="sym-1895704"></a>

## upb::DefPool::_SetPlatform

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 575 · function

```
void upb::DefPool::_SetPlatform(upb_MiniTablePlatform platform)
```

AST · строки 575–577

```
576 Вызывает _upb_DefPool_SetPlatform(ptr_.get(), platform)
```

<a id="sym-1895705"></a>

## upb::DefPool::AddFile

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 582 · function

```
FileDefPtr upb::DefPool::AddFile(const UPB_DESC (FileDescriptorProto)* file_proto,Status * status)
```

AST · строки 582–586

```
584 Возвращает FileDefPtr( upb_DefPool_AddFile(ptr_.get(), file_proto, status->ptr()))
```

<a id="sym-1895706"></a>

## upb::EnumDefPtr::file

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 592 · function

```
FileDefPtr upb::EnumDefPtr::file() const
```

AST · строки 592–594

```
593 Возвращает FileDefPtr(upb_EnumDef_File(ptr_))
```

<a id="sym-1895707"></a>

## upb::FieldDefPtr::file

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 596 · function

```
FileDefPtr upb::FieldDefPtr::file() const
```

AST · строки 596–598

```
597 Возвращает FileDefPtr(upb_FieldDef_File(ptr_))
```

<a id="sym-1895708"></a>

## upb::MessageDefPtr::file

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 600 · function

```
FileDefPtr upb::MessageDefPtr::file() const
```

AST · строки 600–602

```
601 Возвращает FileDefPtr(upb_MessageDef_File(ptr_))
```

<a id="sym-1895709"></a>

## upb::MessageDefPtr::containing_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 604 · function

```
MessageDefPtr upb::MessageDefPtr::containing_type() const
```

AST · строки 604–606

```
605 Возвращает MessageDefPtr(upb_MessageDef_ContainingType(ptr_))
```

<a id="sym-1895710"></a>

## upb::EnumDefPtr::containing_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 608 · function

```
MessageDefPtr upb::EnumDefPtr::containing_type() const
```

AST · строки 608–610

```
609 Возвращает MessageDefPtr(upb_EnumDef_ContainingType(ptr_))
```

<a id="sym-1895711"></a>

## upb::MessageDefPtr::enum_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 612 · function

```
EnumDefPtr upb::MessageDefPtr::enum_type(int i) const
```

AST · строки 612–614

```
613 Возвращает EnumDefPtr(upb_MessageDef_NestedEnum(ptr_, i))
```

<a id="sym-1895712"></a>

## upb::FieldDefPtr::message_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 616 · function

```
MessageDefPtr upb::FieldDefPtr::message_type() const
```

AST · строки 616–618

```
617 Возвращает MessageDefPtr(upb_FieldDef_MessageSubDef(ptr_))
```

<a id="sym-1895713"></a>

## upb::FieldDefPtr::containing_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 620 · function

```
MessageDefPtr upb::FieldDefPtr::containing_type() const
```

AST · строки 620–622

```
621 Возвращает MessageDefPtr(upb_FieldDef_ContainingType(ptr_))
```

<a id="sym-1895714"></a>

## upb::FieldDefPtr::extension_scope

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 624 · function

```
MessageDefPtr upb::FieldDefPtr::extension_scope() const
```

AST · строки 624–626

```
625 Возвращает MessageDefPtr(upb_FieldDef_ExtensionScope(ptr_))
```

<a id="sym-1895715"></a>

## upb::OneofDefPtr::containing_type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 628 · function

```
MessageDefPtr upb::OneofDefPtr::containing_type() const
```

AST · строки 628–630

```
629 Возвращает MessageDefPtr(upb_OneofDef_ContainingType(ptr_))
```

<a id="sym-1895716"></a>

## upb::FieldDefPtr::containing_oneof

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 632 · function

```
OneofDefPtr upb::FieldDefPtr::containing_oneof() const
```

AST · строки 632–634

```
633 Возвращает OneofDefPtr(upb_FieldDef_ContainingOneof(ptr_))
```

<a id="sym-1895717"></a>

## upb::FieldDefPtr::real_containing_oneof

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 636 · function

```
OneofDefPtr upb::FieldDefPtr::real_containing_oneof() const
```

AST · строки 636–638

```
637 Возвращает OneofDefPtr(upb_FieldDef_RealContainingOneof(ptr_))
```

<a id="sym-1895718"></a>

## upb::FieldDefPtr::enum_subdef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def.hpp, строка 640 · function

```
EnumDefPtr upb::FieldDefPtr::enum_subdef() const
```

AST · строки 640–642

```
641 Возвращает EnumDefPtr(upb_FieldDef_EnumSubDef(ptr_))
```

<a id="sym-1895719"></a>

## upb_DefPool_Free

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 25 · prototype

```
UPB_API void upb_DefPool_Free(upb_DefPool * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895720"></a>

## upb_DefPool_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 27 · prototype

```
UPB_API upb_DefPool * upb_DefPool_New(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895721"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 29 · prototype

```
UPB_API const UPB_DESC(FeatureSetDefaults)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895722"></a>

## upb_DefPool_SetFeatureSetDefaults

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 32 · prototype

```
UPB_API bool upb_DefPool_SetFeatureSetDefaults(upb_DefPool * s,const char * serialized_defaults,size_t serialized_len,upb_Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895723"></a>

## upb_DefPool_FindMessageByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 37 · prototype

```
UPB_API const upb_MessageDef * upb_DefPool_FindMessageByName(const upb_DefPool * s,const char * sym)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895724"></a>

## upb_DefPool_FindMessageByNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 40 · prototype

```
const upb_MessageDef * upb_DefPool_FindMessageByNameWithSize(const upb_DefPool * s,const char * sym,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895725"></a>

## upb_DefPool_FindEnumByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 43 · prototype

```
UPB_API const upb_EnumDef * upb_DefPool_FindEnumByName(const upb_DefPool * s,const char * sym)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895726"></a>

## upb_DefPool_FindEnumByNameval

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 46 · prototype

```
const upb_EnumValueDef * upb_DefPool_FindEnumByNameval(const upb_DefPool * s,const char * sym)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895727"></a>

## upb_DefPool_FindFileByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 49 · prototype

```
const upb_FileDef * upb_DefPool_FindFileByName(const upb_DefPool * s,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895728"></a>

## upb_DefPool_FindFileByNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 52 · prototype

```
const upb_FileDef * upb_DefPool_FindFileByNameWithSize(const upb_DefPool * s,const char * name,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895729"></a>

## upb_DefPool_FindExtensionByMiniTable

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 56 · prototype

```
const upb_FieldDef * upb_DefPool_FindExtensionByMiniTable(const upb_DefPool * s,const upb_MiniTableExtension * ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895730"></a>

## upb_DefPool_FindExtensionByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 59 · prototype

```
UPB_API const upb_FieldDef * upb_DefPool_FindExtensionByName(const upb_DefPool * s,const char * sym)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895731"></a>

## upb_DefPool_FindExtensionByNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 62 · prototype

```
const upb_FieldDef * upb_DefPool_FindExtensionByNameWithSize(const upb_DefPool * s,const char * name,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895732"></a>

## upb_DefPool_FindExtensionByNumber

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 65 · prototype

```
const upb_FieldDef * upb_DefPool_FindExtensionByNumber(const upb_DefPool * s,const upb_MessageDef * m,int32_t fieldnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895733"></a>

## upb_DefPool_FindServiceByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 69 · prototype

```
UPB_API const upb_ServiceDef * upb_DefPool_FindServiceByName(const upb_DefPool * s,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895734"></a>

## upb_DefPool_FindServiceByNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 72 · prototype

```
const upb_ServiceDef * upb_DefPool_FindServiceByNameWithSize(const upb_DefPool * s,const char * name,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895735"></a>

## upb_DefPool_FindFileContainingSymbol

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 75 · prototype

```
const upb_FileDef * upb_DefPool_FindFileContainingSymbol(const upb_DefPool * s,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895736"></a>

## upb_DefPool_AddFile

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 78 · prototype

```
UPB_API const upb_FileDef * upb_DefPool_AddFile(upb_DefPool * s,const UPB_DESC (FileDescriptorProto)* file_proto,upb_Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895737"></a>

## upb_DefPool_ExtensionRegistry

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 82 · prototype

```
UPB_API const upb_ExtensionRegistry * upb_DefPool_ExtensionRegistry(const upb_DefPool * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895738"></a>

## upb_DefPool_GetAllExtensions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_pool.h, строка 85 · prototype

```
const upb_FieldDef ** upb_DefPool_GetAllExtensions(const upb_DefPool * s,const upb_MessageDef * m,size_t * count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895739"></a>

## _upb_DefType_CheckPadding

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_type.h, строка 44 · function

```
UPB_INLINE void _upb_DefType_CheckPadding(size_t size)
```

AST · строки 44–46

```
45 Вызывает UPB_ASSERT((size & UPB_DEFTYPE_MASK) == 0)
```

<a id="sym-1895740"></a>

## _upb_DefType_Type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_type.h, строка 48 · prototype

```
upb_deftype_t _upb_DefType_Type(upb_value v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895741"></a>

## _upb_DefType_Pack

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_type.h, строка 50 · prototype

```
upb_value _upb_DefType_Pack(const void * ptr,upb_deftype_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895742"></a>

## _upb_DefType_Unpack

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/def_type.h, строка 52 · prototype

```
const void * _upb_DefType_Unpack(upb_value v,upb_deftype_t type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895743"></a>

## upb_EnumDef_CheckNumber

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 23 · prototype

```
bool upb_EnumDef_CheckNumber(const upb_EnumDef * e,int32_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895744"></a>

## upb_EnumDef_ContainingType

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 24 · prototype

```
const upb_MessageDef * upb_EnumDef_ContainingType(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895745"></a>

## upb_EnumDef_Default

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 25 · prototype

```
int32_t upb_EnumDef_Default(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895746"></a>

## upb_EnumDef_File

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 26 · prototype

```
UPB_API const upb_FileDef * upb_EnumDef_File(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895747"></a>

## upb_EnumDef_FindValueByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 27 · prototype

```
const upb_EnumValueDef * upb_EnumDef_FindValueByName(const upb_EnumDef * e,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895748"></a>

## upb_EnumDef_FindValueByNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 29 · prototype

```
UPB_API const upb_EnumValueDef * upb_EnumDef_FindValueByNameWithSize(const upb_EnumDef * e,const char * name,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895749"></a>

## upb_EnumDef_FindValueByNumber

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 31 · prototype

```
UPB_API const upb_EnumValueDef * upb_EnumDef_FindValueByNumber(const upb_EnumDef * e,int32_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895750"></a>

## upb_EnumDef_FullName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 33 · prototype

```
UPB_API const char * upb_EnumDef_FullName(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895751"></a>

## upb_EnumDef_HasOptions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 34 · prototype

```
bool upb_EnumDef_HasOptions(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895752"></a>

## upb_EnumDef_IsClosed

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 35 · prototype

```
bool upb_EnumDef_IsClosed(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895753"></a>

## upb_EnumDef_IsSpecifiedAsClosed

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 36 · prototype

```
bool upb_EnumDef_IsSpecifiedAsClosed(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895754"></a>

## upb_EnumDef_MiniDescriptorEncode

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 39 · prototype

```
bool upb_EnumDef_MiniDescriptorEncode(const upb_EnumDef * e,upb_Arena * a,upb_StringView * out)
```

Комментарий исходника

```
Creates a mini descriptor string for an enum, returns true on success.
```

<a id="sym-1895755"></a>

## upb_EnumDef_Name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 42 · prototype

```
const char * upb_EnumDef_Name(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895756"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 43 · prototype

```
const UPB_DESC(EnumOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895757"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 44 · prototype

```
const UPB_DESC(FeatureSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895758"></a>

## upb_EnumDef_ReservedName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 46 · prototype

```
upb_StringView upb_EnumDef_ReservedName(const upb_EnumDef * e,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895759"></a>

## upb_EnumDef_ReservedNameCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 47 · prototype

```
int upb_EnumDef_ReservedNameCount(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895760"></a>

## upb_EnumDef_ReservedRange

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 49 · prototype

```
const upb_EnumReservedRange * upb_EnumDef_ReservedRange(const upb_EnumDef * e,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895761"></a>

## upb_EnumDef_ReservedRangeCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 51 · prototype

```
int upb_EnumDef_ReservedRangeCount(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895762"></a>

## upb_EnumDef_Value

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 53 · prototype

```
UPB_API const upb_EnumValueDef * upb_EnumDef_Value(const upb_EnumDef * e,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895763"></a>

## upb_EnumDef_ValueCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_def.h, строка 54 · prototype

```
UPB_API int upb_EnumDef_ValueCount(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895764"></a>

## upb_EnumReservedRange_Start

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_reserved_range.h, строка 22 · prototype

```
int32_t upb_EnumReservedRange_Start(const upb_EnumReservedRange * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895765"></a>

## upb_EnumReservedRange_End

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_reserved_range.h, строка 23 · prototype

```
int32_t upb_EnumReservedRange_End(const upb_EnumReservedRange * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895766"></a>

## upb_EnumValueDef_Enum

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_value_def.h, строка 22 · prototype

```
const upb_EnumDef * upb_EnumValueDef_Enum(const upb_EnumValueDef * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895767"></a>

## upb_EnumValueDef_FullName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_value_def.h, строка 23 · prototype

```
const char * upb_EnumValueDef_FullName(const upb_EnumValueDef * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895768"></a>

## upb_EnumValueDef_HasOptions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_value_def.h, строка 24 · prototype

```
bool upb_EnumValueDef_HasOptions(const upb_EnumValueDef * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895769"></a>

## upb_EnumValueDef_Index

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_value_def.h, строка 25 · prototype

```
uint32_t upb_EnumValueDef_Index(const upb_EnumValueDef * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895770"></a>

## upb_EnumValueDef_Name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_value_def.h, строка 26 · prototype

```
UPB_API const char * upb_EnumValueDef_Name(const upb_EnumValueDef * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895771"></a>

## upb_EnumValueDef_Number

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_value_def.h, строка 27 · prototype

```
UPB_API int32_t upb_EnumValueDef_Number(const upb_EnumValueDef * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895772"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_value_def.h, строка 28 · prototype

```
const UPB_DESC(EnumValueOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895773"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/enum_value_def.h, строка 30 · prototype

```
const UPB_DESC(FeatureSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895774"></a>

## upb_ExtensionRange_Start

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/extension_range.h, строка 22 · prototype

```
int32_t upb_ExtensionRange_Start(const upb_ExtensionRange * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895775"></a>

## upb_ExtensionRange_End

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/extension_range.h, строка 23 · prototype

```
int32_t upb_ExtensionRange_End(const upb_ExtensionRange * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895776"></a>

## upb_ExtensionRange_HasOptions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/extension_range.h, строка 25 · prototype

```
bool upb_ExtensionRange_HasOptions(const upb_ExtensionRange * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895777"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/extension_range.h, строка 26 · prototype

```
const UPB_DESC(ExtensionRangeOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895778"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/extension_range.h, строка 28 · prototype

```
const UPB_DESC(FeatureSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895779"></a>

## upb_FieldDef_ContainingOneof

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 33 · prototype

```
const upb_OneofDef * upb_FieldDef_ContainingOneof(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895780"></a>

## upb_FieldDef_ContainingType

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 34 · prototype

```
UPB_API const upb_MessageDef * upb_FieldDef_ContainingType(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895781"></a>

## upb_FieldDef_CType

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 36 · prototype

```
UPB_API upb_CType upb_FieldDef_CType(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895782"></a>

## upb_FieldDef_Default

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 37 · prototype

```
UPB_API upb_MessageValue upb_FieldDef_Default(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895783"></a>

## upb_FieldDef_EnumSubDef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 38 · prototype

```
UPB_API const upb_EnumDef * upb_FieldDef_EnumSubDef(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895784"></a>

## upb_FieldDef_ExtensionScope

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 39 · prototype

```
const upb_MessageDef * upb_FieldDef_ExtensionScope(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895785"></a>

## upb_FieldDef_File

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 40 · prototype

```
UPB_API const upb_FileDef * upb_FieldDef_File(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895786"></a>

## upb_FieldDef_FullName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 41 · prototype

```
const char * upb_FieldDef_FullName(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895787"></a>

## upb_FieldDef_HasDefault

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 42 · prototype

```
bool upb_FieldDef_HasDefault(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895788"></a>

## upb_FieldDef_HasJsonName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 43 · prototype

```
bool upb_FieldDef_HasJsonName(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895789"></a>

## upb_FieldDef_HasOptions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 44 · prototype

```
bool upb_FieldDef_HasOptions(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895790"></a>

## upb_FieldDef_HasPresence

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 45 · prototype

```
UPB_API bool upb_FieldDef_HasPresence(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895791"></a>

## upb_FieldDef_HasSubDef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 46 · prototype

```
bool upb_FieldDef_HasSubDef(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895792"></a>

## upb_FieldDef_Index

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 47 · prototype

```
uint32_t upb_FieldDef_Index(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895793"></a>

## upb_FieldDef_IsEnum

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 48 · prototype

```
UPB_API bool upb_FieldDef_IsEnum(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895794"></a>

## upb_FieldDef_IsExtension

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 49 · prototype

```
bool upb_FieldDef_IsExtension(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895795"></a>

## upb_FieldDef_IsMap

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 50 · prototype

```
UPB_API bool upb_FieldDef_IsMap(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895796"></a>

## upb_FieldDef_IsOptional

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 51 · prototype

```
bool upb_FieldDef_IsOptional(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895797"></a>

## upb_FieldDef_IsPacked

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 52 · prototype

```
UPB_API bool upb_FieldDef_IsPacked(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895798"></a>

## upb_FieldDef_IsPrimitive

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 53 · prototype

```
bool upb_FieldDef_IsPrimitive(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895799"></a>

## upb_FieldDef_IsRepeated

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 54 · prototype

```
UPB_API bool upb_FieldDef_IsRepeated(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895800"></a>

## upb_FieldDef_IsRequired

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 55 · prototype

```
bool upb_FieldDef_IsRequired(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895801"></a>

## upb_FieldDef_IsString

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 56 · prototype

```
bool upb_FieldDef_IsString(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895802"></a>

## upb_FieldDef_IsSubMessage

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 57 · prototype

```
UPB_API bool upb_FieldDef_IsSubMessage(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895803"></a>

## upb_FieldDef_JsonName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 58 · prototype

```
UPB_API const char * upb_FieldDef_JsonName(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895804"></a>

## upb_FieldDef_Label

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 59 · prototype

```
UPB_API upb_Label upb_FieldDef_Label(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895805"></a>

## upb_FieldDef_LayoutIndex

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 60 · prototype

```
uint32_t upb_FieldDef_LayoutIndex(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895806"></a>

## upb_FieldDef_MessageSubDef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 61 · prototype

```
UPB_API const upb_MessageDef * upb_FieldDef_MessageSubDef(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895807"></a>

## _upb_FieldDef_ValidateUtf8

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 62 · prototype

```
bool _upb_FieldDef_ValidateUtf8(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895808"></a>

## _upb_FieldDef_IsGroupLike

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 63 · prototype

```
bool _upb_FieldDef_IsGroupLike(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895809"></a>

## upb_FieldDef_MiniDescriptorEncode

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 66 · prototype

```
bool upb_FieldDef_MiniDescriptorEncode(const upb_FieldDef * f,upb_Arena * a,upb_StringView * out)
```

Комментарий исходника

```
Creates a mini descriptor string for a field, returns true on success.
```

<a id="sym-1895810"></a>

## upb_FieldDef_MiniTable

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 69 · prototype

```
const upb_MiniTableField * upb_FieldDef_MiniTable(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895811"></a>

## upb_FieldDef_MiniTableExtension

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 70 · prototype

```
const upb_MiniTableExtension * upb_FieldDef_MiniTableExtension(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895812"></a>

## upb_FieldDef_Name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 72 · prototype

```
UPB_API const char * upb_FieldDef_Name(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895813"></a>

## upb_FieldDef_Number

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 73 · prototype

```
UPB_API uint32_t upb_FieldDef_Number(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895814"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 74 · prototype

```
const UPB_DESC(FieldOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895815"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 75 · prototype

```
const UPB_DESC(FeatureSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895816"></a>

## upb_FieldDef_RealContainingOneof

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 77 · prototype

```
UPB_API const upb_OneofDef * upb_FieldDef_RealContainingOneof(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895817"></a>

## upb_FieldDef_Type

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/field_def.h, строка 79 · prototype

```
UPB_API upb_FieldType upb_FieldDef_Type(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895818"></a>

## upb_FileDef_EditionName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 22 · prototype

```
UPB_API const char * upb_FileDef_EditionName(int edition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895819"></a>

## upb_FileDef_Dependency

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 24 · prototype

```
const upb_FileDef * upb_FileDef_Dependency(const upb_FileDef * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895820"></a>

## upb_FileDef_DependencyCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 25 · prototype

```
int upb_FileDef_DependencyCount(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895821"></a>

## upb_FileDef_HasOptions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 26 · prototype

```
bool upb_FileDef_HasOptions(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895822"></a>

## upb_FileDef_Name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 27 · prototype

```
UPB_API const char * upb_FileDef_Name(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895823"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 28 · prototype

```
const UPB_DESC(FileOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895824"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 29 · prototype

```
const UPB_DESC(FeatureSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895825"></a>

## upb_FileDef_Package

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 30 · prototype

```
const char * upb_FileDef_Package(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895826"></a>

## upb_FileDef_Edition

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 31 · prototype

```
Edition upb_FileDef_Edition(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895827"></a>

## upb_FileDef_Pool

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 32 · prototype

```
UPB_API const upb_DefPool * upb_FileDef_Pool(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895828"></a>

## upb_FileDef_PublicDependency

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 34 · prototype

```
const upb_FileDef * upb_FileDef_PublicDependency(const upb_FileDef * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895829"></a>

## upb_FileDef_PublicDependencyCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 35 · prototype

```
int upb_FileDef_PublicDependencyCount(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895830"></a>

## upb_FileDef_Service

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 37 · prototype

```
const upb_ServiceDef * upb_FileDef_Service(const upb_FileDef * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895831"></a>

## upb_FileDef_ServiceCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 38 · prototype

```
int upb_FileDef_ServiceCount(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895832"></a>

## upb_FileDef_Syntax

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 40 · prototype

```
UPB_API upb_Syntax upb_FileDef_Syntax(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895833"></a>

## upb_FileDef_TopLevelEnum

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 42 · prototype

```
const upb_EnumDef * upb_FileDef_TopLevelEnum(const upb_FileDef * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895834"></a>

## upb_FileDef_TopLevelEnumCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 43 · prototype

```
int upb_FileDef_TopLevelEnumCount(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895835"></a>

## upb_FileDef_TopLevelExtension

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 45 · prototype

```
const upb_FieldDef * upb_FileDef_TopLevelExtension(const upb_FileDef * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895836"></a>

## upb_FileDef_TopLevelExtensionCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 46 · prototype

```
int upb_FileDef_TopLevelExtensionCount(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895837"></a>

## upb_FileDef_TopLevelMessage

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 48 · prototype

```
const upb_MessageDef * upb_FileDef_TopLevelMessage(const upb_FileDef * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895838"></a>

## upb_FileDef_TopLevelMessageCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 49 · prototype

```
int upb_FileDef_TopLevelMessageCount(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895839"></a>

## upb_FileDef_WeakDependency

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 51 · prototype

```
const upb_FileDef * upb_FileDef_WeakDependency(const upb_FileDef * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895840"></a>

## upb_FileDef_WeakDependencyCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 52 · prototype

```
int upb_FileDef_WeakDependencyCount(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895841"></a>

## upb_FileDef_Resolves

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/file_def.h, строка 55 · prototype

```
bool upb_FileDef_Resolves(const upb_FileDef * f,const char * symbol)
```

Комментарий исходника

```
Returns whether |symbol| is transitively included by |f|
```

<a id="sym-1895842"></a>

## _upb_DefPool_Arena

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 21 · prototype

```
upb_Arena * _upb_DefPool_Arena(const upb_DefPool * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895843"></a>

## _upb_DefPool_BytesLoaded

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 22 · prototype

```
size_t _upb_DefPool_BytesLoaded(const upb_DefPool * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895844"></a>

## _upb_DefPool_ExtReg

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 23 · prototype

```
upb_ExtensionRegistry * _upb_DefPool_ExtReg(const upb_DefPool * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895845"></a>

## _upb_DefPool_InsertExt

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 25 · prototype

```
bool _upb_DefPool_InsertExt(upb_DefPool * s,const upb_MiniTableExtension * ext,const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895846"></a>

## _upb_DefPool_InsertSym

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 27 · prototype

```
bool _upb_DefPool_InsertSym(upb_DefPool * s,upb_StringView sym,upb_value v,upb_Status * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895847"></a>

## _upb_DefPool_LookupSym

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 29 · prototype

```
bool _upb_DefPool_LookupSym(const upb_DefPool * s,const char * sym,size_t size,upb_value * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895848"></a>

## _upb_DefPool_ScratchData

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 32 · prototype

```
void ** _upb_DefPool_ScratchData(const upb_DefPool * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895849"></a>

## _upb_DefPool_ScratchSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 33 · prototype

```
size_t * _upb_DefPool_ScratchSize(const upb_DefPool * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895850"></a>

## _upb_DefPool_SetPlatform

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 34 · prototype

```
void _upb_DefPool_SetPlatform(upb_DefPool * s,upb_MiniTablePlatform platform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895851"></a>

## _upb_DefPool_LoadDefInit

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 44 · prototype

```
bool _upb_DefPool_LoadDefInit(upb_DefPool * s,const _upb_DefPool_Init * init)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895852"></a>

## _upb_DefPool_LoadDefInitEx

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/def_pool.h, строка 48 · prototype

```
bool _upb_DefPool_LoadDefInitEx(upb_DefPool * s,const _upb_DefPool_Init * init,bool rebuild_minitable)
```

Комментарий исходника

```
Should only be directly called by tests. This variant lets us suppress
the use of compiled-in tables, forcing a rebuild of the tables at runtime.
```

<a id="sym-1895853"></a>

## _upb_DescState_Init

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/desc_state.h, строка 30 · function

```
UPB_INLINE void _upb_DescState_Init(upb_DescState * d)
```

AST · строки 30–34

```
31 Записывает в d->bufsize значение kUpb_MtDataEncoder_MinSize * 2
32 Записывает в d->buf значение NULL
33 Записывает в d->ptr значение NULL
```

<a id="sym-1895854"></a>

## _upb_DescState_Grow

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/desc_state.h, строка 36 · prototype

```
bool _upb_DescState_Grow(upb_DescState * d,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895855"></a>

## _upb_EnumDef_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/enum_def.h, строка 20 · prototype

```
upb_EnumDef * _upb_EnumDef_At(const upb_EnumDef * e,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895856"></a>

## _upb_EnumDef_Insert

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/enum_def.h, строка 21 · prototype

```
bool _upb_EnumDef_Insert(upb_EnumDef * e,upb_EnumValueDef * v,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895857"></a>

## _upb_EnumDef_MiniTable

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/enum_def.h, строка 22 · prototype

```
const upb_MiniTableEnum * _upb_EnumDef_MiniTable(const upb_EnumDef * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895858"></a>

## _upb_EnumDefs_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/enum_def.h, строка 25 · prototype

```
upb_EnumDef * _upb_EnumDefs_New(upb_DefBuilder * ctx,int n,const UPB_DESC (EnumDescriptorProto *)const * protos,const UPB_DESC (FeatureSet *)parent_features,const upb_MessageDef * containing_type)
```

Комментарий исходника

```
Allocate and initialize an array of |n| enum defs.
```

<a id="sym-1895859"></a>

## _upb_EnumReservedRange_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/enum_reserved_range.h, строка 20 · prototype

```
upb_EnumReservedRange * _upb_EnumReservedRange_At(const upb_EnumReservedRange * r,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895860"></a>

## _upb_EnumReservedRanges_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/enum_reserved_range.h, строка 24 · prototype

```
upb_EnumReservedRange * _upb_EnumReservedRanges_New(upb_DefBuilder * ctx,int n,const UPB_DESC (EnumDescriptorProto_EnumReservedRange *)const * protos,const upb_EnumDef * e)
```

Комментарий исходника

```
Allocate and initialize an array of |n| reserved ranges owned by |e|.
```

<a id="sym-1895861"></a>

## _upb_EnumValueDef_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/enum_value_def.h, строка 20 · prototype

```
upb_EnumValueDef * _upb_EnumValueDef_At(const upb_EnumValueDef * v,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895862"></a>

## _upb_EnumValueDefs_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/enum_value_def.h, строка 23 · prototype

```
upb_EnumValueDef * _upb_EnumValueDefs_New(upb_DefBuilder * ctx,const char * prefix,int n,const UPB_DESC (EnumValueDescriptorProto *)const * protos,const UPB_DESC (FeatureSet *)parent_features,upb_EnumDef * e,bool * is_sorted)
```

Комментарий исходника

```
Allocate and initialize an array of |n| enum value defs owned by |e|.
```

<a id="sym-1895863"></a>

## _upb_EnumValueDefs_Sorted

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/enum_value_def.h, строка 29 · prototype

```
const upb_EnumValueDef ** _upb_EnumValueDefs_Sorted(const upb_EnumValueDef * v,int n,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895864"></a>

## _upb_ExtensionRange_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/extension_range.h, строка 20 · prototype

```
upb_ExtensionRange * _upb_ExtensionRange_At(const upb_ExtensionRange * r,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895865"></a>

## _upb_ExtensionRanges_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/extension_range.h, строка 23 · prototype

```
upb_ExtensionRange * _upb_ExtensionRanges_New(upb_DefBuilder * ctx,int n,const UPB_DESC (DescriptorProto_ExtensionRange *)const * protos,const UPB_DESC (FeatureSet *)parent_features,const upb_MessageDef * m)
```

Комментарий исходника

```
Allocate and initialize an array of |n| extension ranges owned by |m|.
```

<a id="sym-1895866"></a>

## _upb_FieldDef_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 20 · prototype

```
upb_FieldDef * _upb_FieldDef_At(const upb_FieldDef * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895867"></a>

## _upb_FieldDef_IsClosedEnum

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 22 · prototype

```
bool _upb_FieldDef_IsClosedEnum(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895868"></a>

## _upb_FieldDef_IsProto3Optional

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 23 · prototype

```
bool _upb_FieldDef_IsProto3Optional(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895869"></a>

## _upb_FieldDef_LayoutIndex

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 24 · prototype

```
int _upb_FieldDef_LayoutIndex(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895870"></a>

## _upb_FieldDef_Modifiers

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 25 · prototype

```
uint64_t _upb_FieldDef_Modifiers(const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895871"></a>

## _upb_FieldDef_Resolve

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 26 · prototype

```
void _upb_FieldDef_Resolve(upb_DefBuilder * ctx,const char * prefix,upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895872"></a>

## _upb_FieldDef_BuildMiniTableExtension

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 28 · prototype

```
void _upb_FieldDef_BuildMiniTableExtension(upb_DefBuilder * ctx,const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895873"></a>

## _upb_Extensions_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 32 · prototype

```
upb_FieldDef * _upb_Extensions_New(upb_DefBuilder * ctx,int n,const UPB_DESC (FieldDescriptorProto *)const * protos,const UPB_DESC (FeatureSet *)parent_features,const char * prefix,upb_MessageDef * m)
```

Комментарий исходника

```
Allocate and initialize an array of |n| extensions (field defs).
```

<a id="sym-1895874"></a>

## _upb_FieldDefs_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 39 · prototype

```
upb_FieldDef * _upb_FieldDefs_New(upb_DefBuilder * ctx,int n,const UPB_DESC (FieldDescriptorProto *)const * protos,const UPB_DESC (FeatureSet *)parent_features,const char * prefix,upb_MessageDef * m,bool * is_sorted)
```

Комментарий исходника

```
Allocate and initialize an array of |n| field defs.
```

<a id="sym-1895875"></a>

## _upb_FieldDefs_Sorted

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/field_def.h, строка 48 · prototype

```
const upb_FieldDef ** _upb_FieldDefs_Sorted(const upb_FieldDef * f,int n,upb_Arena * a)
```

Комментарий исходника

```
Allocate and return a list of pointers to the |n| field defs in |ff|,
sorted by field number.
```

<a id="sym-1895876"></a>

## _upb_FileDef_ExtensionMiniTable

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/file_def.h, строка 20 · prototype

```
const upb_MiniTableExtension * _upb_FileDef_ExtensionMiniTable(const upb_FileDef * f,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895877"></a>

## _upb_FileDef_PublicDependencyIndexes

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/file_def.h, строка 22 · prototype

```
const int32_t * _upb_FileDef_PublicDependencyIndexes(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895878"></a>

## _upb_FileDef_WeakDependencyIndexes

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/file_def.h, строка 23 · prototype

```
const int32_t * _upb_FileDef_WeakDependencyIndexes(const upb_FileDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895879"></a>

## _upb_FileDef_RawPackage

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/file_def.h, строка 26 · prototype

```
const char * _upb_FileDef_RawPackage(const upb_FileDef * f)
```

Комментарий исходника

```
upb_FileDef_Package() returns "" if f->package is NULL, this does not.
```

<a id="sym-1895880"></a>

## _upb_FileDef_Create

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/file_def.h, строка 28 · prototype

```
void _upb_FileDef_Create(upb_DefBuilder * ctx,const UPB_DESC (FileDescriptorProto)* file_proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895881"></a>

## _upb_MessageDef_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_def.h, строка 20 · prototype

```
upb_MessageDef * _upb_MessageDef_At(const upb_MessageDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895882"></a>

## _upb_MessageDef_InMessageSet

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_def.h, строка 21 · prototype

```
bool _upb_MessageDef_InMessageSet(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895883"></a>

## _upb_MessageDef_Insert

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_def.h, строка 22 · prototype

```
bool _upb_MessageDef_Insert(upb_MessageDef * m,const char * name,size_t size,upb_value v,upb_Arena * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895884"></a>

## _upb_MessageDef_InsertField

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_def.h, строка 24 · prototype

```
void _upb_MessageDef_InsertField(upb_DefBuilder * ctx,upb_MessageDef * m,const upb_FieldDef * f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895885"></a>

## _upb_MessageDef_IsValidExtensionNumber

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_def.h, строка 26 · prototype

```
bool _upb_MessageDef_IsValidExtensionNumber(const upb_MessageDef * m,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895886"></a>

## _upb_MessageDef_CreateMiniTable

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_def.h, строка 27 · prototype

```
void _upb_MessageDef_CreateMiniTable(upb_DefBuilder * ctx,upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895887"></a>

## _upb_MessageDef_LinkMiniTable

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_def.h, строка 28 · prototype

```
void _upb_MessageDef_LinkMiniTable(upb_DefBuilder * ctx,const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895888"></a>

## _upb_MessageDef_Resolve

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_def.h, строка 30 · prototype

```
void _upb_MessageDef_Resolve(upb_DefBuilder * ctx,upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895889"></a>

## _upb_MessageDefs_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_def.h, строка 33 · prototype

```
upb_MessageDef * _upb_MessageDefs_New(upb_DefBuilder * ctx,int n,const UPB_DESC (DescriptorProto *)const * protos,const UPB_DESC (FeatureSet *)parent_features,const upb_MessageDef * containing_type)
```

Комментарий исходника

```
Allocate and initialize an array of |n| message defs.
```

<a id="sym-1895890"></a>

## _upb_MessageReservedRange_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_reserved_range.h, строка 20 · prototype

```
upb_MessageReservedRange * _upb_MessageReservedRange_At(const upb_MessageReservedRange * r,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895891"></a>

## _upb_MessageReservedRanges_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/message_reserved_range.h, строка 24 · prototype

```
upb_MessageReservedRange * _upb_MessageReservedRanges_New(upb_DefBuilder * ctx,int n,const UPB_DESC (DescriptorProto_ReservedRange)* const * protos,const upb_MessageDef * m)
```

Комментарий исходника

```
Allocate and initialize an array of |n| reserved ranges owned by |m|.
```

<a id="sym-1895892"></a>

## _upb_MethodDef_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/method_def.h, строка 20 · prototype

```
upb_MethodDef * _upb_MethodDef_At(const upb_MethodDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895893"></a>

## _upb_MethodDefs_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/method_def.h, строка 23 · prototype

```
upb_MethodDef * _upb_MethodDefs_New(upb_DefBuilder * ctx,int n,const UPB_DESC (MethodDescriptorProto *)const * protos,const UPB_DESC (FeatureSet *)parent_features,upb_ServiceDef * s)
```

Комментарий исходника

```
Allocate and initialize an array of |n| method defs owned by |s|.
```

<a id="sym-1895894"></a>

## _upb_OneofDef_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/oneof_def.h, строка 20 · prototype

```
upb_OneofDef * _upb_OneofDef_At(const upb_OneofDef * o,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895895"></a>

## _upb_OneofDef_Insert

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/oneof_def.h, строка 21 · prototype

```
void _upb_OneofDef_Insert(upb_DefBuilder * ctx,upb_OneofDef * o,const upb_FieldDef * f,const char * name,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895896"></a>

## _upb_OneofDefs_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/oneof_def.h, строка 25 · prototype

```
upb_OneofDef * _upb_OneofDefs_New(upb_DefBuilder * ctx,int n,const UPB_DESC (OneofDescriptorProto *)const * protos,const UPB_DESC (FeatureSet *)parent_features,upb_MessageDef * m)
```

Комментарий исходника

```
Allocate and initialize an array of |n| oneof defs owned by |m|.
```

<a id="sym-1895897"></a>

## _upb_OneofDefs_Finalize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/oneof_def.h, строка 31 · prototype

```
size_t _upb_OneofDefs_Finalize(upb_DefBuilder * ctx,upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895898"></a>

## _upb_ServiceDef_At

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/service_def.h, строка 20 · prototype

```
upb_ServiceDef * _upb_ServiceDef_At(const upb_ServiceDef * s,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895899"></a>

## _upb_ServiceDefs_New

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/internal/service_def.h, строка 23 · prototype

```
upb_ServiceDef * _upb_ServiceDefs_New(upb_DefBuilder * ctx,int n,const UPB_DESC (ServiceDescriptorProto *)const * protos,const UPB_DESC (FeatureSet *)parent_features)
```

Комментарий исходника

```
Allocate and initialize an array of |n| service defs.
```

<a id="sym-1895900"></a>

## upb_Message_Mutable

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message.h, строка 28 · prototype

```
UPB_API upb_MutableMessageValue upb_Message_Mutable(upb_Message * msg,const upb_FieldDef * f,upb_Arena * a)
```

Комментарий исходника

```
Returns a mutable pointer to a map, array, or submessage value. If the given
arena is non-NULL this will construct a new object if it was not previously
present. May not be called for primitive fields.
```

<a id="sym-1895901"></a>

## upb_Message_WhichOneofByDef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message.h, строка 33 · prototype

```
UPB_API const upb_FieldDef * upb_Message_WhichOneofByDef(const upb_Message * msg,const upb_OneofDef * o)
```

Комментарий исходника

```
Returns the field that is set in the oneof, or NULL if none are set.
```

<a id="sym-1895902"></a>

## upb_Message_ClearByDef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message.h, строка 37 · prototype

```
void upb_Message_ClearByDef(upb_Message * msg,const upb_MessageDef * m)
```

Комментарий исходника

```
Clear all data and unknown fields.
```

<a id="sym-1895903"></a>

## upb_Message_ClearFieldByDef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message.h, строка 40 · prototype

```
UPB_API void upb_Message_ClearFieldByDef(upb_Message * msg,const upb_FieldDef * f)
```

Комментарий исходника

```
Clears any field presence and sets the value back to its default.
```

<a id="sym-1895904"></a>

## upb_Message_HasFieldByDef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message.h, строка 44 · prototype

```
UPB_API bool upb_Message_HasFieldByDef(const upb_Message * msg,const upb_FieldDef * f)
```

Комментарий исходника

```
May only be called for fields where upb_FieldDef_HasPresence(f) == true.
```

<a id="sym-1895905"></a>

## upb_Message_GetFieldByDef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message.h, строка 48 · prototype

```
UPB_API upb_MessageValue upb_Message_GetFieldByDef(const upb_Message * msg,const upb_FieldDef * f)
```

Комментарий исходника

```
Returns the value in the message associated with this field def.
```

<a id="sym-1895906"></a>

## upb_Message_SetFieldByDef

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message.h, строка 56 · prototype

```
UPB_API bool upb_Message_SetFieldByDef(upb_Message * msg,const upb_FieldDef * f,upb_MessageValue val,upb_Arena * a)
```

Комментарий исходника

```
Sets the given field to the given value. For a msg/array/map/string, the
caller must ensure that the target data outlives |msg| (by living either in
the same arena or a different arena that outlives it).

Returns false if allocation fails.
```

<a id="sym-1895907"></a>

## upb_Message_Next

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message.h, строка 74 · prototype

```
UPB_API bool upb_Message_Next(const upb_Message * msg,const upb_MessageDef * m,const upb_DefPool * ext_pool,const upb_FieldDef ** f,upb_MessageValue * val,size_t * iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895908"></a>

## upb_Message_DiscardUnknown

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message.h, строка 80 · prototype

```
UPB_API bool upb_Message_DiscardUnknown(upb_Message * msg,const upb_MessageDef * m,const upb_DefPool * ext_pool,int maxdepth)
```

Комментарий исходника

```
Clears all unknown field data from this message and all submessages.
```

<a id="sym-1895909"></a>

## upb_MessageDef_ContainingType

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 66 · prototype

```
const upb_MessageDef * upb_MessageDef_ContainingType(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895910"></a>

## upb_MessageDef_ExtensionRange

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 68 · prototype

```
const upb_ExtensionRange * upb_MessageDef_ExtensionRange(const upb_MessageDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895911"></a>

## upb_MessageDef_ExtensionRangeCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 70 · prototype

```
int upb_MessageDef_ExtensionRangeCount(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895912"></a>

## upb_MessageDef_Field

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 72 · prototype

```
UPB_API const upb_FieldDef * upb_MessageDef_Field(const upb_MessageDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895913"></a>

## upb_MessageDef_FieldCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 74 · prototype

```
UPB_API int upb_MessageDef_FieldCount(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895914"></a>

## upb_MessageDef_File

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 76 · prototype

```
UPB_API const upb_FileDef * upb_MessageDef_File(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895915"></a>

## upb_MessageDef_FindByJsonNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 79 · prototype

```
const upb_FieldDef * upb_MessageDef_FindByJsonNameWithSize(const upb_MessageDef * m,const char * name,size_t size)
```

Комментарий исходника

```
Returns a field by either JSON name or regular proto name.
```

<a id="sym-1895916"></a>

## upb_MessageDef_FindByJsonName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 81 · function

```
UPB_INLINE const upb_FieldDef * upb_MessageDef_FindByJsonName(const upb_MessageDef * m,const char * name)
```

Границы Ctags · строки 81–84

```
83 Возвращает upb_MessageDef_FindByJsonNameWithSize(m, name, strlen(name))
```

<a id="sym-1895917"></a>

## upb_MessageDef_FindByNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 89 · prototype

```
UPB_API bool upb_MessageDef_FindByNameWithSize(const upb_MessageDef * m,const char * name,size_t size,const upb_FieldDef ** f,const upb_OneofDef ** o)
```

Комментарий исходника

```
Lookup of either field or oneof by name. Returns whether either was found.
If the return is true, then the found def will be set, and the non-found
one set to NULL.
```

<a id="sym-1895918"></a>

## upb_MessageDef_FindByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 93 · function

```
UPB_INLINE bool upb_MessageDef_FindByName(const upb_MessageDef * m,const char * name,const upb_FieldDef ** f,const upb_OneofDef ** o)
```

AST · строки 93–98

```
97 Возвращает upb_MessageDef_FindByNameWithSize(m, name, strlen(name), f, o)
```

<a id="sym-1895919"></a>

## upb_MessageDef_FindFieldByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 100 · prototype

```
const upb_FieldDef * upb_MessageDef_FindFieldByName(const upb_MessageDef * m,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895920"></a>

## upb_MessageDef_FindFieldByNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 102 · prototype

```
UPB_API const upb_FieldDef * upb_MessageDef_FindFieldByNameWithSize(const upb_MessageDef * m,const char * name,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895921"></a>

## upb_MessageDef_FindFieldByNumber

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 104 · prototype

```
UPB_API const upb_FieldDef * upb_MessageDef_FindFieldByNumber(const upb_MessageDef * m,uint32_t i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895922"></a>

## upb_MessageDef_FindOneofByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 106 · prototype

```
const upb_OneofDef * upb_MessageDef_FindOneofByName(const upb_MessageDef * m,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895923"></a>

## upb_MessageDef_FindOneofByNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 108 · prototype

```
UPB_API const upb_OneofDef * upb_MessageDef_FindOneofByNameWithSize(const upb_MessageDef * m,const char * name,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895924"></a>

## upb_MessageDef_FullName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 110 · prototype

```
UPB_API const char * upb_MessageDef_FullName(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895925"></a>

## upb_MessageDef_HasOptions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 111 · prototype

```
bool upb_MessageDef_HasOptions(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895926"></a>

## upb_MessageDef_IsMapEntry

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 112 · prototype

```
bool upb_MessageDef_IsMapEntry(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895927"></a>

## upb_MessageDef_IsMessageSet

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 113 · prototype

```
bool upb_MessageDef_IsMessageSet(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895928"></a>

## upb_MessageDef_MiniDescriptorEncode

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 116 · prototype

```
bool upb_MessageDef_MiniDescriptorEncode(const upb_MessageDef * m,upb_Arena * a,upb_StringView * out)
```

Комментарий исходника

```
Creates a mini descriptor string for a message, returns true on success.
```

<a id="sym-1895929"></a>

## upb_MessageDef_MiniTable

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 119 · prototype

```
UPB_API const upb_MiniTable * upb_MessageDef_MiniTable(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895930"></a>

## upb_MessageDef_Name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 120 · prototype

```
const char * upb_MessageDef_Name(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895931"></a>

## upb_MessageDef_NestedEnum

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 122 · prototype

```
const upb_EnumDef * upb_MessageDef_NestedEnum(const upb_MessageDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895932"></a>

## upb_MessageDef_NestedExtension

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 123 · prototype

```
const upb_FieldDef * upb_MessageDef_NestedExtension(const upb_MessageDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895933"></a>

## upb_MessageDef_NestedMessage

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 125 · prototype

```
const upb_MessageDef * upb_MessageDef_NestedMessage(const upb_MessageDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895934"></a>

## upb_MessageDef_NestedEnumCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 128 · prototype

```
int upb_MessageDef_NestedEnumCount(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895935"></a>

## upb_MessageDef_NestedExtensionCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 129 · prototype

```
int upb_MessageDef_NestedExtensionCount(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895936"></a>

## upb_MessageDef_NestedMessageCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 130 · prototype

```
int upb_MessageDef_NestedMessageCount(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895937"></a>

## upb_MessageDef_Oneof

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 132 · prototype

```
UPB_API const upb_OneofDef * upb_MessageDef_Oneof(const upb_MessageDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895938"></a>

## upb_MessageDef_OneofCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 134 · prototype

```
UPB_API int upb_MessageDef_OneofCount(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895939"></a>

## upb_MessageDef_RealOneofCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 135 · prototype

```
int upb_MessageDef_RealOneofCount(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895940"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 137 · prototype

```
const UPB_DESC(MessageOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895941"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 139 · prototype

```
const UPB_DESC(FeatureSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895942"></a>

## upb_MessageDef_ReservedName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 142 · prototype

```
upb_StringView upb_MessageDef_ReservedName(const upb_MessageDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895943"></a>

## upb_MessageDef_ReservedNameCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 143 · prototype

```
int upb_MessageDef_ReservedNameCount(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895944"></a>

## upb_MessageDef_ReservedRange

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 145 · prototype

```
const upb_MessageReservedRange * upb_MessageDef_ReservedRange(const upb_MessageDef * m,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895945"></a>

## upb_MessageDef_ReservedRangeCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 147 · prototype

```
int upb_MessageDef_ReservedRangeCount(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895946"></a>

## upb_MessageDef_Syntax

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 149 · prototype

```
UPB_API upb_Syntax upb_MessageDef_Syntax(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895947"></a>

## upb_MessageDef_WellKnownType

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_def.h, строка 150 · prototype

```
UPB_API upb_WellKnown upb_MessageDef_WellKnownType(const upb_MessageDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895948"></a>

## upb_MessageReservedRange_Start

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_reserved_range.h, строка 22 · prototype

```
int32_t upb_MessageReservedRange_Start(const upb_MessageReservedRange * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895949"></a>

## upb_MessageReservedRange_End

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/message_reserved_range.h, строка 23 · prototype

```
int32_t upb_MessageReservedRange_End(const upb_MessageReservedRange * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895950"></a>

## upb_MethodDef_ClientStreaming

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 22 · prototype

```
UPB_API bool upb_MethodDef_ClientStreaming(const upb_MethodDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895951"></a>

## upb_MethodDef_FullName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 23 · prototype

```
const char * upb_MethodDef_FullName(const upb_MethodDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895952"></a>

## upb_MethodDef_HasOptions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 24 · prototype

```
bool upb_MethodDef_HasOptions(const upb_MethodDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895953"></a>

## upb_MethodDef_Index

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 25 · prototype

```
int upb_MethodDef_Index(const upb_MethodDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895954"></a>

## upb_MethodDef_InputType

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 26 · prototype

```
UPB_API const upb_MessageDef * upb_MethodDef_InputType(const upb_MethodDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895955"></a>

## upb_MethodDef_Name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 27 · prototype

```
UPB_API const char * upb_MethodDef_Name(const upb_MethodDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895956"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 28 · prototype

```
UPB_API const UPB_DESC(MethodOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895957"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 30 · prototype

```
const UPB_DESC(FeatureSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895958"></a>

## upb_MethodDef_OutputType

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 32 · prototype

```
UPB_API const upb_MessageDef * upb_MethodDef_OutputType(const upb_MethodDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895959"></a>

## upb_MethodDef_ServerStreaming

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 33 · prototype

```
UPB_API bool upb_MethodDef_ServerStreaming(const upb_MethodDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895960"></a>

## upb_MethodDef_Service

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/method_def.h, строка 34 · prototype

```
UPB_API const upb_ServiceDef * upb_MethodDef_Service(const upb_MethodDef * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895961"></a>

## upb_OneofDef_ContainingType

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 22 · prototype

```
UPB_API const upb_MessageDef * upb_OneofDef_ContainingType(const upb_OneofDef * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895962"></a>

## upb_OneofDef_Field

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 24 · prototype

```
UPB_API const upb_FieldDef * upb_OneofDef_Field(const upb_OneofDef * o,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895963"></a>

## upb_OneofDef_FieldCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 25 · prototype

```
UPB_API int upb_OneofDef_FieldCount(const upb_OneofDef * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895964"></a>

## upb_OneofDef_FullName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 26 · prototype

```
const char * upb_OneofDef_FullName(const upb_OneofDef * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895965"></a>

## upb_OneofDef_HasOptions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 27 · prototype

```
bool upb_OneofDef_HasOptions(const upb_OneofDef * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895966"></a>

## upb_OneofDef_Index

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 28 · prototype

```
uint32_t upb_OneofDef_Index(const upb_OneofDef * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895967"></a>

## upb_OneofDef_IsSynthetic

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 29 · prototype

```
bool upb_OneofDef_IsSynthetic(const upb_OneofDef * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895968"></a>

## upb_OneofDef_LookupName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 30 · prototype

```
const upb_FieldDef * upb_OneofDef_LookupName(const upb_OneofDef * o,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895969"></a>

## upb_OneofDef_LookupNameWithSize

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 32 · prototype

```
const upb_FieldDef * upb_OneofDef_LookupNameWithSize(const upb_OneofDef * o,const char * name,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895970"></a>

## upb_OneofDef_LookupNumber

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 35 · prototype

```
const upb_FieldDef * upb_OneofDef_LookupNumber(const upb_OneofDef * o,uint32_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895971"></a>

## upb_OneofDef_Name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 37 · prototype

```
UPB_API const char * upb_OneofDef_Name(const upb_OneofDef * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895972"></a>

## upb_OneofDef_numfields

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 38 · prototype

```
int upb_OneofDef_numfields(const upb_OneofDef * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895973"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 39 · prototype

```
const UPB_DESC(OneofOptions *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895974"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/oneof_def.h, строка 40 · prototype

```
const UPB_DESC(FeatureSet *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895975"></a>

## upb_ServiceDef_File

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 22 · prototype

```
UPB_API const upb_FileDef * upb_ServiceDef_File(const upb_ServiceDef * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895976"></a>

## upb_ServiceDef_FindMethodByName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 23 · prototype

```
const upb_MethodDef * upb_ServiceDef_FindMethodByName(const upb_ServiceDef * s,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895977"></a>

## upb_ServiceDef_FullName

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 25 · prototype

```
UPB_API const char * upb_ServiceDef_FullName(const upb_ServiceDef * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895978"></a>

## upb_ServiceDef_HasOptions

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 26 · prototype

```
bool upb_ServiceDef_HasOptions(const upb_ServiceDef * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895979"></a>

## upb_ServiceDef_Index

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 27 · prototype

```
int upb_ServiceDef_Index(const upb_ServiceDef * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895980"></a>

## upb_ServiceDef_Method

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 28 · prototype

```
UPB_API const upb_MethodDef * upb_ServiceDef_Method(const upb_ServiceDef * s,int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895981"></a>

## upb_ServiceDef_MethodCount

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 30 · prototype

```
UPB_API int upb_ServiceDef_MethodCount(const upb_ServiceDef * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895982"></a>

## upb_ServiceDef_Name

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 31 · prototype

```
const char * upb_ServiceDef_Name(const upb_ServiceDef * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895983"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 32 · prototype

```
UPB_API const UPB_DESC(ServiceOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895984"></a>

## UPB_DESC

Source/ThirdParty/Protobuf/30.0/include/upb/reflection/service_def.h, строка 34 · prototype

```
const UPB_DESC(FeatureSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1895985"></a>

## upb_DebugString

Source/ThirdParty/Protobuf/30.0/include/upb/text/debug_string.h, строка 33 · prototype

```
UPB_API size_t upb_DebugString(const upb_Message * msg,const upb_MiniTable * mt,int options,char * buf,size_t size)
```

Комментарий исходника

```
Encodes the given |msg| to a pseudo-text format: Instead of printing field
name to value entries, it will print field number to value entries; much like
how unknown fields are printed in upb_TextEncode in this directory's
encode.h. |mt| should correspond to the |msg|'s minitable.

Output is placed in the given buffer, and always NULL-terminated.  The output
size (excluding NULL) is returned.  This means that a return value >= |size|
implies that the output was truncated.  (These are the same semantics as
snprintf()).
```

<a id="sym-1895986"></a>

## upb_TextEncode

Source/ThirdParty/Protobuf/30.0/include/upb/text/encode.h, строка 29 · prototype

```
size_t upb_TextEncode(const upb_Message * msg,const upb_MessageDef * m,const upb_DefPool * ext_pool,int options,char * buf,size_t size)
```

Комментарий исходника

```
Encodes the given |msg| to text format.  The message's reflection is given in
|m|.  The symtab in |symtab| is used to find extensions (if NULL, extensions
will not be printed).

Output is placed in the given buffer, and always NULL-terminated.  The output
size (excluding NULL) is returned.  This means that a return value >= |size|
implies that the output was truncated.  (These are the same semantics as
snprintf()).
```

<a id="sym-1895987"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 36 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_TextEncode_PutBytes)
```

AST · строки 36–50

```
39 Объявляет — size_t have = e->end - e->ptr;
40 Если (UPB_LIKELY(have >= len))
41   Вызывает memcpy(e->ptr, data, len)
42   Обновляет e->ptr операцией += с len
43 Иначе
44   Если (have)
45     Вызывает memcpy(e->ptr, data, have)
46     Обновляет e->ptr операцией += с have
48   Обновляет e->overflow операцией += с (len - have)
```

<a id="sym-1895988"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 52 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_TextEncode_PutStr)
```

AST · строки 52–55

```
54 Вызывает UPB_PRIVATE(_upb_TextEncode_PutBytes)(e, str, strlen(str))
```

<a id="sym-1895989"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 57 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_TextEncode_Printf)
```

AST · строки 57–73

```
59 Объявляет — size_t n;
60 Объявляет — size_t have = e->end - e->ptr;
61 Объявляет — va_list args;
63 Вызывает va_start(args, fmt)
64 Записывает в n значение _upb_vsnprintf(e->ptr, have, fmt, args)
65 Вызывает va_end(args)
67 Если (UPB_LIKELY(have > n))
68   Обновляет e->ptr операцией += с n
69 Иначе
70   Записывает в e->ptr значение UPB_PTRADD(e->ptr, have)
71   Обновляет e->overflow операцией += с (n - have)
```

<a id="sym-1895990"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 75 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_TextEncode_Indent)
```

AST · строки 75–82

```
76 Если ((e->options & UPB_TXTENC_SINGLELINE) == 0)
77   Объявляет — int i = e->indent_depth;
78   Цикл с условием — while (i-- > 0)
79     Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "  ")
```

<a id="sym-1895991"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 84 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_TextEncode_EndField)
```

AST · строки 84–90

```
85 Если (e->options & UPB_TXTENC_SINGLELINE)
86   Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, " ")
87 Иначе
88   Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\n")
```

<a id="sym-1895992"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 92 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_TextEncode_Escaped)
```

AST · строки 92–117

```
94 Выбор ветви — switch (ch)
95   Ветка '\n'
96     Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\\n")
97     Выходит из ближайшего цикла или switch — break;
98   Ветка '\r'
99     Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\\r")
100     Выходит из ближайшего цикла или switch — break;
101   Ветка '\t'
102     Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\\t")
103     Выходит из ближайшего цикла или switch — break;
104   Ветка '\"'
105     Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\\\"")
106     Выходит из ближайшего цикла или switch — break;
107   Ветка '\''
108     Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\\'")
109     Выходит из ближайшего цикла или switch — break;
110   Ветка '\\'
111     Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\\\\")
112     Выходит из ближайшего цикла или switch — break;
113   Ветка default
114     Вызывает UPB_PRIVATE(_upb_TextEncode_Printf)(e, "\\%03o", ch)
115     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1895993"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 121 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_DefinitelyNeedsEscape)
```

AST · строки 121–131

```
122 Если (ch < 32)
122   Возвращает true
123 Выбор ветви — switch (ch)
124   Ветка '\"'
125   Ветка '\''
126   Ветка '\\'
127   Ветка 127
128     Возвращает true
130 Возвращает false
```

<a id="sym-1895994"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 133 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_AsciiIsPrint)
```

AST · строки 133–135

```
134 Возвращает ch >= 32 && ch < 127
```

<a id="sym-1895995"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 139 · function

```
UPB_INLINE bool UPB_PRIVATE(_upb_NeedsUtf8Validation)
```

Результат определяет оператор > для левого операнда ch и правого операнда 127.

AST · строки 139–141

```
140 Возвращает ch > 127
```

<a id="sym-1895996"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 151 · function

```
UPB_INLINE size_t UPB_PRIVATE(_SkipPassthroughBytes)
```

AST · строки 151–175

```
153 Цикл — for (size_t i = 0; i < size; i++)
154   Объявляет — unsigned char uc = ptr[i];
155   Если (UPB_PRIVATE(_upb_DefinitelyNeedsEscape)(uc))
155     Возвращает i
156   Если (UPB_PRIVATE(_upb_NeedsUtf8Validation)(uc))
164     Объявляет — size_t end = i + 1;
165     Цикл — for (; end < size; end++)
166       Если (!UPB_PRIVATE(_upb_NeedsUtf8Validation)(ptr[end]))
166         Выходит из ближайшего цикла или switch — break;
168     Объявляет — size_t n = end - i;
169     Объявляет — size_t ok = utf8_range_ValidPrefix(ptr + i, n);
170     Если (ok != n)
170       Возвращает i + ok
171     Обновляет i операцией += с ok - 1
174 Возвращает size
```

<a id="sym-1895997"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 177 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_HardenedPrintString)
```

AST · строки 177–201

```
185 Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\"")
186 Объявляет — const char* end = ptr + len;
187 Цикл с условием — while (ptr < end)
188   Объявляет — size_t n = UPB_PRIVATE(_SkipPassthroughBytes)(ptr, end - ptr);
189   Если (n != 0)
190     Вызывает UPB_PRIVATE(_upb_TextEncode_PutBytes)(e, ptr, n)
191     Обновляет ptr операцией += с n
192     Если (ptr == end)
192       Выходит из ближайшего цикла или switch — break;
197   Вызывает UPB_PRIVATE(_upb_TextEncode_Escaped)(e, *ptr)
198   Операция — ptr++
200 Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\"")
```

<a id="sym-1895998"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 203 · function

```
UPB_INLINE void UPB_PRIVATE(_upb_TextEncode_Bytes)
```

AST · строки 203–217

```
205 Объявляет — const char* ptr = data.data;
206 Объявляет — const char* end = ptr + data.size;
207 Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\"")
208 Цикл — for (; ptr < end; ptr++)
209   Объявляет — unsigned char uc = *ptr;
210   Если (UPB_PRIVATE(_upb_AsciiIsPrint)(uc))
211     Вызывает UPB_PRIVATE(_upb_TextEncode_PutBytes)(e, ptr, 1)
212   Иначе
213     Вызывает UPB_PRIVATE(_upb_TextEncode_Escaped)(e, uc)
216 Вызывает UPB_PRIVATE(_upb_TextEncode_PutStr)(e, "\"")
```

<a id="sym-1895999"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 219 · function

```
UPB_INLINE size_t UPB_PRIVATE(_upb_TextEncode_Nullz)
```

AST · строки 219–228

```
220 Объявляет — size_t ret = e->ptr - e->buf + e->overflow;
222 Если (size > 0)
223   Если (e->ptr == e->end)
223     Операция — e->ptr--
224   Записывает в *e->ptr значение '\0'
227 Возвращает ret
```

<a id="sym-1896000"></a>

## UPB_PRIVATE

Source/ThirdParty/Protobuf/30.0/include/upb/text/internal/encode.h, строка 230 · prototype

```
const char * UPB_PRIVATE(_upb_TextEncode_Unknown)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 241](symbols-1888.md#sym-1887151) · [строка 253](symbols-1888.md#sym-1887152) · [строка 262](symbols-1888.md#sym-1887153) · [строка 273](symbols-1888.md#sym-1887154)

