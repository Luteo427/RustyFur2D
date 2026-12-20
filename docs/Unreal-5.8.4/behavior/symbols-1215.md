# Записи 1214001–1215000

[По модулям](README.md) · [Предыдущий том](symbols-1214.md) · [Следующий том](symbols-1216.md)

<a id="sym-1214001"></a>

## FStandardPlatformString::Strchr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 139 · function

```
UE_FORCEINLINE_HINT const WIDECHAR * FStandardPlatformString::Strchr(const WIDECHAR * String,WIDECHAR C)
```

Возвращает результат wcschr с аргументами  String, C . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает wcschr( String, C )
```

<a id="sym-1214002"></a>

## FStandardPlatformString::Strrchr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 144 · function

```
UE_FORCEINLINE_HINT const WIDECHAR * FStandardPlatformString::Strrchr(const WIDECHAR * String,WIDECHAR C)
```

Возвращает результат wcsrchr с аргументами  String, C . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает wcsrchr( String, C )
```

<a id="sym-1214003"></a>

## FStandardPlatformString::Atoi

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 149 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Atoi(const WIDECHAR * String)
```

AST · строки 149–152

```
151 Возвращает (int32)wcstol( String, NULL, 10 )
```

<a id="sym-1214004"></a>

## FStandardPlatformString::Atoi64

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 154 · function

```
UE_FORCEINLINE_HINT int64 FStandardPlatformString::Atoi64(const WIDECHAR * String)
```

Возвращает результат wcstoll с аргументами  String, NULL, 10 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает wcstoll( String, NULL, 10 )
```

<a id="sym-1214005"></a>

## FStandardPlatformString::Atof

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 159 · function

```
UE_FORCEINLINE_HINT float FStandardPlatformString::Atof(const WIDECHAR * String)
```

Возвращает результат wcstof с аргументами  String, NULL . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает wcstof( String, NULL )
```

<a id="sym-1214006"></a>

## FStandardPlatformString::Atod

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 164 · function

```
UE_FORCEINLINE_HINT double FStandardPlatformString::Atod(const WIDECHAR * String)
```

Возвращает результат wcstod с аргументами  String, NULL . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает wcstod( String, NULL )
```

<a id="sym-1214007"></a>

## FStandardPlatformString::Strtoi

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 169 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strtoi(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

AST · строки 169–172

```
171 Возвращает (int32)wcstol( Start, End, Base )
```

<a id="sym-1214008"></a>

## FStandardPlatformString::Strtoi64

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 174 · function

```
UE_FORCEINLINE_HINT int64 FStandardPlatformString::Strtoi64(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

Возвращает результат wcstoll с аргументами  Start, End, Base . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает wcstoll( Start, End, Base )
```

<a id="sym-1214009"></a>

## FStandardPlatformString::Strtoui64

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 179 · function

```
UE_FORCEINLINE_HINT uint64 FStandardPlatformString::Strtoui64(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

Возвращает результат wcstoull с аргументами  Start, End, Base . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает wcstoull( Start, End, Base )
```

<a id="sym-1214010"></a>

## FStandardPlatformString::Strtok

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 184 · function

```
WIDECHAR * FStandardPlatformString::Strtok(WIDECHAR * StrToken,const WIDECHAR * Delim,WIDECHAR ** Context)
```

AST с фрагментами · строки 184–190

```
187 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return wcstok(StrToken, Delim, Context);
189 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1214011"></a>

## FStandardPlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 195 · function

```
ANSICHAR * FStandardPlatformString::Strcpy(ANSICHAR * Dest,const ANSICHAR * Src)
```

AST с фрагментами · строки 195–201

```
198 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return strcpy( Dest, Src );
200 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1214012"></a>

## FStandardPlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 206 · function

```
ANSICHAR * FStandardPlatformString::Strcpy(ANSICHAR * Dest,SIZE_T DestCount,const ANSICHAR * Src)
```

AST с фрагментами · строки 206–212

```
209 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return strcpy(Dest, Src);
211 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1214013"></a>

## FStandardPlatformString::Strncpy

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 214 · function

```
ANSICHAR * FStandardPlatformString::Strncpy(ANSICHAR * Dest,const ANSICHAR * Src,SIZE_T MaxLen)
```

AST · строки 214–229

```
216 Ветка препроцессора — #if DO_CHECK
217   Если (UNLIKELY(MaxLen == 0))
219     Вызывает ReportZeroStrncpySize()
224 Вызывает PRAGMA_DISABLE_DEPRECATION_WARNINGS ::strncpy(Dest, Src, MaxLen)
226 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Dest[MaxLen-1]=0;
228 Возвращает Dest
```

<a id="sym-1214014"></a>

## FStandardPlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 231 · function

```
ANSICHAR * FStandardPlatformString::Strcat(ANSICHAR * Dest,const ANSICHAR * Src)
```

AST с фрагментами · строки 231–237

```
234 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return strcat( Dest, Src );
236 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1214015"></a>

## FStandardPlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 241 · function

```
ANSICHAR * FStandardPlatformString::Strcat(ANSICHAR * Dest,SIZE_T DestCount,const ANSICHAR * Src)
```

AST с фрагментами · строки 241–247

```
244 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return strcat(Dest, Src);
246 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1214016"></a>

## FStandardPlatformString::Strncat

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 249 · function

```
UE_FORCEINLINE_HINT ANSICHAR * FStandardPlatformString::Strncat(ANSICHAR * Dest,const ANSICHAR * Src,SIZE_T SrcLen)
```

AST · строки 249–252

```
251 Возвращает (ANSICHAR*)strncat(Dest, Src, SrcLen)
```

<a id="sym-1214017"></a>

## FStandardPlatformString::Strcmp

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 254 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strcmp(const ANSICHAR * String1,const ANSICHAR * String2)
```

Возвращает результат strcmp с аргументами String1, String2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает strcmp(String1, String2)
```

<a id="sym-1214018"></a>

## FStandardPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 259 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strncmp(const ANSICHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

Возвращает результат strncmp с аргументами  String1, String2, Count . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает strncmp( String1, String2, Count )
```

<a id="sym-1214019"></a>

## FStandardPlatformString::Strlen

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 264 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strlen(const ANSICHAR * String)
```

AST · строки 264–267

```
266 Возвращает (int32)strlen( String )
```

<a id="sym-1214020"></a>

## FStandardPlatformString::Strnlen

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 269 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strnlen(const ANSICHAR * String,SIZE_T StringSize)
```

AST · строки 269–272

```
271 Возвращает (int32)strnlen_s( String, StringSize )
```

<a id="sym-1214021"></a>

## FStandardPlatformString::Strstr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 274 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * FStandardPlatformString::Strstr(const ANSICHAR * String,const ANSICHAR * Find)
```

Возвращает результат strstr с аргументами String, Find. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает strstr(String, Find)
```

<a id="sym-1214022"></a>

## FStandardPlatformString::Strchr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 279 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * FStandardPlatformString::Strchr(const ANSICHAR * String,ANSICHAR C)
```

Возвращает результат strchr с аргументами String, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает strchr(String, C)
```

<a id="sym-1214023"></a>

## FStandardPlatformString::Strrchr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 284 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * FStandardPlatformString::Strrchr(const ANSICHAR * String,ANSICHAR C)
```

Возвращает результат strrchr с аргументами String, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает strrchr(String, C)
```

<a id="sym-1214024"></a>

## FStandardPlatformString::Atoi

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 289 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Atoi(const ANSICHAR * String)
```

Возвращает результат atoi с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает atoi( String )
```

<a id="sym-1214025"></a>

## FStandardPlatformString::Atoi64

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 294 · function

```
UE_FORCEINLINE_HINT int64 FStandardPlatformString::Atoi64(const ANSICHAR * String)
```

Возвращает результат strtoll с аргументами  String, NULL, 10 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает strtoll( String, NULL, 10 )
```

<a id="sym-1214026"></a>

## FStandardPlatformString::Atof

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 299 · function

```
UE_FORCEINLINE_HINT float FStandardPlatformString::Atof(const ANSICHAR * String)
```

AST · строки 299–302

```
301 Возвращает (float)atof( String )
```

<a id="sym-1214027"></a>

## FStandardPlatformString::Atod

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 304 · function

```
UE_FORCEINLINE_HINT double FStandardPlatformString::Atod(const ANSICHAR * String)
```

Возвращает результат atof с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает atof( String )
```

<a id="sym-1214028"></a>

## FStandardPlatformString::Strtoi

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 309 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strtoi(const ANSICHAR * Start,ANSICHAR ** End,int32 Base)
```

AST · строки 309–312

```
311 Возвращает (int32)strtol( Start, End, Base )
```

<a id="sym-1214029"></a>

## FStandardPlatformString::Strtoi64

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 314 · function

```
UE_FORCEINLINE_HINT int64 FStandardPlatformString::Strtoi64(const ANSICHAR * Start,ANSICHAR ** End,int32 Base)
```

Возвращает результат strtoll с аргументами Start, End, Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает strtoll(Start, End, Base)
```

<a id="sym-1214030"></a>

## FStandardPlatformString::Strtoui64

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 319 · function

```
UE_FORCEINLINE_HINT uint64 FStandardPlatformString::Strtoui64(const ANSICHAR * Start,ANSICHAR ** End,int32 Base)
```

Возвращает результат strtoull с аргументами Start, End, Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает strtoull(Start, End, Base)
```

<a id="sym-1214031"></a>

## FStandardPlatformString::Strtok

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 324 · function

```
ANSICHAR * FStandardPlatformString::Strtok(ANSICHAR * StrToken,const ANSICHAR * Delim,ANSICHAR ** Context)
```

AST с фрагментами · строки 324–330

```
327 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return strtok(StrToken, Delim);
329 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1214032"></a>

## FStandardPlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 335 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FStandardPlatformString::Strcpy(UTF8CHAR * Dest,const UTF8CHAR * Src)
```

AST · строки 335–338

```
337 Возвращает (UTF8CHAR*)Strcpy((ANSICHAR*)Dest, (const ANSICHAR*)Src)
```

<a id="sym-1214033"></a>

## FStandardPlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 343 · function

```
UTF8CHAR * FStandardPlatformString::Strcpy(UTF8CHAR * Dest,SIZE_T DestCount,const UTF8CHAR * Src)
```

AST с фрагментами · строки 343–348

```
345 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (UTF8CHAR*)
346 Вызывает Strcpy((ANSICHAR*)Dest, DestCount, (const ANSICHAR*)Src)
347 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1214034"></a>

## FStandardPlatformString::Strncpy

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 350 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FStandardPlatformString::Strncpy(UTF8CHAR * Dest,const UTF8CHAR * Src,SIZE_T MaxLen)
```

AST · строки 350–353

```
352 Возвращает (UTF8CHAR*)Strncpy((ANSICHAR*)Dest, (const ANSICHAR*)Src, MaxLen)
```

<a id="sym-1214035"></a>

## FStandardPlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 355 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FStandardPlatformString::Strcat(UTF8CHAR * Dest,const UTF8CHAR * Src)
```

AST · строки 355–358

```
357 Возвращает (UTF8CHAR*)Strcat((ANSICHAR*)Dest, (const ANSICHAR*)Src)
```

<a id="sym-1214036"></a>

## FStandardPlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 362 · function

```
UTF8CHAR * FStandardPlatformString::Strcat(UTF8CHAR * Dest,SIZE_T DestCount,const UTF8CHAR * Src)
```

AST с фрагментами · строки 362–367

```
364 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (UTF8CHAR*)
365 Вызывает Strcat((ANSICHAR*)Dest, DestCount, (const ANSICHAR*)Src)
366 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1214037"></a>

## FStandardPlatformString::Strncat

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 369 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FStandardPlatformString::Strncat(UTF8CHAR * Dest,const UTF8CHAR * Src,SIZE_T SrcLen)
```

AST · строки 369–372

```
371 Возвращает (UTF8CHAR*)Strncat((ANSICHAR*)Dest, (const ANSICHAR*)Src, SrcLen)
```

<a id="sym-1214038"></a>

## FStandardPlatformString::Strcmp

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 374 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strcmp(const UTF8CHAR * String1,const UTF8CHAR * String2)
```

AST · строки 374–377

```
376 Возвращает Strcmp((const ANSICHAR*)String1, (const ANSICHAR*)String2)
```

<a id="sym-1214039"></a>

## FStandardPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 379 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strncmp(const UTF8CHAR * String1,const UTF8CHAR * String2,SIZE_T Count)
```

AST · строки 379–382

```
381 Возвращает Strncmp((const ANSICHAR*)String1, (const ANSICHAR*)String2, Count)
```

<a id="sym-1214040"></a>

## FStandardPlatformString::Strlen

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 384 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strlen(const UTF8CHAR * String)
```

AST · строки 384–387

```
386 Возвращает Strlen((const ANSICHAR*)String)
```

<a id="sym-1214041"></a>

## FStandardPlatformString::Strnlen

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 389 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strnlen(const UTF8CHAR * String,SIZE_T StringSize)
```

AST · строки 389–392

```
391 Возвращает Strnlen((const ANSICHAR*)String, StringSize)
```

<a id="sym-1214042"></a>

## FStandardPlatformString::Strstr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 394 · function

```
UE_FORCEINLINE_HINT const UTF8CHAR * FStandardPlatformString::Strstr(const UTF8CHAR * String,const UTF8CHAR * Find)
```

AST · строки 394–397

```
396 Возвращает (const UTF8CHAR*)Strstr((const ANSICHAR*)String, (const ANSICHAR*)Find)
```

<a id="sym-1214043"></a>

## FStandardPlatformString::Strchr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 399 · function

```
UE_FORCEINLINE_HINT const UTF8CHAR * FStandardPlatformString::Strchr(const UTF8CHAR * String,UTF8CHAR C)
```

AST · строки 399–402

```
401 Возвращает (const UTF8CHAR*)Strchr((const ANSICHAR*)String, (ANSICHAR)C)
```

<a id="sym-1214044"></a>

## FStandardPlatformString::Strrchr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 404 · function

```
UE_FORCEINLINE_HINT const UTF8CHAR * FStandardPlatformString::Strrchr(const UTF8CHAR * String,UTF8CHAR C)
```

AST · строки 404–407

```
406 Возвращает (const UTF8CHAR*)Strrchr((const ANSICHAR*)String, (ANSICHAR)C)
```

<a id="sym-1214045"></a>

## FStandardPlatformString::Atoi

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 409 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Atoi(const UTF8CHAR * String)
```

AST · строки 409–412

```
411 Возвращает Atoi((const ANSICHAR*)String)
```

<a id="sym-1214046"></a>

## FStandardPlatformString::Atoi64

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 414 · function

```
UE_FORCEINLINE_HINT int64 FStandardPlatformString::Atoi64(const UTF8CHAR * String)
```

AST · строки 414–417

```
416 Возвращает Atoi64((const ANSICHAR*)String)
```

<a id="sym-1214047"></a>

## FStandardPlatformString::Atof

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 419 · function

```
UE_FORCEINLINE_HINT float FStandardPlatformString::Atof(const UTF8CHAR * String)
```

AST · строки 419–422

```
421 Возвращает Atof((const ANSICHAR*)String)
```

<a id="sym-1214048"></a>

## FStandardPlatformString::Atod

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 424 · function

```
UE_FORCEINLINE_HINT double FStandardPlatformString::Atod(const UTF8CHAR * String)
```

AST · строки 424–427

```
426 Возвращает Atod((const ANSICHAR*)String)
```

<a id="sym-1214049"></a>

## FStandardPlatformString::Strtoi

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 429 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strtoi(const UTF8CHAR * Start,UTF8CHAR ** End,int32 Base)
```

AST · строки 429–432

```
431 Возвращает Strtoi((const ANSICHAR*)Start, (ANSICHAR**)End, Base)
```

<a id="sym-1214050"></a>

## FStandardPlatformString::Strtoi64

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 434 · function

```
UE_FORCEINLINE_HINT int64 FStandardPlatformString::Strtoi64(const UTF8CHAR * Start,UTF8CHAR ** End,int32 Base)
```

AST · строки 434–437

```
436 Возвращает Strtoi64((const ANSICHAR*)Start, (ANSICHAR**)End, Base)
```

<a id="sym-1214051"></a>

## FStandardPlatformString::Strtoui64

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 439 · function

```
UE_FORCEINLINE_HINT uint64 FStandardPlatformString::Strtoui64(const UTF8CHAR * Start,UTF8CHAR ** End,int32 Base)
```

AST · строки 439–442

```
441 Возвращает Strtoui64((const ANSICHAR*)Start, (ANSICHAR**)End, Base)
```

<a id="sym-1214052"></a>

## FStandardPlatformString::Strtok

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 444 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FStandardPlatformString::Strtok(UTF8CHAR * StrToken,const UTF8CHAR * Delim,UTF8CHAR ** Context)
```

AST · строки 444–447

```
446 Возвращает (UTF8CHAR*)Strtok((ANSICHAR*)StrToken, (const ANSICHAR*)Delim, (ANSICHAR**)Context)
```

<a id="sym-1214053"></a>

## FStandardPlatformString::Strlen

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 453 · function

```
int32 FStandardPlatformString::Strlen(const UCS2CHAR * String)
```

AST · строки 453–462

```
455 Объявляет — int32 Result = 0;
456 Цикл с условием — while (*String++)
458   Операция — ++Result
461 Возвращает Result
```

<a id="sym-1214054"></a>

## FStandardPlatformString::Strnlen

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 464 · function

```
int32 FStandardPlatformString::Strnlen(const UCS2CHAR * String,SIZE_T StringSize)
```

AST · строки 464–473

```
466 Объявляет — int32 Result = 0;
467 Цикл с условием — while (StringSize-- > 0 && *String++)
469   Операция — ++Result
472 Возвращает Result
```

<a id="sym-1214055"></a>

## FCachedOSPageAllocator::FFreePageBlock::FFreePageBlock

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 18 · function

```
FCachedOSPageAllocator::FFreePageBlock::FFreePageBlock()
```

AST · строки 18–22

```
20 Записывает в Ptr значение nullptr
21 Записывает в ByteSize значение 0
```

<a id="sym-1214056"></a>

## FCachedOSPageAllocator::AllocateImpl

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 25 · prototype

```
void * FCachedOSPageAllocator::AllocateImpl(SIZE_T Size,uint32 CachedByteLimit,FFreePageBlock * First,FFreePageBlock * Last,uint32 & FreedPageBlocksNum,SIZE_T & CachedTotal,UE::FPlatformRecursiveMutex * Mutex)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191679)

<a id="sym-1214057"></a>

## FCachedOSPageAllocator::FreeImpl

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 26 · prototype

```
void FCachedOSPageAllocator::FreeImpl(void * Ptr,SIZE_T Size,uint32 NumCacheBlocks,uint32 CachedByteLimit,FFreePageBlock * First,uint32 & FreedPageBlocksNum,SIZE_T & CachedTotal,UE::FPlatformRecursiveMutex * Mutex,bool ThreadIsTimeCritical)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191680)

<a id="sym-1214058"></a>

## FCachedOSPageAllocator::FreeAllImpl

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 27 · prototype

```
void FCachedOSPageAllocator::FreeAllImpl(FFreePageBlock * First,uint32 & FreedPageBlocksNum,SIZE_T & CachedTotal,UE::FPlatformRecursiveMutex * Mutex)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191681)

<a id="sym-1214059"></a>

## FCachedOSPageAllocator::IsOSAllocation

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 29 · function

```
bool FCachedOSPageAllocator::IsOSAllocation(SIZE_T Size,uint32 CachedByteLimit)
```

AST · строки 29–32

```
31 Возвращает (FPlatformMemory::BinnedPlatformHasMemoryPoolForThisSize(Size) || Size > CachedByteLimit / 4)
```

<a id="sym-1214060"></a>

## TCachedOSPageAllocator::TCachedOSPageAllocator

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 38 · function

```
TCachedOSPageAllocator::TCachedOSPageAllocator()
```

AST · строки 38–42

```
39 Инициализирует — : CachedTotal(0) , FreedPageBlocksNum(0)
41 Пустое тело функции.
```

<a id="sym-1214061"></a>

## TCachedOSPageAllocator::Allocate

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 44 · function

```
UE_FORCEINLINE_HINT void * TCachedOSPageAllocator::Allocate(SIZE_T Size,uint32 AllocationHint=0,UE::FPlatformRecursiveMutex * Mutex=nullptr)
```

Возвращает результат AllocateImpl с аргументами Size, CachedByteLimit, FreedPageBlocks, FreedPageBlocks + FreedPageBlocksNum, FreedPageBlocksNum, CachedTotal, Mutex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает AllocateImpl(Size, CachedByteLimit, FreedPageBlocks, FreedPageBlocks + FreedPageBlocksNum, FreedPageBlocksNum, CachedTotal, Mutex)
```

<a id="sym-1214062"></a>

## TCachedOSPageAllocator::Free

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 49 · function

```
void TCachedOSPageAllocator::Free(void * Ptr,SIZE_T Size,UE::FPlatformRecursiveMutex * Mutex=nullptr,bool ThreadIsTimeCritical=false)
```

Возвращает результат FreeImpl с аргументами Ptr, Size, ThreadIsTimeCritical ? NumCacheBlocks*2 : NumCacheBlocks, CachedByteLimit, FreedPageBlocks, FreedPageBlocksNum, CachedTotal, Mutex, ThreadIsTimeCritical. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FreeImpl(Ptr, Size, ThreadIsTimeCritical ? NumCacheBlocks*2 : NumCacheBlocks, CachedByteLimit, FreedPageBlocks, FreedPageBlocksNum, CachedTotal, Mutex, ThreadIsTimeCritical)
```

<a id="sym-1214063"></a>

## TCachedOSPageAllocator::FreeAll

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 54 · function

```
void TCachedOSPageAllocator::FreeAll(UE::FPlatformRecursiveMutex * Mutex=nullptr)
```

Возвращает результат FreeAllImpl с аргументами FreedPageBlocks, FreedPageBlocksNum, CachedTotal, Mutex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FreeAllImpl(FreedPageBlocks, FreedPageBlocksNum, CachedTotal, Mutex)
```

<a id="sym-1214064"></a>

## TCachedOSPageAllocator::Refresh

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 60 · function

```
void TCachedOSPageAllocator::Refresh()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1214065"></a>

## TCachedOSPageAllocator::UpdateStats

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 64 · function

```
void TCachedOSPageAllocator::UpdateStats()
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1214066"></a>

## TCachedOSPageAllocator::GetCachedFreeTotal

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 68 · function

```
uint64 TCachedOSPageAllocator::GetCachedFreeTotal() const
```

AST · строки 68–71

```
70 Возвращает CachedTotal
```

<a id="sym-1214067"></a>

## TCachedOSPageAllocator::GetCachedImmediatelyFreeable

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 73 · function

```
uint64 TCachedOSPageAllocator::GetCachedImmediatelyFreeable() const
```

Возвращает результат GetCachedFreeTotal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает GetCachedFreeTotal()
```

<a id="sym-1214068"></a>

## TCachedOSPageAllocator::IsOSAllocation

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 78 · function

```
bool TCachedOSPageAllocator::IsOSAllocation(SIZE_T Size)
```

Возвращает результат FCachedOSPageAllocator::IsOSAllocation с аргументами Size, CachedByteLimit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает FCachedOSPageAllocator::IsOSAllocation(Size, CachedByteLimit)
```

<a id="sym-1214069"></a>

## TCachedOSPageAllocator::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/Allocators/CachedOSPageAllocator.h, строка 83 · function

```
void TCachedOSPageAllocator::DumpAllocatorStats(class FOutputDevice & Ar)
```

AST · строки 83–86

```
85 Вызывает Ar.Logf(TEXT("CachedOSPageAllocator = %fkb"), (double)GetCachedFreeTotal() / 1024.0)
```

<a id="sym-1214070"></a>

## FCachedOSVeryLargePageAllocator::FCachedOSVeryLargePageAllocator

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 38 · function

```
FCachedOSVeryLargePageAllocator::FCachedOSVeryLargePageAllocator()
```

AST · строки 38–44

```
39 Инициализирует — : bEnabled(true) , CachedFree(0) , ImmediatelyFreeable(0)
43 Вызывает Init()
```

<a id="sym-1214071"></a>

## FCachedOSVeryLargePageAllocator::~FCachedOSVeryLargePageAllocator

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 46 · prototype

```
FCachedOSVeryLargePageAllocator::~FCachedOSVeryLargePageAllocator()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1214072"></a>

## FCachedOSVeryLargePageAllocator::Allocate

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 48 · prototype

```
void * FCachedOSVeryLargePageAllocator::Allocate(SIZE_T Size,uint32 AllocationHint=0,UE::FPlatformRecursiveMutex * Mutex=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191685)

<a id="sym-1214073"></a>

## FCachedOSVeryLargePageAllocator::Free

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 50 · prototype

```
void FCachedOSVeryLargePageAllocator::Free(void * Ptr,SIZE_T Size,UE::FPlatformRecursiveMutex * Mutex=nullptr,bool ThreadIsTimeCritical=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191688)

<a id="sym-1214074"></a>

## FCachedOSVeryLargePageAllocator::FreeAll

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 52 · prototype

```
void FCachedOSVeryLargePageAllocator::FreeAll(UE::FPlatformRecursiveMutex * Mutex=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191690)

<a id="sym-1214075"></a>

## FCachedOSVeryLargePageAllocator::Refresh

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 55 · prototype

```
void FCachedOSVeryLargePageAllocator::Refresh()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191684)

Комментарий исходника

```
Refresh cached os allocator if needed. Will preallocate / reduce backstore if preallocation is enabled
```

<a id="sym-1214076"></a>

## FCachedOSVeryLargePageAllocator::UpdateStats

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 57 · prototype

```
void FCachedOSVeryLargePageAllocator::UpdateStats()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191691)

<a id="sym-1214077"></a>

## FCachedOSVeryLargePageAllocator::GetCachedFreeTotal

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 59 · function

```
uint64 FCachedOSVeryLargePageAllocator::GetCachedFreeTotal() const
```

AST · строки 59–62

```
61 Возвращает CachedFree + CachedOSPageAllocator.GetCachedFreeTotal()
```

<a id="sym-1214078"></a>

## FCachedOSVeryLargePageAllocator::GetCachedImmediatelyFreeable

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 64 · function

```
uint64 FCachedOSVeryLargePageAllocator::GetCachedImmediatelyFreeable() const
```

AST · строки 64–67

```
66 Возвращает ImmediatelyFreeable + CachedOSPageAllocator.GetCachedImmediatelyFreeable()
```

<a id="sym-1214079"></a>

## FCachedOSVeryLargePageAllocator::IsSmallBlockAllocation

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 69 · function

```
bool FCachedOSVeryLargePageAllocator::IsSmallBlockAllocation(const void * Ptr) const
```

AST · строки 69–76

```
71 Если (((uintptr_t)Ptr - AddressSpaceReserved) < AddressSpaceToReserveForSmallPool)
73   Возвращает true
75 Возвращает false
```

<a id="sym-1214080"></a>

## FCachedOSVeryLargePageAllocator::FLargePage::Init

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 87 · function

```
void FCachedOSVeryLargePageAllocator::FLargePage::Init(void * InBaseAddress)
```

AST · строки 87–97

```
89 Записывает в BaseAddress значение (uintptr_t)InBaseAddress
90 Записывает в NumberOfFreeSubPages значение NumberOfSubPagesPerLargePage
91 Объявляет — uintptr_t Ptr = BaseAddress;
92 Цикл — for (int i = 0; i < NumberOfFreeSubPages; i++)
94   Записывает в FreeSubPages[i] значение Ptr
95   Обновляет Ptr операцией += с SizeOfSubPage
```

<a id="sym-1214081"></a>

## FCachedOSVeryLargePageAllocator::FLargePage::Free

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 99 · function

```
void FCachedOSVeryLargePageAllocator::FLargePage::Free(void * Ptr)
```

AST · строки 99–102

```
101 Записывает в FreeSubPages[NumberOfFreeSubPages++] значение (uintptr_t)Ptr
```

<a id="sym-1214082"></a>

## FCachedOSVeryLargePageAllocator::FLargePage::Allocate

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 104 · function

```
void * FCachedOSVeryLargePageAllocator::FLargePage::Allocate()
```

AST · строки 104–112

```
106 Объявляет — void* ret = nullptr;
107 Если (NumberOfFreeSubPages)
109   Записывает в ret значение (void*)FreeSubPages[--NumberOfFreeSubPages]
111 Возвращает ret
```

<a id="sym-1214083"></a>

## FCachedOSVeryLargePageAllocator::Init

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 115 · prototype

```
void FCachedOSVeryLargePageAllocator::Init()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191683)

<a id="sym-1214084"></a>

## FCachedOSVeryLargePageAllocator::ShrinkEmptyBackStore

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 116 · prototype

```
void FCachedOSVeryLargePageAllocator::ShrinkEmptyBackStore(int32 NewEmptyBackStoreSize,FMemory::AllocationHints AllocationHint)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191689)

<a id="sym-1214085"></a>

## FCachedOSVeryLargePageAllocator::GetOrAllocLargePage

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 117 · prototype

```
FLargePage * FCachedOSVeryLargePageAllocator::GetOrAllocLargePage(uint32 AllocationHint,UE::FPlatformRecursiveMutex * Mutex)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191686)

<a id="sym-1214086"></a>

## FCachedOSVeryLargePageAllocator::AllocNewLargePage

Source/Runtime/Core/Public/HAL/Allocators/CachedOSVeryLargePageAllocator.h, строка 118 · prototype

```
FLargePage * FCachedOSVeryLargePageAllocator::AllocNewLargePage(uint32 AllocationHint,UE::FPlatformRecursiveMutex * Mutex,bool & bOutCommitFailure)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191687)

<a id="sym-1214087"></a>

## FPooledVirtualMemoryAllocator::FPooledVirtualMemoryAllocator

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 62 · prototype

```
FPooledVirtualMemoryAllocator::FPooledVirtualMemoryAllocator()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191692)

<a id="sym-1214088"></a>

## FPooledVirtualMemoryAllocator::Allocate

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 64 · prototype

```
void * FPooledVirtualMemoryAllocator::Allocate(SIZE_T Size,uint32 AllocationHint=0,UE::FPlatformRecursiveMutex * Mutex=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191693)

<a id="sym-1214089"></a>

## FPooledVirtualMemoryAllocator::Free

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 65 · prototype

```
void FPooledVirtualMemoryAllocator::Free(void * Ptr,SIZE_T Size,UE::FPlatformRecursiveMutex * Mutex=nullptr,bool ThreadIsTimeCritical=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191694)

<a id="sym-1214090"></a>

## FPooledVirtualMemoryAllocator::FreeAll

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 66 · prototype

```
void FPooledVirtualMemoryAllocator::FreeAll(UE::FPlatformRecursiveMutex * Mutex=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191698)

<a id="sym-1214091"></a>

## FPooledVirtualMemoryAllocator::GetCachedFreeTotal

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 79 · prototype

```
uint64 FPooledVirtualMemoryAllocator::GetCachedFreeTotal() const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191699)

Комментарий исходника

```
Returns free memory in the pools
```

<a id="sym-1214092"></a>

## FPooledVirtualMemoryAllocator::GetCachedImmediatelyFreeable

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 80 · function

```
uint64 FPooledVirtualMemoryAllocator::GetCachedImmediatelyFreeable() const
```

Возвращает результат GetCachedFreeTotal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает GetCachedFreeTotal()
```

<a id="sym-1214093"></a>

## FPooledVirtualMemoryAllocator::Refresh

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 86 · function

```
void FPooledVirtualMemoryAllocator::Refresh()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1214094"></a>

## FPooledVirtualMemoryAllocator::UpdateStats

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 89 · function

```
void FPooledVirtualMemoryAllocator::UpdateStats()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1214095"></a>

## FPooledVirtualMemoryAllocator::DumpAllocatorStats

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 91 · prototype

```
void FPooledVirtualMemoryAllocator::DumpAllocatorStats(class FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191700)

<a id="sym-1214096"></a>

## FPooledVirtualMemoryAllocator::GetAllocationSizeClass

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 114 · function

```
UE_FORCEINLINE_HINT int32 FPooledVirtualMemoryAllocator::GetAllocationSizeClass(SIZE_T Size)
```

AST · строки 114–117

```
116 Возвращает static_cast<int32>(Size >> 16) + ((Size & 0xFFFF) ? 1 : 0) - 1
```

<a id="sym-1214097"></a>

## FPooledVirtualMemoryAllocator::CalculateAllocationSizeFromClass

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 122 · function

```
UE_FORCEINLINE_HINT SIZE_T FPooledVirtualMemoryAllocator::CalculateAllocationSizeFromClass(int32 Class)
```

AST · строки 122–125

```
124 Возвращает (static_cast<SIZE_T>(Class) + 1) * 65536
```

<a id="sym-1214098"></a>

## FPooledVirtualMemoryAllocator::DecideOnTheNextPoolSize

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 147 · prototype

```
void FPooledVirtualMemoryAllocator::DecideOnTheNextPoolSize(int32 SizeClass,bool bGrowing)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191695)

Комментарий исходника

```
Increases the number of pooled allocations next time we need a pool

@param bGrowing - if true, we are allocating it, if false, we have just deleted a pool of this size
```

<a id="sym-1214099"></a>

## FPooledVirtualMemoryAllocator::CreatePool

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 150 · prototype

```
FPoolDescriptorBase * FPooledVirtualMemoryAllocator::CreatePool(SIZE_T AllocationSize,int32 NumPooledAllocations)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191696)

Комментарий исходника

```
Allocates a new pool
```

<a id="sym-1214100"></a>

## FPooledVirtualMemoryAllocator::DestroyPool

Source/Runtime/Core/Public/HAL/Allocators/PooledVirtualMemoryAllocator.h, строка 153 · prototype

```
void FPooledVirtualMemoryAllocator::DestroyPool(FPoolDescriptorBase * Pool)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191697)

Комментарий исходника

```
Destroys a pool
```

<a id="sym-1214101"></a>

## UE::FPlatformRWLock::TryWriteLock

Source/Runtime/Core/Public/HAL/CriticalSection.h, строка 16 · function

```
UE_REWRITE bool UE::FPlatformRWLock::TryWriteLock()
```

Возвращает результат Mutex.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает Mutex.TryLock()
```

<a id="sym-1214102"></a>

## UE::FPlatformRWLock::WriteLock

Source/Runtime/Core/Public/HAL/CriticalSection.h, строка 21 · function

```
UE_REWRITE void UE::FPlatformRWLock::WriteLock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Mutex.Lock()
```

<a id="sym-1214103"></a>

## UE::FPlatformRWLock::WriteUnlock

Source/Runtime/Core/Public/HAL/CriticalSection.h, строка 26 · function

```
UE_REWRITE void UE::FPlatformRWLock::WriteUnlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Mutex.Unlock()
```

<a id="sym-1214104"></a>

## UE::FPlatformRWLock::TryReadLock

Source/Runtime/Core/Public/HAL/CriticalSection.h, строка 31 · function

```
UE_REWRITE bool UE::FPlatformRWLock::TryReadLock()
```

Возвращает результат Mutex.TryLockShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Mutex.TryLockShared()
```

<a id="sym-1214105"></a>

## UE::FPlatformRWLock::ReadLock

Source/Runtime/Core/Public/HAL/CriticalSection.h, строка 36 · function

```
UE_REWRITE void UE::FPlatformRWLock::ReadLock()
```

Передаёт управление Mutex.LockShared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Mutex.LockShared()
```

<a id="sym-1214106"></a>

## UE::FPlatformRWLock::ReadUnlock

Source/Runtime/Core/Public/HAL/CriticalSection.h, строка 41 · function

```
UE_REWRITE void UE::FPlatformRWLock::ReadUnlock()
```

Передаёт управление Mutex.UnlockShared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Mutex.UnlockShared()
```

<a id="sym-1214107"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 16 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(DiskIO)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1214108"></a>

## FDiskUtilizationTracker::UtilizationStats::UtilizationStats

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 26 · function

```
FDiskUtilizationTracker::UtilizationStats::UtilizationStats()
```

AST · строки 26–33

```
26 Инициализирует — : TotalReads(0), TotalSeeks(0), TotalBytesRead(0), TotalSeekDistance(0), TotalIOTime(0.0), TotalIdleTime(0.0)
33 Пустое тело функции.
```

<a id="sym-1214109"></a>

## FDiskUtilizationTracker::UtilizationStats::GetOverallThroughputBS

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 35 · function

```
double FDiskUtilizationTracker::UtilizationStats::GetOverallThroughputBS() const
```

AST · строки 35–38

```
37 Возвращает (TotalIOTime + TotalIdleTime) > 0.0 ? double(TotalBytesRead) / (TotalIOTime + TotalIdleTime) : 0.0
```

<a id="sym-1214110"></a>

## FDiskUtilizationTracker::UtilizationStats::GetOverallThroughputMBS

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 40 · function

```
double FDiskUtilizationTracker::UtilizationStats::GetOverallThroughputMBS() const
```

AST · строки 40–43

```
42 Возвращает GetOverallThroughputBS() / (1024.0 * 1024.0)
```

<a id="sym-1214111"></a>

## FDiskUtilizationTracker::UtilizationStats::GetReadThrougputBS

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 45 · function

```
double FDiskUtilizationTracker::UtilizationStats::GetReadThrougputBS() const
```

AST · строки 45–48

```
47 Возвращает TotalIOTime > 0.0 ? double(TotalBytesRead) / TotalIOTime : 0.0
```

<a id="sym-1214112"></a>

## FDiskUtilizationTracker::UtilizationStats::GetReadThrougputMBS

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 50 · function

```
double FDiskUtilizationTracker::UtilizationStats::GetReadThrougputMBS() const
```

AST · строки 50–53

```
52 Возвращает GetReadThrougputBS() / (1024.0 * 1024.0)
```

<a id="sym-1214113"></a>

## FDiskUtilizationTracker::UtilizationStats::GetTotalIdleTimeInSeconds

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 55 · function

```
double FDiskUtilizationTracker::UtilizationStats::GetTotalIdleTimeInSeconds() const
```

AST · строки 55–58

```
57 Возвращает TotalIdleTime
```

<a id="sym-1214114"></a>

## FDiskUtilizationTracker::UtilizationStats::GetTotalIOTimeInSeconds

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 60 · function

```
double FDiskUtilizationTracker::UtilizationStats::GetTotalIOTimeInSeconds() const
```

AST · строки 60–63

```
62 Возвращает TotalIOTime
```

<a id="sym-1214115"></a>

## FDiskUtilizationTracker::UtilizationStats::GetPercentTimeIdle

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 65 · function

```
double FDiskUtilizationTracker::UtilizationStats::GetPercentTimeIdle() const
```

AST · строки 65–70

```
67 Объявляет — double TotalTime = TotalIOTime + TotalIdleTime;
69 Возвращает TotalTime > 0.0 ? (100.0f * TotalIdleTime) / TotalTime : 0.0
```

<a id="sym-1214116"></a>

## FDiskUtilizationTracker::UtilizationStats::Reset

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 72 · function

```
void FDiskUtilizationTracker::UtilizationStats::Reset()
```

AST · строки 72–80

```
74 Записывает в TotalReads значение 0
75 Записывает в TotalSeeks значение 0
76 Записывает в TotalBytesRead значение 0
77 Записывает в TotalSeekDistance значение 0
78 Записывает в TotalIOTime значение 0.0
79 Записывает в TotalIdleTime значение 0.0
```

<a id="sym-1214117"></a>

## FDiskUtilizationTracker::UtilizationStats::Dump

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 82 · prototype

```
void FDiskUtilizationTracker::UtilizationStats::Dump() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192193)

<a id="sym-1214118"></a>

## FDiskUtilizationTracker::FDiskUtilizationTracker

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 107 · function

```
FDiskUtilizationTracker::FDiskUtilizationTracker()
```

AST · строки 107–113

```
107 Инициализирует — : IdleStartCycle(0), ReadStartCycle(0), InFlightBytes(0), InFlightReads(0)
112 Пустое тело функции.
```

<a id="sym-1214119"></a>

## FDiskUtilizationTracker::StartRead

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 115 · prototype

```
void FDiskUtilizationTracker::StartRead(uint64 InReadBytes,uint64 InSeekDistance=0)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192195)

<a id="sym-1214120"></a>

## FDiskUtilizationTracker::FinishRead

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 116 · prototype

```
void FDiskUtilizationTracker::FinishRead()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192196)

<a id="sym-1214121"></a>

## FDiskUtilizationTracker::GetOutstandingRequests

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 118 · function

```
uint32 FDiskUtilizationTracker::GetOutstandingRequests() const
```

AST · строки 118–121

```
120 Возвращает InFlightReads
```

<a id="sym-1214122"></a>

## FDiskUtilizationTracker::GetLongTermStats

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 123 · function

```
const struct UtilizationStats & FDiskUtilizationTracker::GetLongTermStats() const
```

Границы Ctags · строки 123–126

```
125 Возвращает LongTermStats
```

<a id="sym-1214123"></a>

## FDiskUtilizationTracker::GetShortTermStats

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 128 · function

```
const struct UtilizationStats & FDiskUtilizationTracker::GetShortTermStats() const
```

Границы Ctags · строки 128–131

```
130 Возвращает ShortTermStats
```

<a id="sym-1214124"></a>

## FDiskUtilizationTracker::ResetShortTermStats

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 133 · function

```
void FDiskUtilizationTracker::ResetShortTermStats()
```

Выполняет присваивание bResetShortTermStats из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в bResetShortTermStats значение true
```

<a id="sym-1214125"></a>

## FDiskUtilizationTracker::GetThrottleRateMBS

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 139 · prototype

```
float FDiskUtilizationTracker::GetThrottleRateMBS()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192194)

<a id="sym-1214126"></a>

## FDiskUtilizationTracker::MaybePrint

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 142 · prototype

```
void FDiskUtilizationTracker::MaybePrint()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192197)

<a id="sym-1214127"></a>

## FScopedDiskUtilizationTracker::FScopedDiskUtilizationTracker

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 149 · function

```
FScopedDiskUtilizationTracker::FScopedDiskUtilizationTracker(uint64 InReadBytes,uint64 InSeekDistance)
```

Передаёт управление GDiskUtilizationTracker.StartRead с аргументами InReadBytes, InSeekDistance. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает GDiskUtilizationTracker.StartRead(InReadBytes, InSeekDistance)
```

<a id="sym-1214128"></a>

## FScopedDiskUtilizationTracker::~FScopedDiskUtilizationTracker

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 154 · function

```
FScopedDiskUtilizationTracker::~FScopedDiskUtilizationTracker()
```

Передаёт управление GDiskUtilizationTracker.FinishRead без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает GDiskUtilizationTracker.FinishRead()
```

<a id="sym-1214129"></a>

## FScopedDiskUtilizationTracker::FScopedDiskUtilizationTracker

Source/Runtime/Core/Public/HAL/DiskUtilizationTracker.h, строка 164 · function

```
FScopedDiskUtilizationTracker::FScopedDiskUtilizationTracker(uint64 Size,uint64 SeekDistance)
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-1214130"></a>

## FEvent::Create

Source/Runtime/Core/Public/HAL/Event.h, строка 37 · prototype

```
bool FEvent::Create(bool bIsManualReset=false)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214131"></a>

## FEvent::IsManualReset

Source/Runtime/Core/Public/HAL/Event.h, строка 45 · prototype

```
bool FEvent::IsManualReset()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214132"></a>

## FEvent::Trigger

Source/Runtime/Core/Public/HAL/Event.h, строка 52 · prototype

```
void FEvent::Trigger()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214133"></a>

## FEvent::Reset

Source/Runtime/Core/Public/HAL/Event.h, строка 59 · prototype

```
void FEvent::Reset()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214134"></a>

## FEvent::Wait

Source/Runtime/Core/Public/HAL/Event.h, строка 70 · prototype

```
bool FEvent::Wait(uint32 WaitTime,const bool bIgnoreThreadIdleStats=false)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214135"></a>

## FEvent::Wait

Source/Runtime/Core/Public/HAL/Event.h, строка 77 · function

```
bool FEvent::Wait()
```

Возвращает результат Wait с аргументами MAX_uint32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Wait(MAX_uint32)
```

<a id="sym-1214136"></a>

## FEvent::Wait

Source/Runtime/Core/Public/HAL/Event.h, строка 89 · function

```
bool FEvent::Wait(const FTimespan & WaitTime,const bool bIgnoreThreadIdleStats=false)
```

AST · строки 89–93

```
91 Вызывает check(WaitTime.GetTicks() >= 0)
92 Возвращает Wait((uint32)FMath::Clamp<int64>(WaitTime.GetTicks() / ETimespan::TicksPerMillisecond, 0, MAX_uint32), bIgnoreThreadIdleStats)
```

<a id="sym-1214137"></a>

## FEvent::FEvent

Source/Runtime/Core/Public/HAL/Event.h, строка 96 · function

```
FEvent::FEvent()
```

AST · строки 96–99

```
97 Инициализирует — : EventId( 0 ) , EventStartCycles( 0 )
99 Пустое тело функции.
```

<a id="sym-1214138"></a>

## FEvent::~FEvent

Source/Runtime/Core/Public/HAL/Event.h, строка 102 · prototype

```
FEvent::~FEvent()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1214139"></a>

## FEvent::AdvanceStats

Source/Runtime/Core/Public/HAL/Event.h, строка 107 · prototype

```
void FEvent::AdvanceStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193837)

Комментарий исходника

```
Advances stats associated with this event. Used to monitor wait->trigger history.
```

<a id="sym-1214140"></a>

## FEvent::WaitForStats

Source/Runtime/Core/Public/HAL/Event.h, строка 111 · prototype

```
void FEvent::WaitForStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193838)

Комментарий исходника

```
Sends to the stats a special messages which encodes a wait for the event.
```

<a id="sym-1214141"></a>

## FEvent::TriggerForStats

Source/Runtime/Core/Public/HAL/Event.h, строка 114 · prototype

```
void FEvent::TriggerForStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193839)

Комментарий исходника

```
Send to the stats a special message which encodes a trigger for the event.
```

<a id="sym-1214142"></a>

## FEvent::ResetForStats

Source/Runtime/Core/Public/HAL/Event.h, строка 117 · prototype

```
void FEvent::ResetForStats()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193840)

Комментарий исходника

```
Resets start cycles to 0.
```

<a id="sym-1214143"></a>

## FEventRef::FEventRef

Source/Runtime/Core/Public/HAL/Event.h, строка 139 · prototype

```
FEventRef::FEventRef(EEventMode Mode=EEventMode::AutoReset)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193844)

<a id="sym-1214144"></a>

## FEventRef::~FEventRef

Source/Runtime/Core/Public/HAL/Event.h, строка 141 · prototype

```
FEventRef::~FEventRef()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193845)

<a id="sym-1214145"></a>

## FEventRef::FEventRef

Source/Runtime/Core/Public/HAL/Event.h, строка 143 · prototype

```
FEventRef::FEventRef(const FEventRef &)
```

Явное объявление · строки 143–143

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1214146"></a>

## FEventRef::operator =

Source/Runtime/Core/Public/HAL/Event.h, строка 144 · prototype

```
FEventRef & FEventRef::operator =(const FEventRef &)
```

Явное объявление · строки 144–144

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1214147"></a>

## FEventRef::FEventRef

Source/Runtime/Core/Public/HAL/Event.h, строка 145 · prototype

```
FEventRef::FEventRef(FEventRef && Other)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1214148"></a>

## FEventRef::operator =

Source/Runtime/Core/Public/HAL/Event.h, строка 146 · prototype

```
FEventRef & FEventRef::operator =(FEventRef && Other)
```

Явное объявление · строки 146–146

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1214149"></a>

## FEventRef::operator ->

Source/Runtime/Core/Public/HAL/Event.h, строка 148 · function

```
FEvent * FEventRef::operator ->() const
```

AST · строки 148–151

```
150 Возвращает Event
```

<a id="sym-1214150"></a>

## FEventRef::Get

Source/Runtime/Core/Public/HAL/Event.h, строка 153 · function

```
FEvent * FEventRef::Get()
```

AST · строки 153–156

```
155 Возвращает Event
```

<a id="sym-1214151"></a>

## FSharedEventRef::FSharedEventRef

Source/Runtime/Core/Public/HAL/Event.h, строка 168 · prototype

```
FSharedEventRef::FSharedEventRef(EEventMode Mode=EEventMode::AutoReset)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193847)

<a id="sym-1214152"></a>

## FSharedEventRef::operator ->

Source/Runtime/Core/Public/HAL/Event.h, строка 170 · function

```
FEvent * FSharedEventRef::operator ->() const
```

Возвращает результат Ptr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Ptr.Get()
```

<a id="sym-1214153"></a>

## FSharedEventRef::FSharedEventRef

Source/Runtime/Core/Public/HAL/Event.h, строка 179 · function

```
FSharedEventRef::FSharedEventRef(FIntrusiveUnsetOptionalState Tag)
```

AST · строки 179–181

```
180 Инициализирует — : Ptr(Tag)
181 Пустое тело функции.
```

<a id="sym-1214154"></a>

## FSharedEventRef::operator ==

Source/Runtime/Core/Public/HAL/Event.h, строка 182 · function

```
bool FSharedEventRef::operator ==(FIntrusiveUnsetOptionalState Tag) const
```

Результат определяет оператор == для левого операнда Ptr и правого операнда Tag.

AST · строки 182–185

```
184 Возвращает Ptr == Tag
```

<a id="sym-1214155"></a>

## ReportCrash

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 25 · prototype

```
int32 ReportCrash(Windows::LPEXCEPTION_POINTERS ExceptionInfo)
```

Употребления имени в той же области · [строка 1810](symbols-1205.md#sym-1204808)

Комментарий исходника

```
#CrashReport: 2014-10-09 These methods are specific to windows, remove from here.
```

<a id="sym-1214156"></a>

## ReportAssert

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 26 · prototype

```
void ReportAssert(const TCHAR * ErrorMessage,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214157"></a>

## ReportGPUCrash

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 27 · prototype

```
void ReportGPUCrash(const TCHAR * ErrorMessage,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214158"></a>

## ReportEnsure

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 28 · prototype

```
void ReportEnsure(const TCHAR * ErrorMessage,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1193.md#sym-1192198)

<a id="sym-1214159"></a>

## ReportStall

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 29 · prototype

```
void ReportStall(const TCHAR * ErrorMessage,uint32 HitchThreadId)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204645)

<a id="sym-1214160"></a>

## ReportHang

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 30 · prototype

```
void ReportHang(const TCHAR *,const uint64 * StackFrames,int32 NumStackFrames,uint32 HungThreadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214161"></a>

## ReportCrash

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 35 · prototype

```
int32 ReportCrash(ucontext_t * Context,int32 Signal,struct __siginfo * Info)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1810](symbols-1205.md#sym-1204808)

<a id="sym-1214162"></a>

## ReportAssert

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 36 · prototype

```
void ReportAssert(const TCHAR * ErrorMessage,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214163"></a>

## ReportGPUCrash

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 37 · prototype

```
void ReportGPUCrash(const TCHAR * ErrorMessage,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214164"></a>

## ReportEnsure

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 38 · prototype

```
void ReportEnsure(const TCHAR * ErrorMessage,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1193.md#sym-1192198)

<a id="sym-1214165"></a>

## ReportHang

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 39 · prototype

```
void ReportHang(const TCHAR *,const uint64 * StackFrames,int32 NumStackFrames,uint32 HungThreadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214166"></a>

## ReportAssert

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 41 · prototype

```
void ReportAssert(const TCHAR * ErrorMessage,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214167"></a>

## ReportGPUCrash

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 42 · prototype

```
void ReportGPUCrash(const TCHAR * ErrorMessage,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214168"></a>

## ReportEnsure

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 43 · prototype

```
void ReportEnsure(const TCHAR * ErrorMessage,void * ProgramCounter)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1193.md#sym-1192198)

<a id="sym-1214169"></a>

## ReportStall

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 44 · prototype

```
void ReportStall(const TCHAR * ErrorMessage,uint32 ThreadId)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204645)

<a id="sym-1214170"></a>

## ReportHang

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 45 · prototype

```
void ReportHang(const TCHAR *,const uint64 * StackFrames,int32 NumStackFrames,uint32 HungThreadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214171"></a>

## ReportInteractiveEnsure

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 49 · prototype

```
void ReportInteractiveEnsure(const TCHAR * InMessage)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192198)

<a id="sym-1214172"></a>

## IsInteractiveEnsureMode

Source/Runtime/Core/Public/HAL/ExceptionHandling.h, строка 50 · prototype

```
bool IsInteractiveEnsureMode()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192199)

<a id="sym-1214173"></a>

## FMemory_FreeInline

Source/Runtime/Core/Public/HAL/FMemory.inl, строка 13 · prototype

```
void FMemory_FreeInline(void * Original)
```

[Разбор связанной реализации](symbols-1215.md#sym-1214177)

<a id="sym-1214174"></a>

## FMemory_GetAllocSizeInline

Source/Runtime/Core/Public/HAL/FMemory.inl, строка 14 · prototype

```
SIZE_T FMemory_GetAllocSizeInline(void * Original)
```

[Разбор связанной реализации](symbols-1215.md#sym-1214178)

<a id="sym-1214175"></a>

## FMemory_MallocInline

Source/Runtime/Core/Public/HAL/FMemory.inl, строка 16 · function

```
void * FMemory_MallocInline(SIZE_T Count,uint32 Alignment)
```

AST с фрагментами · строки 16–53

```
24 Объявляет — void* Ptr = nullptr;
26 Операция — UE_AUTORTFM_OPEN_NO_VALIDATION { if (UNLIKELY(!FMEMORY_INLINE_GMalloc)) { Ptr = FMemory::MallocExternal(Count, Alignment); } else { DoGamethreadHook(0); FScopedMallocTimer Timer(0); Ptr = FMEMORY_INLINE_GMalloc->Malloc(Count, Alignment); } // optional tracking of every allocation LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Ptr, Count, ELLMTag::Untagged, ELLMAllocType::FMalloc)); }
45 Вложенное определение — UE_AUTORTFM_ONABORT(Ptr)
50 Операция — ;
52 Возвращает AutoRTFM::DidAllocate(Ptr, Count)
```

<a id="sym-1214176"></a>

## FMemory_ReallocInline

Source/Runtime/Core/Public/HAL/FMemory.inl, строка 55 · function

```
void * FMemory_ReallocInline(void * Original,SIZE_T Count,uint32 Alignment)
```

AST с фрагментами · строки 55–136

```
57 Если (AutoRTFM::IsClosed())
74   Объявляет — void* Ptr = nullptr;
80   Если (Count > 0)
82     Записывает в Ptr значение FMemory::Malloc(Count, Alignment)
84     Если (!Ptr)
86       Возвращает nullptr
90   Если (Original)
92     Если (Ptr)
94       Объявляет — SIZE_T OriginalCount = FMemory::GetAllocSize(Original);
95       Объявляет — SIZE_T CopyCount = FGenericPlatformMath::Min(Count, OriginalCount);
97       Вызывает FMemory::Memcpy(Ptr, Original, CopyCount)
100     Вызывает FMemory::Free(Original)
103   Возвращает Ptr
108 Вызывает LLM_REALLOC_SCOPE(Original)
109 Вызывает LLM_IF_ENABLED(if (Original != nullptr) FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, Original, ELLMAllocType::FMalloc))
111 Объявляет — void* Ptr;
112 Если (UNLIKELY(!FMEMORY_INLINE_GMalloc))
114   Записывает в Ptr значение FMemory::ReallocExternal(Original, Count, Alignment)
116 Иначе
118   Вызывает DoGamethreadHook(1)
119   Объявляет — FScopedMallocTimer Timer(1);
120   Записывает в Ptr значение FMEMORY_INLINE_GMalloc->Realloc(Original, Count, Alignment)
123 Если (Ptr != Original)
127   Вызывает AutoRTFM::DidFree(Original)
133 Вызывает LLM_IF_ENABLED(if (Ptr != nullptr) FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Ptr, Count, ELLMTag::Untagged, ELLMAllocType::FMalloc))
135 Возвращает Ptr
```

<a id="sym-1214177"></a>

## FMemory_FreeInline

Source/Runtime/Core/Public/HAL/FMemory.inl, строка 138 · function

```
void FMemory_FreeInline(void * Original)
```

AST с фрагментами · строки 138–165

```
140 Если (!Original)
142   Объявляет — FScopedMallocTimer Timer(3);
143   Завершает вызов без значения
149 Вызывает UE_AUTORTFM_ONCOMMIT(=)
152 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, Original, ELLMAllocType::FMalloc))
154 Если (UNLIKELY(!FMEMORY_INLINE_GMalloc))
156   Вызывает FMemory::FreeExternal(Original)
157   Завершает вызов без значения
159 Вызывает DoGamethreadHook(2)
160 Объявляет — FScopedMallocTimer Timer(2);
161 Вызывает FMEMORY_INLINE_GMalloc->Free(Original)
163 Вызывает AutoRTFM::DidFree(Original)
164 Операция — ;
```

<a id="sym-1214178"></a>

## FMemory_GetAllocSizeInline

Source/Runtime/Core/Public/HAL/FMemory.inl, строка 167 · function

```
SIZE_T FMemory_GetAllocSizeInline(void * Original)
```

AST с фрагментами · строки 167–196

```
169 Объявляет — const bool bWasClosed = AutoRTFM::IsClosed();
171 Объявляет — SIZE_T Result;
173 Операция — UE_AUTORTFM_OPEN_NO_VALIDATION { if (UNLIKELY(!FMEMORY_INLINE_GMalloc)) { Result = FMemory::GetAllocSizeExternal(Original); } else { SIZE_T Size = 0; const bool bGotSize = FMEMORY_INLINE_GMalloc->GetAllocationSize(Original, Size); Result = bGotSize ? Size : 0; // This folds away at compile time so that the check is only ever performed inside transactional // code paths. The check is to ensure that the allocator used will return the correct allocation // size, which is a cornerstone requirement for AutoRTFM to function. if (bWasClosed) { checkf(bGotSize, TEXT("For AutoRTFM to function it must be able to get the size of an allocation")); } } }
195 Возвращает Result
```

<a id="sym-1214179"></a>

## FMemory_MallocZeroedInline

Source/Runtime/Core/Public/HAL/FMemory.inl, строка 198 · function

```
void * FMemory_MallocZeroedInline(SIZE_T Count,uint32 Alignment)
```

AST с фрагментами · строки 198–235

```
200 Объявляет — void* Ptr = nullptr;
208 Операция — UE_AUTORTFM_OPEN_NO_VALIDATION { if (UNLIKELY(!FMEMORY_INLINE_GMalloc)) { Ptr = FMemory::MallocZeroedExternal(Count, Alignment); } else { DoGamethreadHook(0); FScopedMallocTimer Timer(0); Ptr = FMEMORY_INLINE_GMalloc->MallocZeroed(Count, Alignment); } // optional tracking of every allocation LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, Ptr, Count, ELLMTag::Untagged, ELLMAllocType::FMalloc)); }
227 Вложенное определение — UE_AUTORTFM_ONABORT(Ptr)
232 Операция — ;
234 Возвращает AutoRTFM::DidAllocate(Ptr, Count)
```

<a id="sym-1214180"></a>

## FMemory_QuantizeSizeInline

Source/Runtime/Core/Public/HAL/FMemory.inl, строка 237 · function

```
SIZE_T FMemory_QuantizeSizeInline(SIZE_T Count,uint32 Alignment)
```

AST с фрагментами · строки 237–254

```
239 Объявляет — SIZE_T Result;
241 Операция — UE_AUTORTFM_OPEN_NO_VALIDATION { if (UNLIKELY(!FMEMORY_INLINE_GMalloc)) { Result = Count; } else { Result = FMEMORY_INLINE_GMalloc->QuantizeSize(Count, Alignment); } }
253 Возвращает Result
```

<a id="sym-1214181"></a>

## FFeedbackContextAnsi::LocalPrint

Source/Runtime/Core/Public/HAL/FeedbackContextAnsi.h, строка 21 · prototype

```
void FFeedbackContextAnsi::LocalPrint(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192200)

<a id="sym-1214182"></a>

## FFeedbackContextAnsi::Serialize

Source/Runtime/Core/Public/HAL/FeedbackContextAnsi.h, строка 23 · prototype

```
void FFeedbackContextAnsi::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192202)

<a id="sym-1214183"></a>

## FFeedbackContextAnsi::Serialize

Source/Runtime/Core/Public/HAL/FeedbackContextAnsi.h, строка 24 · prototype

```
void FFeedbackContextAnsi::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const FName & Category,double Time)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192203)

<a id="sym-1214184"></a>

## FFeedbackContextAnsi::SerializeRecord

Source/Runtime/Core/Public/HAL/FeedbackContextAnsi.h, строка 25 · prototype

```
void FFeedbackContextAnsi::SerializeRecord(const UE::FLogRecord & Record)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192204)

<a id="sym-1214185"></a>

## FFeedbackContextAnsi::YesNof

Source/Runtime/Core/Public/HAL/FeedbackContextAnsi.h, строка 27 · prototype

```
bool FFeedbackContextAnsi::YesNof(const FText & Question)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192205)

<a id="sym-1214186"></a>

## FFeedbackContextAnsi::GetContext

Source/Runtime/Core/Public/HAL/FeedbackContextAnsi.h, строка 29 · function

```
FContextSupplier * FFeedbackContextAnsi::GetContext() const
```

AST · строки 29–29

```
29 Возвращает Context
```

<a id="sym-1214187"></a>

## FFeedbackContextAnsi::SetContext

Source/Runtime/Core/Public/HAL/FeedbackContextAnsi.h, строка 30 · function

```
void FFeedbackContextAnsi::SetContext(FContextSupplier * InContext)
```

Выполняет присваивание Context из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в Context значение InContext
```

<a id="sym-1214188"></a>

## FFeedbackContextAnsi::IsUsingLocalPrint

Source/Runtime/Core/Public/HAL/FeedbackContextAnsi.h, строка 33 · prototype

```
bool FFeedbackContextAnsi::IsUsingLocalPrint() const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192201)

<a id="sym-1214189"></a>

## FCopyProgress::Poll

Source/Runtime/Core/Public/HAL/FileManager.h, строка 45 · prototype

```
bool FCopyProgress::Poll(float Fraction)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214190"></a>

## IFileManager::IFileManager

Source/Runtime/Core/Public/HAL/FileManager.h, строка 61 · function

```
IFileManager::IFileManager()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1214191"></a>

## IFileManager::Get

Source/Runtime/Core/Public/HAL/FileManager.h, строка 66 · prototype

```
IFileManager & IFileManager::Get()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192276)

Комментарий исходника

```
Singleton access, platform specific, also calls PreInit() *
```

<a id="sym-1214192"></a>

## IFileManager::ProcessCommandLineOptions

Source/Runtime/Core/Public/HAL/FileManager.h, строка 69 · prototype

```
void IFileManager::ProcessCommandLineOptions()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214193"></a>

## IFileManager::SetSandboxEnabled

Source/Runtime/Core/Public/HAL/FileManager.h, строка 72 · prototype

```
void IFileManager::SetSandboxEnabled(bool bInEnabled)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214194"></a>

## IFileManager::IsSandboxEnabled

Source/Runtime/Core/Public/HAL/FileManager.h, строка 74 · prototype

```
bool IFileManager::IsSandboxEnabled() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214195"></a>

## IFileManager::CreateFileReader

Source/Runtime/Core/Public/HAL/FileManager.h, строка 85 · prototype

```
FArchive * IFileManager::CreateFileReader(const TCHAR * Filename,uint32 ReadFlags=0)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214196"></a>

## IFileManager::CreateFileWriter

Source/Runtime/Core/Public/HAL/FileManager.h, строка 96 · prototype

```
FArchive * IFileManager::CreateFileWriter(const TCHAR * Filename,uint32 WriteFlags=0)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214197"></a>

## IFileManager::CreateDebugFileWriter

Source/Runtime/Core/Public/HAL/FileManager.h, строка 100 · prototype

```
FArchive * IFileManager::CreateDebugFileWriter(const TCHAR * Filename,uint32 WriteFlags=0)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214198"></a>

## IFileManager::IsReadOnly

Source/Runtime/Core/Public/HAL/FileManager.h, строка 104 · prototype

```
bool IFileManager::IsReadOnly(const TCHAR * Filename)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214199"></a>

## IFileManager::Delete

Source/Runtime/Core/Public/HAL/FileManager.h, строка 107 · prototype

```
bool IFileManager::Delete(const TCHAR * Filename,bool RequireExists=0,bool EvenReadOnly=0,bool Quiet=0)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214200"></a>

## IFileManager::Copy

Source/Runtime/Core/Public/HAL/FileManager.h, строка 110 · prototype

```
uint32 IFileManager::Copy(const TCHAR * Dest,const TCHAR * Src,bool Replace=1,bool EvenIfReadOnly=0,bool Attributes=0,FCopyProgress * Progress=nullptr,EFileRead ReadFlags=FILEREAD_None,EFileWrite WriteFlags=FILEWRITE_None)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214201"></a>

## IFileManager::Move

Source/Runtime/Core/Public/HAL/FileManager.h, строка 113 · prototype

```
bool IFileManager::Move(const TCHAR * Dest,const TCHAR * Src,bool Replace=1,bool EvenIfReadOnly=0,bool Attributes=0,bool bDoNotRetryOrError=0)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214202"></a>

## IFileManager::FileExists

Source/Runtime/Core/Public/HAL/FileManager.h, строка 116 · prototype

```
bool IFileManager::FileExists(const TCHAR * Filename)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214203"></a>

## IFileManager::DirectoryExists

Source/Runtime/Core/Public/HAL/FileManager.h, строка 119 · prototype

```
bool IFileManager::DirectoryExists(const TCHAR * InDirectory)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214204"></a>

## IFileManager::MakeDirectory

Source/Runtime/Core/Public/HAL/FileManager.h, строка 122 · prototype

```
bool IFileManager::MakeDirectory(const TCHAR * Path,bool Tree=0)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214205"></a>

## IFileManager::DeleteDirectory

Source/Runtime/Core/Public/HAL/FileManager.h, строка 125 · prototype

```
bool IFileManager::DeleteDirectory(const TCHAR * Path,bool RequireExists=0,bool Tree=0)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214206"></a>

## IFileManager::GetStatData

Source/Runtime/Core/Public/HAL/FileManager.h, строка 128 · prototype

```
FFileStatData IFileManager::GetStatData(const TCHAR * FilenameOrDirectory)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214207"></a>

## IFileManager::FindFiles

Source/Runtime/Core/Public/HAL/FileManager.h, строка 131 · prototype

```
void IFileManager::FindFiles(TArray<FString> & FileNames,const TCHAR * Filename,bool Files,bool Directories)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214208"></a>

## IFileManager::FindFiles

Source/Runtime/Core/Public/HAL/FileManager.h, строка 143 · prototype

```
void IFileManager::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214209"></a>

## IFileManager::FindFilesRecursive

Source/Runtime/Core/Public/HAL/FileManager.h, строка 146 · prototype

```
void IFileManager::FindFilesRecursive(TArray<FString> & FileNames,const TCHAR * StartDirectory,const TCHAR * Filename,bool Files,bool Directories,bool bClearFileNames=true)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214210"></a>

## IFileManager::IterateDirectory

Source/Runtime/Core/Public/HAL/FileManager.h, строка 154 · prototype

```
bool IFileManager::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214211"></a>

## IFileManager::IterateDirectory

Source/Runtime/Core/Public/HAL/FileManager.h, строка 162 · prototype

```
bool IFileManager::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitorFunc Visitor)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214212"></a>

## IFileManager::IterateDirectoryRecursively

Source/Runtime/Core/Public/HAL/FileManager.h, строка 170 · prototype

```
bool IFileManager::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214213"></a>

## IFileManager::IterateDirectoryRecursively

Source/Runtime/Core/Public/HAL/FileManager.h, строка 178 · prototype

```
bool IFileManager::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitorFunc Visitor)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214214"></a>

## IFileManager::IterateDirectoryStat

Source/Runtime/Core/Public/HAL/FileManager.h, строка 186 · prototype

```
bool IFileManager::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214215"></a>

## IFileManager::IterateDirectoryStat

Source/Runtime/Core/Public/HAL/FileManager.h, строка 194 · prototype

```
bool IFileManager::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitorFunc Visitor)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214216"></a>

## IFileManager::IterateDirectoryStatRecursively

Source/Runtime/Core/Public/HAL/FileManager.h, строка 202 · prototype

```
bool IFileManager::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214217"></a>

## IFileManager::IterateDirectoryStatRecursively

Source/Runtime/Core/Public/HAL/FileManager.h, строка 210 · prototype

```
bool IFileManager::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitorFunc Visitor)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214218"></a>

## IFileManager::GetFileAgeSeconds

Source/Runtime/Core/Public/HAL/FileManager.h, строка 213 · prototype

```
double IFileManager::GetFileAgeSeconds(const TCHAR * Filename)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214219"></a>

## IFileManager::GetTimeStamp

Source/Runtime/Core/Public/HAL/FileManager.h, строка 218 · prototype

```
FDateTime IFileManager::GetTimeStamp(const TCHAR * Path)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214220"></a>

## IFileManager::GetTimeStampPair

Source/Runtime/Core/Public/HAL/FileManager.h, строка 226 · prototype

```
void IFileManager::GetTimeStampPair(const TCHAR * PathA,const TCHAR * PathB,FDateTime & OutTimeStampA,FDateTime & OutTimeStampB)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214221"></a>

## IFileManager::SetTimeStamp

Source/Runtime/Core/Public/HAL/FileManager.h, строка 231 · prototype

```
bool IFileManager::SetTimeStamp(const TCHAR * Path,FDateTime TimeStamp)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214222"></a>

## IFileManager::GetAccessTimeStamp

Source/Runtime/Core/Public/HAL/FileManager.h, строка 236 · prototype

```
FDateTime IFileManager::GetAccessTimeStamp(const TCHAR * Filename)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214223"></a>

## IFileManager::ConvertToRelativePath

Source/Runtime/Core/Public/HAL/FileManager.h, строка 245 · prototype

```
FString IFileManager::ConvertToRelativePath(const TCHAR * Filename)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214224"></a>

## IFileManager::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Public/HAL/FileManager.h, строка 254 · prototype

```
FString IFileManager::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214225"></a>

## IFileManager::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Public/HAL/FileManager.h, строка 263 · prototype

```
FString IFileManager::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214226"></a>

## IFileManager::FileSize

Source/Runtime/Core/Public/HAL/FileManager.h, строка 271 · prototype

```
int64 IFileManager::FileSize(const TCHAR * Filename)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214227"></a>

## IFileManager::SendMessageToServer

Source/Runtime/Core/Public/HAL/FileManager.h, строка 281 · prototype

```
bool IFileManager::SendMessageToServer(const TCHAR * Message,IPlatformFile::IFileServerMessageHandler * Handler)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214228"></a>

## IFileManager::GetFilenameOnDisk

Source/Runtime/Core/Public/HAL/FileManager.h, строка 290 · prototype

```
FString IFileManager::GetFilenameOnDisk(const TCHAR * Filename)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214229"></a>

## IFileManager::IsSymlink

Source/Runtime/Core/Public/HAL/FileManager.h, строка 299 · prototype

```
bool IFileManager::IsSymlink(const TCHAR * Path)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214230"></a>

## FFileManagerGeneric::GetLowLevel

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 39 · function

```
UE_FORCEINLINE_HINT IPlatformFile & FFileManagerGeneric::GetLowLevel() const
```

Границы Ctags · строки 39–42

```
41 Возвращает FPlatformFileManager::Get().GetPlatformFile()
```

<a id="sym-1214231"></a>

## FFileManagerGeneric::FFileManagerGeneric

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 49 · function

```
FFileManagerGeneric::FFileManagerGeneric()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1214232"></a>

## FFileManagerGeneric::~FFileManagerGeneric

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 54 · prototype

```
FFileManagerGeneric::~FFileManagerGeneric()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1214233"></a>

## FFileManagerGeneric::ProcessCommandLineOptions

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 60 · prototype

```
void FFileManagerGeneric::ProcessCommandLineOptions()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192207)

<a id="sym-1214234"></a>

## FFileManagerGeneric::SetSandboxEnabled

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 62 · function

```
void FFileManagerGeneric::SetSandboxEnabled(bool bInEnabled)
```

AST · строки 62–65

```
64 Вызывает GetLowLevel().SetSandboxEnabled(bInEnabled)
```

<a id="sym-1214235"></a>

## FFileManagerGeneric::IsSandboxEnabled

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 67 · function

```
bool FFileManagerGeneric::IsSandboxEnabled() const
```

AST · строки 67–70

```
69 Возвращает GetLowLevel().IsSandboxEnabled()
```

<a id="sym-1214236"></a>

## FFileManagerGeneric::CreateFileReader

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 72 · function

```
FArchive * FFileManagerGeneric::CreateFileReader(const TCHAR * Filename,uint32 ReadFlags=0)
```

Возвращает результат CreateFileReaderInternal с аргументами  Filename, ReadFlags, PLATFORM_FILE_READER_BUFFER_SIZE . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает CreateFileReaderInternal( Filename, ReadFlags, PLATFORM_FILE_READER_BUFFER_SIZE )
```

<a id="sym-1214237"></a>

## FFileManagerGeneric::CreateFileWriter

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 77 · function

```
FArchive * FFileManagerGeneric::CreateFileWriter(const TCHAR * Filename,uint32 WriteFlags=0)
```

Возвращает результат CreateFileWriterInternal с аргументами  Filename, WriteFlags, PLATFORM_FILE_WRITER_BUFFER_SIZE . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает CreateFileWriterInternal( Filename, WriteFlags, PLATFORM_FILE_WRITER_BUFFER_SIZE )
```

<a id="sym-1214238"></a>

## FFileManagerGeneric::CreateDebugFileWriter

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 83 · function

```
FArchive * FFileManagerGeneric::CreateDebugFileWriter(const TCHAR * Filename,uint32 WriteFlags=0)
```

Возвращает результат CreateFileWriterInternal с аргументами  Filename, WriteFlags, PLATFORM_DEBUG_FILE_WRITER_BUFFER_SIZE . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает CreateFileWriterInternal( Filename, WriteFlags, PLATFORM_DEBUG_FILE_WRITER_BUFFER_SIZE )
```

<a id="sym-1214239"></a>

## FFileManagerGeneric::Delete

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 89 · prototype

```
bool FFileManagerGeneric::Delete(const TCHAR * Filename,bool RequireExists=0,bool EvenReadOnly=0,bool Quiet=0)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192219)

<a id="sym-1214240"></a>

## FFileManagerGeneric::IsReadOnly

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 90 · prototype

```
bool FFileManagerGeneric::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192220)

<a id="sym-1214241"></a>

## FFileManagerGeneric::Move

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 91 · prototype

```
bool FFileManagerGeneric::Move(const TCHAR * Dest,const TCHAR * Src,bool Replace=1,bool EvenIfReadOnly=0,bool Attributes=0,bool bDoNotRetryOrError=0)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192221)

<a id="sym-1214242"></a>

## FFileManagerGeneric::FileExists

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 92 · prototype

```
bool FFileManagerGeneric::FileExists(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192222)

<a id="sym-1214243"></a>

## FFileManagerGeneric::DirectoryExists

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 93 · prototype

```
bool FFileManagerGeneric::DirectoryExists(const TCHAR * InDirectory)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192223)

<a id="sym-1214244"></a>

## FFileManagerGeneric::FindFiles

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 94 · prototype

```
void FFileManagerGeneric::FindFiles(TArray<FString> & Result,const TCHAR * Filename,bool Files,bool Directories)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192230)

<a id="sym-1214245"></a>

## FFileManagerGeneric::FindFilesRecursive

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 95 · prototype

```
void FFileManagerGeneric::FindFilesRecursive(TArray<FString> & FileNames,const TCHAR * StartDirectory,const TCHAR * Filename,bool Files,bool Directories,bool bClearFileNames=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192251)

<a id="sym-1214246"></a>

## FFileManagerGeneric::GetFileAgeSeconds

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 96 · prototype

```
double FFileManagerGeneric::GetFileAgeSeconds(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192240)

<a id="sym-1214247"></a>

## FFileManagerGeneric::GetTimeStamp

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 97 · prototype

```
FDateTime FFileManagerGeneric::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192241)

<a id="sym-1214248"></a>

## FFileManagerGeneric::GetAccessTimeStamp

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 98 · prototype

```
FDateTime FFileManagerGeneric::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192244)

<a id="sym-1214249"></a>

## FFileManagerGeneric::GetTimeStampPair

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 99 · prototype

```
void FFileManagerGeneric::GetTimeStampPair(const TCHAR * PathA,const TCHAR * PathB,FDateTime & OutTimeStampA,FDateTime & OutTimeStampB)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192242)

<a id="sym-1214250"></a>

## FFileManagerGeneric::SetTimeStamp

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 100 · prototype

```
bool FFileManagerGeneric::SetTimeStamp(const TCHAR * Filename,FDateTime Timestamp)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192243)

<a id="sym-1214251"></a>

## FFileManagerGeneric::GetFilenameOnDisk

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 101 · prototype

```
FString FFileManagerGeneric::GetFilenameOnDisk(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192245)

<a id="sym-1214252"></a>

## FFileManagerGeneric::IsSymlink

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 102 · prototype

```
bool FFileManagerGeneric::IsSymlink(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192246)

<a id="sym-1214253"></a>

## FFileManagerGeneric::Copy

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 104 · prototype

```
uint32 FFileManagerGeneric::Copy(const TCHAR * Dest,const TCHAR * Src,bool Replace=1,bool EvenIfReadOnly=0,bool Attributes=0,FCopyProgress * Progress=nullptr,EFileRead ReadFlags=FILEREAD_None,EFileWrite WriteFlags=FILEWRITE_None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192217)

<a id="sym-1214254"></a>

## FFileManagerGeneric::MakeDirectory

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 105 · prototype

```
bool FFileManagerGeneric::MakeDirectory(const TCHAR * Path,bool Tree=0)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192224)

<a id="sym-1214255"></a>

## FFileManagerGeneric::DeleteDirectory

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 106 · prototype

```
bool FFileManagerGeneric::DeleteDirectory(const TCHAR * Path,bool RequireExists=0,bool Tree=0)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192225)

<a id="sym-1214256"></a>

## FFileManagerGeneric::GetStatData

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 108 · prototype

```
FFileStatData FFileManagerGeneric::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192226)

<a id="sym-1214257"></a>

## FFileManagerGeneric::FindFiles

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 120 · prototype

```
void FFileManagerGeneric::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192231)

Комментарий исходника

```
Finds all the files within the given directory, with optional file extension filter.

@param Directory, the absolute path to the directory to search. Ex: "C:\UE4\Pictures"

@param FileExtension, If FileExtension is NULL, or an empty string "" then all files are found.
			Otherwise FileExtension can be of the form .EXT or just EXT and only files with that extension will be returned.

@return FoundFiles, All the files that matched the optional FileExtension filter, or all files if none was specified.
```

<a id="sym-1214258"></a>

## FFileManagerGeneric::IterateDirectory

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 128 · prototype

```
bool FFileManagerGeneric::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192232)

Комментарий исходника

```
Call the Visit function of the visitor once for each file or directory in a single directory. This function does not explore subdirectories.
@param Directory		The directory to iterate the contents of.
@param Visitor		Visitor to call for each element of the directory
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1214259"></a>

## FFileManagerGeneric::IterateDirectory

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 129 · prototype

```
bool FFileManagerGeneric::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitorFunc Visitor)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192233)

<a id="sym-1214260"></a>

## FFileManagerGeneric::IterateDirectoryRecursively

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 137 · prototype

```
bool FFileManagerGeneric::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192234)

Комментарий исходника

```
Call the Visit function of the visitor once for each file or directory in a directory tree. This function explores subdirectories.
@param Directory		The directory to iterate the contents of, recursively.
@param Visitor		Visitor to call for each element of the directory and each element of all subdirectories.
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1214261"></a>

## FFileManagerGeneric::IterateDirectoryRecursively

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 138 · prototype

```
bool FFileManagerGeneric::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitorFunc Visitor)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192235)

<a id="sym-1214262"></a>

## FFileManagerGeneric::IterateDirectoryStat

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 146 · prototype

```
bool FFileManagerGeneric::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192236)

Комментарий исходника

```
Call the Visit function of the visitor once for each file or directory in a single directory. This function does not explore subdirectories.
@param Directory		The directory to iterate the contents of.
@param Visitor		Visitor to call for each element of the directory
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1214263"></a>

## FFileManagerGeneric::IterateDirectoryStat

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 147 · prototype

```
bool FFileManagerGeneric::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitorFunc Visitor)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192237)

<a id="sym-1214264"></a>

## FFileManagerGeneric::IterateDirectoryStatRecursively

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 155 · prototype

```
bool FFileManagerGeneric::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192238)

Комментарий исходника

```
Call the Visit function of the visitor once for each file or directory in a directory tree. This function explores subdirectories.
@param Directory		The directory to iterate the contents of, recursively.
@param Visitor		Visitor to call for each element of the directory and each element of all subdirectories.
@return				false if the directory did not exist or if the visitor returned false.
```

<a id="sym-1214265"></a>

## FFileManagerGeneric::IterateDirectoryStatRecursively

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 156 · prototype

```
bool FFileManagerGeneric::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitorFunc Visitor)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192239)

<a id="sym-1214266"></a>

## FFileManagerGeneric::DefaultConvertToRelativePath

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 164 · prototype

```
FString FFileManagerGeneric::DefaultConvertToRelativePath(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192247)

Комментарий исходника

```
Converts passed in filename to use a relative path.

@param	Filename	filename to convert to use a relative path
@return	filename using relative path
```

<a id="sym-1214267"></a>

## FFileManagerGeneric::ConvertToRelativePath

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 172 · prototype

```
FString FFileManagerGeneric::ConvertToRelativePath(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192248)

Комментарий исходника

```
Converts passed in filename to use a relative path.

@param	Filename	filename to convert to use a relative path
@return	filename using relative path
```

<a id="sym-1214268"></a>

## FFileManagerGeneric::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 180 · prototype

```
FString FFileManagerGeneric::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192249)

Комментарий исходника

```
Converts passed in filename to use an absolute path (for reading)

@param	Filename	filename to convert to use an absolute path, safe to pass in already using absolute path
@return	filename using absolute path
```

<a id="sym-1214269"></a>

## FFileManagerGeneric::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 188 · prototype

```
FString FFileManagerGeneric::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192250)

Комментарий исходника

```
Converts passed in filename to use an absolute path (for writing)

@param	Filename	filename to convert to use an absolute path, safe to pass in already using absolute path
@return	filename using absolute path
```

<a id="sym-1214270"></a>

## FFileManagerGeneric::FileSize

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 196 · prototype

```
int64 FFileManagerGeneric::FileSize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192216)

Комментарий исходника

```
Returns the size of a file. (Thread-safe)

@param Filename		Platform-independent Unreal filename.
@return				File size in bytes or INDEX_NONE if the file didn't exist.
```

<a id="sym-1214271"></a>

## FFileManagerGeneric::SendMessageToServer

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 205 · function

```
bool FFileManagerGeneric::SendMessageToServer(const TCHAR * Message,IPlatformFile::IFileServerMessageHandler * Handler)
```

AST · строки 205–208

```
207 Возвращает GetLowLevel().SendMessageToServer(Message, Handler)
```

<a id="sym-1214272"></a>

## FFileManagerGeneric::CreateFileReaderInternal

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 211 · prototype

```
FArchive * FFileManagerGeneric::CreateFileReaderInternal(const TCHAR * Filename,uint32 ReadFlags,uint32 BufferSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192208)

<a id="sym-1214273"></a>

## FFileManagerGeneric::CreateFileWriterInternal

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 212 · prototype

```
FArchive * FFileManagerGeneric::CreateFileWriterInternal(const TCHAR * Filename,uint32 WriteFlags,uint32 BufferSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192215)

<a id="sym-1214274"></a>

## FFileManagerGeneric::CopyWithProgress

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 217 · prototype

```
uint32 FFileManagerGeneric::CopyWithProgress(const TCHAR * InDestFile,const TCHAR * InSrcFile,bool ReplaceExisting,bool EvenIfReadOnly,bool Attributes,FCopyProgress * Progress,EFileRead ReadFlags,EFileWrite WriteFlags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192218)

Комментарий исходника

```
Helper called from Copy if Progress is available
```

<a id="sym-1214275"></a>

## FFileManagerGeneric::FindFilesRecursiveInternal

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 219 · prototype

```
void FFileManagerGeneric::FindFilesRecursiveInternal(TArray<FString> & FileNames,const TCHAR * StartDirectory,const TCHAR * Filename,bool Files,bool Directories)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192252)

<a id="sym-1214276"></a>

## FArchiveFileReaderGeneric::FArchiveFileReaderGeneric

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 230 · prototype

```
FArchiveFileReaderGeneric::FArchiveFileReaderGeneric(IFileHandle * InHandle,const TCHAR * InFilename,int64 InSize,uint32 InBufferSize=PLATFORM_FILE_READER_BUFFER_SIZE,uint32 InFlags=FILEREAD_None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192253)

<a id="sym-1214277"></a>

## FArchiveFileReaderGeneric::~FArchiveFileReaderGeneric

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 231 · prototype

```
FArchiveFileReaderGeneric::~FArchiveFileReaderGeneric()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192255)

<a id="sym-1214278"></a>

## FArchiveFileReaderGeneric::Seek

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 233 · prototype

```
void FArchiveFileReaderGeneric::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192254)

<a id="sym-1214279"></a>

## FArchiveFileReaderGeneric::Tell

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 234 · function

```
int64 FArchiveFileReaderGeneric::Tell()
```

AST · строки 234–237

```
236 Возвращает Pos
```

<a id="sym-1214280"></a>

## FArchiveFileReaderGeneric::TotalSize

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 238 · function

```
int64 FArchiveFileReaderGeneric::TotalSize()
```

AST · строки 238–241

```
240 Возвращает Size
```

<a id="sym-1214281"></a>

## FArchiveFileReaderGeneric::Close

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 242 · prototype

```
bool FArchiveFileReaderGeneric::Close()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192259)

<a id="sym-1214282"></a>

## FArchiveFileReaderGeneric::Serialize

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 243 · prototype

```
void FArchiveFileReaderGeneric::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192262)

<a id="sym-1214283"></a>

## FArchiveFileReaderGeneric::GetArchiveName

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 244 · function

```
FString FArchiveFileReaderGeneric::GetArchiveName() const
```

AST · строки 244–247

```
246 Возвращает Filename
```

<a id="sym-1214284"></a>

## FArchiveFileReaderGeneric::FlushCache

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 248 · prototype

```
void FArchiveFileReaderGeneric::FlushCache()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192263)

<a id="sym-1214285"></a>

## FArchiveFileReaderGeneric::Precache

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 250 · prototype

```
bool FArchiveFileReaderGeneric::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192260)

<a id="sym-1214286"></a>

## FArchiveFileReaderGeneric::InternalPrecache

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 253 · prototype

```
bool FArchiveFileReaderGeneric::InternalPrecache(int64 PrecacheOffset,int64 PrecacheSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192261)

<a id="sym-1214287"></a>

## FArchiveFileReaderGeneric::SeekLowLevel

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 259 · prototype

```
bool FArchiveFileReaderGeneric::SeekLowLevel(int64 InPos)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192257)

Комментарий исходника

```
Platform specific seek
@param InPos - Offset from beginning of file to seek to
@return false on failure
```

<a id="sym-1214288"></a>

## FArchiveFileReaderGeneric::CloseLowLevel

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 261 · prototype

```
void FArchiveFileReaderGeneric::CloseLowLevel()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192258)

Комментарий исходника

```
Close the file handle *
```

<a id="sym-1214289"></a>

## FArchiveFileReaderGeneric::ReadLowLevel

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 268 · prototype

```
void FArchiveFileReaderGeneric::ReadLowLevel(uint8 * Dest,int64 CountToRead,int64 & OutBytesRead)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192256)

Комментарий исходника

```
Platform specific read
@param Dest - Buffer to fill in
@param CountToRead - Number of bytes to read
@param OutBytesRead - Bytes actually read
```

<a id="sym-1214290"></a>

## FArchiveFileReaderGeneric::IsSilent

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 271 · function

```
bool FArchiveFileReaderGeneric::IsSilent() const
```

AST · строки 271–274

```
273 Возвращает !!(Flags & FILEREAD_Silent)
```

<a id="sym-1214291"></a>

## FArchiveFileWriterGeneric::FArchiveFileWriterGeneric

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 302 · prototype

```
FArchiveFileWriterGeneric::FArchiveFileWriterGeneric(IFileHandle * InHandle,const TCHAR * InFilename,int64 InPos,uint32 InBufferSize=PLATFORM_FILE_WRITER_BUFFER_SIZE,uint32 InFlags=FILEWRITE_None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192264)

<a id="sym-1214292"></a>

## FArchiveFileWriterGeneric::~FArchiveFileWriterGeneric

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 303 · prototype

```
FArchiveFileWriterGeneric::~FArchiveFileWriterGeneric()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192265)

<a id="sym-1214293"></a>

## FArchiveFileWriterGeneric::Seek

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 305 · prototype

```
void FArchiveFileWriterGeneric::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192270)

<a id="sym-1214294"></a>

## FArchiveFileWriterGeneric::Tell

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 306 · function

```
int64 FArchiveFileWriterGeneric::Tell()
```

AST · строки 306–309

```
308 Возвращает Pos
```

<a id="sym-1214295"></a>

## FArchiveFileWriterGeneric::TotalSize

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 310 · prototype

```
int64 FArchiveFileWriterGeneric::TotalSize()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192268)

<a id="sym-1214296"></a>

## FArchiveFileWriterGeneric::Close

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 311 · prototype

```
bool FArchiveFileWriterGeneric::Close()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192271)

<a id="sym-1214297"></a>

## FArchiveFileWriterGeneric::Serialize

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 312 · prototype

```
void FArchiveFileWriterGeneric::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192272)

<a id="sym-1214298"></a>

## FArchiveFileWriterGeneric::Flush

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 313 · prototype

```
void FArchiveFileWriterGeneric::Flush()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192273)

<a id="sym-1214299"></a>

## FArchiveFileWriterGeneric::GetArchiveName

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 314 · function

```
FString FArchiveFileWriterGeneric::GetArchiveName() const
```

AST · строки 314–317

```
316 Возвращает Filename
```

<a id="sym-1214300"></a>

## FArchiveFileWriterGeneric::FlushBuffer

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 325 · prototype

```
bool FArchiveFileWriterGeneric::FlushBuffer()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192274)

Комментарий исходника

```
Write any internal buffer to the file handle
@note Doesn't flush the handle itself, so this data may be cached by the OS and not yet written to disk!
@return true if there was buffer data and it was written successfully, false if there was nothing to flush or the write failed
```

<a id="sym-1214301"></a>

## FArchiveFileWriterGeneric::SeekLowLevel

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 331 · prototype

```
bool FArchiveFileWriterGeneric::SeekLowLevel(int64 InPos)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192267)

Комментарий исходника

```
Platform specific seek
@param InPos - Offset from beginning of file to seek to
@return false on failure
```

<a id="sym-1214302"></a>

## FArchiveFileWriterGeneric::CloseLowLevel

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 336 · prototype

```
bool FArchiveFileWriterGeneric::CloseLowLevel()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192266)

Комментарий исходника

```
Close the file handle
@return false on failure
```

<a id="sym-1214303"></a>

## FArchiveFileWriterGeneric::WriteLowLevel

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 343 · prototype

```
bool FArchiveFileWriterGeneric::WriteLowLevel(const uint8 * Src,int64 CountToWrite)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192269)

Комментарий исходника

```
Platform specific write
@param Src - Buffer to write out
@param CountToWrite - Number of bytes to write
@return false on failure
```

<a id="sym-1214304"></a>

## FArchiveFileWriterGeneric::LogWriteError

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 352 · prototype

```
void FArchiveFileWriterGeneric::LogWriteError(const TCHAR * Message,uint32 LastError)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192275)

Комментарий исходника

```
Logs I/O error
It is important to not call any platform API functions after the error occurred and before 
calling this functions as the system error code may get reset and will not be properly
logged in this message.
@param Message Brief description of what went wrong
```

<a id="sym-1214305"></a>

## FArchiveFileWriterGeneric::IsSilent

Source/Runtime/Core/Public/HAL/FileManagerGeneric.h, строка 355 · function

```
bool FArchiveFileWriterGeneric::IsSilent() const
```

AST · строки 355–358

```
357 Возвращает !!(Flags & FILEWRITE_Silent)
```

<a id="sym-1214306"></a>

## GetConsoleVariableSetByName

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 214 · prototype

```
const TCHAR * GetConsoleVariableSetByName(EConsoleVariableFlags ConsoleVariableFlags)
```

Комментарий исходника

```
Returns human readable ECVF_SetByMask bits of the console variable flags.
```

<a id="sym-1214307"></a>

## GetConsoleVariableSetByValue

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 217 · prototype

```
EConsoleVariableFlags GetConsoleVariableSetByValue(const TCHAR * SetByName)
```

Комментарий исходника

```
Inverse of GetConsoleVariableSetByName()
```

<a id="sym-1214308"></a>

## ConsoleVariablePlatformMapping::RegisterShaderPlatformToPlatformMapping

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 222 · prototype

```
void ConsoleVariablePlatformMapping::RegisterShaderPlatformToPlatformMapping(int ShaderPlatform,FName PlatformName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192085)

Комментарий исходника

```
Store a mapping from EShaderPlatform (as int) to a Platform that is currently cooking for that ShaderPlatform
```

<a id="sym-1214309"></a>

## ConsoleVariablePlatformMapping::RegisterPlatformToDeviceProfileMapping

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 224 · prototype

```
void ConsoleVariablePlatformMapping::RegisterPlatformToDeviceProfileMapping(FName PlatformName,FName DeviceProfileName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192086)

Комментарий исходника

```
Store a mapping from Platform to a DevicveProfile that is currently being used when cooking for that Platform
```

<a id="sym-1214310"></a>

## ConsoleVariablePlatformMapping::GetShaderPlatformToPlatformMapping

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 228 · prototype

```
FName ConsoleVariablePlatformMapping::GetShaderPlatformToPlatformMapping(int ShaderPlatform)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192087)

Комментарий исходника

```
Receives the mapping previously set with RegisterShaderPlatformToPlatformMapping
Returns NAME_None if no mapping exists
```

<a id="sym-1214311"></a>

## ConsoleVariablePlatformMapping::GetPlatformToDeviceProfileMapping

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 231 · prototype

```
FName ConsoleVariablePlatformMapping::GetPlatformToDeviceProfileMapping(FName PlatformName)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192088)

Комментарий исходника

```
Receives the mapping previously set with RegisterPlatformToDeviceProfileMapping
Returns NAME_None if no mapping exists
```

<a id="sym-1214312"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 239 · prototype

```
DECLARE_DELEGATE_OneParam(FConsoleVariableDelegate,IConsoleVariable *)
```

Явное объявление · строки 239–239

```
Объявляет одноадресный делегат. Аргументы объявления — (FConsoleVariableDelegate,IConsoleVariable *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1214313"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 242 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FConsoleVariableMulticastDelegate,IConsoleVariable *)
```

Явное объявление · строки 242–242

```
Объявляет многоадресный делегат. Аргументы объявления — (FConsoleVariableMulticastDelegate,IConsoleVariable *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1214314"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 245 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FConsoleObjectWithNameMulticastDelegate,const TCHAR *,IConsoleObject *)
```

Явное объявление · строки 245–245

```
Объявляет многоадресный делегат. Аргументы объявления — (FConsoleObjectWithNameMulticastDelegate,const TCHAR *,IConsoleObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1214315"></a>

## DECLARE_DELEGATE

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 248 · prototype

```
DECLARE_DELEGATE(FConsoleCommandDelegate)
```

Явное объявление · строки 248–248

```
Объявляет одноадресный делегат. Аргументы объявления — (FConsoleCommandDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1214316"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 251 · prototype

```
DECLARE_DELEGATE_OneParam(FConsoleCommandWithArgsDelegate,const TArray<FString> &)
```

Явное объявление · строки 251–251

```
Объявляет одноадресный делегат. Аргументы объявления — (FConsoleCommandWithArgsDelegate,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1214317"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 254 · prototype

```
DECLARE_DELEGATE_OneParam(FConsoleCommandWithWorldDelegate,UWorld *)
```

Явное объявление · строки 254–254

```
Объявляет одноадресный делегат. Аргументы объявления — (FConsoleCommandWithWorldDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1214318"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 257 · prototype

```
DECLARE_DELEGATE_TwoParams(FConsoleCommandWithWorldAndArgsDelegate,const TArray<FString> &,UWorld *)
```

Явное объявление · строки 257–257

```
Объявляет одноадресный делегат. Аргументы объявления — (FConsoleCommandWithWorldAndArgsDelegate,const TArray<FString> &,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1214319"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 260 · prototype

```
DECLARE_DELEGATE_TwoParams(FConsoleCommandWithArgsAndOutputDeviceDelegate,const TArray<FString> &,FOutputDevice &)
```

Явное объявление · строки 260–260

```
Объявляет одноадресный делегат. Аргументы объявления — (FConsoleCommandWithArgsAndOutputDeviceDelegate,const TArray<FString> &,FOutputDevice &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1214320"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 263 · prototype

```
DECLARE_DELEGATE_ThreeParams(FConsoleCommandWithWorldArgsAndOutputDeviceDelegate,const TArray<FString> &,UWorld *,FOutputDevice &)
```

Явное объявление · строки 263–263

```
Объявляет одноадресный делегат. Аргументы объявления — (FConsoleCommandWithWorldArgsAndOutputDeviceDelegate,const TArray<FString> &,UWorld *,FOutputDevice &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1214321"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 266 · prototype

```
DECLARE_DELEGATE_OneParam(FConsoleCommandWithOutputDeviceDelegate,FOutputDevice &)
```

Явное объявление · строки 266–266

```
Объявляет одноадресный делегат. Аргументы объявления — (FConsoleCommandWithOutputDeviceDelegate,FOutputDevice &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1214322"></a>

## FNullConsoleVariableDelegate::CreateStatic

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 277 · function

```
DerivedType FNullConsoleVariableDelegate::CreateStatic(typename TIdentity<void (*)(ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 277–280

```
279 Возвращает {}
```

<a id="sym-1214323"></a>

## FNullConsoleVariableDelegate::CreateLambda

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 283 · function

```
DerivedType FNullConsoleVariableDelegate::CreateLambda(FunctorType &&,VarTypes...)
```

AST · строки 283–286

```
285 Возвращает {}
```

<a id="sym-1214324"></a>

## FNullConsoleVariableDelegate::CreateSPLambda

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 289 · function

```
DerivedType FNullConsoleVariableDelegate::CreateSPLambda(UserClass *,FunctorType &&,VarTypes...)
```

AST · строки 289–292

```
291 Возвращает {}
```

<a id="sym-1214325"></a>

## FNullConsoleVariableDelegate::CreateWeakLambda

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 295 · function

```
DerivedType FNullConsoleVariableDelegate::CreateWeakLambda(UserClass *,FunctorType &&,VarTypes...)
```

AST · строки 295–298

```
297 Возвращает {}
```

<a id="sym-1214326"></a>

## FNullConsoleVariableDelegate::CreateRaw

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 301 · function

```
DerivedType FNullConsoleVariableDelegate::CreateRaw(UserClass *,typename TMemFunPtrType<false,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 301–304

```
303 Возвращает {}
```

<a id="sym-1214327"></a>

## FNullConsoleVariableDelegate::CreateRaw

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 306 · function

```
DerivedType FNullConsoleVariableDelegate::CreateRaw(UserClass *,typename TMemFunPtrType<true,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 306–309

```
308 Возвращает {}
```

<a id="sym-1214328"></a>

## FNullConsoleVariableDelegate::CreateSP

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 312 · function

```
DerivedType FNullConsoleVariableDelegate::CreateSP(const TSharedRef<UserClass> &,typename TMemFunPtrType<false,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 312–315

```
314 Возвращает {}
```

<a id="sym-1214329"></a>

## FNullConsoleVariableDelegate::CreateSP

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 317 · function

```
DerivedType FNullConsoleVariableDelegate::CreateSP(const TSharedRef<UserClass> &,typename TMemFunPtrType<true,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 317–320

```
319 Возвращает {}
```

<a id="sym-1214330"></a>

## FNullConsoleVariableDelegate::CreateSP

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 323 · function

```
DerivedType FNullConsoleVariableDelegate::CreateSP(UserClass *,typename TMemFunPtrType<false,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 323–326

```
325 Возвращает {}
```

<a id="sym-1214331"></a>

## FNullConsoleVariableDelegate::CreateSP

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 328 · function

```
DerivedType FNullConsoleVariableDelegate::CreateSP(UserClass *,typename TMemFunPtrType<true,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 328–331

```
330 Возвращает {}
```

<a id="sym-1214332"></a>

## FNullConsoleVariableDelegate::CreateThreadSafeSP

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 334 · function

```
DerivedType FNullConsoleVariableDelegate::CreateThreadSafeSP(const TSharedRef<UserClass,ESPMode::ThreadSafe> &,typename TMemFunPtrType<false,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 334–337

```
336 Возвращает {}
```

<a id="sym-1214333"></a>

## FNullConsoleVariableDelegate::CreateThreadSafeSP

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 339 · function

```
DerivedType FNullConsoleVariableDelegate::CreateThreadSafeSP(const TSharedRef<UserClass,ESPMode::ThreadSafe> &,typename TMemFunPtrType<true,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 339–342

```
341 Возвращает {}
```

<a id="sym-1214334"></a>

## FNullConsoleVariableDelegate::CreateThreadSafeSP

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 345 · function

```
DerivedType FNullConsoleVariableDelegate::CreateThreadSafeSP(UserClass *,typename TMemFunPtrType<false,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 345–348

```
347 Возвращает {}
```

<a id="sym-1214335"></a>

## FNullConsoleVariableDelegate::CreateThreadSafeSP

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 350 · function

```
DerivedType FNullConsoleVariableDelegate::CreateThreadSafeSP(UserClass *,typename TMemFunPtrType<true,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 350–353

```
352 Возвращает {}
```

<a id="sym-1214336"></a>

## FNullConsoleVariableDelegate::CreateUFunction

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 356 · function

```
DerivedType FNullConsoleVariableDelegate::CreateUFunction(UObjectTemplate *,const FName &,VarTypes...)
```

AST · строки 356–359

```
358 Возвращает {}
```

<a id="sym-1214337"></a>

## FNullConsoleVariableDelegate::CreateUObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 362 · function

```
DerivedType FNullConsoleVariableDelegate::CreateUObject(UserClass *,typename TMemFunPtrType<false,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 362–365

```
364 Возвращает {}
```

<a id="sym-1214338"></a>

## FNullConsoleVariableDelegate::CreateUObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 367 · function

```
DerivedType FNullConsoleVariableDelegate::CreateUObject(UserClass *,typename TMemFunPtrType<true,UserClass,void (ParamTypes...,VarTypes...)>::Type,VarTypes...)
```

AST · строки 367–370

```
369 Возвращает {}
```

<a id="sym-1214339"></a>

## FNullConsoleVariableDelegate::GetHandle

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 372 · function

```
FDelegateHandle FNullConsoleVariableDelegate::GetHandle() const
```

AST · строки 372–375

```
374 Возвращает {}
```

<a id="sym-1214340"></a>

## FNullConsoleVariableDelegate::ExecuteIfBound

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 377 · function

```
bool FNullConsoleVariableDelegate::ExecuteIfBound(ParamTypes...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 377–380

```
379 Возвращает false
```

<a id="sym-1214341"></a>

## IConsoleObject::IConsoleObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 404 · function

```
IConsoleObject::IConsoleObject()
```

Границы Ctags · строки 404–408

```
408 Пустое тело функции.
```

<a id="sym-1214342"></a>

## IConsoleObject::~IConsoleObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 410 · prototype

```
IConsoleObject::~IConsoleObject()
```

Явное объявление · строки 410–410

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1214343"></a>

## IConsoleObject::GetHelp

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 416 · prototype

```
const TCHAR * IConsoleObject::GetHelp() const
```

[Разбор связанной реализации](symbols-1215.md#sym-1214346)

Комментарий исходника

```
@return never 0, can be multi line ('\n')
```

<a id="sym-1214344"></a>

## IConsoleObject::SetHelp

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 420 · prototype

```
void IConsoleObject::SetHelp(const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1215.md#sym-1214347)

Комментарий исходника

```
@return never 0, can be multi line ('\n')
```

<a id="sym-1214345"></a>

## IConsoleObject::GetDetailedHelp

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 424 · function

```
FText IConsoleObject::GetDetailedHelp() const
```

AST · строки 424–428

```
427 Возвращает FText::FromString(GetHelp())
```

<a id="sym-1214346"></a>

## IConsoleObject::GetHelp

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 430 · function

```
const TCHAR * IConsoleObject::GetHelp() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–430

```
430 Возвращает TEXT("")
```

<a id="sym-1214347"></a>

## IConsoleObject::SetHelp

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 431 · function

```
void IConsoleObject::SetHelp(const TCHAR *)
```

AST · строки 431–431

```
431 Пустое тело функции.
```

<a id="sym-1214348"></a>

## IConsoleObject::GetDetailedHelp

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 432 · function

```
FText IConsoleObject::GetDetailedHelp() const
```

AST · строки 432–432

```
432 Возвращает FText::FromString(TEXT(""))
```

<a id="sym-1214349"></a>

## IConsoleObject::GetFlags

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 438 · prototype

```
EConsoleVariableFlags IConsoleObject::GetFlags() const
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214350"></a>

## IConsoleObject::SetFlags

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 442 · prototype

```
void IConsoleObject::SetFlags(const EConsoleVariableFlags Value)
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214351"></a>

## IConsoleObject::ClearFlags

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 449 · function

```
void IConsoleObject::ClearFlags(const EConsoleVariableFlags Value)
```

AST · строки 449–454

```
451 Объявляет — uint32 New = (uint32)GetFlags() & ~(uint32)Value;
453 Вызывает SetFlags((EConsoleVariableFlags)New)
```

<a id="sym-1214352"></a>

## IConsoleObject::TestFlags

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 458 · function

```
bool IConsoleObject::TestFlags(const EConsoleVariableFlags Value) const
```

AST · строки 458–461

```
460 Возвращает ((uint32)GetFlags() & (uint32)Value) != 0
```

<a id="sym-1214353"></a>

## IConsoleObject::IsEnabled

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 466 · function

```
bool IConsoleObject::IsEnabled() const
```

AST · строки 466–479

```
468 Ветка препроцессора — #if DISABLE_CHEAT_CVARS
469   Если (TestFlags(ECVF_Cheat))
471     Возвращает false
474 Если (TestFlags(ECVF_Unregistered))
476   Возвращает false
478 Возвращает true
```

<a id="sym-1214354"></a>

## IConsoleObject::GetParentObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 485 · function

```
IConsoleObject * IConsoleObject::GetParentObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 485–488

```
487 Возвращает nullptr
```

<a id="sym-1214355"></a>

## IConsoleObject::AsVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 493 · function

```
class:IConsoleVariable * IConsoleObject::AsVariable()
```

AST · строки 493–496

```
495 Возвращает 0
```

<a id="sym-1214356"></a>

## IConsoleObject::IsVariableBool

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 498 · function

```
bool IConsoleObject::IsVariableBool() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 498–498

```
498 Возвращает false
```

<a id="sym-1214357"></a>

## IConsoleObject::IsVariableInt

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 499 · function

```
bool IConsoleObject::IsVariableInt() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 499–499

```
499 Возвращает false
```

<a id="sym-1214358"></a>

## IConsoleObject::IsVariableFloat

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 500 · function

```
bool IConsoleObject::IsVariableFloat() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 500–500

```
500 Возвращает false
```

<a id="sym-1214359"></a>

## IConsoleObject::IsVariableString

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 501 · function

```
bool IConsoleObject::IsVariableString() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 501–501

```
501 Возвращает false
```

<a id="sym-1214360"></a>

## IConsoleObject::AsVariableBool

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 503 · function

```
class:TConsoleVariableData * IConsoleObject::AsVariableBool()
```

AST · строки 503–507

```
505 Вызывает ensureMsgf(false, TEXT("Attempted to access variable data of a console variable type that doesn't support it.  For example FindTConsoleVariableData* on a FAutoConsoleVariableRef."))
506 Возвращает 0
```

<a id="sym-1214361"></a>

## IConsoleObject::AsVariableInt

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 509 · function

```
class:TConsoleVariableData * IConsoleObject::AsVariableInt()
```

AST · строки 509–513

```
511 Вызывает ensureMsgf(false, TEXT("Attempted to access variable data of a console variable type that doesn't support it.  For example FindTConsoleVariableData* on a FAutoConsoleVariableRef."))
512 Возвращает 0
```

<a id="sym-1214362"></a>

## IConsoleObject::AsVariableFloat

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 515 · function

```
class:TConsoleVariableData * IConsoleObject::AsVariableFloat()
```

AST · строки 515–519

```
517 Вызывает ensureMsgf(false, TEXT("Attempted to access variable data of a console variable type that doesn't support it.  For example FindTConsoleVariableData* on a FAutoConsoleVariableRef."))
518 Возвращает 0
```

<a id="sym-1214363"></a>

## IConsoleObject::AsVariableString

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 521 · function

```
class:TConsoleVariableData * IConsoleObject::AsVariableString()
```

AST · строки 521–525

```
523 Вызывает ensureMsgf(false, TEXT("Attempted to access variable data of a console variable type that doesn't support it.  For example FindTConsoleVariableData* on a FAutoConsoleVariableRef."))
524 Возвращает 0
```

<a id="sym-1214364"></a>

## IConsoleObject::AsCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 530 · function

```
struct:IConsoleCommand * IConsoleObject::AsCommand()
```

AST · строки 530–533

```
532 Возвращает 0
```

<a id="sym-1214365"></a>

## IConsoleObject::IsShadowObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 539 · function

```
bool IConsoleObject::IsShadowObject() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 539–542

```
541 Возвращает false
```

<a id="sym-1214366"></a>

## IConsoleObject::GetShadowedObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 548 · function

```
IConsoleObject * IConsoleObject::GetShadowedObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 548–551

```
550 Возвращает nullptr
```

<a id="sym-1214367"></a>

## IConsoleObject::IsDeprecated

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 553 · function

```
bool IConsoleObject::IsDeprecated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 553–556

```
555 Возвращает false
```

<a id="sym-1214368"></a>

## IConsoleObject::Release

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 569 · prototype

```
void IConsoleObject::Release()
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214369"></a>

## IConsoleVariable::FSetContext::FSetContext

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 589 · function

```
IConsoleVariable::FSetContext::FSetContext()
```

AST · строки 589–591

```
590 Пустое тело функции.
```

<a id="sym-1214370"></a>

## IConsoleVariable::FSetContext::FSetContext

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 593 · function

```
IConsoleVariable::FSetContext::FSetContext(EConsoleVariableFlags InFlags,FName InTag)
```

AST · строки 593–597

```
594 Инициализирует — : Flags(InFlags) , Tag(InTag)
596 Пустое тело функции.
```

<a id="sym-1214371"></a>

## IConsoleVariable::ResolveContext

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 628 · prototype

```
FResolvedContext IConsoleVariable::ResolveContext(const FSetContext & Context)
```

Явное объявление · строки 628–628

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214372"></a>

## IConsoleVariable::Set

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 635 · prototype

```
void IConsoleVariable::Set(const TCHAR * InValue,const FResolvedContext & Context)
```

Явное объявление · строки 635–635

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214373"></a>

## IConsoleVariable::Unset

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 643 · prototype

```
void IConsoleVariable::Unset(EConsoleVariableFlags SetBy,FName Tag=NAME_None)
```

Явное объявление · строки 643–643

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214374"></a>

## IConsoleVariable::GetBool

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 648 · prototype

```
bool IConsoleVariable::GetBool() const
```

Явное объявление · строки 648–648

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214375"></a>

## IConsoleVariable::GetInt

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 653 · prototype

```
int32 IConsoleVariable::GetInt() const
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214376"></a>

## IConsoleVariable::GetFloat

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 655 · prototype

```
float IConsoleVariable::GetFloat() const
```

Явное объявление · строки 655–655

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214377"></a>

## IConsoleVariable::GetString

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 657 · prototype

```
FString IConsoleVariable::GetString() const
```

Явное объявление · строки 657–657

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214378"></a>

## IConsoleVariable::GetValue

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 660 · function

```
void IConsoleVariable::GetValue(int32 & OutIntValue) const
```

AST · строки 660–663

```
662 Записывает в OutIntValue значение GetInt()
```

<a id="sym-1214379"></a>

## IConsoleVariable::GetValue

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 664 · function

```
void IConsoleVariable::GetValue(bool & OutBoolValue) const
```

AST · строки 664–667

```
666 Записывает в OutBoolValue значение GetBool()
```

<a id="sym-1214380"></a>

## IConsoleVariable::GetValue

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 668 · function

```
void IConsoleVariable::GetValue(float & OutFloatValue) const
```

AST · строки 668–671

```
670 Записывает в OutFloatValue значение GetFloat()
```

<a id="sym-1214381"></a>

## IConsoleVariable::GetValue

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 672 · function

```
void IConsoleVariable::GetValue(FString & OutStringValue) const
```

AST · строки 672–675

```
674 Записывает в OutStringValue значение GetString()
```

<a id="sym-1214382"></a>

## IConsoleVariable::SetOnChangedCallback

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 687 · prototype

```
void IConsoleVariable::SetOnChangedCallback(const FConsoleVariableDelegate & Callback)
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214383"></a>

## IConsoleVariable::ClearOnChangedCallback

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 692 · function

```
void IConsoleVariable::ClearOnChangedCallback()
```

AST · строки 692–692

```
692 Пустое тело функции.
```

<a id="sym-1214384"></a>

## IConsoleVariable::OnChangedDelegate

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 694 · prototype

```
FConsoleVariableMulticastDelegate & IConsoleVariable::OnChangedDelegate()
```

Явное объявление · строки 694–694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214385"></a>

## IConsoleVariable::GetDefaultValue

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 699 · prototype

```
FString IConsoleVariable::GetDefaultValue()
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214386"></a>

## IConsoleVariable::GetPlatformValueVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 707 · prototype

```
TSharedPtr<IConsoleVariable> IConsoleVariable::GetPlatformValueVariable(FName PlatformName,const FString & DeviceProfileName=FString ())
```

Явное объявление · строки 707–707

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214387"></a>

## IConsoleVariable::HasPlatformValueVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 712 · prototype

```
bool IConsoleVariable::HasPlatformValueVariable(FName PlatformName,const FString & DeviceProfileName=FString ())
```

Явное объявление · строки 712–712

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214388"></a>

## IConsoleVariable::ClearPlatformVariables

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 718 · function

```
void IConsoleVariable::ClearPlatformVariables(FName PlatformName=NAME_None)
```

AST · строки 718–720

```
719 Пустое тело функции.
```

<a id="sym-1214389"></a>

## IConsoleVariable::LogHistory

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 727 · prototype

```
void IConsoleVariable::LogHistory(FOutputDevice & Ar)
```

Явное объявление · строки 727–727

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214390"></a>

## IConsoleVariable::GetHistorySize

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 732 · prototype

```
SIZE_T IConsoleVariable::GetHistorySize()
```

Явное объявление · строки 732–732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214391"></a>

## IConsoleVariable::Set

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 737 · function

```
void IConsoleVariable::Set(const TCHAR * InValue,const FSetContext & Context)
```

AST · строки 737–740

```
739 Вызывает Set(InValue, this->ResolveContext(Context))
```

<a id="sym-1214392"></a>

## IConsoleVariable::Set

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 743 · function

```
void IConsoleVariable::Set(bool InValue,const FSetContext & Context)
```

AST · строки 743–750

```
749 Вызывает Set(InValue ? TEXT("1") : TEXT("0"), Context)
```

<a id="sym-1214393"></a>

## IConsoleVariable::Set

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 752 · function

```
void IConsoleVariable::Set(int32 InValue,const FSetContext & Context)
```

AST · строки 752–756

```
755 Вызывает Set(*FString::Printf(TEXT("%d"), InValue), Context)
```

<a id="sym-1214394"></a>

## IConsoleVariable::Set

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 758 · function

```
void IConsoleVariable::Set(float InValue,const FSetContext & Context)
```

AST · строки 758–762

```
761 Вызывает Set(*FString::Printf(TEXT("%g"), InValue), Context)
```

<a id="sym-1214395"></a>

## IConsoleVariable::Set

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 766 · function

```
void IConsoleVariable::Set(T Value,EConsoleVariableFlags Flags=ECVF_SetByCode,FName Tag=NAME_None)
```

AST · строки 766–769

```
768 Вызывает Set(Value, FSetContext(Flags, Tag))
```

<a id="sym-1214396"></a>

## IConsoleVariable::SetWithCurrentPriority

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 772 · function

```
void IConsoleVariable::SetWithCurrentPriority(T Value,FName Tag=NAME_None,EConsoleVariableFlags MaxPriority=ECVF_SetByConsole,EConsoleVariableFlags MinPriority=SETBY_ERROR)
```

AST с фрагментами · строки 772–787

```
778 Вызывает checkf(MinPriority <= MaxPriority, TEXT("MinPriority must be <= MaxPriority"))
779 Объявляет — FSetContext Context;
780 Записывает в Context.Tag значение Tag
781 Записывает в Context.PriorityMode значение FSetContext::EPriorityMode::ReplaceCurrent
782 Записывает в Context.MinPriority значение MinPriority
783 Записывает в Context.MaxPriority значение MaxPriority
784 Объявляет — EConsoleVariableFlags CurFlags = (EConsoleVariableFlags)(GetFlags() & ECVF_SetByMask);
785 Записывает в Context.Flags значение CurFlags
786 Вызывает Set(Value, Context)
```

<a id="sym-1214397"></a>

## IConsoleVariable::ReplaceCurrentPriorityAndTag

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 790 · function

```
void IConsoleVariable::ReplaceCurrentPriorityAndTag(T InValue,EConsoleVariableFlags MaxPriority=ECVF_SetByConsole,EConsoleVariableFlags MinPriority=SETBY_ERROR)
```

AST с фрагментами · строки 790–804

```
795 Вызывает checkf(MinPriority <= MaxPriority, TEXT("MinPriority must be <= MaxPriority"))
796 Объявляет — FSetContext Context;
797 Записывает в Context.TagMode значение FSetContext::ETagMode::ReplaceCurrent
798 Записывает в Context.PriorityMode значение FSetContext::EPriorityMode::ReplaceCurrent
799 Записывает в Context.MinPriority значение MinPriority
800 Записывает в Context.MaxPriority значение MaxPriority
801 Объявляет — EConsoleVariableFlags CurFlags = (EConsoleVariableFlags)(GetFlags() & ECVF_SetByMask);
802 Записывает в Context.Flags значение CurFlags
803 Вызывает Set(InValue, Context)
```

<a id="sym-1214398"></a>

## IConsoleCommand::Execute

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 821 · prototype

```
bool IConsoleCommand::Execute(const TArray<FString> & Args,UWorld * InWorld,class FOutputDevice & OutputDevice)
```

Явное объявление · строки 821–821

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214399"></a>

## IConsoleThreadPropagation::OnCVarChange

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 829 · prototype

```
void IConsoleThreadPropagation::OnCVarChange(int32 & Dest,int32 NewValue)
```

Явное объявление · строки 829–829

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214400"></a>

## IConsoleThreadPropagation::OnCVarChange

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 830 · prototype

```
void IConsoleThreadPropagation::OnCVarChange(float & Dest,float NewValue)
```

Явное объявление · строки 830–830

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214401"></a>

## IConsoleThreadPropagation::OnCVarChange

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 831 · prototype

```
void IConsoleThreadPropagation::OnCVarChange(bool & Dest,bool NewValue)
```

Явное объявление · строки 831–831

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214402"></a>

## IConsoleThreadPropagation::OnCVarChange

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 832 · prototype

```
void IConsoleThreadPropagation::OnCVarChange(FString & Dest,const FString & NewValue)
```

Явное объявление · строки 832–832

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214403"></a>

## IConsoleThreadPropagation::OnCVarChange

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 833 · prototype

```
void IConsoleThreadPropagation::OnCVarChange(FName & Dest,const FName & NewValue)
```

Явное объявление · строки 833–833

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214404"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 843 · prototype

```
DECLARE_DELEGATE_TwoParams(FConsoleObjectVisitor,const TCHAR *,IConsoleObject *)
```

Явное объявление · строки 843–843

```
Объявляет одноадресный делегат. Аргументы объявления — (FConsoleObjectVisitor,const TCHAR *,IConsoleObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1214405"></a>

## FConsoleVariableSinkHandle::FConsoleVariableSinkHandle

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 852 · function

```
FConsoleVariableSinkHandle::FConsoleVariableSinkHandle()
```

AST · строки 852–854

```
853 Пустое тело функции.
```

<a id="sym-1214406"></a>

## FConsoleVariableSinkHandle::FConsoleVariableSinkHandle

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 856 · function

```
FConsoleVariableSinkHandle::FConsoleVariableSinkHandle(FDelegateHandle InHandle)
```

AST · строки 856–859

```
857 Инициализирует — : Handle(InHandle)
858 Пустое тело функции.
```

<a id="sym-1214407"></a>

## FConsoleVariableSinkHandle::RemoveFromDelegate

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 862 · function

```
void FConsoleVariableSinkHandle::RemoveFromDelegate(MulticastDelegateType & MulticastDelegate)
```

Передаёт управление MulticastDelegate.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 862–865

```
864 Вызывает MulticastDelegate.Remove(Handle)
```

<a id="sym-1214408"></a>

## FConsoleVariableSinkHandle::HasSameHandle

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 868 · function

```
bool FConsoleVariableSinkHandle::HasSameHandle(const DelegateType & Delegate) const
```

AST · строки 868–871

```
870 Возвращает Delegate.GetHandle() == Handle
```

<a id="sym-1214409"></a>

## FConsoleSuggestion::FConsoleSuggestion

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 882 · function

```
FConsoleSuggestion::FConsoleSuggestion(FString InName,FString InHelp)
```

AST · строки 882–885

```
883 Инициализирует — : Name(InName) , Help(InHelp)
885 Пустое тело функции.
```

<a id="sym-1214410"></a>

## FConsoleSuggestion::FConsoleSuggestion

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 887 · function

```
FConsoleSuggestion::FConsoleSuggestion()
```

AST · строки 887–888

```
888 Пустое тело функции.
```

<a id="sym-1214411"></a>

## IConsoleCommandExecutor::~IConsoleCommandExecutor

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 897 · prototype

```
IConsoleCommandExecutor::~IConsoleCommandExecutor()
```

Явное объявление · строки 897–897

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1214412"></a>

## IConsoleCommandExecutor::ModularFeatureName

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 902 · function

```
FName IConsoleCommandExecutor::ModularFeatureName()
```

AST · строки 902–906

```
904 Объявляет — static const FName Name = "ConsoleCommandExecutor";
905 Возвращает Name
```

<a id="sym-1214413"></a>

## IConsoleCommandExecutor::GetName

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 911 · prototype

```
FName IConsoleCommandExecutor::GetName() const
```

Явное объявление · строки 911–911

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214414"></a>

## IConsoleCommandExecutor::GetDisplayName

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 916 · prototype

```
FText IConsoleCommandExecutor::GetDisplayName() const
```

Явное объявление · строки 916–916

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214415"></a>

## IConsoleCommandExecutor::GetDescription

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 921 · prototype

```
FText IConsoleCommandExecutor::GetDescription() const
```

Явное объявление · строки 921–921

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214416"></a>

## IConsoleCommandExecutor::GetHintText

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 926 · prototype

```
FText IConsoleCommandExecutor::GetHintText() const
```

Явное объявление · строки 926–926

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214417"></a>

## IConsoleCommandExecutor::GetSuggestedCompletions

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 931 · prototype

```
void IConsoleCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

Явное объявление · строки 931–931

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214418"></a>

## IConsoleCommandExecutor::GetExecHistory

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 936 · prototype

```
void IConsoleCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

Явное объявление · строки 936–936

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214419"></a>

## IConsoleCommandExecutor::Exec

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 942 · prototype

```
bool IConsoleCommandExecutor::Exec(const TCHAR * Input)
```

Явное объявление · строки 942–942

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214420"></a>

## IConsoleCommandExecutor::AllowHotKeyClose

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 948 · prototype

```
bool IConsoleCommandExecutor::AllowHotKeyClose() const
```

Явное объявление · строки 948–948

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214421"></a>

## IConsoleCommandExecutor::AllowMultiLine

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 953 · prototype

```
bool IConsoleCommandExecutor::AllowMultiLine() const
```

Явное объявление · строки 953–953

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214422"></a>

## IConsoleCommandExecutor::GetHotKey

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 958 · prototype

```
struct:FInputChord IConsoleCommandExecutor::GetHotKey() const
```

Явное объявление · строки 958–958

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214423"></a>

## IConsoleCommandExecutor::GetIterateExecutorHotKey

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 963 · prototype

```
struct:FInputChord IConsoleCommandExecutor::GetIterateExecutorHotKey() const
```

Явное объявление · строки 963–963

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214424"></a>

## IConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 978 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariable(const TCHAR * Name,bool DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 978–978

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214425"></a>

## IConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 985 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariable(const TCHAR * Name,int32 DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 985–985

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214426"></a>

## IConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 992 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariable(const TCHAR * Name,float DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 992–992

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214427"></a>

## IConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 999 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariable(const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 999–999

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214428"></a>

## IConsoleManager::RegisterConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1006 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariable(const TCHAR * Name,const FString & DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1006–1006

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214429"></a>

## IConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1013 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,bool & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1013–1013

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214430"></a>

## IConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1020 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,int32 & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1020–1020

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214431"></a>

## IConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1027 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,float & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1027–1027

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214432"></a>

## IConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1034 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,FString & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1034–1034

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214433"></a>

## IConsoleManager::RegisterConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1041 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariableRef(const TCHAR * Name,FName & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1041–1041

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214434"></a>

## IConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1055 · prototype

```
IConsoleVariable * IConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,int32 DefaultValue,TFunction<int32 ()> Getter,TFunction<void (const int32 &)> Setter,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1055–1055

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214435"></a>

## IConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1060 · prototype

```
IConsoleVariable * IConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,float DefaultValue,TFunction<float ()> Getter,TFunction<void (const float &)> Setter,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1060–1060

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214436"></a>

## IConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1065 · prototype

```
IConsoleVariable * IConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,bool DefaultValue,TFunction<bool ()> Getter,TFunction<void (const bool &)> Setter,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1065–1065

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214437"></a>

## IConsoleManager::RegisterDelegatedConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1070 · prototype

```
IConsoleVariable * IConsoleManager::RegisterDelegatedConsoleVariable(const TCHAR * Name,const FString & DefaultValue,TFunction<FString ()> Getter,TFunction<void (const FString &)> Setter,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1070–1070

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214438"></a>

## IConsoleManager::RegisterConsoleVariableBitRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1085 · prototype

```
IConsoleVariable * IConsoleManager::RegisterConsoleVariableBitRef(const TCHAR * CVarName,const TCHAR * FlagName,uint32 BitNumber,uint8 * Force0MaskPtr,uint8 * Force1MaskPtr,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1085–1085

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214439"></a>

## IConsoleManager::CallAllConsoleVariableSinks

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1097 · prototype

```
void IConsoleManager::CallAllConsoleVariableSinks()
```

Явное объявление · строки 1097–1097

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214440"></a>

## IConsoleManager::RegisterConsoleVariableSink_Handle

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1103 · prototype

```
FConsoleVariableSinkHandle IConsoleManager::RegisterConsoleVariableSink_Handle(const FConsoleCommandDelegate & Command)
```

Явное объявление · строки 1103–1103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214441"></a>

## IConsoleManager::UnregisterConsoleVariableSink_Handle

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1109 · prototype

```
void IConsoleManager::UnregisterConsoleVariableSink_Handle(FConsoleVariableSinkHandle Handle)
```

Явное объявление · строки 1109–1109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214442"></a>

## IConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1121 · prototype

```
IConsoleCommand * IConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandDelegate & Command,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1121–1121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214443"></a>

## IConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1131 · prototype

```
IConsoleCommand * IConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsDelegate & Command,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1131–1131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214444"></a>

## IConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1141 · prototype

```
IConsoleCommand * IConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1141–1141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214445"></a>

## IConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1151 · prototype

```
IConsoleCommand * IConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldAndArgsDelegate & Command,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1151–1151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214446"></a>

## IConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1161 · prototype

```
IConsoleCommand * IConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1161–1161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214447"></a>

## IConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1171 · prototype

```
IConsoleCommand * IConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1171–1171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214448"></a>

## IConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1181 · prototype

```
IConsoleCommand * IConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

Явное объявление · строки 1181–1181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214449"></a>

## IConsoleManager::RegisterConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1190 · prototype

```
IConsoleCommand * IConsoleManager::RegisterConsoleCommand(const TCHAR * Name,const TCHAR * Help,uint32 Flags=(uint32)ECVF_Default)
```

Явное объявление · строки 1190–1190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214450"></a>

## IConsoleManager::UnregisterConsoleObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1198 · prototype

```
void IConsoleManager::UnregisterConsoleObject(IConsoleObject * ConsoleObject,bool bKeepState=true)
```

Явное объявление · строки 1198–1198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214451"></a>

## IConsoleManager::UnregisterConsoleObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1206 · prototype

```
void IConsoleManager::UnregisterConsoleObject(const TCHAR * Name,bool bKeepState=true)
```

Явное объявление · строки 1206–1206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214452"></a>

## IConsoleManager::FindConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1213 · prototype

```
IConsoleVariable * IConsoleManager::FindConsoleVariable(const TCHAR * Name,bool bTrackFrequentCalls=true) const
```

Явное объявление · строки 1213–1213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214453"></a>

## IConsoleManager::FindConsoleObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1220 · prototype

```
IConsoleObject * IConsoleManager::FindConsoleObject(const TCHAR * Name,bool bTrackFrequentCalls=true) const
```

Явное объявление · строки 1220–1220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214454"></a>

## IConsoleManager::FindConsoleObjectName

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1227 · prototype

```
FString IConsoleManager::FindConsoleObjectName(const IConsoleObject * Obj) const
```

Явное объявление · строки 1227–1227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214455"></a>

## IConsoleManager::FindTConsoleVariableDataBool

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1234 · function

```
TConsoleVariableData<bool> * IConsoleManager::FindTConsoleVariableDataBool(const TCHAR * Name) const
```

AST · строки 1234–1239

```
1236 Объявляет — IConsoleVariable* P = FindConsoleVariable(Name);
1238 Возвращает P ? P->AsVariableBool() : 0
```

<a id="sym-1214456"></a>

## IConsoleManager::FindTConsoleVariableDataInt

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1246 · function

```
TConsoleVariableData<int32> * IConsoleManager::FindTConsoleVariableDataInt(const TCHAR * Name) const
```

AST · строки 1246–1251

```
1248 Объявляет — IConsoleVariable* P = FindConsoleVariable(Name);
1250 Возвращает P ? P->AsVariableInt() : 0
```

<a id="sym-1214457"></a>

## IConsoleManager::FindTConsoleVariableDataFloat

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1258 · function

```
TConsoleVariableData<float> * IConsoleManager::FindTConsoleVariableDataFloat(const TCHAR * Name) const
```

AST · строки 1258–1263

```
1260 Объявляет — IConsoleVariable* P = FindConsoleVariable(Name);
1262 Возвращает P ? P->AsVariableFloat() : 0
```

<a id="sym-1214458"></a>

## IConsoleManager::FindTConsoleVariableDataString

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1270 · function

```
TConsoleVariableData<FString> * IConsoleManager::FindTConsoleVariableDataString(const TCHAR * Name) const
```

AST · строки 1270–1275

```
1272 Объявляет — IConsoleVariable* P = FindConsoleVariable(Name);
1274 Возвращает P ? P->AsVariableString() : 0
```

<a id="sym-1214459"></a>

## IConsoleManager::ForEachConsoleObjectThatStartsWith

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1283 · prototype

```
void IConsoleManager::ForEachConsoleObjectThatStartsWith(const FConsoleObjectVisitor & Visitor,const TCHAR * ThatStartsWith=TEXT ("")) const
```

Явное объявление · строки 1283–1283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214460"></a>

## IConsoleManager::ForEachConsoleObjectThatContains

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1290 · prototype

```
void IConsoleManager::ForEachConsoleObjectThatContains(const FConsoleObjectVisitor & Visitor,const TCHAR * ThatContains) const
```

Явное объявление · строки 1290–1290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214461"></a>

## IConsoleManager::ProcessUserConsoleInput

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1303 · prototype

```
bool IConsoleManager::ProcessUserConsoleInput(const TCHAR * Input,FOutputDevice & Ar,UWorld * InWorld)
```

Явное объявление · строки 1303–1303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214462"></a>

## IConsoleManager::AddConsoleHistoryEntry

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1308 · prototype

```
void IConsoleManager::AddConsoleHistoryEntry(const TCHAR * Key,const TCHAR * Input)
```

Явное объявление · строки 1308–1308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214463"></a>

## IConsoleManager::GetConsoleHistory

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1312 · prototype

```
void IConsoleManager::GetConsoleHistory(const TCHAR * Key,TArray<FString> & Out)
```

Явное объявление · строки 1312–1312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214464"></a>

## IConsoleManager::IsNameRegistered

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1318 · prototype

```
bool IConsoleManager::IsNameRegistered(const TCHAR * Name) const
```

Явное объявление · строки 1318–1318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214465"></a>

## IConsoleManager::RegisterThreadPropagation

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1322 · prototype

```
void IConsoleManager::RegisterThreadPropagation(uint32 ThreadId=0,IConsoleThreadPropagation * InCallback=0)
```

Явное объявление · строки 1322–1322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214466"></a>

## IConsoleManager::Get

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1325 · function

```
IConsoleManager & IConsoleManager::Get()
```

Границы Ctags · строки 1325–1333

```
1327 Если (!Singleton)
1329   Вызывает SetupSingleton()
1330   Вызывает check(Singleton != nullptr)
1332 Возвращает *Singleton
```

<a id="sym-1214467"></a>

## IConsoleManager::VisitPlatformCVarsForEmulation

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1345 · prototype

```
bool IConsoleManager::VisitPlatformCVarsForEmulation(FName PlatformName,const FString & DeviceProfileName,TFunctionRef<void (const FString & CVarName,const FString & CVarValue,EConsoleVariableFlags SetBy)> Visit)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191744)

Комментарий исходника

```
Walks over the best set of ini sections for another platform that can be used to emulate cvars as the platform
will have set
It also won't include any UserSettings

@param PlatformName The platform name (the ini name, so Windows, not Win64)
@param DeviceProfileName If this is non-empty, the given deviceprofile will be loaded from the platform's inis and inserted into the CVars
@param Visit the callback to run for each CVar found
```

<a id="sym-1214468"></a>

## IConsoleManager::LoadAllPlatformCVars

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1351 · prototype

```
void IConsoleManager::LoadAllPlatformCVars(FName PlatformName,const FString & DeviceProfileName=FString ())
```

Явное объявление · строки 1351–1351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214469"></a>

## IConsoleManager::PreviewPlatformCVars

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1357 · prototype

```
void IConsoleManager::PreviewPlatformCVars(FName PlatformName,const FString & DeviceProfileName,FName PreviewModeTag)
```

Явное объявление · строки 1357–1357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214470"></a>

## IConsoleManager::StompPlatformCVars

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1363 · prototype

```
void IConsoleManager::StompPlatformCVars(FName PlatformName,const FString & DeviceProfileName,FName Tag,EConsoleVariableFlags SetBy,EConsoleVariableFlags RequiredFlags,EConsoleVariableFlags DisallowedFlags)
```

Явное объявление · строки 1363–1363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214471"></a>

## IConsoleManager::ClearAllPlatformCVars

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1369 · prototype

```
void IConsoleManager::ClearAllPlatformCVars(FName PlatformName=NAME_None,const FString & DeviceProfileName=FString ())
```

Явное объявление · строки 1369–1369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214472"></a>

## IConsoleManager::UnsetAllConsoleVariablesWithTag

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1378 · prototype

```
void IConsoleManager::UnsetAllConsoleVariablesWithTag(FName Tag,EConsoleVariableFlags Priority=ECVF_SetByMask)
```

Явное объявление · строки 1378–1378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214473"></a>

## IConsoleManager::BatchUpdateTag

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1383 · prototype

```
void IConsoleManager::BatchUpdateTag(FName Tag,const TMap<FName,FString> & CVarsAndValues)
```

Явное объявление · строки 1383–1383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214474"></a>

## IConsoleManager::OnCVarUnregistered

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1385 · prototype

```
FConsoleVariableMulticastDelegate & IConsoleManager::OnCVarUnregistered()
```

Явное объявление · строки 1385–1385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214475"></a>

## IConsoleManager::OnConsoleObjectUnregistered

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1386 · prototype

```
FConsoleObjectWithNameMulticastDelegate & IConsoleManager::OnConsoleObjectUnregistered()
```

Явное объявление · строки 1386–1386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214476"></a>

## IConsoleManager::~IConsoleManager

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1389 · prototype

```
IConsoleManager::~IConsoleManager()
```

Явное объявление · строки 1389–1389

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1214477"></a>

## IConsoleManager::SetupSingleton

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1396 · prototype

```
void IConsoleManager::SetupSingleton()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191974)

Комментарий исходника

```
Function to create the singleton *
```

<a id="sym-1214478"></a>

## TGuardConsoleVariable::TGuardConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1411 · function

```
TGuardConsoleVariable::TGuardConsoleVariable(const TCHAR * ConsoleVariableName,const T & NewValue,EConsoleVariableFlags Flags=ECVF_SetByCode,FName Tag=NAME_None)
```

AST · строки 1411–1415

```
1412 Инициализирует — : TGuardConsoleVariable(IConsoleManager::Get().FindConsoleVariable(ConsoleVariableName), NewValue, Flags, Tag)
1414 Вызывает ensureMsgf(ConsoleVariable, TEXT("TGuardConsoleVariable: Trying to set console variable \"%s\" but it doesn't exist"), ConsoleVariableName)
```

<a id="sym-1214479"></a>

## TGuardConsoleVariable::TGuardConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1417 · function

```
TGuardConsoleVariable::TGuardConsoleVariable(IConsoleVariable * ConsoleVariable,const T & NewValue,EConsoleVariableFlags Flags=ECVF_SetByCode,FName Tag=NAME_None)
```

AST · строки 1417–1426

```
1418 Инициализирует — : ConsoleVariable(ConsoleVariable) , SetContext(Flags, Tag)
1421 Если (ConsoleVariable)
1423   Вызывает ConsoleVariable->GetValue(PreviousValue)
1424   Вызывает ConsoleVariable->Set(NewValue, SetContext)
```

<a id="sym-1214480"></a>

## TGuardConsoleVariable::TGuardConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1428 · prototype

```
TGuardConsoleVariable::TGuardConsoleVariable(const TGuardConsoleVariable &)
```

Явное объявление · строки 1428–1428

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1214481"></a>

## TGuardConsoleVariable::TGuardConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1430 · function

```
TGuardConsoleVariable::TGuardConsoleVariable(TGuardConsoleVariable && Right)
```

AST · строки 1430–1435

```
1431 Инициализирует — : PreviousValue(::MoveTemp(Right.PreviousValue)) , ConsoleVariable(Right.ConsoleVariable)
1434 Записывает в Right.ConsoleVariable значение nullptr
```

<a id="sym-1214482"></a>

## TGuardConsoleVariable::operator =

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1437 · prototype

```
TGuardConsoleVariable & TGuardConsoleVariable::operator =(const TGuardConsoleVariable &)
```

Явное объявление · строки 1437–1437

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1214483"></a>

## TGuardConsoleVariable::operator =

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1439 · prototype

```
TGuardConsoleVariable & TGuardConsoleVariable::operator =(TGuardConsoleVariable &&)
```

Явное объявление · строки 1439–1439

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1214484"></a>

## TGuardConsoleVariable::~TGuardConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1441 · function

```
TGuardConsoleVariable::~TGuardConsoleVariable()
```

AST · строки 1441–1447

```
1443 Если (ConsoleVariable)
1445   Вызывает ConsoleVariable->Set(PreviousValue, SetContext)
```

<a id="sym-1214485"></a>

## FAutoConsoleVariableSink::FAutoConsoleVariableSink

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1457 · function

```
FAutoConsoleVariableSink::FAutoConsoleVariableSink(FConsoleCommandDelegate && InCommand)
```

AST · строки 1457–1461

```
1458 Инициализирует — : Command(MoveTemp(InCommand))
1460 Записывает в Handle значение IConsoleManager::Get().RegisterConsoleVariableSink_Handle(Command)
```

<a id="sym-1214486"></a>

## FAutoConsoleVariableSink::FAutoConsoleVariableSink

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1464 · function

```
FAutoConsoleVariableSink::FAutoConsoleVariableSink(const FConsoleCommandDelegate & InCommand)
```

AST · строки 1464–1468

```
1465 Инициализирует — : Command(InCommand)
1467 Записывает в Handle значение IConsoleManager::Get().RegisterConsoleVariableSink_Handle(Command)
```

<a id="sym-1214487"></a>

## FAutoConsoleVariableSink::~FAutoConsoleVariableSink

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1470 · prototype

```
FAutoConsoleVariableSink::~FAutoConsoleVariableSink()
```

Явное объявление · строки 1470–1470

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1214488"></a>

## FAutoConsoleObject::FAutoConsoleObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1484 · function

```
FAutoConsoleObject::FAutoConsoleObject(IConsoleObject * InTarget)
```

AST · строки 1484–1500

```
1485 Инициализирует — : Target(InTarget)
1487 Вызывает check(Target)
1488 Если (Target->TestFlags(ECVF_GeneralShaderChange))
1490   Вызывает AccessGeneralShaderChangeCvars().Add(this)
1492 Иначе
1492   Если (Target->TestFlags(ECVF_MobileShaderChange))
1494     Вызывает AccessMobileShaderChangeCvars().Add(this)
1496   Иначе
1496     Если (Target->TestFlags(ECVF_DesktopShaderChange))
1498       Вызывает AccessDesktopShaderChangeCvars().Add(this)
```

<a id="sym-1214489"></a>

## FAutoConsoleObject::~FAutoConsoleObject

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1503 · function

```
FAutoConsoleObject::~FAutoConsoleObject()
```

AST · строки 1503–1511

```
1505 Ветка препроцессора — #if UE_MERGED_MODULES
1506   Объявляет — const bool bKeepCVarObject = false;
1507   Ветка препроцессора — #else
1508     Объявляет — const bool bKeepCVarObject = true;
1510 Вызывает IConsoleManager::Get().UnregisterConsoleObject(Target, bKeepCVarObject)
```

<a id="sym-1214490"></a>

## FAutoConsoleObject::AccessGeneralShaderChangeCvars

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1513 · prototype

```
TArray<const FAutoConsoleObject * > & FAutoConsoleObject::AccessGeneralShaderChangeCvars()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191715)

<a id="sym-1214491"></a>

## FAutoConsoleObject::AccessMobileShaderChangeCvars

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1514 · prototype

```
TArray<const FAutoConsoleObject * > & FAutoConsoleObject::AccessMobileShaderChangeCvars()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191716)

<a id="sym-1214492"></a>

## FAutoConsoleObject::AccessDesktopShaderChangeCvars

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1515 · prototype

```
TArray<const FAutoConsoleObject * > & FAutoConsoleObject::AccessDesktopShaderChangeCvars()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191717)

<a id="sym-1214493"></a>

## FAutoConsoleObject::AsVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1518 · function

```
IConsoleVariable * FAutoConsoleObject::AsVariable()
```

AST · строки 1518–1522

```
1520 Вызывает checkSlow(Target->AsVariable())
1521 Возвращает static_cast<IConsoleVariable*>(Target)
```

<a id="sym-1214494"></a>

## FAutoConsoleObject::AsVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1524 · function

```
const IConsoleVariable * FAutoConsoleObject::AsVariable() const
```

AST · строки 1524–1528

```
1526 Вызывает checkSlow(Target->AsVariable())
1527 Возвращает static_cast<const IConsoleVariable*>(Target)
```

<a id="sym-1214495"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1541 · prototype

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,bool DefaultValue,const TCHAR * Help)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192091)

<a id="sym-1214496"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1542 · prototype

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,int32 DefaultValue,const TCHAR * Help)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192092)

<a id="sym-1214497"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1543 · prototype

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,float DefaultValue,const TCHAR * Help)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192093)

<a id="sym-1214498"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1544 · prototype

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192094)

<a id="sym-1214499"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1545 · prototype

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,bool DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192095)

<a id="sym-1214500"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1546 · prototype

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,int32 DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192096)

<a id="sym-1214501"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1547 · prototype

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,float DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192097)

<a id="sym-1214502"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1548 · prototype

```
FAutoConsoleVariable::FAutoConsoleVariable(uint32 Flags,const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192098)

<a id="sym-1214503"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1556 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,bool DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1556–1557

```
1557 Пустое тело функции.
```

<a id="sym-1214504"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1564 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,int32 DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1564–1565

```
1565 Пустое тело функции.
```

<a id="sym-1214505"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1572 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,float DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1572–1573

```
1573 Пустое тело функции.
```

<a id="sym-1214506"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1580 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1580–1581

```
1581 Пустое тело функции.
```

<a id="sym-1214507"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1589 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,bool DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1589–1590

```
1590 Пустое тело функции.
```

<a id="sym-1214508"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1598 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,int32 DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1598–1599

```
1599 Пустое тело функции.
```

<a id="sym-1214509"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1607 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,float DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1607–1608

```
1608 Пустое тело функции.
```

<a id="sym-1214510"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1616 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1616–1617

```
1617 Пустое тело функции.
```

<a id="sym-1214511"></a>

## FAutoConsoleVariable::~FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1619 · function

```
FAutoConsoleVariable::~FAutoConsoleVariable()
```

AST · строки 1619–1619

```
1619 Пустое тело функции.
```

<a id="sym-1214512"></a>

## FAutoConsoleVariable::operator *

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1622 · function

```
UE_FORCEINLINE_HINT IConsoleVariable & FAutoConsoleVariable::operator *()
```

Границы Ctags · строки 1622–1625

```
1624 Возвращает *AsVariable()
```

<a id="sym-1214513"></a>

## FAutoConsoleVariable::operator *

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1626 · function

```
UE_FORCEINLINE_HINT const IConsoleVariable & FAutoConsoleVariable::operator *() const
```

Границы Ctags · строки 1626–1629

```
1628 Возвращает *AsVariable()
```

<a id="sym-1214514"></a>

## FAutoConsoleVariable::operator ->

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1631 · function

```
UE_FORCEINLINE_HINT IConsoleVariable * FAutoConsoleVariable::operator ->()
```

Возвращает результат AsVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1631–1634

```
1633 Возвращает AsVariable()
```

<a id="sym-1214515"></a>

## FAutoConsoleVariable::operator ->

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1635 · function

```
UE_FORCEINLINE_HINT const IConsoleVariable * FAutoConsoleVariable::operator ->() const
```

Возвращает результат AsVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1635–1638

```
1637 Возвращает AsVariable()
```

<a id="sym-1214516"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1644 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,int32 DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1644–1646

```
1645 Пустое тело функции.
```

<a id="sym-1214517"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1648 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,float DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1648–1650

```
1649 Пустое тело функции.
```

<a id="sym-1214518"></a>

## FAutoConsoleVariable::FAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1652 · function

```
FAutoConsoleVariable::FAutoConsoleVariable(const TCHAR * Name,const TCHAR * DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1652–1654

```
1653 Пустое тело функции.
```

<a id="sym-1214519"></a>

## FCVarDisableDeprecationWarningScope::FCVarDisableDeprecationWarningScope

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1682 · prototype

```
FCVarDisableDeprecationWarningScope::FCVarDisableDeprecationWarningScope(bool bInCondition=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192059)

Комментарий исходника

```
if bInCondition is false, the scope does nothing such that it can be conditionally used.
```

<a id="sym-1214520"></a>

## FCVarDisableDeprecationWarningScope::~FCVarDisableDeprecationWarningScope

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1683 · prototype

```
FCVarDisableDeprecationWarningScope::~FCVarDisableDeprecationWarningScope()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192060)

<a id="sym-1214521"></a>

## FCVarDisableDeprecationWarningScope::IsDisabled

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1685 · prototype

```
bool FCVarDisableDeprecationWarningScope::IsDisabled()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192061)

<a id="sym-1214522"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1708 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,int32 & RefValue,const TCHAR * Help)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192099)

<a id="sym-1214523"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1709 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,float & RefValue,const TCHAR * Help)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192101)

<a id="sym-1214524"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1710 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,bool & RefValue,const TCHAR * Help)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192103)

<a id="sym-1214525"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1711 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,FString & RefValue,const TCHAR * Help)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192105)

<a id="sym-1214526"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1712 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,FName & RefValue,const TCHAR * Help)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192107)

<a id="sym-1214527"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1713 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,int32 & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192109)

<a id="sym-1214528"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1714 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,float & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192111)

<a id="sym-1214529"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1715 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,bool & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192113)

<a id="sym-1214530"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1716 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(uint32 Flags,const TCHAR * Name,FString & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192115)

<a id="sym-1214531"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1718 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,int32 & RefValue,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192100)

<a id="sym-1214532"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1719 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,float & RefValue,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192102)

<a id="sym-1214533"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1720 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,bool & RefValue,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192104)

<a id="sym-1214534"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1721 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,FString & RefValue,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192106)

<a id="sym-1214535"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1722 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,FName & RefValue,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192108)

<a id="sym-1214536"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1723 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,int32 & RefValue,const FConsoleVariableDelegate & Callback,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192110)

<a id="sym-1214537"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1724 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,float & RefValue,const FConsoleVariableDelegate & Callback,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192112)

<a id="sym-1214538"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1725 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,bool & RefValue,const FConsoleVariableDelegate & Callback,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192114)

<a id="sym-1214539"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1726 · prototype

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,FString & RefValue,const FConsoleVariableDelegate & Callback,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192116)

<a id="sym-1214540"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1735 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,int32 & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1735–1736

```
1736 Пустое тело функции.
```

<a id="sym-1214541"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1737 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,int32 & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1737–1738

```
1738 Пустое тело функции.
```

<a id="sym-1214542"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1746 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,float & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1746–1747

```
1747 Пустое тело функции.
```

<a id="sym-1214543"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1748 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,float & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1748–1749

```
1749 Пустое тело функции.
```

<a id="sym-1214544"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1757 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,bool & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1757–1758

```
1758 Пустое тело функции.
```

<a id="sym-1214545"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1759 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,bool & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1759–1760

```
1760 Пустое тело функции.
```

<a id="sym-1214546"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1767 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,FString & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1767–1768

```
1768 Пустое тело функции.
```

<a id="sym-1214547"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1769 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,FString & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1769–1770

```
1770 Пустое тело функции.
```

<a id="sym-1214548"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1778 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,FName & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1778–1779

```
1779 Пустое тело функции.
```

<a id="sym-1214549"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1780 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,FName & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1780–1781

```
1781 Пустое тело функции.
```

<a id="sym-1214550"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1790 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,int32 & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1790–1791

```
1791 Пустое тело функции.
```

<a id="sym-1214551"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1792 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,int32 & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1792–1793

```
1793 Пустое тело функции.
```

<a id="sym-1214552"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1802 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,float & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1802–1803

```
1803 Пустое тело функции.
```

<a id="sym-1214553"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1804 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,float & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1804–1805

```
1805 Пустое тело функции.
```

<a id="sym-1214554"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1814 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,bool & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1814–1815

```
1815 Пустое тело функции.
```

<a id="sym-1214555"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1816 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,bool & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1816–1817

```
1817 Пустое тело функции.
```

<a id="sym-1214556"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1826 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,FString & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1826–1827

```
1827 Пустое тело функции.
```

<a id="sym-1214557"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1828 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,FString & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1828–1829

```
1829 Пустое тело функции.
```

<a id="sym-1214558"></a>

## FAutoConsoleVariableRef::~FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1831 · function

```
FAutoConsoleVariableRef::~FAutoConsoleVariableRef()
```

AST · строки 1831–1834

```
1833 Вызывает AsVariable()->ClearOnChangedCallback()
```

<a id="sym-1214559"></a>

## FAutoConsoleVariableRef::operator *

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1837 · function

```
UE_FORCEINLINE_HINT IConsoleVariable & FAutoConsoleVariableRef::operator *()
```

Границы Ctags · строки 1837–1840

```
1839 Возвращает *AsVariable()
```

<a id="sym-1214560"></a>

## FAutoConsoleVariableRef::operator *

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1841 · function

```
UE_FORCEINLINE_HINT const IConsoleVariable & FAutoConsoleVariableRef::operator *() const
```

Границы Ctags · строки 1841–1844

```
1843 Возвращает *AsVariable()
```

<a id="sym-1214561"></a>

## FAutoConsoleVariableRef::operator ->

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1846 · function

```
UE_FORCEINLINE_HINT IConsoleVariable * FAutoConsoleVariableRef::operator ->()
```

Возвращает результат AsVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1846–1849

```
1848 Возвращает AsVariable()
```

<a id="sym-1214562"></a>

## FAutoConsoleVariableRef::operator ->

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1850 · function

```
UE_FORCEINLINE_HINT const IConsoleVariable * FAutoConsoleVariableRef::operator ->() const
```

Возвращает результат AsVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1850–1853

```
1852 Возвращает AsVariable()
```

<a id="sym-1214563"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1859 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,int32 & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1859–1861

```
1860 Пустое тело функции.
```

<a id="sym-1214564"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1863 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,float & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1863–1865

```
1864 Пустое тело функции.
```

<a id="sym-1214565"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1867 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,bool & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1867–1869

```
1868 Пустое тело функции.
```

<a id="sym-1214566"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1871 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,FString & RefValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 1871–1873

```
1872 Пустое тело функции.
```

<a id="sym-1214567"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1875 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,int32 & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1875–1877

```
1876 Пустое тело функции.
```

<a id="sym-1214568"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1879 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,float & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1879–1881

```
1880 Пустое тело функции.
```

<a id="sym-1214569"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1883 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,bool & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1883–1885

```
1884 Пустое тело функции.
```

<a id="sym-1214570"></a>

## FAutoConsoleVariableRef::FAutoConsoleVariableRef

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1887 · function

```
FAutoConsoleVariableRef::FAutoConsoleVariableRef(const TCHAR * Name,FString & RefValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 1887–1889

```
1888 Пустое тело функции.
```

<a id="sym-1214571"></a>

## TConsoleVariableData::TConsoleVariableData

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1902 · function

```
TConsoleVariableData::TConsoleVariableData(const T DefaultValue)
```

AST · строки 1902–1908

```
1904 Цикл — for(uint32 i = 0; i < UE_ARRAY_COUNT(ShadowedValue); ++i)
1906   Записывает в ShadowedValue[i] значение DefaultValue
```

<a id="sym-1214572"></a>

## TConsoleVariableData::GetValueOnGameThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1911 · function

```
T TConsoleVariableData::GetValueOnGameThread() const
```

AST · строки 1911–1917

```
1913 Вызывает UE::AccessDetection::ReportAccess(UE::AccessDetection::EType::CVar)
1915 Вызывает cvarCheckCode(ensure(GetShadowIndex() == 0))
1916 Возвращает ShadowedValue[0]
```

<a id="sym-1214573"></a>

## TConsoleVariableData::GetValueOnRenderThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1920 · function

```
T TConsoleVariableData::GetValueOnRenderThread() const
```

AST · строки 1920–1928

```
1922 Вызывает UE::AccessDetection::ReportAccess(UE::AccessDetection::EType::CVar)
1923 Ветка препроцессора — #if !defined(__clang__) // @todo Mac: figure out how to make this compile
1925   Вызывает cvarCheckCode(ensure(IsInParallelRenderingThread()))
1927 Возвращает ShadowedValue[1]
```

<a id="sym-1214574"></a>

## TConsoleVariableData::GetValueOnAnyThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1931 · function

```
T TConsoleVariableData::GetValueOnAnyThread(bool bForceGameThread=false) const
```

AST · строки 1931–1935

```
1933 Вызывает UE::AccessDetection::ReportAccess(UE::AccessDetection::EType::CVar)
1934 Возвращает ShadowedValue[GetShadowIndex(bForceGameThread)]
```

<a id="sym-1214575"></a>

## TConsoleVariableData::GetShadowIndex

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1943 · function

```
uint32 TConsoleVariableData::GetShadowIndex(bool bForceGameThread=false)
```

AST · строки 1943–1951

```
1945 Если (bForceGameThread)
1947   Вызывает cvarCheckCode(ensure(!IsInActualRenderingThread()))
1948   Возвращает 0
1950 Возвращает IsInParallelGameThread() || IsInGameThread() ? 0 : 1
```

<a id="sym-1214576"></a>

## TConsoleVariableData::GetReferenceOnAnyThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1954 · function

```
T & TConsoleVariableData::GetReferenceOnAnyThread(bool bForceGameThread=false)
```

Границы Ctags · строки 1954–1958

```
1956 Вызывает UE::AccessDetection::ReportAccess(UE::AccessDetection::EType::CVar)
1957 Возвращает ShadowedValue[GetShadowIndex(bForceGameThread)]
```

<a id="sym-1214577"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1971 · function

```
FORCENOINLINE TAutoConsoleVariable::TAutoConsoleVariable(uint32 Flags,const TCHAR * Name,const T & DefaultValue,const TCHAR * Help)
```

Границы Ctags · строки 1971–1974

```
1973 Пустое тело функции.
```

<a id="sym-1214578"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1976 · prototype

```
TAutoConsoleVariable::TAutoConsoleVariable(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const T & DefaultValue,uint32 Flags)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192065)

<a id="sym-1214579"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1978 · function

```
FORCENOINLINE TAutoConsoleVariable::TAutoConsoleVariable(uint32 Flags,const TCHAR * Name,const T & DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback)
```

AST · строки 1978–1982

```
1981 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1214580"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1984 · function

```
FORCENOINLINE TAutoConsoleVariable::TAutoConsoleVariable(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const T & DefaultValue,const FConsoleVariableDelegate & Callback,uint32 Flags)
```

AST · строки 1984–1988

```
1987 Вызывает AsVariable()->SetOnChangedCallback(Callback)
```

<a id="sym-1214581"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1990 · function

```
FORCENOINLINE TAutoConsoleVariable::TAutoConsoleVariable(uint32 Flags,const TCHAR * Name,const T & DefaultValue,TFunction<T ()> Getter,TFunction<void (const T &)> Setter,const TCHAR * Help)
```

Границы Ctags · строки 1990–1993

```
1992 Пустое тело функции.
```

<a id="sym-1214582"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 1997 · function

```
TAutoConsoleVariable::TAutoConsoleVariable(IConsoleVariable * ExistingObject)
```

AST · строки 1997–2020

```
1998 Инициализирует — : FAutoConsoleObject(ExistingObject)
2000 Если (std::is_same_v<T, bool>)
2002   Записывает в Ref значение AsVariable()->AsVariableBool()
2004 Иначе
2004   Если (std::is_same_v<T, int32>)
2006     Записывает в Ref значение AsVariable()->AsVariableInt()
2008   Иначе
2008     Если (std::is_same_v<T, float>)
2010       Записывает в Ref значение AsVariable()->AsVariableFloat()
2012     Иначе
2012       Если (std::is_same_v<T, FString>)
2014         Записывает в Ref значение AsVariable()->AsVariableString()
2016       Иначе
2018         Операция — static_assert(sizeof(T) == 0, "Not supported");
```

<a id="sym-1214583"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2028 · function

```
TAutoConsoleVariable::TAutoConsoleVariable(const TCHAR * Name,const T & DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 2028–2031

```
2030 Пустое тело функции.
```

<a id="sym-1214584"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2033 · function

```
TAutoConsoleVariable::TAutoConsoleVariable(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const T & DefaultValue,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 2033–2036

```
2035 Пустое тело функции.
```

<a id="sym-1214585"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2045 · function

```
TAutoConsoleVariable::TAutoConsoleVariable(const TCHAR * Name,const T & DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 2045–2048

```
2047 Пустое тело функции.
```

<a id="sym-1214586"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2050 · function

```
TAutoConsoleVariable::TAutoConsoleVariable(const FCVarDeprecationArgs & DeprecationArgs,const TCHAR * Name,const T & DefaultValue,const TCHAR * Help,const FConsoleVariableDelegate & Callback,uint32 Flags=ECVF_Default)
```

AST · строки 2050–2053

```
2052 Пустое тело функции.
```

<a id="sym-1214587"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2067 · function

```
TAutoConsoleVariable::TAutoConsoleVariable(const TCHAR * Name,const T & DefaultValue,TFunction<T ()> Getter,TFunction<void (const T &)> Setter,const TCHAR * Help,uint32 Flags=ECVF_Default)
```

AST · строки 2067–2070

```
2069 Пустое тело функции.
```

<a id="sym-1214588"></a>

## TAutoConsoleVariable::~TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2072 · function

```
TAutoConsoleVariable::~TAutoConsoleVariable()
```

AST · строки 2072–2075

```
2074 Вызывает AsVariable()->ClearOnChangedCallback()
```

<a id="sym-1214589"></a>

## TAutoConsoleVariable::GetValueOnGameThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2077 · function

```
T TAutoConsoleVariable::GetValueOnGameThread() const
```

AST · строки 2077–2086

```
2079 Если (Ref)
2081   Возвращает Ref->GetValueOnGameThread()
2083 Объявляет — T Result;
2084 Вызывает AsVariable()->GetValue(Result)
2085 Возвращает Result
```

<a id="sym-1214590"></a>

## TAutoConsoleVariable::GetValueOnRenderThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2088 · function

```
T TAutoConsoleVariable::GetValueOnRenderThread() const
```

AST · строки 2088–2097

```
2090 Если (Ref)
2092   Возвращает Ref->GetValueOnRenderThread()
2094 Объявляет — T Result;
2095 Вызывает AsVariable()->GetValue(Result)
2096 Возвращает Result
```

<a id="sym-1214591"></a>

## TAutoConsoleVariable::GetValueOnAnyThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2099 · function

```
T TAutoConsoleVariable::GetValueOnAnyThread(bool bForceGameThread=false) const
```

AST · строки 2099–2108

```
2101 Если (Ref)
2103   Возвращает Ref->GetValueOnAnyThread(bForceGameThread)
2105 Объявляет — T Result;
2106 Вызывает AsVariable()->GetValue(Result)
2107 Возвращает Result
```

<a id="sym-1214592"></a>

## TAutoConsoleVariable::operator *

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2111 · function

```
UE_FORCEINLINE_HINT IConsoleVariable & TAutoConsoleVariable::operator *()
```

Границы Ctags · строки 2111–2114

```
2113 Возвращает *AsVariable()
```

<a id="sym-1214593"></a>

## TAutoConsoleVariable::operator *

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2115 · function

```
UE_FORCEINLINE_HINT const IConsoleVariable & TAutoConsoleVariable::operator *() const
```

Границы Ctags · строки 2115–2118

```
2117 Возвращает *AsVariable()
```

<a id="sym-1214594"></a>

## TAutoConsoleVariable::operator ->

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2120 · function

```
UE_FORCEINLINE_HINT IConsoleVariable * TAutoConsoleVariable::operator ->()
```

Возвращает результат AsVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2120–2123

```
2122 Возвращает AsVariable()
```

<a id="sym-1214595"></a>

## TAutoConsoleVariable::operator ->

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2124 · function

```
UE_FORCEINLINE_HINT const IConsoleVariable * TAutoConsoleVariable::operator ->() const
```

Возвращает результат AsVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2124–2127

```
2126 Возвращает AsVariable()
```

<a id="sym-1214596"></a>

## TAutoConsoleVariable::TAutoConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2137 · function

```
TAutoConsoleVariable::TAutoConsoleVariable(const TCHAR * Name,const T & DefaultValue,const TCHAR * InHelp,uint32 InFlags=ECVF_Default)
```

AST · строки 2137–2140

```
2138 Инициализирует — : Value(DefaultValue), Flags((EConsoleVariableFlags)InFlags)
2139 Пустое тело функции.
```

<a id="sym-1214597"></a>

## TAutoConsoleVariable::GetValueOnGameThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2142 · function

```
T TAutoConsoleVariable::GetValueOnGameThread() const
```

Возвращает результат Value.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2142–2145

```
2144 Возвращает Value.GetValueOnGameThread()
```

<a id="sym-1214598"></a>

## TAutoConsoleVariable::GetValueOnRenderThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2147 · function

```
T TAutoConsoleVariable::GetValueOnRenderThread() const
```

Возвращает результат Value.GetValueOnRenderThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2147–2150

```
2149 Возвращает Value.GetValueOnRenderThread()
```

<a id="sym-1214599"></a>

## TAutoConsoleVariable::GetValueOnAnyThread

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2152 · function

```
T TAutoConsoleVariable::GetValueOnAnyThread(bool bForceGameThread=false) const
```

Возвращает результат Value.GetValueOnAnyThread с аргументами bForceGameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2152–2155

```
2154 Возвращает Value.GetValueOnAnyThread(bForceGameThread)
```

<a id="sym-1214600"></a>

## TAutoConsoleVariable::operator *

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2157 · function

```
IConsoleVariable & TAutoConsoleVariable::operator *()
```

Границы Ctags · строки 2157–2160

```
2159 Возвращает *AsVariable()
```

<a id="sym-1214601"></a>

## TAutoConsoleVariable::operator *

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2162 · function

```
const IConsoleVariable & TAutoConsoleVariable::operator *() const
```

Границы Ctags · строки 2162–2165

```
2164 Возвращает *AsVariable()
```

<a id="sym-1214602"></a>

## TAutoConsoleVariable::operator ->

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2167 · function

```
IConsoleVariable * TAutoConsoleVariable::operator ->()
```

Возвращает результат AsVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2167–2170

```
2169 Возвращает AsVariable()
```

<a id="sym-1214603"></a>

## TAutoConsoleVariable::operator ->

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2172 · function

```
const IConsoleVariable * TAutoConsoleVariable::operator ->() const
```

Возвращает результат AsVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2172–2175

```
2174 Возвращает AsVariable()
```

<a id="sym-1214604"></a>

## TAutoConsoleVariable::AsVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2177 · function

```
IConsoleVariable * TAutoConsoleVariable::AsVariable()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2177–2177

```
2177 Возвращает this
```

<a id="sym-1214605"></a>

## TAutoConsoleVariable::AsVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2178 · function

```
const IConsoleVariable * TAutoConsoleVariable::AsVariable() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2178–2178

```
2178 Возвращает this
```

<a id="sym-1214606"></a>

## TAutoConsoleVariable::AsVariableInt

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2180 · function

```
class:TConsoleVariableData * TAutoConsoleVariable::AsVariableInt()
```

AST · строки 2180–2180

```
2180 Возвращает AsImpl<int32>()
```

<a id="sym-1214607"></a>

## TAutoConsoleVariable::AsVariableFloat

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2181 · function

```
class:TConsoleVariableData * TAutoConsoleVariable::AsVariableFloat()
```

AST · строки 2181–2181

```
2181 Возвращает AsImpl<float>()
```

<a id="sym-1214608"></a>

## TAutoConsoleVariable::AsVariableString

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2182 · function

```
class:TConsoleVariableData * TAutoConsoleVariable::AsVariableString()
```

AST · строки 2182–2182

```
2182 Возвращает AsImpl<FString>()
```

<a id="sym-1214609"></a>

## TAutoConsoleVariable::IsVariableInt

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2184 · function

```
bool TAutoConsoleVariable::IsVariableInt() const
```

AST · строки 2184–2184

```
2184 Возвращает std::is_same_v<int32, T>
```

<a id="sym-1214610"></a>

## TAutoConsoleVariable::GetInt

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2185 · function

```
int32 TAutoConsoleVariable::GetInt() const
```

AST · строки 2185–2185

```
2185 Возвращает GetImpl<int32>()
```

<a id="sym-1214611"></a>

## TAutoConsoleVariable::GetFloat

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2186 · function

```
float TAutoConsoleVariable::GetFloat() const
```

AST · строки 2186–2186

```
2186 Возвращает GetImpl<float>()
```

<a id="sym-1214612"></a>

## TAutoConsoleVariable::GetString

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2187 · function

```
FString TAutoConsoleVariable::GetString() const
```

AST · строки 2187–2187

```
2187 Возвращает GetImpl<FString>()
```

<a id="sym-1214613"></a>

## TAutoConsoleVariable::GetBool

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2188 · function

```
bool TAutoConsoleVariable::GetBool() const
```

AST · строки 2188–2188

```
2188 Возвращает GetImpl<bool>()
```

<a id="sym-1214614"></a>

## TAutoConsoleVariable::GetHelp

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2191 · function

```
const TCHAR * TAutoConsoleVariable::GetHelp() const
```

Возвращает результат TEXT с аргументами "NO_CVARS, no help". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2191–2194

```
2193 Возвращает TEXT("NO_CVARS, no help")
```

<a id="sym-1214615"></a>

## TAutoConsoleVariable::SetHelp

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2196 · function

```
void TAutoConsoleVariable::SetHelp(const TCHAR * InHelp)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2196–2199

```
2198 Вызывает check(false)
```

<a id="sym-1214616"></a>

## TAutoConsoleVariable::GetDetailedHelp

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2201 · function

```
FText TAutoConsoleVariable::GetDetailedHelp() const
```

Возвращает результат INVTEXT с аргументами "NO_CVARS, no help". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2201–2204

```
2203 Возвращает INVTEXT("NO_CVARS, no help")
```

<a id="sym-1214617"></a>

## TAutoConsoleVariable::Release

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2207 · function

```
void TAutoConsoleVariable::Release()
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2207–2210

```
2209 Вызывает check(false)
```

<a id="sym-1214618"></a>

## TAutoConsoleVariable::SetOnChangedCallback

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2212 · function

```
void TAutoConsoleVariable::SetOnChangedCallback(const FConsoleVariableDelegate &)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2212–2215

```
2214 Вызывает check(false)
```

<a id="sym-1214619"></a>

## TAutoConsoleVariable::OnChangedDelegate

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2217 · function

```
FConsoleVariableMulticastDelegate & TAutoConsoleVariable::OnChangedDelegate()
```

Границы Ctags · строки 2217–2222

```
2219 Объявляет — static FConsoleVariableMulticastDelegate Dummy;
2220 Вызывает check(false)
2221 Возвращает Dummy
```

<a id="sym-1214620"></a>

## TAutoConsoleVariable::GetFlags

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2224 · function

```
EConsoleVariableFlags TAutoConsoleVariable::GetFlags() const
```

AST · строки 2224–2227

```
2226 Возвращает Flags
```

<a id="sym-1214621"></a>

## TAutoConsoleVariable::SetFlags

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2229 · function

```
void TAutoConsoleVariable::SetFlags(const EConsoleVariableFlags InFlags)
```

Выполняет присваивание Flags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2229–2232

```
2231 Записывает в Flags значение InFlags
```

<a id="sym-1214622"></a>

## TAutoConsoleVariable::Set

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2234 · function

```
void TAutoConsoleVariable::Set(const TCHAR * InValue,EConsoleVariableFlags SetBy)
```

Передаёт управление LexFromString с аргументами Value.ShadowedValue[0], InValue. Сам вызов записан как отдельная инструкция.

AST · строки 2234–2237

```
2236 Вызывает LexFromString(Value.ShadowedValue[0], InValue)
```

<a id="sym-1214623"></a>

## TAutoConsoleVariable::GetImpl

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2245 · function

```
Y TAutoConsoleVariable::GetImpl() const
```

AST · строки 2245–2256

```
2247 Если (std::is_same_v<T, Y>)
2249   Возвращает GetValueOnAnyThread()
2251 Иначе
2253   Вызывает check(false)
2254   Возвращает Y()
```

<a id="sym-1214624"></a>

## TAutoConsoleVariable::AsImpl

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2259 · function

```
TConsoleVariableData<T> * TAutoConsoleVariable::AsImpl()
```

AST · строки 2259–2270

```
2261 Если (std::is_same_v<T, Y>)
2263   Возвращает &Value
2265 Иначе
2267   Вызывает check(false)
2268   Возвращает nullptr
```

<a id="sym-1214625"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2280 · prototype

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192117)

<a id="sym-1214626"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2281 · prototype

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192118)

<a id="sym-1214627"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2282 · prototype

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192119)

<a id="sym-1214628"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2283 · prototype

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192120)

<a id="sym-1214629"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2284 · prototype

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192121)

<a id="sym-1214630"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2285 · prototype

```
FAutoConsoleCommand::FAutoConsoleCommand(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192122)

<a id="sym-1214631"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2295 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2295–2296

```
2296 Пустое тело функции.
```

<a id="sym-1214632"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2306 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2306–2307

```
2307 Пустое тело функции.
```

<a id="sym-1214633"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2317 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2317–2318

```
2318 Пустое тело функции.
```

<a id="sym-1214634"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2328 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2328–2329

```
2329 Пустое тело функции.
```

<a id="sym-1214635"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2339 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2339–2340

```
2340 Пустое тело функции.
```

<a id="sym-1214636"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2350 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2350–2351

```
2351 Пустое тело функции.
```

<a id="sym-1214637"></a>

## FAutoConsoleCommand::~FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2353 · function

```
FAutoConsoleCommand::~FAutoConsoleCommand()
```

AST · строки 2353–2353

```
2353 Пустое тело функции.
```

<a id="sym-1214638"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2359 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2359–2361

```
2360 Пустое тело функции.
```

<a id="sym-1214639"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2363 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2363–2365

```
2364 Пустое тело функции.
```

<a id="sym-1214640"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2367 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2367–2369

```
2368 Пустое тело функции.
```

<a id="sym-1214641"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2371 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2371–2373

```
2372 Пустое тело функции.
```

<a id="sym-1214642"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2375 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2375–2377

```
2376 Пустое тело функции.
```

<a id="sym-1214643"></a>

## FAutoConsoleCommand::FAutoConsoleCommand

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2379 · function

```
FAutoConsoleCommand::FAutoConsoleCommand(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2379–2381

```
2380 Пустое тело функции.
```

<a id="sym-1214644"></a>

## FAutoConsoleCommandWithWorld::FAutoConsoleCommandWithWorld

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2392 · prototype

```
FAutoConsoleCommandWithWorld::FAutoConsoleCommandWithWorld(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192123)

<a id="sym-1214645"></a>

## FAutoConsoleCommandWithWorld::FAutoConsoleCommandWithWorld

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2402 · function

```
FAutoConsoleCommandWithWorld::FAutoConsoleCommandWithWorld(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2402–2403

```
2403 Пустое тело функции.
```

<a id="sym-1214646"></a>

## FAutoConsoleCommandWithWorld::~FAutoConsoleCommandWithWorld

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2405 · function

```
FAutoConsoleCommandWithWorld::~FAutoConsoleCommandWithWorld()
```

AST · строки 2405–2405

```
2405 Пустое тело функции.
```

<a id="sym-1214647"></a>

## FAutoConsoleCommandWithWorldAndArgs::FAutoConsoleCommandWithWorldAndArgs

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2413 · prototype

```
FAutoConsoleCommandWithWorldAndArgs::FAutoConsoleCommandWithWorldAndArgs(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldAndArgsDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192124)

<a id="sym-1214648"></a>

## FAutoConsoleCommandWithWorldAndArgs::FAutoConsoleCommandWithWorldAndArgs

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2423 · function

```
FAutoConsoleCommandWithWorldAndArgs::FAutoConsoleCommandWithWorldAndArgs(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldAndArgsDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2423–2424

```
2424 Пустое тело функции.
```

<a id="sym-1214649"></a>

## FAutoConsoleCommandWithWorldAndArgs::~FAutoConsoleCommandWithWorldAndArgs

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2426 · function

```
FAutoConsoleCommandWithWorldAndArgs::~FAutoConsoleCommandWithWorldAndArgs()
```

AST · строки 2426–2426

```
2426 Пустое тело функции.
```

<a id="sym-1214650"></a>

## FAutoConsoleCommandWithArgsAndOutputDevice::FAutoConsoleCommandWithArgsAndOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2434 · prototype

```
FAutoConsoleCommandWithArgsAndOutputDevice::FAutoConsoleCommandWithArgsAndOutputDevice(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192125)

<a id="sym-1214651"></a>

## FAutoConsoleCommandWithArgsAndOutputDevice::FAutoConsoleCommandWithArgsAndOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2437 · function

```
FAutoConsoleCommandWithArgsAndOutputDevice::FAutoConsoleCommandWithArgsAndOutputDevice(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2437–2438

```
2438 Пустое тело функции.
```

<a id="sym-1214652"></a>

## FAutoConsoleCommandWithArgsAndOutputDevice::~FAutoConsoleCommandWithArgsAndOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2440 · function

```
FAutoConsoleCommandWithArgsAndOutputDevice::~FAutoConsoleCommandWithArgsAndOutputDevice()
```

AST · строки 2440–2440

```
2440 Пустое тело функции.
```

<a id="sym-1214653"></a>

## FAutoConsoleCommandWithOutputDevice::FAutoConsoleCommandWithOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2448 · prototype

```
FAutoConsoleCommandWithOutputDevice::FAutoConsoleCommandWithOutputDevice(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192126)

<a id="sym-1214654"></a>

## FAutoConsoleCommandWithOutputDevice::FAutoConsoleCommandWithOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2458 · function

```
FAutoConsoleCommandWithOutputDevice::FAutoConsoleCommandWithOutputDevice(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2458–2459

```
2459 Пустое тело функции.
```

<a id="sym-1214655"></a>

## FAutoConsoleCommandWithOutputDevice::~FAutoConsoleCommandWithOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2461 · function

```
FAutoConsoleCommandWithOutputDevice::~FAutoConsoleCommandWithOutputDevice()
```

AST · строки 2461–2461

```
2461 Пустое тело функции.
```

<a id="sym-1214656"></a>

## FAutoConsoleCommandWithWorldArgsAndOutputDevice::FAutoConsoleCommandWithWorldArgsAndOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2469 · prototype

```
FAutoConsoleCommandWithWorldArgsAndOutputDevice::FAutoConsoleCommandWithWorldArgsAndOutputDevice(uint32 Flags,const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192127)

<a id="sym-1214657"></a>

## FAutoConsoleCommandWithWorldArgsAndOutputDevice::FAutoConsoleCommandWithWorldArgsAndOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2479 · function

```
FAutoConsoleCommandWithWorldArgsAndOutputDevice::FAutoConsoleCommandWithWorldArgsAndOutputDevice(const TCHAR * Name,const TCHAR * Help,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command,uint32 Flags=ECVF_Default)
```

AST · строки 2479–2480

```
2480 Пустое тело функции.
```

<a id="sym-1214658"></a>

## FAutoConsoleCommandWithWorldArgsAndOutputDevice::~FAutoConsoleCommandWithWorldArgsAndOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2482 · function

```
FAutoConsoleCommandWithWorldArgsAndOutputDevice::~FAutoConsoleCommandWithWorldArgsAndOutputDevice()
```

AST · строки 2482–2482

```
2482 Пустое тело функции.
```

<a id="sym-1214659"></a>

## FAutoConsoleCommandWithWorld::FAutoConsoleCommandWithWorld

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2490 · function

```
FAutoConsoleCommandWithWorld::FAutoConsoleCommandWithWorld(const Args &...)
```

AST · строки 2490–2490

```
2490 Пустое тело функции.
```

<a id="sym-1214660"></a>

## FAutoConsoleCommandWithWorldAndArgs::FAutoConsoleCommandWithWorldAndArgs

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2496 · function

```
FAutoConsoleCommandWithWorldAndArgs::FAutoConsoleCommandWithWorldAndArgs(const Args &...)
```

AST · строки 2496–2496

```
2496 Пустое тело функции.
```

<a id="sym-1214661"></a>

## FAutoConsoleCommandWithOutputDevice::FAutoConsoleCommandWithOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2502 · function

```
FAutoConsoleCommandWithOutputDevice::FAutoConsoleCommandWithOutputDevice(const Args &...)
```

AST · строки 2502–2502

```
2502 Пустое тело функции.
```

<a id="sym-1214662"></a>

## FAutoConsoleCommandWithWorldArgsAndOutputDevice::FAutoConsoleCommandWithWorldArgsAndOutputDevice

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2508 · function

```
FAutoConsoleCommandWithWorldArgsAndOutputDevice::FAutoConsoleCommandWithWorldArgsAndOutputDevice(const Args &...)
```

AST · строки 2508–2508

```
2508 Пустое тело функции.
```

<a id="sym-1214663"></a>

## FAutoConsoleVariableShadow::FAutoConsoleVariableShadow

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2531 · prototype

```
FAutoConsoleVariableShadow::FAutoConsoleVariableShadow(const TCHAR * Name,const TCHAR * CVarToShadow,EShadowCVarBehavior LookupFailureBehavior=EShadowCVarBehavior::Ensure)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192051)

Комментарий исходника

```
@param Name The name of this cvar
@param CVarToShadow The name of the existing cvar that this one will shadow
@param LookupFailureBehavior How to handle failure of looking up the CVarToShadow name - defaults to ensure
```

<a id="sym-1214664"></a>

## FAutoConsoleVariableDeprecated::FAutoConsoleVariableDeprecated

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2553 · prototype

```
FAutoConsoleVariableDeprecated::FAutoConsoleVariableDeprecated(const TCHAR * Name,const TCHAR * CVarToShadow,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,EShadowCVarBehavior LookupFailureBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192052)

Комментарий исходника

```
@param Name The name of this cvar
@param CVarToShadow The name of the existing cvar that this one will shadow
@param DeprecatedAtVersion THe first UE version when this was deprecated
@param UsageBehavior How to handle uses of the shadowed cvar by the deprecated name - defaults to ensure
@param LookupFailureBehavior How to handle failure of looking up the CVarToShadow name - defaults to ensure
@param DeprecationMessage Optional deprecation message - defaults to empty, auto-generated.
```

<a id="sym-1214665"></a>

## FAutoConsoleCommandDeprecated::FAutoConsoleCommandDeprecated

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2570 · prototype

```
FAutoConsoleCommandDeprecated::FAutoConsoleCommandDeprecated(const TCHAR * Name,const TCHAR * CVarToShadow,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,EShadowCVarBehavior LookupFailureBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192053)

Комментарий исходника

```
@param Name The name of this cvar
@param CVarToShadow The name of the existing cvar that this one will shadow
@param DeprecatedAtVersion THe first UE version when this was deprecated
@param UsageBehavior How to handle uses of the shadowed cvar by the deprecated name - defaults to ensure
@param LookupFailureBehavior How to handle failure of looking up the CVarToShadow name - defaults to ensure
@param DeprecationMessage Optional deprecation message - defaults to empty, auto-generated.
```

<a id="sym-1214666"></a>

## TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2587 · prototype

```
TAutoConsoleVariableDeprecated_NoReplace::TAutoConsoleVariableDeprecated_NoReplace(const TCHAR * Name,const T & DefaultValue,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192072)

Комментарий исходника

```
@param Name The name of this cvar
@param DefaultValue The value this cvar has by default
@param DeprecatedAtVersion The first UE version when this was deprecated
@param UsageBehavior How to handle uses of the deprecated cvar  - defaults to ensure
@param DeprecationMessage Optional deprecation message - defaults to empty, auto-generated.
```

<a id="sym-1214667"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2603 · prototype

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192077)

Комментарий исходника

```
@param Name The name of this command
@param Command The user function to call when this command is executed
@param DeprecatedAtVersion The first UE version when this was deprecated
@param UsageBehavior How to handle uses of the deprecated cvar  - defaults to ensure
@param DeprecationMessage Optional deprecation message - defaults to empty, auto-generated.
```

<a id="sym-1214668"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2604 · prototype

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192078)

<a id="sym-1214669"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2605 · prototype

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithArgsDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192079)

<a id="sym-1214670"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2606 · prototype

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithOutputDeviceDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192080)

<a id="sym-1214671"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2607 · prototype

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithArgsAndOutputDeviceDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192081)

<a id="sym-1214672"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2608 · prototype

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithWorldDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192082)

<a id="sym-1214673"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2609 · prototype

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithWorldArgsAndOutputDeviceDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192083)

<a id="sym-1214674"></a>

## FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2610 · prototype

```
FAutoConsoleCommandDeprecated_NoReplace::FAutoConsoleCommandDeprecated_NoReplace(const TCHAR * Name,const FConsoleCommandWithWorldAndArgsDelegate & Command,const TCHAR * DeprecatedAtVersion,EShadowCVarBehavior UsageBehavior=EShadowCVarBehavior::Ensure,const TCHAR * DeprecationMessage=TEXT (""))
```

[Разбор связанной реализации](symbols-1193.md#sym-1192084)

<a id="sym-1214675"></a>

## TAutoRangedConsoleVariable::TAutoRangedConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2620 · prototype

```
TAutoRangedConsoleVariable::TAutoRangedConsoleVariable(IConsoleVariable * Parent,const TCHAR * Name,T DefaultValue,T MinValue,T MaxValue,const TCHAR * Help,uint32 Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1214676"></a>

## TAutoRangedConsoleVariable::TAutoRangedConsoleVariable

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2622 · function

```
TAutoRangedConsoleVariable::TAutoRangedConsoleVariable(const TCHAR * Name,T DefaultValue,T MinValue,T MaxValue,const TCHAR * Help,uint32 Flags=ECVF_Default,IConsoleVariable * Parent=nullptr)
```

AST · строки 2622–2623

```
2623 Пустое тело функции.
```

<a id="sym-1214677"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/HAL/IConsoleManager.h, строка 2627 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogConsoleResponse,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1214678"></a>

## FCachedFileHandle::FCachedFileHandle

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 25 · function

```
FCachedFileHandle::FCachedFileHandle(IFileHandle * InFileHandle,bool bInReadable,bool bInWritable)
```

AST · строки 25–35

```
26 Инициализирует — : FileHandle(InFileHandle) , FilePos(InFileHandle->Tell()) , TellPos(FilePos) , FileSize(InFileHandle->Size()) , bWritable(bInWritable) , bReadable(bInReadable) , CurrentCache(0)
34 Вызывает FlushCache()
```

<a id="sym-1214679"></a>

## FCachedFileHandle::~FCachedFileHandle

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 37 · prototype

```
FCachedFileHandle::~FCachedFileHandle()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1214680"></a>

## FCachedFileHandle::Tell

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 40 · function

```
int64 FCachedFileHandle::Tell()
```

AST · строки 40–43

```
42 Возвращает FilePos
```

<a id="sym-1214681"></a>

## FCachedFileHandle::Seek

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 45 · function

```
bool FCachedFileHandle::Seek(int64 NewPosition)
```

AST · строки 45–53

```
47 Если (NewPosition < 0 || NewPosition > FileSize)
49   Возвращает false
51 Записывает в FilePos значение NewPosition
52 Возвращает true
```

<a id="sym-1214682"></a>

## FCachedFileHandle::SeekFromEnd

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 55 · function

```
bool FCachedFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

Возвращает результат Seek с аргументами FileSize - NewPositionRelativeToEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Seek(FileSize - NewPositionRelativeToEnd)
```

<a id="sym-1214683"></a>

## FCachedFileHandle::Read

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 60 · function

```
bool FCachedFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 60–135

```
62 Если (!bReadable || BytesToRead < 0 || (BytesToRead + FilePos > FileSize))
64   Возвращает false
67 Если (BytesToRead == 0)
69   Возвращает true
72 Объявляет — bool Result = false;
73 Если (BytesToRead > BufferCacheSize)
76   Объявляет — int32 CacheIndex=GetCacheIndex(FilePos);
77   Если (CacheIndex < CacheCount)
79     Объявляет — int64 CopyBytes = CacheEnd[CacheIndex]-FilePos;
80     Вызывает FMemory::Memcpy(Destination, BufferCache[CacheIndex]+(FilePos-CacheStart[CacheIndex]), CopyBytes)
81     Обновляет FilePos операцией += с CopyBytes
82     Обновляет BytesToRead операцией -= с CopyBytes
83     Обновляет Destination операцией += с CopyBytes
86   Если (InnerSeek(FilePos))
88     Записывает в Result значение InnerRead(Destination, BytesToRead)
90   Если (Result)
92     Обновляет FilePos операцией += с BytesToRead
95 Иначе
97   Записывает в Result значение true
99   Цикл с условием — while (BytesToRead && Result)
101     Объявляет — uint32 CacheIndex=GetCacheIndex(FilePos);
102     Если (CacheIndex > CacheCount)
105       Объявляет — uint64 AlignedFilePos=FilePos&BufferSizeMask;
106       Объявляет — uint64 SizeToRead=FMath::Min<uint64>(BufferCacheSize, FileSize-AlignedFilePos);
107       Вызывает InnerSeek(AlignedFilePos)
108       Записывает в Result значение InnerRead(BufferCache[CurrentCache], SizeToRead)
110       Если (Result)
112         Записывает в CacheStart[CurrentCache] значение AlignedFilePos
113         Записывает в CacheEnd[CurrentCache] значение AlignedFilePos+SizeToRead
114         Записывает в CacheIndex значение CurrentCache
116         Операция — CurrentCache++
117         Обновляет CurrentCache операцией %= с CacheCount
122     Если (Result)
125       Вызывает CA_ASSUME(CacheIndex < CacheCount)
126       Объявляет — uint64 CorrectedBytesToRead=FMath::Min<uint64>(BytesToRead, CacheEnd[CacheIndex]-FilePos);
127       Вызывает FMemory::Memcpy(Destination, BufferCache[CacheIndex]+(FilePos-CacheStart[CacheIndex]), CorrectedBytesToRead)
128       Обновляет FilePos операцией += с CorrectedBytesToRead
129       Обновляет Destination операцией += с CorrectedBytesToRead
130       Обновляет BytesToRead операцией -= с CorrectedBytesToRead
134 Возвращает Result
```

<a id="sym-1214684"></a>

## FCachedFileHandle::ReadAt

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 137 · function

```
bool FCachedFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

Возвращает результат FileHandle->ReadAt с аргументами Destination, BytesToRead, Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–141

```
140 Возвращает FileHandle->ReadAt(Destination, BytesToRead, Offset)
```

<a id="sym-1214685"></a>

## FCachedFileHandle::Write

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 143 · function

```
bool FCachedFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 143–165

```
145 Если (!bWritable || BytesToWrite < 0)
147   Возвращает false
150 Если (BytesToWrite == 0)
152   Возвращает true
155 Вызывает InnerSeek(FilePos)
156 Объявляет — bool Result = FileHandle->Write(Source, BytesToWrite);
157 Если (Result)
159   Обновляет FilePos операцией += с BytesToWrite
160   Записывает в FileSize значение FMath::Max<int64>(FilePos, FileSize)
161   Вызывает FlushCache()
162   Записывает в TellPos значение FilePos
164 Возвращает Result
```

<a id="sym-1214686"></a>

## FCachedFileHandle::Size

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 167 · function

```
int64 FCachedFileHandle::Size()
```

AST · строки 167–170

```
169 Возвращает FileSize
```

<a id="sym-1214687"></a>

## FCachedFileHandle::Flush

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 172 · function

```
bool FCachedFileHandle::Flush(const bool bFullFlush=false)
```

AST · строки 172–179

```
174 Если (bWritable)
176   Возвращает FileHandle->Flush(bFullFlush)
178 Возвращает false
```

<a id="sym-1214688"></a>

## FCachedFileHandle::Truncate

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 181 · function

```
bool FCachedFileHandle::Truncate(int64 NewSize)
```

AST · строки 181–194

```
183 Если (bWritable)
185   Если (FileHandle->Truncate(NewSize))
187     Вызывает FlushCache()
188     Записывает в FilePos значение TellPos = FileHandle->Tell()
189     Записывает в FileSize значение FileHandle->Size()
190     Возвращает true
193 Возвращает false
```

<a id="sym-1214689"></a>

## FCachedFileHandle::ShrinkBuffers

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 196 · function

```
void FCachedFileHandle::ShrinkBuffers()
```

Передаёт управление FileHandle->ShrinkBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает FileHandle->ShrinkBuffers()
```

<a id="sym-1214690"></a>

## FCachedFileHandle::InnerSeek

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 207 · function

```
bool FCachedFileHandle::InnerSeek(uint64 Pos)
```

AST · строки 207–219

```
209 Если (Pos==TellPos)
211   Возвращает true
213 Объявляет — bool bOk=FileHandle->Seek(Pos);
214 Если (bOk)
216   Записывает в TellPos значение Pos
218 Возвращает bOk
```

<a id="sym-1214691"></a>

## FCachedFileHandle::InnerRead

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 220 · function

```
bool FCachedFileHandle::InnerRead(uint8 * Dest,uint64 BytesToRead)
```

AST · строки 220–228

```
222 Если (FileHandle->Read(Dest, BytesToRead))
224   Обновляет TellPos операцией += с BytesToRead
225   Возвращает true
227 Возвращает false
```

<a id="sym-1214692"></a>

## FCachedFileHandle::GetCacheIndex

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 229 · function

```
int32 FCachedFileHandle::GetCacheIndex(int64 Pos) const
```

AST · строки 229–239

```
231 Цикл — for (uint32 i=0; i<UE_ARRAY_COUNT(CacheStart); ++i)
233   Если (Pos >= CacheStart[i] && Pos < CacheEnd[i])
235     Возвращает i
238 Возвращает CacheCount+1
```

<a id="sym-1214693"></a>

## FCachedFileHandle::FlushCache

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 240 · function

```
void FCachedFileHandle::FlushCache()
```

AST · строки 240–246

```
242 Цикл — for (uint32 i=0; i<CacheCount; ++i)
244   Записывает в CacheStart[i] значение CacheEnd[i] = -1
```

<a id="sym-1214694"></a>

## FCachedReadPlatformFile::GetTypeName

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 264 · function

```
const TCHAR * FCachedReadPlatformFile::GetTypeName()
```

Возвращает результат TEXT с аргументами "CachedReadFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает TEXT("CachedReadFile")
```

<a id="sym-1214695"></a>

## FCachedReadPlatformFile::FCachedReadPlatformFile

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 269 · function

```
FCachedReadPlatformFile::FCachedReadPlatformFile()
```

AST · строки 269–272

```
270 Инициализирует — : LowerLevel(nullptr)
271 Пустое тело функции.
```

<a id="sym-1214696"></a>

## FCachedReadPlatformFile::Initialize

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 280 · function

```
bool FCachedReadPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CommandLineParam)
```

AST · строки 280–286

```
283 Вызывает check(Inner != nullptr)
284 Записывает в LowerLevel значение Inner
285 Возвращает !!LowerLevel
```

<a id="sym-1214697"></a>

## FCachedReadPlatformFile::ShouldBeUsed

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 287 · function

```
bool FCachedReadPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

AST · строки 287–314

```
289 Ветка препроцессора — #ifndef PLATFORM_PROVIDES_FILE_CACHE
290   Операция — #define PLATFORM_PROVIDES_FILE_CACHE 0
293 Объявляет — bool bPlatformProvidesFileCache = PLATFORM_PROVIDES_FILE_CACHE;
294 Объявляет — bool bPlatformWindows = PLATFORM_WINDOWS;
295 Объявляет — bool bResult = !bPlatformProvidesFileCache && !bPlatformWindows && FPlatformProperties::RequiresCookedData();
299 Ветка препроцессора — #if (PLATFORM_DESKTOP || PLATFORM_PROVIDES_FILE_CACHE)
301   Если (FParse::Param(CmdLine, TEXT("NoCachedReadFile")))
303     Записывает в bResult значение false
305   Иначе
305     Если (FParse::Param(CmdLine, TEXT("CachedReadFile")))
307       Записывает в bResult значение true
310   Вызывает UE_LOGF(LogPlatformFile, Verbose, "%ls cached read wrapper", bResult ? TEXT("Using") : TEXT("Not using"))
313 Возвращает bResult
```

<a id="sym-1214698"></a>

## FCachedReadPlatformFile::GetLowerLevel

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 315 · function

```
IPlatformFile * FCachedReadPlatformFile::GetLowerLevel()
```

AST · строки 315–318

```
317 Возвращает LowerLevel
```

<a id="sym-1214699"></a>

## FCachedReadPlatformFile::SetLowerLevel

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 319 · function

```
void FCachedReadPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание LowerLevel из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 319–322

```
321 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-1214700"></a>

## FCachedReadPlatformFile::GetName

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 323 · function

```
const TCHAR * FCachedReadPlatformFile::GetName() const
```

Возвращает результат FCachedReadPlatformFile::GetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает FCachedReadPlatformFile::GetTypeName()
```

<a id="sym-1214701"></a>

## FCachedReadPlatformFile::FileExists

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 327 · function

```
bool FCachedReadPlatformFile::FileExists(const TCHAR * Filename)
```

Возвращает результат LowerLevel->FileExists с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает LowerLevel->FileExists(Filename)
```

<a id="sym-1214702"></a>

## FCachedReadPlatformFile::FileSize

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 331 · function

```
int64 FCachedReadPlatformFile::FileSize(const TCHAR * Filename)
```

Возвращает результат LowerLevel->FileSize с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает LowerLevel->FileSize(Filename)
```

<a id="sym-1214703"></a>

## FCachedReadPlatformFile::DeleteFile

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 335 · function

```
bool FCachedReadPlatformFile::DeleteFile(const TCHAR * Filename)
```

Возвращает результат LowerLevel->DeleteFile с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает LowerLevel->DeleteFile(Filename)
```

<a id="sym-1214704"></a>

## FCachedReadPlatformFile::IsReadOnly

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 339 · function

```
bool FCachedReadPlatformFile::IsReadOnly(const TCHAR * Filename)
```

Возвращает результат LowerLevel->IsReadOnly с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает LowerLevel->IsReadOnly(Filename)
```

<a id="sym-1214705"></a>

## FCachedReadPlatformFile::MoveFile

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 343 · function

```
bool FCachedReadPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

Возвращает результат LowerLevel->MoveFile с аргументами To, From. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает LowerLevel->MoveFile(To, From)
```

<a id="sym-1214706"></a>

## FCachedReadPlatformFile::SetReadOnly

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 347 · function

```
bool FCachedReadPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

Возвращает результат LowerLevel->SetReadOnly с аргументами Filename, bNewReadOnlyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает LowerLevel->SetReadOnly(Filename, bNewReadOnlyValue)
```

<a id="sym-1214707"></a>

## FCachedReadPlatformFile::GetTimeStamp

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 351 · function

```
FDateTime FCachedReadPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

Возвращает результат LowerLevel->GetTimeStamp с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает LowerLevel->GetTimeStamp(Filename)
```

<a id="sym-1214708"></a>

## FCachedReadPlatformFile::SetTimeStamp

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 355 · function

```
void FCachedReadPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

Передаёт управление LowerLevel->SetTimeStamp с аргументами Filename, DateTime. Сам вызов записан как отдельная инструкция.

AST · строки 355–358

```
357 Вызывает LowerLevel->SetTimeStamp(Filename, DateTime)
```

<a id="sym-1214709"></a>

## FCachedReadPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 359 · function

```
FDateTime FCachedReadPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

Возвращает результат LowerLevel->GetAccessTimeStamp с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает LowerLevel->GetAccessTimeStamp(Filename)
```

<a id="sym-1214710"></a>

## FCachedReadPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 363 · function

```
FString FCachedReadPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

Возвращает результат LowerLevel->GetFilenameOnDisk с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает LowerLevel->GetFilenameOnDisk(Filename)
```

<a id="sym-1214711"></a>

## FCachedReadPlatformFile::OpenRead

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 367 · function

```
IFileHandle * FCachedReadPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 367–375

```
369 Объявляет — IFileHandle* InnerHandle=LowerLevel->OpenRead(Filename, bAllowWrite);
370 Если (!InnerHandle)
372   Возвращает nullptr
374 Возвращает new FCachedFileHandle(InnerHandle, true, false)
```

<a id="sym-1214712"></a>

## FCachedReadPlatformFile::OpenWrite

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 376 · function

```
IFileHandle * FCachedReadPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

AST · строки 376–384

```
378 Объявляет — IFileHandle* InnerHandle=LowerLevel->OpenWrite(Filename, bAppend, bAllowRead);
379 Если (!InnerHandle)
381   Возвращает nullptr
383 Возвращает new FCachedFileHandle(InnerHandle, bAllowRead, true)
```

<a id="sym-1214713"></a>

## FCachedReadPlatformFile::DirectoryExists

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 385 · function

```
bool FCachedReadPlatformFile::DirectoryExists(const TCHAR * Directory)
```

Возвращает результат LowerLevel->DirectoryExists с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает LowerLevel->DirectoryExists(Directory)
```

<a id="sym-1214714"></a>

## FCachedReadPlatformFile::CreateDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 389 · function

```
bool FCachedReadPlatformFile::CreateDirectory(const TCHAR * Directory)
```

Возвращает результат LowerLevel->CreateDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает LowerLevel->CreateDirectory(Directory)
```

<a id="sym-1214715"></a>

## FCachedReadPlatformFile::DeleteDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 393 · function

```
bool FCachedReadPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

Возвращает результат LowerLevel->DeleteDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает LowerLevel->DeleteDirectory(Directory)
```

<a id="sym-1214716"></a>

## FCachedReadPlatformFile::GetStatData

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 397 · function

```
FFileStatData FCachedReadPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

Возвращает результат LowerLevel->GetStatData с аргументами FilenameOrDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает LowerLevel->GetStatData(FilenameOrDirectory)
```

<a id="sym-1214717"></a>

## FCachedReadPlatformFile::IterateDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 401 · function

```
bool FCachedReadPlatformFile::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Возвращает результат LowerLevel->IterateDirectory с аргументами Directory, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает LowerLevel->IterateDirectory(Directory, Visitor)
```

<a id="sym-1214718"></a>

## FCachedReadPlatformFile::IterateDirectoryRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 405 · function

```
bool FCachedReadPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Возвращает результат LowerLevel->IterateDirectoryRecursively с аргументами Directory, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает LowerLevel->IterateDirectoryRecursively(Directory, Visitor)
```

<a id="sym-1214719"></a>

## FCachedReadPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 409 · function

```
bool FCachedReadPlatformFile::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

Возвращает результат LowerLevel->IterateDirectoryStat с аргументами Directory, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает LowerLevel->IterateDirectoryStat(Directory, Visitor)
```

<a id="sym-1214720"></a>

## FCachedReadPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 413 · function

```
bool FCachedReadPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

Возвращает результат LowerLevel->IterateDirectoryStatRecursively с аргументами Directory, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает LowerLevel->IterateDirectoryStatRecursively(Directory, Visitor)
```

<a id="sym-1214721"></a>

## FCachedReadPlatformFile::FindFiles

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 417 · function

```
void FCachedReadPlatformFile::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

Возвращает результат LowerLevel->FindFiles с аргументами FoundFiles, Directory, FileExtension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает LowerLevel->FindFiles(FoundFiles, Directory, FileExtension)
```

<a id="sym-1214722"></a>

## FCachedReadPlatformFile::FindFilesRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 421 · function

```
void FCachedReadPlatformFile::FindFilesRecursively(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension)
```

Возвращает результат LowerLevel->FindFilesRecursively с аргументами FoundFiles, Directory, FileExtension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает LowerLevel->FindFilesRecursively(FoundFiles, Directory, FileExtension)
```

<a id="sym-1214723"></a>

## FCachedReadPlatformFile::DeleteDirectoryRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 425 · function

```
bool FCachedReadPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

Возвращает результат LowerLevel->DeleteDirectoryRecursively с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает LowerLevel->DeleteDirectoryRecursively(Directory)
```

<a id="sym-1214724"></a>

## FCachedReadPlatformFile::CopyFile

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 429 · function

```
bool FCachedReadPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

Возвращает результат LowerLevel->CopyFile с аргументами To, From, ReadFlags, WriteFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–432

```
431 Возвращает LowerLevel->CopyFile(To, From, ReadFlags, WriteFlags)
```

<a id="sym-1214725"></a>

## FCachedReadPlatformFile::CreateDirectoryTree

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 433 · function

```
bool FCachedReadPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

Возвращает результат LowerLevel->CreateDirectoryTree с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает LowerLevel->CreateDirectoryTree(Directory)
```

<a id="sym-1214726"></a>

## FCachedReadPlatformFile::CopyDirectoryTree

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 437 · function

```
bool FCachedReadPlatformFile::CopyDirectoryTree(const TCHAR * DestinationDirectory,const TCHAR * Source,bool bOverwriteAllExisting)
```

Возвращает результат LowerLevel->CopyDirectoryTree с аргументами DestinationDirectory, Source, bOverwriteAllExisting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает LowerLevel->CopyDirectoryTree(DestinationDirectory, Source, bOverwriteAllExisting)
```

<a id="sym-1214727"></a>

## FCachedReadPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 441 · function

```
FString FCachedReadPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

Возвращает результат LowerLevel->ConvertToAbsolutePathForExternalAppForRead с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForRead(Filename)
```

<a id="sym-1214728"></a>

## FCachedReadPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 445 · function

```
FString FCachedReadPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

Возвращает результат LowerLevel->ConvertToAbsolutePathForExternalAppForWrite с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForWrite(Filename)
```

<a id="sym-1214729"></a>

## FCachedReadPlatformFile::SendMessageToServer

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 449 · function

```
bool FCachedReadPlatformFile::SendMessageToServer(const TCHAR * Message,IFileServerMessageHandler * Handler)
```

Возвращает результат LowerLevel->SendMessageToServer с аргументами Message, Handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает LowerLevel->SendMessageToServer(Message, Handler)
```

<a id="sym-1214730"></a>

## FCachedReadPlatformFile::OpenAsyncRead

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 453 · function

```
IAsyncReadFileHandle * FCachedReadPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite=false)
```

Возвращает результат LowerLevel->OpenAsyncRead с аргументами Filename, bAllowWrite. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает LowerLevel->OpenAsyncRead(Filename, bAllowWrite)
```

<a id="sym-1214731"></a>

## FCachedReadPlatformFile::OpenMappedEx

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 457 · function

```
FOpenMappedResult FCachedReadPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

Возвращает результат LowerLevel->OpenMappedEx с аргументами Filename, OpenOptions, MaximumSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает LowerLevel->OpenMappedEx(Filename, OpenOptions, MaximumSize)
```

<a id="sym-1214732"></a>

## FCachedReadPlatformFile::OpenMappedEx2

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 461 · function

```
FOpenMappedResult FCachedReadPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

Возвращает результат LowerLevel->OpenMappedEx2 с аргументами Filename, OpenOptions, MaximumSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–464

```
463 Возвращает LowerLevel->OpenMappedEx2(Filename, OpenOptions, MaximumSize)
```

<a id="sym-1214733"></a>

## FCachedReadPlatformFile::SetAsyncMinimumPriority

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 465 · function

```
void FCachedReadPlatformFile::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags MinPriority)
```

Передаёт управление LowerLevel->SetAsyncMinimumPriority с аргументами MinPriority. Сам вызов записан как отдельная инструкция.

AST · строки 465–468

```
467 Вызывает LowerLevel->SetAsyncMinimumPriority(MinPriority)
```

<a id="sym-1214734"></a>

## FCachedReadPlatformFile::FileJournalIsAvailable

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 469 · function

```
bool FCachedReadPlatformFile::FileJournalIsAvailable(const TCHAR * VolumeOrPath=nullptr,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalIsAvailable с аргументами VolumeOrPath, OutErrorLevel, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–473

```
472 Возвращает LowerLevel->FileJournalIsAvailable(VolumeOrPath, OutErrorLevel, OutError)
```

<a id="sym-1214735"></a>

## FCachedReadPlatformFile::FileJournalIterateDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 474 · function

```
bool FCachedReadPlatformFile::FileJournalIterateDirectory(const TCHAR * Directory,FDirectoryJournalVisitorFunc Visitor,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalIterateDirectory с аргументами Directory, Visitor, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–478

```
477 Возвращает LowerLevel->FileJournalIterateDirectory(Directory, Visitor, OutError)
```

<a id="sym-1214736"></a>

## FCachedReadPlatformFile::FileJournalGetLatestEntry

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 479 · function

```
EFileJournalResult FCachedReadPlatformFile::FileJournalGetLatestEntry(const TCHAR * VolumeName,FFileJournalId & OutJournalId,FFileJournalEntryHandle & OutEntryHandle,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalGetLatestEntry с аргументами VolumeName, OutJournalId, OutEntryHandle, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–483

```
482 Возвращает LowerLevel->FileJournalGetLatestEntry(VolumeName, OutJournalId, OutEntryHandle, OutError)
```

<a id="sym-1214737"></a>

## FCachedReadPlatformFile::FileJournalReadModified

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 484 · function

```
EFileJournalResult FCachedReadPlatformFile::FileJournalReadModified(const TCHAR * VolumeName,const FFileJournalId & JournalIdOfStartingEntry,const FFileJournalEntryHandle & StartingJournalEntry,TMap<FFileJournalFileHandle,FString> & KnownDirectories,TSet<FString> & OutModifiedDirectories,FFileJournalEntryHandle & OutNextJournalEntry,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalReadModified с аргументами VolumeName, JournalIdOfStartingEntry, StartingJournalEntry, KnownDirectories, OutModifiedDirectories, OutNextJournalEntry, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–491

```
489 Возвращает LowerLevel->FileJournalReadModified(VolumeName, JournalIdOfStartingEntry, StartingJournalEntry, KnownDirectories, OutModifiedDirectories, OutNextJournalEntry, OutError)
```

<a id="sym-1214738"></a>

## FCachedReadPlatformFile::FileJournalGetFileData

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 492 · function

```
FFileJournalData FCachedReadPlatformFile::FileJournalGetFileData(const TCHAR * FilenameOrDirectory,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalGetFileData с аргументами FilenameOrDirectory, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–496

```
495 Возвращает LowerLevel->FileJournalGetFileData(FilenameOrDirectory, OutError)
```

<a id="sym-1214739"></a>

## FCachedReadPlatformFile::FileJournalGetVolumeName

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 497 · function

```
FString FCachedReadPlatformFile::FileJournalGetVolumeName(FStringView InPath)
```

Возвращает результат LowerLevel->FileJournalGetVolumeName с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает LowerLevel->FileJournalGetVolumeName(InPath)
```

<a id="sym-1214740"></a>

## FCachedReadPlatformFile::FileJournalGetMaximumSize

Source/Runtime/Core/Public/HAL/IPlatformFileCachedWrapper.h, строка 501 · function

```
uint64 FCachedReadPlatformFile::FileJournalGetMaximumSize(const TCHAR * VolumeOrPath=nullptr,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr) const
```

Возвращает результат LowerLevel->FileJournalGetMaximumSize с аргументами VolumeOrPath, OutErrorLevel, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–505

```
504 Возвращает LowerLevel->FileJournalGetMaximumSize(VolumeOrPath, OutErrorLevel, OutError)
```

<a id="sym-1214741"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlatformFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Wrapper to log the low level file system
```

<a id="sym-1214742"></a>

## FLoggedFileHandle::FLoggedFileHandle

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 51 · prototype

```
FLoggedFileHandle::FLoggedFileHandle(IFileHandle * InFileHandle,const TCHAR * InFilename,FLoggedPlatformFile & InOwner)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192283)

<a id="sym-1214743"></a>

## FLoggedFileHandle::~FLoggedFileHandle

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 52 · prototype

```
FLoggedFileHandle::~FLoggedFileHandle()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192284)

<a id="sym-1214744"></a>

## FLoggedFileHandle::Tell

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 54 · function

```
int64 FLoggedFileHandle::Tell()
```

AST · строки 54–62

```
56 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("Tell %s"), *Filename)
57 Объявляет — double StartTime = FPlatformTime::Seconds();
58 Объявляет — int64 Result = FileHandle->Tell();
59 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
60 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("Tell return %lld [%fms]"), Result, ThisTime)
61 Возвращает Result
```

<a id="sym-1214745"></a>

## FLoggedFileHandle::Seek

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 63 · function

```
bool FLoggedFileHandle::Seek(int64 NewPosition)
```

AST · строки 63–71

```
65 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("Seek %s %lld"), *Filename, NewPosition)
66 Объявляет — double StartTime = FPlatformTime::Seconds();
67 Объявляет — bool Result = FileHandle->Seek(NewPosition);
68 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
69 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("Seek return %d [%fms]"), int32(Result), ThisTime)
70 Возвращает Result
```

<a id="sym-1214746"></a>

## FLoggedFileHandle::SeekFromEnd

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 72 · function

```
bool FLoggedFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd)
```

AST · строки 72–80

```
74 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("SeekFromEnd %s %lld"), *Filename, NewPositionRelativeToEnd)
75 Объявляет — double StartTime = FPlatformTime::Seconds();
76 Объявляет — bool Result = FileHandle->SeekFromEnd(NewPositionRelativeToEnd);
77 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
78 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("SeekFromEnd return %d [%fms]"), int32(Result), ThisTime)
79 Возвращает Result
```

<a id="sym-1214747"></a>

## FLoggedFileHandle::Read

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 81 · function

```
bool FLoggedFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 81–89

```
83 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("Read %s %lld"), *Filename, BytesToRead)
84 Объявляет — double StartTime = FPlatformTime::Seconds();
85 Объявляет — bool Result = FileHandle->Read(Destination, BytesToRead);
86 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
87 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("Read return %d [%fms]"), int32(Result), ThisTime)
88 Возвращает Result
```

<a id="sym-1214748"></a>

## FLoggedFileHandle::ReadAt

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 90 · function

```
bool FLoggedFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 90–98

```
92 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("ReadAt %s %lld %lld"), *Filename, BytesToRead, Offset)
93 Объявляет — double StartTime = FPlatformTime::Seconds();
94 Объявляет — bool Result = FileHandle->ReadAt(Destination, BytesToRead, Offset);
95 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
96 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("ReadAt return %d [%fms]"), int32(Result), ThisTime)
97 Возвращает Result
```

<a id="sym-1214749"></a>

## FLoggedFileHandle::Write

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 99 · function

```
bool FLoggedFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 99–107

```
101 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("Write %s %lld"), *Filename, BytesToWrite)
102 Объявляет — double StartTime = FPlatformTime::Seconds();
103 Объявляет — bool Result = FileHandle->Write(Source, BytesToWrite);
104 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
105 Вызывает FILE_LOG(LogPlatformFile, VeryVerbose, TEXT("Write return %d [%fms]"), int32(Result), ThisTime)
106 Возвращает Result
```

<a id="sym-1214750"></a>

## FLoggedFileHandle::Size

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 108 · function

```
int64 FLoggedFileHandle::Size()
```

AST · строки 108–116

```
110 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Size %s"), *Filename)
111 Объявляет — double StartTime = FPlatformTime::Seconds();
112 Объявляет — int64 Result = FileHandle->Size();
113 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
114 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Size return %lld [%fms]"), Result, ThisTime)
115 Возвращает Result
```

<a id="sym-1214751"></a>

## FLoggedFileHandle::Flush

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 117 · function

```
bool FLoggedFileHandle::Flush(const bool bFullFlush=false)
```

AST · строки 117–125

```
119 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Flush %s %s"), *Filename, (bFullFlush ? TEXT("full") : TEXT("partial")))
120 Объявляет — double StartTime = FPlatformTime::Seconds();
121 Объявляет — bool bResult = FileHandle->Flush(bFullFlush);
122 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
123 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Flush return %d [%fms]"), int32(bResult), ThisTime)
124 Возвращает bResult
```

<a id="sym-1214752"></a>

## FLoggedFileHandle::Truncate

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 126 · function

```
bool FLoggedFileHandle::Truncate(int64 NewSize)
```

AST · строки 126–134

```
128 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Truncate %s %lld"), *Filename, NewSize)
129 Объявляет — double StartTime = FPlatformTime::Seconds();
130 Объявляет — bool bResult = FileHandle->Truncate(NewSize);
131 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
132 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Truncate return %d [%fms]"), int32(bResult), ThisTime)
133 Возвращает bResult
```

<a id="sym-1214753"></a>

## FLoggedFileHandle::ShrinkBuffers

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 135 · function

```
void FLoggedFileHandle::ShrinkBuffers()
```

AST · строки 135–142

```
137 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("ShrinkBuffers %s"), *Filename)
138 Объявляет — double StartTime = FPlatformTime::Seconds();
139 Вызывает FileHandle->ShrinkBuffers()
140 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
141 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("ShrinkBuffers return [%fms]"), ThisTime)
```

<a id="sym-1214754"></a>

## FLoggedPlatformFile::GetTypeName

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 155 · function

```
const TCHAR * FLoggedPlatformFile::GetTypeName()
```

Возвращает результат TEXT с аргументами "LogFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает TEXT("LogFile")
```

<a id="sym-1214755"></a>

## FLoggedPlatformFile::FLoggedPlatformFile

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 160 · function

```
FLoggedPlatformFile::FLoggedPlatformFile()
```

AST · строки 160–163

```
161 Инициализирует — : LowerLevel(nullptr)
162 Пустое тело функции.
```

<a id="sym-1214756"></a>

## FLoggedPlatformFile::ShouldBeUsed

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 171 · prototype

```
bool FLoggedPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192280)

<a id="sym-1214757"></a>

## FLoggedPlatformFile::Initialize

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 173 · prototype

```
bool FLoggedPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CommandLineParam)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192281)

<a id="sym-1214758"></a>

## FLoggedPlatformFile::GetLowerLevel

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 175 · function

```
IPlatformFile * FLoggedPlatformFile::GetLowerLevel()
```

AST · строки 175–178

```
177 Возвращает LowerLevel
```

<a id="sym-1214759"></a>

## FLoggedPlatformFile::SetLowerLevel

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 179 · function

```
void FLoggedPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание LowerLevel из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-1214760"></a>

## FLoggedPlatformFile::GetName

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 183 · function

```
const TCHAR * FLoggedPlatformFile::GetName() const
```

Возвращает результат FLoggedPlatformFile::GetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает FLoggedPlatformFile::GetTypeName()
```

<a id="sym-1214761"></a>

## FLoggedPlatformFile::FileExists

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 188 · function

```
bool FLoggedPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 188–198

```
190 Объявляет — FString DataStr = FString::Printf(TEXT("FileExists %s"), Filename);
191 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
192 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
193 Объявляет — double StartTime = FPlatformTime::Seconds();
194 Объявляет — bool Result = LowerLevel->FileExists(Filename);
195 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
196 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("FileExists return %d [%fms]"), int32(Result), ThisTime)
197 Возвращает Result
```

<a id="sym-1214762"></a>

## FLoggedPlatformFile::FileSize

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 199 · function

```
int64 FLoggedPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 199–209

```
201 Объявляет — FString DataStr = FString::Printf(TEXT("FileSize %s"), Filename);
202 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
203 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
204 Объявляет — double StartTime = FPlatformTime::Seconds();
205 Объявляет — int64 Result = LowerLevel->FileSize(Filename);
206 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
207 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("FileSize return %lld [%fms]"), Result, ThisTime)
208 Возвращает Result
```

<a id="sym-1214763"></a>

## FLoggedPlatformFile::DeleteFile

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 210 · function

```
bool FLoggedPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 210–220

```
212 Объявляет — FString DataStr = FString::Printf(TEXT("DeleteFile %s"), Filename);
213 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
214 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
215 Объявляет — double StartTime = FPlatformTime::Seconds();
216 Объявляет — bool Result = LowerLevel->DeleteFile(Filename);
217 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
218 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("DeleteFile return %d [%fms]"), int32(Result), ThisTime)
219 Возвращает Result
```

<a id="sym-1214764"></a>

## FLoggedPlatformFile::IsReadOnly

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 221 · function

```
bool FLoggedPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 221–231

```
223 Объявляет — FString DataStr = FString::Printf(TEXT("IsReadOnly %s"), Filename);
224 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
225 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
226 Объявляет — double StartTime = FPlatformTime::Seconds();
227 Объявляет — bool Result = LowerLevel->IsReadOnly(Filename);
228 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
229 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("IsReadOnly return %d [%fms]"), int32(Result), ThisTime)
230 Возвращает Result
```

<a id="sym-1214765"></a>

## FLoggedPlatformFile::MoveFile

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 232 · function

```
bool FLoggedPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 232–242

```
234 Объявляет — FString DataStr = FString::Printf(TEXT("MoveFile %s %s"), To, From);
235 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
236 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
237 Объявляет — double StartTime = FPlatformTime::Seconds();
238 Объявляет — bool Result = LowerLevel->MoveFile(To, From);
239 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
240 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("MoveFile return %d [%fms]"), int32(Result), ThisTime)
241 Возвращает Result
```

<a id="sym-1214766"></a>

## FLoggedPlatformFile::SetReadOnly

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 243 · function

```
bool FLoggedPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 243–253

```
245 Объявляет — FString DataStr = FString::Printf(TEXT("SetReadOnly %s %d"), Filename, int32(bNewReadOnlyValue));
246 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
247 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
248 Объявляет — double StartTime = FPlatformTime::Seconds();
249 Объявляет — bool Result = LowerLevel->SetReadOnly(Filename, bNewReadOnlyValue);
250 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
251 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("SetReadOnly return %d [%fms]"), int32(Result), ThisTime)
252 Возвращает Result
```

<a id="sym-1214767"></a>

## FLoggedPlatformFile::GetTimeStamp

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 254 · function

```
FDateTime FLoggedPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 254–264

```
256 Объявляет — FString DataStr = FString::Printf(TEXT("GetTimeStamp %s"), Filename);
257 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
258 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
259 Объявляет — double StartTime = FPlatformTime::Seconds();
260 Объявляет — FDateTime Result = LowerLevel->GetTimeStamp(Filename);
261 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
262 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("GetTimeStamp return %llx [%fms]"), Result.GetTicks(), ThisTime)
263 Возвращает Result
```

<a id="sym-1214768"></a>

## FLoggedPlatformFile::SetTimeStamp

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 265 · function

```
void FLoggedPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 265–274

```
267 Объявляет — FString DataStr = FString::Printf(TEXT("SetTimeStamp %s"), Filename);
268 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
269 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
270 Объявляет — double StartTime = FPlatformTime::Seconds();
271 Вызывает LowerLevel->SetTimeStamp(Filename, DateTime)
272 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
273 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("SetTimeStamp [%fms]"), ThisTime)
```

<a id="sym-1214769"></a>

## FLoggedPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 275 · function

```
FDateTime FLoggedPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 275–285

```
277 Объявляет — FString DataStr = FString::Printf(TEXT("GetAccessTimeStamp %s"), Filename);
278 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
279 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
280 Объявляет — double StartTime = FPlatformTime::Seconds();
281 Объявляет — FDateTime Result = LowerLevel->GetAccessTimeStamp(Filename);
282 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
283 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("GetAccessTimeStamp return %llx [%fms]"), Result.GetTicks(), ThisTime)
284 Возвращает Result
```

<a id="sym-1214770"></a>

## FLoggedPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 286 · function

```
FString FLoggedPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 286–296

```
288 Объявляет — FString DataStr = FString::Printf(TEXT("GetFilenameOnDisk %s"), Filename);
289 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
290 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
291 Объявляет — double StartTime = FPlatformTime::Seconds();
292 Объявляет — FString Result = LowerLevel->GetFilenameOnDisk(Filename);
293 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
294 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("GetFilenameOnDisk return %s [%fms]"), *Result, ThisTime)
295 Возвращает Result
```

<a id="sym-1214771"></a>

## FLoggedPlatformFile::OpenRead

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 297 · function

```
IFileHandle * FLoggedPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 297–307

```
299 Объявляет — FString DataStr = FString::Printf(TEXT("OpenRead %s"), Filename);
300 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
301 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
302 Объявляет — double StartTime = FPlatformTime::Seconds();
303 Объявляет — IFileHandle* Result = LowerLevel->OpenRead(Filename, bAllowWrite);
304 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
305 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("OpenRead return %llx [%fms]"), uint64(Result), ThisTime)
306 Возвращает Result ? (new FLoggedFileHandle(Result, Filename, *this)) : Result
```

<a id="sym-1214772"></a>

## FLoggedPlatformFile::OpenWrite

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 308 · function

```
IFileHandle * FLoggedPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

AST · строки 308–318

```
310 Объявляет — FString DataStr = FString::Printf(TEXT("OpenWrite %s %d %d"), Filename, int32(bAppend), int32(bAllowRead));
311 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
312 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
313 Объявляет — double StartTime = FPlatformTime::Seconds();
314 Объявляет — IFileHandle* Result = LowerLevel->OpenWrite(Filename, bAppend, bAllowRead);
315 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
316 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("OpenWrite return %llx [%fms]"), uint64(Result), ThisTime)
317 Возвращает Result ? (new FLoggedFileHandle(Result, Filename, *this)) : Result
```

<a id="sym-1214773"></a>

## FLoggedPlatformFile::DirectoryExists

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 320 · function

```
bool FLoggedPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 320–330

```
322 Объявляет — FString DataStr = FString::Printf(TEXT("DirectoryExists %s"), Directory);
323 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
324 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
325 Объявляет — double StartTime = FPlatformTime::Seconds();
326 Объявляет — bool Result = LowerLevel->DirectoryExists(Directory);
327 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
328 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("DirectoryExists return %d [%fms]"), int32(Result), ThisTime)
329 Возвращает Result
```

<a id="sym-1214774"></a>

## FLoggedPlatformFile::CreateDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 331 · function

```
bool FLoggedPlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST · строки 331–341

```
333 Объявляет — FString DataStr = FString::Printf(TEXT("CreateDirectory %s"), Directory);
334 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
335 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
336 Объявляет — double StartTime = FPlatformTime::Seconds();
337 Объявляет — bool Result = LowerLevel->CreateDirectory(Directory);
338 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
339 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("CreateDirectory return %d [%fms]"), int32(Result), ThisTime)
340 Возвращает Result
```

<a id="sym-1214775"></a>

## FLoggedPlatformFile::DeleteDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 342 · function

```
bool FLoggedPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 342–352

```
344 Объявляет — FString DataStr = FString::Printf(TEXT("DeleteDirectory %s"), Directory);
345 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
346 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
347 Объявляет — double StartTime = FPlatformTime::Seconds();
348 Объявляет — bool Result = LowerLevel->DeleteDirectory(Directory);
349 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
350 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("DeleteDirectory return %d [%fms]"), int32(Result), ThisTime)
351 Возвращает Result
```

<a id="sym-1214776"></a>

## FLoggedPlatformFile::GetStatData

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 353 · function

```
FFileStatData FLoggedPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 353–363

```
355 Объявляет — FString DataStr = FString::Printf(TEXT("GetStatData %s"), FilenameOrDirectory);
356 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
357 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
358 Объявляет — double StartTime = FPlatformTime::Seconds();
359 Объявляет — FFileStatData Result = LowerLevel->GetStatData(FilenameOrDirectory);
360 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
361 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("GetStatData return %d [%fms]"), int32(Result.bIsValid), ThisTime)
362 Возвращает Result
```

<a id="sym-1214777"></a>

## FLoggedPlatformFile::FLogVisitor::FLogVisitor

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 369 · function

```
FLoggedPlatformFile::FLogVisitor::FLogVisitor(FDirectoryVisitor & InVisitor)
```

AST · строки 369–372

```
370 Инициализирует — : Visitor(InVisitor)
371 Пустое тело функции.
```

<a id="sym-1214778"></a>

## FLoggedPlatformFile::FLogVisitor::Visit

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 373 · function

```
bool FLoggedPlatformFile::FLogVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 373–381

```
375 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Visit %s %d"), FilenameOrDirectory, int32(bIsDirectory))
376 Объявляет — double StartTime = FPlatformTime::Seconds();
377 Объявляет — bool Result = Visitor.CallShouldVisitAndVisit(FilenameOrDirectory, bIsDirectory);
378 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
379 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Visit return %d [%fms]"), int32(Result), ThisTime)
380 Возвращает Result
```

<a id="sym-1214779"></a>

## FLoggedPlatformFile::IterateDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 384 · function

```
bool FLoggedPlatformFile::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 384–395

```
386 Объявляет — FString DataStr = FString::Printf(TEXT("IterateDirectory %s"), Directory);
387 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
388 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
389 Объявляет — double StartTime = FPlatformTime::Seconds();
390 Объявляет — FLogVisitor LogVisitor(Visitor);
391 Объявляет — bool Result = LowerLevel->IterateDirectory(Directory, LogVisitor);
392 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
393 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("IterateDirectory return %d [%fms]"), int32(Result), ThisTime)
394 Возвращает Result
```

<a id="sym-1214780"></a>

## FLoggedPlatformFile::IterateDirectoryRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 396 · function

```
bool FLoggedPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 396–407

```
398 Объявляет — FString DataStr = FString::Printf(TEXT("IterateDirectoryRecursively %s"), Directory);
399 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
400 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
401 Объявляет — double StartTime = FPlatformTime::Seconds();
402 Объявляет — FLogVisitor LogVisitor(Visitor);
403 Объявляет — bool Result = LowerLevel->IterateDirectoryRecursively(Directory, LogVisitor);
404 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
405 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("IterateDirectoryRecursively return %d [%fms]"), int32(Result), ThisTime)
406 Возвращает Result
```

<a id="sym-1214781"></a>

## FLoggedPlatformFile::FLogStatVisitor::FLogStatVisitor

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 413 · function

```
FLoggedPlatformFile::FLogStatVisitor::FLogStatVisitor(FDirectoryStatVisitor & InVisitor)
```

AST · строки 413–416

```
414 Инициализирует — : Visitor(InVisitor)
415 Пустое тело функции.
```

<a id="sym-1214782"></a>

## FLoggedPlatformFile::FLogStatVisitor::Visit

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 417 · function

```
bool FLoggedPlatformFile::FLogStatVisitor::Visit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

AST · строки 417–425

```
419 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Visit %s %d"), FilenameOrDirectory, int32(StatData.bIsDirectory))
420 Объявляет — double StartTime = FPlatformTime::Seconds();
421 Объявляет — bool Result = Visitor.CallShouldVisitAndVisit(FilenameOrDirectory, StatData);
422 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
423 Вызывает FILE_LOG(LogPlatformFile, Verbose, TEXT("Visit return %d [%fms]"), int32(Result), ThisTime)
424 Возвращает Result
```

<a id="sym-1214783"></a>

## FLoggedPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 428 · function

```
bool FLoggedPlatformFile::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

AST · строки 428–439

```
430 Объявляет — FString DataStr = FString::Printf(TEXT("IterateDirectoryStat %s"), Directory);
431 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
432 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
433 Объявляет — double StartTime = FPlatformTime::Seconds();
434 Объявляет — FLogStatVisitor LogVisitor(Visitor);
435 Объявляет — bool Result = LowerLevel->IterateDirectoryStat(Directory, LogVisitor);
436 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
437 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("IterateDirectoryStat return %d [%fms]"), int32(Result), ThisTime)
438 Возвращает Result
```

<a id="sym-1214784"></a>

## FLoggedPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 440 · function

```
bool FLoggedPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

AST · строки 440–451

```
442 Объявляет — FString DataStr = FString::Printf(TEXT("IterateDirectoryStatRecursively %s"), Directory);
443 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
444 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
445 Объявляет — double StartTime = FPlatformTime::Seconds();
446 Объявляет — FLogStatVisitor LogVisitor(Visitor);
447 Объявляет — bool Result = LowerLevel->IterateDirectoryStatRecursively(Directory, LogVisitor);
448 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
449 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("IterateDirectoryStatRecursively return %d [%fms]"), int32(Result), ThisTime)
450 Возвращает Result
```

<a id="sym-1214785"></a>

## FLoggedPlatformFile::DeleteDirectoryRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 453 · function

```
bool FLoggedPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

AST · строки 453–463

```
455 Объявляет — FString DataStr = FString::Printf(TEXT("DeleteDirectoryRecursively %s"), Directory);
456 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
457 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
458 Объявляет — double StartTime = FPlatformTime::Seconds();
459 Объявляет — bool Result = LowerLevel->DeleteDirectoryRecursively(Directory);
460 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
461 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("DeleteDirectoryRecursively return %d [%fms]"), int32(Result), ThisTime)
462 Возвращает Result
```

<a id="sym-1214786"></a>

## FLoggedPlatformFile::CopyFile

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 464 · function

```
bool FLoggedPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

AST · строки 464–474

```
466 Объявляет — FString DataStr = FString::Printf(TEXT("CopyFile %s %s"), To, From);
467 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
468 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
469 Объявляет — double StartTime = FPlatformTime::Seconds();
470 Объявляет — bool Result = LowerLevel->CopyFile(To, From, ReadFlags, WriteFlags);
471 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
472 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("CopyFile return %d [%fms]"), int32(Result), ThisTime)
473 Возвращает Result
```

<a id="sym-1214787"></a>

## FLoggedPlatformFile::OnHandleOpen

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 477 · function

```
void FLoggedPlatformFile::OnHandleOpen(const FString & Filename)
```

AST · строки 477–482

```
479 Объявляет — FScopeLock LogFileLock(&LogFileCritical);
480 Объявляет — int32& NumOpenHandles = OpenHandles.FindOrAdd(Filename);
481 Операция — NumOpenHandles++
```

<a id="sym-1214788"></a>

## FLoggedPlatformFile::OnHandleClosed

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 483 · function

```
void FLoggedPlatformFile::OnHandleClosed(const FString & Filename)
```

AST · строки 483–491

```
485 Объявляет — FScopeLock LogFileLock(&LogFileCritical);
486 Объявляет — int32& NumOpenHandles = OpenHandles.FindChecked(Filename);
487 Если (--NumOpenHandles == 0)
489   Вызывает OpenHandles.Remove(Filename)
```

<a id="sym-1214789"></a>

## FLoggedPlatformFile::HandleDumpCommand

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 492 · prototype

```
void FLoggedPlatformFile::HandleDumpCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192282)

<a id="sym-1214790"></a>

## FLoggedPlatformFile::OpenAsyncRead

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 494 · function

```
IAsyncReadFileHandle * FLoggedPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite=false)
```

AST · строки 494–505

```
496 Объявляет — FString DataStr = FString::Printf(TEXT("OpenAsyncRead %s"), Filename);
497 Вызывает SCOPED_NAMED_EVENT_FSTRING(DataStr, FColor::Emerald)
498 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("%s"), *DataStr)
499 Объявляет — double StartTime = FPlatformTime::Seconds();
500 Объявляет — IAsyncReadFileHandle* Result = LowerLevel->OpenAsyncRead(Filename, bAllowWrite);
501 Объявляет — double ThisTime = (FPlatformTime::Seconds() - StartTime) / 1000.0;
502 Вызывает FILE_LOG(LogPlatformFile, Log, TEXT("OpenAsyncRead return %llx [%fms]"), uint64(Result), ThisTime)
504 Возвращает Result
```

<a id="sym-1214791"></a>

## FLoggedPlatformFile::OpenMappedEx

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 506 · prototype

```
FOpenMappedResult FLoggedPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192285)

<a id="sym-1214792"></a>

## FLoggedPlatformFile::OpenMappedEx2

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 507 · prototype

```
FOpenMappedResult FLoggedPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192286)

<a id="sym-1214793"></a>

## FLoggedPlatformFile::SetAsyncMinimumPriority

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 509 · function

```
void FLoggedPlatformFile::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags Priority)
```

Передаёт управление LowerLevel->SetAsyncMinimumPriority с аргументами Priority. Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает LowerLevel->SetAsyncMinimumPriority(Priority)
```

<a id="sym-1214794"></a>

## FLoggedPlatformFile::FileJournalIsAvailable

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 513 · function

```
bool FLoggedPlatformFile::FileJournalIsAvailable(const TCHAR * VolumeOrPath=nullptr,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalIsAvailable с аргументами VolumeOrPath, OutErrorLevel, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–517

```
516 Возвращает LowerLevel->FileJournalIsAvailable(VolumeOrPath, OutErrorLevel, OutError)
```

<a id="sym-1214795"></a>

## FLoggedPlatformFile::FileJournalIterateDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 518 · function

```
bool FLoggedPlatformFile::FileJournalIterateDirectory(const TCHAR * Directory,FDirectoryJournalVisitorFunc Visitor,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalIterateDirectory с аргументами Directory, Visitor, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–522

```
521 Возвращает LowerLevel->FileJournalIterateDirectory(Directory, Visitor, OutError)
```

<a id="sym-1214796"></a>

## FLoggedPlatformFile::FileJournalGetLatestEntry

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 523 · function

```
EFileJournalResult FLoggedPlatformFile::FileJournalGetLatestEntry(const TCHAR * VolumeName,FFileJournalId & OutJournalId,FFileJournalEntryHandle & OutEntryHandle,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalGetLatestEntry с аргументами VolumeName, OutJournalId, OutEntryHandle, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–527

```
526 Возвращает LowerLevel->FileJournalGetLatestEntry(VolumeName, OutJournalId, OutEntryHandle, OutError)
```

<a id="sym-1214797"></a>

## FLoggedPlatformFile::FileJournalReadModified

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 528 · function

```
EFileJournalResult FLoggedPlatformFile::FileJournalReadModified(const TCHAR * VolumeName,const FFileJournalId & JournalIdOfStartingEntry,const FFileJournalEntryHandle & StartingJournalEntry,TMap<FFileJournalFileHandle,FString> & KnownDirectories,TSet<FString> & OutModifiedDirectories,FFileJournalEntryHandle & OutNextJournalEntry,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalReadModified с аргументами VolumeName, JournalIdOfStartingEntry, StartingJournalEntry, KnownDirectories, OutModifiedDirectories, OutNextJournalEntry, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–535

```
533 Возвращает LowerLevel->FileJournalReadModified(VolumeName, JournalIdOfStartingEntry, StartingJournalEntry, KnownDirectories, OutModifiedDirectories, OutNextJournalEntry, OutError)
```

<a id="sym-1214798"></a>

## FLoggedPlatformFile::FileJournalGetFileData

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 536 · function

```
FFileJournalData FLoggedPlatformFile::FileJournalGetFileData(const TCHAR * FilenameOrDirectory,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalGetFileData с аргументами FilenameOrDirectory, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–540

```
539 Возвращает LowerLevel->FileJournalGetFileData(FilenameOrDirectory, OutError)
```

<a id="sym-1214799"></a>

## FLoggedPlatformFile::FileJournalGetVolumeName

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 541 · function

```
FString FLoggedPlatformFile::FileJournalGetVolumeName(FStringView InPath)
```

Возвращает результат LowerLevel->FileJournalGetVolumeName с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает LowerLevel->FileJournalGetVolumeName(InPath)
```

<a id="sym-1214800"></a>

## FLoggedPlatformFile::FileJournalGetMaximumSize

Source/Runtime/Core/Public/HAL/IPlatformFileLogWrapper.h, строка 545 · function

```
uint64 FLoggedPlatformFile::FileJournalGetMaximumSize(const TCHAR * VolumeOrPath=nullptr,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr) const
```

Возвращает результат LowerLevel->FileJournalGetMaximumSize с аргументами VolumeOrPath, OutErrorLevel, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–549

```
548 Возвращает LowerLevel->FileJournalGetMaximumSize(VolumeOrPath, OutErrorLevel, OutError)
```

<a id="sym-1214801"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 42 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlatformFileManagedStorage,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1214802"></a>

## ManagedStorageInternal::IsUnderDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 49 · prototype

```
bool ManagedStorageInternal::IsUnderDirectory(const FString & InPath,const FString & InDirectory)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192294)

Комментарий исходника

```
Same as FPaths::IsUnderDirectory, but assume the paths are already full
Also is *always* case insensitive since we are concerned with filtering and
not whether a directory actually exists.
```

<a id="sym-1214803"></a>

## FPersistentManagedFile::IsValid

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 57 · function

```
bool FPersistentManagedFile::IsValid() const
```

Результат определяет оператор >= для левого операнда Category и правого операнда 0.

AST · строки 57–57

```
57 Возвращает Category >= 0
```

<a id="sym-1214804"></a>

## FPersistentManagedFile::operator bool

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 58 · function

```
FPersistentManagedFile::operator bool() const
```

Результат определяет оператор >= для левого операнда Category и правого операнда 0.

Границы Ctags · строки 58–58

```
58 Возвращает Category >= 0
```

<a id="sym-1214805"></a>

## FPersistentManagedFile::HasFailedTryToManage

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 61 · function

```
bool FPersistentManagedFile::HasFailedTryToManage() const
```

Возвращает результат FullFilename.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает FullFilename.IsEmpty()
```

<a id="sym-1214806"></a>

## FPersistentManagedFile::SetHasFailedTryToManage

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 62 · function

```
void FPersistentManagedFile::SetHasFailedTryToManage()
```

Передаёт управление FullFilename.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает FullFilename.Empty()
```

<a id="sym-1214807"></a>

## FPersistentManagedFile::Clear

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 64 · function

```
void FPersistentManagedFile::Clear()
```

Выполняет присваивание Category из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в Category значение INDEX_NONE
```

<a id="sym-1214808"></a>

## FManagedStorageFileLockRegistry::GetLock

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 75 · function

```
FCriticalSection * FManagedStorageFileLockRegistry::GetLock(const FString & InFilename)
```

AST · строки 75–85

```
77 Объявляет — uint32 KeyHash = GetTypeHash(InFilename);
79 Объявляет — FScopeLock Lock(&FileLockMapCS);
81 Объявляет — FLockData& LockData = FileLockMap.FindOrAddByHash(KeyHash, InFilename);
82 Операция — ++LockData.RefCount
84 Возвращает LockData.CS.Get()
```

<a id="sym-1214809"></a>

## FManagedStorageFileLockRegistry::ReleaseLock

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 87 · function

```
void FManagedStorageFileLockRegistry::ReleaseLock(const FString & InFilename)
```

AST · строки 87–102

```
89 Объявляет — uint32 KeyHash = GetTypeHash(InFilename);
91 Объявляет — FScopeLock Lock(&FileLockMapCS);
93 Объявляет — FLockData* LockData = FileLockMap.FindByHash(KeyHash, InFilename);
94 Вызывает check(LockData)
96 Операция — --LockData->RefCount
98 Если (LockData->RefCount == 0)
100   Вызывает FileLockMap.RemoveByHash(KeyHash, InFilename)
```

<a id="sym-1214810"></a>

## FManagedStorageFileLockRegistry::GetRegistryLock

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 105 · function

```
FCriticalSection * FManagedStorageFileLockRegistry::GetRegistryLock() const
```

Применяет унарный оператор & к FileLockMapCS и возвращает результат.

AST · строки 105–108

```
107 Возвращает &FileLockMapCS
```

<a id="sym-1214811"></a>

## FManagedStorageFileLockRegistry::ForEachFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 110 · function

```
void FManagedStorageFileLockRegistry::ForEachFile(const UE::FDeferLock & SkipLock,TFunctionRef<void (const FString &)> Function) const
```

AST · строки 110–116

```
112 Перебор — for (const TPair<FString, FLockData>& Pair : FileLockMap)
114   Вызывает Function(Pair.Key)
```

<a id="sym-1214812"></a>

## FManagedStorageFileLockRegistry::ForEachFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 118 · function

```
void FManagedStorageFileLockRegistry::ForEachFile(TFunctionRef<void (const FString &)> Function) const
```

AST · строки 118–122

```
120 Объявляет — FScopeLock Lock(&FileLockMapCS);
121 Вызывает ForEachFile(UE::DeferLock, Function)
```

<a id="sym-1214813"></a>

## FManagedStorageScopeFileLock::FManagedStorageScopeFileLock

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 139 · function

```
FManagedStorageScopeFileLock::FManagedStorageScopeFileLock(FPersistentManagedFile InManagedFile)
```

AST · строки 139–143

```
140 Инициализирует — : ManagedFile(MoveTemp(InManagedFile))
142 Вызывает Lock()
```

<a id="sym-1214814"></a>

## FManagedStorageScopeFileLock::~FManagedStorageScopeFileLock

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 145 · function

```
FManagedStorageScopeFileLock::~FManagedStorageScopeFileLock()
```

Передаёт управление Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Unlock()
```

<a id="sym-1214815"></a>

## FManagedStorageScopeFileLock::FManagedStorageScopeFileLock

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 150 · prototype

```
FManagedStorageScopeFileLock::FManagedStorageScopeFileLock(const FManagedStorageScopeFileLock &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1214816"></a>

## FManagedStorageScopeFileLock::operator =

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 151 · prototype

```
FManagedStorageScopeFileLock & FManagedStorageScopeFileLock::operator =(const FManagedStorageScopeFileLock &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1214817"></a>

## FManagedStorageScopeFileLock::FManagedStorageScopeFileLock

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 153 · prototype

```
FManagedStorageScopeFileLock::FManagedStorageScopeFileLock(FManagedStorageScopeFileLock && InOther)
```

Явное объявление · строки 153–153

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1214818"></a>

## FManagedStorageScopeFileLock::operator =

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 154 · prototype

```
FManagedStorageScopeFileLock & FManagedStorageScopeFileLock::operator =(FManagedStorageScopeFileLock && InOther)
```

Явное объявление · строки 154–154

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1214819"></a>

## FManagedStorageScopeFileLock::Unlock

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 156 · prototype

```
void FManagedStorageScopeFileLock::Unlock()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192295)

<a id="sym-1214820"></a>

## FManagedStorageScopeFileLock::Lock

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 159 · prototype

```
void FManagedStorageScopeFileLock::Lock()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192296)

<a id="sym-1214821"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 172 · prototype

```
ENUM_CLASS_FLAGS(EPersistentStorageManagerFileSizeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1214822"></a>

## FPersistentStorageCategory::FPersistentStorageCategory

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 177 · function

```
FPersistentStorageCategory::FPersistentStorageCategory(FString InCategoryName,TArray<FString> InDirectories,const int64 InQuota,const int64 InOptionalQuota)
```

AST · строки 177–184

```
178 Инициализирует — : CategoryName(MoveTemp(InCategoryName)) , Directories(MoveTemp(InDirectories)) , StorageQuota(InQuota) , OptionalStorageQuota(InOptionalQuota)
183 Вызывает check(OptionalStorageQuota < StorageQuota || StorageQuota <= 0)
```

<a id="sym-1214823"></a>

## FPersistentStorageCategory::GetCategoryName

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 186 · function

```
const FString & FPersistentStorageCategory::GetCategoryName() const
```

Границы Ctags · строки 186–189

```
188 Возвращает CategoryName
```

<a id="sym-1214824"></a>

## FPersistentStorageCategory::GetCategoryQuota

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 191 · function

```
int64 FPersistentStorageCategory::GetCategoryQuota() const
```

AST · строки 191–194

```
193 Возвращает StorageQuota
```

<a id="sym-1214825"></a>

## FPersistentStorageCategory::GetCategoryOptionalQuota

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 196 · function

```
int64 FPersistentStorageCategory::GetCategoryOptionalQuota() const
```

AST · строки 196–199

```
198 Возвращает OptionalStorageQuota
```

<a id="sym-1214826"></a>

## FPersistentStorageCategory::GetUsedSize

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 201 · function

```
int64 FPersistentStorageCategory::GetUsedSize() const
```

AST · строки 201–204

```
203 Возвращает UsedQuota
```

<a id="sym-1214827"></a>

## FPersistentStorageCategory::GetAvailableSize

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 206 · function

```
int64 FPersistentStorageCategory::GetAvailableSize() const
```

AST · строки 206–214

```
208 Объявляет — int64 ActualStorageQuota = StorageQuota;
209 Если (ActualStorageQuota < 0)
211   Записывает в ActualStorageQuota значение MAX_int64
213 Возвращает ActualStorageQuota - UsedQuota
```

<a id="sym-1214828"></a>

## FPersistentStorageCategory::IsInCategory

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 216 · function

```
bool FPersistentStorageCategory::IsInCategory(const FString & Path) const
```

Возвращает результат ShouldManageFile с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает ShouldManageFile(Path)
```

<a id="sym-1214829"></a>

## FPersistentStorageCategory::IsCategoryFull

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 221 · function

```
bool FPersistentStorageCategory::IsCategoryFull() const
```

AST · строки 221–224

```
223 Возвращает GetAvailableSize() <= 0
```

<a id="sym-1214830"></a>

## FPersistentStorageCategory::AddOrUpdateFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 226 · function

```
EPersistentStorageManagerFileSizeFlags FPersistentStorageCategory::AddOrUpdateFile(const FString & Filename,const int64 FileSize,EPersistentStorageManagerFileSizeFlags Flags)
```

AST · строки 226–250

```
228 Объявляет — uint32 KeyHash = GetTypeHash(Filename);
230 Объявляет — int64 OldFileSize = 0;
232 Объявляет — FReadScopeLock ScopeLock(FileSizesLock);
233 Объявляет — int64* pOldFileSize = FileSizes.FindByHash(KeyHash, Filename);
234 Если (pOldFileSize)
236   Записывает в OldFileSize значение *pOldFileSize
240 Объявляет — EPersistentStorageManagerFileSizeFlags Result = TryUpdateQuota(OldFileSize, FileSize, Flags);
241 Если (Result == EPersistentStorageManagerFileSizeFlags::None)
243   Объявляет — FWriteScopeLock ScopeLock(FileSizesLock);
244   Вызывает FileSizes.AddByHash(KeyHash, Filename, FileSize)
246   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Verbose, "File %ls is added to category %ls", *Filename, *CategoryName)
249 Возвращает Result
```

<a id="sym-1214831"></a>

## FPersistentStorageCategory::RemoveFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 252 · function

```
bool FPersistentStorageCategory::RemoveFile(const FString & Filename)
```

AST · строки 252–270

```
254 Вызывает FileSizesLock.WriteLock()
256 Объявляет — int64 OldSize;
257 Если (FileSizes.RemoveAndCopyValue(Filename, OldSize))
259   Вызывает FileSizesLock.WriteUnlock()
261   Обновляет UsedQuota операцией -= с OldSize
263   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Verbose, "File %ls is removed from category %ls", *Filename, *CategoryName)
265   Возвращает true
268 Вызывает FileSizesLock.WriteUnlock()
269 Возвращает false
```

<a id="sym-1214832"></a>

## FPersistentStorageCategory::ForEachFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 272 · function

```
void FPersistentStorageCategory::ForEachFile(TFunctionRef<void (const FString &)> Function) const
```

AST · строки 272–279

```
274 Объявляет — FReadScopeLock ScopeLock(FileSizesLock);
275 Перебор — for (const TPair<FString, int64>& Pair : FileSizes)
277   Вызывает Function(Pair.Key)
```

<a id="sym-1214833"></a>

## FPersistentStorageCategory::GetDirectories

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 281 · function

```
const TArray<FString> & FPersistentStorageCategory::GetDirectories() const
```

Границы Ctags · строки 281–281

```
281 Возвращает Directories
```

<a id="sym-1214834"></a>

## FPersistentStorageCategory::CategoryStat::Print

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 285 · function

```
FString FPersistentStorageCategory::CategoryStat::Print() const
```

AST с фрагментами · строки 285–295

```
287 Если (TotalSize < 0)
289   Возвращает FString::Printf(TEXT("Category %s: %.3f MiB (%" INT64_FMT ") / unlimited used"), *CategoryName, (float)UsedSize / 1024.f / 1024.f, UsedSize)
291 Иначе
293   Возвращает FString::Printf(TEXT("Category %s: %.3f MiB (%" INT64_FMT ") / %.3f MiB used"), *CategoryName, (float)UsedSize / 1024.f / 1024.f, UsedSize, (float)TotalSize / 1024.f / 1024.f)
```

<a id="sym-1214835"></a>

## FPersistentStorageCategory::GetStat

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 306 · function

```
CategoryStat FPersistentStorageCategory::GetStat() const
```

AST · строки 306–310

```
308 Объявляет — FReadScopeLock ScopeLock(FileSizesLock);
309 Возвращает CategoryStat{ CategoryName, UsedQuota, StorageQuota, OptionalStorageQuota, FileSizes, Directories }
```

<a id="sym-1214836"></a>

## FPersistentStorageCategory::GetLockRegistry

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 312 · function

```
FManagedStorageFileLockRegistry & FPersistentStorageCategory::GetLockRegistry()
```

Границы Ctags · строки 312–312

```
312 Возвращает FileLockRegistry
```

<a id="sym-1214837"></a>

## FPersistentStorageCategory::GetLockRegistry

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 313 · function

```
const FManagedStorageFileLockRegistry & FPersistentStorageCategory::GetLockRegistry() const
```

Границы Ctags · строки 313–313

```
313 Возвращает FileLockRegistry
```

<a id="sym-1214838"></a>

## FPersistentStorageCategory::TryUpdateQuota

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 316 · function

```
EPersistentStorageManagerFileSizeFlags FPersistentStorageCategory::TryUpdateQuota(const int64 OldFileSize,const int64 NewFileSize,EPersistentStorageManagerFileSizeFlags Flags)
```

AST · строки 316–350

```
318 Вызывает check(OldFileSize >= 0)
319 Вызывает check(NewFileSize >= 0)
321 Если (NewFileSize <= OldFileSize)
323   Обновляет UsedQuota операцией -= с (OldFileSize - NewFileSize)
324   Возвращает EPersistentStorageManagerFileSizeFlags::None
327 Если (EnumHasAnyFlags(Flags, EPersistentStorageManagerFileSizeFlags::OnlyUpdateIfLess))
329   Возвращает EPersistentStorageManagerFileSizeFlags::OnlyUpdateIfLess
332 Если (EnumHasAnyFlags(Flags, EPersistentStorageManagerFileSizeFlags::RespectQuota) && StorageQuota >= 0)
334   Объявляет — int64 OldUsedQuota = UsedQuota;
335   Объявляет — int64 NewUsedQuota;
336   Тело цикла — do
338     Записывает в NewUsedQuota значение OldUsedQuota + (NewFileSize - OldFileSize)
339     Если (NewUsedQuota > StorageQuota)
341       Возвращает EPersistentStorageManagerFileSizeFlags::RespectQuota
336   Условие продолжения — (!UsedQuota.compare_exchange_weak(OldUsedQuota, NewUsedQuota))
345   Возвращает EPersistentStorageManagerFileSizeFlags::None
348 Обновляет UsedQuota операцией += с (NewFileSize - OldFileSize)
349 Возвращает EPersistentStorageManagerFileSizeFlags::None
```

<a id="sym-1214839"></a>

## FPersistentStorageCategory::ShouldManageFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 352 · function

```
bool FPersistentStorageCategory::ShouldManageFile(const FString & Filename) const
```

AST · строки 352–363

```
354 Перебор — for (const FString& Directory : Directories)
356   Если (ManagedStorageInternal::IsUnderDirectory(Filename, Directory))
358     Возвращает true
362 Возвращает false
```

<a id="sym-1214840"></a>

## FPersistentStorageManager::IsReady

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 385 · function

```
bool FPersistentStorageManager::IsReady()
```

AST · строки 385–392

```
391 Возвращает GConfig && GConfig->IsReadyForUse() && FCommandLine::IsInitialized() && !GIsCriticalError
```

<a id="sym-1214841"></a>

## FPersistentStorageManager::Get

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 395 · prototype

```
FPersistentStorageManager & FPersistentStorageManager::Get()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192297)

Комментарий исходника

```
Singleton access *
```

<a id="sym-1214842"></a>

## FPersistentStorageManager::FPersistentStorageManager

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 397 · prototype

```
FPersistentStorageManager::FPersistentStorageManager()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192298)

<a id="sym-1214843"></a>

## FPersistentStorageManager::Initialize

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 399 · function

```
void FPersistentStorageManager::Initialize()
```

AST · строки 399–459

```
401 Если (bInitialized)
403   Завершает вызов без значения
407 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, []() { class FInitStorageVisitor : public IPlatformFile::FDirectoryVisitor { public: FInitStorageVisitor() : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) // Go wide with parallel file scan {} virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (FilenameOrDirectory && !bIsDirectory) { FPersistentStorageManager& Man = FPersistentStorageManager::Get(); if (FPersistentManagedFile File = Man.TryManageFile(FilenameOrDirectory)) { FManagedStorageScopeFileLock ScopeFileLock(File); // This must be done under the lock because another thread may be modifying or deleting the file while we scan FFileStatData StatData = IPlatformFile::GetPlatformPhysical().GetStatData(FilenameOrDirectory); if (ensureAlways(StatData.bIsValid)) { if (!ensureAlways(StatData.FileSize >= 0)) { UE_LOGF(LogPlatformFileManagedStorage, Error, "Invalid File Size for %ls!", FilenameOrDirectory); } Man.AddOrUpdateFile(File, StatData.FileSize); } else { UE_LOGF(LogPlatformFileManagedStorage, Error, "Invalid Stat Data for %ls!", FilenameOrDirectory); } } } return true; } }; FInitStorageVisitor Visitor; for (const FString& RootDir : FPersistentStorageManager::Get().GetRootDirectories()) { UE_LOGF(LogPlatformFileManagedStorage, Display, "Scan directory %ls", *RootDir); IPlatformFile::GetPlatformPhysical().IterateDirectoryRecursively(*RootDir, Visitor); } UE_LOGF(LogPlatformFileManagedStorage, Display, "Done scanning root directories"); })
458 Записывает в bInitialized значение true
```

<a id="sym-1214844"></a>

## FPersistentStorageManager::Initialize::__anon373c90090102

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 408 · function

```
FPersistentStorageManager::Initialize::__anon373c90090102()
```

Лямбда AST · строки 408–456

```
407 Захват лямбды — []
409 Операция — class FInitStorageVisitor : public IPlatformFile::FDirectoryVisitor { public: FInitStorageVisitor() : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) // Go wide with parallel file scan {} virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (FilenameOrDirectory && !bIsDirectory) { FPersistentStorageManager& Man = FPersistentStorageManager::Get(); if (FPersistentManagedFile File = Man.TryManageFile(FilenameOrDirectory)) { FManagedStorageScopeFileLock ScopeFileLock(File); // This must be done under the lock because another thread may be modifying or deleting the file while we scan FFileStatData StatData = IPlatformFile::GetPlatformPhysical().GetStatData(FilenameOrDirectory); if (ensureAlways(StatData.bIsValid)) { if (!ensureAlways(StatData.FileSize >= 0)) { UE_LOGF(LogPlatformFileManagedStorage, Error, "Invalid File Size for %ls!", FilenameOrDirectory); } Man.AddOrUpdateFile(File, StatData.FileSize); } else { UE_LOGF(LogPlatformFileManagedStorage, Error, "Invalid Stat Data for %ls!", FilenameOrDirectory); } } } return true; } }
446 Объявляет — FInitStorageVisitor Visitor;
448 Перебор — for (const FString& RootDir : FPersistentStorageManager::Get().GetRootDirectories())
450   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Display, "Scan directory %ls", *RootDir)
452   Вызывает IPlatformFile::GetPlatformPhysical().IterateDirectoryRecursively(*RootDir, Visitor)
455 Вызывает UE_LOGF(LogPlatformFileManagedStorage, Display, "Done scanning root directories")
```

<a id="sym-1214845"></a>

## FPersistentStorageManager::Initialize::__anon373c90090102::FInitStorageVisitor::FInitStorageVisitor

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 412 · function

```
FPersistentStorageManager::Initialize::__anon373c90090102::FInitStorageVisitor::FInitStorageVisitor()
```

AST · строки 412–413

```
412 Инициализирует — : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe)
413 Пустое тело функции.
```

<a id="sym-1214846"></a>

## FPersistentStorageManager::Initialize::__anon373c90090102::FInitStorageVisitor::Visit

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 415 · function

```
bool FPersistentStorageManager::Initialize::__anon373c90090102::FInitStorageVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 415–443

```
417 Если (FilenameOrDirectory && !bIsDirectory)
419   Объявляет — FPersistentStorageManager& Man = FPersistentStorageManager::Get();
420   Если (FPersistentManagedFile File = Man.TryManageFile(FilenameOrDirectory))
422     Объявляет — FManagedStorageScopeFileLock ScopeFileLock(File);
425     Объявляет — FFileStatData StatData = IPlatformFile::GetPlatformPhysical().GetStatData(FilenameOrDirectory);
426     Если (ensureAlways(StatData.bIsValid))
428       Если (!ensureAlways(StatData.FileSize >= 0))
430         Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Invalid File Size for %ls!", FilenameOrDirectory)
433       Вызывает Man.AddOrUpdateFile(File, StatData.FileSize)
435     Иначе
437       Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Invalid Stat Data for %ls!", FilenameOrDirectory)
442 Возвращает true
```

<a id="sym-1214847"></a>

## FPersistentStorageManager::TryManageFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 461 · function

```
FPersistentManagedFile FPersistentStorageManager::TryManageFile(const FString & Filename)
```

AST · строки 461–469

```
463 Объявляет — FPersistentManagedFile OutFile;
464 Записывает в OutFile.FullFilename значение FPaths::ConvertRelativePathToFull(Filename)
466 Вызывает TryManageFileInternal(OutFile)
468 Возвращает OutFile
```

<a id="sym-1214848"></a>

## FPersistentStorageManager::TryManageFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 471 · function

```
FPersistentManagedFile FPersistentStorageManager::TryManageFile(FString && Filename)
```

AST · строки 471–479

```
473 Объявляет — FPersistentManagedFile OutFile;
474 Записывает в OutFile.FullFilename значение FPaths::ConvertRelativePathToFull(MoveTemp(Filename))
476 Вызывает TryManageFileInternal(OutFile)
478 Возвращает OutFile
```

<a id="sym-1214849"></a>

## FPersistentStorageManager::TryManageFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 481 · function

```
bool FPersistentStorageManager::TryManageFile(FPersistentManagedFile & InOutFile)
```

AST · строки 481–491

```
483 Вызывает check(!InOutFile.IsValid())
484 Вызывает TryManageFileInternal(InOutFile)
485 Если (InOutFile.IsValid())
487   Возвращает true
489 Вызывает InOutFile.SetHasFailedTryToManage()
490 Возвращает false
```

<a id="sym-1214850"></a>

## FPersistentStorageManager::TryManageFileInternal

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 494 · function

```
void FPersistentStorageManager::TryManageFileInternal(FPersistentManagedFile & OutFile)
```

AST · строки 494–512

```
496 Объявляет — int32 CategoryIndex = 0;
497 Перебор — for (const FPersistentStorageCategory& Category : Categories.GetCategories())
499   Если (Category.IsInCategory(OutFile.FullFilename))
501     Записывает в OutFile.Category значение CategoryIndex
502     Завершает вызов без значения
504   Операция — ++CategoryIndex
507 Объявляет — bool bIsUnderRootDir = !!Algo::FindByPredicate(RootDirectories.GetRootDirectories(), [&OutFile](const FString& RootDir) { return ManagedStorageInternal::IsUnderDirectory(OutFile.FullFilename, RootDir); });
508 Если (bIsUnderRootDir)
510   Записывает в OutFile.Category значение Categories.GetDefaultCategoryIndex()
```

<a id="sym-1214851"></a>

## FPersistentStorageManager::TryManageFileInternal::__anon373c90090202

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 507 · function

```
FPersistentStorageManager::TryManageFileInternal::__anon373c90090202(const FString& RootDir)
```

Лямбда AST · строки 507–507

```
507 Захват лямбды — [&OutFile]
507 Возвращает ManagedStorageInternal::IsUnderDirectory(OutFile.FullFilename, RootDir)
```

<a id="sym-1214852"></a>

## FPersistentStorageManager::AddOrUpdateFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 515 · function

```
EPersistentStorageManagerFileSizeFlags FPersistentStorageManager::AddOrUpdateFile(const FPersistentManagedFile & File,const int64 FileSize,EPersistentStorageManagerFileSizeFlags Flags=EPersistentStorageManagerFileSizeFlags::None)
```

AST · строки 515–524

```
518 Если (!File)
520   Возвращает EPersistentStorageManagerFileSizeFlags::None
523 Возвращает Categories.GetCategories()[File.Category].AddOrUpdateFile(File.FullFilename, FileSize, Flags)
```

<a id="sym-1214853"></a>

## FPersistentStorageManager::RemoveFileFromManager

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 526 · function

```
bool FPersistentStorageManager::RemoveFileFromManager(FPersistentManagedFile & File)
```

AST · строки 526–534

```
528 Если (!File)
530   Возвращает false
533 Возвращает Categories.GetCategories()[File.Category].RemoveFile(File.FullFilename)
```

<a id="sym-1214854"></a>

## FPersistentStorageManager::GetTotalUsedSize

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 536 · function

```
int64 FPersistentStorageManager::GetTotalUsedSize() const
```

AST · строки 536–545

```
538 Объявляет — int64 TotalUsedSize = 0LL;
539 Перебор — for(const FPersistentStorageCategory& Category : Categories.GetCategories())
541   Обновляет TotalUsedSize операцией += с Category.GetUsedSize()
544 Возвращает TotalUsedSize
```

<a id="sym-1214855"></a>

## FPersistentStorageManager::GetPersistentStorageUsage

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 556 · function

```
bool FPersistentStorageManager::GetPersistentStorageUsage(FString Path,int64 & UsedSpace,int64 & RemainingSpace,int64 & Quota,int64 * OptionalQuota=nullptr)
```

AST · строки 556–575

```
558 Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(MoveTemp(Path));
560 Перебор — for (const FPersistentStorageCategory& Category : Categories.GetCategories())
562   Если (Category.IsInCategory(FullPath))
564     Записывает в UsedSpace значение Category.GetUsedSize()
565     Записывает в RemainingSpace значение Category.GetAvailableSize()
566     Записывает в Quota значение Category.GetCategoryQuota()
567     Если (OptionalQuota != nullptr)
569       Записывает в *OptionalQuota значение Category.GetCategoryOptionalQuota()
571     Возвращает true
574 Возвращает false
```

<a id="sym-1214856"></a>

## FPersistentStorageManager::GetPersistentStorageUsageByCategory

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 577 · function

```
bool FPersistentStorageManager::GetPersistentStorageUsageByCategory(const FString & InCategory,int64 & UsedSpace,int64 & RemainingSpace,int64 & Quota,int64 * OptionalQuota=nullptr)
```

AST · строки 577–592

```
579 Объявляет — FPersistentStorageCategory* Category = Algo::FindBy(Categories.GetCategories(), InCategory, [](const FPersistentStorageCategory& Cat) { return Cat.GetCategoryName(); });
580 Если (Category)
582   Записывает в UsedSpace значение Category->GetUsedSize()
583   Записывает в RemainingSpace значение Category->GetAvailableSize()
584   Записывает в Quota значение Category->GetCategoryQuota()
585   Если (OptionalQuota != nullptr)
587     Записывает в *OptionalQuota значение Category->GetCategoryOptionalQuota()
589   Возвращает true
591 Возвращает false
```

<a id="sym-1214857"></a>

## FPersistentStorageManager::GetPersistentStorageUsageByCategory::__anon373c90090302

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 579 · function

```
FPersistentStorageManager::GetPersistentStorageUsageByCategory::__anon373c90090302(const FPersistentStorageCategory& Cat)
```

Лямбда AST · строки 579–579

```
579 Захват лямбды — []
579 Возвращает Cat.GetCategoryName()
```

<a id="sym-1214858"></a>

## FPersistentStorageManager::GetPersistentStorageSize

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 600 · function

```
bool FPersistentStorageManager::GetPersistentStorageSize(int64 & UsedSpace,int64 & RequiredSpace,int64 & OptionalSpace) const
```

AST · строки 600–609

```
602 Перебор — for (const FPersistentStorageCategory& Category : Categories.GetCategories())
604   Обновляет UsedSpace операцией += с Category.GetUsedSize()
605   Обновляет RequiredSpace операцией += с Category.GetCategoryQuota()
606   Обновляет OptionalSpace операцией += с Category.GetCategoryOptionalQuota()
608 Возвращает true
```

<a id="sym-1214859"></a>

## FPersistentStorageManager::IsInitialized

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 611 · function

```
bool FPersistentStorageManager::IsInitialized() const
```

AST · строки 611–614

```
613 Возвращает bInitialized
```

<a id="sym-1214860"></a>

## FPersistentStorageManager::IsCategoryForFileFull

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 616 · function

```
bool FPersistentStorageManager::IsCategoryForFileFull(const FPersistentManagedFile & File) const
```

AST · строки 616–624

```
618 Если (!File)
620   Возвращает false
623 Возвращает Categories.GetCategories()[File.Category].IsCategoryFull()
```

<a id="sym-1214861"></a>

## FPersistentStorageManager::GenerateCategoryStats

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 626 · function

```
TMap<FString,FPersistentStorageCategory::CategoryStat> FPersistentStorageManager::GenerateCategoryStats() const
```

AST · строки 626–637

```
628 Объявляет — TMap<FString, FPersistentStorageCategory::CategoryStat> CategoryStats;
629 Вызывает CategoryStats.Reserve(Categories.GetCategories().Num())
631 Перебор — for (const FPersistentStorageCategory& Category : Categories.GetCategories())
633   Вызывает CategoryStats.Add(Category.GetCategoryName(), Category.GetStat())
636 Возвращает CategoryStats
```

<a id="sym-1214862"></a>

## FPersistentStorageManager::GetCategoryStat

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 639 · function

```
TOptional<FPersistentStorageCategory::CategoryStat> FPersistentStorageManager::GetCategoryStat(const FString & InCategory) const
```

AST · строки 639–653

```
641 Объявляет — TOptional<FPersistentStorageCategory::CategoryStat> Result;
643 Перебор — for (const FPersistentStorageCategory& Category : Categories.GetCategories())
645   Если (Category.GetCategoryName() == InCategory)
647     Вызывает Result.Emplace(Category.GetStat())
648     Выходит из ближайшего цикла или switch — break;
652 Возвращает Result
```

<a id="sym-1214863"></a>

## FPersistentStorageManager::GetRootDirectories

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 655 · function

```
TArrayView<const FString> FPersistentStorageManager::GetRootDirectories() const
```

Возвращает результат RootDirectories.GetRootDirectories без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–655

```
655 Возвращает RootDirectories.GetRootDirectories()
```

<a id="sym-1214864"></a>

## FPersistentStorageManager::FCategoryInfo::FCategoryInfo

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 665 · prototype

```
FPersistentStorageManager::FCategoryInfo::FCategoryInfo(TArray<FPersistentStorageCategory> && InCategories,int32 InDefaultCategory)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192302)

<a id="sym-1214865"></a>

## FPersistentStorageManager::FCategoryInfo::GetCategories

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 667 · function

```
TArrayView<FPersistentStorageCategory> FPersistentStorageManager::FCategoryInfo::GetCategories()
```

Возвращает результат MakeArrayView с аргументами Categories. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–667

```
667 Возвращает MakeArrayView(Categories)
```

<a id="sym-1214866"></a>

## FPersistentStorageManager::FCategoryInfo::GetCategories

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 668 · function

```
TArrayView<const FPersistentStorageCategory> FPersistentStorageManager::FCategoryInfo::GetCategories() const
```

Возвращает результат MakeArrayView с аргументами Categories. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–668

```
668 Возвращает MakeArrayView(Categories)
```

<a id="sym-1214867"></a>

## FPersistentStorageManager::FCategoryInfo::GetDefaultCategory

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 670 · function

```
FPersistentStorageCategory * FPersistentStorageManager::FCategoryInfo::GetDefaultCategory()
```

AST · строки 670–670

```
670 Возвращает DefaultCategory >= 0 ? &Categories[DefaultCategory] : nullptr
```

<a id="sym-1214868"></a>

## FPersistentStorageManager::FCategoryInfo::GetDefaultCategory

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 671 · function

```
const FPersistentStorageCategory * FPersistentStorageManager::FCategoryInfo::GetDefaultCategory() const
```

AST · строки 671–671

```
671 Возвращает DefaultCategory >= 0 ? &Categories[DefaultCategory] : nullptr
```

<a id="sym-1214869"></a>

## FPersistentStorageManager::FCategoryInfo::GetDefaultCategoryIndex

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 673 · function

```
int32 FPersistentStorageManager::FCategoryInfo::GetDefaultCategoryIndex() const
```

AST · строки 673–673

```
673 Возвращает DefaultCategory
```

<a id="sym-1214870"></a>

## FPersistentStorageManager::GetCategories

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 676 · function

```
const FCategoryInfo & FPersistentStorageManager::GetCategories() const
```

Границы Ctags · строки 676–676

```
676 Возвращает Categories
```

<a id="sym-1214871"></a>

## FPersistentStorageManager::FRootDirInfo::Init

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 691 · prototype

```
void FPersistentStorageManager::FRootDirInfo::Init(TArrayView<const FPersistentStorageCategory> Categories)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192301)

<a id="sym-1214872"></a>

## FPersistentStorageManager::FRootDirInfo::GetRootDirectories

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 692 · function

```
TArrayView<const FString> FPersistentStorageManager::FRootDirInfo::GetRootDirectories() const
```

Возвращает результат MakeArrayView с аргументами RootDirectories. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–692

```
692 Возвращает MakeArrayView(RootDirectories)
```

<a id="sym-1214873"></a>

## FPersistentStorageManager::InitCategories

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 698 · prototype

```
FCategoryInfo FPersistentStorageManager::InitCategories()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192299)

<a id="sym-1214874"></a>

## FManagedStorageFileWriteHandle::TryManageFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 705 · function

```
bool FManagedStorageFileWriteHandle::TryManageFile()
```

AST · строки 705–718

```
707 Если (File.IsValid())
709   Возвращает true
712 Если (!File.HasFailedTryToManage() && FPersistentStorageManager::IsReady())
714   Возвращает FPersistentStorageManager::Get().TryManageFile(File)
717 Возвращает false
```

<a id="sym-1214875"></a>

## FManagedStorageFileWriteHandle::FManagedStorageFileWriteHandle

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 721 · function

```
FManagedStorageFileWriteHandle::FManagedStorageFileWriteHandle(IFileHandle * InFileHandle,FPersistentManagedFile InFile)
```

AST · строки 721–725

```
722 Инициализирует — : FileHandle(InFileHandle) , File(MoveTemp(InFile))
724 Пустое тело функции.
```

<a id="sym-1214876"></a>

## FManagedStorageFileWriteHandle::~FManagedStorageFileWriteHandle

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 727 · function

```
FManagedStorageFileWriteHandle::~FManagedStorageFileWriteHandle()
```

AST · строки 727–737

```
729 Если (!TryManageFile())
731   Завершает вызов без значения
734 Объявляет — FManagedStorageScopeFileLock ScopeFileLock(File);
736 Вызывает FPersistentStorageManager::Get().AddOrUpdateFile(File, FileHandle->Size())
```

<a id="sym-1214877"></a>

## FManagedStorageFileWriteHandle::Tell

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 739 · function

```
int64 FManagedStorageFileWriteHandle::Tell()
```

Возвращает результат FileHandle->Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает FileHandle->Tell()
```

<a id="sym-1214878"></a>

## FManagedStorageFileWriteHandle::Seek

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 744 · function

```
bool FManagedStorageFileWriteHandle::Seek(int64 NewPosition)
```

Возвращает результат FileHandle->Seek с аргументами NewPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–747

```
746 Возвращает FileHandle->Seek(NewPosition)
```

<a id="sym-1214879"></a>

## FManagedStorageFileWriteHandle::SeekFromEnd

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 749 · function

```
bool FManagedStorageFileWriteHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

Возвращает результат FileHandle->SeekFromEnd с аргументами NewPositionRelativeToEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–752

```
751 Возвращает FileHandle->SeekFromEnd(NewPositionRelativeToEnd)
```

<a id="sym-1214880"></a>

## FManagedStorageFileWriteHandle::Read

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 754 · function

```
bool FManagedStorageFileWriteHandle::Read(uint8 * Destination,int64 BytesToRead)
```

Возвращает результат FileHandle->Read с аргументами Destination, BytesToRead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–757

```
756 Возвращает FileHandle->Read(Destination, BytesToRead)
```

<a id="sym-1214881"></a>

## FManagedStorageFileWriteHandle::ReadAt

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 759 · function

```
bool FManagedStorageFileWriteHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

Возвращает результат FileHandle->ReadAt с аргументами Destination, BytesToRead, Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает FileHandle->ReadAt(Destination, BytesToRead, Offset)
```

<a id="sym-1214882"></a>

## FManagedStorageFileWriteHandle::Write

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 764 · function

```
bool FManagedStorageFileWriteHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 764–796

```
766 Если (!TryManageFile())
768   Возвращает FileHandle->Write(Source, BytesToWrite)
771 Объявляет — FPersistentStorageManager& Manager = FPersistentStorageManager::Get();
773 Объявляет — FManagedStorageScopeFileLock ScopeFileLock(File);
775 Объявляет — int64 NewSize = FMath::Max(FileHandle->Tell() + BytesToWrite, FileHandle->Size());
777 Объявляет — EPersistentStorageManagerFileSizeFlags Result = Manager.AddOrUpdateFile(File, NewSize, EPersistentStorageManagerFileSizeFlags::RespectQuota);
778 Объявляет — bool bIsFileCategoryFull = Result != EPersistentStorageManagerFileSizeFlags::None;
779 Если (bIsFileCategoryFull)
781   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Failed to write to file %ls.  The category of the file has reach quota limit in peristent storage.", *File.FullFilename)
782   Возвращает false
785 Объявляет — bool bSuccess = FileHandle->Write(Source, BytesToWrite);
786 Если (!bSuccess)
788   Объявляет — int64 FileSize = FileHandle->Size();
789   Если (ensureAlways(FileSize >= 0))
791     Вызывает verify(Manager.AddOrUpdateFile(File, FileSize) == EPersistentStorageManagerFileSizeFlags::None)
795 Возвращает bSuccess
```

<a id="sym-1214883"></a>

## FManagedStorageFileWriteHandle::Size

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 798 · function

```
int64 FManagedStorageFileWriteHandle::Size()
```

Возвращает результат FileHandle->Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает FileHandle->Size()
```

<a id="sym-1214884"></a>

## FManagedStorageFileWriteHandle::Flush

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 803 · function

```
bool FManagedStorageFileWriteHandle::Flush(const bool bFullFlush=false)
```

AST · строки 803–825

```
805 Объявляет — const bool bOldIsValid = File.IsValid();
806 Если (!TryManageFile())
808   Возвращает FileHandle->Flush(bFullFlush)
811 Объявляет — FManagedStorageScopeFileLock ScopeFileLock(File);
813 Объявляет — const bool bSuccess = FileHandle->Flush(bFullFlush);
814 Объявляет — const bool bForceSizeUpdate = !bOldIsValid;
815 Если (!bSuccess || bForceSizeUpdate)
817   Объявляет — int64 FileSize = FileHandle->Size();
818   Если (ensureAlways(FileSize >= 0))
820     Вызывает verify(FPersistentStorageManager::Get().AddOrUpdateFile(File, FileSize) == EPersistentStorageManagerFileSizeFlags::None)
824 Возвращает bSuccess
```

<a id="sym-1214885"></a>

## FManagedStorageFileWriteHandle::Truncate

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 827 · function

```
bool FManagedStorageFileWriteHandle::Truncate(int64 NewSize)
```

AST · строки 827–862

```
829 Если (!TryManageFile())
831   Возвращает FileHandle->Truncate(NewSize)
834 Объявляет — FPersistentStorageManager& Manager = FPersistentStorageManager::Get();
836 Объявляет — FManagedStorageScopeFileLock ScopeFileLock(File);
838 Объявляет — int64 FileSize = FileHandle->Size();
840 Если (NewSize <= FileSize)
842   Объявляет — bool bSuccess = FileHandle->Truncate(NewSize);
843   Записывает в FileSize значение FileHandle->Size()
844   Вызывает verify(Manager.AddOrUpdateFile(File, FileSize) == EPersistentStorageManagerFileSizeFlags::None)
845   Возвращает bSuccess
848 Если (Manager.AddOrUpdateFile(File, NewSize, EPersistentStorageManagerFileSizeFlags::RespectQuota) != EPersistentStorageManagerFileSizeFlags::None)
850   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Failed to truncate file %ls.  The category of the file has reach quota limit in peristent storage.", *File.FullFilename)
851   Возвращает false
854 Если (!FileHandle->Truncate(NewSize))
856   Записывает в FileSize значение FileHandle->Size()
857   Вызывает verify(Manager.AddOrUpdateFile(File, FileSize) == EPersistentStorageManagerFileSizeFlags::None)
858   Возвращает false
861 Возвращает true
```

<a id="sym-1214886"></a>

## FManagedStorageFileWriteHandle::ShrinkBuffers

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 864 · function

```
void FManagedStorageFileWriteHandle::ShrinkBuffers()
```

Передаёт управление FileHandle->ShrinkBuffers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 864–867

```
866 Вызывает FileHandle->ShrinkBuffers()
```

<a id="sym-1214887"></a>

## ManagedStoragePlatformFile::MakeDeduceBaseClassHelper

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 891 · function

```
auto ManagedStoragePlatformFile::MakeDeduceBaseClassHelper(RetType (ClassType::*)(ParamTypes...))
```

Границы Ctags с фрагментами · строки 891–894

```
893 Возвращает FDeduceBaseClassHelper<RetType(ClassType::*)(ParamTypes...)>{}
```

<a id="sym-1214888"></a>

## ManagedStoragePlatformFile::IsOpenWriteBoolOverriden

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 897 · function

```
bool ManagedStoragePlatformFile::IsOpenWriteBoolOverriden()
```

AST · строки 897–902

```
899 Объявляет — auto Deduce = MakeDeduceBaseClassHelper<IFileHandle*, const TCHAR*, bool, bool>(&T::OpenWrite);
900 Объявляет — constexpr bool bIsOverriden = !std::is_same<typename decltype(Deduce)::Type, IPlatformFile>::value;
901 Возвращает bIsOverriden
```

<a id="sym-1214889"></a>

## ManagedStoragePlatformFile::IsOpenWriteFlagsOverriden

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 905 · function

```
bool ManagedStoragePlatformFile::IsOpenWriteFlagsOverriden()
```

AST · строки 905–910

```
907 Объявляет — auto Deduce = MakeDeduceBaseClassHelper<FFileOpenResult, const TCHAR*, IPlatformFile::EOpenWriteFlags>(&T::OpenWrite);
908 Объявляет — constexpr bool bIsOverriden = !std::is_same<typename decltype(Deduce)::Type, IPlatformFile>::value;
909 Возвращает bIsOverriden
```

<a id="sym-1214890"></a>

## TManagedStoragePlatformFile::IsReady

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 932 · function

```
bool TManagedStoragePlatformFile::IsReady()
```

Возвращает результат FPersistentStorageManager::IsReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–936

```
935 Возвращает FPersistentStorageManager::IsReady()
```

<a id="sym-1214891"></a>

## TManagedStoragePlatformFile::TManagedStoragePlatformFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 940 · function

```
TManagedStoragePlatformFile::TManagedStoragePlatformFile()
```

AST · строки 940–943

```
940 Инициализирует — : BaseClass()
942 Операция — static_assert(UE::CDerivedFrom<BaseClass, IPlatformFile>);
```

<a id="sym-1214892"></a>

## TManagedStoragePlatformFile::DeleteFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 945 · function

```
bool TManagedStoragePlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 945–965

```
947 Если (!IsReady())
949   Возвращает BaseClass::DeleteFile(Filename)
952 Объявляет — FPersistentStorageManager& Manager = FPersistentStorageManager::Get();
954 Объявляет — FPersistentManagedFile ManagedFile = Manager.TryManageFile(Filename);
956 Объявляет — FManagedStorageScopeFileLock ScopeFileLock(ManagedFile);
958 Объявляет — bool bSuccess = BaseClass::DeleteFile(Filename);
959 Если (bSuccess)
961   Вызывает Manager.RemoveFileFromManager(ManagedFile)
964 Возвращает bSuccess
```

<a id="sym-1214893"></a>

## TManagedStoragePlatformFile::DeleteFiles

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 967 · function

```
bool TManagedStoragePlatformFile::DeleteFiles(const TArrayView<const TCHAR * > & Filenames)
```

AST · строки 967–1014

```
969 Объявляет — constexpr bool bIsOverriden = !std::is_same< decltype(&BaseClass::DeleteFiles), decltype(&IPlatformFile::DeleteFiles)>::value;
973 Если (!bIsOverriden)
975   Возвращает BaseClass::DeleteFiles(Filenames)
977 Иначе
979   Если (!IsReady())
981     Возвращает BaseClass::DeleteFiles(Filenames)
986   Объявляет — FPersistentStorageManager& Manager = FPersistentStorageManager::Get();
988   Объявляет — TArray<TPair<FPersistentManagedFile, FManagedStorageScopeFileLock>> FileLocks;
989   Вызывает FileLocks.Reserve(Filenames.Num())
990   Перебор — for (const TCHAR* Filename : Filenames)
992     Объявляет — FPersistentManagedFile ManagedFile = Manager.TryManageFile(Filename);
993     Вызывает FileLocks.Emplace(ManagedFile, MoveTemp(ManagedFile))
996   Объявляет — bool bSuccess = BaseClass::DeleteFiles(Filenames);
998   Объявляет — const int32 Count = Filenames.Num();
999   Цикл — for (int32 i = 0; i < Count; i++)
1001     Если (!BaseClass::FileExists(Filenames[i]))
1003       Вызывает UE_LOGF(LogPlatformFileManagedStorage, Display, "Removing deleted file %ls.", *(FileLocks[i].Key.FullFilename))
1004       Вызывает Manager.RemoveFileFromManager(FileLocks[i].Key)
1006     Иначе
1008       Вызывает UE_LOGF(LogPlatformFileManagedStorage, Warning, "Not removing deleted file %ls. It still exists on disk.", *(FileLocks[i].Key.FullFilename))
1012   Возвращает bSuccess
```

<a id="sym-1214894"></a>

## TManagedStoragePlatformFile::MoveFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 1016 · function

```
bool TManagedStoragePlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 1016–1082

```
1018 Если (!IsReady())
1020   Возвращает BaseClass::MoveFile(To, From)
1023 Объявляет — FPersistentStorageManager& Manager = FPersistentStorageManager::Get();
1025 Объявляет — FPersistentManagedFile ManagedTo = Manager.TryManageFile(To);
1026 Объявляет — FPersistentManagedFile ManagedFrom = Manager.TryManageFile(From);
1028 Объявляет — FManagedStorageScopeFileLock ScopeFileLockTo(ManagedTo);
1029 Объявляет — FManagedStorageScopeFileLock ScopeFileLockFrom(ManagedFrom);
1031 Объявляет — const int64 SizeFrom = this->FileSize(From);
1032 Если (SizeFrom < 0)
1034   Возвращает false
1037 Объявляет — EPersistentStorageManagerFileSizeFlags Result = Manager.AddOrUpdateFile(ManagedTo, SizeFrom, EPersistentStorageManagerFileSizeFlags::OnlyUpdateIfLess | EPersistentStorageManagerFileSizeFlags::RespectQuota);
1038 Если (EnumHasAnyFlags(Result, EPersistentStorageManagerFileSizeFlags::RespectQuota))
1040   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Failed to move file to %ls.  The target category of the destination has reach quota limit in peristent storage.", To)
1041   Возвращает false
1044 Объявляет — bool bSuccess = BaseClass::MoveFile(To, From);
1045 Если (bSuccess)
1047   Вызывает Manager.RemoveFileFromManager(ManagedFrom)
1048   Вызывает Manager.AddOrUpdateFile(ManagedTo, SizeFrom)
1050 Иначе
1055   Если (ManagedFrom && !this->FileExists(From))
1057     Вызывает Manager.RemoveFileFromManager(ManagedFrom)
1060   Если (ManagedTo)
1062     Если (!this->FileExists(To))
1064       Вызывает Manager.RemoveFileFromManager(ManagedTo)
1066     Иначе
1068       Объявляет — const int64 SizeTo = this->FileSize(To);
1069       Если (ensureAlways(SizeTo >= 0))
1071         Вызывает Manager.AddOrUpdateFile(ManagedTo, SizeTo)
1073       Иначе
1075         Вызывает Manager.RemoveFileFromManager(ManagedTo)
1081 Возвращает bSuccess
```

<a id="sym-1214895"></a>

## TManagedStoragePlatformFile::OpenWrite

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 1084 · function

```
IFileHandle * TManagedStoragePlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

AST · строки 1084–1140

```
1086 Объявляет — constexpr bool bOverriden = ManagedStoragePlatformFile::CHasOpenWriteBoolOverride<BaseClass>;
1087 Если (!bOverriden)
1091   Возвращает IPlatformFile::OpenWrite(Filename, bAppend, bAllowRead)
1093 Иначе
1095   Операция — static_assert(!ManagedStoragePlatformFile::CHasOpenWriteFlagsOverride<BaseClass>, "Physical Platform files overrides both overloads of OpenWrite!");
1097   Если (!IsReady())
1101     Объявляет — IFileHandle* InnerHandle = BaseClass::OpenWrite(Filename, bAppend, bAllowRead);
1102     Если (!InnerHandle)
1104       Возвращает nullptr
1107     Объявляет — FPersistentManagedFile ManagedFile;
1108     Записывает в ManagedFile.FullFilename значение FPaths::ConvertRelativePathToFull(Filename)
1109     Возвращает new FManagedStorageFileWriteHandle(InnerHandle, MoveTemp(ManagedFile))
1112   Объявляет — FPersistentStorageManager& Manager = FPersistentStorageManager::Get();
1114   Объявляет — FPersistentManagedFile ManagedFile = Manager.TryManageFile(Filename);
1116   Если (Manager.IsCategoryForFileFull(ManagedFile))
1118     Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Failed to open file %ls for write.  The category of the file has reach quota limit in peristent storage.", Filename)
1119     Возвращает nullptr
1122   Объявляет — FManagedStorageScopeFileLock ScopeFileLock(ManagedFile);
1124   Объявляет — IFileHandle* InnerHandle = BaseClass::OpenWrite(Filename, bAppend, bAllowRead);
1125   Если (!InnerHandle)
1127     Возвращает nullptr
1130   Вызывает Manager.AddOrUpdateFile(ManagedFile, InnerHandle->Size())
1131   Если (ManagedFile)
1133     Возвращает new FManagedStorageFileWriteHandle(InnerHandle, MoveTemp(ManagedFile))
1135   Иначе
1137     Возвращает InnerHandle
```

<a id="sym-1214896"></a>

## TManagedStoragePlatformFile::OpenWrite

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 1142 · function

```
FFileOpenResult TManagedStoragePlatformFile::OpenWrite(const TCHAR * Filename,IPlatformFile::EOpenWriteFlags Flags)
```

AST · строки 1142–1202

```
1144 Объявляет — constexpr bool bOverriden = ManagedStoragePlatformFile::CHasOpenWriteFlagsOverride<BaseClass>;
1145 Если (!bOverriden)
1149   Возвращает IPlatformFile::OpenWrite(Filename, Flags)
1151 Иначе
1153   Операция — static_assert(!ManagedStoragePlatformFile::CHasOpenWriteBoolOverride<BaseClass>, "Physical Platform files overrides both overloads of OpenWrite!");
1155   Если (!IsReady())
1159     Объявляет — FFileOpenResult Result = BaseClass::OpenWrite(Filename, Flags);
1160     Если (Result.HasError())
1162       Возвращает Result
1165     Объявляет — FPersistentManagedFile ManagedFile;
1166     Записывает в ManagedFile.FullFilename значение FPaths::ConvertRelativePathToFull(Filename)
1167     Объявляет — IFileHandle* ManagedHandle = new FManagedStorageFileWriteHandle(Result.GetValue().Release(), MoveTemp(ManagedFile));
1168     Записывает в Result значение MakeValue(ManagedHandle)
1169     Возвращает Result
1172   Объявляет — FPersistentStorageManager& Manager = FPersistentStorageManager::Get();
1174   Объявляет — FPersistentManagedFile ManagedFile = Manager.TryManageFile(Filename);
1176   Если (Manager.IsCategoryForFileFull(ManagedFile))
1178     Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Failed to open file %ls for write. The category of the file has reach quota limit in peristent storage.", Filename)
1179     Возвращает MakeError(FString::Printf(TEXT("Failed to open file %s for write. The category of the file has reach quota limit in peristent storage."), Filename))
1182   Объявляет — FManagedStorageScopeFileLock ScopeFileLock(ManagedFile);
1184   Объявляет — FFileOpenResult Result = BaseClass::OpenWrite(Filename, Flags);
1185   Если (Result.HasError())
1187     Возвращает Result
1190   Вызывает Manager.AddOrUpdateFile(ManagedFile, Result.GetValue()->Size())
1191   Если (ManagedFile)
1193     Объявляет — IFileHandle* ManagedHandle = new FManagedStorageFileWriteHandle(Result.GetValue().Release(), MoveTemp(ManagedFile));
1194     Записывает в Result значение MakeValue(ManagedHandle)
1195     Возвращает Result
1197   Иначе
1199     Возвращает Result
```

<a id="sym-1214897"></a>

## TManagedStoragePlatformFile::OpenMappedEx2

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 1204 · function

```
FOpenMappedResult TManagedStoragePlatformFile::OpenMappedEx2(const TCHAR * Filename,IPlatformFile::EOpenMappedFlags OpenOptions=IPlatformFile::EOpenMappedFlags::None,int64 MaximumSize=0)
```

AST · строки 1204–1213

```
1206 Если (EnumHasAnyFlags(OpenOptions, IPlatformFile::EOpenMappedFlags::AllowWrite))
1208   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "TManagedStoragePlatformFile does not support writing files via OpenMappedEx2!")
1209   Вызывает ensure(false)
1212 Возвращает BaseClass::OpenMappedEx2(Filename, OpenOptions, MaximumSize)
```

<a id="sym-1214898"></a>

## TManagedStoragePlatformFile::DeleteDirectoryRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 1215 · function

```
bool TManagedStoragePlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

AST · строки 1215–1310

```
1217 Объявляет — constexpr bool bIsOverriden = !std::is_same< decltype(&BaseClass::DeleteDirectoryRecursively), decltype(&IPlatformFile::DeleteDirectoryRecursively)>::value;
1221 Если (!bIsOverriden)
1223   Возвращает BaseClass::DeleteDirectoryRecursively(Directory)
1225 Иначе
1227   Объявляет — FPersistentStorageManager& Manager = FPersistentStorageManager::Get();
1231   Объявляет — const FPersistentStorageManager::FCategoryInfo& CategoryInfo = Manager.GetCategories();
1233   Объявляет — FString FullDirectory = FPaths::ConvertRelativePathToFull(Directory);
1235   Объявляет — TArray<FScopeLock> LockRegistryLocks;
1236   Объявляет — TArray<FPersistentManagedFile> Files;
1238   Цикл — for (int32 CategoryIndex = 0; CategoryIndex < CategoryInfo.GetCategories().Num(); ++CategoryIndex)
1240     Объявляет — const FPersistentStorageCategory& Category = CategoryInfo.GetCategories()[CategoryIndex];
1242     Объявляет — bool bSearchCategory = Category.IsInCategory(FullDirectory);
1243     Если (!bSearchCategory)
1246       Перебор — for (const FString& CatDir : Category.GetDirectories())
1248         Если (ManagedStorageInternal::IsUnderDirectory(CatDir, FullDirectory))
1250           Записывает в bSearchCategory значение true
1251           Выходит из ближайшего цикла или switch — break;
1256     Если (!bSearchCategory)
1258       Переходит к следующей итерации — continue;
1263     Вызывает LockRegistryLocks.Emplace(Category.GetLockRegistry().GetRegistryLock())
1265     Объявляет — auto AddFilesInDirectory = [&FullDirectory, &Files, CategoryIndex](const FString& FilePath) { if (ManagedStorageInternal::IsUnderDirectory(FilePath, FullDirectory)) { FPersistentManagedFile& ManagedFile = Files.Emplace_GetRef(); ManagedFile.FullFilename = FilePath; ManagedFile.Category = CategoryIndex; } };
1275     Вызывает Category.ForEachFile(AddFilesInDirectory)
1279     Вызывает Category.GetLockRegistry().ForEachFile(UE::DeferLock, AddFilesInDirectory)
1283   Объявляет — TArray<FManagedStorageScopeFileLock> FilesLocks;
1284   Вызывает FilesLocks.Reserve(Files.Num())
1285   Перебор — for (const FPersistentManagedFile& File : Files)
1287     Вызывает FilesLocks.Emplace(File)
1290   Объявляет — const bool bSuccess = BaseClass::DeleteDirectoryRecursively(Directory);
1293   Вызывает LockRegistryLocks.Reset()
1295   Перебор — for (FPersistentManagedFile& File : Files)
1297     Если (!BaseClass::FileExists(*File.FullFilename))
1299       Вызывает UE_LOGF(LogPlatformFileManagedStorage, Display, "Removing deleted file %ls.", *File.FullFilename)
1300       Вызывает Manager.RemoveFileFromManager(File)
1302     Иначе
1304       Вызывает UE_LOGF(LogPlatformFileManagedStorage, Warning, "Not removing deleted file %ls. It still exists on disk.", *File.FullFilename)
1308   Возвращает bSuccess
```

<a id="sym-1214899"></a>

## TManagedStoragePlatformFile::DeleteDirectoryRecursively::__anon373c90090402

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 1266 · function

```
TManagedStoragePlatformFile::DeleteDirectoryRecursively::__anon373c90090402(const FString& FilePath)
```

Лямбда AST · строки 1266–1273

```
1265 Захват лямбды — [&FullDirectory, &Files, CategoryIndex]
1267 Если (ManagedStorageInternal::IsUnderDirectory(FilePath, FullDirectory))
1269   Объявляет — FPersistentManagedFile& ManagedFile = Files.Emplace_GetRef();
1270   Записывает в ManagedFile.FullFilename значение FilePath
1271   Записывает в ManagedFile.Category значение CategoryIndex
```

<a id="sym-1214900"></a>

## TManagedStoragePlatformFile::CopyFile

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 1312 · function

```
bool TManagedStoragePlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

AST · строки 1312–1366

```
1314 Если (!IsReady())
1316   Возвращает BaseClass::CopyFile(To, From, ReadFlags, WriteFlags)
1319 Объявляет — FPersistentStorageManager& Manager = FPersistentStorageManager::Get();
1321 Объявляет — FPersistentManagedFile ManagedTo = Manager.TryManageFile(To);
1322 Объявляет — FPersistentManagedFile ManagedFrom = Manager.TryManageFile(From);
1324 Объявляет — FManagedStorageScopeFileLock ScopeFileLockTo(ManagedTo);
1325 Объявляет — FManagedStorageScopeFileLock ScopeFileLockFrom(ManagedFrom);
1327 Объявляет — const int64 SizeFrom = this->FileSize(From);
1328 Если (SizeFrom < 0)
1330   Возвращает false
1333 Объявляет — EPersistentStorageManagerFileSizeFlags Result = Manager.AddOrUpdateFile(ManagedTo, SizeFrom, EPersistentStorageManagerFileSizeFlags::OnlyUpdateIfLess | EPersistentStorageManagerFileSizeFlags::RespectQuota);
1334 Если (EnumHasAnyFlags(Result, EPersistentStorageManagerFileSizeFlags::RespectQuota))
1336   Вызывает UE_LOGF(LogPlatformFileManagedStorage, Error, "Failed to copy file to %ls. The category of the destination has reach quota limit in peristent storage.", To)
1337   Возвращает false
1340 Объявляет — bool bSuccess = BaseClass::CopyFile(To, From, ReadFlags, WriteFlags);
1341 Если (bSuccess)
1343   Вызывает Manager.AddOrUpdateFile(ManagedTo, SizeFrom)
1345 Иначе
1345   Если (ManagedTo)
1347     Если (!this->FileExists(To))
1349       Вызывает Manager.RemoveFileFromManager(ManagedTo)
1351     Иначе
1353       Объявляет — const int64 SizeTo = this->FileSize(To);
1354       Если (ensureAlways(SizeTo >= 0))
1356         Вызывает Manager.AddOrUpdateFile(ManagedTo, SizeTo)
1358       Иначе
1360         Вызывает Manager.RemoveFileFromManager(ManagedTo)
1365 Возвращает bSuccess
```

<a id="sym-1214901"></a>

## TManagedStoragePlatformFile::CopyDirectoryTree

Source/Runtime/Core/Public/HAL/IPlatformFileManagedStorageWrapper.h, строка 1368 · function

```
bool TManagedStoragePlatformFile::CopyDirectoryTree(const TCHAR * DestinationDirectory,const TCHAR * Source,bool bOverwriteAllExisting)
```

AST · строки 1368–1372

```
1370 Операция — static_assert(std::is_same<decltype(&BaseClass::CopyDirectoryTree), decltype(&IPlatformFile::CopyDirectoryTree)>::value, "TManagedStoragePlatformFile does not support overriding CopyDirectoryTree!");
1371 Возвращает BaseClass::CopyDirectoryTree(DestinationDirectory, Source, bOverwriteAllExisting)
```

<a id="sym-1214902"></a>

## IPlatformFileModule::GetPlatformFile

Source/Runtime/Core/Public/HAL/IPlatformFileModule.h, строка 22 · prototype

```
IPlatformFile * IPlatformFileModule::GetPlatformFile()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1214903"></a>

## FLoggingAsyncReadFileHandle::FLoggingAsyncReadFileHandle

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 36 · function

```
FLoggingAsyncReadFileHandle::FLoggingAsyncReadFileHandle(FPlatformFileOpenLog * InOwner,const TCHAR * InFilename,IAsyncReadFileHandle * InActualRequest)
```

AST · строки 36–41

```
37 Инициализирует — : Owner(InOwner) , Filename(InFilename) , ActualRequest(InActualRequest)
40 Пустое тело функции.
```

<a id="sym-1214904"></a>

## FLoggingAsyncReadFileHandle::~FLoggingAsyncReadFileHandle

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 42 · function

```
FLoggingAsyncReadFileHandle::~FLoggingAsyncReadFileHandle()
```

AST · строки 42–45

```
44 Операция — delete ActualRequest
```

<a id="sym-1214905"></a>

## FLoggingAsyncReadFileHandle::SizeRequest

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 46 · function

```
IAsyncReadRequest * FLoggingAsyncReadFileHandle::SizeRequest(FAsyncFileCallBack * CompleteCallback=nullptr)
```

Возвращает результат ActualRequest->SizeRequest с аргументами CompleteCallback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает ActualRequest->SizeRequest(CompleteCallback)
```

<a id="sym-1214906"></a>

## FLoggingAsyncReadFileHandle::ReadRequest

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 50 · prototype

```
IAsyncReadRequest * FLoggingAsyncReadFileHandle::ReadRequest(int64 Offset,int64 BytesToRead,EAsyncIOPriorityAndFlags PriorityAndFlags=AIOP_Normal,FAsyncFileCallBack * CompleteCallback=nullptr,uint8 * UserSuppliedMemory=nullptr)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192304)

<a id="sym-1214907"></a>

## FLoggingAsyncReadFileHandle::UsesCache

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 52 · function

```
bool FLoggingAsyncReadFileHandle::UsesCache()
```

Возвращает результат ActualRequest->UsesCache без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает ActualRequest->UsesCache()
```

<a id="sym-1214908"></a>

## FPlatformFileOpenLog::FPlatformFileOpenLog

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 72 · function

```
FPlatformFileOpenLog::FPlatformFileOpenLog()
```

AST · строки 72–77

```
73 Инициализирует — : LowerLevel(nullptr) , OpenOrder(0) , bLogDuplicates(false)
76 Пустое тело функции.
```

<a id="sym-1214909"></a>

## FPlatformFileOpenLog::~FPlatformFileOpenLog

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 79 · prototype

```
FPlatformFileOpenLog::~FPlatformFileOpenLog()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1214910"></a>

## FPlatformFileOpenLog::ShouldBeUsed

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 87 · function

```
bool FPlatformFileOpenLog::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

AST · строки 87–91

```
89 Объявляет — bool bResult = FParse::Param(CmdLine, TEXT("FileOpenLog")) || FParse::Param(CmdLine, TEXT("FilePackageOpenLog"));
90 Возвращает bResult
```

<a id="sym-1214911"></a>

## FPlatformFileOpenLog::Initialize

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 93 · prototype

```
bool FPlatformFileOpenLog::Initialize(IPlatformFile * Inner,const TCHAR * CommandLineParam)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192305)

<a id="sym-1214912"></a>

## FPlatformFileOpenLog::GetLowerLevel

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 95 · function

```
IPlatformFile * FPlatformFileOpenLog::GetLowerLevel()
```

AST · строки 95–98

```
97 Возвращает LowerLevel
```

<a id="sym-1214913"></a>

## FPlatformFileOpenLog::SetLowerLevel

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 99 · function

```
void FPlatformFileOpenLog::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание LowerLevel из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-1214914"></a>

## FPlatformFileOpenLog::GetTypeName

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 103 · function

```
const TCHAR * FPlatformFileOpenLog::GetTypeName()
```

Возвращает результат TEXT с аргументами "FileOpenLog". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает TEXT("FileOpenLog")
```

<a id="sym-1214915"></a>

## FPlatformFileOpenLog::GetName

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 107 · function

```
const TCHAR * FPlatformFileOpenLog::GetName() const
```

Возвращает результат GetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает GetTypeName()
```

<a id="sym-1214916"></a>

## FPlatformFileOpenLog::FileExists

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 111 · function

```
bool FPlatformFileOpenLog::FileExists(const TCHAR * Filename)
```

Возвращает результат LowerLevel->FileExists с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает LowerLevel->FileExists(Filename)
```

<a id="sym-1214917"></a>

## FPlatformFileOpenLog::FileSize

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 115 · function

```
int64 FPlatformFileOpenLog::FileSize(const TCHAR * Filename)
```

Возвращает результат LowerLevel->FileSize с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает LowerLevel->FileSize(Filename)
```

<a id="sym-1214918"></a>

## FPlatformFileOpenLog::DeleteFile

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 119 · function

```
bool FPlatformFileOpenLog::DeleteFile(const TCHAR * Filename)
```

Возвращает результат LowerLevel->DeleteFile с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает LowerLevel->DeleteFile(Filename)
```

<a id="sym-1214919"></a>

## FPlatformFileOpenLog::IsReadOnly

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 123 · function

```
bool FPlatformFileOpenLog::IsReadOnly(const TCHAR * Filename)
```

Возвращает результат LowerLevel->IsReadOnly с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает LowerLevel->IsReadOnly(Filename)
```

<a id="sym-1214920"></a>

## FPlatformFileOpenLog::MoveFile

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 127 · function

```
bool FPlatformFileOpenLog::MoveFile(const TCHAR * To,const TCHAR * From)
```

Возвращает результат LowerLevel->MoveFile с аргументами To, From. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает LowerLevel->MoveFile(To, From)
```

<a id="sym-1214921"></a>

## FPlatformFileOpenLog::SetReadOnly

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 131 · function

```
bool FPlatformFileOpenLog::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

Возвращает результат LowerLevel->SetReadOnly с аргументами Filename, bNewReadOnlyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает LowerLevel->SetReadOnly(Filename, bNewReadOnlyValue)
```

<a id="sym-1214922"></a>

## FPlatformFileOpenLog::GetTimeStamp

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 135 · function

```
FDateTime FPlatformFileOpenLog::GetTimeStamp(const TCHAR * Filename)
```

Возвращает результат LowerLevel->GetTimeStamp с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает LowerLevel->GetTimeStamp(Filename)
```

<a id="sym-1214923"></a>

## FPlatformFileOpenLog::SetTimeStamp

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 139 · function

```
void FPlatformFileOpenLog::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

Передаёт управление LowerLevel->SetTimeStamp с аргументами Filename, DateTime. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает LowerLevel->SetTimeStamp(Filename, DateTime)
```

<a id="sym-1214924"></a>

## FPlatformFileOpenLog::GetAccessTimeStamp

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 143 · function

```
FDateTime FPlatformFileOpenLog::GetAccessTimeStamp(const TCHAR * Filename)
```

Возвращает результат LowerLevel->GetAccessTimeStamp с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает LowerLevel->GetAccessTimeStamp(Filename)
```

<a id="sym-1214925"></a>

## FPlatformFileOpenLog::GetFilenameOnDisk

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 147 · function

```
FString FPlatformFileOpenLog::GetFilenameOnDisk(const TCHAR * Filename)
```

Возвращает результат LowerLevel->GetFilenameOnDisk с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает LowerLevel->GetFilenameOnDisk(Filename)
```

<a id="sym-1214926"></a>

## FPlatformFileOpenLog::OpenRead

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 151 · function

```
IFileHandle * FPlatformFileOpenLog::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 151–159

```
153 Объявляет — IFileHandle* Result = LowerLevel->OpenRead(Filename, bAllowWrite);
154 Если (Result)
156   Вызывает AddToOpenLog(Filename)
158 Возвращает Result
```

<a id="sym-1214927"></a>

## FPlatformFileOpenLog::OpenWrite

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 160 · function

```
IFileHandle * FPlatformFileOpenLog::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

Возвращает результат LowerLevel->OpenWrite с аргументами Filename, bAppend, bAllowRead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает LowerLevel->OpenWrite(Filename, bAppend, bAllowRead)
```

<a id="sym-1214928"></a>

## FPlatformFileOpenLog::DirectoryExists

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 164 · function

```
bool FPlatformFileOpenLog::DirectoryExists(const TCHAR * Directory)
```

Возвращает результат LowerLevel->DirectoryExists с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает LowerLevel->DirectoryExists(Directory)
```

<a id="sym-1214929"></a>

## FPlatformFileOpenLog::CreateDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 168 · function

```
bool FPlatformFileOpenLog::CreateDirectory(const TCHAR * Directory)
```

Возвращает результат LowerLevel->CreateDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает LowerLevel->CreateDirectory(Directory)
```

<a id="sym-1214930"></a>

## FPlatformFileOpenLog::DeleteDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 172 · function

```
bool FPlatformFileOpenLog::DeleteDirectory(const TCHAR * Directory)
```

Возвращает результат LowerLevel->DeleteDirectory с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает LowerLevel->DeleteDirectory(Directory)
```

<a id="sym-1214931"></a>

## FPlatformFileOpenLog::GetStatData

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 176 · function

```
FFileStatData FPlatformFileOpenLog::GetStatData(const TCHAR * FilenameOrDirectory)
```

Возвращает результат LowerLevel->GetStatData с аргументами FilenameOrDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает LowerLevel->GetStatData(FilenameOrDirectory)
```

<a id="sym-1214932"></a>

## FPlatformFileOpenLog::IterateDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 180 · function

```
bool FPlatformFileOpenLog::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Возвращает результат LowerLevel->IterateDirectory с аргументами  Directory, Visitor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает LowerLevel->IterateDirectory( Directory, Visitor )
```

<a id="sym-1214933"></a>

## FPlatformFileOpenLog::IterateDirectoryRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 184 · function

```
bool FPlatformFileOpenLog::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Возвращает результат LowerLevel->IterateDirectoryRecursively с аргументами  Directory, Visitor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает LowerLevel->IterateDirectoryRecursively( Directory, Visitor )
```

<a id="sym-1214934"></a>

## FPlatformFileOpenLog::IterateDirectoryStat

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 188 · function

```
bool FPlatformFileOpenLog::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

Возвращает результат LowerLevel->IterateDirectoryStat с аргументами  Directory, Visitor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает LowerLevel->IterateDirectoryStat( Directory, Visitor )
```

<a id="sym-1214935"></a>

## FPlatformFileOpenLog::IterateDirectoryStatRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 192 · function

```
bool FPlatformFileOpenLog::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

Возвращает результат LowerLevel->IterateDirectoryStatRecursively с аргументами  Directory, Visitor . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает LowerLevel->IterateDirectoryStatRecursively( Directory, Visitor )
```

<a id="sym-1214936"></a>

## FPlatformFileOpenLog::DeleteDirectoryRecursively

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 196 · function

```
bool FPlatformFileOpenLog::DeleteDirectoryRecursively(const TCHAR * Directory)
```

Возвращает результат LowerLevel->DeleteDirectoryRecursively с аргументами  Directory . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает LowerLevel->DeleteDirectoryRecursively( Directory )
```

<a id="sym-1214937"></a>

## FPlatformFileOpenLog::CopyFile

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 200 · function

```
bool FPlatformFileOpenLog::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

Возвращает результат LowerLevel->CopyFile с аргументами  To, From, ReadFlags, WriteFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает LowerLevel->CopyFile( To, From, ReadFlags, WriteFlags)
```

<a id="sym-1214938"></a>

## FPlatformFileOpenLog::CreateDirectoryTree

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 204 · function

```
bool FPlatformFileOpenLog::CreateDirectoryTree(const TCHAR * Directory)
```

Возвращает результат LowerLevel->CreateDirectoryTree с аргументами Directory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает LowerLevel->CreateDirectoryTree(Directory)
```

<a id="sym-1214939"></a>

## FPlatformFileOpenLog::CopyDirectoryTree

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 208 · function

```
bool FPlatformFileOpenLog::CopyDirectoryTree(const TCHAR * DestinationDirectory,const TCHAR * Source,bool bOverwriteAllExisting)
```

Возвращает результат LowerLevel->CopyDirectoryTree с аргументами DestinationDirectory, Source, bOverwriteAllExisting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает LowerLevel->CopyDirectoryTree(DestinationDirectory, Source, bOverwriteAllExisting)
```

<a id="sym-1214940"></a>

## FPlatformFileOpenLog::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 212 · function

```
FString FPlatformFileOpenLog::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

Возвращает результат LowerLevel->ConvertToAbsolutePathForExternalAppForRead с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForRead(Filename)
```

<a id="sym-1214941"></a>

## FPlatformFileOpenLog::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 216 · function

```
FString FPlatformFileOpenLog::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

Возвращает результат LowerLevel->ConvertToAbsolutePathForExternalAppForWrite с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForWrite(Filename)
```

<a id="sym-1214942"></a>

## FPlatformFileOpenLog::SendMessageToServer

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 220 · function

```
bool FPlatformFileOpenLog::SendMessageToServer(const TCHAR * Message,IFileServerMessageHandler * Handler)
```

Возвращает результат LowerLevel->SendMessageToServer с аргументами Message, Handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает LowerLevel->SendMessageToServer(Message, Handler)
```

<a id="sym-1214943"></a>

## FPlatformFileOpenLog::FileJournalIsAvailable

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 224 · function

```
bool FPlatformFileOpenLog::FileJournalIsAvailable(const TCHAR * VolumeOrPath=nullptr,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalIsAvailable с аргументами VolumeOrPath, OutErrorLevel, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–228

```
227 Возвращает LowerLevel->FileJournalIsAvailable(VolumeOrPath, OutErrorLevel, OutError)
```

<a id="sym-1214944"></a>

## FPlatformFileOpenLog::FileJournalIterateDirectory

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 229 · function

```
bool FPlatformFileOpenLog::FileJournalIterateDirectory(const TCHAR * Directory,FDirectoryJournalVisitorFunc Visitor,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalIterateDirectory с аргументами Directory, Visitor, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–233

```
232 Возвращает LowerLevel->FileJournalIterateDirectory(Directory, Visitor, OutError)
```

<a id="sym-1214945"></a>

## FPlatformFileOpenLog::FileJournalGetLatestEntry

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 234 · function

```
EFileJournalResult FPlatformFileOpenLog::FileJournalGetLatestEntry(const TCHAR * VolumeName,FFileJournalId & OutJournalId,FFileJournalEntryHandle & OutEntryHandle,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalGetLatestEntry с аргументами VolumeName, OutJournalId, OutEntryHandle, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–238

```
237 Возвращает LowerLevel->FileJournalGetLatestEntry(VolumeName, OutJournalId, OutEntryHandle, OutError)
```

<a id="sym-1214946"></a>

## FPlatformFileOpenLog::FileJournalReadModified

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 239 · function

```
EFileJournalResult FPlatformFileOpenLog::FileJournalReadModified(const TCHAR * VolumeName,const FFileJournalId & JournalIdOfStartingEntry,const FFileJournalEntryHandle & StartingJournalEntry,TMap<FFileJournalFileHandle,FString> & KnownDirectories,TSet<FString> & OutModifiedDirectories,FFileJournalEntryHandle & OutNextJournalEntry,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalReadModified с аргументами VolumeName, JournalIdOfStartingEntry, StartingJournalEntry, KnownDirectories, OutModifiedDirectories, OutNextJournalEntry, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–246

```
244 Возвращает LowerLevel->FileJournalReadModified(VolumeName, JournalIdOfStartingEntry, StartingJournalEntry, KnownDirectories, OutModifiedDirectories, OutNextJournalEntry, OutError)
```

<a id="sym-1214947"></a>

## FPlatformFileOpenLog::FileJournalGetFileData

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 247 · function

```
FFileJournalData FPlatformFileOpenLog::FileJournalGetFileData(const TCHAR * FilenameOrDirectory,FString * OutError=nullptr)
```

Возвращает результат LowerLevel->FileJournalGetFileData с аргументами FilenameOrDirectory, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–251

```
250 Возвращает LowerLevel->FileJournalGetFileData(FilenameOrDirectory, OutError)
```

<a id="sym-1214948"></a>

## FPlatformFileOpenLog::FileJournalGetVolumeName

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 252 · function

```
FString FPlatformFileOpenLog::FileJournalGetVolumeName(FStringView InPath)
```

Возвращает результат LowerLevel->FileJournalGetVolumeName с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает LowerLevel->FileJournalGetVolumeName(InPath)
```

<a id="sym-1214949"></a>

## FPlatformFileOpenLog::FileJournalGetMaximumSize

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 256 · function

```
uint64 FPlatformFileOpenLog::FileJournalGetMaximumSize(const TCHAR * VolumeOrPath=nullptr,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr) const
```

Возвращает результат LowerLevel->FileJournalGetMaximumSize с аргументами VolumeOrPath, OutErrorLevel, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–260

```
259 Возвращает LowerLevel->FileJournalGetMaximumSize(VolumeOrPath, OutErrorLevel, OutError)
```

<a id="sym-1214950"></a>

## FPlatformFileOpenLog::OpenAsyncRead

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 261 · function

```
IAsyncReadFileHandle * FPlatformFileOpenLog::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite=false)
```

AST · строки 261–265

```
264 Возвращает new FLoggingAsyncReadFileHandle(this, Filename, LowerLevel->OpenAsyncRead(Filename, bAllowWrite))
```

<a id="sym-1214951"></a>

## FPlatformFileOpenLog::OpenMappedEx

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 266 · prototype

```
FOpenMappedResult FPlatformFileOpenLog::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192306)

<a id="sym-1214952"></a>

## FPlatformFileOpenLog::OpenMappedEx2

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 267 · prototype

```
FOpenMappedResult FPlatformFileOpenLog::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192307)

<a id="sym-1214953"></a>

## FPlatformFileOpenLog::AddToOpenLog

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 269 · function

```
void FPlatformFileOpenLog::AddToOpenLog(const TCHAR * Filename)
```

AST · строки 269–290

```
271 Вызывает CriticalSection.Lock()
272 Если (bLogDuplicates)
274   Объявляет — FString Text = FString::Printf(TEXT("\"%s\"\n"), Filename);
275   Цикл — for (auto File = LogOutput.CreateIterator(); File; ++File)
277     Вызывает (*File)->Write((uint8*)StringCast<ANSICHAR>(*Text).Get(), Text.Len())
280 Иначе
280   Если (FilenameAccessMap.Find(Filename) == nullptr)
282     Вызывает FilenameAccessMap.Emplace(Filename, ++OpenOrder)
283     Объявляет — FString Text = FString::Printf(TEXT("\"%s\" %llu\n"), Filename, OpenOrder);
284     Цикл — for (auto File = LogOutput.CreateIterator(); File; ++File)
286       Вызывает (*File)->Write((uint8*)StringCast<ANSICHAR>(*Text).Get(), Text.Len())
289 Вызывает CriticalSection.Unlock()
```

<a id="sym-1214954"></a>

## FPlatformFileOpenLog::AddLabelToOpenLog

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 292 · function

```
void FPlatformFileOpenLog::AddLabelToOpenLog(const TCHAR * LabelStr)
```

AST · строки 292–301

```
294 Вызывает CriticalSection.Lock()
295 Цикл — for (auto File = LogOutput.CreateIterator(); File; ++File)
297   Объявляет — FString Text = FString::Printf(TEXT("# %s\n"), LabelStr);
298   Вызывает (*File)->Write((uint8*)StringCast<ANSICHAR>(*Text).Get(), Text.Len())
300 Вызывает CriticalSection.Unlock()
```

<a id="sym-1214955"></a>

## FPlatformFileOpenLog::AddPackageToOpenLog

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 304 · function

```
void FPlatformFileOpenLog::AddPackageToOpenLog(const TCHAR * Filename)
```

Передаёт управление AddToOpenLog с аргументами Filename. Сам вызов записан как отдельная инструкция.

AST · строки 304–308

```
307 Вызывает AddToOpenLog(Filename)
```

<a id="sym-1214956"></a>

## FPlatformFileOpenLog::AddLabel

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 311 · function

```
void FPlatformFileOpenLog::AddLabel(const FmtType & Fmt,Types...Args)
```

AST · строки 311–316

```
313 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
314 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FCsvProfiler::AddLabel");
315 Вызывает AddLabelInternal((const TCHAR*)Fmt, Args...)
```

<a id="sym-1214957"></a>

## FPlatformFileOpenLog::AddLabelInternal

Source/Runtime/Core/Public/HAL/IPlatformFileOpenLogWrapper.h, строка 319 · prototype

```
void VARARGS FPlatformFileOpenLog::AddLabelInternal(const TCHAR * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 315](symbols-1215.md#sym-1214956)

<a id="sym-1214958"></a>

## UE::LLMPrivate::HandleAssert

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 58 · prototype

```
bool UE::LLMPrivate::HandleAssert(bool bLog,const TCHAR * Format,...)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192619)

<a id="sym-1214959"></a>

## UE::LLMPrivate::TrueOnFirstCallOnly

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 62 · function

```
bool UE::LLMPrivate::TrueOnFirstCallOnly(const Type &)
```

AST · строки 62–68

```
64 Объявляет — static bool bValue = true;
65 Объявляет — bool Result = bValue;
66 Записывает в bValue значение false
67 Возвращает Result
```

<a id="sym-1214960"></a>

## UE::LLM::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 159 · prototype

```
UE::LLM::ENUM_CLASS_FLAGS(ESizeParams)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1214961"></a>

## UE::LLM::GetLLMProfilingDir

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 164 · prototype

```
FString UE::LLM::GetLLMProfilingDir()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192418)

Комментарий исходника

```
Returns the preferred directory path for LLM profiling output files (i.e.: Saved/Profiling/LLM/).
```

<a id="sym-1214962"></a>

## LLMGetTagNameANSI

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 333 · prototype

```
const ANSICHAR * LLMGetTagNameANSI(ELLMTag Tag)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192454)

<a id="sym-1214963"></a>

## LLMGetTagName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 334 · prototype

```
const TCHAR * LLMGetTagName(ELLMTag Tag)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192452)

<a id="sym-1214964"></a>

## LLMGetUntaggedTagName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 335 · prototype

```
const FName LLMGetUntaggedTagName(ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192453)

<a id="sym-1214965"></a>

## UE::LLMPrivate::FPrivateCallbacks::AddInitialisedCallback

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 515 · prototype

```
void UE::LLMPrivate::FPrivateCallbacks::AddInitialisedCallback(FLLMInitialisedCallback Callback,UPTRINT UserData)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192446)

<a id="sym-1214966"></a>

## UE::LLMPrivate::FPrivateCallbacks::AddTagCreationCallback

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 518 · prototype

```
void UE::LLMPrivate::FPrivateCallbacks::AddTagCreationCallback(FTagCreationCallback Callback,UPTRINT UserData)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192447)

Комментарий исходника

```
There is no RemoveInitialiseCallback because it is triggered and cleared before Main is called,
there should be no need to remove a callback before then.
```

<a id="sym-1214967"></a>

## UE::LLMPrivate::FPrivateCallbacks::RemoveTagCreationCallback

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 519 · prototype

```
void UE::LLMPrivate::FPrivateCallbacks::RemoveTagCreationCallback(FTagCreationCallback Callback)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192448)

<a id="sym-1214968"></a>

## FLowLevelMemTracker::Get

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 541 · function

```
FLowLevelMemTracker & FLowLevelMemTracker::Get()
```

Границы Ctags · строки 541–547

```
543 Если (TrackerInstance)
544   Возвращает *TrackerInstance
545 Иначе
546   Возвращает Construct()
```

<a id="sym-1214969"></a>

## FLowLevelMemTracker::Construct

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 549 · prototype

```
FLowLevelMemTracker & FLowLevelMemTracker::Construct()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192455)

<a id="sym-1214970"></a>

## FLowLevelMemTracker::IsEnabled

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 555 · prototype

```
bool FLowLevelMemTracker::IsEnabled()
```

[Разбор связанной реализации](symbols-1216.md#sym-1215058)

Комментарий исходника

```
Return whether LLM is enabled - activated by the commandline and is tracking allocations.
Also returns true early during startup before commandline has been processed.
```

<a id="sym-1214971"></a>

## FLowLevelMemTracker::ProcessCommandLine

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 561 · prototype

```
void FLowLevelMemTracker::ProcessCommandLine(const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192463)

Комментарий исходника

```
We always start up running, but if the commandline disables us, we will do it later after main
(can't get the commandline early enough in a cross-platform way).
```

<a id="sym-1214972"></a>

## FLowLevelMemTracker::GetTotalTrackedMemory

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 564 · prototype

```
uint64 FLowLevelMemTracker::GetTotalTrackedMemory(ELLMTracker Tracker)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192464)

Комментарий исходника

```
Return the total amount of memory being tracked.
```

<a id="sym-1214973"></a>

## FLowLevelMemTracker::OnLowLevelAlloc

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 577 · prototype

```
void FLowLevelMemTracker::OnLowLevelAlloc(ELLMTracker Tracker,const void * Ptr,uint64 Size,ELLMTag DefaultTag=ELLMTag::Untagged,ELLMAllocType AllocType=ELLMAllocType::None,bool bTrackInMemPro=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192465)

Комментарий исходника

```
Records the use of memory that was allocated for a pointer.

@param Tracker Which tracker to use, the high-level default tracker for regular engine allocations, or the
       low-level platform tracker for memory management systems.
@param Ptr The pointer that was allocated.
@param Size The size of the memory that was allocated for the pointer.
@param DefaultTag The tag to use if there is no tag already in scope on the callstack.
@param AllocType Type of allocation, FMalloc for regular allocations done through GMalloc, System for others.
@param bTrackInMemPro Whether to pass the allocation/free information on to FMemProProfiler.
```

<a id="sym-1214974"></a>

## FLowLevelMemTracker::OnLowLevelAlloc

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 579 · prototype

```
void FLowLevelMemTracker::OnLowLevelAlloc(ELLMTracker Tracker,const void * Ptr,uint64 Size,FName DefaultTag,ELLMAllocType AllocType=ELLMAllocType::None,bool bTrackInMemPro=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192466)

<a id="sym-1214975"></a>

## FLowLevelMemTracker::OnLowLevelFree

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 591 · prototype

```
void FLowLevelMemTracker::OnLowLevelFree(ELLMTracker Tracker,const void * Ptr,ELLMAllocType AllocType=ELLMAllocType::None,bool bTrackInMemPro=true)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192467)

Комментарий исходника

```
Records the release of memory that was allocated for a pointer.

@param Tracker Which tracker to use, the high-level default tracker for regular engine allocations, or the
       low-level platform tracker for memory management systems.
@param Ptr The pointer that was freed.
@param AllocType Type of allocation, FMalloc for regular allocations done through GMalloc, System for others.
@param bTrackInMemPro Whether to pass the allocation/free information on to FMemProProfiler.
```

<a id="sym-1214976"></a>

## FLowLevelMemTracker::OnLowLevelChangeInMemoryUse

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 603 · prototype

```
void FLowLevelMemTracker::OnLowLevelChangeInMemoryUse(ELLMTracker Tracker,int64 DeltaMemory,ELLMTag DefaultTag=ELLMTag::Untagged,ELLMAllocType AllocType=ELLMAllocType::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192468)

Комментарий исходника

```
Records an allocation or release of memory by a system that is not directly associated with a single pointer.

@param Tracker Which tracker to use, the high-level default tracker for regular engine allocations, or the
       low-level platform tracker for memory management systems.
@param DeltaMemory The amount of memory that was allocated (positive) or freed (negative)
@param DefaultTag The tag to use if there is no tag already in scope on the callstack.
@param AllocType Type of allocation, FMalloc for regular allocations done through GMalloc, System for others.
```

<a id="sym-1214977"></a>

## FLowLevelMemTracker::OnLowLevelChangeInMemoryUse

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 604 · prototype

```
void FLowLevelMemTracker::OnLowLevelChangeInMemoryUse(ELLMTracker Tracker,int64 DeltaMemory,FName DefaultTag,ELLMAllocType AllocType=ELLMAllocType::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192469)

<a id="sym-1214978"></a>

## FLowLevelMemTracker::OnLowLevelAllocMoved

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 607 · prototype

```
void FLowLevelMemTracker::OnLowLevelAllocMoved(ELLMTracker Tracker,const void * Dest,const void * Source,ELLMAllocType AllocType=ELLMAllocType::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192470)

Комментарий исходника

```
Call if an allocation is moved in memory, such as in a defragger.
```

<a id="sym-1214979"></a>

## FLowLevelMemTracker::UpdateStatsPerFrame

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 611 · prototype

```
void FLowLevelMemTracker::UpdateStatsPerFrame(const TCHAR * LogName=nullptr)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192460)

Комментарий исходника

```
Updates memory stats and optionally publishes them to observers.
```

<a id="sym-1214980"></a>

## FLowLevelMemTracker::Tick

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 613 · prototype

```
void FLowLevelMemTracker::Tick()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192461)

Комментарий исходника

```
Updates memory stats.
```

<a id="sym-1214981"></a>

## FLowLevelMemTracker::SetProgramSize

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 616 · prototype

```
void FLowLevelMemTracker::SetProgramSize(uint64 InProgramSize)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192462)

Комментарий исходника

```
Optionally set the amount of memory taken up before the game starts for executable and data segments .
```

<a id="sym-1214982"></a>

## FLowLevelMemTracker::Exec

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 619 · prototype

```
bool FLowLevelMemTracker::Exec(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192471)

Комментарий исходника

```
console command handler
```

<a id="sym-1214983"></a>

## FLowLevelMemTracker::IsTagSetActive

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 622 · prototype

```
bool FLowLevelMemTracker::IsTagSetActive(ELLMTagSet Set)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192472)

Комментарий исходника

```
Report whether the given TagSet is active, e.g. AssetTracking.
```

<a id="sym-1214984"></a>

## FLowLevelMemTracker::ShouldReduceThreads

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 625 · prototype

```
bool FLowLevelMemTracker::ShouldReduceThreads()
```

[Разбор связанной реализации](symbols-1193.md#sym-1192473)

Комментарий исходника

```
For some tag sets, it's really useful to reduce threads, to attribute allocations to assets, for instance.
```

<a id="sym-1214985"></a>

## FLowLevelMemTracker::GetActiveTagData

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 628 · prototype

```
const UE::LLMPrivate::FTagData * FLowLevelMemTracker::GetActiveTagData(ELLMTracker Tracker,ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192497)

Комментарий исходника

```
Get an opaque identifier for the top active tag for the given tracker.
```

<a id="sym-1214986"></a>

## FLowLevelMemTracker::RegisterPlatformTag

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 631 · prototype

```
void FLowLevelMemTracker::RegisterPlatformTag(int32 Tag,const TCHAR * Name,FName StatName,FName SummaryStatName,int32 ParentTag=-1)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192474)

Комментарий исходника

```
Register custom ELLMTags.
```

<a id="sym-1214987"></a>

## FLowLevelMemTracker::RegisterProjectTag

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 632 · prototype

```
void FLowLevelMemTracker::RegisterProjectTag(int32 Tag,const TCHAR * Name,FName StatName,FName SummaryStatName,int32 ParentTag=-1)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192475)

<a id="sym-1214988"></a>

## FLowLevelMemTracker::GetTrackedTags

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 635 · prototype

```
TArray<const UE::LLMPrivate::FTagData * > FLowLevelMemTracker::GetTrackedTags(ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192478)

Комментарий исходника

```
Get all tags being tracked.
```

<a id="sym-1214989"></a>

## FLowLevelMemTracker::GetTrackedTags

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 638 · prototype

```
TArray<const UE::LLMPrivate::FTagData * > FLowLevelMemTracker::GetTrackedTags(ELLMTracker Tracker,ELLMTagSet TagSet=ELLMTagSet::None)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192479)

Комментарий исходника

```
Get all tags being tracked by the given tracker.
```

<a id="sym-1214990"></a>

## FLowLevelMemTracker::GetTrackedTagsNamesWithAmount

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 640 · prototype

```
void FLowLevelMemTracker::GetTrackedTagsNamesWithAmount(TMap<FName,uint64> & TagsNamesWithAmount,ELLMTracker Tracker,ELLMTagSet TagSet)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192480)

<a id="sym-1214991"></a>

## FLowLevelMemTracker::GetTrackedTagsNamesWithAmountFiltered

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 641 · prototype

```
void FLowLevelMemTracker::GetTrackedTagsNamesWithAmountFiltered(TMap<FName,uint64> & TagsNamesWithAmount,ELLMTracker Tracker,ELLMTagSet TagSet,TArray<FLLMTagSetAllocationFilter> & Filters)
```

[Разбор связанной реализации](symbols-1193.md#sym-1192481)

<a id="sym-1214992"></a>

## FLowLevelMemTracker::FindTagByName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 644 · prototype

```
bool FLowLevelMemTracker::FindTagByName(const TCHAR * Name,uint64 & OutTag,ELLMTagSet InTagSet=ELLMTagSet::None) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192482)

Комментарий исходника

```
Look up the ELLMTag associated with the given display name.
```

<a id="sym-1214993"></a>

## FLowLevelMemTracker::FindTagDisplayName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 647 · prototype

```
FName FLowLevelMemTracker::FindTagDisplayName(uint64 Tag) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192483)

Комментарий исходника

```
Get the display name for the given ELLMTag.
```

<a id="sym-1214994"></a>

## FLowLevelMemTracker::FindPtrDisplayName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 648 · prototype

```
FName FLowLevelMemTracker::FindPtrDisplayName(void * Ptr) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192484)

<a id="sym-1214995"></a>

## FLowLevelMemTracker::GetTagDisplayName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 651 · prototype

```
FName FLowLevelMemTracker::GetTagDisplayName(const UE::LLMPrivate::FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192485)

Комментарий исходника

```
Get the display name for the given FTagData.
```

<a id="sym-1214996"></a>

## FLowLevelMemTracker::GetTagDisplayPathName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 654 · prototype

```
FString FLowLevelMemTracker::GetTagDisplayPathName(const UE::LLMPrivate::FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192486)

Комментарий исходника

```
Get the path name for the given FTagData from a chain of its parents' display names.
```

<a id="sym-1214997"></a>

## FLowLevelMemTracker::GetTagDisplayPathName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 655 · prototype

```
void FLowLevelMemTracker::GetTagDisplayPathName(const UE::LLMPrivate::FTagData * TagData,FStringBuilderBase & OutPathName,int32 MaxLen=-1) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192487)

<a id="sym-1214998"></a>

## FLowLevelMemTracker::GetTagUniqueName

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 659 · prototype

```
FName FLowLevelMemTracker::GetTagUniqueName(const UE::LLMPrivate::FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192488)

Комментарий исходника

```
Get the unique identifier name for the given FTagData.
```

<a id="sym-1214999"></a>

## FLowLevelMemTracker::GetTagParent

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 662 · prototype

```
const UE::LLMPrivate::FTagData * FLowLevelMemTracker::GetTagParent(const UE::LLMPrivate::FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192489)

Комментарий исходника

```
Return the TagData that is the parent scope of the given TagData, or nullptr if no parent.
```

<a id="sym-1215000"></a>

## FLowLevelMemTracker::GetTagIsEnumTag

Source/Runtime/Core/Public/HAL/LowLevelMemTracker.h, строка 665 · prototype

```
bool FLowLevelMemTracker::GetTagIsEnumTag(const UE::LLMPrivate::FTagData * TagData) const
```

[Разбор связанной реализации](symbols-1193.md#sym-1192490)

Комментарий исходника

```
Return true if and only if the TagData is an ELLMTag or a custom-declared platform or project ELLMTag.
```

