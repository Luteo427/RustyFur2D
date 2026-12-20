# Записи 1897001–1898000

[По модулям](README.md) · [Предыдущий том](symbols-1897.md) · [Следующий том](symbols-1899.md)

<a id="sym-1897001"></a>

## _PyAST_Starred

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 783 · prototype

```
expr_ty _PyAST_Starred(expr_ty value,expr_context_ty ctx,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897002"></a>

## _PyAST_Name

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 786 · prototype

```
expr_ty _PyAST_Name(identifier id,expr_context_ty ctx,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897003"></a>

## _PyAST_List

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 789 · prototype

```
expr_ty _PyAST_List(asdl_expr_seq * elts,expr_context_ty ctx,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897004"></a>

## _PyAST_Tuple

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 792 · prototype

```
expr_ty _PyAST_Tuple(asdl_expr_seq * elts,expr_context_ty ctx,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897005"></a>

## _PyAST_Slice

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 795 · prototype

```
expr_ty _PyAST_Slice(expr_ty lower,expr_ty upper,expr_ty step,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897006"></a>

## _PyAST_comprehension

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 798 · prototype

```
comprehension_ty _PyAST_comprehension(expr_ty target,expr_ty iter,asdl_expr_seq * ifs,int is_async,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897007"></a>

## _PyAST_ExceptHandler

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 801 · prototype

```
excepthandler_ty _PyAST_ExceptHandler(expr_ty type,identifier name,asdl_stmt_seq * body,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897008"></a>

## _PyAST_arguments

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 805 · prototype

```
arguments_ty _PyAST_arguments(asdl_arg_seq * posonlyargs,asdl_arg_seq * args,arg_ty vararg,asdl_arg_seq * kwonlyargs,asdl_expr_seq * kw_defaults,arg_ty kwarg,asdl_expr_seq * defaults,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897009"></a>

## _PyAST_arg

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 809 · prototype

```
arg_ty _PyAST_arg(identifier arg,expr_ty annotation,string type_comment,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897010"></a>

## _PyAST_keyword

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 812 · prototype

```
keyword_ty _PyAST_keyword(identifier arg,expr_ty value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897011"></a>

## _PyAST_alias

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 815 · prototype

```
alias_ty _PyAST_alias(identifier name,identifier asname,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897012"></a>

## _PyAST_withitem

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 818 · prototype

```
withitem_ty _PyAST_withitem(expr_ty context_expr,expr_ty optional_vars,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897013"></a>

## _PyAST_match_case

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 820 · prototype

```
match_case_ty _PyAST_match_case(pattern_ty pattern,expr_ty guard,asdl_stmt_seq * body,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897014"></a>

## _PyAST_MatchValue

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 822 · prototype

```
pattern_ty _PyAST_MatchValue(expr_ty value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897015"></a>

## _PyAST_MatchSingleton

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 824 · prototype

```
pattern_ty _PyAST_MatchSingleton(constant value,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897016"></a>

## _PyAST_MatchSequence

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 827 · prototype

```
pattern_ty _PyAST_MatchSequence(asdl_pattern_seq * patterns,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897017"></a>

## _PyAST_MatchMapping

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 830 · prototype

```
pattern_ty _PyAST_MatchMapping(asdl_expr_seq * keys,asdl_pattern_seq * patterns,identifier rest,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897018"></a>

## _PyAST_MatchClass

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 834 · prototype

```
pattern_ty _PyAST_MatchClass(expr_ty cls,asdl_pattern_seq * patterns,asdl_identifier_seq * kwd_attrs,asdl_pattern_seq * kwd_patterns,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897019"></a>

## _PyAST_MatchStar

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 838 · prototype

```
pattern_ty _PyAST_MatchStar(identifier name,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897020"></a>

## _PyAST_MatchAs

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 840 · prototype

```
pattern_ty _PyAST_MatchAs(pattern_ty pattern,identifier name,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897021"></a>

## _PyAST_MatchOr

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 843 · prototype

```
pattern_ty _PyAST_MatchOr(asdl_pattern_seq * patterns,int lineno,int col_offset,int end_lineno,int end_col_offset,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897022"></a>

## _PyAST_TypeIgnore

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 846 · prototype

```
type_ignore_ty _PyAST_TypeIgnore(int lineno,string tag,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897023"></a>

## PyAST_mod2obj

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 849 · prototype

```
PyObject * PyAST_mod2obj(mod_ty t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897024"></a>

## PyAST_obj2mod

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 850 · prototype

```
mod_ty PyAST_obj2mod(PyObject * ast,PyArena * arena,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897025"></a>

## PyAST_Check

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 851 · prototype

```
int PyAST_Check(PyObject * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897026"></a>

## _PyAST_Validate

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 853 · prototype

```
int _PyAST_Validate(mod_ty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897027"></a>

## _PyAST_ExprAsUnicode

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 856 · prototype

```
PyObject * _PyAST_ExprAsUnicode(expr_ty)
```

Комментарий исходника

```
_PyAST_ExprAsUnicode is defined in ast_unparse.c
```

<a id="sym-1897028"></a>

## _PyAST_GetDocString

Source/ThirdParty/Python3/Win64/include/internal/pycore_ast.h, строка 861 · prototype

```
PyObject * _PyAST_GetDocString(asdl_stmt_seq *)
```

Комментарий исходника

```
Return the borrowed reference to the first literal string in the
sequence of statements or NULL if it doesn't start from a literal string.
Doesn't set exception.
```

<a id="sym-1897029"></a>

## _Py_atomic_size_get

Source/ThirdParty/Python3/Win64/include/internal/pycore_atomic_funcs.h, строка 30 · function

```
Py_ssize_t _Py_atomic_size_get(Py_ssize_t * var)
```

Возвращает результат __atomic_load_n с аргументами var, __ATOMIC_SEQ_CST. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает __atomic_load_n(var, __ATOMIC_SEQ_CST)
```

<a id="sym-1897030"></a>

## _Py_atomic_size_set

Source/ThirdParty/Python3/Win64/include/internal/pycore_atomic_funcs.h, строка 35 · function

```
void _Py_atomic_size_set(Py_ssize_t * var,Py_ssize_t value)
```

Передаёт управление __atomic_store_n с аргументами var, value, __ATOMIC_SEQ_CST. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает __atomic_store_n(var, value, __ATOMIC_SEQ_CST)
```

<a id="sym-1897031"></a>

## _Py_bswap16

Source/ThirdParty/Python3/Win64/include/internal/pycore_bitutils.h, строка 34 · function

```
uint16_t _Py_bswap16(uint16_t word)
```

AST · строки 34–46

```
36 Ветка препроцессора — #if defined(_PY_HAVE_BUILTIN_BSWAP) || _Py__has_builtin(__builtin_bswap16)
37   Возвращает __builtin_bswap16(word)
38   Ветка препроцессора — #elif defined(_MSC_VER)
39     Вызывает Py_BUILD_ASSERT(sizeof(word) == sizeof(unsigned short))
40     Возвращает _byteswap_ushort(word)
41     Ветка препроцессора — #else
43       Возвращает ( ((word & UINT16_C(0x00FF)) << 8) | ((word & UINT16_C(0xFF00)) >> 8))
```

<a id="sym-1897032"></a>

## _Py_bswap32

Source/ThirdParty/Python3/Win64/include/internal/pycore_bitutils.h, строка 49 · function

```
uint32_t _Py_bswap32(uint32_t word)
```

AST · строки 49–63

```
51 Ветка препроцессора — #if defined(_PY_HAVE_BUILTIN_BSWAP) || _Py__has_builtin(__builtin_bswap32)
52   Возвращает __builtin_bswap32(word)
53   Ветка препроцессора — #elif defined(_MSC_VER)
54     Вызывает Py_BUILD_ASSERT(sizeof(word) == sizeof(unsigned long))
55     Возвращает _byteswap_ulong(word)
56     Ветка препроцессора — #else
58       Возвращает ( ((word & UINT32_C(0x000000FF)) << 24) | ((word & UINT32_C(0x0000FF00)) << 8) | ((word & UINT32_C(0x00FF0000)) >> 8) | ((word & UINT32_C(0xFF000000)) >> 24))
```

<a id="sym-1897033"></a>

## _Py_bswap64

Source/ThirdParty/Python3/Win64/include/internal/pycore_bitutils.h, строка 66 · function

```
uint64_t _Py_bswap64(uint64_t word)
```

AST · строки 66–83

```
68 Ветка препроцессора — #if defined(_PY_HAVE_BUILTIN_BSWAP) || _Py__has_builtin(__builtin_bswap64)
69   Возвращает __builtin_bswap64(word)
70   Ветка препроцессора — #elif defined(_MSC_VER)
71     Возвращает _byteswap_uint64(word)
72     Ветка препроцессора — #else
74       Возвращает ( ((word & UINT64_C(0x00000000000000FF)) << 56) | ((word & UINT64_C(0x000000000000FF00)) << 40) | ((word & UINT64_C(0x0000000000FF0000)) << 24) | ((word & UINT64_C(0x00000000FF000000)) << 8) | ((word & UINT64_C(0x000000FF00000000)) >> 8) | ((word & UINT64_C(0x0000FF0000000000)) >> 24) | ((word & UINT64_C(0x00FF000000000000)) >> 40) | ((word & UINT64_C(0xFF00000000000000)) >> 56))
```

<a id="sym-1897034"></a>

## _Py_popcount32

Source/ThirdParty/Python3/Win64/include/internal/pycore_bitutils.h, строка 95 · function

```
int _Py_popcount32(uint32_t x)
```

AST · строки 95–140

```
97 Ветка препроцессора — #if (defined(__clang__) || defined(__GNUC__))
99   Ветка препроцессора — #if SIZEOF_INT >= 4
100     Вызывает Py_BUILD_ASSERT(sizeof(x) <= sizeof(unsigned int))
101     Возвращает __builtin_popcount(x)
102     Ветка препроцессора — #else
105       Вызывает Py_BUILD_ASSERT(sizeof(x) <= sizeof(unsigned long))
106       Возвращает __builtin_popcountl(x)
109   Ветка препроцессора — #else
113     Объявляет — const uint32_t M1 = 0x55555555;
115     Объявляет — const uint32_t M2 = 0x33333333;
117     Объявляет — const uint32_t M4 = 0x0F0F0F0F;
120     Записывает в x значение x - ((x >> 1) & M1)
122     Записывает в x значение (x & M2) + ((x >> 2) & M2)
124     Записывает в x значение (x + (x >> 4)) & M4
138     Возвращает (uint32_t)(x * 0x01010101U) >> 24
```

<a id="sym-1897035"></a>

## _Py_bit_length

Source/ThirdParty/Python3/Win64/include/internal/pycore_bitutils.h, строка 146 · function

```
int _Py_bit_length(unsigned long x)
```

AST · строки 146–180

```
148 Ветка препроцессора — #if (defined(__clang__) || defined(__GNUC__))
149   Если (x != 0)
152     Возвращает (int)sizeof(unsigned long) * 8 - __builtin_clzl(x)
154   Иначе
155     Возвращает 0
157   Ветка препроцессора — #elif defined(_MSC_VER)
159     Вызывает Py_BUILD_ASSERT(sizeof(unsigned long) <= 4)
160     Объявляет — unsigned long msb;
161     Если (_BitScanReverse(&msb, x))
162       Возвращает (int)msb + 1
164     Иначе
165       Возвращает 0
167     Ветка препроцессора — #else
168       Объявляет — const int BIT_LENGTH_TABLE[32] = { 0, 1, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5 };
172       Объявляет — int msb = 0;
173       Цикл с условием — while (x >= 32)
174         Обновляет msb операцией += с 6
175         Обновляет x операцией >>= с 6
177       Обновляет msb операцией += с BIT_LENGTH_TABLE[x]
178       Возвращает msb
```

<a id="sym-1897036"></a>

## _BlocksOutputBuffer_InitAndGrow

Source/ThirdParty/Python3/Win64/include/internal/pycore_blocks_output_buffer.h, строка 102 · function

```
Py_ssize_t _BlocksOutputBuffer_InitAndGrow(_BlocksOutputBuffer * buffer,const Py_ssize_t max_length,void ** next_out)
```

AST · строки 102–139

```
106 Объявляет — PyObject *b;
107 Объявляет — Py_ssize_t block_size;
110 Вызывает assert(buffer->list == NULL)
113 Если (0 <= max_length && max_length < BUFFER_BLOCK_SIZE[0])
114   Записывает в block_size значение max_length
115 Иначе
116   Записывает в block_size значение BUFFER_BLOCK_SIZE[0]
120 Записывает в b значение PyBytes_FromStringAndSize(NULL, block_size)
121 Если (b == NULL)
122   Возвращает -1
126 Записывает в buffer->list значение PyList_New(1)
127 Если (buffer->list == NULL)
128   Вызывает Py_DECREF(b)
129   Возвращает -1
131 Вызывает PyList_SET_ITEM(buffer->list, 0, b)
134 Записывает в buffer->allocated значение block_size
135 Записывает в buffer->max_length значение max_length
137 Записывает в *next_out значение PyBytes_AS_STRING(b)
138 Возвращает block_size
```

<a id="sym-1897037"></a>

## _BlocksOutputBuffer_InitWithSize

Source/ThirdParty/Python3/Win64/include/internal/pycore_blocks_output_buffer.h, строка 150 · function

```
Py_ssize_t _BlocksOutputBuffer_InitWithSize(_BlocksOutputBuffer * buffer,const Py_ssize_t init_size,void ** next_out)
```

AST · строки 150–180

```
154 Объявляет — PyObject *b;
157 Вызывает assert(buffer->list == NULL)
160 Записывает в b значение PyBytes_FromStringAndSize(NULL, init_size)
161 Если (b == NULL)
162   Вызывает PyErr_SetString(PyExc_MemoryError, unable_allocate_msg)
163   Возвращает -1
167 Записывает в buffer->list значение PyList_New(1)
168 Если (buffer->list == NULL)
169   Вызывает Py_DECREF(b)
170   Возвращает -1
172 Вызывает PyList_SET_ITEM(buffer->list, 0, b)
175 Записывает в buffer->allocated значение init_size
176 Записывает в buffer->max_length значение -1
178 Записывает в *next_out значение PyBytes_AS_STRING(b)
179 Возвращает init_size
```

<a id="sym-1897038"></a>

## _BlocksOutputBuffer_Grow

Source/ThirdParty/Python3/Win64/include/internal/pycore_blocks_output_buffer.h, строка 188 · function

```
Py_ssize_t _BlocksOutputBuffer_Grow(_BlocksOutputBuffer * buffer,void ** next_out,const Py_ssize_t avail_out)
```

AST · строки 188–245

```
192 Объявляет — PyObject *b;
193 Объявляет — const Py_ssize_t list_len = Py_SIZE(buffer->list);
194 Объявляет — Py_ssize_t block_size;
197 Если (avail_out != 0)
198   Вызывает PyErr_SetString(PyExc_SystemError, "avail_out is non-zero in _BlocksOutputBuffer_Grow().")
200   Возвращает -1
204 Если (list_len < (Py_ssize_t) Py_ARRAY_LENGTH(BUFFER_BLOCK_SIZE))
205   Записывает в block_size значение BUFFER_BLOCK_SIZE[list_len]
206 Иначе
207   Записывает в block_size значение BUFFER_BLOCK_SIZE[Py_ARRAY_LENGTH(BUFFER_BLOCK_SIZE) - 1]
211 Если (buffer->max_length >= 0)
213   Объявляет — Py_ssize_t rest = buffer->max_length - buffer->allocated;
214   Вызывает assert(rest > 0)
217   Если (block_size > rest)
218     Записывает в block_size значение rest
223 Если (block_size > PY_SSIZE_T_MAX - buffer->allocated)
224   Вызывает PyErr_SetString(PyExc_MemoryError, unable_allocate_msg)
225   Возвращает -1
229 Записывает в b значение PyBytes_FromStringAndSize(NULL, block_size)
230 Если (b == NULL)
231   Вызывает PyErr_SetString(PyExc_MemoryError, unable_allocate_msg)
232   Возвращает -1
234 Если (PyList_Append(buffer->list, b) < 0)
235   Вызывает Py_DECREF(b)
236   Возвращает -1
238 Вызывает Py_DECREF(b)
241 Обновляет buffer->allocated операцией += с block_size
243 Записывает в *next_out значение PyBytes_AS_STRING(b)
244 Возвращает block_size
```

<a id="sym-1897039"></a>

## _BlocksOutputBuffer_GetDataSize

Source/ThirdParty/Python3/Win64/include/internal/pycore_blocks_output_buffer.h, строка 249 · function

```
Py_ssize_t _BlocksOutputBuffer_GetDataSize(_BlocksOutputBuffer * buffer,const Py_ssize_t avail_out)
```

AST · строки 249–253

```
252 Возвращает buffer->allocated - avail_out
```

<a id="sym-1897040"></a>

## _BlocksOutputBuffer_Finish

Source/ThirdParty/Python3/Win64/include/internal/pycore_blocks_output_buffer.h, строка 261 · function

```
PyObject * _BlocksOutputBuffer_Finish(_BlocksOutputBuffer * buffer,const Py_ssize_t avail_out)
```

AST · строки 261–305

```
264 Объявляет — PyObject *result, *block;
265 Объявляет — const Py_ssize_t list_len = Py_SIZE(buffer->list);
268 Если ((list_len == 1 && avail_out == 0) || (list_len == 2 && Py_SIZE(PyList_GET_ITEM(buffer->list, 1)) == avail_out))
271   Записывает в block значение PyList_GET_ITEM(buffer->list, 0)
272   Вызывает Py_INCREF(block)
274   Вызывает Py_CLEAR(buffer->list)
275   Возвращает block
279 Записывает в result значение PyBytes_FromStringAndSize(NULL, buffer->allocated - avail_out)
280 Если (result == NULL)
281   Вызывает PyErr_SetString(PyExc_MemoryError, unable_allocate_msg)
282   Возвращает NULL
286 Если (list_len > 0)
287   Объявляет — char *posi = PyBytes_AS_STRING(result);
290   Объявляет — Py_ssize_t i = 0;
291   Цикл — for (; i < list_len-1; i++)
292     Записывает в block значение PyList_GET_ITEM(buffer->list, i)
293     Вызывает memcpy(posi, PyBytes_AS_STRING(block), Py_SIZE(block))
294     Обновляет posi операцией += с Py_SIZE(block)
297   Записывает в block значение PyList_GET_ITEM(buffer->list, i)
298   Вызывает memcpy(posi, PyBytes_AS_STRING(block), Py_SIZE(block) - avail_out)
299 Иначе
300   Вызывает assert(Py_SIZE(result) == 0)
303 Вызывает Py_CLEAR(buffer->list)
304 Возвращает result
```

<a id="sym-1897041"></a>

## _BlocksOutputBuffer_OnError

Source/ThirdParty/Python3/Win64/include/internal/pycore_blocks_output_buffer.h, строка 309 · function

```
void _BlocksOutputBuffer_OnError(_BlocksOutputBuffer * buffer)
```

Передаёт управление Py_CLEAR с аргументами buffer->list. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает Py_CLEAR(buffer->list)
```

<a id="sym-1897042"></a>

## _Py_bytes_isspace

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 13 · prototype

```
PyObject * _Py_bytes_isspace(const char * cptr,Py_ssize_t len)
```

Комментарий исходника

```
The internal implementation behind PyBytes (bytes) and PyByteArray (bytearray)
methods of the given names, they operate on ASCII byte strings.
```

<a id="sym-1897043"></a>

## _Py_bytes_isalpha

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 14 · prototype

```
PyObject * _Py_bytes_isalpha(const char * cptr,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897044"></a>

## _Py_bytes_isalnum

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 15 · prototype

```
PyObject * _Py_bytes_isalnum(const char * cptr,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897045"></a>

## _Py_bytes_isascii

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 16 · prototype

```
PyObject * _Py_bytes_isascii(const char * cptr,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897046"></a>

## _Py_bytes_isdigit

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 17 · prototype

```
PyObject * _Py_bytes_isdigit(const char * cptr,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897047"></a>

## _Py_bytes_islower

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 18 · prototype

```
PyObject * _Py_bytes_islower(const char * cptr,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897048"></a>

## _Py_bytes_isupper

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 19 · prototype

```
PyObject * _Py_bytes_isupper(const char * cptr,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897049"></a>

## _Py_bytes_istitle

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 20 · prototype

```
PyObject * _Py_bytes_istitle(const char * cptr,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897050"></a>

## _Py_bytes_lower

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 23 · prototype

```
void _Py_bytes_lower(char * result,const char * cptr,Py_ssize_t len)
```

Комментарий исходника

```
These store their len sized answer in the given preallocated *result arg.
```

<a id="sym-1897051"></a>

## _Py_bytes_upper

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 24 · prototype

```
void _Py_bytes_upper(char * result,const char * cptr,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897052"></a>

## _Py_bytes_title

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 25 · prototype

```
void _Py_bytes_title(char * result,const char * s,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897053"></a>

## _Py_bytes_capitalize

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 26 · prototype

```
void _Py_bytes_capitalize(char * result,const char * s,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897054"></a>

## _Py_bytes_swapcase

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 27 · prototype

```
void _Py_bytes_swapcase(char * result,const char * s,Py_ssize_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897055"></a>

## _Py_bytes_find

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 29 · prototype

```
PyObject * _Py_bytes_find(const char * str,Py_ssize_t len,PyObject * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897056"></a>

## _Py_bytes_index

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 30 · prototype

```
PyObject * _Py_bytes_index(const char * str,Py_ssize_t len,PyObject * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897057"></a>

## _Py_bytes_rfind

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 31 · prototype

```
PyObject * _Py_bytes_rfind(const char * str,Py_ssize_t len,PyObject * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897058"></a>

## _Py_bytes_rindex

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 32 · prototype

```
PyObject * _Py_bytes_rindex(const char * str,Py_ssize_t len,PyObject * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897059"></a>

## _Py_bytes_count

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 33 · prototype

```
PyObject * _Py_bytes_count(const char * str,Py_ssize_t len,PyObject * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897060"></a>

## _Py_bytes_contains

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 34 · prototype

```
int _Py_bytes_contains(const char * str,Py_ssize_t len,PyObject * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897061"></a>

## _Py_bytes_startswith

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 35 · prototype

```
PyObject * _Py_bytes_startswith(const char * str,Py_ssize_t len,PyObject * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897062"></a>

## _Py_bytes_endswith

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 36 · prototype

```
PyObject * _Py_bytes_endswith(const char * str,Py_ssize_t len,PyObject * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897063"></a>

## _Py_bytes_maketrans

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytes_methods.h, строка 39 · prototype

```
PyObject * _Py_bytes_maketrans(Py_buffer * frm,Py_buffer * to)
```

Комментарий исходника

```
The maketrans() static method.
```

<a id="sym-1897064"></a>

## _PyBytes_InitTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytesobject.h, строка 14 · prototype

```
PyStatus _PyBytes_InitTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897065"></a>

## _PyBytes_Find

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytesobject.h, строка 26 · prototype

```
Py_ssize_t _PyBytes_Find(const char * haystack,Py_ssize_t len_haystack,const char * needle,Py_ssize_t len_needle,Py_ssize_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897066"></a>

## _PyBytes_ReverseFind

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytesobject.h, строка 32 · prototype

```
Py_ssize_t _PyBytes_ReverseFind(const char * haystack,Py_ssize_t len_haystack,const char * needle,Py_ssize_t len_needle,Py_ssize_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897067"></a>

## _PyBytes_Repeat

Source/ThirdParty/Python3/Win64/include/internal/pycore_bytesobject.h, строка 46 · prototype

```
void _PyBytes_Repeat(char * dest,Py_ssize_t len_dest,const char * src,Py_ssize_t len_src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897068"></a>

## _PyObject_Call_Prepend

Source/ThirdParty/Python3/Win64/include/internal/pycore_call.h, строка 13 · prototype

```
PyObject * _PyObject_Call_Prepend(PyThreadState * tstate,PyObject * callable,PyObject * obj,PyObject * args,PyObject * kwargs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897069"></a>

## _PyObject_FastCallDictTstate

Source/ThirdParty/Python3/Win64/include/internal/pycore_call.h, строка 20 · prototype

```
PyObject * _PyObject_FastCallDictTstate(PyThreadState * tstate,PyObject * callable,PyObject * const * args,size_t nargsf,PyObject * kwargs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897070"></a>

## _PyObject_Call

Source/ThirdParty/Python3/Win64/include/internal/pycore_call.h, строка 27 · prototype

```
PyObject * _PyObject_Call(PyThreadState * tstate,PyObject * callable,PyObject * args,PyObject * kwargs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897071"></a>

## _PyObject_CallMethodFormat

Source/ThirdParty/Python3/Win64/include/internal/pycore_call.h, строка 33 · prototype

```
PyObject * _PyObject_CallMethodFormat(PyThreadState * tstate,PyObject * callable,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897072"></a>

## _PyVectorcall_FunctionInline

Source/ThirdParty/Python3/Win64/include/internal/pycore_call.h, строка 39 · function

```
vectorcallfunc _PyVectorcall_FunctionInline(PyObject * callable)
```

AST · строки 39–55

```
41 Вызывает assert(callable != NULL)
43 Объявляет — PyTypeObject *tp = Py_TYPE(callable);
44 Если (!PyType_HasFeature(tp, Py_TPFLAGS_HAVE_VECTORCALL))
45   Возвращает NULL
47 Вызывает assert(PyCallable_Check(callable))
49 Объявляет — Py_ssize_t offset = tp->tp_vectorcall_offset;
50 Вызывает assert(offset > 0)
52 Объявляет — vectorcallfunc ptr;
53 Вызывает memcpy(&ptr, (char *) callable + offset, sizeof(ptr))
54 Возвращает ptr
```

<a id="sym-1897073"></a>

## _PyObject_VectorcallTstate

Source/ThirdParty/Python3/Win64/include/internal/pycore_call.h, строка 77 · function

```
PyObject * _PyObject_VectorcallTstate(PyThreadState * tstate,PyObject * callable,PyObject * const * args,size_t nargsf,PyObject * kwnames)
```

AST · строки 77–94

```
81 Объявляет — vectorcallfunc func;
82 Объявляет — PyObject *res;
84 Вызывает assert(kwnames == NULL || PyTuple_Check(kwnames))
85 Вызывает assert(args != NULL || PyVectorcall_NARGS(nargsf) == 0)
87 Записывает в func значение _PyVectorcall_FunctionInline(callable)
88 Если (func == NULL)
89   Объявляет — Py_ssize_t nargs = PyVectorcall_NARGS(nargsf);
90   Возвращает _PyObject_MakeTpCall(tstate, callable, args, nargs, kwnames)
92 Записывает в res значение func(callable, args, nargsf, kwnames)
93 Возвращает _Py_CheckFunctionResult(tstate, callable, res, NULL)
```

<a id="sym-1897074"></a>

## _PyObject_CallNoArgsTstate

Source/ThirdParty/Python3/Win64/include/internal/pycore_call.h, строка 98 · function

```
PyObject * _PyObject_CallNoArgsTstate(PyThreadState * tstate,PyObject * func)
```

Возвращает результат _PyObject_VectorcallTstate с аргументами tstate, func, NULL, 0, NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает _PyObject_VectorcallTstate(tstate, func, NULL, 0, NULL)
```

<a id="sym-1897075"></a>

## _PyObject_CallNoArgs

Source/ThirdParty/Python3/Win64/include/internal/pycore_call.h, строка 105 · function

```
PyObject * _PyObject_CallNoArgs(PyObject * func)
```

AST · строки 105–108

```
106 Объявляет — PyThreadState *tstate = _PyThreadState_GET();
107 Возвращает _PyObject_VectorcallTstate(tstate, func, NULL, 0, NULL)
```

<a id="sym-1897076"></a>

## _PyObject_FastCallTstate

Source/ThirdParty/Python3/Win64/include/internal/pycore_call.h, строка 112 · function

```
PyObject * _PyObject_FastCallTstate(PyThreadState * tstate,PyObject * func,PyObject * const * args,Py_ssize_t nargs)
```

AST · строки 112–115

```
114 Возвращает _PyObject_VectorcallTstate(tstate, func, args, (size_t)nargs, NULL)
```

<a id="sym-1897077"></a>

## _Py_FinishPendingCalls

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 30 · prototype

```
void _Py_FinishPendingCalls(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897078"></a>

## _PyEval_InitRuntimeState

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 31 · prototype

```
void _PyEval_InitRuntimeState(struct _ceval_runtime_state *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897079"></a>

## _PyEval_InitState

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 32 · prototype

```
void _PyEval_InitState(struct _ceval_state *,PyThread_type_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897080"></a>

## _PyEval_FiniState

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 33 · prototype

```
void _PyEval_FiniState(struct _ceval_state * ceval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897081"></a>

## _PyEval_SignalReceived

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 34 · prototype

```
void _PyEval_SignalReceived(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897082"></a>

## _PyEval_AddPendingCall

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 35 · prototype

```
int _PyEval_AddPendingCall(PyInterpreterState * interp,int (* func)(void *),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897083"></a>

## _PyEval_SignalAsyncExc

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 39 · prototype

```
void _PyEval_SignalAsyncExc(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897084"></a>

## _PyEval_ReInitThreads

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 41 · prototype

```
PyStatus _PyEval_ReInitThreads(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897085"></a>

## _PyEval_CallTracing

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 45 · prototype

```
PyObject * _PyEval_CallTracing(PyObject * func,PyObject * args)
```

Комментарий исходника

```
Used by sys.call_tracing()
```

<a id="sym-1897086"></a>

## _PyEval_GetAsyncGenFirstiter

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 48 · prototype

```
PyObject * _PyEval_GetAsyncGenFirstiter(void)
```

Комментарий исходника

```
Used by sys.get_asyncgen_hooks()
```

<a id="sym-1897087"></a>

## _PyEval_GetAsyncGenFinalizer

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 49 · prototype

```
PyObject * _PyEval_GetAsyncGenFinalizer(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897088"></a>

## _PyEval_SetAsyncGenFirstiter

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 52 · prototype

```
int _PyEval_SetAsyncGenFirstiter(PyObject *)
```

Комментарий исходника

```
Used by sys.set_asyncgen_hooks()
```

<a id="sym-1897089"></a>

## _PyEval_SetAsyncGenFinalizer

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 53 · prototype

```
int _PyEval_SetAsyncGenFinalizer(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897090"></a>

## _PyEval_GetCoroutineOriginTrackingDepth

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 57 · prototype

```
int _PyEval_GetCoroutineOriginTrackingDepth(void)
```

Комментарий исходника

```
Used by sys.get_coroutine_origin_tracking_depth()
and sys.set_coroutine_origin_tracking_depth()
```

<a id="sym-1897091"></a>

## _PyEval_SetCoroutineOriginTrackingDepth

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 58 · prototype

```
int _PyEval_SetCoroutineOriginTrackingDepth(int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897092"></a>

## _PyEval_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 60 · prototype

```
void _PyEval_Fini(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897093"></a>

## _PyEval_GetBuiltins

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 63 · prototype

```
PyObject * _PyEval_GetBuiltins(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897094"></a>

## _PyEval_BuiltinsFromGlobals

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 64 · prototype

```
PyObject * _PyEval_BuiltinsFromGlobals(PyThreadState * tstate,PyObject * globals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897095"></a>

## _PyEval_EvalFrame

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 70 · function

```
PyObject * _PyEval_EvalFrame(PyThreadState * tstate,struct _PyInterpreterFrame * frame,int throwflag)
```

AST · строки 70–76

```
72 Если (tstate->interp->eval_frame == NULL)
73   Возвращает _PyEval_EvalFrameDefault(tstate, frame, throwflag)
75 Возвращает tstate->interp->eval_frame(tstate, frame, throwflag)
```

<a id="sym-1897096"></a>

## _PyEval_Vector

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 79 · prototype

```
PyObject * _PyEval_Vector(PyThreadState * tstate,PyFunctionObject * func,PyObject * locals,PyObject * const * args,size_t argcount,PyObject * kwnames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897097"></a>

## _PyEval_ThreadsInitialized

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 84 · prototype

```
int _PyEval_ThreadsInitialized(struct pyruntimestate * runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897098"></a>

## _PyEval_InitGIL

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 85 · prototype

```
PyStatus _PyEval_InitGIL(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897099"></a>

## _PyEval_FiniGIL

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 86 · prototype

```
void _PyEval_FiniGIL(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897100"></a>

## _PyEval_ReleaseLock

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 88 · prototype

```
void _PyEval_ReleaseLock(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897101"></a>

## _PyEval_DeactivateOpCache

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 90 · prototype

```
void _PyEval_DeactivateOpCache(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897102"></a>

## _Py_MakeRecCheck

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 98 · function

```
int _Py_MakeRecCheck(PyThreadState * tstate)
```

AST · строки 98–101

```
99 Возвращает (tstate->recursion_remaining-- <= 0 || (tstate->recursion_remaining & 63) == 0)
```

<a id="sym-1897103"></a>

## _Py_MakeRecCheck

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 103 · function

```
int _Py_MakeRecCheck(PyThreadState * tstate)
```

AST · строки 103–105

```
104 Возвращает tstate->recursion_remaining-- <= 0
```

<a id="sym-1897104"></a>

## _Py_CheckRecursiveCall

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 108 · prototype

```
int _Py_CheckRecursiveCall(PyThreadState * tstate,const char * where)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897105"></a>

## _Py_EnterRecursiveCallTstate

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 112 · function

```
int _Py_EnterRecursiveCallTstate(PyThreadState * tstate,const char * where)
```

AST · строки 112–115

```
114 Возвращает (_Py_MakeRecCheck(tstate) && _Py_CheckRecursiveCall(tstate, where))
```

<a id="sym-1897106"></a>

## _Py_EnterRecursiveCall

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 117 · function

```
int _Py_EnterRecursiveCall(const char * where)
```

AST · строки 117–120

```
118 Объявляет — PyThreadState *tstate = _PyThreadState_GET();
119 Возвращает _Py_EnterRecursiveCallTstate(tstate, where)
```

<a id="sym-1897107"></a>

## _Py_LeaveRecursiveCallTstate

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 122 · function

```
void _Py_LeaveRecursiveCallTstate(PyThreadState * tstate)
```

AST · строки 122–124

```
123 Операция — tstate->recursion_remaining++
```

<a id="sym-1897108"></a>

## _Py_LeaveRecursiveCall

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 126 · function

```
void _Py_LeaveRecursiveCall(void)
```

AST · строки 126–129

```
127 Объявляет — PyThreadState *tstate = _PyThreadState_GET();
128 Вызывает _Py_LeaveRecursiveCallTstate(tstate)
```

<a id="sym-1897109"></a>

## _PyEval_GetFrame

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 131 · prototype

```
struct:_PyInterpreterFrame * _PyEval_GetFrame(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897110"></a>

## _Py_MakeCoro

Source/ThirdParty/Python3/Win64/include/internal/pycore_ceval.h, строка 133 · prototype

```
PyObject * _Py_MakeCoro(PyFunctionObject * func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897111"></a>

## _PyCode_Quicken

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 100 · prototype

```
void _PyCode_Quicken(PyCodeObject * code)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 108](symbols-1898.md#sym-1897112)

<a id="sym-1897112"></a>

## _PyCode_Warmup

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 103 · function

```
void _PyCode_Warmup(PyCodeObject * code)
```

AST · строки 103–111

```
105 Если (code->co_warmup != 0)
106   Операция — code->co_warmup++
107   Если (code->co_warmup == 0)
108     Вызывает _PyCode_Quicken(code)
```

<a id="sym-1897113"></a>

## _PyLocals_GetKind

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 150 · function

```
_PyLocals_Kind _PyLocals_GetKind(PyObject * kinds,int i)
```

AST · строки 150–156

```
152 Вызывает assert(PyBytes_Check(kinds))
153 Вызывает assert(0 <= i && i < PyBytes_GET_SIZE(kinds))
154 Объявляет — char *ptr = PyBytes_AS_STRING(kinds);
155 Возвращает (_PyLocals_Kind)(ptr[i])
```

<a id="sym-1897114"></a>

## _PyLocals_SetKind

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 159 · function

```
void _PyLocals_SetKind(PyObject * kinds,int i,_PyLocals_Kind kind)
```

AST · строки 159–165

```
161 Вызывает assert(PyBytes_Check(kinds))
162 Вызывает assert(0 <= i && i < PyBytes_GET_SIZE(kinds))
163 Объявляет — char *ptr = PyBytes_AS_STRING(kinds);
164 Записывает в ptr[i] значение (char) kind
```

<a id="sym-1897115"></a>

## _PyCode_Validate

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 210 · prototype

```
int _PyCode_Validate(struct _PyCodeConstructor *)
```

Комментарий исходника

```
Using an "arguments struct" like this is helpful for maintainability
in a case such as this with many parameters.  It does bear a risk:
if the struct changes and callers are not updated properly then the
compiler will not catch problems (like a missing argument).  This can
cause hard-to-debug problems.  The risk is mitigated by the use of
check_code() in codeobject.c.  However, we may decide to switch
back to a regular function signature.  Regardless, this approach
wouldn't be appropriate if this weren't a strictly internal API.
(See the comments in https://github.com/python/cpython/pull/26258.)
```

<a id="sym-1897116"></a>

## _PyCode_New

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 211 · prototype

```
PyCodeObject * _PyCode_New(struct _PyCodeConstructor *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897117"></a>

## _PyCode_GetVarnames

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 217 · prototype

```
PyObject * _PyCode_GetVarnames(PyCodeObject *)
```

Комментарий исходника

```
Getters for internal PyCodeObject data.
```

<a id="sym-1897118"></a>

## _PyCode_GetCellvars

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 218 · prototype

```
PyObject * _PyCode_GetCellvars(PyCodeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897119"></a>

## _PyCode_GetFreevars

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 219 · prototype

```
PyObject * _PyCode_GetFreevars(PyCodeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897120"></a>

## _PyCode_GetCode

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 220 · prototype

```
PyObject * _PyCode_GetCode(PyCodeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897121"></a>

## _PyCode_InitAddressRange

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 223 · prototype

```
int _PyCode_InitAddressRange(PyCodeObject * co,PyCodeAddressRange * bounds)
```

Комментарий исходника

```
API for initializing the line number tables.
```

<a id="sym-1897122"></a>

## _PyLineTable_InitAddressRange

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 226 · prototype

```
void _PyLineTable_InitAddressRange(const char * linetable,Py_ssize_t length,int firstlineno,PyCodeAddressRange * range)
```

Комментарий исходника

```
Out of process API for initializing the location table.
```

<a id="sym-1897123"></a>

## _PyLineTable_NextAddressRange

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 233 · prototype

```
int _PyLineTable_NextAddressRange(PyCodeAddressRange * range)
```

Комментарий исходника

```
API for traversing the line number table.
```

<a id="sym-1897124"></a>

## _PyLineTable_PreviousAddressRange

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 234 · prototype

```
int _PyLineTable_PreviousAddressRange(PyCodeAddressRange * range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897125"></a>

## _Py_Specialize_LoadAttr

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 238 · prototype

```
int _Py_Specialize_LoadAttr(PyObject * owner,_Py_CODEUNIT * instr,PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897126"></a>

## _Py_Specialize_StoreAttr

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 240 · prototype

```
int _Py_Specialize_StoreAttr(PyObject * owner,_Py_CODEUNIT * instr,PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897127"></a>

## _Py_Specialize_LoadGlobal

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 242 · prototype

```
int _Py_Specialize_LoadGlobal(PyObject * globals,PyObject * builtins,_Py_CODEUNIT * instr,PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897128"></a>

## _Py_Specialize_LoadMethod

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 243 · prototype

```
int _Py_Specialize_LoadMethod(PyObject * owner,_Py_CODEUNIT * instr,PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897129"></a>

## _Py_Specialize_BinarySubscr

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 245 · prototype

```
int _Py_Specialize_BinarySubscr(PyObject * sub,PyObject * container,_Py_CODEUNIT * instr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897130"></a>

## _Py_Specialize_StoreSubscr

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 246 · prototype

```
int _Py_Specialize_StoreSubscr(PyObject * container,PyObject * sub,_Py_CODEUNIT * instr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897131"></a>

## _Py_Specialize_Call

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 247 · prototype

```
int _Py_Specialize_Call(PyObject * callable,_Py_CODEUNIT * instr,int nargs,PyObject * kwnames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897132"></a>

## _Py_Specialize_Precall

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 249 · prototype

```
int _Py_Specialize_Precall(PyObject * callable,_Py_CODEUNIT * instr,int nargs,PyObject * kwnames,int oparg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897133"></a>

## _Py_Specialize_BinaryOp

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 251 · prototype

```
void _Py_Specialize_BinaryOp(PyObject * lhs,PyObject * rhs,_Py_CODEUNIT * instr,int oparg,PyObject ** locals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897134"></a>

## _Py_Specialize_CompareOp

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 253 · prototype

```
void _Py_Specialize_CompareOp(PyObject * lhs,PyObject * rhs,_Py_CODEUNIT * instr,int oparg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897135"></a>

## _Py_Specialize_UnpackSequence

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 255 · prototype

```
void _Py_Specialize_UnpackSequence(PyObject * seq,_Py_CODEUNIT * instr,int oparg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897136"></a>

## _PyStaticCode_Dealloc

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 259 · prototype

```
void _PyStaticCode_Dealloc(PyCodeObject * co)
```

Комментарий исходника

```
Deallocator function for static codeobjects used in deepfreeze.py
```

<a id="sym-1897137"></a>

## _PyStaticCode_InternStrings

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 261 · prototype

```
int _PyStaticCode_InternStrings(PyCodeObject * co)
```

Комментарий исходника

```
Function to intern strings of codeobjects
```

<a id="sym-1897138"></a>

## _Py_PrintSpecializationStats

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 321 · prototype

```
void _Py_PrintSpecializationStats(int to_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897139"></a>

## _Py_GetSpecializationStats

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 324 · prototype

```
PyObject * _Py_GetSpecializationStats(void)
```

Комментарий исходника

```
Used by the _opcode extension which is built as a shared library
```

<a id="sym-1897140"></a>

## write_u32

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 339 · function

```
void write_u32(uint16_t * p,uint32_t val)
```

AST · строки 339–343

```
341 Записывает в p[0] значение (uint16_t)(val >> 16)
342 Записывает в p[1] значение (uint16_t)(val >> 0)
```

<a id="sym-1897141"></a>

## write_u64

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 346 · function

```
void write_u64(uint16_t * p,uint64_t val)
```

AST · строки 346–352

```
348 Записывает в p[0] значение (uint16_t)(val >> 48)
349 Записывает в p[1] значение (uint16_t)(val >> 32)
350 Записывает в p[2] значение (uint16_t)(val >> 16)
351 Записывает в p[3] значение (uint16_t)(val >> 0)
```

<a id="sym-1897142"></a>

## read_u32

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 355 · function

```
uint32_t read_u32(uint16_t * p)
```

AST · строки 355–361

```
357 Объявляет — uint32_t val = 0;
358 Обновляет val операцией |= с (uint32_t)p[0] << 16
359 Обновляет val операцией |= с (uint32_t)p[1] << 0
360 Возвращает val
```

<a id="sym-1897143"></a>

## read_u64

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 364 · function

```
uint64_t read_u64(uint16_t * p)
```

AST · строки 364–372

```
366 Объявляет — uint64_t val = 0;
367 Обновляет val операцией |= с (uint64_t)p[0] << 48
368 Обновляет val операцией |= с (uint64_t)p[1] << 32
369 Обновляет val операцией |= с (uint64_t)p[2] << 16
370 Обновляет val операцией |= с (uint64_t)p[3] << 0
371 Возвращает val
```

<a id="sym-1897144"></a>

## write_u32

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 377 · function

```
void write_u32(uint16_t * p,uint32_t val)
```

AST · строки 377–381

```
379 Записывает в p[0] значение (uint16_t)(val >> 0)
380 Записывает в p[1] значение (uint16_t)(val >> 16)
```

<a id="sym-1897145"></a>

## write_u64

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 384 · function

```
void write_u64(uint16_t * p,uint64_t val)
```

AST · строки 384–390

```
386 Записывает в p[0] значение (uint16_t)(val >> 0)
387 Записывает в p[1] значение (uint16_t)(val >> 16)
388 Записывает в p[2] значение (uint16_t)(val >> 32)
389 Записывает в p[3] значение (uint16_t)(val >> 48)
```

<a id="sym-1897146"></a>

## read_u32

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 393 · function

```
uint32_t read_u32(uint16_t * p)
```

AST · строки 393–399

```
395 Объявляет — uint32_t val = 0;
396 Обновляет val операцией |= с (uint32_t)p[0] << 0
397 Обновляет val операцией |= с (uint32_t)p[1] << 16
398 Возвращает val
```

<a id="sym-1897147"></a>

## read_u64

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 402 · function

```
uint64_t read_u64(uint16_t * p)
```

AST · строки 402–410

```
404 Объявляет — uint64_t val = 0;
405 Обновляет val операцией |= с (uint64_t)p[0] << 0
406 Обновляет val операцией |= с (uint64_t)p[1] << 16
407 Обновляет val операцией |= с (uint64_t)p[2] << 32
408 Обновляет val операцией |= с (uint64_t)p[3] << 48
409 Возвращает val
```

<a id="sym-1897148"></a>

## write_obj

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 415 · function

```
void write_obj(uint16_t * p,PyObject * obj)
```

AST · строки 415–425

```
417 Объявляет — uintptr_t val = (uintptr_t)obj;
418 Ветка препроцессора — #if SIZEOF_VOID_P == 8
419   Вызывает write_u64(p, val)
420   Ветка препроцессора — #elif SIZEOF_VOID_P == 4
421     Вызывает write_u32(p, val)
422     Ветка препроцессора — #else
423       Операция — #error "SIZEOF_VOID_P must be 4 or 8"
```

<a id="sym-1897149"></a>

## read_obj

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 428 · function

```
PyObject * read_obj(uint16_t * p)
```

AST · строки 428–439

```
430 Объявляет — uintptr_t val;
431 Ветка препроцессора — #if SIZEOF_VOID_P == 8
432   Записывает в val значение read_u64(p)
433   Ветка препроцессора — #elif SIZEOF_VOID_P == 4
434     Записывает в val значение read_u32(p)
435     Ветка препроцессора — #else
436       Операция — #error "SIZEOF_VOID_P must be 4 or 8"
438 Возвращает (PyObject *)val
```

<a id="sym-1897150"></a>

## parse_varint

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 444 · function

```
unsigned char * parse_varint(unsigned char * p,int * result)
```

AST · строки 444–452

```
445 Объявляет — int val = p[0] & 63;
446 Цикл с условием — while (p[0] & 64)
447   Операция — p++
448   Записывает в val значение (val << 6) | (p[0] & 63)
450 Записывает в *result значение val
451 Возвращает p+1
```

<a id="sym-1897151"></a>

## write_varint

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 455 · function

```
int write_varint(uint8_t * ptr,unsigned int val)
```

AST · строки 455–465

```
457 Объявляет — int written = 1;
458 Цикл с условием — while (val >= 64)
459   Записывает в *ptr++ значение 64 | (val & 63)
460   Обновляет val операцией >>= с 6
461   Операция — written++
463 Записывает в *ptr значение val
464 Возвращает written
```

<a id="sym-1897152"></a>

## write_signed_varint

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 468 · function

```
int write_signed_varint(uint8_t * ptr,int val)
```

AST · строки 468–477

```
470 Если (val < 0)
471   Записывает в val значение ((-val)<<1) | 1
473 Иначе
474   Записывает в val значение val << 1
476 Возвращает write_varint(ptr, val)
```

<a id="sym-1897153"></a>

## write_location_entry_start

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 480 · function

```
int write_location_entry_start(uint8_t * ptr,int code,int length)
```

AST · строки 480–485

```
482 Вызывает assert((code & 15) == code)
483 Записывает в *ptr значение 128 | (code << 3) | (length - 1)
484 Возвращает 1
```

<a id="sym-1897154"></a>

## adaptive_counter_bits

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 509 · function

```
uint16_t adaptive_counter_bits(int value,int backoff)
```

AST · строки 509–512

```
510 Возвращает (value << ADAPTIVE_BACKOFF_BITS) | (backoff & ((1<<ADAPTIVE_BACKOFF_BITS)-1))
```

<a id="sym-1897155"></a>

## adaptive_counter_start

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 515 · function

```
uint16_t adaptive_counter_start(void)
```

AST · строки 515–518

```
516 Объявляет — unsigned int value = (1 << ADAPTIVE_BACKOFF_START) - 1;
517 Возвращает adaptive_counter_bits(value, ADAPTIVE_BACKOFF_START)
```

<a id="sym-1897156"></a>

## adaptive_counter_backoff

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 521 · function

```
uint16_t adaptive_counter_backoff(uint16_t counter)
```

AST · строки 521–529

```
522 Объявляет — unsigned int backoff = counter & ((1<<ADAPTIVE_BACKOFF_BITS)-1);
523 Операция — backoff++
524 Если (backoff > MAX_BACKOFF_VALUE)
525   Записывает в backoff значение MAX_BACKOFF_VALUE
527 Объявляет — unsigned int value = (1 << backoff) - 1;
528 Возвращает adaptive_counter_bits(value, backoff)
```

<a id="sym-1897157"></a>

## _PyCode_CreateLineArray

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 534 · prototype

```
int _PyCode_CreateLineArray(PyCodeObject * co)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 542](symbols-1898.md#sym-1897158)

<a id="sym-1897158"></a>

## _PyCode_InitLineArray

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 537 · function

```
int _PyCode_InitLineArray(PyCodeObject * co)
```

AST · строки 537–543

```
539 Если (co->_co_linearray)
540   Возвращает 0
542 Возвращает _PyCode_CreateLineArray(co)
```

<a id="sym-1897159"></a>

## _PyCode_LineNumberFromArray

Source/ThirdParty/Python3/Win64/include/internal/pycore_code.h, строка 546 · function

```
int _PyCode_LineNumberFromArray(PyCodeObject * co,int index)
```

AST · строки 546–558

```
548 Вызывает assert(co->_co_linearray != NULL)
549 Вызывает assert(index >= 0)
550 Вызывает assert(index < Py_SIZE(co))
551 Если (co->_co_linearray_entry_size == 2)
552   Возвращает ((int16_t *)co->_co_linearray)[index]
554 Иначе
555   Вызывает assert(co->_co_linearray_entry_size == 4)
556   Возвращает ((int32_t *)co->_co_linearray)[index]
```

<a id="sym-1897160"></a>

## _PyAST_Compile

Source/ThirdParty/Python3/Win64/include/internal/pycore_compile.h, строка 15 · prototype

```
PyCodeObject * _PyAST_Compile(struct _mod * mod,PyObject * filename,PyCompilerFlags * flags,int optimize,struct _arena * arena)
```

Комментарий исходника

```
Export the symbol for test_peg_generator (built as a library)
```

<a id="sym-1897161"></a>

## _PyFuture_FromAST

Source/ThirdParty/Python3/Win64/include/internal/pycore_compile.h, строка 21 · prototype

```
PyFutureFeatures * _PyFuture_FromAST(struct _mod * mod,PyObject * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897162"></a>

## _Py_Mangle

Source/ThirdParty/Python3/Win64/include/internal/pycore_compile.h, строка 26 · prototype

```
PyObject * _Py_Mangle(PyObject * p,PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897163"></a>

## _PyAST_Optimize

Source/ThirdParty/Python3/Win64/include/internal/pycore_compile.h, строка 36 · prototype

```
int _PyAST_Optimize(struct _mod *,struct _arena * arena,_PyASTOptimizeState * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897164"></a>

## _PyContext_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_context.h, строка 15 · prototype

```
PyStatus _PyContext_Init(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897165"></a>

## _PyContext_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_context.h, строка 16 · prototype

```
void _PyContext_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897166"></a>

## _PyDict_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 15 · prototype

```
void _PyDict_Fini(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897167"></a>

## _PyDict_NewKeysForClass

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 51 · prototype

```
PyDictKeysObject * _PyDict_NewKeysForClass(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897168"></a>

## _PyDict_FromKeys

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 52 · prototype

```
PyObject * _PyDict_FromKeys(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897169"></a>

## _PyDictKeys_GetVersionForCurrentState

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 56 · prototype

```
uint32_t _PyDictKeys_GetVersionForCurrentState(PyDictKeysObject * dictkeys)
```

Комментарий исходника

```
Gets a version number unique to the current state of the keys of dict, if possible.
Returns the version number, or zero if it was not possible to get a version number.
```

<a id="sym-1897170"></a>

## _PyDict_KeysSize

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 58 · prototype

```
Py_ssize_t _PyDict_KeysSize(PyDictKeysObject * keys)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897171"></a>

## _Py_dict_lookup

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 63 · prototype

```
Py_ssize_t _Py_dict_lookup(PyDictObject * mp,PyObject * key,Py_hash_t hash,PyObject ** value_addr)
```

Комментарий исходника

```
_Py_dict_lookup() returns index of entry which can be used like DK_ENTRIES(dk)[index].
-1 when no entry found, -3 when compare raises error.
```

<a id="sym-1897172"></a>

## _PyDict_GetItemHint

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 65 · prototype

```
Py_ssize_t _PyDict_GetItemHint(PyDictObject *,PyObject *,Py_ssize_t,PyObject **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897173"></a>

## _PyDictKeys_StringLookup

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 66 · prototype

```
Py_ssize_t _PyDictKeys_StringLookup(PyDictKeysObject * dictkeys,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897174"></a>

## _PyDict_LoadGlobal

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 67 · prototype

```
PyObject * _PyDict_LoadGlobal(PyDictObject *,PyDictObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897175"></a>

## _PyDict_SetItem_Take2

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 70 · prototype

```
int _PyDict_SetItem_Take2(PyDictObject * op,PyObject * key,PyObject * value)
```

Комментарий исходника

```
Consumes references to key and value
```

<a id="sym-1897176"></a>

## _PyObjectDict_SetItem

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 71 · prototype

```
int _PyObjectDict_SetItem(PyTypeObject * tp,PyObject ** dictptr,PyObject * name,PyObject * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897177"></a>

## _PyDict_Pop_KnownHash

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 73 · prototype

```
PyObject * _PyDict_Pop_KnownHash(PyObject *,PyObject *,Py_hash_t,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897178"></a>

## _PyObject_MakeDictFromInstanceAttributes

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 157 · prototype

```
PyObject * _PyObject_MakeDictFromInstanceAttributes(PyObject * obj,PyDictValues * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897179"></a>

## _PyDict_FromItems

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 158 · prototype

```
PyObject * _PyDict_FromItems(PyObject * const * keys,Py_ssize_t keys_offset,PyObject * const * values,Py_ssize_t values_offset,Py_ssize_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897180"></a>

## _PyDictValues_AddToInsertionOrder

Source/ThirdParty/Python3/Win64/include/internal/pycore_dict.h, строка 164 · function

```
void _PyDictValues_AddToInsertionOrder(PyDictValues * values,Py_ssize_t ix)
```

AST · строки 164–173

```
166 Вызывает assert(ix < SHARED_KEYS_MAX_SIZE)
167 Объявляет — uint8_t *size_ptr = ((uint8_t *)values)-2;
168 Объявляет — int size = *size_ptr;
169 Вызывает assert(size+2 < ((uint8_t *)values)[-1])
170 Операция — size++
171 Записывает в size_ptr[-size] значение (uint8_t)ix
172 Записывает в *size_ptr значение size
```

<a id="sym-1897181"></a>

## _Py_dg_strtod

Source/ThirdParty/Python3/Win64/include/internal/pycore_dtoa.h, строка 17 · prototype

```
double _Py_dg_strtod(const char * str,char ** ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897182"></a>

## _Py_dg_dtoa

Source/ThirdParty/Python3/Win64/include/internal/pycore_dtoa.h, строка 18 · prototype

```
char * _Py_dg_dtoa(double d,int mode,int ndigits,int * decpt,int * sign,char ** rve)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897183"></a>

## _Py_dg_freedtoa

Source/ThirdParty/Python3/Win64/include/internal/pycore_dtoa.h, строка 20 · prototype

```
void _Py_dg_freedtoa(char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897184"></a>

## _Py_dg_stdnan

Source/ThirdParty/Python3/Win64/include/internal/pycore_dtoa.h, строка 21 · prototype

```
double _Py_dg_stdnan(int sign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897185"></a>

## _Py_dg_infinity

Source/ThirdParty/Python3/Win64/include/internal/pycore_dtoa.h, строка 22 · prototype

```
double _Py_dg_infinity(int sign)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897186"></a>

## _Py_CheckEmscriptenSignals

Source/ThirdParty/Python3/Win64/include/internal/pycore_emscripten_signal.h, строка 7 · prototype

```
void _Py_CheckEmscriptenSignals(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897187"></a>

## _Py_CheckEmscriptenSignalsPeriodically

Source/ThirdParty/Python3/Win64/include/internal/pycore_emscripten_signal.h, строка 10 · prototype

```
void _Py_CheckEmscriptenSignalsPeriodically(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897188"></a>

## _PyExc_InitState

Source/ThirdParty/Python3/Win64/include/internal/pycore_exceptions.h, строка 14 · prototype

```
PyStatus _PyExc_InitState(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897189"></a>

## _PyExc_InitGlobalObjects

Source/ThirdParty/Python3/Win64/include/internal/pycore_exceptions.h, строка 15 · prototype

```
PyStatus _PyExc_InitGlobalObjects(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897190"></a>

## _PyExc_InitTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_exceptions.h, строка 16 · prototype

```
int _PyExc_InitTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897191"></a>

## _PyExc_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_exceptions.h, строка 17 · prototype

```
void _PyExc_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897192"></a>

## _PyExc_ClearExceptionGroupType

Source/ThirdParty/Python3/Win64/include/internal/pycore_exceptions.h, строка 31 · prototype

```
void _PyExc_ClearExceptionGroupType(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897193"></a>

## _Py_GetErrorHandler

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 25 · prototype

```
_Py_error_handler _Py_GetErrorHandler(const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897194"></a>

## _Py_DecodeLocaleEx

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 27 · prototype

```
int _Py_DecodeLocaleEx(const char * arg,wchar_t ** wstr,size_t * wlen,const char ** reason,int current_locale,_Py_error_handler errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897195"></a>

## _Py_EncodeLocaleEx

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 35 · prototype

```
int _Py_EncodeLocaleEx(const wchar_t * text,char ** str,size_t * error_pos,const char ** reason,int current_locale,_Py_error_handler errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897196"></a>

## _Py_EncodeLocaleRaw

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 43 · prototype

```
char * _Py_EncodeLocaleRaw(const wchar_t * text,size_t * error_pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897197"></a>

## _Py_device_encoding

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 47 · prototype

```
PyObject * _Py_device_encoding(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897198"></a>

## _Py_fstat

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 85 · prototype

```
int _Py_fstat(int fd,struct _Py_stat_struct * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897199"></a>

## _Py_fstat_noraise

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 89 · prototype

```
int _Py_fstat_noraise(int fd,struct _Py_stat_struct * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897200"></a>

## _Py_stat

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 93 · prototype

```
int _Py_stat(PyObject * path,struct stat * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897201"></a>

## _Py_open

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 97 · prototype

```
int _Py_open(const char * pathname,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897202"></a>

## _Py_open_noraise

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 101 · prototype

```
int _Py_open_noraise(const char * pathname,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897203"></a>

## _Py_wfopen

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 105 · prototype

```
FILE * _Py_wfopen(const wchar_t * path,const wchar_t * mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897204"></a>

## _Py_read

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 109 · prototype

```
Py_ssize_t _Py_read(int fd,void * buf,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897205"></a>

## _Py_write

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 114 · prototype

```
Py_ssize_t _Py_write(int fd,const void * buf,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897206"></a>

## _Py_write_noraise

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 119 · prototype

```
Py_ssize_t _Py_write_noraise(int fd,const void * buf,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897207"></a>

## _Py_wreadlink

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 125 · prototype

```
int _Py_wreadlink(const wchar_t * path,wchar_t * buf,size_t buflen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897208"></a>

## _Py_wrealpath

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 134 · prototype

```
wchar_t * _Py_wrealpath(const wchar_t * path,wchar_t * resolved_path,size_t resolved_path_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897209"></a>

## _Py_wgetcwd

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 142 · prototype

```
wchar_t * _Py_wgetcwd(wchar_t * buf,size_t buflen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897210"></a>

## _Py_get_inheritable

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 148 · prototype

```
int _Py_get_inheritable(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897211"></a>

## _Py_set_inheritable

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 150 · prototype

```
int _Py_set_inheritable(int fd,int inheritable,int * atomic_flag_works)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897212"></a>

## _Py_set_inheritable_async_safe

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 153 · prototype

```
int _Py_set_inheritable_async_safe(int fd,int inheritable,int * atomic_flag_works)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897213"></a>

## _Py_dup

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 156 · prototype

```
int _Py_dup(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897214"></a>

## _Py_get_blocking

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 159 · prototype

```
int _Py_get_blocking(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897215"></a>

## _Py_set_blocking

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 161 · prototype

```
int _Py_set_blocking(int fd,int blocking)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897216"></a>

## _Py_get_osfhandle_noraise

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 163 · prototype

```
void * _Py_get_osfhandle_noraise(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897217"></a>

## _Py_get_osfhandle

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 165 · prototype

```
void * _Py_get_osfhandle(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897218"></a>

## _Py_open_osfhandle_noraise

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 167 · prototype

```
int _Py_open_osfhandle_noraise(void * handle,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897219"></a>

## _Py_open_osfhandle

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 169 · prototype

```
int _Py_open_osfhandle(void * handle,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897220"></a>

## _Py_DecodeUTF8Ex

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 180 · prototype

```
int _Py_DecodeUTF8Ex(const char * arg,Py_ssize_t arglen,wchar_t ** wstr,size_t * wlen,const char ** reason,_Py_error_handler errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897221"></a>

## _Py_EncodeUTF8Ex

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 188 · prototype

```
int _Py_EncodeUTF8Ex(const wchar_t * text,char ** str,size_t * error_pos,const char ** reason,int raw_malloc,_Py_error_handler errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897222"></a>

## _Py_DecodeUTF8_surrogateescape

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 196 · prototype

```
wchar_t * _Py_DecodeUTF8_surrogateescape(const char * arg,Py_ssize_t arglen,size_t * wlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897223"></a>

## _Py_wstat

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 202 · prototype

```
int _Py_wstat(const wchar_t *,struct stat *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897224"></a>

## _Py_GetForceASCII

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 204 · prototype

```
int _Py_GetForceASCII(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897225"></a>

## _Py_ResetForceASCII

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 211 · prototype

```
void _Py_ResetForceASCII(void)
```

Комментарий исходника

```
Reset "force ASCII" mode (if it was initialized).

This function should be called when Python changes the LC_CTYPE locale,
so the "force ASCII" mode can be detected again on the new locale
encoding.
```

<a id="sym-1897226"></a>

## _Py_GetLocaleconvNumeric

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 214 · prototype

```
int _Py_GetLocaleconvNumeric(struct lconv * lc,PyObject ** decimal_point,PyObject ** thousands_sep)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897227"></a>

## _Py_closerange

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 219 · prototype

```
void _Py_closerange(int first,int last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897228"></a>

## _Py_GetLocaleEncoding

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 221 · prototype

```
wchar_t * _Py_GetLocaleEncoding(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897229"></a>

## _Py_GetLocaleEncodingObject

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 222 · prototype

```
PyObject * _Py_GetLocaleEncodingObject(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897230"></a>

## _Py_LocaleUsesNonUnicodeWchar

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 225 · prototype

```
int _Py_LocaleUsesNonUnicodeWchar(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897231"></a>

## _Py_DecodeNonUnicodeWchar

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 227 · prototype

```
wchar_t * _Py_DecodeNonUnicodeWchar(const wchar_t * native,Py_ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897232"></a>

## _Py_EncodeNonUnicodeWchar_InPlace

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 231 · prototype

```
int _Py_EncodeNonUnicodeWchar_InPlace(wchar_t * unicode,Py_ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897233"></a>

## _Py_isabs

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 236 · prototype

```
int _Py_isabs(const wchar_t * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897234"></a>

## _Py_abspath

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 237 · prototype

```
int _Py_abspath(const wchar_t * path,wchar_t ** abspath_p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897235"></a>

## _PyOS_getfullpathname

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 239 · prototype

```
int _PyOS_getfullpathname(const wchar_t * path,wchar_t ** abspath_p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897236"></a>

## _Py_join_relfile

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 241 · prototype

```
wchar_t * _Py_join_relfile(const wchar_t * dirname,const wchar_t * relfile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897237"></a>

## _Py_add_relfile

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 243 · prototype

```
int _Py_add_relfile(wchar_t * dirname,const wchar_t * relfile,size_t bufsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897238"></a>

## _Py_find_basename

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 246 · prototype

```
size_t _Py_find_basename(const wchar_t * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897239"></a>

## _Py_normpath

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 247 · prototype

```
wchar_t * _Py_normpath(wchar_t * path,Py_ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897240"></a>

## _Py_normpath_and_size

Source/ThirdParty/Python3/Win64/include/internal/pycore_fileutils.h, строка 248 · prototype

```
wchar_t * _Py_normpath_and_size(wchar_t * path,Py_ssize_t size,Py_ssize_t * length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897241"></a>

## _PyFloat_InitState

Source/ThirdParty/Python3/Win64/include/internal/pycore_floatobject.h, строка 14 · prototype

```
void _PyFloat_InitState(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897242"></a>

## _PyFloat_InitTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_floatobject.h, строка 15 · prototype

```
PyStatus _PyFloat_InitTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897243"></a>

## _PyFloat_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_floatobject.h, строка 16 · prototype

```
void _PyFloat_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897244"></a>

## _PyFloat_FiniType

Source/ThirdParty/Python3/Win64/include/internal/pycore_floatobject.h, строка 17 · prototype

```
void _PyFloat_FiniType(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897245"></a>

## _PyFloat_ExactDealloc

Source/ThirdParty/Python3/Win64/include/internal/pycore_floatobject.h, строка 41 · prototype

```
void _PyFloat_ExactDealloc(PyObject * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897246"></a>

## _PyFloat_DebugMallocStats

Source/ThirdParty/Python3/Win64/include/internal/pycore_floatobject.h, строка 44 · prototype

```
void _PyFloat_DebugMallocStats(FILE * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897247"></a>

## _PyFloat_FormatAdvancedWriter

Source/ThirdParty/Python3/Win64/include/internal/pycore_floatobject.h, строка 49 · prototype

```
int _PyFloat_FormatAdvancedWriter(_PyUnicodeWriter * writer,PyObject * obj,PyObject * format_spec,Py_ssize_t start,Py_ssize_t end)
```

Комментарий исходника

```
Format the object based on the format_spec, as defined in PEP 3101
(Advanced String Formatting).
```

<a id="sym-1897248"></a>

## _PyFrame_New_NoTrack

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 28 · prototype

```
PyFrameObject * _PyFrame_New_NoTrack(PyCodeObject * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897249"></a>

## _PyFrame_Stackbase

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 72 · function

```
PyObject ** _PyFrame_Stackbase(_PyInterpreterFrame * f)
```

AST · строки 72–74

```
73 Возвращает f->localsplus + f->f_code->co_nlocalsplus
```

<a id="sym-1897250"></a>

## _PyFrame_StackPeek

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 76 · function

```
PyObject * _PyFrame_StackPeek(_PyInterpreterFrame * f)
```

AST · строки 76–80

```
77 Вызывает assert(f->stacktop > f->f_code->co_nlocalsplus)
78 Вызывает assert(f->localsplus[f->stacktop-1] != NULL)
79 Возвращает f->localsplus[f->stacktop-1]
```

<a id="sym-1897251"></a>

## _PyFrame_StackPop

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 82 · function

```
PyObject * _PyFrame_StackPop(_PyInterpreterFrame * f)
```

AST · строки 82–86

```
83 Вызывает assert(f->stacktop > f->f_code->co_nlocalsplus)
84 Операция — f->stacktop--
85 Возвращает f->localsplus[f->stacktop]
```

<a id="sym-1897252"></a>

## _PyFrame_StackPush

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 88 · function

```
void _PyFrame_StackPush(_PyInterpreterFrame * f,PyObject * value)
```

AST · строки 88–91

```
89 Записывает в f->localsplus[f->stacktop] значение value
90 Операция — f->stacktop++
```

<a id="sym-1897253"></a>

## _PyFrame_Copy

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 95 · prototype

```
void _PyFrame_Copy(_PyInterpreterFrame * src,_PyInterpreterFrame * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897254"></a>

## _PyFrame_InitializeSpecials

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 102 · function

```
void _PyFrame_InitializeSpecials(_PyInterpreterFrame * frame,PyFunctionObject * func,PyObject * locals,int nlocalsplus)
```

AST · строки 102–116

```
106 Записывает в frame->f_func значение func
107 Записывает в frame->f_code значение (PyCodeObject *)Py_NewRef(func->func_code)
108 Записывает в frame->f_builtins значение func->func_builtins
109 Записывает в frame->f_globals значение func->func_globals
110 Записывает в frame->f_locals значение Py_XNewRef(locals)
111 Записывает в frame->stacktop значение nlocalsplus
112 Записывает в frame->frame_obj значение NULL
113 Записывает в frame->prev_instr значение _PyCode_CODE(frame->f_code) - 1
114 Записывает в frame->is_entry значение false
115 Записывает в frame->owner значение FRAME_OWNED_BY_THREAD
```

<a id="sym-1897255"></a>

## _PyFrame_GetLocalsArray

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 122 · function

```
PyObject ** _PyFrame_GetLocalsArray(_PyInterpreterFrame * frame)
```

AST · строки 122–125

```
124 Возвращает frame->localsplus
```

<a id="sym-1897256"></a>

## _PyFrame_GetStackPointer

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 128 · function

```
PyObject ** _PyFrame_GetStackPointer(_PyInterpreterFrame * frame)
```

AST · строки 128–131

```
130 Возвращает frame->localsplus+frame->stacktop
```

<a id="sym-1897257"></a>

## _PyFrame_SetStackPointer

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 134 · function

```
void _PyFrame_SetStackPointer(_PyInterpreterFrame * frame,PyObject ** stack_pointer)
```

AST · строки 134–137

```
136 Записывает в frame->stacktop значение (int)(stack_pointer - frame->localsplus)
```

<a id="sym-1897258"></a>

## _PyFrame_IsIncomplete

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 148 · function

```
bool _PyFrame_IsIncomplete(_PyInterpreterFrame * frame)
```

AST · строки 148–152

```
150 Возвращает frame->owner != FRAME_OWNED_BY_GENERATOR && frame->prev_instr < _PyCode_CODE(frame->f_code) + frame->f_code->_co_firsttraceable
```

<a id="sym-1897259"></a>

## _PyFrame_MakeAndSetFrameObject

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 157 · prototype

```
PyFrameObject * _PyFrame_MakeAndSetFrameObject(_PyInterpreterFrame * frame)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 171](symbols-1898.md#sym-1897260)

<a id="sym-1897260"></a>

## _PyFrame_GetFrameObject

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 163 · function

```
PyFrameObject * _PyFrame_GetFrameObject(_PyInterpreterFrame * frame)
```

AST · строки 163–172

```
166 Вызывает assert(!_PyFrame_IsIncomplete(frame))
167 Объявляет — PyFrameObject *res = frame->frame_obj;
168 Если (res != NULL)
169   Возвращает res
171 Возвращает _PyFrame_MakeAndSetFrameObject(frame)
```

<a id="sym-1897261"></a>

## _PyFrame_Clear

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 184 · prototype

```
void _PyFrame_Clear(_PyInterpreterFrame * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897262"></a>

## _PyFrame_Traverse

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 187 · prototype

```
int _PyFrame_Traverse(_PyInterpreterFrame * frame,visitproc visit,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897263"></a>

## _PyFrame_FastToLocalsWithError

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 190 · prototype

```
int _PyFrame_FastToLocalsWithError(_PyInterpreterFrame * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897264"></a>

## _PyFrame_LocalsToFast

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 193 · prototype

```
void _PyFrame_LocalsToFast(_PyInterpreterFrame * frame,int clear)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897265"></a>

## _PyThreadState_BumpFramePointerSlow

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 196 · prototype

```
_PyInterpreterFrame * _PyThreadState_BumpFramePointerSlow(PyThreadState * tstate,size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 218](symbols-1898.md#sym-1897267)

<a id="sym-1897266"></a>

## _PyThreadState_HasStackSpace

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 199 · function

```
bool _PyThreadState_HasStackSpace(PyThreadState * tstate,size_t size)
```

AST · строки 199–208

```
201 Вызывает assert( (tstate->datastack_top == NULL && tstate->datastack_limit == NULL) || (tstate->datastack_top != NULL && tstate->datastack_limit != NULL) )
206 Возвращает tstate->datastack_top != NULL && size < (size_t)(tstate->datastack_limit - tstate->datastack_top)
```

<a id="sym-1897267"></a>

## _PyThreadState_BumpFramePointer

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 211 · function

```
_PyInterpreterFrame * _PyThreadState_BumpFramePointer(PyThreadState * tstate,size_t size)
```

AST · строки 211–219

```
213 Если (_PyThreadState_HasStackSpace(tstate, size))
214   Объявляет — _PyInterpreterFrame *res = (_PyInterpreterFrame *)tstate->datastack_top;
215   Обновляет tstate->datastack_top операцией += с size
216   Возвращает res
218 Возвращает _PyThreadState_BumpFramePointerSlow(tstate, size)
```

<a id="sym-1897268"></a>

## _PyThreadState_PopFrame

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 221 · prototype

```
void _PyThreadState_PopFrame(PyThreadState * tstate,_PyInterpreterFrame * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897269"></a>

## _PyFrame_Push

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 225 · prototype

```
_PyInterpreterFrame * _PyFrame_Push(PyThreadState * tstate,PyFunctionObject * func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897270"></a>

## _PyInterpreterFrame_GetLine

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 227 · prototype

```
int _PyInterpreterFrame_GetLine(_PyInterpreterFrame * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897271"></a>

## _PyFrame_GetGenerator

Source/ThirdParty/Python3/Win64/include/internal/pycore_frame.h, строка 230 · function

```
PyGenObject * _PyFrame_GetGenerator(_PyInterpreterFrame * frame)
```

AST · строки 230–235

```
232 Вызывает assert(frame->owner == FRAME_OWNED_BY_GENERATOR)
233 Объявляет — size_t offset_in_gen = offsetof(PyGenObject, gi_iframe);
234 Возвращает (PyGenObject *)(((char *)frame) - offset_in_gen)
```

<a id="sym-1897272"></a>

## _PyFunction_FromConstructor

Source/ThirdParty/Python3/Win64/include/internal/pycore_function.h, строка 11 · prototype

```
PyFunctionObject * _PyFunction_FromConstructor(PyFrameConstructor * constr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897273"></a>

## _PyFunction_GetVersionForCurrentState

Source/ThirdParty/Python3/Win64/include/internal/pycore_function.h, строка 13 · prototype

```
uint32_t _PyFunction_GetVersionForCurrentState(PyFunctionObject * func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897274"></a>

## _PyGC_InitState

Source/ThirdParty/Python3/Win64/include/internal/pycore_gc.h, строка 167 · prototype

```
void _PyGC_InitState(struct _gc_runtime_state *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897275"></a>

## _PyGC_CollectNoFail

Source/ThirdParty/Python3/Win64/include/internal/pycore_gc.h, строка 169 · prototype

```
Py_ssize_t _PyGC_CollectNoFail(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897276"></a>

## _PyTuple_ClearFreeList

Source/ThirdParty/Python3/Win64/include/internal/pycore_gc.h, строка 173 · prototype

```
void _PyTuple_ClearFreeList(PyInterpreterState * interp)
```

Комментарий исходника

```
Functions to clear types free lists
```

<a id="sym-1897277"></a>

## _PyFloat_ClearFreeList

Source/ThirdParty/Python3/Win64/include/internal/pycore_gc.h, строка 174 · prototype

```
void _PyFloat_ClearFreeList(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897278"></a>

## _PyList_ClearFreeList

Source/ThirdParty/Python3/Win64/include/internal/pycore_gc.h, строка 175 · prototype

```
void _PyList_ClearFreeList(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897279"></a>

## _PyDict_ClearFreeList

Source/ThirdParty/Python3/Win64/include/internal/pycore_gc.h, строка 176 · prototype

```
void _PyDict_ClearFreeList(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897280"></a>

## _PyAsyncGen_ClearFreeLists

Source/ThirdParty/Python3/Win64/include/internal/pycore_gc.h, строка 177 · prototype

```
void _PyAsyncGen_ClearFreeLists(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897281"></a>

## _PyContext_ClearFreeList

Source/ThirdParty/Python3/Win64/include/internal/pycore_gc.h, строка 178 · prototype

```
void _PyContext_ClearFreeList(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897282"></a>

## _PyGen_yf

Source/ThirdParty/Python3/Win64/include/internal/pycore_genobject.h, строка 11 · prototype

```
PyObject * _PyGen_yf(PyGenObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897283"></a>

## _PyCoro_GetAwaitableIter

Source/ThirdParty/Python3/Win64/include/internal/pycore_genobject.h, строка 12 · prototype

```
PyObject * _PyCoro_GetAwaitableIter(PyObject * o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897284"></a>

## _PyAsyncGenValueWrapperNew

Source/ThirdParty/Python3/Win64/include/internal/pycore_genobject.h, строка 13 · prototype

```
PyObject * _PyAsyncGenValueWrapperNew(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897285"></a>

## _PyAsyncGen_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_genobject.h, строка 17 · prototype

```
void _PyAsyncGen_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897286"></a>

## _PyOS_ResetGetOpt

Source/ThirdParty/Python3/Win64/include/internal/pycore_getopt.h, строка 12 · prototype

```
void _PyOS_ResetGetOpt(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897287"></a>

## _PyOS_GetOpt

Source/ThirdParty/Python3/Win64/include/internal/pycore_getopt.h, строка 20 · prototype

```
int _PyOS_GetOpt(Py_ssize_t argc,wchar_t * const * argv,int * longindex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897288"></a>

## _PyHamt_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 33 · prototype

```
void _PyHamt_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897289"></a>

## _PyHamt_New

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 92 · prototype

```
PyHamtObject * _PyHamt_New(void)
```

Комментарий исходника

```
Create a new HAMT immutable mapping.
```

<a id="sym-1897290"></a>

## _PyHamt_Assoc

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 96 · prototype

```
PyHamtObject * _PyHamt_Assoc(PyHamtObject * o,PyObject * key,PyObject * val)
```

Комментарий исходника

```
Return a new collection based on "o", but with an additional
key/val pair.
```

<a id="sym-1897291"></a>

## _PyHamt_Without

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 99 · prototype

```
PyHamtObject * _PyHamt_Without(PyHamtObject * o,PyObject * key)
```

Комментарий исходника

```
Return a new collection based on "o", but without "key".
```

<a id="sym-1897292"></a>

## _PyHamt_Find

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 108 · prototype

```
int _PyHamt_Find(PyHamtObject * o,PyObject * key,PyObject ** val)
```

Комментарий исходника

```
Find "key" in the "o" collection.

Return:
- -1: An error occurred.
- 0: "key" wasn't found in "o".
- 1: "key" is in "o"; "*val" is set to its value (a borrowed ref).
```

<a id="sym-1897293"></a>

## _PyHamt_Eq

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 117 · prototype

```
int _PyHamt_Eq(PyHamtObject * v,PyHamtObject * w)
```

Комментарий исходника

```
Check if "v" is equal to "w".

Return:
- 0: v != w
- 1: v == w
- -1: An error occurred.
```

<a id="sym-1897294"></a>

## _PyHamt_Len

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 120 · prototype

```
Py_ssize_t _PyHamt_Len(PyHamtObject * o)
```

Комментарий исходника

```
Return the size of "o"; equivalent of "len(o)".
```

<a id="sym-1897295"></a>

## _PyHamt_NewIterKeys

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 123 · prototype

```
PyObject * _PyHamt_NewIterKeys(PyHamtObject * o)
```

Комментарий исходника

```
Return a Keys iterator over "o".
```

<a id="sym-1897296"></a>

## _PyHamt_NewIterValues

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 126 · prototype

```
PyObject * _PyHamt_NewIterValues(PyHamtObject * o)
```

Комментарий исходника

```
Return a Values iterator over "o".
```

<a id="sym-1897297"></a>

## _PyHamt_NewIterItems

Source/ThirdParty/Python3/Win64/include/internal/pycore_hamt.h, строка 129 · prototype

```
PyObject * _PyHamt_NewIterItems(PyHamtObject * o)
```

Комментарий исходника

```
Return a Items iterator over "o".
```

<a id="sym-1897298"></a>

## _Py_hashtable_hash_ptr

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 74 · prototype

```
Py_uhash_t _Py_hashtable_hash_ptr(const void * key)
```

Комментарий исходника

```
Hash a pointer (void*)
```

<a id="sym-1897299"></a>

## _Py_hashtable_compare_direct

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 77 · prototype

```
int _Py_hashtable_compare_direct(const void * key1,const void * key2)
```

Комментарий исходника

```
Comparison using memcmp()
```

<a id="sym-1897300"></a>

## _Py_hashtable_new

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 81 · prototype

```
_Py_hashtable_t * _Py_hashtable_new(_Py_hashtable_hash_func hash_func,_Py_hashtable_compare_func compare_func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897301"></a>

## _Py_hashtable_new_full

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 85 · prototype

```
_Py_hashtable_t * _Py_hashtable_new_full(_Py_hashtable_hash_func hash_func,_Py_hashtable_compare_func compare_func,_Py_hashtable_destroy_func key_destroy_func,_Py_hashtable_destroy_func value_destroy_func,_Py_hashtable_allocator_t * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897302"></a>

## _Py_hashtable_destroy

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 92 · prototype

```
void _Py_hashtable_destroy(_Py_hashtable_t * ht)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897303"></a>

## _Py_hashtable_clear

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 94 · prototype

```
void _Py_hashtable_clear(_Py_hashtable_t * ht)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897304"></a>

## _Py_hashtable_foreach

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 103 · prototype

```
int _Py_hashtable_foreach(_Py_hashtable_t * ht,_Py_hashtable_foreach_func func,void * user_data)
```

Комментарий исходника

```
Call func() on each entry of the hashtable.
Iteration stops if func() result is non-zero, in this case it's the result
of the call. Otherwise, the function returns 0.
```

<a id="sym-1897305"></a>

## _Py_hashtable_size

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 108 · prototype

```
size_t _Py_hashtable_size(const _Py_hashtable_t * ht)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897306"></a>

## _Py_hashtable_set

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 112 · prototype

```
int _Py_hashtable_set(_Py_hashtable_t * ht,const void * key,void * value)
```

Комментарий исходника

```
Add a new entry to the hash. The key must not be present in the hash table.
Return 0 on success, -1 on memory error.
```

<a id="sym-1897307"></a>

## _Py_hashtable_get_entry

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 121 · function

```
_Py_hashtable_entry_t * _Py_hashtable_get_entry(_Py_hashtable_t * ht,const void * key)
```

Возвращает результат ht->get_entry_func с аргументами ht, key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает ht->get_entry_func(ht, key)
```

<a id="sym-1897308"></a>

## _Py_hashtable_get

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 132 · prototype

```
void * _Py_hashtable_get(_Py_hashtable_t * ht,const void * key)
```

Комментарий исходника

```
Get value from an entry.
Return NULL if the entry is not found.

Use _Py_hashtable_get_entry() to distinguish entry value equal to NULL
and entry not found.
```

<a id="sym-1897309"></a>

## _Py_hashtable_steal

Source/ThirdParty/Python3/Win64/include/internal/pycore_hashtable.h, строка 140 · prototype

```
void * _Py_hashtable_steal(_Py_hashtable_t * ht,const void * key)
```

Комментарий исходника

```
Remove a key and its associated value without calling key and value destroy
functions.

Return the removed value if the key was found.
Return NULL if the key was not found.
```

<a id="sym-1897310"></a>

## _PyImport_ReInitLock

Source/ThirdParty/Python3/Win64/include/internal/pycore_import.h, строка 9 · prototype

```
PyStatus _PyImport_ReInitLock(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897311"></a>

## _PyImport_BootstrapImp

Source/ThirdParty/Python3/Win64/include/internal/pycore_import.h, строка 11 · prototype

```
PyObject * _PyImport_BootstrapImp(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897312"></a>

## _PyErr_SetFromPyStatus

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 47 · prototype

```
PyObject * _PyErr_SetFromPyStatus(PyStatus status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897313"></a>

## _PyWideStringList_CheckConsistency

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 54 · prototype

```
int _PyWideStringList_CheckConsistency(const PyWideStringList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897314"></a>

## _PyWideStringList_Clear

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 56 · prototype

```
void _PyWideStringList_Clear(PyWideStringList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897315"></a>

## _PyWideStringList_Copy

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 57 · prototype

```
int _PyWideStringList_Copy(PyWideStringList * list,const PyWideStringList * list2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897316"></a>

## _PyWideStringList_Extend

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 59 · prototype

```
PyStatus _PyWideStringList_Extend(PyWideStringList * list,const PyWideStringList * list2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897317"></a>

## _PyWideStringList_AsList

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 61 · prototype

```
PyObject * _PyWideStringList_AsList(const PyWideStringList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897318"></a>

## _PyArgv_AsWstrList

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 73 · prototype

```
PyStatus _PyArgv_AsWstrList(const _PyArgv * args,PyWideStringList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897319"></a>

## _Py_str_to_int

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 79 · prototype

```
int _Py_str_to_int(const char * str,int * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897320"></a>

## _Py_get_xoption

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 82 · prototype

```
const wchar_t * _Py_get_xoption(const PyWideStringList * xoptions,const wchar_t * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897321"></a>

## _Py_GetEnv

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 85 · prototype

```
const char * _Py_GetEnv(int use_environment,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897322"></a>

## _Py_get_env_flag

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 88 · prototype

```
void _Py_get_env_flag(int use_environment,int * flag,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897323"></a>

## _Py_ClearArgcArgv

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 94 · prototype

```
void _Py_ClearArgcArgv(void)
```

Комментарий исходника

```
Py_GetArgcArgv() helper
```

<a id="sym-1897324"></a>

## _PyPreCmdline_Clear

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 115 · prototype

```
void _PyPreCmdline_Clear(_PyPreCmdline * cmdline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897325"></a>

## _PyPreCmdline_SetArgv

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 116 · prototype

```
PyStatus _PyPreCmdline_SetArgv(_PyPreCmdline * cmdline,const _PyArgv * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897326"></a>

## _PyPreCmdline_SetConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 118 · prototype

```
PyStatus _PyPreCmdline_SetConfig(const _PyPreCmdline * cmdline,PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897327"></a>

## _PyPreCmdline_Read

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 121 · prototype

```
PyStatus _PyPreCmdline_Read(_PyPreCmdline * cmdline,const PyPreConfig * preconfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897328"></a>

## _PyPreConfig_InitCompatConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 127 · prototype

```
void _PyPreConfig_InitCompatConfig(PyPreConfig * preconfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897329"></a>

## _PyPreConfig_InitFromConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 128 · prototype

```
void _PyPreConfig_InitFromConfig(PyPreConfig * preconfig,const PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897330"></a>

## _PyPreConfig_InitFromPreConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 131 · prototype

```
PyStatus _PyPreConfig_InitFromPreConfig(PyPreConfig * preconfig,const PyPreConfig * config2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897331"></a>

## _PyPreConfig_AsDict

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 134 · prototype

```
PyObject * _PyPreConfig_AsDict(const PyPreConfig * preconfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897332"></a>

## _PyPreConfig_GetConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 135 · prototype

```
void _PyPreConfig_GetConfig(PyPreConfig * preconfig,const PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897333"></a>

## _PyPreConfig_Read

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 137 · prototype

```
PyStatus _PyPreConfig_Read(PyPreConfig * preconfig,const _PyArgv * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897334"></a>

## _PyPreConfig_Write

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 139 · prototype

```
PyStatus _PyPreConfig_Write(const PyPreConfig * preconfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897335"></a>

## _PyConfig_InitCompatConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 151 · prototype

```
void _PyConfig_InitCompatConfig(PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897336"></a>

## _PyConfig_Copy

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 152 · prototype

```
PyStatus _PyConfig_Copy(PyConfig * config,const PyConfig * config2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897337"></a>

## _PyConfig_InitPathConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 155 · prototype

```
PyStatus _PyConfig_InitPathConfig(PyConfig * config,int compute_path_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897338"></a>

## _PyConfig_InitImportConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 158 · prototype

```
PyStatus _PyConfig_InitImportConfig(PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897339"></a>

## _PyConfig_Read

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 159 · prototype

```
PyStatus _PyConfig_Read(PyConfig * config,int compute_path_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897340"></a>

## _PyConfig_Write

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 160 · prototype

```
PyStatus _PyConfig_Write(const PyConfig * config,struct pyruntimestate * runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897341"></a>

## _PyConfig_SetPyArgv

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 162 · prototype

```
PyStatus _PyConfig_SetPyArgv(PyConfig * config,const _PyArgv * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897342"></a>

## _PyConfig_AsDict

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 166 · prototype

```
PyObject * _PyConfig_AsDict(const PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897343"></a>

## _PyConfig_FromDict

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 167 · prototype

```
int _PyConfig_FromDict(PyConfig * config,PyObject * dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897344"></a>

## _Py_DumpPathConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 169 · prototype

```
void _Py_DumpPathConfig(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897345"></a>

## _Py_Get_Getpath_CodeObject

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 171 · prototype

```
PyObject * _Py_Get_Getpath_CodeObject(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897346"></a>

## _Py_GetConfigsAsDict

Source/ThirdParty/Python3/Win64/include/internal/pycore_initconfig.h, строка 178 · prototype

```
PyObject * _Py_GetConfigsAsDict(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897347"></a>

## _PyInterpreterState_ClearModules

Source/ThirdParty/Python3/Win64/include/internal/pycore_interp.h, строка 200 · prototype

```
void _PyInterpreterState_ClearModules(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897348"></a>

## _PyInterpreterState_Clear

Source/ThirdParty/Python3/Win64/include/internal/pycore_interp.h, строка 201 · prototype

```
void _PyInterpreterState_Clear(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897349"></a>

## _PyInterpreterState_LookUpID

Source/ThirdParty/Python3/Win64/include/internal/pycore_interp.h, строка 218 · prototype

```
PyInterpreterState * _PyInterpreterState_LookUpID(int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897350"></a>

## _PyInterpreterState_IDInitref

Source/ThirdParty/Python3/Win64/include/internal/pycore_interp.h, строка 220 · prototype

```
int _PyInterpreterState_IDInitref(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897351"></a>

## _PyInterpreterState_IDIncref

Source/ThirdParty/Python3/Win64/include/internal/pycore_interp.h, строка 221 · prototype

```
int _PyInterpreterState_IDIncref(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897352"></a>

## _PyInterpreterState_IDDecref

Source/ThirdParty/Python3/Win64/include/internal/pycore_interp.h, строка 222 · prototype

```
void _PyInterpreterState_IDDecref(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897353"></a>

## _PyInterpreterID_New

Source/ThirdParty/Python3/Win64/include/internal/pycore_interpreteridobject.h, строка 15 · prototype

```
PyObject * _PyInterpreterID_New(int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897354"></a>

## _PyInterpreterState_GetIDObject

Source/ThirdParty/Python3/Win64/include/internal/pycore_interpreteridobject.h, строка 16 · prototype

```
PyObject * _PyInterpreterState_GetIDObject(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897355"></a>

## _PyInterpreterID_LookUp

Source/ThirdParty/Python3/Win64/include/internal/pycore_interpreteridobject.h, строка 17 · prototype

```
PyInterpreterState * _PyInterpreterID_LookUp(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897356"></a>

## _PyList_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_list.h, строка 16 · prototype

```
void _PyList_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897357"></a>

## _PyList_AppendTakeRefListResize

Source/ThirdParty/Python3/Win64/include/internal/pycore_list.h, строка 41 · prototype

```
int _PyList_AppendTakeRefListResize(PyListObject * self,PyObject * newitem)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 56](symbols-1898.md#sym-1897358)

<a id="sym-1897358"></a>

## _PyList_AppendTakeRef

Source/ThirdParty/Python3/Win64/include/internal/pycore_list.h, строка 44 · function

```
int _PyList_AppendTakeRef(PyListObject * self,PyObject * newitem)
```

AST · строки 44–57

```
46 Вызывает assert(self != NULL && newitem != NULL)
47 Вызывает assert(PyList_Check(self))
48 Объявляет — Py_ssize_t len = PyList_GET_SIZE(self);
49 Объявляет — Py_ssize_t allocated = self->allocated;
50 Вызывает assert((size_t)len + 1 < PY_SSIZE_T_MAX)
51 Если (allocated > len)
52   Вызывает PyList_SET_ITEM(self, len, newitem)
53   Вызывает Py_SET_SIZE(self, len + 1)
54   Возвращает 0
56 Возвращает _PyList_AppendTakeRefListResize(self, newitem)
```

<a id="sym-1897359"></a>

## _PyLong_InitTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 52 · prototype

```
PyStatus _PyLong_InitTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897360"></a>

## _PyLong_FiniTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 53 · prototype

```
void _PyLong_FiniTypes(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897361"></a>

## _PyLong_GetZero

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 68 · function

```
PyObject * _PyLong_GetZero(void)
```

AST · строки 68–69

```
69 Возвращает (PyObject *)&_PyLong_SMALL_INTS[_PY_NSMALLNEGINTS]
```

<a id="sym-1897362"></a>

## _PyLong_GetOne

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 73 · function

```
PyObject * _PyLong_GetOne(void)
```

AST · строки 73–74

```
74 Возвращает (PyObject *)&_PyLong_SMALL_INTS[_PY_NSMALLNEGINTS+1]
```

<a id="sym-1897363"></a>

## _PyLong_FromUnsignedChar

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 76 · function

```
PyObject * _PyLong_FromUnsignedChar(unsigned char i)
```

AST · строки 76–79

```
78 Возвращает Py_NewRef((PyObject *)&_PyLong_SMALL_INTS[_PY_NSMALLNEGINTS+i])
```

<a id="sym-1897364"></a>

## _PyLong_Add

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 81 · prototype

```
PyObject * _PyLong_Add(PyLongObject * left,PyLongObject * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897365"></a>

## _PyLong_Multiply

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 82 · prototype

```
PyObject * _PyLong_Multiply(PyLongObject * left,PyLongObject * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897366"></a>

## _PyLong_Subtract

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 83 · prototype

```
PyObject * _PyLong_Subtract(PyLongObject * left,PyLongObject * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897367"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 87 · prototype

```
PyAPI_DATA(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-1684)

Комментарий исходника

```
Used by Python/mystrtoul.c, _PyBytes_FromHex(),
_PyBytes_DecodeEscape(), etc.
```

<a id="sym-1897368"></a>

## _PyLong_FormatAdvancedWriter

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 91 · prototype

```
int _PyLong_FormatAdvancedWriter(_PyUnicodeWriter * writer,PyObject * obj,PyObject * format_spec,Py_ssize_t start,Py_ssize_t end)
```

Комментарий исходника

```
Format the object based on the format_spec, as defined in PEP 3101
(Advanced String Formatting).
```

<a id="sym-1897369"></a>

## _PyLong_FormatWriter

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 98 · prototype

```
int _PyLong_FormatWriter(_PyUnicodeWriter * writer,PyObject * obj,int base,int alternate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897370"></a>

## _PyLong_FormatBytesWriter

Source/ThirdParty/Python3/Win64/include/internal/pycore_long.h, строка 104 · prototype

```
char * _PyLong_FormatBytesWriter(_PyBytesWriter * writer,char * str,PyObject * obj,int base,int alternate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897371"></a>

## _PyModule_GetDef

Source/ThirdParty/Python3/Win64/include/internal/pycore_moduleobject.h, строка 21 · function

```
PyModuleDef * _PyModule_GetDef(PyObject * mod)
```

AST · строки 21–24

```
22 Вызывает assert(PyModule_Check(mod))
23 Возвращает ((PyModuleObject *)mod)->md_def
```

<a id="sym-1897372"></a>

## _PyModule_GetState

Source/ThirdParty/Python3/Win64/include/internal/pycore_moduleobject.h, строка 26 · function

```
void * _PyModule_GetState(PyObject * mod)
```

AST · строки 26–29

```
27 Вызывает assert(PyModule_Check(mod))
28 Возвращает ((PyModuleObject *)mod)->md_state
```

<a id="sym-1897373"></a>

## _PyModule_GetDict

Source/ThirdParty/Python3/Win64/include/internal/pycore_moduleobject.h, строка 31 · function

```
PyObject * _PyModule_GetDict(PyObject * mod)
```

AST · строки 31–37

```
32 Вызывает assert(PyModule_Check(mod))
33 Объявляет — PyObject *dict = ((PyModuleObject *)mod) -> md_dict;
35 Вызывает assert(dict != NULL)
36 Возвращает dict
```

<a id="sym-1897374"></a>

## _PyNamespace_New

Source/ThirdParty/Python3/Win64/include/internal/pycore_namespace.h, строка 15 · prototype

```
PyObject * _PyNamespace_New(PyObject * kwds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897375"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 28 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897376"></a>

## _Py_DECREF_SPECIALIZED

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 35 · function

```
void _Py_DECREF_SPECIALIZED(PyObject * op,const destructor destruct)
```

AST · строки 35–49

```
37 Ветка препроцессора — #ifdef Py_REF_DEBUG
38   Операция — _Py_RefTotal--
40 Если (--op->ob_refcnt != 0)
41   Вызывает assert(op->ob_refcnt > 0)
43 Иначе
44   Ветка препроцессора — #ifdef Py_TRACE_REFS
45     Вызывает _Py_ForgetReference(op)
47   Вызывает destruct(op)
```

<a id="sym-1897377"></a>

## _Py_DECREF_NO_DEALLOC

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 52 · function

```
void _Py_DECREF_NO_DEALLOC(PyObject * op)
```

AST · строки 52–63

```
54 Ветка препроцессора — #ifdef Py_REF_DEBUG
55   Операция — _Py_RefTotal--
57 Операция — op->ob_refcnt--
58 Ветка препроцессора — #ifdef Py_DEBUG
59   Если (op->ob_refcnt <= 0)
60     Вызывает _Py_FatalRefcountError("Expected a positive remaining refcount")
```

<a id="sym-1897378"></a>

## _PyType_CheckConsistency

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 65 · prototype

```
int _PyType_CheckConsistency(PyTypeObject * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897379"></a>

## _PyDict_CheckConsistency

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 66 · prototype

```
int _PyDict_CheckConsistency(PyObject * mp,int check_content)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897380"></a>

## _PyTraceMalloc_NewReference

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 72 · prototype

```
int _PyTraceMalloc_NewReference(PyObject * op)
```

Комментарий исходника

```
Update the Python traceback of an object. This function must be called
when a memory block is reused from a free list.

Internal function called by _Py_NewReference().
```

<a id="sym-1897381"></a>

## _PyType_HasFeature

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 76 · function

```
int _PyType_HasFeature(PyTypeObject * type,unsigned long feature)
```

AST · строки 76–78

```
77 Возвращает ((type->tp_flags & feature) != 0)
```

<a id="sym-1897382"></a>

## _PyType_InitCache

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 80 · prototype

```
void _PyType_InitCache(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897383"></a>

## _PyObject_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 89 · function

```
void _PyObject_Init(PyObject * op,PyTypeObject * typeobj)
```

AST · строки 89–97

```
91 Вызывает assert(op != NULL)
92 Вызывает Py_SET_TYPE(op, typeobj)
93 Если (_PyType_HasFeature(typeobj, Py_TPFLAGS_HEAPTYPE))
94   Вызывает Py_INCREF(typeobj)
96 Вызывает _Py_NewReference(op)
```

<a id="sym-1897384"></a>

## _PyObject_InitVar

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 100 · function

```
void _PyObject_InitVar(PyVarObject * op,PyTypeObject * typeobj,Py_ssize_t size)
```

AST · строки 100–105

```
102 Вызывает assert(op != NULL)
103 Вызывает Py_SET_SIZE(op, size)
104 Вызывает _PyObject_Init((PyObject *)op, typeobj)
```

<a id="sym-1897385"></a>

## _PyObject_GC_TRACK

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 121 · function

```
void _PyObject_GC_TRACK(const char * filename,int lineno,PyObject * op)
```

AST · строки 121–145

```
128 Вызывает _PyObject_ASSERT_FROM(op, !_PyObject_GC_IS_TRACKED(op), "object already tracked by the garbage collector", filename, lineno, __func__)
132 Объявляет — PyGC_Head *gc = _Py_AS_GC(op);
133 Вызывает _PyObject_ASSERT_FROM(op, (gc->_gc_prev & _PyGC_PREV_MASK_COLLECTING) == 0, "object is in generation which is garbage collected", filename, lineno, __func__)
138 Объявляет — PyInterpreterState *interp = _PyInterpreterState_GET();
139 Объявляет — PyGC_Head *generation0 = interp->gc.generation0;
140 Объявляет — PyGC_Head *last = (PyGC_Head*)(generation0->_gc_prev);
141 Вызывает _PyGCHead_SET_NEXT(last, gc)
142 Вызывает _PyGCHead_SET_PREV(gc, last)
143 Вызывает _PyGCHead_SET_NEXT(gc, generation0)
144 Записывает в generation0->_gc_prev значение (uintptr_t)gc
```

<a id="sym-1897386"></a>

## _PyObject_GC_UNTRACK

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 157 · function

```
void _PyObject_GC_UNTRACK(const char * filename,int lineno,PyObject * op)
```

AST · строки 157–175

```
164 Вызывает _PyObject_ASSERT_FROM(op, _PyObject_GC_IS_TRACKED(op), "object not tracked by the garbage collector", filename, lineno, __func__)
168 Объявляет — PyGC_Head *gc = _Py_AS_GC(op);
169 Объявляет — PyGC_Head *prev = _PyGCHead_PREV(gc);
170 Объявляет — PyGC_Head *next = _PyGCHead_NEXT(gc);
171 Вызывает _PyGCHead_SET_NEXT(prev, next)
172 Вызывает _PyGCHead_SET_PREV(next, prev)
173 Записывает в gc->_gc_next значение 0
174 Обновляет gc->_gc_prev операцией &= с _PyGC_PREV_MASK_FINALIZED
```

<a id="sym-1897387"></a>

## _PyDebug_PrintTotalRefs

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 193 · prototype

```
void _PyDebug_PrintTotalRefs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897388"></a>

## _Py_AddToAllObjects

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 197 · prototype

```
void _Py_AddToAllObjects(PyObject * op,int force)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897389"></a>

## _Py_PrintReferences

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 198 · prototype

```
void _Py_PrintReferences(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897390"></a>

## _Py_PrintReferenceAddresses

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 199 · prototype

```
void _Py_PrintReferenceAddresses(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897391"></a>

## _PyObject_GET_WEAKREFS_LISTPTR

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 203 · function

```
PyObject ** _PyObject_GET_WEAKREFS_LISTPTR(PyObject * op)
```

AST · строки 203–207

```
205 Объявляет — Py_ssize_t offset = Py_TYPE(op)->tp_weaklistoffset;
206 Возвращает (PyObject **)((char *)op + offset)
```

<a id="sym-1897392"></a>

## _PyObject_IS_GC

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 211 · function

```
int _PyObject_IS_GC(PyObject * obj)
```

AST · строки 211–216

```
213 Возвращает (PyType_IS_GC(Py_TYPE(obj)) && (Py_TYPE(obj)->tp_is_gc == NULL || Py_TYPE(obj)->tp_is_gc(obj)))
```

<a id="sym-1897393"></a>

## _PyType_PreHeaderSize

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 222 · function

```
size_t _PyType_PreHeaderSize(PyTypeObject * tp)
```

AST · строки 222–226

```
224 Возвращает _PyType_IS_GC(tp) * sizeof(PyGC_Head) + _PyType_HasFeature(tp, Py_TPFLAGS_MANAGED_DICT) * 2 * sizeof(PyObject *)
```

<a id="sym-1897394"></a>

## _PyObject_GC_Link

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 228 · prototype

```
void _PyObject_GC_Link(PyObject * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897395"></a>

## _Py_CheckSlotResult

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 231 · prototype

```
int _Py_CheckSlotResult(PyObject * obj,const char * slot_name,int success)
```

Комментарий исходника

```
Usage: assert(_Py_CheckSlotResult(obj, "__getitem__", result != NULL));
```

<a id="sym-1897396"></a>

## _PyType_SUPPORTS_WEAKREFS

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 241 · function

```
int _PyType_SUPPORTS_WEAKREFS(PyTypeObject * type)
```

AST · строки 241–243

```
242 Возвращает (type->tp_weaklistoffset > 0)
```

<a id="sym-1897397"></a>

## _PyType_AllocNoTrack

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 245 · prototype

```
PyObject * _PyType_AllocNoTrack(PyTypeObject * type,Py_ssize_t nitems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897398"></a>

## _PyObject_InitializeDict

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 247 · prototype

```
int _PyObject_InitializeDict(PyObject * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897399"></a>

## _PyObject_StoreInstanceAttribute

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 248 · prototype

```
int _PyObject_StoreInstanceAttribute(PyObject * obj,PyDictValues * values,PyObject * name,PyObject * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897400"></a>

## _PyObject_GetInstanceAttribute

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 250 · prototype

```
PyObject * _PyObject_GetInstanceAttribute(PyObject * obj,PyDictValues * values,PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897401"></a>

## _PyObject_ValuesPointer

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 253 · function

```
PyDictValues ** _PyObject_ValuesPointer(PyObject * obj)
```

AST · строки 253–257

```
255 Вызывает assert(Py_TYPE(obj)->tp_flags & Py_TPFLAGS_MANAGED_DICT)
256 Возвращает ((PyDictValues **)obj)-4
```

<a id="sym-1897402"></a>

## _PyObject_ManagedDictPointer

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 259 · function

```
PyObject ** _PyObject_ManagedDictPointer(PyObject * obj)
```

AST · строки 259–263

```
261 Вызывает assert(Py_TYPE(obj)->tp_flags & Py_TPFLAGS_MANAGED_DICT)
262 Возвращает ((PyObject **)obj)-3
```

<a id="sym-1897403"></a>

## _PyObject_DictPointer

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 267 · prototype

```
PyObject ** _PyObject_DictPointer(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897404"></a>

## _PyObject_VisitInstanceAttributes

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 268 · prototype

```
int _PyObject_VisitInstanceAttributes(PyObject * self,visitproc visit,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897405"></a>

## _PyObject_ClearInstanceAttributes

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 269 · prototype

```
void _PyObject_ClearInstanceAttributes(PyObject * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897406"></a>

## _PyObject_FreeInstanceAttributes

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 270 · prototype

```
void _PyObject_FreeInstanceAttributes(PyObject * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897407"></a>

## _PyObject_IsInstanceDictEmpty

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 271 · prototype

```
int _PyObject_IsInstanceDictEmpty(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897408"></a>

## _PyType_GetSubclasses

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 272 · prototype

```
PyObject * _PyType_GetSubclasses(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897409"></a>

## _PyObject_LookupSpecial

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 278 · prototype

```
PyObject * _PyObject_LookupSpecial(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897410"></a>

## _PyCFunctionWithKeywords_TrampolineCall

Source/ThirdParty/Python3/Win64/include/internal/pycore_object.h, строка 298 · prototype

```
PyObject * _PyCFunctionWithKeywords_TrampolineCall(PyCFunctionWithKeywords meth,PyObject *,PyObject *,PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-2086)

<a id="sym-1897411"></a>

## _PyParser_ASTFromString

Source/ThirdParty/Python3/Win64/include/internal/pycore_parser.h, строка 11 · prototype

```
struct:_mod * _PyParser_ASTFromString(const char * str,PyObject * filename,int mode,PyCompilerFlags * flags,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897412"></a>

## _PyParser_ASTFromFile

Source/ThirdParty/Python3/Win64/include/internal/pycore_parser.h, строка 17 · prototype

```
struct:_mod * _PyParser_ASTFromFile(FILE * fp,PyObject * filename_ob,const char * enc,int mode,const char * ps1,const char * ps2,PyCompilerFlags * flags,int * errcode,PyArena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897413"></a>

## _PyPathConfig_ClearGlobal

Source/ThirdParty/Python3/Win64/include/internal/pycore_pathconfig.h, строка 11 · prototype

```
void _PyPathConfig_ClearGlobal(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897414"></a>

## _PyPathConfig_ReadGlobal

Source/ThirdParty/Python3/Win64/include/internal/pycore_pathconfig.h, строка 12 · prototype

```
PyStatus _PyPathConfig_ReadGlobal(PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897415"></a>

## _PyPathConfig_UpdateGlobal

Source/ThirdParty/Python3/Win64/include/internal/pycore_pathconfig.h, строка 13 · prototype

```
PyStatus _PyPathConfig_UpdateGlobal(const PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897416"></a>

## _PyPathConfig_GetGlobalModuleSearchPath

Source/ThirdParty/Python3/Win64/include/internal/pycore_pathconfig.h, строка 14 · prototype

```
const wchar_t * _PyPathConfig_GetGlobalModuleSearchPath(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897417"></a>

## _PyPathConfig_ComputeSysPath0

Source/ThirdParty/Python3/Win64/include/internal/pycore_pathconfig.h, строка 16 · prototype

```
int _PyPathConfig_ComputeSysPath0(const PyWideStringList * argv,PyObject ** path0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897418"></a>

## _PyArena_New

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyarena.h, строка 38 · prototype

```
PyArena * _PyArena_New(void)
```

Комментарий исходника

```
_PyArena_New() and _PyArena_Free() create a new arena and free it,
respectively.  Once an arena has been created, it can be used
to allocate memory via _PyArena_Malloc().  Pointers to PyObject can
also be registered with the arena via _PyArena_AddPyObject(), and the
arena will ensure that the PyObjects stay alive at least until
_PyArena_Free() is called.  When an arena is freed, all the memory it
allocated is freed, the arena releases internal references to registered
PyObject*, and none of its pointers are valid.
XXX (tim) What does "none of its pointers are valid" mean?  Does it
XXX mean that pointers previously obtained via _PyArena_Malloc() are
XXX no longer valid?  (That's clearly true, but not sure that's what
XXX the text is trying to say.)

_PyArena_New() returns an arena pointer.  On error, it
returns a negative number and sets an exception.
XXX (tim):  Not true.  On error, _PyArena_New() actually returns NULL,
XXX and looks like it may or may not set an exception (e.g., if the
XXX internal PyList_New(0) returns NULL, _PyArena_New() passes that on
XXX and an exception is set; OTOH, if the internal
XXX block_new(DEFAULT_BLOCK_SIZE) returns NULL, that's passed on but
XXX an exception is not set in that case).
```

<a id="sym-1897419"></a>

## _PyArena_Free

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyarena.h, строка 39 · prototype

```
void _PyArena_Free(PyArena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897420"></a>

## _PyArena_Malloc

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyarena.h, строка 53 · prototype

```
void * _PyArena_Malloc(PyArena *,size_t size)
```

Комментарий исходника

```
Mostly like malloc(), return the address of a block of memory spanning
`size` bytes, or return NULL (without setting an exception) if enough
new memory can't be obtained.  Unlike malloc(0), _PyArena_Malloc() with
size=0 does not guarantee to return a unique pointer (the pointer
returned may equal one or more other pointers obtained from
_PyArena_Malloc()).
Note that pointers obtained via _PyArena_Malloc() must never be passed to
the system free() or realloc(), or to any of Python's similar memory-
management functions.  _PyArena_Malloc()-obtained pointers remain valid
until _PyArena_Free(ar) is called, at which point all pointers obtained
from the arena `ar` become invalid simultaneously.
```

<a id="sym-1897421"></a>

## _PyArena_AddPyObject

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyarena.h, строка 59 · prototype

```
int _PyArena_AddPyObject(PyArena *,PyObject *)
```

Комментарий исходника

```
This routine isn't a proper arena allocation routine.  It takes
a PyObject* and records it so that it can be DECREFed when the
arena is freed.
```

<a id="sym-1897422"></a>

## _PyErr_InitTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 14 · prototype

```
PyStatus _PyErr_InitTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897423"></a>

## _PyErr_FiniTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 15 · prototype

```
void _PyErr_FiniTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897424"></a>

## _PyErr_Occurred

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 20 · function

```
PyObject * _PyErr_Occurred(PyThreadState * tstate)
```

AST · строки 20–24

```
22 Вызывает assert(tstate != NULL)
23 Возвращает tstate->curexc_type
```

<a id="sym-1897425"></a>

## _PyErr_ClearExcState

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 26 · function

```
void _PyErr_ClearExcState(_PyErr_StackItem * exc_state)
```

Передаёт управление Py_CLEAR с аргументами exc_state->exc_value. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Py_CLEAR(exc_state->exc_value)
```

<a id="sym-1897426"></a>

## _PyErr_StackItemToExcInfoTuple

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 31 · prototype

```
PyObject * _PyErr_StackItemToExcInfoTuple(_PyErr_StackItem * err_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897427"></a>

## _PyErr_Fetch

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 34 · prototype

```
void _PyErr_Fetch(PyThreadState * tstate,PyObject ** type,PyObject ** value,PyObject ** traceback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897428"></a>

## _PyErr_ExceptionMatches

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 40 · prototype

```
int _PyErr_ExceptionMatches(PyThreadState * tstate,PyObject * exc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897429"></a>

## _PyErr_Restore

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 44 · prototype

```
void _PyErr_Restore(PyThreadState * tstate,PyObject * type,PyObject * value,PyObject * traceback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897430"></a>

## _PyErr_SetObject

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 50 · prototype

```
void _PyErr_SetObject(PyThreadState * tstate,PyObject * type,PyObject * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897431"></a>

## _PyErr_ChainStackItem

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 55 · prototype

```
void _PyErr_ChainStackItem(_PyErr_StackItem * exc_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897432"></a>

## _PyErr_Clear

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 58 · prototype

```
void _PyErr_Clear(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897433"></a>

## _PyErr_SetNone

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 60 · prototype

```
void _PyErr_SetNone(PyThreadState * tstate,PyObject * exception)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897434"></a>

## _PyErr_NoMemory

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 62 · prototype

```
PyObject * _PyErr_NoMemory(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897435"></a>

## _PyErr_SetString

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 64 · prototype

```
void _PyErr_SetString(PyThreadState * tstate,PyObject * exception,const char * string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897436"></a>

## _PyErr_Format

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 69 · prototype

```
PyObject * _PyErr_Format(PyThreadState * tstate,PyObject * exception,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897437"></a>

## _PyErr_NormalizeException

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 75 · prototype

```
void _PyErr_NormalizeException(PyThreadState * tstate,PyObject ** exc,PyObject ** val,PyObject ** tb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897438"></a>

## _PyErr_FormatFromCauseTstate

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 81 · prototype

```
PyObject * _PyErr_FormatFromCauseTstate(PyThreadState * tstate,PyObject * exception,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897439"></a>

## _PyExc_CreateExceptionGroup

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 87 · prototype

```
PyObject * _PyExc_CreateExceptionGroup(const char * msg,PyObject * excs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897440"></a>

## _PyExc_PrepReraiseStar

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 91 · prototype

```
PyObject * _PyExc_PrepReraiseStar(PyObject * orig,PyObject * excs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897441"></a>

## _PyErr_CheckSignalsTstate

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 95 · prototype

```
int _PyErr_CheckSignalsTstate(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897442"></a>

## _Py_DumpExtensionModules

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 97 · prototype

```
void _Py_DumpExtensionModules(int fd,PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897443"></a>

## _Py_Offer_Suggestions

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 99 · prototype

```
PyObject * _Py_Offer_Suggestions(PyObject * exception)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897444"></a>

## _Py_UTF8_Edit_Cost

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyerrors.h, строка 100 · prototype

```
Py_ssize_t _Py_UTF8_Edit_Cost(PyObject * str_a,PyObject * str_b,Py_ssize_t max_cost)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897445"></a>

## _Py_KeyedHash

Source/ThirdParty/Python3/Win64/include/internal/pycore_pyhash.h, строка 8 · prototype

```
uint64_t _Py_KeyedHash(uint64_t,const char *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897446"></a>

## _Py_SetFileSystemEncoding

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 21 · prototype

```
int _Py_SetFileSystemEncoding(const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897447"></a>

## _Py_ClearFileSystemEncoding

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 24 · prototype

```
void _Py_ClearFileSystemEncoding(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897448"></a>

## _PyUnicode_InitEncodings

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 25 · prototype

```
PyStatus _PyUnicode_InitEncodings(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897449"></a>

## _PyUnicode_EnableLegacyWindowsFSEncoding

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 27 · prototype

```
int _PyUnicode_EnableLegacyWindowsFSEncoding(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897450"></a>

## _Py_ClearStandardStreamEncoding

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 30 · prototype

```
void _Py_ClearStandardStreamEncoding(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897451"></a>

## _Py_IsLocaleCoercionTarget

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 32 · prototype

```
int _Py_IsLocaleCoercionTarget(const char * ctype_loc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897452"></a>

## _PyFaulthandler_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 36 · prototype

```
PyStatus _PyFaulthandler_Init(int enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897453"></a>

## _PyTraceMalloc_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 37 · prototype

```
int _PyTraceMalloc_Init(int enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897454"></a>

## _PyBuiltin_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 38 · prototype

```
PyObject * _PyBuiltin_Init(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897455"></a>

## _PySys_Create

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 39 · prototype

```
PyStatus _PySys_Create(PyThreadState * tstate,PyObject ** sysmod_p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897456"></a>

## _PySys_ReadPreinitWarnOptions

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 42 · prototype

```
PyStatus _PySys_ReadPreinitWarnOptions(PyWideStringList * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897457"></a>

## _PySys_ReadPreinitXOptions

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 43 · prototype

```
PyStatus _PySys_ReadPreinitXOptions(PyConfig * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897458"></a>

## _PySys_UpdateConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 44 · prototype

```
int _PySys_UpdateConfig(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897459"></a>

## _PySys_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 45 · prototype

```
void _PySys_Fini(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897460"></a>

## _PyBuiltins_AddExceptions

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 46 · prototype

```
int _PyBuiltins_AddExceptions(PyObject * bltinmod)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897461"></a>

## _Py_HashRandomization_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 47 · prototype

```
PyStatus _Py_HashRandomization_Init(const PyConfig *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897462"></a>

## _PyImportZip_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 49 · prototype

```
PyStatus _PyImportZip_Init(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897463"></a>

## _PyGC_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 50 · prototype

```
PyStatus _PyGC_Init(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897464"></a>

## _PyAtExit_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 51 · prototype

```
PyStatus _PyAtExit_Init(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897465"></a>

## _Py_Deepfreeze_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 52 · prototype

```
int _Py_Deepfreeze_Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897466"></a>

## _PySignal_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 56 · prototype

```
int _PySignal_Init(int install_signal_handlers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897467"></a>

## _PySignal_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 57 · prototype

```
void _PySignal_Fini(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897468"></a>

## _PyImport_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 59 · prototype

```
void _PyImport_Fini(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897469"></a>

## _PyImport_Fini2

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 60 · prototype

```
void _PyImport_Fini2(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897470"></a>

## _PyGC_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 61 · prototype

```
void _PyGC_Fini(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897471"></a>

## _Py_HashRandomization_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 62 · prototype

```
void _Py_HashRandomization_Fini(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897472"></a>

## _PyFaulthandler_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 63 · prototype

```
void _PyFaulthandler_Fini(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897473"></a>

## _PyHash_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 64 · prototype

```
void _PyHash_Fini(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897474"></a>

## _PyTraceMalloc_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 65 · prototype

```
void _PyTraceMalloc_Fini(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897475"></a>

## _PyWarnings_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 66 · prototype

```
void _PyWarnings_Fini(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897476"></a>

## _PyAST_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 67 · prototype

```
void _PyAST_Fini(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897477"></a>

## _PyAtExit_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 68 · prototype

```
void _PyAtExit_Fini(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897478"></a>

## _PyThread_FiniType

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 69 · prototype

```
void _PyThread_FiniType(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897479"></a>

## _Py_Deepfreeze_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 70 · prototype

```
void _Py_Deepfreeze_Fini(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897480"></a>

## _PyArg_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 71 · prototype

```
void _PyArg_Fini(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897481"></a>

## _PyGILState_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 73 · prototype

```
PyStatus _PyGILState_Init(_PyRuntimeState * runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897482"></a>

## _PyGILState_SetTstate

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 74 · prototype

```
PyStatus _PyGILState_SetTstate(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897483"></a>

## _PyGILState_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 75 · prototype

```
void _PyGILState_Fini(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897484"></a>

## _PyGC_DumpShutdownStats

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 77 · prototype

```
void _PyGC_DumpShutdownStats(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897485"></a>

## _Py_PreInitializeFromPyArgv

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 79 · prototype

```
PyStatus _Py_PreInitializeFromPyArgv(const PyPreConfig * src_config,const struct _PyArgv * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897486"></a>

## _Py_PreInitializeFromConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 82 · prototype

```
PyStatus _Py_PreInitializeFromConfig(const PyConfig * config,const struct _PyArgv * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897487"></a>

## _Py_GetStdlibDir

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 86 · prototype

```
wchar_t * _Py_GetStdlibDir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897488"></a>

## _Py_HandleSystemExit

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 88 · prototype

```
int _Py_HandleSystemExit(int * exitcode_p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897489"></a>

## _PyErr_WriteUnraisableDefaultHook

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 90 · prototype

```
PyObject * _PyErr_WriteUnraisableDefaultHook(PyObject * unraisable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897490"></a>

## _PyErr_Print

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 92 · prototype

```
void _PyErr_Print(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897491"></a>

## _PyErr_Display

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 93 · prototype

```
void _PyErr_Display(PyObject * file,PyObject * exception,PyObject * value,PyObject * tb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897492"></a>

## _PyThreadState_DeleteCurrent

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 96 · prototype

```
void _PyThreadState_DeleteCurrent(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897493"></a>

## _PyAtExit_Call

Source/ThirdParty/Python3/Win64/include/internal/pycore_pylifecycle.h, строка 98 · prototype

```
void _PyAtExit_Call(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897494"></a>

## _Py_ADJUST_ERANGE1

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymath.h, строка 33 · function

```
void _Py_ADJUST_ERANGE1(double x)
```

AST · строки 33–43

```
35 Если (errno == 0)
36   Если (x == Py_HUGE_VAL || x == -Py_HUGE_VAL)
37     Записывает в errno значение ERANGE
40 Иначе
40   Если (errno == ERANGE && x == 0.0)
41     Записывает в errno значение 0
```

<a id="sym-1897495"></a>

## _Py_ADJUST_ERANGE2

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymath.h, строка 45 · function

```
void _Py_ADJUST_ERANGE2(double x,double y)
```

AST · строки 45–57

```
47 Если (x == Py_HUGE_VAL || x == -Py_HUGE_VAL || y == Py_HUGE_VAL || y == -Py_HUGE_VAL)
50   Если (errno == 0)
51     Записывает в errno значение ERANGE
54 Иначе
54   Если (errno == ERANGE)
55     Записывает в errno значение 0
```

<a id="sym-1897496"></a>

## _Py_get_387controlword

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymath.h, строка 109 · prototype

```
unsigned short _Py_get_387controlword(void)
```

Комментарий исходника

```
Functions defined in Python/pymath.c
```

<a id="sym-1897497"></a>

## _Py_set_387controlword

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymath.h, строка 110 · prototype

```
void _Py_set_387controlword(unsigned short)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897498"></a>

## _PyMem_SetDefaultAllocator

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymem.h, строка 17 · prototype

```
int _PyMem_SetDefaultAllocator(PyMemAllocatorDomain domain,PyMemAllocatorEx * old_alloc)
```

Комментарий исходника

```
Set the memory allocator of the specified domain to the default.
Save the old allocator into *old_alloc if it's non-NULL.
Return on success, or return -1 if the domain is unknown.
```

<a id="sym-1897499"></a>

## _PyMem_IsPtrFreed

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymem.h, строка 45 · function

```
int _PyMem_IsPtrFreed(const void * ptr)
```

AST · строки 45–61

```
47 Объявляет — uintptr_t value = (uintptr_t)ptr;
48 Ветка препроцессора — #if SIZEOF_VOID_P == 8
49   Возвращает (value == 0 || value == (uintptr_t)0xCDCDCDCDCDCDCDCD || value == (uintptr_t)0xDDDDDDDDDDDDDDDD || value == (uintptr_t)0xFDFDFDFDFDFDFDFD)
53   Ветка препроцессора — #elif SIZEOF_VOID_P == 4
54     Возвращает (value == 0 || value == (uintptr_t)0xCDCDCDCD || value == (uintptr_t)0xDDDDDDDD || value == (uintptr_t)0xFDFDFDFD)
58     Ветка препроцессора — #else
59       Операция — # error "unknown pointer size"
```

<a id="sym-1897500"></a>

## _PyMem_GetAllocatorName

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymem.h, строка 63 · prototype

```
int _PyMem_GetAllocatorName(const char * name,PyMemAllocatorName * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897501"></a>

## _PyMem_SetupAllocators

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymem.h, строка 70 · prototype

```
int _PyMem_SetupAllocators(PyMemAllocatorName allocator)
```

Комментарий исходника

```
Configure the Python memory allocators.
Pass PYMEM_ALLOCATOR_DEFAULT to use default allocators.
PYMEM_ALLOCATOR_NOT_SET does nothing.
```

<a id="sym-1897502"></a>

## _PyObject_VirtualAlloc

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymem.h, строка 99 · prototype

```
void * _PyObject_VirtualAlloc(size_t size)
```

Комментарий исходника

```
Allocate memory directly from the O/S virtual memory system,
where supported. Otherwise fallback on malloc
```

<a id="sym-1897503"></a>

## _PyObject_VirtualFree

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymem.h, строка 100 · prototype

```
void _PyObject_VirtualFree(void *,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897504"></a>

## _Py_GetAllocatedBlocks

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymem.h, строка 103 · prototype

```
Py_ssize_t _Py_GetAllocatedBlocks(void)
```

Комментарий исходника

```
This function returns the number of allocated memory blocks, regardless of size
```

<a id="sym-1897505"></a>

## _PyObject_DebugMallocStats

Source/ThirdParty/Python3/Win64/include/internal/pycore_pymem.h, строка 108 · prototype

```
int _PyObject_DebugMallocStats(FILE * out)
```

Комментарий исходника

```
Export the symbol for the 3rd party guppy3 project
```

<a id="sym-1897506"></a>

## _Py_IsMainThread

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 17 · function

```
int _Py_IsMainThread(void)
```

AST · строки 17–21

```
19 Объявляет — unsigned long thread = PyThread_get_thread_ident();
20 Возвращает (thread == _PyRuntime.main_thread)
```

<a id="sym-1897507"></a>

## _PyInterpreterState_Main

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 25 · function

```
PyInterpreterState * _PyInterpreterState_Main(void)
```

AST · строки 25–28

```
27 Возвращает _PyRuntime.interpreters.main
```

<a id="sym-1897508"></a>

## _Py_IsMainInterpreter

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 31 · function

```
int _Py_IsMainInterpreter(PyInterpreterState * interp)
```

AST · строки 31–34

```
33 Возвращает (interp == _PyInterpreterState_Main())
```

<a id="sym-1897509"></a>

## _Py_GetMainConfig

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 38 · function

```
const PyConfig * _Py_GetMainConfig(void)
```

AST · строки 38–45

```
40 Объявляет — PyInterpreterState *interp = _PyInterpreterState_Main();
41 Если (interp == NULL)
42   Возвращает NULL
44 Возвращает _PyInterpreterState_GetConfig(interp)
```

<a id="sym-1897510"></a>

## _Py_ThreadCanHandleSignals

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 50 · function

```
int _Py_ThreadCanHandleSignals(PyInterpreterState * interp)
```

AST · строки 50–53

```
52 Возвращает (_Py_IsMainThread() && _Py_IsMainInterpreter(interp))
```

<a id="sym-1897511"></a>

## _Py_ThreadCanHandlePendingCalls

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 58 · function

```
int _Py_ThreadCanHandlePendingCalls(void)
```

Возвращает результат _Py_IsMainThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает _Py_IsMainThread()
```

<a id="sym-1897512"></a>

## _PyThreadState_CheckConsistency

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 65 · prototype

```
int _PyThreadState_CheckConsistency(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897513"></a>

## _PyThreadState_MustExit

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 68 · prototype

```
int _PyThreadState_MustExit(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897514"></a>

## _PyRuntimeState_GetThreadState

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 74 · function

```
PyThreadState * _PyRuntimeState_GetThreadState(_PyRuntimeState * runtime)
```

AST · строки 74–77

```
76 Возвращает (PyThreadState*)_Py_atomic_load_relaxed(&runtime->gilstate.tstate_current)
```

<a id="sym-1897515"></a>

## _PyThreadState_GET

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 89 · function

```
PyThreadState * _PyThreadState_GET(void)
```

Возвращает результат _PyRuntimeState_GetThreadState с аргументами &_PyRuntime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает _PyRuntimeState_GetThreadState(&_PyRuntime)
```

<a id="sym-1897516"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 94 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897517"></a>

## _Py_EnsureFuncTstateNotNULL

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 97 · function

```
void _Py_EnsureFuncTstateNotNULL(const char * func,PyThreadState * tstate)
```

AST · строки 97–102

```
99 Если (tstate == NULL)
100   Вызывает _Py_FatalError_TstateNULL(func)
```

<a id="sym-1897518"></a>

## _PyInterpreterState_GET

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 117 · function

```
PyInterpreterState * _PyInterpreterState_GET(void)
```

AST · строки 117–123

```
118 Объявляет — PyThreadState *tstate = _PyThreadState_GET();
119 Ветка препроцессора — #ifdef Py_DEBUG
120   Вызывает _Py_EnsureTstateNotNULL(tstate)
122 Возвращает tstate->interp
```

<a id="sym-1897519"></a>

## _PyThreadState_SetCurrent

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 128 · prototype

```
void _PyThreadState_SetCurrent(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897520"></a>

## _PyThreadState_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 130 · prototype

```
void _PyThreadState_Init(PyThreadState * tstate)
```

Комментарий исходника

```
We keep this around exclusively for stable ABI compatibility.
```

<a id="sym-1897521"></a>

## _PyThreadState_DeleteExcept

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 132 · prototype

```
void _PyThreadState_DeleteExcept(_PyRuntimeState * runtime,PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897522"></a>

## _PyThreadState_UpdateTracingState

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 138 · function

```
void _PyThreadState_UpdateTracingState(PyThreadState * tstate)
```

AST · строки 138–144

```
140 Объявляет — bool use_tracing = (tstate->tracing == 0) && (tstate->c_tracefunc != NULL || tstate->c_profilefunc != NULL);
143 Записывает в tstate->cframe->use_tracing значение (use_tracing ? 255 : 0)
```

<a id="sym-1897523"></a>

## _PyThreadState_Swap

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 149 · prototype

```
PyThreadState * _PyThreadState_Swap(struct _gilstate_runtime_state * gilstate,PyThreadState * newts)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897524"></a>

## _PyInterpreterState_Enable

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 153 · prototype

```
PyStatus _PyInterpreterState_Enable(_PyRuntimeState * runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897525"></a>

## _PyInterpreterState_DeleteExceptMain

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 156 · prototype

```
PyStatus _PyInterpreterState_DeleteExceptMain(_PyRuntimeState * runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897526"></a>

## _PyGILState_Reinit

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 157 · prototype

```
PyStatus _PyGILState_Reinit(_PyRuntimeState * runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897527"></a>

## _PySignal_AfterFork

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 158 · prototype

```
void _PySignal_AfterFork(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897528"></a>

## _PyState_AddModule

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 162 · prototype

```
int _PyState_AddModule(PyThreadState * tstate,PyObject * module,PyModuleDef * def)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897529"></a>

## _PyOS_InterruptOccurred

Source/ThirdParty/Python3/Win64/include/internal/pycore_pystate.h, строка 168 · prototype

```
int _PyOS_InterruptOccurred(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897530"></a>

## _PyRuntimeState_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_runtime.h, строка 154 · prototype

```
PyStatus _PyRuntimeState_Init(_PyRuntimeState * runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897531"></a>

## _PyRuntimeState_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_runtime.h, строка 155 · prototype

```
void _PyRuntimeState_Fini(_PyRuntimeState * runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897532"></a>

## _PyRuntimeState_ReInitThreads

Source/ThirdParty/Python3/Win64/include/internal/pycore_runtime.h, строка 158 · prototype

```
PyStatus _PyRuntimeState_ReInitThreads(_PyRuntimeState * runtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897533"></a>

## _PyRuntime_Initialize

Source/ThirdParty/Python3/Win64/include/internal/pycore_runtime.h, строка 163 · prototype

```
PyStatus _PyRuntime_Initialize(void)
```

Комментарий исходника

```
Initialize _PyRuntimeState.
Return NULL on success, or return an error message on failure.
```

<a id="sym-1897534"></a>

## _PyRuntime_Finalize

Source/ThirdParty/Python3/Win64/include/internal/pycore_runtime.h, строка 165 · prototype

```
void _PyRuntime_Finalize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897535"></a>

## _PyRuntimeState_GetFinalizing

Source/ThirdParty/Python3/Win64/include/internal/pycore_runtime.h, строка 169 · function

```
PyThreadState * _PyRuntimeState_GetFinalizing(_PyRuntimeState * runtime)
```

AST · строки 169–171

```
170 Возвращает (PyThreadState*)_Py_atomic_load_relaxed(&runtime->_finalizing)
```

<a id="sym-1897536"></a>

## _PyRuntimeState_SetFinalizing

Source/ThirdParty/Python3/Win64/include/internal/pycore_runtime.h, строка 174 · function

```
void _PyRuntimeState_SetFinalizing(_PyRuntimeState * runtime,PyThreadState * tstate)
```

AST · строки 174–176

```
175 Вызывает _Py_atomic_store_relaxed(&runtime->_finalizing, (uintptr_t)tstate)
```

<a id="sym-1897537"></a>

## _PySlice_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_sliceobject.h, строка 14 · prototype

```
void _PySlice_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897538"></a>

## _Py_strhex

Source/ThirdParty/Python3/Win64/include/internal/pycore_strhex.h, строка 12 · prototype

```
PyObject * _Py_strhex(const char * argbuf,const Py_ssize_t arglen)
```

Комментарий исходника

```
Returns a str() containing the hex representation of argbuf.
```

<a id="sym-1897539"></a>

## _Py_strhex_bytes

Source/ThirdParty/Python3/Win64/include/internal/pycore_strhex.h, строка 17 · prototype

```
PyObject * _Py_strhex_bytes(const char * argbuf,const Py_ssize_t arglen)
```

Комментарий исходника

```
Returns a bytes() containing the ASCII hex representation of argbuf.
```

<a id="sym-1897540"></a>

## _Py_strhex_with_sep

Source/ThirdParty/Python3/Win64/include/internal/pycore_strhex.h, строка 22 · prototype

```
PyObject * _Py_strhex_with_sep(const char * argbuf,const Py_ssize_t arglen,PyObject * sep,const int bytes_per_group)
```

Комментарий исходника

```
These variants include support for a separator between every N bytes:
```

<a id="sym-1897541"></a>

## _Py_strhex_bytes_with_sep

Source/ThirdParty/Python3/Win64/include/internal/pycore_strhex.h, строка 27 · prototype

```
PyObject * _Py_strhex_bytes_with_sep(const char * argbuf,const Py_ssize_t arglen,PyObject * sep,const int bytes_per_group)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897542"></a>

## _PyStructSequence_NewType

Source/ThirdParty/Python3/Win64/include/internal/pycore_structseq.h, строка 14 · prototype

```
PyTypeObject * _PyStructSequence_NewType(PyStructSequence_Desc * desc,unsigned long tp_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897543"></a>

## _PyStructSequence_InitType

Source/ThirdParty/Python3/Win64/include/internal/pycore_structseq.h, строка 18 · prototype

```
int _PyStructSequence_InitType(PyTypeObject * type,PyStructSequence_Desc * desc,unsigned long tp_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897544"></a>

## _PyStructSequence_FiniType

Source/ThirdParty/Python3/Win64/include/internal/pycore_structseq.h, строка 23 · prototype

```
void _PyStructSequence_FiniType(PyTypeObject * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897545"></a>

## _PyST_GetSymbol

Source/ThirdParty/Python3/Win64/include/internal/pycore_symtable.h, строка 82 · prototype

```
long _PyST_GetSymbol(PySTEntryObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897546"></a>

## _PyST_GetScope

Source/ThirdParty/Python3/Win64/include/internal/pycore_symtable.h, строка 83 · prototype

```
int _PyST_GetScope(PySTEntryObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897547"></a>

## _PySymtable_Build

Source/ThirdParty/Python3/Win64/include/internal/pycore_symtable.h, строка 85 · prototype

```
struct:symtable * _PySymtable_Build(struct _mod * mod,PyObject * filename,PyFutureFeatures * future)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897548"></a>

## PySymtable_Lookup

Source/ThirdParty/Python3/Win64/include/internal/pycore_symtable.h, строка 89 · prototype

```
PySTEntryObject * PySymtable_Lookup(struct symtable *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897549"></a>

## _PySymtable_Free

Source/ThirdParty/Python3/Win64/include/internal/pycore_symtable.h, строка 91 · prototype

```
void _PySymtable_Free(struct symtable *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897550"></a>

## _Py_SymtableStringObjectFlags

Source/ThirdParty/Python3/Win64/include/internal/pycore_symtable.h, строка 125 · prototype

```
struct:symtable * _Py_SymtableStringObjectFlags(const char * str,PyObject * filename,int start,PyCompilerFlags * flags)
```

Комментарий исходника

```
Used by symtablemodule.c
```

<a id="sym-1897551"></a>

## _PySys_Audit

Source/ThirdParty/Python3/Win64/include/internal/pycore_sysmodule.h, строка 11 · prototype

```
int _PySys_Audit(PyThreadState * tstate,const char * event,const char * argFormat,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897552"></a>

## _PySys_ClearAuditHooks

Source/ThirdParty/Python3/Win64/include/internal/pycore_sysmodule.h, строка 19 · prototype

```
void _PySys_ClearAuditHooks(PyThreadState * tstate)
```

Комментарий исходника

```
We want minimal exposure of this function, so use extern rather than
PyAPI_FUNC() to not export the symbol.
```

<a id="sym-1897553"></a>

## _PySys_SetAttr

Source/ThirdParty/Python3/Win64/include/internal/pycore_sysmodule.h, строка 21 · prototype

```
int _PySys_SetAttr(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897554"></a>

## _Py_DumpTraceback

Source/ThirdParty/Python3/Win64/include/internal/pycore_traceback.h, строка 28 · prototype

```
void _Py_DumpTraceback(int fd,PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897555"></a>

## _Py_DumpTracebackThreads

Source/ThirdParty/Python3/Win64/include/internal/pycore_traceback.h, строка 55 · prototype

```
const char * _Py_DumpTracebackThreads(int fd,PyInterpreterState * interp,PyThreadState * current_tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897556"></a>

## _Py_DumpASCII

Source/ThirdParty/Python3/Win64/include/internal/pycore_traceback.h, строка 67 · prototype

```
void _Py_DumpASCII(int fd,PyObject * text)
```

Комментарий исходника

```
Write a Unicode object into the file descriptor fd. Encode the string to
ASCII using the backslashreplace error handler.

Do nothing if text is not a Unicode object. The function accepts Unicode
string which is not ready (PyUnicode_WCHAR_KIND).

This function is signal safe.
```

<a id="sym-1897557"></a>

## _Py_DumpDecimal

Source/ThirdParty/Python3/Win64/include/internal/pycore_traceback.h, строка 72 · prototype

```
void _Py_DumpDecimal(int fd,size_t value)
```

Комментарий исходника

```
Format an integer as decimal into the file descriptor fd.

This function is signal safe.
```

<a id="sym-1897558"></a>

## _Py_DumpHexadecimal

Source/ThirdParty/Python3/Win64/include/internal/pycore_traceback.h, строка 78 · prototype

```
void _Py_DumpHexadecimal(int fd,uintptr_t value,Py_ssize_t width)
```

Комментарий исходника

```
Format an integer as hexadecimal with width digits into fd file descriptor.
The function is signal safe.
```

<a id="sym-1897559"></a>

## _PyTraceBack_FromFrame

Source/ThirdParty/Python3/Win64/include/internal/pycore_traceback.h, строка 83 · prototype

```
PyObject * _PyTraceBack_FromFrame(PyObject * tb_next,PyFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897560"></a>

## _PyTraceBack_Print_Indented

Source/ThirdParty/Python3/Win64/include/internal/pycore_traceback.h, строка 92 · prototype

```
int _PyTraceBack_Print_Indented(PyObject * tb,int indent,const char * margin,const char * header_margin,const char * header,PyObject * f)
```

Комментарий исходника

```
Write the traceback tb to file f. Prefix each line with
indent spaces followed by the margin (if it is not NULL).
```

<a id="sym-1897561"></a>

## _Py_WriteIndentedMargin

Source/ThirdParty/Python3/Win64/include/internal/pycore_traceback.h, строка 95 · prototype

```
int _Py_WriteIndentedMargin(int,const char *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897562"></a>

## _Py_WriteIndent

Source/ThirdParty/Python3/Win64/include/internal/pycore_traceback.h, строка 96 · prototype

```
int _Py_WriteIndent(int,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897563"></a>

## _PyTuple_InitGlobalObjects

Source/ThirdParty/Python3/Win64/include/internal/pycore_tuple.h, строка 16 · prototype

```
PyStatus _PyTuple_InitGlobalObjects(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897564"></a>

## _PyTuple_InitTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_tuple.h, строка 17 · prototype

```
PyStatus _PyTuple_InitTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897565"></a>

## _PyTuple_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_tuple.h, строка 18 · prototype

```
void _PyTuple_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897566"></a>

## _PyTuple_FromArray

Source/ThirdParty/Python3/Win64/include/internal/pycore_tuple.h, строка 67 · prototype

```
PyObject * _PyTuple_FromArray(PyObject * const *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897567"></a>

## _PyTuple_FromArraySteal

Source/ThirdParty/Python3/Win64/include/internal/pycore_tuple.h, строка 68 · prototype

```
PyObject * _PyTuple_FromArraySteal(PyObject * const *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897568"></a>

## _PyTypes_InitState

Source/ThirdParty/Python3/Win64/include/internal/pycore_typeobject.h, строка 14 · prototype

```
PyStatus _PyTypes_InitState(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897569"></a>

## _PyTypes_InitTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_typeobject.h, строка 15 · prototype

```
PyStatus _PyTypes_InitTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897570"></a>

## _PyTypes_FiniTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_typeobject.h, строка 16 · prototype

```
void _PyTypes_FiniTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897571"></a>

## _PyTypes_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_typeobject.h, строка 17 · prototype

```
void _PyTypes_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897572"></a>

## _PyTypes_InitSlotDefs

Source/ThirdParty/Python3/Win64/include/internal/pycore_typeobject.h, строка 42 · prototype

```
PyStatus _PyTypes_InitSlotDefs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897573"></a>

## _PyStaticType_Dealloc

Source/ThirdParty/Python3/Win64/include/internal/pycore_typeobject.h, строка 44 · prototype

```
void _PyStaticType_Dealloc(PyTypeObject * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897574"></a>

## _PyUnicode_ExactDealloc

Source/ThirdParty/Python3/Win64/include/internal/pycore_unicodeobject.h, строка 13 · prototype

```
void _PyUnicode_ExactDealloc(PyObject * op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897575"></a>

## _PyUnicode_InitState

Source/ThirdParty/Python3/Win64/include/internal/pycore_unicodeobject.h, строка 17 · prototype

```
void _PyUnicode_InitState(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897576"></a>

## _PyUnicode_InitGlobalObjects

Source/ThirdParty/Python3/Win64/include/internal/pycore_unicodeobject.h, строка 18 · prototype

```
PyStatus _PyUnicode_InitGlobalObjects(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897577"></a>

## _PyUnicode_InitTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_unicodeobject.h, строка 19 · prototype

```
PyStatus _PyUnicode_InitTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897578"></a>

## _PyUnicode_Fini

Source/ThirdParty/Python3/Win64/include/internal/pycore_unicodeobject.h, строка 20 · prototype

```
void _PyUnicode_Fini(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897579"></a>

## _PyUnicode_FiniTypes

Source/ThirdParty/Python3/Win64/include/internal/pycore_unicodeobject.h, строка 21 · prototype

```
void _PyUnicode_FiniTypes(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897580"></a>

## _PyStaticUnicode_Dealloc

Source/ThirdParty/Python3/Win64/include/internal/pycore_unicodeobject.h, строка 22 · prototype

```
void _PyStaticUnicode_Dealloc(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897581"></a>

## _PyUnicode_ClearInterned

Source/ThirdParty/Python3/Win64/include/internal/pycore_unicodeobject.h, строка 56 · prototype

```
void _PyUnicode_ClearInterned(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897582"></a>

## _Py_union_type_or

Source/ThirdParty/Python3/Win64/include/internal/pycore_unionobject.h, строка 13 · prototype

```
PyObject * _Py_union_type_or(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897583"></a>

## _Py_subs_parameters

Source/ThirdParty/Python3/Win64/include/internal/pycore_unionobject.h, строка 16 · prototype

```
PyObject * _Py_subs_parameters(PyObject *,PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897584"></a>

## _Py_make_parameters

Source/ThirdParty/Python3/Win64/include/internal/pycore_unionobject.h, строка 17 · prototype

```
PyObject * _Py_make_parameters(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897585"></a>

## _Py_union_args

Source/ThirdParty/Python3/Win64/include/internal/pycore_unionobject.h, строка 18 · prototype

```
PyObject * _Py_union_args(PyObject * self)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897586"></a>

## _PyWarnings_InitState

Source/ThirdParty/Python3/Win64/include/internal/pycore_warnings.h, строка 20 · prototype

```
int _PyWarnings_InitState(PyInterpreterState * interp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897587"></a>

## _PyWarnings_Init

Source/ThirdParty/Python3/Win64/include/internal/pycore_warnings.h, строка 22 · prototype

```
PyObject * _PyWarnings_Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897588"></a>

## _PyErr_WarnUnawaitedCoroutine

Source/ThirdParty/Python3/Win64/include/internal/pycore_warnings.h, строка 24 · prototype

```
void _PyErr_WarnUnawaitedCoroutine(PyObject * coro)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897589"></a>

## PyOS_InterruptOccurred

Source/ThirdParty/Python3/Win64/include/intrcheck.h, строка 7 · prototype

```
int PyOS_InterruptOccurred(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897590"></a>

## PyOS_BeforeFork

Source/ThirdParty/Python3/Win64/include/intrcheck.h, строка 10 · prototype

```
void PyOS_BeforeFork(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897591"></a>

## PyOS_AfterFork_Parent

Source/ThirdParty/Python3/Win64/include/intrcheck.h, строка 11 · prototype

```
void PyOS_AfterFork_Parent(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897592"></a>

## PyOS_AfterFork_Child

Source/ThirdParty/Python3/Win64/include/intrcheck.h, строка 12 · prototype

```
void PyOS_AfterFork_Child(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897593"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/intrcheck.h, строка 16 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
Deprecated, please use PyOS_AfterFork_Child() instead
```

<a id="sym-1897594"></a>

## _PyOS_IsMainThread

Source/ThirdParty/Python3/Win64/include/intrcheck.h, строка 19 · prototype

```
int _PyOS_IsMainThread(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897595"></a>

## _PyOS_SigintEvent

Source/ThirdParty/Python3/Win64/include/intrcheck.h, строка 23 · prototype

```
void * _PyOS_SigintEvent(void)
```

Комментарий исходника

```
windows.h is not included by Python.h so use void* instead of HANDLE
```

<a id="sym-1897596"></a>

## PySeqIter_New

Source/ThirdParty/Python3/Win64/include/iterobject.h, строка 16 · prototype

```
PyObject * PySeqIter_New(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897597"></a>

## PyCallIter_New

Source/ThirdParty/Python3/Win64/include/iterobject.h, строка 21 · prototype

```
PyObject * PyCallIter_New(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897598"></a>

## PyList_New

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 28 · prototype

```
PyObject * PyList_New(Py_ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897599"></a>

## PyList_Size

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 29 · prototype

```
Py_ssize_t PyList_Size(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897600"></a>

## PyList_GetItem

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 31 · prototype

```
PyObject * PyList_GetItem(PyObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897601"></a>

## PyList_SetItem

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 32 · prototype

```
int PyList_SetItem(PyObject *,Py_ssize_t,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897602"></a>

## PyList_Insert

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 33 · prototype

```
int PyList_Insert(PyObject *,Py_ssize_t,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897603"></a>

## PyList_Append

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 34 · prototype

```
int PyList_Append(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897604"></a>

## PyList_GetSlice

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 36 · prototype

```
PyObject * PyList_GetSlice(PyObject *,Py_ssize_t,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897605"></a>

## PyList_SetSlice

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 37 · prototype

```
int PyList_SetSlice(PyObject *,Py_ssize_t,Py_ssize_t,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897606"></a>

## PyList_Sort

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 39 · prototype

```
int PyList_Sort(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897607"></a>

## PyList_Reverse

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 40 · prototype

```
int PyList_Reverse(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897608"></a>

## PyList_AsTuple

Source/ThirdParty/Python3/Win64/include/listobject.h, строка 41 · prototype

```
PyObject * PyList_AsTuple(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897609"></a>

## PyLong_FromLong

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 16 · prototype

```
PyObject * PyLong_FromLong(long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897610"></a>

## PyLong_FromUnsignedLong

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 17 · prototype

```
PyObject * PyLong_FromUnsignedLong(unsigned long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897611"></a>

## PyLong_FromSize_t

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 18 · prototype

```
PyObject * PyLong_FromSize_t(size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897612"></a>

## PyLong_FromSsize_t

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 19 · prototype

```
PyObject * PyLong_FromSsize_t(Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897613"></a>

## PyLong_FromDouble

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 20 · prototype

```
PyObject * PyLong_FromDouble(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897614"></a>

## PyLong_AsLong

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 21 · prototype

```
long PyLong_AsLong(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897615"></a>

## PyLong_AsLongAndOverflow

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 22 · prototype

```
long PyLong_AsLongAndOverflow(PyObject *,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897616"></a>

## PyLong_AsSsize_t

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 23 · prototype

```
Py_ssize_t PyLong_AsSsize_t(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897617"></a>

## PyLong_AsSize_t

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 24 · prototype

```
size_t PyLong_AsSize_t(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897618"></a>

## PyLong_AsUnsignedLong

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 25 · prototype

```
unsigned long PyLong_AsUnsignedLong(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897619"></a>

## PyLong_AsUnsignedLongMask

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 26 · prototype

```
unsigned long PyLong_AsUnsignedLongMask(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897620"></a>

## PyLong_GetInfo

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 27 · prototype

```
PyObject * PyLong_GetInfo(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897621"></a>

## PyLong_AsDouble

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 63 · prototype

```
double PyLong_AsDouble(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897622"></a>

## PyLong_FromVoidPtr

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 64 · prototype

```
PyObject * PyLong_FromVoidPtr(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897623"></a>

## PyLong_AsVoidPtr

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 65 · prototype

```
void * PyLong_AsVoidPtr(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897624"></a>

## PyLong_FromLongLong

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 67 · prototype

```
PyObject * PyLong_FromLongLong(long long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897625"></a>

## PyLong_FromUnsignedLongLong

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 68 · prototype

```
PyObject * PyLong_FromUnsignedLongLong(unsigned long long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897626"></a>

## PyLong_AsLongLong

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 69 · prototype

```
long long PyLong_AsLongLong(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897627"></a>

## PyLong_AsUnsignedLongLong

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 70 · prototype

```
unsigned long long PyLong_AsUnsignedLongLong(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897628"></a>

## PyLong_AsUnsignedLongLongMask

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 71 · prototype

```
unsigned long long PyLong_AsUnsignedLongLongMask(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897629"></a>

## PyLong_AsLongLongAndOverflow

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 72 · prototype

```
long long PyLong_AsLongLongAndOverflow(PyObject *,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897630"></a>

## PyLong_FromString

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 74 · prototype

```
PyObject * PyLong_FromString(const char *,char **,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897631"></a>

## PyOS_strtoul

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 79 · prototype

```
unsigned long PyOS_strtoul(const char *,char **,int)
```

Комментарий исходника

```
These aren't really part of the int object, but they're handy. The
functions are in Python/mystrtoul.c.
```

<a id="sym-1897632"></a>

## PyOS_strtol

Source/ThirdParty/Python3/Win64/include/longobject.h, строка 80 · prototype

```
long PyOS_strtol(const char *,char **,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897633"></a>

## PyMarshal_ReadObjectFromString

Source/ThirdParty/Python3/Win64/include/marshal.h, строка 12 · prototype

```
PyObject * PyMarshal_ReadObjectFromString(const char *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897634"></a>

## PyMarshal_WriteObjectToString

Source/ThirdParty/Python3/Win64/include/marshal.h, строка 14 · prototype

```
PyObject * PyMarshal_WriteObjectToString(PyObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897635"></a>

## PyMarshal_ReadLongFromFile

Source/ThirdParty/Python3/Win64/include/marshal.h, строка 18 · prototype

```
long PyMarshal_ReadLongFromFile(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897636"></a>

## PyMarshal_ReadShortFromFile

Source/ThirdParty/Python3/Win64/include/marshal.h, строка 19 · prototype

```
int PyMarshal_ReadShortFromFile(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897637"></a>

## PyMarshal_ReadObjectFromFile

Source/ThirdParty/Python3/Win64/include/marshal.h, строка 20 · prototype

```
PyObject * PyMarshal_ReadObjectFromFile(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897638"></a>

## PyMarshal_ReadLastObjectFromFile

Source/ThirdParty/Python3/Win64/include/marshal.h, строка 21 · prototype

```
PyObject * PyMarshal_ReadLastObjectFromFile(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897639"></a>

## PyMarshal_WriteLongToFile

Source/ThirdParty/Python3/Win64/include/marshal.h, строка 23 · prototype

```
void PyMarshal_WriteLongToFile(long,FILE *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897640"></a>

## PyMarshal_WriteObjectToFile

Source/ThirdParty/Python3/Win64/include/marshal.h, строка 24 · prototype

```
void PyMarshal_WriteObjectToFile(PyObject *,FILE *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897641"></a>

## PyMemoryView_FromObject

Source/ThirdParty/Python3/Win64/include/memoryobject.h, строка 23 · prototype

```
PyObject * PyMemoryView_FromObject(PyObject * base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897642"></a>

## PyMemoryView_FromMemory

Source/ThirdParty/Python3/Win64/include/memoryobject.h, строка 25 · prototype

```
PyObject * PyMemoryView_FromMemory(char * mem,Py_ssize_t size,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897643"></a>

## PyMemoryView_FromBuffer

Source/ThirdParty/Python3/Win64/include/memoryobject.h, строка 29 · prototype

```
PyObject * PyMemoryView_FromBuffer(const Py_buffer * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897644"></a>

## PyMemoryView_GetContiguous

Source/ThirdParty/Python3/Win64/include/memoryobject.h, строка 31 · prototype

```
PyObject * PyMemoryView_GetContiguous(PyObject * base,int buffertype,char order)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897645"></a>

## PyCFunction_GetFunction

Source/ThirdParty/Python3/Win64/include/methodobject.h, строка 48 · prototype

```
PyCFunction PyCFunction_GetFunction(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897646"></a>

## PyCFunction_GetSelf

Source/ThirdParty/Python3/Win64/include/methodobject.h, строка 49 · prototype

```
PyObject * PyCFunction_GetSelf(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897647"></a>

## PyCFunction_GetFlags

Source/ThirdParty/Python3/Win64/include/methodobject.h, строка 50 · prototype

```
int PyCFunction_GetFlags(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897648"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/methodobject.h, строка 52 · prototype

```
PyAPI_FUNC(PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897649"></a>

## PyCFunction_New

Source/ThirdParty/Python3/Win64/include/methodobject.h, строка 65 · prototype

```
PyObject * PyCFunction_New(PyMethodDef *,PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1686)

Комментарий исходника

```
PyCFunction_New is declared as a function for stable ABI (declaration is
needed for e.g. GCC with -fvisibility=hidden), but redefined as a macro
that calls PyCFunction_NewEx.
```

<a id="sym-1897650"></a>

## PyCFunction_NewEx

Source/ThirdParty/Python3/Win64/include/methodobject.h, строка 69 · prototype

```
PyObject * PyCFunction_NewEx(PyMethodDef *,PyObject *,PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1687)

Комментарий исходника

```
PyCFunction_NewEx is similar: on 3.9+, this calls PyCMethod_New.
```

<a id="sym-1897651"></a>

## PyCMethod_New

Source/ThirdParty/Python3/Win64/include/methodobject.h, строка 74 · prototype

```
PyObject * PyCMethod_New(PyMethodDef *,PyObject *,PyObject *,PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897652"></a>

## PyArg_Parse

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 26 · prototype

```
int PyArg_Parse(PyObject *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897653"></a>

## PyArg_ParseTuple

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 27 · prototype

```
int PyArg_ParseTuple(PyObject *,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897654"></a>

## PyArg_ParseTupleAndKeywords

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 28 · prototype

```
int PyArg_ParseTupleAndKeywords(PyObject *,PyObject *,const char *,char **,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897655"></a>

## PyArg_VaParse

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 30 · prototype

```
int PyArg_VaParse(PyObject *,const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897656"></a>

## PyArg_VaParseTupleAndKeywords

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 31 · prototype

```
int PyArg_VaParseTupleAndKeywords(PyObject *,PyObject *,const char *,char **,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897657"></a>

## PyArg_ValidateKeywordArguments

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 34 · prototype

```
int PyArg_ValidateKeywordArguments(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897658"></a>

## PyArg_UnpackTuple

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 35 · prototype

```
int PyArg_UnpackTuple(PyObject *,const char *,Py_ssize_t,Py_ssize_t,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897659"></a>

## Py_BuildValue

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 36 · prototype

```
PyObject * Py_BuildValue(const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897660"></a>

## _Py_BuildValue_SizeT

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 37 · prototype

```
PyObject * _Py_BuildValue_SizeT(const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897661"></a>

## Py_VaBuildValue

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 42 · prototype

```
PyObject * Py_VaBuildValue(const char *,va_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897662"></a>

## PyModule_AddObjectRef

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 48 · prototype

```
int PyModule_AddObjectRef(PyObject * mod,const char * name,PyObject * value)
```

Комментарий исходника

```
Add an attribute with name 'name' and value 'obj' to the module 'mod.
On success, return 0 on success.
On error, raise an exception and return -1.
```

<a id="sym-1897663"></a>

## PyModule_AddObject

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 53 · prototype

```
int PyModule_AddObject(PyObject * mod,const char *,PyObject * value)
```

Комментарий исходника

```
Similar to PyModule_AddObjectRef() but steal a reference to 'obj'
(Py_DECREF(obj)) on success (if it returns 0).
```

<a id="sym-1897664"></a>

## PyModule_AddIntConstant

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 55 · prototype

```
int PyModule_AddIntConstant(PyObject *,const char *,long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897665"></a>

## PyModule_AddStringConstant

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 56 · prototype

```
int PyModule_AddStringConstant(PyObject *,const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897666"></a>

## PyModule_AddType

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 60 · prototype

```
int PyModule_AddType(PyObject * module,PyTypeObject * type)
```

Комментарий исходника

```
New in 3.9
```

<a id="sym-1897667"></a>

## PyModule_SetDocString

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 68 · prototype

```
int PyModule_SetDocString(PyObject *,const char *)
```

Комментарий исходника

```
New in 3.5
```

<a id="sym-1897668"></a>

## PyModule_AddFunctions

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 69 · prototype

```
int PyModule_AddFunctions(PyObject *,PyMethodDef *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897669"></a>

## PyModule_ExecDef

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 70 · prototype

```
int PyModule_ExecDef(PyObject * module,PyModuleDef * def)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897670"></a>

## PyModule_Create2

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 135 · prototype

```
PyObject * PyModule_Create2(PyModuleDef *,int apiver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897671"></a>

## PyModule_FromDefAndSpec2

Source/ThirdParty/Python3/Win64/include/modsupport.h, строка 147 · prototype

```
PyObject * PyModule_FromDefAndSpec2(PyModuleDef * def,PyObject * spec,int module_api_version)
```

Комментарий исходника

```
New in 3.5
```

<a id="sym-1897672"></a>

## PyModule_NewObject

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 16 · prototype

```
PyObject * PyModule_NewObject(PyObject * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897673"></a>

## PyModule_New

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 20 · prototype

```
PyObject * PyModule_New(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897674"></a>

## PyModule_GetDict

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 23 · prototype

```
PyObject * PyModule_GetDict(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897675"></a>

## PyModule_GetNameObject

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 25 · prototype

```
PyObject * PyModule_GetNameObject(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897676"></a>

## PyModule_GetName

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 27 · prototype

```
const char * PyModule_GetName(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897677"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 28 · prototype

```
PyAPI_FUNC(const char *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897678"></a>

## PyModule_GetFilenameObject

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 29 · prototype

```
PyObject * PyModule_GetFilenameObject(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897679"></a>

## _PyModule_Clear

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 31 · prototype

```
void _PyModule_Clear(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897680"></a>

## _PyModule_ClearDict

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 32 · prototype

```
void _PyModule_ClearDict(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897681"></a>

## _PyModuleSpec_IsInitializing

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 33 · prototype

```
int _PyModuleSpec_IsInitializing(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897682"></a>

## PyModule_GetDef

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 35 · prototype

```
PyModuleDef * PyModule_GetDef(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897683"></a>

## PyModule_GetState

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 36 · prototype

```
void * PyModule_GetState(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897684"></a>

## PyModuleDef_Init

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 40 · prototype

```
PyObject * PyModuleDef_Init(PyModuleDef *)
```

Комментарий исходника

```
New in 3.5
```

<a id="sym-1897685"></a>

## _PyModule_IsExtension

Source/ThirdParty/Python3/Win64/include/moduleobject.h, строка 89 · prototype

```
int _PyModule_IsExtension(PyObject * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897686"></a>

## Py_Is

Source/ThirdParty/Python3/Win64/include/object.h, строка 119 · prototype

```
int Py_Is(PyObject * x,PyObject * y)
```

[Одноимённые определения макроса](macros.md#macro-1702)

Комментарий исходника

```
Test if the 'x' object is the 'y' object, the same as "x is y" in Python.
```

<a id="sym-1897687"></a>

## Py_REFCNT

Source/ThirdParty/Python3/Win64/include/object.h, строка 123 · function

```
Py_ssize_t Py_REFCNT(PyObject * ob)
```

AST · строки 123–125

```
124 Возвращает ob->ob_refcnt
```

<a id="sym-1897688"></a>

## Py_TYPE

Source/ThirdParty/Python3/Win64/include/object.h, строка 132 · function

```
PyTypeObject * Py_TYPE(PyObject * ob)
```

AST · строки 132–134

```
133 Возвращает ob->ob_type
```

<a id="sym-1897689"></a>

## Py_SIZE

Source/ThirdParty/Python3/Win64/include/object.h, строка 140 · function

```
Py_ssize_t Py_SIZE(PyObject * ob)
```

AST · строки 140–143

```
141 Объявляет — PyVarObject *var_ob = _PyVarObject_CAST(ob);
142 Возвращает var_ob->ob_size
```

<a id="sym-1897690"></a>

## Py_IS_TYPE

Source/ThirdParty/Python3/Win64/include/object.h, строка 149 · function

```
int Py_IS_TYPE(PyObject * ob,PyTypeObject * type)
```

AST · строки 149–151

```
150 Возвращает Py_TYPE(ob) == type
```

<a id="sym-1897691"></a>

## Py_SET_REFCNT

Source/ThirdParty/Python3/Win64/include/object.h, строка 157 · function

```
void Py_SET_REFCNT(PyObject * ob,Py_ssize_t refcnt)
```

Выполняет присваивание ob->ob_refcnt из refcnt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–159

```
158 Записывает в ob->ob_refcnt значение refcnt
```

<a id="sym-1897692"></a>

## Py_SET_TYPE

Source/ThirdParty/Python3/Win64/include/object.h, строка 165 · function

```
void Py_SET_TYPE(PyObject * ob,PyTypeObject * type)
```

Выполняет присваивание ob->ob_type из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–167

```
166 Записывает в ob->ob_type значение type
```

<a id="sym-1897693"></a>

## Py_SET_SIZE

Source/ThirdParty/Python3/Win64/include/object.h, строка 173 · function

```
void Py_SET_SIZE(PyVarObject * ob,Py_ssize_t size)
```

Выполняет присваивание ob->ob_size из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–175

```
174 Записывает в ob->ob_size значение size
```

<a id="sym-1897694"></a>

## PyType_FromSpec

Source/ThirdParty/Python3/Win64/include/object.h, строка 242 · prototype

```
PyObject * PyType_FromSpec(PyType_Spec *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897695"></a>

## PyType_FromSpecWithBases

Source/ThirdParty/Python3/Win64/include/object.h, строка 244 · prototype

```
PyObject * PyType_FromSpecWithBases(PyType_Spec *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897696"></a>

## PyType_GetSlot

Source/ThirdParty/Python3/Win64/include/object.h, строка 247 · prototype

```
void * PyType_GetSlot(PyTypeObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897697"></a>

## PyType_FromModuleAndSpec

Source/ThirdParty/Python3/Win64/include/object.h, строка 250 · prototype

```
PyObject * PyType_FromModuleAndSpec(PyObject *,PyType_Spec *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897698"></a>

## PyType_GetModule

Source/ThirdParty/Python3/Win64/include/object.h, строка 251 · prototype

```
PyObject * PyType_GetModule(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897699"></a>

## PyType_GetModuleState

Source/ThirdParty/Python3/Win64/include/object.h, строка 252 · prototype

```
void * PyType_GetModuleState(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897700"></a>

## PyType_GetName

Source/ThirdParty/Python3/Win64/include/object.h, строка 255 · prototype

```
PyObject * PyType_GetName(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897701"></a>

## PyType_GetQualName

Source/ThirdParty/Python3/Win64/include/object.h, строка 256 · prototype

```
PyObject * PyType_GetQualName(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897702"></a>

## PyType_IsSubtype

Source/ThirdParty/Python3/Win64/include/object.h, строка 260 · prototype

```
int PyType_IsSubtype(PyTypeObject *,PyTypeObject *)
```

Комментарий исходника

```
Generic type check
```

<a id="sym-1897703"></a>

## PyObject_TypeCheck

Source/ThirdParty/Python3/Win64/include/object.h, строка 262 · function

```
int PyObject_TypeCheck(PyObject * ob,PyTypeObject * type)
```

AST · строки 262–264

```
263 Возвращает Py_IS_TYPE(ob, type) || PyType_IsSubtype(Py_TYPE(ob), type)
```

<a id="sym-1897704"></a>

## PyType_GetFlags

Source/ThirdParty/Python3/Win64/include/object.h, строка 273 · prototype

```
unsigned long PyType_GetFlags(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897705"></a>

## PyType_Ready

Source/ThirdParty/Python3/Win64/include/object.h, строка 275 · prototype

```
int PyType_Ready(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897706"></a>

## PyType_GenericAlloc

Source/ThirdParty/Python3/Win64/include/object.h, строка 276 · prototype

```
PyObject * PyType_GenericAlloc(PyTypeObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897707"></a>

## PyType_GenericNew

Source/ThirdParty/Python3/Win64/include/object.h, строка 277 · prototype

```
PyObject * PyType_GenericNew(PyTypeObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897708"></a>

## PyType_ClearCache

Source/ThirdParty/Python3/Win64/include/object.h, строка 279 · prototype

```
unsigned int PyType_ClearCache(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897709"></a>

## PyType_Modified

Source/ThirdParty/Python3/Win64/include/object.h, строка 280 · prototype

```
void PyType_Modified(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897710"></a>

## PyObject_Repr

Source/ThirdParty/Python3/Win64/include/object.h, строка 283 · prototype

```
PyObject * PyObject_Repr(PyObject *)
```

Комментарий исходника

```
Generic operations on objects
```

<a id="sym-1897711"></a>

## PyObject_Str

Source/ThirdParty/Python3/Win64/include/object.h, строка 284 · prototype

```
PyObject * PyObject_Str(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897712"></a>

## PyObject_ASCII

Source/ThirdParty/Python3/Win64/include/object.h, строка 285 · prototype

```
PyObject * PyObject_ASCII(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897713"></a>

## PyObject_Bytes

Source/ThirdParty/Python3/Win64/include/object.h, строка 286 · prototype

```
PyObject * PyObject_Bytes(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897714"></a>

## PyObject_RichCompare

Source/ThirdParty/Python3/Win64/include/object.h, строка 287 · prototype

```
PyObject * PyObject_RichCompare(PyObject *,PyObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897715"></a>

## PyObject_RichCompareBool

Source/ThirdParty/Python3/Win64/include/object.h, строка 288 · prototype

```
int PyObject_RichCompareBool(PyObject *,PyObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897716"></a>

## PyObject_GetAttrString

Source/ThirdParty/Python3/Win64/include/object.h, строка 289 · prototype

```
PyObject * PyObject_GetAttrString(PyObject *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897717"></a>

## PyObject_SetAttrString

Source/ThirdParty/Python3/Win64/include/object.h, строка 290 · prototype

```
int PyObject_SetAttrString(PyObject *,const char *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897718"></a>

## PyObject_HasAttrString

Source/ThirdParty/Python3/Win64/include/object.h, строка 291 · prototype

```
int PyObject_HasAttrString(PyObject *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897719"></a>

## PyObject_GetAttr

Source/ThirdParty/Python3/Win64/include/object.h, строка 292 · prototype

```
PyObject * PyObject_GetAttr(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897720"></a>

## PyObject_SetAttr

Source/ThirdParty/Python3/Win64/include/object.h, строка 293 · prototype

```
int PyObject_SetAttr(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897721"></a>

## PyObject_HasAttr

Source/ThirdParty/Python3/Win64/include/object.h, строка 294 · prototype

```
int PyObject_HasAttr(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897722"></a>

## PyObject_SelfIter

Source/ThirdParty/Python3/Win64/include/object.h, строка 295 · prototype

```
PyObject * PyObject_SelfIter(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897723"></a>

## PyObject_GenericGetAttr

Source/ThirdParty/Python3/Win64/include/object.h, строка 296 · prototype

```
PyObject * PyObject_GenericGetAttr(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897724"></a>

## PyObject_GenericSetAttr

Source/ThirdParty/Python3/Win64/include/object.h, строка 297 · prototype

```
int PyObject_GenericSetAttr(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897725"></a>

## PyObject_GenericSetDict

Source/ThirdParty/Python3/Win64/include/object.h, строка 299 · prototype

```
int PyObject_GenericSetDict(PyObject *,PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897726"></a>

## PyObject_Hash

Source/ThirdParty/Python3/Win64/include/object.h, строка 301 · prototype

```
Py_hash_t PyObject_Hash(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897727"></a>

## PyObject_HashNotImplemented

Source/ThirdParty/Python3/Win64/include/object.h, строка 302 · prototype

```
Py_hash_t PyObject_HashNotImplemented(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897728"></a>

## PyObject_IsTrue

Source/ThirdParty/Python3/Win64/include/object.h, строка 303 · prototype

```
int PyObject_IsTrue(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897729"></a>

## PyObject_Not

Source/ThirdParty/Python3/Win64/include/object.h, строка 304 · prototype

```
int PyObject_Not(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897730"></a>

## PyCallable_Check

Source/ThirdParty/Python3/Win64/include/object.h, строка 305 · prototype

```
int PyCallable_Check(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897731"></a>

## PyObject_ClearWeakRefs

Source/ThirdParty/Python3/Win64/include/object.h, строка 306 · prototype

```
void PyObject_ClearWeakRefs(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897732"></a>

## PyObject_Dir

Source/ThirdParty/Python3/Win64/include/object.h, строка 313 · prototype

```
PyObject * PyObject_Dir(PyObject *)
```

Комментарий исходника

```
PyObject_Dir(obj) acts like Python builtins.dir(obj), returning a
list of strings.  PyObject_Dir(NULL) is like builtins.dir(),
returning the names of the current locals.  In this case, if there are
no current locals, NULL is returned, and PyErr_Occurred() is false.
```

<a id="sym-1897733"></a>

## _PyObject_GetState

Source/ThirdParty/Python3/Win64/include/object.h, строка 317 · prototype

```
PyObject * _PyObject_GetState(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897734"></a>

## Py_ReprEnter

Source/ThirdParty/Python3/Win64/include/object.h, строка 322 · prototype

```
int Py_ReprEnter(PyObject *)
```

Комментарий исходника

```
Helpers for printing recursive container types
```

<a id="sym-1897735"></a>

## Py_ReprLeave

Source/ThirdParty/Python3/Win64/include/object.h, строка 323 · prototype

```
void Py_ReprLeave(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897736"></a>

## _Py_NegativeRefcount

Source/ThirdParty/Python3/Win64/include/object.h, строка 473 · prototype

```
void _Py_NegativeRefcount(const char * filename,int lineno,PyObject * op)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 523](symbols-1898.md#sym-1897744)

<a id="sym-1897737"></a>

## _Py_Dealloc

Source/ThirdParty/Python3/Win64/include/object.h, строка 477 · prototype

```
void _Py_Dealloc(PyObject *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 527](symbols-1898.md#sym-1897744) · [строка 538](symbols-1898.md#sym-1897745)

<a id="sym-1897738"></a>

## Py_IncRef

Source/ThirdParty/Python3/Win64/include/object.h, строка 483 · prototype

```
void Py_IncRef(PyObject *)
```

Комментарий исходника

```
These are provided as conveniences to Python runtime embedders, so that
they can have object code that is not dependent on Python compilation flags.
```

<a id="sym-1897739"></a>

## Py_DecRef

Source/ThirdParty/Python3/Win64/include/object.h, строка 484 · prototype

```
void Py_DecRef(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897740"></a>

## _Py_IncRef

Source/ThirdParty/Python3/Win64/include/object.h, строка 488 · prototype

```
void _Py_IncRef(PyObject *)
```

Комментарий исходника

```
Similar to Py_IncRef() and Py_DecRef() but the argument must be non-NULL.
Private functions used by Py_INCREF() and Py_DECREF().
```

<a id="sym-1897741"></a>

## _Py_DecRef

Source/ThirdParty/Python3/Win64/include/object.h, строка 489 · prototype

```
void _Py_DecRef(PyObject *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 513](symbols-1898.md#sym-1897743)

<a id="sym-1897742"></a>

## Py_INCREF

Source/ThirdParty/Python3/Win64/include/object.h, строка 491 · function

```
void Py_INCREF(PyObject * op)
```

AST · строки 491–504

```
493 Ветка препроцессора — #if defined(Py_REF_DEBUG) && defined(Py_LIMITED_API) && Py_LIMITED_API+0 >= 0x030A0000
495   Вызывает _Py_IncRef(op)
496   Ветка препроцессора — #else
499     Ветка препроцессора — #ifdef Py_REF_DEBUG
500       Операция — _Py_RefTotal++
502     Операция — op->ob_refcnt++
```

<a id="sym-1897743"></a>

## Py_DECREF

Source/ThirdParty/Python3/Win64/include/object.h, строка 512 · function

```
void Py_DECREF(PyObject * op)
```

Передаёт управление _Py_DecRef с аргументами op. Сам вызов записан как отдельная инструкция.

AST · строки 512–514

```
513 Вызывает _Py_DecRef(op)
```

<a id="sym-1897744"></a>

## Py_DECREF

Source/ThirdParty/Python3/Win64/include/object.h, строка 518 · function

```
void Py_DECREF(const char * filename,int lineno,PyObject * op)
```

AST · строки 518–529

```
520 Операция — _Py_RefTotal--
521 Если (--op->ob_refcnt != 0)
522   Если (op->ob_refcnt < 0)
523     Вызывает _Py_NegativeRefcount(filename, lineno, op)
526 Иначе
527   Вызывает _Py_Dealloc(op)
```

<a id="sym-1897745"></a>

## Py_DECREF

Source/ThirdParty/Python3/Win64/include/object.h, строка 533 · function

```
void Py_DECREF(PyObject * op)
```

AST · строки 533–540

```
537 Если (--op->ob_refcnt == 0)
538   Вызывает _Py_Dealloc(op)
```

<a id="sym-1897746"></a>

## Py_XINCREF

Source/ThirdParty/Python3/Win64/include/object.h, строка 589 · function

```
void Py_XINCREF(PyObject * op)
```

AST · строки 589–594

```
591 Если (op != _Py_NULL)
592   Вызывает Py_INCREF(op)
```

<a id="sym-1897747"></a>

## Py_XDECREF

Source/ThirdParty/Python3/Win64/include/object.h, строка 599 · function

```
void Py_XDECREF(PyObject * op)
```

AST · строки 599–604

```
601 Если (op != _Py_NULL)
602   Вызывает Py_DECREF(op)
```

<a id="sym-1897748"></a>

## Py_NewRef

Source/ThirdParty/Python3/Win64/include/object.h, строка 611 · prototype

```
PyObject * Py_NewRef(PyObject * obj)
```

[Одноимённые определения макроса](macros.md#macro-1706)

Комментарий исходника

```
Create a new strong reference to an object:
increment the reference count of the object and return the object.
```

<a id="sym-1897749"></a>

## Py_XNewRef

Source/ThirdParty/Python3/Win64/include/object.h, строка 614 · prototype

```
PyObject * Py_XNewRef(PyObject * obj)
```

[Одноимённые определения макроса](macros.md#macro-1707)

Комментарий исходника

```
Similar to Py_NewRef(), but the object can be NULL.
```

<a id="sym-1897750"></a>

## _Py_NewRef

Source/ThirdParty/Python3/Win64/include/object.h, строка 616 · function

```
PyObject * _Py_NewRef(PyObject * obj)
```

AST · строки 616–620

```
618 Вызывает Py_INCREF(obj)
619 Возвращает obj
```

<a id="sym-1897751"></a>

## _Py_XNewRef

Source/ThirdParty/Python3/Win64/include/object.h, строка 622 · function

```
PyObject * _Py_XNewRef(PyObject * obj)
```

AST · строки 622–626

```
624 Вызывает Py_XINCREF(obj)
625 Возвращает obj
```

<a id="sym-1897752"></a>

## Py_IsNone

Source/ThirdParty/Python3/Win64/include/object.h, строка 650 · prototype

```
int Py_IsNone(PyObject * x)
```

[Одноимённые определения макроса](macros.md#macro-1704)

Комментарий исходника

```
Test if an object is the None singleton, the same as "x is None" in Python.
```

<a id="sym-1897753"></a>

## PyType_HasFeature

Source/ThirdParty/Python3/Win64/include/object.h, строка 763 · function

```
int PyType_HasFeature(PyTypeObject * type,unsigned long feature)
```

AST · строки 763–773

```
765 Объявляет — unsigned long flags;
766 Ветка препроцессора — #ifdef Py_LIMITED_API
768   Записывает в flags значение PyType_GetFlags(type)
769   Ветка препроцессора — #else
770     Записывает в flags значение type->tp_flags
772 Возвращает ((flags & feature) != 0)
```

<a id="sym-1897754"></a>

## PyType_Check

Source/ThirdParty/Python3/Win64/include/object.h, строка 777 · function

```
int PyType_Check(PyObject * op)
```

AST · строки 777–779

```
778 Возвращает PyType_FastSubclass(Py_TYPE(op), Py_TPFLAGS_TYPE_SUBCLASS)
```

<a id="sym-1897755"></a>

## PyType_CheckExact

Source/ThirdParty/Python3/Win64/include/object.h, строка 787 · function

```
int PyType_CheckExact(PyObject * op)
```

Возвращает результат Py_IS_TYPE с аргументами op, &PyType_Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–789

```
788 Возвращает Py_IS_TYPE(op, &PyType_Type)
```

<a id="sym-1897756"></a>

## PyObject_Malloc

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 97 · prototype

```
void * PyObject_Malloc(size_t size)
```

Комментарий исходника

```
Functions to call the same malloc/realloc/free as used by Python's
object allocator.  If WITH_PYMALLOC is enabled, these may differ from
the platform malloc/realloc/free.  The Python object allocator is
designed for fast, cache-conscious allocation of many "small" objects,
and with low hidden memory overhead.

PyObject_Malloc(0) returns a unique non-NULL pointer if possible.

PyObject_Realloc(NULL, n) acts like PyObject_Malloc(n).
PyObject_Realloc(p != NULL, 0) does not return  NULL, or free the memory
at p.

Returned pointers must be checked for NULL explicitly; no action is
performed on failure other than to return NULL (no warning it printed, no
exception is set, etc).

For allocating objects, use PyObject_{New, NewVar} instead whenever
possible.  The PyObject_{Malloc, Realloc, Free} family is exposed
so that you can exploit Python's small-block allocator for non-object
uses.  If you must use these routines to allocate object memory, make sure
the object gets initialized via PyObject_{Init, InitVar} after obtaining
the raw memory.
```

<a id="sym-1897757"></a>

## PyObject_Calloc

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 99 · prototype

```
void * PyObject_Calloc(size_t nelem,size_t elsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897758"></a>

## PyObject_Realloc

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 101 · prototype

```
void * PyObject_Realloc(void * ptr,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897759"></a>

## PyObject_Free

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 102 · prototype

```
void PyObject_Free(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897760"></a>

## PyObject_Init

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 121 · prototype

```
PyObject * PyObject_Init(PyObject *,PyTypeObject *)
```

Комментарий исходника

```
Functions
```

<a id="sym-1897761"></a>

## PyObject_InitVar

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 122 · prototype

```
PyVarObject * PyObject_InitVar(PyVarObject *,PyTypeObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897762"></a>

## _PyObject_New

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 131 · prototype

```
PyObject * _PyObject_New(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897763"></a>

## _PyObject_NewVar

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 132 · prototype

```
PyVarObject * _PyObject_NewVar(PyTypeObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897764"></a>

## PyGC_Collect

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 154 · prototype

```
Py_ssize_t PyGC_Collect(void)
```

Комментарий исходника

```
C equivalent of gc.collect().
```

<a id="sym-1897765"></a>

## PyGC_Enable

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 156 · prototype

```
int PyGC_Enable(void)
```

Комментарий исходника

```
C API for controlling the state of the garbage collector
```

<a id="sym-1897766"></a>

## PyGC_Disable

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 157 · prototype

```
int PyGC_Disable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897767"></a>

## PyGC_IsEnabled

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 158 · prototype

```
int PyGC_IsEnabled(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897768"></a>

## _PyObject_GC_Resize

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 163 · prototype

```
PyVarObject * _PyObject_GC_Resize(PyVarObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897769"></a>

## _PyObject_GC_New

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 169 · prototype

```
PyObject * _PyObject_GC_New(PyTypeObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897770"></a>

## _PyObject_GC_NewVar

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 170 · prototype

```
PyVarObject * _PyObject_GC_NewVar(PyTypeObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897771"></a>

## PyObject_GC_Track

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 175 · prototype

```
void PyObject_GC_Track(void *)
```

Комментарий исходника

```
Tell the GC to track this object.

See also private _PyObject_GC_TRACK() macro.
```

<a id="sym-1897772"></a>

## PyObject_GC_UnTrack

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 180 · prototype

```
void PyObject_GC_UnTrack(void *)
```

Комментарий исходника

```
Tell the GC to stop tracking this object.

See also private _PyObject_GC_UNTRACK() macro.
```

<a id="sym-1897773"></a>

## PyObject_GC_Del

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 182 · prototype

```
void PyObject_GC_Del(void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897774"></a>

## PyObject_GC_IsTracked

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 189 · prototype

```
int PyObject_GC_IsTracked(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897775"></a>

## PyObject_GC_IsFinalized

Source/ThirdParty/Python3/Win64/include/objimpl.h, строка 190 · prototype

```
int PyObject_GC_IsFinalized(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897776"></a>

## PyOS_FSPath

Source/ThirdParty/Python3/Win64/include/osmodule.h, строка 11 · prototype

```
PyObject * PyOS_FSPath(PyObject * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897777"></a>

## PyObject_CheckBuffer

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 36 · prototype

```
int PyObject_CheckBuffer(PyObject * obj)
```

Комментарий исходника

```
Return 1 if the getbuffer function is available, otherwise return 0.
```

<a id="sym-1897778"></a>

## PyObject_GetBuffer

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 43 · prototype

```
int PyObject_GetBuffer(PyObject * obj,Py_buffer * view,int flags)
```

Комментарий исходника

```
This is a C-API version of the getbuffer function call.  It checks
to make sure object has the required function pointer and issues the
call.

Returns -1 and raises an error on failure and returns 0 on success.
```

<a id="sym-1897779"></a>

## PyBuffer_GetPointer

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 48 · prototype

```
void * PyBuffer_GetPointer(const Py_buffer * view,const Py_ssize_t * indices)
```

Комментарий исходника

```
Get the memory area pointed to by the indices for the buffer given.
Note that view->ndim is the assumed size of indices.
```

<a id="sym-1897780"></a>

## PyBuffer_SizeFromFormat

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 52 · prototype

```
Py_ssize_t PyBuffer_SizeFromFormat(const char * format)
```

Комментарий исходника

```
Return the implied itemsize of the data-format area from a
struct-style description.
```

<a id="sym-1897781"></a>

## PyBuffer_ToContiguous

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 55 · prototype

```
int PyBuffer_ToContiguous(void * buf,const Py_buffer * view,Py_ssize_t len,char order)
```

Комментарий исходника

```
Implementation in memoryobject.c
```

<a id="sym-1897782"></a>

## PyBuffer_FromContiguous

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 58 · prototype

```
int PyBuffer_FromContiguous(const Py_buffer * view,const void * buf,Py_ssize_t len,char order)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897783"></a>

## PyObject_CopyData

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 74 · prototype

```
int PyObject_CopyData(PyObject * dest,PyObject * src)
```

Комментарий исходника

```
Copy len bytes of data from the contiguous chunk of memory
pointed to by buf into the buffer exported by obj.  Return
0 on success and return -1 and raise a PyBuffer_Error on
error (i.e. the object does not have a buffer interface or
it is not working).

If fort is 'F', then if the object is multi-dimensional,
then the data will be copied into the array in
Fortran-style (first dimension varies the fastest).  If
fort is 'C', then the data will be copied into the array
in C-style (last dimension varies the fastest).  If fort
is 'A', then it does not matter and the copy will be made
in whatever way is more efficient.
```

<a id="sym-1897784"></a>

## PyBuffer_IsContiguous

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 77 · prototype

```
int PyBuffer_IsContiguous(const Py_buffer * view,char fort)
```

Комментарий исходника

```
Copy the data from the src buffer to the buffer of destination.
```

<a id="sym-1897785"></a>

## PyBuffer_FillContiguousStrides

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 83 · prototype

```
void PyBuffer_FillContiguousStrides(int ndims,Py_ssize_t * shape,Py_ssize_t * strides,int itemsize,char fort)
```

Комментарий исходника

```
Fill the strides array with byte-strides of a contiguous
(Fortran-style if fort is 'F' or C-style otherwise)
array of the given shape with the given number of bytes
per element.
```

<a id="sym-1897786"></a>

## PyBuffer_FillInfo

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 94 · prototype

```
int PyBuffer_FillInfo(Py_buffer * view,PyObject * o,void * buf,Py_ssize_t len,int readonly,int flags)
```

Комментарий исходника

```
Fills in a buffer-info structure correctly for an exporter
that can only share a contiguous chunk of memory of
"unsigned bytes" of the given length.

Returns 0 on success and -1 (with raising an error) on error.
```

<a id="sym-1897787"></a>

## PyBuffer_Release

Source/ThirdParty/Python3/Win64/include/pybuffer.h, строка 99 · prototype

```
void PyBuffer_Release(Py_buffer * view)
```

Комментарий исходника

```
Releases a Py_buffer obtained from getbuffer ParseTuple's "s*".
```

<a id="sym-1897788"></a>

## PyCapsule_New

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 28 · prototype

```
PyObject * PyCapsule_New(void * pointer,const char * name,PyCapsule_Destructor destructor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897789"></a>

## PyCapsule_GetPointer

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 33 · prototype

```
void * PyCapsule_GetPointer(PyObject * capsule,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897790"></a>

## PyCapsule_GetDestructor

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 35 · prototype

```
PyCapsule_Destructor PyCapsule_GetDestructor(PyObject * capsule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897791"></a>

## PyCapsule_GetName

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 37 · prototype

```
const char * PyCapsule_GetName(PyObject * capsule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897792"></a>

## PyCapsule_GetContext

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 39 · prototype

```
void * PyCapsule_GetContext(PyObject * capsule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897793"></a>

## PyCapsule_IsValid

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 41 · prototype

```
int PyCapsule_IsValid(PyObject * capsule,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897794"></a>

## PyCapsule_SetPointer

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 43 · prototype

```
int PyCapsule_SetPointer(PyObject * capsule,void * pointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897795"></a>

## PyCapsule_SetDestructor

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 45 · prototype

```
int PyCapsule_SetDestructor(PyObject * capsule,PyCapsule_Destructor destructor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897796"></a>

## PyCapsule_SetName

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 47 · prototype

```
int PyCapsule_SetName(PyObject * capsule,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897797"></a>

## PyCapsule_SetContext

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 49 · prototype

```
int PyCapsule_SetContext(PyObject * capsule,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897798"></a>

## PyCapsule_Import

Source/ThirdParty/Python3/Win64/include/pycapsule.h, строка 51 · prototype

```
void * PyCapsule_Import(const char * name,int no_block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897799"></a>

## PyErr_SetNone

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 11 · prototype

```
void PyErr_SetNone(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897800"></a>

## PyErr_SetObject

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 12 · prototype

```
void PyErr_SetObject(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897801"></a>

## PyErr_SetString

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 13 · prototype

```
void PyErr_SetString(PyObject * exception,const char * string)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-1898.md#sym-1897037) · [строка 198](symbols-1898.md#sym-1897038) · [строка 281](symbols-1898.md#sym-1897040)

<a id="sym-1897802"></a>

## PyErr_Occurred

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 17 · prototype

```
PyObject * PyErr_Occurred(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897803"></a>

## PyErr_Clear

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 18 · prototype

```
void PyErr_Clear(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897804"></a>

## PyErr_Fetch

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 19 · prototype

```
void PyErr_Fetch(PyObject **,PyObject **,PyObject **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897805"></a>

## PyErr_Restore

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 20 · prototype

```
void PyErr_Restore(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897806"></a>

## PyErr_GetHandledException

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 22 · prototype

```
PyObject * PyErr_GetHandledException(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897807"></a>

## PyErr_SetHandledException

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 23 · prototype

```
void PyErr_SetHandledException(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897808"></a>

## PyErr_GetExcInfo

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 26 · prototype

```
void PyErr_GetExcInfo(PyObject **,PyObject **,PyObject **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897809"></a>

## PyErr_SetExcInfo

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 27 · prototype

```
void PyErr_SetExcInfo(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897810"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 35 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
Defined in Python/pylifecycle.c

The Py_FatalError() function is replaced with a macro which logs
automatically the name of the current function, unless the Py_LIMITED_API
macro is defined.
```

<a id="sym-1897811"></a>

## PyErr_GivenExceptionMatches

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 38 · prototype

```
int PyErr_GivenExceptionMatches(PyObject *,PyObject *)
```

Комментарий исходника

```
Error testing and normalization
```

<a id="sym-1897812"></a>

## PyErr_ExceptionMatches

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 39 · prototype

```
int PyErr_ExceptionMatches(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897813"></a>

## PyErr_NormalizeException

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 40 · prototype

```
void PyErr_NormalizeException(PyObject **,PyObject **,PyObject **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897814"></a>

## PyException_SetTraceback

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 43 · prototype

```
int PyException_SetTraceback(PyObject *,PyObject *)
```

Комментарий исходника

```
Traceback manipulation (PEP 3134)
```

<a id="sym-1897815"></a>

## PyException_GetTraceback

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 44 · prototype

```
PyObject * PyException_GetTraceback(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897816"></a>

## PyException_GetCause

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 47 · prototype

```
PyObject * PyException_GetCause(PyObject *)
```

Комментарий исходника

```
Cause manipulation (PEP 3134)
```

<a id="sym-1897817"></a>

## PyException_SetCause

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 48 · prototype

```
void PyException_SetCause(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897818"></a>

## PyException_GetContext

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 51 · prototype

```
PyObject * PyException_GetContext(PyObject *)
```

Комментарий исходника

```
Context manipulation (PEP 3134)
```

<a id="sym-1897819"></a>

## PyException_SetContext

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 52 · prototype

```
void PyException_SetContext(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897820"></a>

## PyExceptionClass_Name

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 63 · prototype

```
const char * PyExceptionClass_Name(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897821"></a>

## PyErr_BadArgument

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 162 · prototype

```
int PyErr_BadArgument(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897822"></a>

## PyErr_NoMemory

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 163 · prototype

```
PyObject * PyErr_NoMemory(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897823"></a>

## PyErr_SetFromErrno

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 164 · prototype

```
PyObject * PyErr_SetFromErrno(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897824"></a>

## PyErr_SetFromErrnoWithFilenameObject

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 165 · prototype

```
PyObject * PyErr_SetFromErrnoWithFilenameObject(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897825"></a>

## PyErr_SetFromErrnoWithFilenameObjects

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 168 · prototype

```
PyObject * PyErr_SetFromErrnoWithFilenameObjects(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897826"></a>

## PyErr_SetFromErrnoWithFilename

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 171 · prototype

```
PyObject * PyErr_SetFromErrnoWithFilename(PyObject * exc,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897827"></a>

## PyErr_Format

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 176 · prototype

```
PyObject * PyErr_Format(PyObject * exception,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897828"></a>

## PyErr_FormatV

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 182 · prototype

```
PyObject * PyErr_FormatV(PyObject * exception,const char * format,va_list vargs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897829"></a>

## PyErr_SetFromWindowsErrWithFilename

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 189 · prototype

```
PyObject * PyErr_SetFromWindowsErrWithFilename(int ierr,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897830"></a>

## PyErr_SetFromWindowsErr

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 193 · prototype

```
PyObject * PyErr_SetFromWindowsErr(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897831"></a>

## PyErr_SetExcFromWindowsErrWithFilenameObject

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 194 · prototype

```
PyObject * PyErr_SetExcFromWindowsErrWithFilenameObject(PyObject *,int,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897832"></a>

## PyErr_SetExcFromWindowsErrWithFilenameObjects

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 197 · prototype

```
PyObject * PyErr_SetExcFromWindowsErrWithFilenameObjects(PyObject *,int,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897833"></a>

## PyErr_SetExcFromWindowsErrWithFilename

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 200 · prototype

```
PyObject * PyErr_SetExcFromWindowsErrWithFilename(PyObject * exc,int ierr,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897834"></a>

## PyErr_SetExcFromWindowsErr

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 205 · prototype

```
PyObject * PyErr_SetExcFromWindowsErr(PyObject *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897835"></a>

## PyErr_SetImportErrorSubclass

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 209 · prototype

```
PyObject * PyErr_SetImportErrorSubclass(PyObject *,PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897836"></a>

## PyErr_SetImportError

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 213 · prototype

```
PyObject * PyErr_SetImportError(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897837"></a>

## PyErr_BadInternalCall

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 218 · prototype

```
void PyErr_BadInternalCall(void)
```

[Одноимённые определения макроса](macros.md#macro-1688)

Комментарий исходника

```
Export the old function so that the existing API remains available:
```

<a id="sym-1897838"></a>

## _PyErr_BadInternalCall

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 219 · prototype

```
void _PyErr_BadInternalCall(const char * filename,int lineno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897839"></a>

## PyErr_NewException

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 225 · prototype

```
PyObject * PyErr_NewException(const char * name,PyObject * base,PyObject * dict)
```

Комментарий исходника

```
Function to create a new exception
```

<a id="sym-1897840"></a>

## PyErr_NewExceptionWithDoc

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 227 · prototype

```
PyObject * PyErr_NewExceptionWithDoc(const char * name,const char * doc,PyObject * base,PyObject * dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897841"></a>

## PyErr_WriteUnraisable

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 229 · prototype

```
void PyErr_WriteUnraisable(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897842"></a>

## PyErr_CheckSignals

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 233 · prototype

```
int PyErr_CheckSignals(void)
```

Комментарий исходника

```
In signalmodule.c
```

<a id="sym-1897843"></a>

## PyErr_SetInterrupt

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 234 · prototype

```
void PyErr_SetInterrupt(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897844"></a>

## PyErr_SetInterruptEx

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 236 · prototype

```
int PyErr_SetInterruptEx(int signum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897845"></a>

## PyErr_SyntaxLocation

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 240 · prototype

```
void PyErr_SyntaxLocation(const char * filename,int lineno)
```

Комментарий исходника

```
Support for adding program text to SyntaxErrors
```

<a id="sym-1897846"></a>

## PyErr_SyntaxLocationEx

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 243 · prototype

```
void PyErr_SyntaxLocationEx(const char * filename,int lineno,int col_offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897847"></a>

## PyErr_ProgramText

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 247 · prototype

```
PyObject * PyErr_ProgramText(const char * filename,int lineno)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897848"></a>

## PyUnicodeDecodeError_Create

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 255 · prototype

```
PyObject * PyUnicodeDecodeError_Create(const char * encoding,const char * object,Py_ssize_t length,Py_ssize_t start,Py_ssize_t end,const char * reason)
```

Комментарий исходника

```
create a UnicodeDecodeError object
```

<a id="sym-1897849"></a>

## PyUnicodeEncodeError_GetEncoding

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 265 · prototype

```
PyObject * PyUnicodeEncodeError_GetEncoding(PyObject *)
```

Комментарий исходника

```
get the encoding attribute
```

<a id="sym-1897850"></a>

## PyUnicodeDecodeError_GetEncoding

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 266 · prototype

```
PyObject * PyUnicodeDecodeError_GetEncoding(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897851"></a>

## PyUnicodeEncodeError_GetObject

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 269 · prototype

```
PyObject * PyUnicodeEncodeError_GetObject(PyObject *)
```

Комментарий исходника

```
get the object attribute
```

<a id="sym-1897852"></a>

## PyUnicodeDecodeError_GetObject

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 270 · prototype

```
PyObject * PyUnicodeDecodeError_GetObject(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897853"></a>

## PyUnicodeTranslateError_GetObject

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 271 · prototype

```
PyObject * PyUnicodeTranslateError_GetObject(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897854"></a>

## PyUnicodeEncodeError_GetStart

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 275 · prototype

```
int PyUnicodeEncodeError_GetStart(PyObject *,Py_ssize_t *)
```

Комментарий исходника

```
get the value of the start attribute (the int * may not be NULL)
return 0 on success, -1 on failure
```

<a id="sym-1897855"></a>

## PyUnicodeDecodeError_GetStart

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 276 · prototype

```
int PyUnicodeDecodeError_GetStart(PyObject *,Py_ssize_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897856"></a>

## PyUnicodeTranslateError_GetStart

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 277 · prototype

```
int PyUnicodeTranslateError_GetStart(PyObject *,Py_ssize_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897857"></a>

## PyUnicodeEncodeError_SetStart

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 281 · prototype

```
int PyUnicodeEncodeError_SetStart(PyObject *,Py_ssize_t)
```

Комментарий исходника

```
assign a new value to the start attribute
return 0 on success, -1 on failure
```

<a id="sym-1897858"></a>

## PyUnicodeDecodeError_SetStart

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 282 · prototype

```
int PyUnicodeDecodeError_SetStart(PyObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897859"></a>

## PyUnicodeTranslateError_SetStart

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 283 · prototype

```
int PyUnicodeTranslateError_SetStart(PyObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897860"></a>

## PyUnicodeEncodeError_GetEnd

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 287 · prototype

```
int PyUnicodeEncodeError_GetEnd(PyObject *,Py_ssize_t *)
```

Комментарий исходника

```
get the value of the end attribute (the int *may not be NULL)
return 0 on success, -1 on failure
```

<a id="sym-1897861"></a>

## PyUnicodeDecodeError_GetEnd

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 288 · prototype

```
int PyUnicodeDecodeError_GetEnd(PyObject *,Py_ssize_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897862"></a>

## PyUnicodeTranslateError_GetEnd

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 289 · prototype

```
int PyUnicodeTranslateError_GetEnd(PyObject *,Py_ssize_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897863"></a>

## PyUnicodeEncodeError_SetEnd

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 293 · prototype

```
int PyUnicodeEncodeError_SetEnd(PyObject *,Py_ssize_t)
```

Комментарий исходника

```
assign a new value to the end attribute
return 0 on success, -1 on failure
```

<a id="sym-1897864"></a>

## PyUnicodeDecodeError_SetEnd

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 294 · prototype

```
int PyUnicodeDecodeError_SetEnd(PyObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897865"></a>

## PyUnicodeTranslateError_SetEnd

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 295 · prototype

```
int PyUnicodeTranslateError_SetEnd(PyObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897866"></a>

## PyUnicodeEncodeError_GetReason

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 298 · prototype

```
PyObject * PyUnicodeEncodeError_GetReason(PyObject *)
```

Комментарий исходника

```
get the value of the reason attribute
```

<a id="sym-1897867"></a>

## PyUnicodeDecodeError_GetReason

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 299 · prototype

```
PyObject * PyUnicodeDecodeError_GetReason(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897868"></a>

## PyUnicodeTranslateError_GetReason

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 300 · prototype

```
PyObject * PyUnicodeTranslateError_GetReason(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897869"></a>

## PyUnicodeEncodeError_SetReason

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 304 · prototype

```
int PyUnicodeEncodeError_SetReason(PyObject * exc,const char * reason)
```

Комментарий исходника

```
assign a new value to the reason attribute
return 0 on success, -1 on failure
```

<a id="sym-1897870"></a>

## PyUnicodeDecodeError_SetReason

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 308 · prototype

```
int PyUnicodeDecodeError_SetReason(PyObject * exc,const char * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897871"></a>

## PyUnicodeTranslateError_SetReason

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 312 · prototype

```
int PyUnicodeTranslateError_SetReason(PyObject * exc,const char * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897872"></a>

## PyOS_snprintf

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 317 · prototype

```
int PyOS_snprintf(char * str,size_t size,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897873"></a>

## PyOS_vsnprintf

Source/ThirdParty/Python3/Win64/include/pyerrors.h, строка 319 · prototype

```
int PyOS_vsnprintf(char * str,size_t size,const char * format,va_list va)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897874"></a>

## PyFrame_GetLineNumber

Source/ThirdParty/Python3/Win64/include/pyframe.h, строка 13 · prototype

```
int PyFrame_GetLineNumber(PyFrameObject *)
```

Комментарий исходника

```
Return the line of code the frame is currently executing.
```

<a id="sym-1897875"></a>

## PyFrame_GetCode

Source/ThirdParty/Python3/Win64/include/pyframe.h, строка 15 · prototype

```
PyCodeObject * PyFrame_GetCode(PyFrameObject * frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897876"></a>

## _Py_HashDouble

Source/ThirdParty/Python3/Win64/include/pyhash.h, строка 10 · prototype

```
Py_hash_t _Py_HashDouble(PyObject *,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897877"></a>

## _Py_HashPointer

Source/ThirdParty/Python3/Win64/include/pyhash.h, строка 11 · prototype

```
Py_hash_t _Py_HashPointer(const void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897878"></a>

## _Py_HashPointerRaw

Source/ThirdParty/Python3/Win64/include/pyhash.h, строка 13 · prototype

```
Py_hash_t _Py_HashPointerRaw(const void *)
```

Комментарий исходника

```
Similar to _Py_HashPointer(), but don't replace -1 with -2
```

<a id="sym-1897879"></a>

## _Py_HashBytes

Source/ThirdParty/Python3/Win64/include/pyhash.h, строка 14 · prototype

```
Py_hash_t _Py_HashBytes(const void *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897880"></a>

## PyHash_GetFuncDef

Source/ThirdParty/Python3/Win64/include/pyhash.h, строка 93 · prototype

```
PyHash_FuncDef * PyHash_GetFuncDef(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897881"></a>

## Py_Initialize

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 12 · prototype

```
void Py_Initialize(void)
```

Комментарий исходника

```
Initialization and finalization
```

<a id="sym-1897882"></a>

## Py_InitializeEx

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 13 · prototype

```
void Py_InitializeEx(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897883"></a>

## Py_Finalize

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 14 · prototype

```
void Py_Finalize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897884"></a>

## Py_FinalizeEx

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 16 · prototype

```
int Py_FinalizeEx(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897885"></a>

## Py_IsInitialized

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 18 · prototype

```
int Py_IsInitialized(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897886"></a>

## Py_NewInterpreter

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 21 · prototype

```
PyThreadState * Py_NewInterpreter(void)
```

Комментарий исходника

```
Subinterpreter support
```

<a id="sym-1897887"></a>

## Py_EndInterpreter

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 22 · prototype

```
void Py_EndInterpreter(PyThreadState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897888"></a>

## Py_AtExit

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 28 · prototype

```
int Py_AtExit(void (* func)(void))
```

Комментарий исходника

```
Py_PyAtExit is for the atexit module, Py_AtExit is for low-level
exit functions.
```

<a id="sym-1897889"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 30 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897890"></a>

## Py_Main

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 33 · prototype

```
int Py_Main(int argc,wchar_t ** argv)
```

Комментарий исходника

```
Bootstrap __main__ (defined in Modules/main.c)
```

<a id="sym-1897891"></a>

## Py_BytesMain

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 34 · prototype

```
int Py_BytesMain(int argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897892"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 37 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
In pathconfig.c
```

<a id="sym-1897893"></a>

## Py_GetProgramName

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 38 · prototype

```
wchar_t * Py_GetProgramName(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897894"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 40 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897895"></a>

## Py_GetPythonHome

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 41 · prototype

```
wchar_t * Py_GetPythonHome(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897896"></a>

## Py_GetProgramFullPath

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 43 · prototype

```
wchar_t * Py_GetProgramFullPath(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897897"></a>

## Py_GetPrefix

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 45 · prototype

```
wchar_t * Py_GetPrefix(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897898"></a>

## Py_GetExecPrefix

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 46 · prototype

```
wchar_t * Py_GetExecPrefix(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897899"></a>

## Py_GetPath

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 47 · prototype

```
wchar_t * Py_GetPath(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897900"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 48 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897901"></a>

## _Py_CheckPython3

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 50 · prototype

```
int _Py_CheckPython3(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897902"></a>

## Py_GetVersion

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 54 · prototype

```
const char * Py_GetVersion(void)
```

Комментарий исходника

```
In their own files
```

<a id="sym-1897903"></a>

## Py_GetPlatform

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 55 · prototype

```
const char * Py_GetPlatform(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897904"></a>

## Py_GetCopyright

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 56 · prototype

```
const char * Py_GetCopyright(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897905"></a>

## Py_GetCompiler

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 57 · prototype

```
const char * Py_GetCompiler(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897906"></a>

## Py_GetBuildInfo

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 58 · prototype

```
const char * Py_GetBuildInfo(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897907"></a>

## PyOS_getsig

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 62 · prototype

```
PyOS_sighandler_t PyOS_getsig(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897908"></a>

## PyOS_setsig

Source/ThirdParty/Python3/Win64/include/pylifecycle.h, строка 63 · prototype

```
PyOS_sighandler_t PyOS_setsig(int,PyOS_sighandler_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897909"></a>

## PyMem_Malloc

Source/ThirdParty/Python3/Win64/include/pymem.h, строка 52 · prototype

```
void * PyMem_Malloc(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897910"></a>

## PyMem_Calloc

Source/ThirdParty/Python3/Win64/include/pymem.h, строка 53 · prototype

```
void * PyMem_Calloc(size_t nelem,size_t elsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897911"></a>

## PyMem_Realloc

Source/ThirdParty/Python3/Win64/include/pymem.h, строка 54 · prototype

```
void * PyMem_Realloc(void * ptr,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897912"></a>

## PyMem_Free

Source/ThirdParty/Python3/Win64/include/pymem.h, строка 55 · prototype

```
void PyMem_Free(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897913"></a>

## _getpty

Source/ThirdParty/Python3/Win64/include/pyport.h, строка 444 · prototype

```
char * _getpty(int *,int,mode_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897914"></a>

## PyInterpreterState_New

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 14 · prototype

```
PyInterpreterState * PyInterpreterState_New(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897915"></a>

## PyInterpreterState_Clear

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 15 · prototype

```
void PyInterpreterState_Clear(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897916"></a>

## PyInterpreterState_Delete

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 16 · prototype

```
void PyInterpreterState_Delete(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897917"></a>

## PyInterpreterState_Get

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 26 · prototype

```
PyInterpreterState * PyInterpreterState_Get(void)
```

Комментарий исходника

```
Get the current interpreter state.

Issue a fatal error if there no current Python thread state or no current
interpreter. It cannot return NULL.

The caller must hold the GIL.
```

<a id="sym-1897918"></a>

## PyInterpreterState_GetDict

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 31 · prototype

```
PyObject * PyInterpreterState_GetDict(PyInterpreterState *)
```

Комментарий исходника

```
New in 3.8
```

<a id="sym-1897919"></a>

## PyInterpreterState_GetID

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 36 · prototype

```
int64_t PyInterpreterState_GetID(PyInterpreterState *)
```

Комментарий исходника

```
New in 3.7
```

<a id="sym-1897920"></a>

## PyState_AddModule

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 43 · prototype

```
int PyState_AddModule(PyObject *,PyModuleDef *)
```

Комментарий исходника

```
New in 3.3
```

<a id="sym-1897921"></a>

## PyState_RemoveModule

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 44 · prototype

```
int PyState_RemoveModule(PyModuleDef *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897922"></a>

## PyState_FindModule

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 46 · prototype

```
PyObject * PyState_FindModule(PyModuleDef *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897923"></a>

## PyThreadState_New

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 48 · prototype

```
PyThreadState * PyThreadState_New(PyInterpreterState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897924"></a>

## PyThreadState_Clear

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 49 · prototype

```
void PyThreadState_Clear(PyThreadState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897925"></a>

## PyThreadState_Delete

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 50 · prototype

```
void PyThreadState_Delete(PyThreadState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897926"></a>

## PyThreadState_Get

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 60 · prototype

```
PyThreadState * PyThreadState_Get(void)
```

Комментарий исходника

```
Get the current thread state.

When the current thread state is NULL, this issues a fatal error (so that
the caller needn't check for NULL).

The caller must hold the GIL.

See also _PyThreadState_UncheckedGet() and _PyThreadState_GET().
```

<a id="sym-1897927"></a>

## PyThreadState_Swap

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 65 · prototype

```
PyThreadState * PyThreadState_Swap(PyThreadState *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897928"></a>

## PyThreadState_GetDict

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 66 · prototype

```
PyObject * PyThreadState_GetDict(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897929"></a>

## PyThreadState_SetAsyncExc

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 67 · prototype

```
int PyThreadState_SetAsyncExc(unsigned long,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897930"></a>

## PyThreadState_GetInterpreter

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 71 · prototype

```
PyInterpreterState * PyThreadState_GetInterpreter(PyThreadState * tstate)
```

Комментарий исходника

```
New in 3.9
```

<a id="sym-1897931"></a>

## PyThreadState_GetFrame

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 72 · prototype

```
PyFrameObject * PyThreadState_GetFrame(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897932"></a>

## PyThreadState_GetID

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 73 · prototype

```
uint64_t PyThreadState_GetID(PyThreadState * tstate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897933"></a>

## PyGILState_Ensure

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 102 · prototype

```
PyGILState_STATE PyGILState_Ensure(void)
```

Комментарий исходника

```
Ensure that the current thread is ready to call the Python
C API, regardless of the current state of Python, or of its
thread lock.  This may be called as many times as desired
by a thread so long as each call is matched with a call to
PyGILState_Release().  In general, other thread-state APIs may
be used between _Ensure() and _Release() calls, so long as the
thread-state is restored to its previous state before the Release().
For example, normal use of the Py_BEGIN_ALLOW_THREADS/
Py_END_ALLOW_THREADS macros are acceptable.

The return value is an opaque "handle" to the thread state when
PyGILState_Ensure() was called, and must be passed to
PyGILState_Release() to ensure Python is left in the same state. Even
though recursive calls are allowed, these handles can *not* be shared -
each unique call to PyGILState_Ensure must save the handle for its
call to PyGILState_Release.

When the function returns, the current thread will hold the GIL.

Failure is a fatal error.
```

<a id="sym-1897934"></a>

## PyGILState_Release

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 112 · prototype

```
void PyGILState_Release(PyGILState_STATE)
```

Комментарий исходника

```
Release any resources previously acquired.  After this call, Python's
state will be the same as it was prior to the corresponding
PyGILState_Ensure() call (but generally this state will be unknown to
the caller, hence the use of the GILState API.)

Every call to PyGILState_Ensure must be matched by a call to
PyGILState_Release on the same thread.
```

<a id="sym-1897935"></a>

## PyGILState_GetThisThreadState

Source/ThirdParty/Python3/Win64/include/pystate.h, строка 120 · prototype

```
PyThreadState * PyGILState_GetThisThreadState(void)
```

Комментарий исходника

```
Helper/diagnostic function - get the current thread state for
this thread.  May return NULL if no GILState API has been used
on the current thread.  Note that the main thread always has such a
thread-state, even if no auto-thread-state call has been made
on the main thread.
```

<a id="sym-1897936"></a>

## PyOS_mystrnicmp

Source/ThirdParty/Python3/Win64/include/pystrcmp.h, строка 8 · prototype

```
int PyOS_mystrnicmp(const char *,const char *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897937"></a>

## PyOS_mystricmp

Source/ThirdParty/Python3/Win64/include/pystrcmp.h, строка 9 · prototype

```
int PyOS_mystricmp(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897938"></a>

## PyOS_string_to_double

Source/ThirdParty/Python3/Win64/include/pystrtod.h, строка 9 · prototype

```
double PyOS_string_to_double(const char * str,char ** endptr,PyObject * overflow_exception)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897939"></a>

## PyOS_double_to_string

Source/ThirdParty/Python3/Win64/include/pystrtod.h, строка 15 · prototype

```
char * PyOS_double_to_string(double val,char format_code,int precision,int flags,int * type)
```

Комментарий исходника

```
The caller is responsible for calling PyMem_Free to free the buffer
that's is returned.
```

<a id="sym-1897940"></a>

## _Py_string_to_number_with_underscores

Source/ThirdParty/Python3/Win64/include/pystrtod.h, строка 22 · prototype

```
PyObject * _Py_string_to_number_with_underscores(const char * str,Py_ssize_t len,const char * what,PyObject * obj,void * arg,PyObject * (* innerfunc)(const char *,Py_ssize_t,void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1897941"></a>

## _Py_parse_inf_or_nan

Source/ThirdParty/Python3/Win64/include/pystrtod.h, строка 26 · prototype

```
double _Py_parse_inf_or_nan(const char * p,char ** endptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897942"></a>

## Py_CompileString

Source/ThirdParty/Python3/Win64/include/pythonrun.h, строка 10 · prototype

```
PyObject * Py_CompileString(const char *,const char *,int)
```

[Одноимённые определения макроса](macros.md#macro-1701)

<a id="sym-1897943"></a>

## PyErr_Print

Source/ThirdParty/Python3/Win64/include/pythonrun.h, строка 12 · prototype

```
void PyErr_Print(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897944"></a>

## PyErr_PrintEx

Source/ThirdParty/Python3/Win64/include/pythonrun.h, строка 13 · prototype

```
void PyErr_PrintEx(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897945"></a>

## PyErr_Display

Source/ThirdParty/Python3/Win64/include/pythonrun.h, строка 14 · prototype

```
void PyErr_Display(PyObject *,PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897946"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/pythonrun.h, строка 18 · prototype

```
PyAPI_DATA(int)
```

[Одноимённые определения макроса](macros.md#macro-1684)

Комментарий исходника

```
Stuff with no proper home (yet)
```

<a id="sym-1897947"></a>

## PyOS_CheckStack

Source/ThirdParty/Python3/Win64/include/pythonrun.h, строка 33 · prototype

```
int PyOS_CheckStack(void)
```

Комментарий исходника

```
Check that we aren't overflowing our stack
```

<a id="sym-1897948"></a>

## PyThread_init_thread

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 18 · prototype

```
void PyThread_init_thread(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897949"></a>

## PyThread_start_new_thread

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 19 · prototype

```
unsigned long PyThread_start_new_thread(void (*)(void *),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897950"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 20 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897951"></a>

## PyThread_get_thread_ident

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 21 · prototype

```
unsigned long PyThread_get_thread_ident(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897952"></a>

## PyThread_get_thread_native_id

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 25 · prototype

```
unsigned long PyThread_get_thread_native_id(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897953"></a>

## PyThread_allocate_lock

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 28 · prototype

```
PyThread_type_lock PyThread_allocate_lock(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897954"></a>

## PyThread_free_lock

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 29 · prototype

```
void PyThread_free_lock(PyThread_type_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897955"></a>

## PyThread_acquire_lock

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 30 · prototype

```
int PyThread_acquire_lock(PyThread_type_lock,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897956"></a>

## PyThread_acquire_lock_timed

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 75 · prototype

```
PyLockStatus PyThread_acquire_lock_timed(PyThread_type_lock,PY_TIMEOUT_T microseconds,int intr_flag)
```

Комментарий исходника

```
If microseconds == 0, the call is non-blocking: it returns immediately
even when the lock can't be acquired.
If microseconds > 0, the call waits up to the specified duration.
If microseconds < 0, the call waits until success (or abnormal failure)

microseconds must be less than PY_TIMEOUT_MAX. Behaviour otherwise is
undefined.

If intr_flag is true and the acquire is interrupted by a signal, then the
call will return PY_LOCK_INTR.  The caller may reattempt to acquire the
lock.
```

<a id="sym-1897957"></a>

## PyThread_release_lock

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 79 · prototype

```
void PyThread_release_lock(PyThread_type_lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897958"></a>

## PyThread_get_stacksize

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 81 · prototype

```
size_t PyThread_get_stacksize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897959"></a>

## PyThread_set_stacksize

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 82 · prototype

```
int PyThread_set_stacksize(size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897960"></a>

## PyThread_GetInfo

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 85 · prototype

```
PyObject * PyThread_GetInfo(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897961"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 96 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
Thread Local Storage (TLS) API
TLS API is DEPRECATED.  Use Thread Specific Storage (TSS) API.

The existing TLS API has used int to represent TLS keys across all
platforms, but it is not POSIX-compliant.  Therefore, the new TSS API uses
opaque data type to represent TSS keys to be compatible (see PEP 539).
```

<a id="sym-1897962"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 97 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897963"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 98 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897964"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 100 · prototype

```
PyAPI_FUNC(void *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897965"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 101 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897966"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 104 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
Cleanup after a fork
```

<a id="sym-1897967"></a>

## PyThread_tss_alloc

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 113 · prototype

```
Py_tss_t * PyThread_tss_alloc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897968"></a>

## PyThread_tss_free

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 114 · prototype

```
void PyThread_tss_free(Py_tss_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897969"></a>

## PyThread_tss_is_created

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 117 · prototype

```
int PyThread_tss_is_created(Py_tss_t * key)
```

Комментарий исходника

```
The parameter key must not be NULL.
```

<a id="sym-1897970"></a>

## PyThread_tss_create

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 118 · prototype

```
int PyThread_tss_create(Py_tss_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897971"></a>

## PyThread_tss_delete

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 119 · prototype

```
void PyThread_tss_delete(Py_tss_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897972"></a>

## PyThread_tss_set

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 120 · prototype

```
int PyThread_tss_set(Py_tss_t * key,void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897973"></a>

## PyThread_tss_get

Source/ThirdParty/Python3/Win64/include/pythread.h, строка 121 · prototype

```
void * PyThread_tss_get(Py_tss_t * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897974"></a>

## PySet_New

Source/ThirdParty/Python3/Win64/include/setobject.h, строка 13 · prototype

```
PyObject * PySet_New(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897975"></a>

## PyFrozenSet_New

Source/ThirdParty/Python3/Win64/include/setobject.h, строка 14 · prototype

```
PyObject * PyFrozenSet_New(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897976"></a>

## PySet_Add

Source/ThirdParty/Python3/Win64/include/setobject.h, строка 16 · prototype

```
int PySet_Add(PyObject * set,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897977"></a>

## PySet_Clear

Source/ThirdParty/Python3/Win64/include/setobject.h, строка 17 · prototype

```
int PySet_Clear(PyObject * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897978"></a>

## PySet_Contains

Source/ThirdParty/Python3/Win64/include/setobject.h, строка 18 · prototype

```
int PySet_Contains(PyObject * anyset,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897979"></a>

## PySet_Discard

Source/ThirdParty/Python3/Win64/include/setobject.h, строка 19 · prototype

```
int PySet_Discard(PyObject * set,PyObject * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897980"></a>

## PySet_Pop

Source/ThirdParty/Python3/Win64/include/setobject.h, строка 20 · prototype

```
PyObject * PySet_Pop(PyObject * set)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897981"></a>

## PySet_Size

Source/ThirdParty/Python3/Win64/include/setobject.h, строка 21 · prototype

```
Py_ssize_t PySet_Size(PyObject * anyset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897982"></a>

## PySlice_New

Source/ThirdParty/Python3/Win64/include/sliceobject.h, строка 33 · prototype

```
PyObject * PySlice_New(PyObject * start,PyObject * stop,PyObject * step)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897983"></a>

## _PySlice_FromIndices

Source/ThirdParty/Python3/Win64/include/sliceobject.h, строка 36 · prototype

```
PyObject * _PySlice_FromIndices(Py_ssize_t start,Py_ssize_t stop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897984"></a>

## _PySlice_GetLongIndices

Source/ThirdParty/Python3/Win64/include/sliceobject.h, строка 37 · prototype

```
int _PySlice_GetLongIndices(PySliceObject * self,PyObject * length,PyObject ** start_ptr,PyObject ** stop_ptr,PyObject ** step_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897985"></a>

## PySlice_GetIndices

Source/ThirdParty/Python3/Win64/include/sliceobject.h, строка 41 · prototype

```
int PySlice_GetIndices(PyObject * r,Py_ssize_t length,Py_ssize_t * start,Py_ssize_t * stop,Py_ssize_t * step)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897986"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/sliceobject.h, строка 44 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1897987"></a>

## PySlice_Unpack

Source/ThirdParty/Python3/Win64/include/sliceobject.h, строка 55 · prototype

```
int PySlice_Unpack(PyObject * slice,Py_ssize_t * start,Py_ssize_t * stop,Py_ssize_t * step)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897988"></a>

## PySlice_AdjustIndices

Source/ThirdParty/Python3/Win64/include/sliceobject.h, строка 57 · prototype

```
Py_ssize_t PySlice_AdjustIndices(Py_ssize_t length,Py_ssize_t * start,Py_ssize_t * stop,Py_ssize_t step)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897989"></a>

## PyMember_GetOne

Source/ThirdParty/Python3/Win64/include/structmember.h, строка 68 · prototype

```
PyObject * PyMember_GetOne(const char *,PyMemberDef *)
```

Комментарий исходника

```
Current API, use this
```

<a id="sym-1897990"></a>

## PyMember_SetOne

Source/ThirdParty/Python3/Win64/include/structmember.h, строка 69 · prototype

```
int PyMember_SetOne(char *,PyMemberDef *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897991"></a>

## PyStructSequence_InitType

Source/ThirdParty/Python3/Win64/include/structseq.h, строка 25 · prototype

```
void PyStructSequence_InitType(PyTypeObject * type,PyStructSequence_Desc * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897992"></a>

## PyStructSequence_InitType2

Source/ThirdParty/Python3/Win64/include/structseq.h, строка 27 · prototype

```
int PyStructSequence_InitType2(PyTypeObject * type,PyStructSequence_Desc * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897993"></a>

## PyStructSequence_NewType

Source/ThirdParty/Python3/Win64/include/structseq.h, строка 30 · prototype

```
PyTypeObject * PyStructSequence_NewType(PyStructSequence_Desc * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897994"></a>

## PyStructSequence_New

Source/ThirdParty/Python3/Win64/include/structseq.h, строка 32 · prototype

```
PyObject * PyStructSequence_New(PyTypeObject * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897995"></a>

## PyStructSequence_SetItem

Source/ThirdParty/Python3/Win64/include/structseq.h, строка 43 · prototype

```
void PyStructSequence_SetItem(PyObject *,Py_ssize_t,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897996"></a>

## PyStructSequence_GetItem

Source/ThirdParty/Python3/Win64/include/structseq.h, строка 44 · prototype

```
PyObject * PyStructSequence_GetItem(PyObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897997"></a>

## PySys_GetObject

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 10 · prototype

```
PyObject * PySys_GetObject(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897998"></a>

## PySys_SetObject

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 11 · prototype

```
int PySys_SetObject(const char *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1897999"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 13 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898000"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 14 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

