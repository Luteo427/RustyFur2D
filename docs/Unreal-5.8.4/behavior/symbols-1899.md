# Записи 1898001–1899000

[По модулям](README.md) · [Предыдущий том](symbols-1898.md) · [Следующий том](symbols-1900.md)

<a id="sym-1898001"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 15 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898002"></a>

## PySys_WriteStdout

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 17 · prototype

```
void PySys_WriteStdout(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898003"></a>

## PySys_WriteStderr

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 19 · prototype

```
void PySys_WriteStderr(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898004"></a>

## PySys_FormatStdout

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 21 · prototype

```
void PySys_FormatStdout(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898005"></a>

## PySys_FormatStderr

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 22 · prototype

```
void PySys_FormatStderr(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898006"></a>

## PySys_ResetWarnOptions

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 24 · prototype

```
void PySys_ResetWarnOptions(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898007"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 25 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898008"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 26 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898009"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 27 · prototype

```
PyAPI_FUNC(int)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898010"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 29 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898011"></a>

## PySys_GetXOptions

Source/ThirdParty/Python3/Win64/include/sysmodule.h, строка 30 · prototype

```
PyObject * PySys_GetXOptions(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898012"></a>

## PyAPI_DATA

Source/ThirdParty/Python3/Win64/include/token.h, строка 88 · prototype

```
PyAPI_DATA(const char * const)
```

[Одноимённые определения макроса](macros.md#macro-1684)

<a id="sym-1898013"></a>

## PyToken_OneChar

Source/ThirdParty/Python3/Win64/include/token.h, строка 89 · prototype

```
int PyToken_OneChar(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898014"></a>

## PyToken_TwoChars

Source/ThirdParty/Python3/Win64/include/token.h, строка 90 · prototype

```
int PyToken_TwoChars(int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898015"></a>

## PyToken_ThreeChars

Source/ThirdParty/Python3/Win64/include/token.h, строка 91 · prototype

```
int PyToken_ThreeChars(int,int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898016"></a>

## PyTraceBack_Here

Source/ThirdParty/Python3/Win64/include/traceback.h, строка 9 · prototype

```
int PyTraceBack_Here(PyFrameObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898017"></a>

## PyTraceBack_Print

Source/ThirdParty/Python3/Win64/include/traceback.h, строка 10 · prototype

```
int PyTraceBack_Print(PyObject *,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898018"></a>

## PyTraceMalloc_Track

Source/ThirdParty/Python3/Win64/include/tracemalloc.h, строка 12 · prototype

```
int PyTraceMalloc_Track(unsigned int domain,uintptr_t ptr,size_t size)
```

Комментарий исходника

```
Track an allocated memory block in the tracemalloc module.
Return 0 on success, return -1 on error (failed to allocate memory to store
the trace).

Return -2 if tracemalloc is disabled.

If memory block is already tracked, update the existing trace.
```

<a id="sym-1898019"></a>

## PyTraceMalloc_Untrack

Source/ThirdParty/Python3/Win64/include/tracemalloc.h, строка 21 · prototype

```
int PyTraceMalloc_Untrack(unsigned int domain,uintptr_t ptr)
```

Комментарий исходника

```
Untrack an allocated memory block in the tracemalloc module.
Do nothing if the block was not tracked.

Return -2 if tracemalloc is disabled, otherwise return 0.
```

<a id="sym-1898020"></a>

## _PyTraceMalloc_GetTraceback

Source/ThirdParty/Python3/Win64/include/tracemalloc.h, строка 33 · prototype

```
PyObject * _PyTraceMalloc_GetTraceback(unsigned int domain,uintptr_t ptr)
```

Комментарий исходника

```
Get the traceback where a memory block was allocated.

Return a tuple of (filename: str, lineno: int) tuples.

Return None if the tracemalloc module is disabled or if the memory block
is not tracked by tracemalloc.

Raise an exception and return NULL on error.
```

<a id="sym-1898021"></a>

## PyTuple_New

Source/ThirdParty/Python3/Win64/include/tupleobject.h, строка 30 · prototype

```
PyObject * PyTuple_New(Py_ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898022"></a>

## PyTuple_Size

Source/ThirdParty/Python3/Win64/include/tupleobject.h, строка 31 · prototype

```
Py_ssize_t PyTuple_Size(PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898023"></a>

## PyTuple_GetItem

Source/ThirdParty/Python3/Win64/include/tupleobject.h, строка 32 · prototype

```
PyObject * PyTuple_GetItem(PyObject *,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898024"></a>

## PyTuple_SetItem

Source/ThirdParty/Python3/Win64/include/tupleobject.h, строка 33 · prototype

```
int PyTuple_SetItem(PyObject *,Py_ssize_t,PyObject *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898025"></a>

## PyTuple_GetSlice

Source/ThirdParty/Python3/Win64/include/tupleobject.h, строка 34 · prototype

```
PyObject * PyTuple_GetSlice(PyObject *,Py_ssize_t,Py_ssize_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898026"></a>

## PyTuple_Pack

Source/ThirdParty/Python3/Win64/include/tupleobject.h, строка 35 · prototype

```
PyObject * PyTuple_Pack(Py_ssize_t,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898027"></a>

## PyUnicode_FromStringAndSize

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 130 · prototype

```
PyObject * PyUnicode_FromStringAndSize(const char * u,Py_ssize_t size)
```

Комментарий исходника

```
Similar to PyUnicode_FromUnicode(), but u points to UTF-8 encoded bytes
```

<a id="sym-1898028"></a>

## PyUnicode_FromString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 137 · prototype

```
PyObject * PyUnicode_FromString(const char * u)
```

Комментарий исходника

```
Similar to PyUnicode_FromUnicode(), but u points to null-terminated
UTF-8 encoded bytes.  The size is determined with strlen().
```

<a id="sym-1898029"></a>

## PyUnicode_Substring

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 142 · prototype

```
PyObject * PyUnicode_Substring(PyObject * str,Py_ssize_t start,Py_ssize_t end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898030"></a>

## PyUnicode_AsUCS4

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 154 · prototype

```
Py_UCS4 * PyUnicode_AsUCS4(PyObject * unicode,Py_UCS4 * buffer,Py_ssize_t buflen,int copy_null)
```

Комментарий исходника

```
Copy the string into a UCS4 buffer including the null character if copy_null
is set. Return NULL and raise an exception on error. Raise a SystemError if
the buffer is smaller than the string. Return buffer on success.

buflen is the length of the buffer in (Py_UCS4) characters.
```

<a id="sym-1898031"></a>

## PyUnicode_AsUCS4Copy

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 163 · prototype

```
Py_UCS4 * PyUnicode_AsUCS4Copy(PyObject * unicode)
```

Комментарий исходника

```
Copy the string into a UCS4 buffer. A new buffer is allocated using
PyMem_Malloc; if this fails, NULL is returned with a memory error
exception set.
```

<a id="sym-1898032"></a>

## PyUnicode_GetLength

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 169 · prototype

```
Py_ssize_t PyUnicode_GetLength(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898033"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 177 · prototype

```
PyAPI_FUNC(Py_ssize_t)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898034"></a>

## PyUnicode_ReadChar

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 184 · prototype

```
Py_UCS4 PyUnicode_ReadChar(PyObject * unicode,Py_ssize_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898035"></a>

## PyUnicode_WriteChar

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 194 · prototype

```
int PyUnicode_WriteChar(PyObject * unicode,Py_ssize_t index,Py_UCS4 character)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898036"></a>

## PyUnicode_Resize

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 217 · prototype

```
int PyUnicode_Resize(PyObject ** unicode,Py_ssize_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898037"></a>

## PyUnicode_FromEncodedObject

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 235 · prototype

```
PyObject * PyUnicode_FromEncodedObject(PyObject * obj,const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898038"></a>

## PyUnicode_FromObject

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 250 · prototype

```
PyObject * PyUnicode_FromObject(PyObject * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898039"></a>

## PyUnicode_FromFormatV

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 254 · prototype

```
PyObject * PyUnicode_FromFormatV(const char * format,va_list vargs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898040"></a>

## PyUnicode_FromFormat

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 258 · prototype

```
PyObject * PyUnicode_FromFormat(const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898041"></a>

## PyUnicode_InternInPlace

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 263 · prototype

```
void PyUnicode_InternInPlace(PyObject **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898042"></a>

## PyUnicode_InternFromString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 264 · prototype

```
PyObject * PyUnicode_InternFromString(const char * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898043"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 270 · prototype

```
PyAPI_FUNC(void)
```

[Одноимённые определения макроса](macros.md#macro-1685)

Комментарий исходника

```
PyUnicode_InternImmortal() is deprecated since Python 3.10
and will be removed in Python 3.12. Use PyUnicode_InternInPlace() instead.
```

<a id="sym-1898044"></a>

## PyUnicode_FromWideChar

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 281 · prototype

```
PyObject * PyUnicode_FromWideChar(const wchar_t * w,Py_ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898045"></a>

## PyUnicode_AsWideChar

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 298 · prototype

```
Py_ssize_t PyUnicode_AsWideChar(PyObject * unicode,wchar_t * w,Py_ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898046"></a>

## PyUnicode_AsWideCharString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 312 · prototype

```
wchar_t * PyUnicode_AsWideCharString(PyObject * unicode,Py_ssize_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898047"></a>

## PyUnicode_FromOrdinal

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 328 · prototype

```
PyObject * PyUnicode_FromOrdinal(int ordinal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898048"></a>

## PyUnicode_GetDefaultEncoding

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 351 · prototype

```
const char * PyUnicode_GetDefaultEncoding(void)
```

Комментарий исходника

```
Returns "utf-8".
```

<a id="sym-1898049"></a>

## PyUnicode_Decode

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 358 · prototype

```
PyObject * PyUnicode_Decode(const char * s,Py_ssize_t size,const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898050"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 372 · prototype

```
PyAPI_FUNC(PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898051"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 385 · prototype

```
PyAPI_FUNC(PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898052"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 399 · prototype

```
PyAPI_FUNC(PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898053"></a>

## PyUnicode_AsEncodedString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 408 · prototype

```
PyObject * PyUnicode_AsEncodedString(PyObject * unicode,const char * encoding,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898054"></a>

## PyAPI_FUNC

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 421 · prototype

```
PyAPI_FUNC(PyObject *)
```

[Одноимённые определения макроса](macros.md#macro-1685)

<a id="sym-1898055"></a>

## PyUnicode_BuildEncodingMap

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 429 · prototype

```
PyObject * PyUnicode_BuildEncodingMap(PyObject * string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898056"></a>

## PyUnicode_DecodeUTF7

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 435 · prototype

```
PyObject * PyUnicode_DecodeUTF7(const char * string,Py_ssize_t length,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898057"></a>

## PyUnicode_DecodeUTF7Stateful

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 441 · prototype

```
PyObject * PyUnicode_DecodeUTF7Stateful(const char * string,Py_ssize_t length,const char * errors,Py_ssize_t * consumed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898058"></a>

## PyUnicode_DecodeUTF8

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 450 · prototype

```
PyObject * PyUnicode_DecodeUTF8(const char * string,Py_ssize_t length,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898059"></a>

## PyUnicode_DecodeUTF8Stateful

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 456 · prototype

```
PyObject * PyUnicode_DecodeUTF8Stateful(const char * string,Py_ssize_t length,const char * errors,Py_ssize_t * consumed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898060"></a>

## PyUnicode_AsUTF8String

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 463 · prototype

```
PyObject * PyUnicode_AsUTF8String(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898061"></a>

## PyUnicode_AsUTF8AndSize

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 479 · prototype

```
const char * PyUnicode_AsUTF8AndSize(PyObject * unicode,Py_ssize_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898062"></a>

## PyUnicode_DecodeUTF32

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 509 · prototype

```
PyObject * PyUnicode_DecodeUTF32(const char * string,Py_ssize_t length,const char * errors,int * byteorder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898063"></a>

## PyUnicode_DecodeUTF32Stateful

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 518 · prototype

```
PyObject * PyUnicode_DecodeUTF32Stateful(const char * string,Py_ssize_t length,const char * errors,int * byteorder,Py_ssize_t * consumed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898064"></a>

## PyUnicode_AsUTF32String

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 531 · prototype

```
PyObject * PyUnicode_AsUTF32String(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898065"></a>

## PyUnicode_DecodeUTF16

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 576 · prototype

```
PyObject * PyUnicode_DecodeUTF16(const char * string,Py_ssize_t length,const char * errors,int * byteorder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898066"></a>

## PyUnicode_DecodeUTF16Stateful

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 585 · prototype

```
PyObject * PyUnicode_DecodeUTF16Stateful(const char * string,Py_ssize_t length,const char * errors,int * byteorder,Py_ssize_t * consumed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898067"></a>

## PyUnicode_AsUTF16String

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 598 · prototype

```
PyObject * PyUnicode_AsUTF16String(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898068"></a>

## PyUnicode_DecodeUnicodeEscape

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 604 · prototype

```
PyObject * PyUnicode_DecodeUnicodeEscape(const char * string,Py_ssize_t length,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898069"></a>

## PyUnicode_AsUnicodeEscapeString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 610 · prototype

```
PyObject * PyUnicode_AsUnicodeEscapeString(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898070"></a>

## PyUnicode_DecodeRawUnicodeEscape

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 616 · prototype

```
PyObject * PyUnicode_DecodeRawUnicodeEscape(const char * string,Py_ssize_t length,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898071"></a>

## PyUnicode_AsRawUnicodeEscapeString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 622 · prototype

```
PyObject * PyUnicode_AsRawUnicodeEscapeString(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898072"></a>

## PyUnicode_DecodeLatin1

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 630 · prototype

```
PyObject * PyUnicode_DecodeLatin1(const char * string,Py_ssize_t length,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898073"></a>

## PyUnicode_AsLatin1String

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 636 · prototype

```
PyObject * PyUnicode_AsLatin1String(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898074"></a>

## PyUnicode_DecodeASCII

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 646 · prototype

```
PyObject * PyUnicode_DecodeASCII(const char * string,Py_ssize_t length,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898075"></a>

## PyUnicode_AsASCIIString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 652 · prototype

```
PyObject * PyUnicode_AsASCIIString(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898076"></a>

## PyUnicode_DecodeCharmap

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 673 · prototype

```
PyObject * PyUnicode_DecodeCharmap(const char * string,Py_ssize_t length,PyObject * mapping,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898077"></a>

## PyUnicode_AsCharmapString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 680 · prototype

```
PyObject * PyUnicode_AsCharmapString(PyObject * unicode,PyObject * mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898078"></a>

## PyUnicode_DecodeMBCS

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 688 · prototype

```
PyObject * PyUnicode_DecodeMBCS(const char * string,Py_ssize_t length,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898079"></a>

## PyUnicode_DecodeMBCSStateful

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 694 · prototype

```
PyObject * PyUnicode_DecodeMBCSStateful(const char * string,Py_ssize_t length,const char * errors,Py_ssize_t * consumed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898080"></a>

## PyUnicode_DecodeCodePageStateful

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 702 · prototype

```
PyObject * PyUnicode_DecodeCodePageStateful(int code_page,const char * string,Py_ssize_t length,const char * errors,Py_ssize_t * consumed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898081"></a>

## PyUnicode_AsMBCSString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 711 · prototype

```
PyObject * PyUnicode_AsMBCSString(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898082"></a>

## PyUnicode_EncodeCodePage

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 716 · prototype

```
PyObject * PyUnicode_EncodeCodePage(int code_page,PyObject * unicode,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898083"></a>

## PyUnicode_DecodeLocaleAndSize

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 736 · prototype

```
PyObject * PyUnicode_DecodeLocaleAndSize(const char * str,Py_ssize_t len,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898084"></a>

## PyUnicode_DecodeLocale

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 744 · prototype

```
PyObject * PyUnicode_DecodeLocale(const char * str,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898085"></a>

## PyUnicode_EncodeLocale

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 753 · prototype

```
PyObject * PyUnicode_EncodeLocale(PyObject * unicode,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898086"></a>

## PyUnicode_FSConverter

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 764 · prototype

```
int PyUnicode_FSConverter(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898087"></a>

## PyUnicode_FSDecoder

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 769 · prototype

```
int PyUnicode_FSDecoder(PyObject *,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898088"></a>

## PyUnicode_DecodeFSDefault

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 780 · prototype

```
PyObject * PyUnicode_DecodeFSDefault(const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898089"></a>

## PyUnicode_DecodeFSDefaultAndSize

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 791 · prototype

```
PyObject * PyUnicode_DecodeFSDefaultAndSize(const char * s,Py_ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898090"></a>

## PyUnicode_EncodeFSDefault

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 803 · prototype

```
PyObject * PyUnicode_EncodeFSDefault(PyObject * unicode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898091"></a>

## PyUnicode_Concat

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 815 · prototype

```
PyObject * PyUnicode_Concat(PyObject * left,PyObject * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898092"></a>

## PyUnicode_Append

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 823 · prototype

```
void PyUnicode_Append(PyObject ** pleft,PyObject * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898093"></a>

## PyUnicode_AppendAndDel

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 831 · prototype

```
void PyUnicode_AppendAndDel(PyObject ** pleft,PyObject * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898094"></a>

## PyUnicode_Split

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 847 · prototype

```
PyObject * PyUnicode_Split(PyObject * s,PyObject * sep,Py_ssize_t maxsplit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898095"></a>

## PyUnicode_Splitlines

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 858 · prototype

```
PyObject * PyUnicode_Splitlines(PyObject * s,int keepends)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898096"></a>

## PyUnicode_Partition

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 865 · prototype

```
PyObject * PyUnicode_Partition(PyObject * s,PyObject * sep)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898097"></a>

## PyUnicode_RPartition

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 873 · prototype

```
PyObject * PyUnicode_RPartition(PyObject * s,PyObject * sep)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898098"></a>

## PyUnicode_RSplit

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 891 · prototype

```
PyObject * PyUnicode_RSplit(PyObject * s,PyObject * sep,Py_ssize_t maxsplit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898099"></a>

## PyUnicode_Translate

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 909 · prototype

```
PyObject * PyUnicode_Translate(PyObject * str,PyObject * table,const char * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898100"></a>

## PyUnicode_Join

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 918 · prototype

```
PyObject * PyUnicode_Join(PyObject * separator,PyObject * seq)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898101"></a>

## PyUnicode_Tailmatch

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 926 · prototype

```
Py_ssize_t PyUnicode_Tailmatch(PyObject * str,PyObject * substr,Py_ssize_t start,Py_ssize_t end,int direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898102"></a>

## PyUnicode_Find

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 938 · prototype

```
Py_ssize_t PyUnicode_Find(PyObject * str,PyObject * substr,Py_ssize_t start,Py_ssize_t end,int direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898103"></a>

## PyUnicode_FindChar

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 948 · prototype

```
Py_ssize_t PyUnicode_FindChar(PyObject * str,Py_UCS4 ch,Py_ssize_t start,Py_ssize_t end,int direction)
```

Комментарий исходника

```
Like PyUnicode_Find, but search for single character only.
```

<a id="sym-1898104"></a>

## PyUnicode_Count

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 959 · prototype

```
Py_ssize_t PyUnicode_Count(PyObject * str,PyObject * substr,Py_ssize_t start,Py_ssize_t end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898105"></a>

## PyUnicode_Replace

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 969 · prototype

```
PyObject * PyUnicode_Replace(PyObject * str,PyObject * substr,PyObject * replstr,Py_ssize_t maxcount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898106"></a>

## PyUnicode_Compare

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 981 · prototype

```
int PyUnicode_Compare(PyObject * left,PyObject * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898107"></a>

## PyUnicode_CompareWithASCIIString

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 992 · prototype

```
int PyUnicode_CompareWithASCIIString(PyObject * left,const char * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898108"></a>

## PyUnicode_RichCompare

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 1009 · prototype

```
PyObject * PyUnicode_RichCompare(PyObject * left,PyObject * right,int op)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898109"></a>

## PyUnicode_Format

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 1018 · prototype

```
PyObject * PyUnicode_Format(PyObject * format,PyObject * args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898110"></a>

## PyUnicode_Contains

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 1029 · prototype

```
int PyUnicode_Contains(PyObject * container,PyObject * element)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898111"></a>

## PyUnicode_IsIdentifier

Source/ThirdParty/Python3/Win64/include/unicodeobject.h, строка 1036 · prototype

```
int PyUnicode_IsIdentifier(PyObject * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898112"></a>

## PyErr_WarnEx

Source/ThirdParty/Python3/Win64/include/warnings.h, строка 7 · prototype

```
int PyErr_WarnEx(PyObject * category,const char * message,Py_ssize_t stack_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898113"></a>

## PyErr_WarnFormat

Source/ThirdParty/Python3/Win64/include/warnings.h, строка 12 · prototype

```
int PyErr_WarnFormat(PyObject * category,Py_ssize_t stack_level,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898114"></a>

## PyErr_ResourceWarning

Source/ThirdParty/Python3/Win64/include/warnings.h, строка 20 · prototype

```
int PyErr_ResourceWarning(PyObject * source,Py_ssize_t stack_level,const char * format,...)
```

Комментарий исходника

```
Emit a ResourceWarning warning
```

<a id="sym-1898115"></a>

## PyErr_WarnExplicit

Source/ThirdParty/Python3/Win64/include/warnings.h, строка 27 · prototype

```
int PyErr_WarnExplicit(PyObject * category,const char * message,const char * filename,int lineno,const char * module,PyObject * registry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898116"></a>

## PyWeakref_NewRef

Source/ThirdParty/Python3/Win64/include/weakrefobject.h, строка 26 · prototype

```
PyObject * PyWeakref_NewRef(PyObject * ob,PyObject * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898117"></a>

## PyWeakref_NewProxy

Source/ThirdParty/Python3/Win64/include/weakrefobject.h, строка 28 · prototype

```
PyObject * PyWeakref_NewProxy(PyObject * ob,PyObject * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898118"></a>

## PyWeakref_GetObject

Source/ThirdParty/Python3/Win64/include/weakrefobject.h, строка 30 · prototype

```
PyObject * PyWeakref_GetObject(PyObject * ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898119"></a>

## CrtAllocator::Malloc

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 86 · function

```
void * CrtAllocator::Malloc(size_t size)
```

AST · строки 86–91

```
87 Если (size)
88   Возвращает RAPIDJSON_MALLOC(size)
89 Иначе
90   Возвращает NULL
```

<a id="sym-1898120"></a>

## CrtAllocator::Realloc

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 92 · function

```
void * CrtAllocator::Realloc(void * originalPtr,size_t originalSize,size_t newSize)
```

AST · строки 92–99

```
93 Операция — (void)originalSize
94 Если (newSize == 0)
95   Вызывает RAPIDJSON_FREE(originalPtr)
96   Возвращает NULL
98 Возвращает RAPIDJSON_REALLOC(originalPtr, newSize)
```

<a id="sym-1898121"></a>

## CrtAllocator::Free

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 100 · function

```
void CrtAllocator::Free(void * ptr)
```

Передаёт управление RAPIDJSON_FREE с аргументами ptr. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 100–100

```
100 Вызывает RAPIDJSON_FREE(ptr)
```

<a id="sym-1898122"></a>

## CrtAllocator::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 102 · function

```
bool CrtAllocator::operator ==(const CrtAllocator &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–104

```
103 Возвращает true
```

<a id="sym-1898123"></a>

## CrtAllocator::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 105 · function

```
bool CrtAllocator::operator !=(const CrtAllocator &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–107

```
106 Возвращает false
```

<a id="sym-1898124"></a>

## MemoryPoolAllocator::GetChunkHead

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 150 · function

```
ChunkHeader * MemoryPoolAllocator::GetChunkHead(SharedData * shared)
```

AST · строки 150–153

```
152 Возвращает reinterpret_cast<ChunkHeader*>(reinterpret_cast<uint8_t*>(shared) + SIZEOF_SHARED_DATA)
```

<a id="sym-1898125"></a>

## MemoryPoolAllocator::GetChunkBuffer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 154 · function

```
uint8_t * MemoryPoolAllocator::GetChunkBuffer(SharedData * shared)
```

AST · строки 154–157

```
156 Возвращает reinterpret_cast<uint8_t*>(shared->chunkHead) + SIZEOF_CHUNK_HEADER
```

<a id="sym-1898126"></a>

## MemoryPoolAllocator::MemoryPoolAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 170 · function

```
MemoryPoolAllocator::MemoryPoolAllocator(size_t chunkSize=kDefaultChunkCapacity,BaseAllocator * baseAllocator=0)
```

AST · строки 170–189

```
170 Инициализирует — : chunk_capacity_(chunkSize), baseAllocator_(baseAllocator ? baseAllocator : RAPIDJSON_NEW(BaseAllocator)()), shared_(static_cast<SharedData*>(baseAllocator_ ? baseAllocator_->Malloc(SIZEOF_SHARED_DATA + SIZEOF_CHUNK_HEADER) : 0))
175 Вызывает RAPIDJSON_ASSERT(baseAllocator_ != 0)
176 Вызывает RAPIDJSON_ASSERT(shared_ != 0)
177 Если (baseAllocator)
178   Записывает в shared_->ownBaseAllocator значение 0
180 Иначе
181   Записывает в shared_->ownBaseAllocator значение baseAllocator_
183 Записывает в shared_->chunkHead значение GetChunkHead(shared_)
184 Записывает в shared_->chunkHead->capacity значение 0
185 Записывает в shared_->chunkHead->size значение 0
186 Записывает в shared_->chunkHead->next значение 0
187 Записывает в shared_->ownBuffer значение true
188 Записывает в shared_->refcount значение 1
```

<a id="sym-1898127"></a>

## MemoryPoolAllocator::MemoryPoolAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 201 · function

```
MemoryPoolAllocator::MemoryPoolAllocator(void * buffer,size_t size,size_t chunkSize=kDefaultChunkCapacity,BaseAllocator * baseAllocator=0)
```

AST · строки 201–214

```
201 Инициализирует — : chunk_capacity_(chunkSize), baseAllocator_(baseAllocator), shared_(static_cast<SharedData*>(AlignBuffer(buffer, size)))
206 Вызывает RAPIDJSON_ASSERT(size >= SIZEOF_SHARED_DATA + SIZEOF_CHUNK_HEADER)
207 Записывает в shared_->chunkHead значение GetChunkHead(shared_)
208 Записывает в shared_->chunkHead->capacity значение size - SIZEOF_SHARED_DATA - SIZEOF_CHUNK_HEADER
209 Записывает в shared_->chunkHead->size значение 0
210 Записывает в shared_->chunkHead->next значение 0
211 Записывает в shared_->ownBaseAllocator значение 0
212 Записывает в shared_->ownBuffer значение false
213 Записывает в shared_->refcount значение 1
```

<a id="sym-1898128"></a>

## MemoryPoolAllocator::MemoryPoolAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 216 · function

```
MemoryPoolAllocator::MemoryPoolAllocator(const MemoryPoolAllocator & rhs)
```

AST · строки 216–223

```
216 Инициализирует — : chunk_capacity_(rhs.chunk_capacity_), baseAllocator_(rhs.baseAllocator_), shared_(rhs.shared_)
221 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(shared_->refcount > 0)
222 Операция — ++shared_->refcount
```

<a id="sym-1898129"></a>

## MemoryPoolAllocator::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 224 · function

```
MemoryPoolAllocator & MemoryPoolAllocator::operator =(const MemoryPoolAllocator & rhs)
```

Границы Ctags · строки 224–233

```
226 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(rhs.shared_->refcount > 0)
227 Операция — ++rhs.shared_->refcount
228 Вызывает this->~MemoryPoolAllocator()
229 Записывает в baseAllocator_ значение rhs.baseAllocator_
230 Записывает в chunk_capacity_ значение rhs.chunk_capacity_
231 Записывает в shared_ значение rhs.shared_
232 Возвращает *this
```

<a id="sym-1898130"></a>

## MemoryPoolAllocator::MemoryPoolAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 236 · function

```
MemoryPoolAllocator::MemoryPoolAllocator(MemoryPoolAllocator && rhs)
```

AST · строки 236–243

```
236 Инициализирует — : chunk_capacity_(rhs.chunk_capacity_), baseAllocator_(rhs.baseAllocator_), shared_(rhs.shared_)
241 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(rhs.shared_->refcount > 0)
242 Записывает в rhs.shared_ значение 0
```

<a id="sym-1898131"></a>

## MemoryPoolAllocator::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 244 · function

```
MemoryPoolAllocator & MemoryPoolAllocator::operator =(MemoryPoolAllocator && rhs)
```

Границы Ctags · строки 244–253

```
246 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(rhs.shared_->refcount > 0)
247 Вызывает this->~MemoryPoolAllocator()
248 Записывает в baseAllocator_ значение rhs.baseAllocator_
249 Записывает в chunk_capacity_ значение rhs.chunk_capacity_
250 Записывает в shared_ значение rhs.shared_
251 Записывает в rhs.shared_ значение 0
252 Возвращает *this
```

<a id="sym-1898132"></a>

## MemoryPoolAllocator::~MemoryPoolAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 259 · function

```
MemoryPoolAllocator::~MemoryPoolAllocator()
```

AST · строки 259–274

```
260 Если (!shared_)
262   Завершает вызов без значения
264 Если (shared_->refcount > 1)
265   Операция — --shared_->refcount
266   Завершает вызов без значения
268 Вызывает Clear()
269 Объявляет — BaseAllocator *a = shared_->ownBaseAllocator;
270 Если (shared_->ownBuffer)
271   Вызывает baseAllocator_->Free(shared_)
273 Вызывает RAPIDJSON_DELETE(a)
```

<a id="sym-1898133"></a>

## MemoryPoolAllocator::Clear

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 277 · function

```
void MemoryPoolAllocator::Clear()
```

Границы Ctags · строки 277–288

```
278 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(shared_->refcount > 0)
279 Цикл — for (;;)
280   Объявляет — ChunkHeader* c = shared_->chunkHead;
281   Если (!c->next)
282     Выходит из ближайшего цикла или switch — break;
284   Записывает в shared_->chunkHead значение c->next
285   Вызывает baseAllocator_->Free(c)
287 Записывает в shared_->chunkHead->size значение 0
```

<a id="sym-1898134"></a>

## MemoryPoolAllocator::Capacity

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 293 · function

```
size_t MemoryPoolAllocator::Capacity() const
```

Границы Ctags · строки 293–299

```
294 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(shared_->refcount > 0)
295 Объявляет — size_t capacity = 0;
296 Цикл — for (ChunkHeader* c = shared_->chunkHead; c != 0; c = c->next)
297   Обновляет capacity операцией += с c->capacity
298 Возвращает capacity
```

<a id="sym-1898135"></a>

## MemoryPoolAllocator::Size

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 304 · function

```
size_t MemoryPoolAllocator::Size() const
```

Границы Ctags · строки 304–310

```
305 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(shared_->refcount > 0)
306 Объявляет — size_t size = 0;
307 Цикл — for (ChunkHeader* c = shared_->chunkHead; c != 0; c = c->next)
308   Обновляет size операцией += с c->size
309 Возвращает size
```

<a id="sym-1898136"></a>

## MemoryPoolAllocator::Shared

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 315 · function

```
bool MemoryPoolAllocator::Shared() const
```

Границы Ctags · строки 315–318

```
316 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(shared_->refcount > 0)
317 Возвращает shared_->refcount > 1
```

<a id="sym-1898137"></a>

## MemoryPoolAllocator::Malloc

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 321 · function

```
void * MemoryPoolAllocator::Malloc(size_t size)
```

AST · строки 321–334

```
322 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(shared_->refcount > 0)
323 Если (!size)
324   Возвращает NULL
326 Записывает в size значение RAPIDJSON_ALIGN(size)
327 Если (RAPIDJSON_UNLIKELY(shared_->chunkHead->size + size > shared_->chunkHead->capacity))
328   Если (!AddChunk(chunk_capacity_ > size ? chunk_capacity_ : size))
329     Возвращает NULL
331 Объявляет — void *buffer = GetChunkBuffer(shared_) + shared_->chunkHead->size;
332 Обновляет shared_->chunkHead->size операцией += с size
333 Возвращает buffer
```

<a id="sym-1898138"></a>

## MemoryPoolAllocator::Realloc

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 337 · function

```
void * MemoryPoolAllocator::Realloc(void * originalPtr,size_t originalSize,size_t newSize)
```

AST · строки 337–369

```
338 Если (originalPtr == 0)
339   Возвращает Malloc(newSize)
341 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(shared_->refcount > 0)
342 Если (newSize == 0)
343   Возвращает NULL
345 Записывает в originalSize значение RAPIDJSON_ALIGN(originalSize)
346 Записывает в newSize значение RAPIDJSON_ALIGN(newSize)
349 Если (originalSize >= newSize)
350   Возвращает originalPtr
353 Если (originalPtr == GetChunkBuffer(shared_) + shared_->chunkHead->size - originalSize)
354   Объявляет — size_t increment = static_cast<size_t>(newSize - originalSize);
355   Если (shared_->chunkHead->size + increment <= shared_->chunkHead->capacity)
356     Обновляет shared_->chunkHead->size операцией += с increment
357     Возвращает originalPtr
362 Если (void* newBuffer = Malloc(newSize))
363   Если (originalSize)
364     Вызывает std::memcpy(newBuffer, originalPtr, originalSize)
365   Возвращает newBuffer
367 Иначе
368   Возвращает NULL
```

<a id="sym-1898139"></a>

## MemoryPoolAllocator::Free

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 372 · function

```
void MemoryPoolAllocator::Free(void * ptr)
```

Границы Ctags · строки 372–372

```
372 Операция — (void)ptr
```

<a id="sym-1898140"></a>

## MemoryPoolAllocator::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 375 · function

```
bool MemoryPoolAllocator::operator ==(const MemoryPoolAllocator & rhs) const
```

AST · строки 375–379

```
376 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(shared_->refcount > 0)
377 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(rhs.shared_->refcount > 0)
378 Возвращает shared_ == rhs.shared_
```

<a id="sym-1898141"></a>

## MemoryPoolAllocator::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 381 · function

```
bool MemoryPoolAllocator::operator !=(const MemoryPoolAllocator & rhs) const
```

AST · строки 381–383

```
382 Возвращает !operator==(rhs)
```

<a id="sym-1898142"></a>

## MemoryPoolAllocator::AddChunk

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 390 · function

```
bool MemoryPoolAllocator::AddChunk(size_t capacity)
```

AST · строки 390–402

```
391 Если (!baseAllocator_)
392   Записывает в shared_->ownBaseAllocator значение baseAllocator_ = RAPIDJSON_NEW(BaseAllocator)()
393 Если (ChunkHeader* chunk = static_cast<ChunkHeader*>(baseAllocator_->Malloc(SIZEOF_CHUNK_HEADER + capacity)))
394   Записывает в chunk->capacity значение capacity
395   Записывает в chunk->size значение 0
396   Записывает в chunk->next значение shared_->chunkHead
397   Записывает в shared_->chunkHead значение chunk
398   Возвращает true
400 Иначе
401   Возвращает false
```

<a id="sym-1898143"></a>

## MemoryPoolAllocator::AlignBuffer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 404 · function

```
void * MemoryPoolAllocator::AlignBuffer(void * buf,size_t & size)
```

AST · строки 404–416

```
406 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(buf != 0)
407 Объявляет — const uintptr_t mask = sizeof(void*) - 1;
408 Объявляет — const uintptr_t ubuf = reinterpret_cast<uintptr_t>(buf);
409 Если (RAPIDJSON_UNLIKELY(ubuf & mask))
410   Объявляет — const uintptr_t abuf = (ubuf + mask) & ~mask;
411   Вызывает RAPIDJSON_ASSERT(size >= abuf - ubuf)
412   Записывает в buf значение reinterpret_cast<void*>(abuf)
413   Обновляет size операцией -= с abuf - ubuf
415 Возвращает buf
```

<a id="sym-1898144"></a>

## Realloc

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 435 · function

```
T * Realloc(A & a,T * old_p,size_t old_n,size_t new_n)
```

AST · строки 435–439

```
437 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(old_n <= (std::numeric_limits<size_t>::max)() / sizeof(T) && new_n <= (std::numeric_limits<size_t>::max)() / sizeof(T))
438 Возвращает static_cast<T*>(a.Realloc(old_p, old_n * sizeof(T), new_n * sizeof(T)))
```

<a id="sym-1898145"></a>

## Malloc

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 442 · function

```
T * Malloc(A & a,size_t n=1)
```

AST · строки 442–445

```
444 Возвращает Realloc<T, A>(a, NULL, 0, n)
```

<a id="sym-1898146"></a>

## Free

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 448 · function

```
void Free(A & a,T * p,size_t n=1)
```

AST · строки 448–451

```
450 Вызывает static_cast<void>(Realloc<T, A>(a, p, n, 0))
```

<a id="sym-1898147"></a>

## StdAllocator::StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 472 · function

```
StdAllocator::StdAllocator()
```

Границы Ctags · строки 472–475

```
475 Пустое тело функции.
```

<a id="sym-1898148"></a>

## StdAllocator::StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 477 · function

```
StdAllocator::StdAllocator(const StdAllocator & rhs)
```

AST · строки 477–480

```
477 Инициализирует — : allocator_type(rhs), baseAllocator_(rhs.baseAllocator_)
480 Пустое тело функции.
```

<a id="sym-1898149"></a>

## StdAllocator::StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 483 · function

```
StdAllocator::StdAllocator(const StdAllocator<U,BaseAllocator> & rhs)
```

AST · строки 483–486

```
483 Инициализирует — : allocator_type(rhs), baseAllocator_(rhs.baseAllocator_)
486 Пустое тело функции.
```

<a id="sym-1898150"></a>

## StdAllocator::StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 489 · function

```
StdAllocator::StdAllocator(StdAllocator && rhs)
```

AST · строки 489–492

```
489 Инициализирует — : allocator_type(std::move(rhs)), baseAllocator_(std::move(rhs.baseAllocator_))
492 Пустое тело функции.
```

<a id="sym-1898151"></a>

## StdAllocator::StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 500 · function

```
StdAllocator::StdAllocator(const BaseAllocator & baseAllocator)
```

AST · строки 500–503

```
500 Инициализирует — : allocator_type(), baseAllocator_(baseAllocator)
503 Пустое тело функции.
```

<a id="sym-1898152"></a>

## StdAllocator::~StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 505 · function

```
StdAllocator::~StdAllocator()
```

AST · строки 505–506

```
506 Пустое тело функции.
```

<a id="sym-1898153"></a>

## StdAllocator::address

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 525 · function

```
pointer StdAllocator::address(reference r) const
```

Возвращает результат std::addressof с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает std::addressof(r)
```

<a id="sym-1898154"></a>

## StdAllocator::address

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 529 · function

```
const_pointer StdAllocator::address(const_reference r) const
```

Возвращает результат std::addressof с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает std::addressof(r)
```

<a id="sym-1898155"></a>

## StdAllocator::max_size

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 534 · function

```
size_type StdAllocator::max_size() const
```

Возвращает результат traits_type::max_size с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 534–537

```
536 Возвращает traits_type::max_size(*this)
```

<a id="sym-1898156"></a>

## StdAllocator::construct

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 540 · function

```
void StdAllocator::construct(pointer p,Args &&...args)
```

AST · строки 540–543

```
542 Вызывает traits_type::construct(*this, p, std::forward<Args>(args)...)
```

<a id="sym-1898157"></a>

## StdAllocator::destroy

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 544 · function

```
void StdAllocator::destroy(pointer p)
```

Передаёт управление traits_type::destroy с аргументами *this, p. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает traits_type::destroy(*this, p)
```

<a id="sym-1898158"></a>

## StdAllocator::address

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 554 · function

```
pointer StdAllocator::address(reference r) const
```

Возвращает результат allocator_type::address с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает allocator_type::address(r)
```

<a id="sym-1898159"></a>

## StdAllocator::address

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 558 · function

```
const_pointer StdAllocator::address(const_reference r) const
```

Возвращает результат allocator_type::address с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает allocator_type::address(r)
```

<a id="sym-1898160"></a>

## StdAllocator::max_size

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 563 · function

```
size_type StdAllocator::max_size() const
```

Возвращает результат allocator_type::max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 563–566

```
565 Возвращает allocator_type::max_size()
```

<a id="sym-1898161"></a>

## StdAllocator::construct

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 568 · function

```
void StdAllocator::construct(pointer p,const_reference r)
```

Передаёт управление allocator_type::construct с аргументами p, r. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает allocator_type::construct(p, r)
```

<a id="sym-1898162"></a>

## StdAllocator::destroy

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 572 · function

```
void StdAllocator::destroy(pointer p)
```

Передаёт управление allocator_type::destroy с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает allocator_type::destroy(p)
```

<a id="sym-1898163"></a>

## StdAllocator::allocate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 580 · function

```
U * StdAllocator::allocate(size_type n=1,const void * =0)
```

AST · строки 580–583

```
582 Возвращает RAPIDJSON_NAMESPACE::Malloc<U>(baseAllocator_, n)
```

<a id="sym-1898164"></a>

## StdAllocator::deallocate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 585 · function

```
void StdAllocator::deallocate(U * p,size_type n=1)
```

AST · строки 585–588

```
587 Вызывает RAPIDJSON_NAMESPACE::Free<U>(baseAllocator_, p, n)
```

<a id="sym-1898165"></a>

## StdAllocator::allocate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 590 · function

```
pointer StdAllocator::allocate(size_type n=1,const void * =0)
```

AST · строки 590–593

```
592 Возвращает allocate<value_type>(n)
```

<a id="sym-1898166"></a>

## StdAllocator::deallocate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 594 · function

```
void StdAllocator::deallocate(pointer p,size_type n=1)
```

AST · строки 594–597

```
596 Вызывает deallocate<value_type>(p, n)
```

<a id="sym-1898167"></a>

## StdAllocator::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 604 · function

```
bool StdAllocator::operator ==(const StdAllocator<U,BaseAllocator> & rhs) const
```

Результат определяет оператор == для левого операнда baseAllocator_ и правого операнда rhs.baseAllocator_.

AST · строки 604–607

```
606 Возвращает baseAllocator_ == rhs.baseAllocator_
```

<a id="sym-1898168"></a>

## StdAllocator::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 609 · function

```
bool StdAllocator::operator !=(const StdAllocator<U,BaseAllocator> & rhs) const
```

AST · строки 609–612

```
611 Возвращает !operator==(rhs)
```

<a id="sym-1898169"></a>

## StdAllocator::Malloc

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 617 · function

```
void * StdAllocator::Malloc(size_t size)
```

Возвращает результат baseAllocator_.Malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает baseAllocator_.Malloc(size)
```

<a id="sym-1898170"></a>

## StdAllocator::Realloc

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 621 · function

```
void * StdAllocator::Realloc(void * originalPtr,size_t originalSize,size_t newSize)
```

Возвращает результат baseAllocator_.Realloc с аргументами originalPtr, originalSize, newSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–624

```
623 Возвращает baseAllocator_.Realloc(originalPtr, originalSize, newSize)
```

<a id="sym-1898171"></a>

## StdAllocator::Free

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 625 · function

```
void StdAllocator::Free(void * ptr)
```

Передаёт управление BaseAllocator::Free с аргументами ptr. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 625–628

```
627 Вызывает BaseAllocator::Free(ptr)
```

<a id="sym-1898172"></a>

## StdAllocator::StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 647 · function

```
StdAllocator::StdAllocator()
```

Границы Ctags · строки 647–650

```
650 Пустое тело функции.
```

<a id="sym-1898173"></a>

## StdAllocator::StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 652 · function

```
StdAllocator::StdAllocator(const StdAllocator & rhs)
```

AST · строки 652–655

```
652 Инициализирует — : allocator_type(rhs), baseAllocator_(rhs.baseAllocator_)
655 Пустое тело функции.
```

<a id="sym-1898174"></a>

## StdAllocator::StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 658 · function

```
StdAllocator::StdAllocator(const StdAllocator<U,BaseAllocator> & rhs)
```

AST · строки 658–661

```
658 Инициализирует — : allocator_type(rhs), baseAllocator_(rhs.baseAllocator_)
661 Пустое тело функции.
```

<a id="sym-1898175"></a>

## StdAllocator::StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 664 · function

```
StdAllocator::StdAllocator(const BaseAllocator & baseAllocator)
```

AST · строки 664–667

```
664 Инициализирует — : allocator_type(), baseAllocator_(baseAllocator)
667 Пустое тело функции.
```

<a id="sym-1898176"></a>

## StdAllocator::~StdAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/allocators.h, строка 669 · function

```
StdAllocator::~StdAllocator()
```

AST · строки 669–670

```
670 Пустое тело функции.
```

<a id="sym-1898177"></a>

## CursorStreamWrapper::CursorStreamWrapper

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/cursorstreamwrapper.h, строка 43 · function

```
CursorStreamWrapper::CursorStreamWrapper(InputStream & is)
```

AST · строки 43–44

```
43 Инициализирует — : GenericStreamWrapper<InputStream, Encoding>(is), line_(1), col_(0)
44 Пустое тело функции.
```

<a id="sym-1898178"></a>

## CursorStreamWrapper::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/cursorstreamwrapper.h, строка 47 · function

```
Ch CursorStreamWrapper::Take()
```

AST · строки 47–56

```
48 Объявляет — Ch ch = this->is_.Take();
49 Если (ch == '\n')
50   Операция — line_ ++
51   Записывает в col_ значение 0
52 Иначе
53   Операция — col_ ++
55 Возвращает ch
```

<a id="sym-1898179"></a>

## CursorStreamWrapper::GetLine

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/cursorstreamwrapper.h, строка 59 · function

```
size_t CursorStreamWrapper::GetLine() const
```

AST · строки 59–59

```
59 Возвращает line_
```

<a id="sym-1898180"></a>

## CursorStreamWrapper::GetColumn

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/cursorstreamwrapper.h, строка 61 · function

```
size_t CursorStreamWrapper::GetColumn() const
```

AST · строки 61–61

```
61 Возвращает col_
```

<a id="sym-1898181"></a>

## GenericMember::GenericMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 127 · function

```
GenericMember::GenericMember(GenericMember && rhs)
```

AST · строки 127–131

```
128 Инициализирует — : name(std::move(rhs.name)), value(std::move(rhs.value))
130 Пустое тело функции.
```

<a id="sym-1898182"></a>

## GenericMember::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 134 · function

```
GenericMember & GenericMember::operator =(GenericMember && rhs)
```

Границы Ctags · строки 134–136

```
135 Возвращает *this = static_cast<GenericMember&>(rhs)
```

<a id="sym-1898183"></a>

## GenericMember::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 142 · function

```
GenericMember & GenericMember::operator =(GenericMember & rhs)
```

Границы Ctags · строки 142–148

```
143 Если (RAPIDJSON_LIKELY(this != &rhs))
144   Записывает в name значение rhs.name
145   Записывает в value значение rhs.value
147 Возвращает *this
```

<a id="sym-1898184"></a>

## swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 151 · function

```
void swap(GenericMember & a,GenericMember & b)
```

Границы Ctags · строки 151–154

```
152 Вызывает a.name.Swap(b.name)
153 Вызывает a.value.Swap(b.value)
```

<a id="sym-1898185"></a>

## GenericMember::GenericMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 158 · prototype

```
GenericMember::GenericMember(const GenericMember & rhs)
```

Комментарий исходника

```
! Copy constructor is not permitted.
```

<a id="sym-1898186"></a>

## GenericMemberIterator::GenericMemberIterator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 222 · function

```
GenericMemberIterator::GenericMemberIterator()
```

AST · строки 222–222

```
222 Инициализирует — : ptr_()
222 Пустое тело функции.
```

<a id="sym-1898187"></a>

## GenericMemberIterator::GenericMemberIterator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 240 · function

```
GenericMemberIterator::GenericMemberIterator(const NonConstIterator & it)
```

AST · строки 240–240

```
240 Инициализирует — : ptr_(it.ptr_)
240 Пустое тело функции.
```

<a id="sym-1898188"></a>

## GenericMemberIterator::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 241 · function

```
Iterator & GenericMemberIterator::operator =(const NonConstIterator & it)
```

Границы Ctags · строки 241–241

```
241 Записывает в ptr_ значение it.ptr_
241 Возвращает *this
```

<a id="sym-1898189"></a>

## GenericMemberIterator::operator ++

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 245 · function

```
Iterator & GenericMemberIterator::operator ++()
```

Границы Ctags · строки 245–245

```
245 Операция — ++ptr_
245 Возвращает *this
```

<a id="sym-1898190"></a>

## GenericMemberIterator::operator --

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 246 · function

```
Iterator & GenericMemberIterator::operator --()
```

Границы Ctags · строки 246–246

```
246 Операция — --ptr_
246 Возвращает *this
```

<a id="sym-1898191"></a>

## GenericMemberIterator::operator ++

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 247 · function

```
Iterator GenericMemberIterator::operator ++(int)
```

AST · строки 247–247

```
247 Объявляет — Iterator old(*this);
247 Операция — ++ptr_
247 Возвращает old
```

<a id="sym-1898192"></a>

## GenericMemberIterator::operator --

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 248 · function

```
Iterator GenericMemberIterator::operator --(int)
```

AST · строки 248–248

```
248 Объявляет — Iterator old(*this);
248 Операция — --ptr_
248 Возвращает old
```

<a id="sym-1898193"></a>

## GenericMemberIterator::operator +

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 253 · function

```
Iterator GenericMemberIterator::operator +(DifferenceType n) const
```

Возвращает результат Iterator с аргументами ptr_+n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает Iterator(ptr_+n)
```

<a id="sym-1898194"></a>

## GenericMemberIterator::operator -

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 254 · function

```
Iterator GenericMemberIterator::operator -(DifferenceType n) const
```

Возвращает результат Iterator с аргументами ptr_-n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает Iterator(ptr_-n)
```

<a id="sym-1898195"></a>

## GenericMemberIterator::operator +=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 256 · function

```
Iterator & GenericMemberIterator::operator +=(DifferenceType n)
```

Границы Ctags · строки 256–256

```
256 Обновляет ptr_ операцией += с n
256 Возвращает *this
```

<a id="sym-1898196"></a>

## GenericMemberIterator::operator -=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 257 · function

```
Iterator & GenericMemberIterator::operator -=(DifferenceType n)
```

Границы Ctags · строки 257–257

```
257 Обновляет ptr_ операцией -= с n
257 Возвращает *this
```

<a id="sym-1898197"></a>

## GenericMemberIterator::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 262 · function

```
bool GenericMemberIterator::operator ==(const GenericMemberIterator<Const_,Encoding,Allocator> & that) const
```

Результат определяет оператор == для левого операнда ptr_ и правого операнда that.ptr_.

AST · строки 262–262

```
262 Возвращает ptr_ == that.ptr_
```

<a id="sym-1898198"></a>

## GenericMemberIterator::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 263 · function

```
bool GenericMemberIterator::operator !=(const GenericMemberIterator<Const_,Encoding,Allocator> & that) const
```

Результат определяет оператор != для левого операнда ptr_ и правого операнда that.ptr_.

AST · строки 263–263

```
263 Возвращает ptr_ != that.ptr_
```

<a id="sym-1898199"></a>

## GenericMemberIterator::operator <=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 264 · function

```
bool GenericMemberIterator::operator <=(const GenericMemberIterator<Const_,Encoding,Allocator> & that) const
```

Результат определяет оператор <= для левого операнда ptr_ и правого операнда that.ptr_.

AST · строки 264–264

```
264 Возвращает ptr_ <= that.ptr_
```

<a id="sym-1898200"></a>

## GenericMemberIterator::operator >=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 265 · function

```
bool GenericMemberIterator::operator >=(const GenericMemberIterator<Const_,Encoding,Allocator> & that) const
```

Результат определяет оператор >= для левого операнда ptr_ и правого операнда that.ptr_.

AST · строки 265–265

```
265 Возвращает ptr_ >= that.ptr_
```

<a id="sym-1898201"></a>

## GenericMemberIterator::operator <

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 266 · function

```
bool GenericMemberIterator::operator <(const GenericMemberIterator<Const_,Encoding,Allocator> & that) const
```

Результат определяет оператор < для левого операнда ptr_ и правого операнда that.ptr_.

AST · строки 266–266

```
266 Возвращает ptr_ < that.ptr_
```

<a id="sym-1898202"></a>

## GenericMemberIterator::operator >

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 267 · function

```
bool GenericMemberIterator::operator >(const GenericMemberIterator<Const_,Encoding,Allocator> & that) const
```

Результат определяет оператор > для левого операнда ptr_ и правого операнда that.ptr_.

AST · строки 267–267

```
267 Возвращает ptr_ > that.ptr_
```

<a id="sym-1898203"></a>

## GenericMemberIterator::operator <=>

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 270 · function

```
std::strong_ordering GenericMemberIterator::operator <=>(const GenericMemberIterator<Const_,Encoding,Allocator> & that) const
```

AST · строки 270–270

```
270 Возвращает ptr_ <=> that.ptr_
```

<a id="sym-1898204"></a>

## GenericMemberIterator::operator *

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 276 · function

```
Reference GenericMemberIterator::operator *() const
```

AST · строки 276–276

```
276 Возвращает *ptr_
```

<a id="sym-1898205"></a>

## GenericMemberIterator::operator ->

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 277 · function

```
Pointer GenericMemberIterator::operator ->() const
```

AST · строки 277–277

```
277 Возвращает ptr_
```

<a id="sym-1898206"></a>

## GenericMemberIterator::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 278 · function

```
Reference GenericMemberIterator::operator [](DifferenceType n) const
```

Возвращает результат индексирования ptr_ значением n. Проверка допустимости индекса внутри оператора [] зависит от типа ptr_.

AST · строки 278–278

```
278 Возвращает ptr_[n]
```

<a id="sym-1898207"></a>

## GenericMemberIterator::operator -

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 282 · function

```
DifferenceType GenericMemberIterator::operator -(ConstIterator that) const
```

AST · строки 282–282

```
282 Возвращает ptr_-that.ptr_
```

<a id="sym-1898208"></a>

## GenericMemberIterator::GenericMemberIterator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 286 · function

```
GenericMemberIterator::GenericMemberIterator(Pointer p)
```

AST · строки 286–286

```
286 Инициализирует — : ptr_(p)
286 Пустое тело функции.
```

<a id="sym-1898209"></a>

## GenericStringRef::GenericStringRef

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 380 · function

```
GenericStringRef::GenericStringRef(const CharType (& str)[N])
```

AST · строки 380–381

```
381 Инициализирует — : s(str), length(N-1)
381 Пустое тело функции.
```

<a id="sym-1898210"></a>

## GenericStringRef::GenericStringRef

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 404 · function

```
GenericStringRef::GenericStringRef(const CharType * str)
```

AST · строки 404–405

```
405 Инициализирует — : s(str), length(NotNullStrLen(str))
405 Пустое тело функции.
```

<a id="sym-1898211"></a>

## GenericStringRef::GenericStringRef

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 416 · function

```
GenericStringRef::GenericStringRef(const CharType * str,SizeType len)
```

AST · строки 416–417

```
417 Инициализирует — : s(RAPIDJSON_LIKELY(str) ? str : emptyString), length(len)
417 Вызывает RAPIDJSON_ASSERT(str != 0 || len == 0u)
```

<a id="sym-1898212"></a>

## GenericStringRef::GenericStringRef

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 419 · function

```
GenericStringRef::GenericStringRef(const GenericStringRef & rhs)
```

AST · строки 419–419

```
419 Инициализирует — : s(rhs.s), length(rhs.length)
419 Пустое тело функции.
```

<a id="sym-1898213"></a>

## GenericStringRef::operator const Ch*

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 422 · function

```
GenericStringRef::operator const Ch*() const
```

Границы Ctags · строки 422–422

```
422 Возвращает s
```

<a id="sym-1898214"></a>

## GenericStringRef::NotNullStrLen

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 428 · function

```
SizeType GenericStringRef::NotNullStrLen(const CharType * str)
```

AST · строки 428–431

```
429 Вызывает RAPIDJSON_ASSERT(str != 0)
430 Возвращает internal::StrLen(str)
```

<a id="sym-1898215"></a>

## GenericStringRef::GenericStringRef

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 438 · prototype

```
GenericStringRef::GenericStringRef(CharType (& str)[N])
```

Комментарий исходника

```
! Disallow construction from non-const array
```

<a id="sym-1898216"></a>

## GenericStringRef::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 440 · prototype

```
GenericStringRef & GenericStringRef::operator =(const GenericStringRef & rhs)
```

Комментарий исходника

```
! Copy assignment operator not permitted - immutable type
```

<a id="sym-1898217"></a>

## StringRef

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 463 · function

```
GenericStringRef<CharType> StringRef(const CharType * str)
```

AST · строки 463–465

```
464 Возвращает GenericStringRef<CharType>(str)
```

<a id="sym-1898218"></a>

## StringRef

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 483 · function

```
GenericStringRef<CharType> StringRef(const CharType * str,size_t length)
```

AST · строки 483–485

```
484 Возвращает GenericStringRef<CharType>(str, SizeType(length))
```

<a id="sym-1898219"></a>

## StringRef

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 501 · function

```
GenericStringRef<CharType> StringRef(const std::basic_string<CharType> & str)
```

AST · строки 501–503

```
502 Возвращает GenericStringRef<CharType>(str.data(), SizeType(str.size()))
```

<a id="sym-1898220"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 532 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–532

```
532 Возвращает v.IsBool()
```

<a id="sym-1898221"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 533 · function

```
bool internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–533

```
533 Возвращает v.GetBool()
```

<a id="sym-1898222"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 534 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,bool data)
```

Возвращает результат v.SetBool с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 534–534

```
534 Возвращает v.SetBool(data)
```

<a id="sym-1898223"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 535 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,bool data,typename ValueType::AllocatorType &)
```

Возвращает результат v.SetBool с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 535–535

```
535 Возвращает v.SetBool(data)
```

<a id="sym-1898224"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 540 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–540

```
540 Возвращает v.IsInt()
```

<a id="sym-1898225"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 541 · function

```
int internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–541

```
541 Возвращает v.GetInt()
```

<a id="sym-1898226"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 542 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,int data)
```

Возвращает результат v.SetInt с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 542–542

```
542 Возвращает v.SetInt(data)
```

<a id="sym-1898227"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 543 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,int data,typename ValueType::AllocatorType &)
```

Возвращает результат v.SetInt с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 543–543

```
543 Возвращает v.SetInt(data)
```

<a id="sym-1898228"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 548 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsUint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–548

```
548 Возвращает v.IsUint()
```

<a id="sym-1898229"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 549 · function

```
unsigned internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetUint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–549

```
549 Возвращает v.GetUint()
```

<a id="sym-1898230"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 550 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,unsigned data)
```

Возвращает результат v.SetUint с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 550–550

```
550 Возвращает v.SetUint(data)
```

<a id="sym-1898231"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 551 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,unsigned data,typename ValueType::AllocatorType &)
```

Возвращает результат v.SetUint с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 551–551

```
551 Возвращает v.SetUint(data)
```

<a id="sym-1898232"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 558 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–558

```
558 Возвращает v.IsInt()
```

<a id="sym-1898233"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 559 · function

```
long internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–559

```
559 Возвращает v.GetInt()
```

<a id="sym-1898234"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 560 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,long data)
```

Возвращает результат v.SetInt с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 560–560

```
560 Возвращает v.SetInt(data)
```

<a id="sym-1898235"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 561 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,long data,typename ValueType::AllocatorType &)
```

Возвращает результат v.SetInt с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 561–561

```
561 Возвращает v.SetInt(data)
```

<a id="sym-1898236"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 567 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsUint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–567

```
567 Возвращает v.IsUint()
```

<a id="sym-1898237"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 568 · function

```
unsigned long internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetUint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–568

```
568 Возвращает v.GetUint()
```

<a id="sym-1898238"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 569 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,unsigned long data)
```

Возвращает результат v.SetUint с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 569–569

```
569 Возвращает v.SetUint(data)
```

<a id="sym-1898239"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 570 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,unsigned long data,typename ValueType::AllocatorType &)
```

Возвращает результат v.SetUint с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 570–570

```
570 Возвращает v.SetUint(data)
```

<a id="sym-1898240"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 576 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsInt64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–576

```
576 Возвращает v.IsInt64()
```

<a id="sym-1898241"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 577 · function

```
int64_t internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetInt64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–577

```
577 Возвращает v.GetInt64()
```

<a id="sym-1898242"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 578 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,int64_t data)
```

Возвращает результат v.SetInt64 с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 578–578

```
578 Возвращает v.SetInt64(data)
```

<a id="sym-1898243"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 579 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,int64_t data,typename ValueType::AllocatorType &)
```

Возвращает результат v.SetInt64 с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 579–579

```
579 Возвращает v.SetInt64(data)
```

<a id="sym-1898244"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 584 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsUint64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–584

```
584 Возвращает v.IsUint64()
```

<a id="sym-1898245"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 585 · function

```
uint64_t internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetUint64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–585

```
585 Возвращает v.GetUint64()
```

<a id="sym-1898246"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 586 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,uint64_t data)
```

Возвращает результат v.SetUint64 с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 586–586

```
586 Возвращает v.SetUint64(data)
```

<a id="sym-1898247"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 587 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,uint64_t data,typename ValueType::AllocatorType &)
```

Возвращает результат v.SetUint64 с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 587–587

```
587 Возвращает v.SetUint64(data)
```

<a id="sym-1898248"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 592 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsDouble без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–592

```
592 Возвращает v.IsDouble()
```

<a id="sym-1898249"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 593 · function

```
double internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetDouble без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–593

```
593 Возвращает v.GetDouble()
```

<a id="sym-1898250"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 594 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,double data)
```

Возвращает результат v.SetDouble с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 594–594

```
594 Возвращает v.SetDouble(data)
```

<a id="sym-1898251"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 595 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,double data,typename ValueType::AllocatorType &)
```

Возвращает результат v.SetDouble с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 595–595

```
595 Возвращает v.SetDouble(data)
```

<a id="sym-1898252"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 600 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–600

```
600 Возвращает v.IsFloat()
```

<a id="sym-1898253"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 601 · function

```
float internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–601

```
601 Возвращает v.GetFloat()
```

<a id="sym-1898254"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 602 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,float data)
```

Возвращает результат v.SetFloat с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 602–602

```
602 Возвращает v.SetFloat(data)
```

<a id="sym-1898255"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 603 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,float data,typename ValueType::AllocatorType &)
```

Возвращает результат v.SetFloat с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 603–603

```
603 Возвращает v.SetFloat(data)
```

<a id="sym-1898256"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 609 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–609

```
609 Возвращает v.IsString()
```

<a id="sym-1898257"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 610 · function

```
StringType internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–610

```
610 Возвращает v.GetString()
```

<a id="sym-1898258"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 611 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,const StringType data)
```

Границы Ctags с фрагментами · строки 611–611

```
611 Возвращает v.SetString(typename ValueType::StringRefType(data))
```

<a id="sym-1898259"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 612 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,const StringType data,typename ValueType::AllocatorType & a)
```

Возвращает результат v.SetString с аргументами data, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 612–612

```
612 Возвращает v.SetString(data, a)
```

<a id="sym-1898260"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 619 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–619

```
619 Возвращает v.IsString()
```

<a id="sym-1898261"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 620 · function

```
StringType internal::TypeHelper::Get(const ValueType & v)
```

AST · строки 620–620

```
620 Возвращает StringType(v.GetString(), v.GetStringLength())
```

<a id="sym-1898262"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 621 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,const StringType & data,typename ValueType::AllocatorType & a)
```

Возвращает результат v.SetString с аргументами data, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 621–621

```
621 Возвращает v.SetString(data, a)
```

<a id="sym-1898263"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 628 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–628

```
628 Возвращает v.IsArray()
```

<a id="sym-1898264"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 629 · function

```
ArrayType internal::TypeHelper::Get(ValueType & v)
```

Возвращает результат v.GetArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–629

```
629 Возвращает v.GetArray()
```

<a id="sym-1898265"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 630 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,ArrayType data)
```

Границы Ctags · строки 630–630

```
630 Возвращает v = data
```

<a id="sym-1898266"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 631 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,ArrayType data,typename ValueType::AllocatorType &)
```

Границы Ctags · строки 631–631

```
631 Возвращает v = data
```

<a id="sym-1898267"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 637 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–637

```
637 Возвращает v.IsArray()
```

<a id="sym-1898268"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 638 · function

```
ArrayType internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–638

```
638 Возвращает v.GetArray()
```

<a id="sym-1898269"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 644 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–644

```
644 Возвращает v.IsObject()
```

<a id="sym-1898270"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 645 · function

```
ObjectType internal::TypeHelper::Get(ValueType & v)
```

Возвращает результат v.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–645

```
645 Возвращает v.GetObject()
```

<a id="sym-1898271"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 646 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,ObjectType data)
```

Границы Ctags · строки 646–646

```
646 Возвращает v = data
```

<a id="sym-1898272"></a>

## internal::TypeHelper::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 647 · function

```
ValueType & internal::TypeHelper::Set(ValueType & v,ObjectType data,typename ValueType::AllocatorType &)
```

Границы Ctags · строки 647–647

```
647 Возвращает v = data
```

<a id="sym-1898273"></a>

## internal::TypeHelper::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 653 · function

```
bool internal::TypeHelper::Is(const ValueType & v)
```

Возвращает результат v.IsObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–653

```
653 Возвращает v.IsObject()
```

<a id="sym-1898274"></a>

## internal::TypeHelper::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 654 · function

```
ObjectType internal::TypeHelper::Get(const ValueType & v)
```

Возвращает результат v.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–654

```
654 Возвращает v.GetObject()
```

<a id="sym-1898275"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 699 · function

```
GenericValue::GenericValue()
```

Выполняет присваивание data_.f.flags из kNullFlag. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 699–699

```
699 Записывает в data_.f.flags значение kNullFlag
```

<a id="sym-1898276"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 703 · function

```
GenericValue::GenericValue(GenericValue && rhs)
```

AST · строки 703–705

```
703 Инициализирует — : data_(rhs.data_)
704 Записывает в rhs.data_.f.flags значение kNullFlag
```

<a id="sym-1898277"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 710 · prototype

```
GenericValue::GenericValue(const GenericValue & rhs)
```

Комментарий исходника

```
! Copy constructor is not permitted.
```

<a id="sym-1898278"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 715 · prototype

```
GenericValue::GenericValue(GenericDocument<Encoding,Allocator,StackAllocator> && rhs)
```

Комментарий исходника

```
! Moving from a GenericDocument is not permitted.
```

<a id="sym-1898279"></a>

## GenericValue::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 719 · prototype

```
GenericValue & GenericValue::operator =(GenericDocument<Encoding,Allocator,StackAllocator> && rhs)
```

Комментарий исходника

```
! Move assignment from a GenericDocument is not permitted.
```

<a id="sym-1898280"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 729 · function

```
GenericValue::GenericValue(Type type)
```

AST · строки 729–740

```
729 Инициализирует — : data_()
730 Объявляет — static const uint16_t defaultFlags[] = { kNullFlag, kFalseFlag, kTrueFlag, kObjectFlag, kArrayFlag, kShortStringFlag, kNumberAnyFlag };
734 Вызывает RAPIDJSON_NOEXCEPT_ASSERT(type >= kNullType && type <= kNumberType)
735 Записывает в data_.f.flags значение defaultFlags[type]
738 Если (type == kStringType)
739   Вызывает data_.ss.SetLength(0)
```

<a id="sym-1898281"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 751 · function

```
GenericValue::GenericValue(const GenericValue<Encoding,SourceAllocator> & rhs,Allocator & allocator,bool copyConstStrings=false)
```

AST · строки 751–780

```
752 Выбор ветви — switch (rhs.GetType())
753   Ветка kObjectType
754     Вызывает DoCopyMembers(rhs, allocator, copyConstStrings)
755     Выходит из ближайшего цикла или switch — break;
756   Ветка kArrayType
757     Объявляет — SizeType count = rhs.data_.a.size;
758     Объявляет — GenericValue* le = reinterpret_cast<GenericValue*>(allocator.Malloc(count * sizeof(GenericValue)));
759     Объявляет — const GenericValue<Encoding,SourceAllocator>* re = rhs.GetElementsPointer();
760     Цикл — for (SizeType i = 0; i < count; i++)
761       Операция — new (&le[i]) GenericValue(re[i], allocator, copyConstStrings)
762     Записывает в data_.f.flags значение kArrayFlag
763     Записывает в data_.a.size значение data_.a.capacity = count
764     Вызывает SetElementsPointer(le)
766     Выходит из ближайшего цикла или switch — break;
767   Ветка kStringType
768     Если (rhs.data_.f.flags == kConstStringFlag && !copyConstStrings)
769       Записывает в data_.f.flags значение rhs.data_.f.flags
770       Записывает в data_ значение *reinterpret_cast<const Data*>(&rhs.data_)
772     Иначе
773       Вызывает SetStringRaw(StringRef(rhs.GetString(), rhs.GetStringLength()), allocator)
774     Выходит из ближайшего цикла или switch — break;
775   Ветка default
776     Записывает в data_.f.flags значение rhs.data_.f.flags
777     Записывает в data_ значение *reinterpret_cast<const Data*>(&rhs.data_)
778     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1898282"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 790 · function

```
GenericValue::GenericValue(T b,RAPIDJSON_ENABLEIF ((internal::IsSame<bool,T>)))
```

AST · строки 790–798

```
794 Инициализирует — : data_()
796 Вызывает RAPIDJSON_STATIC_ASSERT((internal::IsSame<bool,T>::Value))
797 Записывает в data_.f.flags значение b ? kTrueFlag : kFalseFlag
```

<a id="sym-1898283"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 801 · function

```
GenericValue::GenericValue(int i)
```

AST · строки 801–804

```
801 Инициализирует — : data_()
802 Записывает в data_.n.i64 значение i
803 Записывает в data_.f.flags значение (i >= 0) ? (kNumberIntFlag | kUintFlag | kUint64Flag) : kNumberIntFlag
```

<a id="sym-1898284"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 807 · function

```
GenericValue::GenericValue(unsigned u)
```

AST · строки 807–810

```
807 Инициализирует — : data_()
808 Записывает в data_.n.u64 значение u
809 Записывает в data_.f.flags значение (u & 0x80000000) ? kNumberUintFlag : (kNumberUintFlag | kIntFlag | kInt64Flag)
```

<a id="sym-1898285"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 813 · function

```
GenericValue::GenericValue(int64_t i64)
```

AST · строки 813–825

```
813 Инициализирует — : data_()
814 Записывает в data_.n.i64 значение i64
815 Записывает в data_.f.flags значение kNumberInt64Flag
816 Если (i64 >= 0)
817   Обновляет data_.f.flags операцией |= с kNumberUint64Flag
818   Если (!(static_cast<uint64_t>(i64) & RAPIDJSON_UINT64_C2(0xFFFFFFFF, 0x00000000)))
819     Обновляет data_.f.flags операцией |= с kUintFlag
820   Если (!(static_cast<uint64_t>(i64) & RAPIDJSON_UINT64_C2(0xFFFFFFFF, 0x80000000)))
821     Обновляет data_.f.flags операцией |= с kIntFlag
823 Иначе
823   Если (i64 >= static_cast<int64_t>(RAPIDJSON_UINT64_C2(0xFFFFFFFF, 0x80000000)))
824     Обновляет data_.f.flags операцией |= с kIntFlag
```

<a id="sym-1898286"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 828 · function

```
GenericValue::GenericValue(uint64_t u64)
```

AST · строки 828–837

```
828 Инициализирует — : data_()
829 Записывает в data_.n.u64 значение u64
830 Записывает в data_.f.flags значение kNumberUint64Flag
831 Если (!(u64 & RAPIDJSON_UINT64_C2(0x80000000, 0x00000000)))
832   Обновляет data_.f.flags операцией |= с kInt64Flag
833 Если (!(u64 & RAPIDJSON_UINT64_C2(0xFFFFFFFF, 0x00000000)))
834   Обновляет data_.f.flags операцией |= с kUintFlag
835 Если (!(u64 & RAPIDJSON_UINT64_C2(0xFFFFFFFF, 0x80000000)))
836   Обновляет data_.f.flags операцией |= с kIntFlag
```

<a id="sym-1898287"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 840 · function

```
GenericValue::GenericValue(double d)
```

AST · строки 840–840

```
840 Инициализирует — : data_()
840 Записывает в data_.n.d значение d
840 Записывает в data_.f.flags значение kNumberDoubleFlag
```

<a id="sym-1898288"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 843 · function

```
GenericValue::GenericValue(float f)
```

AST · строки 843–843

```
843 Инициализирует — : data_()
843 Записывает в data_.n.d значение static_cast<double>(f)
843 Записывает в data_.f.flags значение kNumberDoubleFlag
```

<a id="sym-1898289"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 846 · function

```
GenericValue::GenericValue(const Ch * s,SizeType length)
```

AST · строки 846–846

```
846 Инициализирует — : data_()
846 Вызывает SetStringRaw(StringRef(s, length))
```

<a id="sym-1898290"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 849 · function

```
GenericValue::GenericValue(StringRefType s)
```

AST · строки 849–849

```
849 Инициализирует — : data_()
849 Вызывает SetStringRaw(s)
```

<a id="sym-1898291"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 852 · function

```
GenericValue::GenericValue(const Ch * s,SizeType length,Allocator & allocator)
```

AST · строки 852–852

```
852 Инициализирует — : data_()
852 Вызывает SetStringRaw(StringRef(s, length), allocator)
```

<a id="sym-1898292"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 855 · function

```
GenericValue::GenericValue(const Ch * s,Allocator & allocator)
```

AST · строки 855–855

```
855 Инициализирует — : data_()
855 Вызывает SetStringRaw(StringRef(s), allocator)
```

<a id="sym-1898293"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 861 · function

```
GenericValue::GenericValue(const std::basic_string<Ch> & s,Allocator & allocator)
```

AST · строки 861–861

```
861 Инициализирует — : data_()
861 Вызывает SetStringRaw(StringRef(s), allocator)
```

<a id="sym-1898294"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 870 · function

```
GenericValue::GenericValue(Array a)
```

AST · строки 870–873

```
870 Инициализирует — : data_(a.value_.data_)
871 Записывает в a.value_.data_ значение Data()
872 Записывает в a.value_.data_.f.flags значение kArrayFlag
```

<a id="sym-1898295"></a>

## GenericValue::GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 881 · function

```
GenericValue::GenericValue(Object o)
```

AST · строки 881–884

```
881 Инициализирует — : data_(o.value_.data_)
882 Записывает в o.value_.data_ значение Data()
883 Записывает в o.value_.data_.f.flags значение kObjectFlag
```

<a id="sym-1898296"></a>

## GenericValue::~GenericValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 889 · function

```
GenericValue::~GenericValue()
```

AST · строки 889–920

```
892 Если (Allocator::kNeedFree || (RAPIDJSON_USE_MEMBERSMAP+0 && internal::IsRefCounted<Allocator>::Value))
894   Выбор ветви — switch(data_.f.flags)
895     Ветка kArrayFlag
897       Объявляет — GenericValue* e = GetElementsPointer();
898       Цикл — for (GenericValue* v = e; v != e + data_.a.size; ++v)
899         Вызывает v->~GenericValue()
900       Если (Allocator::kNeedFree)
901         Вызывает Allocator::Free(e)
904       Выходит из ближайшего цикла или switch — break;
906     Ветка kObjectFlag
907       Вызывает DoFreeMembers()
908       Выходит из ближайшего цикла или switch — break;
910     Ветка kCopyStringFlag
911       Если (Allocator::kNeedFree)
912         Вызывает Allocator::Free(const_cast<Ch*>(GetStringPointer()))
914       Выходит из ближайшего цикла или switch — break;
916     Ветка default
917       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1898297"></a>

## GenericValue::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 930 · function

```
GenericValue & GenericValue::operator =(GenericValue & rhs)
```

Границы Ctags · строки 930–941

```
931 Если (RAPIDJSON_LIKELY(this != &rhs))
935   Объявляет — GenericValue temp;
936   Вызывает temp.RawAssign(rhs)
937   Вызывает this->~GenericValue()
938   Вызывает RawAssign(temp)
940 Возвращает *this
```

<a id="sym-1898298"></a>

## GenericValue::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 945 · function

```
GenericValue & GenericValue::operator =(GenericValue && rhs)
```

Границы Ctags · строки 945–947

```
946 Возвращает *this = rhs.Move()
```

<a id="sym-1898299"></a>

## GenericValue::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 955 · function

```
GenericValue & GenericValue::operator =(StringRefType str)
```

Границы Ctags · строки 955–958

```
956 Объявляет — GenericValue s(str);
957 Возвращает *this = s
```

<a id="sym-1898300"></a>

## GenericValue::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 974 · function

```
GenericValue::operator =(T value)
```

AST · строки 974–977

```
975 Объявляет — GenericValue v(value);
976 Возвращает *this = v
```

<a id="sym-1898301"></a>

## GenericValue::CopyFrom

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 987 · function

```
GenericValue & GenericValue::CopyFrom(const GenericValue<Encoding,SourceAllocator> & rhs,Allocator & allocator,bool copyConstStrings=false)
```

Границы Ctags · строки 987–992

```
988 Вызывает RAPIDJSON_ASSERT(static_cast<void*>(this) != static_cast<void const*>(&rhs))
989 Вызывает this->~GenericValue()
990 Операция — new (this) GenericValue(rhs, allocator, copyConstStrings)
991 Возвращает *this
```

<a id="sym-1898302"></a>

## GenericValue::Swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 999 · function

```
GenericValue & GenericValue::Swap(GenericValue & other)
```

Границы Ctags · строки 999–1005

```
1000 Объявляет — GenericValue temp;
1001 Вызывает temp.RawAssign(*this)
1002 Вызывает RawAssign(other)
1003 Вызывает other.RawAssign(temp)
1004 Возвращает *this
```

<a id="sym-1898303"></a>

## swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1019 · function

```
void swap(GenericValue & a,GenericValue & b)
```

Передаёт управление a.Swap с аргументами b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1019–1019

```
1019 Вызывает a.Swap(b)
```

<a id="sym-1898304"></a>

## GenericValue::Move

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1023 · function

```
GenericValue & GenericValue::Move()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1023–1023

```
1023 Возвращает *this
```

<a id="sym-1898305"></a>

## GenericValue::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1034 · function

```
bool GenericValue::operator ==(const GenericValue<Encoding,SourceAllocator> & rhs) const
```

AST · строки 1034–1073

```
1035 Операция — typedef GenericValue<Encoding, SourceAllocator> RhsType;
1036 Если (GetType() != rhs.GetType())
1037   Возвращает false
1039 Выбор ветви — switch (GetType())
1040   Ветка kObjectType
1041     Если (data_.o.size != rhs.data_.o.size)
1042       Возвращает false
1043     Цикл — for (ConstMemberIterator lhsMemberItr = MemberBegin(); lhsMemberItr != MemberEnd(); ++lhsMemberItr)
1044       Объявляет — typename RhsType::ConstMemberIterator rhsMemberItr = rhs.FindMember(lhsMemberItr->name);
1045       Если (rhsMemberItr == rhs.MemberEnd() || lhsMemberItr->value != rhsMemberItr->value)
1046         Возвращает false
1048     Возвращает true
1050   Ветка kArrayType
1051     Если (data_.a.size != rhs.data_.a.size)
1052       Возвращает false
1053     Цикл — for (SizeType i = 0; i < data_.a.size; i++)
1054       Если ((*this)[i] != rhs[i])
1055         Возвращает false
1056     Возвращает true
1058   Ветка kStringType
1059     Возвращает StringEqual(rhs)
1061   Ветка kNumberType
1062     Если (IsDouble() || rhs.IsDouble())
1063       Объявляет — double a = GetDouble();
1064       Объявляет — double b = rhs.GetDouble();
1065       Возвращает a >= b && a <= b
1067     Иначе
1068       Возвращает data_.n.u64 == rhs.data_.n.u64
1070   Ветка default
1071     Возвращает true
```

<a id="sym-1898306"></a>

## GenericValue::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1076 · function

```
bool GenericValue::operator ==(const Ch * rhs) const
```

AST · строки 1076–1076

```
1076 Возвращает *this == GenericValue(StringRef(rhs))
```

<a id="sym-1898307"></a>

## GenericValue::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1082 · function

```
bool GenericValue::operator ==(const std::basic_string<Ch> & rhs) const
```

AST · строки 1082–1082

```
1082 Возвращает *this == GenericValue(StringRef(rhs))
```

<a id="sym-1898308"></a>

## GenericValue::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1088 · function

```
GenericValue::operator ==(const T & rhs) const
```

AST · строки 1088–1088

```
1088 Возвращает *this == GenericValue(rhs)
```

<a id="sym-1898309"></a>

## GenericValue::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1095 · function

```
bool GenericValue::operator !=(const GenericValue<Encoding,SourceAllocator> & rhs) const
```

AST · строки 1095–1095

```
1095 Возвращает !(*this == rhs)
```

<a id="sym-1898310"></a>

## GenericValue::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1098 · function

```
bool GenericValue::operator !=(const Ch * rhs) const
```

AST · строки 1098–1098

```
1098 Возвращает !(*this == rhs)
```

<a id="sym-1898311"></a>

## GenericValue::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1103 · function

```
GenericValue::operator !=(const T & rhs) const
```

AST · строки 1103–1103

```
1103 Возвращает !(*this == rhs)
```

<a id="sym-1898312"></a>

## operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1108 · function

```
RAPIDJSON_DISABLEIF_RETURN ((internal::IsGenericValue<T>),(bool)) operator ==(const T & lhs,const GenericValue & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 1108–1108

```
1108 Возвращает rhs == lhs
```

<a id="sym-1898313"></a>

## operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1113 · function

```
RAPIDJSON_DISABLEIF_RETURN ((internal::IsGenericValue<T>),(bool)) operator !=(const T & lhs,const GenericValue & rhs)
```

AST · строки 1113–1113

```
1113 Возвращает !(rhs == lhs)
```

<a id="sym-1898314"></a>

## GenericValue::GetType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1120 · function

```
Type GenericValue::GetType() const
```

AST · строки 1120–1120

```
1120 Возвращает static_cast<Type>(data_.f.flags & kTypeMask)
```

<a id="sym-1898315"></a>

## GenericValue::IsNull

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1121 · function

```
bool GenericValue::IsNull() const
```

Результат определяет оператор == для левого операнда data_.f.flags и правого операнда kNullFlag.

AST · строки 1121–1121

```
1121 Возвращает data_.f.flags == kNullFlag
```

<a id="sym-1898316"></a>

## GenericValue::IsFalse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1122 · function

```
bool GenericValue::IsFalse() const
```

Результат определяет оператор == для левого операнда data_.f.flags и правого операнда kFalseFlag.

AST · строки 1122–1122

```
1122 Возвращает data_.f.flags == kFalseFlag
```

<a id="sym-1898317"></a>

## GenericValue::IsTrue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1123 · function

```
bool GenericValue::IsTrue() const
```

Результат определяет оператор == для левого операнда data_.f.flags и правого операнда kTrueFlag.

AST · строки 1123–1123

```
1123 Возвращает data_.f.flags == kTrueFlag
```

<a id="sym-1898318"></a>

## GenericValue::IsBool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1124 · function

```
bool GenericValue::IsBool() const
```

AST · строки 1124–1124

```
1124 Возвращает (data_.f.flags & kBoolFlag) != 0
```

<a id="sym-1898319"></a>

## GenericValue::IsObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1125 · function

```
bool GenericValue::IsObject() const
```

Результат определяет оператор == для левого операнда data_.f.flags и правого операнда kObjectFlag.

AST · строки 1125–1125

```
1125 Возвращает data_.f.flags == kObjectFlag
```

<a id="sym-1898320"></a>

## GenericValue::IsArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1126 · function

```
bool GenericValue::IsArray() const
```

Результат определяет оператор == для левого операнда data_.f.flags и правого операнда kArrayFlag.

AST · строки 1126–1126

```
1126 Возвращает data_.f.flags == kArrayFlag
```

<a id="sym-1898321"></a>

## GenericValue::IsNumber

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1127 · function

```
bool GenericValue::IsNumber() const
```

AST · строки 1127–1127

```
1127 Возвращает (data_.f.flags & kNumberFlag) != 0
```

<a id="sym-1898322"></a>

## GenericValue::IsInt

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1128 · function

```
bool GenericValue::IsInt() const
```

AST · строки 1128–1128

```
1128 Возвращает (data_.f.flags & kIntFlag) != 0
```

<a id="sym-1898323"></a>

## GenericValue::IsUint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1129 · function

```
bool GenericValue::IsUint() const
```

AST · строки 1129–1129

```
1129 Возвращает (data_.f.flags & kUintFlag) != 0
```

<a id="sym-1898324"></a>

## GenericValue::IsInt64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1130 · function

```
bool GenericValue::IsInt64() const
```

AST · строки 1130–1130

```
1130 Возвращает (data_.f.flags & kInt64Flag) != 0
```

<a id="sym-1898325"></a>

## GenericValue::IsUint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1131 · function

```
bool GenericValue::IsUint64() const
```

AST · строки 1131–1131

```
1131 Возвращает (data_.f.flags & kUint64Flag) != 0
```

<a id="sym-1898326"></a>

## GenericValue::IsDouble

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1132 · function

```
bool GenericValue::IsDouble() const
```

AST · строки 1132–1132

```
1132 Возвращает (data_.f.flags & kDoubleFlag) != 0
```

<a id="sym-1898327"></a>

## GenericValue::IsString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1133 · function

```
bool GenericValue::IsString() const
```

AST · строки 1133–1133

```
1133 Возвращает (data_.f.flags & kStringFlag) != 0
```

<a id="sym-1898328"></a>

## GenericValue::IsLosslessDouble

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1136 · function

```
bool GenericValue::IsLosslessDouble() const
```

AST · строки 1136–1153

```
1137 Если (!IsNumber())
1137   Возвращает false
1138 Если (IsUint64())
1139   Объявляет — uint64_t u = GetUint64();
1140   Объявляет — volatile double d = static_cast<double>(u);
1141   Возвращает (d >= 0.0) && (d < static_cast<double>((std::numeric_limits<uint64_t>::max)())) && (u == static_cast<uint64_t>(d))
1145 Если (IsInt64())
1146   Объявляет — int64_t i = GetInt64();
1147   Объявляет — volatile double d = static_cast<double>(i);
1148   Возвращает (d >= static_cast<double>((std::numeric_limits<int64_t>::min)())) && (d < static_cast<double>((std::numeric_limits<int64_t>::max)())) && (i == static_cast<int64_t>(d))
1152 Возвращает true
```

<a id="sym-1898329"></a>

## GenericValue::IsFloat

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1156 · function

```
bool GenericValue::IsFloat() const
```

AST · строки 1156–1161

```
1157 Если ((data_.f.flags & kDoubleFlag) == 0)
1158   Возвращает false
1159 Объявляет — double d = GetDouble();
1160 Возвращает d >= -3.4028234e38 && d <= 3.4028234e38
```

<a id="sym-1898330"></a>

## GenericValue::IsLosslessFloat

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1163 · function

```
bool GenericValue::IsLosslessFloat() const
```

AST · строки 1163–1171

```
1164 Если (!IsNumber())
1164   Возвращает false
1165 Объявляет — double a = GetDouble();
1166 Если (a < static_cast<double>(-(std::numeric_limits<float>::max)()) || a > static_cast<double>((std::numeric_limits<float>::max)()))
1168   Возвращает false
1169 Объявляет — double b = static_cast<double>(static_cast<float>(a));
1170 Возвращает a >= b && a <= b
```

<a id="sym-1898331"></a>

## GenericValue::SetNull

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1178 · function

```
GenericValue & GenericValue::SetNull()
```

Границы Ctags · строки 1178–1178

```
1178 Вызывает this->~GenericValue()
1178 Операция — new (this) GenericValue()
1178 Возвращает *this
```

<a id="sym-1898332"></a>

## GenericValue::GetBool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1185 · function

```
bool GenericValue::GetBool() const
```

AST · строки 1185–1185

```
1185 Вызывает RAPIDJSON_ASSERT(IsBool())
1185 Возвращает data_.f.flags == kTrueFlag
```

<a id="sym-1898333"></a>

## GenericValue::SetBool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1188 · function

```
GenericValue & GenericValue::SetBool(bool b)
```

Границы Ctags · строки 1188–1188

```
1188 Вызывает this->~GenericValue()
1188 Операция — new (this) GenericValue(b)
1188 Возвращает *this
```

<a id="sym-1898334"></a>

## GenericValue::SetObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1197 · function

```
GenericValue & GenericValue::SetObject()
```

Границы Ctags · строки 1197–1197

```
1197 Вызывает this->~GenericValue()
1197 Операция — new (this) GenericValue(kObjectType)
1197 Возвращает *this
```

<a id="sym-1898335"></a>

## GenericValue::MemberCount

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1200 · function

```
SizeType GenericValue::MemberCount() const
```

AST · строки 1200–1200

```
1200 Вызывает RAPIDJSON_ASSERT(IsObject())
1200 Возвращает data_.o.size
```

<a id="sym-1898336"></a>

## GenericValue::MemberCapacity

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1203 · function

```
SizeType GenericValue::MemberCapacity() const
```

AST · строки 1203–1203

```
1203 Вызывает RAPIDJSON_ASSERT(IsObject())
1203 Возвращает data_.o.capacity
```

<a id="sym-1898337"></a>

## GenericValue::ObjectEmpty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1206 · function

```
bool GenericValue::ObjectEmpty() const
```

AST · строки 1206–1206

```
1206 Вызывает RAPIDJSON_ASSERT(IsObject())
1206 Возвращает data_.o.size == 0
```

<a id="sym-1898338"></a>

## GenericValue::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1218 · function

```
GenericValue::operator [](T * name)
```

Границы Ctags · строки 1218–1221

```
1219 Объявляет — GenericValue n(StringRef(name));
1220 Возвращает (*this)[n]
```

<a id="sym-1898339"></a>

## GenericValue::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1223 · function

```
GenericValue::operator [](T * name) const
```

Границы Ctags · строки 1223–1223

```
1223 Возвращает const_cast<GenericValue&>(*this)[name]
```

<a id="sym-1898340"></a>

## GenericValue::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1235 · function

```
GenericValue & GenericValue::operator [](const GenericValue<Encoding,SourceAllocator> & name)
```

Границы Ctags · строки 1235–1265

```
1236 Объявляет — MemberIterator member = FindMember(name);
1237 Если (member != MemberEnd())
1238   Возвращает member->value
1239 Иначе
1240   Вызывает RAPIDJSON_ASSERT(false)
1242   Ветка препроцессора — #if RAPIDJSON_HAS_CXX11
1246     Объявляет — alignas(GenericValue) thread_local static char buffer[sizeof(GenericValue)];
1247     Возвращает *new (buffer) GenericValue()
1248     Ветка препроцессора — #elif defined(_MSC_VER) && _MSC_VER < 1900
1251       Объявляет — __declspec(thread) static char buffer[sizeof(GenericValue)];
1252       Возвращает *new (buffer) GenericValue()
1253       Ветка препроцессора — #elif defined(__GNUC__) || defined(__clang__)
1256         Объявляет — __thread static GenericValue buffer;
1257         Возвращает buffer
1258         Ветка препроцессора — #else
1261           Объявляет — static GenericValue buffer;
1262           Возвращает buffer
```

<a id="sym-1898341"></a>

## GenericValue::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1267 · function

```
const GenericValue & GenericValue::operator [](const GenericValue<Encoding,SourceAllocator> & name) const
```

Границы Ctags · строки 1267–1267

```
1267 Возвращает const_cast<GenericValue&>(*this)[name]
```

<a id="sym-1898342"></a>

## GenericValue::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1271 · function

```
GenericValue & GenericValue::operator [](const std::basic_string<Ch> & name)
```

Границы Ctags · строки 1271–1271

```
1271 Возвращает (*this)[GenericValue(StringRef(name))]
```

<a id="sym-1898343"></a>

## GenericValue::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1272 · function

```
const GenericValue & GenericValue::operator [](const std::basic_string<Ch> & name) const
```

Границы Ctags · строки 1272–1272

```
1272 Возвращает (*this)[GenericValue(StringRef(name))]
```

<a id="sym-1898344"></a>

## GenericValue::MemberBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1277 · function

```
ConstMemberIterator GenericValue::MemberBegin() const
```

AST · строки 1277–1277

```
1277 Вызывает RAPIDJSON_ASSERT(IsObject())
1277 Возвращает ConstMemberIterator(GetMembersPointer())
```

<a id="sym-1898345"></a>

## GenericValue::MemberEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1280 · function

```
ConstMemberIterator GenericValue::MemberEnd() const
```

AST · строки 1280–1280

```
1280 Вызывает RAPIDJSON_ASSERT(IsObject())
1280 Возвращает ConstMemberIterator(GetMembersPointer() + data_.o.size)
```

<a id="sym-1898346"></a>

## GenericValue::MemberBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1283 · function

```
MemberIterator GenericValue::MemberBegin()
```

AST · строки 1283–1283

```
1283 Вызывает RAPIDJSON_ASSERT(IsObject())
1283 Возвращает MemberIterator(GetMembersPointer())
```

<a id="sym-1898347"></a>

## GenericValue::MemberEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1286 · function

```
MemberIterator GenericValue::MemberEnd()
```

AST · строки 1286–1286

```
1286 Вызывает RAPIDJSON_ASSERT(IsObject())
1286 Возвращает MemberIterator(GetMembersPointer() + data_.o.size)
```

<a id="sym-1898348"></a>

## GenericValue::MemberReserve

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1294 · function

```
GenericValue & GenericValue::MemberReserve(SizeType newCapacity,Allocator & allocator)
```

Границы Ctags · строки 1294–1298

```
1295 Вызывает RAPIDJSON_ASSERT(IsObject())
1296 Вызывает DoReserveMembers(newCapacity, allocator)
1297 Возвращает *this
```

<a id="sym-1898349"></a>

## GenericValue::HasMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1308 · function

```
bool GenericValue::HasMember(const Ch * name) const
```

AST · строки 1308–1308

```
1308 Возвращает FindMember(name) != MemberEnd()
```

<a id="sym-1898350"></a>

## GenericValue::HasMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1319 · function

```
bool GenericValue::HasMember(const std::basic_string<Ch> & name) const
```

AST · строки 1319–1319

```
1319 Возвращает FindMember(name) != MemberEnd()
```

<a id="sym-1898351"></a>

## GenericValue::HasMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1332 · function

```
bool GenericValue::HasMember(const GenericValue<Encoding,SourceAllocator> & name) const
```

AST · строки 1332–1332

```
1332 Возвращает FindMember(name) != MemberEnd()
```

<a id="sym-1898352"></a>

## GenericValue::FindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1346 · function

```
MemberIterator GenericValue::FindMember(const Ch * name)
```

AST · строки 1346–1349

```
1347 Объявляет — GenericValue n(StringRef(name));
1348 Возвращает FindMember(n)
```

<a id="sym-1898353"></a>

## GenericValue::FindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1351 · function

```
ConstMemberIterator GenericValue::FindMember(const Ch * name) const
```

AST · строки 1351–1351

```
1351 Возвращает const_cast<GenericValue&>(*this).FindMember(name)
```

<a id="sym-1898354"></a>

## GenericValue::FindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1367 · function

```
MemberIterator GenericValue::FindMember(const GenericValue<Encoding,SourceAllocator> & name)
```

AST · строки 1367–1371

```
1368 Вызывает RAPIDJSON_ASSERT(IsObject())
1369 Вызывает RAPIDJSON_ASSERT(name.IsString())
1370 Возвращает DoFindMember(name)
```

<a id="sym-1898355"></a>

## GenericValue::FindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1372 · function

```
ConstMemberIterator GenericValue::FindMember(const GenericValue<Encoding,SourceAllocator> & name) const
```

AST · строки 1372–1372

```
1372 Возвращает const_cast<GenericValue&>(*this).FindMember(name)
```

<a id="sym-1898356"></a>

## GenericValue::FindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1382 · function

```
MemberIterator GenericValue::FindMember(const std::basic_string<Ch> & name)
```

AST · строки 1382–1382

```
1382 Возвращает FindMember(GenericValue(StringRef(name)))
```

<a id="sym-1898357"></a>

## GenericValue::FindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1383 · function

```
ConstMemberIterator GenericValue::FindMember(const std::basic_string<Ch> & name) const
```

AST · строки 1383–1383

```
1383 Возвращает FindMember(GenericValue(StringRef(name)))
```

<a id="sym-1898358"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1396 · function

```
GenericValue & GenericValue::AddMember(GenericValue & name,GenericValue & value,Allocator & allocator)
```

Границы Ctags · строки 1396–1401

```
1397 Вызывает RAPIDJSON_ASSERT(IsObject())
1398 Вызывает RAPIDJSON_ASSERT(name.IsString())
1399 Вызывает DoAddMember(name, value, allocator)
1400 Возвращает *this
```

<a id="sym-1898359"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1412 · function

```
GenericValue & GenericValue::AddMember(GenericValue & name,StringRefType value,Allocator & allocator)
```

Границы Ctags · строки 1412–1415

```
1413 Объявляет — GenericValue v(value);
1414 Возвращает AddMember(name, v, allocator)
```

<a id="sym-1898360"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1427 · function

```
GenericValue & GenericValue::AddMember(GenericValue & name,std::basic_string<Ch> & value,Allocator & allocator)
```

Границы Ctags · строки 1427–1430

```
1428 Объявляет — GenericValue v(value, allocator);
1429 Возвращает AddMember(name, v, allocator)
```

<a id="sym-1898361"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1452 · function

```
GenericValue::AddMember(GenericValue & name,T value,Allocator & allocator)
```

AST · строки 1452–1455

```
1453 Объявляет — GenericValue v(value);
1454 Возвращает AddMember(name, v, allocator)
```

<a id="sym-1898362"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1458 · function

```
GenericValue & GenericValue::AddMember(GenericValue && name,GenericValue && value,Allocator & allocator)
```

Возвращает результат AddMember с аргументами name, value, allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1458–1460

```
1459 Возвращает AddMember(name, value, allocator)
```

<a id="sym-1898363"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1461 · function

```
GenericValue & GenericValue::AddMember(GenericValue && name,GenericValue & value,Allocator & allocator)
```

Возвращает результат AddMember с аргументами name, value, allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1461–1463

```
1462 Возвращает AddMember(name, value, allocator)
```

<a id="sym-1898364"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1464 · function

```
GenericValue & GenericValue::AddMember(GenericValue & name,GenericValue && value,Allocator & allocator)
```

Возвращает результат AddMember с аргументами name, value, allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1464–1466

```
1465 Возвращает AddMember(name, value, allocator)
```

<a id="sym-1898365"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1467 · function

```
GenericValue & GenericValue::AddMember(StringRefType name,GenericValue && value,Allocator & allocator)
```

Границы Ctags · строки 1467–1470

```
1468 Объявляет — GenericValue n(name);
1469 Возвращает AddMember(n, value, allocator)
```

<a id="sym-1898366"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1484 · function

```
GenericValue & GenericValue::AddMember(StringRefType name,GenericValue & value,Allocator & allocator)
```

Границы Ctags · строки 1484–1487

```
1485 Объявляет — GenericValue n(name);
1486 Возвращает AddMember(n, value, allocator)
```

<a id="sym-1898367"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1498 · function

```
GenericValue & GenericValue::AddMember(StringRefType name,StringRefType value,Allocator & allocator)
```

Границы Ctags · строки 1498–1501

```
1499 Объявляет — GenericValue v(value);
1500 Возвращает AddMember(name, v, allocator)
```

<a id="sym-1898368"></a>

## GenericValue::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1522 · function

```
GenericValue::AddMember(StringRefType name,T value,Allocator & allocator)
```

AST · строки 1522–1525

```
1523 Объявляет — GenericValue n(name);
1524 Возвращает AddMember(n, value, allocator)
```

<a id="sym-1898369"></a>

## GenericValue::RemoveAllMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1531 · function

```
void GenericValue::RemoveAllMembers()
```

AST · строки 1531–1534

```
1532 Вызывает RAPIDJSON_ASSERT(IsObject())
1533 Вызывает DoClearMembers()
```

<a id="sym-1898370"></a>

## GenericValue::RemoveMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1544 · function

```
bool GenericValue::RemoveMember(const Ch * name)
```

AST · строки 1544–1547

```
1545 Объявляет — GenericValue n(StringRef(name));
1546 Возвращает RemoveMember(n)
```

<a id="sym-1898371"></a>

## GenericValue::RemoveMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1550 · function

```
bool GenericValue::RemoveMember(const std::basic_string<Ch> & name)
```

AST · строки 1550–1550

```
1550 Возвращает RemoveMember(GenericValue(StringRef(name)))
```

<a id="sym-1898372"></a>

## GenericValue::RemoveMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1554 · function

```
bool GenericValue::RemoveMember(const GenericValue<Encoding,SourceAllocator> & name)
```

AST · строки 1554–1562

```
1555 Объявляет — MemberIterator m = FindMember(name);
1556 Если (m != MemberEnd())
1557   Вызывает RemoveMember(m)
1558   Возвращает true
1560 Иначе
1561   Возвращает false
```

<a id="sym-1898373"></a>

## GenericValue::RemoveMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1572 · function

```
MemberIterator GenericValue::RemoveMember(MemberIterator m)
```

AST · строки 1572–1578

```
1573 Вызывает RAPIDJSON_ASSERT(IsObject())
1574 Вызывает RAPIDJSON_ASSERT(data_.o.size > 0)
1575 Вызывает RAPIDJSON_ASSERT(GetMembersPointer() != 0)
1576 Вызывает RAPIDJSON_ASSERT(m >= MemberBegin() && m < MemberEnd())
1577 Возвращает DoRemoveMember(m)
```

<a id="sym-1898374"></a>

## GenericValue::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1589 · function

```
MemberIterator GenericValue::EraseMember(ConstMemberIterator pos)
```

Возвращает результат EraseMember с аргументами pos, pos +1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1589–1591

```
1590 Возвращает EraseMember(pos, pos +1)
```

<a id="sym-1898375"></a>

## GenericValue::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1602 · function

```
MemberIterator GenericValue::EraseMember(ConstMemberIterator first,ConstMemberIterator last)
```

AST · строки 1602–1610

```
1603 Вызывает RAPIDJSON_ASSERT(IsObject())
1604 Вызывает RAPIDJSON_ASSERT(data_.o.size > 0)
1605 Вызывает RAPIDJSON_ASSERT(GetMembersPointer() != 0)
1606 Вызывает RAPIDJSON_ASSERT(first >= MemberBegin())
1607 Вызывает RAPIDJSON_ASSERT(first <= last)
1608 Вызывает RAPIDJSON_ASSERT(last <= MemberEnd())
1609 Возвращает DoEraseMembers(first, last)
```

<a id="sym-1898376"></a>

## GenericValue::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1617 · function

```
bool GenericValue::EraseMember(const Ch * name)
```

AST · строки 1617–1620

```
1618 Объявляет — GenericValue n(StringRef(name));
1619 Возвращает EraseMember(n)
```

<a id="sym-1898377"></a>

## GenericValue::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1623 · function

```
bool GenericValue::EraseMember(const std::basic_string<Ch> & name)
```

AST · строки 1623–1623

```
1623 Возвращает EraseMember(GenericValue(StringRef(name)))
```

<a id="sym-1898378"></a>

## GenericValue::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1627 · function

```
bool GenericValue::EraseMember(const GenericValue<Encoding,SourceAllocator> & name)
```

AST · строки 1627–1635

```
1628 Объявляет — MemberIterator m = FindMember(name);
1629 Если (m != MemberEnd())
1630   Вызывает EraseMember(m)
1631   Возвращает true
1633 Иначе
1634   Возвращает false
```

<a id="sym-1898379"></a>

## GenericValue::GetObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1637 · function

```
Object GenericValue::GetObject()
```

AST · строки 1637–1637

```
1637 Вызывает RAPIDJSON_ASSERT(IsObject())
1637 Возвращает Object(*this)
```

<a id="sym-1898380"></a>

## GenericValue::GetObj

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1638 · function

```
Object GenericValue::GetObj()
```

AST · строки 1638–1638

```
1638 Вызывает RAPIDJSON_ASSERT(IsObject())
1638 Возвращает Object(*this)
```

<a id="sym-1898381"></a>

## GenericValue::GetObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1639 · function

```
ConstObject GenericValue::GetObject() const
```

AST · строки 1639–1639

```
1639 Вызывает RAPIDJSON_ASSERT(IsObject())
1639 Возвращает ConstObject(*this)
```

<a id="sym-1898382"></a>

## GenericValue::GetObj

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1640 · function

```
ConstObject GenericValue::GetObj() const
```

AST · строки 1640–1640

```
1640 Вызывает RAPIDJSON_ASSERT(IsObject())
1640 Возвращает ConstObject(*this)
```

<a id="sym-1898383"></a>

## GenericValue::SetArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1649 · function

```
GenericValue & GenericValue::SetArray()
```

Границы Ctags · строки 1649–1649

```
1649 Вызывает this->~GenericValue()
1649 Операция — new (this) GenericValue(kArrayType)
1649 Возвращает *this
```

<a id="sym-1898384"></a>

## GenericValue::Size

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1652 · function

```
SizeType GenericValue::Size() const
```

AST · строки 1652–1652

```
1652 Вызывает RAPIDJSON_ASSERT(IsArray())
1652 Возвращает data_.a.size
```

<a id="sym-1898385"></a>

## GenericValue::Capacity

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1655 · function

```
SizeType GenericValue::Capacity() const
```

AST · строки 1655–1655

```
1655 Вызывает RAPIDJSON_ASSERT(IsArray())
1655 Возвращает data_.a.capacity
```

<a id="sym-1898386"></a>

## GenericValue::Empty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1658 · function

```
bool GenericValue::Empty() const
```

AST · строки 1658–1658

```
1658 Вызывает RAPIDJSON_ASSERT(IsArray())
1658 Возвращает data_.a.size == 0
```

<a id="sym-1898387"></a>

## GenericValue::Clear

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1664 · function

```
void GenericValue::Clear()
```

AST · строки 1664–1670

```
1665 Вызывает RAPIDJSON_ASSERT(IsArray())
1666 Объявляет — GenericValue* e = GetElementsPointer();
1667 Цикл — for (GenericValue* v = e; v != e + data_.a.size; ++v)
1668   Вызывает v->~GenericValue()
1669 Записывает в data_.a.size значение 0
```

<a id="sym-1898388"></a>

## GenericValue::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1677 · function

```
GenericValue & GenericValue::operator [](SizeType index)
```

Границы Ctags · строки 1677–1681

```
1678 Вызывает RAPIDJSON_ASSERT(IsArray())
1679 Вызывает RAPIDJSON_ASSERT(index < data_.a.size)
1680 Возвращает GetElementsPointer()[index]
```

<a id="sym-1898389"></a>

## GenericValue::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1682 · function

```
const GenericValue & GenericValue::operator [](SizeType index) const
```

Границы Ctags · строки 1682–1682

```
1682 Возвращает const_cast<GenericValue&>(*this)[index]
```

<a id="sym-1898390"></a>

## GenericValue::Begin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1686 · function

```
ValueIterator GenericValue::Begin()
```

AST · строки 1686–1686

```
1686 Вызывает RAPIDJSON_ASSERT(IsArray())
1686 Возвращает GetElementsPointer()
```

<a id="sym-1898391"></a>

## GenericValue::End

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1689 · function

```
ValueIterator GenericValue::End()
```

AST · строки 1689–1689

```
1689 Вызывает RAPIDJSON_ASSERT(IsArray())
1689 Возвращает GetElementsPointer() + data_.a.size
```

<a id="sym-1898392"></a>

## GenericValue::Begin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1692 · function

```
ConstValueIterator GenericValue::Begin() const
```

AST · строки 1692–1692

```
1692 Возвращает const_cast<GenericValue&>(*this).Begin()
```

<a id="sym-1898393"></a>

## GenericValue::End

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1695 · function

```
ConstValueIterator GenericValue::End() const
```

AST · строки 1695–1695

```
1695 Возвращает const_cast<GenericValue&>(*this).End()
```

<a id="sym-1898394"></a>

## GenericValue::Reserve

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1703 · function

```
GenericValue & GenericValue::Reserve(SizeType newCapacity,Allocator & allocator)
```

Границы Ctags · строки 1703–1710

```
1704 Вызывает RAPIDJSON_ASSERT(IsArray())
1705 Если (newCapacity > data_.a.capacity)
1706   Вызывает SetElementsPointer(reinterpret_cast<GenericValue*>(allocator.Realloc(GetElementsPointer(), data_.a.capacity * sizeof(GenericValue), newCapacity * sizeof(GenericValue))))
1707   Записывает в data_.a.capacity значение newCapacity
1709 Возвращает *this
```

<a id="sym-1898395"></a>

## GenericValue::PushBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1722 · function

```
GenericValue & GenericValue::PushBack(GenericValue & value,Allocator & allocator)
```

Границы Ctags · строки 1722–1728

```
1723 Вызывает RAPIDJSON_ASSERT(IsArray())
1724 Если (data_.a.size >= data_.a.capacity)
1725   Вызывает Reserve(data_.a.capacity == 0 ? kDefaultArrayCapacity : (data_.a.capacity + (data_.a.capacity + 1) / 2), allocator)
1726 Вызывает GetElementsPointer()[data_.a.size++].RawAssign(value)
1727 Возвращает *this
```

<a id="sym-1898396"></a>

## GenericValue::PushBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1731 · function

```
GenericValue & GenericValue::PushBack(GenericValue && value,Allocator & allocator)
```

Возвращает результат PushBack с аргументами value, allocator. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1731–1733

```
1732 Возвращает PushBack(value, allocator)
```

<a id="sym-1898397"></a>

## GenericValue::PushBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1745 · function

```
GenericValue & GenericValue::PushBack(StringRefType value,Allocator & allocator)
```

Границы Ctags · строки 1745–1747

```
1746 Возвращает (*this).template PushBack<StringRefType>(value, allocator)
```

<a id="sym-1898398"></a>

## GenericValue::PushBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1768 · function

```
GenericValue::PushBack(T value,Allocator & allocator)
```

AST · строки 1768–1771

```
1769 Объявляет — GenericValue v(value);
1770 Возвращает PushBack(v, allocator)
```

<a id="sym-1898399"></a>

## GenericValue::PopBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1777 · function

```
GenericValue & GenericValue::PopBack()
```

Границы Ctags · строки 1777–1782

```
1778 Вызывает RAPIDJSON_ASSERT(IsArray())
1779 Вызывает RAPIDJSON_ASSERT(!Empty())
1780 Вызывает GetElementsPointer()[--data_.a.size].~GenericValue()
1781 Возвращает *this
```

<a id="sym-1898400"></a>

## GenericValue::Erase

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1791 · function

```
ValueIterator GenericValue::Erase(ConstValueIterator pos)
```

Возвращает результат Erase с аргументами pos, pos + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1791–1793

```
1792 Возвращает Erase(pos, pos + 1)
```

<a id="sym-1898401"></a>

## GenericValue::Erase

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1803 · function

```
ValueIterator GenericValue::Erase(ConstValueIterator first,ConstValueIterator last)
```

AST · строки 1803–1816

```
1804 Вызывает RAPIDJSON_ASSERT(IsArray())
1805 Вызывает RAPIDJSON_ASSERT(data_.a.size > 0)
1806 Вызывает RAPIDJSON_ASSERT(GetElementsPointer() != 0)
1807 Вызывает RAPIDJSON_ASSERT(first >= Begin())
1808 Вызывает RAPIDJSON_ASSERT(first <= last)
1809 Вызывает RAPIDJSON_ASSERT(last <= End())
1810 Объявляет — ValueIterator pos = Begin() + (first - Begin());
1811 Цикл — for (ValueIterator itr = pos; itr != last; ++itr)
1812   Вызывает itr->~GenericValue()
1813 Вызывает std::memmove(static_cast<void*>(pos), last, static_cast<size_t>(End() - last) * sizeof(GenericValue))
1814 Обновляет data_.a.size операцией -= с static_cast<SizeType>(last - first)
1815 Возвращает pos
```

<a id="sym-1898402"></a>

## GenericValue::GetArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1818 · function

```
Array GenericValue::GetArray()
```

AST · строки 1818–1818

```
1818 Вызывает RAPIDJSON_ASSERT(IsArray())
1818 Возвращает Array(*this)
```

<a id="sym-1898403"></a>

## GenericValue::GetArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1819 · function

```
ConstArray GenericValue::GetArray() const
```

AST · строки 1819–1819

```
1819 Вызывает RAPIDJSON_ASSERT(IsArray())
1819 Возвращает ConstArray(*this)
```

<a id="sym-1898404"></a>

## GenericValue::GetInt

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1826 · function

```
int GenericValue::GetInt() const
```

AST · строки 1826–1826

```
1826 Вызывает RAPIDJSON_ASSERT(data_.f.flags & kIntFlag)
1826 Возвращает data_.n.i.i
```

<a id="sym-1898405"></a>

## GenericValue::GetUint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1827 · function

```
unsigned GenericValue::GetUint() const
```

AST · строки 1827–1827

```
1827 Вызывает RAPIDJSON_ASSERT(data_.f.flags & kUintFlag)
1827 Возвращает data_.n.u.u
```

<a id="sym-1898406"></a>

## GenericValue::GetInt64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1828 · function

```
int64_t GenericValue::GetInt64() const
```

AST · строки 1828–1828

```
1828 Вызывает RAPIDJSON_ASSERT(data_.f.flags & kInt64Flag)
1828 Возвращает data_.n.i64
```

<a id="sym-1898407"></a>

## GenericValue::GetUint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1829 · function

```
uint64_t GenericValue::GetUint64() const
```

AST · строки 1829–1829

```
1829 Вызывает RAPIDJSON_ASSERT(data_.f.flags & kUint64Flag)
1829 Возвращает data_.n.u64
```

<a id="sym-1898408"></a>

## GenericValue::GetDouble

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1834 · function

```
double GenericValue::GetDouble() const
```

AST · строки 1834–1841

```
1835 Вызывает RAPIDJSON_ASSERT(IsNumber())
1836 Если ((data_.f.flags & kDoubleFlag) != 0)
1836   Возвращает data_.n.d
1837 Если ((data_.f.flags & kIntFlag) != 0)
1837   Возвращает data_.n.i.i
1838 Если ((data_.f.flags & kUintFlag) != 0)
1838   Возвращает data_.n.u.u
1839 Если ((data_.f.flags & kInt64Flag) != 0)
1839   Возвращает static_cast<double>(data_.n.i64)
1840 Вызывает RAPIDJSON_ASSERT((data_.f.flags & kUint64Flag) != 0)
1840 Возвращает static_cast<double>(data_.n.u64)
```

<a id="sym-1898409"></a>

## GenericValue::GetFloat

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1846 · function

```
float GenericValue::GetFloat() const
```

AST · строки 1846–1848

```
1847 Возвращает static_cast<float>(GetDouble())
```

<a id="sym-1898410"></a>

## GenericValue::SetInt

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1850 · function

```
GenericValue & GenericValue::SetInt(int i)
```

Границы Ctags · строки 1850–1850

```
1850 Вызывает this->~GenericValue()
1850 Операция — new (this) GenericValue(i)
1850 Возвращает *this
```

<a id="sym-1898411"></a>

## GenericValue::SetUint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1851 · function

```
GenericValue & GenericValue::SetUint(unsigned u)
```

Границы Ctags · строки 1851–1851

```
1851 Вызывает this->~GenericValue()
1851 Операция — new (this) GenericValue(u)
1851 Возвращает *this
```

<a id="sym-1898412"></a>

## GenericValue::SetInt64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1852 · function

```
GenericValue & GenericValue::SetInt64(int64_t i64)
```

Границы Ctags · строки 1852–1852

```
1852 Вызывает this->~GenericValue()
1852 Операция — new (this) GenericValue(i64)
1852 Возвращает *this
```

<a id="sym-1898413"></a>

## GenericValue::SetUint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1853 · function

```
GenericValue & GenericValue::SetUint64(uint64_t u64)
```

Границы Ctags · строки 1853–1853

```
1853 Вызывает this->~GenericValue()
1853 Операция — new (this) GenericValue(u64)
1853 Возвращает *this
```

<a id="sym-1898414"></a>

## GenericValue::SetDouble

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1854 · function

```
GenericValue & GenericValue::SetDouble(double d)
```

Границы Ctags · строки 1854–1854

```
1854 Вызывает this->~GenericValue()
1854 Операция — new (this) GenericValue(d)
1854 Возвращает *this
```

<a id="sym-1898415"></a>

## GenericValue::SetFloat

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1855 · function

```
GenericValue & GenericValue::SetFloat(float f)
```

Границы Ctags · строки 1855–1855

```
1855 Вызывает this->~GenericValue()
1855 Операция — new (this) GenericValue(static_cast<double>(f))
1855 Возвращает *this
```

<a id="sym-1898416"></a>

## GenericValue::GetString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1862 · function

```
const Ch * GenericValue::GetString() const
```

AST · строки 1862–1862

```
1862 Вызывает RAPIDJSON_ASSERT(IsString())
1862 Возвращает DataString(data_)
```

<a id="sym-1898417"></a>

## GenericValue::GetStringLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1867 · function

```
SizeType GenericValue::GetStringLength() const
```

AST · строки 1867–1867

```
1867 Вызывает RAPIDJSON_ASSERT(IsString())
1867 Возвращает DataStringLength(data_)
```

<a id="sym-1898418"></a>

## GenericValue::SetString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1877 · function

```
GenericValue & GenericValue::SetString(const Ch * s,SizeType length)
```

Границы Ctags · строки 1877–1877

```
1877 Возвращает SetString(StringRef(s, length))
```

<a id="sym-1898419"></a>

## GenericValue::SetString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1884 · function

```
GenericValue & GenericValue::SetString(StringRefType s)
```

Границы Ctags · строки 1884–1884

```
1884 Вызывает this->~GenericValue()
1884 Вызывает SetStringRaw(s)
1884 Возвращает *this
```

<a id="sym-1898420"></a>

## GenericValue::SetString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1894 · function

```
GenericValue & GenericValue::SetString(const Ch * s,SizeType length,Allocator & allocator)
```

Границы Ctags · строки 1894–1894

```
1894 Возвращает SetString(StringRef(s, length), allocator)
```

<a id="sym-1898421"></a>

## GenericValue::SetString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1902 · function

```
GenericValue & GenericValue::SetString(const Ch * s,Allocator & allocator)
```

Границы Ctags · строки 1902–1902

```
1902 Возвращает SetString(StringRef(s), allocator)
```

<a id="sym-1898422"></a>

## GenericValue::SetString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1910 · function

```
GenericValue & GenericValue::SetString(StringRefType s,Allocator & allocator)
```

Границы Ctags · строки 1910–1910

```
1910 Вызывает this->~GenericValue()
1910 Вызывает SetStringRaw(s, allocator)
1910 Возвращает *this
```

<a id="sym-1898423"></a>

## GenericValue::SetString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1920 · function

```
GenericValue & GenericValue::SetString(const std::basic_string<Ch> & s,Allocator & allocator)
```

Границы Ctags · строки 1920–1920

```
1920 Возвращает SetString(StringRef(s), allocator)
```

<a id="sym-1898424"></a>

## GenericValue::Is

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1933 · function

```
bool GenericValue::Is() const
```

AST · строки 1933–1933

```
1933 Возвращает internal::TypeHelper<ValueType, T>::Is(*this)
```

<a id="sym-1898425"></a>

## GenericValue::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1936 · function

```
T GenericValue::Get() const
```

AST · строки 1936–1936

```
1936 Возвращает internal::TypeHelper<ValueType, T>::Get(*this)
```

<a id="sym-1898426"></a>

## GenericValue::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1939 · function

```
T GenericValue::Get()
```

AST · строки 1939–1939

```
1939 Возвращает internal::TypeHelper<ValueType, T>::Get(*this)
```

<a id="sym-1898427"></a>

## GenericValue::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1942 · function

```
ValueType & GenericValue::Set(const T & data)
```

Границы Ctags · строки 1942–1942

```
1942 Возвращает internal::TypeHelper<ValueType, T>::Set(*this, data)
```

<a id="sym-1898428"></a>

## GenericValue::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1945 · function

```
ValueType & GenericValue::Set(const T & data,AllocatorType & allocator)
```

Границы Ctags · строки 1945–1945

```
1945 Возвращает internal::TypeHelper<ValueType, T>::Set(*this, data, allocator)
```

<a id="sym-1898429"></a>

## GenericValue::Accept

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 1957 · function

```
bool GenericValue::Accept(Handler & handler) const
```

AST · строки 1957–1994

```
1958 Выбор ветви — switch(GetType())
1959   Ветка kNullType
1959     Возвращает handler.Null()
1960   Ветка kFalseType
1960     Возвращает handler.Bool(false)
1961   Ветка kTrueType
1961     Возвращает handler.Bool(true)
1963   Ветка kObjectType
1964     Если (RAPIDJSON_UNLIKELY(!handler.StartObject()))
1965       Возвращает false
1966     Цикл — for (ConstMemberIterator m = MemberBegin(); m != MemberEnd(); ++m)
1967       Вызывает RAPIDJSON_ASSERT(m->name.IsString())
1968       Если (RAPIDJSON_UNLIKELY(!handler.Key(m->name.GetString(), m->name.GetStringLength(), (m->name.data_.f.flags & kCopyFlag) != 0)))
1969         Возвращает false
1970       Если (RAPIDJSON_UNLIKELY(!m->value.Accept(handler)))
1971         Возвращает false
1973     Возвращает handler.EndObject(data_.o.size)
1975   Ветка kArrayType
1976     Если (RAPIDJSON_UNLIKELY(!handler.StartArray()))
1977       Возвращает false
1978     Цикл — for (ConstValueIterator v = Begin(); v != End(); ++v)
1979       Если (RAPIDJSON_UNLIKELY(!v->Accept(handler)))
1980         Возвращает false
1981     Возвращает handler.EndArray(data_.a.size)
1983   Ветка kStringType
1984     Возвращает handler.String(GetString(), GetStringLength(), (data_.f.flags & kCopyFlag) != 0)
1986   Ветка default
1987     Вызывает RAPIDJSON_ASSERT(GetType() == kNumberType)
1988     Если (IsDouble())
1988       Возвращает handler.Double(data_.n.d)
1989     Иначе
1989       Если (IsInt())
1989         Возвращает handler.Int(data_.n.i.i)
1990       Иначе
1990         Если (IsUint())
1990           Возвращает handler.Uint(data_.n.u.u)
1991         Иначе
1991           Если (IsInt64())
1991             Возвращает handler.Int64(data_.n.i64)
1992           Иначе
1992             Возвращает handler.Uint64(data_.n.u64)
```

<a id="sym-1898430"></a>

## GenericValue::ShortString::Usable

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2064 · function

```
bool GenericValue::ShortString::Usable(SizeType len)
```

AST · строки 2064–2064

```
2064 Возвращает (MaxSize >= len)
```

<a id="sym-1898431"></a>

## GenericValue::ShortString::SetLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2065 · function

```
void GenericValue::ShortString::SetLength(SizeType len)
```

AST · строки 2065–2065

```
2065 Записывает в str[LenPos] значение static_cast<Ch>(MaxSize - len)
```

<a id="sym-1898432"></a>

## GenericValue::ShortString::GetLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2066 · function

```
SizeType GenericValue::ShortString::GetLength() const
```

AST · строки 2066–2066

```
2066 Возвращает static_cast<SizeType>(MaxSize - str[LenPos])
```

<a id="sym-1898433"></a>

## GenericValue::DataString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2116 · function

```
RAPIDJSON_FORCEINLINE const Ch * GenericValue::DataString(const Data & data)
```

AST · строки 2116–2118

```
2117 Возвращает (data.f.flags & kInlineStrFlag) ? data.ss.str : RAPIDJSON_GETPOINTER(Ch, data.s.str)
```

<a id="sym-1898434"></a>

## GenericValue::DataStringLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2119 · function

```
RAPIDJSON_FORCEINLINE SizeType GenericValue::DataStringLength(const Data & data)
```

AST · строки 2119–2121

```
2120 Возвращает (data.f.flags & kInlineStrFlag) ? data.ss.GetLength() : data.s.length
```

<a id="sym-1898435"></a>

## GenericValue::GetStringPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2123 · function

```
RAPIDJSON_FORCEINLINE const Ch * GenericValue::GetStringPointer() const
```

Возвращает результат RAPIDJSON_GETPOINTER с аргументами Ch, data_.s.str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2123–2123

```
2123 Возвращает RAPIDJSON_GETPOINTER(Ch, data_.s.str)
```

<a id="sym-1898436"></a>

## GenericValue::SetStringPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2124 · function

```
RAPIDJSON_FORCEINLINE const Ch * GenericValue::SetStringPointer(const Ch * str)
```

Возвращает результат RAPIDJSON_SETPOINTER с аргументами Ch, data_.s.str, str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2124–2124

```
2124 Возвращает RAPIDJSON_SETPOINTER(Ch, data_.s.str, str)
```

<a id="sym-1898437"></a>

## GenericValue::GetElementsPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2125 · function

```
RAPIDJSON_FORCEINLINE GenericValue * GenericValue::GetElementsPointer() const
```

Возвращает результат RAPIDJSON_GETPOINTER с аргументами GenericValue, data_.a.elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2125–2125

```
2125 Возвращает RAPIDJSON_GETPOINTER(GenericValue, data_.a.elements)
```

<a id="sym-1898438"></a>

## GenericValue::SetElementsPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2126 · function

```
RAPIDJSON_FORCEINLINE GenericValue * GenericValue::SetElementsPointer(GenericValue * elements)
```

Возвращает результат RAPIDJSON_SETPOINTER с аргументами GenericValue, data_.a.elements, elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2126–2126

```
2126 Возвращает RAPIDJSON_SETPOINTER(GenericValue, data_.a.elements, elements)
```

<a id="sym-1898439"></a>

## GenericValue::GetMembersPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2127 · function

```
RAPIDJSON_FORCEINLINE Member * GenericValue::GetMembersPointer() const
```

Возвращает результат RAPIDJSON_GETPOINTER с аргументами Member, data_.o.members. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2127–2127

```
2127 Возвращает RAPIDJSON_GETPOINTER(Member, data_.o.members)
```

<a id="sym-1898440"></a>

## GenericValue::SetMembersPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2128 · function

```
RAPIDJSON_FORCEINLINE Member * GenericValue::SetMembersPointer(Member * members)
```

Возвращает результат RAPIDJSON_SETPOINTER с аргументами Member, data_.o.members, members. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2128–2128

```
2128 Возвращает RAPIDJSON_SETPOINTER(Member, data_.o.members, members)
```

<a id="sym-1898441"></a>

## GenericValue::MapTraits::Less::operator ()

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2134 · function

```
bool GenericValue::MapTraits::Less::operator ()(const Data & s1,const Data & s2) const
```

AST · строки 2134–2138

```
2135 Объявляет — SizeType n1 = DataStringLength(s1), n2 = DataStringLength(s2);
2136 Объявляет — int cmp = std::memcmp(DataString(s1), DataString(s2), sizeof(Ch) * (n1 < n2 ? n1 : n2));
2137 Возвращает cmp < 0 || (cmp == 0 && n1 < n2)
```

<a id="sym-1898442"></a>

## GenericValue::GetMapLayoutSize

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2157 · function

```
RAPIDJSON_FORCEINLINE size_t GenericValue::GetMapLayoutSize(SizeType capacity)
```

AST · строки 2157–2162

```
2158 Возвращает RAPIDJSON_ALIGN(sizeof(Map*)) + RAPIDJSON_ALIGN(sizeof(SizeType)) + RAPIDJSON_ALIGN(capacity * sizeof(Member)) + capacity * sizeof(MapIterator)
```

<a id="sym-1898443"></a>

## GenericValue::GetMapCapacity

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2164 · function

```
RAPIDJSON_FORCEINLINE SizeType & GenericValue::GetMapCapacity(Map * & map)
```

Границы Ctags · строки 2164–2167

```
2165 Возвращает *reinterpret_cast<SizeType*>(reinterpret_cast<uintptr_t>(&map) + RAPIDJSON_ALIGN(sizeof(Map*)))
```

<a id="sym-1898444"></a>

## GenericValue::GetMapMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2169 · function

```
RAPIDJSON_FORCEINLINE Member * GenericValue::GetMapMembers(Map * & map)
```

AST · строки 2169–2173

```
2170 Возвращает reinterpret_cast<Member*>(reinterpret_cast<uintptr_t>(&map) + RAPIDJSON_ALIGN(sizeof(Map*)) + RAPIDJSON_ALIGN(sizeof(SizeType)))
```

<a id="sym-1898445"></a>

## GenericValue::GetMapIterators

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2175 · function

```
RAPIDJSON_FORCEINLINE MapIterator * GenericValue::GetMapIterators(Map * & map)
```

Границы Ctags · строки 2175–2180

```
2176 Возвращает reinterpret_cast<MapIterator*>(reinterpret_cast<uintptr_t>(&map) + RAPIDJSON_ALIGN(sizeof(Map*)) + RAPIDJSON_ALIGN(sizeof(SizeType)) + RAPIDJSON_ALIGN(GetMapCapacity(map) * sizeof(Member)))
```

<a id="sym-1898446"></a>

## GenericValue::GetMap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2182 · function

```
RAPIDJSON_FORCEINLINE Map * & GenericValue::GetMap(Member * members)
```

Границы Ctags · строки 2182–2187

```
2183 Вызывает RAPIDJSON_ASSERT(members != 0)
2184 Возвращает *reinterpret_cast<Map**>(reinterpret_cast<uintptr_t>(members) - RAPIDJSON_ALIGN(sizeof(SizeType)) - RAPIDJSON_ALIGN(sizeof(Map*)))
```

<a id="sym-1898447"></a>

## GenericValue::DropMapIterator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2190 · function

```
RAPIDJSON_FORCEINLINE MapIterator GenericValue::DropMapIterator(MapIterator & rhs)
```

AST · строки 2190–2198

```
2191 Ветка препроцессора — #if RAPIDJSON_HAS_CXX11
2192   Объявляет — MapIterator ret = std::move(rhs);
2193   Ветка препроцессора — #else
2194     Объявляет — MapIterator ret = rhs;
2196 Вызывает rhs.~MapIterator()
2197 Возвращает ret
```

<a id="sym-1898448"></a>

## GenericValue::DoReallocMap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2200 · function

```
Map * & GenericValue::DoReallocMap(Map ** oldMap,SizeType newCapacity,Allocator & allocator)
```

Границы Ctags · строки 2200–2220

```
2201 Объявляет — Map **newMap = static_cast<Map**>(allocator.Malloc(GetMapLayoutSize(newCapacity)));
2202 Записывает в GetMapCapacity(*newMap) значение newCapacity
2203 Если (!oldMap)
2204   Записывает в *newMap значение new (allocator.Malloc(sizeof(Map))) Map(MapLess(), allocator)
2206 Иначе
2207   Записывает в *newMap значение *oldMap
2208   Объявляет — size_t count = (*oldMap)->size();
2209   Вызывает std::memcpy(static_cast<void*>(GetMapMembers(*newMap)), static_cast<void*>(GetMapMembers(*oldMap)), count * sizeof(Member))
2212   Объявляет — MapIterator *oldIt = GetMapIterators(*oldMap), *newIt = GetMapIterators(*newMap);
2214   Цикл с условием — while (count--)
2215     Операция — new (&newIt[count]) MapIterator(DropMapIterator(oldIt[count]))
2217   Вызывает Allocator::Free(oldMap)
2219 Возвращает *newMap
```

<a id="sym-1898449"></a>

## GenericValue::DoAllocMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2222 · function

```
RAPIDJSON_FORCEINLINE Member * GenericValue::DoAllocMembers(SizeType capacity,Allocator & allocator)
```

AST · строки 2222–2224

```
2223 Возвращает GetMapMembers(DoReallocMap(0, capacity, allocator))
```

<a id="sym-1898450"></a>

## GenericValue::DoReserveMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2226 · function

```
void GenericValue::DoReserveMembers(SizeType newCapacity,Allocator & allocator)
```

AST · строки 2226–2235

```
2227 Объявляет — ObjectData& o = data_.o;
2228 Если (newCapacity > o.capacity)
2229   Объявляет — Member* oldMembers = GetMembersPointer();
2230   Объявляет — Map **oldMap = oldMembers ? &GetMap(oldMembers) : 0, *&newMap = DoReallocMap(oldMap, newCapacity, allocator);
2232   Вызывает RAPIDJSON_SETPOINTER(Member, o.members, GetMapMembers(newMap))
2233   Записывает в o.capacity значение newCapacity
```

<a id="sym-1898451"></a>

## GenericValue::DoFindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2238 · function

```
MemberIterator GenericValue::DoFindMember(const GenericValue<Encoding,SourceAllocator> & name)
```

AST · строки 2238–2247

```
2239 Если (Member* members = GetMembersPointer())
2240   Объявляет — Map* &map = GetMap(members);
2241   Объявляет — MapIterator mit = map->find(reinterpret_cast<const Data&>(name.data_));
2242   Если (mit != map->end())
2243     Возвращает MemberIterator(&members[mit->second])
2246 Возвращает MemberEnd()
```

<a id="sym-1898452"></a>

## GenericValue::DoClearMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2249 · function

```
void GenericValue::DoClearMembers()
```

AST · строки 2249–2259

```
2250 Если (Member* members = GetMembersPointer())
2251   Объявляет — Map* &map = GetMap(members);
2252   Объявляет — MapIterator* mit = GetMapIterators(map);
2253   Цикл — for (SizeType i = 0; i < data_.o.size; i++)
2254     Вызывает map->erase(DropMapIterator(mit[i]))
2255     Вызывает members[i].~Member()
2257   Записывает в data_.o.size значение 0
```

<a id="sym-1898453"></a>

## GenericValue::DoFreeMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2261 · function

```
void GenericValue::DoFreeMembers()
```

AST · строки 2261–2273

```
2262 Если (Member* members = GetMembersPointer())
2263   Вызывает GetMap(members)->~Map()
2264   Цикл — for (SizeType i = 0; i < data_.o.size; i++)
2265     Вызывает members[i].~Member()
2267   Если (Allocator::kNeedFree)
2268     Объявляет — Map** map = &GetMap(members);
2269     Вызывает Allocator::Free(*map)
2270     Вызывает Allocator::Free(map)
```

<a id="sym-1898454"></a>

## GenericValue::DoAllocMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2277 · function

```
RAPIDJSON_FORCEINLINE Member * GenericValue::DoAllocMembers(SizeType capacity,Allocator & allocator)
```

AST · строки 2277–2279

```
2278 Возвращает Malloc<Member>(allocator, capacity)
```

<a id="sym-1898455"></a>

## GenericValue::DoReserveMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2281 · function

```
void GenericValue::DoReserveMembers(SizeType newCapacity,Allocator & allocator)
```

AST · строки 2281–2288

```
2282 Объявляет — ObjectData& o = data_.o;
2283 Если (newCapacity > o.capacity)
2284   Объявляет — Member* newMembers = Realloc<Member>(allocator, GetMembersPointer(), o.capacity, newCapacity);
2285   Вызывает RAPIDJSON_SETPOINTER(Member, o.members, newMembers)
2286   Записывает в o.capacity значение newCapacity
```

<a id="sym-1898456"></a>

## GenericValue::DoFindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2291 · function

```
MemberIterator GenericValue::DoFindMember(const GenericValue<Encoding,SourceAllocator> & name)
```

AST · строки 2291–2297

```
2292 Объявляет — MemberIterator member = MemberBegin();
2293 Цикл — for ( ; member != MemberEnd(); ++member)
2294   Если (name.StringEqual(member->name))
2295     Выходит из ближайшего цикла или switch — break;
2296 Возвращает member
```

<a id="sym-1898457"></a>

## GenericValue::DoClearMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2299 · function

```
void GenericValue::DoClearMembers()
```

AST · строки 2299–2303

```
2300 Цикл — for (MemberIterator m = MemberBegin(); m != MemberEnd(); ++m)
2301   Вызывает m->~Member()
2302 Записывает в data_.o.size значение 0
```

<a id="sym-1898458"></a>

## GenericValue::DoFreeMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2305 · function

```
void GenericValue::DoFreeMembers()
```

AST · строки 2305–2309

```
2306 Цикл — for (MemberIterator m = MemberBegin(); m != MemberEnd(); ++m)
2307   Вызывает m->~Member()
2308 Вызывает Allocator::Free(GetMembersPointer())
```

<a id="sym-1898459"></a>

## GenericValue::DoAddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2313 · function

```
void GenericValue::DoAddMember(GenericValue & name,GenericValue & value,Allocator & allocator)
```

AST · строки 2313–2327

```
2314 Объявляет — ObjectData& o = data_.o;
2315 Если (o.size >= o.capacity)
2316   Вызывает DoReserveMembers(o.capacity ? (o.capacity + (o.capacity + 1) / 2) : kDefaultObjectCapacity, allocator)
2317 Объявляет — Member* members = GetMembersPointer();
2318 Объявляет — Member* m = members + o.size;
2319 Вызывает m->name.RawAssign(name)
2320 Вызывает m->value.RawAssign(value)
2321 Ветка препроцессора — #if RAPIDJSON_USE_MEMBERSMAP
2322   Объявляет — Map* &map = GetMap(members);
2323   Объявляет — MapIterator* mit = GetMapIterators(map);
2324   Операция — new (&mit[o.size]) MapIterator(map->insert(MapPair(m->name.data_, o.size)))
2326 Операция — ++o.size
```

<a id="sym-1898460"></a>

## GenericValue::DoRemoveMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2329 · function

```
MemberIterator GenericValue::DoRemoveMember(MemberIterator m)
```

AST · строки 2329–2351

```
2330 Объявляет — ObjectData& o = data_.o;
2331 Объявляет — Member* members = GetMembersPointer();
2332 Ветка препроцессора — #if RAPIDJSON_USE_MEMBERSMAP
2333   Объявляет — Map* &map = GetMap(members);
2334   Объявляет — MapIterator* mit = GetMapIterators(map);
2335   Объявляет — SizeType mpos = static_cast<SizeType>(&*m - members);
2336   Вызывает map->erase(DropMapIterator(mit[mpos]))
2338 Объявляет — MemberIterator last(members + (o.size - 1));
2339 Если (o.size > 1 && m != last)
2340   Ветка препроцессора — #if RAPIDJSON_USE_MEMBERSMAP
2341     Операция — new (&mit[mpos]) MapIterator(DropMapIterator(mit[&*last - members]))
2342     Записывает в mit[mpos]->second значение mpos
2344   Записывает в *m значение *last
2346 Иначе
2347   Вызывает m->~Member()
2349 Операция — --o.size
2350 Возвращает m
```

<a id="sym-1898461"></a>

## GenericValue::DoEraseMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2353 · function

```
MemberIterator GenericValue::DoEraseMembers(ConstMemberIterator first,ConstMemberIterator last)
```

AST · строки 2353–2385

```
2354 Объявляет — ObjectData& o = data_.o;
2355 Объявляет — MemberIterator beg = MemberBegin(), pos = beg + (first - beg), end = MemberEnd();
2358 Ветка препроцессора — #if RAPIDJSON_USE_MEMBERSMAP
2359   Объявляет — Map* &map = GetMap(GetMembersPointer());
2360   Объявляет — MapIterator* mit = GetMapIterators(map);
2362 Цикл — for (MemberIterator itr = pos; itr != last; ++itr)
2363   Ветка препроцессора — #if RAPIDJSON_USE_MEMBERSMAP
2364     Вызывает map->erase(DropMapIterator(mit[itr - beg]))
2366   Вызывает itr->~Member()
2368 Ветка препроцессора — #if RAPIDJSON_USE_MEMBERSMAP
2369   Если (first != last)
2371     Объявляет — MemberIterator next = pos + (last - first);
2372     Цикл — for (MemberIterator itr = pos; next != end; ++itr, ++next)
2373       Вызывает std::memcpy(static_cast<void*>(&*itr), &*next, sizeof(Member))
2374       Объявляет — SizeType mpos = static_cast<SizeType>(itr - beg);
2375       Операция — new (&mit[mpos]) MapIterator(DropMapIterator(mit[next - beg]))
2376       Записывает в mit[mpos]->second значение mpos
2379   Ветка препроцессора — #else
2380     Вызывает std::memmove(static_cast<void*>(&*pos), &*last, static_cast<size_t>(end - last) * sizeof(Member))
2383 Обновляет o.size операцией -= с static_cast<SizeType>(last - first)
2384 Возвращает pos
```

<a id="sym-1898462"></a>

## GenericValue::DoCopyMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2388 · function

```
void GenericValue::DoCopyMembers(const GenericValue<Encoding,SourceAllocator> & rhs,Allocator & allocator,bool copyConstStrings)
```

AST · строки 2388–2408

```
2389 Вызывает RAPIDJSON_ASSERT(rhs.GetType() == kObjectType)
2391 Записывает в data_.f.flags значение kObjectFlag
2392 Объявляет — SizeType count = rhs.data_.o.size;
2393 Объявляет — Member* lm = DoAllocMembers(count, allocator);
2394 Объявляет — const typename GenericValue<Encoding,SourceAllocator>::Member* rm = rhs.GetMembersPointer();
2395 Ветка препроцессора — #if RAPIDJSON_USE_MEMBERSMAP
2396   Объявляет — Map* &map = GetMap(lm);
2397   Объявляет — MapIterator* mit = GetMapIterators(map);
2399 Цикл — for (SizeType i = 0; i < count; i++)
2400   Операция — new (&lm[i].name) GenericValue(rm[i].name, allocator, copyConstStrings)
2401   Операция — new (&lm[i].value) GenericValue(rm[i].value, allocator, copyConstStrings)
2402   Ветка препроцессора — #if RAPIDJSON_USE_MEMBERSMAP
2403     Операция — new (&mit[i]) MapIterator(map->insert(MapPair(lm[i].name.data_, i)))
2406 Записывает в data_.o.size значение data_.o.capacity = count
2407 Вызывает SetMembersPointer(lm)
```

<a id="sym-1898463"></a>

## GenericValue::SetArrayRaw

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2411 · function

```
void GenericValue::SetArrayRaw(GenericValue * values,SizeType count,Allocator & allocator)
```

AST · строки 2411–2421

```
2412 Записывает в data_.f.flags значение kArrayFlag
2413 Если (count)
2414   Объявляет — GenericValue* e = static_cast<GenericValue*>(allocator.Malloc(count * sizeof(GenericValue)));
2415   Вызывает SetElementsPointer(e)
2416   Вызывает std::memcpy(static_cast<void*>(e), values, count * sizeof(GenericValue))
2418 Иначе
2419   Вызывает SetElementsPointer(0)
2420 Записывает в data_.a.size значение data_.a.capacity = count
```

<a id="sym-1898464"></a>

## GenericValue::SetObjectRaw

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2424 · function

```
void GenericValue::SetObjectRaw(Member * members,SizeType count,Allocator & allocator)
```

AST · строки 2424–2441

```
2425 Записывает в data_.f.flags значение kObjectFlag
2426 Если (count)
2427   Объявляет — Member* m = DoAllocMembers(count, allocator);
2428   Вызывает SetMembersPointer(m)
2429   Вызывает std::memcpy(static_cast<void*>(m), members, count * sizeof(Member))
2430   Ветка препроцессора — #if RAPIDJSON_USE_MEMBERSMAP
2431     Объявляет — Map* &map = GetMap(m);
2432     Объявляет — MapIterator* mit = GetMapIterators(map);
2433     Цикл — for (SizeType i = 0; i < count; i++)
2434       Операция — new (&mit[i]) MapIterator(map->insert(MapPair(m[i].name.data_, i)))
2438 Иначе
2439   Вызывает SetMembersPointer(0)
2440 Записывает в data_.o.size значение data_.o.capacity = count
```

<a id="sym-1898465"></a>

## GenericValue::SetStringRaw

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2444 · function

```
void GenericValue::SetStringRaw(StringRefType s)
```

AST · строки 2444–2448

```
2445 Записывает в data_.f.flags значение kConstStringFlag
2446 Вызывает SetStringPointer(s)
2447 Записывает в data_.s.length значение s.length
```

<a id="sym-1898466"></a>

## GenericValue::SetStringRaw

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2451 · function

```
void GenericValue::SetStringRaw(StringRefType s,Allocator & allocator)
```

AST · строки 2451–2465

```
2452 Объявляет — Ch* str = 0;
2453 Если (ShortString::Usable(s.length))
2454   Записывает в data_.f.flags значение kShortStringFlag
2455   Вызывает data_.ss.SetLength(s.length)
2456   Записывает в str значение data_.ss.str
2457 Иначе
2458   Записывает в data_.f.flags значение kCopyStringFlag
2459   Записывает в data_.s.length значение s.length
2460   Записывает в str значение static_cast<Ch *>(allocator.Malloc((s.length + 1) * sizeof(Ch)))
2461   Вызывает SetStringPointer(str)
2463 Вызывает std::memcpy(str, s, s.length * sizeof(Ch))
2464 Записывает в str[s.length] значение '\0'
```

<a id="sym-1898467"></a>

## GenericValue::RawAssign

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2468 · function

```
void GenericValue::RawAssign(GenericValue & rhs)
```

AST · строки 2468–2472

```
2469 Записывает в data_ значение rhs.data_
2471 Записывает в rhs.data_.f.flags значение kNullFlag
```

<a id="sym-1898468"></a>

## GenericValue::StringEqual

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2475 · function

```
bool GenericValue::StringEqual(const GenericValue<Encoding,SourceAllocator> & rhs) const
```

AST · строки 2475–2488

```
2476 Вызывает RAPIDJSON_ASSERT(IsString())
2477 Вызывает RAPIDJSON_ASSERT(rhs.IsString())
2479 Объявляет — const SizeType len1 = GetStringLength();
2480 Объявляет — const SizeType len2 = rhs.GetStringLength();
2481 Если (len1 != len2)
2481   Возвращает false
2483 Объявляет — const Ch* const str1 = GetString();
2484 Объявляет — const Ch* const str2 = rhs.GetString();
2485 Если (str1 == str2)
2485   Возвращает true
2487 Возвращает (std::memcmp(str1, str2, sizeof(Ch) * len1) == 0)
```

<a id="sym-1898469"></a>

## GenericDocument::GenericDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2522 · function

```
GenericDocument::GenericDocument(Type type,Allocator * allocator=0,size_t stackCapacity=kDefaultStackCapacity,StackAllocator * stackAllocator=0)
```

AST · строки 2522–2527

```
2522 Инициализирует — : GenericValue<Encoding, Allocator>(type), allocator_(allocator), ownAllocator_(0), stack_(stackAllocator, stackCapacity), parseResult_()
2525 Если (!allocator_)
2526   Записывает в ownAllocator_ значение allocator_ = RAPIDJSON_NEW(Allocator)()
```

<a id="sym-1898470"></a>

## GenericDocument::GenericDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2535 · function

```
GenericDocument::GenericDocument(Allocator * allocator=0,size_t stackCapacity=kDefaultStackCapacity,StackAllocator * stackAllocator=0)
```

AST · строки 2535–2540

```
2535 Инициализирует — : allocator_(allocator), ownAllocator_(0), stack_(stackAllocator, stackCapacity), parseResult_()
2538 Если (!allocator_)
2539   Записывает в ownAllocator_ значение allocator_ = RAPIDJSON_NEW(Allocator)()
```

<a id="sym-1898471"></a>

## GenericDocument::GenericDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2544 · function

```
GenericDocument::GenericDocument(GenericDocument && rhs)
```

AST · строки 2544–2554

```
2545 Инициализирует — : ValueType(std::forward<ValueType>(rhs)), // explicit cast to avoid prohibited move from Document allocator_(rhs.allocator_), ownAllocator_(rhs.ownAllocator_), stack_(std::move(rhs.stack_)), parseResult_(rhs.parseResult_)
2551 Записывает в rhs.allocator_ значение 0
2552 Записывает в rhs.ownAllocator_ значение 0
2553 Записывает в rhs.parseResult_ значение ParseResult()
```

<a id="sym-1898472"></a>

## GenericDocument::~GenericDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2557 · function

```
GenericDocument::~GenericDocument()
```

AST · строки 2557–2566

```
2562 Если (ownAllocator_)
2563   Вызывает ValueType::SetNull()
2565 Вызывает Destroy()
```

<a id="sym-1898473"></a>

## GenericDocument::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2570 · function

```
GenericDocument & GenericDocument::operator =(GenericDocument && rhs)
```

Границы Ctags · строки 2570–2589

```
2574 Вызывает ValueType::operator=(std::forward<ValueType>(rhs))
2577 Вызывает Destroy()
2579 Записывает в allocator_ значение rhs.allocator_
2580 Записывает в ownAllocator_ значение rhs.ownAllocator_
2581 Записывает в stack_ значение std::move(rhs.stack_)
2582 Записывает в parseResult_ значение rhs.parseResult_
2584 Записывает в rhs.allocator_ значение 0
2585 Записывает в rhs.ownAllocator_ значение 0
2586 Записывает в rhs.parseResult_ значение ParseResult()
2588 Возвращает *this
```

<a id="sym-1898474"></a>

## GenericDocument::Swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2598 · function

```
GenericDocument & GenericDocument::Swap(GenericDocument & rhs)
```

Границы Ctags · строки 2598–2605

```
2599 Вызывает ValueType::Swap(rhs)
2600 Вызывает stack_.Swap(rhs.stack_)
2601 Вызывает internal::Swap(allocator_, rhs.allocator_)
2602 Вызывает internal::Swap(ownAllocator_, rhs.ownAllocator_)
2603 Вызывает internal::Swap(parseResult_, rhs.parseResult_)
2604 Возвращает *this
```

<a id="sym-1898475"></a>

## swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2623 · function

```
void swap(GenericDocument & a,GenericDocument & b)
```

Передаёт управление a.Swap с аргументами b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2623–2623

```
2623 Вызывает a.Swap(b)
```

<a id="sym-1898476"></a>

## GenericDocument::Populate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2631 · function

```
GenericDocument & GenericDocument::Populate(Generator & g)
```

Границы Ctags · строки 2631–2638

```
2632 Объявляет — ClearStackOnExit scope(*this);
2633 Если (g(*this))
2634   Вызывает RAPIDJSON_ASSERT(stack_.GetSize() == sizeof(ValueType))
2635   Вызывает ValueType::operator=(*stack_.template Pop<ValueType>(1))
2637 Возвращает *this
```

<a id="sym-1898477"></a>

## GenericDocument::ParseStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2651 · function

```
GenericDocument & GenericDocument::ParseStream(InputStream & is)
```

Границы Ctags · строки 2651–2661

```
2652 Объявляет — GenericReader<SourceEncoding, Encoding, StackAllocator> reader( stack_.HasAllocator() ? &stack_.GetAllocator() : 0);
2654 Объявляет — ClearStackOnExit scope(*this);
2655 Записывает в parseResult_ значение reader.template Parse<parseFlags>(is, *this)
2656 Если (parseResult_)
2657   Вызывает RAPIDJSON_ASSERT(stack_.GetSize() == sizeof(ValueType))
2658   Вызывает ValueType::operator=(*stack_.template Pop<ValueType>(1))
2660 Возвращает *this
```

<a id="sym-1898478"></a>

## GenericDocument::ParseStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2670 · function

```
GenericDocument & GenericDocument::ParseStream(InputStream & is)
```

Границы Ctags · строки 2670–2672

```
2671 Возвращает ParseStream<parseFlags, Encoding, InputStream>(is)
```

<a id="sym-1898479"></a>

## GenericDocument::ParseStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2680 · function

```
GenericDocument & GenericDocument::ParseStream(InputStream & is)
```

Границы Ctags · строки 2680–2682

```
2681 Возвращает ParseStream<kParseDefaultFlags, Encoding, InputStream>(is)
```

<a id="sym-1898480"></a>

## GenericDocument::ParseInsitu

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2694 · function

```
GenericDocument & GenericDocument::ParseInsitu(Ch * str)
```

Границы Ctags · строки 2694–2697

```
2695 Объявляет — GenericInsituStringStream<Encoding> s(str);
2696 Возвращает ParseStream<parseFlags | kParseInsituFlag>(s)
```

<a id="sym-1898481"></a>

## GenericDocument::ParseInsitu

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2703 · function

```
GenericDocument & GenericDocument::ParseInsitu(Ch * str)
```

Границы Ctags · строки 2703–2705

```
2704 Возвращает ParseInsitu<kParseDefaultFlags>(str)
```

<a id="sym-1898482"></a>

## GenericDocument::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2717 · function

```
GenericDocument & GenericDocument::Parse(const typename SourceEncoding::Ch * str)
```

Границы Ctags · строки 2717–2721

```
2718 Вызывает RAPIDJSON_ASSERT(!(parseFlags & kParseInsituFlag))
2719 Объявляет — GenericStringStream<SourceEncoding> s(str);
2720 Возвращает ParseStream<parseFlags, SourceEncoding>(s)
```

<a id="sym-1898483"></a>

## GenericDocument::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2728 · function

```
GenericDocument & GenericDocument::Parse(const Ch * str)
```

Границы Ctags · строки 2728–2730

```
2729 Возвращает Parse<parseFlags, Encoding>(str)
```

<a id="sym-1898484"></a>

## GenericDocument::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2735 · function

```
GenericDocument & GenericDocument::Parse(const Ch * str)
```

Границы Ctags · строки 2735–2737

```
2736 Возвращает Parse<kParseDefaultFlags>(str)
```

<a id="sym-1898485"></a>

## GenericDocument::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2740 · function

```
GenericDocument & GenericDocument::Parse(const typename SourceEncoding::Ch * str,size_t length)
```

Границы Ctags · строки 2740–2746

```
2741 Вызывает RAPIDJSON_ASSERT(!(parseFlags & kParseInsituFlag))
2742 Объявляет — MemoryStream ms(reinterpret_cast<const char*>(str), length * sizeof(typename SourceEncoding::Ch));
2743 Объявляет — EncodedInputStream<SourceEncoding, MemoryStream> is(ms);
2744 Вызывает ParseStream<parseFlags, SourceEncoding>(is)
2745 Возвращает *this
```

<a id="sym-1898486"></a>

## GenericDocument::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2749 · function

```
GenericDocument & GenericDocument::Parse(const Ch * str,size_t length)
```

Границы Ctags · строки 2749–2751

```
2750 Возвращает Parse<parseFlags, Encoding>(str, length)
```

<a id="sym-1898487"></a>

## GenericDocument::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2753 · function

```
GenericDocument & GenericDocument::Parse(const Ch * str,size_t length)
```

Границы Ctags · строки 2753–2755

```
2754 Возвращает Parse<kParseDefaultFlags>(str, length)
```

<a id="sym-1898488"></a>

## GenericDocument::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2759 · function

```
GenericDocument & GenericDocument::Parse(const std::basic_string<typename SourceEncoding::Ch> & str)
```

Границы Ctags · строки 2759–2762

```
2761 Возвращает Parse<parseFlags, SourceEncoding>(str.c_str())
```

<a id="sym-1898489"></a>

## GenericDocument::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2765 · function

```
GenericDocument & GenericDocument::Parse(const std::basic_string<Ch> & str)
```

Границы Ctags · строки 2765–2767

```
2766 Возвращает Parse<parseFlags, Encoding>(str.c_str())
```

<a id="sym-1898490"></a>

## GenericDocument::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2769 · function

```
GenericDocument & GenericDocument::Parse(const std::basic_string<Ch> & str)
```

Границы Ctags · строки 2769–2771

```
2770 Возвращает Parse<kParseDefaultFlags>(str)
```

<a id="sym-1898491"></a>

## GenericDocument::HasParseError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2780 · function

```
bool GenericDocument::HasParseError() const
```

Возвращает результат parseResult_.IsError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2780–2780

```
2780 Возвращает parseResult_.IsError()
```

<a id="sym-1898492"></a>

## GenericDocument::GetParseError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2783 · function

```
ParseErrorCode GenericDocument::GetParseError() const
```

Возвращает результат parseResult_.Code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2783–2783

```
2783 Возвращает parseResult_.Code()
```

<a id="sym-1898493"></a>

## GenericDocument::GetErrorOffset

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2786 · function

```
size_t GenericDocument::GetErrorOffset() const
```

Возвращает результат parseResult_.Offset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2786–2786

```
2786 Возвращает parseResult_.Offset()
```

<a id="sym-1898494"></a>

## GenericDocument::operator ParseResult

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2800 · function

```
GenericDocument::operator ParseResult() const
```

Границы Ctags · строки 2800–2800

```
2800 Возвращает parseResult_
```

<a id="sym-1898495"></a>

## GenericDocument::GetAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2804 · function

```
Allocator & GenericDocument::GetAllocator()
```

Границы Ctags · строки 2804–2807

```
2805 Вызывает RAPIDJSON_ASSERT(allocator_)
2806 Возвращает *allocator_
```

<a id="sym-1898496"></a>

## GenericDocument::GetStackCapacity

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2810 · function

```
size_t GenericDocument::GetStackCapacity() const
```

Возвращает результат stack_.GetCapacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2810–2810

```
2810 Возвращает stack_.GetCapacity()
```

<a id="sym-1898497"></a>

## GenericDocument::ClearStackOnExit::ClearStackOnExit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2815 · function

```
GenericDocument::ClearStackOnExit::ClearStackOnExit(GenericDocument & d)
```

AST · строки 2815–2815

```
2815 Инициализирует — : d_(d)
2815 Пустое тело функции.
```

<a id="sym-1898498"></a>

## GenericDocument::ClearStackOnExit::~ClearStackOnExit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2816 · function

```
GenericDocument::ClearStackOnExit::~ClearStackOnExit()
```

Передаёт управление d_.ClearStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2816–2816

```
2816 Вызывает d_.ClearStack()
```

<a id="sym-1898499"></a>

## GenericDocument::ClearStackOnExit::ClearStackOnExit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2818 · prototype

```
GenericDocument::ClearStackOnExit::ClearStackOnExit(const ClearStackOnExit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898500"></a>

## GenericDocument::ClearStackOnExit::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2819 · prototype

```
ClearStackOnExit & GenericDocument::ClearStackOnExit::operator =(const ClearStackOnExit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898501"></a>

## GenericDocument::Null

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2829 · function

```
bool GenericDocument::Null()
```

AST · строки 2829–2829

```
2829 Операция — new (stack_.template Push<ValueType>()) ValueType()
2829 Возвращает true
```

<a id="sym-1898502"></a>

## GenericDocument::Bool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2830 · function

```
bool GenericDocument::Bool(bool b)
```

AST · строки 2830–2830

```
2830 Операция — new (stack_.template Push<ValueType>()) ValueType(b)
2830 Возвращает true
```

<a id="sym-1898503"></a>

## GenericDocument::Int

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2831 · function

```
bool GenericDocument::Int(int i)
```

AST · строки 2831–2831

```
2831 Операция — new (stack_.template Push<ValueType>()) ValueType(i)
2831 Возвращает true
```

<a id="sym-1898504"></a>

## GenericDocument::Uint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2832 · function

```
bool GenericDocument::Uint(unsigned i)
```

AST · строки 2832–2832

```
2832 Операция — new (stack_.template Push<ValueType>()) ValueType(i)
2832 Возвращает true
```

<a id="sym-1898505"></a>

## GenericDocument::Int64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2833 · function

```
bool GenericDocument::Int64(int64_t i)
```

AST · строки 2833–2833

```
2833 Операция — new (stack_.template Push<ValueType>()) ValueType(i)
2833 Возвращает true
```

<a id="sym-1898506"></a>

## GenericDocument::Uint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2834 · function

```
bool GenericDocument::Uint64(uint64_t i)
```

AST · строки 2834–2834

```
2834 Операция — new (stack_.template Push<ValueType>()) ValueType(i)
2834 Возвращает true
```

<a id="sym-1898507"></a>

## GenericDocument::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2835 · function

```
bool GenericDocument::Double(double d)
```

AST · строки 2835–2835

```
2835 Операция — new (stack_.template Push<ValueType>()) ValueType(d)
2835 Возвращает true
```

<a id="sym-1898508"></a>

## GenericDocument::RawNumber

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2837 · function

```
bool GenericDocument::RawNumber(const Ch * str,SizeType length,bool copy)
```

AST · строки 2837–2843

```
2838 Если (copy)
2839   Операция — new (stack_.template Push<ValueType>()) ValueType(str, length, GetAllocator())
2840 Иначе
2841   Операция — new (stack_.template Push<ValueType>()) ValueType(str, length)
2842 Возвращает true
```

<a id="sym-1898509"></a>

## GenericDocument::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2845 · function

```
bool GenericDocument::String(const Ch * str,SizeType length,bool copy)
```

AST · строки 2845–2851

```
2846 Если (copy)
2847   Операция — new (stack_.template Push<ValueType>()) ValueType(str, length, GetAllocator())
2848 Иначе
2849   Операция — new (stack_.template Push<ValueType>()) ValueType(str, length)
2850 Возвращает true
```

<a id="sym-1898510"></a>

## GenericDocument::StartObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2853 · function

```
bool GenericDocument::StartObject()
```

AST · строки 2853–2853

```
2853 Операция — new (stack_.template Push<ValueType>()) ValueType(kObjectType)
2853 Возвращает true
```

<a id="sym-1898511"></a>

## GenericDocument::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2855 · function

```
bool GenericDocument::Key(const Ch * str,SizeType length,bool copy)
```

Возвращает результат String с аргументами str, length, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2855–2855

```
2855 Возвращает String(str, length, copy)
```

<a id="sym-1898512"></a>

## GenericDocument::EndObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2857 · function

```
bool GenericDocument::EndObject(SizeType memberCount)
```

AST · строки 2857–2861

```
2858 Объявляет — typename ValueType::Member* members = stack_.template Pop<typename ValueType::Member>(memberCount);
2859 Вызывает stack_.template Top<ValueType>()->SetObjectRaw(members, memberCount, GetAllocator())
2860 Возвращает true
```

<a id="sym-1898513"></a>

## GenericDocument::StartArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2863 · function

```
bool GenericDocument::StartArray()
```

AST · строки 2863–2863

```
2863 Операция — new (stack_.template Push<ValueType>()) ValueType(kArrayType)
2863 Возвращает true
```

<a id="sym-1898514"></a>

## GenericDocument::EndArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2865 · function

```
bool GenericDocument::EndArray(SizeType elementCount)
```

AST · строки 2865–2869

```
2866 Объявляет — ValueType* elements = stack_.template Pop<ValueType>(elementCount);
2867 Вызывает stack_.template Top<ValueType>()->SetArrayRaw(elements, elementCount, GetAllocator())
2868 Возвращает true
```

<a id="sym-1898515"></a>

## GenericDocument::GenericDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2873 · prototype

```
GenericDocument::GenericDocument(const GenericDocument &)
```

Комментарий исходника

```
! Prohibit copying
```

<a id="sym-1898516"></a>

## GenericDocument::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2875 · prototype

```
GenericDocument & GenericDocument::operator =(const GenericDocument &)
```

Комментарий исходника

```
! Prohibit assignment
```

<a id="sym-1898517"></a>

## GenericDocument::ClearStack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2877 · function

```
void GenericDocument::ClearStack()
```

AST · строки 2877–2884

```
2878 Если (Allocator::kNeedFree)
2879   Цикл с условием — while (stack_.GetSize() > 0) // Here assumes all elements in stack array are GenericValue (Member is actually 2 GenericValue objects)
2880     Вызывает (stack_.template Pop<ValueType>(1))->~ValueType()
2881 Иначе
2882   Вызывает stack_.Clear()
2883 Вызывает stack_.ShrinkToFit()
```

<a id="sym-1898518"></a>

## GenericDocument::Destroy

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2886 · function

```
void GenericDocument::Destroy()
```

Передаёт управление RAPIDJSON_DELETE с аргументами ownAllocator_. Сам вызов записан как отдельная инструкция.

AST · строки 2886–2888

```
2887 Вызывает RAPIDJSON_DELETE(ownAllocator_)
```

<a id="sym-1898519"></a>

## GenericArray::GenericArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2921 · function

```
GenericArray::GenericArray(const GenericArray & rhs)
```

AST · строки 2921–2921

```
2921 Инициализирует — : value_(rhs.value_)
2921 Пустое тело функции.
```

<a id="sym-1898520"></a>

## GenericArray::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2922 · function

```
GenericArray & GenericArray::operator =(const GenericArray & rhs)
```

Границы Ctags · строки 2922–2922

```
2922 Записывает в value_ значение rhs.value_
2922 Возвращает *this
```

<a id="sym-1898521"></a>

## GenericArray::~GenericArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2923 · function

```
GenericArray::~GenericArray()
```

AST · строки 2923–2923

```
2923 Пустое тело функции.
```

<a id="sym-1898522"></a>

## GenericArray::operator ValueType&

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2925 · function

```
GenericArray::operator ValueType&() const
```

Границы Ctags · строки 2925–2925

```
2925 Возвращает value_
```

<a id="sym-1898523"></a>

## GenericArray::Size

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2926 · function

```
SizeType GenericArray::Size() const
```

Возвращает результат value_.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2926–2926

```
2926 Возвращает value_.Size()
```

<a id="sym-1898524"></a>

## GenericArray::Capacity

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2927 · function

```
SizeType GenericArray::Capacity() const
```

Возвращает результат value_.Capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2927–2927

```
2927 Возвращает value_.Capacity()
```

<a id="sym-1898525"></a>

## GenericArray::Empty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2928 · function

```
bool GenericArray::Empty() const
```

Возвращает результат value_.Empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2928–2928

```
2928 Возвращает value_.Empty()
```

<a id="sym-1898526"></a>

## GenericArray::Clear

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2929 · function

```
void GenericArray::Clear() const
```

Передаёт управление value_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2929–2929

```
2929 Вызывает value_.Clear()
```

<a id="sym-1898527"></a>

## GenericArray::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2930 · function

```
ValueType & GenericArray::operator [](SizeType index) const
```

Возвращает результат индексирования value_ значением index. Проверка допустимости индекса внутри оператора [] зависит от типа value_.

Границы Ctags · строки 2930–2930

```
2930 Возвращает value_[index]
```

<a id="sym-1898528"></a>

## GenericArray::Begin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2931 · function

```
ValueIterator GenericArray::Begin() const
```

Возвращает результат value_.Begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2931–2931

```
2931 Возвращает value_.Begin()
```

<a id="sym-1898529"></a>

## GenericArray::End

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2932 · function

```
ValueIterator GenericArray::End() const
```

Возвращает результат value_.End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2932–2932

```
2932 Возвращает value_.End()
```

<a id="sym-1898530"></a>

## GenericArray::Reserve

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2933 · function

```
GenericArray GenericArray::Reserve(SizeType newCapacity,AllocatorType & allocator) const
```

AST · строки 2933–2933

```
2933 Вызывает value_.Reserve(newCapacity, allocator)
2933 Возвращает *this
```

<a id="sym-1898531"></a>

## GenericArray::PushBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2934 · function

```
GenericArray GenericArray::PushBack(ValueType & value,AllocatorType & allocator) const
```

AST · строки 2934–2934

```
2934 Вызывает value_.PushBack(value, allocator)
2934 Возвращает *this
```

<a id="sym-1898532"></a>

## GenericArray::PushBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2936 · function

```
GenericArray GenericArray::PushBack(ValueType && value,AllocatorType & allocator) const
```

AST · строки 2936–2936

```
2936 Вызывает value_.PushBack(value, allocator)
2936 Возвращает *this
```

<a id="sym-1898533"></a>

## GenericArray::PushBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2938 · function

```
GenericArray GenericArray::PushBack(StringRefType value,AllocatorType & allocator) const
```

AST · строки 2938–2938

```
2938 Вызывает value_.PushBack(value, allocator)
2938 Возвращает *this
```

<a id="sym-1898534"></a>

## GenericArray::PushBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2939 · function

```
GenericArray::PushBack(T value,AllocatorType & allocator) const
```

AST · строки 2939–2939

```
2939 Вызывает value_.PushBack(value, allocator)
2939 Возвращает *this
```

<a id="sym-1898535"></a>

## GenericArray::PopBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2940 · function

```
GenericArray GenericArray::PopBack() const
```

AST · строки 2940–2940

```
2940 Вызывает value_.PopBack()
2940 Возвращает *this
```

<a id="sym-1898536"></a>

## GenericArray::Erase

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2941 · function

```
ValueIterator GenericArray::Erase(ConstValueIterator pos) const
```

Возвращает результат value_.Erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2941–2941

```
2941 Возвращает value_.Erase(pos)
```

<a id="sym-1898537"></a>

## GenericArray::Erase

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2942 · function

```
ValueIterator GenericArray::Erase(ConstValueIterator first,ConstValueIterator last) const
```

Возвращает результат value_.Erase с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2942–2942

```
2942 Возвращает value_.Erase(first, last)
```

<a id="sym-1898538"></a>

## GenericArray::begin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2945 · function

```
ValueIterator GenericArray::begin() const
```

Возвращает результат value_.Begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2945–2945

```
2945 Возвращает value_.Begin()
```

<a id="sym-1898539"></a>

## GenericArray::end

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2946 · function

```
ValueIterator GenericArray::end() const
```

Возвращает результат value_.End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2946–2946

```
2946 Возвращает value_.End()
```

<a id="sym-1898540"></a>

## GenericArray::GenericArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2950 · prototype

```
GenericArray::GenericArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1898541"></a>

## GenericArray::GenericArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2951 · function

```
GenericArray::GenericArray(ValueType & value)
```

AST · строки 2951–2951

```
2951 Инициализирует — : value_(value)
2951 Пустое тело функции.
```

<a id="sym-1898542"></a>

## GenericObject::GenericObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2977 · function

```
GenericObject::GenericObject(const GenericObject & rhs)
```

AST · строки 2977–2977

```
2977 Инициализирует — : value_(rhs.value_)
2977 Пустое тело функции.
```

<a id="sym-1898543"></a>

## GenericObject::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2978 · function

```
GenericObject & GenericObject::operator =(const GenericObject & rhs)
```

Границы Ctags · строки 2978–2978

```
2978 Записывает в value_ значение rhs.value_
2978 Возвращает *this
```

<a id="sym-1898544"></a>

## GenericObject::~GenericObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2979 · function

```
GenericObject::~GenericObject()
```

AST · строки 2979–2979

```
2979 Пустое тело функции.
```

<a id="sym-1898545"></a>

## GenericObject::operator ValueType&

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2981 · function

```
GenericObject::operator ValueType&() const
```

Границы Ctags · строки 2981–2981

```
2981 Возвращает value_
```

<a id="sym-1898546"></a>

## GenericObject::MemberCount

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2982 · function

```
SizeType GenericObject::MemberCount() const
```

Возвращает результат value_.MemberCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2982–2982

```
2982 Возвращает value_.MemberCount()
```

<a id="sym-1898547"></a>

## GenericObject::MemberCapacity

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2983 · function

```
SizeType GenericObject::MemberCapacity() const
```

Возвращает результат value_.MemberCapacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2983–2983

```
2983 Возвращает value_.MemberCapacity()
```

<a id="sym-1898548"></a>

## GenericObject::ObjectEmpty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2984 · function

```
bool GenericObject::ObjectEmpty() const
```

Возвращает результат value_.ObjectEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2984–2984

```
2984 Возвращает value_.ObjectEmpty()
```

<a id="sym-1898549"></a>

## GenericObject::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2985 · function

```
ValueType & GenericObject::operator [](T * name) const
```

Возвращает результат индексирования value_ значением name. Проверка допустимости индекса внутри оператора [] зависит от типа value_.

Границы Ctags · строки 2985–2985

```
2985 Возвращает value_[name]
```

<a id="sym-1898550"></a>

## GenericObject::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2986 · function

```
ValueType & GenericObject::operator [](const GenericValue<EncodingType,SourceAllocator> & name) const
```

Возвращает результат индексирования value_ значением name. Проверка допустимости индекса внутри оператора [] зависит от типа value_.

Границы Ctags · строки 2986–2986

```
2986 Возвращает value_[name]
```

<a id="sym-1898551"></a>

## GenericObject::operator []

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2988 · function

```
ValueType & GenericObject::operator [](const std::basic_string<Ch> & name) const
```

Возвращает результат индексирования value_ значением name. Проверка допустимости индекса внутри оператора [] зависит от типа value_.

Границы Ctags · строки 2988–2988

```
2988 Возвращает value_[name]
```

<a id="sym-1898552"></a>

## GenericObject::MemberBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2990 · function

```
MemberIterator GenericObject::MemberBegin() const
```

Возвращает результат value_.MemberBegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2990–2990

```
2990 Возвращает value_.MemberBegin()
```

<a id="sym-1898553"></a>

## GenericObject::MemberEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2991 · function

```
MemberIterator GenericObject::MemberEnd() const
```

Возвращает результат value_.MemberEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2991–2991

```
2991 Возвращает value_.MemberEnd()
```

<a id="sym-1898554"></a>

## GenericObject::MemberReserve

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2992 · function

```
GenericObject GenericObject::MemberReserve(SizeType newCapacity,AllocatorType & allocator) const
```

AST · строки 2992–2992

```
2992 Вызывает value_.MemberReserve(newCapacity, allocator)
2992 Возвращает *this
```

<a id="sym-1898555"></a>

## GenericObject::HasMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2993 · function

```
bool GenericObject::HasMember(const Ch * name) const
```

Возвращает результат value_.HasMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2993–2993

```
2993 Возвращает value_.HasMember(name)
```

<a id="sym-1898556"></a>

## GenericObject::HasMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2995 · function

```
bool GenericObject::HasMember(const std::basic_string<Ch> & name) const
```

Возвращает результат value_.HasMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2995–2995

```
2995 Возвращает value_.HasMember(name)
```

<a id="sym-1898557"></a>

## GenericObject::HasMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2997 · function

```
bool GenericObject::HasMember(const GenericValue<EncodingType,SourceAllocator> & name) const
```

Возвращает результат value_.HasMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2997–2997

```
2997 Возвращает value_.HasMember(name)
```

<a id="sym-1898558"></a>

## GenericObject::FindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2998 · function

```
MemberIterator GenericObject::FindMember(const Ch * name) const
```

Возвращает результат value_.FindMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2998–2998

```
2998 Возвращает value_.FindMember(name)
```

<a id="sym-1898559"></a>

## GenericObject::FindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 2999 · function

```
MemberIterator GenericObject::FindMember(const GenericValue<EncodingType,SourceAllocator> & name) const
```

Возвращает результат value_.FindMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2999–2999

```
2999 Возвращает value_.FindMember(name)
```

<a id="sym-1898560"></a>

## GenericObject::FindMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3001 · function

```
MemberIterator GenericObject::FindMember(const std::basic_string<Ch> & name) const
```

Возвращает результат value_.FindMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3001–3001

```
3001 Возвращает value_.FindMember(name)
```

<a id="sym-1898561"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3003 · function

```
GenericObject GenericObject::AddMember(ValueType & name,ValueType & value,AllocatorType & allocator) const
```

AST · строки 3003–3003

```
3003 Вызывает value_.AddMember(name, value, allocator)
3003 Возвращает *this
```

<a id="sym-1898562"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3004 · function

```
GenericObject GenericObject::AddMember(ValueType & name,StringRefType value,AllocatorType & allocator) const
```

AST · строки 3004–3004

```
3004 Вызывает value_.AddMember(name, value, allocator)
3004 Возвращает *this
```

<a id="sym-1898563"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3006 · function

```
GenericObject GenericObject::AddMember(ValueType & name,std::basic_string<Ch> & value,AllocatorType & allocator) const
```

AST · строки 3006–3006

```
3006 Вызывает value_.AddMember(name, value, allocator)
3006 Возвращает *this
```

<a id="sym-1898564"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3008 · function

```
GenericObject::AddMember(ValueType & name,T value,AllocatorType & allocator) const
```

AST · строки 3008–3008

```
3008 Вызывает value_.AddMember(name, value, allocator)
3008 Возвращает *this
```

<a id="sym-1898565"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3010 · function

```
GenericObject GenericObject::AddMember(ValueType && name,ValueType && value,AllocatorType & allocator) const
```

AST · строки 3010–3010

```
3010 Вызывает value_.AddMember(name, value, allocator)
3010 Возвращает *this
```

<a id="sym-1898566"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3011 · function

```
GenericObject GenericObject::AddMember(ValueType && name,ValueType & value,AllocatorType & allocator) const
```

AST · строки 3011–3011

```
3011 Вызывает value_.AddMember(name, value, allocator)
3011 Возвращает *this
```

<a id="sym-1898567"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3012 · function

```
GenericObject GenericObject::AddMember(ValueType & name,ValueType && value,AllocatorType & allocator) const
```

AST · строки 3012–3012

```
3012 Вызывает value_.AddMember(name, value, allocator)
3012 Возвращает *this
```

<a id="sym-1898568"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3013 · function

```
GenericObject GenericObject::AddMember(StringRefType name,ValueType && value,AllocatorType & allocator) const
```

AST · строки 3013–3013

```
3013 Вызывает value_.AddMember(name, value, allocator)
3013 Возвращает *this
```

<a id="sym-1898569"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3015 · function

```
GenericObject GenericObject::AddMember(StringRefType name,ValueType & value,AllocatorType & allocator) const
```

AST · строки 3015–3015

```
3015 Вызывает value_.AddMember(name, value, allocator)
3015 Возвращает *this
```

<a id="sym-1898570"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3016 · function

```
GenericObject GenericObject::AddMember(StringRefType name,StringRefType value,AllocatorType & allocator) const
```

AST · строки 3016–3016

```
3016 Вызывает value_.AddMember(name, value, allocator)
3016 Возвращает *this
```

<a id="sym-1898571"></a>

## GenericObject::AddMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3017 · function

```
GenericObject::AddMember(StringRefType name,T value,AllocatorType & allocator) const
```

AST · строки 3017–3017

```
3017 Вызывает value_.AddMember(name, value, allocator)
3017 Возвращает *this
```

<a id="sym-1898572"></a>

## GenericObject::RemoveAllMembers

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3018 · function

```
void GenericObject::RemoveAllMembers()
```

Передаёт управление value_.RemoveAllMembers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3018–3018

```
3018 Вызывает value_.RemoveAllMembers()
```

<a id="sym-1898573"></a>

## GenericObject::RemoveMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3019 · function

```
bool GenericObject::RemoveMember(const Ch * name) const
```

Возвращает результат value_.RemoveMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3019–3019

```
3019 Возвращает value_.RemoveMember(name)
```

<a id="sym-1898574"></a>

## GenericObject::RemoveMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3021 · function

```
bool GenericObject::RemoveMember(const std::basic_string<Ch> & name) const
```

Возвращает результат value_.RemoveMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3021–3021

```
3021 Возвращает value_.RemoveMember(name)
```

<a id="sym-1898575"></a>

## GenericObject::RemoveMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3023 · function

```
bool GenericObject::RemoveMember(const GenericValue<EncodingType,SourceAllocator> & name) const
```

Возвращает результат value_.RemoveMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3023–3023

```
3023 Возвращает value_.RemoveMember(name)
```

<a id="sym-1898576"></a>

## GenericObject::RemoveMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3024 · function

```
MemberIterator GenericObject::RemoveMember(MemberIterator m) const
```

Возвращает результат value_.RemoveMember с аргументами m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3024–3024

```
3024 Возвращает value_.RemoveMember(m)
```

<a id="sym-1898577"></a>

## GenericObject::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3025 · function

```
MemberIterator GenericObject::EraseMember(ConstMemberIterator pos) const
```

Возвращает результат value_.EraseMember с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3025–3025

```
3025 Возвращает value_.EraseMember(pos)
```

<a id="sym-1898578"></a>

## GenericObject::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3026 · function

```
MemberIterator GenericObject::EraseMember(ConstMemberIterator first,ConstMemberIterator last) const
```

Возвращает результат value_.EraseMember с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3026–3026

```
3026 Возвращает value_.EraseMember(first, last)
```

<a id="sym-1898579"></a>

## GenericObject::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3027 · function

```
bool GenericObject::EraseMember(const Ch * name) const
```

Возвращает результат value_.EraseMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3027–3027

```
3027 Возвращает value_.EraseMember(name)
```

<a id="sym-1898580"></a>

## GenericObject::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3029 · function

```
bool GenericObject::EraseMember(const std::basic_string<Ch> & name) const
```

AST · строки 3029–3029

```
3029 Возвращает EraseMember(ValueType(StringRef(name)))
```

<a id="sym-1898581"></a>

## GenericObject::EraseMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3031 · function

```
bool GenericObject::EraseMember(const GenericValue<EncodingType,SourceAllocator> & name) const
```

Возвращает результат value_.EraseMember с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3031–3031

```
3031 Возвращает value_.EraseMember(name)
```

<a id="sym-1898582"></a>

## GenericObject::begin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3034 · function

```
MemberIterator GenericObject::begin() const
```

Возвращает результат value_.MemberBegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3034–3034

```
3034 Возвращает value_.MemberBegin()
```

<a id="sym-1898583"></a>

## GenericObject::end

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3035 · function

```
MemberIterator GenericObject::end() const
```

Возвращает результат value_.MemberEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3035–3035

```
3035 Возвращает value_.MemberEnd()
```

<a id="sym-1898584"></a>

## GenericObject::GenericObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3039 · prototype

```
GenericObject::GenericObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1898585"></a>

## GenericObject::GenericObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/document.h, строка 3040 · function

```
GenericObject::GenericObject(ValueType & value)
```

AST · строки 3040–3040

```
3040 Инициализирует — : value_(value)
3040 Пустое тело функции.
```

<a id="sym-1898586"></a>

## EncodedInputStream::EncodedInputStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 44 · function

```
EncodedInputStream::EncodedInputStream(InputByteStream & is)
```

AST · строки 44–46

```
44 Инициализирует — : is_(is)
45 Записывает в current_ значение Encoding::TakeBOM(is_)
```

<a id="sym-1898587"></a>

## EncodedInputStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 48 · function

```
Ch EncodedInputStream::Peek() const
```

AST · строки 48–48

```
48 Возвращает current_
```

<a id="sym-1898588"></a>

## EncodedInputStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 49 · function

```
Ch EncodedInputStream::Take()
```

AST · строки 49–49

```
49 Объявляет — Ch c = current_;
49 Записывает в current_ значение Encoding::Take(is_)
49 Возвращает c
```

<a id="sym-1898589"></a>

## EncodedInputStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 50 · function

```
size_t EncodedInputStream::Tell() const
```

Возвращает результат is_.Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает is_.Tell()
```

<a id="sym-1898590"></a>

## EncodedInputStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 53 · function

```
void EncodedInputStream::Put(Ch)
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898591"></a>

## EncodedInputStream::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 54 · function

```
void EncodedInputStream::Flush()
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898592"></a>

## EncodedInputStream::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 55 · function

```
Ch * EncodedInputStream::PutBegin()
```

AST · строки 55–55

```
55 Вызывает RAPIDJSON_ASSERT(false)
55 Возвращает 0
```

<a id="sym-1898593"></a>

## EncodedInputStream::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 56 · function

```
size_t EncodedInputStream::PutEnd(Ch *)
```

AST · строки 56–56

```
56 Вызывает RAPIDJSON_ASSERT(false)
56 Возвращает 0
```

<a id="sym-1898594"></a>

## EncodedInputStream::EncodedInputStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 59 · prototype

```
EncodedInputStream::EncodedInputStream(const EncodedInputStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898595"></a>

## EncodedInputStream::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 60 · prototype

```
EncodedInputStream & EncodedInputStream::operator =(const EncodedInputStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898596"></a>

## EncodedOutputStream::EncodedOutputStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 105 · function

```
EncodedOutputStream::EncodedOutputStream(OutputByteStream & os,bool putBOM=true)
```

AST · строки 105–108

```
105 Инициализирует — : os_(os)
106 Если (putBOM)
107   Вызывает Encoding::PutBOM(os_)
```

<a id="sym-1898597"></a>

## EncodedOutputStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 110 · function

```
void EncodedOutputStream::Put(Ch c)
```

Передаёт управление Encoding::Put с аргументами os_, c. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает Encoding::Put(os_, c)
```

<a id="sym-1898598"></a>

## EncodedOutputStream::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 111 · function

```
void EncodedOutputStream::Flush()
```

Передаёт управление os_.Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает os_.Flush()
```

<a id="sym-1898599"></a>

## EncodedOutputStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 114 · function

```
Ch EncodedOutputStream::Peek() const
```

AST · строки 114–114

```
114 Вызывает RAPIDJSON_ASSERT(false)
114 Возвращает 0
```

<a id="sym-1898600"></a>

## EncodedOutputStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 115 · function

```
Ch EncodedOutputStream::Take()
```

AST · строки 115–115

```
115 Вызывает RAPIDJSON_ASSERT(false)
115 Возвращает 0
```

<a id="sym-1898601"></a>

## EncodedOutputStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 116 · function

```
size_t EncodedOutputStream::Tell() const
```

AST · строки 116–116

```
116 Вызывает RAPIDJSON_ASSERT(false)
116 Возвращает 0
```

<a id="sym-1898602"></a>

## EncodedOutputStream::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 117 · function

```
Ch * EncodedOutputStream::PutBegin()
```

AST · строки 117–117

```
117 Вызывает RAPIDJSON_ASSERT(false)
117 Возвращает 0
```

<a id="sym-1898603"></a>

## EncodedOutputStream::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 118 · function

```
size_t EncodedOutputStream::PutEnd(Ch *)
```

AST · строки 118–118

```
118 Вызывает RAPIDJSON_ASSERT(false)
118 Возвращает 0
```

<a id="sym-1898604"></a>

## EncodedOutputStream::EncodedOutputStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 121 · prototype

```
EncodedOutputStream::EncodedOutputStream(const EncodedOutputStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898605"></a>

## EncodedOutputStream::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 122 · prototype

```
EncodedOutputStream & EncodedOutputStream::operator =(const EncodedOutputStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898606"></a>

## AutoUTFInputStream::AutoUTFInputStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 145 · function

```
AutoUTFInputStream::AutoUTFInputStream(InputByteStream & is,UTFType type=kUTF8)
```

AST · строки 145–151

```
145 Инициализирует — : is_(&is), type_(type), hasBOM_(false)
146 Вызывает RAPIDJSON_ASSERT(type >= kUTF8 && type <= kUTF32BE)
147 Вызывает DetectType()
148 Объявляет — static const TakeFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Take) };
149 Записывает в takeFunc_ значение f[type_]
150 Записывает в current_ значение takeFunc_(*is_)
```

<a id="sym-1898607"></a>

## AutoUTFInputStream::GetType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 153 · function

```
UTFType AutoUTFInputStream::GetType() const
```

AST · строки 153–153

```
153 Возвращает type_
```

<a id="sym-1898608"></a>

## AutoUTFInputStream::HasBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 154 · function

```
bool AutoUTFInputStream::HasBOM() const
```

AST · строки 154–154

```
154 Возвращает hasBOM_
```

<a id="sym-1898609"></a>

## AutoUTFInputStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 156 · function

```
Ch AutoUTFInputStream::Peek() const
```

AST · строки 156–156

```
156 Возвращает current_
```

<a id="sym-1898610"></a>

## AutoUTFInputStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 157 · function

```
Ch AutoUTFInputStream::Take()
```

AST · строки 157–157

```
157 Объявляет — Ch c = current_;
157 Записывает в current_ значение takeFunc_(*is_)
157 Возвращает c
```

<a id="sym-1898611"></a>

## AutoUTFInputStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 158 · function

```
size_t AutoUTFInputStream::Tell() const
```

Возвращает результат is_->Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает is_->Tell()
```

<a id="sym-1898612"></a>

## AutoUTFInputStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 161 · function

```
void AutoUTFInputStream::Put(Ch)
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 161–161

```
161 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898613"></a>

## AutoUTFInputStream::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 162 · function

```
void AutoUTFInputStream::Flush()
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 162–162

```
162 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898614"></a>

## AutoUTFInputStream::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 163 · function

```
Ch * AutoUTFInputStream::PutBegin()
```

AST · строки 163–163

```
163 Вызывает RAPIDJSON_ASSERT(false)
163 Возвращает 0
```

<a id="sym-1898615"></a>

## AutoUTFInputStream::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 164 · function

```
size_t AutoUTFInputStream::PutEnd(Ch *)
```

AST · строки 164–164

```
164 Вызывает RAPIDJSON_ASSERT(false)
164 Возвращает 0
```

<a id="sym-1898616"></a>

## AutoUTFInputStream::AutoUTFInputStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 167 · prototype

```
AutoUTFInputStream::AutoUTFInputStream(const AutoUTFInputStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898617"></a>

## AutoUTFInputStream::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 168 · prototype

```
AutoUTFInputStream & AutoUTFInputStream::operator =(const AutoUTFInputStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898618"></a>

## AutoUTFInputStream::DetectType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 171 · function

```
void AutoUTFInputStream::DetectType()
```

AST · строки 171–217

```
179 Объявляет — const unsigned char* c = reinterpret_cast<const unsigned char *>(is_->Peek4());
180 Если (!c)
181   Завершает вызов без значения
183 Объявляет — unsigned bom = static_cast<unsigned>(c[0] | (c[1] << 8) | (c[2] << 16) | (c[3] << 24));
184 Записывает в hasBOM_ значение false
185 Если (bom == 0xFFFE0000)
185   Записывает в type_ значение kUTF32BE
185   Записывает в hasBOM_ значение true
185   Вызывает is_->Take()
185   Вызывает is_->Take()
185   Вызывает is_->Take()
185   Вызывает is_->Take()
186 Иначе
186   Если (bom == 0x0000FEFF)
186     Записывает в type_ значение kUTF32LE
186     Записывает в hasBOM_ значение true
186     Вызывает is_->Take()
186     Вызывает is_->Take()
186     Вызывает is_->Take()
186     Вызывает is_->Take()
187   Иначе
187     Если ((bom & 0xFFFF) == 0xFFFE)
187       Записывает в type_ значение kUTF16BE
187       Записывает в hasBOM_ значение true
187       Вызывает is_->Take()
187       Вызывает is_->Take()
188     Иначе
188       Если ((bom & 0xFFFF) == 0xFEFF)
188         Записывает в type_ значение kUTF16LE
188         Записывает в hasBOM_ значение true
188         Вызывает is_->Take()
188         Вызывает is_->Take()
189       Иначе
189         Если ((bom & 0xFFFFFF) == 0xBFBBEF)
189           Записывает в type_ значение kUTF8
189           Записывает в hasBOM_ значение true
189           Вызывает is_->Take()
189           Вызывает is_->Take()
189           Вызывает is_->Take()
202 Если (!hasBOM_)
203   Объявляет — int pattern = (c[0] ? 1 : 0) | (c[1] ? 2 : 0) | (c[2] ? 4 : 0) | (c[3] ? 8 : 0);
204   Выбор ветви — switch (pattern)
205     Ветка 0x08
205       Записывает в type_ значение kUTF32BE
205       Выходит из ближайшего цикла или switch — break;
206     Ветка 0x0A
206       Записывает в type_ значение kUTF16BE
206       Выходит из ближайшего цикла или switch — break;
207     Ветка 0x01
207       Записывает в type_ значение kUTF32LE
207       Выходит из ближайшего цикла или switch — break;
208     Ветка 0x05
208       Записывает в type_ значение kUTF16LE
208       Выходит из ближайшего цикла или switch — break;
209     Ветка 0x0F
209       Записывает в type_ значение kUTF8
209       Выходит из ближайшего цикла или switch — break;
210     Ветка default
210       Выходит из ближайшего цикла или switch — break;
215 Если (type_ == kUTF16LE || type_ == kUTF16BE)
215   Вызывает RAPIDJSON_ASSERT(sizeof(Ch) >= 2)
216 Если (type_ == kUTF32LE || type_ == kUTF32BE)
216   Вызывает RAPIDJSON_ASSERT(sizeof(Ch) >= 4)
```

<a id="sym-1898619"></a>

## AutoUTFOutputStream::AutoUTFOutputStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 244 · function

```
AutoUTFOutputStream::AutoUTFOutputStream(OutputByteStream & os,UTFType type,bool putBOM)
```

AST · строки 244–256

```
244 Инициализирует — : os_(&os), type_(type)
245 Вызывает RAPIDJSON_ASSERT(type >= kUTF8 && type <= kUTF32BE)
248 Если (type_ == kUTF16LE || type_ == kUTF16BE)
248   Вызывает RAPIDJSON_ASSERT(sizeof(Ch) >= 2)
249 Если (type_ == kUTF32LE || type_ == kUTF32BE)
249   Вызывает RAPIDJSON_ASSERT(sizeof(Ch) >= 4)
251 Объявляет — static const PutFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Put) };
252 Записывает в putFunc_ значение f[type_]
254 Если (putBOM)
255   Вызывает PutBOM()
```

<a id="sym-1898620"></a>

## AutoUTFOutputStream::GetType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 258 · function

```
UTFType AutoUTFOutputStream::GetType() const
```

AST · строки 258–258

```
258 Возвращает type_
```

<a id="sym-1898621"></a>

## AutoUTFOutputStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 260 · function

```
void AutoUTFOutputStream::Put(Ch c)
```

Передаёт управление putFunc_ с аргументами *os_, c. Сам вызов записан как отдельная инструкция.

AST · строки 260–260

```
260 Вызывает putFunc_(*os_, c)
```

<a id="sym-1898622"></a>

## AutoUTFOutputStream::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 261 · function

```
void AutoUTFOutputStream::Flush()
```

Передаёт управление os_->Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 261–261

```
261 Вызывает os_->Flush()
```

<a id="sym-1898623"></a>

## AutoUTFOutputStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 264 · function

```
Ch AutoUTFOutputStream::Peek() const
```

AST · строки 264–264

```
264 Вызывает RAPIDJSON_ASSERT(false)
264 Возвращает 0
```

<a id="sym-1898624"></a>

## AutoUTFOutputStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 265 · function

```
Ch AutoUTFOutputStream::Take()
```

AST · строки 265–265

```
265 Вызывает RAPIDJSON_ASSERT(false)
265 Возвращает 0
```

<a id="sym-1898625"></a>

## AutoUTFOutputStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 266 · function

```
size_t AutoUTFOutputStream::Tell() const
```

AST · строки 266–266

```
266 Вызывает RAPIDJSON_ASSERT(false)
266 Возвращает 0
```

<a id="sym-1898626"></a>

## AutoUTFOutputStream::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 267 · function

```
Ch * AutoUTFOutputStream::PutBegin()
```

AST · строки 267–267

```
267 Вызывает RAPIDJSON_ASSERT(false)
267 Возвращает 0
```

<a id="sym-1898627"></a>

## AutoUTFOutputStream::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 268 · function

```
size_t AutoUTFOutputStream::PutEnd(Ch *)
```

AST · строки 268–268

```
268 Вызывает RAPIDJSON_ASSERT(false)
268 Возвращает 0
```

<a id="sym-1898628"></a>

## AutoUTFOutputStream::AutoUTFOutputStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 271 · prototype

```
AutoUTFOutputStream::AutoUTFOutputStream(const AutoUTFOutputStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898629"></a>

## AutoUTFOutputStream::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 272 · prototype

```
AutoUTFOutputStream & AutoUTFOutputStream::operator =(const AutoUTFOutputStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898630"></a>

## AutoUTFOutputStream::PutBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodedstream.h, строка 274 · function

```
void AutoUTFOutputStream::PutBOM()
```

AST · строки 274–278

```
275 Операция — typedef void (*PutBOMFunc)(OutputByteStream&);
276 Объявляет — static const PutBOMFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(PutBOM) };
277 Вызывает f[type_](*os_)
```

<a id="sym-1898631"></a>

## UTF8::Encode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 102 · function

```
void UTF8::Encode(OutputStream & os,unsigned codepoint)
```

AST · строки 102–121

```
103 Если (codepoint <= 0x7F)
104   Вызывает os.Put(static_cast<Ch>(codepoint & 0xFF))
105 Иначе
105   Если (codepoint <= 0x7FF)
106     Вызывает os.Put(static_cast<Ch>(0xC0 | ((codepoint >> 6) & 0xFF)))
107     Вызывает os.Put(static_cast<Ch>(0x80 | ((codepoint & 0x3F))))
109   Иначе
109     Если (codepoint <= 0xFFFF)
110       Вызывает os.Put(static_cast<Ch>(0xE0 | ((codepoint >> 12) & 0xFF)))
111       Вызывает os.Put(static_cast<Ch>(0x80 | ((codepoint >> 6) & 0x3F)))
112       Вызывает os.Put(static_cast<Ch>(0x80 | (codepoint & 0x3F)))
114     Иначе
115       Вызывает RAPIDJSON_ASSERT(codepoint <= 0x10FFFF)
116       Вызывает os.Put(static_cast<Ch>(0xF0 | ((codepoint >> 18) & 0xFF)))
117       Вызывает os.Put(static_cast<Ch>(0x80 | ((codepoint >> 12) & 0x3F)))
118       Вызывает os.Put(static_cast<Ch>(0x80 | ((codepoint >> 6) & 0x3F)))
119       Вызывает os.Put(static_cast<Ch>(0x80 | (codepoint & 0x3F)))
```

<a id="sym-1898632"></a>

## UTF8::EncodeUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 124 · function

```
void UTF8::EncodeUnsafe(OutputStream & os,unsigned codepoint)
```

AST · строки 124–143

```
125 Если (codepoint <= 0x7F)
126   Вызывает PutUnsafe(os, static_cast<Ch>(codepoint & 0xFF))
127 Иначе
127   Если (codepoint <= 0x7FF)
128     Вызывает PutUnsafe(os, static_cast<Ch>(0xC0 | ((codepoint >> 6) & 0xFF)))
129     Вызывает PutUnsafe(os, static_cast<Ch>(0x80 | ((codepoint & 0x3F))))
131   Иначе
131     Если (codepoint <= 0xFFFF)
132       Вызывает PutUnsafe(os, static_cast<Ch>(0xE0 | ((codepoint >> 12) & 0xFF)))
133       Вызывает PutUnsafe(os, static_cast<Ch>(0x80 | ((codepoint >> 6) & 0x3F)))
134       Вызывает PutUnsafe(os, static_cast<Ch>(0x80 | (codepoint & 0x3F)))
136     Иначе
137       Вызывает RAPIDJSON_ASSERT(codepoint <= 0x10FFFF)
138       Вызывает PutUnsafe(os, static_cast<Ch>(0xF0 | ((codepoint >> 18) & 0xFF)))
139       Вызывает PutUnsafe(os, static_cast<Ch>(0x80 | ((codepoint >> 12) & 0x3F)))
140       Вызывает PutUnsafe(os, static_cast<Ch>(0x80 | ((codepoint >> 6) & 0x3F)))
141       Вызывает PutUnsafe(os, static_cast<Ch>(0x80 | (codepoint & 0x3F)))
```

<a id="sym-1898633"></a>

## UTF8::Decode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 146 · function

```
bool UTF8::Decode(InputStream & is,unsigned * codepoint)
```

AST · строки 146–176

```
147 Операция — #define RAPIDJSON_COPY() c = is.Take(); *codepoint = (*codepoint << 6) | (static_cast<unsigned char>(c) & 0x3Fu)
148 Операция — #define RAPIDJSON_TRANS(mask) result &= ((GetRange(static_cast<unsigned char>(c)) & mask) != 0)
149 Операция — #define RAPIDJSON_TAIL() RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x70)
150 Объявляет — typename InputStream::Ch c = is.Take();
151 Если (!(c & 0x80))
152   Записывает в *codepoint значение static_cast<unsigned char>(c)
153   Возвращает true
156 Объявляет — unsigned char type = GetRange(static_cast<unsigned char>(c));
157 Если (type >= 32)
158   Записывает в *codepoint значение 0
159 Иначе
160   Записывает в *codepoint значение (0xFFu >> type) & static_cast<unsigned char>(c)
162 Объявляет — bool result = true;
163 Выбор ветви — switch (type)
164   Ветка 2
164     Вызывает RAPIDJSON_TAIL()
164     Возвращает result
165   Ветка 3
165     Вызывает RAPIDJSON_TAIL()
165     Вызывает RAPIDJSON_TAIL()
165     Возвращает result
166   Ветка 4
166     Вызывает RAPIDJSON_COPY()
166     Вызывает RAPIDJSON_TRANS(0x50)
166     Вызывает RAPIDJSON_TAIL()
166     Возвращает result
167   Ветка 5
167     Вызывает RAPIDJSON_COPY()
167     Вызывает RAPIDJSON_TRANS(0x10)
167     Вызывает RAPIDJSON_TAIL()
167     Вызывает RAPIDJSON_TAIL()
167     Возвращает result
168   Ветка 6
168     Вызывает RAPIDJSON_TAIL()
168     Вызывает RAPIDJSON_TAIL()
168     Вызывает RAPIDJSON_TAIL()
168     Возвращает result
169   Ветка 10
169     Вызывает RAPIDJSON_COPY()
169     Вызывает RAPIDJSON_TRANS(0x20)
169     Вызывает RAPIDJSON_TAIL()
169     Возвращает result
170   Ветка 11
170     Вызывает RAPIDJSON_COPY()
170     Вызывает RAPIDJSON_TRANS(0x60)
170     Вызывает RAPIDJSON_TAIL()
170     Вызывает RAPIDJSON_TAIL()
170     Возвращает result
171   Ветка default
171     Возвращает false
173 Операция — #undef RAPIDJSON_COPY
174 Операция — #undef RAPIDJSON_TRANS
175 Операция — #undef RAPIDJSON_TAIL
```

<a id="sym-1898634"></a>

## UTF8::Validate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 179 · function

```
bool UTF8::Validate(InputStream & is,OutputStream & os)
```

AST · строки 179–202

```
180 Операция — #define RAPIDJSON_COPY() os.Put(c = is.Take())
181 Операция — #define RAPIDJSON_TRANS(mask) result &= ((GetRange(static_cast<unsigned char>(c)) & mask) != 0)
182 Операция — #define RAPIDJSON_TAIL() RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x70)
183 Объявляет — Ch c;
184 Вызывает RAPIDJSON_COPY()
185 Если (!(c & 0x80))
186   Возвращает true
188 Объявляет — bool result = true;
189 Выбор ветви — switch (GetRange(static_cast<unsigned char>(c)))
190   Ветка 2
190     Вызывает RAPIDJSON_TAIL()
190     Возвращает result
191   Ветка 3
191     Вызывает RAPIDJSON_TAIL()
191     Вызывает RAPIDJSON_TAIL()
191     Возвращает result
192   Ветка 4
192     Вызывает RAPIDJSON_COPY()
192     Вызывает RAPIDJSON_TRANS(0x50)
192     Вызывает RAPIDJSON_TAIL()
192     Возвращает result
193   Ветка 5
193     Вызывает RAPIDJSON_COPY()
193     Вызывает RAPIDJSON_TRANS(0x10)
193     Вызывает RAPIDJSON_TAIL()
193     Вызывает RAPIDJSON_TAIL()
193     Возвращает result
194   Ветка 6
194     Вызывает RAPIDJSON_TAIL()
194     Вызывает RAPIDJSON_TAIL()
194     Вызывает RAPIDJSON_TAIL()
194     Возвращает result
195   Ветка 10
195     Вызывает RAPIDJSON_COPY()
195     Вызывает RAPIDJSON_TRANS(0x20)
195     Вызывает RAPIDJSON_TAIL()
195     Возвращает result
196   Ветка 11
196     Вызывает RAPIDJSON_COPY()
196     Вызывает RAPIDJSON_TRANS(0x60)
196     Вызывает RAPIDJSON_TAIL()
196     Вызывает RAPIDJSON_TAIL()
196     Возвращает result
197   Ветка default
197     Возвращает false
199 Операция — #undef RAPIDJSON_COPY
200 Операция — #undef RAPIDJSON_TRANS
201 Операция — #undef RAPIDJSON_TAIL
```

<a id="sym-1898635"></a>

## UTF8::GetRange

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 204 · function

```
unsigned char UTF8::GetRange(unsigned char c)
```

AST · строки 204–220

```
207 Объявляет — static const unsigned char type[] = { 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0, 0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10, 0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40, 0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20, 0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20, 8,8,2,2,2,2,2,2,2,2,2,2,2,2,2,2, 2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2, 10,3,3,3,3,3,3,3,3,3,3,3,3,4,3,3, 11,6,6,6,5,8,8,8,8,8,8,8,8,8,8,8, };
219 Возвращает type[c]
```

<a id="sym-1898636"></a>

## UTF8::TakeBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 223 · function

```
CharType UTF8::TakeBOM(InputByteStream & is)
```

AST · строки 223–233

```
224 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
225 Объявляет — typename InputByteStream::Ch c = Take(is);
226 Если (static_cast<unsigned char>(c) != 0xEFu)
226   Возвращает c
227 Записывает в c значение is.Take()
228 Если (static_cast<unsigned char>(c) != 0xBBu)
228   Возвращает c
229 Записывает в c значение is.Take()
230 Если (static_cast<unsigned char>(c) != 0xBFu)
230   Возвращает c
231 Записывает в c значение is.Take()
232 Возвращает c
```

<a id="sym-1898637"></a>

## UTF8::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 236 · function

```
Ch UTF8::Take(InputByteStream & is)
```

AST · строки 236–239

```
237 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
238 Возвращает static_cast<Ch>(is.Take())
```

<a id="sym-1898638"></a>

## UTF8::PutBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 242 · function

```
void UTF8::PutBOM(OutputByteStream & os)
```

AST · строки 242–247

```
243 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
244 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xEFu))
245 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xBBu))
246 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xBFu))
```

<a id="sym-1898639"></a>

## UTF8::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 250 · function

```
void UTF8::Put(OutputByteStream & os,Ch c)
```

AST · строки 250–253

```
251 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
252 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(c))
```

<a id="sym-1898640"></a>

## UTF16::Encode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 276 · function

```
void UTF16::Encode(OutputStream & os,unsigned codepoint)
```

AST · строки 276–288

```
277 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 2)
278 Если (codepoint <= 0xFFFF)
279   Вызывает RAPIDJSON_ASSERT(codepoint < 0xD800 || codepoint > 0xDFFF)
280   Вызывает os.Put(static_cast<typename OutputStream::Ch>(codepoint))
282 Иначе
283   Вызывает RAPIDJSON_ASSERT(codepoint <= 0x10FFFF)
284   Объявляет — unsigned v = codepoint - 0x10000;
285   Вызывает os.Put(static_cast<typename OutputStream::Ch>((v >> 10) | 0xD800))
286   Вызывает os.Put(static_cast<typename OutputStream::Ch>((v & 0x3FF) | 0xDC00))
```

<a id="sym-1898641"></a>

## UTF16::EncodeUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 292 · function

```
void UTF16::EncodeUnsafe(OutputStream & os,unsigned codepoint)
```

AST · строки 292–304

```
293 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 2)
294 Если (codepoint <= 0xFFFF)
295   Вызывает RAPIDJSON_ASSERT(codepoint < 0xD800 || codepoint > 0xDFFF)
296   Вызывает PutUnsafe(os, static_cast<typename OutputStream::Ch>(codepoint))
298 Иначе
299   Вызывает RAPIDJSON_ASSERT(codepoint <= 0x10FFFF)
300   Объявляет — unsigned v = codepoint - 0x10000;
301   Вызывает PutUnsafe(os, static_cast<typename OutputStream::Ch>((v >> 10) | 0xD800))
302   Вызывает PutUnsafe(os, static_cast<typename OutputStream::Ch>((v & 0x3FF) | 0xDC00))
```

<a id="sym-1898642"></a>

## UTF16::Decode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 307 · function

```
bool UTF16::Decode(InputStream & is,unsigned * codepoint)
```

AST · строки 307–322

```
308 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputStream::Ch) >= 2)
309 Объявляет — typename InputStream::Ch c = is.Take();
310 Если (c < 0xD800 || c > 0xDFFF)
311   Записывает в *codepoint значение static_cast<unsigned>(c)
312   Возвращает true
314 Иначе
314   Если (c <= 0xDBFF)
315     Записывает в *codepoint значение (static_cast<unsigned>(c) & 0x3FF) << 10
316     Записывает в c значение is.Take()
317     Обновляет *codepoint операцией |= с (static_cast<unsigned>(c) & 0x3FF)
318     Обновляет *codepoint операцией += с 0x10000
319     Возвращает c >= 0xDC00 && c <= 0xDFFF
321 Возвращает false
```

<a id="sym-1898643"></a>

## UTF16::Validate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 325 · function

```
bool UTF16::Validate(InputStream & is,OutputStream & os)
```

AST · строки 325–337

```
326 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputStream::Ch) >= 2)
327 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 2)
328 Объявляет — typename InputStream::Ch c;
329 Вызывает os.Put(static_cast<typename OutputStream::Ch>(c = is.Take()))
330 Если (c < 0xD800 || c > 0xDFFF)
331   Возвращает true
332 Иначе
332   Если (c <= 0xDBFF)
333     Вызывает os.Put(c = is.Take())
334     Возвращает c >= 0xDC00 && c <= 0xDFFF
336 Возвращает false
```

<a id="sym-1898644"></a>

## UTF16LE::TakeBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 344 · function

```
CharType UTF16LE::TakeBOM(InputByteStream & is)
```

AST · строки 344–348

```
345 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
346 Объявляет — CharType c = Take(is);
347 Возвращает static_cast<uint16_t>(c) == 0xFEFFu ? Take(is) : c
```

<a id="sym-1898645"></a>

## UTF16LE::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 351 · function

```
CharType UTF16LE::Take(InputByteStream & is)
```

AST · строки 351–356

```
352 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
353 Объявляет — unsigned c = static_cast<uint8_t>(is.Take());
354 Обновляет c операцией |= с static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 8
355 Возвращает static_cast<CharType>(c)
```

<a id="sym-1898646"></a>

## UTF16LE::PutBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 359 · function

```
void UTF16LE::PutBOM(OutputByteStream & os)
```

AST · строки 359–363

```
360 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
361 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xFFu))
362 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xFEu))
```

<a id="sym-1898647"></a>

## UTF16LE::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 366 · function

```
void UTF16LE::Put(OutputByteStream & os,CharType c)
```

AST · строки 366–370

```
367 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
368 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(static_cast<unsigned>(c) & 0xFFu))
369 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>((static_cast<unsigned>(c) >> 8) & 0xFFu))
```

<a id="sym-1898648"></a>

## UTF16BE::TakeBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 377 · function

```
CharType UTF16BE::TakeBOM(InputByteStream & is)
```

AST · строки 377–381

```
378 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
379 Объявляет — CharType c = Take(is);
380 Возвращает static_cast<uint16_t>(c) == 0xFEFFu ? Take(is) : c
```

<a id="sym-1898649"></a>

## UTF16BE::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 384 · function

```
CharType UTF16BE::Take(InputByteStream & is)
```

AST · строки 384–389

```
385 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
386 Объявляет — unsigned c = static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 8;
387 Обновляет c операцией |= с static_cast<unsigned>(static_cast<uint8_t>(is.Take()))
388 Возвращает static_cast<CharType>(c)
```

<a id="sym-1898650"></a>

## UTF16BE::PutBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 392 · function

```
void UTF16BE::PutBOM(OutputByteStream & os)
```

AST · строки 392–396

```
393 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
394 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xFEu))
395 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xFFu))
```

<a id="sym-1898651"></a>

## UTF16BE::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 399 · function

```
void UTF16BE::Put(OutputByteStream & os,CharType c)
```

AST · строки 399–403

```
400 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
401 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>((static_cast<unsigned>(c) >> 8) & 0xFFu))
402 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(static_cast<unsigned>(c) & 0xFFu))
```

<a id="sym-1898652"></a>

## UTF32::Encode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 425 · function

```
void UTF32::Encode(OutputStream & os,unsigned codepoint)
```

AST · строки 425–429

```
426 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 4)
427 Вызывает RAPIDJSON_ASSERT(codepoint <= 0x10FFFF)
428 Вызывает os.Put(codepoint)
```

<a id="sym-1898653"></a>

## UTF32::EncodeUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 432 · function

```
void UTF32::EncodeUnsafe(OutputStream & os,unsigned codepoint)
```

AST · строки 432–436

```
433 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 4)
434 Вызывает RAPIDJSON_ASSERT(codepoint <= 0x10FFFF)
435 Вызывает PutUnsafe(os, codepoint)
```

<a id="sym-1898654"></a>

## UTF32::Decode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 439 · function

```
bool UTF32::Decode(InputStream & is,unsigned * codepoint)
```

AST · строки 439–444

```
440 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputStream::Ch) >= 4)
441 Объявляет — Ch c = is.Take();
442 Записывает в *codepoint значение c
443 Возвращает c <= 0x10FFFF
```

<a id="sym-1898655"></a>

## UTF32::Validate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 447 · function

```
bool UTF32::Validate(InputStream & is,OutputStream & os)
```

AST · строки 447–452

```
448 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputStream::Ch) >= 4)
449 Объявляет — Ch c;
450 Вызывает os.Put(c = is.Take())
451 Возвращает c <= 0x10FFFF
```

<a id="sym-1898656"></a>

## UTF32LE::TakeBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 459 · function

```
CharType UTF32LE::TakeBOM(InputByteStream & is)
```

AST · строки 459–463

```
460 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
461 Объявляет — CharType c = Take(is);
462 Возвращает static_cast<uint32_t>(c) == 0x0000FEFFu ? Take(is) : c
```

<a id="sym-1898657"></a>

## UTF32LE::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 466 · function

```
CharType UTF32LE::Take(InputByteStream & is)
```

AST · строки 466–473

```
467 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
468 Объявляет — unsigned c = static_cast<uint8_t>(is.Take());
469 Обновляет c операцией |= с static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 8
470 Обновляет c операцией |= с static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 16
471 Обновляет c операцией |= с static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 24
472 Возвращает static_cast<CharType>(c)
```

<a id="sym-1898658"></a>

## UTF32LE::PutBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 476 · function

```
void UTF32LE::PutBOM(OutputByteStream & os)
```

AST · строки 476–482

```
477 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
478 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xFFu))
479 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xFEu))
480 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0x00u))
481 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0x00u))
```

<a id="sym-1898659"></a>

## UTF32LE::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 485 · function

```
void UTF32LE::Put(OutputByteStream & os,CharType c)
```

AST · строки 485–491

```
486 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
487 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(c & 0xFFu))
488 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>((c >> 8) & 0xFFu))
489 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>((c >> 16) & 0xFFu))
490 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>((c >> 24) & 0xFFu))
```

<a id="sym-1898660"></a>

## UTF32BE::TakeBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 498 · function

```
CharType UTF32BE::TakeBOM(InputByteStream & is)
```

AST · строки 498–502

```
499 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
500 Объявляет — CharType c = Take(is);
501 Возвращает static_cast<uint32_t>(c) == 0x0000FEFFu ? Take(is) : c
```

<a id="sym-1898661"></a>

## UTF32BE::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 505 · function

```
CharType UTF32BE::Take(InputByteStream & is)
```

AST · строки 505–512

```
506 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
507 Объявляет — unsigned c = static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 24;
508 Обновляет c операцией |= с static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 16
509 Обновляет c операцией |= с static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 8
510 Обновляет c операцией |= с static_cast<unsigned>(static_cast<uint8_t>(is.Take()))
511 Возвращает static_cast<CharType>(c)
```

<a id="sym-1898662"></a>

## UTF32BE::PutBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 515 · function

```
void UTF32BE::PutBOM(OutputByteStream & os)
```

AST · строки 515–521

```
516 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
517 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0x00u))
518 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0x00u))
519 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xFEu))
520 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(0xFFu))
```

<a id="sym-1898663"></a>

## UTF32BE::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 524 · function

```
void UTF32BE::Put(OutputByteStream & os,CharType c)
```

AST · строки 524–530

```
525 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
526 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>((c >> 24) & 0xFFu))
527 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>((c >> 16) & 0xFFu))
528 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>((c >> 8) & 0xFFu))
529 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(c & 0xFFu))
```

<a id="sym-1898664"></a>

## ASCII::Encode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 548 · function

```
void ASCII::Encode(OutputStream & os,unsigned codepoint)
```

AST · строки 548–551

```
549 Вызывает RAPIDJSON_ASSERT(codepoint <= 0x7F)
550 Вызывает os.Put(static_cast<Ch>(codepoint & 0xFF))
```

<a id="sym-1898665"></a>

## ASCII::EncodeUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 554 · function

```
void ASCII::EncodeUnsafe(OutputStream & os,unsigned codepoint)
```

AST · строки 554–557

```
555 Вызывает RAPIDJSON_ASSERT(codepoint <= 0x7F)
556 Вызывает PutUnsafe(os, static_cast<Ch>(codepoint & 0xFF))
```

<a id="sym-1898666"></a>

## ASCII::Decode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 560 · function

```
bool ASCII::Decode(InputStream & is,unsigned * codepoint)
```

AST · строки 560–564

```
561 Объявляет — uint8_t c = static_cast<uint8_t>(is.Take());
562 Записывает в *codepoint значение c
563 Возвращает c <= 0X7F
```

<a id="sym-1898667"></a>

## ASCII::Validate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 567 · function

```
bool ASCII::Validate(InputStream & is,OutputStream & os)
```

AST · строки 567–571

```
568 Объявляет — uint8_t c = static_cast<uint8_t>(is.Take());
569 Вызывает os.Put(static_cast<typename OutputStream::Ch>(c))
570 Возвращает c <= 0x7F
```

<a id="sym-1898668"></a>

## ASCII::TakeBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 574 · function

```
CharType ASCII::TakeBOM(InputByteStream & is)
```

AST · строки 574–578

```
575 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
576 Объявляет — uint8_t c = static_cast<uint8_t>(Take(is));
577 Возвращает static_cast<Ch>(c)
```

<a id="sym-1898669"></a>

## ASCII::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 581 · function

```
Ch ASCII::Take(InputByteStream & is)
```

AST · строки 581–584

```
582 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1)
583 Возвращает static_cast<Ch>(is.Take())
```

<a id="sym-1898670"></a>

## ASCII::PutBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 587 · function

```
void ASCII::PutBOM(OutputByteStream & os)
```

AST · строки 587–590

```
588 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
589 Операция — (void)os
```

<a id="sym-1898671"></a>

## ASCII::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 593 · function

```
void ASCII::Put(OutputByteStream & os,Ch c)
```

AST · строки 593–596

```
594 Вызывает RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1)
595 Вызывает os.Put(static_cast<typename OutputByteStream::Ch>(c))
```

<a id="sym-1898672"></a>

## AutoUTF::Encode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 623 · function

```
RAPIDJSON_FORCEINLINE void AutoUTF::Encode(OutputStream & os,unsigned codepoint)
```

AST · строки 623–627

```
624 Операция — typedef void (*EncodeFunc)(OutputStream&, unsigned);
625 Объявляет — static const EncodeFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Encode) };
626 Вызывает (*f[os.GetType()])(os, codepoint)
```

<a id="sym-1898673"></a>

## AutoUTF::EncodeUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 630 · function

```
RAPIDJSON_FORCEINLINE void AutoUTF::EncodeUnsafe(OutputStream & os,unsigned codepoint)
```

AST · строки 630–634

```
631 Операция — typedef void (*EncodeFunc)(OutputStream&, unsigned);
632 Объявляет — static const EncodeFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(EncodeUnsafe) };
633 Вызывает (*f[os.GetType()])(os, codepoint)
```

<a id="sym-1898674"></a>

## AutoUTF::Decode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 637 · function

```
RAPIDJSON_FORCEINLINE bool AutoUTF::Decode(InputStream & is,unsigned * codepoint)
```

AST · строки 637–641

```
638 Операция — typedef bool (*DecodeFunc)(InputStream&, unsigned*);
639 Объявляет — static const DecodeFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Decode) };
640 Возвращает (*f[is.GetType()])(is, codepoint)
```

<a id="sym-1898675"></a>

## AutoUTF::Validate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 644 · function

```
RAPIDJSON_FORCEINLINE bool AutoUTF::Validate(InputStream & is,OutputStream & os)
```

AST · строки 644–648

```
645 Операция — typedef bool (*ValidateFunc)(InputStream&, OutputStream&);
646 Объявляет — static const ValidateFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Validate) };
647 Возвращает (*f[is.GetType()])(is, os)
```

<a id="sym-1898676"></a>

## Transcoder::Transcode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 661 · function

```
RAPIDJSON_FORCEINLINE bool Transcoder::Transcode(InputStream & is,OutputStream & os)
```

AST · строки 661–667

```
662 Объявляет — unsigned codepoint;
663 Если (!SourceEncoding::Decode(is, &codepoint))
664   Возвращает false
665 Вызывает TargetEncoding::Encode(os, codepoint)
666 Возвращает true
```

<a id="sym-1898677"></a>

## Transcoder::TranscodeUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 670 · function

```
RAPIDJSON_FORCEINLINE bool Transcoder::TranscodeUnsafe(InputStream & is,OutputStream & os)
```

AST · строки 670–676

```
671 Объявляет — unsigned codepoint;
672 Если (!SourceEncoding::Decode(is, &codepoint))
673   Возвращает false
674 Вызывает TargetEncoding::EncodeUnsafe(os, codepoint)
675 Возвращает true
```

<a id="sym-1898678"></a>

## Transcoder::Validate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 680 · function

```
RAPIDJSON_FORCEINLINE bool Transcoder::Validate(InputStream & is,OutputStream & os)
```

Возвращает результат Transcode с аргументами is, os. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–682

```
681 Возвращает Transcode(is, os)
```

<a id="sym-1898679"></a>

## PutUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 687 · prototype

```
void PutUnsafe(Stream & stream,typename Stream::Ch c)
```

Комментарий исходника

```
Forward declaration.
```

<a id="sym-1898680"></a>

## Transcoder::Transcode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 693 · function

```
RAPIDJSON_FORCEINLINE bool Transcoder::Transcode(InputStream & is,OutputStream & os)
```

AST · строки 693–696

```
694 Вызывает os.Put(is.Take())
695 Возвращает true
```

<a id="sym-1898681"></a>

## Transcoder::TranscodeUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 699 · function

```
RAPIDJSON_FORCEINLINE bool Transcoder::TranscodeUnsafe(InputStream & is,OutputStream & os)
```

AST · строки 699–702

```
700 Вызывает PutUnsafe(os, is.Take())
701 Возвращает true
```

<a id="sym-1898682"></a>

## Transcoder::Validate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/encodings.h, строка 705 · function

```
RAPIDJSON_FORCEINLINE bool Transcoder::Validate(InputStream & is,OutputStream & os)
```

Возвращает результат Encoding::Validate с аргументами is, os. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–707

```
706 Возвращает Encoding::Validate(is, os)
```

<a id="sym-1898683"></a>

## GetParseError_En

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/en.h, строка 36 · function

```
GetParseError_En(ParseErrorCode parseErrorCode)
```

AST · строки 36–66

```
37 Выбор ветви — switch (parseErrorCode)
38   Ветка kParseErrorNone
38     Возвращает RAPIDJSON_ERROR_STRING("No error.")
40   Ветка kParseErrorDocumentEmpty
40     Возвращает RAPIDJSON_ERROR_STRING("The document is empty.")
41   Ветка kParseErrorDocumentRootNotSingular
41     Возвращает RAPIDJSON_ERROR_STRING("The document root must not be followed by other values.")
43   Ветка kParseErrorValueInvalid
43     Возвращает RAPIDJSON_ERROR_STRING("Invalid value.")
45   Ветка kParseErrorObjectMissName
45     Возвращает RAPIDJSON_ERROR_STRING("Missing a name for object member.")
46   Ветка kParseErrorObjectMissColon
46     Возвращает RAPIDJSON_ERROR_STRING("Missing a colon after a name of object member.")
47   Ветка kParseErrorObjectMissCommaOrCurlyBracket
47     Возвращает RAPIDJSON_ERROR_STRING("Missing a comma or '}' after an object member.")
49   Ветка kParseErrorArrayMissCommaOrSquareBracket
49     Возвращает RAPIDJSON_ERROR_STRING("Missing a comma or ']' after an array element.")
51   Ветка kParseErrorStringUnicodeEscapeInvalidHex
51     Возвращает RAPIDJSON_ERROR_STRING("Incorrect hex digit after \\u escape in string.")
52   Ветка kParseErrorStringUnicodeSurrogateInvalid
52     Возвращает RAPIDJSON_ERROR_STRING("The surrogate pair in string is invalid.")
53   Ветка kParseErrorStringEscapeInvalid
53     Возвращает RAPIDJSON_ERROR_STRING("Invalid escape character in string.")
54   Ветка kParseErrorStringMissQuotationMark
54     Возвращает RAPIDJSON_ERROR_STRING("Missing a closing quotation mark in string.")
55   Ветка kParseErrorStringInvalidEncoding
55     Возвращает RAPIDJSON_ERROR_STRING("Invalid encoding in string.")
57   Ветка kParseErrorNumberTooBig
57     Возвращает RAPIDJSON_ERROR_STRING("Number too big to be stored in double.")
58   Ветка kParseErrorNumberMissFraction
58     Возвращает RAPIDJSON_ERROR_STRING("Miss fraction part in number.")
59   Ветка kParseErrorNumberMissExponent
59     Возвращает RAPIDJSON_ERROR_STRING("Miss exponent in number.")
61   Ветка kParseErrorTermination
61     Возвращает RAPIDJSON_ERROR_STRING("Terminate parsing due to Handler error.")
62   Ветка kParseErrorUnspecificSyntaxError
62     Возвращает RAPIDJSON_ERROR_STRING("Unspecific syntax error.")
64   Ветка default
64     Возвращает RAPIDJSON_ERROR_STRING("Unknown error.")
```

<a id="sym-1898684"></a>

## GetValidateError_En

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/en.h, строка 76 · function

```
const RAPIDJSON_ERROR_CHARTYPE * GetValidateError_En(ValidateErrorCode validateErrorCode)
```

AST · строки 76–117

```
77 Выбор ветви — switch (validateErrorCode)
78   Ветка kValidateErrors
78     Возвращает RAPIDJSON_ERROR_STRING("One or more validation errors have occurred")
79   Ветка kValidateErrorNone
79     Возвращает RAPIDJSON_ERROR_STRING("No error.")
81   Ветка kValidateErrorMultipleOf
81     Возвращает RAPIDJSON_ERROR_STRING("Number '%actual' is not a multiple of the 'multipleOf' value '%expected'.")
82   Ветка kValidateErrorMaximum
82     Возвращает RAPIDJSON_ERROR_STRING("Number '%actual' is greater than the 'maximum' value '%expected'.")
83   Ветка kValidateErrorExclusiveMaximum
83     Возвращает RAPIDJSON_ERROR_STRING("Number '%actual' is greater than or equal to the 'exclusiveMaximum' value '%expected'.")
84   Ветка kValidateErrorMinimum
84     Возвращает RAPIDJSON_ERROR_STRING("Number '%actual' is less than the 'minimum' value '%expected'.")
85   Ветка kValidateErrorExclusiveMinimum
85     Возвращает RAPIDJSON_ERROR_STRING("Number '%actual' is less than or equal to the 'exclusiveMinimum' value '%expected'.")
87   Ветка kValidateErrorMaxLength
87     Возвращает RAPIDJSON_ERROR_STRING("String '%actual' is longer than the 'maxLength' value '%expected'.")
88   Ветка kValidateErrorMinLength
88     Возвращает RAPIDJSON_ERROR_STRING("String '%actual' is shorter than the 'minLength' value '%expected'.")
89   Ветка kValidateErrorPattern
89     Возвращает RAPIDJSON_ERROR_STRING("String '%actual' does not match the 'pattern' regular expression.")
91   Ветка kValidateErrorMaxItems
91     Возвращает RAPIDJSON_ERROR_STRING("Array of length '%actual' is longer than the 'maxItems' value '%expected'.")
92   Ветка kValidateErrorMinItems
92     Возвращает RAPIDJSON_ERROR_STRING("Array of length '%actual' is shorter than the 'minItems' value '%expected'.")
93   Ветка kValidateErrorUniqueItems
93     Возвращает RAPIDJSON_ERROR_STRING("Array has duplicate items at indices '%duplicates' but 'uniqueItems' is true.")
94   Ветка kValidateErrorAdditionalItems
94     Возвращает RAPIDJSON_ERROR_STRING("Array has an additional item at index '%disallowed' that is not allowed by the schema.")
96   Ветка kValidateErrorMaxProperties
96     Возвращает RAPIDJSON_ERROR_STRING("Object has '%actual' members which is more than 'maxProperties' value '%expected'.")
97   Ветка kValidateErrorMinProperties
97     Возвращает RAPIDJSON_ERROR_STRING("Object has '%actual' members which is less than 'minProperties' value '%expected'.")
98   Ветка kValidateErrorRequired
98     Возвращает RAPIDJSON_ERROR_STRING("Object is missing the following members required by the schema: '%missing'.")
99   Ветка kValidateErrorAdditionalProperties
99     Возвращает RAPIDJSON_ERROR_STRING("Object has an additional member '%disallowed' that is not allowed by the schema.")
100   Ветка kValidateErrorPatternProperties
100     Возвращает RAPIDJSON_ERROR_STRING("Object has 'patternProperties' that are not allowed by the schema.")
101   Ветка kValidateErrorDependencies
101     Возвращает RAPIDJSON_ERROR_STRING("Object has missing property or schema dependencies, refer to following errors.")
103   Ветка kValidateErrorEnum
103     Возвращает RAPIDJSON_ERROR_STRING("Property has a value that is not one of its allowed enumerated values.")
104   Ветка kValidateErrorType
104     Возвращает RAPIDJSON_ERROR_STRING("Property has a type '%actual' that is not in the following list: '%expected'.")
106   Ветка kValidateErrorOneOf
106     Возвращает RAPIDJSON_ERROR_STRING("Property did not match any of the sub-schemas specified by 'oneOf', refer to following errors.")
107   Ветка kValidateErrorOneOfMatch
107     Возвращает RAPIDJSON_ERROR_STRING("Property matched more than one of the sub-schemas specified by 'oneOf', indices '%matches'.")
108   Ветка kValidateErrorAllOf
108     Возвращает RAPIDJSON_ERROR_STRING("Property did not match all of the sub-schemas specified by 'allOf', refer to following errors.")
109   Ветка kValidateErrorAnyOf
109     Возвращает RAPIDJSON_ERROR_STRING("Property did not match any of the sub-schemas specified by 'anyOf', refer to following errors.")
110   Ветка kValidateErrorNot
110     Возвращает RAPIDJSON_ERROR_STRING("Property matched the sub-schema specified by 'not'.")
112   Ветка kValidateErrorReadOnly
112     Возвращает RAPIDJSON_ERROR_STRING("Property is read-only but has been provided when validation is for writing.")
113   Ветка kValidateErrorWriteOnly
113     Возвращает RAPIDJSON_ERROR_STRING("Property is write-only but has been provided when validation is for reading.")
115   Ветка default
115     Возвращает RAPIDJSON_ERROR_STRING("Unknown error.")
```

<a id="sym-1898685"></a>

## GetSchemaError_En

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/en.h, строка 127 · function

```
const RAPIDJSON_ERROR_CHARTYPE * GetSchemaError_En(SchemaErrorCode schemaErrorCode)
```

AST · строки 127–147

```
128 Выбор ветви — switch (schemaErrorCode)
129   Ветка kSchemaErrorNone
129     Возвращает RAPIDJSON_ERROR_STRING("No error.")
131   Ветка kSchemaErrorStartUnknown
131     Возвращает RAPIDJSON_ERROR_STRING("Pointer '%value' to start of schema does not resolve to a location in the document.")
132   Ветка kSchemaErrorRefPlainName
132     Возвращает RAPIDJSON_ERROR_STRING("$ref fragment '%value' must be a JSON pointer.")
133   Ветка kSchemaErrorRefInvalid
133     Возвращает RAPIDJSON_ERROR_STRING("$ref must not be an empty string.")
134   Ветка kSchemaErrorRefPointerInvalid
134     Возвращает RAPIDJSON_ERROR_STRING("$ref fragment '%value' is not a valid JSON pointer at offset '%offset'.")
135   Ветка kSchemaErrorRefUnknown
135     Возвращает RAPIDJSON_ERROR_STRING("$ref '%value' does not resolve to a location in the target document.")
136   Ветка kSchemaErrorRefCyclical
136     Возвращает RAPIDJSON_ERROR_STRING("$ref '%value' is cyclical.")
137   Ветка kSchemaErrorRefNoRemoteProvider
137     Возвращает RAPIDJSON_ERROR_STRING("$ref is remote but there is no remote provider.")
138   Ветка kSchemaErrorRefNoRemoteSchema
138     Возвращает RAPIDJSON_ERROR_STRING("$ref '%value' is remote but the remote provider did not return a schema.")
139   Ветка kSchemaErrorRegexInvalid
139     Возвращает RAPIDJSON_ERROR_STRING("Invalid regular expression '%value' in 'pattern' or 'patternProperties'.")
140   Ветка kSchemaErrorSpecUnknown
140     Возвращает RAPIDJSON_ERROR_STRING("JSON schema draft or OpenAPI version is not recognized.")
141   Ветка kSchemaErrorSpecUnsupported
141     Возвращает RAPIDJSON_ERROR_STRING("JSON schema draft or OpenAPI version is not supported.")
142   Ветка kSchemaErrorSpecIllegal
142     Возвращает RAPIDJSON_ERROR_STRING("Both JSON schema draft and OpenAPI version found in document.")
143   Ветка kSchemaErrorReadOnlyAndWriteOnly
143     Возвращает RAPIDJSON_ERROR_STRING("Property must not be both 'readOnly' and 'writeOnly'.")
145   Ветка default
145     Возвращает RAPIDJSON_ERROR_STRING("Unknown error.")
```

<a id="sym-1898686"></a>

## GetPointerParseError_En

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/en.h, строка 157 · function

```
const RAPIDJSON_ERROR_CHARTYPE * GetPointerParseError_En(PointerParseErrorCode pointerParseErrorCode)
```

AST · строки 157–168

```
158 Выбор ветви — switch (pointerParseErrorCode)
159   Ветка kPointerParseErrorNone
159     Возвращает RAPIDJSON_ERROR_STRING("No error.")
161   Ветка kPointerParseErrorTokenMustBeginWithSolidus
161     Возвращает RAPIDJSON_ERROR_STRING("A token must begin with a '/'.")
162   Ветка kPointerParseErrorInvalidEscape
162     Возвращает RAPIDJSON_ERROR_STRING("Invalid escape.")
163   Ветка kPointerParseErrorInvalidPercentEncoding
163     Возвращает RAPIDJSON_ERROR_STRING("Invalid percent encoding in URI fragment.")
164   Ветка kPointerParseErrorCharacterMustPercentEncode
164     Возвращает RAPIDJSON_ERROR_STRING("A character must be percent encoded in a URI fragment.")
166   Ветка default
166     Возвращает RAPIDJSON_ERROR_STRING("Unknown error.")
```

<a id="sym-1898687"></a>

## ParseResult::ParseResult

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 111 · function

```
ParseResult::ParseResult()
```

AST · строки 111–111

```
111 Инициализирует — : code_(kParseErrorNone), offset_(0)
111 Пустое тело функции.
```

<a id="sym-1898688"></a>

## ParseResult::ParseResult

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 113 · function

```
ParseResult::ParseResult(ParseErrorCode code,size_t offset)
```

AST · строки 113–113

```
113 Инициализирует — : code_(code), offset_(offset)
113 Пустое тело функции.
```

<a id="sym-1898689"></a>

## ParseResult::Code

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 116 · function

```
ParseErrorCode ParseResult::Code() const
```

AST · строки 116–116

```
116 Возвращает code_
```

<a id="sym-1898690"></a>

## ParseResult::Offset

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 118 · function

```
size_t ParseResult::Offset() const
```

AST · строки 118–118

```
118 Возвращает offset_
```

<a id="sym-1898691"></a>

## ParseResult::operator BooleanType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 121 · function

```
ParseResult::operator BooleanType() const
```

Границы Ctags · строки 121–121

```
121 Возвращает !IsError() ? &ParseResult::IsError : NULL
```

<a id="sym-1898692"></a>

## ParseResult::IsError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 123 · function

```
bool ParseResult::IsError() const
```

Результат определяет оператор != для левого операнда code_ и правого операнда kParseErrorNone.

AST · строки 123–123

```
123 Возвращает code_ != kParseErrorNone
```

<a id="sym-1898693"></a>

## ParseResult::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 125 · function

```
bool ParseResult::operator ==(const ParseResult & that) const
```

Результат определяет оператор == для левого операнда code_ и правого операнда that.code_.

AST · строки 125–125

```
125 Возвращает code_ == that.code_
```

<a id="sym-1898694"></a>

## ParseResult::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 126 · function

```
bool ParseResult::operator ==(ParseErrorCode code) const
```

Результат определяет оператор == для левого операнда code_ и правого операнда code.

AST · строки 126–126

```
126 Возвращает code_ == code
```

<a id="sym-1898695"></a>

## operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 127 · function

```
bool operator ==(ParseErrorCode code,const ParseResult & err)
```

Результат определяет оператор == для левого операнда code и правого операнда err.code_.

AST · строки 127–127

```
127 Возвращает code == err.code_
```

<a id="sym-1898696"></a>

## ParseResult::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 129 · function

```
bool ParseResult::operator !=(const ParseResult & that) const
```

AST · строки 129–129

```
129 Возвращает !(*this == that)
```

<a id="sym-1898697"></a>

## ParseResult::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 130 · function

```
bool ParseResult::operator !=(ParseErrorCode code) const
```

AST · строки 130–130

```
130 Возвращает !(*this == code)
```

<a id="sym-1898698"></a>

## operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 131 · function

```
bool operator !=(ParseErrorCode code,const ParseResult & err)
```

Результат определяет оператор != для левого операнда err и правого операнда code.

AST · строки 131–131

```
131 Возвращает err != code
```

<a id="sym-1898699"></a>

## ParseResult::Clear

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 134 · function

```
void ParseResult::Clear()
```

Передаёт управление Set с аргументами kParseErrorNone. Сам вызов записан как отдельная инструкция.

AST · строки 134–134

```
134 Вызывает Set(kParseErrorNone)
```

<a id="sym-1898700"></a>

## ParseResult::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/error/error.h, строка 136 · function

```
void ParseResult::Set(ParseErrorCode code,size_t offset=0)
```

AST · строки 136–136

```
136 Записывает в code_ значение code
136 Записывает в offset_ значение offset
```

<a id="sym-1898701"></a>

## FileReadStream::FileReadStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 44 · function

```
FileReadStream::FileReadStream(std::FILE * fp,char * buffer,size_t bufferSize)
```

AST · строки 44–48

```
44 Инициализирует — : fp_(fp), buffer_(buffer), bufferSize_(bufferSize), bufferLast_(0), current_(buffer_), readCount_(0), count_(0), eof_(false)
45 Вызывает RAPIDJSON_ASSERT(fp_ != 0)
46 Вызывает RAPIDJSON_ASSERT(bufferSize >= 4)
47 Вызывает Read()
```

<a id="sym-1898702"></a>

## FileReadStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 50 · function

```
Ch FileReadStream::Peek() const
```

AST · строки 50–50

```
50 Возвращает *current_
```

<a id="sym-1898703"></a>

## FileReadStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 51 · function

```
Ch FileReadStream::Take()
```

AST · строки 51–51

```
51 Объявляет — Ch c = *current_;
51 Вызывает Read()
51 Возвращает c
```

<a id="sym-1898704"></a>

## FileReadStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 52 · function

```
size_t FileReadStream::Tell() const
```

AST · строки 52–52

```
52 Возвращает count_ + static_cast<size_t>(current_ - buffer_)
```

<a id="sym-1898705"></a>

## FileReadStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 55 · function

```
void FileReadStream::Put(Ch)
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898706"></a>

## FileReadStream::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 56 · function

```
void FileReadStream::Flush()
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 56–56

```
56 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898707"></a>

## FileReadStream::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 57 · function

```
Ch * FileReadStream::PutBegin()
```

AST · строки 57–57

```
57 Вызывает RAPIDJSON_ASSERT(false)
57 Возвращает 0
```

<a id="sym-1898708"></a>

## FileReadStream::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 58 · function

```
size_t FileReadStream::PutEnd(Ch *)
```

AST · строки 58–58

```
58 Вызывает RAPIDJSON_ASSERT(false)
58 Возвращает 0
```

<a id="sym-1898709"></a>

## FileReadStream::Peek4

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 61 · function

```
const Ch * FileReadStream::Peek4() const
```

AST · строки 61–63

```
62 Возвращает (current_ + 4 - !eof_ <= bufferLast_) ? current_ : 0
```

<a id="sym-1898710"></a>

## FileReadStream::Read

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filereadstream.h, строка 66 · function

```
void FileReadStream::Read()
```

AST · строки 66–81

```
67 Если (current_ < bufferLast_)
68   Операция — ++current_
69 Иначе
69   Если (!eof_)
70     Обновляет count_ операцией += с readCount_
71     Записывает в readCount_ значение std::fread(buffer_, 1, bufferSize_, fp_)
72     Записывает в bufferLast_ значение buffer_ + readCount_ - 1
73     Записывает в current_ значение buffer_
75     Если (readCount_ < bufferSize_)
76       Записывает в buffer_[readCount_] значение '\0'
77       Операция — ++bufferLast_
78       Записывает в eof_ значение true
```

<a id="sym-1898711"></a>

## FileWriteStream::FileWriteStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 36 · function

```
FileWriteStream::FileWriteStream(std::FILE * fp,char * buffer,size_t bufferSize)
```

AST · строки 36–38

```
36 Инициализирует — : fp_(fp), buffer_(buffer), bufferEnd_(buffer + bufferSize), current_(buffer_)
37 Вызывает RAPIDJSON_ASSERT(fp_ != 0)
```

<a id="sym-1898712"></a>

## FileWriteStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 40 · function

```
void FileWriteStream::Put(char c)
```

AST · строки 40–45

```
41 Если (current_ >= bufferEnd_)
42   Вызывает Flush()
44 Записывает в *current_++ значение c
```

<a id="sym-1898713"></a>

## FileWriteStream::PutN

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 47 · function

```
void FileWriteStream::PutN(char c,size_t n)
```

AST · строки 47–61

```
48 Объявляет — size_t avail = static_cast<size_t>(bufferEnd_ - current_);
49 Цикл с условием — while (n > avail)
50   Вызывает std::memset(current_, c, avail)
51   Обновляет current_ операцией += с avail
52   Вызывает Flush()
53   Обновляет n операцией -= с avail
54   Записывает в avail значение static_cast<size_t>(bufferEnd_ - current_)
57 Если (n > 0)
58   Вызывает std::memset(current_, c, n)
59   Обновляет current_ операцией += с n
```

<a id="sym-1898714"></a>

## FileWriteStream::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 63 · function

```
void FileWriteStream::Flush()
```

AST · строки 63–72

```
64 Если (current_ != buffer_)
65   Объявляет — size_t result = std::fwrite(buffer_, 1, static_cast<size_t>(current_ - buffer_), fp_);
66   Если (result < static_cast<size_t>(current_ - buffer_))
70   Записывает в current_ значение buffer_
```

<a id="sym-1898715"></a>

## FileWriteStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 75 · function

```
char FileWriteStream::Peek() const
```

AST · строки 75–75

```
75 Вызывает RAPIDJSON_ASSERT(false)
75 Возвращает 0
```

<a id="sym-1898716"></a>

## FileWriteStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 76 · function

```
char FileWriteStream::Take()
```

AST · строки 76–76

```
76 Вызывает RAPIDJSON_ASSERT(false)
76 Возвращает 0
```

<a id="sym-1898717"></a>

## FileWriteStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 77 · function

```
size_t FileWriteStream::Tell() const
```

AST · строки 77–77

```
77 Вызывает RAPIDJSON_ASSERT(false)
77 Возвращает 0
```

<a id="sym-1898718"></a>

## FileWriteStream::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 78 · function

```
char * FileWriteStream::PutBegin()
```

AST · строки 78–78

```
78 Вызывает RAPIDJSON_ASSERT(false)
78 Возвращает 0
```

<a id="sym-1898719"></a>

## FileWriteStream::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 79 · function

```
size_t FileWriteStream::PutEnd(char *)
```

AST · строки 79–79

```
79 Вызывает RAPIDJSON_ASSERT(false)
79 Возвращает 0
```

<a id="sym-1898720"></a>

## FileWriteStream::FileWriteStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 83 · prototype

```
FileWriteStream::FileWriteStream(const FileWriteStream &)
```

Комментарий исходника

```
Prohibit copy constructor & assignment operator.
```

<a id="sym-1898721"></a>

## FileWriteStream::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 84 · prototype

```
FileWriteStream & FileWriteStream::operator =(const FileWriteStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898722"></a>

## PutN

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/filewritestream.h, строка 94 · function

```
void PutN(FileWriteStream & stream,char c,size_t n)
```

Передаёт управление stream.PutN с аргументами c, n. Сам вызов записан как отдельная инструкция.

AST · строки 94–96

```
95 Вызывает stream.PutN(c, n)
```

<a id="sym-1898723"></a>

## internal::BigInteger::BigInteger

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 36 · function

```
internal::BigInteger::BigInteger(const BigInteger & rhs)
```

AST · строки 36–38

```
36 Инициализирует — : count_(rhs.count_)
37 Вызывает std::memcpy(digits_, rhs.digits_, count_ * sizeof(Type))
```

<a id="sym-1898724"></a>

## internal::BigInteger::BigInteger

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 40 · function

```
internal::BigInteger::BigInteger(uint64_t u)
```

AST · строки 40–42

```
40 Инициализирует — : count_(1)
41 Записывает в digits_[0] значение u
```

<a id="sym-1898725"></a>

## internal::BigInteger::BigInteger

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 45 · function

```
internal::BigInteger::BigInteger(const Ch * decimals,size_t length)
```

AST · строки 45–58

```
45 Инициализирует — : count_(1)
46 Вызывает RAPIDJSON_ASSERT(length > 0)
47 Записывает в digits_[0] значение 0
48 Объявляет — size_t i = 0;
49 Объявляет — const size_t kMaxDigitPerIteration = 19;
50 Цикл с условием — while (length >= kMaxDigitPerIteration)
51   Вызывает AppendDecimal64(decimals + i, decimals + i + kMaxDigitPerIteration)
52   Обновляет length операцией -= с kMaxDigitPerIteration
53   Обновляет i операцией += с kMaxDigitPerIteration
56 Если (length > 0)
57   Вызывает AppendDecimal64(decimals + i, decimals + i + length)
```

<a id="sym-1898726"></a>

## internal::BigInteger::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 60 · function

```
BigInteger & internal::BigInteger::operator =(const BigInteger & rhs)
```

Границы Ctags · строки 60–67

```
62 Если (this != &rhs)
63   Записывает в count_ значение rhs.count_
64   Вызывает std::memcpy(digits_, rhs.digits_, count_ * sizeof(Type))
66 Возвращает *this
```

<a id="sym-1898727"></a>

## internal::BigInteger::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 69 · function

```
BigInteger & internal::BigInteger::operator =(uint64_t u)
```

Границы Ctags · строки 69–73

```
70 Записывает в digits_[0] значение u
71 Записывает в count_ значение 1
72 Возвращает *this
```

<a id="sym-1898728"></a>

## internal::BigInteger::operator +=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 75 · function

```
BigInteger & internal::BigInteger::operator +=(uint64_t u)
```

Границы Ctags · строки 75–90

```
76 Объявляет — Type backup = digits_[0];
77 Обновляет digits_[0] операцией += с u
78 Цикл — for (size_t i = 0; i < count_ - 1; i++)
79   Если (digits_[i] >= backup)
80     Возвращает *this
81   Записывает в backup значение digits_[i + 1]
82   Обновляет digits_[i + 1] операцией += с 1
86 Если (digits_[count_ - 1] < backup)
87   Вызывает PushBack(1)
89 Возвращает *this
```

<a id="sym-1898729"></a>

## internal::BigInteger::operator *=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 92 · function

```
BigInteger & internal::BigInteger::operator *=(uint64_t u)
```

Границы Ctags · строки 92–108

```
93 Если (u == 0)
93   Возвращает *this = 0
94 Если (u == 1)
94   Возвращает *this
95 Если (*this == 1)
95   Возвращает *this = u
97 Объявляет — uint64_t k = 0;
98 Цикл — for (size_t i = 0; i < count_; i++)
99   Объявляет — uint64_t hi;
100   Записывает в digits_[i] значение MulAdd64(digits_[i], u, k, &hi)
101   Записывает в k значение hi
104 Если (k > 0)
105   Вызывает PushBack(k)
107 Возвращает *this
```

<a id="sym-1898730"></a>

## internal::BigInteger::operator *=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 110 · function

```
BigInteger & internal::BigInteger::operator *=(uint32_t u)
```

Границы Ctags · строки 110–131

```
111 Если (u == 0)
111   Возвращает *this = 0
112 Если (u == 1)
112   Возвращает *this
113 Если (*this == 1)
113   Возвращает *this = u
115 Объявляет — uint64_t k = 0;
116 Цикл — for (size_t i = 0; i < count_; i++)
117   Объявляет — const uint64_t c = digits_[i] >> 32;
118   Объявляет — const uint64_t d = digits_[i] & 0xFFFFFFFF;
119   Объявляет — const uint64_t uc = u * c;
120   Объявляет — const uint64_t ud = u * d;
121   Объявляет — const uint64_t p0 = ud + k;
122   Объявляет — const uint64_t p1 = uc + (p0 >> 32);
123   Записывает в digits_[i] значение (p0 & 0xFFFFFFFF) | (p1 << 32)
124   Записывает в k значение p1 >> 32
127 Если (k > 0)
128   Вызывает PushBack(k)
130 Возвращает *this
```

<a id="sym-1898731"></a>

## internal::BigInteger::operator <<=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 133 · function

```
BigInteger & internal::BigInteger::operator <<=(size_t shift)
```

Границы Ctags · строки 133–157

```
134 Если (IsZero() || shift == 0)
134   Возвращает *this
136 Объявляет — size_t offset = shift / kTypeBit;
137 Объявляет — size_t interShift = shift % kTypeBit;
138 Вызывает RAPIDJSON_ASSERT(count_ + offset <= kCapacity)
140 Если (interShift == 0)
141   Вызывает std::memmove(digits_ + offset, digits_, count_ * sizeof(Type))
142   Обновляет count_ операцией += с offset
144 Иначе
145   Записывает в digits_[count_] значение 0
146   Цикл — for (size_t i = count_; i > 0; i--)
147     Записывает в digits_[i + offset] значение (digits_[i] << interShift) | (digits_[i - 1] >> (kTypeBit - interShift))
148   Записывает в digits_[offset] значение digits_[0] << interShift
149   Обновляет count_ операцией += с offset
150   Если (digits_[count_])
151     Операция — count_++
154 Вызывает std::memset(digits_, 0, offset * sizeof(Type))
156 Возвращает *this
```

<a id="sym-1898732"></a>

## internal::BigInteger::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 159 · function

```
bool internal::BigInteger::operator ==(const BigInteger & rhs) const
```

AST · строки 159–161

```
160 Возвращает count_ == rhs.count_ && std::memcmp(digits_, rhs.digits_, count_ * sizeof(Type)) == 0
```

<a id="sym-1898733"></a>

## internal::BigInteger::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 163 · function

```
bool internal::BigInteger::operator ==(const Type rhs) const
```

AST · строки 163–165

```
164 Возвращает count_ == 1 && digits_[0] == rhs
```

<a id="sym-1898734"></a>

## internal::BigInteger::MultiplyPow5

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 167 · function

```
BigInteger & internal::BigInteger::MultiplyPow5(unsigned exp)
```

Границы Ctags · строки 167–187

```
168 Объявляет — static const uint32_t kPow5[12] = { 5, 5 * 5, 5 * 5 * 5, 5 * 5 * 5 * 5, 5 * 5 * 5 * 5 * 5, 5 * 5 * 5 * 5 * 5 * 5, 5 * 5 * 5 * 5 * 5 * 5 * 5, 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5, 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5, 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5, 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5, 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 * 5 };
182 Если (exp == 0)
182   Возвращает *this
183 Цикл — for (; exp >= 27; exp -= 27)
183   Обновляет *this операцией *= с RAPIDJSON_UINT64_C2(0X6765C793, 0XFA10079D)
184 Цикл — for (; exp >= 13; exp -= 13)
184   Обновляет *this операцией *= с static_cast<uint32_t>(1220703125u)
185 Если (exp > 0)
185   Обновляет *this операцией *= с kPow5[exp - 1]
186 Возвращает *this
```

<a id="sym-1898735"></a>

## internal::BigInteger::Difference

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 191 · function

```
bool internal::BigInteger::Difference(const BigInteger & rhs,BigInteger * out) const
```

AST · строки 191–211

```
192 Объявляет — int cmp = Compare(rhs);
193 Вызывает RAPIDJSON_ASSERT(cmp != 0)
194 Объявляет — const BigInteger *a, *b;
195 Объявляет — bool ret;
196 Если (cmp < 0)
196   Записывает в a значение &rhs
196   Записывает в b значение this
196   Записывает в ret значение true
197 Иначе
197   Записывает в a значение this
197   Записывает в b значение &rhs
197   Записывает в ret значение false
199 Объявляет — Type borrow = 0;
200 Цикл — for (size_t i = 0; i < a->count_; i++)
201   Объявляет — Type d = a->digits_[i] - borrow;
202   Если (i < b->count_)
203     Обновляет d операцией -= с b->digits_[i]
204   Записывает в borrow значение (d > a->digits_[i]) ? 1 : 0
205   Записывает в out->digits_[i] значение d
206   Если (d != 0)
207     Записывает в out->count_ значение i + 1
210 Возвращает ret
```

<a id="sym-1898736"></a>

## internal::BigInteger::Compare

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 213 · function

```
int internal::BigInteger::Compare(const BigInteger & rhs) const
```

AST · строки 213–222

```
214 Если (count_ != rhs.count_)
215   Возвращает count_ < rhs.count_ ? -1 : 1
217 Цикл — for (size_t i = count_; i-- > 0;)
218   Если (digits_[i] != rhs.digits_[i])
219     Возвращает digits_[i] < rhs.digits_[i] ? -1 : 1
221 Возвращает 0
```

<a id="sym-1898737"></a>

## internal::BigInteger::GetCount

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 224 · function

```
size_t internal::BigInteger::GetCount() const
```

AST · строки 224–224

```
224 Возвращает count_
```

<a id="sym-1898738"></a>

## internal::BigInteger::GetDigit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 225 · function

```
Type internal::BigInteger::GetDigit(size_t index) const
```

AST · строки 225–225

```
225 Вызывает RAPIDJSON_ASSERT(index < count_)
225 Возвращает digits_[index]
```

<a id="sym-1898739"></a>

## internal::BigInteger::IsZero

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 226 · function

```
bool internal::BigInteger::IsZero() const
```

AST · строки 226–226

```
226 Возвращает count_ == 1 && digits_[0] == 0
```

<a id="sym-1898740"></a>

## internal::BigInteger::AppendDecimal64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 230 · function

```
void internal::BigInteger::AppendDecimal64(const Ch * begin,const Ch * end)
```

AST · строки 230–238

```
231 Объявляет — uint64_t u = ParseUint64(begin, end);
232 Если (IsZero())
233   Записывает в *this значение u
234 Иначе
235   Объявляет — unsigned exp = static_cast<unsigned>(end - begin);
236   Обновляет (MultiplyPow5(exp) <<= exp) операцией += с u
```

<a id="sym-1898741"></a>

## internal::BigInteger::PushBack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 240 · function

```
void internal::BigInteger::PushBack(Type digit)
```

AST · строки 240–243

```
241 Вызывает RAPIDJSON_ASSERT(count_ < kCapacity)
242 Записывает в digits_[count_++] значение digit
```

<a id="sym-1898742"></a>

## internal::BigInteger::ParseUint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 246 · function

```
uint64_t internal::BigInteger::ParseUint64(const Ch * begin,const Ch * end)
```

AST · строки 246–253

```
247 Объявляет — uint64_t r = 0;
248 Цикл — for (const Ch* p = begin; p != end; ++p)
249   Вызывает RAPIDJSON_ASSERT(*p >= Ch('0') && *p <= Ch('9'))
250   Записывает в r значение r * 10u + static_cast<unsigned>(*p - Ch('0'))
252 Возвращает r
```

<a id="sym-1898743"></a>

## internal::BigInteger::MulAdd64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/biginteger.h, строка 256 · function

```
uint64_t internal::BigInteger::MulAdd64(uint64_t a,uint64_t b,uint64_t k,uint64_t * outHigh)
```

AST · строки 256–284

```
257 Ветка препроцессора — #if defined(_MSC_VER) && defined(_M_AMD64)
258   Объявляет — uint64_t low = _umul128(a, b, outHigh) + k;
259   Если (low < k)
260     Операция — (*outHigh)++
261   Возвращает low
262   Ветка препроцессора — #elif defined(__GNUC__) && (__GNUC__ > 4 || (__GNUC__ == 4 && __GNUC_MINOR__ >= 6)) && defined(__x86_64__)
263     Операция — __extension__ typedef unsigned __int128 uint128;
264     Объявляет — uint128 p = static_cast<uint128>(a) * static_cast<uint128>(b);
265     Обновляет p операцией += с k
266     Записывает в *outHigh значение static_cast<uint64_t>(p >> 64)
267     Возвращает static_cast<uint64_t>(p)
268     Ветка препроцессора — #else
269       Объявляет — const uint64_t a0 = a & 0xFFFFFFFF, a1 = a >> 32, b0 = b & 0xFFFFFFFF, b1 = b >> 32;
270       Объявляет — uint64_t x0 = a0 * b0, x1 = a0 * b1, x2 = a1 * b0, x3 = a1 * b1;
271       Обновляет x1 операцией += с (x0 >> 32)
272       Обновляет x1 операцией += с x2
273       Если (x1 < x2)
274         Обновляет x3 операцией += с (static_cast<uint64_t>(1) << 32)
275       Объявляет — uint64_t lo = (x1 << 32) + (x0 & 0xFFFFFFFF);
276       Объявляет — uint64_t hi = x3 + (x1 >> 32);
278       Обновляет lo операцией += с k
279       Если (lo < k)
280         Операция — hi++
281       Записывает в *outHigh значение hi
282       Возвращает lo
```

<a id="sym-1898744"></a>

## internal::clzll

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/clzll.h, строка 32 · function

```
uint32_t internal::clzll(uint64_t x)
```

AST · строки 32–64

```
35 Вызывает RAPIDJSON_ASSERT(x != 0)
37 Ветка препроцессора — #if defined(_MSC_VER) && !defined(UNDER_CE)
38   Объявляет — unsigned long r = 0;
39   Ветка препроцессора — #if defined(_WIN64)
40     Вызывает _BitScanReverse64(&r, x)
41     Ветка препроцессора — #else
43       Если (_BitScanReverse(&r, static_cast<uint32_t>(x >> 32)))
44         Возвращает 63 - (r + 32)
47       Вызывает _BitScanReverse(&r, static_cast<uint32_t>(x & 0xFFFFFFFF))
50   Возвращает 63 - r
51   Ветка препроцессора — #elif (defined(__GNUC__) && __GNUC__ >= 4) || RAPIDJSON_HAS_BUILTIN(__builtin_clzll)
53     Возвращает static_cast<uint32_t>(__builtin_clzll(x))
54     Ветка препроцессора — #else
56       Объявляет — uint32_t r = 0;
57       Цикл с условием — while (!(x & (static_cast<uint64_t>(1) << 63)))
58         Обновляет x операцией <<= с 1
59         Операция — ++r
62       Возвращает r
```

<a id="sym-1898745"></a>

## internal::DiyFp::DiyFp

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 49 · function

```
internal::DiyFp::DiyFp()
```

AST · строки 49–49

```
49 Инициализирует — : f(), e()
49 Пустое тело функции.
```

<a id="sym-1898746"></a>

## internal::DiyFp::DiyFp

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 51 · function

```
internal::DiyFp::DiyFp(uint64_t fp,int exp)
```

AST · строки 51–51

```
51 Инициализирует — : f(fp), e(exp)
51 Пустое тело функции.
```

<a id="sym-1898747"></a>

## internal::DiyFp::DiyFp

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 53 · function

```
internal::DiyFp::DiyFp(double d)
```

AST · строки 53–69

```
54 Объявляет — union { double d; uint64_t u64; } u = { d };
59 Объявляет — int biased_e = static_cast<int>((u.u64 & kDpExponentMask) >> kDpSignificandSize);
60 Объявляет — uint64_t significand = (u.u64 & kDpSignificandMask);
61 Если (biased_e != 0)
62   Записывает в f значение significand + kDpHiddenBit
63   Записывает в e значение biased_e - kDpExponentBias
65 Иначе
66   Записывает в f значение significand
67   Записывает в e значение kDpMinExponent + 1
```

<a id="sym-1898748"></a>

## internal::DiyFp::operator -

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 71 · function

```
DiyFp internal::DiyFp::operator -(const DiyFp & rhs) const
```

Возвращает результат DiyFp с аргументами f - rhs.f, e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает DiyFp(f - rhs.f, e)
```

<a id="sym-1898749"></a>

## internal::DiyFp::operator *

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 75 · function

```
DiyFp internal::DiyFp::operator *(const DiyFp & rhs) const
```

AST · строки 75–104

```
76 Ветка препроцессора — #if defined(_MSC_VER) && defined(_M_AMD64)
77   Объявляет — uint64_t h;
78   Объявляет — uint64_t l = _umul128(f, rhs.f, &h);
79   Если (l & (uint64_t(1) << 63))
80     Операция — h++
81   Возвращает DiyFp(h, e + rhs.e + 64)
82   Ветка препроцессора — #elif defined(__GNUC__) && (__GNUC__ > 4 || (__GNUC__ == 4 && __GNUC_MINOR__ >= 6)) && defined(__x86_64__)
83     Операция — __extension__ typedef unsigned __int128 uint128;
84     Объявляет — uint128 p = static_cast<uint128>(f) * static_cast<uint128>(rhs.f);
85     Объявляет — uint64_t h = static_cast<uint64_t>(p >> 64);
86     Объявляет — uint64_t l = static_cast<uint64_t>(p);
87     Если (l & (uint64_t(1) << 63))
88       Операция — h++
89     Возвращает DiyFp(h, e + rhs.e + 64)
90     Ветка препроцессора — #else
91       Объявляет — const uint64_t M32 = 0xFFFFFFFF;
92       Объявляет — const uint64_t a = f >> 32;
93       Объявляет — const uint64_t b = f & M32;
94       Объявляет — const uint64_t c = rhs.f >> 32;
95       Объявляет — const uint64_t d = rhs.f & M32;
96       Объявляет — const uint64_t ac = a * c;
97       Объявляет — const uint64_t bc = b * c;
98       Объявляет — const uint64_t ad = a * d;
99       Объявляет — const uint64_t bd = b * d;
100       Объявляет — uint64_t tmp = (bd >> 32) + (ad & M32) + (bc & M32);
101       Обновляет tmp операцией += с 1U << 31
102       Возвращает DiyFp(ac + (ad >> 32) + (bc >> 32) + (tmp >> 32), e + rhs.e + 64)
```

<a id="sym-1898750"></a>

## internal::DiyFp::Normalize

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 106 · function

```
DiyFp internal::DiyFp::Normalize() const
```

AST · строки 106–109

```
107 Объявляет — int s = static_cast<int>(clzll(f));
108 Возвращает DiyFp(f << s, e - s)
```

<a id="sym-1898751"></a>

## internal::DiyFp::NormalizeBoundary

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 111 · function

```
DiyFp internal::DiyFp::NormalizeBoundary() const
```

AST · строки 111–120

```
112 Объявляет — DiyFp res = *this;
113 Цикл с условием — while (!(res.f & (kDpHiddenBit << 1)))
114   Обновляет res.f операцией <<= с 1
115   Операция — res.e--
117 Обновляет res.f операцией <<= с (kDiySignificandSize - kDpSignificandSize - 2)
118 Записывает в res.e значение res.e - (kDiySignificandSize - kDpSignificandSize - 2)
119 Возвращает res
```

<a id="sym-1898752"></a>

## internal::DiyFp::NormalizedBoundaries

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 122 · function

```
void internal::DiyFp::NormalizedBoundaries(DiyFp * minus,DiyFp * plus) const
```

AST · строки 122–129

```
123 Объявляет — DiyFp pl = DiyFp((f << 1) + 1, e - 1).NormalizeBoundary();
124 Объявляет — DiyFp mi = (f == kDpHiddenBit) ? DiyFp((f << 2) - 1, e - 2) : DiyFp((f << 1) - 1, e - 1);
125 Обновляет mi.f операцией <<= с mi.e - pl.e
126 Записывает в mi.e значение pl.e
127 Записывает в *plus значение pl
128 Записывает в *minus значение mi
```

<a id="sym-1898753"></a>

## internal::DiyFp::ToDouble

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 131 · function

```
double internal::DiyFp::ToDouble() const
```

AST · строки 131–149

```
132 Объявляет — union { double d; uint64_t u64; }u;
136 Вызывает RAPIDJSON_ASSERT(f <= kDpHiddenBit + kDpSignificandMask)
137 Если (e < kDpDenormalExponent)
139   Возвращает 0.0
141 Если (e >= kDpMaxExponent)
143   Возвращает std::numeric_limits<double>::infinity()
145 Объявляет — const uint64_t be = (e == kDpDenormalExponent && (f & kDpHiddenBit) == 0) ? 0 : static_cast<uint64_t>(e + kDpExponentBias);
147 Записывает в u.u64 значение (f & kDpSignificandMask) | (be << kDpSignificandSize)
148 Возвращает u.d
```

<a id="sym-1898754"></a>

## internal::GetCachedPowerByIndex

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 165 · function

```
DiyFp internal::GetCachedPowerByIndex(size_t index)
```

AST · строки 165–226

```
167 Объявляет — static const uint64_t kCachedPowers_F[] = { RAPIDJSON_UINT64_C2(0xfa8fd5a0, 0x081c0288), RAPIDJSON_UINT64_C2(0xbaaee17f, 0xa23ebf76), RAPIDJSON_UINT64_C2(0x8b16fb20, 0x3055ac76), RAPIDJSON_UINT64_C2(0xcf42894a, 0x5dce35ea), RAPIDJSON_UINT64_C2(0x9a6bb0aa, 0x55653b2d), RAPIDJSON_UINT64_C2(0xe61acf03, 0x3d1a45df), RAPIDJSON_UINT64_C2(0xab70fe17, 0xc79ac6ca), RAPIDJSON_UINT64_C2(0xff77b1fc, 0xbebcdc4f), RAPIDJSON_UINT64_C2(0xbe5691ef, 0x416bd60c), RAPIDJSON_UINT64_C2(0x8dd01fad, 0x907ffc3c), RAPIDJSON_UINT64_C2(0xd3515c28, 0x31559a83), RAPIDJSON_UINT64_C2(0x9d71ac8f, 0xada6c9b5), RAPIDJSON_UINT64_C2(0xea9c2277, 0x23ee8bcb), RAPIDJSON_UINT64_C2(0xaecc4991, 0x4078536d), RAPIDJSON_UINT64_C2(0x823c1279, 0x5db6ce57), RAPIDJSON_UINT64_C2(0xc2109436, 0x4dfb5637), RAPIDJSON_UINT64_C2(0x9096ea6f, 0x3848984f), RAPIDJSON_UINT64_C2(0xd77485cb, 0x25823ac7), RAPIDJSON_UINT64_C2(0xa086cfcd, 0x97bf97f4), RAPIDJSON_UINT64_C2(0xef340a98, 0x172aace5), RAPIDJSON_UINT64_C2(0xb23867fb, 0x2a35b28e), RAPIDJSON_UINT64_C2(0x84c8d4df, 0xd2c63f3b), RAPIDJSON_UINT64_C2(0xc5dd4427, 0x1ad3cdba), RAPIDJSON_UINT64_C2(0x936b9fce, 0xbb25c996), RAPIDJSON_UINT64_C2(0xdbac6c24, 0x7d62a584), RAPIDJSON_UINT64_C2(0xa3ab6658, 0x0d5fdaf6), RAPIDJSON_UINT64_C2(0xf3e2f893, 0xdec3f126), RAPIDJSON_UINT64_C2(0xb5b5ada8, 0xaaff80b8), RAPIDJSON_UINT64_C2(0x87625f05, 0x6c7c4a8b), RAPIDJSON_UINT64_C2(0xc9bcff60, 0x34c13053), RAPIDJSON_UINT64_C2(0x964e858c, 0x91ba2655), RAPIDJSON_UINT64_C2(0xdff97724, 0x70297ebd), RAPIDJSON_UINT64_C2(0xa6dfbd9f, 0xb8e5b88f), RAPIDJSON_UINT64_C2(0xf8a95fcf, 0x88747d94), RAPIDJSON_UINT64_C2(0xb9447093, 0x8fa89bcf), RAPIDJSON_UINT64_C2(0x8a08f0f8, 0xbf0f156b), RAPIDJSON_UINT64_C2(0xcdb02555, 0x653131b6), RAPIDJSON_UINT64_C2(0x993fe2c6, 0xd07b7fac), RAPIDJSON_UINT64_C2(0xe45c10c4, 0x2a2b3b06), RAPIDJSON_UINT64_C2(0xaa242499, 0x697392d3), RAPIDJSON_UINT64_C2(0xfd87b5f2, 0x8300ca0e), RAPIDJSON_UINT64_C2(0xbce50864, 0x92111aeb), RAPIDJSON_UINT64_C2(0x8cbccc09, 0x6f5088cc), RAPIDJSON_UINT64_C2(0xd1b71758, 0xe219652c), RAPIDJSON_UINT64_C2(0x9c400000, 0x00000000), RAPIDJSON_UINT64_C2(0xe8d4a510, 0x00000000), RAPIDJSON_UINT64_C2(0xad78ebc5, 0xac620000), RAPIDJSON_UINT64_C2(0x813f3978, 0xf8940984), RAPIDJSON_UINT64_C2(0xc097ce7b, 0xc90715b3), RAPIDJSON_UINT64_C2(0x8f7e32ce, 0x7bea5c70), RAPIDJSON_UINT64_C2(0xd5d238a4, 0xabe98068), RAPIDJSON_UINT64_C2(0x9f4f2726, 0x179a2245), RAPIDJSON_UINT64_C2(0xed63a231, 0xd4c4fb27), RAPIDJSON_UINT64_C2(0xb0de6538, 0x8cc8ada8), RAPIDJSON_UINT64_C2(0x83c7088e, 0x1aab65db), RAPIDJSON_UINT64_C2(0xc45d1df9, 0x42711d9a), RAPIDJSON_UINT64_C2(0x924d692c, 0xa61be758), RAPIDJSON_UINT64_C2(0xda01ee64, 0x1a708dea), RAPIDJSON_UINT64_C2(0xa26da399, 0x9aef774a), RAPIDJSON_UINT64_C2(0xf209787b, 0xb47d6b85), RAPIDJSON_UINT64_C2(0xb454e4a1, 0x79dd1877), RAPIDJSON_UINT64_C2(0x865b8692, 0x5b9bc5c2), RAPIDJSON_UINT64_C2(0xc83553c5, 0xc8965d3d), RAPIDJSON_UINT64_C2(0x952ab45c, 0xfa97a0b3), RAPIDJSON_UINT64_C2(0xde469fbd, 0x99a05fe3), RAPIDJSON_UINT64_C2(0xa59bc234, 0xdb398c25), RAPIDJSON_UINT64_C2(0xf6c69a72, 0xa3989f5c), RAPIDJSON_UINT64_C2(0xb7dcbf53, 0x54e9bece), RAPIDJSON_UINT64_C2(0x88fcf317, 0xf22241e2), RAPIDJSON_UINT64_C2(0xcc20ce9b, 0xd35c78a5), RAPIDJSON_UINT64_C2(0x98165af3, 0x7b2153df), RAPIDJSON_UINT64_C2(0xe2a0b5dc, 0x971f303a), RAPIDJSON_UINT64_C2(0xa8d9d153, 0x5ce3b396), RAPIDJSON_UINT64_C2(0xfb9b7cd9, 0xa4a7443c), RAPIDJSON_UINT64_C2(0xbb764c4c, 0xa7a44410), RAPIDJSON_UINT64_C2(0x8bab8eef, 0xb6409c1a), RAPIDJSON_UINT64_C2(0xd01fef10, 0xa657842c), RAPIDJSON_UINT64_C2(0x9b10a4e5, 0xe9913129), RAPIDJSON_UINT64_C2(0xe7109bfb, 0xa19c0c9d), RAPIDJSON_UINT64_C2(0xac2820d9, 0x623bf429), RAPIDJSON_UINT64_C2(0x80444b5e, 0x7aa7cf85), RAPIDJSON_UINT64_C2(0xbf21e440, 0x03acdd2d), RAPIDJSON_UINT64_C2(0x8e679c2f, 0x5e44ff8f), RAPIDJSON_UINT64_C2(0xd433179d, 0x9c8cb841), RAPIDJSON_UINT64_C2(0x9e19db92, 0xb4e31ba9), RAPIDJSON_UINT64_C2(0xeb96bf6e, 0xbadf77d9), RAPIDJSON_UINT64_C2(0xaf87023b, 0x9bf0ee6b) };
213 Объявляет — static const int16_t kCachedPowers_E[] = { -1220, -1193, -1166, -1140, -1113, -1087, -1060, -1034, -1007, -980, -954, -927, -901, -874, -847, -821, -794, -768, -741, -715, -688, -661, -635, -608, -582, -555, -529, -502, -475, -449, -422, -396, -369, -343, -316, -289, -263, -236, -210, -183, -157, -130, -103, -77, -50, -24, 3, 30, 56, 83, 109, 136, 162, 189, 216, 242, 269, 295, 322, 348, 375, 402, 428, 455, 481, 508, 534, 561, 588, 614, 641, 667, 694, 720, 747, 774, 800, 827, 853, 880, 907, 933, 960, 986, 1013, 1039, 1066 };
224 Вызывает RAPIDJSON_ASSERT(index < 87)
225 Возвращает DiyFp(kCachedPowers_F[index], kCachedPowers_E[index])
```

<a id="sym-1898755"></a>

## internal::GetCachedPower

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 228 · function

```
DiyFp internal::GetCachedPower(int e,int * K)
```

AST · строки 228–240

```
231 Объявляет — double dk = (-61 - e) * 0.30102999566398114 + 347;
232 Объявляет — int k = static_cast<int>(dk);
233 Если (dk - k > 0.0)
234   Операция — k++
236 Объявляет — unsigned index = static_cast<unsigned>((k >> 3) + 1);
237 Записывает в *K значение -(-348 + static_cast<int>(index << 3))
239 Возвращает GetCachedPowerByIndex(index)
```

<a id="sym-1898756"></a>

## internal::GetCachedPower10

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/diyfp.h, строка 242 · function

```
DiyFp internal::GetCachedPower10(int exp,int * outExp)
```

AST · строки 242–247

```
243 Вызывает RAPIDJSON_ASSERT(exp >= -348)
244 Объявляет — unsigned index = static_cast<unsigned>(exp + 348) / 8u;
245 Записывает в *outExp значение -348 + static_cast<int>(index) * 8
246 Возвращает GetCachedPowerByIndex(index)
```

<a id="sym-1898757"></a>

## internal::GrisuRound

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/dtoa.h, строка 35 · function

```
internal::GrisuRound(char * buffer,int len,uint64_t delta,uint64_t rest,uint64_t ten_kappa,uint64_t wp_w)
```

AST · строки 35–42

```
36 Цикл с условием — while (rest < wp_w && delta - rest >= ten_kappa && (rest + ten_kappa < wp_w || /// closer wp_w - rest > rest + ten_kappa - wp_w))
39   Операция — buffer[len - 1]--
40   Обновляет rest операцией += с ten_kappa
```

<a id="sym-1898758"></a>

## internal::CountDecimalDigit32

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/dtoa.h, строка 44 · function

```
int internal::CountDecimalDigit32(uint32_t n)
```

AST · строки 44–58

```
46 Если (n < 10)
46   Возвращает 1
47 Если (n < 100)
47   Возвращает 2
48 Если (n < 1000)
48   Возвращает 3
49 Если (n < 10000)
49   Возвращает 4
50 Если (n < 100000)
50   Возвращает 5
51 Если (n < 1000000)
51   Возвращает 6
52 Если (n < 10000000)
52   Возвращает 7
53 Если (n < 100000000)
53   Возвращает 8
57 Возвращает 9
```

<a id="sym-1898759"></a>

## internal::DigitGen

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/dtoa.h, строка 60 · function

```
void internal::DigitGen(const DiyFp & W,const DiyFp & Mp,uint64_t delta,char * buffer,int * len,int * K)
```

AST · строки 60–114

```
61 Объявляет — static const uint64_t kPow10[] = { 1ULL, 10ULL, 100ULL, 1000ULL, 10000ULL, 100000ULL, 1000000ULL, 10000000ULL, 100000000ULL, 1000000000ULL, 10000000000ULL, 100000000000ULL, 1000000000000ULL, 10000000000000ULL, 100000000000000ULL, 1000000000000000ULL, 10000000000000000ULL, 100000000000000000ULL, 1000000000000000000ULL, 10000000000000000000ULL };
66 Объявляет — const DiyFp one(uint64_t(1) << -Mp.e, Mp.e);
67 Объявляет — const DiyFp wp_w = Mp - W;
68 Объявляет — uint32_t p1 = static_cast<uint32_t>(Mp.f >> -one.e);
69 Объявляет — uint64_t p2 = Mp.f & (one.f - 1);
70 Объявляет — int kappa = CountDecimalDigit32(p1);
71 Записывает в *len значение 0
73 Цикл с условием — while (kappa > 0)
74   Объявляет — uint32_t d = 0;
75   Выбор ветви — switch (kappa)
76     Ветка 9
76       Записывает в d значение p1 / 100000000
76       Обновляет p1 операцией %= с 100000000
76       Выходит из ближайшего цикла или switch — break;
77     Ветка 8
77       Записывает в d значение p1 / 10000000
77       Обновляет p1 операцией %= с 10000000
77       Выходит из ближайшего цикла или switch — break;
78     Ветка 7
78       Записывает в d значение p1 / 1000000
78       Обновляет p1 операцией %= с 1000000
78       Выходит из ближайшего цикла или switch — break;
79     Ветка 6
79       Записывает в d значение p1 / 100000
79       Обновляет p1 операцией %= с 100000
79       Выходит из ближайшего цикла или switch — break;
80     Ветка 5
80       Записывает в d значение p1 / 10000
80       Обновляет p1 операцией %= с 10000
80       Выходит из ближайшего цикла или switch — break;
81     Ветка 4
81       Записывает в d значение p1 / 1000
81       Обновляет p1 операцией %= с 1000
81       Выходит из ближайшего цикла или switch — break;
82     Ветка 3
82       Записывает в d значение p1 / 100
82       Обновляет p1 операцией %= с 100
82       Выходит из ближайшего цикла или switch — break;
83     Ветка 2
83       Записывает в d значение p1 / 10
83       Обновляет p1 операцией %= с 10
83       Выходит из ближайшего цикла или switch — break;
84     Ветка 1
84       Записывает в d значение p1
84       Записывает в p1 значение 0
84       Выходит из ближайшего цикла или switch — break;
85     Ветка default
85       Операция — ;
87   Если (d || *len)
88     Записывает в buffer[(*len)++] значение static_cast<char>('0' + static_cast<char>(d))
89   Операция — kappa--
90   Объявляет — uint64_t tmp = (static_cast<uint64_t>(p1) << -one.e) + p2;
91   Если (tmp <= delta)
92     Обновляет *K операцией += с kappa
93     Вызывает GrisuRound(buffer, *len, delta, tmp, kPow10[kappa] << -one.e, wp_w.f)
94     Завершает вызов без значения
99 Цикл — for (;;)
100   Обновляет p2 операцией *= с 10
101   Обновляет delta операцией *= с 10
102   Объявляет — char d = static_cast<char>(p2 >> -one.e);
103   Если (d || *len)
104     Записывает в buffer[(*len)++] значение static_cast<char>('0' + d)
105   Обновляет p2 операцией &= с one.f - 1
106   Операция — kappa--
107   Если (p2 < delta)
108     Обновляет *K операцией += с kappa
109     Объявляет — int index = -kappa;
110     Вызывает GrisuRound(buffer, *len, delta, p2, one.f, wp_w.f * (index < 20 ? kPow10[index] : 0))
111     Завершает вызов без значения
```

<a id="sym-1898760"></a>

## internal::Grisu2

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/dtoa.h, строка 116 · function

```
void internal::Grisu2(double value,char * buffer,int * length,int * K)
```

AST · строки 116–128

```
117 Объявляет — const DiyFp v(value);
118 Объявляет — DiyFp w_m, w_p;
119 Вызывает v.NormalizedBoundaries(&w_m, &w_p)
121 Объявляет — const DiyFp c_mk = GetCachedPower(w_p.e, K);
122 Объявляет — const DiyFp W = v.Normalize() * c_mk;
123 Объявляет — DiyFp Wp = w_p * c_mk;
124 Объявляет — DiyFp Wm = w_m * c_mk;
125 Операция — Wm.f++
126 Операция — Wp.f--
127 Вызывает DigitGen(W, Wp, Wp.f - Wm.f, buffer, length, K)
```

<a id="sym-1898761"></a>

## internal::WriteExponent

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/dtoa.h, строка 130 · function

```
char * internal::WriteExponent(int K,char * buffer)
```

AST · строки 130–152

```
131 Если (K < 0)
132   Записывает в *buffer++ значение '-'
133   Записывает в K значение -K
136 Если (K >= 100)
137   Записывает в *buffer++ значение static_cast<char>('0' + static_cast<char>(K / 100))
138   Обновляет K операцией %= с 100
139   Объявляет — const char* d = GetDigitsLut() + K * 2;
140   Записывает в *buffer++ значение d[0]
141   Записывает в *buffer++ значение d[1]
143 Иначе
143   Если (K >= 10)
144     Объявляет — const char* d = GetDigitsLut() + K * 2;
145     Записывает в *buffer++ значение d[0]
146     Записывает в *buffer++ значение d[1]
148   Иначе
149     Записывает в *buffer++ значение static_cast<char>('0' + static_cast<char>(K))
151 Возвращает buffer
```

<a id="sym-1898762"></a>

## internal::Prettify

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/dtoa.h, строка 154 · function

```
char * internal::Prettify(char * buffer,int length,int k,int maxDecimalPlaces)
```

AST · строки 154–218

```
155 Объявляет — const int kk = length + k;
157 Если (0 <= k && kk <= 21)
159   Цикл — for (int i = length; i < kk; i++)
160     Записывает в buffer[i] значение '0'
161   Записывает в buffer[kk] значение '.'
162   Записывает в buffer[kk + 1] значение '0'
163   Возвращает &buffer[kk + 2]
165 Иначе
165   Если (0 < kk && kk <= 21)
167     Вызывает std::memmove(&buffer[kk + 1], &buffer[kk], static_cast<size_t>(length - kk))
168     Записывает в buffer[kk] значение '.'
169     Если (0 > k + maxDecimalPlaces)
172       Цикл — for (int i = kk + maxDecimalPlaces; i > kk + 1; i--)
173         Если (buffer[i] != '0')
174           Возвращает &buffer[i + 1]
175       Возвращает &buffer[kk + 2]
177     Иначе
178       Возвращает &buffer[length + 1]
180   Иначе
180     Если (-6 < kk && kk <= 0)
182       Объявляет — const int offset = 2 - kk;
183       Вызывает std::memmove(&buffer[offset], &buffer[0], static_cast<size_t>(length))
184       Записывает в buffer[0] значение '0'
185       Записывает в buffer[1] значение '.'
186       Цикл — for (int i = 2; i < offset; i++)
187         Записывает в buffer[i] значение '0'
188       Если (length - kk > maxDecimalPlaces)
191         Цикл — for (int i = maxDecimalPlaces + 1; i > 2; i--)
192           Если (buffer[i] != '0')
193             Возвращает &buffer[i + 1]
194         Возвращает &buffer[3]
196       Иначе
197         Возвращает &buffer[length + offset]
199     Иначе
199       Если (kk < -maxDecimalPlaces)
201         Записывает в buffer[0] значение '0'
202         Записывает в buffer[1] значение '.'
203         Записывает в buffer[2] значение '0'
204         Возвращает &buffer[3]
206       Иначе
206         Если (length == 1)
208           Записывает в buffer[1] значение 'e'
209           Возвращает WriteExponent(kk - 1, &buffer[2])
211         Иначе
213           Вызывает std::memmove(&buffer[2], &buffer[1], static_cast<size_t>(length - 1))
214           Записывает в buffer[1] значение '.'
215           Записывает в buffer[length + 1] значение 'e'
216           Возвращает WriteExponent(kk - 1, &buffer[0 + length + 2])
```

<a id="sym-1898763"></a>

## internal::dtoa

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/dtoa.h, строка 220 · function

```
char * internal::dtoa(double value,char * buffer,int maxDecimalPlaces=324)
```

AST · строки 220–240

```
221 Вызывает RAPIDJSON_ASSERT(maxDecimalPlaces >= 1)
222 Объявляет — Double d(value);
223 Если (d.IsZero())
224   Если (d.Sign())
225     Записывает в *buffer++ значение '-'
226   Записывает в buffer[0] значение '0'
227   Записывает в buffer[1] значение '.'
228   Записывает в buffer[2] значение '0'
229   Возвращает &buffer[3]
231 Иначе
232   Если (value < 0)
233     Записывает в *buffer++ значение '-'
234     Записывает в value значение -value
236   Объявляет — int length, K;
237   Вызывает Grisu2(value, buffer, &length, &K)
238   Возвращает Prettify(buffer, length, K, maxDecimalPlaces)
```

<a id="sym-1898764"></a>

## internal::Double::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 25 · function

```
internal::Double::Double()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1898765"></a>

## internal::Double::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 26 · function

```
internal::Double::Double(double d)
```

AST · строки 26–26

```
26 Инициализирует — : d_(d)
26 Пустое тело функции.
```

<a id="sym-1898766"></a>

## internal::Double::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 27 · function

```
internal::Double::Double(uint64_t u)
```

AST · строки 27–27

```
27 Инициализирует — : u_(u)
27 Пустое тело функции.
```

<a id="sym-1898767"></a>

## internal::Double::Value

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 29 · function

```
double internal::Double::Value() const
```

AST · строки 29–29

```
29 Возвращает d_
```

<a id="sym-1898768"></a>

## internal::Double::Uint64Value

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 30 · function

```
uint64_t internal::Double::Uint64Value() const
```

AST · строки 30–30

```
30 Возвращает u_
```

<a id="sym-1898769"></a>

## internal::Double::NextPositiveDouble

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 32 · function

```
double internal::Double::NextPositiveDouble() const
```

AST · строки 32–35

```
33 Вызывает RAPIDJSON_ASSERT(!Sign())
34 Возвращает Double(u_ + 1).Value()
```

<a id="sym-1898770"></a>

## internal::Double::Sign

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 37 · function

```
bool internal::Double::Sign() const
```

AST · строки 37–37

```
37 Возвращает (u_ & kSignMask) != 0
```

<a id="sym-1898771"></a>

## internal::Double::Significand

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 38 · function

```
uint64_t internal::Double::Significand() const
```

AST · строки 38–38

```
38 Возвращает u_ & kSignificandMask
```

<a id="sym-1898772"></a>

## internal::Double::Exponent

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 39 · function

```
int internal::Double::Exponent() const
```

AST · строки 39–39

```
39 Возвращает static_cast<int>(((u_ & kExponentMask) >> kSignificandSize) - kExponentBias)
```

<a id="sym-1898773"></a>

## internal::Double::IsNan

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 41 · function

```
bool internal::Double::IsNan() const
```

AST · строки 41–41

```
41 Возвращает (u_ & kExponentMask) == kExponentMask && Significand() != 0
```

<a id="sym-1898774"></a>

## internal::Double::IsInf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 42 · function

```
bool internal::Double::IsInf() const
```

AST · строки 42–42

```
42 Возвращает (u_ & kExponentMask) == kExponentMask && Significand() == 0
```

<a id="sym-1898775"></a>

## internal::Double::IsNanOrInf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 43 · function

```
bool internal::Double::IsNanOrInf() const
```

AST · строки 43–43

```
43 Возвращает (u_ & kExponentMask) == kExponentMask
```

<a id="sym-1898776"></a>

## internal::Double::IsNormal

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 44 · function

```
bool internal::Double::IsNormal() const
```

AST · строки 44–44

```
44 Возвращает (u_ & kExponentMask) != 0 || Significand() == 0
```

<a id="sym-1898777"></a>

## internal::Double::IsZero

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 45 · function

```
bool internal::Double::IsZero() const
```

AST · строки 45–45

```
45 Возвращает (u_ & (kExponentMask | kSignificandMask)) == 0
```

<a id="sym-1898778"></a>

## internal::Double::IntegerSignificand

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 47 · function

```
uint64_t internal::Double::IntegerSignificand() const
```

AST · строки 47–47

```
47 Возвращает IsNormal() ? Significand() | kHiddenBit : Significand()
```

<a id="sym-1898779"></a>

## internal::Double::IntegerExponent

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 48 · function

```
int internal::Double::IntegerExponent() const
```

AST · строки 48–48

```
48 Возвращает (IsNormal() ? Exponent() : kDenormalExponent) - kSignificandSize
```

<a id="sym-1898780"></a>

## internal::Double::ToBias

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 49 · function

```
uint64_t internal::Double::ToBias() const
```

AST · строки 49–49

```
49 Возвращает (u_ & kSignMask) ? ~u_ + 1 : u_ | kSignMask
```

<a id="sym-1898781"></a>

## internal::Double::EffectiveSignificandSize

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/ieee754.h, строка 51 · function

```
int internal::Double::EffectiveSignificandSize(int order)
```

AST · строки 51–58

```
52 Если (order >= -1021)
53   Возвращает 53
54 Иначе
54   Если (order <= -1074)
55     Возвращает 0
56   Иначе
57     Возвращает order + 1074
```

<a id="sym-1898782"></a>

## internal::GetDigitsLut

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/itoa.h, строка 23 · function

```
const char * internal::GetDigitsLut()
```

AST · строки 23–37

```
24 Объявляет — static const char cDigitsLut[200] = { '0','0','0','1','0','2','0','3','0','4','0','5','0','6','0','7','0','8','0','9', '1','0','1','1','1','2','1','3','1','4','1','5','1','6','1','7','1','8','1','9', '2','0','2','1','2','2','2','3','2','4','2','5','2','6','2','7','2','8','2','9', '3','0','3','1','3','2','3','3','3','4','3','5','3','6','3','7','3','8','3','9', '4','0','4','1','4','2','4','3','4','4','4','5','4','6','4','7','4','8','4','9', '5','0','5','1','5','2','5','3','5','4','5','5','5','6','5','7','5','8','5','9', '6','0','6','1','6','2','6','3','6','4','6','5','6','6','6','7','6','8','6','9', '7','0','7','1','7','2','7','3','7','4','7','5','7','6','7','7','7','8','7','9', '8','0','8','1','8','2','8','3','8','4','8','5','8','6','8','7','8','8','8','9', '9','0','9','1','9','2','9','3','9','4','9','5','9','6','9','7','9','8','9','9' };
36 Возвращает cDigitsLut
```

<a id="sym-1898783"></a>

## internal::u32toa

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/itoa.h, строка 39 · function

```
char * internal::u32toa(uint32_t value,char * buffer)
```

AST · строки 39–113

```
40 Вызывает RAPIDJSON_ASSERT(buffer != 0)
42 Объявляет — const char* cDigitsLut = GetDigitsLut();
44 Если (value < 10000)
45   Объявляет — const uint32_t d1 = (value / 100) << 1;
46   Объявляет — const uint32_t d2 = (value % 100) << 1;
48   Если (value >= 1000)
49     Записывает в *buffer++ значение cDigitsLut[d1]
50   Если (value >= 100)
51     Записывает в *buffer++ значение cDigitsLut[d1 + 1]
52   Если (value >= 10)
53     Записывает в *buffer++ значение cDigitsLut[d2]
54   Записывает в *buffer++ значение cDigitsLut[d2 + 1]
56 Иначе
56   Если (value < 100000000)
58     Объявляет — const uint32_t b = value / 10000;
59     Объявляет — const uint32_t c = value % 10000;
61     Объявляет — const uint32_t d1 = (b / 100) << 1;
62     Объявляет — const uint32_t d2 = (b % 100) << 1;
64     Объявляет — const uint32_t d3 = (c / 100) << 1;
65     Объявляет — const uint32_t d4 = (c % 100) << 1;
67     Если (value >= 10000000)
68       Записывает в *buffer++ значение cDigitsLut[d1]
69     Если (value >= 1000000)
70       Записывает в *buffer++ значение cDigitsLut[d1 + 1]
71     Если (value >= 100000)
72       Записывает в *buffer++ значение cDigitsLut[d2]
73     Записывает в *buffer++ значение cDigitsLut[d2 + 1]
75     Записывает в *buffer++ значение cDigitsLut[d3]
76     Записывает в *buffer++ значение cDigitsLut[d3 + 1]
77     Записывает в *buffer++ значение cDigitsLut[d4]
78     Записывает в *buffer++ значение cDigitsLut[d4 + 1]
80   Иначе
83     Объявляет — const uint32_t a = value / 100000000;
84     Обновляет value операцией %= с 100000000
86     Если (a >= 10)
87       Объявляет — const unsigned i = a << 1;
88       Записывает в *buffer++ значение cDigitsLut[i]
89       Записывает в *buffer++ значение cDigitsLut[i + 1]
91     Иначе
92       Записывает в *buffer++ значение static_cast<char>('0' + static_cast<char>(a))
94     Объявляет — const uint32_t b = value / 10000;
95     Объявляет — const uint32_t c = value % 10000;
97     Объявляет — const uint32_t d1 = (b / 100) << 1;
98     Объявляет — const uint32_t d2 = (b % 100) << 1;
100     Объявляет — const uint32_t d3 = (c / 100) << 1;
101     Объявляет — const uint32_t d4 = (c % 100) << 1;
103     Записывает в *buffer++ значение cDigitsLut[d1]
104     Записывает в *buffer++ значение cDigitsLut[d1 + 1]
105     Записывает в *buffer++ значение cDigitsLut[d2]
106     Записывает в *buffer++ значение cDigitsLut[d2 + 1]
107     Записывает в *buffer++ значение cDigitsLut[d3]
108     Записывает в *buffer++ значение cDigitsLut[d3 + 1]
109     Записывает в *buffer++ значение cDigitsLut[d4]
110     Записывает в *buffer++ значение cDigitsLut[d4 + 1]
112 Возвращает buffer
```

<a id="sym-1898784"></a>

## internal::i32toa

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/itoa.h, строка 115 · function

```
char * internal::i32toa(int32_t value,char * buffer)
```

AST · строки 115–124

```
116 Вызывает RAPIDJSON_ASSERT(buffer != 0)
117 Объявляет — uint32_t u = static_cast<uint32_t>(value);
118 Если (value < 0)
119   Записывает в *buffer++ значение '-'
120   Записывает в u значение ~u + 1
123 Возвращает u32toa(u, buffer)
```

<a id="sym-1898785"></a>

## internal::u64toa

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/itoa.h, строка 126 · function

```
char * internal::u64toa(uint64_t value,char * buffer)
```

AST · строки 126–292

```
127 Вызывает RAPIDJSON_ASSERT(buffer != 0)
128 Объявляет — const char* cDigitsLut = GetDigitsLut();
129 Объявляет — const uint64_t kTen8 = 100000000;
130 Объявляет — const uint64_t kTen9 = kTen8 * 10;
131 Объявляет — const uint64_t kTen10 = kTen8 * 100;
132 Объявляет — const uint64_t kTen11 = kTen8 * 1000;
133 Объявляет — const uint64_t kTen12 = kTen8 * 10000;
134 Объявляет — const uint64_t kTen13 = kTen8 * 100000;
135 Объявляет — const uint64_t kTen14 = kTen8 * 1000000;
136 Объявляет — const uint64_t kTen15 = kTen8 * 10000000;
137 Объявляет — const uint64_t kTen16 = kTen8 * kTen8;
139 Если (value < kTen8)
140   Объявляет — uint32_t v = static_cast<uint32_t>(value);
141   Если (v < 10000)
142     Объявляет — const uint32_t d1 = (v / 100) << 1;
143     Объявляет — const uint32_t d2 = (v % 100) << 1;
145     Если (v >= 1000)
146       Записывает в *buffer++ значение cDigitsLut[d1]
147     Если (v >= 100)
148       Записывает в *buffer++ значение cDigitsLut[d1 + 1]
149     Если (v >= 10)
150       Записывает в *buffer++ значение cDigitsLut[d2]
151     Записывает в *buffer++ значение cDigitsLut[d2 + 1]
153   Иначе
155     Объявляет — const uint32_t b = v / 10000;
156     Объявляет — const uint32_t c = v % 10000;
158     Объявляет — const uint32_t d1 = (b / 100) << 1;
159     Объявляет — const uint32_t d2 = (b % 100) << 1;
161     Объявляет — const uint32_t d3 = (c / 100) << 1;
162     Объявляет — const uint32_t d4 = (c % 100) << 1;
164     Если (value >= 10000000)
165       Записывает в *buffer++ значение cDigitsLut[d1]
166     Если (value >= 1000000)
167       Записывает в *buffer++ значение cDigitsLut[d1 + 1]
168     Если (value >= 100000)
169       Записывает в *buffer++ значение cDigitsLut[d2]
170     Записывает в *buffer++ значение cDigitsLut[d2 + 1]
172     Записывает в *buffer++ значение cDigitsLut[d3]
173     Записывает в *buffer++ значение cDigitsLut[d3 + 1]
174     Записывает в *buffer++ значение cDigitsLut[d4]
175     Записывает в *buffer++ значение cDigitsLut[d4 + 1]
178 Иначе
178   Если (value < kTen16)
179     Объявляет — const uint32_t v0 = static_cast<uint32_t>(value / kTen8);
180     Объявляет — const uint32_t v1 = static_cast<uint32_t>(value % kTen8);
182     Объявляет — const uint32_t b0 = v0 / 10000;
183     Объявляет — const uint32_t c0 = v0 % 10000;
185     Объявляет — const uint32_t d1 = (b0 / 100) << 1;
186     Объявляет — const uint32_t d2 = (b0 % 100) << 1;
188     Объявляет — const uint32_t d3 = (c0 / 100) << 1;
189     Объявляет — const uint32_t d4 = (c0 % 100) << 1;
191     Объявляет — const uint32_t b1 = v1 / 10000;
192     Объявляет — const uint32_t c1 = v1 % 10000;
194     Объявляет — const uint32_t d5 = (b1 / 100) << 1;
195     Объявляет — const uint32_t d6 = (b1 % 100) << 1;
197     Объявляет — const uint32_t d7 = (c1 / 100) << 1;
198     Объявляет — const uint32_t d8 = (c1 % 100) << 1;
200     Если (value >= kTen15)
201       Записывает в *buffer++ значение cDigitsLut[d1]
202     Если (value >= kTen14)
203       Записывает в *buffer++ значение cDigitsLut[d1 + 1]
204     Если (value >= kTen13)
205       Записывает в *buffer++ значение cDigitsLut[d2]
206     Если (value >= kTen12)
207       Записывает в *buffer++ значение cDigitsLut[d2 + 1]
208     Если (value >= kTen11)
209       Записывает в *buffer++ значение cDigitsLut[d3]
210     Если (value >= kTen10)
211       Записывает в *buffer++ значение cDigitsLut[d3 + 1]
212     Если (value >= kTen9)
213       Записывает в *buffer++ значение cDigitsLut[d4]
215     Записывает в *buffer++ значение cDigitsLut[d4 + 1]
216     Записывает в *buffer++ значение cDigitsLut[d5]
217     Записывает в *buffer++ значение cDigitsLut[d5 + 1]
218     Записывает в *buffer++ значение cDigitsLut[d6]
219     Записывает в *buffer++ значение cDigitsLut[d6 + 1]
220     Записывает в *buffer++ значение cDigitsLut[d7]
221     Записывает в *buffer++ значение cDigitsLut[d7 + 1]
222     Записывает в *buffer++ значение cDigitsLut[d8]
223     Записывает в *buffer++ значение cDigitsLut[d8 + 1]
225   Иначе
226     Объявляет — const uint32_t a = static_cast<uint32_t>(value / kTen16);
227     Обновляет value операцией %= с kTen16
229     Если (a < 10)
230       Записывает в *buffer++ значение static_cast<char>('0' + static_cast<char>(a))
231     Иначе
231       Если (a < 100)
232         Объявляет — const uint32_t i = a << 1;
233         Записывает в *buffer++ значение cDigitsLut[i]
234         Записывает в *buffer++ значение cDigitsLut[i + 1]
236       Иначе
236         Если (a < 1000)
237           Записывает в *buffer++ значение static_cast<char>('0' + static_cast<char>(a / 100))
239           Объявляет — const uint32_t i = (a % 100) << 1;
240           Записывает в *buffer++ значение cDigitsLut[i]
241           Записывает в *buffer++ значение cDigitsLut[i + 1]
243         Иначе
244           Объявляет — const uint32_t i = (a / 100) << 1;
245           Объявляет — const uint32_t j = (a % 100) << 1;
246           Записывает в *buffer++ значение cDigitsLut[i]
247           Записывает в *buffer++ значение cDigitsLut[i + 1]
248           Записывает в *buffer++ значение cDigitsLut[j]
249           Записывает в *buffer++ значение cDigitsLut[j + 1]
252     Объявляет — const uint32_t v0 = static_cast<uint32_t>(value / kTen8);
253     Объявляет — const uint32_t v1 = static_cast<uint32_t>(value % kTen8);
255     Объявляет — const uint32_t b0 = v0 / 10000;
256     Объявляет — const uint32_t c0 = v0 % 10000;
258     Объявляет — const uint32_t d1 = (b0 / 100) << 1;
259     Объявляет — const uint32_t d2 = (b0 % 100) << 1;
261     Объявляет — const uint32_t d3 = (c0 / 100) << 1;
262     Объявляет — const uint32_t d4 = (c0 % 100) << 1;
264     Объявляет — const uint32_t b1 = v1 / 10000;
265     Объявляет — const uint32_t c1 = v1 % 10000;
267     Объявляет — const uint32_t d5 = (b1 / 100) << 1;
268     Объявляет — const uint32_t d6 = (b1 % 100) << 1;
270     Объявляет — const uint32_t d7 = (c1 / 100) << 1;
271     Объявляет — const uint32_t d8 = (c1 % 100) << 1;
273     Записывает в *buffer++ значение cDigitsLut[d1]
274     Записывает в *buffer++ значение cDigitsLut[d1 + 1]
275     Записывает в *buffer++ значение cDigitsLut[d2]
276     Записывает в *buffer++ значение cDigitsLut[d2 + 1]
277     Записывает в *buffer++ значение cDigitsLut[d3]
278     Записывает в *buffer++ значение cDigitsLut[d3 + 1]
279     Записывает в *buffer++ значение cDigitsLut[d4]
280     Записывает в *buffer++ значение cDigitsLut[d4 + 1]
281     Записывает в *buffer++ значение cDigitsLut[d5]
282     Записывает в *buffer++ значение cDigitsLut[d5 + 1]
283     Записывает в *buffer++ значение cDigitsLut[d6]
284     Записывает в *buffer++ значение cDigitsLut[d6 + 1]
285     Записывает в *buffer++ значение cDigitsLut[d7]
286     Записывает в *buffer++ значение cDigitsLut[d7 + 1]
287     Записывает в *buffer++ значение cDigitsLut[d8]
288     Записывает в *buffer++ значение cDigitsLut[d8 + 1]
291 Возвращает buffer
```

<a id="sym-1898786"></a>

## internal::i64toa

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/itoa.h, строка 294 · function

```
char * internal::i64toa(int64_t value,char * buffer)
```

AST · строки 294–303

```
295 Вызывает RAPIDJSON_ASSERT(buffer != 0)
296 Объявляет — uint64_t u = static_cast<uint64_t>(value);
297 Если (value < 0)
298   Записывает в *buffer++ значение '-'
299   Записывает в u значение ~u + 1
302 Возвращает u64toa(u, buffer)
```

<a id="sym-1898787"></a>

## internal::IsBaseOfImpl::Check

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/meta.h, строка 115 · prototype

```
Yes internal::IsBaseOfImpl::Check(const D *,T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898788"></a>

## internal::IsBaseOfImpl::Check

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/meta.h, строка 116 · prototype

```
No internal::IsBaseOfImpl::Check(const B *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898789"></a>

## internal::IsBaseOfImpl::Host::operator const B*

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/meta.h, строка 119 · prototype

```
internal::IsBaseOfImpl::Host::operator const B*() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1898790"></a>

## internal::IsBaseOfImpl::Host::operator const D*

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/meta.h, строка 120 · prototype

```
internal::IsBaseOfImpl::Host::operator const D*()
```

Реализация для этой записи пока не установлена.

<a id="sym-1898791"></a>

## internal::Pow10

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/pow10.h, строка 28 · function

```
double internal::Pow10(int n)
```

AST · строки 28–50

```
29 Объявляет — static const double e[] = { // 1e-0...1e308: 309 * 8 bytes = 2472 bytes 1e+0, 1e+1, 1e+2, 1e+3, 1e+4, 1e+5, 1e+6, 1e+7, 1e+8, 1e+9, 1e+10, 1e+11, 1e+12, 1e+13, 1e+14, 1e+15, 1e+16, 1e+17, 1e+18, 1e+19, 1e+20, 1e+21, 1e+22, 1e+23, 1e+24, 1e+25, 1e+26, 1e+27, 1e+28, 1e+29, 1e+30, 1e+31, 1e+32, 1e+33, 1e+34, 1e+35, 1e+36, 1e+37, 1e+38, 1e+39, 1e+40, 1e+41, 1e+42, 1e+43, 1e+44, 1e+45, 1e+46, 1e+47, 1e+48, 1e+49, 1e+50, 1e+51, 1e+52, 1e+53, 1e+54, 1e+55, 1e+56, 1e+57, 1e+58, 1e+59, 1e+60, 1e+61, 1e+62, 1e+63, 1e+64, 1e+65, 1e+66, 1e+67, 1e+68, 1e+69, 1e+70, 1e+71, 1e+72, 1e+73, 1e+74, 1e+75, 1e+76, 1e+77, 1e+78, 1e+79, 1e+80, 1e+81, 1e+82, 1e+83, 1e+84, 1e+85, 1e+86, 1e+87, 1e+88, 1e+89, 1e+90, 1e+91, 1e+92, 1e+93, 1e+94, 1e+95, 1e+96, 1e+97, 1e+98, 1e+99, 1e+100, 1e+101,1e+102,1e+103,1e+104,1e+105,1e+106,1e+107,1e+108,1e+109,1e+110,1e+111,1e+112,1e+113,1e+114,1e+115,1e+116,1e+117,1e+118,1e+119,1e+120, 1e+121,1e+122,1e+123,1e+124,1e+125,1e+126,1e+127,1e+128,1e+129,1e+130,1e+131,1e+132,1e+133,1e+134,1e+135,1e+136,1e+137,1e+138,1e+139,1e+140, 1e+141,1e+142,1e+143,1e+144,1e+145,1e+146,1e+147,1e+148,1e+149,1e+150,1e+151,1e+152,1e+153,1e+154,1e+155,1e+156,1e+157,1e+158,1e+159,1e+160, 1e+161,1e+162,1e+163,1e+164,1e+165,1e+166,1e+167,1e+168,1e+169,1e+170,1e+171,1e+172,1e+173,1e+174,1e+175,1e+176,1e+177,1e+178,1e+179,1e+180, 1e+181,1e+182,1e+183,1e+184,1e+185,1e+186,1e+187,1e+188,1e+189,1e+190,1e+191,1e+192,1e+193,1e+194,1e+195,1e+196,1e+197,1e+198,1e+199,1e+200, 1e+201,1e+202,1e+203,1e+204,1e+205,1e+206,1e+207,1e+208,1e+209,1e+210,1e+211,1e+212,1e+213,1e+214,1e+215,1e+216,1e+217,1e+218,1e+219,1e+220, 1e+221,1e+222,1e+223,1e+224,1e+225,1e+226,1e+227,1e+228,1e+229,1e+230,1e+231,1e+232,1e+233,1e+234,1e+235,1e+236,1e+237,1e+238,1e+239,1e+240, 1e+241,1e+242,1e+243,1e+244,1e+245,1e+246,1e+247,1e+248,1e+249,1e+250,1e+251,1e+252,1e+253,1e+254,1e+255,1e+256,1e+257,1e+258,1e+259,1e+260, 1e+261,1e+262,1e+263,1e+264,1e+265,1e+266,1e+267,1e+268,1e+269,1e+270,1e+271,1e+272,1e+273,1e+274,1e+275,1e+276,1e+277,1e+278,1e+279,1e+280, 1e+281,1e+282,1e+283,1e+284,1e+285,1e+286,1e+287,1e+288,1e+289,1e+290,1e+291,1e+292,1e+293,1e+294,1e+295,1e+296,1e+297,1e+298,1e+299,1e+300, 1e+301,1e+302,1e+303,1e+304,1e+305,1e+306,1e+307,1e+308 };
48 Вызывает RAPIDJSON_ASSERT(n >= 0 && n <= 308)
49 Возвращает e[n]
```

<a id="sym-1898792"></a>

## internal::DecodedStream::DecodedStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 49 · function

```
internal::DecodedStream::DecodedStream(SourceStream & ss)
```

AST · строки 49–49

```
49 Инициализирует — : ss_(ss), codepoint_()
49 Вызывает Decode()
```

<a id="sym-1898793"></a>

## internal::DecodedStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 50 · function

```
unsigned internal::DecodedStream::Peek()
```

AST · строки 50–50

```
50 Возвращает codepoint_
```

<a id="sym-1898794"></a>

## internal::DecodedStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 51 · function

```
unsigned internal::DecodedStream::Take()
```

AST · строки 51–56

```
52 Объявляет — unsigned c = codepoint_;
53 Если (c)
54   Вызывает Decode()
55 Возвращает c
```

<a id="sym-1898795"></a>

## internal::DecodedStream::Decode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 59 · function

```
void internal::DecodedStream::Decode()
```

AST · строки 59–62

```
60 Если (!Encoding::Decode(ss_, &codepoint_))
61   Записывает в codepoint_ значение 0
```

<a id="sym-1898796"></a>

## internal::GenericRegex::GenericRegex

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 116 · function

```
internal::GenericRegex::GenericRegex(const Ch * source,Allocator * allocator=0)
```

AST · строки 116–124

```
116 Инициализирует — : ownAllocator_(allocator ? 0 : RAPIDJSON_NEW(Allocator)()), allocator_(allocator ? allocator : ownAllocator_), states_(allocator_, 256), ranges_(allocator_, 256), root_(kRegexInvalidState), stateCount_(), rangeCount_(), anchorBegin_(), anchorEnd_()
121 Объявляет — GenericStringStream<Encoding> ss(source);
122 Объявляет — DecodedStream<GenericStringStream<Encoding>, Encoding> ds(ss);
123 Вызывает Parse(ds)
```

<a id="sym-1898797"></a>

## internal::GenericRegex::~GenericRegex

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 126 · function

```
internal::GenericRegex::~GenericRegex()
```

Передаёт управление RAPIDJSON_DELETE с аргументами ownAllocator_. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает RAPIDJSON_DELETE(ownAllocator_)
```

<a id="sym-1898798"></a>

## internal::GenericRegex::IsValid

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 131 · function

```
bool internal::GenericRegex::IsValid() const
```

Результат определяет оператор != для левого операнда root_ и правого операнда kRegexInvalidState.

AST · строки 131–133

```
132 Возвращает root_ != kRegexInvalidState
```

<a id="sym-1898799"></a>

## internal::GenericRegex::Frag::Frag

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 163 · function

```
internal::GenericRegex::Frag::Frag(SizeType s,SizeType o,SizeType m)
```

AST · строки 163–163

```
163 Инициализирует — : start(s), out(o), minIndex(m)
163 Пустое тело функции.
```

<a id="sym-1898800"></a>

## internal::GenericRegex::GetState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 169 · function

```
State & internal::GenericRegex::GetState(SizeType index)
```

Границы Ctags · строки 169–172

```
170 Вызывает RAPIDJSON_ASSERT(index < stateCount_)
171 Возвращает states_.template Bottom<State>()[index]
```

<a id="sym-1898801"></a>

## internal::GenericRegex::GetState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 174 · function

```
const State & internal::GenericRegex::GetState(SizeType index) const
```

Границы Ctags · строки 174–177

```
175 Вызывает RAPIDJSON_ASSERT(index < stateCount_)
176 Возвращает states_.template Bottom<State>()[index]
```

<a id="sym-1898802"></a>

## internal::GenericRegex::GetRange

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 179 · function

```
Range & internal::GenericRegex::GetRange(SizeType index)
```

Границы Ctags · строки 179–182

```
180 Вызывает RAPIDJSON_ASSERT(index < rangeCount_)
181 Возвращает ranges_.template Bottom<Range>()[index]
```

<a id="sym-1898803"></a>

## internal::GenericRegex::GetRange

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 184 · function

```
const Range & internal::GenericRegex::GetRange(SizeType index) const
```

Границы Ctags · строки 184–187

```
185 Вызывает RAPIDJSON_ASSERT(index < rangeCount_)
186 Возвращает ranges_.template Bottom<Range>()[index]
```

<a id="sym-1898804"></a>

## internal::GenericRegex::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 190 · function

```
void internal::GenericRegex::Parse(DecodedStream<InputStream,Encoding> & ds)
```

AST · строки 190–317

```
191 Объявляет — Stack<Allocator> operandStack(allocator_, 256);
192 Объявляет — Stack<Allocator> operatorStack(allocator_, 256);
193 Объявляет — Stack<Allocator> atomCountStack(allocator_, 256);
195 Записывает в *atomCountStack.template Push<unsigned>() значение 0
197 Объявляет — unsigned codepoint;
198 Цикл с условием — while (ds.Peek() != 0)
199   Выбор ветви — switch (codepoint = ds.Take())
200     Ветка '^'
201       Записывает в anchorBegin_ значение true
202       Выходит из ближайшего цикла или switch — break;
204     Ветка '$'
205       Записывает в anchorEnd_ значение true
206       Выходит из ближайшего цикла или switch — break;
208     Ветка '|'
209       Цикл с условием — while (!operatorStack.Empty() && *operatorStack.template Top<Operator>() < kAlternation)
210         Если (!Eval(operandStack, *operatorStack.template Pop<Operator>(1)))
211           Завершает вызов без значения
212       Записывает в *operatorStack.template Push<Operator>() значение kAlternation
213       Записывает в *atomCountStack.template Top<unsigned>() значение 0
214       Выходит из ближайшего цикла или switch — break;
216     Ветка '('
217       Записывает в *operatorStack.template Push<Operator>() значение kLeftParenthesis
218       Записывает в *atomCountStack.template Push<unsigned>() значение 0
219       Выходит из ближайшего цикла или switch — break;
221     Ветка ')'
222       Цикл с условием — while (!operatorStack.Empty() && *operatorStack.template Top<Operator>() != kLeftParenthesis)
223         Если (!Eval(operandStack, *operatorStack.template Pop<Operator>(1)))
224           Завершает вызов без значения
225       Если (operatorStack.Empty())
226         Завершает вызов без значения
227       Вызывает operatorStack.template Pop<Operator>(1)
228       Вызывает atomCountStack.template Pop<unsigned>(1)
229       Вызывает ImplicitConcatenation(atomCountStack, operatorStack)
230       Выходит из ближайшего цикла или switch — break;
232     Ветка '?'
233       Если (!Eval(operandStack, kZeroOrOne))
234         Завершает вызов без значения
235       Выходит из ближайшего цикла или switch — break;
237     Ветка '*'
238       Если (!Eval(operandStack, kZeroOrMore))
239         Завершает вызов без значения
240       Выходит из ближайшего цикла или switch — break;
242     Ветка '+'
243       Если (!Eval(operandStack, kOneOrMore))
244         Завершает вызов без значения
245       Выходит из ближайшего цикла или switch — break;
247     Ветка '{'
249       Объявляет — unsigned n, m;
250       Если (!ParseUnsigned(ds, &n))
251         Завершает вызов без значения
253       Если (ds.Peek() == ',')
254         Вызывает ds.Take()
255         Если (ds.Peek() == '}')
256           Записывает в m значение kInfinityQuantifier
257         Иначе
257           Если (!ParseUnsigned(ds, &m) || m < n)
258             Завершает вызов без значения
260       Иначе
261         Записывает в m значение n
263       Если (!EvalQuantifier(operandStack, n, m) || ds.Peek() != '}')
264         Завершает вызов без значения
265       Вызывает ds.Take()
267       Выходит из ближайшего цикла или switch — break;
269     Ветка '.'
270       Вызывает PushOperand(operandStack, kAnyCharacterClass)
271       Вызывает ImplicitConcatenation(atomCountStack, operatorStack)
272       Выходит из ближайшего цикла или switch — break;
274     Ветка '['
276       Объявляет — SizeType range;
277       Если (!ParseRange(ds, &range))
278         Завершает вызов без значения
279       Объявляет — SizeType s = NewState(kRegexInvalidState, kRegexInvalidState, kRangeCharacterClass);
280       Записывает в GetState(s).rangeStart значение range
281       Записывает в *operandStack.template Push<Frag>() значение Frag(s, s, s)
283       Вызывает ImplicitConcatenation(atomCountStack, operatorStack)
284       Выходит из ближайшего цикла или switch — break;
286     Ветка '\\'
287       Если (!CharacterEscape(ds, &codepoint))
288         Завершает вызов без значения
290       Операция — RAPIDJSON_DELIBERATE_FALLTHROUGH
292     Ветка default
293       Вызывает PushOperand(operandStack, codepoint)
294       Вызывает ImplicitConcatenation(atomCountStack, operatorStack)
298 Цикл с условием — while (!operatorStack.Empty())
299   Если (!Eval(operandStack, *operatorStack.template Pop<Operator>(1)))
300     Завершает вызов без значения
303 Если (operandStack.GetSize() == sizeof(Frag))
304   Объявляет — Frag* e = operandStack.template Pop<Frag>(1);
305   Вызывает Patch(e->out, NewState(kRegexInvalidState, kRegexInvalidState, 0))
306   Записывает в root_ значение e->start
308   Ветка препроцессора — #if RAPIDJSON_REGEX_VERBOSE
309     Вызывает printf("root: %d\n", root_)
310     Цикл — for (SizeType i = 0; i < stateCount_ ; i++)
311       Объявляет — State& s = GetState(i);
312       Вызывает printf("[%2d] out: %2d out1: %2d c: '%c'\n", i, s.out, s.out1, (char)s.codepoint)
314     Вызывает printf("\n")
```

<a id="sym-1898805"></a>

## internal::GenericRegex::NewState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 319 · function

```
SizeType internal::GenericRegex::NewState(SizeType out,SizeType out1,unsigned codepoint)
```

AST · строки 319–326

```
320 Объявляет — State* s = states_.template Push<State>();
321 Записывает в s->out значение out
322 Записывает в s->out1 значение out1
323 Записывает в s->codepoint значение codepoint
324 Записывает в s->rangeStart значение kRegexInvalidRange
325 Возвращает stateCount_++
```

<a id="sym-1898806"></a>

## internal::GenericRegex::PushOperand

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 328 · function

```
void internal::GenericRegex::PushOperand(Stack<Allocator> & operandStack,unsigned codepoint)
```

AST · строки 328–331

```
329 Объявляет — SizeType s = NewState(kRegexInvalidState, kRegexInvalidState, codepoint);
330 Записывает в *operandStack.template Push<Frag>() значение Frag(s, s, s)
```

<a id="sym-1898807"></a>

## internal::GenericRegex::ImplicitConcatenation

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 333 · function

```
void internal::GenericRegex::ImplicitConcatenation(Stack<Allocator> & atomCountStack,Stack<Allocator> & operatorStack)
```

AST · строки 333–337

```
334 Если (*atomCountStack.template Top<unsigned>())
335   Записывает в *operatorStack.template Push<Operator>() значение kConcatenation
336 Операция — (*atomCountStack.template Top<unsigned>())++
```

<a id="sym-1898808"></a>

## internal::GenericRegex::Append

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 339 · function

```
SizeType internal::GenericRegex::Append(SizeType l1,SizeType l2)
```

AST · строки 339–345

```
340 Объявляет — SizeType old = l1;
341 Цикл с условием — while (GetState(l1).out != kRegexInvalidState)
342   Записывает в l1 значение GetState(l1).out
343 Записывает в GetState(l1).out значение l2
344 Возвращает old
```

<a id="sym-1898809"></a>

## internal::GenericRegex::Patch

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 347 · function

```
void internal::GenericRegex::Patch(SizeType l,SizeType s)
```

AST · строки 347–352

```
348 Цикл — for (SizeType next; l != kRegexInvalidState; l = next)
349   Записывает в next значение GetState(l).out
350   Записывает в GetState(l).out значение s
```

<a id="sym-1898810"></a>

## internal::GenericRegex::Eval

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 354 · function

```
bool internal::GenericRegex::Eval(Stack<Allocator> & operandStack,Operator op)
```

AST · строки 354–409

```
355 Выбор ветви — switch (op)
356   Ветка kConcatenation
357     Вызывает RAPIDJSON_ASSERT(operandStack.GetSize() >= sizeof(Frag) * 2)
359     Объявляет — Frag e2 = *operandStack.template Pop<Frag>(1);
360     Объявляет — Frag e1 = *operandStack.template Pop<Frag>(1);
361     Вызывает Patch(e1.out, e2.start)
362     Записывает в *operandStack.template Push<Frag>() значение Frag(e1.start, e2.out, Min(e1.minIndex, e2.minIndex))
364     Возвращает true
366   Ветка kAlternation
367     Если (operandStack.GetSize() >= sizeof(Frag) * 2)
368       Объявляет — Frag e2 = *operandStack.template Pop<Frag>(1);
369       Объявляет — Frag e1 = *operandStack.template Pop<Frag>(1);
370       Объявляет — SizeType s = NewState(e1.start, e2.start, 0);
371       Записывает в *operandStack.template Push<Frag>() значение Frag(s, Append(e1.out, e2.out), Min(e1.minIndex, e2.minIndex))
372       Возвращает true
374     Возвращает false
376   Ветка kZeroOrOne
377     Если (operandStack.GetSize() >= sizeof(Frag))
378       Объявляет — Frag e = *operandStack.template Pop<Frag>(1);
379       Объявляет — SizeType s = NewState(kRegexInvalidState, e.start, 0);
380       Записывает в *operandStack.template Push<Frag>() значение Frag(s, Append(e.out, s), e.minIndex)
381       Возвращает true
383     Возвращает false
385   Ветка kZeroOrMore
386     Если (operandStack.GetSize() >= sizeof(Frag))
387       Объявляет — Frag e = *operandStack.template Pop<Frag>(1);
388       Объявляет — SizeType s = NewState(kRegexInvalidState, e.start, 0);
389       Вызывает Patch(e.out, s)
390       Записывает в *operandStack.template Push<Frag>() значение Frag(s, s, e.minIndex)
391       Возвращает true
393     Возвращает false
395   Ветка kOneOrMore
396     Если (operandStack.GetSize() >= sizeof(Frag))
397       Объявляет — Frag e = *operandStack.template Pop<Frag>(1);
398       Объявляет — SizeType s = NewState(kRegexInvalidState, e.start, 0);
399       Вызывает Patch(e.out, s)
400       Записывает в *operandStack.template Push<Frag>() значение Frag(e.start, s, e.minIndex)
401       Возвращает true
403     Возвращает false
405   Ветка default
407     Возвращает false
```

<a id="sym-1898811"></a>

## internal::GenericRegex::EvalQuantifier

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 411 · function

```
bool internal::GenericRegex::EvalQuantifier(Stack<Allocator> & operandStack,unsigned n,unsigned m)
```

AST · строки 411–448

```
412 Вызывает RAPIDJSON_ASSERT(n <= m)
413 Вызывает RAPIDJSON_ASSERT(operandStack.GetSize() >= sizeof(Frag))
415 Если (n == 0)
416   Если (m == 0)
417     Возвращает false
418   Иначе
418     Если (m == kInfinityQuantifier)
419       Вызывает Eval(operandStack, kZeroOrMore)
420     Иначе
421       Вызывает Eval(operandStack, kZeroOrOne)
422       Цикл — for (unsigned i = 0; i < m - 1; i++)
423         Вызывает CloneTopOperand(operandStack)
424       Цикл — for (unsigned i = 0; i < m - 1; i++)
425         Вызывает Eval(operandStack, kConcatenation)
427   Возвращает true
430 Цикл — for (unsigned i = 0; i < n - 1; i++) // a{3} -> a a a
431   Вызывает CloneTopOperand(operandStack)
433 Если (m == kInfinityQuantifier)
434   Вызывает Eval(operandStack, kOneOrMore)
435 Иначе
435   Если (m > n)
436     Вызывает CloneTopOperand(operandStack)
437     Вызывает Eval(operandStack, kZeroOrOne)
438     Цикл — for (unsigned i = n; i < m - 1; i++)
439       Вызывает CloneTopOperand(operandStack)
440     Цикл — for (unsigned i = n; i < m; i++)
441       Вызывает Eval(operandStack, kConcatenation)
444 Цикл — for (unsigned i = 0; i < n - 1; i++)
445   Вызывает Eval(operandStack, kConcatenation)
447 Возвращает true
```

<a id="sym-1898812"></a>

## internal::GenericRegex::Min

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 450 · function

```
SizeType internal::GenericRegex::Min(SizeType a,SizeType b)
```

AST · строки 450–450

```
450 Возвращает a < b ? a : b
```

<a id="sym-1898813"></a>

## internal::GenericRegex::CloneTopOperand

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 452 · function

```
void internal::GenericRegex::CloneTopOperand(Stack<Allocator> & operandStack)
```

AST · строки 452–465

```
453 Объявляет — const Frag src = *operandStack.template Top<Frag>();
454 Объявляет — SizeType count = stateCount_ - src.minIndex;
455 Объявляет — State* s = states_.template Push<State>(count);
456 Вызывает memcpy(s, &GetState(src.minIndex), count * sizeof(State))
457 Цикл — for (SizeType j = 0; j < count; j++)
458   Если (s[j].out != kRegexInvalidState)
459     Обновляет s[j].out операцией += с count
460   Если (s[j].out1 != kRegexInvalidState)
461     Обновляет s[j].out1 операцией += с count
463 Записывает в *operandStack.template Push<Frag>() значение Frag(src.start + count, src.out + count, src.minIndex + count)
464 Обновляет stateCount_ операцией += с count
```

<a id="sym-1898814"></a>

## internal::GenericRegex::ParseUnsigned

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 468 · function

```
bool internal::GenericRegex::ParseUnsigned(DecodedStream<InputStream,Encoding> & ds,unsigned * u)
```

AST · строки 468–479

```
469 Объявляет — unsigned r = 0;
470 Если (ds.Peek() < '0' || ds.Peek() > '9')
471   Возвращает false
472 Цикл с условием — while (ds.Peek() >= '0' && ds.Peek() <= '9')
473   Если (r >= 429496729 && ds.Peek() > '5')
474     Возвращает false
475   Записывает в r значение r * 10 + (ds.Take() - '0')
477 Записывает в *u значение r
478 Возвращает true
```

<a id="sym-1898815"></a>

## internal::GenericRegex::ParseRange

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 482 · function

```
bool internal::GenericRegex::ParseRange(DecodedStream<InputStream,Encoding> & ds,SizeType * range)
```

AST · строки 482–552

```
483 Объявляет — bool isBegin = true;
484 Объявляет — bool negate = false;
485 Объявляет — int step = 0;
486 Объявляет — SizeType start = kRegexInvalidRange;
487 Объявляет — SizeType current = kRegexInvalidRange;
488 Объявляет — unsigned codepoint;
489 Цикл с условием — while ((codepoint = ds.Take()) != 0)
490   Если (isBegin)
491     Записывает в isBegin значение false
492     Если (codepoint == '^')
493       Записывает в negate значение true
494       Переходит к следующей итерации — continue;
498   Выбор ветви — switch (codepoint)
499     Ветка ']'
500       Если (start == kRegexInvalidRange)
501         Возвращает false
502       Если (step == 2)
503         Объявляет — SizeType r = NewRange('-');
504         Вызывает RAPIDJSON_ASSERT(current != kRegexInvalidRange)
505         Записывает в GetRange(current).next значение r
507       Если (negate)
508         Обновляет GetRange(start).start операцией |= с kRangeNegationFlag
509       Записывает в *range значение start
510       Возвращает true
512     Ветка '\\'
513       Если (ds.Peek() == 'b')
514         Вызывает ds.Take()
515         Записывает в codepoint значение 0x0008
517       Иначе
517         Если (!CharacterEscape(ds, &codepoint))
518           Возвращает false
520       Операция — RAPIDJSON_DELIBERATE_FALLTHROUGH
522     Ветка default
523       Выбор ветви — switch (step)
524         Ветка 1
525           Если (codepoint == '-')
526             Операция — step++
527             Выходит из ближайшего цикла или switch — break;
530           Операция — RAPIDJSON_DELIBERATE_FALLTHROUGH
532         Ветка 0
534           Объявляет — SizeType r = NewRange(codepoint);
535           Если (current != kRegexInvalidRange)
536             Записывает в GetRange(current).next значение r
537           Если (start == kRegexInvalidRange)
538             Записывает в start значение r
539           Записывает в current значение r
541           Записывает в step значение 1
542           Выходит из ближайшего цикла или switch — break;
544         Ветка default
545           Вызывает RAPIDJSON_ASSERT(step == 2)
546           Записывает в GetRange(current).end значение codepoint
547           Записывает в step значение 0
551 Возвращает false
```

<a id="sym-1898816"></a>

## internal::GenericRegex::NewRange

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 554 · function

```
SizeType internal::GenericRegex::NewRange(unsigned codepoint)
```

AST · строки 554–559

```
555 Объявляет — Range* r = ranges_.template Push<Range>();
556 Записывает в r->start значение r->end = codepoint
557 Записывает в r->next значение kRegexInvalidRange
558 Возвращает rangeCount_++
```

<a id="sym-1898817"></a>

## internal::GenericRegex::CharacterEscape

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 562 · function

```
bool internal::GenericRegex::CharacterEscape(DecodedStream<InputStream,Encoding> & ds,unsigned * escapedCodepoint)
```

AST · строки 562–588

```
563 Объявляет — unsigned codepoint;
564 Выбор ветви — switch (codepoint = ds.Take())
565   Ветка '^'
566   Ветка '$'
567   Ветка '|'
568   Ветка '('
569   Ветка ')'
570   Ветка '?'
571   Ветка '*'
572   Ветка '+'
573   Ветка '.'
574   Ветка '['
575   Ветка ']'
576   Ветка '{'
577   Ветка '}'
578   Ветка '\\'
579     Записывает в *escapedCodepoint значение codepoint
579     Возвращает true
580   Ветка 'f'
580     Записывает в *escapedCodepoint значение 0x000C
580     Возвращает true
581   Ветка 'n'
581     Записывает в *escapedCodepoint значение 0x000A
581     Возвращает true
582   Ветка 'r'
582     Записывает в *escapedCodepoint значение 0x000D
582     Возвращает true
583   Ветка 't'
583     Записывает в *escapedCodepoint значение 0x0009
583     Возвращает true
584   Ветка 'v'
584     Записывает в *escapedCodepoint значение 0x000B
584     Возвращает true
585   Ветка default
586     Возвращает false
```

<a id="sym-1898818"></a>

## internal::GenericRegexSearch::GenericRegexSearch

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 611 · function

```
internal::GenericRegexSearch::GenericRegexSearch(const RegexType & regex,Allocator * allocator=0)
```

AST · строки 611–621

```
611 Инициализирует — : regex_(regex), allocator_(allocator), ownAllocator_(0), state0_(allocator, 0), state1_(allocator, 0), stateSet_()
615 Вызывает RAPIDJSON_ASSERT(regex_.IsValid())
616 Если (!allocator_)
617   Записывает в ownAllocator_ значение allocator_ = RAPIDJSON_NEW(Allocator)()
618 Записывает в stateSet_ значение static_cast<uint32_t*>(allocator_->Malloc(GetStateSetSize()))
619 Вызывает state0_.template Reserve<SizeType>(regex_.stateCount_)
620 Вызывает state1_.template Reserve<SizeType>(regex_.stateCount_)
```

<a id="sym-1898819"></a>

## internal::GenericRegexSearch::~GenericRegexSearch

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 623 · function

```
internal::GenericRegexSearch::~GenericRegexSearch()
```

AST · строки 623–626

```
624 Вызывает Allocator::Free(stateSet_)
625 Вызывает RAPIDJSON_DELETE(ownAllocator_)
```

<a id="sym-1898820"></a>

## internal::GenericRegexSearch::Match

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 629 · function

```
bool internal::GenericRegexSearch::Match(InputStream & is)
```

Возвращает результат SearchWithAnchoring с аргументами is, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–631

```
630 Возвращает SearchWithAnchoring(is, true, true)
```

<a id="sym-1898821"></a>

## internal::GenericRegexSearch::Match

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 633 · function

```
bool internal::GenericRegexSearch::Match(const Ch * s)
```

AST · строки 633–636

```
634 Объявляет — GenericStringStream<Encoding> is(s);
635 Возвращает Match(is)
```

<a id="sym-1898822"></a>

## internal::GenericRegexSearch::Search

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 639 · function

```
bool internal::GenericRegexSearch::Search(InputStream & is)
```

Возвращает результат SearchWithAnchoring с аргументами is, regex_.anchorBegin_, regex_.anchorEnd_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–641

```
640 Возвращает SearchWithAnchoring(is, regex_.anchorBegin_, regex_.anchorEnd_)
```

<a id="sym-1898823"></a>

## internal::GenericRegexSearch::Search

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 643 · function

```
bool internal::GenericRegexSearch::Search(const Ch * s)
```

AST · строки 643–646

```
644 Объявляет — GenericStringStream<Encoding> is(s);
645 Возвращает Search(is)
```

<a id="sym-1898824"></a>

## internal::GenericRegexSearch::SearchWithAnchoring

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 653 · function

```
bool internal::GenericRegexSearch::SearchWithAnchoring(InputStream & is,bool anchorBegin,bool anchorEnd)
```

AST · строки 653–684

```
654 Объявляет — DecodedStream<InputStream, Encoding> ds(is);
656 Вызывает state0_.Clear()
657 Объявляет — Stack<Allocator> *current = &state0_, *next = &state1_;
658 Объявляет — const size_t stateSetSize = GetStateSetSize();
659 Вызывает std::memset(stateSet_, 0, stateSetSize)
661 Объявляет — bool matched = AddState(*current, regex_.root_);
662 Объявляет — unsigned codepoint;
663 Цикл с условием — while (!current->Empty() && (codepoint = ds.Take()) != 0)
664   Вызывает std::memset(stateSet_, 0, stateSetSize)
665   Вызывает next->Clear()
666   Записывает в matched значение false
667   Цикл — for (const SizeType* s = current->template Bottom<SizeType>(); s != current->template End<SizeType>(); ++s)
668     Объявляет — const State& sr = regex_.GetState(*s);
669     Если (sr.codepoint == codepoint || sr.codepoint == RegexType::kAnyCharacterClass || (sr.codepoint == RegexType::kRangeCharacterClass && MatchRange(sr.rangeStart, codepoint)))
673       Записывает в matched значение AddState(*next, sr.out) || matched
674       Если (!anchorEnd && matched)
675         Возвращает true
677     Если (!anchorBegin)
678       Вызывает AddState(*next, regex_.root_)
680   Вызывает internal::Swap(current, next)
683 Возвращает matched
```

<a id="sym-1898825"></a>

## internal::GenericRegexSearch::GetStateSetSize

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 686 · function

```
size_t internal::GenericRegexSearch::GetStateSetSize() const
```

AST · строки 686–688

```
687 Возвращает (regex_.stateCount_ + 31) / 32 * 4
```

<a id="sym-1898826"></a>

## internal::GenericRegexSearch::AddState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 691 · function

```
bool internal::GenericRegexSearch::AddState(Stack<Allocator> & l,SizeType index)
```

AST · строки 691–704

```
692 Вызывает RAPIDJSON_ASSERT(index != kRegexInvalidState)
694 Объявляет — const State& s = regex_.GetState(index);
695 Если (s.out1 != kRegexInvalidState)
696   Объявляет — bool matched = AddState(l, s.out);
697   Возвращает AddState(l, s.out1) || matched
699 Иначе
699   Если (!(stateSet_[index >> 5] & (1u << (index & 31))))
700     Обновляет stateSet_[index >> 5] операцией |= с (1u << (index & 31))
701     Записывает в *l.template PushUnsafe<SizeType>() значение index
703 Возвращает s.out == kRegexInvalidState
```

<a id="sym-1898827"></a>

## internal::GenericRegexSearch::MatchRange

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/regex.h, строка 706 · function

```
bool internal::GenericRegexSearch::MatchRange(SizeType rangeIndex,unsigned codepoint) const
```

AST · строки 706–715

```
707 Объявляет — bool yes = (regex_.GetRange(rangeIndex).start & RegexType::kRangeNegationFlag) == 0;
708 Цикл с условием — while (rangeIndex != kRegexInvalidRange)
709   Объявляет — const Range& r = regex_.GetRange(rangeIndex);
710   Если (codepoint >= (r.start & ~RegexType::kRangeNegationFlag) && codepoint <= r.end)
711     Возвращает yes
712   Записывает в rangeIndex значение r.next
714 Возвращает !yes
```

<a id="sym-1898828"></a>

## internal::Stack::Stack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 41 · function

```
internal::Stack::Stack(Allocator * allocator,size_t stackCapacity)
```

AST · строки 41–42

```
41 Инициализирует — : allocator_(allocator), ownAllocator_(0), stack_(0), stackTop_(0), stackEnd_(0), initialCapacity_(stackCapacity)
41 Пустое тело функции.
```

<a id="sym-1898829"></a>

## internal::Stack::Stack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 45 · function

```
internal::Stack::Stack(Stack && rhs)
```

AST · строки 45–59

```
46 Инициализирует — : allocator_(rhs.allocator_), ownAllocator_(rhs.ownAllocator_), stack_(rhs.stack_), stackTop_(rhs.stackTop_), stackEnd_(rhs.stackEnd_), initialCapacity_(rhs.initialCapacity_)
53 Записывает в rhs.allocator_ значение 0
54 Записывает в rhs.ownAllocator_ значение 0
55 Записывает в rhs.stack_ значение 0
56 Записывает в rhs.stackTop_ значение 0
57 Записывает в rhs.stackEnd_ значение 0
58 Записывает в rhs.initialCapacity_ значение 0
```

<a id="sym-1898830"></a>

## internal::Stack::~Stack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 62 · function

```
internal::Stack::~Stack()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–64

```
63 Вызывает Destroy()
```

<a id="sym-1898831"></a>

## internal::Stack::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 67 · function

```
Stack & internal::Stack::operator =(Stack && rhs)
```

Границы Ctags · строки 67–87

```
68 Если (&rhs != this)
70   Вызывает Destroy()
72   Записывает в allocator_ значение rhs.allocator_
73   Записывает в ownAllocator_ значение rhs.ownAllocator_
74   Записывает в stack_ значение rhs.stack_
75   Записывает в stackTop_ значение rhs.stackTop_
76   Записывает в stackEnd_ значение rhs.stackEnd_
77   Записывает в initialCapacity_ значение rhs.initialCapacity_
79   Записывает в rhs.allocator_ значение 0
80   Записывает в rhs.ownAllocator_ значение 0
81   Записывает в rhs.stack_ значение 0
82   Записывает в rhs.stackTop_ значение 0
83   Записывает в rhs.stackEnd_ значение 0
84   Записывает в rhs.initialCapacity_ значение 0
86 Возвращает *this
```

<a id="sym-1898832"></a>

## internal::Stack::Swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 90 · function

```
void internal::Stack::Swap(Stack & rhs)
```

Границы Ctags · строки 90–97

```
91 Вызывает internal::Swap(allocator_, rhs.allocator_)
92 Вызывает internal::Swap(ownAllocator_, rhs.ownAllocator_)
93 Вызывает internal::Swap(stack_, rhs.stack_)
94 Вызывает internal::Swap(stackTop_, rhs.stackTop_)
95 Вызывает internal::Swap(stackEnd_, rhs.stackEnd_)
96 Вызывает internal::Swap(initialCapacity_, rhs.initialCapacity_)
```

<a id="sym-1898833"></a>

## internal::Stack::Clear

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 99 · function

```
void internal::Stack::Clear()
```

Выполняет присваивание stackTop_ из stack_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в stackTop_ значение stack_
```

<a id="sym-1898834"></a>

## internal::Stack::ShrinkToFit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 101 · function

```
void internal::Stack::ShrinkToFit()
```

AST · строки 101–111

```
102 Если (Empty())
104   Вызывает Allocator::Free(stack_)
105   Записывает в stack_ значение 0
106   Записывает в stackTop_ значение 0
107   Записывает в stackEnd_ значение 0
109 Иначе
110   Вызывает Resize(GetSize())
```

<a id="sym-1898835"></a>

## internal::Stack::Reserve

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 116 · function

```
RAPIDJSON_FORCEINLINE void internal::Stack::Reserve(size_t count=1)
```

AST · строки 116–120

```
118 Если (RAPIDJSON_UNLIKELY(static_cast<std::ptrdiff_t>(sizeof(T) * count) > (stackEnd_ - stackTop_)))
119   Вызывает Expand<T>(count)
```

<a id="sym-1898836"></a>

## internal::Stack::Push

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 123 · function

```
RAPIDJSON_FORCEINLINE T * internal::Stack::Push(size_t count=1)
```

AST · строки 123–126

```
124 Вызывает Reserve<T>(count)
125 Возвращает PushUnsafe<T>(count)
```

<a id="sym-1898837"></a>

## internal::Stack::PushUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 129 · function

```
RAPIDJSON_FORCEINLINE T * internal::Stack::PushUnsafe(size_t count=1)
```

AST · строки 129–135

```
130 Вызывает RAPIDJSON_ASSERT(stackTop_)
131 Вызывает RAPIDJSON_ASSERT(static_cast<std::ptrdiff_t>(sizeof(T) * count) <= (stackEnd_ - stackTop_))
132 Объявляет — T* ret = reinterpret_cast<T*>(stackTop_);
133 Обновляет stackTop_ операцией += с sizeof(T) * count
134 Возвращает ret
```

<a id="sym-1898838"></a>

## internal::Stack::Pop

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 138 · function

```
T * internal::Stack::Pop(size_t count)
```

AST · строки 138–142

```
139 Вызывает RAPIDJSON_ASSERT(GetSize() >= count * sizeof(T))
140 Обновляет stackTop_ операцией -= с count * sizeof(T)
141 Возвращает reinterpret_cast<T*>(stackTop_)
```

<a id="sym-1898839"></a>

## internal::Stack::Top

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 145 · function

```
T * internal::Stack::Top()
```

AST · строки 145–148

```
146 Вызывает RAPIDJSON_ASSERT(GetSize() >= sizeof(T))
147 Возвращает reinterpret_cast<T*>(stackTop_ - sizeof(T))
```

<a id="sym-1898840"></a>

## internal::Stack::Top

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 151 · function

```
const T * internal::Stack::Top() const
```

AST · строки 151–154

```
152 Вызывает RAPIDJSON_ASSERT(GetSize() >= sizeof(T))
153 Возвращает reinterpret_cast<T*>(stackTop_ - sizeof(T))
```

<a id="sym-1898841"></a>

## internal::Stack::End

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 157 · function

```
T * internal::Stack::End()
```

AST · строки 157–157

```
157 Возвращает reinterpret_cast<T*>(stackTop_)
```

<a id="sym-1898842"></a>

## internal::Stack::End

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 160 · function

```
const T * internal::Stack::End() const
```

AST · строки 160–160

```
160 Возвращает reinterpret_cast<T*>(stackTop_)
```

<a id="sym-1898843"></a>

## internal::Stack::Bottom

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 163 · function

```
T * internal::Stack::Bottom()
```

AST · строки 163–163

```
163 Возвращает reinterpret_cast<T*>(stack_)
```

<a id="sym-1898844"></a>

## internal::Stack::Bottom

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 166 · function

```
const T * internal::Stack::Bottom() const
```

AST · строки 166–166

```
166 Возвращает reinterpret_cast<T*>(stack_)
```

<a id="sym-1898845"></a>

## internal::Stack::HasAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 168 · function

```
bool internal::Stack::HasAllocator() const
```

Результат определяет оператор != для левого операнда allocator_ и правого операнда 0.

AST · строки 168–170

```
169 Возвращает allocator_ != 0
```

<a id="sym-1898846"></a>

## internal::Stack::GetAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 172 · function

```
Allocator & internal::Stack::GetAllocator()
```

Границы Ctags · строки 172–175

```
173 Вызывает RAPIDJSON_ASSERT(allocator_)
174 Возвращает *allocator_
```

<a id="sym-1898847"></a>

## internal::Stack::Empty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 177 · function

```
bool internal::Stack::Empty() const
```

Результат определяет оператор == для левого операнда stackTop_ и правого операнда stack_.

AST · строки 177–177

```
177 Возвращает stackTop_ == stack_
```

<a id="sym-1898848"></a>

## internal::Stack::GetSize

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 178 · function

```
size_t internal::Stack::GetSize() const
```

AST · строки 178–178

```
178 Возвращает static_cast<size_t>(stackTop_ - stack_)
```

<a id="sym-1898849"></a>

## internal::Stack::GetCapacity

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 179 · function

```
size_t internal::Stack::GetCapacity() const
```

AST · строки 179–179

```
179 Возвращает static_cast<size_t>(stackEnd_ - stack_)
```

<a id="sym-1898850"></a>

## internal::Stack::Expand

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 183 · function

```
void internal::Stack::Expand(size_t count)
```

AST · строки 183–199

```
185 Объявляет — size_t newCapacity;
186 Если (stack_ == 0)
187   Если (!allocator_)
188     Записывает в ownAllocator_ значение allocator_ = RAPIDJSON_NEW(Allocator)()
189   Записывает в newCapacity значение initialCapacity_
190 Иначе
191   Записывает в newCapacity значение GetCapacity()
192   Обновляет newCapacity операцией += с (newCapacity + 1) / 2
194 Объявляет — size_t newSize = GetSize() + sizeof(T) * count;
195 Если (newCapacity < newSize)
196   Записывает в newCapacity значение newSize
198 Вызывает Resize(newCapacity)
```

<a id="sym-1898851"></a>

## internal::Stack::Resize

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 201 · function

```
void internal::Stack::Resize(size_t newCapacity)
```

AST · строки 201–206

```
202 Объявляет — const size_t size = GetSize();
203 Записывает в stack_ значение static_cast<char*>(allocator_->Realloc(stack_, GetCapacity(), newCapacity))
204 Записывает в stackTop_ значение stack_ + size
205 Записывает в stackEnd_ значение stack_ + newCapacity
```

<a id="sym-1898852"></a>

## internal::Stack::Destroy

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 208 · function

```
void internal::Stack::Destroy()
```

AST · строки 208–211

```
209 Вызывает Allocator::Free(stack_)
210 Вызывает RAPIDJSON_DELETE(ownAllocator_)
```

<a id="sym-1898853"></a>

## internal::Stack::Stack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 214 · prototype

```
internal::Stack::Stack(const Stack &)
```

Комментарий исходника

```
Prohibit copy constructor & assignment operator.
```

<a id="sym-1898854"></a>

## internal::Stack::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/stack.h, строка 215 · prototype

```
Stack & internal::Stack::operator =(const Stack &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898855"></a>

## internal::StrLen

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strfunc.h, строка 31 · function

```
SizeType internal::StrLen(const Ch * s)
```

AST · строки 31–36

```
32 Вызывает RAPIDJSON_ASSERT(s != 0)
33 Объявляет — const Ch* p = s;
34 Цикл с условием — while (*p)
34   Операция — ++p
35 Возвращает SizeType(p - s)
```

<a id="sym-1898856"></a>

## internal::StrLen

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strfunc.h, строка 39 · function

```
SizeType internal::StrLen(const char * s)
```

AST · строки 39–41

```
40 Возвращает SizeType(std::strlen(s))
```

<a id="sym-1898857"></a>

## internal::StrLen

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strfunc.h, строка 44 · function

```
SizeType internal::StrLen(const wchar_t * s)
```

AST · строки 44–46

```
45 Возвращает SizeType(std::wcslen(s))
```

<a id="sym-1898858"></a>

## internal::StrCmp

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strfunc.h, строка 55 · function

```
int internal::StrCmp(const Ch * s1,const Ch * s2)
```

AST · строки 55–60

```
56 Вызывает RAPIDJSON_ASSERT(s1 != 0)
57 Вызывает RAPIDJSON_ASSERT(s2 != 0)
58 Цикл с условием — while(*s1 && (*s1 == *s2))
58   Операция — s1++
58   Операция — s2++
59 Возвращает static_cast<unsigned>(*s1) < static_cast<unsigned>(*s2) ? -1 : static_cast<unsigned>(*s1) > static_cast<unsigned>(*s2)
```

<a id="sym-1898859"></a>

## internal::CountStringCodePoint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strfunc.h, строка 64 · function

```
bool internal::CountStringCodePoint(const typename Encoding::Ch * s,SizeType length,SizeType * outCount)
```

AST · строки 64–78

```
65 Вызывает RAPIDJSON_ASSERT(s != 0)
66 Вызывает RAPIDJSON_ASSERT(outCount != 0)
67 Объявляет — GenericStringStream<Encoding> is(s);
68 Объявляет — const typename Encoding::Ch* end = s + length;
69 Объявляет — SizeType count = 0;
70 Цикл с условием — while (is.src_ < end)
71   Объявляет — unsigned codepoint;
72   Если (!Encoding::Decode(is, &codepoint))
73     Возвращает false
74   Операция — count++
76 Записывает в *outCount значение count
77 Возвращает true
```

<a id="sym-1898860"></a>

## internal::FastPath

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strtod.h, строка 28 · function

```
double internal::FastPath(double significand,int exp)
```

AST · строки 28–35

```
29 Если (exp < -308)
30   Возвращает 0.0
31 Иначе
31   Если (exp >= 0)
32     Возвращает significand * internal::Pow10(exp)
33   Иначе
34     Возвращает significand / internal::Pow10(-exp)
```

<a id="sym-1898861"></a>

## internal::StrtodNormalPrecision

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strtod.h, строка 37 · function

```
double internal::StrtodNormalPrecision(double d,int p)
```

AST · строки 37–46

```
38 Если (p < -308)
40   Записывает в d значение FastPath(d, -308)
41   Записывает в d значение FastPath(d, p + 308)
43 Иначе
44   Записывает в d значение FastPath(d, p)
45 Возвращает d
```

<a id="sym-1898862"></a>

## internal::Min3

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strtod.h, строка 49 · function

```
T internal::Min3(T a,T b,T c)
```

AST · строки 49–54

```
50 Объявляет — T m = a;
51 Если (m > b)
51   Записывает в m значение b
52 Если (m > c)
52   Записывает в m значение c
53 Возвращает m
```

<a id="sym-1898863"></a>

## internal::CheckWithinHalfULP

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strtod.h, строка 56 · function

```
int internal::CheckWithinHalfULP(double b,const BigInteger & d,int dExp)
```

AST · строки 56–111

```
57 Объявляет — const Double db(b);
58 Объявляет — const uint64_t bInt = db.IntegerSignificand();
59 Объявляет — const int bExp = db.IntegerExponent();
60 Объявляет — const int hExp = bExp - 1;
62 Объявляет — int dS_Exp2 = 0, dS_Exp5 = 0, bS_Exp2 = 0, bS_Exp5 = 0, hS_Exp2 = 0, hS_Exp5 = 0;
65 Если (dExp >= 0)
66   Обновляет dS_Exp2 операцией += с dExp
67   Обновляет dS_Exp5 операцией += с dExp
69 Иначе
70   Обновляет bS_Exp2 операцией -= с dExp
71   Обновляет bS_Exp5 операцией -= с dExp
72   Обновляет hS_Exp2 операцией -= с dExp
73   Обновляет hS_Exp5 операцией -= с dExp
77 Если (bExp >= 0)
78   Обновляет bS_Exp2 операцией += с bExp
79 Иначе
80   Обновляет dS_Exp2 операцией -= с bExp
81   Обновляет hS_Exp2 операцией -= с bExp
85 Если (hExp >= 0)
86   Обновляет hS_Exp2 операцией += с hExp
87 Иначе
88   Обновляет dS_Exp2 операцией -= с hExp
89   Обновляет bS_Exp2 операцией -= с hExp
93 Объявляет — int common_Exp2 = Min3(dS_Exp2, bS_Exp2, hS_Exp2);
94 Обновляет dS_Exp2 операцией -= с common_Exp2
95 Обновляет bS_Exp2 операцией -= с common_Exp2
96 Обновляет hS_Exp2 операцией -= с common_Exp2
98 Объявляет — BigInteger dS = d;
99 Обновляет dS.MultiplyPow5(static_cast<unsigned>(dS_Exp5)) операцией <<= с static_cast<unsigned>(dS_Exp2)
101 Объявляет — BigInteger bS(bInt);
102 Обновляет bS.MultiplyPow5(static_cast<unsigned>(bS_Exp5)) операцией <<= с static_cast<unsigned>(bS_Exp2)
104 Объявляет — BigInteger hS(1);
105 Обновляет hS.MultiplyPow5(static_cast<unsigned>(hS_Exp5)) операцией <<= с static_cast<unsigned>(hS_Exp2)
107 Объявляет — BigInteger delta(0);
108 Вызывает dS.Difference(bS, &delta)
110 Возвращает delta.Compare(hS)
```

<a id="sym-1898864"></a>

## internal::StrtodFast

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strtod.h, строка 113 · function

```
bool internal::StrtodFast(double d,int p,double * result)
```

AST · строки 113–128

```
116 Если (p > 22 && p < 22 + 16)
118   Обновляет d операцией *= с internal::Pow10(p - 22)
119   Записывает в p значение 22
122 Если (p >= -22 && p <= 22 && d <= 9007199254740991.0)
123   Записывает в *result значение FastPath(d, p)
124   Возвращает true
126 Иначе
127   Возвращает false
```

<a id="sym-1898865"></a>

## internal::StrtodDiyFp

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strtod.h, строка 132 · function

```
bool internal::StrtodDiyFp(const Ch * decimals,int dLen,int dExp,double * result)
```

AST · строки 132–207

```
133 Объявляет — uint64_t significand = 0;
134 Объявляет — int i = 0;
135 Цикл — for (; i < dLen; i++)
136   Если (significand > RAPIDJSON_UINT64_C2(0x19999999, 0x99999999) || (significand == RAPIDJSON_UINT64_C2(0x19999999, 0x99999999) && decimals[i] > Ch('5')))
138     Выходит из ближайшего цикла или switch — break;
139   Записывает в significand значение significand * 10u + static_cast<unsigned>(decimals[i] - Ch('0'))
142 Если (i < dLen && decimals[i] >= Ch('5'))
143   Операция — significand++
145 Объявляет — int remaining = dLen - i;
146 Объявляет — const int kUlpShift = 3;
147 Объявляет — const int kUlp = 1 << kUlpShift;
148 Объявляет — int64_t error = (remaining == 0) ? 0 : kUlp / 2;
150 Объявляет — DiyFp v(significand, 0);
151 Записывает в v значение v.Normalize()
152 Обновляет error операцией <<= с -v.e
154 Обновляет dExp операцией += с remaining
156 Объявляет — int actualExp;
157 Объявляет — DiyFp cachedPower = GetCachedPower10(dExp, &actualExp);
158 Если (actualExp != dExp)
159   Объявляет — static const DiyFp kPow10[] = { DiyFp(RAPIDJSON_UINT64_C2(0xa0000000, 0x00000000), -60), // 10^1 DiyFp(RAPIDJSON_UINT64_C2(0xc8000000, 0x00000000), -57), // 10^2 DiyFp(RAPIDJSON_UINT64_C2(0xfa000000, 0x00000000), -54), // 10^3 DiyFp(RAPIDJSON_UINT64_C2(0x9c400000, 0x00000000), -50), // 10^4 DiyFp(RAPIDJSON_UINT64_C2(0xc3500000, 0x00000000), -47), // 10^5 DiyFp(RAPIDJSON_UINT64_C2(0xf4240000, 0x00000000), -44), // 10^6 DiyFp(RAPIDJSON_UINT64_C2(0x98968000, 0x00000000), -40) // 10^7 };
168   Объявляет — int adjustment = dExp - actualExp;
169   Вызывает RAPIDJSON_ASSERT(adjustment >= 1 && adjustment < 8)
170   Записывает в v значение v * kPow10[adjustment - 1]
171   Если (dLen + adjustment > 19)
172     Обновляет error операцией += с kUlp / 2
175 Записывает в v значение v * cachedPower
177 Обновляет error операцией += с kUlp + (error == 0 ? 0 : 1)
179 Объявляет — const int oldExp = v.e;
180 Записывает в v значение v.Normalize()
181 Обновляет error операцией <<= с oldExp - v.e
183 Объявляет — const int effectiveSignificandSize = Double::EffectiveSignificandSize(64 + v.e);
184 Объявляет — int precisionSize = 64 - effectiveSignificandSize;
185 Если (precisionSize + kUlpShift >= 64)
186   Объявляет — int scaleExp = (precisionSize + kUlpShift) - 63;
187   Обновляет v.f операцией >>= с scaleExp
188   Обновляет v.e операцией += с scaleExp
189   Записывает в error значение (error >> scaleExp) + 1 + kUlp
190   Обновляет precisionSize операцией -= с scaleExp
193 Объявляет — DiyFp rounded(v.f >> precisionSize, v.e + precisionSize);
194 Объявляет — const uint64_t precisionBits = (v.f & ((uint64_t(1) << precisionSize) - 1)) * kUlp;
195 Объявляет — const uint64_t halfWay = (uint64_t(1) << (precisionSize - 1)) * kUlp;
196 Если (precisionBits >= halfWay + static_cast<unsigned>(error))
197   Операция — rounded.f++
198   Если (rounded.f & (DiyFp::kDpHiddenBit << 1))
199     Обновляет rounded.f операцией >>= с 1
200     Операция — rounded.e++
204 Записывает в *result значение rounded.ToDouble()
206 Возвращает halfWay - static_cast<unsigned>(error) >= precisionBits || precisionBits >= halfWay + static_cast<unsigned>(error)
```

<a id="sym-1898866"></a>

## internal::StrtodBigInteger

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strtod.h, строка 210 · function

```
double internal::StrtodBigInteger(double approx,const Ch * decimals,int dLen,int dExp)
```

AST · строки 210–226

```
211 Вызывает RAPIDJSON_ASSERT(dLen >= 0)
212 Объявляет — const BigInteger dInt(decimals, static_cast<unsigned>(dLen));
213 Объявляет — Double a(approx);
214 Объявляет — int cmp = CheckWithinHalfULP(a.Value(), dInt, dExp);
215 Если (cmp < 0)
216   Возвращает a.Value()
217 Иначе
217   Если (cmp == 0)
219     Если (a.Significand() & 1)
220       Возвращает a.NextPositiveDouble()
221     Иначе
222       Возвращает a.Value()
224   Иначе
225     Возвращает a.NextPositiveDouble()
```

<a id="sym-1898867"></a>

## internal::StrtodFullPrecision

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/strtod.h, строка 229 · function

```
double internal::StrtodFullPrecision(double d,int p,const Ch * decimals,size_t length,size_t decimalPosition,int exp)
```

AST · строки 229–288

```
230 Вызывает RAPIDJSON_ASSERT(d >= 0.0)
231 Вызывает RAPIDJSON_ASSERT(length >= 1)
233 Объявляет — double result = 0.0;
234 Если (StrtodFast(d, p, &result))
235   Возвращает result
237 Вызывает RAPIDJSON_ASSERT(length <= INT_MAX)
238 Объявляет — int dLen = static_cast<int>(length);
240 Вызывает RAPIDJSON_ASSERT(length >= decimalPosition)
241 Вызывает RAPIDJSON_ASSERT(length - decimalPosition <= INT_MAX)
242 Объявляет — int dExpAdjust = static_cast<int>(length - decimalPosition);
244 Вызывает RAPIDJSON_ASSERT(exp >= INT_MIN + dExpAdjust)
245 Объявляет — int dExp = exp - dExpAdjust;
248 Вызывает RAPIDJSON_ASSERT(dExp <= INT_MAX - dLen)
251 Цикл с условием — while (dLen > 0 && *decimals == '0')
252   Операция — dLen--
253   Операция — decimals++
257 Цикл с условием — while (dLen > 0 && decimals[dLen - 1] == '0')
258   Операция — dLen--
259   Операция — dExp++
262 Если (dLen == 0)
263   Возвращает 0.0
267 Объявляет — const int kMaxDecimalDigit = 767 + 1;
268 Если (dLen > kMaxDecimalDigit)
269   Обновляет dExp операцией += с dLen - kMaxDecimalDigit
270   Записывает в dLen значение kMaxDecimalDigit
275 Если (dLen + dExp <= -324)
276   Возвращает 0.0
280 Если (dLen + dExp > 309)
281   Возвращает std::numeric_limits<double>::infinity()
283 Если (StrtodDiyFp(decimals, dLen, dExp, &result))
284   Возвращает result
287 Возвращает StrtodBigInteger(result, decimals, dLen, dExp)
```

<a id="sym-1898868"></a>

## internal::Swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/internal/swap.h, строка 33 · function

```
void internal::Swap(T & a,T & b)
```

Границы Ctags · строки 33–37

```
34 Объявляет — T tmp = a;
35 Записывает в a значение b
36 Записывает в b значение tmp
```

<a id="sym-1898869"></a>

## BasicIStreamWrapper::BasicIStreamWrapper

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 57 · function

```
BasicIStreamWrapper::BasicIStreamWrapper(StreamType & stream)
```

AST · строки 57–59

```
57 Инициализирует — : stream_(stream), buffer_(peekBuffer_), bufferSize_(4), bufferLast_(0), current_(buffer_), readCount_(0), count_(0), eof_(false)
58 Вызывает Read()
```

<a id="sym-1898870"></a>

## BasicIStreamWrapper::BasicIStreamWrapper

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 67 · function

```
BasicIStreamWrapper::BasicIStreamWrapper(StreamType & stream,char * buffer,size_t bufferSize)
```

AST · строки 67–70

```
67 Инициализирует — : stream_(stream), buffer_(buffer), bufferSize_(bufferSize), bufferLast_(0), current_(buffer_), readCount_(0), count_(0), eof_(false)
68 Вызывает RAPIDJSON_ASSERT(bufferSize >= 4)
69 Вызывает Read()
```

<a id="sym-1898871"></a>

## BasicIStreamWrapper::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 72 · function

```
Ch BasicIStreamWrapper::Peek() const
```

AST · строки 72–72

```
72 Возвращает *current_
```

<a id="sym-1898872"></a>

## BasicIStreamWrapper::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 73 · function

```
Ch BasicIStreamWrapper::Take()
```

AST · строки 73–73

```
73 Объявляет — Ch c = *current_;
73 Вызывает Read()
73 Возвращает c
```

<a id="sym-1898873"></a>

## BasicIStreamWrapper::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 74 · function

```
size_t BasicIStreamWrapper::Tell() const
```

AST · строки 74–74

```
74 Возвращает count_ + static_cast<size_t>(current_ - buffer_)
```

<a id="sym-1898874"></a>

## BasicIStreamWrapper::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 77 · function

```
void BasicIStreamWrapper::Put(Ch)
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898875"></a>

## BasicIStreamWrapper::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 78 · function

```
void BasicIStreamWrapper::Flush()
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898876"></a>

## BasicIStreamWrapper::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 79 · function

```
Ch * BasicIStreamWrapper::PutBegin()
```

AST · строки 79–79

```
79 Вызывает RAPIDJSON_ASSERT(false)
79 Возвращает 0
```

<a id="sym-1898877"></a>

## BasicIStreamWrapper::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 80 · function

```
size_t BasicIStreamWrapper::PutEnd(Ch *)
```

AST · строки 80–80

```
80 Вызывает RAPIDJSON_ASSERT(false)
80 Возвращает 0
```

<a id="sym-1898878"></a>

## BasicIStreamWrapper::Peek4

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 83 · function

```
const Ch * BasicIStreamWrapper::Peek4() const
```

AST · строки 83–85

```
84 Возвращает (current_ + 4 - !eof_ <= bufferLast_) ? current_ : 0
```

<a id="sym-1898879"></a>

## BasicIStreamWrapper::BasicIStreamWrapper

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 88 · prototype

```
BasicIStreamWrapper::BasicIStreamWrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1898880"></a>

## BasicIStreamWrapper::BasicIStreamWrapper

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 89 · prototype

```
BasicIStreamWrapper::BasicIStreamWrapper(const BasicIStreamWrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898881"></a>

## BasicIStreamWrapper::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 90 · prototype

```
BasicIStreamWrapper & BasicIStreamWrapper::operator =(const BasicIStreamWrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898882"></a>

## BasicIStreamWrapper::Read

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/istreamwrapper.h, строка 92 · function

```
void BasicIStreamWrapper::Read()
```

AST · строки 92–107

```
93 Если (current_ < bufferLast_)
94   Операция — ++current_
95 Иначе
95   Если (!eof_)
96     Обновляет count_ операцией += с readCount_
97     Записывает в readCount_ значение bufferSize_
98     Записывает в bufferLast_ значение buffer_ + readCount_ - 1
99     Записывает в current_ значение buffer_
101     Если (!stream_.read(buffer_, static_cast<std::streamsize>(bufferSize_)))
102       Записывает в readCount_ значение static_cast<size_t>(stream_.gcount())
103       Записывает в *(bufferLast_ = buffer_ + readCount_) значение '\0'
104       Записывает в eof_ значение true
```

<a id="sym-1898883"></a>

## GenericMemoryBuffer::GenericMemoryBuffer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 40 · function

```
GenericMemoryBuffer::GenericMemoryBuffer(Allocator * allocator=0,size_t capacity=kDefaultCapacity)
```

AST · строки 40–40

```
40 Инициализирует — : stack_(allocator, capacity)
40 Пустое тело функции.
```

<a id="sym-1898884"></a>

## GenericMemoryBuffer::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 42 · function

```
void GenericMemoryBuffer::Put(Ch c)
```

AST · строки 42–42

```
42 Записывает в *stack_.template Push<Ch>() значение c
```

<a id="sym-1898885"></a>

## GenericMemoryBuffer::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 43 · function

```
void GenericMemoryBuffer::Flush()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1898886"></a>

## GenericMemoryBuffer::Clear

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 45 · function

```
void GenericMemoryBuffer::Clear()
```

Передаёт управление stack_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает stack_.Clear()
```

<a id="sym-1898887"></a>

## GenericMemoryBuffer::ShrinkToFit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 46 · function

```
void GenericMemoryBuffer::ShrinkToFit()
```

Передаёт управление stack_.ShrinkToFit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает stack_.ShrinkToFit()
```

<a id="sym-1898888"></a>

## GenericMemoryBuffer::Push

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 47 · function

```
Ch * GenericMemoryBuffer::Push(size_t count)
```

AST · строки 47–47

```
47 Возвращает stack_.template Push<Ch>(count)
```

<a id="sym-1898889"></a>

## GenericMemoryBuffer::Pop

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 48 · function

```
void GenericMemoryBuffer::Pop(size_t count)
```

AST · строки 48–48

```
48 Вызывает stack_.template Pop<Ch>(count)
```

<a id="sym-1898890"></a>

## GenericMemoryBuffer::GetBuffer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 50 · function

```
const Ch * GenericMemoryBuffer::GetBuffer() const
```

AST · строки 50–52

```
51 Возвращает stack_.template Bottom<Ch>()
```

<a id="sym-1898891"></a>

## GenericMemoryBuffer::GetSize

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 54 · function

```
size_t GenericMemoryBuffer::GetSize() const
```

Возвращает результат stack_.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает stack_.GetSize()
```

<a id="sym-1898892"></a>

## PutN

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorybuffer.h, строка 64 · function

```
void PutN(MemoryBuffer & memoryBuffer,char c,size_t n)
```

AST · строки 64–66

```
65 Вызывает std::memset(memoryBuffer.stack_.Push<char>(n), c, n * sizeof(c))
```

<a id="sym-1898893"></a>

## MemoryStream::MemoryStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorystream.h, строка 43 · function

```
MemoryStream::MemoryStream(const Ch * src,size_t size)
```

AST · строки 43–43

```
43 Инициализирует — : src_(src), begin_(src), end_(src + size), size_(size)
43 Пустое тело функции.
```

<a id="sym-1898894"></a>

## MemoryStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorystream.h, строка 45 · function

```
Ch MemoryStream::Peek() const
```

AST · строки 45–45

```
45 Возвращает RAPIDJSON_UNLIKELY(src_ == end_) ? '\0' : *src_
```

<a id="sym-1898895"></a>

## MemoryStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorystream.h, строка 46 · function

```
Ch MemoryStream::Take()
```

AST · строки 46–46

```
46 Возвращает RAPIDJSON_UNLIKELY(src_ == end_) ? '\0' : *src_++
```

<a id="sym-1898896"></a>

## MemoryStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorystream.h, строка 47 · function

```
size_t MemoryStream::Tell() const
```

AST · строки 47–47

```
47 Возвращает static_cast<size_t>(src_ - begin_)
```

<a id="sym-1898897"></a>

## MemoryStream::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorystream.h, строка 49 · function

```
Ch * MemoryStream::PutBegin()
```

AST · строки 49–49

```
49 Вызывает RAPIDJSON_ASSERT(false)
49 Возвращает 0
```

<a id="sym-1898898"></a>

## MemoryStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorystream.h, строка 50 · function

```
void MemoryStream::Put(Ch)
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898899"></a>

## MemoryStream::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorystream.h, строка 51 · function

```
void MemoryStream::Flush()
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1898900"></a>

## MemoryStream::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorystream.h, строка 52 · function

```
size_t MemoryStream::PutEnd(Ch *)
```

AST · строки 52–52

```
52 Вызывает RAPIDJSON_ASSERT(false)
52 Возвращает 0
```

<a id="sym-1898901"></a>

## MemoryStream::Peek4

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/memorystream.h, строка 55 · function

```
const Ch * MemoryStream::Peek4() const
```

AST · строки 55–57

```
56 Возвращает Tell() + 4 <= size_ ? src_ : 0
```

<a id="sym-1898902"></a>

## imaxdiv

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/msinttypes/inttypes.h, строка 290 · function

```
imaxdiv_t __cdecl imaxdiv(intmax_t numer,intmax_t denom)
```

AST · строки 290–304

```
292 Объявляет — imaxdiv_t result;
294 Записывает в result.quot значение numer / denom
295 Записывает в result.rem значение numer % denom
297 Если (numer < 0 && result.rem > 0)
299   Операция — ++result.quot
300   Обновляет result.rem операцией -= с denom
303 Возвращает result
```

<a id="sym-1898903"></a>

## BasicOStreamWrapper::BasicOStreamWrapper

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 48 · function

```
BasicOStreamWrapper::BasicOStreamWrapper(StreamType & stream)
```

AST · строки 48–48

```
48 Инициализирует — : stream_(stream)
48 Пустое тело функции.
```

<a id="sym-1898904"></a>

## BasicOStreamWrapper::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 50 · function

```
void BasicOStreamWrapper::Put(Ch c)
```

Передаёт управление stream_.put с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 50–52

```
51 Вызывает stream_.put(c)
```

<a id="sym-1898905"></a>

## BasicOStreamWrapper::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 54 · function

```
void BasicOStreamWrapper::Flush()
```

Передаёт управление stream_.flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–56

```
55 Вызывает stream_.flush()
```

<a id="sym-1898906"></a>

## BasicOStreamWrapper::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 59 · function

```
char BasicOStreamWrapper::Peek() const
```

AST · строки 59–59

```
59 Вызывает RAPIDJSON_ASSERT(false)
59 Возвращает 0
```

<a id="sym-1898907"></a>

## BasicOStreamWrapper::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 60 · function

```
char BasicOStreamWrapper::Take()
```

AST · строки 60–60

```
60 Вызывает RAPIDJSON_ASSERT(false)
60 Возвращает 0
```

<a id="sym-1898908"></a>

## BasicOStreamWrapper::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 61 · function

```
size_t BasicOStreamWrapper::Tell() const
```

AST · строки 61–61

```
61 Вызывает RAPIDJSON_ASSERT(false)
61 Возвращает 0
```

<a id="sym-1898909"></a>

## BasicOStreamWrapper::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 62 · function

```
char * BasicOStreamWrapper::PutBegin()
```

AST · строки 62–62

```
62 Вызывает RAPIDJSON_ASSERT(false)
62 Возвращает 0
```

<a id="sym-1898910"></a>

## BasicOStreamWrapper::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 63 · function

```
size_t BasicOStreamWrapper::PutEnd(char *)
```

AST · строки 63–63

```
63 Вызывает RAPIDJSON_ASSERT(false)
63 Возвращает 0
```

<a id="sym-1898911"></a>

## BasicOStreamWrapper::BasicOStreamWrapper

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 66 · prototype

```
BasicOStreamWrapper::BasicOStreamWrapper(const BasicOStreamWrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898912"></a>

## BasicOStreamWrapper::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/ostreamwrapper.h, строка 67 · prototype

```
BasicOStreamWrapper & BasicOStreamWrapper::operator =(const BasicOStreamWrapper &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1898913"></a>

## GenericPointer::GenericPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 98 · function

```
GenericPointer::GenericPointer(Allocator * allocator=0)
```

AST · строки 98–98

```
98 Инициализирует — : allocator_(allocator), ownAllocator_(), nameBuffer_(), tokens_(), tokenCount_(), parseErrorOffset_(), parseErrorCode_(kPointerParseErrorNone)
98 Пустое тело функции.
```

<a id="sym-1898914"></a>

## GenericPointer::GenericPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 105 · function

```
GenericPointer::GenericPointer(const Ch * source,Allocator * allocator=0)
```

AST · строки 105–107

```
105 Инициализирует — : allocator_(allocator), ownAllocator_(), nameBuffer_(), tokens_(), tokenCount_(), parseErrorOffset_(), parseErrorCode_(kPointerParseErrorNone)
106 Вызывает Parse(source, internal::StrLen(source))
```

<a id="sym-1898915"></a>

## GenericPointer::GenericPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 116 · function

```
GenericPointer::GenericPointer(const std::basic_string<Ch> & source,Allocator * allocator=0)
```

AST · строки 116–118

```
116 Инициализирует — : allocator_(allocator), ownAllocator_(), nameBuffer_(), tokens_(), tokenCount_(), parseErrorOffset_(), parseErrorCode_(kPointerParseErrorNone)
117 Вызывает Parse(source.c_str(), source.size())
```

<a id="sym-1898916"></a>

## GenericPointer::GenericPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 128 · function

```
GenericPointer::GenericPointer(const Ch * source,size_t length,Allocator * allocator=0)
```

AST · строки 128–130

```
128 Инициализирует — : allocator_(allocator), ownAllocator_(), nameBuffer_(), tokens_(), tokenCount_(), parseErrorOffset_(), parseErrorCode_(kPointerParseErrorNone)
129 Вызывает Parse(source, length)
```

<a id="sym-1898917"></a>

## GenericPointer::GenericPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 154 · function

```
GenericPointer::GenericPointer(const Token * tokens,size_t tokenCount)
```

AST · строки 154–154

```
154 Инициализирует — : allocator_(), ownAllocator_(), nameBuffer_(), tokens_(const_cast<Token*>(tokens)), tokenCount_(tokenCount), parseErrorOffset_(), parseErrorCode_(kPointerParseErrorNone)
154 Пустое тело функции.
```

<a id="sym-1898918"></a>

## GenericPointer::GenericPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 157 · function

```
GenericPointer::GenericPointer(const GenericPointer & rhs)
```

AST · строки 157–159

```
157 Инициализирует — : allocator_(), ownAllocator_(), nameBuffer_(), tokens_(), tokenCount_(), parseErrorOffset_(), parseErrorCode_(kPointerParseErrorNone)
158 Записывает в *this значение rhs
```

<a id="sym-1898919"></a>

## GenericPointer::GenericPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 162 · function

```
GenericPointer::GenericPointer(const GenericPointer & rhs,Allocator * allocator)
```

AST · строки 162–164

```
162 Инициализирует — : allocator_(allocator), ownAllocator_(), nameBuffer_(), tokens_(), tokenCount_(), parseErrorOffset_(), parseErrorCode_(kPointerParseErrorNone)
163 Записывает в *this значение rhs
```

<a id="sym-1898920"></a>

## GenericPointer::~GenericPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 167 · function

```
GenericPointer::~GenericPointer()
```

AST · строки 167–171

```
168 Если (nameBuffer_)
169   Вызывает Allocator::Free(tokens_)
170 Вызывает RAPIDJSON_DELETE(ownAllocator_)
```

<a id="sym-1898921"></a>

## GenericPointer::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 174 · function

```
GenericPointer & GenericPointer::operator =(const GenericPointer & rhs)
```

Границы Ctags · строки 174–192

```
175 Если (this != &rhs)
177   Если (nameBuffer_)
178     Вызывает Allocator::Free(tokens_)
180   Записывает в tokenCount_ значение rhs.tokenCount_
181   Записывает в parseErrorOffset_ значение rhs.parseErrorOffset_
182   Записывает в parseErrorCode_ значение rhs.parseErrorCode_
184   Если (rhs.nameBuffer_)
185     Вызывает CopyFromRaw(rhs)
186   Иначе
187     Записывает в tokens_ значение rhs.tokens_
188     Записывает в nameBuffer_ значение 0
191 Возвращает *this
```

<a id="sym-1898922"></a>

## GenericPointer::Swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 199 · function

```
GenericPointer & GenericPointer::Swap(GenericPointer & other)
```

Границы Ctags · строки 199–208

```
200 Вызывает internal::Swap(allocator_, other.allocator_)
201 Вызывает internal::Swap(ownAllocator_, other.ownAllocator_)
202 Вызывает internal::Swap(nameBuffer_, other.nameBuffer_)
203 Вызывает internal::Swap(tokens_, other.tokens_)
204 Вызывает internal::Swap(tokenCount_, other.tokenCount_)
205 Вызывает internal::Swap(parseErrorOffset_, other.parseErrorOffset_)
206 Вызывает internal::Swap(parseErrorCode_, other.parseErrorCode_)
207 Возвращает *this
```

<a id="sym-1898923"></a>

## swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 222 · function

```
void swap(GenericPointer & a,GenericPointer & b)
```

Передаёт управление a.Swap с аргументами b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 222–222

```
222 Вызывает a.Swap(b)
```

<a id="sym-1898924"></a>

## GenericPointer::Append

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 235 · function

```
GenericPointer GenericPointer::Append(const Token & token,Allocator * allocator=0) const
```

AST · строки 235–244

```
236 Объявляет — GenericPointer r;
237 Записывает в r.allocator_ значение allocator
238 Объявляет — Ch *p = r.CopyFromRaw(*this, 1, token.length + 1);
239 Вызывает std::memcpy(p, token.name, (token.length + 1) * sizeof(Ch))
240 Записывает в r.tokens_[tokenCount_].name значение p
241 Записывает в r.tokens_[tokenCount_].length значение token.length
242 Записывает в r.tokens_[tokenCount_].index значение token.index
243 Возвращает r
```

<a id="sym-1898925"></a>

## GenericPointer::Append

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 253 · function

```
GenericPointer GenericPointer::Append(const Ch * name,SizeType length,Allocator * allocator=0) const
```

AST · строки 253–256

```
254 Объявляет — Token token = { name, length, kPointerInvalidIndex };
255 Возвращает Append(token, allocator)
```

<a id="sym-1898926"></a>

## GenericPointer::Append

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 266 · function

```
GenericPointer::Append(T * name,Allocator * allocator=0) const
```

AST · строки 266–268

```
267 Возвращает Append(name, internal::StrLen(name), allocator)
```

<a id="sym-1898927"></a>

## GenericPointer::Append

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 277 · function

```
GenericPointer GenericPointer::Append(const std::basic_string<Ch> & name,Allocator * allocator=0) const
```

AST · строки 277–279

```
278 Возвращает Append(name.c_str(), static_cast<SizeType>(name.size()), allocator)
```

<a id="sym-1898928"></a>

## GenericPointer::Append

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 288 · function

```
GenericPointer GenericPointer::Append(SizeType index,Allocator * allocator=0) const
```

AST · строки 288–305

```
289 Объявляет — char buffer[21];
290 Объявляет — char* end = sizeof(SizeType) == 4 ? internal::u32toa(index, buffer) : internal::u64toa(index, buffer);
291 Объявляет — SizeType length = static_cast<SizeType>(end - buffer);
292 Записывает в buffer[length] значение '\0'
294 Если (sizeof(Ch) == 1)
295   Объявляет — Token token = { reinterpret_cast<Ch*>(buffer), length, index };
296   Возвращает Append(token, allocator)
298 Иначе
299   Объявляет — Ch name[21];
300   Цикл — for (size_t i = 0; i <= length; i++)
301     Записывает в name[i] значение static_cast<Ch>(buffer[i])
302   Объявляет — Token token = { name, length, index };
303   Возвращает Append(token, allocator)
```

<a id="sym-1898929"></a>

## GenericPointer::Append

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 313 · function

```
GenericPointer GenericPointer::Append(const ValueType & token,Allocator * allocator=0) const
```

AST · строки 313–321

```
314 Если (token.IsString())
315   Возвращает Append(token.GetString(), token.GetStringLength(), allocator)
316 Иначе
317   Вызывает RAPIDJSON_ASSERT(token.IsUint64())
318   Вызывает RAPIDJSON_ASSERT(token.GetUint64() <= SizeType(~0))
319   Возвращает Append(static_cast<SizeType>(token.GetUint64()), allocator)
```

<a id="sym-1898930"></a>

## GenericPointer::IsValid

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 327 · function

```
bool GenericPointer::IsValid() const
```

Результат определяет оператор == для левого операнда parseErrorCode_ и правого операнда kPointerParseErrorNone.

AST · строки 327–327

```
327 Возвращает parseErrorCode_ == kPointerParseErrorNone
```

<a id="sym-1898931"></a>

## GenericPointer::GetParseErrorOffset

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 330 · function

```
size_t GenericPointer::GetParseErrorOffset() const
```

AST · строки 330–330

```
330 Возвращает parseErrorOffset_
```

<a id="sym-1898932"></a>

## GenericPointer::GetParseErrorCode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 333 · function

```
PointerParseErrorCode GenericPointer::GetParseErrorCode() const
```

AST · строки 333–333

```
333 Возвращает parseErrorCode_
```

<a id="sym-1898933"></a>

## GenericPointer::GetAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 338 · function

```
Allocator & GenericPointer::GetAllocator()
```

Границы Ctags · строки 338–338

```
338 Возвращает *allocator_
```

<a id="sym-1898934"></a>

## GenericPointer::GetTokens

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 344 · function

```
const Token * GenericPointer::GetTokens() const
```

AST · строки 344–344

```
344 Возвращает tokens_
```

<a id="sym-1898935"></a>

## GenericPointer::GetTokenCount

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 347 · function

```
size_t GenericPointer::GetTokenCount() const
```

AST · строки 347–347

```
347 Возвращает tokenCount_
```

<a id="sym-1898936"></a>

## GenericPointer::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 358 · function

```
bool GenericPointer::operator ==(const GenericPointer & rhs) const
```

AST · строки 358–372

```
359 Если (!IsValid() || !rhs.IsValid() || tokenCount_ != rhs.tokenCount_)
360   Возвращает false
362 Цикл — for (size_t i = 0; i < tokenCount_; i++)
363   Если (tokens_[i].index != rhs.tokens_[i].index || tokens_[i].length != rhs.tokens_[i].length || (tokens_[i].length != 0 && std::memcmp(tokens_[i].name, rhs.tokens_[i].name, sizeof(Ch)* tokens_[i].length) != 0))
367     Возвращает false
371 Возвращает true
```

<a id="sym-1898937"></a>

## GenericPointer::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 378 · function

```
bool GenericPointer::operator !=(const GenericPointer & rhs) const
```

AST · строки 378–378

```
378 Возвращает !(*this == rhs)
```

<a id="sym-1898938"></a>

## GenericPointer::operator <

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 384 · function

```
bool GenericPointer::operator <(const GenericPointer & rhs) const
```

AST · строки 384–405

```
385 Если (!IsValid())
386   Возвращает false
387 Если (!rhs.IsValid())
388   Возвращает true
390 Если (tokenCount_ != rhs.tokenCount_)
391   Возвращает tokenCount_ < rhs.tokenCount_
393 Цикл — for (size_t i = 0; i < tokenCount_; i++)
394   Если (tokens_[i].index != rhs.tokens_[i].index)
395     Возвращает tokens_[i].index < rhs.tokens_[i].index
397   Если (tokens_[i].length != rhs.tokens_[i].length)
398     Возвращает tokens_[i].length < rhs.tokens_[i].length
400   Если (int cmp = std::memcmp(tokens_[i].name, rhs.tokens_[i].name, sizeof(Ch) * tokens_[i].length))
401     Возвращает cmp < 0
404 Возвращает false
```

<a id="sym-1898939"></a>

## GenericPointer::Stringify

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 418 · function

```
bool GenericPointer::Stringify(OutputStream & os) const
```

AST · строки 418–420

```
419 Возвращает Stringify<false, OutputStream>(os)
```

<a id="sym-1898940"></a>

## GenericPointer::StringifyUriFragment

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 428 · function

```
bool GenericPointer::StringifyUriFragment(OutputStream & os) const
```

AST · строки 428–430

```
429 Возвращает Stringify<true, OutputStream>(os)
```

<a id="sym-1898941"></a>

## GenericPointer::Create

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 452 · function

```
ValueType & GenericPointer::Create(ValueType & root,typename ValueType::AllocatorType & allocator,bool * alreadyExist=0) const
```

Границы Ctags · строки 452–499

```
453 Вызывает RAPIDJSON_ASSERT(IsValid())
454 Объявляет — ValueType* v = &root;
455 Объявляет — bool exist = true;
456 Цикл — for (const Token *t = tokens_; t != tokens_ + tokenCount_; ++t)
457   Если (v->IsArray() && t->name[0] == '-' && t->length == 1)
458     Вызывает v->PushBack(ValueType().Move(), allocator)
459     Записывает в v значение &((*v)[v->Size() - 1])
460     Записывает в exist значение false
462   Иначе
463     Если (t->index == kPointerInvalidIndex)
464       Если (!v->IsObject())
465         Вызывает v->SetObject()
467     Иначе
468       Если (!v->IsArray() && !v->IsObject())
469         Вызывает v->SetArray()
472     Если (v->IsArray())
473       Если (t->index >= v->Size())
474         Вызывает v->Reserve(t->index + 1, allocator)
475         Цикл с условием — while (t->index >= v->Size())
476           Вызывает v->PushBack(ValueType().Move(), allocator)
477         Записывает в exist значение false
479       Записывает в v значение &((*v)[t->index])
481     Иначе
482       Объявляет — typename ValueType::MemberIterator m = v->FindMember(GenericValue<EncodingType>(GenericStringRef<Ch>(t->name, t->length)));
483       Если (m == v->MemberEnd())
484         Вызывает v->AddMember(ValueType(t->name, t->length, allocator).Move(), ValueType().Move(), allocator)
485         Записывает в m значение v->MemberEnd()
486         Записывает в v значение &(--m)->value
487         Записывает в exist значение false
489       Иначе
490         Записывает в v значение &m->value
495 Если (alreadyExist)
496   Записывает в *alreadyExist значение exist
498 Возвращает *v
```

<a id="sym-1898942"></a>

## GenericPointer::Create

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 508 · function

```
ValueType & GenericPointer::Create(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,bool * alreadyExist=0) const
```

Границы Ctags · строки 508–510

```
509 Возвращает Create(document, document.GetAllocator(), alreadyExist)
```

<a id="sym-1898943"></a>

## GenericPointer::GetUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 534 · function

```
UriType GenericPointer::GetUri(ValueType & root,const UriType & rootUri,size_t * unresolvedTokenIndex=0,Allocator * allocator=0) const
```

AST · строки 534–571

```
535 Объявляет — static const Ch kIdString[] = { 'i', 'd', '\0' };
536 Объявляет — static const ValueType kIdValue(kIdString, 2);
537 Объявляет — UriType base = UriType(rootUri, allocator);
538 Вызывает RAPIDJSON_ASSERT(IsValid())
539 Объявляет — ValueType* v = &root;
540 Цикл — for (const Token *t = tokens_; t != tokens_ + tokenCount_; ++t)
541   Выбор ветви — switch (v->GetType())
542     Ветка kObjectType
545       Объявляет — typename ValueType::MemberIterator m = v->FindMember(kIdValue);
546       Если (m != v->MemberEnd() && (m->value).IsString())
547         Объявляет — UriType here = UriType(m->value, allocator).Resolve(base, allocator);
548         Записывает в base значение here
550       Записывает в m значение v->FindMember(GenericValue<EncodingType>(GenericStringRef<Ch>(t->name, t->length)))
551       Если (m == v->MemberEnd())
552         Выходит из ближайшего цикла или switch — break;
553       Записывает в v значение &m->value
555       Переходит к следующей итерации — continue;
556     Ветка kArrayType
557       Если (t->index == kPointerInvalidIndex || t->index >= v->Size())
558         Выходит из ближайшего цикла или switch — break;
559       Записывает в v значение &((*v)[t->index])
560       Переходит к следующей итерации — continue;
561     Ветка default
562       Выходит из ближайшего цикла или switch — break;
566   Если (unresolvedTokenIndex)
567     Записывает в *unresolvedTokenIndex значение static_cast<size_t>(t - tokens_)
568   Возвращает UriType(allocator)
570 Возвращает base
```

<a id="sym-1898944"></a>

## GenericPointer::GetUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 573 · function

```
UriType GenericPointer::GetUri(const ValueType & root,const UriType & rootUri,size_t * unresolvedTokenIndex=0,Allocator * allocator=0) const
```

AST · строки 573–575

```
574 Возвращает GetUri(const_cast<ValueType&>(root), rootUri, unresolvedTokenIndex, allocator)
```

<a id="sym-1898945"></a>

## GenericPointer::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 595 · function

```
ValueType * GenericPointer::Get(ValueType & root,size_t * unresolvedTokenIndex=0) const
```

AST · строки 595–623

```
596 Вызывает RAPIDJSON_ASSERT(IsValid())
597 Объявляет — ValueType* v = &root;
598 Цикл — for (const Token *t = tokens_; t != tokens_ + tokenCount_; ++t)
599   Выбор ветви — switch (v->GetType())
600     Ветка kObjectType
602       Объявляет — typename ValueType::MemberIterator m = v->FindMember(GenericValue<EncodingType>(GenericStringRef<Ch>(t->name, t->length)));
603       Если (m == v->MemberEnd())
604         Выходит из ближайшего цикла или switch — break;
605       Записывает в v значение &m->value
607       Переходит к следующей итерации — continue;
608     Ветка kArrayType
609       Если (t->index == kPointerInvalidIndex || t->index >= v->Size())
610         Выходит из ближайшего цикла или switch — break;
611       Записывает в v значение &((*v)[t->index])
612       Переходит к следующей итерации — continue;
613     Ветка default
614       Выходит из ближайшего цикла или switch — break;
618   Если (unresolvedTokenIndex)
619     Записывает в *unresolvedTokenIndex значение static_cast<size_t>(t - tokens_)
620   Возвращает 0
622 Возвращает v
```

<a id="sym-1898946"></a>

## GenericPointer::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 630 · function

```
const ValueType * GenericPointer::Get(const ValueType & root,size_t * unresolvedTokenIndex=0) const
```

AST · строки 630–632

```
631 Возвращает Get(const_cast<ValueType&>(root), unresolvedTokenIndex)
```

<a id="sym-1898947"></a>

## GenericPointer::GetWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 649 · function

```
ValueType & GenericPointer::GetWithDefault(ValueType & root,const ValueType & defaultValue,typename ValueType::AllocatorType & allocator) const
```

Границы Ctags · строки 649–653

```
650 Объявляет — bool alreadyExist;
651 Объявляет — ValueType& v = Create(root, allocator, &alreadyExist);
652 Возвращает alreadyExist ? v : v.CopyFrom(defaultValue, allocator)
```

<a id="sym-1898948"></a>

## GenericPointer::GetWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 656 · function

```
ValueType & GenericPointer::GetWithDefault(ValueType & root,const Ch * defaultValue,typename ValueType::AllocatorType & allocator) const
```

Границы Ctags · строки 656–660

```
657 Объявляет — bool alreadyExist;
658 Объявляет — ValueType& v = Create(root, allocator, &alreadyExist);
659 Возвращает alreadyExist ? v : v.SetString(defaultValue, allocator)
```

<a id="sym-1898949"></a>

## GenericPointer::GetWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 664 · function

```
ValueType & GenericPointer::GetWithDefault(ValueType & root,const std::basic_string<Ch> & defaultValue,typename ValueType::AllocatorType & allocator) const
```

Границы Ctags · строки 664–668

```
665 Объявляет — bool alreadyExist;
666 Объявляет — ValueType& v = Create(root, allocator, &alreadyExist);
667 Возвращает alreadyExist ? v : v.SetString(defaultValue, allocator)
```

<a id="sym-1898950"></a>

## GenericPointer::GetWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 677 · function

```
GenericPointer::GetWithDefault(ValueType & root,T defaultValue,typename ValueType::AllocatorType & allocator) const
```

AST · строки 677–679

```
678 Возвращает GetWithDefault(root, ValueType(defaultValue).Move(), allocator)
```

<a id="sym-1898951"></a>

## GenericPointer::GetWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 683 · function

```
ValueType & GenericPointer::GetWithDefault(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,const ValueType & defaultValue) const
```

Границы Ctags · строки 683–685

```
684 Возвращает GetWithDefault(document, defaultValue, document.GetAllocator())
```

<a id="sym-1898952"></a>

## GenericPointer::GetWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 689 · function

```
ValueType & GenericPointer::GetWithDefault(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,const Ch * defaultValue) const
```

Границы Ctags · строки 689–691

```
690 Возвращает GetWithDefault(document, defaultValue, document.GetAllocator())
```

<a id="sym-1898953"></a>

## GenericPointer::GetWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 696 · function

```
ValueType & GenericPointer::GetWithDefault(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,const std::basic_string<Ch> & defaultValue) const
```

Границы Ctags · строки 696–698

```
697 Возвращает GetWithDefault(document, defaultValue, document.GetAllocator())
```

<a id="sym-1898954"></a>

## GenericPointer::GetWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 707 · function

```
GenericPointer::GetWithDefault(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,T defaultValue) const
```

AST · строки 707–709

```
708 Возвращает GetWithDefault(document, defaultValue, document.GetAllocator())
```

<a id="sym-1898955"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 726 · function

```
ValueType & GenericPointer::Set(ValueType & root,ValueType & value,typename ValueType::AllocatorType & allocator) const
```

Границы Ctags · строки 726–728

```
727 Возвращает Create(root, allocator) = value
```

<a id="sym-1898956"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 731 · function

```
ValueType & GenericPointer::Set(ValueType & root,const ValueType & value,typename ValueType::AllocatorType & allocator) const
```

Границы Ctags · строки 731–733

```
732 Возвращает Create(root, allocator).CopyFrom(value, allocator)
```

<a id="sym-1898957"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 736 · function

```
ValueType & GenericPointer::Set(ValueType & root,const Ch * value,typename ValueType::AllocatorType & allocator) const
```

Границы Ctags · строки 736–738

```
737 Возвращает Create(root, allocator) = ValueType(value, allocator).Move()
```

<a id="sym-1898958"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 742 · function

```
ValueType & GenericPointer::Set(ValueType & root,const std::basic_string<Ch> & value,typename ValueType::AllocatorType & allocator) const
```

Границы Ctags · строки 742–744

```
743 Возвращает Create(root, allocator) = ValueType(value, allocator).Move()
```

<a id="sym-1898959"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 753 · function

```
GenericPointer::Set(ValueType & root,T value,typename ValueType::AllocatorType & allocator) const
```

AST · строки 753–755

```
754 Возвращает Create(root, allocator) = ValueType(value).Move()
```

<a id="sym-1898960"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 759 · function

```
ValueType & GenericPointer::Set(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,ValueType & value) const
```

Границы Ctags · строки 759–761

```
760 Возвращает Create(document) = value
```

<a id="sym-1898961"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 765 · function

```
ValueType & GenericPointer::Set(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,const ValueType & value) const
```

Границы Ctags · строки 765–767

```
766 Возвращает Create(document).CopyFrom(value, document.GetAllocator())
```

<a id="sym-1898962"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 771 · function

```
ValueType & GenericPointer::Set(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,const Ch * value) const
```

Границы Ctags · строки 771–773

```
772 Возвращает Create(document) = ValueType(value, document.GetAllocator()).Move()
```

<a id="sym-1898963"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 778 · function

```
ValueType & GenericPointer::Set(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,const std::basic_string<Ch> & value) const
```

Границы Ctags · строки 778–780

```
779 Возвращает Create(document) = ValueType(value, document.GetAllocator()).Move()
```

<a id="sym-1898964"></a>

## GenericPointer::Set

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 789 · function

```
GenericPointer::Set(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,T value) const
```

AST · строки 789–791

```
790 Возвращает Create(document) = value
```

<a id="sym-1898965"></a>

## GenericPointer::Swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 808 · function

```
ValueType & GenericPointer::Swap(ValueType & root,ValueType & value,typename ValueType::AllocatorType & allocator) const
```

Границы Ctags · строки 808–810

```
809 Возвращает Create(root, allocator).Swap(value)
```

<a id="sym-1898966"></a>

## GenericPointer::Swap

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 814 · function

```
ValueType & GenericPointer::Swap(GenericDocument<EncodingType,typename ValueType::AllocatorType,stackAllocator> & document,ValueType & value) const
```

Границы Ctags · строки 814–816

```
815 Возвращает Create(document).Swap(value)
```

<a id="sym-1898967"></a>

## GenericPointer::Erase

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 827 · function

```
bool GenericPointer::Erase(ValueType & root) const
```

AST · строки 827–865

```
828 Вызывает RAPIDJSON_ASSERT(IsValid())
829 Если (tokenCount_ == 0)
830   Возвращает false
832 Объявляет — ValueType* v = &root;
833 Объявляет — const Token* last = tokens_ + (tokenCount_ - 1);
834 Цикл — for (const Token *t = tokens_; t != last; ++t)
835   Выбор ветви — switch (v->GetType())
836     Ветка kObjectType
838       Объявляет — typename ValueType::MemberIterator m = v->FindMember(GenericValue<EncodingType>(GenericStringRef<Ch>(t->name, t->length)));
839       Если (m == v->MemberEnd())
840         Возвращает false
841       Записывает в v значение &m->value
843       Выходит из ближайшего цикла или switch — break;
844     Ветка kArrayType
845       Если (t->index == kPointerInvalidIndex || t->index >= v->Size())
846         Возвращает false
847       Записывает в v значение &((*v)[t->index])
848       Выходит из ближайшего цикла или switch — break;
849     Ветка default
850       Возвращает false
854 Выбор ветви — switch (v->GetType())
855   Ветка kObjectType
856     Возвращает v->EraseMember(GenericStringRef<Ch>(last->name, last->length))
857   Ветка kArrayType
858     Если (last->index == kPointerInvalidIndex || last->index >= v->Size())
859       Возвращает false
860     Вызывает v->Erase(v->Begin() + last->index)
861     Возвращает true
862   Ветка default
863     Возвращает false
```

<a id="sym-1898968"></a>

## GenericPointer::CopyFromRaw

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 875 · function

```
Ch * GenericPointer::CopyFromRaw(const GenericPointer & rhs,size_t extraToken=0,size_t extraNameBufferSize=0)
```

AST · строки 875–905

```
876 Если (!allocator_)
877   Записывает в ownAllocator_ значение allocator_ = RAPIDJSON_NEW(Allocator)()
879 Объявляет — size_t nameBufferSize = rhs.tokenCount_;
880 Цикл — for (Token *t = rhs.tokens_; t != rhs.tokens_ + rhs.tokenCount_; ++t)
881   Обновляет nameBufferSize операцией += с t->length
883 Записывает в tokenCount_ значение rhs.tokenCount_ + extraToken
884 Записывает в tokens_ значение static_cast<Token *>(allocator_->Malloc(tokenCount_ * sizeof(Token) + (nameBufferSize + extraNameBufferSize) * sizeof(Ch)))
885 Записывает в nameBuffer_ значение reinterpret_cast<Ch *>(tokens_ + tokenCount_)
886 Если (rhs.tokenCount_ > 0)
887   Вызывает std::memcpy(tokens_, rhs.tokens_, rhs.tokenCount_ * sizeof(Token))
889 Если (nameBufferSize > 0)
890   Вызывает std::memcpy(nameBuffer_, rhs.nameBuffer_, nameBufferSize * sizeof(Ch))
896 Цикл — for (size_t i = 0; i < rhs.tokenCount_; ++i)
900   Объявляет — std::ptrdiff_t name_offset = rhs.tokens_[i].name - rhs.nameBuffer_;
901   Записывает в tokens_[i].name значение nameBuffer_ + name_offset
904 Возвращает nameBuffer_ + nameBufferSize
```

<a id="sym-1898969"></a>

## GenericPointer::NeedPercentEncode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 912 · function

```
bool GenericPointer::NeedPercentEncode(Ch c) const
```

AST · строки 912–914

```
913 Возвращает !((c >= '0' && c <= '9') || (c >= 'A' && c <='Z') || (c >= 'a' && c <= 'z') || c == '-' || c == '.' || c == '_' || c =='~')
```

<a id="sym-1898970"></a>

## GenericPointer::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 924 · function

```
void GenericPointer::Parse(const Ch * source,size_t length)
```

AST · строки 924–1054

```
925 Вызывает RAPIDJSON_ASSERT(source != NULL)
926 Вызывает RAPIDJSON_ASSERT(nameBuffer_ == 0)
927 Вызывает RAPIDJSON_ASSERT(tokens_ == 0)
930 Если (!allocator_)
931   Записывает в ownAllocator_ значение allocator_ = RAPIDJSON_NEW(Allocator)()
934 Записывает в tokenCount_ значение 0
935 Цикл — for (const Ch* s = source; s != source + length; s++)
936   Если (*s == '/')
937     Операция — tokenCount_++
939 Объявляет — Token* token = tokens_ = static_cast<Token *>(allocator_->Malloc(tokenCount_ * sizeof(Token) + length * sizeof(Ch)));
940 Объявляет — Ch* name = nameBuffer_ = reinterpret_cast<Ch *>(tokens_ + tokenCount_);
941 Объявляет — size_t i = 0;
944 Объявляет — bool uriFragment = false;
945 Если (source[i] == '#')
946   Записывает в uriFragment значение true
947   Операция — i++
950 Если (i != length && source[i] != '/')
951   Записывает в parseErrorCode_ значение kPointerParseErrorTokenMustBeginWithSolidus
952   Переходит к метке — goto error;
955 Цикл с условием — while (i < length)
956   Вызывает RAPIDJSON_ASSERT(source[i] == '/')
957   Операция — i++
959   Записывает в token->name значение name
960   Объявляет — bool isNumber = true;
962   Цикл с условием — while (i < length && source[i] != '/')
963     Объявляет — Ch c = source[i];
964     Если (uriFragment)
966       Если (c == '%')
967         Объявляет — PercentDecodeStream is(&source[i], source + length);
968         Объявляет — GenericInsituStringStream<EncodingType> os(name);
969         Объявляет — Ch* begin = os.PutBegin();
970         Если (!Transcoder<UTF8<>, EncodingType>().Validate(is, os) || !is.IsValid())
971           Записывает в parseErrorCode_ значение kPointerParseErrorInvalidPercentEncoding
972           Переходит к метке — goto error;
974         Объявляет — size_t len = os.PutEnd(begin);
975         Обновляет i операцией += с is.Tell() - 1
976         Если (len == 1)
977           Записывает в c значение *name
978         Иначе
979           Обновляет name операцией += с len
980           Записывает в isNumber значение false
981           Операция — i++
982           Переходит к следующей итерации — continue;
985       Иначе
985         Если (NeedPercentEncode(c))
986           Записывает в parseErrorCode_ значение kPointerParseErrorCharacterMustPercentEncode
987           Переходит к метке — goto error;
991     Операция — i++
994     Если (c == '~')
995       Если (i < length)
996         Записывает в c значение source[i]
997         Если (c == '0')
997           Записывает в c значение '~'
998         Иначе
998           Если (c == '1')
998             Записывает в c значение '/'
999           Иначе
1000             Записывает в parseErrorCode_ значение kPointerParseErrorInvalidEscape
1001             Переходит к метке — goto error;
1003         Операция — i++
1005       Иначе
1006         Записывает в parseErrorCode_ значение kPointerParseErrorInvalidEscape
1007         Переходит к метке — goto error;
1012     Если (c < '0' || c > '9')
1013       Записывает в isNumber значение false
1015     Записывает в *name++ значение c
1017   Записывает в token->length значение static_cast<SizeType>(name - token->name)
1018   Если (token->length == 0)
1019     Записывает в isNumber значение false
1020   Записывает в *name++ значение '\0'
1023   Если (isNumber && token->length > 1 && token->name[0] == '0')
1024     Записывает в isNumber значение false
1027   Объявляет — SizeType n = 0;
1028   Если (isNumber)
1029     Цикл — for (size_t j = 0; j < token->length; j++)
1030       Объявляет — SizeType m = n * 10 + static_cast<SizeType>(token->name[j] - '0');
1031       Если (m < n)
1032         Записывает в isNumber значение false
1033         Выходит из ближайшего цикла или switch — break;
1035       Записывает в n значение m
1039   Записывает в token->index значение isNumber ? n : kPointerInvalidIndex
1040   Операция — token++
1043 Вызывает RAPIDJSON_ASSERT(name <= nameBuffer_ + length)
1044 Записывает в parseErrorCode_ значение kPointerParseErrorNone
1045 Завершает вызов без значения
1047 Операция — error: Allocator::Free(tokens_);
1049 Записывает в nameBuffer_ значение 0
1050 Записывает в tokens_ значение 0
1051 Записывает в tokenCount_ значение 0
1052 Записывает в parseErrorOffset_ значение i
1053 Завершает вызов без значения
```

<a id="sym-1898971"></a>

## GenericPointer::Stringify

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1063 · function

```
bool GenericPointer::Stringify(OutputStream & os) const
```

AST · строки 1063–1094

```
1064 Вызывает RAPIDJSON_ASSERT(IsValid())
1066 Если (uriFragment)
1067   Вызывает os.Put('#')
1069 Цикл — for (Token *t = tokens_; t != tokens_ + tokenCount_; ++t)
1070   Вызывает os.Put('/')
1071   Цикл — for (size_t j = 0; j < t->length; j++)
1072     Объявляет — Ch c = t->name[j];
1073     Если (c == '~')
1074       Вызывает os.Put('~')
1075       Вызывает os.Put('0')
1077     Иначе
1077       Если (c == '/')
1078         Вызывает os.Put('~')
1079         Вызывает os.Put('1')
1081       Иначе
1081         Если (uriFragment && NeedPercentEncode(c))
1083           Объявляет — GenericStringStream<typename ValueType::EncodingType> source(&t->name[j]);
1084           Объявляет — PercentEncodeStream<OutputStream> target(os);
1085           Если (!Transcoder<EncodingType, UTF8<> >().Validate(source, target))
1086             Возвращает false
1087           Обновляет j операцией += с source.Tell() - 1
1089         Иначе
1090           Вызывает os.Put(c)
1093 Возвращает true
```

<a id="sym-1898972"></a>

## GenericPointer::PercentDecodeStream::PercentDecodeStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1111 · function

```
GenericPointer::PercentDecodeStream::PercentDecodeStream(const Ch * source,const Ch * end)
```

AST · строки 1111–1111

```
1111 Инициализирует — : src_(source), head_(source), end_(end), valid_(true)
1111 Пустое тело функции.
```

<a id="sym-1898973"></a>

## GenericPointer::PercentDecodeStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1113 · function

```
Ch GenericPointer::PercentDecodeStream::Take()
```

AST · строки 1113–1133

```
1114 Если (*src_ != '%' || src_ + 3 > end_)
1115   Записывает в valid_ значение false
1116   Возвращает 0
1118 Операция — src_++
1119 Объявляет — Ch c = 0;
1120 Цикл — for (int j = 0; j < 2; j++)
1121   Записывает в c значение static_cast<Ch>(c << 4)
1122   Объявляет — Ch h = *src_;
1123   Если (h >= '0' && h <= '9')
1123     Записывает в c значение static_cast<Ch>(c + h - '0')
1124   Иначе
1124     Если (h >= 'A' && h <= 'F')
1124       Записывает в c значение static_cast<Ch>(c + h - 'A' + 10)
1125     Иначе
1125       Если (h >= 'a' && h <= 'f')
1125         Записывает в c значение static_cast<Ch>(c + h - 'a' + 10)
1126       Иначе
1127         Записывает в valid_ значение false
1128         Возвращает 0
1130   Операция — src_++
1132 Возвращает c
```

<a id="sym-1898974"></a>

## GenericPointer::PercentDecodeStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1135 · function

```
size_t GenericPointer::PercentDecodeStream::Tell() const
```

AST · строки 1135–1135

```
1135 Возвращает static_cast<size_t>(src_ - head_)
```

<a id="sym-1898975"></a>

## GenericPointer::PercentDecodeStream::IsValid

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1136 · function

```
bool GenericPointer::PercentDecodeStream::IsValid() const
```

AST · строки 1136–1136

```
1136 Возвращает valid_
```

<a id="sym-1898976"></a>

## GenericPointer::PercentEncodeStream::PercentEncodeStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1149 · function

```
GenericPointer::PercentEncodeStream::PercentEncodeStream(OutputStream & os)
```

AST · строки 1149–1149

```
1149 Инициализирует — : os_(os)
1149 Пустое тело функции.
```

<a id="sym-1898977"></a>

## GenericPointer::PercentEncodeStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1150 · function

```
void GenericPointer::PercentEncodeStream::Put(char c)
```

AST · строки 1150–1156

```
1151 Объявляет — unsigned char u = static_cast<unsigned char>(c);
1152 Объявляет — static const char hexDigits[16] = { '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F' };
1153 Вызывает os_.Put('%')
1154 Вызывает os_.Put(static_cast<typename OutputStream::Ch>(hexDigits[u >> 4]))
1155 Вызывает os_.Put(static_cast<typename OutputStream::Ch>(hexDigits[u & 15]))
```

<a id="sym-1898978"></a>

## CreateValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1179 · function

```
T::ValueType & CreateValueByPointer(T & root,const GenericPointer<typename T::ValueType> & pointer,typename T::AllocatorType & a)
```

Возвращает результат pointer.Create с аргументами root, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1179–1181

```
1180 Возвращает pointer.Create(root, a)
```

<a id="sym-1898979"></a>

## CreateValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1184 · function

```
T::ValueType & CreateValueByPointer(T & root,const CharType (& source)[N],typename T::AllocatorType & a)
```

Границы Ctags · строки 1184–1186

```
1185 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Create(root, a)
```

<a id="sym-1898980"></a>

## CreateValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1191 · function

```
DocumentType::ValueType & CreateValueByPointer(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer)
```

Возвращает результат pointer.Create с аргументами document. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1191–1193

```
1192 Возвращает pointer.Create(document)
```

<a id="sym-1898981"></a>

## CreateValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1196 · function

```
DocumentType::ValueType & CreateValueByPointer(DocumentType & document,const CharType (& source)[N])
```

Границы Ctags · строки 1196–1198

```
1197 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).Create(document)
```

<a id="sym-1898982"></a>

## GetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1203 · function

```
T::ValueType * GetValueByPointer(T & root,const GenericPointer<typename T::ValueType> & pointer,size_t * unresolvedTokenIndex=0)
```

Возвращает результат pointer.Get с аргументами root, unresolvedTokenIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1205

```
1204 Возвращает pointer.Get(root, unresolvedTokenIndex)
```

<a id="sym-1898983"></a>

## GetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1208 · function

```
const typename T::ValueType * GetValueByPointer(const T & root,const GenericPointer<typename T::ValueType> & pointer,size_t * unresolvedTokenIndex=0)
```

Возвращает результат pointer.Get с аргументами root, unresolvedTokenIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1210

```
1209 Возвращает pointer.Get(root, unresolvedTokenIndex)
```

<a id="sym-1898984"></a>

## GetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1213 · function

```
T::ValueType * GetValueByPointer(T & root,const CharType (& source)[N],size_t * unresolvedTokenIndex=0)
```

AST · строки 1213–1215

```
1214 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Get(root, unresolvedTokenIndex)
```

<a id="sym-1898985"></a>

## GetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1218 · function

```
const typename T::ValueType * GetValueByPointer(const T & root,const CharType (& source)[N],size_t * unresolvedTokenIndex=0)
```

AST · строки 1218–1220

```
1219 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Get(root, unresolvedTokenIndex)
```

<a id="sym-1898986"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1225 · function

```
T::ValueType & GetValueByPointerWithDefault(T & root,const GenericPointer<typename T::ValueType> & pointer,const typename T::ValueType & defaultValue,typename T::AllocatorType & a)
```

Возвращает результат pointer.GetWithDefault с аргументами root, defaultValue, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1225–1227

```
1226 Возвращает pointer.GetWithDefault(root, defaultValue, a)
```

<a id="sym-1898987"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1230 · function

```
T::ValueType & GetValueByPointerWithDefault(T & root,const GenericPointer<typename T::ValueType> & pointer,const typename T::Ch * defaultValue,typename T::AllocatorType & a)
```

Возвращает результат pointer.GetWithDefault с аргументами root, defaultValue, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1230–1232

```
1231 Возвращает pointer.GetWithDefault(root, defaultValue, a)
```

<a id="sym-1898988"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1236 · function

```
T::ValueType & GetValueByPointerWithDefault(T & root,const GenericPointer<typename T::ValueType> & pointer,const std::basic_string<typename T::Ch> & defaultValue,typename T::AllocatorType & a)
```

Возвращает результат pointer.GetWithDefault с аргументами root, defaultValue, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1236–1238

```
1237 Возвращает pointer.GetWithDefault(root, defaultValue, a)
```

<a id="sym-1898989"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1243 · function

```
GetValueByPointerWithDefault(T & root,const GenericPointer<typename T::ValueType> & pointer,T2 defaultValue,typename T::AllocatorType & a)
```

Возвращает результат pointer.GetWithDefault с аргументами root, defaultValue, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1243–1245

```
1244 Возвращает pointer.GetWithDefault(root, defaultValue, a)
```

<a id="sym-1898990"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1248 · function

```
T::ValueType & GetValueByPointerWithDefault(T & root,const CharType (& source)[N],const typename T::ValueType & defaultValue,typename T::AllocatorType & a)
```

Границы Ctags · строки 1248–1250

```
1249 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).GetWithDefault(root, defaultValue, a)
```

<a id="sym-1898991"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1253 · function

```
T::ValueType & GetValueByPointerWithDefault(T & root,const CharType (& source)[N],const typename T::Ch * defaultValue,typename T::AllocatorType & a)
```

Границы Ctags · строки 1253–1255

```
1254 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).GetWithDefault(root, defaultValue, a)
```

<a id="sym-1898992"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1259 · function

```
T::ValueType & GetValueByPointerWithDefault(T & root,const CharType (& source)[N],const std::basic_string<typename T::Ch> & defaultValue,typename T::AllocatorType & a)
```

Границы Ctags · строки 1259–1261

```
1260 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).GetWithDefault(root, defaultValue, a)
```

<a id="sym-1898993"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1266 · function

```
GetValueByPointerWithDefault(T & root,const CharType (& source)[N],T2 defaultValue,typename T::AllocatorType & a)
```

AST · строки 1266–1268

```
1267 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).GetWithDefault(root, defaultValue, a)
```

<a id="sym-1898994"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1273 · function

```
DocumentType::ValueType & GetValueByPointerWithDefault(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,const typename DocumentType::ValueType & defaultValue)
```

Возвращает результат pointer.GetWithDefault с аргументами document, defaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1273–1275

```
1274 Возвращает pointer.GetWithDefault(document, defaultValue)
```

<a id="sym-1898995"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1278 · function

```
DocumentType::ValueType & GetValueByPointerWithDefault(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,const typename DocumentType::Ch * defaultValue)
```

Возвращает результат pointer.GetWithDefault с аргументами document, defaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1278–1280

```
1279 Возвращает pointer.GetWithDefault(document, defaultValue)
```

<a id="sym-1898996"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1284 · function

```
DocumentType::ValueType & GetValueByPointerWithDefault(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,const std::basic_string<typename DocumentType::Ch> & defaultValue)
```

Возвращает результат pointer.GetWithDefault с аргументами document, defaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1284–1286

```
1285 Возвращает pointer.GetWithDefault(document, defaultValue)
```

<a id="sym-1898997"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1291 · function

```
GetValueByPointerWithDefault(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,T2 defaultValue)
```

Возвращает результат pointer.GetWithDefault с аргументами document, defaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1291–1293

```
1292 Возвращает pointer.GetWithDefault(document, defaultValue)
```

<a id="sym-1898998"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1296 · function

```
DocumentType::ValueType & GetValueByPointerWithDefault(DocumentType & document,const CharType (& source)[N],const typename DocumentType::ValueType & defaultValue)
```

Границы Ctags · строки 1296–1298

```
1297 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).GetWithDefault(document, defaultValue)
```

<a id="sym-1898999"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1301 · function

```
DocumentType::ValueType & GetValueByPointerWithDefault(DocumentType & document,const CharType (& source)[N],const typename DocumentType::Ch * defaultValue)
```

Границы Ctags · строки 1301–1303

```
1302 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).GetWithDefault(document, defaultValue)
```

<a id="sym-1899000"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1307 · function

```
DocumentType::ValueType & GetValueByPointerWithDefault(DocumentType & document,const CharType (& source)[N],const std::basic_string<typename DocumentType::Ch> & defaultValue)
```

Границы Ctags · строки 1307–1309

```
1308 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).GetWithDefault(document, defaultValue)
```

