# Записи 1857001–1858000

[По модулям](README.md) · [Предыдущий том](symbols-1857.md) · [Следующий том](symbols-1859.md)

<a id="sym-1857001"></a>

## CRYPTO_atomic_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 75 · prototype

```
int CRYPTO_atomic_add(int * val,int amount,int * ret,CRYPTO_RWLOCK * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857002"></a>

## crypto_ex_data_st::STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 87 · prototype

```
crypto_ex_data_st::STACK_OF(void)
```

[Одноимённые определения макроса](macros.md#macro-1830)

<a id="sym-1857003"></a>

## DEFINE_STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 89 · prototype

```
DEFINE_STACK_OF(void)
```

[Одноимённые определения макроса](macros.md#macro-449)

<a id="sym-1857004"></a>

## OPENSSL_strlcpy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 146 · prototype

```
size_t OPENSSL_strlcpy(char * dst,const char * src,size_t siz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857005"></a>

## OPENSSL_strlcat

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 147 · prototype

```
size_t OPENSSL_strlcat(char * dst,const char * src,size_t siz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857006"></a>

## OPENSSL_strnlen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 148 · prototype

```
size_t OPENSSL_strnlen(const char * str,size_t maxlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857007"></a>

## OPENSSL_buf2hexstr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 149 · prototype

```
char * OPENSSL_buf2hexstr(const unsigned char * buffer,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857008"></a>

## OPENSSL_hexstr2buf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 150 · prototype

```
unsigned char * OPENSSL_hexstr2buf(const char * str,long * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857009"></a>

## OPENSSL_hexchar2int

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 151 · prototype

```
int OPENSSL_hexchar2int(unsigned char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857010"></a>

## OpenSSL_version_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 155 · prototype

```
unsigned long OpenSSL_version_num(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857011"></a>

## OpenSSL_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 156 · prototype

```
const char * OpenSSL_version(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857012"></a>

## OPENSSL_issetugid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 164 · prototype

```
int OPENSSL_issetugid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857013"></a>

## CRYPTO_get_ex_new_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 172 · prototype

```
__owur int CRYPTO_get_ex_new_index(int class_index,long argl,void * argp,CRYPTO_EX_new * new_func,CRYPTO_EX_dup * dup_func,CRYPTO_EX_free * free_func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857014"></a>

## CRYPTO_free_ex_index

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 176 · prototype

```
int CRYPTO_free_ex_index(int class_index,int idx)
```

Комментарий исходника

```
No longer use an index.
```

<a id="sym-1857015"></a>

## CRYPTO_new_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 182 · prototype

```
int CRYPTO_new_ex_data(int class_index,void * obj,CRYPTO_EX_DATA * ad)
```

Комментарий исходника

```
Initialise/duplicate/free CRYPTO_EX_DATA variables corresponding to a
given class (invokes whatever per-class callbacks are applicable)
```

<a id="sym-1857016"></a>

## CRYPTO_dup_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 183 · prototype

```
int CRYPTO_dup_ex_data(int class_index,CRYPTO_EX_DATA * to,const CRYPTO_EX_DATA * from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857017"></a>

## CRYPTO_free_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 186 · prototype

```
void CRYPTO_free_ex_data(int class_index,void * obj,CRYPTO_EX_DATA * ad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857018"></a>

## CRYPTO_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 192 · prototype

```
int CRYPTO_set_ex_data(CRYPTO_EX_DATA * ad,int idx,void * val)
```

Комментарий исходника

```
Get/set data in a CRYPTO_EX_DATA variable corresponding to a particular
index (relative to the class type involved)
```

<a id="sym-1857019"></a>

## CRYPTO_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 193 · prototype

```
void * CRYPTO_get_ex_data(const CRYPTO_EX_DATA * ad,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857020"></a>

## CRYPTO_set_mem_functions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 256 · prototype

```
int CRYPTO_set_mem_functions(void * (* m)(size_t,const char *,int),void * (* r)(void *,size_t,const char *,int),void (* f)(void *,const char *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857021"></a>

## CRYPTO_set_mem_debug

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 260 · prototype

```
int CRYPTO_set_mem_debug(int flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857022"></a>

## CRYPTO_get_mem_functions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 261 · prototype

```
void CRYPTO_get_mem_functions(void * (** m)(size_t,const char *,int),void * (** r)(void *,size_t,const char *,int),void (** f)(void *,const char *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857023"></a>

## CRYPTO_malloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 266 · prototype

```
void * CRYPTO_malloc(size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857024"></a>

## CRYPTO_zalloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 267 · prototype

```
void * CRYPTO_zalloc(size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857025"></a>

## CRYPTO_memdup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 268 · prototype

```
void * CRYPTO_memdup(const void * str,size_t siz,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857026"></a>

## CRYPTO_strdup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 269 · prototype

```
char * CRYPTO_strdup(const char * str,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857027"></a>

## CRYPTO_strndup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 270 · prototype

```
char * CRYPTO_strndup(const char * str,size_t s,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857028"></a>

## CRYPTO_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 271 · prototype

```
void CRYPTO_free(void * ptr,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857029"></a>

## CRYPTO_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 272 · prototype

```
void CRYPTO_clear_free(void * ptr,size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857030"></a>

## CRYPTO_realloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 273 · prototype

```
void * CRYPTO_realloc(void * addr,size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857031"></a>

## CRYPTO_clear_realloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 274 · prototype

```
void * CRYPTO_clear_realloc(void * addr,size_t old_num,size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857032"></a>

## CRYPTO_secure_malloc_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 277 · prototype

```
int CRYPTO_secure_malloc_init(size_t sz,int minsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857033"></a>

## CRYPTO_secure_malloc_done

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 278 · prototype

```
int CRYPTO_secure_malloc_done(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857034"></a>

## CRYPTO_secure_malloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 279 · prototype

```
void * CRYPTO_secure_malloc(size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857035"></a>

## CRYPTO_secure_zalloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 280 · prototype

```
void * CRYPTO_secure_zalloc(size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857036"></a>

## CRYPTO_secure_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 281 · prototype

```
void CRYPTO_secure_free(void * ptr,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857037"></a>

## CRYPTO_secure_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 282 · prototype

```
void CRYPTO_secure_clear_free(void * ptr,size_t num,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857038"></a>

## CRYPTO_secure_allocated

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 284 · prototype

```
int CRYPTO_secure_allocated(const void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857039"></a>

## CRYPTO_secure_malloc_initialized

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 285 · prototype

```
int CRYPTO_secure_malloc_initialized(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857040"></a>

## CRYPTO_secure_actual_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 286 · prototype

```
size_t CRYPTO_secure_actual_size(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857041"></a>

## CRYPTO_secure_used

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 287 · prototype

```
size_t CRYPTO_secure_used(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857042"></a>

## OPENSSL_cleanse

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 289 · prototype

```
void OPENSSL_cleanse(void * ptr,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857043"></a>

## CRYPTO_mem_debug_push

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 296 · prototype

```
int CRYPTO_mem_debug_push(const char * info,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857044"></a>

## CRYPTO_mem_debug_pop

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 297 · prototype

```
int CRYPTO_mem_debug_pop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857045"></a>

## CRYPTO_get_alloc_counts

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 298 · prototype

```
void CRYPTO_get_alloc_counts(int * mcount,int * rcount,int * fcount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857046"></a>

## CRYPTO_mem_debug_malloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 306 · prototype

```
void CRYPTO_mem_debug_malloc(void * addr,size_t num,int flag,const char * file,int line)
```

Комментарий исходника

```
-
Debugging functions (enabled by CRYPTO_set_mem_debug(1))
The flag argument has the following significance:
  0:   called before the actual memory allocation has taken place
  1:   called after the actual memory allocation has taken place
```

<a id="sym-1857047"></a>

## CRYPTO_mem_debug_realloc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 308 · prototype

```
void CRYPTO_mem_debug_realloc(void * addr1,void * addr2,size_t num,int flag,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857048"></a>

## CRYPTO_mem_debug_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 310 · prototype

```
void CRYPTO_mem_debug_free(void * addr,int flag,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857049"></a>

## CRYPTO_mem_leaks_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 313 · prototype

```
int CRYPTO_mem_leaks_cb(int (* cb)(const char * str,size_t len,void * u),void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857050"></a>

## CRYPTO_mem_leaks_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 316 · prototype

```
int CRYPTO_mem_leaks_fp(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857051"></a>

## CRYPTO_mem_leaks

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 318 · prototype

```
int CRYPTO_mem_leaks(BIO * bio)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857052"></a>

## OPENSSL_die

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 322 · prototype

```
ossl_noreturn void OPENSSL_die(const char * assertion,const char * file,int line)
```

Комментарий исходника

```
die if we have to
```

<a id="sym-1857053"></a>

## OPENSSL_isservice

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 329 · prototype

```
int OPENSSL_isservice(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857054"></a>

## FIPS_mode

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 331 · prototype

```
int FIPS_mode(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857055"></a>

## FIPS_mode_set

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 332 · prototype

```
int FIPS_mode_set(int r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857056"></a>

## OPENSSL_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 334 · prototype

```
void OPENSSL_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857057"></a>

## OPENSSL_fork_prepare

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 336 · prototype

```
void OPENSSL_fork_prepare(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857058"></a>

## OPENSSL_fork_parent

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 337 · prototype

```
void OPENSSL_fork_parent(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857059"></a>

## OPENSSL_fork_child

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 338 · prototype

```
void OPENSSL_fork_child(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857060"></a>

## OPENSSL_gmtime

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 341 · prototype

```
struct:tm * OPENSSL_gmtime(const time_t * timer,struct tm * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857061"></a>

## OPENSSL_gmtime_adj

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 342 · prototype

```
int OPENSSL_gmtime_adj(struct tm * tm,int offset_day,long offset_sec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857062"></a>

## OPENSSL_gmtime_diff

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 343 · prototype

```
int OPENSSL_gmtime_diff(int * pday,int * psec,const struct tm * from,const struct tm * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857063"></a>

## CRYPTO_memcmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 353 · prototype

```
int CRYPTO_memcmp(const void * in_a,const void * in_b,size_t len)
```

Комментарий исходника

```
CRYPTO_memcmp returns zero iff the |len| bytes at |a| and |b| are equal.
It takes an amount of time dependent on |len|, but independent of the
contents of |a| and |b|. Unlike memcmp, it cannot be used to put elements
into a defined order as the return value when a != b is undefined, other
than to be non-zero.
```

<a id="sym-1857064"></a>

## OPENSSL_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 387 · prototype

```
void OPENSSL_cleanup(void)
```

Комментарий исходника

```
Library initialisation functions
```

<a id="sym-1857065"></a>

## OPENSSL_init_crypto

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 388 · prototype

```
int OPENSSL_init_crypto(uint64_t opts,const OPENSSL_INIT_SETTINGS * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857066"></a>

## OPENSSL_atexit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 389 · prototype

```
int OPENSSL_atexit(void (* handler)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857067"></a>

## OPENSSL_thread_stop

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 390 · prototype

```
void OPENSSL_thread_stop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857068"></a>

## OPENSSL_INIT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 393 · prototype

```
OPENSSL_INIT_SETTINGS * OPENSSL_INIT_new(void)
```

Комментарий исходника

```
Low-level control of initialization
```

<a id="sym-1857069"></a>

## OPENSSL_INIT_set_config_filename

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 395 · prototype

```
int OPENSSL_INIT_set_config_filename(OPENSSL_INIT_SETTINGS * settings,const char * config_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857070"></a>

## OPENSSL_INIT_set_config_file_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 397 · prototype

```
void OPENSSL_INIT_set_config_file_flags(OPENSSL_INIT_SETTINGS * settings,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857071"></a>

## OPENSSL_INIT_set_config_appname

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 399 · prototype

```
int OPENSSL_INIT_set_config_appname(OPENSSL_INIT_SETTINGS * settings,const char * config_appname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857072"></a>

## OPENSSL_INIT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 402 · prototype

```
void OPENSSL_INIT_free(OPENSSL_INIT_SETTINGS * settings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857073"></a>

## CRYPTO_THREAD_run_once

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 431 · prototype

```
int CRYPTO_THREAD_run_once(CRYPTO_ONCE * once,void (* init)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857074"></a>

## CRYPTO_THREAD_init_local

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 433 · prototype

```
int CRYPTO_THREAD_init_local(CRYPTO_THREAD_LOCAL * key,void (* cleanup)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857075"></a>

## CRYPTO_THREAD_get_local

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 434 · prototype

```
void * CRYPTO_THREAD_get_local(CRYPTO_THREAD_LOCAL * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857076"></a>

## CRYPTO_THREAD_set_local

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 435 · prototype

```
int CRYPTO_THREAD_set_local(CRYPTO_THREAD_LOCAL * key,void * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857077"></a>

## CRYPTO_THREAD_cleanup_local

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 436 · prototype

```
int CRYPTO_THREAD_cleanup_local(CRYPTO_THREAD_LOCAL * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857078"></a>

## CRYPTO_THREAD_get_current_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 438 · prototype

```
CRYPTO_THREAD_ID CRYPTO_THREAD_get_current_id(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857079"></a>

## CRYPTO_THREAD_compare_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/crypto.h, строка 439 · prototype

```
int CRYPTO_THREAD_compare_id(CRYPTO_THREAD_ID a,CRYPTO_THREAD_ID b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857080"></a>

## ERR_load_CRYPTO_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/cryptoerr.h, строка 21 · prototype

```
int ERR_load_CRYPTO_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857081"></a>

## DEFINE_STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 59 · prototype

```
SCT DEFINE_STACK_OF(CTLOG)
```

[Одноимённые определения макроса](macros.md#macro-449)

<a id="sym-1857082"></a>

## CT_POLICY_EVAL_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 73 · prototype

```
void CT_POLICY_EVAL_CTX_free(CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Deletes a policy evaluation context and anything it owns.
```

<a id="sym-1857083"></a>

## CT_POLICY_EVAL_CTX_get0_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 76 · prototype

```
X509 * CT_POLICY_EVAL_CTX_get0_cert(const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Gets the peer certificate that the SCTs are for
```

<a id="sym-1857084"></a>

## CT_POLICY_EVAL_CTX_set1_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 83 · prototype

```
int CT_POLICY_EVAL_CTX_set1_cert(CT_POLICY_EVAL_CTX * ctx,X509 * cert)
```

Комментарий исходника

```
Sets the certificate associated with the received SCTs.
Increments the reference count of cert.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1857085"></a>

## CT_POLICY_EVAL_CTX_get0_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 86 · prototype

```
X509 * CT_POLICY_EVAL_CTX_get0_issuer(const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Gets the issuer of the aforementioned certificate
```

<a id="sym-1857086"></a>

## CT_POLICY_EVAL_CTX_set1_issuer

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 93 · prototype

```
int CT_POLICY_EVAL_CTX_set1_issuer(CT_POLICY_EVAL_CTX * ctx,X509 * issuer)
```

Комментарий исходника

```
Sets the issuer of the certificate associated with the received SCTs.
Increments the reference count of issuer.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1857087"></a>

## CT_POLICY_EVAL_CTX_get0_log_store

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 96 · prototype

```
const CTLOG_STORE * CT_POLICY_EVAL_CTX_get0_log_store(const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Gets the CT logs that are trusted sources of SCTs
```

<a id="sym-1857088"></a>

## CT_POLICY_EVAL_CTX_set_shared_CTLOG_STORE

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 99 · prototype

```
void CT_POLICY_EVAL_CTX_set_shared_CTLOG_STORE(CT_POLICY_EVAL_CTX * ctx,CTLOG_STORE * log_store)
```

Комментарий исходника

```
Sets the log store that is in use. It must outlive the CT_POLICY_EVAL_CTX.
```

<a id="sym-1857089"></a>

## CT_POLICY_EVAL_CTX_get_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 107 · prototype

```
uint64_t CT_POLICY_EVAL_CTX_get_time(const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Gets the time, in milliseconds since the Unix epoch, that will be used as the
current time when checking whether an SCT was issued in the future.
Such SCTs will fail validation, as required by RFC6962.
```

<a id="sym-1857090"></a>

## CT_POLICY_EVAL_CTX_set_time

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 115 · prototype

```
void CT_POLICY_EVAL_CTX_set_time(CT_POLICY_EVAL_CTX * ctx,uint64_t time_in_ms)
```

Комментарий исходника

```
Sets the time to evaluate SCTs against, in milliseconds since the Unix epoch.
If an SCT's timestamp is after this time, it will be interpreted as having
been issued in the future. RFC6962 states that "TLS clients MUST reject SCTs
whose timestamp is in the future", so an SCT will not validate in this case.
```

<a id="sym-1857091"></a>

## SCT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 125 · prototype

```
SCT * SCT_new(void)
```

Комментарий исходника

```
Creates a new, blank SCT.
The caller is responsible for calling SCT_free when finished with the SCT.
```

<a id="sym-1857092"></a>

## SCT_new_from_base64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 131 · prototype

```
SCT * SCT_new_from_base64(unsigned char version,const char * logid_base64,ct_log_entry_type_t entry_type,uint64_t timestamp,const char * extensions_base64,const char * signature_base64)
```

Комментарий исходника

```
Creates a new SCT from some base64-encoded strings.
The caller is responsible for calling SCT_free when finished with the SCT.
```

<a id="sym-1857093"></a>

## SCT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 141 · prototype

```
void SCT_free(SCT * sct)
```

Комментарий исходника

```
Frees the SCT and the underlying data structures.
```

<a id="sym-1857094"></a>

## SCT_LIST_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 147 · prototype

```
void SCT_LIST_free(STACK_OF (SCT)* a)
```

Комментарий исходника

```
Free a stack of SCTs, and the underlying SCTs themselves.
Intended to be compatible with X509V3_EXT_FREE.
```

<a id="sym-1857095"></a>

## SCT_get_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 152 · prototype

```
sct_version_t SCT_get_version(const SCT * sct)
```

Комментарий исходника

```
Returns the version of the SCT.
```

<a id="sym-1857096"></a>

## SCT_set_version

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 158 · prototype

```
__owur int SCT_set_version(SCT * sct,sct_version_t version)
```

Комментарий исходника

```
Set the version of an SCT.
Returns 1 on success, 0 if the version is unrecognized.
```

<a id="sym-1857097"></a>

## SCT_get_log_entry_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 163 · prototype

```
ct_log_entry_type_t SCT_get_log_entry_type(const SCT * sct)
```

Комментарий исходника

```
Returns the log entry type of the SCT.
```

<a id="sym-1857098"></a>

## SCT_set_log_entry_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 169 · prototype

```
__owur int SCT_set_log_entry_type(SCT * sct,ct_log_entry_type_t entry_type)
```

Комментарий исходника

```
Set the log entry type of an SCT.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1857099"></a>

## SCT_get0_log_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 176 · prototype

```
size_t SCT_get0_log_id(const SCT * sct,unsigned char ** log_id)
```

Комментарий исходника

```
Gets the ID of the log that an SCT came from.
Ownership of the log ID remains with the SCT.
Returns the length of the log ID.
```

<a id="sym-1857100"></a>

## SCT_set0_log_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 183 · prototype

```
__owur int SCT_set0_log_id(SCT * sct,unsigned char * log_id,size_t log_id_len)
```

Комментарий исходника

```
Set the log ID of an SCT to point directly to the *log_id specified.
The SCT takes ownership of the specified pointer.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1857101"></a>

## SCT_set1_log_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 190 · prototype

```
__owur int SCT_set1_log_id(SCT * sct,const unsigned char * log_id,size_t log_id_len)
```

Комментарий исходника

```
Set the log ID of an SCT.
This makes a copy of the log_id.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1857102"></a>

## SCT_get_timestamp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 196 · prototype

```
uint64_t SCT_get_timestamp(const SCT * sct)
```

Комментарий исходника

```
Returns the timestamp for the SCT (epoch time in milliseconds).
```

<a id="sym-1857103"></a>

## SCT_set_timestamp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 201 · prototype

```
void SCT_set_timestamp(SCT * sct,uint64_t timestamp)
```

Комментарий исходника

```
Set the timestamp of an SCT (epoch time in milliseconds).
```

<a id="sym-1857104"></a>

## SCT_get_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 208 · prototype

```
int SCT_get_signature_nid(const SCT * sct)
```

Комментарий исходника

```
Return the NID for the signature used by the SCT.
For CT v1, this will be either NID_sha256WithRSAEncryption or
NID_ecdsa_with_SHA256 (or NID_undef if incorrect/unset).
```

<a id="sym-1857105"></a>

## SCT_set_signature_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 216 · prototype

```
__owur int SCT_set_signature_nid(SCT * sct,int nid)
```

Комментарий исходника

```
Set the signature type of an SCT
For CT v1, this should be either NID_sha256WithRSAEncryption or
NID_ecdsa_with_SHA256.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1857106"></a>

## SCT_get0_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 223 · prototype

```
size_t SCT_get0_extensions(const SCT * sct,unsigned char ** ext)
```

Комментарий исходника

```
Set *ext to point to the extension data for the SCT. ext must not be NULL.
The SCT retains ownership of this pointer.
Returns length of the data pointed to.
```

<a id="sym-1857107"></a>

## SCT_set0_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 229 · prototype

```
void SCT_set0_extensions(SCT * sct,unsigned char * ext,size_t ext_len)
```

Комментарий исходника

```
Set the extensions of an SCT to point directly to the *ext specified.
The SCT takes ownership of the specified pointer.
```

<a id="sym-1857108"></a>

## SCT_set1_extensions

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 236 · prototype

```
__owur int SCT_set1_extensions(SCT * sct,const unsigned char * ext,size_t ext_len)
```

Комментарий исходника

```
Set the extensions of an SCT.
This takes a copy of the ext.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1857109"></a>

## SCT_get0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 244 · prototype

```
size_t SCT_get0_signature(const SCT * sct,unsigned char ** sig)
```

Комментарий исходника

```
Set *sig to point to the signature for the SCT. sig must not be NULL.
The SCT retains ownership of this pointer.
Returns length of the data pointed to.
```

<a id="sym-1857110"></a>

## SCT_set0_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 250 · prototype

```
void SCT_set0_signature(SCT * sct,unsigned char * sig,size_t sig_len)
```

Комментарий исходника

```
Set the signature of an SCT to point directly to the *sig specified.
The SCT takes ownership of the specified pointer.
```

<a id="sym-1857111"></a>

## SCT_set1_signature

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 256 · prototype

```
__owur int SCT_set1_signature(SCT * sct,const unsigned char * sig,size_t sig_len)
```

Комментарий исходника

```
Set the signature of an SCT to be a copy of the *sig specified.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1857112"></a>

## SCT_get_source

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 262 · prototype

```
sct_source_t SCT_get_source(const SCT * sct)
```

Комментарий исходника

```
The origin of this SCT, e.g. TLS extension, OCSP response, etc.
```

<a id="sym-1857113"></a>

## SCT_set_source

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 268 · prototype

```
__owur int SCT_set_source(SCT * sct,sct_source_t source)
```

Комментарий исходника

```
Set the origin of this SCT, e.g. TLS extension, OCSP response, etc.
Returns 1 on success, 0 otherwise.
```

<a id="sym-1857114"></a>

## SCT_validation_status_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 273 · prototype

```
const char * SCT_validation_status_string(const SCT * sct)
```

Комментарий исходника

```
Returns a text string describing the validation status of |sct|.
```

<a id="sym-1857115"></a>

## SCT_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 281 · prototype

```
void SCT_print(const SCT * sct,BIO * out,int indent,const CTLOG_STORE * logs)
```

Комментарий исходника

```
Pretty-prints an |sct| to |out|.
It will be indented by the number of spaces specified by |indent|.
If |logs| is not NULL, it will be used to lookup the CT log that the SCT came
from, so that the log name can be printed.
```

<a id="sym-1857116"></a>

## SCT_LIST_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 290 · prototype

```
void SCT_LIST_print(const STACK_OF (SCT)* sct_list,BIO * out,int indent,const char * separator,const CTLOG_STORE * logs)
```

Комментарий исходника

```
Pretty-prints an |sct_list| to |out|.
It will be indented by the number of spaces specified by |indent|.
SCTs will be delimited by |separator|.
If |logs| is not NULL, it will be used to lookup the CT log that each SCT
came from, so that the log names can be printed.
```

<a id="sym-1857117"></a>

## SCT_get_validation_status

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 297 · prototype

```
sct_validation_status_t SCT_get_validation_status(const SCT * sct)
```

Комментарий исходника

```
Gets the last result of validating this SCT.
If it has not been validated yet, returns SCT_VALIDATION_STATUS_NOT_SET.
```

<a id="sym-1857118"></a>

## SCT_validate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 306 · prototype

```
__owur int SCT_validate(SCT * sct,const CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Validates the given SCT with the provided context.
Sets the "validation_status" field of the SCT.
Returns 1 if the SCT is valid and the signature verifies.
Returns 0 if the SCT is invalid or could not be verified.
Returns -1 if an error occurs.
```

<a id="sym-1857119"></a>

## SCT_LIST_validate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 315 · prototype

```
__owur int SCT_LIST_validate(const STACK_OF (SCT)* scts,CT_POLICY_EVAL_CTX * ctx)
```

Комментарий исходника

```
Validates the given list of SCTs with the provided context.
Sets the "validation_status" field of each SCT.
Returns 1 if there are no invalid SCTs and all signatures verify.
Returns 0 if at least one SCT is invalid or could not be verified.
Returns a negative integer if an error occurs.
```

<a id="sym-1857120"></a>

## i2o_SCT_LIST

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 335 · prototype

```
__owur int i2o_SCT_LIST(const STACK_OF (SCT)* a,unsigned char ** pp)
```

Комментарий исходника

```
Serialize (to TLS format) a stack of SCTs and return the length.
"a" must not be NULL.
If "pp" is NULL, just return the length of what would have been serialized.
If "pp" is not NULL and "*pp" is null, function will allocate a new pointer
for data that caller is responsible for freeing (only if function returns
successfully).
If "pp" is NULL and "*pp" is not NULL, caller is responsible for ensuring
that "*pp" is large enough to accept all of the serialized data.
Returns < 0 on error, >= 0 indicating bytes written (or would have been)
on success.
```

<a id="sym-1857121"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 347 · prototype

```
STACK_OF(SCT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

Комментарий исходника

```
Convert TLS format SCT list to a stack of SCTs.
If "a" or "*a" is NULL, a new stack will be created that the caller is
responsible for freeing (by calling SCT_LIST_free).
"**pp" and "*pp" must not be NULL.
Upon success, "*pp" will point to after the last bytes read, and a stack
will be returned.
Upon failure, a NULL pointer will be returned, and the position of "*pp" is
not defined.
```

<a id="sym-1857122"></a>

## i2d_SCT_LIST

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 362 · prototype

```
__owur int i2d_SCT_LIST(const STACK_OF (SCT)* a,unsigned char ** pp)
```

Комментарий исходника

```
Serialize (to DER format) a stack of SCTs and return the length.
"a" must not be NULL.
If "pp" is NULL, just returns the length of what would have been serialized.
If "pp" is not NULL and "*pp" is null, function will allocate a new pointer
for data that caller is responsible for freeing (only if function returns
successfully).
If "pp" is NULL and "*pp" is not NULL, caller is responsible for ensuring
that "*pp" is large enough to accept all of the serialized data.
Returns < 0 on error, >= 0 indicating bytes written (or would have been)
on success.
```

<a id="sym-1857123"></a>

## STACK_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 374 · prototype

```
STACK_OF(SCT)
```

[Одноимённые определения макроса](macros.md#macro-1830)

Комментарий исходника

```
Parses an SCT list in DER format and returns it.
If "a" or "*a" is NULL, a new stack will be created that the caller is
responsible for freeing (by calling SCT_LIST_free).
"**pp" and "*pp" must not be NULL.
Upon success, "*pp" will point to after the last bytes read, and a stack
will be returned.
Upon failure, a NULL pointer will be returned, and the position of "*pp" is
not defined.
```

<a id="sym-1857124"></a>

## i2o_SCT

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 386 · prototype

```
__owur int i2o_SCT(const SCT * sct,unsigned char ** out)
```

Комментарий исходника

```
Serialize (to TLS format) an |sct| and write it to |out|.
If |out| is null, no SCT will be output but the length will still be returned.
If |out| points to a null pointer, a string will be allocated to hold the
TLS-format SCT. It is the responsibility of the caller to free it.
If |out| points to an allocated string, the TLS-format SCT will be written
to it.
The length of the SCT in TLS format will be returned.
```

<a id="sym-1857125"></a>

## o2i_SCT

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 399 · prototype

```
SCT * o2i_SCT(SCT ** psct,const unsigned char ** in,size_t len)
```

Комментарий исходника

```
Parses an SCT in TLS format and returns it.
If |psct| is not null, it will end up pointing to the parsed SCT. If it
already points to a non-null pointer, the pointer will be free'd.
|in| should be a pointer to a string containing the TLS-format SCT.
|in| will be advanced to the end of the SCT if parsing succeeds.
|len| should be the length of the SCT in |in|.
Returns NULL if an error occurs.
If the SCT is an unsupported version, only the SCT's 'sct' and 'sct_len'
fields will be populated (with |in| and |len| respectively).
```

<a id="sym-1857126"></a>

## CTLOG_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 411 · prototype

```
CTLOG * CTLOG_new(EVP_PKEY * public_key,const char * name)
```

Комментарий исходника

```
Creates a new CT log instance with the given |public_key| and |name|.
Takes ownership of |public_key| but copies |name|.
Returns NULL if malloc fails or if |public_key| cannot be converted to DER.
Should be deleted by the caller using CTLOG_free when no longer needed.
```

<a id="sym-1857127"></a>

## CTLOG_new_from_base64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 419 · prototype

```
int CTLOG_new_from_base64(CTLOG ** ct_log,const char * pkey_base64,const char * name)
```

Комментарий исходника

```
Creates a new CTLOG instance with the base64-encoded SubjectPublicKeyInfo DER
in |pkey_base64|. The |name| is a string to help users identify this log.
Returns 1 on success, 0 on failure.
Should be deleted by the caller using CTLOG_free when no longer needed.
```

<a id="sym-1857128"></a>

## CTLOG_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 425 · prototype

```
void CTLOG_free(CTLOG * log)
```

Комментарий исходника

```
Deletes a CT log instance and its fields.
```

<a id="sym-1857129"></a>

## CTLOG_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 428 · prototype

```
const char * CTLOG_get0_name(const CTLOG * log)
```

Комментарий исходника

```
Gets the name of the CT log
```

<a id="sym-1857130"></a>

## CTLOG_get0_log_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 430 · prototype

```
void CTLOG_get0_log_id(const CTLOG * log,const uint8_t ** log_id,size_t * log_id_len)
```

Комментарий исходника

```
Gets the ID of the CT log
```

<a id="sym-1857131"></a>

## CTLOG_get0_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 433 · prototype

```
EVP_PKEY * CTLOG_get0_public_key(const CTLOG * log)
```

Комментарий исходника

```
Gets the public key of the CT log
```

<a id="sym-1857132"></a>

## CTLOG_STORE_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 443 · prototype

```
CTLOG_STORE * CTLOG_STORE_new(void)
```

Комментарий исходника

```
Creates a new CT log store.
Should be deleted by the caller using CTLOG_STORE_free when no longer needed.
```

<a id="sym-1857133"></a>

## CTLOG_STORE_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 448 · prototype

```
void CTLOG_STORE_free(CTLOG_STORE * store)
```

Комментарий исходника

```
Deletes a CT log store and all of the CT log instances held within.
```

<a id="sym-1857134"></a>

## CTLOG_STORE_get0_log_by_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 454 · prototype

```
const CTLOG * CTLOG_STORE_get0_log_by_id(const CTLOG_STORE * store,const uint8_t * log_id,size_t log_id_len)
```

Комментарий исходника

```
Finds a CT log in the store based on its log ID.
Returns the CT log, or NULL if no match is found.
```

<a id="sym-1857135"></a>

## CTLOG_STORE_load_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 462 · prototype

```
__owur int CTLOG_STORE_load_file(CTLOG_STORE * store,const char * file)
```

Комментарий исходника

```
Loads a CT log list into a |store| from a |file|.
Returns 1 if loading is successful, or 0 otherwise.
```

<a id="sym-1857136"></a>

## CTLOG_STORE_load_default_file

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ct.h, строка 468 · prototype

```
__owur int CTLOG_STORE_load_default_file(CTLOG_STORE * store)
```

Комментарий исходника

```
Loads the default CT log list into a |store|.
Returns 1 if loading is successful, or 0 otherwise.
```

<a id="sym-1857137"></a>

## ERR_load_CT_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/cterr.h, строка 25 · prototype

```
int ERR_load_CT_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857138"></a>

## OPENSSL_DECLARE_GLOBAL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 66 · prototype

```
OPENSSL_DECLARE_GLOBAL(int,DES_check_key)
```

[Одноимённые определения макроса](macros.md#macro-1609)

<a id="sym-1857139"></a>

## DES_options

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 69 · prototype

```
const char * DES_options(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857140"></a>

## DES_ecb3_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 70 · prototype

```
void DES_ecb3_encrypt(const_DES_cblock * input,DES_cblock * output,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857141"></a>

## DES_cbc_cksum

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 73 · prototype

```
DES_LONG DES_cbc_cksum(const unsigned char * input,DES_cblock * output,long length,DES_key_schedule * schedule,const_DES_cblock * ivec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857142"></a>

## DES_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 77 · prototype

```
void DES_cbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * schedule,DES_cblock * ivec,int enc)
```

Комментарий исходника

```
DES_cbc_encrypt does not update the IV!  Use DES_ncbc_encrypt instead.
```

<a id="sym-1857143"></a>

## DES_ncbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 80 · prototype

```
void DES_ncbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * schedule,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857144"></a>

## DES_xcbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 83 · prototype

```
void DES_xcbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * schedule,DES_cblock * ivec,const_DES_cblock * inw,const_DES_cblock * outw,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857145"></a>

## DES_cfb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 87 · prototype

```
void DES_cfb_encrypt(const unsigned char * in,unsigned char * out,int numbits,long length,DES_key_schedule * schedule,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857146"></a>

## DES_ecb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 90 · prototype

```
void DES_ecb_encrypt(const_DES_cblock * input,DES_cblock * output,DES_key_schedule * ks,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857147"></a>

## DES_encrypt1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 103 · prototype

```
void DES_encrypt1(DES_LONG * data,DES_key_schedule * ks,int enc)
```

Комментарий исходника

```
This is the DES encryption function that gets called by just about every
other DES routine in the library.  You should not use this function except
to implement 'modes' of DES.  I say this because the functions that call
this routine do the conversion from 'char *' to long, and this needs to be
done to make sure 'non-aligned' memory access do not occur.  The
characters are loaded 'little endian'. Data is a pointer to 2 unsigned
long's and ks is the DES_key_schedule to use.  enc, is non zero specifies
encryption, zero if decryption.
```

<a id="sym-1857148"></a>

## DES_encrypt2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 113 · prototype

```
void DES_encrypt2(DES_LONG * data,DES_key_schedule * ks,int enc)
```

Комментарий исходника

```
This functions is the same as DES_encrypt1() except that the DES initial
permutation (IP) and final permutation (FP) have been left out.  As for
DES_encrypt1(), you should not use this function. It is used by the
routines in the library that implement triple DES. IP() DES_encrypt2()
DES_encrypt2() DES_encrypt2() FP() is the same as DES_encrypt1()
DES_encrypt1() DES_encrypt1() except faster :-).
```

<a id="sym-1857149"></a>

## DES_encrypt3

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 115 · prototype

```
void DES_encrypt3(DES_LONG * data,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857150"></a>

## DES_decrypt3

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 117 · prototype

```
void DES_decrypt3(DES_LONG * data,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857151"></a>

## DES_ede3_cbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 119 · prototype

```
void DES_ede3_cbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857152"></a>

## DES_ede3_cfb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 123 · prototype

```
void DES_ede3_cfb64_encrypt(const unsigned char * in,unsigned char * out,long length,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,DES_cblock * ivec,int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857153"></a>

## DES_ede3_cfb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 127 · prototype

```
void DES_ede3_cfb_encrypt(const unsigned char * in,unsigned char * out,int numbits,long length,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857154"></a>

## DES_ede3_ofb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 131 · prototype

```
void DES_ede3_ofb64_encrypt(const unsigned char * in,unsigned char * out,long length,DES_key_schedule * ks1,DES_key_schedule * ks2,DES_key_schedule * ks3,DES_cblock * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857155"></a>

## DES_fcrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 135 · prototype

```
char * DES_fcrypt(const char * buf,const char * salt,char * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857156"></a>

## DES_crypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 136 · prototype

```
char * DES_crypt(const char * buf,const char * salt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857157"></a>

## DES_ofb_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 137 · prototype

```
void DES_ofb_encrypt(const unsigned char * in,unsigned char * out,int numbits,long length,DES_key_schedule * schedule,DES_cblock * ivec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857158"></a>

## DES_pcbc_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 140 · prototype

```
void DES_pcbc_encrypt(const unsigned char * input,unsigned char * output,long length,DES_key_schedule * schedule,DES_cblock * ivec,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857159"></a>

## DES_quad_cksum

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 143 · prototype

```
DES_LONG DES_quad_cksum(const unsigned char * input,DES_cblock output[],long length,int out_count,DES_cblock * seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857160"></a>

## DES_random_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 145 · prototype

```
int DES_random_key(DES_cblock * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857161"></a>

## DES_set_odd_parity

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 146 · prototype

```
void DES_set_odd_parity(DES_cblock * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857162"></a>

## DES_check_key_parity

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 147 · prototype

```
int DES_check_key_parity(const_DES_cblock * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857163"></a>

## DES_is_weak_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 148 · prototype

```
int DES_is_weak_key(const_DES_cblock * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857164"></a>

## DES_set_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 154 · prototype

```
int DES_set_key(const_DES_cblock * key,DES_key_schedule * schedule)
```

Комментарий исходника

```
DES_set_key (= set_key = DES_key_sched = key_sched) calls
DES_set_key_checked if global variable DES_check_key is set,
DES_set_key_unchecked otherwise.
```

<a id="sym-1857165"></a>

## DES_key_sched

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 155 · prototype

```
int DES_key_sched(const_DES_cblock * key,DES_key_schedule * schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857166"></a>

## DES_set_key_checked

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 156 · prototype

```
int DES_set_key_checked(const_DES_cblock * key,DES_key_schedule * schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857167"></a>

## DES_set_key_unchecked

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 157 · prototype

```
void DES_set_key_unchecked(const_DES_cblock * key,DES_key_schedule * schedule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857168"></a>

## DES_string_to_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 158 · prototype

```
void DES_string_to_key(const char * str,DES_cblock * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857169"></a>

## DES_string_to_2keys

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 159 · prototype

```
void DES_string_to_2keys(const char * str,DES_cblock * key1,DES_cblock * key2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857170"></a>

## DES_cfb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 160 · prototype

```
void DES_cfb64_encrypt(const unsigned char * in,unsigned char * out,long length,DES_key_schedule * schedule,DES_cblock * ivec,int * num,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857171"></a>

## DES_ofb64_encrypt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/des.h, строка 163 · prototype

```
void DES_ofb64_encrypt(const unsigned char * in,unsigned char * out,long length,DES_key_schedule * schedule,DES_cblock * ivec,int * num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857172"></a>

## DECLARE_ASN1_ITEM

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 65 · prototype

```
DECLARE_ASN1_ITEM(DHparams)
```

[Одноимённые определения макроса](macros.md#macro-238)

<a id="sym-1857173"></a>

## DH_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 117 · prototype

```
const DH_METHOD * DH_OpenSSL(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857174"></a>

## DH_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 119 · prototype

```
void DH_set_default_method(const DH_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857175"></a>

## DH_get_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 120 · prototype

```
const DH_METHOD * DH_get_default_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857176"></a>

## DH_set_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 121 · prototype

```
int DH_set_method(DH * dh,const DH_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857177"></a>

## DH_new_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 122 · prototype

```
DH * DH_new_method(ENGINE * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857178"></a>

## DH_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 124 · prototype

```
DH * DH_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857179"></a>

## DH_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 125 · prototype

```
void DH_free(DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857180"></a>

## DH_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 126 · prototype

```
int DH_up_ref(DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857181"></a>

## DH_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 127 · prototype

```
int DH_bits(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857182"></a>

## DH_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 128 · prototype

```
int DH_size(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857183"></a>

## DH_security_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 129 · prototype

```
int DH_security_bits(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857184"></a>

## DH_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 132 · prototype

```
int DH_set_ex_data(DH * d,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857185"></a>

## DH_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 133 · prototype

```
void * DH_get_ex_data(DH * d,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857186"></a>

## DEPRECATEDIN_0_9_8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 136 · prototype

```
DEPRECATEDIN_0_9_8(DH * DH_generate_parameters (int prime_len,int generator,void (* callback)(int,int,void *),void * cb_arg))
```

[Одноимённые определения макроса](macros.md#macro-459)

Комментарий исходника

```
Deprecated version
```

<a id="sym-1857187"></a>

## DH_check_params_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 145 · prototype

```
int DH_check_params_ex(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857188"></a>

## DH_check_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 146 · prototype

```
int DH_check_ex(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857189"></a>

## DH_check_pub_key_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 147 · prototype

```
int DH_check_pub_key_ex(const DH * dh,const BIGNUM * pub_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857190"></a>

## DH_check_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 148 · prototype

```
int DH_check_params(const DH * dh,int * ret)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857191"></a>

## DH_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 149 · prototype

```
int DH_check(const DH * dh,int * codes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857192"></a>

## DH_check_pub_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 150 · prototype

```
int DH_check_pub_key(const DH * dh,const BIGNUM * pub_key,int * codes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857193"></a>

## DH_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 151 · prototype

```
int DH_generate_key(DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857194"></a>

## DH_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 152 · prototype

```
int DH_compute_key(unsigned char * key,const BIGNUM * pub_key,DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857195"></a>

## DH_compute_key_padded

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 153 · prototype

```
int DH_compute_key_padded(unsigned char * key,const BIGNUM * pub_key,DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857196"></a>

## d2i_DHparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 154 · prototype

```
DH * d2i_DHparams(DH ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857197"></a>

## i2d_DHparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 155 · prototype

```
int i2d_DHparams(const DH * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857198"></a>

## d2i_DHxparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 156 · prototype

```
DH * d2i_DHxparams(DH ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857199"></a>

## i2d_DHxparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 157 · prototype

```
int i2d_DHxparams(const DH * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857200"></a>

## DHparams_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 159 · prototype

```
int DHparams_print_fp(FILE * fp,const DH * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857201"></a>

## DHparams_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 161 · prototype

```
int DHparams_print(BIO * bp,const DH * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857202"></a>

## DH_get_1024_160

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 164 · prototype

```
DH * DH_get_1024_160(void)
```

Комментарий исходника

```
RFC 5114 parameters
```

<a id="sym-1857203"></a>

## DH_get_2048_224

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 165 · prototype

```
DH * DH_get_2048_224(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857204"></a>

## DH_get_2048_256

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 166 · prototype

```
DH * DH_get_2048_256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857205"></a>

## DH_new_by_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 169 · prototype

```
DH * DH_new_by_nid(int nid)
```

Комментарий исходника

```
Named parameters, currently RFC7919
```

<a id="sym-1857206"></a>

## DH_get_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 170 · prototype

```
int DH_get_nid(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857207"></a>

## DH_KDF_X9_42

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 174 · prototype

```
int DH_KDF_X9_42(unsigned char * out,size_t outlen,const unsigned char * Z,size_t Zlen,ASN1_OBJECT * key_oid,const unsigned char * ukm,size_t ukmlen,const EVP_MD * md)
```

Комментарий исходника

```
RFC2631 KDF
```

<a id="sym-1857208"></a>

## DH_get0_pqg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 180 · prototype

```
void DH_get0_pqg(const DH * dh,const BIGNUM ** p,const BIGNUM ** q,const BIGNUM ** g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857209"></a>

## DH_set0_pqg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 182 · prototype

```
int DH_set0_pqg(DH * dh,BIGNUM * p,BIGNUM * q,BIGNUM * g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857210"></a>

## DH_get0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 183 · prototype

```
void DH_get0_key(const DH * dh,const BIGNUM ** pub_key,const BIGNUM ** priv_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857211"></a>

## DH_set0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 185 · prototype

```
int DH_set0_key(DH * dh,BIGNUM * pub_key,BIGNUM * priv_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857212"></a>

## DH_get0_p

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 186 · prototype

```
const BIGNUM * DH_get0_p(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857213"></a>

## DH_get0_q

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 187 · prototype

```
const BIGNUM * DH_get0_q(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857214"></a>

## DH_get0_g

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 188 · prototype

```
const BIGNUM * DH_get0_g(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857215"></a>

## DH_get0_priv_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 189 · prototype

```
const BIGNUM * DH_get0_priv_key(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857216"></a>

## DH_get0_pub_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 190 · prototype

```
const BIGNUM * DH_get0_pub_key(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857217"></a>

## DH_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 191 · prototype

```
void DH_clear_flags(DH * dh,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857218"></a>

## DH_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 192 · prototype

```
int DH_test_flags(const DH * dh,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857219"></a>

## DH_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 193 · prototype

```
void DH_set_flags(DH * dh,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857220"></a>

## DH_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 194 · prototype

```
ENGINE * DH_get0_engine(DH * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857221"></a>

## DH_get_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 195 · prototype

```
long DH_get_length(const DH * dh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857222"></a>

## DH_set_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 196 · prototype

```
int DH_set_length(DH * dh,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857223"></a>

## DH_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 198 · prototype

```
DH_METHOD * DH_meth_new(const char * name,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857224"></a>

## DH_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 199 · prototype

```
void DH_meth_free(DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857225"></a>

## DH_meth_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 200 · prototype

```
DH_METHOD * DH_meth_dup(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857226"></a>

## DH_meth_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 201 · prototype

```
const char * DH_meth_get0_name(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857227"></a>

## DH_meth_set1_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 202 · prototype

```
int DH_meth_set1_name(DH_METHOD * dhm,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857228"></a>

## DH_meth_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 203 · prototype

```
int DH_meth_get_flags(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857229"></a>

## DH_meth_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 204 · prototype

```
int DH_meth_set_flags(DH_METHOD * dhm,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857230"></a>

## DH_meth_get0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 205 · prototype

```
void * DH_meth_get0_app_data(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857231"></a>

## DH_meth_set0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 206 · prototype

```
int DH_meth_set0_app_data(DH_METHOD * dhm,void * app_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857232"></a>

## DH_meth_get_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 207 · prototype

```
int (*)(DH *) DH_meth_get_generate_key(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857233"></a>

## DH_meth_set_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 208 · prototype

```
int DH_meth_set_generate_key(DH_METHOD * dhm,int (* generate_key)(DH *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857234"></a>

## DH_meth_get_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 209 · prototype

```
int (*)(unsigned char * key,const BIGNUM * pub_key,DH * dh) DH_meth_get_compute_key(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857235"></a>

## DH_meth_set_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 211 · prototype

```
int DH_meth_set_compute_key(DH_METHOD * dhm,int (* compute_key)(unsigned char * key,const BIGNUM * pub_key,DH * dh))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857236"></a>

## DH_meth_get_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 213 · prototype

```
int (*)(const DH *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *) DH_meth_get_bn_mod_exp(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857237"></a>

## DH_meth_set_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 216 · prototype

```
int DH_meth_set_bn_mod_exp(DH_METHOD * dhm,int (* bn_mod_exp)(const DH *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857238"></a>

## DH_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 219 · prototype

```
int (*)(DH *) DH_meth_get_init(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857239"></a>

## DH_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 220 · prototype

```
int DH_meth_set_init(DH_METHOD * dhm,int (* init)(DH *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857240"></a>

## DH_meth_get_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 221 · prototype

```
int (*)(DH *) DH_meth_get_finish(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857241"></a>

## DH_meth_set_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 222 · prototype

```
int DH_meth_set_finish(DH_METHOD * dhm,int (* finish)(DH *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857242"></a>

## DH_meth_get_generate_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 223 · prototype

```
int (*)(DH *,int,int,BN_GENCB *) DH_meth_get_generate_params(const DH_METHOD * dhm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857243"></a>

## DH_meth_set_generate_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dh.h, строка 225 · prototype

```
int DH_meth_set_generate_params(DH_METHOD * dhm,int (* generate_params)(DH *,int,int,BN_GENCB *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857244"></a>

## ERR_load_DH_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dherr.h, строка 25 · prototype

```
int ERR_load_DH_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857245"></a>

## DSAparams_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 74 · prototype

```
DSA * DSAparams_dup(DSA * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857246"></a>

## DSA_SIG_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 75 · prototype

```
DSA_SIG * DSA_SIG_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857247"></a>

## DSA_SIG_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 76 · prototype

```
void DSA_SIG_free(DSA_SIG * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857248"></a>

## i2d_DSA_SIG

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 77 · prototype

```
int i2d_DSA_SIG(const DSA_SIG * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857249"></a>

## d2i_DSA_SIG

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 78 · prototype

```
DSA_SIG * d2i_DSA_SIG(DSA_SIG ** v,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857250"></a>

## DSA_SIG_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 79 · prototype

```
void DSA_SIG_get0(const DSA_SIG * sig,const BIGNUM ** pr,const BIGNUM ** ps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857251"></a>

## DSA_SIG_set0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 80 · prototype

```
int DSA_SIG_set0(DSA_SIG * sig,BIGNUM * r,BIGNUM * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857252"></a>

## DSA_do_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 82 · prototype

```
DSA_SIG * DSA_do_sign(const unsigned char * dgst,int dlen,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857253"></a>

## DSA_do_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 83 · prototype

```
int DSA_do_verify(const unsigned char * dgst,int dgst_len,DSA_SIG * sig,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857254"></a>

## DSA_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 86 · prototype

```
const DSA_METHOD * DSA_OpenSSL(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857255"></a>

## DSA_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 88 · prototype

```
void DSA_set_default_method(const DSA_METHOD *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857256"></a>

## DSA_get_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 89 · prototype

```
const DSA_METHOD * DSA_get_default_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857257"></a>

## DSA_set_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 90 · prototype

```
int DSA_set_method(DSA * dsa,const DSA_METHOD *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857258"></a>

## DSA_get_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 91 · prototype

```
const DSA_METHOD * DSA_get_method(DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857259"></a>

## DSA_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 93 · prototype

```
DSA * DSA_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857260"></a>

## DSA_new_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 94 · prototype

```
DSA * DSA_new_method(ENGINE * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857261"></a>

## DSA_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 95 · prototype

```
void DSA_free(DSA * r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857262"></a>

## DSA_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 97 · prototype

```
int DSA_up_ref(DSA * r)
```

Комментарий исходника

```
"up" the DSA object's reference count
```

<a id="sym-1857263"></a>

## DSA_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 98 · prototype

```
int DSA_size(const DSA *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857264"></a>

## DSA_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 99 · prototype

```
int DSA_bits(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857265"></a>

## DSA_security_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 100 · prototype

```
int DSA_security_bits(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857266"></a>

## DEPRECATEDIN_1_2_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 102 · prototype

```
DEPRECATEDIN_1_2_0(int DSA_sign_setup (DSA * dsa,BN_CTX * ctx_in,BIGNUM ** kinvp,BIGNUM ** rp))
```

[Одноимённые определения макроса](macros.md#macro-462)

Комментарий исходника

```
next 4 return -1 on error
```

<a id="sym-1857267"></a>

## DSA_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 105 · prototype

```
int DSA_verify(int type,const unsigned char * dgst,int dgst_len,const unsigned char * sigbuf,int siglen,DSA * dsa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857268"></a>

## DSA_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 109 · prototype

```
int DSA_set_ex_data(DSA * d,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857269"></a>

## DSA_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 110 · prototype

```
void * DSA_get_ex_data(DSA * d,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857270"></a>

## d2i_DSAPublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 112 · prototype

```
DSA * d2i_DSAPublicKey(DSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857271"></a>

## d2i_DSAPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 113 · prototype

```
DSA * d2i_DSAPrivateKey(DSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857272"></a>

## d2i_DSAparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 114 · prototype

```
DSA * d2i_DSAparams(DSA ** a,const unsigned char ** pp,long length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857273"></a>

## DEPRECATEDIN_0_9_8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 117 · prototype

```
DEPRECATEDIN_0_9_8(DSA * DSA_generate_parameters (int bits,unsigned char * seed,int seed_len,int * counter_ret,unsigned long * h_ret,void (* callback)(int,int,void *),void * cb_arg))
```

[Одноимённые определения макроса](macros.md#macro-459)

Комментарий исходника

```
Deprecated version
```

<a id="sym-1857274"></a>

## DSA_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 132 · prototype

```
int DSA_generate_key(DSA * a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857275"></a>

## i2d_DSAPublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 133 · prototype

```
int i2d_DSAPublicKey(const DSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857276"></a>

## i2d_DSAPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 134 · prototype

```
int i2d_DSAPrivateKey(const DSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857277"></a>

## i2d_DSAparams

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 135 · prototype

```
int i2d_DSAparams(const DSA * a,unsigned char ** pp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857278"></a>

## DSAparams_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 137 · prototype

```
int DSAparams_print(BIO * bp,const DSA * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857279"></a>

## DSA_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 138 · prototype

```
int DSA_print(BIO * bp,const DSA * x,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857280"></a>

## DSAparams_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 140 · prototype

```
int DSAparams_print_fp(FILE * fp,const DSA * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857281"></a>

## DSA_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 141 · prototype

```
int DSA_print_fp(FILE * bp,const DSA * x,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857282"></a>

## DSA_dup_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 159 · prototype

```
DH * DSA_dup_DH(const DSA * r)
```

Комментарий исходника

```
Convert DSA structure (key or just parameters) into DH structure (be
careful to avoid small subgroup attacks when using this!)
```

<a id="sym-1857283"></a>

## DSA_get0_pqg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 176 · prototype

```
void DSA_get0_pqg(const DSA * d,const BIGNUM ** p,const BIGNUM ** q,const BIGNUM ** g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857284"></a>

## DSA_set0_pqg

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 178 · prototype

```
int DSA_set0_pqg(DSA * d,BIGNUM * p,BIGNUM * q,BIGNUM * g)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857285"></a>

## DSA_get0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 179 · prototype

```
void DSA_get0_key(const DSA * d,const BIGNUM ** pub_key,const BIGNUM ** priv_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857286"></a>

## DSA_set0_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 181 · prototype

```
int DSA_set0_key(DSA * d,BIGNUM * pub_key,BIGNUM * priv_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857287"></a>

## DSA_get0_p

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 182 · prototype

```
const BIGNUM * DSA_get0_p(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857288"></a>

## DSA_get0_q

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 183 · prototype

```
const BIGNUM * DSA_get0_q(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857289"></a>

## DSA_get0_g

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 184 · prototype

```
const BIGNUM * DSA_get0_g(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857290"></a>

## DSA_get0_pub_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 185 · prototype

```
const BIGNUM * DSA_get0_pub_key(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857291"></a>

## DSA_get0_priv_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 186 · prototype

```
const BIGNUM * DSA_get0_priv_key(const DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857292"></a>

## DSA_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 187 · prototype

```
void DSA_clear_flags(DSA * d,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857293"></a>

## DSA_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 188 · prototype

```
int DSA_test_flags(const DSA * d,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857294"></a>

## DSA_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 189 · prototype

```
void DSA_set_flags(DSA * d,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857295"></a>

## DSA_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 190 · prototype

```
ENGINE * DSA_get0_engine(DSA * d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857296"></a>

## DSA_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 192 · prototype

```
DSA_METHOD * DSA_meth_new(const char * name,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857297"></a>

## DSA_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 193 · prototype

```
void DSA_meth_free(DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857298"></a>

## DSA_meth_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 194 · prototype

```
DSA_METHOD * DSA_meth_dup(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857299"></a>

## DSA_meth_get0_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 195 · prototype

```
const char * DSA_meth_get0_name(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857300"></a>

## DSA_meth_set1_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 196 · prototype

```
int DSA_meth_set1_name(DSA_METHOD * dsam,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857301"></a>

## DSA_meth_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 197 · prototype

```
int DSA_meth_get_flags(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857302"></a>

## DSA_meth_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 198 · prototype

```
int DSA_meth_set_flags(DSA_METHOD * dsam,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857303"></a>

## DSA_meth_get0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 199 · prototype

```
void * DSA_meth_get0_app_data(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857304"></a>

## DSA_meth_set0_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 200 · prototype

```
int DSA_meth_set0_app_data(DSA_METHOD * dsam,void * app_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857305"></a>

## DSA_meth_get_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 201 · prototype

```
DSA_SIG * (*)(const unsigned char *,int,DSA *) DSA_meth_get_sign(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857306"></a>

## DSA_meth_set_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 203 · prototype

```
int DSA_meth_set_sign(DSA_METHOD * dsam,DSA_SIG * (* sign)(const unsigned char *,int,DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857307"></a>

## DSA_meth_get_sign_setup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 205 · prototype

```
int (*)(DSA *,BN_CTX *,BIGNUM **,BIGNUM **) DSA_meth_get_sign_setup(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857308"></a>

## DSA_meth_set_sign_setup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 207 · prototype

```
int DSA_meth_set_sign_setup(DSA_METHOD * dsam,int (* sign_setup)(DSA *,BN_CTX *,BIGNUM **,BIGNUM **))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857309"></a>

## DSA_meth_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 209 · prototype

```
int (*)(const unsigned char *,int,DSA_SIG *,DSA *) DSA_meth_get_verify(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857310"></a>

## DSA_meth_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 211 · prototype

```
int DSA_meth_set_verify(DSA_METHOD * dsam,int (* verify)(const unsigned char *,int,DSA_SIG *,DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857311"></a>

## DSA_meth_get_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 213 · prototype

```
int (*)(DSA *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *) DSA_meth_get_mod_exp(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857312"></a>

## DSA_meth_set_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 216 · prototype

```
int DSA_meth_set_mod_exp(DSA_METHOD * dsam,int (* mod_exp)(DSA *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857313"></a>

## DSA_meth_get_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 220 · prototype

```
int (*)(DSA *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *) DSA_meth_get_bn_mod_exp(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857314"></a>

## DSA_meth_set_bn_mod_exp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 223 · prototype

```
int DSA_meth_set_bn_mod_exp(DSA_METHOD * dsam,int (* bn_mod_exp)(DSA *,BIGNUM *,const BIGNUM *,const BIGNUM *,const BIGNUM *,BN_CTX *,BN_MONT_CTX *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857315"></a>

## DSA_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 226 · prototype

```
int (*)(DSA *) DSA_meth_get_init(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857316"></a>

## DSA_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 227 · prototype

```
int DSA_meth_set_init(DSA_METHOD * dsam,int (* init)(DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857317"></a>

## DSA_meth_get_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 228 · prototype

```
int (*)(DSA *) DSA_meth_get_finish(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857318"></a>

## DSA_meth_set_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 229 · prototype

```
int DSA_meth_set_finish(DSA_METHOD * dsam,int (* finish)(DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857319"></a>

## DSA_meth_get_paramgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 230 · prototype

```
int (*)(DSA *,int,const unsigned char *,int,int *,unsigned long *,BN_GENCB *) DSA_meth_get_paramgen(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857320"></a>

## DSA_meth_set_paramgen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 233 · prototype

```
int DSA_meth_set_paramgen(DSA_METHOD * dsam,int (* paramgen)(DSA *,int,const unsigned char *,int,int *,unsigned long *,BN_GENCB *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857321"></a>

## DSA_meth_get_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 236 · prototype

```
int (*)(DSA *) DSA_meth_get_keygen(const DSA_METHOD * dsam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857322"></a>

## DSA_meth_set_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsa.h, строка 237 · prototype

```
int DSA_meth_set_keygen(DSA_METHOD * dsam,int (* keygen)(DSA *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857323"></a>

## ERR_load_DSA_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/dsaerr.h, строка 25 · prototype

```
int ERR_load_DSA_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857324"></a>

## ebcdic2ascii

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ebcdic.h, строка 27 · prototype

```
void * ebcdic2ascii(void * dest,const void * srce,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857325"></a>

## ascii2ebcdic

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ebcdic.h, строка 28 · prototype

```
void * ascii2ebcdic(void * dest,const void * srce,size_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857326"></a>

## EC_GFp_simple_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 58 · prototype

```
const EC_METHOD * EC_GFp_simple_method(void)
```

Комментарий исходника

```
Returns the basic GFp ec methods which provides the basis for the
 optimized methods.
 \return  EC_METHOD object
```

<a id="sym-1857327"></a>

## EC_GFp_mont_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 63 · prototype

```
const EC_METHOD * EC_GFp_mont_method(void)
```

Комментарий исходника

```
Returns GFp methods using montgomery multiplication.
 \return  EC_METHOD object
```

<a id="sym-1857328"></a>

## EC_GFp_nist_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 68 · prototype

```
const EC_METHOD * EC_GFp_nist_method(void)
```

Комментарий исходника

```
Returns GFp methods using optimized methods for NIST recommended curves
 \return  EC_METHOD object
```

<a id="sym-1857329"></a>

## EC_GFp_nistp224_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 74 · prototype

```
const EC_METHOD * EC_GFp_nistp224_method(void)
```

Комментарий исходника

```
Returns 64-bit optimized methods for nistp224
 \return  EC_METHOD object
```

<a id="sym-1857330"></a>

## EC_GFp_nistp256_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 79 · prototype

```
const EC_METHOD * EC_GFp_nistp256_method(void)
```

Комментарий исходника

```
Returns 64-bit optimized methods for nistp256
 \return  EC_METHOD object
```

<a id="sym-1857331"></a>

## EC_GFp_nistp521_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 84 · prototype

```
const EC_METHOD * EC_GFp_nistp521_method(void)
```

Комментарий исходника

```
Returns 64-bit optimized methods for nistp521
 \return  EC_METHOD object
```

<a id="sym-1857332"></a>

## EC_GF2m_simple_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 95 · prototype

```
const EC_METHOD * EC_GF2m_simple_method(void)
```

Комментарий исходника

```
Returns the basic GF2m ec method
 \return  EC_METHOD object
```

<a id="sym-1857333"></a>

## EC_GROUP_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 107 · prototype

```
EC_GROUP * EC_GROUP_new(const EC_METHOD * meth)
```

Комментарий исходника

```
Creates a new EC_GROUP object
 \param   meth  EC_METHOD to use
 \return  newly created EC_GROUP object or NULL in case of an error.
```

<a id="sym-1857334"></a>

## EC_GROUP_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 112 · prototype

```
void EC_GROUP_free(EC_GROUP * group)
```

Комментарий исходника

```
Frees a EC_GROUP object
 \param  group  EC_GROUP object to be freed.
```

<a id="sym-1857335"></a>

## EC_GROUP_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 117 · prototype

```
void EC_GROUP_clear_free(EC_GROUP * group)
```

Комментарий исходника

```
Clears and frees a EC_GROUP object
 \param  group  EC_GROUP object to be cleared and freed.
```

<a id="sym-1857336"></a>

## EC_GROUP_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 124 · prototype

```
int EC_GROUP_copy(EC_GROUP * dst,const EC_GROUP * src)
```

Комментарий исходника

```
Copies EC_GROUP objects. Note: both EC_GROUPs must use the same EC_METHOD.
 \param  dst  destination EC_GROUP object
 \param  src  source EC_GROUP object
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1857337"></a>

## EC_GROUP_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 131 · prototype

```
EC_GROUP * EC_GROUP_dup(const EC_GROUP * src)
```

Комментарий исходника

```
Creates a new EC_GROUP object and copies the copies the content
 form src to the newly created EC_KEY object
 \param  src  source EC_GROUP object
 \return newly created EC_GROUP object or NULL in case of an error.
```

<a id="sym-1857338"></a>

## EC_GROUP_method_of

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 137 · prototype

```
const EC_METHOD * EC_GROUP_method_of(const EC_GROUP * group)
```

Комментарий исходника

```
Returns the EC_METHOD of the EC_GROUP object.
 \param  group  EC_GROUP object
 \return EC_METHOD used in this EC_GROUP object.
```

<a id="sym-1857339"></a>

## EC_METHOD_get_field_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 143 · prototype

```
int EC_METHOD_get_field_type(const EC_METHOD * meth)
```

Комментарий исходника

```
Returns the field type of the EC_METHOD.
 \param  meth  EC_METHOD object
 \return NID of the underlying field type OID.
```

<a id="sym-1857340"></a>

## EC_GROUP_set_generator

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 153 · prototype

```
int EC_GROUP_set_generator(EC_GROUP * group,const EC_POINT * generator,const BIGNUM * order,const BIGNUM * cofactor)
```

Комментарий исходника

```
Sets the generator and its order/cofactor of a EC_GROUP object.
 \param  group      EC_GROUP object
 \param  generator  EC_POINT object with the generator.
 \param  order      the order of the group generated by the generator.
 \param  cofactor   the index of the sub-group generated by the generator
                    in the group of all points on the elliptic curve.
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857341"></a>

## EC_GROUP_get0_generator

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 160 · prototype

```
const EC_POINT * EC_GROUP_get0_generator(const EC_GROUP * group)
```

Комментарий исходника

```
Returns the generator of a EC_GROUP object.
 \param  group  EC_GROUP object
 \return the currently used generator (possibly NULL).
```

<a id="sym-1857342"></a>

## EC_GROUP_get_mont_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 166 · prototype

```
BN_MONT_CTX * EC_GROUP_get_mont_data(const EC_GROUP * group)
```

Комментарий исходника

```
Returns the montgomery data for order(Generator)
 \param  group  EC_GROUP object
 \return the currently used montgomery data (possibly NULL).
```

<a id="sym-1857343"></a>

## EC_GROUP_get_order

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 174 · prototype

```
int EC_GROUP_get_order(const EC_GROUP * group,BIGNUM * order,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the order of a EC_GROUP
 \param  group  EC_GROUP object
 \param  order  BIGNUM to which the order is copied
 \param  ctx    unused
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857344"></a>

## EC_GROUP_get0_order

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 180 · prototype

```
const BIGNUM * EC_GROUP_get0_order(const EC_GROUP * group)
```

Комментарий исходника

```
Gets the order of an EC_GROUP
 \param  group  EC_GROUP object
 \return the group order
```

<a id="sym-1857345"></a>

## EC_GROUP_order_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 186 · prototype

```
int EC_GROUP_order_bits(const EC_GROUP * group)
```

Комментарий исходника

```
Gets the number of bits of the order of an EC_GROUP
 \param  group  EC_GROUP object
 \return number of bits of group order.
```

<a id="sym-1857346"></a>

## EC_GROUP_get_cofactor

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 194 · prototype

```
int EC_GROUP_get_cofactor(const EC_GROUP * group,BIGNUM * cofactor,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the cofactor of a EC_GROUP
 \param  group     EC_GROUP object
 \param  cofactor  BIGNUM to which the cofactor is copied
 \param  ctx       unused
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857347"></a>

## EC_GROUP_get0_cofactor

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 201 · prototype

```
const BIGNUM * EC_GROUP_get0_cofactor(const EC_GROUP * group)
```

Комментарий исходника

```
Gets the cofactor of an EC_GROUP
 \param  group  EC_GROUP object
 \return the group cofactor
```

<a id="sym-1857348"></a>

## EC_GROUP_set_curve_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 207 · prototype

```
void EC_GROUP_set_curve_name(EC_GROUP * group,int nid)
```

Комментарий исходника

```
Sets the name of a EC_GROUP object
 \param  group  EC_GROUP object
 \param  nid    NID of the curve name OID
```

<a id="sym-1857349"></a>

## EC_GROUP_get_curve_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 213 · prototype

```
int EC_GROUP_get_curve_name(const EC_GROUP * group)
```

Комментарий исходника

```
Returns the curve name of a EC_GROUP object
 \param  group  EC_GROUP object
 \return NID of the curve name OID or 0 if not set.
```

<a id="sym-1857350"></a>

## EC_GROUP_set_asn1_flag

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 215 · prototype

```
void EC_GROUP_set_asn1_flag(EC_GROUP * group,int flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857351"></a>

## EC_GROUP_get_asn1_flag

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 216 · prototype

```
int EC_GROUP_get_asn1_flag(const EC_GROUP * group)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857352"></a>

## EC_GROUP_set_point_conversion_form

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 218 · prototype

```
void EC_GROUP_set_point_conversion_form(EC_GROUP * group,point_conversion_form_t form)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857353"></a>

## EC_GROUP_get_point_conversion_form

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 220 · prototype

```
point_conversion_form_t EC_GROUP_get_point_conversion_form(const EC_GROUP *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857354"></a>

## EC_GROUP_get0_seed

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 222 · prototype

```
unsigned char * EC_GROUP_get0_seed(const EC_GROUP * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857355"></a>

## EC_GROUP_get_seed_len

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 223 · prototype

```
size_t EC_GROUP_get_seed_len(const EC_GROUP *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857356"></a>

## EC_GROUP_set_seed

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 224 · prototype

```
size_t EC_GROUP_set_seed(EC_GROUP *,const unsigned char *,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857357"></a>

## EC_GROUP_set_curve

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 236 · prototype

```
int EC_GROUP_set_curve(EC_GROUP * group,const BIGNUM * p,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx)
```

Комментарий исходника

```
Sets the parameters of a ec curve defined by y^2 = x^3 + a*x + b (for GFp)
 or y^2 + x*y = x^3 + a*x^2 + b (for GF2m)
 \param  group  EC_GROUP object
 \param  p      BIGNUM with the prime number (GFp) or the polynomial
                defining the underlying field (GF2m)
 \param  a      BIGNUM with parameter a of the equation
 \param  b      BIGNUM with parameter b of the equation
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857358"></a>

## EC_GROUP_get_curve

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 249 · prototype

```
int EC_GROUP_get_curve(const EC_GROUP * group,BIGNUM * p,BIGNUM * a,BIGNUM * b,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the parameters of the ec curve defined by y^2 = x^3 + a*x + b (for GFp)
 or y^2 + x*y = x^3 + a*x^2 + b (for GF2m)
 \param  group  EC_GROUP object
 \param  p      BIGNUM with the prime number (GFp) or the polynomial
                defining the underlying field (GF2m)
 \param  a      BIGNUM for parameter a of the equation
 \param  b      BIGNUM for parameter b of the equation
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857359"></a>

## DEPRECATEDIN_1_2_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 274 · prototype

```
int EC_GROUP_set_curve_GFp (EC_GROUP * group,const BIGNUM * p,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx) DEPRECATEDIN_1_2_0(int EC_GROUP_get_curve_GFp (const EC_GROUP * group,BIGNUM * p,BIGNUM * a,BIGNUM * b,BN_CTX * ctx))
```

[Одноимённые определения макроса](macros.md#macro-462)

Комментарий исходника

```
Gets the parameters of an ec curve. Synonym for EC_GROUP_get_curve
 \param  group  EC_GROUP object
 \param  p      BIGNUM with the prime number (GFp) or the polynomial
                defining the underlying field (GF2m)
 \param  a      BIGNUM for parameter a of the equation
 \param  b      BIGNUM for parameter b of the equation
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857360"></a>

## EC_GROUP_check

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 316 · prototype

```
int EC_GROUP_check(const EC_GROUP * group,BN_CTX * ctx)
```

Комментарий исходника

```
Checks whether the parameter in the EC_GROUP define a valid ec group
 \param  group  EC_GROUP object
 \param  ctx    BN_CTX object (optional)
 \return 1 if group is a valid ec group and 0 otherwise
```

<a id="sym-1857361"></a>

## EC_GROUP_check_discriminant

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 323 · prototype

```
int EC_GROUP_check_discriminant(const EC_GROUP * group,BN_CTX * ctx)
```

Комментарий исходника

```
Checks whether the discriminant of the elliptic curve is zero or not
 \param  group  EC_GROUP object
 \param  ctx    BN_CTX object (optional)
 \return 1 if the discriminant is not zero and 0 otherwise
```

<a id="sym-1857362"></a>

## EC_GROUP_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 331 · prototype

```
int EC_GROUP_cmp(const EC_GROUP * a,const EC_GROUP * b,BN_CTX * ctx)
```

Комментарий исходника

```
Compares two EC_GROUP objects
 \param  a    first EC_GROUP object
 \param  b    second EC_GROUP object
 \param  ctx  BN_CTX object (optional)
 \return 0 if the groups are equal, 1 if not, or -1 on error
```

<a id="sym-1857363"></a>

## EC_GROUP_new_curve_GFp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 346 · prototype

```
EC_GROUP * EC_GROUP_new_curve_GFp(const BIGNUM * p,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx)
```

Комментарий исходника

```
Creates a new EC_GROUP object with the specified parameters defined
 over GFp (defined by the equation y^2 = x^3 + a*x + b)
 \param  p    BIGNUM with the prime number
 \param  a    BIGNUM with the parameter a of the equation
 \param  b    BIGNUM with the parameter b of the equation
 \param  ctx  BN_CTX object (optional)
 \return newly created EC_GROUP object with the specified parameters
```

<a id="sym-1857364"></a>

## EC_GROUP_new_curve_GF2m

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 357 · prototype

```
EC_GROUP * EC_GROUP_new_curve_GF2m(const BIGNUM * p,const BIGNUM * a,const BIGNUM * b,BN_CTX * ctx)
```

Комментарий исходника

```
Creates a new EC_GROUP object with the specified parameters defined
 over GF2m (defined by the equation y^2 + x*y = x^3 + a*x^2 + b)
 \param  p    BIGNUM with the polynomial defining the underlying field
 \param  a    BIGNUM with the parameter a of the equation
 \param  b    BIGNUM with the parameter b of the equation
 \param  ctx  BN_CTX object (optional)
 \return newly created EC_GROUP object with the specified parameters
```

<a id="sym-1857365"></a>

## EC_GROUP_new_by_curve_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 366 · prototype

```
EC_GROUP * EC_GROUP_new_by_curve_name(int nid)
```

Комментарий исходника

```
Creates a EC_GROUP object with a curve specified by a NID
 \param  nid  NID of the OID of the curve name
 \return newly created EC_GROUP object with specified curve or NULL
         if an error occurred
```

<a id="sym-1857366"></a>

## EC_GROUP_new_from_ecparameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 373 · prototype

```
EC_GROUP * EC_GROUP_new_from_ecparameters(const ECPARAMETERS * params)
```

Комментарий исходника

```
Creates a new EC_GROUP object from an ECPARAMETERS object
 \param  params  pointer to the ECPARAMETERS object
 \return newly created EC_GROUP object with specified curve or NULL
         if an error occurred
```

<a id="sym-1857367"></a>

## EC_GROUP_get_ecparameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 381 · prototype

```
ECPARAMETERS * EC_GROUP_get_ecparameters(const EC_GROUP * group,ECPARAMETERS * params)
```

Комментарий исходника

```
Creates an ECPARAMETERS object for the given EC_GROUP object.
 \param  group   pointer to the EC_GROUP object
 \param  params  pointer to an existing ECPARAMETERS object or NULL
 \return pointer to the new ECPARAMETERS object or NULL
         if an error occurred.
```

<a id="sym-1857368"></a>

## EC_GROUP_new_from_ecpkparameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 389 · prototype

```
EC_GROUP * EC_GROUP_new_from_ecpkparameters(const ECPKPARAMETERS * params)
```

Комментарий исходника

```
Creates a new EC_GROUP object from an ECPKPARAMETERS object
 \param  params  pointer to an existing ECPKPARAMETERS object, or NULL
 \return newly created EC_GROUP object with specified curve, or NULL
         if an error occurred
```

<a id="sym-1857369"></a>

## EC_GROUP_get_ecpkparameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 397 · prototype

```
ECPKPARAMETERS * EC_GROUP_get_ecpkparameters(const EC_GROUP * group,ECPKPARAMETERS * params)
```

Комментарий исходника

```
Creates an ECPKPARAMETERS object for the given EC_GROUP object.
 \param  group   pointer to the EC_GROUP object
 \param  params  pointer to an existing ECPKPARAMETERS object or NULL
 \return pointer to the new ECPKPARAMETERS object or NULL
         if an error occurred.
```

<a id="sym-1857370"></a>

## EC_get_builtin_curves

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 415 · prototype

```
size_t EC_get_builtin_curves(EC_builtin_curve * r,size_t nitems)
```

Комментарий исходника

```
EC_builtin_curves(EC_builtin_curve *r, size_t size) returns number of all
available curves or zero if a error occurred. In case r is not zero,
nitems EC_builtin_curve structures are filled with the data of the first
nitems internal groups
```

<a id="sym-1857371"></a>

## EC_curve_nid2nist

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 417 · prototype

```
const char * EC_curve_nid2nist(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857372"></a>

## EC_curve_nist2nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 418 · prototype

```
int EC_curve_nist2nid(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857373"></a>

## EC_POINT_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 428 · prototype

```
EC_POINT * EC_POINT_new(const EC_GROUP * group)
```

Комментарий исходника

```
Creates a new EC_POINT object for the specified EC_GROUP
 \param  group  EC_GROUP the underlying EC_GROUP object
 \return newly created EC_POINT object or NULL if an error occurred
```

<a id="sym-1857374"></a>

## EC_POINT_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 433 · prototype

```
void EC_POINT_free(EC_POINT * point)
```

Комментарий исходника

```
Frees a EC_POINT object
 \param  point  EC_POINT object to be freed
```

<a id="sym-1857375"></a>

## EC_POINT_clear_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 438 · prototype

```
void EC_POINT_clear_free(EC_POINT * point)
```

Комментарий исходника

```
Clears and frees a EC_POINT object
 \param  point  EC_POINT object to be cleared and freed
```

<a id="sym-1857376"></a>

## EC_POINT_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 445 · prototype

```
int EC_POINT_copy(EC_POINT * dst,const EC_POINT * src)
```

Комментарий исходника

```
Copies EC_POINT object
 \param  dst  destination EC_POINT object
 \param  src  source EC_POINT object
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857377"></a>

## EC_POINT_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 453 · prototype

```
EC_POINT * EC_POINT_dup(const EC_POINT * src,const EC_GROUP * group)
```

Комментарий исходника

```
Creates a new EC_POINT object and copies the content of the supplied
 EC_POINT
 \param  src    source EC_POINT object
 \param  group  underlying the EC_GROUP object
 \return newly created EC_POINT object or NULL if an error occurred
```

<a id="sym-1857378"></a>

## EC_POINT_method_of

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 459 · prototype

```
const EC_METHOD * EC_POINT_method_of(const EC_POINT * point)
```

Комментарий исходника

```
Returns the EC_METHOD used in EC_POINT object
 \param  point  EC_POINT object
 \return the EC_METHOD used
```

<a id="sym-1857379"></a>

## EC_POINT_set_to_infinity

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 466 · prototype

```
int EC_POINT_set_to_infinity(const EC_GROUP * group,EC_POINT * point)
```

Комментарий исходника

```
Sets a point to infinity (neutral element)
 \param  group  underlying EC_GROUP object
 \param  point  EC_POINT to set to infinity
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857380"></a>

## EC_POINT_set_Jprojective_coordinates_GFp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 477 · prototype

```
int EC_POINT_set_Jprojective_coordinates_GFp(const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,const BIGNUM * y,const BIGNUM * z,BN_CTX * ctx)
```

Комментарий исходника

```
Sets the jacobian projective coordinates of a EC_POINT over GFp
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM with the x-coordinate
 \param  y      BIGNUM with the y-coordinate
 \param  z      BIGNUM with the z-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857381"></a>

## EC_POINT_get_Jprojective_coordinates_GFp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 491 · prototype

```
int EC_POINT_get_Jprojective_coordinates_GFp(const EC_GROUP * group,const EC_POINT * p,BIGNUM * x,BIGNUM * y,BIGNUM * z,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the jacobian projective coordinates of a EC_POINT over GFp
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM for the x-coordinate
 \param  y      BIGNUM for the y-coordinate
 \param  z      BIGNUM for the z-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857382"></a>

## EC_POINT_set_affine_coordinates

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 504 · prototype

```
int EC_POINT_set_affine_coordinates(const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,const BIGNUM * y,BN_CTX * ctx)
```

Комментарий исходника

```
Sets the affine coordinates of an EC_POINT
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM with the x-coordinate
 \param  y      BIGNUM with the y-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857383"></a>

## EC_POINT_get_affine_coordinates

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 516 · prototype

```
int EC_POINT_get_affine_coordinates(const EC_GROUP * group,const EC_POINT * p,BIGNUM * x,BIGNUM * y,BN_CTX * ctx)
```

Комментарий исходника

```
Gets the affine coordinates of an EC_POINT.
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM for the x-coordinate
 \param  y      BIGNUM for the y-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857384"></a>

## DEPRECATEDIN_1_2_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 543 · prototype

```
int EC_POINT_set_affine_coordinates_GFp (const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,const BIGNUM * y,BN_CTX * ctx) DEPRECATEDIN_1_2_0(int EC_POINT_get_affine_coordinates_GFp (const EC_GROUP * group,const EC_POINT * p,BIGNUM * x,BIGNUM * y,BN_CTX * ctx))
```

[Одноимённые определения макроса](macros.md#macro-462)

Комментарий исходника

```
Gets the affine coordinates of an EC_POINT. A synonym of
 EC_POINT_get_affine_coordinates
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM for the x-coordinate
 \param  y      BIGNUM for the y-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857385"></a>

## DEPRECATEDIN_1_2_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 585 · prototype

```
int EC_POINT_set_compressed_coordinates_GFp (const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,int y_bit,BN_CTX * ctx) DEPRECATEDIN_1_2_0(int EC_POINT_set_affine_coordinates_GF2m (const EC_GROUP * group,EC_POINT * p,const BIGNUM * x,const BIGNUM * y,BN_CTX * ctx))
```

[Одноимённые определения макроса](macros.md#macro-462)

Комментарий исходника

```
Sets the affine coordinates of an EC_POINT. A synonym of
 EC_POINT_set_affine_coordinates
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  x      BIGNUM with the x-coordinate
 \param  y      BIGNUM with the y-coordinate
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857386"></a>

## EC_POINT_oct2point

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 643 · prototype

```
int EC_POINT_oct2point(const EC_GROUP * group,EC_POINT * p,const unsigned char * buf,size_t len,BN_CTX * ctx)
```

Комментарий исходника

```
Decodes a EC_POINT from a octet string
 \param  group  underlying EC_GROUP object
 \param  p      EC_POINT object
 \param  buf    memory buffer with the encoded ec point
 \param  len    length of the encoded ec point
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857387"></a>

## EC_POINT_point2buf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 654 · prototype

```
size_t EC_POINT_point2buf(const EC_GROUP * group,const EC_POINT * point,point_conversion_form_t form,unsigned char ** pbuf,BN_CTX * ctx)
```

Комментарий исходника

```
Encodes an EC_POINT object to an allocated octet string
 \param  group  underlying EC_GROUP object
 \param  point  EC_POINT object
 \param  form   point conversion form
 \param  pbuf   returns pointer to allocated buffer
 \param  ctx    BN_CTX object (optional)
 \return the length of the encoded octet string or 0 if an error occurred
```

<a id="sym-1857388"></a>

## EC_POINT_point2bn

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 659 · prototype

```
BIGNUM * EC_POINT_point2bn(const EC_GROUP *,const EC_POINT *,point_conversion_form_t form,BIGNUM *,BN_CTX *)
```

Комментарий исходника

```
other interfaces to point2oct/oct2point:
```

<a id="sym-1857389"></a>

## EC_POINT_bn2point

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 661 · prototype

```
EC_POINT * EC_POINT_bn2point(const EC_GROUP *,const BIGNUM *,EC_POINT *,BN_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857390"></a>

## EC_POINT_point2hex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 663 · prototype

```
char * EC_POINT_point2hex(const EC_GROUP *,const EC_POINT *,point_conversion_form_t form,BN_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857391"></a>

## EC_POINT_hex2point

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 665 · prototype

```
EC_POINT * EC_POINT_hex2point(const EC_GROUP *,const char *,EC_POINT *,BN_CTX *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857392"></a>

## EC_POINT_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 680 · prototype

```
int EC_POINT_add(const EC_GROUP * group,EC_POINT * r,const EC_POINT * a,const EC_POINT * b,BN_CTX * ctx)
```

Комментарий исходника

```
Computes the sum of two EC_POINT
 \param  group  underlying EC_GROUP object
 \param  r      EC_POINT object for the result (r = a + b)
 \param  a      EC_POINT object with the first summand
 \param  b      EC_POINT object with the second summand
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857393"></a>

## EC_POINT_dbl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 690 · prototype

```
int EC_POINT_dbl(const EC_GROUP * group,EC_POINT * r,const EC_POINT * a,BN_CTX * ctx)
```

Комментарий исходника

```
Computes the double of a EC_POINT
 \param  group  underlying EC_GROUP object
 \param  r      EC_POINT object for the result (r = 2 * a)
 \param  a      EC_POINT object
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857394"></a>

## EC_POINT_invert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 699 · prototype

```
int EC_POINT_invert(const EC_GROUP * group,EC_POINT * a,BN_CTX * ctx)
```

Комментарий исходника

```
Computes the inverse of a EC_POINT
 \param  group  underlying EC_GROUP object
 \param  a      EC_POINT object to be inverted (it's used for the result as well)
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857395"></a>

## EC_POINT_is_at_infinity

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 706 · prototype

```
int EC_POINT_is_at_infinity(const EC_GROUP * group,const EC_POINT * p)
```

Комментарий исходника

```
Checks whether the point is the neutral element of the group
 \param  group  the underlying EC_GROUP object
 \param  p      EC_POINT object
 \return 1 if the point is the neutral element and 0 otherwise
```

<a id="sym-1857396"></a>

## EC_POINT_is_on_curve

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 714 · prototype

```
int EC_POINT_is_on_curve(const EC_GROUP * group,const EC_POINT * point,BN_CTX * ctx)
```

Комментарий исходника

```
Checks whether the point is on the curve
 \param  group  underlying EC_GROUP object
 \param  point  EC_POINT object to check
 \param  ctx    BN_CTX object (optional)
 \return 1 if the point is on the curve, 0 if not, or -1 on error
```

<a id="sym-1857397"></a>

## EC_POINT_cmp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 724 · prototype

```
int EC_POINT_cmp(const EC_GROUP * group,const EC_POINT * a,const EC_POINT * b,BN_CTX * ctx)
```

Комментарий исходника

```
Compares two EC_POINTs
 \param  group  underlying EC_GROUP object
 \param  a      first EC_POINT object
 \param  b      second EC_POINT object
 \param  ctx    BN_CTX object (optional)
 \return 1 if the points are not equal, 0 if they are, or -1 on error
```

<a id="sym-1857398"></a>

## EC_POINT_make_affine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 727 · prototype

```
int EC_POINT_make_affine(const EC_GROUP * group,EC_POINT * point,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857399"></a>

## EC_POINTs_make_affine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 728 · prototype

```
int EC_POINTs_make_affine(const EC_GROUP * group,size_t num,EC_POINT * points[],BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857400"></a>

## EC_POINTs_mul

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 741 · prototype

```
int EC_POINTs_mul(const EC_GROUP * group,EC_POINT * r,const BIGNUM * n,size_t num,const EC_POINT * p[],const BIGNUM * m[],BN_CTX * ctx)
```

Комментарий исходника

```
Computes r = generator * n + sum_{i=0}^{num-1} p[i] * m[i]
 \param  group  underlying EC_GROUP object
 \param  r      EC_POINT object for the result
 \param  n      BIGNUM with the multiplier for the group generator (optional)
 \param  num    number further summands
 \param  p      array of size num of EC_POINT objects
 \param  m      array of size num of BIGNUM objects
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857401"></a>

## EC_POINT_mul

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 754 · prototype

```
int EC_POINT_mul(const EC_GROUP * group,EC_POINT * r,const BIGNUM * n,const EC_POINT * q,const BIGNUM * m,BN_CTX * ctx)
```

Комментарий исходника

```
Computes r = generator * n + q * m
 \param  group  underlying EC_GROUP object
 \param  r      EC_POINT object for the result
 \param  n      BIGNUM with the multiplier for the group generator (optional)
 \param  q      EC_POINT object with the first factor of the second summand
 \param  m      BIGNUM with the second factor of the second summand
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857402"></a>

## EC_GROUP_precompute_mult

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 762 · prototype

```
int EC_GROUP_precompute_mult(EC_GROUP * group,BN_CTX * ctx)
```

Комментарий исходника

```
Stores multiples of generator for faster point multiplication
 \param  group  EC_GROUP object
 \param  ctx    BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857403"></a>

## EC_GROUP_have_precompute_mult

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 768 · prototype

```
int EC_GROUP_have_precompute_mult(const EC_GROUP * group)
```

Комментарий исходника

```
Reports whether a precomputation has been done
 \param  group  EC_GROUP object
 \return 1 if a pre-computation has been done and 0 otherwise
```

<a id="sym-1857404"></a>

## DECLARE_ASN1_ALLOC_FUNCTIONS

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 775 · prototype

```
ECPKPARAMETERS DECLARE_ASN1_ALLOC_FUNCTIONS(ECPKPARAMETERS)
```

[Одноимённые определения макроса](macros.md#macro-233)

<a id="sym-1857405"></a>

## EC_GROUP_get_trinomial_basis

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 785 · prototype

```
int EC_GROUP_get_trinomial_basis(const EC_GROUP *,unsigned int * k)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857406"></a>

## EC_GROUP_get_pentanomial_basis

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 786 · prototype

```
int EC_GROUP_get_pentanomial_basis(const EC_GROUP *,unsigned int * k1,unsigned int * k2,unsigned int * k3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857407"></a>

## d2i_ECPKParameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 793 · prototype

```
EC_GROUP * d2i_ECPKParameters(EC_GROUP **,const unsigned char ** in,long len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857408"></a>

## i2d_ECPKParameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 794 · prototype

```
int i2d_ECPKParameters(const EC_GROUP *,unsigned char ** out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857409"></a>

## ECPKParameters_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 806 · prototype

```
int ECPKParameters_print(BIO * bp,const EC_GROUP * x,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857410"></a>

## ECPKParameters_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 808 · prototype

```
int ECPKParameters_print_fp(FILE * fp,const EC_GROUP * x,int off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857411"></a>

## EC_KEY_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 827 · prototype

```
EC_KEY * EC_KEY_new(void)
```

Комментарий исходника

```
Creates a new EC_KEY object.
 \return EC_KEY object or NULL if an error occurred.
```

<a id="sym-1857412"></a>

## EC_KEY_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 829 · prototype

```
int EC_KEY_get_flags(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857413"></a>

## EC_KEY_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 831 · prototype

```
void EC_KEY_set_flags(EC_KEY * key,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857414"></a>

## EC_KEY_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 833 · prototype

```
void EC_KEY_clear_flags(EC_KEY * key,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857415"></a>

## EC_KEY_decoded_from_explicit_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 835 · prototype

```
int EC_KEY_decoded_from_explicit_params(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857416"></a>

## EC_KEY_new_by_curve_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 842 · prototype

```
EC_KEY * EC_KEY_new_by_curve_name(int nid)
```

Комментарий исходника

```
Creates a new EC_KEY object using a named curve as underlying
 EC_GROUP object.
 \param  nid  NID of the named curve.
 \return EC_KEY object or NULL if an error occurred.
```

<a id="sym-1857417"></a>

## EC_KEY_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 847 · prototype

```
void EC_KEY_free(EC_KEY * key)
```

Комментарий исходника

```
Frees a EC_KEY object.
 \param  key  EC_KEY object to be freed.
```

<a id="sym-1857418"></a>

## EC_KEY_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 854 · prototype

```
EC_KEY * EC_KEY_copy(EC_KEY * dst,const EC_KEY * src)
```

Комментарий исходника

```
Copies a EC_KEY object.
 \param  dst  destination EC_KEY object
 \param  src  src EC_KEY object
 \return dst or NULL if an error occurred.
```

<a id="sym-1857419"></a>

## EC_KEY_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 860 · prototype

```
EC_KEY * EC_KEY_dup(const EC_KEY * src)
```

Комментарий исходника

```
Creates a new EC_KEY object and copies the content from src to it.
 \param  src  the source EC_KEY object
 \return newly created EC_KEY object or NULL if an error occurred.
```

<a id="sym-1857420"></a>

## EC_KEY_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 866 · prototype

```
int EC_KEY_up_ref(EC_KEY * key)
```

Комментарий исходника

```
Increases the internal reference count of a EC_KEY object.
 \param  key  EC_KEY object
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1857421"></a>

## EC_KEY_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 872 · prototype

```
ENGINE * EC_KEY_get0_engine(const EC_KEY * eckey)
```

Комментарий исходника

```
Returns the ENGINE object of a EC_KEY object
 \param  eckey  EC_KEY object
 \return the ENGINE object (possibly NULL).
```

<a id="sym-1857422"></a>

## EC_KEY_get0_group

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 878 · prototype

```
const EC_GROUP * EC_KEY_get0_group(const EC_KEY * key)
```

Комментарий исходника

```
Returns the EC_GROUP object of a EC_KEY object
 \param  key  EC_KEY object
 \return the EC_GROUP object (possibly NULL).
```

<a id="sym-1857423"></a>

## EC_KEY_set_group

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 886 · prototype

```
int EC_KEY_set_group(EC_KEY * key,const EC_GROUP * group)
```

Комментарий исходника

```
Sets the EC_GROUP of a EC_KEY object.
 \param  key    EC_KEY object
 \param  group  EC_GROUP to use in the EC_KEY object (note: the EC_KEY
                object will use an own copy of the EC_GROUP).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1857424"></a>

## EC_KEY_get0_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 892 · prototype

```
const BIGNUM * EC_KEY_get0_private_key(const EC_KEY * key)
```

Комментарий исходника

```
Returns the private key of a EC_KEY object.
 \param  key  EC_KEY object
 \return a BIGNUM with the private key (possibly NULL).
```

<a id="sym-1857425"></a>

## EC_KEY_set_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 900 · prototype

```
int EC_KEY_set_private_key(EC_KEY * key,const BIGNUM * prv)
```

Комментарий исходника

```
Sets the private key of a EC_KEY object.
 \param  key  EC_KEY object
 \param  prv  BIGNUM with the private key (note: the EC_KEY object
              will use an own copy of the BIGNUM).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1857426"></a>

## EC_KEY_get0_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 906 · prototype

```
const EC_POINT * EC_KEY_get0_public_key(const EC_KEY * key)
```

Комментарий исходника

```
Returns the public key of a EC_KEY object.
 \param  key  the EC_KEY object
 \return a EC_POINT object with the public key (possibly NULL)
```

<a id="sym-1857427"></a>

## EC_KEY_set_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 914 · prototype

```
int EC_KEY_set_public_key(EC_KEY * key,const EC_POINT * pub)
```

Комментарий исходника

```
Sets the public key of a EC_KEY object.
 \param  key  EC_KEY object
 \param  pub  EC_POINT object with the public key (note: the EC_KEY object
              will use an own copy of the EC_POINT object).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1857428"></a>

## EC_KEY_get_enc_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 916 · prototype

```
unsigned EC_KEY_get_enc_flags(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857429"></a>

## EC_KEY_set_enc_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 917 · prototype

```
void EC_KEY_set_enc_flags(EC_KEY * eckey,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857430"></a>

## EC_KEY_get_conv_form

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 918 · prototype

```
point_conversion_form_t EC_KEY_get_conv_form(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857431"></a>

## EC_KEY_set_conv_form

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 919 · prototype

```
void EC_KEY_set_conv_form(EC_KEY * eckey,point_conversion_form_t cform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857432"></a>

## EC_KEY_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 923 · prototype

```
int EC_KEY_set_ex_data(EC_KEY * key,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857433"></a>

## EC_KEY_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 924 · prototype

```
void * EC_KEY_get_ex_data(const EC_KEY * key,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857434"></a>

## EC_KEY_set_asn1_flag

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 927 · prototype

```
void EC_KEY_set_asn1_flag(EC_KEY * eckey,int asn1_flag)
```

Комментарий исходника

```
wrapper functions for the underlying EC_GROUP object
```

<a id="sym-1857435"></a>

## EC_KEY_precompute_mult

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 935 · prototype

```
int EC_KEY_precompute_mult(EC_KEY * key,BN_CTX * ctx)
```

Комментарий исходника

```
Creates a table of pre-computed multiples of the generator to
 accelerate further EC_KEY operations.
 \param  key  EC_KEY object
 \param  ctx  BN_CTX object (optional)
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1857436"></a>

## EC_KEY_generate_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 941 · prototype

```
int EC_KEY_generate_key(EC_KEY * key)
```

Комментарий исходника

```
Creates a new ec private (and optional a new public) key.
 \param  key  EC_KEY object
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1857437"></a>

## EC_KEY_check_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 947 · prototype

```
int EC_KEY_check_key(const EC_KEY * key)
```

Комментарий исходника

```
Verifies that a private and/or public key is valid.
 \param  key  the EC_KEY object
 \return 1 on success and 0 otherwise.
```

<a id="sym-1857438"></a>

## EC_KEY_can_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 953 · prototype

```
int EC_KEY_can_sign(const EC_KEY * eckey)
```

Комментарий исходника

```
Indicates if an EC_KEY can be used for signing.
 \param  eckey  the EC_KEY object
 \return 1 if can can sign and 0 otherwise.
```

<a id="sym-1857439"></a>

## EC_KEY_set_public_key_affine_coordinates

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 962 · prototype

```
int EC_KEY_set_public_key_affine_coordinates(EC_KEY * key,BIGNUM * x,BIGNUM * y)
```

Комментарий исходника

```
Sets a public key from affine coordinates performing
 necessary NIST PKV tests.
 \param  key  the EC_KEY object
 \param  x    public key x coordinate
 \param  y    public key y coordinate
 \return 1 on success and 0 otherwise.
```

<a id="sym-1857440"></a>

## EC_KEY_key2buf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 972 · prototype

```
size_t EC_KEY_key2buf(const EC_KEY * key,point_conversion_form_t form,unsigned char ** pbuf,BN_CTX * ctx)
```

Комментарий исходника

```
Encodes an EC_KEY public key to an allocated octet string
 \param  key    key to encode
 \param  form   point conversion form
 \param  pbuf   returns pointer to allocated buffer
 \param  ctx    BN_CTX object (optional)
 \return the length of the encoded octet string or 0 if an error occurred
```

<a id="sym-1857441"></a>

## EC_KEY_oct2key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 983 · prototype

```
int EC_KEY_oct2key(EC_KEY * key,const unsigned char * buf,size_t len,BN_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857442"></a>

## EC_KEY_oct2priv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 993 · prototype

```
int EC_KEY_oct2priv(EC_KEY * key,const unsigned char * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857443"></a>

## EC_KEY_priv2oct

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1003 · prototype

```
size_t EC_KEY_priv2oct(const EC_KEY * key,unsigned char * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857444"></a>

## EC_KEY_priv2buf

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1010 · prototype

```
size_t EC_KEY_priv2buf(const EC_KEY * eckey,unsigned char ** pbuf)
```

Комментарий исходника

```
Encodes an EC_KEY private key to an allocated octet string
 \param  eckey  key to encode
 \param  pbuf   returns pointer to allocated buffer
 \return the length of the encoded octet string or 0 if an error occurred
```

<a id="sym-1857445"></a>

## d2i_ECPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1022 · prototype

```
EC_KEY * d2i_ECPrivateKey(EC_KEY ** key,const unsigned char ** in,long len)
```

Комментарий исходника

```
Decodes a private key from a memory buffer.
 \param  key  a pointer to a EC_KEY object which should be used (or NULL)
 \param  in   pointer to memory with the DER encoded private key
 \param  len  length of the DER encoded private key
 \return the decoded private key or NULL if an error occurred.
```

<a id="sym-1857446"></a>

## i2d_ECPrivateKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1030 · prototype

```
int i2d_ECPrivateKey(EC_KEY * key,unsigned char ** out)
```

Комментарий исходника

```
Encodes a private key object and stores the result in a buffer.
 \param  key  the EC_KEY object to encode
 \param  out  the buffer for the result (if NULL the function returns number
              of bytes needed).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1857447"></a>

## d2i_ECParameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1043 · prototype

```
EC_KEY * d2i_ECParameters(EC_KEY ** key,const unsigned char ** in,long len)
```

Комментарий исходника

```
Decodes ec parameter from a memory buffer.
 \param  key  a pointer to a EC_KEY object which should be used (or NULL)
 \param  in   pointer to memory with the DER encoded ec parameters
 \param  len  length of the DER encoded ec parameters
 \return a EC_KEY object with the decoded parameters or NULL if an error
         occurred.
```

<a id="sym-1857448"></a>

## i2d_ECParameters

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1051 · prototype

```
int i2d_ECParameters(EC_KEY * key,unsigned char ** out)
```

Комментарий исходника

```
Encodes ec parameter and stores the result in a buffer.
 \param  key  the EC_KEY object with ec parameters to encode
 \param  out  the buffer for the result (if NULL the function returns number
              of bytes needed).
 \return 1 on success and 0 if an error occurred.
```

<a id="sym-1857449"></a>

## o2i_ECPublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1065 · prototype

```
EC_KEY * o2i_ECPublicKey(EC_KEY ** key,const unsigned char ** in,long len)
```

Комментарий исходника

```
Decodes a ec public key from a octet string.
 \param  key  a pointer to a EC_KEY object which should be used
 \param  in   memory buffer with the encoded public key
 \param  len  length of the encoded public key
 \return EC_KEY object with decoded public key or NULL if an error
         occurred.
```

<a id="sym-1857450"></a>

## i2o_ECPublicKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1073 · prototype

```
int i2o_ECPublicKey(const EC_KEY * key,unsigned char ** out)
```

Комментарий исходника

```
Encodes a ec public key in an octet string.
 \param  key  the EC_KEY object with the public key
 \param  out  the buffer for the result (if NULL the function returns number
              of bytes needed).
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857451"></a>

## ECParameters_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1080 · prototype

```
int ECParameters_print(BIO * bp,const EC_KEY * key)
```

Комментарий исходника

```
Prints out the ec parameters on human readable form.
 \param  bp   BIO object to which the information is printed
 \param  key  EC_KEY object
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857452"></a>

## EC_KEY_print

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1088 · prototype

```
int EC_KEY_print(BIO * bp,const EC_KEY * key,int off)
```

Комментарий исходника

```
Prints out the contents of a EC_KEY object
 \param  bp   BIO object to which the information is printed
 \param  key  EC_KEY object
 \param  off  line offset
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857453"></a>

## ECParameters_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1096 · prototype

```
int ECParameters_print_fp(FILE * fp,const EC_KEY * key)
```

Комментарий исходника

```
Prints out the ec parameters on human readable form.
 \param  fp   file descriptor to which the information is printed
 \param  key  EC_KEY object
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857454"></a>

## EC_KEY_print_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1104 · prototype

```
int EC_KEY_print_fp(FILE * fp,const EC_KEY * key,int off)
```

Комментарий исходника

```
Prints out the contents of a EC_KEY object
 \param  fp   file descriptor to which the information is printed
 \param  key  EC_KEY object
 \param  off  line offset
 \return 1 on success and 0 if an error occurred
```

<a id="sym-1857455"></a>

## EC_KEY_OpenSSL

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1108 · prototype

```
const EC_KEY_METHOD * EC_KEY_OpenSSL(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857456"></a>

## EC_KEY_get_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1109 · prototype

```
const EC_KEY_METHOD * EC_KEY_get_default_method(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857457"></a>

## EC_KEY_set_default_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1110 · prototype

```
void EC_KEY_set_default_method(const EC_KEY_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857458"></a>

## EC_KEY_get_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1111 · prototype

```
const EC_KEY_METHOD * EC_KEY_get_method(const EC_KEY * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857459"></a>

## EC_KEY_set_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1112 · prototype

```
int EC_KEY_set_method(EC_KEY * key,const EC_KEY_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857460"></a>

## EC_KEY_new_method

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1113 · prototype

```
EC_KEY * EC_KEY_new_method(ENGINE * engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857461"></a>

## ECDH_KDF_X9_62

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1120 · prototype

```
int ECDH_KDF_X9_62(unsigned char * out,size_t outlen,const unsigned char * Z,size_t Zlen,const unsigned char * sinfo,size_t sinfolen,const EVP_MD * md)
```

Комментарий исходника

```
The old name for ecdh_KDF_X9_63
 The ECDH KDF specification has been mistakingly attributed to ANSI X9.62,
 it is actually specified in ANSI X9.63.
 This identifier is retained for backwards compatibility
```

<a id="sym-1857462"></a>

## ECDH_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1125 · prototype

```
int ECDH_compute_key(void * out,size_t outlen,const EC_POINT * pub_key,const EC_KEY * ecdh,void * (* KDF)(const void * in,size_t inlen,void * out,size_t * outlen))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857463"></a>

## ECDSA_SIG_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1135 · prototype

```
ECDSA_SIG * ECDSA_SIG_new(void)
```

Комментарий исходника

```
Allocates and initialize a ECDSA_SIG structure
 \return pointer to a ECDSA_SIG structure or NULL if an error occurred
```

<a id="sym-1857464"></a>

## ECDSA_SIG_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1140 · prototype

```
void ECDSA_SIG_free(ECDSA_SIG * sig)
```

Комментарий исходника

```
frees a ECDSA_SIG structure
 \param  sig  pointer to the ECDSA_SIG structure
```

<a id="sym-1857465"></a>

## i2d_ECDSA_SIG

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1149 · prototype

```
int i2d_ECDSA_SIG(const ECDSA_SIG * sig,unsigned char ** pp)
```

Комментарий исходника

```
DER encode content of ECDSA_SIG object (note: this function modifies *pp
 (*pp += length of the DER encoded signature)).
 \param  sig  pointer to the ECDSA_SIG object
 \param  pp   pointer to a unsigned char pointer for the output or NULL
 \return the length of the DER encoded ECDSA_SIG object or a negative value
         on error
```

<a id="sym-1857466"></a>

## d2i_ECDSA_SIG

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1158 · prototype

```
ECDSA_SIG * d2i_ECDSA_SIG(ECDSA_SIG ** sig,const unsigned char ** pp,long len)
```

Комментарий исходника

```
Decodes a DER encoded ECDSA signature (note: this function changes *pp
 (*pp += len)).
 \param  sig  pointer to ECDSA_SIG pointer (may be NULL)
 \param  pp   memory buffer with the DER encoded signature
 \param  len  length of the buffer
 \return pointer to the decoded ECDSA_SIG structure (or NULL)
```

<a id="sym-1857467"></a>

## ECDSA_SIG_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1165 · prototype

```
void ECDSA_SIG_get0(const ECDSA_SIG * sig,const BIGNUM ** pr,const BIGNUM ** ps)
```

Комментарий исходника

```
Accessor for r and s fields of ECDSA_SIG
 \param  sig  pointer to ECDSA_SIG structure
 \param  pr   pointer to BIGNUM pointer for r (may be NULL)
 \param  ps   pointer to BIGNUM pointer for s (may be NULL)
```

<a id="sym-1857468"></a>

## ECDSA_SIG_get0_r

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1170 · prototype

```
const BIGNUM * ECDSA_SIG_get0_r(const ECDSA_SIG * sig)
```

Комментарий исходника

```
Accessor for r field of ECDSA_SIG
 \param  sig  pointer to ECDSA_SIG structure
```

<a id="sym-1857469"></a>

## ECDSA_SIG_get0_s

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1175 · prototype

```
const BIGNUM * ECDSA_SIG_get0_s(const ECDSA_SIG * sig)
```

Комментарий исходника

```
Accessor for s field of ECDSA_SIG
 \param  sig  pointer to ECDSA_SIG structure
```

<a id="sym-1857470"></a>

## ECDSA_SIG_set0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1182 · prototype

```
int ECDSA_SIG_set0(ECDSA_SIG * sig,BIGNUM * r,BIGNUM * s)
```

Комментарий исходника

```
Setter for r and s fields of ECDSA_SIG
 \param  sig  pointer to ECDSA_SIG structure
 \param  r    pointer to BIGNUM for r (may be NULL)
 \param  s    pointer to BIGNUM for s (may be NULL)
```

<a id="sym-1857471"></a>

## ECDSA_do_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1191 · prototype

```
ECDSA_SIG * ECDSA_do_sign(const unsigned char * dgst,int dgst_len,EC_KEY * eckey)
```

Комментарий исходника

```
Computes the ECDSA signature of the given hash value using
 the supplied private key and returns the created signature.
 \param  dgst      pointer to the hash value
 \param  dgst_len  length of the hash value
 \param  eckey     EC_KEY object containing a private EC key
 \return pointer to a ECDSA_SIG structure or NULL if an error occurred
```

<a id="sym-1857472"></a>

## ECDSA_do_sign_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1204 · prototype

```
ECDSA_SIG * ECDSA_do_sign_ex(const unsigned char * dgst,int dgstlen,const BIGNUM * kinv,const BIGNUM * rp,EC_KEY * eckey)
```

Комментарий исходника

```
Computes ECDSA signature of a given hash value using the supplied
 private key (note: sig must point to ECDSA_size(eckey) bytes of memory).
 \param  dgst     pointer to the hash value to sign
 \param  dgstlen  length of the hash value
 \param  kinv     BIGNUM with a pre-computed inverse k (optional)
 \param  rp       BIGNUM with a pre-computed rp value (optional),
                  see ECDSA_sign_setup
 \param  eckey    EC_KEY object containing a private EC key
 \return pointer to a ECDSA_SIG structure or NULL if an error occurred
```

<a id="sym-1857473"></a>

## ECDSA_do_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1217 · prototype

```
int ECDSA_do_verify(const unsigned char * dgst,int dgst_len,const ECDSA_SIG * sig,EC_KEY * eckey)
```

Комментарий исходника

```
Verifies that the supplied signature is a valid ECDSA
 signature of the supplied hash value using the supplied public key.
 \param  dgst      pointer to the hash value
 \param  dgst_len  length of the hash value
 \param  sig       ECDSA_SIG structure
 \param  eckey     EC_KEY object containing a public EC key
 \return 1 if the signature is valid, 0 if the signature is invalid
         and -1 on error
```

<a id="sym-1857474"></a>

## ECDSA_sign_setup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1227 · prototype

```
int ECDSA_sign_setup(EC_KEY * eckey,BN_CTX * ctx,BIGNUM ** kinv,BIGNUM ** rp)
```

Комментарий исходника

```
Precompute parts of the signing operation
 \param  eckey  EC_KEY object containing a private EC key
 \param  ctx    BN_CTX object (optional)
 \param  kinv   BIGNUM pointer for the inverse of k
 \param  rp     BIGNUM pointer for x coordinate of k * generator
 \return 1 on success and 0 otherwise
```

<a id="sym-1857475"></a>

## ECDSA_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1239 · prototype

```
int ECDSA_sign(int type,const unsigned char * dgst,int dgstlen,unsigned char * sig,unsigned int * siglen,EC_KEY * eckey)
```

Комментарий исходника

```
Computes ECDSA signature of a given hash value using the supplied
 private key (note: sig must point to ECDSA_size(eckey) bytes of memory).
 \param  type     this parameter is ignored
 \param  dgst     pointer to the hash value to sign
 \param  dgstlen  length of the hash value
 \param  sig      memory for the DER encoded created signature
 \param  siglen   pointer to the length of the returned signature
 \param  eckey    EC_KEY object containing a private EC key
 \return 1 on success and 0 otherwise
```

<a id="sym-1857476"></a>

## ECDSA_sign_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1255 · prototype

```
int ECDSA_sign_ex(int type,const unsigned char * dgst,int dgstlen,unsigned char * sig,unsigned int * siglen,const BIGNUM * kinv,const BIGNUM * rp,EC_KEY * eckey)
```

Комментарий исходника

```
Computes ECDSA signature of a given hash value using the supplied
 private key (note: sig must point to ECDSA_size(eckey) bytes of memory).
 \param  type     this parameter is ignored
 \param  dgst     pointer to the hash value to sign
 \param  dgstlen  length of the hash value
 \param  sig      buffer to hold the DER encoded signature
 \param  siglen   pointer to the length of the returned signature
 \param  kinv     BIGNUM with a pre-computed inverse k (optional)
 \param  rp       BIGNUM with a pre-computed rp value (optional),
                  see ECDSA_sign_setup
 \param  eckey    EC_KEY object containing a private EC key
 \return 1 on success and 0 otherwise
```

<a id="sym-1857477"></a>

## ECDSA_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1270 · prototype

```
int ECDSA_verify(int type,const unsigned char * dgst,int dgstlen,const unsigned char * sig,int siglen,EC_KEY * eckey)
```

Комментарий исходника

```
Verifies that the given signature is valid ECDSA signature
 of the supplied hash value using the specified public key.
 \param  type     this parameter is ignored
 \param  dgst     pointer to the hash value
 \param  dgstlen  length of the hash value
 \param  sig      pointer to the DER encoded signature
 \param  siglen   length of the DER encoded signature
 \param  eckey    EC_KEY object containing a public EC key
 \return 1 if the signature is valid, 0 if the signature is invalid
         and -1 on error
```

<a id="sym-1857478"></a>

## ECDSA_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1277 · prototype

```
int ECDSA_size(const EC_KEY * eckey)
```

Комментарий исходника

```
Returns the maximum length of the DER encoded signature
 \param  eckey  EC_KEY object
 \return numbers of bytes required for the DER encoded signature
```

<a id="sym-1857479"></a>

## EC_KEY_METHOD_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1283 · prototype

```
EC_KEY_METHOD * EC_KEY_METHOD_new(const EC_KEY_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857480"></a>

## EC_KEY_METHOD_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1284 · prototype

```
void EC_KEY_METHOD_free(EC_KEY_METHOD * meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857481"></a>

## EC_KEY_METHOD_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1285 · prototype

```
void EC_KEY_METHOD_set_init(EC_KEY_METHOD * meth,int (* init)(EC_KEY * key),void (* finish)(EC_KEY * key),int (* copy)(EC_KEY * dest,const EC_KEY * src),int (* set_group)(EC_KEY * key,const EC_GROUP * grp),int (* set_private)(EC_KEY * key,const BIGNUM * priv_key),int (* set_public)(EC_KEY * key,const EC_POINT * pub_key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857482"></a>

## EC_KEY_METHOD_set_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1295 · prototype

```
void EC_KEY_METHOD_set_keygen(EC_KEY_METHOD * meth,int (* keygen)(EC_KEY * key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857483"></a>

## EC_KEY_METHOD_set_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1298 · prototype

```
void EC_KEY_METHOD_set_compute_key(EC_KEY_METHOD * meth,int (* ckey)(unsigned char ** psec,size_t * pseclen,const EC_POINT * pub_key,const EC_KEY * ecdh))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857484"></a>

## EC_KEY_METHOD_set_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1304 · prototype

```
void EC_KEY_METHOD_set_sign(EC_KEY_METHOD * meth,int (* sign)(int type,const unsigned char * dgst,int dlen,unsigned char * sig,unsigned int * siglen,const BIGNUM * kinv,const BIGNUM * r,EC_KEY * eckey),int (* sign_setup)(EC_KEY * eckey,BN_CTX * ctx_in,BIGNUM ** kinvp,BIGNUM ** rp),ECDSA_SIG * (* sign_sig)(const unsigned char * dgst,int dgst_len,const BIGNUM * in_kinv,const BIGNUM * in_r,EC_KEY * eckey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857485"></a>

## EC_KEY_METHOD_set_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1318 · prototype

```
void EC_KEY_METHOD_set_verify(EC_KEY_METHOD * meth,int (* verify)(int type,const unsigned char * dgst,int dgst_len,const unsigned char * sigbuf,int sig_len,EC_KEY * eckey),int (* verify_sig)(const unsigned char * dgst,int dgst_len,const ECDSA_SIG * sig,EC_KEY * eckey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857486"></a>

## EC_KEY_METHOD_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1328 · prototype

```
void EC_KEY_METHOD_get_init(const EC_KEY_METHOD * meth,int (** pinit)(EC_KEY * key),void (** pfinish)(EC_KEY * key),int (** pcopy)(EC_KEY * dest,const EC_KEY * src),int (** pset_group)(EC_KEY * key,const EC_GROUP * grp),int (** pset_private)(EC_KEY * key,const BIGNUM * priv_key),int (** pset_public)(EC_KEY * key,const EC_POINT * pub_key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857487"></a>

## EC_KEY_METHOD_get_keygen

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1339 · prototype

```
void EC_KEY_METHOD_get_keygen(const EC_KEY_METHOD * meth,int (** pkeygen)(EC_KEY * key))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857488"></a>

## EC_KEY_METHOD_get_compute_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1342 · prototype

```
void EC_KEY_METHOD_get_compute_key(const EC_KEY_METHOD * meth,int (** pck)(unsigned char ** psec,size_t * pseclen,const EC_POINT * pub_key,const EC_KEY * ecdh))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857489"></a>

## EC_KEY_METHOD_get_sign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1348 · prototype

```
void EC_KEY_METHOD_get_sign(const EC_KEY_METHOD * meth,int (** psign)(int type,const unsigned char * dgst,int dlen,unsigned char * sig,unsigned int * siglen,const BIGNUM * kinv,const BIGNUM * r,EC_KEY * eckey),int (** psign_setup)(EC_KEY * eckey,BN_CTX * ctx_in,BIGNUM ** kinvp,BIGNUM ** rp),ECDSA_SIG * (** psign_sig)(const unsigned char * dgst,int dgst_len,const BIGNUM * in_kinv,const BIGNUM * in_r,EC_KEY * eckey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857490"></a>

## EC_KEY_METHOD_get_verify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ec.h, строка 1362 · prototype

```
void EC_KEY_METHOD_get_verify(const EC_KEY_METHOD * meth,int (** pverify)(int type,const unsigned char * dgst,int dgst_len,const unsigned char * sigbuf,int sig_len,EC_KEY * eckey),int (** pverify_sig)(const unsigned char * dgst,int dgst_len,const ECDSA_SIG * sig,EC_KEY * eckey))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857491"></a>

## ERR_load_EC_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/ecerr.h, строка 25 · prototype

```
int ERR_load_EC_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857492"></a>

## ENGINE_get_first

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 311 · prototype

```
ENGINE * ENGINE_get_first(void)
```

Комментарий исходника

```
Get the first/last "ENGINE" type available.
```

<a id="sym-1857493"></a>

## ENGINE_get_last

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 312 · prototype

```
ENGINE * ENGINE_get_last(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857494"></a>

## ENGINE_get_next

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 314 · prototype

```
ENGINE * ENGINE_get_next(ENGINE * e)
```

Комментарий исходника

```
Iterate to the next/previous "ENGINE" type (NULL = end of the list).
```

<a id="sym-1857495"></a>

## ENGINE_get_prev

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 315 · prototype

```
ENGINE * ENGINE_get_prev(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857496"></a>

## ENGINE_add

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 317 · prototype

```
int ENGINE_add(ENGINE * e)
```

Комментарий исходника

```
Add another "ENGINE" type into the array.
```

<a id="sym-1857497"></a>

## ENGINE_remove

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 319 · prototype

```
int ENGINE_remove(ENGINE * e)
```

Комментарий исходника

```
Remove an existing "ENGINE" type from the array.
```

<a id="sym-1857498"></a>

## ENGINE_by_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 321 · prototype

```
ENGINE * ENGINE_by_id(const char * id)
```

Комментарий исходника

```
Retrieve an engine from the list by its unique "id" value.
```

<a id="sym-1857499"></a>

## ENGINE_load_builtin_engines

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 341 · prototype

```
void ENGINE_load_builtin_engines(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857500"></a>

## ENGINE_get_table_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 347 · prototype

```
unsigned int ENGINE_get_table_flags(void)
```

Комментарий исходника

```
Get and set global flags (ENGINE_TABLE_FLAG_***) for the implementation
"registry" handling.
```

<a id="sym-1857501"></a>

## ENGINE_set_table_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 348 · prototype

```
void ENGINE_set_table_flags(unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857502"></a>

## ENGINE_register_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 358 · prototype

```
int ENGINE_register_RSA(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857503"></a>

## ENGINE_unregister_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 359 · prototype

```
void ENGINE_unregister_RSA(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857504"></a>

## ENGINE_register_all_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 360 · prototype

```
void ENGINE_register_all_RSA(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857505"></a>

## ENGINE_register_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 362 · prototype

```
int ENGINE_register_DSA(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857506"></a>

## ENGINE_unregister_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 363 · prototype

```
void ENGINE_unregister_DSA(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857507"></a>

## ENGINE_register_all_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 364 · prototype

```
void ENGINE_register_all_DSA(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857508"></a>

## ENGINE_register_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 366 · prototype

```
int ENGINE_register_EC(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857509"></a>

## ENGINE_unregister_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 367 · prototype

```
void ENGINE_unregister_EC(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857510"></a>

## ENGINE_register_all_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 368 · prototype

```
void ENGINE_register_all_EC(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857511"></a>

## ENGINE_register_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 370 · prototype

```
int ENGINE_register_DH(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857512"></a>

## ENGINE_unregister_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 371 · prototype

```
void ENGINE_unregister_DH(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857513"></a>

## ENGINE_register_all_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 372 · prototype

```
void ENGINE_register_all_DH(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857514"></a>

## ENGINE_register_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 374 · prototype

```
int ENGINE_register_RAND(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857515"></a>

## ENGINE_unregister_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 375 · prototype

```
void ENGINE_unregister_RAND(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857516"></a>

## ENGINE_register_all_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 376 · prototype

```
void ENGINE_register_all_RAND(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857517"></a>

## ENGINE_register_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 378 · prototype

```
int ENGINE_register_ciphers(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857518"></a>

## ENGINE_unregister_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 379 · prototype

```
void ENGINE_unregister_ciphers(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857519"></a>

## ENGINE_register_all_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 380 · prototype

```
void ENGINE_register_all_ciphers(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857520"></a>

## ENGINE_register_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 382 · prototype

```
int ENGINE_register_digests(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857521"></a>

## ENGINE_unregister_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 383 · prototype

```
void ENGINE_unregister_digests(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857522"></a>

## ENGINE_register_all_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 384 · prototype

```
void ENGINE_register_all_digests(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857523"></a>

## ENGINE_register_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 386 · prototype

```
int ENGINE_register_pkey_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857524"></a>

## ENGINE_unregister_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 387 · prototype

```
void ENGINE_unregister_pkey_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857525"></a>

## ENGINE_register_all_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 388 · prototype

```
void ENGINE_register_all_pkey_meths(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857526"></a>

## ENGINE_register_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 390 · prototype

```
int ENGINE_register_pkey_asn1_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857527"></a>

## ENGINE_unregister_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 391 · prototype

```
void ENGINE_unregister_pkey_asn1_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857528"></a>

## ENGINE_register_all_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 392 · prototype

```
void ENGINE_register_all_pkey_asn1_meths(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857529"></a>

## ENGINE_register_complete

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 400 · prototype

```
int ENGINE_register_complete(ENGINE * e)
```

Комментарий исходника

```
These functions register all support from the above categories. Note, use
of these functions can result in static linkage of code your application
may not need. If you only need a subset of functionality, consider using
more selective initialisation.
```

<a id="sym-1857530"></a>

## ENGINE_register_all_complete

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 401 · prototype

```
int ENGINE_register_all_complete(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857531"></a>

## ENGINE_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 413 · prototype

```
int ENGINE_ctrl(ENGINE * e,int cmd,long i,void * p,void (* f)(void))
```

Комментарий исходника

```
Send parameterised control commands to the engine. The possibilities to
send down an integer, a pointer to data or a function pointer are
provided. Any of the parameters may or may not be NULL, depending on the
command number. In actuality, this function only requires a structural
(rather than functional) reference to an engine, but many control commands
may require the engine be functional. The caller should be aware of trying
commands that require an operational ENGINE, and only use functional
references in such situations.
```

<a id="sym-1857532"></a>

## ENGINE_cmd_is_executable

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 421 · prototype

```
int ENGINE_cmd_is_executable(ENGINE * e,int cmd)
```

Комментарий исходника

```
This function tests if an ENGINE-specific command is usable as a
"setting". Eg. in an application's config file that gets processed through
ENGINE_ctrl_cmd_string(). If this returns zero, it is not available to
ENGINE_ctrl_cmd_string(), only ENGINE_ctrl().
```

<a id="sym-1857533"></a>

## ENGINE_ctrl_cmd

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 429 · prototype

```
int ENGINE_ctrl_cmd(ENGINE * e,const char * cmd_name,long i,void * p,void (* f)(void),int cmd_optional)
```

Комментарий исходника

```
This function works like ENGINE_ctrl() with the exception of taking a
command name instead of a command number, and can handle optional
commands. See the comment on ENGINE_ctrl_cmd_string() for an explanation
on how to use the cmd_name and cmd_optional.
```

<a id="sym-1857534"></a>

## ENGINE_ctrl_cmd_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 454 · prototype

```
int ENGINE_ctrl_cmd_string(ENGINE * e,const char * cmd_name,const char * arg,int cmd_optional)
```

Комментарий исходника

```
This function passes a command-name and argument to an ENGINE. The
cmd_name is converted to a command number and the control command is
called using 'arg' as an argument (unless the ENGINE doesn't support such
a command, in which case no control command is called). The command is
checked for input flags, and if necessary the argument will be converted
to a numeric value. If cmd_optional is non-zero, then if the ENGINE
doesn't support the given cmd_name the return value will be success
anyway. This function is intended for applications to use so that users
(or config files) can supply engine-specific config data to the ENGINE at
run-time to control behaviour of specific engines. As such, it shouldn't
be used for calling ENGINE_ctrl() functions that return data, deal with
binary data, or that are otherwise supposed to be used directly through
ENGINE_ctrl() in application code. Any "return" data from an ENGINE_ctrl()
operation in this function will be lost - the return value is interpreted
as failure if the return value is zero, success otherwise, and this
function returns a boolean value as a result. In other words, vendors of
'ENGINE'-enabled devices should write ENGINE implementations with
parameterisations that work in this scheme, so that compliant ENGINE-based
applications can work consistently with the same configuration for the
same ENGINE-enabled devices, across applications.
```

<a id="sym-1857535"></a>

## ENGINE_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 465 · prototype

```
ENGINE * ENGINE_new(void)
```

Комментарий исходника

```
These functions are useful for manufacturing new ENGINE structures. They
don't address reference counting at all - one uses them to populate an
ENGINE structure with personalised implementations of things prior to
using it directly or adding it to the builtin ENGINE list in OpenSSL.
These are also here so that the ENGINE structure doesn't have to be
exposed and break binary compatibility!
```

<a id="sym-1857536"></a>

## ENGINE_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 466 · prototype

```
int ENGINE_free(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857537"></a>

## ENGINE_up_ref

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 467 · prototype

```
int ENGINE_up_ref(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857538"></a>

## ENGINE_set_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 468 · prototype

```
int ENGINE_set_id(ENGINE * e,const char * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857539"></a>

## ENGINE_set_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 469 · prototype

```
int ENGINE_set_name(ENGINE * e,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857540"></a>

## ENGINE_set_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 470 · prototype

```
int ENGINE_set_RSA(ENGINE * e,const RSA_METHOD * rsa_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857541"></a>

## ENGINE_set_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 471 · prototype

```
int ENGINE_set_DSA(ENGINE * e,const DSA_METHOD * dsa_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857542"></a>

## ENGINE_set_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 472 · prototype

```
int ENGINE_set_EC(ENGINE * e,const EC_KEY_METHOD * ecdsa_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857543"></a>

## ENGINE_set_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 473 · prototype

```
int ENGINE_set_DH(ENGINE * e,const DH_METHOD * dh_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857544"></a>

## ENGINE_set_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 474 · prototype

```
int ENGINE_set_RAND(ENGINE * e,const RAND_METHOD * rand_meth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857545"></a>

## ENGINE_set_destroy_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 475 · prototype

```
int ENGINE_set_destroy_function(ENGINE * e,ENGINE_GEN_INT_FUNC_PTR destroy_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857546"></a>

## ENGINE_set_init_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 476 · prototype

```
int ENGINE_set_init_function(ENGINE * e,ENGINE_GEN_INT_FUNC_PTR init_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857547"></a>

## ENGINE_set_finish_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 477 · prototype

```
int ENGINE_set_finish_function(ENGINE * e,ENGINE_GEN_INT_FUNC_PTR finish_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857548"></a>

## ENGINE_set_ctrl_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 478 · prototype

```
int ENGINE_set_ctrl_function(ENGINE * e,ENGINE_CTRL_FUNC_PTR ctrl_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857549"></a>

## ENGINE_set_load_privkey_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 479 · prototype

```
int ENGINE_set_load_privkey_function(ENGINE * e,ENGINE_LOAD_KEY_PTR loadpriv_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857550"></a>

## ENGINE_set_load_pubkey_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 481 · prototype

```
int ENGINE_set_load_pubkey_function(ENGINE * e,ENGINE_LOAD_KEY_PTR loadpub_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857551"></a>

## ENGINE_set_load_ssl_client_cert_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 482 · prototype

```
int ENGINE_set_load_ssl_client_cert_function(ENGINE * e,ENGINE_SSL_CLIENT_CERT_PTR loadssl_f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857552"></a>

## ENGINE_set_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 485 · prototype

```
int ENGINE_set_ciphers(ENGINE * e,ENGINE_CIPHERS_PTR f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857553"></a>

## ENGINE_set_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 486 · prototype

```
int ENGINE_set_digests(ENGINE * e,ENGINE_DIGESTS_PTR f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857554"></a>

## ENGINE_set_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 487 · prototype

```
int ENGINE_set_pkey_meths(ENGINE * e,ENGINE_PKEY_METHS_PTR f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857555"></a>

## ENGINE_set_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 488 · prototype

```
int ENGINE_set_pkey_asn1_meths(ENGINE * e,ENGINE_PKEY_ASN1_METHS_PTR f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857556"></a>

## ENGINE_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 489 · prototype

```
int ENGINE_set_flags(ENGINE * e,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857557"></a>

## ENGINE_set_cmd_defns

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 490 · prototype

```
int ENGINE_set_cmd_defns(ENGINE * e,const ENGINE_CMD_DEFN * defns)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857558"></a>

## ENGINE_set_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 494 · prototype

```
int ENGINE_set_ex_data(ENGINE * e,int idx,void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857559"></a>

## ENGINE_get_ex_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 495 · prototype

```
void * ENGINE_get_ex_data(const ENGINE * e,int idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857560"></a>

## ENGINE_get_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 511 · prototype

```
const char * ENGINE_get_id(const ENGINE * e)
```

Комментарий исходника

```
These return values from within the ENGINE structure. These can be useful
with functional references as well as structural references - it depends
which you obtained. Using the result for functional purposes if you only
obtained a structural reference may be problematic!
```

<a id="sym-1857561"></a>

## ENGINE_get_name

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 512 · prototype

```
const char * ENGINE_get_name(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857562"></a>

## ENGINE_get_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 513 · prototype

```
const RSA_METHOD * ENGINE_get_RSA(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857563"></a>

## ENGINE_get_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 514 · prototype

```
const DSA_METHOD * ENGINE_get_DSA(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857564"></a>

## ENGINE_get_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 515 · prototype

```
const EC_KEY_METHOD * ENGINE_get_EC(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857565"></a>

## ENGINE_get_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 516 · prototype

```
const DH_METHOD * ENGINE_get_DH(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857566"></a>

## ENGINE_get_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 517 · prototype

```
const RAND_METHOD * ENGINE_get_RAND(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857567"></a>

## ENGINE_get_destroy_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 518 · prototype

```
ENGINE_GEN_INT_FUNC_PTR ENGINE_get_destroy_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857568"></a>

## ENGINE_get_init_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 519 · prototype

```
ENGINE_GEN_INT_FUNC_PTR ENGINE_get_init_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857569"></a>

## ENGINE_get_finish_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 520 · prototype

```
ENGINE_GEN_INT_FUNC_PTR ENGINE_get_finish_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857570"></a>

## ENGINE_get_ctrl_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 521 · prototype

```
ENGINE_CTRL_FUNC_PTR ENGINE_get_ctrl_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857571"></a>

## ENGINE_get_load_privkey_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 522 · prototype

```
ENGINE_LOAD_KEY_PTR ENGINE_get_load_privkey_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857572"></a>

## ENGINE_get_load_pubkey_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 523 · prototype

```
ENGINE_LOAD_KEY_PTR ENGINE_get_load_pubkey_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857573"></a>

## ENGINE_get_ssl_client_cert_function

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 524 · prototype

```
ENGINE_SSL_CLIENT_CERT_PTR ENGINE_get_ssl_client_cert_function(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857574"></a>

## ENGINE_get_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 526 · prototype

```
ENGINE_CIPHERS_PTR ENGINE_get_ciphers(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857575"></a>

## ENGINE_get_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 527 · prototype

```
ENGINE_DIGESTS_PTR ENGINE_get_digests(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857576"></a>

## ENGINE_get_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 528 · prototype

```
ENGINE_PKEY_METHS_PTR ENGINE_get_pkey_meths(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857577"></a>

## ENGINE_get_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 529 · prototype

```
ENGINE_PKEY_ASN1_METHS_PTR ENGINE_get_pkey_asn1_meths(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857578"></a>

## ENGINE_get_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 530 · prototype

```
const EVP_CIPHER * ENGINE_get_cipher(ENGINE * e,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857579"></a>

## ENGINE_get_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 531 · prototype

```
const EVP_MD * ENGINE_get_digest(ENGINE * e,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857580"></a>

## ENGINE_get_pkey_meth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 532 · prototype

```
const EVP_PKEY_METHOD * ENGINE_get_pkey_meth(ENGINE * e,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857581"></a>

## ENGINE_get_pkey_asn1_meth

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 533 · prototype

```
const EVP_PKEY_ASN1_METHOD * ENGINE_get_pkey_asn1_meth(ENGINE * e,int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857582"></a>

## ENGINE_get_pkey_asn1_meth_str

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 534 · prototype

```
const EVP_PKEY_ASN1_METHOD * ENGINE_get_pkey_asn1_meth_str(ENGINE * e,const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857583"></a>

## ENGINE_pkey_asn1_find_str

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 537 · prototype

```
const EVP_PKEY_ASN1_METHOD * ENGINE_pkey_asn1_find_str(ENGINE ** pe,const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857584"></a>

## ENGINE_get_cmd_defns

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 540 · prototype

```
const ENGINE_CMD_DEFN * ENGINE_get_cmd_defns(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857585"></a>

## ENGINE_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 541 · prototype

```
int ENGINE_get_flags(const ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857586"></a>

## ENGINE_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 561 · prototype

```
int ENGINE_init(ENGINE * e)
```

Комментарий исходника

```
Initialise a engine type for use (or up its reference count if it's
already in use). This will fail if the engine is not currently operational
and cannot initialise.
```

<a id="sym-1857587"></a>

## ENGINE_finish

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 567 · prototype

```
int ENGINE_finish(ENGINE * e)
```

Комментарий исходника

```
Free a functional reference to a engine type. This does not require a
corresponding call to ENGINE_free as it also releases a structural
reference.
```

<a id="sym-1857588"></a>

## ENGINE_load_private_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 574 · prototype

```
EVP_PKEY * ENGINE_load_private_key(ENGINE * e,const char * key_id,UI_METHOD * ui_method,void * callback_data)
```

Комментарий исходника

```
The following functions handle keys that are stored in some secondary
location, handled by the engine.  The storage may be on a card or
whatever.
```

<a id="sym-1857589"></a>

## ENGINE_load_public_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 576 · prototype

```
EVP_PKEY * ENGINE_load_public_key(ENGINE * e,const char * key_id,UI_METHOD * ui_method,void * callback_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857590"></a>

## ENGINE_load_ssl_client_cert

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 578 · prototype

```
int ENGINE_load_ssl_client_cert(ENGINE * e,SSL * s,STACK_OF (X509_NAME)* ca_dn,X509 ** pcert,EVP_PKEY ** ppkey,STACK_OF (X509)** pother,UI_METHOD * ui_method,void * callback_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857591"></a>

## ENGINE_get_default_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 589 · prototype

```
ENGINE * ENGINE_get_default_RSA(void)
```

Комментарий исходника

```
This returns a pointer for the current ENGINE structure that is (by
default) performing any RSA operations. The value returned is an
incremented reference, so it should be free'd (ENGINE_finish) before it is
discarded.
```

<a id="sym-1857592"></a>

## ENGINE_get_default_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 591 · prototype

```
ENGINE * ENGINE_get_default_DSA(void)
```

Комментарий исходника

```
Same for the other "methods"
```

<a id="sym-1857593"></a>

## ENGINE_get_default_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 592 · prototype

```
ENGINE * ENGINE_get_default_EC(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857594"></a>

## ENGINE_get_default_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 593 · prototype

```
ENGINE * ENGINE_get_default_DH(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857595"></a>

## ENGINE_get_default_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 594 · prototype

```
ENGINE * ENGINE_get_default_RAND(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857596"></a>

## ENGINE_get_cipher_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 599 · prototype

```
ENGINE * ENGINE_get_cipher_engine(int nid)
```

Комментарий исходника

```
These functions can be used to get a functional reference to perform
ciphering or digesting corresponding to "nid".
```

<a id="sym-1857597"></a>

## ENGINE_get_digest_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 600 · prototype

```
ENGINE * ENGINE_get_digest_engine(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857598"></a>

## ENGINE_get_pkey_meth_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 601 · prototype

```
ENGINE * ENGINE_get_pkey_meth_engine(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857599"></a>

## ENGINE_get_pkey_asn1_meth_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 602 · prototype

```
ENGINE * ENGINE_get_pkey_asn1_meth_engine(int nid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857600"></a>

## ENGINE_set_default_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 610 · prototype

```
int ENGINE_set_default_RSA(ENGINE * e)
```

Комментарий исходника

```
This sets a new default ENGINE structure for performing RSA operations. If
the result is non-zero (success) then the ENGINE structure will have had
its reference count up'd so the caller should still free their own
reference 'e'.
```

<a id="sym-1857601"></a>

## ENGINE_set_default_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 611 · prototype

```
int ENGINE_set_default_string(ENGINE * e,const char * def_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857602"></a>

## ENGINE_set_default_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 613 · prototype

```
int ENGINE_set_default_DSA(ENGINE * e)
```

Комментарий исходника

```
Same for the other "methods"
```

<a id="sym-1857603"></a>

## ENGINE_set_default_EC

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 614 · prototype

```
int ENGINE_set_default_EC(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857604"></a>

## ENGINE_set_default_DH

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 615 · prototype

```
int ENGINE_set_default_DH(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857605"></a>

## ENGINE_set_default_RAND

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 616 · prototype

```
int ENGINE_set_default_RAND(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857606"></a>

## ENGINE_set_default_ciphers

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 617 · prototype

```
int ENGINE_set_default_ciphers(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857607"></a>

## ENGINE_set_default_digests

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 618 · prototype

```
int ENGINE_set_default_digests(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857608"></a>

## ENGINE_set_default_pkey_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 619 · prototype

```
int ENGINE_set_default_pkey_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857609"></a>

## ENGINE_set_default_pkey_asn1_meths

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 620 · prototype

```
int ENGINE_set_default_pkey_asn1_meths(ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857610"></a>

## ENGINE_set_default

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 629 · prototype

```
int ENGINE_set_default(ENGINE * e,unsigned int flags)
```

Комментарий исходника

```
The combination "set" - the flags are bitwise "OR"d from the
ENGINE_METHOD_*** defines above. As with the "ENGINE_register_complete()"
function, this function can result in unnecessary static linkage. If your
application requires only specific functionality, consider using more
selective functions.
```

<a id="sym-1857611"></a>

## ENGINE_add_conf_module

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 631 · prototype

```
void ENGINE_add_conf_module(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857612"></a>

## ENGINE_get_static_state

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engine.h, строка 741 · prototype

```
void * ENGINE_get_static_state(void)
```

Комментарий исходника

```
If the loading application (or library) and the loaded ENGINE library
share the same static data (eg. they're both dynamically linked to the
same libcrypto.so) we need a way to avoid trying to set system callbacks -
this would fail, and for the same reason that it's unnecessary to try. If
the loaded ENGINE has (or gets from through the loader) its own copy of
the libcrypto static data, we will need to set the callbacks. The easiest
way to detect this is to have a function that returns a pointer to some
static data and let the loading application and loaded ENGINE compare
their respective values.
```

<a id="sym-1857613"></a>

## ERR_load_ENGINE_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/engineerr.h, строка 25 · prototype

```
int ERR_load_ENGINE_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857614"></a>

## DEFINE_LHASH_OF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 218 · prototype

```
DEFINE_LHASH_OF(ERR_STRING_DATA)
```

[Одноимённые определения макроса](macros.md#macro-421)

<a id="sym-1857615"></a>

## ERR_put_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 220 · prototype

```
void ERR_put_error(int lib,int func,int reason,const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857616"></a>

## ERR_set_error_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 221 · prototype

```
void ERR_set_error_data(char * data,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857617"></a>

## ERR_get_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 223 · prototype

```
unsigned long ERR_get_error(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857618"></a>

## ERR_get_error_line

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 224 · prototype

```
unsigned long ERR_get_error_line(const char ** file,int * line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857619"></a>

## ERR_get_error_line_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 225 · prototype

```
unsigned long ERR_get_error_line_data(const char ** file,int * line,const char ** data,int * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857620"></a>

## ERR_peek_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 227 · prototype

```
unsigned long ERR_peek_error(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857621"></a>

## ERR_peek_error_line

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 228 · prototype

```
unsigned long ERR_peek_error_line(const char ** file,int * line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857622"></a>

## ERR_peek_error_line_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 229 · prototype

```
unsigned long ERR_peek_error_line_data(const char ** file,int * line,const char ** data,int * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857623"></a>

## ERR_peek_last_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 231 · prototype

```
unsigned long ERR_peek_last_error(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857624"></a>

## ERR_peek_last_error_line

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 232 · prototype

```
unsigned long ERR_peek_last_error_line(const char ** file,int * line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857625"></a>

## ERR_peek_last_error_line_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 233 · prototype

```
unsigned long ERR_peek_last_error_line_data(const char ** file,int * line,const char ** data,int * flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857626"></a>

## ERR_clear_error

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 235 · prototype

```
void ERR_clear_error(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857627"></a>

## ERR_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 236 · prototype

```
char * ERR_error_string(unsigned long e,char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857628"></a>

## ERR_error_string_n

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 237 · prototype

```
void ERR_error_string_n(unsigned long e,char * buf,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857629"></a>

## ERR_lib_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 238 · prototype

```
const char * ERR_lib_error_string(unsigned long e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857630"></a>

## ERR_func_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 239 · prototype

```
const char * ERR_func_error_string(unsigned long e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857631"></a>

## ERR_reason_error_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 240 · prototype

```
const char * ERR_reason_error_string(unsigned long e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857632"></a>

## ERR_print_errors_cb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 241 · prototype

```
void ERR_print_errors_cb(int (* cb)(const char * str,size_t len,void * u),void * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857633"></a>

## ERR_print_errors_fp

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 244 · prototype

```
void ERR_print_errors_fp(FILE * fp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857634"></a>

## ERR_print_errors

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 246 · prototype

```
void ERR_print_errors(BIO * bp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857635"></a>

## ERR_add_error_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 247 · prototype

```
void ERR_add_error_data(int num,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857636"></a>

## ERR_add_error_vdata

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 248 · prototype

```
void ERR_add_error_vdata(int num,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857637"></a>

## ERR_load_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 249 · prototype

```
int ERR_load_strings(int lib,ERR_STRING_DATA * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857638"></a>

## ERR_load_strings_const

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 250 · prototype

```
int ERR_load_strings_const(const ERR_STRING_DATA * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857639"></a>

## ERR_unload_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 251 · prototype

```
int ERR_unload_strings(int lib,ERR_STRING_DATA * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857640"></a>

## ERR_load_ERR_strings

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 252 · prototype

```
int ERR_load_ERR_strings(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857641"></a>

## DEPRECATEDIN_1_0_0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 261 · prototype

```
void ERR_remove_thread_state (void *) DEPRECATEDIN_1_0_0(void ERR_remove_state (unsigned long pid))
```

[Одноимённые определения макроса](macros.md#macro-460)

<a id="sym-1857642"></a>

## ERR_get_next_error_library

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 264 · prototype

```
int ERR_get_next_error_library(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857643"></a>

## ERR_set_mark

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 266 · prototype

```
int ERR_set_mark(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857644"></a>

## ERR_pop_to_mark

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 267 · prototype

```
int ERR_pop_to_mark(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857645"></a>

## ERR_clear_last_mark

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/err.h, строка 268 · prototype

```
int ERR_clear_last_mark(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857646"></a>

## EVP_MD_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 76 · prototype

```
EVP_MD * EVP_MD_meth_new(int md_type,int pkey_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857647"></a>

## EVP_MD_meth_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 77 · prototype

```
EVP_MD * EVP_MD_meth_dup(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857648"></a>

## EVP_MD_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 78 · prototype

```
void EVP_MD_meth_free(EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857649"></a>

## EVP_MD_meth_set_input_blocksize

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 80 · prototype

```
int EVP_MD_meth_set_input_blocksize(EVP_MD * md,int blocksize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857650"></a>

## EVP_MD_meth_set_result_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 81 · prototype

```
int EVP_MD_meth_set_result_size(EVP_MD * md,int resultsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857651"></a>

## EVP_MD_meth_set_app_datasize

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 82 · prototype

```
int EVP_MD_meth_set_app_datasize(EVP_MD * md,int datasize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857652"></a>

## EVP_MD_meth_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 83 · prototype

```
int EVP_MD_meth_set_flags(EVP_MD * md,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857653"></a>

## EVP_MD_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 84 · prototype

```
int EVP_MD_meth_set_init(EVP_MD * md,int (* init)(EVP_MD_CTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857654"></a>

## EVP_MD_meth_set_update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 85 · prototype

```
int EVP_MD_meth_set_update(EVP_MD * md,int (* update)(EVP_MD_CTX * ctx,const void * data,size_t count))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857655"></a>

## EVP_MD_meth_set_final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 88 · prototype

```
int EVP_MD_meth_set_final(EVP_MD * md,int (* final)(EVP_MD_CTX * ctx,unsigned char * md))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857656"></a>

## EVP_MD_meth_set_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 90 · prototype

```
int EVP_MD_meth_set_copy(EVP_MD * md,int (* copy)(EVP_MD_CTX * to,const EVP_MD_CTX * from))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857657"></a>

## EVP_MD_meth_set_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 92 · prototype

```
int EVP_MD_meth_set_cleanup(EVP_MD * md,int (* cleanup)(EVP_MD_CTX * ctx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857658"></a>

## EVP_MD_meth_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 93 · prototype

```
int EVP_MD_meth_set_ctrl(EVP_MD * md,int (* ctrl)(EVP_MD_CTX * ctx,int cmd,int p1,void * p2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857659"></a>

## EVP_MD_meth_get_input_blocksize

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 96 · prototype

```
int EVP_MD_meth_get_input_blocksize(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857660"></a>

## EVP_MD_meth_get_result_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 97 · prototype

```
int EVP_MD_meth_get_result_size(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857661"></a>

## EVP_MD_meth_get_app_datasize

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 98 · prototype

```
int EVP_MD_meth_get_app_datasize(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857662"></a>

## EVP_MD_meth_get_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 99 · prototype

```
unsigned long EVP_MD_meth_get_flags(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857663"></a>

## EVP_MD_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 100 · prototype

```
int (*)(EVP_MD_CTX * ctx) EVP_MD_meth_get_init(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857664"></a>

## EVP_MD_meth_get_update

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 101 · prototype

```
int (*)(EVP_MD_CTX * ctx,const void * data,size_t count) EVP_MD_meth_get_update(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857665"></a>

## EVP_MD_meth_get_final

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 104 · prototype

```
int (*)(EVP_MD_CTX * ctx,unsigned char * md) EVP_MD_meth_get_final(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857666"></a>

## EVP_MD_meth_get_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 106 · prototype

```
int (*)(EVP_MD_CTX * to,const EVP_MD_CTX * from) EVP_MD_meth_get_copy(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857667"></a>

## EVP_MD_meth_get_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 108 · prototype

```
int (*)(EVP_MD_CTX * ctx) EVP_MD_meth_get_cleanup(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857668"></a>

## EVP_MD_meth_get_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 109 · prototype

```
int (*)(EVP_MD_CTX * ctx,int cmd,int p1,void * p2) EVP_MD_meth_get_ctrl(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857669"></a>

## EVP_CIPHER_meth_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 185 · prototype

```
EVP_CIPHER * EVP_CIPHER_meth_new(int cipher_type,int block_size,int key_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857670"></a>

## EVP_CIPHER_meth_dup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 186 · prototype

```
EVP_CIPHER * EVP_CIPHER_meth_dup(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857671"></a>

## EVP_CIPHER_meth_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 187 · prototype

```
void EVP_CIPHER_meth_free(EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857672"></a>

## EVP_CIPHER_meth_set_iv_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 189 · prototype

```
int EVP_CIPHER_meth_set_iv_length(EVP_CIPHER * cipher,int iv_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857673"></a>

## EVP_CIPHER_meth_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 190 · prototype

```
int EVP_CIPHER_meth_set_flags(EVP_CIPHER * cipher,unsigned long flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857674"></a>

## EVP_CIPHER_meth_set_impl_ctx_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 191 · prototype

```
int EVP_CIPHER_meth_set_impl_ctx_size(EVP_CIPHER * cipher,int ctx_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857675"></a>

## EVP_CIPHER_meth_set_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 192 · prototype

```
int EVP_CIPHER_meth_set_init(EVP_CIPHER * cipher,int (* init)(EVP_CIPHER_CTX * ctx,const unsigned char * key,const unsigned char * iv,int enc))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857676"></a>

## EVP_CIPHER_meth_set_do_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 197 · prototype

```
int EVP_CIPHER_meth_set_do_cipher(EVP_CIPHER * cipher,int (* do_cipher)(EVP_CIPHER_CTX * ctx,unsigned char * out,const unsigned char * in,size_t inl))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857677"></a>

## EVP_CIPHER_meth_set_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 202 · prototype

```
int EVP_CIPHER_meth_set_cleanup(EVP_CIPHER * cipher,int (* cleanup)(EVP_CIPHER_CTX *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857678"></a>

## EVP_CIPHER_meth_set_set_asn1_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 204 · prototype

```
int EVP_CIPHER_meth_set_set_asn1_params(EVP_CIPHER * cipher,int (* set_asn1_parameters)(EVP_CIPHER_CTX *,ASN1_TYPE *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857679"></a>

## EVP_CIPHER_meth_set_get_asn1_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 207 · prototype

```
int EVP_CIPHER_meth_set_get_asn1_params(EVP_CIPHER * cipher,int (* get_asn1_parameters)(EVP_CIPHER_CTX *,ASN1_TYPE *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857680"></a>

## EVP_CIPHER_meth_set_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 210 · prototype

```
int EVP_CIPHER_meth_set_ctrl(EVP_CIPHER * cipher,int (* ctrl)(EVP_CIPHER_CTX *,int type,int arg,void * ptr))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857681"></a>

## EVP_CIPHER_meth_get_init

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 214 · prototype

```
int (*)(EVP_CIPHER_CTX * ctx,const unsigned char * key,const unsigned char * iv,int enc) EVP_CIPHER_meth_get_init(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857682"></a>

## EVP_CIPHER_meth_get_do_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 218 · prototype

```
int (*)(EVP_CIPHER_CTX * ctx,unsigned char * out,const unsigned char * in,size_t inl) EVP_CIPHER_meth_get_do_cipher(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857683"></a>

## EVP_CIPHER_meth_get_cleanup

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 222 · prototype

```
int (*)(EVP_CIPHER_CTX *) EVP_CIPHER_meth_get_cleanup(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857684"></a>

## EVP_CIPHER_meth_get_set_asn1_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 223 · prototype

```
int (*)(EVP_CIPHER_CTX *,ASN1_TYPE *) EVP_CIPHER_meth_get_set_asn1_params(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857685"></a>

## EVP_CIPHER_meth_get_get_asn1_params

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 225 · prototype

```
int (*)(EVP_CIPHER_CTX *,ASN1_TYPE *) EVP_CIPHER_meth_get_get_asn1_params(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857686"></a>

## EVP_CIPHER_meth_get_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 227 · prototype

```
int (*)(EVP_CIPHER_CTX *,int type,int arg,void * ptr) EVP_CIPHER_meth_get_ctrl(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857687"></a>

## EVP_MD_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 443 · prototype

```
int EVP_MD_type(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857688"></a>

## EVP_MD_pkey_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 446 · prototype

```
int EVP_MD_pkey_type(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857689"></a>

## EVP_MD_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 447 · prototype

```
int EVP_MD_size(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857690"></a>

## EVP_MD_block_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 448 · prototype

```
int EVP_MD_block_size(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857691"></a>

## EVP_MD_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 449 · prototype

```
unsigned long EVP_MD_flags(const EVP_MD * md)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857692"></a>

## EVP_MD_CTX_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 451 · prototype

```
const EVP_MD * EVP_MD_CTX_md(const EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857693"></a>

## EVP_MD_CTX_update_fn

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 452 · prototype

```
int (*)(EVP_MD_CTX * ctx,const void * data,size_t count) EVP_MD_CTX_update_fn(EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857694"></a>

## EVP_MD_CTX_set_update_fn

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 454 · prototype

```
void EVP_MD_CTX_set_update_fn(EVP_MD_CTX * ctx,int (* update)(EVP_MD_CTX * ctx,const void * data,size_t count))
```

Реализация для этой записи пока не установлена.

<a id="sym-1857695"></a>

## EVP_MD_CTX_pkey_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 460 · prototype

```
EVP_PKEY_CTX * EVP_MD_CTX_pkey_ctx(const EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857696"></a>

## EVP_MD_CTX_set_pkey_ctx

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 461 · prototype

```
void EVP_MD_CTX_set_pkey_ctx(EVP_MD_CTX * ctx,EVP_PKEY_CTX * pctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857697"></a>

## EVP_MD_CTX_md_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 462 · prototype

```
void * EVP_MD_CTX_md_data(const EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857698"></a>

## EVP_CIPHER_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 464 · prototype

```
int EVP_CIPHER_nid(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857699"></a>

## EVP_CIPHER_block_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 466 · prototype

```
int EVP_CIPHER_block_size(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857700"></a>

## EVP_CIPHER_impl_ctx_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 467 · prototype

```
int EVP_CIPHER_impl_ctx_size(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857701"></a>

## EVP_CIPHER_key_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 468 · prototype

```
int EVP_CIPHER_key_length(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857702"></a>

## EVP_CIPHER_iv_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 469 · prototype

```
int EVP_CIPHER_iv_length(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857703"></a>

## EVP_CIPHER_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 470 · prototype

```
unsigned long EVP_CIPHER_flags(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857704"></a>

## EVP_CIPHER_CTX_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 473 · prototype

```
const EVP_CIPHER * EVP_CIPHER_CTX_cipher(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857705"></a>

## EVP_CIPHER_CTX_encrypting

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 474 · prototype

```
int EVP_CIPHER_CTX_encrypting(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857706"></a>

## EVP_CIPHER_CTX_nid

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 475 · prototype

```
int EVP_CIPHER_CTX_nid(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857707"></a>

## EVP_CIPHER_CTX_block_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 476 · prototype

```
int EVP_CIPHER_CTX_block_size(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857708"></a>

## EVP_CIPHER_CTX_key_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 477 · prototype

```
int EVP_CIPHER_CTX_key_length(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857709"></a>

## EVP_CIPHER_CTX_iv_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 478 · prototype

```
int EVP_CIPHER_CTX_iv_length(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857710"></a>

## EVP_CIPHER_CTX_iv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 479 · prototype

```
const unsigned char * EVP_CIPHER_CTX_iv(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857711"></a>

## EVP_CIPHER_CTX_original_iv

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 480 · prototype

```
const unsigned char * EVP_CIPHER_CTX_original_iv(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857712"></a>

## EVP_CIPHER_CTX_iv_noconst

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 481 · prototype

```
unsigned char * EVP_CIPHER_CTX_iv_noconst(EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857713"></a>

## EVP_CIPHER_CTX_buf_noconst

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 482 · prototype

```
unsigned char * EVP_CIPHER_CTX_buf_noconst(EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857714"></a>

## EVP_CIPHER_CTX_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 483 · prototype

```
int EVP_CIPHER_CTX_num(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857715"></a>

## EVP_CIPHER_CTX_set_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 484 · prototype

```
void EVP_CIPHER_CTX_set_num(EVP_CIPHER_CTX * ctx,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857716"></a>

## EVP_CIPHER_CTX_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 485 · prototype

```
int EVP_CIPHER_CTX_copy(EVP_CIPHER_CTX * out,const EVP_CIPHER_CTX * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857717"></a>

## EVP_CIPHER_CTX_get_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 486 · prototype

```
void * EVP_CIPHER_CTX_get_app_data(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857718"></a>

## EVP_CIPHER_CTX_set_app_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 487 · prototype

```
void EVP_CIPHER_CTX_set_app_data(EVP_CIPHER_CTX * ctx,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857719"></a>

## EVP_CIPHER_CTX_get_cipher_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 488 · prototype

```
void * EVP_CIPHER_CTX_get_cipher_data(const EVP_CIPHER_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857720"></a>

## EVP_CIPHER_CTX_set_cipher_data

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 489 · prototype

```
void * EVP_CIPHER_CTX_set_cipher_data(EVP_CIPHER_CTX * ctx,void * cipher_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857721"></a>

## BIO_set_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 511 · prototype

```
void BIO_set_md(BIO *,const EVP_MD * md)
```

[Одноимённые определения макроса](macros.md#macro-44)

<a id="sym-1857722"></a>

## EVP_Cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 524 · prototype

```
int EVP_Cipher(EVP_CIPHER_CTX * c,unsigned char * out,const unsigned char * in,unsigned int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857723"></a>

## EVP_MD_CTX_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 537 · prototype

```
int EVP_MD_CTX_ctrl(EVP_MD_CTX * ctx,int cmd,int p1,void * p2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857724"></a>

## EVP_MD_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 538 · prototype

```
EVP_MD_CTX * EVP_MD_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857725"></a>

## EVP_MD_CTX_reset

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 539 · prototype

```
int EVP_MD_CTX_reset(EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857726"></a>

## EVP_MD_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 540 · prototype

```
void EVP_MD_CTX_free(EVP_MD_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857727"></a>

## EVP_MD_CTX_copy_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 544 · prototype

```
__owur int EVP_MD_CTX_copy_ex(EVP_MD_CTX * out,const EVP_MD_CTX * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857728"></a>

## EVP_MD_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 545 · prototype

```
void EVP_MD_CTX_set_flags(EVP_MD_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857729"></a>

## EVP_MD_CTX_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 546 · prototype

```
void EVP_MD_CTX_clear_flags(EVP_MD_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857730"></a>

## EVP_MD_CTX_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 547 · prototype

```
int EVP_MD_CTX_test_flags(const EVP_MD_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857731"></a>

## EVP_DigestInit_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 548 · prototype

```
__owur int EVP_DigestInit_ex(EVP_MD_CTX * ctx,const EVP_MD * type,ENGINE * impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857732"></a>

## EVP_DigestUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 550 · prototype

```
__owur int EVP_DigestUpdate(EVP_MD_CTX * ctx,const void * d,size_t cnt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857733"></a>

## EVP_DigestFinal_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 552 · prototype

```
__owur int EVP_DigestFinal_ex(EVP_MD_CTX * ctx,unsigned char * md,unsigned int * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857734"></a>

## EVP_Digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 554 · prototype

```
__owur int EVP_Digest(const void * data,size_t count,unsigned char * md,unsigned int * size,const EVP_MD * type,ENGINE * impl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857735"></a>

## EVP_MD_CTX_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 558 · prototype

```
__owur int EVP_MD_CTX_copy(EVP_MD_CTX * out,const EVP_MD_CTX * in)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857736"></a>

## EVP_DigestInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 559 · prototype

```
__owur int EVP_DigestInit(EVP_MD_CTX * ctx,const EVP_MD * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857737"></a>

## EVP_DigestFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 560 · prototype

```
__owur int EVP_DigestFinal(EVP_MD_CTX * ctx,unsigned char * md,unsigned int * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857738"></a>

## EVP_DigestFinalXOF

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 562 · prototype

```
__owur int EVP_DigestFinalXOF(EVP_MD_CTX * ctx,unsigned char * md,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857739"></a>

## EVP_read_pw_string

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 565 · prototype

```
int EVP_read_pw_string(char * buf,int length,const char * prompt,int verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857740"></a>

## EVP_read_pw_string_min

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 566 · prototype

```
int EVP_read_pw_string_min(char * buf,int minlen,int maxlen,const char * prompt,int verify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857741"></a>

## EVP_set_pw_prompt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 568 · prototype

```
void EVP_set_pw_prompt(const char * prompt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857742"></a>

## EVP_get_pw_prompt

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 569 · prototype

```
char * EVP_get_pw_prompt(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857743"></a>

## EVP_BytesToKey

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 571 · prototype

```
__owur int EVP_BytesToKey(const EVP_CIPHER * type,const EVP_MD * md,const unsigned char * salt,const unsigned char * data,int datal,int count,unsigned char * key,unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857744"></a>

## EVP_CIPHER_CTX_set_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 576 · prototype

```
void EVP_CIPHER_CTX_set_flags(EVP_CIPHER_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857745"></a>

## EVP_CIPHER_CTX_clear_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 577 · prototype

```
void EVP_CIPHER_CTX_clear_flags(EVP_CIPHER_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857746"></a>

## EVP_CIPHER_CTX_test_flags

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 578 · prototype

```
int EVP_CIPHER_CTX_test_flags(const EVP_CIPHER_CTX * ctx,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857747"></a>

## EVP_EncryptInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 580 · prototype

```
__owur int EVP_EncryptInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,const unsigned char * key,const unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857748"></a>

## EVP_EncryptInit_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 582 · prototype

```
int EVP_EncryptInit_ex(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,ENGINE * impl,const unsigned char * key,const unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857749"></a>

## EVP_EncryptUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 586 · prototype

```
int EVP_EncryptUpdate(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857750"></a>

## EVP_EncryptFinal_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 588 · prototype

```
int EVP_EncryptFinal_ex(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857751"></a>

## EVP_EncryptFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 590 · prototype

```
int EVP_EncryptFinal(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857752"></a>

## EVP_DecryptInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 593 · prototype

```
__owur int EVP_DecryptInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,const unsigned char * key,const unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857753"></a>

## EVP_DecryptInit_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 595 · prototype

```
int EVP_DecryptInit_ex(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,ENGINE * impl,const unsigned char * key,const unsigned char * iv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857754"></a>

## EVP_DecryptUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 599 · prototype

```
int EVP_DecryptUpdate(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857755"></a>

## EVP_DecryptFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 601 · prototype

```
__owur int EVP_DecryptFinal(EVP_CIPHER_CTX * ctx,unsigned char * outm,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857756"></a>

## EVP_DecryptFinal_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 603 · prototype

```
int EVP_DecryptFinal_ex(EVP_CIPHER_CTX * ctx,unsigned char * outm,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857757"></a>

## EVP_CipherInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 606 · prototype

```
__owur int EVP_CipherInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,const unsigned char * key,const unsigned char * iv,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857758"></a>

## EVP_CipherInit_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 609 · prototype

```
int EVP_CipherInit_ex(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * cipher,ENGINE * impl,const unsigned char * key,const unsigned char * iv,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857759"></a>

## EVP_CipherUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 613 · prototype

```
__owur int EVP_CipherUpdate(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857760"></a>

## EVP_CipherFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 615 · prototype

```
__owur int EVP_CipherFinal(EVP_CIPHER_CTX * ctx,unsigned char * outm,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857761"></a>

## EVP_CipherFinal_ex

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 617 · prototype

```
__owur int EVP_CipherFinal_ex(EVP_CIPHER_CTX * ctx,unsigned char * outm,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857762"></a>

## EVP_SignFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 620 · prototype

```
__owur int EVP_SignFinal(EVP_MD_CTX * ctx,unsigned char * md,unsigned int * s,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857763"></a>

## EVP_DigestSign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 623 · prototype

```
__owur int EVP_DigestSign(EVP_MD_CTX * ctx,unsigned char * sigret,size_t * siglen,const unsigned char * tbs,size_t tbslen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857764"></a>

## EVP_VerifyFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 627 · prototype

```
__owur int EVP_VerifyFinal(EVP_MD_CTX * ctx,const unsigned char * sigbuf,unsigned int siglen,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857765"></a>

## EVP_DigestVerify

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 630 · prototype

```
__owur int EVP_DigestVerify(EVP_MD_CTX * ctx,const unsigned char * sigret,size_t siglen,const unsigned char * tbs,size_t tbslen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857766"></a>

## EVP_DigestSignInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 634 · prototype

```
int EVP_DigestSignInit(EVP_MD_CTX * ctx,EVP_PKEY_CTX ** pctx,const EVP_MD * type,ENGINE * e,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857767"></a>

## EVP_DigestSignFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 637 · prototype

```
__owur int EVP_DigestSignFinal(EVP_MD_CTX * ctx,unsigned char * sigret,size_t * siglen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857768"></a>

## EVP_DigestVerifyInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 640 · prototype

```
__owur int EVP_DigestVerifyInit(EVP_MD_CTX * ctx,EVP_PKEY_CTX ** pctx,const EVP_MD * type,ENGINE * e,EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857769"></a>

## EVP_DigestVerifyFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 643 · prototype

```
__owur int EVP_DigestVerifyFinal(EVP_MD_CTX * ctx,const unsigned char * sig,size_t siglen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857770"></a>

## EVP_OpenInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 647 · prototype

```
__owur int EVP_OpenInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * type,const unsigned char * ek,int ekl,const unsigned char * iv,EVP_PKEY * priv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857771"></a>

## EVP_OpenFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 650 · prototype

```
__owur int EVP_OpenFinal(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857772"></a>

## EVP_SealInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 652 · prototype

```
__owur int EVP_SealInit(EVP_CIPHER_CTX * ctx,const EVP_CIPHER * type,unsigned char ** ek,int * ekl,unsigned char * iv,EVP_PKEY ** pubk,int npubk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857773"></a>

## EVP_SealFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 655 · prototype

```
__owur int EVP_SealFinal(EVP_CIPHER_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857774"></a>

## EVP_ENCODE_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 658 · prototype

```
EVP_ENCODE_CTX * EVP_ENCODE_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857775"></a>

## EVP_ENCODE_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 659 · prototype

```
void EVP_ENCODE_CTX_free(EVP_ENCODE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857776"></a>

## EVP_ENCODE_CTX_copy

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 660 · prototype

```
int EVP_ENCODE_CTX_copy(EVP_ENCODE_CTX * dctx,EVP_ENCODE_CTX * sctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857777"></a>

## EVP_ENCODE_CTX_num

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 661 · prototype

```
int EVP_ENCODE_CTX_num(EVP_ENCODE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857778"></a>

## EVP_EncodeInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 662 · prototype

```
void EVP_EncodeInit(EVP_ENCODE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857779"></a>

## EVP_EncodeUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 663 · prototype

```
int EVP_EncodeUpdate(EVP_ENCODE_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857780"></a>

## EVP_EncodeFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 665 · prototype

```
void EVP_EncodeFinal(EVP_ENCODE_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857781"></a>

## EVP_EncodeBlock

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 666 · prototype

```
int EVP_EncodeBlock(unsigned char * t,const unsigned char * f,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857782"></a>

## EVP_DecodeInit

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 668 · prototype

```
void EVP_DecodeInit(EVP_ENCODE_CTX * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857783"></a>

## EVP_DecodeUpdate

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 669 · prototype

```
int EVP_DecodeUpdate(EVP_ENCODE_CTX * ctx,unsigned char * out,int * outl,const unsigned char * in,int inl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857784"></a>

## EVP_DecodeFinal

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 671 · prototype

```
int EVP_DecodeFinal(EVP_ENCODE_CTX * ctx,unsigned char * out,int * outl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857785"></a>

## EVP_DecodeBlock

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 673 · prototype

```
int EVP_DecodeBlock(unsigned char * t,const unsigned char * f,int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857786"></a>

## EVP_CIPHER_CTX_new

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 679 · prototype

```
EVP_CIPHER_CTX * EVP_CIPHER_CTX_new(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857787"></a>

## EVP_CIPHER_CTX_reset

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 680 · prototype

```
int EVP_CIPHER_CTX_reset(EVP_CIPHER_CTX * c)
```

[Одноимённые определения макроса](macros.md#macro-527)

<a id="sym-1857788"></a>

## EVP_CIPHER_CTX_free

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 681 · prototype

```
void EVP_CIPHER_CTX_free(EVP_CIPHER_CTX * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857789"></a>

## EVP_CIPHER_CTX_set_key_length

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 682 · prototype

```
int EVP_CIPHER_CTX_set_key_length(EVP_CIPHER_CTX * x,int keylen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857790"></a>

## EVP_CIPHER_CTX_set_padding

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 683 · prototype

```
int EVP_CIPHER_CTX_set_padding(EVP_CIPHER_CTX * c,int pad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857791"></a>

## EVP_CIPHER_CTX_ctrl

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 684 · prototype

```
int EVP_CIPHER_CTX_ctrl(EVP_CIPHER_CTX * ctx,int type,int arg,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857792"></a>

## EVP_CIPHER_CTX_rand_key

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 685 · prototype

```
int EVP_CIPHER_CTX_rand_key(EVP_CIPHER_CTX * ctx,unsigned char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857793"></a>

## BIO_f_md

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 687 · prototype

```
const BIO_METHOD * BIO_f_md(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857794"></a>

## BIO_f_base64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 688 · prototype

```
const BIO_METHOD * BIO_f_base64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857795"></a>

## BIO_f_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 689 · prototype

```
const BIO_METHOD * BIO_f_cipher(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857796"></a>

## BIO_f_reliable

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 690 · prototype

```
const BIO_METHOD * BIO_f_reliable(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857797"></a>

## BIO_set_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 691 · prototype

```
__owur int BIO_set_cipher(BIO * b,const EVP_CIPHER * c,const unsigned char * k,const unsigned char * i,int enc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857798"></a>

## EVP_md_null

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 694 · prototype

```
const EVP_MD * EVP_md_null(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857799"></a>

## EVP_md2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 696 · prototype

```
const EVP_MD * EVP_md2(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857800"></a>

## EVP_md4

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 699 · prototype

```
const EVP_MD * EVP_md4(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857801"></a>

## EVP_md5

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 702 · prototype

```
const EVP_MD * EVP_md5(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857802"></a>

## EVP_md5_sha1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 703 · prototype

```
const EVP_MD * EVP_md5_sha1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857803"></a>

## EVP_blake2b512

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 706 · prototype

```
const EVP_MD * EVP_blake2b512(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857804"></a>

## EVP_blake2s256

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 707 · prototype

```
const EVP_MD * EVP_blake2s256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857805"></a>

## EVP_sha1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 709 · prototype

```
const EVP_MD * EVP_sha1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857806"></a>

## EVP_sha224

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 710 · prototype

```
const EVP_MD * EVP_sha224(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857807"></a>

## EVP_sha256

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 711 · prototype

```
const EVP_MD * EVP_sha256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857808"></a>

## EVP_sha384

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 712 · prototype

```
const EVP_MD * EVP_sha384(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857809"></a>

## EVP_sha512

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 713 · prototype

```
const EVP_MD * EVP_sha512(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857810"></a>

## EVP_sha512_224

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 714 · prototype

```
const EVP_MD * EVP_sha512_224(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857811"></a>

## EVP_sha512_256

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 715 · prototype

```
const EVP_MD * EVP_sha512_256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857812"></a>

## EVP_sha3_224

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 716 · prototype

```
const EVP_MD * EVP_sha3_224(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857813"></a>

## EVP_sha3_256

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 717 · prototype

```
const EVP_MD * EVP_sha3_256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857814"></a>

## EVP_sha3_384

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 718 · prototype

```
const EVP_MD * EVP_sha3_384(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857815"></a>

## EVP_sha3_512

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 719 · prototype

```
const EVP_MD * EVP_sha3_512(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857816"></a>

## EVP_shake128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 720 · prototype

```
const EVP_MD * EVP_shake128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857817"></a>

## EVP_shake256

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 721 · prototype

```
const EVP_MD * EVP_shake256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857818"></a>

## EVP_mdc2

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 723 · prototype

```
const EVP_MD * EVP_mdc2(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857819"></a>

## EVP_ripemd160

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 726 · prototype

```
const EVP_MD * EVP_ripemd160(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857820"></a>

## EVP_whirlpool

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 729 · prototype

```
const EVP_MD * EVP_whirlpool(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857821"></a>

## EVP_sm3

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 732 · prototype

```
const EVP_MD * EVP_sm3(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857822"></a>

## EVP_enc_null

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 734 · prototype

```
const EVP_CIPHER * EVP_enc_null(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857823"></a>

## EVP_des_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 736 · prototype

```
const EVP_CIPHER * EVP_des_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857824"></a>

## EVP_des_ede

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 737 · prototype

```
const EVP_CIPHER * EVP_des_ede(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857825"></a>

## EVP_des_ede3

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 738 · prototype

```
const EVP_CIPHER * EVP_des_ede3(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857826"></a>

## EVP_des_ede_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 739 · prototype

```
const EVP_CIPHER * EVP_des_ede_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857827"></a>

## EVP_des_ede3_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 740 · prototype

```
const EVP_CIPHER * EVP_des_ede3_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857828"></a>

## EVP_des_cfb64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 741 · prototype

```
const EVP_CIPHER * EVP_des_cfb64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857829"></a>

## EVP_des_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 743 · prototype

```
const EVP_CIPHER * EVP_des_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857830"></a>

## EVP_des_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 744 · prototype

```
const EVP_CIPHER * EVP_des_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857831"></a>

## EVP_des_ede_cfb64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 745 · prototype

```
const EVP_CIPHER * EVP_des_ede_cfb64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857832"></a>

## EVP_des_ede3_cfb64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 747 · prototype

```
const EVP_CIPHER * EVP_des_ede3_cfb64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857833"></a>

## EVP_des_ede3_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 749 · prototype

```
const EVP_CIPHER * EVP_des_ede3_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857834"></a>

## EVP_des_ede3_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 750 · prototype

```
const EVP_CIPHER * EVP_des_ede3_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857835"></a>

## EVP_des_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 751 · prototype

```
const EVP_CIPHER * EVP_des_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857836"></a>

## EVP_des_ede_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 752 · prototype

```
const EVP_CIPHER * EVP_des_ede_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857837"></a>

## EVP_des_ede3_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 753 · prototype

```
const EVP_CIPHER * EVP_des_ede3_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857838"></a>

## EVP_des_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 754 · prototype

```
const EVP_CIPHER * EVP_des_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857839"></a>

## EVP_des_ede_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 755 · prototype

```
const EVP_CIPHER * EVP_des_ede_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857840"></a>

## EVP_des_ede3_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 756 · prototype

```
const EVP_CIPHER * EVP_des_ede3_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857841"></a>

## EVP_desx_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 757 · prototype

```
const EVP_CIPHER * EVP_desx_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857842"></a>

## EVP_des_ede3_wrap

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 758 · prototype

```
const EVP_CIPHER * EVP_des_ede3_wrap(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857843"></a>

## EVP_rc4

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 766 · prototype

```
const EVP_CIPHER * EVP_rc4(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857844"></a>

## EVP_rc4_40

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 767 · prototype

```
const EVP_CIPHER * EVP_rc4_40(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857845"></a>

## EVP_rc4_hmac_md5

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 769 · prototype

```
const EVP_CIPHER * EVP_rc4_hmac_md5(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857846"></a>

## EVP_idea_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 773 · prototype

```
const EVP_CIPHER * EVP_idea_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857847"></a>

## EVP_idea_cfb64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 774 · prototype

```
const EVP_CIPHER * EVP_idea_cfb64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857848"></a>

## EVP_idea_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 776 · prototype

```
const EVP_CIPHER * EVP_idea_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857849"></a>

## EVP_idea_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 777 · prototype

```
const EVP_CIPHER * EVP_idea_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857850"></a>

## EVP_rc2_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 780 · prototype

```
const EVP_CIPHER * EVP_rc2_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857851"></a>

## EVP_rc2_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 781 · prototype

```
const EVP_CIPHER * EVP_rc2_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857852"></a>

## EVP_rc2_40_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 782 · prototype

```
const EVP_CIPHER * EVP_rc2_40_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857853"></a>

## EVP_rc2_64_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 783 · prototype

```
const EVP_CIPHER * EVP_rc2_64_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857854"></a>

## EVP_rc2_cfb64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 784 · prototype

```
const EVP_CIPHER * EVP_rc2_cfb64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857855"></a>

## EVP_rc2_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 786 · prototype

```
const EVP_CIPHER * EVP_rc2_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857856"></a>

## EVP_bf_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 789 · prototype

```
const EVP_CIPHER * EVP_bf_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857857"></a>

## EVP_bf_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 790 · prototype

```
const EVP_CIPHER * EVP_bf_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857858"></a>

## EVP_bf_cfb64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 791 · prototype

```
const EVP_CIPHER * EVP_bf_cfb64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857859"></a>

## EVP_bf_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 793 · prototype

```
const EVP_CIPHER * EVP_bf_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857860"></a>

## EVP_cast5_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 796 · prototype

```
const EVP_CIPHER * EVP_cast5_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857861"></a>

## EVP_cast5_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 797 · prototype

```
const EVP_CIPHER * EVP_cast5_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857862"></a>

## EVP_cast5_cfb64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 798 · prototype

```
const EVP_CIPHER * EVP_cast5_cfb64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857863"></a>

## EVP_cast5_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 800 · prototype

```
const EVP_CIPHER * EVP_cast5_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857864"></a>

## EVP_rc5_32_12_16_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 803 · prototype

```
const EVP_CIPHER * EVP_rc5_32_12_16_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857865"></a>

## EVP_rc5_32_12_16_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 804 · prototype

```
const EVP_CIPHER * EVP_rc5_32_12_16_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857866"></a>

## EVP_rc5_32_12_16_cfb64

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 805 · prototype

```
const EVP_CIPHER * EVP_rc5_32_12_16_cfb64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857867"></a>

## EVP_rc5_32_12_16_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 807 · prototype

```
const EVP_CIPHER * EVP_rc5_32_12_16_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857868"></a>

## EVP_aes_128_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 809 · prototype

```
const EVP_CIPHER * EVP_aes_128_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857869"></a>

## EVP_aes_128_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 810 · prototype

```
const EVP_CIPHER * EVP_aes_128_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857870"></a>

## EVP_aes_128_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 811 · prototype

```
const EVP_CIPHER * EVP_aes_128_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857871"></a>

## EVP_aes_128_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 812 · prototype

```
const EVP_CIPHER * EVP_aes_128_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857872"></a>

## EVP_aes_128_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 813 · prototype

```
const EVP_CIPHER * EVP_aes_128_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857873"></a>

## EVP_aes_128_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 815 · prototype

```
const EVP_CIPHER * EVP_aes_128_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857874"></a>

## EVP_aes_128_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 816 · prototype

```
const EVP_CIPHER * EVP_aes_128_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857875"></a>

## EVP_aes_128_ccm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 817 · prototype

```
const EVP_CIPHER * EVP_aes_128_ccm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857876"></a>

## EVP_aes_128_gcm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 818 · prototype

```
const EVP_CIPHER * EVP_aes_128_gcm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857877"></a>

## EVP_aes_128_xts

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 819 · prototype

```
const EVP_CIPHER * EVP_aes_128_xts(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857878"></a>

## EVP_aes_128_wrap

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 820 · prototype

```
const EVP_CIPHER * EVP_aes_128_wrap(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857879"></a>

## EVP_aes_128_wrap_pad

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 821 · prototype

```
const EVP_CIPHER * EVP_aes_128_wrap_pad(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857880"></a>

## EVP_aes_128_ocb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 823 · prototype

```
const EVP_CIPHER * EVP_aes_128_ocb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857881"></a>

## EVP_aes_192_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 825 · prototype

```
const EVP_CIPHER * EVP_aes_192_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857882"></a>

## EVP_aes_192_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 826 · prototype

```
const EVP_CIPHER * EVP_aes_192_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857883"></a>

## EVP_aes_192_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 827 · prototype

```
const EVP_CIPHER * EVP_aes_192_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857884"></a>

## EVP_aes_192_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 828 · prototype

```
const EVP_CIPHER * EVP_aes_192_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857885"></a>

## EVP_aes_192_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 829 · prototype

```
const EVP_CIPHER * EVP_aes_192_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857886"></a>

## EVP_aes_192_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 831 · prototype

```
const EVP_CIPHER * EVP_aes_192_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857887"></a>

## EVP_aes_192_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 832 · prototype

```
const EVP_CIPHER * EVP_aes_192_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857888"></a>

## EVP_aes_192_ccm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 833 · prototype

```
const EVP_CIPHER * EVP_aes_192_ccm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857889"></a>

## EVP_aes_192_gcm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 834 · prototype

```
const EVP_CIPHER * EVP_aes_192_gcm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857890"></a>

## EVP_aes_192_wrap

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 835 · prototype

```
const EVP_CIPHER * EVP_aes_192_wrap(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857891"></a>

## EVP_aes_192_wrap_pad

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 836 · prototype

```
const EVP_CIPHER * EVP_aes_192_wrap_pad(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857892"></a>

## EVP_aes_192_ocb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 838 · prototype

```
const EVP_CIPHER * EVP_aes_192_ocb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857893"></a>

## EVP_aes_256_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 840 · prototype

```
const EVP_CIPHER * EVP_aes_256_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857894"></a>

## EVP_aes_256_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 841 · prototype

```
const EVP_CIPHER * EVP_aes_256_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857895"></a>

## EVP_aes_256_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 842 · prototype

```
const EVP_CIPHER * EVP_aes_256_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857896"></a>

## EVP_aes_256_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 843 · prototype

```
const EVP_CIPHER * EVP_aes_256_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857897"></a>

## EVP_aes_256_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 844 · prototype

```
const EVP_CIPHER * EVP_aes_256_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857898"></a>

## EVP_aes_256_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 846 · prototype

```
const EVP_CIPHER * EVP_aes_256_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857899"></a>

## EVP_aes_256_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 847 · prototype

```
const EVP_CIPHER * EVP_aes_256_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857900"></a>

## EVP_aes_256_ccm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 848 · prototype

```
const EVP_CIPHER * EVP_aes_256_ccm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857901"></a>

## EVP_aes_256_gcm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 849 · prototype

```
const EVP_CIPHER * EVP_aes_256_gcm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857902"></a>

## EVP_aes_256_xts

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 850 · prototype

```
const EVP_CIPHER * EVP_aes_256_xts(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857903"></a>

## EVP_aes_256_wrap

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 851 · prototype

```
const EVP_CIPHER * EVP_aes_256_wrap(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857904"></a>

## EVP_aes_256_wrap_pad

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 852 · prototype

```
const EVP_CIPHER * EVP_aes_256_wrap_pad(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857905"></a>

## EVP_aes_256_ocb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 854 · prototype

```
const EVP_CIPHER * EVP_aes_256_ocb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857906"></a>

## EVP_aes_128_cbc_hmac_sha1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 856 · prototype

```
const EVP_CIPHER * EVP_aes_128_cbc_hmac_sha1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857907"></a>

## EVP_aes_256_cbc_hmac_sha1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 857 · prototype

```
const EVP_CIPHER * EVP_aes_256_cbc_hmac_sha1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857908"></a>

## EVP_aes_128_cbc_hmac_sha256

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 858 · prototype

```
const EVP_CIPHER * EVP_aes_128_cbc_hmac_sha256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857909"></a>

## EVP_aes_256_cbc_hmac_sha256

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 859 · prototype

```
const EVP_CIPHER * EVP_aes_256_cbc_hmac_sha256(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857910"></a>

## EVP_aria_128_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 861 · prototype

```
const EVP_CIPHER * EVP_aria_128_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857911"></a>

## EVP_aria_128_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 862 · prototype

```
const EVP_CIPHER * EVP_aria_128_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857912"></a>

## EVP_aria_128_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 863 · prototype

```
const EVP_CIPHER * EVP_aria_128_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857913"></a>

## EVP_aria_128_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 864 · prototype

```
const EVP_CIPHER * EVP_aria_128_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857914"></a>

## EVP_aria_128_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 865 · prototype

```
const EVP_CIPHER * EVP_aria_128_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857915"></a>

## EVP_aria_128_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 867 · prototype

```
const EVP_CIPHER * EVP_aria_128_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857916"></a>

## EVP_aria_128_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 868 · prototype

```
const EVP_CIPHER * EVP_aria_128_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857917"></a>

## EVP_aria_128_gcm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 869 · prototype

```
const EVP_CIPHER * EVP_aria_128_gcm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857918"></a>

## EVP_aria_128_ccm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 870 · prototype

```
const EVP_CIPHER * EVP_aria_128_ccm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857919"></a>

## EVP_aria_192_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 871 · prototype

```
const EVP_CIPHER * EVP_aria_192_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857920"></a>

## EVP_aria_192_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 872 · prototype

```
const EVP_CIPHER * EVP_aria_192_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857921"></a>

## EVP_aria_192_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 873 · prototype

```
const EVP_CIPHER * EVP_aria_192_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857922"></a>

## EVP_aria_192_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 874 · prototype

```
const EVP_CIPHER * EVP_aria_192_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857923"></a>

## EVP_aria_192_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 875 · prototype

```
const EVP_CIPHER * EVP_aria_192_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857924"></a>

## EVP_aria_192_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 877 · prototype

```
const EVP_CIPHER * EVP_aria_192_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857925"></a>

## EVP_aria_192_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 878 · prototype

```
const EVP_CIPHER * EVP_aria_192_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857926"></a>

## EVP_aria_192_gcm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 879 · prototype

```
const EVP_CIPHER * EVP_aria_192_gcm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857927"></a>

## EVP_aria_192_ccm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 880 · prototype

```
const EVP_CIPHER * EVP_aria_192_ccm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857928"></a>

## EVP_aria_256_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 881 · prototype

```
const EVP_CIPHER * EVP_aria_256_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857929"></a>

## EVP_aria_256_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 882 · prototype

```
const EVP_CIPHER * EVP_aria_256_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857930"></a>

## EVP_aria_256_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 883 · prototype

```
const EVP_CIPHER * EVP_aria_256_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857931"></a>

## EVP_aria_256_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 884 · prototype

```
const EVP_CIPHER * EVP_aria_256_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857932"></a>

## EVP_aria_256_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 885 · prototype

```
const EVP_CIPHER * EVP_aria_256_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857933"></a>

## EVP_aria_256_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 887 · prototype

```
const EVP_CIPHER * EVP_aria_256_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857934"></a>

## EVP_aria_256_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 888 · prototype

```
const EVP_CIPHER * EVP_aria_256_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857935"></a>

## EVP_aria_256_gcm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 889 · prototype

```
const EVP_CIPHER * EVP_aria_256_gcm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857936"></a>

## EVP_aria_256_ccm

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 890 · prototype

```
const EVP_CIPHER * EVP_aria_256_ccm(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857937"></a>

## EVP_camellia_128_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 893 · prototype

```
const EVP_CIPHER * EVP_camellia_128_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857938"></a>

## EVP_camellia_128_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 894 · prototype

```
const EVP_CIPHER * EVP_camellia_128_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857939"></a>

## EVP_camellia_128_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 895 · prototype

```
const EVP_CIPHER * EVP_camellia_128_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857940"></a>

## EVP_camellia_128_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 896 · prototype

```
const EVP_CIPHER * EVP_camellia_128_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857941"></a>

## EVP_camellia_128_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 897 · prototype

```
const EVP_CIPHER * EVP_camellia_128_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857942"></a>

## EVP_camellia_128_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 899 · prototype

```
const EVP_CIPHER * EVP_camellia_128_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857943"></a>

## EVP_camellia_128_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 900 · prototype

```
const EVP_CIPHER * EVP_camellia_128_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857944"></a>

## EVP_camellia_192_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 901 · prototype

```
const EVP_CIPHER * EVP_camellia_192_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857945"></a>

## EVP_camellia_192_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 902 · prototype

```
const EVP_CIPHER * EVP_camellia_192_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857946"></a>

## EVP_camellia_192_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 903 · prototype

```
const EVP_CIPHER * EVP_camellia_192_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857947"></a>

## EVP_camellia_192_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 904 · prototype

```
const EVP_CIPHER * EVP_camellia_192_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857948"></a>

## EVP_camellia_192_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 905 · prototype

```
const EVP_CIPHER * EVP_camellia_192_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857949"></a>

## EVP_camellia_192_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 907 · prototype

```
const EVP_CIPHER * EVP_camellia_192_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857950"></a>

## EVP_camellia_192_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 908 · prototype

```
const EVP_CIPHER * EVP_camellia_192_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857951"></a>

## EVP_camellia_256_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 909 · prototype

```
const EVP_CIPHER * EVP_camellia_256_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857952"></a>

## EVP_camellia_256_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 910 · prototype

```
const EVP_CIPHER * EVP_camellia_256_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857953"></a>

## EVP_camellia_256_cfb1

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 911 · prototype

```
const EVP_CIPHER * EVP_camellia_256_cfb1(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857954"></a>

## EVP_camellia_256_cfb8

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 912 · prototype

```
const EVP_CIPHER * EVP_camellia_256_cfb8(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857955"></a>

## EVP_camellia_256_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 913 · prototype

```
const EVP_CIPHER * EVP_camellia_256_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857956"></a>

## EVP_camellia_256_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 915 · prototype

```
const EVP_CIPHER * EVP_camellia_256_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857957"></a>

## EVP_camellia_256_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 916 · prototype

```
const EVP_CIPHER * EVP_camellia_256_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857958"></a>

## EVP_chacha20

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 919 · prototype

```
const EVP_CIPHER * EVP_chacha20(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857959"></a>

## EVP_chacha20_poly1305

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 921 · prototype

```
const EVP_CIPHER * EVP_chacha20_poly1305(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857960"></a>

## EVP_seed_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 926 · prototype

```
const EVP_CIPHER * EVP_seed_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857961"></a>

## EVP_seed_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 927 · prototype

```
const EVP_CIPHER * EVP_seed_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857962"></a>

## EVP_seed_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 928 · prototype

```
const EVP_CIPHER * EVP_seed_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857963"></a>

## EVP_seed_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 930 · prototype

```
const EVP_CIPHER * EVP_seed_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857964"></a>

## EVP_sm4_ecb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 934 · prototype

```
const EVP_CIPHER * EVP_sm4_ecb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857965"></a>

## EVP_sm4_cbc

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 935 · prototype

```
const EVP_CIPHER * EVP_sm4_cbc(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857966"></a>

## EVP_sm4_cfb128

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 936 · prototype

```
const EVP_CIPHER * EVP_sm4_cfb128(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857967"></a>

## EVP_sm4_ofb

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 938 · prototype

```
const EVP_CIPHER * EVP_sm4_ofb(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857968"></a>

## EVP_sm4_ctr

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 939 · prototype

```
const EVP_CIPHER * EVP_sm4_ctr(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857969"></a>

## EVP_add_cipher

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 965 · prototype

```
int EVP_add_cipher(const EVP_CIPHER * cipher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857970"></a>

## EVP_add_digest

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 966 · prototype

```
int EVP_add_digest(const EVP_MD * digest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857971"></a>

## EVP_get_cipherbyname

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 968 · prototype

```
const EVP_CIPHER * EVP_get_cipherbyname(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857972"></a>

## EVP_get_digestbyname

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 969 · prototype

```
const EVP_MD * EVP_get_digestbyname(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857973"></a>

## EVP_CIPHER_do_all

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 971 · prototype

```
void EVP_CIPHER_do_all(void (* fn)(const EVP_CIPHER * ciph,const char * from,const char * to,void * x),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857974"></a>

## EVP_CIPHER_do_all_sorted

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 974 · prototype

```
void EVP_CIPHER_do_all_sorted(void (* fn)(const EVP_CIPHER * ciph,const char * from,const char * to,void * x),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857975"></a>

## EVP_MD_do_all

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 978 · prototype

```
void EVP_MD_do_all(void (* fn)(const EVP_MD * ciph,const char * from,const char * to,void * x),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857976"></a>

## EVP_MD_do_all_sorted

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 981 · prototype

```
void EVP_MD_do_all_sorted(void (* fn)(const EVP_MD * ciph,const char * from,const char * to,void * x),void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857977"></a>

## EVP_PKEY_decrypt_old

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 985 · prototype

```
int EVP_PKEY_decrypt_old(unsigned char * dec_key,const unsigned char * enc_key,int enc_key_len,EVP_PKEY * private_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857978"></a>

## EVP_PKEY_encrypt_old

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 988 · prototype

```
int EVP_PKEY_encrypt_old(unsigned char * enc_key,const unsigned char * key,int key_len,EVP_PKEY * pub_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857979"></a>

## EVP_PKEY_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 991 · prototype

```
int EVP_PKEY_type(int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857980"></a>

## EVP_PKEY_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 992 · prototype

```
int EVP_PKEY_id(const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857981"></a>

## EVP_PKEY_base_id

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 993 · prototype

```
int EVP_PKEY_base_id(const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857982"></a>

## EVP_PKEY_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 994 · prototype

```
int EVP_PKEY_bits(const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857983"></a>

## EVP_PKEY_security_bits

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 995 · prototype

```
int EVP_PKEY_security_bits(const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857984"></a>

## EVP_PKEY_size

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 996 · prototype

```
int EVP_PKEY_size(const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857985"></a>

## EVP_PKEY_set_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 997 · prototype

```
int EVP_PKEY_set_type(EVP_PKEY * pkey,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857986"></a>

## EVP_PKEY_set_type_str

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 998 · prototype

```
int EVP_PKEY_set_type_str(EVP_PKEY * pkey,const char * str,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857987"></a>

## EVP_PKEY_set_alias_type

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 999 · prototype

```
int EVP_PKEY_set_alias_type(EVP_PKEY * pkey,int type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857988"></a>

## EVP_PKEY_set1_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1001 · prototype

```
int EVP_PKEY_set1_engine(EVP_PKEY * pkey,ENGINE * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857989"></a>

## EVP_PKEY_get0_engine

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1002 · prototype

```
ENGINE * EVP_PKEY_get0_engine(const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857990"></a>

## EVP_PKEY_assign

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1004 · prototype

```
int EVP_PKEY_assign(EVP_PKEY * pkey,int type,void * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857991"></a>

## EVP_PKEY_get0

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1005 · prototype

```
void * EVP_PKEY_get0(const EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857992"></a>

## EVP_PKEY_get0_hmac

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1006 · prototype

```
const unsigned char * EVP_PKEY_get0_hmac(const EVP_PKEY * pkey,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857993"></a>

## EVP_PKEY_get0_poly1305

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1008 · prototype

```
const unsigned char * EVP_PKEY_get0_poly1305(const EVP_PKEY * pkey,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857994"></a>

## EVP_PKEY_get0_siphash

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1011 · prototype

```
const unsigned char * EVP_PKEY_get0_siphash(const EVP_PKEY * pkey,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857995"></a>

## EVP_PKEY_set1_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1016 · prototype

```
int EVP_PKEY_set1_RSA(EVP_PKEY * pkey,struct rsa_st * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857996"></a>

## EVP_PKEY_get0_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1017 · prototype

```
struct:rsa_st * EVP_PKEY_get0_RSA(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857997"></a>

## EVP_PKEY_get1_RSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1018 · prototype

```
struct:rsa_st * EVP_PKEY_get1_RSA(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857998"></a>

## EVP_PKEY_set1_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1022 · prototype

```
int EVP_PKEY_set1_DSA(EVP_PKEY * pkey,struct dsa_st * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1857999"></a>

## EVP_PKEY_get0_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1023 · prototype

```
struct:dsa_st * EVP_PKEY_get0_DSA(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1858000"></a>

## EVP_PKEY_get1_DSA

Source/ThirdParty/OpenSSL/1.1.1t/include/Unix/openssl/evp.h, строка 1024 · prototype

```
struct:dsa_st * EVP_PKEY_get1_DSA(EVP_PKEY * pkey)
```

Реализация для этой записи пока не установлена.

